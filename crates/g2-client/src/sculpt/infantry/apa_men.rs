//! The APA's soldiers: long quilted coats, wound shins, broad dished helmets.

use super::*;

fn boot() -> Vec3 {
    rgb(0.10, 0.09, 0.08)
}

fn leather() -> Vec3 {
    rgb(0.27, 0.16, 0.09)
}

/// Three narrow lames stepping down each shoulder, in the owner's colour.
fn lames(c: &mut Clay, laden: bool) {
    c.bevel = 0.018;
    c.team();
    for s in [1.0, -1.0] {
        c.within(Affine3A::from_scale(v(s, 1.0, 1.0)), |c| {
            for (k, (x, y, roll)) in
                [(0.345, 2.045, -0.4), (0.45, 1.975, -0.8), (0.515, 1.87, -1.25)].into_iter().enumerate()
            {
                if k == 0 && s < 0.0 && laden {
                    continue;
                }
                c.set(v(x, y, 0.0), turn(0.0, 0.0, roll), |c| {
                    let d = 0.185 - k as f32 * 0.018;
                    c.plan(-0.015, 0.04, 0.025, &oct_(0.078, d, 0.04, 0.0));
                });
            }
        });
    }
}

/// Coat, its skirt open in front, belt and cross strap; its padding is sewn into level rolls.
fn coat(c: &mut Clay, tint: Vec3, hem: f32, quilted: bool) {
    c.matte(tint);
    skirt(c, [(1.36, 0.0, 0.285, 0.212), (hem, -0.03, 0.4, 0.335)], (0.12, 0.7), (6.0, 0.07), (30, 5));
    c.matte(tint * 0.72);
    skirt(
        c,
        [(hem + 0.07, -0.027, 0.392, 0.33), (hem - 0.012, -0.031, 0.408, 0.343)],
        (0.12, 0.7),
        (6.0, 0.07),
        (30, 1),
    );
    c.set(Vec3::ZERO, chest(), |c| {
        if !quilted {
            ribs(c, tint, 16, 0.014);
            return;
        }
        c.matte(tint);
        let shape = [
            (1.36, 0.275, 0.2),
            (1.55, 0.31, 0.225),
            (1.74, 0.355, 0.238),
            (1.9, 0.375, 0.222),
            (2.0, 0.315, 0.185),
            (2.06, 0.2, 0.15),
        ];
        let rings: Vec<_> = (0..=28)
            .map(|k| {
                let y = 1.36 + 0.7 * k as f32 / 28.0;
                let i = shape.windows(2).position(|s| y <= s[1].0).unwrap_or(4);
                let (a, b) = (shape[i], shape[i + 1]);
                let t = (y - a.0) / (b.0 - a.0);
                let puff = if k % 4 == 0 {
                    0.965
                } else if k % 4 == 2 {
                    1.022
                } else {
                    1.008
                };
                (y, 0.0, (a.1 + (b.1 - a.1) * t) * puff, (a.2 + (b.2 - a.2) * t) * puff)
            })
            .collect();
        rounds(c, &rings, 14, 2.4, 0.008);
        // Where it buttons.
        c.matte(tint * 0.7);
        strap(
            c,
            &[v(0.03, 1.4, 0.222), v(0.03, 1.74, 0.252), v(0.02, 1.92, 0.225), v(0.0, 2.03, 0.165)],
            Vec3::X,
            0.05,
            0.02,
        );
        c.matte(brass());
        for y in [1.47, 1.6, 1.73, 1.86] {
            c.lump(v(-0.035, y, 0.24 + 0.1 * (0.16 - (y - 1.74f32).abs()).min(0.1)), FLAT, v(0.03, 0.03, 0.025), 6);
        }
    });
    c.moving(on(Limb::Body));
    c.matte(leather());
    rounds(c, &[(1.33, 0.0, 0.312, 0.236), (1.41, 0.0, 0.305, 0.23)], 16, 2.3, 0.0);
    c.matte(brass()).cuboid(v(0.0, 1.37, 0.24), v(0.1, 0.075, 0.025));
}

/// A dished helmet with a brim all round, its crown in the owner's colour, tied under the chin.
fn helmet(c: &mut Clay) {
    let deep = apa::deep();
    c.matte(rgb(0.36, 0.33, 0.24));
    rounds(c, &[(2.03, 0.0, 0.19, 0.17), (2.1, 0.01, 0.17, 0.165), (2.16, 0.02, 0.13, 0.125)], 14, 2.0, 0.05);
    face(c, skin(1), black(), false, 14);
    hair(c, rgb(0.06, 0.05, 0.045), 12);
    c.matte(leather());
    c.both(|c| {
        c.wire(&[v(0.17, 2.4, 0.03), v(0.145, 2.25, 0.09), v(0.06, 2.135, 0.17), v(0.0, 2.125, 0.185)], 0.012, 4)
    });
    c.set(v(0.0, 2.4, 0.015), turn(0.0, 0.05, 0.0), |c| {
        c.matte(deep * 1.25);
        let brim = [(-0.045, 0.285), (-0.04, 0.3), (-0.012, 0.3), (0.045, 0.25), (0.1, 0.23)];
        c.turned(Vec3::ZERO, Vec3::Y, &brim, 22);
        c.matte(deep * 0.7).turned(v(0.0, 0.075, 0.0), Vec3::Y, &[(0.0, 0.247), (0.045, 0.24)], 20);
        c.team();
        let crown = [(0.1, 0.226), (0.17, 0.212), (0.225, 0.17), (0.255, 0.1), (0.265, 0.0)];
        c.turned(Vec3::ZERO, Vec3::Y, &crown, 18);
    });
}

