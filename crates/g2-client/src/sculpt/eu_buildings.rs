//! The EU's buildings: clean grey blocks with cut corners, orange trim and lit glass.

use super::factory::{chiller, lamp, ventilator};
use super::kit::eu::*;
use super::kit::*;
use super::tanks::{grille, hatch, smoke, turn, v};
use super::yard::*;
use super::*;

/// The deck lines every EU roof shares: a frame in orange inside the kerb.
fn trim(c: &mut Clay, r: [f32; 4], cut: f32, y: f32) {
    c.paint(orange());
    c.bevel = 0.02;
    rim(c, &oct(grown(r, -0.42), cut * 0.9), y - 0.03, 0.09, 0.14);
}

fn yellow() -> Vec3 {
    rgb(0.85, 0.62, 0.10)
}

/// A landing pad `r` round at `at`: a dished edge with lamps, a ring and the owner's chevrons.
fn helipad(c: &mut Clay, at: Vec3, r: f32) {
    c.paint(slate());
    c.turned(at, Vec3::Y, &[(0.0, r * 0.86), (0.25, r), (0.4, r), (0.4, 0.0)], 24);
    c.set(at + Vec3::Y * 0.41, FLAT, |c| {
        c.paint(orange());
        for k in 0..24 {
            if k % 6 < 5 {
                let p = |a: f32, r: f32| (a.sin() * r, a.cos() * r);
                let (a, b) = (k as f32 * TAU / 24.0, (k as f32 + 0.8) * TAU / 24.0);
                c.mark(&[p(a, r * 0.86), p(b, r * 0.86), p(b, r * 0.76), p(a, r * 0.76)]);
            }
        }
        c.team();
        for z in [-0.28, 0.12] {
            let (w, z) = (r * 0.5, z * r);
            for s in [-1.0, 1.0] {
                let q = [(0.0, z + r * 0.3), (s * w, z), (s * w, z - r * 0.2), (0.0, z + r * 0.1)];
                c.mark(&q);
            }
        }
    });
    for k in 0..6 {
        let a = (k as f32 + 0.5) * TAU / 6.0;
        c.glow().cuboid(at + v(a.sin() * r * 0.94, 0.43, a.cos() * r * 0.94), v(0.18, 0.08, 0.18));
    }
}

/// The command center: a broad hall, an operations floor over it and a glazed bridge on top; a
/// landing pad on the lower roof and the bay the bulldozers leave by.
pub(super) fn command_center(c: &mut Clay) -> Finish {
    pad(c, 9.6, 1.5);
    drive(c, [2.0, 7.2, 5.2, 9.5], 0.62);
    stripes(c, 2.2, 7.0, 9.0, 0.5, yellow());
    let hall = [-8.2, 8.2, -7.8, 5.2];
    let low = block(c, hall, 1.7, G, 4.3, 0.12, dark(), pale());
    trim(c, hall, 1.7, low);
    wall(c, hall, 0, |c, _| {
        gate(c, 4.6, 4.2, 2.7, pale(), slate());
        c.paint(grey());
        c.set(v(-2.9, 0.0, 0.0), FLAT, |c| ribs(c, 7.0, G, 3.9, 5, 0.4, 0.5));
        panes(c, -6.2, 0.4, 2.9, 0.75, 7, 3);
        door(c, -2.9, orange());
        c.paint(pale()).cuboid(v(-2.9, 2.35, 0.7), v(2.6, 0.18, 1.5));
        c.team().cuboid(v(-2.9, 2.46, 0.7), v(2.3, 0.06, 1.3));
    });
    for side in [1, 2, 3] {
        wall(c, hall, side, |c, len| {
            c.paint(grey());
            ribs(c, len - 3.6, G, 3.9, 6, 0.4, 0.45);
            panes(c, -len * 0.3, len * 0.3, 3.1, 0.55, 6, side as u32 + 7);
            louvre(c, -len * 0.16, 1.5, 1.2, 1.0);
            louvre(c, len * 0.16, 1.5, 1.2, 1.0);
        });
    }
    // The operations floor, set back, with a band of light all round.
    let ops = [-7.0, 1.6, -6.7, 2.6];
    let mid = block(c, ops, 1.3, low, 7.2, 0.1, slate(), pale());
    trim(c, ops, 1.3, mid);
    for side in 0..4 {
        wall(c, ops, side, |c, len| {
            panes(c, -len / 2.0 + 1.4, len / 2.0 - 1.4, 5.95, 0.6, 6, side as u32 + 20);
            c.paint(orange()).cuboid(v(0.0, 5.45, 0.05), v(len - 2.8, 0.12, 0.16));
        });
    }
    c.team();
    wall(c, ops, 0, |c, _| c.cuboid(v(0.0, 6.72, 0.06), v(5.6, 0.42, 0.2)));
    // The bridge: eight-sided glass leaning out under a heavy visor.
    c.set(v(-3.6, mid, -2.6), FLAT, |c| {
        let e = |w: f32| oct([-w, w, -w, w], w * 0.55);
        c.bevel = 0.06;
        c.paint(pale()).plan(0.0, 0.8, 0.1, &e(2.5));
        glass(c).plan(0.8, 1.9, -0.3, &e(2.35));
        for (k, p) in e(2.4).into_iter().enumerate() {
            c.paint(slate()).rod(v(p.0, 0.75, p.1), v(p.0 * 1.13, 1.95, p.1 * 1.13), 0.09, 5);
            if k % 2 == 1 {
                let q = e(2.55)[(k + 1) % 8];
                let m = (Vec2::from(e(2.55)[k]) + Vec2::from(q)) / 2.0;
                c.glow();
                c.set(v(m.x, 1.35, m.y), turn(m.x.atan2(m.y), 0.25, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.9, 0.5, 0.1)));
            }
        }
        c.paint(pale()).plan(1.9, 2.2, 0.15, &e(3.0));
        c.team().plan(2.19, 2.27, 0.05, &e(2.35));
        c.paint(slate()).plan(2.2, 2.55, 0.1, &e(1.3));
        dish(c, v(0.0, 2.5, 0.0), 1.15, pale(), 0.9);
    });
    lattice(c, v(-6.0, mid, -5.6), 0.8, 0.35, 3.6, 4);
    aerial(c, v(-6.0, mid + 3.6, -5.6), 1.8);
    helipad(c, v(5.1, low, -2.0), 2.7);
    c.bevel = 0.05;
    chiller(c, v(0.4, mid, -5.2), v(1.3, 0.9, 1.3), grey());
    chiller(c, v(3.2, low, 3.4), v(1.6, 0.8, 1.2), grey());
    ventilator(c, v(-6.0, mid, 0.9), 0.62, grey());
    c.paint(slate()).cuboid(v(5.4, low + 0.3, -6.4), v(3.4, 0.5, 0.6));
    rail(c, &[v(1.9, low, 4.8), v(7.8, low, 4.8), v(7.8, low, 1.2)], 0.8);
    flag(c, v(-8.4, G, 7.6), 6.0);
    lamp(c, v(1.2, G, 8.0), 3.2);
    lamp(c, v(8.2, G, 7.4), 3.2);
    crate_(c, v(-5.9, G, 7.2), 0.15, 1.1, rgb(0.30, 0.34, 0.30));
    crate_(c, v(-4.6, G, 7.7), -0.1, 0.9, rgb(0.42, 0.40, 0.33));
    done(finish())
}

/// The power plant: a turbine hall between two cooling towers at the back, transformers in
/// front.
pub(super) fn power_plant(c: &mut Clay) -> Finish {
    pad(c, 4.2, 0.7);
    for x in [-1.95, 1.95] {
        cooling(c, v(x, G, -1.95), 1.75, 5.4, pale(), orange());
    }
    let hall = [-3.6, 1.7, 0.2, 3.1];
    let top = block(c, hall, 0.55, G, 2.7, 0.08, dark(), pale());
    trim(c, hall, 0.55, top);
    wall(c, hall, 0, |c, _| {
        panes(c, -2.0, 0.6, 1.9, 0.5, 4, 5);
        door(c, 1.6, orange());
        c.team().cuboid(v(-0.7, 2.4, 0.05), v(2.6, 0.26, 0.14));
        louvre(c, -0.7, 1.0, 2.2, 0.7);
    });
    wall(c, hall, 3, |c, _| panes(c, -0.9, 0.9, 1.8, 0.5, 3, 8));
    // Two turbines lying on the roof, lit where they are open.
    for z in [1.0, 2.25] {
        c.paint(grey());
        c.turned(
            v(-3.0, top + 0.42, z),
            Vec3::X,
            &[(0.0, 0.3), (0.15, 0.46), (1.3, 0.46), (1.35, 0.36), (1.65, 0.36), (1.7, 0.5), (3.6, 0.5), (3.9, 0.2)],
            16,
        );
        c.glow().turned(v(-1.62, top + 0.42, z), Vec3::X, &[(0.0, 0.38), (0.24, 0.38)], 16);
        c.team().turned(v(-0.6, top + 0.42, z), Vec3::X, &[(0.0, 0.515), (0.7, 0.515)], 16);
        c.paint(slate());
        for x in [-2.5, 0.2] {
            c.cuboid(v(x, top + 0.12, z), v(0.3, 0.34, 0.9));
        }
    }
    // The transformer yard.
    c.stuff(Slot::Concrete, Vec3::splat(0.7), 0.0).cuboid(v(3.0, G + 0.05, 1.9), v(1.9, 0.12, 3.3));
    for z in [0.95, 2.7] {
        c.paint(slate()).cuboid(v(3.0, G + 0.65, z), v(1.1, 1.1, 0.8));
        c.metal(rgb(0.3, 0.31, 0.32));
        for k in 0..5 {
            c.cuboid(v(3.0 + (k as f32 - 2.0) * 0.24, G + 0.6, z), v(0.07, 0.9, 1.1));
        }
        for x in [-0.35, 0.0, 0.35] {
            c.paint(rgb(0.42, 0.22, 0.14));
            let rings = [(0.0, 0.07), (0.1, 0.13), (0.15, 0.07), (0.25, 0.13), (0.3, 0.07), (0.4, 0.12), (0.5, 0.04)];
            c.turned(v(3.0 + x, G + 1.2, z), Vec3::Y, &rings, 8);
        }
    }
    c.metal(rgb(0.12, 0.12, 0.12));
    for x in [-0.35, 0.0, 0.35] {
        c.wire(
            &[v(3.0 + x, G + 1.7, 2.7), v(3.0 + x, G + 1.55, 1.8), v(3.0 + x, G + 1.7, 0.95), v(1.6, 2.4, 0.9)],
            0.02,
            4,
        );
    }
    c.metal(rgb(0.36, 0.37, 0.38));
    c.wire(&[v(-0.3, 1.2, 0.2), v(-0.3, 1.2, -0.7), v(0.3, 1.2, -0.7), v(0.3, 1.2, 0.2)], 0.14, 8);
    rail(c, &[v(1.95, G, 3.7), v(3.95, G, 3.7), v(3.95, G, 0.2)], 0.8);
    done(finish())
}

