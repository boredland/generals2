//! What the AntiOrcCoalition drives, and the rest of what it flies: the farm's own machines, a parcel
//! van that isn't, and torpedoes for a navy without a sea.

use super::aoc::*;
use super::gla_buildings::wood;
use super::kit::*;
use super::tanks::{grille, hatch, headlight, rope, smoke, turn, v};
use super::*;

fn pink() -> Vec3 {
    rgb(0.90, 0.36, 0.50)
}

fn rubber() -> Vec3 {
    rgb(0.08, 0.08, 0.08)
}

/// The Tractor: great wheels behind, a loader in front, and a hook for whatever was left lying about.
pub(super) fn tractor(c: &mut Clay) -> Finish {
    axle(c, 1.42, -1.15, 0.98, 0.58, sunflower());
    axle(c, 1.18, 1.5, 0.56, 0.36, sunflower());
    c.bevel = 0.05;
    c.paint(loam()).cuboid(v(0.0, 0.86, 0.1), v(0.8, 0.5, 3.6));
    // The bonnet, its nose blunt, a grille and lamps in it.
    c.paint(olive());
    c.slab(-0.46, 0.46, &[(0.1, 1.0), (2.15, 0.95), (2.25, 1.15), (2.1, 1.66), (0.1, 1.82)]);
    c.paint(sunflower());
    c.both(|c| c.cuboid(v(0.48, 1.5, 1.05), v(0.03, 0.1, 1.9)));
    c.set(v(0.0, 1.34, 2.24), turn(0.0, PI / 2.0 - 0.15, 0.0), |c| grille(c, Vec3::ZERO, 0.62, 0.42, 5, loam()));
    c.both(|c| headlight(c, v(0.36, 1.5, 2.24), 0.1, loam()));
    c.metal(rgb(0.2, 0.17, 0.15)).turned(
        v(0.34, 1.7, 1.3),
        Vec3::Y,
        &[(0.0, 0.07), (0.3, 0.07), (0.32, 0.12), (0.8, 0.12), (0.82, 0.06), (1.15, 0.06)],
        10,
    );
    // Mudguards over the big wheels.
    let speck = std::mem::replace(&mut c.speck, 0.0);
    c.paint(olive());
    c.both(|c| {
        let arc: Vec<_> = (0..=6)
            .map(|k| k as f32 / 6.0 * 2.5 - 0.95)
            .map(|a| v(1.12, 1.0 + a.cos() * 1.13, -1.15 + a.sin() * 1.13))
            .collect();
        strap(c, &arc, Vec3::X, 0.62, 0.05);
    });
    c.speck = speck;
    // The cab: glass all round between posts, the owner's colour on its roof.
    glass(c).tapered(1.55, [-0.62, 0.62, -1.65, -0.02], 2.72, [-0.56, 0.56, -1.55, -0.2]);
    c.paint(olive() * 0.8);
    for (x, z0, z1) in [(-0.63, -1.65, -1.55), (0.63, -1.65, -1.55), (-0.63, -0.02, -0.2), (0.63, -0.02, -0.2)] {
        c.rod(v(x, 1.5, z0), v(x * 0.9, 2.75, z1), 0.05, 6);
    }
    c.cuboid(v(0.0, 1.45, -0.85), v(1.34, 0.22, 1.7));
    c.team().cuboid(v(0.0, 2.8, -0.88), v(1.36, 0.14, 1.62));
    c.set(v(0.0, 2.875, -0.88), FLAT, |c| {
        c.matte(chalk());
        orc(c, 1.05, loam() * 0.6);
    });
    c.glow().turned(v(0.56, 2.87, -0.2), Vec3::Y, &[(0.0, 0.08), (0.14, 0.08), (0.18, 0.04)], 9);
    // The loader and its bucket, toothed, raised a little.
    c.paint(sunflower());
    c.both(|c| {
        strap(c, &[v(0.72, 1.62, 0.25), v(0.72, 1.6, 1.4), v(0.72, 0.75, 2.7)], Vec3::X, 0.13, 0.17);
        gunmetal(c).rod(v(0.72, 0.95, 0.8), v(0.72, 1.35, 1.8), 0.05, 7);
        c.paint(sunflower());
    });
    c.cuboid(v(0.0, 1.1, 2.28), v(1.45, 0.13, 0.13));
    c.paint(loam() * 1.3);
    c.slab(-1.2, 1.2, &[(2.66, 0.34), (3.5, 0.24), (3.52, 0.3), (2.8, 0.42), (2.72, 1.05), (2.62, 1.05)]);
    c.both(|c| c.slab(1.14, 1.2, &[(2.66, 0.34), (3.5, 0.26), (2.72, 1.05)]));
    c.metal(tape());
    for k in 0..6 {
        c.cuboid(v((k as f32 - 2.5) * 0.43, 0.27, 3.58), v(0.13, 0.06, 0.24));
    }
    // Behind: a towing arm, chain and the rope.
    c.paint(sunflower());
    c.both(|c| c.rod(v(0.4, 0.75, -1.6), v(0.06, 0.62, -2.75), 0.07, 6));
    c.metal(tape()).turned(v(0.0, 0.52, -2.8), Vec3::Y, &[(0.0, 0.09), (0.32, 0.09)], 8);
    c.lump(v(0.0, 0.86, -2.8), FLAT, v(0.18, 0.12, 0.18), 7);
    c.paint(loam()).cuboid(v(0.0, 1.32, -1.95), v(0.9, 0.36, 0.4));
    rope(c, &[v(-0.36, 1.53, -2.05), v(0.0, 1.56, -1.85), v(0.36, 1.53, -2.05), v(0.42, 1.1, -2.2)]);
    finish()
}

