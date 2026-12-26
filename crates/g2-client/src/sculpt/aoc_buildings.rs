//! What the AntiOrcCoalition builds: logs, earth, sheds, and whatever the post brings.

use super::aoc::*;
use super::aoc_vehicles::{chick, lawn_bird};
use super::gla_buildings::{awning, ground, wood};
use super::kit::*;
use super::tanks::{turn, v};
use super::yard::*;
use super::*;

const PINE: fn(u32) -> Vec3 = |k| wood() * (0.95 + 0.5 * scatter(k));

fn card(k: u32) -> Vec3 {
    [rgb(0.55, 0.40, 0.23), rgb(0.62, 0.47, 0.28), rgb(0.50, 0.36, 0.20)][k as usize % 3]
}

/// A row of logs from `a` to `b`, each lying along `along` and `l` long.
pub(super) fn logs(c: &mut Clay, a: Vec3, b: Vec3, along: Vec3, l: f32, r: f32, seed: u32) {
    let n = (a.distance(b) / (r * 2.0)).round().max(1.0) as usize;
    for k in 0..n {
        let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
        let out = l * (0.5 + 0.03 * scatter(seed + k as u32 + 31));
        let sides = if c.far { 5 } else { 8 };
        c.matte(PINE(seed + k as u32)).rod(p - along * out, p + along * out, r, sides);
    }
}

/// A gabled shed `r` with walls `h` high and a roof of iron rising by `rise`, its ridge along Z.
pub(super) fn shed(c: &mut Clay, r: [f32; 4], h: f32, rise: f32, wall_: Vec3, roof: Vec3) {
    let [x0, x1, z0, z1] = r;
    let mid = (x0 + x1) / 2.0;
    c.bevel = 0.04;
    c.paint(wall_).tapered(G - 0.02, r, G + h, r);
    let y = G + h;
    c.loft(
        &[v(x0, y - 0.02, z0), v(x1, y - 0.02, z0), v(x1, y - 0.02, z1), v(x0, y - 0.02, z1)],
        &[
            v(mid - 0.05, y + rise, z0),
            v(mid + 0.05, y + rise, z0),
            v(mid + 0.05, y + rise, z1),
            v(mid - 0.05, y + rise, z1),
        ],
    );
    c.paint(wall_ * 0.78);
    if !c.far {
        for side in 0..4 {
            wall(c, r, side, |c, len| {
                let n = (len / 0.45) as usize;
                for k in 0..n {
                    let x = ((k as f32 + 0.5) / n as f32 - 0.5) * len;
                    c.cuboid(v(x, G + h / 2.0, 0.02), v(0.05, h - 0.1, 0.05));
                }
            });
        }
    }
    let (o, w) = (0.4, (x1 - x0) / 2.0);
    for s in [-1.0f32, 1.0] {
        let (top, low) = (v(mid, y + rise + 0.1, 0.0), v(mid + s * (w + o), y - rise * o / w + 0.1, 0.0));
        iron(
            c,
            [top + Vec3::Z * (z0 - o), low + Vec3::Z * (z0 - o), low + Vec3::Z * (z1 + o), top + Vec3::Z * (z1 + o)],
            roof,
        );
    }
    c.paint(roof * 0.6).rod(v(mid, y + rise + 0.14, z0 - o), v(mid, y + rise + 0.14, z1 + o), 0.09, 6);
}

/// The emblem laid on the right (`s` 1) or left slope of a `shed`'s roof.
pub(super) fn on_roof(c: &mut Clay, r: [f32; 4], h: f32, rise: f32, s: f32, z: f32, size: f32) {
    let (mid, w) = ((r[0] + r[1]) / 2.0, (r[1] - r[0]) / 2.0);
    c.set(v(mid + s * w * 0.52, G + h + rise * 0.48 + 0.2, z), turn(0.0, 0.0, -s * (rise / w).atan()), |c| {
        c.set(Vec3::ZERO, turn(s * PI / 2.0, 0.0, 0.0), |c| plate(c, size));
    });
}

/// Parcels in a heap about `at`.
fn parcels(c: &mut Clay, at: Vec3, n: u32, seed: u32) {
    for k in 0..n {
        let row = if k < n * 3 / 5 { 0 } else { 1 };
        let j = if row == 0 { k } else { k - n * 3 / 5 };
        let s = 0.6 + 0.35 * scatter(seed + k);
        let p = v(
            (j % 3) as f32 * 0.95 - 0.95 + 0.2 * scatter(seed + k + 20),
            row as f32 * 0.72 + s * 0.4,
            (j / 3) as f32 * 0.95 - 0.5,
        );
        c.set(at + p, turn(0.7 * (scatter(seed + k + 40) - 0.5), 0.0, 0.0), |c| {
            c.matte(card(seed + k)).cuboid(Vec3::ZERO, v(s, s * 0.8, s * 1.1));
            c.matte(chalk() * 0.8).cuboid(Vec3::ZERO, v(s * 0.16, s * 0.82, s * 1.12));
        });
    }
}

/// The Dugout, where it is all run from: logs and earth with a mast on top.
pub(super) fn dugout(c: &mut Clay) -> Finish {
    ground(c, 10.2);
    // The mound, turfed, and the log roof showing where it was cut.
    let turf = rgb(0.27, 0.31, 0.14);
    c.bevel = 0.35;
    c.matte(turf).tapered(G - 0.1, [-7.6, 5.4, -7.8, 3.6], 3.5, [-5.6, 3.6, -5.8, 2.6]);
    c.matte(turf * 1.15).tapered(3.4, [-5.0, 3.0, -5.2, 2.2], 4.1, [-4.1, 2.1, -4.3, 1.5]);
    c.bevel = 0.05;
    for k in 0..if c.far { 0 } else { 26u32 } {
        let (a, r) = (scatter(k * 3) * TAU, 0.75 + 0.2 * scatter(k * 7));
        let at = v(-1.1 + a.sin() * 5.6 * r, 2.4 + 0.9 * scatter(k), -2.0 + a.cos() * 4.9 * r);
        c.matte(turf * (0.8 + 0.6 * scatter(k + 5))).lump(at, turn(a, 0.0, 0.0), v(0.9, 0.5, 0.8), 6);
    }
    // The front: log walls, a deep door, slits with lamplight.
    let (z, y1) = (4.1, 3.3);
    for (x0, x1) in [(-6.0, -2.3), (0.1, 3.9)] {
        logs(c, v((x0 + x1) / 2.0, G, z), v((x0 + x1) / 2.0, y1, z), Vec3::X, x1 - x0, 0.2, 3);
        c.matte(rgb(0.05, 0.05, 0.04)).cuboid(v((x0 + x1) / 2.0, 2.05, z + 0.16), v(2.1, 0.55, 0.22));
        c.glow().cuboid(v((x0 + x1) / 2.0, 2.05, z + 0.21), v(1.8, 0.3, 0.18));
    }
    for x in [-2.3, 0.1] {
        logs(c, v(x, G, 3.6), v(x, G, 5.0), Vec3::Y, 5.9, 0.23, 17);
    }
    logs(c, v(-1.1, 3.35, 2.4), v(-1.1, 3.35, 5.4), Vec3::X, 3.4, 0.2, 29);
    c.matte(rgb(0.05, 0.05, 0.04)).cuboid(v(-1.1, 1.6, 3.5), v(2.2, 2.7, 0.3));
    c.matte(sunflower()).cuboid(v(-1.1, 1.45, 3.7), v(1.2, 2.2, 0.12));
    c.matte(loam()).turned(v(-0.7, 1.4, 3.75), Vec3::Z, &[(0.0, 0.08), (0.08, 0.07)], 8);
    c.matte(rgb(0.42, 0.29, 0.15)).cuboid(v(-1.1, G + 0.05, 5.4), v(1.5, 0.08, 0.9));
    for x in [-6.2, 0.9] {
        let big = Affine3A::from_scale_rotation_translation(Vec3::splat(2.0), Quat::IDENTITY, v(x, G, 5.7));
        c.within(big, |c| bags(c, Vec3::ZERO, 5, 90));
    }
    // The emblem on a tarpaulin over the top.
    c.set(v(-1.0, 4.2, -1.6), FLAT, |c| plate(c, 4.4));
    // The mast and dishes.
    lattice(c, v(-4.7, 3.2, -5.4), 1.2, 0.5, 6.6, 6);
    c.paint(sunflower()).turned(v(-4.7, 9.7, -5.4), Vec3::Y, &[(0.0, 0.2), (0.5, 0.16), (0.52, 0.05), (1.7, 0.03)], 8);
    dish(c, v(2.6, 3.4, -5.6), 1.15, chalk(), 0.35);
    dish(c, v(-4.6, 3.6, 0.7), 0.7, chalk(), -0.5);
    // The canteen: a stove, a table with the map, a kettle.
    c.set(v(6.9, G, 2.2), turn(-0.3, 0.0, 0.0), |c| {
        c.matte(wood()).cuboid(v(0.0, 0.85, 0.0), v(2.4, 0.1, 1.5));
        for (x, z) in [(-1.0, -0.6), (1.0, -0.6), (-1.0, 0.6), (1.0, 0.6)] {
            c.rod(v(x, 0.0, z), v(x, 0.84, z), 0.06, 5);
        }
        c.matte(chalk()).cuboid(v(-0.1, 0.92, 0.0), v(1.8, 0.03, 1.15));
        c.matte(sage()).cuboid(v(-0.4, 0.94, 0.1), v(0.7, 0.03, 0.6));
        c.matte(rgb(0.65, 0.10, 0.06)).cuboid(v(0.3, 0.95, -0.2), v(0.7, 0.02, 0.07));
        c.metal(tape()).turned(v(0.95, 0.9, 0.35), Vec3::Y, &[(0.0, 0.17), (0.2, 0.17), (0.3, 0.06)], 10);
    });
    awning(c, v(6.9, 3.1, 0.9), -0.3, 3.6, 2.9, 0.35, sage() * 0.8, true);
    for (x, z) in [(7.6, -4.4), (8.3, -3.6), (7.4, -3.4)] {
        barrel(c, x, z, if x > 8.0 { sunflower() } else { olive() });
    }
    logs(c, v(6.6, G + 0.25, -7.0), v(8.6, G + 0.25, -7.0), Vec3::Z, 2.6, 0.24, 51);
    logs(c, v(7.0, G + 0.67, -7.0), v(8.2, G + 0.67, -7.0), Vec3::Z, 2.6, 0.24, 57);
    c.set(v(-8.3, G, 4.6), turn(0.25, 0.0, 0.0), |c| {
        container(c, Vec3::ZERO, PI / 2.0, 3.0, olive());
    });
    flag(c, v(-8.0, G, 7.4), 7.2);
    done(finish())
}

