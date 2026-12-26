//! Deterministic lockstep for a match of any number of humans over ordered, reliable links from
//! each to each. No IO here: the driver moves `Message` bytes and says who is connected; this
//! module decides when the sim may step, and what to tell whom.
//!
//! Time is cut into turns of `TURN_TICKS` ticks. The orders a player gives during turn `k` run
//! at the start of turn `k + delay`, on every machine. Each player sends one `Turn` per turn,
//! empty or not, so the others know they have everything for that turn, and a machine steps
//! into a turn only once it holds everyone's `Turn` for it: all apply the same commands on the
//! same tick. Every `HASH_INTERVAL` ticks the next `Turn` sent also carries the sender's state
//! hash, and a mismatch is a desync.
//!
//! The delay starts at `DELAY_TURNS`, room for a round trip on a LAN. Over the internet a round
//! trip can take longer than that, and every turn would wait for the others' orders, so the
//! delay follows the links: each machine says in its `Turn`s how many turns it would like
//! (`Lockstep::set_wish`), and one of them, the lowest-numbered player still in (`leader`),
//! announces the change in one of its own `Turn`s, for a turn no machine has reached. All switch
//! at that turn's start. Which turn a machine sends when only decides how early the others get
//! it: the turn number in every `Turn` says when its orders run, so the delay can't desync the
//! sims, only stall them.
//!
//! Commands from a peer are scheduled as that peer's player, so the sim's own ownership checks
//! refuse anything aimed at another player's units. AI players need no peer: the AI runs inside
//! the sim, on every machine alike.
//!
//! Before the match, the lobby: the host offers the match as it stands (`Lobby`), the joiners
//! answer with the seat they picked (`Seat`), and once all are ready the host starts it with
//! `Hello`, which each joiner accepts with `Join`. Throughout, `Ping` and `Pong` measure the
//! round trip and show the link is alive.
//!
//! Links break and come back. The driver says so (`away`, `back`), and from a break on two
//! machines are out of step with each other: neither sends the other its `Turn`s nor counts the
//! other's, until the other's `Resume` has come. It says which turn of every player its sender
//! waits for, and is answered with those it missed. `epoch` numbers the links between two
//! machines, the same on both sides, so words from an earlier one are known.
//!
//! A machine that lost the match (a page reloaded) asks one other for it (`Lost`), gets a
//! `Handover` in `Match`es, plays it through from the first tick and is then like any other
//! that comes back; only it doesn't know what its player had sent. It sends nothing before
//! everyone has told it (`Resume`, `Relay`), as nobody may ever get two versions of one turn.
//!
//! A player who leaves for good (`left`) may have sent their last turns to some and not to
//! others. Everyone tells everyone what they have (`Held`); the leader, once it heard from all,
//! says on which turn the player is out, along with the turns before it (`Drop`). From then on
//! nobody waits for them, and on that turn their side surrenders, on every machine.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::command::{Command, CommandKind};
use crate::defs::{Faction, GeneralId};
use crate::entity::PlayerId;
use crate::map::MatchSetup;
use crate::replay::{DecodeError, HASH_INTERVAL, Reader, Replay, Writer};
use crate::world::World;

/// Bumped on any change to `Message` or to how turns are scheduled.
pub const PROTOCOL: u16 = 12;
/// Bumped on any change to simulation logic that the rules tables don't show (AI, combat,
/// movement): two machines must run the same sim, or they drift apart within a second.
pub const SIM_VERSION: u32 = 45;

/// What both machines must agree on before a match: `SIM_VERSION` and the rules tables
/// (every unit, building, weapon, general, upgrade, support power and science, Easy's teams). Two different
/// releases, or two sets of modded rules, almost always differ here, so they are refused at the
/// handshake instead of failing with "out of sync".
pub fn build_id(rules: &crate::defs::Rules) -> u64 {
    let text = format!(
        "{SIM_VERSION} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
        rules.defs, rules.generals, rules.upgrades, rules.support, rules.sciences, rules.ranks, rules.easy
    );
    // FNV-1a, as `state_hash`.
    text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}
/// Ticks per turn: a tenth of a second.
pub const TURN_TICKS: u32 = 3;
/// The delay a match starts with, and the least it goes down to: 0.2-0.3 s at `TURN_TICKS`,
/// room for one round trip on a LAN before a machine has to wait.
pub const DELAY_TURNS: u32 = 2;
/// The most turns orders wait: a second, enough for a round trip of about 1.8 s. A link slower
/// than that is not one a match can be played over.
pub const MAX_DELAY_TURNS: u32 = 10;

// Hash checks sit on turn boundaries, where all machines are at the same point.
const _: () = assert!(HASH_INTERVAL.is_multiple_of(TURN_TICKS));
/// The longest a peer's hash check may be overdue, by the tick its turn is for: the delay, the
/// turn it goes out with, and a silent boundary after the delay went down.
const CHECK_LATE: u32 = HASH_INTERVAL + (MAX_DELAY_TURNS + 3) * TURN_TICKS;
/// The most players a match has: their numbers are bits of a `u8` (`To`).
pub const MAX_PLAYERS: usize = 8;

/// The players a message is for, a bit each.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct To(pub u8);

impl To {
    pub fn one(p: PlayerId) -> To {
        To(1 << p.0)
    }

