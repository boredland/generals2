use crate::fixed::{Angle, Fx, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Faction {
    Eu,
    Apa,
    Gla,
    Aoc,
}

impl Faction {
    pub const ALL: [Faction; 4] = [Faction::Eu, Faction::Apa, Faction::Gla, Faction::Aoc];

    /// The GLA runs without a power grid (its command center supplies 0 power).
    pub fn uses_power(self) -> bool {
        !matches!(self, Faction::Gla)
    }

    pub fn name(self) -> &'static str {
        match self {
            Faction::Eu => "European Union",
            Faction::Apa => "Asia-Pacific Alliance",
            Faction::Gla => "Global Liberation Army",
            Faction::Aoc => "AntiOrcCoalition",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct DefId(pub u16);

/// What a unit or building costs. Credits only: the 2013 game dropped oil as a second
/// currency (its derricks paid credits, Fandom `Oil_derrick_(Generals_2)`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Cost {
    pub credits: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Momentum {
    /// How much faster it gets in a tick, whole and badly damaged, and how much slower.
    pub gain: Fx,
    pub damaged: Fx,
    pub brakes: Fx,
}

/// A factory's door (Zero Hour's `DoorOpeningTime` and so on, in ticks): what is ready waits until
/// it is open. It stays so for a while after each, and one that is closing opens again at once.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Door {
    pub opens: u32,
    pub stays: u32,
    pub closes: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CollectorSpec {
    pub capacity: i64,
    /// How long it takes at the pile and at the supply center, lining up there included: one at a
    /// time.
    pub load_ticks: u32,
    pub unload_ticks: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Unit {
        /// World units per tick.
        speed: Fx,
        constructor: bool,
        collector: Option<CollectorSpec>,
        weapon: Option<Weapon>,
        /// Aircraft fly straight over everything, push apart only from other aircraft, and
        /// can be hit only by weapons that target the air.
        flies: bool,
    },
    Building {
        /// Positive: power source with this capacity. Negative: consumer drawing this much.
        power: i32,
        role: BuildingRole,
        /// Base defences fire this from where they stand.
        weapon: Option<Weapon>,
    },
    SupplyPile,
    /// Scenery: nothing is built on it.
    OilWell,
}

/// The broad sort of thing it is: what mends it, what may enter it, what a power touches. How
/// much harm it takes is `Def::resists`' business.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Armour {
    Infantry,
    Light,
    Heavy,
    Structure,
}

/// What a weapon does its harm with, after Zero Hour's `DamageType`s: each target's `Resists`
/// says what share of each kind it takes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum DamageKind {
    SmallArms,
    Gatling,
    Vulcan,
    ArmourPiercing,
    InfantryMissile,
    JetMissile,
    StealthJetMissile,
    Explosion,
    Bomb,
    Flame,
    Poison,
    Radiation,
    Microwave,
    Sniper,
    Laser,
    ParticleBeam,
    Melee,
    Crush,
    Mine,
    /// Flash bangs: clears infantry, harmless to everything else.
    Stun,
    /// Not harm but interference (`World::subdue`): enough of it and a vehicle, or a building,
    /// stops working until it wears off.
    SubdualVehicle,
    SubdualBuilding,
    /// What a mob throws and fires.
    Molotov,
}

impl DamageKind {
    pub const ALL: [DamageKind; 23] = [
        DamageKind::SmallArms,
        DamageKind::Gatling,
        DamageKind::Vulcan,
        DamageKind::ArmourPiercing,
        DamageKind::InfantryMissile,
        DamageKind::JetMissile,
        DamageKind::StealthJetMissile,
        DamageKind::Explosion,
        DamageKind::Bomb,
        DamageKind::Flame,
        DamageKind::Poison,
        DamageKind::Radiation,
        DamageKind::Microwave,
        DamageKind::Sniper,
        DamageKind::Laser,
        DamageKind::ParticleBeam,
        DamageKind::Melee,
        DamageKind::Crush,
        DamageKind::Mine,
        DamageKind::Stun,
        DamageKind::SubdualVehicle,
        DamageKind::SubdualBuilding,
        DamageKind::Molotov,
    ];

    /// Interference rather than harm.
    pub fn subdues(self) -> bool {
        matches!(self, DamageKind::SubdualVehicle | DamageKind::SubdualBuilding)
    }
}

/// The percentage of each `DamageKind` a thing takes, by `DamageKind as usize` (Zero Hour's
/// `Armor` tables). At 0 it can't be hurt by that kind, and nothing armed with it alone picks
/// it as a target.
pub type Resists = [i32; DamageKind::ALL.len()];

/// `damage` of `kind` against `resists`: none at 0%, else at least 1.
pub fn resisted(damage: i32, kind: DamageKind, resists: &Resists) -> i32 {
    match resists[kind as usize] {
        0 => 0,
        percent => (damage as i64 * percent as i64 / 100).clamp(1, i32::MAX as i64) as i32,
    }
}

/// A weapon that fires `shots` shots its `cooldown_ticks` apart, then reloads for
/// `reload_ticks` before the next (Zero Hour's `ClipSize` and `ClipReloadTime`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Clip {
    pub shots: u32,
    pub reload_ticks: u32,
}

/// A weapon that fires faster the longer it keeps firing (Zero Hour's `ContinuousFire`): once
/// `after` shots have gone off in a row, at the step's `percent` of its normal rate. It forgets
/// them when it hasn't fired for `coast_ticks` beyond its cooldown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Spin {
    /// Steps of `(after, percent)`, the later the faster.
    pub steps: [(u32, i32); 2],
    pub coast_ticks: u32,
}

/// The weaker damage a blast does beyond its full-damage radius, out to `radius` (Zero Hour's
/// `SecondaryDamage`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Outer {
    pub damage: i32,
    pub radius: Fx,
    /// The damage falls evenly from the full one, at the inner radius, to this one at the edge.
    pub fades: bool,
}

/// What a weapon can fire at: the alpha's `TargetType` (0 both, 1 ground, 2 air).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Targets {
    Ground,
    Air,
    Both,
}

impl Targets {
    pub fn hits(self, flying: bool) -> bool {
        match self {
            Targets::Ground => !flying,
            Targets::Air => flying,
            Targets::Both => true,
        }
    }
}