/// The supply center: a wide pad the harvesters set down on, a store with an open front and a
/// travelling crane between them.
pub(super) fn supply_center(c: &mut Clay) -> Finish {
    pad(c, 7.1, 1.1);
    helipad(c, v(2.6, G - 0.1, 2.3), 3.9);
    let store = [-6.5, 6.3, -6.4, -2.3];
    let top = block(c, store, 0.9, G, 3.7, 0.08, dark(), pale());
    trim(c, store, 0.9, top);
    wall(c, store, 0, |c, _| {
        for (x, k) in [(-3.4, 0), (0.0, 1), (3.4, 2)] {
            gate(c, x, 2.3, 2.3, pale(), if k == 1 { orange() } else { grey() });
        }
        c.team().cuboid(v(0.0, 3.35, 0.06), v(9.6, 0.36, 0.16));
    });
    for side in [1, 2, 3] {
        wall(c, store, side, |c, len| {
            c.paint(grey());
            ribs(c, len - 2.0, G, 3.3, (len / 1.8) as usize, 0.34, 0.4);
            panes(c, -len * 0.3, len * 0.3, 2.9, 0.45, (len / 1.5) as usize, side as u32 + 40);
        });
    }
    c.bevel = 0.05;
    for x in [-4.6, -2.4] {
        ventilator(c, v(x, top, -4.3), 0.7, grey());
    }
    chiller(c, v(0.4, top, -4.6), v(1.7, 0.9, 1.4), pale());
    c.team().cuboid(v(3.9, top + 0.03, -4.3), v(3.0, 0.06, 2.6));
    c.paint(slate()).cuboid(v(3.9, top + 0.1, -4.3), v(1.6, 0.3, 1.2));
    // The office on the left, up a storey.
    let office = [-6.5, -3.6, -1.6, 1.8];
    let up = block(c, office, 0.5, G, 4.9, 0.06, slate(), pale());
    trim(c, office, 0.5, up);
    for side in [0, 1, 3] {
        wall(c, office, side, |c, len| {
            panes(c, -len * 0.36, len * 0.36, 4.0, 0.7, 3, side as u32 + 50);
            c.paint(orange()).cuboid(v(0.0, 3.45, 0.04), v(len * 0.75, 0.1, 0.14));
        });
    }
    wall(c, office, 0, |c, _| door(c, 0.0, orange()));
    dish(c, v(-5.1, up, 0.1), 0.75, pale(), 1.2);
    // The crane: rails either side of the pad's back edge and a bridge with a hoist.
    let post = v(-2.4, G, -0.9);
    c.paint(slate());
    c.turned(post, Vec3::Y, &[(0.0, 0.6), (0.25, 0.55), (0.27, 0.3), (4.4, 0.26), (4.42, 0.42), (4.7, 0.42)], 14);
    c.moving(Motion::Slew { pivot: post, swing: 0.5, rate: 0.35 });
    c.set(post + v(0.0, 4.9, 0.0), turn(0.75, 0.0, 0.0), |c| {
        c.paint(orange());
        c.cuboid(v(0.0, 0.1, 0.0), v(0.7, 0.6, 0.9));
        c.slab(-0.16, 0.16, &[(-1.4, 0.1), (-1.4, 0.4), (0.0, 0.5), (4.2, 0.3), (4.2, 0.12), (0.0, 0.0)]);
        c.paint(slate()).cuboid(v(0.0, 0.1, -1.3), v(0.8, 0.7, 0.8));
        c.metal(rgb(0.12, 0.12, 0.12)).rod(v(0.0, 0.1, 3.8), v(0.0, -1.5, 3.8), 0.03, 4);
        c.paint(rgb(0.42, 0.40, 0.33)).cuboid(v(0.0, -2.0, 3.8), v(1.0, 0.9, 1.1));
    });
    c.moving(Motion::Still);
    let green = rgb(0.30, 0.34, 0.30);
    let buff = rgb(0.42, 0.40, 0.33);
    container(c, v(-5.6, G, 4.6), 0.0, 2.8, orange() * 0.8);
    container(c, v(-4.0, G, 4.8), 0.06, 2.8, grey());
    container(c, v(-4.9, G + 1.5, 4.7), -0.08, 2.8, green);
    for (x, z, y, s) in [(-1.6, 6.1, 0.0, 1.1), (-2.7, 6.3, 0.0, 0.9), (6.3, -1.2, 0.0, 1.0), (5.1, -1.4, 0.0, 0.8)] {
        crate_(c, v(x, G + y, z), x * 0.1, s, if s > 0.95 { buff } else { green });
    }
    lamp(c, v(6.5, G, 6.0), 3.2);
    lamp(c, v(-6.5, G, 6.6), 3.2);
    done(finish())
}

/// The barracks: two wings round a drill yard, a glazed stair between them, the colours up.
pub(super) fn barracks(c: &mut Clay) -> Finish {
    pad(c, 7.8, 1.2);
    drive(c, [-3.2, 6.9, -0.6, 7.1], 0.68);
    c.set(v(1.8, G + 0.04, 3.3), FLAT, |c| {
        c.paint(rgb(0.80, 0.80, 0.77));
        for x in [-3.6, 3.6] {
            c.mark(&[(x, -3.2), (x + 0.14, -3.2), (x + 0.14, 3.2), (x, 3.2)]);
        }
        for r in 0..3 {
            for k in 0..5 {
                let (x, z) = (-2.4 + k as f32 * 1.2, -2.2 + r as f32 * 2.0);
                c.mark(&[(x, z), (x + 0.3, z), (x + 0.3, z + 0.3), (x, z + 0.3)]);
            }
        }
    });
    let long = [-7.0, 6.8, -6.9, -2.3];
    let top = block(c, long, 0.8, G, 4.6, 0.08, dark(), pale());
    trim(c, long, 0.8, top);
    let wing = [-7.0, -3.8, -3.2, 5.6];
    let side = block(c, wing, 0.7, G, 3.4, 0.08, dark(), pale());
    trim(c, wing, 0.7, side);
    wall(c, long, 0, |c, _| {
        for (y, seed) in [(1.7, 60), (3.5, 61)] {
            panes(c, -1.0, 6.0, y, 0.7, 7, seed);
        }
        c.paint(grey());
        c.set(v(2.5, 0.0, 0.0), FLAT, |c| ribs(c, 7.6, G, 4.2, 5, 0.26, 0.4));
        c.team().cuboid(v(2.5, 2.62, 0.05), v(7.2, 0.34, 0.16));
    });
    wall(c, wing, 1, |c, _| {
        panes(c, -2.6, 2.9, 2.3, 0.7, 5, 63);
        door(c, -3.4, orange());
        door(c, 0.2, orange());
    });
    wall(c, wing, 0, |c, _| {
        gate(c, 0.0, 1.9, 2.1, pale(), orange());
    });
    for k in [1, 2, 3] {
        wall(c, long, k, |c, len| {
            panes(c, -len * 0.4, len * 0.4, 3.5, 0.6, (len / 1.2) as usize, 65 + k as u32);
            panes(c, -len * 0.4, len * 0.4, 1.7, 0.6, (len / 1.2) as usize, 70 + k as u32);
        });
    }
    // The stair in the corner: a glass prism with a cap in the owner's colour.
    c.set(v(-3.4, G, -2.0), FLAT, |c| {
        let e = |w: f32| oct([-w, w, -w, w], w * 0.5);
        glass(c).plan(0.0, 5.6, 0.0, &e(1.15));
        c.paint(slate());
        for (x, z) in e(1.2) {
            c.rod(v(x, 0.0, z), v(x, 5.6, z), 0.08, 5);
        }
        c.glow();
        for y in [1.2, 2.9, 4.6] {
            c.plan(y, y + 0.25, 0.0, &e(1.19));
        }
        c.paint(pale()).plan(5.55, 5.9, 0.1, &e(1.45));
        c.team().plan(5.88, 5.96, 0.02, &e(1.1));
    });
    c.bevel = 0.05;
    for x in [-5.4, 0.6] {
        chiller(c, v(x, top, -4.8), v(1.6, 0.8, 1.3), grey());
    }
    c.team().cuboid(v(3.9, top + 0.03, -4.6), v(3.6, 0.06, 2.6));
    c.paint(slate()).cuboid(v(3.9, top + 0.08, -4.6), v(1.4, 0.2, 1.0));
    aerial(c, v(-1.4, top, -6.0), 2.6);
    ventilator(c, v(-5.4, side, 1.0), 0.6, grey());
    // An obstacle course along the yard's edge, crates, the flag.
    c.matte(rgb(0.36, 0.27, 0.18));
    for z in [0.6, 2.4, 4.2] {
        c.cuboid(v(6.3, G + 0.6, z), v(0.18, 1.2, 1.3));
        c.rod(v(5.4, G + 0.3, z + 0.8), v(7.1, G + 0.3, z + 0.8), 0.11, 6);
    }
    bags(c, v(-2.4, G, 7.0), 5, 9);
    crate_(c, v(-6.3, G, 6.7), 0.1, 0.9, rgb(0.30, 0.34, 0.30));
    crate_(c, v(-5.0, G, 6.9), -0.2, 0.8, rgb(0.42, 0.40, 0.33));
    flag(c, v(4.9, G, 6.9), 6.2);
    lamp(c, v(-3.0, G, 6.2), 3.0);
    done(finish())
}

