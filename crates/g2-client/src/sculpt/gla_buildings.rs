//! The GLA's buildings: thick mud-brick walls, corrugated iron, awnings and scaffolding, and
//! whatever was lying about.

use super::factory::bay;
use super::kit::gla::*;
use super::kit::*;
use super::tanks::{turn, v};
use super::yard::*;
use super::*;

pub(super) fn wood() -> Vec3 {
    rgb(0.36, 0.25, 0.15)
}

/// Iron sheets are never two alike.
fn scrap(k: u32) -> Vec3 {
    [rust(), blue(), tan(), green(), primer(), sand() * 0.8][(scatter(k) * 5.99) as usize]
}

/// Ground beaten flat, not a slab: a low mound with a ragged edge.
pub(super) fn ground(c: &mut Clay, h: f32) {
    c.speck = 0.9;
    c.bevel = 0.06;
    let edge: Vec<_> = (0..16)
        .map(|k| {
            let a = k as f32 * TAU / 16.0;
            let (s, z) = a.sin_cos();
            let square = 1.0 / s.abs().max(z.abs()).max(0.78);
            let r = h * square * (0.93 + 0.07 * scatter(k * 13 + 5));
            (s * r, z * r)
        })
        .collect();
    c.matte(rgb(0.46, 0.36, 0.23)).plan(0.0, G, 0.35, &edge);
    c.bevel = 0.04;
}

/// A mud-brick block, its walls leaning in, with a parapet and beam ends under it. Returns the
/// height of its roof.
pub(super) fn mud(c: &mut Clay, r: [f32; 4], y0: f32, y1: f32, lean: f32) -> f32 {
    let top = grown(r, -lean);
    c.bevel = 0.12;
    clad(c).tapered(y0 - 0.02, r, y1, top);
    c.matte(tan() * 0.9);
    rim(c, &oct(grown(top, -0.1), 0.01), y1 - 0.1, 0.5, 0.34);
    c.matte(rgb(0.50, 0.40, 0.27));
    let deck = grown(top, -0.2);
    c.tapered(y1 - 0.05, deck, y1 + 0.05, deck);
    c.bevel = 0.02;
    c.matte(wood());
    for side in 0..4 {
        wall(c, top, side, |c, len| {
            let n = (len / 1.1).max(1.0) as usize;
            for k in 0..n {
                let x = ((k as f32 + 0.5) / n as f32 - 0.5) * len;
                c.cuboid(v(x, y1 - 0.35, 0.12), v(0.16, 0.16, 0.45));
            }
        });
    }
    c.bevel = 0.04;
    y1 + 0.05
}

/// A small deep window with a wooden lintel, sometimes lit.
pub(super) fn window(c: &mut Clay, x: f32, y: f32, seed: u32) {
    c.matte(rgb(0.06, 0.05, 0.04)).cuboid(v(x, y, 0.02), v(0.6, 0.8, 0.14));
    if scatter(seed) > 0.5 {
        c.glow().cuboid(v(x, y, 0.06), v(0.42, 0.55, 0.12));
    }
    c.matte(wood());
    c.cuboid(v(x, y + 0.48, 0.06), v(0.95, 0.16, 0.22));
    c.cuboid(v(x, y - 0.44, 0.06), v(0.8, 0.1, 0.22));
}

/// A plank door under a lintel.
fn planks(c: &mut Clay, x: f32, w: f32, h: f32) {
    let n = (w / 0.32) as usize;
    for k in 0..n {
        c.matte(wood() * (0.75 + 0.5 * scatter(k as u32 + 60)));
        c.cuboid(v(x + ((k as f32 + 0.5) / n as f32 - 0.5) * w, G + h / 2.0, 0.06), v(w / n as f32 - 0.03, h, 0.12));
    }
    c.matte(wood() * 0.7);
    c.cuboid(v(x, G + h + 0.12, 0.1), v(w + 0.6, 0.26, 0.34));
    c.metal(rust());
    for y in [0.25, 0.75] {
        c.cuboid(v(x, G + h * y, 0.13), v(w, 0.09, 0.05));
    }
}

/// A cloth awning between two posts and a wall: `at` the middle of its back edge, `w` wide and
/// `d` deep, falling by `drop`; stripes of the owner's colour if `team`.
#[allow(clippy::too_many_arguments)]
pub(super) fn awning(c: &mut Clay, at: Vec3, yaw: f32, w: f32, d: f32, drop: f32, tint: Vec3, team: bool) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        c.matte(wood());
        for s in [-1.0, 1.0] {
            c.rod(v(s * (w / 2.0 - 0.1), G - at.y, d - 0.1), v(s * (w / 2.0 - 0.1), -drop, d - 0.1), 0.06, 5);
        }
        let n = (w / 0.7) as usize;
        for k in 0..n {
            let (a, b) = (w * (k as f32 / n as f32 - 0.5), w * ((k + 1) as f32 / n as f32 - 0.5));
            if team && k % 2 == 0 {
                c.team();
            } else {
                c.matte(tint);
            }
            sheet(c, [v(a, 0.0, 0.0), v(a, -drop, d), v(b, -drop, d), v(b, 0.0, 0.0)], 0.05);
            sheet(
                c,
                [v(a, -drop, d), v(a, -drop - 0.24, d + 0.04), v(b, -drop - 0.24, d + 0.04), v(b, -drop, d)],
                0.04,
            );
        }
    });
}

/// A scaffold of poles, `w` by `d` and `h` high, with a plank floor on top.
pub(super) fn scaffold(c: &mut Clay, at: Vec3, w: f32, d: f32, h: f32) {
    c.matte(wood());
    let foot = [(-w, -d), (w, -d), (w, d), (-w, d)].map(|(x, z)| at + v(x / 2.0, 0.0, z / 2.0));
    for k in 0..4 {
        let (p, q) = (foot[k], foot[(k + 1) % 4]);
        c.rod(p, p + Vec3::Y * (h + 0.9), 0.08, 5);
        c.rod(p + Vec3::Y * h * 0.1, q + Vec3::Y * h * 0.9, 0.05, 4);
        c.rod(p + Vec3::Y * (h + 0.8), q + Vec3::Y * (h + 0.8), 0.05, 4);
    }
    let n = (w / 0.4) as usize;
    for k in 0..n {
        c.matte(wood() * (0.8 + 0.5 * scatter(k as u32 + 9)));
        let x = ((k as f32 + 0.5) / n as f32 - 0.5) * w;
        c.cuboid(at + v(x, h, 0.0), v(w / n as f32 - 0.03, 0.08, d + 0.2));
    }
}

/// A ridge tent, `l` long and `w` wide, open in front, its cloth sagging between the poles and
/// pulled out by its ropes, a stripe of the owner's colour over it.
fn tent(c: &mut Clay, at: Vec3, yaw: f32, w: f32, l: f32, h: f32, tint: Vec3) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        let (x, z) = (w / 2.0, l / 2.0);
        // `t` from the ridge to the ground, `u` along it.
        let cloth = |s: f32, u: f32, t: f32| {
            let along = (u - 0.5) * l;
            let sag = 0.16 * h * (u * PI).sin().powi(2);
            let out = x * (0.16 * t + 0.84 * t.powf(1.25));
            let tug = 0.07 * (u * PI * 4.0).cos() * t * t;
            v(
                s * (out + tug),
                (h - sag * (1.0 - t)) * (1.0 - t).powf(1.12) + 0.035 * (along * 6.0 + t * 5.0).sin() * t * (1.0 - t),
                along * (1.0 + 0.04 * t),
            )
        };
        for s in [-1.0f32, 1.0] {
            for (a, b, team) in [(0.0, 0.3, false), (0.3, 0.7, true), (0.7, 1.0, false)] {
                if team {
                    c.team();
                } else {
                    c.matte(tint);
                }
                c.sheet((4, 7), 0.05, |u, t| cloth(s, a + (b - a) * u, t));
            }
            // A flap thrown back at the mouth.
            c.matte(tint * 0.88);
            c.sheet((4, 6), 0.04, |u, t| {
                let edge = cloth(s, 1.0, 0.12 + 0.88 * t);
                let inward = (1.0 - u) * 0.62 * t;
                edge - v(s * inward * x, 0.0, 0.04 + 0.12 * (u * 9.0).sin() * t)
            });
            c.matte(sack() * 0.8);
            for k in 0..4 {
                let u = 0.02 + k as f32 * 0.32;
                let foot = cloth(s, u, 1.0) + v(s * 0.55, 0.0, 0.0);
                c.rod(cloth(s, u, 0.55), foot, 0.02, 4);
                c.matte(wood()).rod(foot - v(s * 0.05, 0.05, 0.0), foot + v(s * 0.06, 0.2, 0.0), 0.04, 5);
                c.matte(sack() * 0.8);
            }
        }
        c.matte(tint * 0.7);
        bay(c, -z + 0.02, -z + 0.08, &[(-x, 0.0), (x, 0.0), (x * 0.4, h * 0.5), (0.0, h * 0.98), (-x * 0.4, h * 0.5)]);
        c.matte(rgb(0.05, 0.04, 0.03));
        let hole = [(-x * 0.85, 0.0), (x * 0.85, 0.0), (x * 0.36, h * 0.48), (0.0, h * 0.86), (-x * 0.36, h * 0.48)];
        bay(c, -z * 0.2, -z * 0.2 + 0.05, &hole);
        // A rug and bedding inside the mouth.
        c.matte(primer()).cuboid(v(0.0, 0.03, z * 0.45), v(w * 0.42, 0.05, l * 0.5));
        c.matte(sack()).cuboid(v(-w * 0.2, 0.14, z * 0.2), v(0.55, 0.2, 1.1));
        c.matte(wood());
        for z in [-z + 0.1, z] {
            c.rod(v(0.0, 0.0, z), v(0.0, h + 0.3, z), 0.06, 6);
        }
    });
}