/// The Combine: it harvests supplies.
pub(super) fn combine(c: &mut Clay) -> Finish {
    axle(c, 1.4, 1.05, 0.78, 0.55, sunflower());
    axle(c, 1.15, -1.9, 0.5, 0.36, sunflower());
    c.bevel = 0.06;
    c.paint(sage());
    c.slab(-1.02, 1.02, &[(-2.7, 1.05), (1.4, 0.75), (1.7, 1.1), (1.6, 1.75), (-2.5, 1.95), (-2.95, 1.6)]);
    c.paint(olive());
    c.both(|c| c.cuboid(v(1.04, 1.45, -0.9), v(0.07, 0.52, 2.5)));
    c.both(|c| c.paint(sunflower()).cuboid(v(1.09, 1.72, -0.9), v(0.03, 0.09, 2.5)));
    c.set(v(0.0, 1.62, -2.76), turn(0.0, -0.9, 0.0), |c| grille(c, Vec3::ZERO, 1.4, 0.6, 5, loam()));
    // The bin, open, full of other people's crates.
    c.paint(olive() * 0.9);
    let (x0, x1, z0, z1) = (-1.05, 1.05, -2.2, 0.35);
    for (at, size) in [
        (v(x0, 2.2, (z0 + z1) / 2.0), v(0.08, 0.62, z1 - z0)),
        (v(x1, 2.2, (z0 + z1) / 2.0), v(0.08, 0.62, z1 - z0)),
        (v(0.0, 2.2, z0), v(x1 - x0, 0.62, 0.08)),
        (v(0.0, 2.2, z1), v(x1 - x0, 0.62, 0.08)),
    ] {
        c.cuboid(at, size);
    }
    for k in 0..8u32 {
        let (x, z) = ((k % 2) as f32 - 0.5, (k / 2) as f32);
        c.set(
            v(x * 0.96, 2.16 + 0.2 * scatter(k), -1.85 + z * 0.62),
            turn(0.4 * (scatter(k + 7) - 0.5), 0.0, 0.0),
            |c| {
                c.matte([rgb(0.55, 0.40, 0.23), rgb(0.62, 0.47, 0.28), sage(), rgb(0.50, 0.36, 0.20)][k as usize % 4]);
                c.cuboid(Vec3::ZERO, v(0.8, 0.62, 0.55));
                c.matte(chalk() * 0.8).cuboid(v(0.0, 0.0, 0.0), v(0.82, 0.64, 0.09));
            },
        );
    }
    // Its spout, folded back along the bin.
    c.paint(sunflower()).wire(&[v(1.2, 1.6, 0.1), v(1.3, 2.65, 0.1), v(1.3, 2.7, -2.4), v(1.3, 2.45, -2.75)], 0.13, 9);
    // The cab.
    glass(c).tapered(1.75, [-0.62, 0.62, 0.55, 1.75], 2.72, [-0.6, 0.6, 0.6, 1.95]);
    c.paint(olive() * 0.8).cuboid(v(0.0, 1.74, 1.18), v(1.4, 0.12, 1.36));
    c.both(|c| c.rod(v(0.62, 1.75, 1.72), v(0.6, 2.72, 1.93), 0.045, 6));
    c.team().cuboid(v(0.0, 2.78, 1.25), v(1.4, 0.13, 1.5));
    c.set(v(0.0, 2.85, 1.25), FLAT, |c| {
        c.matte(chalk());
        orc(c, 1.0, loam() * 0.6);
    });
    c.both(|c| headlight(c, v(0.5, 2.6, 2.0), 0.09, loam()));
    // The header: a trough, a throat, points in front and the reel over it.
    c.paint(olive());
    c.loft(
        &[v(-0.5, 0.75, 1.5), v(0.5, 0.75, 1.5), v(0.5, 1.3, 1.5), v(-0.5, 1.3, 1.5)],
        &[v(-0.7, 0.3, 2.5), v(0.7, 0.3, 2.5), v(0.7, 0.8, 2.5), v(-0.7, 0.8, 2.5)],
    );
    c.paint(sunflower());
    c.slab(-1.95, 1.95, &[(2.4, 0.2), (3.35, 0.14), (3.35, 0.2), (2.6, 0.32), (2.5, 0.95), (2.4, 0.95)]);
    c.both(|c| {
        c.slab(1.9, 1.98, &[(2.4, 0.2), (3.75, 0.14), (3.3, 0.6), (2.5, 0.98)]);
        c.paint(loam()).rod(v(1.85, 0.95, 2.45), v(1.85, 0.74, 3.0), 0.05, 6);
        c.paint(sunflower());
    });
    c.metal(tape());
    for k in 0..13 {
        c.cuboid(v((k as f32 - 6.0) * 0.3, 0.17, 3.45), v(0.05, 0.05, 0.3));
    }
    c.axle(0.45, |c| {
        let hub = v(0.0, 0.74, 3.0);
        c.paint(loam()).rod(hub - Vec3::X * 1.85, hub + Vec3::X * 1.85, 0.06, 7);
        for k in 0..5 {
            let a = k as f32 * TAU / 5.0;
            let out = v(0.0, a.sin(), a.cos()) * 0.45;
            c.matte(wood()).rod(hub + out - Vec3::X * 1.82, hub + out + Vec3::X * 1.82, 0.04, 5);
            for x in [-1.7, 0.0, 1.7] {
                c.rod(hub + Vec3::X * x, hub + out + Vec3::X * x, 0.03, 4);
            }
        }
    });
    finish()
}

