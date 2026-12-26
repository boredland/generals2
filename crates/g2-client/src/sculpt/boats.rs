//! What goes by water, its waterline at height 0: the AntiOrcCoalition's fleet out of the bathroom, the
//! ramp it is launched from, and the flagship it is meant for.

use super::aoc::*;
use super::aoc_buildings::{logs, on_roof, shed};
use super::gla_buildings::{ground, wood};
use super::kit::*;
use super::tanks::{turn, v};
use super::yard::*;
use super::*;

fn enamel() -> Vec3 {
    rgb(0.84, 0.84, 0.80)
}
fn brass() -> Vec3 {
    rgb(0.72, 0.52, 0.20)
}
fn yellow() -> Vec3 {
    rgb(0.93, 0.68, 0.05)
}
fn beak() -> Vec3 {
    rgb(0.88, 0.34, 0.05)
}

/// The tub itself, afloat: a roll-top rim, enamel inside, `skin` outside, `s` the size.
fn tub(c: &mut Clay, s: f32, skin: Vec3) {
    let ring = |y: f32, z: f32, w: f32, l: f32| (v(0.0, y, z) * s, Vec3::X * w * s, Vec3::Z * l * s);
    let sides = if c.far { 14 } else { 30 };
    c.paint(skin);
    let outside = [
        ring(-0.40, 0.1, 0.0, 0.0),
        ring(-0.38, 0.1, 0.62, 1.9),
        ring(-0.1, 0.06, 0.88, 2.3),
        ring(0.5, 0.0, 1.02, 2.56),
        ring(1.04, 0.0, 1.07, 2.68),
        ring(0.5, 0.05, 0.86, 2.35),
        ring(0.32, 0.05, 0.0, 0.0),
    ];
    c.skin(&outside, sides, 2.6, |_, _| 1.0);
    c.paint(enamel());
    let inside = [
        ring(0.36, 0.05, 0.0, 0.0),
        ring(0.5, 0.05, 0.9, 2.38),
        ring(1.04, 0.0, 1.06, 2.66),
        ring(1.05, 0.0, 1.15, 2.78),
        ring(1.13, 0.0, 1.19, 2.82),
        ring(1.21, 0.0, 1.13, 2.76),
        ring(1.2, 0.0, 1.0, 2.6),
        ring(1.1, 0.0, 0.93, 2.5),
        ring(0.55, 0.05, 0.84, 2.3),
        ring(0.42, 0.06, 0.6, 1.9),
        ring(0.40, 0.06, 0.0, 0.0),
    ];
    c.skin(&inside, sides, 2.6, |_, _| 1.0);
}

/// A rubber duck sitting at `at`, `s` times as long as the AOC's.
fn toy(c: &mut Clay, at: Vec3, yaw: f32, s: f32) {
    let t = Affine3A::from_scale_rotation_translation(Vec3::splat(s), turn(yaw, 0.0, 0.0), at);
    c.within(t, |c| {
        c.matte(yellow());
        c.lump(v(0.0, 0.42, -0.1), FLAT, v(1.8, 1.25, 2.9), 12);
        c.lump(v(0.0, 1.55, 0.75), FLAT, v(1.15, 1.1, 1.2), 12);
        c.matte(beak()).lump(v(0.0, 1.45, 1.4), FLAT, v(0.62, 0.22, 0.6), 8);
        c.matte(rgb(0.03, 0.03, 0.03));
        c.both(|c| c.lump(v(0.38, 1.75, 1.15), FLAT, v(0.2, 0.24, 0.2), 7));
    });
}

/// An outboard motor on the stern at `at`, its cowl in `tint`.
fn outboard(c: &mut Clay, at: Vec3, tint: Vec3) {
    c.set(at, turn(0.0, 0.08, 0.0), |c| {
        c.bevel = 0.07;
        c.paint(tint).slab(-0.23, 0.23, &[(-0.62, 0.1), (0.1, 0.05), (0.14, 0.42), (-0.06, 0.62), (-0.52, 0.55)]);
        c.bevel = 0.02;
        c.paint(chalk()).cuboid(v(0.0, 0.3, -0.27), v(0.475, 0.07, 0.5));
        c.paint(loam()).slab(-0.09, 0.09, &[(-0.38, -1.05), (-0.1, -1.05), (-0.02, 0.08), (-0.4, 0.08)]);
        c.cuboid(v(0.0, -0.1, 0.1), v(0.4, 0.42, 0.14));
        c.matte(rgb(0.08, 0.08, 0.08)).rod(v(0.0, 0.3, 0.1), v(0.12, 0.42, 0.72), 0.05, 6);
        c.prop(v(0.0, -0.95, -0.42), 14.0, |c| {
            c.metal(brass());
            for k in 0..3 {
                c.set(v(0.0, -0.95, -0.42), Quat::from_rotation_z(k as f32 * TAU / 3.0), |c| {
                    c.cuboid(v(0.0, 0.14, 0.0), v(0.12, 0.24, 0.03));
                });
            }
        });
    });
}