/// How far from the middle of the cannon turret, and how high, its men stand between the gun and the walls.
pub(crate) const CANNON_WALKWAY: (f32, f32) = (2.35, G + 0.42);

/// The cannon turret: a faceted gun house on a turntable, sunk in a ring of sloping armour that is
/// lower in front, its magazine and a hoist behind.
pub(super) fn cannon_turret(c: &mut Clay) -> Finish {
    pad(c, 4.1, 1.1);
    let ring = |w: f32| oct([-w, w, -w, w], w * 0.586);
    c.bevel = 0.06;
    c.paint(slate()).plan(G, G + 0.3, 0.08, &ring(3.72));
    c.stuff(Slot::Deck, Vec3::ONE, 0.3).plan(G + 0.28, G + 0.42, 0.0, &ring(2.95));
    for k in 0..8usize {
        // Sides 7, 0 and 1 are the front.
        let low = k <= 1 || k == 7;
        let h = if low { 0.95 } else { 1.45 };
        c.set(v(0.0, G + 0.28, 0.0), turn(k as f32 * PI / 4.0, 0.0, 0.0), |c| {
            c.bevel = 0.05;
            // A sloping face in two pieces over a foot, its top corners cut.
            let face = |z: f32, w: f32, y: f32, top: f32| {
                [
                    v(-w, y, z),
                    v(w, y, z),
                    v(w, top - 0.28, z),
                    v(w - 0.3, top, z),
                    v(-w + 0.3, top, z),
                    v(-w, top - 0.28, z),
                ]
            };
            let lean = |p: [Vec3; 6], by: f32| p.map(|p| p - Vec3::Z * p.y * by);
            clad(c).loft(&lean(face(2.78, 1.2, 0.0, h), 0.12), &lean(face(3.36, 1.3, 0.0, h), 0.36));
            c.paint(pale());
            for s in [-1.0, 1.0] {
                c.loft(
                    &lean(
                        [(0.1, 0.12), (1.16, 0.12), (1.16, h - 0.36), (0.9, h - 0.12), (0.1, h - 0.12), (0.1, h * 0.5)]
                            .map(|(x, y)| v(x * s, y, 3.3)),
                        0.36,
                    ),
                    &lean(
                        [(0.1, 0.12), (1.16, 0.12), (1.16, h - 0.36), (0.9, h - 0.12), (0.1, h - 0.12), (0.1, h * 0.5)]
                            .map(|(x, y)| v(x * s, y, 3.46)),
                        0.36,
                    ),
                );
            }
            c.paint(orange()).cuboid(v(0.0, h + 0.02, 2.93 - h * 0.2), v(1.7, 0.07, 0.14));
            if k % 2 == 1 {
                c.set(v(0.0, h * 0.5, 3.52 - h * 0.18), turn(0.0, -0.35, 0.0), |c| {
                    c.team().cuboid(Vec3::ZERO, v(1.7, h * 0.42, 0.07));
                });
            } else {
                c.set(v(0.0, h * 0.5, 3.5 - h * 0.18), turn(0.0, -0.35, 0.0), |c| {
                    c.paint(dark()).cuboid(Vec3::ZERO, v(1.2, 0.26, 0.08));
                    c.glow().cuboid(v(0.0, 0.0, 0.03), v(1.0, 0.07, 0.07));
                });
            }
            // A post between two faces, a lamp on it.
            c.set(Vec3::ZERO, turn(PI / 8.0, 0.0, 0.0), |c| {
                c.paint(slate());
                c.slab(-0.2, 0.2, &[(2.9, -0.2), (3.78, -0.2), (3.72, 0.3), (3.3, 1.1), (3.1, 1.2), (2.9, 1.2)]);
                c.glow().cuboid(v(0.0, 1.22, 3.05), v(0.16, 0.08, 0.16));
            });
        });
    }
    // Inside, behind the gun: ready shells in racks, a hoist, cables to the turntable.
    for s in [-1.0, 1.0] {
        c.set(v(0.0, G + 0.42, 0.0), turn(PI + s * 0.62, 0.0, 0.0), |c| {
            c.paint(slate()).cuboid(v(0.0, 0.1, 2.35), v(1.5, 0.2, 0.42));
            c.cuboid(v(0.0, 0.62, 2.5), v(1.5, 0.08, 0.1));
            for k in 0..5 {
                let at = v(-0.56 + k as f32 * 0.28, 0.2, 2.33);
                c.paint(rgb(0.42, 0.41, 0.27)).turned(at, Vec3::Y, &[(0.0, 0.105), (0.55, 0.105)], 10);
                c.paint(orange()).turned(at, Vec3::Y, &[(0.55, 0.105), (0.6, 0.1), (0.78, 0.055), (0.88, 0.01)], 10);
            }
        });
    }
    let hub = v(0.0, 0.75, 0.0);
    c.paint(dark()).turned(hub, Vec3::Y, &[(0.0, 1.95), (0.14, 1.92), (0.2, 1.75), (0.26, 1.72)], 28);
    c.metal(rgb(0.4, 0.41, 0.42));
    for k in 0..16 {
        let a = k as f32 * TAU / 16.0;
        c.cuboid(hub + v(a.sin() * 1.84, 0.17, a.cos() * 1.84), v(0.09, 0.07, 0.09));
    }

    c.moving(Motion::Turret(hub));
    c.set(hub + Vec3::Y * 0.26, FLAT, |c| {
        c.bevel = 0.05;
        c.paint(slate()).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 1.62), (0.16, 1.6)], 28);
        // The house: narrow in front, broad at the shoulders, falling away behind.
        let half = [(0.5, 1.72), (1.12, 1.18), (1.36, 0.1), (1.24, -1.35), (0.86, -1.72)];
        c.paint(grey());
        c.plan_both(0.14, 0.62, -0.1, &half);
        c.plan_both(0.6, 1.42, 0.34, &half.map(|(x, z)| (x + 0.06, z + 0.06 * f32::signum(z))));
        // Cheeks: thick plates stood off the slope, a gap behind them.
        c.both(|c| {
            c.paint(pale());
            c.loft(
                &[v(0.56, 0.5, 1.86), v(1.24, 0.5, 1.28), v(1.16, 0.5, 1.18), v(0.5, 0.5, 1.74)],
                &[v(0.54, 1.3, 1.5), v(1.06, 1.3, 1.06), v(0.98, 1.3, 0.96), v(0.48, 1.3, 1.38)],
            );
            c.loft(
                &[v(1.28, 0.5, 1.16), v(1.52, 0.5, 0.1), v(1.42, 0.5, 0.1), v(1.18, 0.5, 1.1)],
                &[v(1.08, 1.3, 0.98), v(1.27, 1.3, 0.06), v(1.17, 1.3, 0.06), v(0.98, 1.3, 0.92)],
            );
            c.team();
            c.loft(
                &[v(1.52, 0.52, -0.02), v(1.41, 0.52, -1.24), v(1.33, 0.52, -1.24), v(1.44, 0.52, -0.02)],
                &[v(1.27, 1.28, -0.04), v(1.17, 1.28, -1.18), v(1.09, 1.28, -1.18), v(1.19, 1.28, -0.04)],
            );
            c.paint(orange())
                .set(v(1.45, 0.3, -0.62), turn(0.09, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.05, 0.1, 1.2)));
            smoke(c, v(1.02, 1.0, 1.12), 4, slate());
        });
        // The roof: a hatch, a sight in a hood, grilles, the owner's plate.
        c.team().plan_both(1.41, 1.47, 0.03, &[(0.52, 0.35), (0.82, 0.1), (0.74, -0.6), (0.52, -0.6)]);
        hatch(c, v(-0.42, 1.44, 0.72), 0.27, slate());
        c.set(v(0.5, 1.42, 0.72), FLAT, |c| {
            c.paint(slate()).slab(-0.2, 0.2, &[(-0.32, 0.0), (0.26, 0.0), (0.3, 0.3), (0.16, 0.42), (-0.2, 0.42)]);
            glass(c).cuboid(v(0.0, 0.2, 0.28), v(0.28, 0.2, 0.05));
        });
        c.both(|c| grille(c, v(0.36, 1.43, -0.96), 0.52, 0.5, 5, slate()));
        aerial(c, v(-0.7, 1.4, -1.0), 1.5);
        // The magazine hung on behind, its lid ribbed.
        c.paint(slate());
        c.slab(-0.74, 0.74, &[(-2.42, 0.42), (-1.5, 0.3), (-1.5, 1.22), (-2.3, 1.12), (-2.46, 0.95)]);
        c.paint(grey());
        for x in [-0.5, 0.0, 0.5] {
            c.slab(
                x - 0.1,
                x + 0.1,
                &[
                    (-2.5, 0.5),
                    (-2.4, 0.5),
                    (-2.4, 0.98),
                    (-2.24, 1.14),
                    (-1.5, 1.24),
                    (-1.5, 1.3),
                    (-2.32, 1.2),
                    (-2.5, 1.0),
                ],
            );
        }
    });
    let trunnion = hub + v(0.0, 1.15, -0.1);
    c.moving(Motion::Barrel { pivot: hub, trunnion });
    c.set(trunnion, FLAT, |c| {
        c.bevel = 0.05;
        // The mantlet, rounded top and bottom, two buffers over the gun.
        c.paint(slate());
        c.slab(-0.46, 0.46, &[(0.35, -0.42), (1.86, -0.42), (2.08, -0.2), (2.08, 0.2), (1.86, 0.42), (0.35, 0.42)]);
        c.paint(pale()).slab(-0.3, 0.3, &[(1.9, -0.3), (2.2, -0.22), (2.2, 0.22), (1.9, 0.3)]);
        c.metal(rgb(0.45, 0.46, 0.47));
        for x in [-0.24, 0.24] {
            c.turned(v(x, 0.34, 1.7), Vec3::Z, &[(0.0, 0.1), (0.7, 0.1), (0.72, 0.06), (1.05, 0.06)], 10);
        }
        c.paint(grey());
        let bore = [
            (2.1, 0.27),
            (2.5, 0.26),
            (2.55, 0.2),
            (3.3, 0.185),
            (3.32, 0.25),
            (3.62, 0.25),
            (3.64, 0.17),
            (4.2, 0.16),
        ];
        c.turned(Vec3::ZERO, Vec3::Z, &bore, 16);
        c.paint(orange()).turned(Vec3::ZERO, Vec3::Z, &[(2.95, 0.21), (3.1, 0.208)], 16);
        // The brake: two baffles and a collar, dark between them.
        gunmetal(c).turned(Vec3::ZERO, Vec3::Z, &[(4.1, 0.15), (4.66, 0.15), (4.66, 0.1), (4.5, 0.09)], 14);
        c.paint(slate());
        for z in [4.16, 4.38, 4.6] {
            c.set(v(0.0, 0.0, z), FLAT, |c| {
                let o = oct([-0.32, 0.32, -0.23, 0.23], 0.1);
                c.loft(&o.map(|(x, y)| v(x, y, -0.05)), &o.map(|(x, y)| v(x * 0.94, y * 0.94, 0.05)));
            });
        }
    });
    done(finish())
}

