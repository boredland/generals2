//! What more than one vehicle is put together from, and each side's paints and finish.

use super::tanks::{SCALE, grille, hatch, headlight, road_wheels, v};
use super::*;

pub(super) mod eu {
    use super::*;
    pub fn grey() -> Vec3 {
        rgb(0.50, 0.53, 0.55)
    }
    pub fn pale() -> Vec3 {
        rgb(0.66, 0.69, 0.70)
    }
    pub fn slate() -> Vec3 {
        rgb(0.27, 0.30, 0.325)
    }
    pub fn dark() -> Vec3 {
        rgb(0.15, 0.16, 0.17)
    }
    pub fn orange() -> Vec3 {
        rgb(0.86, 0.45, 0.08)
    }
    pub fn finish() -> Finish {
        Finish {
            scale: SCALE,
            dust: rgb(0.52, 0.43, 0.29),
            dusty: 0.42,
            dust_height: 0.8,
            bare: rgb(0.70, 0.71, 0.72),
            reach: 1.6,
            grain: 1.05,
        }
    }
}

pub(super) mod apa {
    use super::*;
    pub fn steel() -> Vec3 {
        rgb(0.31, 0.335, 0.315)
    }
    pub fn deep() -> Vec3 {
        rgb(0.20, 0.215, 0.21)
    }
    pub fn brick() -> Vec3 {
        rgb(0.36, 0.375, 0.34)
    }
    pub fn red() -> Vec3 {
        rgb(0.58, 0.10, 0.07)
    }
    pub fn bone() -> Vec3 {
        rgb(0.78, 0.74, 0.62)
    }
    pub fn finish() -> Finish {
        Finish {
            scale: SCALE,
            dust: rgb(0.42, 0.35, 0.24),
            dusty: 0.5,
            dust_height: 0.8,
            bare: rgb(0.58, 0.58, 0.57),
            reach: 1.6,
            grain: 1.05,
        }
    }
}

pub(super) mod gla {
    use super::*;
    pub fn sand() -> Vec3 {
        rgb(0.56, 0.45, 0.29)
    }
    pub fn tan() -> Vec3 {
        rgb(0.64, 0.53, 0.36)
    }
    pub fn rust() -> Vec3 {
        rgb(0.42, 0.22, 0.11)
    }
    pub fn green() -> Vec3 {
        rgb(0.31, 0.37, 0.29)
    }
    pub fn blue() -> Vec3 {
        rgb(0.30, 0.40, 0.42)
    }
    pub fn primer() -> Vec3 {
        rgb(0.45, 0.17, 0.12)
    }
    pub fn sack() -> Vec3 {
        rgb(0.60, 0.51, 0.36)
    }
    pub fn finish() -> Finish {
        Finish {
            scale: SCALE,
            dust: rgb(0.55, 0.42, 0.26),
            dusty: 0.85,
            dust_height: 0.9,
            bare: rgb(0.36, 0.20, 0.12),
            reach: 1.5,
            grain: 1.05,
        }
    }
}

pub(super) const FLAT: Quat = Quat::IDENTITY;

/// Dark glass.
pub(super) fn glass(c: &mut Clay) -> &mut Clay {
    c.stuff(Slot::Glass, rgb(0.05, 0.08, 0.10), 0.0)
}

/// Near-black steel: gun barrels, frames.
pub(super) fn gunmetal(c: &mut Clay) -> &mut Clay {
    c.metal(rgb(0.15, 0.15, 0.155))
}

/// Tracked running gear: a belt either side about `x`, `width` wide, over road wheels of radius
/// `r` at `zs` and end wheels `(z, y, radius)`.
pub(super) struct Tracks<'a> {
    pub x: f32,
    pub width: f32,
    pub r: f32,
    pub zs: &'a [f32],
    pub ends: &'a [(f32, f32, f32)],
    pub disc: Vec3,
}

pub(super) fn tracks(c: &mut Clay, t: &Tracks) {
    let y = t.r + 0.03 + t.width * 0.17;
    let mut wheels: Vec<_> = t.zs.iter().map(|&z| (z, y, t.r + 0.03)).collect();
    wheels.extend(t.ends.iter().map(|&(z, y, r)| (z, y, r + 0.03)));
    for side in [-1.0, 1.0] {
        c.belt(side * t.x, t.width, &wheels, rgb(0.24, 0.225, 0.21));
    }
    let face = t.x + t.width * 0.44;
    road_wheels(c, face, y, t.r, t.width * 0.84, t.zs, t.disc);
    for &(z, y, r) in t.ends {
        road_wheels(c, face, y, r, t.width * 0.84, &[z], t.disc);
    }
}

