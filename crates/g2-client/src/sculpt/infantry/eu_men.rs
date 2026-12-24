//! The EU's soldiers: plate carriers over grey fatigues, hard pads, cut-away helmets.

use super::*;

fn cloth() -> Vec3 {
    rgb(0.47, 0.50, 0.50)
}

fn web() -> Vec3 {
    eu::slate() * 0.85
}

fn pouch() -> Vec3 {
    rgb(0.36, 0.36, 0.31)
}

fn legs() -> Legs {
    Legs { cloth: cloth(), boot: eu::dark(), shin: Shin::Pads(eu::pale()), sides: 12 }
}

fn sleeves() -> Sleeve {
    Sleeve { pad: Some(eu::pale()), ..sleeve(cloth(), eu::dark()) }
}

/// A holster strapped to the right thigh.
fn holster(c: &mut Clay) {
    c.moving(on(Limb::RightLeg));
    c.matte(eu::dark());
    c.set(v(-0.335, 0.98, 0.02), turn(0.0, 0.06, -0.06), |c| {
        c.slab(-0.04, 0.04, &[(-0.07, 0.12), (0.09, 0.12), (0.07, -0.02), (0.035, -0.17), (-0.045, -0.17)]);
        c.cuboid(v(-0.01, 0.16, -0.06), v(0.05, 0.12, 0.07));
    });
}

/// The carrier: a band round the ribs with its webbing, plates front and back, straps over the
/// shoulders.
fn carrier(c: &mut Clay, web: Vec3) {
    c.matte(web);
    rounds(c, &[(1.42, 0.0, 0.31, 0.225), (1.6, 0.0, 0.335, 0.24), (1.74, 0.0, 0.352, 0.24)], 16, 2.9, 0.0);
    c.matte(web * 1.5);
    for y in [1.47, 1.55, 1.63, 1.71] {
        let w = 0.316 + (y - 1.42) * 0.13;
        rounds(c, &[(y, 0.0, w, 0.24), (y + 0.028, 0.0, w, 0.24)], 16, 2.9, 0.0);
    }
    for back in [false, true] {
        c.set(Vec3::ZERO, turn(if back { PI } else { 0.0 }, 0.0, 0.0), |c| {
            against(c, v(0.0, 1.76, 0.195), 0.0, 0.08, |c| {
                c.bevel = 0.02;
                c.matte(web);
                c.plan(
                    0.0,
                    0.1,
                    0.035,
                    &[(-0.14, -0.23), (0.14, -0.23), (0.23, -0.08), (0.23, 0.2), (-0.23, 0.2), (-0.23, -0.08)],
                );
            });
        });
    }
    c.both(|c| {
        c.matte(web);
        let over = [
            v(0.155, 1.93, 0.25),
            v(0.18, 2.035, 0.15),
            v(0.19, 2.065, 0.0),
            v(0.18, 2.03, -0.15),
            v(0.16, 1.93, -0.22),
        ];
        strap(c, &over, Vec3::X, 0.13, 0.045);
    });
}

/// Three magazines in front.
fn magazines(c: &mut Clay) {
    for (k, x) in [-0.155, 0.0, 0.155].into_iter().enumerate() {
        c.set(v(x, 1.555, 0.335), turn(x * 0.9, 0.0, 0.0), |c| {
            c.bevel = 0.015;
            c.matte(pouch() * [1.0, 1.08, 0.95][k]).cuboid(Vec3::ZERO, v(0.135, 0.2, 0.1));
            c.matte(pouch() * 0.72).cuboid(v(0.0, 0.07, 0.012), v(0.142, 0.075, 0.105));
            c.matte(eu::dark()).cuboid(v(0.0, 0.12, 0.0), v(0.09, 0.07, 0.055));
        });
    }
}

/// A radio high on the left of the chest.
fn radio(c: &mut Clay) {
    c.matte(eu::dark()).cuboid(v(0.14, 1.78, 0.32), v(0.1, 0.19, 0.07));
    c.rod(v(0.165, 1.86, 0.32), v(0.175, 2.06, 0.31), 0.012, 5);
    c.matte(eu::orange()).cuboid(v(0.14, 1.815, 0.357), v(0.06, 0.035, 0.01));
}

/// Two lames over each shoulder, the owner's colour; only the outer one where a launcher rests.
fn lames(c: &mut Clay, laden: bool) {
    c.bevel = 0.025;
    c.team();
    for s in [1.0, -1.0] {
        c.within(Affine3A::from_scale(v(s, 1.0, 1.0)), |c| {
            if s > 0.0 || !laden {
                c.set(v(0.375, 2.025, 0.0), turn(0.0, 0.0, -0.5), |c| {
                    c.plan(
                        -0.02,
                        0.055,
                        0.04,
                        &[
                            (-0.15, 0.1),
                            (-0.09, 0.18),
                            (0.13, 0.17),
                            (0.17, 0.0),
                            (0.13, -0.17),
                            (-0.09, -0.18),
                            (-0.15, -0.1),
                        ],
                    );
                });
            }
            c.set(v(0.5, 1.89, 0.0), turn(0.0, 0.0, -1.2), |c| {
                c.plan(-0.02, 0.04, 0.03, &[(-0.1, 0.16), (0.1, 0.13), (0.13, 0.0), (0.1, -0.13), (-0.1, -0.16)]);
            });
        });
    }
}

