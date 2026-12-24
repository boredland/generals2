//! The EU's vehicles: clean modules, chamfers, lit glass, orange accents.

use super::kit::eu::*;
use super::kit::*;
use super::tanks::{grille, hatch, headlight, smoke, turn, v};
use super::*;

/// The constructor: a low tracked tractor behind a great curved blade, a folded arm on its back.
pub(super) fn bulldozer(c: &mut Clay) -> Finish {
    tracks(
        c,
        &Tracks {
            x: 1.15,
            width: 0.62,
            r: 0.32,
            zs: &[-1.35, -0.62, 0.1, 0.82],
            ends: &[(1.6, 0.66, 0.32), (-2.1, 0.68, 0.34)],
            disc: slate(),
        },
    );
    c.bevel = 0.05;
    c.paint(orange());
    c.slab(-0.82, 0.82, &[(-2.5, 0.55), (1.9, 0.55), (2.05, 0.95), (1.75, 1.35), (0.35, 1.45), (-2.5, 1.35)]);
    c.paint(slate());
    c.both(|c| {
        c.slab(0.84, 1.5, &[(-2.45, 1.08), (1.75, 1.08), (1.95, 1.0), (1.7, 1.22), (-2.45, 1.22)]);
        // Push arms down to the blade.
        c.slab(1.5, 1.68, &[(-0.3, 0.62), (2.5, 0.42), (2.5, 0.68), (-0.3, 0.98)]);
        c.metal(rgb(0.5, 0.5, 0.5));
        c.rod(v(0.95, 1.25, 1.2), v(1.1, 0.95, 2.5), 0.06, 8);
        gunmetal(c).rod(v(0.95, 1.25, 1.0), v(1.03, 1.1, 1.85), 0.1, 8);
    });
    // The blade, in three facets with end plates and a bright cutting edge.
    c.paint(orange());
    c.slab(-1.95, 1.95, &[(2.62, 0.3), (2.82, 0.3), (2.7, 0.85), (2.95, 1.45), (2.78, 1.5), (2.5, 0.85)]);
    c.paint(dark());
    for k in 0..5 {
        let x = -1.55 + k as f32 * 0.78;
        c.set(v(x, 1.2, 2.875), turn(0.0, 1.17, 0.0), |c| {
            c.mark(&[(-0.2, 0.18), (0.05, 0.18), (0.3, -0.18), (0.05, -0.18)])
        });
    }
    c.metal(rgb(0.55, 0.55, 0.54));
    c.cuboid(v(0.0, 0.2, 2.74), v(3.95, 0.24, 0.1));
    c.paint(slate());
    c.both(|c| c.slab(1.93, 2.03, &[(2.45, 0.12), (3.0, 0.12), (3.08, 1.5), (2.45, 1.5)]));
    // A tall glazed cab with a guard frame and the owner's colour on the roof.
    c.paint(pale());
    c.tapered(1.4, [-0.72, 0.72, -1.15, 0.35], 2.45, [-0.62, 0.62, -1.05, 0.1]);
    glass(c);
    c.set(v(0.0, 1.98, 0.24), turn(0.0, -0.235, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.05, 0.72, 0.05)));
    c.both(|c| c.set(v(0.68, 1.98, -0.45), turn(0.0, 0.0, 0.095), |c| c.cuboid(Vec3::ZERO, v(0.05, 0.7, 0.85))));
    c.paint(slate());
    c.cuboid(v(0.0, 2.5, -0.45), v(1.6, 0.12, 1.6));
    c.team();
    c.cuboid(v(0.0, 2.57, -0.45), v(1.25, 0.05, 1.2));
    c.both(|c| {
        gunmetal(c).rod(v(0.74, 1.3, 0.3), v(0.74, 2.5, 0.25), 0.05, 6);
        headlight(c, v(0.55, 2.62, 0.4), 0.09, slate());
        headlight(c, v(0.6, 1.12, 2.0), 0.1, slate());
    });
    c.paint(orange() * 1.1);
    c.turned(v(-0.45, 2.6, -1.0), Vec3::Y, &[(0.0, 0.12), (0.16, 0.11), (0.22, 0.04)], 10);
    grille(c, v(0.0, 1.42, 1.0), 1.1, 0.7, 6, slate());
    // The arm folded along the back, with a claw and hoses.
    c.paint(orange());
    c.bevel = 0.04;
    c.set(v(0.0, 1.5, -1.75), turn(0.0, 0.0, 0.0), |c| {
        c.turned(v(0.0, -0.15, 0.0), Vec3::Y, &[(0.0, 0.45), (0.2, 0.42), (0.22, 0.3)], 16);
        c.slab(-0.16, 0.16, &[(-0.3, 0.05), (0.2, 0.05), (-0.45, 1.15), (-0.75, 1.1)]);
        c.slab(-0.13, 0.13, &[(-0.75, 1.0), (-0.45, 1.18), (-1.05, 0.2), (-1.2, 0.3)]);
        c.metal(rgb(0.5, 0.5, 0.5));
        c.rod(v(0.0, 0.3, 0.2), v(0.0, 0.95, -0.35), 0.06, 8);
        gunmetal(c);
        for s in [-0.12, 0.12] {
            c.slab(s - 0.04, s + 0.04, &[(-1.25, 0.32), (-1.0, 0.22), (-0.95, -0.15), (-1.3, -0.05)]);
        }
    });
    finish()
}