/// The tech lab: a faceted glass drum between three wings, a tower of aerials at the back.
pub(super) fn tech_lab(c: &mut Clay) -> Finish {
    pad(c, 8.4, 2.2);
    drive(c, [-1.9, 1.9, 4.0, 8.3], 0.66);
    let base = [-7.0, 7.0, -6.6, 2.4];
    let low = block(c, base, 2.3, G, 3.3, 0.1, dark(), pale());
    trim(c, base, 2.3, low);
    for side in 0..4 {
        wall(c, base, side, |c, len| {
            let w = len / 2.0 - 2.5;
            if side > 0 {
                panes(c, -w, w, 2.2, 0.7, (w * 1.6) as usize, 80 + side as u32);
            } else {
                for s in [-1.0, 1.0] {
                    c.set(v(s * 3.6, 0.0, 0.0), FLAT, |c| panes(c, -0.9, 0.9, 2.2, 0.7, 2, 80));
                }
            }
            c.paint(orange()).cuboid(v(0.0, 1.55, 0.04), v(w * 2.0, 0.1, 0.12));
        });
    }
    // The drum: glass in three courses, stepping in, ribs up its corners, light in between.
    let ring = |w: f32| {
        (0..12).map(|k| ((k as f32 + 0.5) * TAU / 12.0).sin_cos()).map(|(s, z)| (s * w, z * w)).collect::<Vec<_>>()
    };
    c.set(v(0.0, 0.0, 0.6), FLAT, |c| {
        c.bevel = 0.05;
        c.paint(slate()).plan(G, G + 0.6, 0.05, &ring(4.2));
        for (y, w) in [(G + 0.6, 4.0), (2.7, 3.75), (4.7, 3.3)] {
            glass(c).plan(y, y + 2.0, 0.2, &ring(w));
            c.glow().plan(y + 0.75, y + 1.15, 0.05, &ring(w - 0.02));
            c.paint(pale());
            rim(c, &ring(w + 0.02), y + 1.85, 0.28, 0.3);
        }
        c.paint(pale()).plan(6.7, 7.0, 0.2, &ring(3.5));
        c.team().plan(6.99, 7.08, 0.05, &ring(2.9));
        c.paint(slate()).plan(7.0, 7.5, 0.3, &ring(1.7));
        c.paint(slate());
        for (x, z) in ring(1.0) {
            c.rod(v(x * 4.05, G, z * 4.05), v(x * 3.75, 2.9, z * 3.75), 0.11, 5);
            c.rod(v(x * 3.75, 2.9, z * 3.75), v(x * 3.15, 6.8, z * 3.15), 0.11, 5);
        }
        dish(c, v(0.0, 7.45, 0.0), 1.5, pale(), 0.7);
    });
    c.set(v(0.0, 0.0, 4.35), FLAT, |c| {
        c.paint(pale()).cuboid(v(0.0, 2.75, 0.4), v(3.4, 0.3, 1.8));
        c.team().cuboid(v(0.0, 2.93, 0.4), v(3.0, 0.08, 1.5));
        for x in [-1.5, 1.5] {
            c.paint(orange()).cuboid(v(x, 1.5, 1.1), v(0.24, 2.4, 0.24));
        }
        door(c, 0.0, slate());
    });
    lattice(c, v(-5.2, low, -4.7), 1.3, 0.6, 5.2, 5);
    c.paint(orange()).cuboid(v(-5.2, low + 5.25, -4.7), v(1.0, 0.14, 1.0));
    for (x, y, yaw) in [(-4.7, 4.0, 0.4), (-5.7, 3.0, -0.6), (-5.2, 4.6, 1.9)] {
        c.set(v(x, low + y, -4.7), turn(yaw, 0.0, 0.0), |c| {
            c.paint(pale()).turned(v(0.0, 0.0, 0.2), Vec3::Z, &[(0.0, 0.1), (0.1, 0.4), (0.24, 0.5), (0.12, 0.1)], 12)
        });
    }
    aerial(c, v(-5.2, low + 5.3, -4.7), 2.0);
    c.bevel = 0.05;
    chiller(c, v(5.0, low, -4.6), v(1.7, 0.9, 1.5), grey());
    chiller(c, v(2.6, low, -5.0), v(1.5, 0.9, 1.2), pale());
    ventilator(c, v(5.3, low, -1.2), 0.75, grey());
    lamp(c, v(-2.6, G, 7.3), 3.0);
    lamp(c, v(2.6, G, 7.3), 3.0);
    done(finish())
}

/// A freight pod as the EU drops them, `l` long: cut corners, ribs, lit latches, on two skids.
fn pod(c: &mut Clay, at: Vec3, yaw: f32, l: f32, tint: Vec3) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        c.bevel = 0.04;
        c.paint(tint);
        bar(c, v(0.0, 0.78, 0.0), (-l / 2.0, l / 2.0), (1.3, 1.2), 0.24);
        c.paint(slate());
        let n = (l / 0.6) as usize;
        for k in 0..=n {
            let z = (k as f32 / n as f32 - 0.5) * (l - 0.16);
            bar(c, v(0.0, 0.78, 0.0), (z - 0.07, z + 0.07), (1.4, 1.3), 0.26);
        }
        for x in [-0.42, 0.42] {
            c.cuboid(v(x, 0.08, 0.0), v(0.16, 0.16, l + 0.3));
        }
        c.paint(orange());
        for s in [-1.0, 1.0] {
            c.cuboid(v(0.0, 0.8, s * (l / 2.0 + 0.02)), v(0.62, 0.5, 0.06));
            c.cuboid(v(s * 0.66, 0.62, 0.0), v(0.04, 0.1, l * 0.8));
        }
        c.glow();
        for s in [-1.0, 1.0] {
            c.cuboid(v(s * 0.67, 0.98, 0.0), v(0.05, 0.08, 0.3));
        }
        c.bevel = 0.05;
    });
}

