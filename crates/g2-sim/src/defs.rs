use crate::fixed::{Fx, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Faction {
    Eu,
    Apa,
    Gla,
}

impl Faction {
    pub const ALL: [Faction; 3] = [Faction::Eu, Faction::Apa, Faction::Gla];

    /// The GLA runs without a power grid (its command center supplies 0 power).
    pub fn uses_power(self) -> bool {
        !matches!(self, Faction::Gla)
    }

    pub fn name(self) -> &'static str {
        match self {
            Faction::Eu => "European Union",
            Faction::Apa => "Asia-Pacific Alliance",
            Faction::Gla => "Global Liberation Army",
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
pub struct CollectorSpec {
    pub capacity: i64,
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
        /// Sources power consumers whose centre lies within this distance.
        power_radius: Fx,
        role: BuildingRole,
        /// Base defences fire this from where they stand.
        weapon: Option<Weapon>,
    },
    SupplyPile,
    OilWell,
}

/// Armour classes from the archived unit cards ("Infantry", "Light", "Heavy, Mechanical",
/// "Structure"). A weapon's damage against each is its base damage plus a per-class bonus,
/// the way the cards state it ("40 (Bonus: 30 vs. Light)").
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
/// shooter's centre (and, for a shell, at least `min_range` away). Without a `shell` the hit is
/// instant and deals `damage_vs(armour)` to that target. With one it lobs a shell at the spot
/// the target stood on when it fired; the shell lands after its flight time and damages every
/// ground enemy within `radius` of that spot, so a unit that moved away is missed. `air_range`,
/// when set, is the range against aircraft (the alpha's rocket squads reach further up).
/// `garrison_bonus` is extra damage against a building with units inside (the Thunderfist
/// howitzer's card: "+100 vs. garrisoned buildings"). A `suicidal` weapon is its unit's own
/// charge (the Bomb Truck's, the alpha's `Suicidal`): firing it destroys the unit, which sets
/// off its `Def::blast` instead of dealing the weapon's damage. A direct-fire weapon with a
/// `splash` also hits the other enemy ground units and buildings around its target (the
/// alpha's `RtsWeaponAbilitySphereDamage`): full damage within three quarters of it, 40% out
/// to the whole of it. `structure_percent` is the share of its damage (bonus included) a
/// structure takes: Zero Hour's `StructureArmor` takes its infantry's `SMALL_ARMS` and
/// `INFANTRY_MISSILE` at 50%, everything else here at 100%. Direct fire only.
///
/// A weapon with a `kind` follows Zero Hour's rules instead: its damage against a target is the
/// share the target's `Def::resists` lets through, `bonus` and `structure_percent` don't count,
/// and its `splash` (or its shell's radius) deals full damage throughout, with `outer` beyond.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Weapon {
    pub damage: i32,
    /// Extra damage per armour class, indexed by `Armour as usize`; may be negative.
    pub bonus: [i32; 4],
    pub range: Fx,
    pub cooldown_ticks: u32,
    pub shell: Option<Shell>,
    pub targets: Targets,
    pub air_range: Option<Fx>,
    pub garrison_bonus: i32,
    pub suicidal: bool,
    pub splash: Fx,
    pub structure_percent: i32,
    pub kind: Option<DamageKind>,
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
}

/// Lasers that shoot down enemy missiles about to hit within `range` of the unit, one every
/// `ticks` (Zero Hour's `PointDefenseLaserUpdate`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Guard {
    pub range: Fx,
    pub ticks: u32,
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

/// What a shell leaves where it lands: `damage` of `kind` a second for `ticks`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Residue {
    pub radius: Fx,
    pub damage: i32,
    pub ticks: u32,
    pub kind: Option<DamageKind>,
}

impl Weapon {
    pub fn is_missile(&self) -> bool {
        use DamageKind::*;
        self.missile || matches!(self.kind, Some(InfantryMissile | JetMissile | StealthJetMissile))
    }

    /// At least 1, so every hit counts.
    pub fn damage_vs(&self, armour: Armour) -> i32 {
        let d = (self.damage + self.bonus[armour as usize]).max(1);
        if armour == Armour::Structure { (d * self.structure_percent / 100).max(1) } else { d }
    }

    /// Its damage to a `def`: 0 if the def is proof against its kind.
    pub fn damage_to(&self, def: &Def) -> i32 {
        match (self.kind, def.resists) {
            (Some(kind), Some(r)) => resisted(self.damage, kind, r),
            _ => self.damage_vs(def.armour),
        }
    }

