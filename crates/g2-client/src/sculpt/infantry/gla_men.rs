//! The GLA's people: loose shirts, sashes and head cloths, whatever they had to fight with.

use super::*;

fn boot() -> Vec3 {
    rgb(0.21, 0.14, 0.09)
}

fn leather() -> Vec3 {
    rgb(0.25, 0.155, 0.085)
}

fn legs(cloth: Vec3) -> Legs {
    Legs { cloth, boot: boot(), shin: Shin::Loose, sides: 12 }
}

/// A shirt worn over the trousers, its hem at a height and flaring by a share of its usual.
fn shirt(c: &mut Clay, tint: Vec3, trousers: Vec3, (hem, flare): (f32, f32), facing: Quat) {
    c.moving(on(Limb::Body));
    pelvis(c, trousers, 12);
    c.matte(tint);
    skirt(c, [(1.4, 0.0, 0.285, 0.21), (hem, 0.02, 0.395 * flare, 0.36 * flare)], (0.0, 0.12), (7.0, 0.06), (28, 4));
    c.set(Vec3::ZERO, facing, |c| {
        c.within(Affine3A::from_scale(v(1.02, 1.0, 1.05)), |c| ribs(c, tint, 16, 0.03));
        // Open at the neck.
        c.matte(tint * 0.75);
        strap(c, &[v(0.0, 1.62, 0.232), v(0.0, 1.8, 0.24), v(0.0, 1.95, 0.205)], Vec3::X, 0.055, 0.02);
    });
}

fn sash(c: &mut Clay) {
    c.team();
    let wound = [
        (1.29, 0.0, 0.3, 0.225),
        (1.31, 0.0, 0.317, 0.24),
        (1.355, 0.0, 0.312, 0.236),
        (1.365, 0.0, 0.32, 0.242),
        (1.42, 0.0, 0.306, 0.23),
        (1.44, 0.0, 0.285, 0.21),
    ];
    rounds(c, &wound, 16, 2.2, 0.012);
    c.lump(v(0.2, 1.36, 0.21), turn(0.6, 0.0, 0.4), v(0.12, 0.13, 0.08), 7);
    tail(c, &[v(0.21, 1.35, 0.23), v(0.25, 1.2, 0.27), v(0.25, 1.02, 0.27)], v(0.9, 0.0, -0.45), 0.13, 1.1);
    tail(c, &[v(0.17, 1.35, 0.24), v(0.17, 1.2, 0.285), v(0.15, 1.1, 0.29)], v(0.9, 0.0, -0.35), 0.11, 1.1);
}

/// A cloth wound round the head in the owner's colour, held by a dark cord, its end down the
/// back; `veiled`, it is drawn over nose and mouth as well.
fn head_cloth(c: &mut Clay, veiled: bool) {
    c.team();
    let crown = [
        (2.36, -0.005, 0.165, 0.19),
        (2.385, 0.0, 0.19, 0.216),
        (2.47, -0.005, 0.2, 0.225),
        (2.54, -0.01, 0.178, 0.205),
        (2.6, -0.02, 0.125, 0.148),
        (2.63, -0.02, 0.05, 0.06),
        (2.632, -0.02, 0.0, 0.0),
    ];
    rounds(c, &crown, 18, 2.1, 0.022);
    // It falls behind the ears on to the shoulders.
    c.sheet((16, 6), 0.024, |u, t| {
        let a = 1.15 + u * (TAU - 2.3);
        let out = 1.0 + 0.07 * t * (a * 6.0).sin();
        v(
            a.sin() * (0.185 + 0.1 * t * t) * out,
            2.42 - 0.42 * t - 0.1 * t * (a - PI).cos().max(0.0),
            -0.01 + a.cos() * (0.205 + 0.06 * t) * out,
        )
    });
    // Wound about the neck.
    let neck =
        [(2.0, 0.01, 0.225, 0.2), (2.045, 0.02, 0.24, 0.215), (2.1, 0.03, 0.205, 0.2), (2.15, 0.035, 0.165, 0.18)];
    rounds(c, &neck, 16, 2.1, 0.05);
    if veiled {
        rounds(
            c,
            &[
                (2.12, 0.04, 0.13, 0.16),
                (2.2, 0.06, 0.142, 0.178),
                (2.275, 0.06, 0.15, 0.178),
                (2.29, 0.05, 0.146, 0.165),
            ],
            16,
            2.2,
            0.02,
        );
    }
    c.set(v(0.06, 2.05, -0.2), FLAT, |c| {
        tail(
            c,
            &[v(0.0, 0.0, 0.0), v(0.01, -0.15, -0.09), v(0.03, -0.36, -0.1), v(0.02, -0.52, -0.12)],
            Vec3::X,
            0.22,
            0.9,
        );
    });
    c.matte(rgb(0.07, 0.06, 0.055));
    for (y, k) in [(2.445, 1.0f32), (2.478, 0.985)] {
        let ring: Vec<Vec3> = (0..=14)
            .map(|j| {
                let a = j as f32 / 14.0 * TAU;
                v(a.sin() * 0.208 * k, y - 0.02 * a.cos(), -0.005 + a.cos() * 0.233 * k)
            })
            .collect();
        c.wire(&ring, 0.016, 5);
    }
}

fn tone() -> Vec3 {
    skin(2)
}

fn dark_hair() -> Vec3 {
    rgb(0.075, 0.055, 0.045)
}

/// A shirt sleeve rolled up from a bare forearm.
fn rolled(cloth: Vec3) -> Sleeve {
    Sleeve { cloth, fore: tone(), hand: tone(), pad: None, sides: 11 }
}

/// The curved-magazine rifle half the world has.
pub(super) fn old_rifle(c: &mut Clay) {
    c.matte(wood() * 1.15);
    c.slab(-0.034, 0.034, &[(0.0, -0.17), (0.03, -0.18), (0.34, -0.055), (0.34, 0.02), (0.02, -0.02)]);
    c.slab(-0.042, 0.042, &[(0.76, -0.045), (1.06, -0.03), (1.06, 0.03), (0.76, 0.03)]);
    c.turned(v(0.0, 0.055, 0.8), Vec3::Z, &[(0.0, 0.026), (0.24, 0.024)], 7);
    c.slab(-0.025, 0.025, &[(0.42, -0.05), (0.49, -0.05), (0.45, -0.21), (0.38, -0.2)]);
    c.matte(steel());
    c.slab(-0.036, 0.036, &[(0.33, -0.055), (0.77, -0.055), (0.77, 0.035), (0.72, 0.065), (0.4, 0.065), (0.33, 0.03)]);
    c.slab(-0.026, 0.026, &[(0.58, -0.05), (0.68, -0.05), (0.72, -0.18), (0.8, -0.3), (0.72, -0.36), (0.63, -0.23)]);
    c.rod(v(0.0, 0.012, 1.0), v(0.0, 0.012, 1.42), 0.02, 7);
    c.turned(v(0.0, 0.012, 1.4), Vec3::Z, &[(0.0, 0.03), (0.09, 0.03), (0.09, 0.014)], 7);
    c.cuboid(v(0.0, 0.06, 1.34), v(0.014, 0.09, 0.03));
    c.cuboid(v(0.0, 0.085, 0.76), v(0.035, 0.03, 0.08));
    c.rod(v(-0.03, 0.02, 0.62), v(-0.09, 0.03, 0.62), 0.012, 5);
}

/// The rebel: a head cloth, crossed cartridge belts and a rifle with a curved magazine.
pub(in crate::sculpt) fn rebel(c: &mut Clay) -> Finish {
    let (tan, green) = (rgb(0.66, 0.56, 0.40), gla::green());
    stand(c, legs(green));
    shirt(c, tan, green, (0.94, 1.0), chest());
    sash(c);
    pouches(c, leather(), &[(-0.5, 0.14), (-1.3, 0.16), (1.6, 0.16)]);
    c.set(Vec3::ZERO, chest(), |c| {
        for s in [1.0, -1.0] {
            c.matte(leather());
            sling(c, s, 0.11, 0.028);
            cartridges(c, s, 15);
        }
        // A rolled blanket and a canteen behind.
        c.matte(rgb(0.45, 0.27, 0.17));
        c.turned(v(-0.27, 1.62, -0.33), v(1.0, 0.18, 0.0), &[(0.0, 0.03), (0.0, 0.1), (0.54, 0.1), (0.54, 0.03)], 11);
        c.matte(leather());
        for x in [-0.15, 0.13] {
            c.turned(v(x, 1.642 + x * 0.18, -0.33), v(1.0, 0.18, 0.0), &[(0.0, 0.108), (0.04, 0.108)], 11);
        }
        c.matte(gla::blue()).lump(v(0.2, 1.42, -0.29), FLAT, v(0.2, 0.24, 0.13), 10);
    });
    face(c, tone(), dark_hair(), true, 14);
    head_cloth(c, false);
    gun(c, rolled(tan), old_rifle);
    done(gla::finish())
}