/// A broad black-tent kind of thing: strips of cloth over two tall poles and a ring of short
/// ones, walls hung round three sides, carpets and boxes under the open front.
fn pavilion(c: &mut Clay, at: Vec3, yaw: f32, w: f32, l: f32, h: f32) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        let (x, z) = (w / 2.0, l / 2.0);
        let (eave, n) = (1.5, 11);
        let poles = [-0.42 * x, 0.42 * x];
        let roof = |px: f32, pz: f32| {
            let near = poles.map(|p| {
                let d = v((px - p) / x, 0.0, pz / z).length();
                (1.0 - d).max(0.0).powf(1.35)
            });
            let lift = near[0].max(near[1]) + 0.35 * near[0].min(near[1]);
            let edge = (px / x).abs().max((pz / z).abs());
            // Between the short poles the hem hangs.
            let hem = 0.13 * (0.5 - 0.5 * ((px / x + 1.0) * PI * 4.0).cos()) * (pz / z).abs().powi(6);
            eave + (h - eave) * lift - 0.18 * edge.powi(4) - hem + 0.03 * (px * 3.0 + pz * 2.0).sin()
        };
        for k in 0..n {
            match k {
                2 | 5 | 8 => c.team(),
                _ if k % 2 == 0 => c.matte(tan() * 0.95),
                _ => c.matte(sack() * 0.72),
            };
            c.sheet((2, 12), 0.05, |u, t| {
                let (px, pz) = (((k as f32 + u) / n as f32 * 2.0 - 1.0) * x, (t * 2.0 - 1.0) * z);
                v(px, roof(px, pz), pz)
            });
        }
        // The walls, hung in folds; the front stands open but for a curtain at each end.
        let wall = |c: &mut Clay, a: (f32, f32), b: (f32, f32), steps: usize, tint: Vec3| {
            c.matte(tint);
            c.sheet((steps, 3), 0.04, |u, t| {
                let (px, pz) = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
                let fold = 0.07 * (u * steps as f32 * 1.9).sin() * (0.3 + t);
                let out = v(px / x, 0.0, pz / z).normalize_or_zero();
                v(px, (roof(px, pz) - 0.03) * (1.0 - t), pz) + out * (fold + 0.12 * t)
            });
        };
        let (px, pz) = (x * 0.97, z * 0.97);
        wall(c, (-px, -pz), (px, -pz), 22, tan() * 0.8);
        wall(c, (-px, -pz), (-px, pz), 14, sack() * 0.8);
        wall(c, (px, -pz), (px, pz), 14, sack() * 0.8);
        wall(c, (-px, pz), (-px * 0.72, pz), 5, tan() * 0.85);
        wall(c, (px * 0.72, pz), (px, pz), 5, tan() * 0.85);
        c.matte(rgb(0.07, 0.055, 0.04)).cuboid(v(0.0, 0.8, -z * 0.35), v(w * 0.9, 1.5, 0.06));
        c.matte(wood());
        for p in poles {
            c.rod(v(p, 0.0, 0.0), v(p, h + 0.45, 0.0), 0.08, 7);
        }
        for k in 0..5 {
            let p = (k as f32 / 2.0 - 1.0) * px;
            for s in [-1.0, 1.0] {
                c.matte(wood()).rod(v(p, 0.0, s * pz), v(p, roof(p, s * pz) + 0.2, s * pz), 0.05, 5);
                let peg = v(p * 1.06, 0.0, s * (z + 0.85));
                c.matte(sack() * 0.8).rod(v(p, roof(p, s * pz) + 0.1, s * pz), peg, 0.02, 4);
                c.matte(wood()).rod(peg - Vec3::Y * 0.05, peg + v(0.0, 0.2, s * 0.05), 0.04, 5);
            }
        }
        for (k, (x, t)) in [(-1.25, primer()), (0.2, blue() * 0.7), (1.5, rust())].into_iter().enumerate() {
            c.matte(t).set(v(x, 0.03, z * 0.55), turn(0.1 * k as f32 - 0.1, 0.0, 0.0), |c| {
                c.cuboid(Vec3::ZERO, v(1.15, 0.05, 1.7));
                c.matte(tan()).cuboid(v(0.0, 0.02, 0.0), v(0.7, 0.04, 1.2));
            });
        }
        goods(c, v(-1.3, 0.05, 0.1), 4, 71);
        goods(c, v(1.4, 0.05, 0.1), 5, 75);
    });
}

/// Rugs, sacks and boxes in a heap.
pub(super) fn goods(c: &mut Clay, at: Vec3, n: u32, seed: u32) {
    for k in 0..n {
        let a = k as f32 * 2.4;
        let r = 0.28 * (k as f32).sqrt();
        let p = at + v(a.sin() * r, 0.0, a.cos() * r);
        if scatter(seed + k) > 0.45 {
            let s = 0.4 + 0.3 * scatter(seed + k + 40);
            crate_(c, p, a, s, [wood() * 1.4, green(), tan()][k as usize % 3]);
        } else {
            c.matte(sack() * (0.8 + 0.3 * scatter(seed + k + 80)));
            c.lump(p + v(0.0, 0.24, 0.0), turn(a, 0.0, 0.2), v(0.6, 0.5, 0.45), 8);
        }
    }
}

/// The command center: a walled keep of mud brick with an iron-clad tower, radio masts, an
/// awning over the gate and sandbagged roofs.
pub(super) fn command_center(c: &mut Clay) -> Finish {
    ground(c, 9.5);
    // The yard wall with its breaches filled by containers.
    c.bevel = 0.1;
    for (r, h) in [
        ([-8.6, -7.9, -8.2, 6.6], 2.2),
        ([-8.6, -3.0, 6.0, 6.7], 2.2),
        ([3.0, 8.6, 6.0, 6.7], 2.0),
        ([7.9, 8.6, -1.0, 6.6], 2.0),
    ] {
        clad(c).tapered(0.1, r, h, grown(r, -0.1));
        c.matte(tan() * 0.85).tapered(h - 0.05, grown(r, 0.05), h + 0.18, grown(r, -0.05));
    }
    c.bevel = 0.04;
    container(c, v(8.1, G, -3.4), 0.05, 4.2, rust());
    container(c, v(8.0, G + 1.5, -3.6), -0.04, 4.2, blue());
    let keep = [-6.8, 5.4, -7.6, 1.8];
    let low = mud(c, keep, 0.1, 4.6, 0.45);
    wall(c, keep, 0, |c, _| {
        c.set(v(0.0, 0.0, -0.1), FLAT, |c| {
            planks(c, 0.6, 3.0, 2.6);
            for (x, s) in [(-4.4, 1), (-2.6, 2), (3.6, 3), (5.0, 4)] {
                window(c, x, 2.5, s);
            }
        });
    });
    for side in [1, 2, 3] {
        wall(c, keep, side, |c, len| {
            c.set(v(0.0, 0.0, -0.22), FLAT, |c| {
                for k in 0..4 {
                    window(c, (k as f32 - 1.5) * len / 4.6, 2.9, k * 3 + side as u32 * 17);
                }
            });
        });
    }
    awning(c, v(-0.1, 3.5, 1.7), 0.0, 5.0, 3.0, 0.8, sack(), true);
    // The tower: brick below, sheets of iron nailed on above, a covered lookout.
    let tower = [-6.0, -1.8, -6.8, -2.6];
    let mid = mud(c, tower, low - 0.1, 7.6, 0.25);
    for side in 0..4 {
        wall(c, tower, side, |c, _| {
            for k in 0..3u32 {
                let seed = side as u32 * 9 + k;
                c.paint(scrap(seed));
                c.set(
                    v((k as f32 - 1.0) * 1.15, 5.9 + 0.3 * scatter(seed + 3), -0.02),
                    turn(0.0, 0.0, 0.14 * (scatter(seed + 8) - 0.5)),
                    |c| {
                        c.cuboid(Vec3::ZERO, v(1.05, 1.5, 0.08));
                        c.paint(scrap(seed) * 0.8);
                        for x in [-0.35, 0.0, 0.35] {
                            c.cuboid(v(x, 0.0, 0.05), v(0.08, 1.46, 0.05));
                        }
                    },
                );
            }
        });
    }
    c.matte(wood());
    for (x, z) in [(-5.5, -6.3), (-2.3, -6.3), (-2.3, -3.1), (-5.5, -3.1)] {
        c.rod(v(x, mid, z), v(x, mid + 1.9, z), 0.1, 6);
    }
    c.team();
    sheet(
        c,
        [v(-6.1, mid + 1.7, -2.5), v(-1.7, mid + 1.7, -2.5), v(-1.7, mid + 2.2, -6.9), v(-6.1, mid + 2.2, -6.9)],
        0.12,
    );
    for (x, yaw, n) in [(-5.4, 0.0, 9), (-1.95, PI / 2.0, 9)] {
        c.set(v(x, mid, -2.95), turn(yaw, 0.0, 0.0), |c| bags(c, Vec3::ZERO, n, 71));
    }
    lattice(c, v(3.6, low, -5.8), 1.0, 0.4, 5.4, 6);
    aerial(c, v(3.6, low + 5.4, -5.8), 1.8);
    dish(c, v(3.4, low, -1.0), 1.3, tan(), 0.6);
    // The rest of the roof: an awning, bags along the front, a water tank, a generator.
    awning(c, v(0.4, low + 1.9, -6.6), 0.0, 3.0, 2.4, 0.4, tan(), false);
    bags(c, v(0.0, low, 0.9), 12, 23);
    vessel(c, v(1.2, low, -2.6), 0.75, 1.2, blue(), rust());
    crate_(c, v(-5.2, low, -0.6), 0.2, 1.0, green());
    crate_(c, v(-4.0, low, -0.4), -0.2, 0.8, wood() * 1.4);
    // The yard.
    scaffold(c, v(-6.2, G, 4.0), 2.4, 2.0, 2.4);
    goods(c, v(5.4, G, 4.2), 9, 11);
    goods(c, v(-3.2, G, 4.6), 5, 29);
    for (x, z, t) in [(6.9, 3.6, rust()), (7.1, 2.8, blue()), (6.3, 2.9, primer())] {
        barrel(c, x, z, t);
    }
    bags(c, v(-2.7, G, 8.0), 6, 3);
    bags(c, v(1.0, G, 8.0), 6, 5);
    flag(c, v(3.3, G, 7.4), 6.0);
    done(finish())
}

