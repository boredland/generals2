//! The AntiOrcCoalition's machines: farm kit, donations and what a shed full of printers makes.
//! Olive over anything, sunflower for what is handled, grey tape round what broke; nets and
//! cages above, and the struck-through orc on whatever is flat enough.

use super::gla_buildings::{ground, wood};
use super::kit::*;
use super::support::SPIN;
use super::tanks::{SCALE, grille, hatch, headlight, rope, smoke, turn, v};
use super::yard::*;
use super::*;

pub(super) fn olive() -> Vec3 {
    rgb(0.31, 0.36, 0.22)
}
pub(super) fn sage() -> Vec3 {
    rgb(0.47, 0.50, 0.36)
}
pub(super) fn loam() -> Vec3 {
    rgb(0.21, 0.20, 0.155)
}
pub(super) fn sunflower() -> Vec3 {
    rgb(0.86, 0.60, 0.07)
}
pub(super) fn tape() -> Vec3 {
    rgb(0.52, 0.54, 0.54)
}
pub(super) fn chalk() -> Vec3 {
    rgb(0.86, 0.84, 0.76)
}

pub(super) fn finish() -> Finish {
    Finish {
        scale: SCALE,
        dust: rgb(0.40, 0.33, 0.22),
        dusty: 0.55,
        dust_height: 0.85,
        bare: rgb(0.52, 0.51, 0.48),
        reach: 1.6,
        grain: 1.05,
    }
}

/// The side's emblem flat on the ground of the frame, `h` across, its topknot toward `-Z`: an orc's
/// head in what the clay is made of now, its hollows in `dark`, struck through.
pub(super) fn orc(c: &mut Clay, h: f32, dark: Vec3) {
    let (slot, ink, wear, speck) = (c.slot, c.tint, c.wear, c.speck);
    // Only the outline and the strike are left from far off.
    c.speck = h * 0.3;
    let at = |c: &mut Clay, lift: f32, both: bool, p: &[(f32, f32)]| {
        for s in if both { &[1.0f32, -1.0][..] } else { &[1.0] } {
            c.set(Vec3::Y * lift, FLAT, |c| {
                c.mark(
                    &p.iter().map(|&(x, y)| (s * (x - 256.0) / 480.0 * h, (y - 246.0) / 480.0 * h)).collect::<Vec<_>>(),
                );
            });
        }
    };
    let mirrored = |half: &[(f32, f32)]| -> Vec<(f32, f32)> {
        half.iter().copied().chain(half.iter().rev().map(|&(x, y)| (512.0 - x, y))).collect()
    };
    let ink = |c: &mut Clay| {
        c.stuff(slot, ink, wear);
    };
    ink(c);
    let head = [(300.0, 92.0), (346.0, 116.0), (366.0, 158.0), (374.0, 192.0), (386.0, 256.0), (390.0, 292.0)];
    at(c, 0.0, false, &mirrored(&head));
    at(c, 0.0, false, &mirrored(&[(390.0, 292.0), (412.0, 330.0), (408.0, 380.0), (376.0, 424.0), (316.0, 456.0)]));
    at(c, 0.0, true, &[(373.0, 190.0), (482.0, 136.0), (470.0, 186.0), (440.0, 232.0), (386.0, 256.0)]);
    at(c, 0.0, false, &[(234.0, 80.0), (222.0, 58.0), (236.0, 34.0), (262.0, 14.0), (290.0, 60.0), (280.0, 80.0)]);
    c.matte(dark);
    let up = 0.006;
    at(c, up, true, &[(256.0, 196.0), (272.0, 214.0), (270.0, 236.0), (256.0, 240.0)]);
    at(c, up, true, &[(270.0, 214.0), (362.0, 170.0), (346.0, 226.0), (310.0, 250.0), (270.0, 236.0)]);
    at(c, up, true, &[(264.0, 306.0), (284.0, 287.0), (306.0, 304.0), (285.0, 312.0)]);
    at(c, up, false, &mirrored(&[(318.0, 336.0), (340.0, 356.0), (340.0, 386.0)]));
    at(c, up, true, &[(290.0, 404.0), (314.0, 334.0), (364.0, 264.0), (380.0, 330.0), (350.0, 412.0)]);
    at(c, up, true, &[(394.0, 206.0), (450.0, 178.0), (422.0, 226.0), (392.0, 238.0)]);
    ink(c);
    let up = 0.012;
    at(c, up, true, &[(294.0, 238.0), (340.0, 213.0), (324.0, 240.0)]);
    at(c, up, true, &[(262.0, 390.0), (267.0, 366.0), (281.0, 366.0), (286.0, 390.0)]);
    at(c, up, true, &[(300.0, 398.0), (320.0, 344.0), (362.0, 280.0), (370.0, 330.0), (346.0, 404.0)]);
    // The strike, in a gap of its own.
    c.matte(dark);
    at(c, 0.018, false, &[(75.0, 409.0), (397.0, 87.0), (441.0, 131.0), (119.0, 453.0)]);
    ink(c);
    at(c, 0.024, false, &[(49.0, 459.0), (441.0, 67.0), (463.0, 89.0), (71.0, 481.0)]);
    c.speck = speck;
}

/// The emblem on a plate of its own, in the owner's colour.
pub(super) fn plate(c: &mut Clay, h: f32) {
    c.paint(loam() * 0.7).cuboid(Vec3::ZERO, v(h * 1.12, 0.04, h * 1.08));
    c.set(Vec3::Y * 0.016, FLAT, |c| {
        c.team();
        orc(c, h, loam() * 0.55);
    });
}

/// Grey tape wound round something along `dir`.
pub(super) fn wound(c: &mut Clay, at: Vec3, dir: Vec3, r: f32, w: f32) {
    c.matte(tape()).turned(at - dir.normalize() * w / 2.0, dir, &[(0.0, r), (w * 0.3, r * 1.06), (w, r)], 10);
}