const SHELL: [(f32, f32, f32, f32); 7] = [
    (2.375, 0.01, 0.186, 0.214),
    (2.4, 0.01, 0.196, 0.226),
    (2.48, 0.0, 0.196, 0.226),
    (2.56, 0.0, 0.172, 0.2),
    (2.62, -0.005, 0.122, 0.146),
    (2.65, -0.01, 0.058, 0.07),
    (2.656, -0.01, 0.0, 0.0),
];

/// Collar, face, headset and the helmet over it, a crest in the owner's colour along its crown.
fn head(c: &mut Clay) {
    c.matte(cloth() * 0.75);
    rounds(c, &[(2.04, 0.0, 0.17, 0.15), (2.1, 0.01, 0.15, 0.14), (2.16, 0.02, 0.125, 0.12)], 12, 2.0, 0.05);
    face(c, skin(0), black(), false, 11);
    c.matte(eu::pale());
    rounds(c, &SHELL, 18, 2.15, 0.0);
    // It comes lower behind.
    rounds(c, &[(2.22, -0.06, 0.13, 0.12), (2.25, -0.06, 0.155, 0.145), (2.4, -0.045, 0.184, 0.17)], 14, 2.2, 0.0);
    c.both(|c| {
        c.matte(eu::dark());
        c.turned(v(0.13, 2.29, 0.02), Vec3::X, &[(0.0, 0.085), (0.05, 0.09), (0.075, 0.07), (0.08, 0.03)], 10);
        c.cuboid(v(0.196, 2.42, 0.0), v(0.025, 0.045, 0.2));
        c.wire(&[v(0.13, 2.26, 0.1), v(0.1, 2.12, 0.14)], 0.012, 4);
    });
    c.wire(&[v(-0.13, 2.25, 0.07), v(-0.13, 2.19, 0.19), v(-0.04, 2.18, 0.23)], 0.011, 4);
    c.team();
    // Along the crown, just off the shell.
    let front = SHELL[2..].iter().map(|r| v(0.0, r.0 + 0.012, r.1 + r.3 + 0.012));
    let behind = SHELL[2..6].iter().rev().map(|r| v(0.0, r.0 + 0.012, r.1 - r.3 - 0.012));
    let crest: Vec<Vec3> = front.chain(behind).collect();
    strap(c, &crest, Vec3::X, 0.11, 0.035);
}

