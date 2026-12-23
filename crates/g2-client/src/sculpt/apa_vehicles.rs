//! The APA's vehicles: heavy green-grey steel, cast curves, bolted bricks, red.

use super::kit::apa::*;
use super::kit::*;
use super::tanks::{grille, hatch, headlight, rope, smoke, turn, v};
use super::*;

/// The constructor: a six-wheeled crane truck, its lattice boom laid forward over the cab.
pub(super) fn crane(c: &mut Clay) -> Finish {
    for z in [2.0, -0.95, -2.1] {
        axle(c, 1.3, z, 0.52, 0.42, red());
    }
    c.bevel = 0.05;
    c.paint(deep());
    c.cuboid(v(0.0, 0.85, -0.2), v(1.3, 0.34, 5.9));
    c.paint(steel());
    c.cuboid(v(0.0, 1.17, -1.15), v(2.5, 0.22, 3.9));
    // The cab sits low on the left of the nose, the boom's rest beside it.
    c.within(Affine3A::from_translation(v(-0.45, 0.0, 0.0)), |c| {
        cab(c, 1.45, 1.2, 2.95, 0.85, 2.05, 0.3, steel(), deep())
    });
    c.paint(deep());
    c.cuboid(v(0.8, 1.15, 2.1), v(0.9, 0.6, 1.5));
    c.team();
    c.cuboid(v(-0.45, 2.07, 1.8), v(1.1, 0.06, 0.8));
    c.both(|c| {
        // Outriggers folded against the frame.
        c.paint(red());
        c.cuboid(v(1.32, 1.12, 0.45), v(0.25, 0.4, 0.5));
        gunmetal(c).rod(v(1.4, 1.0, 0.45), v(1.4, 0.45, 0.45), 0.07, 8);
        c.turned(v(1.4, 0.36, 0.45), Vec3::Y, &[(0.0, 0.22), (0.1, 0.18)], 10);
    });
    // The machinery house on its turntable, counterweight behind.
    c.paint(deep());
    c.turned(v(0.0, 1.27, -1.45), Vec3::Y, &[(0.0, 0.95), (0.16, 0.92)], 20);
    c.paint(red());
    c.tapered(1.43, [-0.95, 0.35, -2.55, -0.7], 2.35, [-0.88, 0.28, -2.5, -0.85]);
    c.paint(steel());
    c.slab(-0.95, 0.95, &[(-3.05, 1.45), (-2.55, 1.45), (-2.55, 2.2), (-2.95, 2.2)]);
    glass(c);
    c.set(v(-0.3, 2.0, -0.76), turn(0.0, -0.16, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.9, 0.5, 0.05)));
    grille(c, v(-0.3, 2.35, -1.9), 0.8, 0.7, 5, deep());
    // The boom: three chords and their lacing, a sheave head, the hook hanging before the nose.
    let (from, to) = (v(0.65, 1.95, -1.6), v(0.65, 2.75, 3.3));
    c.metal(rgb(0.52, 0.12, 0.08));
    let chord = [v(-0.24, 0.2, 0.0), v(0.24, 0.2, 0.0), v(0.0, -0.2, 0.0)];
    for o in chord {
        c.rod(from + o, to + o * 0.6, 0.055, 5);
    }
    for k in 0..7 {
        let at = |j: usize, k: usize| from.lerp(to, k as f32 / 7.0) + chord[j] * (1.0 - 0.4 * k as f32 / 7.0);
        c.rod(at(0, k), at(2, k + 1), 0.03, 4);
        c.rod(at(1, k), at(2, k + 1), 0.03, 4);
        c.rod(at(0, k), at(1, k + 1), 0.03, 4);
    }
    c.paint(deep());
    c.turned(to + v(-0.14, 0.0, 0.1), Vec3::X, &[(0.0, 0.24), (0.1, 0.2), (0.18, 0.2), (0.28, 0.24)], 14);
    gunmetal(c);
    c.rod(to + v(0.0, 0.0, 0.32), v(0.65, 1.75, 3.62), 0.025, 5);
    c.paint(red());
    c.cuboid(v(0.65, 1.62, 3.62), v(0.24, 0.32, 0.2));
    gunmetal(c).turned(v(0.6, 1.32, 3.62), Vec3::X, &[(0.0, 0.15), (0.1, 0.15)], 9);
    // Tie rods back to a mast.
    c.rod(v(0.65, 1.9, -1.7), v(0.65, 3.1, -1.9), 0.07, 6);
    c.rod(v(0.65, 3.1, -1.9), to + Vec3::Y * 0.15, 0.025, 4);
    c.rod(v(0.65, 3.1, -1.9), v(0.4, 2.2, -2.8), 0.025, 4);
    finish()
}