/// A two-bladed propeller of radius `r` on its motor.
pub(super) fn screw(c: &mut Clay, at: Vec3, r: f32, motor: f32, tip: Vec3, dir: f32) {
    c.metal(rgb(0.30, 0.30, 0.31));
    c.turned(
        at - Vec3::Y * motor * 1.7,
        Vec3::Y,
        &[(0.0, motor), (motor * 1.4, motor), (motor * 1.5, motor * 0.4)],
        10,
    );
    c.spinning(at, SPIN * dir);
    for k in 0..2 {
        c.set(at, turn(k as f32 * PI + 0.5 * dir, 0.0, 0.0), |c| {
            c.set(v(0.0, 0.0, r * 0.45), turn(0.0, 0.0, 0.28 * dir), |c| {
                c.metal(rgb(0.09, 0.09, 0.10)).cuboid(Vec3::ZERO, v(r * 0.17, 0.02, r * 0.9));
                c.metal(tip).cuboid(v(0.0, 0.0, r * 0.47), v(r * 0.16, 0.024, r * 0.12));
            });
        });
    }
    c.metal(rgb(0.2, 0.2, 0.2)).turned(at, Vec3::Y, &[(0.0, motor * 0.5), (motor * 0.8, 0.0)], 8);
    c.moving(Motion::Still);
}

/// The Gamer's drone: a cross of carbon plate, a battery strapped on top and a rocket's head tied
/// under it, with a lens in front.
pub(super) fn fpv(c: &mut Clay) -> Finish {
    c.speck = 0.2;
    c.bevel = 0.02;
    let y = 0.95;
    let carbon = rgb(0.09, 0.09, 0.10);
    c.paint(carbon);
    for (a, dir) in [(0.86, 1.0), (-0.86, -1.0), (PI - 0.86, -1.0), (PI + 0.86, 1.0f32)] {
        c.set(v(0.0, y, 0.0), turn(a, 0.0, 0.0), |c| {
            c.paint(carbon).cuboid(v(0.0, 0.0, 0.62), v(0.17, 0.07, 1.2));
            screw(c, v(0.0, 0.24, 1.18), 0.74, 0.12, sunflower(), dir);
        });
    }
    // Two plates on stand-offs with the boards between them.
    let deck = [(0.17, 0.62), (0.3, 0.3), (0.3, -0.4), (0.17, -0.62)];
    c.plan_both(y - 0.05, y + 0.02, 0.0, &deck);
    c.plan_both(y + 0.24, y + 0.3, 0.0, &deck);
    c.paint(rgb(0.10, 0.30, 0.18)).cuboid(v(0.0, y + 0.12, -0.05), v(0.36, 0.05, 0.6));
    // The battery in its strap, taped where it split.
    c.team().cuboid(v(0.0, y + 0.47, -0.08), v(0.4, 0.3, 0.92));
    c.matte(loam());
    for z in [-0.32, 0.18] {
        c.cuboid(v(0.0, y + 0.47, z), v(0.44, 0.35, 0.11));
    }
    c.matte(tape()).cuboid(v(0.0, y + 0.48, -0.5), v(0.42, 0.32, 0.1));
    c.matte(rgb(0.45, 0.05, 0.04)).wire(
        &[v(0.08, y + 0.5, -0.55), v(0.14, y + 0.4, -0.76), v(0.08, y + 0.14, -0.5)],
        0.03,
        5,
    );
    // The eye, tipped up as it flies nose down.
    c.set(v(0.0, y + 0.13, 0.62), turn(0.0, -0.4, 0.0), |c| {
        c.paint(sunflower()).cuboid(Vec3::ZERO, v(0.27, 0.24, 0.2));
        glass(c).turned(v(0.0, 0.0, 0.08), Vec3::Z, &[(0.0, 0.09), (0.09, 0.1), (0.1, 0.07)], 10);
    });
    gunmetal(c);
    c.wire(&[v(0.1, y + 0.28, -0.6), v(0.26, y + 0.72, -0.95)], 0.02, 5);
    c.wire(&[v(-0.1, y + 0.28, -0.6), v(-0.26, y + 0.72, -0.95)], 0.02, 5);
    // The head: cone, body and tail, tied on with whatever was in the drawer.
    let low = v(0.0, y - 0.27, 0.0);
    c.paint(olive() * 0.85).turned(
        low - Vec3::Z * 0.85,
        Vec3::Z,
        &[(0.0, 0.05), (0.38, 0.07), (0.62, 0.2), (1.15, 0.21), (1.62, 0.075), (1.66, 0.045), (1.86, 0.04)],
        14,
    );
    c.metal(rgb(0.55, 0.42, 0.20)).turned(low + Vec3::Z * 0.93, Vec3::Z, &[(0.0, 0.05), (0.1, 0.04), (0.12, 0.0)], 8);
    c.matte(chalk() * 0.85);
    for z in [-0.12, 0.28] {
        c.cuboid(v(0.0, y - 0.18, z), v(0.45, 0.32, 0.045));
    }
    c.set(v(0.0, y + 0.622, -0.07), FLAT, |c| {
        c.matte(chalk());
        orc(c, 0.36, loam() * 0.6);
    });
    Finish { dusty: 0.1, grain: 0.6, reach: 0.8, ..finish() }
}

/// The same drone with a spool of fibre under its tail, which runs out behind it as it flies.
pub(super) fn fpv_wired(c: &mut Clay) -> Finish {
    let fin = fpv(c);
    let at = v(0.0, 0.72, -1.02);
    c.paint(chalk());
    c.turned(at - Vec3::X * 0.42, Vec3::X, &[(0.0, 0.0), (0.0, 0.46), (0.07, 0.46), (0.07, 0.2)], 22);
    c.turned(at + Vec3::X * 0.35, Vec3::X, &[(0.0, 0.2), (0.0, 0.46), (0.07, 0.46), (0.07, 0.0)], 22);
    // The windings, and the end that leaves.
    c.paint(rgb(0.95, 0.62, 0.14));
    c.turned(at - Vec3::X * 0.35, Vec3::X, &[(0.0, 0.34), (0.1, 0.38), (0.35, 0.36), (0.6, 0.38), (0.7, 0.34)], 22);
    c.wire(&[at + v(0.1, 0.34, -0.1), at + v(0.05, 0.3, -0.5), at + v(0.0, 0.1, -1.0)], 0.02, 5);
    // Two straps to the arms, and the maker's sign on its side.
    c.matte(tape());
    c.both(|c| c.rod(at + v(0.3, 0.1, 0.3), v(0.3, 0.98, -0.42), 0.05, 6));
    c.set(at + Vec3::X * 0.425, turn(0.0, 0.0, -PI / 2.0), |c| {
        c.matte(loam() * 0.6);
        orc(c, 0.5, chalk());
    });
    fin
}

