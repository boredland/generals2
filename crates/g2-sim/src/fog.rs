//! Fog of war: what each player can see and has seen.
//!
//! The map is divided into square cells of `CELL` world units. Every tick a player's *visible*
//! cells are recomputed from the sight radius of each of their units and finished buildings,
//! and their allies' (allies share vision, as in Generals and OpenRA); *explored* cells are the
//! union of everything ever visible. Enemy units count only where visible; enemy buildings are
//! remembered as last seen on explored cells (`Memory`).
//!
//! Sight ranges are not in any archived Generals 2 source. They follow Zero Hour's data (EA's
//! GPL release, `vendor/superhackers/GeneralsGamePatch2`): armed units see as far as their
//! weapon reaches (Battlemaster 150/150, Red Guard 100/100), widened here by the acquisition
//! margin so a guard can see what it would engage; buildings see further than units.

use std::collections::BTreeMap;

use crate::defs::{BuildingRole, DefId, Rules};
use crate::entity::{Entities, Entity, EntityId, PlayerId};
use crate::fixed::{Fx, Vec2};

/// Fog cell edge in world units.
pub const CELL: i64 = 8;
/// Unarmed units (constructors, collectors).
pub const UNIT_SIGHT: Fx = Fx::from_int(25);
/// Finished buildings; foundations see as far as an unarmed unit.
pub const BUILDING_SIGHT: Fx = Fx::from_int(30);

/// An enemy building as a player last saw it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Seen {
    pub def: DefId,
    pub owner: PlayerId,
    pub pos: Vec2,
}

/// One player's view of the map.
#[derive(Clone, Debug, Default)]
pub struct Vision {
    pub w: i32,
    pub h: i32,
    visible: Vec<bool>,
    explored: Vec<bool>,
    /// Enemy buildings last seen on explored cells, keyed by entity. A building seen destroyed
    /// (its cell visible, the building gone) is forgotten.
    pub memory: BTreeMap<EntityId, Seen>,
    /// Enemy stealth units one of this player's detectors has in range now. Recomputed every
    /// tick from positions, so it is not hashed.
    pub detected: std::collections::BTreeSet<EntityId>,
}

impl Vision {
    pub fn new(width: Fx, height: Fx) -> Vision {
        let w = (width.floor_int() / CELL + 1) as i32;
        let h = (height.floor_int() / CELL + 1) as i32;
        let n = (w * h) as usize;
        Vision {
            w,
            h,
            visible: vec![false; n],
            explored: vec![false; n],
            memory: BTreeMap::new(),
            detected: Default::default(),
        }
    }

    fn cell(&self, p: Vec2) -> Option<usize> {
        cell_index(self.w, self.h, p)
    }

    pub fn is_visible(&self, p: Vec2) -> bool {
        self.cell(p).is_some_and(|i| self.visible[i])
    }

    pub fn is_explored(&self, p: Vec2) -> bool {
        self.cell(p).is_some_and(|i| self.explored[i])
    }

    /// Cell `(x, y)` state for drawing: `(explored, visible)`.
    pub fn cell_state(&self, x: i32, y: i32) -> (bool, bool) {
        let i = (y * self.w + x) as usize;
        (self.explored[i], self.visible[i])
    }