/// A weapon: every `cooldown_ticks` it fires at one target whose edge is within `range` of the
/// shooter's centre (and at least `min_range` away). Without a `shell` the hit is
/// instant and deals `damage_to` that target. With one it lobs a shell at the spot
/// the target stood on when it fired; the shell lands after its flight time and damages every
/// ground unit within `radius` of that spot, so a unit that moved away is missed. A `suicidal` weapon is its unit's own
/// charge (the Bomb Truck's, the alpha's `Suicidal`): firing it destroys the unit, which sets
/// off its `Def::blast` instead of dealing the weapon's damage. A direct-fire weapon with a
/// `splash` also hits the other ground units and buildings around its target, its own side's too
/// (`spares`).
///
/// Its damage against a target is the share of its `kind` the target's `Def::resists` lets through.
/// Its `splash` (or its shell's radius) deals full damage throughout, with `outer` beyond.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Weapon {
    pub damage: i32,
    pub range: Fx,
    pub cooldown_ticks: u32,
    pub shell: Option<Shell>,
    /// How far what it fires flies in a tick, following its target: a tank's shell, a rocket.
    /// `None` hits at once, as bullets and beams do.
    pub speed: Option<Fx>,
    /// For a rocket: the speed it starts at, and how much faster it gets every tick until it has
    /// `speed`.
    pub thrust: Option<(Fx, Fx)>,
    pub targets: Targets,
    /// The range against aircraft, where that is another.
    pub air_range: Option<Fx>,
    pub suicidal: bool,
    pub splash: Fx,
    pub kind: DamageKind,
    pub outer: Option<Outer>,
    pub clip: Option<Clip>,
    pub spin: Option<Spin>,
    /// No firing at targets whose edge is closer than this.
    pub min_range: Fx,
    /// It fires missiles, which a point defence can shoot down (`Guard`); those of a missile
    /// `kind` always are.
    pub missile: bool,
    /// It doesn't hurt: it puts this status on what it hits (a target designator).
    pub mark: Option<StatusEffect>,
    /// What it hits is touched by an electromagnetic pulse as well: a vehicle or building stands
    /// still for so many ticks, an aircraft in the air falls. 0 without one.
    pub jolt: u32,
    /// What it leaves where it hits, for one that fires no shell (a shell has its own).
    pub residue: Option<Residue>,
    /// How far from what it is aimed at a shot may go, and how much further at infantry
    /// (Zero Hour's `ScatterRadius` and `ScatterRadiusVsInfantry`). One that strays harms only
    /// what its blast reaches.
    pub scatter: Fx,
    pub scatter_infantry: Fx,
    /// How long it takes aim before every shot (`PreAttackDelay`).
    pub aim_ticks: u32,
    /// Whom its blast leaves alone.
    pub spares: Spares,
    /// Damage to aircraft, where that is another.
    pub air_damage: Option<i32>,
    /// Used at a building with a garrison from this near, a shot kills one of those inside
    /// instead of doing its damage (Zero Hour's `KILL_GARRISONED`).
    pub clears: Option<Fx>,
    /// How far around what it hits its `jolt` is felt.
    pub jolt_radius: Fx,
    /// Where it hits, soldiers this near die, and so do the crews of vehicles and whoever is in
    /// what stands there, whosever they are (Zero Hour's `NeutronBlastBehavior`); zero without.
    pub neutron: Fx,
    /// What it fires is a thing of its own that flies there (`Order::Strike`) and does the
    /// weapon's harm where it arrives, unless it is shot down first. Of these its shooter has no
    /// more out at once than a clip holds.
    pub sends: Option<DefId>,
    /// A `suicidal` one that does its harm to the very thing it runs into, aircraft too, which no
    /// blast reaches. Its unit goes for what comes near by itself.
    pub rams: bool,
}

/// Whom of its own side a blast leaves alone; the enemy it always harms, neutrals never. The
/// unit that fired it is always spared.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Spares {
    #[default]
    Nobody,
    /// Units like the one that fired it (Zero Hour's `NOT_SIMILAR`).
    Kin,
    /// All of its own side.
    Side,
}

/// Lasers that shoot down enemy missiles about to hit within `range` of the unit, one every
/// `ticks` (Zero Hour's `PointDefenseLaserUpdate`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Guard {
    pub range: Fx,
    pub ticks: u32,
    /// It jams rather than shoots: nothing to what is steered over a fibre (`Effect::Wired`).
    pub jams: bool,
}

/// What a unit does to those near it every second: hit points its own side's infantry and
/// ground vehicles (other than itself) regain, or `share` percent of all they can have if that
/// is more, and damage of `kind` to enemies on the ground. Its own side's units near it fire at
/// `rate` percent of their rate. Several don't add up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Aura {
    pub radius: Fx,
    pub infantry: i32,
    pub vehicles: i32,
    pub share: i32,
    pub rate: i32,
    pub damage: i32,
    pub kind: DamageKind,
}

/// Strength in numbers, Zero Hour's `HordeUpdate`: with at least `count` of them together, each
/// within `radius` of the one that counts (edge to edge, itself included), it fires at `rate`
/// percent of its rate; so does any other within `rub_off` of such a one. `same`: only the same
/// unit counts, else anyone with a horde that isn't so.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Horde {
    pub count: u32,
    pub radius: Fx,
    pub rub_off: Fx,
    pub same: bool,
    pub rate: i32,
}

/// What a shell leaves where it lands: `damage` of `kind` a second for `ticks`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Residue {
    pub radius: Fx,
    pub damage: i32,
    pub ticks: u32,
    pub kind: DamageKind,
}

impl Weapon {
    pub fn is_missile(&self) -> bool {
        use DamageKind::*;
        self.missile || matches!(self.kind, InfantryMissile | JetMissile | StealthJetMissile)
    }

    /// Its blast, where it hits without a shell.
    pub fn burst(&self) -> Burst {
        Burst { damage: self.damage, radius: self.splash, kind: self.kind, outer: self.outer, spares: self.spares }
    }

    /// Its damage to a `def`: 0 if the def is proof against its kind.
    pub fn damage_to(&self, def: &Def) -> i32 {
        resisted(self.damage, self.kind, def.resists)
    }

    /// Its damage to one with these `resists` that is in the air or isn't.
    pub fn damage_on(&self, resists: &Resists, aloft: bool) -> i32 {
        let damage = self.air_damage.filter(|_| aloft).unwrap_or(self.damage);
        resisted(damage, self.kind, resists)
    }

    /// Whether it can hurt a `def` at all: it reaches its domain (ground or air), and the def
    /// isn't proof against it.
    pub fn harms(&self, def: &Def) -> bool {
        self.harms_at(def, def.flies())
    }

    /// `harms`, for one that is in the air or, a plane on its stand, isn't.
    pub fn harms_at(&self, def: &Def, aloft: bool) -> bool {
        let men = def.crew.is_some_and(|c| resisted(self.damage, self.kind, c.resists) > 0);
        self.targets.hits(aloft) && (self.suicidal || self.mark.is_some() || men || self.damage_to(def) > 0)
    }

    /// Its reach against a target that flies or not; `None` if it can't fire at one.
    pub fn range_vs(&self, flying: bool) -> Option<Fx> {
        self.targets.hits(flying).then(|| if flying { self.air_range.unwrap_or(self.range) } else { self.range })
    }
}

/// An artillery shell.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shell {
    /// Units within this distance of the impact point (edge, not centre) are hit.
    pub radius: Fx,
    /// World units per tick; flight time is the length of its path over this, at least one tick.
    pub speed: Fx,
    /// Its speed at the weapon's shortest range, where a nearer shot is a slower one (Zero
    /// Hour's `ScaleWeaponSpeed`).
    pub slow: Option<Fx>,
    pub arc: Option<Arc>,
    pub residue: Option<Residue>,
}

/// The curve a shell flies, a cubic Bezier from the gun to where it lands (Zero Hour's
/// `DumbProjectileBehavior`): its two inner points stand `heights` above the higher end,
/// `percent` of the way along.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Arc {
    pub heights: [Fx; 2],
    pub percent: [i32; 2],
}

impl Arc {
    /// About how long the curve over `run` is: halfway between the straight line and the way
    /// round by its inner points, as Zero Hour estimates it.
    pub fn length(&self, run: Fx) -> Fx {
        use crate::fixed::Vec2;
        let points = [0, 1].map(|k| Vec2::new(run * Fx::from_ratio(self.percent[k] as i64, 100), self.heights[k]));
        let round = points[0].length() + points[0].distance(points[1]) + points[1].distance(Vec2::new(run, Fx::ZERO));
        (run + round) * Fx::from_ratio(1, 2)
    }
}

impl Weapon {
    /// How many ticks a shot that flies at `speed`, straight, takes to a point `run` away.
    pub fn bolt_ticks(&self, speed: Fx, run: Fx) -> u32 {
        let ticks = match self.thrust {
            Some((start, gain)) => {
                let spent = (speed - start) / gain;
                let covered = (start + speed) * spent * Fx::from_ratio(1, 2);
                if run > covered {
                    spent + (run - covered) / speed
                } else {
                    ((start * start + gain * run * Fx::from_int(2)).sqrt() - start) / gain
                }
            }
            None => run / speed,
        };
        ticks.floor_int().max(1) as u32
    }

    /// How many ticks its shell `s` flies to a point `run` away.
    pub fn shell_ticks(&self, s: Shell, run: Fx) -> u32 {
        let speed = match s.slow {
            Some(slow) if self.range > self.min_range => {
                let share = ((run - self.min_range) / (self.range - self.min_range)).max(Fx::ZERO).min(Fx::from_int(1));
                slow + (s.speed - slow) * share
            }
            _ => s.speed,
        };
        (s.arc.map_or(run, |a| a.length(run)) / speed).floor_int().max(1) as u32
    }
}