    pub fn has(self, p: PlayerId) -> bool {
        self.0 & (1 << p.0) != 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    /// Host to a joiner: the match to play, as a replay with no commands yet, the joiner's player
    /// in it, and the host's `build_id`.
    Hello {
        protocol: u16,
        build: u64,
        setup: Replay,
        you: PlayerId,
    },
    /// Joiner to host: the match was accepted, by a machine with this `build_id`.
    Join {
        protocol: u16,
        build: u64,
    },
    Turn(Turn),
    /// Host to a joiner, in the lobby: the match as it stands.
    Lobby {
        protocol: u16,
        build: u64,
        setup: Replay,
        /// Who sits where, a chair a player of `setup`.
        chairs: Vec<Chair>,
        /// The chair of the joiner this is for.
        you: u8,
        /// Counts the host's changes: a joiner's ready counts only for the revision it saw, so
        /// any change the host makes clears it, as Generals' game options clear every accept.
        revision: u32,
    },
    /// Joiner to host, in the lobby: the seat the joiner picked, and whether they are ready.
    Seat(Seat),
    /// Either way, at any time: answered at once with a `Pong` of the same `stamp` (the asker's
    /// clock, which times the round trip). A link that stays silent for long is a dead one, so
    /// both keep asking even when there is nothing else to say.
    Ping {
        stamp: u64,
    },
    Pong {
        stamp: u64,
    },
    /// After a break: the turn this machine waits for next of every human player, for its own
    /// the one it sends next; and who is out, from which turn on.
    Resume {
        epoch: u32,
        next: Vec<(PlayerId, u32)>,
        out: Vec<(PlayerId, u32)>,
        /// The sender's hash checks before this tick don't count (`Lockstep::doubt`).
        doubt: u32,
    },
    /// After a break: this machine lost the match and asks for all of it.
    Lost {
        protocol: u16,
        build: u64,
        epoch: u32,
    },
    /// The answer to `Lost`: a `Handover`, cut into `parts`, as a long match is more than the
    /// server passes on in one message.
    Match {
        epoch: u32,
        part: u16,
        parts: u16,
        bytes: Vec<u8>,
    },
    /// The other answer to `Lost`: this machine lost it as well.
    Nothing {
        epoch: u32,
    },
    /// Turns of `player` the receiver lacks, passed on by another player.
    Relay {
        player: PlayerId,
        turns: Vec<Turn>,
    },
    /// `player` left: `next` is the first of their turns the sender doesn't have, `turns` the
    /// last ones it does.
    Held {
        player: PlayerId,
        next: u32,
        turns: Vec<Turn>,
    },
    /// `player` is out from turn `from` on, their last `turns` before it.
    Drop {
        player: PlayerId,
        from: u32,
        turns: Vec<Turn>,
    },
}

/// Who a player of the match is, in the lobby.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chair {
    /// Free for someone to join.
    Open,
    Ai,
    Taken {
        name: String,
        ready: bool,
    },
}

/// The joiner's choices in the lobby. The host checks them against the rules before taking
/// them into the match (`Replay::check`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seat {
    /// The joiner's player name, shown in the host's player list.
    pub name: String,
    pub faction: Faction,
    pub general: Option<GeneralId>,
    /// Ready for the host's offer of this `revision`; `None` while not ready.
    pub ready: Option<u32>,
}

/// One player's orders for one turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub turn: u32,
    pub commands: Vec<CommandKind>,
    /// `(tick, state hash before stepping it)` of the sender's latest `HASH_INTERVAL`th tick, on
    /// the first turn it sent from that tick on.
    pub check: Option<(u32, u64)>,
    /// The delay the sender would like, in turns (`Lockstep::set_wish`).
    pub wish: u8,
    /// From the leader only: the delay from the start of turn `turn + 1` on.
    pub delay: Option<u8>,
}

/// Turns kept of every player, for others that missed them. A machine stands at most
/// `MAX_DELAY_TURNS` + 1 turns past the last one it has of any other's, whose own last can be as
/// far past what they have in turn. One that lost the match can fall behind by as much again, and
/// so can the one it gets it from, had that lost it before.
const KEPT_TURNS: usize = 5 * (MAX_DELAY_TURNS as usize + 1);
/// The most of a `Handover` one `Match` carries.
const PART_BYTES: usize = 60_000;
/// More parts than any match has: about 60 MB.
const PARTS_MOST: u16 = 1_000;

/// What a machine knows of one human player's turns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    pub player: PlayerId,
    /// The first turn it doesn't have; for the player's own machine, hasn't sent.
    pub next: u32,
    /// The tick of the next hash check due with one.
    pub check: u32,
    /// The last turns before it.
    pub kept: Vec<Turn>,
    /// Out from this turn on.
    pub out: Option<u32>,
}

/// A whole match for a machine that lost it, from another's side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handover {
    pub protocol: u16,
    pub build: u64,
    /// The match as far as the sender has played it, and every order known for later ticks.
    pub replay: Replay,
    /// Every human player, in order.
    pub players: Vec<Progress>,
    /// `Lockstep::schedule`.
    pub schedule: Vec<(u32, u32)>,
}

impl Handover {
    /// The `Match` messages that carry it.
    pub fn messages(&self, epoch: u32) -> Vec<Message> {
        let mut w = Writer(Vec::new());
        w.u16(self.protocol);
        w.u64(self.build);
        w.bytes(&self.replay.encode());
        w.u8(self.players.len() as u8);
        for p in &self.players {
            w.u8(p.player.0);
            w.u32(p.next);
            w.u32(p.check);
            write_turns(&mut w, &p.kept);
            w.u32(p.out.unwrap_or(u32::MAX));
        }
        w.u32(self.schedule.len() as u32);
        for &(from, delay) in &self.schedule {
            w.u32(from);
            w.u32(delay);
        }
        let parts = w.0.chunks(PART_BYTES);
        let n = parts.len() as u16;
        parts.enumerate().map(|(i, b)| Message::Match { epoch, part: i as u16, parts: n, bytes: b.to_vec() }).collect()
    }

    /// Reads what `messages` cut up, put together again. A sender of another version is told
    /// from a damaged message: the rest of its handover may read differently.
    pub fn decode(bytes: &[u8], protocol: u16, build: u64) -> Result<Handover, NetError> {
        let bad = |e: DecodeError| NetError::Protocol(format!("the match didn't arrive whole: {e:?}"));
        let mut r = Reader { b: bytes, at: 0 };
        let theirs = (r.u16().map_err(bad)?, r.u64().map_err(bad)?);
        if theirs != (protocol, build) {
            return Err(NetError::Version);
        }
        let mut rest = || {
            let replay = Replay::decode(r.bytes()?)?;
            let mut players = Vec::new();
            for _ in 0..r.u8()? {
                let (player, next, check) = (r.player()?, r.u32()?, r.u32()?);
                let kept = read_turns(&mut r)?;
                let out = Some(r.u32()?).filter(|&o| o != u32::MAX);
                players.push(Progress { player, next, check, kept, out });
            }
            let n = r.u32()? as usize;
            if n > bytes.len() {
                return Err(DecodeError::Truncated);
            }
            let schedule = (0..n).map(|_| Ok((r.u32()?, r.u32()?))).collect::<Result<_, _>>()?;
            if r.at != bytes.len() {
                return Err(DecodeError::Truncated);
            }
            Ok(Handover { protocol, build, replay, players, schedule })
        };
        rest().map_err(bad)
    }
}

