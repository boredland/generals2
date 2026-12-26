//! The roads collectors drive between a pile and a depot: one lane out and one lane back, so those
//! that meet never have to get past each other.
//!
//! A road is a loop driven one way round: from the depot along the lane out, across to the other
//! lane at the pile, back along that and across again at the depot. On it a collector waits for the
//! one ahead of it and for nobody else, and only as many drive on it as leave a gap somewhere
//! (`Road::holds`), so it can't jam; those beyond wait beside it until they are needed.
//!
//! Its middle line runs where both lanes fit side by side, if there is such a way (`Grid::road`).
//! Where a gap leaves room for one lane only, both run through it on the middle line, and collectors
//! take turns. Whatever they are doing, collectors keep out of each other (`World::bump`).
//!
//! Roads are derived from the nav grid and where pile and depot stand, so they need no place in the
//! state hash.

use crate::defs::Def;
use crate::entity::{Entity, EntityId, GatherPhase, Order};
use crate::fixed::{Angle, Fx, Vec2};
use crate::world::{World, dot, footprint};

/// Room between the two lanes, and between those behind each other, beyond what the hulls fill.
const VERGE: Fx = Fx::from_int(1);
/// How far ahead on its lane a collector aims, in points.
const AHEAD: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct RoadId {
    depot: EntityId,
    pile: EntityId,
    def: crate::defs::DefId,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Road {
    /// The nav grid it was laid out on.
    key: u64,
    /// The loop: points a unit of length apart, from where one unloads round to there again.
    points: Vec<Vec2>,
    /// Where the lane out starts, on the far side of the turn at the depot.
    out: usize,
    /// The point where one loads.
    pile: usize,
    /// Where both lanes are one: the stretches of `points` that share their ground, those out first.
    tight: Vec<[(usize, usize); 2]>,
    /// Laid out for one collector alone, or for more, and how many it could then hold.
    alone: bool,
    room: usize,
    /// How many drive on it at once, and which: the oldest.
    holds: usize,
    drivers: Vec<Driver>,
    /// Where those beyond wait, each on a spot of its own beside the road, and which.
    spots: Vec<Vec2>,
    waiting: Vec<(EntityId, Vec2)>,
}

/// One who drives on a road, as it stood when the tick began.
#[derive(Clone, Copy, Debug)]
struct Driver {
    id: EntityId,
    /// On its way in with its load, or out for one.
    home: bool,
    /// The point of the road it is at, if it has got there.
    at: Option<usize>,
}

impl Road {
    fn driver(&self, id: EntityId) -> Option<&Driver> {
        self.drivers.iter().find(|d| d.id == id)
    }

    /// The points it passes on its way to the pile, or `home`.
    fn half(&self, home: bool) -> core::ops::RangeInclusive<usize> {
        if home { self.pile..=self.points.len() - 1 } else { 0..=self.pile }
    }

    /// The nearest point to `at` on its way, and how far off that is.
    fn nearest(&self, at: Vec2, home: bool) -> (Fx, usize) {
        let half = self.half(home);
        let mut best = (self.points[*half.start()].distance(at), *half.start());
        for k in half.skip(1) {
            let off = self.points[k] - at;
            // Only what may be nearer is worth a square root.
            if off.x.abs() < best.0 && off.y.abs() < best.0 {
                best = best.min((off.length(), k));
            }
        }
        best
    }

    /// Where a `d` at `at` that faces `ahead` is on its lane out, or `home`, if it is on it.
    fn place(&self, at: Vec2, ahead: Vec2, home: bool, d: &Def) -> Option<usize> {
        if self.points.is_empty() {
            return None;
        }
        let on = (footprint(d)[0] + VERGE / Fx::from_int(2)).min(Fx::from_ratio(3, 2));
        let (off, k) = self.nearest(at, home);
        if off <= on {
            return Some(k);
        }
        // Done at its dock before it had rolled all the way up, it is still at the end of the other
        // lane, in the way of the next.
        let (off, k) = self.nearest(at, !home);
        let left = *self.half(!home).end() - k;
        let along = unit(self.points[k] - self.points[k.saturating_sub(1)]);
        // One on its way across from beside the road isn't on that lane.
        let straight = off <= VERGE / Fx::from_int(2) && dot(along, ahead) > Fx::from_ratio(9, 10);
        (straight && left <= footprint(d)[1].floor_int() as usize + 2).then_some(k)
    }

    /// The next step of `speed` from `at`: onto its lane first, then along it.
    fn onward(&self, at: Vec2, home: bool, speed: Fx) -> Vec2 {
        let (off, k) = self.nearest(at, home);
        let ahead = if off > Fx::ONE { 1 } else { AHEAD.min(self.points.len() / 8).max(1) };
        at.step_toward(self.points[(k + ahead).min(*self.half(home).end())], speed)
    }

    /// Whether something reaching `clear` from `at` would stand on it.
    pub(crate) fn crosses(&self, at: Vec2, clear: [Fx; 2]) -> bool {
        self.points.iter().any(|p| {
            let off = *p - at;
            off.x.abs() < clear[0] && off.y.abs() < clear[1]
        })
    }
}

fn unit(v: Vec2) -> Vec2 {
    let long = v.length();
    if long < Fx::from_ratio(1, 100) { Vec2::ZERO } else { v.scale(Fx::ONE / long) }
}

/// Whether it is taking its load in, or unloading.
fn homeward(e: &Entity) -> bool {
    matches!(e.order, Order::Gather { phase: GatherPhase::ToDepot { .. } | GatherPhase::Unloading { .. }, .. })
}

/// How long a `d` is on its diagonal: the room it takes as it turns.
fn turning(d: &Def) -> Fx {
    let half = footprint(d);
    Vec2::new(half[0], half[1]).length() * Fx::from_int(2)
}

/// How much of a road each `d` on it takes, so that they needn't wait for each other all the way
/// round: at a corner they are nearer to each other than along the road. On the ground, where one just
/// out of its dock stands in the turn for longer, some more.
fn spacing(d: &Def) -> Fx {
    turning(d) * Fx::from_ratio(if d.flies() { 115 } else { 125 }, 100) + VERGE
}

/// How far off the road a `d` is already in the way of those on it.
fn beside(d: &Def) -> Fx {
    footprint(d)[0] + turning(d) / Fx::from_int(2) + VERGE
}

impl World {
    /// Lays out the roads that are missing, and forgets those no longer driven.
    pub(crate) fn refresh_roads(&mut self) {
        let mut wanted: Vec<(RoadId, EntityId)> = Vec::new();
        for e in self.entities.iter() {
            let Order::Gather { pile, phase } = e.order else { continue };
            let Some(owner) = e.owner else { continue };
            let depot = match phase {
                GatherPhase::ToDepot { depot } | GatherPhase::Unloading { depot, .. } => Some(depot),
                _ => self.entities.get(pile).and_then(|p| self.find_depot(owner, p.pos)),
            };
            wanted.extend(depot.map(|depot| (RoadId { depot, pile, def: e.def }, e.id)));
        }
        wanted.sort_unstable();
        let mut roads = core::mem::take(&mut self.roads);
        let alone = |id: &RoadId| wanted.iter().filter(|(w, _)| w == id).count() < 2;
        roads.retain(|id, r| r.key == self.nav_key && wanted.iter().any(|(w, _)| w == id) && r.alone == alone(id));
        roads.values_mut().for_each(|r| {
            r.drivers.clear();
            r.waiting.clear();
        });
        for &(id, _) in &wanted {
            roads.entry(id).or_insert_with(|| self.lay_out(id, alone(&id)));
        }
        // Whoever is on the road stays on it, loaded ones above all; then the older go first.
        let mut all: Vec<(RoadId, Driver)> = wanted
            .iter()
            .map(|&(id, driver)| {
                let e = self.entities.get(driver).unwrap();
                let home = homeward(e);
                (
                    id,
                    Driver {
                        id: driver,
                        home,
                        at: roads[&id].place(e.pos, e.hull.ahead(), home, self.rules.def(e.def)),
                    },
                )
            })
            .collect();
        all.sort_unstable_by_key(|(id, d)| (*id, !d.home, d.at.is_none(), d.id));
        for (id, d) in all {
            let (road, driver) = (roads.get_mut(&id).unwrap(), d.id);
            if road.drivers.len() < road.holds {
                road.drivers.push(d);
            } else {
                // The nearest spot that is left, so nobody has to cross the road for one.
                let at = self.entities.get(driver).unwrap().pos;
                let left = road.spots.iter().filter(|s| road.waiting.iter().all(|(_, taken)| taken != *s));
                if let Some(&spot) = left.min_by_key(|s| (s.distance(at), s.x, s.y)) {
                    road.waiting.push((driver, spot));
                }
            }
        }
        self.roads = roads;
    }

    fn lay_out(&self, id: RoadId, alone: bool) -> Road {
        let there_and_back = self.lanes(id);
        let there_and_back = Road { alone, room: there_and_back.holds, ..there_and_back };
        let d = self.rules.def(id.def);
        // Those on foot need little room, and flyers have the depot's and the pile's as well.
        if there_and_back.holds >= 2 || d.flies() || d.body.is_none() {
            return there_and_back;
        }
        match self.ring(id) {
            // One by itself has the shorter way there and back.
            Some(ring) if alone => Road { room: ring.holds, ..there_and_back },
            Some(ring) => Road { alone, room: ring.holds, ..ring },
            None => there_and_back,
        }
    }

    /// The road round a pile too near its depot for two to pass between them: they unload as they
    /// drive by the depot, and load on the far side.
    fn ring(&self, id: RoadId) -> Option<Road> {
        let (depot, pile) = (self.entities.get(id.depot)?, self.entities.get(id.pile)?);
        let d = self.rules.def(id.def);
        let ahead = unit(pile.pos - depot.pos);
        let side = Vec2::new(ahead.y, Fx::ZERO - ahead.x);
        let hair = Fx::from_ratio(1, 10);
        let clear = |e: &Entity| self.rules.def(e.def).radius + d.radius + hair;
        // Along the depot's wall, a corner of it if need be.
        let by = |out: i64| depot.pos + ahead.scale(clear(depot) + Fx::from_ratio(out, 4));
        let wall = self.hull_at(depot, depot.pos);
        let at_wall = |at: Vec2| {
            let mut hull = self.hull_at(depot, at);
            hull.fit(footprint(d), side);
            wall.overlap(&hull).is_none()
        };
        let stop = (0..40).map(by).find(|&at| at_wall(at))?;
        let round = clear(pile).max(footprint(d)[0] + self.rules.def(pile.def).radius);
        let off = pile.pos.distance(stop).max(round);
        if off > pile.pos.distance(stop) + Fx::ONE {
            return None;
        }
        let at = |a: Angle| pile.pos + a.ahead().scale(round);
        let front = (Vec2::ZERO - ahead).bearing();
        // It leaves the circle where that turns towards the depot.
        let turned = |k: u16| Angle(front.0.wrapping_add(k.wrapping_mul(512)));
        let first = (0..32).find(|&k| dot(turned(k).ahead(), Vec2::ZERO - ahead) * off <= round).unwrap_or(32);
        let mut corners = vec![pile.pos - ahead.scale(off)];
        corners.extend((first..=128 - first).map(|k| at(turned(k))));
        corners.push(corners[0]);
        let mut points = vec![corners[0]];
        for &next in &corners[1..] {
            let mut p = *points.last().unwrap();
            while p.distance(next) > Fx::ONE {
                p = p.step_toward(next, Fx::ONE);
                points.push(p);
            }
        }
        let open = points.iter().all(|&p| {
            let others = self.entities.iter().filter(|e| e.id != id.depot && e.id != id.pile);
            let mut built = others.filter(|e| !self.rules.def(e.def).is_unit());
            self.map.contains(p)
                && !self.map.terrain_within(p, footprint(d)[0])
                && built.all(|e| e.pos.distance(p) >= clear(e))
        });
        let holds = self.road_holds(points.len(), d);
        if !open || holds < 2 {
            return None;
        }
        let far = beside(d) + VERGE * Fx::from_int(2);
        let bays = points.iter().skip(points.len() / 4).take(points.len() / 2);
        let spots = self.spots(id.def, &points, bays.map(|&p| p + unit(p - pile.pos).scale(far)));
        let half = points.len() / 2;
        Some(Road { key: self.nav_key, points, pile: half, holds, spots, ..Road::default() })
    }

    /// How many a loop of `points` leaves room to drive on.
    fn road_holds(&self, points: usize, d: &Def) -> usize {
        (Fx::from_int(points as i64) / spacing(d)).floor_int().max(1) as usize
    }

    /// Those of `bays` where a `def` stands clear of the road along `points`, of buildings and of
    /// the others there.
    fn spots(&self, def: crate::defs::DefId, points: &[Vec2], bays: impl Iterator<Item = Vec2>) -> Vec<Vec2> {
        let d = self.rules.def(def);
        let room = turning(d) / Fx::from_int(2);
        let mut spots: Vec<Vec2> = Vec::new();
        for p in bays {
            let built = || {
                self.entities.iter().filter(|e| !self.rules.def(e.def).is_unit()).any(|e| {
                    let [w, l] = crate::nav::span(self.walls(e), e.hull);
                    (e.pos.x - p.x).abs() < w + room && (e.pos.y - p.y).abs() < l + room
                })
            };
            if self.map.contains(p)
                && spots.iter().all(|q| q.distance(p) >= turning(d) + VERGE)
                && !points.iter().any(|q| q.distance(p) < beside(d) + VERGE)
                && (d.flies() || !self.nav_blocked_at(p) && !built())
            {
                spots.push(p);
            }
        }
        spots
    }

    /// The road between them with a lane each way.
    fn lanes(&self, id: RoadId) -> Road {
        let empty = Road { key: self.nav_key, ..Road::default() };
        let (Some(depot), Some(pile)) = (self.entities.get(id.depot), self.entities.get(id.pile)) else {
            return empty;
        };
        let d = self.rules.def(id.def);
        let half = footprint(d)[0] + VERGE / Fx::from_int(2);
        let ahead = unit(pile.pos - depot.pos);
        // As far as it drives up to either.
        let near = self.touch_at(id.def, depot.pos, pile.pos, id.depot);
        let far = self.touch_at(id.def, pile.pos, depot.pos, id.pile);
        let (from, to) = (depot.pos + ahead.scale(near), pile.pos - ahead.scale(far));
        if ahead == Vec2::ZERO || depot.pos.distance(pile.pos) <= near + far {
            return empty;
        }
        let corners = if d.flies() {
            vec![from, to]
        } else {
            let Some(way) = self.nav.road(from, to, half) else { return empty };
            // The last cells before the pile's edge count as blocked.
            [vec![from], way, vec![to]].concat()
        };
        let mut mid = vec![from];
        for &next in &corners[1..] {
            let mut at = *mid.last().unwrap();
            while at.distance(next) > Fx::ONE {
                at = at.step_toward(next, Fx::ONE);
                mid.push(at);
            }
        }
        let n = mid.len();
        if n < 2 {
            return empty;
        }
        let right: Vec<Vec2> = (0..n)
            .map(|i| {
                let t = unit(mid[(i + 3).min(n - 1)] - mid[i.saturating_sub(3)]);
                Vec2::new(t.y, Fx::ZERO - t.x)
            })
            .collect();
        // Right up to pile and depot the cells are theirs, not in the way.
        let by = Fx::from_int(4);
        let open = |p: Vec2| {
            d.flies() || !self.nav_blocked_at(p) || p.distance(pile.pos) < far + by || p.distance(depot.pos) < near + by
        };
        let mut single: Vec<bool> =
            (0..n).map(|i| !open(mid[i] + right[i].scale(half)) || !open(mid[i] - right[i].scale(half))).collect();
        // Two tight places too near each other to wait between are one.
        let between = 2 * turning(d).floor_int() as usize + 6;
        let narrow: Vec<usize> = (0..n).filter(|&i| single[i]).collect();
        for pair in narrow.windows(2).filter(|p| p[1] - p[0] <= between) {
            single[pair[0]..pair[1]].fill(true);
        }
        // The lanes draw together on the way to a tight place.
        let offset = |i: usize| {
            let reach = 2 * (half.floor_int() as usize + 1);
            let near = (i.saturating_sub(reach)..(i + reach + 1).min(n)).filter(|&k| single[k]);
            near.map(|k| k.abs_diff(i)).min().map_or(half, |k| half.min(Fx::from_ratio(k as i64, 2)))
        };
        let statics: Vec<(Vec2, Fx)> = self
            .entities
            .iter()
            .filter(|_| !d.flies())
            .map(|e| (e.pos, self.rules.def(e.def)))
            .filter(|(_, d)| !d.is_unit())
            .map(|(at, o)| (at, o.radius + d.radius))
            .collect();
        // Clear of every building's circle, or it would be pushed off its lane there.
        let lane = |i: usize, sign: i64| {
            let mut p = mid[i] + right[i].scale(offset(i)).scale(Fx::from_int(sign));
            for &(at, clear) in &statics {
                let off = p - at;
                if off.x.abs() < clear && off.y.abs() < clear && off.length() < clear {
                    p = at + unit(off).scale(clear);
                }
            }
            self.map.clamp(p)
        };
        // A lane starts and ends where the hull is clear of pile and depot: beside the middle line
        // a slanting wall may come nearer.
        let clear = |i: usize, sign: i64, dock: &Entity| {
            let mut hull = self.hull_at(dock, lane(i, sign));
            hull.fit(footprint(d), Vec2::new(Fx::ZERO - right[i].y, right[i].x));
            d.flies() || self.hull_at(dock, dock.pos).overlap(&hull).is_none()
        };
        let trimmed = |sign: i64| {
            let first = (0..n / 2).find(|&i| clear(i, sign, depot)).unwrap_or(0);
            let last = (n / 2..n).rev().find(|&i| clear(i, sign, pile)).unwrap_or(n - 1);
            (first, last)
        };
        let (out, back) = (trimmed(1), trimmed(-1));
        let mut points = Vec::new();
        let across = |points: &mut Vec<Vec2>, from: Vec2, to: Vec2| {
            let mut at = from;
            while at.distance(to) > Fx::from_ratio(3, 2) {
                at = at.step_toward(to, Fx::ONE);
                points.push(at);
            }
        };
        across(&mut points, lane(back.0, -1), lane(out.0, 1));
        let start = points.len();
        points.extend((out.0..=out.1).map(|i| lane(i, 1)));
        let at_pile = points.len() - 1;
        across(&mut points, lane(out.1, 1), lane(back.1, -1));
        let turned = points.len();
        points.extend((back.0..=back.1).rev().map(|i| lane(i, -1)));

        // Two rows on either side, the middle of the road first, where nobody turns.
        let apart = turning(d) + VERGE;
        let bay = |i: usize, sign: i64, row: i64| {
            let off = half + beside(d) + VERGE * Fx::from_int(2) + apart * Fx::from_int(row);
            mid[i] + right[i].scale(off).scale(Fx::from_int(sign))
        };
        let step = apart.floor_int() as usize + 1;
        let along =
            (0..=n / 2 / step).flat_map(|k| [n / 2 + k * step, (n / 2).wrapping_sub(k * step)]).filter(|&i| i < n);
        let bays = (0..2).flat_map(|row| along.clone().flat_map(move |i| [(i, 1, row), (i, -1, row)]));
        let spots = self.spots(id.def, &points, bays.map(|(i, sign, row)| bay(i, sign, row)));

        let mut holds = self.road_holds(points.len(), d);
        let mut tight = Vec::new();
        let mut i = 0;
        while i < n {
            if !single[i] {
                i += 1;
                continue;
            }
            let end = (i..n).take_while(|&k| single[k]).last().unwrap();
            let there = |i: usize| start + i.clamp(out.0, out.1) - out.0;
            let here = |i: usize| turned + back.1 - i.clamp(back.0, back.1);
            tight.push([(there(i), there(end)), (here(end), here(i))]);
            // On either side of it all of them must find room, or those outside keep those inside in.
            let beside = Fx::from_int(2 * i.min(n - 1 - end) as i64) + half * Fx::from_int(2);
            holds = holds.min((beside / spacing(d)).floor_int().max(1) as usize);
            i = end + 1;
        }
        Road { key: self.nav_key, points, out: start, pile: at_pile, tight, holds, spots, ..Road::default() }
    }

    /// A step of collector `id` round the road between `depot` and `pile`, `home` with its load or
    /// out for one: where to, and whether it is there. `None` where there is no road.
    pub(crate) fn haul(
        &mut self,
        id: EntityId,
        depot: EntityId,
        pile: EntityId,
        home: bool,
        speed: Fx,
    ) -> Option<(Vec2, bool)> {
        let e = self.entities.get(id)?;
        let (pos, def, d) = (e.pos, e.def, self.rules.def(e.def));
        let road = self.roads.get(&RoadId { depot, pile, def: e.def }).filter(|r| !r.points.is_empty())?;
        let half = footprint(d);
        let (off, k) = road.nearest(pos, home);
        let last = *road.half(home).end();
        let beside = beside(d);
        if road.driver(id).is_none() {
            // Not its turn: it waits on its spot, or anywhere clear of the road.
            if let Some(&(_, spot)) = road.waiting.iter().find(|(w, _)| *w == id) {
                return Some((self.approach(id, spot, Fx::ZERO, speed).0, false));
            }
            let (off, k) = road.nearest(pos, false).min(road.nearest(pos, true));
            let near = road.points[k];
            if off > beside + VERGE * Fx::from_int(3) {
                return Some((self.approach(id, near, beside + VERGE, speed).0, false));
            }
            let away = unit(pos - near);
            let to = self.map.clamp(pos + away.scale(speed));
            let free = off < beside && (d.flies() || !self.nav_blocked_at(to));
            return Some((if free { to } else { pos }, false));
        }
        // There once its nose is: it rolls the rest while it works (`roll_up`). A building next to it
        // may keep it off the very spot.
        let dock = if home { depot } else { pile };
        let at = self.entities.get(dock)?.pos;
        let there = road.points[last].distance(pos)
            <= half[0].clamp(Fx::from_ratio(1, 2), Fx::from_int(2)) / Fx::from_int(2) + Fx::from_ratio(1, 10);
        let near = last - k.min(last) <= half[1].floor_int() as usize && off <= Fx::ONE;
        if near && matches!(e.order, Order::Gather { phase: GatherPhase::ToPile | GatherPhase::ToDepot { .. }, .. })
            || k + 1 >= last && there
            || k + 8 >= last && self.road_of(id).is_some() && pos.distance(at) <= self.touch_at(e.def, at, pos, dock)
        {
            return Some((pos, true));
        }
        if off > beside {
            let to = road.points[k];
            return Some((self.approach(id, to, Fx::ZERO, speed).0, false));
        }
        if self.takes_turns(id, road, k) {
            return Some((pos, false));
        }
        let p = road.onward(pos, home, speed);
        if self.follows(id, road, k, p).is_some() && !self.goes_first(id, road, speed) {
            return Some((pos, false));
        }
        let left = Fx::from_int(last.saturating_sub(k) as i64);
        let speed = self.ease(id, left, speed);
        let road = &self.roads[&RoadId { depot, pile, def }];
        Some((road.onward(pos, home, speed), false))
    }

    /// Collector `id`, at its dock already, drives the rest of the way up to it.
    pub(crate) fn roll_up(
        &mut self,
        id: EntityId,
        depot: Option<EntityId>,
        pile: EntityId,
        home: bool,
        speed: Fx,
    ) -> Vec2 {
        let pos = self.entities.get(id).unwrap().pos;
        if depot.is_none_or(|depot| {
            !self.roads.iter().any(|(r, road)| r.depot == depot && r.pile == pile && road.driver(id).is_some())
        }) {
            return pos;
        }
        self.haul(id, depot.unwrap(), pile, home, speed).map_or(pos, |(to, _)| to)
    }

    /// Whether driver `id`, held up by the one ahead, is to go on all the same: on a short road hulls
    /// may touch across its corners, so that each waits for the next all the way round. Then the one
    /// with the most road ahead of it goes.
    fn goes_first(&self, id: EntityId, road: &Road, speed: Fx) -> bool {
        // Whom each waits for, and how far ahead that one is.
        let next = |id: EntityId| {
            let e = self.entities.get(id)?;
            let Order::Gather { phase: GatherPhase::ToPile | GatherPhase::ToDepot { .. }, .. } = e.order else {
                return None;
            };
            let home = homeward(e);
            self.follows(id, road, road.nearest(e.pos, home).1, road.onward(e.pos, home, speed))
        };
        let Some((mut at, mine)) = next(id) else { return false };
        let long = footprint(self.rules.def(self.entities.get(id).unwrap().def))[1] * Fx::from_int(2) + VERGE;
        if Fx::from_int(mine as i64) < long {
            return false;
        }
        for _ in 0..road.drivers.len() {
            if at == id {
                return true;
            }
            match next(at) {
                Some((then, gap)) if (gap, at) < (mine, id) => at = then,
                _ => return false,
            }
        }
        false
    }

    /// The driver ahead that `id`, at point `k`, has to wait for before it can go to `p`, and how many
    /// points ahead it is.
    fn follows(&self, id: EntityId, road: &Road, k: usize, p: Vec2) -> Option<(EntityId, usize)> {
        let total = road.points.len();
        let e = self.entities.get(id).unwrap();
        let d = self.rules.def(e.def);
        let near = (turning(d) + VERGE).floor_int() as usize + 1;
        let long = footprint(d)[1] * Fx::from_int(2) + VERGE;
        let hull = |at: Vec2, way: Vec2| {
            let mut hull = self.hull_at(e, at);
            if way != Vec2::ZERO {
                hull.face(way);
            }
            hull
        };
        let mut mine = vec![hull(p, unit(p - e.pos)), self.hull_at(e, p)];
        // It leaves the depot once it finds room on its lane, not to stand in the turn.
        if !homeward(e) && k < road.out.min(2) {
            let at = road.points[road.out];
            mine.push(hull(at, unit(road.points[(road.out + 1).min(road.pile)] - at)));
        }
        let held = road.drivers.iter().filter(|o| o.id != id).filter_map(|o| {
            let (at, o) = (o.at?, self.entities.get(o.id).filter(|o| o.hp > 0)?);
            let gap = (at + total - k) % total;
            // On a short road each is ahead of the other: the nearer one is.
            if gap > near + 2 + if k < 2 { road.out } else { 0 }
                || 2 * gap > total
                || (gap == 0 || 2 * gap == total) && id < o.id
            {
                return None;
            }
            let touch = || mine.iter().any(|m| self.hull_at(o, o.pos).overlap(m).is_some());
            (Fx::from_int(gap as i64) < long || touch()).then_some((gap, o.id))
        });
        held.min().map(|(gap, o)| (o, gap))
    }

    /// Whether driver `id`, at point `k`, has to wait before the next stretch with one lane only: for
    /// one coming the other way that is in it, or, of two that get there at once, for the older.
    fn takes_turns(&self, id: EntityId, road: &Road, k: usize) -> bool {
        let e = self.entities.get(id).unwrap();
        let long = turning(self.rules.def(e.def)).floor_int() as usize + 2;
        let home = homeward(e);
        road.tight.iter().any(|&stretch| {
            let [mine, theirs] = if home { [stretch[1], stretch[0]] } else { stretch };
            if k >= mine.0 || k + long < mine.0 {
                return false;
            }
            road.drivers.iter().filter(|o| o.id != id).any(|o| {
                let there = self.entities.get(o.id).filter(|o| o.hp > 0);
                let Some((at, there)) = there.map(|e| (o.at.unwrap_or_else(|| road.nearest(e.pos, o.home).1), o.home))
                else {
                    return false;
                };
                let clear = long / 2;
                // The dock may lie in it: whoever loads there comes out this way.
                let inside = there != home && (theirs.0..=theirs.1 + clear).contains(&at)
                    || there == home && mine.1 + 1 >= *road.half(home).end() && at >= mine.0;
                inside || there != home && o.id < id && at < theirs.0 && at + long >= theirs.0
            })
        })
    }

    /// How many collectors find room on the roads to `depot`; `None` while nobody drives there.
    pub(crate) fn road_room(&self, depot: EntityId) -> Option<usize> {
        let there = self.roads.iter().filter(|(id, r)| id.depot == depot && r.room > 0);
        there.map(|(_, r)| r.room).max()
    }

    /// The road `id` was on its lane of as the tick began, if it is one of its drivers.
    pub(crate) fn road_of(&self, id: EntityId) -> Option<&Road> {
        self.roads.values().find(|r| r.driver(id).is_some_and(|d| d.at.is_some()))
    }

    /// The other collectors that drive or fly on `id`'s level.
    fn collectors(&self, id: EntityId) -> impl Iterator<Item = &Entity> {
        let flies = self.entities.get(id).is_some_and(|e| self.rules.def(e.def).flies());
        self.entities.iter().filter(move |o| {
            let d = self.rules.def(o.def);
            o.id != id && o.hp > 0 && o.inside.is_none() && d.collector().is_some() && d.flies() == flies
        })
    }

    /// Turns collector `id`, which stood at `before`, aside if it has driven into another, to the
    /// right if it can, and holds it where it was if there is no way past. Drivers on one road have
    /// kept clear of each other already (`follows`).
    pub(crate) fn bump(&mut self, id: EntityId, before: Vec2) {
        let Some(e) = self.entities.get(id) else { return };
        if e.pos == before || e.inside.is_some() {
            return;
        }
        let road = self.road_of(id);
        let deep = |pos: Vec2| {
            let mine = self.hull_at(e, pos);
            // Those that aren't on a road get out of the way of one that is (`part_hulls`).
            let off = |o: &Entity| self.road_of(o.id).is_none();
            let each = self.collectors(id).filter(|o| {
                let near = o.pos.distance(pos) < Fx::from_int(20);
                let same = |r: &Road| r.driver(o.id).is_some_and(|d| d.at.is_some());
                near && !road.is_some_and(|r| same(r) || off(o))
            });
            each.filter_map(|o| self.hull_at(o, o.pos).overlap(&mine)).map(|v| v.length()).max().unwrap_or(Fx::ZERO)
        };
        let was = deep(before).max(Fx::from_ratio(1, 4));
        if deep(e.pos) <= was {
            return;
        }
        let (step, flies) = (e.pos - before, self.rules.def(e.def).flies());
        // An eighth and a quarter turn, as cosine and sine in thousandths.
        let turns = [(707, 707), (0, 1000), (707, -707), (0, -1000)].map(|(cos, sin)| {
            let (c, s) = (Fx::from_ratio(cos, 1000), Fx::from_ratio(sin, 1000));
            before + Vec2::new(step.x * c + step.y * s, step.y * c - step.x * s)
        });
        let free = |p: &Vec2| {
            let open = flies || !self.nav_blocked_at(*p) || self.nav_blocked_at(before);
            self.map.contains(*p) && open && deep(*p) <= was
        };
        let to = turns.into_iter().find(free).unwrap_or(before);
        self.entities.get_mut(id).unwrap().pos = to;
    }
}