fn legs(coat: Vec3) -> Legs {
    Legs { cloth: coat * 0.72, boot: boot(), shin: Shin::Wraps(rgb(0.45, 0.41, 0.30)), sides: 12 }
}

/// The red guard: coat, blanket roll over the shoulder and a long rifle with a bayonet.
pub(in crate::sculpt) fn red_guard(c: &mut Clay) -> Finish {
    let green = rgb(0.36, 0.38, 0.25);
    stand(c, legs(green));
    c.moving(on(Limb::Body));
    pelvis(c, green * 0.72, 12);
    coat(c, green, 0.86, true);
    pouches(c, leather() * 1.15, &[(0.55, 0.13), (0.95, 0.13), (-0.55, 0.13), (-0.95, 0.13)]);
    // A water bottle on one hip, the gas mask's tin on the other.
    c.matte(apa::steel());
    c.set(v(0.33, 1.2, -0.13), FLAT, |c| c.lump(Vec3::ZERO, FLAT, v(0.13, 0.26, 0.2), 9));
    c.turned(v(-0.34, 1.1, -0.15), Vec3::Y, &[(0.0, 0.085), (0.02, 0.095), (0.25, 0.095), (0.27, 0.08)], 11);
    c.set(Vec3::ZERO, chest(), |c| {
        lames(c, false);
        // The roll, tied where its ends meet at the hip.
        c.matte(rgb(0.50, 0.44, 0.30));
        let roll = slung(1.0).map(|p| v(p.x * 1.05, p.y + 0.03, p.z * 1.17 + 0.01));
        let thick = |k: usize| 0.075 + 0.012 * (k as f32 * 2.6).sin();
        let front: Vec<_> = roll.iter().enumerate().map(|(k, &p)| (p, thick(k), thick(k))).collect();
        limb(c, v(0.3, 0.3, 0.9), &front, 9, 2.0, 0.05);
        let back: Vec<_> = front.iter().map(|&(p, a, b)| (p * v(1.0, 1.0, -1.0), a, b)).collect();
        limb(c, v(0.3, 0.3, -0.9), &back, 9, 2.0, 0.05);
        c.matte(leather());
        for (i, j) in [(1usize, 1.0f32), (3, 1.0), (5, 1.0), (2, -1.0), (4, -1.0)] {
            let (p, q) = (roll[i], roll[i + 1]);
            let flip = v(1.0, 1.0, j);
            c.turned(p * flip, (q - p) * flip, &[(0.0, 0.092), (0.035, 0.092)], 9);
        }
        // A small square knapsack, a spade strapped to it.
        c.bevel = 0.03;
        c.matte(rgb(0.30, 0.29, 0.20)).cuboid(v(-0.06, 1.66, -0.4), v(0.4, 0.4, 0.2));
        c.matte(rgb(0.24, 0.23, 0.16)).cuboid(v(-0.06, 1.8, -0.405), v(0.42, 0.14, 0.215));
        c.bevel = 0.01;
        c.matte(wood()).rod(v(-0.2, 1.5, -0.53), v(-0.2, 1.98, -0.53), 0.022, 6);
        c.matte(steel()).cuboid(v(-0.2, 1.46, -0.53), v(0.16, 0.22, 0.03));
    });
    helmet(c);
    gun(c, sleeve(green, skin(1)), |c| {
        c.matte(wood());
        c.slab(
            -0.038,
            0.038,
            &[
                (-0.03, -0.16),
                (0.02, -0.17),
                (0.32, -0.065),
                (1.05, -0.05),
                (1.05, 0.02),
                (0.45, 0.03),
                (0.28, 0.02),
                (0.0, 0.03),
            ],
        );
        c.matte(steel());
        c.cuboid(v(0.0, -0.065, -0.035), v(0.08, 0.2, 0.02));
        c.cuboid(v(0.0, 0.035, 0.55), v(0.066, 0.075, 0.36));
        c.slab(-0.026, 0.026, &[(0.56, -0.05), (0.7, -0.05), (0.74, -0.23), (0.62, -0.25)]);
        c.rod(v(0.0, 0.035, 0.7), v(0.0, 0.035, 1.5), 0.024, 8);
        c.rod(v(0.0, -0.01, 0.95), v(0.0, -0.01, 1.4), 0.012, 5);
        for z in [0.8, 1.02, 1.36] {
            c.cuboid(v(0.0, 0.01, z), v(0.085, 0.085, 0.03));
        }
        c.cuboid(v(0.0, 0.085, 1.42), v(0.015, 0.06, 0.03));
        c.cuboid(v(0.0, 0.085, 0.72), v(0.04, 0.03, 0.08));
        c.rod(v(-0.03, 0.05, 0.5), v(-0.11, 0.06, 0.5), 0.015, 5);
        c.matte(leather());
        strap(
            c,
            &[v(0.0, -0.13, 0.08), v(0.0, -0.25, 0.42), v(0.0, -0.22, 0.75), v(0.0, -0.05, 1.03)],
            Vec3::X,
            0.04,
            0.012,
        );
        // The bayonet.
        c.matte(rgb(0.60, 0.61, 0.61));
        c.slab(-0.009, 0.009, &[(1.44, -0.05), (1.86, -0.045), (1.94, -0.02), (1.86, -0.012), (1.44, -0.01)]);
        c.matte(steel()).cuboid(v(0.0, -0.01, 1.45), v(0.05, 0.1, 0.035));
    });
    done(apa::finish())
}