/// The supply drop zone: a raised plate with lit edges and slanted pylons at its corners, a
/// glazed control tower, a crane, and the last drop still under its canopy.
pub(super) fn drop_zone(c: &mut Clay) -> Finish {
    pad(c, 4.4, 0.9);
    // The plate: panels on a dark frame, lamps let into the edge.
    let mid = v(0.0, 0.0, 0.75);
    let deck = |w: f32| oct([-w, w, mid.z - w, mid.z + w], w * 0.45);
    c.bevel = 0.06;
    c.paint(slate()).plan(G - 0.02, G + 0.34, -0.12, &deck(3.0));
    c.paint(pale());
    rim(c, &deck(3.1), G + 0.24, 0.2, 0.22);
    c.stuff(Slot::Deck, Vec3::ONE, 0.3).plan(G + 0.2, G + 0.38, 0.0, &deck(2.98));
    let y = G + 0.385;
    for k in 0..24 {
        let p = |t: f32| {
            let o = deck(3.16);
            let k = t.floor() as usize;
            Vec2::from(o[k % 8]).lerp(Vec2::from(o[(k + 1) % 8]), t.fract())
        };
        let q = p((k as f32 + 0.5) / 3.0);
        c.glow().cuboid(v(q.x, G + 0.45, q.y), v(0.15, 0.07, 0.15));
    }
    c.set(v(0.0, y, mid.z), FLAT, |c| {
        c.paint(orange());
        for k in 0..32 {
            if k % 4 < 3 {
                let p = |a: f32, r: f32| (a.sin() * r, a.cos() * r);
                let (a, b) = (k as f32 * TAU / 32.0, (k as f32 + 1.0) * TAU / 32.0);
                c.mark(&[p(a, 2.5), p(b, 2.5), p(b, 2.28), p(a, 2.28)]);
            }
        }
        c.team();
        for k in 0..4 {
            c.set(Vec3::ZERO, turn((k as f32 + 0.5) * PI / 2.0, 0.0, 0.0), |c| {
                // An arrowhead toward the middle.
                for s in [-1.0, 1.0] {
                    c.mark(&[(0.0, 0.42), (s * 0.72, 1.14), (s * 0.72, 1.64), (0.0, 0.92)]);
                    c.mark(&[(0.0, 1.12), (s * 0.72, 1.84), (s * 0.72, 2.06), (0.0, 1.34)]);
                }
            });
        }
        c.paint(pale());
        c.mark(&[(-0.2, 0.2), (0.2, 0.2), (0.2, -0.2), (-0.2, -0.2)]);
    });
    // A ramp down in front, hazard lines on it.
    c.paint(slate());
    c.slab(-1.1, 1.1, &[(3.7, G), (4.3, G), (4.3, G + 0.05), (3.75, G + 0.36), (3.7, G + 0.36)]);
    // Pylons leaning in over the corners, lit down their inner edge.
    for (x, z) in [(-3.72, -1.75), (3.72, -1.75), (3.65, 3.65), (-3.65, 3.65)] {
        let yaw = f32::atan2(-x, mid.z - z);
        c.set(v(x, G, z), turn(yaw, 0.0, 0.0), |c| {
            c.paint(slate()).plan(0.0, 0.34, 0.08, &oct([-0.42, 0.42, -0.5, 0.42], 0.18));
            c.paint(pale());
            c.slab(-0.15, 0.15, &[(-0.42, 0.3), (0.16, 0.3), (0.12, 0.9), (0.42, 1.9), (0.3, 1.95), (-0.18, 1.05)]);
            c.paint(orange()).slab(-0.17, 0.17, &[(-0.24, 1.0), (0.1, 0.9), (0.16, 1.1), (-0.12, 1.2)]);
            c.glow().slab(-0.06, 0.06, &[(0.14, 0.5), (0.2, 0.5), (0.17, 0.9), (0.46, 1.86), (0.4, 1.86), (0.1, 0.9)]);
        });
    }

    // The tower: a stem on a splayed foot, a cabin that flares, a dish on its roof.
    let hut = v(-3.0, 0.0, -2.95);
    let around = |w: f32| oct([hut.x - w, hut.x + w, hut.z - w, hut.z + w], w * 0.586);
    c.bevel = 0.05;
    c.paint(slate()).plan(G - 0.02, G + 0.5, 0.2, &around(1.24));
    clad(c).plan(G + 0.4, 3.1, 0.22, &around(0.98));
    c.paint(orange());
    rim(c, &around(0.8), 2.2, 0.1, 0.1);
    c.set(hut, turn(0.0, 0.0, 0.0), |c| {
        c.set(v(0.0, 0.0, 0.9), FLAT, |c| door(c, 0.0, orange()));
        c.paint(slate());
        for k in 0..4 {
            c.set(Vec3::ZERO, turn((k as f32 + 0.5) * PI / 2.0, 0.0, 0.0), |c| {
                c.slab(-0.1, 0.1, &[(0.6, 2.2), (0.84, 2.2), (1.2, 3.05), (0.6, 3.05)]);
            });
        }
    });
    c.paint(pale()).plan(3.05, 3.32, -0.16, &around(1.12));
    glass(c).plan(3.3, 4.02, -0.16, &around(1.16));
    c.glow().plan(3.34, 3.42, 0.0, &around(1.2));
    c.paint(slate());
    for ((x, z), (a, b)) in around(1.18).into_iter().zip(around(1.36)) {
        c.rod(v(x, 3.3, z), v(a, 4.05, b), 0.05, 6);
    }
    c.paint(pale()).plan(3.98, 4.26, 0.2, &around(1.5));
    c.team().plan(4.24, 4.32, 0.05, &around(1.12));
    dish(c, hut + v(0.0, 4.3, 0.0), 0.72, pale(), 1.6);
    aerial(c, hut + v(-0.85, 4.25, -0.6), 1.7);

    // The crane: a post, an arm in two joints, a claw over the freight.
    let foot = v(0.55, G, -3.45);
    c.paint(slate()).turned(
        foot,
        Vec3::Y,
        &[(0.0, 0.55), (0.25, 0.5), (0.3, 0.32), (1.5, 0.27), (1.55, 0.36), (1.8, 0.36)],
        16,
    );
    let (elbow, wrist) = (foot + v(0.6, 3.3, 0.35), foot + v(2.0, 2.95, 0.95));
    let wide = v(-0.45, 0.0, 1.0);
    c.paint(orange());
    strap(c, &[foot + Vec3::Y * 1.65, elbow], wide, 0.3, 0.34);
    strap(c, &[elbow, wrist], wide, 0.22, 0.26);
    c.paint(slate());
    for (at, r) in [(foot + Vec3::Y * 1.7, 0.26), (elbow, 0.24), (wrist, 0.17)] {
        let d = wide.normalize() * 0.24;
        c.turned(at - d, d, &[(0.0, r), (0.48, r)], 12);
    }
    c.metal(rgb(0.55, 0.56, 0.57));
    c.rod(foot + v(0.3, 1.5, 0.2), foot + v(0.62, 2.55, 0.42), 0.06, 7);
    c.wire(&[wrist, wrist - Vec3::Y * 0.6], 0.03, 5);
    c.paint(slate()).cuboid(wrist - Vec3::Y * 0.68, v(0.5, 0.18, 0.5));
    for (x, z) in [(-1.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let at = wrist - Vec3::Y * 0.7;
        c.wire(&[at + v(x, 0.0, z) * 0.22, at + v(x * 0.36, -0.2, z * 0.36), at + v(x * 0.2, -0.42, z * 0.2)], 0.04, 5);
    }

    // What has been cleared off the plate, and the last drop with its canopy fallen over it.
    pod(c, v(2.45, G, -3.4), PI / 2.0, 2.0, grey());
    pod(c, v(3.55, G, 0.0), 0.0, 1.9, rgb(0.40, 0.42, 0.33));
    let last = v(1.35, G + 0.38, 1.5);
    pod(c, last, 0.75, 1.9, grey());
    let q = turn(0.75, 0.0, 0.0);
    let drape = |a: f32, r: f32| {
        // Over the pod, then down its flank and out along the ground in folds.
        let p = q.inverse() * v(a.sin(), 0.0, a.cos()) * r;
        let over = (p.x.abs() - 0.62).max(p.z.abs() - 0.92).max(0.0);
        let fold = 0.07 * (a * 9.0).sin() * (r / 1.9);
        let y = 1.46 + 0.1 * (1.0 - r) - 2.6 * over + fold;
        let floor = 0.1 + 0.09 * (a * 11.0).sin().abs() * (r / 1.9) + 0.05 * (r * 8.0).sin();
        last + v(0.0, y.max(floor), 0.0) + v(a.sin(), 0.0, a.cos()) * r * (1.0 - 0.1 * over.min(1.0))
            - q * v(0.32, 0.0, 0.35)
    };
    let gores = 12;
    for g in 0..gores {
        if g % 3 == 0 {
            c.team();
        } else {
            c.matte(rgb(0.72, 0.71, 0.66) * if g % 3 == 1 { 1.0 } else { 0.9 });
        }
        c.sheet((4, 9), 0.025, |u, t| {
            let a = (g as f32 + u) * TAU / gores as f32;
            let hem = 1.78 + 0.1 * (u * PI).sin();
            drape(a, 0.06 + (hem - 0.06) * t)
        });
    }
    if !c.far {
        c.matte(rgb(0.80, 0.79, 0.74));
        let knot = last + v(-2.6, 0.05, 0.75);
        for k in 0..6 {
            let a = (7.6 + k as f32 * 0.62) * TAU / 12.0;
            let hem = drape(a, 1.8);
            let sag = (hem + knot) / 2.0;
            c.wire(&[hem, sag.with_y(last.y + 0.03), knot], 0.014, 4);
        }
    }
    done(finish())
}

/// A fuel lorry: a cab, a tank with its fittings, a hose let out behind.
fn tanker(c: &mut Clay, at: Vec3, yaw: f32) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        c.matte(rgb(0.08, 0.08, 0.08));
        for z in [0.95, -0.35, -0.85] {
            c.both(|c| c.turned(v(0.3, 0.2, z), Vec3::X, &[(0.0, 0.2), (0.16, 0.2)], 12));
        }
        c.paint(slate()).cuboid(v(0.0, 0.28, 0.0), v(0.6, 0.12, 2.6));
        c.paint(orange()).slab(-0.42, 0.42, &[(0.62, 0.3), (1.35, 0.3), (1.38, 0.62), (1.18, 1.0), (0.62, 1.0)]);
        glass(c).set(v(0.0, 0.8, 1.29), turn(0.0, -0.5, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.7, 0.3, 0.04)));
        c.both(|c| c.cuboid(v(0.42, 0.78, 0.95), v(0.03, 0.24, 0.4)));
        c.paint(pale());
        c.turned(v(0.0, 0.72, -1.25), Vec3::Z, &[(0.0, 0.2), (0.08, 0.4), (1.68, 0.4), (1.76, 0.2)], 16);
        c.paint(orange()).turned(v(0.0, 0.72, -0.5), Vec3::Z, &[(0.0, 0.415), (0.3, 0.415)], 16);
        c.paint(slate()).cuboid(v(0.0, 1.13, -0.4), v(0.2, 0.06, 1.3));
    });
}

