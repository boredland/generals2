use crate::ai::Ai;
use crate::command::{Aim, Command, CommandKind, Reject};
use crate::defs::{BuildingRole, Class, DefId, Effect, Faction, PowerKind, Rules, ScienceId, StatusKind, UpgradeId};
use crate::entity::{
    DeployState, Entities, Entity, EntityId, GatherPhase, Order, PlayerId, Product, Production, Route,
};
use crate::fixed::{Angle, Fx, Vec2};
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
/// Armed units notice enemies this far beyond their weapon range (idle guard, attack-move).
pub(crate) const ACQUIRE: Fx = Fx::from_int(15);
/// The same for what has to fly into its target (`Weapon::rams`). Ours.
pub(crate) const RAM_ACQUIRE: Fx = Fx::from_int(60);
/// Who guards something goes for enemies this much further from it than their weapon reaches, and
/// follows them for `GUARD_CHASE` more. Ours, as the next two.
const GUARD: Fx = Fx::from_int(40);
const GUARD_CHASE: Fx = Fx::from_int(30);
/// How far from what it guards a lone unit stays, edge to edge.
const GUARD_NEAR: Fx = Fx::from_int(8);
/// Orders a unit can have waiting (`CommandKind::Queue`).
pub const MAX_STEPS: usize = 32;
/// A unit keeps its planned route while its target moves less than this from where the route
/// was planned: replanning a chase every tick would run an A* per attacker per tick.
const REPLAN: Fx = Fx::from_int(8);
/// How far ahead a vehicle looks for parked ones to drive round.
const LOOKS_AHEAD: Fx = Fx::from_int(60);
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
    /// empty slot.
    pub power_ready: Vec<Option<u32>>,
    /// Researched upgrades, in ascending id order.
    pub upgrades: Vec<UpgradeId>,
    /// A stealth unit has hit one of this player's entities: they know stealth is in play.
    pub hit_by_stealth: bool,
    /// Side, from `PlayerSetup::team`: 0 alone, else allied with every player of the same team.
    pub team: u8,
    /// What this match's kills were worth (`Rules::ranks`), and the general's points it brought
    /// that aren't spent yet.
    pub skill: u32,
    pub points: u32,
    /// What points were spent on, in ascending id order.
    pub sciences: Vec<ScienceId>,
    /// Until this tick they see what every enemy sees (`AbilityKind::Spy`).
    pub spy_until: u32,
}

/// Running totals for the end-of-match screen. Output only: nothing in the simulation reads
/// them, so they are not part of the state hash, but they are exact on every replay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Credits from collector deliveries and buildings that earn.
    pub earned: i64,
    /// Credits paid for buildings and units, less refunds from cancels.
    pub spent: i64,
    /// What others took from it, by hand or by a power.
    pub stolen: i64,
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
    /// it; `splash` when the damage came from a blast or from what was fired earlier (`Loosed`)
    /// rather than from a shot that hits at once. `by` is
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
    /// A tank's shell or a rocket left `shooter`, a `def`, at `from`, to hit `target` (none: it
    /// goes astray) or the spot `at` on tick `lands`. Output only.
    Loosed {
        shooter: EntityId,
        def: DefId,
        target: Option<EntityId>,
        from: Vec2,
        at: Vec2,
        lands: u32,
    },
    /// What a `def` had loosed went off at `at`: on `target`, or on the ground. Output only.
    Struck {
        def: DefId,
        target: Option<EntityId>,
        at: Vec2,
    },
    /// `by` ran over `man` at `at`; the `Hit` follows. Output only.
    RunOver {
        by: EntityId,
        man: EntityId,
        at: Vec2,
    },
    /// A train destroyed `target`, a `def` of `victim`'s, at `at`. Output only.
    HitByTrain {
        target: EntityId,
        def: DefId,
        at: Vec2,
        victim: Option<PlayerId>,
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
    /// `player`'s unit of def `from` at `at` was destroyed and left an `into` standing (the
    /// Battle Bus its wreck). Output only.
    Transformed {
        player: PlayerId,
        from: DefId,
        into: DefId,
        at: Vec2,
    },
    /// `player`'s `unit` has been fitted out as a `what`, or has that drone now. Output only.
    Fitted {
        player: PlayerId,
        unit: EntityId,
        what: DefId,
        at: Vec2,
    },
    /// `unit` washes away what lies around `at`. Output only.
    Washed {
        unit: EntityId,
        at: Vec2,
    },
    /// `unit` dug up a mine at `at`. Output only.
    Cleared {
        player: PlayerId,
        unit: EntityId,
        at: Vec2,
    },
    /// `by`'s point defence, at `from`, shot down a missile at `at`. Output only.
    Intercepted {
        by: EntityId,
        from: Vec2,
        at: Vec2,
    },
    /// `player`'s area power in `slot` (`PowerKind::Field`) took effect at `at` over `radius`;
    /// `hostile` when it touches enemies, else it helps the player's own units. Output only.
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
    /// The satellite link will be gone in a moment (`crate::link::WARNING`), is, or is back.
    /// Output only.
    Link(crate::link::Signal),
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
}

impl ShellSource {
    /// The unit it came from, for blasts that spare its like.
    pub(crate) fn def(self) -> Option<DefId> {
        match self {
            ShellSource::Gun { def, .. } | ShellSource::Blast { def } => Some(def),
            ShellSource::Power { .. } => None,
        }
    }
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
    pub radius: Fx,
    /// As its weapon's (`Weapon::kind`, `Weapon::outer`).
    pub kind: crate::defs::DamageKind,
    pub outer: Option<crate::defs::Outer>,
    pub spares: crate::defs::Spares,
    /// What it leaves (`Shell::residue`), and how far its neutrons reach (`Weapon::neutron`).
    pub residue: Option<crate::defs::Residue>,
    pub neutron: Fx,
    /// It can be shot down (`Weapon::is_missile`).
    pub missile: bool,
    pub source: ShellSource,
}

impl ShellInFlight {
    pub fn burst(&self) -> crate::defs::Burst {
        crate::defs::Burst {
            damage: self.damage,
            radius: self.radius,
            kind: self.kind,
            outer: self.outer,
            spares: self.spares,
        }
    }
}

/// A tank's shell or a rocket on its way (`Weapon::speed`). It follows its target and hits it
/// when it gets there; if that is gone by then it goes off where it last was. Part of the state
/// hash.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bolt {
    pub shooter: EntityId,
    pub owner: PlayerId,
    /// What the shooter was; it may be gone when this lands.
    pub def: DefId,
    pub target: Option<EntityId>,
    /// The weapon as it was fired, with every bonus.
    pub weapon: crate::defs::Weapon,
    /// What it does to whoever is in the building it hits (`Effect::Busts`).
    pub busts: Option<(i32, crate::defs::DamageKind)>,
    pub from: Vec2,
    /// Where its target is, or was last.
    pub at: Vec2,
    /// Tick it was fired on, and the tick on which it hits.
    pub fired: u32,
    pub lands: u32,
}

/// A lingering cloud of poison, fire or radiation. Part of the state hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cloud {
    pub owner: PlayerId,
    pub at: Vec2,
    pub radius: Fx,
    /// Damage each second to every ground unit and building within `radius`, whosever.
    pub damage: i32,
    pub kind: crate::defs::DamageKind,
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

/// A blast on its way (`Def::blast`, a charge, a power's bomb or shell): it goes off at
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
    /// The water boats can use, on a map that has some (`crate::sea`).
    pub(crate) sea: Option<crate::nav::Grid>,
    /// Hash of the statics the grid was built from; when it changes, every unit replans.
    pub(crate) nav_key: u64,
    /// The collectors' roads (`lanes.rs`), derived like the grid.
    pub(crate) roads: std::collections::BTreeMap<crate::lanes::RoadId, crate::lanes::Road>,
    /// `(shooter, shooter's owner, target, damage, splash)` fired this tick, applied together
    /// by `resolve_shots`. The owner travels with the shot because a shell's gun may be gone
    /// by the time it lands. Empty between ticks, so it needs no hash.
    pub(crate) shots: Vec<(EntityId, PlayerId, EntityId, i32, bool)>,
    /// Interference and marks dealt this tick, applied with the shots. Empty between ticks.
    pub(crate) touches: Vec<(EntityId, Touch)>,
    /// What units have done with their hands this tick (`Act`): who, to what.
    pub(crate) acts: Vec<(EntityId, EntityId, crate::defs::Act)>,
    /// Shells in flight, in firing order.
    pub(crate) shells: Vec<ShellInFlight>,
    /// Tank shells and rockets in the air, in firing order.
    pub(crate) bolts: Vec<Bolt>,
    /// Toxin clouds, in order of creation.
    pub(crate) clouds: Vec<Cloud>,
    /// Area powers still to take effect, in order of use.
    pub(crate) fields: Vec<PendingField>,
    /// Blasts still to go off, in order of setting off.
    pub(crate) blasts: Vec<PendingBlast>,
    /// Mines lying in wait, in order of setting.
    pub(crate) mines: Vec<crate::ability::Mine>,
    /// Mines around buildings, in order of laying.
    pub(crate) minefields: Vec<crate::minefield::Minefield>,
    /// Men, mines and buildings on their way, in order of use (`crate::powers`).
    pub(crate) drops: Vec<crate::powers::PendingDrop>,
    pub(crate) beams: Vec<crate::powers::Beam>,
    pub(crate) pings: Vec<crate::outfit::Ping>,
    /// Bugged buildings, in order of bugging, and what volleys have still to send (`crate::sent`).
    pub(crate) bugs: Vec<crate::sent::Bug>,
    pub(crate) launches: Vec<crate::sent::Launch>,
    /// Harm to the men at a building's weapon this tick (`Def::crew`), applied with the shots.
    pub(crate) crew_hits: Vec<(EntityId, i32)>,
    /// Each player's battle plans in force. A pure function of hashed state, so not hashed.
    pub(crate) plans: Vec<crate::outfit::Plans>,
    /// What each player sees and has explored (index = player). Updated every tick before
    /// units act, so targeting only ever uses what is visible at the start of the tick.
    pub(crate) visions: Vec<crate::fog::Vision>,
    /// Per-player totals (index = player), output only.
    pub(crate) stats: Vec<Stats>,
    /// The mission in play (`crate::mission`); `None` in a skirmish.
    pub(crate) mission: Option<crate::mission::Run>,
    /// Hit points and fallen decks of the map's bridges (`crate::bridge`).
    pub(crate) bridges: crate::bridge::Bridges,
    /// Where the map's trains are, in map order.
    pub(crate) trains: Vec<crate::train::Train>,
    /// Ground units that steer around each other, as the tick's unit updates began, sorted by
    /// `x` then id (`steer`), and the widest radius plus the farthest any walks in the
    /// horizon. Rebuilt every tick from hashed state, so they need no hash.
    bodies: Vec<Body>,
    body_reach: Fx,
    /// The satellite link's next outage, or the one that is on (`crate::link`).
    pub(crate) outage: Option<crate::link::Outage>,
    /// Vehicles that stand and aren't about to drive off, as the tick's unit updates began, sorted
    /// like `bodies`, the longest half of any, and a key of them all: others drive round them.
    parked: Vec<Parked>,
    parked_reach: Fx,
    parked_key: u64,
    /// Those asked this tick to make way, with the legs of the way to clear and half its width.
    asked: Vec<(EntityId, Vec<Vec2>, Fx)>,
}

/// The largest vehicle a helicopter lifts.
const LOADABLE: Fx = Fx::from_int(4);

/// How far beyond its reach whoever has `w` takes notice of an enemy.
fn acquires(w: crate::defs::Weapon) -> Fx {
    if w.rams { RAM_ACQUIRE } else { ACQUIRE }
}

/// `margin`, but nothing for a person's units, who only fire at what is in reach already.
fn unless_human(human: bool, w: crate::defs::Weapon, margin: Fx) -> Fx {
    if human && !w.rams { Fx::ZERO } else { margin }
}

/// The reach of a packed gun: less than any distance.
const NO_REACH: Fx = Fx::from_int(-1_000);

/// What a weapon does to its target other than harm it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Touch {
    /// This much interference (`World::subdue`), by this shooter of this player's.
    Subdue(i32, EntityId, PlayerId),
    Mark(crate::defs::StatusEffect),
    /// A pulse of this player's, for so many ticks (`Weapon::jolt`).
    Jolt(PlayerId, u32),
    /// A vehicle's crew is dead.
    Unman,
    /// Whoever is in a building is driven out, by this shooter of this player's, for this damage
    /// (`Effect::Busts`).
    Bust(EntityId, PlayerId, i32, crate::defs::DamageKind),
}

/// A ground unit others steer around: where it stood and walked as the tick began.
#[derive(Clone, Copy, Debug)]
struct Body {
    id: EntityId,
    pos: Vec2,
    vel: Vec2,
    radius: Fx,
    owner: Option<PlayerId>,
    crushable: u32,
    floats: bool,
}

