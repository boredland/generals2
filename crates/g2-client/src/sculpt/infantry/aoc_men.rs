//! The AntiOrcCoalition's people: whatever they wore to work that morning, and a good vest.

use super::*;
use crate::sculpt::aoc::{finish, loam, olive, sage, sunflower, tape};

/// The Gamer: a hood over a headset, goggles like a shoebox, a controller in both hands and the
/// next two drones on his back.
pub(in crate::sculpt) fn gamer(c: &mut Clay) -> Finish {
    player(c, false)
}

/// The Pro Gamer: the same in his sponsor's jersey, and he has brought the chair, three drones on its back.
pub(in crate::sculpt) fn pro_gamer(c: &mut Clay) -> Finish {
    player(c, true)
}

/// A racing seat's back on his own, with a head rest, and `drone` strapped to it three times.
fn chair(c: &mut Clay, drone: impl Fn(&mut Clay, usize, f32)) {
    let back = [
        (-0.2, 1.1),
        (0.2, 1.1),
        (0.34, 1.32),
        (0.36, 1.95),
        (0.27, 2.2),
        (0.19, 2.62),
        (-0.19, 2.62),
        (-0.27, 2.2),
        (-0.36, 1.95),
        (-0.34, 1.32),
    ];
    c.set(v(0.0, 0.0, -0.36), turn(0.0, -PI / 2.0 + 0.06, 0.0), |c| {
        // Upright, its front to his back: the outline is drawn lying down and tipped up.
        let flat: Vec<_> = back.iter().map(|&(x, y)| (x, y)).collect();
        c.matte(black()).plan(-0.07, 0.05, 0.03, &flat);
        c.matte(sunflower());
        c.both(|c| {
            c.wire(&[v(0.3, 0.06, 1.34), v(0.325, 0.06, 1.94), v(0.245, 0.06, 2.2), v(0.17, 0.06, 2.56)], 0.035, 6)
        });
        c.team().cuboid(v(0.0, 0.065, 2.42), v(0.2, 0.03, 0.14));
    });
    for k in 0..3 {
        drone(c, k, 2.12 - 0.38 * k as f32);
    }
    // Two castors, for later.
    c.matte(steel());
    c.both(|c| {
        c.rod(v(0.16, 1.14, -0.38), v(0.26, 0.98, -0.5), 0.022, 6);
        c.turned(v(0.235, 0.94, -0.52), Vec3::X, &[(0.0, 0.055), (0.05, 0.055)], 10);
    });
}