/// The airfield: four bays under one folded roof, their doors run up, a line out of each to the
/// runway; the terminal and its tower, a fuel yard, and what serves the planes.
pub(super) fn airfield(c: &mut Clay) -> Finish {
    apron(c, [-14.2, 14.2, -8.6, 8.6], 0.9);
    runway(c, [-13.4, 13.4, 3.8, 7.6], rgb(0.82, 0.82, 0.79));
    drive(c, [-13.5, 5.9, -3.2, 3.2], 0.62);
    // Where the rules' stands are: a plane's tail is under the roof, its nose out.
    let bays = [0, 1, 2, 3].map(|k| -11.2 + 4.9 * k as f32);
    let half = 2.45;
    for (k, x) in bays.into_iter().enumerate() {
        c.set(v(x, G, 0.0), FLAT, |c| {
            c.bevel = 0.04;
            // Walls and the roof's three folds, open inside.
            c.paint(grey());
            c.both(|c| c.slab(half - 0.2, half, &[(-8.05, 0.0), (-3.2, 0.0), (-3.2, 2.5), (-8.05, 2.5)]));
            clad(c);
            super::factory::bay(c, -8.1, -3.2, &[(-1.45, 3.4), (1.45, 3.4), (1.45, 3.65), (-1.45, 3.65)]);
            c.both(|c| {
                super::factory::bay(c, -8.1, -3.2, &[(half - 0.2, 2.35), (half, 2.5), (1.5, 3.65), (1.4, 3.42)]);
            });
            c.paint(pale());
            for z in [-7.95, -6.4, -4.85] {
                let rib = [(half, 2.48), (half, 2.62), (1.5, 3.78), (-1.5, 3.78), (-half, 2.62), (-half, 2.48)];
                for w in rib.windows(2) {
                    strap(c, &[v(w[0].0, w[0].1, z), v(w[1].0, w[1].1, z)], Vec3::Z, 0.2, 0.12);
                }
            }
            // Skylights and the owner's plate between the ribs.
            glass(c).cuboid(v(0.0, 3.66, -7.18), v(2.2, 0.06, 0.9));
            c.team().cuboid(v(0.0, 3.68, -5.62), v(2.5, 0.08, 1.05));
            // Inside: a lit back wall, lockers, a bench, a ladder, lamps in the roof.
            c.paint(slate()).cuboid(v(0.0, 1.6, -7.95), v(4.5, 3.2, 0.15));
            c.paint(pale()).cuboid(v(0.0, 2.1, -7.86), v(3.4, 0.9, 0.06));
            c.glow();
            for s in [-0.85, 0.85] {
                c.cuboid(v(s, 2.1, -7.82), v(1.3, 0.55, 0.05));
                c.cuboid(v(s * 1.2, 3.34, -5.5), v(0.18, 0.06, 3.4));
            }
            for j in 0..5 {
                c.paint([orange(), grey(), slate() * 1.3][(j + k) % 3]);
                c.cuboid(v(-1.7 + j as f32 * 0.5, 0.55, -7.6), v(0.44, 1.1, 0.4));
            }
            c.paint(rgb(0.42, 0.40, 0.33)).cuboid(v(1.55, 0.4, -7.45), v(0.9, 0.8, 0.6));
            c.set(v(0.0, 0.035, 0.0), FLAT, |c| {
                c.paint(yellow());
                for s in [-1.0, 1.0] {
                    c.mark(&[
                        (s * 2.0 - 0.05, -7.3),
                        (s * 2.0 + 0.05, -7.3),
                        (s * 2.0 + 0.05, -3.0),
                        (s * 2.0 - 0.05, -3.0),
                    ]);
                }
            });
            // The mouth: a deep frame, and the door folded up over it like a peak.
            c.bevel = 0.05;
            c.paint(slate());
            let edge = [(half, 0.0), (half, 2.58), (1.55, 3.72), (-1.55, 3.72), (-half, 2.58), (-half, 0.0)];
            let hole = [
                (half - 0.28, 0.0),
                (half - 0.28, 2.38),
                (1.4, 3.38),
                (-1.4, 3.38),
                (-half + 0.28, 2.38),
                (-half + 0.28, 0.0),
            ];
            for j in 0..5 {
                super::factory::bay(c, -3.3, -2.9, &[edge[j], edge[j + 1], hole[j + 1], hole[j]]);
            }
            c.paint(pale()).set(v(0.0, 3.5, -2.55), turn(0.0, 0.16, 0.0), |c| {
                c.cuboid(Vec3::ZERO, v(2.9, 0.1, 0.8));
                c.paint(grey()).cuboid(v(0.0, -0.13, 0.05), v(2.8, 0.1, 0.74));
                c.paint(orange()).cuboid(v(0.0, -0.03, 0.42), v(2.9, 0.16, 0.06));
                c.set(v(0.0, 0.055, 0.0), FLAT, |c| {
                    c.paint(dark());
                    c.stencil(["1", "2", "3", "4"][k], 0.62);
                });
            });
            c.glow().cuboid(v(0.0, 3.3, -2.88), v(2.2, 0.06, 0.06));
            // The way out: a line that bends to join the runway, a box round the stand.
            c.set(v(0.0, 0.04, 0.0), FLAT, |c| {
                c.paint(yellow());
                c.mark(&[(-0.06, -7.0), (0.06, -7.0), (0.06, 2.2), (-0.06, 2.2)]);
                for j in 0..5 {
                    let p = |a: f32, r: f32| (1.3 - a.cos() * r, 2.2 + a.sin() * r);
                    let (a, b) = (j as f32 * PI / 10.0, (j + 1) as f32 * PI / 10.0);
                    c.mark(&[p(a, 1.36), p(b, 1.36), p(b, 1.24), p(a, 1.24)]);
                }
                c.paint(rgb(0.82, 0.82, 0.79));
                for s in [-1.0, 1.0] {
                    for j in 0..5 {
                        let z = -2.5 + j as f32 * 1.15;
                        c.mark(&[
                            (s * 2.3 - 0.045, z),
                            (s * 2.3 + 0.045, z),
                            (s * 2.3 + 0.045, z + 0.7),
                            (s * 2.3 - 0.045, z + 0.7),
                        ]);
                    }
                }
            });
        });
    }
    // Fins between the mouths, lit down their edge.
    for k in 0..5 {
        let x = -11.2 - half + 4.9 * k as f32;
        c.bevel = 0.05;
        c.paint(slate());
        c.slab(x - 0.16, x + 0.16, &[(-3.4, G), (-2.25, G), (-2.35, 0.9), (-2.8, 2.9), (-2.95, 3.3), (-3.4, 3.3)]);
        c.paint(orange()).slab(x - 0.18, x + 0.18, &[(-3.0, 2.3), (-2.62, 2.2), (-2.68, 2.45), (-3.0, 2.55)]);
        c.glow().slab(x - 0.05, x + 0.05, &[(-2.4, 0.95), (-2.29, 0.95), (-2.6, 2.1), (-2.7, 2.1)]);
    }
    // Plant on the roofs, no two bays the same.
    let roof = G + 3.65;
    c.bevel = 0.04;
    chiller(c, v(bays[1] - 0.7, roof, -4.1), v(1.1, 0.6, 0.8), grey());
    ventilator(c, v(bays[2] + 0.5, roof, -4.1), 0.46, slate());
    ventilator(c, v(bays[2] - 0.6, roof, -4.1), 0.46, slate());
    dish(c, v(bays[0], roof, -4.0), 0.55, pale(), -0.8);
    aerial(c, v(bays[3] + 0.9, roof, -4.0), 1.9);
    for x in [-0.6, 0.0, 0.6] {
        c.stuff(Slot::Glass, rgb(0.04, 0.07, 0.14), 0.0);
        c.set(v(bays[3] - 0.3 + x, roof + 0.22, -4.1), turn(0.0, 0.5, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(0.52, 0.05, 0.85))
        });
    }

    // The terminal: glass under a roof that lifts toward the field, a lower wing at its side.
    let hall = [6.5, 13.4, -7.9, -3.7];
    let low = block(c, hall, 0.9, G, 3.0, 0.08, dark(), pale());
    trim(c, hall, 0.9, low);
    c.bevel = 0.05;
    glass(c).cuboid(v(8.9, 1.75, -3.66), v(3.6, 1.9, 0.14));
    c.paint(slate());
    for k in 0..6 {
        c.cuboid(v(7.1 + k as f32 * 0.72, 1.75, -3.6), v(0.07, 1.95, 0.16));
    }
    c.cuboid(v(8.9, 1.75, -3.6), v(3.6, 0.07, 0.16));
    c.glow().cuboid(v(8.9, 2.62, -3.64), v(3.4, 0.1, 0.2));
    c.paint(pale()).slab(6.9, 10.9, &[(-4.2, 2.95), (-2.35, 3.2), (-2.3, 3.32), (-4.2, 3.2)]);
    c.team().slab(7.1, 10.7, &[(-4.1, 3.2), (-2.5, 3.31), (-2.5, 3.36), (-4.1, 3.26)]);
    c.paint(slate());
    for x in [7.3, 10.5] {
        c.wire(&[v(x, G, -2.6), v(x, 3.2, -2.6)], 0.07, 8);
    }
    wall(c, hall, 0, |c, _| door(c, 2.0, orange()));
    for side in [1, 2, 3] {
        wall(c, hall, side, |c, len| {
            c.paint(grey());
            ribs(c, len - 2.0, G, 2.7, (len / 1.6) as usize, 0.32, 0.36);
            panes(c, -len * 0.3, len * 0.3, 2.2, 0.5, (len / 1.6) as usize, 141 + side as u32);
        });
    }
    // The tower: a stem with four blades up its corners, a gallery, a cab of leaning glass.
    let ring = |w: f32| oct([-w, w, -w, w], w * 0.586);
    c.set(v(11.5, 0.0, -5.9), FLAT, |c| {
        c.bevel = 0.06;
        c.paint(slate()).plan(low - 0.05, low + 0.45, 0.15, &ring(1.55));
        clad(c).plan(low + 0.4, 7.4, 0.3, &ring(1.15));
        for k in 0..4 {
            c.set(Vec3::ZERO, turn((k as f32 + 0.5) * PI / 2.0, 0.0, 0.0), |c| {
                c.paint(slate());
                let blade = [(0.6, low), (1.75, low), (1.6, low + 0.7), (0.98, 6.2), (1.75, 7.3), (0.6, 7.3)];
                c.slab(-0.11, 0.11, &blade[..4]);
                c.slab(-0.11, 0.11, &[(0.6, 5.9), (0.95, 5.9), (1.75, 7.3), (0.6, 7.3)]);
            });
            c.set(Vec3::ZERO, turn(k as f32 * PI / 2.0, 0.0, 0.0), |c| {
                c.glow().cuboid(v(0.0, 5.1, 1.04), v(0.14, 2.2, 0.08));
            });
        }
        c.paint(orange());
        rim(c, &ring(0.98), 6.5, 0.14, 0.12);
        c.paint(pale()).plan(7.25, 7.55, -0.5, &ring(1.45));
        c.plan(7.5, 7.75, 0.0, &ring(2.0));
        if !c.far {
            let path: Vec<_> = ring(1.92).into_iter().chain([ring(1.92)[0]]).map(|(x, z)| v(x, 7.75, z)).collect();
            rail(c, &path, 0.5);
        }
        glass(c).plan(7.75, 9.0, -0.4, &ring(1.45));
        c.paint(slate());
        for (p, q) in ring(1.48).into_iter().zip(ring(1.9)) {
            c.rod(v(p.0, 7.75, p.1), v(q.0, 9.05, q.1), 0.07, 6);
        }
        c.glow().plan(7.8, 7.92, 0.0, &ring(1.53));
        c.paint(pale()).plan(8.98, 9.2, -0.15, &ring(1.95));
        c.plan(9.18, 9.42, 0.35, &ring(2.12));
        c.team().plan(9.41, 9.5, 0.05, &ring(1.62));
        dish(c, v(0.35, 9.48, -0.2), 0.8, pale(), 1.3);
        aerial(c, v(-1.0, 9.45, 0.6), 1.9);
        c.glow().turned(v(-1.0, 9.45, -0.7), Vec3::Y, &[(0.0, 0.12), (0.2, 0.1), (0.26, 0.0)], 10);
    });
    c.bevel = 0.05;
    lattice(c, v(7.6, low, -6.8), 0.8, 0.35, 3.2, 4);
    aerial(c, v(7.6, low + 3.2, -6.8), 1.5);
    chiller(c, v(8.9, low, -5.6), v(1.5, 0.8, 1.2), grey());

    // The fuel yard: two tanks on saddles in a low wall, pipes to a pump.
    c.stuff(Slot::Concrete, Vec3::splat(0.8), 0.3);
    let pen = oct([8.7, 13.5, -1.75, 2.0], 0.35);
    rim(c, &pen, G, 0.4, 0.2);
    for z in [-0.75, 1.0] {
        c.paint(pale());
        let tank = [(0.0, 0.18), (0.1, 0.52), (0.28, 0.7), (3.4, 0.7), (3.58, 0.52), (3.68, 0.18)];
        c.turned(v(9.3, G + 1.0, z), Vec3::X, &tank, 20);
        c.paint(orange()).turned(v(10.8, G + 1.0, z), Vec3::X, &[(0.0, 0.715), (0.5, 0.715)], 20);
        c.paint(slate());
        for x in [10.0, 12.3] {
            c.tapered(G, [x - 0.2, x + 0.2, z - 0.65, z + 0.65], G + 0.75, [x - 0.14, x + 0.14, z - 0.58, z + 0.58]);
            hoop(c, v(x - 0.06, G + 1.0, z), Vec3::X, 0.74, 0.12);
        }
        c.turned(v(11.8, G + 1.65, z), Vec3::Y, &[(0.0, 0.2), (0.14, 0.2), (0.18, 0.14)], 12);
        c.metal(rgb(0.4, 0.41, 0.42)).wire(
            &[v(9.35, G + 0.95, z), v(9.0, G + 0.95, z), v(9.0, G + 0.25, 0.12)],
            0.07,
            7,
        );
    }
    c.paint(orange()).cuboid(v(8.15, G + 0.5, 0.1), v(0.5, 1.0, 0.6));
    c.glow().cuboid(v(8.15, G + 0.78, 0.42), v(0.3, 0.2, 0.05));
    tanker(c, v(6.85, G, 0.75), -0.08);
    c.matte(rgb(0.06, 0.06, 0.06));
    c.wire(&[v(8.1, G + 0.4, 0.4), v(8.0, G + 0.05, 0.8), v(7.7, G + 0.05, 1.3), v(7.35, G + 0.3, 0.2)], 0.04, 5);

    // Between the stands: bombs on trolleys, steps, a power cart, cones.
    for x in [bays[0] + half, bays[2] + half] {
        c.set(v(x, G, -0.6), FLAT, |c| {
            c.paint(slate()).cuboid(v(0.0, 0.26, 0.0), v(0.44, 0.1, 1.7));
            c.matte(rgb(0.08, 0.08, 0.08));
            for z in [-0.6, 0.6] {
                c.both(|c| c.turned(v(0.16, 0.13, z), Vec3::X, &[(0.0, 0.13), (0.07, 0.13)], 10));
            }
            c.paint(rgb(0.30, 0.34, 0.30));
            for s in [-0.12, 0.12] {
                let ring = [(0.0, 0.04), (0.14, 0.1), (0.95, 0.11), (1.2, 0.07), (1.35, 0.0)];
                c.turned(v(s, 0.43, -0.7), Vec3::Z, &ring, 10);
            }
        });
    }
    c.set(v(bays[1] + half, G, -0.8), FLAT, |c| {
        c.paint(orange()).slab(-0.24, 0.24, &[(-0.7, 0.18), (0.6, 0.18), (0.6, 0.5), (0.3, 0.72), (-0.7, 0.72)]);
        c.paint(slate()).cuboid(v(0.0, 0.76, -0.3), v(0.36, 0.08, 0.6));
        c.matte(rgb(0.08, 0.08, 0.08));
        for z in [-0.45, 0.35] {
            c.both(|c| c.turned(v(0.18, 0.15, z), Vec3::X, &[(0.0, 0.15), (0.08, 0.15)], 10));
        }
    });
    for k in 0..5 {
        for z in [2.7, 3.15] {
            let x = -11.2 - half + 4.9 * k as f32;
            c.paint(orange()).turned(
                v(x, G + 0.03, z),
                Vec3::Y,
                &[(0.0, 0.14), (0.03, 0.14), (0.04, 0.09), (0.34, 0.02)],
                8,
            );
        }
    }
    // A fence against the blast at the end the planes start from.
    c.paint(grey());
    for k in 0..4 {
        c.set(v(13.75, G, 4.45 + k as f32 * 0.86), turn(PI / 2.0, 0.0, 0.0), |c| {
            c.slab(-0.4, 0.4, &[(-0.35, 0.0), (0.25, 0.0), (-0.1, 0.4), (-0.25, 1.0), (-0.35, 1.0)]);
            c.paint(orange()).cuboid(v(0.0, 1.0, -0.3), v(0.8, 0.07, 0.12));
            c.paint(grey());
        });
    }
    sock(c, v(6.9, G, 3.2), 2.6, orange());
    flag(c, v(-13.5, G, 8.15), 5.4);
    lamp(c, v(-13.75, G, -1.2), 3.6);
    lamp(c, v(6.3, G, -2.6), 3.6);
    done(finish())
}

