//! What generals' powers call in (`data/powers.toml`): the planes that bring men, bombs and
//! mines, the EU's gunship and strike jet, and the tunnel a sneak attack digs.

use super::aircraft::*;
use super::gla_buildings::{goods, ground, wood};
use super::kit::*;
use super::tanks::{grille, headlight, turn, v};
use super::yard::*;
use super::*;

/// Radians a second a propeller turns.
pub(super) const SPIN: f32 = 21.0;

/// A jet engine of radius `r` hung with its mouth at `at`, `l` long, its lip painted `lip`.
fn pod(c: &mut Clay, at: Vec3, r: f32, l: f32, shell: Vec3, lip: Vec3) {
    c.paint(shell).turned(at, Vec3::NEG_Z, &[(0.0, r * 0.86), (0.08, r), (l * 0.45, r * 1.04), (l, r * 0.7)], 18);
    c.paint(lip).turned(at, Vec3::NEG_Z, &[(-0.02, r * 0.88), (0.05, r * 1.02), (0.2, r * 1.04)], 18);
    c.paint(rgb(0.03, 0.03, 0.03)).turned(at + Vec3::Z * 0.03, Vec3::NEG_Z, &[(0.0, r * 0.8), (0.05, r * 0.8)], 16);
    gunmetal(c).turned(at + Vec3::Z * 0.2, Vec3::NEG_Z, &[(0.0, 0.02), (0.2, r * 0.3)], 10);
    for k in 0..8 {
        let (s, u) = (k as f32 * TAU / 8.0).sin_cos();
        let out = v(s, u, 0.0);
        c.rod(at + out * r * 0.2 + Vec3::Z * 0.045, at + out * r * 0.78 + Vec3::Z * 0.045, 0.03, 4);
    }
    exhaust(c, at - Vec3::Z * l, r * 0.68);
}

/// A row of small windows down both sides, half the body's width being `x`.
fn windows(c: &mut Clay, x: f32, y: f32, z: impl Iterator<Item = f32>) {
    for z in z {
        c.both(|c| {
            glass(c).turned(v(x - 0.04, y, z), Vec3::X, &[(0.0, 0.14), (0.07, 0.14), (0.09, 0.1)], 10);
        });
    }
}

/// The EU's cargo plane: a smooth pale body under a high swept wing with two great fans, a
/// slate belly, a T tail, the ramp's edge in orange.
pub(super) fn eu_cargo(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.3;
    c.bevel = 0.08;
    c.paint(pale());
    let ribs = [
        (6.6, 0.25, 1.35, 1.75),
        (6.1, 0.75, 0.95, 2.4),
        (5.0, 1.15, 0.68, 3.05),
        (3.4, 1.3, 0.6, 3.3),
        (-2.2, 1.3, 0.6, 3.3),
        (-4.2, 0.95, 1.35, 3.25),
        (-6.6, 0.3, 2.45, 3.05),
    ];
    hull(c, &ribs, 0.5);
    canopy(
        c,
        &[(6.0, 0.62, 2.0, 2.52), (5.55, 0.9, 2.1, 2.92), (4.95, 0.85, 2.4, 3.13)],
        &[(5.65, 0.87, 2.1, 2.88), (5.2, 0.93, 2.3, 3.09)],
        dark(),
    );
    // The belly, the fairings the wheels fold into, the spine that carries the wing.
    c.paint(slate());
    c.slab(-0.85, 0.85, &[(4.7, 0.62), (3.4, 0.5), (-2.4, 0.5), (-3.4, 0.86), (-2.4, 0.8), (3.4, 0.75)]);
    c.both(|c| {
        c.paint(slate());
        c.slab(1.1, 1.72, &[(2.0, 0.75), (1.5, 1.4), (-1.6, 1.4), (-2.6, 0.95), (-2.0, 0.5), (1.6, 0.5)]);
        c.paint(orange()).cuboid(v(1.73, 1.1, -0.2), v(0.04, 0.12, 2.6));
        for z in [0.9, -0.9] {
            leg(c, v(1.4, 0.55, z), 0.34, dark());
        }
    });
    c.paint(grey());
    c.tapered(3.2, [-0.95, 0.95, -1.9, 1.9], 3.62, [-0.6, 0.6, -1.5, 1.35]);
    grille(c, v(0.0, 3.64, -0.8), 0.7, 0.8, 5, slate());
    c.both(|c| {
        c.paint(pale());
        wing(c, (0.5, 3.45, 1.7, -1.1), (3.4, 3.4, 0.5, -1.25), 0.34);
        wing(c, (3.35, 3.4, 0.52, -1.24), (7.4, 3.25, -1.15, -2.0), 0.22);
        // The tip turned up, flaps, the slats' edge.
        wing(c, (7.35, 3.25, -1.12, -2.0), (7.75, 3.95, -1.75, -2.2), 0.1);
        c.paint(slate());
        wing(c, (1.2, 3.5, -0.95, -1.35), (3.3, 3.46, -0.98, -1.5), 0.12);
        wing(c, (3.6, 3.46, -1.02, -1.5), (6.4, 3.32, -1.55, -1.95), 0.1);
        c.team();
        c.set(v(5.2, 3.45, -0.85), turn(0.0, 0.0, -0.036), |c| {
            c.plan(0.0, 0.05, 0.0, &[(-0.5, 0.6), (0.5, 0.18), (0.5, -0.42), (-0.5, -0.22)]);
        });
        c.paint(slate()).slab(2.75, 2.95, &[(1.3, 3.3), (-0.8, 3.3), (-0.5, 2.6), (1.0, 2.6)]);
        pod(c, v(2.85, 2.3, 2.35), 0.62, 2.5, pale(), orange());
        // The door the men leave by, and the lamp beside it.
        c.paint(dark()).cuboid(v(1.29, 1.85, -1.75), v(0.09, 1.45, 0.85));
        c.glow().cuboid(v(1.3, 2.75, -1.75), v(0.08, 0.12, 0.3));
    });
    windows(c, 1.29, 2.25, (0..5).map(|k| 3.1 - k as f32 * 0.8));
    // The ramp and its hazard edge.
    c.set(v(0.0, 0.98, -3.25), turn(0.0, 0.36, 0.0), |c| {
        c.paint(slate()).cuboid(v(0.0, -0.02, 0.0), v(1.7, 0.08, 1.9));
        c.paint(orange()).cuboid(v(0.0, -0.05, -0.85), v(1.55, 0.08, 0.14));
    });
    c.paint(pale());
    fin(c, (0.0, 3.0), 0.0, 2.7, (-4.0, -6.3), (-5.4, -6.7), 0.24);
    c.team();
    fin(c, (0.0, 4.5), 0.0, 0.75, (-4.86, -6.52), (-5.24, -6.64), 0.27);
    c.paint(pale());
    c.both(|c| wing(c, (0.0, 5.7, -5.2, -6.65), (2.5, 5.75, -6.2, -6.95), 0.14));
    leg(c, v(0.0, 0.8, 4.6), 0.28, dark());
    aerial(c, v(0.3, 3.3, 2.7), 0.45);
    Finish { dusty: 0.08, ..finish() }
}