/// An axle at `z` with a tyre of radius `r` either side, their outer faces at `x`: chunky lugs,
/// a dished rim, a hub.
pub(super) fn axle(c: &mut Clay, x: f32, z: f32, r: f32, width: f32, rim: Vec3) {
    let y = r + 0.01;
    c.axle(r, |c| {
        c.both(|c| {
            c.stuff(Slot::Paint, rgb(0.095, 0.092, 0.088), 0.0);
            let tyre = [
                (0.0, r * 0.62),
                (0.0, r * 0.9),
                (width * 0.18, r),
                (width * 0.82, r),
                (width, r * 0.9),
                (width, r * 0.62),
                (0.0, r * 0.62),
            ];
            c.turned(v(x - width, y, z), Vec3::X, &tyre, 16);
            // Lugs across the tread, so the roll shows.
            for k in 0..8 {
                let a = k as f32 * TAU / 8.0;
                c.set(v(x - width / 2.0, y, z), Quat::from_rotation_x(a), |c| {
                    c.cuboid(v(0.0, r * 0.99, 0.0), v(width * 0.92, r * 0.1, r * 0.2));
                });
            }
            c.paint(rim);
            c.turned(
                v(x - 0.02, y, z),
                Vec3::X,
                &[(0.0, r * 0.64), (0.02, r * 0.58), (-width * 0.22, r * 0.45), (0.0, r * 0.24), (0.05, r * 0.2)],
                12,
            );
            for k in 0..4 {
                let a = (k as f32 + 0.5) * TAU / 4.0;
                c.cuboid(v(x - 0.03, y + a.sin() * r * 0.44, z + a.cos() * r * 0.44), v(0.05, r * 0.14, r * 0.14));
            }
        });
    });
}

/// A truck's cab: `w` wide from `z0` to `z1`, `y0` up to `y1`, its screen raked back, windows
/// all round, lamps and a bumper.
#[allow(clippy::too_many_arguments)]
pub(super) fn cab(c: &mut Clay, w: f32, z0: f32, z1: f32, y0: f32, y1: f32, bonnet: f32, tint: Vec3, trim: Vec3) {
    let x = w / 2.0;
    let sill = y0 + (y1 - y0) * 0.5;
    let front = z1 - bonnet;
    let rake = (y1 - sill) * 0.45;
    c.paint(tint);
    c.slab(-x, x, &[(z0, y0), (z1, y0), (z1, sill - 0.14), (front, sill), (z0, sill)]);
    // The greenhouse: pillars and roof as one, glass set into it.
    c.loft(
        &[v(-x, sill, z0), v(x, sill, z0), v(x, sill, front), v(-x, sill, front)],
        &[
            v(-x + 0.1, y1, z0 + 0.03),
            v(x - 0.1, y1, z0 + 0.03),
            v(x - 0.1, y1, front - rake),
            v(-x + 0.1, y1, front - rake),
        ],
    );
    let (high, mid) = (y1 - sill, (y1 + sill) / 2.0);
    glass(c);
    let lean = (rake / high).atan();
    c.set(v(0.0, mid, front - rake / 2.0), Quat::from_rotation_x(-lean), |c| {
        for s in [-1.0, 1.0] {
            c.cuboid(v(s * w * 0.215, 0.0, 0.0), v(w * 0.38, high * 0.78, 0.05));
        }
    });
    c.both(|c| {
        c.set(v(x - 0.05, mid, (z0 + front - rake * 0.6) / 2.0), Quat::from_rotation_z((0.1 / high).atan()), |c| {
            c.cuboid(Vec3::ZERO, v(0.05, high * 0.68, (front - z0 - rake) * 0.72));
        });
    });
    c.cuboid(v(0.0, mid, z0 + 0.01), v(w * 0.5, high * 0.5, 0.05));
    c.both(|c| headlight(c, v(x * 0.72, y0 + (sill - y0) * 0.52, z1 + 0.04), 0.1, trim));
    c.paint(trim);
    c.cuboid(v(0.0, y0 + 0.02, z1 + 0.1), v(w * 1.02, 0.2, 0.2));
    c.metal(rgb(0.1, 0.1, 0.1));
    for k in 0..4 {
        c.cuboid(v(0.0, y0 + 0.2 + k as f32 * 0.09, z1 + 0.02), v(w * 0.42, 0.045, 0.05));
    }
}