/// The collector flies: a cargo cradle slung under a flat body between four ducted fans.
pub(super) fn harvester(c: &mut Clay) -> Finish {
    let y = 7.2;
    c.bevel = 0.06;
    c.paint(grey());
    c.plan_both(y, y + 0.55, 0.16, &[(0.55, 3.3), (0.95, 2.4), (1.0, -2.2), (0.6, -3.0)]);
    c.paint(pale());
    c.plan_both(y + 0.5, y + 0.95, 0.22, &[(0.4, 2.6), (0.72, 1.9), (0.75, -1.6), (0.45, -2.2)]);
    // The cockpit, wrapped in glass at the nose.
    glass(c);
    c.plan_both(y + 0.42, y + 0.84, 0.18, &[(0.36, 3.02), (0.68, 2.35), (0.7, 1.75)]);
    c.paint(slate());
    c.slab(-0.05, 0.05, &[(1.8, y + 0.8), (2.5, y + 0.8), (3.1, y + 0.42), (3.0, y + 0.4), (1.8, y + 0.7)]);
    c.team();
    c.plan_both(y + 0.94, y + 0.99, 0.02, &[(0.34, 1.35), (0.5, 0.9), (0.5, -0.7), (0.0, -1.15)]);
    c.paint(orange());
    c.set(v(0.0, y + 0.96, -1.62), FLAT, |c| c.mark(&[(-0.42, 0.1), (0.42, 0.1), (0.42, -0.1), (-0.42, -0.1)]));
    for (sx, sz) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let at = v(sx * 2.0, y + 0.1, sz * 1.75);
        // The arm out to the duct, the duct, its vanes and the fan.
        c.paint(slate());
        c.slab(
            sx * 0.85,
            sx * 1.25,
            &[
                (sz * 1.75 - 0.32, y + 0.12),
                (sz * 1.75 + 0.32, y + 0.12),
                (sz * 1.75 + 0.22, y + 0.42),
                (sz * 1.75 - 0.22, y + 0.42),
            ],
        );
        c.paint(if sx * sz > 0.0 { grey() } else { grey() * 1.08 });
        c.turned(
            at,
            Vec3::Y,
            &[(0.0, 0.92), (0.1, 1.0), (0.4, 1.04), (0.52, 0.98), (0.5, 0.88), (0.1, 0.84), (0.0, 0.92)],
            24,
        );
        c.paint(orange());
        c.turned(at + Vec3::Y * 0.2, Vec3::Y, &[(0.0, 1.0), (0.0, 1.035), (0.1, 1.045), (0.1, 1.0), (0.0, 1.0)], 24);
        gunmetal(c);
        for k in 0..2 {
            c.set(at + Vec3::Y * 0.1, Quat::from_rotation_y(k as f32 * PI / 2.0 + 0.4), |c| {
                c.cuboid(Vec3::ZERO, v(1.72, 0.1, 0.05))
            });
        }
        c.moving(Motion::Spin { pivot: at, rate: crate::models::ROTOR_SPEED });
        c.metal(rgb(0.2, 0.2, 0.21));
        for k in 0..5 {
            c.set(at + Vec3::Y * 0.36, Quat::from_rotation_y(k as f32 * TAU / 5.0), |c| {
                c.set(v(0.0, 0.0, 0.44), turn(0.0, 0.0, 0.4), |c| c.cuboid(Vec3::ZERO, v(0.2, 0.025, 0.72)));
            });
        }
        c.turned(at + Vec3::Y * 0.28, Vec3::Y, &[(0.0, 0.17), (0.12, 0.16), (0.2, 0.05)], 10);
        c.moving(Motion::Still);
    }
    // A tail with two fins, and lamps.
    c.paint(grey());
    c.both(|c| {
        c.set(v(0.5, y + 0.45, -2.75), turn(0.0, 0.0, -0.35), |c| {
            c.slab(-0.05, 0.05, &[(-0.55, 0.0), (0.45, 0.0), (-0.15, 0.85), (-0.55, 0.85)])
        });
        headlight(c, v(0.42, y + 0.1, 3.2), 0.09, slate());
    });
    // The cradle: four struts, a frame, and a crate of supplies in it.
    gunmetal(c);
    for (x, z) in [(0.7, 0.9), (-0.7, 0.9), (0.7, -0.9), (-0.7, -0.9)] {
        c.rod(v(x, y, z), v(x * 1.15, y - 1.7, z * 1.1), 0.06, 6);
    }
    c.paint(slate());
    for x in [-0.8, 0.8] {
        c.cuboid(v(x, y - 1.72, 0.0), v(0.14, 0.14, 2.3));
    }
    c.cuboid(v(0.0, y - 1.76, 0.0), v(1.7, 0.08, 1.9));
    c.paint(rgb(0.42, 0.40, 0.33));
    c.cuboid(v(0.0, y - 1.1, 0.0), v(1.25, 1.2, 1.6));
    c.metal(rgb(0.25, 0.25, 0.25));
    for z in [-0.5, 0.5] {
        c.cuboid(v(0.0, y - 1.1, z), v(1.3, 1.24, 0.1));
    }
    let mut fin = finish();
    fin.dusty = 0.15;
    fin
}

/// The scout: four big wheels, a faceted armoured cab, a gun in a ring on the roof.
pub(super) fn fox(c: &mut Clay) -> Finish {
    for z in [1.55, -1.5] {
        axle(c, 1.18, z, 0.5, 0.36, slate());
    }
    c.bevel = 0.05;
    c.paint(dark());
    c.cuboid(v(0.0, 0.62, 0.0), v(1.5, 0.3, 4.3));
    c.paint(grey());
    // Lower body, narrowed to a prow, and arches over the wheels.
    c.slab(-0.98, 0.98, &[(-2.35, 0.85), (2.1, 0.7), (2.55, 1.0), (2.35, 1.25), (0.95, 1.42), (-2.35, 1.42)]);
    c.both(|c| {
        for z in [1.55, -1.5] {
            c.paint(slate());
            c.slab(
                0.95,
                1.24,
                &[
                    (z - 0.72, 0.85),
                    (z - 0.45, 1.16),
                    (z + 0.45, 1.16),
                    (z + 0.72, 0.85),
                    (z + 0.6, 1.28),
                    (z + 0.4, 1.32),
                    (z - 0.4, 1.32),
                    (z - 0.6, 1.28),
                ],
            );
        }
        c.paint(pale());
        c.slab(0.96, 1.1, &[(-0.72, 0.66), (0.78, 0.66), (0.86, 1.3), (-0.8, 1.3)]);
        c.team();
        c.slab(1.09, 1.12, &[(-0.5, 0.86), (0.4, 0.86), (0.62, 1.12), (-0.28, 1.12)]);
        headlight(c, v(0.7, 1.08, 2.5), 0.1, slate());
    });
    // The cab: a faceted greenhouse with thick glass.
    c.paint(grey());
    c.loft(
        &[v(-0.95, 1.4, -1.15), v(0.95, 1.4, -1.15), v(0.95, 1.4, 1.05), v(-0.95, 1.4, 1.05)],
        &[v(-0.68, 2.05, -1.0), v(0.68, 2.05, -1.0), v(0.68, 2.05, 0.4), v(-0.68, 2.05, 0.4)],
    );
    glass(c);
    c.set(v(0.0, 1.73, 0.74), turn(0.0, -0.785, 0.0), |c| {
        c.cuboid(v(-0.38, 0.0, 0.0), v(0.66, 0.68, 0.06));
        c.cuboid(v(0.38, 0.0, 0.0), v(0.66, 0.68, 0.06));
    });
    c.both(|c| {
        c.set(v(0.82, 1.73, -0.1), turn(0.0, 0.0, 0.395), |c| {
            c.cuboid(v(0.0, 0.0, 0.3), v(0.06, 0.42, 0.62));
            c.cuboid(v(0.0, 0.0, -0.48), v(0.06, 0.42, 0.62));
        });
    });
    c.paint(pale());
    c.plan_both(2.04, 2.1, 0.03, &[(0.55, 0.3), (0.62, 0.1), (0.62, -0.9)]);
    // Kit on the tail: a spare wheel, boxes, a jerrycan, aerials.
    c.paint(slate());
    c.cuboid(v(0.45, 1.6, -1.8), v(0.85, 0.36, 0.8));
    c.matte(rgb(0.12, 0.12, 0.12));
    c.turned(
        v(-0.45, 1.44, -1.8),
        Vec3::Y,
        &[(0.0, 0.32), (0.04, 0.4), (0.24, 0.4), (0.28, 0.32), (0.28, 0.2), (0.18, 0.18)],
        16,
    );
    c.paint(orange() * 0.8);
    c.cuboid(v(0.86, 1.2, -2.42), v(0.3, 0.42, 0.16));
    aerial(c, v(-0.8, 1.42, -2.15), 1.5);
    aerial(c, v(0.8, 1.42, -2.15), 1.2);
    // The gun: a ring, a shielded mount and twin feeds.
    let ring = v(0.0, 2.1, -0.35);
    c.paint(dark());
    c.turned(ring, Vec3::Y, &[(0.0, 0.5), (0.07, 0.48)], 18);
    c.moving(Motion::Turret(ring));
    c.paint(slate());
    c.tapered(2.17, [-0.3, 0.3, -0.72, 0.02], 2.52, [-0.22, 0.22, -0.64, -0.08]);
    c.both(|c| c.slab(0.34, 0.4, &[(-0.7, 2.18), (0.1, 2.18), (0.02, 2.62), (-0.55, 2.62)]));
    c.glow();
    c.cuboid(v(0.16, 2.44, -0.03), v(0.1, 0.1, 0.05));
    c.moving(Motion::Barrel { pivot: ring, trunnion: ring + v(0.0, 0.28, 0.3) });
    gunmetal(c);
    c.turned(
        ring + v(0.0, 0.28, 0.2),
        Vec3::Z,
        &[(0.0, 0.1), (0.4, 0.1), (0.42, 0.055), (1.2, 0.05), (1.22, 0.085), (1.42, 0.085)],
        10,
    );
    finish()
}

