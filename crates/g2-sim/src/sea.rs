//! Boats: units that go by water alone (`Def::floats`), and the shore buildings that launch them
//! (`Def::shore`).
//!
//! After Zero Hour, whose boats have a movement of their own (`Surfaces = WATER`) but which lets no
//! player build one. Water is what the map says (`MapDef::water`); boats have a grid of it beside
//! the land's, so nothing about units ashore changes, and bridges don't stand in their way. Land
//! and water units neither push nor steer around each other. Only the AntiOrcCoalition has boats.

use crate::defs::{Def, DefId, Origin, Power, PowerKind, ScienceId};
use crate::entity::PlayerId;
use crate::fixed::{Fx, Vec2};
use crate::map::MapDef;
use crate::nav::Grid;
use crate::world::World;

/// Water of fewer cells than this is a pond, and no use to a boat. Ours.
const POND: usize = 300;
/// How far from the edge of a shore building the water may be. Ours: 48 of Zero Hour's units.
pub const SHORE: Fx = Fx::from_int(12);
/// How far from the water what a torpedo run is called on may lie. Ours.
pub(crate) const REACH: Fx = Fx::from_int(15);
/// A torpedo run sets out at least this far from where it goes. Ours.
const RUN: Fx = Fx::from_int(60);
/// A route of a boat never goes stale: the water stays where it is.
pub(crate) const SEA_KEY: u64 = 1;

/// The cells a boat may be in: under water with all those around them, and not in a pond. `None` on
/// a map without any.
pub(crate) fn chart(map: &MapDef) -> Option<Grid> {
    if !map.water.iter().any(|&w| w) {
        return None;
    }
    let (w, h) = Grid::dims(map.width, map.height);
    let wet = |x: i32, y: i32| {
        x >= 0 && y >= 0 && x < w as i32 && y < h as i32 && map.water.get(y as usize * w + x as usize) == Some(&true)
    };
    let mut closed: Vec<bool> = (0..(w * h) as i32)
        .map(|i| {
            let (x, y) = (i % w as i32, i / w as i32);
            !(-1..=1).all(|dy| (-1..=1).all(|dx| wet(x + dx, y + dy)))
        })
        .collect();
    let all = Grid::new(map.width, map.height, &[], &closed);
    let mut sizes = vec![0; 1];
    for i in 0..closed.len() {
        let a = all.area_of(i) as usize;
        sizes.resize(sizes.len().max(a + 1), 0);
        sizes[a] += 1;
    }
    for (i, c) in closed.iter_mut().enumerate() {
        *c |= sizes[all.area_of(i) as usize] < POND;
    }
    closed.contains(&false).then(|| Grid::new(map.width, map.height, &[], &closed).far_seeing())
}

impl World {
    /// Whether the map has water that boats can use.
    pub fn has_sea(&self) -> bool {
        self.sea.is_some()
    }

    /// The grid `d` finds its way by, and the key of its routes.
    pub(crate) fn grid_of(&self, d: &Def) -> (&Grid, u64) {
        match &self.sea {
            Some(sea) if d.floats => (sea, SEA_KEY),
            _ => (&self.nav, self.nav_key),
        }
    }

    /// The nearest water to `p` that a boat can be in, if there is some within `reach`.
    pub fn water_near(&self, p: Vec2, reach: Fx) -> Option<Vec2> {
        let sea = self.sea.as_ref()?;
        let at = sea.free_point(p);
        (!sea.blocked_at(at) && at.distance(p) <= reach).then_some(at)
    }

    /// Whether a boat can go from the water at `a` to that at `b`.
    pub fn joined(&self, a: Vec2, b: Vec2) -> bool {
        self.sea.as_ref().is_some_and(|s| s.same_area(a, b))
    }

    /// The water a boat at `p` can get to, a point every few cells.
    pub(crate) fn sea_around(&self, p: Vec2) -> impl Iterator<Item = Vec2> + '_ {
        self.sea.iter().flat_map(move |s| s.area_cells(p)).step_by(7)
    }

    /// Where a shore building `d` at `p` puts its boats in the water: `None` if it is too far.
    pub fn slipway(&self, d: &Def, p: Vec2) -> Option<Vec2> {
        self.water_near(p, d.radius + SHORE)
    }

    /// Whether `def` is of no use here: a boat, or what launches them, on a map without water.
    pub fn stranded(&self, def: DefId) -> bool {
        let d = self.rules.def(def);
        (d.floats || d.shore) && self.sea.is_none()
    }

    /// Whether `power` is of no use here: it comes by water, and there is none.
    pub fn runs_dry(&self, power: &Power) -> bool {
        matches!(power.kind, PowerKind::Volley { origin: Origin::Water, .. }) && self.sea.is_none()
    }

    /// Whether `player` can ever buy `science` here (`Rules::science_open`): not one for a power that comes
    /// by water on a map without any.
    pub fn science_open(&self, player: PlayerId, science: ScienceId) -> bool {
        let p = self.player(player);
        let dry = |w: &&Power| w.science == Some(science) && self.runs_dry(w);
        self.rules.science_open(science, p.faction, p.general)
            && !self.rules.support_powers(p.faction, p.general).iter().any(dry)
    }

    /// Where a torpedo run of `player`'s on `at` sets out and where it goes ashore: from the water nearest the
    /// player's start that is far enough off, or else from the furthest.
    pub fn torpedo_run(&self, player: PlayerId, at: Vec2) -> Option<(Vec2, Vec2)> {
        let sea = self.sea.as_ref()?;
        let to = self.water_near(at, REACH)?;
        let home = self.start(player).unwrap_or(at);
        let cells = || sea.area_cells(to);
        let from = cells()
            .filter(|c| c.distance(to) >= RUN)
            .min_by_key(|c| (c.distance(home), c.x, c.y))
            .or_else(|| cells().max_by_key(|c| (c.distance(to), c.x, c.y)))?;
        Some((from, to))
    }
}