/// A rocket grenade along `dir`: a thin tail, a fat double-coned head.
fn grenade(c: &mut Clay, at: Vec3, dir: Vec3, tint: Vec3) {
    let dir = dir.normalize();
    c.matte(tint * 0.6);
    c.turned(at, dir, &[(0.0, 0.03), (0.02, 0.045), (0.26, 0.04), (0.3, 0.05)], 7);
    c.matte(tint);
    let head = [(0.28, 0.05), (0.36, 0.095), (0.44, 0.108), (0.5, 0.1), (0.68, 0.035), (0.74, 0.03), (0.75, 0.0)];
    c.turned(at, dir, &head, 10);
}

/// The rocket man: a thin tube with a bulbous grenade in it, three more in a bag.
pub(in crate::sculpt) fn rpg(c: &mut Clay) -> Finish {
    let (blue, sand) = (rgb(0.33, 0.42, 0.45), gla::sand());
    stand(c, legs(sand));
    shirt(c, blue, sand, (0.9, 1.0), chest());
    sash(c);
    c.set(Vec3::ZERO, chest(), |c| {
        // A sheepskin waistcoat, open in front, its fleece showing at the edges.
        let hide = rgb(0.38, 0.25, 0.14);
        let vest = |c: &mut Clay, top: f32, hem: f32, out: f32, gap: f32| {
            c.sheet((26, 6), 0.03, |u, t| {
                let a = gap / 2.0 + u * (TAU - gap);
                let y = top + (hem - top) * t;
                let (w, d) = jacket(y);
                let r = out * (1.0 + 0.012 * (a * 9.0).sin());
                v(a.sin() * w * r, y, a.cos() * d * r)
            });
        };
        c.matte(hide);
        vest(c, 2.06, 1.3, 1.04, 0.75);
        c.matte(rgb(0.70, 0.63, 0.49));
        vest(c, 1.33, 1.26, 1.075, 0.7);
        c.both(|c| {
            c.wire(&[v(0.1, 1.3, 0.265), v(0.11, 1.6, 0.262), v(0.125, 1.85, 0.255), v(0.12, 2.03, 0.18)], 0.032, 6);
        });
        // The bag, three grenades heads up in it.
        c.matte(leather());
        sling(c, -1.0, 0.06, 0.03);
        c.matte(gla::sack() * 0.85);
        sack(c, v(0.0, 1.52, -0.4), 0.46, 0.5, 0.25);
        c.matte(gla::sack() * 0.6);
        c.turned(v(0.0, 1.72, -0.4), Vec3::Y, &[(0.0, 0.2), (0.02, 0.225), (0.06, 0.225), (0.07, 0.2)], 12);
        for (x, z, lean, k) in [(-0.13, -0.42, -0.16, 1.0), (0.01, -0.36, 0.02, 0.85), (0.14, -0.43, 0.2, 1.1)] {
            grenade(c, v(x, 1.55, z), v(lean, 1.0, -0.12), gla::green() * k);
        }
    });
    face(c, tone(), dark_hair(), false, 14);
    head_cloth(c, true);
    launcher(c, rolled(blue), |c| {
        c.matte(gla::green() * 0.62);
        c.turned(
            v(0.0, -0.02, -0.9),
            Vec3::Z,
            &[
                (0.03, 0.09),
                (0.0, 0.14),
                (0.0, 0.165),
                (0.03, 0.165),
                (0.2, 0.075),
                (0.55, 0.068),
                (0.62, 0.09),
                (1.05, 0.09),
                (1.12, 0.068),
                (1.68, 0.068),
                (1.7, 0.08),
                (1.76, 0.08),
            ],
            13,
        );
        c.matte(wood() * 1.15);
        c.turned(v(0.0, -0.02, -0.2), Vec3::Z, &[(0.0, 0.092), (0.03, 0.112), (0.42, 0.112), (0.45, 0.092)], 12);
        c.matte(steel());
        for z in [-0.12, 0.0, 0.12] {
            c.turned(v(0.0, -0.02, z), Vec3::Z, &[(0.0, 0.116), (0.02, 0.116)], 12);
        }
        c.slab(-0.022, 0.022, &[(0.36, -0.07), (0.44, -0.07), (0.41, -0.3), (0.34, -0.3)]);
        c.slab(-0.022, 0.022, &[(0.6, -0.07), (0.67, -0.07), (0.66, -0.24), (0.61, -0.24)]);
        c.cuboid(v(0.07, 0.1, 0.4), v(0.05, 0.1, 0.14));
        c.turned(v(0.075, 0.17, 0.3), Vec3::Z, &[(0.0, 0.03), (0.24, 0.036)], 8);
        c.cuboid(v(0.0, 0.08, 0.76), v(0.015, 0.09, 0.02));
        // Rag round the tube, its end loose.
        c.matte(rgb(0.55, 0.30, 0.18)).turned(v(0.0, -0.02, 0.5), v(0.06, 0.0, 1.0), &[(0.0, 0.08), (0.09, 0.08)], 9);
        tail(c, &[v(0.05, -0.05, 0.54), v(0.09, -0.16, 0.55), v(0.09, -0.3, 0.52)], Vec3::Z, 0.06, 0.8);
        c.within(Affine3A::from_scale_rotation_translation(v(1.35, 1.35, 1.2), FLAT, v(0.0, -0.02, 0.58)), |c| {
            grenade(c, Vec3::ZERO, Vec3::Z, gla::rust() * 1.1);
        });
    });
    done(gla::finish())
}