/// One of the Beekeeper's: as big as a cat, or nobody would see it from up here.
pub(super) fn bee(c: &mut Clay) -> Finish {
    c.speck = 0.12;
    let y = 0.8;
    let dark = rgb(0.05, 0.045, 0.04);
    // Banded behind, furred in the middle, all eyes in front.
    let belly = [(0.0, 0.0), (0.08, 0.12), (0.26, 0.25), (0.5, 0.33), (0.74, 0.31), (0.9, 0.18)];
    c.paint(sunflower()).turned(v(0.0, y - 0.06, -0.95), Vec3::Z, &belly, 14);
    c.paint(dark);
    for (z, r) in [(-0.76, 0.225), (-0.52, 0.325), (-0.27, 0.33)] {
        c.turned(
            v(0.0, y - 0.06, z),
            Vec3::Z,
            &[(0.0, r - 0.02), (0.02, r + 0.015), (0.1, r + 0.015), (0.12, r - 0.02)],
            14,
        );
    }
    gunmetal(c).turned(v(0.0, y - 0.06, -0.93), -Vec3::Z, &[(0.0, 0.04), (0.24, 0.0)], 8);
    c.matte(sunflower() * 0.6).lump(v(0.0, y + 0.02, 0.18), FLAT, v(0.600, 0.580, 0.620), 12);
    c.paint(dark).lump(v(0.0, y - 0.02, 0.56), FLAT, v(0.400, 0.380, 0.340), 12);
    c.both(|c| {
        glass(c).lump(v(0.14, y + 0.03, 0.6), FLAT, v(0.200, 0.280, 0.240), 12);
        c.matte(dark).wire(&[v(0.06, y + 0.12, 0.66), v(0.12, y + 0.3, 0.8), v(0.16, y + 0.26, 0.96)], 0.02, 5);
        for z in [0.0, 0.16, 0.32] {
            c.wire(&[v(0.18, y - 0.18, z), v(0.34, y - 0.3, z - 0.02), v(0.32, y - 0.5, z - 0.14)], 0.025, 5);
        }
        c.matte(chalk());
        c.set(v(0.2, y + 0.26, 0.2), turn(0.45, 0.0, 0.3), |c| {
            c.lump(v(0.38, 0.0, 0.0), FLAT, v(0.840, 0.030, 0.320), 12)
        });
        c.set(v(0.16, y + 0.24, 0.06), turn(0.95, 0.0, 0.25), |c| {
            c.lump(v(0.27, 0.0, 0.0), FLAT, v(0.600, 0.030, 0.240), 12)
        });
    });
    // Whose it is, tied round its neck.
    c.team().turned(v(0.0, y, 0.36), Vec3::Z, &[(0.0, 0.2), (0.0, 0.25), (0.08, 0.25), (0.08, 0.2)], 12);
    Finish { dusty: 0.05, grain: 0.5, reach: 0.6, ..finish() }
}

/// The Neighbourhood Watch's: the Gamer's drone with a pair of field glasses in place of the
/// rocket's head, under a curtain to look out from behind.
pub(super) fn lookout(c: &mut Clay) -> Finish {
    c.speck = 0.2;
    c.bevel = 0.02;
    let y = 1.05;
    let carbon = rgb(0.09, 0.09, 0.10);
    for (a, dir) in [(0.86, 1.0), (-0.86, -1.0), (PI - 0.86, -1.0), (PI + 0.86, 1.0f32)] {
        c.set(v(0.0, y, 0.0), turn(a, 0.0, 0.0), |c| {
            c.paint(carbon).cuboid(v(0.0, 0.0, 0.62), v(0.17, 0.07, 1.2));
            screw(c, v(0.0, 0.24, 1.18), 0.74, 0.12, chalk(), dir);
        });
    }
    c.plan_both(y - 0.05, y + 0.3, 0.0, &[(0.2, 0.6), (0.34, 0.3), (0.34, -0.4), (0.2, -0.62)]);
    c.team().cuboid(v(0.0, y + 0.42, -0.08), v(0.42, 0.24, 0.92));
    c.set(v(0.0, y + 0.548, -0.07), FLAT, |c| {
        c.matte(chalk());
        orc(c, 0.36, loam() * 0.6);
    });
    // The glasses, on a bracket, looking down and ahead.
    c.set(v(0.0, y - 0.28, 0.32), turn(0.0, 0.45, 0.0), |c| {
        c.paint(loam() * 0.6);
        c.both(|c| {
            c.turned(
                v(0.17, 0.0, -0.4),
                Vec3::Z,
                &[(0.0, 0.1), (0.12, 0.09), (0.3, 0.1), (0.42, 0.155), (0.8, 0.165)],
                14,
            );
        });
        c.cuboid(v(0.0, 0.03, -0.05), v(0.3, 0.09, 0.22));
        c.both(|c| {
            glass(c).turned(v(0.17, 0.0, 0.39), Vec3::Z, &[(0.0, 0.15), (0.03, 0.12), (0.035, 0.0)], 14);
        });
    });
    // The curtain on its rail, parted.
    c.metal(sunflower()).cuboid(v(0.0, y + 0.02, 0.82), v(1.05, 0.04, 0.04));
    c.both(|c| {
        for (k, x) in [0.24f32, 0.33, 0.42, 0.5].into_iter().enumerate() {
            let tint = if k % 2 == 0 { chalk() } else { rgb(0.62, 0.10, 0.07) };
            c.matte(tint).cuboid(v(x, y - 0.2, 0.82 + 0.02 * (k % 2) as f32), v(0.085, 0.42, 0.035));
        }
    });
    Finish { dusty: 0.1, grain: 0.6, reach: 0.8, ..finish() }
}

/// The Babushka: six arms round a body in a flowered headscarf, knotted under the chin, with
/// four bottles of trouble in her apron.
pub(super) fn babushka(c: &mut Clay) -> Finish {
    grandmother(c, false)
}

/// The Great-Babushka: eight arms, six bottles and a shawl down to them.
pub(super) fn great_babushka(c: &mut Clay) -> Finish {
    grandmother(c, true)
}

