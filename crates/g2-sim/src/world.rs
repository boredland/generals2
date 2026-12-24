use crate::ai::Ai;
use crate::command::{Command, CommandKind, Reject};
use crate::defs::{BuildingRole, Class, DefId, Effect, Faction, PowerKind, Rules, ScienceId, StatusKind, UpgradeId};
use crate::entity::{
    DeployState, Entities, Entity, EntityId, GatherPhase, Order, PlayerId, Product, Production, Route,
};
use crate::fixed::{Fx, Vec2};
use crate::flight::JET_ARRIVES;
use crate::map::{AiLevel, MapDef, MatchSetup};
use crate::rng::Pcg32;

/// Logic rate, matching SAGE's `BaseFps`.
pub const TICKS_PER_SECOND: u32 = 30;
/// Ticks between a command being issued and taking effect; leaves room for lockstep networking.
pub const INPUT_DELAY: u32 = 2;
/// What selling a building pays back, in percent of its price: Zero Hour's `SellPercentage`.
pub const SELL_PERCENT: i64 = 50;
/// How much of its full hit points a unit gets back each second at a building that trains it:
/// Zero Hour's war factory heals a vehicle in 5 s (`TimeForFullHeal = 5000`), its barracks a
/// squad in 2 s.
const VEHICLE_MEND_PERCENT: i32 = 20;
const INFANTRY_MEND_PERCENT: i32 = 50;
/// Distance tolerance for "has reached" checks, so units pushed apart by separation still arrive.
pub(crate) const SLACK: Fx = Fx::from_int(1);
/// Collectors a skirmish start's supply center comes with (`World::spawn_start_economy`): the
/// alpha's footage shows two working four seconds into a match.
const START_COLLECTORS: u32 = 2;
/// Armed units notice enemies this far beyond their weapon range (idle guard, attack-move).
const ACQUIRE: Fx = Fx::from_int(15);
/// A unit keeps its planned route while its target moves less than this from where the route
/// was planned: replanning a chase every tick would run an A* per attacker per tick.
const REPLAN: Fx = Fx::from_int(8);
/// Ticks ahead a ground unit looks for one it would walk into (1.5 s).
const STEER_HORIZON: i64 = 45;
/// Cost of a contact due now, in whole wanted steps strayed from (measured against 1 and 3:
/// 2 leaves the fewest units held up in play).
const STEER_WEIGHT: i64 = 2;
/// Steering's candidate steps: the wanted step turned by (cos, sin) in thousandths, halved
/// or not, and how far that strays from the wanted step in thousandths of its length. Each
/// angle is tried clockwise first, so two units meeting exactly head-on turn the same way
/// relative to themselves and pass. No turn beyond 45° and no stopping: with those, units
/// in a crowd at a choke dithered sideways or halted for good.
const STEER_STEPS: [(i64, i64, bool, i64); 8] = [
    (1000, 0, false, 0),
    (966, 259, false, 261),
    (966, -259, false, 261),
    (1000, 0, true, 500),
    (866, 500, false, 518),
    (866, -500, false, 518),
    (707, 707, false, 765),
    (707, -707, false, 765),
];
/// The `shooter` of shells from a general's power: no entity fired them. Never a live id
/// (generation `u32::MAX` is never reached), so `World::entity` finds nothing for it.
pub const POWER_SOURCE: EntityId = EntityId { index: u32::MAX, generation: u32::MAX };
/// A stealth unit that fires is revealed for this long: the alpha's `StealthDisableOnFire`
/// (2.5 s on every weapon).
pub const STEALTH_REVEAL_TICKS: u32 = 5 * TICKS_PER_SECOND / 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub faction: Faction,
    /// Chosen general; its modifiers apply to every cost and build time this player pays.
    pub general: Option<crate::defs::GeneralId>,
    pub credits: i64,
    pub power_supply: i32,
    pub power_drain: i32,
    pub defeated: bool,
    /// Per power slot (see `defs::powers`): the first tick it can be used again; `None` for an
    /// empty slot (slot 0 without a general power).
    pub power_ready: Vec<Option<u32>>,
    /// Researched upgrades, in ascending id order.
    pub upgrades: Vec<UpgradeId>,
    /// A stealth unit has hit one of this player's entities: they know stealth is in play.
    pub hit_by_stealth: bool,
    /// Perks slotted for this match, from `PlayerSetup::perks`.
    pub perks: Vec<crate::defs::PerkId>,
    /// Rank with the general, from `PlayerSetup::rank`: sets its power's level.
    pub rank: u8,
    /// Side, from `PlayerSetup::team`: 0 alone, else allied with every player of the same team.
    pub team: u8,
    /// What this match's kills were worth (`Rules::ranks`), and the general's points it brought
    /// that aren't spent yet.
    pub skill: u32,
    pub points: u32,
    /// What points were spent on, in ascending id order.
    pub sciences: Vec<ScienceId>,
}

/// Running totals for the end-of-match screen. Output only: nothing in the simulation reads
/// them, so they are not part of the state hash, but they are exact on every replay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Credits from collector deliveries and oil derricks.
    pub earned: i64,
    /// Credits paid for buildings and units, less refunds from cancels.
    pub spent: i64,
    pub units_built: u32,
    pub buildings_built: u32,
    /// Enemy units and buildings this player's fire destroyed.
    pub kills: u32,
    pub units_lost: u32,
    pub buildings_lost: u32,
    /// Tick the player was defeated on.
    pub defeated_at: Option<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    Rejected {
        player: PlayerId,
        reason: Reject,
    },
    /// A collector unloaded `credits` at `depot`. Output only: events never feed back into the
    /// simulation, so they are not part of the state hash.
    Delivered {
        player: PlayerId,
        depot: EntityId,
        credits: i64,
    },
    /// `shooter` hit `target` (standing at `at`) for `damage`; `killed` when that destroyed
    /// it; `splash` when the damage came from a shell's blast rather than direct fire. `by` is
    /// the shooter's player (a power's too), `victim` the target's owner. Output only, like
    /// `Delivered`.
    Hit {
        shooter: EntityId,
        target: EntityId,
        at: Vec2,
        damage: i32,
        killed: bool,
        splash: bool,
        /// What `target` was, for drawing what it leaves behind once it is swept away.
        target_def: DefId,
        by: PlayerId,
        victim: Option<PlayerId>,
    },
    /// An artillery shell left `shooter` at `from`; it lands at `at` on tick `lands`. Output
    /// only, for drawing the flight.
    Fired {
        shooter: EntityId,
        from: Vec2,
        at: Vec2,
        lands: u32,
        source: ShellSource,
    },
    /// A shell landed at `at` with blast `radius`; each unit it damaged is a `Hit`. Output only.
    Landed {
        at: Vec2,
        radius: Fx,
        source: ShellSource,
    },
    /// `player`'s production finished a `def` unit at `at`. Output only.
    Produced {
        player: PlayerId,
        def: DefId,
        at: Vec2,
    },
    /// `player` finished constructing a `def` building at `at`. Output only.
    Completed {
        player: PlayerId,
        def: DefId,
        at: Vec2,
    },
    /// `player` sold their `def` building at `at` for `credits`. Output only.
    Sold {
        player: PlayerId,
        def: DefId,
        at: Vec2,
        credits: i64,
    },
    /// `player` used their power in `slot` at `at`. Output only.
    PowerUsed {
        player: PlayerId,
        slot: u8,
        at: Vec2,
    },
    /// `player` finished researching `upgrade` at the building standing at `at`. Output only.
    Researched {
        player: PlayerId,
        upgrade: UpgradeId,
        at: Vec2,
    },
    /// `player`'s `unit`, standing at `at`, reached `rank` (1-3). Output only.
    Promoted {
        player: PlayerId,
        unit: EntityId,
        rank: u8,
        at: Vec2,
    },
    /// `player`'s `unit` got into `container` at `at`. Output only.
    Garrisoned {
        player: PlayerId,
        unit: EntityId,
        container: EntityId,
        at: Vec2,
    },
    /// `player`'s `unit` has done `act` to `target` at `at`. Output only.
    Done {
        player: PlayerId,
        unit: EntityId,
        target: EntityId,
        at: Vec2,
        act: crate::defs::Act,
    },
    /// `player`'s unit of def `from` at `at` turned into a `into` (the Battle Bus into its
    /// bunker). Output only.
    Transformed {
        player: PlayerId,
        from: DefId,
        into: DefId,
        at: Vec2,
    },
    /// `shooter` fired its special shot (`Def::special`) at `target` from `from` to `at`;
    /// its damage is a `Hit` on the same tick. Output only, for drawing it.
    SpecialFired {
        shooter: EntityId,
        target: EntityId,
        from: Vec2,
        at: Vec2,
    },
    /// `by`'s point defence, at `from`, shot down a missile at `at`. Output only.
    Intercepted {
        by: EntityId,
        from: Vec2,
        at: Vec2,
    },
    /// `player`'s area power in `slot` (`PowerKind::Field`) took effect at `at` over `radius`;
    /// `hostile` when it touches enemies (damage or a debuff), else it helps the player's own
    /// units. Its damage is a `Hit` per entity on the same tick. Output only.
    FieldLanded {
        player: PlayerId,
        slot: u8,
        at: Vec2,
        radius: Fx,
        hostile: bool,
    },
    /// `player`'s `unit` (a `def`) used its ability in `slot` (`Def::abilities`), aimed at
    /// `at` (where it stood, for one used in place). Output only.
    AbilityUsed {
        player: PlayerId,
        unit: EntityId,
        def: DefId,
        slot: u8,
        at: Vec2,
    },
    /// `by` fired directly at bridge `bridge` from `from`, hitting it at `at` for `damage`.
    /// Output only.
    BridgeHit {
        bridge: u16,
        from: Vec2,
        at: Vec2,
        damage: i32,
        by: PlayerId,
    },
    /// Bridge `bridge`'s deck fell, centred at `at`, to `by`'s fire. Output only.
    BridgeDown {
        bridge: u16,
        at: Vec2,
        by: PlayerId,
    },
    /// Bridge `bridge`'s deck is open again after a repair. Output only.
    BridgeUp {
        bridge: u16,
    },
    /// `player` spent a general's point on `science`. Output only.
    Learnt {
        player: PlayerId,
        science: ScienceId,
    },
    /// `player` reached `rank` in this match (`Rules::ranks`). Output only.
    Ranked {
        player: PlayerId,
        rank: u8,
    },
    /// `player` was paid `credits` for what they destroyed at `at`. Output only.
    Bounty {
        player: PlayerId,
        credits: i64,
        at: Vec2,
    },
}

/// What sent a shell, for drawing it: the weapon of a unit def (which outlives the shooter,
/// gone or packed up by the time it lands) or a player's power. Output only: not hashed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellSource {
    /// A unit of this def, deployed (its `deploy` weapon) or not.
    Gun { def: DefId, deployed: bool },
    /// `player`'s power in `slot`.
    Power { player: PlayerId, slot: u8 },
    /// What a destroyed unit of this def set off (`Def::blast`).
    Blast { def: DefId },
    /// What a unit of this def threw or set with its ability in `slot` (`Def::abilities`).
    Ability { def: DefId, slot: u8 },
}

/// An artillery shell in flight. Part of the state hash, except `source`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShellInFlight {
    pub shooter: EntityId,
    pub owner: PlayerId,
    pub from: Vec2,
    pub at: Vec2,
    /// Tick it was fired on, and the tick on which it lands.
    pub fired: u32,
    pub lands: u32,
    pub damage: i32,
    pub bonus: [i32; 4],
    pub radius: Fx,
    /// Extra damage against a building with units inside when the shell lands.
    pub garrison_bonus: i32,
    /// As its weapon's (`Weapon::kind`, `Weapon::outer`).
    pub kind: Option<crate::defs::DamageKind>,
    pub outer: Option<crate::defs::Outer>,
    pub source: ShellSource,
}

impl ShellInFlight {
    pub fn burst(&self) -> crate::defs::Burst {
        crate::defs::Burst {
            damage: self.damage,
            bonus: self.bonus,
            radius: self.radius,
            kind: self.kind,
            outer: self.outer,
        }
    }
}

/// A lingering toxin cloud from a missile power. Part of the state hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cloud {
    pub owner: PlayerId,
    pub at: Vec2,
    pub radius: Fx,
    /// Damage each second to every enemy ground unit and building within `radius`.
    pub damage: i32,
    pub kind: Option<crate::defs::DamageKind>,
    /// The cloud is active from `from` and gone at `until`.
    pub from: u32,
    pub until: u32,
}

/// An area power on its way (`PowerKind::Field`): it takes effect at `at` on tick `lands`.
/// Part of the state hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingField {
    pub owner: PlayerId,
    pub slot: u8,
    pub at: Vec2,
    pub lands: u32,
    pub field: crate::defs::Field,
}

/// A blast on its way (`Def::blast`, a special shot's, a power's bomb or shell): it goes off at
/// `at` on tick `lands`, for `owner`. Part of the state hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingBlast {
    pub shooter: EntityId,
    pub owner: PlayerId,
    pub source: ShellSource,
    pub at: Vec2,
    /// `u32::MAX`: when its shooter says so.
    pub lands: u32,
    pub blast: crate::defs::Blast,
    /// What it is stuck to: it goes where that goes, and with it.
    pub on: Option<EntityId>,
    /// The tick it is fired on and where from, for drawing it; not hashed.
    pub launch: Option<(u32, Vec2)>,
}

pub struct World {
    pub rules: &'static Rules,
    pub map: MapDef,
    pub(crate) tick: u32,
    pub(crate) rng: Pcg32,
    pub(crate) players: Vec<Player>,
    pub(crate) entities: Entities,
    pending: Vec<Command>,
    pub(crate) events: Vec<Event>,
    pub(crate) ai: Vec<Option<Ai>>,
    /// Every human command processed so far, in processing order. AI commands are excluded:
    /// replays re-run the AI, so recording them would apply them twice.
    log: Vec<Command>,
    /// `(tick, state_hash)` taken before stepping every `HASH_INTERVAL`-th tick.
    checkpoints: Vec<(u32, u64)>,
    /// Blocked cells, rebuilt whenever the set of statics changes. A pure function of hashed
    /// state (static entities and the map), so it needs no hash of its own.
    pub(crate) nav: crate::nav::Grid,
    /// Hash of the statics the grid was built from; when it changes, every unit replans.
    nav_key: u64,
    /// `(shooter, shooter's owner, target, damage, splash)` fired this tick, applied together
    /// by `resolve_shots`. The owner travels with the shot because a shell's gun may be gone
    /// by the time it lands. Empty between ticks, so it needs no hash.
    pub(crate) shots: Vec<(EntityId, PlayerId, EntityId, i32, bool)>,
    /// Interference and marks dealt this tick, applied with the shots. Empty between ticks.
    touches: Vec<(EntityId, Touch)>,
    /// What units have done with their hands this tick (`Act`): who, to what.
    pub(crate) acts: Vec<(EntityId, EntityId, crate::defs::Act)>,
    /// Shells in flight, in firing order.
    pub(crate) shells: Vec<ShellInFlight>,
    /// Toxin clouds, in order of creation.
    pub(crate) clouds: Vec<Cloud>,
    /// Area powers still to take effect, in order of use.
    pub(crate) fields: Vec<PendingField>,
    /// Blasts still to go off, in order of setting off.
    pub(crate) blasts: Vec<PendingBlast>,
    /// Unit abilities' traps lying in wait (`crate::ability::Trap`), in order of setting.
    pub(crate) traps: Vec<crate::ability::Trap>,
    /// Men, mines and buildings on their way, in order of use (`crate::powers`).
    pub(crate) drops: Vec<crate::powers::PendingDrop>,
    pub(crate) beams: Vec<crate::powers::Beam>,
    /// What each player sees and has explored (index = player). Updated every tick before
    /// units act, so targeting only ever uses what is visible at the start of the tick.
    pub(crate) visions: Vec<crate::fog::Vision>,
    /// Per-player totals (index = player), output only.
    pub(crate) stats: Vec<Stats>,
    /// The mission in play (`crate::mission`); `None` in a skirmish.
    pub(crate) mission: Option<crate::mission::Run>,
    /// Hit points and fallen decks of the map's bridges (`crate::bridge`).
    pub(crate) bridges: crate::bridge::Bridges,
    /// Ground units that steer around each other, as the tick's unit updates began, sorted by
    /// `x` then id (`steer`), and the widest radius plus the farthest any walks in the
    /// horizon. Rebuilt every tick from hashed state, so they need no hash.
    bodies: Vec<Body>,
    body_reach: Fx,
}

/// The reach of a packed gun: less than any distance.
const NO_REACH: Fx = Fx::from_int(-1_000);

/// What a weapon does to its target other than harm it.
#[derive(Clone, Copy, Debug)]
enum Touch {
    /// This much interference (`World::subdue`).
    Subdue(i32),
    Mark(crate::defs::StatusEffect),
}

/// A ground unit others steer around: where it stood and walked as the tick began.
#[derive(Clone, Copy, Debug)]
struct Body {
    id: EntityId,
    pos: Vec2,
    vel: Vec2,
    radius: Fx,
}

impl World {
    pub fn new(setup: &MatchSetup, rules: &'static Rules) -> World {
        World::begin(setup, rules, None)
    }

    /// A match of mission `id`: the mission places every side's forces instead of the
    /// skirmish's command center and constructor at each start. `setup` seats its sides
    /// (`Mission::setup`).
    pub fn with_mission(
        setup: &MatchSetup,
        rules: &'static Rules,
        id: crate::mission::MissionId,
        difficulty: crate::mission::Difficulty,
    ) -> World {
        World::begin(setup, rules, Some((id, difficulty)))
    }

    /// `new` or `with_mission`, as `mission` says: how replays start their match.
    pub fn begin(
        setup: &MatchSetup,
        rules: &'static Rules,
        mission: Option<(crate::mission::MissionId, crate::mission::Difficulty)>,
    ) -> World {
        if let Some((id, _)) = mission {
            assert!(rules.missions[id.0 as usize].seats(&setup.players), "the setup doesn't seat mission {}", id.0);
        }
        // The onslaught has no base, so it needs no start of its own.
        assert!(
            setup
                .players
                .iter()
                .enumerate()
                .all(|(i, p)| i < setup.map.spawns.len() || p.ai == Some(AiLevel::Onslaught)),
            "map has fewer spawns than players"
        );
        for p in &setup.players {
            if let Some(g) = p.general {
                assert_eq!(
                    rules.general(g).faction,
                    p.faction,
                    "general {} is not {:?}",
                    rules.general(g).name,
                    p.faction
                );
            }
            assert!(
                p.perks.iter().all(|k| p.general.is_some_and(|g| rules.general(g).perks.contains(k))),
                "perks {:?} are not all the general's",
                p.perks
            );
        }
        let mut world = World {
            rules,
            map: setup.map.clone(),
            tick: 0,
            rng: Pcg32::new(setup.seed, 0),
            players: Vec::new(),
            bridges: crate::bridge::Bridges::new(&setup.map.bridges, rules.hp_scale),
            entities: Entities::default(),
            pending: Vec::new(),
            events: Vec::new(),
            ai: Vec::new(),
            log: Vec::new(),
            nav: crate::nav::Grid::default(),
            nav_key: u64::MAX,
            shots: Vec::new(),
            touches: Vec::new(),
            acts: Vec::new(),
            shells: Vec::new(),
            clouds: Vec::new(),
            fields: Vec::new(),
            blasts: Vec::new(),
            traps: Vec::new(),
            drops: Vec::new(),
            beams: Vec::new(),
            visions: setup.players.iter().map(|_| crate::fog::Vision::new(setup.map.width, setup.map.height)).collect(),
            stats: vec![Stats::default(); setup.players.len()],
            checkpoints: Vec::new(),
            mission: None,
            bodies: Vec::new(),
            body_reach: Fx::ZERO,
        };
        for &(pos, amount) in &setup.map.supply_piles {
            world.spawn_neutral(rules.supply_pile(), pos, amount);
        }
        for &(pos, reserve) in &setup.map.oil_wells {
            world.spawn_neutral(rules.oil_well(), pos, reserve);
        }
        for &(pos, radius) in &setup.map.civilians {
            if let Some(def) = rules.civilian_for(radius) {
                world.spawn_neutral(def, pos, 0);
            }
        }
        for (i, p) in setup.players.iter().enumerate() {
            let owner = PlayerId(i as u8);
            world.players.push(Player {
                faction: p.faction,
                general: p.general,
                credits: p.starting_credits,
                power_supply: 0,
                power_drain: 0,
                defeated: false,
                // A power that needs a building starts unavailable: a finished one charges it
                // (the starting command center, from the first tick: `update_power_sites` below).
                power_ready: crate::defs::powers(rules, p.faction, p.general, p.rank, &p.perks, &[])
                    .iter()
                    .map(|pw| pw.filter(|pw| pw.requires.is_none()).map(|pw| pw.first_ticks))
                    .collect(),
                upgrades: Vec::new(),
                hit_by_stealth: false,
                perks: p.perks.clone(),
                rank: p.rank,
                team: p.team,
                skill: 0,
                points: rules.ranks.iter().filter(|r| r.0 == 0).map(|r| r.1).sum(),
                sciences: Vec::new(),
            });
            world.ai.push(p.ai.map(|level| Ai::new(owner, level, mission.is_some())));
            // The onslaught has no base: its waves are all there is of it. A mission places
            // every side's forces itself.
            if p.ai == Some(AiLevel::Onslaught) || mission.is_some() {
                continue;
            }
            let spawn = setup.map.spawns[i];
            let cc = rules.command_center(p.faction);
            let cc_id = world.spawn_owned(cc, owner, spawn);
            let dozer = rules.starting_constructor(p.faction);
            let offset = rules.def(cc).radius + rules.def(dozer).radius + SLACK;
            let offset = offset * world.toward_centre(spawn);
            world.spawn_owned(dozer, owner, world.map.clamp(spawn + Vec2::new(Fx::ZERO, offset)));
            debug_assert!(world.entities.get(cc_id).is_some());
            if rules.economy.head_start {
                world.spawn_start_economy(owner, p.faction, spawn);
            }
        }
        if let Some((id, difficulty)) = mission {
            world.start_mission(id, difficulty);
        }
        world.update_power();
        world.update_power_sites();
        world.update_vision();
        world
    }

    /// A skirmish start's economy, as the alpha's: its matches open with a supply center
    /// standing beside the command center and `START_COLLECTORS` collectors already working
    /// (the archived footage shows "Harvesters: 2/5" four seconds into an APA match, 2/8 for
    /// the GLA), which its supply center's 70 s and $1,990 make the only workable opening.
    /// Placed toward the nearest pile, as the AI places its first one.
    fn spawn_start_economy(&mut self, owner: PlayerId, faction: Faction, home: Vec2) {
        let depot = self.rules.supply_center(faction);
        let toward = self.nearest_pile(home).and_then(|p| self.entity(p)).map_or(home, |p| p.pos);
        let Some(pos) = crate::ai::find_spot_toward(self, depot, home, toward) else { return };
        let id = self.spawn_owned(depot, owner, pos);
        let d = self.rules.def(depot);
        let Some(&collector) = d.produces.iter().find(|&&u| self.rules.def(u).collector().is_some()) else { return };
        let cr = self.rules.def(collector).radius;
        let out = (d.radius + cr + SLACK) * self.toward_centre(pos);
        for k in 0..START_COLLECTORS as i64 {
            let across = (cr + Fx::ONE) * Fx::from_int(2 * k - 1);
            let unit = self.spawn_owned(collector, owner, self.map.clamp(pos + Vec2::new(across, out)));
            if let Some(pile) = self.nearest_pile(pos) {
                let u = self.entities.get_mut(unit).unwrap();
                u.home = Some(id);
                u.order = Order::Gather { pile, phase: GatherPhase::ToPile };
            }
        }
    }