/// The worker: rolled sleeves, a basket of tools and a shovel, or a box in both arms.
pub(in crate::sculpt) fn worker(c: &mut Clay) -> Finish {
    let (cream, rust) = (rgb(0.68, 0.61, 0.47), gla::rust());
    let facing = turn(0.1, 0.0, 0.0);
    stand(c, legs(rust));
    shirt(c, cream, rust, (1.06, 0.95), facing);
    // A leather apron with a pocket.
    let hide = rgb(0.33, 0.22, 0.13);
    c.matte(hide);
    c.sheet((8, 8), 0.025, |u, t| {
        let (y, a) = (1.86 - 1.08 * t, (u - 0.5) * (1.0 + 1.1 * (t * 2.2).min(1.0)));
        let out = if y > 1.36 { 0.255 } else { 0.27 + (1.36 - y).min(0.32) * 0.42 + 0.015 * (a * 6.0).sin() };
        v(a.sin() * out * 1.25, y, a.cos() * out)
    });
    c.matte(hide * 0.75).cuboid(v(0.02, 1.58, 0.275), v(0.22, 0.17, 0.03));
    c.matte(steel()).cuboid(v(0.06, 1.69, 0.28), v(0.03, 0.13, 0.02));
    c.matte(wood()).cuboid(v(-0.02, 1.7, 0.28), v(0.025, 0.15, 0.025));
    sash(c);
    c.set(Vec3::ZERO, facing, |c| {
        // The basket: a coarse weave of staves and hoops, on two ropes.
        let straw = rgb(0.55, 0.41, 0.22);
        let at = v(0.0, 1.3, -0.47);
        c.matte(rgb(0.16, 0.12, 0.08)).turned(at + Vec3::Y * 0.595, Vec3::Y, &[(0.0, 0.25), (0.012, 0.25)], 12);
        for k in 0..8 {
            let (y, r) = (k as f32 * 0.075, 0.185 + k as f32 * 0.013);
            c.matte(straw * if k % 2 == 0 { 1.0 } else { 0.78 });
            c.turned(at + Vec3::Y * y, Vec3::Y, &[(0.0, r), (0.02, r + 0.016), (0.055, r + 0.018), (0.075, r)], 13);
        }
        c.matte(straw * 0.8);
        let rim: Vec<Vec3> = (0..=12)
            .map(|k| at + v((k as f32 * TAU / 12.0).sin() * 0.29, 0.6, (k as f32 * TAU / 12.0).cos() * 0.29))
            .collect();
        c.wire(&rim, 0.026, 5);
        c.matte(rgb(0.48, 0.38, 0.22));
        c.both(|c| {
            c.wire(
                &[
                    v(0.17, 1.88, -0.24),
                    v(0.18, 2.05, -0.1),
                    v(0.19, 2.08, 0.04),
                    v(0.2, 1.93, 0.2),
                    v(0.27, 1.62, 0.17),
                    v(0.25, 1.45, -0.2),
                ],
                0.022,
                5,
            )
        });
        // A hammer, a saw, a level's worth of planks, a pipe.
        c.matte(wood()).rod(v(-0.12, 1.6, -0.45), v(-0.2, 2.24, -0.52), 0.024, 6);
        c.matte(steel()).set(v(-0.2, 2.24, -0.52), turn(0.4, 0.1, 0.1), |c| {
            c.cuboid(v(0.0, 0.02, 0.02), v(0.075, 0.08, 0.22));
        });
        c.matte(rgb(0.62, 0.47, 0.28));
        c.set(v(0.1, 1.95, -0.52), turn(0.2, 0.0, -0.12), |c| c.cuboid(Vec3::ZERO, v(0.11, 0.9, 0.035)));
        c.set(v(0.16, 1.88, -0.42), turn(0.5, 0.0, -0.2), |c| c.cuboid(Vec3::ZERO, v(0.09, 0.8, 0.035)));
        c.matte(rgb(0.45, 0.47, 0.47));
        c.set(v(0.0, 2.02, -0.38), turn(0.3, 0.1, 0.1), |c| {
            c.slab(-0.006, 0.006, &[(-0.07, -0.25), (0.05, -0.25), (0.09, 0.12), (-0.1, 0.12)]);
        });
        c.matte(wood()).set(v(0.03, 2.17, -0.36), turn(0.3, 0.1, 0.1), |c| c.cuboid(Vec3::ZERO, v(0.035, 0.1, 0.2)));
    });
    face(c, tone(), dark_hair(), false, 14);
    c.matte(dark_hair()).lump(v(0.0, 2.235, 0.205), FLAT, v(0.13, 0.035, 0.05), 7);
    head_cloth(c, false);
    c.moving(on(Limb::Arms(SHOULDER)));
    let (right, left) = (v(-0.3, 1.72, 0.44), v(0.3, 1.86, 0.62));
    reach(c, facing, rolled(cream), right, left);
    let dir = (left - right).normalize();
    let (butt, neck) = (right - dir * 0.42, left + dir * 0.36);
    c.matte(wood() * 1.25).rod(butt, neck, 0.03, 8);
    c.wire(&[butt - v(0.0, 0.07, 0.0), butt + v(0.0, 0.07, 0.0)], 0.03, 6);
    c.set(neck, Quat::from_rotation_arc(Vec3::X, dir), |c| {
        let blade = rgb(0.40, 0.39, 0.37);
        c.matte(blade * 0.7).turned(v(-0.1, 0.0, 0.0), Vec3::X, &[(0.0, 0.036), (0.16, 0.042), (0.2, 0.02)], 8);
        c.matte(blade);
        c.sheet((6, 5), 0.018, |u, t| {
            let (x, z) = (0.06 + 0.44 * t, (u - 0.5) * 2.0);
            let half = if t > 0.6 { 0.16 * (1.0 - ((t - 0.6) / 0.4).powi(2) * 0.85) } else { 0.16 };
            v(x, 0.05 * z * z + 0.02 * t, z * half)
        });
    });
    // The same arms round a box, when he has one instead of the shovel.
    c.moving(on(Limb::Hold(SHOULDER)));
    let (middle, half) = (v(0.0, 1.6, 0.62), 0.4);
    let side = |s: f32| middle + v(s * (half + 0.03), -0.12, -0.06);
    reach(c, facing, rolled(cream), side(-1.0), side(1.0));
    c.moving(on(Limb::Parcel(SHOULDER)));
    let pine = rgb(0.52, 0.39, 0.23);
    c.bevel = 0.02;
    c.matte(pine).cuboid(middle, v(half * 2.0 - 0.06, 0.5, 0.56));
    c.matte(pine * 0.6);
    for x in [-half + 0.06, half - 0.06] {
        c.cuboid(middle + Vec3::X * x, v(0.1, 0.54, 0.6));
    }
    c.matte(rgb(0.33, 0.35, 0.21)).cuboid(middle, v(0.2, 0.515, 0.575));
    done(gla::finish())
}

/// The terrorist: a heavy coat over a belt of sticks, wires, and a switch held up.
pub(in crate::sculpt) fn terrorist(c: &mut Clay) -> Finish {
    let (drab, grey) = (rgb(0.44, 0.37, 0.27), rgb(0.55, 0.50, 0.42));
    let facing = turn(-0.1, 0.0, 0.0);
    stand(c, legs(gla::rust() * 0.75));
    shirt(c, grey, gla::rust() * 0.75, (1.05, 0.86), facing);
    c.set(Vec3::ZERO, facing, |c| {
        // Six sticks in a webbing belt, wired to a clock.
        c.matte(black());
        rounds(c, &[(1.47, 0.0, 0.31, 0.24), (1.53, 0.0, 0.315, 0.245)], 16, 2.3, 0.0);
        rounds(c, &[(1.66, 0.0, 0.335, 0.255), (1.71, 0.0, 0.34, 0.255)], 16, 2.3, 0.0);
        for k in 0..6 {
            let a = (k as f32 - 2.5) * 0.36;
            let p = v(a.sin() * 0.36, 1.42, a.cos() * 0.275);
            c.matte(rgb(0.66, 0.13, 0.08)).rod(p, p + Vec3::Y * 0.34, 0.048, 9);
            c.matte(rgb(0.80, 0.72, 0.55)).turned(p + Vec3::Y * 0.33, Vec3::Y, &[(0.0, 0.049), (0.025, 0.03)], 9);
            c.matte(black()).cuboid(p + v(0.0, 0.19, 0.0) + v(a.sin(), 0.0, a.cos()) * 0.035, v(0.1, 0.045, 0.045));
        }
        c.matte(steel()).cuboid(v(0.0, 1.6, 0.35), v(0.18, 0.13, 0.05));
        c.glow().cuboid(v(0.0, 1.61, 0.378), v(0.13, 0.06, 0.012));
        c.matte(rgb(0.15, 0.35, 0.6)).wire(&[v(0.08, 1.64, 0.35), v(0.13, 1.8, 0.33), v(0.24, 1.76, 0.25)], 0.013, 5);
        c.matte(rgb(0.7, 0.55, 0.1)).wire(
            &[v(-0.08, 1.64, 0.35), v(-0.11, 1.83, 0.33), v(-0.22, 1.78, 0.26)],
            0.013,
            5,
        );
        c.matte(rgb(0.6, 0.1, 0.07)).wire(&[v(-0.04, 1.66, 0.36), v(-0.16, 1.9, 0.27), v(-0.33, 1.96, 0.12)], 0.014, 5);
        // The coat hangs open over it, its collar turned up.
        c.matte(drab);
        c.sheet((26, 9), 0.035, |u, t| {
            let gap = 1.75 - 0.5 * (1.0 - t).powi(2);
            let a = gap / 2.0 + u * (TAU - gap);
            let y = 2.05 - 1.4 * t;
            let (w, d) = if y > 1.88 {
                jacket(y)
            } else {
                (0.4 - 0.02 * (1.88 - y) + 0.08 * (1.4 - y).max(0.0), 0.255 + 0.1 * (1.88 - y))
            };
            let r = 1.0 + 0.055 * (t - 0.3).max(0.0) * (a * 6.0).sin();
            v(a.sin() * w * r, y, a.cos() * d * r)
        });
        c.both(|c| c.set(v(0.36, 1.36, 0.16), turn(1.1, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.17, 0.05, 0.03))));
    });
    sash(c);
    face(c, tone(), dark_hair(), true, 14);
    head_cloth(c, false);
    // With no gun to lower, the arms stay as they are.
    c.moving(on(Limb::Body));
    let hand = v(-0.42, 2.12, 0.6);
    arm(c, -1.0, shoulder(facing, -1.0), hand, FLAT, sleeve(drab, tone()));
    arm(c, 1.0, shoulder(facing, 1.0), v(0.3, 1.66, 0.46), turn(0.0, 0.0, 1.0), sleeve(drab, tone()));
    c.matte(black()).turned(hand - Vec3::Y * 0.1, Vec3::Y, &[(0.0, 0.035), (0.2, 0.038), (0.22, 0.028)], 8);
    c.matte(rgb(0.85, 0.12, 0.06)).turned(hand + Vec3::Y * 0.12, Vec3::Y, &[(0.0, 0.024), (0.035, 0.022)], 8);
    c.matte(black()).wire(
        &[hand - Vec3::Y * 0.1, v(-0.45, 1.85, 0.52), v(-0.52, 1.7, 0.3), v(-0.42, 1.72, 0.1)],
        0.013,
        5,
    );
    done(gla::finish())
}