/// The Bathtub: a gun, two missiles and nobody in the bath; it comes when called.
pub(super) fn bathtub(c: &mut Clay) -> Finish {
    c.speck = 0.35;
    c.bevel = 0.03;
    tub(c, 1.0, olive());
    // What keeps it up: pool noodles, taped on; its own feet were in the way of nothing.
    c.both(|c| {
        c.matte(sunflower());
        c.wire(&[v(0.86, 0.12, 2.0), v(1.12, 0.12, 1.2), v(1.14, 0.12, -1.3), v(0.92, 0.12, -2.1)], 0.13, 9);
        for z in [1.15, 0.0, -1.2] {
            wound(c, v(1.13, 0.12, z), Vec3::Z, 0.135, 0.2);
        }
        for z in [1.62, -1.72] {
            c.metal(brass());
            c.wire(&[v(0.92, 0.72, z), v(1.12, 0.5, z), v(1.08, 0.3, z)], 0.075, 7);
            c.lump(v(1.1, 0.27, z), FLAT, v(0.22, 0.16, 0.3), 8);
        }
        // Its number, in tape and paint.
        c.set(v(1.055, 0.62, -0.7), turn(PI / 2.0, 0.0, 0.0) * turn(0.0, PI / 2.0, 0.0), |c| {
            c.matte(chalk());
            c.stencil("8", 0.42);
        });
        c.team().set(v(1.03, 0.68, 0.55), turn(0.0, 0.0, 0.07), |c| c.cuboid(Vec3::ZERO, v(0.06, 0.32, 1.1)));
    });
    // The taps in front, hot and cold, and the chain with the plug, which matters.
    c.metal(brass());
    c.wire(
        &[v(0.0, 1.2, 2.62), v(0.0, 1.72, 2.6), v(0.0, 1.86, 2.4), v(0.0, 1.76, 2.18), v(0.0, 1.62, 2.16)],
        0.075,
        9,
    );
    c.rod(v(-0.42, 1.38, 2.6), v(0.42, 1.38, 2.6), 0.055, 7);
    for (x, tint) in [(-0.42, rgb(0.62, 0.10, 0.07)), (0.42, rgb(0.16, 0.34, 0.55))] {
        c.metal(brass()).rod(v(x, 1.22, 2.6), v(x, 1.58, 2.6), 0.06, 7);
        for k in 0..4 {
            let a = k as f32 * PI / 2.0 + 0.4;
            c.rod(v(x, 1.6, 2.6), v(x + a.sin() * 0.17, 1.6, 2.6 + a.cos() * 0.17), 0.035, 5);
        }
        c.paint(tint).turned(v(x, 1.6, 2.6), Vec3::Y, &[(0.0, 0.08), (0.06, 0.06)], 8);
    }
    c.metal(tape()).wire(&[v(0.2, 1.22, 2.45), v(0.5, 0.9, 2.2), v(0.55, 0.55, 1.9)], 0.02, 4);
    c.matte(rgb(0.08, 0.08, 0.08)).turned(v(0.55, 0.45, 1.9), Vec3::Y, &[(0.0, 0.12), (0.12, 0.15)], 9);
    // A crate where the driver would sit: batteries, a dish, the emblem on its lid.
    c.paint(loam()).cuboid(v(0.0, 0.85, -0.75), v(1.35, 0.85, 1.0));
    c.set(v(0.0, 1.31, -0.75), FLAT, |c| plate(c, 0.92));
    c.matte(rgb(0.45, 0.05, 0.04)).wire(&[v(0.5, 1.2, -1.2), v(0.62, 0.95, -1.7), v(0.4, 1.35, -2.3)], 0.035, 5);
    c.paint(chalk()).turned(v(-0.5, 1.28, -1.5), Vec3::Y, &[(0.0, 0.05), (0.3, 0.05), (0.32, 0.26), (0.42, 0.24)], 14);
    // The shower, for an aerial, and half a curtain round the stern.
    c.metal(brass());
    c.wire(
        &[v(0.75, 1.15, -1.9), v(0.75, 2.75, -1.9), v(0.55, 2.98, -1.75), v(0.15, 3.0, -1.4), v(0.0, 2.88, -1.3)],
        0.05,
        7,
    );
    c.turned(v(0.0, 2.72, -1.24), v(0.0, 1.0, -0.35), &[(0.0, 0.27), (0.05, 0.27), (0.16, 0.06)], 14);
    let rail = |a: f32| v(a.sin() * 0.95, 2.3, -1.55 - a.cos() * 0.85);
    let arc: Vec<_> = (0..=10).map(|k| rail(k as f32 * 0.3 - 1.5)).collect();
    c.wire(&arc, 0.03, 5);
    c.team();
    c.sheet((if c.far { 6 } else { 22 }, 3), 0.035, |u, t| {
        let p = rail(-1.5 + 1.55 * u);
        let fold = 0.05 * (u * 38.0).sin() * (0.4 + t);
        p + v(fold, -1.02 * t, fold)
    });
    c.both(|c| outboard(c, v(0.45, 1.05, -2.72), sunflower()));
    toy(c, v(-0.98, 1.19, 1.35), -0.6, 0.17);
    c.matte(rgb(0.84, 0.50, 0.56)).cuboid(v(0.98, 1.24, 1.2), v(0.2, 0.1, 0.32));

    // The gun stands on the bath rack.
    c.matte(wood());
    for z in [0.35, 0.62, 0.89, 1.16] {
        c.cuboid(v(0.0, 1.27, z), v(2.3, 0.07, 0.22));
    }
    let ring = v(0.0, 1.32, 0.75);
    c.paint(loam()).turned(ring - Vec3::Y * 0.03, Vec3::Y, &[(0.0, 0.46), (0.12, 0.44)], 18);
    c.moving(Motion::Turret(ring));
    c.paint(sage()).turned(ring + Vec3::Y * 0.09, Vec3::Y, &[(0.0, 0.4), (0.12, 0.38), (0.2, 0.2), (0.5, 0.16)], 16);
    c.paint(olive());
    c.both(|c| {
        c.set(v(0.24, 1.98, 0.98), turn(0.35, -0.12, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.4, 0.55, 0.05)));
        // Two missiles in a towel rail.
        c.metal(brass()).wire(&[v(0.1, 1.7, 0.6), v(0.62, 1.72, 0.6), v(0.62, 1.9, 0.6)], 0.04, 6);
        c.paint(olive() * 0.8).cuboid(v(0.66, 1.95, 0.6), v(0.12, 0.1, 1.0));
        missile(c, v(0.66, 2.1, -0.1), Vec3::Z, 1.45, 0.085, chalk(), beak());
        c.tube(v(0.66, 2.1, 1.35));
        c.paint(olive());
    });
    c.paint(sunflower() * 0.9).cuboid(v(-0.3, 1.78, 0.62), v(0.24, 0.3, 0.42));
    glass(c).turned(v(0.27, 1.96, 0.78), Vec3::Z, &[(0.0, 0.075), (0.14, 0.09), (0.15, 0.0)], 10);

    let trunnion = v(0.0, 1.92, 0.7);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    gunmetal(c);
    c.cuboid(v(0.0, 1.92, 0.68), v(0.18, 0.22, 0.85));
    c.turned(
        v(0.0, 1.94, 1.08),
        Vec3::Z,
        &[(0.0, 0.08), (0.5, 0.08), (0.52, 0.045), (1.05, 0.04), (1.06, 0.07), (1.24, 0.07), (1.24, 0.03)],
        10,
    );
    c.muzzle(v(0.0, 1.94, 2.32));
    Finish { dusty: 0.12, dust_height: 0.4, ..finish() }
}

