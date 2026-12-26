//! What stands on a building site: the frame the walls hang on, scaffolding round them, a crane,
//! and what the builders left on the slab. It is worked out from the finished building's own
//! outline (`Relief`), so every def's site fits it without anybody drawing one.

use super::kit::{self, FLAT};
use super::tanks::{turn, v};
use super::yard::{G, barrel, crate_, lattice, sheet};
use super::*;

/// How high a building stands over every half metre of its footprint.
pub struct Relief {
    half: f32,
    n: usize,
    h: Vec<f32>,
    /// The top of the slab, and of the whole building.
    pub slab: f32,
    top: f32,
}

const STEP: f32 = 0.5;

impl Relief {
    pub fn new(half: f32) -> Relief {
        let n = (half * 2.0 / STEP).ceil().max(1.0) as usize;
        Relief { half: n as f32 * STEP / 2.0, n, h: vec![0.0; n * n], slab: G, top: 0.0 }
    }

    fn spot(&self, k: usize) -> f32 {
        (k as f32 + 0.5) * STEP - self.half
    }

    /// Takes in a triangle, by the middles of the squares under it.
    fn cover(&mut self, t: [Vec3; 3]) {
        let [a, b, c] = t;
        let area = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
        if area.abs() < 1e-5 {
            return;
        }
        let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
        let first = |v: f32| ((v + self.half) / STEP - 0.5).ceil().max(0.0) as usize;
        let last = |v: f32| (((v + self.half) / STEP - 0.5).floor() + 1.0).clamp(0.0, self.n as f32) as usize;
        for j in first(lo.z)..last(hi.z) {
            for i in first(lo.x)..last(hi.x) {
                let (x, z) = (self.spot(i), self.spot(j));
                let u = ((b.x - x) * (c.z - z) - (c.x - x) * (b.z - z)) / area;
                let w = ((c.x - x) * (a.z - z) - (a.x - x) * (c.z - z)) / area;
                let q = 1.0 - u - w;
                if u >= 0.0 && w >= 0.0 && q >= 0.0 {
                    let y = &mut self.h[j * self.n + i];
                    *y = y.max(a.y * u + b.y * w + c.y * q);
                }
            }
        }
    }

    pub(super) fn of(pieces: &[Piece]) -> Relief {
        let reach = pieces.iter().map(|p| (p.at.abs() + p.size / 2.0).xz().max_element()).fold(1.0, f32::max);
        let mut out = Relief::new(reach);
        out.top = pieces.iter().map(|p| p.at.y + p.size.y / 2.0).fold(0.0, f32::max);
        // Nobody scaffolds a gun or a dish: it is set down whole.
        for s in pieces.iter().filter(|p| p.motion == Motion::Still).map(|p| &p.shape) {
            for t in s.index.as_chunks::<3>().0 {
                out.cover([0, 1, 2].map(|k| s.pos[t[k] as usize]));
            }
        }
        out
    }

    pub fn top(&self) -> f32 {
        self.top
    }

    /// The height at `(x, z)`, nothing outside the footprint.
    fn at(&self, x: f32, z: f32) -> f32 {
        let k = |v: f32| ((v + self.half) / STEP).floor();
        let (i, j) = (k(x), k(z));
        let inside = |v: f32| v >= 0.0 && v < self.n as f32;
        if inside(i) && inside(j) { self.h[j as usize * self.n + i as usize] } else { 0.0 }
    }

    /// The lowest within half a metre of `(x, z)`: what stands there is inside the walls.
    fn low(&self, x: f32, z: f32) -> f32 {
        let d = [-STEP, 0.0, STEP];
        d.iter()
            .flat_map(|&a| d.iter().map(move |&b| (a, b)))
            .map(|(a, b)| self.at(x + a, z + b))
            .fold(f32::MAX, f32::min)
    }

    /// The highest within `r` of `(x, z)`.
    fn high(&self, x: f32, z: f32, r: f32) -> f32 {
        let n = (r / STEP).ceil() as i32;
        let d = (-n..=n).map(|k| k as f32 * STEP);
        d.clone().flat_map(|a| d.clone().map(move |b| (a, b))).map(|(a, b)| self.at(x + a, z + b)).fold(0.0, f32::max)
    }

    /// A spot on the roofs, from two numbers between 0 and 1: where the welders are.
    pub fn work(&self, a: f32, b: f32) -> Vec3 {
        // On what stands, not on what turns.
        let tall: Vec<usize> = (0..self.h.len()).filter(|&k| self.h[k] > WALL).collect();
        let k = if tall.is_empty() {
            self.h.len() / 2
        } else {
            tall[((a * tall.len() as f32) as usize).min(tall.len() - 1)]
        };
        let y = self.h[k];
        Vec3::new(self.spot(k % self.n) + (b - 0.5) * STEP, y, self.spot(k / self.n))
    }