fn grandmother(c: &mut Clay, great: bool) -> Finish {
    c.speck = 0.3;
    c.bevel = 0.03;
    let y = 1.55;
    let arms = if great { 8 } else { 6 };
    for k in 0..arms {
        let a = (k as f32 + 0.5) * TAU / arms as f32;
        c.set(v(0.0, y, 0.0), turn(a, 0.0, 0.0), |c| {
            c.paint(rgb(0.10, 0.10, 0.11));
            c.rod(v(0.0, 0.0, 0.5), v(0.0, 0.12, 2.25), 0.075, 8);
            c.paint(if k % 2 == 0 { sunflower() } else { tape() });
            c.turned(v(0.0, 0.085, 1.72), v(0.0, 0.07, 1.0), &[(0.0, 0.1), (0.16, 0.1)], 8);
            screw(
                c,
                v(0.0, 0.42, 2.25),
                if great { 0.83 } else { 1.06 },
                0.15,
                sunflower(),
                if k % 2 == 0 { 1.0 } else { -1.0 },
            );
        });
    }
    // The body and, over it, the scarf.
    c.paint(olive());
    c.turned(v(0.0, y - 0.42, 0.0), Vec3::Y, &[(0.0, 0.5), (0.1, 0.72), (0.5, 0.78), (0.62, 0.7)], 20);
    c.team();
    let ring = |h: f32, z: f32, w: f32, d: f32| (v(0.0, y + h, z), Vec3::X * w, Vec3::Z * d);
    let rings = [
        ring(-0.12, -0.12, 0.88, 0.8),
        ring(0.08, -0.08, 0.9, 0.86),
        ring(0.34, -0.03, 0.84, 0.84),
        ring(0.62, 0.0, 0.62, 0.64),
        ring(0.78, 0.0, 0.34, 0.36),
        ring(0.83, 0.0, 0.0, 0.0),
    ];
    c.skin(&rings, 26, 2.1, |along, a| 1.0 + 0.02 * (5.0 * a + along).sin());
    // The point of it down her back.
    c.sheet((8, 5), 0.04, |u, t| {
        let w = 0.86 * (1.0 - t * 0.92);
        let x = (u - 0.5) * 2.0 * w;
        v(x, y + 0.12 - 0.62 * t + 0.03 * (u * 9.0).sin(), -0.86 - 0.1 * t + 0.28 * (x * x))
    });
    // Its hem and flowers.
    c.matte(chalk());
    let hem: Vec<_> = (0..=20)
        .map(|k| {
            let a = k as f32 / 20.0 * TAU;
            v(a.sin() * 0.91, y - 0.09, a.cos() * 0.83 - 0.12)
        })
        .collect();
    c.wire(&hem, 0.035, 5);
    for (ring, n, rise, out) in [(0, 8, 0.4, 0.84), (1, 5, 0.69, 0.55)] {
        for k in 0..n {
            let a = (k as f32 + 0.5 * ring as f32 + 0.25) * TAU / n as f32;
            let normal = v(a.sin() * out, 0.55 + ring as f32 * 0.5, a.cos() * out).normalize();
            let at = v(a.sin() * out * 0.98, y + rise, a.cos() * out);
            c.set(at, Quat::from_rotation_arc(Vec3::Y, normal), |c| {
                c.matte(chalk());
                for p in 0..5 {
                    let b = p as f32 * TAU / 5.0;
                    c.turned(v(b.sin() * 0.07, 0.0, b.cos() * 0.07), Vec3::Y, &[(0.0, 0.052), (0.022, 0.045)], 7);
                }
                c.matte(sunflower()).turned(Vec3::Y * 0.01, Vec3::Y, &[(0.0, 0.045), (0.03, 0.03)], 7);
            });
        }
    }
    // Her face looks up and out from under it: two great round spectacles and a lamp for a nose.
    c.set(v(0.0, y + 0.02, 0.86), turn(0.0, -0.5, 0.0), |c| {
        c.bevel = 0.06;
        c.paint(rgb(0.13, 0.13, 0.12)).cuboid(v(0.0, 0.0, -0.06), v(1.02, 0.52, 0.34));
        c.bevel = 0.03;
        for x in [-0.25, 0.25] {
            c.paint(sunflower());
            c.turned(
                v(x, 0.05, 0.08),
                Vec3::Z,
                &[(0.0, 0.2), (0.0, 0.235), (0.12, 0.235), (0.12, 0.19), (0.0, 0.2)],
                18,
            );
            c.paint(chalk()).turned(v(x, 0.05, 0.08), Vec3::Z, &[(0.0, 0.2), (0.06, 0.2)], 16);
            glass(c).turned(v(x, 0.03, 0.13), Vec3::Z, &[(0.0, 0.11), (0.04, 0.08), (0.055, 0.0)], 12);
        }
        c.glow().turned(v(0.0, -0.12, 0.1), Vec3::Z, &[(0.0, 0.075), (0.07, 0.05)], 9);
    });
    // The scarf's edge round it, drawn forward like a bonnet.
    c.team();
    c.sheet((14, 3), 0.045, |u, t| {
        let a = (u - 0.5) * 2.5;
        v(a.sin() * (0.72 - 0.06 * t), y + 0.06 + a.cos() * 0.42 - 0.1 * (1.0 - a.cos()), 0.5 + 0.42 * t)
    });
    if great {
        // Crocheted, with a fringe, and it has seen two of the other wars.
        let hang = |a: f32, t: f32| {
            let out = 0.86 + 0.42 * t + 0.03 * (a * 9.0).sin() * t;
            v(a.sin() * out, y + 0.02 - 0.5 * t, a.cos() * out * 0.95 - 0.12)
        };
        c.matte(chalk() * 0.92);
        c.sheet((30, 4), 0.035, |u, t| hang(0.75 + u * (TAU - 1.5), t));
        c.matte(sunflower());
        for k in 0..if c.far { 0 } else { 26 } {
            let p = hang(0.75 + k as f32 / 25.0 * (TAU - 1.5), 1.0);
            c.rod(p, p - Vec3::Y * 0.16, 0.022, 4);
        }
    }
    // The knot and its two ends.
    c.team().lump(v(0.0, y - 0.4, 0.92), FLAT, v(0.26, 0.22, 0.22), 9);
    c.both(|c| {
        c.sheet((3, 5), 0.035, |u, t| {
            v(0.05 + 0.28 * t + (u - 0.5) * 0.2, y - 0.4 - 0.34 * t + (u - 0.5) * 0.12, 0.96 + 0.06 * (t * 5.0).sin())
        });
    });
    // The bottles on their rack.
    let four = [(-0.34, 0.22), (0.34, 0.22), (-0.34, -0.36), (0.34, -0.36)];
    let six = [(-0.4, 0.42), (0.4, 0.42), (-0.4, -0.07), (0.4, -0.07), (-0.4, -0.56), (0.4, -0.56)];
    let rack = if great { v(1.2, 0.1, 1.4) } else { v(1.05, 0.1, 0.9) };
    c.paint(loam()).cuboid(v(0.0, y - 0.5, -0.05), rack);
    for (k, &(x, z)) in if great { &six[..] } else { &four[..] }.iter().enumerate() {
        c.paint(if k == 2 { sunflower() * 0.9 } else { olive() * 0.8 });
        let low = v(x, y - 1.28, z);
        c.turned(low, Vec3::Y, &[(0.0, 0.0), (0.06, 0.11), (0.2, 0.17), (0.5, 0.17), (0.68, 0.08), (0.8, 0.07)], 12);
        c.metal(tape()).turned(
            low + Vec3::Y * 0.6,
            Vec3::Y,
            &[(0.0, 0.17), (0.03, 0.18), (0.14, 0.18), (0.14, 0.15)],
            10,
        );
    }
    // Skids.
    c.paint(rgb(0.12, 0.12, 0.12));
    c.both(|c| {
        for z in [-0.42, 0.42] {
            c.rod(v(0.5, y - 0.38, z * 0.8), v(0.88, 0.08, z), 0.045, 6);
        }
        c.rod(v(0.88, 0.07, -0.95), v(0.88, 0.07, 0.95), 0.05, 7);
        c.matte(sunflower());
        for z in [-0.95, 0.85] {
            c.rod(v(0.88, 0.07, z), v(0.88, 0.07, z + 0.12), 0.07, 7);
        }
    });
    // The aerial and a mast for its satellites.
    c.paint(chalk()).turned(
        v(0.0, y + 0.8, -0.05),
        Vec3::Y,
        &[(0.0, 0.07), (0.1, 0.05), (0.12, 0.17), (0.18, 0.17), (0.21, 0.1)],
        14,
    );
    Finish { dusty: 0.12, grain: 0.8, reach: 1.1, ..finish() }
}