/// The howitzer: a tracked gun with a tall sloped turret set right back and a very long barrel.
pub(super) fn howitzer(c: &mut Clay) -> Finish {
    tracks(
        c,
        &Tracks {
            x: 1.42,
            width: 0.58,
            r: 0.33,
            zs: &[-2.2, -1.42, -0.64, 0.14, 0.92, 1.7],
            ends: &[(2.6, 0.74, 0.32), (-2.95, 0.72, 0.32)],
            disc: slate(),
        },
    );
    c.bevel = 0.05;
    c.paint(slate());
    c.slab(-1.08, 1.08, &[(-3.2, 0.45), (2.3, 0.42), (3.0, 0.9), (-3.3, 0.95)]);
    c.paint(grey());
    c.slab(-1.7, 1.7, &[(-3.35, 0.98), (2.9, 0.98), (3.15, 1.08), (1.5, 1.5), (-3.35, 1.5)]);
    c.both(|c| {
        c.paint(pale());
        for k in 0..4 {
            let z = 2.55 - k as f32 * 1.4;
            c.slab(1.72, 1.84, &[(z - 1.3, 0.75), (z - 0.05, 0.75), (z, 1.4), (z - 1.35, 1.4)]);
        }
        headlight(c, v(1.3, 1.24, 2.85), 0.1, slate());
        // Folded recoil spades at the back.
        c.paint(orange());
        c.slab(0.35, 1.45, &[(-3.4, 0.4), (-3.55, 0.38), (-3.75, 1.2), (-3.55, 1.3)]);
        grille(c, v(1.15, 1.51, 1.1), 0.7, 0.9, 7, slate());
    });
    hatch(c, v(0.0, 1.5, 1.35), 0.26, grey());
    let ring = v(0.0, 1.55, -1.15);
    c.paint(dark());
    c.turned(ring - Vec3::Y * 0.06, Vec3::Y, &[(0.0, 1.25), (0.14, 1.22)], 28);
    c.moving(Motion::Turret(ring));
    c.paint(grey());
    c.loft(
        &[
            v(-1.45, 1.66, -3.05),
            v(1.45, 1.66, -3.05),
            v(1.45, 1.66, 0.1),
            v(0.7, 1.66, 0.62),
            v(-0.7, 1.66, 0.62),
            v(-1.45, 1.66, 0.1),
        ],
        &[
            v(-1.12, 2.85, -2.85),
            v(1.12, 2.85, -2.85),
            v(1.12, 2.85, -0.55),
            v(0.55, 2.85, -0.2),
            v(-0.55, 2.85, -0.2),
            v(-1.12, 2.85, -0.55),
        ],
    );
    c.paint(pale());
    c.plan_both(2.84, 2.92, 0.03, &[(0.45, -0.5), (0.95, -0.85), (0.95, -2.65)]);
    c.team();
    c.set(v(0.0, 2.925, -1.75), FLAT, |c| c.both(|c| c.mark(&[(0.0, -0.75), (0.8, -0.35), (0.8, 0.0), (0.0, -0.4)])));
    c.both(|c| c.set(v(1.33, 2.2, -1.5), turn(0.0, 0.0, 0.27), |c| c.cuboid(Vec3::ZERO, v(0.05, 0.4, 1.4))));
    hatch(c, v(0.5, 2.92, -1.05), 0.27, grey());
    c.paint(slate());
    c.turned(v(-0.5, 2.9, -0.95), Vec3::Y, &[(0.0, 0.2), (0.1, 0.2), (0.12, 0.14), (0.4, 0.15), (0.44, 0.1)], 12);
    c.glow();
    c.cuboid(v(-0.5, 3.18, -0.8), v(0.16, 0.12, 0.04));
    // Ready ammunition stood in a rack behind.
    c.paint(slate());
    c.cuboid(v(0.0, 2.1, -3.2), v(2.0, 0.7, 0.4));
    c.paint(orange());
    for k in 0..5 {
        c.turned(v(-0.8 + k as f32 * 0.4, 2.42, -3.2), Vec3::Y, &[(0.0, 0.11), (0.14, 0.11), (0.34, 0.02)], 8);
    }
    c.both(|c| smoke(c, v(1.12, 2.6, -0.4), 3, slate()));
    aerial(c, v(0.95, 2.9, -2.6), 1.6);
    let trunnion = v(0.0, 2.3, -0.1);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.paint(slate());
    c.cuboid(v(0.0, 2.3, 0.3), v(0.85, 0.7, 0.9));
    c.turned(
        v(0.0, 2.3, 0.7),
        Vec3::Z,
        &[
            (0.0, 0.27),
            (0.55, 0.25),
            (0.57, 0.18),
            (3.5, 0.13),
            (3.52, 0.24),
            (3.72, 0.24),
            (3.74, 0.15),
            (3.82, 0.15),
            (3.84, 0.24),
            (4.0, 0.23),
            (4.0, 0.1),
            (3.9, 0.095),
        ],
        14,
    );
    c.both(|c| {
        c.metal(rgb(0.5, 0.5, 0.5));
        c.rod(v(0.22, 2.52, 0.7), v(0.22, 2.52, 1.7), 0.06, 8);
    });
    c.paint(orange());
    c.turned(v(0.0, 2.3, 3.5), Vec3::Z, &[(0.0, 0.158), (0.1, 0.157)], 14);
    finish()
}

/// A wheeled carrier's boat hull under the EU's transports: `x` half its width over `zs` wheels,
/// from `z0` to `z1`, its roof at `top`.
fn carrier(c: &mut Clay, x: f32, zs: &[f32], r: f32, z0: f32, z1: f32, top: f32) {
    for &z in zs {
        axle(c, x + 0.1, z, r, 0.34, slate());
    }
    let sill = r * 2.0 + 0.12;
    c.bevel = 0.05;
    c.paint(slate());
    c.slab(-x + 0.3, x - 0.3, &[(z0 + 0.15, r * 0.9), (z1 - 0.75, r * 0.85), (z1 - 0.1, sill), (z0, sill)]);
    c.paint(grey());
    c.loft(
        &[
            v(-x, sill, z0),
            v(x, sill, z0),
            v(x, sill, z1 - 0.7),
            v(x * 0.55, sill, z1),
            v(-x * 0.55, sill, z1),
            v(-x, sill, z1 - 0.7),
        ],
        &[
            v(-x + 0.24, top, z0 + 0.14),
            v(x - 0.24, top, z0 + 0.14),
            v(x - 0.24, top, z1 - 1.45),
            v(x * 0.45, top, z1 - 1.15),
            v(-x * 0.45, top, z1 - 1.15),
            v(-x + 0.24, top, z1 - 1.45),
        ],
    );
    c.both(|c| {
        c.paint(slate());
        c.slab(
            x - 0.12,
            x + 0.12,
            &[(z0, sill - 0.05), (z1 - 0.65, sill - 0.05), (z1 - 0.8, sill + 0.09), (z0, sill + 0.09)],
        );
        headlight(c, v(x * 0.42, sill + 0.14, z1 - 0.05), 0.1, slate());
    });
    // The ramp behind, its frame and its lamps.
    c.paint(slate());
    let mid = (sill + top) / 2.0;
    c.cuboid(v(0.0, mid - 0.05, z0 + 0.02), v(x * 1.25, (top - sill) * 0.92, 0.12));
    c.paint(orange());
    c.both(|c| c.cuboid(v(x * 0.74, mid, z0 + 0.03), v(0.12, 0.26, 0.08)));
}