/// The Doorstop: a wedge on tracks with a machine gun and a welcome mat.
pub(super) fn doorstop(c: &mut Clay) -> Finish {
    c.speck = 0.45;
    tracks(
        c,
        &Tracks {
            x: 0.82,
            width: 0.36,
            r: 0.24,
            zs: &[-0.85, -0.3, 0.25, 0.8],
            ends: &[(1.25, 0.42, 0.17), (-1.35, 0.46, 0.2)],
            disc: sunflower(),
        },
    );
    c.bevel = 0.04;
    c.paint(olive());
    c.slab(-0.62, 0.62, &[(-1.45, 0.3), (1.75, 0.18), (1.78, 0.26), (0.1, 0.82), (-1.45, 1.0)]);
    c.both(|c| c.cuboid(v(0.82, 0.84, -0.1), v(0.44, 0.05, 2.5)));
    // The mat, on the slope in front.
    c.set(v(0.0, 0.57, 0.98), turn(0.0, 0.325, 0.0), |c| {
        c.matte(rgb(0.42, 0.29, 0.15)).cuboid(Vec3::ZERO, v(1.12, 0.05, 0.88));
        c.matte(rgb(0.25, 0.17, 0.09));
        for z in [-0.38, 0.38] {
            c.cuboid(v(0.0, 0.01, z), v(1.12, 0.05, 0.07));
        }
        c.set(Vec3::Y * 0.02, FLAT, |c| {
            c.matte(chalk());
            orc(c, 0.68, rgb(0.25, 0.17, 0.09));
        });
    });
    c.paint(loam()).cuboid(v(0.35, 1.08, -1.1), v(0.4, 0.26, 0.5));
    c.matte(tape()).cuboid(v(0.35, 1.08, -1.05), v(0.42, 0.28, 0.1));
    if !c.far {
        aerial(c, v(-0.45, 0.98, -1.25), 1.35);
    }
    c.paint(sunflower()).turned(v(-0.45, 2.0, -1.37), Vec3::Y, &[(0.0, 0.03), (0.3, 0.05), (0.34, 0.0)], 7);

    let ring = v(0.0, 0.95, -0.35);
    c.paint(loam()).turned(ring - Vec3::Y * 0.08, Vec3::Y, &[(0.0, 0.42), (0.14, 0.4)], 18);
    c.moving(Motion::Turret(ring));
    c.paint(sage());
    c.plan_both(1.04, 1.3, 0.05, &[(0.2, 0.1), (0.36, -0.05), (0.36, -0.62), (0.2, -0.75)]);
    c.team().cuboid(v(0.0, 1.33, -0.52), v(0.5, 0.07, 0.36));
    c.both(|c| {
        c.paint(olive());
        c.set(v(0.36, 1.58, -0.05), turn(0.25, -0.12, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.36, 0.52, 0.05)));
    });
    c.paint(sunflower() * 0.9).cuboid(v(0.42, 1.38, -0.38), v(0.2, 0.32, 0.46));
    c.paint(loam()).cuboid(v(-0.4, 1.62, -0.3), v(0.2, 0.22, 0.3));
    glass(c).turned(v(-0.4, 1.63, -0.16), Vec3::Z, &[(0.0, 0.075), (0.05, 0.05)], 10);

    let trunnion = v(0.0, 1.6, -0.3);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    gunmetal(c);
    c.cuboid(v(0.0, 1.6, -0.3), v(0.17, 0.2, 0.82));
    c.rod(v(0.0, 1.3, -0.3), v(0.0, 1.55, -0.3), 0.07, 8);
    c.turned(
        v(0.0, 1.62, 0.08),
        Vec3::Z,
        &[(0.0, 0.07), (0.5, 0.07), (0.52, 0.04), (1.15, 0.036), (1.16, 0.065), (1.34, 0.065), (1.34, 0.03)],
        10,
    );
    c.matte(rgb(0.62, 0.44, 0.16)).wire(&[v(0.34, 1.52, -0.36), v(0.22, 1.68, -0.36), v(0.08, 1.63, -0.36)], 0.045, 5);
    finish()
}

/// The Dry-Dock Torpedo: a torpedo on pram wheels, with its lifebelt, for when the navy ran out of sea.
pub(super) fn torpedo(c: &mut Clay) -> Finish {
    c.speck = 0.35;
    for z in [1.05, -1.05] {
        axle(c, 0.86, z, 0.34, 0.2, sunflower());
    }
    c.bevel = 0.03;
    c.matte(wood());
    c.both(|c| c.cuboid(v(0.36, 0.46, 0.0), v(0.13, 0.13, 3.1)));
    for z in [-1.05, 1.05] {
        c.cuboid(v(0.0, 0.4, z), v(1.35, 0.12, 0.2));
    }
    let y = 0.88;
    let at = v(0.0, y, -2.0);
    c.paint(tape() * 0.8);
    c.turned(at, Vec3::Z, &[(0.0, 0.1), (0.5, 0.33), (0.9, 0.42), (3.1, 0.42), (3.12, 0.41)], 20);
    c.team().turned(at, Vec3::Z, &[(1.15, 0.425), (1.16, 0.432), (1.85, 0.432), (1.86, 0.425)], 20);
    c.paint(sunflower()).turned(at, Vec3::Z, &[(3.1, 0.42), (3.45, 0.41), (3.75, 0.31), (3.92, 0.15), (3.95, 0.0)], 20);
    c.metal(tape()).turned(at, Vec3::Z, &[(3.9, 0.06), (4.12, 0.05), (4.14, 0.0)], 8);
    // Teeth, painted on by somebody.
    c.both(|c| {
        for k in 0..5 {
            let z = 1.18 + k as f32 * 0.1;
            c.set(v(0.432, y - 0.07, z), turn(0.0, 0.0, -PI / 2.0 - 0.15), |c| {
                c.matte(chalk()).mark(&[(-0.11, -0.05), (0.11, 0.0), (-0.11, 0.05)]);
            });
        }
        c.set(v(0.36, y + 0.21, 1.36), turn(0.0, 0.0, -1.0), |c| {
            c.matte(chalk()).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.1), (0.015, 0.09)], 12);
            c.matte(rubber()).turned(Vec3::Y * 0.012, Vec3::Y, &[(0.0, 0.05), (0.015, 0.045)], 10);
        });
    });
    c.matte(loam());
    for z in [-0.95, 0.72] {
        c.turned(v(0.0, y, z), Vec3::Z, &[(0.0, 0.435), (0.1, 0.435)], 18);
    }
    // Fins and the screw, which still turns.
    c.paint(olive());
    for k in 0..4 {
        c.set(v(0.0, y, 0.0), Quat::from_rotation_z((k as f32 + 0.5) * PI / 2.0), |c| {
            c.slab(-0.025, 0.025, &[(-1.95, 0.12), (-1.35, 0.3), (-1.45, 0.62), (-1.9, 0.62)]);
        });
    }
    c.prop(v(0.0, y, -2.08), SPIN_SLOW, |c| {
        c.metal(rgb(0.62, 0.44, 0.16));
        for k in 0..3 {
            c.set(v(0.0, y, -2.08), Quat::from_rotation_z(k as f32 * TAU / 3.0), |c| {
                c.set(v(0.0, 0.24, 0.0), turn(0.6, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.2, 0.36, 0.03)));
            });
        }
        c.turned(v(0.0, y, -2.2), Vec3::Z, &[(0.0, 0.03), (0.08, 0.09), (0.2, 0.09)], 9);
    });
    // The periscope and the lifebelt hung on it.
    c.paint(tape()).wire(&[v(0.0, y + 0.38, -0.05), v(0.0, y + 1.0, -0.05), v(0.0, y + 1.08, 0.1)], 0.06, 8);
    glass(c).turned(v(0.0, y + 1.07, 0.1), Vec3::Z, &[(0.0, 0.07), (0.06, 0.06)], 9);
    let belt = |a: f32| v(0.0, y + 0.62, -0.05) + v(a.sin() * 0.27, a.cos() * 0.27 * 0.9, -0.1 + 0.1 * a.cos());
    for k in 0..8 {
        c.matte(if k % 2 == 0 { rgb(0.80, 0.26, 0.10) } else { chalk() });
        c.rod(belt(k as f32 * TAU / 8.0), belt((k + 1) as f32 * TAU / 8.0), 0.075, 7);
    }
    finish()
}

