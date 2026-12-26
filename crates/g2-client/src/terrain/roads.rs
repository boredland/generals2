//! Roads and railways. The built-in map has worn dirt roads between its bases; an imported map has
//! the original's network, each type drawn as what it is and as wide as it was.
//!
//! An imported map's roads are painted into a texture over the whole map (`Paint`), as the ground's
//! own 3-unit grid can't hold a centre line or a rail. The patches of frost, leaves and dry grass
//! on its ground (`super::tones::Fleck`) are in it too.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::tones::Fleck;
use super::{Layout, fbm, hash, mip_chain};

/// How far apart a railway's sleepers are.
const SLEEPERS: f32 = 1.25;
/// Texels per world unit, at which a rail is about one texel wide, and the most texels a map may
/// have: the biggest maps are painted coarser, so that a phone can hold them (24 MB).
const PER_UNIT: f32 = 4.0;
const MOST: f32 = 6.0e6;

/// What a road is made of. In the order they are painted: what crosses on top comes last.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) enum Surface {
    Pavement,
    Dirt,
    Gravel,
    Cobbles,
    Asphalt(Lines),
    Rails,
}

/// What is painted on asphalt.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) enum Lines {
    /// Worn off, on patched asphalt.
    Worn,
    Dashed,
    Solid,
    /// A solid middle line and a dashed one either side.
    Four,
}

/// A type of road: what it is made of, half its width in world units, its colour (sRGB) and
/// whether snow lies on it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Kind {
    pub surface: Surface,
    pub half: f32,
    colour: Vec3,
    snow: bool,
}

impl Kind {
    /// The built-in map's roads. Their colour is `Layout::color`'s.
    pub const WORN: Kind = Kind { surface: Surface::Dirt, half: 5.0, colour: Vec3::new(0.68, 0.53, 0.34), snow: false };

    /// A road type of the original by its name; `None` for its painted markings, parking lines and
    /// cracks, which are decals. Widths are the original's; colours are ours, near its textures'.
    pub fn of(name: &str) -> Option<Kind> {
        let n = name.to_ascii_lowercase();
        let snow = n.contains("snow");
        let kind = |surface, half, c: [u8; 3]| {
            Some(Kind { surface, half, colour: Vec3::from(c.map(|v| v as f32 / 255.0)), snow })
        };
        if n.starts_with("traintrack") {
            return kind(Surface::Rails, 1.65, [120, 116, 108]);
        }
        if n.starts_with("sidewalk") {
            let half = match n.as_str() {
                "sidewalk2" => 0.7,
                "sidewalk3" => 1.0,
                "sidewalk4" => 1.25,
                _ => 0.4,
            };
            return kind(Surface::Pavement, half, [180, 176, 162]);
        }
        if n.starts_with("fourlane") {
            return kind(
                Surface::Asphalt(Lines::Four),
                2.7,
                if n.contains("dark") { [98, 100, 99] } else { [122, 124, 122] },
            );
        }
        if n.starts_with("twolaneold") {
            return kind(
                Surface::Asphalt(Lines::Worn),
                2.7,
                if n.contains("old3") { [142, 128, 102] } else { [150, 143, 128] },
            );
        }
        if n.starts_with("twolane") {
            let lines = if n.contains("dotted") { Lines::Dashed } else { Lines::Solid };
            return kind(
                Surface::Asphalt(lines),
                1.6,
                if n.contains("dark") { [98, 100, 99] } else { [122, 124, 122] },
            );
        }
        match n.trim_end_matches("snow").trim_end_matches("leaves") {
            "cobblestone" => kind(Surface::Cobbles, 1.35, [138, 120, 112]),
            "gravelroad" => kind(Surface::Gravel, 1.55, [150, 146, 138]),
            "dirtpath1" | "dirtpath2" => kind(Surface::Dirt, 0.5, [124, 114, 92]),
            "dirtroad2" => kind(Surface::Dirt, 1.55, [104, 90, 74]),
            "dirtroad3" => kind(Surface::Dirt, 1.55, [166, 134, 86]),
            "dirtroadtracks3" => kind(Surface::Dirt, 2.5, [166, 134, 86]),
            "dirtroad4" | "dirtroadtracks" => kind(Surface::Dirt, 2.5, [126, 116, 98]),
            "sandroad1" => kind(Surface::Dirt, 1.55, [206, 188, 154]),
            r if r.starts_with("dirtroad") => kind(Surface::Dirt, 2.5, [158, 134, 102]),
            _ => None,
        }
    }