/// The supply stash: heaps under awnings round a shed, a hoist to unload with.
pub(super) fn stash(c: &mut Clay) -> Finish {
    ground(c, 5.7);
    let shed = [-4.9, 1.4, -5.0, -1.2];
    let top = mud(c, shed, 0.1, 3.0, 0.25);
    wall(c, shed, 0, |c, _| {
        c.set(v(0.0, 0.0, -0.06), FLAT, |c| {
            planks(c, -1.3, 2.4, 2.0);
            window(c, 1.7, 1.8, 4);
        });
    });
    iron(
        c,
        [v(-4.9, top + 0.9, -5.0), v(-4.9, top + 0.4, -1.0), v(-1.9, top + 0.4, -1.0), v(-1.9, top + 0.9, -5.0)],
        rust(),
    );
    iron(
        c,
        [v(-1.7, top + 0.8, -5.1), v(-1.7, top + 0.35, -1.1), v(1.4, top + 0.35, -1.1), v(1.4, top + 0.8, -5.1)],
        blue(),
    );
    c.team();
    sheet(
        c,
        [v(-3.6, top + 0.72, -3.0), v(-3.6, top + 0.57, -1.7), v(0.2, top + 0.57, -1.7), v(0.2, top + 0.72, -3.0)],
        0.06,
    );
    c.matte(wood());
    for (x, z) in [(-4.6, -4.7), (-4.6, -1.4), (-1.8, -4.7), (-1.8, -1.4), (1.1, -4.7), (1.1, -1.4)] {
        c.rod(v(x, top, z), v(x, top + 0.75, z), 0.09, 5);
    }
    awning(c, v(-3.1, 2.7, -1.1), 0.0, 3.6, 2.6, 0.6, sack(), true);
    awning(c, v(3.6, 2.8, -4.4), 0.0, 3.2, 3.0, 0.5, tan(), true);
    c.matte(wood());
    for x in [2.1, 5.1] {
        c.rod(v(x, G, -4.3), v(x, 2.8, -4.3), 0.07, 5);
    }
    goods(c, v(3.6, G, -3.0), 12, 7);
    goods(c, v(-3.3, G, 0.6), 8, 19);
    container(c, v(4.5, G, 1.6), 0.12, 3.2, green());
    container(c, v(-4.3, G, 3.6), PI / 2.0 - 0.1, 2.6, primer());
    // The hoist: a tripod of poles with a sling.
    let peak = v(0.9, 4.2, 2.2);
    c.matte(wood());
    for (x, z) in [(-0.9, 1.0), (2.6, 1.2), (0.9, 4.2)] {
        c.rod(v(x, G, z), peak + (peak - v(x, G, z)).normalize() * 0.3, 0.1, 6);
    }
    c.metal(rgb(0.15, 0.13, 0.12)).rod(peak, peak - Vec3::Y * 1.6, 0.03, 4);
    crate_(c, peak - Vec3::Y * 2.6, 0.5, 1.1, wood() * 1.4);
    crate_(c, v(0.9, G, 2.2), 0.2, 1.2, green());
    for (x, z, t) in [(2.6, 4.4, blue()), (3.3, 4.1, rust()), (3.1, 4.9, tan())] {
        barrel(c, x, z, t);
    }
    bags(c, v(-1.6, G, 5.2), 5, 13);
    aerial(c, v(-4.5, top, -4.6), 2.4);
    done(finish())
}