/// The Generator: a diesel, two panels and a fan, small enough to have several.
pub(super) fn generator(c: &mut Clay) -> Finish {
    ground(c, 4.1);
    c.speck = 0.7;
    c.set(v(-1.2, G, -0.9), FLAT, |c| {
        c.paint(loam()).cuboid(v(0.0, 0.2, 0.0), v(2.2, 0.4, 3.7));
        c.bevel = 0.08;
        c.paint(sunflower()).cuboid(v(0.0, 1.25, 0.0), v(1.9, 1.75, 3.4));
        c.bevel = 0.03;
        c.paint(loam());
        for z in [-0.9, 0.9] {
            c.cuboid(v(0.0, 1.25, z), v(1.94, 1.78, 0.12));
        }
        c.set(v(0.98, 1.3, 0.0), turn(PI / 2.0, 0.0, 0.0), |c| louvre(c, 0.0, 0.0, 1.4, 0.95));
        // The fan in its roof.
        c.paint(loam()).turned(v(0.0, 2.1, 0.75), Vec3::Y, &[(0.0, 0.72), (0.18, 0.72), (0.18, 0.6), (0.0, 0.6)], 20);
        c.spinning(v(0.0, 2.2, 0.75), 9.0);
        for k in 0..4 {
            c.set(v(0.0, 2.2, 0.75), turn(k as f32 * PI / 2.0, 0.0, 0.25), |c| {
                c.metal(tape()).cuboid(v(0.0, 0.0, 0.3), v(0.22, 0.03, 0.5));
            });
        }
        c.moving(Motion::Still);
        c.metal(rgb(0.22, 0.17, 0.14)).turned(
            v(-0.5, 2.1, -1.1),
            Vec3::Y,
            &[(0.0, 0.15), (1.3, 0.15), (1.32, 0.2), (1.4, 0.2), (1.4, 0.12)],
            10,
        );
        c.set(v(0.35, 2.15, -0.85), FLAT, |c| plate(c, 1.05));
    });
    // Two panels on a wooden frame.
    for z in [-1.6, 0.7] {
        c.set(v(1.95, G + 1.1, z), turn(0.0, 0.0, -0.45), |c| {
            c.paint(tape()).cuboid(Vec3::ZERO, v(2.0, 0.08, 2.0));
            c.matte(rgb(0.06, 0.09, 0.19)).cuboid(v(0.0, 0.03, 0.0), v(1.88, 0.08, 1.88));
            c.matte(tape() * 0.8);
            for k in 1..4 {
                let t = k as f32 * 0.47 - 0.94;
                c.cuboid(v(t, 0.075, 0.0), v(0.025, 0.01, 1.88));
                c.cuboid(v(0.0, 0.075, t), v(1.88, 0.01, 0.025));
            }
        });
        c.matte(wood());
        for dz in [-0.7, 0.7] {
            c.rod(v(1.25, G, z + dz), v(1.25, G + 1.4, z + dz), 0.06, 5);
            c.rod(v(2.7, G, z + dz), v(2.7, G + 0.75, z + dz), 0.06, 5);
        }
    }
    // A cable drum, jerrycans, a cat's worth of cable.
    c.set(v(-0.6, G + 0.62, 2.8), turn(0.5, 0.0, 0.0), |c| {
        c.matte(wood() * 1.3);
        for x in [-0.42, 0.34] {
            c.turned(v(x, 0.0, 0.0), Vec3::X, &[(0.0, 0.62), (0.08, 0.62)], 16);
        }
        c.matte(rgb(0.06, 0.06, 0.06)).turned(v(-0.34, 0.0, 0.0), Vec3::X, &[(0.0, 0.45), (0.68, 0.45)], 14);
    });
    c.matte(rgb(0.06, 0.06, 0.06)).wire(
        &[v(-0.7, G + 0.05, 2.3), v(0.3, G + 0.06, 1.8), v(0.2, G + 0.06, 0.8), v(-0.2, G + 0.5, 0.4)],
        0.06,
        5,
    );
    for k in 0..3 {
        c.paint([olive(), sunflower(), olive() * 0.8][k])
            .cuboid(v(1.2 + k as f32 * 0.42, G + 0.34, 3.0), v(0.28, 0.66, 0.5));
    }
    c.team();
    flag(c, v(-3.2, G, 2.6), 4.4);
    done(finish())
}

