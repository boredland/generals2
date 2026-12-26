//! What stands about on imported maps: the houses of many countries, their workshops, watch
//! towers and temples, and the big things that can't be lived in: cranes, tanks, trains.
//!
//! Each fills a box (`Model::body`) with its long side along X and its front toward `+Z`, and is
//! stretched to the one its template has in Zero Hour (`town.rs` beside `view.rs` picks it).

use super::factory::{bay, chiller, lamp};
use super::gla_buildings::wood;
use super::kit::*;
use super::neutral::{case, cistern, cooler, plain, shuttered, telly, tiles_of, washing};
use super::tanks::{turn, v};
use super::yard::*;
use super::*;

fn stone() -> Vec3 {
    rgb(0.62, 0.57, 0.49)
}

fn ink() -> Vec3 {
    rgb(0.05, 0.05, 0.05)
}

/// One pane in a frame, sometimes lit, on a wall (`yard::wall`).
fn pane(c: &mut Clay, x: f32, y: f32, w: f32, h: f32, frame: Vec3, seed: u32) {
    // Sharp edges: there are too many of them to round.
    let bevel = std::mem::take(&mut c.bevel);
    c.matte(frame).cuboid(v(x, y, 0.0), v(w + 0.16, h + 0.16, 0.12));
    if scatter(seed.wrapping_mul(7) + 3) > 0.85 {
        c.glow();
    } else {
        glass(c);
    }
    c.cuboid(v(x, y, 0.03), v(w, h, 0.12));
    if !c.far {
        c.matte(frame).cuboid(v(x, y, 0.07), v(0.05, h, 0.08));
        c.cuboid(v(x, y - h / 2.0 - 0.1, 0.1), v(w + 0.3, 0.07, 0.22));
    }
    c.bevel = bevel;
}

/// A plank door in a frame with a step, `w` wide.
fn entry(c: &mut Clay, x: f32, w: f32, h: f32, frame: Vec3, leaf: Vec3) {
    c.matte(frame).cuboid(v(x, h / 2.0 + 0.1, 0.02), v(w + 0.35, h + 0.35, 0.16));
    c.matte(leaf).cuboid(v(x, h / 2.0, 0.08), v(w, h, 0.14));
    if !c.far {
        c.matte(leaf * 0.7);
        for s in [-0.25, 0.25] {
            c.cuboid(v(x + s * w, h * 0.32, 0.15), v(w * 0.34, h * 0.4, 0.04));
            c.cuboid(v(x + s * w, h * 0.74, 0.15), v(w * 0.34, h * 0.32, 0.04));
        }
    }
    c.stuff(Slot::Concrete, Vec3::splat(0.85), 0.2).cuboid(v(x, 0.08, 0.35), v(w + 0.7, 0.16, 0.6));
}

/// A plain block with its corners softened.
fn body(c: &mut Clay, r: [f32; 4], y0: f32, y1: f32) {
    c.tapered(y0, r, y1, r);
}

/// The ridge along X over the walls `r`: gable ends in the colour set before, tiles in `clay`.
fn gable(c: &mut Clay, r: [f32; 4], eave: f32, ridge: f32, over: f32, clay: Vec3) {
    let mid = (r[2] + r[3]) / 2.0;
    let pitch = if ridge - eave > 2.0 && r[1] - r[0] > 12.0 { 0.55 } else { 0.4 };
    c.slab(r[0], r[1], &[(r[2], eave - 0.05), (r[3], eave - 0.05), (mid, ridge - 0.12)]);
    let slope = (ridge - eave) / (r[3] - mid);
    let foot = eave - slope * over;
    let [x0, x1, z0, z1] = grown(r, over);
    let (p, q) = (v(x0, ridge, mid), v(x1, ridge, mid));
    tiles_of(c, [v(x0, foot, z1), v(x1, foot, z1), q, p], clay, if c.far { 0.8 } else { pitch });
    tiles_of(c, [v(x1, foot, z0), v(x0, foot, z0), p, q], clay, if c.far { 0.8 } else { pitch });
    c.matte(clay * 1.1).rod(p + Vec3::Y * 0.04, q + Vec3::Y * 0.04, 0.12, 6);
    // Boards along the verges.
    c.matte(wood() * 0.8);
    for x in [x0, x1] {
        for z in [z0, z1] {
            c.rod(v(x, foot - 0.08, z), v(x, ridge - 0.08, mid), 0.09, 4);
        }
    }
}

fn chimney(c: &mut Clay, x: f32, z: f32, y0: f32, y1: f32) {
    c.matte(rgb(0.42, 0.24, 0.17)).cuboid(v(x, (y0 + y1) / 2.0, z), v(0.6, y1 - y0, 0.6));
    c.matte(stone()).cuboid(v(x, y1, z), v(0.78, 0.14, 0.78));
    c.matte(rgb(0.45, 0.22, 0.13)).turned(v(x, y1, z), Vec3::Y, &[(0.0, 0.17), (0.4, 0.13), (0.4, 0.09)], 8);
}

/// What tells one gabled town house from the next.
struct Gabled {
    wash: Vec3,
    clay: Vec3,
    shutters: Vec3,
    timbered: bool,
    shop: bool,
}

/// A town house of the north: two storeys under a steep tiled roof with dormers.
fn gabled(c: &mut Clay, s: Gabled) -> Finish {
    c.speck = 0.6;
    let r = [-3.85, 3.85, -2.3, 2.3];
    let up = if s.timbered { grown(r, 0.14) } else { r };
    c.bevel = 0.05;
    c.matte(stone() * 0.85);
    body(c, grown(r, 0.08), 0.0, 0.45);
    c.matte(s.wash);
    body(c, r, 0.4, 2.6);
    c.matte(s.wash * 1.06);
    body(c, up, 2.5, 5.0);
    let beam = rgb(0.20, 0.12, 0.08);
    if s.timbered {
        c.matte(s.wash * 1.06);
    } else {
        c.matte(stone() * 1.1).cuboid(v(0.0, 2.55, 0.0), v(7.86, 0.16, 4.76));
        c.matte(s.wash * 1.06);
    }
    gable(c, up, 5.0, 8.05, 0.3, s.clay);
    c.bevel = 0.0;
    for side in 0..4usize {
        wall(c, up, side, |c, len| {
            if s.timbered {
                c.matte(beam);
                for y in [2.6, 3.0, 4.35, 4.95] {
                    c.cuboid(v(0.0, y, 0.02), v(len + 0.08, 0.17, 0.1));
                }
                let n = if side % 2 == 0 { 8 } else { 4 };
                for k in 0..=n {
                    c.cuboid(v((k as f32 / n as f32 - 0.5) * (len - 0.15), 3.8, 0.02), v(0.16, 2.4, 0.1));
                }
                for s in [-1.0, 1.0] {
                    let x = s * (len / 2.0 - len / n as f32 / 2.0);
                    c.set(v(x, 3.68, 0.03), turn(0.0, 0.0, s * 0.55), |c| c.cuboid(Vec3::ZERO, v(0.14, 1.5, 0.1)));
                }
                if side % 2 == 1 {
                    for (y, w) in [(5.85, 0.66), (6.75, 0.36)] {
                        c.cuboid(v(0.0, y, 0.02), v(len * w, 0.15, 0.1));
                    }
                    c.cuboid(v(0.0, 6.3, 0.02), v(0.16, 2.6, 0.1));
                }
            }
            let xs: &[f32] = if side % 2 == 0 { &[-0.375, -0.125, 0.125, 0.375] } else { &[-0.25, 0.25] };
            for (k, &x) in xs.iter().enumerate() {
                let seed = side as u32 * 13 + k as u32;
                if s.timbered {
                    pane(c, x * len * 0.99, 3.68, 0.62, 1.05, rgb(0.8, 0.78, 0.7), seed);
                } else {
                    shuttered(c, x * len, 3.8, 0.66, 1.1, s.shutters, seed);
                }
            }
            if side % 2 == 1 {
                pane(c, if s.timbered { 0.5 } else { 0.0 }, 5.8, 0.55, 0.75, rgb(0.8, 0.78, 0.7), side as u32 + 50);
            }
        });
        wall(c, r, side, |c, len| match side {
            0 if s.shop => {
                entry(c, 0.0, 0.95, 1.9, beam, s.shutters);
                for x in [-2.2, 2.2] {
                    pane(c, x, 1.45, 2.3, 1.35, beam, x.to_bits());
                    c.matte(s.shutters);
                    for k in 0..5 {
                        let tint = if k % 2 == 0 { s.shutters } else { rgb(0.85, 0.82, 0.74) };
                        let a = x - 1.35 + k as f32 * 0.54;
                        c.matte(tint);
                        sheet(
                            c,
                            [v(a, 2.4, 0.05), v(a, 2.05, 0.8), v(a + 0.54, 2.05, 0.8), v(a + 0.54, 2.4, 0.05)],
                            0.04,
                        );
                    }
                }
            }
            0 => {
                entry(c, -0.95, 0.95, 1.9, stone() * 1.1, rgb(0.24, 0.15, 0.10));
                for (k, x) in [-2.9, 0.95, 2.9].into_iter().enumerate() {
                    shuttered(c, x, 1.55, 0.7, 1.1, s.shutters, 90 + k as u32);
                }
            }
            _ => {
                let xs: &[f32] = if side == 2 { &[-0.33, 0.0, 0.33] } else { &[-0.22, 0.22] };
                for (k, &x) in xs.iter().enumerate() {
                    pane(c, x * len, 1.6, 0.65, 0.95, stone() * 1.1, 70 + side as u32 * 5 + k as u32);
                }
            }
        });
    }
    // Dormers toward the street and one to the yard.
    for (x, back) in [(-1.9, 0.0), (1.9, 0.0), (0.4, PI)] {
        c.set(Vec3::ZERO, turn(back, 0.0, 0.0), |c| {
            c.matte(s.wash);
            c.within(Affine3A::from_rotation_translation(turn(PI / 2.0, 0.0, 0.0), v(x, 0.0, 0.0)), |c| {
                // Its ridge runs into the roof: along the X of this frame.
                let r = [-1.95, -0.3, -0.5, 0.5];
                c.matte(s.wash);
                body(c, r, 5.2, 6.35);
                c.slab(r[0], r[1], &[(-0.5, 6.3), (0.5, 6.3), (0.0, 6.85)]);
                c.matte(s.clay * 0.9);
                for z in [-1.0, 1.0] {
                    sheet(
                        c,
                        [v(-2.1, 6.98, 0.0), v(-0.2, 6.98, 0.0), v(-0.2, 6.3, z * 0.68), v(-2.1, 6.3, z * 0.68)],
                        0.1,
                    );
                }
            });
            c.set(v(x, 0.0, 1.95), FLAT, |c| pane(c, 0.0, 5.9, 0.5, 0.62, rgb(0.8, 0.78, 0.7), (x + 9.0) as u32));
        });
    }
    chimney(c, 2.75, -0.7, 6.2, 8.5);
    if s.shop {
        // The sign on its bracket.
        c.metal(ink()).rod(v(-3.6, 3.2, 2.3), v(-3.6, 3.2, 3.1), 0.03, 5);
        c.paint(s.shutters).cuboid(v(-3.6, 2.8, 2.8), v(0.06, 0.6, 0.5));
        c.paint(rgb(0.75, 0.60, 0.25)).turned(v(-3.65, 2.8, 2.8), Vec3::X, &[(0.0, 0.16), (0.1, 0.16)], 10);
    }
    Finish { dusty: 0.25, ..plain() }
}

pub(super) fn timbered(c: &mut Clay) -> Finish {
    let (wash, clay, shutters) = (rgb(0.86, 0.81, 0.69), rgb(0.42, 0.20, 0.14), rgb(0.20, 0.30, 0.20));
    gabled(c, Gabled { wash, clay, shutters, timbered: true, shop: false })
}

pub(super) fn plastered(c: &mut Clay) -> Finish {
    let (wash, clay, shutters) = (rgb(0.72, 0.62, 0.42), rgb(0.30, 0.22, 0.20), rgb(0.24, 0.34, 0.38));
    gabled(c, Gabled { wash, clay, shutters, timbered: false, shop: false })
}

pub(super) fn inn(c: &mut Clay) -> Finish {
    let (wash, clay, shutters) = (rgb(0.78, 0.74, 0.66), rgb(0.48, 0.22, 0.14), rgb(0.48, 0.13, 0.10));
    gabled(c, Gabled { wash, clay, shutters, timbered: true, shop: true })
}

/// A country house: stone below, boards above, one broad roof over it all and a veranda.
pub(super) fn chalet(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    let r = [-4.3, 4.3, -2.9, 2.6];
    c.bevel = 0.05;
    c.matte(stone());
    body(c, grown(r, 0.05), 0.0, 1.0);
    c.matte(rgb(0.80, 0.77, 0.69));
    body(c, r, 0.9, 2.7);
    let board = rgb(0.34, 0.21, 0.13);
    c.matte(board);
    gable(c, r, 2.7, 6.3, 0.75, rgb(0.27, 0.23, 0.21));
    c.bevel = 0.0;
    c.matte(rgb(0.80, 0.77, 0.69));
    for side in 0..4usize {
        wall(c, r, side, |c, len| {
            if side % 2 == 1 {
                // Upright boards over the gable end.
                c.matte(board * 1.2);
                for k in 0..15 {
                    let x = (k as f32 / 14.0 - 0.5) * (len - 0.3);
                    let h = (1.0 - (x / len * 2.0).abs()) * 3.4;
                    c.cuboid(v(x, 2.65 + h / 2.0, 0.02), v(0.1, h, 0.1));
                }
                pane(c, 0.0, 4.0, 0.9, 0.9, rgb(0.75, 0.72, 0.64), side as u32);
                for x in [-1.4, 1.4] {
                    shuttered(c, x, 1.75, 0.75, 1.0, rgb(0.18, 0.28, 0.20), side as u32 + x.to_bits() % 91);
                }
            } else if side == 0 {
                entry(c, 0.0, 1.0, 1.95, board, rgb(0.20, 0.28, 0.24));
                for (k, x) in [-3.0, -1.5, 1.6, 3.1].into_iter().enumerate() {
                    pane(c, x, 1.75, 0.8, 1.0, rgb(0.75, 0.72, 0.64), 30 + k as u32);
                }
            } else {
                for (k, x) in [-2.6, 0.0, 2.6].into_iter().enumerate() {
                    pane(c, x, 1.75, 0.8, 1.0, rgb(0.75, 0.72, 0.64), 40 + k as u32);
                }
            }
        });
    }
    // The veranda.
    c.matte(board * 1.35).cuboid(v(0.0, 0.18, 3.15), v(8.2, 0.24, 1.15));
    c.matte(board);
    for k in 0..6 {
        let x = -4.0 + k as f32 * 1.6;
        c.cuboid(v(x, 1.2, 3.6), v(0.16, 2.0, 0.16));
    }
    c.cuboid(v(0.0, 2.2, 3.6), v(8.3, 0.18, 0.18));
    sheet(c, [v(-4.3, 2.6, 2.6), v(4.3, 2.6, 2.6), v(4.3, 2.2, 3.85), v(-4.3, 2.2, 3.85)], 0.1);
    if !c.far {
        for x in [-2.5, 2.5] {
            c.cuboid(v(x, 0.95, 3.6), v(3.0, 0.08, 0.1));
            for k in 0..9 {
                c.cuboid(v(x - 1.4 + k as f32 * 0.35, 0.6, 3.6), v(0.07, 0.7, 0.06));
            }
        }
    }
    chimney(c, -2.4, -0.8, 4.6, 6.9);
    // Firewood against the end wall.
    for k in 0..10u32 {
        let (row, col) = (k / 5, k % 5);
        c.matte(wood() * (0.9 + 0.6 * scatter(k)));
        c.rod(
            v(4.35, 0.2 + row as f32 * 0.28, -2.3 + col as f32 * 0.3),
            v(4.85, 0.2 + row as f32 * 0.28, -2.3 + col as f32 * 0.3),
            0.14,
            6,
        );
    }
    Finish { dusty: 0.25, ..plain() }
}

