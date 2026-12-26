//! Planes and their airfields: Zero Hour's `JetAIUpdate` and `ParkingPlaceBehavior`. A plane
//! (`Def::jet`) keeps a stand on an airfield (`Def::hangar`), rolls out and takes off when it is
//! given something to do, flies its load, and comes back to be filled up and mended.
//! It can't stand still in the air: `bank` gives it a course and a turning circle.

use crate::entity::{Entity, EntityId, Flight, FlightPhase, Order, PlayerId};
use crate::fixed::{Angle, Fx, Vec2};
use crate::world::{TICKS_PER_SECOND, World};

/// How near a plane has to come to where it was sent to be there: about its turning circle.
pub(crate) const JET_ARRIVES: Fx = Fx::from_int(12);
/// src: Zero Hour's `TakeoffPause` (500 ms), `ReturnToBaseIdleTime` (10 s) and
/// `OutOfAmmoDamagePerSecond` (10%).
const LEAVE_TICKS: u32 = TICKS_PER_SECOND / 2;
const IDLE_TICKS: u32 = 10 * TICKS_PER_SECOND;
const STARVE_PERCENT: i64 = 10;
/// How far a plane turns in a tick, in radians: in flight, circling, and coming in to land.
const TURN: Fx = Fx::from_ratio(1, 10);
const CIRCLE: Fx = Fx::from_ratio(1, 20);
const TURN_IN: Fx = Fx::from_ratio(3, 10);
/// How far a plane rolls in a tick to and from the runway: ours, about 13 m/s.
const TAXI: Fx = Fx::from_ratio(9, 20);
/// How far past its stand a plane taking off has to be before the next rolls out: a plane's length.
const TAXI_GAP: Fx = Fx::from_int(11);
/// How near the runway a plane coming in has it to itself, and waits outside while it is taken.
const FINAL: Fx = Fx::from_int(35);
/// The legs of a plane's way over the ground (`FlightPhase::Taxi`): out to the runway, along it
/// to its start, and down it into the air; and back, along the runway to the way in, and in.
const OUT: u8 = 0;
const LINE_UP: u8 = 1;
const ROLL: u8 = 2;
const OFF: u8 = 3;
const IN: u8 = 4;

/// Ticks to its full speed, or down from it.
const SPOOL: i64 = 20;

fn dot(a: Vec2, b: Vec2) -> Fx {
    a.x * b.x + a.y * b.y
}

/// `v` made one long, or `other` if it is hardly anything.
fn unit(v: Vec2, other: Vec2) -> Vec2 {
    let len = v.length();
    if len <= Fx::from_ratio(1, 100) { other } else { Vec2::new(v.x / len, v.y / len) }
}

impl World {
    /// Whether `e` is in the air, out of reach of what hits the ground: an aircraft, unless it
    /// is a plane on its stand.
    pub fn aloft(&self, e: &Entity) -> bool {
        self.rules.def(e.def).flies() && e.flight.is_none_or(|f| f.aloft())
    }

    /// How many shots a plane has left, and of how many.
    pub fn load(&self, e: &Entity) -> Option<(u32, u32)> {
        let clip = e.flight.and(self.rules.def(e.def).weapon())?.clip?;
        Some((clip.shots.saturating_sub(e.clip_spent), clip.shots))
    }

    /// A plane that has nothing left to fire.
    pub(crate) fn spent(&self, e: &Entity) -> bool {
        self.load(e).is_some_and(|(left, _)| left == 0)
    }

    /// Whether `field` is a standing airfield of `owner`'s.
    fn is_airfield(&self, field: EntityId, owner: PlayerId) -> bool {
        self.entity(field).is_some_and(|f| {
            f.owner == Some(owner) && f.hp > 0 && f.is_complete() && self.rules.def(f.def).hangar.is_some()
        })
    }