/// The Post Office: all supplies come by parcel.
pub(super) fn post_office(c: &mut Clay) -> Finish {
    ground(c, 7.2);
    let hall = [-5.6, 1.6, -5.6, 0.8];
    shed(c, hall, 3.1, 1.5, rgb(0.60, 0.55, 0.42), olive() * 1.1);
    on_roof(c, hall, 3.1, 1.5, 1.0, -2.4, 2.7);
    on_roof(c, hall, 3.1, 1.5, -1.0, -2.4, 2.7);
    wall(c, hall, 0, |c, _| {
        gate(c, -1.4, 2.6, 2.4, sunflower(), loam());
        panes(c, 0.7, 2.9, 1.9, 1.0, 3, 7);
        // Its sign: an envelope.
        c.matte(chalk()).cuboid(v(0.0, 3.95, 0.2), v(1.7, 1.05, 0.12));
        c.matte(loam());
        for s in [-1.0, 1.0] {
            c.rod(v(s * 0.8, 4.4, 0.28), v(0.0, 3.88, 0.28), 0.05, 5);
        }
        c.matte(rgb(0.65, 0.10, 0.06)).turned(v(0.0, 3.84, 0.25), Vec3::Z, &[(0.0, 0.16), (0.06, 0.13)], 11);
    });
    awning(c, v(0.4, 2.9, 0.85), 0.0, 2.6, 1.6, 0.4, chalk(), true);
    // The dock: rollers from the yard into the hall.
    c.set(v(3.3, G, -2.4), FLAT, |c| {
        c.paint(sunflower());
        c.both(|c| c.cuboid(v(0.62, 0.8, 0.0), v(0.1, 0.16, 6.0)));
        c.metal(tape());
        for k in 0..if c.far { 5 } else { 17 } {
            let z = -2.85 + 5.7 * k as f32 / if c.far { 4.0 } else { 16.0 };
            c.rod(v(-0.58, 0.8, z), v(0.58, 0.8, z), 0.07, 6);
        }
        c.paint(loam());
        for z in [-2.6, 0.0, 2.6] {
            c.both(|c| c.rod(v(0.6, 0.0, z), v(0.6, 0.75, z), 0.06, 5));
        }
        for (k, z) in [-2.0f32, -0.6, 0.9, 2.2].into_iter().enumerate() {
            c.set(v(0.05, 1.24, z), turn(0.2 * k as f32, 0.0, 0.0), |c| {
                let s = 0.75 + 0.1 * (k % 2) as f32;
                c.matte(card(k as u32)).cuboid(Vec3::ZERO, v(s, 0.7, s));
                c.matte(chalk() * 0.8).cuboid(Vec3::ZERO, v(0.12, 0.72, s + 0.02));
            });
        }
    });
    // The biggest parcel: whoever sent it, it is for the owner.
    c.set(v(5.3, G, 3.9), turn(-0.3, 0.0, 0.0), |c| {
        c.bevel = 0.06;
        c.matte(card(1)).cuboid(v(0.0, 1.15, 0.0), v(2.4, 2.3, 2.4));
        c.team();
        c.cuboid(v(0.0, 1.15, 0.0), v(0.36, 2.36, 2.46));
        c.cuboid(v(0.0, 1.15, 0.0), v(2.46, 2.36, 0.36));
        c.both(|c| c.lump(v(0.38, 2.5, 0.0), turn(0.0, 0.0, 0.35), v(0.75, 0.3, 0.42), 10));
        c.bevel = 0.03;
    });
    parcels(c, v(-3.9, G, 3.6), 11, 3);
    parcels(c, v(0.4, G, 4.8), 8, 23);
    parcels(c, v(5.6, G, -0.4), 7, 43);
    // The letter box and a handcart.
    c.paint(sunflower()).turned(
        v(-1.0, G, 3.0),
        Vec3::Y,
        &[(0.0, 0.36), (0.1, 0.32), (1.35, 0.32), (1.4, 0.38), (1.55, 0.3), (1.62, 0.0)],
        14,
    );
    c.matte(loam()).cuboid(v(-1.0, G + 1.15, 3.3), v(0.36, 0.07, 0.06));
    c.set(v(2.7, G, 2.9), turn(0.6, 0.0, 0.0), |c| {
        c.paint(olive()).cuboid(v(0.0, 0.4, 0.0), v(0.9, 0.08, 1.4));
        c.wire(&[v(-0.4, 0.4, -0.7), v(-0.4, 1.3, -0.95), v(0.4, 1.3, -0.95), v(0.4, 0.4, -0.7)], 0.04, 5);
        c.matte(rgb(0.08, 0.08, 0.08));
        for (x, z) in [(-0.4, -0.5), (0.4, -0.5), (-0.4, 0.5), (0.4, 0.5)] {
            c.turned(v(x - 0.05, 0.18, z), Vec3::X, &[(0.0, 0.18), (0.1, 0.18)], 9);
        }
    });
    flag(c, v(-6.4, G, 5.8), 5.8);
    done(finish())
}

/// A race gate for drones, `h` high.
fn gate_(c: &mut Clay, at: Vec3, yaw: f32, h: f32, tint: Vec3) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        let w = h * 0.45;
        c.matte(tint).wire(&[v(-w, 0.0, 0.0), v(-w, h, 0.0), v(w, h, 0.0), v(w, 0.0, 0.0)], 0.11, 7);
        c.matte(chalk());
        for x in [-0.6, 0.0, 0.6] {
            c.rod(v(x * w - 0.15, h, 0.0), v(x * w + 0.15, h, 0.0), 0.125, 7);
        }
    });
}

/// The Internet Cafe, where the side finds its recruits: screens in the window, a sign with a
/// controller on it, and a course to practise on behind.
pub(super) fn cafe(c: &mut Clay) -> Finish {
    ground(c, 7.8);
    let shop = [-6.2, 1.2, -4.6, 1.4];
    let brick = rgb(0.47, 0.25, 0.17);
    c.bevel = 0.05;
    c.paint(brick).tapered(G - 0.02, shop, 3.9, shop);
    c.matte(chalk() * 0.8);
    rim(c, &oct(grown(shop, 0.06), 0.01), 3.75, 0.45, 0.28);
    c.matte(loam() * 1.3).tapered(3.8, grown(shop, -0.1), 3.95, grown(shop, -0.1));
    if !c.far {
        c.paint(brick * 0.75);
        for side in 1..4 {
            wall(c, shop, side, |c, len| {
                for k in 0..7 {
                    c.cuboid(v(0.0, 0.7 + k as f32 * 0.42, 0.0), v(len, 0.035, 0.03));
                }
            });
        }
    }
    wall(c, shop, 0, |c, _| {
        // The window: rows of screens with the backs of heads before them.
        c.matte(rgb(0.04, 0.04, 0.05)).cuboid(v(-1.0, 1.75, 0.03), v(4.6, 1.95, 0.14));
        for k in 0..8 {
            let (x, y) = (-2.7 + (k % 4) as f32 * 1.13, 1.35 + (k / 4) as f32 * 0.85);
            c.glow().cuboid(v(x, y, 0.08), v(0.82, 0.5, 0.1));
            c.matte(card(k as u32) * 0.5).lump(v(x + 0.1, y - 0.2, 0.18), FLAT, v(0.26, 0.3, 0.16), 8);
        }
        door(c, 2.35, sunflower());
        c.set(v(-0.6, 0.0, 0.0), FLAT, |c| c.paint(sunflower()).cuboid(v(-0.4, 0.72, 0.1), v(4.7, 0.14, 0.24)));
    });
    awning(c, v(-3.5, 3.45, 1.45), 0.0, 4.8, 1.3, 0.45, chalk(), true);
    // The sign on the roof: a controller as long as a man is tall.
    c.set(v(-2.5, 5.0, 0.3), turn(0.0, -0.55, 0.0), |c| {
        c.matte(wood());
        c.both(|c| c.rod(v(1.2, -0.95, -0.75), v(1.2, 0.3, -0.1), 0.08, 6));
        c.bevel = 0.18;
        c.paint(chalk()).cuboid(Vec3::ZERO, v(3.0, 1.2, 0.42));
        c.both(|c| c.lump(v(1.35, -0.4, 0.02), turn(0.0, 0.0, 0.35), v(0.95, 1.5, 0.48), 12));
        c.bevel = 0.03;
        c.matte(loam());
        c.both(|c| c.turned(v(0.6, -0.28, 0.2), Vec3::Z, &[(0.0, 0.26), (0.16, 0.26), (0.2, 0.18)], 14));
        c.cuboid(v(-1.1, 0.2, 0.2), v(0.55, 0.17, 0.12));
        c.cuboid(v(-1.1, 0.2, 0.2), v(0.17, 0.55, 0.12));
        for (k, (x, y)) in [(1.1, 0.45), (1.35, 0.2), (1.1, -0.05), (0.85, 0.2)].into_iter().enumerate() {
            c.matte([sunflower(), rgb(0.62, 0.12, 0.07), olive(), rgb(0.18, 0.35, 0.50)][k]);
            c.turned(v(x, y, 0.2), Vec3::Z, &[(0.0, 0.13), (0.1, 0.11)], 10);
        }
        c.glow().cuboid(v(0.0, 0.3, 0.2), v(0.4, 0.12, 0.08));
    });
    c.set(v(-2.5, 3.98, -2.7), FLAT, |c| plate(c, 2.6));
    dish(c, v(-5.3, 3.95, -3.7), 0.7, chalk(), 0.4);
    c.paint(tape()).cuboid(v(0.2, 4.2, -3.6), v(1.1, 0.7, 1.1));
    // Tables outside under a parasol, cups on them.
    for (x, z) in [(-4.6, 4.6), (-1.9, 5.2)] {
        c.matte(wood()).turned(
            v(x, G, z),
            Vec3::Y,
            &[(0.0, 0.3), (0.05, 0.06), (0.8, 0.06), (0.82, 0.6), (0.88, 0.6)],
            12,
        );
        for k in 0..3 {
            let a = k as f32 * TAU / 3.0 + x;
            c.matte(sunflower()).turned(
                v(x + a.sin() * 1.05, G, z + a.cos() * 1.05),
                Vec3::Y,
                &[(0.0, 0.24), (0.45, 0.2), (0.5, 0.28)],
                9,
            );
        }
        c.matte(wood()).rod(v(x, G + 0.8, z), v(x, G + 2.6, z), 0.05, 6);
    }
    for k in 0..8 {
        let (a, b) = (k as f32 * TAU / 8.0, (k + 1) as f32 * TAU / 8.0);
        let at = v(-4.6, G + 2.65, 4.6);
        if k % 2 == 0 {
            c.team()
        } else {
            c.matte(chalk())
        };
        let p = |a: f32| at + v(a.sin() * 1.45, -0.45, a.cos() * 1.45);
        c.loft(&[at - Vec3::Y * 0.04, p(a) - Vec3::Y * 0.04, p(b) - Vec3::Y * 0.04], &[at, p(a), p(b)]);
    }
    // The course: gates, a drone in one of them, tyres.
    gate_(c, v(4.2, G, 4.4), 0.5, 2.0, sunflower());
    gate_(c, v(5.9, G, 0.8), -0.5, 2.5, olive());
    gate_(c, v(4.0, G, -3.2), 0.2, 2.0, sunflower());
    c.matte(rgb(0.25, 0.25, 0.25)).rod(v(5.9, G + 1.25, 0.8), v(5.9, G, 0.8), 0.02, 4);
    small(c, v(5.9, G + 1.25, 0.8), 1.0, sunflower());
    for (x, z) in [(2.6, -5.6), (3.8, -5.9), (3.2, -5.7)] {
        let up = if x == 3.2 { 0.28 } else { 0.0 };
        c.matte(rgb(0.08, 0.08, 0.08));
        c.turned(
            v(x, G + up, z),
            Vec3::Y,
            &[(0.0, 0.3), (0.0, 0.52), (0.06, 0.58), (0.2, 0.58), (0.26, 0.52), (0.26, 0.3), (0.0, 0.3)],
            14,
        );
    }
    crate_(c, v(6.4, G, -5.2), 0.3, 1.1, olive());
    flag(c, v(-6.9, G, 3.0), 6.0);
    done(finish())
}