    /// The same building drawn `s` times as big.
    pub fn scaled(&self, s: f32) -> Relief {
        // Sampled anew, so the squares stay half a metre.
        let mut out = Relief { slab: self.slab * s, top: self.top * s, ..Relief::new(self.half * s) };
        for k in 0..out.h.len() {
            out.h[k] = self.at(out.spot(k % out.n) / s, out.spot(k / out.n) / s) * s;
        }
        out
    }
}

/// Lower than this it is a kerb or a crate, not a wall.
const WALL: f32 = 1.7;
/// Lower than this one works from a ladder.
const SCAFFOLDED: f32 = 2.7;

/// What goes up, and later away, together.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Layer {
    /// The building itself.
    Walls,
    Frame,
    Scaffold,
    Crane,
    Yard,
}

/// One mesh of a site's furniture.
pub struct SitePiece {
    pub layer: Layer,
    pub part: Part,
    pub mesh: Mesh,
}

/// What stands round a building of `faction` with `relief` while it goes up.
pub fn site(faction: Option<Faction>, relief: &Relief) -> Vec<SitePiece> {
    let side = Side::of(faction, relief.slab);
    type Shape = fn(&mut Clay, &Side, &Relief);
    let shapes: [(Layer, Shape); 4] =
        [(Layer::Frame, frame), (Layer::Scaffold, scaffold), (Layer::Crane, crane), (Layer::Yard, yard)];
    let mut out = Vec::new();
    for (layer, shape) in shapes {
        let mut c = Clay::new(false);
        c.bevel = 0.0;
        shape(&mut c, &side, relief);
        // Poles and planks stand in the open: no shade to work out, so it is made on the spot.
        let open = vec![235u8; 1 << 17];
        let fin = Finish { scale: 1.0, dusty: 0.3, dust_height: 0.9, grain: 6.0, ..side.finish() };
        let (pieces, _) = c.finish(&fin, Some(&open));
        out.extend(pieces.into_iter().map(|(_, p)| SitePiece {
            layer,
            part: Part {
                prim: crate::models::Prim::Box,
                slot: p.slot,
                at: p.at,
                size: p.size,
                yaw: 0.0,
                motion: p.motion,
            },
            mesh: p.shape.mesh(p.at, p.size),
        }));
    }
    out
}

/// How a side builds.
struct Side {
    faction: Faction,
    /// The top of the slab.
    g: f32,
    /// The frame, the scaffold's poles, its planks, the crane.
    frame: Vec3,
    pole: Vec3,
    plank: Vec3,
    crane: Vec3,
}

impl Side {
    fn of(faction: Option<Faction>, g: f32) -> Side {
        let faction = faction.unwrap_or(Faction::Eu);
        let (frame, pole, plank, crane) = match faction {
            // Red-lead primer and galvanised tube.
            Faction::Eu => (rgb(0.50, 0.20, 0.10), rgb(0.62, 0.64, 0.65), rgb(0.58, 0.45, 0.28), rgb(0.90, 0.62, 0.10)),
            // Black girders, bamboo round them.
            Faction::Apa => (rgb(0.24, 0.25, 0.26), rgb(0.60, 0.50, 0.26), rgb(0.50, 0.40, 0.24), kit::apa::red()),
            // Farm steel painted long ago, and pallets.
            Faction::Aoc => {
                (rgb(0.33, 0.37, 0.24), rgb(0.50, 0.51, 0.49), rgb(0.55, 0.42, 0.26), super::aoc::sunflower())
            }
            // Whatever wood there is.
            Faction::Gla => {
                (rgb(0.38, 0.27, 0.16), rgb(0.42, 0.31, 0.19), rgb(0.47, 0.35, 0.21), rgb(0.38, 0.27, 0.16))
            }
        };
        Side { faction, g, frame, pole, plank, crane }
    }

    fn finish(&self) -> Finish {
        match self.faction {
            Faction::Eu => kit::eu::finish(),
            Faction::Apa => kit::apa::finish(),
            Faction::Gla => kit::gla::finish(),
            Faction::Aoc => super::aoc::finish(),
        }
    }

    /// Timber is never quite upright.
    fn askew(&self, seed: u32) -> Vec3 {
        let k = if self.faction == Faction::Gla { 0.22 } else { 0.0 };
        Vec3::new(scatter(seed) - 0.5, 0.0, scatter(seed ^ 0x77) - 0.5) * k
    }

    fn stuff(&self, c: &mut Clay, tint: Vec3) {
        if self.faction == Faction::Eu {
            c.stuff(Slot::Paint, tint, 0.3);
        } else {
            c.matte(tint);
        }
    }
}

/// How high one storey is.
const STOREY: f32 = 2.2;

