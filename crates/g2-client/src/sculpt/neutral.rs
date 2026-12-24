//! What a map comes with: heaps of supplies, oil and the derricks each side pumps it with, and
//! the houses of the people who live there.

use super::gla_buildings::{awning, ground, window, wood};
use super::kit::*;
use super::tanks::{turn, v};
use super::yard::*;
use super::*;

fn olive() -> Vec3 {
    rgb(0.33, 0.35, 0.21)
}

fn pine() -> Vec3 {
    rgb(0.52, 0.39, 0.23)
}

/// A finish of nobody's: sun-bleached, dusty at the foot.
fn plain() -> Finish {
    Finish { dusty: 0.6, grain: 1.2, ..done(gla::finish()) }
}

/// A slatted case `size` across on its battens, lashed with two bands.
fn case(c: &mut Clay, at: Vec3, yaw: f32, size: Vec3, tint: Vec3) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        let (x, z) = (size.x / 2.0, size.z / 2.0);
        c.matte(tint * 0.6);
        c.both(|c| c.cuboid(v(x * 0.6, 0.06, 0.0), v(0.16, 0.12, size.z)));
        c.bevel = 0.03;
        c.matte(tint).tapered(
            0.12,
            [-x + 0.03, x - 0.03, -z + 0.03, z - 0.03],
            size.y,
            [-x + 0.03, x - 0.03, -z + 0.03, z - 0.03],
        );
        c.matte(tint * 1.25);
        let n = (size.y / 0.3) as usize;
        for k in 0..n {
            let y = 0.12 + (k as f32 + 0.5) * (size.y - 0.12) / n as f32;
            for s in [-1.0, 1.0] {
                c.cuboid(v(0.0, y, s * z), v(size.x, 0.2, 0.05));
                c.cuboid(v(s * x, y, 0.0), v(0.05, 0.2, size.z));
            }
        }
        c.matte(tint * 0.75);
        for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            c.cuboid(v(sx * x, size.y / 2.0 + 0.03, sz * z), v(0.14, size.y - 0.06, 0.14));
        }
        c.metal(rgb(0.16, 0.16, 0.16));
        for z in [-z * 0.5, z * 0.5] {
            c.cuboid(v(0.0, size.y / 2.0 + 0.05, z), v(size.x + 0.09, size.y - 0.04, 0.07));
        }
    });
}

/// A pallet of filled sacks, `n` courses high.
fn sacks(c: &mut Clay, at: Vec3, yaw: f32, n: u32, seed: u32) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        c.matte(pine() * 0.7);
        for x in [-0.55, 0.0, 0.55] {
            c.cuboid(v(x, 0.08, 0.0), v(0.3, 0.16, 1.5));
        }
        for row in 0..n {
            for k in 0..4 {
                let (x, z) = [(-0.36, -0.36), (0.36, -0.36), (0.36, 0.36), (-0.36, 0.36)][k as usize];
                c.matte(gla::sack() * (0.85 + 0.35 * scatter(seed + row * 7 + k)));
                let yaw = if row % 2 == 0 { 0.0 } else { PI / 2.0 } + 0.15 * (scatter(seed + k + row) - 0.5);
                c.lump(v(x, 0.3 + row as f32 * 0.26, z), turn(yaw, 0.0, 0.0), v(0.78, 0.32, 0.66), 9);
            }
        }
    });
}

/// The supply pile: cases, sacks and drums stacked on a bed of planks, a net over the tallest.
pub(super) fn supply_pile(c: &mut Clay) -> Finish {
    c.speck = 0.6;
    c.bevel = 0.03;
    for k in 0..10 {
        let x = (k as f32 - 4.5) * 0.74;
        c.matte(pine() * (0.55 + 0.3 * scatter(k + 3)));
        c.cuboid(v(x, 0.08, 0.05 * (scatter(k + 30) - 0.5)), v(0.68, 0.16, 7.0 + 0.5 * scatter(k + 50)));
    }
    let (blue, tan) = (rgb(0.27, 0.38, 0.46), gla::tan());
    // The heap in the middle, three high.
    for (x, z, yaw, tint) in [
        (-0.95, -0.9, 0.03, olive()),
        (0.95, -0.95, -0.04, pine()),
        (-0.95, 0.95, -0.02, pine() * 0.85),
        (0.98, 0.95, 0.05, olive() * 1.15),
    ] {
        case(c, v(x, 0.16, z), yaw, v(1.75, 1.45, 1.75), tint);
    }
    case(c, v(-0.55, 1.62, -0.6), 0.1, v(1.6, 1.25, 1.75), tan);
    case(c, v(0.95, 1.62, 0.55), -0.12, v(1.4, 1.1, 1.6), olive());
    case(c, v(-0.35, 2.88, -0.5), -0.2, v(1.15, 0.85, 1.2), pine());
    // Round it: a long blue case, sacks, drums, a smaller stack and an open one.
    case(c, v(-2.75, 0.16, 0.9), 0.05, v(1.15, 1.0, 2.6), blue);
    case(c, v(-2.7, 1.17, 0.5), -0.1, v(1.0, 0.75, 1.2), olive());
    sacks(c, v(-2.6, 0.16, -1.9), 0.1, 4, 11);
    sacks(c, v(2.75, 0.16, -0.2), -0.12, 3, 47);
    case(c, v(2.6, 0.16, 2.5), 0.3, v(1.3, 0.95, 1.3), tan * 0.9);
    case(c, v(0.3, 0.16, 2.95), -0.06, v(2.2, 0.8, 1.1), olive());
    for (k, (x, z)) in [(2.3, -2.4), (2.98, -2.2), (2.65, -2.95), (1.6, -2.85)].into_iter().enumerate() {
        c.paint([rgb(0.50, 0.24, 0.12), blue, rgb(0.50, 0.24, 0.12), olive()][k]);
        drum(c, v(x, 0.16, z), Vec3::Y, 1.05, 0.33);
    }
    c.paint(blue);
    drum(c, v(-1.6, 0.5, 2.95), v(1.0, 0.0, 0.15), 1.05, 0.33);
    // Oilcloth thrown over the back of the heap, its edge lashed down in folds.
    c.matte(rgb(0.30, 0.34, 0.24));
    c.sheet((14, 10), 0.05, |u, t| {
        let x = -1.5 + 3.4 * u;
        let over = [(0.35, 2.75), (-0.45, 2.98), (-1.55, 2.86), (-1.95, 1.6), (-2.3, 0.55)];
        let at = t * 4.0;
        let k = (at as usize).min(3);
        let (a, b, f) = (over[k], over[k + 1], at - k as f32);
        // It lies lower where nothing holds it up.
        let low = ((x - 0.35).max(0.0) * 1.1).min(1.15) * (1.0 - t * 0.6);
        let fold = 0.07 * (u * 26.0).sin() * (0.2 + t);
        v(x + 0.12 * (t * 5.0).sin(), (a.1 + (b.1 - a.1) * f - low).max(0.3), a.0 + (b.0 - a.0) * f - fold)
    });
    c.matte(gla::sack() * 0.7);
    for x in [-1.1, 0.1, 1.3] {
        c.wire(&[v(x, 1.5, -2.08), v(x - 0.1, 0.65, -2.4), v(x, 0.18, -2.75)], 0.03, 5);
    }
    plain()
}