/// A rocket's grenade along `dir`: a stem, a swelling, a red nose.
fn rocket(c: &mut Clay, at: Vec3, dir: Vec3, s: f32) {
    let dir = dir.normalize();
    c.matte(apa::brick());
    c.turned(at, dir, &[(0.0, 0.05 * s), (0.4 * s, 0.05 * s), (0.5 * s, 0.115 * s), (0.72 * s, 0.12 * s)], 11);
    c.matte(apa::red());
    c.turned(
        at + dir * 0.72 * s,
        dir,
        &[(0.0, 0.122 * s), (0.16 * s, 0.09 * s), (0.34 * s, 0.03 * s), (0.4 * s, 0.0)],
        11,
    );
    c.matte(brass()).turned(at + dir * 0.68 * s, dir, &[(0.0, 0.126 * s), (0.05 * s, 0.126 * s)], 11);
}

/// The tank hunter: a fat tube with the rocket's nose out in front, two more on his back.
pub(in crate::sculpt) fn tank_hunter(c: &mut Clay) -> Finish {
    let slate = rgb(0.33, 0.35, 0.33);
    stand(c, legs(slate));
    c.moving(on(Limb::Body));
    pelvis(c, slate * 0.72, 12);
    coat(c, slate, 0.98, true);
    pouches(c, leather() * 1.15, &[(0.75, 0.2), (-0.75, 0.2), (1.7, 0.18), (-1.7, 0.18)]);
    c.set(Vec3::ZERO, chest(), |c| {
        lames(c, true);
        // A leather apron on the shoulder that takes the tube.
        c.matte(leather());
        skirt(c, [(2.09, 0.0, 0.17, 0.14), (1.72, 0.0, 0.385, 0.262)], (0.0, 0.3), (5.0, 0.02), (24, 4));
        c.matte(leather() * 1.6);
        strap(c, &[v(0.17, 1.5, 0.24), v(0.18, 1.8, 0.25), v(0.17, 2.0, 0.19)], Vec3::X, 0.05, 0.02);
        // The rack: a board, two hoops, a rocket through each.
        c.bevel = 0.02;
        c.matte(wood()).cuboid(v(0.0, 1.62, -0.33), v(0.44, 0.62, 0.06));
        c.cuboid(v(0.0, 1.3, -0.45), v(0.44, 0.05, 0.24));
        c.both(|c| {
            rocket(c, v(0.125, 1.33, -0.47), v(0.03, 1.0, -0.04), 1.02);
            c.matte(leather());
            c.turned(v(0.13, 1.6, -0.48), Vec3::Y, &[(0.0, 0.08), (0.05, 0.08)], 9);
        });
        c.matte(leather());
        strap(
            c,
            &[v(-0.25, 1.62, -0.33), v(-0.22, 1.62, -0.57), v(0.22, 1.62, -0.57), v(0.25, 1.62, -0.33)],
            Vec3::Y,
            0.06,
            0.02,
        );
    });
    helmet(c);
    // Goggles over the brim.
    c.matte(black());
    c.both(|c| c.turned(v(0.075, 2.47, 0.235), v(0.1, 0.35, 1.0), &[(0.0, 0.055), (0.05, 0.055)], 9));
    c.matte(rgb(0.35, 0.25, 0.08));
    c.both(|c| c.turned(v(0.08, 2.487, 0.283), v(0.1, 0.35, 1.0), &[(0.0, 0.042), (0.012, 0.03)], 9));

    let mitt = Sleeve { pad: Some(leather()), ..sleeve(slate, leather()) };
    launcher(c, mitt, |c| {
        let tube = v(0.0, 0.03, 0.0);
        c.matte(apa::steel());
        // Open behind, where it flares.
        c.turned(
            tube - Vec3::Z * 0.95,
            Vec3::Z,
            &[
                (0.05, 0.1),
                (0.0, 0.15),
                (0.0, 0.215),
                (0.03, 0.215),
                (0.2, 0.14),
                (1.66, 0.14),
                (1.68, 0.17),
                (1.8, 0.17),
                (1.8, 0.13),
            ],
            16,
        );
        c.matte(apa::deep() * 0.8);
        for z in [-0.55, -0.12, 0.2, 0.62] {
            c.turned(tube + Vec3::Z * z, Vec3::Z, &[(0.0, 0.15), (0.01, 0.158), (0.05, 0.158), (0.06, 0.15)], 14);
        }
        // Leather where the cheek and shoulder go.
        c.matte(leather()).turned(tube - Vec3::Z * 0.06, Vec3::Z, &[(0.0, 0.152), (0.26, 0.152)], 14);
        rocket(c, tube + Vec3::Z * 0.3, Vec3::Z, 1.22);
        c.matte(apa::deep());
        c.cuboid(v(0.17, 0.12, 0.42), v(0.1, 0.16, 0.24));
        c.cuboid(v(0.17, 0.12, 0.27), v(0.06, 0.08, 0.08));
        c.slab(-0.03, 0.03, &[(0.36, -0.1), (0.46, -0.1), (0.44, -0.33), (0.36, -0.33)]);
        c.slab(-0.03, 0.03, &[(0.7, -0.1), (0.79, -0.1), (0.78, -0.27), (0.71, -0.27)]);
    });
    done(apa::finish())
}

