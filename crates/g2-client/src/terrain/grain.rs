//! The ground's fine grain: small tiling textures the ground's shader (`ground.wesl`) multiplies over
//! its colours, one for each kind of ground, so that grass has blades, dirt has pebbles, sand has
//! ripples and a road has cracks. All drawn here, at startup.
//!
//! They are packed four to a texture, a kind a channel, because a browser's shaders may read only 16
//! textures and the standard material has most of them. `near` takes the material's colour texture
//! and `kinds` its glow's, which the ground has no other use for.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::{hash, mip_chain};

/// Texels across the textures. The tiles' sizes in the world are the shader's.
const FIRST: usize = 256;
const KINDS: usize = 512;

/// Noise from 0 to 1 at `p` on a tile that repeats every 1, of `cells` cells across.
fn tiled(p: Vec2, cells: i32, seed: u32) -> f32 {
    let q = p * cells as f32;
    let c = q.floor();
    let f = q - c;
    let wrap = |i: i32| if (0..cells).contains(&i) { i } else { i.rem_euclid(cells) };
    let (x, y) = (wrap(c.x as i32), wrap(c.y as i32));
    let (x1, y1) = (wrap(x + 1), wrap(y + 1));
    let s = f * f * (Vec2::splat(3.0) - f * 2.0);
    let top = hash(x, y, seed).lerp(hash(x1, y, seed), s.x);
    top.lerp(hash(x, y1, seed).lerp(hash(x1, y1, seed), s.x), s.y)
}

/// Three layers of it, each twice as fine and half as strong.
fn layered(p: Vec2, cells: i32, seed: u32) -> f32 {
    (tiled(p, cells, seed) * 4.0 + tiled(p, cells * 2, seed + 1) * 2.0 + tiled(p, cells * 4, seed + 2)) / 7.0
}

/// How steep the rock's fine relief is stored: its height's change over two texels, times this.
const ROCK_LEAN: f32 = 6.0;

/// Relief of bare rock (0 to 1) on an `n` × `n` tile that repeats: jagged crests and creases, finer
/// ones upon them, broken into ledges, with grit on it all.
fn rock_heights(n: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(n * n);
    for y in 0..n {
        for x in 0..n {
            let p = Vec2::new(x as f32, y as f32) / n as f32;
            let bend = |cells, by: f32| Vec2::new(tiled(p, cells, 1801) - 0.5, tiled(p, cells, 1802) - 0.5) * by;
            let q = p + bend(4, 0.16) + bend(11, 0.06);
            // Noise folded at its middle: sharp crests on the odd layers, sharp creases on the even.
            let (mut h, mut amp, mut sum, mut cells) = (0.0, 1.0, 0.0, 3);
            for layer in 0..5 {
                let fold = ((tiled(q, cells, 1810 + layer) - 0.5).abs() * 3.0).min(1.0);
                h += amp * if layer % 2 == 0 { fold.sqrt() } else { 1.0 - fold };
                sum += amp;
                amp *= 0.62;
                cells = cells * 2 + 1;
            }
            let h = h / sum;
            // Ledges: the height gathers at steps.
            let step = h * 7.0;
            let ledge = (step.floor() + (step.fract() * 2.2 - 0.6).clamp(0.0, 1.0)) / 7.0;
            let grit = tiled(p, 128, 1831) - 0.5;
            out.push(((h.lerp(ledge, 0.4) - 0.2) * 1.5 + grit * 0.12).clamp(0.0, 1.0));
        }
    }
    out
}

/// The built-in savanna's grain, about 1 on average.
fn savanna(p: Vec2) -> f32 {
    let tufts = tiled(p, 64, 3);
    let blades = tiled(p, 128, 5);
    let pebbles = tiled(p, 32, 7);
    // Two texels per cell at most: finer grit would alias, and average to grey in the
    // mips anyway.
    let grit = tiled(p, 128, 9);
    // Dark tuft clumps with lit blade tips and a fine grit: the footage's ground is
    // busy at every scale, not smooth. Centred so the texture averages 1.0.
    let tuft = ((tufts - 0.5) * 4.0).clamp(0.0, 1.0);
    let shade = 0.91 + blades * 0.38 - tuft * 0.3 + (pebbles - 0.5) * 0.16 + (grit - 0.5) * 0.2;
    shade.clamp(0.4, 1.3)
}

/// A square of brightness that wraps round at its edges.
struct Tile {
    n: usize,
    v: Vec<f32>,
}

impl Tile {
    fn new(n: usize, at: impl Fn(Vec2) -> f32) -> Tile {
        let v = (0..n * n).map(|k| at(Vec2::new((k % n) as f32, (k / n) as f32) / n as f32)).collect();
        Tile { n, v }
    }

    fn get(&self, i: i32, j: i32) -> f32 {
        let n = self.n as i32;
        self.v[(j.rem_euclid(n) * n + i.rem_euclid(n)) as usize]
    }

