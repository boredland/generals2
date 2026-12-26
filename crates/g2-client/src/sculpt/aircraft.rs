//! What flies: the EU's planes and helicopters, the APA's fighter and its big transport. They
//! stand on their wheels at height 0; `view.rs` lifts them.

use super::kit::*;
use super::tanks::{grille, headlight, turn, v};
use super::yard::{hoop, missile};
use super::*;

/// A cross-section of a body: where along it, how wide to each side, and from what height to what.
pub(super) type Rib = (f32, f32, f32, f32);

/// A body through `ribs` from nose to tail, eight-sided, its widest part `waist` of the way up.
pub(super) fn hull(c: &mut Clay, ribs: &[Rib], waist: f32) {
    let ring = |&(z, w, y0, y1): &Rib| {
        let (mid, h) = (y0 + (y1 - y0) * waist, y1 - y0);
        let side = [(0.5, y0), (1.0, mid - h * 0.12), (1.0, mid + h * 0.1), (0.52, y1)];
        let right = side.into_iter().map(move |(x, y)| v(x * w, y, z));
        let left = side.into_iter().rev().map(move |(x, y)| v(-x * w, y, z));
        right.chain(left).collect::<Vec<_>>()
    };
    let points: Vec<Vec3> = ribs.iter().flat_map(ring).collect();
    let n = 8;
    let end = (ribs.len() - 1) * n;
    let mut loops: Vec<Vec<usize>> = vec![(0..n).collect(), (end..end + n).rev().collect()];
    for r in 0..ribs.len() - 1 {
        loops.extend((0..n).map(|k| {
            let l = (k + 1) % n;
            vec![r * n + l, r * n + k, (r + 1) * n + k, (r + 1) * n + l]
        }));
    }
    c.solid(&points, loops);
}

/// A flat surface from `root` to `tip`, each `(out, height, leading edge, trailing edge)`, `t`
/// thick at the root: wings, tailplanes and, set on edge, fins.
pub(super) fn wing(c: &mut Clay, root: Rib, tip: Rib, t: f32) {
    let ring = |(x, y, lead, trail): Rib, t: f32| {
        let chord = lead - trail;
        [(lead, 0.0), (lead - chord * 0.3, 0.5), (trail + chord * 0.08, 0.3), (trail, 0.0), (lead - chord * 0.3, -0.5)]
            .map(|(z, up)| v(x, y + up * t, z))
    };
    let bevel = std::mem::replace(&mut c.bevel, 0.018);
    c.loft(&ring(root, t), &ring(tip, t * 0.45));
    c.bevel = bevel;
}

/// A fin standing at `x`, `y`, leaning out by `lean`, `h` high.
pub(super) fn fin(c: &mut Clay, (x, y): (f32, f32), lean: f32, h: f32, root: (f32, f32), tip: (f32, f32), t: f32) {
    c.set(v(x, y, 0.0), turn(0.0, 0.0, PI / 2.0 - lean), |c| {
        wing(c, (0.0, 0.0, root.0, root.1), (h, 0.0, tip.0, tip.1), t)
    });
}

/// A canopy over the body: glass through `ribs`, with a frame across it at each of `bars`.
pub(super) fn canopy(c: &mut Clay, ribs: &[Rib], bars: &[Rib], frame: Vec3) {
    glass(c);
    hull(c, ribs, 0.35);
    c.paint(frame);
    for &(z, w, y0, y1) in bars {
        hull(c, &[(z + 0.035, w, y0, y1), (z - 0.035, w, y0, y1)], 0.35);
    }
}

/// A round exhaust at `at` pointing back: petals, a dark throat, a glow in it.
pub(super) fn exhaust(c: &mut Clay, at: Vec3, r: f32) {
    gunmetal(c);
    c.turned(
        at,
        Vec3::NEG_Z,
        &[(0.0, r), (0.3, r * 0.98), (0.5, r * 0.8), (0.5, r * 0.68), (0.1, r * 0.6), (0.0, r)],
        18,
    );
    c.metal(rgb(0.09, 0.08, 0.08)).turned(at, Vec3::NEG_Z, &[(0.05, r * 0.7), (0.14, r * 0.66)], 14);
    c.glow().turned(at, Vec3::NEG_Z, &[(0.14, r * 0.42), (0.18, r * 0.3)], 12);
}

/// A wheel on a leg from `top` straight down to the ground.
pub(super) fn leg(c: &mut Clay, top: Vec3, r: f32, tint: Vec3) {
    c.paint(tint).rod(v(top.x, r, top.z), top, 0.055, 7);
    c.paint(rgb(0.07, 0.07, 0.07));
    c.turned(v(top.x - 0.07, r, top.z), Vec3::X, &[(0.0, r * 0.8), (0.03, r), (0.11, r), (0.14, r * 0.8)], 14);
}