fn player(c: &mut Clay, pro: bool) -> Finish {
    let hoodie = if pro { rgb(0.72, 0.70, 0.62) } else { rgb(0.23, 0.25, 0.29) };
    let facing = turn(-0.1, 0.0, 0.0);
    // Track-suit trousers with a stripe, and bright trainers.
    stand(c, Legs { cloth: rgb(0.16, 0.17, 0.19), boot: rgb(0.72, 0.70, 0.64), shin: Shin::Loose, sides: 12 });
    c.moving(on(Limb::Body));
    pelvis(c, hoodie * 0.8, 12);
    c.matte(hoodie);
    skirt(c, [(1.46, 0.0, 0.3, 0.225), (1.16, 0.0, 0.33, 0.26)], (0.0, 0.0), (7.0, 0.03), (26, 3));
    c.set(Vec3::ZERO, facing, |c| {
        c.within(Affine3A::from_scale(v(1.04, 1.0, 1.1)), |c| ribs(c, hoodie, 16, 0.02));
        // A plate carrier in olive, pockets full of batteries.
        c.bevel = 0.03;
        c.matte(olive());
        c.cuboid(v(0.0, 1.7, 0.225), v(0.46, 0.46, 0.09));
        c.both(|c| {
            c.cuboid(v(0.19, 1.98, 0.02), v(0.11, 0.07, 0.46));
            c.cuboid(v(0.345, 1.62, 0.0), v(0.07, 0.2, 0.42));
        });
        for (k, x) in [-0.15, 0.0, 0.15].into_iter().enumerate() {
            c.matte(olive() * 0.75).cuboid(v(x, 1.55, 0.3), v(0.125, 0.2, 0.09));
            c.matte([sunflower(), tape(), sunflower()][k]).cuboid(v(x, 1.67, 0.3), v(0.09, 0.07, 0.06));
        }
        let drone = |c: &mut Clay, k: usize, y: f32| {
            c.set(v(0.0, y, -0.6 - 0.02 * k as f32), turn(0.0, -PI / 2.0 + 0.12, 0.0), |c| {
                c.matte(rgb(0.12, 0.12, 0.13));
                for a in [0.85, -0.85] {
                    c.set(Vec3::ZERO, turn(a, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.05, 0.03, 0.62)));
                }
                c.matte(if k.is_multiple_of(2) { sunflower() } else { tape() })
                    .cuboid(v(0.0, 0.05, 0.0), v(0.12, 0.08, 0.24));
                for (x, z) in [(0.23, 0.2), (-0.23, 0.2), (0.23, -0.2), (-0.23, -0.2)] {
                    c.matte(rgb(0.30, 0.31, 0.32)).turned(v(x, 0.03, z), Vec3::Y, &[(0.0, 0.15), (0.012, 0.15)], 12);
                    c.matte(black()).turned(v(x, 0.03, z), Vec3::Y, &[(0.0, 0.035), (0.035, 0.03)], 7);
                }
            });
        };
        if pro {
            // His sponsor, a sunflower, across a yellow yoke.
            c.matte(sunflower());
            c.both(|c| c.lump(v(0.35, 1.93, 0.0), turn(0.0, 0.0, -0.4), v(0.26, 0.13, 0.28), 10));
            c.matte(black()).turned(v(0.0, 1.86, 0.27), Vec3::Z, &[(0.0, 0.055), (0.02, 0.05)], 10);
            chair(c, drone);
            return;
        }
        // The pack: a frame, a roll of matting, the aerials.
        c.matte(loam() * 1.2);
        sack(c, v(0.0, 1.66, -0.4), 0.56, 0.62, 0.3);
        c.matte(sage() * 0.7).rod(v(-0.32, 1.33, -0.4), v(0.32, 1.33, -0.4), 0.09, 9);
        c.matte(steel());
        c.wire(&[v(0.22, 1.9, -0.45), v(0.24, 2.95, -0.52)], 0.016, 5);
        c.matte(sunflower()).turned(v(0.24, 2.95, -0.52), Vec3::Y, &[(0.0, 0.035), (0.1, 0.04), (0.14, 0.0)], 8);
        c.matte(black()).cuboid(v(-0.2, 2.22, -0.5), v(0.02, 0.5, 0.05));
        // Two drones strapped flat to it, propellers and all.
        for (k, y) in [1.9, 1.52].into_iter().enumerate() {
            drone(c, k, y);
        }
        // The side's sign on the pack's lid.
        c.team().cuboid(v(0.0, 1.985, -0.4), v(0.5, 0.05, 0.28));
    });
    face(c, skin(0), rgb(0.35, 0.22, 0.10), true, 14);
    // The hood, up, and its opening.
    c.team();
    let rings = [
        (2.03, -0.07, 0.2, 0.19),
        (2.14, -0.07, 0.205, 0.215),
        (2.3, -0.05, 0.212, 0.222),
        (2.46, -0.035, 0.2, 0.218),
        (2.57, -0.04, 0.145, 0.165),
        (2.62, -0.05, 0.05, 0.06),
        (2.625, -0.05, 0.0, 0.0),
    ];
    rounds(c, &rings, 18, 2.2, 0.02);
    // Headset over the hood.
    c.matte(black());
    c.both(|c| {
        c.turned(v(0.19, 2.31, 0.0), Vec3::X, &[(0.0, 0.1), (0.05, 0.11), (0.09, 0.085)], 12);
        c.wire(&[v(0.23, 2.38, 0.0), v(0.2, 2.56, -0.01), v(0.1, 2.655, -0.02), v(0.0, 2.68, -0.02)], 0.024, 6);
    });
    c.matte(sunflower());
    c.both(|c| c.turned(v(0.275, 2.31, 0.0), Vec3::X, &[(0.0, 0.055), (0.012, 0.05)], 10));
    c.matte(black()).wire(&[v(0.24, 2.27, 0.05), v(0.2, 2.17, 0.17), v(0.06, 2.15, 0.25)], 0.013, 5);
    // The goggles: a box with a strap, two stub aerials and a stripe of tape.
    c.bevel = 0.025;
    c.matte(rgb(0.10, 0.10, 0.11)).cuboid(v(0.0, 2.345, 0.235), v(0.36, 0.2, 0.2));
    c.bevel = 0.012;
    c.matte(rgb(0.24, 0.42, 0.46)).cuboid(v(0.0, 2.35, 0.337), v(0.28, 0.1, 0.012));
    c.matte(tape()).cuboid(v(0.12, 2.345, 0.24), v(0.06, 0.21, 0.21));
    c.matte(black());
    c.both(|c| {
        c.rod(v(0.14, 2.43, 0.2), v(0.23, 2.62, 0.18), 0.014, 5);
        c.turned(v(0.23, 2.61, 0.18), v(0.4, 1.0, 0.0), &[(0.0, 0.04), (0.04, 0.045), (0.06, 0.02)], 8);
    });

    // With no gun to lower, the arms stay as they are.
    c.moving(on(Limb::Body));
    let bare = skin(0);
    arm(c, -1.0, shoulder(facing, -1.0), v(-0.17, 1.6, 0.52), turn(0.0, 0.6, 0.5), sleeve(hoodie, bare));
    arm(c, 1.0, shoulder(facing, 1.0), v(0.19, 1.6, 0.52), turn(0.0, 0.6, -0.5), sleeve(hoodie, bare));
    c.set(v(0.01, 1.63, 0.58), turn(0.0, 0.55, 0.0), |c| {
        c.bevel = 0.03;
        c.matte(rgb(0.82, 0.80, 0.74));
        c.cuboid(Vec3::ZERO, v(0.36, 0.09, 0.2));
        c.both(|c| c.lump(v(0.17, -0.02, 0.06), turn(0.3, 0.0, 0.0), v(0.13, 0.12, 0.24), 9));
        c.matte(black());
        c.both(|c| {
            c.rod(v(0.1, 0.04, -0.02), v(0.1, 0.1, -0.02), 0.014, 5);
            c.turned(v(0.1, 0.09, -0.02), Vec3::Y, &[(0.0, 0.03), (0.02, 0.034), (0.025, 0.02)], 8);
        });
        c.rod(v(0.0, 0.03, -0.1), v(0.0, 0.1, -0.32), 0.015, 5);
        c.matte(sunflower()).cuboid(v(0.0, 0.05, 0.03), v(0.06, 0.012, 0.03));
    });
    done(finish())
}