    /// Mixes `to` in at a texel, `k` of it.
    fn mix(&mut self, i: i32, j: i32, to: f32, k: f32) {
        let n = self.n as i32;
        let v = &mut self.v[(j.rem_euclid(n) * n + i.rem_euclid(n)) as usize];
        *v = v.lerp(to, k.clamp(0.0, 1.0));
    }

    /// The tile taken as heights and lit from the upper left of the screen, as the sun stands
    /// (`look.rs`): what faces it is bright, what turns away dark.
    fn lit(self, strength: f32) -> Tile {
        let n = self.n as i32;
        let v = (0..n * n)
            .map(|k| {
                let (i, j) = (k % n, k / n);
                1.0 + (self.get(i + 1, j + 1) - self.get(i - 1, j - 1)) * strength
            })
            .collect();
        Tile { n: self.n, v }
    }

    /// A blade from `root` (texels) toward `dir`, narrowing, dark at its root and bright at its tip.
    fn blade(&mut self, root: Vec2, dir: Vec2, long: f32, tone: f32) {
        for s in 0..=long as i32 {
            let t = s as f32 / long;
            // It droops a little.
            let at = root + dir * s as f32 + dir.perp() * t * t * long * 0.18;
            let half = 2.1 * (1.0 - t * 0.7);
            for w in -2..=2 {
                let q = at + dir.perp() * w as f32;
                let k = half + 0.5 - (w as f32).abs();
                self.mix(q.x.round() as i32, q.y.round() as i32, tone * (0.45 + 0.85 * t), k);
            }
        }
    }

    /// A pebble of radius `r` texels at `c`, lit from the upper left, with its shadow.
    fn pebble(&mut self, c: Vec2, r: f32, tone: f32) {
        let reach = (r * 2.0).ceil() as i32 + 1;
        for j in -reach..=reach {
            for i in -reach..=reach {
                let d = Vec2::new(i as f32, j as f32);
                let (x, y) = (c.x as i32 + i, c.y as i32 + j);
                let shade = (d - Vec2::splat(r * 0.45)).length() - r;
                self.mix(x, y, 0.5, (0.5 - shade) * 0.6);
                self.mix(x, y, tone * (1.0 - (d.x + d.y) / r * 0.22), r + 0.5 - d.length());
            }
        }
    }

    /// Bytes in which 128 is 1: brought to an average of 1, `spread` its usual distance from it, so
    /// that no kind of ground changes how bright the map's colours are.
    fn bytes(self, spread: f32) -> Vec<u8> {
        let count = self.v.len() as f32;
        let mean = self.v.iter().sum::<f32>() / count;
        let usual = (self.v.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / count).sqrt().max(1e-6);
        // Whatever is out of all proportion would shift the average again when it is cut off.
        self.v.iter().map(|v| (((v - mean) / usual).clamp(-3.0, 3.0) * spread * 128.0 + 128.0).round() as u8).collect()
    }
}

/// Blades lying over each other every way, in clumps.
fn grass(n: usize) -> Tile {
    let mut t = Tile::new(n, |p| 0.45 + 0.2 * tiled(p, 24, 2001));
    for k in 0..(n * n / 11) as i32 {
        let r = |q: i32| hash(k, q, 2010);
        let root = Vec2::new(r(0), r(1));
        // Neighbours lean alike.
        let lean = (layered(root, 7, 2020) * 3.0 + r(2) * 0.35) * std::f32::consts::TAU;
        let clump = layered(root, 9, 2030);
        t.blade(root * n as f32, Vec2::from_angle(lean), 13.0 + 13.0 * r(3), 0.55 + 0.7 * clump + 0.45 * (r(4) - 0.5));
    }
    t
}

/// Clods and crumbs, and drifts of pebbles.
fn dirt(n: usize) -> Tile {
    let heights = Tile::new(n, |p| layered(p, 20, 2110) + layered(p, 64, 2120) * 0.45);
    let mut t = heights.lit(1.6);
    for k in 0..(n * n / 130) as i32 {
        let r = |q: i32| hash(k, q, 2130);
        let at = Vec2::new(r(0), r(1));
        // They lie in drifts.
        if layered(at, 6, 2140) > 0.36 + r(2) * 0.25 {
            t.pebble(at * n as f32, 1.2 + r(3).powi(3) * 4.0, 1.05 + 0.5 * r(4));
        }
    }
    t
}

/// Wind ripples, fading out and in, with grit on them.
fn sand(n: usize) -> Tile {
    Tile::new(n, |p| {
        let bend = (layered(p, 4, 2201) - 0.5) * 2.6 + (tiled(p, 13, 2204) - 0.5) * 0.35;
        // Whole waves both ways, so that the tile repeats.
        let wave = (p.x * 7.0 + p.y * 19.0 + bend).rem_euclid(1.0);
        // A long back and a short steep face.
        let ripple = if wave < 0.72 { wave / 0.72 } else { (1.0 - wave) / 0.28 };
        let ripple = ripple * ripple * (3.0 - 2.0 * ripple);
        let blown = ((layered(p, 5, 2210) - 0.36) * 4.0).clamp(0.12, 1.0);
        ripple * blown
            + layered(p, 10, 2220) * 0.8
            + (tiled(p, 256, 2230) - 0.5) * 0.7
            + (tiled(p, 100, 2231) - 0.5) * 0.4
    })
}

