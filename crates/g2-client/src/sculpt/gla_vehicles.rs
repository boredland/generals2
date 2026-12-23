//! The GLA's vehicles: whatever ran, sand and rust, odd plates, everything tied on.

use super::kit::gla::*;
use super::kit::*;
use super::tanks::{hatch, headlight, turn, v};
use super::*;

/// A welded-on plate that matches nothing, standing upright facing `yaw`.
fn plate(c: &mut Clay, at: Vec3, yaw: f32, roll: f32, w: f32, h: f32, tint: Vec3) {
    c.set(at, turn(yaw, 0.0, roll), |c| {
        c.paint(tint).cuboid(Vec3::ZERO, v(w, h, 0.05));
        c.metal(rgb(0.3, 0.24, 0.18));
        for (a, b) in [(-0.42, -0.36), (0.42, -0.36), (-0.42, 0.36), (0.42, 0.36)] {
            c.cuboid(v(a * w, b * h, 0.03), v(0.07, 0.07, 0.05));
        }
    });
}

/// A load under a tarpaulin, `w` by `d`, tied down with rope.
fn tarp(c: &mut Clay, at: Vec3, w: f32, d: f32) {
    let (x, z) = (w / 2.0, d / 2.0);
    c.loft(
        &[at + v(-x, 0.0, -z), at + v(x, 0.0, -z), at + v(x, 0.0, z), at + v(-x, 0.0, z)],
        &[
            at + v(-x * 0.8, 0.34, -z * 0.7),
            at + v(x * 0.7, 0.42, -z * 0.75),
            at + v(x * 0.75, 0.36, z * 0.7),
            at + v(-x * 0.75, 0.3, z * 0.75),
        ],
    );
    c.matte(rgb(0.2, 0.16, 0.11));
    for s in [-0.4, 0.35] {
        let p = |a: f32, y: f32| at + v(s * w * (1.0 - y * 0.3), y, a * d);
        c.wire(&[p(-0.52, 0.0), p(-0.37, 0.4), p(0.37, 0.4), p(0.52, 0.0)], 0.03, 5);
    }
}

/// The technical: a battered pickup with a heavy machine gun in the bed.
pub(super) fn technical(c: &mut Clay) -> Finish {
    for z in [1.75, -1.6] {
        axle(c, 1.12, z, 0.46, 0.32, rust());
    }
    c.bevel = 0.05;
    c.paint(rust() * 0.6);
    c.cuboid(v(0.0, 0.62, 0.0), v(1.3, 0.22, 5.2));
    cab(c, 2.0, 0.0, 2.75, 0.62, 1.95, 1.3, tan(), rust());
    c.both(|c| {
        c.paint(sand());
        for z in [1.75, -1.6] {
            c.slab(
                0.9,
                1.17,
                &[
                    (z - 0.62, 0.72),
                    (z - 0.42, 0.98),
                    (z + 0.42, 0.98),
                    (z + 0.62, 0.72),
                    (z + 0.55, 1.05),
                    (z + 0.35, 1.14),
                    (z - 0.35, 1.14),
                    (z - 0.55, 1.05),
                ],
            );
        }
    });
    // One door off another truck, plates over the bonnet, a bull bar, a roof rack.
    plate(c, v(1.02, 0.95, 0.6), PI / 2.0, 0.0, 1.05, 0.6, blue());
    plate(c, v(-1.03, 1.0, 0.55), -PI / 2.0, 0.05, 1.1, 0.62, primer());
    c.paint(primer());
    c.set(v(0.3, 1.27, 2.1), turn(0.08, 0.1, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.9, 0.05, 0.8)));
    c.metal(rgb(0.2, 0.15, 0.11));
    c.wire(&[v(-0.8, 0.5, 2.95), v(-0.8, 1.25, 3.0), v(0.8, 1.25, 3.0), v(0.8, 0.5, 2.95)], 0.05, 6);
    c.wire(&[v(-0.8, 0.9, 3.0), v(0.8, 0.9, 3.0)], 0.04, 6);
    for z in [0.15, 0.95] {
        c.rod(v(-0.85, 2.05, z), v(0.85, 2.05, z), 0.035, 5);
    }
    c.team();
    c.lump(v(0.0, 2.18, 0.55), turn(PI / 2.0, 0.0, 0.0), v(0.5, 0.3, 1.5), 9);
    // The bed: plank floor, mismatched sides, sandbags against the cab.
    c.matte(rgb(0.36, 0.27, 0.17));
    c.cuboid(v(0.0, 0.85, -1.4), v(2.0, 0.12, 2.7));
    c.paint(sand());
    c.cuboid(v(0.98, 1.15, -1.4), v(0.08, 0.55, 2.7));
    c.paint(green());
    c.cuboid(v(-0.98, 1.18, -1.4), v(0.08, 0.6, 2.7));
    c.paint(rust());
    c.cuboid(v(0.0, 1.12, -2.75), v(1.95, 0.5, 0.08));
    bags(c, v(-0.55, 1.0, -0.32), 4, 11);
    c.paint(green());
    c.cuboid(v(0.7, 1.12, -2.35), v(0.4, 0.42, 0.5));
    c.paint(blue());
    drum(c, v(-0.68, 0.9, -2.35), Vec3::Y, 0.7, 0.24);
    aerial(c, v(-0.85, 1.4, -0.1), 1.8);
    // The gun on its post, with a split shield.
    let post = v(0.0, 0.9, -1.45);
    c.metal(rgb(0.18, 0.15, 0.12));
    c.turned(post, Vec3::Y, &[(0.0, 0.32), (0.08, 0.28), (0.1, 0.09), (0.95, 0.07)], 10);
    c.moving(Motion::Turret(post));
    c.paint(rust());
    for s in [-1.0, 1.0] {
        c.set(v(s * 0.36, 2.02, -1.05), turn(s * 0.18, -0.1, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.5, 0.75, 0.05)));
    }
    c.paint(green());
    c.cuboid(v(0.27, 1.95, -1.5), v(0.24, 0.28, 0.36));
    c.moving(Motion::Barrel { pivot: post, trunnion: v(0.0, 1.98, -1.45) });
    gunmetal(c);
    c.turned(
        v(0.0, 1.98, -1.95),
        Vec3::Z,
        &[(0.0, 0.1), (0.95, 0.1), (0.97, 0.05), (2.3, 0.045), (2.32, 0.085), (2.55, 0.085)],
        9,
    );
    c.cuboid(v(0.0, 1.98, -2.05), v(0.34, 0.06, 0.06));
    finish()
}