/// The barracks: a camp. A great striped tent and two small ones round a fire, a mud hut with a
/// dome, a lookout on stilts, and the ground where recruits are taught to shoot.
pub(super) fn barracks(c: &mut Clay) -> Finish {
    ground(c, 7.0);
    pavilion(c, v(-1.9, G, -4.0), 0.06, 6.4, 4.4, 3.6);
    tent(c, v(4.6, G, -3.6), -0.45, 3.2, 4.2, 2.6, tan());
    tent(c, v(-5.2, G, 0.6), 1.25, 2.6, 3.2, 2.1, sack());

    // The hut: thick walls, a dome, a striped awning over its door, a dish and a water butt.
    let hut = [2.7, 6.1, 0.9, 4.0];
    let top = mud(c, hut, G, 2.7, 0.22);
    let mid = v((hut[0] + hut[1]) / 2.0, top, (hut[2] + hut[3]) / 2.0);
    clad(c);
    let dome = [(0.0, 1.22), (0.16, 1.2), (0.5, 1.08), (0.82, 0.8), (1.02, 0.42), (1.08, 0.0)];
    c.turned(mid - v(0.25, 0.02, 0.1), Vec3::Y, &dome, 22);
    c.matte(wood()).rod(mid + v(-0.25, 1.0, -0.1), mid + v(-0.25, 1.75, -0.1), 0.04, 5);
    c.team().turned(mid + v(-0.25, 1.05, -0.1), Vec3::Y, &[(0.0, 0.34), (0.1, 0.26), (0.18, 0.1)], 14);
    wall(c, hut, 0, |c, _| {
        c.set(v(0.0, 0.0, -0.1), FLAT, |c| {
            planks(c, -0.45, 1.05, 1.75);
            window(c, 0.95, 1.6, 203);
        });
    });
    wall(c, hut, 1, |c, _| c.set(v(0.0, 0.0, -0.1), FLAT, |c| window(c, 0.4, 1.6, 207)));
    wall(c, hut, 3, |c, _| c.set(v(0.0, 0.0, -0.1), FLAT, |c| window(c, 0.0, 1.6, 209)));
    awning(c, v(mid.x - 0.2, 2.35, hut[3] - 0.1), 0.0, 2.9, 1.25, 0.35, tan(), true);
    // Where the render has come away, the bricks show.
    for (k, (x, y)) in [(1.35, 0.85), (-1.45, 1.9), (1.4, 2.1)].into_iter().enumerate() {
        for j in 0..6u32 {
            let p =
                v(mid.x + x + (j % 3) as f32 * 0.17 - 0.17, y + (j / 3) as f32 * 0.13, hut[3] - 0.02 - (y - G) * 0.09);
            c.matte(rgb(0.46, 0.32, 0.20) * (0.8 + 0.4 * scatter(k as u32 * 9 + j)));
            c.cuboid(p, v(0.15, 0.1, 0.1));
        }
    }
    dish(c, mid + v(1.05, 0.1, -0.9), 0.42, tan(), 0.5);
    c.paint(blue()).turned(v(6.55, G, 1.5), Vec3::Y, &[(0.0, 0.42), (0.9, 0.42), (1.0, 0.36), (1.02, 0.0)], 14);
    c.metal(rust());
    hoop(c, v(6.55, G + 0.3, 1.5), Vec3::Y, 0.46, 0.06);
    c.matte(wood());
    for s in [-0.2, 0.2] {
        c.rod(v(hut[0] - 0.75, G, 2.2 + s), v(hut[0] + 0.15, 3.1, 2.2 + s), 0.05, 5);
    }
    if !c.far {
        for k in 0..7 {
            let t = (k as f32 + 0.7) / 7.6;
            let p = v(hut[0] - 0.75, G, 2.2).lerp(v(hut[0] + 0.15, 3.1, 2.2), t);
            c.rod(p - Vec3::Z * 0.22, p + Vec3::Z * 0.22, 0.03, 4);
        }
    }

    // The lookout: legs that lean, two floors of planks, bags, a patched iron roof.
    let at = v(-4.9, G, 4.3);
    c.matte(wood());
    let leg = |x: f32, z: f32, y: f32| at + v(x * (1.25 - 0.07 * y), y, z * (1.25 - 0.07 * y));
    let feet = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for k in 0..4 {
        let ((x, z), (x1, z1)) = (feet[k], feet[(k + 1) % 4]);
        c.rod(leg(x, z, 0.0), leg(x, z, 5.6), 0.1, 6);
        for (a, b) in [(0.15, 1.8), (1.9, 3.5)] {
            c.rod(leg(x, z, a), leg(x1, z1, b), 0.05, 5);
            c.rod(leg(x1, z1, a), leg(x, z, b), 0.05, 5);
        }
        for y in [1.85, 3.5, 4.5] {
            c.rod(leg(x, z, y), leg(x1, z1, y), 0.055, 5);
        }
    }
    for k in 0..8 {
        c.matte(wood() * (0.8 + 0.5 * scatter(k as u32 + 9)));
        let x = (k as f32 - 3.5) * 0.31;
        c.cuboid(at + v(x, 3.62, 0.06 * scatter(k as u32)), v(0.28, 0.08, 2.5));
    }
    c.set(at + v(-0.9, 3.68, 1.05), FLAT, |c| bags(c, Vec3::ZERO, 6, 15));
    for s in [-1.05, 1.05] {
        c.set(at + v(s, 3.68, 0.85), turn(PI / 2.0, 0.0, 0.0), |c| bags(c, Vec3::ZERO, 5, 25));
    }
    let y = 5.95;
    for (k, x) in [-0.96, 0.0, 0.96].into_iter().enumerate() {
        let lift = 0.05 * (k % 2) as f32;
        iron(
            c,
            [
                at + v(x - 0.5, y + lift, 1.55),
                at + v(x - 0.5, y - 0.5 + lift, -1.5),
                at + v(x + 0.5, y - 0.5 + lift, -1.45),
                at + v(x + 0.5, y + lift, 1.45 + 0.2 * lift),
            ],
            [rust(), tan() * 0.8, primer()][k],
        );
    }
    c.team();
    c.sheet((6, 3), 0.03, |u, t| {
        at + v(-1.1 + 2.2 * u, 4.55 - 0.72 * t, 1.12 + 0.05 * (u * 14.0).sin() * t) - Vec3::Y * 0.07 * (u * PI).sin()
    });
    gunmetal(c).cuboid(at + v(0.0, 4.32, 0.75), v(0.12, 0.17, 0.6));
    c.rod(at + v(0.0, 4.34, 1.0), at + v(0.0, 4.36, 2.15), 0.045, 7);
    c.paint(green()).cuboid(at + v(0.16, 4.27, 0.8), v(0.18, 0.2, 0.28));
    c.matte(wood());
    for s in [-0.2, 0.2] {
        c.rod(at + v(1.95, 0.0, s), at + v(1.05, 3.9, s), 0.05, 5);
    }
    if !c.far {
        for k in 0..9 {
            let t = (k as f32 + 0.7) / 9.6;
            let p = at + v(1.95 - 0.9 * t, 3.9 * t, 0.0);
            c.rod(p - Vec3::Z * 0.22, p + Vec3::Z * 0.22, 0.03, 4);
        }
    }

    // The fire: stones, logs burning down, a pot on three legs, more logs to sit on.
    let fire = v(-0.6, G, 0.9);
    for k in 0..10 {
        let a = k as f32 * TAU / 10.0;
        c.matte(rgb(0.38, 0.35, 0.31) * (0.8 + 0.4 * scatter(k)));
        c.lump(fire + v(a.sin() * 0.7, 0.05, a.cos() * 0.7), turn(a, 0.0, 0.0), v(0.36, 0.3, 0.3), 7);
    }
    c.matte(rgb(0.05, 0.04, 0.04)).turned(fire, Vec3::Y, &[(0.0, 0.6), (0.06, 0.5)], 10);
    for k in 0..4 {
        let a = k as f32 * 1.7;
        c.matte(wood() * 0.45).rod(
            fire + v(a.sin() * 0.45, 0.1, a.cos() * 0.45),
            fire + v(-a.sin() * 0.1, 0.32, -a.cos() * 0.1),
            0.075,
            6,
        );
    }
    let hook = fire + Vec3::Y * 1.65;
    c.metal(rgb(0.16, 0.14, 0.13));
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0 + 0.4;
        c.rod(fire + v(a.sin() * 0.95, 0.0, a.cos() * 0.95), hook, 0.035, 5);
    }
    c.rod(hook, fire + Vec3::Y * 0.95, 0.02, 4);
    c.turned(fire + Vec3::Y * 0.52, Vec3::Y, &[(0.0, 0.12), (0.06, 0.25), (0.26, 0.29), (0.4, 0.23), (0.42, 0.26)], 14);
    for (x, z, yaw) in [(-2.3, 1.1, 0.1), (1.0, 1.7, -0.5), (-0.9, 2.6, 1.4)] {
        c.set(v(x, G + 0.18, z), turn(yaw, 0.0, 0.0), |c| {
            c.matte(wood() * 0.8).rod(v(0.0, 0.0, -0.8), v(0.0, 0.0, 0.8), 0.19, 9);
            c.matte(tan() * 0.9);
            for z in [-0.81, 0.78] {
                c.rod(v(0.0, 0.0, z), v(0.0, 0.0, z + 0.03), 0.16, 9);
            }
        });
    }

    // Targets on trestles, a rail to fire from, a rack of rifles.
    for (k, x) in [-1.9, -0.7, 0.5].into_iter().enumerate() {
        c.set(v(x, G, 5.9), turn(0.12 * (k as f32 - 1.0), 0.0, 0.0), |c| {
            c.matte(wood());
            for s in [-0.3, 0.3] {
                c.rod(v(s, 0.0, 0.12), v(s * 0.6, 1.95, -0.02), 0.045, 5);
            }
            c.rod(v(0.0, 0.0, -0.6), v(0.0, 1.7, -0.02), 0.04, 5);
            for (r, team) in [(0.46, false), (0.33, true), (0.2, false), (0.09, true)] {
                if team {
                    c.team();
                } else {
                    c.matte(sack());
                }
                let z = 0.05 + (0.5 - r) * 0.12;
                c.turned(v(0.0, 1.25 + 0.08 * k as f32, z), Vec3::Z, &[(0.0, r), (0.04, r)], 16);
            }
        });
    }
    c.set(v(2.1, G, 5.2), turn(-0.7, 0.0, 0.0), |c| {
        c.matte(wood());
        c.cuboid(v(0.0, 0.1, 0.0), v(1.5, 0.1, 0.4));
        for x in [-0.72, 0.72] {
            c.rod(v(x, 0.0, -0.1), v(x, 1.1, -0.1), 0.05, 5);
        }
        c.rod(v(-0.8, 0.9, -0.1), v(0.8, 0.9, -0.1), 0.045, 5);
        for k in 0..5 {
            let x = -0.5 + k as f32 * 0.25;
            gunmetal(c).rod(v(x, 0.6, 0.02), v(x, 1.3, -0.12), 0.03, 5);
            c.matte(wood() * 0.7).cuboid(v(x, 0.4, 0.08), v(0.055, 0.5, 0.13));
        }
    });
    // Washing on a line, from the lookout to the small tent.
    let line = |t: f32| v(-6.1, G + 2.1, 3.2).lerp(v(-6.4, G + 1.9, -0.6), t) - Vec3::Y * 0.3 * (t * PI).sin();
    c.matte(sack()).wire(&(0..=6).map(|k| line(k as f32 / 6.0)).collect::<Vec<_>>(), 0.015, 4);
    for (k, t) in [0.15, 0.36, 0.55, 0.76].into_iter().enumerate() {
        c.matte([sand(), blue(), tan(), green()][k]);
        c.sheet((3, 3), 0.025, |u, d| line(t + 0.14 * u) - v(0.07 * (u * 5.0 + d * 3.0).sin() * d, 0.62 * d, 0.0));
    }
    bags(c, v(3.0, G, 6.0), 6, 33);
    c.set(v(5.3, G, 5.8), turn(0.9, 0.0, 0.0), |c| bags(c, Vec3::ZERO, 4, 35));
    goods(c, v(5.6, G, 4.75), 5, 61);
    barrel(c, 1.75, -1.6, rust());
    barrel(c, 2.45, -1.25, blue());
    flag(c, v(1.5, G, 6.35), 5.6);
    done(finish())
}

/// The war factory: an open workshop under patched iron, a hulk half stripped inside, chimneys
/// and a scrap heap.
pub(super) fn war_factory(c: &mut Clay) -> Finish {
    ground(c, 8.1);
    drive(c, [-4.6, 2.6, 2.6, 7.6], 0.5);
    let back = [-7.0, 6.8, -7.2, -3.6];
    let low = mud(c, back, 0.1, 4.2, 0.3);
    for side in [1, 2, 3] {
        wall(c, back, side, |c, len| {
            c.set(v(0.0, 0.0, -0.16), FLAT, |c| {
                for k in 0..(len / 2.6) as u32 {
                    window(c, (k as f32 + 0.5) * 2.6 - len / 2.0, 2.5, k + side as u32 * 5);
                }
            });
        });
    }
    // The shed: posts, trusses and a roof of odd sheets with a hole where one blew off.
    let (l, r) = (-6.6, 4.4);
    for x in [l, -2.9, 0.8, r] {
        c.matte(wood() * 0.8);
        c.cuboid(v(x, 2.5, 2.8), v(0.4, 4.6, 0.4));
        c.cuboid(v(x, 2.5, -0.6), v(0.34, 4.6, 0.34));
        c.metal(rust() * 0.8);
        c.wire(&[v(x, 4.7, 3.3), v(x, 5.6, -1.0), v(x, 4.6, -4.0), v(x, 4.7, 3.3)], 0.09, 5);
        c.rod(v(x, 4.7, 0.6), v(x, 5.4, -0.6), 0.06, 4);
    }
    for k in 0..7u32 {
        let (a, b) = (l - 0.4 + k as f32 * 1.7, l - 0.4 + (k + 1) as f32 * 1.7 - 0.06);
        let lift = 0.05 * scatter(k + 21);
        iron(
            c,
            [v(a, 5.72 + lift, -1.0), v(a, 4.75 + lift, 3.6), v(b, 4.75 + lift, 3.6), v(b, 5.72 + lift, -1.0)],
            scrap(k + 31),
        );
        if k != 4 {
            iron(
                c,
                [v(a, 5.72 + lift, -1.0), v(a, 4.6 + lift, -4.3), v(b, 4.6 + lift, -4.3), v(b, 5.72 + lift, -1.0)],
                scrap(k + 51),
            );
        }
    }
    c.team();
    for x in [-4.9, 1.9] {
        sheet(c, [v(x, 5.68, -0.6), v(x, 4.98, 2.8), v(x + 1.8, 4.98, 2.8), v(x + 1.8, 5.68, -0.6)], 0.0 + 0.06);
    }
    c.set(v(-1.1, 4.45, 3.75), FLAT, |c| {
        for k in 0..6u32 {
            c.paint(scrap(k + 90)).cuboid(v(k as f32 * 1.1 - 2.75, 0.0, 0.02 * k as f32), v(1.05, 0.9, 0.07));
        }
        c.team().cuboid(v(0.0, 0.0, 0.16), v(3.4, 0.6, 0.06));
    });
    // Inside: a tank's hull up on blocks, its turret on a chain, lamps, a bench.
    c.paint(sand()).slab(-2.3, 0.3, &[(-2.4, 1.1), (2.0, 1.1), (2.6, 1.5), (1.4, 1.95), (-2.4, 1.9)]);
    c.matte(wood());
    for z in [-1.6, 1.2] {
        c.cuboid(v(-1.0, G + 0.35, z), v(2.9, 0.75, 0.35));
    }
    c.paint(rust());
    for x in [-2.6, 0.6] {
        for k in 0..5 {
            c.turned(v(x - 0.15, 1.15, -1.9 + k as f32 * 0.95), Vec3::X, &[(0.0, 0.4), (0.3, 0.4)], 12);
        }
    }
    c.metal(rgb(0.13, 0.12, 0.11)).rod(v(-1.0, 5.3, -0.3), v(-1.0, 3.7, -0.3), 0.04, 4);
    c.paint(green()).turned(v(-1.0, 3.0, -0.3), Vec3::Y, &[(0.0, 0.9), (0.5, 0.7), (0.7, 0.3)], 12);
    gunmetal(c).rod(v(-1.0, 3.3, 0.4), v(-1.0, 3.4, 2.7), 0.1, 8);
    c.glow();
    for x in [-5.0, 2.6] {
        c.cuboid(v(x, 4.3, 1.8), v(0.9, 0.1, 0.24));
    }
    c.matte(wood()).cuboid(v(-5.6, G + 0.8, -0.2), v(1.0, 0.14, 3.4));
    goods(c, v(-5.6, G + 0.86, -0.2), 4, 47);
    // Chimneys, an oil tank, the scrap heap.
    stack(c, v(4.9, low, -6.0), 0.36, 4.2, rust(), sand());
    stack(c, v(3.4, low, -6.0), 0.3, 3.4, rust(), sand());
    c.metal(rust()).wire(&[v(3.4, low + 0.9, -6.0), v(1.6, low + 0.9, -6.0), v(1.6, low - 0.4, -4.4)], 0.18, 7);
    c.set(v(6.5, G + 1.0, -1.6), FLAT, |c| {
        c.paint(primer());
        c.turned(v(0.0, 0.0, -1.5), Vec3::Z, &[(0.0, 0.3), (0.12, 0.8), (2.9, 0.8), (3.0, 0.3)], 14);
        c.matte(wood());
        for z in [-0.9, 0.9] {
            c.cuboid(v(0.0, -0.75, z), v(1.5, 0.5, 0.25));
        }
    });
    for k in 0..16u32 {
        let (a, d) = (k as f32 * 2.4, 0.33 * (k as f32).sqrt());
        let p = v(6.1 + a.sin() * d, G + 0.9 - d * 0.55, 3.6 + a.cos() * d);
        c.paint(scrap(k + 130));
        c.set(p, turn(a, scatter(k) - 0.5, scatter(k + 9) - 0.5), |c| {
            c.cuboid(Vec3::ZERO, v(0.5 + scatter(k + 2), 0.12 + 0.3 * scatter(k + 3), 0.9))
        });
    }
    c.set(v(6.0, G + 0.2, 6.2), turn(0.3, 0.0, 0.0), |c| {
        c.stuff(Slot::Paint, rgb(0.095, 0.092, 0.088), 0.0);
        for k in 0..4 {
            let ring = [(0.0, 0.3), (0.0, 0.52), (0.08, 0.6), (0.2, 0.6), (0.27, 0.52), (0.27, 0.3), (0.0, 0.3)];
            c.turned(v(0.04 * k as f32, k as f32 * 0.28 - 0.18, 0.0), Vec3::Y, &ring, 14);
        }
    });
    for (x, z, t) in [(3.6, 5.6, rust()), (4.3, 5.3, blue()), (-6.4, 4.6, green()), (-6.9, 5.2, rust())] {
        barrel(c, x, z, t);
    }
    bags(c, v(-7.2, G, 6.6), 5, 53);
    aerial(c, v(-6.2, low, -6.6), 3.0);
    done(finish())
}