/// The APA Saboteur: a coat, a satchel of batteries with an aerial, a flat cap, and a computer
/// open on one arm.
pub(in crate::sculpt) fn apa_saboteur(c: &mut Clay) -> Finish {
    let blue = rgb(0.25, 0.30, 0.36);
    let facing = turn(-0.12, 0.0, 0.0);
    stand(c, Legs { cloth: apa::deep() * 1.1, boot: boot(), shin: Shin::Loose, sides: 12 });
    c.moving(on(Limb::Body));
    pelvis(c, apa::deep(), 12);
    // A town coat to the knee, its collar up.
    c.matte(blue);
    skirt(c, [(1.42, 0.0, 0.29, 0.215), (0.72, -0.04, 0.42, 0.36)], (0.1, 0.6), (5.0, 0.08), (30, 6));
    c.set(Vec3::ZERO, facing, |c| {
        c.within(Affine3A::from_scale(v(1.03, 1.0, 1.08)), |c| ribs(c, blue, 16, 0.014));
        c.matte(blue * 0.75);
        c.both(|c| {
            // Lapels and pocket flaps.
            c.set(v(0.075, 1.79, 0.24), turn(0.12, 0.1, 0.32), |c| c.cuboid(Vec3::ZERO, v(0.09, 0.36, 0.025)));
            c.set(v(0.2, 1.5, 0.2), turn(0.5, 0.0, 0.05), |c| c.cuboid(Vec3::ZERO, v(0.15, 0.06, 0.03)));
        });
        c.sheet((14, 2), 0.03, |u, t| {
            let a = 0.55 + u * (TAU - 1.1);
            v(a.sin() * (0.16 + 0.05 * t), 2.03 + 0.17 * t, -0.01 + a.cos() * (0.15 + 0.045 * t))
        });
        c.matte(apa::bone() * 0.9).cuboid(v(0.0, 1.9, 0.205), v(0.09, 0.22, 0.03));
        c.matte(apa::red()).cuboid(v(0.0, 1.87, 0.225), v(0.04, 0.24, 0.02));
        lames(c, false);
        // The set on his back: a case of cells, dials, an aerial; a strap across the chest.
        c.bevel = 0.03;
        c.matte(apa::steel()).cuboid(v(0.0, 1.68, -0.4), v(0.5, 0.6, 0.26));
        c.matte(apa::deep()).cuboid(v(0.0, 1.9, -0.41), v(0.52, 0.08, 0.28));
        c.bevel = 0.01;
        for x in [-0.15, 0.0, 0.15] {
            c.matte(apa::red()).rod(v(x, 1.45, -0.55), v(x, 1.78, -0.55), 0.06, 10);
            c.matte(brass()).rod(v(x, 1.78, -0.55), v(x, 1.82, -0.55), 0.035, 8);
        }
        c.team().cuboid(v(0.0, 1.995, -0.4), v(0.46, 0.04, 0.22));
        c.matte(black()).cuboid(v(0.0, 1.57, -0.605), v(0.5, 0.05, 0.02));
        c.matte(steel());
        c.turned(
            v(0.2, 1.98, -0.42),
            v(0.05, 1.0, -0.06),
            &[(0.0, 0.035), (0.12, 0.03), (0.13, 0.014), (1.0, 0.009)],
            6,
        );
        c.rod(v(-0.2, 1.98, -0.42), v(-0.2, 2.12, -0.42), 0.02, 6);
        c.matte(leather());
        sling(c, 1.0, 0.055, 0.025);
        c.matte(black());
        c.wire(&[v(-0.2, 1.92, -0.45), v(-0.44, 1.7, -0.22), v(-0.42, 1.52, 0.1), v(-0.12, 1.56, 0.4)], 0.018, 5);
        c.wire(&[v(0.1, 1.95, -0.3), v(0.18, 2.12, -0.2), v(0.17, 2.24, -0.06)], 0.012, 4);
    });
    face(c, skin(1), black(), false, 14);
    hair(c, rgb(0.06, 0.05, 0.045), 14);
    // A soft cap with a short peak.
    c.matte(rgb(0.40, 0.37, 0.29));
    rounds(
        c,
        &[
            (2.41, 0.0, 0.165, 0.19),
            (2.46, 0.0, 0.17, 0.195),
            (2.5, 0.0, 0.215, 0.235),
            (2.55, 0.005, 0.21, 0.23),
            (2.58, 0.01, 0.12, 0.13),
            (2.585, 0.01, 0.0, 0.0),
        ],
        18,
        2.1,
        0.02,
    );
    c.set(v(0.0, 2.425, 0.17), turn(0.0, 0.2, 0.0), |c| {
        c.plan(
            -0.012,
            0.012,
            0.0,
            &[(-0.13, 0.0), (0.13, 0.0), (0.115, 0.07), (0.05, 0.11), (-0.05, 0.11), (-0.115, 0.07)],
        );
    });
    c.team();
    rounds(c, &[(2.425, 0.0, 0.176, 0.201), (2.475, 0.0, 0.18, 0.205)], 18, 2.1, 0.0);
    // Round glasses; earphones on a band.
    c.matte(rgb(0.50, 0.66, 0.70));
    c.both(|c| c.turned(v(0.058, 2.318, 0.2), Vec3::Z, &[(0.0, 0.042), (0.015, 0.042)], 9));
    c.matte(black());
    c.cuboid(v(0.0, 2.322, 0.21), v(0.04, 0.01, 0.01));
    c.both(|c| {
        c.turned(v(0.14, 2.3, 0.02), Vec3::X, &[(0.0, 0.07), (0.04, 0.075), (0.06, 0.05)], 10);
        c.wire(&[v(0.17, 2.32, 0.02), v(0.225, 2.5, 0.02), v(0.13, 2.6, 0.02), v(0.0, 2.62, 0.02)], 0.014, 5);
    });

    // With no gun to lower, the arms stay as they are.
    c.moving(on(Limb::Body));
    let hand = skin(1);
    arm(c, -1.0, shoulder(facing, -1.0), v(-0.13, 1.67, 0.55), turn(0.0, 1.2, 0.0), sleeve(blue, hand));
    arm(c, 1.0, shoulder(facing, 1.0), v(0.27, 1.57, 0.55), turn(0.0, 0.0, 1.4), sleeve(blue, hand));
    c.set(v(0.06, 1.62, 0.6), turn(0.0, 0.08, 0.0), |c| {
        c.bevel = 0.012;
        c.matte(rgb(0.20, 0.21, 0.22)).cuboid(Vec3::ZERO, v(0.56, 0.045, 0.38));
        c.matte(black());
        for z in [-0.12, -0.06, 0.0, 0.06] {
            c.cuboid(v(0.0, 0.026, z), v(0.46, 0.012, 0.045));
        }
        c.matte(rgb(0.20, 0.21, 0.22));
        c.set(v(0.0, 0.19, 0.24), turn(0.0, 0.3, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(0.56, 0.38, 0.03));
            c.glow();
            c.cuboid(v(0.0, 0.0, -0.018), v(0.48, 0.3, 0.012));
        });
    });
    done(apa::finish())
}

