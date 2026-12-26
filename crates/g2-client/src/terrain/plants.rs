//! Trees, bushes, reeds, grass and boulders. A crown is a handful of dark, uneven clumps under
//! a coat of loose leaves whose normals point out of the clump, so that it is lit as one soft
//! mass with a ragged, leafy edge. Each shape is one vertex-coloured mesh in a few variants.
//!
//! Imported maps name the species of every tree they plant; `Prop::of_template` gives each the
//! nearest of ours, as tall and as broad as the original's (`plants.txt`). On our own map a
//! full-grown tree stands about 5-7 units.

use std::f32::consts::{PI, TAU};

use bevy::math::Affine3A;
use bevy::prelude::*;

use super::hash;
use super::shapes::{Prims, Shape, at, lin};

/// What grows or lies on the map, and whether snow lies on it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Prop {
    pub kind: Kind,
    pub snow: bool,
    /// How much taller it is for its breadth than its shape is.
    pub stretch: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) enum Kind {
    Acacia,
    Broadleaf,
    Autumn,
    Blossom,
    Birch,
    Willow,
    Conifer,
    Bamboo,
    Palm,
    Stump,
    Bush,
    Rock,
}

impl Kind {
    /// How many shapes of it there are.
    pub fn variants(self) -> u32 {
        match self {
            Kind::Stump => 2,
            Kind::Willow | Kind::Bamboo | Kind::Blossom | Kind::Birch => 4,
            Kind::Bush | Kind::Rock | Kind::Palm => 6,
            Kind::Acacia | Kind::Broadleaf | Kind::Autumn | Kind::Conifer => 6,
        }
    }

    /// How far from its middle (per unit of scale) clutter keeps: past a bush's leaves, or
    /// clear of a tree's trunk and the low ends of a palm's fronds.
    pub fn clearance(self) -> f32 {
        match self {
            Kind::Bush => 1.8,
            Kind::Palm | Kind::Conifer | Kind::Willow => 2.0,
            Kind::Rock => 2.4,
            _ => 1.5,
        }
    }

    /// How tall its shapes are and how far they spread to a side, on average.
    fn size(self) -> Vec2 {
        let (tall, wide) = match self {
            Kind::Acacia => (5.73, 3.51),
            Kind::Broadleaf => (5.26, 2.36),
            Kind::Autumn => (5.28, 2.32),
            Kind::Blossom => (5.13, 2.36),
            Kind::Birch => (6.01, 1.39),
            Kind::Willow => (5.78, 2.57),
            Kind::Conifer => (6.32, 2.07),
            Kind::Bamboo => (5.88, 1.82),
            Kind::Palm => (7.84, 2.73),
            Kind::Stump => (0.56, 0.79),
            Kind::Bush => (1.34, 1.22),
            Kind::Rock => (1.56, 2.03),
        };
        Vec2::new(tall, wide)
    }

    /// How far it reaches; a building this near hides it.
    pub fn reach(self) -> f32 {
        match self {
            Kind::Acacia | Kind::Palm => 4.5,
            Kind::Broadleaf | Kind::Autumn | Kind::Blossom | Kind::Willow => 3.4,
            Kind::Birch | Kind::Conifer | Kind::Rock => 2.4,
            Kind::Bamboo => 2.2,
            Kind::Bush => 1.8,
            Kind::Stump => 0.8,
        }
    }
}

impl Prop {
    pub const fn new(kind: Kind) -> Prop {
        Prop { kind, snow: false, stretch: 1.0 }
    }

    /// What stands for a retail map object, by template name (lower case), and its scale: as
    /// broad and, within what its shape bears, as tall as the original's.
    pub fn of_template(t: &str) -> Option<(Prop, f32)> {
        let has = |keys: &[&str]| keys.iter().any(|k| t.contains(k));
        let tree = t.starts_with("tree") || t.starts_with("cinetree") || t == "generictree";
        let (kind, size) = if tree {
            if has(&["stump"]) {
                (Kind::Stump, 1.0)
            } else if has(&["palm"]) {
                (Kind::Palm, if has(&["short"]) { 0.75 } else { 1.0 })
            } else if has(&["pine", "fir", "spruce", "cypress"]) {
                (Kind::Conifer, 1.0)
            } else if has(&["fall"]) {
                (Kind::Autumn, 1.0)
            } else if has(&["cherry"]) {
                (Kind::Blossom, 0.85)
            } else if has(&["birch"]) {
                (Kind::Birch, 1.0)
            } else if has(&["willow"]) {
                (Kind::Willow, 1.0)
            } else if has(&["bamboo"]) {
                (Kind::Bamboo, 1.0)
            } else if has(&["orange", "bonsai"]) {
                (Kind::Broadleaf, 0.7)
            } else {
                (Kind::Broadleaf, 1.0)
            }
        } else if t.starts_with("bush") || t.starts_with("desertshrub") || t.starts_with("hedge") {
            (Kind::Bush, 1.0)
        } else if t.starts_with("rock") {
            (
                Kind::Rock,
                if has(&["large"]) {
                    1.4
                } else if has(&["small"]) {
                    0.6
                } else {
                    0.9
                },
            )
        } else {
            return None;
        };
        let snow = t.contains("snow");
        let Some(original) = original_size(t) else { return Some((Prop { kind, snow, stretch: 1.0 }, size)) };
        let by = original / kind.size();
        // A shape keeps its look only if it isn't drawn out too far; past that it grows or shrinks
        // whole, halfway between the two.
        let stretch = (by.x / by.y).clamp(0.6, 1.7);
        let scale = (by.x / stretch * by.y).sqrt();
        Some((Prop { kind, snow, stretch }, scale))
    }