/// A gun on a turret (Zero Hour's `Turret`): how far it turns in a tick, and after how many
/// ticks without a target it turns back to the front, at half that rate (`RecenterTime`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Turret {
    pub rate: Angle,
    pub rests: u32,
}

/// A unit that must stop and set up to use its main gun (the Thunderfist's howitzer). It moves
/// and fights with its class weapon; deployed it can't move, fires `weapon`, and setting up or
/// packing up takes `ticks`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Deploy {
    pub weapon: Weapon,
    pub ticks: u32,
}

/// Room for infantry inside a building or vehicle, after the alpha's `RtsGarrisonComponentData`:
/// up to `capacity` units. With `fires`, they shoot out from its edge; inside they can't be targeted, and die
/// with it. With `heal_ticks` above 0, a unit inside regains its full hit points over that
/// long (Zero Hour's tunnel `TimeForFullHeal`). `only` those defs may enter, if it names any,
/// and each inside earns `earn`'s credits every so many ticks (its Internet Center).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Garrison {
    pub capacity: u32,
    pub fires: bool,
    pub heal_ticks: u32,
    pub only: &'static [DefId],
    pub earn: Option<([i64; 4], u32)>,
    /// How many places a vehicle takes; 0 where only infantry may enter.
    pub vehicles: u32,
    /// Whoever fires from it shoots further and hits harder (`FORT_RANGE`, `FORT_DAMAGE`).
    pub fort: bool,
}

/// What a soldier's range and damage are, in percent, while he fires from a building or a Helix
/// (Zero Hour's `WeaponBonus = GARRISONED`). A vehicle's passengers get nothing.
pub const FORT_RANGE: i32 = 133;
pub const FORT_DAMAGE: i32 = 125;

/// The men at a building's weapon (Zero Hour's Stinger Site): `men` of `hp` each, who can be
/// shot one by one. With each lost it does that much less damage, with the last it falls
/// silent; everyone is replaced `back_ticks` after the last loss.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Crew {
    pub men: i32,
    pub hp: i32,
    pub back_ticks: u32,
    pub resists: &'static Resists,
}

/// Enemy satellites a building listens in on (Zero Hour's `SpyVisionUpdate`): with `first`
/// researched, its player sees what enemy command centers see; with `second`, everything any
/// enemy sees, for `ticks` of every `every`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Taps {
    pub first: UpgradeId,
    pub second: UpgradeId,
    pub ticks: u32,
    pub every: u32,
}

/// What a tech lab makes its player's army do (Zero Hour's battle plans).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plan {
    /// More damage, and the lab's own gun fires.
    Bombardment,
    /// They take less, and the lab has twice its hit points.
    Hold,
    /// They shoot and see further; the lab sees twice as far, and what is hidden.
    Search,
}

/// src: `BattlePlanUpdate`, `GameData`: 120% damage, 90% taken, 120% range and sight; seven seconds to set up a plan and as long to pack up the one before, and the army
/// stands still for five as one is changed.
pub const PLAN_DAMAGE: i32 = 120;
pub const PLAN_TAKEN: i64 = 90;
pub const PLAN_RANGE: i32 = 120;
pub const PLAN_TICKS: u32 = 7 * crate::world::TICKS_PER_SECOND;
pub const PLAN_CHANGE_TICKS: u32 = 5 * crate::world::TICKS_PER_SECOND;

/// What an entity's timed status changes (`entity::Status`), in percent of normal.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum StatusKind {
    /// Damage its weapons deal.
    Damage,
    /// It neither moves nor fires; the percent is unused. A building stops working.
    Stun,
    /// Lit up for its enemies: they fire at it at this percent of their rate.
    Marked,
    /// How fast its weapons fire.
    Rate,
}

/// A status a power or ability puts on an entity: `kind` at `percent` of normal for `ticks`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StatusEffect {
    pub kind: StatusKind,
    pub percent: i32,
    pub ticks: u32,
}

/// A unit's own ability, used on command (its key: R for the first, then F and C), then
/// recharging for `cooldown_ticks`. One aimed at a point or a unit (`AbilityKind::aim`) is
/// used once the unit has walked within reach of its aim.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ability {
    pub name: &'static str,
    pub kind: AbilityKind,
    pub cooldown_ticks: u32,
    /// The upgrade its player needs to use it.
    pub needs: Option<UpgradeId>,
}

/// The most abilities one unit has.
pub const MAX_ABILITIES: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AbilityKind {
    /// The unit destroys itself at once, setting off its `Def::blast`, and `blast` besides if it
    /// has one.
    Detonate { blast: Option<Blast> },
    /// Aimed at one enemy whose edge is within `range` of its own: the unit stands there for `ticks`, in
    /// plain sight even if it is stealthy, and `act` is done.
    Act { range: Fx, ticks: u32, act: Act },
    /// The unit settles where it stands for `ticks`, then earns `credits`, by its rank, every `every` ticks
    /// until it is given another order (Zero Hour's hackers).
    Earn { ticks: u32, credits: [i64; 4], every: u32 },
    /// The charges with no fuse that the unit has set (`Act::Charge`) go off.
    TouchOff,
    /// Turns what it has one way or the other on, or off again: its `Def::other` weapon in place
    /// of the first, or a plant's `Def::overcharge`.
    Switch,
    /// It is fitted out for `credits` and is an `into` after `ticks`.
    Refit { into: DefId, credits: i64, ticks: u32 },
    /// A `drone` of its own for `credits`, there after `ticks` and with it from then on
    /// (`Order::Escort`); one a vehicle.
    Drone { drone: DefId, credits: i64, ticks: u32 },
    /// Everything within `radius` of any point on the map is seen for `ticks`.
    Scan { radius: Fx, ticks: u32 },
    /// Its player sees what every enemy sees for `ticks`.
    Spy { ticks: u32 },
    /// A constructor digs up the enemy's mines within `radius` of a point, `ticks` for each.
    Clear { radius: Fx, ticks: u32 },
    /// The lab's plan from now on; the one it has, put away.
    Plan(Plan),
    /// A building is given `what` for `credits`, there after `ticks` and for good.
    Fit { what: Fitting, credits: i64, ticks: u32 },
    /// The unit strews `count` hidden mines within `spread` of a point no further than `range`
    /// away; each goes off as `blast` when an enemy on the ground comes within `trip` of it.
    Lay { range: Fx, count: u32, spread: Fx, trip: Fx, blast: Blast },
    /// `count` rockets, one every `every_ticks`, at spots within `spread` of a point no further
    /// than `range` away.
    Salvo { range: Fx, count: u32, every_ticks: u32, spread: Fx, speed: Fx, blast: Blast },
}

/// What a building can be given, each its own (`AbilityKind::Fit`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fitting {
    /// A plant's rods: that much more power.
    Rods { power: i32 },
    /// It is hidden, as by `Def::stealth_by`.
    Netting,
    /// Mines all around it (`World::minefields`), which `better` makes neutron mines.
    Mines { better: UpgradeId },
}