/// The EU's gunship: a dark, long body with a straight wing, two shrouded fans, twin fins, and
/// a side full of guns that light the ground orange.
pub(super) fn eu_gunship(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.3;
    c.bevel = 0.08;
    c.paint(slate());
    let ribs = [
        (7.0, 0.2, 1.35, 1.65),
        (6.3, 0.7, 0.95, 2.35),
        (5.0, 1.05, 0.7, 2.9),
        (-2.8, 1.05, 0.7, 2.9),
        (-4.6, 0.7, 1.5, 2.9),
        (-6.4, 0.35, 2.2, 2.85),
    ];
    hull(c, &ribs, 0.45);
    canopy(
        c,
        &[(6.2, 0.55, 1.9, 2.42), (5.7, 0.8, 2.0, 2.8), (5.0, 0.75, 2.3, 3.0)],
        &[(5.85, 0.76, 2.0, 2.75), (5.35, 0.82, 2.2, 2.96)],
        dark(),
    );
    c.paint(grey());
    c.tapered(2.85, [-0.8, 0.8, -1.6, 1.7], 3.2, [-0.5, 0.5, -1.2, 1.3]);
    c.both(|c| {
        c.paint(slate());
        wing(c, (0.4, 3.05, 1.3, -0.9), (6.9, 3.15, 0.55, -0.85), 0.26);
        c.paint(orange());
        wing(c, (6.85, 3.15, 0.56, -0.86), (7.1, 3.2, 0.4, -0.86), 0.24);
        c.team().cuboid(v(5.7, 3.3, -0.12), v(0.9, 0.06, 0.8));
        // A fan in a shroud under each wing, blades and all.
        let hub = v(3.1, 3.0, 1.1);
        c.paint(grey()).turned(hub, Vec3::NEG_Z, &[(0.0, 0.3), (0.4, 0.42), (2.2, 0.36), (2.9, 0.12)], 14);
        let shroud = [(0.0, 1.2), (0.1, 1.3), (0.7, 1.24), (0.7, 1.16), (0.0, 1.2)];
        c.paint(pale()).turned(hub + Vec3::Z * 0.55, Vec3::NEG_Z, &shroud, 24);
        c.paint(orange());
        hoop(c, hub + Vec3::Z * 0.42, Vec3::Z, 1.29, 0.09);
        gunmetal(c).turned(hub + Vec3::Z * 0.5, Vec3::NEG_Z, &[(0.0, 0.04), (0.3, 0.24), (0.5, 0.28)], 12);
        c.prop(hub, SPIN, |c| {
            for k in 0..6 {
                let (s, u) = (k as f32 * TAU / 6.0).sin_cos();
                let (out, side) = (v(s, u, 0.0), v(u, -s, 0.0));
                let at = |r: f32, w: f32| hub + out * r + side * w + Vec3::Z * (0.22 + w * 0.7);
                c.wire(&[at(0.2, 0.0), at(0.7, 0.08), at(1.15, 0.05)], 0.07, 5);
            }
        });
        // Twin booms' worth of tail on one body.
        c.paint(slate());
        wing(c, (0.2, 2.8, -4.9, -6.3), (2.6, 2.95, -5.5, -6.5), 0.18);
        fin(c, (2.5, 2.3), 0.12, 2.1, (-5.2, -6.5), (-5.9, -6.7), 0.16);
        c.team();
        fin(c, (2.68, 3.8), 0.12, 0.5, (-5.72, -6.65), (-5.88, -6.7), 0.19);
        c.paint(dark()).slab(0.95, 1.35, &[(2.0, 0.7), (1.5, 1.2), (-1.4, 1.2), (-2.0, 0.8), (0.0, 0.55)]);
        leg(c, v(1.15, 0.6, 0.2), 0.36, dark());
        c.paint(grey()).cuboid(v(1.03, 1.68, 3.7), v(0.08, 0.5, 0.7));
    });
    // The guns, all on the side it turns towards what it circles (`-X`: it flies clockwise as seen
    // from above).
    c.within(Affine3A::from_scale_rotation_translation(v(-1.0, 1.0, 1.0), FLAT, v(-1.0, 1.7, 0.0)), |c| {
        c.mouth(v(1.25, -0.2, 2.4), Arm::Gun, Mount::Hull);
        c.mouth(v(2.41, -0.42, -1.6), Arm::Shell, Mount::Hull);
        c.paint(dark());
        for (z, w) in [(2.4, 1.0), (0.6, 0.9), (-1.6, 1.3)] {
            c.cuboid(v(0.05, 0.0, z), v(0.14, 1.0, w));
            c.glow().cuboid(v(0.09, 0.42, z), v(0.12, 0.07, w * 0.8));
            c.paint(dark());
        }
        gunmetal(c);
        for k in 0..5 {
            let (s, u) = (k as f32 * TAU / 5.0).sin_cos();
            c.rod(v(0.1, u * 0.12, 2.4 + s * 0.12), v(1.25, u * 0.12 - 0.2, 2.4 + s * 0.12), 0.045, 6);
        }
        hoop(c, v(1.05, -0.17, 2.4), Vec3::X, 0.19, 0.1);
        c.turned(v(0.1, 0.0, 0.6), v(1.0, -0.18, 0.0), &[(0.0, 0.2), (0.5, 0.18), (0.52, 0.09), (1.5, 0.08)], 10);
        c.turned(
            v(0.1, 0.0, -1.6),
            v(1.0, -0.18, 0.0),
            &[(0.0, 0.32), (0.6, 0.3), (0.62, 0.16), (2.0, 0.14), (2.02, 0.21), (2.35, 0.21), (2.37, 0.1)],
            12,
        );
    });
    // Its eyes: a ball under the chin and a dish's dome on the back.
    c.paint(dark()).turned(v(0.0, 0.95, 5.2), Vec3::NEG_Y, &[(0.0, 0.42), (0.3, 0.42), (0.6, 0.26), (0.7, 0.05)], 14);
    c.glow().turned(v(0.0, 0.55, 5.55), Vec3::Z, &[(0.0, 0.14), (0.08, 0.12)], 10);
    c.paint(pale()).turned(v(0.0, 2.85, -2.3), Vec3::Y, &[(0.0, 0.62), (0.25, 0.58), (0.5, 0.36), (0.6, 0.05)], 18);
    aerial(c, v(0.35, 2.9, 3.4), 0.5);
    aerial(c, v(-0.35, 2.9, 2.6), 0.4);
    leg(c, v(0.0, 0.8, 4.4), 0.27, dark());
    Finish { dusty: 0.06, ..finish() }
}