const SPIN_SLOW: f32 = 4.0;

/// The Swatter: a fat bullet with four screws that catches other people's drones, a fly swatter for a
/// nose.
pub(super) fn swatter(c: &mut Clay) -> Finish {
    c.speck = 0.2;
    c.bevel = 0.02;
    let y = 1.0;
    c.paint(chalk() * 0.9).turned(
        v(0.0, y, -1.05),
        Vec3::Z,
        &[(0.0, 0.12), (0.12, 0.24), (0.6, 0.33), (1.3, 0.33), (1.75, 0.22), (1.95, 0.08)],
        18,
    );
    c.team().turned(v(0.0, y, -0.62), Vec3::Z, &[(0.0, 0.31), (0.0, 0.335), (0.62, 0.345), (0.62, 0.31)], 18);
    c.both(|c| {
        for (z, dir) in [(0.42, 1.0), (-0.72, -1.0)] {
            c.paint(loam());
            c.rod(v(0.25, y, z * 0.7), v(0.98, y + 0.1, z), 0.05, 6);
            screw(c, v(0.98, y + 0.32, z), 0.56, 0.1, sunflower(), dir);
        }
    });
    c.paint(sunflower());
    for k in [-1.0f32, 1.0] {
        c.set(v(0.0, y, -0.95), Quat::from_rotation_z(k * 0.7), |c| {
            c.slab(-0.02, 0.02, &[(-0.2, 0.15), (0.2, 0.2), (-0.05, 0.62), (-0.25, 0.62)]);
        });
    }
    // The handle and the paddle, holes and all.
    c.paint(sunflower()).rod(v(0.0, y, 0.8), v(0.0, y, 1.35), 0.04, 6);
    let (w, d, z) = (0.36, 0.42, 1.75);
    c.wire(&[v(-w, y, z - d), v(w, y, z - d), v(w, y, z + d), v(-w, y, z + d), v(-w, y, z - d)], 0.045, 6);
    for k in 1..if c.far { 2 } else { 6 } {
        let t = k as f32 / 6.0 * 2.0 - 1.0;
        c.rod(v(t * w, y, z - d), v(t * w, y, z + d), 0.018, 4);
        c.rod(v(-w, y, z + t * d), v(w, y, z + t * d), 0.018, 4);
    }
    if c.far {
        c.cuboid(v(0.0, y, z), v(w * 2.0, 0.02, d * 2.0));
    }
    // One fly, stopped.
    c.matte(rubber()).lump(v(0.1, y + 0.05, z + 0.05), turn(0.5, 0.0, 0.0), v(0.12, 0.08, 0.2), 7);
    glass(c).turned(v(0.0, y - 0.24, 0.42), v(0.0, -0.5, 1.0), &[(0.0, 0.13), (0.1, 0.12), (0.14, 0.0)], 12);
    Finish { dusty: 0.08, grain: 0.7, reach: 0.8, ..finish() }
}

/// The Special Delivery: a courier's lorry whose roof opens.
pub(super) fn delivery(c: &mut Clay) -> Finish {
    for z in [2.05, -1.35, -2.25] {
        axle(c, 1.2, z, 0.5, 0.36, tape());
    }
    c.bevel = 0.05;
    c.paint(loam()).cuboid(v(0.0, 0.8, -0.25), v(1.2, 0.28, 6.0));
    cab(c, 2.1, 1.2, 3.05, 0.78, 2.3, 0.62, chalk() * 0.95, loam());
    c.set(v(0.0, 2.36, 1.6), FLAT, |c| {
        c.team().cuboid(Vec3::ZERO, v(1.5, 0.12, 0.6));
        c.glow().cuboid(v(0.0, 0.02, 0.3), v(1.2, 0.08, 0.05));
    });
    // The box, in brown paper colours with a ribbon of the owner's round it.
    let (x, z0, z1, y0, y1) = (1.24, -3.2, 0.95, 0.98, 2.85);
    let card = rgb(0.60, 0.45, 0.27);
    c.paint(card);
    c.both(|c| c.cuboid(v(x, (y0 + y1) / 2.0, (z0 + z1) / 2.0), v(0.08, y1 - y0, z1 - z0)));
    for z in [z0, z1] {
        c.cuboid(v(0.0, (y0 + y1) / 2.0, z), v(x * 2.0, y1 - y0, 0.08));
    }
    c.cuboid(v(0.0, y0, (z0 + z1) / 2.0), v(x * 2.0, 0.1, z1 - z0));
    c.matte(rgb(0.07, 0.07, 0.07)).cuboid(v(0.0, 2.2, (z0 + z1) / 2.0), v(x * 1.94, 0.04, (z1 - z0) * 0.96));
    c.team();
    c.both(|c| c.cuboid(v(x + 0.05, (y0 + y1) / 2.0, -1.1), v(0.04, y1 - y0, 0.42)));
    // This way up; and an address nobody lives at.
    c.both(|c| {
        c.set(v(x + 0.05, 1.95, 0.25), turn(PI / 2.0, 0.0, 0.0) * turn(0.0, PI / 2.0, 0.0), |c| {
            c.matte(loam());
            for s in [-0.28, 0.28] {
                c.mark(&[(s, -0.4), (s + 0.18, -0.1), (s - 0.18, -0.1)]);
                c.mark(&[(s - 0.06, -0.12), (s + 0.06, -0.12), (s + 0.06, 0.32), (s - 0.06, 0.32)]);
            }
            c.mark(&[(-0.5, 0.4), (0.5, 0.4), (0.5, 0.48), (-0.5, 0.48)]);
        });
        c.matte(chalk()).cuboid(v(x + 0.05, 1.9, -2.3), v(0.02, 0.7, 1.0));
        c.matte(loam());
        for k in 0..3 {
            c.cuboid(v(x + 0.065, 2.08 - k as f32 * 0.17, -2.3), v(0.02, 0.06, 0.8 - 0.15 * k as f32));
        }
    });
    // Drones inside, and the two leaves of the roof, laid back.
    for k in 0..6 {
        let at = v((k % 2) as f32 * 1.05 - 0.52, 2.27, 0.35 - (k / 2) as f32 * 1.3);
        small(c, at, 0.15 * k as f32, if k % 3 == 0 { sunflower() } else { chalk() });
    }
    for (s, open) in [(-1.0f32, 1.95), (1.0, 0.62)] {
        c.set(v(s * x, y1, -1.12), turn(0.0, 0.0, -s * open), |c| {
            c.paint(card * 0.93).cuboid(v(-s * x / 2.0, 0.03, 0.0), v(x, 0.07, 4.2));
            c.team().cuboid(v(-s * x / 2.0, 0.05, 0.02), v(x + 0.02, 0.07, 0.42));
        });
    }
    c.paint(loam()).cuboid(v(0.0, 0.86, -3.22), v(2.4, 0.2, 0.12));
    c.both(|c| c.glow().cuboid(v(1.0, 0.86, -3.29), v(0.22, 0.12, 0.05)));
    finish()
}