    /// The radius of its bends. The original's is one and a half times the width of its texture, of
    /// which the road takes up a little over half.
    pub fn bend(self) -> f32 {
        self.half * 5.5
    }

    /// How long what repeats along it is: a sleeper and the gap after it, a dash, a slab.
    fn period(self) -> f32 {
        match self.surface {
            Surface::Rails => SLEEPERS,
            Surface::Pavement => 1.5,
            _ => 4.0,
        }
    }

    /// Whether carts and lorries use it: junk gathers on its shoulders and poles run along it.
    pub fn is_highway(self) -> bool {
        !matches!(self.surface, Surface::Pavement | Surface::Rails) && self.half > 1.0
    }
}

/// A road is a quadratic Bézier between two points, bent by a deterministic sideways offset.
pub(super) struct Road {
    pub kind: Kind,
    a: Vec2,
    ctrl: Vec2,
    b: Vec2,
    straight: bool,
    /// An imported road's way from `a` to `b`: straight, with bends in steps too short to tell from
    /// a curve.
    way: Vec<Vec2>,
    /// Whether another goes on from it at `a` and at `b`.
    joined: [bool; 2],
}

impl Road {
    pub fn new(kind: Kind, a: Vec2, b: Vec2, bend: f32) -> Road {
        let mid = (a + b) / 2.0;
        let normal = (b - a).perp().normalize_or_zero();
        Road { kind, a, ctrl: mid + normal * bend, b, straight: bend == 0.0, way: Vec::new(), joined: [false; 2] }
    }

    /// A road along `way`.
    pub fn along(kind: Kind, way: Vec<Vec2>, joined: [bool; 2]) -> Road {
        let ends = Road::new(kind, *way.first().unwrap(), *way.last().unwrap(), 0.0);
        Road { way, joined, ..ends }
    }

    /// Where on its way `t` is, and the step it is in.
    fn step(&self, t: f32) -> (Vec2, [Vec2; 2]) {
        let steps = || self.way.windows(2).map(|w| ([w[0], w[1]], w[0].distance(w[1])));
        let mut left = t * steps().map(|s| s.1).sum::<f32>();
        for (step, len) in steps().filter(|s| s.1 > 1e-4) {
            if left <= len {
                return (step[0].lerp(step[1], left / len), step);
            }
            left -= len;
        }
        (self.b, [self.a, self.b])
    }

    pub fn point(&self, t: f32) -> Vec2 {
        if self.way.len() > 2 {
            return self.step(t).0;
        }
        let u = 1.0 - t;
        self.a * u * u + self.ctrl * 2.0 * u * t + self.b * t * t
    }

    /// Distance from `p` to the road's edge, negative on it. A curve is sampled; plenty accurate
    /// at its width.
    pub fn distance(&self, p: Vec2) -> f32 {
        let straight = |a: Vec2, b: Vec2| {
            let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
            p.distance(a.lerp(b, t))
        };
        let to_middle = if self.straight {
            let chord = straight(self.a, self.b);
            // Its curve is a few units from the chord at most: far off, that is near enough.
            if self.way.len() > 2 && chord < 20.0 {
                self.way.windows(2).map(|w| straight(w[0], w[1])).fold(f32::MAX, f32::min)
            } else {
                chord
            }
        } else {
            (0..=48).map(|i| self.point(i as f32 / 48.0).distance(p)).fold(f32::MAX, f32::min)
        };
        to_middle - self.kind.half
    }

    /// Unit vector to the left of the direction of travel at `t`.
    pub fn normal(&self, t: f32) -> Vec2 {
        let along = if self.way.len() > 2 {
            let [a, b] = self.step(t).1;
            b - a
        } else {
            (self.ctrl - self.a) * (1.0 - t) + (self.b - self.ctrl) * t
        };
        along.perp().normalize_or(Vec2::Y)
    }

    pub fn length(&self) -> f32 {
        (0..16).map(|i| self.point(i as f32 / 16.0).distance(self.point((i + 1) as f32 / 16.0))).sum()
    }
}

/// Colour laid over an imported map's ground, one value per texel.
pub(super) struct Paint {
    w: usize,
    h: usize,
    per_unit: f32,
    /// How far past the playable area it goes on.
    margin: f32,
    /// sRGB, and how much of the ground it covers.
    texels: Vec<[u8; 4]>,
}

fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// 1 inside `edge`, 0 a texel or so past it.
fn within(d: f32, edge: f32) -> f32 {
    ((edge - d) * PER_UNIT + 0.5).clamp(0.0, 1.0)
}