/// What a unit does to one enemy with its hands (`AbilityKind::Act`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// The building is its player's from now on. Defences can't be taken.
    Capture,
    /// The building, or with `vehicle` the vehicle, is stunned for `ticks`; with `hold` again
    /// and again for as long as the unit stays.
    Disable { ticks: u32, vehicle: bool, hold: bool },
    /// Takes up to `credits` from the owner of a supply center.
    Steal { credits: i64 },
    /// The unit gets into the vehicle, which is its player's from now on.
    Hijack,
    /// Kills a vehicle's crew: it stands there for whoever's infantry gets in first.
    Unman,
    /// The unit goes into the building and is gone. A power plant takes all its owner's plants
    /// off the grid for `ticks`, a supply center loses its owner `credits`, any other stops
    /// for `ticks`.
    Sabotage { ticks: u32, credits: i64 },
    /// A charge on a building or vehicle that goes off after `fuse` ticks, or without one at
    /// the unit's `TouchOff`.
    Charge { fuse: Option<u32>, blast: Blast },
    /// Kills an infantryman, and the unit stays hidden at it.
    Knife { damage: i32 },
    /// The unit looks like that vehicle, whosever it is, until it is about to strike.
    Disguise,
    /// A carrier's men get out and attack it. Those badly hurt come back to be mended and go out
    /// again; once it is destroyed all get back in.
    Storm,
    /// The unit gets into a vehicle with no crew, which is a bomb of its player's from then on.
    Rig { blast: Blast },
    /// Hidden in a building of its own side's or nobody's, it goes off as an enemy gets in or takes
    /// it, or as it is destroyed.
    Trap { blast: Blast },
    /// The unit's player sees what the building sees for `ticks`, until a detector of its owner's
    /// finds the bug (`World::bugs`).
    Bug { ticks: u32 },
    /// A vehicle with no crew is its player's from now on, and the unit stays what it is.
    Tow,
}

impl Act {
    /// Whether it can be done to a (finished) `def` at all.
    pub fn takes(&self, def: &Def) -> bool {
        let vehicle = def.is_unit() && !def.flies() && def.armour != Armour::Infantry;
        let role = def.role();
        let fixed = matches!(role, Some(BuildingRole::Defense | BuildingRole::Bunker | BuildingRole::Civilian));
        match self {
            // Hackers at work lock their own doors.
            Act::Capture => def.is_building() && !fixed && def.garrison.is_none_or(|g| g.only.is_empty()),
            Act::Disable { vehicle: true, .. } | Act::Tow => vehicle,
            Act::Hijack | Act::Unman => vehicle && !def.robot,
            Act::Disable { .. } => def.is_building(),
            Act::Steal { .. } => matches!(role, Some(BuildingRole::SupplyCenter)),
            Act::Sabotage { .. } | Act::Bug { .. } => def.is_building() && !fixed,
            Act::Charge { .. } => def.is_building() || vehicle,
            Act::Trap { .. } => def.is_building(),
            Act::Knife { .. } => def.is_unit() && def.armour == Armour::Infantry && def.crowd == 0,
            Act::Disguise | Act::Rig { .. } => {
                vehicle && !def.is_constructor() && !(def.robot && *self != Act::Disguise)
            }
            Act::Storm => def.is_building() || def.is_unit() && !def.flies(),
        }
    }

    /// Whether what it is done to need not be an enemy's.
    pub fn any_side(&self) -> bool {
        matches!(self, Act::Disguise | Act::Rig { .. } | Act::Trap { .. } | Act::Tow)
    }
}

/// What an ability is aimed at, and from how far.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AbilityAim {
    /// Used where the unit stands.
    Here,
    /// An enemy this can be done to, whose edge is within this distance of the unit's.
    Do(Fx, Act),
    /// A point no further away than this; anywhere without it.
    At(Option<Fx>),
}

impl AbilityKind {
    pub fn aim(&self) -> AbilityAim {
        match *self {
            AbilityKind::Detonate { .. }
            | AbilityKind::Earn { .. }
            | AbilityKind::TouchOff
            | AbilityKind::Switch
            | AbilityKind::Refit { .. }
            | AbilityKind::Drone { .. }
            | AbilityKind::Spy { .. }
            | AbilityKind::Fit { .. }
            | AbilityKind::Plan(_) => AbilityAim::Here,
            AbilityKind::Scan { .. } | AbilityKind::Clear { .. } => AbilityAim::At(None),
            AbilityKind::Salvo { range, .. } | AbilityKind::Lay { range, .. } => AbilityAim::At(Some(range)),
            AbilityKind::Act { range, act, .. } => AbilityAim::Do(range, act),
        }
    }

    /// What using it costs.
    pub fn price(&self) -> i64 {
        match *self {
            AbilityKind::Refit { credits, .. }
            | AbilityKind::Drone { credits, .. }
            | AbilityKind::Fit { credits, .. } => credits,
            _ => 0,
        }
    }
}

/// What goes off where a unit is destroyed, however it dies (the alpha's `PartingShot`
/// weapons): on the next tick, `damage` to every ground
/// unit and building whose edge is within `radius`, then a cloud of `cloud_radius` dealing
/// `cloud_damage` every second for `cloud_ticks` (none when `cloud_ticks` is 0).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Blast {
    pub damage: i32,
    pub radius: Fx,
    /// As a weapon's (`Weapon::kind`, `Weapon::outer`).
    pub kind: DamageKind,
    pub outer: Option<Outer>,
    pub cloud_radius: Fx,
    pub cloud_damage: i32,
    pub cloud_ticks: u32,
    pub cloud_kind: DamageKind,
    /// Whom the blast leaves alone (its cloud nobody).
    pub spares: Spares,
}

/// What a shell, a blast or a weapon's splash does around the point it bursts at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Burst {
    pub damage: i32,
    pub radius: Fx,
    pub kind: DamageKind,
    pub outer: Option<Outer>,
    pub spares: Spares,
}

impl Burst {
    /// Its damage to one with these `resists` whose edge is `gap` from the burst; `None` out of its
    /// reach or for one proof against it.
    pub fn damage_to(&self, resists: &Resists, gap: Fx) -> Option<i32> {
        let damage = if gap <= self.radius {
            self.damage
        } else {
            let o = self.outer.filter(|o| gap <= o.radius)?;
            let lost = (self.damage - o.damage) as i64 * (gap - self.radius).0 / (o.radius - self.radius).0.max(1);
            if o.fades { self.damage - lost as i32 } else { o.damage }
        };
        Some(resisted(damage, self.kind, resists)).filter(|&d| d > 0)
    }
}