    fn blank_entity(id: EntityId, def: DefId, hp: i32, pos: Vec2) -> Entity {
        Entity {
            id,
            def,
            owner: None,
            pos,
            hp,
            order: Order::Idle,
            cargo: 0,
            construction: None,
            queue: Vec::new(),
            resource: 0,
            on_well: None,
            home: None,
            powered: false,
            income_ticks: 0,
            cooldown: 0,
            clip_spent: 0,
            streak: 0,
            streak_until: 0,
            deploy: DeployState::Packed,
            last_hit: None,
            experience: 0,
            inside: None,
            revealed_until: None,
            cloaked_until: None,
            scrambled: false,
            special_at: 0,
            ability_at: [0; crate::defs::MAX_ABILITIES],
            rally: None,
            route: Route::default(),
            vel: Vec2::ZERO,
            statuses: Vec::new(),
            decoy_until: None,
            subdued: 0,
            guard_at: 0,
            busy_until: 0,
            second_at: 0,
            flight: None,
        }
    }

    fn spawn_neutral(&mut self, def: DefId, pos: Vec2, resource: i64) -> EntityId {
        let hp = self.rules.def(def).hp;
        self.entities.spawn(|id| Entity { resource, ..Self::blank_entity(id, def, hp, pos) })
    }

    /// At full health, including any health upgrades the owner already researched.
    pub(crate) fn spawn_owned(&mut self, def: DefId, owner: PlayerId, pos: Vec2) -> EntityId {
        let hp = self.max_hp_of(Some(owner), def);
        self.entities.spawn(|id| Entity { owner: Some(owner), ..Self::blank_entity(id, def, hp, pos) })
    }

    /// `+1` or `-1`: the vertical direction from `pos` toward the map centre. Units spawn on
    /// that side of their building, so starts that mirror each other produce mirrored units.
    fn toward_centre(&self, pos: Vec2) -> Fx {
        if pos.y * Fx::from_int(2) > self.map.height { -Fx::ONE } else { Fx::ONE }
    }

    /// `player`'s start, if the map has one for them. An `Onslaught` player beyond the map's
    /// starts (co-op: every start holds a defender) has none; its waves come from
    /// `onslaught_origin`.
    pub fn start(&self, player: PlayerId) -> Option<Vec2> {
        self.map.spawns.get(player.0 as usize).copied()
    }

    /// Where a startless onslaught's waves appear: of the map's corners and edge midpoints (20
    /// in from the edge, on open ground), the one farthest from the nearest defender's start,
    /// so every base is about as far from it as the map allows. On Crater Ridge's diagonal
    /// starts that is a free corner, the same walk from both. A function of the setup alone.
    pub fn onslaught_origin(&self) -> Vec2 {
        let (w, h, inset) = (self.map.width, self.map.height, Fx::from_int(20));
        let (xs, ys) = ([inset, w / Fx::from_int(2), w - inset], [inset, h / Fx::from_int(2), h - inset]);
        let starts: Vec<Vec2> = (0..self.players.len())
            .map(|i| PlayerId(i as u8))
            .filter(|&p| self.ai_level(p) != Some(AiLevel::Onslaught))
            .filter_map(|p| self.start(p))
            .collect();
        let gap = |p: Vec2| starts.iter().map(|s| s.distance(p)).min().unwrap_or(Fx::ZERO);
        ys.iter()
            .flat_map(|&y| xs.iter().map(move |&x| Vec2::new(x, y)))
            .filter(|&p| p != Vec2::new(xs[1], ys[1]) && self.map.walkable(p))
            .max_by_key(|&p| (gap(p), std::cmp::Reverse((p.x, p.y))))
            .unwrap_or(Vec2::new(xs[1], ys[1]))
    }

    // ---- queries -------------------------------------------------------------------------

    pub fn tick(&self) -> u32 {
        self.tick
    }

    pub fn players(&self) -> &[Player] {
        &self.players
    }