impl Paint {
    /// Everything painted on `layout`'s ground: nothing (one clear texel) on the built-in map.
    pub fn of(layout: &Layout) -> Paint {
        if layout.source.is_none() {
            return Paint { w: 1, h: 1, per_unit: 1.0, margin: 0.0, texels: vec![[0; 4]] };
        }
        let margin = layout.margin();
        let (width, height) = (layout.width + 2.0 * margin, layout.height + 2.0 * margin);
        let per_unit = PER_UNIT.min((MOST / (width * height)).sqrt());
        let (w, h) = ((width * per_unit).ceil() as usize, (height * per_unit).ceil() as usize);
        let mut paint = Paint { w, h, per_unit, margin, texels: vec![[0; 4]; w * h] };
        paint.flecks(layout);
        let mut order: Vec<usize> = (0..layout.roads.len()).collect();
        order.sort_by_key(|&k| layout.roads[k].kind.surface);
        for k in order {
            paint.road(&layout.roads[k], layout.seed);
        }
        paint
    }

    /// World origin (x, z) and size of what it covers.
    pub fn area(&self) -> Vec4 {
        let size = Vec2::new(self.w as f32, self.h as f32) / self.per_unit;
        Vec2::splat(-self.margin).extend(size.x).extend(size.y)
    }

    fn centre(&self, i: usize, j: usize) -> Vec2 {
        Vec2::new(i as f32 + 0.5, j as f32 + 0.5) / self.per_unit - self.margin
    }

    /// The texel at `p`, in fractions of one.
    fn texel_at(&self, p: Vec2) -> Vec2 {
        ((p + self.margin) * self.per_unit).max(Vec2::ZERO)
    }

    fn lay(&mut self, n: usize, c: Vec3, k: f32) {
        let old = Vec4::from(self.texels[n].map(|v| v as f32 / 255.0));
        let a = k + old.w * (1.0 - k);
        if a > 0.0 {
            self.texels[n] = ((c * k + old.truncate() * old.w * (1.0 - k)) / a).extend(a).to_array().map(byte);
        }
    }

    /// Patches of frost, leaves and dry grass, a small block of texels at a time: only the
    /// blocks on ground that has any cost noise.
    fn flecks(&mut self, layout: &Layout) {
        const BLOCK: usize = 4;
        let (cols, rows) = (self.w.div_ceil(BLOCK) + 1, self.h.div_ceil(BLOCK) + 1);
        for fleck in [Fleck::Frost, Fleck::Leaves, Fleck::Tufts] {
            let Some((colour, share, cover)) = fleck.look() else { continue };
            // How much of the ground has it, at the blocks' corners.
            let much: Vec<f32> = (0..cols * rows)
                .map(|n| {
                    let at = Vec2::new((n % cols) as f32, (n / cols) as f32) * BLOCK as f32 / self.per_unit;
                    layout.flecked(at - self.margin, fleck)
                })
                .collect();
            for bj in 0..rows - 1 {
                for bi in 0..cols - 1 {
                    let n = bj * cols + bi;
                    let [a, b, c, d] = [much[n], much[n + 1], much[n + cols], much[n + cols + 1]];
                    if a + b + c + d == 0.0 {
                        continue;
                    }
                    for j in bj * BLOCK..((bj + 1) * BLOCK).min(self.h) {
                        for i in bi * BLOCK..((bi + 1) * BLOCK).min(self.w) {
                            let u = ((i % BLOCK) as f32 + 0.5) / BLOCK as f32;
                            let v = ((j % BLOCK) as f32 + 0.5) / BLOCK as f32;
                            let here = a.lerp(b, u).lerp(c.lerp(d, u), v);
                            let p = self.centre(i, j);
                            let patch = fbm(p.x * 0.35, p.y * 0.35, 4, 83);
                            // The noise's middle half lies within about 0.1 of 0.5. Patches shrink
                            // toward the edge of their ground.
                            let k = (patch - 0.5 + (share - 0.5) * 0.45 - (1.0 - here) * 0.3) * 7.0 + 0.5;
                            let grain = 0.92 + 0.16 * hash(i as i32, j as i32, 84);
                            self.lay(j * self.w + i, colour * grain, k.clamp(0.0, 1.0) * cover);
                        }
                    }
                }
            }
        }
    }