/// The APA Commando: a slim dark suit, a hood with a red band, a long scarf, tools on the wrist
/// and a pistol she hardly needs.
pub(in crate::sculpt) fn apa_commando(c: &mut Clay) -> Finish {
    let (suit, soft) = (rgb(0.125, 0.13, 0.15), rgb(0.20, 0.21, 0.24));
    let slim = Affine3A::from_scale(v(0.88, 1.0, 0.86));
    for (s, foot, limb) in [(1.0, v(0.24, 0.0, 0.24), Limb::LeftLeg), (-1.0, v(-0.25, 0.0, -0.2), Limb::RightLeg)] {
        c.speck = 0.3;
        c.moving(on(limb));
        c.within(slim, |c| {
            leg(c, s, foot, Legs { cloth: suit, boot: rgb(0.07, 0.07, 0.075), shin: Shin::Wraps(soft), sides: 12 })
        });
        // Bands round the thigh; blades in the right one.
        c.matte(apa::red() * 0.8);
        limb_band(c, s, 1.02);
        limb_band(c, s, 0.9);
    }
    c.moving(on(Limb::RightLeg));
    for k in 0..3 {
        c.matte(rgb(0.5, 0.52, 0.53)).cuboid(v(-0.312, 0.96, -0.04 + k as f32 * 0.05), v(0.02, 0.2, 0.028));
    }
    c.moving(on(Limb::Body));
    c.within(slim, |c| pelvis(c, suit, 14));
    // Short panels hang from the sash, front and back.
    c.matte(soft);
    skirt(c, [(1.33, 0.0, 0.25, 0.185), (0.95, 0.02, 0.29, 0.27)], (PI, 4.7), (3.0, 0.05), (8, 4));
    skirt(c, [(1.33, 0.0, 0.25, 0.185), (0.86, -0.04, 0.3, 0.27)], (0.0, 4.7), (3.0, 0.05), (8, 4));
    c.matte(apa::red());
    rounds(
        c,
        &[(1.27, 0.0, 0.262, 0.192), (1.29, 0.0, 0.27, 0.2), (1.37, 0.0, 0.255, 0.19), (1.39, 0.0, 0.245, 0.18)],
        16,
        2.2,
        0.02,
    );
    c.set(Vec3::ZERO, chest(), |c| {
        c.matte(suit);
        let rings = [
            (1.36, 0.0, 0.225, 0.165),
            (1.48, 0.0, 0.215, 0.165),
            (1.68, 0.015, 0.27, 0.205),
            (1.8, 0.01, 0.295, 0.21),
            (1.92, 0.0, 0.315, 0.175),
            (2.01, 0.0, 0.25, 0.145),
            (2.08, 0.0, 0.13, 0.115),
        ];
        rounds(c, &rings, 16, 2.2, 0.006);
        // A light harness, a flat pack of charges.
        c.matte(soft);
        c.both(|c| {
            let over = [
                v(0.2, 1.45, 0.13),
                v(0.17, 1.68, 0.21),
                v(0.15, 1.9, 0.19),
                v(0.16, 2.03, 0.06),
                v(0.15, 2.0, -0.12),
                v(0.12, 1.75, -0.2),
                v(0.18, 1.45, -0.13),
            ];
            strap(c, &over, Vec3::X, 0.045, 0.025);
        });
        c.matte(apa::red() * 0.8);
        rounds(c, &[(1.57, 0.005, 0.25, 0.192), (1.605, 0.005, 0.258, 0.198)], 16, 2.2, 0.0);
        c.bevel = 0.025;
        c.matte(soft).cuboid(v(0.0, 1.68, -0.25), v(0.32, 0.36, 0.11));
        c.matte(suit);
        for y in [1.58, 1.68, 1.78] {
            c.cuboid(v(0.0, y, -0.315), v(0.26, 0.065, 0.05));
        }
        c.team();
        c.both(|c| {
            c.set(v(0.335, 2.0, 0.0), turn(0.0, 0.0, -0.55), |c| {
                c.plan(-0.015, 0.04, 0.03, &oct_(0.11, 0.13, 0.05, 0.0))
            });
        });
        // The scarf, wound twice, both its ends flying out behind.
        rounds(c, &[(2.0, 0.01, 0.2, 0.18), (2.045, 0.015, 0.225, 0.2), (2.1, 0.015, 0.2, 0.185)], 14, 2.1, 0.06);
        rounds(c, &[(2.08, 0.02, 0.175, 0.175), (2.13, 0.025, 0.185, 0.185), (2.18, 0.03, 0.15, 0.16)], 14, 2.1, 0.06);
        let long =
            [v(0.08, 2.07, -0.17), v(0.13, 2.02, -0.42), v(0.12, 1.86, -0.72), v(0.2, 1.78, -1.02), v(0.2, 1.62, -1.3)];
        tail(c, &long, Vec3::X, 0.24, 0.9);
        let short = [v(-0.06, 2.06, -0.17), v(-0.1, 1.95, -0.4), v(-0.18, 1.74, -0.62), v(-0.2, 1.6, -0.88)];
        tail(c, &short, Vec3::X, 0.2, 0.85);
    });
    face(c, skin(1), black(), false, 14);
    // Hood and mask: only the eyes show.
    c.matte(suit);
    rounds(
        c,
        &[
            (2.08, 0.04, 0.09, 0.1),
            (2.17, 0.057, 0.112, 0.14),
            (2.235, 0.063, 0.136, 0.165),
            (2.285, 0.055, 0.145, 0.168),
        ],
        14,
        2.2,
        0.0,
    );
    rounds(
        c,
        &[
            (2.1, -0.04, 0.11, 0.1),
            (2.25, -0.035, 0.152, 0.14),
            (2.36, -0.012, 0.165, 0.178),
            (2.4, 0.0, 0.168, 0.19),
            (2.5, -0.01, 0.15, 0.175),
            (2.57, -0.02, 0.09, 0.11),
            (2.585, -0.02, 0.0, 0.0),
        ],
        16,
        2.1,
        0.0,
    );
    c.matte(apa::red());
    rounds(c, &[(2.375, 0.0, 0.176, 0.2), (2.44, 0.0, 0.174, 0.198)], 16, 2.1, 0.0);
    c.matte(rgb(0.6, 0.62, 0.62)).cuboid(v(0.0, 2.41, 0.2), v(0.12, 0.05, 0.012));
    c.team();
    tail(c, &[v(0.03, 2.4, -0.2), v(0.05, 2.34, -0.4), v(0.02, 2.22, -0.58)], Vec3::X, 0.07, 0.9);

    c.moving(on(Limb::Arms(SHOULDER)));
    let glove = Sleeve { sides: 12, ..sleeve(suit, rgb(0.07, 0.07, 0.075)) };
    let (right, left) = (v(-0.17, 1.88, 0.74), v(-0.08, 1.82, 0.7));
    let root = |s: f32| chest() * v(s * 0.325, 1.92, 0.0);
    arm(c, -1.0, root(-1.0), right, FLAT, glove);
    arm(c, 1.0, root(1.0), left, turn(-0.6, 0.0, 0.0), glove);
    c.bevel = 0.01;
    c.matte(steel());
    c.set(v(-0.17, 1.965, 1.0), FLAT, |c| {
        c.cuboid(v(0.0, 0.0, -0.14), v(0.052, 0.085, 0.34));
        c.turned(Vec3::ZERO, Vec3::Z, &[(0.0, 0.034), (0.24, 0.034), (0.24, 0.016)], 9);
        c.slab(-0.022, 0.022, &[(-0.32, -0.02), (-0.22, -0.02), (-0.25, -0.18), (-0.34, -0.17)]);
        c.cuboid(v(0.0, 0.052, -0.28), v(0.03, 0.02, 0.03));
    });
    // The tool on her left wrist.
    c.set(v(0.16, 1.7, 0.47), turn(-0.75, -0.3, 0.0), |c| {
        c.matte(soft).cuboid(Vec3::ZERO, v(0.13, 0.05, 0.22));
        c.glow().cuboid(v(0.0, 0.03, 0.0), v(0.09, 0.015, 0.16));
    });
    done(apa::finish())
}

