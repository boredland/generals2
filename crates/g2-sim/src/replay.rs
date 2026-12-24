//! Replay = match setup + every applied command + periodic state hashes.
//! Binary, little-endian, versioned. The map is stored by name and resolved by the caller:
//! "Crater Ridge" is built in; `<gen|zh>:<name>` is imported from the original game's map.

use crate::command::{Aim, Command, CommandKind};
use crate::defs::{DefId, Faction, ScienceId, UpgradeId};
use crate::entity::{EntityId, PlayerId, Product};
use crate::fixed::{Fx, Vec2};
use crate::map::{AiLevel, PlayerSetup};

const MAGIC: &[u8; 4] = b"G2RP";
/// v2 added `map_fingerprint`, v3 each player's general, v4 the AI level (0 human, 1 + level;
/// before v4 the byte was a flag, and an AI player was the original, now `Easy`, AI), v5 the
/// `Power` command (tag 11), v6 the `Onslaught` level (AI byte 3), v7 the `Research` command
/// (tag 12), v8 the `Garrison` and `Evacuate` commands (tags 13, 14), v9 each player's slotted
/// perks, v10 the power slot (`Power` is tag 15; tag 11 still decodes, as slot 0), v11 each
/// player's general rank (1 before), v12 the `Transform` and `Special` commands (tags 16, 17),
/// v13 each player's team (0, alone, before), v14 the mission played (`MISSION_VERSION`), v15
/// its difficulty (`DIFFICULTY_VERSION`; `Normal` before), v16 the `Ability` command (tag 19),
/// v17 the `AttackBridge` and `RepairBridge` commands (tags 20, 21), v18 the `Ability`
/// command's slot and aim (tag 22; tag 19 still decodes, as the first slot used in place), v19
/// the `Hard` level (AI byte 4; `Normal`, byte 2, before it was what is now `Hard`, and decodes
/// as that), v20 the `CancelItem` and `CancelConstruction` commands (tags 23, 24), v21 the
/// `Sell` and `Repair` commands (tags 25, 26), v22 the `BuyScience` command (tag 27). Older
/// replays still decode.
pub const VERSION: u16 = 22;
/// The first version whose `Normal` is the slower one, not today's `Hard`.
const HARD_VERSION: u16 = 19;
/// The first version with the mission field: a u16 after the players, `NO_MISSION` for none.
/// Read only from this version on, so it composes with fields earlier versions add.
const MISSION_VERSION: u16 = 14;
/// The first version with the mission's difficulty: a u8 after the mission, only with one.
const DIFFICULTY_VERSION: u16 = 15;
/// Encodes "no general" in v3+.
const NO_GENERAL: u16 = u16::MAX;
/// Encodes "no mission" in v14+.
const NO_MISSION: u16 = u16::MAX;
/// Hash checkpoint spacing in ticks.
pub const HASH_INTERVAL: u32 = 30;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replay {
    pub map: String,
    /// `MapDef::fingerprint` at recording time; `None` for v1 replays.
    pub map_fingerprint: Option<u64>,
    pub seed: u64,
    pub players: Vec<PlayerSetup>,
    pub length_ticks: u32,
    pub commands: Vec<Command>,
    /// `(tick, hash)` taken before stepping `tick`, every `HASH_INTERVAL` ticks.
    pub hashes: Vec<(u32, u64)>,
    /// The mission played (`World::with_mission`) and its difficulty; `None` for a skirmish,
    /// and before v14.
    pub mission: Option<(crate::mission::MissionId, crate::mission::Difficulty)>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    BadMagic,
    UnsupportedVersion(u16),
    Truncated,
    BadTag(u8),
    BadUtf8,
}