/// The Rubber Duck: as large as a van, with the horns of a sea mine round its chest and no wish to talk.
pub(super) fn duck(c: &mut Clay) -> Finish {
    c.speck = 0.2;
    c.bevel = 0.03;
    let sides = if c.far { 12 } else { 26 };
    let ring = |y: f32, z: f32, w: f32, l: f32| (v(0.0, y, z), Vec3::X * w, Vec3::Z * l);
    // The body: a boat of its own, the tail cocked up.
    c.stuff(Slot::Paint, yellow(), 0.15);
    let body = [
        ring(-0.42, 0.05, 0.0, 0.0),
        ring(-0.38, 0.05, 0.5, 0.95),
        ring(-0.1, 0.03, 0.82, 1.42),
        ring(0.32, 0.0, 0.95, 1.62),
        ring(0.72, -0.06, 0.88, 1.6),
        ring(1.0, -0.1, 0.62, 1.35),
        ring(1.12, 0.15, 0.4, 0.8),
        ring(1.2, 0.42, 0.0, 0.0),
    ];
    c.skin(&body, sides, 2.1, |_, _| 1.0);
    let at = |y: f32, z: f32, w: f32, l: f32| (v(0.0, y, z), Vec3::X * w, v(0.0, l * 0.8, l * 0.6));
    c.skin(
        &[at(0.62, -1.1, 0.0, 0.0), at(0.7, -1.2, 0.5, 0.3), at(0.98, -1.55, 0.3, 0.18), at(1.2, -1.78, 0.0, 0.0)],
        sides / 2,
        2.0,
        |_, _| 1.0,
    );
    // Folded wings, moulded on.
    c.both(|c| {
        c.lump(v(0.84, 0.62, -0.28), turn(0.12, 0.18, -0.2), v(0.34, 0.72, 1.75), 12);
        c.lump(v(0.86, 0.86, -0.95), turn(0.1, 0.5, -0.2), v(0.2, 0.36, 0.7), 9);
    });
    // The head: cheeks, a beak that smiles, eyes like saucers. One of them is a camera.
    let head = v(0.0, 1.72, 0.72);
    c.lump(head, FLAT, v(1.28, 1.2, 1.28), if c.far { 10 } else { 20 });
    c.lump(head + v(0.0, 0.58, -0.12), turn(0.0, -0.7, 0.0), v(0.16, 0.34, 0.16), 7);
    c.paint(beak());
    c.lump(head + v(0.0, -0.02, 0.72), turn(0.0, -0.2, 0.0), v(0.74, 0.17, 0.72), 12);
    c.lump(head + v(0.0, -0.2, 0.62), turn(0.0, 0.08, 0.0), v(0.58, 0.14, 0.56), 12);
    c.both(|c| {
        c.set(head + v(0.36, 0.22, 0.47), Quat::from_rotation_arc(Vec3::Z, v(0.62, 0.2, 1.0).normalize()), |c| {
            c.matte(chalk()).turned(Vec3::ZERO, Vec3::Z, &[(-0.05, 0.2), (0.03, 0.18), (0.05, 0.12)], 14);
        });
    });
    for s in [-1.0f32, 1.0] {
        let out = v(0.62 * s, 0.2, 1.0).normalize();
        c.set(head + v(0.36 * s, 0.22, 0.47) + out * 0.05, Quat::from_rotation_arc(Vec3::Z, out), |c| {
            if s > 0.0 {
                c.paint(loam()).turned(Vec3::ZERO, Vec3::Z, &[(0.0, 0.13), (0.12, 0.13), (0.12, 0.09)], 12);
                glass(c).turned(Vec3::ZERO, Vec3::Z, &[(0.0, 0.1), (0.1, 0.09), (0.11, 0.0)], 12);
            } else {
                c.matte(rgb(0.03, 0.03, 0.03)).turned(Vec3::ZERO, Vec3::Z, &[(0.0, 0.11), (0.02, 0.1)], 12);
            }
        });
        // A brow: it means it.
        c.set(head + v(0.31 * s, 0.4, 0.5), turn(0.55 * s, 0.35, 0.42 * s), |c| {
            c.matte(loam()).cuboid(Vec3::ZERO, v(0.36, 0.07, 0.07));
        });
    }
    // Its bow tie, in the owner's colour, at the back too, where one looks from.
    c.team();
    c.turned(v(0.0, 1.1, 0.6), v(0.0, 1.0, 0.1), &[(0.0, 0.5), (0.0, 0.62), (0.16, 0.6), (0.16, 0.48), (0.0, 0.5)], 22);
    c.both(|c| {
        c.loft(
            &[v(0.0, 1.13, 1.2), v(0.0, 1.27, 1.2), v(0.0, 1.27, 1.32), v(0.0, 1.13, 1.32)],
            &[v(0.46, 0.98, 1.08), v(0.46, 1.4, 1.08), v(0.46, 1.4, 1.2), v(0.46, 0.98, 1.2)],
        );
    });
    c.lump(v(0.0, 1.2, 1.28), FLAT, v(0.2, 0.22, 0.2), 8);
    // The horns, each in its collar.
    let n = if c.far { 5 } else { 7 };
    for k in 0..n {
        let a = (k as f32 / (n - 1) as f32 - 0.5) * 3.3;
        let out = v(a.sin() * 0.9, 0.22, a.cos()).normalize();
        let from = v(a.sin() * 0.88, 0.36, a.cos() * 1.52);
        c.metal(rgb(0.16, 0.16, 0.16)).turned(from, out, &[(-0.06, 0.15), (0.05, 0.14), (0.06, 0.07), (0.24, 0.06)], 9);
        c.metal(rgb(0.55, 0.09, 0.06)).turned(from + out * 0.22, out, &[(0.0, 0.08), (0.08, 0.075), (0.12, 0.03)], 8);
    }
    // On its back a hatch with the emblem, a valve that says it is a toy, an aerial out of the tail.
    c.set(v(0.0, 1.2, -0.42), turn(0.0, -0.1, 0.0), |c| {
        c.paint(loam()).turned(Vec3::Y * -0.08, Vec3::Y, &[(-0.1, 0.5), (0.08, 0.5), (0.1, 0.46)], 20);
        c.set(Vec3::Y * 0.03, FLAT, |c| {
            c.matte(chalk());
            orc(c, 0.74, loam() * 0.55);
        });
    });
    if !c.far {
        aerial(c, v(0.0, 1.12, -1.62), 1.1);
    }
    c.paint(beak()).turned(v(0.0, 2.05, -1.74), Vec3::Y, &[(0.0, 0.03), (0.16, 0.05), (0.18, 0.0)], 7);
    Finish { dusty: 0.05, dust_height: 0.3, grain: 0.7, ..finish() }
}

