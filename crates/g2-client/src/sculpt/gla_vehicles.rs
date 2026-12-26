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
            c.muzzle(v(0.22, y, 1.46));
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
            c.tube(at + Vec3::Z * 1.9);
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
        c.muzzle(v(0.3, 1.02, 2.1));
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

/// The battle bus: an old round-shouldered city bus under a coat of scrap, guns out of its
/// windows, bags and baggage on its roof and a plough before it.
pub(super) fn battle_bus(c: &mut Clay) -> Finish {
    let (hide, dark) = (tan(), rgb(0.07, 0.065, 0.06));
    let wheels = [2.2, -2.15];
    for z in wheels {
        axle(c, 1.2, z, 0.52, 0.34, rust());
    }
    c.bevel = 0.03;
    c.paint(rust() * 0.5).cuboid(v(0.0, 0.72, 0.0), v(1.6, 0.22, 6.5));
    // The flanks, arched over the wheels, with a painted skirt and a rail along them.
    c.both(|c| {
        c.bevel = 0.03;
        c.paint(hide);
        let mut side = vec![(-3.3, 0.6)];
        for z in [wheels[1], wheels[0]] {
            side.extend(
                [(-0.76, 0.6), (-0.66, 0.96), (-0.34, 1.2), (0.34, 1.2), (0.66, 0.96), (0.76, 0.6)]
                    .map(|(a, y)| (z + a, y)),
            );
        }
        side.extend([(3.2, 0.6), (3.24, 1.66), (-3.34, 1.66)]);
        c.slab(1.04, 1.14, &side);
        // From here on edges stay sharp: nobody sees them, and there are thousands.
        c.bevel = 0.0;
        c.paint(rust());
        for z in wheels {
            let arch = [(-0.8, 0.58), (-0.69, 0.98), (-0.36, 1.23), (0.36, 1.23), (0.69, 0.98), (0.8, 0.58)];
            strap(c, &arch.map(|(a, y)| v(1.17, y, z + a)), Vec3::X, 0.2, 0.05);
        }
        c.paint(primer() * 0.9).cuboid(v(1.15, 1.42, -0.05), v(0.05, 0.12, 6.4));
        c.metal(rgb(0.36, 0.3, 0.24)).cuboid(v(1.16, 1.62, -0.05), v(0.08, 0.07, 6.5));
        // Panel joints.
        c.paint(hide * 0.78);
        for z in [-1.05, 0.02, 1.1] {
            c.cuboid(v(1.145, 1.0, z), v(0.03, 0.78, 0.05));
        }
    });
    // The two ends are bent round, the front with a chin and a fuller brow.
    let bow = |u: f32, r: f32| {
        let a = (u - 0.5) * PI;
        (1.14 * a.sin().signum() * a.sin().abs().powf(0.62) * r, a.cos().max(0.0).powf(0.55) * r)
    };
    let nose = |u: f32, y: f32, r: f32| {
        let (x, z) = bow(u, r);
        v(x, y, 3.12 + 0.42 * z - 0.16 * (y - 1.5).max(0.0))
    };
    let tail = |u: f32, y: f32, r: f32| {
        let (x, z) = bow(u, r);
        v(-x, y, -3.22 - 0.26 * z)
    };
    c.paint(hide);
    c.sheet((16, 3), 0.07, |u, t| nose(u, 0.58 + 1.08 * t, 1.0));
    c.sheet((14, 3), 0.07, |u, t| tail(u, 0.6 + 1.06 * t, 1.0));
    // The seats and who sits in them, dark against the daylight.
    c.matte(dark).cuboid(v(0.0, 1.1, 0.0), v(2.06, 0.1, 6.4));
    for k in 0..6 {
        let z = -2.75 + k as f32 * 0.98;
        for x in [-0.6, 0.6] {
            c.matte(rgb(0.24, 0.13, 0.09)).cuboid(v(x, 1.6, z), v(0.78, 0.72, 0.12));
            if (k + (x > 0.0) as usize) % 3 != 2 && k < 5 {
                let at = v(x * 1.05, 1.92, z + 0.36);
                c.matte([rgb(0.30, 0.26, 0.2), green() * 0.8, blue() * 0.7][k % 3]);
                c.lump(at - Vec3::Y * 0.3, FLAT, v(0.46, 0.62, 0.32), 7);
                c.matte(if k % 2 == 0 { sack() } else { primer() }).lump(
                    at + Vec3::Y * 0.12,
                    FLAT,
                    v(0.26, 0.3, 0.28),
                    7,
                );
            }
        }
    }
    // Pillars, then a roof rounded over at the shoulders, with gutters and ribs.
    c.paint(hide);
    c.both(|c| {
        for k in 0..7 {
            c.cuboid(v(1.07, 1.98, -3.2 + k as f32 * 1.05), v(0.09, 0.72, 0.13));
        }
    });
    for u in [0.06, 0.5, 0.94] {
        strap(c, &[nose(u, 1.62, 1.0), nose(u, 2.36, 0.98)], if u == 0.5 { Vec3::X } else { Vec3::Z }, 0.12, 0.09);
    }
    for u in [0.08, 0.36, 0.64, 0.92] {
        strap(
            c,
            &[tail(u, 1.62, 1.0), tail(u, 2.36, 0.98)],
            if (u - 0.5f32).abs() < 0.3 { Vec3::X } else { Vec3::Z },
            0.14,
            0.09,
        );
    }
    c.paint(sand());
    let hoop_ = |z: f32, w: f32, h: f32| (v(0.0, 2.3, z), Vec3::X * w, Vec3::Y * h);
    c.skin(
        &[
            hoop_(-3.5, 0.72, 0.1),
            hoop_(-3.42, 0.98, 0.2),
            hoop_(-3.2, 1.14, 0.28),
            hoop_(-2.6, 1.17, 0.31),
            hoop_(0.0, 1.17, 0.31),
            hoop_(2.5, 1.17, 0.31),
            hoop_(3.05, 1.15, 0.28),
            hoop_(3.36, 1.0, 0.2),
            hoop_(3.5, 0.74, 0.1),
        ],
        24,
        3.2,
        |_, _| 1.0,
    );
    c.paint(hide * 0.8);
    c.both(|c| c.cuboid(v(1.17, 2.3, -0.05), v(0.05, 0.06, 6.1)));
    // Glass that is left: the screen behind bars, cracked panes along the sides.
    c.stuff(Slot::Glass, rgb(0.07, 0.10, 0.11), 0.0);
    c.sheet((6, 2), 0.03, |u, t| nose(0.09 + 0.38 * u, 1.68 + 0.62 * t, 0.96));
    c.sheet((6, 2), 0.03, |u, t| nose(0.53 + 0.38 * u, 1.68 + 0.62 * t, 0.96));
    c.sheet((8, 2), 0.03, |u, t| tail(0.1 + 0.8 * u, 1.68 + 0.62 * t, 0.95));
    c.cuboid(v(1.05, 1.98, 2.57), v(0.03, 0.6, 0.92));
    c.cuboid(v(-1.05, 1.98, -2.68), v(0.03, 0.6, 0.92));
    c.metal(rgb(0.2, 0.16, 0.12));
    for y in [1.8, 1.97, 2.14] {
        c.wire(&(0..=8).map(|k| nose(0.05 + 0.9 * k as f32 / 8.0, y, 1.05)).collect::<Vec<_>>(), 0.024, 5);
    }
    for k in 0..5 {
        let u = 0.18 + 0.16 * k as f32;
        c.wire(&[nose(u, 1.66, 1.05), nose(u, 2.3, 1.04)], 0.022, 5);
    }
    // The face: lamps in rims, a grille, a visor of iron, mirrors on stalks.
    c.both(|c| {
        headlight(c, v(0.76, 1.3, 3.6), 0.14, rust());
        c.metal(rgb(0.2, 0.16, 0.12));
        c.wire(&[v(1.02, 2.2, 3.2), v(1.32, 2.28, 3.45), v(1.32, 1.98, 3.47)], 0.022, 5);
        c.paint(dark).cuboid(v(1.32, 1.98, 3.47), v(0.2, 0.36, 0.05));
    });
    c.paint(dark).cuboid(v(0.0, 1.3, 3.56), v(0.92, 0.42, 0.06));
    c.metal(rgb(0.42, 0.34, 0.26));
    for k in 0..4 {
        c.cuboid(v(0.0, 1.15 + k as f32 * 0.1, 3.6), v(0.92, 0.035, 0.05));
    }
    c.paint(primer());
    c.sheet((8, 3), 0.04, |u, t| {
        nose(0.1 + 0.8 * u, 2.4 - 0.12 * t + 0.02 * (u * 40.0).sin(), 1.0) + Vec3::Z * 0.36 * t
    });

    // Scrap over the windows: plates, corrugated sheets, a grid; slits and guns between them.
    for (k, (s, z, y, w, h, t)) in [
        (1.0, 1.55, 1.62, 1.05, 0.86, primer()),
        (1.0, -0.72, 1.5, 1.0, 0.98, rust()),
        (1.0, -2.75, 1.7, 0.98, 0.8, green()),
        (-1.0, 1.45, 1.7, 1.1, 0.8, green()),
        (-1.0, -1.15, 1.6, 1.05, 0.8, primer()),
    ]
    .into_iter()
    .enumerate()
    {
        let tilt = 0.12 * (scatter(120 + k as u32) - 0.5);
        plate(c, v(s * 1.23, y, z), PI / 2.0 * s, tilt, w, h, t);
    }
    for (s, z, y, w, h, t) in [
        (1.0, 0.42, 1.52, 1.1, 0.86, blue()),
        (-1.0, 0.2, 1.45, 1.15, 0.95, sand() * 0.85),
        (-1.0, 2.55, 1.35, 0.7, 0.7, rust()),
    ] {
        c.paint(t);
        c.sheet((18, 1), 0.03, |u, d| {
            v(s * (1.24 + 0.028 * (u * TAU * 6.0).sin()), y + h * (d - 0.5), z + w * (u - 0.5))
        });
    }
    c.metal(rgb(0.22, 0.17, 0.13));
    for k in 0..5 {
        c.cuboid(v(-1.17, 1.98, -2.9 + k as f32 * 0.17), v(0.035, 0.72, 0.035));
    }
    for (s, z, yaw) in
        [(1.0, 0.95, 0.35), (1.0, -1.62, -0.2), (-1.0, 0.92, 0.25), (-1.0, -0.42, -0.3), (-1.0, 2.1, 0.5)]
    {
        c.set(v(s * 1.1, 2.06, z), turn(s * PI / 2.0 - s * yaw, -0.04, 0.0), |c| {
            gunmetal(c).cuboid(v(0.0, 0.0, 0.08), v(0.07, 0.11, 0.5));
            c.rod(v(0.0, 0.02, 0.3), v(0.0, 0.02, 0.82), 0.026, 6);
            c.cuboid(v(0.0, -0.12, 0.12), v(0.05, 0.2, 0.09));
            c.matte(wood_()).cuboid(v(0.0, 0.0, 0.36), v(0.085, 0.08, 0.24));
        });
    }

    // The plough: two curved blades on a frame, spikes along the foot.
    c.both(|c| {
        c.metal(rgb(0.46, 0.36, 0.27));
        let blade = |u: f32, t: f32| {
            let curl = 0.2 * (t * 2.0 - 1.0).powi(2);
            v(0.02 + 1.32 * u, 0.26 + 0.86 * t + 0.1 * u * t, 4.02 - 0.52 * u + curl)
        };
        c.sheet((5, 6), 0.07, blade);
        c.paint(primer());
        for u in [0.3, 0.72] {
            strap(
                c,
                &(0..=4).map(|k| blade(u, k as f32 / 4.0) + Vec3::Z * 0.05).collect::<Vec<_>>(),
                Vec3::X,
                0.12,
                0.05,
            );
        }
        c.metal(rgb(0.24, 0.18, 0.13));
        for y in [0.55, 0.92] {
            c.rod(v(0.7, 0.75, 3.2), v(0.75, y, 3.72), 0.055, 6);
        }
        for k in 0..4 {
            let p = blade(0.12 + 0.26 * k as f32, 0.02);
            c.turned(p - Vec3::Z * 0.1, v(0.25, -0.08, 1.0), &[(0.0, 0.07), (0.16, 0.06), (0.48, 0.0)], 6);
        }
    });

    // The roof: a rack, a nest of bags behind an iron shield, baggage under a sheet, a tyre.
    c.metal(rgb(0.24, 0.18, 0.13));
    c.both(|c| {
        let y = 2.98;
        c.wire(&[v(0.8, y, 2.85), v(1.06, y, 2.6), v(1.06, y, -3.0), v(0.8, y, -3.2)], 0.035, 6);
        for z in [2.5, 1.2, -0.2, -1.6, -2.95] {
            c.wire(&[v(1.12, 2.4, z), v(1.06, y, z)], 0.028, 5);
        }
    });
    for z in [2.85, -3.2] {
        c.rod(v(-0.8, 2.98, z), v(0.8, 2.98, z), 0.035, 6);
    }
    let roof = 2.59;
    c.set(v(-0.72, roof, 2.55), FLAT, |c| bags(c, Vec3::ZERO, 5, 130));
    for s in [-0.82, 0.82] {
        c.set(v(s, roof, 2.2), turn(PI / 2.0, 0.0, 0.0), |c| bags(c, Vec3::ZERO, 3, 140));
    }
    c.set(v(-0.72, roof, 0.7), FLAT, |c| bags(c, Vec3::ZERO, 5, 150));
    plate(c, v(-0.32, 3.12, 2.72), 0.0, 0.06, 0.8, 0.5, rust());
    plate(c, v(0.5, 3.08, 2.74), 0.0, -0.05, 0.72, 0.42, blue());
    super::yard::crate_(c, v(0.35, roof, 1.6), 0.3, 0.42, green());
    // The sheet, its corners tied to the rack.
    let load = |x: f32, z: f32| {
        let hump = 0.46 * (-(((x + 0.3) * 1.7).powi(4) + ((z + 0.55) * 2.0).powi(4))).exp()
            + 0.36 * (-(((x - 0.42) * 2.3).powi(4) + ((z + 0.85) * 1.7).powi(4))).exp();
        roof + 0.05 + hump - 0.32 * (x.abs() - 0.86).max(0.0) + 0.02 * (x * 9.0 + z * 7.0).sin()
    };
    c.team();
    c.sheet((12, 10), 0.03, |u, t| {
        let (x, z) = ((u - 0.5) * 2.16, 0.25 - 1.85 * t);
        v(x, load(x, z), z)
    });
    c.matte(rgb(0.24, 0.19, 0.13));
    for z in [-0.2, -1.2] {
        let line = (0..=10).map(|k| (k as f32 / 10.0 - 0.5) * 2.16).map(|x| v(x, load(x, z) + 0.03, z));
        c.wire(&line.collect::<Vec<_>>(), 0.02, 5);
    }
    c.matte(rgb(0.10, 0.095, 0.09));
    for (y, x) in [(0.0, 0.48), (0.26, 0.52)] {
        let tyre = [(0.0, 0.3), (0.04, 0.42), (0.22, 0.42), (0.26, 0.3), (0.26, 0.2), (0.0, 0.2), (0.0, 0.3)];
        c.turned(v(x, roof + y, -2.35), Vec3::Y, &tyre, 16);
    }
    for (k, t) in [primer(), blue(), sack()].into_iter().enumerate() {
        c.matte(t).rod(v(-0.85 + 0.24 * k as f32, 2.72, -2.9), v(-0.8 + 0.24 * k as f32, 2.72, -1.8), 0.12, 9);
    }
    c.matte(primer() * 0.8).rod(v(-0.72, 2.92, -2.8), v(-0.68, 2.92, -1.9), 0.12, 9);

    // Behind: the engine's louvres, a ladder, a pipe up the corner, cans.
    c.paint(dark).cuboid(v(0.0, 1.12, -3.5), v(1.1, 0.6, 0.08));
    c.paint(hide * 0.8);
    for k in 0..5 {
        c.set(v(0.0, 0.9 + 0.11 * k as f32, -3.55), turn(PI, 0.5, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.1, 0.03, 0.12)));
    }
    c.metal(rgb(0.24, 0.18, 0.13));
    for x in [0.62, 0.98] {
        c.wire(&[v(x, 0.7, -3.58), v(x, 2.75, -3.56), v(x, 2.98, -3.2)], 0.028, 5);
    }
    for k in 0..6 {
        c.rod(v(0.62, 0.85 + 0.34 * k as f32, -3.57), v(0.98, 0.85 + 0.34 * k as f32, -3.57), 0.022, 4);
    }
    c.paint(rust() * 0.8);
    c.wire(&[v(-0.8, 0.6, -3.4), v(-0.95, 0.75, -3.62), v(-0.95, 2.85, -3.6), v(-0.95, 3.05, -3.75)], 0.075, 8);
    for (x, t) in [(-0.62, green()), (-0.36, primer())] {
        c.paint(t).cuboid(v(x, 0.78, -3.64), v(0.22, 0.4, 0.16));
    }
    aerial(c, v(-0.9, 2.5, -3.1), 1.7);
    finish()
}