/// The palace: high mud-brick walls stepping up round a court, arcades of timber, tiled
/// terraces, screens over the windows.
pub(super) fn tech_lab(c: &mut Clay) -> Finish {
    ground(c, 8.1);
    let tile = rgb(0.62, 0.28, 0.14);
    let teal = rgb(0.12, 0.36, 0.36);
    let base = [-7.0, 7.0, -7.0, 2.6];
    let low = mud(c, base, 0.1, 4.0, 0.35);
    for side in 0..4 {
        wall(c, base, side, |c, len| {
            c.set(v(0.0, 0.0, -0.14), FLAT, |c| {
                let n = (len / 2.0) as u32;
                for k in 0..n {
                    let x = (k as f32 + 0.5) * 2.0 - n as f32;
                    if side == 0 && x.abs() < 2.4 {
                        continue;
                    }
                    window(c, x, 2.5, k + side as u32 * 11 + 200);
                    c.paint(teal).cuboid(v(x, 3.35, -0.04), v(1.2, 0.22, 0.14));
                }
            });
        });
    }
    // The porch: a stepped front on four columns with the owner's cloth over it.
    c.stuff(Slot::Concrete, Vec3::splat(1.1), 0.2);
    for k in 0..3 {
        let d = k as f32 * 0.5;
        c.cuboid(v(0.0, G + 0.1 + k as f32 * 0.18, 4.6 - d / 2.0), v(6.4 - d, 0.2, 3.4 - d));
    }
    for x in [-2.5, -0.95, 0.95, 2.5] {
        c.matte(tan());
        c.turned(v(x, G + 0.6, 5.0), Vec3::Y, &[(0.0, 0.36), (0.2, 0.34), (0.25, 0.22), (2.3, 0.19), (2.5, 0.36)], 12);
        c.paint(teal);
        hoop(c, v(x, G + 2.6, 5.0), Vec3::Y, 0.28, 0.16);
    }
    c.matte(tan()).cuboid(v(0.0, 3.62, 3.9), v(6.2, 0.5, 2.9));
    c.team().cuboid(v(0.0, 3.92, 3.9), v(5.6, 0.12, 2.3));
    c.paint(tile).cuboid(v(0.0, 3.62, 5.37), v(5.8, 0.24, 0.08));
    c.set(v(0.0, 0.5, 2.45), FLAT, |c| planks(c, 0.0, 2.2, 2.2));
    // The middle storey and the tower over it, their corners built up into posts.
    let mid = [-4.6, 4.6, -6.2, -0.4];
    let up = mud(c, mid, low - 0.1, 7.0, 0.25);
    wall(c, mid, 0, |c, _| {
        for (k, x) in [-3.2, -1.6, 0.0, 1.6, 3.2].into_iter().enumerate() {
            c.set(v(x, 0.0, -0.1), FLAT, |c| {
                c.matte(rgb(0.05, 0.04, 0.03)).cuboid(v(0.0, 5.5, 0.0), v(0.95, 1.7, 0.16));
                if k % 2 == 0 {
                    c.glow().cuboid(v(0.0, 5.4, 0.04), v(0.7, 1.3, 0.14));
                }
                c.matte(wood());
                for s in [-0.25, 0.0, 0.25] {
                    c.cuboid(v(s, 5.5, 0.12), v(0.06, 1.7, 0.06));
                }
                for y in [5.1, 5.5, 5.9] {
                    c.cuboid(v(0.0, y, 0.12), v(0.95, 0.06, 0.06));
                }
                c.paint(teal).cuboid(v(0.0, 6.48, 0.06), v(1.3, 0.2, 0.2));
            });
        }
    });
    for side in [1, 2, 3] {
        wall(c, mid, side, |c, len| {
            c.set(v(0.0, 0.0, -0.12), FLAT, |c| {
                for k in 0..3 {
                    window(c, (k as f32 - 1.0) * len / 3.4, 5.6, k + side as u32 * 23);
                }
            });
        });
    }
    let tower = [-2.0, 2.0, -5.6, -1.8];
    let high = mud(c, tower, up - 0.1, 9.2, 0.2);
    for side in 0..4 {
        wall(c, tower, side, |c, _| {
            c.paint(teal).cuboid(v(0.0, 8.35, -0.05), v(3.2, 0.3, 0.14));
            c.set(v(0.0, 0.0, -0.08), FLAT, |c| window(c, 0.0, 7.75, side as u32 + 300));
        });
    }
    c.team();
    c.loft(
        &[v(-2.0, high + 0.35, -5.6), v(2.0, high + 0.35, -5.6), v(2.0, high + 0.35, -1.8), v(-2.0, high + 0.35, -1.8)],
        &[v(-0.2, high + 1.7, -3.9), v(0.2, high + 1.7, -3.9), v(0.2, high + 1.7, -3.5), v(-0.2, high + 1.7, -3.5)],
    );
    c.metal(rgb(0.62, 0.45, 0.16));
    c.turned(v(0.0, high + 1.65, -3.7), Vec3::Y, &[(0.0, 0.2), (0.15, 0.24), (0.4, 0.08), (0.9, 0.0)], 10);
    // Corner turrets on the wall, terraces with awnings, aerials nobody should see.
    for (x, z) in [(-6.4, 2.0), (6.4, 2.0), (-6.4, -6.4), (6.4, -6.4)] {
        c.bevel = 0.08;
        clad(c).turned(v(x, 0.1, z), Vec3::Y, &[(0.0, 1.2), (4.9, 0.95), (4.95, 1.1), (5.3, 1.1)], 14);
        c.paint(tile).turned(v(x, 5.35, z), Vec3::Y, &[(0.0, 1.25), (0.9, 0.12), (1.1, 0.0)], 14);
    }
    c.bevel = 0.04;
    awning(c, v(-5.9, low + 1.8, -5.0), PI / 2.0 * 0.0, 1.9, 3.4, 0.4, sack(), true);
    awning(c, v(5.7, low + 1.8, -5.0), 0.0, 1.9, 3.4, 0.4, sack(), true);
    goods(c, v(-5.8, low, -2.6), 4, 83);
    dish(c, v(5.6, low, 0.6), 0.7, tan(), 0.8);
    aerial(c, v(3.6, up, -5.6), 2.6);
    aerial(c, v(-3.6, up, -5.4), 2.0);
    // Palms in tubs and a strip of water before the steps.
    for x in [-5.0, 5.0] {
        c.matte(tile).turned(v(x, G, 5.2), Vec3::Y, &[(0.0, 0.5), (0.6, 0.65), (0.62, 0.5)], 12);
        c.matte(wood());
        let top = v(x + 0.25, 3.7, 5.3);
        c.wire(&[v(x, G + 0.5, 5.2), v(x + 0.1, 2.2, 5.2), top], 0.13, 7);
        c.matte(rgb(0.17, 0.28, 0.10));
        for k in 0..8 {
            let a = k as f32 * TAU / 8.0;
            let out = v(a.sin(), 0.0, a.cos());
            let side = v(a.cos(), 0.0, -a.sin()) * 0.22;
            let knee = top + out * 0.8 + Vec3::Y * 0.3;
            sheet(c, [top - side * 0.4, knee - side, knee + side, top + side * 0.4], 0.03);
            let tip = top + out * 1.6 - Vec3::Y * 0.3;
            sheet(c, [knee - side, tip - side * 0.2, tip + side * 0.2, knee + side], 0.03);
        }
    }
    c.stuff(Slot::Concrete, Vec3::ONE, 0.2);
    rim(c, &oct([-2.2, 2.2, 6.7, 7.5], 0.05), G - 0.02, 0.22, 0.2);
    glass(c).cuboid(v(0.0, G + 0.05, 7.1), v(4.2, 0.1, 0.7));
    done(finish())
}

