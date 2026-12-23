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