/// `n` blades of length `l` and a hub, turning about `at`.
pub(super) fn rotor(c: &mut Clay, at: Vec3, l: f32, n: usize, chord: f32, tip: Vec3, dir: f32) {
    c.moving(Motion::Spin { pivot: at, rate: crate::models::ROTOR_SPEED * 0.55 * dir });
    for k in 0..n {
        c.set(at, Quat::from_rotation_y(k as f32 * TAU / n as f32), |c| {
            c.metal(rgb(0.13, 0.13, 0.135));
            c.cuboid(v(0.0, 0.0, 0.3), v(0.09, 0.07, 0.42));
            c.set(Vec3::ZERO, turn(0.0, 0.0, 0.1 * dir), |c| {
                c.plan(
                    -0.018,
                    0.018,
                    0.0,
                    &[
                        (-chord * 0.4, 0.45),
                        (chord * 0.6, 0.45),
                        (chord * 0.6, l * 0.9),
                        (chord * 0.1, l * 0.9),
                        (-chord * 0.4, l * 0.86),
                    ],
                );
                // The tips are painted, so that a turning rotor shows its edge.
                c.metal(tip);
                c.cuboid(v(chord * 0.1, 0.0, l * 0.95), v(chord, 0.04, l * 0.1));
            });
        });
    }
    c.metal(rgb(0.2, 0.2, 0.21));
    c.turned(at - Vec3::Y * 0.1, Vec3::Y, &[(0.0, 0.2), (0.14, 0.2), (0.26, 0.09), (0.28, 0.0)], 14);
    c.moving(Motion::Still);
}

/// A missile lying along the body, nose forward.
pub(super) fn slung(c: &mut Clay, at: Vec3, l: f32, r: f32, nose: Vec3) {
    c.bevel = 0.0;
    missile(c, at, Vec3::Z, l, r, rgb(0.72, 0.73, 0.72), nose);
}

/// The fighter: canards, a cranked wing, two engines side by side under leaning fins.
pub(super) fn eu_fighter(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.24;
    c.bevel = 0.05;
    c.paint(grey());
    hull(
        c,
        &[
            (3.35, 0.03, 0.92, 0.98),
            (2.75, 0.2, 0.78, 1.12),
            (1.7, 0.38, 0.7, 1.34),
            (0.4, 0.62, 0.66, 1.42),
            (-1.4, 0.7, 0.68, 1.34),
            (-2.5, 0.62, 0.74, 1.2),
        ],
        0.5,
    );
    canopy(
        c,
        &[(2.3, 0.1, 1.12, 1.2), (1.9, 0.24, 1.15, 1.5), (1.25, 0.26, 1.24, 1.62), (0.45, 0.14, 1.36, 1.5)],
        &[(1.85, 0.255, 1.2, 1.53), (1.1, 0.265, 1.3, 1.615)],
        dark(),
    );
    c.both(|c| {
        // Intakes: a slanted lip either side with dark behind it.
        c.paint(pale());
        c.loft(
            &[v(0.42, 0.7, 1.35), v(0.95, 0.74, 1.15), v(0.95, 1.18, 1.3), v(0.42, 1.26, 1.5)],
            &[v(0.42, 0.68, -1.2), v(1.0, 0.76, -1.2), v(0.95, 1.2, -1.2), v(0.42, 1.34, -1.2)],
        );
        c.paint(rgb(0.03, 0.03, 0.035));
        c.loft(
            &[v(0.5, 0.77, 1.352), v(0.88, 0.8, 1.2), v(0.88, 1.13, 1.31), v(0.5, 1.19, 1.46)],
            &[v(0.5, 0.77, 1.2), v(0.88, 0.8, 1.05), v(0.88, 1.13, 1.16), v(0.5, 1.19, 1.31)],
        );
        // The wing, in two panels, a dark leading edge and a team patch before the tip.
        c.paint(grey());
        wing(c, (0.8, 1.0, 1.15, -2.0), (1.45, 0.99, 0.05, -1.95), 0.2);
        c.paint(pale());
        wing(c, (1.44, 0.99, 0.02, -1.9), (2.05, 0.97, -0.85, -1.75), 0.13);
        c.team();
        c.set(v(1.62, 1.045, -1.12), turn(0.0, 0.0, -0.04), |c| {
            c.plan(0.0, 0.03, 0.0, &[(-0.16, 0.6), (0.2, 0.08), (0.24, -0.4), (-0.16, -0.46)])
        });
        c.paint(slate());
        wing(c, (0.45, 1.2, 2.0, 1.4), (1.1, 1.22, 1.45, 1.18), 0.09);
        // Tailplane and fin.
        c.paint(grey());
        wing(c, (0.72, 0.96, -1.9, -2.95), (1.55, 0.95, -2.55, -3.1), 0.1);
        fin(c, (0.62, 1.2), 0.42, 1.05, (-1.25, -2.5), (-2.05, -2.65), 0.12);
        c.team();
        fin(c, (1.0, 1.98), 0.42, 0.22, (-1.88, -2.64), (-2.05, -2.68), 0.1);
        c.paint(orange());
        c.set(v(0.36, 1.4, -0.55), FLAT, |c| c.mark(&[(-0.03, 0.7), (0.03, 0.7), (0.03, -0.7), (-0.03, -0.7)]));
        exhaust(c, v(0.33, 0.98, -2.45), 0.28);
        // Two missiles a side.
        for (x, z) in [(1.15, -0.95), (1.62, -1.35)] {
            gunmetal(c).cuboid(v(x, 0.9, z + 0.35), v(0.06, 0.1, 0.5));
            slung(c, v(x, 0.78, z - 0.3), 1.35, 0.075, orange());
            c.tube(v(x, 0.78, z + 1.05));
            c.bevel = 0.05;
        }
        leg(c, v(0.72, 0.8, -0.9), 0.24, pale());
    });
    leg(c, v(0.0, 0.8, 1.85), 0.18, pale());
    c.paint(slate());
    grille(c, v(0.0, 1.4, -1.0), 0.4, 0.7, 5, dark());
    gunmetal(c).rod(v(0.0, 0.95, 3.3), v(0.0, 0.95, 3.7), 0.018, 5);
    let mut f = finish();
    (f.dusty, f.grain) = (0.08, 0.8);
    f
}