impl Blast {
    pub fn burst(&self) -> Burst {
        Burst { damage: self.damage, radius: self.radius, kind: self.kind, outer: self.outer, spares: self.spares }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuildingRole {
    CommandCenter,
    SupplyCenter,
    PowerPlant,
    /// Trains combat units (barracks, war factory).
    Factory,
    /// Researches upgrades only (tech labs).
    Lab,
    /// A neutral building on the map (houses, shops): no production and no power. Infantry may
    /// garrison it; while they do, it belongs to their player.
    Civilian,
    /// A base defence: fires its weapon from where it stands, while powered.
    /// Without one of its own, those inside do the firing, or it does something else for them.
    Defense,
    /// Launches its faction's superweapon power (`Power::requires`); nothing else.
    Superweapon,
    /// What a destroyed unit leaves standing (the GLA Battle Bus's wreck, `Def::wreck`), or a
    /// bunker built as one: immobile, holds infantry who fire out, and doesn't keep a player in the game.
    Bunker,
    /// One entrance of its owner's tunnel network (the GLA's): every tunnel of one player
    /// shares one garrison, its `capacity` the whole network's, so a unit that goes in at one
    /// may come out at any other. While one tunnel stands the units inside live on; they die
    /// with the last.
    Tunnel,
}

#[derive(Clone, Debug)]
pub struct Def {
    pub name: &'static str,
    pub faction: Option<Faction>,
    pub class: Class,
    pub hp: i32,
    pub armour: Armour,
    /// What share of each kind of damage it takes.
    pub resists: &'static Resists,
    pub cost: Cost,
    pub build_ticks: u32,
    /// Collision/placement radius in world units.
    pub radius: Fx,
    pub produces: &'static [DefId],
    /// Buildings a constructor of this def may place.
    pub builds: &'static [DefId],
    /// Deployable units only: the set-up time and the deployed weapon.
    pub deploy: Option<Deploy>,
    /// Upgrades this building researches, after the units it trains in its build grid.
    pub researches: &'static [UpgradeId],
    /// Experience its killer gains when it is destroyed, by its own rank (0 to 3).
    pub experience: [u32; 4],
    /// Units that earn ranks; `None` for units that never do (and every building).
    pub veterancy: Option<Veterancy>,
    /// Units may enter it (`Garrison`); `None` for everything else.
    pub garrison: Option<Garrison>,
    /// Hidden from enemies unless a detector of theirs is in range (the alpha's passive
    /// stealth abilities). Firing reveals it for `STEALTH_REVEAL_TICKS`.
    pub stealth: bool,
    /// Reveals enemy stealth within this distance of its centre (the alpha's
    /// `StealthDetectionRange`); zero for everything that can't.
    pub detection: Fx,
    /// Abilities used on command (`Ability`), in key order; empty for everything else.
    pub abilities: &'static [Ability],
    /// At most one per player, standing or in training (commandos,
    /// superweapons).
    pub unique: bool,
    /// What goes off where it is destroyed (`Blast`); `None` for everything else.
    pub blast: Option<Blast>,
    /// Buildings its player must have standing before it can be built or trained: one of each
    /// group.
    pub needs: &'static [&'static [DefId]],
    /// Shut down while its player's grid is short of power.
    pub needs_power: bool,
    /// How many of it one order trains, for one price (Zero Hour's pair of Red Guards).
    pub batch: u32,
    /// What a building brings along when it is finished: a supply center its first collector.
    pub comes_with: Option<DefId>,
    /// A building's own repair, in thousandths of its hit points a second, once it hasn't been
    /// hit for `REGEN_CALM_TICKS`.
    pub regen: i32,
    /// Credits a finished building pays, and how many ticks apart.
    pub income: Option<(i64, u32)>,
    /// A second weapon, used where the first can't be: the Assault APC's designator against
    /// what is on the ground.
    pub second: Option<Weapon>,
    /// A stealth unit that is hidden only while it stands still.
    pub still: bool,
    /// How far it sees from its middle (Zero Hour's `ShroudClearingRange`); zero for what the map
    /// places, whose holders see from it for themselves.
    pub sight: Fx,
    /// How it gets up to speed and brakes; at once without it.
    pub momentum: Option<Momentum>,
    /// The door what it trains comes out of.
    pub door: Option<Door>,
    /// How far it goes in a tick once it is badly damaged (`World::battered`, `SpeedDamaged`).
    pub damaged_speed: Fx,
    /// Whether it fires at what comes near without being told.
    pub unasked: Unasked,
    /// How far it takes notice of enemies when it strikes back (Zero Hour's `VisionRange`, less than
    /// it sees).
    pub watch: Fx,
    /// Whether it goes after who hits it or somebody near it (`Order::Avenge`).
    pub strikes_back: StrikesBack,
    /// Whether it fires at buildings that can't fight without being told, a person's too.
    pub razes: bool,
    pub aura: Option<Aura>,
    pub guard: Option<Guard>,
    /// What turns its gun onto a target before it fires. A unit without one turns as a whole; a
    /// building without one (men with launchers) needn't turn. A vehicle with one fires at what
    /// comes within reach while it drives (`fires_driving`).
    pub turret: Option<Turret>,
    /// Units: how far they turn in a tick (Zero Hour's `TurnRate`).
    pub turns: Angle,
    /// Half the width and half the length of a vehicle's or aircraft's hull, or of the box a
    /// building stands on (`World::part_hulls`, `World::check_placement`). A building without is
    /// round.
    pub body: Option<[Fx; 2]>,
    /// How much ground in front of a building nothing may be built on (Zero Hour's
    /// `FactoryExitWidth`), as wide as the building.
    pub exit: Fx,
    /// How far off its target it may point and still fire (`AcceptableAimDelta`).
    pub within: Angle,
    /// Who is inside when it leaves the factory or is finished, and how many.
    pub payload: Option<(DefId, u32)>,
    /// It has its weapon only once its player has researched this.
    pub armed_by: Option<UpgradeId>,
    /// What it leaves standing where it is destroyed, its occupants inside (the Battle Bus).
    pub wreck: Option<DefId>,
    /// It destroys itself, to let off its `blast`, once an enemy on the ground is this near;
    /// zero for everything that doesn't.
    pub trip: Fx,
    /// A plane that lives on an airfield (`Hangar`), and how it flies; `None` for helicopters
    /// and everything else.
    pub jet: Option<Jet>,
    /// An airfield's stands.
    pub hangar: Option<Hangar>,
    /// The second weapon is the main one against vehicles and buildings while its magazine
    /// lasts, and the first fires while it is filled again.
    pub second_leads: bool,
    /// How many people a crowd is that is one unit (0: not a crowd): with each part of its hit
    /// points lost it is one fewer, and does that much less damage.
    pub crowd: u8,
    /// The science its player must have bought (`Science`).
    pub science: Option<ScienceId>,
    /// The def of its side it stands in for, if it is a general's own version of one
    /// (`General::changes`). Wherever a rule names the side's, this one counts as well
    /// (`Rules::kind`).
    pub like: Option<DefId>,
    /// The def a general's own version is of, which may itself be `like` another: a tank as it is
    /// fitted out.
    pub version_of: Option<DefId>,
    /// Power a unit draws from its player's grid. It holds its fire while the grid is short.
    pub drain: i32,
    /// It runs over enemies on the ground whose `crushable` is lower (Zero Hour's `CrusherLevel`
    /// and `CrushableLevel`): 0 over nothing, 2 over soldiers, 3 over vehicles too.
    pub crusher: u32,
    pub crushable: u32,
    /// Half its length and half its width in Zero Hour: what a vehicle runs over lies within them,
    /// along and across its way. `body` is the hull as it is drawn, which it keeps out of others.
    pub hull: [Fx; 2],
    /// The computer doesn't drive it at people to run them over (`DONT_AUTO_CRUSH_INFANTRY`).
    pub wary: bool,
    /// It fires faster in numbers.
    pub horde: Option<Horde>,
    /// It leaves its factory as a veteran.
    pub veteran: bool,
    /// It is hidden for good (as by `PowerKind::Scramble`) once its player has researched this.
    pub stealth_by: Option<UpgradeId>,
    /// Its `blast` is there only once its player has researched this.
    pub blast_by: Option<UpgradeId>,
    /// What its `blast` is once its player has researched this.
    pub better_blast: Option<(UpgradeId, Blast)>,
    /// The weapon it has in place of the first once switched over (`AbilityKind::Switch`).
    pub other: Option<Weapon>,
    /// A plant switched over supplies this percent of its power, and loses this percent of its
    /// hit points a second.
    pub overcharge: Option<(i32, i32)>,
    /// Standing still, it washes away poison and radiation this near; zero for everything else.
    pub cleans: Fx,
    pub crew: Option<Crew>,
    /// The weapon it helps with when one like it fires and it has nothing to shoot at itself.
    pub assist: Option<Weapon>,
    /// The plane that brings its `income`, which is paid once the crates are down.
    pub supplied_by: Option<DefId>,
    /// What it lets its player see of their enemies, by what they have researched.
    pub taps: Option<Taps>,
    /// A drone that follows a vehicle: hit points it gives the vehicle back a second while that has
    /// less than `World::DRONE_MENDS` percent of its own.
    pub mends: i32,
    /// Guns on top of a vehicle that fire by themselves at whoever comes within reach, whatever
    /// it does: one for the ground, one for the air (an Overlord's Gattling Cannon).
    pub guns: [Option<Weapon>; 2],
    /// A building that has its `AbilityKind::Fit` from the start.
    pub fitted: bool,
    /// It works over the satellite link: an outage (`crate::link`) keeps it from sending anything,
    /// and what flies hangs still.
    pub linked: bool,
    /// A boat: it goes by water alone (`crate::sea`).
    pub floats: bool,
    /// It has to stand by the water, where it launches its boats.
    pub shore: bool,
    /// Nobody sits in it: there is no crew to kill and no seat to take.
    pub robot: bool,
}

/// When a unit without orders, or under way, fires at what comes within its reach (Zero Hour's
/// `AutoAcquireEnemiesWhenIdle`). On an attack-move, on guard or told to hold it always does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unasked {
    /// Artillery and planes wait for an order.
    Never,
    /// Unless it is hidden, which a shot would end.
    InSight,
    /// Even then (`Yes Stealthed`).
    Hidden,
}

