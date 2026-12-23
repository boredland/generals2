//! The EU's buildings: clean grey blocks with cut corners, orange trim and lit glass.

use super::factory::{chiller, lamp, ventilator};
use super::kit::eu::*;
use super::kit::*;
use super::tanks::{turn, v};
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

/// The cannon turret: a howitzer on a turntable in a ring of armoured walls, shells to hand.
pub(super) fn cannon_turret(c: &mut Clay) -> Finish {
    pad(c, 4.1, 1.1);
    c.bevel = 0.06;
    let ring = |w: f32| oct([-w, w, -w, w], w * 0.58);
    c.paint(slate()).plan(G, G + 0.35, 0.05, &ring(3.6));
    for (k, p) in ring(3.15).into_iter().enumerate() {
        let q = ring(3.15)[(k + 1) % 8];
        let (a, b) = (Vec2::from(p), Vec2::from(q));
        let m = (a + b) / 2.0;
        let out = m.x.atan2(m.y);
        c.set(v(m.x, G + 0.3, m.y), turn(out, 0.0, 0.0), |c| {
            let w = a.distance(b) / 2.0 - 0.06;
            clad(c).tapered(0.0, [-w, w, -0.35, 0.45], 1.35, [-w + 0.1, w - 0.1, -0.3, 0.1]);
            c.paint(pale()).cuboid(v(0.0, 1.38, -0.1), v(2.0 * w - 0.1, 0.16, 0.5));
            if k % 2 == 0 {
                c.paint(rgb(0.08, 0.08, 0.09)).cuboid(v(0.0, 0.95, 0.24), v(w * 1.1, 0.18, 0.16));
            } else {
                c.team()
                    .set(v(0.0, 0.78, 0.3), turn(0.0, -0.25, 0.0), |c| c.cuboid(Vec3::ZERO, v(w * 1.2, 0.55, 0.06)));
            }
        });
    }
    c.stuff(Slot::Deck, Vec3::ONE, 0.3).turned(v(0.0, G + 0.3, 0.0), Vec3::Y, &[(0.0, 2.5), (0.12, 2.5)], 24);
    c.matte(rgb(0.35, 0.36, 0.28));
    for k in 0..7 {
        c.turned(v(-2.0 + k as f32 * 0.24, G + 0.42, -2.1), Vec3::Y, &[(0.0, 0.1), (0.5, 0.1), (0.8, 0.02)], 8);
    }
    // The gun.
    let hub = v(0.0, 0.75, 0.0);
    c.paint(dark()).turned(hub, Vec3::Y, &[(0.0, 1.5), (0.25, 1.45), (0.27, 1.2)], 22);
    c.moving(Motion::Turret(hub));
    c.set(hub + Vec3::Y * 0.25, FLAT, |c| {
        c.paint(grey());
        c.both(|c| {
            c.slab(0.62, 0.92, &[(-1.3, 0.0), (0.9, 0.0), (0.75, 0.9), (0.1, 1.55), (-0.6, 1.55)]);
            c.paint(orange()).cuboid(v(0.95, 0.2, -0.2), v(0.06, 0.12, 1.8));
        });
        c.cuboid(v(0.0, 0.15, -0.3), v(1.5, 0.3, 2.0));
        c.team().cuboid(v(0.0, 1.62, -0.45), v(1.9, 0.08, 0.7));
        c.paint(pale()).cuboid(v(0.0, 1.5, -0.45), v(1.9, 0.18, 0.8));
        glass(c).cuboid(v(1.05, 0.95, 0.2), v(0.3, 0.3, 0.4));
    });
    let trunnion = hub + v(0.0, 1.15, -0.1);
    c.moving(Motion::Barrel { pivot: hub, trunnion });
    c.paint(slate()).cuboid(trunnion + v(0.0, 0.0, 0.1), v(1.1, 0.8, 1.3));
    let bore = [
        (0.0, 0.32),
        (0.7, 0.30),
        (0.75, 0.21),
        (2.6, 0.18),
        (2.65, 0.25),
        (2.9, 0.25),
        (2.95, 0.18),
        (3.3, 0.18),
        (3.35, 0.3),
        (3.9, 0.3),
        (3.9, 0.17),
        (3.6, 0.16),
    ];
    c.paint(grey()).turned(trunnion + v(0.0, 0.0, 0.6), Vec3::Z, &bore, 14);
    c.paint(orange()).turned(trunnion + v(0.0, 0.0, 2.3), Vec3::Z, &[(0.0, 0.205), (0.2, 0.203)], 14);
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

/// The supply drop zone: a marked field with corner lights, a beacon and what fell last.
pub(super) fn drop_zone(c: &mut Clay) -> Finish {
    pad(c, 4.4, 0.9);
    drive(c, [-3.7, 3.7, -3.7, 3.7], 0.6);
    c.set(v(0.0, G + 0.04, 0.0), FLAT, |c| {
        c.paint(orange());
        for k in 0..4 {
            c.set(Vec3::ZERO, turn(k as f32 * PI / 2.0, 0.0, 0.0), |c| {
                c.mark(&[(-3.5, 3.5), (-1.6, 3.5), (-1.6, 3.2), (-3.2, 3.2), (-3.5, 3.2)]);
                c.mark(&[(-3.5, 3.2), (-3.2, 3.2), (-3.2, 1.6), (-3.5, 1.6)]);
            });
        }
        c.team();
        for k in 0..4 {
            c.set(Vec3::ZERO, turn((k as f32 + 0.5) * PI / 2.0, 0.0, 0.0), |c| {
                c.mark(&[(-0.42, 2.6), (0.42, 2.6), (0.42, 0.0), (0.0, -0.42), (-0.42, 0.0)]);
            });
        }
    });
    for (x, z) in [(-3.8, -3.8), (3.8, -3.8), (3.8, 3.8), (-3.8, 3.8)] {
        c.paint(slate()).turned(v(x, G, z), Vec3::Y, &[(0.0, 0.32), (0.3, 0.26), (0.5, 0.2)], 10);
        c.glow().turned(v(x, G + 0.5, z), Vec3::Y, &[(0.0, 0.16), (0.16, 0.13), (0.22, 0.0)], 10);
    }
    // The beacon: a mast with a turning light.
    let hut = [-3.7, -1.7, -3.6, -1.9];
    let top = block(c, hut, 0.3, G, 2.1, 0.04, dark(), pale());
    trim(c, hut, 0.3, top);
    wall(c, hut, 0, |c, _| panes(c, -0.7, 0.7, 1.5, 0.5, 2, 91));
    wall(c, hut, 1, |c, _| door(c, 0.0, orange()));
    lattice(c, v(-3.0, top, -2.9), 0.5, 0.3, 3.0, 5);
    dish(c, v(-3.0, top + 3.0, -2.9), 0.6, pale(), 1.6);
    // A pallet still in its canopy, and what has been unpacked.
    let buff = rgb(0.42, 0.40, 0.33);
    let green = rgb(0.30, 0.34, 0.30);
    crate_(c, v(2.4, G, -2.3), 0.3, 1.5, buff);
    c.set(v(2.6, G + 1.35, -2.2), turn(0.4, 0.12, 0.1), |c| {
        c.matte(rgb(0.70, 0.70, 0.66)).lump(v(0.3, 0.1, 0.2), FLAT, v(2.5, 0.42, 2.1), 14);
        c.team().lump(v(-0.2, 0.22, -0.1), turn(0.6, 0.0, 0.0), v(1.7, 0.36, 1.0), 12);
    });
    crate_(c, v(0.7, G, -3.1), -0.2, 1.1, green);
    crate_(c, v(3.2, G, -0.4), 0.1, 1.0, green);
    crate_(c, v(3.1, G, 0.9), -0.3, 0.8, buff);
    barrel(c, -0.6, -3.4, orange());
    barrel(c, -0.2, -2.7, slate());
    done(finish())
}

/// The airfield: a runway along the front, four faceted shelters behind it and the tower.
pub(super) fn airfield(c: &mut Clay) -> Finish {
    apron(c, [-14.2, 14.2, -8.6, 8.6], 1.8);
    runway(c, [-13.4, 13.4, 3.6, 7.4], rgb(0.82, 0.82, 0.79));
    drive(c, [-13.2, 6.0, -2.6, 2.6], 0.62);
    for (k, x) in [-11.0, -6.6, -2.2, 2.2].into_iter().enumerate() {
        shelter(c, v(x, G, -8.0), 1.85, 2.7, 5.2, 0.22, 6, grey(), pale());
        c.team();
        c.set(v(x, G + 2.99, -5.6), FLAT, |c| c.cuboid(Vec3::ZERO, v(1.5, 0.1, 2.0)));
        c.set(v(x, G + 0.04, 0.4), FLAT, |c| {
            c.paint(orange());
            c.mark(&[(-0.07, 2.9), (0.07, 2.9), (0.07, -4.6), (-0.07, -4.6)]);
            for s in [-1.0, 1.0] {
                c.mark(&[
                    (s * 1.7 - 0.06, -0.4),
                    (s * 1.7 + 0.06, -0.4),
                    (s * 1.7 + 0.06, -2.8),
                    (s * 1.7 - 0.06, -2.8),
                ]);
            }
            c.set(v(-1.0, 0.0, 1.6), FLAT, |c| c.stencil(["1", "2", "3", "4"][k], 0.9));
        });
        // A trolley with bombs by every other one.
        if k % 2 == 1 {
            c.paint(slate()).cuboid(v(x + 2.2, G + 0.35, -1.6), v(0.7, 0.16, 1.7));
            c.paint(rgb(0.30, 0.34, 0.30));
            for s in [-0.18, 0.18] {
                let ring = [(0.0, 0.05), (0.2, 0.15), (1.0, 0.15), (1.4, 0.0)];
                c.turned(v(x + 2.2 + s, G + 0.58, -2.3), Vec3::Z, &ring, 9);
            }
        }
    }
    // The terminal, and the tower at its corner: a stalk under a cab of leaning glass.
    let hall = [5.6, 13.2, -7.9, -3.4];
    let low = block(c, hall, 0.9, G, 3.2, 0.08, dark(), pale());
    trim(c, hall, 0.9, low);
    wall(c, hall, 0, |c, _| {
        panes(c, -3.0, 0.4, 2.1, 0.7, 4, 140);
        door(c, 1.5, orange());
        c.team().cuboid(v(-1.0, 2.86, 0.05), v(4.4, 0.3, 0.16));
    });
    for side in [1, 2, 3] {
        wall(c, hall, side, |c, len| {
            c.paint(grey());
            ribs(c, len - 2.0, G, 2.8, (len / 1.6) as usize, 0.32, 0.36);
            panes(c, -len * 0.3, len * 0.3, 2.3, 0.5, (len / 1.6) as usize, 141 + side as u32);
        });
    }
    let ring = |w: f32| oct([-w, w, -w, w], w * 0.55);
    c.set(v(11.0, 0.0, -5.6), FLAT, |c| {
        c.bevel = 0.06;
        clad(c).plan(low - 0.1, 7.2, 0.25, &ring(1.35));
        c.paint(orange()).plan(6.2, 6.4, 0.0, &ring(1.22));
        c.paint(slate()).plan(7.15, 7.5, -0.6, &ring(1.3));
        c.paint(pale()).plan(7.5, 7.85, 0.0, &ring(2.0));
        glass(c).plan(7.85, 9.1, -0.32, &ring(1.75));
        c.paint(slate());
        for p in ring(1.8) {
            c.rod(v(p.0, 7.8, p.1), v(p.0 * 1.17, 9.15, p.1 * 1.17), 0.08, 5);
        }
        c.glow().plan(8.0, 8.12, 0.0, &ring(1.82));
        c.paint(pale()).plan(9.1, 9.45, 0.15, &ring(2.35));
        c.team().plan(9.44, 9.53, 0.04, &ring(1.85));
        dish(c, v(0.0, 9.45, 0.0), 0.85, pale(), 1.3);
    });
    lattice(c, v(7.0, low, -6.5), 0.8, 0.35, 3.4, 4);
    aerial(c, v(7.0, low + 3.4, -6.5), 1.6);
    c.bevel = 0.05;
    chiller(c, v(8.6, low, -5.0), v(1.5, 0.8, 1.2), grey());
    // Fuel, a wind sock's mast, lamps.
    for z in [-1.6, 0.4] {
        c.paint(pale());
        let tank = [(0.0, 0.3), (0.15, 0.75), (3.4, 0.75), (3.55, 0.3)];
        c.turned(v(8.6, G + 0.95, z), Vec3::X, &tank, 16);
        c.paint(orange()).turned(v(9.9, G + 0.95, z), Vec3::X, &[(0.0, 0.77), (0.5, 0.77)], 16);
        c.paint(slate());
        for x in [9.2, 11.6] {
            c.cuboid(v(x, G + 0.25, z), v(0.3, 0.5, 1.3));
        }
    }
    rail(c, &[v(7.8, G, 1.7), v(12.9, G, 1.7), v(12.9, G, -2.8)], 0.8);
    flag(c, v(-13.4, G, 8.0), 5.4);
    lamp(c, v(-13.4, G, -0.6), 3.4);
    lamp(c, v(4.5, G, -1.4), 3.4);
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