/// A barn of red boards under a roof with two pitches.
pub(super) fn barn(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    let (x, z) = (4.1, 3.2);
    let red = rgb(0.40, 0.14, 0.10);
    c.bevel = 0.04;
    c.matte(stone() * 0.8);
    body(c, [-x - 0.05, x + 0.05, -z - 0.05, z + 0.05], 0.0, 0.3);
    let end = [(-z, 0.25), (z, 0.25), (z, 2.3), (z * 0.62, 3.6), (0.0, 4.3), (-z * 0.62, 3.6), (-z, 2.3)];
    c.matte(red).slab(-x, x, &end);
    for s in [-1.0, 1.0] {
        let tin = rgb(0.38, 0.36, 0.34);
        iron(
            c,
            [
                v(-x - 0.3, 3.68, s * z * 0.62),
                v(-x - 0.3, 2.15, s * (z + 0.3)),
                v(x + 0.3, 2.15, s * (z + 0.3)),
                v(x + 0.3, 3.68, s * z * 0.62),
            ],
            tin,
        );
        iron(
            c,
            [
                v(-x - 0.3, 4.42, 0.0),
                v(-x - 0.3, 3.66, s * z * 0.66),
                v(x + 0.3, 3.66, s * z * 0.66),
                v(x + 0.3, 4.42, 0.0),
            ],
            tin * 1.1,
        );
    }
    c.bevel = 0.0;
    let white = rgb(0.72, 0.69, 0.62);
    for side in 0..4usize {
        wall(c, [-x, x, -z, z], side, |c, len| {
            if !c.far {
                c.matte(red * 0.75);
                for k in 0..(len / 0.42) as usize {
                    let px = -len / 2.0 + 0.25 + k as f32 * 0.42;
                    let top = if side % 2 == 0 { 2.2 } else { 2.3 + (1.0 - (px / len * 2.0).abs()).min(0.55) * 2.4 };
                    c.cuboid(v(px, 0.25 + top / 2.0, 0.0), v(0.05, top - 0.1, 0.06));
                }
            }
            if side == 3 {
                return;
            }
            // Double doors, crossed with white boards.
            let (w, h) = if side == 1 { (2.8, 2.5) } else { (1.9, 1.95) };
            c.matte(red * 0.6).cuboid(v(0.0, h / 2.0, 0.03), v(w, h, 0.1));
            c.matte(white);
            for s in [-1.0, 1.0] {
                let px = s * w / 4.0;
                for y in [0.1, h - 0.05] {
                    c.cuboid(v(px, y, 0.1), v(w / 2.0 - 0.04, 0.14, 0.06));
                }
                for e in [-1.0, 1.0] {
                    c.cuboid(v(px + e * (w / 4.0 - 0.08), h / 2.0, 0.1), v(0.13, h, 0.06));
                    let a = (h / (w / 2.0)).atan();
                    c.set(v(px, h / 2.0, 0.09), turn(0.0, 0.0, e * a), |c| {
                        c.cuboid(Vec3::ZERO, v(h.hypot(w / 2.0) - 0.3, 0.12, 0.05))
                    });
                }
            }
            if side == 1 {
                c.matte(ink()).cuboid(v(0.0, 3.35, 0.03), v(0.9, 0.8, 0.1));
            }
        });
    }
    c.matte(rgb(0.62, 0.50, 0.24));
    for (k, (px, pz)) in [(-2.8, 3.55), (-1.9, 3.6), (-2.4, 3.55)].into_iter().enumerate() {
        let y = if k == 2 { 0.95 } else { 0.35 };
        c.rod(v(px, y, pz - 0.35), v(px, y, pz + 0.3), 0.36, 10);
    }
    Finish { dusty: 0.4, ..plain() }
}

/// A windmill whose sails turn.
pub(super) fn windmill(c: &mut Clay) -> Finish {
    c.speck = 0.5;
    c.bevel = 0.05;
    c.matte(stone() * 0.8).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 2.2), (0.6, 2.15)], 16);
    c.matte(rgb(0.82, 0.78, 0.68)).turned(
        v(0.0, 0.5, 0.0),
        Vec3::Y,
        &[(0.0, 2.05), (5.2, 1.4), (5.3, 1.5), (5.5, 1.5)],
        16,
    );
    c.matte(rgb(0.27, 0.19, 0.14));
    c.turned(v(0.0, 5.95, 0.0), Vec3::Y, &[(0.0, 1.6), (0.5, 1.45), (1.2, 0.85), (1.6, 0.1)], 16);
    c.set(v(0.0, 0.0, 1.95), FLAT, |c| {
        entry(c, 0.0, 0.9, 1.8, stone(), rgb(0.22, 0.30, 0.22));
        c.set(v(0.0, 0.0, -0.32), FLAT, |c| pane(c, 0.0, 3.6, 0.5, 0.7, wood(), 2));
    });
    // A gallery to trim the sails from.
    c.matte(wood()).turned(
        v(0.0, 2.45, 0.0),
        Vec3::Y,
        &[(0.0, 1.7), (0.0, 2.5), (0.1, 2.5), (0.1, 1.7), (0.0, 1.7)],
        16,
    );
    if !c.far {
        for k in 0..14 {
            let (s, z) = (k as f32 * TAU / 14.0).sin_cos();
            let p = |y: f32, r: f32| v(s * r, y, z * r);
            c.rod(p(2.5, 2.42), p(3.05, 2.42), 0.035, 4);
            c.rod(p(2.4, 2.4), p(1.5, 1.8), 0.06, 4);
        }
        hoop(c, v(0.0, 3.03, 0.0), Vec3::Y, 2.46, 0.05);
    }
    let hub = v(0.0, 6.3, 2.75);
    c.metal(rgb(0.2, 0.2, 0.2)).rod(v(0.0, 6.3, 1.0), v(0.0, 6.3, 2.8), 0.16, 8);
    c.prop(hub, 0.55, |c| {
        for k in 0..4 {
            c.set(hub, turn(0.0, 0.0, k as f32 * PI / 2.0 + 0.4), |c| {
                c.matte(wood()).cuboid(v(0.0, 2.2, 0.0), v(0.14, 4.4, 0.12));
                c.matte(rgb(0.78, 0.72, 0.60)).cuboid(v(0.42, 2.6, 0.0), v(0.72, 3.3, 0.04));
                c.matte(wood() * 1.2);
                for j in 0..7 {
                    c.cuboid(v(0.4, 1.0 + j as f32 * 0.54, 0.03), v(0.86, 0.06, 0.06));
                }
            });
        }
        c.metal(rgb(0.2, 0.2, 0.2)).turned(hub - Vec3::Z * 0.15, Vec3::Z, &[(0.0, 0.3), (0.3, 0.3), (0.4, 0.15)], 10);
    });
    Finish { dusty: 0.25, ..plain() }
}

/// A column with foot and head.
fn column(c: &mut Clay, x: f32, z: f32, y0: f32, y1: f32, r: f32) {
    let h = y1 - y0;
    c.turned(
        v(x, y0, z),
        Vec3::Y,
        &[(0.0, r * 1.35), (0.18, r * 1.3), (0.22, r), (h - 0.3, r * 0.86), (h - 0.25, r * 1.2), (h, r * 1.35)],
        12,
    );
}

/// A state's own building: pilasters, a portico up its steps, a cornice.
fn state(c: &mut Clay, wash: Vec3) -> [f32; 4] {
    c.speck = 0.7;
    let r = [-7.6, 7.6, -4.2, 4.2];
    let pale = wash * 1.25;
    c.bevel = 0.07;
    c.matte(stone() * 0.75);
    body(c, grown(r, 0.15), 0.0, 1.0);
    c.matte(wash);
    body(c, r, 0.9, 6.6);
    c.matte(pale);
    body(c, grown(r, 0.25), 6.5, 6.8);
    body(c, grown(r, 0.1), 6.8, 7.3);
    c.stuff(Slot::Concrete, Vec3::splat(0.8), 0.2);
    body(c, grown(r, -0.25), 7.2, 7.34);
    c.bevel = 0.0;
    for side in 0..4usize {
        wall(c, r, side, |c, len| {
            let n = if side % 2 == 0 { 9 } else { 5 };
            for k in 0..n {
                let x = ((k as f32 + 0.5) / n as f32 - 0.5) * len;
                for (f, y) in [2.45, 5.0].into_iter().enumerate() {
                    if side == 0 && (x.abs() < 2.4) {
                        continue;
                    }
                    pane(c, x, y, 0.75, 1.5, pale, side as u32 * 40 + k as u32 * 2 + f as u32);
                }
            }
            c.matte(pale);
            for k in 0..=n {
                let x = (k as f32 / n as f32 - 0.5) * (len - 0.4);
                if side == 0 && x.abs() < 2.4 {
                    continue;
                }
                c.cuboid(v(x, 3.75, 0.06), v(0.36, 5.5, 0.2));
            }
        });
    }
    // The portico.
    c.stuff(Slot::Concrete, Vec3::splat(0.95), 0.2);
    for k in 0..4 {
        let k = k as f32;
        c.cuboid(v(0.0, 0.13 + k * 0.25, 4.85 - k * 0.18), v(6.6 - k * 0.3, 0.26, 1.5 - k * 0.1));
    }
    c.matte(pale);
    for x in [-2.4, -0.85, 0.85, 2.4] {
        column(c, x, 5.0, 1.0, 5.7, 0.3);
    }
    c.cuboid(v(0.0, 5.95, 4.65), v(6.0, 0.5, 1.35));
    bay(c, 4.0, 5.3, &[(-3.1, 6.2), (3.1, 6.2), (0.0, 7.5)]);
    c.matte(wash * 0.8);
    bay(c, 5.25, 5.33, &[(-2.4, 6.35), (2.4, 6.35), (0.0, 7.2)]);
    c.set(v(0.0, 0.95, 4.2), FLAT, |c| {
        entry(c, 0.0, 1.5, 2.6, pale, rgb(0.22, 0.13, 0.08));
        for x in [-1.6, 1.6] {
            pane(c, x, 1.6, 0.6, 1.6, pale, 7);
        }
    });
    r
}

/// Where a state sits: heavy, grey, flat-roofed.
pub(super) fn ministry(c: &mut Clay) -> Finish {
    let r = state(c, rgb(0.52, 0.48, 0.41));
    c.matte(rgb(0.60, 0.56, 0.48));
    rim(c, &oct(grown(r, 0.0), 0.01), 7.2, 0.6, 0.25);
    c.bevel = 0.06;
    body(c, [-3.2, 3.2, -2.6, 2.4], 7.3, 8.9);
    c.matte(rgb(0.66, 0.62, 0.53));
    body(c, [-3.4, 3.4, -2.8, 2.6], 8.8, 9.1);
    c.bevel = 0.0;
    wall(c, [-3.2, 3.2, -2.6, 2.4], 0, |c, _| {
        for k in 0..4u32 {
            pane(c, (k as f32 - 1.5) * 1.5, 8.05, 0.8, 0.75, rgb(0.66, 0.62, 0.53), k + 11);
        }
    });
    aerial(c, v(2.0, 9.0, -1.6), 2.2);
    chiller(c, v(-5.6, 7.3, -1.4), v(1.5, 0.8, 1.2), rgb(0.45, 0.45, 0.43));
    chiller(c, v(5.6, 7.3, 0.4), v(1.5, 0.8, 1.2), rgb(0.45, 0.45, 0.43));
    Finish { dusty: 0.3, reach: 2.5, ..plain() }
}

/// A burghers' hall with a clock tower.
pub(super) fn town_hall(c: &mut Clay) -> Finish {
    let r = state(c, rgb(0.64, 0.50, 0.36));
    let clay = rgb(0.32, 0.17, 0.13);
    c.matte(rgb(0.64, 0.50, 0.36));
    gable(c, r, 7.2, 10.2, 0.2, clay);
    c.bevel = 0.05;
    let t = [-1.25, 1.25, 1.0, 3.5];
    c.matte(rgb(0.70, 0.56, 0.41));
    body(c, t, 6.8, 11.4);
    c.matte(rgb(0.80, 0.72, 0.58));
    body(c, grown(t, 0.2), 11.3, 11.6);
    for side in 0..4 {
        wall(c, t, side, |c, _| {
            c.paint(rgb(0.84, 0.81, 0.72)).turned(v(0.0, 10.3, -0.05), Vec3::Z, &[(0.0, 0.8), (0.14, 0.8)], 18);
            c.matte(ink()).cuboid(v(0.0, 10.55, 0.1), v(0.08, 0.55, 0.05));
            c.cuboid(v(0.2, 10.3, 0.1), v(0.42, 0.08, 0.05));
        });
    }
    // The spire, copper gone green.
    c.paint(rgb(0.27, 0.42, 0.35));
    c.tapered(11.55, grown(t, 0.1), 12.4, grown(t, -0.55));
    c.tapered(12.35, grown(t, -0.5), 14.4, [-0.05, 0.05, 2.2, 2.3]);
    c.metal(rgb(0.6, 0.5, 0.2)).rod(v(0.0, 14.3, 2.25), v(0.0, 15.0, 2.25), 0.05, 5);
    Finish { dusty: 0.25, reach: 2.5, ..plain() }
}

/// A balcony with a parapet on a wall, its floor at `y`.
fn balcony(c: &mut Clay, x: f32, y: f32, w: f32, tint: Vec3, seed: u32) {
    c.stuff(Slot::Concrete, Vec3::splat(0.9), 0.2).cuboid(v(x, y, 0.4), v(w, 0.12, 0.85));
    c.paint(tint).cuboid(v(x, y + 0.42, 0.8), v(w, 0.72, 0.07));
    for s in [-0.5, 0.5] {
        c.cuboid(v(x + s * (w - 0.08), y + 0.42, 0.42), v(0.07, 0.72, 0.8));
    }
    if scatter(seed) > 0.62 && !c.far {
        washing(c, v(x - w * 0.42, y + 1.1, 0.7), v(x + w * 0.42, y + 1.1, 0.7), seed);
    }
}

/// Flats for many: a slab of prefabricated walls, its balconies in one colour.
pub(super) fn flats(c: &mut Clay) -> Finish {
    c.speck = 0.8;
    let r = [-5.95, 5.95, -2.7, 2.7];
    let (wash, tint) = (rgb(0.60, 0.57, 0.50), rgb(0.33, 0.44, 0.47));
    c.bevel = 0.05;
    c.stuff(Slot::Concrete, Vec3::splat(0.75), 0.2);
    body(c, grown(r, 0.06), 0.0, 0.5);
    c.matte(wash);
    body(c, r, 0.4, 8.6);
    c.matte(wash * 1.15);
    rim(c, &oct(r, 0.01), 8.45, 0.45, 0.22);
    c.stuff(Slot::Deck, Vec3::ONE, 0.2);
    body(c, grown(r, -0.15), 8.5, 8.64);
    c.bevel = 0.0;
    for side in 0..4usize {
        wall(c, r, side, |c, len| {
            // The joints between the slabs.
            c.matte(wash * 0.7);
            for f in 0..4 {
                c.cuboid(v(0.0, 0.5 + f as f32 * 2.02, 0.0), v(len, 0.06, 0.05));
            }
            let n = if side % 2 == 0 { 6u32 } else { 2 };
            for f in 0..4u32 {
                let y = 1.55 + f as f32 * 2.02;
                for k in 0..n {
                    let x = ((k as f32 + 0.5) / n as f32 - 0.5) * len;
                    let seed = side as u32 * 100 + f * 9 + k;
                    if side == 0 && (k == 2 || k == 3) && f == 0 {
                        continue;
                    }
                    if side == 0 && k % 2 == 1 && f > 0 {
                        pane(c, x, y - 0.1, 1.0, 1.45, rgb(0.72, 0.70, 0.64), seed);
                        balcony(c, x, y - 0.95, 1.8, tint, seed);
                    } else {
                        pane(c, x, y, 0.95, 1.05, rgb(0.72, 0.70, 0.64), seed);
                        if scatter(seed + 77) > 0.8 {
                            cooler(c, x + 0.2, y - 0.88);
                        }
                    }
                }
            }
            if side == 0 {
                entry(c, 0.0, 1.3, 1.8, tint, rgb(0.18, 0.2, 0.2));
                c.stuff(Slot::Concrete, Vec3::splat(0.9), 0.2).cuboid(v(0.0, 2.15, 0.55), v(2.3, 0.14, 1.1));
            }
        });
    }
    c.matte(wash * 0.95);
    body(c, [-1.2, 1.2, -1.6, 0.6], 8.55, 9.9);
    c.matte(wash * 1.15);
    body(c, [-1.35, 1.35, -1.75, 0.75], 9.85, 10.0);
    telly(c, v(-3.6, 8.6, 1.3), 0.4);
    telly(c, v(3.2, 8.6, -1.2), 0.8);
    aerial(c, v(0.6, 10.0, -0.6), 1.5);
    chiller(c, v(4.4, 8.6, 0.4), v(1.2, 0.7, 1.0), rgb(0.5, 0.5, 0.48));
    Finish { dusty: 0.3, reach: 2.5, ..plain() }
}