/// Columns under the roofs and a beam between any two at each storey.
fn frame(c: &mut Clay, side: &Side, relief: &Relief) {
    let n = (relief.half * 2.0 / 2.5).round().max(2.0) as usize;
    let at = |k: usize| ((k as f32 + 0.5) / n as f32 - 0.5) * relief.half * 2.0;
    let thick = if side.faction == Faction::Gla { 0.2 } else { 0.26 };
    // A hand's breadth under the roof, so that nothing sticks out of the finished building.
    let tall = |x: f32, z: f32| relief.low(x, z) - 0.3;
    if side.faction == Faction::Eu {
        c.stuff(Slot::Paint, side.frame, 0.35)
    } else {
        c.matte(side.frame)
    };
    for j in 0..n {
        for i in 0..n {
            let (x, z) = (at(i), at(j));
            let h = tall(x, z);
            if h < WALL {
                continue;
            }
            c.cuboid(v(x, (side.g + h) / 2.0, z), v(thick, h - side.g, thick));
            // Rods left standing out of the top of the column.
            for (dx, dz) in [(0, 1), (1, 0)] {
                if i + dx >= n || j + dz >= n {
                    continue;
                }
                let (x1, z1) = (at(i + dx), at(j + dz));
                let mid = (0..=4).map(|k| k as f32 / 4.0).map(|t| tall(x + (x1 - x) * t, z + (z1 - z) * t));
                let clear = mid.fold(h, f32::min);
                let mut y = side.g + STOREY;
                while y < clear + STOREY * 0.7 {
                    let beam = y.min(clear);
                    if beam < WALL {
                        break;
                    }
                    let size = v((x1 - x).abs().max(thick * 0.7), thick * 0.9, (z1 - z).abs().max(thick * 0.7));
                    c.cuboid(v((x + x1) / 2.0, beam, (z + z1) / 2.0), size);
                    if (i * 3 + j * 5 + dx) % 4 == 0 && beam > WALL + 0.6 {
                        c.rod(v(x, (beam - STOREY).max(side.g), z), v(x1, beam, z1), 0.055, 4);
                    }
                    y += STOREY;
                }
            }
        }
    }
}

/// Poles, ledgers and plank walks along every wall that is worth one.
fn scaffold(c: &mut Clay, side: &Side, relief: &Relief) {
    let bay = 2.0;
    let n = (relief.half * 2.0 / bay).round().max(1.0) as i32;
    let bay = relief.half * 2.0 / n as f32;
    // A bay is built on if a good part of it is, and as high as the most of that.
    let tall = |i: i32, j: i32| -> Option<f32> {
        if !(0..n).contains(&i) || !(0..n).contains(&j) {
            return None;
        }
        let m = (bay / STEP).round().max(1.0) as i32;
        let at = |i: i32, a: i32| (i as f32 + (a as f32 + 0.5) / m as f32) * bay - relief.half;
        let mut h: Vec<f32> =
            (0..m * m).map(|k| relief.at(at(i, k % m), at(j, k / m))).filter(|&h| h > SCAFFOLDED).collect();
        h.sort_by(f32::total_cmp);
        (h.len() as i32 * 4 > m * m).then(|| h[h.len() * 3 / 4])
    };
    let mut poles = std::collections::BTreeSet::new();
    for j in 0..n {
        for i in 0..n {
            let Some(h) = tall(i, j) else { continue };
            for (k, (di, dj)) in [(0, 1), (1, 0), (0, -1), (-1, 0)].into_iter().enumerate() {
                if tall(i + di, j + dj).is_some() {
                    continue;
                }
                let seed = (i * 31 + j * 17 + k as i32 * 7) as u32;
                // Nobody scaffolds every last corner.
                if scatter(seed ^ 0x3a) < 0.2 {
                    continue;
                }
                let out = v(di as f32, 0.0, dj as f32);
                let along = v(dj as f32, 0.0, -di as f32);
                let mid = v((i as f32 + 0.5) * bay - relief.half, 0.0, (j as f32 + 0.5) * bay - relief.half);
                // Where in the bay the wall really is.
                let wall = (0..8)
                    .map(|a| bay * (0.5 - a as f32 / 8.0))
                    .find(|&d| {
                        [-0.3, 0.0, 0.3].iter().any(|&s| {
                            let p = mid + out * d + along * s * bay;
                            relief.at(p.x, p.z) > SCAFFOLDED
                        })
                    })
                    .unwrap_or(0.0);
                bay_of(c, side, mid + out * (wall + 0.3), out, along * bay / 2.0, h, seed, &mut poles);
            }
        }
    }
}