/// The collector: a cab-over truck with a ribbed hopper heaped with supplies.
pub(super) fn harvester(c: &mut Clay) -> Finish {
    for z in [2.0, -1.0, -2.1] {
        axle(c, 1.25, z, 0.5, 0.4, deep());
    }
    c.bevel = 0.05;
    c.paint(deep());
    c.cuboid(v(0.0, 0.82, -0.1), v(1.3, 0.32, 5.8));
    cab(c, 2.3, 1.35, 2.85, 0.85, 2.3, 0.12, steel(), deep());
    c.team();
    c.cuboid(v(0.0, 2.32, 1.78), v(1.8, 0.06, 0.75));
    // Exhaust and air filter behind the cab.
    c.metal(rgb(0.25, 0.17, 0.12));
    c.turned(
        v(1.0, 1.0, 1.12),
        Vec3::Y,
        &[(0.0, 0.1), (0.5, 0.1), (0.52, 0.14), (1.2, 0.14), (1.22, 0.08), (1.75, 0.08)],
        9,
    );
    c.paint(red());
    drum(c, v(-1.0, 1.0, 1.12), Vec3::Y, 0.9, 0.18);
    // The hopper leans out as it goes up; ribs, a rim, a tailgate in the owner's colour.
    c.paint(steel());
    c.tapered(1.0, [-1.12, 1.12, -2.85, 0.85], 2.1, [-1.32, 1.32, -3.0, 0.95]);
    c.paint(deep());
    c.both(|c| {
        for k in 0..6 {
            let z = 0.6 - k as f32 * 0.64;
            c.set(v(1.24, 1.55, z), turn(0.0, 0.0, -0.18), |c| c.cuboid(Vec3::ZERO, v(0.12, 1.12, 0.14)));
        }
        c.cuboid(v(1.33, 2.1, -1.0), v(0.14, 0.14, 4.0));
        c.paint(red());
        c.cuboid(v(1.2, 0.95, 0.45), v(0.4, 0.45, 0.7));
        c.paint(deep());
    });
    c.cuboid(v(0.0, 2.1, 0.95), v(2.7, 0.14, 0.14));
    c.cuboid(v(0.0, 2.1, -3.0), v(2.7, 0.14, 0.14));
    c.team();
    c.cuboid(v(0.0, 1.55, -2.98), v(1.6, 0.6, 0.08));
    // The load.
    for (k, (x, z, s, a)) in [
        (-0.55, 0.2, 1.0, 0.1),
        (0.6, 0.15, 0.9, -0.2),
        (0.0, -0.95, 1.1, 0.25),
        (-0.7, -2.1, 0.9, 0.0),
        (0.55, -2.05, 1.0, -0.15),
    ]
    .into_iter()
    .enumerate()
    {
        c.set(v(x, 2.12, z), turn(a, 0.0, 0.0), |c| {
            let tint = [rgb(0.35, 0.40, 0.28), rgb(0.42, 0.40, 0.33), rgb(0.40, 0.29, 0.18)][k % 3];
            c.matte(tint).cuboid(Vec3::ZERO, v(s, 0.75, s * 0.9));
            c.metal(rgb(0.2, 0.2, 0.2)).cuboid(Vec3::ZERO, v(s + 0.04, 0.79, 0.09));
        });
    }
    finish()
}