/// The Hand-Me-Down: one country's hull, another's turret, a third's gun and a fourth's skirt, under
/// a cage from the village smith, with a bow on it.
pub(super) fn hand_me_down(c: &mut Clay) -> Finish {
    let (blue, sand, pale) = (rgb(0.30, 0.39, 0.42), rgb(0.60, 0.51, 0.34), rgb(0.58, 0.61, 0.58));
    tracks(
        c,
        &Tracks {
            x: 1.38,
            width: 0.56,
            r: 0.42,
            zs: &[-2.0, -1.1, -0.2, 0.7, 1.6],
            ends: &[(2.6, 0.76, 0.3), (-2.85, 0.74, 0.32)],
            disc: olive() * 0.85,
        },
    );
    c.bevel = 0.05;
    c.paint(olive() * 0.8);
    c.slab(-1.06, 1.06, &[(-2.8, 0.52), (2.1, 0.46), (2.95, 0.95), (-2.95, 1.05)]);
    c.paint(olive());
    c.slab(-1.66, 1.66, &[(-3.05, 1.1), (2.9, 1.02), (2.95, 1.12), (1.45, 1.5), (-1.3, 1.52), (-3.05, 1.44)]);
    // Skirts: three neat panels on one side, on the other what there was.
    c.bevel = 0.02;
    c.paint(sand);
    for k in 0..4 {
        c.cuboid(v(1.71, 0.98, 1.95 - k as f32 * 1.22), v(0.07, 0.58, 1.17));
    }
    for (z, h, l, tint, roll) in
        [(1.95, 0.6, 1.0, pale, 0.03), (0.75, 0.5, 1.2, blue, -0.05), (-0.65, 0.62, 1.3, olive() * 0.7, 0.03)]
    {
        c.set(v(-1.71, 1.0, z), turn(0.0, roll, -0.06), |c| c.paint(tint).cuboid(Vec3::ZERO, v(0.07, h, l)));
    }
    // A farm gate where the last one should be.
    gunmetal(c);
    for y in [0.78, 0.98, 1.18] {
        c.rod(v(-1.72, y, -1.45), v(-1.72, y, -2.7), 0.03, 5);
    }
    for z in [-1.45, -2.05, -2.7] {
        c.rod(v(-1.72, 0.74, z), v(-1.72, 1.24, z), 0.03, 5);
    }
    // The glacis: bricks from two makers, lamps from two more.
    c.set(v(0.0, 1.32, 2.18), turn(0.0, (0.4f32 / 1.5).atan(), 0.0), |c| {
        for k in 0..8u32 {
            let x = ((k % 4) as f32 - 1.5) * 0.62;
            c.paint(if k % 3 == 1 { sand } else { olive() * (0.8 + 0.3 * scatter(k + 3)) });
            c.cuboid(v(x, 0.06, 0.27 - (k / 4) as f32 * 0.5), v(0.57, 0.14, 0.44));
        }
    });
    headlight(c, v(1.32, 1.42, 2.2), 0.14, sunflower());
    headlight(c, v(-1.32, 1.4, 2.22), 0.1, pale);
    hatch(c, v(0.0, 1.5, 1.12), 0.24, olive());
    grille(c, v(0.0, 1.52, -2.0), 1.7, 0.8, 7, loam());
    rope(c, &[v(1.45, 1.56, -2.7), v(1.5, 1.56, -1.0), v(1.42, 1.56, 0.9), v(1.2, 1.5, 1.5)]);
    c.paint(sunflower());
    drum(c, v(-0.95, 1.75, -2.85), Vec3::X, 1.0, 0.27);
    c.matte(wood()).rod(v(0.25, 1.66, -2.9), v(1.45, 1.66, -2.9), 0.17, 9);

    let ring = v(0.0, 1.54, -0.2);
    c.paint(loam()).turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.18), (0.12, 1.14)], 28);
    c.moving(Motion::Turret(ring));
    let z = ring.z;
    // An angular turret of paler steel.
    c.bevel = 0.05;
    c.paint(pale);
    c.plan_both(1.64, 2.24, 0.14, &[(0.5, z + 1.4), (1.2, z + 0.72), (1.24, z - 0.9), (0.95, z - 1.35)]);
    c.paint(pale * 0.92);
    c.cuboid(v(0.0, 1.96, z - 1.65), v(1.7, 0.42, 0.7));
    c.paint(blue).cuboid(v(-0.5, 1.98, z - 1.68), v(0.6, 0.5, 0.74));
    hatch(c, v(0.45, 2.24, z + 0.1), 0.26, olive());
    // Whose it was before, painted out, and before that.
    c.paint(olive());
    c.both(|c| c.set(v(1.16, 1.95, z - 0.2), turn(0.0, 0.0, 0.23), |c| c.cuboid(Vec3::ZERO, v(0.05, 0.34, 0.8))));
    c.both(|c| smoke(c, v(1.08, 2.0, z + 0.86), 3, loam()));
    // The cage: posts, a frame, bars both ways, sagging a little.
    let (hw, z0, z1, top) = (1.42, z - 1.95, z + 1.45, 2.98);
    gunmetal(c);
    for (x, zz) in [(-hw, z0), (hw, z0), (-hw, z1), (hw, z1)] {
        c.rod(v(x * 0.76, 2.0, z + (zz - z) * 0.72), v(x, top, zz), 0.04, 6);
    }
    c.wire(&[v(-hw, top, z0), v(hw, top, z0), v(hw, top, z1), v(-hw, top, z1), v(-hw, top, z0)], 0.042, 6);
    let (nx, nz) = if c.far { (4, 4) } else { (9, 11) };
    for k in 1..nx {
        let x = -hw + 2.0 * hw * k as f32 / nx as f32;
        c.wire(&[v(x, top, z0), v(x, top - 0.05, z), v(x, top, z1)], 0.02, 4);
    }
    for k in 1..nz {
        let zz = z0 + (z1 - z0) * k as f32 / nz as f32;
        c.wire(&[v(-hw, top, zz), v(0.0, top - 0.05, zz), v(hw, top, zz)], 0.02, 4);
    }
    // Chains hang from its back edge.
    for k in 0..if c.far { 0 } else { 13 } {
        let x = -hw + 2.0 * hw * (k as f32 + 0.5) / 13.0;
        c.rod(v(x, top, z0), v(x, top - 0.42, z0 - 0.02), 0.022, 4);
        c.lump(v(x, top - 0.45, z0 - 0.02), FLAT, v(0.08, 0.1, 0.08), 5);
    }
    c.set(v(0.0, top + 0.05, z - 0.95), FLAT, |c| plate(c, 1.65));
    // The bow, on the front of the cage.
    c.team();
    c.set(v(0.0, top + 0.03, z1 - 0.32), FLAT, |c| {
        c.both(|c| {
            c.sheet((6, 9), 0.035, |u, t| {
                let a = t * TAU;
                let r = 0.5 * (1.0 - (a).cos()) / 2.0;
                v(0.05 + r * 1.5, 0.12 + 0.24 * a.sin() * (0.4 + r), (u - 0.5) * (0.2 + 0.5 * r) + 0.0)
            });
            c.sheet((3, 7), 0.03, |u, t| {
                v(0.08 + 0.55 * t + (u - 0.5) * 0.2, 0.08 - 0.6 * t * t, 0.12 + 0.48 * t + (u - 0.5) * 0.14)
            });
        });
        c.lump(v(0.0, 0.14, 0.0), FLAT, v(0.24, 0.24, 0.3), 9);
    });
    aerial(c, v(-0.85, 2.24, z - 1.1), 1.7);

    let trunnion = v(0.0, 1.95, z + 1.0);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.bevel = 0.04;
    c.paint(sand);
    c.cuboid(v(0.0, 1.95, z + 1.4), v(0.72, 0.5, 0.45));
    c.paint(sand * 0.9);
    c.turned(v(0.0, 1.95, z + 1.55), Vec3::Z, &[(0.0, 0.2), (0.15, 0.2), (0.18, 0.135), (3.3, 0.115)], 14);
    c.paint(olive()).turned(v(0.0, 1.95, z + 2.75), Vec3::Z, &[(0.0, 0.12), (0.04, 0.2), (0.6, 0.2), (0.64, 0.12)], 14);
    wound(c, v(0.0, 1.95, z + 3.75), Vec3::Z, 0.145, 0.22);
    wound(c, v(0.0, 1.95, z + 4.05), Vec3::Z, 0.14, 0.12);
    gunmetal(c).turned(
        v(0.0, 1.95, z + 4.6),
        Vec3::Z,
        &[(0.0, 0.12), (0.02, 0.17), (0.38, 0.17), (0.38, 0.08), (0.3, 0.07)],
        14,
    );
    finish()
}