/// The gun truck: a flatbed lorry with four barrels on a scrap turntable.
pub(super) fn gun_truck(c: &mut Clay) -> Finish {
    for z in [2.0, -0.9, -2.0] {
        axle(c, 1.22, z, 0.5, 0.38, if z > 0.0 { blue() } else { rust() });
    }
    c.bevel = 0.05;
    c.paint(rust() * 0.6);
    c.cuboid(v(0.0, 0.8, -0.2), v(1.2, 0.3, 5.9));
    cab(c, 2.1, 1.0, 2.95, 0.82, 2.2, 0.75, green(), rust());
    plate(c, v(0.35, 1.72, 2.22), 0.0, 0.05, 1.0, 0.35, rust());
    plate(c, v(1.08, 1.2, 1.6), PI / 2.0, 0.04, 1.2, 0.65, tan());
    plate(c, v(-1.08, 1.2, 1.6), -PI / 2.0, -0.05, 1.2, 0.7, primer());
    c.team();
    c.cuboid(v(0.0, 2.23, 1.5), v(1.4, 0.05, 0.7));
    c.matte(rgb(0.36, 0.27, 0.17));
    c.cuboid(v(0.0, 1.05, -1.2), v(2.5, 0.16, 3.9));
    // Low sides in odd sheets.
    for (x, z, w, h, t) in [
        (1.27, 0.1, 1.2, 0.55, tan()),
        (1.27, -1.15, 1.2, 0.45, blue()),
        (1.27, -2.4, 1.2, 0.6, rust()),
        (-1.27, -0.2, 1.7, 0.5, primer()),
        (-1.27, -2.0, 1.8, 0.58, sand()),
    ] {
        plate(c, v(x, 1.3, z), PI / 2.0 * x.signum(), 0.03, w, h, t);
    }
    bags(c, v(-0.9, 1.2, 0.5), 6, 70);
    c.paint(primer());
    drum(c, v(0.9, 1.15, -2.8), Vec3::Y, 0.8, 0.26);
    c.paint(green());
    for k in 0..3 {
        c.cuboid(v(-0.95 + k as f32 * 0.3, 1.36, -2.85), v(0.24, 0.44, 0.36));
    }
    let ring = v(0.0, 1.15, -1.2);
    c.paint(rust());
    c.turned(ring, Vec3::Y, &[(0.0, 0.85), (0.14, 0.82), (0.16, 0.6)], 20);
    c.moving(Motion::Turret(ring));
    c.metal(rgb(0.2, 0.17, 0.14));
    c.both(|c| {
        c.slab(0.32, 0.42, &[(-1.75, 1.3), (-0.75, 1.3), (-0.95, 2.25), (-1.4, 2.25)]);
        // Seats for two gunners.
        c.matte(rgb(0.25, 0.18, 0.12)).cuboid(v(0.68, 1.65, -1.75), v(0.42, 0.1, 0.4));
        c.cuboid(v(0.68, 1.95, -1.98), v(0.42, 0.55, 0.08));
        c.metal(rgb(0.2, 0.17, 0.14)).rod(v(0.45, 1.35, -1.5), v(0.68, 1.62, -1.75), 0.05, 5);
        // The shield, a different sheet each side.
        c.paint(sand());
        c.set(v(0.82, 2.0, -0.62), turn(0.15, -0.15, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.6, 0.95, 0.05)));
    });
    c.team();
    c.set(v(0.0, 2.45, -0.72), turn(0.0, -0.15, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.9, 0.18, 0.06)));
    c.moving(Motion::Barrel { pivot: ring, trunnion: v(0.0, 2.05, -1.15) });
    c.both(|c| {
        for y in [1.86, 2.2] {
            gunmetal(c);
            c.cuboid(v(0.22, y, -1.35), v(0.17, 0.2, 1.0));
            c.turned(
                v(0.22, y, -0.9),
                Vec3::Z,
                &[(0.0, 0.085), (0.75, 0.08), (0.77, 0.045), (2.2, 0.04), (2.22, 0.07), (2.36, 0.095), (2.36, 0.05)],
                8,
            );
        }
        c.paint(green());
        c.cuboid(v(0.45, 2.03, -1.4), v(0.2, 0.42, 0.42));
    });
    finish()
}

/// The rocket buggy: a cage of tubes on fat tyres with a rack of rockets over the engine.
pub(super) fn buggy(c: &mut Clay) -> Finish {
    axle(c, 1.15, 1.85, 0.42, 0.28, rust());
    axle(c, 1.28, -1.5, 0.58, 0.46, blue());
    c.bevel = 0.04;
    c.paint(sand());
    c.slab(-0.62, 0.62, &[(-1.6, 0.5), (1.6, 0.5), (2.6, 0.75), (2.5, 0.92), (1.1, 1.05), (-1.6, 1.0)]);
    c.team();
    c.set(v(0.0, 1.01, 1.72), turn(0.0, 0.1, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.75, 0.05, 1.1)));
    // The cage.
    c.metal(rgb(0.36, 0.20, 0.11));
    c.both(|c| {
        c.wire(&[v(0.6, 0.95, 1.2), v(0.62, 1.9, 0.45), v(0.62, 1.95, -0.6), v(0.6, 1.0, -1.6)], 0.05, 6);
        c.wire(&[v(0.6, 0.6, 1.9), v(0.95, 0.65, 0.9), v(0.95, 0.65, -0.7), v(0.6, 0.7, -1.4)], 0.05, 6);
        c.rod(v(0.62, 1.95, -0.6), v(0.6, 0.9, 0.1), 0.035, 5);
        // Suspension arms and a coil each.
        c.rod(v(0.45, 0.7, 1.85), v(1.0, 0.45, 1.85), 0.05, 5);
        c.rod(v(0.45, 0.8, -1.5), v(1.0, 0.6, -1.5), 0.06, 5);
        c.paint(primer());
        c.turned(v(0.8, 0.5, 1.75), v(-0.35, 1.0, 0.0), &[(0.0, 0.08), (0.45, 0.08)], 8);
        c.turned(v(0.85, 0.65, -1.4), v(-0.35, 1.0, 0.0), &[(0.0, 0.09), (0.5, 0.09)], 8);
        headlight(c, v(0.4, 1.12, 2.15), 0.11, rust());
    });
    c.metal(rgb(0.36, 0.20, 0.11));
    for (y, z) in [(1.9, 0.45), (1.95, -0.6)] {
        c.rod(v(-0.62, y, z), v(0.62, y, z), 0.05, 6);
    }
    // Two seats and a driver hunched at the wheel.
    c.both(|c| {
        c.matte(rgb(0.24, 0.17, 0.12));
        c.cuboid(v(0.3, 1.05, -0.2), v(0.46, 0.14, 0.5));
        c.set(v(0.3, 1.4, -0.48), turn(0.0, -0.2, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.46, 0.65, 0.12)));
    });
    c.matte(rgb(0.45, 0.38, 0.26));
    c.lump(v(-0.3, 1.36, -0.2), turn(0.0, 0.25, 0.0), v(0.42, 0.62, 0.34), 9);
    c.team();
    c.lump(v(-0.3, 1.78, -0.12), FLAT, v(0.27, 0.3, 0.29), 9);
    c.matte(rgb(0.45, 0.38, 0.26));
    c.both(|c| c.rod(v(0.1, 1.5, -0.1), v(0.2, 1.25, 0.35), 0.06, 6));
    // The engine, all pipes.
    c.metal(rgb(0.3, 0.27, 0.24));
    c.cuboid(v(0.0, 1.1, -1.75), v(0.75, 0.55, 0.8));
    c.both(|c| {
        c.metal(rgb(0.36, 0.24, 0.16));
        c.wire(&[v(0.3, 1.3, -1.6), v(0.55, 1.35, -1.8), v(0.55, 1.3, -2.5), v(0.5, 1.5, -2.8)], 0.07, 7);
    });
    // The rack, three over three on a frame.
    let ring = v(0.0, 1.95, -1.3);
    c.moving(Motion::Turret(ring));
    c.paint(rust());
    c.turned(ring - Vec3::Y * 0.25, Vec3::Y, &[(0.0, 0.3), (0.2, 0.26)], 12);
    c.both(|c| c.slab(0.5, 0.58, &[(-1.7, 1.85), (-0.95, 1.85), (-1.1, 2.35), (-1.55, 2.35)]));
    c.moving(Motion::Barrel { pivot: ring, trunnion: v(0.0, 2.32, -1.3) });
    for row in 0..2 {
        for col in 0..3 {
            let at = v((col as f32 - 1.0) * 0.32, 2.2 + row as f32 * 0.32, -2.2);
            c.paint(if (row + col) % 2 == 0 { green() } else { sand() * 0.9 });
            c.turned(at, Vec3::Z, &[(0.0, 0.145), (1.9, 0.145), (1.9, 0.115), (1.7, 0.11)], 10);
            c.paint(primer());
            c.turned(at + Vec3::Z * 1.55, Vec3::Z, &[(0.0, 0.1), (0.35, 0.1), (0.62, 0.01)], 8);
        }
    }
    c.metal(rgb(0.25, 0.2, 0.15));
    for z in [-1.95, -0.75] {
        c.cuboid(v(0.0, 2.36, z), v(1.08, 0.74, 0.08));
    }
    finish()
}