/// The heavy tank: a fortress on four separate track units, a slab-sided stepped turret and two
/// great guns.
pub(super) fn heavy_tank(c: &mut Clay) -> Finish {
    let ends = [(3.85, 0.95, 0.42), (0.55, 0.95, 0.42)];
    let back = [(-0.5, 0.95, 0.42), (-3.95, 0.95, 0.42)];
    tracks(c, &Tracks { x: 1.95, width: 0.95, r: 0.42, zs: &[1.2, 2.2, 3.2], ends: &ends, disc: deep() });
    tracks(c, &Tracks { x: 1.95, width: 0.95, r: 0.42, zs: &[-3.3, -2.25, -1.2], ends: &back, disc: deep() });
    c.bevel = 0.07;
    c.paint(deep());
    c.slab(-1.45, 1.45, &[(-4.1, 0.65), (3.5, 0.6), (4.3, 1.2), (-4.3, 1.3)]);
    c.paint(steel());
    c.slab(-1.55, 1.55, &[(-4.4, 1.25), (4.35, 1.15), (4.42, 1.3), (2.9, 1.95), (-4.4, 1.9)]);
    c.both(|c| {
        // A slab of armour over each track unit, bricked at the front.
        for (z0, z1, front) in [(0.1, 4.35, true), (-4.45, -0.05, false)] {
            c.paint(steel() * if front { 1.0 } else { 0.92 });
            c.slab(1.5, 2.55, &[(z0, 1.5), (z1, 1.5), (z1 - 0.35, 1.9), (z0 + 0.12, 1.9)]);
            c.paint(brick());
            for k in 0..4 {
                let z = z0 + 0.55 + k as f32 * 1.02;
                c.slab(2.5, 2.66, &[(z - 0.46, 0.95), (z + 0.46, 0.95), (z + 0.46, 1.62), (z - 0.46, 1.62)]);
            }
        }
        headlight(c, v(1.15, 1.72, 3.55), 0.13, deep());
        c.metal(rgb(0.22, 0.14, 0.09));
        c.tapered(1.88, [0.75, 1.4, -4.3, -3.1], 2.2, [0.82, 1.33, -4.2, -3.2]);
    });
    let slope = (0.65f32 / 1.52).atan();
    c.set(v(0.0, 1.63, 3.66), turn(0.0, slope, 0.0), |c| {
        c.bevel = 0.03;
        for row in 0..3 {
            for col in 0..4 {
                c.paint(brick() * (0.86 + 0.26 * scatter(row * 5 + col + 60)));
                c.cuboid(v((col as f32 - 1.5) * 0.7, 0.07, 0.5 - row as f32 * 0.46), v(0.65, 0.15, 0.42));
            }
        }
    });
    hatch(c, v(-0.75, 1.93, 2.55), 0.3, steel());
    grille(c, v(0.0, 1.92, -3.5), 1.3, 1.3, 9, deep());
    // Drums across the back.
    for x in [-1.75, 0.35] {
        c.paint(if x < 0.0 { red() * 0.9 } else { deep() });
        drum(c, v(x, 1.6, -4.7), Vec3::X, 1.4, 0.36);
    }
    let ring = v(0.0, 1.95, -0.4);
    c.paint(deep());
    c.turned(ring - Vec3::Y * 0.06, Vec3::Y, &[(0.0, 1.75), (0.2, 1.7)], 32);
    c.moving(Motion::Turret(ring));
    let (y, z) = (ring.y + 0.12, ring.z);
    c.bevel = 0.08;
    c.paint(steel());
    c.plan_both(y, y + 0.85, 0.22, &[(1.05, z + 2.0), (1.85, z + 1.1), (2.0, z - 1.0), (1.5, z - 2.1)]);
    c.paint(steel() * 1.1);
    c.plan_both(y + 0.83, y + 1.25, 0.2, &[(0.7, z + 1.1), (1.3, z + 0.5), (1.35, z - 0.9), (0.95, z - 1.6)]);
    c.bevel = 0.03;
    c.both(|c| {
        // Bricks down the cheeks, a team plate on the flank.
        for k in 0..3 {
            let t = k as f32 / 3.0 + 0.16;
            let at = v(1.05, 0.0, 2.0).lerp(v(1.85, 0.0, 1.1), t);
            for row in 0..2 {
                c.paint(brick() * (0.86 + 0.26 * scatter(k * 3 + row + 90)));
                c.set(
                    v(at.x - 0.02 - row as f32 * 0.09, y + 0.22 + row as f32 * 0.38, z + at.z - row as f32 * 0.09),
                    turn(0.727, -0.25, 0.0),
                    |c| {
                        c.cuboid(v(0.0, 0.0, 0.06), v(0.38, 0.34, 0.16));
                    },
                );
            }
        }
        c.team();
        c.set(v(1.86, y + 0.42, z + 0.05), turn(0.0, 0.0, 0.25), |c| c.cuboid(Vec3::ZERO, v(0.1, 0.55, 1.5)));
        smoke(c, v(1.55, y + 0.85, z + 0.75), 5, deep());
        c.paint(deep());
        c.cuboid(v(1.55, y + 0.45, z - 1.75), v(0.55, 0.6, 0.8));
    });
    c.team();
    c.set(v(0.0, y + 1.255, z - 0.15), FLAT, |c| {
        c.both(|c| c.mark(&[(0.0, 0.85), (0.55, 0.85), (0.95, 0.4), (0.95, 0.1), (0.5, 0.52), (0.0, 0.52)]))
    });
    c.paint(bone());
    c.set(v(0.0, y + 1.255, z - 1.1), Quat::from_rotation_y(PI), |c| c.stencil("806", 0.42));
    hatch(c, v(-0.6, y + 1.25, z - 0.35), 0.32, steel());
    // The commander's gun behind a shield.
    let top = v(0.62, y + 1.25, z - 0.35);
    c.paint(deep());
    c.turned(top, Vec3::Y, &[(0.0, 0.42), (0.18, 0.4), (0.19, 0.3)], 18);
    gunmetal(c);
    c.turned(
        top + v(0.0, 0.5, 0.0),
        Vec3::Z,
        &[(0.0, 0.09), (0.6, 0.09), (0.62, 0.045), (1.6, 0.045), (1.61, 0.075), (1.78, 0.075)],
        8,
    );
    c.paint(steel());
    for s in [-0.3, 0.3] {
        c.cuboid(top + v(s, 0.45, 0.32), v(0.36, 0.5, 0.05));
    }
    c.matte(rgb(0.34, 0.33, 0.24));
    c.rod(v(-1.0, y + 0.95, z - 1.95), v(1.0, y + 0.95, z - 1.95), 0.2, 9);
    aerial(c, v(-1.2, y + 0.85, z - 1.55), 2.0);
    let trunnion = v(0.0, y + 0.46, z + 1.5);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.bevel = 0.06;
    c.paint(deep());
    c.tapered(y + 0.08, [-0.85, 0.85, z + 1.6, z + 2.55], y + 0.84, [-0.75, 0.75, z + 1.6, z + 2.35]);
    c.both(|c| {
        c.paint(steel());
        let gun = [
            (0.0, 0.26),
            (0.2, 0.26),
            (0.24, 0.19),
            (1.3, 0.175),
            (1.32, 0.26),
            (1.85, 0.26),
            (1.9, 0.165),
            (2.7, 0.155),
            (2.72, 0.24),
            (3.05, 0.24),
            (3.05, 0.11),
            (2.9, 0.1),
        ];
        c.turned(v(0.42, y + 0.46, z + 2.45), Vec3::Z, &gun, 14);
        c.paint(red());
        c.turned(v(0.42, y + 0.46, z + 4.7), Vec3::Z, &[(0.0, 0.172), (0.12, 0.171)], 14);
    });
    finish()
}