/// The recon trooper: a plate carrier hung with pouches over grey fatigues, a cut-away helmet
/// with night glasses folded up on it, a full pack with an aerial, a stubby rifle with a sight.
pub(in crate::sculpt) fn recon_trooper(c: &mut Clay) -> Finish {
    let (dark, pouch) = (eu::dark(), pouch());
    stand(c, legs());
    c.moving(on(Limb::LeftLeg));
    c.matte(cloth() * 0.9);
    c.set(v(0.325, 0.98, 0.05), turn(0.1, 0.0, 0.07), |c| {
        c.cuboid(Vec3::ZERO, v(0.07, 0.22, 0.2));
        c.cuboid(v(0.012, 0.09, 0.0), v(0.07, 0.07, 0.215));
    });
    holster(c);
    hips(c, cloth(), dark);
    pouches(c, pouch, &[(1.25, 0.15), (-1.5, 0.13), (2.2, 0.17), (-2.3, 0.17)]);
    c.set(Vec3::ZERO, chest(), |c| {
        ribs(c, cloth(), 16, 0.012);
        carrier(c, web());
        magazines(c);
        radio(c);
        c.matte(pouch).cuboid(v(-0.12, 1.76, 0.315), v(0.17, 0.13, 0.06));
        c.matte(pouch * 0.72).cuboid(v(-0.12, 1.805, 0.32), v(0.176, 0.045, 0.066));
        lames(c, false);

        // The pack: a stuffed sack in a harness, side pockets, a mat rolled up beneath.
        c.matte(pouch * 0.86);
        sack(c, v(0.0, 1.73, -0.42), 0.5, 0.62, 0.27);
        c.matte(pouch);
        sack(c, v(0.0, 1.64, -0.57), 0.36, 0.34, 0.12);
        c.both(|c| sack(c, v(0.29, 1.62, -0.42), 0.12, 0.34, 0.2));
        c.team();
        c.bevel = 0.03;
        c.plan(2.0, 2.085, 0.05, &oct_(0.265, 0.155, 0.06, -0.42));
        c.matte(dark);
        for x in [-0.15, 0.15] {
            let line = [v(x, 2.095, -0.28), v(x, 2.095, -0.55), v(x, 1.98, -0.585), v(x, 1.8, -0.585)];
            strap(c, &line, Vec3::X, 0.035, 0.02);
        }
        c.matte(rgb(0.46, 0.43, 0.34));
        c.turned(v(-0.29, 1.35, -0.44), Vec3::X, &[(0.0, 0.03), (0.0, 0.1), (0.58, 0.1), (0.58, 0.03)], 10);
        c.matte(dark);
        for x in [-0.17, 0.17] {
            c.turned(v(x - 0.02, 1.35, -0.44), Vec3::X, &[(0.0, 0.108), (0.04, 0.108)], 10);
        }
        c.turned(
            v(0.2, 1.95, -0.52),
            v(0.05, 1.0, -0.12),
            &[(0.0, 0.03), (0.22, 0.026), (0.24, 0.012), (0.95, 0.008)],
            6,
        );
    });

    head(c);
    c.matte(rgb(0.03, 0.045, 0.06));
    rounds(c, &[(2.3, 0.05, 0.15, 0.172), (2.33, 0.05, 0.158, 0.182), (2.39, 0.05, 0.158, 0.18)], 14, 2.3, 0.0);
    c.matte(dark);
    // Night glasses, tipped up out of the way.
    let tube = [(0.0, 0.034), (0.09, 0.034), (0.1, 0.044), (0.15, 0.046)];
    c.both(|c| c.turned(v(0.05, 2.53, 0.21), v(0.0, 0.75, 0.66), &tube, 9));
    c.cuboid(v(0.0, 2.49, 0.225), v(0.11, 0.1, 0.045));
    c.cuboid(v(0.0, 2.43, -0.235), v(0.13, 0.09, 0.05));

    gun(c, sleeves(), |c| {
        c.matte(eu::grey() * 0.8);
        c.slab(
            -0.042,
            0.042,
            &[
                (0.04, -0.13),
                (0.3, -0.12),
                (0.38, -0.065),
                (0.66, -0.055),
                (0.66, 0.05),
                (0.5, 0.075),
                (0.12, 0.065),
                (0.04, 0.045),
            ],
        );
        c.matte(steel());
        c.cuboid(v(0.0, -0.045, 0.025), v(0.075, 0.2, 0.035));
        c.slab(-0.03, 0.03, &[(0.17, -0.1), (0.27, -0.1), (0.32, -0.34), (0.22, -0.36)]);
        c.slab(-0.03, 0.03, &[(0.44, -0.05), (0.51, -0.05), (0.48, -0.22), (0.41, -0.22)]);
        c.cuboid(v(0.0, 0.0, 0.82), v(0.085, 0.1, 0.34));
        for z in [0.7, 0.78, 0.86, 0.94] {
            c.cuboid(v(0.0, 0.0, z), v(0.1, 0.055, 0.045));
        }
        c.cuboid(v(0.0, 0.075, 0.6), v(0.035, 0.03, 0.76));
        c.turned(
            v(0.0, 0.01, 0.98),
            Vec3::Z,
            &[(0.0, 0.024), (0.24, 0.022), (0.245, 0.036), (0.38, 0.038), (0.38, 0.02)],
            8,
        );
        c.cuboid(v(0.0, 0.11, 0.42), v(0.05, 0.05, 0.16));
        scope(c, v(0.0, 0.165, 0.28), 0.34, 0.034);
        c.matte(dark).cuboid(v(0.065, 0.01, 0.9), v(0.04, 0.05, 0.11));
    });
    done(eu::finish())
}

/// A telescope `long` from `at`, its tube `r` thick, its glass blue.
fn scope(c: &mut Clay, at: Vec3, long: f32, r: f32) {
    let rings =
        [(0.0, r * 1.25), (long * 0.18, r), (long * 0.6, r), (long * 0.74, r * 1.5), (long, r * 1.5), (long, r * 1.2)];
    c.turned(at, Vec3::Z, &rings, 10);
    c.matte(rgb(0.10, 0.25, 0.32)).turned(at + Vec3::Z * (long - 0.015), Vec3::Z, &[(0.0, r * 1.2), (0.012, 0.02)], 8);
}