    /// The first stand of `field` that no plane but `but` has.
    fn free_stand(&self, field: EntityId, but: EntityId) -> Option<u8> {
        let stands = self.rules.def(self.entity(field)?.def).hangar?.stands;
        let taken = |s: u8| {
            self.entities()
                .any(|e| e.id != but && e.hp > 0 && e.flight.is_some_and(|f| f.field == Some(field) && f.stand == s))
        };
        (0..stands).find(|&s| !taken(s))
    }

    /// Whether `field` has a stand left for one more plane, those on order counted.
    pub fn stand_to_spare(&self, field: EntityId) -> bool {
        let Some(f) = self.entity(field) else { return false };
        let Some(h) = self.rules.def(f.def).hangar else { return false };
        let here = self.entities().filter(|e| e.hp > 0 && e.flight.is_some_and(|f| f.field == Some(field))).count();
        let coming = f.queue.iter().filter_map(|p| p.unit()).filter(|&u| self.rules.def(u).jet.is_some()).count();
        here + coming < h.stands as usize
    }

    /// Where stand `stand` of `field` is.
    fn stand_at(&self, field: EntityId, stand: u8) -> Option<Vec2> {
        let f = self.entity(field)?;
        let h = self.rules.def(f.def).hangar?;
        Some(f.pos + (h.first + Vec2::new(h.step * Fx::from_int(stand as i64), Fx::ZERO)).turned(f.hull))
    }

    /// The two ends of `field`'s runway: planes start from the first.
    pub fn runway(&self, field: EntityId) -> Option<[Vec2; 2]> {
        let f = self.entity(field)?;
        let [a, b, y] = self.rules.def(f.def).hangar?.runway;
        Some([a, b].map(|x| f.pos + Vec2::new(x, y).turned(f.hull)))
    }

    /// Where a plane at `pos` that lands at `field` comes down: the nearer end of the runway.
    pub fn touchdown(&self, field: EntityId, pos: Vec2) -> Option<Vec2> {
        self.runway(field)?.into_iter().min_by_key(|e| e.distance(pos))
    }

    /// Whether `jet` may roll out of its stand at `field`: nothing else is on the runway, but for
    /// one taking off that is past the stand, and nothing is about to come down on it. The way to
    /// the start of the runway is the runway itself, so it would meet them head-on.
    fn way_out(&self, field: Option<EntityId>, jet: EntityId) -> bool {
        let Some([start, end]) = field.and_then(|f| self.runway(f)) else { return true };
        let Some(from) = self.entity(jet).map(|e| e.pos) else { return true };
        let ahead = unit(end - start, Vec2::ZERO);
        !self.entities().any(|e| {
            let blocks = matches!(e.flight, Some(f) if f.field == field && match f.phase {
                FlightPhase::Taxi { leg: ROLL } => dot(e.pos - from, ahead) < TAXI_GAP,
                FlightPhase::Taxi { .. } => true,
                FlightPhase::Landing => start.distance(e.pos).min(end.distance(e.pos)) < FINAL,
                _ => false,
            });
            blocks && e.id != jet && e.hp > 0
        })
    }

    /// Whether `jet`, `left` from the end of `field`'s runway where it comes down, has to wait: for
    /// a plane on the runway, or for one that is nearer to landing.
    fn must_wait(&self, field: EntityId, jet: EntityId, left: Fx) -> bool {
        self.entities().any(|e| {
            let first = |f: Flight| match f.phase {
                FlightPhase::Taxi { leg } => leg != IN,
                FlightPhase::Landing => {
                    self.touchdown(field, e.pos).is_some_and(|at| (at.distance(e.pos), e.id) < (left, jet))
                }
                _ => false,
            };
            e.id != jet && e.hp > 0 && e.flight.is_some_and(|f| f.field == Some(field) && first(f))
        })
    }