    /// Whether it can hurt a `def` at all: it reaches its domain (ground or air), and the def
    /// isn't proof against it.
    pub fn harms(&self, def: &Def) -> bool {
        self.harms_at(def, def.flies())
    }

    /// `harms`, for one that is in the air or, a plane on its stand, isn't.
    pub fn harms_at(&self, def: &Def, aloft: bool) -> bool {
        self.targets.hits(aloft) && (self.suicidal || self.mark.is_some() || self.damage_to(def) > 0)
    }

    /// The closest a target's edge may be: its own minimum range or its shell's.
    pub fn near(&self) -> Fx {
        self.shell.map_or(self.min_range, |s| s.min_range.max(self.min_range))
    }

    /// Its reach against a target that flies or not; `None` if it can't fire at one.
    pub fn range_vs(&self, flying: bool) -> Option<Fx> {
        self.targets.hits(flying).then(|| if flying { self.air_range.unwrap_or(self.range) } else { self.range })
    }
}

/// An artillery shell. Splash hurts enemies only: friendly fire would need an AI that avoids it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shell {
    /// Units within this distance of the impact point (edge, not centre) are hit.
    pub radius: Fx,
    /// World units per tick; flight time is the distance over this, at least one tick.
    pub speed: Fx,
    /// No firing at targets whose edge is closer than this.
    pub min_range: Fx,
    pub residue: Option<Residue>,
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
/// up to `capacity` units (a squad takes one place). With `fires`, they shoot out from its edge
/// with `range_bonus` added to their weapons' reach; inside they can't be targeted, and die
/// with it. With `heal_ticks` above 0, a unit inside regains its full hit points over that
/// long (Zero Hour's tunnel `TimeForFullHeal`). `only` those defs may enter, if it names any,
/// and each inside earns `earn`'s credits every so many ticks (its Internet Center).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Garrison {
    pub capacity: u32,
    pub fires: bool,
    pub range_bonus: Fx,
    pub heal_ticks: u32,
    pub only: &'static [DefId],
    pub earn: Option<(i64, u32)>,
}

/// A unit's aimed special shot (the Shadow Tank's Particle Accelerator): fired once at a
/// chosen target on command, then recharging for `cooldown_ticks`. It reveals a stealth unit
/// as any shot does. With a `blast` the shot is a projectile that sets that blast off where
/// the target stood (the Sunstorm's uranium rod) instead of hitting the target directly.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Special {
    pub name: &'static str,
    pub weapon: Weapon,
    pub cooldown_ticks: u32,
    pub blast: Option<Blast>,
}

/// What an entity's timed status changes (`entity::Status`), in percent of normal.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum StatusKind {
    /// Damage taken (below 100: tougher).
    Toughness,
    /// Damage its weapons deal.
    Damage,
    /// Movement speed.
    Speed,
    /// How far it sees.
    Sight,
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

/// The most abilities one unit has (the alpha's heroes have three active ones).
pub const MAX_ABILITIES: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AbilityKind {
    /// The unit, and its player's units within `radius` of it (only infantry with `infantry`;
    /// none at radius 0), take on each of `statuses`; with `cloak_ticks` above 0 the unit
    /// itself is also hidden that long, as by a cloaking power (Nitro, Radar Pulse, a hero's
    /// rally or camouflage).
    Boost { statuses: [Option<StatusEffect>; 2], radius: Fx, infantry: bool, cloak_ticks: u32 },
    /// The unit destroys itself at once, setting off its `Def::blast`.
    Detonate,
    /// Aimed at a point within `range`: `shells` shells of `blast` (its damage and radius) are
    /// thrown at it, one every `every_ticks` from the cast, flying at `speed` and landing on
    /// and around it no further than `spread` out; then `blast`'s cloud, if it has one, burns
    /// at the point from the last landing.
    Throw { range: Fx, blast: Blast, shells: u32, every_ticks: u32, spread: Fx, speed: Fx },
    /// Aimed at a point within `range`: `field` takes effect there, as an area power's does.
    Area { range: Fx, field: Field },
    /// Aimed at an enemy within the weapon's reach: one shot of `weapon` at it.
    Shot { weapon: Weapon },
    /// Aimed at a point within `range`: a hidden trap lies there until an enemy aircraft comes
    /// within `radius` of it; then every enemy aircraft that near takes `damage`, and the
    /// trap is spent.
    Trap { range: Fx, radius: Fx, damage: i32 },
    /// Aimed at a point within `range`: every other armed infantry unit of the player's within
    /// `radius` of it is destroyed, each setting off `blast` where it stood.
    Sacrifice { range: Fx, radius: Fx, blast: Blast },
    /// Aimed at one enemy whose edge is within `range` of its own: the unit stands there for `ticks`, in
    /// plain sight even if it is stealthy, and `act` is done.
    Act { range: Fx, ticks: u32, act: Act },
    /// The unit settles where it stands for `ticks`, then earns `credits` every `every` ticks
    /// until it is given another order (Zero Hour's hackers).
    Earn { ticks: u32, credits: i64, every: u32 },
    /// The charges with no fuse that the unit has set (`Act::Charge`) go off.
    TouchOff,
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
            Act::Disable { vehicle: true, .. } | Act::Hijack | Act::Unman => vehicle,
            Act::Disable { .. } => def.is_building(),
            Act::Steal { .. } => matches!(role, Some(BuildingRole::SupplyCenter { .. })),
            Act::Sabotage { .. } => def.is_building() && !fixed,
            Act::Charge { .. } => def.is_building() || vehicle,
        }
    }
}