/// The rocket trooper: a square launcher with a sight on the shoulder, a visor down over his
/// face, two reloads in tubes on a frame on his back.
pub(in crate::sculpt) fn rocket_trooper(c: &mut Clay) -> Finish {
    let (dark, pale) = (eu::dark(), eu::pale());
    stand(c, legs());
    holster(c);
    hips(c, cloth(), dark);
    pouches(c, pouch(), &[(0.55, 0.16), (-0.6, 0.16), (1.35, 0.2), (-1.5, 0.13), (PI, 0.3)]);
    c.set(Vec3::ZERO, chest(), |c| {
        ribs(c, cloth(), 16, 0.012);
        carrier(c, web());
        radio(c);
        c.matte(pouch()).cuboid(v(-0.1, 1.57, 0.33), v(0.24, 0.19, 0.09));
        c.matte(pouch() * 0.72).cuboid(v(-0.1, 1.64, 0.335), v(0.25, 0.06, 0.1));
        lames(c, true);
        // What the launcher rests on.
        c.matte(dark);
        c.set(v(-0.36, 2.045, 0.0), turn(0.0, 0.0, 0.18), |c| c.cuboid(Vec3::ZERO, v(0.27, 0.07, 0.36)));

        // The frame: two posts, a shelf, and a tube either side of them.
        c.matte(web());
        c.cuboid(v(0.0, 1.72, -0.34), v(0.34, 0.62, 0.1));
        c.cuboid(v(0.0, 1.3, -0.45), v(0.52, 0.05, 0.3));
        c.both(|c| {
            c.matte(pale);
            let tube = [(0.0, 0.1), (0.05, 0.115), (0.86, 0.115), (0.9, 0.1)];
            c.turned(v(0.14, 1.33, -0.49), Vec3::Y, &tube, 12);
            c.matte(eu::orange()).turned(v(0.14, 1.98, -0.49), Vec3::Y, &[(0.0, 0.12), (0.06, 0.12)], 12);
            c.matte(dark);
            for y in [1.45, 1.8] {
                c.turned(v(0.14, y, -0.49), Vec3::Y, &[(0.0, 0.123), (0.045, 0.123)], 12);
            }
            c.team().turned(v(0.14, 2.2, -0.49), Vec3::Y, &[(0.0, 0.125), (0.07, 0.125), (0.09, 0.09)], 12);
        });
        c.matte(dark);
        c.cuboid(v(0.0, 1.8, -0.62), v(0.4, 0.05, 0.025));
        c.cuboid(v(0.0, 1.47, -0.62), v(0.4, 0.05, 0.025));
    });
    head(c);
    // A clear visor in a hinged frame.
    c.matte(rgb(0.05, 0.10, 0.13));
    let visor =
        [(2.2, 0.075, 0.135, 0.185), (2.27, 0.05, 0.168, 0.21), (2.38, 0.03, 0.19, 0.225), (2.42, 0.02, 0.2, 0.225)];
    c.sheet((10, 3), 0.014, |u, t| {
        let k = ((t * 3.0) as usize).min(2);
        let (p, q, f) = (visor[k], visor[k + 1], t * 3.0 - k as f32);
        let mix = |a: f32, b: f32| a + (b - a) * f;
        let a = (u - 0.5) * 2.5;
        v(a.sin() * mix(p.2, q.2), mix(p.0, q.0), mix(p.1, q.1) + a.cos() * mix(p.3, q.3))
    });
    c.matte(dark);
    c.both(|c| c.cuboid(v(0.195, 2.44, 0.09), v(0.03, 0.06, 0.09)));

    launcher(c, sleeves(), |c| {
        let tube = v(0.0, 0.05, 0.0);
        c.matte(pale);
        bar(c, tube, (-0.72, 0.98), (0.27, 0.27), 0.05);
        c.matte(web());
        bar(c, tube, (0.9, 1.08), (0.33, 0.33), 0.06);
        bar(c, tube, (-0.84, -0.66), (0.33, 0.33), 0.06);
        bar(c, tube, (-0.16, 0.12), (0.295, 0.295), 0.055);
        c.matte(black());
        bar(c, tube, (1.06, 1.085), (0.23, 0.23), 0.04);
        bar(c, tube, (-0.845, -0.82), (0.23, 0.23), 0.04);
        c.matte(eu::orange());
        bar(c, tube, (0.72, 0.78), (0.28, 0.28), 0.052);
        bar(c, tube, (-0.5, -0.46), (0.28, 0.28), 0.052);
        // Rails along it, the sight to his side of it, grip and trigger beneath.
        c.matte(dark);
        for x in [-0.09, 0.09] {
            c.cuboid(v(x, 0.195, 0.16), v(0.03, 0.03, 1.3));
        }
        c.cuboid(v(0.2, 0.13, 0.4), v(0.13, 0.2, 0.32));
        c.cuboid(v(0.2, 0.25, 0.36), v(0.09, 0.05, 0.2));
        c.cuboid(v(0.21, 0.13, 0.21), v(0.09, 0.1, 0.08));
        c.matte(rgb(0.10, 0.25, 0.32)).cuboid(v(0.2, 0.15, 0.562), v(0.08, 0.09, 0.012));
        c.matte(dark);
        c.slab(-0.03, 0.03, &[(0.36, -0.08), (0.45, -0.08), (0.43, -0.34), (0.35, -0.34)]);
        c.slab(-0.035, 0.035, &[(0.66, -0.08), (0.86, -0.08), (0.82, -0.2), (0.7, -0.2)]);
    });
    done(eu::finish())
}

/// Torn strips of cloth hung at the places given: `(at, yaw, length)`.
fn rags(c: &mut Clay, tints: [Vec3; 3], at: impl Iterator<Item = (Vec3, f32, f32)>) {
    for (k, (p, yaw, long)) in at.enumerate() {
        let (a, w) = (scatter(k as u32 * 3 + 1), 0.06 + 0.05 * scatter(k as u32 * 5 + 2));
        c.matte(tints[k % 3]);
        c.set(p, turn(yaw, 0.0, (a - 0.5) * 0.7), |c| {
            c.sheet((1, 2), 0.014, |u, t| {
                v((u - 0.5) * w * (1.15 - 0.7 * t), -t * long, 0.03 + 0.05 * (t * PI * 0.8).sin())
            });
        });
    }
}