    pub fn mesh(self, prims: &Prims, variant: u32) -> Mesh {
        let mut g =
            Grower { s: Shape::default(), prims, snow: self.snow, seed: variant * 7919 + self.kind as u32 * 131 };
        match self.kind {
            Kind::Acacia => g.acacia(),
            Kind::Broadleaf => g.broadleaf(&GREEN),
            Kind::Autumn => g.broadleaf(&AUTUMN[variant as usize % AUTUMN.len()]),
            Kind::Blossom => g.broadleaf(&PINK),
            Kind::Birch => g.birch(),
            Kind::Willow => g.willow(),
            Kind::Conifer => g.conifer(),
            Kind::Bamboo => g.bamboo(),
            Kind::Palm => g.palm(),
            Kind::Stump => g.stump(),
            Kind::Bush => g.bush(variant),
            Kind::Rock => g.rocks(),
        }
        g.s.mesh()
    }
}

/// How tall one of the original's plants or rocks is and how far it spreads to a side, in world
/// units.
fn original_size(template: &str) -> Option<Vec2> {
    let lines = include_str!("plants.txt").lines().filter(|l| !l.starts_with('#'));
    let sizes = lines.map(|l| {
        let mut w = l.split(' ');
        let name = w.next().unwrap();
        let mut sage = || w.next().and_then(|v| v.parse::<f32>().ok()).expect("a size");
        (name, Vec2::new(sage(), sage()) / g2_maps::SAGE_PER_WORLD as f32)
    });
    sizes.into_iter().find(|s| s.0 == template).map(|s| s.1)
}

/// Leaves in the light, leaves in the shade, and the dark inside of the crown, in sRGB.
type Leaves = [Vec3; 3];

const fn leaves(lit: [f32; 3], shade: [f32; 3], core: [f32; 3]) -> Leaves {
    [Vec3::from_array(lit), Vec3::from_array(shade), Vec3::from_array(core)]
}

const GREEN: Leaves = leaves([0.36, 0.37, 0.18], [0.22, 0.25, 0.12], [0.11, 0.13, 0.06]);
const SAVANNA: Leaves = leaves([0.45, 0.42, 0.22], [0.28, 0.28, 0.14], [0.14, 0.14, 0.07]);
const FRESH: Leaves = leaves([0.47, 0.47, 0.23], [0.31, 0.33, 0.15], [0.16, 0.18, 0.08]);
const NEEDLES: Leaves = leaves([0.27, 0.34, 0.19], [0.15, 0.21, 0.12], [0.08, 0.11, 0.06]);
const DRY: Leaves = leaves([0.56, 0.48, 0.27], [0.38, 0.32, 0.17], [0.20, 0.16, 0.09]);
const PINK: Leaves = leaves([0.86, 0.62, 0.66], [0.68, 0.42, 0.48], [0.34, 0.20, 0.22]);
const AUTUMN: [Leaves; 3] = [
    leaves([0.68, 0.43, 0.17], [0.48, 0.27, 0.11], [0.25, 0.12, 0.05]),
    leaves([0.68, 0.55, 0.23], [0.49, 0.37, 0.14], [0.27, 0.18, 0.06]),
    leaves([0.55, 0.27, 0.15], [0.38, 0.17, 0.10], [0.20, 0.08, 0.04]),
];
const BARK: Vec3 = Vec3::new(0.30, 0.23, 0.17);
const SNOW: Vec3 = Vec3::new(0.88, 0.91, 0.95);

fn paint(c: Vec3) -> [f32; 4] {
    lin(c.x, c.y, c.z)
}

struct Grower<'a> {
    s: Shape,
    prims: &'a Prims,
    snow: bool,
    seed: u32,
}