/// Work trousers, or jeans, over boots.
fn work(cloth: Vec3) -> Legs {
    Legs { cloth, boot: rgb(0.20, 0.15, 0.10), shin: Shin::Loose, sides: 12 }
}

/// A jacket to the hip and a carrier over it with `pockets`.
fn jacketed(c: &mut Clay, cloth: Vec3, vest: Vec3, facing: Quat) {
    c.moving(on(Limb::Body));
    pelvis(c, cloth * 0.8, 12);
    c.matte(cloth);
    skirt(c, [(1.46, 0.0, 0.295, 0.22), (1.12, 0.0, 0.335, 0.27)], (0.0, 0.05), (6.0, 0.035), (26, 3));
    c.set(Vec3::ZERO, facing, |c| {
        c.within(Affine3A::from_scale(v(1.03, 1.0, 1.08)), |c| ribs(c, cloth, 16, 0.018));
        c.bevel = 0.03;
        c.matte(vest);
        c.cuboid(v(0.0, 1.7, 0.225), v(0.46, 0.46, 0.09));
        c.cuboid(v(0.0, 1.72, -0.225), v(0.46, 0.5, 0.09));
        c.both(|c| {
            c.cuboid(v(0.19, 1.98, 0.0), v(0.11, 0.07, 0.48));
            c.cuboid(v(0.345, 1.62, 0.0), v(0.07, 0.2, 0.46));
        });
    });
}

