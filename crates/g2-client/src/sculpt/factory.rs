//! Factories. Modelled at the size they are drawn, front toward `+Z`.
//!
//! * EU war factory: an assembly hall on portal frames that show outside, a deep lit bay with
//!   its door half up, a control tower at the back corner and a yard with a jib crane.

use super::*;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The outline `(x, y)` seen from the front, from `z0` to `z1`.
pub(super) fn bay(c: &mut Clay, z0: f32, z1: f32, outline: &[(f32, f32)]) {
    let ring = |z: f32| outline.iter().map(|&(x, y)| v(x, y, z)).collect::<Vec<_>>();
    c.loft(&ring(z0), &ring(z1));
}

/// A guard rail along `path`: posts, a top rail and a knee rail, `h` high.
pub(super) fn rail(c: &mut Clay, path: &[Vec3], h: f32) {
    for w in path.windows(2) {
        let n = (w[0].distance(w[1]) / 1.6).ceil().max(1.0) as usize;
        for k in 0..=n {
            let p = w[0].lerp(w[1], k as f32 / n as f32);
            c.rod(p, p + Vec3::Y * h, 0.045, 4);
        }
        for y in [h, h * 0.5] {
            c.rod(w[0] + Vec3::Y * y, w[1] + Vec3::Y * y, 0.045, 4);
        }
    }
}

/// A big roof ventilator: a flared ring with turning blades under its guard.
pub(super) fn ventilator(c: &mut Clay, at: Vec3, r: f32, tint: Vec3) {
    c.paint(tint);
    let ring =
        [(0.0, r * 1.18), (0.18, r * 1.15), (0.5, r * 1.04), (0.62, r * 1.08), (0.64, r * 0.96), (0.25, r * 0.94)];
    c.turned(at, Vec3::Y, &ring, 28);
    c.matte(rgb(0.03, 0.03, 0.03));
    c.turned(at, Vec3::Y, &[(0.2, r * 0.95), (0.21, r * 0.95)], 20);
    c.moving(Motion::Spin { pivot: at, rate: 3.0 });
    c.metal(rgb(0.33, 0.34, 0.36));
    for k in 0..6 {
        c.set(at + Vec3::Y * 0.42, Quat::from_rotation_y(k as f32 * TAU / 6.0), |c| {
            c.set(v(0.0, 0.0, r * 0.52), Quat::from_rotation_z(0.5), |c| {
                c.cuboid(Vec3::ZERO, v(r * 0.34, 0.03, r * 0.78))
            });
        });
    }
    c.turned(at + Vec3::Y * 0.32, Vec3::Y, &[(0.0, r * 0.2), (0.2, r * 0.18), (0.24, r * 0.08)], 12);
    c.moving(Motion::Still);
    c.metal(rgb(0.16, 0.16, 0.17));
    for k in 0..2 {
        c.set(at + Vec3::Y * 0.64, Quat::from_rotation_y(k as f32 * PI / 2.0 + 0.4), |c| {
            c.cuboid(Vec3::ZERO, v(0.07, 0.05, r * 2.0))
        });
    }
}

/// A box of roof plant: louvred sides, a fan on top, feet.
pub(super) fn chiller(c: &mut Clay, at: Vec3, size: Vec3, tint: Vec3) {
    c.paint(tint);
    c.cuboid(at + Vec3::Y * (size.y / 2.0 + 0.12), size);
    c.metal(rgb(0.15, 0.15, 0.16));
    for k in 0..4 {
        let y = at.y + 0.3 + k as f32 * (size.y - 0.3) / 4.0;
        c.cuboid(v(at.x, y, at.z), v(size.x + 0.05, 0.07, size.z * 0.8));
        c.cuboid(v(at.x, y, at.z), v(size.x * 0.8, 0.07, size.z + 0.05));
    }
    c.turned(
        at + Vec3::Y * (size.y + 0.12),
        Vec3::Y,
        &[(0.0, size.z * 0.36), (0.1, size.z * 0.34), (0.1, size.z * 0.28), (0.02, size.z * 0.27)],
        14,
    );
}

/// A lamp on a post, lit downward.
pub(super) fn lamp(c: &mut Clay, at: Vec3, h: f32) {
    c.metal(rgb(0.16, 0.17, 0.18));
    c.turned(at, Vec3::Y, &[(0.0, 0.16), (0.12, 0.14), (0.14, 0.06), (h, 0.05)], 8);
    c.cuboid(at + v(0.0, h, 0.2), v(0.28, 0.1, 0.6));
    c.glow();
    c.cuboid(at + v(0.0, h - 0.06, 0.25), v(0.2, 0.05, 0.42));
}