/// What an ability is aimed at, and from how far.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AbilityAim {
    /// Used where the unit stands.
    Here,
    /// A point on the ground within this distance of the unit's centre.
    Point(Fx),
    /// An enemy whose edge is within this distance (its weapon's reach).
    Unit(Weapon),
    /// An enemy this can be done to, whose edge is within this distance of the unit's.
    Do(Fx, Act),
}

impl AbilityKind {
    pub fn aim(&self) -> AbilityAim {
        match *self {
            AbilityKind::Boost { .. } | AbilityKind::Detonate | AbilityKind::Earn { .. } | AbilityKind::TouchOff => {
                AbilityAim::Here
            }
            AbilityKind::Act { range, act, .. } => AbilityAim::Do(range, act),
            AbilityKind::Throw { range, .. }
            | AbilityKind::Area { range, .. }
            | AbilityKind::Trap { range, .. }
            | AbilityKind::Sacrifice { range, .. } => AbilityAim::Point(range),
            AbilityKind::Shot { weapon } => AbilityAim::Unit(weapon),
        }
    }
}

/// What goes off where a unit is destroyed, however it dies (the alpha's `PartingShot`
/// weapons): on the next tick, `damage` (plus `bonus` per armour class) to every enemy ground
/// unit and building whose edge is within `radius`, then a cloud of `cloud_radius` dealing
/// `cloud_damage` every second for `cloud_ticks` (none when `cloud_ticks` is 0). Allies are
/// spared, as by every blast.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Blast {
    pub damage: i32,
    pub bonus: [i32; 4],
    pub radius: Fx,
    /// As a weapon's (`Weapon::kind`, `Weapon::outer`).
    pub kind: Option<DamageKind>,
    pub outer: Option<Outer>,
    pub cloud_radius: Fx,
    pub cloud_damage: i32,
    pub cloud_ticks: u32,
    pub cloud_kind: Option<DamageKind>,
}

/// What a shell, a blast or a weapon's splash does around the point it bursts at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Burst {
    pub damage: i32,
    pub bonus: [i32; 4],
    pub radius: Fx,
    pub kind: Option<DamageKind>,
    pub outer: Option<Outer>,
}

impl Burst {
    /// Its damage to a `def` whose edge is `gap` from the burst; `None` out of its reach or
    /// for a def proof against it.
    pub fn damage_at(&self, def: &Def, gap: Fx) -> Option<i32> {
        let damage = if gap <= self.radius {
            self.damage
        } else {
            let o = self.outer.filter(|o| gap <= o.radius)?;
            let lost = (self.damage - o.damage) as i64 * (gap - self.radius).0 / (o.radius - self.radius).0.max(1);
            if o.fades { self.damage - lost as i32 } else { o.damage }
        };
        match (self.kind, def.resists) {
            (Some(kind), Some(r)) => Some(resisted(damage, kind, r)).filter(|&d| d > 0),
            _ => Some((damage + self.bonus[def.armour as usize]).max(1)),
        }
    }
}