/// The Drone Meadow: mats to land on, a hut to watch from, chargers and a windsock.
pub(super) fn meadow(c: &mut Clay) -> Finish {
    ground(c, 11.4);
    c.bevel = 0.1;
    c.matte(rgb(0.30, 0.34, 0.16)).plan(G - 0.05, G + 0.04, 0.1, &oct([-10.4, 10.4, -10.2, 10.4], 3.0));
    c.bevel = 0.03;
    let g = G + 0.04;
    for k in 0..6 {
        let at = v([-6.2, 0.4, 6.9][k % 3], g, [1.6, 7.0][k / 3]);
        let sides = if c.far { 14 } else { 28 };
        c.matte(loam() * 0.9).turned(at, Vec3::Y, &[(0.0, 2.45), (0.06, 2.4)], sides);
        c.matte(if k % 2 == 0 { sunflower() } else { chalk() });
        c.turned(
            at + Vec3::Y * 0.03,
            Vec3::Y,
            &[(0.0, 2.1), (0.05, 2.1), (0.05, 1.85), (0.0, 1.85), (0.0, 2.1)],
            if c.far { 14 } else { 28 },
        );
        c.set(at + Vec3::Y * 0.065, FLAT, |c| {
            if k == 4 {
                c.team();
                orc(c, 3.0, loam() * 0.5);
                return;
            }
            c.matte(chalk());
            for x in [-0.6, 0.6] {
                c.mark(&[(x - 0.17, -0.95), (x + 0.17, -0.95), (x + 0.17, 0.95), (x - 0.17, 0.95)]);
            }
            c.mark(&[(-0.45, -0.17), (0.45, -0.17), (0.45, 0.17), (-0.45, 0.17)]);
        });
        for j in 0..4 {
            let a = (j as f32 + 0.5) * PI / 2.0;
            c.glow().turned(at + v(a.sin() * 2.55, 0.0, a.cos() * 2.55), Vec3::Y, &[(0.0, 0.12), (0.12, 0.1)], 7);
        }
    }
    // The hut on its stilts, glass to the field.
    let hut = [-9.0, -4.6, -8.6, -5.4];
    c.matte(wood());
    for (x, z) in [(-8.7, -8.3), (-4.9, -8.3), (-8.7, -5.7), (-4.9, -5.7)] {
        c.rod(v(x, G, z), v(x, 3.0, z), 0.16, 7);
    }
    for z in [-8.3, -5.7] {
        c.rod(v(-8.7, G + 0.2, z), v(-4.9, 2.8, z), 0.08, 5);
        c.rod(v(-4.9, G + 0.2, z), v(-8.7, 2.8, z), 0.08, 5);
    }
    c.paint(olive()).tapered(2.9, grown(hut, 0.3), 3.1, grown(hut, 0.3));
    c.paint(sage()).tapered(3.05, hut, 4.0, hut);
    glass(c).tapered(3.98, grown(hut, -0.08), 5.0, grown(hut, 0.12));
    c.paint(olive() * 0.8);
    for (x, z) in [(hut[0], hut[2]), (hut[1], hut[2]), (hut[0], hut[3]), (hut[1], hut[3]), (-6.8, hut[3])] {
        c.rod(v(x, 3.9, z), v(x, 5.05, z), 0.09, 5);
    }
    c.team().tapered(5.0, grown(hut, 0.45), 5.22, grown(hut, 0.35));
    dish(c, v(-7.9, 5.2, -7.3), 0.75, chalk(), 0.7);
    c.matte(wood());
    for s in [-0.3, 0.3] {
        c.rod(v(-4.2, G, -7.0 + s), v(-4.75, 3.1, -7.0 + s), 0.05, 5);
    }
    for k in 0..if c.far { 0 } else { 7 } {
        let t = (k as f32 + 0.6) / 7.4;
        c.rod(v(-4.2 - 0.55 * t, G + 2.8 * t, -7.3), v(-4.2 - 0.55 * t, G + 2.8 * t, -6.7), 0.035, 4);
    }
    // The charging shelter: drones in rows under a bent roof.
    let (x0, x1) = (-1.6, 8.8);
    for x in [x0, (x0 + x1) / 2.0, x1] {
        c.matte(wood()).rod(v(x, G, -8.8), v(x, 2.6, -8.8), 0.1, 6);
        c.rod(v(x, G, -5.3), v(x, 3.3, -5.3), 0.1, 6);
    }
    for k in 0..5 {
        let (a, b) = (x0 - 0.3 + k as f32 * 2.2, x0 - 0.3 + (k + 1) as f32 * 2.2 - 0.03);
        let tint = if k == 3 { sunflower() * 0.85 } else { sage() * (0.8 + 0.2 * scatter(k as u32 + 3)) };
        iron(c, [v(a, 3.45, -4.9), v(a, 2.7, -9.2), v(b, 2.7, -9.2), v(b, 3.45, -4.9)], tint);
    }
    c.matte(wood()).cuboid(v(3.6, G + 0.75, -6.4), v(9.6, 0.1, 1.5));
    for k in 0..7 {
        small(
            c,
            v(-0.5 + k as f32 * 1.38, G + 0.8, -6.3),
            0.1 * (k % 3) as f32,
            [sunflower(), chalk(), olive()][k % 3],
        );
        c.glow().cuboid(v(-0.5 + k as f32 * 1.38, G + 0.62, -5.63), v(0.3, 0.09, 0.05));
    }
    sock(c, v(9.4, g, -3.0), 4.4, sunflower());
    for (k, (x, z)) in [(-9.3, -1.6), (-8.6, -1.2), (9.6, 4.3), (3.8, 4.4), (-2.8, 4.2), (3.6, -1.9), (-1.4, -2.6)]
        .into_iter()
        .enumerate()
    {
        c.matte(rgb(0.25, 0.36, 0.13)).rod(v(x, g, z), v(x, g + 0.6, z), 0.03, 4);
        c.matte([sunflower(), rgb(0.68, 0.12, 0.07), chalk()][k % 3]).turned(
            v(x, g + 0.6, z),
            v(0.2, 1.0, 0.3),
            &[(0.0, 0.05), (0.04, 0.2), (0.06, 0.0)],
            8,
        );
    }
    flag(c, v(-9.8, g, -3.6), 6.2);
    done(finish())
}