/// The sprayer: a farm truck with a patched tank of something green.
pub(super) fn chemist(c: &mut Clay) -> Finish {
    let toxin = rgb(0.38, 0.62, 0.12);
    axle(c, 1.08, 1.8, 0.44, 0.3, rust());
    axle(c, 1.2, -1.35, 0.56, 0.42, primer());
    c.bevel = 0.05;
    c.paint(rust() * 0.6);
    c.cuboid(v(0.0, 0.75, -0.1), v(1.2, 0.26, 5.0));
    cab(c, 1.8, 0.75, 2.65, 0.75, 2.05, 0.8, blue(), rust());
    plate(c, v(0.0, 1.72, 1.95), 0.0, 0.0, 1.35, 0.22, rust());
    c.team();
    c.cuboid(v(0.0, 2.07, 1.15), v(1.2, 0.05, 0.55));
    // The tank: riveted hoops, a sight glass of the stuff, a hatch.
    c.paint(tan());
    c.turned(
        v(0.0, 1.72, -2.45),
        Vec3::Z,
        &[(0.0, 0.3), (0.14, 0.7), (0.34, 0.86), (2.55, 0.86), (2.75, 0.7), (2.89, 0.3)],
        20,
    );
    c.metal(rgb(0.33, 0.22, 0.14));
    for z in [-2.0, -1.05, -0.1] {
        c.turned(v(0.0, 1.72, z), Vec3::Z, &[(0.0, 0.885), (0.1, 0.885)], 20);
        c.cuboid(v(0.0, 1.0, z + 0.05), v(1.5, 0.5, 0.16));
    }
    c.paint(toxin);
    c.both(|c| {
        c.set(v(0.0, 1.72, -1.0), Quat::from_rotation_z(-0.95), |c| c.cuboid(v(0.0, 0.86, 0.0), v(0.3, 0.05, 1.5)))
    });
    c.set(v(0.0, 2.595, -1.52), FLAT, |c| c.mark(&[(0.0, 0.32), (0.3, -0.2), (-0.3, -0.2)]));
    c.paint(rust());
    c.turned(v(0.0, 2.52, -0.62), Vec3::Y, &[(0.0, 0.3), (0.14, 0.28), (0.18, 0.1)], 14);
    // Drums of more, lashed on behind, and hoses along the side.
    for x in [-0.62, 0.0, 0.62] {
        c.paint(if x == 0.0 { toxin * 0.8 } else { rust() });
        drum(c, v(x, 0.75, -2.85), Vec3::Y, 0.85, 0.27);
    }
    c.matte(rgb(0.12, 0.12, 0.1));
    c.wire(&[v(0.55, 1.1, -2.3), v(0.98, 0.95, -1.6), v(1.0, 1.0, 0.0), v(0.7, 1.6, 0.55), v(0.4, 2.2, 0.35)], 0.07, 7);
    // The nozzle on a swivel over the cab.
    let ring = v(0.0, 2.45, 0.2);
    c.paint(rust());
    c.turned(ring - Vec3::Y * 0.2, Vec3::Y, &[(0.0, 0.36), (0.2, 0.32), (0.22, 0.2)], 14);
    c.moving(Motion::Turret(ring));
    c.paint(primer());
    c.cuboid(ring + v(0.0, 0.22, 0.0), v(0.42, 0.42, 0.6));
    c.moving(Motion::Barrel { pivot: ring, trunnion: ring + v(0.0, 0.25, 0.2) });
    c.metal(rgb(0.24, 0.2, 0.16));
    c.turned(
        ring + v(0.0, 0.25, 0.25),
        Vec3::Z,
        &[(0.0, 0.13), (0.3, 0.13), (0.32, 0.08), (1.3, 0.075), (1.35, 0.14), (1.7, 0.22), (1.7, 0.18), (1.4, 0.08)],
        12,
    );
    c.paint(toxin);
    c.turned(ring + v(0.0, 0.25, 1.62), Vec3::Z, &[(0.0, 0.13), (0.02, 0.0)], 10);
    finish()
}