/// The bomber: a long flat dart, dark on top, its bomb bay lit orange underneath.
pub(super) fn eu_bomber(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.24;
    c.bevel = 0.05;
    c.paint(slate());
    hull(
        c,
        &[
            (4.0, 0.03, 0.9, 0.95),
            (3.0, 0.22, 0.8, 1.08),
            (1.6, 0.42, 0.72, 1.28),
            (-0.6, 0.66, 0.7, 1.36),
            (-2.6, 0.6, 0.76, 1.2),
        ],
        0.42,
    );
    canopy(
        c,
        &[(2.75, 0.06, 1.06, 1.12), (2.3, 0.2, 1.1, 1.32), (1.5, 0.12, 1.24, 1.38)],
        &[(2.2, 0.205, 1.12, 1.33)],
        dark(),
    );
    c.paint(rgb(0.09, 0.095, 0.1));
    c.slab(-0.07, 0.07, &[(1.55, 1.25), (1.2, 1.42), (-2.3, 1.36), (-2.75, 1.1), (-2.75, 1.0), (1.5, 1.0)]);
    c.both(|c| {
        // One long chine that runs out into the wing.
        c.paint(slate());
        wing(c, (0.18, 0.95, 3.2, -2.6), (0.95, 0.95, 0.85, -2.55), 0.16);
        c.paint(slate() * 1.25);
        wing(c, (0.94, 0.95, 0.88, -2.55), (2.05, 0.93, -1.55, -2.45), 0.15);
        c.paint(orange());
        c.set(v(1.5, 1.012, -2.2), turn(0.03, 0.0, 0.0), |c| {
            c.mark(&[(-0.5, 0.03), (0.42, 0.03), (0.42, -0.03), (-0.5, -0.03)])
        });
        c.team();
        c.set(v(1.22, 1.0, -1.35), FLAT, |c| {
            c.plan(0.0, 0.035, 0.0, &[(-0.2, 1.0), (0.42, -0.25), (0.42, -0.6), (-0.2, -0.6)])
        });
        // Engines in square ducts on the wing, their mouths well back.
        c.paint(grey());
        c.loft(
            &[v(0.52, 0.98, 0.35), v(1.0, 0.98, 0.1), v(0.94, 1.24, 0.0), v(0.56, 1.36, 0.1)],
            &[v(0.5, 0.96, -2.7), v(1.02, 0.96, -2.7), v(0.92, 1.24, -2.6), v(0.56, 1.28, -2.6)],
        );
        c.paint(rgb(0.03, 0.03, 0.035));
        c.loft(
            &[v(0.59, 1.03, 0.33), v(0.93, 1.03, 0.14), v(0.89, 1.19, 0.05), v(0.61, 1.28, 0.14)],
            &[v(0.59, 1.03, 0.1), v(0.93, 1.03, 0.0), v(0.89, 1.19, -0.1), v(0.61, 1.28, 0.0)],
        );
        gunmetal(c).cuboid(v(0.76, 1.1, -2.72), v(0.46, 0.24, 0.16));
        c.glow().cuboid(v(0.76, 1.1, -2.8), v(0.34, 0.1, 0.02));
        c.paint(slate());
        fin(c, (1.08, 1.0), -0.35, 0.95, (-1.55, -2.65), (-2.25, -2.75), 0.1);
        c.team();
        fin(c, (0.84, 1.68), -0.35, 0.22, (-2.08, -2.72), (-2.28, -2.76), 0.09);
        leg(c, v(0.62, 0.8, -1.2), 0.24, grey());
    });
    leg(c, v(0.0, 0.8, 2.1), 0.18, grey());
    c.paint(orange());
    c.set(v(0.0, 0.69, -0.4), FLAT, |c| c.cuboid(Vec3::ZERO, v(0.5, 0.03, 1.7)));
    gunmetal(c).rod(v(0.0, 0.925, 3.95), v(0.0, 0.925, 4.35), 0.016, 5);
    let mut f = finish();
    (f.dusty, f.grain) = (0.05, 0.7);
    f
}