/// The hijacker: a mechanic's jacket and cap, a crowbar, a bag of number plates.
pub(in crate::sculpt) fn hijacker(c: &mut Clay) -> Finish {
    let (hide, denim) = (rgb(0.27, 0.18, 0.12), rgb(0.25, 0.33, 0.42));
    let facing = turn(0.08, 0.0, 0.0);
    stand(c, legs(denim));
    hips(c, denim, leather());
    // Keys on his belt, a rag in the pocket.
    c.matte(brass());
    for k in 0..4 {
        c.set(
            v(-0.2 - k as f32 * 0.022, 1.21, 0.215 - k as f32 * 0.015),
            turn(-0.7, 0.0, 0.25 * k as f32 - 0.35),
            |c| {
                c.cuboid(Vec3::ZERO, v(0.02, 0.13, 0.01));
            },
        );
    }
    c.set(Vec3::ZERO, facing, |c| {
        c.matte(gla::sack() * 1.1);
        ribs(c, gla::sack() * 1.1, 14, 0.02);
        // The jacket, open, waisted, with a collar.
        c.matte(hide);
        c.sheet((26, 7), 0.035, |u, t| {
            let gap = 0.75;
            let a = gap / 2.0 + u * (TAU - gap);
            let y = 2.05 - 0.72 * t;
            let (w, d) = jacket(y);
            let r = 1.0 + 0.03 * t * (a * 8.0).sin();
            v(a.sin() * w * r, y, a.cos() * d * r)
        });
        c.matte(hide * 0.65);
        rounds(
            c,
            &[(1.3, 0.0, 0.325, 0.243), (1.32, 0.0, 0.342, 0.262), (1.385, 0.0, 0.338, 0.258), (1.4, 0.0, 0.32, 0.24)],
            18,
            2.2,
            0.0,
        );
        c.sheet((12, 2), 0.03, |u, t| {
            let a = 0.5 + u * (TAU - 1.0);
            v(a.sin() * (0.19 + 0.07 * t), 2.06 - 0.07 * t, a.cos() * (0.17 + 0.07 * t))
        });
        c.both(|c| c.wire(&[v(0.1, 1.38, 0.265), v(0.12, 1.7, 0.255), v(0.12, 1.95, 0.225)], 0.016, 5));
        // The bag of plates on his back, slung across.
        c.matte(leather());
        sling(c, -1.0, 0.065, 0.03);
        c.matte(gla::rust() * 1.1);
        sack(c, v(0.12, 1.45, -0.37), 0.46, 0.38, 0.22);
        c.matte(gla::rust() * 0.75).cuboid(v(0.12, 1.56, -0.4), v(0.44, 0.12, 0.2));
        for (k, (x, lean, tint)) in [
            (0.0, 0.25, rgb(0.85, 0.84, 0.78)),
            (0.14, -0.1, rgb(0.82, 0.66, 0.16)),
            (0.25, -0.35, rgb(0.75, 0.76, 0.74)),
        ]
        .into_iter()
        .enumerate()
        {
            c.set(v(x, 1.7, -0.33 - k as f32 * 0.045), turn(0.1, 0.1, lean), |c| {
                c.matte(tint).cuboid(Vec3::ZERO, v(0.13, 0.36, 0.014));
                c.matte(black());
                for y in [-0.02, 0.05, 0.12] {
                    c.cuboid(v(0.0, y, -0.009), v(0.07, 0.035, 0.004));
                }
            });
        }
    });
    face(c, tone(), dark_hair(), false, 14);
    hair(c, dark_hair(), 14);
    // The owner's scarf over his mouth, knotted behind; a woollen cap, goggles pushed up on it.
    c.team();
    rounds(
        c,
        &[
            (2.02, 0.01, 0.22, 0.2),
            (2.06, 0.02, 0.235, 0.215),
            (2.12, 0.04, 0.17, 0.19),
            (2.2, 0.06, 0.142, 0.178),
            (2.275, 0.058, 0.149, 0.174),
            (2.29, 0.05, 0.144, 0.16),
        ],
        16,
        2.2,
        0.03,
    );
    c.sheet((8, 5), 0.02, |u, t| {
        let x = (u - 0.5) * 0.44 * (1.0 - t);
        v(x, 2.08 - 0.34 * t, 0.25 + 0.035 * (t * 3.0).sin() - x * x * 1.2)
    });
    tail(c, &[v(0.03, 2.1, -0.18), v(0.06, 1.98, -0.29), v(0.08, 1.8, -0.32)], Vec3::X, 0.13, 0.9);
    c.matte(gla::primer());
    rounds(
        c,
        &[
            (2.39, 0.0, 0.17, 0.195),
            (2.4, 0.0, 0.187, 0.212),
            (2.455, 0.0, 0.187, 0.212),
            (2.465, 0.0, 0.172, 0.197),
            (2.55, -0.01, 0.15, 0.175),
            (2.62, -0.02, 0.08, 0.1),
            (2.635, -0.02, 0.0, 0.0),
        ],
        18,
        2.1,
        0.015,
    );
    c.matte(black());
    rounds(c, &[(2.475, 0.0, 0.18, 0.205), (2.51, 0.0, 0.174, 0.198)], 16, 2.1, 0.0);
    c.both(|c| {
        c.matte(brass() * 0.8).turned(
            v(0.072, 2.49, 0.165),
            v(0.12, 0.25, 1.0),
            &[(0.0, 0.06), (0.055, 0.06), (0.065, 0.045)],
            11,
        );
        c.matte(rgb(0.12, 0.28, 0.30)).turned(
            v(0.079, 2.505, 0.225),
            v(0.12, 0.25, 1.0),
            &[(0.0, 0.046), (0.01, 0.02)],
            9,
        );
    });

    c.moving(on(Limb::Arms(SHOULDER)));
    let (right, left) = (v(-0.34, 1.7, 0.48), v(0.2, 1.74, 0.54));
    reach(c, facing, Sleeve { cloth: hide, fore: hide, ..sleeve(hide, rgb(0.42, 0.35, 0.25)) }, right, left);
    c.matte(rgb(0.52, 0.13, 0.08));
    let dir = (left - right).normalize();
    let end = left + dir * 0.36;
    c.wire(
        &[
            right - dir * 0.24 - v(0.0, 0.05, 0.0),
            right - dir * 0.18,
            end,
            end + v(0.09, 0.03, 0.02),
            end + v(0.13, 0.12, 0.0),
            end + v(0.07, 0.19, -0.02),
        ],
        0.028,
        7,
    );
    c.matte(steel()).cuboid(end + v(0.05, 0.2, -0.025), v(0.09, 0.035, 0.05));
    done(gla::finish())
}