/// The black market: stalls under striped awnings round a parked van, a mast of dishes, a sign.
pub(super) fn black_market(c: &mut Clay) -> Finish {
    ground(c, 5.6);
    let shop = [-4.8, 0.6, -4.9, -1.9];
    let top = mud(c, shop, 0.1, 3.5, 0.2);
    wall(c, shop, 0, |c, _| {
        c.set(v(0.0, 0.0, -0.06), FLAT, |c| {
            planks(c, 1.4, 1.3, 2.0);
            c.matte(rgb(0.05, 0.04, 0.03)).cuboid(v(-1.0, 1.7, 0.0), v(2.4, 1.1, 0.14));
            c.glow().cuboid(v(-1.0, 1.95, 0.04), v(2.2, 0.2, 0.12));
            c.matte(wood()).cuboid(v(-1.0, 1.1, 0.25), v(2.7, 0.12, 0.6));
        });
    });
    // The sign: a lit arrow on the roof.
    c.set(v(-2.1, top + 1.3, -2.1), FLAT, |c| {
        c.matte(wood());
        for x in [-1.3, 1.3] {
            c.rod(v(x, -1.3, -0.1), v(x, 0.5, -0.1), 0.07, 5);
        }
        c.paint(primer()).cuboid(Vec3::ZERO, v(3.6, 1.0, 0.12));
        c.glow();
        for x in [-1.1, -0.4, 0.3] {
            c.cuboid(v(x, 0.0, 0.09), v(0.42, 0.42, 0.08));
        }
        bay(c, 0.05, 0.14, &[(0.85, -0.35), (1.5, 0.0), (0.85, 0.35)]);
    });
    awning(c, v(-3.1, 2.9, -1.8), 0.0, 3.0, 2.4, 0.6, sack(), true);
    awning(c, v(4.8, 2.6, -2.8), -PI / 2.0, 4.0, 2.4, 0.5, tan(), true);
    awning(c, v(-4.9, 2.6, 2.4), PI / 2.0, 3.6, 2.2, 0.5, sack(), true);
    c.matte(wood());
    for (x, z) in [(4.8, -4.6), (4.8, -1.0), (-4.9, 0.8), (-4.9, 4.0)] {
        c.rod(v(x, G, z), v(x, 2.6, z), 0.07, 5);
    }
    for (x, z, l) in [(3.2, -2.8, 3.2), (-3.5, 2.4, 2.8)] {
        c.matte(wood() * 1.2).cuboid(v(x, G + 0.85, z), v(1.0, 0.1, l));
        c.matte(wood()).cuboid(v(x, G + 0.4, z), v(0.8, 0.8, l - 0.2));
        goods(c, v(x, G + 0.9, z - l * 0.25), 3, 141 + l as u32);
        goods(c, v(x, G + 0.9, z + l * 0.25), 3, 151 + l as u32);
    }
    goods(c, v(-2.2, G, 0.0), 6, 161);
    goods(c, v(1.6, G, -4.2), 7, 171);
    // The van, doors open and its load on show.
    c.set(v(1.6, G, 2.6), turn(0.5, 0.0, 0.0), |c| {
        c.stuff(Slot::Paint, rgb(0.095, 0.092, 0.088), 0.0);
        for (x, z) in [(-0.85, 1.2), (0.85, 1.2), (-0.85, -1.2), (0.85, -1.2)] {
            c.turned(v(x - 0.12, 0.38, z), Vec3::X, &[(0.0, 0.32), (0.04, 0.38), (0.2, 0.38), (0.24, 0.32)], 12);
        }
        c.paint(blue()).slab(-0.9, 0.9, &[(-2.0, 0.4), (2.0, 0.4), (2.05, 1.0), (1.5, 1.2), (1.1, 1.9), (-2.0, 1.95)]);
        glass(c).set(v(0.0, 1.52, 1.35), turn(0.0, -0.52, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.5, 0.6, 0.06)));
        c.paint(primer());
        c.both(|c| c.set(v(0.9, 1.15, -2.0), turn(0.5, 0.0, 0.0), |c| c.cuboid(v(0.4, 0.0, 0.0), v(0.8, 1.4, 0.06))));
        c.matte(rgb(0.04, 0.04, 0.04)).cuboid(v(0.0, 1.15, -2.0), v(1.6, 1.35, 0.08));
        crate_(c, v(-0.3, 0.55, -1.95), 0.1, 0.6, wood() * 1.4);
        c.metal(rust());
        for x in [-0.7, 0.7] {
            c.rod(v(x, 2.05, -1.8), v(x, 2.05, 0.9), 0.04, 4);
        }
        c.matte(sack()).lump(v(0.0, 2.2, -0.4), FLAT, v(1.3, 0.5, 1.9), 9);
    });
    lattice(c, v(-4.0, top, -4.1), 0.7, 0.4, 3.2, 4);
    dish(c, v(-4.0, top + 3.2, -4.1), 0.9, tan(), 0.7);
    for (y, yaw) in [(1.4, 0.7), (2.3, -0.8)] {
        c.set(v(-4.0, top + y, -4.1), turn(yaw, -0.4, 0.0), |c| {
            c.paint(sand()).turned(v(0.0, 0.0, 0.3), Vec3::Z, &[(0.0, 0.1), (0.1, 0.4), (0.24, 0.5), (0.12, 0.1)], 12)
        });
    }
    for (x, z, t) in [(4.3, 1.4, rust()), (4.6, 2.2, green()), (3.8, 2.0, blue())] {
        barrel(c, x, z, t);
    }
    // Lamps strung across the yard.
    c.metal(rgb(0.1, 0.1, 0.1));
    let line = |t: f32| v(-3.0 + t * 6.0, 3.1 - 1.1 * (1.0 - (2.0 * t - 1.0).powi(2)), -1.0 + t * 1.2);
    c.wire(&(0..=8).map(|k| line(k as f32 / 8.0)).collect::<Vec<_>>(), 0.02, 3);
    c.glow();
    for k in 1..8 {
        c.lump(line(k as f32 / 8.0) - Vec3::Y * 0.12, FLAT, v(0.16, 0.2, 0.16), 6);
    }
    done(finish())
}