/// The troop carrier: eight wheels under arched guards, a long wedge of a nose, bolted armour
/// blocks down the flanks, a faceted turret with a missile box, its crew's kit on the back.
pub(super) fn apc(c: &mut Clay) -> Finish {
    const LEAN: f32 = 0.41;
    let zs = [1.72, 0.66, -0.62, -1.68];
    for z in zs {
        axle(c, 1.16, z, 0.45, 0.36, slate());
    }
    c.bevel = 0.045;
    // The keel between the wheels, and the wells they turn in.
    c.paint(dark());
    c.slab(-0.74, 0.74, &[(-2.3, 0.52), (1.7, 0.46), (2.4, 0.86), (2.4, 1.02), (-2.4, 1.02)]);
    // The hull: out over the wheels to a sharp shoulder, then in to the roof.
    c.paint(grey() * 0.88);
    c.loft(
        &[
            v(-0.98, 0.96, -2.38),
            v(0.98, 0.96, -2.38),
            v(0.98, 0.96, 1.9),
            v(0.5, 0.96, 2.4),
            v(-0.5, 0.96, 2.4),
            v(-0.98, 0.96, 1.9),
        ],
        &[
            v(-1.16, 1.22, -2.45),
            v(1.16, 1.22, -2.45),
            v(1.16, 1.22, 1.95),
            v(0.6, 1.22, 2.6),
            v(-0.6, 1.22, 2.6),
            v(-1.16, 1.22, 1.95),
        ],
    );
    c.paint(grey());
    c.loft(
        &[
            v(-1.16, 1.22, -2.45),
            v(1.16, 1.22, -2.45),
            v(1.16, 1.22, 1.95),
            v(0.6, 1.22, 2.6),
            v(-0.6, 1.22, 2.6),
            v(-1.16, 1.22, 1.95),
        ],
        &[
            v(-0.9, 1.84, -2.3),
            v(0.9, 1.84, -2.3),
            v(0.9, 1.84, 0.95),
            v(0.52, 1.84, 1.22),
            v(-0.52, 1.84, 1.22),
            v(-0.9, 1.84, 0.95),
        ],
    );
    c.both(|c| {
        // A guard over each wheel, flaring out, and a plate between.
        c.paint(slate());
        for z in zs {
            let arch = [
                v(1.1, 0.66, z - 0.57),
                v(1.1, 0.98, z - 0.36),
                v(1.1, 1.05, z),
                v(1.1, 0.98, z + 0.36),
                v(1.1, 0.7, z + 0.57),
            ];
            strap(c, &arch, Vec3::X, 0.3, 0.055);
        }
        c.paint(grey() * 0.88);
        c.tapered(0.62, [0.9, 1.08, -0.13, 0.17], 1.02, [0.9, 1.14, -0.24, 0.28]);
        c.paint(dark());
        c.cuboid(v(1.12, 0.62, 0.02), v(0.16, 0.05, 0.3));
        c.cuboid(v(1.13, 0.84, 0.02), v(0.1, 0.05, 0.26));
        // Armour in blocks, a hand's breadth thick, with the hull showing between them.
        for (k, (z0, z1)) in [(0.52, 1.34), (-0.34, 0.44), (-1.2, -0.42), (-2.16, -1.28)].into_iter().enumerate() {
            c.set(v(1.03, 1.545, (z0 + z1) / 2.0), turn(0.0, 0.0, LEAN), |c| {
                let l = (z1 - z0) / 2.0;
                let nose = if k == 0 { 0.26 } else { 0.0 };
                let side =
                    |g: f32| [(-l + g, -0.26 + g), (l - g, -0.26 + g), (l - g - nose, 0.26 - g), (-l + g, 0.26 - g)];
                c.bevel = 0.03;
                if k == 1 {
                    c.team()
                } else {
                    c.paint(pale() * [1.0, 1.0, 0.94, 1.03][k])
                };
                c.slab(-0.02, 0.13, &side(0.0));
                c.paint(if k == 1 { pale() } else { grey() });
                if k != 1 {
                    c.slab(0.12, 0.15, &side(0.09));
                }
                c.metal(rgb(0.25, 0.26, 0.27));
                for (z, y) in [(-l + 0.05, -0.21), (l - 0.05, -0.21), (-l + 0.05, 0.21), (l - 0.05 - nose, 0.21)] {
                    c.cuboid(v(0.135, y, z), v(0.03, 0.045, 0.045));
                }
            });
        }
        // Lamps in armoured boxes on the shoulders of the nose, tow hooks, mirrors.
        c.bevel = 0.03;
        c.paint(slate());
        c.slab(0.62, 1.0, &[(1.72, 1.24), (2.2, 1.24), (2.26, 1.5), (1.72, 1.56)]);
        for x in [0.72, 0.9] {
            headlight(c, v(x, 1.375, 2.25), 0.075, dark());
        }
        c.metal(rgb(0.3, 0.3, 0.3));
        c.turned(v(0.36, 1.06, 2.5), Vec3::X, &[(0.0, 0.045), (0.0, 0.09), (0.07, 0.09), (0.07, 0.045)], 10);
        gunmetal(c);
        c.wire(&[v(0.9, 1.8, 1.0), v(1.2, 1.94, 1.12), v(1.2, 2.0, 1.12)], 0.022, 5);
        c.paint(slate()).cuboid(v(1.2, 1.98, 1.13), v(0.16, 0.24, 0.05));
        glass(c).cuboid(v(1.2, 1.98, 1.1), v(0.125, 0.2, 0.012));
        // Bins either side of the ramp.
        c.paint(grey() * 0.9);
        c.tapered(1.02, [0.78, 1.12, -2.68, -2.4], 1.6, [0.72, 0.96, -2.64, -2.36]);
        c.paint(orange()).cuboid(v(0.95, 1.12, -2.68), v(0.18, 0.09, 0.05));
        c.glow().cuboid(v(0.95, 1.24, -2.675), v(0.18, 0.06, 0.04));
    });
    // On the slope of the nose: the wave board on its rams, the owner's mark.
    let slope = (0.62f32 / 1.38).atan();
    c.set(v(0.0, 1.53, 1.91), turn(0.0, slope, 0.0), |c| {
        c.paint(pale());
        c.bevel = 0.03;
        c.plan(0.03, 0.12, 0.03, &[(-0.5, 0.52), (0.5, 0.52), (0.44, -0.24), (-0.44, -0.24)]);
        c.paint(slate());
        for x in [-0.36, 0.36] {
            c.cuboid(v(x, 0.13, 0.14), v(0.07, 0.05, 0.7));
        }
        c.team();
        c.set(v(0.0, 0.12, 0.0), FLAT, |c| {
            c.both(|c| c.mark(&[(0.0, 0.42), (0.27, 0.16), (0.27, -0.08), (0.0, 0.18)]));
        });
        // The driver's screen of thick glass under a visor.
        c.paint(slate());
        c.plan(0.0, 0.11, 0.03, &[(-0.46, -0.3), (0.46, -0.3), (0.44, -0.62), (-0.44, -0.62)]);
        glass(c);
        for x in [-0.215, 0.215] {
            c.cuboid(v(x, 0.105, -0.45), v(0.36, 0.03, 0.2));
        }
    });
    c.paint(slate());
    c.cuboid(v(0.0, 0.98, 2.48), v(0.95, 0.2, 0.2));
    c.metal(rgb(0.33, 0.33, 0.33));
    c.turned(
        v(-0.2, 1.0, 2.62),
        Vec3::X,
        &[(0.0, 0.1), (0.03, 0.1), (0.03, 0.065), (0.37, 0.065), (0.37, 0.1), (0.4, 0.1)],
        10,
    );
    // Driver's hatch and periscopes, the engine's grille, its exhaust along the flank.
    hatch(c, v(-0.42, 1.84, 0.84), 0.24, pale());
    for a in [-0.55, 0.0, 0.55f32] {
        c.set(v(-0.42 + a.sin() * 0.33, 1.86, 0.84 + a.cos() * 0.33), turn(a, 0.0, 0.0), |c| {
            c.paint(slate()).cuboid(v(0.0, 0.04, 0.0), v(0.17, 0.12, 0.1));
            glass(c).cuboid(v(0.0, 0.06, 0.05), v(0.13, 0.06, 0.02));
        });
    }
    grille(c, v(0.44, 1.85, 0.78), 0.56, 0.6, 6, slate());
    c.metal(rgb(0.21, 0.19, 0.175));
    c.turned(
        v(0.97, 1.92, 0.75),
        -Vec3::Z,
        &[(0.0, 0.06), (0.05, 0.095), (0.75, 0.095), (0.8, 0.06), (1.15, 0.055)],
        10,
    );
    c.paint(dark());
    for z in [0.55, 0.38, 0.21] {
        c.turned(v(0.97, 1.92, z), -Vec3::Z, &[(0.0, 0.108), (0.05, 0.108)], 10);
    }
    // The ramp, a door in it, a step.
    c.bevel = 0.04;
    c.paint(pale() * 0.92);
    c.slab(-0.68, 0.68, &[(-2.4, 0.92), (-2.52, 0.92), (-2.42, 1.76), (-2.3, 1.76)]);
    c.set(v(0.0, 1.36, -2.47), turn(PI, 0.12, 0.0), |c| {
        c.paint(grey() * 0.85).cuboid(v(0.0, 0.0, 0.02), v(0.72, 0.66, 0.08));
        gunmetal(c).cuboid(v(0.24, 0.0, 0.08), v(0.05, 0.2, 0.05));
        glass(c).cuboid(v(-0.05, 0.16, 0.06), v(0.22, 0.12, 0.03));
    });
    c.paint(slate()).cuboid(v(0.0, 0.8, -2.5), v(1.1, 0.07, 0.24));
    // The troops' roof: two long hatches, one leaf thrown open.
    c.bevel = 0.025;
    c.paint(slate()).cuboid(v(0.0, 1.85, -1.22), v(1.0, 0.07, 0.86));
    c.paint(pale()).cuboid(v(-0.24, 1.9, -1.22), v(0.44, 0.07, 0.78));
    gunmetal(c).cuboid(v(-0.24, 1.95, -1.22), v(0.06, 0.04, 0.3));
    c.matte(rgb(0.03, 0.03, 0.03)).cuboid(v(0.24, 1.88, -1.22), v(0.42, 0.03, 0.76));
    c.set(v(0.5, 1.9, -1.22), turn(0.0, 0.0, -0.28), |c| {
        c.paint(pale()).cuboid(v(0.0, 0.2, 0.0), v(0.06, 0.4, 0.78));
        c.paint(slate()).cuboid(v(-0.035, 0.2, 0.0), v(0.03, 0.28, 0.62));
    });
    // What the crew carry: a spare wheel, the surgeon's box, a tarpaulin, cans on the flank.
    c.paint(rgb(0.10, 0.097, 0.092));
    c.turned(
        v(0.52, 1.84, -1.96),
        Vec3::Y,
        &[(0.0, 0.26), (0.0, 0.3), (0.05, 0.34), (0.2, 0.34), (0.25, 0.3), (0.25, 0.2), (0.14, 0.16)],
        16,
    );
    c.paint(slate()).turned(v(0.52, 1.84, -1.96), Vec3::Y, &[(0.0, 0.2), (0.17, 0.2), (0.2, 0.08)], 12);
    c.paint(orange()).cuboid(v(-0.12, 1.95, -1.98), v(0.46, 0.22, 0.46));
    c.paint(pale() * 1.25);
    for (w, d) in [(0.3, 0.09), (0.09, 0.3)] {
        c.set(v(-0.12, 2.065, -1.98), FLAT, |c| {
            c.mark(&[(-w / 2.0, d / 2.0), (w / 2.0, d / 2.0), (w / 2.0, -d / 2.0), (-w / 2.0, -d / 2.0)])
        });
    }
    c.matte(rgb(0.40, 0.39, 0.30));
    let roll = |t: f32, r: f32| (v(-0.64, 1.95, -1.72 - t), Vec3::X * r, Vec3::Y * r);
    c.skin(
        &[roll(0.0, 0.09), roll(0.03, 0.125), roll(0.2, 0.13), roll(0.4, 0.122), roll(0.53, 0.125), roll(0.56, 0.08)],
        10,
        2.2,
        |k, a| 1.0 + 0.05 * (3.0 * a + 2.0 * k).sin(),
    );
    c.matte(dark());
    for z in [-1.84, -2.14] {
        c.turned(v(-0.64, 1.95, z), -Vec3::Z, &[(0.0, 0.14), (0.04, 0.14)], 10);
    }
    aerial(c, v(-0.74, 1.84, -2.2), 1.35);

    // The turret: a faceted wedge with cheek plates, sight, smoke, missile box and basket.
    let ring = v(0.0, 1.9, -0.12);
    c.paint(dark());
    c.turned(ring - Vec3::Y * 0.08, Vec3::Y, &[(0.0, 0.6), (0.1, 0.58)], 20);
    c.moving(Motion::Turret(ring));
    c.set(v(0.0, 0.0, -0.12), FLAT, |c| {
        c.bevel = 0.035;
        c.paint(grey());
        c.plan_both(1.93, 2.32, 0.13, &[(0.2, 0.7), (0.5, 0.28), (0.58, -0.3), (0.42, -0.72)]);
        c.both(|c| {
            c.paint(pale());
            c.set(v(0.31, 2.12, 0.445), turn(0.95, -0.32, 0.0), |c| {
                c.cuboid(v(0.0, 0.0, 0.03), v(0.44, 0.34, 0.1));
            });
            smoke(c, v(0.6, 2.06, 0.1), 3, slate());
        });
        c.team();
        c.set(v(0.0, 2.32, 0.0), FLAT, |c| {
            c.plan(0.0, 0.035, 0.015, &[(-0.32, -0.12), (0.02, -0.12), (0.02, -0.5), (-0.26, -0.5)]);
        });
        // A sight that looks all round, on the right of the roof.
        c.paint(slate());
        c.turned(v(0.22, 2.31, 0.02), Vec3::Y, &[(0.0, 0.17), (0.06, 0.16), (0.07, 0.12), (0.12, 0.12)], 12);
        c.paint(pale());
        c.bevel = 0.03;
        c.plan(
            2.42,
            2.66,
            0.03,
            &[(0.09, 0.13), (0.35, 0.13), (0.38, -0.02), (0.32, -0.15), (0.12, -0.15), (0.06, -0.02)],
        );
        glass(c).cuboid(v(0.22, 2.55, 0.12), v(0.2, 0.13, 0.03));
        // Two missiles in their box on the left.
        c.paint(slate()).cuboid(v(-0.6, 2.18, 0.0), v(0.14, 0.12, 0.3));
        c.set(v(-0.76, 2.24, 0.0), turn(0.0, -0.06, 0.0), |c| {
            c.bevel = 0.03;
            c.paint(pale()).cuboid(Vec3::ZERO, v(0.24, 0.42, 0.96));
            c.paint(slate());
            for z in [-0.38, 0.4] {
                c.cuboid(v(0.0, 0.0, z), v(0.275, 0.45, 0.09));
            }
            for y in [-0.095, 0.095] {
                c.matte(rgb(0.02, 0.02, 0.02));
                c.turned(v(0.0, y, 0.455), Vec3::Z, &[(0.0, 0.08), (0.035, 0.08)], 10);
                c.paint(orange());
                c.turned(v(0.0, y, 0.45), Vec3::Z, &[(0.0, 0.055), (0.05, 0.05), (0.07, 0.02)], 8);
            }
        });
        // The basket behind, stuffed.
        gunmetal(c);
        for y in [2.02, 2.24] {
            c.wire(&[v(0.42, y, -0.66), v(0.44, y, -0.98), v(-0.44, y, -0.98), v(-0.42, y, -0.66)], 0.018, 5);
        }
        for x in [-0.44, 0.0, 0.44] {
            c.rod(v(x, 2.0, -0.98), v(x, 2.26, -0.98), 0.018, 5);
        }
        c.paint(rgb(0.40, 0.39, 0.30));
        c.cuboid(v(-0.2, 2.12, -0.82), v(0.38, 0.22, 0.24));
        c.paint(slate()).cuboid(v(0.22, 2.1, -0.82), v(0.32, 0.18, 0.24));
        aerial(c, v(0.34, 2.31, -0.5), 1.0);
    });
    c.moving(Motion::Barrel { pivot: ring, trunnion: v(0.0, 2.12, 0.45) });
    c.paint(slate());
    c.bevel = 0.03;
    c.slab(-0.14, 0.14, &[(0.4, 1.98), (0.72, 2.03), (0.74, 2.2), (0.4, 2.29)]);
    gunmetal(c);
    let gun = [
        (0.0, 0.085),
        (0.3, 0.085),
        (0.32, 0.055),
        (0.62, 0.052),
        (0.64, 0.062),
        (0.7, 0.062),
        (0.72, 0.045),
        (1.28, 0.042),
        (1.3, 0.075),
        (1.52, 0.078),
        (1.52, 0.04),
    ];
    c.turned(v(0.0, 2.12, 0.66), Vec3::Z, &gun, 10);
    c.rod(v(0.1, 2.05, 0.7), v(0.1, 2.05, 1.12), 0.022, 6);
    finish()
}