impl Blast {
    pub fn burst(&self) -> Burst {
        Burst { damage: self.damage, bonus: self.bonus, radius: self.radius, kind: self.kind, outer: self.outer }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuildingRole {
    CommandCenter,
    SupplyCenter {
        collector_cap: u32,
    },
    PowerPlant,
    /// Must be placed on a free oil well; pays `credits_per_second` until the well runs dry.
    OilDerrick {
        credits_per_second: i64,
    },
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
    /// What a unit turns into where it stands (the GLA Battle Bus's bunker, `Def::becomes`):
    /// immobile, holds infantry who fire out, and doesn't keep a player in the game.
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
    /// What share of each kind of damage it takes; `None` under the older rules, where
    /// `armour` alone says.
    pub resists: Option<&'static Resists>,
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
    /// Turns into this def on command or on death (the Battle Bus into its bunker), taking its
    /// occupants along; `None` for everything else.
    pub becomes: Option<DefId>,
    /// An aimed special shot fired on command (`Special`); `None` for everything else.
    pub special: Option<Special>,
    /// Abilities used on command (`Ability`), in key order; empty for everything else.
    pub abilities: &'static [Ability],
    /// At most one per player, standing or in training (the alpha's heroes, built one at a
    /// time).
    pub unique: bool,
    /// What goes off where it is destroyed (`Blast`); `None` for everything else.
    pub blast: Option<Blast>,
    /// Buildings its player must have standing before it can be built or trained: one of each
    /// group.
    pub needs: &'static [&'static [DefId]],
    /// Shut down while its player's grid is short of power (`Economy::grid`).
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
    /// How far it sees, for one that sees further than its weapon reaches; zero otherwise.
    pub sight: Fx,
    pub aura: Option<Aura>,
    pub guard: Option<Guard>,
    /// Who is inside when it leaves the factory or is finished, and how many.
    pub payload: Option<(DefId, u32)>,
    /// It has its weapon only once its player has researched this.
    pub armed_by: Option<UpgradeId>,
    /// As `becomes`, but only when it is destroyed.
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
    /// The science its player must have bought (`Science`), under rules that have them.
    pub science: Option<ScienceId>,
}

/// What sets a plane apart from a helicopter: it can't stand still in the air, is filled up only
/// on its stand, and may fly to an attack faster, and home slower, than it otherwise does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Jet {
    pub attack_speed: Fx,
    pub return_speed: Fx,
}

/// The stands of an airfield, one a plane, in a row along x.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hangar {
    pub stands: u8,
    /// Where the first is, from the airfield's centre, and how far it is to the next.
    pub first: Vec2,
    pub step: Fx,
    /// Hit points a plane on its stand gets back a second.
    pub mends: i32,
}

/// Zero Hour's `BaseRegenDelay`, 3 s.
pub const REGEN_CALM_TICKS: u32 = 3 * crate::world::TICKS_PER_SECOND;

/// How a match's economy works, where the older rules and Zero Hour's differ.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Economy {
    /// Power is one grid a player: what buildings supply against what they draw. Short of it,
    /// buildings that need power stop and everything is built slower, at the share supplied
    /// but at no less than 50% and no more than 80%. Otherwise plants power what stands within
    /// their radius, and what is unpowered works at half speed.
    pub grid: bool,
    /// A match opens with a supply center and collectors at work, not just a command center and
    /// a constructor.
    pub head_start: bool,
    /// A supply dock or center serves one collector at a time; the others wait.
    pub single_dock: bool,
    /// The most items in one building's queue.
    pub queue: usize,
    /// No supply center closer to a supply source than this, edge to edge.
    pub supply_border: Fx,
    /// What each side usually starts with.
    pub credits: i64,
}

impl Economy {
    pub const OLD: Economy = Economy {
        grid: false,
        head_start: true,
        single_dock: false,
        queue: 5,
        supply_border: Fx::ZERO,
        credits: 5_000,
    };
    /// src: Zero Hour's `GameData` (`SupplyBuildBorder` 20 of its units) and its command bar's
    /// nine queue slots.
    pub const ZERO_HOUR: Economy = Economy {
        grid: true,
        head_start: false,
        single_dock: true,
        queue: 9,
        supply_border: Fx::from_int(5),
        credits: 10_000,
    };
}

/// What a unit gains by rank, after the alpha's `RtsVeterancyComponentData`: three ranks at
/// `experience[i]` total experience from kills. Rank 1 adds `health` maximum hit points, rank 2
/// regains `idle_regen` hit points a second while the unit has no order, rank 3 fires faster:
/// `cooldown_percent` of the normal time between shots. A rank keeps every lower rank's gains.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Veterancy {
    pub experience: [u32; 3],
    pub health: i32,
    pub idle_regen: i32,
    pub cooldown_percent: u32,
    /// Zero Hour's gains instead of the three above.
    pub gains: Option<Gains>,
}

/// What Zero Hour's ranks (veteran, elite, heroic) bring, in percent of a recruit's figures;
/// each rank's replaces the one's below. `heal` is what a heroic unit regains a second.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Gains {
    pub health: [i32; 3],
    pub damage: [i32; 3],
    pub rate: [i32; 3],
    pub heal: i32,
}