/// A drone on a shelf or a bench, too small for more than its outline.
pub(super) fn small(c: &mut Clay, at: Vec3, yaw: f32, tint: Vec3) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        c.paint(rgb(0.10, 0.10, 0.11));
        for a in [0.8, -0.8] {
            c.set(Vec3::Y * 0.1, turn(a, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.08, 0.05, 1.0)));
        }
        c.paint(tint).cuboid(v(0.0, 0.19, 0.0), v(0.2, 0.14, 0.42));
        for (x, z) in [(0.36, 0.35), (-0.36, 0.35), (0.36, -0.35), (-0.36, -0.35)] {
            c.metal(rgb(0.24, 0.24, 0.25)).turned(v(x, 0.12, z), Vec3::Y, &[(0.0, 0.05), (0.08, 0.05)], 6);
            c.metal(rgb(0.14, 0.14, 0.15)).turned(v(x, 0.2, z), Vec3::Y, &[(0.0, 0.25), (0.015, 0.25)], 12);
        }
    });
}

/// The Garage, where the side's vehicles and drones are put together: a barn with its doors open, a
/// lean-to of printers, sunflowers along the wall and a net over the yard.
pub(super) fn garage(c: &mut Clay) -> Finish {
    ground(c, 8.8);
    c.stuff(Slot::Concrete, Vec3::ONE, 0.2);
    c.tapered(G - 0.05, [-5.0, 3.4, -6.2, 7.8], G + 0.04, [-4.9, 3.3, -6.1, 7.6]);
    let g = G + 0.04;
    // The barn: boarded walls round an open front, under a kinked roof.
    let (x0, x1, z0, z1, eave) = (-4.8, 3.2, -6.4, 2.2, 3.7);
    let mid = (x0 + x1) / 2.0;
    let boards = |c: &mut Clay, a: Vec3, b: Vec3, top: &dyn Fn(f32) -> f32, foot: f32| {
        let n = if c.far { 8 } else { (a.distance(b) / 0.42) as usize };
        let yaw = (b.x - a.x).atan2(b.z - a.z);
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32;
            let p = a.lerp(b, t);
            // No board stands higher than the roof at its lower edge.
            let h = top(k as f32 / n as f32).min(top((k + 1) as f32 / n as f32)) - foot;
            if h < 0.05 {
                continue;
            }
            c.paint(olive() * (0.86 + 0.3 * scatter(k as u32 * 7 + 11)));
            c.set(v(p.x, foot + h / 2.0, p.z), turn(yaw, 0.0, 0.0), |c| {
                c.cuboid(Vec3::ZERO, v(0.16, h, a.distance(b) / n as f32 - 0.02))
            });
        }
    };
    c.bevel = 0.015;
    let (half, knee, peak) = ((x1 - x0) / 2.0, 5.35, 6.5);
    let gable = move |t: f32| {
        let x = (t - 0.5).abs() * 2.0;
        if x > 0.62 { eave + (knee - eave) * (1.0 - x) / 0.38 } else { knee + (peak - knee) * (0.62 - x) / 0.62 }
    };
    boards(c, v(x0, 0.0, z0), v(x0, 0.0, z1), &|_| eave, G);
    boards(c, v(x1, 0.0, z0), v(x1, 0.0, z1), &|_| eave, G);
    boards(c, v(x0, 0.0, z0), v(x1, 0.0, z0), &gable, G);
    boards(c, v(x0, 0.0, z1), v(x1, 0.0, z1), &gable, 3.75);
    c.bevel = 0.03;
    // Door posts, a lintel, and the doors slid back.
    c.paint(sunflower());
    for x in [x0 + 0.95, x1 - 0.95] {
        c.cuboid(v(x, 2.05, z1 + 0.1), v(0.22, 3.5, 0.26));
    }
    c.cuboid(v(mid, 3.82, z1 + 0.12), v(half * 2.0 - 1.4, 0.26, 0.3));
    c.paint(loam());
    for x in [x0 + 0.42, x1 - 0.42] {
        c.cuboid(v(x, 2.0, z1 + 0.02), v(0.95, 3.4, 0.14));
    }
    // The roof in four slopes, one sheet replaced and one gone to a blue tarpaulin.
    let slope = |s: f32, t: f32| {
        let k = 0.62f32;
        if t < 0.5 {
            let u = t * 2.0;
            v(mid + s * half * k * u, peak + 0.1 + (knee - peak) * u, 0.0)
        } else {
            let u = (t - 0.5) * 2.0;
            v(mid + s * half * (k + (1.1 - k) * u), knee + 0.1 + (eave - 0.35 - knee) * u, 0.0)
        }
    };
    let bays = 4;
    for s in [-1.0f32, 1.0] {
        for (half_, (t0, t1)) in [(0.0, 0.5), (0.5, 1.0)].into_iter().enumerate() {
            for k in 0..bays {
                let (a, b) = (k as f32 / bays as f32, (k + 1) as f32 / bays as f32);
                let z = |t: f32| z0 - 0.35 + (z1 - z0 + 0.8) * t;
                let (p, q) = (slope(s, t0), slope(s, t1));
                let odd = (s > 0.0, half_, k) == (true, 1, 2);
                let tint =
                    if odd { sunflower() * 0.8 } else { sage() * (0.82 + 0.2 * scatter(k as u32 + 9 * half_ as u32)) };
                iron(
                    c,
                    [p + Vec3::Z * z(a), q + Vec3::Z * z(a), q + Vec3::Z * (z(b) - 0.03), p + Vec3::Z * (z(b) - 0.03)],
                    tint,
                );
            }
        }
    }
    c.paint(loam()).rod(v(mid, peak + 0.16, z0 - 0.4), v(mid, peak + 0.16, z1 + 0.5), 0.13, 6);
    // The emblem on both upper slopes.
    for s in [-1.0f32, 1.0] {
        let (a, b) = (slope(s, 0.0), slope(s, 0.5));
        let tilt = s * -(a.y - b.y).atan2((b.x - a.x).abs());
        c.set((a + b) / 2.0 + v(s * 0.06, 0.14, -2.0), turn(0.0, 0.0, tilt), |c| {
            c.set(Vec3::ZERO, turn(s * PI / 2.0, 0.0, 0.0), |c| plate(c, 2.35));
        });
    }
    // Inside: a floor in shadow, a lamp, half a tank's worth of parts and a bench.
    c.matte(rgb(0.09, 0.09, 0.08)).cuboid(v(mid, g + 0.02, -2.1), v(half * 2.0 - 0.4, 0.03, 8.3));
    c.glow();
    for z in [-0.4, 1.4] {
        c.cuboid(v(mid, 3.55, z), v(2.6, 0.1, 0.16));
    }
    c.paint(tape()).cuboid(v(mid, g + 0.75, 0.2), v(2.4, 0.14, 1.2));
    c.metal(rgb(0.25, 0.25, 0.25));
    for (x, z) in [(-1.1, -0.45), (1.1, -0.45), (-1.1, 0.45), (1.1, 0.45)] {
        c.rod(v(mid + x, g, 0.2 + z), v(mid + x, g + 0.72, 0.2 + z), 0.05, 5);
    }
    small(c, v(mid - 0.6, g + 0.82, 0.2), 0.3, sunflower());
    small(c, v(mid + 0.65, g + 0.82, 0.25), -0.5, chalk());

    // The lean-to: printers glowing on their shelves.
    let shed = [3.3, 7.3, -5.4, -0.9];
    c.bevel = 0.05;
    c.paint(rgb(0.56, 0.52, 0.42)).tapered(G, shed, 2.5, shed);
    c.bevel = 0.03;
    iron(c, [v(3.15, 3.35, -5.7), v(7.75, 2.5, -5.7), v(7.75, 2.5, -0.5), v(3.15, 3.35, -0.5)], tape() * 0.8);
    wall(c, shed, 0, |c, _| {
        c.matte(rgb(0.05, 0.05, 0.05)).cuboid(v(-0.2, 1.42, 0.02), v(3.0, 1.75, 0.14));
        for k in 0..6 {
            let (x, y) = (-1.2 + (k % 3) as f32 * 1.0, 0.95 + (k / 3) as f32 * 0.85);
            c.paint(loam()).cuboid(v(x, y - 0.34, 0.12), v(0.86, 0.08, 0.3));
            c.glow().cuboid(v(x, y, 0.06), v(0.62, 0.46, 0.1));
            c.paint([sunflower(), chalk(), sunflower() * 0.8][k % 3]).turned(
                v(x, y - 0.28, 0.2),
                Vec3::Y,
                &[(0.0, 0.17), (0.12, 0.15), (0.26, 0.06)],
                9,
            );
        }
    });
    wall(c, shed, 1, |c, _| {
        panes(c, -1.5, 1.5, 1.6, 0.8, 4, 17);
    });
    dish(c, v(6.4, 2.75, -4.4), 0.62, chalk(), 0.4);
    // Sunflowers along its side, which are to be seen from far off too.
    c.speck = 0.3;
    for k in 0..7u32 {
        let at = v(7.75 + 0.12 * scatter(k), G, -5.0 + k as f32 * 0.66);
        let h = 1.35 + 0.65 * scatter(k + 40);
        c.matte(rgb(0.24, 0.34, 0.12)).rod(at, at + Vec3::Y * h, 0.04, 5);
        for s in [-1.0, 1.0] {
            c.lump(at + v(0.05, h * 0.55, s * 0.17), turn(0.0, s * 0.4, 0.0), v(0.2, 0.05, 0.32), 6);
        }
        let face = v(0.55, 0.75, 0.35);
        c.matte(sunflower()).turned(at + Vec3::Y * h, face, &[(0.0, 0.1), (0.03, 0.34), (0.06, 0.32)], 11);
        c.matte(rgb(0.17, 0.10, 0.05)).turned(at + Vec3::Y * h, face, &[(0.05, 0.17), (0.1, 0.14), (0.12, 0.0)], 9);
    }

    c.speck = 0.9;

    // The yard: finished drones on a rack under a net, crates, wheels, a generator.
    c.matte(wood());
    for (x, z) in [(4.0, 1.2), (7.6, 1.2), (4.0, 6.4), (7.6, 6.4)] {
        c.rod(v(x, G, z), v(x, 2.95, z), 0.09, 6);
    }
    let (n, m) = if c.far { (1, 1) } else { (9, 12) };
    let net = |u: f32, w: f32| {
        let sag = 0.42 * (u * PI).sin() * (w * PI).sin();
        v(3.85 + 3.9 * u, 2.98 - sag, 1.0 + 5.6 * w)
    };
    c.matte(sage() * 0.62);
    if c.far {
        c.sheet((4, 4), 0.04, net);
    }
    for k in 0..=n {
        let line: Vec<_> = (0..=6).map(|j| net(k as f32 / n as f32, j as f32 / 6.0)).collect();
        c.wire(&line, 0.025, 4);
    }
    for k in 0..=m {
        let line: Vec<_> = (0..=5).map(|j| net(j as f32 / 5.0, k as f32 / m as f32)).collect();
        c.wire(&line, 0.025, 4);
    }
    // Rags knotted in it.
    for k in 0..26u32 {
        let (u, w) = (scatter(k * 3 + 1), scatter(k * 5 + 2));
        c.matte([olive(), sage(), loam() * 1.3][k as usize % 3]);
        c.set(net(u, w), turn(scatter(k) * 3.0, 0.1, 0.1), |c| c.cuboid(Vec3::ZERO, v(0.5, 0.03, 0.3)));
    }
    for (row, y) in [0.55, 1.25].into_iter().enumerate() {
        c.matte(wood()).cuboid(v(5.8, G + y, 2.4), v(3.1, 0.08, 1.1));
        for k in 0..3 {
            let tint = [sunflower(), chalk(), olive()][(k + row) % 3];
            small(c, v(4.8 + k as f32, G + y + 0.04, 2.4), 0.1 * k as f32, tint);
        }
    }
    for x in [4.35, 7.25] {
        c.matte(wood()).cuboid(v(x, G + 0.65, 2.4), v(0.1, 1.3, 1.0));
    }
    crate_(c, v(5.0, G, 5.2), 0.2, 1.0, olive());
    crate_(c, v(6.4, G, 5.3), -0.15, 0.9, sage() * 0.8);
    crate_(c, v(5.05, G + 0.9, 5.2), 0.5, 0.7, sunflower() * 0.85);
    // Tyres in a heap, a generator, drums.
    for k in 0..4 {
        c.matte(rgb(0.08, 0.08, 0.08)).turned(
            v(-6.4 + 0.06 * k as f32, G + 0.27 * k as f32, 0.6),
            Vec3::Y,
            &[(0.0, 0.35), (0.0, 0.6), (0.06, 0.66), (0.2, 0.66), (0.26, 0.6), (0.26, 0.35), (0.0, 0.35)],
            16,
        );
    }
    c.set(v(-6.6, G, -2.6), FLAT, |c| {
        c.paint(sunflower()).cuboid(v(0.0, 0.75, 0.0), v(1.3, 1.1, 2.3));
        c.paint(loam()).cuboid(v(0.0, 0.12, 0.0), v(1.45, 0.24, 2.5));
        c.set(v(0.0, 1.31, 0.35), FLAT, |c| grille(c, Vec3::ZERO, 0.9, 1.0, 6, loam()));
        c.metal(rgb(0.2, 0.17, 0.15)).rod(v(0.3, 1.2, -0.8), v(0.3, 2.1, -0.8), 0.08, 8);
    });
    barrel(c, -6.3, 2.4, olive());
    barrel(c, -7.0, 2.9, sage());
    barrel(c, -6.2, 3.2, sunflower());
    c.set(v(-7.4, G, 5.4), FLAT, |c| bags(c, Vec3::ZERO, 8, 71));
    flag(c, v(-6.9, G, 6.6), 6.2);
    done(finish())
}