/// The stealth helicopter: all facets, its tail fan inside the boom, its missiles inside too.
pub(super) fn eu_stealth(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.24;
    c.bevel = 0.04;
    let skin = rgb(0.17, 0.19, 0.205);
    c.paint(skin);
    hull(
        c,
        &[
            (2.75, 0.04, 0.72, 0.8),
            (2.0, 0.36, 0.52, 1.05),
            (0.9, 0.6, 0.42, 1.5),
            (-0.7, 0.58, 0.48, 1.55),
            (-1.7, 0.26, 0.8, 1.32),
            (-3.0, 0.15, 0.95, 1.22),
        ],
        0.42,
    );
    canopy(
        c,
        &[(2.12, 0.16, 0.98, 1.08), (1.55, 0.31, 1.05, 1.52), (0.75, 0.34, 1.3, 1.78), (0.15, 0.2, 1.45, 1.66)],
        &[(1.5, 0.32, 1.08, 1.56), (0.7, 0.35, 1.3, 1.79)],
        skin,
    );
    // The engine house and the mast's fairing.
    c.paint(slate());
    hull(c, &[(0.35, 0.3, 1.4, 1.62), (-0.1, 0.46, 1.4, 1.98), (-1.0, 0.42, 1.4, 1.92), (-1.75, 0.2, 1.2, 1.45)], 0.4);
    c.team();
    c.set(v(0.0, 1.95, -0.62), turn(0.0, 0.066, 0.0), |c| {
        c.plan_both(0.0, 0.03, 0.0, &[(0.12, 0.3), (0.2, 0.1), (0.17, -0.42), (0.0, -0.5)])
    });
    c.both(|c| {
        c.paint(rgb(0.03, 0.03, 0.035));
        c.set(v(0.4, 1.66, 0.06), turn(0.5, 0.2, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.22, 0.18, 0.05)));
        // A bay door in each flank under a stub that sheds rain and radar alike.
        c.tube(v(0.7, 0.8, 0.83));
        c.paint(skin * 1.35);
        wing(c, (0.5, 1.02, 0.75, -0.55), (1.35, 0.86, 0.1, -0.5), 0.14);
        c.paint(orange());
        c.set(v(0.95, 1.01, -0.42), turn(0.12, 0.0, -0.18), |c| {
            c.mark(&[(-0.32, 0.025), (0.32, 0.025), (0.32, -0.025), (-0.32, -0.025)])
        });
        c.team();
        wing(c, (1.34, 0.862, 0.14, -0.52), (1.42, 0.846, 0.04, -0.5), 0.1);
        gunmetal(c);
        c.set(v(0.585, 0.95, 0.2), turn(0.0, 0.0, 0.05), |c| c.cuboid(Vec3::ZERO, v(0.03, 0.34, 1.25)));
        // The tail: two fins in a V.
        c.paint(skin);
        fin(c, (0.08, 1.12), 0.75, 1.0, (-2.55, -3.3), (-3.05, -3.5), 0.08);
        leg(c, v(0.5, 0.62, 0.65), 0.2, slate());
    });
    // The fan in its ring at the end of the boom, seen from either side.
    c.paint(slate());
    c.turned(v(-0.13, 1.08, -3.3), Vec3::X, &[(0.0, 0.42), (0.0, 0.52), (0.26, 0.52), (0.26, 0.42), (0.0, 0.42)], 20);
    gunmetal(c);
    for k in 0..5 {
        c.set(v(0.0, 1.08, -3.3), turn(0.0, k as f32 * TAU / 5.0, 0.0), |c| {
            c.cuboid(v(0.0, 0.0, 0.22), v(0.04, 0.09, 0.4))
        });
    }
    leg(c, v(0.0, 0.92, -2.5), 0.15, slate());
    gunmetal(c);
    c.turned(v(0.0, 0.5, 1.95), Vec3::NEG_Y, &[(0.0, 0.17), (0.1, 0.17), (0.18, 0.08)], 12);
    c.rod(v(0.0, 0.42, 2.0), v(0.0, 0.4, 2.55), 0.035, 7);
    c.rod(v(0.0, 1.9, -0.35), v(0.0, 2.22, -0.35), 0.1, 10);
    rotor(c, v(0.0, 2.26, -0.35), 2.12, 5, 0.17, orange(), 1.0);
    let mut f = finish();
    (f.dusty, f.grain) = (0.1, 0.8);
    f
}