/// A tower of flats: bands of glass between white floors, stepped back at the top.
pub(super) fn high_rise(c: &mut Clay) -> Finish {
    c.speck = 0.9;
    let r = [-4.7, 4.7, -3.9, 3.9];
    let (wash, trim) = (rgb(0.66, 0.61, 0.53), rgb(0.78, 0.75, 0.68));
    c.bevel = 0.06;
    c.stuff(Slot::Concrete, Vec3::splat(0.7), 0.2);
    body(c, grown(r, 0.2), 0.0, 2.3);
    c.matte(trim);
    body(c, grown(r, 0.3), 2.2, 2.5);
    c.matte(wash);
    body(c, grown(r, -0.2), 2.4, 13.4);
    let top = [-3.2, 3.2, -2.6, 2.6];
    body(c, top, 13.3, 15.4);
    c.matte(trim);
    body(c, grown(r, -0.05), 13.3, 13.6);
    body(c, grown(top, 0.12), 15.3, 15.6);
    c.stuff(Slot::Deck, Vec3::ONE, 0.2);
    body(c, grown(r, -0.4), 13.5, 13.66);
    c.bevel = 0.0;
    for side in 0..4usize {
        wall(c, grown(r, 0.2), side, |c, len| {
            let n = if side == 0 { 5 } else { 3 };
            for k in 0..n {
                let x = ((k as f32 + 0.5) / n as f32 - 0.5) * len * 0.96;
                if side == 0 && k == 2 {
                    entry(c, x, 1.4, 1.85, trim, rgb(0.12, 0.14, 0.15));
                } else {
                    pane(c, x, 1.2, len / n as f32 - 0.6, 1.4, rgb(0.2, 0.2, 0.2), side as u32 * 5 + k as u32);
                }
            }
        });
        wall(c, grown(r, -0.2), side, |c, len| {
            let n = if side % 2 == 0 { 4u32 } else { 3 };
            for f in 0..6u32 {
                let y = 3.55 + f as f32 * 1.78;
                c.matte(trim).cuboid(v(0.0, y - 0.95, 0.03), v(len + 0.1, 0.16, 0.24));
                for k in 0..n {
                    let x = ((k as f32 + 0.5) / n as f32 - 0.5) * len;
                    let seed = side as u32 * 70 + f * 7 + k;
                    pane(c, x, y, len / n as f32 - 0.55, 1.05, rgb(0.24, 0.23, 0.21), seed);
                    if side % 2 == 0 && (k == 0 || k == n - 1) {
                        balcony(c, x, y - 0.85, len / n as f32 - 0.3, trim * 0.95, seed + 1000);
                    }
                }
            }
            // Fins between the windows.
            c.matte(wash * 0.85);
            for k in 0..=n {
                c.cuboid(v((k as f32 / n as f32 - 0.5) * (len - 0.2), 7.9, 0.08), v(0.22, 10.9, 0.3));
            }
        });
    }
    chiller(c, v(-1.6, 15.5, 0.0), v(1.4, 0.8, 1.4), rgb(0.5, 0.5, 0.48));
    cistern(c, v(1.8, 15.5, -1.0), rgb(0.55, 0.54, 0.50));
    aerial(c, v(0.6, 15.5, 1.2), 2.4);
    telly(c, v(3.9, 13.6, 0.5), 0.4);
    Finish { dusty: 0.25, dust_height: 1.4, reach: 3.0, ..plain() }
}

/// Offices behind a skin of glass, a lit crown on top.
pub(super) fn offices(c: &mut Clay) -> Finish {
    c.speck = 1.0;
    let r = [-6.6, 6.6, -5.6, 5.6];
    let steel = rgb(0.44, 0.47, 0.49);
    c.bevel = 0.06;
    c.stuff(Slot::Concrete, Vec3::splat(0.8), 0.2);
    body(c, grown(r, 0.4), 0.0, 0.35);
    c.paint(steel * 0.7);
    body(c, grown(r, -0.5), 0.3, 2.9);
    glass(c);
    c.plan(2.8, 15.2, 0.0, &oct(r, 0.9));
    c.paint(steel);
    c.plan(2.6, 3.0, 0.0, &oct(grown(r, 0.12), 0.95));
    c.plan(15.1, 15.6, 0.0, &oct(grown(r, 0.12), 0.95));
    c.plan(15.5, 17.2, 0.25, &oct(grown(r, -1.6), 0.8));
    c.bevel = 0.0;
    for side in 0..4usize {
        wall(c, r, side, |c, len| {
            let w = len - 1.8;
            c.paint(steel * 1.15);
            for f in 0..7 {
                c.cuboid(v(0.0, 4.6 + f as f32 * 1.75, 0.09), v(w, 0.2, 0.12));
            }
            c.paint(steel * 0.8);
            // Not a power of two: the glass is shaded at its halves and quarters, which must lie clear
            // of the bars.
            let n = 7;
            for k in 0..=n {
                c.cuboid(v((k as f32 / n as f32 - 0.5) * w, 9.05, 0.11), v(0.1, 12.2, 0.16));
            }
            // Someone always works late.
            c.glow();
            for k in 0..7u32 {
                let s = side as u32 * 37 + k * 5;
                let col = (scatter(s) * n as f32) as i32 as f32;
                let row = (scatter(s + 2) * 6.99) as i32 as f32;
                c.cuboid(
                    v((col + 0.5) / n as f32 * w - w / 2.0, 3.8 + row * 1.75, 0.055),
                    v(w / n as f32 - 0.2, 1.3, 0.05),
                );
            }
        });
        wall(c, grown(r, -0.5), side, |c, len| {
            let n = 5;
            for k in 0..n {
                let x = ((k as f32 + 0.5) / n as f32 - 0.5) * len;
                pane(c, x, 1.6, len / n as f32 - 0.5, 1.9, steel * 0.5, side as u32 * 9 + k as u32);
            }
        });
        // The arcade's pillars.
        wall(c, grown(r, -0.15), side, |c, len| {
            c.stuff(Slot::Concrete, Vec3::ONE, 0.2);
            for k in 0..5 {
                c.cuboid(v((k as f32 / 4.0 - 0.5) * (len - 0.6), 1.5, 0.0), v(0.45, 2.5, 0.45));
            }
        });
        wall(c, grown(r, -1.7), side, |c, len| {
            c.glow().cuboid(v(0.0, 16.4, 0.0), v(len * 0.5, 0.5, 0.2));
        });
    }
    chiller(c, v(2.6, 17.1, 0.6), v(1.8, 0.9, 1.6), rgb(0.5, 0.5, 0.48));
    c.paint(steel);
    c.turned(v(-2.0, 17.1, -0.8), Vec3::Y, &[(0.0, 0.4), (0.5, 0.3), (0.6, 0.1), (3.2, 0.05)], 8);
    Finish { dusty: 0.15, reach: 3.0, ..plain() }
}

/// A shop with flats over it, as they stand in rows in the cities of the East: signs all the way
/// up its front.
fn shop_house(c: &mut Clay, wash: Vec3, signs: [Vec3; 3], seed: u32) -> Finish {
    c.speck = 0.6;
    let r = [-3.3, 3.3, -2.35, 2.3];
    c.bevel = 0.05;
    c.stuff(Slot::Concrete, Vec3::splat(0.75), 0.2);
    body(c, grown(r, 0.05), 0.0, 0.3);
    c.matte(wash);
    body(c, r, 0.25, 7.6);
    c.matte(wash * 1.2);
    rim(c, &oct(r, 0.01), 7.45, 0.6, 0.2);
    c.stuff(Slot::Deck, Vec3::ONE, 0.2);
    body(c, grown(r, -0.12), 7.5, 7.64);
    c.bevel = 0.0;
    for side in 0..4usize {
        wall(c, r, side, |c, len| {
            let n = if side % 2 == 0 { 3u32 } else { 2 };
            for f in 0..2u32 {
                let y = 4.05 + f as f32 * 2.2;
                c.matte(wash * 1.2).cuboid(v(0.0, y - 1.1, 0.03), v(len + 0.1, 0.14, 0.2));
                for k in 0..n {
                    let x = ((k as f32 + 0.5) / n as f32 - 0.5) * len;
                    let s = seed + side as u32 * 31 + f * 5 + k;
                    pane(c, x, y, 1.15, 1.2, rgb(0.55, 0.54, 0.50), s);
                    if scatter(s + 5) > 0.45 {
                        cooler(c, x, y - 0.86);
                    }
                }
            }
            if side == 2 {
                entry(c, 0.8, 0.9, 1.8, wash * 0.8, rgb(0.25, 0.3, 0.3));
            }
        });
    }
    // The shop: a lit counter behind glass, a canopy, a sign its whole width.
    c.set(v(0.0, 0.0, 2.3), FLAT, |c| {
        c.matte(ink()).cuboid(v(0.0, 1.3, 0.0), v(6.0, 2.1, 0.1));
        c.glow().cuboid(v(0.0, 2.15, 0.04), v(5.6, 0.18, 0.1));
        glass(c);
        for x in [-2.0, 2.0] {
            c.cuboid(v(x, 1.15, 0.05), v(1.8, 1.6, 0.08));
        }
        c.matte(rgb(0.55, 0.33, 0.12)).cuboid(v(-2.0, 0.55, 0.35), v(1.9, 0.6, 0.5));
        c.matte(rgb(0.25, 0.42, 0.18)).cuboid(v(2.0, 0.5, 0.35), v(1.9, 0.5, 0.5));
        c.paint(signs[0]).cuboid(v(0.0, 2.8, 0.18), v(6.3, 0.7, 0.25));
        c.paint(rgb(0.86, 0.80, 0.58));
        for k in 0..5 {
            glyph(c, v(-2.1 + k as f32 * 1.05, 2.8, 0.33), 0.42, seed + k);
        }
        for k in 0..6 {
            c.matte(if k % 2 == 0 { signs[0] } else { rgb(0.80, 0.76, 0.66) });
            let a = -3.1 + k as f32 * 1.035;
            sheet(c, [v(a, 2.4, 0.05), v(a, 2.1, 0.75), v(a + 1.035, 2.1, 0.75), v(a + 1.035, 2.4, 0.05)], 0.04);
        }
        // Signs that hang out over the street.
        for (x, y, h, tint) in [(-3.0, 5.3, 3.4, signs[1]), (3.05, 4.7, 2.2, signs[2])] {
            c.metal(rgb(0.2, 0.2, 0.2));
            for s in [-0.3, 0.3] {
                c.rod(v(x, y + s * h, 0.0), v(x, y + s * h, 0.75), 0.035, 4);
            }
            c.paint(tint).cuboid(v(x, y, 0.42), v(0.2, h, 0.62));
            for s in [-1.0, 1.0] {
                c.set(v(x + s * 0.1, y, 0.42), turn(s * PI / 2.0, 0.0, 0.0), |c| {
                    let n = (h / 0.65) as u32;
                    for k in 0..n {
                        c.paint(rgb(0.88, 0.84, 0.66));
                        glyph(c, v(0.0, h / 2.0 - 0.4 - k as f32 * 0.62, 0.02), 0.4, seed + 20 + k);
                    }
                });
            }
        }
    });
    cistern(c, v(-1.8, 7.6, -1.2), rgb(0.42, 0.45, 0.46));
    c.matte(wash * 0.9);
    body(c, [0.6, 2.4, -1.9, -0.3], 7.55, 9.0);
    c.matte(wash * 1.2);
    body(c, [0.45, 2.55, -2.05, -0.15], 8.95, 9.1);
    telly(c, v(-2.6, 7.6, 1.2), 0.5);
    aerial(c, v(1.4, 9.1, -1.1), 1.4);
    Finish { dusty: 0.3, ..plain() }
}

/// Strokes that look like writing from where anyone sees them, and say nothing.
fn glyph(c: &mut Clay, at: Vec3, s: f32, seed: u32) {
    if c.far {
        return;
    }
    let on = |k: u32| scatter(seed * 5 + k) > 0.4;
    for k in 0..3 {
        if on(k) || k == 1 {
            c.cuboid(at + v(0.0, (k as f32 - 1.0) * s * 0.4, 0.0), v(s * 0.95, s * 0.13, 0.04));
        }
        if on(k + 3) {
            c.cuboid(at + v((k as f32 - 1.0) * s * 0.36, 0.0, 0.0), v(s * 0.13, s * 0.95, 0.04));
        }
    }
}

pub(super) fn shop_house_red(c: &mut Clay) -> Finish {
    shop_house(c, rgb(0.62, 0.58, 0.50), [rgb(0.55, 0.10, 0.08), rgb(0.12, 0.28, 0.42), rgb(0.60, 0.38, 0.08)], 5)
}

pub(super) fn shop_house_blue(c: &mut Clay) -> Finish {
    shop_house(c, rgb(0.50, 0.52, 0.48), [rgb(0.10, 0.30, 0.36), rgb(0.55, 0.12, 0.10), rgb(0.14, 0.36, 0.20)], 61)
}

/// A shop of today: one tall storey behind glass, its sign along the roof.
pub(super) fn store(c: &mut Clay) -> Finish {
    c.speck = 0.7;
    let r = [-4.9, 4.9, -4.2, 3.7];
    let (wash, sign) = (rgb(0.64, 0.61, 0.55), rgb(0.52, 0.14, 0.10));
    c.bevel = 0.06;
    c.stuff(Slot::Concrete, Vec3::splat(0.8), 0.2);
    body(c, [-5.0, 5.0, -4.3, 4.4], 0.0, 0.22);
    c.matte(wash);
    body(c, r, 0.2, 4.0);
    c.matte(wash * 1.2);
    rim(c, &oct(r, 0.01), 3.9, 0.7, 0.25);
    c.stuff(Slot::Deck, Vec3::ONE, 0.2);
    body(c, grown(r, -0.15), 3.95, 4.1);
    c.bevel = 0.0;
    wall(c, r, 0, |c, len| {
        c.paint(rgb(0.16, 0.17, 0.18)).cuboid(v(0.0, 1.45, 0.02), v(len - 0.6, 2.5, 0.14));
        for k in 0..6 {
            if k % 3 == 1 {
                c.glow();
            } else {
                glass(c);
            }
            c.cuboid(v((k as f32 - 2.5) * 1.5, 1.4, 0.06), v(1.36, 2.25, 0.14));
        }
        c.paint(sign).cuboid(v(0.0, 3.6, 0.3), v(len + 0.1, 1.1, 0.7));
        c.paint(rgb(0.88, 0.85, 0.76));
        c.cuboid(v(0.0, 3.05, 0.66), v(len + 0.12, 0.1, 0.04));
        for k in 0..7 {
            glyph(c, v(-2.4 + k as f32 * 0.8, 3.65, 0.67), 0.55, 90 + k);
        }
        c.paint(rgb(0.2, 0.2, 0.21)).cuboid(v(0.0, 1.2, 0.12), v(0.09, 2.0, 0.1));
    });
    for side in 1..4 {
        wall(c, r, side, |c, len| {
            c.paint(sign * 0.9).cuboid(v(0.0, 3.35, 0.01), v(len, 0.35, 0.08));
            ribs(c, len, 0.2, 3.9, 4, 0.35, 0.16);
            if side == 2 {
                gate(c, -2.0, 2.0, 2.0, wash * 0.8, rgb(0.42, 0.43, 0.43));
            } else {
                louvre(c, 0.0, 2.6, 1.2, 0.6);
            }
        });
    }
    chiller(c, v(-2.6, 4.1, -1.4), v(1.8, 0.9, 1.5), rgb(0.5, 0.5, 0.48));
    chiller(c, v(1.4, 4.1, -2.0), v(1.4, 0.7, 1.2), rgb(0.5, 0.5, 0.48));
    // Its sign on a pole of its own.
    c.metal(rgb(0.3, 0.3, 0.3)).rod(v(4.3, 0.2, 4.05), v(4.3, 5.4, 4.05), 0.1, 7);
    c.paint(sign).cuboid(v(4.3, 5.6, 4.05), v(1.1, 1.1, 0.3));
    c.paint(rgb(0.88, 0.85, 0.76));
    for s in [-1.0, 1.0] {
        glyph(c, v(4.3, 5.6, 4.05 + s * 0.16), 0.75, 40);
    }
    Finish { dusty: 0.3, ..plain() }
}