/// The Volunteer: a baker's jeans, a hunter's jacket, a good vest and his grandfather's rifle.
pub(in crate::sculpt) fn volunteer(c: &mut Clay) -> Finish {
    let (jeans, coat) = (rgb(0.21, 0.27, 0.36), sage() * 0.85);
    stand(c, work(jeans));
    jacketed(c, coat, olive() * 0.85, chest());
    c.set(Vec3::ZERO, chest(), |c| {
        for (k, x) in [-0.15, 0.0, 0.15].into_iter().enumerate() {
            c.matte(olive() * [0.7, 0.62, 0.7][k]).cuboid(v(x, 1.57, 0.3), v(0.125, 0.24, 0.09));
        }
        // The shoulders in the owner's colour, taped on.
        c.team();
        c.both(|c| c.lump(v(0.375, 1.93, 0.0), turn(0.0, 0.0, -0.4), v(0.24, 0.14, 0.26), 10));
        // A rucksack with a loaf and a rolled mat.
        c.matte(loam() * 1.3);
        sack(c, v(0.0, 1.62, -0.42), 0.48, 0.52, 0.27);
        c.matte(rgb(0.66, 0.42, 0.19)).lump(v(0.1, 1.95, -0.42), turn(0.3, 0.0, 0.5), v(0.16, 0.16, 0.5), 9);
        c.matte(sunflower()).rod(v(-0.3, 1.32, -0.4), v(0.3, 1.32, -0.4), 0.085, 9);
    });
    face(c, skin(0), rgb(0.42, 0.29, 0.14), true, 14);
    // A bobble hat, knitted by somebody who worries.
    c.team();
    let hat = [
        (2.38, 0.0, 0.165, 0.19),
        (2.4, 0.0, 0.18, 0.205),
        (2.47, 0.0, 0.18, 0.205),
        (2.48, 0.0, 0.166, 0.19),
        (2.58, -0.015, 0.14, 0.16),
        (2.66, -0.03, 0.07, 0.085),
        (2.68, -0.03, 0.0, 0.0),
    ];
    rounds(c, &hat, 18, 2.1, 0.015);
    c.matte(sunflower()).lump(v(0.0, 2.71, -0.03), FLAT, v(0.15, 0.14, 0.15), 9);
    gun(c, sleeve(coat, loam() * 0.8), |c| {
        old_rifle(c);
        c.matte(tape()).turned(v(0.0, 0.012, 1.14), Vec3::Z, &[(0.0, 0.034), (0.1, 0.034)], 7);
    });
    done(finish())
}

/// The Passer-By: a long coat, a flat cap and the evening paper, which is rather heavy for a paper.
pub(in crate::sculpt) fn passer_by(c: &mut Clay) -> Finish {
    let (coat, trousers) = (rgb(0.40, 0.33, 0.23), rgb(0.19, 0.19, 0.20));
    stand(c, work(trousers));
    c.moving(on(Limb::Body));
    pelvis(c, coat * 0.8, 12);
    c.matte(coat);
    skirt(c, [(1.5, 0.0, 0.3, 0.23), (0.62, 0.0, 0.42, 0.36)], (0.0, 0.12), (7.0, 0.04), (30, 6));
    c.matte(loam());
    c.turned(v(0.0, 1.4, 0.0), Vec3::Y, &[(0.0, 0.3), (0.07, 0.3)], 18);
    c.set(Vec3::ZERO, chest(), |c| {
        c.within(Affine3A::from_scale(v(1.06, 1.0, 1.14)), |c| ribs(c, coat, 16, 0.018));
        // Lapels, a collar turned up, a scarf in the owner's colour, buttons.
        c.bevel = 0.02;
        c.matte(coat * 0.78);
        c.both(|c| {
            c.set(v(0.1, 1.86, 0.235), turn(0.0, 0.1, -0.5), |c| c.cuboid(Vec3::ZERO, v(0.11, 0.34, 0.03)));
        });
        c.sheet((14, 3), 0.03, |u, t| {
            let a = 0.7 + u * (TAU - 1.4);
            v(a.sin() * (0.17 + 0.05 * t), 2.24 - 0.2 * t, a.cos() * (0.18 + 0.05 * t))
        });
        c.team();
        c.turned(v(0.0, 2.0, 0.01), Vec3::Y, &[(0.0, 0.165), (0.06, 0.185), (0.12, 0.15)], 14);
        tail(c, &[v(0.05, 2.02, 0.19), v(0.08, 1.8, 0.29), v(0.09, 1.5, 0.31)], Vec3::X, 0.12, 0.9);
        c.matte(black());
        for k in 0..3 {
            c.turned(v(-0.07, 1.47 + k as f32 * 0.14, 0.255), Vec3::Z, &[(0.0, 0.022), (0.02, 0.02)], 7);
        }
        // A string bag on his back: a loaf, leeks, and two magazines at the bottom.
        c.matte(rgb(0.30, 0.42, 0.24));
        sack(c, v(0.18, 1.45, -0.36), 0.34, 0.4, 0.22);
        c.matte(rgb(0.66, 0.42, 0.19)).rod(v(0.12, 1.5, -0.36), v(0.02, 2.02, -0.4), 0.06, 8);
        c.matte(rgb(0.35, 0.50, 0.20)).rod(v(0.24, 1.5, -0.36), v(0.34, 1.98, -0.42), 0.035, 6);
    });
    face(c, skin(0), rgb(0.30, 0.27, 0.23), true, 14);
    hair(c, rgb(0.30, 0.27, 0.23), 14);
    // The cap, its peak well down.
    c.team();
    rounds(
        c,
        &[(2.44, 0.0, 0.17, 0.19), (2.49, 0.01, 0.215, 0.25), (2.55, 0.015, 0.2, 0.24), (2.6, 0.0, 0.0, 0.0)],
        18,
        2.2,
        0.01,
    );
    c.sheet((9, 3), 0.025, |u, t| {
        let a = (u - 0.5) * 1.9;
        v(a.sin() * (0.18 + 0.02 * t), 2.45 - 0.05 * t, 0.02 + a.cos() * (0.19 + 0.12 * t))
    });
    gun(c, sleeve(coat, skin(0)), |c| {
        old_rifle(c);
        // The paper rolled round the front of it, headlines out.
        c.matte(chalk_()).turned(
            v(0.0, 0.005, 0.5),
            Vec3::Z,
            &[(0.0, 0.05), (0.0, 0.085), (0.62, 0.075), (0.62, 0.05)],
            12,
        );
        c.matte(black());
        for (k, l) in [(0u32, 0.4), (1, 0.26), (2, 0.34)] {
            let a = 0.9 + k as f32 * 0.55;
            let p = v(a.sin() * 0.083, 0.005 + a.cos() * 0.083, 0.56);
            c.rod(p, p + v(0.0, 0.0, l), 0.008, 4);
        }
    });
    done(finish())
}