/// The sniper: a hood and cape hung with torn strips over the fatigues, and a long rifle, wound
/// in the same cloth, with its bipod folded.
pub(in crate::sculpt) fn sniper(c: &mut Clay) -> Finish {
    let (moss, dun, leaf) = (rgb(0.25, 0.29, 0.19), rgb(0.42, 0.39, 0.27), rgb(0.33, 0.38, 0.24));
    stand(c, Legs { shin: Shin::Pads(eu::slate()), cloth: rgb(0.38, 0.40, 0.35), ..legs() });
    holster(c);
    hips(c, rgb(0.38, 0.40, 0.35), eu::dark());
    pouches(c, pouch(), &[(0.5, 0.15), (-0.55, 0.15)]);
    c.set(Vec3::ZERO, chest(), |c| {
        ribs(c, cloth(), 14, 0.012);
        carrier(c, web());
        magazines(c);
        // The cape, open in front; it hangs lower behind.
        let at = |u: f32, t: f32| {
            let a = 0.5 + u * (TAU - 1.0);
            let out = 1.0 + 0.09 * t * (a * 7.0).sin();
            let (w, d) = (0.2 + 0.36 * t.powf(0.42), 0.17 + 0.26 * t.powf(0.5));
            let hem = 0.88 - 0.17 * a.cos();
            v(a.sin() * w * out, 2.1 - t.powf(1.35) * hem, -0.03 + a.cos() * d * out)
        };
        c.matte(moss);
        c.sheet((30, 7), 0.025, at);
        let spots = (0..46u32).map(|k| {
            let (u, t) = ((k as f32 * 0.618).fract(), 0.22 + 0.78 * scatter(k * 7 + 3));
            let a = 0.5 + u * (TAU - 1.0);
            (at(u, t), a, 0.2 + 0.14 * scatter(k + 40))
        });
        rags(c, [dun, leaf, moss * 0.6], spots);
        // His colours: a broad band down the back of the cape.
        c.team();
        c.sheet((3, 5), 0.02, |u, t| {
            at(0.5 + (u - 0.5) * 0.1, 0.32 + 0.55 * t) * v(1.0, 1.0, 1.04) + v(0.0, 0.01, -0.055)
        });
    });
    face(c, skin(0) * 0.8, black(), false, 12);
    c.matte(rgb(0.23, 0.25, 0.2));
    rounds(c, &[(2.04, 0.0, 0.17, 0.15), (2.14, 0.05, 0.13, 0.15), (2.25, 0.055, 0.145, 0.172)], 12, 2.1, 0.04);
    c.matte(moss * 0.6);
    rounds(c, &[(2.36, 0.0, 0.16, 0.185), (2.45, 0.0, 0.165, 0.19), (2.56, -0.01, 0.1, 0.13)], 14, 2.2, 0.02);
    // The hood, drawn to a peak over his brow.
    let hood = |u: f32, t: f32| {
        let a = 0.72 + u * (TAU - 1.44);
        let front = (a.cos().max(0.0)) * 0.05;
        let (y, w, d) = if t < 0.45 {
            let k = t / 0.45;
            (2.64 - 0.13 * k * k, 0.215 * (k * 1.57).sin(), 0.235 * (k * 1.57).sin())
        } else {
            let k = (t - 0.45) / 0.55;
            (2.51 - 0.5 * k, 0.215 + 0.045 * k * k, 0.235 + 0.02 * k)
        };
        v(a.sin() * w, y + front, -0.01 + a.cos() * d + front)
    };
    c.matte(moss * 1.15);
    c.sheet((22, 8), 0.028, hood);
    let spots = (0..20u32).map(|k| {
        let (u, t) = (0.06 + 0.88 * (k as f32 * 0.618).fract(), 0.3 + 0.5 * scatter(k * 11 + 5));
        (hood(u, t), 0.72 + u * (TAU - 1.44), 0.16 + 0.1 * scatter(k + 90))
    });
    rags(c, [leaf, dun, moss * 0.6], spots);
    c.team();
    // And a tab over the crown of the hood.
    let tab: Vec<Vec3> = (0..=5).map(|k| hood(0.5, 0.05 + k as f32 * 0.09) + v(0.0, 0.03, -0.015)).collect();
    strap(c, &tab, Vec3::X, 0.13, 0.03);

    let arms = Sleeve { cloth: moss * 1.2, fore: moss * 1.2, ..sleeves() };
    gun(c, Sleeve { pad: None, ..arms }, |c| {
        c.matte(dun * 0.75);
        c.slab(
            -0.04,
            0.04,
            &[
                (-0.02, -0.15),
                (0.1, -0.14),
                (0.3, -0.07),
                (0.42, -0.07),
                (0.95, -0.05),
                (1.0, 0.03),
                (0.3, 0.045),
                (0.26, 0.0),
                (0.14, 0.0),
                (0.08, 0.05),
                (-0.02, 0.05),
            ],
        );
        c.matte(steel());
        c.slab(-0.03, 0.03, &[(0.34, -0.06), (0.42, -0.06), (0.38, -0.22), (0.31, -0.22)]);
        c.cuboid(v(0.0, -0.1, 0.56), v(0.055, 0.12, 0.13));
        c.cuboid(v(0.0, 0.06, 0.55), v(0.055, 0.06, 0.45));
        c.rod(v(0.05, 0.05, 0.42), v(0.12, 0.02, 0.4), 0.013, 5);
        let barrel = [(0.0, 0.036), (0.55, 0.028), (0.92, 0.026), (0.93, 0.05), (1.12, 0.05), (1.12, 0.02)];
        c.turned(v(0.0, 0.035, 0.95), Vec3::Z, &barrel, 9);
        for z in [0.4, 0.66] {
            c.cuboid(v(0.0, 0.11, z), v(0.05, 0.07, 0.05));
        }
        scope(c, v(0.0, 0.17, 0.22), 0.6, 0.036);
        c.matte(steel());
        c.both(|c| {
            c.rod(v(0.02, -0.03, 0.98), v(0.05, -0.05, 1.42), 0.014, 5);
            c.lump(v(0.05, -0.05, 1.43), FLAT, v(0.04, 0.04, 0.05), 5);
        });
        // Wound in cloth, whose ends hang loose.
        c.matte(leaf);
        for (k, z) in [0.72, 0.84, 1.12, 1.24, 1.5].into_iter().enumerate() {
            let r = if k < 2 { 0.07 } else { 0.046 };
            c.turned(v(0.0, if k < 2 { 0.0 } else { 0.035 }, z), v(0.12, 0.0, 1.0), &[(0.0, r), (0.075, r)], 7);
        }
        let ends = [0.76, 0.88, 1.16, 1.28, 1.54].map(|z| (v(0.0, 0.0, z), PI / 2.0, 0.17));
        rags(c, [dun, moss * 0.7, leaf], ends.into_iter());
    });
    done(eu::finish())
}