pub(super) fn eu_war_factory(c: &mut Clay) -> Finish {
    c.speck = 0.9;
    let grey = rgb(0.52, 0.55, 0.57);
    let pale = rgb(0.68, 0.70, 0.70);
    let slate = rgb(0.25, 0.28, 0.30);
    let dark = rgb(0.13, 0.14, 0.15);
    let orange = rgb(0.88, 0.45, 0.07);
    let yellow = rgb(0.85, 0.62, 0.10);
    let white = rgb(0.80, 0.80, 0.77);
    let glass = rgb(0.10, 0.20, 0.25);
    let flat = Quat::IDENTITY;
    // Turns a mark on the ground into one on a wall facing +Z.
    let upright = Quat::from_rotation_x(PI / 2.0);

    // The ground: a slab with cut corners, a darker drive out of the bay, painted lines.
    c.bevel = 0.08;
    c.stuff(Slot::Concrete, Vec3::ONE, 0.3);
    c.plan(
        0.0,
        0.32,
        0.06,
        &[(-9.1, -7.9), (-7.9, -9.1), (7.9, -9.1), (9.1, -7.9), (9.1, 7.9), (7.9, 9.1), (-7.9, 9.1), (-9.1, 7.9)],
    );
    c.bevel = 0.02;
    c.stuff(Slot::Concrete, Vec3::splat(0.62), 0.0);
    c.tapered(0.3, [-6.2, 2.2, 3.0, 9.2], 0.35, [-6.2, 2.2, 3.0, 9.14]);
    c.set(Vec3::Y * 0.35, flat, |c| {
        c.paint(yellow);
        for x in [-6.0, 1.8] {
            c.mark(&[(x, 5.9), (x + 0.2, 5.9), (x + 0.2, 9.05), (x, 9.05)]);
        }
        for k in 0..4 {
            let z = 6.0 + k as f32 * 0.8;
            c.mark(&[(-2.08, z), (-1.92, z), (-1.92, z + 0.45), (-2.08, z + 0.45)]);
        }
        // Keep-clear stripes across the foot of the ramp.
        for k in 0..9 {
            let x = -5.55 + k as f32 * 0.82;
            c.mark(&[(x, 9.05), (x + 0.4, 9.05), (x + 0.75, 8.6), (x + 0.35, 8.6)]);
        }
        c.paint(white);
        c.set(v(-4.4, 0.0, 7.2), flat, |c| c.stencil("04", 1.3));
        c.set(v(0.1, 0.0, 7.2), flat, |c| {
            c.mark(&[(-0.6, -0.1), (0.0, 0.7), (0.6, -0.1), (0.22, -0.1), (0.22, -0.8), (-0.22, -0.8), (-0.22, -0.1)])
        });
    });

    // The hall: cut shoulders, clad in the EU's siding, on a dark plinth.
    c.bevel = 0.07;
    let (l, r) = (-7.7, 3.5);
    c.paint(dark);
    c.cuboid(v((l + r) / 2.0, 0.7, -2.35), v(r - l + 0.3, 0.8, 10.7));
    c.stuff(Slot::Hull, Vec3::ONE, 0.4);
    let hall = [(l, 0.4), (r, 0.4), (r, 4.9), (r - 1.3, 6.5), (l + 1.3, 6.5), (l, 4.9)];
    bay(c, -7.6, 2.9, &hall);
    // The portal frames, standing proud of walls, shoulders and roof.
    for k in 0..5 {
        let z = -7.35 + k as f32 * 2.42;
        c.paint(if k % 2 == 0 { slate } else { slate * 1.2 });
        for (from, to) in [
            ((l, 0.4), (l, 4.9)),
            ((l, 4.9), (l + 1.3, 6.5)),
            ((l + 1.3, 6.5), (r - 1.3, 6.5)),
            ((r - 1.3, 6.5), (r, 4.9)),
            ((r, 4.9), (r, 0.4)),
        ] {
            let (a, b) = (Vec2::from(from), Vec2::from(to));
            let along = (b - a).normalize();
            let out = Vec2::new(-along.y, along.x);
            let (a, b) = (a - along * 0.06, b + along * 0.06);
            let q = |p: Vec2| (p.x, p.y);
            bay(c, z - 0.24, z + 0.24, &[q(a - out * 0.1), q(b - out * 0.1), q(b + out * 0.3), q(a + out * 0.3)]);
        }
        // An orange shoe at the foot of each.
        c.paint(orange);
        for x in [l - 0.2, r + 0.2] {
            c.cuboid(v(x, 0.62, z), v(0.42, 0.62, 0.62));
        }
    }
    // Between the frames: decking on the flat, sloped glazing on the left shoulder, louvres and
    // pipes on the walls.
    for k in 0..4 {
        let z = -6.14 + k as f32 * 2.42;
        let mid = (l + r) / 2.0;
        c.stuff(Slot::Deck, Vec3::ONE, 0.3);
        c.cuboid(v(mid, 6.55, z), v(8.3, 0.12, 1.8));
        c.paint(orange);
        for s in [-1.0, 1.0] {
            c.cuboid(v(mid + s * 4.2, 6.6, z), v(0.12, 0.2, 1.86));
        }
        for (x, tilt) in [(l + 0.62, 0.888), (r - 0.62, -0.888)] {
            c.set(v(x, 5.74, z), Quat::from_rotation_z(tilt), |c| {
                c.paint(slate);
                c.cuboid(Vec3::ZERO, v(1.7, 0.16, 1.76));
                for p in 0..3 {
                    let lit = scatter(k * 5 + p + if x > 0.0 { 40 } else { 0 }) > 0.62;
                    if lit {
                        c.glow();
                    } else {
                        c.paint(glass);
                    }
                    c.cuboid(v(0.0, 0.09, (p as f32 - 1.0) * 0.56), v(1.45, 0.06, 0.48));
                }
            });
        }
        // Wall panels, a window slit and a louvre.
        for x in [l - 0.02, r + 0.02] {
            c.paint(if k % 2 == 0 { grey } else { pale });
            c.cuboid(v(x, 2.0, z), v(0.16, 1.7, 1.6));
            c.paint(dark);
            c.cuboid(v(x, 3.85, z), v(0.14, 0.9, 1.6));
            if k % 2 == 1 {
                c.glow();
                c.cuboid(v(x, 3.85, z), v(0.18, 0.36, 1.35));
            } else {
                c.metal(rgb(0.24, 0.25, 0.26));
                for p in 0..5 {
                    c.set(v(x, 3.52 + p as f32 * 0.165, z), Quat::from_rotation_z(-0.5 * x.signum()), |c| {
                        c.cuboid(Vec3::ZERO, v(0.22, 0.03, 1.5))
                    });
                }
            }
        }
    }
    // Two roof bays carry the owner's colour, one a chevron.
    c.team();
    c.set(v(-2.1, 6.62, 1.12), flat, |c| {
        c.both(|c| {
            for k in 0..2 {
                let x = 1.2 + k as f32 * 1.5;
                c.mark(&[(x, -0.85), (x + 0.85, -0.85), (x + 0.1, 0.0), (x + 0.85, 0.85), (x, 0.85), (x - 0.75, 0.0)]);
            }
        });
    });

    // The bay: heavy portal pillars leaning in, a lintel, and a lit room behind the door.
    let (dl, dr) = (-6.0, 2.0);
    c.bevel = 0.09;
    for (x, s) in [(dl, -1.0f32), (dr, 1.0)] {
        c.paint(pale);
        let (inner, outer) = (x, x + s * 1.75);
        let side = |a: f32, b: f32| [a.min(b), a.max(b)];
        let (lo, hi) = (side(inner, outer), side(inner, x + s * 1.35));
        c.tapered(0.34, [lo[0], lo[1], 2.6, 6.0], 5.6, [hi[0], hi[1], 2.6, 5.3]);
        // Armoured toe, stripes, a lamp and conduit.
        c.paint(slate);
        c.tapered(0.34, [lo[0] - 0.12, lo[1] + 0.12, 2.6, 6.2], 1.15, [lo[0] - 0.08, lo[1] + 0.08, 2.6, 6.02]);
        let lean = (0.7f32 / 5.26).atan();
        c.set(v(x + s * 0.85, 2.9, 5.67), Quat::from_rotation_x(-lean) * upright, |c| {
            for k in 0..5 {
                c.paint(if k % 2 == 0 { orange } else { dark });
                let z = -0.9 + k as f32 * 0.42;
                c.mark(&[(-0.62, z), (0.62, z - 0.3), (0.62, z + 0.12), (-0.62, z + 0.42)]);
            }
        });
        c.glow();
        c.cuboid(v(x + s * 0.05, 3.2, 4.75), v(0.16, 3.6, 0.16));
        c.metal(rgb(0.2, 0.2, 0.21));
        c.wire(&[v(outer, 0.5, 4.2), v(x + s * 1.62, 5.0, 4.1), v(x + s * 1.2, 5.9, 4.0)], 0.09, 6);
    }
    c.paint(pale);
    c.slab(dl - 1.35, dr + 1.35, &[(2.6, 5.5), (5.35, 5.5), (5.7, 5.8), (5.35, 7.0), (4.6, 7.35), (2.6, 7.35)]);
    c.paint(orange);
    c.slab(dl - 1.4, dr + 1.4, &[(5.3, 5.44), (5.66, 5.7), (5.76, 5.78), (5.38, 5.38)]);
    c.team();
    let lean = (0.35f32 / 1.2).atan();
    c.set(v(-2.0, 6.4, 5.53), Quat::from_rotation_x(-lean) * upright, |c| {
        c.mark(&[(-3.6, -0.42), (3.6, -0.42), (3.2, 0.42), (-3.2, 0.42)]);
    });
    c.paint(white);
    c.set(v(-2.0, 6.4, 5.56), Quat::from_rotation_x(-lean) * upright, |c| c.stencil("04", 0.62));
    // Lamps under and beacons over the lintel.
    for k in 0..4 {
        c.glow();
        c.cuboid(v(-5.0 + k as f32 * 2.0, 5.48, 4.6), v(0.8, 0.07, 0.3));
    }
    for x in [dl - 0.9, dr + 0.9] {
        c.paint(slate);
        c.turned(v(x, 7.33, 4.9), Vec3::Y, &[(0.0, 0.24), (0.1, 0.22), (0.12, 0.14)], 12);
        c.paint(orange * 1.1);
        c.turned(v(x, 7.44, 4.9), Vec3::Y, &[(0.0, 0.15), (0.2, 0.14), (0.28, 0.06), (0.28, 0.0)], 12);
    }
    // Inside: a back wall with racks and light, the floor, and the door's slats rolled half up.
    c.bevel = 0.03;
    c.paint(dark * 1.6);
    c.cuboid(v(-2.0, 2.9, 2.98), v(8.0, 5.2, 0.2));
    for x in [-5.0, -3.0, -1.0, 1.0] {
        c.glow();
        c.cuboid(v(x, 2.6, 3.12), v(1.5, 0.22, 0.08));
        c.paint(slate * 1.3);
        c.cuboid(v(x, 1.2, 3.25), v(1.6, 1.3, 0.45));
        c.metal(rgb(0.3, 0.3, 0.31));
        c.cuboid(v(x, 1.88, 3.27), v(1.7, 0.08, 0.55));
    }
    for k in 0..4 {
        c.paint(if k == 0 { orange } else { grey * 0.8 });
        c.cuboid(v(-2.0, 3.98 + k as f32 * 0.42, 4.05), v(8.0, 0.38, 0.14));
    }

    // Roof plant on the hall: ventilators along the middle, a catwalk, ducts, chillers.
    for z in [-6.1, -3.7, -1.3] {
        ventilator(c, v(-3.5, 6.6, z), 0.86, grey);
    }
    c.bevel = 0.05;
    chiller(c, v(-0.6, 6.6, -6.1), v(1.5, 0.95, 1.4), pale);
    chiller(c, v(-0.6, 6.6, -3.75), v(1.5, 0.95, 1.4), grey);
    c.paint(grey);
    c.cuboid(v(-1.75, 6.95, -4.9), v(0.55, 0.5, 4.0));
    c.cuboid(v(0.95, 6.85, -2.6), v(0.5, 0.42, 5.2));
    c.paint(slate);
    for z in [-4.6, -3.0, -1.4] {
        c.cuboid(v(0.95, 6.85, z), v(0.6, 0.52, 0.14));
    }
    c.metal(rgb(0.24, 0.25, 0.26));
    c.cuboid(v(-5.45, 6.92, -2.4), v(0.8, 0.07, 9.6));
    rail(c, &[v(-5.85, 6.95, 2.3), v(-5.85, 6.95, -7.1)], 0.85);
    rail(c, &[v(-6.9, 7.35, 2.75), v(2.9, 7.35, 2.75)], 0.75);

    // Three stacks up the left wall at the back, banded, joined by a duct.
    for (k, z) in [-7.0, -5.55, -4.1].into_iter().enumerate() {
        let h = 9.4 - k as f32 * 0.7;
        c.paint(grey * 0.95);
        c.turned(
            v(-8.35, 0.32, z),
            Vec3::Y,
            &[
                (0.0, 0.62),
                (0.7, 0.6),
                (0.8, 0.46),
                (h - 1.0, 0.42),
                (h - 0.95, 0.5),
                (h - 0.1, 0.5),
                (h, 0.46),
                (h, 0.36),
                (h - 0.6, 0.34),
            ],
            18,
        );
        c.paint(orange);
        super::yard::hoop(c, v(-8.35, h - 0.35, z), Vec3::Y, 0.52, 0.25);
        c.matte(rgb(0.02, 0.02, 0.02));
        c.turned(v(-8.35, h - 0.35, z), Vec3::Y, &[(0.0, 0.36), (0.02, 0.36)], 14);
        c.metal(rgb(0.18, 0.18, 0.19));
        for y in [2.6, 4.6] {
            c.turned(v(-8.35, y, z), Vec3::Y, &[(0.0, 0.5), (0.12, 0.5)], 14);
            c.rod(v(-8.35, y + 0.06, z), v(-7.6, y + 0.06, z), 0.06, 5);
        }
    }
    c.metal(rgb(0.36, 0.37, 0.38));
    for (y, z0) in [(1.5, 1.8), (1.9, 2.3)] {
        c.wire(&[v(-8.1, 0.3, z0), v(-8.1, y, z0), v(-8.1, y, -3.2)], 0.12, 8);
    }

    // The control tower at the back right: a tapering base, a glazed cab under a visor, a mast.
    c.bevel = 0.08;
    c.stuff(Slot::Hull, Vec3::ONE, 0.4);
    c.tapered(0.32, [3.9, 8.5, -8.5, -3.2], 4.3, [4.05, 8.35, -8.3, -3.4]);
    c.paint(slate);
    c.cuboid(v(6.2, 0.7, -5.85), v(4.8, 0.76, 5.5));
    c.cuboid(v(6.2, 4.35, -5.85), v(4.6, 0.24, 5.2));
    c.stuff(Slot::Deck, Vec3::ONE, 0.3);
    c.cuboid(v(6.2, 4.46, -5.85), v(4.3, 0.1, 4.9));
    c.metal(rgb(0.24, 0.25, 0.26));
    rail(c, &[v(4.1, 4.5, -3.4), v(8.35, 4.5, -3.4), v(8.35, 4.5, -8.2)], 0.8);
    c.paint(pale);
    let eight = |x: f32, z: f32| {
        [
            (x, z * 0.5),
            (x * 0.5, z),
            (-x * 0.5, z),
            (-x, z * 0.5),
            (-x, -z * 0.5),
            (-x * 0.5, -z),
            (x * 0.5, -z),
            (x, -z * 0.5),
        ]
    };
    c.set(v(6.3, 4.4, -6.3), flat, |c| {
        c.plan(0.0, 1.5, 0.12, &eight(1.35, 1.35));
        c.paint(slate);
        c.plan(1.45, 1.7, -0.3, &eight(1.3, 1.3));
        c.bevel = 0.04;
        c.paint(glass);
        c.plan(1.7, 2.65, -0.22, &eight(1.42, 1.42));
        // Lit panes, and the glazing bars.
        let pane = |a: usize| {
            let e = eight(1.53, 1.53);
            (Vec2::from(e[a]), Vec2::from(e[(a + 1) % 8]))
        };
        for a in 0..8 {
            let (p, q) = pane(a);
            c.paint(slate);
            c.rod(v(p.x * 0.95, 1.65, p.y * 0.95), v(p.x * 1.1, 2.7, p.y * 1.1), 0.06, 5);
            if [0, 1, 6].contains(&a) {
                let mid = (p + q) / 2.0;
                c.glow();
                c.set(
                    v(mid.x, 2.18, mid.y),
                    Quat::from_rotation_y(mid.x.atan2(mid.y)) * Quat::from_rotation_x(0.23),
                    |c| {
                        c.cuboid(Vec3::ZERO, v(p.distance(q) * 0.7, 0.55, 0.14));
                    },
                );
            }
        }
        c.bevel = 0.07;
        c.paint(pale);
        c.plan(2.62, 2.85, 0.1, &eight(1.95, 1.95));
        c.paint(orange);
        c.plan(2.84, 2.9, 0.0, &eight(1.5, 1.5));
        c.paint(slate);
        c.plan(2.86, 3.0, 0.1, &eight(1.38, 1.38));
        c.metal(rgb(0.2, 0.2, 0.21));
        c.turned(v(-0.7, 2.95, -0.6), Vec3::Y, &[(0.0, 0.14), (0.2, 0.12), (0.22, 0.06), (2.6, 0.04)], 7);
        c.cuboid(v(-0.7, 4.6, -0.6), v(0.9, 0.06, 0.06));
        c.cuboid(v(-0.7, 5.0, -0.6), v(0.06, 0.06, 0.7));
    });
    // A radar bar turning over the cab.
    let radar = v(6.75, 7.85, -5.95);
    c.metal(rgb(0.2, 0.2, 0.21));
    c.rod(v(6.75, 7.3, -5.95), radar, 0.1, 8);
    c.moving(Motion::Spin { pivot: radar, rate: 1.1 });
    c.bevel = 0.04;
    c.paint(pale);
    c.slab(5.75, 7.75, &[(-6.1, 7.8), (-5.8, 7.8), (-5.72, 8.05), (-5.85, 8.3), (-6.05, 8.3)]);
    c.team();
    c.cuboid(v(6.75, 8.05, -5.7), v(1.6, 0.18, 0.05));
    c.moving(Motion::Still);
    // The door and a window band on the tower's front.
    c.paint(orange);
    c.cuboid(v(5.0, 1.45, -3.24), v(1.2, 2.1, 0.12));
    c.paint(dark);
    c.cuboid(v(5.0, 1.38, -3.18), v(0.95, 1.9, 0.12));
    c.glow();
    c.cuboid(v(7.0, 3.1, -3.3), v(1.9, 0.5, 0.14));

    // The yard: a jib crane that swings a gun over the racks, crates, barrels, a spare turret.
    let post = v(7.4, 0.32, -1.6);
    c.bevel = 0.05;
    c.paint(slate);
    c.turned(post, Vec3::Y, &[(0.0, 0.8), (0.3, 0.75), (0.32, 0.42), (4.6, 0.36), (4.62, 0.55), (4.9, 0.55)], 16);
    c.moving(Motion::Slew { pivot: post, swing: 0.35, rate: 0.3 });
    c.paint(orange);
    c.set(post + v(0.0, 5.0, 0.0), Quat::from_rotation_y(-0.45), |c| {
        c.cuboid(v(0.0, 0.25, 0.0), v(0.95, 0.75, 1.1));
        // A lattice boom reaching out over the yard, a counterweight behind.
        let tip = 5.4;
        c.metal(rgb(0.62, 0.33, 0.08));
        for (x, y0) in [(-0.3, 0.55), (0.3, 0.55), (0.0, 0.05)] {
            c.rod(v(x, y0, 0.4), v(x * 0.5, y0 * 0.6 + 0.1, tip), 0.07, 5);
        }
        for k in 0..7 {
            let (a, b) = (0.5 + k as f32 * 0.7, 0.5 + (k + 1) as f32 * 0.7);
            for s in [-0.27, 0.27] {
                c.rod(v(s, 0.53, a), v(0.0, 0.08, b), 0.04, 4);
                c.rod(v(0.0, 0.08, b), v(s * 0.9, 0.5, b), 0.04, 4);
            }
            c.rod(v(-0.27, 0.53, a), v(0.26, 0.52, b), 0.04, 4);
        }
        c.paint(slate);
        c.cuboid(v(0.0, 0.3, -1.1), v(1.1, 0.9, 1.1));
        c.metal(rgb(0.12, 0.12, 0.12));
        for x in [-0.08, 0.08] {
            c.rod(v(x, 0.1, 4.6), v(x, -2.0, 4.6), 0.025, 4);
        }
        // What it carries: a barrel in slings.
        c.paint(grey);
        c.turned(
            v(-1.6, -2.45, 4.6),
            Vec3::X,
            &[(0.0, 0.2), (0.3, 0.2), (0.32, 0.13), (1.5, 0.13), (1.52, 0.18), (2.0, 0.18), (2.02, 0.11), (3.3, 0.1)],
            12,
        );
        c.metal(rgb(0.12, 0.12, 0.12));
        for x in [-0.9, 0.7] {
            c.rod(v(0.0, -2.0, 4.6), v(x, -2.45, 4.6), 0.03, 4);
        }
    });
    c.moving(Motion::Still);
    // A spare turret on trestles.
    c.paint(dark);
    for z in [3.1, 4.5] {
        c.cuboid(v(6.3, 0.62, z), v(2.2, 0.6, 0.2));
    }
    c.paint(grey);
    c.set(v(6.3, 0.95, 3.7), Quat::from_rotation_y(0.12), |c| {
        c.plan_both(0.0, 0.75, 0.18, &[(0.5, 1.7), (1.35, 0.5), (1.3, -1.3), (0.9, -1.7)]);
        c.paint(pale);
        c.plan_both(0.75, 0.83, 0.03, &[(0.4, 0.8), (0.95, 0.2), (0.95, -1.0), (0.5, -1.25)]);
        c.paint(slate);
        c.turned(v(0.45, 0.83, -0.35), Vec3::Y, &[(0.0, 0.32), (0.08, 0.3), (0.1, 0.1)], 14);
    });
    // Crates and drums along the edge.
    for (k, (x, z, y, s)) in [
        (4.7, 1.0, 0.32, 1.2f32),
        (4.7, 1.05, 1.42, 0.9),
        (5.95, 0.8, 0.32, 1.0),
        (8.2, 6.4, 0.32, 1.1),
        (8.3, 5.1, 0.32, 0.95),
    ]
    .into_iter()
    .enumerate()
    {
        c.set(v(x, y, z), Quat::from_rotation_y(0.2 * (k as f32 - 2.0) * 0.5), |c| {
            c.paint(
                [rgb(0.30, 0.34, 0.30), rgb(0.42, 0.40, 0.33), rgb(0.30, 0.34, 0.30), slate, rgb(0.42, 0.40, 0.33)][k],
            );
            c.cuboid(v(0.0, s * 0.45, 0.0), v(s, s * 0.9, s * 1.15));
            c.metal(rgb(0.2, 0.2, 0.2));
            for z in [-0.35, 0.35] {
                c.cuboid(v(0.0, s * 0.45, z * s), v(s + 0.05, s * 0.92, 0.09));
            }
        });
    }
    for (k, (x, z)) in [(4.6, 6.9), (5.3, 7.2), (4.75, 7.6), (5.5, 7.95)].into_iter().enumerate() {
        c.paint(if k == 1 { orange } else { slate * 1.2 });
        c.turned(
            v(x, 0.32, z),
            Vec3::Y,
            &[
                (0.0, 0.31),
                (0.05, 0.33),
                (0.35, 0.33),
                (0.37, 0.355),
                (0.4, 0.33),
                (0.75, 0.33),
                (0.77, 0.355),
                (0.8, 0.33),
                (1.08, 0.33),
                (1.08, 0.29),
                (1.04, 0.28),
            ],
            14,
        );
    }
    c.set(v(6.2, 0.33, 2.2), flat, |c| {
        c.paint(yellow);
        for (x0, x1, z0, z1) in [(-2.2, 2.2, -2.0, -1.85), (-2.2, 2.2, 6.3, 6.45), (-2.2, -2.05, -2.0, 6.45)] {
            c.mark(&[(x0, z0), (x1, z0), (x1, z1), (x0, z1)]);
        }
    });
    // Lamps and bollards by the drive.
    lamp(c, v(-8.2, 0.32, 7.4), 3.4);
    lamp(c, v(3.3, 0.32, 7.6), 3.4);
    for x in [-7.0, 2.75] {
        for z in [6.7, 8.2] {
            c.paint(yellow);
            c.turned(v(x, 0.32, z), Vec3::Y, &[(0.0, 0.17), (0.75, 0.17), (0.85, 0.12), (0.86, 0.0)], 10);
            c.paint(dark);
            c.turned(v(x, 0.65, z), Vec3::Y, &[(0.0, 0.176), (0.16, 0.176)], 10);
        }
    }

    Finish {
        scale: 1.0,
        dust: rgb(0.50, 0.42, 0.29),
        dusty: 0.45,
        dust_height: 0.9,
        bare: rgb(0.68, 0.69, 0.70),
        reach: 5.0,
        grain: 1.5,
    }
}