impl Def {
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
    /// base building, not a base defence, a tunnel or an oil derrick (Zero Hour's Fire Base,
    /// Patriot, Gattling Cannon, Stinger Site, Tunnel Network and `TechOilDerrick` don't
    /// count), and no unit, constructors included. Every skirmish there is lost with the last
    /// such building (`VictoryConditions::hasSinglePlayerBeenDefeated` under the
    /// `VICTORY_NOBUILDINGS` that `GameLogic::startNewGame` sets), however many units are left.
    pub fn counts_for_victory(&self) -> bool {
        self.is_base()
            && !matches!(
                self.role(),
                Some(BuildingRole::Defense | BuildingRole::Tunnel | BuildingRole::OilDerrick { .. })
            )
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

/// A general a player picks within a faction. Generals 2 had several per faction, each with
/// "unique advantages … balanced with disadvantages" (2012 developer
/// blog in archive/wayback). Their exact rules are unknown; this models them as data, the way
#[derive(Clone, Debug)]
pub struct General {
    pub name: &'static str,
    pub faction: Faction,
    pub modifiers: &'static [Modifier],
    /// The general's power at rank 1, then its upgraded levels: the alpha's `GeneralPowers`
    /// lists three (`_lvl01` to `_lvl03`), the second from general rank 3, the third from 5.
    pub power: Option<Power>,
    pub power_levels: &'static [Power],
    /// Units (and defences) this general offers beyond, or instead of, the faction's: the
    /// alpha's `Units` list of `UnitProduced` and `UnitReplaced`.
    pub units: &'static [GeneralUnit],
    /// The perks this general may slot, cheapest rank first (the alpha's Perks 3.0: "about
    /// eight or nine perks ... unique per general").
    pub perks: &'static [PerkId],
}

/// One entry of a general's unit list: `unit` is offered by `at` (a factory that trains it,
/// or a constructor that places it, for a defence), in place of `replaces` where that is
/// given (in its slot), else in addition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneralUnit {
    pub unit: DefId,
    pub replaces: Option<DefId>,
    pub at: DefId,
}

/// The general rank from which each upgraded power level applies (level 2, level 3).
pub const POWER_LEVEL_RANKS: [u8; 2] = [3, 5];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PerkId(pub u16);

/// The most perks one player may slot: one per general rank, and the alpha's ranks end at 5.
pub const PERK_SLOTS: usize = 5;

/// A perk: a permanent, additive bonus a player slots into one of their general's perk slots
/// before a match. `effects` work like a finished upgrade's from the first tick; `power`
/// tunes the general's power; `adds_power` gives the player one more power (the alpha's "drop
/// pods" perks), after the faction's support powers. `rank` is the general rank it needs,
/// `price` its experience cost to buy, `requires` the lower tier that must be bought first
/// (the alpha shows all three).
#[derive(Clone, Debug)]
pub struct Perk {
    pub name: &'static str,
    pub description: &'static str,
    pub rank: u8,
    pub price: u32,
    pub requires: Option<PerkId>,
    pub effects: &'static [(DefId, Effect)],
    pub modifiers: &'static [Modifier],
    pub power: Option<PowerTuning>,
    pub adds_power: Option<Power>,
}

/// How a perk changes its general's power, in whole percent of normal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PowerTuning {
    /// Time between uses (also the wait for the first).
    Cooldown { percent: u32 },
    /// Barrage shell damage, ambush squad count, a field's damage, hit points and how long
    /// its statuses last.
    Strength { percent: u32 },
}