/// The Think Shed: the side's laboratory is somebody's garden.
pub(super) fn think_shed(c: &mut Clay) -> Finish {
    ground(c, 8.4);
    let main = [-6.6, -0.6, -6.2, 0.6];
    shed(c, main, 3.0, 1.9, rgb(0.33, 0.44, 0.40), loam() * 1.5);
    on_roof(c, main, 3.0, 1.9, 1.0, -3.0, 2.9);
    on_roof(c, main, 3.0, 1.9, -1.0, -3.0, 2.9);
    wall(c, main, 0, |c, _| {
        door(c, 0.0, sunflower());
        for x in [-1.9, 1.9] {
            panes(c, x - 0.75, x + 0.75, 2.0, 1.1, 2, 5 + (x > 0.0) as u32);
        }
        // An idea, lit, over the door.
        c.glow().lump(v(0.0, 4.0, 0.35), FLAT, v(0.8, 0.85, 0.7), 14);
        c.metal(tape()).turned(v(0.0, 3.35, 0.35), Vec3::Y, &[(0.0, 0.12), (0.08, 0.22), (0.3, 0.24)], 12);
    });
    // The greenhouse: rockets under glass.
    let g = [1.0, 6.6, -6.2, -1.4];
    let mid = (g[0] + g[1]) / 2.0;
    c.paint(chalk() * 0.8).tapered(G, g, G + 0.6, g);
    let hoop_ = |x: f32, y: f32, z: f32| v(x, y, z);
    for k in 0..=5 {
        let z = g[2] + (g[3] - g[2]) * k as f32 / 5.0;
        let bow: Vec<_> = (0..=8)
            .map(|j| j as f32 / 8.0 * PI)
            .map(|a| hoop_(mid - a.cos() * 2.75, G + 0.6 + a.sin() * 2.7, z))
            .collect();
        c.paint(chalk()).wire(&bow, 0.06, 5);
    }
    for a in [0.35f32, 0.9, 1.57, 2.24, 2.79] {
        let p = v(mid - a.cos() * 2.75, G + 0.6 + a.sin() * 2.7, 0.0);
        c.rod(p + Vec3::Z * g[2], p + Vec3::Z * g[3], 0.045, 5);
    }
    for k in 0..3 {
        let x = g[0] + 1.1 + k as f32 * 1.7;
        for z in [-5.2, -3.8, -2.4] {
            c.matte(rgb(0.50, 0.27, 0.16)).turned(
                v(x, G + 0.5, z),
                Vec3::Y,
                &[(0.0, 0.3), (0.5, 0.42), (0.55, 0.42)],
                11,
            );
            missile(
                c,
                v(x, G + 1.0, z),
                Vec3::Y,
                1.4 - 0.12 * (x - mid).abs(),
                0.14,
                chalk(),
                [sunflower(), olive(), rgb(0.66, 0.12, 0.07)][k],
            );
            c.matte(rgb(0.25, 0.38, 0.13));
            for s in [-1.0, 1.0] {
                c.lump(v(x + s * 0.3, G + 1.12, z), turn(0.0, 0.0, s * 0.5), v(0.42, 0.07, 0.18), 6);
            }
        }
    }
    // A test stand with an engine on it, and the scorched ground behind.
    c.set(v(3.9, G, 4.2), turn(-0.5, 0.0, 0.0), |c| {
        c.stuff(Slot::Concrete, Vec3::splat(0.8), 0.0).cuboid(v(0.0, 0.2, 0.0), v(2.2, 0.4, 2.8));
        c.paint(sunflower());
        for (x, z) in [(-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] {
            c.rod(v(x, 0.4, z), v(x * 0.5, 1.5, z * 0.8), 0.09, 6);
        }
        c.paint(tape()).turned(
            v(0.0, 1.75, -1.4),
            Vec3::Z,
            &[(0.0, 0.3), (0.0, 0.42), (0.5, 0.6), (1.9, 0.62), (2.2, 0.72), (2.5, 0.72), (2.5, 0.55), (0.0, 0.3)],
            18,
        );
        c.metal(rgb(0.3, 0.26, 0.23)).turned(
            v(0.0, 1.75, 0.95),
            Vec3::Z,
            &[(0.0, 0.52), (0.03, 0.52), (0.25, 0.0)],
            12,
        );
        c.matte(rgb(0.65, 0.10, 0.06)).wire(&[v(0.3, 2.3, 0.2), v(0.8, 1.9, 0.5), v(1.0, 0.5, 0.9)], 0.05, 5);
    });
    c.matte(rgb(0.07, 0.06, 0.05)).plan(G - 0.04, G + 0.02, 0.0, &oct([4.6, 7.4, 1.2, 3.4], 0.9));
    // A blackboard with the sum on it, a telescope, a cable spool for a table.
    c.set(v(-0.4, G, 3.7), turn(0.35, 0.0, 0.0), |c| {
        c.matte(wood());
        c.both(|c| c.rod(v(1.0, 0.0, 0.25), v(0.9, 2.2, -0.05), 0.06, 5));
        c.set(v(0.0, 1.45, 0.1), turn(0.0, -0.12, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(2.4, 1.5, 0.08));
            c.matte(rgb(0.10, 0.16, 0.13)).cuboid(v(0.0, 0.0, 0.03), v(2.2, 1.3, 0.07));
            c.matte(chalk());
            c.wire(&[v(-0.9, -0.4, 0.08), v(-0.5, 0.25, 0.08), v(0.1, 0.4, 0.08), v(0.8, -0.35, 0.08)], 0.025, 4);
            for (x, w) in [(-0.6, 0.6), (0.55, 0.7)] {
                c.cuboid(v(x, 0.5, 0.075), v(w, 0.05, 0.02));
            }
        });
    });
    c.set(v(-5.0, G, 4.2), FLAT, |c| {
        c.matte(wood());
        for k in 0..3 {
            let a = k as f32 * TAU / 3.0;
            c.rod(v(a.sin() * 0.8, 0.0, a.cos() * 0.8), v(0.0, 1.5, 0.0), 0.05, 5);
        }
        c.team().turned(
            v(-0.3, 1.15, -0.75),
            v(0.3, 0.7, 1.0),
            &[(0.0, 0.14), (0.7, 0.16), (0.72, 0.24), (2.1, 0.28), (2.15, 0.22)],
            14,
        );
    });
    for k in 0..4 {
        crate_(
            c,
            v(-7.2, G + 0.72 * (k / 3) as f32, 1.7 + 1.1 * (k % 3) as f32),
            0.1 * k as f32,
            0.8,
            [olive(), sunflower() * 0.85, sage()][k % 3],
        );
    }
    flag(c, v(-7.4, G, 6.6), 6.2);
    done(finish())
}

/// The Crowdfunder: a jar for coins, taller than the house, and a screen that says thank you.
pub(super) fn crowdfunder(c: &mut Clay) -> Finish {
    ground(c, 5.9);
    let hut = [-5.0, -1.2, -4.4, -0.6];
    shed(c, hut, 2.5, 1.2, rgb(0.62, 0.52, 0.34), sunflower() * 0.85);
    wall(c, hut, 0, |c, _| {
        door(c, -0.9, olive());
        panes(c, 0.2, 1.6, 1.7, 0.9, 2, 3);
    });
    // The jar: a glass wall of staves so that the coins show through, a lid with a slot.
    let at = v(2.2, G, -1.2);
    c.matte(wood()).turned(at, Vec3::Y, &[(0.0, 2.25), (0.3, 2.2)], 20);
    let gold = rgb(0.86, 0.62, 0.14);
    c.metal(gold).turned(at + Vec3::Y * 0.3, Vec3::Y, &[(0.0, 1.72), (2.3, 1.74), (2.6, 1.2), (2.75, 0.0)], 20);
    for k in 0..if c.far { 0 } else { 46u32 } {
        let (a, t) = (k as f32 * 2.4, scatter(k * 3 + 1));
        let r = 1.72;
        c.set(
            at + v(a.sin() * r, 0.6 + 2.0 * t, a.cos() * r),
            turn(a, PI / 2.0 + 0.5 * (scatter(k) - 0.5), 0.0),
            |c| {
                c.metal(gold * (0.8 + 0.4 * scatter(k + 9))).turned(
                    Vec3::ZERO,
                    Vec3::Y,
                    &[(0.0, 0.26), (0.06, 0.26)],
                    10,
                );
            },
        );
    }
    for k in 0..if c.far { 0 } else { 14u32 } {
        let (a, r) = (k as f32 * 2.4, 1.2 * scatter(k + 60).sqrt());
        c.set(at + v(a.sin() * r, 3.05 - r * 0.25, a.cos() * r), turn(a, 0.35, 0.2), |c| {
            c.metal(gold * 1.1).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.27), (0.06, 0.27)], 10);
        });
    }
    c.paint(rgb(0.62, 0.72, 0.72));
    for k in 0..10 {
        let a = k as f32 * TAU / 10.0;
        let p = |r: f32, y: f32| at + v(a.sin() * r, y, a.cos() * r);
        c.wire(&[p(1.95, 0.3), p(2.0, 3.6), p(1.5, 4.3)], 0.045, 5);
    }
    for (y, r) in [(0.34, 1.95), (1.7, 1.98), (3.6, 2.0)] {
        hoop(c, at + Vec3::Y * y, Vec3::Y, r + 0.05, 0.08);
    }
    c.team().turned(
        at + Vec3::Y * 4.25,
        Vec3::Y,
        &[(0.0, 1.55), (0.0, 1.72), (0.5, 1.72), (0.58, 1.6), (0.6, 0.0)],
        22,
    );
    c.matte(rgb(0.04, 0.04, 0.04)).cuboid(at + v(0.0, 4.86, 1.05), v(1.3, 0.03, 0.2));
    c.set(at + v(0.0, 4.87, -0.3), FLAT, |c| {
        c.matte(chalk());
        orc(c, 1.75, loam() * 0.6);
    });
    // A coin on its way in.
    c.set(at + v(0.0, 5.35, 1.05), turn(0.0, 0.0, PI / 2.0) * turn(0.0, PI / 2.0, 0.0), |c| {
        c.metal(gold * 1.1).turned(-Vec3::Y * 0.06, Vec3::Y, &[(0.0, 0.62), (0.12, 0.62)], 18);
        c.metal(gold * 0.7).turned(Vec3::Y * 0.05, Vec3::Y, &[(0.0, 0.45), (0.03, 0.42)], 16);
    });
    // The total, on a board that climbs.
    c.set(v(-3.2, G, 3.2), turn(0.35, 0.0, 0.0), |c| {
        c.matte(wood());
        c.both(|c| c.rod(v(1.1, 0.0, -0.1), v(1.1, 2.4, -0.1), 0.08, 6));
        c.paint(loam()).cuboid(v(0.0, 1.8, 0.0), v(2.8, 1.6, 0.16));
        c.glow();
        for (k, h) in [0.3, 0.45, 0.4, 0.7, 0.95, 1.2].into_iter().enumerate() {
            c.cuboid(v(-1.05 + k as f32 * 0.42, 1.12 + h / 2.0, 0.08), v(0.28, h, 0.06));
        }
    });
    c.paint(sunflower());
    drum(c, v(0.6, G, 3.6), Vec3::Y, 0.9, 0.35);
    c.set(v(3.3, G, 3.9), turn(-0.2, 0.0, 0.0), |c| {
        if c.far {
            return;
        }
        c.matte(wood()).cuboid(v(0.0, 0.8, 0.0), v(2.2, 0.1, 0.9));
        c.both(|c| c.cuboid(v(0.95, 0.4, 0.0), v(0.1, 0.8, 0.8)));
        for k in 0..4 {
            c.matte([rgb(0.70, 0.45, 0.20), chalk(), rgb(0.62, 0.20, 0.12), sunflower()][k]);
            c.turned(v(-0.75 + k as f32 * 0.5, 0.85, 0.0), Vec3::Y, &[(0.0, 0.17), (0.12, 0.22), (0.24, 0.0)], 10);
        }
    });
    flag(c, v(-5.2, G, 4.8), 5.0);
    done(finish())
}