/// The rocket turret: two boxes of four missiles on a turning mount, a radar plate between them.
pub(super) fn rocket_turret(c: &mut Clay) -> Finish {
    pad(c, 2.5, 0.8);
    c.bevel = 0.05;
    let ring = |w: f32| oct([-w, w, -w, w], w * 0.58);
    c.paint(slate()).plan(G, G + 0.3, 0.05, &ring(2.1));
    clad(c).plan(G + 0.25, 1.35, 0.35, &ring(1.75));
    c.paint(orange());
    rim(c, &ring(1.42), 1.3, 0.1, 0.12);
    for k in 0..4 {
        c.set(Vec3::ZERO, turn(k as f32 * PI / 2.0, 0.0, 0.0), |c| {
            c.paint(pale()).tapered(G, [-0.45, 0.45, 1.5, 2.15], 1.0, [-0.35, 0.35, 1.3, 1.55]);
            if k == 0 {
                c.glow().cuboid(v(0.0, 0.85, 1.75), v(0.5, 0.1, 0.12));
            }
        });
    }
    let hub = v(0.0, 1.4, 0.0);
    c.paint(dark()).turned(hub, Vec3::Y, &[(0.0, 1.15), (0.18, 1.1), (0.2, 0.8)], 20);
    c.moving(Motion::Turret(hub));
    c.set(hub + Vec3::Y * 0.18, FLAT, |c| {
        c.paint(grey()).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.85), (0.3, 0.8), (0.32, 0.55), (0.8, 0.5)], 16);
        c.slab(-0.38, 0.38, &[(-0.9, 0.3), (0.6, 0.3), (0.45, 1.35), (-0.2, 1.75), (-0.8, 1.5)]);
        c.team().cuboid(v(0.0, 1.72, -0.45), v(0.72, 0.1, 0.62));
        c.set(v(0.0, 1.2, 0.62), turn(0.0, -0.35, 0.0), |c| {
            c.paint(dark()).cuboid(Vec3::ZERO, v(0.66, 0.66, 0.1));
            c.paint(orange()).cuboid(v(0.0, 0.0, 0.06), v(0.4, 0.05, 0.04));
        });
    });
    let trunnion = hub + v(0.0, 1.2, -0.1);
    c.moving(Motion::Barrel { pivot: hub, trunnion });
    c.set(trunnion, FLAT, |c| {
        c.paint(slate()).rod(v(-0.9, 0.0, 0.0), v(0.9, 0.0, 0.0), 0.17, 10);
        for s in [-1.05, 1.05] {
            c.bevel = 0.04;
            c.paint(pale()).cuboid(v(s, 0.0, 0.15), v(0.98, 0.98, 2.3));
            c.paint(orange()).cuboid(v(s, 0.0, 1.02), v(1.02, 1.02, 0.12));
            c.team().cuboid(v(s, 0.5, -0.15), v(0.72, 0.05, 1.3));
            for (x, y) in [(-0.23, -0.23), (0.23, -0.23), (-0.23, 0.23), (0.23, 0.23)] {
                c.tube(v(s + x, y, 1.32));
                c.matte(rgb(0.03, 0.03, 0.035)).cuboid(v(s + x, y, 1.29), v(0.4, 0.4, 0.05));
                c.paint(rgb(0.75, 0.75, 0.72));
                c.turned(v(s + x, y, 1.2), Vec3::Z, &[(0.0, 0.13), (0.12, 0.12), (0.26, 0.0)], 8);
            }
        }
    });
    c.moving(Motion::Still);
    crate_(c, v(-1.9, G, 1.8), 0.4, 0.55, rgb(0.30, 0.34, 0.30));
    done(finish())
}

