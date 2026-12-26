//! Mines around a building (`Fitting::Mines`), and neutron blasts, which some of them set off.
//!
//! src: Zero Hour's `GenerateMinefieldBehavior` and `MinefieldBehavior`: fields of eight mines, 30
//! of its units in radius, in a ring around the building, edge to edge with it. Whoever walks in one
//! sets a mine off, and the next once five units on. A field left alone for 15 seconds grows back,
//! a mine in half a minute; with its building gone it wears out by a thirtieth a second.

use crate::ability::Mine;
use crate::defs::{Armour, Burst, DamageKind, Fitting, HP_SCALE, Spares, UpgradeId};
use crate::entity::{EntityId, PlayerId};
use crate::fixed::{Fx, Vec2};
use crate::world::{Event, POWER_SOURCE, ShellSource, TICKS_PER_SECOND, Touch, World};

const MINES: i32 = 8;
const RADIUS: Fx = Fx::from_ratio(30, 4);
/// How far on the next mine goes off under the same unit.
const STRIDE: Fx = Fx::from_ratio(5, 4);
/// A field's mines, in ten thousandths of all of them.
const WHOLE: i32 = 10_000;
const ONE: i32 = WHOLE / MINES;
const QUIET_TICKS: u32 = 15 * TICKS_PER_SECOND;
const GROW_TICKS: u32 = 5 * TICKS_PER_SECOND;
const GROWS: i32 = WHOLE / 50;
const WEARS: i32 = WHOLE / 30;
/// What a mine does to whoever sets it off, and to those this near.
const DAMAGE: i32 = 100 * HP_SCALE;
const REACH: Fx = Fx::from_ratio(5, 4);
const NEUTRON: Fx = Fx::from_int(5);

/// Part of the state hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Minefield {
    pub owner: PlayerId,
    /// The building it lies around.
    pub home: EntityId,
    pub at: Vec2,
    pub left: i32,
    /// The upgrade that makes neutron mines of them.
    pub better: UpgradeId,
    /// The tick a mine last went off on.
    pub hit: u32,
    /// Who set one off, and where.
    pub steps: Vec<(EntityId, Vec2)>,
}

impl Minefield {
    /// How many mines are in it.
    pub fn mines(&self) -> i32 {
        self.left / ONE
    }

    /// Where the mines still in it lie.
    pub fn spots(&self) -> impl Iterator<Item = Vec2> + '_ {
        let n = self.mines().max(0) as u32;
        (0..n).map(|k| self.at + round(k, MINES as u32, RADIUS * Fx::from_ratio(if k % 2 == 0 { 7 } else { 4 }, 10)))
    }

    pub(crate) fn clear(&mut self, tick: u32) {
        (self.left, self.hit) = (0, tick);
    }
}

/// The `k`th of `n` points evenly around a circle of radius `r`, near enough: between eight
/// directions along the chord, then out to the circle.
fn round(k: u32, n: u32, r: Fx) -> Vec2 {
    let corner = |k: u32| {
        let half = Fx::from_ratio(70_711, 100_000);
        let (o, z) = (Fx::ONE, Fx::ZERO);
        [(o, z), (half, half), (z, o), (-half, half), (-o, z), (-half, -half), (z, -o), (half, -half)][k as usize % 8]
    };
    let ((ax, ay), (bx, by)) = (corner(k * 8 / n), corner(k * 8 / n + 1));
    let t = Fx::from_ratio((k * 8 % n) as i64, n as i64);
    let p = Vec2::new(ax + (bx - ax) * t, ay + (by - ay) * t);
    p.scale(r / p.length())
}

impl World {
    pub fn minefields(&self) -> &[Minefield] {
        &self.minefields
    }

    /// Building `id` is given what it was fitted with.
    pub(crate) fn fit(&mut self, id: EntityId, player: PlayerId, what: Fitting) {
        let e = self.entities.get_mut(id).unwrap();
        e.fitted = true;
        match what {
            Fitting::Rods { .. } => {}
            Fitting::Netting => e.scrambled = true,
            Fitting::Mines { better } => {
                let (centre, r) = (e.pos, self.rules.def(e.def).radius + RADIUS);
                let around = r * Fx::from_ratio(6_283, 1_000) / (RADIUS * Fx::from_int(2));
                let n = around.floor_int().max(0) as u32 + 1;
                for k in 0..n {
                    let at = centre + round(k, n, r);
                    // Not where a building stands on most of it, nor off the ground.
                    let under = |b: &crate::Entity| {
                        let d = self.rules.def(b.def);
                        !d.is_unit() && b.pos.distance(at) < d.radius + RADIUS / Fx::from_int(3)
                    };
                    let cell = self.nav.cell(at);
                    if !self.map.contains(at) || self.nav.blocked(cell.0, cell.1) || self.entities.iter().any(under) {
                        continue;
                    }
                    let field =
                        Minefield { owner: player, home: id, at, left: WHOLE, better, hit: 0, steps: Vec::new() };
                    self.minefields.push(field);
                }
            }
        }
    }