/// The Pitchfork: a laser with three tines on a hay cart, which burns down what buzzes.
pub(super) fn pitchfork(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    ground(c, 2.55);
    c.speck = 0.6;
    c.matte(wood());
    for k in 0..5 {
        c.matte(PINE(k)).cuboid(v((k as f32 - 2.0) * 0.52, G + 0.5, -0.1), v(0.49, 0.14, 3.1));
    }
    for (x, z) in [(1.4, 1.0), (1.4, -1.2), (-1.4, 1.0), (-1.4, -1.2)] {
        c.matte(wood() * 0.8).turned(
            v(x - 0.06, G + 0.48, z),
            Vec3::X,
            &[(0.0, 0.36), (0.0, 0.48), (0.12, 0.48), (0.12, 0.36), (0.0, 0.36)],
            16,
        );
        for k in 0..4 {
            let a = k as f32 * PI / 4.0;
            let o = v(0.0, a.sin(), a.cos()) * 0.42;
            c.rod(v(x, G + 0.48, z) - o, v(x, G + 0.48, z) + o, 0.03, 4);
        }
    }
    // Hay round its feet, a battery bank behind.
    for k in 0..7u32 {
        let a = 0.6 + k as f32 * 0.72;
        c.matte(rgb(0.70, 0.55, 0.24) * (0.8 + 0.3 * scatter(k)));
        c.lump(v(a.sin() * 1.75, G + 0.2, a.cos() * 1.9), turn(a, 0.0, 0.0), v(0.9, 0.5, 0.6), 8);
    }
    for x in [-0.55, 0.0, 0.55] {
        c.paint(loam()).cuboid(v(x, G + 0.95, -1.35), v(0.46, 0.75, 0.55));
        c.glow().cuboid(v(x, G + 1.35, -1.35), v(0.26, 0.06, 0.3));
    }
    let ring = v(0.0, G + 0.6, 0.05);
    c.paint(olive()).turned(ring, Vec3::Y, &[(0.0, 0.85), (0.25, 0.78), (0.3, 0.45)], 20);
    c.moving(Motion::Turret(ring));
    c.bevel = 0.05;
    c.paint(sage());
    c.both(|c| c.slab(0.42, 0.6, &[(-0.6, 1.1), (0.6, 1.1), (0.35, 2.35), (-0.35, 2.35)]));
    c.team();
    c.both(|c| c.cuboid(v(0.63, 1.85, 0.05), v(0.05, 0.7, 0.55)));
    let trunnion = v(0.0, 2.15, 0.05);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.bevel = 0.04;
    c.paint(olive()).cuboid(v(0.0, 2.15, -0.1), v(0.78, 0.62, 1.5));
    c.set(v(0.0, 2.47, -0.2), FLAT, |c| {
        c.paint(chalk());
        orc(c, 0.72, loam() * 0.6);
    });
    c.matte(wood()).turned(v(0.0, 2.15, 0.6), Vec3::Z, &[(0.0, 0.14), (0.9, 0.12)], 10);
    c.metal(tape());
    c.cuboid(v(0.0, 2.15, 1.55), v(1.35, 0.17, 0.2));
    for x in [-0.6, 0.0, 0.6] {
        c.metal(tape()).turned(v(x, 2.15, 1.55), Vec3::Z, &[(0.0, 0.1), (1.35, 0.075)], 10);
        c.glow().turned(v(x, 2.15, 2.85), Vec3::Z, &[(0.0, 0.09), (0.2, 0.06), (0.34, 0.0)], 9);
        c.muzzle(v(x, 2.15, 3.19));
        c.paint(sunflower()).turned(v(x, 2.15, 2.1), Vec3::Z, &[(0.0, 0.12), (0.1, 0.12)], 10);
    }
    done(finish())
}

/// The Eavesdropper: ears on a pole.
pub(super) fn eavesdropper(c: &mut Clay) -> Finish {
    c.speck = 0.45;
    ground(c, 1.7);
    c.speck = 0.45;
    c.matte(wood()).turned(v(0.0, G, 0.0), Vec3::Y, &[(0.0, 0.2), (4.1, 0.13)], 9);
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0 + 0.5;
        let foot = v(a.sin() * 1.35, G, a.cos() * 1.35);
        c.matte(loam()).rod(foot, v(0.0, 3.1, 0.0), 0.02, 4);
        c.matte(wood()).rod(foot - Vec3::Y * 0.05, foot + Vec3::Y * 0.25, 0.06, 5);
    }
    c.paint(olive()).cuboid(v(0.0, G + 0.95, 0.28), v(0.56, 0.75, 0.3));
    c.glow().cuboid(v(0.0, G + 1.1, 0.44), v(0.36, 0.2, 0.03));
    c.matte(rgb(0.06, 0.06, 0.06)).wire(&[v(0.1, G + 1.3, 0.25), v(0.2, 2.6, 0.14), v(0.1, 3.9, 0.1)], 0.03, 5);
    c.set(v(0.85, G, 0.75), turn(0.4, 0.0, 0.0), |c| {
        if c.far {
            return;
        }
        c.matte(wood()).cuboid(v(0.0, 0.32, 0.0), v(0.55, 0.06, 0.5));
        c.both(|c| c.cuboid(v(0.22, 0.15, 0.0), v(0.05, 0.3, 0.45)));
        // A cup of tea for whoever is listening.
        c.matte(chalk()).turned(v(0.0, 0.35, 0.0), Vec3::Y, &[(0.0, 0.07), (0.14, 0.1), (0.14, 0.07)], 9);
    });
    // The horns, going round.
    let hub = v(0.0, 4.35, 0.0);
    c.spinning(v(0.0, 0.0, 0.0), 0.45);
    c.paint(sunflower()).turned(hub - Vec3::Y * 0.3, Vec3::Y, &[(0.0, 0.2), (0.6, 0.2), (0.75, 0.08)], 12);
    for k in 0..4 {
        let a = k as f32 * PI / 2.0;
        let dir = v(a.sin(), 0.22, a.cos()).normalize();
        c.paint(if k % 2 == 0 { chalk() } else { sage() });
        c.turned(
            hub + dir * 0.15,
            dir,
            &[
                (0.0, 0.07),
                (0.45, 0.11),
                (0.8, 0.2),
                (1.05, 0.38),
                (1.15, 0.58),
                (1.17, 0.58),
                (1.08, 0.36),
                (0.8, 0.16),
                (0.6, 0.0),
            ],
            if c.far { 10 } else { 18 },
        );
    }
    // And two real ones above, in the owner's colour.
    c.both(|c| {
        c.team();
        c.set(hub + v(0.3, 0.85, 0.0), turn(0.0, 0.0, -0.25), |c| {
            c.lump(v(0.16, 0.0, 0.0), FLAT, v(0.52, 0.82, 0.2), 12);
            c.matte(rgb(0.72, 0.48, 0.36)).lump(v(0.15, 0.0, 0.07), FLAT, v(0.34, 0.58, 0.12), 10);
        });
    });
    c.paint(olive()).turned(hub + Vec3::Y * 0.4, Vec3::Y, &[(0.0, 0.1), (0.55, 0.28), (0.9, 0.2), (1.0, 0.0)], 12);
    c.moving(Motion::Still);
    done(finish())
}