/// The common tank chassis under the APA's lighter turrets.
fn chassis(c: &mut Clay) {
    tracks(
        c,
        &Tracks {
            x: 1.4,
            width: 0.6,
            r: 0.38,
            zs: &[-1.9, -0.95, 0.0, 0.95, 1.9],
            ends: &[(2.75, 0.78, 0.33), (-2.8, 0.76, 0.34)],
            disc: deep(),
        },
    );
    c.bevel = 0.05;
    c.paint(deep());
    c.slab(-1.05, 1.05, &[(-3.0, 0.5), (2.25, 0.45), (2.95, 0.95), (-3.1, 1.0)]);
    c.paint(steel());
    c.slab(-1.12, 1.12, &[(-3.15, 0.98), (2.95, 0.95), (3.0, 1.05), (1.6, 1.5), (-3.15, 1.45)]);
    c.both(|c| {
        c.paint(steel());
        c.cuboid(v(1.42, 1.23, -0.1), v(0.7, 0.08, 5.6));
        c.set(v(1.42, 1.12, 2.88), turn(0.0, 0.5, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.7, 0.06, 0.55)));
        c.paint(brick());
        for k in 0..6 {
            let z = 2.3 - k as f32 * 0.88;
            c.slab(1.74, 1.86, &[(z - 0.82, 0.82), (z, 0.82), (z, 1.27), (z - 0.82, 1.27)]);
        }
        headlight(c, v(0.85, 1.32, 2.45), 0.1, deep());
    });
}