    fn road(&mut self, road: &Road, seed: u32) {
        let (kind, half) = (road.kind, road.kind.half);
        // Each step of the way: from where, which way, how long and how far along.
        let mut steps: Vec<(Vec2, Vec2, f32, f32)> = Vec::new();
        let mut whole = 0.0;
        for w in road.way.windows(2) {
            let len = w[0].distance(w[1]);
            if len > 1e-3 {
                steps.push((w[0], (w[1] - w[0]) / len, len, whole));
                whole += len;
            }
        }
        // As many sleepers or dashes as fit, so that the next piece goes on in step.
        let times = (whole / kind.period()).round();
        let pace = if times > 0.0 { times * kind.period() / whole } else { 1.0 };
        let off = |&(from, dir, len, _): &(Vec2, Vec2, f32, f32), p: Vec2| {
            let along = (p - from).dot(dir);
            (p - from).perp_dot(dir).hypot((-along).max(along - len).max(0.0))
        };
        for (k, step) in steps.iter().enumerate() {
            let &(from, dir, len, gone) = step;
            let to = from + dir * len;
            let reach = Vec2::splat(half + 1.0);
            let lo = self.texel_at(from.min(to) - reach);
            let hi = self.texel_at(from.max(to) + reach);
            for j in lo.y as usize..(hi.y as usize + 1).min(self.h) {
                for i in lo.x as usize..(hi.x as usize + 1).min(self.w) {
                    let p = self.centre(i, j);
                    let near = off(step, p);
                    if near > half + 1.0 {
                        continue;
                    }
                    let along = (p - from).dot(dir);
                    // Beyond an end from which another road goes on, that one is painted. Any other
                    // end is round, so that roads meeting at an angle join up, and has no lines; a
                    // railway's has none either, or its ballast would cover the rails of another.
                    let past = [(k == 0, -along), (k + 1 == steps.len(), along - len)];
                    let past = past.map(|(end, by)| if end { by } else { 0.0 });
                    let square = |n: usize| road.joined[n] || kind.surface == Surface::Rails;
                    if (0..2).any(|n| square(n) && past[n] > 0.5 / self.per_unit) {
                        continue;
                    }
                    // In a bend, each spot is the nearest step's.
                    let nearer = |(n, s): (usize, &(Vec2, Vec2, f32, f32))| {
                        let o = off(s, p);
                        o < near || o == near && n < k
                    };
                    if steps.iter().enumerate().any(nearer) {
                        continue;
                    }
                    let grain = hash(i as i32, j as i32, seed.wrapping_add(3700)) - 0.5;
                    let bare = (0..2).any(|n| !square(n) && past[n] > 0.0);
                    let on = (!bare).then_some((gone + along) * pace);
                    let (c, k) = kind.texel(p, (p - from).perp_dot(dir), near, on, grain);
                    if k > 0.0 {
                        self.lay(j * self.w + i, c, k);
                    }
                }
            }
        }
    }

    pub fn image(self) -> Image {
        // The colour is stored times its cover, so that shrinking the picture for the distance
        // doesn't mix in the bare texels' black.
        let times = |v: u8, cover: u8| (v as u32 * cover as u32).div_ceil(255) as u8;
        let data = self.texels.iter().flat_map(|&[r, g, b, a]| [times(r, a), times(g, a), times(b, a), a]);
        let mut image = Image::new(
            Extent3d { width: self.w as u32, height: self.h as u32, depth_or_array_layers: 1 },
            TextureDimension::D2,
            data.collect(),
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        );
        mip_chain(&mut image);
        let mut sampler = ImageSamplerDescriptor::linear();
        sampler.set_anisotropic_filter(16);
        image.sampler = ImageSampler::Descriptor(sampler);
        image
    }

    /// The colour at world `p` and how much of the ground it covers.
    #[cfg(test)]
    pub fn at(&self, p: Vec2) -> Vec4 {
        let at = self.texel_at(p);
        let (i, j) = (at.x as usize, at.y as usize);
        Vec4::from(self.texels[j.min(self.h - 1) * self.w + i.min(self.w - 1)].map(|v| v as f32 / 255.0))
    }
}