/// The ground of the superweapon and its eight on their rails, four to a bank.
fn battery(c: &mut Clay) {
    ground(c, 8.7);
    c.speck = 0.8;
    // The rails, four to a bank, pointing up and out over the front.
    for (bank, x) in [(0, -4.4), (1, 4.4)] {
        c.stuff(Slot::Concrete, Vec3::splat(0.85), 0.2).tapered(
            G - 0.02,
            [x - 3.2, x + 3.2, -7.0, -0.2],
            G + 0.22,
            [x - 3.1, x + 3.1, -6.9, -0.3],
        );
        for k in 0..4 {
            let at = v(x + (k as f32 - 1.5) * 1.58, G + 1.0, -6.4);
            c.set(at, turn(0.0, -0.52, 0.0), |c| {
                c.paint(olive()).cuboid(v(0.0, 0.0, 3.0), v(0.3, 0.2, 6.6));
                c.paint(sunflower());
                for z in [0.4, 2.8, 5.6] {
                    c.cuboid(v(0.0, 0.14, z), v(0.46, 0.12, 0.2));
                }
                chick(c, v(0.0, 0.58, 0.2 + 0.15 * scatter(bank * 4 + k as u32)), 5.6);
            });
            c.paint(loam());
            for s in [-0.45, 0.45] {
                c.rod(v(at.x + s, G + 0.2, -1.4), v(at.x + s * 0.25, G + 3.45, -2.1), 0.08, 6);
            }
            c.rod(v(at.x, G + 0.2, -4.2), v(at.x, G + 2.0, -4.6), 0.08, 6);
        }
    }
}

/// The Flamingo Pond, home of the Flamboyance: eight pink missiles on their rails round a pond with
/// the plastic kind in it.
pub(super) fn pond(c: &mut Clay) -> Finish {
    battery(c);
    // The pond: banks, water, reeds, visitors.
    let rim_: Vec<_> = (0..18)
        .map(|k| {
            let a = k as f32 * TAU / 18.0;
            let r = 1.0 + 0.12 * (3.0 * a).sin();
            (a.sin() * 4.6 * r - 0.8, a.cos() * 2.4 * r + 4.4)
        })
        .collect();
    c.matte(rgb(0.27, 0.31, 0.14)).plan(
        G - 0.05,
        G + 0.14,
        0.12,
        &rim_.iter().map(|&(x, z)| ((x + 0.8) * 1.12 - 0.8, (z - 4.4) * 1.16 + 4.4)).collect::<Vec<_>>(),
    );
    c.stuff(Slot::Glass, rgb(0.10, 0.22, 0.25), 0.0).plan(G, G + 0.17, 0.0, &rim_);
    let y = G + 0.15;
    for (x, z, yaw, h) in [
        (-2.9, 4.0, 0.7, 1.9),
        (-1.3, 5.2, -0.9, 1.6),
        (0.6, 3.9, 2.4, 2.0),
        (2.0, 4.9, -0.3, 1.7),
        (-4.2, 5.2, 1.8, 1.5),
    ] {
        lawn_bird(c, v(x, y, z), yaw, h);
    }
    for k in 0..if c.far { 0 } else { 16u32 } {
        let a = 1.7 + k as f32 * 0.13;
        let p = v(a.sin() * 4.7 - 0.8, G + 0.1, a.cos() * 2.5 + 4.4);
        c.matte(rgb(0.30, 0.38, 0.16)).rod(p, p + v(0.15 * scatter(k), 0.9 + 0.6 * scatter(k + 4), 0.1), 0.025, 4);
        if k % 3 == 0 {
            c.matte(rgb(0.30, 0.18, 0.09)).rod(p + v(0.08, 0.85, 0.05), p + v(0.1, 1.2, 0.07), 0.055, 6);
        }
    }
    // The keeper's hut, the emblem on its flat roof, a red telephone.
    let hut = [4.8, 7.6, 2.6, 6.0];
    c.bevel = 0.05;
    c.paint(rgb(0.62, 0.55, 0.42)).tapered(G, hut, 2.8, hut);
    c.paint(olive()).tapered(2.75, grown(hut, 0.3), 2.98, grown(hut, 0.25));
    c.bevel = 0.03;
    wall(c, hut, 0, |c, _| {
        door(c, -0.5, sunflower());
    });
    wall(c, hut, 3, |c, _| panes(c, -1.0, 1.0, 1.7, 0.85, 3, 9));
    c.set(v(6.2, 3.02, 4.3), FLAT, |c| plate(c, 2.3));
    c.matte(rgb(0.68, 0.08, 0.05)).cuboid(v(4.3, G + 0.95, 6.6), v(0.42, 0.4, 0.4));
    c.matte(wood()).rod(v(4.3, G, 6.6), v(4.3, G + 0.8, 6.6), 0.07, 6);
    c.set(v(-7.6, G, 0.9), turn(PI / 2.0, 0.0, 0.0), |c| bags(c, Vec3::ZERO, 6, 33));
    barrel(c, -6.9, 6.9, sunflower());
    barrel(c, -6.1, 7.2, olive());
    lattice(c, v(0.0, G, -7.6), 0.9, 0.45, 6.4, 5);
    c.glow().turned(v(0.0, G + 6.4, -7.6), Vec3::Y, &[(0.0, 0.22), (0.3, 0.22), (0.4, 0.1)], 10);
    flag(c, v(-7.9, G, 3.2), 6.4);
    done(finish())
}

