//! The three factions' main battle tanks. Modelled at about life size, front toward `+Z`, and
//! drawn at `SCALE`.
//!
//! * EU Aegis: long, low and clean. Modular skirts, an arrowhead turret with flat sensor
//!   arrays set in its corners, a sleeved long gun, a remote weapon station.
//! * APA Warlord: broad and rounded. A cast dome under a collar of armour bricks, one heavy
//!   gun, drums and a log slung on the back.
//! * GLA Scorpion: small, high-wheeled and patched. A riveted turret in odd plates, a bar cage,
//!   sandbags, and everything its crew owns tied on.

use super::*;

/// Vehicles are drawn half again their footprint's proportions (`models::VEHICLE_SCALE`).
pub(super) const SCALE: f32 = 1.42;

pub(super) fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub(super) fn turn(yaw: f32, pitch: f32, roll: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll)
}

/// Road wheels at `zs` on both sides, their outer faces at `x`: a rubber tyre, a dished steel
/// disc and a hub with its bolts.
pub(super) fn road_wheels(c: &mut Clay, x: f32, y: f32, r: f32, width: f32, zs: &[f32], disc: Vec3) {
    c.both(|c| {
        for &z in zs {
            if c.far {
                c.paint(disc * 0.7);
                c.turned(v(x - width, y, z), Vec3::X, &[(0.0, r), (width, r)], 16);
                continue;
            }
            c.matte(rgb(0.13, 0.13, 0.13));
            c.turned(
                v(x - width, y, z),
                Vec3::X,
                &[(0.0, r * 0.94), (0.03, r), (width - 0.03, r), (width, r * 0.94)],
                14,
            );
            c.paint(disc);
            let face = [(0.02, r * 0.80), (-0.03, r * 0.42), (0.05, r * 0.30), (0.08, r * 0.2)];
            c.turned(v(x, y, z), Vec3::X, &face, 10);
            c.metal(rgb(0.3, 0.3, 0.3));
            // Bolts, on wheels big enough to show them.
            for k in 0..if r > 0.4 { 5 } else { 0 } {
                let a = k as f32 * TAU / 5.0;
                c.cuboid(v(x - 0.01, y + a.sin() * r * 0.55, z + a.cos() * r * 0.55), v(0.05, r * 0.13, r * 0.13));
            }
        }
    });
}

/// A round hatch on a roof at `at`: a coaming, a domed lid with a handle, hinges.
pub(super) fn hatch(c: &mut Clay, at: Vec3, r: f32, tint: Vec3) {
    c.paint(tint * 0.82);
    c.turned(at, Vec3::Y, &[(0.0, r * 1.14), (0.05, r * 1.1), (0.055, r)], 14);
    c.paint(tint);
    c.turned(
        at + Vec3::Y * 0.03,
        Vec3::Y,
        &[(0.0, r * 0.96), (0.05, r * 0.94), (0.085, r * 0.7), (0.095, r * 0.2)],
        14,
    );
    c.metal(rgb(0.2, 0.2, 0.2));
    c.cuboid(at + v(0.0, 0.14, r * 0.3), v(r * 0.7, 0.03, 0.04));
    for s in [-0.4, 0.4] {
        c.cuboid(at + v(s * r, 0.07, -r), v(0.09, 0.09, 0.16));
    }
}

/// A sunk grille of slats, `w × d` at `at`.
pub(super) fn grille(c: &mut Clay, at: Vec3, w: f32, d: f32, slats: usize, frame: Vec3) {
    c.matte(rgb(0.05, 0.05, 0.05));
    c.cuboid(at, v(w, 0.02, d));
    c.paint(frame);
    for s in [-1.0, 1.0] {
        c.cuboid(at + v(s * w / 2.0, 0.03, 0.0), v(0.05, 0.08, d + 0.05));
        c.cuboid(at + v(0.0, 0.03, s * d / 2.0), v(w + 0.05, 0.08, 0.05));
    }
    c.metal(rgb(0.26, 0.26, 0.26));
    for k in 0..slats {
        let z = ((k as f32 + 0.5) / slats as f32 - 0.5) * (d - 0.06);
        c.set(at + v(0.0, 0.035, z), turn(0.0, -0.6, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(w - 0.06, 0.015, d / slats as f32 * 0.8))
        });
    }
}

/// A headlight: its housing and a lit lens facing forward.
pub(super) fn headlight(c: &mut Clay, at: Vec3, r: f32, tint: Vec3) {
    c.paint(tint);
    c.turned(at - Vec3::Z * 0.12, Vec3::Z, &[(0.0, r * 0.6), (0.05, r), (0.14, r * 1.05), (0.14, r * 0.85)], 12);
    c.glow();
    c.turned(at, Vec3::Z, &[(0.0, r * 0.84), (0.03, r * 0.5)], 12);
}

/// Smoke dischargers: `n` stubby tubes fanned out from `at` towards the front right.
pub(super) fn smoke(c: &mut Clay, at: Vec3, n: usize, tint: Vec3) {
    for k in 0..n {
        let a = 0.35 + k as f32 * 0.22;
        let dir = v(a.sin(), 0.55, a.cos());
        let from = at + v(-0.03 * k as f32, 0.0, -0.1 * k as f32);
        c.paint(tint);
        c.turned(from, dir, &[(0.0, 0.045), (0.2, 0.05), (0.2, 0.038)], 8);
        c.matte(rgb(0.04, 0.04, 0.04));
        c.turned(from + dir.normalize() * 0.17, dir, &[(0.0, 0.04), (0.01, 0.03)], 8);
    }
}

/// A steel tow rope lying along `path`, an eye at each end.
pub(super) fn rope(c: &mut Clay, path: &[Vec3]) {
    c.metal(rgb(0.22, 0.20, 0.18));
    c.wire(path, 0.025, 6);
    for &p in [path[0], path[path.len() - 1]].iter() {
        c.turned(p - Vec3::Y * 0.03, Vec3::Y, &[(0.0, 0.07), (0.05, 0.07)], 8);
    }
}