/// The combat cycle: a stripped motorbike with a rider and guns on the forks.
pub(super) fn cycle(c: &mut Clay) -> Finish {
    for (z, r) in [(1.25, 0.48), (-1.15, 0.5)] {
        c.axle(r, |c| {
            c.stuff(Slot::Paint, rgb(0.095, 0.092, 0.088), 0.0);
            c.turned(
                v(-0.13, r, z),
                Vec3::X,
                &[(0.0, r * 0.7), (0.02, r * 0.92), (0.08, r), (0.18, r), (0.24, r * 0.92), (0.26, r * 0.7)],
                18,
            );
            c.paint(rust());
            for k in 0..3 {
                c.set(v(0.0, r, z), Quat::from_rotation_x(k as f32 * PI / 3.0), |c| {
                    c.cuboid(Vec3::ZERO, v(0.06, r * 1.42, 0.07))
                });
            }
        });
    }
    c.speck = 0.25;
    // Frame, engine, tank, seat, exhausts.
    c.metal(rgb(0.3, 0.2, 0.13));
    c.both(|c| {
        c.wire(&[v(0.17, 0.5, -1.15), v(0.16, 0.55, -0.2), v(0.14, 0.6, 0.5), v(0.1, 1.15, 0.75)], 0.04, 5);
        c.rod(v(0.17, 0.48, 1.25), v(0.12, 1.3, 0.8), 0.045, 6);
        c.rod(v(0.05, 1.3, 0.78), v(0.42, 1.42, 0.55), 0.03, 5);
        c.metal(rgb(0.35, 0.28, 0.22));
        c.turned(v(0.2, 0.55, 0.1), v(0.05, 0.12, -1.0), &[(0.0, 0.06), (0.7, 0.06), (0.72, 0.09), (1.5, 0.1)], 8);
        // Saddle boxes and a gun either side of the fork.
        c.paint(green());
        c.cuboid(v(0.42, 0.85, -0.95), v(0.3, 0.45, 0.65));
        c.paint(primer());
        c.cuboid(v(0.42, 1.09, -0.95), v(0.32, 0.05, 0.67));
        gunmetal(c);
        c.turned(
            v(0.3, 1.02, 0.6),
            Vec3::Z,
            &[(0.0, 0.08), (0.55, 0.08), (0.57, 0.04), (1.35, 0.035), (1.37, 0.06), (1.5, 0.06)],
            7,
        );
    });
    c.metal(rgb(0.32, 0.3, 0.27));
    c.cuboid(v(0.0, 0.62, 0.1), v(0.34, 0.45, 0.6));
    c.turned(v(0.0, 0.75, 0.2), v(0.0, 1.0, 0.45), &[(0.0, 0.13), (0.35, 0.13)], 8);
    c.team();
    c.lump(v(0.0, 1.05, 0.4), turn(0.0, 0.1, 0.0), v(0.36, 0.34, 0.8), 10);
    c.matte(rgb(0.2, 0.15, 0.11));
    c.cuboid(v(0.0, 0.98, -0.45), v(0.32, 0.12, 0.95));
    headlight(c, v(0.0, 1.2, 1.1), 0.12, rust());
    // The rider, leaning in: boots, legs, coat, arms, a wrapped head and goggles.
    let coat = rgb(0.36, 0.28, 0.19);
    c.both(|c| {
        c.matte(rgb(0.27, 0.25, 0.19));
        c.wire(&[v(0.13, 1.12, -0.4), v(0.3, 1.02, 0.18), v(0.25, 0.55, 0.05)], 0.1, 7);
        c.matte(rgb(0.13, 0.10, 0.08));
        c.lump(v(0.26, 0.46, 0.12), FLAT, v(0.15, 0.17, 0.34), 7);
        c.matte(coat);
        c.wire(&[v(0.2, 1.68, -0.18), v(0.38, 1.45, 0.15), v(0.4, 1.46, 0.5)], 0.075, 7);
    });
    c.lump(v(0.0, 1.42, -0.3), turn(0.0, 0.32, 0.0), v(0.44, 0.78, 0.36), 10);
    c.team();
    c.lump(v(0.0, 1.95, -0.06), FLAT, v(0.28, 0.32, 0.31), 10);
    c.lump(v(0.0, 1.74, -0.3), turn(0.0, -0.4, 0.0), v(0.2, 0.14, 0.62), 8);
    glass(c);
    c.cuboid(v(0.0, 1.98, 0.09), v(0.2, 0.08, 0.06));
    finish()
}