/// The flame tank: pressure tanks on its back feeding two shrouded projectors.
pub(super) fn dragon(c: &mut Clay) -> Finish {
    chassis(c);
    c.paint(red() * 0.9);
    c.set(v(0.0, 1.28, 2.3), turn(0.0, 0.312, 0.0), |c| {
        for s in [-1.0, 1.0] {
            c.mark(&[(s * 0.2, 0.55), (s * 0.95, 0.55), (s * 0.95, 0.3), (s * 0.2, 0.05)]);
        }
    });
    hatch(c, v(0.0, 1.5, 1.35), 0.26, steel());
    // Four pressure tanks in cradles, joined by a scorched manifold.
    c.both(|c| {
        for (x, r) in [(0.38, 0.36), (1.12, 0.32)] {
            c.paint(if x < 1.0 { red() } else { steel() });
            c.turned(
                v(x, 1.85, -3.1),
                Vec3::Z,
                &[(0.0, 0.1), (0.1, r * 0.8), (0.28, r), (1.75, r), (1.93, r * 0.8), (2.03, 0.1)],
                16,
            );
            gunmetal(c);
            for z in [-2.7, -1.6] {
                c.turned(v(x, 1.85, z), Vec3::Z, &[(0.0, r + 0.02), (0.1, r + 0.02)], 16);
                c.cuboid(v(x, 1.5, z + 0.05), v(r * 1.6, 0.25, 0.14));
            }
        }
        c.metal(rgb(0.30, 0.18, 0.11));
        c.wire(&[v(0.38, 1.85, -1.1), v(0.38, 1.85, -0.85), v(0.6, 1.7, -0.6)], 0.07, 7);
        c.wire(&[v(1.12, 1.85, -1.1), v(1.12, 1.8, -0.75), v(0.8, 1.7, -0.5)], 0.07, 7);
    });
    let ring = v(0.0, 1.5, 0.15);
    c.paint(deep());
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.0), (0.14, 0.97)], 26);
    c.moving(Motion::Turret(ring));
    c.paint(steel());
    c.turned(
        ring + Vec3::Y * 0.08,
        Vec3::Y,
        &[(0.0, 0.96), (0.18, 1.02), (0.4, 0.92), (0.58, 0.66), (0.66, 0.3), (0.67, 0.0)],
        28,
    );
    c.both(|c| {
        // Heat shields like gills either side.
        for k in 0..3 {
            c.paint(if k == 1 { deep() } else { brick() });
            let a = 0.9 + k as f32 * 0.42;
            c.set(ring + v(a.sin() * 1.08, 0.32, a.cos() * 1.08), turn(a, -0.3, 0.0), |c| {
                c.cuboid(Vec3::ZERO, v(0.42, 0.5, 0.08))
            });
        }
    });
    c.team();
    c.set(ring + v(0.0, 0.68, -0.45), turn(0.0, -0.32, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.0, 0.06, 0.45)));
    hatch(c, ring + v(-0.3, 0.7, -0.02), 0.25, steel());
    let trunnion = ring + v(0.0, 0.32, 0.7);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.paint(deep());
    c.cuboid(ring + v(0.0, 0.32, 0.95), v(1.05, 0.42, 0.55));
    c.both(|c| {
        // A slotted shroud over each projector, burnt at the lip.
        c.paint(red());
        c.turned(ring + v(0.3, 0.32, 1.2), Vec3::Z, &[(0.0, 0.17), (0.3, 0.17), (0.32, 0.14), (0.9, 0.14)], 12);
        c.metal(rgb(0.22, 0.14, 0.10));
        for k in 0..4 {
            c.turned(ring + v(0.3, 0.32, 2.1 + k as f32 * 0.14), Vec3::Z, &[(0.0, 0.17), (0.07, 0.17)], 12);
        }
        c.turned(
            ring + v(0.3, 0.32, 2.08),
            Vec3::Z,
            &[(0.0, 0.1), (0.6, 0.1), (0.75, 0.2), (0.75, 0.15), (0.5, 0.08)],
            12,
        );
        c.glow();
        c.turned(ring + v(0.3, 0.14, 2.6), Vec3::Z, &[(0.0, 0.03), (0.16, 0.012)], 6);
    });
    finish()
}