/// The Longbow: a narrow gunship, two seats one behind the other, a dome on the mast, missiles
/// under stub wings and a gun that turns under its chin.
pub(super) fn longbow(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.28;
    c.bevel = 0.05;
    c.paint(grey());
    hull(
        c,
        &[
            (3.5, 0.2, 0.95, 1.3),
            (2.9, 0.4, 0.78, 1.5),
            (1.6, 0.52, 0.7, 1.75),
            (-0.6, 0.6, 0.72, 2.0),
            (-1.7, 0.36, 1.1, 1.95),
            (-4.1, 0.16, 1.5, 1.85),
        ],
        0.45,
    );
    // Two cockpits, stepped.
    canopy(
        c,
        &[(3.05, 0.22, 1.36, 1.52), (2.6, 0.32, 1.4, 1.98), (1.95, 0.33, 1.55, 2.06)],
        &[(2.55, 0.33, 1.42, 2.0)],
        slate(),
    );
    canopy(
        c,
        &[(1.95, 0.3, 1.6, 2.06), (1.6, 0.34, 1.65, 2.42), (0.7, 0.3, 1.8, 2.4)],
        &[(1.55, 0.35, 1.68, 2.44), (1.9, 0.34, 1.6, 2.1)],
        slate(),
    );
    c.paint(slate());
    hull(c, &[(0.75, 0.24, 1.85, 2.3), (0.3, 0.42, 1.85, 2.55), (-1.0, 0.4, 1.85, 2.5), (-1.9, 0.16, 1.75, 2.05)], 0.4);
    grille(c, v(0.0, 2.5, -0.65), 0.5, 0.6, 5, dark());
    c.team();
    c.set(v(0.0, 2.0, -2.35), turn(0.0, 0.05, 0.0), |c| c.cuboid(v(0.0, -0.04, 0.0), v(0.3, 0.06, 1.5)));
    c.both(|c| {
        // Engines on the shoulders.
        c.paint(pale());
        c.turned(v(0.66, 2.05, 0.55), Vec3::NEG_Z, &[(0.0, 0.2), (0.12, 0.29), (1.35, 0.29), (1.75, 0.2)], 16);
        c.paint(rgb(0.03, 0.03, 0.035)).turned(v(0.66, 2.05, 0.57), Vec3::NEG_Z, &[(0.0, 0.17), (0.06, 0.17)], 14);
        gunmetal(c).turned(
            v(0.66, 2.05, -1.15),
            v(0.35, 0.15, -1.0),
            &[(0.0, 0.17), (0.32, 0.17), (0.32, 0.12), (0.1, 0.12)],
            12,
        );
        c.paint(orange()).turned(v(0.66, 2.05, 0.2), Vec3::NEG_Z, &[(0.0, 0.3), (0.09, 0.3)], 16);
        // Stub wings with a rack of two and a pod.
        c.paint(grey());
        wing(c, (0.5, 1.38, 0.85, -0.25), (2.0, 1.3, 0.5, -0.2), 0.2);
        c.team();
        c.set(v(1.45, 1.42, 0.2), turn(0.0, 0.0, -0.05), |c| c.cuboid(v(0.0, 0.0, 0.0), v(0.8, 0.05, 0.42)));
        gunmetal(c).cuboid(v(1.75, 1.2, 0.15), v(0.5, 0.08, 0.7));
        for x in [1.58, 1.92] {
            slung(c, v(x, 1.03, -0.45), 1.35, 0.1, orange());
            c.tube(v(x, 1.03, 0.9));
        }
        c.bevel = 0.05;
        c.paint(slate());
        c.turned(v(1.05, 1.08, -0.4), Vec3::Z, &[(0.0, 0.2), (0.05, 0.23), (1.05, 0.23), (1.15, 0.19)], 14);
        c.paint(dark());
        for k in 0..6 {
            let (s, z) = (k as f32 * TAU / 6.0).sin_cos();
            c.turned(v(1.05 + s * 0.12, 1.08 + z * 0.12, 0.74), Vec3::Z, &[(0.0, 0.045), (0.03, 0.045)], 7);
        }
        // Tailplane, and the wheels on their struts.
        c.paint(grey());
        wing(c, (0.1, 1.72, -3.5, -4.05), (1.1, 1.72, -3.65, -4.05), 0.1);
        c.paint(orange());
        c.cuboid(v(1.12, 1.72, -3.85), v(0.06, 0.3, 0.5));
        leg(c, v(0.62, 1.0, 1.3), 0.26, slate());
        gunmetal(c).rod(v(0.62, 0.9, 1.3), v(0.4, 1.1, 0.7), 0.04, 6);
        headlight(c, v(0.3, 1.08, 3.35), 0.07, slate());
    });
    c.paint(grey());
    c.slab(-0.07, 0.07, &[(-3.3, 1.75), (-4.0, 1.6), (-4.55, 2.95), (-4.15, 2.95)]);
    c.team();
    c.slab(-0.08, 0.08, &[(-4.02, 2.62), (-4.42, 2.62), (-4.56, 2.97), (-4.14, 2.97)]);
    leg(c, v(0.0, 1.5, -3.75), 0.18, slate());
    // The tail rotor stands beside the fin.
    gunmetal(c).rod(v(0.0, 2.45, -4.2), v(0.26, 2.45, -4.2), 0.06, 8);
    for k in 0..4 {
        c.set(v(0.26, 2.45, -4.2), turn(0.0, k as f32 * TAU / 4.0 + 0.4, 0.0), |c| {
            c.metal(rgb(0.15, 0.15, 0.155)).cuboid(v(0.0, 0.0, 0.38), v(0.03, 0.12, 0.7));
            c.metal(orange()).cuboid(v(0.0, 0.0, 0.7), v(0.035, 0.12, 0.1));
        });
    }
    // The mast, the rotor and the dome above it.
    gunmetal(c).rod(v(0.0, 2.45, 0.0), v(0.0, 2.95, 0.0), 0.12, 10);
    rotor(c, v(0.0, 2.9, 0.0), 3.3, 4, 0.24, orange(), 1.0);
    c.paint(pale());
    c.turned(v(0.0, 3.05, 0.0), Vec3::Y, &[(0.0, 0.14), (0.06, 0.4), (0.24, 0.42), (0.36, 0.28), (0.4, 0.0)], 18);
    // Sights in the nose, and the gun.
    c.paint(dark());
    c.turned(v(0.0, 1.24, 3.45), Vec3::Z, &[(0.0, 0.17), (0.14, 0.17), (0.22, 0.1)], 14);
    glass(c).cuboid(v(0.0, 1.2, 3.66), v(0.16, 0.12, 0.06));
    let ring = v(0.0, 0.72, 2.35);
    c.moving(Motion::Turret(ring));
    c.paint(slate()).turned(ring + Vec3::Y * 0.06, Vec3::NEG_Y, &[(0.0, 0.26), (0.14, 0.26), (0.24, 0.16)], 14);
    gunmetal(c);
    c.cuboid(ring + v(0.0, -0.17, 0.1), v(0.2, 0.18, 0.5));
    c.muzzle(ring + v(0.0, -0.17, 1.25));
    for s in [-0.05, 0.05] {
        c.rod(ring + v(s, -0.17, 0.3), ring + v(s, -0.17, 1.25), 0.035, 7);
    }
    hoop(c, ring + v(0.0, -0.17, 1.05), Vec3::Z, 0.1, 0.06);
    c.moving(Motion::Still);
    let mut f = finish();
    (f.dusty, f.grain) = (0.16, 0.9);
    f
}