/// The laser tank: a low hull that is mostly power plant, coils stood along its spine, and a
/// lens the width of a man on a yoke.
pub(super) fn laser(c: &mut Clay) -> Finish {
    hull(c);
    // Capacitors on the fenders with lit gauges, radiators behind.
    c.both(|c| {
        for k in 0..3 {
            let z = 0.6 - k as f32 * 1.0;
            c.paint(pale());
            drum(c, v(1.42, 1.42, z - 0.42), Vec3::Z, 0.84, 0.24);
            c.glow();
            c.cuboid(v(1.42, 1.67, z), v(0.1, 0.04, 0.4));
        }
        grille(c, v(0.55, 1.4, -2.55), 0.85, 1.0, 8, slate());
        c.matte(rgb(0.1, 0.1, 0.1));
        c.wire(&[v(1.3, 1.6, -1.9), v(1.0, 1.75, -2.1), v(0.5, 1.7, -1.75), v(0.25, 1.6, -1.2)], 0.07, 7);
    });
    let ring = v(0.0, 1.44, -0.25);
    c.paint(dark());
    c.turned(ring - Vec3::Y * 0.06, Vec3::Y, &[(0.0, 1.0), (0.16, 0.97)], 24);
    c.moving(Motion::Turret(ring));
    c.bevel = 0.05;
    c.paint(grey());
    c.plan_both(1.55, 1.95, 0.12, &[(0.4, 0.75), (0.95, 0.25), (0.98, -1.1), (0.6, -1.5)]);
    // The yoke's two arms, and the generator hung between them behind.
    c.both(|c| {
        c.paint(pale());
        c.slab(0.62, 0.86, &[(-1.0, 1.9), (0.45, 1.9), (0.62, 2.35), (0.35, 2.75), (-0.35, 2.75), (-0.9, 2.3)]);
        c.team();
        c.slab(0.85, 0.89, &[(-0.7, 2.0), (0.3, 2.0), (0.38, 2.32), (-0.55, 2.32)]);
        c.paint(orange());
        c.turned(v(0.86, 2.4, 0.05), Vec3::X, &[(0.0, 0.24), (0.07, 0.22), (0.08, 0.1)], 14);
    });
    c.paint(slate());
    c.cuboid(v(0.0, 2.2, -1.1), v(1.1, 0.55, 0.7));
    grille(c, v(0.0, 2.48, -1.1), 0.9, 0.55, 5, dark());
    // The small ball on the roof that shoots missiles down.
    c.paint(pale());
    c.turned(v(0.0, 2.5, -1.62), Vec3::Y, &[(-0.5, 0.16), (0.1, 0.14), (0.14, 0.2), (0.34, 0.2), (0.46, 0.08)], 12);
    c.glow();
    c.turned(v(0.0, 2.72, -1.44), Vec3::Z, &[(0.0, 0.08), (0.05, 0.06)], 8);
    c.moving(Motion::Barrel { pivot: ring, trunnion: v(0.0, 2.4, 0.05) });
    c.paint(slate());
    c.turned(v(0.0, 2.4, -0.65), Vec3::Z, &[(0.0, 0.2), (0.1, 0.36), (0.9, 0.36), (1.0, 0.3), (1.8, 0.24)], 18);
    c.paint(pale());
    for k in 0..if c.far { 0 } else { 4 } {
        c.turned(v(0.0, 2.4, 0.4 + k as f32 * 0.24), Vec3::Z, &[(0.0, 0.36), (0.1, 0.36)], 18);
    }
    c.paint(grey());
    c.turned(
        v(0.0, 2.4, 1.1),
        Vec3::Z,
        &[(0.0, 0.26), (0.12, 0.42), (0.62, 0.46), (0.66, 0.42), (0.6, 0.36), (0.5, 0.0)],
        20,
    );
    c.glow();
    c.turned(v(0.0, 2.4, 1.61), Vec3::Z, &[(0.0, 0.33), (0.05, 0.2), (0.06, 0.0)], 18);
    gunmetal(c);
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0 + 0.5;
        c.rod(v(a.cos() * 0.44, 2.4 + a.sin() * 0.44, 1.4), v(a.cos() * 0.3, 2.4 + a.sin() * 0.3, 2.25), 0.035, 6);
    }
    c.turned(v(0.0, 2.4, 2.2), Vec3::Z, &[(0.0, 0.33), (0.08, 0.33), (0.08, 0.26), (0.0, 0.26), (0.0, 0.33)], 16);
    finish()
}