/// An active power: a general's, one of its faction's support powers, or one a perk adds.
/// Aimed at a point the player has explored, unless it is `blind` (the alpha's
/// `ShroudBlocksActivation` false: may aim into the fog), then unavailable for
/// `cooldown_ticks`. The first use is possible `first_ticks` into the match, or, for a power
/// that `requires` a building, `first_ticks` after the player's first one of them is
/// finished; while none stands the power is unavailable, and a new one charges it from the
/// start. A support power is a player's only from general `rank` on (Zero Hour's science
/// prerequisites, `SCIENCE_Rank1`/`3`/`5`); `rank` is 1 for every other power.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Power {
    pub name: &'static str,
    pub kind: PowerKind,
    pub first_ticks: u32,
    pub cooldown_ticks: u32,
    pub blind: bool,
    pub requires: Option<DefId>,
    pub rank: u8,
    /// The science that buys it (`Science`): ready as soon as bought, and from then on its time
    /// runs whether or not the building it `requires` stands; it can't be used without one.
    pub science: Option<ScienceId>,
    /// What further sciences make of it, the best one owned last.
    pub levels: &'static [(ScienceId, PowerKind)],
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
    /// Hidden mines strewn within `spread` of where it bursts, each going off once, as `blast`,
    /// when an enemy on the ground comes within `trip` of it.
    Mines {
        count: u32,
        spread: Fx,
        trip: Fx,
        blast: Blast,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerKind {
    /// `shells` shells of `blast` come down on spots drawn at random within `spread` of the
    /// point, one every `every_ticks` after `delay_ticks`: fired from the building the power
    /// requires at `speed`, or, with a `speed` of zero, out of nowhere.
    Shelling { shells: u32, delay_ticks: u32, every_ticks: u32, speed: Fx, spread: Fx, blast: Blast },
    /// `planes` aircraft of `def` fly in as an airstrike's jets do, `gap` apart, and each lets go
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
    /// `shells` artillery shells land around the point, one every `every_ticks` after
    /// `delay_ticks`, each like an artillery weapon's (damage, bonus, blast radius).
    Barrage { shells: u32, delay_ticks: u32, every_ticks: u32, damage: i32, bonus: [i32; 4], radius: Fx },
    /// Everything within `radius` of the point is touched by the `Field` after its delay.
    Field(Field),
    /// `count` units of `def` appear at and around the point, each on open ground (else the
    /// power is refused). Aircraft hover over the point instead.
    Ambush { def: DefId, count: u32 },
    /// `jets` aircraft of `def` fly in from the map edge behind the player's start, side by
    /// side `spread` apart, and fly out the far edge. Each drops `bombs` bombs `spacing` apart
    /// along its path, centred on its aim point; a bomb bursts like an artillery shell. Enemy
    /// anti-air can shoot the jets down, and a jet lost before its drop drops nothing.
    Airstrike { def: DefId, jets: u32, spread: Fx, bombs: u32, spacing: Fx, damage: i32, bonus: [i32; 4], radius: Fx },
    /// One aircraft of `def` flies over the point and out, seeing what it passes like any
    /// unit. It may be aimed at unexplored ground.
    Recon { def: DefId },
    /// `missiles` missiles launch from the required building (else the player's start) after
    /// `delay_ticks`, one every `every_ticks`, fly at `speed` and land on and around the point,
    /// `spread` apart, each bursting like an artillery shell. Then a cloud of `cloud_radius` at
    /// the point deals `cloud_damage` every second for `cloud_ticks` to enemy ground units and
    /// buildings in it.
    Missiles {
        missiles: u32,
        delay_ticks: u32,
        every_ticks: u32,
        speed: Fx,
        spread: Fx,
        damage: i32,
        radius: Fx,
        cloud_radius: Fx,
        cloud_damage: i32,
        cloud_ticks: u32,
    },
    /// Own units within `radius` of the point are hidden from the enemy for `ticks`, as
    /// stealth units are: a detector in range sees them, and firing gives them away.
    Cloak { radius: Fx, ticks: u32 },
    /// Aimed at an enemy building the player can see (the point must fall on it): that
    /// building alone takes `damage` at once. Anything else under the point is refused.
    Sabotage { damage: i32 },
    /// Each of the player's armed ground units within `radius` of the point gets a holographic
    /// copy beside it (`Entity::decoy_until`): a unit of its def that takes orders and fires
    /// like it, dealing no damage, and vanishes after `ticks` or at the first hit. To enemies
    /// it is a unit like any other.
    Decoys { radius: Fx, ticks: u32 },
}

/// An area power acting once, `delay_ticks` after the order, on what stands within `radius`
/// of the point then: enemy ground units and buildings whose edge is within it take `damage`;
/// enemy ground units there (only vehicles, not infantry nor, of the player's own, buildings, with `vehicles`) take on each of
/// `enemies`; the player's own units and buildings regain up to `hp` hit points; their own
/// units gain `ranks` veterancy ranks (as far as rank 3) and take on each of `allies`. Every
/// status lasts `ticks`. Support jets are left alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    pub radius: Fx,
    pub delay_ticks: u32,
    pub damage: i32,
    pub hp: i32,
    pub ranks: u8,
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

/// A per-def change, in whole percent; several for one def multiply.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modifier {
    /// `percent` of the normal cost.
    Cost { def: DefId, percent: i64 },
    /// `percent` of the normal build time.
    BuildTime { def: DefId, percent: u32 },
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
    /// Weapon damage, in percent of normal: against `against` only, or every armour class.
    Damage { percent: i32, against: Option<Armour> },
    /// Artillery shell damage only, in percent of normal; a direct-fire gun is unchanged.
    ShellDamage { percent: i32 },
    /// Time between shots, in percent of normal.
    Cooldown { percent: u32 },
    /// Rate of fire, in percent of normal (Zero Hour's `RATE_OF_FIRE`): the time between shots
    /// and a clip's reload are divided by it. Weapons with a `kind` only.
    Rate { percent: i32 },
    /// Weapon range, in percent of normal. Weapons with a `kind` only.
    Range { percent: i32 },
    /// Damage taken, in percent of normal.
    Toughness { percent: i32 },
    /// More maximum hit points; existing entities gain the same amount of current ones.
    Health { add: i32 },
    /// Regains `hp` every second once `calm_ticks` have passed without being hit.
    Repair { hp: i32, calm_ticks: u32 },
    /// Experience from kills, in percent of normal (rounded down).
    Experience { percent: u32 },
}