/// The fighter of the APA: a blunt mouth with a cone in it, swept wings, one tall fin, red.
pub(super) fn apa_fighter(c: &mut Clay) -> Finish {
    use apa::*;
    c.speck = 0.24;
    c.bevel = 0.05;
    c.paint(steel());
    let barrel =
        [(0.0, 0.42), (0.05, 0.5), (0.9, 0.6), (2.6, 0.64), (4.4, 0.58), (5.3, 0.46), (5.3, 0.36), (5.0, 0.34)];
    c.turned(v(0.0, 1.02, 2.65), Vec3::NEG_Z, &barrel, 22);
    c.paint(red());
    c.turned(
        v(0.0, 1.02, 2.68),
        Vec3::NEG_Z,
        &[(0.0, 0.41), (-0.02, 0.45), (0.06, 0.515), (0.26, 0.55), (0.26, 0.5), (0.0, 0.41)],
        22,
    );
    c.paint(rgb(0.03, 0.03, 0.03)).turned(v(0.0, 1.02, 2.5), Vec3::NEG_Z, &[(0.0, 0.42), (0.05, 0.42)], 18);
    c.paint(bone());
    c.turned(v(0.0, 1.02, 2.45), Vec3::Z, &[(0.0, 0.27), (0.3, 0.19), (0.68, 0.0)], 16);
    // Bolted bands round the barrel.
    c.paint(deep());
    for z in [1.35, 0.1, -1.35] {
        hoop(c, v(0.0, 1.02, z), Vec3::Z, 0.645, 0.12);
    }
    canopy(
        c,
        &[(1.95, 0.12, 1.5, 1.58), (1.55, 0.27, 1.45, 1.9), (0.85, 0.28, 1.5, 1.98), (0.1, 0.18, 1.5, 1.78)],
        &[(1.5, 0.28, 1.46, 1.92), (0.8, 0.29, 1.5, 1.99)],
        deep(),
    );
    c.paint(deep());
    c.slab(-0.14, 0.14, &[(0.25, 1.5), (0.1, 1.84), (-1.6, 1.74), (-2.3, 1.5)]);
    exhaust(c, v(0.0, 1.02, -2.5), 0.42);
    // A tall fin with a square tip.
    c.paint(steel());
    fin(c, (0.0, 1.5), 0.0, 1.3, (-1.0, -2.55), (-2.0, -2.85), 0.15);
    c.team();
    fin(c, (0.0, 2.45), 0.0, 0.3, (-1.76, -2.8), (-1.98, -2.86), 0.16);
    c.both(|c| {
        c.paint(steel());
        wing(c, (0.5, 0.98, 1.0, -1.35), (1.98, 0.9, -0.95, -1.85), 0.19);
        c.paint(deep());
        wing(c, (1.96, 0.9, -0.8, -1.9), (2.07, 0.9, -0.95, -1.9), 0.16);
        c.team();
        c.set(v(1.28, 1.035, -0.72), turn(0.0, 0.0, -0.09), |c| {
            c.plan(0.0, 0.035, 0.0, &[(-0.24, 0.5), (0.26, -0.18), (0.26, -0.62), (-0.24, -0.5)])
        });
        c.paint(red());
        c.set(v(0.92, 1.09, -0.95), turn(0.0, 0.0, -0.09), |c| {
            c.mark(&[(-0.05, 0.6), (0.05, 0.6), (0.05, -0.36), (-0.05, -0.36)])
        });
        // Fences on the wing, a tailplane, a ventral strake.
        c.paint(deep());
        c.slab(1.58, 1.61, &[(-0.35, 1.0), (-0.4, 1.12), (-1.3, 1.1), (-1.35, 0.98)]);
        c.paint(steel());
        wing(c, (0.42, 1.05, -1.95, -2.75), (1.35, 1.05, -2.55, -2.95), 0.11);
        // One big missile a side.
        gunmetal(c).cuboid(v(1.2, 0.86, -0.45), v(0.08, 0.14, 0.7));
        slung(c, v(1.2, 0.68, -1.15), 1.95, 0.125, red());
        c.tube(v(1.2, 0.68, 0.8));
        c.bevel = 0.05;
        leg(c, v(0.68, 0.9, -0.55), 0.26, deep());
        c.paint(deep()).rod(v(0.68, 0.7, -0.55), v(0.4, 0.8, -0.3), 0.04, 6);
        // The cannon at the root of the wing.
        gunmetal(c).rod(v(0.62, 0.95, 0.85), v(0.62, 0.95, 1.75), 0.045, 7);
    });
    leg(c, v(0.0, 0.7, 1.75), 0.2, deep());
    let mut f = finish();
    (f.dusty, f.grain) = (0.14, 1.0);
    f
}