    pub fn player(&self, id: PlayerId) -> &Player {
        &self.players[id.0 as usize]
    }

    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.iter()
    }

    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(id)
    }

    /// Events produced by the most recent `step`.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Artillery shells in the air, in firing order.
    pub fn shells(&self) -> &[ShellInFlight] {
        &self.shells
    }

    /// Toxin clouds, active and still to come.
    pub fn clouds(&self) -> &[Cloud] {
        &self.clouds
    }

    /// Area powers used and still to take effect.
    pub fn fields(&self) -> &[PendingField] {
        &self.fields
    }

    /// Match totals for player `id`.
    pub fn stats(&self, id: PlayerId) -> &Stats {
        &self.stats[id.0 as usize]
    }

    /// The match so far as a replay: setup, human commands and hash checkpoints. Any driver
    /// (client, tools, tests) can save this; `verify_replay` re-simulates it to `tick()`.
    pub fn replay(&self, setup: &MatchSetup) -> crate::replay::Replay {
        crate::replay::Replay {
            map: self.map.name.to_owned(),
            map_fingerprint: Some(self.map.fingerprint()),
            seed: setup.seed,
            players: setup.players.clone(),
            length_ticks: self.tick,
            commands: self.log.clone(),
            hashes: self.checkpoints.clone(),
            mission: self.mission.as_ref().map(|m| (m.id, m.difficulty)),
        }
    }

    /// The newest hash checkpoint, `(tick, hash)`: taken before that tick was stepped.
    pub fn last_checkpoint(&self) -> Option<(u32, u64)> {
        self.checkpoints.last().copied()
    }

    pub fn is_ai(&self, player: PlayerId) -> bool {
        self.ai.get(player.0 as usize).is_some_and(Option::is_some)
    }

    /// The built-in AI's level for `player`; `None` for a human.
    pub fn ai_level(&self, player: PlayerId) -> Option<AiLevel> {
        self.ai.get(player.0 as usize).and_then(|a| a.as_ref()).map(|a| a.level())
    }

    /// Whether `a` and `b` are on one side: the same player, or players of the same non-zero
    /// team. Allies never shoot or splash each other, see what the other sees, and win together.
    pub fn allied(&self, a: PlayerId, b: PlayerId) -> bool {
        a == b || {
            let team = |p: PlayerId| self.players.get(p.0 as usize).map_or(0, |p| p.team);
            team(a) != 0 && team(a) == team(b)
        }
    }

    /// Whether an entity owned by `owner` (`None`: neutral) is an enemy of `player`.
    pub fn hostile(&self, player: PlayerId, owner: Option<PlayerId>) -> bool {
        owner.is_some_and(|o| !self.allied(player, o))
    }

    /// The last side standing, once every other side is defeated: its first player still in
    /// the game. Everyone on that side has won (`won`), the fallen too, as in Generals. In a
    /// mission, the mission's result decides: the player (slot 0) on a win, the first enemy on
    /// a loss.
    pub fn winner(&self) -> Option<PlayerId> {
        if let Some(run) = &self.mission {
            return run.result.map(|won| if won { crate::mission::PLAYER } else { PlayerId(1) });
        }
        let mut alive = (0..self.players.len()).map(|i| PlayerId(i as u8)).filter(|&p| !self.player(p).defeated);
        let first = alive.next()?;
        alive.all(|p| self.allied(first, p)).then_some(first)
    }

    /// Whether `player`'s side won the match.
    pub fn won(&self, player: PlayerId) -> bool {
        self.winner().is_some_and(|w| self.allied(w, player))
    }

    /// Collectors bound to `center` plus collectors queued there.
    pub fn depot_load(&self, center: EntityId) -> u32 {
        let bound = self.entities.iter().filter(|e| e.home == Some(center)).count();
        let queued = self.entities.get(center).map_or(0, |c| {
            c.queue.iter().filter_map(|p| p.unit()).filter(|&d| self.rules.def(d).collector().is_some()).count()
        });
        (bound + queued) as u32
    }

    /// Whether `player` has researched `upgrade` or has it in any production queue.
    pub fn researched_or_queued(&self, player: PlayerId, upgrade: UpgradeId) -> bool {
        self.player(player).upgrades.contains(&upgrade)
            || self
                .entities
                .iter()
                .any(|e| e.owner == Some(player) && e.queue.iter().any(|p| p.item == Product::Upgrade(upgrade)))
    }

    /// Effects on `player`'s `def`: their finished upgrades', then their slotted perks'.
    pub fn effects(&self, player: PlayerId, def: DefId) -> impl Iterator<Item = Effect> + '_ {
        let p = self.player(player);
        let upgrades = p.upgrades.iter().flat_map(|&u| self.rules.upgrade(u).effects.iter());
        let perks = p.perks.iter().flat_map(|&k| self.rules.perk(k).effects.iter());
        upgrades.chain(perks).filter(move |&&(d, _)| d == def).map(|&(_, e)| e)
    }

    /// `player`'s powers by slot: their general's (at their rank's level, as their perks tune
    /// it; `None` without one), then their faction's support powers.
    pub fn powers_of(&self, player: PlayerId) -> Vec<Option<crate::defs::Power>> {
        let p = self.player(player);
        crate::defs::powers(self.rules, p.faction, p.general, p.rank, &p.perks, &p.sciences)
    }

    /// What `maker` (a factory def, or a constructor def) offers `player`: its own list, with
    /// their general's units, and in a mission only what their side may build (`Side::builds`).
    pub fn offers_of(&self, player: PlayerId, maker: DefId) -> Vec<DefId> {
        let mut offers = self.rules.offers_for(self.player(player).general, maker);
        if let Some(list) = self.mission.as_ref().and_then(|m| m.def.sides.get(player.0 as usize)?.builds) {
            offers.retain(|d| list.contains(d));
        }
        offers
    }

    /// `player`'s power in `slot`, if they have one there.
    pub fn power_in(&self, player: PlayerId, slot: u8) -> Option<crate::defs::Power> {
        self.powers_of(player).get(slot as usize).copied().flatten()
    }

    /// Ticks until `player` can use `slot` (0: now); `None` for an empty slot, or one whose
    /// required building the player doesn't have.
    pub fn power_wait(&self, player: PlayerId, slot: u8) -> Option<u32> {
        let ready = self.player(player).power_ready.get(slot as usize).copied().flatten()?;
        let bought = self.power_in(player, slot).filter(|p| p.science.is_some() && p.requires.is_some());
        if bought.is_some_and(|p| self.power_site(player, &p).is_none()) {
            return None;
        }
        Some(ready.saturating_sub(self.tick))
    }

    /// Charges or disables the powers that need a building: one whose required building
    /// `player` now has a finished copy of, and had none before, starts charging; one whose
    /// last copy is gone becomes unavailable. On a grid (`Economy::grid`) it charges only while
    /// one of them is at work. Those a science buys keep their own time.
    fn update_power_sites(&mut self) {
        for p in 0..self.players.len() {
            let player = PlayerId(p as u8);
            // A faction's command-center powers sit next to each other, so remembering the
            // last building looked for scans for each one once.
            let mut last: Option<(DefId, (bool, bool))> = None;
            for (slot, power) in self.powers_of(player).into_iter().enumerate() {
                let power = power.filter(|pw| pw.science.is_none());
                let Some((power, def)) = power.and_then(|pw| Some((pw, pw.requires?))) else { continue };
                let (has, works) = match last {
                    Some((d, has)) if d == def => has,
                    _ => {
                        let has = self
                            .entities
                            .iter()
                            .filter(|e| e.owner == Some(player) && e.def == def && e.is_complete() && e.hp > 0)
                            .fold((false, false), |(_, works), e| (true, works || (e.powered && !e.stunned())));
                        last = Some((def, has));
                        has
                    }
                };
                let ready = &mut self.players[p].power_ready[slot];
                match (has, *ready) {
                    (true, None) => *ready = Some(self.tick + power.first_ticks),
                    (false, Some(_)) => *ready = None,
                    (true, Some(t)) if self.rules.economy.grid && !works && t > self.tick => *ready = Some(t + 1),
                    _ => {}
                }
            }
        }
    }

    /// Maximum hit points: the def's, plus any health upgrades its owner researched and its
    /// rank's extra health.
    pub fn max_hp(&self, e: &Entity) -> i32 {
        let base = self.max_hp_of(e.owner, e.def);
        match (self.rank(e) as usize, self.rules.def(e.def).veterancy) {
            (0, _) | (_, None) => base,
            (n, Some(v)) => match v.gains {
                Some(g) => (base as i64 * g.health[n - 1] as i64 / 100) as i32,
                None => base + v.health,
            },
        }
    }

    /// A fresh entity's maximum hit points: the def's plus its owner's health upgrades.
    fn max_hp_of(&self, owner: Option<PlayerId>, def: DefId) -> i32 {
        let extra = owner.map_or(0, |o| {
            self.effects(o, def)
                .map(|x| match x {
                    Effect::Health { add } => add,
                    _ => 0,
                })
                .sum()
        });
        self.rules.def(def).hp + extra
    }

    /// 0 for a recruit, then 1-3 (the alpha's veteran ranks) as experience reaches each of its
    /// def's thresholds. Always 0 for defs without veterancy.
    pub fn rank(&self, e: &Entity) -> u8 {
        rank_for(self.rules.def(e.def).veterancy, e.experience)
    }

    /// `w` as `owner`'s upgrades leave it for a `def`: damage and fire rate. Percentages of a
    /// kind add up, so the result does not depend on research order.
    fn upgraded_weapon(&self, owner: PlayerId, def: DefId, mut w: crate::defs::Weapon) -> crate::defs::Weapon {
        let (mut all, mut vs, mut cooldown, mut any) = (0, [0; 4], 0, false);
        for x in self.effects(owner, def) {
            match x {
                Effect::Damage { percent, against: None } => all += percent - 100,
                Effect::Damage { percent, against: Some(a) } => vs[a as usize] += percent - 100,
                Effect::ShellDamage { percent } if w.shell.is_some() => all += percent - 100,
                Effect::Cooldown { percent } => cooldown += percent as i32 - 100,
                _ => continue,
            }
            any = true;
        }
        if !any {
            return w;
        }
        let damage = w.damage * (100 + all) / 100;
        for (a, bonus) in w.bonus.iter_mut().enumerate() {
            *bonus = (w.damage + *bonus) * (100 + all + vs[a]) / 100 - damage;
        }
        w.damage = damage;
        w.cooldown_ticks = (w.cooldown_ticks as i32 * (100 + cooldown) / 100).max(1) as u32;
        w
    }

    /// `w` as unit `e` fires it: its owner's upgrades, then a rank-3 unit's faster fire, then a
    /// skirmish Easy AI's slower fire (80% of the rate, so 125% of the cooldown), then its
    /// damage status (a Supply Drop's buff, Faulty Construction's debuff).
    pub(crate) fn unit_weapon(&self, e: &Entity, w: crate::defs::Weapon) -> crate::defs::Weapon {
        if w.kind.is_some() {
            return self.tuned_weapon(e, w);
        }
        let mut w = match e.owner {
            Some(owner) => self.upgraded_weapon(owner, e.def, w),
            None => w,
        };
        if let Some(v) = self.rules.def(e.def).veterancy.filter(|_| self.rank(e) >= 3) {
            w.cooldown_ticks = (w.cooldown_ticks * v.cooldown_percent / 100).max(1);
        }
        if e.owner.is_some_and(|o| self.handicapped(o)) {
            w.cooldown_ticks = w.cooldown_ticks * 5 / 4;
        }
        let percent = e.status_percent(StatusKind::Damage);
        if percent != 100 {
            let damage = w.damage * percent / 100;
            for bonus in &mut w.bonus {
                *bonus = (w.damage + *bonus) * percent / 100 - damage;
            }
            w.damage = damage;
        }
        w
    }

    /// `unit_weapon` for one with a `kind`, as Zero Hour's `WeaponBonus` works: every bonus of
    /// one sort (its owner's upgrades, its rank, a damage status, an Easy AI's 80% rate of
    /// fire) adds up, then damage and range are multiplied by theirs and the times between
    /// shots divided by the rate.
    fn tuned_weapon(&self, e: &Entity, mut w: crate::defs::Weapon) -> crate::defs::Weapon {
        let (mut damage, mut rate, mut range) = (100, 100, 100);
        // Of a crowd only those still standing fire.
        let (crowd, max) = (self.rules.def(e.def).crowd as i64, self.max_hp(e).max(1) as i64);
        if crowd > 0 {
            w.damage = (w.damage as i64 * ((e.hp as i64 * crowd + max - 1) / max) / crowd) as i32;
        }
        if let Some(owner) = e.owner {
            for x in self.effects(owner, e.def) {
                match x {
                    Effect::Damage { percent, against: None } => damage += percent - 100,
                    Effect::Rate { percent } => rate += percent - 100,
                    Effect::Range { percent } => range += percent - 100,
                    _ => {}
                }
            }
            if self.handicapped(owner) {
                rate -= 20;
            }
        }
        if let (rank @ 1.., Some(g)) = (self.rank(e) as usize, self.rules.def(e.def).veterancy.and_then(|v| v.gains)) {
            damage += g.damage[rank - 1] - 100;
            rate += g.rate[rank - 1] - 100;
        }
        damage += e.status_percent(StatusKind::Damage) - 100;
        rate += e.status_percent(StatusKind::Rate) - 100;
        rate += e.spun(&w, self.tick) - 100;
        let (damage, rate, range) = (damage.max(0) as i64, rate.max(1) as u32, range.max(0) as i64);
        let scaled = |v: i32| (v as i64 * damage / 100) as i32;
        let faster = |t: u32| (t * 100 / rate).max(1);
        w.damage = scaled(w.damage);
        w.outer = w.outer.map(|o| crate::defs::Outer { damage: scaled(o.damage), ..o });
        w.cooldown_ticks = faster(w.cooldown_ticks);
        w.clip = w.clip.map(|c| crate::defs::Clip { reload_ticks: faster(c.reload_ticks), ..c });
        w.range = Fx(w.range.0 * range / 100);
        w.air_range = w.air_range.map(|r| Fx(r.0 * range / 100));
        w
    }

    /// Whether `player` is a skirmish Easy AI, playing with Zero Hour's Easy handicaps.
    pub(crate) fn handicapped(&self, player: PlayerId) -> bool {
        self.ai.get(player.0 as usize).and_then(|a| a.as_ref()).is_some_and(|a| a.handicapped())
    }

    pub fn nearest_pile(&self, from: Vec2) -> Option<EntityId> {
        self.nearest(from, |e| matches!(self.rules.def(e.def).class, Class::SupplyPile) && e.resource > 0)
    }

    fn nearest(&self, from: Vec2, pred: impl Fn(&Entity) -> bool) -> Option<EntityId> {
        let mut best: Option<(Fx, EntityId)> = None;
        for e in self.entities.iter().filter(|e| pred(e)) {
            let d = e.pos.distance(from);
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, e.id));
            }
        }
        best.map(|(_, id)| id)
    }

    fn find_depot(&self, player: PlayerId, near: Vec2) -> Option<EntityId> {
        self.depot_for(player, near, None)
    }

    /// The nearest complete supply center of `player` with room under its collector cap; the
    /// collector's own `home` always has room for it, since it already counts there.
    fn depot_for(&self, player: PlayerId, near: Vec2, home: Option<EntityId>) -> Option<EntityId> {
        self.nearest(near, |e| {
            e.owner == Some(player)
                && e.is_complete()
                && matches!(self.rules.def(e.def).role(), Some(BuildingRole::SupplyCenter { collector_cap })
                    if home == Some(e.id) || self.depot_load(e.id) < collector_cap)
        })
    }

    /// Validates a foundation position. Oil derricks snap onto the free well they cover.
    pub fn check_placement(&self, def: DefId, pos: Vec2) -> Result<(Vec2, Option<EntityId>), Reject> {
        let d = self.rules.def(def);
        let Some(role) = d.role() else { return Err(Reject::CannotBuild) };
        if let BuildingRole::OilDerrick { .. } = role {
            let well = self
                .nearest(pos, |e| {
                    matches!(self.rules.def(e.def).class, Class::OilWell)
                        && e.resource > 0
                        && e.pos.distance(pos) <= d.radius
                        && !self.entities.iter().any(|o| o.on_well == Some(e.id))
                })
                .ok_or(Reject::InvalidPlacement)?;
            return Ok((self.entities.get(well).unwrap().pos, Some(well)));
        }
        let r = d.radius;
        let inside = pos.x - r >= Fx::ZERO
            && pos.y - r >= Fx::ZERO
            && pos.x + r <= self.map.width
            && pos.y + r <= self.map.height;
        let depot = matches!(role, BuildingRole::SupplyCenter { .. });
        let blocked = self.entities.iter().any(|e| {
            let od = self.rules.def(e.def);
            let border = if depot && matches!(od.class, Class::SupplyPile) {
                self.rules.economy.supply_border
            } else {
                Fx::ZERO
            };
            !od.is_unit() && e.pos.distance(pos) < od.radius + r + border
        });
        if !inside || blocked || self.map.terrain_within(pos, r) {
            return Err(Reject::InvalidPlacement);
        }
        Ok((pos, None))
    }

    // ---- input ---------------------------------------------------------------------------

    /// Schedules a player command `INPUT_DELAY` ticks ahead and returns it for recording.
    pub fn submit(&mut self, player: PlayerId, kind: CommandKind) -> Command {
        let cmd = Command { tick: self.tick + INPUT_DELAY, player, kind };
        self.pending.push(cmd.clone());
        cmd
    }

    /// Schedules a command at its own tick (replays). Commands for past ticks run next step.
    pub fn schedule(&mut self, cmd: Command) {
        self.pending.push(cmd);
    }

    // ---- simulation ----------------------------------------------------------------------

    pub fn step(&mut self) {
        if self.tick.is_multiple_of(crate::replay::HASH_INTERVAL) {
            self.checkpoints.push((self.tick, self.state_hash()));
        }
        self.events.clear();
        self.think_ai();
        self.apply_due_commands();
        self.update_production();
        self.update_construction();
        // After construction, so a building finished this tick is powered (or not) immediately.
        self.update_power();
        self.refresh_nav();
        self.spawn_onslaught_waves();
        // Everyone steers around where the others stood as the tick began, so the order units
        // update in doesn't decide who gives way.
        self.snapshot_bodies();
        for id in self.entities.ids() {
            let Some(e) = self.entities.get(id) else { continue };
            let d = self.rules.def(e.def);
            if d.is_unit() {
                let (from, steers) = (e.pos, steers(d));
                self.update_unit(id);
                if steers && let Some(e) = self.entities.get_mut(id) {
                    e.vel = if e.inside.is_none() { e.pos - from } else { Vec2::ZERO };
                }
            } else if d.weapon().is_some() {
                self.update_defense(id);
            }
        }
        // Shells fired on earlier ticks land before this tick's shots are applied, so their
        // damage joins the same simultaneous resolution.
        self.land_bridge_shells();
        self.land_shells();
        self.trip_mines();
        self.land_drops();
        self.update_beams();
        self.land_blasts();
        self.land_fields();
        self.poison_clouds();
        self.spring_traps();
        self.radiate();
        self.resolve_shots();
        self.resolve_touches();
        self.resolve_acts();
        self.resolve_bridge_hits();
        // After the shots, so a unit hit this tick has its quiet spell restart before it heals.
        self.update_repairs();
        self.update_ordered_repairs();
        self.update_bridge_repairs();
        self.separate_units();
        // After separation, so a transport pushed aside carries its passengers along.
        self.carry_occupants();
        self.update_derricks();
        // Before defeat, so the side a mission's result puts out goes in the same tick.
        self.update_mission();
        // Defeat first, so an eliminated player's remaining units go in the same tick.
        self.update_defeat();
        self.cleanup();
        // After cleanup, so a superweapon destroyed this tick takes its power with it.
        self.update_power_sites();
        // Before vision, so a sight status that ends with this step no longer counts; a
        // status is active on the ticks before `until`, so it goes as the next tick is its end.
        self.expire_statuses();
        // Last, so the AI and every unit next tick see the state this tick ended in.
        self.update_vision();
        self.tick += 1;
    }

    fn think_ai(&mut self) {
        let mut issued = Vec::new();
        for slot in 0..self.ai.len() {
            let Some(mut ai) = self.ai[slot].take() else { continue };
            if !self.players[slot].defeated {
                ai.think(self, &mut issued);
            }
            self.ai[slot] = Some(ai);
            for kind in issued.drain(..) {
                self.submit(PlayerId(slot as u8), kind);
            }
        }
    }

    fn update_vision(&mut self) {
        let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        crate::fog::update(&mut self.visions, &teams, &self.entities, self.rules, ACQUIRE, self.tick);
    }

    /// What `player` sees and has explored.
    pub fn vision(&self, player: PlayerId) -> &crate::fog::Vision {
        &self.visions[player.0 as usize]
    }

    /// Whether `player` sees entity `e` now: its cell is in view and, if it is stealthy, a
    /// detector of their side has it in range or it fired lately. Their side's entities are
    /// always seen, an ally's stealth units too (Generals shows allies their friends' stealth).
    pub fn sees(&self, player: PlayerId, e: &Entity) -> bool {
        if e.owner.is_some_and(|o| self.allied(player, o)) {
            return true;
        }
        let v = &self.visions[player.0 as usize];
        v.is_visible(e.pos) && (!self.hidden(e) || v.detected.contains(&e.id))
    }

    /// Whether `e` is stealthed right now: a stealth unit that hasn't fired in the last
    /// `STEALTH_REVEAL_TICKS`, or a unit under a cloaking power that hasn't fired since.
    pub fn hidden(&self, e: &Entity) -> bool {
        crate::fog::hidden(self.rules, e, self.tick)
    }

    fn apply_due_commands(&mut self) {
        let (mut due, later): (Vec<Command>, Vec<Command>) =
            core::mem::take(&mut self.pending).into_iter().partition(|c| c.tick <= self.tick);
        self.pending = later;
        // Stable sort: per-player order is the submission order, which is identical live and in
        // replays; cross-player order must not depend on when commands were inserted.
        due.sort_by_key(|c| c.player);
        for cmd in due {
            if !self.is_ai(cmd.player) {
                // Log the tick it actually ran on: a late command (due tick already past) runs now.
                self.log.push(Command { tick: self.tick, ..cmd.clone() });
            }
            if let Err(reason) = self.apply(&cmd) {
                self.events.push(Event::Rejected { player: cmd.player, reason });
            }
        }
    }

    fn owned(&self, player: PlayerId, id: EntityId) -> Result<&Entity, Reject> {
        let e = self.entities.get(id).ok_or(Reject::NoSuchEntity)?;
        if e.owner != Some(player) {
            return Err(Reject::NotOwner);
        }
        Ok(e)
    }

    /// The units inside `container`, in entity order: for a tunnel, inside any tunnel of its
    /// owner's network (`BuildingRole::Tunnel`), which share one garrison.
    pub fn occupants(&self, container: EntityId) -> Vec<EntityId> {
        let network = self.tunnels_with(container);
        self.entities
            .iter()
            .filter(|e| e.inside.is_some_and(|c| c == container || network.contains(&c)))
            .map(|e| e.id)
            .collect()
    }

    /// Every finished, standing tunnel of the network `container` belongs to, in entity order;
    /// empty when it is no tunnel.
    pub fn tunnels_with(&self, container: EntityId) -> Vec<EntityId> {
        let Some(c) = self.entities.get(container) else { return Vec::new() };
        if self.rules.def(c.def).role() != Some(BuildingRole::Tunnel) {
            return Vec::new();
        }
        let owner = c.owner;
        self.entities
            .iter()
            .filter(|t| {
                t.owner == owner
                    && t.hp > 0
                    && t.is_complete()
                    && self.rules.def(t.def).role() == Some(BuildingRole::Tunnel)
            })
            .map(|t| t.id)
            .collect()
    }

    /// Free places in `container` for `player`'s infantry: its garrison's capacity minus those
    /// already inside. `None` if it has no garrison, isn't finished, or isn't theirs to enter
    /// (an enemy's, or a neutral one someone else holds).
    pub fn garrison_room(&self, player: PlayerId, container: EntityId) -> Option<u32> {
        let c = self.entities.get(container).filter(|c| c.hp > 0 && c.is_complete())?;
        let g = self.rules.def(c.def).garrison?;
        let civilian = self.rules.def(c.def).role() == Some(BuildingRole::Civilian);
        if !(c.owner == Some(player) || (civilian && c.owner.is_none())) {
            return None;
        }
        Some(g.capacity.saturating_sub(self.occupants(container).len() as u32))
    }

    /// Whether `unit` is of a kind that may get into `container`.
    pub fn admits(&self, container: EntityId, unit: EntityId) -> bool {
        let (Some(c), Some(u)) = (self.entities.get(container), self.entities.get(unit)) else { return false };
        let only = self.rules.def(c.def).garrison.map_or(&[][..], |g| g.only);
        self.rules.def(u.def).can_garrison() && (only.is_empty() || only.contains(&u.def))
    }

    fn enterable(&self, player: PlayerId, container: EntityId) -> bool {
        if self.crewless(container) {
            return true;
        }
        self.garrison_room(player, container).is_some_and(|room| room > 0)
    }

    /// Everyone inside `container` steps out around it, idle (from a tunnel, everyone in its
    /// network, whichever tunnel they went in by); a civilian building left empty is neutral
    /// again.
    pub(crate) fn evacuate(&mut self, container: EntityId) {
        let Some(c) = self.entities.get(container) else { return };
        let (at, r) = (c.pos, self.rules.def(c.def).radius);
        for (k, u) in self.occupants(container).into_iter().enumerate() {
            let ur = self.radius_of(u);
            let ring = r + ur + SLACK;
            let spot = self.nav.free_point(self.map.clamp(at + around(k as u32, ring)));
            let e = self.entities.get_mut(u).unwrap();
            e.inside = None;
            e.busy_until = 0;
            e.pos = spot;
            e.order = Order::Idle;
            e.route = Route::default();
        }
        if self.rules.def(self.entities.get(container).unwrap().def).role() == Some(BuildingRole::Civilian) {
            self.entities.get_mut(container).unwrap().owner = None;
        }
    }

    /// Unit `id` turns into its `Def::becomes` where it stands: a new entity of that def at full
    /// health, the same owner, its occupants moved inside it; the unit itself goes. Instant: the
    /// alpha's instant bunker has no set-up time.
    fn transform(&mut self, id: EntityId) {
        let e = self.entities.get(id).unwrap();
        let d = self.rules.def(e.def);
        let (Some(into), Some(owner), pos, def) = (d.becomes.or(d.wreck), e.owner, e.pos, e.def) else {
            return;
        };
        let occupants = self.occupants(id);
        let new = self.spawn_owned(into, owner, pos);
        for u in occupants {
            self.entities.get_mut(u).unwrap().inside = Some(new);
        }
        self.entities.despawn(id);
        self.events.push(Event::Transformed { player: owner, from: def, into, at: pos });
    }

    /// Units inside a container sit at its centre: a transport that moved takes them along.
    fn carry_occupants(&mut self) {
        for id in self.entities.ids() {
            let Some(c) = self.entities.get(id).unwrap().inside else { continue };
            if let Some(at) = self.entities.get(c).map(|c| c.pos) {
                self.entities.get_mut(id).unwrap().pos = at;
            }
        }
    }

    /// What `player` pays for `def`, after their general's and perks' modifiers. Both are
    /// fixed for the match, so a refund at the same price is exact.
    pub fn cost_for(&self, player: PlayerId, def: DefId) -> crate::defs::Cost {
        self.rules.cost(self.modifiers(player), def)
    }

    /// Ticks `player` needs to build or train `def`, after their general's and perks' modifiers.
    pub fn build_ticks_for(&self, player: PlayerId, def: DefId) -> u32 {
        self.rules.build_ticks(self.modifiers(player), def)
    }

    /// Cost and build-time changes of `player`'s general, then of each slotted perk.
    fn modifiers(&self, player: PlayerId) -> impl Iterator<Item = crate::defs::Modifier> + '_ {
        let p = self.player(player);
        let general = p.general.into_iter().flat_map(|g| self.rules.general(g).modifiers.iter().copied());
        general.chain(p.perks.iter().flat_map(|&k| self.rules.perk(k).modifiers.iter().copied()))
    }

    /// What a queue item costs `player`: a unit after their general's modifiers, a research
    /// at its listed price.
    pub fn item_cost(&self, player: PlayerId, item: Product) -> i64 {
        match item {
            Product::Unit(d) => self.cost_for(player, d).credits,
            Product::Upgrade(u) => self.rules.upgrade(u).cost.credits,
        }
    }

    /// Full-speed ticks a queue item takes for `player`.
    pub fn item_ticks(&self, player: PlayerId, item: Product) -> u32 {
        match item {
            Product::Unit(d) => self.build_ticks_for(player, d),
            Product::Upgrade(u) => self.rules.upgrade(u).research_ticks.max(1),
        }
    }

    fn afford(&self, player: PlayerId, item: Product) -> Result<(), Reject> {
        if self.player(player).credits < self.item_cost(player, item) {
            return Err(Reject::InsufficientFunds);
        }
        Ok(())
    }

    fn pay(&mut self, player: PlayerId, item: Product, sign: i64) {
        let cost = self.item_cost(player, item);
        let p = &mut self.players[player.0 as usize];
        p.credits -= sign * cost;
        self.stats[player.0 as usize].spent += sign * cost;
    }

    fn apply(&mut self, cmd: &Command) -> Result<(), Reject> {
        let player = cmd.player;
        if self.player(player).defeated {
            return Err(Reject::NotOwner);
        }
        match &cmd.kind {
            CommandKind::Move { units, target } => {
                let units = self.own_units(player, units, |_| true)?;
                let pace = self.group_pace(&units);
                for (u, dest) in self.formation(&units, *target) {
                    let e = self.entities.get_mut(u).unwrap();
                    e.order = Order::Move { target: dest, pace };
                    e.home = None;
                }
                Ok(())
            }
            CommandKind::Gather { units, pile } => {
                let pile_e = self.entities.get(*pile).ok_or(Reject::NoSuchEntity)?;
                if !matches!(self.rules.def(pile_e.def).class, Class::SupplyPile) || pile_e.resource <= 0 {
                    return Err(Reject::NoSuchEntity);
                }
                let pile_pos = pile_e.pos;
                let units = self.own_units(player, units, |d| d.collector().is_some())?;
                let mut result = Err(Reject::DepotFull);
                for u in units {
                    let home = self.entities.get(u).unwrap().home.filter(|&h| self.owned(player, h).is_ok());
                    let Some(home) = home.or_else(|| self.find_depot(player, pile_pos)) else { continue };
                    let e = self.entities.get_mut(u).unwrap();
                    e.home = Some(home);
                    let phase = if e.cargo > 0 { GatherPhase::ToDepot { depot: home } } else { GatherPhase::ToPile };
                    e.order = Order::Gather { pile: *pile, phase };
                    result = Ok(());
                }
                result
            }
            CommandKind::Build { builder, def, pos } => {
                let b = self.owned(player, *builder)?;
                let bd = self.rules.def(b.def);
                if !bd.is_constructor() {
                    return Err(Reject::NotAConstructor);
                }
                if !self.offers_of(player, b.def).contains(def) {
                    return Err(Reject::CannotBuild);
                }
                if !self.unlocked(player, *def) {
                    return Err(Reject::Locked);
                }
                if !self.has_needs(player, *def) {
                    return Err(Reject::NeedsBuilding);
                }
                if self.rules.def(*def).unique && self.has_or_trains(player, *def) {
                    return Err(Reject::LimitReached);
                }
                let (pos, well) = self.check_placement(*def, *pos)?;
                self.afford(player, Product::Unit(*def))?;
                self.pay(player, Product::Unit(*def), 1);
                let site = self.spawn_owned(*def, player, pos);
                let s = self.entities.get_mut(site).unwrap();
                s.construction = Some(0);
                s.on_well = well;
                let b = self.entities.get_mut(*builder).unwrap();
                b.order = Order::Construct { site };
                b.home = None;
                Ok(())
            }
            CommandKind::Construct { units, site } => {
                let s = self.owned(player, *site)?;
                if s.construction.is_none() {
                    return Err(Reject::NoSuchEntity);
                }
                for u in self.own_units(player, units, |d| d.is_constructor())? {
                    let e = self.entities.get_mut(u).unwrap();
                    e.order = Order::Construct { site: *site };
                    e.home = None;
                }
                Ok(())
            }
            CommandKind::Train { producer, def } => {
                let p = self.owned(player, *producer)?;
                let pd = self.rules.def(p.def);
                if !p.is_complete() || !self.offers_of(player, p.def).contains(def) {
                    return Err(Reject::CannotProduce);
                }
                if !self.unlocked(player, *def) {
                    return Err(Reject::Locked);
                }
                if !self.has_needs(player, *def) {
                    return Err(Reject::NeedsBuilding);
                }
                if p.queue.len() >= self.rules.economy.queue {
                    return Err(Reject::QueueFull);
                }
                if let (Some(_), Some(BuildingRole::SupplyCenter { collector_cap })) =
                    (self.rules.def(*def).collector(), pd.role())
                    && self.depot_load(*producer) >= collector_cap
                {
                    return Err(Reject::DepotFull);
                }
                if self.rules.def(*def).unique && self.has_or_trains(player, *def) {
                    return Err(Reject::LimitReached);
                }
                if self.rules.def(*def).jet.is_some() && !self.stand_to_spare(*producer) {
                    return Err(Reject::NoStand);
                }
                let item = Product::Unit(*def);
                self.afford(player, item)?;
                self.pay(player, item, 1);
                self.entities.get_mut(*producer).unwrap().queue.push(Production { item, progress_halves: 0 });
                Ok(())
            }
            CommandKind::Research { producer, upgrade } => {
                let p = self.owned(player, *producer)?;
                if !p.is_complete() || !self.rules.def(p.def).researches.contains(upgrade) {
                    return Err(Reject::CannotProduce);
                }
                if p.queue.len() >= self.rules.economy.queue {
                    return Err(Reject::QueueFull);
                }
                if self.researched_or_queued(player, *upgrade) {
                    return Err(Reject::AlreadyResearched);
                }
                let item = Product::Upgrade(*upgrade);
                self.afford(player, item)?;
                self.pay(player, item, 1);
                self.entities.get_mut(*producer).unwrap().queue.push(Production { item, progress_halves: 0 });
                Ok(())
            }
            CommandKind::CancelTrain { producer } => {
                self.owned(player, *producer)?;
                let item = self.entities.get_mut(*producer).unwrap().queue.pop().ok_or(Reject::CannotProduce)?;
                self.pay(player, item.item, -1);
                Ok(())
            }
            CommandKind::CancelItem { producer, item } => {
                self.owned(player, *producer)?;
                let queue = &mut self.entities.get_mut(*producer).unwrap().queue;
                let at = queue.iter().rposition(|p| p.item == *item).ok_or(Reject::CannotProduce)?;
                queue.remove(at);
                self.pay(player, *item, -1);
                Ok(())
            }
            CommandKind::CancelConstruction { site } => {
                let s = self.owned(player, *site)?;
                if s.construction.is_none() {
                    return Err(Reject::NoSuchEntity);
                }
                let def = s.def;
                self.pay(player, Product::Unit(def), -1);
                self.entities.despawn(*site);
                for id in self.entities.ids() {
                    let e = self.entities.get_mut(id).unwrap();
                    if e.order == (Order::Construct { site: *site }) {
                        e.order = Order::Idle;
                    }
                }
                Ok(())
            }
            CommandKind::Sell { building } => {
                self.owned(player, *building)?;
                let credits = self.sale_price(*building).ok_or(Reject::CannotSell)?;
                let b = self.entities.get_mut(*building).unwrap();
                let (def, at) = (b.def, b.pos);
                for p in core::mem::take(&mut b.queue) {
                    self.pay(player, p.item, -1);
                }
                self.leave_for_good(*building);
                self.players[player.0 as usize].credits += credits;
                self.entities.despawn(*building);
                self.events.push(Event::Sold { player, def, at, credits });
                Ok(())
            }
            CommandKind::Repair { units, target } => {
                self.owned(player, *target)?;
                let mut result = Err(Reject::CannotRepair);
                for u in self.own_units(player, units, |_| true)? {
                    if self.repairs_at(u, *target) {
                        if self.send_home(u, *target) {
                            result = Ok(());
                            continue;
                        }
                        let e = self.entities.get_mut(u).unwrap();
                        e.order = Order::Repair { target: *target };
                        e.home = None;
                        result = Ok(());
                    }
                }
                result
            }
            CommandKind::Stop { units } => {
                for u in self.own_units(player, units, |_| true)? {
                    let e = self.entities.get_mut(u).unwrap();
                    e.order = Order::Idle;
                    e.home = None;
                }
                Ok(())
            }
            CommandKind::Surrender => {
                self.players[player.0 as usize].defeated = true;
                self.stats[player.0 as usize].defeated_at = Some(self.tick);
                Ok(())
            }
            CommandKind::Attack { units, target } => {
                if !self.attackable(player, *target) {
                    return Err(Reject::CannotAttack);
                }
                let Some(t) = self.entities.get(*target) else { return Err(Reject::CannotAttack) };
                let (tdef, aloft) = (self.rules.def(t.def), self.aloft(t));
                // Units whose weapons can't reach the target's domain, or can't hurt it, keep
                // their orders.
                let units = self
                    .own_units(player, units, |d| {
                        let main = d.weapon().or(d.deploy.map(|dep| dep.weapon));
                        main.into_iter().chain(d.second).any(|w| w.harms_at(tdef, aloft))
                    })
                    .map_err(|_| Reject::CannotAttack)?;
                for u in units {
                    let e = self.entities.get_mut(u).unwrap();
                    e.order = Order::Attack { target: *target };
                    e.home = None;
                }
                Ok(())
            }
            CommandKind::AttackBridge { units, bridge } => {
                if !self.bridge_attackable(*bridge) {
                    return Err(Reject::CannotAttack);
                }
                let units = self
                    .own_units(player, units, |d| d.weapon().is_some_and(|w| w.targets.hits(false)))
                    .map_err(|_| Reject::CannotAttack)?;
                for u in units {
                    let e = self.entities.get_mut(u).unwrap();
                    e.order = Order::AttackBridge { bridge: *bridge };
                    e.home = None;
                }
                Ok(())
            }
            CommandKind::RepairBridge { units, bridge } => {
                if !self.bridge_repairable(*bridge) {
                    return Err(Reject::NoSuchEntity);
                }
                for u in self.own_units(player, units, |d| d.is_constructor())? {
                    let e = self.entities.get_mut(u).unwrap();
                    e.order = Order::RepairBridge { bridge: *bridge };
                    e.home = None;
                }
                Ok(())
            }
            CommandKind::AttackMove { units, target } => {
                let units =
                    self.own_units(player, units, |d| d.weapon().is_some()).map_err(|_| Reject::CannotAttack)?;
                let pace = self.group_pace(&units);
                for (u, dest) in self.formation(&units, *target) {
                    let e = self.entities.get_mut(u).unwrap();
                    e.order = Order::AttackMove { dest, pace, engaged: None };
                    e.home = None;
                }
                Ok(())
            }
            CommandKind::Deploy { units, deployed } => {
                let units = self.own_units(player, units, |d| d.deploy.is_some()).map_err(|_| Reject::CannotDeploy)?;
                for u in units {
                    let (state, def) = {
                        let e = self.entities.get(u).unwrap();
                        (e.deploy, e.def)
                    };
                    let ticks = self.rules.def(def).deploy.map_or(0, |d| d.ticks);
                    match (deployed, state) {
                        (true, DeployState::Packed) => {
                            let e = self.entities.get_mut(u).unwrap();
                            e.order = Order::Idle;
                            e.home = None;
                            self.start_deploy(u, ticks);
                        }
                        (false, DeployState::Deployed) => self.pack(u),
                        _ => {}
                    }
                }
                Ok(())
            }
            CommandKind::Power { slot, at } => self.use_power(player, *slot, *at),
            CommandKind::BuyScience { science } => self.buy_science(player, *science),
            CommandKind::Garrison { units, container } => {
                if !self.enterable(player, *container) {
                    return Err(Reject::CannotGarrison);
                }
                let mut units =
                    self.own_units(player, units, |d| d.can_garrison()).map_err(|_| Reject::CannotGarrison)?;
                units.retain(|&u| self.admits(*container, u));
                if units.is_empty() {
                    return Err(Reject::CannotGarrison);
                }
                for u in units {
                    let e = self.entities.get_mut(u).unwrap();
                    // A hologram has nowhere to go inside.
                    if e.inside.is_none() && e.decoy_until.is_none() {
                        e.order = Order::Garrison { container: *container };
                        e.home = None;
                    }
                }
                Ok(())
            }
            CommandKind::Evacuate { container } => {
                self.owned(player, *container)?;
                if self.occupants(*container).is_empty() {
                    return Err(Reject::CannotGarrison);
                }
                self.evacuate(*container);
                Ok(())
            }
            CommandKind::Transform { units } => {
                let units =
                    self.own_units(player, units, |d| d.becomes.is_some()).map_err(|_| Reject::CannotTransform)?;
                let real: Vec<EntityId> =
                    units.into_iter().filter(|&u| self.entities.get(u).unwrap().decoy_until.is_none()).collect();
                for u in real {
                    self.transform(u);
                }
                Ok(())
            }
            CommandKind::Special { units, target } => {
                if !self.attackable(player, *target) {
                    return Err(Reject::SpecialNotReady);
                }
                let flying = self.entities.get(*target).is_some_and(|t| self.aloft(t));
                let tick = self.tick;
                let ready: Vec<EntityId> = self
                    .own_units(player, units, |d| d.special.is_some_and(|s| s.weapon.targets.hits(flying)))
                    .map_err(|_| Reject::SpecialNotReady)?
                    .into_iter()
                    .filter(|&u| {
                        let e = self.entities.get(u).unwrap();
                        e.special_at <= tick && e.decoy_until.is_none()
                    })
                    .collect();
                if ready.is_empty() {
                    return Err(Reject::SpecialNotReady);
                }
                for u in ready {
                    let e = self.entities.get_mut(u).unwrap();
                    e.order = Order::Special { target: *target };
                    e.home = None;
                }
                Ok(())
            }
            CommandKind::SetRally { producer, at } => {
                let p = self.owned(player, *producer)?;
                if self.rules.def(p.def).produces.is_empty() {
                    return Err(Reject::CannotProduce);
                }
                let at = self.map.clamp(*at);
                self.entities.get_mut(*producer).unwrap().rally = Some(at);
                Ok(())
            }
            CommandKind::Ability { units, slot, aim } => self.order_ability(player, units, *slot, *aim),
        }
    }

    /// The slowest selected unit's speed: a group moves at one pace and arrives together.
    pub(crate) fn group_pace(&self, units: &[EntityId]) -> Fx {
        units.iter().map(|&u| self.rules.def(self.entities.get(u).unwrap().def).speed()).min().unwrap_or(Fx::ZERO)
    }

    /// One destination per unit around `target`: a square block of slots, spaced by the widest
    /// unit, facing the direction of travel. Slots are dealt out so paths don't cross: a first
    /// guess pairs units and slots by their order front-to-back, then left-to-right, and any
    /// two units whose straight legs still cross swap slots. A swap always shortens the total
    /// of all legs (the triangle inequality), so this ends, and the result has no crossings.
    /// A ground unit's slot inside a building or on blocked terrain moves to the nearest free
    /// cell; otherwise the unit could never arrive, and every attempt to route there would
    /// search the whole reachable map. Aircraft keep theirs: they fly over both.
    pub(crate) fn formation(&self, units: &[EntityId], target: Vec2) -> Vec<(EntityId, Vec2)> {
        let target = self.map.clamp(target);
        let n = units.len() as i64;
        let spacing = units.iter().map(|&u| self.radius_of(u)).max().unwrap_or(SLACK) * Fx::from_int(2) + SLACK;
        let side = ceil_sqrt(n);
        let pos = |u: EntityId| self.entities.get(u).unwrap().pos;
        let centre = units.iter().fold(Vec2::ZERO, |s, &u| s + pos(u));
        let centre = Vec2::new(centre.x / Fx::from_int(n), centre.y / Fx::from_int(n));
        // Travel direction (unit length) and its left-hand normal; +y for a group already there.
        let delta = target - centre;
        let len = delta.length();
        let fwd = if len > Fx::ONE { delta.scale(Fx::ONE / len) } else { Vec2::new(Fx::ZERO, Fx::ONE) };
        let left = Vec2::new(-fwd.y, fwd.x);
        let dot = |a: Vec2, b: Vec2| a.x * b.x + a.y * b.y;
        // Units: front first (largest projection on `fwd`), cut into rows of `side`, each row
        // left to right; slots in the same order.
        let mut order: Vec<EntityId> = units.to_vec();
        order.sort_by_key(|&u| (-dot(pos(u) - centre, fwd), u));
        for row in order.chunks_mut(side as usize) {
            row.sort_by_key(|&u| (-dot(pos(u) - centre, left), u));
        }
        let flies: Vec<bool> =
            order.iter().map(|&u| self.rules.def(self.entities.get(u).unwrap().def).flies()).collect();
        let open: Vec<Vec2> = (0..n)
            .map(|i| {
                let (row, col) = (i / side, i % side);
                let back = spacing * Fx::from_int(row) - spacing * Fx::from_ratio(side - 1, 2);
                let across = spacing * Fx::from_ratio(side - 1, 2) - spacing * Fx::from_int(col);
                self.map.clamp(target - fwd.scale(back) + left.scale(across))
            })
            .collect();
        // Each slot snapped to a cell the group can walk to: the nearest free cell may be a
        // pocket walled in by buildings (measured: 85% of units held up 5 s or more on a move
        // were headed for one), and a unit sent there would push at the wall for good.
        let slots: Vec<Vec2> = open.iter().map(|&p| self.nav.reachable_point(p, centre)).collect();
        let from: Vec<Vec2> = order.iter().map(|&u| pos(u)).collect();
        let mut slot_of: Vec<usize> = (0..order.len()).collect();
        // Bounded for safety: each swap shortens the total, so it converges long before this.
        for _ in 0..order.len() * order.len() {
            let mut swapped = false;
            for i in 0..order.len() {
                for j in i + 1..order.len() {
                    if segments_cross(from[i], slots[slot_of[i]], from[j], slots[slot_of[j]]) {
                        slot_of.swap(i, j);
                        swapped = true;
                    }
                }
            }
            if !swapped {
                break;
            }
        }
        order
            .iter()
            .enumerate()
            .map(|(i, &u)| (u, if flies[i] { open[slot_of[i]] } else { slots[slot_of[i]] }))
            .collect()
    }

    /// What selling `building` pays its owner, or `None` if it can't be sold: only a finished
    /// building someone built can.
    pub fn sale_price(&self, building: EntityId) -> Option<i64> {
        let b = self.entities.get(building).filter(|b| b.is_complete() && b.hp > 0)?;
        let d = self.rules.def(b.def);
        let built = d.is_building() && !matches!(d.role(), Some(BuildingRole::Civilian | BuildingRole::Bunker));
        let owner = b.owner.filter(|_| built)?;
        Some(self.cost_for(owner, b.def).credits * SELL_PERCENT / 100)
    }

    /// Everyone in the building about to be sold gets out. Those in a tunnel network stay in it
    /// while another of its tunnels stands, as when one is destroyed.
    fn leave_for_good(&mut self, building: EntityId) {
        let tunnel = self.rules.def(self.entities.get(building).unwrap().def).role() == Some(BuildingRole::Tunnel);
        match self.tunnels_with(building).into_iter().find(|&t| tunnel && t != building) {
            Some(other) => {
                for id in self.entities.ids() {
                    let e = self.entities.get_mut(id).unwrap();
                    if e.inside == Some(building) {
                        e.inside = Some(other);
                    }
                }
            }
            None => self.evacuate(building),
        }
    }

    /// Whether `unit` has something to repair at `target`, a finished building of its owner's:
    /// a constructor the building itself, while damaged; any damaged unit its own damage, at a
    /// building that trains its kind.
    pub fn repairs_at(&self, unit: EntityId, target: EntityId) -> bool {
        let (Some(u), Some(t)) = (self.entities.get(unit), self.entities.get(target)) else { return false };
        let Some(owner) = u.owner.filter(|&o| t.owner == Some(o)) else { return false };
        if !self.rules.def(t.def).is_building() || !t.is_complete() || t.hp <= 0 || u.decoy_until.is_some() {
            return false;
        }
        if u.flight.is_some() {
            return self.lands_at(unit, target);
        }
        (self.rules.def(u.def).is_constructor() && t.hp < self.max_hp(t))
            || (u.hp < self.max_hp(u) && self.offers_of(owner, t.def).contains(&u.def))
    }

    /// Repairs by order (`Order::Repair`), once a second: each damaged building one of its
    /// constructors stands at mends at the dozer's rate, however many work on it, and a unit
    /// standing at a building that trains its kind mends itself.
    fn update_ordered_repairs(&mut self) {
        if !self.tick.is_multiple_of(TICKS_PER_SECOND) {
            return;
        }
        let mut mended = Vec::new();
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let Order::Repair { target } = e.order else { continue };
            if e.hp <= 0 || e.stunned() || !self.repairs_at(id, target) {
                continue;
            }
            let (d, t) = (self.rules.def(e.def), self.entities.get(target).unwrap());
            if e.pos.distance(t.pos) > d.radius + self.rules.def(t.def).radius + SLACK {
                continue;
            }
            let (whom, percent) = if d.is_constructor() && t.hp < self.max_hp(t) {
                if mended.contains(&target) {
                    continue;
                }
                mended.push(target);
                (target, crate::bridge::REPAIR_PERCENT_PER_SECOND)
            } else if d.armour == crate::defs::Armour::Infantry {
                (id, INFANTRY_MEND_PERCENT)
            } else {
                (id, VEHICLE_MEND_PERCENT)
            };
            let max = self.max_hp(self.entities.get(whom).unwrap());
            let e = self.entities.get_mut(whom).unwrap();
            e.hp = (e.hp + (max * percent / 100).max(1)).min(max);
        }
    }

    /// Of `ids`, `player`'s units and finished buildings `filter` picks, for their abilities.
    pub(crate) fn able(
        &self,
        player: PlayerId,
        ids: &[EntityId],
        filter: impl Fn(&crate::defs::Def) -> bool,
    ) -> Vec<EntityId> {
        let mut out = ids.to_vec();
        out.retain(|&id| {
            self.entities.get(id).is_some_and(|e| {
                let d = self.rules.def(e.def);
                e.owner == Some(player) && e.is_complete() && !d.is_support_jet() && filter(d)
            })
        });
        out.dedup();
        out
    }

    /// The subset of `ids` that are live units owned by `player` and match `filter`.
    pub(crate) fn own_units(
        &self,
        player: PlayerId,
        ids: &[EntityId],
        filter: impl Fn(&crate::defs::Def) -> bool,
    ) -> Result<Vec<EntityId>, Reject> {
        let mut out: Vec<EntityId> = ids
            .iter()
            .copied()
            .filter(|&id| {
                self.entities.get(id).is_some_and(|e| {
                    let d = self.rules.def(e.def);
                    // A support jet flies its one pass and takes no orders.
                    e.owner == Some(player) && d.is_unit() && !d.is_support_jet() && filter(d)
                })
            })
            .collect();
        out.dedup();
        if out.is_empty() { Err(Reject::NotOwner) } else { Ok(out) }
    }

    fn radius_of(&self, id: EntityId) -> Fx {
        self.entities.get(id).map_or(Fx::ZERO, |e| self.rules.def(e.def).radius)
    }

    /// Whether `player` has a finished building of every group `def` needs (`Def::needs`).
    pub fn has_needs(&self, player: PlayerId, def: DefId) -> bool {
        self.rules.def(def).needs.iter().all(|group| {
            self.entities
                .iter()
                .any(|e| e.owner == Some(player) && e.is_complete() && e.hp > 0 && group.contains(&e.def))
        })
    }

    /// How fast `player` builds and trains, in percent: 100, or less while their grid is short
    /// of power (`Economy::grid`; Zero Hour's `ThingTemplate::calcTimeToBuild`).
    pub fn build_speed(&self, player: PlayerId) -> i32 {
        let p = self.player(player);
        if !self.rules.economy.grid || p.power_supply >= p.power_drain {
            return 100;
        }
        (p.power_supply as i64 * 100 / p.power_drain as i64).clamp(50, 80) as i32
    }

    /// Whether work done at `percent` of full speed moves on this tick: on that share of all
    /// ticks, evenly spread.
    fn works_now(&self, percent: i32) -> bool {
        let done = |t: u64| t * percent as u64 / 100;
        done(self.tick as u64 + 1) > done(self.tick as u64)
    }

    /// `update_power` where each player has one grid (`Economy::grid`).
    fn update_grid(&mut self) {
        for e in self.entities.iter() {
            if let (Class::Building { power, .. }, Some(owner), true) =
                (self.rules.def(e.def).class, e.owner, e.is_complete())
            {
                // A plant jammed by a microwave supplies nothing.
                let power = if e.stunned() { power.min(0) } else { power };
                let p = &mut self.players[owner.0 as usize];
                p.power_supply += power.max(0);
                p.power_drain += (-power).max(0);
            }
        }
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let (d, Some(owner)) = (self.rules.def(e.def), e.owner) else { continue };
            if !d.is_building() {
                continue;
            }
            let p = self.player(owner);
            let short = p.faction.uses_power() && p.power_supply < p.power_drain;
            self.entities.get_mut(id).unwrap().powered = !(d.needs_power && short);
        }
    }

    fn update_power(&mut self) {
        for p in &mut self.players {
            p.power_supply = 0;
            p.power_drain = 0;
        }
        if self.rules.economy.grid {
            return self.update_grid();
        }
        // (source id, owner, pos, radius, remaining capacity)
        let mut sources: Vec<(EntityId, PlayerId, Vec2, Fx, i32)> = Vec::new();
        for e in self.entities.iter() {
            if let (Class::Building { power, power_radius, .. }, Some(owner), true) =
                (self.rules.def(e.def).class, e.owner, e.is_complete())
                && power > 0
            {
                sources.push((e.id, owner, e.pos, power_radius, power));
                self.players[owner.0 as usize].power_supply += power;
            }
        }
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let Class::Building { power, .. } = self.rules.def(e.def).class else { continue };
            let Some(owner) = e.owner else { continue };
            let faction = self.players[owner.0 as usize].faction;
            let powered = if !faction.uses_power() || power >= 0 {
                true
            } else if !e.is_complete() {
                false
            } else {
                let demand = -power;
                self.players[owner.0 as usize].power_drain += demand;
                // First source in index order that reaches this consumer and has capacity left.
                match sources
                    .iter_mut()
                    .find(|(_, o, pos, r, left)| *o == owner && *left >= demand && pos.distance(e.pos) <= *r)
                {
                    Some(src) => {
                        src.4 -= demand;
                        true
                    }
                    None => false,
                }
            };
            self.entities.get_mut(id).unwrap().powered = powered;
        }
    }

    fn update_production(&mut self) {
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            if !e.is_complete() || e.queue.is_empty() || e.stunned() {
                continue;
            }
            let owner = e.owner.unwrap();
            let need = self.item_ticks(owner, e.queue[0].item) * 2;
            // Research goes on at full speed without power, as Zero Hour's.
            let grid = self.rules.economy.grid;
            if e.queue[0].unit().is_some() && !self.works_now(self.build_speed(owner)) {
                continue;
            }
            let e = self.entities.get_mut(id).unwrap();
            let step = if e.powered || grid { 2 } else { 1 };
            let front = &mut e.queue[0];
            front.progress_halves += step;
            let item = front.item;
            if front.progress_halves < need {
                continue;
            }
            e.queue.remove(0);
            let (pos, radius, building, rally) = (e.pos, self.rules.def(e.def).radius, e.def, e.rally);
            let def = match item {
                Product::Unit(def) => def,
                Product::Upgrade(upgrade) => {
                    self.finish_research(owner, upgrade);
                    self.events.push(Event::Researched { player: owner, upgrade, at: pos });
                    continue;
                }
            };
            let is_depot = matches!(self.rules.def(building).role(), Some(BuildingRole::SupplyCenter { .. }));
            let ud = self.rules.def(def);
            // On the side facing the map centre, so mirrored starts produce mirrored units.
            let side = self.toward_centre(pos);
            let front = pos + Vec2::new(Fx::ZERO, (radius + ud.radius + SLACK) * side);
            for k in 0..ud.batch as i64 {
                // Side by side, in the middle of that side.
                let across = (ud.radius * Fx::from_int(2) + SLACK) * Fx::from_ratio(2 * k - (ud.batch as i64 - 1), 2);
                let spawn_at = self.map.clamp(front + Vec2::new(across, Fx::ZERO));
                let unit = self.spawn_owned(def, owner, spawn_at);
                let spawn_at = self.stand_on(unit, id).unwrap_or(spawn_at);
                if self.trained(owner, def) {
                    self.promote(unit, 1);
                }
                self.stats[owner.0 as usize].units_built += 1;
                self.events.push(Event::Produced { player: owner, def, at: spawn_at });
                if let Some((rider, count)) = ud.payload {
                    for _ in 0..count {
                        let rider = self.spawn_owned(rider, owner, spawn_at);
                        self.entities.get_mut(rider).unwrap().inside = Some(unit);
                    }
                }
                if is_depot
                    && ud.collector().is_some()
                    && let Some(pile) = self.nearest_pile(pos)
                {
                    let u = self.entities.get_mut(unit).unwrap();
                    u.home = Some(id);
                    u.order = Order::Gather { pile, phase: GatherPhase::ToPile };
                } else if let Some(rally) = rally.filter(|_| ud.jet.is_none()) {
                    // OpenRA's `RallyPoint`: a new unit walks to its building's rally point, to
                    // the slot a move order there would give it (off buildings and cliffs).
                    let (_, dest) = self.formation(&[unit], rally)[0];
                    let u = self.entities.get_mut(unit).unwrap();
                    u.order = Order::Move { target: dest, pace: ud.speed() };
                }
            }
        }
    }

    /// Records the upgrade and gives entities the player already has the extra hit points of
    /// any health effect (Zero Hour's `ADD_CURRENT_HEALTH_TOO`: 400/500 becomes 500/600).
    fn finish_research(&mut self, player: PlayerId, upgrade: UpgradeId) {
        let p = &mut self.players[player.0 as usize];
        let at = p.upgrades.binary_search(&upgrade).unwrap_or_else(|i| i);
        p.upgrades.insert(at, upgrade);
        for &(def, effect) in self.rules.upgrade(upgrade).effects {
            let Effect::Health { add } = effect else { continue };
            for id in self.entities.ids() {
                let e = self.entities.get_mut(id).unwrap();
                if e.owner == Some(player) && e.def == def && e.hp > 0 {
                    e.hp += add;
                }
            }
        }
    }

    /// Self-healing, every second, up to the maximum: repair upgrades once an entity hasn't been
    /// hit for the effect's quiet spell, and a rank-2 unit's regeneration while it has no order
    /// (the alpha's `HealthRegenWhenIdle`). Buildings under construction are left alone.
    fn update_repairs(&mut self) {
        if !self.tick.is_multiple_of(TICKS_PER_SECOND) {
            return;
        }
        let menders: Vec<_> = self
            .entities
            .iter()
            .filter(|e| e.hp > 0 && e.is_complete() && e.inside.is_none() && !e.stunned())
            .filter(|e| e.powered || !self.rules.def(e.def).needs_power)
            .filter_map(|e| Some((e.id, e.owner?, e.pos, self.rules.def(e.def).aura?)))
            .collect();
        let tick = self.tick;
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let (Some(owner), true, true) = (e.owner, e.hp > 0, e.is_complete()) else { continue };
            let most = self.max_hp(e) as i64;
            let near = |m: &&(EntityId, PlayerId, Vec2, crate::defs::Aura)| {
                m.0 != id && self.allied(m.1, owner) && e.pos.distance(m.2) <= m.3.radius
            };
            let tended = menders
                .iter()
                .filter(near)
                .map(|m| {
                    match self.rules.def(e.def) {
                        d if !d.is_unit() || d.flies() => 0,
                        d if d.armour == crate::defs::Armour::Infantry => m.3.infantry,
                        _ => m.3.vehicles,
                    }
                    .max(if self.rules.def(e.def).is_unit() {
                        (most * m.3.share as i64 / 100) as i32
                    } else {
                        0
                    })
                })
                .max()
                .unwrap_or(0);
            let percent = menders.iter().filter(near).map(|m| m.3.rate).max().unwrap_or(100);
            let spurred = percent != 100 && self.rules.def(e.def).is_unit();
            let calm = |t: u32| e.last_hit.is_none_or(|h| self.tick >= h + t);
            let repair: i32 = self
                .effects(owner, e.def)
                .map(|x| match x {
                    Effect::Repair { hp, calm_ticks } if calm(calm_ticks) => hp,
                    _ => 0,
                })
                .sum();
            let idle = self.rules.def(e.def).veterancy.filter(|_| self.rank(e) >= 2 && e.order == Order::Idle);
            // A container that heals (a tunnel) restores its full hit points over its time:
            // that share of them each second, rounded up.
            let max = self.max_hp(e);
            let healer = e.inside.and_then(|c| self.entities.get(c)).and_then(|c| self.rules.def(c.def).garrison);
            let mend = healer
                .filter(|g| g.heal_ticks > 0)
                .map_or(0, |g| (max.max(0) as u64 * TICKS_PER_SECOND as u64).div_ceil(g.heal_ticks as u64) as i32);
            let heroic = self.rules.def(e.def).veterancy.and_then(|v| v.gains).filter(|_| self.rank(e) >= 3);
            let d = self.rules.def(e.def);
            let own = if d.regen > 0 && calm(crate::defs::REGEN_CALM_TICKS) {
                (max as i64 * d.regen as i64 / 1000).max(1) as i32
            } else {
                0
            };
            let heal = tended + own + repair + idle.map_or(0, |v| v.idle_regen) + heroic.map_or(0, |g| g.heal) + mend;
            let e = self.entities.get_mut(id).unwrap();
            if heal > 0 && e.hp < max {
                e.hp = (e.hp + heal).min(max);
            }
            if spurred {
                // Until the next second's.
                let effect = crate::defs::StatusEffect { kind: StatusKind::Rate, percent, ticks: TICKS_PER_SECOND + 1 };
                e.add_status(effect, tick);
            }
        }
    }

    fn update_construction(&mut self) {
        for site in self.entities.ids() {
            let s = self.entities.get(site).unwrap();
            let Some(progress) = s.construction else { continue };
            let reach = self.rules.def(s.def).radius + SLACK;
            let working = self.entities.iter().any(|b| {
                b.order == Order::Construct { site } && b.pos.distance(s.pos) <= reach + self.rules.def(b.def).radius
            });
            if !working {
                continue;
            }
            let owner = s.owner.unwrap();
            if !self.works_now(self.build_speed(owner)) {
                continue;
            }
            let progress = progress + 1;
            let (def, at) = (s.def, s.pos);
            let done = progress >= self.build_ticks_for(owner, s.def);
            self.entities.get_mut(site).unwrap().construction = (!done).then_some(progress);
            if done {
                self.stats[owner.0 as usize].buildings_built += 1;
                self.events.push(Event::Completed { player: owner, def, at });
                self.bring_along(site);
                for b in self.entities.ids() {
                    let b = self.entities.get_mut(b).unwrap();
                    if b.order == (Order::Construct { site }) {
                        b.order = Order::Idle;
                    }
                }
            }
        }
    }

    /// Building `id` is finished: what it brings along (`Def::comes_with`) steps out, a
    /// collector straight to work, and its crew (`Def::payload`) is inside.
    fn bring_along(&mut self, id: EntityId) {
        let b = self.entities.get(id).unwrap();
        let (pos, owner, d) = (b.pos, b.owner.unwrap(), self.rules.def(b.def));
        if let Some((rider, count)) = d.payload {
            // As many as its network has room for.
            for _ in 0..count.min(self.garrison_room(owner, id).unwrap_or(0)) {
                let rider = self.spawn_owned(rider, owner, pos);
                self.entities.get_mut(rider).unwrap().inside = Some(id);
            }
        }
        let Some(def) = d.comes_with else { return };
        let ud = self.rules.def(def);
        let out = (d.radius + ud.radius + SLACK) * self.toward_centre(pos);
        let unit = self.spawn_owned(def, owner, self.map.clamp(pos + Vec2::new(Fx::ZERO, out)));
        if ud.collector().is_some()
            && let Some(pile) = self.nearest_pile(pos)
        {
            let u = self.entities.get_mut(unit).unwrap();
            u.home = Some(id);
            u.order = Order::Gather { pile, phase: GatherPhase::ToPile };
        }
    }

    /// Whether another collector is being served where `id` is about to be, so it must wait
    /// (`Economy::single_dock`). `full` is how long a turn takes: a collector with less than that
    /// left has begun its own. Of several waiting, the lowest id goes first.
    fn dock_taken(&self, id: EntityId, at: EntityId, full: impl Fn(crate::defs::CollectorSpec) -> u32) -> bool {
        self.rules.economy.single_dock
            && self.entities.iter().any(|e| {
                let left = match e.order {
                    Order::Gather { pile, phase: GatherPhase::Loading { ticks_left } } if pile == at => ticks_left,
                    Order::Gather { phase: GatherPhase::Unloading { depot, ticks_left }, .. } if depot == at => {
                        ticks_left
                    }
                    _ => return false,
                };
                let begun = self.rules.def(e.def).collector().is_some_and(|c| left < full(c));
                e.id != id && e.hp > 0 && (begun || e.id < id)
            })
    }

    /// Rebuilds the blocked-cell grid when the set of statics (buildings, foundations, piles,
    /// wells) changed since the last build. Units notice through `Route::key`.
    fn refresh_nav(&mut self) {
        let statics: Vec<(Vec2, Fx)> = self
            .entities
            .iter()
            .filter(|e| !self.rules.def(e.def).is_unit())
            .map(|e| (e.pos, self.rules.def(e.def).radius))
            .collect();
        let key = statics.iter().fold(0xcbf2_9ce4_8422_2325_u64 ^ self.bridges_key(), |h, &(p, r)| {
            [p.x.0, p.y.0, r.0].iter().fold(h, |h, &v| (h ^ v as u64).wrapping_mul(0x0000_0100_0000_01b3))
        });
        if key != self.nav_key {
            self.nav = crate::nav::Grid::new(self.map.width, self.map.height, &statics, &self.nav_terrain());
            self.nav_key = key;
        }
    }

    /// Moves unit `id` toward a point `contact` away from `target`, routing around statics.
    /// Returns the new position and whether the unit is in contact.
    ///
    /// A unit walks straight while nothing blocks the straight line (rechecked every tick, so
    /// a unit pushed off its line notices). Otherwise it plans once and follows the waypoints,
    /// keeping the plan while the grid is unchanged and the target stays within `REPLAN` of
    /// where it was planned (a chased unit moves every tick). An unreachable target gets a
    /// partial plan to the closest reachable cell, kept on the same terms.
    pub(crate) fn approach(&mut self, id: EntityId, target: Vec2, contact: Fx, speed: Fx) -> (Vec2, bool) {
        let e = self.entities.get(id).unwrap();
        let pos = e.pos;
        // A plane is there once it is about there: it can't stop on a spot.
        let contact = if e.flight.is_some() { contact.max(JET_ARRIVES) } else { contact };
        let delta = pos - target;
        let dist = delta.length();
        if dist <= contact + SLACK {
            self.entities.get_mut(id).unwrap().route = Route::default();
            return (pos, true);
        }
        let stop = target + delta.scale(contact / dist);
        // Aircraft fly straight over buildings, cliffs and water.
        if self.rules.def(e.def).flies() {
            let p = pos.step_toward(stop, speed);
            self.entities.get_mut(id).unwrap().route = Route::default();
            return (p, p.distance(target) <= contact + SLACK);
        }
        let planned = e.route.key == self.nav_key && e.route.target.is_some_and(|t| t.distance(target) <= REPLAN);
        if !planned {
            // `find` fails only when the unit stands deep inside blocked cells; it then walks
            // straight, as before pathfinding, until it is out.
            let reach = contact + SLACK + Fx::ONE;
            let found = if self.straight_is_free(pos, stop) {
                None
            } else {
                self.nav.find(pos, stop, |c| c.distance(target) <= reach)
            };
            let route = match found {
                None => Route::default(),
                Some(mut waypoints) => {
                    let partial = waypoints.last().is_none_or(|&w| w.distance(target) > reach);
                    waypoints.reverse();
                    Route { key: self.nav_key, target: Some(target), partial, waypoints }
                }
            };
            self.entities.get_mut(id).unwrap().route = route;
        }
        let radius = self.rules.def(self.entities.get(id).unwrap().def).radius;
        // A turn the unit is already close to counts as taken once the next leg is clear:
        // two units routed through the same turn push each other off it, and neither would
        // ever reach it exactly.
        let route = &self.entities.get(id).unwrap().route.waypoints;
        let skip = route.len() >= 2
            && pos.distance(route[route.len() - 1]) <= radius + SLACK
            && self.straight_is_free(pos, route[route.len() - 2]);
        let u = self.entities.get_mut(id).unwrap();
        if skip {
            u.route.waypoints.pop();
        }
        let mut left = speed;
        let mut p = pos;
        while let Some(&wp) = u.route.waypoints.last() {
            let d = p.distance(wp);
            if d > left {
                p = p.step_toward(wp, left);
                left = Fx::ZERO;
                break;
            }
            p = wp;
            left -= d;
            u.route.waypoints.pop();
        }
        if u.route.waypoints.is_empty() && !u.route.partial {
            // Past the last turn (or never needed one): straight on, and look again next tick.
            u.route = Route::default();
            if left > Fx::ZERO {
                let delta = p - target;
                let dist = delta.length();
                if dist > contact {
                    p = p.step_toward(target + delta.scale(contact / dist), left);
                }
            }
        }
        let straight = u.route.waypoints.is_empty();
        let p = self.steer(id, pos, p, stop, straight);
        (p, p.distance(target) <= contact + SLACK)
    }

    /// Turns or slows a ground unit's step from `pos` to `p` so it doesn't walk into another
    /// ground unit within `STEER_HORIZON` ticks (velocity obstacles, sampled). Each candidate
    /// step (`STEER_STEPS`: turned or halved) costs how far it strays from the wanted one plus
    /// `STEER_WEIGHT` times how soon its first contact comes; the cheapest wins, the earlier on
    /// a tie. Another unit that walked last tick is taken to steer as well, so each does half
    /// of the avoiding (reciprocal velocity obstacles). One standing still is avoided alone,
    /// and only by turning: slowing down never gets past it, so against it a halved step
    /// counts as the full-speed step in its direction (without that, units halted for good in
    /// front of idle ones). Contacts past the point where a unit walking straight at `stop`
    /// arrives don't count, nor do units standing on `stop` (arriving pushes them, as before)
    /// or units already inside this one and not getting deeper (separation sorts those out).
    /// Collectors and aircraft neither steer nor are steered around: collectors pass through
    /// each other and everything else, aircraft fly over.
    fn steer(&self, id: EntityId, pos: Vec2, p: Vec2, stop: Vec2, straight: bool) -> Vec2 {
        let e = self.entities.get(id).unwrap();
        let d = self.rules.def(e.def);
        let (want, radius, last) = (p - pos, d.radius, e.vel);
        // A step too short to measure (the last hair of an arrival) has nothing to steer.
        let speed = want.length();
        if !steers(d) || speed == Fx::ZERO {
            return p;
        }
        // Nothing farther than both walking straight at each other for the horizon matters.
        let reach = radius + self.body_reach + speed * Fx::from_int(STEER_HORIZON);
        let lo = self.bodies.partition_point(|b| b.pos.x < pos.x - reach);
        let hi = self.bodies.partition_point(|b| b.pos.x <= pos.x + reach);
        let near = || {
            self.bodies[lo..hi].iter().filter(move |b| {
                b.id != id && (b.pos.y - pos.y).abs() <= reach && b.pos.distance(stop) >= b.radius + radius
            })
        };
        let horizon = Fx::from_int(STEER_HORIZON);
        let limit = if straight { horizon.min(pos.distance(stop) / speed + Fx::ONE) } else { horizon };
        // The first contact for step `v` (heading `dir` at full speed), in ticks.
        let contact = |v: Vec2, dir: Vec2| {
            near()
                .filter_map(|b| {
                    let w = if b.vel == Vec2::ZERO { dir } else { v.scale(Fx::from_int(2)) - last - b.vel };
                    first_contact(b.pos - pos, w, radius + b.radius, limit)
                })
                .min()
        };
        let Some(soonest) = contact(want, want) else { return p };
        let cost = |stray: i64, hit: Option<Fx>| {
            let danger = hit.map_or(Fx::ZERO, |t| (horizon - t) / horizon);
            Fx::from_ratio(stray, 1000) + Fx::from_int(STEER_WEIGHT) * danger
        };
        let mut best = (cost(0, Some(soonest)), want);
        for &(cos, sin, half, stray) in &STEER_STEPS[1..] {
            let (c, s) = (Fx::from_ratio(cos, 1000), Fx::from_ratio(sin, 1000));
            let turned = Vec2::new(want.x * c + want.y * s, want.y * c - want.x * s);
            let v = if half { turned.scale(Fx::from_ratio(1, 2)) } else { turned };
            let to = pos + v;
            if !self.map.contains(to) || self.nav_blocked_at(to) {
                continue;
            }
            let c = cost(stray, contact(v, turned));
            if c < best.0 {
                best = (c, v);
            }
        }
        pos + best.1
    }

    /// Whether `p` lies in a blocked cell, one a unit may not walk into.
    fn nav_blocked_at(&self, p: Vec2) -> bool {
        let (cx, cy) = self.nav.cell(p);
        self.nav.blocked(cx, cy)
    }

    /// Rebuilds `bodies` from the ground units as they stand before the tick's updates, and
    /// `body_reach`: the widest radius plus the farthest any of them walks in the horizon.
    fn snapshot_bodies(&mut self) {
        let mut bodies = core::mem::take(&mut self.bodies);
        bodies.clear();
        let mut reach = Fx::ZERO;
        for e in self.entities.iter() {
            let d = self.rules.def(e.def);
            if steers(d) && e.inside.is_none() {
                bodies.push(Body { id: e.id, pos: e.pos, vel: e.vel, radius: d.radius });
                reach = reach.max(d.radius + d.speed() * Fx::from_int(STEER_HORIZON));
            }
        }
        bodies.sort_unstable_by_key(|b| (b.pos.x, b.id));
        self.bodies = bodies;
        self.body_reach = reach;
    }

    /// Whether unit `id`, now at `p`, is within three of its radii of the spot it walks to and
    /// another ground unit already stands on that spot. Its move is then done where it is:
    /// pushed off the spot every tick by the unit on it (often one of a later wave sent to the
    /// same place), it would otherwise keep the order, and the AI treats a unit with an order
    /// as busy, for good (measured: three quarters of the units held up 5 s or more on a move).
    fn slot_taken(&self, id: EntityId, p: Vec2, spot: Vec2) -> bool {
        let d = self.rules.def(self.entities.get(id).unwrap().def);
        if d.flies() || p.distance(spot) > d.radius * Fx::from_int(3) {
            return false;
        }
        self.entities.iter().any(|o| {
            let od = self.rules.def(o.def);
            o.id != id
                && od.is_unit()
                && !od.flies()
                && o.inside.is_none()
                && o.pos.distance(spot) < od.radius + d.radius
        })
    }

    /// Whether the straight segment `a`→`b` crosses only free cells, apart from the cells at
    /// its ends (a unit may stand at, and arrive at, an obstacle's edge).
    fn straight_is_free(&self, a: Vec2, b: Vec2) -> bool {
        let (ca, cb) = (self.nav.cell(a), self.nav.cell(b));
        // Every sampled point lies between `a` and `b` on both axes, so its cell is inside
        // the box of the end cells: a box with nothing blocked needs no sampling.
        if !self.nav.any_blocked_in(ca, cb) {
            return true;
        }
        let steps = (a.distance(b).floor_int() / crate::nav::CELL).max(1);
        (1..steps).all(|k| {
            let c = self.nav.cell(a + (b - a).scale(Fx::from_ratio(k, steps)));
            c == ca || c == cb || !self.nav.blocked(c.0, c.1)
        })
    }

    fn update_unit(&mut self, id: EntityId) {
        let e = self.entities.get(id).unwrap();
        // One with its crew dead stands where it is.
        if e.owner.is_none() {
            return;
        }
        if let Order::Sortie { aim, exit, slot, dropped } = e.order {
            self.fly_sortie(id, aim, exit, slot, dropped);
            return;
        }
        if let Order::Orbit { at, aim, slot, until } = e.order {
            self.circle(id, at, aim, slot, until);
            return;
        }
        if !e.stunned() && !self.fly(id) {
            return;
        }
        let e = self.entities.get(id).unwrap();
        let d = self.rules.def(e.def);
        // A speed status scales the unit's own speed and the pace it was given alike, so a
        // boosted unit in a group pulls ahead.
        let boost = e.status_percent(StatusKind::Speed);
        let quicken = |v: Fx| if boost == 100 { v } else { Fx(v.0 * boost as i64 / 100) };
        let (pos, speed, radius, owner) = (e.pos, quicken(d.speed()), d.radius, e.owner.unwrap());
        let order = match e.order {
            Order::Move { target, pace } => Order::Move { target, pace: quicken(pace) },
            Order::AttackMove { dest, pace, engaged } => Order::AttackMove { dest, pace: quicken(pace), engaged },
            o => o,
        };
        let given = e.order;
        let deploy = d.deploy.map(|mut dep| {
            dep.weapon = self.unit_weapon(e, dep.weapon);
            dep
        });
        let state = e.deploy;
        if d.weapon().is_some() || d.deploy.is_some() {
            let e = self.entities.get_mut(id).unwrap();
            e.cooldown = e.cooldown.saturating_sub(1);
        }
        if let Some(container) = self.entities.get(id).unwrap().inside {
            self.fire_from_inside(id, container);
            let c = self.entities.get(container).filter(|c| c.hp > 0 && !c.stunned());
            if let Some((credits, every)) = c.and_then(|c| self.rules.def(c.def).garrison?.earn) {
                self.earn_step(id, 0, credits, every);
            }
            return;
        }
        // Stunned: it stays put and holds fire (its gun still reloads), its orders kept for
        // when it comes round.
        if self.entities.get(id).unwrap().stunned() {
            let e = self.entities.get_mut(id).unwrap();
            e.route = Route::default();
            e.busy_until = 0;
            return;
        }
        // Setting up and packing up take time, during which the unit neither moves nor fires.
        match state {
            DeployState::Deploying(t) | DeployState::Packing(t) if t > 1 => {
                let e = self.entities.get_mut(id).unwrap();
                e.deploy = if matches!(state, DeployState::Deploying(_)) {
                    DeployState::Deploying(t - 1)
                } else {
                    DeployState::Packing(t - 1)
                };
                return;
            }
            DeployState::Deploying(_) => {
                self.entities.get_mut(id).unwrap().deploy = DeployState::Deployed;
                return;
            }
            DeployState::Packing(_) => {
                self.entities.get_mut(id).unwrap().deploy = DeployState::Packed;
                return;
            }
            DeployState::Packed | DeployState::Deployed => {}
        }
        let deployed = state == DeployState::Deployed;
        if !matches!(order, Order::Cast { .. }) {
            self.entities.get_mut(id).unwrap().busy_until = 0;
        }
        let e = self.entities.get(id).unwrap();
        let attacks = matches!(order, Order::Attack { .. } | Order::AttackMove { engaged: Some(_), .. });
        let speed = d.jet.filter(|_| attacks).map_or(speed, |j| quicken(j.attack_speed));
        let armed = d.armed_by.is_none_or(|u| self.player(owner).upgrades.contains(&u));
        let weapon = d.weapon_for(deployed).filter(|_| armed && !self.spent(e)).map(|w| self.unit_weapon(e, w));
        // One that only fires set up: on the move it has the gun, with no reach at all.
        let weapon =
            weapon.or(deploy.map(|dep| crate::defs::Weapon { range: NO_REACH, air_range: None, ..dep.weapon }));
        let loaded = self.tick >= e.second_at;
        let second = d.second.filter(|_| loaded).map(|w| self.unit_weapon(e, w));
        let weapon = self.pick_weapon(weapon, second, order, owner, pos, d.second_leads);
        // A deployed unit given anything that moves it packs up first; the order waits. On an
        // attack-move it stays set up while its howitzer has a target, and moves on after.
        let moves = match order {
            Order::Idle | Order::Attack { .. } => false,
            Order::AttackMove { dest, .. } if dest == pos => false,
            Order::AttackMove { .. } => weapon.is_none_or(|w| self.enemy_in_band(owner, pos, w, Fx::ZERO).is_none()),
            _ => true,
        };
        if deployed && moves {
            self.pack(id);
            return;
        }
        let (new_pos, new_order) = match order {
            Order::Idle => {
                // Guard: an idle armed unit engages what comes close and then walks back. A
                // deployable one first sets up if an enemy is within its main gun's reach. A
                // deployed one can't close in, so only an enemy already in its band counts:
                // one just beyond it would flip it to attack-move and straight back every tick.
                if let Some(dep) = deploy.filter(|_| !deployed)
                    && self.enemy_in_band(owner, pos, dep.weapon, ACQUIRE).is_some()
                {
                    self.start_deploy(id, dep.ticks);
                    return;
                }
                let acquire = if deployed { Fx::ZERO } else { ACQUIRE };
                match weapon.and_then(|w| self.enemy_in_band(owner, pos, w, acquire)) {
                    Some(t) => (pos, Order::AttackMove { dest: pos, pace: speed, engaged: Some(t) }),
                    None => (pos, Order::Idle),
                }
            }
            Order::Move { target, pace } => {
                let (p, arrived) = self.approach(id, target, Fx::ZERO, pace.min(speed));
                (p, if arrived || self.slot_taken(id, p, target) { Order::Idle } else { order })
            }
            Order::Construct { site } => match self.entities.get(site).filter(|s| s.construction.is_some()) {
                None => (pos, Order::Idle),
                Some(s) => {
                    let (site_pos, site_r) = (s.pos, self.rules.def(s.def).radius);
                    let (p, _) = self.approach(id, site_pos, site_r + radius, speed);
                    (p, order)
                }
            },
            Order::Repair { target } => {
                if self.repairs_at(id, target) {
                    let at = self.entities.get(target).unwrap().pos;
                    let (p, _) = self.approach(id, at, self.radius_of(target) + radius, speed);
                    (p, order)
                } else {
                    (pos, Order::Idle)
                }
            }
            // The special shot: close to its range, fire once (as `engage` does, with the special
            // weapon and its own recharge), then stop. A target lost (dead, gone into stealth)
            // or a shot already spent drops the order.
            Order::Special { target } => {
                let tick = self.tick;
                let spec = self.rules.def(self.entities.get(id).unwrap().def).special;
                let seen = self
                    .live_enemy(owner, target)
                    .filter(|t| !self.hidden(t) || self.visions[owner.0 as usize].detected.contains(&t.id))
                    .map(|t| (t.pos, self.rules.def(t.def).radius, self.aloft(t)));
                match (spec, seen) {
                    (Some(s), Some((tpos, tr, flying))) if self.entities.get(id).unwrap().special_at <= tick => {
                        let range = s.weapon.range_vs(flying).unwrap_or(Fx::ZERO);
                        if tpos.distance(pos) - tr > range {
                            (self.approach(id, tpos, tr + range - SLACK, speed).0, order)
                        } else {
                            self.fire_special(id, target, s);
                            (pos, Order::Idle)
                        }
                    }
                    _ => (pos, Order::Idle),
                }
            }
            Order::Cast { slot, aim } => self.cast_step(id, slot, aim, pos, speed),
            Order::Gather { pile, phase } => self.gather_step(id, pile, phase, pos, speed, radius, owner),
            // A target that slips back into stealth (no detector, no recent shot) is lost; one
            // that only walks into the fog is still chased.
            Order::Attack { target } => match (
                weapon,
                self.live_enemy(owner, target)
                    .filter(|t| !self.hidden(t) || self.visions[owner.0 as usize].detected.contains(&t.id))
                    .map(|t| (t.pos, t.def, self.aloft(t))),
            ) {
                // A weapon that can't reach the target's domain (a tank at a helicopter) drops
                // the order, as an attack order on it is refused in the first place.
                (Some(w), Some((tpos, tdef, flying))) if w.harms_at(self.rules.def(tdef), flying) => {
                    let gap = tpos.distance(pos) - self.rules.def(tdef).radius;
                    let reach = w.range_vs(flying).unwrap_or(Fx::ZERO);
                    match deploy {
                        // Packed, with the target beyond the cannon but within the howitzer's
                        // reach: stop and set up rather than drive closer.
                        Some(dep) if !deployed && gap > reach && in_band(dep.weapon, gap, flying) => {
                            self.start_deploy(id, dep.ticks);
                            return;
                        }
                        // Too close for a gun that is all it has.
                        Some(dep) if !deployed && reach < Fx::ZERO && gap < dep.weapon.near() => (pos, order),
                        // Deployed but the target left the howitzer's band: pack up to follow.
                        Some(_) if deployed && !in_band(w, gap, flying) => {
                            self.pack(id);
                            return;
                        }
                        _ => (self.engage(id, target, w, speed), order),
                    }
                }
                _ => (pos, Order::Idle),
            },
            Order::AttackMove { dest, pace, engaged } => match weapon {
                None => (pos, Order::Idle),
                Some(w) => {
                    // Keep the current target while it lives, stays visible and within
                    // acquisition range (a leash: a guard isn't dragged across the map, nor
                    // into the fog); else look around.
                    let target = engaged
                        .filter(|&t| {
                            self.live_enemy(owner, t).is_some_and(|e| {
                                let d = self.rules.def(e.def);
                                self.sees(owner, e)
                                    && w.range_vs(self.aloft(e))
                                        .is_some_and(|r| e.pos.distance(pos) - d.radius <= r + ACQUIRE)
                            })
                        })
                        .or_else(|| self.enemy_in_band(owner, pos, w, ACQUIRE));
                    match target {
                        // A deployed unit can't chase: it fires at what is in its band, else
                        // waits for the guard check (Idle) to pick another target.
                        Some(t) if deployed => {
                            let band = self.entities.get(t).map(|e| {
                                let d = self.rules.def(e.def);
                                (e.pos.distance(pos) - d.radius, self.aloft(e))
                            });
                            if band.is_some_and(|(g, f)| in_band(w, g, f)) {
                                (self.engage(id, t, w, speed), Order::AttackMove { dest, pace, engaged: Some(t) })
                            } else {
                                (pos, Order::Idle)
                            }
                        }
                        Some(t) => (self.engage(id, t, w, speed), Order::AttackMove { dest, pace, engaged: Some(t) }),
                        None if deployed => (pos, Order::Idle),
                        None => {
                            // Nothing for the cannon, but something in the howitzer's band: stop
                            // and set up. The order stays, so it moves on once packed again.
                            if let Some(dep) = deploy
                                && self.enemy_in_band(owner, pos, dep.weapon, Fx::ZERO).is_some()
                            {
                                self.start_deploy(id, dep.ticks);
                                return;
                            }
                            let (p, arrived) = self.approach(id, dest, Fx::ZERO, pace.min(speed));
                            let done = arrived || self.slot_taken(id, p, dest);
                            (p, if done { Order::Idle } else { Order::AttackMove { dest, pace, engaged: None } })
                        }
                    }
                }
            },
            // Walk to the container's edge and get in, if there is still room; else stop.
            Order::Garrison { container } => match self.entities.get(container) {
                Some(c) if self.enterable(owner, container) => {
                    let (cpos, cr) = (c.pos, self.rules.def(c.def).radius);
                    let (p, arrived) = self.approach(id, cpos, cr + radius, speed);
                    if arrived && self.crewless(container) {
                        self.acts.push((id, container, crate::defs::Act::Hijack));
                        return;
                    }
                    if arrived {
                        self.enter(id, container);
                        return;
                    }
                    (p, order)
                }
                _ => (pos, Order::Idle),
            },
            Order::AttackBridge { bridge } => self.attack_bridge_step(id, bridge, weapon, speed),
            Order::RepairBridge { bridge } => self.repair_bridge_step(id, bridge, speed),
            Order::Sortie { .. } | Order::Orbit { .. } => unreachable!("flown by fly_sortie and circle"),
        };
        // The order keeps the pace it was given, not the one a speed status made of it.
        let kept = match (new_order, given) {
            (Order::Move { target, .. }, Order::Move { pace, .. }) => Order::Move { target, pace },
            (Order::AttackMove { dest, engaged, .. }, Order::AttackMove { pace, .. }) => {
                Order::AttackMove { dest, pace, engaged }
            }
            (o, _) => o,
        };
        let new_pos =
            if d.jet.is_some() { self.bank(id, new_pos - pos, speed, new_order == Order::Idle) } else { new_pos };
        let e = self.entities.get_mut(id).unwrap();
        e.pos = self.map.clamp(new_pos);
        // A route belongs to one goal; a new order or gather phase plans its own.
        if new_order != order {
            e.route = Route::default();
        }
        e.order = kept;
        if new_order == Order::Idle {
            e.home = None;
        }
    }

    /// Of a unit's two weapons the one to use now: on an order to attack one thing, whichever
    /// hurts it; else the first while it has a target near, then the second if that has one.
    fn pick_weapon(
        &self,
        first: Option<crate::defs::Weapon>,
        second: Option<crate::defs::Weapon>,
        order: Order,
        owner: PlayerId,
        pos: Vec2,
        second_leads: bool,
    ) -> Option<crate::defs::Weapon> {
        let (Some(a), Some(b)) = (first, second) else { return first.or(second) };
        if second_leads {
            let target = match order {
                Order::Attack { target } | Order::AttackMove { engaged: Some(target), .. } => Some(target),
                _ => self.enemy_in_band(owner, pos, a, ACQUIRE),
            };
            let hard = target.and_then(|t| self.entities.get(t)).is_some_and(|t| {
                let d = self.rules.def(t.def);
                d.armour != crate::defs::Armour::Infantry && b.harms_at(d, self.aloft(t))
            });
            return Some(if hard { b } else { a });
        }
        let use_second = match order {
            Order::Attack { target } => self.entities.get(target).is_some_and(|t| {
                let (d, aloft) = (self.rules.def(t.def), self.aloft(t));
                !a.harms_at(d, aloft) && b.harms_at(d, aloft)
            }),
            _ => {
                self.enemy_in_band(owner, pos, a, ACQUIRE).is_none()
                    && self.enemy_in_band(owner, pos, b, ACQUIRE).is_some()
            }
        };
        Some(if use_second { b } else { a })
    }

    /// `unit` gets in: it takes the container's position, and a neutral building becomes its
    /// player's.
    fn enter(&mut self, unit: EntityId, container: EntityId) {
        let (cpos, owner) = (self.entities.get(container).unwrap().pos, self.entities.get(unit).unwrap().owner);
        let e = self.entities.get_mut(unit).unwrap();
        e.inside = Some(container);
        e.busy_until = 0;
        e.pos = cpos;
        e.order = Order::Idle;
        e.home = None;
        e.route = Route::default();
        let c = self.entities.get_mut(container).unwrap();
        if c.owner.is_none() {
            c.owner = owner;
        }
        self.events.push(Event::Garrisoned { player: owner.unwrap(), unit, container, at: cpos });
    }

    /// A unit inside a container that lets its garrison fire shoots out from the container's
    /// edge: at the nearest visible enemy within its weapon's range plus the container's range
    /// bonus, measured from that edge. It never moves.
    fn fire_from_inside(&mut self, id: EntityId, container: EntityId) {
        let Some(c) = self.entities.get(container) else { return };
        let cdef = self.rules.def(c.def);
        let Some(g) = cdef.garrison.filter(|g| g.fires && !c.stunned()) else { return };
        let e = self.entities.get(id).unwrap();
        let Some(base) = self.rules.def(e.def).weapon() else { return };
        let mut w = self.unit_weapon(e, base);
        // Fired from the edge, reaching the bonus further: centre-based range grows by both.
        let extra = cdef.radius + g.range_bonus;
        w.range += extra;
        w.air_range = w.air_range.map(|r| r + extra);
        let owner = e.owner.unwrap();
        let cpos = c.pos;
        let ready = e.cooldown == 0;
        if let Some(t) = self.enemy_in_band(owner, cpos, w, Fx::ZERO) {
            self.engage(id, t, w, Fx::ZERO);
            // Shots from inside give a hidden vehicle away.
            if cdef.stealth && ready && self.entities.get(id).is_some_and(|e| e.cooldown > 0) {
                let until = Some(self.tick + STEALTH_REVEAL_TICKS);
                self.entities.get_mut(container).unwrap().revealed_until = until;
            }
        }
    }

    /// A finished, powered base defence fires at the nearest enemy it sees in its band, from
    /// its edge: range counts from its footprint, as a garrison's does. It never moves.
    fn update_defense(&mut self, id: EntityId) {
        let e = self.entities.get_mut(id).unwrap();
        e.cooldown = e.cooldown.saturating_sub(1);
        let e = self.entities.get(id).unwrap();
        let d = self.rules.def(e.def);
        let Some(owner) = e.owner.filter(|_| e.is_complete() && e.powered && !e.stunned()) else { return };
        for mut w in d.weapon().into_iter().chain(d.second) {
            w.range += d.radius;
            w.air_range = w.air_range.map(|r| r + d.radius);
            if let Some(t) = self.enemy_in_band(owner, e.pos, w, Fx::ZERO) {
                self.engage(id, t, w, Fx::ZERO);
                return;
            }
        }
    }

    fn start_deploy(&mut self, id: EntityId, ticks: u32) {
        let e = self.entities.get_mut(id).unwrap();
        e.deploy = if ticks == 0 { DeployState::Deployed } else { DeployState::Deploying(ticks) };
        e.route = Route::default();
    }

    fn pack(&mut self, id: EntityId) {
        let ticks = self.rules.def(self.entities.get(id).unwrap().def).deploy.map_or(0, |d| d.ticks);
        let e = self.entities.get_mut(id).unwrap();
        e.deploy = if ticks == 0 { DeployState::Packed } else { DeployState::Packing(ticks) };
    }

    /// `target` if it is a live entity owned by an opponent of `owner` that can be shot (units
    /// and buildings, not neutral resources, not units inside something). Fog is not checked:
    /// an attack order, once given, chases its target through fog while it lives. Whether it
    /// may be given is `attackable`.
    pub(crate) fn live_enemy(&self, owner: PlayerId, target: EntityId) -> Option<&Entity> {
        self.entities.get(target).filter(|t| self.hostile(owner, t.owner) && t.hp > 0 && t.inside.is_none())
    }

    /// Whether `owner` may order an attack on `target`: a live enemy it sees now (a stealth
    /// unit only while detected or revealed), or an enemy building it remembers.
    pub(crate) fn attackable(&self, owner: PlayerId, target: EntityId) -> bool {
        let vision = &self.visions[owner.0 as usize];
        self.live_enemy(owner, target).is_some_and(|t| self.sees(owner, t) || vision.memory.contains_key(&target))
    }

    /// The visible enemy whose edge is nearest `pos`, in the band weapon `w` can fire at: of a
    /// domain it targets (ground or air), no closer than its shell's minimum range and no
    /// further than its range against that domain plus `extra` (the acquisition margin). Units
    /// come before buildings, so a squad fights the army before the walls; ties go to the lower
    /// entity id.
    fn enemy_in_band(&self, owner: PlayerId, pos: Vec2, w: crate::defs::Weapon, extra: Fx) -> Option<EntityId> {
        let near = w.near();
        let mut best: Option<(bool, Fx, EntityId)> = None;
        for e in self.entities.iter() {
            if !self.hostile(owner, e.owner) || e.hp <= 0 || e.inside.is_some() {
                continue;
            }
            let d = self.rules.def(e.def);
            let aloft = self.aloft(e);
            let Some(range) = w.range_vs(aloft) else { continue };
            let reach = range + extra;
            // Cheap box test first: almost every entity is far away, and `distance` is a sqrt.
            let far = reach + d.radius;
            if (e.pos.x - pos.x).abs() > far || (e.pos.y - pos.y).abs() > far {
                continue;
            }
            let gap = (e.pos.distance(pos) - d.radius).max(Fx::ZERO);
            if gap > reach || gap < near || !w.harms_at(d, aloft) || !self.sees(owner, e) {
                continue;
            }
            // What already doesn't work can wait.
            let idle = w.kind.is_some_and(|k| k.subdues()) && e.stunned();
            let key = (idle || !d.is_unit(), gap, e.id);
            if best.is_none_or(|b| key < b) {
                best = Some(key);
            }
        }
        best.map(|(_, _, id)| id)
    }

    /// Unit `id` fires its special shot `s` at `target`: direct damage against the target's
    /// armour, joining this tick's shots, or with a `blast` a projectile that sets the blast
    /// off where the target stood; the shot then recharges, and like any shot it gives a
    /// stealth unit away for `STEALTH_REVEAL_TICKS` (the alpha's `StealthDisableOnFire`) and
    /// ends a cloaking power's cover. The unit's main gun keeps its own cooldown.
    fn fire_special(&mut self, id: EntityId, target: EntityId, s: crate::defs::Special) {
        let t = self.entities.get(target).unwrap();
        let (tpos, tdef) = (t.pos, self.rules.def(t.def));
        let tick = self.tick;
        let e = self.entities.get(id).unwrap();
        let (pos, owner, stealthy) = (e.pos, e.owner.unwrap(), self.stealthy(e));
        let e = self.entities.get_mut(id).unwrap();
        e.special_at = tick + s.cooldown_ticks;
        if stealthy {
            e.revealed_until = Some(tick + STEALTH_REVEAL_TICKS);
        }
        e.cloaked_until = None;
        match s.blast {
            None => self.shots.push((id, owner, target, s.weapon.damage_to(tdef), false)),
            // A rod in flight: about a tenth of the way a tick (the alpha's projectile is far
            // faster than a shell), landing at least a tick later.
            Some(blast) => {
                let lands = tick + (pos.distance(tpos) / Fx::from_int(10)).floor_int().max(1) as u32;
                let source = ShellSource::Blast { def: self.entities.get(id).unwrap().def };
                self.blasts.push(PendingBlast {
                    shooter: id,
                    owner,
                    source,
                    at: tpos,
                    lands,
                    blast,
                    on: None,
                    launch: None,
                });
            }
        }
        self.events.push(Event::SpecialFired { shooter: id, target, from: pos, at: tpos });
    }

    /// Moves unit `id` into range of `target` and fires when the weapon is ready. Returns the
    /// unit's new position. A deployed unit can't move: out of range it just waits. A shell
    /// weapon holds fire at a target inside its minimum range.
    fn engage(&mut self, id: EntityId, target: EntityId, w: crate::defs::Weapon, speed: Fx) -> Vec2 {
        let t = self.entities.get(target).unwrap();
        let (tpos, tdef) = (t.pos, self.rules.def(t.def));
        let (tr, flying) = (tdef.radius, self.aloft(t));
        let e = self.entities.get(id).unwrap();
        let (pos, ready, owner, deployed) =
            (e.pos, e.cooldown == 0, e.owner.unwrap(), e.deploy == DeployState::Deployed);
        let Some(range) = w.range_vs(flying) else { return pos };
        let gap = pos.distance(tpos) - tr;
        if gap > range {
            if deployed {
                return pos;
            }
            // Close to a point just inside range, so separation can't push it back out.
            return self.approach(id, tpos, (tr + range - SLACK).max(Fx::ZERO), speed).0;
        }
        // Terrain between them: a mobile unit closes in until it sees the target (Zero Hour's
        // `outOfWeaponRangeObject` with the view blocked); one that can't move holds fire.
        let sd = self.rules.def(self.entities.get(id).unwrap().def);
        let inside = self.entities.get(id).unwrap().inside.is_some();
        if !inside && self.terrain_blocks(sd, pos, tdef, tpos, w.shell.is_some()) {
            return if deployed { pos } else { self.approach(id, tpos, tr, speed).0 };
        }
        // A plane fires at what is ahead of it. Past its target it flies on until there is room
        // to turn, then comes round for another pass.
        let e = self.entities.get(id).unwrap();
        if e.flight.is_some() {
            let to = tpos - pos;
            if gap >= w.near() && e.vel.x * to.x + e.vel.y * to.y <= Fx::ZERO {
                return self.approach(id, tpos, Fx::ZERO, speed).0;
            }
        }
        self.entities.get_mut(id).unwrap().route = Route::default();
        if !ready || !in_band(w, gap, flying) {
            return pos;
        }
        let tick = self.tick;
        let stealthy = self.stealthy(self.entities.get(id).unwrap());
        let e = self.entities.get_mut(id).unwrap();
        e.cooldown = e.shot(w, tick);
        if let (true, Some(clip), 0) = (sd.second_leads, w.clip, e.clip_spent) {
            // Its magazine is empty: the gun takes over at once.
            (e.second_at, e.cooldown) = (tick + clip.reload_ticks, w.cooldown_ticks);
        }
        // At a marked target everyone fires faster.
        let lit = self.entities.get(target).unwrap().status_percent(StatusKind::Marked) as u32;
        let e = self.entities.get_mut(id).unwrap();
        e.cooldown = (e.cooldown * 100 / lit.max(1)).max(1);
        // Firing gives a stealth unit away for a while, and ends a cloaking power's cover.
        if stealthy {
            e.revealed_until = Some(tick + STEALTH_REVEAL_TICKS);
        }
        e.cloaked_until = None;
        // A hologram fires as its original does, harmlessly.
        let real = self.entities.get(id).unwrap().decoy_until.is_none();
        if w.suicidal {
            // The charge goes off with the unit: its blast, set off as it is swept away.
            self.entities.get_mut(id).unwrap().hp = 0;
            if real {
                self.stats[owner.0 as usize].units_lost += 1;
            }
            return pos;
        }
        let touch = match (w.mark, w.kind) {
            (Some(mark), _) => Some(Touch::Mark(mark)),
            (_, Some(k)) if k.subdues() => Some(Touch::Subdue(w.damage_to(tdef))),
            _ => None,
        };
        if let Some(touch) = touch {
            if real {
                self.touches.push((target, touch));
            }
            // A hit that takes nothing, to be drawn.
            let victim = self.entities.get(target).unwrap().owner;
            let (at, target_def) = (tpos, self.entities.get(target).unwrap().def);
            self.events.push(Event::Hit {
                shooter: id,
                target,
                at,
                damage: 0,
                killed: false,
                splash: false,
                target_def,
                by: owner,
                victim,
            });
            return pos;
        }
        if w.shell.is_none() && w.is_missile() && self.intercepted(owner, tpos) {
            return pos;
        }
        match w.shell {
            None => {
                let damage = w.damage_to(tdef) + self.garrison_bonus_vs(w.garrison_bonus, target);
                self.shots.push((id, owner, target, if real { damage } else { 0 }, false));
                if real && (w.splash > Fx::ZERO || w.outer.is_some()) {
                    self.splash(id, owner, target, tpos, w);
                }
            }
            Some(s) => {
                let flight = (pos.distance(tpos) / s.speed).floor_int().max(1) as u32;
                let lands = self.tick + flight;
                let source = ShellSource::Gun { def: self.entities.get(id).unwrap().def, deployed };
                self.shells.push(ShellInFlight {
                    shooter: id,
                    owner,
                    from: pos,
                    at: tpos,
                    fired: self.tick,
                    lands,
                    damage: if real { w.damage } else { 0 },
                    bonus: if real { w.bonus } else { [0; 4] },
                    radius: s.radius,
                    garrison_bonus: if real { w.garrison_bonus } else { 0 },
                    kind: w.kind,
                    outer: w.outer.filter(|_| real),
                    source,
                });
                self.events.push(Event::Fired { shooter: id, from: pos, at: tpos, lands, source });
            }
        }
        pos
    }

    /// Shells due this tick land: every live enemy of the shooter's owner whose edge is within
    /// the blast radius of the impact point takes the shell's damage against its armour. The
    /// damage joins this tick's direct shots, so it applies together with them.
    fn land_shells(&mut self) {
        let tick = self.tick;
        // A power's missiles and an ability's later throws leave on a later tick than the
        // order: shown as they go.
        let delayed = |s: &&ShellInFlight| s.shooter == POWER_SOURCE || matches!(s.source, ShellSource::Ability { .. });
        for s in self.shells.iter().filter(|s| s.fired == tick && delayed(s) && s.from != s.at) {
            let (shooter, from, at, lands, source) = (s.shooter, s.from, s.at, s.lands, s.source);
            self.events.push(Event::Fired { shooter, from, at, lands, source });
        }
        let (due, flying): (Vec<_>, Vec<_>) =
            core::mem::take(&mut self.shells).into_iter().partition(|s| s.lands <= tick);
        self.shells = flying;
        for s in due {
            let gun = match s.source {
                ShellSource::Gun { def, deployed } => self.rules.def(def).weapon_for(deployed),
                _ => None,
            };
            if gun.is_some_and(|w| w.is_missile()) && self.intercepted(s.owner, s.at) {
                continue;
            }
            if let Some(r) = gun.and_then(|w| w.shell).and_then(|s| s.residue).filter(|_| s.damage > 0) {
                self.clouds.push(Cloud {
                    owner: s.owner,
                    at: s.at,
                    radius: r.radius,
                    damage: r.damage,
                    kind: r.kind,
                    from: tick,
                    until: tick + r.ticks,
                });
            }
            self.events.push(Event::Landed { at: s.at, radius: s.radius, source: s.source });
            for e in self.entities.iter() {
                // Units inside something take nothing: the building or vehicle shields them.
                if !self.hostile(s.owner, e.owner) || e.hp <= 0 || e.inside.is_some() {
                    continue;
                }
                let d = self.rules.def(e.def);
                // Shells burst on the ground; aircraft overhead are untouched.
                if self.aloft(e) {
                    continue;
                }
                let Some(damage) = s.burst().damage_at(d, e.pos.distance(s.at) - d.radius) else { continue };
                // A hologram's shell (no damage at all) bursts for show only.
                let harmless = s.damage == 0 && s.bonus == [0; 4] && s.outer.is_none();
                let damage = if harmless { 0 } else { damage + self.garrison_bonus_vs(s.garrison_bonus, e.id) };
                self.shots.push((s.shooter, s.owner, e.id, damage, true));
            }
        }
    }

    /// Whether an enemy of `owner` with a point defence near `at` shoots down their missile
    /// about to hit there; its lasers then recharge.
    fn intercepted(&mut self, owner: PlayerId, at: Vec2) -> bool {
        let tick = self.tick;
        let guard = self.entities.iter().find_map(|e| {
            let g = self.rules.def(e.def).guard?;
            let able = e.hp > 0 && e.inside.is_none() && !e.stunned() && e.decoy_until.is_none();
            let ready = able && e.guard_at <= tick && self.hostile(owner, e.owner);
            (ready && e.pos.distance(at) <= g.range).then_some((e.id, e.pos, g.ticks))
        });
        let Some((by, from, ticks)) = guard else { return false };
        self.entities.get_mut(by).unwrap().guard_at = tick + ticks;
        self.events.push(Event::Intercepted { by, from, at });
        true
    }

    /// Every second, units that burn what is near them (`Def::aura`) do.
    fn radiate(&mut self) {
        if !self.tick.is_multiple_of(TICKS_PER_SECOND) {
            return;
        }
        for b in self.entities.iter() {
            let Some(a) = self.rules.def(b.def).aura.filter(|a| a.damage > 0) else { continue };
            let Some(owner) = b.owner.filter(|_| b.hp > 0 && b.inside.is_none() && !b.stunned()) else { continue };
            if b.decoy_until.is_some() {
                continue;
            }
            for e in self.entities.iter() {
                let d = self.rules.def(e.def);
                let near = self.hostile(owner, e.owner) && e.hp > 0 && e.inside.is_none() && !self.aloft(e);
                if !near || e.pos.distance(b.pos) - d.radius > a.radius {
                    continue;
                }
                let damage = d.resists.map_or(a.damage, |r| crate::defs::resisted(a.damage, a.kind, r));
                if damage > 0 {
                    self.shots.push((b.id, owner, e.id, damage, true));
                }
            }
        }
    }

    /// This tick's marks and interference take hold, and interference wears off, twice a
    /// second. What has taken as much as it has hit points stops working (it is stunned) until
    /// it is below that again; it can take only so much more, so it comes round soon after.
    ///
    /// src: Zero Hour's `SubdualDamageCap`, `HealRate` and `HealAmount`: twice a vehicle's hit
    /// points and 50 every half second, a building's and 200 more and 100.
    fn resolve_touches(&mut self) {
        const WEAR: u32 = TICKS_PER_SECOND / 2;
        let tick = self.tick;
        let scale = self.rules.hp_scale;
        let rate = |building: bool| scale * if building { 100 } else { 50 };
        for (id, touch) in core::mem::take(&mut self.touches) {
            let Some(e) = self.entities.get(id).filter(|e| e.hp > 0 && e.decoy_until.is_none()) else { continue };
            let (max, building) = (self.max_hp(e), self.rules.def(e.def).is_building());
            let cap = if building { max.saturating_add(200 * scale) } else { max.saturating_mul(2) };
            let e = self.entities.get_mut(id).unwrap();
            match touch {
                Touch::Mark(mark) => e.add_status(mark, tick),
                Touch::Subdue(amount) => {
                    e.subdued = e.subdued.saturating_add(amount).min(cap);
                    if e.subdued >= max {
                        let ticks = ((e.subdued - max) / rate(building)) as u32 * WEAR + WEAR;
                        e.add_status(crate::defs::StatusEffect { kind: StatusKind::Stun, percent: 0, ticks }, tick);
                    }
                }
            }
        }
        if tick.is_multiple_of(WEAR) {
            for e in self.entities.iter_mut().filter(|e| e.subdued > 0) {
                e.subdued = (e.subdued - rate(self.rules.def(e.def).is_building())).max(0);
            }
        }
    }

    /// Every second, each active toxin cloud damages every enemy ground unit and building of
    /// its owner's within its radius (aircraft and units inside something are untouched, as
    /// with shells). Clouds past their end are dropped.
    fn poison_clouds(&mut self) {
        let tick = self.tick;
        self.clouds.retain(|c| c.until > tick);
        if !tick.is_multiple_of(TICKS_PER_SECOND) {
            return;
        }
        for c in self.clouds.iter().filter(|c| c.from <= tick) {
            for e in self.entities.iter() {
                if !self.hostile(c.owner, e.owner) || e.hp <= 0 || e.inside.is_some() {
                    continue;
                }
                let d = self.rules.def(e.def);
                if self.aloft(e) || e.pos.distance(c.at) - d.radius > c.radius {
                    continue;
                }
                let damage = match (c.kind, d.resists) {
                    (Some(kind), Some(r)) => crate::defs::resisted(c.damage, kind, r),
                    _ => c.damage,
                };
                if damage > 0 {
                    self.shots.push((POWER_SOURCE, c.owner, e.id, damage, true));
                }
            }
        }
    }

    /// `bonus` if `target` has units inside it now, else 0.
    fn garrison_bonus_vs(&self, bonus: i32, target: EntityId) -> i32 {
        if bonus != 0 && self.entities.iter().any(|e| e.inside == Some(target)) { bonus } else { 0 }
    }

    /// Area powers due this tick take effect (`defs::Field`): damage joins this tick's shots,
    /// statuses, healing and ranks apply at once.
    fn land_fields(&mut self) {
        let tick = self.tick;
        let (due, later): (Vec<_>, Vec<_>) =
            core::mem::take(&mut self.fields).into_iter().partition(|f| f.lands <= tick);
        self.fields = later;
        for p in due {
            let (f, owner) = (p.field, p.owner);
            let status = |s: Option<(StatusKind, i32)>| {
                s.map(|(kind, percent)| crate::defs::StatusEffect { kind, percent, ticks: f.ticks })
            };
            for id in self.entities.ids() {
                let e = self.entities.get(id).unwrap();
                let d = self.rules.def(e.def);
                if e.hp <= 0 || e.inside.is_some() || e.pos.distance(p.at) - d.radius > f.radius {
                    continue;
                }
                if f.emp && self.hostile(owner, e.owner) && !d.is_support_jet() {
                    self.pulse(id, owner, f.ticks);
                    continue;
                }
                if self.aloft(e) {
                    continue;
                }
                let vehicle = d.is_unit() && d.armour != crate::defs::Armour::Infantry;
                if self.hostile(owner, e.owner) {
                    if f.damage > 0 {
                        self.shots.push((POWER_SOURCE, owner, id, f.damage, true));
                    }
                    if d.is_unit() && (vehicle || !f.vehicles) {
                        let e = self.entities.get_mut(id).unwrap();
                        for s in f.enemies.into_iter().filter_map(status) {
                            e.add_status(s, tick);
                        }
                    }
                } else if e.owner == Some(owner) && !d.is_support_jet() && (vehicle || !f.vehicles) {
                    if d.is_unit() {
                        self.promote(id, f.ranks);
                        let e = self.entities.get_mut(id).unwrap();
                        for s in f.allies.into_iter().filter_map(status) {
                            e.add_status(s, tick);
                        }
                    }
                    if f.hp > 0 {
                        let max = self.max_hp(self.entities.get(id).unwrap());
                        let e = self.entities.get_mut(id).unwrap();
                        e.hp = (e.hp + f.hp).min(max);
                    }
                }
            }
            let hostile = f.damage > 0 || f.emp || f.enemies.iter().any(Option::is_some);
            self.events.push(Event::FieldLanded { player: owner, slot: p.slot, at: p.at, radius: f.radius, hostile });
        }
    }

    /// Unit `id` gains `ranks` veterancy ranks, as far as rank 3: its experience rises to the
    /// new rank's threshold, with a first rank's extra hit points as a kill would bring them.
    fn promote(&mut self, id: EntityId, ranks: u8) {
        let e = self.entities.get(id).unwrap();
        let Some(v) = self.rules.def(e.def).veterancy.filter(|_| ranks > 0) else { return };
        let before = self.rank(e);
        let after = (before + ranks).min(3);
        if after == before {
            return;
        }
        let (owner, at) = (e.owner, e.pos);
        let old = self.max_hp(e);
        let e = self.entities.get_mut(id).unwrap();
        e.experience = e.experience.max(v.experience[after as usize - 1]);
        self.raise_hp(id, old);
        if let Some(player) = owner {
            self.events.push(Event::Promoted { player, unit: id, rank: after, at });
        }
    }

    /// A promotion raised unit `id`'s maximum hit points from `old`: its current ones rise with
    /// it, by as much (the alpha's), or, where ranks are percentages, in proportion (Zero
    /// Hour's `PRESERVE_RATIO`).
    fn raise_hp(&mut self, id: EntityId, old: i32) {
        let e = self.entities.get(id).unwrap();
        let max = self.max_hp(e);
        let share = self.rules.def(e.def).veterancy.is_some_and(|v| v.gains.is_some());
        let e = self.entities.get_mut(id).unwrap();
        if e.hp > 0 {
            e.hp = if share { (e.hp as i64 * max as i64 / old.max(1) as i64) as i32 } else { e.hp + max - old };
        }
    }

    /// What waits for an enemy to come near (`Def::trip`) goes off as one does.
    fn trip_mines(&mut self) {
        for id in self.entities.ids() {
            let m = self.entities.get(id).unwrap();
            let (at, reach) = (m.pos, self.rules.def(m.def).trip);
            let Some(owner) = m.owner.filter(|_| reach > Fx::ZERO && m.hp > 0 && m.is_complete() && !m.stunned())
            else {
                continue;
            };
            let near = |e: &Entity| {
                let d = self.rules.def(e.def);
                d.is_unit()
                    && !d.flies()
                    && e.hp > 0
                    && e.inside.is_none()
                    && self.hostile(owner, e.owner)
                    && e.pos.distance(at) - d.radius <= reach
            };
            if self.entities.iter().any(near) {
                self.go_off(id);
            }
        }
    }

    /// `id` sets itself off: its blast follows as it is swept away (`cleanup`).
    pub(crate) fn go_off(&mut self, id: EntityId) {
        let e = self.entities.get_mut(id).unwrap();
        e.hp = 0;
        if let Some(owner) = e.owner {
            let unit = self.rules.def(e.def).is_unit();
            let s = &mut self.stats[owner.0 as usize];
            if unit { s.units_lost += 1 } else { s.buildings_lost += 1 }
        }
    }

    /// Blasts due this tick go off: every live enemy ground unit and building of the blast's
    /// owner whose edge is within its radius takes its damage against its armour (allies are
    /// spared), joining this tick's shots; a lingering cloud starts where it has one.
    fn land_blasts(&mut self) {
        let tick = self.tick;
        self.carry_charges();
        for b in &self.blasts {
            if let Some((_, from)) = b.launch.filter(|l| l.0 == tick) {
                let (shooter, at, lands, source) = (b.shooter, b.at, b.lands, b.source);
                self.events.push(Event::Fired { shooter, from, at, lands, source });
            }
        }
        let (due, later): (Vec<_>, Vec<_>) =
            core::mem::take(&mut self.blasts).into_iter().partition(|b| b.lands <= tick);
        self.blasts = later;
        for p in due {
            let b = p.blast;
            self.events.push(Event::Landed { at: p.at, radius: b.radius, source: p.source });
            for e in self.entities.iter() {
                if !self.hostile(p.owner, e.owner) || e.hp <= 0 || e.inside.is_some() {
                    continue;
                }
                let d = self.rules.def(e.def);
                if self.aloft(e) {
                    continue;
                }
                let Some(damage) = b.burst().damage_at(d, e.pos.distance(p.at) - d.radius) else { continue };
                self.shots.push((p.shooter, p.owner, e.id, damage, true));
            }
            if b.cloud_ticks > 0 {
                let (radius, damage) = (b.cloud_radius, b.cloud_damage);
                self.clouds.push(Cloud {
                    owner: p.owner,
                    at: p.at,
                    radius,
                    damage,
                    kind: b.cloud_kind,
                    from: tick,
                    until: tick + b.cloud_ticks,
                });
            }
        }
    }

    /// Statuses ending on the coming tick are dropped as this one closes, so between steps
    /// (where the AI, the client and the next tick look) every entry left is active.
    fn expire_statuses(&mut self) {
        let tick = self.tick;
        for e in self.entities.iter_mut().filter(|e| !e.statuses.is_empty()) {
            e.statuses.retain(|s| s.until > tick + 1);
        }
    }

    /// `player`'s power in `slot` at `at`. A power aims only at ground the player has explored,
    /// so it can't be used to scout, unless it is `blind`. Barrage shells, airstrike bombs and
    /// missiles fly like artillery shells, with no shooter entity (`POWER_SOURCE`), and are
    /// hashed with every other shell.
    fn use_power(&mut self, player: PlayerId, slot: u8, at: Vec2) -> Result<(), Reject> {
        if self.map.contains(at) && self.redirect(player, slot, at) {
            return Ok(());
        }
        let power = self.power_in(player, slot).ok_or(Reject::PowerNotReady)?;
        if self.power_wait(player, slot).is_none_or(|t| t > 0) {
            return Err(Reject::PowerNotReady);
        }
        if !self.map.contains(at) || (!power.blind && !self.visions[player.0 as usize].is_explored(at)) {
            return Err(Reject::InvalidTarget);
        }
        match power.kind {
            PowerKind::Barrage { shells, delay_ticks, every_ticks, damage, bonus, radius } => {
                // A fixed pattern, not the RNG: the point first, then around it.
                for k in 0..shells {
                    let spot = if k == 0 { at } else { self.map.clamp(at + around(k - 1, radius * Fx::from_int(2))) };
                    self.shells.push(ShellInFlight {
                        shooter: POWER_SOURCE,
                        owner: player,
                        from: at,
                        at: spot,
                        fired: self.tick,
                        lands: self.tick + delay_ticks + k * every_ticks,
                        damage,
                        bonus,
                        radius,
                        garrison_bonus: 0,
                        kind: None,
                        outer: None,
                        source: ShellSource::Power { player, slot },
                    });
                }
            }
            PowerKind::Field(field) => {
                let lands = self.tick + field.delay_ticks;
                self.fields.push(PendingField { owner: player, slot, at, lands, field });
            }
            PowerKind::Ambush { def, count } => {
                // Every squad needs open ground (walkable, no water, cliff or bridge deck within
                // its radius): the point itself and each ring spot, else the power is refused.
                let r = self.rules.def(def).radius;
                let spread = r * Fx::from_int(2);
                let spots: Vec<Vec2> =
                    (0..count).map(|k| if k == 0 { at } else { self.map.clamp(at + around(k - 1, spread)) }).collect();
                // Under rules with sciences only the point has to be; the others stand as near as they can.
                let near = power.science.is_some();
                let flies = self.rules.def(def).flies();
                let asked = if near { &spots[..1] } else { &spots[..] };
                if !flies && asked.iter().any(|&p| !self.map.walkable(p) || self.map.terrain_within(p, r)) {
                    return Err(Reject::InvalidTarget);
                }
                for pos in spots {
                    let pos = if near && !flies { self.nav.free_point(pos) } else { pos };
                    self.spawn_owned(def, player, pos);
                    self.stats[player.0 as usize].units_built += 1;
                    self.events.push(Event::Produced { player, def, at: pos });
                }
            }
            PowerKind::Airstrike { def, jets, spread, .. } => {
                let (entry, exit) = self.flight_line(player, at);
                let side = perpendicular(exit - entry, spread);
                for k in 0..jets {
                    // Side by side, centred on the line: 0, +1, -1, +2, -2, ... spreads.
                    let n = Fx::from_int((k as i64 + 1) / 2 * if k % 2 == 1 { 1 } else { -1 });
                    let offset = side.scale(n);
                    self.launch(def, player, entry + offset, at + offset, exit + offset, slot);
                }
            }
            PowerKind::Recon { def } => {
                let (entry, exit) = self.flight_line(player, at);
                self.launch(def, player, entry, at, exit, slot);
            }
            PowerKind::Missiles {
                missiles,
                delay_ticks,
                every_ticks,
                speed,
                spread,
                damage,
                radius,
                cloud_radius,
                cloud_damage,
                cloud_ticks,
            } => {
                // From the building that launches them (the first standing one), else the start.
                let site = power.requires.and_then(|d| {
                    self.entities
                        .iter()
                        .find(|e| e.owner == Some(player) && e.def == d && e.is_complete())
                        .map(|e| e.pos)
                });
                let from = site.or(self.start(player)).unwrap_or(at);
                let flight = (from.distance(at) / speed.max(Fx::ONE)).floor_int().max(1) as u32;
                let mut last = self.tick;
                // A fixed pattern, not the RNG: the point first, then around it.
                for k in 0..missiles {
                    let spot = if k == 0 { at } else { self.map.clamp(at + around(k - 1, spread)) };
                    let fired = self.tick + delay_ticks + k * every_ticks;
                    last = fired + flight;
                    self.shells.push(ShellInFlight {
                        shooter: POWER_SOURCE,
                        owner: player,
                        from,
                        at: spot,
                        fired,
                        lands: last,
                        damage,
                        bonus: [0; 4],
                        radius,
                        garrison_bonus: 0,
                        kind: None,
                        outer: None,
                        source: ShellSource::Power { player, slot },
                    });
                }
                if cloud_ticks > 0 {
                    self.clouds.push(Cloud {
                        owner: player,
                        at,
                        radius: cloud_radius,
                        damage: cloud_damage,
                        kind: None,
                        from: last,
                        until: last + cloud_ticks,
                    });
                }
            }
            PowerKind::Cloak { radius, ticks } => {
                let until = self.tick + ticks;
                for id in self.entities.ids() {
                    let e = self.entities.get(id).unwrap();
                    let d = self.rules.def(e.def);
                    if e.owner == Some(player)
                        && d.is_unit()
                        && !d.is_support_jet()
                        && e.hp > 0
                        && e.pos.distance(at) <= radius
                    {
                        self.entities.get_mut(id).unwrap().cloaked_until = Some(until);
                    }
                }
            }
            PowerKind::Decoys { radius, ticks } => {
                // Each copy appears beside its original, on open ground, its order copied too,
                // so a group on the move goes on as one twice its size.
                let until = self.tick + ticks;
                let originals: Vec<(DefId, Vec2, Order)> = self
                    .entities
                    .iter()
                    .filter(|e| {
                        let d = self.rules.def(e.def);
                        e.owner == Some(player)
                            && d.is_unit()
                            && d.weapon().is_some()
                            && !d.flies()
                            && e.hp > 0
                            && e.inside.is_none()
                            && e.decoy_until.is_none()
                            && e.pos.distance(at) <= radius
                    })
                    .map(|e| (e.def, e.pos, e.order))
                    .collect();
                if originals.is_empty() {
                    return Err(Reject::InvalidTarget);
                }
                for (k, (def, pos, order)) in originals.into_iter().enumerate() {
                    let r = self.rules.def(def).radius * Fx::from_int(2) + SLACK;
                    let spot = self.nav.free_point(self.map.clamp(pos + around(k as u32 % 8, r)));
                    let copy = self.spawn_owned(def, player, spot);
                    let e = self.entities.get_mut(copy).unwrap();
                    e.decoy_until = Some(until);
                    e.order = match order {
                        Order::Move { .. } | Order::AttackMove { .. } | Order::Attack { .. } => order,
                        _ => Order::Idle,
                    };
                }
            }
            PowerKind::Sabotage { damage } => {
                // The visible enemy building under the point, nearest its centre first.
                let target = self
                    .entities
                    .iter()
                    .filter(|e| {
                        let d = self.rules.def(e.def);
                        self.hostile(player, e.owner)
                            && d.is_building()
                            && e.hp > 0
                            && e.pos.distance(at) <= d.radius
                            && self.sees(player, e)
                    })
                    .min_by_key(|e| (e.pos.distance(at), e.id))
                    .map(|e| (e.id, e.pos, self.rules.def(e.def).radius))
                    .ok_or(Reject::InvalidTarget)?;
                let (id, pos, radius) = target;
                self.shots.push((POWER_SOURCE, player, id, damage, false));
                // No shell flies: the charge goes off in the building, drawn and heard as a
                // power's blast there.
                self.events.push(Event::Landed { at: pos, radius, source: ShellSource::Power { player, slot } });
            }
            PowerKind::Shelling { .. }
            | PowerKind::Flyby { .. }
            | PowerKind::Beam { .. }
            | PowerKind::Gunship { .. }
            | PowerKind::CashHack { .. }
            | PowerKind::Raise { .. }
            | PowerKind::Scramble { .. } => self.call(player, slot, &power, at)?,
        }
        self.players[player.0 as usize].power_ready[slot as usize] = Some(self.tick + power.cooldown_ticks);
        self.events.push(Event::PowerUsed { player, slot, at });
        Ok(())
    }

    /// Where `player`'s jets enter and leave for a pass over `at`: in from the map edge behind
    /// their start, along the line from the start through `at`, and out the edge beyond. With
    /// `at` on the start itself, they come in from the map's left edge.
    pub(crate) fn flight_line(&self, player: PlayerId, at: Vec2) -> (Vec2, Vec2) {
        let home = self.map.spawns.get(player.0 as usize).copied().unwrap_or(at);
        let delta = at - home;
        let dir =
            if delta.length() < Fx::ONE { Vec2::new(Fx::ONE, Fx::ZERO) } else { delta.scale(Fx::ONE / delta.length()) };
        // Far enough to clear the map from any point on it.
        let far = (self.map.width + self.map.height) * Fx::from_int(2);
        (edge_point(&self.map, at, dir.scale(-Fx::ONE), far), edge_point(&self.map, at, dir, far))
    }

    /// A support jet appears at `entry` on its way to `aim`.
    pub(crate) fn launch(&mut self, def: DefId, player: PlayerId, entry: Vec2, aim: Vec2, exit: Vec2, slot: u8) {
        let (aim, exit) = (self.map.clamp(aim), self.map.clamp(exit));
        let id = self.spawn_owned(def, player, self.map.clamp(entry));
        self.entities.get_mut(id).unwrap().order = Order::Sortie { aim, exit, slot, dropped: false };
    }

    /// A jet's pass: straight at full speed to its aim point, where an airstrike's jet drops
    /// its bombs (a line along its heading, centred on the point, landing a tick apart), then
    /// on to the exit, where it leaves the map without counting as lost.
    fn fly_sortie(&mut self, id: EntityId, aim: Vec2, exit: Vec2, slot: u8, dropped: bool) {
        let e = self.entities.get(id).unwrap();
        let (pos, owner, speed) = (e.pos, e.owner.unwrap(), self.rules.def(e.def).speed());
        if !dropped {
            let next = pos.step_toward(aim, speed);
            self.entities.get_mut(id).unwrap().pos = next;
            if next == aim {
                let kind = self.power_in(owner, slot).map(|p| p.kind);
                if let Some(kind @ PowerKind::Flyby { .. }) = kind {
                    self.let_go(owner, slot, aim, exit, kind);
                }
                if let Some(PowerKind::Airstrike { bombs, spacing, damage, bonus, radius, .. }) = kind {
                    let heading = exit - aim;
                    let step =
                        if heading.length() < Fx::ONE { Vec2::ZERO } else { heading.scale(spacing / heading.length()) };
                    for k in 0..bombs {
                        let along = Fx::from_int(k as i64) - Fx::from_ratio(bombs as i64 - 1, 2);
                        self.shells.push(ShellInFlight {
                            shooter: POWER_SOURCE,
                            owner,
                            from: aim,
                            at: self.map.clamp(aim + step.scale(along)),
                            fired: self.tick,
                            lands: self.tick + 1 + k,
                            damage,
                            bonus,
                            radius,
                            garrison_bonus: 0,
                            kind: None,
                            outer: None,
                            source: ShellSource::Power { player: owner, slot },
                        });
                    }
                }
                self.entities.get_mut(id).unwrap().order = Order::Sortie { aim, exit, slot, dropped: true };
            }
            return;
        }
        let next = pos.step_toward(exit, speed);
        let e = self.entities.get_mut(id).unwrap();
        e.pos = next;
        if next == exit {
            // Gone home: removed now, so nothing counts it as a loss.
            self.entities.despawn(id);
        }
    }

    /// Applies this tick's shots together, so every unit alive at the start of the tick fires
    /// and the outcome does not depend on entity order: two units that shoot each other both
    /// land their hit. `killed` is reported once, by the shot that took the target to zero.
    /// The target's toughness upgrades scale each hit (at least 1 damage still lands), then
    /// its toughness status (Bulwark).
    fn resolve_shots(&mut self) {
        for (shooter, by, target, damage, splash) in core::mem::take(&mut self.shots) {
            let Some(t) = self.entities.get(target) else { continue };
            // A hologram goes at the first hit, whatever it was hit by: nothing to kill, no
            // experience, no loss. To the shooter it looks like any hit.
            if t.decoy_until.is_some() {
                let (at, victim, def) = (t.pos, t.owner, t.def);
                if t.hp > 0 {
                    self.entities.get_mut(target).unwrap().hp = 0;
                    self.events.push(Event::Hit {
                        shooter,
                        target,
                        at,
                        damage,
                        killed: true,
                        splash,
                        target_def: def,
                        by,
                        victim,
                    });
                }
                continue;
            }
            let toughness: i32 = t.owner.map_or(0, |o| {
                self.effects(o, t.def)
                    .map(|x| match x {
                        Effect::Toughness { percent } => percent - 100,
                        _ => 0,
                    })
                    .sum()
            });
            // A hologram's shots (damage 0, `engage`) hit nothing; the rest deal at least 1.
            let damage = if toughness == 0 || damage == 0 { damage } else { (damage * (100 + toughness) / 100).max(1) };
            let shield = t.status_percent(StatusKind::Toughness);
            let damage = if shield == 100 || damage == 0 { damage } else { (damage * shield / 100).max(1) };
            // A skirmish Easy AI hits a human's units and buildings for two thirds, as Zero
            // Hour's Easy gives them 150% health.
            let human = t.owner.is_some_and(|o| self.ai_level(o).is_none());
            let damage = if damage > 0 && human && self.handicapped(by) { (damage * 2 / 3).max(1) } else { damage };
            let tick = self.tick;
            let t = self.entities.get_mut(target).unwrap();
            let was_alive = t.hp > 0;
            t.hp -= damage;
            if damage > 0 {
                t.last_hit = Some(tick);
            }
            let killed = was_alive && t.hp <= 0;
            let at = t.pos;
            let rank = rank_for(self.rules.def(t.def).veterancy, t.experience);
            let (victim, def, finished) = (t.owner, t.def, t.is_complete());
            if let Some(v) = victim
                && damage > 0
                && self.entities.get(shooter).is_some_and(|s| self.rules.def(s.def).stealth)
            {
                self.players[v.0 as usize].hit_by_stealth = true;
            }
            self.events.push(Event::Hit { shooter, target, at, damage, killed, splash, target_def: def, by, victim });
            if killed {
                self.stats[by.0 as usize].kills += 1;
                if let Some(v) = victim {
                    let s = &mut self.stats[v.0 as usize];
                    if self.rules.def(def).is_unit() { s.units_lost += 1 } else { s.buildings_lost += 1 }
                }
                self.gain_experience(shooter, self.rules.def(def).experience[rank as usize]);
                if let Some(v) = victim.filter(|_| finished) {
                    self.reward(by, v, def, rank, at);
                }
            }
        }
    }

    /// The shooter of a kill (if it still stands: a shell's gun may be gone) gains `xp`, scaled
    /// by its owner's experience effects. A rank reached raises its maximum hit points by the
    /// rank's health and its current ones by the same amount, as Zero Hour keeps the ratio when
    /// a promotion raises the maximum.
    pub(crate) fn gain_experience(&mut self, shooter: EntityId, xp: u32) {
        let Some(e) = self.entities.get(shooter) else { return };
        let Some(v) = self.rules.def(e.def).veterancy else { return };
        let (before, owner, at) = (self.rank(e), e.owner, e.pos);
        let extra: u32 = owner.map_or(0, |o| {
            self.effects(o, e.def)
                .map(|x| match x {
                    Effect::Experience { percent } => percent.saturating_sub(100),
                    _ => 0,
                })
                .sum()
        });
        let xp = xp + xp * extra / 100;
        let old = self.max_hp(e);
        let e = self.entities.get_mut(shooter).unwrap();
        e.experience += xp;
        let after = rank_for(Some(v), e.experience);
        if after == before {
            return;
        }
        self.raise_hp(shooter, old);
        if let Some(player) = owner {
            self.events.push(Event::Promoted { player, unit: shooter, rank: after, at });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn gather_step(
        &mut self,
        id: EntityId,
        pile: EntityId,
        phase: GatherPhase,
        pos: Vec2,
        speed: Fx,
        radius: Fx,
        owner: PlayerId,
    ) -> (Vec2, Order) {
        let spec = self.rules.def(self.entities.get(id).unwrap().def).collector().unwrap();
        let live_pile = |w: &World, p: EntityId| {
            w.entities.get(p).filter(|e| e.resource > 0).map(|e| (e.pos, w.rules.def(e.def).radius))
        };
        let live_depot = |w: &World, d: EntityId| {
            w.entities
                .get(d)
                .filter(|e| e.owner == Some(owner) && e.is_complete())
                .map(|e| (e.pos, w.rules.def(e.def).radius))
        };
        match phase {
            GatherPhase::ToPile => {
                let (pile, (ppos, prad)) = match live_pile(self, pile) {
                    Some(info) => (pile, info),
                    None => match self.nearest_pile(pos) {
                        Some(next) => (next, live_pile(self, next).unwrap()),
                        None => return (pos, Order::Idle),
                    },
                };
                let (p, arrived) = self.approach(id, ppos, prad + radius, speed);
                let phase =
                    if arrived { GatherPhase::Loading { ticks_left: spec.load_ticks } } else { GatherPhase::ToPile };
                (p, Order::Gather { pile, phase })
            }
            GatherPhase::Loading { ticks_left }
                if ticks_left == spec.load_ticks && self.dock_taken(id, pile, |c| c.load_ticks) =>
            {
                (pos, Order::Gather { pile, phase })
            }
            GatherPhase::Loading { ticks_left } if ticks_left > 1 => {
                (pos, Order::Gather { pile, phase: GatherPhase::Loading { ticks_left: ticks_left - 1 } })
            }
            GatherPhase::Loading { .. } => {
                let Some(pe) = self.entities.get_mut(pile).filter(|e| e.resource > 0) else {
                    return (pos, Order::Gather { pile, phase: GatherPhase::ToPile });
                };
                let take = spec.capacity.min(pe.resource);
                pe.resource -= take;
                let u = self.entities.get_mut(id).unwrap();
                u.cargo += take;
                let home = u.home.filter(|&h| live_depot(self, h).is_some());
                // The nearest supply center with room, so a newer one closer to the pile takes
                // over from the one the collector was trained at.
                let depot = self.depot_for(owner, pos, home);
                match depot {
                    Some(depot) => {
                        self.entities.get_mut(id).unwrap().home = Some(depot);
                        (pos, Order::Gather { pile, phase: GatherPhase::ToDepot { depot } })
                    }
                    None => (pos, Order::Idle),
                }
            }
            GatherPhase::ToDepot { depot } => match live_depot(self, depot) {
                None => match self.find_depot(owner, pos) {
                    Some(next) => {
                        self.entities.get_mut(id).unwrap().home = Some(next);
                        (pos, Order::Gather { pile, phase: GatherPhase::ToDepot { depot: next } })
                    }
                    None => (pos, Order::Idle),
                },
                Some((dpos, drad)) => {
                    let (p, arrived) = self.approach(id, dpos, drad + radius, speed);
                    let phase = if arrived {
                        GatherPhase::Unloading { depot, ticks_left: spec.unload_ticks }
                    } else {
                        GatherPhase::ToDepot { depot }
                    };
                    (p, Order::Gather { pile, phase })
                }
            },
            GatherPhase::Unloading { depot, ticks_left }
                if ticks_left == spec.unload_ticks && self.dock_taken(id, depot, |c| c.unload_ticks) =>
            {
                (pos, Order::Gather { pile, phase })
            }
            GatherPhase::Unloading { depot, ticks_left } if ticks_left > 1 => {
                (pos, Order::Gather { pile, phase: GatherPhase::Unloading { depot, ticks_left: ticks_left - 1 } })
            }
            GatherPhase::Unloading { depot, .. } => {
                let u = self.entities.get_mut(id).unwrap();
                let cargo = core::mem::take(&mut u.cargo);
                self.players[owner.0 as usize].credits += cargo;
                self.stats[owner.0 as usize].earned += cargo;
                self.events.push(Event::Delivered { player: owner, depot, credits: cargo });
                (pos, Order::Gather { pile, phase: GatherPhase::ToPile })
            }
        }
    }

    /// Pushes overlapping units apart and out of structures. Pairwise in index order.
    ///
    /// Collectors are exempt from unit-unit pushing: they shuttle the same narrow lanes between
    /// a pile and a depot in both directions, and two of them meeting head-on in a gap between
    /// buildings would otherwise block each other for good. Aircraft push only each other and
    /// never against structures: they fly over them.
    fn separate_units(&mut self) {
        let ids = self.entities.ids();
        // Units inside something sit at its centre and take no part.
        let units: Vec<EntityId> = ids
            .iter()
            .copied()
            .filter(|&id| {
                let e = self.entities.get(id).unwrap();
                self.rules.def(e.def).is_unit() && e.inside.is_none() && e.flight.is_none_or(|f| f.aloft())
            })
            .collect();
        let statics: Vec<(Vec2, Fx)> = ids
            .iter()
            .filter_map(|&id| {
                let e = self.entities.get(id).unwrap();
                let d = self.rules.def(e.def);
                (!d.is_unit()).then_some((e.pos, d.radius))
            })
            .collect();
        // Positions and radii copied out so the pair loop touches no entity: pairs still run
        // in index order and each push is seen by the pairs after it.
        let pushed: Vec<usize> = (0..units.len())
            .filter(|&i| self.rules.def(self.entities.get(units[i]).unwrap().def).collector().is_none())
            .collect();
        let mut pos: Vec<Vec2> = pushed.iter().map(|&i| self.entities.get(units[i]).unwrap().pos).collect();
        let rad: Vec<Fx> =
            pushed.iter().map(|&i| self.rules.def(self.entities.get(units[i]).unwrap().def).radius).collect();
        let air: Vec<bool> =
            pushed.iter().map(|&i| self.rules.def(self.entities.get(units[i]).unwrap().def).flies()).collect();
        for i in 0..pos.len() {
            for j in i + 1..pos.len() {
                if air[i] != air[j] {
                    continue;
                }
                let min = rad[i] + rad[j];
                let delta = pos[j] - pos[i];
                // Box test before the sqrt in `length`: nearly every pair is far apart.
                if delta.x.abs() >= min || delta.y.abs() >= min {
                    continue;
                }
                let dist = delta.length();
                if dist >= min {
                    continue;
                }
                let dir = if dist == Fx::ZERO { Vec2::new(Fx::ONE, Fx::ZERO) } else { delta.scale(Fx::ONE / dist) };
                let push = dir.scale((min - dist) / Fx::from_int(2));
                pos[i] = self.map.clamp(pos[i] - push);
                pos[j] = self.map.clamp(pos[j] + push);
            }
        }
        for (k, &i) in pushed.iter().enumerate() {
            self.entities.get_mut(units[i]).unwrap().pos = pos[k];
        }
        for &u in &units {
            let e = self.entities.get(u).unwrap();
            if self.rules.def(e.def).flies() {
                continue;
            }
            let r = self.rules.def(e.def).radius;
            let mut pos = e.pos;
            for &(spos, srad) in &statics {
                let delta = pos - spos;
                let reach = srad + r;
                if delta.x.abs() >= reach || delta.y.abs() >= reach {
                    continue;
                }
                let dist = delta.length();
                if dist < reach {
                    let dir = if dist == Fx::ZERO { Vec2::new(Fx::ONE, Fx::ZERO) } else { delta.scale(Fx::ONE / dist) };
                    pos = spos + dir.scale(srad + r);
                }
            }
            self.entities.get_mut(u).unwrap().pos = self.map.clamp(pos);
        }
    }

    /// Derricks pay credits from their well every second until it runs dry. The 2013 patch
    /// made oil derricks "provide additional funds" instead of a second resource.
    fn update_derricks(&mut self) {
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            if let (Some((credits, every)), Some(owner), true) =
                (self.rules.def(e.def).income, e.owner, e.is_complete() && !e.stunned())
            {
                let e = self.entities.get_mut(id).unwrap();
                e.income_ticks += 1;
                if e.income_ticks >= every {
                    e.income_ticks = 0;
                    self.players[owner.0 as usize].credits += credits;
                    self.stats[owner.0 as usize].earned += credits;
                }
                continue;
            }
            let Some(BuildingRole::OilDerrick { credits_per_second }) = self.rules.def(e.def).role() else { continue };
            let (Some(well), Some(owner), true) = (e.on_well, e.owner, e.is_complete()) else { continue };
            let e = self.entities.get_mut(id).unwrap();
            e.income_ticks += 1;
            if e.income_ticks < TICKS_PER_SECOND {
                continue;
            }
            e.income_ticks = 0;
            let Some(w) = self.entities.get_mut(well) else { continue };
            let amount = credits_per_second.min(w.resource);
            w.resource -= amount;
            self.players[owner.0 as usize].credits += amount;
            self.stats[owner.0 as usize].earned += amount;
        }
    }

    fn cleanup(&mut self) {
        // A unit that turns into something (the Battle Bus) does so when destroyed, its
        // occupants inside the new entity (the alpha's passive `GLA_BattleBusBunker`).
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            if e.hp <= 0
                && e.decoy_until.is_none()
                && (self.rules.def(e.def).becomes.is_some() || self.rules.def(e.def).wreck.is_some())
                && e.owner.is_some_and(|o| !self.players[o.0 as usize].defeated)
            {
                self.transform(id);
            }
        }
        self.wreck_parked();
        // Units inside a destroyed building or vehicle die with it (the alpha's
        // `DieWithGarrison`); in a tunnel network they move to another standing tunnel of it,
        // and die with the last (Zero Hour's `TunnelContain`).
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let Some(c) = e.inside else { continue };
            if self.entities.get(c).is_none_or(|c| c.hp <= 0) {
                let owner = e.owner;
                let other = self
                    .entities
                    .get(c)
                    .filter(|c| self.rules.def(c.def).role() == Some(BuildingRole::Tunnel))
                    .and_then(|_| self.tunnels_with(c).first().copied());
                let e = self.entities.get_mut(id).unwrap();
                match other {
                    Some(t) => e.inside = Some(t),
                    None => {
                        e.hp = 0;
                        if let Some(o) = owner {
                            self.stats[o.0 as usize].units_lost += 1;
                        }
                    }
                }
            }
        }
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let d = self.rules.def(e.def);
            let depleted = matches!(d.class, Class::SupplyPile) && e.resource <= 0;
            let owner_out = e.owner.is_some_and(|o| self.players[o.0 as usize].defeated);
            // A civilian building outlives whoever held it: it is neutral again.
            if owner_out && e.hp > 0 && d.role() == Some(BuildingRole::Civilian) {
                self.entities.get_mut(id).unwrap().owner = None;
                continue;
            }
            // A hologram vanishes as its time runs out, leaving nothing behind.
            let faded = e.decoy_until.is_some_and(|t| t <= self.tick + 1);
            if depleted || e.hp <= 0 || owner_out || faded {
                // A unit with a parting blast sets it off as it dies (not as its player leaves).
                if let (Some(blast), Some(owner), false, None) = (d.blast, e.owner, owner_out, e.decoy_until)
                    && e.hp <= 0
                    && e.is_complete()
                {
                    let (at, source, lands) = (e.pos, ShellSource::Blast { def: e.def }, self.tick + 1);
                    self.blasts.push(PendingBlast {
                        shooter: id,
                        owner,
                        source,
                        at,
                        lands,
                        blast,
                        on: None,
                        launch: None,
                    });
                }
                self.entities.despawn(id);
            }
        }
    }

    fn update_defeat(&mut self) {
        // A mission's sides leave through its result (`update_mission`), not by losing
        // their base: a mission may start a side without one.
        if self.mission.is_some() {
            return;
        }
        for (i, p) in self.players.iter_mut().enumerate() {
            if p.defeated {
                continue;
            }
            let owner = Some(PlayerId(i as u8));
            let onslaught = self.ai[i].as_ref().is_some_and(|a| a.level() == AiLevel::Onslaught);
            // Entities killed this tick (hp ≤ 0) are swept by `cleanup` right after. Only the
            // buildings Zero Hour counts keep a player in (`Def::counts_for_victory`): a
            // constructor or an army left somewhere is swept with the rest, so the match ends
            // with the base instead of after a search for one hidden unit.
            let alive = self
                .entities
                .iter()
                .any(|e| e.owner == owner && e.hp > 0 && self.rules.def(e.def).counts_for_victory());
            // The onslaught has no base to lose: it is beaten once its last wave is out and gone.
            p.defeated = if onslaught {
                crate::onslaught::next_wave(self.tick).is_none()
                    && !self.entities.iter().any(|e| e.owner == owner && e.hp > 0 && self.rules.def(e.def).is_unit())
            } else {
                !alive
            };
            if p.defeated {
                self.stats[i].defeated_at = Some(self.tick);
            }
        }
    }

    /// An `Onslaught` player's wave for this tick, if one is due: units of its faction, cycling
    /// through what its barracks and war factory train, placed on open ground in front of its
    /// start (toward the map centre), or at `onslaught_origin` without one. They arrive idle;
    /// its AI sends them on next think.
    fn spawn_onslaught_waves(&mut self) {
        let Some(k) = crate::onslaught::wave_at(self.tick) else { return };
        for i in 0..self.players.len() {
            let level = self.ai_level(PlayerId(i as u8));
            if level != Some(AiLevel::Onslaught) || self.players[i].defeated {
                continue;
            }
            let owner = PlayerId(i as u8);
            let faction = self.players[i].faction;
            // Ground units only: the waves walk in, so the schedule's tuning holds.
            let roster: Vec<DefId> = self
                .rules
                .defs
                .iter()
                .filter(|d| d.faction == Some(faction) && d.role() == Some(BuildingRole::Factory))
                .flat_map(|d| d.produces.iter().copied())
                .filter(|&u| !self.rules.def(u).flies())
                .collect();
            let front = match self.start(owner) {
                Some(spawn) => spawn + Vec2::new(Fx::ZERO, Fx::from_int(30) * self.toward_centre(spawn)),
                None => self.onslaught_origin(),
            };
            for n in 0..crate::onslaught::wave_size(k) {
                let def = roster[(n as usize + k as usize) % roster.len()];
                let at = if n == 0 { front } else { front + around(n - 1, Fx::from_int(6)) };
                let pos = self.nav.free_point(self.map.clamp(at));
                let unit = self.spawn_owned(def, owner, pos);
                let xp = crate::onslaught::wave_experience(k);
                let e = self.entities.get_mut(unit).unwrap();
                e.experience = xp;
                // Arriving ranked: the rank's extra hit points come with it, full.
                let max = self.max_hp(self.entities.get(unit).unwrap());
                self.entities.get_mut(unit).unwrap().hp = max;
                self.stats[i].units_built += 1;
                self.events.push(Event::Produced { player: owner, def, at: pos });
            }
        }
    }
}