/// A roof of the East over `r`: it sweeps out over the walls and up at its corners. The eave
/// lies at `y0`; `top` is how much of it is left at `y1`.
fn swept(c: &mut Clay, r: [f32; 4], y0: f32, y1: f32, over: f32, top: f32, clay: Vec3) {
    let o = grown(r, over);
    let (mx, mz) = ((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0);
    let (hx, hz) = ((o[1] - o[0]) / 2.0, (o[3] - o[2]) / 2.0);
    // Its ridge is as long as the roof is longer than wide.
    let (tx, tz) = if hx >= hz { (hx - hz * (1.0 - top), hz * top) } else { (hx * top, hz - hx * (1.0 - top)) };
    let point = |side: usize, u: f32, t: f32| {
        let along = u * 2.0 - 1.0;
        // Steep near the ridge, flat at the eave.
        let f = 1.0 - (1.0 - t).powf(1.45);
        let y = y1 + (y0 - y1) * f + 0.55 * along.abs().powi(3) * t.powi(4);
        let (x, z) = (tx + (hx - tx) * t, tz + (hz - tz) * t);
        let p = [(along * x, z), (x, -along * z), (-along * x, -z), (-x, along * z)][side];
        v(mx + p.0, y, mz + p.1)
    };
    for side in 0..4 {
        c.matte(clay * 0.85);
        c.sheet((8, 6), 0.12, |u, t| point(side, u, t));
        if !c.far {
            let len = if side % 2 == 0 { hx } else { hz };
            let n = (len / 0.24) as usize;
            for k in 0..n {
                let u = (k as f32 + 0.5) / n as f32;
                c.matte(clay * (0.9 + 0.3 * scatter(k as u32 + side as u32 * 50)));
                let path: Vec<Vec3> = [0.0, 0.35, 0.7, 1.0].map(|t| point(side, u, t) + Vec3::Y * 0.03).to_vec();
                c.wire(&path, 0.06, 4);
            }
        }
        c.matte(clay * 1.25);
        let hip: Vec<Vec3> = [0.0, 0.3, 0.6, 0.85, 1.0].map(|t| point(side, 1.0, t) + Vec3::Y * 0.08).to_vec();
        c.wire(&hip, 0.11, 5);
    }
    if top < 0.2 {
        c.matte(clay * 1.25);
        c.cuboid(v(mx, y1 + 0.12, mz), v(tx * 2.0 + 0.4, 0.34, tz * 2.0 + 0.24));
        for s in [-1.0, 1.0] {
            c.set(v(mx + s * tx, y1 + 0.4, mz), turn(0.0, 0.0, -s * 0.5), |c| c.cuboid(Vec3::ZERO, v(0.22, 0.6, 0.2)));
        }
    }
}

/// A hall of the old empire: red pillars on a terrace under two sweeping roofs.
pub(super) fn temple(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    let (red, clay) = (rgb(0.42, 0.09, 0.06), rgb(0.52, 0.34, 0.08));
    c.bevel = 0.06;
    c.matte(rgb(0.72, 0.69, 0.61));
    body(c, [-5.2, 5.2, -3.7, 3.5], 0.0, 0.5);
    body(c, [-4.9, 4.9, -3.4, 3.2], 0.45, 0.95);
    for k in 0..4 {
        let k = k as f32;
        c.cuboid(v(0.0, 0.12 + k * 0.24, 3.75 - k * 0.14), v(2.6, 0.24, 0.8));
    }
    let r = [-3.7, 3.7, -2.2, 2.0];
    c.matte(red);
    body(c, r, 0.9, 3.7);
    let gallery = grown(r, 0.8);
    c.bevel = 0.0;
    for side in 0..4 {
        wall(c, gallery, side, |c, len| {
            let n = if side % 2 == 0 { 6 } else { 4 };
            c.matte(red * 1.25);
            for k in 0..n {
                let x = (k as f32 / (n - 1) as f32 - 0.5) * (len - 0.3);
                c.rod(v(x, 0.9, -0.15), v(x, 3.35, -0.15), 0.16, 8);
            }
            c.matte(rgb(0.13, 0.30, 0.30)).cuboid(v(0.0, 3.2, -0.15), v(len, 0.34, 0.24));
            c.matte(rgb(0.62, 0.46, 0.14)).cuboid(v(0.0, 3.2, -0.01), v(len, 0.08, 0.04));
        });
        wall(c, r, side, |c, len| {
            // Screens of lattice, lit from within.
            let n = if side % 2 == 0 { 5 } else { 3 };
            for k in 0..n {
                let x = ((k as f32 + 0.5) / n as f32 - 0.5) * len;
                let w = len / n as f32 - 0.35;
                if (k + side) % 2 == 0 {
                    c.glow();
                } else {
                    c.matte(rgb(0.12, 0.05, 0.03));
                }
                c.cuboid(v(x, 2.0, 0.02), v(w, 1.7, 0.08));
                c.matte(rgb(0.58, 0.42, 0.12));
                for j in 0..5 {
                    c.cuboid(v(x + (j as f32 / 4.0 - 0.5) * w, 2.0, 0.05), v(0.05, 1.7, 0.08));
                }
                for j in 0..4 {
                    c.cuboid(v(x, 1.2 + j as f32 * 0.55, 0.05), v(w, 0.05, 0.08));
                }
            }
        });
    }
    c.bevel = 0.04;
    swept(c, grown(r, 0.6), 3.4, 4.7, 0.7, 0.62, clay);
    c.matte(red);
    let up = grown(r, -0.5);
    body(c, up, 4.3, 5.3);
    c.matte(rgb(0.13, 0.30, 0.30));
    body(c, grown(up, 0.12), 5.05, 5.35);
    swept(c, up, 5.25, 7.3, 1.0, 0.05, clay);
    c.matte(rgb(0.36, 0.33, 0.28));
    for s in [-1.0, 1.0] {
        // A lion either side of the steps.
        c.set(v(s * 1.8, 0.0, 3.75), FLAT, |c| {
            c.cuboid(v(0.0, 0.25, 0.0), v(0.5, 0.5, 0.6));
            c.lump(v(0.0, 0.72, -0.05), FLAT, v(0.4, 0.6, 0.5), 7);
            c.lump(v(0.0, 1.05, 0.14), FLAT, v(0.36, 0.36, 0.36), 7);
        });
    }
    Finish { dusty: 0.25, ..plain() }
}

/// A merchant's house of the East: two storeys, each with its own swept roof, and lanterns.
pub(super) fn tea_house(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    let (wash, clay) = (rgb(0.76, 0.70, 0.57), rgb(0.24, 0.27, 0.27));
    let red = rgb(0.45, 0.11, 0.07);
    let r = [-3.4, 3.4, -2.5, 2.4];
    c.bevel = 0.05;
    c.matte(stone() * 0.8);
    body(c, grown(r, 0.2), 0.0, 0.35);
    c.matte(wash);
    body(c, r, 0.3, 3.3);
    let up = [-2.5, 2.5, -1.8, 1.7];
    body(c, up, 3.8, 6.4);
    c.bevel = 0.0;
    for side in 0..4usize {
        for (r, y, n) in [(r, 1.75, if side % 2 == 0 { 3u32 } else { 2 }), (up, 5.3, if side % 2 == 0 { 3 } else { 2 })]
        {
            wall(c, r, side, |c, len| {
                c.matte(red);
                for k in 0..=n {
                    c.cuboid(v((k as f32 / n as f32 - 0.5) * (len - 0.1), y, 0.02), v(0.2, 2.5, 0.16));
                }
                for h in [-1.15, 1.1] {
                    c.cuboid(v(0.0, y + h, 0.02), v(len, 0.18, 0.16));
                }
                for k in 0..n {
                    let x = ((k as f32 + 0.5) / n as f32 - 0.5) * len;
                    if side == 0 && k == 1 && y < 3.0 {
                        entry(c, x, 1.2, 2.0, red, rgb(0.2, 0.08, 0.05));
                    } else {
                        pane(c, x, y, len / n as f32 - 0.7, 1.3, red * 0.8, side as u32 * 9 + k + y as u32);
                    }
                }
            });
        }
    }
    c.bevel = 0.04;
    swept(c, r, 3.2, 4.4, 0.6, 0.66, clay);
    swept(c, up, 6.3, 8.2, 0.85, 0.05, clay);
    c.paint(rgb(0.60, 0.44, 0.12)).cuboid(v(0.0, 3.15, 2.62), v(2.2, 0.6, 0.12));
    c.paint(red);
    for k in 0..3 {
        glyph(c, v(-0.6 + k as f32 * 0.6, 3.15, 2.7), 0.38, 12 + k);
    }
    for x in [-2.7, -1.5, 1.5, 2.7] {
        c.matte(ink()).rod(v(x, 3.1, 2.75), v(x, 2.75, 2.75), 0.02, 4);
        c.paint(rgb(0.62, 0.10, 0.06)).lump(v(x, 2.5, 2.75), FLAT, v(0.42, 0.5, 0.42), 9);
        c.glow().cuboid(v(x, 2.24, 2.75), v(0.16, 0.06, 0.16));
    }
    Finish { dusty: 0.3, ..plain() }
}

/// A stretch of an old city's wall: battlements, a walk along the top.
pub(super) fn rampart(c: &mut Clay) -> Finish {
    c.speck = 0.7;
    let brick = rgb(0.44, 0.36, 0.29);
    c.bevel = 0.06;
    c.matte(stone() * 0.75);
    c.tapered(0.0, [-6.0, 6.0, -2.75, 2.75], 0.9, [-6.0, 6.0, -2.65, 2.65]);
    c.matte(brick);
    c.tapered(0.85, [-6.0, 6.0, -2.55, 2.55], 4.2, [-6.0, 6.0, -2.2, 2.2]);
    c.matte(brick * 1.2).cuboid(v(0.0, 4.15, 0.0), v(12.0, 0.18, 4.7));
    c.stuff(Slot::Concrete, rgb(0.6, 0.55, 0.47), 0.2).cuboid(v(0.0, 4.26, 0.0), v(12.0, 0.1, 4.2));
    c.bevel = 0.03;
    for s in [-1.0, 1.0] {
        c.matte(brick * 1.1).cuboid(v(0.0, 4.45, s * 2.15), v(12.0, 0.5, 0.36));
        for k in 0..8 {
            c.cuboid(v(-5.25 + k as f32 * 1.5, 4.95, s * 2.15), v(0.85, 0.7, 0.36));
        }
    }
    if !c.far {
        for s in [0.0, PI] {
            c.set(Vec3::ZERO, turn(s, 0.0, 0.0), |c| {
                for k in 0..42u32 {
                    let (x, y) = (scatter(k) * 11.0 - 5.5, 1.1 + scatter(k + 60) * 2.8);
                    c.matte(brick * (0.75 + 0.6 * scatter(k + 99)));
                    c.cuboid(v(x, y, 2.55 - (y - 0.85) * 0.105), v(0.62, 0.24, 0.07));
                }
            });
        }
    }
    Finish { dusty: 0.4, ..plain() }
}

/// An arch of depth `d` in a wall, dark inside.
fn arch(c: &mut Clay, x: f32, w: f32, h: f32, frame: Vec3, lit: bool) {
    let outline = |g: f32| {
        let (r, s) = (w / 2.0 + g, h - w / 2.0);
        let mut o = vec![(x - r, 0.02), (x + r, 0.02)];
        o.extend((0..=8).map(|k| k as f32 / 8.0 * PI).map(|a| (x + a.cos() * r, s + a.sin() * r)));
        o
    };
    c.matte(frame);
    bay(c, -0.1, 0.07, &outline(0.16));
    if lit {
        c.glow();
    } else {
        c.matte(ink());
    }
    bay(c, -0.1, 0.1, &outline(0.0));
}

/// A house of the desert's towns, `floors` high: arches on the street, a wooden bay window over
/// them, a parapet round the roof everybody sleeps on in summer.
fn bazaar(c: &mut Clay, wash: Vec3, tint: Vec3, seed: u32) -> Finish {
    c.speck = 0.55;
    let r = [-3.3, 3.3, -3.0, 3.0];
    c.bevel = 0.09;
    c.matte(wash);
    c.tapered(0.0, grown(r, 0.05), 6.9, grown(r, -0.05));
    c.matte(wash * 1.12);
    rim(c, &oct(grown(r, -0.1), 0.01), 6.8, 0.75, 0.24);
    c.matte(wash * 0.85);
    body(c, grown(r, -0.25), 6.8, 6.94);
    c.bevel = 0.0;
    for side in 0..4usize {
        wall(c, r, side, |c, len| {
            c.matte(wash * 1.15);
            for y in [2.6, 4.75] {
                c.cuboid(v(0.0, y, 0.0), v(len + 0.1, 0.14, 0.16));
            }
            if side == 0 {
                for (k, x) in [-2.1, 0.0, 2.1].into_iter().enumerate() {
                    arch(c, x, 1.4, 2.25, wash * 1.2, k == 2);
                }
                c.set(v(0.0, 0.0, 0.1), FLAT, |c| {
                    c.matte(tint).cuboid(v(0.0, 0.85, 0.02), v(1.1, 1.7, 0.08));
                    c.matte(wood() * 1.2).cuboid(v(-2.1, 0.4, 0.35), v(1.4, 0.75, 0.6));
                    c.matte(rgb(0.60, 0.30, 0.10)).cuboid(v(-2.1, 0.82, 0.35), v(1.2, 0.14, 0.5));
                });
            } else {
                for (k, x) in [-0.28, 0.28].into_iter().enumerate() {
                    shuttered(c, x * len, 1.55, 0.6, 0.85, tint, seed + side as u32 * 7 + k as u32);
                }
            }
            for f in 0..2u32 {
                let y = 3.75 + f as f32 * 2.1;
                for (k, x) in [-0.32f32, 0.0, 0.32].into_iter().enumerate() {
                    if side == 0 && f == 0 && k == 1 {
                        continue;
                    }
                    let s = seed + side as u32 * 23 + f * 5 + k as u32;
                    if (k + f as usize + side) % 3 == 2 {
                        cooler(c, x * len, y);
                    } else {
                        shuttered(c, x * len, y, 0.6, 0.95, tint, s);
                    }
                }
            }
            // The ends of the roof beams.
            if !c.far {
                c.matte(wood());
                for k in 0..7 {
                    c.cuboid(v((k as f32 / 6.0 - 0.5) * (len - 0.7), 6.45, 0.08), v(0.15, 0.15, 0.4));
                }
            }
        });
    }
    // The bay window of carved wood.
    c.set(v(0.0, 0.0, 3.0), FLAT, |c| {
        c.matte(wood() * 1.25).cuboid(v(0.0, 3.75, 0.35), v(1.7, 1.75, 0.8));
        c.matte(wood() * 0.8);
        for k in 0..6 {
            c.cuboid(v(-0.7 + k as f32 * 0.28, 3.85, 0.76), v(0.09, 1.2, 0.06));
        }
        for y in [2.85, 3.3, 4.4, 4.7] {
            c.cuboid(v(0.0, y, 0.38), v(1.85, 0.1, 0.92));
        }
        for x in [-0.65, 0.65] {
            c.rod(v(x, 2.8, 0.6), v(x, 2.3, 0.05), 0.07, 5);
        }
        c.matte(tint);
        c.sheet((6, 4), 0.04, |u, t| v(-3.1 + 1.95 * u, 2.65 - 0.5 * t - 0.12 * (u * PI).sin() * t, 0.1 + 1.0 * t));
        c.matte(tint.zxy());
        c.sheet((6, 4), 0.04, |u, t| v(1.1 + 1.95 * u, 2.65 - 0.5 * t - 0.12 * (u * PI).sin() * t, 0.1 + 1.0 * t));
    });
    cistern(c, v(-2.1, 6.94, -1.9), rgb(0.56, 0.55, 0.50));
    telly(c, v(2.2, 6.94, 1.9), 0.4);
    telly(c, v(1.2, 6.94, -2.1), 0.9);
    c.matte(wood());
    for p in [v(-2.4, 6.9, 0.6), v(2.3, 6.9, -0.6)] {
        c.rod(p, p + Vec3::Y * 1.5, 0.05, 5);
    }
    washing(c, v(-2.4, 8.3, 0.6), v(2.3, 8.3, -0.6), seed);
    c.matte(wash * 0.95);
    body(c, [0.4, 2.4, -1.8, -0.2], 6.9, 8.5);
    c.matte(wash * 1.12);
    body(c, [0.3, 2.5, -1.9, -0.1], 8.45, 8.6);
    plain()
}

pub(super) fn bazaar_ochre(c: &mut Clay) -> Finish {
    bazaar(c, rgb(0.74, 0.59, 0.40), rgb(0.18, 0.36, 0.40), 3)
}

pub(super) fn bazaar_white(c: &mut Clay) -> Finish {
    bazaar(c, rgb(0.76, 0.70, 0.59), rgb(0.42, 0.20, 0.13), 44)
}

/// A low house of mud and stone round a yard, stairs up its side.
fn courtyard(c: &mut Clay, wash: Vec3, tint: Vec3, seed: u32) -> Finish {
    c.speck = 0.55;
    c.bevel = 0.1;
    let (low, high) = ([-4.2, 1.2, -3.4, 1.0], [0.9, 4.2, -3.4, 1.6]);
    for (r, h) in [(low, 2.7), (high, 4.0)] {
        c.matte(wash);
        c.tapered(0.0, grown(r, 0.05), h, grown(r, -0.05));
        c.matte(wash * 1.1);
        rim(c, &oct(grown(r, -0.1), 0.01), h - 0.1, 0.6, 0.24);
        c.matte(wash * 0.82);
        body(c, grown(r, -0.25), h - 0.1, h + 0.04);
    }
    c.bevel = 0.0;
    for (r, h, b) in [(low, 2.7f32, 0u32), (high, 4.0, 40)] {
        for side in 0..4usize {
            wall(c, r, side, |c, len| {
                if !c.far {
                    c.matte(wood());
                    let n = (len / 0.9) as usize;
                    for k in 0..n {
                        c.cuboid(v(((k as f32 + 0.5) / n as f32 - 0.5) * len, h - 0.35, 0.08), v(0.15, 0.15, 0.42));
                    }
                }
                if side == 0 {
                    arch(c, if b == 0 { -1.3 } else { 0.4 }, 1.2, 2.0, wash * 1.2, false);
                    c.matte(tint).cuboid(v(if b == 0 { -1.3 } else { 0.4 }, 0.8, 0.08), v(0.95, 1.55, 0.08));
                    shuttered(c, if b == 0 { 0.9 } else { -0.95 }, 1.5, 0.6, 0.8, tint, seed + b);
                } else {
                    for (k, x) in [-0.25f32, 0.25].into_iter().enumerate() {
                        shuttered(c, x * len, 1.6, 0.55, 0.75, tint, seed + b + side as u32 * 3 + k as u32);
                    }
                }
                if b > 0 && side < 2 {
                    shuttered(c, 0.0, 3.1, 0.55, 0.75, tint, seed + b + side as u32 * 3 + 9);
                }
            });
        }
    }
    // The yard: a wall with a gate, an awning, a well, the stairs to the roof.
    c.bevel = 0.08;
    c.matte(wash * 0.92);
    c.cuboid(v(-4.1, 0.75, 2.2), v(0.3, 1.5, 2.7));
    c.cuboid(v(-2.9, 0.75, 3.5), v(2.6, 1.5, 0.3));
    c.cuboid(v(2.4, 0.75, 3.5), v(3.6, 1.5, 0.3));
    c.cuboid(v(4.1, 0.75, 2.6), v(0.3, 1.5, 2.0));
    for x in [-1.55, 0.6] {
        c.cuboid(v(x, 1.0, 3.5), v(0.45, 2.0, 0.45));
    }
    c.matte(wash);
    for k in 0..7 {
        let k = k as f32;
        c.cuboid(v(0.75 - k * 0.32, 0.18 + k * 0.19, 1.32), v(0.34, 0.36 + k * 0.38, 0.62));
    }
    c.matte(wood());
    for x in [-3.9, -1.9] {
        c.rod(v(x, 0.0, 2.6), v(x, 1.95, 2.6), 0.06, 5);
    }
    c.matte(tint * 1.1);
    c.sheet((6, 5), 0.04, |u, t| {
        v(-4.0 + 2.2 * u, 2.4 - 0.45 * t - 0.16 * (u * PI).sin() * (t * PI).sin(), 0.95 + 1.75 * t)
    });
    c.matte(stone()).turned(v(2.7, 0.0, 2.6), Vec3::Y, &[(0.0, 0.48), (0.6, 0.45), (0.6, 0.3), (0.2, 0.3)], 12);
    case(c, v(-3.5, 0.0, 1.6), 0.2, v(0.7, 0.55, 0.6), wood() * 1.4);
    cistern(c, v(3.2, 4.0, -2.4), rgb(0.15, 0.17, 0.18));
    telly(c, v(-3.4, 2.7, -2.4), 0.6);
    c.matte(wood()).rod(v(-3.0, 2.7, -0.4), v(-3.0, 4.2, -0.4), 0.05, 5);
    washing(c, v(-3.0, 4.1, -0.4), v(0.85, 3.7, -0.9), seed);
    plain()
}

pub(super) fn courtyard_ochre(c: &mut Clay) -> Finish {
    courtyard(c, rgb(0.70, 0.54, 0.36), rgb(0.20, 0.34, 0.38), 9)
}

pub(super) fn courtyard_white(c: &mut Clay) -> Finish {
    courtyard(c, rgb(0.78, 0.72, 0.62), rgb(0.24, 0.36, 0.24), 71)
}

/// Flats in a city that has seen fighting: a frame of raw concrete, some of its walls gone.
pub(super) fn tenement(c: &mut Clay) -> Finish {
    c.speck = 0.8;
    let r = [-5.0, 5.0, -3.0, 3.0];
    let wash = rgb(0.62, 0.55, 0.45);
    let tints = [rgb(0.24, 0.36, 0.40), rgb(0.48, 0.26, 0.16), rgb(0.34, 0.38, 0.26)];
    c.bevel = 0.04;
    c.matte(ink());
    body(c, grown(r, -0.5), 0.0, 10.7);
    c.stuff(Slot::Concrete, rgb(0.72, 0.66, 0.58), 0.2);
    for f in 0..6 {
        let y = [0.12, 2.5, 4.55, 6.6, 8.65, 10.7][f];
        c.cuboid(v(0.0, y, 0.0), v(10.2, 0.24, 6.2));
    }
    for x in [-4.9, -1.65, 1.65, 4.9] {
        for z in [-2.9, 2.9] {
            c.cuboid(v(x, 5.35, z), v(0.32, 10.7, 0.32));
        }
    }
    c.bevel = 0.0;
    for side in 0..4usize {
        wall(c, grown(r, -0.12), side, |c, len| {
            let n = if side % 2 == 0 { 3u32 } else { 2 };
            let w = len / n as f32;
            for f in 0..5u32 {
                let y = [1.3, 3.55, 5.6, 7.65, 9.7][f as usize];
                for k in 0..n {
                    let x = (k as f32 + 0.5 - n as f32 / 2.0) * w;
                    let seed = side as u32 * 91 + f * 11 + k;
                    if scatter(seed + 300) > 0.86 && f > 0 {
                        // Shot away: a jagged rest of the wall.
                        c.matte(wash * 0.8);
                        c.cuboid(v(x - w * 0.3, y - 0.65, 0.0), v(w * 0.35, 0.6, 0.12));
                        c.cuboid(v(x + w * 0.22, y - 0.8, 0.0), v(w * 0.5, 0.3, 0.12));
                        continue;
                    }
                    c.matte(wash * (0.9 + 0.2 * scatter(seed))).cuboid(v(x, y, 0.0), v(w - 0.2, 1.86, 0.12));
                    c.set(v(0.0, 0.0, 0.05), FLAT, |c| {
                        if f == 0 && side < 2 {
                            c.metal(rgb(0.42, 0.42, 0.40) * (0.8 + 0.4 * scatter(seed + 1)));
                            c.cuboid(v(x, y - 0.15, 0.02), v(w - 0.9, 1.5, 0.08));
                            c.matte(tints[seed as usize % 3]).cuboid(v(x, y + 0.75, 0.06), v(w - 0.7, 0.34, 0.12));
                            return;
                        }
                        let tint = tints[(seed as usize * 7) % 3];
                        if side % 2 == 0 && (seed + f).is_multiple_of(2) && f > 0 {
                            pane(c, x, y - 0.1, 0.85, 1.35, wash * 0.7, seed);
                            balcony(c, x, y - 0.92, w * 0.75, wash * 1.05, seed + 6);
                        } else {
                            for s in [-0.24, 0.24] {
                                shuttered(c, x + s * w, y + 0.05, 0.5, 0.85, tint, seed * 2 + (s > 0.0) as u32);
                            }
                            if scatter(seed + 8) > 0.6 {
                                cooler(c, x, y - 0.3);
                            }
                        }
                    });
                }
            }
        });
    }
    c.matte(wash);
    rim(c, &oct([-5.0, 5.0, -3.0, 3.0], 0.01), 10.75, 0.45, 0.16);
    body(c, [-3.6, -1.6, -1.8, 0.2], 10.75, 12.3);
    cistern(c, v(1.2, 10.8, -1.4), rgb(0.15, 0.17, 0.18));
    cistern(c, v(2.7, 10.8, -1.2), rgb(0.60, 0.59, 0.54));
    for (x, z) in [(-4.1, 1.8), (3.9, 1.6), (0.2, 1.9)] {
        telly(c, v(x, 10.8, z), x * 0.2);
    }
    aerial(c, v(-2.4, 12.3, -0.8), 1.6);
    Finish { reach: 2.5, ..plain() }
}

/// Half a ball on a drum, with a knob on top.
fn dome(c: &mut Clay, at: Vec3, r: f32, drum: f32, tint: Vec3, wash: Vec3) {
    c.matte(wash).turned(
        at,
        Vec3::Y,
        &[(0.0, r * 1.04), (drum, r * 1.04), (drum + 0.08, r * 1.12), (drum + 0.2, r * 1.12)],
        20,
    );
    let ring: Vec<(f32, f32)> =
        (0..=8).map(|k| k as f32 / 8.0 * PI / 2.0).map(|a| (a.sin() * r * 1.05, a.cos().max(0.02) * r)).collect();
    c.paint(tint).turned(at + Vec3::Y * (drum + 0.18), Vec3::Y, &ring, 24);
    let top = at + Vec3::Y * (drum + r * 1.05 + 0.1);
    c.metal(rgb(0.62, 0.48, 0.18));
    c.turned(
        top,
        Vec3::Y,
        &[(0.0, r * 0.12), (r * 0.12, r * 0.05), (r * 0.2, r * 0.1), (r * 0.3, r * 0.03), (r * 0.55, 0.01)],
        8,
    );
}

/// A great house of the desert: a dome over its hall, an arcade before it, turrets at its corners.
pub(super) fn domed_hall(c: &mut Clay) -> Finish {
    c.speck = 0.7;
    let r = [-6.4, 6.4, -4.6, 4.2];
    let (wash, tint) = (rgb(0.76, 0.64, 0.46), rgb(0.16, 0.36, 0.38));
    c.bevel = 0.09;
    c.stuff(Slot::Concrete, rgb(0.8, 0.72, 0.6), 0.2);
    body(c, [-6.8, 6.8, -5.0, 5.0], 0.0, 0.4);
    c.matte(wash);
    body(c, r, 0.35, 4.4);
    c.matte(wash * 1.15);
    rim(c, &oct(r, 0.01), 4.3, 0.5, 0.26);
    c.matte(wash * 0.85);
    body(c, grown(r, -0.2), 4.3, 4.45);
    // Its hall, higher than the rest, with a gate that is higher still.
    c.matte(wash);
    body(c, [-3.0, 3.0, -3.2, 2.8], 4.3, 5.4);
    body(c, [-2.0, 2.0, 3.9, 4.75], 0.35, 5.2);
    c.matte(tint);
    body(c, [-2.05, 2.05, 3.85, 4.8], 4.75, 5.0);
    dome(c, v(0.0, 5.35, -0.2), 2.3, 0.6, tint, wash * 1.1);
    c.bevel = 0.03;
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            let at = v(x * 6.1, 0.35, z * 4.2 - 0.2);
            c.matte(wash * 1.08).turned(at, Vec3::Y, &[(0.0, 0.85), (5.2, 0.75), (5.3, 0.95), (5.5, 0.95)], 10);
            dome(c, at + Vec3::Y * 5.45, 0.7, 0.3, tint, wash * 1.1);
        }
    }
    c.bevel = 0.0;
    for side in 0..4usize {
        wall(c, r, side, |c, len| {
            let n = if side % 2 == 0 { 7 } else { 5 };
            for k in 0..n {
                let x = ((k as f32 + 0.5) / n as f32 - 0.5) * (len - 1.6);
                if side == 0 && x.abs() < 2.1 {
                    continue;
                }
                c.set(v(0.0, 0.4, 0.0), FLAT, |c| arch(c, x, 1.0, 2.4, wash * 1.2, (k + side) % 3 == 0));
            }
            c.matte(tint).cuboid(v(0.0, 3.55, 0.0), v(len, 0.3, 0.08));
        });
    }
    c.set(v(0.0, 0.4, 4.75), FLAT, |c| {
        arch(c, 0.0, 2.3, 3.7, tint, false);
        c.matte(wood()).cuboid(v(0.0, 1.2, 0.1), v(1.9, 2.4, 0.08));
        c.metal(rgb(0.62, 0.48, 0.18));
        for x in [-0.12, 0.12] {
            c.cuboid(v(x, 1.2, 0.16), v(0.08, 0.5, 0.06));
        }
    });
    Finish { dusty: 0.45, reach: 2.5, ..plain() }
}