/// An oil seep: a black pool in soaked ground, stones, and an old capped well.
pub(super) fn oil_well(c: &mut Clay) -> Finish {
    c.speck = 0.7;
    let blot = |r: f32, seed: u32, rough: f32| {
        (0..26)
            .map(|k| {
                let a = k as f32 * TAU / 26.0;
                let r = r * (1.0 + rough * (0.6 * (3.0 * a + seed as f32).sin() + 0.4 * (5.0 * a).cos()));
                (a.sin() * r, a.cos() * r * 0.88)
            })
            .collect::<Vec<_>>()
    };
    c.bevel = 0.0;
    c.matte(rgb(0.22, 0.17, 0.11)).plan(0.0, 0.05, 0.02, &blot(4.5, 4, 0.09));
    c.matte(rgb(0.09, 0.07, 0.05)).plan(0.0, 0.08, 0.05, &blot(3.8, 2, 0.12));
    c.stuff(Slot::Oil, Vec3::ONE, 0.0).plan(0.0, 0.11, 0.05, &blot(3.2, 1, 0.13));
    c.set(v(3.2, 0.0, 2.4), FLAT, |c| c.plan(0.0, 0.1, 0.04, &blot(0.75, 5, 0.12)));
    c.set(v(-3.3, 0.0, -2.0), FLAT, |c| c.plan(0.0, 0.1, 0.04, &blot(0.5, 3, 0.12)));
    for k in 0..15u32 {
        let a = k as f32 * TAU / 15.0 + scatter(k);
        let (r, s) = (3.7 + 0.9 * scatter(k + 20), 0.3 + 0.6 * scatter(k + 40));
        c.matte(rgb(0.40, 0.34, 0.26) * (0.6 + 0.5 * scatter(k + 60)));
        let q = turn(a, 0.3, 0.2);
        c.lump(v(a.sin() * r, s * 0.15, a.cos() * r * 0.88), q, v(s, s * 0.6, s * 0.8), 6);
    }
    // The well: a stained footing, flanges, a valve on top, one seep down its side.
    c.bevel = 0.03;
    c.stuff(Slot::Concrete, Vec3::splat(0.6), 0.0).plan(0.0, 0.24, 0.04, &oct([-0.75, 0.75, -0.75, 0.75], 0.25));
    c.metal(rgb(0.36, 0.20, 0.12));
    let pipe =
        [(0.0, 0.42), (0.1, 0.42), (0.11, 0.24), (0.42, 0.24), (0.43, 0.36), (0.55, 0.36), (0.56, 0.2), (0.8, 0.2)];
    c.turned(v(0.0, 0.22, 0.0), Vec3::Y, &pipe, 14);
    c.metal(rgb(0.16, 0.13, 0.11));
    for k in 0..8 {
        let (s, z) = (k as f32 * TAU / 8.0).sin_cos();
        c.turned(v(s * 0.34, 0.2, z * 0.34), Vec3::Y, &[(0.0, 0.04), (0.16, 0.04)], 6);
    }
    c.rod(v(0.0, 0.78, -0.45), v(0.0, 0.78, 0.45), 0.11, 9);
    c.paint(rgb(0.72, 0.30, 0.08));
    hoop(c, v(0.0, 0.78, 0.46), Vec3::Z, 0.27, 0.05);
    c.rod(v(-0.24, 0.78, 0.49), v(0.24, 0.78, 0.49), 0.03, 5);
    c.rod(v(0.0, 0.54, 0.49), v(0.0, 1.02, 0.49), 0.03, 5);
    // Whoever drilled here left stakes and a few planks.
    for (x, z, lean) in [(-2.6, 3.0, 0.1), (3.6, -1.5, -0.15), (-4.0, 0.7, 0.2)] {
        c.matte(wood()).rod(v(x, 0.0, z), v(x + lean, 1.15, z), 0.06, 5);
        c.paint(rgb(0.72, 0.30, 0.08)).rod(v(x + lean * 0.8, 0.88, z), v(x + lean, 1.17, z), 0.065, 5);
    }
    for (x, yaw) in [(0.9, 0.2), (1.35, 0.05)] {
        c.matte(wood() * 1.2).set(v(x, 0.17, 2.6), turn(yaw, 0.0, 0.03), |c| c.cuboid(Vec3::ZERO, v(0.34, 0.08, 2.4)));
    }
    Finish { dusty: 0.15, ..plain() }
}

/// How a side builds its derrick.
struct Rig {
    frame: Vec3,
    beam: Vec3,
    head: Vec3,
    tank: Vec3,
    band: Vec3,
}