    /// Mines go off under the enemies in them, and fields grow back or wear out.
    pub(crate) fn step_minefields(&mut self) {
        let tick = self.tick;
        let mut fields = core::mem::take(&mut self.minefields);
        fields.retain_mut(|f| {
            let stands = self.entities.get(f.home).is_some_and(|b| b.hp > 0);
            if !stands && tick.is_multiple_of(TICKS_PER_SECOND) {
                f.left -= WEARS;
            } else if stands && f.left < WHOLE && tick >= f.hit + QUIET_TICKS && tick.is_multiple_of(GROW_TICKS) {
                f.left = (f.left + GROWS).min(WHOLE);
            }
            f.left > 0 || stands && !self.players[f.owner.0 as usize].defeated
        });
        for f in &mut fields {
            if f.left < ONE {
                continue;
            }
            let mut under: Vec<(EntityId, Vec2)> = Vec::new();
            for e in self.entities.iter() {
                let d = self.rules.def(e.def);
                let far = RADIUS + d.radius;
                if (e.pos.x - f.at.x).abs() > far || (e.pos.y - f.at.y).abs() > far {
                    continue;
                }
                // Workers know where to step.
                let worker = d.is_constructor() && d.armour == Armour::Infantry;
                if d.is_unit()
                    && !d.flies()
                    && !worker
                    && self.hostile(f.owner, e.owner)
                    && e.hp > 0
                    && e.inside.is_none()
                    && !self.clearing(e)
                    && e.pos.distance(f.at) <= far
                {
                    under.push((e.id, e.pos));
                }
            }
            for (id, at) in under {
                if f.left < ONE {
                    break;
                }
                match f.steps.iter_mut().find(|s| s.0 == id) {
                    Some(s) if s.1.distance(at) <= STRIDE => continue,
                    Some(s) => s.1 = at,
                    None => f.steps.push((id, at)),
                }
                f.left -= ONE;
                f.hit = tick;
                let neutron = self.has(f.owner, f.better);
                if neutron {
                    self.neutron_blast(POWER_SOURCE, f.owner, at, NEUTRON, true);
                } else {
                    let burst = Burst {
                        damage: DAMAGE,
                        radius: REACH,
                        kind: DamageKind::Mine,
                        outer: None,
                        spares: Spares::Side,
                    };
                    self.burst(POWER_SOURCE, f.owner, None, at, burst, [None, None]);
                }
                let def = self.entities.get(f.home).map_or(self.entities.get(id).unwrap().def, |b| b.def);
                let radius = if neutron { NEUTRON } else { REACH };
                self.events.push(Event::Landed { at, radius, source: ShellSource::Gun { def, deployed: false } });
            }
            f.steps.retain(|s| self.entities.get(s.0).is_some_and(|e| e.hp > 0));
        }
        self.minefields = fields;
    }

    /// Soldiers within `radius` of `at` die, and so do vehicles' crews and whoever is in what stands
    /// there (`Weapon::neutron`); `sparing` those of `owner`'s own side. Aircraft are above it.
    pub(crate) fn neutron_blast(&mut self, shooter: EntityId, owner: PlayerId, at: Vec2, radius: Fx, sparing: bool) {
        let mut dead = Vec::new();
        for e in self.entities.iter() {
            let d = self.rules.def(e.def);
            let near = e.hp > 0 && e.inside.is_none() && !self.aloft(e) && e.pos.distance(at) - d.radius <= radius;
            if !near || e.owner.is_none() || sparing && !self.hostile(owner, e.owner) {
                continue;
            }
            dead.extend(self.occupants(e.id));
            if d.is_unit() && d.armour == Armour::Infantry {
                dead.push(e.id);
            } else if crate::defs::Act::Unman.takes(d) {
                self.touches.push((e.id, Touch::Unman));
            }
        }
        for id in dead {
            let all = self.entities.get(id).unwrap().hp;
            self.shots.push((shooter, owner, id, all, true));
        }
    }

    /// Fields and strewn mines around `at` an enemy of `player` has laid: where each is.
    pub(crate) fn laid(&self, player: PlayerId, at: Vec2, radius: Fx) -> Vec<Vec2> {
        let strewn = |m: &&Mine| self.hostile(player, Some(m.owner)) && m.at.distance(at) <= radius;
        let ring = |f: &&Minefield| f.left >= ONE && self.hostile(player, Some(f.owner)) && f.at.distance(at) <= radius;
        let mut all: Vec<Vec2> = self.mines.iter().filter(strewn).map(|m| m.at).collect();
        all.extend(self.minefields.iter().filter(ring).map(|f| f.at));
        all
    }
}