/// A cruise missile along `+Z` from its tail at `at`, `l` long and `r` thick, its engine on its back.
pub(super) fn cruiser(c: &mut Clay, at: Vec3, l: f32, r: f32, body: Vec3, nose: Vec3, span: f32) {
    let z = |t: f32| at + Vec3::Z * l * t;
    c.paint(body).turned(
        at,
        Vec3::Z,
        &[(0.0, r * 0.55), (l * 0.1, r * 0.9), (l * 0.2, r), (l * 0.8, r), (l * 0.84, r * 0.97)],
        16,
    );
    c.paint(nose).turned(
        z(0.84),
        Vec3::Z,
        &[(0.0, r * 0.97), (l * 0.07, r * 0.8), (l * 0.13, r * 0.42), (l * 0.16, 0.0)],
        16,
    );
    c.paint(body * 0.92);
    let c0 = l * 0.13;
    c.both(|c| {
        let (a, b) = (z(0.52), z(0.5) + v(span, r * 0.1, 0.0));
        c.loft(
            &[
                a + v(r * 0.6, -0.03, -c0 / 2.0),
                a + v(r * 0.6, -0.03, c0 / 2.0),
                a + v(r * 0.6, 0.05, c0 / 2.0),
                a + v(r * 0.6, 0.05, -c0 / 2.0),
            ],
            &[
                b + v(0.0, -0.02, -c0 / 2.6),
                b + v(0.0, -0.02, c0 / 2.6),
                b + v(0.0, 0.02, c0 / 2.6),
                b + v(0.0, 0.02, -c0 / 2.6),
            ],
        );
        c.set(z(0.04), turn(0.0, 0.0, 0.35), |c| c.cuboid(v(r * 1.5, 0.0, 0.05), v(r * 2.2, 0.04, l * 0.08)));
    });
    c.cuboid(z(0.04) + v(0.0, r * 1.5, 0.0), v(0.04, r * 1.8, l * 0.09));
    // The engine, off something older.
    let pod = z(0.1) + v(0.0, r * 1.75, 0.0);
    c.paint(rgb(0.30, 0.31, 0.30));
    c.turned(
        pod,
        Vec3::Z,
        &[
            (0.0, r * 0.3),
            (0.0, r * 0.42),
            (l * 0.1, r * 0.62),
            (l * 0.24, r * 0.66),
            (l * 0.26, r * 0.56),
            (l * 0.2, r * 0.45),
            (0.0, r * 0.3),
        ],
        14,
    );
    c.matte(rgb(0.03, 0.03, 0.03)).turned(pod + Vec3::Z * l * 0.18, Vec3::Z, &[(0.0, r * 0.5), (0.03, r * 0.5)], 12);
    c.paint(body * 0.8).cuboid(z(0.2) + v(0.0, r * 1.1, 0.0), v(0.09, r * 0.6, l * 0.12));
}

/// The Budget Cruise: a cruise missile on a farm lorry, the price still on it.
pub(super) fn budget_cruise(c: &mut Clay) -> Finish {
    offer(c, false)
}

/// The Two-for-One Cruise: a second one beside it, wings folded, and a tag that says so.
pub(super) fn two_for_one(c: &mut Clay) -> Finish {
    offer(c, true)
}