/// The transport: a slab-sided hold under two great rotors on stout arms, a glazed nose, a ramp
/// behind, a twin gun under the chin.
pub(super) fn apa_transport(c: &mut Clay) -> Finish {
    use apa::*;
    c.speck = 0.4;
    c.bevel = 0.08;
    c.paint(steel());
    hull(
        c,
        &[
            (5.2, 0.7, 1.0, 2.1),
            (4.4, 1.25, 0.72, 3.0),
            (3.0, 1.5, 0.62, 3.5),
            (-3.0, 1.5, 0.62, 3.5),
            (-4.3, 1.2, 1.6, 3.4),
            (-6.0, 0.55, 2.5, 3.2),
        ],
        0.5,
    );
    // The nose: a chin of panes and a windscreen above.
    canopy(
        c,
        &[(5.3, 0.6, 1.55, 2.0), (4.75, 1.08, 1.6, 2.92), (4.0, 1.18, 2.2, 3.28)],
        &[(4.95, 0.93, 1.6, 2.62), (4.35, 1.2, 1.9, 3.16)],
        deep(),
    );
    for x in [-0.4, 0.4] {
        c.paint(deep()).rod(v(x * 0.85, 2.0, 5.32), v(x * 1.3, 3.25, 4.05), 0.045, 5);
    }
    // Hoops of bolts round the hold, and the roof's walkway.
    c.paint(deep());
    for z in [2.6, 0.9, -0.9, -2.6] {
        c.both(|c| {
            c.slab(1.46, 1.58, &[(z - 0.14, 1.1), (z + 0.14, 1.1), (z + 0.14, 3.0), (z - 0.14, 3.0)]);
            c.paint(red());
            for y in [1.3, 2.05, 2.8] {
                c.turned(v(1.58, y, z), Vec3::X, &[(0.0, 0.06), (0.04, 0.04)], 6);
            }
            c.paint(deep());
        });
    }
    c.cuboid(v(0.0, 3.53, -0.6), v(1.1, 0.12, 5.6));
    c.team();
    c.cuboid(v(0.0, 3.6, 1.6), v(0.9, 0.08, 1.7));
    c.cuboid(v(0.0, 3.6, -2.5), v(0.9, 0.08, 1.4));
    grille(c, v(0.0, 3.6, -0.55), 0.9, 1.4, 7, deep());
    let hub = 3.55;
    for (s, dir) in [(1.0f32, 1.0), (-1.0, -1.0)] {
        // The arm, braced from below, and the engine at the end of it.
        c.paint(steel());
        c.loft(
            &[v(s * 1.2, 3.0, 0.75), v(s * 1.2, 3.0, -0.95), v(s * 1.2, 3.55, -0.8), v(s * 1.2, 3.55, 0.6)],
            &[v(s * hub, 3.3, 0.5), v(s * hub, 3.3, -0.7), v(s * hub, 3.65, -0.6), v(s * hub, 3.65, 0.4)],
        );
        c.paint(red());
        c.cuboid(v(s * 2.35, 3.63, -0.1), v(0.24, 0.1, 1.15));
        gunmetal(c);
        c.rod(v(s * 1.45, 1.5, -0.1), v(s * 3.1, 3.3, -0.1), 0.09, 8);
        c.paint(deep());
        let engine = [(0.0, 0.4), (0.12, 0.55), (0.7, 0.62), (2.3, 0.58), (2.9, 0.36)];
        c.turned(v(s * hub, 3.55, 1.35), Vec3::NEG_Z, &engine, 18);
        c.paint(red()).turned(
            v(s * hub, 3.55, 1.38),
            Vec3::NEG_Z,
            &[(0.0, 0.33), (-0.03, 0.4), (0.13, 0.565), (0.13, 0.5), (0.0, 0.33)],
            18,
        );
        c.paint(rgb(0.03, 0.03, 0.03)).turned(v(s * hub, 3.55, 1.3), Vec3::NEG_Z, &[(0.0, 0.36), (0.04, 0.36)], 14);
        exhaust(c, v(s * hub, 3.55, -1.5), 0.32);
        c.team();
        c.cuboid(v(s * hub, 4.13, -0.75), v(0.5, 0.08, 0.7));
        gunmetal(c).rod(v(s * hub, 4.0, -0.05), v(s * hub, 4.6, -0.05), 0.17, 12);
        rotor(c, v(s * hub, 4.62, -0.05), 3.45, 5, 0.36, red(), dir);
    }
    // The tail: a high plane with a fin at each end.
    c.paint(steel());
    c.both(|c| {
        wing(c, (0.2, 3.1, -4.9, -6.2), (2.1, 3.15, -5.3, -6.2), 0.2);
        c.paint(deep());
        c.slab(2.06, 2.2, &[(-5.0, 2.7), (-6.2, 2.7), (-6.5, 4.3), (-5.8, 4.3)]);
        c.team();
        c.slab(2.04, 2.22, &[(-5.62, 3.85), (-6.42, 3.85), (-6.51, 4.32), (-5.79, 4.32)]);
        c.paint(steel());
    });
    // The ramp's seams and its hazard edge.
    c.paint(deep());
    c.set(v(0.0, 1.15, -3.72), turn(0.0, 0.67, 0.0), |c| {
        c.cuboid(v(0.0, -0.03, 0.0), v(2.1, 0.09, 1.7));
        for x in [-0.7, 0.0, 0.7] {
            c.cuboid(v(x, -0.1, 0.0), v(0.1, 0.1, 1.6));
        }
    });
    c.both(|c| {
        // Doors, windows, sponsons with the wheels in them.
        c.paint(deep()).cuboid(v(1.51, 1.95, 1.75), v(0.08, 1.7, 1.15));
        glass(c).cuboid(v(1.56, 2.35, 1.75), v(0.04, 0.45, 0.6));
        for z in [0.0, -1.75] {
            glass(c).cuboid(v(1.52, 2.4, z), v(0.05, 0.42, 0.62));
        }
        c.paint(steel());
        c.slab(1.35, 1.95, &[(2.5, 0.7), (2.0, 1.15), (-2.0, 1.2), (-2.7, 0.8), (-2.4, 0.5), (2.2, 0.5)]);
        c.paint(red()).cuboid(v(1.96, 0.88, -0.1), v(0.04, 0.16, 2.8));
        for z in [1.7, -1.7] {
            leg(c, v(1.7, 0.7, z), 0.36, deep());
        }
        headlight(c, v(0.5, 1.2, 5.05), 0.12, deep());
    });
    let ring = v(0.0, 0.78, 3.9);
    c.moving(Motion::Turret(ring));
    c.paint(deep()).turned(ring + Vec3::Y * 0.05, Vec3::NEG_Y, &[(0.0, 0.42), (0.16, 0.42), (0.34, 0.24)], 16);
    gunmetal(c).cuboid(ring + v(0.0, -0.2, 0.2), v(0.42, 0.26, 0.7));
    for s in [-0.12, 0.12] {
        c.muzzle(ring + v(s, -0.2, 1.82));
        c.rod(ring + v(s, -0.2, 0.5), ring + v(s, -0.2, 1.75), 0.055, 8);
        c.turned(ring + v(s, -0.2, 1.6), Vec3::Z, &[(0.0, 0.08), (0.22, 0.08)], 8);
    }
    c.moving(Motion::Still);
    let mut f = finish();
    (f.dusty, f.grain) = (0.2, 1.0);
    f
}