/// The EU's strike jet: a broad diamond with no tail, one mouth over its back, missiles under
/// it.
pub(super) fn eu_strike_jet(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.22;
    c.bevel = 0.04;
    c.paint(grey());
    hull(
        c,
        &[
            (4.0, 0.05, 1.05, 1.12),
            (3.0, 0.34, 0.9, 1.34),
            (1.6, 0.6, 0.82, 1.6),
            (-1.6, 0.72, 0.86, 1.62),
            (-3.0, 0.5, 1.0, 1.4),
        ],
        0.42,
    );
    canopy(
        c,
        &[(2.75, 0.16, 1.28, 1.4), (2.3, 0.28, 1.35, 1.76), (1.5, 0.28, 1.45, 1.86), (0.9, 0.18, 1.5, 1.7)],
        &[(2.1, 0.29, 1.4, 1.81)],
        dark(),
    );
    c.both(|c| {
        c.paint(grey());
        wing(c, (0.35, 1.18, 2.4, -2.2), (3.9, 1.12, -1.2, -2.3), 0.24);
        c.paint(slate());
        wing(c, (0.8, 1.22, -1.75, -2.4), (3.4, 1.17, -1.95, -2.4), 0.1);
        c.paint(orange());
        wing(c, (3.8, 1.12, -1.1, -2.32), (4.0, 1.13, -1.45, -2.3), 0.18);
        c.team();
        c.set(v(2.3, 1.29, -0.72), turn(0.0, 0.0, -0.03), |c| {
            c.plan(0.0, 0.04, 0.0, &[(-0.4, 0.45), (0.4, -0.37), (0.4, -0.8), (-0.4, -0.02)]);
        });
        c.paint(grey());
        fin(c, (0.8, 1.35), 0.5, 1.15, (-1.5, -2.7), (-2.4, -2.95), 0.1);
        for x in [1.25, 1.95] {
            c.paint(slate()).cuboid(v(x, 1.0, -0.6), v(0.07, 0.2, 0.7));
            slung(c, v(x, 0.8, -0.3 - (x - 1.25) * 0.7), 1.5, 0.11, orange());
        }
        leg(c, v(0.7, 0.85, -0.9), 0.23, dark());
    });
    // The mouth over the back.
    c.paint(slate()).tapered(1.5, [-0.55, 0.55, -2.4, 0.5], 2.02, [-0.34, 0.34, -1.9, 0.15]);
    c.paint(rgb(0.03, 0.03, 0.03)).set(v(0.0, 1.74, 0.42), turn(0.0, -0.6, 0.0), |c| {
        c.cuboid(Vec3::ZERO, v(0.72, 0.34, 0.05));
    });
    c.paint(orange()).cuboid(v(0.0, 2.02, 0.1), v(0.66, 0.05, 0.1));
    grille(c, v(0.0, 2.04, -0.9), 0.4, 1.1, 8, dark());
    aerial(c, v(0.0, 1.6, -2.45), 0.35);
    c.both(|c| {
        grille(c, v(0.95, 1.36, -0.2), 0.35, 0.8, 6, slate());
        // Bolts along the seam behind the leading edge.
        for k in 0..26 {
            let p = k as f32 / 25.0;
            let at = v(0.95 + p * 2.6, 1.28 - p * 0.05, 1.35 - p * 2.6);
            gunmetal(c).turned(at, Vec3::Y, &[(0.0, 0.045), (0.04, 0.03)], 6);
        }
        headlight(c, v(0.5, 0.98, 2.4), 0.07, dark());
    });
    exhaust(c, v(0.0, 1.25, -2.75), 0.36);
    leg(c, v(0.0, 0.85, 2.3), 0.18, dark());
    Finish { dusty: 0.05, ..finish() }
}