/// The tunnel network's mouth: a timbered way down into a mound, a machine gun in a nest of bags
/// over it.
pub(super) fn tunnel(c: &mut Clay) -> Finish {
    ground(c, 3.9);
    c.bevel = 0.05;
    c.matte(rgb(0.42, 0.33, 0.21)).lump(v(0.0, 0.1, -0.9), FLAT, v(6.6, 3.6, 5.2), 16);
    c.matte(rgb(0.47, 0.37, 0.24)).lump(v(-1.9, 0.1, 0.1), FLAT, v(3.2, 2.2, 3.4), 12);
    c.lump(v(2.0, 0.1, 0.0), FLAT, v(3.0, 2.0, 3.2), 12);
    // The mouth: steps down in the dark, a frame of beams, an iron lid thrown back.
    c.matte(rgb(0.02, 0.02, 0.02)).cuboid(v(0.0, G + 0.75, 1.0), v(1.9, 1.5, 1.3));
    c.matte(wood());
    for x in [-1.1, 1.1] {
        c.cuboid(v(x, G + 0.9, 1.75), v(0.32, 1.9, 0.32));
        c.rod(v(x, G + 1.7, 1.8), v(x * 1.5, G, 2.7), 0.09, 6);
    }
    c.cuboid(v(0.0, G + 1.85, 1.75), v(2.9, 0.34, 0.46));
    c.cuboid(v(0.0, G + 1.6, 1.75), v(2.2, 0.16, 0.3));
    for k in 0..3 {
        c.cuboid(v(0.0, G + 0.06 + 0.1 * k as f32, 2.6 - k as f32 * 0.35), v(1.9, 0.12, 0.3));
    }
    c.glow().cuboid(v(0.75, G + 1.35, 1.72), v(0.2, 0.3, 0.2));
    iron(c, [v(-1.5, G + 2.05, 1.0), v(-1.5, G + 1.9, 2.4), v(1.5, G + 1.9, 2.4), v(1.5, G + 2.05, 1.0)], rust());
    c.team();
    sheet(c, [v(-0.8, G + 2.11, 1.0), v(-0.8, G + 1.97, 2.42), v(0.8, G + 1.97, 2.42), v(0.8, G + 2.11, 1.0)], 0.05);
    for (x, yaw, n, seed) in [(-3.1, -0.5, 5, 81), (1.4, 0.5, 5, 83)] {
        c.set(v(x, G, if yaw < 0.0 { 1.8 } else { 2.7 }), turn(yaw, 0.0, 0.0), |c| bags(c, Vec3::ZERO, n, seed));
    }
    // The nest.
    let nest = v(0.0, 1.62, -1.1);
    for k in 0..7 {
        let a = (k as f32 - 3.0) * 0.72;
        c.set(nest + v(a.sin() * 1.25, 0.0, a.cos() * 1.25), turn(a, 0.0, 0.0), |c| {
            c.set(v(-0.36, 0.0, 0.0), FLAT, |c| bags(c, Vec3::ZERO, 3, 90 + k * 5));
        });
    }
    c.matte(wood()).turned(nest - Vec3::Y * 0.1, Vec3::Y, &[(0.0, 1.0), (0.14, 1.0)], 12);
    c.matte(wood());
    for (x, z) in [(-1.35, -1.0), (1.35, -1.0)] {
        c.rod(nest + v(x, -0.6, z), nest + v(x, 1.9, z), 0.08, 5);
        c.rod(nest + v(x, -0.6, 0.5), nest + v(x, 1.55, 0.5), 0.07, 5);
    }
    c.team();
    sheet(
        c,
        [nest + v(-1.6, 1.9, -1.3), nest + v(-1.6, 1.55, 0.15), nest + v(1.6, 1.55, 0.15), nest + v(1.6, 1.9, -1.3)],
        0.06,
    );
    let hub = nest + Vec3::Y * 0.05;
    c.moving(Motion::Turret(hub));
    gunmetal(c).turned(hub, Vec3::Y, &[(0.0, 0.3), (0.06, 0.28), (0.08, 0.08), (0.7, 0.07)], 10);
    c.set(hub + v(0.0, 0.8, 0.0), FLAT, |c| {
        c.paint(green());
        for s in [-1.0, 1.0] {
            c.set(v(s * 0.38, 0.1, 0.42), turn(s * 0.35, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.6, 0.8, 0.05)));
        }
    });
    let trunnion = hub + v(0.0, 0.85, 0.0);
    c.moving(Motion::Barrel { pivot: hub, trunnion });
    gunmetal(c).cuboid(trunnion + v(0.0, 0.0, 0.0), v(0.2, 0.26, 0.9));
    c.turned(
        trunnion + v(0.0, 0.03, 0.4),
        Vec3::Z,
        &[(0.0, 0.09), (0.9, 0.08), (0.92, 0.05), (1.5, 0.05), (1.52, 0.08), (1.7, 0.08)],
        9,
    );
    c.paint(green()).cuboid(trunnion + v(0.24, -0.06, 0.05), v(0.26, 0.3, 0.4));
    c.moving(Motion::Still);
    goods(c, v(-2.7, G, -2.3), 4, 73);
    goods(c, v(2.6, G, -1.9), 3, 77);
    barrel(c, 2.9, 1.6, blue());
    barrel(c, 3.2, 0.9, rust());
    aerial(c, v(1.9, 0.9, -2.2), 2.4);
    done(finish())
}

/// A man standing at `at` with a launcher on his shoulder, turning with the gun.
fn rocketeer(c: &mut Clay, at: Vec3, shirt: Vec3) {
    c.moving(Motion::Turret(at));
    c.set(at, FLAT, |c| {
        c.speck = 0.3;
        for s in [-1.0, 1.0] {
            c.matte(sack() * 0.7);
            c.turned(v(s * 0.2, 1.12, 0.0), v(s * 0.06, -1.05, s * 0.18), &[(0.0, 0.19), (0.5, 0.15), (1.1, 0.11)], 7);
            c.matte(rgb(0.17, 0.12, 0.09)).lump(v(s * 0.27, 0.1, s * 0.18 + 0.06), FLAT, v(0.22, 0.22, 0.46), 7);
        }
        c.matte(shirt).lump(v(0.0, 1.27, 0.0), FLAT, v(0.64, 0.42, 0.44), 8);
        c.lump(v(0.0, 1.66, 0.0), FLAT, v(0.74, 0.92, 0.46), 10);
        for (a, b, d) in [
            (v(-0.4, 1.86, 0.0), v(-0.62, 1.6, 0.25), v(-0.4, 1.92, 0.5)),
            (v(0.4, 1.86, 0.0), v(0.42, 1.6, 0.42), v(-0.2, 1.94, 0.8)),
        ] {
            c.rod(a, b, 0.11, 6);
            c.rod(b, d, 0.09, 6);
        }
        c.matte(rgb(0.44, 0.30, 0.21)).lump(v(0.0, 2.3, 0.04), FLAT, v(0.31, 0.42, 0.35), 9);
        c.team().lump(v(0.0, 2.44, -0.02), FLAT, v(0.42, 0.32, 0.46), 9);
        c.turned(v(0.0, 1.27, 0.0), Vec3::Y, &[(0.0, 0.355), (0.14, 0.355)], 9);
        c.matte(green());
        let tube = [(0.0, 0.19), (0.2, 0.13), (0.7, 0.12), (2.2, 0.12), (2.25, 0.16), (2.5, 0.16), (2.5, 0.09)];
        c.turned(v(-0.4, 2.16, -1.0), v(0.0, 0.12, 1.0), &tube, 10);
        c.mouth(v(-0.4, 2.46, 1.48), Arm::Rocket, Mount::About(Vec3::ZERO));
        c.matte(rust()).turned(v(-0.4, 2.44, 1.4), v(0.0, 0.12, 1.0), &[(0.0, 0.09), (0.3, 0.12), (0.7, 0.0)], 9);
        c.matte(rgb(0.13, 0.13, 0.14)).cuboid(v(-0.64, 2.38, 0.35), v(0.2, 0.24, 0.36));
    });
    c.moving(Motion::Still);
}

/// The rocket site: three men with launchers in a ring of bags and rubble, their rockets in
/// racks, a net over the stores.
pub(super) fn rocket_site(c: &mut Clay) -> Finish {
    ground(c, 5.7);
    c.matte(rgb(0.36, 0.28, 0.18)).turned(v(0.0, G - 0.02, 0.0), Vec3::Y, &[(0.0, 3.7), (0.05, 3.7)], 20);
    // The ring, open at the back, higher over the front.
    for k in 0..15u32 {
        let a = (k as f32 - 7.0) * 0.385;
        c.set(v(a.sin() * 4.4, G, a.cos() * 4.4), turn(a, 0.0, 0.0), |c| {
            c.set(v(-0.72, 0.0, 0.0), FLAT, |c| bags(c, Vec3::ZERO, 5, 300 + k * 11));
            if k % 2 == 0 {
                c.set(v(-0.54, 0.35, 0.05), FLAT, |c| bags(c, Vec3::ZERO, 4, 500 + k * 11));
            }
        });
    }
    c.bevel = 0.08;
    for (x, z, yaw, h) in [(-3.4, 3.4, 0.7, 1.3), (3.5, 3.2, -0.8, 1.6), (0.2, 4.75, 0.05, 1.1)] {
        c.set(v(x, G, z), turn(-yaw, 0.0, 0.08), |c| {
            clad(c).tapered(-0.1, [-0.9, 0.9, -0.22, 0.28], h, [-0.75, 0.6, -0.16, 0.2]);
            c.matte(rust()).rod(v(-0.4, h - 0.1, 0.0), v(-0.5, h + 0.5, 0.1), 0.03, 4);
            c.rod(v(0.3, h - 0.1, 0.0), v(0.4, h + 0.35, -0.1), 0.03, 4);
        });
    }
    c.bevel = 0.04;
    rocketeer(c, v(0.0, G, 2.2), blue());
    rocketeer(c, v(-2.2, G, -0.6), sand());
    rocketeer(c, v(2.2, G, -0.5), green() * 0.9);
    // Racks of rockets behind each, a table with the radio, the net.
    for (x, z, yaw) in [(-0.9, 0.4, 0.2), (-2.9, -2.4, 0.9), (2.9, -2.2, -0.8)] {
        c.set(v(x, G, z), turn(yaw, 0.0, 0.0), |c| {
            c.matte(wood());
            for z in [-0.5, 0.5] {
                c.cuboid(v(0.0, 0.35, z), v(1.2, 0.1, 0.12));
                for x in [-0.55, 0.55] {
                    c.cuboid(v(x, 0.3, z), v(0.1, 0.6, 0.1));
                }
            }
            for k in 0..3 {
                c.matte(if k == 1 { rust() } else { green() });
                let ring = [(0.0, 0.06), (0.1, 0.13), (1.1, 0.13), (1.4, 0.09), (1.7, 0.0)];
                c.turned(v((k as f32 - 1.0) * 0.36, 0.52, -0.85), Vec3::Z, &ring, 9);
            }
        });
    }
    c.matte(wood());
    for (x, z) in [(-1.7, -4.6), (1.7, -4.6), (1.7, -2.4), (-1.7, -2.4)] {
        c.rod(v(x, G, z), v(x, 2.7, z), 0.08, 5);
    }
    c.team();
    sheet(c, [v(-0.6, 2.86, -5.0), v(-0.6, 2.56, -2.1), v(0.6, 2.56, -2.1), v(0.6, 2.86, -5.0)], 0.06);
    c.matte(sack());
    for s in [-1.0, 1.0] {
        sheet(c, [v(s * 0.6, 2.84, -5.0), v(s * 0.6, 2.54, -2.1), v(s * 2.0, 2.36, -2.1), v(s * 2.0, 2.6, -5.0)], 0.06);
    }
    c.matte(wood()).cuboid(v(0.0, G + 0.75, -3.6), v(1.9, 0.1, 0.9));
    c.paint(green()).cuboid(v(-0.4, G + 1.05, -3.6), v(0.7, 0.5, 0.4));
    c.glow().cuboid(v(-0.4, G + 1.1, -3.38), v(0.4, 0.14, 0.05));
    aerial(c, v(-0.7, G + 1.3, -3.7), 3.0);
    goods(c, v(0.9, G, -4.3), 4, 95);
    barrel(c, 3.9, -3.6, rust());
    barrel(c, -4.2, -3.2, blue());
    done(finish())
}

