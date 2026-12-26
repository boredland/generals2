use crate::defs::{DefId, StatusEffect, StatusKind, UpgradeId};
use crate::fixed::{Angle, Fx, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct EntityId {
    pub index: u32,
    pub generation: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PlayerId(pub u8);

/// What an entity is currently doing. Every variant is plain data so the whole state
/// serialises into the replay hash.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Order {
    Idle,
    /// Walk to `target` at most `pace` world units per tick (a group's shared pace, so it
    /// arrives together; a lone unit's own speed).
    Move {
        target: Vec2,
        pace: Fx,
    },
    /// Collector loop: walk to `pile`, load, walk to a supply center, unload, repeat.
    Gather {
        pile: EntityId,
        phase: GatherPhase,
    },
    /// Constructor walking to (then working on) a placed foundation.
    Construct {
        site: EntityId,
    },
    /// Chase `target` and fire at it until it is destroyed.
    Attack {
        target: EntityId,
    },
    /// Walk to `dest` at `pace`, fighting the enemy `engaged` whenever one comes within
    /// acquisition range on the way (at full speed). An idle armed unit that spots an enemy
    /// switches to this with `dest` at its own position, so it walks back after the fight.
    AttackMove {
        dest: Vec2,
        pace: Fx,
        engaged: Option<EntityId>,
    },
    /// Infantry walking to `container` (a building or vehicle with room) to get in.
    Garrison {
        container: EntityId,
    },
    /// Walk within reach of `aim` and use ability `slot` (`Def::abilities`, one aimed at a
    /// point or an enemy) there, then stop. A target lost, or the ability spent meanwhile,
    /// drops the order.
    Cast {
        slot: u8,
        aim: crate::command::Aim,
    },
    /// A support power's jet: flies straight to `aim`, does its power slot `slot`'s work there
    /// (lets go of its load), then flies on to `exit` and leaves the map. Takes no orders.
    Sortie {
        aim: Vec2,
        exit: Vec2,
        slot: u8,
        dropped: bool,
    },
    /// A support power's gunship: to its circle around `at`, round it until the tick `until` (0:
    /// not there yet), firing at those nearest `aim`, then off the map. Takes no orders.
    Orbit {
        at: Vec2,
        aim: Vec2,
        slot: u8,
        until: u32,
    },
    /// A drone's: stay with the vehicle `leader`, and go with it. Takes no orders.
    Escort {
        leader: EntityId,
    },
    /// What a weapon has sent (`Weapon::sends`) flies at `target`, or, once that is dead or out of
    /// its side's sight, at the spot it was last seen on, and does its harm there; `by` sent it.
    /// Never ordered by a player.
    Strike {
        target: Option<EntityId>,
        at: Vec2,
        by: EntityId,
    },
    /// Walk to the building `target` and work there: a constructor mends it while it is
    /// damaged; any other unit is mended itself (`World::repairs_at`). Idle once done.
    Repair {
        target: EntityId,
    },
    /// Close on bridge `bridge` (`MapDef::bridges` index) and fire at it until it falls.
    AttackBridge {
        bridge: u16,
    },
    /// A constructor walking to an end of bridge `bridge` and repairing it there.
    RepairBridge {
        bridge: u16,
    },
    /// Stand still and fire at `engaged`, or whoever else is within reach.
    Hold {
        engaged: Option<EntityId>,
    },
    /// Guard `ward`, keeping within `within` of its edge, or the spot `at` while there is none:
    /// fight the enemy `engaged` near it, else go back to it.
    Guard {
        ward: Option<EntityId>,
        at: Vec2,
        within: Fx,
        engaged: Option<EntityId>,
    },
    /// Go after `target`, who has hit it or a friend, and whoever else is near `post`, where it
    /// stood; then go back there. Never ordered by a player (`crate::avenge`).
    Avenge {
        post: Vec2,
        target: Option<EntityId>,
    },
}

impl Order {
    /// The enemy it is fighting or on its way to.
    pub fn target(self) -> Option<EntityId> {
        match self {
            Order::Attack { target } => Some(target),
            Order::AttackMove { engaged, .. } | Order::Hold { engaged } | Order::Guard { engaged, .. } => engaged,
            Order::Avenge { target, .. } => target,
            _ => None,
        }
    }

    /// What it is to get right up to, or into.
    pub(crate) fn goes_for(self) -> Option<EntityId> {
        match self {
            Order::Garrison { container } => Some(container),
            Order::Cast { aim: crate::command::Aim::Unit(target), .. } => Some(target),
            _ => self.target(),
        }
    }

    /// Whether it goes on until another order comes, so one queued behind it needn't wait.
    pub fn endless(self) -> bool {
        matches!(
            self,
            Order::Idle | Order::Hold { .. } | Order::Guard { .. } | Order::Gather { .. } | Order::Avenge { .. }
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GatherPhase {
    ToPile,
    Loading { ticks_left: u32 },
    ToDepot { depot: EntityId },
    Unloading { depot: EntityId, ticks_left: u32 },
}

/// What a production queue makes: a unit, or the research of an upgrade.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Product {
    Unit(DefId),
    Upgrade(UpgradeId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Production {
    pub item: Product,
    /// Ticks of work done.
    pub progress: u32,
}

impl Production {
    /// The unit being trained, if this is not a research.
    pub fn unit(&self) -> Option<DefId> {
        match self.item {
            Product::Unit(d) => Some(d),
            Product::Upgrade(_) => None,
        }
    }
}

/// What a sent thing carries (`Order::Strike`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sent {
    /// The weapon it was fired by, with every bonus that had then.
    pub weapon: crate::defs::Weapon,
    /// What its shooter was; that may be gone by the time it arrives.
    pub def: DefId,
    /// It flies on a fibre (`Effect::Wired`).
    pub wired: bool,
}

#[derive(Clone, Debug)]
pub struct Entity {
    pub id: EntityId,
    pub def: DefId,
    pub owner: Option<PlayerId>,
    pub pos: Vec2,
    pub hp: i32,
    pub order: Order,
    /// What it does after `order`, first to last (`CommandKind::Queue`).
    pub steps: Vec<Order>,
    /// Credits carried by a collector.
    pub cargo: i64,
    /// For buildings under construction: completed build ticks. `None` once finished.
    pub construction: Option<u32>,
    /// A building that is being sold: since when (`crate::sale`).
    pub selling: Option<u32>,
    /// When its door is open, or last let somebody out (`Def::door`).
    pub door: Option<u32>,
    pub queue: Vec<Production>,
    /// Supply pile: credits left.
    pub resource: i64,
    /// Supply center the collector works for.
    pub home: Option<EntityId>,
    pub powered: bool,
    /// A building that earns: ticks since it last paid.
    pub income_ticks: u32,
    /// Armed units: ticks until the weapon can fire again.
    pub cooldown: u32,
    /// What it is taking aim at and the tick it fires (`Weapon::aim_ticks`).
    pub aim: Option<(EntityId, u32)>,
    /// Which way it faces.
    pub hull: Angle,
    /// Half the width and half the length of its walls, for a building of the map's own, which are
    /// all of their own size; others have their def's (`World::walls`).
    pub body: Option<[Fx; 2]>,
    /// Which way its turret points from there, and when that last had a target (`Def::turret`).
    pub turret: Angle,
    pub laid: u32,
    /// The target its gun is still being turned onto.
    pub laying: Option<EntityId>,
    /// Shots fired from the current clip (`Weapon::clip`).
    pub clip_spent: u32,
    /// Shots fired in a row (`Weapon::spin`), and the tick they are forgotten.
    pub streak: u32,
    pub streak_until: u32,
    /// What its turret last fired at in passing, and when: only for show (`aims_at`), so not in
    /// the state's hash.
    pub passing: Option<(EntityId, u32)>,
    /// It is one of a horde (`Def::horde`), as of the last second.
    pub massed: bool,
    /// Deployable units (`Def::deploy`): set up for the main gun, or between modes.
    pub deploy: DeployState,
    /// Tick this entity last took damage; repairs wait for a quiet spell after it.
    pub last_hit: Option<u32>,
    /// Experience from kills; sets its rank (`World::rank`).
    pub experience: u32,
    /// The building or vehicle this unit is inside, if any. Inside it neither moves nor can be
    /// targeted; its position follows the container's.
    pub inside: Option<EntityId>,
    /// Stealthy units: the tick until which firing keeps them revealed. `None` when not set.
    pub revealed_until: Option<u32>,
    /// Made a stealth unit for good (`PowerKind::Scramble`).
    pub scrambled: bool,
    /// A building that has been given what it can be (`AbilityKind::Fit`).
    pub fitted: bool,
    /// The tick from which its guns on top can fire again (`Def::guns`).
    pub gun_at: u32,
    /// Someone's trap hidden in it (`Act::Trap`).
    pub trap: Option<(PlayerId, crate::defs::Blast)>,
    /// Per entry of `Def::abilities`: the tick from which it can be used again (0: ready).
    pub ability_at: [u32; crate::defs::MAX_ABILITIES],
    /// Production buildings: where the units it trains walk once out (`SetRally`). `None`
    /// until the owner sets one.
    pub rally: Option<Vec2>,
    /// The current plan for reaching the order's goal. Part of the state hash.
    pub route: Route,
    /// Ground units that steer around each other: how far the unit walked on its own last
    /// tick (separation's pushes aside), so others can tell where it is going. Zero otherwise.
    pub vel: Vec2,
    /// How fast it drove last, and when (`Def::momentum`).
    pub pace: (Fx, u32),
    /// A vehicle's: where it last got ahead, and since when it has been no further while it drives.
    pub stuck: (Vec2, u32),
    /// Timed changes from powers and abilities (`Status`), at most one raising and one
    /// lowering entry per kind, in `(kind, raising)` order. Every entry is active: an entry
    /// is dropped as the tick it ends on begins (`World::step`).
    pub statuses: Vec<Status>,
    /// Interference taken and not yet worn off (`World::subdue`).
    pub subdued: i32,
    /// The tick from which its point defence can fire again (`Def::guard`).
    pub guard_at: u32,
    /// When what it is busy with (`Order::Cast` of an ability that takes time) is done; 0 while
    /// it isn't at it yet.
    pub busy_until: u32,
    /// The tick from which its second weapon has a full magazine again (`Def::second_leads`).
    pub second_at: u32,
    /// Planes (`Def::jet`): their airfield and what they are doing about it.
    pub flight: Option<Flight>,
    /// Switched over (`AbilityKind::Switch`).
    pub switched: bool,
    /// What enemies take it for (`Act::Disguise`).
    pub disguise: Option<DefId>,
    /// What it is being fitted out as, or with, and the tick that is done.
    pub fitting: Option<(DefId, u32)>,
    /// A car with a bomb in it (`Act::Rig`).
    pub rigged: Option<crate::defs::Blast>,
    /// The carrier it came out of to storm something (`Act::Storm`) and goes back to.
    pub carrier: Option<EntityId>,
    /// Hit points its crew has lost (`Def::crew`), and the tick they are all back.
    pub crew_lost: i32,
    pub crew_back: u32,
    /// A tech lab's plan and the tick it takes hold (`AbilityKind::Plan`).
    pub plan: Option<(crate::defs::Plan, u32)>,
    /// The tick from which its superweapon can be used, for a building that launches one.
    pub launch_at: Option<u32>,
    /// Set for what a weapon has sent, for good.
    pub sent: Option<Box<Sent>>,
}

/// A plane's stand and where it is between it and the air.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Flight {
    /// The airfield that keeps a stand for it; `None` while there is none with room.
    pub field: Option<EntityId>,
    pub stand: u8,
    pub phase: FlightPhase,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FlightPhase {
    /// On its stand, loaded from the tick `loaded` on.
    Parked { loaded: u32 },
    /// About to leave its stand, at the tick `at`.
    Leaving { at: u32 },
    /// On its way over the ground between its stand and the air, on this leg of it (`flight.rs`).
    Taxi { leg: u8 },
    /// In the air, without anything to do since the tick `idle` (0: it has something to do).
    Aloft { idle: u32 },
    /// On its way to its airfield's runway.
    Landing,
}

impl Flight {
    pub fn aloft(&self) -> bool {
        matches!(self.phase, FlightPhase::Aloft { .. } | FlightPhase::Landing)
    }
}

/// One timed change on an entity: `percent` of normal for its `kind` (`Stun` ignores it),
/// active until the tick `until` begins.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Status {
    pub kind: StatusKind,
    pub percent: i32,
    pub until: u32,
}

impl Status {
    /// Above normal (a buff).
    pub fn raises(&self) -> bool {
        self.percent > 100
    }

    /// How far from normal it is: the stronger of two of a kind and direction wins.
    fn strength(&self) -> i32 {
        (self.percent - 100).abs()
    }
}

/// A deployable unit's mode. Only `Packed` can move; only `Deployed` fires the main gun.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DeployState {
    #[default]
    Packed,
    /// Setting up; deployed when this reaches 0.
    Deploying(u32),
    Deployed,
    /// Packing up; packed (and free to move) when this reaches 0.
    Packing(u32),
}

/// A planned way around obstacles to the current `approach` target. Planned once per target
/// and grid, kept while both are unchanged. No plan (`target: None`) means the straight line
/// was clear when last checked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Route {
    /// Grid key the plan was made on.
    pub key: u64,
    pub target: Option<Vec2>,
    /// The target was unreachable: the waypoints lead to the closest reachable cell, where
    /// the unit waits until the grid or its target changes.
    pub partial: bool,
    /// Remaining waypoints, stored goal-first so the next one is `last()`.
    pub waypoints: Vec<Vec2>,
    /// A vehicle's: what stood about parked when the plan was made (`World::parked`).
    pub round: u64,
}

impl Entity {
    /// What its gun points at at `tick`: whoever its turret fired at in passing the last second
    /// and a half, else its order's target.
    pub fn aims_at(&self, tick: u32) -> Option<EntityId> {
        let lately = |&(_, at): &(EntityId, u32)| tick < at + crate::world::TICKS_PER_SECOND * 3 / 2;
        self.passing.filter(|p| lately(p)).map(|p| p.0).or_else(|| self.order.target())
    }

    /// The rate of fire `w` has spun up to by `tick`, in percent of normal.
    pub fn spun(&self, w: &crate::defs::Weapon, tick: u32) -> i32 {
        let Some(spin) = w.spin.filter(|_| tick < self.streak_until) else { return 100 };
        spin.steps.iter().rev().find(|s| self.streak >= s.0).map_or(100, |s| s.1)
    }

    /// Counts a shot of `w`, fired at `tick`, against its clip and streak; the ticks until the
    /// next.
    pub fn shot(&mut self, w: crate::defs::Weapon, tick: u32) -> u32 {
        if let Some(spin) = w.spin {
            let row = if tick < self.streak_until { self.streak } else { 0 };
            self.streak = (row + 1).min(spin.steps[1].0);
            self.streak_until = tick + w.cooldown_ticks + spin.coast_ticks;
        }
        let Some(clip) = w.clip else { return w.cooldown_ticks };
        self.clip_spent += 1;
        if self.clip_spent < clip.shots {
            return w.cooldown_ticks;
        }
        // A plane's is filled on its stand (`World::fly`).
        if self.flight.is_some() {
            return w.cooldown_ticks;
        }
        self.clip_spent = 0;
        clip.reload_ticks
    }

    /// Whether it is finished and at work: neither going up nor being sold.
    pub fn is_complete(&self) -> bool {
        self.construction.is_none() && self.selling.is_none()
    }

    /// `kind`'s statuses multiplied together, in percent: 100 with none. A raising and a
    /// lowering one both count.
    pub fn status_percent(&self, kind: StatusKind) -> i32 {
        self.statuses.iter().filter(|s| s.kind == kind).fold(100, |p, s| p * s.percent / 100)
    }

    /// Stunned: it neither moves nor fires.
    pub fn stunned(&self) -> bool {
        self.statuses.iter().any(|s| s.kind == StatusKind::Stun)
    }

    /// Takes on `effect` from `tick`, for `effect.ticks`. One of the same kind and direction
    /// already on it is replaced by a stronger one and refreshed (to the later end) by an
    /// equal one; a weaker one is ignored.
    pub fn add_status(&mut self, effect: StatusEffect, tick: u32) {
        let new = Status { kind: effect.kind, percent: effect.percent, until: tick + effect.ticks };
        let key = |s: &Status| (s.kind, s.raises());
        match self.statuses.binary_search_by_key(&key(&new), key) {
            Ok(i) => {
                let old = &mut self.statuses[i];
                if new.strength() > old.strength() {
                    *old = new;
                } else if new.strength() == old.strength() {
                    old.until = old.until.max(new.until);
                }
            }
            Err(i) => self.statuses.insert(i, new),
        }
    }
}

/// Most slots are occupied, so boxing `Entity` to shrink the rare free slot would only add an
/// allocation per spawn.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug)]
enum Slot {
    Occupied(Entity),
    Free { generation: u32, next_free: Option<u32> },
}

/// Generational arena. Iteration is always in index order, which keeps every system
/// deterministic without sorting.
#[derive(Clone, Debug, Default)]
pub struct Entities {
    slots: Vec<Slot>,
    free_head: Option<u32>,
}

impl Entities {
    pub fn spawn(&mut self, make: impl FnOnce(EntityId) -> Entity) -> EntityId {
        let (index, generation) = match self.free_head {
            Some(index) => {
                let Slot::Free { generation, next_free } = self.slots[index as usize] else {
                    unreachable!("free list points at an occupied slot")
                };
                self.free_head = next_free;
                (index, generation)
            }
            None => {
                self.slots.push(Slot::Free { generation: 0, next_free: None });
                (self.slots.len() as u32 - 1, 0)
            }
        };
        let id = EntityId { index, generation };
        self.slots[index as usize] = Slot::Occupied(make(id));
        id
    }

    pub fn despawn(&mut self, id: EntityId) -> Option<Entity> {
        let slot = self.slots.get_mut(id.index as usize)?;
        match slot {
            Slot::Occupied(e) if e.id == id => {
                let next = Slot::Free { generation: id.generation.wrapping_add(1), next_free: self.free_head };
                let Slot::Occupied(entity) = core::mem::replace(slot, next) else { unreachable!() };
                self.free_head = Some(id.index);
                Some(entity)
            }
            _ => None,
        }
    }

    /// Every entity, mutably, in index order.
    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = &mut Entity> {
        self.slots.iter_mut().filter_map(|s| match s {
            Slot::Occupied(e) => Some(e),
            Slot::Free { .. } => None,
        })
    }

    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        match self.slots.get(id.index as usize)? {
            Slot::Occupied(e) if e.id == id => Some(e),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        match self.slots.get_mut(id.index as usize)? {
            Slot::Occupied(e) if e.id == id => Some(e),
            _ => None,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Entity> {
        self.slots.iter().filter_map(|s| match s {
            Slot::Occupied(e) => Some(e),
            Slot::Free { .. } => None,
        })
    }

    /// Ids in index order; snapshot first when the loop body needs `&mut self`.
    pub fn ids(&self) -> Vec<EntityId> {
        self.iter().map(|e| e.id).collect()
    }

    pub fn len(&self) -> usize {
        self.iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub(crate) fn slot_count(&self) -> usize {
        self.slots.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank(id: EntityId) -> Entity {
        Entity {
            id,
            def: DefId(0),
            owner: None,
            pos: Vec2::ZERO,
            hp: 1,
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
            clip_spent: 0,
            streak: 0,
            streak_until: 0,
            massed: false,
            passing: None,
            deploy: DeployState::Packed,
            aim: None,
            last_hit: None,
            experience: 0,
            inside: None,
            revealed_until: None,
            scrambled: false,
            fitted: false,
            gun_at: 0,
            trap: None,
            sent: None,
            ability_at: [0; crate::defs::MAX_ABILITIES],
            rally: None,
            route: Route::default(),
            stuck: (Vec2::ZERO, 0),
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
        }
    }

    #[test]
    fn stale_ids_do_not_resolve_after_slot_reuse() {
        let mut es = Entities::default();
        let a = es.spawn(blank);
        let b = es.spawn(blank);
        assert!(es.despawn(a).is_some());
        assert!(es.despawn(a).is_none(), "double despawn must be a no-op");
        let c = es.spawn(blank);
        assert_eq!(c.index, a.index);
        assert_ne!(c.generation, a.generation);
        assert!(es.get(a).is_none());
        assert!(es.get(c).is_some());
        assert_eq!(es.ids(), vec![c, b]);
    }

    /// Same kind and direction: a stronger status replaces, an equal one refreshes to the
    /// later end, a weaker one is ignored; the other direction is kept beside it, and both
    /// count. Entries stay in `(kind, raising)` order.
    #[test]
    fn statuses_refresh_and_the_strongest_wins() {
        let mut e = blank(EntityId { index: 0, generation: 0 });
        let fx = |kind, percent, ticks| StatusEffect { kind, percent, ticks };
        e.add_status(fx(StatusKind::Rate, 150, 30), 0);
        e.add_status(fx(StatusKind::Rate, 130, 90), 0);
        assert_eq!(e.statuses, vec![Status { kind: StatusKind::Rate, percent: 150, until: 30 }], "weaker ignored");
        e.add_status(fx(StatusKind::Rate, 150, 60), 10);
        assert_eq!(e.statuses[0].until, 70, "equal refreshes");
        e.add_status(fx(StatusKind::Rate, 150, 10), 20);
        assert_eq!(e.statuses[0].until, 70, "a refresh never shortens");
        e.add_status(fx(StatusKind::Rate, 200, 5), 20);
        assert_eq!(e.statuses[0], Status { kind: StatusKind::Rate, percent: 200, until: 25 }, "stronger replaces");
        e.add_status(fx(StatusKind::Rate, 50, 100), 20);
        e.add_status(fx(StatusKind::Damage, 70, 100), 20);
        let keys: Vec<_> = e.statuses.iter().map(|s| (s.kind, s.percent)).collect();
        assert_eq!(keys, vec![(StatusKind::Damage, 70), (StatusKind::Rate, 50), (StatusKind::Rate, 200)]);
        assert_eq!(e.status_percent(StatusKind::Rate), 100, "half of double");
        assert_eq!(e.status_percent(StatusKind::Marked), 100);
        assert!(!e.stunned());
        e.add_status(fx(StatusKind::Stun, 0, 5), 20);
        assert!(e.stunned());
    }
}