/// A slender tower with a gallery near its top.
pub(super) fn minaret(c: &mut Clay) -> Finish {
    c.speck = 0.4;
    let (wash, tint) = (rgb(0.76, 0.65, 0.48), rgb(0.16, 0.36, 0.38));
    c.bevel = 0.05;
    c.matte(wash);
    body(c, [-1.25, 1.25, -1.25, 1.25], 0.0, 3.0);
    c.matte(wash * 1.15);
    body(c, [-1.38, 1.38, -1.38, 1.38], 2.9, 3.15);
    c.matte(wash).turned(
        v(0.0, 3.1, 0.0),
        Vec3::Y,
        &[(0.0, 1.1), (6.2, 0.86), (6.6, 1.3), (6.85, 1.35), (6.86, 0.8)],
        14,
    );
    c.paint(tint);
    for y in [4.6, 7.0] {
        hoop(c, v(0.0, y, 0.0), Vec3::Y, 1.06 - (y - 3.1) * 0.036, 0.3);
    }
    c.matte(wash * 1.1).turned(v(0.0, 9.9, 0.0), Vec3::Y, &[(0.0, 0.66), (1.5, 0.6), (1.6, 0.85), (1.75, 0.85)], 12);
    dome(c, v(0.0, 11.6, 0.0), 0.68, 0.05, tint, wash);
    c.bevel = 0.0;
    c.matte(wash * 1.1);
    if !c.far {
        for k in 0..14 {
            let (s, z) = (k as f32 * TAU / 14.0).sin_cos();
            c.rod(v(s * 1.25, 9.9, z * 1.25), v(s * 1.25, 10.35, z * 1.25), 0.05, 4);
        }
        hoop(c, v(0.0, 10.33, 0.0), Vec3::Y, 1.3, 0.08);
    }
    for side in 0..4usize {
        wall(c, [-1.25, 1.25, -1.25, 1.25], side, |c, _| arch(c, 0.0, 0.9, 2.0, wash * 1.2, side == 1));
        wall(c, [-0.64, 0.64, -0.64, 0.64], side, |c, _| {
            c.matte(ink()).cuboid(v(0.0, 10.6, 0.0), v(0.42, 1.0, 0.06));
        });
        wall(c, [-0.9, 0.9, -0.9, 0.9], side, |c, _| {
            c.matte(ink()).cuboid(v(0.0, 5.8 + side as f32 * 0.6, 0.08), v(0.24, 0.6, 0.1));
        });
    }
    Finish { dusty: 0.4, ..plain() }
}

/// A guard's cabin on four legs.
pub(super) fn guard_tower(c: &mut Clay) -> Finish {
    c.speck = 0.45;
    let grain = rgb(0.38, 0.29, 0.19);
    let foot = [(-1.35, -1.2), (1.35, -1.2), (1.35, 1.2), (-1.35, 1.2)];
    c.bevel = 0.03;
    c.matte(grain);
    let leg = |k: usize, t: f32| {
        let (x, z) = foot[k % 4];
        v(x * (1.0 - 0.18 * t), 5.0 * t, z * (1.0 - 0.18 * t))
    };
    for k in 0..4 {
        c.rod(leg(k, 0.0), leg(k, 1.0), 0.13, 6);
        for (a, b) in [(0.08, 0.5), (0.5, 0.95)] {
            c.rod(leg(k, a), leg(k + 1, b), 0.07, 4);
            c.rod(leg(k + 1, a), leg(k, b), 0.07, 4);
            c.rod(leg(k, b), leg(k + 1, b), 0.08, 4);
        }
    }
    let r = [-1.45, 1.45, -1.3, 1.3];
    c.matte(grain * 1.2);
    body(c, grown(r, 0.12), 4.9, 5.1);
    // Boards to the breast, open above, a rail and sandbags.
    for side in 0..4 {
        wall(c, r, side, |c, len| {
            let n = 7;
            for k in 0..n {
                c.matte(grain * (0.85 + 0.45 * scatter(k as u32 + side as u32 * 9)));
                c.cuboid(v(((k as f32 + 0.5) / n as f32 - 0.5) * len, 5.55, 0.0), v(len / n as f32 - 0.03, 1.0, 0.08));
            }
            c.matte(grain * 0.8).cuboid(v(0.0, 6.08, 0.02), v(len + 0.1, 0.1, 0.16));
        });
    }
    c.matte(grain * 0.8);
    for (x, z) in [(-1.4, -1.25), (1.4, -1.25), (1.4, 1.25), (-1.4, 1.25)] {
        c.cuboid(v(x, 6.1, z), v(0.15, 2.1, 0.15));
    }
    let tin = rgb(0.34, 0.33, 0.30);
    for s in [-1.0, 1.0] {
        iron(c, [v(-1.85, 7.85, 0.0), v(-1.85, 7.05, s * 1.75), v(1.85, 7.05, s * 1.75), v(1.85, 7.85, 0.0)], tin);
    }
    c.set(v(0.5, 6.15, 1.3), FLAT, |c| bags(c, Vec3::ZERO, 2, 4));
    c.metal(rgb(0.25, 0.25, 0.25)).rod(v(-0.8, 6.1, 1.35), v(-0.8, 6.4, 1.45), 0.05, 5);
    c.turned(v(-0.8, 6.5, 1.25), v(0.0, -0.35, 1.0), &[(0.0, 0.14), (0.12, 0.26), (0.4, 0.28)], 10);
    c.glow().turned(v(-0.8, 6.37, 1.62), v(0.0, -0.35, 1.0), &[(0.0, 0.22), (0.03, 0.22)], 10);
    // The ladder.
    c.matte(grain * 1.3);
    for x in [-0.28, 0.28] {
        c.rod(v(x, 0.0, -1.65), v(x, 5.5, -1.42), 0.05, 4);
    }
    if !c.far {
        for k in 0..13 {
            let y = 0.35 + k as f32 * 0.4;
            c.rod(v(-0.28, y, -1.64 + y * 0.04), v(0.28, y, -1.64 + y * 0.04), 0.035, 4);
        }
    }
    Finish { dusty: 0.4, ..plain() }
}