/// The demo trap: fuel drums strapped round a shell, wires, a phone for a trigger.
pub(super) fn demo_trap(c: &mut Clay) -> Finish {
    c.speck = 0.2;
    c.bevel = 0.03;
    c.matte(rgb(0.42, 0.33, 0.21)).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 1.0), (0.1, 0.92), (0.12, 0.0)], 14);
    for k in 0..3 {
        let a = (k as f32 + 0.5) * TAU / 3.0;
        c.paint([rust(), blue(), primer()][k]);
        drum(c, v(a.sin() * 0.44, 0.08, a.cos() * 0.44), Vec3::Y, 0.92, 0.33);
        c.matte(sack());
        c.lump(v((a + 1.05).sin() * 0.72, 0.17, (a + 1.05).cos() * 0.72), turn(a, 0.0, 0.0), v(0.5, 0.26, 0.3), 8);
    }
    c.paint(green());
    c.turned(v(0.0, 0.2, 0.0), Vec3::Y, &[(0.0, 0.16), (0.9, 0.16), (1.15, 0.12), (1.42, 0.0)], 12);
    c.paint(rust()).turned(v(0.0, 1.05, 0.0), Vec3::Y, &[(0.0, 0.17), (0.07, 0.17)], 12);
    c.team();
    hoop(c, v(0.0, 0.62, 0.0), Vec3::Y, 0.8, 0.14);
    c.matte(rgb(0.10, 0.10, 0.11)).cuboid(v(0.0, 0.72, 0.84), v(0.36, 0.44, 0.12));
    c.glow().cuboid(v(0.0, 0.8, 0.91), v(0.24, 0.14, 0.03));
    c.matte(rgb(0.6, 0.12, 0.08));
    for (s, k) in [(-0.1, 0), (0.1, 1)] {
        let end = (k as f32 * 2.0 + 0.6).sin_cos();
        c.wire(&[v(s, 0.92, 0.86), v(s * 2.0, 1.25, 0.6), v(end.0 * 0.4, 1.02, end.1 * 0.4)], 0.025, 5);
    }
    aerial(c, v(0.12, 0.94, 0.82), 0.8);
    done(finish())
}

/// The scud storm: nine rockets in a leaning rack of scrap girders, a control hut, the tanker
/// that fuels them.
pub(super) fn scud_storm(c: &mut Clay) -> Finish {
    ground(c, 10.2);
    // The bed: concrete thrown down in slabs, sleepers over it.
    c.stuff(Slot::Concrete, Vec3::splat(0.85), 0.4);
    for (x, z) in [(-3.6, -4.2), (1.2, -4.2), (-3.6, 0.4), (1.2, 0.4)] {
        c.cuboid(v(x, G + 0.08 + 0.04 * scatter((x * 3.0) as i32 as u32), z), v(4.7, 0.24, 4.5));
    }
    c.matte(wood() * 0.8);
    for k in 0..7 {
        c.cuboid(v(-1.2, G + 0.3, -5.6 + k as f32 * 1.25), v(8.8, 0.22, 0.42));
    }
    // Three rows of three, tipped forward in their rack.
    let lean = 0.16f32;
    let up = v(0.0, lean.cos(), lean.sin());
    for row in 0..3 {
        for k in 0..3 {
            let at = v(-4.2 + k as f32 * 3.0, G + 1.0, -5.0 + row as f32 * 2.7);
            let n = row * 3 + k;
            missile(
                c,
                at,
                up,
                7.6,
                0.62,
                [green(), sand(), primer() * 1.1][n % 3],
                if n % 2 == 0 { rust() } else { tan() },
            );
            if k == 1 || row == 0 {
                c.team().turned(at + up * 3.6, up, &[(0.0, 0.635), (0.55, 0.635)], 14);
            }
            c.metal(rust() * 0.8).cuboid(at - v(0.0, 0.42, 0.0), v(1.5, 0.34, 1.5));
            c.matte(rgb(0.03, 0.03, 0.03)).turned(at - Vec3::Y * 0.22, Vec3::Y, &[(0.0, 0.5), (0.05, 0.5)], 12);
        }
    }
    for k in 0..4 {
        let x = -5.7 + k as f32 * 3.0;
        c.paint([rust(), primer(), rust() * 0.8, blue()][k]);
        for row in 0..4 {
            let foot = v(x, G + 0.3, -6.35 + row as f32 * 2.7);
            c.rod(foot, foot + up * (6.2 - row as f32 * 0.35), 0.13, 6);
        }
        c.metal(rust() * 0.7);
        for y in [2.0, 4.4] {
            let a = v(x, G + 0.3, -6.35) + up * y;
            c.rod(a, a + v(0.0, 0.0, 8.1), 0.09, 5);
        }
        c.rod(v(x, G + 0.4, -6.2), v(x, G + 0.3, 1.75) + up * 4.4, 0.07, 5);
    }
    for row in 0..4 {
        for y in [2.0, 4.4] {
            c.metal(rust() * 0.75);
            let a = v(-5.7, G + 0.3, -6.35 + row as f32 * 2.7) + up * y;
            c.rod(a, a + v(9.0, 0.0, 0.0), 0.09, 5);
        }
    }
    // A catwalk along the front of the rack, a ladder up to it.
    let walk = v(-1.2, G + 0.3, 2.4) + up * 3.9;
    c.matte(wood());
    for k in 0..14 {
        c.matte(wood() * (0.8 + 0.5 * scatter(k + 19)));
        c.cuboid(walk + v((k as f32 - 6.5) * 0.66, 0.0, 0.0), v(0.6, 0.09, 1.0));
    }
    c.matte(wood());
    for x in [-4.5, -1.5, 1.5, 4.5] {
        c.rod(v(walk.x + x, G, walk.z + 0.4), walk + v(x, 0.9, 0.4), 0.08, 5);
    }
    c.rod(walk + v(-4.6, 0.85, 0.4), walk + v(4.6, 0.85, 0.4), 0.05, 4);
    for s in [-0.25, 0.25] {
        c.rod(v(1.0 + s, G, walk.z + 1.9), walk + v(2.2 + s, 0.2, 0.5), 0.05, 4);
    }
    c.team().cuboid(walk + v(0.0, 0.42, 0.5), v(3.4, 0.75, 0.05));
    // The hut that gives the word.
    let hut = [5.2, 9.0, -6.4, -2.6];
    let top = mud(c, hut, 0.1, 3.1, 0.22);
    wall(c, hut, 0, |c, _| {
        c.set(v(0.0, 0.0, -0.06), FLAT, |c| {
            planks(c, -0.7, 1.1, 1.9);
            window(c, 0.9, 1.9, 4);
        });
    });
    wall(c, hut, 3, |c, _| c.set(v(0.0, 0.0, -0.06), FLAT, |c| window(c, 0.0, 1.9, 1)));
    dish(c, v(6.3, top, -5.3), 0.95, tan(), 0.6);
    aerial(c, v(8.3, top, -5.8), 3.0);
    c.set(v(5.7, top, -3.0), FLAT, |c| bags(c, Vec3::ZERO, 7, 111));
    awning(c, v(7.1, 2.7, -2.7), 0.0, 3.4, 2.2, 0.5, sack(), true);
    // The tanker: a cab, a rusty tank on wheels, hoses to the rack.
    c.set(v(7.0, G, 3.0), turn(0.12, 0.0, 0.0), |c| {
        c.paint(primer());
        c.turned(v(0.0, 1.75, -2.4), Vec3::Z, &[(0.0, 0.5), (0.15, 1.0), (3.9, 1.0), (4.05, 0.5)], 18);
        c.paint(sand());
        for z in [-1.3, 0.6] {
            c.turned(v(0.0, 1.75, z), Vec3::Z, &[(0.0, 1.04), (0.25, 1.04)], 18);
        }
        c.paint(green()).cuboid(v(0.0, 1.35, 2.75), v(1.9, 1.5, 1.4));
        c.cuboid(v(0.0, 0.85, 3.7), v(1.6, 0.7, 0.8));
        c.matte(rgb(0.08, 0.1, 0.11)).cuboid(v(0.0, 1.7, 3.44), v(1.6, 0.6, 0.06));
        c.metal(rust() * 0.7).cuboid(v(0.0, 0.7, 0.6), v(1.2, 0.24, 6.0));
        c.stuff(Slot::Paint, rgb(0.095, 0.092, 0.088), 0.0);
        for z in [-1.7, -0.7, 3.2] {
            for x in [-1.0, 0.7] {
                c.turned(v(x, 0.5, z), Vec3::X, &[(0.0, 0.4), (0.06, 0.5), (0.24, 0.5), (0.3, 0.4)], 14);
            }
        }
    });
    c.matte(rgb(0.07, 0.065, 0.06));
    for (z, x) in [(0.8, 1.6), (1.4, -1.4)] {
        c.wire(&[v(6.0, 1.0, z), v(4.4, G + 0.15, z + 1.2), v(3.6, G + 0.5, z), v(x, G + 0.7, 1.0)], 0.1, 6);
    }
    // Drums, spare warheads, a wall of bags and containers.
    for (k, (x, z)) in [(3.8, 5.6), (4.5, 5.9), (4.1, 6.4), (-7.4, 3.0), (-7.0, 3.7)].into_iter().enumerate() {
        barrel(c, x, z, scrap(k as u32 + 160));
    }
    container(c, v(-8.0, G, -3.0), 0.04, 4.0, rust());
    container(c, v(-7.9, G + 1.5, -3.3), -0.06, 3.4, blue());
    goods(c, v(-7.4, G, 0.8), 6, 171);
    bags(c, v(-6.4, G, 7.0), 8, 121);
    bags(c, v(-0.6, G, 7.6), 8, 127);
    flag(c, v(-4.6, G, 6.0), 6.4);
    done(finish())
}