/// The EU Commando: no helmet but a bandanna, bare arms, a heavy vest hung with charges and a
/// short gun with a drum.
pub(in crate::sculpt) fn eu_commando(c: &mut Clay) -> Finish {
    let (dark, web) = (eu::dark(), rgb(0.19, 0.20, 0.19));
    let (green, clay) = (rgb(0.33, 0.36, 0.28), rgb(0.66, 0.60, 0.42));
    stand(c, Legs { cloth: green, shin: Shin::Pads(eu::slate()), ..legs() });
    holster(c);
    // A knife down the other thigh.
    c.moving(on(Limb::LeftLeg));
    c.set(v(0.335, 1.0, 0.06), turn(0.0, 0.0, 0.08), |c| {
        c.matte(dark).cuboid(v(0.0, -0.04, 0.0), v(0.045, 0.28, 0.08));
        c.matte(wood()).rod(v(0.0, 0.1, 0.0), v(0.0, 0.24, 0.0), 0.026, 6);
        c.matte(steel()).cuboid(v(0.0, 0.105, 0.0), v(0.05, 0.025, 0.12));
    });
    hips(c, green, dark);
    pouches(c, pouch(), &[(0.6, 0.17), (-0.65, 0.17), (1.5, 0.2), (-1.55, 0.2), (2.5, 0.2), (-2.5, 0.2)]);
    c.set(Vec3::ZERO, chest(), |c| {
        c.within(Affine3A::from_scale(v(1.05, 1.0, 1.06)), |c| ribs(c, rgb(0.23, 0.25, 0.24), 16, 0.0));
        carrier(c, web);
        magazines(c);
        sling(c, 1.0, 0.09, 0.03);
        cartridges(c, 1.0, 13);
        // The charges he sets, on a board behind: three bricks taped and wired to a timer.
        c.bevel = 0.02;
        c.matte(web).cuboid(v(0.0, 1.72, -0.33), v(0.5, 0.62, 0.1));
        for (k, y) in [1.53, 1.71, 1.89].into_iter().enumerate() {
            c.matte(clay * [1.0, 0.92, 1.05][k]).cuboid(v(0.0, y, -0.43), v(0.44, 0.14, 0.13));
            c.matte(dark);
            c.both(|c| c.cuboid(v(0.13, y, -0.432), v(0.045, 0.15, 0.14)));
            c.cuboid(v(0.0, y, -0.51), v(0.13, 0.09, 0.04));
            c.matte(eu::orange()).cuboid(v(0.0, y + 0.01, -0.533), v(0.08, 0.035, 0.01));
            let x = 0.16 - k as f32 * 0.03;
            c.wire(&[v(0.06, y, -0.51), v(x, y + 0.07, -0.53), v(x + 0.06, y + 0.12, -0.5)], 0.011, 4);
        }
        c.team();
        c.bevel = 0.03;
        c.plan(1.99, 2.07, 0.04, &oct_(0.25, 0.13, 0.05, -0.38));
        // Broad pads on the shoulders, his arms bare below them.
        c.both(|c| {
            c.set(v(0.385, 2.045, 0.0), turn(0.0, 0.0, -0.5), |c| {
                c.plan(-0.02, 0.05, 0.04, &oct_(0.15, 0.17, 0.07, 0.0));
            });
        });
    });
    c.set(v(0.0, 0.02, 0.0), FLAT, |c| {
        let brown = rgb(0.16, 0.10, 0.06);
        face(c, skin(0), brown, false, 14);
        // A few days without a razor.
        c.matte(skin(0) * 0.62);
        rounds(c, &[(2.12, 0.07, 0.07, 0.09), (2.16, 0.063, 0.108, 0.13), (2.215, 0.06, 0.127, 0.146)], 14, 2.2, 0.0);
        hair(c, brown, 14);
        c.team();
        let band = [
            (2.375, 0.012, 0.16, 0.19),
            (2.385, 0.012, 0.17, 0.198),
            (2.455, 0.0, 0.168, 0.196),
            (2.465, 0.0, 0.155, 0.185),
        ];
        rounds(c, &band, 16, 2.2, 0.0);
        c.lump(v(0.0, 2.41, -0.21), FLAT, v(0.09, 0.08, 0.07), 7);
        tail(c, &[v(0.02, 2.4, -0.22), v(0.07, 2.26, -0.31), v(0.08, 2.08, -0.36)], v(0.95, 0.0, -0.3), 0.1, 0.8);
        tail(c, &[v(-0.02, 2.4, -0.22), v(-0.06, 2.3, -0.33), v(-0.12, 2.16, -0.42)], v(0.95, 0.0, 0.3), 0.09, 0.8);
        // Dog tags on a chain.
        c.matte(brass()).wire(&[v(-0.1, 2.06, 0.12), v(-0.02, 1.98, 0.25), v(0.09, 2.05, 0.12)], 0.01, 4);
    });

    let tan = skin(0);
    gun(c, Sleeve { cloth: tan, fore: tan, hand: tan, pad: None, sides: 12 }, |c| {
        c.matte(eu::grey() * 0.6);
        c.slab(
            -0.05,
            0.05,
            &[(0.22, -0.09), (0.75, -0.075), (0.8, -0.03), (0.8, 0.06), (0.7, 0.085), (0.25, 0.085), (0.2, 0.05)],
        );
        c.matte(steel());
        // A skeleton stock, drum, grips, a perforated jacket round the barrel.
        c.wire(&[v(0.0, 0.05, 0.22), v(0.0, 0.05, 0.0), v(0.0, -0.13, 0.0), v(0.0, -0.06, 0.24)], 0.018, 5);
        c.slab(-0.03, 0.03, &[(0.42, -0.07), (0.51, -0.07), (0.48, -0.25), (0.4, -0.25)]);
        c.turned(v(-0.07, -0.2, 0.63), Vec3::X, &[(0.0, 0.12), (0.012, 0.145), (0.128, 0.145), (0.14, 0.12)], 16);
        c.turned(v(-0.085, -0.2, 0.63), Vec3::X, &[(0.0, 0.04), (0.17, 0.04)], 8);
        c.slab(-0.028, 0.028, &[(0.84, -0.03), (0.91, -0.03), (0.9, -0.2), (0.84, -0.2)]);
        c.turned(v(0.0, 0.02, 0.78), Vec3::Z, &[(0.0, 0.058), (0.4, 0.058)], 9);
        for z in [0.84, 0.92, 1.0, 1.08] {
            c.turned(v(0.0, 0.02, z), Vec3::Z, &[(0.0, 0.066), (0.03, 0.066)], 9);
        }
        c.turned(
            v(0.0, 0.02, 1.16),
            Vec3::Z,
            &[(0.0, 0.03), (0.12, 0.03), (0.12, 0.05), (0.24, 0.05), (0.24, 0.024)],
            9,
        );
        c.cuboid(v(0.0, 0.11, 0.5), v(0.05, 0.05, 0.4));
        c.cuboid(v(0.0, 0.16, 0.58), v(0.07, 0.07, 0.11));
        c.matte(eu::orange()).cuboid(v(0.0, 0.17, 0.64), v(0.04, 0.035, 0.012));
    });
    done(eu::finish())
}