impl Kind {
    /// Colour and cover of the road at `p`, `across` from its middle line, `off` it round the ends
    /// too, and `along` from its start (`None` past either end, where no lines are painted).
    fn texel(self, p: Vec2, across: f32, off: f32, along: Option<f32>, grain: f32) -> (Vec3, f32) {
        let half = self.half;
        let wide = across.abs();
        let blotch = fbm(p.x * 0.3, p.y * 0.3, 3, 87) - 0.5;
        // An edge that wanders, for whatever has no kerb.
        let ragged = |by: f32| {
            let edge = off + (fbm(p.x * 0.9, p.y * 0.9, 2, 89) - 0.5) * by;
            ((half - edge) / 0.45 + 0.5).clamp(0.0, 1.0)
        };
        let white = Vec3::new(0.80, 0.80, 0.77);
        let yellow = Vec3::new(0.78, 0.63, 0.25);
        let dash = |v: f32| if v.rem_euclid(4.0) < 2.2 { 1.0 } else { 0.0 };
        let (c, k) = match self.surface {
            Surface::Dirt => (self.colour * (1.0 + blotch * 0.35 + grain * 0.16), ragged(0.9) * 0.9),
            Surface::Gravel => (self.colour * (1.0 + blotch * 0.25 + grain * 0.4), ragged(0.7)),
            Surface::Cobbles => {
                let (i, j) = ((p.x * 2.0).floor() as i32, (p.y * 2.0).floor() as i32);
                (self.colour * (0.86 + 0.28 * hash(i, j, 91) + grain * 0.1), within(off, half))
            }
            Surface::Pavement => {
                let joint = along.map_or(0.0, |v| within((v.rem_euclid(1.5) - 0.75).abs(), 0.1));
                let kerb = 1.0 - within(off, half - 0.2);
                (self.colour * (1.0 + blotch * 0.15 + grain * 0.08 - joint * 0.2 - kerb * 0.15), within(off, half))
            }
            Surface::Asphalt(lines) => {
                let mut c = self.colour * (1.0 + blotch * 0.3 + grain * 0.12);
                if let Some(v) = along {
                    let line = |at: f32| within((wide - at).abs(), 0.09);
                    let worn = (0.75 + blotch * 1.6).clamp(0.0, 0.9);
                    let mut mark = |colour, k: f32| c = c.lerp(colour, k * worn);
                    match lines {
                        Lines::Worn => mark(white, line(0.0) * dash(v) * 0.45),
                        Lines::Dashed => mark(white, line(0.0) * dash(v)),
                        Lines::Solid => mark(yellow, line(0.0)),
                        Lines::Four => {
                            mark(yellow, line(0.0));
                            mark(white, line(half * 0.5) * dash(v));
                        }
                    }
                    if lines != Lines::Worn {
                        mark(white, line(half - 0.3) * 0.8);
                    }
                }
                (c, within(off, half))
            }
            Surface::Rails => {
                let mut c = self.colour * (1.0 + blotch * 0.25 + grain * 0.45);
                let mut k = ragged(0.8) * 0.95;
                if let Some(v) = along {
                    let sleeper = within((v.rem_euclid(SLEEPERS) - SLEEPERS / 2.0).abs(), 0.26) * within(wide, 1.2);
                    c = c.lerp(Vec3::new(0.27, 0.22, 0.18) * (1.0 + grain * 0.3), sleeper * 0.9);
                    let rail = within((wide - 0.72).abs(), 0.12);
                    c = c.lerp(Vec3::new(0.66, 0.65, 0.63), rail);
                    k = k.max(sleeper).max(rail);
                }
                (c, k)
            }
        };
        if !self.snow {
            return (c, k);
        }
        // Snow drifts over it, thinner where wheels go.
        let drift = ((fbm(p.x * 0.35, p.y * 0.35, 3, 93) - 0.42) * 5.0).clamp(0.0, 1.0);
        (c.lerp(Vec3::new(0.84, 0.86, 0.88), drift * 0.75), k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_railway_is_not_a_road_and_markings_are_neither() {
        assert_eq!(Kind::of("TrainTrack").unwrap().surface, Surface::Rails);
        assert_eq!(Kind::of("TrainTrack3").unwrap().surface, Surface::Rails);
        assert_eq!(Kind::of("DirtRoadTracks2").unwrap().surface, Surface::Dirt);
        assert_eq!(Kind::of("TwoLane").unwrap().surface, Surface::Asphalt(Lines::Solid));
        assert_eq!(Kind::of("TwoLaneOld2Snow").unwrap().surface, Surface::Asphalt(Lines::Worn));
        assert!(Kind::of("GravelRoadSnow").unwrap().snow);
        assert!(Kind::of("DirtPath2Leaves").is_some());
        for name in ["ParkingLines", "ParkLinesDiag", "CrossWalk", "WordCaution", "DryCracks01", "GrassStrip"] {
            assert!(Kind::of(name).is_none(), "{name}");
        }
        assert!(!Kind::of("Sidewalk4").unwrap().is_highway() && !Kind::of("TrainTrack").unwrap().is_highway());
    }
}