fn offer(c: &mut Clay, two: bool) -> Finish {
    for z in [2.1, -1.2, -2.15] {
        axle(c, 1.2, z, 0.5, 0.36, sage());
    }
    c.bevel = 0.05;
    c.paint(loam()).cuboid(v(0.0, 0.8, -0.2), v(1.2, 0.28, 6.0));
    cab(c, 2.05, 1.35, 3.2, 0.78, 2.2, 0.8, olive(), sunflower());
    c.matte(wood());
    for k in 0..7 {
        c.matte(wood() * (0.8 + 0.4 * scatter(k as u32)))
            .cuboid(v((k as f32 - 3.0) * 0.34, 1.0, -1.0), v(0.32, 0.1, 4.3));
    }
    c.both(|c| c.paint(olive()).cuboid(v(1.2, 1.2, -1.0), v(0.06, 0.36, 4.2)));
    crate_side(c);
    // The ramp, which turns on its bed: rails, props, a trampoline spring or two.
    let ring = v(0.0, 1.06, -1.35);
    c.paint(loam()).turned(ring, Vec3::Y, &[(0.0, 0.72), (0.1, 0.7)], 20);
    c.moving(Motion::Turret(ring));
    c.set(v(0.0, 1.4, -2.7), turn(0.0, -0.27, 0.0), |c| {
        c.paint(sunflower());
        let rail = if two { 0.52 } else { 0.3 };
        c.both(|c| c.cuboid(v(rail, 0.0, 2.1), v(0.12, 0.16, 4.8)));
        for z in [0.2, 1.5, 2.8, 4.2] {
            c.cuboid(v(0.0, -0.03, z), v(rail * 2.0 + 0.02, 0.09, 0.14));
        }
        let speck = std::mem::replace(&mut c.speck, 0.0);
        let load = [(-0.46, olive(), 0.52), (0.46, sunflower(), 0.52)];
        for (x, nose, span) in if two { load.to_vec() } else { vec![(0.0, olive(), 1.35)] } {
            cruiser(c, v(x, 0.42, 0.1), 5.1, 0.31, chalk(), nose, span);
            c.team().turned(v(x, 0.42, 3.25), Vec3::Z, &[(0.0, 0.31), (0.0, 0.325), (0.5, 0.325), (0.5, 0.31)], 16);
        }
        c.speck = speck;
        // The tag on its string.
        let x = if two { 0.46 } else { 0.0 };
        c.matte(loam()).wire(&[v(x + 0.2, 0.62, 3.95), v(x + 0.5, 0.75, 4.0)], 0.015, 4);
        c.set(v(x + 0.72, 0.78, 4.0), turn(0.0, 0.35, 0.1), |c| {
            c.matte(sunflower()).plan(
                -0.015,
                0.015,
                0.0,
                &[(-0.28, 0.0), (-0.16, -0.2), (0.34, -0.2), (0.34, 0.2), (-0.16, 0.2)],
            );
            c.set(v(0.08, 0.012, 0.0), FLAT, |c| {
                c.matte(loam()).stencil(if two { "241" } else { "99" }, if two { 0.2 } else { 0.26 })
            });
        });
    });
    gunmetal(c);
    c.both(|c| {
        c.rod(v(0.34, 1.12, -0.9), v(0.32, 1.98, -0.6), 0.05, 6);
        c.rod(v(0.34, 1.12, -1.7), v(0.32, 1.9, -0.75), 0.04, 6);
    });
    finish()
}

/// What rides along on the Budget Cruise's bed.
fn crate_side(c: &mut Clay) {
    c.paint(olive() * 0.8).cuboid(v(0.85, 1.32, 0.75), v(0.55, 0.5, 0.6));
    c.paint(sunflower());
    drum(c, v(-0.88, 1.05, 0.72), Vec3::Y, 0.72, 0.25);
    aerial(c, v(0.8, 2.2, 1.5), 1.4);
}

/// The Budget Cruise's missile on its way: as on its lorry, the price tag trailing.
pub(super) fn cruise_missile(c: &mut Clay) -> Finish {
    c.speck = 0.2;
    let y = 0.9;
    cruiser(c, v(0.0, y, -1.9), 3.9, 0.3, sage(), sunflower(), 1.25);
    c.team().turned(v(0.0, y, -0.9), Vec3::Z, &[(0.0, 0.3), (0.0, 0.315), (0.4, 0.315), (0.4, 0.3)], 16);
    c.matte(chalk() * 0.6).wire(&[v(0.0, y - 0.3, -0.9), v(0.05, y - 0.42, -1.6), v(0.0, y - 0.4, -2.1)], 0.02, 5);
    c.set(v(0.0, y - 0.42, -2.35), turn(0.0, 0.2, 0.35), |c| {
        c.matte(chalk()).cuboid(Vec3::ZERO, v(0.34, 0.03, 0.55));
        c.matte(rgb(0.62, 0.10, 0.07)).cuboid(v(0.0, 0.02, 0.05), v(0.2, 0.012, 0.3));
    });
    Finish { dusty: 0.05, grain: 0.8, ..finish() }
}

/// One of the Flamboyance: a very pink missile with a beak and an eye for its work.
pub(super) fn flamboyant(c: &mut Clay) -> Finish {
    c.speck = 0.3;
    let (y, r) = (1.3, 0.42);
    let at = v(0.0, y, -2.9);
    cruiser(c, at, 5.6, r, pink(), rgb(0.09, 0.08, 0.08), 2.1);
    c.paint(chalk()).turned(
        v(0.0, y, 1.5),
        Vec3::Z,
        &[(0.0, r * 1.0), (0.02, r * 1.03), (0.3, r * 0.99), (0.32, r * 0.9)],
        16,
    );
    c.both(|c| {
        c.set(v(r * 0.86, y + r * 0.52, 1.2), turn(0.0, 0.0, -1.02), |c| {
            c.matte(sunflower()).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.13), (0.02, 0.12)], 13);
            c.matte(rubber()).turned(Vec3::Y * 0.015, Vec3::Y, &[(0.0, 0.065), (0.02, 0.055)], 10);
        });
        // Darker feathers at the wing's end.
        c.paint(rgb(0.09, 0.08, 0.08)).cuboid(v(2.0, y + 0.045, -0.1), v(0.42, 0.055, 0.6));
        // And its legs, trailing.
        c.paint(pink() * 0.85).wire(
            &[v(0.14, y - 0.32, -2.2), v(0.17, y - 0.4, -3.1), v(0.17, y - 0.34, -3.9)],
            0.035,
            5,
        );
        c.cuboid(v(0.17, y - 0.33, -4.0), v(0.17, 0.03, 0.26));
    });
    c.team().turned(v(0.0, y, -1.6), Vec3::Z, &[(0.0, r), (0.0, r * 1.03), (0.5, r * 1.03), (0.5, r)], 16);
    Finish { dusty: 0.05, grain: 1.0, ..finish() }
}

/// The same, small, on the rails of its launcher.
pub(super) fn chick(c: &mut Clay, at: Vec3, l: f32) {
    cruiser(c, at, l, l * 0.075, pink(), rgb(0.09, 0.08, 0.08), l * 0.135);
}

/// The plastic kind, for a lawn, `h` tall.
pub(super) fn lawn_bird(c: &mut Clay, at: Vec3, yaw: f32, h: f32) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        gunmetal(c);
        for x in [-0.04, 0.04] {
            c.rod(v(x * h, 0.0, 0.0), v(x * h, h * 0.55, 0.0), 0.02 * h, 4);
        }
        c.paint(pink());
        c.lump(v(0.0, h * 0.62, -0.05 * h), turn(0.0, -0.2, 0.0), v(0.26, 0.28, 0.52) * h, 10);
        c.wire(
            &[
                v(0.0, 0.66, 0.17) * h,
                v(0.0, 0.82, 0.28) * h,
                v(0.0, 0.98, 0.18) * h,
                v(0.0, 1.06, 0.24) * h,
                v(0.0, 1.02, 0.34) * h,
            ],
            0.042 * h,
            7,
        );
        c.matte(rubber()).rod(v(0.0, 1.02, 0.34) * h, v(0.0, 0.94, 0.42) * h, 0.035 * h, 6);
    });
}