/// A pumpjack, nodding while it pumps, its tanks and the pipes between.
fn pump(c: &mut Clay, rig: &Rig) {
    // Where the well was, a footing swallows it; a gearbox and a motor stand behind.
    c.bevel = 0.05;
    let z0 = -0.9;
    c.stuff(Slot::Concrete, Vec3::splat(0.85), 0.2);
    c.tapered(G, [-3.4, 1.2, z0 - 0.85, z0 + 1.5], G + 0.4, [-3.3, 1.1, z0 - 0.75, z0 + 1.4]);
    c.metal(rig.frame);
    for s in [-0.45, 0.45] {
        c.cuboid(v(-1.1, G + 0.5, z0 + s), v(4.6, 0.22, 0.2));
    }
    let top = v(-0.1, 4.7, z0);
    for (x, s) in [(-1.0, -1.0f32), (-1.0, 1.0), (0.85, -1.0), (0.85, 1.0)] {
        c.rod(v(x, G + 0.4, z0 + s * 0.75), top + v(x * 0.12, -0.12, s * 0.26), 0.11, 6);
    }
    for (y, k) in [(1.7, 0.72), (3.0, 0.45)] {
        for s in [-1.0f32, 1.0] {
            c.rod(v(-1.05 * k, y, z0 + s * 0.8 * k), v(0.8 * k, y, z0 + s * 0.8 * k), 0.06, 5);
            c.rod(v(s * 0.9 * k - 0.1, y, z0 - 0.8 * k), v(s * 0.9 * k - 0.1, y, z0 + 0.8 * k), 0.06, 5);
        }
    }
    gunmetal(c).rod(top - Vec3::Z * 0.42, top + Vec3::Z * 0.42, 0.17, 12);
    c.paint(rig.beam);
    c.cuboid(v(-2.35, G + 1.05, z0), v(1.15, 1.1, 0.95));
    c.paint(rig.frame);
    c.turned(v(-2.35, G + 1.35, z0 - 0.62), Vec3::Z, &[(0.0, 0.36), (0.08, 0.42), (1.16, 0.42), (1.24, 0.36)], 16);
    // The belt's guard and the motor that drives it.
    c.paint(rig.head);
    c.set(v(-2.35, 0.0, z0 + 0.72), turn(PI / 2.0, 0.0, 0.0), |c| {
        c.slab(-0.09, 0.09, &[(-0.5, 0.95), (0.35, 0.85), (0.5, 1.15), (0.5, 2.0), (-0.35, 2.15), (-0.6, 1.7)]);
    });
    c.paint(rig.frame * 1.3);
    c.turned(v(-3.1, G + 0.75, z0 + 0.25), Vec3::Z, &[(0.0, 0.2), (0.06, 0.3), (0.75, 0.3), (0.85, 0.2)], 12);

    let (swing, rate) = (0.16, 2.2);
    let arm = 2.95;
    c.moving(Motion::Ride { pivot: top, swing, rate });
    // The pitman arms, down behind to the gearbox.
    c.metal(rig.frame * 1.2);
    for s in [-0.38, 0.38] {
        c.rod(v(-2.35, 1.75, z0 + s), v(-2.35, 4.72, z0 + s), 0.07, 6);
    }
    c.moving(Motion::Nod { pivot: top, swing, rate });
    c.set(top + Vec3::Y * 0.22, turn(PI / 2.0, 0.0, 0.0), |c| {
        // The beam: flanges and a web, stiffened; `z` runs along it here.
        c.paint(rig.beam);
        c.cuboid(v(0.0, 0.24, 0.0), v(0.5, 0.09, 5.3));
        c.cuboid(v(0.0, -0.24, 0.0), v(0.5, 0.09, 5.3));
        c.cuboid(v(0.0, 0.0, 0.0), v(0.14, 0.46, 5.3));
        for k in 0..8 {
            c.cuboid(v(0.0, 0.0, -2.4 + k as f32 * 0.68), v(0.42, 0.42, 0.06));
        }
        c.team().cuboid(v(0.0, 0.31, 0.95), v(0.44, 0.06, 1.9));
        // The horse head, its nose an arc about the bearing.
        let arc = |r: f32, a: f32| (a.cos() * r, a.sin() * r - 0.22);
        let mut head: Vec<_> = (0..=8).map(|k| arc(arm, -0.36 + k as f32 * 0.085)).collect();
        head.extend([(2.35, 0.75), (2.1, 0.35), (2.1, -0.35), (2.3, -0.9)]);
        c.paint(rig.head);
        c.slab(-0.24, 0.24, &head);
        gunmetal(c);
        for x in [-0.12, 0.12] {
            let line: Vec<_> =
                (0..=5).map(|k| arc(arm + 0.03, -0.3 + k as f32 * 0.12)).map(|(z, y)| v(x, y, z)).collect();
            c.wire(&line, 0.03, 4);
        }
        // Weights hung on the other end.
        c.paint(rig.frame);
        for k in 0..4 {
            c.cuboid(v(0.0, -0.1, -2.72 + k as f32 * 0.15), v(1.0, 0.95 - 0.08 * k as f32, 0.11));
        }
    });
    let bore = top.x + arm + 0.03;
    // A pivot a hair off the arms': what rides about the same one is one piece and rises as one.
    c.moving(Motion::Ride { pivot: top + Vec3::Z * 0.01, swing, rate });
    gunmetal(c);
    for s in [-0.12, 0.12] {
        c.rod(v(bore, 3.05, z0 + s), v(bore, 4.75, z0 + s), 0.03, 5);
    }
    c.cuboid(v(bore, 3.02, z0), v(0.16, 0.14, 0.42));
    c.metal(rgb(0.62, 0.62, 0.6)).rod(v(bore, 1.35, z0), v(bore, 3.05, z0), 0.05, 7);
    c.moving(Motion::Still);

    // The wellhead: flanges, valves with their wheels, a pipe away.
    gunmetal(c);
    let head = [
        (0.0, 0.5),
        (0.14, 0.5),
        (0.15, 0.28),
        (0.5, 0.28),
        (0.51, 0.42),
        (0.64, 0.42),
        (0.65, 0.22),
        (1.05, 0.22),
        (1.06, 0.3),
        (1.22, 0.3),
        (1.23, 0.12),
        (1.55, 0.1),
    ];
    c.turned(v(bore, G, z0), Vec3::Y, &head, 14);
    c.rod(v(bore, G + 0.82, z0 - 0.7), v(bore, G + 0.82, z0 + 0.7), 0.13, 9);
    c.paint(rig.head);
    for s in [-0.72, 0.72] {
        hoop(c, v(bore, G + 0.82, z0 + s - 0.02), Vec3::Z, 0.26, 0.05);
        c.rod(v(bore - 0.24, G + 0.82, z0 + s), v(bore + 0.24, G + 0.82, z0 + s), 0.03, 4);
        c.rod(v(bore, G + 0.58, z0 + s), v(bore, G + 1.06, z0 + s), 0.03, 4);
    }

    // Two tanks with a gangway between, a separator lying before the well, pipes to join them.
    for (x, h) in [(-2.75, 2.5), (-0.6, 2.2)] {
        vessel(c, v(x, G, 2.25), 0.95, h, rig.tank, rig.band);
        c.team();
        hoop(c, v(x, G + h * 0.45, 2.25), Vec3::Y, 1.0, 0.2);
    }
    c.metal(rig.frame);
    c.cuboid(v(-1.65, G + 2.62, 2.25), v(2.1, 0.08, 0.6));
    rail(c, &[v(-2.5, G + 2.66, 1.95), v(-0.8, G + 2.66, 1.95)], 0.7);
    rail(c, &[v(-2.5, G + 2.66, 2.55), v(-0.8, G + 2.66, 2.55)], 0.7);
    c.paint(rig.tank);
    let shell = [(0.0, 0.15), (0.1, 0.42), (0.28, 0.55), (1.75, 0.55), (1.93, 0.42), (2.03, 0.15)];
    c.turned(v(1.15, G + 0.95, 2.3), Vec3::X, &shell, 16);
    c.stuff(Slot::Concrete, Vec3::splat(0.8), 0.0);
    for x in [1.6, 2.65] {
        c.cuboid(v(x, G + 0.25, 2.3), v(0.3, 0.6, 1.0));
    }
    c.metal(rgb(0.45, 0.43, 0.38));
    c.wire(
        &[v(bore, G + 0.35, z0 + 0.2), v(bore, G + 0.35, 1.35), v(2.2, G + 0.35, 1.35), v(2.2, G + 0.9, 1.9)],
        0.1,
        8,
    );
    c.wire(&[v(1.2, G + 1.0, 2.3), v(0.75, G + 1.0, 2.3), v(0.3, G + 0.6, 2.3), v(-0.6, G + 0.6, 2.3)], 0.09, 8);
    c.wire(&[v(-1.4, G + 0.3, 2.25), v(-2.2, G + 0.3, 2.25)], 0.1, 8);
}