/// A band round a slim thigh at height `y`.
fn limb_band(c: &mut Clay, s: f32, y: f32) {
    let x = s * (0.145 + (1.22 - y) * 0.13);
    let z = if s > 0.0 { 0.03 + (1.22 - y) * 0.42 } else { (1.22 - y) * 0.2 };
    let r = 0.15 - (1.05 - y) * 0.06;
    c.skin(
        &[(v(x, y, z), Vec3::X * r, Vec3::Z * r * 1.1), (v(x, y + 0.04, z), Vec3::X * r * 1.03, Vec3::Z * r * 1.13)],
        11,
        2.1,
        |_, _| 1.0,
    );
}

// The three from here on are only in the rules played by until step 6 of docs/ZERO_HOUR.md.

/// A leather hood down to the shoulders with a snouted mask in it, under the helmet.
fn masked(c: &mut Clay) {
    helmet(c);
    c.matte(leather() * 0.8);
    let hood = [(2.06, -0.01, 0.2, 0.175), (2.16, 0.0, 0.17, 0.165), (2.3, 0.005, 0.17, 0.178), (2.4, 0.0, 0.18, 0.19)];
    rounds(c, &hood, 14, 2.2, 0.02);
    c.matte(black()).turned(v(0.0, 2.2, 0.17), v(0.0, -0.35, 1.0), &[(0.0, 0.07), (0.1, 0.07), (0.13, 0.05)], 10);
    c.both(|c| {
        c.matte(brass()).turned(v(0.075, 2.32, 0.155), v(0.15, 0.0, 1.0), &[(0.0, 0.055), (0.045, 0.055)], 10);
        c.matte(rgb(0.10, 0.12, 0.12)).turned(v(0.082, 2.32, 0.2), v(0.15, 0.0, 1.0), &[(0.0, 0.042), (0.01, 0.03)], 9);
    });
}