/// A sheet of paper `w` by `l` in the frame's XZ plane, `n` lines typed on it and a stamp in the corner.
fn form(c: &mut Clay, w: f32, l: f32, n: usize) {
    c.matte(chalk()).cuboid(Vec3::ZERO, v(w, 0.03, l));
    c.matte(loam());
    for k in 0..n {
        let z = l * ((k as f32 + 0.7) / (n as f32 + 0.6) - 0.5);
        let short = if k % 3 == 2 { 0.45 } else { 0.76 };
        c.cuboid(v(w * (short - 0.8) / 2.0, 0.018, z), v(w * short, 0.012, l * 0.3 / n as f32));
    }
    c.set(v(w * 0.24, 0.02, l * 0.3), turn(0.4, 0.0, 0.0), |c| {
        c.matte(rgb(0.62, 0.10, 0.07)).turned(Vec3::ZERO, Vec3::Y, &[(0.0, w * 0.17), (0.018, w * 0.16)], 14);
        c.matte(chalk()).cuboid(v(0.0, 0.012, 0.0), v(w * 0.24, 0.02, w * 0.05));
    });
}

/// The Loaner: somebody else's howitzer, whole, washed and numbered, and due back a while ago.
pub(super) fn loaner(c: &mut Clay) -> Finish {
    c.speck = 0.45;
    let (green, dark) = (rgb(0.33, 0.39, 0.34), rgb(0.22, 0.26, 0.24));
    tracks(
        c,
        &Tracks {
            x: 1.42,
            width: 0.56,
            r: 0.33,
            zs: &[-2.35, -1.6, -0.85, -0.1, 0.65, 1.4, 2.1],
            ends: &[(2.85, 0.76, 0.32), (-3.05, 0.74, 0.32)],
            disc: green * 0.9,
        },
    );
    c.bevel = 0.045;
    c.paint(dark);
    c.slab(-1.08, 1.08, &[(-3.2, 0.45), (2.4, 0.42), (3.05, 0.9), (-3.3, 1.05)]);
    c.paint(green);
    c.slab(-1.72, 1.72, &[(-3.35, 1.08), (3.1, 1.02), (3.2, 1.14), (1.5, 1.56), (-3.3, 1.6)]);
    // Skirts, all six of them, all alike: that is how one knows it is not from here.
    c.both(|c| {
        for k in 0..6 {
            c.paint(green * 0.94).cuboid(v(1.77, 1.02, 2.4 - k as f32 * 1.05), v(0.08, 0.5, 0.99));
        }
        headlight(c, v(1.35, 1.3, 2.75), 0.1, dark);
        c.paint(dark).cuboid(v(1.05, 0.8, -3.4), v(0.5, 0.75, 0.16));
        c.glow().cuboid(v(1.5, 1.35, -3.34), v(0.24, 0.12, 0.05));
    });
    // The terms, taped to the slope in front.
    c.set(v(-0.62, 1.42, 2.3), turn(0.0, (0.42f32 / 1.7).atan(), 0.0), |c| {
        c.set(v(0.0, 0.0, 0.0), turn(0.12, 0.0, 0.0), |c| {
            form(c, 0.85, 1.05, 6);
            c.matte(tape());
            for x in [-0.4, 0.4] {
                c.set(v(x, 0.025, -0.5), turn(-x * 2.0, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.3, 0.02, 0.12)));
            }
        });
    });
    hatch(c, v(0.85, 1.56, 1.1), 0.25, green);
    grille(c, v(-0.75, 1.58, 0.95), 1.1, 0.7, 6, dark);

    let ring = v(0.0, 1.58, -1.15);
    c.paint(dark).turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.34), (0.14, 1.3)], 28);
    c.moving(Motion::Turret(ring));
    // A turret like a removal van.
    c.bevel = 0.07;
    c.paint(green);
    c.plan_both(1.7, 2.95, 0.12, &[(0.72, 0.75), (1.52, 0.2), (1.56, -2.7), (1.3, -3.15)]);
    c.bevel = 0.03;
    c.paint(dark).cuboid(v(0.0, 2.3, -3.18), v(1.9, 0.8, 0.16));
    // The roof: the owner's panel with a fresh emblem, hatches, a sight.
    c.team().cuboid(v(0.42, 2.96, -1.65), v(1.5, 0.06, 1.7));
    c.set(v(0.42, 2.995, -1.65), FLAT, |c| {
        c.matte(chalk());
        orc(c, 1.35, loam() * 0.6);
    });
    hatch(c, v(-0.85, 2.95, -0.75), 0.3, green);
    c.paint(dark).cuboid(v(0.75, 3.05, -0.35), v(0.36, 0.26, 0.42));
    glass(c).cuboid(v(0.75, 3.08, -0.13), v(0.26, 0.14, 0.03));
    // The calendar on the roof: a square for each day, the last one long struck out.
    c.set(v(-0.85, 2.96, -2.0), FLAT, |c| {
        c.matte(chalk()).cuboid(Vec3::ZERO, v(0.86, 0.04, 1.0));
        c.matte(rgb(0.62, 0.10, 0.07)).cuboid(v(0.0, 0.01, -0.41), v(0.86, 0.04, 0.18));
        for k in 0..12 {
            let at = v((k % 4) as f32 * 0.19 - 0.285, 0.02, (k / 4) as f32 * 0.24 - 0.16);
            c.matte(tape()).cuboid(at, v(0.14, 0.015, 0.17));
        }
        c.matte(rgb(0.62, 0.10, 0.07));
        for a in [-0.75, 0.75] {
            c.set(v(0.285, 0.035, 0.32), turn(a, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.07, 0.02, 0.36)));
        }
    });
    // Its number in the inventory, on both flanks: the most ordinary number there is.
    for s in [-1.0f32, 1.0] {
        c.set(v(s * 1.52, 2.35, -1.6), turn(s * PI / 2.0, 0.0, 0.0) * turn(0.0, PI / 2.0 - 0.1, 0.0), |c| {
            c.matte(chalk()).cuboid(Vec3::ZERO, v(1.5, 0.05, 0.62));
            c.set(v(0.0, 0.035, 0.0), FLAT, |c| c.matte(loam()).stencil("0815", 0.42));
        });
    }
    c.both(|c| smoke(c, v(1.25, 2.5, 0.3), 4, dark));
    aerial(c, v(-1.3, 2.95, -2.85), 1.8);
    c.paint(dark);
    c.turned(v(0.0, 2.3, 0.6), Vec3::Z, &[(0.0, 0.62), (0.2, 0.55)], 18);

    let trunnion = v(0.0, 2.3, 0.45);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.set(trunnion, turn(0.0, -0.2, 0.0), |c| {
        c.paint(green);
        c.turned(
            Vec3::ZERO,
            Vec3::Z,
            &[
                (0.0, 0.44),
                (0.5, 0.36),
                (0.55, 0.23),
                (1.9, 0.2),
                (1.92, 0.29),
                (2.45, 0.29),
                (2.47, 0.18),
                (4.5, 0.145),
            ],
            16,
        );
        gunmetal(c);
        c.turned(Vec3::Z * 4.45, Vec3::Z, &[(0.0, 0.15), (0.05, 0.25), (0.25, 0.25), (0.28, 0.16)], 14);
        c.turned(Vec3::Z * 4.72, Vec3::Z, &[(0.0, 0.16), (0.05, 0.25), (0.27, 0.23), (0.27, 0.1), (0.05, 0.1)], 14);
        // The tag still on it, as on anything borrowed.
        c.matte(loam()).wire(&[v(0.0, 0.17, 3.9), v(0.28, 0.12, 3.92), v(0.42, 0.1, 3.95)], 0.02, 4);
        c.set(v(0.82, 0.12, 3.95), turn(0.0, 0.15, 0.0), |c| {
            c.matte(sunflower()).plan(
                -0.02,
                0.02,
                0.0,
                &[(-0.42, 0.0), (-0.28, -0.24), (0.42, -0.24), (0.42, 0.24), (-0.28, 0.24)],
            );
            c.matte(loam());
            for z in [-0.1, 0.0, 0.1] {
                c.cuboid(v(0.08, 0.022, z), v(0.5, 0.012, 0.045));
            }
        });
    });
    Finish { dusty: 0.06, ..finish() }
}