/// The GLA Saboteur: workman's overalls and a hard hat to pass for one, a tool box in hand and a
/// coil of cable over the shoulder.
pub(in crate::sculpt) fn gla_saboteur(c: &mut Clay) -> Finish {
    let (blue, check) = (rgb(0.24, 0.33, 0.46), rgb(0.62, 0.53, 0.38));
    let facing = turn(-0.15, 0.0, 0.0);
    stand(c, Legs { shin: Shin::Loose, ..legs(blue) });
    // Turn-ups, and a rule in the leg pocket.
    c.moving(on(Limb::RightLeg));
    c.matte(blue * 0.75).cuboid(v(-0.33, 1.0, 0.0), v(0.04, 0.24, 0.13));
    c.matte(rgb(0.8, 0.65, 0.2)).cuboid(v(-0.335, 1.12, 0.02), v(0.03, 0.14, 0.035));
    c.moving(on(Limb::Body));
    pelvis(c, blue, 14);
    c.set(Vec3::ZERO, facing, |c| {
        ribs(c, check, 16, 0.02);
        // Bib, waist and braces; a pocket with pencils in it.
        c.matte(blue);
        rounds(c, &[(1.36, 0.0, 0.29, 0.21), (1.45, 0.0, 0.295, 0.215), (1.52, 0.0, 0.302, 0.218)], 16, 2.4, 0.01);
        c.sheet((8, 4), 0.03, |u, t| {
            let a = (u - 0.5) * (1.1 + 0.6 * t);
            v(a.sin() * 0.31, 1.88 - 0.4 * t, a.cos() * 0.246 + 0.002)
        });
        c.matte(blue * 0.72);
        c.both(|c| {
            let over = [
                v(0.135, 1.86, 0.235),
                v(0.17, 2.0, 0.17),
                v(0.18, 2.075, 0.02),
                v(0.15, 1.98, -0.16),
                v(0.07, 1.72, -0.225),
                v(0.02, 1.52, -0.225),
            ];
            strap(c, &over, Vec3::X, 0.07, 0.025);
        });
        c.cuboid(v(0.0, 1.71, 0.262), v(0.2, 0.14, 0.03));
        c.matte(brass());
        c.both(|c| c.turned(v(0.135, 1.85, 0.25), Vec3::Z, &[(0.0, 0.028), (0.015, 0.022)], 8));
        c.matte(rgb(0.8, 0.65, 0.2)).cuboid(v(0.05, 1.8, 0.265), v(0.02, 0.1, 0.02));
        c.matte(rgb(0.7, 0.15, 0.1)).cuboid(v(0.015, 1.795, 0.265), v(0.02, 0.09, 0.02));
        // Cable, coiled over his left shoulder; its loose end.
        for k in 0..4 {
            let o = k as f32;
            c.matte(black() * (1.0 + 0.8 * (k % 2) as f32));
            let ring: Vec<Vec3> = (0..=14)
                .map(|i| {
                    let a = i as f32 * TAU / 14.0;
                    let (x, y) = (a.cos() * (0.42 - o * 0.018), a.sin() * (0.38 - o * 0.014));
                    v(0.02 + x * 0.78 + y * 0.35, 1.7 + y - x * 0.32, 0.255 * (a - 0.7).cos() + 0.02 * o)
                })
                .collect();
            c.wire(&ring, 0.026, 6);
        }
        // A small pack of fuses he'd rather nobody opened.
        c.bevel = 0.03;
        c.matte(rgb(0.33, 0.30, 0.22)).cuboid(v(0.0, 1.66, -0.33), v(0.36, 0.38, 0.17));
        c.team().cuboid(v(0.0, 1.85, -0.335), v(0.37, 0.05, 0.18));
        c.matte(leather()).cuboid(v(0.0, 1.68, -0.42), v(0.05, 0.3, 0.02));
    });
    c.matte(leather());
    rounds(c, &[(1.3, 0.0, 0.3, 0.222), (1.37, 0.0, 0.297, 0.219)], 16, 2.3, 0.0);
    c.matte(steel());
    c.set(v(0.24, 1.2, 0.2), turn(0.6, 0.0, 0.1), |c| {
        c.cuboid(v(0.0, 0.0, 0.0), v(0.03, 0.22, 0.02));
        c.turned(v(0.0, 0.1, -0.012), Vec3::Z, &[(0.0, 0.035), (0.024, 0.035)], 8);
    });
    face(c, tone(), dark_hair(), false, 14);
    c.matte(dark_hair()).lump(v(0.0, 2.235, 0.205), FLAT, v(0.15, 0.04, 0.05), 7);
    hair(c, dark_hair(), 14);
    c.team();
    rounds(
        c,
        &[(2.0, 0.01, 0.23, 0.2), (2.045, 0.02, 0.24, 0.215), (2.11, 0.025, 0.175, 0.17), (2.15, 0.03, 0.13, 0.14)],
        16,
        2.1,
        0.05,
    );
    // The hat: a shell with three ribs and a peak.
    c.set(v(0.0, 2.4, 0.0), turn(0.0, -0.04, 0.0), |c| {
        let yellow = rgb(0.80, 0.57, 0.10);
        c.matte(yellow);
        let hat = [
            (0.0, 0.01, 0.205, 0.23),
            (0.03, 0.01, 0.2, 0.226),
            (0.12, 0.0, 0.186, 0.21),
            (0.2, -0.005, 0.135, 0.158),
            (0.235, -0.01, 0.07, 0.085),
            (0.242, -0.01, 0.0, 0.0),
        ];
        rounds(c, &hat, 20, 2.1, 0.0);
        c.skin(
            &[
                (v(0.0, -0.012, 0.03), Vec3::X * 0.225, Vec3::Z * 0.28),
                (v(0.0, 0.01, 0.03), Vec3::X * 0.225, Vec3::Z * 0.28),
            ],
            20,
            2.1,
            |_, _| 1.0,
        );
        for x in [-0.07, 0.0, 0.07] {
            let k = 1.0 - x * x * 9.0;
            let rib = [
                v(x, 0.05, 0.225),
                v(x, 0.13 * k, 0.208),
                v(x, 0.21 * k, 0.15),
                v(x, 0.245 * k, 0.05),
                v(x, 0.245 * k, -0.06),
                v(x, 0.2 * k, -0.165),
                v(x, 0.05, -0.215),
            ];
            strap(c, &rib, Vec3::X, 0.034, 0.025);
        }
        // A lamp in front.
        c.matte(black()).turned(v(0.0, 0.1, 0.2), v(0.0, 0.2, 1.0), &[(0.0, 0.05), (0.06, 0.055)], 9);
        c.matte(rgb(0.85, 0.83, 0.7)).turned(v(0.0, 0.112, 0.258), v(0.0, 0.2, 1.0), &[(0.0, 0.045), (0.01, 0.02)], 9);
    });

    // With no gun to lower, the arms stay as they are.
    c.moving(on(Limb::Body));
    let (box_at, pliers) = (v(-0.5, 1.34, 0.28), v(0.32, 1.64, 0.5));
    arm(c, -1.0, shoulder(facing, -1.0), box_at, turn(0.0, 0.0, 1.3), rolled(check));
    arm(c, 1.0, shoulder(facing, 1.0), pliers, turn(0.0, 0.0, 0.6), rolled(check));
    c.set(box_at + v(-0.01, -0.27, 0.0), FLAT, |c| {
        c.bevel = 0.02;
        let red = rgb(0.58, 0.13, 0.08);
        c.matte(red).tapered(-0.13, [-0.12, 0.12, -0.29, 0.29], 0.07, [-0.12, 0.12, -0.29, 0.29]);
        c.matte(red * 1.2).tapered(0.075, [-0.125, 0.125, -0.295, 0.295], 0.14, [-0.06, 0.06, -0.27, 0.27]);
        c.matte(steel());
        for z in [-0.17, 0.17] {
            c.cuboid(v(-0.125, 0.06, z), v(0.02, 0.09, 0.05));
            c.cuboid(v(0.125, 0.06, z), v(0.02, 0.09, 0.05));
        }
        c.wire(&[v(0.0, 0.13, -0.16), v(0.0, 0.26, -0.13), v(0.0, 0.26, 0.13), v(0.0, 0.13, 0.16)], 0.02, 6);
    });
    c.set(pliers, turn(-0.3, 0.5, 0.0), |c| {
        c.matte(rgb(0.7, 0.15, 0.1));
        c.both(|c| c.wire(&[v(0.045, 0.0, -0.13), v(0.035, 0.0, 0.02), v(0.0, 0.0, 0.16)], 0.018, 6));
        c.matte(steel());
        c.both(|c| {
            c.slab(
                0.004,
                0.034,
                &[(0.14, -0.03), (0.2, -0.035), (0.3, -0.012), (0.3, 0.012), (0.2, 0.035), (0.14, 0.03)],
            )
        });
    });
    done(gla::finish())
}