    /// A tick of the plane `id` on its way over the ground, on `leg`, to or from `stand` of the
    /// airfield `field`: the leg it is on then, `None` when that is done.
    fn taxi(&mut self, id: EntityId, field: EntityId, stand: Vec2, leg: u8) -> Option<u8> {
        let [start, end] = self.runway(field)?;
        // Straight out of the stand onto the runway.
        let f = self.entity(field)?;
        let [.., y] = self.rules.def(f.def).hangar?.runway;
        let within = (stand - f.pos).turned(Angle(0).minus(f.hull));
        let join = f.pos + Vec2::new(within.x, y).turned(f.hull);
        let to = match leg {
            OUT | OFF => join,
            LINE_UP => start,
            ROLL => end,
            _ => stand,
        };
        let full = self.rules.def(self.entity(id)?.def).speed();
        let step = full / Fx::from_int(SPOOL);
        let e = self.entities.get_mut(id)?;
        let way = to - e.pos;
        let (left, now) = (way.length(), e.vel.length());
        let pace = match leg {
            ROLL => full.min(now + step),
            // Down to a crawl from the speed it landed with.
            _ => TAXI.max(now - step),
        };
        if left <= pace {
            e.pos = to;
            // It turns on the spot at the start of the runway, and takes off with what it has.
            e.vel = if leg == LINE_UP || leg == IN { Vec2::ZERO } else { e.vel };
            return (leg != ROLL && leg != IN).then_some(leg + 1);
        }
        e.vel = unit(way, Vec2::ZERO).scale(pace);
        e.pos = e.pos + e.vel;
        Some(leg)
    }

    /// The nearest airfield of `owner`'s with a stand for `jet`.
    fn find_stand(&self, jet: EntityId, owner: PlayerId, pos: Vec2) -> Option<(EntityId, u8)> {
        self.entities()
            .filter(|f| self.is_airfield(f.id, owner))
            .filter_map(|f| Some((f.pos.distance(pos), f.id, self.free_stand(f.id, jet)?)))
            .min()
            .map(|(_, field, stand)| (field, stand))
    }

    /// A new plane is put on a stand of the airfield `field` that made it, and is where that
    /// is; `None` for anything else.
    pub(crate) fn stand_on(&mut self, id: EntityId, field: EntityId) -> Option<Vec2> {
        self.rules.def(self.entity(id)?.def).jet?;
        let stand = self.free_stand(field, id);
        let at = stand.and_then(|s| self.stand_at(field, s));
        let phase = if at.is_some() { FlightPhase::Parked { loaded: 0 } } else { FlightPhase::Aloft { idle: 0 } };
        let e = self.entities.get_mut(id).unwrap();
        e.flight = Some(Flight { field: stand.map(|_| field), stand: stand.unwrap_or(0), phase });
        e.pos = at.unwrap_or(e.pos);
        at
    }

    /// Whether the plane `id` can be sent to land at `field`: it is in the air, and that is an
    /// airfield of its owner's with its stand, or room for it.
    pub(crate) fn lands_at(&self, id: EntityId, field: EntityId) -> bool {
        let Some(e) = self.entity(id) else { return false };
        let (Some(f), Some(owner)) = (e.flight, e.owner) else { return false };
        f.aloft() && self.is_airfield(field, owner) && (f.field == Some(field) || self.free_stand(field, id).is_some())
    }

    /// Sends the plane `id` to land at `field`; `false` for anything but a plane.
    pub(crate) fn send_home(&mut self, id: EntityId, field: EntityId) -> bool {
        let Some(mut f) = self.entity(id).and_then(|e| e.flight) else { return false };
        if f.field != Some(field) {
            let Some(stand) = self.free_stand(field, id) else { return true };
            (f.field, f.stand) = (Some(field), stand);
        }
        f.phase = FlightPhase::Landing;
        let e = self.entities.get_mut(id).unwrap();
        (e.flight, e.order) = (Some(f), Order::Idle);
        true
    }