/// The Aegis up to its ring: running gear, hull, skirts and engine deck.
pub(super) fn aegis_hull(c: &mut Clay) {
    let grey = rgb(0.50, 0.53, 0.55);
    let pale = rgb(0.66, 0.69, 0.70);
    let slate = rgb(0.27, 0.30, 0.325);
    let orange = rgb(0.86, 0.45, 0.08);

    // Running gear.
    let zs: Vec<f32> = (0..7).map(|k| -2.35 + k as f32 * 0.78).collect();
    let mut wheels: Vec<_> = zs.iter().map(|&z| (z, 0.48, 0.37)).collect();
    wheels.extend([(3.1, 0.78, 0.34), (-3.15, 0.76, 0.35)]);
    for side in [-1.0, 1.0] {
        c.belt(side * 1.46, 0.6, &wheels, rgb(0.24, 0.23, 0.22));
    }
    road_wheels(c, 1.72, 0.48, 0.34, 0.5, &zs, slate);
    road_wheels(c, 1.72, 0.77, 0.3, 0.5, &[3.1, -3.15], slate);

    // The hull: a keel between the tracks, and the full-width upper body with its long glacis.
    c.paint(slate);
    c.slab(-1.12, 1.12, &[(-3.35, 0.45), (2.7, 0.4), (3.5, 0.95), (-3.45, 0.98)]);
    c.paint(grey);
    c.bevel = 0.045;
    c.slab(-1.76, 1.76, &[(-3.5, 1.0), (3.35, 1.0), (3.74, 1.1), (1.75, 1.52), (-3.5, 1.52)]);
    // Appliqué on the glacis, in three plates with a gap to the hull all round.
    let slope = (0.42f32 / 1.99).atan();
    c.set(v(0.0, 1.335, 2.68), turn(0.0, slope, 0.0), |c| {
        c.bevel = 0.03;
        c.paint(pale);
        c.plan_both(0.0, 0.075, 0.03, &[(0.62, 0.86), (0.62, -0.86)]);
        c.paint(grey);
        c.both(|c| {
            c.plan(
                0.0,
                0.07,
                0.03,
                &[(0.67, 0.86), (1.4, 0.86), (1.66, 0.45), (1.66, -0.3), (1.3, -0.86), (0.67, -0.86)],
            )
        });
        // Team chevron.
        c.team();
        c.set(Vec3::Y * 0.075, Quat::IDENTITY, |c| {
            c.both(|c| c.mark(&[(0.0, 0.8), (0.56, 0.3), (0.56, -0.3), (0.0, 0.2)]));
        });
    });
    c.both(|c| {
        headlight(c, v(1.36, 1.3, 3.42), 0.1, slate);
        c.metal(rgb(0.25, 0.25, 0.25));
        // Tow shackles.
        c.turned(v(0.8, 0.86, 3.5), Vec3::X, &[(0.0, 0.09), (0.1, 0.09)], 10);
    });
    // The driver, on the centre line under the gun.
    hatch(c, v(0.0, 1.52, 1.42), 0.27, grey);
    for a in [-0.5, 0.0, 0.5f32] {
        c.set(v(a.sin() * 0.42, 1.52, 1.42 + a.cos() * 0.42), turn(a, 0.0, 0.0), |c| {
            c.paint(slate).cuboid(v(0.0, 0.05, 0.0), v(0.18, 0.1, 0.1));
            c.glow().cuboid(v(0.0, 0.06, 0.05), v(0.13, 0.045, 0.02));
        });
    }

    // Skirts: separate modules, cut up at the front and rear, each on two bolts.
    c.bevel = 0.035;
    c.both(|c| {
        for k in 0..6 {
            let (z0, z1) = (3.38 - k as f32 * 1.14, 3.38 - (k + 1) as f32 * 1.14 + 0.05);
            let heavy = k < 3;
            c.paint(match k {
                1 => pale,
                _ if heavy => grey,
                _ => grey * 0.86,
            });
            let low = if heavy { 0.55 } else { 0.68 };
            let out = if heavy { 2.0 } else { 1.9 };
            let (nose, tail) = (if k == 0 { 0.4 } else { 0.0 }, if k == 5 { 0.4 } else { 0.0 });
            let outline = [
                (z1, 1.0 - 0.18 + tail * 0.3),
                (z1 + 0.12 + tail, low),
                (z0 - 0.12 - nose, low),
                (z0, 1.0 - 0.18 + nose * 0.3),
                (z0 - nose * 0.35, 1.42),
                (z1, 1.42),
            ];
            c.slab(1.79, out, &outline);
            c.metal(rgb(0.24, 0.24, 0.25));
            for z in [z0 - 0.3, z1 + 0.25] {
                c.rod(v(out - 0.01, 1.25, z - nose * 0.3), v(out + 0.03, 1.25, z - nose * 0.3), 0.045, 6);
            }
        }
        // The sponson deck over the skirts.
        c.paint(slate);
        c.cuboid(v(1.82, 1.47, -0.3), v(0.26, 0.07, 6.2));
        // An orange tick on the front modules.
        c.paint(orange);
        c.set(v(2.0, 0.98, 2.2), Quat::from_rotation_z(-PI / 2.0), |c| {
            c.mark(&[(-0.3, -0.16), (-0.3, -0.06), (0.22, 0.16), (0.22, 0.06)]);
        });
    });

    // The engine deck: raised, two fan grilles and side louvres.
    c.paint(slate * 1.25);
    c.tapered(1.5, [-1.35, 1.35, -3.48, -1.95], 1.62, [-1.28, 1.28, -3.42, -2.12]);
    c.both(|c| {
        c.paint(slate);
        c.turned(v(0.62, 1.61, -2.78), Vec3::Y, &[(0.0, 0.5), (0.09, 0.48), (0.1, 0.42), (0.02, 0.41)], 24);
        c.matte(rgb(0.04, 0.04, 0.04));
        c.turned(v(0.62, 1.62, -2.78), Vec3::Y, &[(0.0, 0.42), (0.01, 0.42)], 20);
        c.metal(rgb(0.24, 0.24, 0.25));
        // A guard of close bars, cut to the circle.
        for k in 0..11 {
            let x = (k as f32 - 5.0) * 0.075;
            let len = 2.0 * (0.42f32 * 0.42 - x * x).sqrt();
            c.cuboid(v(0.62 + x, 1.69, -2.78), v(0.022, 0.03, len));
        }
        c.cuboid(v(0.62, 1.7, -2.78), v(0.84, 0.03, 0.05));
        grille(c, v(1.56, 1.53, -2.75), 0.3, 1.2, 9, slate);
        // Rear lights and the exhaust.
        c.metal(rgb(0.16, 0.15, 0.14));
        c.cuboid(v(1.15, 1.25, -3.55), v(0.6, 0.28, 0.16));
    });
    rope(c, &[v(-1.62, 1.56, 1.5), v(-1.66, 1.56, 0.4), v(-1.6, 1.56, -0.8), v(-1.64, 1.56, -1.9)]);
    c.paint(slate);
    for (k, z) in [0.9, 0.2, -0.6].into_iter().enumerate() {
        c.cuboid(v(1.6, 1.58, z), v(0.3, 0.14 + 0.03 * k as f32, 0.55));
    }
}