/// Where the gas that comes up with the oil burns.
fn flare(c: &mut Clay, x: f32, z: f32, tint: Vec3) {
    c.paint(tint);
    c.turned(v(x, G, z), Vec3::Y, &[(0.0, 0.4), (0.2, 0.38), (0.22, 0.13), (5.2, 0.1), (5.25, 0.18), (5.7, 0.2)], 10);
    c.metal(rgb(0.2, 0.2, 0.2));
    for k in 0..3 {
        let (s, w) = (k as f32 * TAU / 3.0 + 0.5).sin_cos();
        c.rod(v(x + s * 0.75, G, z + w * 0.75), v(x, 4.0, z), 0.02, 4);
    }
    c.matte(rgb(1.0, 0.42, 0.06)).turned(
        v(x, G + 5.6, z),
        Vec3::Y,
        &[(0.0, 0.14), (0.2, 0.17), (0.55, 0.08), (0.85, 0.0)],
        9,
    );
    c.matte(rgb(1.0, 0.80, 0.30)).turned(v(x, G + 5.62, z), Vec3::Y, &[(0.0, 0.17), (0.12, 0.18), (0.26, 0.1)], 9);
}

pub(super) fn eu_derrick(c: &mut Clay) -> Finish {
    use eu::*;
    pad(c, 4.2, 0.9);
    pump(c, &Rig { frame: slate(), beam: pale(), head: orange(), tank: pale(), band: orange() });
    stripes(c, 1.8, 3.9, -2.3, 0.3, orange());
    flare(c, -3.5, -3.3, grey());
    // A cabinet of switchgear, a lamp on a mast.
    c.bevel = 0.04;
    c.paint(grey()).cuboid(v(1.0, G + 0.85, -3.2), v(1.9, 1.7, 0.9));
    c.paint(slate()).cuboid(v(1.0, G + 1.74, -3.2), v(2.05, 0.1, 1.05));
    c.paint(dark());
    for x in [0.4, 1.0, 1.6] {
        c.cuboid(v(x, G + 0.8, -2.73), v(0.5, 1.3, 0.05));
    }
    c.glow().cuboid(v(1.0, G + 1.55, -2.72), v(1.5, 0.08, 0.06));
    c.metal(slate());
    rail(
        c,
        &[v(3.85, G, 0.6), v(3.85, G, 3.3), v(3.3, G, 3.85), v(-3.3, G, 3.85), v(-3.9, G, 3.2), v(-3.9, G, 0.8)],
        0.9,
    );
    done(finish())
}

pub(super) fn apa_derrick(c: &mut Clay) -> Finish {
    use apa::*;
    pad(c, 4.2, 0.5);
    pump(c, &Rig { frame: deep(), beam: steel(), head: red(), tank: steel() * 1.1, band: red() });
    flare(c, -3.5, -3.3, deep());
    // Blast walls of cast blocks, a hut with a stove pipe.
    c.bevel = 0.05;
    for k in 0..5 {
        c.stuff(Slot::Concrete, Vec3::splat(0.75 + 0.08 * (k % 2) as f32), 0.2);
        let z = -2.6 + k as f32 * 0.78;
        c.tapered(G, [3.55, 4.05, z - 0.36, z + 0.36], G + 1.05, [3.68, 3.92, z - 0.36, z + 0.36]);
    }
    clad(c).tapered(G, [0.0, 2.1, -3.9, -2.55], G + 1.75, [0.08, 2.02, -3.82, -2.63]);
    c.paint(deep()).tapered(G + 1.72, [-0.2, 2.3, -4.05, -2.35], G + 2.1, [0.4, 1.7, -3.5, -2.95]);
    c.paint(red()).cuboid(v(1.05, G + 0.7, -2.55), v(0.7, 1.4, 0.1));
    c.glow().cuboid(v(1.05, G + 1.52, -2.55), v(0.5, 0.1, 0.12));
    gunmetal(c).rod(v(1.75, G + 1.8, -3.5), v(1.75, G + 2.9, -3.5), 0.09, 7);
    barrel(c, 2.75, -3.4, red());
    barrel(c, 3.3, -2.95, deep());
    done(finish())
}

pub(super) fn gla_derrick(c: &mut Clay) -> Finish {
    use gla::*;
    ground(c, 4.3);
    pump(c, &Rig { frame: rust(), beam: sand(), head: primer(), tank: tan(), band: rust() });
    flare(c, -3.4, -3.2, rust());
    // Patches on the tanks, drums waiting to be filled, bags, a shade for the watchman.
    for (x, y, a, tint) in [(-2.75, 1.5, -0.7, blue()), (-0.6, 1.1, 0.8, green()), (-2.75, 0.9, 0.6, primer())] {
        c.set(v(x, G + y, 2.25), turn(a, 0.0, 0.06), |c| c.paint(tint).cuboid(v(0.0, 0.0, 0.96), v(0.7, 0.55, 0.06)));
    }
    for (k, (x, z)) in [(3.5, 0.3), (3.6, 1.0), (3.0, 0.6), (3.55, -2.6)].into_iter().enumerate() {
        barrel(c, x, z, [rust(), blue(), green(), primer()][k]);
    }
    c.set(v(-3.9, G, -1.9), turn(PI / 2.0, 0.0, 0.0), |c| bags(c, Vec3::ZERO, 5, 610));
    c.set(v(1.4, G, 3.75), FLAT, |c| bags(c, Vec3::ZERO, 6, 640));
    awning(c, v(1.4, 2.35, -3.8), 0.0, 2.4, 1.7, 0.35, tan(), false);
    c.matte(wood());
    for x in [0.3, 2.5] {
        c.rod(v(x, G, -3.8), v(x, 2.4, -3.8), 0.07, 5);
    }
    crate_(c, v(0.9, G, -3.2), 0.3, 0.6, wood() * 1.4);
    done(finish())
}

/// Lime wash over mud and stone, sun-bleached.
fn plaster(c: &mut Clay, tint: Vec3) -> &mut Clay {
    c.matte(tint)
}

/// A window with a sill, a lintel and shutters in `tint` standing open.
fn shuttered(c: &mut Clay, x: f32, y: f32, w: f32, h: f32, tint: Vec3, seed: u32) {
    c.matte(rgb(0.05, 0.05, 0.05)).cuboid(v(x, y, 0.0), v(w, h, 0.1));
    if scatter(seed) > 0.72 {
        c.glow().cuboid(v(x, y, 0.03), v(w * 0.86, h * 0.86, 0.1));
    } else {
        glass(c).cuboid(v(x, y, 0.03), v(w * 0.86, h * 0.86, 0.1));
    }
    c.matte(tint * 0.8);
    c.cuboid(v(x, y, 0.06), v(0.05, h * 0.9, 0.1));
    c.cuboid(v(x, y + h * 0.1, 0.06), v(w * 0.9, 0.05, 0.1));
    plaster(c, Vec3::splat(0.95)).cuboid(v(x, y - h / 2.0 - 0.05, 0.08), v(w + 0.3, 0.1, 0.26));
    for s in [-1.0, 1.0] {
        if scatter(seed + 9) < 0.15 && s > 0.0 {
            continue;
        }
        c.matte(tint * (0.85 + 0.3 * scatter(seed + 3)));
        c.set(v(x + s * (w / 2.0 + 0.02), y, 0.07), turn(-s * 0.25, 0.0, 0.0), |c| {
            c.cuboid(v(s * w * 0.24, 0.0, 0.0), v(w * 0.46, h * 1.02, 0.05));
            c.matte(tint * 0.65);
            for k in 0..4 {
                c.cuboid(v(s * w * 0.24, (k as f32 / 3.0 - 0.5) * h * 0.75, 0.03), v(w * 0.36, 0.05, 0.04));
            }
        });
    }
}