impl Turn {
    fn write(&self, w: &mut Writer) {
        w.u32(self.turn);
        w.u32(self.commands.len() as u32);
        for c in &self.commands {
            w.command(c);
        }
        match self.check {
            Some((tick, hash)) => {
                w.u8(1);
                w.u32(tick);
                w.u64(hash);
            }
            None => w.u8(0),
        }
        w.u8(self.wish);
        w.u8(self.delay.unwrap_or(0));
    }

    fn read(r: &mut Reader) -> Result<Turn, DecodeError> {
        let turn = r.u32()?;
        let n = r.u32()? as usize;
        // Every command takes at least its tag byte.
        if n > r.b.len() - r.at {
            return Err(DecodeError::Truncated);
        }
        let commands = (0..n).map(|_| r.command()).collect::<Result<_, _>>()?;
        let check = match r.u8()? {
            0 => None,
            1 => Some((r.u32()?, r.u64()?)),
            t => return Err(DecodeError::BadTag(t)),
        };
        let wish = r.u8()?;
        let delay = Some(r.u8()?).filter(|&d| d != 0);
        Ok(Turn { turn, commands, check, wish, delay })
    }
}

/// Turns, players with a turn each, as `Resume`, `Relay`, `Held` and `Drop` carry them.
fn write_turns(w: &mut Writer, turns: &[Turn]) {
    w.u8(turns.len() as u8);
    turns.iter().for_each(|t| t.write(w));
}

fn read_turns(r: &mut Reader) -> Result<Vec<Turn>, DecodeError> {
    (0..r.u8()?).map(|_| Turn::read(r)).collect()
}

fn write_marks(w: &mut Writer, marks: &[(PlayerId, u32)]) {
    w.u8(marks.len() as u8);
    for &(p, turn) in marks {
        w.u8(p.0);
        w.u32(turn);
    }
}

fn read_marks(r: &mut Reader) -> Result<Vec<(PlayerId, u32)>, DecodeError> {
    (0..r.u8()?).map(|_| Ok((r.player()?, r.u32()?))).collect()
}

impl Reader<'_> {
    fn player(&mut self) -> Result<PlayerId, DecodeError> {
        match self.u8()? {
            p if (p as usize) < MAX_PLAYERS => Ok(PlayerId(p)),
            p => Err(DecodeError::BadTag(p)),
        }
    }
}