/// The Can Opener: a tube that opens tins from above, the kitchen kind on the back, and what was in
/// earlier ones strung from the belt.
pub(in crate::sculpt) fn can_opener(c: &mut Clay) -> Finish {
    let coat = olive() * 0.9;
    stand(
        c,
        Legs { cloth: loam() * 1.25, boot: rgb(0.15, 0.12, 0.09), shin: Shin::Pads(sunflower() * 0.8), sides: 12 },
    );
    jacketed(c, coat, loam(), chest());
    // Tins on a string round the hips.
    for k in 0..7 {
        let a = 0.9 + k as f32 * 0.72;
        let at = v(a.sin() * 0.36, 1.1 + 0.03 * (k % 2) as f32, a.cos() * 0.3);
        c.matte(tape() * 1.2).turned(
            at,
            v(0.1, 1.0, 0.05),
            &[(0.0, 0.05), (0.01, 0.062), (0.13, 0.062), (0.14, 0.05)],
            9,
        );
        c.matte([rgb(0.60, 0.12, 0.07), sunflower()][k % 2]).turned(
            at,
            v(0.1, 1.0, 0.05),
            &[(0.03, 0.064), (0.11, 0.064)],
            9,
        );
    }
    c.set(Vec3::ZERO, chest(), |c| {
        c.team();
        c.both(|c| c.lump(v(0.375, 1.93, 0.0), turn(0.0, 0.0, -0.4), v(0.24, 0.14, 0.26), 10));
        // The opener: two handles, a butterfly key and a toothed wheel.
        c.set(v(0.04, 1.62, -0.36), turn(0.0, 0.0, 0.35), |c| {
            c.matte(rgb(0.62, 0.12, 0.07));
            for s in [-1.0, 1.0] {
                c.rod(v(s * 0.05, 0.12, 0.0), v(s * 0.13, -0.5, 0.0), 0.05, 8);
            }
            c.matte(tape() * 1.25);
            c.turned(v(0.0, 0.24, -0.05), Vec3::Z, &[(0.0, 0.17), (0.08, 0.17)], 14);
            for k in 0..10 {
                let a = k as f32 * TAU / 10.0;
                c.cuboid(v(a.sin() * 0.18, 0.24 + a.cos() * 0.18, -0.01), v(0.05, 0.05, 0.06));
            }
            c.cuboid(v(0.0, 0.24, -0.12), v(0.34, 0.1, 0.03));
        });
    });
    face(c, skin(1), rgb(0.12, 0.09, 0.07), false, 14);
    // A saucepan of a helmet in the owner's colour.
    c.team();
    let pot = [
        (2.37, -0.01, 0.205, 0.235),
        (2.39, -0.01, 0.215, 0.245),
        (2.43, -0.01, 0.185, 0.215),
        (2.54, -0.015, 0.165, 0.195),
        (2.61, -0.02, 0.1, 0.12),
        (2.625, -0.02, 0.0, 0.0),
    ];
    rounds(c, &pot, 18, 2.1, 0.0);
    c.matte(black());
    c.both(|c| c.wire(&[v(0.16, 2.4, 0.0), v(0.13, 2.2, 0.08), v(0.0, 2.14, 0.14)], 0.013, 4));
    launcher(c, sleeve(coat, loam() * 0.8), |c| {
        c.matte(olive() * 1.05).turned(
            v(0.0, 0.03, -0.62),
            Vec3::Z,
            &[
                (0.03, 0.1),
                (0.0, 0.15),
                (0.0, 0.185),
                (0.14, 0.185),
                (0.16, 0.135),
                (1.3, 0.135),
                (1.32, 0.18),
                (1.5, 0.18),
                (1.5, 0.12),
            ],
            14,
        );
        c.matte(sunflower()).turned(v(0.0, 0.03, 0.3), Vec3::Z, &[(0.0, 0.14), (0.07, 0.14)], 14);
        c.matte(steel());
        c.cuboid(v(0.14, 0.16, 0.3), v(0.2, 0.24, 0.32));
        c.matte(rgb(0.24, 0.42, 0.46)).cuboid(v(0.14, 0.18, 0.465), v(0.13, 0.13, 0.012));
        c.matte(steel());
        c.slab(-0.022, 0.022, &[(0.38, -0.1), (0.46, -0.1), (0.43, -0.32), (0.36, -0.32)]);
        c.slab(-0.022, 0.022, &[(0.7, -0.1), (0.77, -0.1), (0.76, -0.24), (0.71, -0.24)]);
    });
    done(finish())
}