    /// A plane's comings and goings this tick. `true` when it is in the air and free to do as
    /// it is told (`update_unit`), as everything that isn't a plane always is.
    pub(crate) fn fly(&mut self, id: EntityId) -> bool {
        let e = self.entity(id).unwrap();
        let (Some(jet), Some(owner)) = (self.rules.def(e.def).jet, e.owner) else { return true };
        // One that didn't come from an airfield (a mission's) starts in the air.
        let mut f = e.flight.unwrap_or(Flight { field: None, stand: 0, phase: FlightPhase::Aloft { idle: 0 } });
        let (tick, pos, mut order) = (self.tick(), e.pos, e.order);
        let homeward = self.jet_speeds(e).map_or(jet.return_speed, |s| s[1]);
        let (spent, short) = (self.spent(e), e.clip_spent > 0);
        let fires =
            |o: Order| matches!(o, Order::Attack { .. } | Order::AttackMove { .. } | Order::AttackBridge { .. });
        // Its airfield gone (sold, or another's now), it looks for another.
        if !f.field.is_some_and(|h| self.is_airfield(h, owner)) {
            let found = self.find_stand(id, owner, pos);
            f.field = found.map(|(h, _)| h);
            f.stand = found.map_or(0, |(_, s)| s);
            f.phase = FlightPhase::Aloft { idle: 0 };
        }
        let stand = f.field.and_then(|h| self.stand_at(h, f.stand));
        let mends = f.field.and_then(|h| self.rules.def(self.entity(h)?.def).hangar).map_or(0, |h| h.mends);
        let (most, second) = (self.max_hp(e), tick.is_multiple_of(TICKS_PER_SECOND));
        let clear = matches!(f.phase, FlightPhase::Leaving { at } if tick >= at) && self.way_out(f.field, id);
        let gone = matches!(order, Order::Attack { target } if self.live_enemy(owner, target).is_none());
        let mut free = false;
        let e = self.entities.get_mut(id).unwrap();
        match f.phase {
            FlightPhase::Parked { loaded } => {
                (e.pos, e.vel) = (stand.unwrap_or(pos), Vec2::ZERO);
                if second && e.hp < most {
                    e.hp = (e.hp + mends).min(most);
                }
                if tick >= loaded {
                    e.clip_spent = 0;
                }
                if gone {
                    order = Order::Idle;
                }
                // Sent to attack, it is filled up first.
                if order != Order::Idle && !(fires(order) && e.clip_spent > 0) {
                    f.phase = FlightPhase::Leaving { at: tick + LEAVE_TICKS };
                }
            }
            FlightPhase::Leaving { .. } => {
                if clear {
                    f.phase = FlightPhase::Taxi { leg: OUT };
                }
            }
            FlightPhase::Taxi { .. } => {}
            FlightPhase::Aloft { idle } => {
                let done = order == Order::Idle;
                // Since when, 0 being never: on a match's first tick that is one tick ahead.
                let idle = if !done {
                    0
                } else if idle == 0 {
                    tick.max(1)
                } else {
                    idle
                };
                f.phase = FlightPhase::Aloft { idle };
                free = true;
                if stand.is_some()
                    && (spent && (done || fires(order)) || done && tick.saturating_sub(idle) >= IDLE_TICKS)
                {
                    // Its orders are carried out as far as its load went.
                    (f.phase, order, free) = (FlightPhase::Landing, Order::Idle, false);
                } else if spent && stand.is_none() && second {
                    // Nowhere to land: it runs dry.
                    e.hp -= (most as i64 * STARVE_PERCENT / 100) as i32;
                    if e.hp <= 0 {
                        e.hp = 0;
                        self.stats[owner.0 as usize].units_lost += 1;
                    }
                }
            }
            FlightPhase::Landing => {
                if order != Order::Idle && !(fires(order) && spent) {
                    f.phase = FlightPhase::Aloft { idle: 0 };
                    free = true;
                }
            }
        }
        e.order = order;
        e.flight = Some(f);
        if let (FlightPhase::Taxi { leg }, Some(at), Some(field)) = (f.phase, stand, f.field) {
            f.phase = match self.taxi(id, field, at, leg) {
                Some(leg) => FlightPhase::Taxi { leg },
                None if leg == IN => {
                    let d = self.rules.def(self.entity(id).unwrap().def);
                    let reload = d.weapon().and_then(|w| w.clip).filter(|_| short).map_or(0, |c| c.reload_ticks);
                    FlightPhase::Parked { loaded: tick + reload }
                }
                None => FlightPhase::Aloft { idle: 0 },
            };
            self.entities.get_mut(id).unwrap().flight = Some(f);
        }
        if f.phase == FlightPhase::Landing
            && let Some(at) = f.field.and_then(|h| self.touchdown(h, pos))
        {
            let to = at - pos;
            let left = to.length();
            let waits = left < FINAL && f.field.is_some_and(|h| self.must_wait(h, id, left));
            if waits {
                // Turns off, and comes in again from further out.
                let p = self.turn_toward(id, pos - at, homeward, TURN);
                self.entities.get_mut(id).unwrap().pos = p;
            } else if left <= Fx::from_ratio(3, 2) {
                f.phase = FlightPhase::Taxi { leg: OFF };
                let e = self.entities.get_mut(id).unwrap();
                (e.pos, e.flight) = (at, Some(f));
            } else {
                // Slower and slower, so it comes down on the spot.
                let pace = homeward.min(left / Fx::from_int(12) + TAXI);
                let turn = if left < Fx::from_int(25) { TURN_IN } else { TURN };
                let p = self.turn_toward(id, to, pace, turn);
                self.entities.get_mut(id).unwrap().pos = p;
            }
        }
        free
    }