/// The APA's cargo plane: a deep riveted hold under a high wing with four engines, a glazed
/// chin, a red band round it and red at the nose of every engine.
pub(super) fn apa_cargo(c: &mut Clay) -> Finish {
    use apa::*;
    c.speck = 0.4;
    c.bevel = 0.09;
    c.paint(steel());
    let ribs = [
        (6.7, 0.35, 1.0, 1.7),
        (6.0, 1.0, 0.7, 2.6),
        (4.6, 1.45, 0.45, 3.35),
        (-2.6, 1.45, 0.45, 3.35),
        (-4.4, 1.1, 1.4, 3.35),
        (-6.9, 0.4, 2.6, 3.2),
    ];
    hull(c, &ribs, 0.5);
    canopy(
        c,
        &[(6.72, 0.33, 1.05, 1.5), (6.3, 0.72, 0.9, 1.75), (5.7, 1.05, 0.75, 1.75)],
        &[(6.35, 0.72, 0.9, 1.72), (6.0, 0.93, 0.82, 1.75)],
        deep(),
    );
    canopy(
        c,
        &[(5.95, 0.85, 2.2, 2.7), (5.4, 1.1, 2.3, 3.12), (4.7, 1.05, 2.6, 3.42)],
        &[(5.5, 1.08, 2.3, 3.06), (5.05, 1.13, 2.45, 3.27)],
        deep(),
    );
    for z in [3.6, 2.0, -2.0] {
        c.both(|c| {
            c.paint(deep()).slab(1.4, 1.53, &[(z - 0.13, 0.9), (z + 0.13, 0.9), (z + 0.13, 2.9), (z - 0.13, 2.9)]);
            c.paint(red());
            for y in [1.15, 1.9, 2.65] {
                c.turned(v(1.53, y, z), Vec3::X, &[(0.0, 0.06), (0.04, 0.04)], 6);
            }
        });
    }
    c.team();
    c.both(|c| c.slab(1.39, 1.5, &[(3.3, 1.75), (3.3, 2.1), (-1.7, 2.1), (-1.7, 1.75)]));
    c.paint(deep()).tapered(3.25, [-1.1, 1.1, -1.9, 2.0], 3.65, [-0.75, 0.75, -1.5, 1.6]);
    c.paint(red()).cuboid(v(0.0, 3.67, 0.0), v(0.5, 0.08, 2.4));
    c.both(|c| {
        c.paint(steel());
        wing(c, (0.6, 3.5, 1.7, -1.3), (7.2, 3.3, -0.35, -1.75), 0.32);
        c.paint(deep());
        wing(c, (1.3, 3.56, -1.05, -1.55), (6.6, 3.4, -1.35, -1.85), 0.12);
        c.paint(red());
        wing(c, (7.1, 3.3, -0.3, -1.78), (7.4, 3.3, -0.55, -1.78), 0.28);
        c.team();
        c.set(v(3.85, 3.59, -0.2), turn(0.0, 0.0, -0.03), |c| c.cuboid(Vec3::ZERO, v(0.8, 0.06, 1.1)));
        for (x, z) in [(2.4, 2.4), (4.9, 1.65)] {
            c.paint(deep()).slab(x - 0.1, x + 0.1, &[(z - 0.9, 3.35), (z - 2.6, 3.3), (z - 2.1, 2.8), (z - 0.5, 2.8)]);
            pod(c, v(x, 2.65, z), 0.46, 2.1, steel(), red());
        }
        c.paint(deep()).slab(1.3, 1.95, &[(2.4, 0.5), (1.9, 1.1), (-1.9, 1.1), (-2.7, 0.6), (-2.2, 0.35), (2.0, 0.35)]);
        for z in [1.3, 0.0, -1.3] {
            leg(c, v(1.6, 0.45, z), 0.33, deep());
        }
        c.paint(steel());
        wing(c, (0.2, 3.2, -5.2, -6.8), (3.1, 3.3, -6.0, -6.95), 0.18);
        c.paint(red());
        wing(c, (3.0, 3.3, -5.95, -6.97), (3.2, 3.3, -6.1, -6.97), 0.18);
    });
    c.paint(steel());
    fin(c, (0.0, 3.1), 0.0, 2.9, (-3.6, -6.6), (-5.6, -7.0), 0.26);
    c.paint(red());
    fin(c, (0.0, 5.6), 0.0, 0.45, (-5.3, -6.95), (-5.62, -7.02), 0.3);
    c.team();
    fin(c, (0.0, 4.3), 0.0, 0.75, (-4.45, -6.77), (-4.97, -6.88), 0.29);
    // The twin gun in its tail, the ramp.
    c.paint(deep()).turned(v(0.0, 2.85, -6.8), Vec3::NEG_Z, &[(0.0, 0.34), (0.3, 0.3), (0.45, 0.12)], 12);
    gunmetal(c);
    for x in [-0.1, 0.1] {
        c.rod(v(x, 2.85, -7.1), v(x, 2.9, -7.9), 0.04, 6);
    }
    c.set(v(0.0, 0.93, -3.5), turn(0.0, 0.48, 0.0), |c| {
        c.paint(deep()).cuboid(v(0.0, -0.03, 0.0), v(2.0, 0.1, 1.8));
        for x in [-0.65, 0.0, 0.65] {
            c.cuboid(v(x, -0.1, 0.0), v(0.1, 0.1, 1.7));
        }
    });
    leg(c, v(0.0, 0.7, 4.9), 0.3, deep());
    Finish { dusty: 0.16, ..finish() }
}