/// The GLA Agent: a long desert coat and head cloth and the longest rifle of all, wrapped in rag.
pub(in crate::sculpt) fn gla_agent(c: &mut Clay) -> Finish {
    let (sand, under) = (rgb(0.55, 0.47, 0.34), rgb(0.36, 0.22, 0.14));
    stand(c, Legs { shin: Shin::Wraps(rgb(0.55, 0.48, 0.36)), ..legs(under) });
    shirt(c, under * 1.4, under, (1.2, 0.8), chest());
    // The coat, down to his boots behind, caught at the waist by the sash.
    c.matte(sand);
    skirt(c, [(1.42, 0.0, 0.3, 0.224), (0.42, -0.07, 0.52, 0.5)], (0.0, 1.35), (6.0, 0.1), (32, 8));
    c.matte(sand * 0.7);
    skirt(c, [(0.5, -0.064, 0.504, 0.48), (0.4, -0.072, 0.526, 0.506)], (0.0, 1.37), (6.0, 0.1), (32, 1));
    c.set(Vec3::ZERO, chest(), |c| {
        c.matte(sand);
        c.sheet((26, 7), 0.035, |u, t| {
            let gap = 0.55 + 0.3 * t;
            let a = gap / 2.0 + u * (TAU - gap);
            let y = 2.05 - 0.68 * t;
            let (w, d) = jacket(y);
            v(a.sin() * w, y, a.cos() * d) * (v(1.0, 0.0, 1.0) * (1.0 + 0.02 * (a * 7.0).sin()) + Vec3::Y)
        });
        // A short cape over the shoulders.
        c.matte(sand * 0.85);
        skirt(c, [(2.1, 0.0, 0.17, 0.15), (1.66, -0.02, 0.46, 0.33)], (0.0, 0.9), (7.0, 0.06), (28, 5));
        c.matte(leather());
        sling(c, -1.0, 0.11, 0.03);
        cartridges(c, -1.0, 11);
        // A bedroll low on the back, a small skin of water.
        c.matte(gla::green());
        c.turned(v(-0.32, 1.45, -0.4), Vec3::X, &[(0.0, 0.03), (0.0, 0.11), (0.64, 0.11), (0.64, 0.03)], 12);
        c.matte(leather());
        for x in [-0.2, 0.16] {
            c.turned(v(x, 1.45, -0.4), Vec3::X, &[(0.0, 0.118), (0.045, 0.118)], 12);
        }
    });
    sash(c);
    // A curved dagger in the sash.
    c.set(v(-0.08, 1.38, 0.25), turn(0.0, 0.0, 0.6), |c| {
        c.matte(wood()).rod(v(0.0, 0.02, 0.0), v(0.0, 0.14, 0.0), 0.024, 7);
        c.matte(brass()).cuboid(v(0.0, 0.02, 0.0), v(0.08, 0.025, 0.04));
        c.wire(&[v(0.0, 0.0, 0.0), v(0.0, -0.13, 0.0), v(0.05, -0.22, 0.0)], 0.026, 6);
    });
    face(c, tone(), dark_hair(), true, 14);
    c.matte(black());
    c.both(|c| c.lump(v(0.062, 2.325, 0.2), FLAT, v(0.1, 0.06, 0.03), 9));
    c.cuboid(v(0.0, 2.34, 0.21), v(0.05, 0.012, 0.012));
    head_cloth(c, false);
    gun(c, Sleeve { sides: 11, ..sleeve(sand, tone()) }, |c| {
        c.matte(wood());
        c.slab(
            -0.036,
            0.036,
            &[
                (-0.05, -0.18),
                (0.0, -0.19),
                (0.16, -0.11),
                (0.34, -0.06),
                (0.34, 0.02),
                (0.18, -0.03),
                (0.0, 0.0),
                (-0.05, -0.01),
            ],
        );
        c.slab(-0.04, 0.04, &[(0.68, -0.05), (1.2, -0.03), (1.2, 0.03), (0.68, 0.035)]);
        c.matte(steel());
        c.slab(-0.034, 0.034, &[(0.32, -0.06), (0.7, -0.06), (0.7, 0.06), (0.32, 0.05)]);
        c.slab(-0.025, 0.025, &[(0.4, -0.05), (0.48, -0.05), (0.44, -0.21), (0.37, -0.2)]);
        c.slab(-0.025, 0.025, &[(0.57, -0.05), (0.69, -0.05), (0.69, -0.2), (0.58, -0.21)]);
        let barrel = [
            (0.0, 0.03),
            (0.8, 0.023),
            (0.81, 0.042),
            (0.86, 0.05),
            (0.92, 0.03),
            (0.94, 0.05),
            (1.02, 0.045),
            (1.02, 0.02),
        ];
        c.turned(v(0.0, 0.02, 1.15), Vec3::Z, &barrel, 9);
        for z in [0.42, 0.64] {
            c.cuboid(v(0.0, 0.1, z), v(0.04, 0.08, 0.04));
        }
        let glass = [(0.0, 0.045), (0.1, 0.034), (0.36, 0.034), (0.46, 0.052), (0.58, 0.052), (0.58, 0.04)];
        c.turned(v(0.0, 0.16, 0.22), Vec3::Z, &glass, 11);
        c.matte(rgb(0.10, 0.25, 0.32)).turned(v(0.0, 0.16, 0.785), Vec3::Z, &[(0.0, 0.042), (0.012, 0.02)], 8);
        // Rag wound along it against the glint, an end flying.
        for (k, z) in [0.74, 0.86, 0.98, 1.3, 1.4, 1.5, 1.72].into_iter().enumerate() {
            let r = if k < 3 { 0.065 } else { 0.042 };
            c.matte(gla::sack() * (0.8 + 0.12 * (k % 3) as f32));
            c.turned(v(0.0, if k < 3 { 0.0 } else { 0.02 }, z), v(0.16, 0.0, 1.0), &[(0.0, r), (0.09, r)], 8);
        }
        tail(
            c,
            &[v(0.02, 0.0, 1.45), v(0.07, -0.13, 1.44), v(0.06, -0.28, 1.4), v(0.1, -0.4, 1.38)],
            Vec3::Z,
            0.09,
            0.7,
        );
    });
    done(gla::finish())
}