/// What a unit does when an enemy hits it or a friend near it, if a person commands it (Zero Hour's
/// `CANNOT_RETALIATE` and `DRONE`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StrikesBack {
    /// It goes after them.
    Yes,
    /// It doesn't, but others do for it.
    Never,
    /// Nor does anybody for it.
    Drone,
}

/// What sets a plane apart from a helicopter: it can't stand still in the air, is filled up only
/// on its stand, and may fly to an attack faster, and home slower, than it otherwise does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Jet {
    pub attack_speed: Fx,
    pub return_speed: Fx,
    /// The same two once it is badly damaged.
    pub damaged: [Fx; 2],
}

/// The stands of an airfield, one a plane, in a row along x while it faces 0; they turn with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hangar {
    pub stands: u8,
    /// Where the first is, from the airfield's centre, and how far it is to the next.
    pub first: Vec2,
    pub step: Fx,
    /// The runway, which runs along `x`: from where, to where, and its `y`, from the centre.
    pub runway: [Fx; 3],
    /// Hit points a plane on its stand gets back a second.
    pub mends: i32,
}

/// Zero Hour's `BaseRegenDelay`, 3 s.
pub const REGEN_CALM_TICKS: u32 = 3 * crate::world::TICKS_PER_SECOND;

/// How long after the last hit an elite unit begins to mend itself (`StartHealingDelay`).
pub const HEAL_CALM_TICKS: u32 = 5 * crate::world::TICKS_PER_SECOND;

/// How many points of `hp` and damage make one shown to a player: Zero Hour's small shots (5 at
/// 25%) need the finer grain.
pub const HP_SCALE: i32 = 100;
/// The most items in one building's queue: its command bar's nine slots.
pub const QUEUE: usize = 9;
/// No supply center closer to a supply source than this, edge to edge. src: Zero Hour's `GameData`
/// (`SupplyBuildBorder` 20 of its units).
pub const SUPPLY_BORDER: Fx = Fx::from_int(5);
/// What each side usually starts with.
pub const START_CREDITS: i64 = 10_000;

/// A unit's ranks: the experience from kills that reaches each, and what they bring.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Veterancy {
    pub experience: [u32; 3],
    pub gains: Gains,
}

/// What Zero Hour's ranks (veteran, elite, heroic) bring, in percent of a recruit's figures;
/// each rank's replaces the one's below it. `heal` is what a unit regains a
/// second from the second rank on, once it hasn't been hit for `HEAL_CALM_TICKS`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Gains {
    pub health: [i32; 3],
    pub damage: [i32; 3],
    pub rate: [i32; 3],
    pub heal: i32,
}

impl Def {
    /// The way a building placed to face `facing` does: one on a shore always launches into the
    /// water, however it is turned.
    pub fn faces(&self, facing: Angle) -> Angle {
        if self.shore { Angle(0) } else { facing }
    }

    pub fn is_building(&self) -> bool {
        matches!(self.class, Class::Building { .. })
    }

    /// A building of a player's base: not a civilian building held, nor a bunker a unit
    /// turned into. Only these are defended; `counts_for_victory` narrows them to those that
    /// keep a player in the game.
    pub fn is_base(&self) -> bool {
        self.is_building() && !matches!(self.role(), Some(BuildingRole::Civilian | BuildingRole::Bunker))
    }

    /// A building that keeps its player in a skirmish, Zero Hour's `MP_COUNT_FOR_VICTORY`: a
    /// base building, not a base defence or a tunnel (Zero Hour's Fire Base,
    /// Patriot, Gattling Cannon, Stinger Site and Tunnel Network don't count), and no unit, constructors included. Every skirmish there is lost with the last
    /// such building (`VictoryConditions::hasSinglePlayerBeenDefeated` under the
    /// `VICTORY_NOBUILDINGS` that `GameLogic::startNewGame` sets), however many units are left.
    pub fn counts_for_victory(&self) -> bool {
        self.is_base() && !matches!(self.role(), Some(BuildingRole::Defense | BuildingRole::Tunnel))
    }

    pub fn is_unit(&self) -> bool {
        matches!(self.class, Class::Unit { .. })
    }

    /// The weapon a unit, or a base defence, fires.
    pub fn weapon(&self) -> Option<Weapon> {
        match self.class {
            Class::Unit { weapon, .. } | Class::Building { weapon, .. } => weapon,
            _ => None,
        }
    }

    /// Whether it can be sent to fight: it has a weapon, if only once it is set up.
    pub fn fights(&self) -> bool {
        self.weapon().is_some() || self.deploy.is_some()
    }

    /// Whether its gun turns by itself while it drives; one that fires only set up doesn't.
    pub fn fires_driving(&self) -> bool {
        self.turret.is_some() && self.weapon().is_some() && self.is_unit() && !self.flies()
    }

    pub fn collector(&self) -> Option<CollectorSpec> {
        match self.class {
            Class::Unit { collector, .. } => collector,
            _ => None,
        }
    }

    /// The weapon in use: the deployed one while `deployed`, else the class weapon.
    pub fn weapon_for(&self, deployed: bool) -> Option<Weapon> {
        match (deployed, self.deploy) {
            (true, Some(d)) => Some(d.weapon),
            _ => self.weapon(),
        }
    }

    pub fn is_constructor(&self) -> bool {
        matches!(self.class, Class::Unit { constructor: true, .. })
    }

    pub fn speed(&self) -> Fx {
        match self.class {
            Class::Unit { speed, .. } => speed,
            _ => Fx::ZERO,
        }
    }

    pub fn flies(&self) -> bool {
        matches!(self.class, Class::Unit { flies: true, .. })
    }

    /// A support power's aircraft: flies and is never built (no build time), only launched by
    /// a power for one pass.
    pub fn is_support_jet(&self) -> bool {
        self.flies() && self.build_ticks == 0
    }

    /// Armed infantry, the only units that enter garrisons (the alpha's `IncludeInfantry`;
    /// constructors and collectors stay out).
    pub fn can_garrison(&self) -> bool {
        let able = self.weapon().is_some() || !self.abilities.is_empty();
        self.is_unit() && !self.flies() && self.armour == Armour::Infantry && able && self.crowd == 0
    }