/// The Boat Ramp, its slip toward `+Z`: a shed on the shore, rails into the water, and a plumber's stock.
pub(super) fn ramp(c: &mut Clay) -> Finish {
    ground(c, 7.9);
    // The boathouse at the back, open to the slip.
    let hall = [-5.9, 2.5, -7.4, -1.6];
    shed(c, hall, 3.4, 1.7, rgb(0.44, 0.50, 0.50), olive() * 1.1);
    on_roof(c, hall, 3.4, 1.7, 1.0, -4.5, 2.9);
    on_roof(c, hall, 3.4, 1.7, -1.0, -4.5, 2.9);
    wall(c, hall, 0, |c, _| {
        c.matte(rgb(0.045, 0.045, 0.045)).cuboid(v(0.0, 1.75, 0.02), v(4.3, 2.95, 0.1));
        c.paint(sunflower());
        c.both(|c| c.cuboid(v(2.24, 1.8, 0.1), v(0.24, 3.05, 0.24)));
        c.cuboid(v(0.0, 3.4, 0.1), v(4.72, 0.24, 0.24));
        // Its sign: an anchor.
        c.metal(tape());
        c.rod(v(0.0, 3.85, 0.18), v(0.0, 5.0, 0.18), 0.08, 7);
        c.rod(v(-0.35, 4.72, 0.18), v(0.35, 4.72, 0.18), 0.07, 6);
        c.wire(
            &[v(-0.6, 4.2, 0.18), v(-0.36, 3.86, 0.18), v(0.0, 3.76, 0.18), v(0.36, 3.86, 0.18), v(0.6, 4.2, 0.18)],
            0.09,
            7,
        );
    });
    // The slip: sleepers and two rails, down and under.
    let x = -1.7;
    let slope = |z: f32| 0.55 - ((z - 6.6).max(0.0) * 0.3);
    for k in 0..if c.far { 7 } else { 15 } {
        let z = -1.2 + k as f32 / if c.far { 6.0 } else { 14.0 } * 11.4;
        c.matte(PINE(k as u32)).cuboid(v(x, slope(z) - 0.12, z), v(4.1, 0.2, 0.42));
    }
    c.metal(rgb(0.34, 0.26, 0.20));
    for dx in [-1.0, 1.0] {
        c.wire(&[v(x + dx, 0.62, -4.0), v(x + dx, 0.62, 6.6), v(x + dx, slope(10.3) + 0.08, 10.3)], 0.09, 6);
    }
    // One on its cradle, waiting for its gun.
    c.paint(sunflower());
    for z in [0.2, 2.6] {
        c.cuboid(v(x, 0.82, z), v(2.2, 0.22, 0.3));
        for dx in [-0.95, 0.95] {
            c.rod(v(x + dx, 0.8, z), v(x + dx * 1.12, 1.5, z), 0.09, 6);
        }
    }
    c.set(v(x, 1.36, 1.4), FLAT, |c| {
        tub(c, 1.0, olive());
        c.team().cuboid(v(0.0, 0.62, 0.0), v(2.13, 0.2, 1.3));
    });
    // The jetty, on piles, with a lamp at its end.
    logs(c, v(3.9, 0.62, 1.2), v(3.9, 0.62, 9.6), Vec3::X, 2.3, 0.17, 5);
    c.matte(wood() * 0.8);
    for z in [1.8, 5.4, 9.2] {
        for dx in [-1.05, 1.05] {
            let up = if z > 9.0 { 1.7 } else { 1.05 };
            c.rod(v(3.9 + dx, -0.5, z), v(3.9 + dx, up, z), 0.15, 7);
        }
    }
    c.paint(loam()).rod(v(4.95, 1.6, 9.2), v(4.95, 3.3, 9.2), 0.06, 6);
    c.glow().lump(v(4.95, 3.4, 9.2), FLAT, v(0.36, 0.42, 0.36), 9);
    for k in 0..8 {
        let on = |k: usize| {
            let a = k as f32 * TAU / 8.0;
            v(2.72, 1.05 + a.cos() * 0.42, 5.4 + a.sin() * 0.42)
        };
        c.matte(if k % 2 == 0 { rgb(0.80, 0.26, 0.10) } else { chalk() }).rod(on(k), on(k + 1), 0.11, 7);
    }
    // The hoist: a mast and a boom with a hook, that swings over the slip.
    let foot = v(1.5, G, 0.4);
    c.paint(sunflower());
    c.turned(foot, Vec3::Y, &[(0.0, 0.42), (0.2, 0.36), (0.3, 0.17), (4.6, 0.13)], 10);
    c.moving(Motion::Slew { pivot: foot, swing: 0.35, rate: 0.25 });
    c.rod(foot + v(0.0, 3.9, 0.0), foot + v(-2.9, 5.1, 0.7), 0.13, 8);
    c.metal(tape()).rod(foot + v(0.0, 4.6, 0.0), foot + v(-2.9, 5.1, 0.7), 0.03, 4);
    c.rod(foot + v(-2.85, 5.0, 0.68), foot + v(-2.85, 3.2, 0.68), 0.03, 4);
    c.metal(rgb(0.55, 0.09, 0.06)).lump(foot + v(-2.85, 3.1, 0.68), FLAT, v(0.3, 0.42, 0.3), 8);
    c.moving(Motion::Still);
    // The next few, stacked as they came, and a paddling pool of ducks.
    for (k, (at, yaw)) in
        [(v(5.8, 0.7, -5.9), 0.1), (v(5.7, 1.35, -5.8), 0.22), (v(5.85, 2.0, -5.9), 0.02)].into_iter().enumerate()
    {
        c.set(at, turn(yaw, 0.0, 0.0), |c| tub(c, 0.86, [enamel(), sage(), enamel()][k]));
    }
    let pool = v(6.1, G, -0.9);
    for (k, r) in [1.62f32, 1.58, 1.54].into_iter().enumerate() {
        c.matte([rgb(0.16, 0.40, 0.62), chalk(), rgb(0.72, 0.13, 0.09)][k]);
        let y = 0.16 + 0.27 * k as f32;
        let tube: Vec<(f32, f32)> =
            (0..=6).map(|j| j as f32 * TAU / 6.0).map(|a| (a.sin() * 0.16, r + a.cos() * 0.16)).collect();
        c.turned(pool + Vec3::Y * y, Vec3::Y, &tube, 22);
    }
    glass(c).turned(pool + Vec3::Y * 0.1, Vec3::Y, &[(0.0, 1.5), (0.45, 1.5)], 20);
    for (k, (dx, dz)) in [(-0.6, 0.4), (0.5, 0.65), (0.3, -0.6), (-0.65, -0.55)].into_iter().enumerate() {
        toy(c, pool + v(dx, 0.55, dz), k as f32 * 1.7, 0.33);
    }
    // Pipes, taps in a crate, fuel.
    c.metal(brass());
    for k in 0..5 {
        c.rod(
            v(-7.3 + 0.24 * (k % 3) as f32, G + 0.14 + 0.2 * (k / 3) as f32, -6.8),
            v(-7.3 + 0.24 * (k % 3) as f32, G + 0.14 + 0.2 * (k / 3) as f32, -3.2),
            0.11,
            7,
        );
    }
    crate_(c, v(-6.6, G, -0.4), 0.2, 1.2, olive());
    crate_(c, v(-6.9, G, 1.3), -0.3, 1.0, sage());
    for (x, z) in [(-7.3, 3.4), (-6.5, 3.9)] {
        barrel(c, x, z, if z < 3.5 { sunflower() } else { olive() });
    }
    flag(c, v(-7.2, G, 6.4), 6.4);
    done(finish())
}