    /// Centres of the cells never explored, in row order.
    pub fn unexplored_centres(&self) -> impl Iterator<Item = Vec2> + '_ {
        let w = self.w;
        self.explored.iter().enumerate().filter(|&(_, &e)| !e).map(move |(i, _)| centre(i as i32 % w, i as i32 / w))
    }

    /// Centres of the cells out of sight now, in row order.
    pub fn unseen_centres(&self) -> impl Iterator<Item = Vec2> + '_ {
        let w = self.w;
        (0..w * self.h).map(move |i| centre(i % w, i / w)).filter(|&c| !self.is_visible(c))
    }

    /// Marks every cell whose centre lies within `r` of `c` as visible and explored. The test
    /// is exact on raw fixed-point values: squared sight distances stay far below `i64::MAX`.
    fn reveal(&mut self, c: Vec2, r: Fx) {
        let to_cell = |v: Fx| (v.floor_int().max(0) / CELL) as i32;
        let (x0, x1) = (to_cell(c.x - r), to_cell(c.x + r).min(self.w - 1));
        let (y0, y1) = (to_cell(c.y - r), to_cell(c.y + r).min(self.h - 1));
        let r2 = r.0 * r.0;
        let cx = centre(x0, 0).x.0 - c.x.0;
        let cell = Fx::from_int(CELL).0;
        for y in y0..=y1 {
            let dy = (centre(0, y).y - c.y).0;
            let rem = r2 - dy * dy;
            if rem < 0 {
                continue;
            }
            // The row's cells inside the disc are one contiguous run around the centre.
            let row = (y * self.w) as usize;
            let inside = |x: i32| {
                let dx = cx + (x - x0) as i64 * cell;
                dx * dx <= rem
            };
            let Some(first) = (x0..=x1).find(|&x| inside(x)) else { continue };
            let last = (first..=x1).rev().find(|&x| inside(x)).unwrap_or(first);
            let span = row + first as usize..=row + last as usize;
            self.visible[span.clone()].fill(true);
            self.explored[span].fill(true);
        }
    }

    /// Hash input: the explored cells (visibility follows from positions) and the memory.
    pub(crate) fn hash_into(&self, mut put: impl FnMut(u64)) {
        let explored = self.explored.iter().filter(|&&e| e).count();
        put(explored as u64);
        for (i, _) in self.explored.iter().enumerate().filter(|&(_, &e)| e) {
            put(i as u64);
        }
        put(self.memory.len() as u64);
        for (id, s) in &self.memory {
            put(((id.index as u64) << 32) | id.generation as u64);
            put(s.def.0 as u64);
            put(s.pos.x.0 as u64);
            put(s.pos.y.0 as u64);
        }
    }
}

/// How far `def` sees, for an entity that is (`complete`) or isn't finished yet. A deployable
/// unit sees as far as its longest weapon reaches, so the howitzer has targets to set up for.
pub fn sight(rules: &Rules, def: DefId, complete: bool, acquire: Fx) -> Fx {
    let d = rules.def(def);
    let weapon = d.deploy.map(|dep| dep.weapon).into_iter().chain(d.weapon()).map(|w| w.range).max();
    match weapon {
        _ if d.sight > Fx::ZERO && complete => d.sight + d.radius,
        Some(range) => range + acquire + d.radius,
        None if d.is_building() && complete => BUILDING_SIGHT + d.radius,
        None if d.is_unit() || d.is_building() => UNIT_SIGHT + d.radius,
        None => Fx::ZERO,
    }
}

/// Whether `e` is stealthed at `tick`: a stealth unit that hasn't fired in the last
/// `STEALTH_REVEAL_TICKS` (nor walks, if it must
/// keep still, nor is still being built).
pub fn hidden(rules: &Rules, e: &Entity, tick: u32) -> bool {
    let quiet = e.revealed_until.is_none_or(|t| tick >= t);
    let d = rules.def(e.def);
    let still = (!d.still || e.vel == Vec2::ZERO) && e.is_complete();
    quiet && (d.stealth && still || e.scrambled || e.disguise.is_some())
}

/// What players see besides what their own see for themselves.
#[derive(Default)]
pub struct Extra {
    /// Spots looked at from above: whose, where and how far around.
    pub spots: Vec<(PlayerId, Vec2, Fx)>,
    /// Per player: they see what their enemies' command centers see, and what all enemies do.
    pub taps: Vec<(bool, bool)>,
    /// How far each entity that sees or detects otherwise than its def says does so.
    pub sights: BTreeMap<EntityId, (Fx, Fx)>,
}