impl Replay {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer(Vec::new());
        w.0.extend_from_slice(MAGIC);
        w.u16(VERSION);
        w.bytes(self.map.as_bytes());
        w.u64(self.map_fingerprint.unwrap_or(0));
        w.u64(self.seed);
        w.u32(self.players.len() as u32);
        for p in &self.players {
            w.u8(p.faction as u8);
            w.i64(p.starting_credits);
            w.u8(p.ai.map_or(0, |l| match l {
                AiLevel::Easy => 1,
                AiLevel::Normal => 2,
                AiLevel::Onslaught => 3,
                AiLevel::Hard => 4,
            }));
            w.u16(p.general.map_or(NO_GENERAL, |g| g.0));
            w.u8(p.perks.len() as u8);
            for k in &p.perks {
                w.u16(k.0);
            }
            w.u8(p.rank);
            w.u8(p.team);
        }
        w.u16(self.mission.map_or(NO_MISSION, |(m, _)| m.0));
        if let Some((_, d)) = self.mission {
            w.u8(d as u8);
        }
        w.u32(self.length_ticks);
        w.u32(self.commands.len() as u32);
        for c in &self.commands {
            w.u32(c.tick);
            w.u8(c.player.0);
            w.command(&c.kind);
        }
        w.u32(self.hashes.len() as u32);
        for &(t, h) in &self.hashes {
            w.u32(t);
            w.u64(h);
        }
        w.0
    }

    pub fn decode(bytes: &[u8]) -> Result<Replay, DecodeError> {
        let mut r = Reader { b: bytes, at: 0 };
        if r.take(4)? != MAGIC {
            return Err(DecodeError::BadMagic);
        }
        let version = r.u16()?;
        if !(1..=VERSION).contains(&version) {
            return Err(DecodeError::UnsupportedVersion(version));
        }
        let map = String::from_utf8(r.bytes()?.to_vec()).map_err(|_| DecodeError::BadUtf8)?;
        let map_fingerprint = if version >= 2 { Some(r.u64()?) } else { None };
        let seed = r.u64()?;
        let mut players = Vec::new();
        for _ in 0..r.u32()? {
            let faction = r.faction()?;
            let starting_credits = r.i64()?;
            let ai = match (version, r.u8()?) {
                (_, 0) => None,
                (..=3, _) => Some(AiLevel::Easy),
                (_, 1) => Some(AiLevel::Easy),
                (..HARD_VERSION, 2) => Some(AiLevel::Hard),
                (_, 2) => Some(AiLevel::Normal),
                (6.., 3) => Some(AiLevel::Onslaught),
                (HARD_VERSION.., 4) => Some(AiLevel::Hard),
                (_, t) => return Err(DecodeError::BadTag(t)),
            };
            let general = match version {
                3.. => Some(r.u16()?).filter(|&g| g != NO_GENERAL).map(crate::defs::GeneralId),
                _ => None,
            };
            let perks = match version {
                9.. => {
                    let n = r.u8()? as usize;
                    if n > crate::defs::PERK_SLOTS {
                        return Err(DecodeError::BadTag(n as u8));
                    }
                    (0..n).map(|_| r.u16().map(crate::defs::PerkId)).collect::<Result<Vec<_>, _>>()?
                }
                _ => Vec::new(),
            };
            let rank = if version >= 11 { r.u8()? } else { 1 };
            let team = if version >= 13 { r.u8()? } else { 0 };
            players.push(PlayerSetup { faction, starting_credits, ai, general, perks, rank, team });
        }
        let mission = match version {
            MISSION_VERSION.. => Some(r.u16()?).filter(|&m| m != NO_MISSION).map(crate::mission::MissionId),
            _ => None,
        };
        let mission = match mission {
            Some(id) if version >= DIFFICULTY_VERSION => {
                let d = r.u8()?;
                let d = *crate::mission::Difficulty::ALL.get(d as usize).ok_or(DecodeError::BadTag(d))?;
                Some((id, d))
            }
            Some(id) => Some((id, crate::mission::Difficulty::Normal)),
            None => None,
        };
        let length_ticks = r.u32()?;
        let mut commands = Vec::new();
        for _ in 0..r.u32()? {
            let tick = r.u32()?;
            let player = PlayerId(r.u8()?);
            commands.push(Command { tick, player, kind: r.command()? });
        }
        let mut hashes = Vec::new();
        for _ in 0..r.u32()? {
            hashes.push((r.u32()?, r.u64()?));
        }
        if r.at != bytes.len() {
            return Err(DecodeError::Truncated);
        }
        Ok(Replay { map, map_fingerprint, seed, players, length_ticks, commands, hashes, mission })
    }
}