/// The angry mob: a knot of townspeople with whatever they had, one with a banner.
pub(in crate::sculpt) fn mob(c: &mut Clay) -> Finish {
    // Where each stands, the way he faces, his shirt, his trousers.
    let men = [
        (v(0.1, 0.0, 1.75), 0.0, rgb(0.68, 0.55, 0.36), gla::rust() * 0.8),
        (v(-1.5, 0.0, 0.75), 0.25, rgb(0.34, 0.47, 0.52), gla::sack() * 0.7),
        (v(1.55, 0.0, 0.6), -0.2, rgb(0.56, 0.24, 0.16), gla::green() * 0.8),
        (v(-0.75, 0.0, -0.6), 0.1, rgb(0.72, 0.68, 0.58), gla::rust() * 0.8),
        (v(0.85, 0.0, -0.95), -0.15, rgb(0.37, 0.44, 0.31), gla::sack() * 0.7),
        (v(-1.6, 0.0, -1.5), -0.35, rgb(0.42, 0.31, 0.42), gla::green() * 0.8),
    ];
    for (k, (feet, yaw, cloth, trousers)) in men.into_iter().enumerate() {
        let on = |limb: Limb| Motion::Soldier { k: k as u8, feet, hip: HIP, limb };
        let facing = turn(if k % 2 == 0 { 0.25 } else { -0.15 }, 0.0, 0.0);
        let wear = Legs { cloth: trousers, boot: boot(), shin: Shin::Loose, sides: 7 };
        c.speck = 0.3;
        c.set(feet, turn(yaw, 0.0, 0.0), |c| {
            let step = if k % 2 == 0 { 0.17 } else { -0.12 };
            c.moving(on(Limb::LeftLeg));
            leg(c, 1.0, v(0.24, 0.0, step), wear);
            c.moving(on(Limb::RightLeg));
            leg(c, -1.0, v(-0.24, 0.0, -step), wear);
            c.moving(on(Limb::Body));
            townsman(c, k, cloth, facing);
            // The banner stays up whatever its bearer does.
            if k != 3 {
                c.moving(on(Limb::Arms(SHOULDER)));
            }
            let sleeves =
                Sleeve { cloth, fore: if k % 3 == 1 { cloth } else { tone() }, hand: tone(), pad: None, sides: 7 };
            let up = v(-0.42, 2.45, 0.42);
            let (right, left) = match k {
                3 => (v(-0.2, 1.75, 0.45), v(0.16, 2.05, 0.42)),
                0 | 2 | 4 => (up, v(0.36, 1.62, 0.42)),
                _ => (v(-0.24, 1.86, 0.66), v(-0.12, 1.8, 0.6)),
            };
            arm(c, -1.0, shoulder(facing, -1.0), right, FLAT, sleeves);
            arm(c, 1.0, shoulder(facing, 1.0), left, turn(0.0, 0.0, 0.7), sleeves);
            match k {
                3 => banner(c),
                0 | 4 => {
                    // A bottle with a rag alight.
                    c.matte(rgb(0.12, 0.28, 0.15));
                    let glass = [(0.0, 0.06), (0.01, 0.072), (0.2, 0.072), (0.28, 0.03), (0.38, 0.028)];
                    c.turned(up - Vec3::Y * 0.04, Vec3::Y, &glass, 9);
                    c.matte(rgb(0.75, 0.68, 0.52)).lump(up + Vec3::Y * 0.36, FLAT, v(0.06, 0.09, 0.06), 5);
                    c.matte(rgb(1.0, 0.45, 0.08));
                    c.turned(
                        up + Vec3::Y * 0.37,
                        v(-0.15, 1.0, -0.25),
                        &[(0.0, 0.03), (0.08, 0.075), (0.2, 0.045), (0.32, 0.0)],
                        7,
                    );
                }
                2 => {
                    c.matte(rgb(0.50, 0.47, 0.42));
                    c.lump(up + v(0.0, 0.13, 0.02), turn(0.4, 0.3, 0.2), v(0.24, 0.19, 0.21), 6);
                }
                1 => {
                    c.matte(steel()).cuboid(v(-0.24, 1.95, 0.82), v(0.05, 0.085, 0.34));
                    c.cuboid(v(-0.24, 1.86, 0.69), v(0.045, 0.16, 0.07));
                }
                _ => {
                    // A pitchfork.
                    let (butt, neck) = (v(-0.36, 1.5, -0.15), v(-0.12, 2.12, 1.15));
                    c.matte(wood() * 1.2).rod(butt, neck, 0.026, 6);
                    c.matte(steel());
                    let dir = (neck - butt).normalize();
                    for x in [-0.12, 0.0, 0.12] {
                        c.wire(
                            &[neck, neck + v(x, 0.0, 0.0) + dir * 0.06, neck + v(x, 0.0, 0.0) + dir * 0.36],
                            0.014,
                            4,
                        );
                    }
                }
            }
        });
    }
    done(gla::finish())
}

/// One of the mob from the hips up, without his arms.
fn townsman(c: &mut Clay, k: usize, cloth: Vec3, facing: Quat) {
    c.matte(cloth);
    skirt(c, [(1.4, 0.0, 0.28, 0.21), ([0.95, 1.05, 1.0][k % 3], 0.02, 0.39, 0.35)], (0.0, 0.05), (5.0, 0.06), (14, 2));
    c.set(Vec3::ZERO, facing, |c| {
        ribs(c, cloth, 10, 0.03);
        if k == 1 || k == 4 {
            // A waistcoat.
            c.matte(cloth * 0.45);
            c.sheet((12, 4), 0.03, |u, t| {
                let a = 0.45 + u * (TAU - 0.9);
                let y = 2.04 - 0.72 * t;
                let (w, d) = jacket(y);
                v(a.sin() * w, y, a.cos() * d)
            });
        }
    });
    face(c, tone() * [1.0, 1.25, 0.9][k % 3], dark_hair(), k.is_multiple_of(2), 10);
    if k.is_multiple_of(2) {
        c.team();
        let crown = [
            (2.36, 0.0, 0.17, 0.195),
            (2.41, 0.0, 0.2, 0.225),
            (2.5, -0.01, 0.195, 0.22),
            (2.6, -0.02, 0.12, 0.14),
            (2.63, -0.02, 0.0, 0.0),
        ];
        rounds(c, &crown, 12, 2.1, 0.02);
        c.sheet((8, 3), 0.024, |u, t| {
            let a = 1.2 + u * (TAU - 2.4);
            v(a.sin() * (0.185 + 0.1 * t * t), 2.42 - 0.44 * t, -0.01 + a.cos() * (0.205 + 0.07 * t))
        });
        tail(c, &[v(0.05, 2.05, -0.22), v(0.06, 1.85, -0.3), v(0.08, 1.6, -0.31)], Vec3::X, 0.2, 0.9);
    } else {
        hair(c, dark_hair() * [1.0, 1.0, 2.2][k % 3], 12);
        c.team();
        rounds(c, &[(1.3, 0.0, 0.31, 0.235), (1.36, 0.0, 0.325, 0.25), (1.43, 0.0, 0.3, 0.225)], 12, 2.2, 0.02);
        rounds(c, &[(2.0, 0.01, 0.23, 0.2), (2.05, 0.02, 0.24, 0.215), (2.13, 0.03, 0.16, 0.16)], 12, 2.1, 0.05);
        tail(c, &[v(0.2, 1.35, 0.24), v(0.22, 1.2, 0.28), v(0.22, 1.02, 0.29)], v(0.9, 0.0, -0.4), 0.13, 1.1);
    }
}

/// A cloth in the owner's colour on a broom handle, streaming away to one side.
fn banner(c: &mut Clay) {
    let (butt, top) = (v(-0.3, 1.5, 0.46), v(0.32, 3.6, 0.36));
    c.matte(wood()).rod(butt, top, 0.032, 6);
    c.lump(top, FLAT, v(0.09, 0.09, 0.09), 6);
    c.team();
    c.sheet((9, 4), 0.022, |u, t| {
        let pole = top.lerp(butt, 0.02 + 0.3 * t);
        pole + v(-1.2 * u, -0.1 * u * u, 0.12 * u * (u * 6.5 + t).sin() - 0.12 * u)
    });
}