/// A turret of the flagship's with three guns, looking along the ship from `at`.
fn battery(c: &mut Clay, at: Vec3, back: bool, guns: bool) {
    let yaw = |c: &mut Clay, f: &mut dyn FnMut(&mut Clay)| {
        c.set(at, turn(if back { PI } else { 0.0 }, 0.0, 0.0), |c| f(c));
    };
    c.paint(apa::deep()).turned(at - Vec3::Y * 0.3, Vec3::Y, &[(0.0, 1.62), (0.4, 1.55)], 24);
    // Those astern stay as they are: a turret turns from facing ahead.
    let laid = |m: Motion| if back { Motion::Still } else { m };
    c.moving(laid(Motion::Turret(at)));
    yaw(c, &mut |c| {
        c.bevel = 0.08;
        c.paint(apa::steel());
        c.plan_both(0.1, 1.15, 0.28, &[(0.95, 1.75), (1.62, 0.7), (1.62, -1.25), (1.1, -1.8)]);
        c.bevel = 0.03;
        c.team().cuboid(v(0.0, 1.17, -0.75), v(1.7, 0.06, 0.8));
        c.paint(apa::deep());
        c.both(|c| c.cuboid(v(1.45, 0.75, -0.7), v(0.32, 0.26, 0.5)));
        hatchet(c, v(0.62, 1.15, 0.3));
    });
    for x in [-0.72f32, 0.0, 0.72] {
        c.moving(laid(Motion::Barrel { pivot: at, trunnion: at + v(x, 0.62, 1.2) }));
        yaw(c, &mut |c| {
            gunmetal(c);
            c.turned(
                v(x, 0.62, 1.1),
                Vec3::Z,
                &[(0.0, 0.22), (0.7, 0.2), (0.75, 0.14), (3.0, 0.11), (3.02, 0.15), (3.25, 0.15), (3.25, 0.08)],
                10,
            );
        });
        if guns {
            c.mouth(at + v(x, 0.62, 4.4), Arm::Gun, Mount::About(at));
        }
    }
    c.moving(Motion::Still);
}