/// The shrapnel tank: a long scrap hull with a drum-fed gun as wide as it is short.
pub(super) fn shrapnel_tank(c: &mut Clay) -> Finish {
    tracks(
        c,
        &Tracks {
            x: 1.4,
            width: 0.6,
            r: 0.36,
            zs: &[-2.1, -1.28, -0.46, 0.36, 1.18, 2.0],
            ends: &[(2.85, 0.76, 0.3), (-2.9, 0.78, 0.33)],
            disc: sand() * 0.75,
        },
    );
    c.bevel = 0.05;
    c.paint(rust() * 0.8);
    c.slab(-1.05, 1.05, &[(-3.05, 0.5), (2.4, 0.45), (3.05, 0.95), (-3.2, 1.0)]);
    c.paint(sand());
    c.slab(-1.12, 1.12, &[(-3.25, 0.98), (3.05, 0.92), (3.12, 1.05), (1.8, 1.55), (-3.25, 1.5)]);
    c.both(|c| c.paint(sand() * 0.9).cuboid(v(1.42, 1.22, -0.1), v(0.66, 0.05, 5.7)));
    for (x, z, w, h, r, t) in [
        (1.78, 2.0, 1.3, 0.6, 0.04, rust()),
        (1.79, 0.65, 1.25, 0.52, -0.05, tan()),
        (1.78, -0.75, 1.4, 0.62, 0.03, green()),
        (1.79, -2.2, 1.2, 0.5, -0.03, rust()),
        (-1.78, 1.8, 1.7, 0.58, -0.04, blue()),
        (-1.79, 0.1, 1.5, 0.54, 0.05, primer()),
        (-1.78, -1.7, 1.8, 0.6, -0.03, tan()),
    ] {
        plate(c, v(x, 1.02, z), PI / 2.0 * x.signum(), r, w, h, t);
    }
    // A dozer-tooth ram at the nose and bags on the glacis.
    c.paint(rust());
    c.slab(-1.5, 1.5, &[(3.05, 0.45), (3.3, 0.4), (3.38, 1.02), (3.12, 1.08)]);
    c.metal(rgb(0.42, 0.36, 0.3));
    for k in 0..6 {
        let x = -1.25 + k as f32 * 0.5;
        c.loft(
            &[v(x - 0.16, 0.42, 3.3), v(x + 0.16, 0.42, 3.3), v(x + 0.16, 0.85, 3.34), v(x - 0.16, 0.85, 3.34)],
            &[v(x - 0.02, 0.58, 3.72), v(x + 0.02, 0.58, 3.72), v(x + 0.02, 0.63, 3.72), v(x - 0.02, 0.63, 3.72)],
        );
    }
    c.set(v(0.0, 1.32, 2.42), turn(0.0, 0.363, 0.0), |c| bags(c, v(-0.9, 0.0, 0.05), 6, 130));
    deck(c, 1.53, 1.35, -2.35, 2.1, sand(), rust());
    c.matte(rgb(0.43, 0.24, 0.17));
    c.lump(v(1.4, 1.42, -1.6), FLAT, v(0.5, 0.36, 1.5), 9);
    c.paint(blue());
    drum(c, v(-1.42, 1.5, -2.6), Vec3::Z, 0.95, 0.27);
    let ring = v(0.0, 1.55, -0.2);
    c.paint(rust());
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.15), (0.14, 1.12)], 24);
    c.moving(Motion::Turret(ring));
    let z = ring.z;
    c.paint(tan());
    c.plan_both(1.64, 2.4, 0.2, &[(0.75, z + 1.05), (1.2, z + 0.55), (1.25, z - 0.8), (0.8, z - 1.4)]);
    c.paint(sand());
    c.plan_both(2.39, 2.45, 0.02, &[(0.5, z + 0.7), (0.9, z + 0.3), (0.9, z - 0.7), (0.55, z - 1.05)]);
    plate(c, v(1.28, 2.0, z - 0.1), PI / 2.0, 0.05, 1.2, 0.6, green());
    plate(c, v(-1.28, 2.0, z - 0.15), -PI / 2.0, -0.04, 1.3, 0.62, blue());
    c.team();
    c.set(v(0.0, 2.45, z), FLAT, |c| c.mark(&[(-0.85, 0.32), (0.85, 0.22), (0.88, -0.12), (-0.88, -0.02)]));
    c.cuboid(v(0.0, 2.02, z - 1.36), v(1.3, 0.5, 0.1));
    hatch(c, v(-0.4, 2.45, z - 0.45), 0.27, rust());
    // The revolver drum that feeds it stands out of the roof.
    c.metal(rgb(0.27, 0.2, 0.15));
    c.turned(v(0.38, 2.42, z - 0.75), Vec3::Z, &[(0.0, 0.3), (0.06, 0.36), (0.6, 0.36), (0.66, 0.3)], 10);
    aerial(c, v(0.85, 2.35, z - 1.0), 1.7);
    let trunnion = v(0.0, 2.02, z + 0.85);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.paint(rust());
    c.tapered(1.68, [-0.55, 0.55, z + 0.8, z + 1.55], 2.38, [-0.48, 0.48, z + 0.8, z + 1.45]);
    c.paint(sand() * 0.85);
    c.turned(
        v(0.0, 2.02, z + 1.45),
        Vec3::Z,
        &[(0.0, 0.34), (0.2, 0.34), (0.24, 0.24), (1.4, 0.23), (1.75, 0.36), (2.1, 0.4), (2.1, 0.33), (1.7, 0.2)],
        16,
    );
    c.metal(rgb(0.24, 0.18, 0.13));
    for k in 0..3 {
        c.turned(v(0.0, 2.02, z + 1.85 + k as f32 * 0.32), Vec3::Z, &[(0.0, 0.275), (0.1, 0.275)], 16);
    }
    finish()
}

/// The radar van: a baker's van with its roof cut open for a home-made antenna.
pub(super) fn radar_van(c: &mut Clay) -> Finish {
    for z in [1.7, -1.6] {
        axle(c, 1.1, z, 0.45, 0.3, primer());
    }
    c.bevel = 0.06;
    c.paint(rust() * 0.6);
    c.cuboid(v(0.0, 0.6, 0.0), v(1.3, 0.22, 5.0));
    c.paint(blue());
    // One box from the windscreen back, the nose a stub.
    c.slab(
        -1.0,
        1.0,
        &[(-2.6, 0.62), (2.65, 0.62), (2.7, 1.15), (2.0, 1.3), (1.45, 2.15), (1.2, 2.25), (-2.55, 2.3), (-2.65, 1.2)],
    );
    glass(c);
    c.set(v(0.0, 1.74, 1.76), turn(0.0, -0.575, 0.0), |c| c.both(|c| c.cuboid(v(0.42, 0.0, 0.0), v(0.74, 0.72, 0.06))));
    c.both(|c| {
        glass(c).slab(0.98, 1.02, &[(0.55, 1.4), (1.75, 1.4), (1.35, 2.0), (0.55, 2.0)]);
        headlight(c, v(0.72, 0.98, 2.68), 0.12, rust());
        c.paint(rust());
        for z in [1.7, -1.6] {
            c.slab(
                0.95,
                1.12,
                &[(z - 0.62, 0.7), (z - 0.4, 1.0), (z + 0.4, 1.0), (z + 0.62, 0.7), (z + 0.5, 1.08), (z - 0.5, 1.08)],
            );
        }
    });
    c.paint(rust());
    c.cuboid(v(0.0, 0.62, 2.75), v(2.05, 0.22, 0.18));
    gunmetal(c);
    c.cuboid(v(0.0, 0.98, 2.69), v(0.9, 0.26, 0.05));
    plate(c, v(1.03, 1.55, -0.45), PI / 2.0, 0.03, 1.3, 0.8, tan());
    plate(c, v(-1.03, 1.45, -0.9), -PI / 2.0, -0.05, 1.5, 0.75, primer());
    plate(c, v(1.03, 1.35, -1.9), PI / 2.0, -0.06, 0.9, 0.6, rust());
    c.team();
    c.set(v(0.0, 2.29, 0.75), turn(0.0, 0.02, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.6, 0.06, 0.8)));
    // Sets and car batteries lashed on the roof, wires down through the back door.
    for k in 0..3 {
        c.paint([green(), rust(), sand()][k]);
        c.cuboid(v(-0.62, 2.45, 0.0 - k as f32 * 0.55), v(0.5, 0.34 - k as f32 * 0.05, 0.42));
        c.glow();
        c.cuboid(v(-0.36, 2.48, 0.0 - k as f32 * 0.55), v(0.04, 0.06, 0.14));
    }
    c.matte(rgb(0.12, 0.1, 0.09));
    c.wire(&[v(-0.6, 2.45, -1.3), v(-0.3, 2.5, -2.1), v(-0.2, 2.2, -2.72), v(-0.3, 1.5, -2.7)], 0.05, 6);
    c.wire(&[v(0.2, 2.4, -1.4), v(0.35, 2.45, -2.2), v(0.3, 2.0, -2.72), v(0.2, 1.4, -2.7)], 0.04, 6);
    c.paint(primer());
    drum(c, v(0.65, 2.28, -2.1), Vec3::Y, 0.6, 0.24);
    aerial(c, v(0.85, 2.25, 0.2), 1.9);
    let mast = v(0.15, 2.3, -0.75);
    c.metal(rgb(0.24, 0.18, 0.13));
    c.turned(mast, Vec3::Y, &[(0.0, 0.36), (0.1, 0.32), (0.12, 0.1), (0.95, 0.09)], 10);
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0;
        c.rod(mast + v(a.cos() * 0.55, 0.0, a.sin() * 0.55), mast + v(0.0, 0.7, 0.0), 0.035, 5);
    }
    // The antenna: a curved rack of bars, mended with mesh, on the axle of a lorry.
    c.moving(Motion::Spin { pivot: mast, rate: 1.1 });
    let at = mast + Vec3::Y * 1.1;
    c.metal(rgb(0.36, 0.25, 0.16));
    c.turned(at - Vec3::Y * 0.2, Vec3::Y, &[(0.0, 0.2), (0.22, 0.2)], 12);
    let bow = |t: f32, y: f32| at + v(t * 1.55, y, 0.42 * t * t - 0.12);
    for y in [0.1, 0.42, 0.74, 1.06] {
        c.wire(&[-1.0, -0.5, 0.0, 0.5, 1.0].map(|t| bow(t, y)), 0.035, 5);
    }
    for k in 0..9 {
        let t = k as f32 / 4.0 - 1.0;
        c.rod(bow(t, 0.02), bow(t, 1.14), 0.025, 5);
    }
    plate(c, bow(-0.72, 0.6), -0.45, 0.0, 0.62, 0.7, rust());
    plate(c, bow(0.45, 0.45), 0.3, 0.08, 0.5, 0.45, green());
    c.metal(rgb(0.24, 0.18, 0.13));
    c.rod(at, at + v(0.0, 0.5, 1.15), 0.045, 6);
    c.paint(primer());
    c.cuboid(at + v(0.0, 0.54, 1.15), v(0.5, 0.18, 0.16));
    c.moving(Motion::Still);
    finish()
}