impl Replay {
    /// Whether this replay can be simulated on `map` with `rules`: the map is the one it was
    /// recorded on (v1 replays carry no fingerprint and pass), the map has enough player starts,
    /// every general exists and belongs to its player's faction, and every perk exists, is one
    /// of its player's general's, and is slotted once. Replay files are untrusted
    /// input; call this before `verify_replay` or `World::new`, which assume a valid setup.
    pub fn check(&self, map: &crate::map::MapDef, rules: &crate::defs::Rules) -> Result<(), String> {
        if let Some(f) = self.map_fingerprint
            && f != map.fingerprint()
        {
            return Err(format!(
                "map {:?} changed since this replay was recorded (fingerprint {f:016x}, now {:016x})",
                self.map,
                map.fingerprint()
            ));
        }
        // The onslaught has no base, so it needs no start of its own (`World::start`).
        let homeless =
            self.players.iter().enumerate().skip(map.spawns.len()).find(|(_, p)| p.ai != Some(AiLevel::Onslaught));
        if let Some((i, _)) = homeless {
            return Err(format!("player {i} has no start: map {:?} has {}", self.map, map.spawns.len()));
        }
        for (i, p) in self.players.iter().enumerate() {
            let Some(g) = p.general else { continue };
            let general =
                rules.generals.get(g.0 as usize).ok_or_else(|| format!("player {i}: unknown general id {}", g.0))?;
            if general.faction != p.faction {
                return Err(format!("player {i}: general {} does not belong to {:?}", general.name, p.faction));
            }
            if !(1..=crate::defs::PERK_SLOTS as u8).contains(&p.rank) {
                return Err(format!("player {i}: general rank {} is not 1-{}", p.rank, crate::defs::PERK_SLOTS));
            }
            if p.perks.len() > crate::defs::PERK_SLOTS {
                return Err(format!(
                    "player {i}: {} perks slotted, at most {}",
                    p.perks.len(),
                    crate::defs::PERK_SLOTS
                ));
            }
            for (j, k) in p.perks.iter().enumerate() {
                if !general.perks.contains(k) || p.perks[..j].contains(k) {
                    return Err(format!(
                        "player {i}: perk id {} is not one of {}'s, or is slotted twice",
                        k.0, general.name
                    ));
                }
            }
        }
        for (i, p) in self.players.iter().enumerate() {
            if p.general.is_none() && !p.perks.is_empty() {
                return Err(format!("player {i}: perks without a general"));
            }
        }
        if let Some((id, _)) = self.mission {
            let m = rules.missions.get(id.0 as usize).ok_or_else(|| format!("unknown mission id {}", id.0))?;
            if !m.seats(&self.players) {
                return Err(format!("the players don't seat mission {:?}", m.name));
            }
        }
        Ok(())
    }
}

/// Little-endian writer shared by replays and the lockstep wire format (`net`).
pub(crate) struct Writer(pub(crate) Vec<u8>);