/// One bay of scaffold: its middle at the wall's foot, which way is away from the wall, and half
/// its length.
#[allow(clippy::too_many_arguments)]
fn bay_of(
    c: &mut Clay,
    side: &Side,
    at: Vec3,
    out: Vec3,
    half: Vec3,
    h: f32,
    seed: u32,
    poles: &mut std::collections::BTreeSet<[i32; 2]>,
) {
    let deep = 0.85;
    let top = h + 0.7;
    let r = if side.faction == Faction::Eu { 0.05 } else { 0.065 };
    side.stuff(c, side.pole);
    for (s, d) in [(-1.0, 0.0), (1.0, 0.0), (-1.0, deep), (1.0, deep)] {
        let foot = at + half * s + out * d;
        let key = [foot.x, foot.z].map(|v| (v * 2.5).round() as i32);
        if !poles.insert(key) {
            continue;
        }
        let lean = side.askew(key[0] as u32 ^ (key[1] as u32).rotate_left(9));
        let over = if side.faction == Faction::Eu { 0.0 } else { scatter(seed ^ d.to_bits()) * 0.9 };
        c.rod(foot.with_y(0.05), foot.with_y(top + over) + lean, r, 5);
        c.cuboid(foot.with_y(side.g), v(0.24, 0.06, 0.24));
    }
    let long = half * 2.0 + half.normalize() * 0.16;
    let mut y = side.g + 1.75;
    let mut level = 0;
    while y < top - 0.2 {
        side.stuff(c, side.pole);
        for (d, up) in [(0.0, -0.06), (deep, -0.06), (deep, 0.55)] {
            if y + up < top {
                let from = at - half + out * d;
                c.rod(from.with_y(y + up), (from + half * 2.0).with_y(y + up), r * 0.8, 4);
            }
        }
        for s in [-1.0, 1.0] {
            let from = at + half * s;
            c.rod(from.with_y(y - 0.06), (from + out * deep).with_y(y - 0.06), r * 0.8, 4);
        }
        if (seed + level).is_multiple_of(2) {
            let (a, b) = (at - half + out * deep, at + half + out * deep);
            let (a, b) = if level % 2 == 0 { (a, b) } else { (b, a) };
            c.rod(a.with_y(y - 1.75), b.with_y(y), r * 0.7, 4);
        }
        // Three planks side by side, one often missing, no two the same colour.
        for k in 0..3u32 {
            let own = seed ^ (level * 5 + k * 3) << 4;
            if scatter(own) < 0.14 {
                continue;
            }
            c.matte(side.plank * (0.75 + 0.5 * scatter(own ^ 0x55)));
            let mid = at + out * deep * (k as f32 + 0.5) / 3.0 + half.normalize() * (scatter(own ^ 9) - 0.5) * 0.2;
            c.cuboid(mid.with_y(y), long.abs() + out.abs() * (deep / 3.0 - 0.03) + Vec3::Y * 0.06);
        }
        if seed.is_multiple_of(5) {
            // A ladder up to the next walk.
            c.matte(side.plank * 0.8);
            let foot = at + out * (deep + 0.28);
            let head = at + out * (deep - 0.05);
            let side_ = half.normalize() * 0.2;
            for s in [-1.0, 1.0] {
                c.rod((foot + side_ * s).with_y(y - 1.75), (head + side_ * s).with_y(y + 0.4), 0.035, 4);
            }
            for k in 1..5 {
                let p = foot.with_y(y - 1.75).lerp(head.with_y(y + 0.4), k as f32 / 5.0);
                c.rod(p - side_, p + side_, 0.025, 4);
            }
        }
        y += 1.75;
        level += 1;
    }
    // A sheet of the owner's colour hung on some bays.
    if seed % 6 == 1 && top > 3.2 {
        let p = |s: f32, y: f32| (at + half * 0.94 * s + out * (deep + 0.09)).with_y(y);
        let (lo, hi) = (top - 1.9, top - 0.15);
        let sag = out * 0.12;
        c.team();
        let cloth = [p(-1.0, lo) + sag, p(-1.0, hi), p(1.0, hi), p(1.0, lo) + sag];
        c.loft(&cloth.map(|q| q - out * 0.03), &cloth);
    }
}

/// The corner of the slab with the most room, out by `share` of the footprint.
fn corner(relief: &Relief, share: f32) -> Vec3 {
    let w = relief.half * share;
    [(1.0, -1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, z)| v(x * w, 0.0, z * w))
        .into_iter()
        .min_by(|a, b| relief.high(a.x, a.z, 0.6).total_cmp(&relief.high(b.x, b.z, 0.6)))
        .expect("four corners")
}

/// How high the crane of a site stands.
#[cfg(test)]
fn crane_top(relief: &Relief) -> f32 {
    relief.top() + 5.5
}