/// The Nosy Neighbour: a cardigan, slippers, a shopping bag that hums, and field glasses for the birds.
pub(in crate::sculpt) fn neighbour(c: &mut Clay) -> Finish {
    let (cardigan, skirt_) = (rgb(0.45, 0.20, 0.22), rgb(0.33, 0.31, 0.27));
    let facing = turn(0.05, 0.12, 0.0);
    stand(c, Legs { cloth: rgb(0.56, 0.45, 0.35), boot: rgb(0.62, 0.38, 0.36), shin: Shin::Loose, sides: 12 });
    c.moving(on(Limb::Body));
    pelvis(c, skirt_, 12);
    c.matte(skirt_);
    skirt(c, [(1.42, 0.0, 0.3, 0.23), (0.55, 0.0, 0.42, 0.36)], (0.0, 0.0), (9.0, 0.05), (32, 6));
    // An apron, with pockets for what is found.
    c.matte(chalk_());
    c.sheet((8, 7), 0.02, |u, t| {
        let a = (u - 0.5) * 1.5;
        v(a.sin() * (0.31 + 0.13 * t), 1.42 - 0.7 * t, a.cos() * (0.25 + 0.14 * t))
    });
    c.set(Vec3::ZERO, facing, |c| {
        c.within(Affine3A::from_scale(v(1.08, 0.98, 1.2)), |c| ribs(c, cardigan, 16, 0.02));
        c.matte(cardigan * 0.8);
        skirt(c, [(1.5, 0.0, 0.32, 0.25), (1.18, 0.0, 0.37, 0.31)], (0.0, 0.35), (7.0, 0.03), (26, 3));
        c.matte(sunflower());
        for k in 0..4 {
            c.turned(v(0.03, 1.45 + k as f32 * 0.13, 0.245), Vec3::Z, &[(0.0, 0.022), (0.02, 0.02)], 7);
        }
    });
    let grey = rgb(0.62, 0.60, 0.57);
    face(c, skin(0), grey, false, 14);
    hair(c, grey, 14);
    // Curlers under a scarf of the owner's colour, knotted in front.
    c.team();
    c.sheet((18, 6), 0.03, |u, t| {
        let a = 0.75 + u * (TAU - 1.5);
        let r = 0.2 - 0.17 * (1.0 - t).powi(3) + 0.03 * t;
        v(a.sin() * r, 2.62 - 0.52 * t * t - 0.02 * t, -0.01 + a.cos() * r * 1.14)
    });
    c.lump(v(0.0, 2.1, 0.2), FLAT, v(0.1, 0.08, 0.08), 7);
    c.both(|c| tail(c, &[v(0.03, 2.09, 0.21), v(0.1, 2.0, 0.27), v(0.12, 1.9, 0.27)], Vec3::X, 0.08, 0.7));
    c.matte(sunflower());
    for (x, z) in [(-0.1, 0.17), (0.0, 0.19), (0.1, 0.17)] {
        c.rod(v(x - 0.04, 2.51, z), v(x + 0.04, 2.51, z), 0.034, 8);
    }
    let bare = skin(0);
    c.moving(on(Limb::Body));
    // One hand holds the glasses to the eyes, the other the bag.
    arm(c, -1.0, shoulder(facing, -1.0), v(-0.15, 2.27, 0.36), turn(0.0, -0.6, 0.0), sleeve(cardigan, bare));
    arm(c, 1.0, shoulder(facing, 1.0), v(0.5, 1.12, 0.2), turn(0.0, 0.0, 0.0), sleeve(cardigan, bare));
    c.matte(black());
    c.both(|c| {
        c.turned(
            v(0.062, 2.32, 0.2),
            v(0.03, 0.0, 1.0),
            &[(0.0, 0.04), (0.1, 0.045), (0.14, 0.066), (0.27, 0.07), (0.27, 0.05)],
            11,
        );
        c.matte(rgb(0.24, 0.42, 0.46)).turned(v(0.069, 2.32, 0.455), Vec3::Z, &[(0.0, 0.052), (0.01, 0.05)], 10);
        c.matte(black());
    });
    c.cuboid(v(0.0, 2.32, 0.29), v(0.08, 0.03, 0.07));
    c.set(v(0.5, 0.82, 0.2), turn(0.2, 0.0, 0.0), |c| {
        c.matte(rgb(0.30, 0.42, 0.24));
        sack(c, Vec3::ZERO, 0.2, 0.42, 0.42);
        c.wire(&[v(0.0, 0.18, -0.12), v(0.0, 0.32, 0.0), v(0.0, 0.18, 0.12)], 0.02, 5);
        // Leeks, a loaf, an aerial.
        c.matte(rgb(0.35, 0.50, 0.20)).rod(v(0.0, 0.1, 0.12), v(0.05, 0.42, 0.24), 0.035, 6);
        c.matte(rgb(0.66, 0.42, 0.19)).rod(v(0.02, 0.1, 0.0), v(0.05, 0.36, 0.05), 0.05, 8);
        c.matte(steel()).rod(v(0.0, 0.1, -0.13), v(0.02, 0.75, -0.2), 0.012, 5);
        c.matte(rgb(0.72, 0.12, 0.08)).lump(v(0.02, 0.76, -0.2), FLAT, v(0.05, 0.05, 0.05), 6);
    });
    done(finish())
}