/// The tracked hull under the EU's beam tanks.
fn hull(c: &mut Clay) {
    tracks(
        c,
        &Tracks {
            x: 1.38,
            width: 0.58,
            r: 0.34,
            zs: &[-2.0, -1.2, -0.4, 0.4, 1.2, 2.0],
            ends: &[(2.75, 0.72, 0.3), (-2.75, 0.72, 0.3)],
            disc: slate(),
        },
    );
    c.bevel = 0.05;
    c.paint(slate());
    c.slab(-1.05, 1.05, &[(-3.0, 0.45), (2.3, 0.42), (2.95, 0.85), (-3.1, 0.95)]);
    c.paint(grey());
    c.slab(-1.68, 1.68, &[(-3.15, 0.98), (2.75, 0.98), (3.05, 1.06), (1.45, 1.4), (-3.15, 1.4)]);
    c.both(|c| {
        c.paint(pale());
        for k in 0..5 {
            let z = 2.45 - k as f32 * 1.06;
            c.slab(1.69, 1.79, &[(z - 1.0, 0.78), (z - 0.06, 0.78), (z, 1.32), (z - 1.0, 1.32)]);
        }
        headlight(c, v(1.25, 1.18, 2.75), 0.1, slate());
        c.paint(orange());
        c.cuboid(v(1.35, 1.2, -3.17), v(0.3, 0.14, 0.05));
    });
    hatch(c, v(0.0, 1.38, 1.3), 0.26, pale());
    // Plates let into the glacis and a splash board across it, the crew's kit on the deck.
    c.set(v(0.0, 1.24, 2.22), turn(0.0, 0.212, 0.0), |c| {
        c.both(|c| {
            c.paint(pale()).cuboid(v(0.62, 0.02, 0.1), v(0.85, 0.08, 1.05));
            c.paint(orange());
            c.set(v(0.62, 0.065, 0.1), FLAT, |c| {
                c.mark(&[(-0.3, 0.05), (0.0, 0.3), (0.3, 0.05), (0.3, -0.12), (0.0, 0.13), (-0.3, -0.12)])
            });
        });
        c.paint(slate());
        c.set(v(0.0, 0.1, -0.52), FLAT, |c| c.both(|c| c.cuboid(v(0.62, 0.0, 0.0), v(1.1, 0.2, 0.06))));
    });
    c.both(|c| {
        c.paint(slate());
        c.cuboid(v(1.35, 1.5, 1.05), v(0.5, 0.22, 0.62));
        gunmetal(c).cuboid(v(1.35, 1.52, 1.38), v(0.12, 0.1, 0.05));
    });
}