/// The rank `experience` earns under `v`: how many of its three thresholds it has reached.
fn rank_for(v: Option<crate::defs::Veterancy>, experience: u32) -> u8 {
    v.map_or(0, |v| v.experience.iter().filter(|&&need| experience >= need).count() as u8)
}

/// Whether a target whose edge is `gap` away is in weapon `w`'s firing band: of a domain it
/// targets, within its range against that domain, and for a shell not inside its minimum range.
fn in_band(w: crate::defs::Weapon, gap: Fx, flying: bool) -> bool {
    w.range_vs(flying).is_some_and(|r| gap <= r) && gap >= w.near()
}

/// The `k`-th point of a fixed ring pattern around a centre, `r` away along one of eight
/// directions (diagonals at 7/10 of `r` on each axis, near enough to a circle); later laps are
/// farther out. Exact in fixed point, so every machine places the same points.
pub(crate) fn around(k: u32, r: Fx) -> Vec2 {
    const DIRS: [(i64, i64); 8] = [(10, 0), (7, 7), (0, 10), (-7, 7), (-10, 0), (-7, -7), (0, -10), (7, -7)];
    let (x, y) = DIRS[k as usize % 8];
    let lap = Fx::from_int(1 + k as i64 / 8);
    Vec2::new(r * lap * Fx::from_ratio(x, 10), r * lap * Fx::from_ratio(y, 10))
}