/// A city bus's body, windows and all, from `z0` to `z1`: `whole` with its glass and paint, or
/// burnt out.
pub(super) fn bus_body(c: &mut Clay, whole: bool) {
    let (hide, roof) = if whole { (tan(), sand()) } else { (rust() * 0.55, rust() * 0.4) };
    c.bevel = 0.06;
    c.paint(rust() * 0.5);
    c.cuboid(v(0.0, 0.7, 0.0), v(1.7, 0.24, 6.4));
    c.paint(hide);
    c.slab(-1.15, 1.15, &[(-3.4, 0.65), (3.35, 0.65), (3.45, 1.0), (3.4, 1.62), (-3.45, 1.62)]);
    c.paint(roof);
    c.slab(-1.13, 1.13, &[(-3.4, 2.3), (3.3, 2.3), (3.2, 2.52), (2.9, 2.6), (-3.2, 2.6), (-3.4, 2.5)]);
    c.both(|c| {
        c.paint(hide);
        for k in 0..7 {
            c.cuboid(v(1.08, 1.96, -3.3 + k as f32 * 1.09), v(0.12, 0.72, 0.16));
        }
        c.cuboid(v(0.98, 1.96, 3.26), v(0.2, 0.72, 0.14));
    });
    c.cuboid(v(0.0, 1.96, 3.3), v(0.1, 0.72, 0.1));
    // Seats inside, seen through the holes.
    c.matte(rgb(0.13, 0.11, 0.1));
    c.cuboid(v(0.0, 1.66, 0.0), v(2.1, 0.1, 6.4));
}

/// The battle bus: a city bus under a coat of scrap, a barricade on its roof and a ram before it.
pub(super) fn battle_bus(c: &mut Clay) -> Finish {
    for z in [2.2, -2.15] {
        axle(c, 1.24, z, 0.52, 0.36, rust());
    }
    bus_body(c, true);
    glass(c);
    c.set(v(0.0, 1.98, 3.36), turn(0.0, -0.05, 0.0), |c| c.both(|c| c.cuboid(v(0.5, 0.0, 0.0), v(0.86, 0.58, 0.05))));
    c.both(|c| {
        c.stuff(Slot::Paint, rgb(0.08, 0.1, 0.11), 0.0);
        c.cuboid(v(1.04, 1.96, 2.7), v(0.05, 0.6, 0.85));
        headlight(c, v(0.88, 1.25, 3.44), 0.12, rust());
        c.paint(rust());
        for z in [2.2, -2.15] {
            c.slab(
                1.1,
                1.27,
                &[(z - 0.75, 0.75), (z - 0.5, 1.1), (z + 0.5, 1.1), (z + 0.75, 0.75), (z + 0.6, 1.2), (z - 0.6, 1.2)],
            );
        }
    });
    // Sheets over the windows with slits left between, no two alike.
    for (k, (x, z, y, w, h, t)) in [
        (1.2, 1.4, 1.5, 1.15, 0.95, primer()),
        (1.2, 0.2, 1.62, 1.1, 0.8, blue()),
        (1.2, -0.95, 1.45, 1.05, 1.0, rust()),
        (1.2, -2.9, 1.65, 0.95, 0.85, green()),
        (-1.2, 1.35, 1.62, 1.2, 0.85, green()),
        (-1.2, 0.1, 1.48, 1.1, 1.0, sand()),
        (-1.2, -1.05, 1.6, 1.05, 0.8, primer()),
        (-1.2, -2.9, 1.5, 0.95, 0.95, blue()),
    ]
    .into_iter()
    .enumerate()
    {
        let tilt = 0.1 * (scatter(120 + k as u32) - 0.5);
        plate(c, v(x, y, z), PI / 2.0 * f32::signum(x), tilt, w, h, t);
    }
    // The ram: a wedge of rails and a plate, teeth along its foot.
    c.metal(rgb(0.46, 0.36, 0.27));
    c.both(|c| {
        c.set(v(0.55, 0.78, 3.7), turn(0.45, -0.25, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.3, 0.75, 0.1)));
        c.rod(v(0.85, 0.75, 3.2), v(0.85, 0.75, 3.65), 0.07, 6);
        for k in 0..3 {
            let x = 0.25 + k as f32 * 0.36;
            c.set(v(x, 0.42, 3.92 - x * 0.48), turn(0.45, 0.35, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.12, 0.12, 0.42)));
        }
    });
    // On the roof: rails, a nest of bags, luggage, a spare wheel.
    c.metal(rgb(0.24, 0.18, 0.13));
    c.both(|c| {
        c.wire(&[v(1.0, 2.6, 2.6), v(1.02, 3.0, 2.55), v(1.02, 3.0, -3.0), v(1.0, 2.6, -3.05)], 0.04, 5);
        for z in [1.2, -0.2, -1.6] {
            c.rod(v(1.02, 2.58, z), v(1.02, 3.0, z), 0.035, 5);
        }
    });
    bags(c, v(-0.72, 2.6, 2.3), 5, 130);
    bags(c, v(-0.72, 2.6, 0.2), 5, 150);
    c.team();
    tarp(c, v(0.0, 2.6, -1.0), 1.7, 0.95);
    c.paint(green());
    c.cuboid(v(-0.5, 2.78, -2.1), v(0.7, 0.4, 0.6));
    c.paint(primer());
    c.cuboid(v(0.4, 2.76, -2.0), v(0.6, 0.34, 0.8));
    c.matte(rgb(0.11, 0.1, 0.1));
    c.turned(
        v(0.3, 2.62, -2.75),
        Vec3::Y,
        &[(0.0, 0.32), (0.04, 0.42), (0.26, 0.42), (0.3, 0.32), (0.3, 0.2), (0.2, 0.18)],
        14,
    );
    plate(c, v(0.0, 2.85, 2.5), 0.0, 0.03, 1.5, 0.5, rust());
    aerial(c, v(-0.9, 2.6, -2.9), 1.7);
    finish()
}