impl Writer {
    pub(crate) fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    pub(crate) fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(crate) fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(crate) fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn i64(&mut self, v: i64) {
        self.u64(v as u64);
    }
    pub(crate) fn bytes(&mut self, b: &[u8]) {
        self.u32(b.len() as u32);
        self.0.extend_from_slice(b);
    }
    fn id(&mut self, id: EntityId) {
        self.u32(id.index);
        self.u32(id.generation);
    }
    fn ids(&mut self, ids: &[EntityId]) {
        self.u32(ids.len() as u32);
        for &i in ids {
            self.id(i);
        }
    }
    fn pos(&mut self, p: Vec2) {
        self.i64(p.x.0);
        self.i64(p.y.0);
    }
    pub(crate) fn command(&mut self, k: &CommandKind) {
        match k {
            CommandKind::Move { units, target } => {
                self.u8(0);
                self.ids(units);
                self.pos(*target);
            }
            CommandKind::Gather { units, pile } => {
                self.u8(1);
                self.ids(units);
                self.id(*pile);
            }
            CommandKind::Build { builder, def, pos } => {
                self.u8(2);
                self.id(*builder);
                self.u16(def.0);
                self.pos(*pos);
            }
            CommandKind::Construct { units, site } => {
                self.u8(3);
                self.ids(units);
                self.id(*site);
            }
            CommandKind::Train { producer, def } => {
                self.u8(4);
                self.id(*producer);
                self.u16(def.0);
            }
            CommandKind::CancelTrain { producer } => {
                self.u8(5);
                self.id(*producer);
            }
            CommandKind::Stop { units } => {
                self.u8(6);
                self.ids(units);
            }
            CommandKind::Surrender => self.u8(7),
            CommandKind::Attack { units, target } => {
                self.u8(8);
                self.ids(units);
                self.id(*target);
            }
            CommandKind::AttackMove { units, target } => {
                self.u8(9);
                self.ids(units);
                self.pos(*target);
            }
            CommandKind::Deploy { units, deployed } => {
                self.u8(10);
                self.ids(units);
                self.u8(*deployed as u8);
            }
            CommandKind::Power { slot, at } => {
                self.u8(15);
                self.u8(*slot);
                self.pos(*at);
            }
            CommandKind::Research { producer, upgrade } => {
                self.u8(12);
                self.id(*producer);
                self.u16(upgrade.0);
            }
            CommandKind::Garrison { units, container } => {
                self.u8(13);
                self.ids(units);
                self.id(*container);
            }
            CommandKind::Evacuate { container } => {
                self.u8(14);
                self.id(*container);
            }
            CommandKind::Transform { units } => {
                self.u8(16);
                self.ids(units);
            }
            CommandKind::Special { units, target } => {
                self.u8(17);
                self.ids(units);
                self.id(*target);
            }
            CommandKind::SetRally { producer, at } => {
                self.u8(18);
                self.id(*producer);
                self.pos(*at);
            }
            CommandKind::Ability { units, slot, aim } => {
                self.u8(22);
                self.ids(units);
                self.u8(*slot);
                match aim {
                    Aim::Here => self.u8(0),
                    Aim::Point(p) => {
                        self.u8(1);
                        self.pos(*p);
                    }
                    Aim::Unit(t) => {
                        self.u8(2);
                        self.id(*t);
                    }
                }
            }
            CommandKind::AttackBridge { units, bridge } => {
                self.u8(20);
                self.ids(units);
                self.u16(*bridge);
            }
            CommandKind::RepairBridge { units, bridge } => {
                self.u8(21);
                self.ids(units);
                self.u16(*bridge);
            }
            CommandKind::CancelItem { producer, item } => {
                self.u8(23);
                self.id(*producer);
                match item {
                    Product::Unit(d) => {
                        self.u8(0);
                        self.u16(d.0);
                    }
                    Product::Upgrade(u) => {
                        self.u8(1);
                        self.u16(u.0);
                    }
                }
            }
            CommandKind::CancelConstruction { site } => {
                self.u8(24);
                self.id(*site);
            }
            CommandKind::Sell { building } => {
                self.u8(25);
                self.id(*building);
            }
            CommandKind::Repair { units, target } => {
                self.u8(26);
                self.ids(units);
                self.id(*target);
            }
            CommandKind::BuyScience { science } => {
                self.u8(27);
                self.u16(science.0);
            }
        }
    }
}