    pub fn role(&self) -> Option<BuildingRole> {
        match self.class {
            Class::Building { role, .. } => Some(role),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct GeneralId(pub u16);

/// A general a player picks within a faction: what makes them different from the side they fight
/// for. Zero Hour's nine are the model.
#[derive(Clone, Debug)]
pub struct General {
    pub name: &'static str,
    /// What they are about, in a line for the player.
    pub text: &'static str,
    pub faction: Faction,
    /// `(the side's def, the general's own version of it)`.
    pub changes: &'static [(DefId, DefId)],
    /// Units and buildings of the side they do without.
    pub without: &'static [DefId],
    /// Sciences of the side they can't buy, and with them the powers those bring.
    pub shut: &'static [ScienceId],
    /// Sciences they get at another rank than their side.
    pub ranks: &'static [(ScienceId, u8)],
}

/// What the Easy opponent of a side, or of some of its generals, has in the field in a skirmish.
#[derive(Clone, Copy, Debug)]
pub struct Teams {
    pub faction: Faction,
    /// Empty: all of the side's who have none of their own.
    pub generals: &'static [GeneralId],
    /// Its teams go out this many ticks apart.
    pub every: u32,
    /// From which tick on, what (the side's def), how many more of it.
    pub units: &'static [(u32, DefId, u32)],
}

/// A power a player uses from the points sheet or a superweapon. Aimed at a point the player has
/// explored, unless it is `blind`, then unavailable for `cooldown_ticks`. One that `requires` a
/// building is possible `first_ticks` after the player's first one of them is finished; while none
/// stands the power is unavailable, and a new one charges it from the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Power {
    pub name: &'static str,
    pub kind: PowerKind,
    pub first_ticks: u32,
    pub cooldown_ticks: u32,
    pub blind: bool,
    pub requires: Option<DefId>,
    /// The science that buys it (`Science`): ready as soon as bought, and from then on its time
    /// runs whether or not the building it `requires` stands; it can't be used without one.
    pub science: Option<ScienceId>,
    /// The generals whose it is; one of the same name their side has is replaced by it. Empty: the
    /// whole side's.
    pub generals: &'static [GeneralId],
    /// What further sciences make of it, the best one owned last.
    pub levels: &'static [(ScienceId, PowerKind)],
    /// What research makes of it: a bigger bomb.
    pub better: &'static [(UpgradeId, PowerKind)],
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ScienceId(pub u16);

/// What a general's point buys for the rest of the match (Zero Hour's `Science`), once the
/// player has reached `rank` (`Rules::ranks`) and has the one it comes `after`. Powers and units
/// name the science they need; besides, units of `trains` leave their factory as veterans, and
/// each enemy destroyed pays `bounty` percent of its price (the best of those owned).
#[derive(Clone, Debug)]
pub struct Science {
    pub name: &'static str,
    /// What it brings, in a line for the player.
    pub text: &'static str,
    /// `None`: every side's.
    pub faction: Option<Faction>,
    /// The only generals who can buy it, if it names any.
    pub generals: &'static [GeneralId],
    /// See `Rules::science_rank`, for a general may have it at another.
    pub rank: u8,
    pub after: Option<ScienceId>,
    pub trains: &'static [DefId],
    pub bounty: i64,
}

/// What a support plane lets go of over its target, piece by piece (`PowerKind::Flyby`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cargo {
    Bomb(Blast),
    /// A soldier (or vehicle) on a parachute.
    Unit(DefId),
    /// An area effect; its delay counts from when it is let go.
    Field(Field),
    /// Crates worth this much to whoever they were sent to.
    Supplies(i64),
    /// Hidden mines strewn within `spread` of where it bursts, each going off once, as `blast`,
    /// when an enemy on the ground comes within `trip` of it.
    Mines {
        count: u32,
        spread: Fx,
        trip: Fx,
        blast: Blast,
    },
}

/// Where what a volley sends (`PowerKind::Volley`) sets out from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The building the power requires: gone, nothing more leaves it.
    Site,
    /// The map edge behind the player's start.
    Edge,
    /// The air over the spot itself, which its player sees meanwhile: each goes for an enemy on
    /// the ground within the volley's `spread`.
    There,
    /// The water (`World::torpedo_run`): each swims to where the spot is nearest, and goes off
    /// at the bridge or building there.
    Water,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerKind {
    /// `shells` shells of `blast` come down on spots drawn at random within `spread` of the
    /// point, one every `every_ticks` after `delay_ticks`: fired from the building the power
    /// requires at `speed`, or, with a `speed` of zero, out of nowhere.
    Shelling { shells: u32, delay_ticks: u32, every_ticks: u32, speed: Fx, spread: Fx, blast: Blast },
    /// `planes` aircraft of `def` fly in from the map edge behind the player's start, side by side `gap` apart, and out
    /// the far edge. Each lets go
    /// of `count` pieces of `cargo`, one every `every_ticks` and `spacing` further on, in a line
    /// centred on its aim point; a piece takes `fall_ticks` to come down. A plane shot down
    /// before it is there brings nothing.
    Flyby { def: DefId, planes: u32, gap: Fx, count: u32, every_ticks: u32, spacing: Fx, fall_ticks: u32, cargo: Cargo },
    /// From `delay_ticks` on, for `ticks`, a beam burns what is within `radius` of its foot,
    /// `pulses` times `damage` in all. The foot winds through the point on an S `length` long and
    /// `sway` wide to either side, along the line from the building that fires it; using the
    /// power again meanwhile sends the foot to a new point at `speed`. The beam ends with its
    /// building.
    Beam {
        delay_ticks: u32,
        ticks: u32,
        pulses: u32,
        damage: i32,
        kind: DamageKind,
        radius: Fx,
        length: Fx,
        sway: Fx,
        speed: Fx,
    },
    /// One aircraft of `def` circles the point at `orbit` from it for `ticks`, `speed` its pace on
    /// the circle, and fires both its weapons at the enemies on the ground it sees within `area`
    /// of the point, those nearest its aim first. Using the power again meanwhile moves its aim.
    Gunship { def: DefId, ticks: u32, area: Fx, orbit: Fx, speed: Fx },
    /// Aimed at an enemy supply center the player can see: its owner loses up to `credits` to
    /// them.
    CashHack { credits: i64 },
    /// A building of `def` stands at the point, finished, after `delay_ticks`: open ground, as
    /// for any building.
    Raise { def: DefId, delay_ticks: u32 },
    /// The player's own ground units within `radius` of the point are stealth units from now on.
    Scramble { radius: Fx },
    /// `count` things of `def` (`Order::Strike`), one every `every_ticks` after `delay_ticks`, fly
    /// from `origin` to spots drawn at random within `spread` of the point, and each goes off
    /// there as `blast` unless it is shot down.
    Volley { def: DefId, count: u32, every_ticks: u32, delay_ticks: u32, spread: Fx, origin: Origin, blast: Blast },
    /// Everything within `radius` of the point is touched by the `Field` after its delay.
    Field(Field),
    /// `count` units of `def` appear at and around the point, which must be open ground. Aircraft hover over the point instead.
    Ambush { def: DefId, count: u32 },
}

/// An area power acting once, `delay_ticks` after the order, on what stands within `radius`
/// of the point then: the player's own units and buildings (only vehicles with `vehicles`) regain
/// up to `hp` hit points, and their units take on each of `allies`. Every status lasts `ticks`.
/// Support jets are left alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    pub radius: Fx,
    pub delay_ticks: u32,
    pub hp: i32,
    pub ticks: u32,
    /// `(kind, percent)` statuses for the player's own units.
    pub allies: [Option<(StatusKind, i32)>; 2],
    /// `(kind, percent)` statuses for enemy ground units.
    pub enemies: [Option<(StatusKind, i32)>; 2],
    pub vehicles: bool,
    /// An electromagnetic pulse: every enemy vehicle and building within reach stands still for
    /// `ticks`, and enemy aircraft in the air there fall.
    pub emp: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct UpgradeId(pub u16);

/// A one-time research: once done, `effects` apply to every current and future entity of each
/// listed def the player owns. Researched in a building's production queue, like Zero Hour's
/// player upgrades; the buildings that offer it list it in `Def::researches`.
#[derive(Clone, Debug)]
pub struct Upgrade {
    pub name: &'static str,
    pub cost: Cost,
    pub research_ticks: u32,
    pub effects: &'static [(DefId, Effect)],
}

/// What an upgrade changes for one def. Percentages of the same kind add up rather than
/// multiply (two +25% damage upgrades make +50%), the way Zero Hour stacks weapon bonuses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    /// Weapon damage, in percent of normal.
    /// Of `top`, the guns on top of it (`Def::guns`), else all the others.
    Damage { percent: i32, top: bool },
    /// Rate of fire, in percent of normal (Zero Hour's `RATE_OF_FIRE`): the time between shots
    /// and a clip's reload are divided by it.
    Rate { percent: i32 },
    /// Rate of fire in a horde (`Def::horde`), in percent of normal.
    Horde { percent: i32 },
    /// Weapon range, in percent of normal.
    Range { percent: i32 },
    /// More maximum hit points; existing entities gain the same amount of current ones.
    Health { add: i32 },
    /// Experience from what it does, in percent of normal.
    Experience { percent: i32 },
    /// At least this speed, and this one while badly damaged.
    Speed { speed: Fx, damaged: Fx },
    /// Other armour.
    Resists(&'static Resists),
    /// This share of the missiles fired at it in the air, in percent, goes after its flares.
    Evade { percent: i32 },
    /// Hit points regained a second.
    Mend { hp: i32 },
    /// Credits on top of what a collector brings home at a time.
    Load { credits: i64 },
    /// Another weapon in place of the first.
    Weapon(&'static Weapon),
    /// A second weapon, the main one against vehicles and buildings if it `leads`
    /// (`Def::second_leads`).
    Second { weapon: &'static Weapon, leads: bool },
    /// What its shots leave where they hit.
    Leaves(Residue),
    /// Its aura mends this percent of what it does, and speeds its side's fire up by so many more.
    Aura { share: i32, rate: i32 },
    /// It no longer goes up when destroyed (`Def::blast`).
    Safe,
    /// Its hits get at whoever is in a building: they are driven out, taking this much of the
    /// weapon's kind.
    Busts { damage: i32 },
    /// It and what it sends are flown over a fibre: proof against interference and outages.
    Wired,
}

pub struct Rules {
    pub defs: &'static [Def],
    pub generals: &'static [General],
    pub upgrades: &'static [Upgrade],
    /// Each faction's powers, in slot order.
    pub support: &'static [(Faction, Power)],
    /// What general's points buy, by `ScienceId`.
    pub sciences: &'static [Science],
    /// A player's ranks within a match: the skill (what their victims were worth) that reaches
    /// each, and the points it brings.
    pub ranks: &'static [(u32, u32)],
    /// Easy's teams.
    pub easy: &'static [Teams],
    /// The missions, by `MissionId` (`crate::mission`).
    pub missions: &'static [crate::mission::Mission],
}

impl Rules {
    pub fn def(&self, id: DefId) -> &Def {
        &self.defs[id.0 as usize]
    }

    pub fn find(&self, name: &str) -> Option<DefId> {
        self.defs.iter().position(|d| d.name == name).map(|i| DefId(i as u16))
    }

    pub fn general(&self, id: GeneralId) -> &General {
        &self.generals[id.0 as usize]
    }

    pub fn upgrade(&self, id: UpgradeId) -> &Upgrade {
        &self.upgrades[id.0 as usize]
    }

    pub fn science(&self, id: ScienceId) -> &Science {
        &self.sciences[id.0 as usize]
    }

    pub fn find_science(&self, name: &str) -> Option<ScienceId> {
        self.sciences.iter().position(|s| s.name == name).map(|i| ScienceId(i as u16))
    }

    /// The powers of `faction` under `general`, in slot order: their side's, without those they
    /// can't buy the science for, each replaced by their own of the same name if they have one,
    /// and then what else they have.
    pub fn support_powers(&self, faction: Faction, general: Option<GeneralId>) -> Vec<&Power> {
        let all = || self.support.iter().filter(|(f, _)| *f == faction).map(|(_, p)| p);
        let own: Vec<&Power> = all().filter(|p| general.is_some_and(|g| p.generals.contains(&g))).collect();
        let shut = general.map_or(&[][..], |g| self.general(g).shut);
        let sides = || all().filter(|p| p.generals.is_empty());
        let mut out: Vec<&Power> = sides()
            .filter_map(|p| {
                let theirs = own.iter().find(|o| o.name == p.name).copied();
                theirs.or(Some(p).filter(|p| p.science.is_none_or(|s| !shut.contains(&s))))
            })
            .collect();
        out.extend(own.iter().filter(|o| !sides().any(|p| p.name == o.name)));
        out
    }

    /// Whether a player of `faction` under `general` can ever buy `science`.
    pub fn science_open(&self, science: ScienceId, faction: Faction, general: Option<GeneralId>) -> bool {
        let s = self.science(science);
        s.faction.is_none_or(|f| f == faction)
            && (s.generals.is_empty() || general.is_some_and(|g| s.generals.contains(&g)))
            && general.is_none_or(|g| !self.general(g).shut.contains(&science))
    }

    /// The rank a player under `general` can buy `science` from.
    pub fn science_rank(&self, science: ScienceId, general: Option<GeneralId>) -> u8 {
        let other = general.and_then(|g| self.general(g).ranks.iter().find(|r| r.0 == science));
        other.map_or(self.science(science).rank, |r| r.1)
    }

    /// The side's def that `def` stands in for (`Def::like`), or `def` itself.
    pub fn kind(&self, def: DefId) -> DefId {
        self.def(def).like.unwrap_or(def)
    }

    /// What a player under `general` has instead of `def`: the general's own version of it, if
    /// there is one.
    pub fn own(&self, general: Option<GeneralId>, def: DefId) -> DefId {
        let changes = general.map_or(&[][..], |g| self.general(g).changes);
        changes.iter().find(|c| c.0 == def).map_or(def, |c| c.1)
    }

    /// The teams of an Easy opponent of `faction` under `general`.
    pub fn easy_teams(&self, faction: Faction, general: Option<GeneralId>) -> Option<&'static Teams> {
        let theirs = |t: &&Teams| general.is_some_and(|g| t.generals.contains(&g));
        let own = self.easy.iter().find(theirs);
        own.or_else(|| self.easy.iter().find(|t| t.faction == faction && t.generals.is_empty()))
    }

    /// Whether what holds for `named` holds for `def`: it is that, a general's own version of it, or
    /// that as it is fitted out.
    pub fn counts_as(&self, def: DefId, named: DefId) -> bool {
        def == named || self.kind(def) == named || self.def(def).version_of == Some(named)
    }

    /// Whether `group`, a list of the sides' defs, names `def` or what it stands in for.
    pub fn names(&self, group: &[DefId], def: DefId) -> bool {
        group.contains(&self.kind(def))
    }

    pub fn mission(&self, id: crate::mission::MissionId) -> &crate::mission::Mission {
        &self.missions[id.0 as usize]
    }

    pub fn find_mission(&self, key: &str) -> Option<crate::mission::MissionId> {
        self.missions.iter().position(|m| m.key == key).map(|i| crate::mission::MissionId(i as u16))
    }

    pub fn find_general(&self, name: &str) -> Option<GeneralId> {
        self.generals.iter().position(|g| g.name.eq_ignore_ascii_case(name)).map(|i| GeneralId(i as u16))
    }

    /// What `maker` offers a player under `general`: the units it trains (a factory), or the
    /// buildings it places (a constructor), without those the general does without, the rest in
    /// the general's version.
    pub fn offers_for(&self, general: Option<GeneralId>, maker: DefId) -> Vec<DefId> {
        let d = self.def(maker);
        let without = general.map_or(&[][..], |g| self.general(g).without);
        let list = if d.is_constructor() { d.builds } else { d.produces };
        list.iter().filter(|u| !without.contains(u)).map(|&u| self.own(general, u)).collect()
    }
}

/// Every power a player of `faction` under `general` has, by slot: `None` for one no science of
/// theirs has bought, so each keeps its slot and key.
pub fn powers(
    rules: &Rules,
    faction: Faction,
    general: Option<GeneralId>,
    sciences: &[ScienceId],
    upgrades: &[UpgradeId],
) -> Vec<Option<Power>> {
    rules.support_powers(faction, general).into_iter().map(|&p| bought(p, sciences, upgrades)).collect()
}

/// `power` as `sciences` and `upgrades` have it: `None` without the science that buys it, else at
/// its best.
fn bought(mut power: Power, sciences: &[ScienceId], upgrades: &[UpgradeId]) -> Option<Power> {
    if power.science.is_some_and(|s| !sciences.contains(&s)) {
        return None;
    }
    if let Some(&(_, kind)) = power.levels.iter().rfind(|(s, _)| sciences.contains(s)) {
        power.kind = kind;
    }
    if let Some(&(_, kind)) = power.better.iter().rfind(|(u, _)| upgrades.contains(u)) {
        power.kind = kind;
    }
    Some(power)
}