/// A vehicle that stands.
#[derive(Clone, Copy)]
struct Parked {
    hull: Hull,
    owner: Option<PlayerId>,
    crushable: u32,
    /// A boat, so it is in the way of boats only.
    floats: bool,
    /// It has nothing to do, so it can make way.
    idle: bool,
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
        }
        let mut world = World {
            rules,
            map: setup.map.clone(),
            tick: 0,
            rng: Pcg32::new(setup.seed, 0),
            players: Vec::new(),
            bridges: crate::bridge::Bridges::new(&setup.map.bridges),
            trains: vec![Default::default(); setup.map.trains.len()],
            entities: Entities::default(),
            pending: Vec::new(),
            events: Vec::new(),
            ai: Vec::new(),
            log: Vec::new(),
            nav: crate::nav::Grid::default(),
            sea: crate::sea::chart(&setup.map),
            nav_key: u64::MAX,
            roads: Default::default(),
            shots: Vec::new(),
            touches: Vec::new(),
            acts: Vec::new(),
            shells: Vec::new(),
            bolts: Vec::new(),
            clouds: Vec::new(),
            fields: Vec::new(),
            blasts: Vec::new(),
            mines: Vec::new(),
            minefields: Vec::new(),
            drops: Vec::new(),
            beams: Vec::new(),
            pings: Vec::new(),
            bugs: Vec::new(),
            launches: Vec::new(),
            crew_hits: Vec::new(),
            plans: Vec::new(),
            visions: setup.players.iter().map(|_| crate::fog::Vision::new(setup.map.width, setup.map.height)).collect(),
            stats: vec![Stats::default(); setup.players.len()],
            checkpoints: Vec::new(),
            mission: None,
            bodies: Vec::new(),
            parked: Vec::new(),
            parked_reach: Fx::ZERO,
            parked_key: 0,
            asked: Vec::new(),
            body_reach: Fx::ZERO,
            outage: None,
        };
        for &(pos, amount) in &setup.map.supply_piles {
            world.spawn_neutral(rules.supply_pile(), pos, amount);
        }
        for &(pos, reserve) in &setup.map.oil_wells {
            world.spawn_neutral(rules.oil_well(), pos, reserve);
        }
        for house in &setup.map.civilians {
            if let Some(def) = rules.civilian_for(house.radius) {
                let id = world.spawn_neutral(def, house.at, 0);
                let e = world.entities.get_mut(id).unwrap();
                (e.body, e.hull) = (Some(house.body), house.facing);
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
                power_ready: crate::defs::powers(rules, p.faction, p.general, &[], &[])
                    .iter()
                    .map(|pw| pw.filter(|pw| pw.requires.is_none()).map(|pw| pw.first_ticks))
                    .collect(),
                upgrades: Vec::new(),
                hit_by_stealth: false,
                spy_until: 0,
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
            world.spawn_owned(cc, owner, spawn);
            let dozer = rules.starting_constructor(p.faction);
            let offset = front_edge(rules.def(cc)) + rules.def(dozer).radius + SLACK;
            let offset = offset * world.toward_centre(spawn);
            world.spawn_owned(dozer, owner, world.map.clamp(spawn + Vec2::new(Fx::ZERO, offset)));
        }
        if let Some((id, difficulty)) = mission {
            world.start_mission(id, difficulty);
        }
        world.plan_outages(setup.outages);
        world.update_power();
        world.update_power_sites();
        world.update_vision();
        world
    }

    fn blank_entity(id: EntityId, def: DefId, hp: i32, pos: Vec2) -> Entity {
        Entity {
            id,
            def,
            owner: None,
            pos,
            hp,
            order: Order::Idle,
            steps: Vec::new(),
            cargo: 0,
            construction: None,
            selling: None,
            door: None,
            queue: Vec::new(),
            resource: 0,
            home: None,
            powered: false,
            income_ticks: 0,
            cooldown: 0,
            aim: None,
            clip_spent: 0,
            streak: 0,
            streak_until: 0,
            massed: false,
            passing: None,
            deploy: DeployState::Packed,
            last_hit: None,
            experience: 0,
            inside: None,
            revealed_until: None,
            scrambled: false,
            ability_at: [0; crate::defs::MAX_ABILITIES],
            rally: None,
            route: Route::default(),
            stuck: (pos, 0),
            vel: Vec2::ZERO,
            pace: (Fx::ZERO, 0),
            statuses: Vec::new(),
            subdued: 0,
            guard_at: 0,
            hull: Angle(0),
            body: None,
            turret: Angle(0),
            laid: 0,
            laying: None,
            busy_until: 0,
            second_at: 0,
            flight: None,
            switched: false,
            disguise: None,
            fitting: None,
            rigged: None,
            carrier: None,
            crew_lost: 0,
            crew_back: 0,
            plan: None,
            launch_at: None,
            fitted: false,
            gun_at: 0,
            trap: None,
            sent: None,
        }
    }

    fn spawn_neutral(&mut self, def: DefId, pos: Vec2, resource: i64) -> EntityId {
        let hp = self.rules.def(def).hp;
        self.entities.spawn(|id| Entity { resource, ..Self::blank_entity(id, def, hp, pos) })
    }

    /// `owner`'s version of `def` (`Rules::own`), at full health, including any health upgrades
    /// they already researched.
    pub(crate) fn spawn_owned(&mut self, def: DefId, owner: PlayerId, pos: Vec2) -> EntityId {
        let p = self.player(owner);
        let def = self.rules.own(p.general, def);
        let scrambled = self.rules.def(def).stealth_by.is_some_and(|u| p.upgrades.contains(&u));
        let hp = self.max_hp_of(Some(owner), def);
        self.entities.spawn(|id| Entity { owner: Some(owner), scrambled, ..Self::blank_entity(id, def, hp, pos) })
    }

    /// `+1` or `-1`: the vertical direction from `pos` toward the map centre. Units spawn on
    /// that side of their building, so starts that mirror each other produce mirrored units.
    fn toward_centre(&self, pos: Vec2) -> Fx {
        if pos.y * Fx::from_int(2) > self.map.height { -Fx::ONE } else { Fx::ONE }
    }

    /// The way units leave a building at `pos` that faces `facing`, a unit vector: out of its
    /// front if it was turned, else toward the map's centre.
    pub fn exit_way(&self, pos: Vec2, facing: Angle) -> Vec2 {
        if facing == Angle(0) { Vec2::new(Fx::ZERO, self.toward_centre(pos)) } else { facing.ahead() }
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

    /// Tank shells and rockets in the air, in firing order.
    pub fn bolts(&self) -> &[Bolt] {
        &self.bolts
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
            map_fingerprint: self.map.fingerprint(),
            seed: setup.seed,
            players: setup.players.clone(),
            outages: setup.outages,
            length_ticks: self.tick,
            commands: self.log.clone(),
            hashes: self.checkpoints.clone(),
            mission: self.mission.as_ref().map(|m| (m.id, m.difficulty)),
        }
    }

    /// The players' orders scheduled for ticks to come. The AI's are left out, as in a replay:
    /// it thinks of them again.
    pub fn orders_ahead(&self) -> impl Iterator<Item = &Command> {
        self.pending.iter().filter(|c| !self.is_ai(c.player))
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
    /// team. Allies never shoot at each other, see what the other sees, and win together.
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

    /// Collectors at work for `center` plus collectors queued there.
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

    /// Effects on `player`'s `def`: their finished upgrades'.
    pub fn effects(&self, player: PlayerId, def: DefId) -> impl Iterator<Item = Effect> + '_ {
        let upgrades = self.player(player).upgrades.iter().flat_map(|&u| self.rules.upgrade(u).effects.iter());
        upgrades.filter(move |&&(d, _)| self.rules.counts_as(def, d)).map(|&(_, e)| e)
    }

    /// `player`'s powers by slot, `None` for one they haven't bought.
    pub fn powers_of(&self, player: PlayerId) -> Vec<Option<crate::defs::Power>> {
        let p = self.player(player);
        crate::defs::powers(self.rules, p.faction, p.general, &p.sciences, &p.upgrades)
    }

    /// What `maker` (a factory def, or a constructor def) offers `player`: its own list, with
    /// their general's units, and in a mission only what their side may build (`Side::builds`).
    pub fn offers_of(&self, player: PlayerId, maker: DefId) -> Vec<DefId> {
        let mut offers = self.rules.offers_for(self.player(player).general, maker);
        if let Some(list) = self.mission.as_ref().and_then(|m| m.def.sides.get(player.0 as usize)?.builds) {
            offers.retain(|&d| self.rules.names(list, d));
        }
        offers.retain(|&d| !self.stranded(d));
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

    /// The superweapons of `player`'s that launch what is in `slot`, each with the ticks until it
    /// can: every one has a timer of its own.
    pub fn launchers(&self, player: PlayerId, slot: u8) -> Vec<(EntityId, u32)> {
        let Some(def) = self.power_in(player, slot).and_then(|p| p.requires) else { return Vec::new() };
        self.entities
            .iter()
            .filter(|e| e.owner == Some(player) && self.rules.kind(e.def) == def)
            .filter_map(|e| Some((e.id, e.launch_at?.saturating_sub(self.tick))))
            .collect()
    }

    /// Charges or disables the powers that need a building: one whose required building
    /// `player` now has a finished copy of, and had none before, starts charging; one whose
    /// last copy is gone becomes unavailable. It charges only while one of them is at work. Those
    /// a science buys keep their own time.
    fn update_power_sites(&mut self) {
        for p in 0..self.players.len() {
            let player = PlayerId(p as u8);
            // A faction's command-center powers sit next to each other, so remembering the
            // last building looked for scans for each one once.
            let mut last: Option<(DefId, (bool, bool))> = None;
            for (slot, power) in self.powers_of(player).into_iter().enumerate() {
                let power = power.filter(|pw| pw.science.is_none());
                let Some((power, def)) = power.and_then(|pw| Some((pw, pw.requires?))) else { continue };
                if self.rules.def(def).role() == Some(BuildingRole::Superweapon) {
                    self.charge_weapons(player, slot, def, power.first_ticks);
                    continue;
                }
                let (has, works) = match last {
                    Some((d, has)) if d == def => has,
                    _ => {
                        let has = self
                            .entities
                            .iter()
                            .filter(|e| e.owner == Some(player) && self.rules.kind(e.def) == def)
                            .filter(|e| e.is_complete() && e.hp > 0)
                            .fold((false, false), |(_, works), e| (true, works || (e.powered && !e.stunned())));
                        last = Some((def, has));
                        has
                    }
                };
                let ready = &mut self.players[p].power_ready[slot];
                match (has, *ready) {
                    (true, None) => *ready = Some(self.tick + power.first_ticks),
                    (false, Some(_)) => *ready = None,
                    (true, Some(t)) if !works && t > self.tick => *ready = Some(t + 1),
                    _ => {}
                }
            }
        }
    }

    /// The superweapons of kind `def` that `player` has each run down their own time while they
    /// are at work; the power in `slot` is as ready as the first of them.
    fn charge_weapons(&mut self, player: PlayerId, slot: usize, def: DefId, first: u32) {
        let (tick, rules) = (self.tick, self.rules);
        let mut ready = None;
        for e in self.entities.iter_mut() {
            if e.owner != Some(player) || rules.kind(e.def) != def || !e.is_complete() || e.hp <= 0 {
                continue;
            }
            let works = e.powered && !e.stunned();
            let at = match e.launch_at {
                None => tick + first,
                Some(t) if !works && t > tick => t + 1,
                Some(t) => t,
            };
            e.launch_at = Some(at);
            ready = Some(ready.map_or(at, |r: u32| r.min(at)));
        }
        self.players[player.0 as usize].power_ready[slot] = ready;
    }

    /// Maximum hit points: the def's, plus any health upgrades its owner researched, by its
    /// rank's share.
    pub fn max_hp(&self, e: &Entity) -> i32 {
        let base = self.max_hp_of(e.owner, e.def);
        if self.plan_at(e) == Some(crate::defs::Plan::Hold) {
            return base.saturating_mul(2);
        }
        match (self.rank(e) as usize, self.rules.def(e.def).veterancy) {
            (0, _) | (_, None) => base,
            (n, Some(v)) => (base as i64 * v.gains.health[n - 1] as i64 / 100) as i32,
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

    /// 0 for a recruit, then 1-3 (veteran, elite, heroic) as experience reaches each of its
    /// def's thresholds. Always 0 for defs without veterancy.
    pub fn rank(&self, e: &Entity) -> u8 {
        rank_for(self.rules.def(e.def).veterancy, e.experience)
    }

    /// `w` as unit `e` fires it, as Zero Hour's `WeaponBonus` works: every bonus of
    /// one sort (its owner's upgrades, its rank, a damage status)
    /// adds up, then damage and range are multiplied by theirs and the times between
    /// shots divided by the rate.
    pub(crate) fn unit_weapon(&self, e: &Entity, w: crate::defs::Weapon) -> crate::defs::Weapon {
        self.bettered(e, w, false)
    }

    /// Unit `e`'s first weapon with all its bonuses, its reach from its own edge or, inside
    /// something, from that one's.
    pub fn weapon_of(&self, e: &Entity) -> Option<crate::defs::Weapon> {
        self.first_weapon(e).map(|w| self.unit_weapon(e, w))
    }

    /// `unit_weapon`, or with `on_top` for one of its guns on top (`Def::guns`).
    fn bettered(&self, e: &Entity, mut w: crate::defs::Weapon, on_top: bool) -> crate::defs::Weapon {
        let (mut damage, mut rate, mut range) = (100, 100, 100);
        let mut leaves = None;
        // Of a crowd only those still standing fire.
        let (crowd, max) = (self.rules.def(e.def).crowd as i64, self.max_hp(e).max(1) as i64);
        if crowd > 0 {
            w.damage = (w.damage as i64 * ((e.hp as i64 * crowd + max - 1) / max) / crowd) as i32;
        }
        let within = e.inside.and_then(|c| self.entities.get(c)).and_then(|c| self.rules.def(c.def).garrison);
        if within.is_some_and(|g| g.fort) {
            damage += crate::defs::FORT_DAMAGE - 100;
            range += crate::defs::FORT_RANGE - 100;
        }
        let horde = self.rules.def(e.def).horde.filter(|_| e.massed);
        rate += horde.map_or(0, |h| h.rate - 100);
        if let Some(owner) = e.owner {
            for x in self.effects(owner, e.def) {
                match x {
                    Effect::Horde { percent } if horde.is_some() => rate += percent - 100,
                    Effect::Damage { percent, top } if top == on_top => damage += percent - 100,
                    Effect::Rate { percent } => rate += percent - 100,
                    Effect::Range { percent } => range += percent - 100,
                    Effect::Leaves(cloud) => leaves = Some(cloud),
                    _ => {}
                }
            }
            if crate::outfit::drilled(self.rules.def(e.def)) {
                let [bombard, _, search] = self.plans(owner);
                damage += if bombard { crate::defs::PLAN_DAMAGE - 100 } else { 0 };
                range += if search { crate::defs::PLAN_RANGE - 100 } else { 0 };
            }
        }
        if let (rank @ 1.., Some(v)) = (self.rank(e) as usize, self.rules.def(e.def).veterancy) {
            damage += v.gains.damage[rank - 1] - 100;
            rate += v.gains.rate[rank - 1] - 100;
        }
        damage += e.status_percent(StatusKind::Damage) - 100;
        rate += e.status_percent(StatusKind::Rate) - 100;
        rate += e.spun(&w, self.tick) - 100;
        let (damage, rate, range) = (damage.max(0) as i64, rate.max(1) as u32, range.max(0) as i64);
        let scaled = |v: i32| (v as i64 * damage / 100) as i32;
        let faster = |t: u32| (t * 100 / rate).max(1);
        w.damage = scaled(w.damage);
        w.air_damage = w.air_damage.map(scaled);
        w.outer = w.outer.map(|o| crate::defs::Outer { damage: scaled(o.damage), ..o });
        w.cooldown_ticks = faster(w.cooldown_ticks);
        w.clip = w.clip.map(|c| crate::defs::Clip { reload_ticks: faster(c.reload_ticks), ..c });
        w.range = Fx(w.range.0 * range / 100);
        w.air_range = w.air_range.map(|r| Fx(r.0 * range / 100));
        if leaves.is_some() {
            match &mut w.shell {
                Some(s) => s.residue = s.residue.or(leaves),
                None => w.residue = w.residue.or(leaves),
            }
        }
        w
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

    /// The nearest finished supply center of `player`.
    pub(crate) fn find_depot(&self, player: PlayerId, near: Vec2) -> Option<EntityId> {
        self.nearest(near, |e| {
            e.owner == Some(player)
                && e.is_complete()
                && self.rules.def(e.def).role() == Some(BuildingRole::SupplyCenter)
        })
    }

    /// The ground in front of a building of `def` that stays free for what it trains, if it keeps
    /// any: its middle, and half its width and length. It lies the way `exit_way` goes.
    pub fn exit_strip(&self, def: DefId, pos: Vec2, facing: Angle) -> Option<(Vec2, [Fx; 2])> {
        let d = self.rules.def(def);
        let half = d.exit / Fx::from_int(2);
        let out = self.exit_way(pos, facing).scale(front_edge(d) + half);
        (d.exit > Fx::ZERO).then(|| (pos + out, [d.body.map_or(d.radius, |b| b[0]), half]))
    }

    /// Whether a building of `def` that faces `facing` may stand at `pos`: as in Zero Hour the boxes
    /// they stand on may touch but not overlap, and nothing stands in the way out of another.
    pub fn check_placement(&self, def: DefId, pos: Vec2, facing: Angle) -> Result<(), Reject> {
        let d = self.rules.def(def);
        if d.role().is_none() {
            return Err(Reject::CannotBuild);
        }
        let facing = d.faces(facing);
        let [across, down] = d.body.map_or([d.radius; 2], |b| crate::nav::span(b, facing));
        let inside = pos.x - across >= Fx::ZERO
            && pos.y - down >= Fx::ZERO
            && pos.x + across <= self.map.width
            && pos.y + down <= self.map.height;
        let bad_ground = match d.body {
            Some(half) => self.map.terrain_in_box(pos, half, facing),
            None => self.map.terrain_within(pos, d.radius),
        };
        let blocked = self.entities.iter().any(|e| self.stands_in_way(e, def, pos, facing));
        if !inside || blocked || bad_ground || d.shore && self.slipway(d, pos).is_none() {
            return Err(Reject::InvalidPlacement);
        }
        Ok(())
    }

    /// Whether `e` is in the way of a building of `def` at `pos` that faces `facing`, or that would
    /// stand in the way out of `e`.
    pub fn stands_in_way(&self, e: &Entity, def: DefId, pos: Vec2, facing: Angle) -> bool {
        let (d, od) = (self.rules.def(def), self.rules.def(e.def));
        if od.is_unit() {
            return false;
        }
        let source = d.role() == Some(BuildingRole::SupplyCenter) && matches!(od.class, Class::SupplyPile);
        let border = if source { crate::defs::SUPPLY_BORDER } else { Fx::ZERO };
        // Most are too far off to matter, and that is quickly told.
        let reach = |d: &crate::defs::Def, body: Option<[Fx; 2]>| {
            body.map_or(d.radius, |b| b[0] + b[1]) + d.exit * Fx::from_int(2)
        };
        let body = e.body.or(od.body);
        let far = reach(d, d.body) + reach(od, body) + border;
        if (e.pos.x - pos.x).abs() > far || (e.pos.y - pos.y).abs() > far {
            return false;
        }
        let strip = |def, at, facing| self.exit_strip(def, at, facing).map(|(at, half)| Plot::boxed(at, half, facing));
        let (mine, my_way) = (Plot::of(d.body, d.radius, pos, facing), strip(def, pos, facing));
        let (theirs, their_way) = (Plot::of(body, od.radius, e.pos, e.hull).grown(border), strip(e.def, e.pos, e.hull));
        mine.meets(&theirs)
            || my_way.is_some_and(|w| w.meets(&theirs) || their_way.is_some_and(|t| w.meets(&t)))
            || their_way.is_some_and(|t| t.meets(&mine))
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
        self.update_link();
        self.think_ai();
        self.apply_due_commands();
        self.update_production();
        self.update_construction();
        self.update_sales();
        // After construction, so a building finished this tick is powered (or not) immediately.
        self.finish_fittings();
        self.update_plans();
        self.update_power();
        self.refresh_nav();
        self.refresh_roads();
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
                if d.collector().is_some() {
                    self.bump(id, from);
                }
                self.turn(id, from);
                if (steers || d.collector().is_some() && !d.flies())
                    && let Some(e) = self.entities.get_mut(id)
                {
                    e.vel = if e.inside.is_none() { e.pos - from } else { Vec2::ZERO };
                    // From where it started the tick: pushed back later on, it hasn't got ahead.
                    if e.vel == Vec2::ZERO || from.distance(e.stuck.0) > Fx::from_int(2) {
                        e.stuck = (from, self.tick);
                    }
                }
            } else {
                self.stand_down(id);
                if d.weapon().or(d.other).is_some() {
                    self.update_defense(id);
                }
            }
        }
        self.make_way();
        // Shells fired on earlier ticks land before this tick's shots are applied, so their
        // damage joins the same simultaneous resolution.
        self.land_bridge_shells();
        self.land_shells();
        self.land_bolts();
        self.trip_mines();
        self.land_drops();
        self.launch_volleys();
        self.update_beams();
        self.land_blasts();
        self.land_fields();
        self.poison_clouds();
        self.spring_mines();
        self.step_minefields();
        self.radiate();
        self.hurt_crews();
        self.run_over();
        self.resolve_shots();
        self.step_trains();
        self.resolve_touches();
        self.resolve_acts();
        self.resolve_bridge_hits();
        // After the shots, so a unit hit this tick has its quiet spell restart before it heals.
        self.update_repairs();
        self.gather_hordes();
        self.update_ordered_repairs();
        self.update_bridge_repairs();
        self.part_hulls();
        self.separate_units();
        // After separation, so a transport pushed aside carries its passengers along.
        self.carry_occupants();
        self.update_income();
        self.update_outfits();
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
        let extra = self.extra_sight();
        crate::fog::update(&mut self.visions, &teams, &self.entities, self.rules, self.tick, &extra);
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
    /// `STEALTH_REVEAL_TICKS`.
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

    pub(crate) fn owned(&self, player: PlayerId, id: EntityId) -> Result<&Entity, Reject> {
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
        let taken: u32 = self.occupants(container).into_iter().map(|u| self.places(container, u)).sum();
        Some(g.capacity.saturating_sub(taken))
    }

    /// Whether `unit` is of a kind that may get into `container`.
    pub fn admits(&self, container: EntityId, unit: EntityId) -> bool {
        let (Some(c), Some(u)) = (self.entities.get(container), self.entities.get(unit)) else { return false };
        let g = self.rules.def(c.def).garrison;
        let only = g.map_or(&[][..], |g| g.only);
        let d = self.rules.def(u.def);
        // A carrier with someone in it stays out, and so does what is too big for a hold.
        let vehicle = d.is_unit() && !d.flies() && d.armour != crate::defs::Armour::Infantry && !d.is_constructor();
        let fits = g.is_some_and(|g| g.vehicles == 1 || g.vehicles > 1 && d.radius <= LOADABLE);
        let rides = vehicle && container != unit && fits && self.occupants(unit).is_empty();
        (d.can_garrison() || rides) && (only.is_empty() || self.rules.names(only, u.def))
    }

    fn enterable(&self, player: PlayerId, container: EntityId, unit: EntityId) -> bool {
        if self.crewless(container) {
            return true;
        }
        self.garrison_room(player, container).is_some_and(|room| room >= self.places(container, unit))
    }

    /// How many places `unit` takes in `container`: one for a man, and for a vehicle what that
    /// counts it as.
    pub fn places(&self, container: EntityId, unit: EntityId) -> u32 {
        let Some(u) = self.entities.get(unit) else { return 0 };
        let g = self.entities.get(container).and_then(|c| self.rules.def(c.def).garrison);
        if self.rules.def(u.def).can_garrison() { 1 } else { g.map_or(1, |g| g.vehicles.max(1)) }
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

    /// Unit `id`, destroyed, leaves its `Def::wreck` where it stood: a new entity of that def at
    /// full health, the same owner, its occupants moved inside it; the unit itself goes.
    fn transform(&mut self, id: EntityId) {
        let e = self.entities.get(id).unwrap();
        let (Some(into), Some(owner), pos, def) = (self.rules.def(e.def).wreck, e.owner, e.pos, e.def) else {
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

    /// What `def` costs to build or train.
    pub fn cost_of(&self, def: DefId) -> crate::defs::Cost {
        self.rules.def(def).cost
    }

    /// Ticks it takes to build or train `def`.
    pub fn build_ticks_of(&self, def: DefId) -> u32 {
        self.rules.def(def).build_ticks.max(1)
    }

    /// What a queue item costs `player`: a unit after their general's modifiers, a research
    /// at its listed price.
    pub fn item_cost(&self, item: Product) -> i64 {
        match item {
            Product::Unit(d) => self.cost_of(d).credits,
            Product::Upgrade(u) => self.rules.upgrade(u).cost.credits,
        }
    }

    /// Full-speed ticks a queue item takes for `player`.
    pub fn item_ticks(&self, item: Product) -> u32 {
        match item {
            Product::Unit(d) => self.build_ticks_of(d),
            Product::Upgrade(u) => self.rules.upgrade(u).research_ticks.max(1),
        }
    }

    fn afford(&self, player: PlayerId, item: Product) -> Result<(), Reject> {
        if self.player(player).credits < self.item_cost(item) {
            return Err(Reject::InsufficientFunds);
        }
        Ok(())
    }

    pub(crate) fn pay(&mut self, player: PlayerId, item: Product, sign: i64) {
        let cost = self.item_cost(item);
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
                    self.give(u, Order::Move { target: dest, pace });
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
                let mut result = Err(Reject::NoDepot);
                for u in units {
                    let home = self.entities.get(u).unwrap().home.filter(|&h| self.owned(player, h).is_ok());
                    let Some(home) = home.or_else(|| self.find_depot(player, pile_pos)) else { continue };
                    self.give(u, Order::Gather { pile: *pile, phase: GatherPhase::ToPile });
                    self.set_out(u, Some(home));
                    result = Ok(());
                }
                result
            }
            CommandKind::Build { builder, def, pos, facing } => {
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
                let pos = *pos;
                let facing = self.rules.def(*def).faces(*facing);
                self.check_placement(*def, pos, facing)?;
                self.afford(player, Product::Unit(*def))?;
                self.pay(player, Product::Unit(*def), 1);
                let site = self.spawn_owned(*def, player, pos);
                let s = self.entities.get_mut(site).unwrap();
                (s.construction, s.hull) = (Some(0), facing);
                s.hp = s.hp.min(crate::defs::HP_SCALE);
                self.give(*builder, Order::Construct { site });
                Ok(())
            }
            CommandKind::Construct { units, site } => {
                let s = self.owned(player, *site)?;
                if s.construction.is_none() {
                    return Err(Reject::NoSuchEntity);
                }
                for u in self.own_units(player, units, |d| d.is_constructor())? {
                    self.give(u, Order::Construct { site: *site });
                }
                Ok(())
            }
            CommandKind::Train { producer, def } => {
                let p = self.owned(player, *producer)?;
                if !p.is_complete() || !self.offers_of(player, p.def).contains(def) {
                    return Err(Reject::CannotProduce);
                }
                if !self.unlocked(player, *def) {
                    return Err(Reject::Locked);
                }
                if !self.has_needs(player, *def) {
                    return Err(Reject::NeedsBuilding);
                }
                if p.queue.len() >= crate::defs::QUEUE {
                    return Err(Reject::QueueFull);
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
                self.entities.get_mut(*producer).unwrap().queue.push(Production { item, progress: 0 });
                Ok(())
            }
            CommandKind::Research { producer, upgrade } => {
                let p = self.owned(player, *producer)?;
                if !p.is_complete() || !self.rules.def(p.def).researches.contains(upgrade) {
                    return Err(Reject::CannotProduce);
                }
                if p.queue.len() >= crate::defs::QUEUE {
                    return Err(Reject::QueueFull);
                }
                if self.researched_or_queued(player, *upgrade) {
                    return Err(Reject::AlreadyResearched);
                }
                let item = Product::Upgrade(*upgrade);
                self.afford(player, item)?;
                self.pay(player, item, 1);
                self.entities.get_mut(*producer).unwrap().queue.push(Production { item, progress: 0 });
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
            CommandKind::Sell { building } => self.sell(player, *building),
            CommandKind::Repair { units, target } => {
                self.owned(player, *target)?;
                let mut result = Err(Reject::CannotRepair);
                for u in self.own_units(player, units, |_| true)? {
                    if self.repairs_at(u, *target) {
                        if self.send_home(u, *target) {
                            result = Ok(());
                            continue;
                        }
                        self.give(u, Order::Repair { target: *target });
                        result = Ok(());
                    }
                }
                result
            }
            CommandKind::Stop { units } => {
                for u in self.own_units(player, units, |_| true)? {
                    self.give(u, Order::Idle);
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
                // Units whose weapons can't reach the target's domain, or can't hurt it, keep
                // their orders. Buildings fire at what is in their reach.
                let mut able = self.own_units(player, units, |_| true).unwrap_or_default();
                able.extend(units.iter().filter(|&&u| {
                    self.entities
                        .get(u)
                        .is_some_and(|e| e.owner == Some(player) && e.hp > 0 && self.rules.def(e.def).is_building())
                }));
                able.retain(|&u| self.takes_on(u, *target));
                let units = able;
                if units.is_empty() {
                    return Err(Reject::CannotAttack);
                }
                for u in units {
                    self.give(u, Order::Attack { target: *target });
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
                    self.give(u, Order::AttackBridge { bridge: *bridge });
                }
                Ok(())
            }
            CommandKind::RepairBridge { units, bridge } => {
                if !self.bridge_repairable(*bridge) {
                    return Err(Reject::NoSuchEntity);
                }
                for u in self.own_units(player, units, |d| d.is_constructor())? {
                    self.give(u, Order::RepairBridge { bridge: *bridge });
                }
                Ok(())
            }
            CommandKind::AttackMove { units, target } => {
                let units = self.own_units(player, units, |d| d.fights()).map_err(|_| Reject::CannotAttack)?;
                let pace = self.group_pace(&units);
                for (u, dest) in self.formation(&units, *target) {
                    self.give(u, Order::AttackMove { dest, pace, engaged: None });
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
                            self.give(u, Order::Idle);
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
                let mut units = self.own_units(player, units, |_| true).map_err(|_| Reject::CannotGarrison)?;
                units.retain(|&u| self.admits(*container, u) && self.enterable(player, *container, u));
                if units.is_empty() {
                    return Err(Reject::CannotGarrison);
                }
                for u in units {
                    if self.entities.get(u).unwrap().inside.is_none() {
                        self.give(u, Order::Garrison { container: *container });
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
            CommandKind::Hold { units } => {
                for u in self.own_units(player, units, |_| true)? {
                    let flies_on = self.rules.def(self.entities.get(u).unwrap().def).jet.is_some();
                    self.give(u, if flies_on { Order::Idle } else { Order::Hold { engaged: None } });
                }
                Ok(())
            }
            CommandKind::Guard { units, what } => self.order_guard(player, units, *what),
            CommandKind::Queue(kind) => self.enqueue(player, kind),
        }
    }

    /// Gives unit `u` the order `order` in place of all it had.
    pub(crate) fn give(&mut self, u: EntityId, order: Order) {
        let e = self.entities.get_mut(u).unwrap();
        e.order = order;
        e.home = None;
        e.steps.clear();
    }

    /// Collector `u` begins the gathering it is ordered to do, from the supply center `home`
    /// (by itself, the nearest): with a load, it takes that there first.
    fn set_out(&mut self, u: EntityId, home: Option<EntityId>) {
        let e = self.entities.get(u).unwrap();
        let (Order::Gather { pile, .. }, Some(owner)) = (e.order, e.owner) else { return };
        let at = self.entities.get(pile).map_or(e.pos, |p| p.pos);
        let home = home.or_else(|| self.find_depot(owner, at));
        let e = self.entities.get_mut(u).unwrap();
        e.home = home;
        e.order = match home {
            Some(depot) if e.cargo > 0 => Order::Gather { pile, phase: GatherPhase::ToDepot { depot } },
            Some(_) => Order::Gather { pile, phase: GatherPhase::ToPile },
            None => Order::Idle,
        };
    }

    fn order_guard(&mut self, player: PlayerId, units: &[EntityId], what: Aim) -> Result<(), Reject> {
        let mut units = self.own_units(player, units, |d| d.jet.is_none()).map_err(|_| Reject::CannotAttack)?;
        match what {
            Aim::Unit(ward) => {
                let w = self.entities.get(ward).filter(|w| w.hp > 0).ok_or(Reject::NoSuchEntity)?;
                if w.owner.is_none() || self.hostile(player, w.owner) {
                    return Err(Reject::InvalidTarget);
                }
                units.retain(|&u| u != ward);
                if units.is_empty() {
                    return Err(Reject::InvalidTarget);
                }
                // Room for all of them round it.
                let widest = units.iter().map(|&u| self.radius_of(u)).max().unwrap_or(SLACK);
                let within = GUARD_NEAR + widest * Fx::from_int(ceil_sqrt(units.len() as i64));
                for u in units {
                    let at = self.entities.get(u).unwrap().pos;
                    self.give(u, Order::Guard { ward: Some(ward), at, within, engaged: None });
                }
            }
            Aim::Point(p) if self.map.contains(p) => {
                for (u, at) in self.formation(&units, p) {
                    self.give(u, Order::Guard { ward: None, at, within: Fx::ZERO, engaged: None });
                }
            }
            _ => return Err(Reject::InvalidTarget),
        }
        Ok(())
    }

    /// `CommandKind::Queue`: `kind` is carried out as if its units were free, and what it has
    /// them do is put behind what the busy ones are doing.
    fn enqueue(&mut self, player: PlayerId, kind: &CommandKind) -> Result<(), Reject> {
        if !kind.queues() {
            return Err(Reject::InvalidTarget);
        }
        let mut kind = kind.clone();
        // A plane lands for repairs at once or not at all.
        if let CommandKind::Repair { units, .. } = &mut kind {
            units.retain(|&u| self.entities.get(u).is_some_and(|e| e.flight.is_none()));
        }
        let mut units = match &mut kind {
            CommandKind::Build { builder, .. } => vec![*builder],
            k => k.units_mut().cloned().unwrap_or_default(),
        };
        units.sort_unstable();
        units.dedup();
        let busy: Vec<EntityId> = units
            .into_iter()
            .filter(|&u| {
                self.entities.get(u).is_some_and(|e| {
                    e.owner == Some(player) && e.inside.is_none() && !(e.steps.is_empty() && e.order.endless())
                })
            })
            .collect();
        if busy.iter().any(|&u| self.entities.get(u).unwrap().steps.len() >= MAX_STEPS) {
            return Err(Reject::QueueFull);
        }
        let mut before = Vec::with_capacity(busy.len());
        for &u in &busy {
            let e = self.entities.get_mut(u).unwrap();
            before.push((core::mem::replace(&mut e.order, Order::Idle), e.home, core::mem::take(&mut e.steps)));
        }
        let result = self.apply(&Command { tick: self.tick, player, kind });
        for (u, (order, home, mut steps)) in busy.into_iter().zip(before) {
            let e = self.entities.get_mut(u).unwrap();
            let step = core::mem::replace(&mut e.order, order);
            if step != Order::Idle {
                // Nothing comes after one that never ends.
                if steps.last().is_some_and(|s| s.endless()) {
                    steps.pop();
                }
                steps.push(step);
            }
            (e.home, e.steps) = (home, steps);
        }
        result
    }

    /// A unit done with its order turns to the next one in line. A plane that has fired its load
    /// fetches another first.
    fn next_step(&mut self, id: EntityId) {
        let e = self.entities.get(id).unwrap();
        let set = matches!(e.deploy, DeployState::Packed | DeployState::Deployed);
        if e.steps.is_empty() || e.order != Order::Idle || !set || e.inside.is_some() || e.stunned() || self.spent(e) {
            return;
        }
        let e = self.entities.get_mut(id).unwrap();
        e.order = e.steps.remove(0);
        e.route = Route::default();
        self.set_out(id, None);
    }

    /// The slowest selected unit's speed, were they all whole: a group moves at one pace and
    /// arrives together.
    pub(crate) fn group_pace(&self, units: &[EntityId]) -> Fx {
        units.iter().map(|&u| self.full_speed_of(self.entities.get(u).unwrap())).min().unwrap_or(Fx::ZERO)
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
        // Boats and the rest go each their own way.
        let floats = |u: &&EntityId| self.rules.def(self.entities.get(**u).unwrap().def).floats;
        let (sea, land): (Vec<EntityId>, Vec<EntityId>) = units.iter().partition(floats);
        if !sea.is_empty() && !land.is_empty() {
            return [self.formation(&land, target), self.formation(&sea, target)].concat();
        }
        let target = self.map.clamp(target);
        let n = units.len() as i64;
        let spacing = units.iter().map(|&u| self.radius_of(u)).max().unwrap_or(SLACK) * Fx::from_int(2) + SLACK;
        let side = ceil_sqrt(n);
        // Rows leave room for the longest hull, which faces the way it came, and columns for the
        // widest.
        let body = |k: usize| {
            let half = |&u: &EntityId| self.rules.def(self.entities.get(u).unwrap().def).body.map(|b| b[k]);
            units.iter().filter_map(half).max().unwrap_or(Fx::ZERO) * Fx::from_int(2) + SLACK
        };
        let (between, spacing) = (spacing.max(body(1)), spacing.max(body(0)));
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
                let back = between * Fx::from_int(row) - between * Fx::from_ratio(side - 1, 2);
                let across = spacing * Fx::from_ratio(side - 1, 2) - spacing * Fx::from_int(col);
                self.map.clamp(target - fwd.scale(back) + left.scale(across))
            })
            .collect();
        // Each slot snapped to a cell the group can walk to: the nearest free cell may be a
        // pocket walled in by buildings (measured: 85% of units held up 5 s or more on a move
        // were headed for one), and a unit sent there would push at the wall for good.
        let grid = self.grid_of(self.rules.def(self.entities.get(order[0]).unwrap().def)).0;
        let from: Vec<Vec2> = order.iter().map(|&u| pos(u)).collect();
        // From where one of them is: the middle of a group may lie on a cliff between them.
        let amid = from.iter().copied().min_by_key(|p| p.distance(centre)).unwrap_or(centre);
        let slots: Vec<Vec2> = open.iter().map(|&p| grid.reachable_point(p, amid)).collect();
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
            // Whoever is cut off from the others gets as near as it can.
            .map(|(i, &u)| {
                (u, if flies[i] { open[slot_of[i]] } else { grid.reachable_point(slots[slot_of[i]], from[i]) })
            })
            .collect()
    }

    /// What selling `building` pays its owner, or `None` if it can't be sold: only a finished
    /// building someone built can.
    pub fn sale_price(&self, building: EntityId) -> Option<i64> {
        let b = self.entities.get(building).filter(|b| b.is_complete() && b.hp > 0)?;
        let d = self.rules.def(b.def);
        let built = d.is_building() && !matches!(d.role(), Some(BuildingRole::Civilian | BuildingRole::Bunker));
        b.owner.filter(|_| built)?;
        Some(self.price_of(b.def))
    }

    pub(crate) fn price_of(&self, def: DefId) -> i64 {
        self.cost_of(def).credits * SELL_PERCENT / 100
    }

    /// Everyone in the building about to be sold gets out. Those in a tunnel network stay in it
    /// while another of its tunnels stands, as when one is destroyed.
    pub(crate) fn leave_for_good(&mut self, building: EntityId) {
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
        if !self.rules.def(t.def).is_building() || !t.is_complete() || t.hp <= 0 {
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
            if e.pos.distance(t.pos) > self.touch(id, target) + SLACK {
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
                e.owner == Some(player) && e.is_complete() && !d.is_support_jet() && e.sent.is_none() && filter(d)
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
                    e.owner == Some(player) && d.is_unit() && !d.is_support_jet() && e.sent.is_none() && filter(d)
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
                .any(|e| e.owner == Some(player) && e.is_complete() && e.hp > 0 && self.rules.names(group, e.def))
        })
    }

    /// How fast `player` builds and trains, in percent: 100, or less while their grid is short
    /// of power (Zero Hour's `ThingTemplate::calcTimeToBuild`). Half as fast without any power at
    /// all, even while nothing draws any: before the first power plant, and always for the GLA.
    pub fn build_speed(&self, player: PlayerId) -> i32 {
        let p = self.player(player);
        if p.power_supply <= 0 {
            return 50;
        }
        if p.power_supply >= p.power_drain {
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

    /// Power is one grid a player: what their buildings supply against what they draw. Short of
    /// it, buildings that need power stop and everything is built slower (`build_speed`).
    fn update_power(&mut self) {
        for p in &mut self.players {
            p.power_supply = 0;
            p.power_drain = 0;
        }
        for e in self.entities.iter() {
            let d = self.rules.def(e.def);
            let power = match d.class {
                Class::Building { power, .. } => power,
                _ => -d.drain,
            };
            // One being sold supplies it to the last.
            if let (Some(owner), true) = (e.owner, e.construction.is_none()) {
                // A plant jammed by a microwave supplies nothing.
                let power = if e.stunned() { power.min(0) } else { power };
                let power = d.overcharge.filter(|_| e.switched).map_or(power, |(percent, _)| power * percent / 100);
                let rods = d.abilities.iter().find_map(|a| match a.kind {
                    crate::defs::AbilityKind::Fit { what: crate::defs::Fitting::Rods { power }, .. } => Some(power),
                    _ => None,
                });
                let power = power + rods.filter(|_| e.fitted && !e.stunned()).unwrap_or(0);
                let p = &mut self.players[owner.0 as usize];
                p.power_supply += power.max(0);
                p.power_drain += (-power).max(0);
            }
        }
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let (d, Some(owner)) = (self.rules.def(e.def), e.owner) else { continue };
            if !d.is_building() && d.drain == 0 {
                continue;
            }
            let p = self.player(owner);
            let short = p.faction.uses_power() && p.power_supply < p.power_drain;
            self.entities.get_mut(id).unwrap().powered = !((d.needs_power || d.drain > 0) && short);
        }
    }

    fn update_production(&mut self) {
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            if !e.is_complete() || e.queue.is_empty() || e.stunned() {
                continue;
            }
            let owner = e.owner.unwrap();
            let need = self.item_ticks(e.queue[0].item);
            // Research goes on at full speed without power, as Zero Hour's.
            if e.queue[0].unit().is_some() && !self.works_now(self.build_speed(owner)) {
                continue;
            }
            let e = self.entities.get_mut(id).unwrap();
            let front = &mut e.queue[0];
            front.progress = (front.progress + 1).min(need);
            let item = front.item;
            if front.progress < need {
                continue;
            }
            // It waits for the door.
            let door = self.rules.def(e.def).door.filter(|_| front.unit().is_some());
            if let Some(door) = door {
                let tick = self.tick;
                match e.door {
                    Some(open) if tick < open => continue,
                    Some(open) if tick <= open + door.stays + door.closes => e.door = Some(tick),
                    _ => {
                        e.door = Some(tick + door.opens);
                        continue;
                    }
                }
            }
            e.queue.remove(0);
            let (pos, hull, edge, building, rally) = (e.pos, e.hull, front_edge(self.rules.def(e.def)), e.def, e.rally);
            let def = match item {
                Product::Unit(def) => def,
                Product::Upgrade(upgrade) => {
                    self.finish_research(owner, upgrade);
                    self.events.push(Event::Researched { player: owner, upgrade, at: pos });
                    continue;
                }
            };
            let is_depot = self.rules.def(building).role() == Some(BuildingRole::SupplyCenter);
            let ud = self.rules.def(def);
            let out = self.exit_way(pos, hull);
            let front = pos + out.scale(edge + ud.radius + SLACK);
            let front = if ud.floats { self.slipway(self.rules.def(building), pos).unwrap_or(front) } else { front };
            // Left to right as they come out, but for a building nobody turned: along +x.
            let row = if hull == Angle(0) { Vec2::new(Fx::ONE, Fx::ZERO) } else { Vec2::new(out.y, Fx::ZERO - out.x) };
            for k in 0..ud.batch as i64 {
                // Side by side, in the middle of that side.
                let across = (ud.radius * Fx::from_int(2) + SLACK) * Fx::from_ratio(2 * k - (ud.batch as i64 - 1), 2);
                let spawn_at = self.map.clamp(front + row.scale(across));
                let unit = self.spawn_owned(def, owner, spawn_at);
                let spawn_at = self.stand_on(unit, id).unwrap_or(spawn_at);
                self.entities.get_mut(unit).unwrap().hull = (front - pos).bearing();
                self.promote(unit, ud.veteran as u8 + self.trained(owner, def) as u8);
                self.stats[owner.0 as usize].units_built += 1;
                self.events.push(Event::Produced { player: owner, def, at: spawn_at });
                if let Some((rider, count)) = ud.payload {
                    for _ in 0..count {
                        let rider = self.spawn_owned(rider, owner, spawn_at);
                        self.entities.get_mut(rider).unwrap().inside = Some(unit);
                        self.stats[owner.0 as usize].units_built += 1;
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
                    let pace = self.speed_of(self.entities.get(unit).unwrap());
                    self.entities.get_mut(unit).unwrap().order = Order::Move { target: dest, pace };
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
        for id in self.entities.ids() {
            let e = self.entities.get_mut(id).unwrap();
            if e.owner != Some(player) || e.hp <= 0 {
                continue;
            }
            for &(def, effect) in self.rules.upgrade(upgrade).effects {
                let Effect::Health { add } = effect else { continue };
                if self.rules.counts_as(e.def, def) {
                    e.hp += add;
                }
            }
            e.scrambled |= self.rules.def(e.def).stealth_by == Some(upgrade);
        }
    }

    /// Counts heads, every second: who stands in a horde, and who near enough to one.
    fn gather_hordes(&mut self) {
        if !self.tick.is_multiple_of(TICKS_PER_SECOND) {
            return;
        }
        struct Man {
            id: EntityId,
            owner: PlayerId,
            def: DefId,
            pos: Vec2,
            radius: Fx,
            horde: crate::defs::Horde,
        }
        let men: Vec<Man> = self
            .entities
            .iter()
            .filter(|e| e.hp > 0 && e.inside.is_none())
            .filter_map(|e| {
                let d = self.rules.def(e.def);
                Some(Man { id: e.id, owner: e.owner?, def: e.def, pos: e.pos, radius: d.radius, horde: d.horde? })
            })
            .collect();
        let alike = |a: &Man, b: &Man| {
            let kin = if a.horde.same { a.def == b.def } else { !b.horde.same };
            a.id != b.id && kin && self.allied(a.owner, b.owner)
        };
        let core: Vec<bool> = men
            .iter()
            .map(|a| {
                let near = |b: &&Man| alike(a, b) && a.pos.distance(b.pos) <= a.horde.radius + a.radius + b.radius;
                men.iter().filter(near).count() as u32 + 1 >= a.horde.count
            })
            .collect();
        let massed: Vec<(EntityId, bool)> = men
            .iter()
            .zip(&core)
            .map(|(a, &one)| {
                let beside = |(b, &c): (&Man, &bool)| c && alike(a, b) && a.pos.distance(b.pos) <= a.horde.rub_off;
                (a.id, one || men.iter().zip(&core).any(beside))
            })
            .collect();
        for (id, massed) in massed {
            self.entities.get_mut(id).unwrap().massed = massed;
        }
    }

    /// Self-healing, every second, up to the maximum: what mends itself or is mended by what is
    /// near it or what it is in, and units from the second rank on. Buildings under construction are left alone.
    fn update_repairs(&mut self) {
        if !self.tick.is_multiple_of(TICKS_PER_SECOND) {
            return;
        }
        let menders: Vec<_> = self
            .entities
            .iter()
            .filter(|e| e.hp > 0 && e.is_complete() && e.inside.is_none() && !e.stunned())
            .filter(|e| e.powered || !self.rules.def(e.def).needs_power)
            .filter_map(|e| Some((e.id, e.owner?, e.pos, self.aura_of(e)?)))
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
            // A container that heals (a tunnel) restores its full hit points over its time:
            // that share of them each second, rounded up.
            let max = self.max_hp(e);
            let healer = e.inside.and_then(|c| self.entities.get(c)).and_then(|c| self.rules.def(c.def).garrison);
            let mend = healer
                .filter(|g| g.heal_ticks > 0)
                .map_or(0, |g| (max.max(0) as u64 * TICKS_PER_SECOND as u64).div_ceil(g.heal_ticks as u64) as i32);
            let seasoned = self.rules.def(e.def).veterancy.filter(|_| self.rank(e) >= 2);
            let seasoned = seasoned.filter(|_| calm(crate::defs::HEAL_CALM_TICKS));
            let d = self.rules.def(e.def);
            let own = if d.regen > 0 && calm(crate::defs::REGEN_CALM_TICKS) {
                (max as i64 * d.regen as i64 / 1000).max(1) as i32
            } else {
                0
            };
            let heal = tended + own + self.mending(e) + seasoned.map_or(0, |v| v.gains.heal) + mend;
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
            let working = self.entities.iter().any(|b| {
                b.order == Order::Construct { site } && b.pos.distance(s.pos) <= self.touch(b.id, site) + SLACK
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
            let whole = self.build_ticks_of(s.def).max(1);
            let done = progress >= whole;
            // From one hit point to all of them, evenly: what is shot off it meanwhile stays off.
            let most = self.max_hp(s);
            let built = |t: u32| (most - crate::defs::HP_SCALE).max(0) as i64 * t.min(whole) as i64 / whole as i64;
            let more = (built(progress) - built(progress - 1)) as i32;
            let s = self.entities.get_mut(site).unwrap();
            s.construction = (!done).then_some(progress);
            if s.hp > 0 {
                s.hp = (s.hp + more).min(most);
            }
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
        let (pos, owner, d, way) = (b.pos, b.owner.unwrap(), self.rules.def(b.def), self.exit_way(b.pos, b.hull));
        if d.fitted {
            for a in d.abilities {
                if let crate::defs::AbilityKind::Fit { what, .. } = a.kind {
                    self.fit(id, owner, what);
                }
            }
        }
        if let Some((rider, count)) = d.payload {
            // As many as its network has room for.
            for _ in 0..count.min(self.garrison_room(owner, id).unwrap_or(0)) {
                let rider = self.spawn_owned(rider, owner, pos);
                self.entities.get_mut(rider).unwrap().inside = Some(id);
                self.stats[owner.0 as usize].units_built += 1;
            }
        }
        let Some(def) = d.comes_with else { return };
        let ud = self.rules.def(def);
        let out = way.scale(front_edge(d) + ud.radius + SLACK);
        let unit = self.spawn_owned(def, owner, self.map.clamp(pos + out));
        self.stats[owner.0 as usize].units_built += 1;
        if ud.collector().is_some()
            && let Some(pile) = self.nearest_pile(pos)
        {
            let u = self.entities.get_mut(unit).unwrap();
            u.home = Some(id);
            u.order = Order::Gather { pile, phase: GatherPhase::ToPile };
        }
    }

    /// Whether another collector is being served where `id` is about to be, so it must wait.
    /// `full` is how long a turn takes: a collector with less than that
    /// left has begun its own. Of several waiting, the lowest id goes first.
    fn dock_taken(&self, id: EntityId, at: EntityId, full: impl Fn(crate::defs::CollectorSpec) -> u32) -> bool {
        self.entities.iter().any(|e| {
            let left = match e.order {
                Order::Gather { pile, phase: GatherPhase::Loading { ticks_left } } if pile == at => ticks_left,
                Order::Gather { phase: GatherPhase::Unloading { depot, ticks_left }, .. } if depot == at => ticks_left,
                _ => return false,
            };
            let begun = self.rules.def(e.def).collector().is_some_and(|c| left < full(c));
            e.id != id && e.hp > 0 && (begun || e.id < id)
        })
    }

    /// Rebuilds the blocked-cell grid when the set of statics (buildings, foundations, piles,
    /// wells) changed since the last build. Units notice through `Route::key`.
    fn refresh_nav(&mut self) {
        let statics: Vec<crate::nav::Obstacle> = self
            .entities
            .iter()
            .map(|e| (e, self.rules.def(e.def)))
            .filter(|(_, d)| !d.is_unit())
            .map(|(e, d)| crate::nav::Obstacle {
                at: e.pos,
                radius: d.radius,
                half: self.walls(e),
                ahead: Vec2::new(Fx::ZERO, Fx::ONE).turned(e.hull),
            })
            .collect();
        let key = statics.iter().fold(0xcbf2_9ce4_8422_2325_u64 ^ self.bridges_key(), |h, o| {
            [o.at.x.0, o.at.y.0, o.radius.0, o.ahead.x.0, o.ahead.y.0]
                .iter()
                .fold(h, |h, &v| (h ^ v as u64).wrapping_mul(0x0000_0100_0000_01b3))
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
            let speed = self.ease(id, dist - contact, speed);
            let p = pos.step_toward(stop, speed);
            self.entities.get_mut(id).unwrap().route = Route::default();
            return (p, p.distance(target) <= contact + SLACK);
        }
        let (def, key) = (e.def, self.grid_of(self.rules.def(e.def)).1);
        let mut planned = e.route.key == key && e.route.target.is_some_and(|t| t.distance(target) <= REPLAN);
        // Everyone goes round vehicles that are parked. They look again when one stands in the leg they
        // are on, but at most twice a second: in a fight something always stops or drives off.
        let drives = steers(self.rules.def(e.def));
        let obstructed = |to: Vec2| drives && self.in_the_way(id, pos, to, LOOKS_AHEAD, Some(stop)).next().is_some();
        let again = self.stuck_for(e) > 0 && self.stuck_for(e).is_multiple_of(30);
        if planned && (again || e.route.round != self.parked_key && (self.tick + id.index).is_multiple_of(15)) {
            planned = !obstructed(e.route.waypoints.last().copied().unwrap_or(stop));
        }
        // Off its line for long enough, it looks for another way altogether.
        if self.stuck_for(e) > 0 && self.stuck_for(e).is_multiple_of(120) {
            planned = false;
        }
        if !planned {
            // `find` fails only when the unit stands deep inside blocked cells; it then walks
            // straight, as before pathfinding, until it is out.
            let reach = contact + SLACK + Fx::ONE;
            let round = obstructed(stop);
            let grid = self.grid_of(self.rules.def(def)).0;
            let found = if straight_is_free(grid, pos, stop) && !round {
                None
            } else if drives {
                self.way_round(id, pos, stop, reach, target)
            } else {
                grid.find(pos, stop, |c| c.distance(target) <= reach)
            };
            let route = match found {
                None => Route::default(),
                Some(mut waypoints) => {
                    let partial = waypoints.last().is_none_or(|&w| w.distance(target) > reach);
                    waypoints.reverse();
                    Route { key, target: Some(target), partial, waypoints, round: self.parked_key }
                }
            };
            // Where the way leads through some all the same, they are asked to drive aside.
            if drives && route.target.is_some() {
                let mut legs = vec![pos];
                legs.extend(route.waypoints.iter().rev());
                let mut ask = Vec::new();
                for l in legs.windows(2) {
                    for p in self.in_the_way(id, l[0], l[1], l[0].distance(l[1]), Some(stop)) {
                        if p.idle && p.owner.is_some_and(|o| !self.hostile(o, e.owner)) {
                            ask.push(p.hull.id);
                        }
                    }
                }
                let wide = footprint(self.rules.def(e.def))[0];
                self.asked.extend(ask.into_iter().map(|p| (p, legs.clone(), wide)));
            }
            self.entities.get_mut(id).unwrap().route = route;
        }
        let radius = self.rules.def(self.entities.get(id).unwrap().def).radius;
        // A turn the unit is already close to counts as taken once the next leg is clear:
        // two units routed through the same turn push each other off it, and neither would
        // ever reach it exactly.
        // The last one before `stop` counts as well, as a building beside it may keep a wide unit
        // off it.
        let route = &self.entities.get(id).unwrap().route;
        let close = |w: Vec2| pos.distance(w) <= radius + SLACK;
        let skip = match route.waypoints[..] {
            [.., next, turn] => {
                close(turn)
                    && straight_is_free(self.grid_of(self.rules.def(def)).0, pos, next)
                    && !(drives && self.in_the_way(id, pos, next, LOOKS_AHEAD, Some(stop)).next().is_some())
            }
            [last] => !route.partial && close(last),
            [] => false,
        };
        if skip {
            self.entities.get_mut(id).unwrap().route.waypoints.pop();
        }
        let (mut far, mut from) = (Fx::ZERO, pos);
        for &w in self.entities.get(id).unwrap().route.waypoints.iter().rev().chain([&stop]) {
            (far, from) = (far + from.distance(w), w);
        }
        let mut left = self.ease(id, far, speed);
        let u = self.entities.get_mut(id).unwrap();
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
    /// Nor does what this one runs over: it drives straight on (`run_over`).
    /// Collectors and aircraft neither steer nor are steered around: collectors keep to their roads
    /// (`lanes.rs`), aircraft fly over.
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
        let runs_over = |b: &Body| d.crusher > b.crushable && self.hostile(e.owner.unwrap(), b.owner);
        let near = || {
            self.bodies[lo..hi].iter().filter(move |b| {
                b.id != id
                    && b.floats == d.floats
                    && !runs_over(b)
                    && (b.pos.y - pos.y).abs() <= reach
                    && b.pos.distance(stop) >= b.radius + radius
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
            if !self.map.contains(to) || self.grid_of(d).0.blocked_at(to) {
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
    pub(crate) fn nav_blocked_at(&self, p: Vec2) -> bool {
        self.nav.blocked_at(p)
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
                let (owner, crushable, floats) = (e.owner, d.crushable, d.floats);
                bodies.push(Body { id: e.id, pos: e.pos, vel: e.vel, radius: d.radius, owner, crushable, floats });
                reach = reach.max(d.radius + self.speed_of(e) * Fx::from_int(STEER_HORIZON));
            }
        }
        bodies.sort_unstable_by_key(|b| (b.pos.x, b.id));
        self.bodies = bodies;
        self.body_reach = reach;
        let mut parked = core::mem::take(&mut self.parked);
        parked.clear();
        parked.extend(self.entities.iter().filter(|e| self.stands(e)).map(|e| {
            let d = self.rules.def(e.def);
            let idle = e.order == Order::Idle && !e.stunned() && matches!(e.deploy, crate::entity::DeployState::Packed);
            Parked { hull: self.hull_at(e, e.pos), owner: e.owner, crushable: d.crushable, floats: d.floats, idle }
        }));
        parked.sort_unstable_by_key(|p| (p.hull.pos.x, p.hull.id));
        self.parked_reach = parked.iter().map(|p| p.hull.half[1].max(p.hull.half[0])).max().unwrap_or(Fx::ZERO);
        self.parked_key = parked.iter().fold(0xcbf2_9ce4_8422_2325, |h, p| {
            let of = [p.hull.pos.x.0 as u64, p.hull.pos.y.0 as u64, p.idle as u64];
            of.into_iter().fold(h, |h, v| (h ^ v).wrapping_mul(0x0000_0100_0000_01b3))
        });
        self.parked = parked;
    }

    /// For how many ticks vehicle `e` has driven and got nowhere.
    fn stuck_for(&self, e: &Entity) -> u32 {
        if e.vel == Vec2::ZERO { 0 } else { self.tick.saturating_sub(e.stuck.1) }
    }

    /// Whether `e` stands and stays where it is when `by` drives into it. It gives way as a last
    /// resort, to a friend that has been stuck for a while, unless it is told to hold its position.
    fn stays(&self, e: &Entity, by: &Entity) -> bool {
        let friends = e.owner.zip(by.owner).is_some_and(|(a, b)| self.allied(a, b));
        let firm = matches!(e.order, Order::Hold { .. }) || e.deploy != DeployState::Packed;
        self.stands(e) && (firm || !friends || self.stuck_for(by) <= 90)
    }

    /// Whether `e` is a vehicle that stands on the ground and isn't about to drive off.
    fn stands(&self, e: &Entity) -> bool {
        let d = self.rules.def(e.def);
        let stays = match e.order {
            Order::Move { .. } | Order::Garrison { .. } | Order::Gather { .. } => false,
            // It stands to fire, not because it has only just been told.
            Order::Attack { .. } | Order::AttackMove { .. } | Order::Avenge { target: Some(_), .. } => e.cooldown > 0,
            _ => true,
        };
        d.is_unit() && d.body.is_some() && !d.flies() && e.hp > 0 && e.inside.is_none() && e.vel == Vec2::ZERO && stays
    }

    /// The parked vehicles that `id`, at most `within` ahead, would drive into on its way straight
    /// from `a` to `b`. Not what it goes for or runs over, nor what stands
    /// where it is going to, `stop`.
    fn in_the_way(
        &self,
        id: EntityId,
        a: Vec2,
        b: Vec2,
        within: Fx,
        stop: Option<Vec2>,
    ) -> impl Iterator<Item = &Parked> {
        let e = self.entities.get(id).unwrap();
        let d = self.rules.def(e.def);
        let half = footprint(d);
        let far = a.distance(b);
        let ahead = if far > Fx::ZERO { (b - a).scale(Fx::ONE / far) } else { Vec2::new(Fx::ONE, Fx::ZERO) };
        let near = far.min(within);
        let end = a + ahead.scale(near);
        // From its middle on, so what stands beside or behind it isn't in the way.
        let reach = (near + half[1]) / Fx::from_int(2);
        let lane = Hull { pos: a + ahead.scale(reach), ahead, half: [half[0], reach], ..self.hull_at(e, a) };
        let there = stop.map(|pos| Hull { pos, half, ..lane });
        let wide = half[0] + half[1] + self.parked_reach * Fx::from_ratio(3, 2);
        let lo = self.parked.partition_point(|p| p.hull.pos.x < a.x.min(end.x) - wide);
        let hi = self.parked.partition_point(|p| p.hull.pos.x <= a.x.max(end.x) + wide);
        let (low, high) = (a.y.min(end.y) - wide, a.y.max(end.y) + wide);
        let (aim, owner, crusher, floats) = (e.order.goes_for(), e.owner, d.crusher, d.floats);
        self.parked[lo..hi].iter().filter(move |p| {
            p.hull.id != id
                && p.floats == floats
                && p.hull.pos.y >= low
                && p.hull.pos.y <= high
                && aim != Some(p.hull.id)
                && !(crusher > p.crushable && owner.is_some_and(|o| self.hostile(o, p.owner)))
                && lane.overlap(&p.hull).is_some()
                && there.is_none_or(|t| t.overlap(&p.hull).is_none())
        })
    }

    /// A way for vehicle `id` from `pos` to `stop` round what is parked. Driving on through a friend
    /// that can make way counts as going four times as far, as in Zero Hour (`examineNeighboringCells`
    /// adds three diagonals a cell), past anyone else as twenty times.
    fn way_round(&self, id: EntityId, pos: Vec2, stop: Vec2, reach: Fx, target: Vec2) -> Option<Vec<Vec2>> {
        let e = self.entities.get(id).unwrap();
        let d = self.rules.def(e.def);
        let grid = self.grid_of(d).0;
        let room = footprint(d)[0] + Fx::from_ratio(3, 4);
        let mut toll = vec![1; (grid.w * grid.h) as usize];
        let (aim, there) = (e.order.goes_for(), Hull { pos: stop, ..self.hull_at(e, stop) });
        for p in &self.parked {
            let hostile = e.owner.is_some_and(|o| self.hostile(o, p.owner));
            if p.hull.id == id
                || p.floats != d.floats
                || aim == Some(p.hull.id)
                || hostile && d.crusher > p.crushable
                || there.overlap(&p.hull).is_some()
            {
                continue;
            }
            let grown = Hull { half: [p.hull.half[0] + room, p.hull.half[1] + room], ..p.hull };
            let far = grown.half[0] + grown.half[1];
            let (low, high) =
                (Vec2::new(grown.pos.x - far, grown.pos.y - far), Vec2::new(grown.pos.x + far, grown.pos.y + far));
            let ((x0, y0), (x1, y1)) = (grid.cell(low), grid.cell(high));
            let cost = if !hostile && p.owner.is_some() && p.idle { 4 } else { 20 };
            for cy in y0..=y1 {
                for cx in x0..=x1 {
                    let to = crate::nav::Grid::centre(cx, cy) - grown.pos;
                    if dot(to, grown.ahead).abs() < grown.half[1] && dot(to, grown.right()).abs() < grown.half[0] {
                        let t = &mut toll[(cy * grid.w + cx) as usize];
                        *t = cost.max(*t);
                    }
                }
            }
        }
        let (w, toll) = (grid.w, &toll);
        let way = grid.search(pos, stop, |c| c.distance(target) <= reach, |c| toll[(c.1 * w + c.0) as usize]);
        way.map(|(way, _)| way)
    }

    /// Those asked to make way drive to the nearest spot clear of the way they stand in and of
    /// whatever else is parked, as Zero Hour's `getMoveAwayFromPath` finds one.
    fn make_way(&mut self) {
        let mut asked = core::mem::take(&mut self.asked);
        asked.sort_by_key(|a| a.0);
        asked.dedup_by_key(|a| a.0);
        let mut taken: Vec<(Vec2, Fx)> = Vec::new();
        for (id, legs, wide) in asked {
            let Some(e) = self.entities.get(id).filter(|e| e.hp > 0 && e.order == Order::Idle) else { continue };
            let (d, pace) = (self.rules.def(e.def), self.speed_of(e));
            if pace == Fx::ZERO {
                continue;
            }
            let [half, long] = footprint(d);
            let clear = |c: Vec2| {
                legs.windows(2).all(|l| off_segment(c, l[0], l[1]) >= wide + long + Fx::ONE)
                    && taken.iter().all(|&(at, r)| c.distance(at) >= r + long)
                    && self.parked.iter().all(|p| {
                        p.hull.id == id || p.floats != d.floats || c.distance(p.hull.pos) >= p.hull.half[1] + half
                    })
            };
            let spot = core::cell::Cell::new(None);
            let found = |c: Vec2| {
                let there = clear(c);
                if there {
                    spot.set(Some(c));
                }
                there
            };
            self.grid_of(d).0.search(e.pos, e.pos, found, |_| 1);
            let Some(target) = spot.get() else { continue };
            taken.push((target, long));
            self.entities.get_mut(id).unwrap().order = Order::Move { target, pace };
        }
    }

    /// Whether unit `id`, now at `p`, is within three of its radii of the spot it walks to and
    /// another unit, on the ground or in the air as it is, already stands on that spot; or further off but
    /// up against those that stand round it. Its move is then done where it is:
    /// pushed off the spot every tick by the unit on it (often one of a later wave sent to the
    /// same place), it would otherwise keep the order, and the AI treats a unit with an order
    /// as busy, for good (measured: three quarters of the units held up 5 s or more on a move).
    fn slot_taken(&self, id: EntityId, p: Vec2, spot: Vec2) -> bool {
        let d = self.rules.def(self.entities.get(id).unwrap().def);
        // At the edge of a crowd round the spot a vehicle comes no nearer.
        let far = p.distance(spot);
        let near = far <= d.radius * Fx::from_int(3)
            || far <= d.radius * Fx::from_int(10)
                && d.body.is_some()
                && steers(d)
                && self.in_the_way(id, p, spot, SLACK, None).next().is_some();
        if d.jet.is_some() || !near {
            return false;
        }
        self.entities.iter().any(|o| {
            let od = self.rules.def(o.def);
            o.id != id
                && od.is_unit()
                && od.flies() == d.flies()
                && od.jet.is_none()
                && o.inside.is_none()
                && o.pos.distance(spot) < od.radius + d.radius
                // Not one that only slows down on its way across.
                && (o.pace.0 == Fx::ZERO || o.pace.1 + 1 < self.tick)
        })
    }

    /// Whether unit `id` has come as near as it can to a spot it can't reach, one that was built on
    /// since it was sent there, say: its move is then done.
    fn no_nearer(&self, id: EntityId) -> bool {
        let e = self.entities.get(id).unwrap();
        // What was built there may keep a wide one off the last of its way.
        let close = |w: Vec2| e.pos.distance(w) <= self.rules.def(e.def).radius + SLACK;
        e.route.partial
            && match e.route.waypoints[..] {
                [] => true,
                [last] => close(last),
                _ => false,
            }
    }

    fn update_unit(&mut self, id: EntityId) {
        let e = self.entities.get(id).unwrap();
        // One with its crew dead stands where it is.
        if e.owner.is_none() {
            return;
        }
        self.next_step(id);
        let e = self.entities.get(id).unwrap();
        if let Order::Sortie { aim, exit, slot, dropped } = e.order {
            self.fly_sortie(id, aim, exit, slot, dropped);
            return;
        }
        if let Order::Orbit { at, aim, slot, until } = e.order {
            self.circle(id, at, aim, slot, until);
            return;
        }
        if let Order::Escort { leader } = e.order {
            self.escort(id, leader);
            return;
        }
        if let Order::Strike { target, at, by } = e.order {
            self.fly_strike(id, target, at, by);
            return;
        }
        let cut_off = self.cut_off(e);
        // Without its link a drone hangs where it is, for anyone to shoot.
        if cut_off && self.rules.def(e.def).flies() {
            let e = self.entities.get_mut(id).unwrap();
            e.route = Route::default();
            e.cooldown = e.cooldown.saturating_sub(1);
            return;
        }
        if !e.stunned() && !self.fly(id) {
            return;
        }
        self.heads_back(id);
        self.unmask(id);
        self.avenge(id);
        let e = self.entities.get(id).unwrap();
        let d = self.rules.def(e.def);
        let (pos, speed, radius, owner, order) = (e.pos, self.speed_of(e), d.radius, e.owner.unwrap(), e.order);
        let deploy = d.deploy.map(|mut dep| {
            // Switched over, it sets up its other gun.
            dep.weapon = d.other.filter(|_| e.switched).unwrap_or(dep.weapon);
            dep.weapon = self.unit_weapon(e, dep.weapon);
            dep
        });
        let state = e.deploy;
        if d.weapon().is_some() || d.deploy.is_some() || e.rigged.is_some() {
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
        if d.guns != [None; 2] {
            self.fire_top_guns(id);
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
        let human = self.is_human(owner);
        // Ranges count from edge to edge (Zero Hour's `FROM_BOUNDINGSPHERE`), but for a charge.
        let from_edge = |mut w: crate::defs::Weapon| {
            if !w.suicidal {
                w.range += radius;
                w.air_range = w.air_range.map(|r| r + radius);
                w.min_range = if w.min_range > Fx::ZERO { w.min_range + radius } else { Fx::ZERO };
                w.clears = w.clears.map(|r| r + radius);
            }
            w
        };
        let deploy = deploy.map(|dep| crate::defs::Deploy { weapon: from_edge(dep.weapon), ..dep });
        if !matches!(order, Order::Cast { .. }) {
            self.entities.get_mut(id).unwrap().busy_until = 0;
        }
        let e = self.entities.get(id).unwrap();
        let attacks = matches!(order, Order::Attack { .. } | Order::AttackMove { engaged: Some(_), .. });
        let speed = self.jet_speeds(e).filter(|_| attacks).map_or(speed, |s| s[0]);
        let armed = d.armed_by.is_none_or(|u| self.player(owner).upgrades.contains(&u)) && (d.drain == 0 || e.powered);
        let weapon =
            self.first_weapon(e).filter(|_| armed && !self.spent(e)).map(|w| from_edge(self.unit_weapon(e, w)));
        // One that only fires set up: on the move it has the gun, with no reach at all.
        let weapon =
            weapon.or(deploy.map(|dep| crate::defs::Weapon { range: NO_REACH, air_range: None, ..dep.weapon }));
        let loaded = self.tick >= e.second_at;
        let (second, leads) = self.second_of(e).unzip();
        let second = second.filter(|_| loaded).map(|w| from_edge(self.unit_weapon(e, w)));
        let weapon = self.pick_weapon(weapon, second, order, owner, pos, leads == Some(true));
        // A deployed unit given anything that moves it packs up first; the order waits. On an
        // attack-move it stays set up while its howitzer has a target, and moves on after.
        let moves = match order {
            Order::Idle | Order::Attack { .. } | Order::Hold { .. } | Order::Avenge { target: Some(_), .. } => false,
            Order::Guard { ward, at, within, .. } => {
                let (post, near) = self.post(ward, at, within, radius);
                let near = near.max(radius * Fx::from_int(3)) + ACQUIRE;
                pos.distance(post) > near
                    && weapon.is_none_or(|w| self.enemy_in_band(owner, pos, w, Fx::ZERO).is_none())
            }
            Order::AttackMove { dest, .. } if dest == pos => false,
            Order::AttackMove { .. } => weapon.is_none_or(|w| self.enemy_in_band(owner, pos, w, Fx::ZERO).is_none()),
            _ => true,
        };
        if deployed && moves {
            self.pack(id);
            return;
        }
        // A turret follows and fires at what it passes, on the way somewhere or to its target.
        let unasked = !self.waits(self.entities.get(id).unwrap());
        if let Some(w) = weapon.filter(|_| d.fires_driving() && unasked) {
            let passing = match order {
                Order::Move { .. } => true,
                Order::Attack { target } | Order::Avenge { target: Some(target), .. } => {
                    !self.in_reach(owner, target, pos, w, Fx::ZERO)
                }
                _ => false,
            };
            if passing && let Some(t) = self.enemy_in_band(owner, pos, w, Fx::ZERO) {
                self.fire_in_passing(id, t, w);
            }
        }
        // A car full of explosives waits for the word, and so does who is in disguise.
        let charged = d.armour != crate::defs::Armour::Infantry
            && weapon.is_some_and(|w| w.suicidal && !(w.rams && w.targets.hits(true)));
        let waits = charged || self.entities.get(id).unwrap().disguise.is_some();
        let (new_pos, new_order) = match order {
            Order::Idle => {
                // Guard: an idle armed unit engages what comes close and then walks back. A
                // deployable one first sets up if an enemy is within its main gun's reach. A
                // deployed one can't close in, so only an enemy already in its band counts:
                // one just beyond it would flip it to attack-move and straight back every tick.
                if let Some(dep) = deploy.filter(|_| !deployed && unasked)
                    && self.enemy_in_band(owner, pos, dep.weapon, unless_human(human, dep.weapon, ACQUIRE)).is_some()
                {
                    self.start_deploy(id, dep.ticks);
                    return;
                }
                let acquire = if deployed || d.floats {
                    Fx::ZERO
                } else {
                    weapon.map_or(ACQUIRE, |w| unless_human(human, w, acquires(w)))
                };
                let weapon = weapon.filter(|_| !waits && unasked);
                match weapon.and_then(|w| self.seek(human.then_some(d), owner, pos, w, acquire, !human)) {
                    Some(t) => (pos, Order::AttackMove { dest: pos, pace: speed, engaged: Some(t) }),
                    None => (pos, Order::Idle),
                }
            }
            Order::Hold { engaged } => {
                if let Some(dep) = deploy.filter(|_| !deployed)
                    && self.enemy_in_band(owner, pos, dep.weapon, Fx::ZERO).is_some()
                {
                    self.start_deploy(id, dep.ticks);
                    return;
                }
                let weapon = weapon.filter(|_| !waits);
                let target = weapon.and_then(|w| {
                    engaged
                        .filter(|&t| self.in_reach(owner, t, pos, w, Fx::ZERO))
                        .or_else(|| self.enemy_in_band(owner, pos, w, Fx::ZERO))
                });
                if let (Some(w), Some(t)) = (weapon, target) {
                    self.engage(id, t, w, Fx::ZERO);
                }
                (pos, Order::Hold { engaged: target })
            }
            Order::Guard { ward, at, within, engaged } => {
                // What it guarded is gone: it guards the place it is at.
                let lost = ward
                    .is_some_and(|w| self.entities.get(w).is_none_or(|e| e.hp <= 0 || self.hostile(owner, e.owner)));
                let (ward, at) = if lost { (None, pos) } else { (ward, at) };
                let (post, near) = self.post(ward, at, within, radius);
                let weapon = weapon.filter(|_| !waits);
                let target = weapon.and_then(|w| {
                    let any = crate::defs::Weapon { min_range: Fx::ZERO, ..w };
                    engaged
                        .filter(|&t| {
                            self.in_reach(owner, t, post, any, GUARD + GUARD_CHASE)
                                || self.in_reach(owner, t, pos, w, Fx::ZERO)
                        })
                        // A guard doesn't spare buildings either.
                        .or_else(|| self.seek(None, owner, pos, w, Fx::ZERO, true))
                        .or_else(|| self.seek(None, owner, post, any, GUARD, true))
                });
                let guard = |engaged| Order::Guard { ward, at, within, engaged };
                match (target, weapon) {
                    (Some(t), Some(w)) if !deployed || self.in_reach(owner, t, pos, w, Fx::ZERO) => {
                        (self.engage(id, t, w, speed), guard(Some(t)))
                    }
                    _ if deployed => (pos, guard(None)),
                    _ => {
                        if let Some(dep) = deploy
                            && self.enemy_in_band(owner, pos, dep.weapon, Fx::ZERO).is_some()
                        {
                            self.start_deploy(id, dep.ticks);
                            return;
                        }
                        // Behind one that stands guard over the same, it is near enough too.
                        let fellow = |p: &Parked| {
                            let o = self.entities.get(p.hull.id).unwrap();
                            matches!(o.order, Order::Guard { ward: w, engaged: None, .. } if w == ward)
                        };
                        let there = match ward {
                            None => self.slot_taken(id, pos, at),
                            Some(_) => {
                                pos.distance(post) <= near + radius * Fx::from_int(6)
                                    && steers(self.rules.def(self.entities.get(id).unwrap().def))
                                    && self.in_the_way(id, pos, post, SLACK, None).any(fellow)
                            }
                        };
                        let p = if there { pos } else { self.approach(id, post, near, speed).0 };
                        (p, guard(None))
                    }
                }
            }
            Order::Move { target, pace } => {
                let (p, arrived) = self.approach(id, target, Fx::ZERO, pace.min(speed));
                (p, if arrived || self.slot_taken(id, p, target) || self.no_nearer(id) { Order::Idle } else { order })
            }
            Order::Construct { site } => match self.entities.get(site).filter(|s| s.construction.is_some()) {
                None => (pos, Order::Idle),
                Some(s) => {
                    let site_pos = s.pos;
                    let (p, _) = self.approach(id, site_pos, self.touch(id, site), speed);
                    (p, order)
                }
            },
            Order::Repair { target } => {
                if self.repairs_at(id, target) {
                    let at = self.entities.get(target).unwrap().pos;
                    let (p, _) = self.approach(id, at, self.touch(id, target), speed);
                    (p, order)
                } else {
                    (pos, Order::Idle)
                }
            }
            Order::Cast { slot, aim } => self.cast_step(id, slot, aim, pos, speed),
            Order::Gather { pile, phase } => self.gather_step(id, pile, phase, pos, speed, owner),
            // A target that slips back into stealth (no detector, no recent shot) is lost; one
            // that only walks into the fog is still chased.
            Order::Avenge { post, target: None } => {
                let (p, arrived) = self.approach(id, post, Fx::ZERO, speed);
                (p, if arrived || self.slot_taken(id, p, post) { Order::Idle } else { order })
            }
            Order::Attack { target } | Order::Avenge { target: Some(target), .. } => match (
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
                        Some(dep) if !deployed && reach < Fx::ZERO && gap < dep.weapon.min_range => (pos, order),
                        // Deployed but the target left the howitzer's band: pack up to follow.
                        Some(_) if deployed && !in_band(w, gap, flying) => {
                            self.pack(id);
                            return;
                        }
                        _ => (self.engage(id, target, w, speed), order),
                    }
                }
                // Unarmed itself, it takes those inside near enough.
                (_, Some((tpos, tdef, _))) if let Some(reach) = self.reach_inside(id, target) => {
                    let near = self.rules.def(tdef).radius + reach - SLACK;
                    (self.approach(id, tpos, near, speed).0, order)
                }
                _ => match order {
                    Order::Avenge { post, .. } => (pos, Order::Avenge { post, target: None }),
                    _ => (pos, Order::Idle),
                },
            },
            Order::AttackMove { dest, pace, engaged } => match weapon {
                None => (pos, Order::Idle),
                Some(w) => {
                    let sd = d;
                    // Keep the current target while it lives, stays visible and within
                    // acquisition range (a leash: a guard isn't dragged across the map, nor
                    // into the fog); else look around.
                    // Between land and water nobody closes in.
                    let margin = if d.floats { Fx::ZERO } else { unless_human(human, w, acquires(w)) };
                    let target = engaged
                        .filter(|&t| {
                            self.live_enemy(owner, t).is_some_and(|e| {
                                let d = self.rules.def(e.def);
                                let margin = if d.floats { Fx::ZERO } else { margin };
                                self.sees(owner, e)
                                    && !(human && self.terrain_blocks(sd, pos, d, e.pos, w.shell.is_some()))
                                    && w.range_vs(self.aloft(e))
                                        .is_some_and(|r| e.pos.distance(pos) - d.radius <= r + margin)
                            })
                        })
                        .or_else(|| self.seek(human.then_some(sd), owner, pos, w, margin, !human));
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
                            let done = arrived || self.slot_taken(id, p, dest) || self.no_nearer(id);
                            (p, if done { Order::Idle } else { Order::AttackMove { dest, pace, engaged: None } })
                        }
                    }
                }
            },
            // Walk to the container's edge and get in, if there is still room; else stop.
            Order::Garrison { container } => match self.entities.get(container) {
                Some(c) if self.enterable(owner, container, id) => {
                    // At the wall of a long house, wherever that is.
                    let (cpos, cr) = (c.pos, self.rules.def(c.def).radius);
                    let contact = if c.body.is_some() { self.touch(id, container) } else { cr + radius };
                    let (p, arrived) = self.approach(id, cpos, contact, speed);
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
            Order::Sortie { .. } | Order::Orbit { .. } | Order::Escort { .. } | Order::Strike { .. } => {
                unreachable!("flown by fly_sortie, circle and their like")
            }
        };
        // The computer drives at whoever it can run over, firing as it goes (Zero Hour's
        // `AICrushesInfantry`).
        let new_pos = match new_order.target().and_then(|t| self.entities.get(t)) {
            Some(t)
                if new_pos == pos
                    && attacks
                    && d.fires_driving()
                    && !d.wary
                    && self.is_ai(owner)
                    && self.runs_over(self.entities.get(id).unwrap(), t) =>
            {
                let at = t.pos;
                self.approach(id, at, Fx::ZERO, speed).0
            }
            _ => new_pos,
        };
        let new_pos =
            if d.jet.is_some() { self.bank(id, new_pos - pos, speed, new_order == Order::Idle) } else { new_pos };
        let e = self.entities.get_mut(id).unwrap();
        e.pos = self.map.clamp(new_pos);
        // A route belongs to one goal; a new order or gather phase plans its own.
        if new_order != order {
            e.route = Route::default();
        }
        e.order = new_order;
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
        let human = self.is_human(owner);
        let near = |w| self.enemy_in_band(owner, pos, w, unless_human(human, w, ACQUIRE));
        if second_leads {
            let target = match order {
                o if o.target().is_some() => o.target(),
                _ => near(a).or_else(|| near(b)),
            };
            let hard = target.and_then(|t| self.entities.get(t)).is_some_and(|t| {
                let d = self.rules.def(t.def);
                d.armour != crate::defs::Armour::Infantry && b.harms_at(d, self.aloft(t))
            });
            return Some(if hard { b } else { a });
        }
        let use_second = match order {
            Order::Attack { target } | Order::Avenge { target: Some(target), .. } => {
                self.entities.get(target).is_some_and(|t| {
                    let (d, aloft) = (self.rules.def(t.def), self.aloft(t));
                    !a.harms_at(d, aloft) && b.harms_at(d, aloft)
                })
            }
            _ => near(a).is_none() && near(b).is_some(),
        };
        Some(if use_second { b } else { a })
    }

    /// Whether `e`, a vehicle with someone at the wheel, runs over `t` where it meets it: an enemy on
    /// the ground, a man or another vehicle, not too tough for its weight, unless he is on his way
    /// into that vehicle or up to it with a trick of his own.
    pub(crate) fn runs_over(&self, e: &Entity, t: &Entity) -> bool {
        let (d, td) = (self.rules.def(e.def), self.rules.def(t.def));
        d.crusher > td.crushable
            && d.floats == td.floats
            && td.is_unit()
            && !td.flies()
            && t.hp > 0
            && t.inside.is_none()
            && e.owner.is_some_and(|o| self.hostile(o, t.owner))
            && !(matches!(t.order, Order::Garrison { .. } | Order::Cast { .. }) && t.order.goes_for() == Some(e.id))
    }

    /// Fires `w` at `target` in passing, its way unchanged.
    fn fire_in_passing(&mut self, id: EntityId, target: EntityId, w: crate::defs::Weapon) {
        let route = core::mem::take(&mut self.entities.get_mut(id).unwrap().route);
        self.engage(id, target, w, Fx::ZERO);
        let e = self.entities.get_mut(id).unwrap();
        e.route = route;
        e.passing = Some((target, self.tick));
    }

    /// The guns on top of `id` fire at what is in their reach, whatever it does itself.
    fn fire_top_guns(&mut self, id: EntityId) {
        let tick = self.tick;
        let e = self.entities.get(id).unwrap();
        let (d, Some(owner)) = (self.rules.def(e.def), e.owner.filter(|_| e.gun_at <= tick)) else { return };
        for gun in d.guns.into_iter().flatten() {
            let mut w = self.bettered(e, gun, true);
            w.range += d.radius;
            let told = self.told(id, w);
            let Some(t) = told.or_else(|| self.enemy_in_band(owner, e.pos, w, Fx::ZERO)) else { continue };
            let victim = self.entities.get(t).unwrap();
            let damage = w.damage_on(self.resists_of(victim), self.aloft(victim));
            self.shots.push((id, owner, t, damage, false));
            let e = self.entities.get_mut(id).unwrap();
            e.gun_at = tick + e.shot(w, tick);
            return;
        }
    }

    /// The trap in `id`, if there is one, goes off: under `victim`, an enemy about to get in or take
    /// it, or without one as `id` is destroyed. Whether it did.
    pub(crate) fn spring_trap(&mut self, id: EntityId, victim: Option<EntityId>) -> bool {
        let e = self.entities.get(id).unwrap();
        let Some((owner, mut blast)) = e.trap else { return false };
        let mut at = (e.pos, self.rules.def(e.def).radius);
        if let Some(v) = victim {
            let v = self.entities.get(v).unwrap();
            if !self.hostile(owner, v.owner) {
                return false;
            }
            at = (v.pos, Fx::ZERO);
        }
        // It hangs on the wall: what is destroyed takes that with it.
        blast.radius += at.1;
        blast.outer = blast.outer.map(|o| crate::defs::Outer { radius: o.radius + at.1, ..o });
        let (source, lands) = (ShellSource::Blast { def: e.def }, self.tick + 1);
        self.entities.get_mut(id).unwrap().trap = None;
        let (on, launch) = (None, None);
        self.blasts.push(PendingBlast { shooter: POWER_SOURCE, owner, source, at: at.0, lands, blast, on, launch });
        true
    }

    /// `unit` gets in: it takes the container's position, and a neutral building becomes its
    /// player's. One with a trap in it goes off instead.
    fn enter(&mut self, unit: EntityId, container: EntityId) {
        if self.spring_trap(container, Some(unit)) {
            self.entities.get_mut(unit).unwrap().order = Order::Idle;
            return;
        }
        let (cpos, owner) = (self.entities.get(container).unwrap().pos, self.entities.get(unit).unwrap().owner);
        let e = self.entities.get_mut(unit).unwrap();
        e.inside = Some(container);
        e.busy_until = 0;
        e.carrier = None;
        e.pos = cpos;
        e.order = Order::Idle;
        e.steps.clear();
        e.home = None;
        e.route = Route::default();
        let c = self.entities.get_mut(container).unwrap();
        if c.owner.is_none() {
            c.owner = owner;
        }
        self.events.push(Event::Garrisoned { player: owner.unwrap(), unit, container, at: cpos });
    }

    /// A unit inside a container that lets its garrison fire shoots out from the container's
    /// edge: at the nearest visible enemy within its weapon's range,
    /// measured from that edge. It never moves.
    fn fire_from_inside(&mut self, id: EntityId, container: EntityId) {
        let Some(c) = self.entities.get(container) else { return };
        let cdef = self.rules.def(c.def);
        if c.stunned() || !cdef.garrison.is_some_and(|g| g.fires) {
            return;
        }
        let e = self.entities.get(id).unwrap();
        let Some(base) = self.rules.def(e.def).weapon() else { return };
        let mut w = self.unit_weapon(e, base);
        // Fired from the edge.
        w.range += cdef.radius;
        w.air_range = w.air_range.map(|r| r + cdef.radius);
        let owner = e.owner.unwrap();
        let cpos = c.pos;
        let ready = e.cooldown == 0;
        if let Some(t) = self.told(container, w).or_else(|| self.enemy_in_band(owner, cpos, w, Fx::ZERO)) {
            self.engage(id, t, w, Fx::ZERO);
            // Shots from inside give a hidden vehicle away.
            let hides = cdef.stealth || self.entities.get(container).is_some_and(|c| c.disguise.is_some());
            if hides && ready && self.entities.get(id).is_some_and(|e| e.cooldown > 0) {
                let until = Some(self.tick + STEALTH_REVEAL_TICKS);
                let c = self.entities.get_mut(container).unwrap();
                (c.revealed_until, c.disguise) = (until, None);
            }
        }
    }

    /// The gun building `e` has of its own; a lab's is part of one of its plans.
    pub(crate) fn building_gun(&self, e: &Entity) -> Option<crate::defs::Weapon> {
        let d = self.rules.def(e.def);
        d.weapon().or(d.other.filter(|_| self.plan_at(e) == Some(crate::defs::Plan::Bombardment)))
    }

    /// A finished, powered base defence fires at the nearest enemy it sees in its band, from
    /// its edge: range counts from its footprint, as a garrison's does. It never moves.
    fn update_defense(&mut self, id: EntityId) {
        let e = self.entities.get_mut(id).unwrap();
        e.cooldown = e.cooldown.saturating_sub(1);
        let e = self.entities.get(id).unwrap();
        let d = self.rules.def(e.def);
        let Some(owner) = e.owner.filter(|_| e.is_complete() && e.powered && !e.stunned()) else { return };
        let gun = self.building_gun(e);
        let (standing, men) = self.crew(e).unwrap_or((1, 1));
        if standing == 0 {
            return;
        }
        for mut w in gun.into_iter().chain(d.second) {
            w.range += d.radius;
            w.air_range = w.air_range.map(|r| r + d.radius);
            (w.damage, w.air_damage) = (w.damage * standing / men, w.air_damage.map(|a| a * standing / men));
            // It finishes turning onto one target before it looks at another.
            let on = e.laying.filter(|&t| self.in_reach(owner, t, e.pos, w, Fx::ZERO));
            let all = d.razes || !self.is_human(owner);
            let next = || self.seek(None, owner, e.pos, w, Fx::ZERO, all);
            if let Some(t) = self.told(id, w).or(on).or_else(next) {
                self.engage(id, t, w, Fx::ZERO);
                if d.assist.is_some() {
                    self.at_work(id, t);
                }
                return;
            }
        }
        if let Some(mut w) = d.assist {
            w.range += d.radius;
            if let Some(t) = self.call_for_help(id, w) {
                self.engage(id, t, w, Fx::ZERO);
            }
        }
    }

    fn start_deploy(&mut self, id: EntityId, ticks: u32) {
        let e = self.entities.get_mut(id).unwrap();
        e.deploy = if ticks == 0 { DeployState::Deployed } else { DeployState::Deploying(ticks) };
        e.route = Route::default();
    }

    fn pack(&mut self, id: EntityId) {
        let tick = self.tick;
        let e = self.entities.get_mut(id).unwrap();
        let d = self.rules.def(e.def);
        // Its gun goes back to the front first (Zero Hour's `TurretsMustCenterBeforePacking`).
        if let Some(t) = d.turret.filter(|_| e.turret != Angle(0)) {
            e.turret = e.turret.toward(Angle(0), Angle(t.rate.0 / 2));
            e.laid = tick;
            return;
        }
        let ticks = d.deploy.map_or(0, |d| d.ticks);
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

    /// Whether enemy `t` lives, can be seen and hurt, and is within `w`'s reach of `pos`, or up
    /// to `extra` beyond it.
    pub(crate) fn in_reach(&self, owner: PlayerId, t: EntityId, pos: Vec2, w: crate::defs::Weapon, extra: Fx) -> bool {
        self.live_enemy(owner, t).is_some_and(|e| {
            let (d, aloft) = (self.rules.def(e.def), self.aloft(e));
            let gap = (e.pos.distance(pos) - self.girth(e, pos)).max(Fx::ZERO);
            e.inside.is_none()
                && self.sees(owner, e)
                && w.harms_at(d, aloft)
                && gap >= w.min_range
                && w.range_vs(aloft).is_some_and(|r| gap <= if d.floats { r } else { r + extra })
        })
    }

    /// Where who guards `ward`, else the spot `at`, stands (`Order::Guard`), and how near.
    fn post(&self, ward: Option<EntityId>, at: Vec2, within: Fx, radius: Fx) -> (Vec2, Fx) {
        ward.and_then(|w| self.entities.get(w))
            .map_or((at, Fx::ZERO), |w| (w.pos, self.rules.def(w.def).radius + radius + within))
    }

    /// The visible enemy whose edge is nearest `pos`, in the band weapon `w` can fire at: of a
    /// domain it targets (ground or air), no closer than its shell's minimum range and no
    /// further than its range against that domain plus `extra` (the acquisition margin). Who
    /// fights comes before buildings that don't (`World::harmless`), which a person's units leave
    /// alone altogether; ties go to the lower entity id.
    pub(crate) fn enemy_in_band(
        &self,
        owner: PlayerId,
        pos: Vec2,
        w: crate::defs::Weapon,
        extra: Fx,
    ) -> Option<EntityId> {
        self.seek(None, owner, pos, w, extra, !self.is_human(owner))
    }

    /// The same, `harmless` buildings among them or not, and only what `shooter` has in view.
    pub(crate) fn seek(
        &self,
        shooter: Option<&crate::defs::Def>,
        owner: PlayerId,
        pos: Vec2,
        w: crate::defs::Weapon,
        extra: Fx,
        harmless: bool,
    ) -> Option<EntityId> {
        let near = w.min_range;
        let mut best: Option<(bool, Fx, EntityId)> = None;
        for e in self.entities.iter() {
            if !self.hostile(owner, e.owner) || e.hp <= 0 || e.inside.is_some() {
                continue;
            }
            let d = self.rules.def(e.def);
            let aloft = self.aloft(e);
            let Some(range) = w.range_vs(aloft) else { continue };
            // Nobody goes looking for a boat they can't swim out to.
            let reach = if d.floats { range } else { range + extra };
            // Cheap box test first: almost every entity is far away, and `distance` is a sqrt.
            let girth = self.girth(e, pos);
            let far = reach + girth;
            if (e.pos.x - pos.x).abs() > far || (e.pos.y - pos.y).abs() > far {
                continue;
            }
            let gap = (e.pos.distance(pos) - girth).max(Fx::ZERO);
            if gap > reach || gap < near || !w.harms_at(d, aloft) || !self.sees(owner, e) {
                continue;
            }
            // Nothing to jam on a fibre.
            if w.kind.subdues() && e.sent.as_ref().is_some_and(|s| s.wired) {
                continue;
            }
            // One for each is enough.
            if w.rams && self.rammed(e.id, w) {
                continue;
            }
            // What already doesn't work can wait.
            let idle = w.kind.subdues() && e.stunned();
            let plain = self.harmless(e);
            if plain && !harmless {
                continue;
            }
            let key = (idle || plain, gap, e.id);
            if best.is_none_or(|b| key < b)
                && !shooter.is_some_and(|sd| self.terrain_blocks(sd, pos, d, e.pos, w.shell.is_some()))
            {
                best = Some(key);
            }
        }
        best.map(|(_, _, id)| id)
    }

    /// Moves unit `id` into range of `target` and fires when the weapon is ready. Returns the
    /// unit's new position. A deployed unit can't move: out of range it just waits. A shell
    /// weapon holds fire at a target inside its minimum range.
    pub(crate) fn engage(&mut self, id: EntityId, target: EntityId, w: crate::defs::Weapon, speed: Fx) -> Vec2 {
        let t = self.entities.get(target).unwrap();
        let (tpos, tdef) = (t.pos, self.rules.def(t.def));
        let e = self.entities.get(id).unwrap();
        let (tr, flying) = (self.girth(t, e.pos), self.aloft(t));
        let (pos, ready, owner, deployed) =
            (e.pos, e.cooldown == 0, e.owner.unwrap(), e.deploy == DeployState::Deployed);
        // Whoever holds the building is got at from nearer.
        let clears = w.clears.filter(|_| self.holed_up(target).is_some());
        let w = crate::defs::Weapon { range: clears.unwrap_or(w.range), ..w };
        let Some(range) = w.range_vs(flying) else { return pos };
        // A turret comes round while its vehicle is still on its way, unless it has something to
        // fire at in passing (`fire_in_passing`).
        let gap = pos.distance(tpos) - tr;
        let busy = gap > range && self.entities.get(id).unwrap().passing.is_some_and(|(_, at)| at == self.tick);
        let laid = !busy && self.lay(id, tpos);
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
        // What is sent needs somebody to see where it goes, and its operator the link.
        if w.sends.is_some() {
            let e = self.entities.get(id).unwrap();
            if !self.sees(owner, self.entities.get(target).unwrap()) {
                return if deployed || inside { pos } else { self.approach(id, tpos, tr, speed).0 };
            }
            let most = w.clip.map_or(1, |c| c.shots) as usize;
            if self.cut_off(e) || self.sent_by(id) >= most {
                return pos;
            }
        }
        // A plane fires at what is ahead of it. Past its target it flies on until there is room
        // to turn, then comes round for another pass.
        let e = self.entities.get(id).unwrap();
        if e.flight.is_some() {
            let to = tpos - pos;
            if gap >= w.min_range && e.vel.x * to.x + e.vel.y * to.y <= Fx::ZERO {
                return self.approach(id, tpos, Fx::ZERO, speed).0;
            }
        }
        self.entities.get_mut(id).unwrap().route = Route::default();
        let laid = laid || self.face(id, tpos) || w.suicidal;
        self.entities.get_mut(id).unwrap().laying = (!laid).then_some(target);
        if !ready || !laid || !in_band(w, gap, flying) {
            return pos;
        }
        let tick = self.tick;
        if w.aim_ticks > 0 {
            let e = self.entities.get_mut(id).unwrap();
            match e.aim {
                Some((t, at)) if t == target && at > tick => return pos,
                Some((t, at)) if t == target && at == tick => e.aim = None,
                _ => {
                    e.aim = Some((target, tick + w.aim_ticks));
                    return pos;
                }
            }
        }
        let e = self.entities.get(id).unwrap();
        let (stealthy, leads) = (self.stealthy(e), self.second_of(e).is_some_and(|s| s.1));
        let e = self.entities.get_mut(id).unwrap();
        e.cooldown = e.shot(w, tick);
        if let (true, Some(clip), 0) = (leads, w.clip, e.clip_spent) {
            // Its magazine is empty: the gun takes over at once.
            (e.second_at, e.cooldown) = (tick + clip.reload_ticks, w.cooldown_ticks);
        }
        // At a marked target everyone fires faster.
        let lit = self.entities.get(target).unwrap().status_percent(StatusKind::Marked) as u32;
        let e = self.entities.get_mut(id).unwrap();
        e.cooldown = (e.cooldown * 100 / lit.max(1)).max(1);
        // Firing gives a stealth unit away for a while; pointing something out doesn't.
        if stealthy && w.mark.is_none() {
            e.revealed_until = Some(tick + STEALTH_REVEAL_TICKS);
        }
        if w.suicidal {
            // The charge goes off with the unit: its blast, set off as it is swept away.
            self.entities.get_mut(id).unwrap().hp = 0;
            self.stats[owner.0 as usize].units_lost += 1;
            if w.rams {
                let damage = w.damage_on(self.resists_of(self.entities.get(target).unwrap()), flying);
                self.shots.push((id, owner, target, damage, false));
            }
            return pos;
        }
        if clears.is_some()
            && let Some(man) = self.holed_up(target)
        {
            let all = self.entities.get(man).unwrap().hp;
            self.shots.push((id, owner, man, all, false));
            return pos;
        }
        if let Some(def) = w.sends {
            // Whoever it passed for, now they know.
            self.entities.get_mut(id).unwrap().disguise = None;
            self.send(id, owner, def, target, w);
            return pos;
        }
        let touch = match (w.mark, w.kind) {
            (Some(mark), _) => Some(Touch::Mark(mark)),
            (_, k) if k.subdues() => Some(Touch::Subdue(w.damage_to(tdef), id, owner)),
            _ => None,
        };
        if let Some(touch) = touch {
            self.touches.push((target, touch));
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
        if w.shell.is_none() && w.speed.is_none() && w.is_missile() && self.intercepted(owner, tpos, false) {
            return pos;
        }
        // A bolt meets them where it hits (`land_bolts`).
        if flying && w.speed.is_none() && w.is_missile() && self.evades(target, id) {
            self.events.push(Event::Intercepted { by: target, from: tpos, at: tpos });
            return pos;
        }
        let busts = self.busts(self.entities.get(id).unwrap(), w.kind).filter(|_| tdef.is_building());
        if let Some((damage, kind)) = busts.filter(|_| w.shell.is_some()) {
            self.touches.push((target, Touch::Bust(id, owner, damage, kind)));
        }
        let infantry = tdef.armour == crate::defs::Armour::Infantry;
        let scatter = if infantry { w.scatter + w.scatter_infantry } else { w.scatter };
        let strays = scatter > Fx::ZERO && !flying;
        let spot = if strays { self.stray(id, tpos, scatter) } else { tpos };
        match w.shell {
            None => {
                let (def, hit) = (self.entities.get(id).unwrap().def, (!strays).then_some(target));
                if let Some(speed) = w.speed {
                    let lands = tick + w.bolt_ticks(speed, pos.distance(spot));
                    self.bolts.push(Bolt {
                        shooter: id,
                        owner,
                        def,
                        target: hit,
                        weapon: w,
                        busts,
                        from: pos,
                        at: spot,
                        fired: tick,
                        lands,
                    });
                    self.events.push(Event::Loosed { shooter: id, def, target: hit, from: pos, at: spot, lands });
                    return pos;
                }
                if strays {
                    // Where the shot goes, to be drawn; its blast does the harm.
                    let (victim, target_def) = {
                        let t = self.entities.get(target).unwrap();
                        (t.owner, t.def)
                    };
                    self.events.push(Event::Hit {
                        shooter: id,
                        target,
                        at: spot,
                        damage: 0,
                        killed: false,
                        splash: false,
                        target_def,
                        by: owner,
                        victim,
                    });
                }
                self.strike(id, owner, def, hit, w, spot, busts, false);
            }
            Some(s) => {
                let flight = w.shell_ticks(s, pos.distance(spot));
                let lands = self.tick + flight;
                let source = ShellSource::Gun { def: self.entities.get(id).unwrap().def, deployed };
                self.shells.push(ShellInFlight {
                    shooter: id,
                    owner,
                    from: pos,
                    at: spot,
                    fired: self.tick,
                    lands,
                    damage: w.damage,
                    radius: s.radius,
                    kind: w.kind,
                    outer: w.outer,
                    spares: w.spares,
                    residue: s.residue,
                    neutron: w.neutron,
                    missile: w.is_missile(),
                    source,
                });
                self.events.push(Event::Fired { shooter: id, from: pos, at: spot, lands, source });
            }
        }
        pos
    }

    /// Turns the turret of `id` toward `to`, if it has one that works now, and says whether the
    /// gun needs no more turning. A plane's points ahead, and those inside something fire out of
    /// it whichever way it stands.
    pub(crate) fn lay(&mut self, id: EntityId, to: Vec2) -> bool {
        let tick = self.tick;
        let e = self.entities.get_mut(id).unwrap();
        let d = self.rules.def(e.def);
        if e.inside.is_some() || e.flight.is_some() || (d.turret.is_none() && !d.is_unit()) {
            return true;
        }
        let Some(t) = d.turret.filter(|_| d.deploy.is_none() || e.deploy == DeployState::Deployed) else {
            return false;
        };
        let want = (to - e.pos).bearing().minus(e.hull);
        e.turret = e.turret.toward(want, t.rate);
        e.laid = tick;
        e.turret.off(want).abs() <= d.within.0 as i32
    }

    /// Turns `id`, which stands, toward `to` if it has no turret, and says whether it faces it.
    pub(crate) fn face(&mut self, id: EntityId, to: Vec2) -> bool {
        let e = self.entities.get_mut(id).unwrap();
        let d = self.rules.def(e.def);
        if d.turret.is_some() {
            return false;
        }
        let want = (to - e.pos).bearing();
        // Within what it may be off by it fires, and turns on while it does.
        e.hull = e.hull.toward(want, d.turns);
        e.hull.off(want).abs() <= d.within.0 as i32
    }

    /// Unit `id`, which stood at `before`, has had its tick: it turns the way it went, and a
    /// turret long without a target goes back to the front. Nothing waits for a vehicle to come
    /// round before it drives, so on the move it does so three times as fast as standing, or it
    /// would slide sideways for too long.
    fn turn(&mut self, id: EntityId, before: Vec2) {
        let tick = self.tick;
        let Some(e) = self.entities.get_mut(id) else { return };
        let d = self.rules.def(e.def);
        let went = e.pos - before;
        // A drone fires as it circles.
        let aims = d.turret.is_none() && e.laying.is_some();
        if went != Vec2::ZERO && e.inside.is_none() && !aims {
            let step =
                if d.jet.is_some() || d.is_support_jet() { i16::MAX as u16 } else { d.turns.0.saturating_mul(3) };
            e.hull = e.hull.toward(went.bearing(), Angle(step));
        }
        if let Some(t) = d.turret.filter(|t| e.turret.0 != 0 && e.laid + t.rests < tick) {
            e.turret = e.turret.toward(Angle(0), Angle(t.rate.0 / 2));
        }
    }

    /// What `shooter`, a `def` of `owner`'s, fired with `w` goes off at `at`: on `target`, which
    /// stands there, or on the ground. `flown`: it was fired on an earlier tick.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn strike(
        &mut self,
        shooter: EntityId,
        owner: PlayerId,
        def: DefId,
        target: Option<EntityId>,
        w: crate::defs::Weapon,
        at: Vec2,
        busts: Option<(i32, crate::defs::DamageKind)>,
        flown: bool,
    ) {
        let hit = target.and_then(|t| self.entities.get(t)).map(|t| (t.id, self.rules.def(t.def), self.aloft(t)));
        let flying = hit.is_some_and(|(.., aloft)| aloft);
        if let Some((target, tdef, _)) = hit {
            if w.jolt > 0 {
                self.touches.push((target, Touch::Jolt(owner, w.jolt)));
            }
            if let Some((damage, kind)) = busts {
                self.touches.push((target, Touch::Bust(shooter, owner, damage, kind)));
            }
            let resists = self.resists_of(self.entities.get(target).unwrap());
            self.shots.push((shooter, owner, target, w.damage_on(resists, flying), flown));
            if let Some(c) = tdef.crew {
                self.crew_hits.push((target, crate::defs::resisted(w.damage, w.kind, c.resists).min(c.hp)));
            }
        }
        if w.jolt > 0 && w.jolt_radius > Fx::ZERO {
            let near = self.entities.iter().filter(|e| {
                let r = self.rules.def(e.def).radius;
                Some(e.id) != target
                    && self.hostile(owner, e.owner)
                    && e.inside.is_none()
                    && self.aloft(e) == flying
                    && e.pos.distance(at) - r <= w.jolt_radius
            });
            let near: Vec<_> = near.map(|e| (e.id, Touch::Jolt(owner, w.jolt))).collect();
            self.touches.extend(near);
        }
        if let Some(r) = w.residue.filter(|_| !flying) {
            self.clouds.push(Cloud {
                owner,
                at,
                radius: r.radius,
                damage: r.damage,
                kind: r.kind,
                from: self.tick,
                until: self.tick + r.ticks,
            });
        }
        if w.splash > Fx::ZERO || w.outer.is_some() {
            self.burst(shooter, owner, Some(def), at, w.burst(), [Some(shooter), target]);
        }
        if w.neutron > Fx::ZERO {
            self.neutron_blast(shooter, owner, at, w.neutron, false);
        }
    }

    /// Tank shells and rockets follow their targets, and those due this tick hit them. One whose
    /// target is gone, or out of reach inside something, goes off where that last was.
    fn land_bolts(&mut self) {
        let tick = self.tick;
        let mut bolts = core::mem::take(&mut self.bolts);
        for b in &mut bolts {
            let live = b.target.and_then(|t| self.entities.get(t)).filter(|t| t.hp > 0 && t.inside.is_none());
            b.target = live.map(|t| t.id);
            b.at = live.map_or(b.at, |t| t.pos);
        }
        let (due, flying): (Vec<_>, Vec<_>) = bolts.into_iter().partition(|b| b.lands <= tick);
        self.bolts = flying;
        for b in due {
            if b.weapon.is_missile() && self.intercepted(b.owner, b.at, false) {
                continue;
            }
            if let Some(by) = b.target.filter(|&t| b.weapon.is_missile() && self.evades(t, b.shooter)) {
                self.events.push(Event::Intercepted { by, from: b.at, at: b.at });
                continue;
            }
            self.events.push(Event::Struck { def: b.def, target: b.target, at: b.at });
            self.strike(b.shooter, b.owner, b.def, b.target, b.weapon, b.at, b.busts, true);
        }
    }

    /// Where a shot of `id`'s at `at` goes that may be up to `r` off: any distance and any
    /// direction are as likely, so most fall close. Drawn from the tick and the unit, not from
    /// the match's own numbers, so the order in which units fire makes no difference.
    fn stray(&self, id: EntityId, at: Vec2, r: Fx) -> Vec2 {
        let mut rng = Pcg32::new((self.tick as u64) << 32 | id.index as u64, id.generation as u64);
        let off = Fx(r.0 * rng.below(1_001) as i64 / 1_000);
        loop {
            let (x, y) = (rng.below(2_001) as i64 - 1_000, rng.below(2_001) as i64 - 1_000);
            if (10_000..=1_000_000).contains(&(x * x + y * y)) {
                let to = Vec2::new(Fx::from_ratio(x, 1_000), Fx::from_ratio(y, 1_000));
                return self.map.clamp(at + to.scale(off / to.length()));
            }
        }
    }

    /// `burst` goes off at `at` for `owner`, set off by `shooter`, a `def`: every live ground
    /// unit and building whose edge it reaches takes its damage against its armour, but for
    /// `except`, neutrals, those of its own side it spares, and what is inside
    /// something (the building or vehicle shields it). The damage joins this tick's direct
    /// shots, so it applies together with them.
    pub(crate) fn burst(
        &mut self,
        shooter: EntityId,
        owner: PlayerId,
        def: Option<DefId>,
        at: Vec2,
        burst: crate::defs::Burst,
        except: [Option<EntityId>; 2],
    ) {
        use crate::defs::Spares;
        for e in self.entities.iter() {
            if e.hp <= 0 || e.inside.is_some() || except.contains(&Some(e.id)) || self.aloft(e) {
                continue;
            }
            let Some(whose) = e.owner else { continue };
            let spared = match burst.spares {
                Spares::Nobody => false,
                Spares::Kin => Some(e.def) == def,
                Spares::Side => true,
            };
            if spared && !self.hostile(owner, Some(whose)) {
                continue;
            }
            let d = self.rules.def(e.def);
            let gap = e.pos.distance(at) - self.girth(e, at);
            if let Some(c) = d.crew
                && let Some(damage) = burst.damage_to(c.resists, gap)
            {
                // Everyone there takes it, each no more than he can.
                self.crew_hits.push((e.id, damage.min(c.hp) * c.men));
            }
            if let Some(damage) = burst.damage_to(self.resists_of(e), gap) {
                self.shots.push((shooter, owner, e.id, damage, true));
            }
        }
    }

    /// The first of those who hold `building` against all comers, if any do: a house or a
    /// bunker, not a network's tunnels, nor what is its owner's own (Zero Hour's palace is
    /// proof against it).
    pub(crate) fn holed_up(&self, building: EntityId) -> Option<EntityId> {
        let d = self.rules.def(self.entities.get(building)?.def);
        if !matches!(d.role(), Some(BuildingRole::Civilian | BuildingRole::Bunker | BuildingRole::Defense)) {
            return None;
        }
        self.occupants(building).into_iter().find(|&u| self.entities.get(u).is_some_and(|u| u.hp > 0))
    }

    /// Shells due this tick land.
    fn land_shells(&mut self) {
        let tick = self.tick;
        let (due, flying): (Vec<_>, Vec<_>) =
            core::mem::take(&mut self.shells).into_iter().partition(|s| s.lands <= tick);
        self.shells = flying;
        for s in due {
            if s.missile && self.intercepted(s.owner, s.at, false) {
                continue;
            }
            if let Some(r) = s.residue {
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
            self.burst(s.shooter, s.owner, s.source.def(), s.at, s.burst(), [Some(s.shooter), None]);
            if s.neutron > Fx::ZERO {
                self.neutron_blast(s.shooter, s.owner, s.at, s.neutron, false);
            }
        }
    }

    /// Whether an enemy of `owner` with a point defence near `at` shoots down their missile
    /// about to hit there; its lasers then recharge. Jamming does nothing to one that is `wired`.
    pub(crate) fn intercepted(&mut self, owner: PlayerId, at: Vec2, wired: bool) -> bool {
        let tick = self.tick;
        let guard = self.entities.iter().find_map(|e| {
            let g = self.rules.def(e.def).guard.filter(|g| !(wired && g.jams))?;
            let able = e.hp > 0 && e.inside.is_none() && !e.stunned();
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
            for e in self.entities.iter() {
                let d = self.rules.def(e.def);
                let near = self.hostile(owner, e.owner) && e.hp > 0 && e.inside.is_none() && !self.aloft(e);
                if !near || e.pos.distance(b.pos) - d.radius > a.radius {
                    continue;
                }
                let damage = crate::defs::resisted(a.damage, a.kind, self.resists_of(e));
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
        let scale = crate::defs::HP_SCALE;
        let rate = |building: bool| scale * if building { 100 } else { 50 };
        for (id, touch) in core::mem::take(&mut self.touches) {
            if let Touch::Jolt(owner, ticks) = touch {
                if self.entities.get(id).is_some_and(|e| e.hp > 0) {
                    self.pulse(id, owner, ticks);
                }
                continue;
            }
            if let Touch::Unman = touch {
                if self.entities.get(id).is_some_and(|e| e.hp > 0 && e.owner.is_some()) {
                    self.hand_over(id, None);
                }
                continue;
            }
            if let Touch::Bust(shooter, owner, damage, kind) = touch {
                if self.entities.get(id).is_some_and(|e| self.hostile(owner, e.owner)) {
                    let inside = self.occupants(id);
                    self.evacuate(id);
                    // It hurts with the next tick's shots.
                    for u in inside {
                        let damage =
                            crate::defs::resisted(damage, kind, self.resists_of(self.entities.get(u).unwrap()));
                        self.shots.push((shooter, owner, u, damage, true));
                    }
                }
                continue;
            }
            if let Touch::Subdue(amount, by, owner) = touch
                && self.jammed(id, amount, by, owner)
            {
                continue;
            }
            let Some(e) = self.entities.get(id).filter(|e| e.hp > 0) else { continue };
            let (max, building) = (self.max_hp(e), self.rules.def(e.def).is_building());
            let cap = if building { max.saturating_add(200 * scale) } else { max.saturating_mul(2) };
            let e = self.entities.get_mut(id).unwrap();
            match touch {
                Touch::Mark(mark) => e.add_status(mark, tick),
                Touch::Jolt(..) | Touch::Unman | Touch::Bust(..) => unreachable!("done above"),
                Touch::Subdue(amount, ..) => {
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

    /// Every second, each active cloud damages every ground unit and building within its radius (aircraft and units inside something are untouched, as
    /// with shells). Clouds past their end are dropped.
    fn poison_clouds(&mut self) {
        let tick = self.tick;
        self.clouds.retain(|c| c.until > tick);
        if !tick.is_multiple_of(TICKS_PER_SECOND) {
            return;
        }
        for c in self.clouds.iter().filter(|c| c.from <= tick) {
            for e in self.entities.iter() {
                if e.owner.is_none() || e.hp <= 0 || e.inside.is_some() {
                    continue;
                }
                let d = self.rules.def(e.def);
                if self.aloft(e) || e.pos.distance(c.at) - d.radius > c.radius {
                    continue;
                }
                let damage = crate::defs::resisted(c.damage, c.kind, self.resists_of(e));
                if damage > 0 {
                    self.shots.push((POWER_SOURCE, c.owner, e.id, damage, true));
                }
            }
        }
    }

    /// Area powers due this tick take effect (`defs::Field`).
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
                if f.emp && self.hostile(owner, e.owner) && (!d.is_support_jet() || e.sent.is_some()) {
                    self.pulse(id, owner, f.ticks);
                    continue;
                }
                if self.aloft(e) {
                    continue;
                }
                let vehicle = d.is_unit() && d.armour != crate::defs::Armour::Infantry;
                if self.hostile(owner, e.owner) {
                    if d.is_unit() && (vehicle || !f.vehicles) {
                        let e = self.entities.get_mut(id).unwrap();
                        for s in f.enemies.into_iter().filter_map(status) {
                            e.add_status(s, tick);
                        }
                    }
                } else if e.owner == Some(owner) && !d.is_support_jet() && (vehicle || !f.vehicles) {
                    if d.is_unit() {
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
            let hostile = f.emp || f.enemies.iter().any(Option::is_some);
            self.events.push(Event::FieldLanded { player: owner, slot: p.slot, at: p.at, radius: f.radius, hostile });
        }
    }

    /// Unit `id` gains `ranks` veterancy ranks, as far as rank 3: its experience rises to the
    /// new rank's threshold.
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
    /// it, in proportion (Zero Hour's `PRESERVE_RATIO`).
    pub(crate) fn raise_hp(&mut self, id: EntityId, old: i32) {
        let e = self.entities.get(id).unwrap();
        let max = self.max_hp(e);
        let e = self.entities.get_mut(id).unwrap();
        if e.hp > 0 {
            e.hp = (e.hp as i64 * max as i64 / old.max(1) as i64) as i32;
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

    /// Blasts due this tick go off (`burst`); a lingering cloud starts where one has one.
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
            // Whoever set a charge had better be gone.
            self.burst(p.shooter, p.owner, p.source.def(), p.at, b.burst(), [None, None]);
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
    /// so it can't be used to scout, unless it is `blind`.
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
        if matches!(power.kind, PowerKind::Volley { origin: crate::defs::Origin::Water, .. })
            && self.torpedo_run(player, at).is_none()
        {
            return Err(Reject::InvalidTarget);
        }
        match power.kind {
            PowerKind::Field(field) => {
                let lands = self.tick + field.delay_ticks;
                self.fields.push(PendingField { owner: player, slot, at, lands, field });
            }
            PowerKind::Ambush { def, count } => {
                let r = self.rules.def(def).radius;
                let flies = self.rules.def(def).flies();
                // The point has to be open ground (walkable, no water, cliff or bridge deck within a
                // unit's radius); the others stand as near as they can.
                if !flies && (!self.map.walkable(at) || self.map.terrain_within(at, r)) {
                    return Err(Reject::InvalidTarget);
                }
                let spread = r * Fx::from_int(2);
                let spots: Vec<Vec2> =
                    (0..count).map(|k| if k == 0 { at } else { self.map.clamp(at + around(k - 1, spread)) }).collect();
                for pos in spots {
                    let pos = if !flies { self.nav.free_point(pos) } else { pos };
                    let id = self.spawn_owned(def, player, pos);
                    let def = self.entities.get(id).unwrap().def;
                    self.stats[player.0 as usize].units_built += 1;
                    self.events.push(Event::Produced { player, def, at: pos });
                }
            }
            PowerKind::Shelling { .. }
            | PowerKind::Volley { .. }
            | PowerKind::Flyby { .. }
            | PowerKind::Beam { .. }
            | PowerKind::Gunship { .. }
            | PowerKind::CashHack { .. }
            | PowerKind::Raise { .. }
            | PowerKind::Scramble { .. } => self.call(player, slot, &power, at)?,
        }
        let next = self.tick + power.cooldown_ticks;
        self.players[player.0 as usize].power_ready[slot as usize] = Some(next);
        if let Some((site, _)) = self.power_site(player, &power)
            && self.entity(site).unwrap().launch_at.is_some()
        {
            self.entities.get_mut(site).unwrap().launch_at = Some(next);
        }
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

    /// A jet's pass: straight at full speed to its aim point, where it lets go of its load, then
    /// on to the exit, where it leaves the map without counting as lost.
    fn fly_sortie(&mut self, id: EntityId, aim: Vec2, exit: Vec2, slot: u8, dropped: bool) {
        let e = self.entities.get(id).unwrap();
        let (pos, owner, speed) = (e.pos, e.owner.unwrap(), self.speed_of(e));
        if !dropped {
            let next = pos.step_toward(aim, speed);
            self.entities.get_mut(id).unwrap().pos = next;
            if next == aim {
                if slot == crate::outfit::SUPPLIES {
                    self.drop_supplies(owner, aim);
                }
                let kind = self.power_in(owner, slot).map(|p| p.kind);
                if let Some(kind @ PowerKind::Flyby { .. }) = kind {
                    self.let_go(owner, slot, aim, exit, kind);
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

    /// Whether `id`, on its way, `runs_over` `other`.
    fn rolls_over(&self, id: EntityId, other: EntityId) -> bool {
        let (Some(e), Some(o)) = (self.entities.get(id), self.entities.get(other)) else { return false };
        e.vel != Vec2::ZERO && self.runs_over(e, o)
    }

    /// Vehicles kill the enemies they drive over: whoever stands under the hull (`Def::hull`), ahead
    /// of its middle. Of a crowd it takes one after the other. Another vehicle goes once the hull is over
    /// its middle, or halfway from there to its front or back.
    ///
    /// src: Zero Hour's `SquishCollide`, and `PhysicsBehavior`'s three points of a vehicle: the one
    /// on top has to be moving towards them, and they are dead whatever their hit points.
    fn run_over(&mut self) {
        const MOB: u32 = 8;
        // A soldier counts as this wide, so that he has to be under it, not beside it.
        let man_wide = Fx::from_ratio(1, 4);
        let (mut heavy, mut men) = (Vec::new(), Vec::new());
        for e in self.entities.iter().filter(|e| e.hp > 0 && e.inside.is_none()) {
            let d = self.rules.def(e.def);
            if d.crusher > 0 && d.is_unit() && !d.flies() && e.vel != Vec2::ZERO {
                heavy.push(e.id);
            }
            if d.is_unit() && !d.flies() {
                men.push((e.id, e.pos));
                if d.armour != crate::defs::Armour::Infantry {
                    let off = e.hull.ahead().scale(d.hull[0] / Fx::from_int(2));
                    men.extend([(e.id, e.pos + off), (e.id, e.pos - off)]);
                }
            }
        }
        for id in heavy {
            let e = self.entities.get(id).unwrap();
            let [length, width] = self.rules.def(e.def).hull;
            let hull = Hull { half: [width + man_wide, length + man_wide], ..self.hull_at(e, e.pos) };
            let long = hull.half[0] + hull.half[1];
            let mut under_it = None;
            for &(man, spot) in &men {
                let to = spot - e.pos;
                if man == id
                    || under_it == Some(man)
                    || to.x.abs() > long
                    || to.y.abs() > long
                    || dot(to, e.vel) <= Fx::ZERO
                {
                    continue;
                }
                let m = self.entities.get(man).unwrap();
                let crowd = self.rules.def(m.def).crowd;
                // A crowd fills more ground than a man.
                let room = if crowd > 0 { footprint(self.rules.def(m.def))[0] } else { Fx::ZERO };
                let under = dot(to, hull.right()).abs() <= hull.half[0] + room
                    && dot(to, hull.ahead).abs() <= hull.half[1] + room;
                if !under || !self.runs_over(e, m) || crowd > 0 && !self.tick.is_multiple_of(MOB) {
                    continue;
                }
                let max = self.max_hp(m);
                // Twice over, so that nothing that softens a hit saves him.
                let damage = if crowd > 0 { max / crowd as i32 } else { max.saturating_mul(2) };
                self.shots.push((id, e.owner.unwrap(), man, damage, true));
                self.events.push(Event::RunOver { by: id, man, at: m.pos });
                // Once is enough, whatever else of it is under the hull.
                under_it = Some(man);
            }
        }
    }

    /// Applies this tick's shots together, so every unit alive at the start of the tick fires
    /// and the outcome does not depend on entity order: two units that shoot each other both
    /// land their hit. `killed` is reported once, by the shot that took the target to zero.
    fn resolve_shots(&mut self) {
        for (shooter, by, target, damage, splash) in core::mem::take(&mut self.shots) {
            let Some(t) = self.entities.get(target) else { continue };
            let held = t.owner.is_some_and(|o| self.plans(o)[1]) && crate::outfit::drilled(self.rules.def(t.def));
            let damage = if held { (damage as i64 * crate::defs::PLAN_TAKEN / 100) as i32 } else { damage };
            let tick = self.tick;
            let t = self.entities.get_mut(target).unwrap();
            let was_alive = t.hp > 0;
            t.hp -= damage;
            if damage > 0 {
                t.last_hit = Some(tick);
                self.call_avengers(target, shooter);
            }
            let t = self.entities.get(target).unwrap();
            let killed = was_alive && t.hp <= 0;
            // What a weapon has sent is no unit: nobody has built, lost or beaten one.
            let counts = t.sent.is_none();
            let at = t.pos;
            let rank = rank_for(self.rules.def(t.def).veterancy, t.experience);
            let (victim, def, finished) = (t.owner, t.def, t.is_complete());
            let hostile = self.hostile(by, victim);
            if let Some(v) = victim
                && hostile
                && damage > 0
                && self.entities.get(shooter).is_some_and(|s| self.rules.def(s.def).stealth)
            {
                self.players[v.0 as usize].hit_by_stealth = true;
            }
            self.events.push(Event::Hit { shooter, target, at, damage, killed, splash, target_def: def, by, victim });
            if killed && counts {
                // What it does to its own side earns nothing.
                self.stats[by.0 as usize].kills += hostile as u32;
                if let Some(v) = victim {
                    let s = &mut self.stats[v.0 as usize];
                    if self.rules.def(def).is_unit() { s.units_lost += 1 } else { s.buildings_lost += 1 }
                }
                // Nobody learns anything from a building site.
                if hostile && finished {
                    self.gain_experience(shooter, self.rules.def(def).experience[rank as usize]);
                }
                if let Some(v) = victim.filter(|_| finished && hostile) {
                    self.reward(by, v, def, rank, at);
                }
            }
        }
    }

    /// The shooter of a kill (if it still stands: a shell's gun may be gone) gains `xp`. A rank reached raises its maximum hit points and
    /// its current ones in proportion.
    pub(crate) fn gain_experience(&mut self, shooter: EntityId, xp: u32) {
        let Some(e) = self.entities.get(shooter) else { return };
        let Some(v) = self.rules.def(e.def).veterancy else { return };
        let (before, owner, at) = (self.rank(e), e.owner, e.pos);
        let old = self.max_hp(e);
        let xp = xp * self.learning(self.entities.get(shooter).unwrap()) / 100;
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
        owner: PlayerId,
    ) -> (Vec2, Order) {
        let spec = self.rules.def(self.entities.get(id).unwrap().def).collector().unwrap();
        let live_pile = |w: &World, p: EntityId| w.entities.get(p).filter(|e| e.resource > 0).map(|e| e.pos);
        let live_depot = |w: &World, d: EntityId| {
            w.entities.get(d).filter(|e| e.owner == Some(owner) && e.is_complete()).map(|e| e.pos)
        };
        // Whoever is at a dock drives right up to it.
        let docked = match phase {
            GatherPhase::Loading { .. } => {
                Some((live_pile(self, pile).and_then(|at| self.find_depot(owner, at)), false))
            }
            GatherPhase::Unloading { depot, .. } => Some((Some(depot), true)),
            _ => None,
        };
        let pos = docked.map_or(pos, |(depot, home)| self.roll_up(id, depot, pile, home, speed));
        match phase {
            GatherPhase::ToPile => {
                let (pile, ppos) = match live_pile(self, pile) {
                    Some(info) => (pile, info),
                    None => match self.nearest_pile(pos) {
                        Some(next) => (next, live_pile(self, next).unwrap()),
                        None => return (pos, Order::Idle),
                    },
                };
                let lane = self.find_depot(owner, ppos).and_then(|depot| self.haul(id, depot, pile, false, speed));
                let (p, arrived) = match lane {
                    Some(there) => there,
                    None => self.approach(id, ppos, self.touch(id, pile), speed),
                };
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
                // The nearest supply center, so a newer one closer to the pile takes over from the
                // one the collector was trained at.
                let depot = self.find_depot(owner, pos);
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
                Some(dpos) => {
                    let (p, arrived) = match self.haul(id, depot, pile, true, speed) {
                        Some(there) => there,
                        None => self.approach(id, dpos, self.touch(id, depot), speed),
                    };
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
                let bonus = self.bonus_load(self.entities.get(id).unwrap());
                let u = self.entities.get_mut(id).unwrap();
                let cargo = core::mem::take(&mut u.cargo);
                let cargo = if cargo > 0 { cargo + bonus } else { 0 };
                self.players[owner.0 as usize].credits += cargo;
                self.stats[owner.0 as usize].earned += cargo;
                self.events.push(Event::Delivered { player: owner, depot, credits: cargo });
                (pos, Order::Gather { pile, phase: GatherPhase::ToPile })
            }
        }
    }

    /// How far apart the middles of `id` and `target` are when the one drives up to the other head-on
    /// and touches it: at a building's corner that is further than at its side. Never less than
    /// their circles allow.
    fn touch(&self, id: EntityId, target: EntityId) -> Fx {
        let (Some(e), Some(t)) = (self.entities.get(id), self.entities.get(target)) else { return Fx::ZERO };
        self.touch_at(e.def, t.pos, e.pos, target)
    }

    /// `touch` for a `def` that comes to `target`, standing at `at`, from `from`.
    pub(crate) fn touch_at(&self, def: DefId, at: Vec2, from: Vec2, target: EntityId) -> Fx {
        let Some(t) = self.entities.get(target) else { return Fx::ZERO };
        let id = target;
        let (d, td) = (self.rules.def(def), self.rules.def(t.def));
        let circles = d.radius + td.radius;
        let to = at - from;
        let far = to.length();
        if d.flies() || td.is_unit() || far < Fx::ONE {
            return circles;
        }
        // A boat comes as near as the water does.
        if d.floats {
            return circles + crate::sea::SHORE;
        }
        let ahead = to.scale(Fx::ONE / far);
        let hull = |pos, ahead, half| Hull { id, pos, ahead, half, layer: 0, course: Course::Fixed, step: Fx::ZERO };
        let (mine, wall) = (hull(from, ahead, footprint(d)), hull(at, t.hull.ahead(), self.walls(t)));
        // Apart along any one of these is apart.
        let along = [ahead, wall.right(), wall.ahead].into_iter().filter_map(|n| {
            let slope = dot(ahead, n).abs();
            (slope > Fx::from_ratio(1, 10)).then(|| (mine.reach(n) + wall.reach(n)) / slope)
        });
        circles.max(along.min().unwrap_or(circles))
    }

    /// Eases vehicles, aircraft and infantry out of each other and out of buildings, by the boxes
    /// they are drawn in (`footprint`), which reach further than the circles `separate_units`
    /// keeps apart. It takes some ticks, so nothing jumps:
    ///
    /// - Two hulls that overlap move apart the shortest way, each half of it.
    /// - Infantry gets out of a vehicle's way, which doesn't budge.
    /// - An enemy a vehicle can run over isn't moved out of its way.
    /// - A collector on its way gives way to other vehicles to the side alone, to the right of what
    ///   comes straight at it, and never stops or turns back, or a narrow place would stop it for
    ///   good. Other collectors get out of the way of one on its road (`lanes.rs`).
    /// - One at a pile or a depot, whether its turn or waiting for it, moves along the edge.
    /// - A vehicle that stands in a building moves out of it, on its way only to the side. A move
    ///   that was to end there is over.
    ///
    /// What a unit attacks, enters or uses an ability on doesn't push it away, or it might never
    /// get near enough. Support planes fly above all this. Everything moves by where all stood
    /// before, so the order makes no difference.
    fn part_hulls(&mut self) {
        let mut hulls: Vec<Hull> = Vec::new();
        let mut walls: Vec<Hull> = Vec::new();
        for e in self.entities.iter() {
            let d = self.rules.def(e.def);
            if e.hp <= 0 || e.inside.is_some() || e.flight.is_some_and(|f| !f.aloft()) || d.is_support_jet() {
                continue;
            }
            let mut hull = Hull {
                id: e.id,
                pos: e.pos,
                ahead: e.hull.ahead(),
                half: self.walls(e),
                layer: 0,
                course: Course::Fixed,
                step: Fx::ZERO,
            };
            if !d.is_unit() {
                walls.push(hull);
                continue;
            }
            hull.course = match e.order {
                Order::Gather { pile, phase } => {
                    let dock = match phase {
                        GatherPhase::Loading { .. } => Some(pile),
                        GatherPhase::Unloading { depot, .. } => Some(depot),
                        _ => None,
                    };
                    match dock.and_then(|at| self.entities.get(at)) {
                        Some(at) => Course::Docked(at.pos, self.touch(e.id, at.id)),
                        None => Course::Passing,
                    }
                }
                Order::Idle => Course::Free,
                _ if d.collector().is_some() => Course::Passing,
                _ => Course::Free,
            };
            // The EU's collector flies above the vehicles and below the rest.
            hull.layer = match d.flies() {
                false if d.floats => 3,
                false => 0,
                true if d.collector().is_some() => 1,
                true => 2,
            };
            // Infantry jumps aside faster than it walks.
            let haste = if d.body.is_none() { Fx::from_int(2) } else { Fx::from_ratio(3, 5) };
            hull.step = (d.speed() * haste).max(Fx::from_ratio(1, 20));
            hulls.push(hull);
        }
        hulls.sort_unstable_by_key(|h| (h.pos.x, h.id));
        walls.sort_unstable_by_key(|h| (h.pos.x, h.id));
        let longest = |all: &[Hull]| all.iter().map(|h| h.half[0].max(h.half[1])).max().unwrap_or(Fx::ZERO);
        // A box reaches at most one and a half times its longer side's half (its corner).
        let corner = Fx::from_ratio(3, 2);
        let reach = longest(&hulls) * corner * Fx::from_int(2) + PASSING;
        let wall_reach = (longest(&hulls) + longest(&walls)) * corner;
        let on_foot: Vec<bool> =
            hulls.iter().map(|h| self.rules.def(self.entities.get(h.id).unwrap().def).body.is_none()).collect();
        let after: Vec<Option<EntityId>> =
            hulls.iter().map(|h| self.entities.get(h.id).unwrap().order.goes_for()).collect();
        let stays = |k: usize, l: usize| {
            self.stays(self.entities.get(hulls[k].id).unwrap(), self.entities.get(hulls[l].id).unwrap())
        };
        // Collectors: whether they drive on a road.
        let drives: Vec<Option<bool>> = hulls
            .iter()
            .map(|h| {
                let collects = self.rules.def(self.entities.get(h.id).unwrap().def).collector().is_some();
                collects.then(|| self.road_of(h.id).is_some())
            })
            .collect();
        // An enemy isn't moved out of the way of what is about to run it over (`run_over`).
        let under = |k: usize, l: usize| self.rolls_over(hulls[k].id, hulls[l].id);
        let mut moves = vec![Vec2::ZERO; hulls.len()];
        let mut against = vec![false; hulls.len()];
        for i in 0..hulls.len() {
            let a = hulls[i];
            for (j, &b) in hulls.iter().enumerate().skip(i + 1) {
                if b.pos.x - a.pos.x > reach {
                    break;
                }
                // Infantry among itself is `separate_units`' alone.
                if a.layer != b.layer
                    || (b.pos.y - a.pos.y).abs() > reach
                    || on_foot[i] && on_foot[j] && (drives[i].is_none() || drives[j].is_none())
                {
                    continue;
                }
                if after[i] == Some(b.id) || after[j] == Some(a.id) || under(i, j) || under(j, i) {
                    continue;
                }
                let apart = a.overlap(&b);
                let share = |k: usize, l: usize| match (on_foot[k], on_foot[l]) {
                    (true, false) => Fx::ONE,
                    (false, true) => Fx::ZERO,
                    // One that stands isn't shoved along.
                    _ if stays(k, l) != stays(l, k) => Fx::from_int(stays(l, k) as i64),
                    _ => Fx::from_ratio(1, 2),
                };
                for (k, l, away) in [(i, j, apart.map(|v| Vec2::ZERO - v)), (j, i, apart)] {
                    let push = match hulls[k].course {
                        // Their road and `bump` keep those driving on one apart; the others get out of
                        // their way, and each other's.
                        _ if drives[k] == Some(true) && drives[l].is_some() => Vec2::ZERO,
                        _ if drives[k] == Some(false) && drives[l] == Some(true) => away.unwrap_or(Vec2::ZERO),
                        _ if drives[k] == Some(false) && drives[l] == Some(false) => {
                            away.map_or(Vec2::ZERO, |v| v.scale(Fx::from_ratio(1, 2)))
                        }
                        Course::Passing if !on_foot[l] => hulls[k].sidestep(&hulls[l]),
                        _ => away.map_or(Vec2::ZERO, |v| v.scale(share(k, l))),
                    };
                    against[k] |= push != Vec2::ZERO && stays(l, k) && !stays(k, l);
                    moves[k] = moves[k] + push;
                }
            }
        }
        for (k, h) in hulls.iter().enumerate() {
            let mut now = *h;
            // On its way it is turned aside but not held up, or a narrow place would stop it for good.
            let went = self.entities.get(h.id).unwrap().vel;
            let aside = |by: Vec2| {
                if went == Vec2::ZERO || by == Vec2::ZERO {
                    return by;
                }
                let on = went.scale(Fx::ONE / went.length().max(Fx::from_ratio(1, 100)));
                by - on.scale(dot(by, on).min(Fx::ZERO))
            };
            if on_foot[k] {
                moves[k] = aside(moves[k]);
            }
            if moves[k] != Vec2::ZERO {
                // It gets no further into one that stays than it has just driven.
                let step = if against[k] { h.step.max(went.length() * Fx::from_ratio(5, 4)) } else { h.step };
                let mut to = h.pos + Vec2::ZERO.step_toward(moves[k], step);
                if let Course::Docked(at, edge) = h.course {
                    let off = to - at;
                    let dist = off.length();
                    let near = dist.max(edge).min(edge + h.half[1] * Fx::from_int(2));
                    if dist > Fx::ZERO {
                        to = at + off.scale(near / dist);
                    }
                }
                let to = self.map.clamp(to);
                let grid = self.grid_of(self.rules.def(self.entities.get(h.id).unwrap().def)).0;
                if h.layer == 1 || h.layer == 2 || !grid.blocked_at(to) || grid.blocked_at(h.pos) {
                    now.pos = to;
                }
            }
            let mut out = Vec2::ZERO;
            let mut pressing: Vec<Hull> = Vec::new();
            if h.layer == 0 && !on_foot[k] {
                let first = walls.partition_point(|w| w.pos.x < now.pos.x - wall_reach);
                for w in walls[first..].iter().take_while(|w| w.pos.x <= now.pos.x + wall_reach) {
                    if (w.pos.y - now.pos.y).abs() <= wall_reach
                        && after[k] != Some(w.id)
                        && let Some(v) = w.overlap(&now)
                    {
                        out = out + v;
                        pressing.push(*w);
                    }
                }
            }
            out = aside(out);
            if out != Vec2::ZERO {
                let to = self.map.clamp(now.pos + Vec2::ZERO.step_toward(out, h.step));
                // Not out of one building into the next, or into a yard with no way out.
                if !self.nav_blocked_at(to) || self.nav_blocked_at(now.pos) {
                    now.pos = to;
                }
            }
            // Wedged between buildings it turns where it stands, to lie along the gap.
            if pressing.len() > 1 {
                let deep = |ahead| {
                    let turned = Hull { ahead, ..now };
                    let each = pressing.iter().filter_map(|w| w.overlap(&turned)).map(|v| v.length());
                    each.fold(Fx::ZERO, |sum, d| sum + d)
                };
                let e = self.entities.get(h.id).unwrap();
                let ways = (0..16).map(|n| Angle(n * 4_096)).map(|a| (deep(a.ahead()), e.hull.off(a).abs(), a.0));
                let (least, _, way) = ways.min().unwrap();
                if e.vel == Vec2::ZERO && least + Fx::from_ratio(1, 4) < deep(h.ahead) {
                    let turns = self.rules.def(e.def).turns;
                    let e = self.entities.get_mut(h.id).unwrap();
                    e.hull = e.hull.toward(Angle(way), turns);
                }
            }
            if now.pos == h.pos {
                continue;
            }
            let near = h.half[1] * Fx::from_int(2);
            let e = self.entities.get_mut(h.id).unwrap();
            e.pos = now.pos;
            let over = match e.order {
                Order::Move { target: to, .. } | Order::AttackMove { dest: to, engaged: None, .. } => {
                    to.distance(now.pos) <= near
                }
                _ => false,
            };
            if out != Vec2::ZERO && over {
                e.order = Order::Idle;
            }
        }
    }

    /// Half the width and half the length of the box `e` fills on the ground.
    pub fn walls(&self, e: &Entity) -> [Fx; 2] {
        e.body.unwrap_or_else(|| footprint(self.rules.def(e.def)))
    }

    /// How far `e` reaches from its middle toward `from`: its radius, or to the wall of a building
    /// of the map's own, which may be much longer than wide.
    pub(crate) fn girth(&self, e: &Entity, from: Vec2) -> Fx {
        let r = self.rules.def(e.def).radius;
        let Some(half) = e.body else { return r };
        let (to, ahead) = (from - e.pos, e.hull.ahead());
        let far = to.length();
        let (along, across) = (dot(to, ahead).abs(), dot(to, Vec2::new(ahead.y, Fx::ZERO - ahead.x)).abs());
        // Where the way there crosses the wall, by whichever side it comes to first.
        let to_wall = [(half[0], across), (half[1], along)]
            .into_iter()
            .filter(|&(_, part)| part > Fx::from_ratio(1, 16))
            .map(|(half, part)| far * half / part)
            .min();
        to_wall.map_or(r, |w| w.max(r))
    }

    /// The hull of `e` if it stood at `pos`.
    pub(crate) fn hull_at(&self, e: &Entity, pos: Vec2) -> Hull {
        let half = self.walls(e);
        Hull { id: e.id, pos, ahead: e.hull.ahead(), half, layer: 0, course: Course::Fixed, step: Fx::ZERO }
    }

    /// Pushes overlapping units apart and out of structures. Pairwise in index order.
    ///
    /// Collectors are exempt from unit-unit pushing (`part_hulls` has them step aside): they
    /// shuttle the same narrow lanes between a pile and a depot in both directions, and two of
    /// them meeting head-on in a gap between buildings would otherwise block each other for good.
    /// Aircraft push only each other and never against structures: they fly over them. Support
    /// planes fly above other aircraft. Nor is what a vehicle on its way runs over pushed out from
    /// under it.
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
            .filter(|&i| {
                let d = self.rules.def(self.entities.get(units[i]).unwrap().def);
                d.collector().is_none() && !d.is_support_jet()
            })
            .collect();
        let mut pos: Vec<Vec2> = pushed.iter().map(|&i| self.entities.get(units[i]).unwrap().pos).collect();
        let rad: Vec<Fx> =
            pushed.iter().map(|&i| self.rules.def(self.entities.get(units[i]).unwrap().def).radius).collect();
        let layer = |&i: &usize| {
            let d = self.rules.def(self.entities.get(units[i]).unwrap().def);
            (d.flies(), d.floats)
        };
        let air: Vec<(bool, bool)> = pushed.iter().map(layer).collect();
        let stays = |i: usize, j: usize| {
            let of = |i: usize| self.entities.get(units[pushed[i]]).unwrap();
            self.stays(of(i), of(j))
        };
        let under = |i: usize, j: usize| self.rolls_over(units[pushed[i]], units[pushed[j]]);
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
                if dist >= min || under(i, j) || under(j, i) {
                    continue;
                }
                let dir = if dist == Fx::ZERO { Vec2::new(Fx::ONE, Fx::ZERO) } else { delta.scale(Fx::ONE / dist) };
                // Those that stay are kept out of by their hulls (`part_hulls`), so what fits past does.
                if stays(i, j) != stays(j, i) {
                    continue;
                }
                let push = dir.scale((min - dist) / Fx::from_int(2));
                pos[i] = self.map.clamp(pos[i] - push);
                pos[j] = self.map.clamp(pos[j] + push);
            }
        }
        for (k, &i) in pushed.iter().enumerate() {
            // Nobody pushes a boat ashore.
            let sea = self.sea.as_ref().filter(|_| air[k].1);
            if !sea.is_some_and(|s| s.blocked_at(pos[k])) {
                self.entities.get_mut(units[i]).unwrap().pos = pos[k];
            }
        }
        for &u in &units {
            let e = self.entities.get(u).unwrap();
            if self.rules.def(e.def).flies() || self.rules.def(e.def).floats {
                continue;
            }
            let r = self.rules.def(e.def).radius;
            let mut pos = e.pos;
            // Between two of them a wide unit squeezes through: routes are planned for units of
            // `CLEARANCE`, and one pushed back from both sides would stand in the gap for good,
            // and all behind it.
            let touches = |&&(spos, srad): &&(Vec2, Fx)| {
                let (delta, reach) = (e.pos - spos, srad + r);
                delta.x.abs() < reach && delta.y.abs() < reach && delta.length() < reach
            };
            let pinched = statics.iter().filter(touches).nth(1).is_some();
            let r = if pinched { r.min(Fx::from_int(crate::nav::CLEARANCE)) } else { r };
            for &(spos, srad) in &statics {
                let delta = pos - spos;
                let reach = srad + r;
                if delta.x.abs() >= reach || delta.y.abs() >= reach {
                    continue;
                }
                let dist = delta.length();
                if dist < reach {
                    let dir = if dist == Fx::ZERO { Vec2::new(Fx::ONE, Fx::ZERO) } else { delta.scale(Fx::ONE / dist) };
                    pos = spos + dir.scale(reach);
                }
            }
            self.entities.get_mut(u).unwrap().pos = self.map.clamp(pos);
        }
    }

    /// Buildings that earn by themselves (`Def::income`) pay their owner.
    fn update_income(&mut self) {
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let (Some((credits, every)), Some(owner), true) =
                (self.rules.def(e.def).income, e.owner, e.is_complete() && !e.stunned())
            else {
                continue;
            };
            let e = self.entities.get_mut(id).unwrap();
            e.income_ticks += 1;
            if e.income_ticks >= every {
                e.income_ticks = 0;
                if let Some(plane) = self.rules.def(e.def).supplied_by {
                    self.send_supplies(id, owner, plane);
                    continue;
                }
                self.players[owner.0 as usize].credits += credits;
                self.stats[owner.0 as usize].earned += credits;
            }
        }
    }

    fn cleanup(&mut self) {
        // A unit that leaves something standing (the Battle Bus) does so when destroyed, its
        // occupants inside the new entity.
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            if e.hp <= 0
                && self.rules.def(e.def).wreck.is_some()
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
            if e.hp <= 0 && !owner_out {
                self.spring_trap(id, None);
            }
            let e = self.entities.get(id).unwrap();
            if depleted || e.hp <= 0 || owner_out {
                // A unit with a parting blast sets it off as it dies (not as its player leaves).
                let better = d.better_blast.filter(|b| e.owner.is_some_and(|o| self.player(o).upgrades.contains(&b.0)));
                let own = better.map(|b| b.1).or(d.blast).filter(|_| !self.made_safe(e));
                if let (Some(blast), Some(owner), false) = (e.rigged.or(own), e.owner, owner_out)
                    && (e.rigged.is_some() || d.blast_by.is_none_or(|u| self.player(owner).upgrades.contains(&u)))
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
    /// through what its barracks and war factory train for anyone and that fights, placed on open ground in front of its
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
            let (faction, general) = (self.players[i].faction, self.players[i].general);
            // Ground units only: the waves walk in, so the schedule's tuning holds. One with no
            // weapon (one that only points things out has none) would never attack, and outlast
            // the match hidden somewhere; heroes are for
            // a side to have one of, and what a science unlocks for who has bought it.
            let fights = |d: &crate::defs::Def| {
                let armed = d.weapon().is_some_and(|w| w.mark.is_none()) && d.armed_by.is_none();
                !d.flies() && armed && !d.unique && d.science.is_none()
            };
            let roster: Vec<DefId> = self
                .rules
                .defs
                .iter()
                .enumerate()
                .filter(|(_, d)| d.faction == Some(faction) && d.role() == Some(BuildingRole::Factory))
                .filter(|(_, d)| d.like.is_none())
                .flat_map(|(i, _)| self.rules.offers_for(general, self.rules.own(general, DefId(i as u16))))
                .filter(|&u| fights(self.rules.def(u)))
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
                let rank = crate::onslaught::wave_rank(k) as usize;
                let ranks = self.rules.def(def).veterancy.filter(|_| rank > 0);
                let e = self.entities.get_mut(unit).unwrap();
                e.experience = ranks.map_or(0, |v| v.experience[rank - 1]);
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
    w.range_vs(flying).is_some_and(|r| gap <= r) && gap >= w.min_range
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

/// How far ahead a collector on its way sees what it has to step aside for.
const PASSING: Fx = Fx::from_int(8);

/// How a hull makes room (`World::part_hulls`).
#[derive(Clone, Copy)]
enum Course {
    /// Not at all: a building.
    Fixed,
    Free,
    /// A collector between pile and depot.
    Passing,
    /// A collector at the pile or depot there, whose edge it touches from this far.
    Docked(Vec2, Fx),
}

/// Half the width and half the length of the box a `d` fills on the ground. Those without a `body`:
/// a building is as good as square and just inside its circle, a man takes up little room.
pub(crate) fn footprint(d: &crate::defs::Def) -> [Fx; 2] {
    d.body.unwrap_or_else(|| {
        if !d.is_unit() {
            [d.radius * Fx::from_ratio(9, 10); 2]
        } else if d.crowd > 0 {
            [d.radius * Fx::from_ratio(7, 10); 2]
        } else {
            [Fx::from_ratio(3, 5); 2]
        }
    })
}

/// How far from the middle of building `d` its front is, for what comes out there.
pub(crate) fn front_edge(d: &crate::defs::Def) -> Fx {
    d.body.map_or(d.radius, |b| b[1].max(d.radius))
}

/// The ground a building takes: a box, or a circle.
#[derive(Clone, Copy)]
enum Plot {
    Box(Hull),
    Round(Vec2, Fx),
}

impl Plot {
    fn of(body: Option<[Fx; 2]>, radius: Fx, pos: Vec2, facing: Angle) -> Plot {
        body.map_or(Plot::Round(pos, radius), |half| Plot::boxed(pos, half, facing))
    }

    fn boxed(pos: Vec2, half: [Fx; 2], facing: Angle) -> Plot {
        let ahead = Vec2::new(Fx::ZERO, Fx::ONE).turned(facing);
        let id = EntityId { index: 0, generation: 0 };
        Plot::Box(Hull { id, pos, ahead, half, layer: 0, course: Course::Fixed, step: Fx::ZERO })
    }

    fn grown(self, by: Fx) -> Plot {
        match self {
            Plot::Box(h) => Plot::Box(Hull { half: h.half.map(|x| x + by), ..h }),
            Plot::Round(at, r) => Plot::Round(at, r + by),
        }
    }

    /// Whether they overlap; touching is no overlap.
    fn meets(&self, other: &Plot) -> bool {
        match (self, other) {
            (Plot::Box(a), Plot::Box(b)) => a.overlap(b).is_some(),
            (Plot::Round(a, r), Plot::Round(b, s)) => a.distance(*b) < *r + *s,
            (Plot::Box(b), Plot::Round(at, r)) | (Plot::Round(at, r), Plot::Box(b)) => {
                let to = *at - b.pos;
                let past = |n: Vec2, half: Fx| (dot(to, n).abs() - half).max(Fx::ZERO);
                Vec2::new(past(b.right(), b.half[0]), past(b.ahead, b.half[1])).length() < *r
            }
        }
    }
}

/// How far `p` is from the line between `a` and `b`.
fn off_segment(p: Vec2, a: Vec2, b: Vec2) -> Fx {
    let (to, way) = (p - a, b - a);
    let far = way.length();
    if far == Fx::ZERO {
        return to.length();
    }
    let ahead = way.scale(Fx::ONE / far);
    p.distance(a + ahead.scale(dot(to, ahead).max(Fx::ZERO).min(far)))
}

/// The box a unit or building fills on the ground.
#[derive(Clone, Copy)]
pub(crate) struct Hull {
    id: EntityId,
    pos: Vec2,
    /// The way it faces, a unit vector.
    ahead: Vec2,
    /// Half its width and half its length.
    half: [Fx; 2],
    /// What it can run into: on the ground, low above it, or in the air.
    layer: u8,
    course: Course,
    /// The furthest it makes room in a tick.
    step: Fx,
}

impl Hull {
    fn right(&self) -> Vec2 {
        Vec2::new(self.ahead.y, Fx::ZERO - self.ahead.x)
    }

    /// Of this size and facing that way instead.
    pub(crate) fn fit(&mut self, half: [Fx; 2], ahead: Vec2) {
        (self.half, self.ahead) = (half, ahead);
    }

    pub(crate) fn face(&mut self, ahead: Vec2) {
        self.ahead = ahead;
    }

    /// How far it reaches from its middle along the unit vector `n`.
    fn reach(&self, n: Vec2) -> Fx {
        self.half[0] * dot(self.right(), n).abs() + self.half[1] * dot(self.ahead, n).abs()
    }

    /// The shortest way for `other` out of this one, if they overlap (separating axes).
    pub(crate) fn overlap(&self, other: &Hull) -> Option<Vec2> {
        let to = other.pos - self.pos;
        let mut best: Option<(Fx, Vec2)> = None;
        for n in [self.right(), self.ahead, other.right(), other.ahead] {
            let off = dot(to, n);
            let deep = self.reach(n) + other.reach(n) - off.abs();
            if deep <= Fx::ZERO {
                return None;
            }
            if best.is_none_or(|(d, _)| deep < d) {
                best = Some((deep, if off < Fx::ZERO { Vec2::ZERO - n } else { n }));
            }
        }
        best.map(|(deep, n)| n.scale(deep))
    }

    /// The step to the side that takes it past `other`, if that is in its way: next to it, or
    /// ahead and not going the same way.
    fn sidestep(&self, other: &Hull) -> Vec2 {
        let (to, right) = (other.pos - self.pos, self.right());
        let (along, across) = (dot(to, self.ahead), dot(to, right));
        let same = dot(self.ahead, other.ahead) > Fx::from_ratio(1, 2);
        let sees = if same { Fx::ZERO } else { PASSING };
        let long = self.half[1] + other.reach(self.ahead);
        let wide = self.half[0] + other.reach(right) - across.abs();
        if along < Fx::ZERO - long || along > long + sees || wide <= Fx::ZERO {
            return Vec2::ZERO;
        }
        // Dead ahead or nearly: both keep right.
        let left = across > if same { Fx::ZERO } else { self.half[0] };
        right.scale((if left { Fx::ZERO - wide } else { wide }).max(Fx::ZERO - self.step).min(self.step))
    }
}

pub(crate) fn dot(a: Vec2, b: Vec2) -> Fx {
    a.x * b.x + a.y * b.y
}

/// Whether the straight segment `a`→`b` crosses only free cells of `grid`, apart from the cells at
/// its ends (a unit may stand at, and arrive at, an obstacle's edge).
fn straight_is_free(grid: &crate::nav::Grid, a: Vec2, b: Vec2) -> bool {
    let (ca, cb) = (grid.cell(a), grid.cell(b));
    // Every sampled point lies between `a` and `b` on both axes, so its cell is inside
    // the box of the end cells: a box with nothing blocked needs no sampling.
    if !grid.any_blocked_in(ca, cb) {
        return true;
    }
    let steps = (a.distance(b).floor_int() / crate::nav::CELL).max(1);
    (1..steps).all(|k| {
        let c = grid.cell(a + (b - a).scale(Fx::from_ratio(k, steps)));
        c == ca || c == cb || !grid.blocked(c.0, c.1)
    })
}

/// Whether units of `d` steer around each other (`World::steer`): ground units other than
/// collectors, which have their roads (`lanes.rs`).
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
        let mut hits = self.defs.iter().enumerate().filter(|(_, d)| d.like.is_none() && pred(d));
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
        self.single(|d| d.faction == Some(faction) && d.role() == Some(BuildingRole::SupplyCenter), "supply center")
    }

    /// The constructor a faction starts with: the first unit its command center produces.
    pub fn starting_constructor(&self, faction: Faction) -> DefId {
        let cc = self.def(self.command_center(faction));
        *cc.produces.iter().find(|&&u| self.def(u).is_constructor()).expect("command center produces no constructor")
    }

    /// The civilian building def for a map building of footprint `radius`: of those whose
    /// radius is at most `radius`, the largest, or else the smallest there is: a watch tower is
    /// thinner than any house. Ties go to the earlier def.
    pub fn civilian_for(&self, radius: Fx) -> Option<DefId> {
        let houses = || self.defs.iter().enumerate().filter(|(_, d)| d.role() == Some(BuildingRole::Civilian));
        houses()
            .filter(|(_, d)| d.radius <= radius)
            .max_by_key(|&(i, d)| (d.radius, std::cmp::Reverse(i)))
            .or_else(|| houses().min_by_key(|&(i, d)| (d.radius, i)))
            .map(|(i, _)| DefId(i as u16))
    }
}