/// The inferno trooper: two bottles of fuel on his back, a hose round to a long lance.
pub(in crate::sculpt) fn inferno(c: &mut Clay) -> Finish {
    let brown = rgb(0.34, 0.24, 0.16);
    stand(c, legs(brown));
    c.moving(on(Limb::Body));
    pelvis(c, brown * 0.72, 12);
    coat(c, brown, 0.8, false);
    pouches(c, leather() * 1.15, &[(0.8, 0.17), (-0.8, 0.17), (1.8, 0.2), (-1.8, 0.2)]);
    c.set(Vec3::ZERO, chest(), |c| {
        lames(c, false);
        // An apron of hide in front, against the heat.
        c.matte(leather() * 1.25);
        strap(c, &[v(0.0, 1.45, 0.245), v(0.0, 1.75, 0.268), v(0.0, 1.98, 0.205)], Vec3::X, 0.34, 0.03);
        c.both(|c| {
            c.matte(apa::red());
            let bottle =
                [(0.0, 0.04), (0.03, 0.11), (0.1, 0.14), (0.62, 0.14), (0.7, 0.1), (0.74, 0.045), (0.82, 0.045)];
            c.turned(v(0.155, 1.33, -0.4), Vec3::Y, &bottle, 13);
            c.matte(leather());
            for y in [1.5, 1.8] {
                c.turned(v(0.155, y, -0.4), Vec3::Y, &[(0.0, 0.15), (0.05, 0.15)], 13);
            }
            c.matte(steel()).rod(v(0.155, 2.14, -0.4), v(0.0, 2.17, -0.4), 0.028, 6);
        });
        c.matte(brass()).turned(v(0.0, 2.17, -0.44), Vec3::NEG_Z, &[(0.0, 0.05), (0.04, 0.06), (0.05, 0.03)], 9);
        c.matte(black());
        c.wire(
            &[v(0.0, 2.15, -0.4), v(-0.25, 2.02, -0.5), v(-0.42, 1.6, -0.38), v(-0.44, 1.5, 0.0), v(-0.34, 1.66, 0.3)],
            0.032,
            6,
        );
    });
    masked(c);
    gun(c, sleeve(brown, leather()), |c| {
        c.matte(apa::steel());
        c.turned(
            v(0.0, -0.02, 0.1),
            Vec3::Z,
            &[(0.0, 0.05), (0.05, 0.075), (0.5, 0.075), (0.55, 0.045), (1.25, 0.04)],
            10,
        );
        c.matte(steel());
        c.slab(-0.03, 0.03, &[(0.38, -0.08), (0.48, -0.08), (0.46, -0.28), (0.38, -0.28)]);
        c.slab(-0.03, 0.03, &[(0.78, -0.05), (0.87, -0.05), (0.86, -0.22), (0.79, -0.22)]);
        c.turned(
            v(0.0, -0.02, 1.3),
            Vec3::Z,
            &[(0.0, 0.05), (0.08, 0.085), (0.34, 0.095), (0.34, 0.07), (0.1, 0.05)],
            11,
        );
        c.matte(apa::red()).turned(v(0.0, -0.02, 0.98), Vec3::Z, &[(0.0, 0.058), (0.12, 0.058)], 10);
        // The pilot flame under the nozzle.
        c.matte(brass()).rod(v(0.0, -0.13, 0.9), v(0.0, -0.13, 1.6), 0.018, 5);
        c.matte(rgb(0.95, 0.55, 0.15)).turned(
            v(0.0, -0.13, 1.6),
            Vec3::Z,
            &[(0.0, 0.025), (0.05, 0.03), (0.15, 0.0)],
            6,
        );
    });
    done(apa::finish())
}

/// The mortar man: the tube on his shoulder, its plate on his back, bombs across his chest.
pub(in crate::sculpt) fn mortar(c: &mut Clay) -> Finish {
    let ochre = rgb(0.42, 0.36, 0.22);
    stand(c, legs(ochre));
    c.moving(on(Limb::Body));
    pelvis(c, ochre * 0.72, 12);
    coat(c, ochre, 0.98, true);
    pouches(c, leather() * 1.15, &[(1.5, 0.2), (-1.5, 0.2)]);
    c.set(Vec3::ZERO, chest(), |c| {
        lames(c, true);
        // Bombs in loops of a cross belt.
        c.matte(leather());
        for y in [1.52, 1.78] {
            rounds(c, &[(y, 0.0, 0.352, 0.262), (y + 0.06, 0.0, 0.358, 0.266)], 16, 2.4, 0.0);
        }
        for k in 0..4 {
            let x = (k as f32 - 1.5) * 0.14;
            c.matte(apa::brick());
            let bomb = [(0.0, 0.03), (0.12, 0.03), (0.2, 0.062), (0.32, 0.062), (0.42, 0.0)];
            c.turned(v(x, 1.45, 0.31 - x * x * 0.5), Vec3::Y, &bomb, 8);
            c.matte(apa::red()).turned(v(x, 1.68, 0.31 - x * x * 0.5), Vec3::Y, &[(0.0, 0.066), (0.04, 0.066)], 8);
        }
        // The plate, ribbed, and the legs folded across it.
        c.matte(apa::deep());
        c.set(v(0.0, 1.68, -0.32), turn(0.0, PI / 2.0, 0.0), |c| {
            c.turned(Vec3::ZERO, Vec3::NEG_Y, &[(0.0, 0.34), (0.05, 0.34), (0.08, 0.28)], 18);
            c.matte(apa::steel());
            for k in 0..3 {
                c.set(v(0.0, -0.09, 0.0), turn(k as f32 * PI / 3.0, 0.0, 0.0), |c| {
                    c.cuboid(Vec3::ZERO, v(0.05, 0.05, 0.58))
                });
            }
        });
        c.matte(steel()).rod(v(-0.3, 1.35, -0.46), v(0.24, 2.05, -0.46), 0.03, 7);
        c.rod(v(-0.2, 1.33, -0.46), v(0.32, 1.98, -0.46), 0.03, 7);
    });
    helmet(c);
    launcher(c, Sleeve { pad: Some(leather()), ..sleeve(ochre, leather()) }, |c| {
        let tube = v(0.0, 0.05, 0.0);
        c.matte(apa::steel());
        let barrel = [
            (0.0, 0.0),
            (0.02, 0.07),
            (0.08, 0.08),
            (0.1, 0.15),
            (1.85, 0.14),
            (1.86, 0.175),
            (1.98, 0.175),
            (1.98, 0.12),
            (1.8, 0.11),
        ];
        c.turned(tube - Vec3::Z * 0.85, Vec3::Z, &barrel, 16);
        c.matte(apa::red());
        c.turned(tube + Vec3::Z * 0.75, Vec3::Z, &[(0.0, 0.152), (0.09, 0.152)], 14);
        c.matte(leather()).turned(tube - Vec3::Z * 0.2, Vec3::Z, &[(0.0, 0.158), (0.45, 0.158)], 14);
        c.matte(apa::deep());
        for z in [-0.5, 0.5] {
            c.turned(tube + Vec3::Z * z, Vec3::Z, &[(0.0, 0.17), (0.07, 0.17)], 14);
        }
        c.slab(-0.03, 0.03, &[(0.36, -0.08), (0.46, -0.08), (0.44, -0.3), (0.36, -0.3)]);
        c.slab(-0.03, 0.03, &[(0.7, -0.08), (0.79, -0.08), (0.78, -0.25), (0.71, -0.25)]);
        c.cuboid(v(0.19, 0.16, 0.3), v(0.08, 0.14, 0.18));
        c.matte(brass()).cuboid(v(0.19, 0.16, 0.4), v(0.05, 0.08, 0.02));
    });
    done(apa::finish())
}