pub struct Rules {
    /// How many points of `hp` and damage make one shown to a player: 1, or 100 under Zero
    /// Hour's rules, whose small shots (5 at 25%) need the finer grain.
    pub hp_scale: i32,
    pub economy: Economy,
    pub defs: &'static [Def],
    pub generals: &'static [General],
    pub upgrades: &'static [Upgrade],
    pub perks: &'static [Perk],
    /// Each faction's support powers, in slot order: every player of the faction has them,
    /// after their general's power (slot 0), as slots 1, 2, ...
    pub support: &'static [(Faction, Power)],
    /// What general's points buy, by `ScienceId`.
    pub sciences: &'static [Science],
    /// A player's ranks within a match: the skill (what their victims were worth) that reaches
    /// each, and the points it brings. Empty: no such ranks.
    pub ranks: &'static [(u32, u32)],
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

    pub fn perk(&self, id: PerkId) -> &Perk {
        &self.perks[id.0 as usize]
    }

    pub fn science(&self, id: ScienceId) -> &Science {
        &self.sciences[id.0 as usize]
    }

    pub fn find_science(&self, name: &str) -> Option<ScienceId> {
        self.sciences.iter().position(|s| s.name == name).map(|i| ScienceId(i as u16))
    }

    /// `faction`'s support powers, in slot order (the first is slot 1).
    pub fn support_powers(&self, faction: Faction) -> impl Iterator<Item = &Power> + '_ {
        self.support.iter().filter(move |(f, _)| *f == faction).map(|(_, p)| p)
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

    /// Cost of `def` under `modifiers` (a general's and its slotted perks'): integer percent,
    /// applied in turn and rounded down.
    pub fn cost(&self, modifiers: impl Iterator<Item = Modifier>, def: DefId) -> Cost {
        let base = self.def(def).cost;
        let percent = modifiers.fold(100_i64, |p, m| match m {
            Modifier::Cost { def: d, percent } if d == def => p * percent / 100,
            _ => p,
        });
        Cost { credits: base.credits * percent / 100 }
    }

    /// Build time of `def` in ticks under `modifiers`; at least one tick.
    pub fn build_ticks(&self, modifiers: impl Iterator<Item = Modifier>, def: DefId) -> u32 {
        let percent = modifiers.fold(100_u32, |p, m| match m {
            Modifier::BuildTime { def: d, percent } if d == def => p * percent / 100,
            _ => p,
        });
        (self.def(def).build_ticks * percent / 100).max(1)
    }

    /// What `maker` offers a player with `general`: the units it trains (a factory), or the
    /// buildings it places (a constructor), with the general's replacements in their slots and
    /// its additions after.
    pub fn offers_for(&self, general: Option<GeneralId>, maker: DefId) -> Vec<DefId> {
        let units = general.map_or(&[][..], |g| self.general(g).units);
        let d = self.def(maker);
        let own = if d.is_constructor() { d.builds } else { d.produces };
        let mut out: Vec<DefId> = own
            .iter()
            .map(|&u| units.iter().find(|x| x.at == maker && x.replaces == Some(u)).map_or(u, |x| x.unit))
            .collect();
        out.extend(units.iter().filter(|x| x.at == maker && x.replaces.is_none()).map(|x| x.unit));
        out
    }
}