/// Where the ray from `from` along unit vector `dir` leaves `map`: `from` moved along `dir`
/// until it first reaches the map edge (at most `far`). Fixed point throughout; the axis it
/// leaves by is set exactly to the edge, so rounding never stops it a hair short.
pub(crate) fn edge_point(map: &crate::map::MapDef, from: Vec2, dir: Vec2, far: Fx) -> Vec2 {
    // Distance to the edge along each axis the ray moves on, and that edge; the nearer one is
    // where it exits.
    let reach = |p: Fx, d: Fx, size: Fx| {
        if d > Fx::ZERO {
            ((size - p) / d, size)
        } else if d < Fx::ZERO {
            (p / -d, Fx::ZERO)
        } else {
            (far, p)
        }
    };
    let ((tx, ex), (ty, ey)) = (reach(from.x, dir.x, map.width), reach(from.y, dir.y, map.height));
    let p = map.clamp(from + dir.scale(tx.min(ty).min(far)));
    if tx.min(ty) > far {
        p
    } else if tx <= ty {
        Vec2::new(ex, p.y)
    } else {
        Vec2::new(p.x, ey)
    }
}

/// Whether units of `d` steer around each other (`World::steer`): ground units other than
/// collectors, which pass through everything.
fn steers(d: &crate::defs::Def) -> bool {
    d.is_unit() && !d.flies() && d.collector().is_none()
}