/// A cooler hung on the wall, its pipe running up.
fn cooler(c: &mut Clay, x: f32, y: f32) {
    c.paint(rgb(0.66, 0.65, 0.60)).cuboid(v(x, y, 0.2), v(0.62, 0.42, 0.32));
    c.matte(rgb(0.12, 0.12, 0.12)).turned(v(x + 0.08, y, 0.36), Vec3::Z, &[(0.0, 0.16), (0.01, 0.16)], 12);
    c.metal(rgb(0.3, 0.3, 0.3)).cuboid(v(x, y - 0.26, 0.16), v(0.5, 0.05, 0.3));
}

/// A dish for television, on a stub.
fn telly(c: &mut Clay, at: Vec3, yaw: f32) {
    c.metal(rgb(0.3, 0.3, 0.3)).rod(at, at + Vec3::Y * 0.5, 0.035, 5);
    c.set(at + Vec3::Y * 0.55, turn(yaw, -0.5, 0.0), |c| {
        c.paint(rgb(0.70, 0.69, 0.65));
        c.turned(Vec3::ZERO, Vec3::Z, &[(0.0, 0.08), (0.06, 0.28), (0.16, 0.42), (0.18, 0.4), (0.08, 0.05)], 12);
        c.metal(rgb(0.3, 0.3, 0.3)).rod(v(0.0, -0.3, 0.12), v(0.0, 0.0, 0.42), 0.02, 4);
    });
}

/// A plastic water tank on a stand, as every roof has.
fn cistern(c: &mut Clay, at: Vec3, tint: Vec3) {
    c.metal(rgb(0.3, 0.22, 0.17));
    for (x, z) in [(-0.38, -0.38), (0.38, -0.38), (0.38, 0.38), (-0.38, 0.38)] {
        c.cuboid(at + v(x, 0.25, z), v(0.08, 0.5, 0.08));
    }
    c.cuboid(at + v(0.0, 0.5, 0.0), v(1.0, 0.07, 1.0));
    c.paint(tint);
    let ring = [
        (0.0, 0.52),
        (0.3, 0.55),
        (0.34, 0.51),
        (0.62, 0.55),
        (0.66, 0.51),
        (0.9, 0.53),
        (1.1, 0.3),
        (1.12, 0.17),
        (1.2, 0.16),
    ];
    c.turned(at + Vec3::Y * 0.54, Vec3::Y, &ring, 16);
}

/// Washing on a line from `a` to `b`.
fn washing(c: &mut Clay, a: Vec3, b: Vec3, seed: u32) {
    c.matte(rgb(0.2, 0.2, 0.2)).rod(a, b, 0.015, 4);
    let along = (b - a).normalize();
    let n = (a.distance(b) / 0.55) as u32;
    for k in 0..n {
        if scatter(seed + k) < 0.2 {
            continue;
        }
        let tint = [rgb(0.74, 0.72, 0.66), rgb(0.52, 0.20, 0.16), rgb(0.26, 0.38, 0.50), rgb(0.66, 0.52, 0.22)];
        c.matte(tint[(scatter(seed + k + 7) * 3.99) as usize]);
        let at = a + along * (k as f32 * 0.55 + 0.1);
        let (w, h) = (0.4, 0.4 + 0.35 * scatter(seed + k + 15));
        let out = along.cross(Vec3::Y);
        c.sheet((3, 3), 0.02, |u, t| at + along * w * u - Vec3::Y * h * t + out * 0.05 * t * (u * 7.0).sin());
    }
}

/// The shanty: one low room patched with iron, a lean-to beside it, everything they own outside.
pub(super) fn shanty(c: &mut Clay) -> Finish {
    c.speck = 0.45;
    let (x, z) = (1.45, 1.25);
    c.bevel = 0.05;
    plaster(c, rgb(0.86, 0.74, 0.58)).tapered(0.0, [-x, x, -z, z], 2.15, [-x + 0.06, x - 0.06, -z + 0.06, z - 0.06]);
    // Where the wash has come off, the bricks show.
    c.matte(rgb(0.45, 0.29, 0.19));
    for (px, y, w, h) in [(-0.95, 0.45, 0.7, 0.55), (1.05, 1.7, 0.5, 0.35)] {
        c.cuboid(v(px, y, z - 0.02), v(w, h, 0.06));
        c.matte(rgb(0.36, 0.23, 0.15));
        c.cuboid(v(px + 0.05, y, z), v(w * 0.96, 0.03, 0.06));
        c.cuboid(v(px, y + 0.13, z), v(w * 0.8, 0.03, 0.06));
        c.matte(rgb(0.45, 0.29, 0.19));
    }
    c.bevel = 0.02;
    c.set(v(0.0, 0.0, z), FLAT, |c| {
        c.matte(rgb(0.05, 0.045, 0.04)).cuboid(v(0.35, 0.85, 0.0), v(0.85, 1.7, 0.08));
        c.set(v(-0.07, 0.0, 0.04), turn(-0.5, 0.0, 0.0), |c| {
            c.matte(rgb(0.22, 0.42, 0.44));
            for k in 0..4 {
                c.cuboid(v(0.1 + k as f32 * 0.2, 0.84, 0.0), v(0.18, 1.62, 0.05));
            }
        });
        c.matte(wood()).cuboid(v(0.35, 1.78, 0.05), v(1.15, 0.14, 0.18));
        window(c, -0.85, 1.3, 7);
    });
    c.set(v(x, 0.0, 0.0), turn(PI / 2.0, 0.0, 0.0), |c| window(c, 0.2, 1.3, 3));
    // The roof: sheets that don't match, held down with tyres and stones.
    for (k, (a, b, lift, tint)) in [
        (-1.75, -0.7, 0.0, gla::rust()),
        (-0.78, 0.25, 0.05, gla::blue()),
        (0.18, 1.0, 0.0, gla::sand() * 0.8),
        (0.92, 1.72, 0.06, gla::rust() * 1.2),
    ]
    .into_iter()
    .enumerate()
    {
        let k = k as f32 * 0.05;
        iron(
            c,
            [
                v(a, 2.42 + lift, -1.6 + k),
                v(a, 2.16 + lift, 1.7 - k),
                v(b, 2.16 + lift, 1.7 + k),
                v(b, 2.42 + lift, -1.6),
            ],
            tint,
        );
    }
    c.matte(rgb(0.07, 0.07, 0.07));
    for (px, pz) in [(-1.0, 0.5), (0.95, -0.7)] {
        let y = 2.3 - pz * 0.08;
        let tyre = [(0.0, 0.2), (0.0, 0.3), (0.05, 0.35), (0.13, 0.35), (0.18, 0.3), (0.18, 0.2), (0.0, 0.2)];
        c.turned(v(px, y + 0.03, pz), Vec3::Y, &tyre, 14);
    }
    for (px, pz) in [(0.0, 0.9), (-0.4, -1.1), (1.3, 0.9)] {
        c.matte(rgb(0.45, 0.39, 0.31)).lump(v(px, 2.4 - pz * 0.08, pz), turn(px, 0.0, 0.1), v(0.32, 0.22, 0.26), 6);
    }
    telly(c, v(-1.25, 2.35, -1.0), 0.6);
    // Outside: a lean-to of cloth, a water butt, a bench of boxes, washing.
    c.matte(wood());
    for s in [-0.95, 0.75] {
        c.rod(v(-2.0, 0.0, s), v(-2.02, 1.55, s), 0.045, 5);
    }
    c.matte(rgb(0.60, 0.42, 0.22));
    c.sheet((5, 6), 0.03, |u, t| {
        let sag = 0.13 * (t * PI).sin() * (0.6 + 0.4 * (u * PI).sin());
        v(-1.42 - 0.68 * t, 1.95 - 0.42 * t - sag, -1.05 + 1.95 * u)
    });
    c.paint(gla::blue()).turned(
        v(1.75, 0.0, 0.75),
        Vec3::Y,
        &[(0.0, 0.27), (0.4, 0.3), (0.85, 0.27), (0.85, 0.22), (0.7, 0.2)],
        12,
    );
    c.stuff(Slot::Oil, Vec3::ONE, 0.0).turned(v(1.75, 0.7, 0.75), Vec3::Y, &[(0.0, 0.23), (0.02, 0.23)], 12);
    case(c, v(-1.65, 0.0, -0.4), 0.1, v(0.55, 0.45, 0.6), pine());
    c.matte(gla::sack()).lump(v(-1.7, 0.2, 0.35), turn(0.4, 0.0, 0.0), v(0.6, 0.42, 0.45), 8);
    case(c, v(1.0, 0.0, 1.65), -0.2, v(0.5, 0.38, 0.4), pine() * 0.8);
    washing(c, v(1.42, 1.85, -1.2), v(2.1, 1.6, 0.2), 21);
    c.matte(wood()).rod(v(2.1, 0.0, 0.2), v(2.1, 1.65, 0.2), 0.04, 5);
    plain()
}