/// The orbital cannon's ground station: a great lens in a cradle between three leaning pylons,
/// coils round its foot, over a sunken hall.
pub(super) fn orbital_cannon(c: &mut Clay) -> Finish {
    pad(c, 8.3, 2.2);
    drive(c, [-1.9, 1.9, 5.0, 8.2], 0.62);
    stripes(c, -1.8, 1.8, 7.7, 0.45, yellow());
    let ring = |w: f32, n: usize| {
        (0..n).map(|k| ((k as f32 + 0.5) * TAU / n as f32).sin_cos()).map(|(s, z)| (s * w, z * w)).collect::<Vec<_>>()
    };
    c.bevel = 0.08;
    c.paint(dark()).plan(G, G + 0.5, 0.05, &ring(6.6, 12));
    clad(c).plan(G + 0.4, 2.8, 0.35, &ring(6.35, 12));
    c.paint(pale());
    rim(c, &ring(5.95, 12), 2.65, 0.45, 0.3);
    c.stuff(Slot::Deck, Vec3::ONE, 0.3).plan(2.7, 2.86, 0.0, &ring(5.8, 12));
    c.paint(orange());
    rim(c, &ring(5.4, 12), 2.83, 0.09, 0.14);
    for k in 0..12 {
        let a = (k + 1) as f32 * TAU / 12.0;
        c.set(Vec3::ZERO, turn(a, 0.0, 0.0), |c| {
            c.set(v(0.0, 0.0, 6.0), turn(0.0, 0.14, 0.0).inverse(), |c| {
                if k == 11 {
                    return;
                }
                if k % 3 == 1 {
                    louvre(c, 0.0, 1.5, 2.0, 1.0);
                } else {
                    panes(c, -1.1, 1.1, 1.9, 0.5, 3, 150 + k as u32);
                }
            });
        });
    }
    c.set(v(0.0, 0.0, 6.0), FLAT, |c| gate(c, 0.0, 2.6, 2.1, pale(), slate()));
    // The well: rings of coil, the light between them.
    c.paint(slate()).turned(v(0.0, 2.8, 0.0), Vec3::Y, &[(0.0, 3.5), (0.5, 3.4), (0.55, 2.7), (0.1, 2.6)], 28);
    c.matte(rgb(0.03, 0.03, 0.03)).turned(v(0.0, 2.85, 0.0), Vec3::Y, &[(0.0, 2.7), (0.05, 2.7)], 24);
    for k in 0..4 {
        let y = 3.0 + k as f32 * 0.62;
        c.paint(if k % 2 == 0 { grey() } else { rgb(0.55, 0.28, 0.13) });
        c.turned(v(0.0, y, 0.0), Vec3::Y, &[(0.0, 1.6), (0.08, 1.9), (0.3, 1.9), (0.38, 1.6)], 24);
        c.glow().turned(v(0.0, y + 0.36, 0.0), Vec3::Y, &[(0.0, 1.45), (0.28, 1.45)], 20);
    }
    c.paint(dark()).turned(v(0.0, 5.45, 0.0), Vec3::Y, &[(0.0, 1.7), (0.3, 1.9), (0.8, 1.2), (1.6, 1.0)], 24);
    // Three pylons holding the lens.
    for k in 0..3 {
        c.set(Vec3::ZERO, turn((k as f32 + 0.5) * TAU / 3.0, 0.0, 0.0), |c| {
            c.bevel = 0.07;
            clad(c);
            c.slab(-0.55, 0.55, &[(3.6, 2.7), (5.2, 2.7), (4.7, 6.4), (3.2, 10.2), (2.5, 10.4), (3.5, 6.2)]);
            c.paint(orange());
            for s in [-0.58, 0.58] {
                c.slab(s - 0.03, s + 0.03, &[(4.3, 3.2), (4.55, 3.2), (4.2, 6.2), (3.0, 9.6), (2.9, 9.4), (3.95, 6.2)]);
            }
            c.team().set(v(0.0, 8.3, 4.08), turn(0.0, -0.38, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.8, 2.4, 0.1)));
            c.paint(slate()).cuboid(v(0.0, 9.8, 2.6), v(0.9, 0.7, 0.9));
            c.glow().cuboid(v(0.0, 3.6, 5.06), v(0.5, 0.9, 0.12));
            c.metal(rgb(0.14, 0.14, 0.15));
            for x in [-0.3, 0.3] {
                c.wire(&[v(x, 3.0, 3.4), v(x, 5.4, 3.0), v(x, 6.4, 1.2)], 0.09, 6);
            }
        });
    }
    c.paint(pale());
    c.turned(v(0.0, 9.3, 0.0), Vec3::Y, &[(0.0, 2.0), (0.0, 2.5), (0.9, 2.7), (0.95, 2.3), (0.0, 2.0)], 30);
    c.team();
    hoop(c, v(0.0, 9.55, 0.0), Vec3::Y, 2.74, 0.5);
    glass(c).turned(v(0.0, 9.0, 0.0), Vec3::Y, &[(0.0, 0.4), (0.3, 1.5), (0.6, 2.1), (0.9, 1.6), (1.15, 0.4)], 26);
    c.glow().turned(v(0.0, 7.0, 0.0), Vec3::Y, &[(0.0, 0.5), (2.05, 0.28)], 14);
    // Beside it: the dish that aims, cooling plant.
    dish(c, v(-6.4, G, 5.6), 1.35, pale(), 0.5);
    c.bevel = 0.05;
    chiller(c, v(6.4, G, 5.6), v(1.8, 1.1, 1.8), grey());
    vessel(c, v(6.5, G, -5.8), 0.9, 1.9, pale(), orange());
    vessel(c, v(-6.5, G, -5.8), 0.9, 1.9, pale(), orange());
    lamp(c, v(-2.6, G, 7.5), 3.0);
    lamp(c, v(2.6, G, 7.5), 3.0);
    done(finish())
}