/// Ticks until a disc moving by `w` per tick, relative to another disc `rel` away, first
/// comes within `reach` of it; `None` if not within `limit` ticks. Two already closer count
/// as touching now while they close in further, and not at all while they part.
fn first_contact(rel: Vec2, w: Vec2, reach: Fx, limit: Fx) -> Option<Fx> {
    let dot = |a: Vec2, b: Vec2| a.x * b.x + a.y * b.y;
    let (a, b, c) = (dot(w, w), dot(rel, w), dot(rel, rel) - reach * reach);
    if b <= Fx::ZERO {
        return None;
    }
    if c < Fx::ZERO {
        return Some(Fx::ZERO);
    }
    let disc = b * b - a * c;
    if a == Fx::ZERO || disc < Fx::ZERO {
        return None;
    }
    let t = (b - disc.sqrt()) / a;
    (t <= limit).then_some(t)
}

/// `v` turned a quarter left and scaled to length `len`; zero for a zero `v`.
pub(crate) fn perpendicular(v: Vec2, len: Fx) -> Vec2 {
    let l = v.length();
    if l == Fx::ZERO {
        return Vec2::ZERO;
    }
    Vec2::new(-v.y, v.x).scale(len / l)
}

/// Whether segments `a`–`b` and `c`–`d` properly cross (touching ends and collinear overlap
/// don't count). Exact: the products are compared by sign in i128.
fn segments_cross(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let side = |p: Vec2, q: Vec2, r: Vec2| {
        let cross =
            (q.x.0 - p.x.0) as i128 * (r.y.0 - p.y.0) as i128 - (q.y.0 - p.y.0) as i128 * (r.x.0 - p.x.0) as i128;
        cross.signum()
    };
    side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0
}