/// The GLA's cargo plane: an old twin-engined carrier on a tail wheel, patched in sheet iron
/// and three colours, a crate lashed in its open door.
pub(super) fn gla_cargo(c: &mut Clay) -> Finish {
    use gla::*;
    c.speck = 0.7;
    c.bevel = 0.06;
    c.paint(sand());
    let body = [
        (0.0, 0.15),
        (0.15, 0.5),
        (0.7, 0.9),
        (1.9, 1.18),
        (3.6, 1.28),
        (7.0, 1.2),
        (9.4, 0.8),
        (11.4, 0.32),
        (11.6, 0.08),
    ];
    c.turned(v(0.0, 1.9, 5.8), Vec3::NEG_Z, &body, 22);
    canopy(
        c,
        &[(5.2, 0.45, 2.3, 2.72), (4.7, 0.68, 2.4, 3.1), (3.9, 0.66, 2.7, 3.2)],
        &[(4.8, 0.66, 2.4, 3.06), (4.35, 0.73, 2.55, 3.19)],
        rust(),
    );
    // Hoops, patches, a new nose off another plane.
    c.paint(tan());
    for (z, r) in [(3.6, 1.24), (1.7, 1.3), (-0.2, 1.28), (-2.1, 1.12)] {
        hoop(c, v(0.0, 1.9, z), Vec3::Z, r, 0.09);
    }
    c.paint(green()).turned(v(0.0, 1.9, 5.83), Vec3::NEG_Z, &[(0.0, 0.14), (0.15, 0.52), (0.72, 0.93)], 20);
    for (a, z, w, l, tint) in [
        (0.5, 2.6, 0.9, 1.1, blue()),
        (-0.8, 0.8, 1.0, 1.0, rust()),
        (0.9, -1.1, 0.8, 1.2, primer()),
        (-0.4, -2.4, 0.7, 0.9, green()),
        (-1.5, 2.6, 0.8, 0.9, primer()),
        (1.55, 0.7, 0.6, 0.7, rust()),
    ] {
        let (s, u): (f32, f32) = f32::sin_cos(a);
        let r = if z < -2.0 { 1.02 } else { 1.24 };
        c.set(v(s * r, 1.9 + u * r, z), turn(0.0, 0.0, -a), |c| {
            c.metal(tint).cuboid(Vec3::ZERO, v(w, 0.07, l));
            for (x, z) in [(-0.4, -0.4), (0.4, -0.4), (0.4, 0.4), (-0.4, 0.4)] {
                gunmetal(c).turned(v(x * w, 0.03, z * l), Vec3::Y, &[(0.0, 0.05), (0.04, 0.03)], 5);
            }
        });
    }
    c.both(|c| {
        c.paint(sand());
        wing(c, (0.8, 1.35, 2.3, -0.9), (2.9, 1.45, 2.1, -0.85), 0.4);
        wing(c, (2.85, 1.45, 2.1, -0.85), (7.4, 1.95, 0.75, -0.5), 0.26);
        c.paint(rust());
        wing(c, (3.3, 1.6, -0.62, -1.05), (6.7, 1.96, -0.35, -0.75), 0.09);
        c.team();
        c.set(v(5.3, 1.88, 0.55), turn(0.0, 0.0, 0.11), |c| c.cuboid(Vec3::ZERO, v(0.9, 0.06, 1.0)));
        // A fat round engine, its cylinders showing, three blades before it.
        let hub = v(2.9, 1.6, 3.35);
        let cowl = [(0.0, 0.5), (0.08, 0.66), (0.9, 0.7), (0.95, 0.6), (3.0, 0.34), (3.6, 0.08)];
        c.paint(green()).turned(hub, Vec3::NEG_Z, &cowl, 18);
        c.paint(rust()).turned(hub, Vec3::NEG_Z, &[(-0.02, 0.52), (0.05, 0.68), (0.2, 0.7)], 18);
        c.paint(rgb(0.04, 0.035, 0.03)).turned(hub + Vec3::Z * 0.02, Vec3::NEG_Z, &[(0.0, 0.46), (0.04, 0.46)], 14);
        gunmetal(c);
        for k in 0..7 {
            let (s, u) = (k as f32 * TAU / 7.0).sin_cos();
            c.rod(hub + v(s * 0.12, u * 0.12, 0.05), hub + v(s * 0.42, u * 0.42, 0.05), 0.07, 5);
        }
        c.turned(hub + Vec3::Z * 0.42, Vec3::NEG_Z, &[(0.0, 0.03), (0.15, 0.13), (0.45, 0.14)], 10);
        c.prop(hub, SPIN, |c| {
            for k in 0..3 {
                let a = 0.4 + k as f32 * TAU / 3.0;
                c.set(hub + Vec3::Z * 0.22, Quat::from_rotation_z(a), |c| {
                    gunmetal(c).set(v(0.0, 0.72, 0.0), Quat::from_rotation_y(0.45), |c| {
                        c.cuboid(Vec3::ZERO, v(0.2, 1.25, 0.04));
                    });
                    c.paint(rust()).set(v(0.0, 1.38, 0.0), Quat::from_rotation_y(0.45), |c| {
                        c.cuboid(Vec3::ZERO, v(0.19, 0.16, 0.05));
                    });
                });
            }
        });
        iron(c, [v(3.05, 1.02, 2.9), v(3.05, 0.98, 1.4), v(2.75, 0.98, 1.4), v(2.75, 1.02, 2.9)], rust());
        leg(c, v(2.9, 1.2, 2.2), 0.45, rust());
        c.paint(tan());
        wing(c, (0.2, 2.1, -3.9, -5.3), (2.7, 2.2, -4.5, -5.3), 0.16);
    });
    windows(c, 1.23, 2.15, (0..5).map(|k| 2.7 - k as f32 * 0.85));
    c.paint(sand());
    fin(c, (0.0, 2.3), 0.0, 2.0, (-3.5, -5.5), (-4.7, -5.7), 0.18);
    c.paint(blue());
    fin(c, (0.0, 2.7), 0.0, 1.5, (-5.1, -5.75), (-5.2, -5.85), 0.21);
    c.team();
    fin(c, (0.0, 3.4), 0.0, 0.55, (-4.2, -5.2), (-4.5, -5.3), 0.23);
    // The door, off its hinges, and what is about to go out of it.
    c.paint(rgb(0.04, 0.035, 0.03)).cuboid(v(1.12, 1.85, -1.45), v(0.24, 1.4, 1.3));
    c.matte(wood()).cuboid(v(1.12, 1.55, -1.4), v(0.7, 0.75, 0.8));
    c.matte(sack());
    c.wire(&[v(1.5, 1.95, -1.7), v(1.52, 1.15, -1.7)], 0.05, 5);
    c.wire(&[v(1.5, 1.95, -1.1), v(1.52, 1.15, -1.1)], 0.05, 5);
    leg(c, v(0.0, 1.35, -4.6), 0.2, rust());
    aerial(c, v(0.0, 3.1, 2.6), 0.6);
    gunmetal(c).wire(&[v(0.0, 3.6, 2.6), v(0.0, 4.2, -4.6)], 0.02, 4);
    Finish { dusty: 0.3, ..finish() }
}