pub(super) fn aegis(c: &mut Clay) -> Finish {
    let grey = rgb(0.50, 0.53, 0.55);
    let pale = rgb(0.66, 0.69, 0.70);
    let slate = rgb(0.27, 0.30, 0.325);
    let dark = rgb(0.17, 0.18, 0.19);
    let orange = rgb(0.86, 0.45, 0.08);
    let white = rgb(0.85, 0.85, 0.82);
    aegis_hull(c);

    // The turret.
    let ring = v(0.0, 1.56, -0.25);
    c.paint(dark);
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.22), (0.14, 1.18)], 32);
    c.moving(Motion::Turret(ring));
    let z = ring.z;
    // The core, long and flat, the roof falling away to the front.
    c.bevel = 0.04;
    c.paint(slate);
    c.plan_both(1.66, 2.26, 0.1, &[(0.5, z + 1.45), (1.18, z + 0.6), (1.2, z - 1.3), (0.95, z - 1.75)]);
    // Arrowhead cheeks, hung off the core with a dark gap behind them.
    c.both(|c| {
        c.paint(grey);
        c.loft(
            &[
                v(0.42, 1.70, z + 2.05),
                v(1.62, 1.70, z + 0.55),
                v(1.62, 1.70, z - 0.25),
                v(1.22, 1.70, z + 0.2),
                v(0.42, 1.70, z + 1.0),
            ],
            &[
                v(0.42, 2.27, z + 1.52),
                v(1.42, 2.27, z + 0.3),
                v(1.42, 2.27, z - 0.25),
                v(1.16, 2.27, z + 0.2),
                v(0.42, 2.27, z + 1.0),
            ],
        );
        // Side modules, the rear one lighter.
        c.paint(pale);
        c.tapered(1.70, [1.24, 1.63, z - 1.02, z - 0.31], 2.25, [1.2, 1.45, z - 1.02, z - 0.31]);
        c.paint(grey * 0.9);
        c.tapered(1.70, [1.2, 1.55, z - 1.95, z - 1.08], 2.2, [1.14, 1.4, z - 1.85, z - 1.08]);
        // Team band over the module.
        c.team();
        c.tapered(1.84, [1.3, 1.615, z - 0.98, z - 0.35], 2.08, [1.24, 1.535, z - 0.98, z - 0.35]);
        smoke(c, v(1.5, 2.12, z - 1.2), 4, slate);
        // The sensor array that gives the tank its name: a flat eight-sided face in the corner,
        // tilted back, its frame lit.
        c.set(v(1.03, 2.27, z + 0.62), turn(0.68, 0.72, 0.0), |c| {
            let eight = |r: f32| {
                [
                    (1.0, 0.45),
                    (0.45, 1.0),
                    (-0.45, 1.0),
                    (-1.0, 0.45),
                    (-1.0, -0.45),
                    (-0.45, -1.0),
                    (0.45, -1.0),
                    (1.0, -0.45),
                ]
                .map(|(x, z)| (x * r, z * r))
            };
            c.bevel = 0.015;
            c.paint(slate);
            c.plan(-0.08, 0.1, 0.03, &eight(0.33));
            c.glow();
            c.plan(0.09, 0.112, 0.0, &eight(0.265));
            c.paint(rgb(0.09, 0.11, 0.13));
            c.plan(0.1, 0.125, 0.0, &eight(0.235));
        });
    });
    // Roof plates: a step in pale paint, seams, and the number, read from behind.
    let behind = Quat::from_rotation_y(PI);
    c.bevel = 0.025;
    c.paint(pale);
    c.plan_both(2.25, 2.31, 0.03, &[(0.4, z + 0.92), (1.02, z + 0.1), (1.02, z - 1.0), (0.4, z - 1.0)]);
    c.paint(grey);
    c.plan_both(2.25, 2.30, 0.02, &[(0.98, z - 1.05), (0.85, z - 1.62)]);
    c.paint(white);
    c.set(v(-0.55, 2.305, z - 1.33), behind, |c| c.stencil("07", 0.4));
    c.team();
    c.set(Vec3::Y * 2.31, Quat::IDENTITY, |c| {
        c.both(|c| c.mark(&[(0.0, z + 0.78), (0.36, z + 0.78), (0.9, z + 0.1), (0.9, z - 0.14), (0.0, z + 0.42)]));
    });
    c.paint(orange);
    c.set(v(0.6, 2.30, z - 1.33), Quat::IDENTITY, |c| {
        for k in 0..3 {
            let x = k as f32 * 0.17 - 0.2;
            c.mark(&[(x, 0.16), (x + 0.09, 0.16), (x + 0.2, -0.16), (x + 0.11, -0.16)]);
        }
    });
    hatch(c, v(0.52, 2.31, z - 0.55), 0.29, grey);
    hatch(c, v(-0.5, 2.31, z - 0.2), 0.27, grey);
    // The commander's sight: a drum on a neck with a lit window.
    c.paint(slate);
    c.turned(
        v(0.66, 2.3, z + 0.22),
        Vec3::Y,
        &[(0.0, 0.2), (0.08, 0.2), (0.1, 0.13), (0.16, 0.13), (0.18, 0.19), (0.42, 0.18), (0.45, 0.12)],
        14,
    );
    c.glow();
    c.cuboid(v(0.66, 2.6, z + 0.39), v(0.18, 0.12, 0.04));
    // The gunner's sight in its box, beside the gun.
    c.paint(slate);
    c.tapered(2.24, [-0.85, -0.45, z + 0.5, z + 1.0], 2.5, [-0.8, -0.5, z + 0.5, z + 0.93]);
    c.glow();
    c.set(v(-0.65, 2.39, z + 0.97), turn(0.0, -0.25, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.22, 0.12, 0.03)));
    // The remote weapon station: mount, cradle, gun, ammunition, camera.
    c.paint(slate);
    c.turned(v(-0.5, 2.31, z - 0.82), Vec3::Y, &[(0.0, 0.24), (0.07, 0.22), (0.08, 0.13), (0.2, 0.12)], 16);
    c.cuboid(v(-0.5, 2.59, z - 0.85), v(0.2, 0.2, 0.42));
    c.paint(dark);
    c.cuboid(v(-0.76, 2.58, z - 0.86), v(0.24, 0.24, 0.34));
    c.cuboid(v(-0.28, 2.64, z - 0.72), v(0.16, 0.18, 0.22));
    c.glow();
    c.cuboid(v(-0.28, 2.64, z - 0.6), v(0.1, 0.1, 0.02));
    c.metal(rgb(0.13, 0.13, 0.14));
    c.turned(
        v(-0.5, 2.62, z - 0.66),
        Vec3::Z,
        &[(0.0, 0.05), (0.3, 0.05), (0.32, 0.028), (0.95, 0.028), (0.96, 0.045), (1.06, 0.045)],
        8,
    );
    // The bustle rack: a tube frame full of kit.
    c.metal(rgb(0.2, 0.2, 0.21));
    for y in [1.78, 1.98, 2.18] {
        c.wire(&[v(-1.25, y, z - 1.85), v(-1.15, y, z - 2.38), v(1.15, y, z - 2.38), v(1.25, y, z - 1.85)], 0.022, 5);
    }
    for x in [-1.15, -0.4, 0.4, 1.15] {
        c.rod(v(x, 1.72, z - 2.38), v(x, 2.2, z - 2.38), 0.022, 5);
    }
    c.matte(rgb(0.30, 0.31, 0.26));
    c.cuboid(v(-0.75, 1.93, z - 2.06), v(0.62, 0.36, 0.46));
    c.matte(rgb(0.42, 0.40, 0.33));
    c.rod(v(-0.35, 2.0, z - 2.1), v(0.62, 2.0, z - 2.1), 0.17, 10);
    c.matte(rgb(0.16, 0.16, 0.16));
    for x in [-0.1, 0.36] {
        c.rod(v(x - 0.03, 2.0, z - 2.1), v(x + 0.03, 2.0, z - 2.1), 0.18, 10);
    }
    c.paint(orange * 0.8);
    c.cuboid(v(0.88, 1.92, z - 2.08), v(0.32, 0.34, 0.4));
    // Aerials.
    c.metal(rgb(0.1, 0.1, 0.1));
    for x in [-1.0, 0.98] {
        c.turned(v(x, 2.2, z - 1.68), v(0.0, 1.0, -0.12), &[(0.0, 0.06), (0.12, 0.05), (0.14, 0.018), (1.5, 0.01)], 6);
    }

    // The gun in its mantlet, which nods with it.
    let trunnion = v(0.0, 1.98, z + 1.0);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.bevel = 0.04;
    c.paint(grey);
    c.loft(
        &[v(-0.38, 1.74, z + 0.9), v(0.38, 1.74, z + 0.9), v(0.38, 2.24, z + 0.9), v(-0.38, 2.24, z + 0.9)],
        &[v(-0.24, 1.83, z + 1.86), v(0.24, 1.83, z + 1.86), v(0.24, 2.14, z + 1.86), v(-0.24, 2.14, z + 1.86)],
    );
    c.paint(slate);
    let sleeve = [
        (0.0, 0.19),
        (0.12, 0.19),
        (0.14, 0.145),
        (1.1, 0.14),
        (1.12, 0.125),
        (1.16, 0.125),
        (1.18, 0.185),
        (1.75, 0.185),
        (1.8, 0.125),
        (1.85, 0.13),
        (2.9, 0.12),
        (2.92, 0.1),
        (3.3, 0.1),
        (3.32, 0.13),
        (3.52, 0.13),
        (3.52, 0.075),
        (3.4, 0.07),
    ];
    c.turned(v(0.0, 1.98, z + 1.84), Vec3::Z, &sleeve, 16);
    c.paint(orange);
    c.turned(v(0.0, 1.98, z + 4.55), Vec3::Z, &[(0.0, 0.127), (0.08, 0.127)], 16);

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