/// Soft drifts with low ridges cut by the wind, and a glint here and there.
fn snow(n: usize) -> Tile {
    let heights = Tile::new(n, |p| {
        let bend = Vec2::new(tiled(p, 5, 2301) - 0.5, tiled(p, 5, 2302) - 0.5) * 0.12;
        let q = p + bend;
        // Ridges longer one way than the other.
        let ridge = 1.0 - (tiled(Vec2::new(q.x + q.y, q.y * 3.0 - q.x), 8, 2310) - 0.5).abs() * 2.0;
        layered(p, 5, 2320) * 2.0 + ridge * 0.35 + tiled(p, 128, 2330) * 0.05
    });
    let mut t = heights.lit(3.0);
    for k in 0..(n * n / 600) as i32 {
        let r = |q: i32| hash(k, q, 2340);
        t.mix((r(0) * n as f32) as i32, (r(1) * n as f32) as i32, 1.35, 0.8);
    }
    t
}

/// Concrete and asphalt: grit, stains and hairline cracks.
fn paved(p: Vec2) -> f32 {
    let bend = Vec2::new(tiled(p, 11, 2401) - 0.5, tiled(p, 11, 2402) - 0.5) * 0.06;
    let line = |cells, seed| (1.0 - (tiled(p + bend, cells, seed) - 0.5).abs() * cells as f32 * 2.6).max(0.0);
    let worn = ((layered(p, 4, 2410) - 0.5) * 7.0).clamp(0.0, 1.0);
    let crack = line(4, 2420).max(line(7, 2421) * worn);
    1.0 + (layered(p, 5, 2430) - 0.5) * 0.35 + (tiled(p, 128, 2440) - 0.5) * 0.28 - crack * 0.4
}

/// Red: the built-in savanna's grain or, on an imported map, pavement's (both over 1.3). The other
/// channels: bare rock, for the shader to lay on cliffs: its height, and how that leans along u and v.
pub(super) fn near(imported: bool) -> Image {
    let n = FIRST;
    let rock = rock_heights(n);
    let mut data = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let p = Vec2::new(x as f32, y as f32) / n as f32;
            let shade = if imported { paved(p) } else { savanna(p) };
            let at = |dx: usize, dy: usize| rock[(y + dy) % n * n + (x + dx) % n];
            // The rock's slope along u and v, 128 for level.
            let lean = |d: f32| (d * ROCK_LEAN * 127.0 + 128.0).clamp(0.0, 255.0) as u8;
            let (gu, gv) = (at(1, 0) - at(n - 1, 0), at(0, 1) - at(0, n - 1));
            data.extend_from_slice(&[(shade / 1.3 * 255.0) as u8, (at(0, 0) * 255.0) as u8, lean(gu), lean(gv)]);
        }
    }
    image(n, data)
}

/// An imported map's grass, dirt, sand and snow, a channel each, over 2.
pub(super) fn kinds() -> Image {
    let n = KINDS;
    let [g, d, s, w] = [grass(n).bytes(0.36), dirt(n).bytes(0.19), sand(n).bytes(0.10), snow(n).bytes(0.05)];
    image(n, (0..n * n).flat_map(|k| [g[k], d[k], s[k], w[k]]).collect())
}

fn image(n: usize, data: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    mip_chain(&mut image);
    // The ground is seen at a steep angle across a wide depth range: without mips the detail
    // rings and shimmers in the distance, and without anisotropy it smears near the camera.
    let mut sampler = ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    };
    sampler.set_anisotropic_filter(16);
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The grain must not change how bright a map's colours are, nor show where it repeats.
    #[test]
    fn every_kind_of_ground_averages_one_and_wraps() {
        let n = KINDS;
        let image = kinds();
        let data = image.data.unwrap();
        for c in 0..4 {
            let at = |i: usize, j: usize| data[((j % n) * n + i % n) * 4 + c] as f32 / 128.0;
            let mean = (0..n * n).map(|k| at(k % n, k / n)).sum::<f32>() / (n * n) as f32;
            assert!((mean - 1.0).abs() < 0.02, "channel {c}: {mean}");
            let step = |i: usize| (0..n).map(|j| (at(i, j) - at(i + 1, j)).abs()).sum::<f32>() / n as f32;
            let usual = (0..n - 1).map(step).sum::<f32>() / (n - 1) as f32;
            assert!(step(n - 1) < usual * 1.6, "channel {c}: {} at the seam, {usual} elsewhere", step(n - 1));
        }
    }
}