/// What a sneak attack brings up: earth thrown aside round a hole, a borer's teeth still in it,
/// planks and a ladder out.
pub(super) fn sneak_tunnel(c: &mut Clay) -> Finish {
    use gla::*;
    ground(c, 3.9);
    c.bevel = 0.05;
    c.speck = 0.6;
    // The spoil, a ring of heaps open to the front.
    for k in 0..9 {
        let a = 0.75 + k as f32 * (TAU - 1.5) / 8.0;
        let (big, tone) = (1.0 + 0.3 * ((k * 5) % 4) as f32 / 3.0, 0.9 + 0.05 * ((k * 7) % 5) as f32);
        c.matte(rgb(0.42 * tone, 0.32 * tone, 0.2 * tone));
        c.lump(v(a.sin() * 2.6, 0.12, a.cos() * 2.6), turn(a, 0.0, 0.0), v(2.5 * big, 1.9 * big, 1.9), 12);
    }
    for k in 0..12 {
        let a = 0.6 + k as f32 * 0.46;
        let r = 3.4 + 0.35 * ((k * 5) % 3) as f32;
        c.matte(rgb(0.36, 0.28, 0.18)).lump(
            v(a.sin() * r, G + 0.1, a.cos() * r),
            turn(a * 3.0, 0.2, 0.0),
            Vec3::splat(0.4),
            6,
        );
    }
    // The shaft, lined with iron, dark inside.
    c.matte(rgb(0.02, 0.02, 0.02)).turned(v(0.0, G, 0.0), Vec3::Y, &[(0.0, 1.62), (0.06, 1.62)], 20);
    c.metal(rust());
    let lining = [(0.0, 1.85), (0.75, 1.85), (0.85, 1.72), (0.75, 1.6), (0.0, 1.6), (0.0, 1.85)];
    c.turned(v(0.0, G, 0.0), Vec3::Y, &lining, 20);
    c.paint(primer());
    hoop(c, v(0.0, G + 0.5, 0.0), Vec3::Y, 1.87, 0.12);
    // The borer's head, stopped where it came through.
    c.set(v(0.0, G + 0.35, -0.25), turn(0.4, -0.5, 0.0), |c| {
        gunmetal(c).turned(Vec3::ZERO, Vec3::Y, &[(-0.4, 1.0), (0.2, 1.05), (0.75, 0.6), (1.2, 0.08)], 16);
        for ring in 0..3 {
            for k in 0..8 {
                let a = (k as f32 + ring as f32 * 0.4) * TAU / 8.0;
                let (r, y) = [(1.02, 0.22), (0.8, 0.5), (0.52, 0.82)][ring];
                let out = v(a.sin(), 0.0, a.cos());
                c.metal(rgb(0.62, 0.6, 0.56));
                c.turned(out * r + Vec3::Y * y, out + Vec3::Y * 0.7, &[(0.0, 0.11), (0.3, 0.02)], 5);
            }
        }
        c.paint(rust());
        hoop(c, v(0.0, 0.0, 0.0), Vec3::Y, 1.06, 0.14);
    });
    // The way out: planks over the lip, a ladder, a flag on a pole.
    for (k, x) in [-0.55, -0.18, 0.2, 0.56].into_iter().enumerate() {
        c.matte(wood()).set(v(x, G + 0.52, 2.35), turn(0.03 * (k as f32 - 1.5), 0.42, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(0.32, 0.09, 2.1));
        });
    }
    for x in [-1.25, -0.8] {
        c.matte(wood()).rod(v(x, G, 0.9), v(x, 2.3, 1.7), 0.06, 6);
    }
    for k in 0..5 {
        let p = k as f32 / 4.0;
        c.rod(v(-1.25, 0.6 + p * 1.5, 1.1 + p * 0.52), v(-0.8, 0.6 + p * 1.5, 1.1 + p * 0.52), 0.045, 5);
    }
    gunmetal(c).rod(v(1.75, 0.6, 0.6), v(1.75, 4.0, 0.6), 0.05, 6);
    c.team();
    sheet(c, [v(1.78, 3.95, 0.6), v(1.78, 3.1, 0.6), v(3.0, 3.0, 0.35), v(3.0, 3.8, 0.35)], 0.04);
    c.glow().cuboid(v(1.55, 1.45, 1.05), v(0.22, 0.3, 0.22));
    gunmetal(c).rod(v(1.55, 0.7, 1.05), v(1.55, 1.3, 1.05), 0.05, 5);
    goods(c, v(-3.0, G, 1.9), 3, 91);
    barrel(c, 2.9, 1.9, rust());
    done(finish())
}