fn crane(c: &mut Clay, side: &Side, relief: &Relief) {
    if relief.half < 3.2 || relief.top() < 2.6 {
        return;
    }
    let foot = corner(relief, 0.9);
    // The jib points at the middle of the site and swings to either side of it.
    let slew = Motion::Slew { pivot: foot, swing: 0.55, rate: 0.35 };
    let yaw = (-foot.x).atan2(-foot.z);
    let roof = relief.top();
    if side.faction == Faction::Gla {
        // A mast on a cross of beams, a boom on a rope, a bucket.
        let h = roof + 1.4;
        c.matte(side.crane);
        for a in [0.0, PI / 2.0] {
            c.set(foot, turn(yaw + a, 0.0, 0.0), |c| c.cuboid(v(0.0, side.g, 0.0), v(0.24, 0.24, 2.0)));
        }
        c.rod(foot, foot.with_y(h), 0.13, 7);
        for a in 0..4 {
            let d = turn(yaw + PI / 4.0 + a as f32 * PI / 2.0, 0.0, 0.0) * Vec3::Z;
            c.rod(foot + d * 1.1 + Vec3::Y * side.g, foot.with_y(2.4), 0.07, 5);
        }
        c.moving(slew);
        c.set(foot, turn(yaw, 0.0, 0.0), |c| {
            let l = (relief.half * 0.9).min(6.0);
            let tip = v(0.0, h + 1.5, l);
            c.matte(side.crane * 1.1).rod(v(0.0, h * 0.62, 0.1), tip, 0.1, 6);
            c.matte(rgb(0.55, 0.47, 0.33));
            c.rod(v(0.0, h, 0.0), tip, 0.03, 4);
            c.rod(tip, v(0.0, roof * 0.6 + 1.0, l), 0.03, 4);
            c.metal(rgb(0.4, 0.38, 0.35));
            c.turned(v(0.0, roof * 0.6 + 0.4, l), Vec3::Y, &[(0.0, 0.26), (0.55, 0.36), (0.6, 0.36)], 9);
        });
        c.moving(Motion::Still);
        return;
    }
    if side.faction == Faction::Aoc {
        return auger(c, side, relief, foot, yaw);
    }
    let h = roof + 2.4;
    let steel = side.crane;
    c.stuff(Slot::Concrete, Vec3::splat(0.9), 0.0).cuboid(foot + Vec3::Y * 0.35, v(2.0, 0.7, 2.0));
    girder(c, foot, h, 0.95, steel);
    c.moving(slew);
    c.set(foot.with_y(h), turn(yaw, 0.0, 0.0), |c| {
        let l = (relief.half * 1.55).min(15.0);
        // The turntable, the cab beside it and the head the ties hang from.
        kit::gunmetal(c).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.7), (0.3, 0.7), (0.32, 0.6)], 12);
        c.paint(rgb(0.78, 0.79, 0.77)).cuboid(v(0.85, 0.1, 0.55), v(0.8, 1.1, 1.0));
        kit::glass(c).cuboid(v(0.85, 0.2, 1.0), v(0.7, 0.62, 0.16));
        let head = v(0.0, 2.7, 0.0);
        c.paint(steel);
        for (x, z) in [(-0.4, -0.4), (0.4, -0.4), (0.4, 0.4), (-0.4, 0.4)] {
            c.rod(v(x, 0.3, z), head, 0.06, 5);
        }
        // Jib and counter-jib: a triangle of tubes, braced.
        for (from, to) in [(0.4, l), (-0.4, -l * 0.36)] {
            c.paint(steel);
            let n = ((to - from).abs() / 0.85).round().max(1.0) as usize;
            let chord = |x: f32, y: f32, t: f32| v(x, y, from + (to - from) * t);
            for (x, y) in [(-0.34, 0.4), (0.34, 0.4), (0.0, 0.98)] {
                c.rod(chord(x, y, 0.0), chord(x, y, 1.0), 0.05, 4);
            }
            for k in 0..n {
                let (a, m, b) = (k as f32 / n as f32, (k as f32 + 0.5) / n as f32, (k as f32 + 1.0) / n as f32);
                for x in [-0.34, 0.34] {
                    c.rod(chord(x, 0.4, a), chord(0.0, 0.98, m), 0.032, 4);
                    c.rod(chord(0.0, 0.98, m), chord(x, 0.4, b), 0.032, 4);
                }
                c.rod(chord(-0.34, 0.4, b), chord(0.34, 0.4, b), 0.032, 4);
            }
            c.metal(rgb(0.2, 0.2, 0.2)).rod(head, chord(0.0, 0.98, 0.72), 0.03, 4);
        }
        c.stuff(Slot::Concrete, Vec3::splat(0.85), 0.0);
        for k in 0..3 {
            c.cuboid(v(0.0, 0.15, -l * 0.36 + 0.35 + k as f32 * 0.42), v(0.95, 1.15, 0.36));
        }
        c.team().cuboid(v(0.0, 0.7, -l * 0.2), v(0.06, 0.62, l * 0.16));
        // The trolley, its ropes and a bundle of beams.
        let z = l * 0.68;
        let load = 1.6 - h + roof;
        kit::gunmetal(c).cuboid(v(0.0, 0.28, z), v(0.6, 0.2, 0.6));
        for x in [-0.14, 0.14] {
            c.rod(v(x, 0.2, z), v(x, load + 1.0, z), 0.025, 4);
        }
        c.paint(steel).cuboid(v(0.0, load + 0.9, z), v(0.34, 0.42, 0.22));
        c.metal(rgb(0.2, 0.2, 0.2));
        for d in [-0.8, 0.8] {
            c.rod(v(0.0, load + 0.7, z), v(d, load + 0.1, z), 0.02, 4);
        }
        for (y, z1) in [(0.0, -0.16), (0.0, 0.16), (0.2, 0.0)] {
            c.stuff(Slot::Paint, side.frame, 0.3).cuboid(v(0.0, load + y, z + z1), v(2.6, 0.17, 0.26));
        }
        c.glow().cuboid(v(0.0, 2.8, 0.0), v(0.16, 0.16, 0.16));
        c.glow().cuboid(v(0.0, 1.1, l), v(0.14, 0.14, 0.14));
    });
    c.moving(Motion::Still);
}