fn chalk_() -> Vec3 {
    crate::sculpt::aoc::chalk()
}

/// The Beekeeper: white overalls, a hat with a veil, a short gun, and a hive on the back whose bees
/// have propellers.
pub(in crate::sculpt) fn beekeeper(c: &mut Clay) -> Finish {
    let white = rgb(0.74, 0.72, 0.65);
    stand(c, Legs { cloth: white, boot: rgb(0.13, 0.13, 0.12), shin: Shin::Pads(olive()), sides: 12 });
    hips(c, white, loam());
    pouches(c, olive(), &[(-0.6, 0.15), (-1.4, 0.16), (0.7, 0.15), (1.5, 0.16)]);
    c.set(Vec3::ZERO, chest(), |c| {
        c.within(Affine3A::from_scale(v(1.05, 1.0, 1.08)), |c| ribs(c, white, 16, 0.02));
        c.bevel = 0.03;
        c.matte(olive());
        c.cuboid(v(0.0, 1.68, 0.235), v(0.44, 0.42, 0.08));
        c.both(|c| c.cuboid(v(0.19, 1.98, 0.0), v(0.1, 0.07, 0.48)));
        c.matte(olive() * 0.7);
        for x in [-0.12, 0.12] {
            c.cuboid(v(x, 1.58, 0.3), v(0.17, 0.2, 0.08));
        }
        // The hive: three boxes with handholds under a tin roof of the owner's colour.
        for k in 0..3 {
            let y = 1.4 + k as f32 * 0.235;
            c.matte([sunflower(), chalk_(), sunflower() * 0.85][k]).cuboid(v(0.0, y, -0.47), v(0.56, 0.22, 0.42));
            c.matte(loam() * 0.6).cuboid(v(0.0, y + 0.02, -0.685), v(0.2, 0.045, 0.02));
        }
        c.team().cuboid(v(0.0, 2.02, -0.47), v(0.64, 0.07, 0.5));
        // The bees.
        for (k, (x, y, z)) in
            [(-0.42, 2.32, -0.62), (0.36, 2.52, -0.72), (0.5, 2.08, -0.86), (-0.2, 2.62, -0.5)].into_iter().enumerate()
        {
            c.matte(black()).wire(&[v(x * 0.5, 2.0, -0.5), v(x, y, z)], 0.006, 4);
            c.set(v(x, y, z), turn(k as f32 * 1.3, 0.0, 0.0), |c| {
                c.matte(sunflower()).lump(Vec3::ZERO, FLAT, v(0.1, 0.09, 0.18), 8);
                c.matte(black());
                for z in [-0.045, 0.025] {
                    c.turned(v(0.0, 0.0, z), Vec3::Z, &[(0.0, 0.05), (0.025, 0.05)], 8);
                }
                c.matte(rgb(0.45, 0.47, 0.48));
                for s in [-1.0, 1.0] {
                    c.turned(v(s * 0.1, 0.05, 0.0), Vec3::Y, &[(0.0, 0.085), (0.008, 0.085)], 10);
                }
            });
        }
    });
    face(c, skin(0), rgb(0.35, 0.33, 0.30), true, 12);
    // The veil from brim to shoulder, in open threads, and the wide hat.
    c.matte(rgb(0.10, 0.10, 0.10));
    let veil = |a: f32, t: f32| {
        let r = 0.33 - 0.09 * t + 0.03 * (t * PI).sin();
        v(a.sin() * r, 2.45 - 0.42 * t, 0.01 + a.cos() * r * 1.05)
    };
    for k in 0..if c.far { 0 } else { 18 } {
        let a = k as f32 * TAU / 18.0;
        c.wire(&[veil(a, 0.0), veil(a, 0.5), veil(a, 1.0)], 0.006, 3);
    }
    for t in [0.2, 0.4, 0.6, 0.8, 1.0] {
        let ring: Vec<_> = (0..=14).map(|k| veil(k as f32 * TAU / 14.0, t)).collect();
        c.wire(&ring, if t == 1.0 { 0.022 } else { 0.006 }, 4);
    }
    c.matte(rgb(0.72, 0.60, 0.36));
    let hat = [
        (2.44, 0.0, 0.42, 0.44),
        (2.46, 0.0, 0.435, 0.455),
        (2.485, 0.0, 0.2, 0.225),
        (2.6, -0.01, 0.175, 0.2),
        (2.68, -0.01, 0.12, 0.14),
        (2.69, -0.01, 0.0, 0.0),
    ];
    rounds(c, &hat, 22, 2.0, 0.008);
    c.team();
    rounds(c, &[(2.49, 0.0, 0.205, 0.23), (2.56, 0.0, 0.192, 0.217)], 18, 2.0, 0.0);
    gun(c, sleeve(white, rgb(0.50, 0.36, 0.20)), |c| {
        // The smoker, made over: bellows for a stock, a can round the barrel.
        c.slab(-0.035, 0.035, &[(0.34, -0.07), (0.86, -0.07), (0.86, 0.06), (0.34, 0.06)]);
        c.matte(rgb(0.45, 0.24, 0.12)).slab(-0.05, 0.05, &[(0.0, -0.16), (0.34, -0.06), (0.34, 0.05), (0.0, 0.04)]);
        c.matte(steel()).slab(-0.025, 0.025, &[(0.42, -0.05), (0.49, -0.05), (0.45, -0.22), (0.38, -0.21)]);
        c.slab(-0.026, 0.026, &[(0.6, -0.05), (0.68, -0.05), (0.68, -0.32), (0.6, -0.32)]);
        c.matte(tape() * 1.2).turned(
            v(0.0, 0.0, 0.86),
            Vec3::Z,
            &[(0.0, 0.05), (0.02, 0.09), (0.24, 0.09), (0.25, 0.028), (0.44, 0.028), (0.44, 0.04), (0.5, 0.04)],
            12,
        );
        c.matte(rgb(0.62, 0.12, 0.07)).turned(v(0.0, 0.0, 0.95), Vec3::Z, &[(0.0, 0.094), (0.05, 0.094)], 12);
        c.matte(black()).cuboid(v(0.0, 0.1, 0.6), v(0.05, 0.07, 0.16));
    });
    done(finish())
}