/// The spy drone: a small flying wing with a ball of lenses under its chin and a propeller
/// behind.
pub(super) fn spy_drone(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.22;
    c.bevel = 0.04;
    c.paint(pale());
    hull(c, &[(1.7, 0.08, 1.0, 1.12), (1.25, 0.32, 0.86, 1.32), (0.2, 0.38, 0.84, 1.36), (-1.2, 0.2, 0.95, 1.2)], 0.5);
    c.paint(dark());
    grille(c, v(0.0, 1.36, 0.0), 0.35, 0.6, 5, slate());
    c.team().cuboid(v(0.0, 1.34, 0.72), v(0.3, 0.05, 0.6));
    c.both(|c| {
        c.paint(pale());
        wing(c, (0.28, 1.1, 0.6, -0.75), (2.9, 1.16, -0.5, -0.95), 0.13);
        c.team();
        c.set(v(1.75, 1.18, -0.42), turn(0.0, 0.0, 0.02), |c| {
            c.plan(0.0, 0.03, 0.0, &[(-0.3, 0.3), (0.3, 0.05), (0.3, -0.25), (-0.3, -0.3)])
        });
        c.paint(orange());
        c.slab(2.86, 2.93, &[(-0.45, 1.1), (-0.98, 1.05), (-1.1, 1.62), (-0.85, 1.62)]);
        // Two booms back to the tail.
        c.paint(grey()).rod(v(0.75, 1.1, -0.5), v(0.75, 1.15, -2.5), 0.06, 8);
        c.slab(0.71, 0.79, &[(-2.1, 1.15), (-2.55, 1.15), (-2.7, 1.8), (-2.42, 1.8)]);
        leg(c, v(0.4, 0.9, -0.2), 0.14, slate());
    });
    c.paint(orange()).cuboid(v(0.0, 1.76, -2.57), v(1.5, 0.05, 0.3));
    leg(c, v(0.0, 0.9, 1.0), 0.13, slate());
    c.paint(dark()).turned(v(0.0, 0.9, 1.0), Vec3::NEG_Y, &[(0.0, 0.2), (0.08, 0.22), (0.1, 0.12)], 12);
    c.paint(slate()).lump(v(0.0, 0.68, 1.0), FLAT, v(0.42, 0.42, 0.42), 14);
    glass(c).turned(v(0.0, 0.66, 1.12), v(0.0, -0.25, 1.0), &[(0.0, 0.12), (0.1, 0.11), (0.12, 0.0)], 10);
    gunmetal(c).turned(v(0.0, 1.08, -1.15), Vec3::NEG_Z, &[(0.0, 0.12), (0.2, 0.09), (0.3, 0.0)], 10);
    c.prop(v(0.0, 1.08, -1.28), SPIN, |c| {
        for k in 0..3 {
            c.set(v(0.0, 1.08, -1.28), Quat::from_rotation_z(k as f32 * TAU / 3.0 + 0.3), |c| {
                c.metal(rgb(0.12, 0.12, 0.13)).cuboid(v(0.0, 0.34, 0.0), v(0.09, 0.6, 0.025));
            });
        }
    });
    Finish { dusty: 0.08, grain: 0.8, ..finish() }
}