impl Message {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer(Vec::new());
        match self {
            Message::Hello { protocol, build, setup, you } => {
                w.u8(0);
                w.u16(*protocol);
                w.u64(*build);
                w.bytes(&setup.encode());
                w.u8(you.0);
            }
            Message::Join { protocol, build } => {
                w.u8(1);
                w.u16(*protocol);
                w.u64(*build);
            }
            Message::Turn(t) => {
                w.u8(2);
                t.write(&mut w);
            }
            Message::Lobby { protocol, build, setup, chairs, you, revision } => {
                w.u8(3);
                w.u16(*protocol);
                w.u64(*build);
                w.bytes(&setup.encode());
                w.u8(chairs.len() as u8);
                for c in chairs {
                    match c {
                        Chair::Open => w.u8(0),
                        Chair::Ai => w.u8(1),
                        Chair::Taken { name, ready } => {
                            w.u8(2 + *ready as u8);
                            w.bytes(name.as_bytes());
                        }
                    }
                }
                w.u8(*you);
                w.u32(*revision);
            }
            Message::Seat(s) => {
                w.u8(4);
                w.bytes(s.name.as_bytes());
                w.u8(s.faction as u8);
                w.u16(s.general.map_or(u16::MAX, |g| g.0));
                match s.ready {
                    Some(rev) => {
                        w.u8(1);
                        w.u32(rev);
                    }
                    None => w.u8(0),
                }
            }
            Message::Ping { stamp } => {
                w.u8(5);
                w.u64(*stamp);
            }
            Message::Pong { stamp } => {
                w.u8(6);
                w.u64(*stamp);
            }
            Message::Resume { epoch, next, out, doubt } => {
                w.u8(7);
                w.u32(*epoch);
                write_marks(&mut w, next);
                write_marks(&mut w, out);
                w.u32(*doubt);
            }
            Message::Lost { protocol, build, epoch } => {
                w.u8(8);
                w.u16(*protocol);
                w.u64(*build);
                w.u32(*epoch);
            }
            Message::Match { epoch, part, parts, bytes } => {
                w.u8(9);
                w.u32(*epoch);
                w.u16(*part);
                w.u16(*parts);
                w.bytes(bytes);
            }
            Message::Nothing { epoch } => {
                w.u8(10);
                w.u32(*epoch);
            }
            Message::Relay { player, turns } => {
                w.u8(11);
                w.u8(player.0);
                write_turns(&mut w, turns);
            }
            Message::Held { player, next, turns } => {
                w.u8(12);
                w.u8(player.0);
                w.u32(*next);
                write_turns(&mut w, turns);
            }
            Message::Drop { player, from, turns } => {
                w.u8(13);
                w.u8(player.0);
                w.u32(*from);
                write_turns(&mut w, turns);
            }
        }
        w.0
    }

    pub fn decode(bytes: &[u8]) -> Result<Message, DecodeError> {
        let mut r = Reader { b: bytes, at: 0 };
        let m = match r.u8()? {
            // The protocol comes first, so any version of this decoder can report a mismatch.
            0 => Message::Hello {
                protocol: r.u16()?,
                build: r.u64()?,
                setup: Replay::decode(r.bytes()?)?,
                you: r.player()?,
            },
            1 => Message::Join { protocol: r.u16()?, build: r.u64()? },
            2 => Message::Turn(Turn::read(&mut r)?),
            3 => {
                let (protocol, build) = (r.u16()?, r.u64()?);
                let setup = Replay::decode(r.bytes()?)?;
                let chairs = (0..r.u8()?)
                    .map(|_| match r.u8()? {
                        0 => Ok(Chair::Open),
                        1 => Ok(Chair::Ai),
                        t @ 2..=3 => Ok(Chair::Taken { name: r.text()?, ready: t == 3 }),
                        t => Err(DecodeError::BadTag(t)),
                    })
                    .collect::<Result<_, _>>()?;
                Message::Lobby { protocol, build, setup, chairs, you: r.u8()?, revision: r.u32()? }
            }
            4 => {
                let name = r.text()?;
                let faction = r.faction()?;
                let general = Some(r.u16()?).filter(|&g| g != u16::MAX).map(GeneralId);
                let ready = match r.u8()? {
                    0 => None,
                    1 => Some(r.u32()?),
                    t => return Err(DecodeError::BadTag(t)),
                };
                Message::Seat(Seat { name, faction, general, ready })
            }
            5 => Message::Ping { stamp: r.u64()? },
            6 => Message::Pong { stamp: r.u64()? },
            7 => Message::Resume {
                epoch: r.u32()?,
                next: read_marks(&mut r)?,
                out: read_marks(&mut r)?,
                doubt: r.u32()?,
            },
            8 => Message::Lost { protocol: r.u16()?, build: r.u64()?, epoch: r.u32()? },
            9 => Message::Match { epoch: r.u32()?, part: r.u16()?, parts: r.u16()?, bytes: r.bytes()?.to_vec() },
            10 => Message::Nothing { epoch: r.u32()? },
            11 => Message::Relay { player: r.player()?, turns: read_turns(&mut r)? },
            12 => Message::Held { player: r.player()?, next: r.u32()?, turns: read_turns(&mut r)? },
            13 => Message::Drop { player: r.player()?, from: r.u32()?, turns: read_turns(&mut r)? },
            t => return Err(DecodeError::BadTag(t)),
        };
        if r.at != bytes.len() {
            return Err(DecodeError::Truncated);
        }
        Ok(m)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetError {
    /// This machine's state and `player`'s differ at `tick`.
    Desync { player: PlayerId, tick: u32, mine: u64, theirs: u64 },
    /// The peer broke the protocol.
    Protocol(String),
    /// The peer runs another version of the game.
    Version,
    /// Every player's game lost the match.
    Nobody,
}

/// Another human player, as this machine knows them.
#[derive(Clone, Debug)]
struct Peer {
    /// The next turn expected from them; every earlier one has arrived.
    next: u32,
    /// The tick of the hash check their next one must have, and those that wait for ours.
    check: u32,
    theirs: BTreeMap<u32, u64>,
    /// Their checks before this tick don't count.
    doubt: u32,
    /// The delay they would like.
    wish: u32,
    /// Their last turns, oldest first.
    kept: VecDeque<Turn>,
    /// `Turn`s pass between them and us; `epoch` numbers the link they come over.
    synced: bool,
    epoch: u32,
    /// The first of our turns they lack, told while we don't know ourselves what we sent.
    wants: Option<u32>,
    /// They left, and it is still to be settled on which turn they are out.
    left: bool,
    /// Whose `Held` about them has come.
    held: BTreeSet<PlayerId>,
    /// The turn from which on they are out.
    out: Option<u32>,
}

impl Peer {
    fn new() -> Peer {
        Peer {
            next: DELAY_TURNS,
            check: 0,
            theirs: BTreeMap::new(),
            doubt: 0,
            wish: DELAY_TURNS,
            kept: VecDeque::new(),
            synced: true,
            epoch: 0,
            wants: None,
            left: false,
            held: BTreeSet::new(),
            out: None,
        }
    }

    /// Still in the match, as far as is known.
    fn stays(&self) -> bool {
        !self.left && self.out.is_none()
    }
}

/// One machine's side of a lockstep match.
#[derive(Clone, Debug)]
pub struct Lockstep {
    me: PlayerId,
    peers: BTreeMap<PlayerId, Peer>,
    /// The local player's orders since the last `Turn` was sent.
    queued: Vec<CommandKind>,
    /// The turn the next `Turn` sent carries orders for.
    next_send: u32,
    /// The next turn boundary `before_step` has to deal with; it is called again and again on
    /// one tick while someone's orders are missing.
    next_boundary: u32,
    /// The tick of the next hash check to send.
    next_check: u32,
    /// Hash checks taken here, by tick, until everyone's are in and ours is sent.
    mine: BTreeMap<u32, u64>,
    /// The delay in turns from each turn boundary on, the first at turn 0, as all machines agreed.
    schedule: Vec<(u32, u32)>,
    /// The delay this machine would like.
    wish: u32,
    /// The last turns sent, oldest first, for a peer that missed some.
    sent: VecDeque<Turn>,
    /// After losing the match: whoever hasn't yet said how many of our turns they have
    /// (`Peer::wants`). Nothing is sent until all have, and we have those turns back.
    unsure: Option<BTreeSet<PlayerId>>,
    /// Our own hash checks before this tick don't count, once the match was lost here. We had
    /// played some turn that nobody has any more, as its player lost the match too or left,
    /// and that player's turn of that number is another now.
    doubt: u32,
    out: Vec<(To, Message)>,
}

impl Lockstep {
    /// `me` and the other human players.
    pub fn new(me: PlayerId, peers: impl IntoIterator<Item = PlayerId>) -> Lockstep {
        Lockstep {
            me,
            peers: peers.into_iter().map(|p| (p, Peer::new())).collect(),
            queued: Vec::new(),
            next_send: DELAY_TURNS,
            next_boundary: 0,
            next_check: 0,
            mine: BTreeMap::new(),
            schedule: vec![(0, DELAY_TURNS)],
            wish: DELAY_TURNS,
            sent: VecDeque::new(),
            unsure: None,
            doubt: 0,
            out: Vec::new(),
        }
    }

    /// The side of `me`, who lost the match, from another's `Handover`. Play its replay from the
    /// first tick as any match, with `before_step`; then `back` for everyone who is connected.
    pub fn restore(me: PlayerId, h: &Handover) -> Result<Lockstep, NetError> {
        let bad = || NetError::Protocol("the match handed over makes no sense".into());
        let ordered = h.schedule.first() == Some(&(0, DELAY_TURNS))
            && h.schedule.windows(2).all(|w| w[0].0 < w[1].0)
            && h.schedule.iter().all(|s| (DELAY_TURNS..=MAX_DELAY_TURNS).contains(&s.1))
            && h.players.windows(2).all(|w| w[0].player < w[1].player)
            && h.players.iter().all(|p| {
                let human = h.replay.players.get(p.player.0 as usize).is_some_and(|s| s.ai.is_none());
                human && p.next >= DELAY_TURNS + p.kept.len() as u32 && p.check.is_multiple_of(HASH_INTERVAL)
            });
        let own = h.players.iter().find(|p| p.player == me && p.out.is_none()).ok_or_else(bad)?;
        if !ordered {
            return Err(bad());
        }
        let mut l = Lockstep::new(me, []);
        l.schedule = h.schedule.clone();
        (l.next_send, l.next_check, l.sent) = (own.next, own.check, own.kept.clone().into());
        for p in h.players.iter().filter(|p| p.player != me) {
            let peer = Peer {
                next: p.next,
                check: p.check,
                kept: p.kept.clone().into(),
                out: p.out,
                synced: false,
                ..Peer::new()
            };
            l.peers.insert(p.player, peer);
        }
        l.unsure = Some(l.others().collect());
        // No turn of ours that anyone has is later than this.
        l.doubt = (own.next + KEPT_TURNS as u32) * TURN_TICKS;
        Ok(l)
    }

    /// The match as it stands here, for a peer that lost it.
    fn handover(&self, world: &World, setup: &MatchSetup) -> Handover {
        let mut replay = world.replay(setup);
        replay.commands.extend(world.orders_ahead().cloned());
        let kept = |k: &VecDeque<Turn>| k.iter().cloned().collect();
        let own = Progress {
            player: self.me,
            next: self.next_send,
            check: self.next_check,
            kept: kept(&self.sent),
            out: None,
        };
        let mut players: Vec<Progress> = self
            .peers
            .iter()
            .map(|(&player, p)| Progress { player, next: p.next, check: p.check, kept: kept(&p.kept), out: p.out })
            .chain([own])
            .collect();
        players.sort_by_key(|p| p.player);
        let build = build_id(world.rules);
        Handover { protocol: PROTOCOL, build, replay, players, schedule: self.schedule.clone() }
    }

    pub fn me(&self) -> PlayerId {
        self.me
    }

    /// The other players still in the match, as far as is known.
    pub fn others(&self) -> impl Iterator<Item = PlayerId> + '_ {
        self.peers.iter().filter(|(_, p)| p.stays()).map(|(&p, _)| p)
    }

    /// The players whose orders `world` waits for.
    pub fn waits_for(&self, world: &World) -> Vec<PlayerId> {
        let turn = world.tick() / TURN_TICKS;
        self.peers.iter().filter(|(_, p)| !has(p, turn)).map(|(&p, _)| p).collect()
    }

    /// What is to be sent, in order, and to whom.
    pub fn take_out(&mut self) -> Vec<(To, Message)> {
        std::mem::take(&mut self.out)
    }

    fn tell(&mut self, to: PlayerId, m: Message) {
        self.out.push((To::one(to), m));
    }

    /// Everyone `Turn`s pass to.
    fn synced(&self) -> To {
        To(self.peers.iter().filter(|(_, p)| p.synced && p.stays()).fold(0, |to, (p, _)| to | 1 << p.0))
    }

    /// Queues an order of the local player; it goes out with the next `Turn`.
    pub fn order(&mut self, kind: CommandKind) {
        self.queued.push(kind);
    }

    /// The delay this machine would like, from what it measures of its links; kept within
    /// `DELAY_TURNS..=MAX_DELAY_TURNS`. It goes out with every `Turn`, and the leader takes the
    /// largest of all wishes: up at once, down a turn at a time.
    pub fn set_wish(&mut self, turns: u32) {
        self.wish = turns.clamp(DELAY_TURNS, MAX_DELAY_TURNS);
    }

    /// The delay in force on `turn`'s boundary, as far as it is agreed yet.
    pub fn delay_at(&self, turn: u32) -> u32 {
        self.schedule.iter().rev().find(|&&(from, _)| from <= turn).map_or(DELAY_TURNS, |&(_, d)| d)
    }

    /// Every agreed delay with the turn it starts on, the first `(0, DELAY_TURNS)`. All machines
    /// hold the same list, up to the changes one of them hasn't heard of yet.
    pub fn schedule(&self) -> &[(u32, u32)] {
        &self.schedule
    }

    /// The player whose `Turn` for `turn` may change the delay: the lowest-numbered not out by
    /// then. Everyone knows of the outs a new leader acts on: it tells them before its next turn.
    fn leader(&self, turn: u32) -> PlayerId {
        let in_by_then = |p: &Peer| p.out.is_none_or(|from| from > turn);
        self.peers.iter().filter(|(_, p)| in_by_then(p)).map(|(&p, _)| p).chain([self.me]).min().expect("me")
    }

    /// Call before every `world.step()`. On a turn boundary this takes the hash check and sends
    /// the local orders for the turn the delay reaches, scheduling them in `world` as well: none
    /// after the delay went down, several after it went up. Returns whether `world` may step
    /// now: not while someone's orders for the current turn are missing.
    pub fn before_step(&mut self, world: &mut World) -> Result<bool, NetError> {
        let tick = world.tick();
        let turn = tick / TURN_TICKS;
        if tick.is_multiple_of(TURN_TICKS) && self.next_boundary == turn {
            if tick.is_multiple_of(HASH_INTERVAL) && self.wanted(tick) {
                self.mine.insert(tick, world.state_hash());
            }
            self.next_boundary += 1;
            self.compare()?;
        }
        if self.next_boundary == turn + 1 && self.unsure.is_none() {
            self.send_turns(world, turn);
        }
        // Our own turns are sent well ahead, but for those the match was lost with.
        Ok(turn < self.next_send && self.peers.values().all(|p| has(p, turn)))
    }

    /// Whether the hash of `tick` is still of use to anyone.
    fn wanted(&self, tick: u32) -> bool {
        tick >= self.next_check
            || self.peers.values().any(|p| p.out.is_none() && tick >= p.check || p.theirs.contains_key(&tick))
    }

    fn send_turns(&mut self, world: &mut World, turn: u32) {
        let reach = turn + self.delay_at(turn);
        let mut first = true;
        while self.next_send <= reach {
            let n = self.next_send;
            let (mut commands, mut check, mut delay) = (Vec::new(), None, None);
            if std::mem::take(&mut first) {
                commands = std::mem::take(&mut self.queued);
                delay = self.announce(turn, n);
                check = self.mine.get(&self.next_check).map(|&h| (self.next_check, h));
                if check.is_some() {
                    self.next_check += HASH_INTERVAL;
                }
            }
            for kind in &commands {
                world.schedule(Command { tick: n * TURN_TICKS, player: self.me, kind: kind.clone() });
            }
            let t = Turn { turn: n, commands, check, wish: self.wish as u8, delay: delay.map(|d| d as u8) };
            keep(&mut self.sent, t.clone());
            // Turns for someone out of touch are kept for when they ask.
            let to = self.synced();
            if to != To(0) {
                self.out.push((to, Message::Turn(t)));
            }
            self.next_send += 1;
        }
        self.tidy();
    }

    /// The leader's change of delay to go out with turn `n`, sent on boundary `now`, if the
    /// wishes call for one and the last change is in force already. It starts on turn `n + 1`,
    /// a boundary no machine has reached: none can step into turn `n` without it.
    fn announce(&mut self, now: u32, n: u32) -> Option<u32> {
        if self.leader(n) != self.me || self.schedule.last().is_some_and(|&(from, _)| from > now) {
            return None;
        }
        let wishes = self.peers.values().filter(|p| p.stays()).map(|p| p.wish);
        let (current, target) = (self.delay_at(now), wishes.max().unwrap_or(DELAY_TURNS).max(self.wish));
        let next = match target.cmp(&current) {
            std::cmp::Ordering::Greater => target,
            std::cmp::Ordering::Less => current - 1,
            std::cmp::Ordering::Equal => return None,
        };
        self.schedule.push((n + 1, next));
        Some(next)
    }

    // ---- links ---------------------------------------------------------------------------

    /// The link to `peer` broke.
    fn away(&mut self, peer: PlayerId) {
        if let Some(p) = self.peers.get_mut(&peer) {
            p.synced = false;
        }
    }

    /// This machine's own connection broke, and with it every link.
    pub fn cut_off(&mut self) {
        self.peers.values_mut().for_each(|p| p.synced = false);
    }

    /// `peer` can be reached again, over a link both know as `epoch`.
    fn back(&mut self, peer: PlayerId, epoch: u32) {
        let Some(p) = self.peers.get_mut(&peer) else { return };
        (p.synced, p.epoch) = (false, epoch);
        let next = self.peers.iter().map(|(&p, q)| (p, q.next)).chain([(self.me, self.next_send)]).collect();
        let out = self.peers.iter().filter_map(|(&p, q)| Some((p, q.out?))).collect();
        self.tell(peer, Message::Resume { epoch, next, out, doubt: self.doubt });
    }

    /// Whether `Turn`s pass between this machine and `peer`.
    pub fn in_touch(&self, peer: PlayerId) -> bool {
        self.peers.get(&peer).is_some_and(|p| p.synced)
    }

    /// `peer` left for good: the others settle on which turn.
    fn left(&mut self, world: &mut World, peer: PlayerId) -> Result<(), NetError> {
        let Some(p) = self.peers.get_mut(&peer).filter(|p| p.stays()) else { return Ok(()) };
        p.left = true;
        if let Some(others) = &mut self.unsure {
            others.remove(&peer);
        }
        for to in self.peers.keys().copied().filter(|&q| self.synced().has(q)).collect::<Vec<_>>() {
            self.tell_held(to, peer);
        }
        // One less to wait for, also about someone who left before.
        self.sure(world)?;
        self.settle(world)
    }

    fn tell_held(&mut self, to: PlayerId, player: PlayerId) {
        let p = &self.peers[&player];
        let m = Message::Held { player, next: p.next, turns: p.kept.iter().cloned().collect() };
        self.tell(to, m);
    }

    /// As the leader of those who stay: has everyone who left dropped once all have said what
    /// they have of them.
    fn settle(&mut self, world: &mut World) -> Result<(), NetError> {
        let stay: BTreeSet<PlayerId> = self.others().collect();
        // One that lost the match may be behind what it once had.
        if stay.first().is_some_and(|&p| p < self.me) || self.unsure.is_some() {
            return Ok(());
        }
        let settled = |p: &Peer| p.left && p.out.is_none() && stay.is_subset(&p.held);
        let done: Vec<PlayerId> = self.peers.iter().filter(|(_, p)| settled(p)).map(|(&p, _)| p).collect();
        for player in done {
            let p = &self.peers[&player];
            let (from, turns) = (p.next, p.kept.iter().cloned().collect());
            let to = self.synced();
            if to != To(0) {
                self.out.push((to, Message::Drop { player, from, turns }));
            }
            self.drop_out(world, player, from)?;
        }
        Ok(())
    }

    /// `player` is out from turn `from` on: their side surrenders there.
    fn drop_out(&mut self, world: &mut World, player: PlayerId, from: u32) -> Result<(), NetError> {
        let Some(p) = self.peers.get_mut(&player) else { return Ok(()) };
        match p.out {
            Some(known) if known == from => return Ok(()),
            None if from >= p.next => {}
            _ => return Err(NetError::Protocol(format!("player {} is out from turn {from}", player.0))),
        }
        p.out = Some(from);
        if let Some(others) = &mut self.unsure {
            others.remove(&player);
        }
        world.schedule(Command { tick: from * TURN_TICKS, player, kind: CommandKind::Surrender });
        Ok(())
    }

    /// Takes in what a link brings. `setup`: the match's, for a peer that lost it.
    pub fn hear(&mut self, world: &mut World, setup: &MatchSetup, word: Word) -> Result<(), NetError> {
        let (from, m) = match word {
            Word::Away(p) => {
                self.away(p);
                return Ok(());
            }
            Word::Back(p, epoch) => {
                self.back(p, epoch);
                return Ok(());
            }
            Word::Left(p) => return self.left(world, p),
            Word::Message(p, m) => (p, m),
        };
        let Some(p) = self.peers.get(&from) else {
            return Err(NetError::Protocol(format!("a message from player {}, who isn't in the match", from.0)));
        };
        let (synced, current) = (p.synced, p.epoch);
        match m {
            Message::Turn(t) if synced => self.take_turn(world, from, t),
            Message::Relay { player, turns } if synced => self.take_known(world, player, turns),
            Message::Held { player, next, turns } if synced => {
                self.take_known(world, player, turns)?;
                let Some(p) = self.peers.get_mut(&player) else { return Ok(()) };
                // Someone else can have more of them than we, but then their turns came along.
                if p.next < next {
                    return Err(NetError::Protocol(format!("turns of player {} are missing", player.0)));
                }
                p.held.insert(from);
                self.settle(world)
            }
            Message::Drop { player, from, turns } if synced => {
                self.take_known(world, player, turns)?;
                self.drop_out(world, player, from)?;
                self.sure(world)
            }
            Message::Resume { epoch, next, out, doubt } if !synced && epoch == current => {
                self.peers.get_mut(&from).expect("known").doubt = doubt;
                self.resume(world, from, &next, &out)
            }
            // Another version is told so by the handover it can't read, and leaves.
            Message::Lost { epoch, .. } if !synced && epoch == current => {
                for m in self.handover(world, setup).messages(epoch) {
                    self.tell(from, m);
                }
                Ok(())
            }
            // From before a break, or for a link that is gone by now.
            _ => Ok(()),
        }
    }

    /// `from` said what it has: from here on we are in step with it again.
    fn resume(
        &mut self,
        world: &mut World,
        from: PlayerId,
        next: &[(PlayerId, u32)],
        out: &[(PlayerId, u32)],
    ) -> Result<(), NetError> {
        let theirs = |p: PlayerId| next.iter().find(|n| n.0 == p).map(|n| n.1);
        let missing = |p: PlayerId| NetError::Protocol(format!("nothing said about the turns of player {}", p.0));
        let has_mine = theirs(self.me).ok_or_else(|| missing(self.me))?;
        self.peers.get_mut(&from).expect("known").synced = true;
        // Who is out comes first: it says who may change the delay in what follows.
        for (player, turn) in self.peers.iter().filter_map(|(&p, q)| Some((p, q.out?))).collect::<Vec<_>>() {
            if !out.iter().any(|o| o.0 == player) {
                let turns = self.peers[&player].kept.iter().cloned().collect();
                self.tell(from, Message::Drop { player, from: turn, turns });
            }
        }
        for &(player, turn) in out {
            self.drop_out(world, player, turn)?;
        }
        if let Some(others) = &mut self.unsure {
            others.remove(&from);
            self.peers.get_mut(&from).expect("known").wants = Some(has_mine);
        } else {
            for t in since(&self.sent, self.next_send, has_mine)? {
                self.tell(from, Message::Turn(t));
            }
        }
        // What they lack of their own turns, having lost the match, and of anyone who is no more.
        for player in self.peers.keys().copied().collect::<Vec<_>>() {
            let (p, theirs) = (&self.peers[&player], theirs(player).ok_or_else(|| missing(player))?);
            if theirs < p.next && (player == from || !p.stays()) {
                let turns = since(&p.kept, p.next, theirs)?;
                self.tell(from, Message::Relay { player, turns });
            }
            if self.peers[&player].left && self.peers[&player].out.is_none() {
                self.tell_held(from, player);
            }
        }
        self.sure(world)
    }

    /// Having lost the match: goes on sending once it is known what was sent, and got back.
    fn sure(&mut self, world: &mut World) -> Result<(), NetError> {
        let Some(others) = &self.unsure else { return Ok(()) };
        // What only one who left had of our turns is gone, and nobody will miss it.
        let most = self.peers.values().filter(|p| p.stays()).filter_map(|p| p.wants).max();
        if !others.is_empty() || most.is_some_and(|m| self.next_send < m) {
            return Ok(());
        }
        self.unsure = None;
        for to in self.peers.keys().copied().collect::<Vec<_>>() {
            let p = self.peers.get_mut(&to).expect("known");
            if let Some(wants) = p.wants.take().filter(|_| p.synced && !p.left) {
                for t in since(&self.sent, self.next_send, wants)? {
                    self.tell(to, Message::Turn(t));
                }
            }
        }
        self.settle(world)
    }

    /// Turns of `player` someone else passed on; those already here are left out.
    fn take_known(&mut self, world: &mut World, player: PlayerId, turns: Vec<Turn>) -> Result<(), NetError> {
        for t in turns {
            if player != self.me {
                if self.peers.get(&player).is_some_and(|p| p.next == t.turn) {
                    self.take_turn(world, player, t)?;
                }
            } else if self.unsure.is_some() && t.turn == self.next_send {
                // Sent before the match was lost here.
                self.schedule_turn(world, player, &t)?;
                if let Some((tick, _)) = t.check {
                    self.next_check = tick + HASH_INTERVAL;
                }
                self.next_send += 1;
                keep(&mut self.sent, t);
            }
        }
        self.sure(world)
    }

    /// Takes in a `Turn` of `player`: its orders are scheduled for that turn's first tick, which
    /// this machine has not stepped yet (it can't have, without them).
    fn take_turn(&mut self, world: &mut World, player: PlayerId, t: Turn) -> Result<(), NetError> {
        let p = &self.peers[&player];
        if t.turn != p.next || p.out.is_some_and(|from| t.turn >= from) {
            return Err(NetError::Protocol(format!("turn {} arrived, expected {}", t.turn, p.next)));
        }
        // The checks come one after the other, none left out and none long overdue: one that
        // never pairs up would silently end the comparing.
        if t.check.map_or(t.turn * TURN_TICKS > p.check + CHECK_LATE, |c| c.0 != p.check) {
            return Err(NetError::Protocol(format!("turn {} carries check {:?}, not {}", t.turn, t.check, p.check)));
        }
        self.schedule_turn(world, player, &t)?;
        let p = self.peers.get_mut(&player).expect("known");
        p.wish = u32::from(t.wish).clamp(DELAY_TURNS, MAX_DELAY_TURNS);
        if let Some((tick, hash)) = t.check {
            p.theirs.insert(tick, hash);
            p.check = tick + HASH_INTERVAL;
        }
        p.next += 1;
        keep(&mut p.kept, t);
        self.compare()
    }

    fn schedule_turn(&mut self, world: &mut World, player: PlayerId, t: &Turn) -> Result<(), NetError> {
        if let Some(d) = t.delay.map(u32::from) {
            let in_order = self.schedule.last().is_some_and(|&(from, _)| from <= t.turn);
            if self.leader(t.turn) != player || !in_order || !(DELAY_TURNS..=MAX_DELAY_TURNS).contains(&d) {
                return Err(NetError::Protocol(format!("turn {} sets a delay of {d}", t.turn)));
            }
            self.schedule.push((t.turn + 1, d));
        }
        for kind in &t.commands {
            world.schedule(Command { tick: t.turn * TURN_TICKS, player, kind: kind.clone() });
        }
        Ok(())
    }

    /// Whether everyone is more than a turn ahead of `world`: the driver may step twice in one
    /// frame to catch up, so a machine that once stalled doesn't keep the others waiting.
    pub fn behind(&self, world: &World) -> bool {
        let turn = world.tick() / TURN_TICKS;
        let ahead = turn + self.delay_at(turn) + 1;
        let mut others = self.peers.values().filter(|p| p.out.is_none_or(|from| from > ahead)).peekable();
        others.peek().is_some() && others.all(|p| p.next > ahead)
    }

    /// Compares what checks are here from both sides. Those of players who left don't count: they
    /// too may have played a turn nobody has any more (`doubt`).
    fn compare(&mut self) -> Result<(), NetError> {
        for (&player, p) in &mut self.peers {
            let stays = p.stays();
            p.theirs.retain(|&tick, _| stays && tick >= p.doubt);
            while let Some((&tick, &theirs)) = p.theirs.first_key_value() {
                let Some(&mine) = self.mine.get(&tick) else { break };
                if mine != theirs {
                    return Err(NetError::Desync { player, tick, mine, theirs });
                }
                p.theirs.remove(&tick);
            }
        }
        self.tidy();
        Ok(())
    }

    /// Forgets our hashes nobody will ask for again.
    fn tidy(&mut self) {
        let mut mine = std::mem::take(&mut self.mine);
        mine.retain(|&tick, _| self.wanted(tick));
        self.mine = mine;
    }
}