fn wood_() -> Vec3 {
    rgb(0.30, 0.19, 0.11)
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

/// What is left of the battle bus: burnt through and down on its rims, its flanks torn, the roof
/// fallen in between bare ribs; and its passengers dug in among it.
pub(super) fn bus_wreck(c: &mut Clay) -> Finish {
    let (char_, ash, bare) = (rgb(0.085, 0.075, 0.07), rgb(0.25, 0.235, 0.22), rgb(0.36, 0.17, 0.085));
    c.within(Affine3A::from_rotation_translation(turn(0.0, 0.035, 0.07), v(0.0, -0.42, 0.0)), |c| {
        c.bevel = 0.03;
        c.paint(char_ * 1.3);
        c.cuboid(v(0.0, 0.72, 0.0), v(2.2, 0.16, 6.7));
        // The flanks: skins buckled by the heat, their tops torn; paint is left low down.
        for s in [1.0, -1.0] {
            let torn = |u: f32| {
                let k = (u * 11.0) as u32 + if s > 0.0 { 300 } else { 330 };
                1.62 - 0.42 * scatter(k).powi(2) - if s > 0.0 { 0.5 * (-((u - 0.62) * 9.0).powi(2)).exp() } else { 0.0 }
            };
            let skin = |u: f32, y: f32| {
                let z = -3.42 + 6.8 * u;
                let buckle = 0.05 * (z * 3.7 + y * 2.0).sin() + 0.035 * (z * 9.0 - y * 5.0).cos();
                v(s * (1.13 + buckle * (y - 0.6).max(0.0)), y, z)
            };
            c.paint(bare * 0.8);
            c.sheet((22, 3), 0.05, |u, t| skin(u, 0.98 + (torn(u) - 0.98) * t));
            c.paint(tan() * 0.72);
            c.sheet((22, 2), 0.06, |u, t| skin(u, 0.6 + (0.4 + 0.13 * (u * 23.0).sin() * (u * 7.0).cos()) * t));
            // Pillars, some still up, some bent out, one gone.
            c.paint(char_ * 1.5);
            for k in 0..7 {
                let z = -3.3 + k as f32 * 1.09;
                let r = scatter(360 + k + if s > 0.0 { 0 } else { 20 });
                if r < 0.16 {
                    continue;
                }
                let out = if r > 0.72 { 0.3 } else { 0.03 };
                let top = if (3..5).contains(&k) { 2.12 } else { 2.42 };
                let bent = [
                    v(s * 1.1, 1.0, z),
                    v(s * (1.1 + out * 0.3), 1.65, z),
                    v(s * (1.05 + out), top, z + 0.2 * (r - 0.5)),
                ];
                strap(c, &bent, Vec3::Z, 0.13, 0.08);
            }
            // The arches over the wheels.
            c.paint(ash * 0.7);
            for z in [2.2, -2.15] {
                let arch = [
                    v(s * 1.17, 0.66, z - 0.66),
                    v(s * 1.17, 1.06, z - 0.42),
                    v(s * 1.17, 1.14, z),
                    v(s * 1.17, 1.06, z + 0.42),
                    v(s * 1.17, 0.66, z + 0.66),
                ];
                strap(c, &arch, Vec3::X, 0.12, 0.06);
            }
        }
        // The roof: whole behind, fallen in amidships over its ribs, peeled up in front.
        let across = |u: f32| (u - 0.5) * 2.24;
        let crown = |x: f32| 2.55 - 0.13 * (x / 1.12).powi(4);
        c.paint(bare * 0.75);
        c.sheet((8, 6), 0.05, |u, t| {
            let (x, z) = (across(u), -3.4 + 2.5 * t + 0.2 * (u * 15.0).sin() * t);
            v(x, crown(x) - 0.1 * t * t + 0.025 * (x * 5.0 + z * 4.0).sin(), z)
        });
        c.paint(ash);
        c.sheet((8, 6), 0.05, |u, t| {
            let (x, z) = (across(u) * 0.94, -0.75 + 1.75 * t);
            let sag = 0.95 * (t * PI).sin().powf(0.7) * (1.0 - (x / 1.25).powi(2)) + 0.12;
            v(x, crown(x) - sag + 0.05 * (x * 7.0 + t * 9.0).sin(), z)
        });
        c.paint(bare);
        c.sheet((8, 6), 0.05, |u, t| {
            let x = across(u);
            let (z, up) = (1.35 + 1.95 * t, 0.75 * (1.0 - t).powi(3) * (0.4 + u));
            v(x, crown(x) + up + 0.03 * (x * 6.0 + t * 5.0).cos(), z - 0.25 * up)
        });
        c.metal(char_ * 1.6);
        for (k, z) in [-2.6, -1.5, -0.4, 0.5, 1.25, 2.3].into_iter().enumerate() {
            let sag = if (2..5).contains(&k) { 0.2 + 0.18 * scatter(500 + k as u32) } else { 0.02 };
            c.wire(
                &[
                    v(-1.1, 2.3, z),
                    v(-0.8, 2.5 - sag * 0.4, z),
                    v(0.1, 2.52 - sag, z + 0.06),
                    v(0.85, 2.5 - sag * 0.3, z),
                    v(1.1, 2.3, z),
                ],
                0.04,
                5,
            );
        }
        // Seats burnt to their frames, seen through the holes.
        for k in 0..6 {
            let z = -2.7 + k as f32 * 0.95;
            for x in [-0.62, 0.62] {
                c.metal(ash * 0.8);
                c.wire(
                    &[v(x - 0.3, 0.8, z), v(x - 0.3, 1.62, z - 0.12), v(x + 0.3, 1.62, z - 0.12), v(x + 0.3, 0.8, z)],
                    0.03,
                    5,
                );
                c.matte(char_).cuboid(v(x, 1.16, z + 0.16), v(0.62, 0.07, 0.42));
            }
        }
        // The face: stove in, screens gone, one lamp left hanging, the ram thrown down before it.
        c.paint(tan() * 0.6);
        c.sheet((8, 4), 0.06, |u, t| {
            let x = across(u);
            let dent = 0.45 * (-((x - 0.45) * 1.6).powi(2) - ((t - 0.55) * 2.0).powi(2)).exp();
            v(x, 0.6 + 0.98 * t, 3.44 - dent + 0.03 * (x * 8.0).sin())
        });
        c.paint(char_ * 1.5);
        strap(c, &[v(-1.06, 1.55, 3.36), v(-1.0, 2.42, 3.22)], Vec3::X, 0.13, 0.1);
        strap(c, &[v(0.02, 1.5, 3.3), v(-0.16, 2.0, 3.36), v(-0.05, 2.44, 3.2)], Vec3::X, 0.1, 0.08);
        strap(c, &[v(1.06, 1.5, 3.3), v(1.14, 2.0, 3.1), v(1.0, 2.42, 3.18)], Vec3::X, 0.13, 0.1);
        c.matte(black_()).cuboid(v(-0.75, 1.15, 3.44), v(0.3, 0.3, 0.06));
        c.metal(ash).turned(
            v(0.72, 0.92, 3.26),
            v(0.3, -0.5, 1.0),
            &[(0.0, 0.06), (0.06, 0.13), (0.16, 0.14), (0.16, 0.1)],
            10,
        );
        c.wire(&[v(0.72, 1.2, 3.1), v(0.8, 1.05, 3.3), v(0.73, 0.93, 3.28)], 0.015, 4);
        // Engine cover sprung open behind.
        c.paint(bare * 0.7);
        c.set(v(0.1, 1.5, -3.5), turn(PI, 0.75, 0.1), |c| c.cuboid(v(0.0, 0.0, 0.32), v(1.5, 0.05, 0.75)));
        c.metal(char_ * 1.4).cuboid(v(0.0, 1.05, -3.3), v(1.3, 0.55, 0.4));
        // On its rims: three bare, a tyre melted round the fourth.
        for (k, (s, z)) in [(1.0, 2.2), (-1.0, 2.2), (1.0, -2.15), (-1.0, -2.15)].into_iter().enumerate() {
            let at = v(s * 0.98, 0.74, z);
            c.metal(bare * 0.8);
            c.turned(
                at,
                Vec3::X * s,
                &[(0.0, 0.32), (0.06, 0.25), (0.18, 0.25), (0.22, 0.33), (0.24, 0.3), (0.12, 0.14), (0.2, 0.1)],
                14,
            );
            if k == 2 {
                c.matte(black_()).lump(at + v(s * 0.1, -0.2, 0.0), FLAT, v(0.34, 0.38, 1.05), 10);
            }
        }
        for (k, (x, z, y, w, t)) in [
            (1.24, 1.05, 1.4, 1.15, primer()),
            (1.27, -0.75, 1.3, 0.95, blue()),
            (-1.24, 1.7, 1.42, 1.0, green()),
            (-1.26, -1.35, 1.35, 1.2, rust()),
        ]
        .into_iter()
        .enumerate()
        {
            let tilt = 0.5 * (scatter(220 + k as u32) - 0.5);
            plate(c, v(x, y, z), PI / 2.0 * f32::signum(x), tilt, w, 0.8, t * 0.75);
        }
        // A sheet in the owner's colour, stretched over the back of the roof and roped.
        c.team();
        let cloth = |u: f32, t: f32| {
            let (x, z) = ((u - 0.5) * 2.7, -2.95 + 1.55 * t);
            let over = (x.abs() - 1.12).max(0.0);
            v(
                x - over * x.signum() * 0.8,
                crown(x.clamp(-1.12, 1.12)) + 0.1 - over * 2.4 + 0.035 * (x * 5.0 + z * 6.0).sin(),
                z,
            )
        };
        c.sheet((14, 6), 0.03, cloth);
        c.matte(rgb(0.24, 0.19, 0.13));
        for t in [0.12, 0.88] {
            let line: Vec<Vec3> = (0..=8).map(|k| cloth(k as f32 / 8.0, t) + Vec3::Y * 0.04).collect();
            c.wire(&line, 0.022, 5);
        }
        bags(c, v(-0.72, 2.56, 2.45), 5, 230);
        bags(c, v(-0.55, 2.58, -1.2), 4, 260);
    });

    // Dug in round it: bags, tyres, a gun over them, what fell off lying about.
    for (x, z, yaw, n) in [(1.75, 1.75, 1.5, 5), (1.7, -1.0, 1.65, 5), (-1.75, 0.6, 1.62, 5), (-0.95, 4.05, 0.12, 6)] {
        c.set(v(x, 0.0, z), turn(yaw, 0.0, 0.0), |c| bags(c, Vec3::ZERO, n, (240.0 + x * 7.0 + z) as u32));
    }
    for (x, y, z) in [(-1.78, 0.0, 1.35), (-1.7, 0.24, 1.4), (1.85, 0.0, -3.1), (1.6, 0.0, 3.05)] {
        c.matte(rgb(0.09, 0.085, 0.08));
        let tyre = [(0.0, 0.32), (0.03, 0.44), (0.22, 0.44), (0.25, 0.32), (0.25, 0.22), (0.0, 0.22)];
        c.turned(v(x, y, z), Vec3::Y, &tyre, 14);
    }
    c.set(v(1.75, 0.45, 0.95), turn(1.35, -0.05, 0.0), |c| {
        gunmetal(c);
        c.cuboid(v(0.0, 0.0, -0.1), v(0.11, 0.16, 0.55));
        c.rod(v(0.0, 0.02, 0.1), v(0.0, 0.02, 0.95), 0.03, 7);
        c.turned(v(0.0, 0.02, 0.9), Vec3::Z, &[(0.0, 0.045), (0.14, 0.045)], 7);
        c.paint(green()).cuboid(v(0.14, -0.04, -0.1), v(0.16, 0.18, 0.26));
    });
    c.paint(tan() * 0.55);
    c.set(v(0.65, 0.14, 4.2), turn(0.5, -0.1, 0.12), |c| {
        c.sheet((5, 3), 0.05, |u, t| v((u - 0.5) * 1.5, 0.1 * (u * 5.0).sin() * t, (t - 0.5) * 0.8))
    });
    c.paint(bare * 0.8);
    c.set(v(-1.95, 0.1, -2.3), turn(0.7, 0.0, 0.2), |c| c.cuboid(Vec3::ZERO, v(0.9, 0.04, 1.2)));
    for k in 0..14u32 {
        let a = k as f32 * 2.4;
        let r = 1.0 + 0.25 * scatter(440 + k);
        c.metal([char_ * 1.5, bare, ash][k as usize % 3]);
        c.set(v(a.sin() * 1.75 * r, 0.05, a.cos() * 3.7 * r), turn(a * 3.0, 0.2, 0.3), |c| {
            c.cuboid(Vec3::ZERO, v(0.12 + 0.25 * scatter(460 + k), 0.05, 0.16))
        });
    }
    c.metal(rgb(0.2, 0.15, 0.11));
    c.wire(&[v(-0.4, 2.1, 0.9), v(-0.7, 2.6, 1.0), v(-0.6, 3.1, 0.7)], 0.035, 5);
    let mut fin = finish();
    fin.dusty = 0.45;
    fin.dust_height = 0.35;
    fin
}

fn black_() -> Vec3 {
    rgb(0.045, 0.042, 0.04)
}