/// The assault carrier: heavier than the other, angular, eight wheels, launchers either side of a
/// tall sight.
pub(super) fn assault_apc(c: &mut Clay) -> Finish {
    carrier(c, 1.36, &[2.2, 0.95, -0.75, -2.0], 0.5, -3.15, 3.25, 2.05);
    c.both(|c| {
        c.paint(pale());
        for (k, z) in [1.45, 0.3, -0.95, -2.2].into_iter().enumerate() {
            c.set(v(1.3, 1.62, z), turn(0.0, 0.0, 0.25), |c| {
                if k == 2 {
                    c.team()
                } else {
                    c.paint(pale())
                };
                c.cuboid(Vec3::ZERO, v(0.09, 0.62, if k == 0 { 0.8 } else { 1.05 }));
                gunmetal(c).cuboid(v(0.07, 0.12, 0.0), v(0.06, 0.09, 0.3));
            });
        }
        grille(c, v(0.72, 2.06, 1.05), 0.55, 0.75, 6, slate());
        hatch(c, v(0.55, 2.05, -2.35), 0.3, pale());
        smoke(c, v(0.86, 1.98, 1.75), 3, slate());
    });
    glass(c);
    c.set(v(0.0, 1.74, 2.55), turn(0.0, -0.96, 0.0), |c| {
        for x in [-0.4, 0.0, 0.4] {
            c.cuboid(v(x, 0.0, 0.03), v(0.34, 0.34, 0.06));
        }
    });
    aerial(c, v(-0.95, 2.05, -1.5), 1.5);
    let ring = v(0.0, 2.08, -0.55);
    c.paint(dark());
    c.turned(ring - Vec3::Y * 0.06, Vec3::Y, &[(0.0, 0.88), (0.14, 0.85)], 22);
    c.moving(Motion::Turret(ring));
    c.paint(grey());
    c.plan_both(2.16, 2.62, 0.14, &[(0.28, 0.85), (0.62, 0.45), (0.68, -0.6), (0.4, -0.95)]);
    // The designator: a mast with a square eye, a red lens in it.
    c.paint(slate());
    c.turned(v(0.0, 2.6, -0.95), Vec3::Y, &[(0.0, 0.2), (0.1, 0.12), (0.5, 0.1)], 10);
    c.paint(pale());
    c.cuboid(v(0.0, 3.25, -0.92), v(0.5, 0.42, 0.5));
    glass(c);
    c.cuboid(v(-0.1, 3.27, -0.66), v(0.22, 0.24, 0.05));
    c.stuff(Slot::Paint, rgb(0.85, 0.07, 0.04), 0.0);
    c.turned(v(0.14, 3.27, -0.68), Vec3::Z, &[(0.0, 0.08), (0.05, 0.07), (0.06, 0.0)], 10);
    c.moving(Motion::Barrel { pivot: ring, trunnion: v(0.0, 2.55, -0.35) });
    c.both(|c| {
        // A box of two missiles on each shoulder.
        c.paint(pale());
        c.cuboid(v(0.95, 2.62, -0.2), v(0.42, 0.72, 1.5));
        c.paint(orange());
        c.cuboid(v(0.95, 2.62, -0.62), v(0.45, 0.75, 0.12));
        for y in [2.45, 2.8] {
            c.paint(dark());
            c.turned(v(0.95, y, 0.5), Vec3::Z, &[(0.0, 0.15), (0.1, 0.15), (0.1, 0.12), (0.02, 0.11), (0.02, 0.0)], 12);
            c.paint(pale() * 1.1);
            c.turned(v(0.95, y, 0.4), Vec3::Z, &[(0.0, 0.1), (0.1, 0.09), (0.17, 0.0)], 10);
        }
    });
    gunmetal(c);
    c.turned(v(0.0, 2.4, 0.3), Vec3::Z, &[(0.0, 0.1), (0.4, 0.1), (0.42, 0.05), (1.3, 0.045)], 8);
    finish()
}