/// An aerial, `h` high.
pub(super) fn aerial(c: &mut Clay, at: Vec3, h: f32) {
    c.metal(rgb(0.1, 0.1, 0.1));
    c.turned(at, v(0.0, 1.0, -0.12), &[(0.0, 0.055), (0.1, 0.045), (0.12, 0.018), (h, 0.01)], 6);
}

/// A sandbag wall of `n` bags in two courses along `+X` from `at`.
pub(super) fn bags(c: &mut Clay, at: Vec3, n: u32, seed: u32) {
    for k in 0..2 * n - 1 {
        let up = k >= n;
        let x = if up { (k - n) as f32 + 0.5 } else { k as f32 } * 0.36;
        c.matte(gla::sack() * (0.82 + 0.3 * scatter(seed + k)));
        let q = Quat::from_rotation_y(0.3 * (scatter(seed + k + 50) - 0.5));
        c.lump(at + v(x, if up { 0.27 } else { 0.1 }, 0.0), q, v(0.42, 0.21, 0.34), 8);
    }
}

/// A steel drum along `dir`, `l` long.
pub(super) fn drum(c: &mut Clay, from: Vec3, dir: Vec3, l: f32, r: f32) {
    let ring = [
        (0.0, r * 0.9),
        (0.02, r),
        (l * 0.32, r),
        (l * 0.34, r * 1.07),
        (l * 0.37, r),
        (l * 0.65, r),
        (l * 0.67, r * 1.07),
        (l * 0.7, r),
        (l - 0.02, r),
        (l, r * 0.9),
    ];
    c.turned(from, dir, &ring, 14);
}

/// A tank's engine deck and driver: hatch, lamps and two grilles.
pub(super) fn deck(c: &mut Clay, y: f32, z_hatch: f32, z_engine: f32, w: f32, tint: Vec3, trim: Vec3) {
    hatch(c, v(0.0, y, z_hatch), 0.26, tint);
    c.both(|c| grille(c, v(w * 0.25, y + 0.01, z_engine), w * 0.42, 0.95, 7, trim));
}

/// Courses of bolted bricks on the glacis of `apa_vehicles`' chassis.
pub(super) fn bricks(c: &mut Clay, seed: u32) {
    c.set(v(0.0, 1.27, 2.3), Quat::from_rotation_x((0.45f32 / 1.4).atan()), |c| {
        for row in 0..2 {
            for col in 0..4 {
                let x = (col as f32 - 1.5) * 0.53;
                c.paint(apa::brick() * (0.84 + 0.3 * scatter(seed + row * 7 + col)));
                c.cuboid(v(x, 0.06, 0.38 - row as f32 * 0.42), v(0.49, 0.13, 0.38));
                c.metal(rgb(0.2, 0.2, 0.2)).cuboid(v(x, 0.14, 0.38 - row as f32 * 0.42), v(0.07, 0.03, 0.07));
            }
        }
    });
}

/// A flat band laid along `path`, `w` wide in the direction of `wide` and `t` thick: straps,
/// slings, mudguards, a stripe over a helmet.
pub(super) fn strap(c: &mut Clay, path: &[Vec3], wide: Vec3, w: f32, t: f32) {
    for s in path.windows(2) {
        let along = (s[1] - s[0]).normalize();
        let x = (wide - along * wide.dot(along)).normalize() * w / 2.0;
        let up = along.cross(x).normalize() * t / 2.0;
        // A little long, so that no gap opens at a bend.
        let (a, b) = (s[0] - along * t * 0.3, s[1] + along * t * 0.3);
        c.loft(&[a - x - up, a + x - up, a + x + up, a - x + up], &[b - x - up, b + x - up, b + x + up, b - x + up]);
    }
}

/// The same band laid round something upright through the middle, its face turned outward.
pub(super) fn hug(c: &mut Clay, path: &[Vec3], w: f32, t: f32) {
    for s in path.windows(2) {
        let mid = (s[0] + s[1]) / 2.0;
        let out = mid - Vec3::Y * mid.y.min(1.85);
        strap(c, s, (s[1] - s[0]).cross(out).normalize(), w, t);
    }
}

/// A bar along Z from `z0` to `z1`, `w` by `h`, its long edges cut by `cut`.
pub(super) fn bar(c: &mut Clay, at: Vec3, (z0, z1): (f32, f32), (w, h): (f32, f32), cut: f32) {
    let o = super::yard::oct([-w / 2.0, w / 2.0, -h / 2.0, h / 2.0], cut);
    let end = |z: f32| o.map(|(x, y)| at + v(x, y, z));
    c.loft(&end(z0), &end(z1));
}