/// The bomb truck: a box van sat on its axles under a load of drums, wired together.
pub(super) fn bomb_truck(c: &mut Clay) -> Finish {
    for z in [2.0, -1.2, -2.2] {
        axle(c, 1.2, z, 0.5, 0.38, if z < -2.0 { primer() } else { rust() });
    }
    c.bevel = 0.05;
    c.paint(rust() * 0.6);
    c.cuboid(v(0.0, 0.78, -0.2), v(1.2, 0.3, 6.0));
    cab(c, 2.05, 1.05, 3.05, 0.8, 2.2, 0.85, sand(), rust());
    plate(c, v(0.0, 1.62, 2.28), 0.0, 0.0, 1.5, 0.3, rust());
    plate(c, v(1.05, 1.15, 1.75), PI / 2.0, 0.05, 1.3, 0.6, green());
    c.matte(rgb(0.36, 0.27, 0.17));
    c.cuboid(v(0.0, 1.02, -1.15), v(2.5, 0.16, 4.1));
    // Hoops and half a tilt, thrown back off the load.
    c.metal(rgb(0.24, 0.18, 0.13));
    for z in [0.75, -0.55, -1.85, -3.1] {
        c.wire(
            &[
                v(-1.18, 1.05, z),
                v(-1.18, 2.3, z),
                v(-0.7, 2.75, z),
                v(0.7, 2.75, z),
                v(1.18, 2.3, z),
                v(1.18, 1.05, z),
            ],
            0.04,
            6,
        );
    }
    c.team();
    c.slab(-0.76, 0.76, &[(-3.15, 2.76), (-1.85, 2.76), (-1.75, 2.84), (-3.15, 2.82)]);
    c.matte(rgb(0.42, 0.36, 0.24));
    c.both(|c| c.set(v(0.97, 2.53, -2.5), turn(0.0, 0.0, -0.75), |c| c.cuboid(Vec3::ZERO, v(0.68, 0.06, 1.35))));
    c.lump(v(0.0, 2.8, -1.55), FLAT, v(1.7, 0.26, 0.5), 10);
    // Low boards so the load shows.
    for (x, z, w, t) in
        [(1.26, 0.0, 1.7, blue()), (1.26, -2.1, 2.0, tan()), (-1.26, -0.2, 2.0, primer()), (-1.26, -2.3, 1.7, green())]
    {
        plate(c, v(x, 1.3, z), PI / 2.0 * f32::signum(x), 0.02, w, 0.45, t);
    }
    // Drums in two courses, two old shells among them.
    for k in 0..15u32 {
        let (row, col) = (k / 3, k % 3);
        let up = 0.02 * scatter(170 + k);
        c.paint([primer(), rust(), green(), blue()][(scatter(180 + k) * 3.99) as usize]);
        drum(c, v((col as f32 - 1.0) * 0.68, 1.1 + up, 0.55 - row as f32 * 0.68), Vec3::Y, 0.82, 0.3);
    }
    for k in 0..4u32 {
        c.paint(if k % 2 == 0 { primer() } else { rgb(0.62, 0.45, 0.1) });
        drum(c, v(0.36 * if k % 2 == 0 { 1.0 } else { -1.0 }, 1.95, 0.1 - k as f32 * 0.42), Vec3::Y, 0.55, 0.26);
    }
    c.paint(green() * 0.8);
    c.turned(v(0.3, 2.15, -2.95), Vec3::Z, &[(0.0, 0.1), (0.1, 0.22), (1.0, 0.24), (1.5, 0.05)], 12);
    // Charges and a timer with its wires, red on everything.
    c.stuff(Slot::Paint, rgb(0.6, 0.06, 0.04), 0.1);
    c.wire(
        &[v(0.4, 2.55, 0.1), v(0.1, 2.6, -0.2), v(-0.35, 2.55, -0.35), v(0.1, 2.62, -0.7), v(0.35, 2.55, -0.75)],
        0.035,
        5,
    );
    c.wire(&[v(0.0, 2.05, 0.75), v(0.1, 2.25, 1.0), v(0.3, 2.3, 1.2), v(0.45, 2.05, 1.05)], 0.035, 5);
    c.paint(rust());
    c.cuboid(v(0.0, 2.2, 0.62), v(0.5, 0.34, 0.24));
    c.glow();
    c.cuboid(v(0.0, 2.24, 0.75), v(0.3, 0.1, 0.03));
    aerial(c, v(-0.85, 2.2, 1.2), 1.5);
    finish()
}