/// The microwave tank: a broad shallow dish on a boom over a deck of transformers, waveguides up
/// its back.
pub(super) fn railgun(c: &mut Clay) -> Finish {
    hull(c);
    c.both(|c| {
        // Ribbed transformers stood along the deck.
        for z in [0.2, -2.35] {
            c.paint(slate());
            c.cuboid(v(1.2, 1.72, z), v(0.72, 0.62, 0.95));
            c.metal(rgb(0.42, 0.33, 0.2));
            for k in 0..4 {
                c.cuboid(v(1.2, 1.72, z - 0.36 + k as f32 * 0.24), v(0.82, 0.68, 0.07));
            }
            c.paint(bone_white());
            for x in [1.0, 1.4] {
                c.turned(
                    v(x, 2.02, z),
                    Vec3::Y,
                    &[(0.0, 0.1), (0.06, 0.06), (0.1, 0.1), (0.16, 0.06), (0.2, 0.1), (0.28, 0.03)],
                    9,
                );
            }
        }
        gunmetal(c);
        c.wire(&[v(1.0, 2.28, 0.2), v(1.05, 2.42, -1.0), v(1.0, 2.28, -2.35)], 0.03, 5);
    });
    let ring = v(0.0, 1.44, -1.0);
    c.paint(dark());
    c.turned(ring - Vec3::Y * 0.06, Vec3::Y, &[(0.0, 0.82), (0.18, 0.78)], 22);
    c.moving(Motion::Turret(ring));
    c.paint(grey());
    c.plan_both(1.56, 2.15, 0.16, &[(0.4, 0.0), (0.72, -0.4), (0.72, -1.55), (0.45, -1.9)]);
    c.team();
    c.both(|c| c.set(v(0.66, 1.9, -1.0), turn(0.0, 0.0, 0.26), |c| c.cuboid(Vec3::ZERO, v(0.06, 0.3, 0.9))));
    c.paint(slate());
    c.both(|c| c.slab(0.32, 0.5, &[(-1.5, 2.1), (-0.7, 2.1), (-0.75, 2.85), (-1.15, 2.85)]));
    c.moving(Motion::Barrel { pivot: ring, trunnion: v(0.0, 2.7, -0.95) });
    c.paint(orange());
    c.turned(v(-0.36, 2.7, -0.95), Vec3::X, &[(0.0, 0.2), (0.72, 0.2)], 12);
    // The waveguide, square and flanged, out to the back of the dish.
    c.paint(pale());
    c.cuboid(v(0.0, 2.7, -0.75), v(0.3, 0.34, 1.7));
    c.paint(slate());
    for z in [-1.5, -1.0, -0.45] {
        c.cuboid(v(0.0, 2.7, z), v(0.42, 0.46, 0.07));
    }
    c.paint(pale());
    c.turned(
        v(0.0, 2.7, 0.0),
        Vec3::Z,
        &[
            (0.0, 0.2),
            (0.05, 0.62),
            (0.2, 1.05),
            (0.42, 1.35),
            (0.5, 1.38),
            (0.47, 1.3),
            (0.26, 0.95),
            (0.14, 0.5),
            (0.12, 0.0),
        ],
        28,
    );
    c.metal(rgb(0.42, 0.33, 0.2));
    for (z, r) in [(0.17, 0.5), (0.29, 0.92)] {
        c.turned(
            v(0.0, 2.7, z),
            Vec3::Z,
            &[(0.0, r + 0.03), (0.03, r + 0.03), (0.03, r - 0.03), (0.0, r - 0.03), (0.0, r + 0.03)],
            24,
        );
    }
    // The horn at its focus on three struts.
    gunmetal(c);
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0 + PI / 2.0;
        c.rod(v(a.cos() * 1.32, 2.7 + a.sin() * 1.32, 0.44), v(a.cos() * 0.12, 2.7 + a.sin() * 0.12, 1.25), 0.035, 6);
    }
    c.paint(slate());
    c.turned(v(0.0, 2.7, 0.95), Vec3::Z, &[(0.0, 0.24), (0.1, 0.18), (0.32, 0.15), (0.5, 0.05)], 12);
    c.glow();
    c.turned(v(0.0, 2.7, 0.92), Vec3::Z, &[(0.0, 0.0), (0.0, 0.17), (0.03, 0.2)], 12);
    finish()
}

/// Glazed porcelain.
fn bone_white() -> Vec3 {
    rgb(0.74, 0.73, 0.68)
}

/// The sentry: an unmanned tracked thing no higher than a man's chest, eyes on a stalk.
pub(super) fn sentry(c: &mut Clay) -> Finish {
    tracks(
        c,
        &Tracks {
            x: 0.88,
            width: 0.46,
            r: 0.26,
            zs: &[-0.95, -0.3, 0.35, 1.0],
            ends: &[(1.6, 0.66, 0.24), (-1.55, 0.6, 0.24)],
            disc: slate(),
        },
    );
    c.bevel = 0.045;
    c.paint(slate());
    c.slab(-0.64, 0.64, &[(-1.75, 0.35), (1.4, 0.35), (1.75, 0.7), (-1.8, 0.75)]);
    c.paint(grey());
    c.slab(-0.68, 0.68, &[(-1.8, 0.74), (1.75, 0.68), (1.85, 0.78), (0.75, 1.12), (-1.8, 1.12)]);
    c.both(|c| {
        c.paint(pale());
        c.slab(1.02, 1.14, &[(-1.3, 0.62), (1.05, 0.62), (1.3, 0.98), (-1.35, 0.98)]);
        c.cuboid(v(0.88, 1.0, -0.1), v(0.5, 0.06, 2.6));
        c.paint(orange());
        c.slab(1.13, 1.16, &[(0.4, 0.68), (0.62, 0.68), (0.8, 0.92), (0.58, 0.92)]);
        headlight(c, v(0.42, 0.95, 1.4), 0.09, slate());
        // Folded legs of the ground sensors on the tail.
        c.paint(slate());
        c.turned(v(0.4, 0.95, -1.95), Vec3::Y, &[(0.0, 0.1), (0.5, 0.1), (0.55, 0.05)], 8);
    });
    grille(c, v(0.0, 1.13, -1.35), 0.9, 0.55, 6, slate());
    c.team();
    c.set(v(0.0, 0.96, 1.33), turn(0.0, 0.3, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.5, 0.05, 0.6)));
    aerial(c, v(-0.55, 1.12, -1.5), 1.2);
    let ring = v(0.0, 1.14, -0.25);
    c.paint(dark());
    c.turned(ring - Vec3::Y * 0.04, Vec3::Y, &[(0.0, 0.55), (0.1, 0.52), (0.12, 0.3)], 18);
    c.moving(Motion::Turret(ring));
    c.paint(pale());
    c.plan_both(1.24, 1.56, 0.1, &[(0.18, 0.35), (0.42, 0.1), (0.42, -0.45), (0.22, -0.65)]);
    c.paint(slate());
    c.turned(v(0.0, 1.55, -0.4), Vec3::Y, &[(0.0, 0.12), (0.45, 0.08)], 8);
    c.paint(pale());
    c.cuboid(v(0.0, 2.12, -0.36), v(0.62, 0.3, 0.32));
    c.both(|c| {
        glass(c);
        c.turned(v(0.17, 2.12, -0.21), Vec3::Z, &[(0.0, 0.11), (0.06, 0.1), (0.05, 0.0)], 12);
    });
    c.glow();
    c.cuboid(v(0.0, 2.29, -0.36), v(0.3, 0.05, 0.06));
    c.moving(Motion::Barrel { pivot: ring, trunnion: v(0.0, 1.4, 0.1) });
    gunmetal(c);
    c.both(|c| {
        c.cuboid(v(0.54, 1.4, 0.0), v(0.18, 0.26, 0.8));
        c.turned(
            v(0.54, 1.4, 0.35),
            Vec3::Z,
            &[(0.0, 0.07), (0.1, 0.045), (0.95, 0.04), (0.97, 0.065), (1.1, 0.065)],
            8,
        );
    });
    c.rod(v(-0.5, 1.4, 0.05), v(0.5, 1.4, 0.05), 0.07, 8);
    finish()
}