/// Every power a player has, by slot: `general`'s first (slot 0, at the level their `rank`
/// with it reaches, tuned by `perks`), or `None` in slot 0 without a general power, then
/// `faction`'s support powers (`None` for one their `rank` doesn't reach yet or no science of theirs
/// has bought, so each keeps its slot and key), then the powers `perks` add, in slotted order. Perk tunings add up (two -10%
/// cooldown perks make -20%), as upgrade effects do; they apply to the general's power only.
pub fn powers(
    rules: &Rules,
    faction: Faction,
    general: Option<GeneralId>,
    rank: u8,
    perks: &[PerkId],
    sciences: &[ScienceId],
) -> Vec<Option<Power>> {
    let mut out = vec![general.and_then(|g| general_power(rules.general(g), rank)).map(|p| tuned(rules, p, perks))];
    out.extend(rules.support_powers(faction).map(|&p| (rank >= p.rank).then(|| bought(p, sciences)).flatten()));
    out.extend(perks.iter().filter_map(|&k| rules.perk(k).adds_power).map(Some));
    out
}

/// `power` as `sciences` have it: `None` without the one that buys it, else at its best level.
fn bought(mut power: Power, sciences: &[ScienceId]) -> Option<Power> {
    if power.science.is_some_and(|s| !sciences.contains(&s)) {
        return None;
    }
    if let Some(&(_, kind)) = power.levels.iter().rfind(|(s, _)| sciences.contains(s)) {
        power.kind = kind;
    }
    Some(power)
}

/// `general`'s power at general `rank`: level 1 below the first `POWER_LEVEL_RANKS` rank, else
/// the highest level the rank reaches, as far as the general has levels.
pub fn general_power(general: &General, rank: u8) -> Option<Power> {
    let upgrades = POWER_LEVEL_RANKS.iter().filter(|&&r| rank >= r).count().min(general.power_levels.len());
    match upgrades {
        0 => general.power,
        n => Some(general.power_levels[n - 1]),
    }
}

fn tuned(rules: &Rules, mut power: Power, perks: &[PerkId]) -> Power {
    let (mut cooldown, mut strength) = (0i64, 0i64);
    for t in perks.iter().filter_map(|&k| rules.perk(k).power) {
        match t {
            PowerTuning::Cooldown { percent } => cooldown += percent as i64 - 100,
            PowerTuning::Strength { percent } => strength += percent as i64 - 100,
        }
    }
    let scale = |v: i64, d: i64| (v * (100 + d) / 100).max(1);
    power.cooldown_ticks = scale(power.cooldown_ticks as i64, cooldown) as u32;
    power.first_ticks = scale(power.first_ticks as i64, cooldown) as u32;
    let bonus = |b: [i32; 4]| b.map(|b| (b as i64 * (100 + strength) / 100) as i32);
    power.kind = match power.kind {
        PowerKind::Barrage { shells, delay_ticks, every_ticks, damage, bonus: b, radius } => PowerKind::Barrage {
            shells,
            delay_ticks,
            every_ticks,
            damage: scale(damage as i64, strength) as i32,
            bonus: bonus(b),
            radius,
        },
        PowerKind::Field(f) => PowerKind::Field(Field {
            damage: if f.damage == 0 { 0 } else { scale(f.damage as i64, strength) as i32 },
            hp: if f.hp == 0 { 0 } else { scale(f.hp as i64, strength) as i32 },
            ticks: if f.ticks == 0 { 0 } else { scale(f.ticks as i64, strength) as u32 },
            ..f
        }),
        PowerKind::Ambush { def, count } => PowerKind::Ambush { def, count: scale(count as i64, strength) as u32 },
        PowerKind::Airstrike { def, jets, spread, bombs, spacing, damage, bonus: b, radius } => PowerKind::Airstrike {
            def,
            jets,
            spread,
            bombs,
            spacing,
            damage: scale(damage as i64, strength) as i32,
            bonus: bonus(b),
            radius,
        },
        PowerKind::Recon { def } => PowerKind::Recon { def },
        PowerKind::Missiles { damage, cloud_damage, .. } => {
            let mut kind = power.kind;
            if let PowerKind::Missiles { damage: d, cloud_damage: c, .. } = &mut kind {
                *d = scale(damage as i64, strength) as i32;
                *c = scale(cloud_damage as i64, strength) as i32;
            }
            kind
        }
        PowerKind::Cloak { radius, ticks } => PowerKind::Cloak { radius, ticks: scale(ticks as i64, strength) as u32 },
        PowerKind::Decoys { radius, ticks } => {
            PowerKind::Decoys { radius, ticks: scale(ticks as i64, strength) as u32 }
        }
        PowerKind::Sabotage { damage } => PowerKind::Sabotage { damage: scale(damage as i64, strength) as i32 },
        // No general has one of the rest.
        kind => kind,
    };
    power
}