pub(crate) struct Reader<'a> {
    pub(crate) b: &'a [u8],
    pub(crate) at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], DecodeError> {
        let end = self.at.checked_add(n).filter(|&e| e <= self.b.len()).ok_or(DecodeError::Truncated)?;
        let s = &self.b[self.at..end];
        self.at = end;
        Ok(s)
    }
    pub(crate) fn u8(&mut self) -> Result<u8, DecodeError> {
        Ok(self.take(1)?[0])
    }
    pub(crate) fn u16(&mut self) -> Result<u16, DecodeError> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    pub(crate) fn u32(&mut self) -> Result<u32, DecodeError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    pub(crate) fn u64(&mut self) -> Result<u64, DecodeError> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn i64(&mut self) -> Result<i64, DecodeError> {
        Ok(self.u64()? as i64)
    }
    pub(crate) fn bytes(&mut self) -> Result<&[u8], DecodeError> {
        let n = self.u32()? as usize;
        self.take(n)
    }
    pub(crate) fn text(&mut self) -> Result<String, DecodeError> {
        String::from_utf8(self.bytes()?.to_vec()).map_err(|_| DecodeError::BadUtf8)
    }
    pub(crate) fn faction(&mut self) -> Result<Faction, DecodeError> {
        match self.u8()? {
            0 => Ok(Faction::Eu),
            1 => Ok(Faction::Apa),
            2 => Ok(Faction::Gla),
            t => Err(DecodeError::BadTag(t)),
        }
    }
    fn id(&mut self) -> Result<EntityId, DecodeError> {
        Ok(EntityId { index: self.u32()?, generation: self.u32()? })
    }
    fn ids(&mut self) -> Result<Vec<EntityId>, DecodeError> {
        let n = self.u32()? as usize;
        // Bound the allocation by what the input can actually hold (8 bytes per id).
        if n > (self.b.len() - self.at) / 8 {
            return Err(DecodeError::Truncated);
        }
        (0..n).map(|_| self.id()).collect()
    }
    fn pos(&mut self) -> Result<Vec2, DecodeError> {
        Ok(Vec2::new(Fx(self.i64()?), Fx(self.i64()?)))
    }
    pub(crate) fn command(&mut self) -> Result<CommandKind, DecodeError> {
        Ok(match self.u8()? {
            0 => CommandKind::Move { units: self.ids()?, target: self.pos()? },
            1 => CommandKind::Gather { units: self.ids()?, pile: self.id()? },
            2 => CommandKind::Build { builder: self.id()?, def: DefId(self.u16()?), pos: self.pos()? },
            3 => CommandKind::Construct { units: self.ids()?, site: self.id()? },
            4 => CommandKind::Train { producer: self.id()?, def: DefId(self.u16()?) },
            5 => CommandKind::CancelTrain { producer: self.id()? },
            6 => CommandKind::Stop { units: self.ids()? },
            7 => CommandKind::Surrender,
            8 => CommandKind::Attack { units: self.ids()?, target: self.id()? },
            9 => CommandKind::AttackMove { units: self.ids()?, target: self.pos()? },
            10 => CommandKind::Deploy { units: self.ids()?, deployed: self.u8()? != 0 },
            11 => CommandKind::Power { slot: 0, at: self.pos()? },
            12 => CommandKind::Research { producer: self.id()?, upgrade: crate::defs::UpgradeId(self.u16()?) },
            13 => CommandKind::Garrison { units: self.ids()?, container: self.id()? },
            14 => CommandKind::Evacuate { container: self.id()? },
            15 => CommandKind::Power { slot: self.u8()?, at: self.pos()? },
            16 => CommandKind::Transform { units: self.ids()? },
            17 => CommandKind::Special { units: self.ids()?, target: self.id()? },
            18 => CommandKind::SetRally { producer: self.id()?, at: self.pos()? },
            19 => CommandKind::Ability { units: self.ids()?, slot: 0, aim: Aim::Here },
            20 => CommandKind::AttackBridge { units: self.ids()?, bridge: self.u16()? },
            21 => CommandKind::RepairBridge { units: self.ids()?, bridge: self.u16()? },
            22 => {
                let units = self.ids()?;
                let slot = self.u8()?;
                let aim = match self.u8()? {
                    0 => Aim::Here,
                    1 => Aim::Point(self.pos()?),
                    2 => Aim::Unit(self.id()?),
                    t => return Err(DecodeError::BadTag(t)),
                };
                CommandKind::Ability { units, slot, aim }
            }
            23 => {
                let producer = self.id()?;
                let item = match self.u8()? {
                    0 => Product::Unit(DefId(self.u16()?)),
                    1 => Product::Upgrade(UpgradeId(self.u16()?)),
                    t => return Err(DecodeError::BadTag(t)),
                };
                CommandKind::CancelItem { producer, item }
            }
            24 => CommandKind::CancelConstruction { site: self.id()? },
            25 => CommandKind::Sell { building: self.id()? },
            26 => CommandKind::Repair { units: self.ids()?, target: self.id()? },
            27 => CommandKind::BuyScience { science: ScienceId(self.u16()?) },
            t => return Err(DecodeError::BadTag(t)),
        })
    }
}