/// A works hall of brick with a saw-tooth roof.
pub(super) fn warehouse(c: &mut Clay) -> Finish {
    c.speck = 0.8;
    let r = [-5.7, 5.7, -4.3, 4.0];
    let brick = rgb(0.38, 0.22, 0.16);
    c.bevel = 0.06;
    c.stuff(Slot::Concrete, Vec3::splat(0.75), 0.2);
    body(c, [-5.8, 5.8, -4.4, 4.7], 0.0, 0.32);
    c.matte(brick);
    body(c, r, 0.25, 3.9);
    c.matte(stone());
    body(c, grown(r, 0.08), 3.8, 4.0);
    c.bevel = 0.03;
    // Three teeth, glass to the north.
    for k in 0..3 {
        let x0 = -5.6 + k as f32 * 3.74;
        c.matte(brick * 0.95);
        bay(c, -4.2, 3.9, &[(x0, 3.95), (x0 + 3.7, 3.95), (x0 + 0.5, 5.4)]);
        iron(
            c,
            [v(x0 + 0.42, 5.52, -4.45), v(x0 + 3.74, 4.02, -4.45), v(x0 + 3.74, 4.02, 4.15), v(x0 + 0.42, 5.52, 4.15)],
            rgb(0.36, 0.34, 0.32),
        );
        for j in 0..5 {
            glass(c);
            c.set(v(x0 + 0.24, 4.7, -3.4 + j as f32 * 1.62), turn(-PI / 2.0, 0.0, 0.0), |c| {
                c.within(Affine3A::from_rotation_x(-0.33), |c| c.cuboid(Vec3::ZERO, v(1.35, 1.1, 0.1)));
            });
        }
    }
    c.bevel = 0.0;
    for side in 0..4usize {
        wall(c, r, side, |c, len| {
            c.matte(brick * 1.2);
            let n = if side % 2 == 0 { 5 } else { 4 };
            for k in 0..=n {
                c.cuboid(v((k as f32 / n as f32 - 0.5) * (len - 0.4), 2.05, 0.05), v(0.4, 3.6, 0.22));
            }
            for k in 0..n {
                let x = ((k as f32 + 0.5) / n as f32 - 0.5) * (len - 0.4);
                if side == 0 && (k == 1 || k == 3) {
                    gate(c, x, 1.55, 2.0, rgb(0.30, 0.28, 0.25), rgb(0.26, 0.34, 0.34));
                } else {
                    let seed = side as u32 * 12 + k as u32;
                    c.matte(rgb(0.24, 0.24, 0.23)).cuboid(v(x, 2.55, 0.0), v(1.4, 1.4, 0.1));
                    for j in 0..4u32 {
                        if scatter(seed * 4 + j) > 0.85 {
                            c.matte(ink());
                        } else if scatter(seed * 4 + j) < 0.2 {
                            c.glow();
                        } else {
                            glass(c);
                        }
                        let (dx, dy) = ([-0.33, 0.33][j as usize % 2], [-0.33, 0.33][j as usize / 2]);
                        c.cuboid(v(x + dx, 2.55 + dy, 0.03), v(0.6, 0.6, 0.1));
                    }
                }
            }
        });
    }
    case(c, v(0.0, 0.3, 4.35), 0.1, v(0.8, 0.7, 0.7), wood() * 1.4);
    case(c, v(-0.9, 0.3, 4.35), -0.1, v(0.7, 0.5, 0.6), wood() * 1.2);
    barrel(c, 5.0, 4.35, rgb(0.24, 0.34, 0.42));
    c.matte(brick);
    c.turned(
        v(-4.7, 3.8, -3.3),
        Vec3::Y,
        &[(0.0, 0.55), (3.6, 0.42), (3.7, 0.52), (4.0, 0.52), (4.0, 0.34), (3.5, 0.34)],
        12,
    );
    lamp(c, v(2.9, 0.3, 4.45), 2.7);
    Finish { dusty: 0.4, reach: 2.5, ..plain() }
}

/// A round hall of corrugated iron, open at one end.
pub(super) fn hangar(c: &mut Clay) -> Finish {
    c.speck = 0.7;
    let (x, z, h) = (4.4, 3.25, 3.7);
    let tin = rgb(0.38, 0.39, 0.36);
    c.bevel = 0.05;
    c.stuff(Slot::Concrete, Vec3::splat(0.8), 0.2);
    body(c, [-4.6, 4.6, -3.5, 3.5], 0.0, 0.2);
    let shape = |k: f32, grow: f32| {
        let a = (k * PI).clamp(0.0, PI);
        (a.cos() * (z + grow), 0.15 + a.sin().max(0.0).powf(0.85) * (h + grow))
    };
    let n = if c.far { 8 } else { 14 };
    let shell = |g: f32| (0..=n).map(|k| shape(k as f32 / n as f32, g)).collect::<Vec<_>>();
    c.bevel = 0.0;
    c.metal(tin).slab(-x, x - 0.5, &shell(0.0));
    // Its ribs.
    for k in 0..if c.far { 5 } else { 15 } {
        let step = if c.far { 2.0 } else { 0.62 };
        let at = -x + 0.05 + k as f32 * step;
        if at > x - 0.2 {
            break;
        }
        c.metal(tin * if k % 2 == 0 { 0.85 } else { 1.12 });
        c.slab(at, at + 0.26, &shell(0.09));
    }
    // The mouth: dark inside a rim, doors slid half open.
    c.set(v(x, 0.0, 0.0), turn(PI / 2.0, 0.0, 0.0), |c| {
        c.paint(tin * 0.7);
        bay(c, -0.5, 0.02, &shell(0.12));
        c.matte(ink());
        bay(c, -0.4, 0.06, &shell(-0.22));
        c.bevel = 0.0;
        for (px, w) in [(-1.75, 1.7), (1.95, 1.3)] {
            c.paint(rgb(0.30, 0.36, 0.32)).cuboid(v(px, 1.35, 0.1), v(w, 2.4, 0.1));
            c.paint(rgb(0.22, 0.27, 0.24));
            for y in [0.3, 1.35, 2.4] {
                c.cuboid(v(px, y, 0.17), v(w, 0.12, 0.06));
            }
        }
        c.glow().cuboid(v(0.0, 3.05, 0.1), v(0.7, 0.12, 0.1));
    });
    c.set(v(-x, 0.0, 0.0), turn(-PI / 2.0, 0.0, 0.0), |c| {
        c.paint(tin * 0.9);
        bay(c, -0.1, 0.03, &shell(-0.05));
        entry(c, -1.2, 0.9, 1.8, tin * 0.7, rgb(0.30, 0.36, 0.32));
        pane(c, 0.9, 1.7, 1.1, 0.8, tin * 0.6, 3);
    });
    // Windows let into its side.
    for s in [0.0, PI] {
        c.set(Vec3::ZERO, turn(s, 0.0, 0.0), |c| {
            for k in 0..3u32 {
                let px = -2.6 + k as f32 * 2.2;
                c.paint(tin * 0.7).cuboid(v(px, 1.5, z - 0.35), v(1.1, 1.0, 1.0));
                c.set(v(px, 0.0, z + 0.15), FLAT, |c| pane(c, 0.0, 1.5, 0.75, 0.6, tin * 0.6, k + 5));
            }
        });
    }
    barrel(c, 3.6, 3.7, rgb(0.42, 0.20, 0.12));
    barrel(c, 2.8, 3.72, rgb(0.24, 0.34, 0.26));
    Finish { dusty: 0.45, ..plain() }
}

/// A strongpoint of cast concrete, slits all round.
pub(super) fn bunker(c: &mut Clay) -> Finish {
    c.speck = 0.5;
    let grey = Vec3::splat(0.85);
    c.bevel = 0.12;
    c.stuff(Slot::Concrete, grey * 0.8, 0.3).plan(0.0, 0.9, 0.12, &oct([-3.2, 3.2, -2.6, 2.6], 1.1));
    c.matte(ink()).plan(0.85, 1.3, 0.0, &oct([-2.75, 2.75, -2.15, 2.15], 1.0));
    c.stuff(Slot::Concrete, grey, 0.3);
    for k in 0..8 {
        let a = k as f32 * TAU / 8.0 + 0.39;
        c.cuboid(v(a.sin() * 2.75, 1.07, a.cos() * 2.2), v(0.55, 0.5, 0.55));
    }
    c.plan(1.25, 1.9, 0.35, &oct([-3.15, 3.15, -2.55, 2.55], 1.1));
    c.stuff(Slot::Concrete, grey * 0.9, 0.3).plan(1.85, 2.15, 0.2, &oct([-1.9, 1.9, -1.5, 1.5], 0.6));
    c.bevel = 0.03;
    c.metal(rgb(0.24, 0.26, 0.22)).turned(v(0.8, 2.1, -0.2), Vec3::Y, &[(0.0, 0.5), (0.18, 0.48), (0.3, 0.3)], 12);
    c.metal(rgb(0.2, 0.2, 0.2)).rod(v(-0.9, 2.1, 0.3), v(-0.9, 2.55, 0.3), 0.12, 8);
    aerial(c, v(-1.3, 2.1, -0.8), 1.7);
    // Sacks about its foot, and its door at the back.
    c.set(v(0.0, 0.0, 2.75), FLAT, |c| {
        bags(c, v(-1.0, 0.0, 0.0), 3, 5);
        bags(c, v(1.1, 0.0, 0.0), 3, 15);
    });
    c.set(v(0.0, 0.0, -2.6), turn(PI, 0.0, 0.0), |c| {
        c.stuff(Slot::Concrete, grey, 0.3).cuboid(v(0.0, 0.8, 0.05), v(1.9, 1.6, 0.5));
        c.metal(rgb(0.24, 0.27, 0.22)).cuboid(v(0.0, 0.68, 0.28), v(1.0, 1.3, 0.12));
    });
    Finish { dusty: 0.6, dust_height: 1.2, ..plain() }
}

/// An army's tent, its ridge along X.
pub(super) fn tent(c: &mut Clay) -> Finish {
    c.speck = 0.5;
    let cloth = rgb(0.36, 0.37, 0.24);
    let (x, z) = (2.75, 2.0);
    for s in [-1.0f32, 1.0] {
        c.matte(cloth * if s > 0.0 { 1.0 } else { 1.08 });
        c.sheet((9, 6), 0.05, |u, t| {
            let px = (u * 2.0 - 1.0) * x;
            // Taut over the poles, slack between them; walls below the eave.
            let sag = 0.1 * (u * PI * 3.0).sin().powi(2);
            let (d, y) = if t < 0.72 {
                (t / 0.72 * 0.93, 2.35 - t / 0.72 * 1.3)
            } else {
                (0.93 + (t - 0.72) * 0.25, 1.05 - (t - 0.72) * 3.7)
            };
            v(px, y - sag * (1.0 - (t - 0.4).abs()), s * d * z)
        });
    }
    c.matte(cloth * 0.75);
    for s in [-1.0, 1.0] {
        c.slab(
            s * x - 0.04,
            s * x + 0.04,
            &[(-z * 0.93, 0.0), (z * 0.93, 0.0), (z * 0.9, 1.02), (0.0, 2.28), (-z * 0.9, 1.02)],
        );
    }
    c.matte(rgb(0.06, 0.06, 0.05));
    bay_x(c, x + 0.02, x + 0.07, &[(-0.6, 0.0), (0.6, 0.0), (0.1, 1.85), (-0.1, 1.85)]);
    c.matte(wood());
    for px in [-x, 0.0, x] {
        c.rod(v(px, 0.0, 0.0), v(px, 2.55, 0.0), 0.05, 5);
    }
    c.matte(gla::sack());
    for px in [-2.4, -0.8, 0.8, 2.4] {
        for s in [-1.0, 1.0] {
            c.rod(v(px, 1.1, s * z * 0.93), v(px, 0.02, s * (z + 0.5)), 0.022, 4);
        }
    }
    case(c, v(2.2, 0.0, 2.25), 0.3, v(0.6, 0.5, 0.5), rgb(0.33, 0.35, 0.21));
    Finish { dusty: 0.5, ..plain() }
}

/// `outline` `(z, y)` as a slab across X.
fn bay_x(c: &mut Clay, x0: f32, x1: f32, outline: &[(f32, f32)]) {
    c.slab(x0, x1, outline);
}

/// A hut of grass on poles.
pub(super) fn grass_hut(c: &mut Clay) -> Finish {
    c.speck = 0.45;
    let straw = rgb(0.52, 0.42, 0.22);
    let ring = |r: f32, y: f32, k: usize, n: usize| {
        let (s, z) = (k as f32 * TAU / n as f32).sin_cos();
        v(s * r, y, z * r * 0.88)
    };
    c.matte(wood()).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 1.55), (0.12, 1.55)], 14);
    c.within(Affine3A::from_scale(v(1.0, 1.0, 0.88)), |c| {
        c.matte(straw * 0.75).turned(v(0.0, 0.1, 0.0), Vec3::Y, &[(0.0, 1.5), (1.7, 1.45)], 14);
        // The roof in three skirts of thatch.
        for (k, (y, r0, r1, h)) in
            [(1.35, 2.2, 1.35, 0.95), (2.05, 1.65, 0.85, 0.85), (2.75, 1.05, 0.08, 0.95)].into_iter().enumerate()
        {
            c.matte(straw * (0.9 + 0.12 * k as f32));
            c.turned(v(0.0, y, 0.0), Vec3::Y, &[(0.0, r0 * 0.9), (0.02, r0), (0.12, r0), (h, r1)], 16);
        }
    });
    for k in 0..if c.far { 0 } else { 26usize } {
        c.matte(straw * (0.7 + 0.6 * scatter(k as u32)));
        c.rod(ring(1.5, 0.1, k, 26), ring(1.47, 1.75, k, 26), 0.055, 4);
        c.rod(ring(2.24, 1.18 + 0.12 * scatter(k as u32 + 40), k, 26), ring(1.7, 1.95, k, 26), 0.05, 4);
        c.rod(ring(1.68, 1.92, k, 26), ring(1.15, 2.7, k, 26), 0.045, 4);
    }
    c.set(v(0.0, 0.0, 1.32), FLAT, |c| {
        c.matte(ink()).cuboid(v(0.0, 0.8, 0.02), v(0.85, 1.45, 0.14));
        c.matte(wood());
        for x in [-0.48, 0.48] {
            c.rod(v(x, 0.0, 0.08), v(x, 1.6, 0.08), 0.07, 5);
        }
    });
    c.matte(rgb(0.45, 0.24, 0.14)).turned(
        v(1.5, 0.0, 1.35),
        Vec3::Y,
        &[(0.0, 0.16), (0.2, 0.26), (0.38, 0.17), (0.44, 0.2)],
        10,
    );
    Finish { dusty: 0.4, ..plain() }
}

/// The smallest room, at the end of the garden.
pub(super) fn outhouse(c: &mut Clay) -> Finish {
    c.speck = 0.3;
    let r = [-0.68, 0.68, -0.6, 0.6];
    c.bevel = 0.0;
    for side in 0..4 {
        wall(c, r, side, |c, len| {
            for k in 0..5 {
                c.matte(wood() * (1.0 + 0.7 * scatter(k as u32 + side as u32 * 8)));
                c.cuboid(v(((k as f32 + 0.5) / 5.0 - 0.5) * len, 1.1, -0.04), v(len / 5.0 - 0.02, 2.2, 0.08));
            }
        });
    }
    c.matte(ink());
    body(c, grown(r, -0.08), 0.0, 2.1);
    iron(c, [v(-0.8, 2.5, 0.85), v(-0.8, 2.2, -0.8), v(0.8, 2.2, -0.8), v(0.8, 2.5, 0.85)], rgb(0.40, 0.26, 0.18));
    c.set(v(0.0, 0.0, 0.6), FLAT, |c| {
        c.matte(wood() * 0.7).cuboid(v(0.0, 1.0, 0.04), v(0.8, 1.8, 0.06));
        c.matte(ink()).turned(v(0.0, 1.5, 0.05), Vec3::Z, &[(0.0, 0.1), (0.04, 0.1)], 8);
    });
    plain()
}