/// Rows of clay tiles from the eave `a`-`b` up to the ridge `d`-`e`.
fn tiles(c: &mut Clay, [a, b, e, d]: [Vec3; 4], tint: Vec3) {
    c.matte(tint * 0.8);
    c.loft(&[a, b, e, d].map(|p| p - Vec3::Y * 0.12), &[a, b, e, d]);
    let n = (a.distance(b) / 0.24) as usize;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        c.matte(tint * (0.8 + 0.4 * scatter(k as u32 * 3 + (a.x * 10.0) as u32 + 100)));
        // A hip leaves the outer rows short.
        let foot = a.lerp(b, t);
        let along = (b - a).normalize();
        let (from, to) = ((d - a).dot(along), (e - a).dot(along));
        let x = a.distance(b) * t;
        let reach = if x < from {
            x / from
        } else if x > to {
            (a.distance(b) - x) / (a.distance(b) - to)
        } else {
            1.0
        };
        let up = (d - a) - along * from;
        let top = foot + up * reach.clamp(0.05, 1.0);
        c.rod(foot - up.normalize() * 0.06 + Vec3::Y * 0.02, top + Vec3::Y * 0.02, 0.075, if c.far { 4 } else { 6 });
    }
}

/// The town house: two storeys under a hipped tile roof, a balcony over its door.
pub(super) fn town_house(c: &mut Clay) -> Finish {
    c.speck = 0.5;
    let (x, z) = (2.2, 1.85);
    let (wash, blue) = (rgb(0.93, 0.80, 0.60), rgb(0.22, 0.40, 0.46));
    c.bevel = 0.06;
    c.stuff(Slot::Concrete, rgb(0.62, 0.56, 0.48), 0.2).tapered(
        0.0,
        [-x - 0.1, x + 0.1, -z - 0.1, z + 0.1],
        0.55,
        [-x - 0.05, x + 0.05, -z - 0.05, z + 0.05],
    );
    plaster(c, wash).cuboid(v(0.0, 2.65, 0.0), v(x * 2.0, 4.3, z * 2.0));
    plaster(c, rgb(0.98, 0.94, 0.85));
    c.cuboid(v(0.0, 2.7, 0.0), v(x * 2.0 + 0.14, 0.18, z * 2.0 + 0.14));
    c.cuboid(v(0.0, 4.75, 0.0), v(x * 2.0 + 0.2, 0.22, z * 2.0 + 0.2));
    // Dressed stones up the corners.
    for k in 0..12 {
        let y = 0.75 + k as f32 * 0.335;
        let w = if k % 2 == 0 { 0.46 } else { 0.3 };
        for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            c.cuboid(v(sx * (x - w / 2.0 + 0.04), y, sz * (z + 0.0)), v(w, 0.27, 0.08));
            c.cuboid(v(sx * (x + 0.0), y, sz * (z - 0.38 + w / 2.0)), v(0.08, 0.27, 0.76 - w));
        }
    }
    c.bevel = 0.02;
    let r = [-x, x, -z, z];
    for side in 0..4 {
        wall(c, r, side, |c, len| {
            let xs: &[f32] = if side % 2 == 0 { &[-0.33, 0.33] } else { &[-0.25, 0.25] };
            for (k, &px) in xs.iter().enumerate() {
                shuttered(c, px * len, 3.75, 0.72, 1.1, blue, 200 + side as u32 * 5 + k as u32);
                if side != 0 || k == 1 {
                    shuttered(c, px * len, 1.6, 0.72, 1.05, blue, 230 + side as u32 * 5 + k as u32);
                }
            }
            if side == 1 {
                cooler(c, 0.0, 3.4);
                c.metal(rgb(0.34, 0.30, 0.25)).wire(&[v(1.55, 4.7, 0.12), v(1.55, 0.2, 0.12)], 0.06, 6);
            }
        });
    }
    // The door with its fanlight and step; the balcony over it with a door of its own.
    c.set(v(-0.35, 0.0, z), FLAT, |c| {
        plaster(c, rgb(0.98, 0.94, 0.85)).cuboid(v(0.0, 1.45, 0.02), v(1.35, 2.35, 0.14));
        c.matte(rgb(0.33, 0.17, 0.09)).cuboid(v(0.0, 1.25, 0.08), v(1.0, 1.75, 0.1));
        c.matte(rgb(0.23, 0.11, 0.06));
        for s in [-0.24, 0.24] {
            c.cuboid(v(s, 0.85, 0.13), v(0.36, 0.6, 0.05));
            c.cuboid(v(s, 1.62, 0.13), v(0.36, 0.7, 0.05));
        }
        c.glow().cuboid(v(0.0, 2.32, 0.08), v(0.9, 0.24, 0.08));
        c.stuff(Slot::Concrete, Vec3::splat(0.85), 0.2);
        c.cuboid(v(0.0, 0.13, 0.5), v(1.9, 0.26, 0.9));
        c.cuboid(v(0.0, 0.3, 0.35), v(1.5, 0.2, 0.55));
        c.cuboid(v(0.0, 2.78, 0.45), v(2.1, 0.16, 0.95));
        for s in [-0.85, 0.85] {
            c.cuboid(v(s, 2.58, 0.25), v(0.16, 0.3, 0.42));
        }
        c.matte(rgb(0.04, 0.04, 0.04)).cuboid(v(0.0, 3.75, 0.02), v(0.85, 1.75, 0.08));
        c.matte(blue);
        for s in [-1.0, 1.0] {
            c.set(v(s * 0.44, 3.72, 0.05), turn(-s * 0.9, 0.0, 0.0), |c| {
                c.cuboid(v(s * 0.2, 0.0, 0.0), v(0.4, 1.7, 0.05))
            });
        }
        c.metal(rgb(0.13, 0.13, 0.13));
        let (w, d) = (1.0, 0.88);
        c.wire(&[v(-w, 3.55, 0.05), v(-w, 3.55, d), v(w, 3.55, d), v(w, 3.55, 0.05)], 0.035, 5);
        for k in 0..11 {
            let px = -w + k as f32 * 0.2;
            c.rod(v(px, 2.86, d), v(px, 3.55, d), 0.017, 4);
        }
        for s in [-w, w] {
            for k in 0..4 {
                c.rod(v(s, 2.86, 0.1 + k as f32 * 0.2), v(s, 3.55, 0.1 + k as f32 * 0.2), 0.017, 4);
            }
        }
        // Pots of flowers.
        for (px, tint) in [(-0.75, rgb(0.62, 0.16, 0.13)), (0.7, rgb(0.68, 0.46, 0.14))] {
            c.matte(rgb(0.52, 0.28, 0.17)).turned(v(px, 2.86, 0.68), Vec3::Y, &[(0.0, 0.1), (0.22, 0.15)], 8);
            c.matte(rgb(0.20, 0.32, 0.13)).lump(v(px, 3.17, 0.68), FLAT, v(0.38, 0.32, 0.36), 7);
            c.matte(tint);
            for k in 0..4 {
                let (s, w) = (k as f32 * 1.7).sin_cos();
                c.lump(v(px + s * 0.13, 3.28, 0.68 + w * 0.13), FLAT, v(0.11, 0.1, 0.11), 5);
            }
        }
    });
    // The roof.
    let clay = rgb(0.58, 0.27, 0.15);
    let (ex, ez, y0, y1, rx) = (x + 0.38, z + 0.38, 4.85, 6.05, 0.75);
    let (p, q) = (v(-rx, y1, 0.0), v(rx, y1, 0.0));
    let e = [v(-ex, y0, ez), v(ex, y0, ez), v(ex, y0, -ez), v(-ex, y0, -ez)];
    c.matte(rgb(0.30, 0.20, 0.13)).cuboid(v(0.0, y0 - 0.1, 0.0), v(ex * 2.0 - 0.1, 0.1, ez * 2.0 - 0.1));
    tiles(c, [e[0], e[1], q, p], clay);
    tiles(c, [e[2], e[3], p, q], clay);
    tiles(c, [e[1], e[2], q, q - Vec3::Z * 0.01], clay * 0.95);
    tiles(c, [e[3], e[0], p, p + Vec3::Z * 0.01], clay * 0.95);
    c.matte(clay * 1.15);
    c.rod(p + Vec3::Y * 0.04, q + Vec3::Y * 0.04, 0.13, 7);
    for (k, top) in [p, q, q, p].into_iter().enumerate() {
        c.rod(e[k] + Vec3::Y * 0.04, top + Vec3::Y * 0.04, 0.11, 6);
    }
    plaster(c, wash * 0.9).cuboid(v(1.15, 6.0, -0.8), v(0.62, 1.5, 0.62));
    plaster(c, rgb(0.98, 0.94, 0.85)).cuboid(v(1.15, 6.72, -0.8), v(0.8, 0.13, 0.8));
    c.matte(rgb(0.45, 0.22, 0.13));
    for px in [1.0, 1.3] {
        c.turned(v(px, 6.78, -0.8), Vec3::Y, &[(0.0, 0.12), (0.35, 0.1), (0.35, 0.07), (0.1, 0.06)], 9);
    }
    telly(c, v(-1.2, 5.55, -0.9), 0.5);
    plain()
}