/// The toxin rebel: a rubber cape and a mask with a filter, two bottles on his back and the
/// sprayer they feed.
pub(in crate::sculpt) fn toxin_rebel(c: &mut Clay) -> Finish {
    let (rubber, olive, poison) = (rgb(0.20, 0.22, 0.13), rgb(0.42, 0.42, 0.24), rgb(0.38, 0.62, 0.12));
    stand(c, legs(rubber * 1.3));
    shirt(c, olive, rubber, (0.98, 0.95), chest());
    sash(c);
    pouches(c, leather(), &[(-0.6, 0.14), (1.5, 0.16)]);
    c.set(Vec3::ZERO, chest(), |c| {
        // An apron of rubber over the chest, straps over the shoulders.
        c.matte(rubber);
        c.sheet((8, 6), 0.025, |u, t| {
            let (y, a) = (1.93 - 0.62 * t, (u - 0.5) * (1.0 + 0.7 * t));
            v(a.sin() * 0.36, y, a.cos() * (0.235 + 0.035 * t))
        });
        c.both(|c| {
            c.matte(leather());
            strap(
                c,
                &[v(0.17, 1.88, 0.23), v(0.2, 2.06, 0.1), v(0.21, 2.06, -0.1), v(0.17, 1.85, -0.25)],
                Vec3::X,
                0.07,
                0.025,
            );
            // The bottles.
            c.matte(poison);
            let at = v(0.135, 1.36, -0.4);
            c.turned(
                at,
                Vec3::Y,
                &[(0.0, 0.07), (0.03, 0.115), (0.08, 0.125), (0.56, 0.125), (0.63, 0.09), (0.66, 0.035)],
                13,
            );
            c.matte(rgb(0.09, 0.09, 0.08));
            for y in [0.14, 0.42] {
                c.turned(at + Vec3::Y * y, Vec3::Y, &[(0.0, 0.132), (0.045, 0.132)], 13);
            }
            c.matte(brass()).turned(at + Vec3::Y * 0.65, Vec3::Y, &[(0.0, 0.03), (0.06, 0.045), (0.08, 0.02)], 8);
        });
        c.matte(brass()).wire(&[v(-0.135, 2.05, -0.4), v(0.0, 2.1, -0.42), v(0.135, 2.05, -0.4)], 0.018, 5);
        c.matte(steel()).cuboid(v(0.0, 1.62, -0.27), v(0.34, 0.42, 0.06));
    });
    face(c, tone(), dark_hair(), false, 12);
    head_cloth(c, false);
    // The mask: a snout with its filter, two round eyes.
    c.matte(rubber * 0.7);
    rounds(
        c,
        &[(2.12, 0.06, 0.1, 0.13), (2.2, 0.075, 0.143, 0.165), (2.3, 0.07, 0.158, 0.172), (2.385, 0.05, 0.156, 0.17)],
        14,
        2.2,
        0.0,
    );
    c.both(|c| {
        c.matte(rgb(0.32, 0.32, 0.30));
        c.turned(v(0.066, 2.32, 0.215), v(0.18, 0.05, 1.0), &[(0.0, 0.056), (0.03, 0.056), (0.035, 0.044)], 12);
        c.matte(poison * 0.55);
        c.turned(v(0.069, 2.321, 0.24), v(0.18, 0.05, 1.0), &[(0.0, 0.043), (0.014, 0.03), (0.018, 0.0)], 10);
    });
    c.matte(rgb(0.30, 0.31, 0.27));
    c.turned(v(0.0, 2.2, 0.22), v(0.0, -0.45, 1.0), &[(0.0, 0.05), (0.03, 0.07), (0.13, 0.07), (0.14, 0.05)], 12);
    gun(c, Sleeve { hand: rubber, ..sleeve(olive, rubber) }, |c| {
        c.slab(-0.03, 0.03, &[(0.05, -0.12), (0.12, -0.14), (0.4, -0.05), (0.4, 0.02), (0.1, -0.02)]);
        c.turned(
            v(0.0, -0.01, 0.38),
            Vec3::Z,
            &[
                (0.0, 0.05),
                (0.04, 0.062),
                (0.4, 0.062),
                (0.44, 0.03),
                (0.98, 0.026),
                (1.0, 0.045),
                (1.16, 0.085),
                (1.16, 0.06),
                (1.05, 0.03),
            ],
            11,
        );
        c.slab(-0.025, 0.025, &[(0.42, -0.05), (0.5, -0.05), (0.46, -0.22), (0.39, -0.21)]);
        c.matte(poison);
        c.turned(v(0.0, -0.01, 0.52), Vec3::Z, &[(0.0, 0.066), (0.1, 0.066)], 11);
        c.turned(v(0.0, -0.1, 0.9), v(0.0, -1.0, 0.0), &[(0.0, 0.05), (0.16, 0.05), (0.19, 0.02)], 9);
        c.matte(brass()).rod(v(0.0, 0.0, 0.9), v(0.0, -0.12, 0.9), 0.02, 6);
        // The hose, under the arm to the bottles.
        c.matte(rgb(0.08, 0.08, 0.075));
        c.wire(&[v(0.0, -0.06, 0.42), v(-0.05, -0.34, 0.3), v(0.0, -0.52, -0.02), v(0.12, -0.42, -0.34)], 0.03, 7);
    });
    done(gla::finish())
}

/// The phantom: all in dusk colours under a hooded cloak hung with netting, only his eyes to be
/// seen, a long muffled rifle wound in cloth.
pub(in crate::sculpt) fn phantom(c: &mut Clay) -> Finish {
    let (dusk, slate, dust) = (rgb(0.19, 0.20, 0.22), rgb(0.28, 0.29, 0.29), rgb(0.42, 0.37, 0.28));
    stand(c, legs(dusk * 1.1));
    shirt(c, slate, dusk, (1.02, 0.9), chest());
    sash(c);
    pouches(c, leather(), &[(-0.5, 0.14), (0.75, 0.15)]);
    c.set(Vec3::ZERO, chest(), |c| {
        // The cloak falls from the shoulders to the knee, open in front.
        let at = |u: f32, t: f32| {
            let a = 0.78 + u * (TAU - 1.56);
            let out = 1.0 + 0.1 * t * (a * 8.0).sin();
            let (w, d) = (0.2 + 0.31 * t.powf(0.4), 0.17 + 0.27 * t.powf(0.55));
            v(a.sin() * w * out, 2.1 - t.powf(1.25) * (1.22 - 0.1 * a.cos()), -0.04 + a.cos() * d * out)
        };
        c.matte(dusk);
        c.sheet((30, 8), 0.025, at);
        let spots = (0..40u32).map(|k| {
            let (u, t) = ((k as f32 * 0.618).fract(), 0.15 + 0.8 * scatter(k * 7 + 13));
            (at(u, t), 0.78 + u * (TAU - 1.56), 0.18 + 0.16 * scatter(k + 140))
        });
        eu_men::rags(c, [slate, dust, dusk * 0.6], spots);
        // His colours, down the back.
        c.team();
        c.sheet((3, 6), 0.02, |u, t| {
            at(0.5 + (u - 0.5) * 0.1, 0.28 + 0.6 * t) * v(1.0, 1.0, 1.04) + v(0.0, 0.01, -0.055)
        });
    });
    face(c, tone() * 0.75, black(), false, 12);
    c.matte(dusk * 0.7);
    rounds(c, &[(2.04, 0.0, 0.17, 0.15), (2.14, 0.05, 0.13, 0.15), (2.27, 0.055, 0.15, 0.176)], 12, 2.1, 0.04);
    c.team();
    rounds(c, &[(2.36, 0.0, 0.158, 0.188), (2.43, 0.0, 0.163, 0.192)], 14, 2.2, 0.0);
    // A deep hood.
    let hood = |u: f32, t: f32| {
        let a = 0.66 + u * (TAU - 1.32);
        let front = a.cos().max(0.0) * 0.09;
        let (y, w, d) = if t < 0.45 {
            let k = t / 0.45;
            (2.67 - 0.14 * k * k, 0.215 * (k * 1.57).sin(), 0.24 * (k * 1.57).sin())
        } else {
            let k = (t - 0.45) / 0.55;
            (2.53 - 0.52 * k, 0.215 + 0.05 * k * k, 0.24 + 0.03 * k)
        };
        v(a.sin() * w, y + front * 0.6, -0.02 + a.cos() * d + front)
    };
    c.matte(slate * 0.85);
    c.sheet((22, 8), 0.028, hood);
    let spots = (0..12u32).map(|k| {
        let (u, t) = (0.1 + 0.8 * (k as f32 * 0.618).fract(), 0.35 + 0.45 * scatter(k * 11 + 65));
        (hood(u, t), 0.66 + u * (TAU - 1.32), 0.14 + 0.08 * scatter(k + 190))
    });
    eu_men::rags(c, [dust, dusk, slate * 0.7], spots);
    gun(c, sleeve(dusk * 1.15, dusk * 0.6), |c| {
        old_rifle(c);
        // The muffler over its muzzle, cloth round that and the stock.
        c.matte(black());
        c.turned(v(0.0, 0.012, 1.42), Vec3::Z, &[(0.0, 0.03), (0.01, 0.045), (0.42, 0.045), (0.43, 0.02)], 9);
        c.matte(dust);
        for (z, l) in [(1.1, 0.1), (1.26, 0.07), (1.52, 0.12)] {
            c.turned(v(0.0, 0.01, z), Vec3::Z, &[(0.0, 0.03), (0.01, 0.052), (l, 0.05), (l + 0.01, 0.03)], 8);
        }
    });
    done(gla::finish())
}