/// The AntiOrcCoalition's crane is what lifts its grain: an auger on a cart, its tube up over the
/// roof, with a tractor's engine on it to drive the screw.
fn auger(c: &mut Clay, side: &Side, relief: &Relief, foot: Vec3, yaw: f32) {
    let top = relief.top() + 2.2;
    c.moving(Motion::Slew { pivot: foot, swing: 0.4, rate: 0.25 });
    c.set(foot, turn(yaw, 0.0, 0.0), |c| {
        let far = (relief.half * 0.95).clamp(2.5, 7.0);
        let (low, high) = (v(0.0, side.g + 0.55, -1.5), v(0.0, top, far));
        let along = (high - low).normalize();
        let at = |t: f32| low.lerp(high, t);
        // The tube, banded where its lengths are bolted together, and struts that keep it straight.
        c.metal(rgb(0.60, 0.61, 0.60)).rod(low, high, 0.24, 14);
        c.paint(side.crane);
        for k in 1..5 {
            c.turned(
                at(k as f32 / 5.0) - along * 0.09,
                along,
                &[(0.0, 0.24), (0.0, 0.31), (0.18, 0.31), (0.18, 0.24)],
                14,
            );
        }
        let ridge = at(0.55) + Vec3::Y * 1.0;
        c.metal(rgb(0.25, 0.25, 0.25));
        c.rod(at(0.55), ridge, 0.06, 6);
        c.rod(at(0.12), ridge, 0.028, 4);
        c.rod(ridge, at(0.96), 0.028, 4);
        // The hopper it digs into and the spout at the other end, with a sack to keep the dust down.
        c.paint(side.crane);
        let hopper = v(0.0, side.g, -1.6);
        c.turned(hopper, Vec3::Y, &[(0.0, 0.5), (0.7, 0.95), (0.74, 0.95), (0.7, 0.88), (0.3, 0.6)], 4);
        c.matte(rgb(0.62, 0.51, 0.33)).turned(hopper + Vec3::Y * 0.4, Vec3::Y, &[(0.0, 0.7), (0.3, 0.1)], 9);
        c.paint(side.crane).turned(high + Vec3::Y * 0.2, -Vec3::Y, &[(0.0, 0.34), (0.6, 0.3), (0.9, 0.22)], 12);
        c.team().turned(high - Vec3::Y * 0.65, -Vec3::Y, &[(0.0, 0.24), (0.5, 0.3), (0.95, 0.2)], 10);
        // The cart: two legs to an axle, and tyres off something older.
        let axle = v(0.0, side.g + 0.55, 0.9);
        c.paint(side.crane * 0.85);
        for s in [-1.0f32, 1.0] {
            c.rod(at(0.5) + Vec3::X * 0.2 * s, axle + Vec3::X * 0.95 * s, 0.08, 7);
            c.rod(at(0.1) + Vec3::X * 0.15 * s, axle + Vec3::X * 0.95 * s, 0.06, 6);
        }
        c.rod(axle - Vec3::X * 1.1, axle + Vec3::X * 1.1, 0.08, 8);
        for s in [-1.0f32, 1.0] {
            let hub = axle + Vec3::X * 1.05 * s;
            c.matte(rgb(0.07, 0.07, 0.07));
            c.turned(
                hub - Vec3::X * 0.15,
                Vec3::X,
                &[(0.0, 0.25), (0.0, 0.48), (0.06, 0.55), (0.24, 0.55), (0.3, 0.48), (0.3, 0.25)],
                18,
            );
            c.paint(side.crane).turned(
                hub - Vec3::X * 0.12,
                Vec3::X,
                &[(0.0, 0.0), (0.0, 0.27), (0.24, 0.27), (0.24, 0.0)],
                12,
            );
        }
        // The engine sits on the low end.
        let engine = at(0.17) + Vec3::Y * 0.55;
        c.paint(side.frame).cuboid(engine, v(0.5, 0.45, 0.7));
        c.metal(rgb(0.2, 0.2, 0.2)).rod(engine + v(0.15, 0.2, -0.2), engine + v(0.15, 0.85, -0.2), 0.05, 7);
    });
    c.moving(Motion::Still);
}

/// A sign on two posts: whose site it is, and who may not come in.
fn warning(c: &mut Clay, side: &Side) {
    c.matte(side.plank * 0.8);
    for x in [-0.62, 0.62] {
        c.cuboid(v(x, 0.85, 0.0), v(0.1, 1.7, 0.1));
    }
    for k in 0..4u32 {
        c.matte(side.plank * (0.95 + 0.3 * scatter(k ^ 0x5b)));
        c.cuboid(v(0.0, 0.75 + k as f32 * 0.3, 0.07), v(1.5 + 0.12 * scatter(k), 0.28, 0.05));
    }
    c.set(v(0.0, 1.2, 0.1), turn(0.0, PI / 2.0, 0.0), |c| {
        c.team();
        super::aoc::orc(c, 1.05, side.plank * 0.9);
    });
}