/// Smallest `s >= 1` with `s * s >= n`.
fn ceil_sqrt(n: i64) -> i64 {
    let mut s = 1;
    while s * s < n {
        s += 1;
    }
    s
}

impl Rules {
    fn single(&self, pred: impl Fn(&crate::defs::Def) -> bool, what: &str) -> DefId {
        let mut hits = self.defs.iter().enumerate().filter(|(_, d)| pred(d));
        let (i, _) = hits.next().unwrap_or_else(|| panic!("rules define no {what}"));
        assert!(hits.next().is_none(), "rules define more than one {what}");
        DefId(i as u16)
    }

    pub fn supply_pile(&self) -> DefId {
        self.single(|d| matches!(d.class, Class::SupplyPile), "supply pile")
    }

    pub fn oil_well(&self) -> DefId {
        self.single(|d| matches!(d.class, Class::OilWell), "oil well")
    }

    pub fn command_center(&self, faction: Faction) -> DefId {
        self.single(|d| d.faction == Some(faction) && d.role() == Some(BuildingRole::CommandCenter), "command center")
    }

    /// A faction's supply center (the GLA's supply stash).
    pub fn supply_center(&self, faction: Faction) -> DefId {
        self.single(
            |d| d.faction == Some(faction) && matches!(d.role(), Some(BuildingRole::SupplyCenter { .. })),
            "supply center",
        )
    }

    /// The constructor a faction starts with: the first unit its command center produces.
    pub fn starting_constructor(&self, faction: Faction) -> DefId {
        let cc = self.def(self.command_center(faction));
        *cc.produces.iter().find(|&&u| self.def(u).is_constructor()).expect("command center produces no constructor")
    }

    /// The civilian building def for a map building of footprint `radius`: of those whose
    /// radius is at most `radius` (so it never blocks ground the map left open), the largest;
    /// `None` if every civilian def is larger. Ties go to the earlier def.
    pub fn civilian_for(&self, radius: Fx) -> Option<DefId> {
        self.defs
            .iter()
            .enumerate()
            .filter(|(_, d)| d.role() == Some(BuildingRole::Civilian) && d.radius <= radius)
            .max_by_key(|&(i, d)| (d.radius, std::cmp::Reverse(i)))
            .map(|(i, _)| DefId(i as u16))
    }
}