pub(super) fn warlord(c: &mut Clay) -> Finish {
    let steel = rgb(0.31, 0.335, 0.315);
    let deep = rgb(0.20, 0.215, 0.21);
    let brick = rgb(0.36, 0.375, 0.34);
    let red = rgb(0.58, 0.10, 0.07);
    let bone = rgb(0.78, 0.74, 0.62);

    let zs = [-2.1, -1.06, -0.05, 0.95, 1.95];
    let mut wheels: Vec<_> = zs.iter().map(|&z| (z, 0.57, 0.45)).collect();
    wheels.extend([(2.85, 0.74, 0.36), (-2.95, 0.72, 0.38)]);
    for side in [-1.0, 1.0] {
        c.belt(side * 1.5, 0.66, &wheels, rgb(0.22, 0.21, 0.20));
    }
    road_wheels(c, 1.8, 0.57, 0.42, 0.56, &zs, deep);
    road_wheels(c, 1.8, 0.73, 0.32, 0.56, &[2.85, -2.95], deep);

    // A boat of a hull: a sharp upper glacis over an undercut nose.
    c.bevel = 0.05;
    c.paint(deep);
    c.slab(-1.13, 1.13, &[(-3.1, 0.5), (2.35, 0.45), (3.1, 0.95), (-3.2, 1.0)]);
    c.paint(steel);
    c.slab(-1.2, 1.2, &[(-3.25, 0.98), (3.12, 0.92), (3.16, 1.02), (1.75, 1.56), (-3.25, 1.5)]);
    // Rounded fenders the width of the tracks, bent down at the ends.
    c.both(|c| {
        c.bevel = 0.03;
        c.paint(steel);
        c.cuboid(v(1.53, 1.24, -0.1), v(0.76, 0.07, 5.6));
        c.set(v(1.53, 1.15, 3.0), turn(0.0, 0.42, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.76, 0.06, 0.6)));
        c.set(v(1.53, 1.12, -3.15), turn(0.0, -0.5, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.76, 0.06, 0.6)));
        // Rubber flaps, then the heavy bricks along the front half of the skirt.
        c.matte(rgb(0.11, 0.11, 0.11));
        c.cuboid(v(1.9, 1.02, -0.1), v(0.04, 0.42, 5.5));
        for k in 0..5 {
            c.paint(if k % 2 == 0 { brick } else { brick * 0.88 });
            c.slab(
                1.92,
                2.08,
                &[
                    (2.6 - k as f32 * 0.62, 0.78),
                    (2.6 - k as f32 * 0.62, 1.26),
                    (2.03 - k as f32 * 0.62, 1.26),
                    (2.03 - k as f32 * 0.62, 0.78),
                ],
            );
            c.metal(rgb(0.2, 0.2, 0.2));
            c.rod(v(2.07, 1.02, 2.31 - k as f32 * 0.62), v(2.11, 1.02, 2.31 - k as f32 * 0.62), 0.05, 6);
        }
    });
    // Stowage on the fenders: bins with lids on the right, drums and a box on the left.
    for (k, z) in [0.9, -0.2, -1.4].into_iter().enumerate() {
        c.paint(if k == 1 { deep } else { steel });
        c.cuboid(v(1.56, 1.42, z), v(0.6, 0.3, 0.95));
        c.cuboid(v(1.56, 1.585, z), v(0.65, 0.05, 1.0));
        c.metal(rgb(0.18, 0.18, 0.18));
        for s in [-0.28, 0.28] {
            c.cuboid(v(1.88, 1.5, z + s), v(0.04, 0.13, 0.07));
        }
    }
    c.paint(steel);
    c.cuboid(v(-1.56, 1.42, 0.75), v(0.6, 0.3, 1.2));
    // The exhaust through the left fender, scorched.
    c.metal(rgb(0.20, 0.13, 0.09));
    c.tapered(1.28, [-1.9, -1.25, -1.9, -0.9], 1.5, [-1.86, -1.3, -1.8, -1.0]);
    grille(c, v(-1.58, 1.52, -1.4), 0.46, 0.7, 5, deep);
    rope(c, &[v(-1.3, 1.31, 2.4), v(-1.75, 1.31, 1.6), v(-1.82, 1.31, 0.3), v(-1.7, 1.31, -0.6)]);

    // Reactive bricks on the glacis, laid in courses that leave the driver his view.
    let slope = (0.54f32 / 1.41).atan();
    c.set(v(0.0, 1.29, 2.46), turn(0.0, slope, 0.0), |c| {
        c.bevel = 0.025;
        for row in 0..3 {
            for col in 0..4 {
                let x = (col as f32 - 1.5) * 0.56;
                c.paint(brick * (0.86 + 0.26 * scatter(row * 7 + col + 3)));
                c.cuboid(v(x, 0.06, 0.48 - row as f32 * 0.42), v(0.52, 0.13, 0.38));
            }
        }
        c.metal(rgb(0.2, 0.2, 0.2));
        for x in [-0.84, -0.28, 0.28, 0.84] {
            for row in 0..3 {
                c.turned(v(x, 0.12, 0.48 - row as f32 * 0.42), Vec3::Y, &[(0.0, 0.04), (0.03, 0.035)], 6);
            }
        }
    });
    hatch(c, v(0.0, 1.55, 1.42), 0.27, steel);
    c.both(|c| {
        headlight(c, v(0.95, 1.36, 2.62), 0.11, deep);
        // Brush guards.
        c.metal(rgb(0.16, 0.16, 0.16));
        c.wire(&[v(0.78, 1.2, 2.72), v(0.78, 1.52, 2.7), v(1.12, 1.52, 2.7), v(1.12, 1.2, 2.72)], 0.018, 5);
        c.metal(rgb(0.24, 0.24, 0.24));
        c.turned(v(0.7, 0.82, 3.0), Vec3::X, &[(0.0, 0.1), (0.12, 0.1)], 10);
    });

    // The engine deck: three rows of louvres and a tail plate with two drums and a log.
    grille(c, v(0.0, 1.53, -2.1), 1.9, 0.5, 5, deep);
    grille(c, v(-0.52, 1.53, -2.75), 0.86, 0.6, 5, deep);
    grille(c, v(0.52, 1.53, -2.75), 0.86, 0.6, 5, deep);
    for x in [-0.72, 0.72] {
        c.paint(if x < 0.0 { steel } else { red * 0.9 });
        let drum = [
            (-0.6, 0.27),
            (-0.58, 0.3),
            (-0.22, 0.3),
            (-0.2, 0.32),
            (-0.17, 0.3),
            (0.17, 0.3),
            (0.2, 0.32),
            (0.22, 0.3),
            (0.58, 0.3),
            (0.6, 0.27),
        ];
        c.turned(v(x, 1.55, -3.55), Vec3::X, &drum, 18);
        c.metal(rgb(0.15, 0.15, 0.15));
        for s in [-0.4, 0.4] {
            c.rod(v(x + s - 0.03, 1.55, -3.55), v(x + s + 0.03, 1.55, -3.55), 0.315, 18);
            c.cuboid(v(x + s, 1.26, -3.32), v(0.06, 0.08, 0.4));
        }
    }
    c.matte(rgb(0.27, 0.19, 0.12));
    c.rod(v(-1.45, 1.12, -3.42), v(1.45, 1.12, -3.42), 0.14, 9);

    // The turret: a low cast dome.
    let ring = v(0.0, 1.55, 0.05);
    c.paint(deep);
    c.turned(ring - Vec3::Y * 0.04, Vec3::Y, &[(0.0, 1.24), (0.12, 1.2)], 32);
    c.moving(Motion::Turret(ring));
    c.paint(steel);
    c.within(
        Affine3A::from_scale_rotation_translation(v(1.0, 1.0, 1.12), Quat::IDENTITY, ring + Vec3::Y * 0.06),
        |c| {
            c.turned(
                Vec3::ZERO,
                Vec3::Y,
                &[
                    (0.0, 1.3),
                    (0.14, 1.42),
                    (0.3, 1.38),
                    (0.46, 1.22),
                    (0.6, 0.98),
                    (0.7, 0.68),
                    (0.74, 0.3),
                    (0.745, 0.0),
                ],
                36,
            );
        },
    );
    // The collar: two courses of wedge bricks round the front, half lapped.
    c.bevel = 0.025;
    for (course, n, y, r, tip) in [(0, 9, 0.12, 1.58, 0.25), (1, 8, 0.44, 1.38, 0.75)] {
        for k in 0..n {
            let a = (k as f32 - (n - 1) as f32 / 2.0) * 0.27;
            // Room for the gun.
            if a.abs() < 0.2 && course == 0 {
                continue;
            }
            let at = ring + v(a.sin() * r, y + 0.06, a.cos() * r * 1.12);
            c.paint(brick * (0.85 + 0.3 * scatter(course * 31 + k + 40)));
            c.set(at, turn(a, -tip, 0.0), |c| {
                c.tapered(-0.16, [-0.2, 0.2, -0.13, 0.13], 0.16, [-0.18, 0.18, -0.13, 0.07]);
            });
        }
    }
    // Team plates over the brow, which every angle sees.
    c.both(|c| {
        c.team();
        for (a, w) in [(1.62f32, 0.36), (2.05, 0.36)] {
            c.set(ring + v(a.sin() * 1.36, 0.36, a.cos() * 1.36 * 1.12), turn(a, -0.42, 0.0), |c| {
                c.tapered(-0.15, [-w, w, -0.06, 0.08], 0.2, [-w * 0.86, w * 0.86, -0.06, 0.06]);
            });
        }
        smoke(c, ring + v(1.3, 0.62, 0.35), 5, deep);
    });
    // The commander's cupola with its ring of blocks, and the heavy machine gun behind a shield.
    let top = ring + v(0.5, 0.68, -0.28);
    c.paint(deep);
    c.turned(top - Vec3::Y * 0.08, Vec3::Y, &[(0.0, 0.44), (0.2, 0.42), (0.21, 0.34)], 20);
    for k in 0..6 {
        let a = k as f32 * TAU / 6.0 + 0.26;
        c.glow();
        c.set(top + v(a.sin() * 0.42, 0.05, a.cos() * 0.42), turn(a, 0.0, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(0.15, 0.06, 0.03))
        });
    }
    hatch(c, top + Vec3::Y * 0.11, 0.29, steel);
    c.metal(rgb(0.13, 0.13, 0.13));
    c.rod(top + v(0.0, 0.1, 0.42), top + v(0.0, 0.42, 0.42), 0.04, 8);
    c.turned(
        top + v(0.0, 0.45, 0.1),
        Vec3::Z,
        &[(0.0, 0.07), (0.55, 0.07), (0.57, 0.035), (1.35, 0.035), (1.36, 0.06), (1.5, 0.06)],
        8,
    );
    c.paint(steel);
    c.cuboid(top + v(-0.26, 0.42, 0.42), v(0.28, 0.42, 0.04));
    c.cuboid(top + v(0.26, 0.42, 0.42), v(0.28, 0.42, 0.04));
    c.paint(rgb(0.24, 0.27, 0.2));
    c.cuboid(top + v(0.17, 0.4, 0.28), v(0.16, 0.2, 0.26));
    hatch(c, ring + v(-0.48, 0.73, -0.2), 0.28, steel);
    // The searchlight beside the gun: a deep drum with a dark red eye.
    c.paint(deep);
    c.turned(
        ring + v(-0.62, 0.78, 0.72),
        Vec3::Z,
        &[(0.0, 0.12), (0.06, 0.24), (0.34, 0.26), (0.34, 0.22), (0.31, 0.2)],
        18,
    );
    c.paint(red * 0.6);
    c.turned(ring + v(-0.62, 0.78, 1.02), Vec3::Z, &[(0.0, 0.21), (0.03, 0.12), (0.035, 0.0)], 16);
    // Bins round the back of the dome, the snorkel and a bedroll.
    for k in 0..5 {
        let a = PI + (k as f32 - 2.0) * 0.42;
        c.paint(if k % 2 == 0 { steel * 0.92 } else { deep });
        c.set(ring + v(a.sin() * 1.55, 0.3, a.cos() * 1.55 * 1.1), turn(a, 0.0, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(0.6, 0.38, 0.34));
            c.cuboid(v(0.0, 0.2, 0.0), v(0.63, 0.04, 0.37));
        });
    }
    c.paint(deep);
    c.turned(
        ring + v(-1.05, 0.62, -1.42),
        Vec3::X,
        &[(0.0, 0.13), (0.04, 0.14), (0.95, 0.14), (0.97, 0.16), (1.03, 0.16), (1.05, 0.14), (2.06, 0.14), (2.1, 0.13)],
        12,
    );
    c.matte(rgb(0.34, 0.33, 0.24));
    c.rod(ring + v(-0.55, 0.66, -1.12), ring + v(0.6, 0.66, -1.12), 0.15, 9);
    // The number, large on the roof and on the bins behind.
    c.paint(bone);
    c.set(ring + v(0.0, 0.79, -0.66), Quat::from_rotation_y(PI) * Quat::from_rotation_x(0.16), |c| {
        c.stencil("318", 0.36)
    });
    c.metal(rgb(0.1, 0.1, 0.1));
    c.turned(
        ring + v(-0.95, 0.5, -0.9),
        v(-0.08, 1.0, -0.1),
        &[(0.0, 0.06), (0.1, 0.05), (0.12, 0.018), (1.7, 0.01)],
        6,
    );

    // The gun: thick, with its bore evacuator well forward.
    let trunnion = ring + v(0.0, 0.42, 1.0);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.paint(deep);
    c.bevel = 0.05;
    c.loft(
        &[v(-0.34, 0.1, 1.0), v(0.34, 0.1, 1.0), v(0.34, 0.68, 1.0), v(-0.34, 0.68, 1.0)].map(|p| p + ring),
        &[v(-0.24, 0.2, 1.78), v(0.24, 0.2, 1.78), v(0.24, 0.62, 1.78), v(-0.24, 0.62, 1.78)].map(|p| p + ring),
    );
    c.paint(steel);
    let gun = [
        (0.0, 0.23),
        (0.14, 0.23),
        (0.17, 0.17),
        (1.35, 0.155),
        (1.37, 0.24),
        (1.45, 0.255),
        (1.95, 0.255),
        (2.03, 0.24),
        (2.05, 0.15),
        (2.95, 0.14),
        (2.96, 0.17),
        (3.15, 0.17),
        (3.15, 0.09),
        (3.0, 0.085),
    ];
    c.turned(ring + v(0.0, 0.42, 1.75), Vec3::Z, &gun, 16);
    c.paint(red);
    for z in [2.3, 2.5] {
        c.turned(ring + v(0.0, 0.42, 1.75 + z), Vec3::Z, &[(0.0, 0.153), (0.09, 0.152)], 16);
    }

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