    /// Where the plane `id` is after this tick, `want` being the way it would go if it could
    /// turn on the spot: none means it holds its course, or circles while `idle`.
    pub(crate) fn bank(&mut self, id: EntityId, want: Vec2, speed: Fx, idle: bool) -> Vec2 {
        let vel = self.entity(id).unwrap().vel;
        if want != Vec2::ZERO {
            return self.turn_toward(id, want, want.length().min(speed), TURN);
        }
        let ahead = unit(vel, Vec2::new(Fx::ZERO, Fx::ONE));
        let side = Vec2::new(-ahead.y, ahead.x);
        if idle { self.turn_toward(id, side, speed, CIRCLE) } else { self.turn_toward(id, ahead, speed, TURN) }
    }

    /// Turns the plane `id` toward `to` by at most `turn`, brings it nearer `pace`, and moves
    /// it on; where that takes it.
    fn turn_toward(&mut self, id: EntityId, to: Vec2, pace: Fx, turn: Fx) -> Vec2 {
        let d = self.rules.def(self.entity(id).unwrap().def);
        let e = self.entities.get_mut(id).unwrap();
        // From its stand it goes out onto the runway.
        let ahead = unit(e.vel, Vec2::new(Fx::ZERO, Fx::ONE));
        let mut to = unit(to, ahead);
        if dot(ahead, to) < Fx::ZERO {
            let side = Vec2::new(-ahead.y, ahead.x);
            to = if dot(side, to) < Fx::ZERO { Vec2::ZERO - side } else { side };
        }
        let change = to - ahead;
        let much = change.length();
        let change = if much > turn { change.scale(turn / much) } else { change };
        let heading = unit(ahead + change, ahead);
        let (now, step) = (e.vel.length(), d.speed() / Fx::from_int(SPOOL));
        // Brakes in time to land, however fast it came.
        let speed = if pace > now { pace.min(now + step) } else { pace.max(now - step * Fx::from_int(3)) };
        e.vel = heading.scale(speed);
        e.pos + e.vel
    }

    /// Planes on the stands of an airfield destroyed this tick go with it.
    pub(crate) fn wreck_parked(&mut self) {
        for id in self.entities.ids() {
            let e = self.entity(id).unwrap();
            let (Some(f), Some(owner), true) = (e.flight, e.owner, e.hp > 0) else { continue };
            if !f.aloft() && f.field.and_then(|h| self.entity(h)).is_some_and(|h| h.hp <= 0) {
                self.entities.get_mut(id).unwrap().hp = 0;
                self.stats[owner.0 as usize].units_lost += 1;
            }
        }
    }
}