/// A square mast of tubes, `w` wide, `tint`.
fn girder(c: &mut Clay, at: Vec3, h: f32, w: f32, tint: Vec3) {
    let corner = |k: usize, y: f32| {
        let (x, z) = [(-w, -w), (w, -w), (w, w), (-w, w)][k % 4];
        at + v(x / 2.0, y, z / 2.0)
    };
    c.paint(tint);
    let n = (h / 1.05).round().max(1.0) as usize;
    for k in 0..4 {
        c.rod(corner(k, 0.5), corner(k, h), 0.07, 5);
        for b in 0..n {
            let (y0, y1) = (0.5 + (h - 0.5) * b as f32 / n as f32, 0.5 + (h - 0.5) * (b + 1) as f32 / n as f32);
            c.rod(corner(k, y1), corner(k + 1, y1), 0.04, 4);
            let (p, q) = if (b + k) % 2 == 0 { (k, k + 1) } else { (k + 1, k) };
            c.rod(corner(p, y0), corner(q, y1), 0.036, 4);
        }
    }
}

/// Stacks, drums and lamps on what is left free of the slab.
fn yard(c: &mut Clay, side: &Side, relief: &Relief) {
    let mut taken: Vec<Vec3> = vec![corner(relief, 0.9)];
    let mut kind = 0;
    for k in 0..24u32 {
        let a = (k as f32 + 0.35 * scatter(k ^ 0x91)) * TAU / 24.0 * 7.0;
        let square = 1.0 / a.sin().abs().max(a.cos().abs());
        let at = v(a.sin(), 0.0, a.cos()) * relief.half * 0.8 * square.min(1.2);
        let clear = relief.high(at.x, at.z, 0.9) < 0.75 && relief.at(at.x, at.z) > 0.05;
        if !clear || taken.iter().any(|t| t.distance(at) < 2.6) || kind > 7 {
            continue;
        }
        taken.push(at);
        let yaw = (scatter(k) - 0.5) * 0.7 + if at.x.abs() > at.z.abs() { 0.0 } else { PI / 2.0 };
        c.set(at + Vec3::Y * side.g, turn(yaw, 0.0, 0.0), |c| match (kind, side.faction) {
            // Planks across two bearers.
            (0 | 5, _) => {
                for z in [-0.6, 0.6] {
                    c.matte(side.plank * 0.7).cuboid(v(0.0, 0.06, z), v(1.0, 0.12, 0.12));
                }
                for n in 0..12u32 {
                    c.matte(side.plank * (0.75 + 0.5 * scatter(n + k)));
                    let (x, y) = ((n % 4) as f32 * 0.25 - 0.38, (n / 4) as f32 * 0.1);
                    c.cuboid(v(x, 0.17 + y, (scatter(n ^ k) - 0.5) * 0.2), v(0.23, 0.085, 2.1));
                }
            }
            // A pallet of bricks or sacks of cement.
            (1 | 6, _) => {
                c.matte(side.plank * 0.7).cuboid(v(0.0, 0.07, 0.0), v(1.1, 0.12, 1.1));
                for n in 0..18u32 {
                    let (x, z, y) = ((n % 3) as f32 - 1.0, (n / 3 % 2) as f32 - 0.5, (n / 6) as f32);
                    let brick =
                        if side.faction == Faction::Gla { rgb(0.56, 0.42, 0.27) } else { rgb(0.62, 0.61, 0.57) };
                    c.matte(brick * (0.85 + 0.25 * scatter(n ^ k)));
                    c.cuboid(v(x * 0.34, 0.25 + y * 0.22, z * 0.5), v(0.32, 0.2, 0.47));
                }
            }
            (2, Faction::Aoc) => warning(c, side),
            // Tyres for the cart, or to stand on.
            (4, Faction::Aoc) => {
                for (x, z, y) in [(-0.35, 0.0, 0.0), (0.7, 0.35, 0.0), (-0.3, 0.05, 0.32), (-0.38, -0.02, 0.64)] {
                    c.matte(rgb(0.08, 0.08, 0.08) * (1.0 + 0.4 * y));
                    c.turned(
                        v(x, y, z),
                        Vec3::Y,
                        &[(0.0, 0.28), (0.0, 0.5), (0.06, 0.56), (0.24, 0.56), (0.3, 0.5), (0.3, 0.28), (0.0, 0.28)],
                        16,
                    );
                }
            }
            (2, Faction::Gla) => crate_(c, Vec3::ZERO, 0.0, 1.0, side.plank * 1.1),
            // Girders waiting to go up.
            (2, _) => {
                for n in 0..5u32 {
                    c.stuff(Slot::Paint, side.frame, 0.35);
                    let (x, y) = if n < 3 { (n as f32 * 0.34 - 0.34, 0.12) } else { (n as f32 * 0.34 - 1.19, 0.36) };
                    c.cuboid(v(x, y, 0.0), v(0.28, 0.05, 2.4));
                    c.cuboid(v(x, y + 0.1, 0.0), v(0.07, 0.16, 2.4));
                    c.cuboid(v(x, y + 0.2, 0.0), v(0.28, 0.05, 2.4));
                }
            }
            (3, _) => {
                // `barrel` stands on the slab itself.
                c.set(v(0.0, -G, 0.0), FLAT, |c| {
                    barrel(c, -0.4, 0.1, side.crane * 0.8);
                    barrel(c, 0.4, -0.15, rgb(0.24, 0.34, 0.42));
                    barrel(c, 0.05, 0.65, rgb(0.42, 0.4, 0.36));
                });
            }
            // Pipes, wedged.
            (4, _) => {
                for (x, y) in [(-0.44, 0.2), (0.0, 0.2), (0.44, 0.2), (-0.22, 0.58), (0.22, 0.58)] {
                    c.stuff(Slot::Paint, rgb(0.52, 0.53, 0.52), 0.3);
                    c.turned(
                        v(x, y, -1.1),
                        Vec3::Z,
                        &[(0.0, 0.15), (0.0, 0.2), (2.2, 0.2), (2.2, 0.15), (0.0, 0.15)],
                        9,
                    );
                }
            }
            // A heap of sand under a bit of tarpaulin.
            _ => {
                c.matte(rgb(0.62, 0.51, 0.33));
                c.turned(Vec3::ZERO, Vec3::Y, &[(0.0, 1.0), (0.3, 0.7), (0.62, 0.2), (0.66, 0.0)], 11);
                c.team();
                sheet(c, [v(-0.1, 0.72, -0.3), v(-0.95, 0.1, -0.5), v(-0.85, 0.12, 0.55), v(0.0, 0.7, 0.35)], 0.03);
            }
        });
        kind += 1;
    }
    // A lamp on a mast at two corners of a big site.
    if relief.half < 5.0 || side.faction == Faction::Gla {
        return;
    }
    for s in [-1.0f32, 1.0] {
        let at = v(s, 0.0, s) * relief.half * 0.86;
        if relief.high(at.x, at.z, 0.6) > 1.0 || taken.iter().any(|t| t.distance(at) < 1.2) {
            continue;
        }
        lattice(c, at, 0.5, 0.36, 4.4, 5);
        c.set(at.with_y(4.5), turn((-at.x).atan2(-at.z), 0.0, 0.0), |c| {
            for x in [-0.42, 0.42] {
                kit::gunmetal(c).cuboid(v(x, 0.1, 0.0), v(0.62, 0.42, 0.24));
                c.glow().cuboid(v(x, 0.08, 0.12), v(0.5, 0.3, 0.06));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every building has a site that fits it: the frame ends under its roofs, and nothing but
    /// the crane reaches far off its slab. None costs more triangles than a big building does.
    #[test]
    fn every_building_has_a_site_that_fits() {
        for def in g2_rules::rules().defs.iter().filter(|d| d.is_building()) {
            let Some(model) = model_of(def.name) else { continue };
            let own: Vec<Piece> = cast(model as usize, false).into_iter().map(|(_, p)| p).collect();
            let relief = Relief::of(&own).scaled(def.radius.to_f32() / radius(model));
            assert!(relief.top() > 0.5, "{} is flat", def.name);
            let pieces = site(def.faction, &relief);
            // What is lower than a ladder's reach, a turret's foot or a booby trap, needs nothing.
            let low = relief.h.iter().all(|&h| h < SCAFFOLDED);
            assert!(!pieces.is_empty() || low, "{} goes up out of nothing", def.name);
            for p in &pieces {
                let top = p.part.at.y + p.part.size.y / 2.0;
                let out = (p.part.at.abs() + p.part.size / 2.0).xz().max_element();
                match p.layer {
                    Layer::Frame => assert!(top <= relief.top(), "{}: its frame shows, {top}", def.name),
                    Layer::Crane => assert!(top <= crane_top(&relief), "{}: {top}", def.name),
                    _ => assert!(out < relief.half + 2.2, "{}: {:?} is {out} out", def.name, p.layer),
                }
            }
            let triangles: usize = pieces.iter().filter_map(|p| p.mesh.indices()).map(|i| i.len() / 3).sum();
            assert!(triangles < 60_000, "{}: {triangles} triangles", def.name);
        }
    }

    #[test]
    fn a_relief_is_as_high_as_what_stands_there() {
        let mut r = Relief::new(4.0);
        for t in [
            [v(0.0, 4.0, -1.0), v(2.0, 4.0, -1.0), v(2.0, 4.0, 1.0)],
            [v(0.0, 4.0, -1.0), v(2.0, 4.0, 1.0), v(0.0, 4.0, 1.0)],
        ] {
            r.cover(t);
        }
        r.cover([v(-3.0, 3.0, -3.0), v(-1.0, 3.0, -3.0), v(-3.0, 3.0, 3.0)]);
        assert_eq!((r.at(1.0, 0.2), r.at(-2.7, -2.2), r.at(3.5, 3.5)), (4.0, 3.0, 0.0));
    }
}