/// The urban block: shops along the street, two floors of flats with balconies, a roof terrace
/// with all that lives on roofs.
pub(super) fn urban_block(c: &mut Clay) -> Finish {
    let (x, z, top) = (3.6, 3.2, 7.6);
    let r = [-x, x, -z, z];
    let (wash, trim) = (rgb(0.84, 0.74, 0.60), rgb(0.96, 0.92, 0.82));
    c.bevel = 0.07;
    plaster(c, rgb(0.62, 0.50, 0.40)).cuboid(v(0.0, 1.35, 0.0), v(x * 2.0 + 0.06, 2.7, z * 2.0 + 0.06));
    plaster(c, wash).cuboid(v(0.0, 5.15, 0.0), v(x * 2.0, 4.9, z * 2.0));
    plaster(c, trim);
    for y in [2.8, 5.2] {
        c.cuboid(v(0.0, y, 0.0), v(x * 2.0 + 0.24, 0.2, z * 2.0 + 0.24));
    }
    rim(c, &oct(grown(r, 0.04), 0.01), top - 0.15, 0.85, 0.26);
    c.cuboid(v(0.0, top - 0.2, 0.0), v(x * 2.0 + 0.34, 0.16, z * 2.0 + 0.34));
    c.stuff(Slot::Concrete, rgb(0.60, 0.54, 0.46), 0.2)
        .cuboid(v(0.0, top - 0.02, 0.0), v(x * 2.0 - 0.2, 0.12, z * 2.0 - 0.2));
    c.bevel = 0.02;
    let shades = [rgb(0.56, 0.17, 0.12), rgb(0.20, 0.36, 0.42), rgb(0.64, 0.45, 0.17)];
    for side in 0..4usize {
        wall(c, r, side, |c, len| {
            // Shops on the front and one side: shutters rolled up or down, a striped awning.
            if side < 2 {
                for k in 0..3 {
                    let px = (k as f32 - 1.0) * len / 3.05;
                    let (w, tint) = (len / 3.0 - 0.45, shades[(k + side) % 3]);
                    c.matte(rgb(0.05, 0.05, 0.05)).cuboid(v(px, 1.2, 0.03), v(w, 2.1, 0.1));
                    let shut = (k + side) % 3 == 1;
                    c.metal(rgb(0.42, 0.42, 0.40));
                    for j in 0..if shut { 9 } else { 2 } {
                        c.cuboid(v(px, 2.15 - j as f32 * 0.23, 0.09), v(w - 0.08, 0.19, 0.07));
                    }
                    if !shut {
                        c.glow().cuboid(v(px, 1.75, 0.05), v(w * 0.8, 0.1, 0.1));
                        c.matte(wood() * 1.3).cuboid(v(px, 0.45, 0.3), v(w * 0.85, 0.9, 0.5));
                        for j in 0..5 {
                            let tint = [rgb(0.66, 0.30, 0.10), rgb(0.35, 0.45, 0.16), rgb(0.60, 0.15, 0.10)][j % 3];
                            c.matte(tint).lump(
                                v(px + (j as f32 - 2.0) * w * 0.16, 0.95, 0.32),
                                FLAT,
                                v(0.3, 0.22, 0.42),
                                7,
                            );
                        }
                        let n = 6;
                        for j in 0..n {
                            c.matte(if j % 2 == 0 { tint } else { trim });
                            let (a, b) = (
                                (j as f32 / n as f32 - 0.5) * (w + 0.3),
                                ((j + 1) as f32 / n as f32 - 0.5) * (w + 0.3),
                            );
                            c.sheet((1, 4), 0.03, |u, t| {
                                let (d, y) = if t < 0.76 { (t / 0.76, 0.0) } else { (1.0, (t - 0.76) * 0.95) };
                                v(px + a + (b - a) * u, 2.62 - 0.45 * d - y, 0.08 + 1.05 * d)
                            });
                        }
                    }
                    c.matte(tint * 0.8).cuboid(v(px, 2.52, 0.1), v(w, 0.32, 0.08));
                }
            } else {
                for k in 0..2 {
                    shuttered(
                        c,
                        (k as f32 - 0.5) * len * 0.5,
                        1.5,
                        0.8,
                        0.9,
                        shades[1],
                        300 + k as u32 + side as u32 * 4,
                    );
                }
            }
            for floor in 0..2u32 {
                let y = 3.95 + floor as f32 * 2.35;
                for k in 0..3u32 {
                    let px = (k as f32 - 1.0) * len * 0.31;
                    let seed = 320 + side as u32 * 11 + floor * 4 + k;
                    let balcony = side < 3 && (k + floor + side as u32).is_multiple_of(2);
                    if !balcony {
                        shuttered(c, px, y + 0.05, 0.85, 1.15, [shades[1], rgb(0.40, 0.29, 0.18)][side % 2], seed);
                        if scatter(seed + 50) > 0.6 {
                            cooler(c, px, y - 0.88);
                        }
                        continue;
                    }
                    c.matte(rgb(0.05, 0.05, 0.05)).cuboid(v(px, y - 0.1, 0.02), v(0.95, 1.8, 0.1));
                    if scatter(seed) > 0.5 {
                        c.glow();
                    } else {
                        glass(c);
                    }
                    c.cuboid(v(px, y - 0.05, 0.05), v(0.8, 1.6, 0.1));
                    plaster(c, trim).cuboid(v(px, y - 1.02, 0.45), v(1.75, 0.14, 0.95));
                    if seed.is_multiple_of(2) {
                        plaster(c, wash * 0.92);
                        c.cuboid(v(px, y - 0.6, 0.86), v(1.75, 0.72, 0.1));
                        for s in [-0.83, 0.83] {
                            c.cuboid(v(px + s, y - 0.6, 0.45), v(0.1, 0.72, 0.85));
                        }
                    } else {
                        c.metal(rgb(0.15, 0.16, 0.16));
                        c.wire(
                            &[
                                v(px - 0.83, y - 0.25, 0.1),
                                v(px - 0.83, y - 0.25, 0.86),
                                v(px + 0.83, y - 0.25, 0.86),
                                v(px + 0.83, y - 0.25, 0.1),
                            ],
                            0.03,
                            4,
                        );
                        for j in 0..8 {
                            let bx = px - 0.83 + j as f32 * 0.237;
                            c.rod(v(bx, y - 0.95, 0.86), v(bx, y - 0.25, 0.86), 0.018, 4);
                        }
                    }
                    washing(c, v(px - 0.8, y - 0.2, 1.0), v(px + 0.85, y - 0.2, 1.0), seed);
                }
            }
        });
    }
    // Up here: the stair's hut, tanks, dishes, washing, a tarpaulin over somebody's chairs.
    plaster(c, wash * 0.95).tapered(top, [-2.9, -0.9, -2.5, -0.5], top + 2.1, [-2.9, -0.9, -2.5, -0.5]);
    plaster(c, trim).cuboid(v(-1.9, top + 2.15, -1.5), v(2.3, 0.14, 2.3));
    c.matte(rgb(0.24, 0.38, 0.42)).cuboid(v(-1.9, top + 0.9, -0.48), v(0.8, 1.7, 0.08));
    cistern(c, v(1.0, top, -2.1), rgb(0.12, 0.13, 0.14));
    cistern(c, v(2.4, top, -2.0), rgb(0.62, 0.61, 0.56));
    telly(c, v(-3.0, top + 2.2, -2.2), 0.5);
    telly(c, v(2.9, top + 0.65, 2.7), 0.8);
    telly(c, v(-0.2, top + 0.05, -2.6), 0.2);
    c.matte(wood());
    let post = [v(0.6, top, 0.3), v(2.8, top, 0.3), v(2.8, top, 2.2), v(0.6, top, 2.2)];
    for p in post {
        c.rod(p, p + Vec3::Y * 1.75, 0.05, 5);
    }
    c.matte(shades[1] * 1.1);
    c.sheet((6, 6), 0.03, |u, t| {
        let sag = 0.22 * (u * PI).sin() * (t * PI).sin();
        v(0.45 + 2.5 * u, top + 1.75 - sag, 0.15 + 2.2 * t)
    });
    c.matte(rgb(0.52, 0.22, 0.15)).cuboid(v(1.7, top + 0.07, 1.25), v(1.7, 0.04, 1.3));
    c.matte(pine()).cuboid(v(1.7, top + 0.42, 1.25), v(0.7, 0.07, 0.6));
    c.rod(v(1.7, top, 1.25), v(1.7, top + 0.4, 1.25), 0.05, 5);
    c.rod(v(-3.0, top, 0.2), v(-3.0, top + 1.8, 0.2), 0.05, 5);
    c.rod(v(-0.4, top, 2.5), v(-0.4, top + 1.8, 2.5), 0.05, 5);
    washing(c, v(-3.0, top + 1.7, 0.2), v(-0.4, top + 1.7, 2.5), 71);
    aerial(c, v(-1.2, top + 2.2, -2.2), 1.9);
    Finish { reach: 2.5, ..plain() }
}