/// A filling station: a broad roof over the pumps, the shop behind.
pub(super) fn filling_station(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    let (red, pale) = (rgb(0.56, 0.12, 0.08), rgb(0.76, 0.73, 0.66));
    c.bevel = 0.05;
    c.stuff(Slot::Concrete, Vec3::splat(0.75), 0.2);
    body(c, [-5.8, 5.8, -5.3, 5.3], 0.0, 0.18);
    let r = [-5.0, 5.0, -4.9, -1.7];
    c.matte(pale);
    body(c, r, 0.15, 2.9);
    c.paint(red);
    body(c, grown(r, 0.12), 2.6, 3.1);
    c.stuff(Slot::Deck, Vec3::ONE, 0.2);
    body(c, grown(r, -0.1), 3.05, 3.16);
    c.bevel = 0.0;
    for side in 0..4usize {
        wall(c, r, side, |c, len| match side {
            0 => {
                entry(c, 1.2, 1.0, 1.9, rgb(0.2, 0.2, 0.2), rgb(0.12, 0.15, 0.17));
                for (k, x) in [-3.6, -1.6, 3.4].into_iter().enumerate() {
                    pane(c, x, 1.45, 1.75, 1.5, rgb(0.2, 0.2, 0.2), 4 + k as u32 * 3);
                }
            }
            2 => cooler(c, 2.0, 1.9),
            _ => pane(c, 0.0, 1.6, len * 0.4, 1.0, rgb(0.2, 0.2, 0.2), side as u32),
        });
    }
    // The canopy.
    c.metal(rgb(0.55, 0.55, 0.53));
    for x in [-3.2, 3.2] {
        c.rod(v(x, 0.15, 2.2), v(x, 3.6, 2.2), 0.16, 9);
    }
    c.bevel = 0.05;
    c.paint(pale);
    body(c, [-5.2, 5.2, -0.9, 5.0], 3.5, 3.95);
    c.paint(red);
    rim(c, &oct([-5.2, 5.2, -0.9, 5.0], 0.01), 3.62, 0.2, 0.06);
    c.glow();
    for x in [-3.4, 0.0, 3.4] {
        c.cuboid(v(x, 3.49, 2.2), v(1.6, 0.05, 0.5));
    }
    c.bevel = 0.03;
    for x in [-3.2, 0.0, 3.2] {
        c.stuff(Slot::Concrete, Vec3::ONE, 0.2).cuboid(v(x, 0.25, 2.2), v(0.8, 0.22, 2.6));
        for z in [1.5, 2.95] {
            c.paint(red).cuboid(v(x, 0.95, z), v(0.55, 1.25, 0.42));
            c.paint(pale).cuboid(v(x, 1.68, z), v(0.6, 0.26, 0.46));
            c.matte(ink()).cuboid(v(x, 1.2, z), v(0.58, 0.32, 0.3));
            c.wire(&[v(x + 0.3, 1.4, z), v(x + 0.46, 0.7, z), v(x + 0.3, 0.55, z)], 0.03, 4);
        }
    }
    c.metal(rgb(0.3, 0.3, 0.3)).rod(v(5.3, 0.1, 4.7), v(5.3, 4.6, 4.7), 0.1, 6);
    c.paint(red).cuboid(v(5.3, 5.0, 4.7), v(0.7, 1.1, 0.25));
    Finish { dusty: 0.4, ..plain() }
}

/// A works full of tanks and pipes.
pub(super) fn refinery(c: &mut Clay) -> Finish {
    c.speck = 0.9;
    let (pale, rust) = (rgb(0.60, 0.59, 0.54), rgb(0.42, 0.22, 0.13));
    pad(c, 9.4, 0.8);
    vessel(c, v(-5.2, G, 3.8), 3.2, 3.6, pale, rust);
    vessel(c, v(-5.4, G, -4.4), 2.6, 4.4, pale * 0.9, rust);
    vessel(c, v(5.9, G, 5.4), 2.2, 2.6, rgb(0.44, 0.47, 0.44), rust);
    // The still: tall columns in a frame.
    lattice(c, v(2.6, G, -4.6), 3.6, 2.4, 6.6, 4);
    for (x, z, r, h) in [(2.2, -4.9, 0.8, 7.8), (3.7, -4.0, 0.5, 6.0)] {
        c.paint(pale * 1.05);
        c.turned(
            v(x, G, z),
            Vec3::Y,
            &[
                (0.0, r * 1.2),
                (0.4, r),
                (h * 0.5, r),
                (h * 0.52, r * 1.12),
                (h * 0.55, r),
                (h, r),
                (h + r * 0.6, r * 0.3),
            ],
            12,
        );
    }
    stack(c, v(7.2, G, -6.8), 0.55, 8.6, rgb(0.52, 0.46, 0.40), rust);
    // The shed they run it from.
    let r = [4.6, 8.6, -3.6, 1.4];
    c.bevel = 0.05;
    c.matte(rgb(0.46, 0.42, 0.35));
    body(c, r, G - 0.02, 3.4);
    c.metal(rgb(0.36, 0.36, 0.34));
    body(c, grown(r, 0.2), 3.35, 3.6);
    c.bevel = 0.0;
    for side in 0..4 {
        wall(c, r, side, |c, len| panes(c, -len * 0.35, len * 0.35, 2.4, 0.7, 4, side as u32 + 3));
    }
    wall(c, r, 0, |c, _| door(c, 0.9, pale));
    // Pipes from one to the other, on trestles.
    for (k, tint) in [pale, rust, rgb(0.28, 0.38, 0.42)].into_iter().enumerate() {
        let d = k as f32 * 0.42;
        c.paint(tint);
        c.wire(
            &[
                v(-3.2 + d, 0.9, 7.8),
                v(-1.2 + d, 0.9, 7.8),
                v(-1.2 + d, 2.2, 7.2),
                v(-1.2 + d, 2.2, -7.6),
                v(2.2, 2.2, -7.6 + d),
                v(2.2, 2.2, -5.5),
            ],
            0.15,
            8,
        );
        c.wire(&[v(-3.0, 1.2 + d, -4.4), v(-1.2 + d, 1.2 + d, -4.4), v(-1.2 + d, 2.2, -4.4)], 0.13, 7);
        c.wire(&[v(-1.2 + d, 2.2, 5.0 - d), v(4.0, 2.2, 5.0 - d)], 0.13, 7);
    }
    c.metal(rgb(0.33, 0.34, 0.35));
    for z in [-6.5, -2.0, 1.5, 6.4] {
        for x in [-1.6, 0.2] {
            c.rod(v(x, G, z), v(x, 2.0, z), 0.09, 5);
        }
        c.cuboid(v(-0.7, 2.0, z), v(2.2, 0.12, 0.16));
    }
    Finish { dusty: 0.4, reach: 3.0, ..plain() }
}

/// A box as ships and trains carry them.
fn freight(c: &mut Clay, tint: Vec3) -> Finish {
    c.speck = 0.6;
    let (x, z, h) = (4.75, 1.25, 2.45);
    c.bevel = 0.03;
    c.paint(tint);
    c.cuboid(v(0.0, h / 2.0 + 0.05, 0.0), v(x * 2.0 - 0.1, h - 0.16, z * 2.0 - 0.14));
    for y in [0.13, h - 0.08] {
        for s in [-1.0, 1.0] {
            c.cuboid(v(0.0, y, s * (z - 0.06)), v(x * 2.0, 0.2, 0.14));
            c.cuboid(v(s * (x - 0.07), y, 0.0), v(0.14, 0.2, z * 2.0));
        }
    }
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            c.cuboid(v(sx * (x - 0.08), h / 2.0, sz * (z - 0.07)), v(0.17, h, 0.17));
        }
    }
    if c.far {
        return Finish { dusty: 0.35, ..plain() };
    }
    c.paint(tint * 0.86);
    for k in 0..26 {
        let px = -4.45 + k as f32 * 0.356;
        for s in [-1.0, 1.0] {
            c.cuboid(v(px, h / 2.0, s * (z - 0.03)), v(0.17, h - 0.35, 0.06));
        }
        c.cuboid(v(px, h + 0.0, 0.0), v(0.17, 0.05, z * 2.0 - 0.3));
    }
    c.metal(rgb(0.36, 0.36, 0.36));
    for z in [-0.85, -0.35, 0.35, 0.85] {
        c.cuboid(v(x + 0.0, h / 2.0, z), v(0.06, h - 0.3, 0.06));
        c.cuboid(v(x + 0.02, h * 0.42, z), v(0.08, 0.1, 0.3));
    }
    Finish { dusty: 0.35, ..plain() }
}

pub(super) fn freight_red(c: &mut Clay) -> Finish {
    freight(c, rgb(0.46, 0.16, 0.10))
}

pub(super) fn freight_blue(c: &mut Clay) -> Finish {
    freight(c, rgb(0.15, 0.28, 0.40))
}

pub(super) fn freight_green(c: &mut Clay) -> Finish {
    freight(c, rgb(0.24, 0.34, 0.24))
}

/// A crane over a freight yard: a bridge on two pairs of legs, its load hanging from a trolley.
pub(super) fn gantry(c: &mut Clay) -> Finish {
    c.speck = 0.7;
    let yellow = rgb(0.66, 0.44, 0.08);
    c.bevel = 0.05;
    for x in [-3.7, 3.7] {
        c.metal(rgb(0.24, 0.24, 0.24)).cuboid(v(x, 0.35, 0.0), v(0.55, 0.45, 5.0));
        for z in [-2.0, -1.5, 1.5, 2.0] {
            c.rod(v(x - 0.14, 0.24, z), v(x + 0.14, 0.24, z), 0.24, 10);
        }
        c.paint(yellow);
        for z in [-1.0, 1.0] {
            c.loft(
                &[(-0.25, -0.22), (0.25, -0.22), (0.25, 0.22), (-0.25, 0.22)].map(|(a, b)| v(x + a, 0.5, z * 2.1 + b)),
                &[(-0.2, -0.18), (0.2, -0.18), (0.2, 0.18), (-0.2, 0.18)].map(|(a, b)| v(x + a, 7.0, z * 1.15 + b)),
            );
        }
        for (y, w) in [(2.6, 3.6), (4.8, 3.0)] {
            c.cuboid(v(x, y, 0.0), v(0.24, 0.24, w));
        }
        c.rod(v(x, 2.6, -1.8), v(x, 4.8, 1.5), 0.08, 5);
        c.rod(v(x, 2.6, 1.8), v(x, 4.8, -1.5), 0.08, 5);
    }
    // The bridge: two trusses with a walk along one.
    for z in [-1.1, 1.1] {
        for y in [6.9, 7.9] {
            c.cuboid(v(0.0, y, z), v(8.4, 0.2, 0.2));
        }
        for k in 0..8 {
            let a = -4.0 + k as f32;
            let (p, q) = if k % 2 == 0 { (6.95, 7.85) } else { (7.85, 6.95) };
            c.rod(v(a, p, z), v(a + 1.0, q, z), 0.06, 4);
        }
    }
    for x in [-4.1, 4.1] {
        c.cuboid(v(x, 7.4, 0.0), v(0.2, 1.2, 2.4));
    }
    c.metal(rgb(0.24, 0.24, 0.24)).cuboid(v(0.8, 8.05, 0.0), v(1.6, 0.35, 2.6));
    c.paint(yellow * 0.85).cuboid(v(0.8, 8.4, 0.0), v(1.1, 0.5, 1.2));
    c.paint(rgb(0.55, 0.53, 0.48)).cuboid(v(-2.4, 6.2, 1.2), v(1.1, 1.2, 1.0));
    glass(c).cuboid(v(-2.4, 6.3, 1.45), v(1.16, 0.7, 0.6));
    c.metal(rgb(0.12, 0.12, 0.12));
    for (x, z) in [(0.3, -0.5), (1.3, -0.5), (0.3, 0.5), (1.3, 0.5)] {
        c.rod(v(x, 7.9, z), v(x, 4.35, z), 0.03, 4);
    }
    c.paint(yellow).cuboid(v(0.8, 4.3, 0.0), v(2.6, 0.2, 1.1));
    c.metal(rgb(0.24, 0.24, 0.24));
    for x in [-0.3, 1.9] {
        c.cuboid(v(x, 4.1, 0.0), v(0.12, 0.3, 1.2));
    }
    Finish { dusty: 0.25, ..plain() }
}

/// A tank on legs over the roofs.
pub(super) fn water_tower(c: &mut Clay) -> Finish {
    c.speck = 0.5;
    let pale = rgb(0.58, 0.58, 0.53);
    c.metal(rgb(0.34, 0.33, 0.31));
    lattice(c, Vec3::ZERO, 3.6, 2.7, 4.4, 3);
    c.rod(Vec3::ZERO, v(0.0, 4.6, 0.0), 0.2, 8);
    c.metal(rgb(0.30, 0.30, 0.29));
    c.turned(v(0.0, 4.35, 0.0), Vec3::Y, &[(0.0, 1.6), (0.0, 2.25), (0.08, 2.25), (0.08, 1.6), (0.0, 1.6)], 18);
    c.paint(pale);
    c.turned(
        v(0.0, 4.2, 0.0),
        Vec3::Y,
        &[(0.0, 0.4), (0.35, 1.3), (0.6, 1.8), (2.1, 1.8), (2.15, 1.92), (2.25, 1.92), (2.85, 0.25), (3.0, 0.1)],
        20,
    );
    c.paint(rgb(0.45, 0.20, 0.12)).turned(v(0.0, 5.5, 0.0), Vec3::Y, &[(0.0, 1.83), (0.4, 1.83)], 20);
    c.metal(rgb(0.25, 0.25, 0.25));
    if !c.far {
        for k in 0..12 {
            let (s, z) = (k as f32 * TAU / 12.0).sin_cos();
            c.rod(v(s * 2.2, 4.4, z * 2.2), v(s * 2.2, 5.0, z * 2.2), 0.025, 4);
        }
        hoop(c, v(0.0, 4.98, 0.0), Vec3::Y, 2.22, 0.04);
        for x in [-0.16, 0.16] {
            c.rod(v(x, 0.0, 1.95), v(x, 6.4, 1.95), 0.03, 4);
        }
        for k in 0..18 {
            c.rod(v(-0.16, 0.3 + k as f32 * 0.34, 1.95), v(0.16, 0.3 + k as f32 * 0.34, 1.95), 0.02, 4);
        }
    }
    Finish { dusty: 0.25, ..plain() }
}

/// Gas under pressure in two long bottles.
pub(super) fn gas_tanks(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    c.stuff(Slot::Concrete, Vec3::splat(0.75), 0.2).cuboid(v(0.0, 0.1, 0.0), v(8.2, 0.2, 4.8));
    c.bevel = 0.05;
    for z in [-1.2, 1.2] {
        c.stuff(Slot::Concrete, Vec3::splat(0.95), 0.2);
        for x in [-2.2, 2.2] {
            c.tapered(0.15, [x - 0.35, x + 0.35, z - 0.9, z + 0.9], 1.1, [x - 0.25, x + 0.25, z - 0.8, z + 0.8]);
        }
        c.paint(rgb(0.70, 0.68, 0.62));
        let ring =
            [(0.0, 0.15), (0.12, 0.6), (0.4, 0.95), (0.7, 1.08), (6.9, 1.08), (7.2, 0.95), (7.48, 0.6), (7.6, 0.15)];
        c.turned(v(-3.8, 1.75, z), Vec3::X, &ring, 18);
        c.paint(rgb(0.52, 0.14, 0.09));
        for x in [-2.7, 2.4] {
            hoop(c, v(x, 1.75, z), Vec3::X, 1.12, 0.28);
        }
        c.metal(rgb(0.3, 0.3, 0.3));
        c.turned(v(0.0, 2.75, z), Vec3::Y, &[(0.0, 0.3), (0.25, 0.3), (0.26, 0.12), (0.6, 0.12)], 10);
    }
    c.metal(rgb(0.4, 0.38, 0.34));
    c.wire(&[v(0.0, 3.3, -1.2), v(0.0, 3.3, 1.2)], 0.08, 6);
    c.wire(&[v(0.0, 3.3, 0.0), v(3.6, 3.3, 0.0), v(3.6, 0.2, 0.0)], 0.08, 6);
    if !c.far {
        rail(c, &[v(-1.2, 2.8, 0.0), v(1.2, 2.8, 0.0)], 0.7);
    }
    c.cuboid(v(0.0, 2.75, 0.0), v(2.6, 0.08, 1.4));
    Finish { dusty: 0.3, ..plain() }
}