/// Recomputes every player's visible cells, the enemy stealth units their side's detectors
/// reveal, and updates explored cells and building memory. `teams[p]` is player `p`'s team: 0
/// alone, else allied with every player of the same team, whose sight and detectors they share.
pub fn update(
    visions: &mut [Vision],
    teams: &[u8],
    entities: &Entities,
    rules: &Rules,
    acquire: Fx,
    tick: u32,
    extra: &Extra,
) {
    let allied = |a: usize, b: usize| a == b || (teams[a] != 0 && teams[a] == teams[b]);
    for v in visions.iter_mut() {
        v.visible.fill(false);
        v.detected.clear();
    }
    for e in entities.iter() {
        let Some(owner) = e.owner else { continue };
        if e.hp <= 0 {
            continue;
        }
        let r = extra.sights.get(&e.id).map_or_else(|| sight(rules, e.def, e.is_complete(), acquire), |s| s.0);
        let center = rules.def(e.def).role() == Some(BuildingRole::CommandCenter);
        for (p, v) in visions.iter_mut().enumerate() {
            let (centers, all) = extra.taps.get(p).copied().unwrap_or_default();
            if allied(p, owner.0 as usize) || all || centers && center {
                v.reveal(e.pos, r);
            }
        }
    }
    for &(owner, at, r) in &extra.spots {
        for (_, v) in visions.iter_mut().enumerate().filter(|(p, _)| allied(*p, owner.0 as usize)) {
            v.reveal(at, r);
        }
    }
    let detectors: Vec<(PlayerId, Vec2, Fx)> = entities
        .iter()
        .filter(|e| e.hp > 0 && e.is_complete() && e.inside.is_none())
        .filter_map(|e| {
            let r = extra.sights.get(&e.id).map_or(rules.def(e.def).detection, |s| s.1);
            Some((e.owner?, e.pos, r))
        })
        .filter(|&(_, _, r)| r > Fx::ZERO)
        .collect();
    for e in entities.iter().filter(|e| e.hp > 0 && (rules.def(e.def).stealth || e.scrambled || e.disguise.is_some())) {
        let Some(owner) = e.owner else { continue };
        for &(d, at, r) in &detectors {
            if !allied(d.0 as usize, owner.0 as usize) && at.distance(e.pos) <= r + rules.def(e.def).radius {
                for (p, v) in visions.iter_mut().enumerate() {
                    if allied(p, d.0 as usize) {
                        v.detected.insert(e.id);
                    }
                }
            }
        }
    }
    for (p, v) in visions.iter_mut().enumerate() {
        // Forget remembered buildings whose spot is in view again: if still there, they are
        // re-added below with their current state.
        let (w, h, visible) = (v.w, v.h, &v.visible);
        v.memory.retain(|_, s| !cell_index(w, h, s.pos).is_some_and(|i| visible[i]));
        for e in entities.iter() {
            let Some(owner) = e.owner else { continue };
            // Bases only: a civilian building changes hands, so its holder isn't remembered.
            let d = rules.def(e.def);
            if allied(owner.0 as usize, p) || e.hp <= 0 || !d.is_building() || d.role() == Some(BuildingRole::Civilian)
            {
                continue;
            }
            // One that is hidden isn't seen, so not remembered either.
            if v.is_visible(e.pos) && (!hidden(rules, e, tick) || v.detected.contains(&e.id)) {
                v.memory.insert(e.id, Seen { def: e.def, owner, pos: e.pos });
            }
        }
    }
}

/// Index of the fog cell holding `p` on a `w`×`h` grid, if `p` is on the map.
fn cell_index(w: i32, h: i32, p: Vec2) -> Option<usize> {
    let (x, y) = ((p.x.floor_int() / CELL) as i32, (p.y.floor_int() / CELL) as i32);
    (p.x >= Fx::ZERO && p.y >= Fx::ZERO && x < w && y < h).then(|| (y * w + x) as usize)
}

/// Centre of fog cell `(x, y)`.
fn centre(x: i32, y: i32) -> Vec2 {
    let half = Fx::from_ratio(CELL, 2);
    Vec2::new(Fx::from_int(x as i64 * CELL) + half, Fx::from_int(y as i64 * CELL) + half)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_marks_a_disc_and_explored_persists() {
        let mut v = Vision::new(Fx::from_int(100), Fx::from_int(100));
        v.reveal(Vec2::from_int(50, 50), Fx::from_int(20));
        assert!(v.is_visible(Vec2::from_int(50, 50)));
        assert!(v.is_visible(Vec2::from_int(65, 50)));
        assert!(!v.is_visible(Vec2::from_int(75, 50)), "outside the radius");
        assert!(!v.is_visible(Vec2::from_int(64, 64)), "the corner of the box is outside the disc");
        v.visible.fill(false);
        assert!(!v.is_visible(Vec2::from_int(50, 50)));
        assert!(v.is_explored(Vec2::from_int(50, 50)), "explored stays");
    }

    #[test]
    fn reveal_marks_exactly_the_cells_whose_centre_is_in_range() {
        for (c, r) in [((50, 50), 20), ((3, 97), 31), ((0, 0), 9), ((99, 10), 14), ((41, 63), 1)] {
            let mut v = Vision::new(Fx::from_int(100), Fx::from_int(100));
            let (c, r) = (Vec2::from_int(c.0, c.1), Fx::from_int(r));
            v.reveal(c, r);
            for y in 0..v.h {
                for x in 0..v.w {
                    let d = centre(x, y) - c;
                    let inside =
                        d.x.0 as i128 * d.x.0 as i128 + d.y.0 as i128 * d.y.0 as i128 <= r.0 as i128 * r.0 as i128;
                    assert_eq!(v.visible[(y * v.w + x) as usize], inside, "{c:?} r {r:?} cell ({x}, {y})");
                }
            }
        }
    }
}