pub(super) fn scorpion(c: &mut Clay) -> Finish {
    let sand = rgb(0.56, 0.45, 0.29);
    let tan = rgb(0.64, 0.53, 0.36);
    let rust = rgb(0.42, 0.22, 0.11);
    let green = rgb(0.31, 0.37, 0.29);
    let blue = rgb(0.30, 0.40, 0.42);
    let primer = rgb(0.45, 0.17, 0.12);
    let sack = rgb(0.60, 0.51, 0.36);

    // Big wheels in the open, no skirts.
    let zs = [-1.95, -0.98, 0.0, 0.98, 1.95];
    let mut wheels: Vec<_> = zs.iter().map(|&z| (z, 0.56, 0.47)).collect();
    wheels.extend([(2.72, 0.72, 0.31), (-2.72, 0.74, 0.31)]);
    for side in [-1.0, 1.0] {
        c.belt(side * 1.32, 0.5, &wheels, rgb(0.27, 0.21, 0.16));
    }
    for (k, z) in zs.into_iter().enumerate() {
        // One spare off something else.
        road_wheels(c, 1.55, 0.56, 0.44, 0.4, &[z], if k == 3 { blue } else { sand * 0.8 });
    }
    road_wheels(c, 1.55, 0.73, 0.27, 0.4, &[2.72, -2.72], rust);

    c.bevel = 0.04;
    c.paint(sand * 0.8);
    c.slab(-1.02, 1.02, &[(-2.75, 0.55), (2.1, 0.48), (2.95, 0.98), (-2.85, 1.05)]);
    c.paint(sand);
    c.slab(-1.06, 1.06, &[(-2.9, 1.02), (2.92, 0.95), (2.98, 1.05), (1.5, 1.5), (-1.2, 1.5), (-2.9, 1.36)]);
    // Thin fenders, one bent, one half gone and patched.
    c.bevel = 0.015;
    c.paint(sand * 0.92);
    c.cuboid(v(1.36, 1.2, -0.2), v(0.6, 0.045, 4.9));
    c.set(v(1.36, 1.13, 2.5), turn(0.06, 0.3, 0.1), |c| c.cuboid(Vec3::ZERO, v(0.58, 0.04, 0.62)));
    c.cuboid(v(-1.36, 1.2, -0.9), v(0.6, 0.045, 3.4));
    c.paint(rust);
    c.set(v(-1.38, 1.22, 1.35), turn(-0.05, 0.05, -0.08), |c| c.cuboid(Vec3::ZERO, v(0.62, 0.05, 1.25)));
    // Scrap welded over the flanks at odd angles, above the wheels.
    let plates = [
        (1.7, 1.6, 1.0, 0.42, rust, 0.05),
        (1.7, 0.5, 0.95, 0.46, blue, -0.04),
        (1.71, -0.55, 1.05, 0.38, tan, 0.03),
        (1.7, -1.65, 0.95, 0.44, primer, -0.06),
        (-1.7, 1.25, 1.25, 0.44, green, 0.05),
        (-1.71, 0.0, 1.0, 0.4, rust, -0.05),
        (-1.7, -1.25, 1.25, 0.46, tan, 0.04),
    ];
    for (x, z, len, high, tint, roll) in plates {
        c.set(v(x, 1.08, z), turn(0.0, roll, if x > 0.0 { 0.1 } else { -0.1 }), |c| {
            c.paint(tint).cuboid(Vec3::ZERO, v(0.05, high, len));
            c.metal(rgb(0.3, 0.25, 0.2));
            for (a, b) in [(-0.4, -0.35), (0.4, -0.35), (-0.4, 0.35), (0.4, 0.35)] {
                let at = v(0.0, b * high, a * len);
                c.rod(at - Vec3::X * 0.045, at + Vec3::X * 0.045, 0.03, 5);
            }
        });
    }
    // A welded patch and the spare links on the glacis, sandbags heaped at its foot.
    let slope = (0.45f32 / 1.48).atan();
    c.set(v(0.0, 1.29, 2.2), turn(0.0, slope, 0.0), |c| {
        c.paint(green);
        c.set(v(0.42, 0.03, -0.2), turn(0.08, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.9, 0.05, 0.75)));
        c.paint(primer);
        c.set(v(-0.55, 0.03, -0.28), turn(-0.05, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.7, 0.05, 0.6)));
        for k in 0..7 {
            let x = (k as f32 - 3.0) * 0.32;
            c.matte(sack * (0.85 + 0.25 * scatter(k + 5)));
            c.lump(
                v(x, 0.12, 0.42 + 0.05 * scatter(k)),
                turn(0.15 * (scatter(k + 9) - 0.5), 0.0, 0.0),
                v(0.36, 0.2, 0.42),
                9,
            );
        }
        for k in 0..6 {
            let x = (k as f32 - 2.5) * 0.33;
            c.matte(sack * (0.85 + 0.25 * scatter(k + 25)));
            c.lump(v(x, 0.27, 0.36), turn(0.2 * (scatter(k + 19) - 0.5), 0.0, 0.0), v(0.36, 0.19, 0.38), 9);
        }
        c.metal(rgb(0.27, 0.2, 0.15));
        for k in 0..4 {
            c.cuboid(v(-0.75 + k as f32 * 0.5, 0.08, 0.0), v(0.44, 0.09, 0.2));
        }
    });
    hatch(c, v(0.0, 1.5, 1.12), 0.24, sand);
    headlight(c, v(0.85, 1.42, 2.1), 0.12, rust);
    headlight(c, v(-0.85, 1.4, 2.12), 0.09, blue);

    // The back: a grille, jerrycans, an oil drum, a crate and a tarp, roped down.
    grille(c, v(0.0, 1.44, -1.65), 1.4, 0.6, 5, rust);
    c.paint(blue);
    let drum = [
        (-0.5, 0.26),
        (-0.48, 0.29),
        (-0.18, 0.29),
        (-0.16, 0.31),
        (-0.13, 0.29),
        (0.13, 0.29),
        (0.16, 0.31),
        (0.18, 0.29),
        (0.48, 0.29),
        (0.5, 0.26),
    ];
    c.turned(v(0.45, 1.68, -2.5), Vec3::X, &drum, 16);
    c.matte(rgb(0.36, 0.26, 0.15));
    c.bevel = 0.02;
    c.set(v(-0.5, 1.62, -2.45), turn(0.12, 0.0, 0.0), |c| {
        c.cuboid(Vec3::ZERO, v(0.72, 0.42, 0.6));
        c.matte(rgb(0.27, 0.19, 0.11));
        for y in [-0.15, 0.0, 0.15] {
            c.cuboid(v(0.0, y, 0.0), v(0.75, 0.05, 0.63));
        }
    });
    for (k, z) in [-1.7, -1.35, -1.0].into_iter().enumerate() {
        c.paint([green, primer, green * 0.8][k]);
        c.cuboid(v(1.38, 1.46, z), v(0.4, 0.46, 0.2));
        c.metal(rgb(0.15, 0.15, 0.15));
        c.cuboid(v(1.38, 1.72, z), v(0.24, 0.05, 0.05));
    }
    // The roll on the fender is their flag, furled.
    c.team();
    c.lump(v(-1.36, 1.38, -0.9), turn(0.05, 0.0, 0.0), v(0.44, 0.34, 1.5), 10);
    c.matte(rgb(0.2, 0.17, 0.13));
    for z in [-1.3, -0.9, -0.5] {
        c.rod(v(-1.36, 1.38, z - 0.02), v(-1.36, 1.38, z + 0.02), 0.19, 10);
    }
    c.metal(rgb(0.2, 0.14, 0.1));
    c.turned(v(-0.95, 1.25, -2.75), v(-0.2, 0.35, -1.0), &[(0.0, 0.09), (0.5, 0.09), (0.5, 0.07), (0.4, 0.06)], 9);

    // The turret: eight riveted sides, high and narrow.
    let ring = v(0.0, 1.52, -0.1);
    c.paint(rust);
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 0.96), (0.12, 0.94)], 24);
    c.moving(Motion::Turret(ring));
    let z = ring.z;
    c.bevel = 0.035;
    c.paint(sand);
    c.plan_both(1.6, 2.26, 0.2, &[(0.5, z + 1.02), (0.98, z + 0.5), (1.02, z - 0.55), (0.62, z - 1.12)]);
    c.paint(tan);
    c.plan_both(2.25, 2.29, 0.02, &[(0.3, z + 0.7), (0.66, z + 0.34), (0.7, z - 0.42), (0.42, z - 0.8)]);
    c.metal(rgb(0.36, 0.29, 0.21));
    c.both(|c| {
        // Rivets along the joints of the sides.
        for (x, zz) in [(0.74, 0.76), (1.0, 0.45), (1.02, -0.5), (0.83, -0.83)] {
            for k in 0..4 {
                let y = 0.1 + k as f32 * 0.14;
                let lean = y / 0.66 * 0.2;
                let at = v(x - lean, 1.6 + y, z + zz * (1.0 - lean * 0.6));
                c.turned(at, v(x, 0.3, zz), &[(-0.02, 0.035), (0.025, 0.025)], 5);
            }
        }
    });
    // Add-on plates that don't match, held off the turret on stubs.
    c.bevel = 0.015;
    for (x, zz, yaw, w, h, tint) in [
        (1.12, 0.05, PI / 2.0, 0.95, 0.52, blue),
        (0.92, 0.88, 0.78, 0.7, 0.5, primer),
        (-1.12, 0.0, -PI / 2.0, 1.05, 0.5, rust),
        (-0.92, 0.88, -0.78, 0.72, 0.54, green),
    ] {
        c.set(v(x, 1.93, z + zz), turn(yaw, -0.26, 0.05), |c| {
            c.paint(tint).cuboid(Vec3::ZERO, v(w, h, 0.05));
            c.metal(rgb(0.3, 0.24, 0.18));
            for (a, b) in [(-0.4, -0.36), (0.4, -0.36), (-0.4, 0.36), (0.4, 0.36)] {
                c.rod(v(a * w, b * h, -0.1), v(a * w, b * h, 0.045), 0.03, 5);
            }
        });
    }
    // Their colour, slapped on: a daubed band on the roof and a cloth over the left side.
    c.team();
    c.bevel = 0.012;
    c.set(v(-0.98, 2.14, z - 0.05), turn(0.0, 0.0, 0.52), |c| c.cuboid(Vec3::ZERO, v(0.5, 0.035, 0.7)));
    c.set(v(0.0, 2.29, z + 0.32), Quat::IDENTITY, |c| {
        c.mark(&[
            (-0.6, 0.18),
            (-0.2, 0.24),
            (0.25, 0.2),
            (0.6, 0.15),
            (0.64, -0.16),
            (0.2, -0.12),
            (-0.3, -0.17),
            (-0.62, -0.12),
        ]);
    });
    hatch(c, v(0.32, 2.29, z - 0.32), 0.25, rust);
    // A machine gun on a pintle.
    c.metal(rgb(0.14, 0.13, 0.12));
    c.rod(v(-0.35, 2.28, z - 0.1), v(-0.35, 2.62, z - 0.1), 0.035, 7);
    c.turned(
        v(-0.35, 2.66, z - 0.45),
        Vec3::Z,
        &[(0.0, 0.055), (0.5, 0.055), (0.52, 0.028), (1.15, 0.028), (1.16, 0.045), (1.25, 0.045)],
        8,
    );
    c.paint(green);
    c.cuboid(v(-0.2, 2.62, z - 0.2), v(0.15, 0.18, 0.24));
    // The bar cage round the back, bowed and stuffed with bedding.
    c.metal(rgb(0.24, 0.18, 0.13));
    for k in 0..5 {
        let y = 1.72 + k as f32 * 0.13;
        c.wire(
            &[
                v(-1.18, y, z - 0.55),
                v(-1.0, y, z - 1.35),
                v(-0.45, y - 0.02, z - 1.66),
                v(0.5, y, z - 1.66),
                v(1.02, y, z - 1.32),
                v(1.18, y, z - 0.6),
            ],
            0.018,
            4,
        );
    }
    for (x, zz) in [(-1.0, 1.35), (-0.45, 1.66), (0.5, 1.66), (1.02, 1.32)] {
        c.rod(v(x, 1.68, z - zz), v(x, 2.29, z - zz), 0.025, 5);
        c.rod(v(x * 0.75, 1.85, z - zz * 0.7), v(x, 1.85, z - zz), 0.025, 5);
    }
    c.matte(rgb(0.43, 0.24, 0.17));
    c.lump(v(-0.35, 1.9, z - 1.34), turn(1.5, 0.0, 0.0), v(0.36, 0.36, 0.85), 9);
    c.matte(rgb(0.33, 0.35, 0.26));
    c.lump(v(0.42, 1.88, z - 1.32), turn(1.7, 0.0, 0.0), v(0.36, 0.33, 0.75), 9);
    // The aerial, a rag tied to it.
    c.metal(rgb(0.1, 0.1, 0.1));
    c.turned(
        v(-0.68, 2.2, z - 0.65),
        v(-0.06, 1.0, -0.12),
        &[(0.0, 0.05), (0.08, 0.045), (0.1, 0.018), (1.9, 0.01)],
        6,
    );

    // A strip of their colour flies from it.
    c.team();
    for (y, len) in [(3.62f32, 0.62), (3.50, 0.5), (3.38, 0.36)] {
        let up = y - 2.2;
        c.set(v(-0.68 - 0.06 * up, y, z - 0.65 - 0.12 * up), turn(0.35, 0.0, 0.0), |c| {
            c.cuboid(v(0.0, 0.0, -len / 2.0), v(0.02, 0.125, len))
        });
    }

    // A short gun, its sleeve bound in cloth, with a slotted brake.
    let trunnion = v(0.0, 1.95, z + 0.75);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.bevel = 0.04;
    c.paint(rust);
    c.loft(
        &[v(-0.36, 1.7, z + 0.7), v(0.36, 1.7, z + 0.7), v(0.36, 2.2, z + 0.7), v(-0.36, 2.2, z + 0.7)],
        &[v(-0.22, 1.79, z + 1.26), v(0.22, 1.79, z + 1.26), v(0.22, 2.11, z + 1.26), v(-0.22, 2.11, z + 1.26)],
    );
    c.paint(sand * 0.85);
    c.turned(v(0.0, 1.95, z + 1.22), Vec3::Z, &[(0.0, 0.18), (0.12, 0.18), (0.14, 0.125), (2.3, 0.105)], 14);
    c.matte(rgb(0.55, 0.47, 0.33));
    c.turned(
        v(0.0, 1.95, z + 1.85),
        Vec3::Z,
        &[(0.0, 0.13), (0.05, 0.16), (0.2, 0.145), (0.3, 0.17), (0.45, 0.15), (0.6, 0.165), (0.7, 0.12)],
        12,
    );
    c.metal(rgb(0.19, 0.17, 0.15));
    c.turned(
        v(0.0, 1.95, z + 3.5),
        Vec3::Z,
        &[
            (0.0, 0.11),
            (0.03, 0.17),
            (0.13, 0.17),
            (0.14, 0.11),
            (0.2, 0.11),
            (0.21, 0.17),
            (0.31, 0.17),
            (0.32, 0.11),
            (0.38, 0.11),
            (0.39, 0.17),
            (0.48, 0.16),
            (0.48, 0.08),
            (0.4, 0.075),
        ],
        14,
    );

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