/// The rocket launcher: a lorry with one tall missile laid on a rail over its cab.
pub(super) fn artillery(c: &mut Clay) -> Finish {
    for z in [1.95, -0.85, -1.95] {
        axle(c, 1.18, z, 0.5, 0.36, rust());
    }
    c.bevel = 0.05;
    c.paint(rust() * 0.6);
    c.cuboid(v(0.0, 0.8, -0.15), v(1.2, 0.3, 5.5));
    // A low cab on one side only, the missile's nose lying past it.
    c.within(Affine3A::from_translation(v(-0.55, 0.0, 0.0)), |c| {
        cab(c, 1.15, 1.05, 2.8, 0.82, 1.95, 0.5, green(), rust());
    });
    c.paint(sand());
    c.cuboid(v(0.65, 1.1, 1.95), v(0.95, 0.55, 1.5));
    plate(c, v(0.65, 1.15, 2.74), 0.0, 0.03, 0.85, 0.5, primer());
    headlight(c, v(0.8, 1.0, 2.82), 0.1, rust());
    plate(c, v(1.16, 1.1, 1.9), PI / 2.0, -0.04, 1.3, 0.5, blue());
    c.matte(rgb(0.36, 0.27, 0.17));
    c.cuboid(v(0.0, 1.03, -1.0), v(2.35, 0.16, 3.6));
    c.both(|c| {
        c.paint(rust());
        c.cuboid(v(1.12, 0.9, 0.45), v(0.24, 0.45, 0.8));
        gunmetal(c).rod(v(1.12, 1.0, -2.75), v(1.12, 0.35, -2.75), 0.07, 8);
        c.turned(v(1.12, 0.3, -2.75), Vec3::Y, &[(0.0, 0.22), (0.1, 0.16)], 10);
    });
    c.paint(primer());
    drum(c, v(-0.88, 1.12, -0.15), Vec3::Y, 0.7, 0.24);
    c.paint(tan());
    drum(c, v(-0.88, 1.12, -0.7), Vec3::Y, 0.7, 0.24);
    bags(c, v(-0.9, 1.1, -2.6), 3, 200);
    let ring = v(0.15, 1.12, -1.3);
    c.metal(rgb(0.26, 0.2, 0.15));
    c.turned(ring, Vec3::Y, &[(0.0, 0.72), (0.12, 0.7), (0.14, 0.5)], 18);
    c.moving(Motion::Turret(ring));
    c.paint(rust());
    c.both(|c| {
        c.set(v(0.15, 0.0, 0.0), FLAT, |c| {
            c.slab(0.34, 0.46, &[(-1.85, 1.24), (-0.75, 1.24), (-1.05, 2.1), (-1.5, 2.1)])
        })
    });
    c.metal(rgb(0.5, 0.48, 0.44));
    c.rod(ring + v(0.0, 0.15, 0.55), ring + v(0.0, 0.8, 1.2), 0.08, 8);
    let trunnion = ring + v(0.0, 0.85, 0.0);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    let y = trunnion.y;
    // The rail: two girders laced together.
    c.metal(rgb(0.3, 0.2, 0.14));
    for x in [-0.2, 0.2] {
        c.cuboid(v(0.15 + x, y + 0.05, 0.05), v(0.1, 0.18, 4.6));
    }
    for k in 0..7 {
        c.cuboid(v(0.15, y + 0.05, -2.0 + k as f32 * 0.68), v(0.42, 0.1, 0.1));
    }
    c.paint(tan());
    let m = y + 0.52;
    c.turned(
        v(0.15, m, -2.15),
        Vec3::Z,
        &[(0.0, 0.26), (0.12, 0.34), (3.3, 0.34), (3.75, 0.28), (4.4, 0.13), (4.75, 0.0)],
        18,
    );
    c.paint(primer());
    c.turned(v(0.15, m, 0.85), Vec3::Z, &[(0.0, 0.355), (0.3, 0.355)], 18);
    c.team();
    c.turned(v(0.15, m, -0.9), Vec3::Z, &[(0.0, 0.35), (0.7, 0.35)], 18);
    c.paint(rust());
    for k in 0..4 {
        c.set(v(0.15, m, -1.8), Quat::from_rotation_z(PI / 4.0 + k as f32 * PI / 2.0), |c| {
            c.slab(-0.03, 0.03, &[(-0.4, 0.3), (0.55, 0.3), (-0.05, 0.78), (-0.4, 0.78)]);
        });
    }
    c.matte(rgb(0.07, 0.06, 0.06));
    c.turned(v(0.15, m, -2.3), Vec3::Z, &[(0.0, 0.24), (0.2, 0.17)], 12);
    finish()
}

/// What is left of the battle bus: the burnt body down on its rims, barricaded where it stopped.
pub(super) fn bus_wreck(c: &mut Clay) -> Finish {
    c.within(Affine3A::from_rotation_translation(turn(0.0, 0.03, 0.05), v(0.0, -0.42, 0.0)), |c| {
        bus_body(c, false);
        c.metal(rgb(0.2, 0.14, 0.1));
        for (x, z) in [(1.0, 2.2), (-1.0, 2.2), (1.0, -2.15), (-1.0, -2.15)] {
            c.turned(
                v(x - 0.12, 0.7, z),
                Vec3::X,
                &[(0.0, 0.32), (0.06, 0.24), (0.2, 0.24), (0.26, 0.32), (0.26, 0.1)],
                12,
            );
        }
        for (k, (x, z, w, t)) in [
            (1.2, 1.3, 1.1, primer()),
            (1.2, -0.9, 1.3, rust()),
            (1.2, -2.8, 0.9, green()),
            (-1.2, 0.3, 1.4, rust()),
            (-1.2, -1.9, 1.1, blue()),
        ]
        .into_iter()
        .enumerate()
        {
            let tilt = 0.24 * (scatter(220 + k as u32) - 0.5);
            plate(c, v(x, 1.45, z), PI / 2.0 * f32::signum(x), tilt, w, 0.8, t * 0.7);
        }
        // The bonnet sprung, a window frame hanging.
        c.paint(rust() * 0.5);
        c.set(v(0.1, 1.5, 3.6), turn(0.1, 0.9, 0.08), |c| c.cuboid(Vec3::ZERO, v(1.7, 0.06, 0.7)));
        c.team();
        tarp(c, v(0.1, 2.55, -1.2), 1.4, 0.9);
        bags(c, v(-0.72, 2.6, 1.9), 5, 230);
    });
    // Bags and tyres heaped round it.
    for (x, z, yaw) in [(1.65, 1.2, PI / 2.0), (1.6, -2.2, 1.4), (-1.65, -0.9, 1.7), (-0.7, 3.9, 0.1)] {
        c.set(v(x, 0.0, z), turn(yaw, 0.0, 0.0), |c| bags(c, v(-0.6, 0.0, 0.0), 4, (240.0 + x * 7.0 + z) as u32));
    }
    c.matte(rgb(0.09, 0.085, 0.08));
    for (x, y, z) in [(-1.7, 0.0, 1.5), (-1.62, 0.24, 1.55), (1.75, 0.0, -0.4)] {
        c.turned(
            v(x, y, z),
            Vec3::Y,
            &[(0.0, 0.32), (0.03, 0.44), (0.22, 0.44), (0.25, 0.32), (0.25, 0.22), (0.0, 0.22)],
            14,
        );
    }
    c.metal(rgb(0.2, 0.15, 0.11));
    c.wire(&[v(-0.4, 2.2, 0.4), v(-0.7, 2.75, 0.5), v(-0.6, 3.2, 0.2)], 0.035, 5);
    finish()
}