impl Grower<'_> {
    fn r(&self, k: u32) -> f32 {
        hash(self.seed as i32, k as i32, 1300)
    }

    /// Between -1 and 1.
    fn w(&self, k: u32) -> f32 {
        self.r(k) * 2.0 - 1.0
    }

    /// `c` with snow on it as far as it faces up.
    fn snowed(&self, c: Vec3, up: f32) -> Vec3 {
        if self.snow { c.lerp(SNOW, ((up - 0.15) * 2.2).clamp(0.0, 0.95)) } else { c }
    }

    /// A tapering trunk or limb through `line`.
    fn limb(&mut self, line: &[Vec3], from: f32, to: f32, tint: Vec3) {
        const SIDES: usize = 6;
        let n = line.len() - 1;
        let ring = |k: usize| {
            let along = (line[(k + 1).min(n)] - line[k.saturating_sub(1)]).normalize_or(Vec3::Y);
            let (x, z) = along.any_orthonormal_pair();
            let r = from + (to - from) * k as f32 / n as f32;
            (0..SIDES)
                .map(|j| {
                    let (s, c) = (j as f32 / SIDES as f32 * TAU).sin_cos();
                    (line[k] + (x * s + z * c) * r, x * s + z * c)
                })
                .collect::<Vec<_>>()
        };
        for k in 0..n {
            let (a, b) = (ring(k), ring(k + 1));
            // Bark is streaked, and darker up under the crown.
            for j in 0..SIDES {
                let i = (j + 1) % SIDES;
                let c = paint(tint * (0.8 + 0.4 * self.r(700 + (k * SIDES + j) as u32)));
                self.s.quad([a[j].0, a[i].0, b[i].0, b[j].0], [a[j].1, a[i].1, b[i].1, b[j].1], [c; 4]);
            }
        }
    }

    /// One clump of a crown: a dark uneven core and `count` leaves about `size` long over it.
    fn clump(&mut self, centre: Vec3, radii: Vec3, count: u32, size: f32, pal: &Leaves, k: u32) {
        let seed = self.seed as i32 * 31 + k as i32;
        let r = |n: u32| hash(seed, n as i32, 1301);
        let core = at(radii * 0.78, Quat::from_rotation_y(r(0) * TAU), centre);
        let (snow, deep) = (self.snow, pal[2]);
        // On a flat pad much of the core shows, so it is nearly as light as the leaves.
        let top = pal[1].lerp(pal[0], if radii.y < 0.5 { 0.75 } else { 0.35 });
        self.s.warped(&self.prims.blob, core, |p| {
            let bump =
                0.76 + 0.26 * hash((p.x * 40.0) as i32 + seed, (p.y * 40.0) as i32 * 97 + (p.z * 40.0) as i32, 1302);
            let c = deep.lerp(top, (p.y * 0.8).clamp(0.0, 1.0));
            let c = if snow && p.y > 0.35 { c.lerp(SNOW, 0.8) } else { c };
            (p * bump, paint(c))
        });
        for n in 0..count {
            // Evenly over the ball, but few underneath, where nobody looks.
            let y = 1.0 - (n as f32 + 0.5) / count as f32 * 1.45;
            let (a, flat) =
                (n as f32 * 2.399_963 + r(1) * TAU + (r(1300 + n) - 0.5) * 1.3, (1.0 - y * y).max(0.0).sqrt());
            let out = Vec3::new(a.cos() * flat, y, a.sin() * flat);
            let mid = centre + out * radii * (0.84 + 0.26 * r(100 + n)) + Vec3::Y * size * (0.12 + 0.2 * r(1500 + n));
            let normal = (out / radii * radii.min_element() + Vec3::Y * 0.25).normalize();
            // Leaves lie along the crown's skin, tipped every way.
            let (t, b) = normal.any_orthonormal_pair();
            let (s, c) = (r(300 + n) * TAU).sin_cos();
            let along = (t * s + b * c + normal * (r(500 + n) - 0.35) * 1.1).normalize();
            let across = along.cross(normal).normalize_or(t);
            let l = size * (0.7 + 0.6 * r(700 + n));
            let light = (0.45 + 0.55 * y + 0.55 * (r(900 + n) - 0.5)).clamp(0.0, 1.0);
            let c = self.snowed(pal[1].lerp(pal[0], light), y * (0.6 + 0.7 * r(1100 + n)));
            let (tip, root) = (paint(c), paint(c * 0.8));
            self.s.quad(
                [mid - along * l * 0.5, mid + across * l * 0.36, mid + along * l * 0.6, mid - across * l * 0.36],
                [normal; 4],
                [root, tip, tip, tip],
            );
        }
    }

    /// The savanna's umbrella: a leaning trunk that forks low into limbs, each under a flat pad.
    fn acacia(&mut self) {
        let h = 4.3 + self.r(1) * 1.1;
        let lean = Vec3::new(self.w(2), 0.0, self.w(3)) * 0.5;
        let fork = Vec3::Y * h * 0.42 + lean * 0.6;
        self.limb(&[Vec3::NEG_Y * 0.2, fork * 0.5 + lean * 0.12, fork], 0.3, 0.2, BARK);
        let n = 4 + (self.r(4) * 2.0) as u32;
        let start = self.r(5) * TAU;
        for k in 0..n {
            let a = start + k as f32 / n as f32 * TAU + self.w(10 + k) * 0.35;
            let d = 1.7 + self.r(20 + k) * 0.9;
            let tip = lean + Vec3::new(a.cos() * d, h * (0.9 + 0.14 * self.r(30 + k)), a.sin() * d);
            let bend = fork.lerp(tip, 0.5) + Vec3::new(a.cos(), -0.5, a.sin()) * 0.25;
            self.limb(&[fork, bend, tip], 0.15, 0.06, BARK);
            let wide = 1.25 + 0.45 * self.r(40 + k);
            self.clump(tip + Vec3::Y * 0.1, Vec3::new(wide, 0.36, wide), 74, 0.42, &SAVANNA, k);
        }
        self.clump(lean + Vec3::Y * (h * 1.04), Vec3::new(1.45, 0.38, 1.45), 84, 0.42, &SAVANNA, 20);
    }

    /// A round-headed tree: a stout trunk into a crown of heaped clumps.
    fn broadleaf(&mut self, pal: &Leaves) {
        let h = 2.0 + self.r(1) * 0.5;
        let lean = Vec3::new(self.w(2), 0.0, self.w(3)) * 0.35;
        let head = Vec3::Y * h + lean;
        self.limb(&[Vec3::NEG_Y * 0.2, Vec3::Y * h * 0.5 + lean * 0.2, head + Vec3::Y * 0.9], 0.34, 0.16, BARK);
        let n = 5;
        let start = self.r(5) * TAU;
        for k in 0..n {
            let a = start + k as f32 / n as f32 * TAU + self.w(10 + k) * 0.3;
            let d = 0.95 + self.r(20 + k) * 0.4;
            let mid = head + Vec3::new(a.cos() * d, 0.55 + self.r(30 + k) * 0.7, a.sin() * d);
            self.limb(&[head, mid], 0.13, 0.06, BARK);
            let big = 0.95 + 0.35 * self.r(40 + k);
            self.clump(mid, Vec3::new(big, big * 0.82, big), 46, 0.5, pal, k);
        }
        self.clump(head + Vec3::Y * 1.75, Vec3::new(1.2, 1.0, 1.2), 60, 0.5, pal, 20);
    }

    /// A slim white trunk, barred with black, and small light clumps up it.
    fn birch(&mut self) {
        let h = 5.2 + self.r(1) * 1.0;
        let lean = Vec3::new(self.w(2), 0.0, self.w(3)) * 0.7;
        let line = |t: f32| Vec3::Y * h * t + lean * t * t;
        for k in 0..7 {
            let (a, b) = (k as f32 / 8.0, (k as f32 + 0.88) / 8.0);
            let r = 0.17 - 0.11 * a;
            self.limb(&[line(a), line(b)], r, r * 0.96, Vec3::new(0.72, 0.70, 0.64));
            self.limb(&[line(b), line((k + 1) as f32 / 8.0)], r * 0.98, r * 0.95, Vec3::new(0.16, 0.14, 0.13));
        }
        for k in 0..6 {
            let t = 0.42 + k as f32 * 0.11;
            let a = k as f32 * 2.4 + self.r(5) * TAU;
            let d = 0.75 * (1.25 - t);
            let big = 0.95 - 0.09 * k as f32;
            let mid = line(t) + Vec3::new(a.cos() * d, 0.1, a.sin() * d);
            self.clump(mid, Vec3::new(big, big * 0.9, big), 36, 0.38, &FRESH, k);
        }
    }

    /// A broad low head with long curtains hanging from its rim.
    fn willow(&mut self) {
        let h = 3.4 + self.r(1) * 0.5;
        self.limb(&[Vec3::NEG_Y * 0.2, Vec3::new(0.1, h * 0.5, 0.0), Vec3::Y * h], 0.42, 0.22, BARK);
        for k in 0..4 {
            let a = k as f32 / 4.0 * TAU + self.r(2);
            let mid = Vec3::new(a.cos() * 1.1, h + 0.6, a.sin() * 1.1);
            self.clump(mid, Vec3::new(1.3, 0.8, 1.3), 34, 0.5, &FRESH, k);
        }
        self.clump(Vec3::Y * (h + 1.2), Vec3::new(1.3, 0.8, 1.3), 40, 0.5, &FRESH, 9);
        for k in 0..54 {
            let a = k as f32 * 2.399_963;
            let d = 1.5 + self.r(100 + k) * 0.95;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let top = out * d + Vec3::Y * (h + 0.55 - 0.18 * d);
            let long = 1.6 + self.r(200 + k) * 1.3;
            let c = FRESH[1].lerp(FRESH[0], self.r(300 + k));
            let line = [top, top + out * 0.25 - Vec3::Y * long * 0.5, top + out * 0.2 - Vec3::Y * long];
            self.strand(&line, 0.13, out, c);
        }
    }

    /// A hanging or standing leaf blade along three points, lit as if it faced `out`.
    fn strand(&mut self, line: &[Vec3; 3], w: f32, out: Vec3, c: Vec3) {
        let side = (line[2] - line[0]).cross(out).normalize_or(Vec3::X) * w;
        let n = (out + Vec3::Y * 0.6).normalize();
        let (dark, lit) = (paint(c * 0.75), paint(c));
        self.s.quad(
            [line[0] - side * 0.6, line[0] + side * 0.6, line[1] + side, line[1] - side],
            [n; 4],
            [dark, dark, lit, lit],
        );
        self.s.tri([line[1] - side, line[1] + side, line[2]], [n; 3], [lit; 3]);
    }

    /// A fir: whorls of drooping boughs, each folded along its spine, wide below, a spire on top.
    fn conifer(&mut self) {
        let h = 5.8 + self.r(1) * 1.6;
        let wide = 1.75 + self.r(2) * 0.5;
        self.limb(&[Vec3::NEG_Y * 0.2, Vec3::Y * h * 0.9], 0.24, 0.04, BARK * 0.8);
        // A dark body, so that no light shows through.
        let body = at(Vec3::new(wide * 1.05, h * 0.86, wide * 1.05), Quat::IDENTITY, Vec3::Y * h * 0.5);
        self.s.warped(&self.prims.cone, body, |p| (p, paint(NEEDLES[2])));
        const TIERS: u32 = 10;
        for tier in 0..TIERS {
            let t = tier as f32 / TIERS as f32;
            let (y, r) = (h * (0.12 + 0.84 * t), wide * (1.0 - t).powf(0.85) + 0.12);
            let n = 12 - tier * 6 / TIERS;
            for k in 0..n {
                let id = 1000 + tier * 20 + k;
                let a = (k as f32 + 0.5 * (tier % 2) as f32 + self.w(id) * 0.22) / n as f32 * TAU;
                let reach = r * (0.82 + 0.32 * self.r(id + 300));
                let (out, side) = (Vec3::new(a.cos(), 0.0, a.sin()), Vec3::new(-a.sin(), 0.0, a.cos()));
                let drop = reach * (0.42 + 0.16 * self.r(id + 600));
                let half = side * reach * 0.36;
                let root = Vec3::Y * (y + h * 0.075);
                let mid = out * reach * 0.62 + Vec3::Y * (y - drop * 0.35);
                let tip = out * reach + Vec3::Y * (y - drop * 0.75);
                let c = NEEDLES[1].lerp(NEEDLES[0], 0.25 + 0.75 * self.r(id + 900));
                let inner = paint(NEEDLES[2].lerp(NEEDLES[1], 0.4));
                let (lit, end) = (paint(self.snowed(c, 0.55)), paint(self.snowed(c * 1.12, 0.35)));
                for s in [-1.0, 1.0] {
                    let normal = (out * 0.7 + Vec3::Y + side * s * 0.75).normalize();
                    let wing = mid + half * s - Vec3::Y * reach * 0.12;
                    self.s.quad([root, wing, tip, mid], [normal; 4], [inner, end, end, lit]);
                }
            }
        }
    }

    /// A clump of canes with feathery leaves.
    fn bamboo(&mut self) {
        for k in 0..9 {
            let a = k as f32 * 2.4;
            let foot = Vec3::new(a.cos(), 0.0, a.sin()) * 0.75 * self.r(10 + k).sqrt();
            let tall = 4.2 + self.r(20 + k) * 1.8;
            let bow = foot.normalize_or(Vec3::X) * (0.4 + self.r(30 + k) * 0.8);
            let line = |t: f32| foot + Vec3::Y * tall * t + bow * t * t;
            let c = Vec3::new(0.45, 0.47, 0.20) * (0.8 + 0.35 * self.r(40 + k));
            self.limb(&[line(0.0), line(0.5), line(1.0)], 0.07, 0.03, c);
            for n in 0..22 {
                let id = 100 + k * 30 + n;
                let from = line(0.4 + 0.6 * self.r(id));
                let b = self.r(id + 400) * TAU;
                let out = Vec3::new(b.cos(), 0.25, b.sin());
                let c = self.snowed(FRESH[1].lerp(FRESH[0], self.r(id + 800)) * 0.92, self.r(id));
                let line = [from, from + out * 0.4, from + out * 0.75 - Vec3::Y * 0.3];
                self.strand(&line, 0.1, Vec3::new(b.cos(), 0.8, b.sin()), c);
            }
        }
    }

    /// A ringed trunk curving up into arching fronds of separate leaflets, dead ones below.
    fn palm(&mut self) {
        let h = 6.0 + self.r(1) * 2.0;
        let bend = Vec3::new(0.6 + self.r(2) * 1.2, 0.0, self.w(3) * 0.3);
        let trunk = |t: f32| Vec3::Y * h * t + bend * t * t;
        const RINGS: u32 = 9;
        for k in 0..RINGS {
            let (a, b) = (k as f32 / RINGS as f32, (k + 1) as f32 / RINGS as f32);
            // Each ring flares at its top, where a frond once grew.
            let r = 0.27 - 0.12 * a + if k == 0 { 0.08 } else { 0.0 };
            self.limb(&[trunk(a), trunk(b)], r * 0.86, r * 1.06, Vec3::new(0.42, 0.35, 0.26));
        }
        let top = trunk(1.0);
        for k in 0..4 {
            let a = k as f32 / 4.0 * TAU + 0.4;
            let nut = top + Vec3::new(a.cos() * 0.24, -0.22, a.sin() * 0.24);
            self.s.add(&self.prims.pebble, at(Vec3::splat(0.19), Quat::IDENTITY, nut), lin(0.33, 0.24, 0.11));
        }
        let living = 11;
        for f in 0..living + 4 {
            let dead = f >= living;
            let a = f as f32 * 2.399_963 + self.w(10 + f) * 0.2;
            let (dir, side) = (Vec3::new(a.cos(), 0.0, a.sin()), Vec3::new(-a.sin(), 0.0, a.cos()));
            let (len, lift, droop, c) = if dead {
                (1.7 + self.r(30 + f) * 0.5, -0.6, 0.7, DRY[1])
            } else {
                // The young ones in the middle stand up; the old ones hang.
                let age = f as f32 / living as f32;
                let c = Vec3::new(0.32, 0.35, 0.17).lerp(Vec3::new(0.42, 0.39, 0.20), age);
                (2.7 + self.r(30 + f) * 0.9, 1.0 - 0.75 * age, 1.05 - 0.15 * age, c * (0.85 + 0.3 * self.r(50 + f)))
            };
            let spine = |u: f32| top + dir * len * u * (1.0 - 0.12 * u) + Vec3::Y * len * (lift * u - droop * u * u);
            const PAIRS: u32 = 11;
            for k in 0..PAIRS {
                let u = (k as f32 + 0.6) / PAIRS as f32;
                let (p, q) = (spine(u - 0.05), spine(u + 0.05));
                let along = (q - p).normalize();
                let long = len * 0.29 * (1.0 - (u * 1.75 - 0.8).powi(2)).max(0.12);
                for s in [-1.0, 1.0] {
                    let out = (side * s + along * 0.75 - Vec3::Y * 0.42).normalize();
                    let normal = (Vec3::Y + side * s * 0.45 + dir * 0.2).normalize();
                    let (root, tip) = (paint(c * 0.7), paint(c * 1.15));
                    self.s.tri([p, q, (p + q) / 2.0 + out * long], [normal; 3], [root, root, tip]);
                }
            }
        }
    }

    fn stump(&mut self) {
        let wood = Vec3::new(0.55, 0.43, 0.28);
        self.limb(&[Vec3::NEG_Y * 0.1, Vec3::Y * 0.15, Vec3::Y * 0.55], 0.62, 0.42, BARK);
        let top = at(Vec3::new(0.8, 0.02, 0.8), Quat::IDENTITY, Vec3::Y * 0.55);
        self.s.add(&self.prims.cylinder, top, paint(self.snowed(wood, 1.0)));
        for k in 0..4 {
            let a = k as f32 / 4.0 * TAU + self.r(k);
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            self.limb(&[out * 0.35 + Vec3::Y * 0.25, out * 0.95 - Vec3::Y * 0.05], 0.14, 0.05, BARK * 0.9);
        }
    }

    fn bush(&mut self, variant: u32) {
        let pal =
            if self.snow { &GREEN } else { [&SAVANNA, &GREEN, &DRY, &SAVANNA, &GREEN, &SAVANNA][variant as usize % 6] };
        let n = 3 + (self.r(1) * 2.0) as u32;
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU + self.r(2) * TAU;
            let d = if k == 0 { 0.1 } else { 0.55 + 0.3 * self.r(10 + k) };
            let big = if k == 0 { 0.85 } else { 0.45 + 0.3 * self.r(20 + k) };
            let mid = Vec3::new(a.cos() * d, big * 0.5, a.sin() * d);
            self.clump(mid, Vec3::new(big, big * 0.78, big), 34, 0.36, pal, k);
        }
        // Twigs that stick out of it.
        for k in 0..9 {
            let a = self.r(40 + k) * TAU;
            let out = Vec3::new(a.cos(), 0.9 + self.r(60 + k), a.sin()).normalize();
            let from = out * 0.55;
            let c = self.snowed(pal[0], 0.3);
            self.strand(&[from, from + out * 0.4, from + out * (0.7 + 0.35 * self.r(80 + k))], 0.05, out, c);
        }
    }

    /// A split boulder with smaller ones broken off around it.
    fn rocks(&mut self) {
        self.boulder(Vec3::Y * 0.35, Vec3::new(1.9, 1.15, 1.45), 0);
        let n = 3 + (self.r(1) * 3.0) as u32;
        for k in 0..n {
            // Fallen down one side, mostly.
            let a = self.w(2) * PI + self.w(10 + k) * 1.3;
            let big = 0.3 + 0.55 * self.r(20 + k).powi(2);
            let d = 1.3 + 1.0 * self.r(30 + k);
            self.boulder(Vec3::new(a.cos() * d, big * 0.2, a.sin() * d * 0.85), Vec3::new(1.1, 0.75, 0.9) * big, k + 1);
        }
    }

    /// A ball cut by planes into broad faces, bedded in layers, pale and dusty on top.
    fn boulder(&mut self, mid: Vec3, size: Vec3, k: u32) {
        let seed = self.seed as i32 * 17 + k as i32;
        let r = |n: u32| hash(seed, n as i32, 1303);
        let cuts: Vec<(Vec3, f32)> = (0..11)
            .map(|n| {
                let y = 1.0 - (n as f32 + 0.5) / 11.0 * 1.6;
                let a = n as f32 * 2.399_963 + r(n) * 1.4;
                let flat = (1.0 - y * y).sqrt();
                (Vec3::new(a.cos() * flat, y, a.sin() * flat), 0.62 + 0.24 * r(20 + n))
            })
            .collect();
        let turn = Affine3A::from_rotation_translation(
            Quat::from_euler(EulerRot::YXZ, r(50) * TAU, (r(51) - 0.5) * 0.5, (r(52) - 0.5) * 0.5),
            mid,
        );
        let cut = |p: Vec3| {
            let p = cuts.iter().fold(p, |p, &(n, d)| p - n * (p.dot(n) - d).max(0.0));
            turn.transform_point3(p * size * 1.25)
        };
        let warm = Vec3::new(0.47, 0.40, 0.32).lerp(Vec3::new(0.40, 0.38, 0.35), r(60));
        let prim = if k == 0 { &self.prims.ball } else { &self.prims.blob };
        for t in prim.triangles() {
            let p = t.map(cut);
            let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            if normal == Vec3::ZERO {
                continue;
            }
            let colour = p.map(|q| {
                let foot = ((q.y + 0.1) / (size.y * 0.9)).clamp(0.0, 1.0);
                let layer = 0.94 + 0.12 * ((q.y * 7.0 + q.x * 0.9).sin() * 0.5 + 0.5);
                let c = warm
                    * (0.55 + 0.45 * foot)
                    * layer
                    * (0.93 + 0.14 * hash((q.x * 9.0) as i32, (q.z * 9.0) as i32, 1304));
                let c = c.lerp(Vec3::new(0.66, 0.57, 0.43), ((normal.y - 0.6) * 1.3).clamp(0.0, 0.5));
                paint(self.snowed(c, normal.y * 0.75))
            });
            self.s.tri(p, [normal; 3], colour);
        }
    }
}