/// The Attack 'Ems: a tall missile that has been to every office, the form with all its ticks on its
/// back.
pub(super) fn attack_ems(c: &mut Clay) -> Finish {
    c.speck = 0.3;
    let (y, r, z0) = (1.0, 0.5, -2.7);
    let at = v(0.0, y, z0);
    let body = rgb(0.50, 0.53, 0.42);
    c.paint(body).turned(at, Vec3::Z, &[(0.0, 0.4), (0.12, 0.46), (0.3, r), (3.9, r)], 20);
    c.paint(chalk()).turned(at, Vec3::Z, &[(3.9, r), (4.4, 0.42), (4.95, 0.24), (5.25, 0.1), (5.3, 0.0)], 20);
    c.paint(sunflower()).turned(at, Vec3::Z, &[(3.72, r), (3.72, r + 0.02), (3.9, r + 0.02), (3.9, r)], 20);
    c.team().turned(at, Vec3::Z, &[(0.95, r), (0.95, r + 0.025), (1.6, r + 0.025), (1.6, r)], 20);
    gunmetal(c).turned(at, Vec3::Z, &[(0.1, 0.2), (-0.12, 0.33), (-0.12, 0.37), (0.05, 0.36)], 16);
    c.glow().turned(at, Vec3::Z, &[(-0.02, 0.27), (-0.05, 0.0)], 14);
    for k in 0..4 {
        c.set(v(0.0, y, 0.0), Quat::from_rotation_z((k as f32 + 0.5) * PI / 2.0), |c| {
            c.paint(body * 0.75);
            c.slab(-0.03, 0.03, &[(z0 + 0.1, 0.4), (z0 + 0.85, 0.44), (z0 + 0.45, 1.12), (z0 + 0.1, 1.12)]);
        });
    }
    // The form: three boxes ticked, one after long thought.
    c.set(v(0.0, y + r + 0.01, 0.05), FLAT, |c| {
        c.matte(chalk()).cuboid(Vec3::ZERO, v(0.72, 0.05, 1.7));
        for k in 0..4 {
            let z = -0.6 + k as f32 * 0.36;
            c.matte(loam()).cuboid(v(-0.2, 0.025, z), v(0.22, 0.012, 0.22));
            c.matte(chalk()).cuboid(v(-0.2, 0.03, z), v(0.15, 0.014, 0.15));
            c.matte(loam()).cuboid(v(0.13, 0.025, z), v(0.32, 0.012, 0.07));
            c.matte(rgb(0.10, 0.42, 0.16));
            c.wire(&[v(-0.29, 0.045, z - 0.02), v(-0.2, 0.045, z + 0.09), v(-0.04, 0.045, z - 0.17)], 0.025, 5);
        }
    });
    // Stamps, one from each office, and a seal on its ribbon.
    for (a, z, tint) in [
        (0.95f32, 0.55, rgb(0.62, 0.10, 0.07)),
        (-0.95, 0.75, rgb(0.62, 0.10, 0.07)),
        (1.05, -0.35, rgb(0.13, 0.20, 0.42)),
        (-1.0, -0.2, rgb(0.13, 0.20, 0.42)),
    ] {
        c.set(v(a.sin() * r, y + a.cos() * r, z), turn(0.0, 0.0, -a), |c| {
            c.matte(tint).turned(-Vec3::Y * 0.03, Vec3::Y, &[(0.0, 0.24), (0.045, 0.23)], 16);
            c.set(v(0.0, 0.02, 0.0), turn(0.5, 0.0, 0.0), |c| c.matte(chalk()).cuboid(Vec3::ZERO, v(0.32, 0.02, 0.07)));
        });
    }
    Finish { dusty: 0.05, grain: 1.0, ..finish() }
}