/// The shock trooper: plated all over, his face behind a lit visor, a pack of cells on his back
/// that feeds a gun of coils. Only in the rules played by until step 6 of docs/ZERO_HOUR.md.
pub(in crate::sculpt) fn shock_trooper(c: &mut Clay) -> Finish {
    let (dark, pale, light) = (eu::dark(), eu::pale(), rgb(0.35, 0.80, 0.95));
    stand(c, legs());
    for (s, limb) in [(1.0, Limb::LeftLeg), (-1.0, Limb::RightLeg)] {
        c.moving(on(limb));
        c.matte(pale);
        against(c, v(s * 0.21, 0.95, 0.165), s * 0.2, 0.08, |c| {
            c.bevel = 0.025;
            c.plan(
                0.0,
                0.065,
                0.035,
                &[(-0.11, -0.17), (0.11, -0.17), (0.12, 0.05), (0.07, 0.16), (-0.07, 0.16), (-0.12, 0.05)],
            );
        });
    }
    hips(c, cloth(), dark);
    pouches(c, pouch(), &[(0.8, 0.16), (-0.8, 0.16), (2.4, 0.15), (-2.4, 0.15)]);
    c.set(Vec3::ZERO, chest(), |c| {
        ribs(c, cloth(), 16, 0.012);
        c.matte(web());
        rounds(c, &[(1.42, 0.0, 0.32, 0.235), (1.6, 0.0, 0.345, 0.25), (1.74, 0.0, 0.36, 0.25)], 16, 2.9, 0.0);
        // A cuirass of two plates with a cell in the middle of it.
        c.bevel = 0.025;
        c.matte(pale);
        against(c, v(0.0, 1.77, 0.2), 0.0, 0.08, |c| {
            c.plan(
                0.0,
                0.13,
                0.05,
                &[
                    (-0.13, -0.24),
                    (0.13, -0.24),
                    (0.28, -0.12),
                    (0.27, 0.12),
                    (0.12, 0.2),
                    (-0.12, 0.2),
                    (-0.27, 0.12),
                    (-0.28, -0.12),
                ],
            );
        });
        c.matte(eu::grey());
        for (y, w) in [(1.5, 0.36), (1.41, 0.3)] {
            c.cuboid(v(0.0, y, 0.27), v(w, 0.075, 0.07));
        }
        c.matte(dark).turned(v(0.0, 1.79, 0.32), Vec3::Z, &[(0.0, 0.075), (0.03, 0.075), (0.035, 0.05)], 12);
        c.matte(light).turned(v(0.0, 1.79, 0.352), Vec3::Z, &[(0.0, 0.045), (0.012, 0.035)], 10);
        lames(c, false);
        // The pack: a hull of plates, three cells standing in it, fins to cool them.
        c.matte(web());
        c.plan(1.36, 2.02, 0.05, &oct_(0.27, 0.15, 0.07, -0.4));
        for x in [-0.15, 0.0, 0.15] {
            c.matte(dark).turned(
                v(x, 1.42, -0.54),
                Vec3::Y,
                &[(0.0, 0.055), (0.02, 0.07), (0.6, 0.07), (0.64, 0.05)],
                10,
            );
            c.matte(light);
            for y in [1.55, 1.7, 1.85] {
                c.turned(v(x, y, -0.54), Vec3::Y, &[(0.0, 0.074), (0.05, 0.074)], 10);
            }
        }
        c.matte(pale);
        c.both(|c| c.cuboid(v(0.31, 1.7, -0.4), v(0.05, 0.42, 0.2)));
        c.matte(dark);
        c.wire(&[v(-0.24, 1.5, -0.42), v(-0.44, 1.42, -0.2), v(-0.42, 1.5, 0.15), v(-0.28, 1.7, 0.4)], 0.032, 6);
    });
    head(c);
    // A faceplate from brow to chin, a slot of light across it.
    c.matte(eu::grey());
    let mask =
        [(2.12, 0.06, 0.11, 0.15), (2.18, 0.065, 0.145, 0.18), (2.3, 0.05, 0.168, 0.2), (2.42, 0.03, 0.185, 0.21)];
    rounds(c, &mask, 14, 2.5, 0.0);
    c.matte(light);
    rounds(c, &[(2.31, 0.05, 0.166, 0.208), (2.36, 0.045, 0.17, 0.21)], 14, 2.5, 0.0);
    gun(c, sleeves(), |c| {
        c.matte(eu::grey() * 0.8);
        c.slab(-0.055, 0.055, &[(-0.02, -0.12), (0.35, -0.1), (0.7, -0.08), (0.7, 0.08), (0.15, 0.1), (-0.02, 0.05)]);
        c.matte(steel());
        c.slab(-0.03, 0.03, &[(0.38, -0.1), (0.48, -0.1), (0.45, -0.3), (0.37, -0.3)]);
        c.slab(-0.035, 0.035, &[(0.78, -0.06), (0.9, -0.06), (0.88, -0.2), (0.8, -0.2)]);
        c.rod(v(0.0, 0.0, 0.68), v(0.0, 0.0, 1.35), 0.045, 9);
        for k in 0..4 {
            c.matte(eu::orange()).turned(
                v(0.0, 0.0, 0.76 + k as f32 * 0.13),
                Vec3::Z,
                &[(0.0, 0.075), (0.07, 0.075)],
                11,
            );
        }
        // Three prongs round the muzzle.
        c.matte(pale);
        for k in 0..3 {
            let (s, w) = (k as f32 * TAU / 3.0).sin_cos();
            c.wire(&[v(s * 0.05, w * 0.05, 1.28), v(s * 0.11, w * 0.11, 1.4), v(s * 0.06, w * 0.06, 1.66)], 0.02, 5);
        }
        c.matte(light).lump(v(0.0, 0.0, 1.44), FLAT, v(0.09, 0.09, 0.12), 8);
        c.matte(dark).cuboid(v(0.0, 0.125, 0.4), v(0.05, 0.06, 0.24));
    });
    done(eu::finish())
}