/// The gatling tank: two clusters of six barrels either side of a small round turret.
pub(super) fn gatling(c: &mut Clay) -> Finish {
    chassis(c);
    bricks(c, 210);
    deck(c, 1.49, 1.35, -2.3, 2.1, steel(), deep());
    rope(c, &[v(-1.3, 1.31, 2.0), v(-1.6, 1.31, 1.2), v(-1.55, 1.31, -0.2)]);
    c.paint(steel());
    c.both(|c| c.cuboid(v(1.44, 1.42, -1.6), v(0.55, 0.3, 1.3)));
    let ring = v(0.0, 1.5, -0.1);
    c.paint(deep());
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.05), (0.14, 1.02)], 26);
    c.moving(Motion::Turret(ring));
    c.paint(steel());
    c.turned(ring + Vec3::Y * 0.08, Vec3::Y, &[(0.0, 0.84), (0.2, 0.86), (0.7, 0.72), (0.9, 0.45), (0.95, 0.0)], 24);
    // Ammunition drums on the shoulders, feed chutes round to the guns.
    c.both(|c| {
        c.paint(red());
        drum(c, ring + v(0.62, 0.42, -0.75), Vec3::X, 0.65, 0.36);
        gunmetal(c);
        c.wire(&[ring + v(0.95, 0.75, -0.7), ring + v(1.0, 0.95, -0.2), ring + v(0.98, 0.72, 0.35)], 0.1, 6);
        c.team();
        c.set(ring + v(0.78, 0.38, 0.1), turn(PI / 2.0, -0.3, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.8, 0.4, 0.07)));
    });
    // A dish that sweeps for aircraft.
    c.paint(deep());
    c.turned(ring + v(0.0, 0.95, -0.45), Vec3::Y, &[(0.0, 0.14), (0.35, 0.09)], 8);
    c.paint(bone() * 0.8);
    c.turned(
        ring + v(0.0, 1.5, -0.5),
        v(0.0, 0.35, 1.0),
        &[(0.0, 0.08), (0.05, 0.32), (0.16, 0.48), (0.18, 0.46), (0.08, 0.2), (0.07, 0.0)],
        16,
    );
    hatch(c, ring + v(0.0, 0.98, 0.12), 0.26, steel());
    let trunnion = ring + v(0.0, 0.5, 0.1);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.both(|c| {
        let at = ring + v(1.0, 0.5, 0.15);
        c.paint(deep());
        c.cuboid(at + v(0.0, 0.0, 0.1), v(0.42, 0.5, 0.9));
        c.turned(at + Vec3::Z * 0.5, Vec3::Z, &[(0.0, 0.24), (0.2, 0.24), (0.22, 0.2)], 14);
        c.metal(rgb(0.24, 0.24, 0.25));
        for k in 0..6 {
            let a = k as f32 * TAU / 6.0;
            let o = v(a.cos(), a.sin(), 0.0) * 0.13;
            c.rod(at + o + Vec3::Z * 0.7, at + o + Vec3::Z * 2.35, 0.042, 6);
        }
        c.paint(red());
        for z in [1.35, 2.1] {
            c.turned(at + Vec3::Z * z, Vec3::Z, &[(0.0, 0.2), (0.1, 0.2)], 14);
        }
    });
    finish()
}

