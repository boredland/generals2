//! Trains on an imported map's railway. They go round for the whole match and nothing holds them
//! up: what the engine meets is dead, wagons shove vehicles aside and let men through, and most
//! buildings put up on the line are knocked down.
//!
//! src: Zero Hour's `RailroadBehavior` (`onCollide`, `update`) and the `TrainEngine` objects of
//! `CivilianUnit.ini`. Left out: stations and lines that end, which no map we play has, and
//! blowing a train up. A demo trap on the line is knocked down like the rest.

use crate::defs::BuildingRole;
use crate::entity::EntityId;
use crate::fixed::{Fx, Vec2};
use crate::world::{Event, World};

/// A point of a railway line, which runs straight from each to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub at: Vec2,
    /// How far along the line it is.
    pub along: Fx,
    /// Whether the stretch from here to the next point is in a tunnel.
    pub under: bool,
}

/// A line that ends where it began, and the train on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainDef {
    /// The last point lies on the first, a round later.
    pub line: Vec<Point>,
    /// Half the length of each car, the engine first.
    pub cars: Vec<Fx>,
}

/// Half the width of a car (`GeometryMinorRadius = 10`).
const HALF_WIDTH: Fx = Fx::from_ratio(10, 6);
/// `SpeedMax = 5`, the push `update` starts it with, and `Acceleration = 1.03`, a tick.
const TOP_SPEED: Fx = Fx::from_ratio(5, 6);
const PUSH: Fx = Fx::from_ratio(2, 600);
const GAIN: Fx = Fx::from_ratio(103, 100);
/// `KillSpeedMin = 1`.
const KILLS_FROM: Fx = Fx::from_ratio(1, 6);

/// Where a train is: how far along its line its front is, and how far it goes in a tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Train {
    pub along: Fx,
    pub speed: Fx,
}

/// Where a car is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Car {
    /// Its two ends, which are on the line; between them it cuts the corner.
    pub front: Vec2,
    pub back: Vec2,
    pub half: Fx,
    /// Whether its middle is in a tunnel.
    pub under: bool,
}

impl Car {
    pub fn middle(&self) -> Vec2 {
        (self.front + self.back).scale(Fx::from_ratio(1, 2))
    }
}

impl TrainDef {
    pub fn length(&self) -> Fx {
        self.line.last().map_or(Fx::ZERO, |p| p.along)
    }

    /// The point `along` the line, however many rounds that is, and whether it is in a tunnel.
    pub fn at(&self, along: Fx) -> (Vec2, bool) {
        let along = Fx(along.0.rem_euclid(self.length().0.max(1)));
        let k = self.line.partition_point(|p| p.along <= along).clamp(1, self.line.len() - 1);
        let (a, b) = (self.line[k - 1], self.line[k]);
        let part = (along - a.along) / (b.along - a.along).max(Fx(1));
        (a.at + (b.at - a.at).scale(part), a.under)
    }

    /// The cars of a train whose front is `along` the line, the engine first.
    pub fn cars_at(&self, along: Fx) -> impl Iterator<Item = Car> + '_ {
        let mut front = along;
        self.cars.iter().map(move |&half| {
            let (ahead, middle, behind) = (front, front - half, front - half - half);
            front = behind;
            Car { front: self.at(ahead).0, back: self.at(behind).0, half, under: self.at(middle).1 }
        })
    }
}

impl World {
    /// The trains, in the order of `MapDef::trains`.
    pub fn trains(&self) -> &[Train] {
        &self.trains
    }

    /// Whether a train would hit a `def` built at `pos`. Anyone may build there, as in Zero Hour; the
    /// AI knows better.
    pub(crate) fn on_railway(&self, def: crate::defs::DefId, pos: Vec2) -> bool {
        let near = self.rules.def(def).radius * Fx::from_ratio(3, 2) + HALF_WIDTH;
        self.map.trains.iter().flat_map(|t| t.line.windows(2)).any(|w| {
            let (to, off) = (w[1].at - w[0].at, pos - w[0].at);
            let part = (off.x * to.x + off.y * to.y) / to.length_sq().max(Fx(1));
            let foot = w[0].at + to.scale(part.max(Fx::ZERO).min(Fx::ONE));
            !w[0].under && pos.distance(foot) < near
        })
    }

    /// Moves the trains on, and deals with what is in their way.
    pub(crate) fn step_trains(&mut self) {
        self.roll_trains();
        for k in 0..self.trains.len() {
            let t = self.trains[k];
            let cars: Vec<Car> = self.map.trains[k].cars_at(t.along).collect();
            for (i, car) in cars.into_iter().enumerate() {
                // What is in a tunnel meets nothing on the hill above it.
                if !car.under {
                    self.meet(&car, i == 0 && t.speed >= KILLS_FROM);
                }
            }
        }
    }

    /// Moves the trains a tick on, and nothing else.
    pub fn roll_trains(&mut self) {
        for (t, def) in self.trains.iter_mut().zip(&self.map.trains) {
            t.speed = ((t.speed + PUSH) * GAIN).min(TOP_SPEED);
            t.along = Fx((t.along + t.speed).0.rem_euclid(def.length().0.max(1)));
        }
    }

    /// `car` hits what it is on top of; `kills`: it is an engine at speed.
    fn meet(&mut self, car: &Car, kills: bool) {
        let to = car.front - car.back;
        let length = to.length();
        if length == Fx::ZERO {
            return;
        }
        let (middle, ahead) = (car.middle(), to.scale(Fx::ONE / length));
        let mut dead: Vec<EntityId> = Vec::new();
        let mut aside: Vec<(EntityId, Vec2)> = Vec::new();
        for e in self.entities.iter().filter(|e| e.hp > 0 && e.inside.is_none()) {
            let d = self.rules.def(e.def);
            if d.flies() {
                continue;
            }
            let half = self.walls(e);
            // Its corner is at most one and a half times its longer half away.
            let near = car.half + (half[0].max(half[1])) * Fx::from_ratio(3, 2) + HALF_WIDTH;
            let off = e.pos - middle;
            if off.x.abs() > near || off.y.abs() > near {
                continue;
            }
            let mut hull = self.hull_at(e, middle);
            hull.fit([HALF_WIDTH, car.half], ahead);
            let Some(out) = hull.overlap(&self.hull_at(e, e.pos)) else { continue };
            if d.is_unit() {
                if kills {
                    dead.push(e.id);
                } else if d.armour != crate::defs::Armour::Infantry {
                    aside.push((e.id, out.scale(Fx::from_ratio(1, 4))));
                }
            } else if e.owner.is_some()
                && !matches!(d.role(), None | Some(BuildingRole::SupplyCenter | BuildingRole::Civilian))
            {
                dead.push(e.id);
            }
        }
        for (id, by) in aside {
            let from = self.entities.get(id).unwrap().pos;
            let to = self.map.clamp(from + by);
            if !self.nav_blocked_at(to) || self.nav_blocked_at(from) {
                self.entities.get_mut(id).unwrap().pos = to;
            }
        }
        for id in dead {
            let tick = self.tick;
            let e = self.entities.get_mut(id).unwrap();
            e.hp = 0;
            e.last_hit = Some(tick);
            let (at, def, victim) = (e.pos, e.def, e.owner);
            if let Some(o) = victim {
                let s = &mut self.stats[o.0 as usize];
                if self.rules.def(def).is_unit() { s.units_lost += 1 } else { s.buildings_lost += 1 }
            }
            self.events.push(Event::HitByTrain { target: id, def, at, victim });
        }
    }
}