/// A patch of grass tufts about `place`, in the colour of the ground they grow from.
pub(super) fn tufts(s: &mut Shape, place: Affine3A, seed: u32, ground: Vec3) {
    let r = |k: u32| hash(seed as i32, k as i32, 1305);
    for t in 0..5 + (r(0) * 4.0) as u32 {
        let a = r(10 + t) * TAU;
        let foot = Vec3::new(a.cos(), 0.0, a.sin()) * 2.0 * r(30 + t).sqrt();
        let tall = 0.55 + 0.6 * r(50 + t);
        for b in 0..8 {
            let id = 100 + t * 10 + b;
            let a = b as f32 / 8.0 * TAU + r(id);
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let side = Vec3::new(-a.sin(), 0.0, a.cos()) * 0.12;
            let tip = foot + out * tall * (0.35 + 0.5 * r(id + 200)) + Vec3::Y * tall * (0.7 + 0.5 * r(id + 300));
            let c = ground * (1.15 + 0.75 * r(id + 400));
            let (root, end) = (Vec4::from((ground * 0.5, 1.0)), Vec4::from((c * Vec3::new(1.05, 1.08, 0.85), 1.0)));
            let n = (Vec3::Y + out * 0.35).normalize();
            let p = [foot - side + out * 0.05, foot + side + out * 0.05, tip].map(|p| place.transform_point3(p));
            s.tri(p, [n; 3], [root.into(), root.into(), end.into()]);
        }
    }
}