/// What the links bring to a machine in a match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Word {
    /// The link to a player broke.
    Away(PlayerId),
    /// A player can be reached again, over a link both know by this number.
    Back(PlayerId, u32),
    /// A player left for good.
    Left(PlayerId),
    Message(PlayerId, Message),
}

/// A machine that lost the match, asking the others for it one by one, until one hands it over.
#[derive(Default)]
pub struct Regain {
    build: u64,
    /// Who can be reached, and the number of the link.
    here: BTreeMap<PlayerId, u32>,
    away: BTreeSet<PlayerId>,
    /// Who lost it too.
    without: BTreeSet<PlayerId>,
    asked: Option<PlayerId>,
    got: Vec<u8>,
    part: u16,
    /// What came meanwhile, for `Lockstep::hear` once the match is back.
    heard: Vec<Word>,
}

impl Regain {
    pub fn new(build: u64) -> Regain {
        Regain { build, ..Regain::default() }
    }

    /// Whether anyone can be asked right now.
    pub fn alone(&self) -> bool {
        self.here.is_empty()
    }

    /// The connection broke: it all starts over.
    pub fn cut_off(&mut self) {
        *self = Regain::new(self.build);
    }

    /// Takes in what a link brings; puts what is to be sent into `out`. Returns the match once it
    /// is whole, and everything heard meanwhile, for the restored `Lockstep` to hear. Of a new
    /// connection, the words on who left must come last: then it is known who else there is.
    pub fn hear(
        &mut self,
        word: Word,
        out: &mut Vec<(To, Message)>,
    ) -> Result<Option<(Handover, Vec<Word>)>, NetError> {
        let left = matches!(word, Word::Left(_));
        match &word {
            Word::Away(p) | Word::Left(p) => {
                self.here.remove(p);
                if matches!(word, Word::Away(_)) {
                    self.away.insert(*p)
                } else {
                    self.away.remove(p)
                };
                if self.asked == Some(*p) {
                    self.asked = None;
                }
                self.heard.push(word);
            }
            Word::Back(p, epoch) => {
                self.here.insert(*p, *epoch);
                self.away.remove(p);
                self.without.remove(p);
                if self.asked == Some(*p) {
                    self.asked = None;
                }
                self.heard.push(word);
            }
            Word::Message(from, m) => {
                let link = self.here.get(from);
                match m {
                    Message::Lost { epoch, .. } if link == Some(epoch) => {
                        out.push((To::one(*from), Message::Nothing { epoch: *epoch }));
                    }
                    Message::Nothing { epoch } if link == Some(epoch) => {
                        self.without.insert(*from);
                        self.asked = None;
                    }
                    Message::Match { epoch, part, parts, bytes } => {
                        if self.asked == Some(*from) && link == Some(epoch) {
                            if *part != self.part || *parts > PARTS_MOST {
                                return Err(NetError::Protocol("the match didn't arrive whole".into()));
                            }
                            self.part += 1;
                            self.got.extend(bytes);
                            if self.part == *parts {
                                let h = Handover::decode(&self.got, PROTOCOL, self.build)?;
                                return Ok(Some((h, std::mem::take(&mut self.heard))));
                            }
                        }
                    }
                    Message::Lost { .. } | Message::Nothing { .. } => {}
                    _ => self.heard.push(word),
                }
            }
        }
        if self.asked.is_none() {
            let next = self.here.iter().find(|(p, _)| !self.without.contains(p));
            if let Some((&p, &epoch)) = next {
                (self.asked, self.part) = (Some(p), 0);
                self.got.clear();
                out.push((To::one(p), Message::Lost { protocol: PROTOCOL, build: self.build, epoch }));
            } else if self.away.is_empty() && (left || !self.here.is_empty()) {
                return Err(NetError::Nobody);
            }
        }
        Ok(None)
    }
}

/// Whether `turn` can be played as far as `p` goes.
fn has(p: &Peer, turn: u32) -> bool {
    turn < p.next || p.out.is_some_and(|from| from <= turn)
}

fn keep(kept: &mut VecDeque<Turn>, t: Turn) {
    if kept.len() == KEPT_TURNS {
        kept.pop_front();
    }
    kept.push_back(t);
}

/// The turns from `from` on, of those kept up to `next`.
fn since(kept: &VecDeque<Turn>, next: u32, from: u32) -> Result<Vec<Turn>, NetError> {
    let oldest = next - kept.len() as u32;
    if from < oldest {
        return Err(NetError::Protocol(format!("turn {from} is wanted, of {oldest} to {next}")));
    }
    // One that has more got it from us, before we lost the match.
    Ok(kept.iter().skip((from - oldest) as usize).cloned().collect())
}