/// A store of oil: one wide tank, stairs winding up it.
pub(super) fn oil_tank(c: &mut Clay) -> Finish {
    c.speck = 0.8;
    let (r, h) = (5.4, 6.4);
    let pale = rgb(0.64, 0.61, 0.54);
    c.stuff(Slot::Concrete, Vec3::splat(0.75), 0.2).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 5.75), (0.25, 5.7)], 28);
    c.paint(pale).turned(
        v(0.0, 0.2, 0.0),
        Vec3::Y,
        &[(0.0, r), (h, r), (h + 0.05, r + 0.12), (h + 0.2, r + 0.12), (h + 0.9, 0.5), (h + 0.95, 0.1)],
        32,
    );
    c.paint(pale * 0.8);
    for y in [1.8, 3.4, 5.0] {
        hoop(c, v(0.0, y, 0.0), Vec3::Y, r + 0.05, 0.08);
    }
    c.paint(rgb(0.45, 0.20, 0.12)).turned(v(0.0, 5.3, 0.0), Vec3::Y, &[(0.0, r + 0.03), (0.75, r + 0.03)], 32);
    c.metal(rgb(0.3, 0.3, 0.3));
    let at = |k: f32, out: f32| {
        let (s, z) = (0.4 + k * 0.075).sin_cos();
        v(s * (r + out), 0.35 + k * 0.235, z * (r + out))
    };
    let n = 27;
    for k in 0..n {
        let k = k as f32;
        c.set(at(k, 0.3), turn(0.4 + k * 0.075, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.44, 0.06, 0.6)));
    }
    let path: Vec<Vec3> = (0..=9).map(|k| at(k as f32 * 3.0, 0.6) + Vec3::Y * 0.7).collect();
    c.wire(&path, 0.035, 4);
    c.turned(v(1.5, h + 0.7, -1.0), Vec3::Y, &[(0.0, 0.35), (0.35, 0.35), (0.36, 0.2), (0.7, 0.2)], 10);
    c.paint(rgb(0.42, 0.38, 0.32));
    c.wire(&[v(-4.6, 0.7, 2.8), v(-5.4, 0.7, 3.4), v(-5.4, 0.2, 3.4)], 0.22, 8);
    Finish { dusty: 0.3, reach: 3.0, ..plain() }
}

/// What a wagon runs on: its frame, two bogies and couplings.
fn bogies(c: &mut Clay, x: f32) {
    c.metal(rgb(0.20, 0.19, 0.18));
    c.cuboid(v(0.0, 0.8, 0.0), v(x * 2.0, 0.22, 1.9));
    for s in [-1.0, 1.0] {
        c.cuboid(v(s * (x - 1.25), 0.5, 0.0), v(1.9, 0.3, 1.5));
        for d in [-0.55, 0.55] {
            for z in [-0.72, 0.72] {
                c.rod(v(s * (x - 1.25) + d, 0.38, z - 0.08), v(s * (x - 1.25) + d, 0.38, z + 0.08), 0.38, 12);
            }
        }
        for z in [-0.6, 0.6] {
            c.rod(v(s * x, 0.85, z), v(s * (x + 0.25), 0.85, z), 0.14, 8);
        }
    }
}

/// A covered goods wagon.
pub(super) fn wagon(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    bogies(c, 4.6);
    let tint = rgb(0.36, 0.17, 0.11);
    c.bevel = 0.04;
    c.paint(tint).cuboid(v(0.0, 2.1, 0.0), v(9.0, 2.5, 2.2));
    c.metal(rgb(0.33, 0.32, 0.30)).slab(
        -4.6,
        4.6,
        &[(-1.2, 3.25), (1.2, 3.25), (1.0, 3.5), (0.4, 3.68), (-0.4, 3.68), (-1.0, 3.5)],
    );
    c.bevel = 0.0;
    for s in [-1.0, 1.0] {
        c.paint(tint * 0.8);
        for k in 0..13 {
            c.cuboid(v(-4.35 + k as f32 * 0.725, 2.1, s * 1.1), v(0.12, 2.4, 0.12));
        }
        c.paint(tint * 1.2).cuboid(v(0.0, 2.05, s * 1.16), v(2.3, 2.2, 0.1));
        c.metal(rgb(0.25, 0.25, 0.25)).cuboid(v(0.6, 3.2, s * 1.2), v(3.8, 0.1, 0.1));
        c.paint(rgb(0.70, 0.68, 0.60)).cuboid(v(-3.2, 2.7, s * 1.13), v(1.1, 0.35, 0.05));
    }
    Finish { dusty: 0.45, ..plain() }
}

/// A wagon with a tank for a body.
pub(super) fn tank_wagon(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    bogies(c, 4.6);
    c.paint(rgb(0.24, 0.25, 0.25));
    let ring = [(0.0, 0.3), (0.12, 0.85), (0.35, 1.1), (8.45, 1.1), (8.68, 0.85), (8.8, 0.3)];
    c.turned(v(-4.4, 2.05, 0.0), Vec3::X, &ring, 18);
    c.paint(rgb(0.62, 0.44, 0.10)).turned(v(-0.3, 2.05, 0.0), Vec3::X, &[(0.0, 1.13), (0.6, 1.13)], 18);
    c.metal(rgb(0.3, 0.3, 0.3));
    c.turned(v(0.0, 3.05, 0.0), Vec3::Y, &[(0.0, 0.5), (0.4, 0.5), (0.5, 0.3)], 12);
    for x in [-3.2, 3.2] {
        hoop(c, v(x, 2.05, 0.0), Vec3::X, 1.15, 0.12);
    }
    if !c.far {
        for z in [-1.25, 1.25] {
            rail(c, &[v(-3.6, 1.0, z), v(3.6, 1.0, z)], 0.6);
        }
    }
    Finish { dusty: 0.45, ..plain() }
}

/// An open wagon heaped with coal.
pub(super) fn coal_wagon(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    bogies(c, 4.6);
    let tint = rgb(0.25, 0.28, 0.27);
    c.bevel = 0.03;
    c.paint(tint);
    for s in [-1.0, 1.0] {
        c.cuboid(v(0.0, 1.75, s * 1.08), v(9.0, 1.8, 0.12));
        c.cuboid(v(s * 4.45, 1.75, 0.0), v(0.12, 1.8, 2.2));
        c.paint(tint * 0.8);
        for k in 0..9 {
            c.cuboid(v(-4.3 + k as f32 * 1.075, 1.75, s * 1.16), v(0.14, 1.75, 0.12));
        }
        c.paint(tint);
    }
    c.matte(rgb(0.07, 0.07, 0.07));
    for k in 0..26u32 {
        if c.far && k % 4 > 0 {
            continue;
        }
        let (x, z) = (-4.0 + (k / 2) as f32 * 0.66, if k % 2 == 0 { -0.48 } else { 0.48 });
        let s = if c.far { 2.0 } else { 1.05 + 0.45 * scatter(k) };
        c.lump(v(x, 2.42 + 0.22 * scatter(k + 40), z), turn(k as f32, 0.2, 0.1), v(s, 0.9, s), 7);
    }
    Finish { dusty: 0.12, ..plain() }
}

/// A flat wagon with sawn timber under straps and a crate behind it.
pub(super) fn flat_wagon(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    bogies(c, 4.6);
    let boards = rgb(0.38, 0.28, 0.18);
    c.bevel = 0.02;
    for k in 0..if c.far { 1 } else { 12 } {
        let (x, w) = if c.far { (0.0, 9.1) } else { (-4.17 + k as f32 * 0.758, 0.72) };
        c.matte(boards * (0.85 + 0.3 * scatter(k))).cuboid(v(x, 1.0, 0.0), v(w, 0.14, 2.3));
    }
    let wood = rgb(0.62, 0.46, 0.27);
    for row in 0..4u32 {
        for k in 0..if c.far { 1 } else { 5 } {
            let (z, w) = if c.far { (0.0, 1.9) } else { (-0.76 + k as f32 * 0.38, 0.35) };
            // The ends of the beams don't line up.
            let off = (scatter(row * 5 + k) - 0.5) * 0.3;
            c.matte(wood * (0.8 + 0.35 * scatter(row * 7 + k + 30)));
            c.cuboid(v(-1.35 + off, 1.32 + row as f32 * 0.34, z), v(5.6, 0.31, w));
        }
    }
    c.metal(rgb(0.24, 0.23, 0.22));
    for x in [-3.2, -1.35, 0.5] {
        c.cuboid(v(x, 2.52, 0.0), v(0.12, 0.05, 2.0));
        for s in [-1.0, 1.0] {
            c.cuboid(v(x, 1.8, s * 1.02), v(0.12, 1.45, 0.07));
        }
    }
    let crate_ = rgb(0.33, 0.37, 0.25);
    c.bevel = 0.04;
    c.paint(crate_).cuboid(v(3.2, 1.78, 0.0), v(1.9, 1.42, 1.8));
    c.paint(crate_ * 0.7);
    for s in [-1.0, 1.0] {
        for x in [2.4, 3.2, 4.0] {
            c.cuboid(v(x, 1.78, s * 0.92), v(0.14, 1.42, 0.08));
        }
        c.cuboid(v(3.2, 2.42, s * 0.92), v(1.9, 0.12, 0.09));
    }
    Finish { dusty: 0.5, ..plain() }
}

/// The guard's van at the tail: a cabin with a lookout on its roof, a platform at either end.
pub(super) fn brake_van(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    bogies(c, 4.6);
    let red = rgb(0.46, 0.13, 0.09);
    c.metal(rgb(0.25, 0.24, 0.23)).cuboid(v(0.0, 0.98, 0.0), v(9.2, 0.14, 2.2));
    c.bevel = 0.04;
    c.paint(red).cuboid(v(0.0, 1.95, 0.0), v(6.6, 1.85, 2.1));
    c.metal(rgb(0.24, 0.24, 0.25)).slab(
        -4.4,
        4.4,
        &[(-1.2, 2.86), (1.2, 2.86), (1.0, 3.06), (0.4, 3.18), (-0.4, 3.18), (-1.0, 3.06)],
    );
    c.paint(red * 0.9).cuboid(v(0.5, 3.3, 0.0), v(1.9, 0.6, 1.5));
    c.metal(rgb(0.24, 0.24, 0.25)).cuboid(v(0.5, 3.64, 0.0), v(2.2, 0.1, 1.8));
    c.turned(v(-2.2, 3.05, 0.45), Vec3::Y, &[(0.0, 0.13), (0.6, 0.13), (0.62, 0.2), (0.7, 0.2)], 8);
    c.bevel = 0.0;
    for s in [-1.0, 1.0] {
        c.paint(rgb(0.72, 0.62, 0.42)).cuboid(v(0.0, 1.3, s * 1.06), v(6.6, 0.12, 0.05));
        glass(c);
        for x in [-2.2, -0.6, 1.9] {
            c.cuboid(v(x, 2.2, s * 1.06), v(0.8, 0.62, 0.05));
        }
        c.cuboid(v(0.5, 3.36, s * 0.76), v(1.4, 0.32, 0.05));
        c.cuboid(v(s * 3.31, 2.2, 0.55), v(0.05, 0.62, 0.6));
        c.paint(red * 0.6).cuboid(v(s * 3.31, 1.85, -0.35), v(0.06, 1.55, 0.75));
        c.metal(rgb(0.24, 0.24, 0.25));
        for z in [-1.0, 1.0] {
            c.cuboid(v(s * 4.3, 1.95, z), v(0.09, 1.85, 0.09));
        }
        if !c.far {
            rail(c, &[v(s * 3.35, 1.05, 1.0), v(s * 4.3, 1.05, 1.0), v(s * 4.3, 1.05, 0.3)], 0.85);
            rail(c, &[v(s * 3.35, 1.05, -1.0), v(s * 4.3, 1.05, -1.0), v(s * 4.3, 1.05, -0.3)], 0.85);
        }
        c.glow().cuboid(v(-4.42, 2.6, s * 0.85), v(0.08, 0.2, 0.2));
    }
    Finish { dusty: 0.4, ..plain() }
}

/// A diesel that pulls them, its nose to `+X`.
pub(super) fn locomotive(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    bogies(c, 4.7);
    let (body_, band) = (rgb(0.18, 0.28, 0.34), rgb(0.68, 0.52, 0.16));
    c.bevel = 0.08;
    c.paint(body_).cuboid(v(-0.9, 2.05, 0.0), v(7.4, 2.3, 1.7));
    c.slab(1.9, 3.5, &[(-1.15, 0.9), (1.15, 0.9), (1.15, 3.2), (0.85, 3.75), (-0.85, 3.75), (-1.15, 3.2)]);
    c.loft(
        &[v(3.4, 0.9, -1.1), v(3.4, 0.9, 1.1), v(3.4, 2.6, 1.1), v(3.4, 2.6, -1.1)],
        &[v(4.75, 0.9, -0.95), v(4.75, 0.9, 0.95), v(4.6, 2.2, 0.85), v(4.6, 2.2, -0.85)],
    );
    c.paint(band);
    for s in [-1.0, 1.0] {
        c.cuboid(v(-0.9, 1.5, s * 0.885), v(7.4, 0.26, 0.05));
        c.cuboid(v(2.7, 1.5, s * 1.185), v(1.6, 0.26, 0.05));
    }
    glass(c);
    c.bevel = 0.0;
    c.cuboid(v(3.5, 3.0, 0.0), v(0.08, 0.6, 1.7));
    for s in [-1.0, 1.0] {
        c.cuboid(v(2.75, 3.0, s * 1.15), v(0.9, 0.6, 0.06));
        for k in 0..5 {
            c.set(v(-3.6 + k as f32 * 1.2, 0.0, s * 0.93), turn(if s > 0.0 { 0.0 } else { PI }, 0.0, 0.0), |c| {
                louvre(c, 0.0, 2.45, 0.95, 0.9)
            });
            glass(c);
        }
        c.glow().turned(v(4.66, 1.95, s * 0.5), Vec3::X, &[(0.0, 0.14), (0.08, 0.14)], 8);
        glass(c);
    }
    c.metal(rgb(0.22, 0.22, 0.22));
    for x in [-3.4, -1.8] {
        c.turned(v(x, 3.15, 0.0), Vec3::Y, &[(0.0, 0.62), (0.18, 0.62), (0.18, 0.5)], 14);
    }
    c.turned(v(0.2, 3.15, 0.0), Vec3::Y, &[(0.0, 0.24), (0.55, 0.2)], 10);
    if !c.far {
        for z in [-1.05, 1.05] {
            rail(c, &[v(-4.6, 0.9, z), v(1.8, 0.9, z)], 0.8);
        }
    }
    Finish { dusty: 0.35, ..plain() }
}

/// The mouth of a tunnel, looking out along `+Z`.
pub(super) fn tunnel_mouth(c: &mut Clay) -> Finish {
    c.speck = 0.8;
    let grey = rgb(0.46, 0.43, 0.38);
    c.bevel = 0.08;
    let hole = |g: f32| {
        let (w, s) = (1.9 + g, 2.4);
        let mut o = vec![(w, 0.0), (w, s)];
        o.extend((1..10).map(|k| k as f32 / 10.0 * PI).map(|a| (a.cos() * w, s + a.sin() * w)));
        o.extend([(-w, s), (-w, 0.0)]);
        o
    };
    // Its back is under the hill, or closed by rock where there is none.
    c.matte(grey * 0.75);
    c.tapered(0.0, [-4.6, 4.6, -2.6, 0.6], 5.4, [-3.6, 3.6, -1.9, 0.5]);
    c.matte(grey);
    c.cuboid(v(0.0, 2.8, 0.8), v(9.0, 5.6, 0.9));
    c.matte(grey * 1.2);
    c.cuboid(v(0.0, 5.65, 0.8), v(9.4, 0.35, 1.2));
    bay(c, 1.0, 1.42, &hole(0.42));
    c.matte(rgb(0.02, 0.02, 0.02));
    bay(c, 1.0, 1.46, &hole(0.0));
    if !c.far {
        c.matte(grey * 1.3);
        for k in 0..11 {
            let a = k as f32 / 10.0 * PI;
            c.set(v(a.cos() * 2.12, 2.4 + a.sin() * 2.12, 1.4), turn(0.0, 0.0, a), |c| {
                c.cuboid(Vec3::ZERO, v(0.5, 0.42, 0.24))
            });
        }
        for k in 0..26u32 {
            let (x, y) = (scatter(k) * 8.0 - 4.0, 0.4 + scatter(k + 50) * 4.8);
            if x.abs() < 2.5 && y < 4.9 {
                continue;
            }
            c.matte(grey * (0.75 + 0.5 * scatter(k + 90))).cuboid(v(x, y, 1.25), v(0.8, 0.36, 0.06));
        }
    }
    // Wings that hold the slope back.
    for s in [-1.0, 1.0] {
        c.matte(grey * 0.95);
        c.slab(s * 4.3 - 0.25, s * 4.3 + 0.25, &[(1.0, 0.0), (2.6, 0.0), (2.6, 1.2), (1.0, 4.6)]);
    }
    c.glow().cuboid(v(0.0, 5.05, 1.5), v(0.4, 0.2, 0.12));
    Finish { dusty: 0.4, ..plain() }
}