/// The bomber of the APA: a fat round body with a glazed nose, wide wings with two engines
/// buried in each root, bombs in a row under them.
pub(super) fn apa_bomber(c: &mut Clay) -> Finish {
    use apa::*;
    c.speck = 0.28;
    c.bevel = 0.05;
    c.paint(steel());
    let barrel =
        [(0.0, 0.1), (0.12, 0.34), (0.6, 0.56), (1.6, 0.64), (4.0, 0.6), (5.6, 0.36), (6.5, 0.18), (6.6, 0.05)];
    c.turned(v(0.0, 1.15, 3.2), Vec3::NEG_Z, &barrel, 22);
    glass(c).turned(v(0.0, 1.15, 3.23), Vec3::NEG_Z, &[(0.0, 0.08), (0.12, 0.35), (0.6, 0.575)], 16);
    c.paint(deep());
    for k in 0..6 {
        let (s, z) = (k as f32 * TAU / 6.0).sin_cos();
        c.wire(
            &[v(s * 0.1, 1.15 + z * 0.1, 3.22), v(s * 0.37, 1.15 + z * 0.37, 3.07), v(s * 0.59, 1.15 + z * 0.59, 2.6)],
            0.03,
            4,
        );
    }
    for (z, r) in [(2.45, 0.59), (1.0, 0.655), (-0.8, 0.625), (-2.0, 0.47)] {
        hoop(c, v(0.0, 1.15, z), Vec3::Z, r, 0.12);
    }
    canopy(
        c,
        &[(2.3, 0.18, 1.6, 1.72), (1.95, 0.3, 1.6, 2.0), (1.3, 0.3, 1.6, 2.02), (0.7, 0.16, 1.6, 1.8)],
        &[(1.9, 0.31, 1.62, 2.02), (1.35, 0.31, 1.62, 2.04)],
        deep(),
    );
    c.both(|c| {
        c.paint(steel());
        wing(c, (0.45, 1.1, 1.35, -1.25), (1.45, 1.05, 0.55, -1.25), 0.42);
        wing(c, (1.4, 1.05, 0.55, -1.22), (3.4, 1.0, -0.95, -1.75), 0.2);
        c.team();
        c.set(v(2.35, 1.12, -0.7), turn(0.0, 0.0, -0.04), |c| {
            c.plan(0.0, 0.035, 0.0, &[(-0.35, 0.42), (0.35, -0.12), (0.35, -0.6), (-0.35, -0.42)])
        });
        c.paint(red());
        wing(c, (3.36, 1.0, -0.85, -1.8), (3.5, 1.0, -1.0, -1.8), 0.17);
        for x in [0.82, 1.24] {
            c.paint(steel()).turned(
                v(x, 1.12, 1.35),
                Vec3::NEG_Z,
                &[(0.0, 0.18), (0.05, 0.22), (0.9, 0.24), (2.6, 0.21)],
                14,
            );
            c.paint(red()).turned(v(x, 1.12, 1.2), Vec3::NEG_Z, &[(0.0, 0.232), (0.12, 0.24)], 14);
            c.paint(rgb(0.03, 0.03, 0.03)).turned(v(x, 1.12, 1.37), Vec3::NEG_Z, &[(0.0, 0.16), (0.05, 0.16)], 12);
            exhaust(c, v(x, 1.12, -1.15), 0.21);
        }
        for x in [1.75, 2.15, 2.55] {
            slung(c, v(x, 0.78, -1.1 - (x - 1.75) * 0.6), 1.05, 0.14, red());
        }
        c.bevel = 0.05;
        c.paint(steel());
        wing(c, (0.15, 1.3, -2.35, -3.1), (1.4, 1.35, -2.95, -3.4), 0.12);
        leg(c, v(0.95, 0.9, -0.3), 0.27, deep());
    });
    c.paint(steel());
    fin(c, (0.0, 1.45), 0.0, 1.5, (-1.7, -3.1), (-2.8, -3.4), 0.15);
    c.team();
    fin(c, (0.0, 2.55), 0.0, 0.42, (-2.5, -3.32), (-2.8, -3.41), 0.16);
    leg(c, v(0.0, 0.8, 2.1), 0.2, deep());
    gunmetal(c).rod(v(-0.05, 1.15, -3.3), v(-0.05, 1.18, -3.85), 0.035, 6);
    Finish { dusty: 0.14, grain: 1.0, ..finish() }
}