/// A stand of reeds at the water's edge, a few with their brown heads.
pub(super) fn reeds(s: &mut Shape, prims: &Prims, place: Affine3A, seed: u32) {
    let r = |k: u32| hash(seed as i32, k as i32, 1306);
    for k in 0..26 {
        let a = r(k) * TAU;
        let foot = Vec3::new(a.cos(), 0.0, a.sin()) * 1.5 * r(100 + k).sqrt() - Vec3::Y * 0.3;
        let b = r(200 + k) * TAU;
        let out = Vec3::new(b.cos(), 0.0, b.sin());
        let side = Vec3::new(-b.sin(), 0.0, b.cos()) * 0.075;
        let tall = 1.3 + 0.9 * r(300 + k);
        let mid = foot + Vec3::Y * tall * 0.6 + out * 0.1;
        let tip = foot + Vec3::Y * tall + out * 0.45 * r(400 + k);
        let c = Vec3::new(0.42, 0.44, 0.18).lerp(Vec3::new(0.60, 0.52, 0.29), r(500 + k));
        let (root, end) = (paint(c * 0.5), paint(c));
        let n = [(out + Vec3::Y).normalize(); 4];
        let put = |p: Vec3| place.transform_point3(p);
        s.quad([foot - side, foot + side, mid + side, mid - side].map(put), n, [root, root, end, end]);
        s.tri([mid - side, mid + side, tip].map(put), [n[0]; 3], [end; 3]);
        if k % 5 == 0 {
            let head = foot + Vec3::Y * (tall + 0.15);
            s.rod(prims, place, mid, head, 0.02, end);
            s.rod(prims, place, head - Vec3::Y * 0.3, head, 0.065, lin(0.30, 0.18, 0.10));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [Kind; 12] = [
        Kind::Acacia,
        Kind::Broadleaf,
        Kind::Autumn,
        Kind::Blossom,
        Kind::Birch,
        Kind::Willow,
        Kind::Conifer,
        Kind::Bamboo,
        Kind::Palm,
        Kind::Stump,
        Kind::Bush,
        Kind::Rock,
    ];

    /// `Kind::size` is what the shapes measure, so that the original's sizes come out right.
    #[test]
    fn shapes_are_as_big_as_stated() {
        let prims = Prims::new();
        for kind in KINDS {
            let n = kind.variants();
            let mut mean = Vec2::ZERO;
            for v in 0..n {
                let mesh = Prop::new(kind).mesh(&prims, v);
                let Some(bevy::mesh::VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("no positions")
                };
                let (lo, hi) = at.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| {
                    let p = Vec3::from_array(*p);
                    (l.min(p), h.max(p))
                });
                mean += Vec2::new(hi.y, (hi.x - lo.x + hi.z - lo.z) / 4.0) / n as f32;
            }
            println!("SIZE {kind:?} {mean:.2}");
            assert!((mean / kind.size() - 1.0).abs().max_element() < 0.05, "{kind:?} is {mean}");
        }
    }

    /// Every plant of the original's in the list has one of our shapes, about as large as it.
    #[test]
    fn plants_are_as_large_as_the_originals() {
        let names = include_str!("plants.txt").lines().filter(|l| !l.starts_with('#'));
        // The cactus is a bush here, which can't be as slim.
        let names = names.map(|l| l.split(' ').next().unwrap()).filter(|&n| n != "desertshrub10");
        for name in names {
            let (prop, scale) = Prop::of_template(name).unwrap_or_else(|| panic!("nothing stands for {name}"));
            let ours = prop.kind.size() * scale * Vec2::new(prop.stretch, 1.0);
            let off = ours / original_size(name).unwrap();
            assert!(off.min_element() > 0.6 && off.max_element() < 1.7, "{name}: {ours} is {off} of it");
        }
        let tall = |name: &str| {
            let (prop, scale) = Prop::of_template(name).unwrap();
            prop.kind.size().x * scale * prop.stretch
        };
        assert!(tall("treepalm1") > 9.5 && tall("treeoakfall1") > 5.8 && tall("bush03") < 1.2);
    }
}