/// The urban assault trooper: plates over his coat, a drum-fed gun, breaching charges behind.
pub(in crate::sculpt) fn assault(c: &mut Clay) -> Finish {
    let grey = rgb(0.29, 0.31, 0.31);
    stand(c, legs(grey));
    for (s, limb) in [(1.0, Limb::LeftLeg), (-1.0, Limb::RightLeg)] {
        c.moving(on(limb));
        c.matte(apa::deep());
        against(c, v(s * 0.2, 0.93, 0.17), s * 0.15, 0.1, |c| {
            c.bevel = 0.02;
            c.plan(0.0, 0.05, 0.03, &[(-0.1, -0.15), (0.1, -0.15), (0.08, 0.15), (-0.08, 0.15)]);
        });
    }
    c.moving(on(Limb::Body));
    pelvis(c, grey * 0.72, 12);
    coat(c, grey, 0.9, false);
    pouches(c, leather() * 1.15, &[(0.6, 0.18), (-0.6, 0.18), (1.4, 0.18), (-1.4, 0.18)]);
    c.set(Vec3::ZERO, chest(), |c| {
        lames(c, false);
        // A breastplate in three bands, bolted at the sides.
        c.bevel = 0.02;
        for (k, (y, w)) in [(1.5, 0.5), (1.68, 0.56), (1.86, 0.5)].into_iter().enumerate() {
            c.matte(if k == 1 { apa::brick() } else { apa::steel() });
            c.set(v(0.0, y, 0.215 + 0.025 * (k == 1) as u8 as f32), turn(0.0, -0.06, 0.0), |c| {
                c.plan(
                    -0.085,
                    0.085,
                    0.01,
                    &[(-w / 2.0, -0.05), (w / 2.0, -0.05), (w * 0.38, 0.075), (-w * 0.38, 0.075)],
                );
            });
            c.matte(brass());
            c.both(|c| c.lump(v(w * 0.34, y, 0.29), FLAT, v(0.035, 0.035, 0.03), 6));
        }
        // Charges in a frame.
        c.matte(wood()).cuboid(v(0.0, 1.66, -0.3), v(0.42, 0.6, 0.06));
        for (k, y) in [1.44, 1.66, 1.88].into_iter().enumerate() {
            c.matte([apa::brick(), apa::red(), apa::brick()][k]).cuboid(v(0.0, y, -0.42), v(0.4, 0.18, 0.17));
            c.matte(black()).cuboid(v(0.0, y, -0.51), v(0.16, 0.1, 0.03));
        }
        c.matte(brass()).wire(&[v(0.1, 1.44, -0.52), v(0.2, 1.66, -0.54), v(0.1, 1.88, -0.52)], 0.012, 4);
    });
    helmet(c);
    c.matte(apa::deep());
    let guard = [(2.1, 0.06, 0.12, 0.15), (2.2, 0.06, 0.14, 0.17), (2.29, 0.05, 0.155, 0.172)];
    rounds(c, &guard, 12, 2.2, 0.0);
    gun(c, Sleeve { pad: Some(apa::steel()), ..sleeve(grey, leather()) }, |c| {
        c.matte(wood());
        c.slab(-0.04, 0.04, &[(-0.02, -0.15), (0.04, -0.16), (0.3, -0.07), (0.3, 0.03), (0.0, 0.03)]);
        c.matte(steel());
        c.cuboid(v(0.0, 0.0, 0.52), v(0.095, 0.13, 0.5));
        c.slab(-0.028, 0.028, &[(0.34, -0.06), (0.43, -0.06), (0.4, -0.26), (0.32, -0.26)]);
        c.turned(v(-0.08, -0.17, 0.6), Vec3::X, &[(0.0, 0.13), (0.02, 0.15), (0.14, 0.15), (0.16, 0.13)], 14);
        c.turned(
            v(0.0, 0.01, 0.76),
            Vec3::Z,
            &[(0.0, 0.05), (0.42, 0.05), (0.44, 0.032), (0.62, 0.032), (0.63, 0.055), (0.75, 0.055)],
            10,
        );
        for k in 0..4 {
            c.turned(v(0.0, 0.01, 0.8 + k as f32 * 0.09), Vec3::Z, &[(0.0, 0.062), (0.035, 0.062)], 10);
        }
        c.matte(wood()).cuboid(v(0.0, -0.075, 0.93), v(0.07, 0.07, 0.24));
        c.matte(apa::red()).turned(v(0.085, -0.17, 0.6), Vec3::X, &[(0.0, 0.06), (0.008, 0.06)], 10);
    });
    done(apa::finish())
}