/// The siege gun: a stub-winged hull and one enormous short howitzer in an open mount.
pub(super) fn thunderfist(c: &mut Clay) -> Finish {
    chassis(c);
    bricks(c, 230);
    hatch(c, v(-0.55, 1.5, 1.35), 0.25, steel());
    // Spades that dig in behind, and shells racked on the fenders.
    c.both(|c| {
        c.paint(red());
        c.slab(0.3, 1.3, &[(-3.15, 0.45), (-3.35, 0.4), (-3.85, 1.0), (-3.6, 1.15)]);
        gunmetal(c).rod(v(0.8, 1.35, -2.9), v(0.8, 0.95, -3.6), 0.07, 8);
        for k in 0..4 {
            c.paint(if k % 2 == 0 { rgb(0.42, 0.38, 0.22) } else { red() });
            c.turned(v(1.45, 1.3, 1.4 - k as f32 * 0.42), Vec3::Y, &[(0.0, 0.17), (0.45, 0.17), (0.7, 0.03)], 10);
        }
        c.paint(deep());
        c.cuboid(v(1.72, 1.42, 0.75), v(0.06, 0.24, 1.9));
    });
    let ring = v(0.0, 1.5, -1.0);
    c.paint(deep());
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.15), (0.2, 1.1)], 26);
    c.moving(Motion::Turret(ring));
    c.bevel = 0.06;
    // Cheek plates either side of an open cradle, a shield before the crew.
    c.both(|c| {
        c.paint(steel());
        c.slab(0.62, 0.9, &[(-2.3, 1.65), (0.35, 1.65), (0.2, 2.35), (-0.55, 2.95), (-1.6, 2.85), (-2.3, 2.2)]);
        c.team();
        c.slab(0.89, 0.94, &[(-1.75, 1.95), (-0.35, 1.95), (-0.5, 2.4), (-1.6, 2.4)]);
        c.paint(deep());
        c.turned(v(0.9, 2.35, -0.75), Vec3::X, &[(0.0, 0.32), (0.12, 0.3), (0.14, 0.15)], 14);
    });
    c.paint(brick());
    c.set(v(0.0, 2.2, 0.36), turn(0.0, -0.3, 0.0), |c| {
        for x in [-0.98, 0.98] {
            c.cuboid(v(x, 0.0, 0.0), v(0.9, 1.15, 0.1));
        }
    });
    c.paint(deep());
    c.cuboid(v(0.0, 1.75, -1.9), v(1.2, 0.2, 0.9));
    let trunnion = v(0.0, 2.35, -0.75);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.paint(deep());
    c.cuboid(v(0.0, 2.35, -1.35), v(0.85, 0.8, 1.0));
    c.paint(steel());
    c.turned(
        v(0.0, 2.35, -0.9),
        Vec3::Z,
        &[
            (0.0, 0.5),
            (0.9, 0.48),
            (0.95, 0.38),
            (2.5, 0.33),
            (2.52, 0.45),
            (2.62, 0.47),
            (3.05, 0.47),
            (3.1, 0.43),
            (3.1, 0.26),
            (2.8, 0.24),
        ],
        18,
    );
    c.paint(red());
    for z in [1.1, 1.32] {
        c.turned(v(0.0, 2.35, z), Vec3::Z, &[(0.0, 0.372), (0.12, 0.368)], 18);
    }
    c.both(|c| {
        c.metal(rgb(0.52, 0.52, 0.5));
        c.rod(v(0.28, 2.82, -0.8), v(0.28, 2.76, 0.7), 0.1, 9);
        gunmetal(c).rod(v(0.28, 2.82, -1.0), v(0.28, 2.79, 0.0), 0.14, 9);
    });
    finish()
}