fn hatchet(c: &mut Clay, at: Vec3) {
    super::tanks::hatch(c, at, 0.26, apa::deep());
}

/// The Flagship: everything bolted on that would fit, patched and painted over, a washing line on the
/// quarterdeck and its own tug's rope at the bow, just in case.
pub(super) fn flagship(c: &mut Clay) -> Finish {
    c.speck = 0.55;
    c.bevel = 0.06;
    let line = [(0.12_f32, 16.4_f32), (1.55, 12.6), (2.75, 8.2), (3.4, 3.0), (3.5, -6.5), (3.1, -13.0), (2.3, -16.0)];
    let wider = |k: f32, more: f32| line.map(|(x, z)| (x + k * if x > 1.0 { 1.0 } else { 0.4 }, z + more * z.signum()));
    c.paint(rgb(0.42, 0.09, 0.06)).plan_both(-0.5, 0.42, 0.0, &wider(0.0, 0.0));
    c.paint(rgb(0.05, 0.05, 0.05)).plan_both(0.4, 0.62, 0.0, &wider(0.03, 0.02));
    c.paint(apa::steel()).plan_both(0.6, 2.35, -0.22, &wider(0.04, 0.03));
    c.matte(rgb(0.36, 0.28, 0.19)).plan_both(2.3, 2.42, 0.0, &wider(0.02, -0.15));
    // The bow rises, with bulwarks; anchors and their rust.
    c.paint(apa::steel());
    c.plan_both(2.35, 3.15, -0.1, &[(0.2, 16.75), (1.75, 12.7), (2.45, 10.4), (2.35, 10.2)]);
    c.matte(rgb(0.36, 0.28, 0.19)).plan_both(3.1, 3.2, 0.0, &[(0.15, 16.2), (1.6, 12.6), (2.25, 10.45), (2.2, 10.3)]);
    c.both(|c| {
        c.metal(rgb(0.30, 0.17, 0.10));
        c.lump(v(1.75, 1.9, 13.0), turn(0.35, 0.0, 0.0), v(0.3, 0.8, 0.6), 8);
        // Plates that don't match.
        for (z, y, h, l, k) in [
            (5.4f32, 1.5, 0.9, 1.6, 0.8),
            (-1.2, 1.3, 1.0, 1.3, 1.25),
            (-8.6, 1.6, 0.8, 2.0, 0.7),
            (-11.6, 1.2, 0.7, 1.1, 1.3),
        ] {
            let x = if z > 3.0 {
                3.25
            } else if z < -7.0 {
                3.55 - (z + 7.0).abs() * 0.05
            } else {
                3.62
            };
            c.paint(apa::brick() * k).cuboid(v(x, y, z), v(0.12, h, l));
        }
        c.paint(apa::bone());
        c.set(v(2.66, 1.65, 9.35), turn(PI / 2.0 - 0.27, 0.0, 0.0) * turn(0.0, PI / 2.0 - 0.1, 0.0), |c| {
            c.stencil("808", 1.0);
        });
        // The missiles: great slanted tubes along either side, which is where one aims.
        for k in 0..4 {
            let z = 4.0 - 2.1 * k as f32;
            c.paint(apa::steel() * 1.15);
            c.turned(
                v(2.75, 2.75, z - 1.5),
                v(0.0, 0.34, 1.0),
                &[(0.0, 0.44), (2.5, 0.44), (2.52, 0.5), (2.72, 0.5)],
                14,
            );
            c.paint(apa::red()).turned(v(2.75, 3.68, z + 1.07), v(0.0, 0.34, 1.0), &[(0.0, 0.46), (0.1, 0.4)], 14);
            c.paint(apa::deep()).cuboid(v(2.75, 2.75, z), v(0.7, 0.7, 0.35));
        }
        // Boats that have been used before.
        c.matte(beak());
        c.lump(v(2.6, 3.2, -6.4), FLAT, v(0.85, 0.75, 2.1), 12);
        c.paint(apa::deep());
        for z in [-5.8, -7.0] {
            c.wire(&[v(2.0, 2.4, z), v(2.1, 4.0, z), v(2.6, 4.1, z)], 0.07, 6);
        }
    });
    battery(c, v(0.0, 3.5, 11.0), false, false);
    // The forward house: tiers, a bridge all windows, a gilt frame over the door of it.
    c.bevel = 0.07;
    c.paint(apa::bone() * 0.82);
    c.plan_both(2.4, 4.0, 0.08, &[(1.5, 8.6), (2.05, 7.6), (2.05, 0.4), (1.7, 0.0)]);
    c.paint(apa::steel() * 1.1).plan_both(3.95, 5.5, 0.1, &[(1.2, 4.6), (1.9, 3.8), (1.9, 0.9), (1.6, 0.5)]);
    glass(c).plan_both(5.45, 6.1, 0.0, &[(1.05, 4.2), (1.75, 3.5), (1.75, 1.2), (1.5, 0.9)]);
    c.paint(apa::steel()).plan_both(6.05, 6.35, 0.0, &[(1.2, 4.5), (1.95, 3.7), (1.95, 0.9), (1.6, 0.6)]);
    c.both(|c| c.paint(apa::steel()).cuboid(v(2.5, 5.55, 2.8), v(1.3, 0.12, 1.1)));
    c.metal(brass()).set(v(0.0, 4.75, 4.62), turn(0.0, -0.06, 0.0), |c| {
        c.cuboid(Vec3::ZERO, v(1.15, 1.3, 0.1));
        c.matte(apa::red()).cuboid(v(0.0, 0.0, 0.03), v(0.95, 1.1, 0.1));
        c.matte(apa::bone()).lump(v(0.0, 0.18, 0.08), FLAT, v(0.42, 0.5, 0.12), 10);
        c.matte(apa::deep()).lump(v(0.0, -0.36, 0.08), FLAT, v(0.8, 0.5, 0.12), 10);
        c.lump(v(0.0, 0.42, 0.09), FLAT, v(0.62, 0.2, 0.12), 9);
    });
    battery(c, v(0.0, 4.3, 6.7), false, true);
    // The mast, its sweeps, and wires to everywhere.
    lattice(c, v(0.0, 6.3, 1.7), 1.5, 0.6, 5.0, 5);
    c.paint(apa::deep()).cuboid(v(0.0, 9.0, 1.7), v(3.0, 0.14, 0.3));
    c.spinning(v(0.0, 11.6, 1.7), 0.9);
    c.set(v(0.0, 11.75, 1.7), turn(0.0, -0.15, 0.0), |c| {
        c.paint(apa::deep()).cuboid(Vec3::ZERO, v(3.0, 0.95, 0.16));
        c.paint(apa::bone());
        for k in 0..4 {
            c.cuboid(v(0.0, -0.36 + k as f32 * 0.24, 0.1), v(2.9, 0.05, 0.06));
        }
    });
    c.moving(Motion::Still);
    dish(c, v(0.0, 6.35, 3.4), 0.7, apa::bone(), 0.6);
    // The funnel: rusty at the rim, banded in the owner's colour, smoking as a rule.
    c.set(v(0.0, 2.4, -3.0), turn(0.0, -0.12, 0.0), |c| {
        c.bevel = 0.2;
        c.paint(apa::steel()).tapered(0.0, [-1.5, 1.5, -1.9, 1.9], 4.6, [-1.05, 1.05, -1.4, 1.4]);
        c.bevel = 0.1;
        c.team().tapered(3.0, [-1.23, 1.23, -1.6, 1.6], 3.7, [-1.16, 1.16, -1.53, 1.53]);
        c.metal(rgb(0.20, 0.12, 0.08)).tapered(4.5, [-1.12, 1.12, -1.48, 1.48], 4.95, [-1.1, 1.1, -1.45, 1.45]);
        c.matte(rgb(0.03, 0.03, 0.03)).cuboid(v(0.0, 4.93, 0.0), v(1.8, 0.08, 2.4));
        c.bevel = 0.05;
    });
    // The after house, flak on its corners, and the after guns.
    c.paint(apa::bone() * 0.82).plan_both(2.4, 4.1, 0.08, &[(1.5, -5.2), (1.9, -5.7), (1.9, -8.5), (1.5, -9.0)]);
    c.both(|c| {
        c.paint(apa::steel()).turned(v(1.15, 4.1, -6.2), Vec3::Y, &[(0.0, 0.42), (0.5, 0.36), (0.75, 0.2)], 12);
        gunmetal(c).rod(v(1.15, 4.6, -6.2), v(1.6, 5.2, -5.4), 0.08, 7);
    });
    c.paint(apa::red()).turned(v(0.0, 4.05, -7.6), Vec3::Y, &[(0.0, 0.8), (0.35, 0.8), (1.1, 0.55), (1.35, 0.0)], 18);
    battery(c, v(0.0, 2.75, -10.6), true, false);
    // The washing.
    c.paint(apa::deep());
    c.both(|c| c.rod(v(1.7, 2.4, -14.4), v(1.7, 4.2, -14.4), 0.06, 6));
    c.matte(chalk()).rod(v(-1.7, 4.15, -14.4), v(1.7, 4.15, -14.4), 0.02, 4);
    for (k, tint) in [chalk(), rgb(0.25, 0.42, 0.58), chalk(), apa::red(), sage()].into_iter().enumerate() {
        let x = k as f32 * 0.62 - 1.55;
        c.matte(tint).sheet((3, 3), 0.03, |u, t| {
            v(
                x + u * 0.46,
                4.13 - (0.6 + 0.25 * (k % 2) as f32) * t,
                -14.4 + 0.12 * (t * 3.0 + u * 2.0 + k as f32).sin() * t,
            )
        });
    }
    flag(c, v(0.0, 2.4, -15.6), 4.4);
    // The tow rope is always ready.
    c.matte(rgb(0.56, 0.45, 0.28)).wire(
        &[v(0.0, 3.3, 15.2), v(0.3, 3.35, 14.6), v(-0.3, 3.35, 14.1), v(0.35, 3.4, 13.7)],
        0.13,
        7,
    );
    for z in [15.4, -15.2] {
        c.metal(apa::deep());
        c.both(|c| {
            c.turned(
                v(0.5, if z > 0.0 { 3.2 } else { 2.4 }, z),
                Vec3::Y,
                &[(0.0, 0.14), (0.4, 0.12), (0.42, 0.2), (0.5, 0.2)],
                9,
            )
        });
    }
    Finish { dusty: 0.35, dust: rgb(0.33, 0.17, 0.09), dust_height: 1.4, ..apa::finish() }
}

const PINE: fn(u32) -> Vec3 = |k| wood() * (0.95 + 0.5 * scatter(k));