/// The Paddling Pool: the same eight round three rings of inflated plastic, out of the garden section.
pub(super) fn paddling_pool(c: &mut Clay) -> Finish {
    battery(c);
    let (at, r) = (v(-1.2, G, 4.4), 2.75);
    let speck = std::mem::replace(&mut c.speck, 0.15);
    for (k, tint) in [rgb(0.10, 0.30, 0.55), chalk(), sunflower()].into_iter().enumerate() {
        let (y, tube) = (0.25 + k as f32 * 0.4, 0.27);
        let ring: Vec<_> = (0..=12)
            .map(|j| {
                let a = j as f32 / 12.0 * TAU;
                (y + a.sin() * tube, r + a.cos() * tube)
            })
            .collect();
        c.paint(tint).turned(at, Vec3::Y, &ring, 34);
    }
    c.speck = speck;
    c.stuff(Slot::Glass, rgb(0.10, 0.34, 0.42), 0.0).turned(at, Vec3::Y, &[(0.0, r), (0.82, r), (0.82, 0.0)], 34);
    let y = G + 0.7;
    for (x, z, yaw, h) in [(-2.4, 4.0, 0.7, 1.9), (-0.2, 5.0, -0.9, 1.7), (-1.4, 3.1, 2.4, 1.5)] {
        lawn_bird(c, v(x, y, z), yaw, h);
    }
    // A ball in the owner's colour, and one that got away.
    c.team().lump(v(0.3, G + 1.05, 3.6), FLAT, Vec3::splat(0.75), 14);
    c.matte(sunflower()).lump(v(2.6, G + 0.3, 6.9), FLAT, Vec3::splat(0.6), 12);
    // Who is in charge: a parasol, a deck chair, the red telephone, the pump.
    let mast = v(5.4, G, 4.6);
    c.matte(wood()).rod(mast, mast + v(0.15, 3.4, 0.0), 0.07, 7);
    for k in 0..8 {
        let (a, b) = (k as f32 * TAU / 8.0, (k + 1) as f32 * TAU / 8.0);
        let rim = |a: f32| mast + v(0.12 + a.sin() * 2.1, 2.75, a.cos() * 2.1);
        if k % 2 == 0 {
            c.team()
        } else {
            c.matte(chalk())
        };
        let top = mast + v(0.15, 3.5, 0.0);
        c.sheet((2, 3), 0.04, |u, t| top.lerp(rim(a).lerp(rim(b), u), t) + Vec3::Y * 0.22 * (t * PI).sin());
    }
    c.set(v(5.2, G, 4.9), turn(-0.5, 0.0, 0.0), |c| {
        c.matte(wood());
        c.both(|c| {
            c.rod(v(0.45, 0.05, 0.9), v(0.45, 1.5, -0.7), 0.045, 5);
            c.rod(v(0.45, 0.05, -0.7), v(0.45, 0.75, 0.9), 0.045, 5);
        });
        c.matte(sunflower())
            .sheet((3, 6), 0.03, |u, t| v((u - 0.5) * 0.84, 0.72 + 0.76 * t - 0.34 * (t * PI).sin(), 0.86 - 1.52 * t));
    });
    c.matte(wood()).cuboid(v(6.6, G + 0.35, 5.4), v(0.6, 0.7, 0.6));
    c.matte(rgb(0.68, 0.08, 0.05)).cuboid(v(6.6, G + 0.86, 5.4), v(0.42, 0.3, 0.4));
    let foot = v(2.9, G, 5.3);
    c.matte(rgb(0.10, 0.10, 0.10)).cuboid(foot + Vec3::Y * 0.12, v(0.5, 0.2, 0.7));
    c.matte(rgb(0.68, 0.08, 0.05)).cuboid(foot + Vec3::Y * 0.3, v(0.4, 0.14, 0.55));
    c.matte(rgb(0.12, 0.12, 0.12)).wire(
        &[foot + v(-0.2, 0.1, 0.0), foot + v(-0.6, 0.06, 0.3), v(1.6, G + 0.3, 5.0)],
        0.05,
        5,
    );
    c.set(v(-7.6, G, 0.9), turn(PI / 2.0, 0.0, 0.0), |c| bags(c, Vec3::ZERO, 6, 33));
    lattice(c, v(0.0, G, -7.6), 0.9, 0.45, 6.4, 5);
    c.glow().turned(v(0.0, G + 6.4, -7.6), Vec3::Y, &[(0.0, 0.22), (0.3, 0.22), (0.4, 0.1)], 10);
    c.set(v(6.2, G + 0.03, 1.3), FLAT, |c| plate(c, 2.0));
    flag(c, v(-7.9, G, 3.2), 6.4);
    done(finish())
}

/// The Garden Gnome: nobody asks a gnome why it is there. What it holds isn't a fishing rod.
pub(super) fn garden_gnome(c: &mut Clay) -> Finish {
    c.speck = 0.45;
    ground(c, 1.7);
    c.speck = 0.2;
    let (tunic, cheek) = (rgb(0.13, 0.27, 0.48), rgb(0.80, 0.52, 0.38));
    // A tuft of grass and two toadstools to stand among.
    for (x, z, h) in [(1.1, 0.7, 0.55), (-1.15, 0.5, 0.4)] {
        c.matte(chalk()).turned(v(x, G, z), Vec3::Y, &[(0.0, 0.1), (h, 0.07)], 9);
        c.matte(rgb(0.66, 0.09, 0.05)).turned(
            v(x, G + h, z),
            Vec3::Y,
            &[(-0.04, 0.0), (-0.05, 0.27), (0.06, 0.26), (0.18, 0.14), (0.22, 0.0)],
            12,
        );
    }
    c.paint(loam());
    c.both(|c| {
        c.lump(v(0.32, G + 0.17, 0.2), FLAT, v(0.44, 0.36, 0.78), 10);
        c.turned(v(0.3, G + 0.2, 0.05), Vec3::Y, &[(0.0, 0.2), (0.5, 0.24)], 10);
    });
    c.paint(tunic).turned(
        v(0.0, G + 0.55, 0.0),
        Vec3::Y,
        &[(0.0, 0.0), (0.0, 0.7), (0.3, 0.76), (0.8, 0.7), (1.2, 0.52), (1.45, 0.3), (1.5, 0.0)],
        20,
    );
    c.paint(rgb(0.08, 0.07, 0.06)).turned(
        v(0.0, G + 0.95, 0.0),
        Vec3::Y,
        &[(0.0, 0.75), (0.0, 0.78), (0.18, 0.78), (0.18, 0.74)],
        20,
    );
    c.paint(sunflower()).cuboid(v(0.0, G + 1.04, 0.77), v(0.3, 0.24, 0.06));
    // The head, its beard to the belt, a nose that has been out in all weathers.
    let head = G + 2.3;
    c.paint(cheek).lump(v(0.0, head, 0.05), FLAT, v(0.95, 0.85, 0.88), 14);
    c.paint(rgb(0.78, 0.36, 0.26)).lump(v(0.0, head + 0.02, 0.52), FLAT, v(0.26, 0.24, 0.24), 9);
    c.paint(chalk());
    c.sheet((12, 7), 0.12, |u, t| {
        let a = (u - 0.5) * 2.5;
        let w = (1.0 - t * t) * 0.46 + 0.05;
        v(a.sin() * w, head - 0.05 - 1.1 * t - 0.1 * a.cos(), 0.22 + a.cos() * (0.3 + 0.24 * (t * PI).sin()))
    });
    c.both(|c| {
        c.lump(v(0.13, head - 0.13, 0.52), turn(0.0, 0.0, 0.35), v(0.3, 0.13, 0.16), 8);
        c.lump(v(0.17, head + 0.24, 0.42), turn(0.0, 0.0, 0.3), v(0.22, 0.07, 0.1), 7);
    });
    c.paint(rgb(0.05, 0.05, 0.05));
    c.both(|c| c.lump(v(0.17, head + 0.13, 0.44), FLAT, v(0.09, 0.11, 0.07), 7));
    // The hat, bent at the tip, a lamp in it.
    c.team();
    let ring = |y: f32, z: f32, r: f32| (v(0.0, head + y, z), Vec3::X * r, Vec3::Z * r);
    let hat = [
        ring(0.2, 0.0, 0.46),
        ring(0.24, 0.0, 0.55),
        ring(0.42, 0.0, 0.5),
        ring(0.95, -0.05, 0.3),
        ring(1.4, -0.14, 0.14),
        ring(1.65, -0.26, 0.06),
        ring(1.7, -0.3, 0.0),
    ];
    c.skin(&hat, 20, 2.0, |_, _| 1.0);
    c.glow().lump(v(0.0, head + 1.7, -0.32), FLAT, Vec3::splat(0.14), 8);
    // One hand cups an ear trumpet, the other has the rod: an aerial, its line a cable, its float a microphone.
    c.paint(tunic * 1.1);
    c.rod(v(-0.5, head - 0.55, 0.05), v(-0.98, head - 0.4, 0.2), 0.17, 9);
    c.rod(v(-0.98, head - 0.4, 0.2), v(-0.76, head - 0.02, 0.22), 0.15, 9);
    c.rod(v(0.5, head - 0.55, 0.05), v(0.95, head - 0.95, 0.4), 0.17, 9);
    c.paint(cheek);
    c.lump(v(-0.74, head + 0.06, 0.22), FLAT, Vec3::splat(0.28), 8);
    c.lump(v(0.97, head - 0.98, 0.46), FLAT, Vec3::splat(0.3), 8);
    c.metal(rgb(0.70, 0.52, 0.22)).turned(
        v(-0.55, head + 0.08, 0.12),
        v(-1.0, 0.25, 0.35),
        &[(0.0, 0.05), (0.35, 0.09), (0.65, 0.2), (0.85, 0.42), (0.87, 0.42), (0.68, 0.17), (0.5, 0.0)],
        16,
    );
    let tip = v(1.25, G + 4.6, 1.35);
    c.metal(rgb(0.45, 0.46, 0.46)).rod(v(0.95, G + 0.7, 0.3), tip, 0.045, 6);
    for t in [0.45, 0.62, 0.79] {
        let p = v(0.95, G + 0.7, 0.3).lerp(tip, t);
        let l = 0.62 - 0.45 * t;
        c.rod(p - Vec3::X * l, p + Vec3::X * l, 0.025, 5);
    }
    c.matte(rgb(0.06, 0.06, 0.06)).wire(&[tip, tip + v(0.0, -1.2, 0.12), tip + v(0.0, -2.6, 0.1)], 0.02, 4);
    c.paint(rgb(0.10, 0.10, 0.10)).lump(tip + v(0.0, -2.7, 0.1), FLAT, v(0.2, 0.32, 0.2), 9);
    done(finish())
}
