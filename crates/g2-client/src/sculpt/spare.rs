//! What only the rules played by until step 6 of docs/ZERO_HOUR.md have, and goes with them.
//! Their soldiers are at the end of each side's file under `infantry`.

use super::aircraft::*;
use super::apa_vehicles::chassis;
use super::gla_buildings::{awning, goods, ground, mud, scaffold, window, wood};
use super::kit::*;
use super::tanks::{grille, hatch, headlight, turn, v};
use super::yard::*;
use super::*;

fn toxin() -> Vec3 {
    rgb(0.38, 0.62, 0.12)
}

/// The railgun turret: a low eight-sided base with banks of capacitors, and two long rails with
/// light between them.
pub(super) fn railgun_turret(c: &mut Clay) -> Finish {
    use eu::*;
    pad(c, 2.5, 0.8);
    c.bevel = 0.05;
    let ring = |w: f32| oct([-w, w, -w, w], w * 0.58);
    c.paint(slate()).plan(G, G + 0.3, 0.05, &ring(2.1));
    clad(c).plan(G + 0.25, 1.35, 0.35, &ring(1.75));
    c.paint(orange());
    rim(c, &ring(1.42), 1.3, 0.1, 0.12);
    for k in 0..4 {
        c.set(Vec3::ZERO, turn(k as f32 * PI / 2.0 + PI / 4.0, 0.0, 0.0), |c| {
            // A capacitor at each corner, its cable up into the mount.
            c.paint(pale()).turned(v(0.0, G, 2.0), Vec3::Y, &[(0.0, 0.34), (0.95, 0.34), (1.1, 0.2)], 14);
            c.glow();
            hoop(c, v(0.0, G + 0.55, 2.0), Vec3::Y, 0.355, 0.08);
            c.matte(rgb(0.06, 0.06, 0.06));
            c.wire(&[v(0.0, G + 1.05, 2.0), v(0.0, G + 1.3, 1.75), v(0.0, 1.45, 1.1)], 0.07, 6);
        });
    }
    let hub = v(0.0, 1.4, 0.0);
    c.paint(dark()).turned(hub, Vec3::Y, &[(0.0, 1.15), (0.18, 1.1), (0.2, 0.8)], 20);
    c.moving(Motion::Turret(hub));
    c.set(hub + Vec3::Y * 0.18, FLAT, |c| {
        c.paint(grey());
        c.plan(0.0, 0.95, 0.22, &[(-0.7, 1.0), (0.7, 1.0), (1.1, 0.2), (0.95, -1.2), (-0.95, -1.2), (-1.1, 0.2)]);
        c.team().cuboid(v(0.0, 0.97, -0.55), v(0.95, 0.08, 0.7));
        grille(c, v(0.0, 0.7, -1.1), 0.9, 0.3, 4, dark());
        c.both(|c| {
            c.paint(slate());
            c.slab(0.62, 0.86, &[(-0.8, 0.5), (0.7, 0.5), (0.45, 1.3), (-0.5, 1.3)]);
        });
        c.paint(dark()).turned(v(-0.55, 0.95, -0.85), Vec3::Y, &[(0.0, 0.16), (0.22, 0.16), (0.3, 0.08)], 12);
        aerial(c, v(0.7, 0.9, -0.95), 1.3);
    });
    let trunnion = hub + v(0.0, 1.15, 0.0);
    c.moving(Motion::Barrel { pivot: hub, trunnion });
    c.set(trunnion, FLAT, |c| {
        c.paint(slate()).rod(v(-0.95, 0.0, 0.0), v(0.95, 0.0, 0.0), 0.2, 12);
        c.paint(pale()).cuboid(v(0.0, 0.0, -0.1), v(0.95, 0.72, 1.7));
        c.team().cuboid(v(0.0, 0.38, -0.2), v(0.6, 0.06, 1.1));
        gunmetal(c);
        for s in [-1.0, 1.0] {
            c.slab(-0.17, 0.17, &[(0.7, s * 0.12), (0.7, s * 0.34), (3.0, s * 0.27), (3.25, s * 0.12)]);
        }
        c.glow().cuboid(v(0.0, 0.0, 1.85), v(0.1, 0.1, 2.2));
        c.paint(orange());
        for z in [0.95, 1.7, 2.45] {
            c.both(|c| c.cuboid(v(0.22, 0.0, z), v(0.1, 0.72, 0.2)));
            c.cuboid(v(0.0, 0.36, z), v(0.5, 0.09, 0.2));
            c.cuboid(v(0.0, -0.36, z), v(0.5, 0.09, 0.2));
        }
    });
    c.moving(Motion::Still);
    done(finish())
}

/// The flame turret: a round keep with fuel tanks against it, two projectors under a scorched
/// hood.
pub(super) fn flame_turret(c: &mut Clay) -> Finish {
    use apa::*;
    pad(c, 2.55, 0.7);
    c.speck = 0.65;
    c.paint(deep()).turned(v(0.0, G, 0.0), Vec3::Y, &[(0.0, 1.95), (0.35, 1.9), (0.37, 1.7)], 20);
    clad(c).turned(v(0.0, G + 0.3, 0.0), Vec3::Y, &[(0.0, 1.7), (1.1, 1.45), (1.25, 1.2)], 20);
    c.team();
    hoop(c, v(0.0, G + 1.28, 0.0), Vec3::Y, 1.47, 0.18);
    for k in 0..4 {
        let a = PI / 4.0 + k as f32 * PI / 2.0;
        c.set(v(a.sin() * 1.85, G, a.cos() * 1.85), turn(a, 0.0, 0.0), |c| {
            c.paint(if k % 2 == 0 { red() } else { steel() });
            c.turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.42), (0.95, 0.42), (1.15, 0.28), (1.2, 0.08)], 16);
            c.paint(deep());
            hoop(c, Vec3::Y * 0.3, Vec3::Y, 0.45, 0.1);
            hoop(c, Vec3::Y * 0.75, Vec3::Y, 0.45, 0.1);
            c.metal(rgb(0.30, 0.18, 0.11));
            c.wire(&[Vec3::Y * 1.15, v(0.0, 1.45, -0.05), v(0.0, 1.55, -0.65)], 0.07, 6);
        });
    }
    let hub = v(0.0, 1.9, 0.0);
    c.paint(deep()).turned(hub, Vec3::Y, &[(0.0, 1.1), (0.2, 1.05), (0.22, 0.9)], 18);
    c.moving(Motion::Turret(hub));
    c.set(hub + Vec3::Y * 0.2, FLAT, |c| {
        c.paint(steel());
        c.turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.95), (0.35, 1.0), (0.75, 0.85), (1.0, 0.5), (1.08, 0.0)], 20);
        c.team().cuboid(v(0.0, 1.0, -0.4), v(0.8, 0.1, 0.6));
        c.both(|c| {
            for k in 0..3 {
                let a = 0.95 + k as f32 * 0.45;
                c.paint(if k == 1 { red() } else { brick() });
                c.set(v(a.sin() * 1.08, 0.42, a.cos() * 1.08), turn(a, -0.2, 0.0), |c| {
                    c.cuboid(Vec3::ZERO, v(0.44, 0.62, 0.09))
                });
            }
        });
    });
    let trunnion = hub + v(0.0, 0.62, 0.55);
    c.moving(Motion::Barrel { pivot: hub, trunnion });
    c.set(trunnion, FLAT, |c| {
        c.paint(deep()).cuboid(v(0.0, 0.0, 0.3), v(1.15, 0.5, 0.6));
        c.both(|c| {
            c.paint(red());
            c.turned(v(0.32, 0.0, 0.55), Vec3::Z, &[(0.0, 0.21), (0.35, 0.21), (0.37, 0.16), (0.95, 0.16)], 14);
            c.metal(rgb(0.22, 0.14, 0.10));
            let bell = [(0.0, 0.12), (0.5, 0.12), (0.8, 0.26), (0.8, 0.2), (0.5, 0.08)];
            c.turned(v(0.32, 0.0, 1.45), Vec3::Z, &bell, 14);
            for k in 0..3 {
                c.turned(v(0.32, 0.0, 1.55 + k as f32 * 0.15), Vec3::Z, &[(0.0, 0.19), (0.07, 0.19)], 12);
            }
            c.glow().turned(v(0.32, -0.2, 2.1), Vec3::Z, &[(0.0, 0.035), (0.2, 0.012)], 6);
        });
    });
    c.moving(Motion::Still);
    done(finish())
}

/// The battle bunker: a thick mud keep sunk behind bags, slits all round, a net on its roof.
pub(super) fn bunker(c: &mut Clay) -> Finish {
    use gla::*;
    ground(c, 3.7);
    let r = [-2.1, 2.1, -1.9, 1.7];
    let top = mud(c, r, G, 2.5, 0.22);
    for side in 0..4 {
        wall(c, r, side, |c, len| {
            let w = len * 0.34;
            for s in if side == 2 { vec![0.0] } else { vec![-0.26, 0.26] } {
                let x = s * len;
                c.matte(rgb(0.03, 0.03, 0.03)).cuboid(v(x, 1.55, -0.02), v(w, 0.3, 0.22));
                c.matte(wood());
                c.cuboid(v(x, 1.8, 0.0), v(w + 0.4, 0.18, 0.34));
                c.cuboid(v(x, 1.34, 0.02), v(w + 0.2, 0.1, 0.34));
                gunmetal(c).rod(v(x + 0.1, 1.5, 0.0), v(x + 0.14, 1.48, 0.62), 0.045, 6);
            }
            if side == 2 {
                return;
            }
            // Iron and odd plates leant on the walls.
            let k = side as u32;
            c.set(v(0.0, 0.85, 0.16), turn(0.0, -0.12, 0.04 * k as f32 - 0.03), |c| {
                c.paint([rust(), blue(), tan(), primer()][side]).cuboid(Vec3::ZERO, v(1.1, 0.75, 0.06));
                c.metal(rgb(0.3, 0.24, 0.18));
                for (x, y) in [(-0.45, -0.28), (0.45, -0.28), (-0.45, 0.28), (0.45, 0.28)] {
                    c.rod(v(x, y, -0.03), v(x, y, 0.06), 0.035, 5);
                }
            });
        });
    }
    // Bags round three sides, two and three courses high.
    for k in 0..13u32 {
        let a = (k as f32 - 6.0) * 0.4;
        c.set(v(a.sin() * 3.05, G, a.cos() * 2.85), turn(a, 0.0, 0.0), |c| {
            c.set(v(-0.54, 0.0, 0.0), FLAT, |c| bags(c, Vec3::ZERO, 4, 700 + k * 9));
            if k % 3 != 1 {
                c.set(v(-0.36, 0.34, 0.02), FLAT, |c| bags(c, Vec3::ZERO, 3, 830 + k * 9));
            }
        });
    }
    for k in 0..4 {
        c.set(v(0.0, top, 0.0), turn(k as f32 * PI / 2.0, 0.0, 0.0), |c| {
            c.set(v(-0.9, 0.38, 1.55), FLAT, |c| bags(c, Vec3::ZERO, 6, 900 + k * 13));
        });
    }
    // Overhead: poles, a net of cloth strips and their colour.
    c.matte(wood());
    for (x, z) in [(-1.7, -1.5), (1.7, -1.5), (1.7, 1.3), (-1.7, 1.3)] {
        c.rod(v(x, top, z), v(x, top + 1.6, z), 0.07, 5);
    }
    let roof = |x: f32, z: f32| top + 1.55 - 0.28 * (1.0 - (x / 2.0).powi(2)) * (1.0 - ((z + 0.1) / 1.8).powi(2));
    for k in 0..7u32 {
        match k {
            2 | 4 => c.team(),
            _ => c.matte([sack(), green() * 1.2, tan() * 0.9][k as usize % 3]),
        };
        c.sheet((1, 8), 0.035, |u, t| {
            let (x, z) = (-2.0 + (k as f32 + u) * 4.0 / 7.0, -1.9 + 3.6 * t + 0.12 * (k as f32 * 2.1).sin());
            v(x, roof(x, z), z)
        });
    }
    c.set(v(0.0, 0.0, -1.9), turn(PI, 0.0, 0.0), |c| {
        c.matte(rgb(0.04, 0.03, 0.03)).cuboid(v(-1.2, G + 0.7, 0.02), v(0.8, 1.4, 0.16));
        c.matte(wood()).cuboid(v(-1.2, G + 1.48, 0.06), v(1.2, 0.18, 0.3));
    });
    goods(c, v(-2.3, G, -2.8), 4, 640);
    barrel(c, 2.6, -2.5, rust());
    aerial(c, v(1.75, top + 0.4, -1.7), 2.3);
    done(finish())
}

/// The salvage bay: an open iron shed, a gantry with a hook before it, and what is left of other
/// people's tanks.
pub(super) fn salvage_bay(c: &mut Clay) -> Finish {
    use gla::*;
    ground(c, 6.8);
    // The shed: a mud back room, then posts and trusses under iron.
    let top = mud(c, [-6.0, 6.0, -6.0, -3.0], G, 3.4, 0.25);
    c.set(v(0.0, 0.0, -3.0), FLAT, |c| {
        for (x, s) in [(-4.6, 3), (4.6, 8)] {
            window(c, x, 2.0, s);
        }
        c.matte(rgb(0.04, 0.035, 0.03)).cuboid(v(0.0, G + 1.1, -0.05), v(2.6, 2.2, 0.4));
        c.matte(wood()).cuboid(v(0.0, G + 2.3, 0.05), v(3.4, 0.28, 0.4));
    });
    c.metal(rgb(0.30, 0.22, 0.16));
    for x in [-5.6, -1.9, 1.9, 5.6] {
        c.cuboid(v(x, 2.0, 0.9), v(0.26, 3.6, 0.26));
        c.rod(v(x, 3.75, 1.2), v(x, 4.15, -3.0), 0.09, 5);
        c.rod(v(x, 2.9, 0.9), v(x, 3.85, -0.4), 0.07, 5);
    }
    c.rod(v(-5.8, 3.75, 0.9), v(5.8, 3.75, 0.9), 0.12, 6);
    for k in 0..6u32 {
        let x = -6.1 + k as f32 * 2.03;
        let lift = 0.05 * (k % 2) as f32;
        let tint = [rust(), sand() * 0.8, blue(), rust() * 1.3, green(), primer()][k as usize];
        if k == 3 {
            c.team();
            sheet(c, [v(x, 4.3, -3.0), v(x, 3.86, 1.5), v(x + 2.03, 3.86, 1.5), v(x + 2.03, 4.3, -3.0)], 0.06);
            continue;
        }
        let z = 1.5 - 0.35 * scatter(k + 5);
        iron(
            c,
            [v(x, 4.3 + lift, -3.0), v(x, 3.86 + lift, z), v(x + 2.06, 3.86 + lift, z), v(x + 2.06, 4.3 + lift, -3.0)],
            tint,
        );
    }
    // A bench with a vice, racks of wheels, a lit forge.
    c.matte(wood()).cuboid(v(-3.8, G + 0.9, -1.9), v(2.8, 0.14, 0.9));
    for x in [-5.0, -2.6] {
        c.cuboid(v(x, G + 0.45, -1.9), v(0.14, 0.9, 0.7));
    }
    gunmetal(c).cuboid(v(-4.4, G + 1.12, -1.8), v(0.3, 0.32, 0.4));
    c.matte(rgb(0.34, 0.24, 0.17)).tapered(G, [3.2, 4.8, -2.8, -1.4], G + 1.1, [3.3, 4.7, -2.7, -1.5]);
    c.matte(rgb(1.0, 0.42, 0.06)).cuboid(v(4.0, G + 1.1, -2.1), v(1.0, 0.1, 0.8));
    stack(c, v(5.2, top - 0.2, -4.8), 0.34, 3.6, rust(), primer());
    // The gantry: two legs each side, a beam, a trolley and a hook that sways about it.
    c.metal(rgb(0.52, 0.30, 0.08));
    for s in [-1.0f32, 1.0] {
        for z in [2.5, 4.7] {
            c.rod(v(s * 4.7, G, z), v(s * 4.2, 5.4, 3.6), 0.14, 6);
        }
        c.rod(v(s * 4.5, 2.4, 3.05), v(s * 4.5, 2.4, 4.15), 0.08, 5);
    }
    c.cuboid(v(0.0, 5.45, 3.6), v(9.4, 0.4, 0.34));
    c.team().cuboid(v(0.0, 5.45, 3.79), v(3.2, 0.3, 0.05));
    let trolley = v(-0.6, 5.2, 3.6);
    c.moving(Motion::Slew { pivot: trolley, swing: 0.5, rate: 0.4 });
    gunmetal(c);
    c.cuboid(trolley, v(0.7, 0.4, 0.7));
    c.rod(trolley, trolley - Vec3::Y * 2.0, 0.04, 5);
    c.paint(primer()).cuboid(trolley - Vec3::Y * 2.1, v(0.35, 0.45, 0.3));
    // It holds up a turret somebody lost.
    c.paint(eu::grey() * 0.8);
    c.set(trolley - Vec3::Y * 3.0, turn(0.5, 0.0, 0.08), |c| {
        c.plan(-0.3, 0.35, 0.2, &oct([-0.95, 0.95, -1.1, 0.9], 0.45));
        c.metal(rgb(0.2, 0.18, 0.17)).rod(v(0.0, 0.0, 0.8), v(0.1, -0.05, 2.2), 0.11, 9);
        c.rod(v(-0.6, 0.3, 0.0), v(0.0, 0.75, 0.0), 0.03, 4);
        c.rod(v(0.6, 0.3, 0.0), v(0.0, 0.75, 0.0), 0.03, 4);
    });
    c.moving(Motion::Still);
    // The hull it came off, on blocks, stripped of its tracks.
    c.set(v(0.4, G, 3.4), turn(0.25, 0.0, 0.0), |c| {
        c.bevel = 0.06;
        c.matte(wood());
        for z in [-1.3, 1.3] {
            c.cuboid(v(0.0, 0.18, z), v(2.6, 0.36, 0.4));
        }
        c.paint(eu::grey() * 0.7);
        c.slab(-1.1, 1.1, &[(-2.3, 0.5), (2.0, 0.4), (2.5, 0.85), (1.3, 1.25), (-2.4, 1.2)]);
        c.matte(rgb(0.05, 0.05, 0.05)).turned(v(0.0, 1.2, -0.2), Vec3::Y, &[(0.0, 0.75), (0.08, 0.75)], 18);
        c.both(|c| {
            for z in [-1.6, -0.5, 1.6] {
                c.metal(rgb(0.24, 0.2, 0.17));
                c.turned(v(1.12, 0.75, z), Vec3::X, &[(0.0, 0.36), (0.22, 0.36), (0.24, 0.12)], 14);
            }
        });
    });
    // Heaps: plates, wheels, drums.
    for (x, z, seed) in [(-5.2, 3.4, 1u32), (5.3, 0.4, 40), (-5.3, 0.2, 80)] {
        c.matte(rgb(0.28, 0.21, 0.15)).lump(v(x, G, z), FLAT, v(2.4, 1.1, 2.2), 10);
        for k in 0..9u32 {
            let a = k as f32 * 2.4;
            let r = 0.32 * (k as f32).sqrt();
            let at = v(x + a.sin() * r, G + 0.75 - r * 0.45, z + a.cos() * r);
            let q = turn(a, scatter(seed + k) - 0.5, scatter(seed + k + 9) - 0.5);
            c.paint([rust(), blue(), primer(), sand(), eu::grey() * 0.7][(k + seed) as usize % 5]);
            if k % 3 == 0 {
                c.set(at, q, |c| hoop(c, Vec3::ZERO, Vec3::Y, 0.42, 0.2));
            } else {
                c.set(at, q, |c| c.cuboid(Vec3::ZERO, v(0.9, 0.07, 0.6 + 0.4 * scatter(seed + k + 3))));
            }
        }
    }
    scaffold(c, v(-4.6, top - 0.1, -4.7), 1.8, 1.8, 1.6);
    flag(c, v(-5.5, top, -5.4), 3.2);
    awning(c, v(-6.2, 2.7, -4.5), -PI / 2.0, 2.4, 1.3, 0.4, tan(), true);
    barrel(c, 3.6, 5.6, blue());
    barrel(c, 4.3, 5.5, rust());
    done(finish())
}

/// The advanced tech lab: a dome of glass panels over a stepped hall, four coils that hum round
/// it, a dish on the wing.
pub(super) fn advanced_lab(c: &mut Clay) -> Finish {
    use eu::*;
    pad(c, 8.4, 2.6);
    drive(c, [-1.9, 1.9, 5.0, 8.3], 0.66);
    let base = [-6.6, 6.6, -6.4, 5.0];
    let low = block(c, base, 2.6, G, 2.9, 0.12, dark(), pale());
    for side in 0..4 {
        wall(c, base, side, |c, len| {
            let w = len / 2.0 - 2.8;
            if side > 0 {
                panes(c, -w, w, 1.9, 0.7, (w * 1.6) as usize, 180 + side as u32);
            }
            c.paint(orange()).cuboid(v(0.0, 1.3, 0.04), v(w * 2.0, 0.1, 0.12));
        });
    }
    let ring = |w: f32, n: usize| {
        (0..n).map(|k| ((k as f32 + 0.5) * TAU / n as f32).sin_cos()).map(|(s, z)| (s * w, z * w)).collect::<Vec<_>>()
    };
    c.set(v(0.0, low - 0.1, -0.7), FLAT, |c| {
        c.bevel = 0.05;
        c.paint(slate()).plan(0.0, 0.9, 0.12, &ring(4.7, 16));
        c.glow().plan(0.9, 1.05, 0.0, &ring(4.3, 16));
        c.paint(pale()).plan(1.05, 1.4, 0.1, &ring(4.55, 16));
        // The dome: panes between ribs, closed by a cap.
        let shell: Vec<_> =
            (0..=6).map(|k| k as f32 / 6.0 * 1.25).map(|a| (1.4 + a.sin() * 4.0, a.cos() * 4.2)).collect();
        glass(c).turned(Vec3::ZERO, Vec3::Y, &shell, 24);
        c.paint(pale());
        for k in 0..12 {
            let (s, z) = (k as f32 * TAU / 12.0).sin_cos();
            let line: Vec<_> = shell.iter().map(|&(y, r)| v(s * (r + 0.03), y, z * (r + 0.03))).collect();
            c.wire(&line, 0.09, 5);
        }
        for &(y, r) in &shell[1..6] {
            hoop(c, Vec3::Y * (y - 0.05), Vec3::Y, r + 0.07, 0.1);
        }
        c.team().turned(Vec3::Y * 5.15, Vec3::Y, &[(0.0, 1.5), (0.3, 1.45), (0.45, 1.1)], 20);
        c.paint(slate()).turned(Vec3::Y * 5.55, Vec3::Y, &[(0.0, 0.9), (0.4, 0.7), (0.6, 0.3), (2.2, 0.06)], 14);
        c.glow().lump(Vec3::Y * 7.8, FLAT, v(0.3, 0.3, 0.3), 9);
    });
    for (x, z) in [(-5.2, -5.0), (5.2, -5.0), (5.2, 3.5), (-5.2, 3.5)] {
        // A coil: stacked rings on a post, light at the top.
        c.paint(slate()).turned(v(x, low, z), Vec3::Y, &[(0.0, 0.75), (0.3, 0.7), (0.32, 0.3), (3.0, 0.24)], 14);
        c.paint(orange());
        for k in 0..5 {
            hoop(c, v(x, low + 0.65 + k as f32 * 0.42, z), Vec3::Y, 0.52 - k as f32 * 0.03, 0.2);
        }
        c.glow().lump(v(x, low + 3.15, z), FLAT, v(0.5, 0.5, 0.5), 10);
    }
    c.set(v(0.0, 0.0, 5.0), FLAT, |c| {
        c.paint(pale()).cuboid(v(0.0, 2.6, 0.6), v(3.6, 0.3, 1.6));
        c.team().cuboid(v(0.0, 2.78, 0.6), v(3.2, 0.08, 1.3));
        for x in [-1.6, 1.6] {
            c.paint(orange()).cuboid(v(x, 1.4, 1.2), v(0.24, 2.3, 0.24));
        }
        door(c, 0.0, slate());
    });
    done(finish())
}

/// The mantis: a gunship with two bulging eyes of glass, a hunched back, missiles held out on
/// jointed arms, two rotors one above the other.
pub(super) fn mantis(c: &mut Clay) -> Finish {
    use apa::*;
    c.speck = 0.28;
    c.bevel = 0.05;
    c.paint(steel());
    hull(
        c,
        &[
            (3.0, 0.32, 0.95, 1.5),
            (2.3, 0.62, 0.72, 1.85),
            (0.9, 0.72, 0.68, 2.25),
            (-0.9, 0.62, 0.8, 2.3),
            (-2.0, 0.34, 1.25, 2.1),
            (-4.0, 0.15, 1.6, 1.95),
        ],
        0.5,
    );
    c.both(|c| {
        glass(c);
        c.lump(v(0.36, 1.72, 2.25), turn(0.35, 0.2, 0.0), v(0.72, 0.8, 1.25), 14);
        c.paint(deep());
        c.set(v(0.36, 1.72, 2.25), turn(0.35, 0.2, 0.0), |c| hoop(c, v(0.0, 0.0, -0.25), Vec3::Z, 0.41, 0.07));
        // Plates down the flank like a shell.
        for k in 0..4 {
            let z = 1.05 - k as f32 * 0.72;
            c.paint(if k % 2 == 0 { brick() } else { deep() });
            c.set(v(0.7 - k as f32 * 0.04, 1.62, z), turn(0.0, 0.0, 0.2), |c| {
                c.slab(-0.04, 0.05, &[(-0.42, -0.45), (0.34, -0.55), (0.4, 0.45), (-0.3, 0.55)])
            });
        }
        // The arm, up and then down, missiles on its fore part.
        c.paint(deep());
        c.rod(v(0.6, 1.35, 0.3), v(1.45, 1.62, 0.1), 0.12, 8);
        c.paint(steel());
        c.loft(
            &[v(1.35, 1.72, -0.5), v(2.05, 1.42, -0.5), v(2.05, 1.3, -0.5), v(1.35, 1.56, -0.5)],
            &[v(1.35, 1.72, 0.75), v(2.05, 1.42, 0.95), v(2.05, 1.3, 0.95), v(1.35, 1.56, 0.75)],
        );
        c.team();
        c.set(v(1.7, 1.6, 0.15), turn(0.0, 0.0, -0.4), |c| c.cuboid(Vec3::ZERO, v(0.6, 0.05, 0.7)));
        for x in [1.45, 1.78, 2.1] {
            slung(c, v(x, 1.22 - (x - 1.45) * 0.35, -0.6), 1.7, 0.11, red());
        }
        c.bevel = 0.05;
        c.paint(deep());
        c.turned(v(0.45, 2.25, 0.6), Vec3::NEG_Z, &[(0.0, 0.2), (0.1, 0.28), (1.3, 0.28), (1.6, 0.18)], 14);
        c.paint(rgb(0.03, 0.03, 0.03)).turned(v(0.45, 2.25, 0.62), Vec3::NEG_Z, &[(0.0, 0.17), (0.05, 0.17)], 12);
        exhaust(c, v(0.45, 2.25, -0.85), 0.17);
        c.paint(steel());
        wing(c, (0.1, 1.85, -3.3, -4.0), (1.15, 1.95, -3.7, -4.15), 0.1);
        c.paint(red());
        c.slab(1.1, 1.18, &[(-3.6, 1.6), (-4.2, 1.6), (-4.35, 2.5), (-4.05, 2.5)]);
        leg(c, v(0.62, 1.0, 0.8), 0.24, deep());
        c.paint(red());
        c.set(v(0.0, 2.27, -1.6), turn(0.0, 0.1, 0.0), |c| {
            c.mark(&[(0.05, 0.5), (0.22, 0.5), (0.14, -0.6), (0.05, -0.6)])
        });
    });
    leg(c, v(0.0, 1.6, -3.2), 0.18, deep());
    gunmetal(c).rod(v(0.0, 2.2, 0.0), v(0.0, 3.5, 0.0), 0.11, 10);
    rotor(c, v(0.0, 2.85, 0.0), 3.2, 3, 0.26, red(), 1.0);
    rotor(c, v(0.0, 3.45, 0.0), 3.2, 3, 0.26, red(), -1.0);
    let ring = v(0.0, 0.75, 1.9);
    c.moving(Motion::Turret(ring));
    c.paint(deep()).turned(ring + Vec3::Y * 0.06, Vec3::NEG_Y, &[(0.0, 0.28), (0.14, 0.28), (0.26, 0.16)], 14);
    gunmetal(c).rod(ring + v(0.0, -0.18, 0.1), ring + v(0.0, -0.18, 1.45), 0.06, 8);
    c.turned(ring + v(0.0, -0.18, 1.35), Vec3::Z, &[(0.0, 0.1), (0.2, 0.1)], 8);
    c.moving(Motion::Still);
    Finish { dusty: 0.18, grain: 0.9, ..finish() }
}

/// The toxin chopper: an old light helicopter flown without its doors, drums of the stuff where
/// people sat, a boom of nozzles.
pub(super) fn toxin_chopper(c: &mut Clay) -> Finish {
    use gla::*;
    c.speck = 0.28;
    c.bevel = 0.05;
    // A bubble in front, an open cabin, the engine bare behind it.
    glass(c);
    c.lump(v(0.0, 1.5, 1.95), turn(0.0, 0.1, 0.0), v(1.5, 1.45, 1.8), 18);
    c.paint(rust());
    c.set(v(0.0, 1.5, 1.75), FLAT, |c| hoop(c, Vec3::ZERO, Vec3::Z, 0.77, 0.08));
    c.wire(&[v(0.0, 0.85, 2.4), v(0.0, 1.3, 2.88), v(0.0, 1.75, 2.78), v(0.0, 2.24, 2.0)], 0.04, 5);
    c.paint(sand());
    c.slab(-0.75, 0.75, &[(-1.3, 0.75), (2.2, 0.75), (2.3, 0.95), (-1.3, 1.0)]);
    c.slab(-0.72, 0.72, &[(-1.3, 2.05), (1.4, 2.12), (1.1, 2.35), (-1.2, 2.3)]);
    c.paint(blue()).cuboid(v(0.0, 1.5, -1.15), v(1.42, 1.2, 0.16));
    c.metal(rgb(0.3, 0.22, 0.17));
    c.both(|c| {
        c.rod(v(0.68, 0.9, 1.15), v(0.64, 2.2, 0.95), 0.05, 6);
        c.rod(v(0.68, 0.9, -1.0), v(0.64, 2.2, -1.0), 0.05, 6);
    });
    c.paint(toxin() * 0.8);
    drum(c, v(-0.32, 0.98, -0.35), Vec3::Y, 1.0, 0.33);
    drum(c, v(0.36, 0.98, -0.5), Vec3::Y, 1.0, 0.33);
    c.matte(sack() * 0.8).lump(v(0.35, 1.2, 0.4), FLAT, v(0.5, 0.45, 0.5), 8);
    // The pilot, a scarf over his face.
    c.matte(green()).lump(v(-0.3, 1.42, 1.35), FLAT, v(0.46, 0.7, 0.4), 9);
    c.team().lump(v(-0.3, 1.9, 1.4), FLAT, v(0.32, 0.36, 0.34), 9);
    // The tail: an open truss, a fin off something else.
    let spine = |t: f32| v(0.0, 2.05 - 0.1 * t, -1.1 - 3.1 * t);
    c.metal(rgb(0.42, 0.24, 0.13));
    let side = |k: usize, t: f32| {
        let w = 0.42 - 0.3 * t;
        spine(t) + [v(-w, 0.0, 0.0), v(w, 0.0, 0.0), v(0.0, -w * 1.9, 0.0)][k % 3]
    };
    for k in 0..3 {
        c.rod(side(k, 0.0), side(k, 1.0), 0.045, 5);
        for b in 0..5 {
            let (t, u) = (b as f32 / 5.0, (b + 1) as f32 / 5.0);
            c.rod(side(k, u), side(k + 1, u), 0.028, 4);
            c.rod(side(k + b % 2, t), side(k + 1 - b % 2, u), 0.028, 4);
        }
    }
    c.paint(primer());
    c.slab(-0.05, 0.05, &[(-3.7, 1.7), (-4.25, 1.5), (-4.6, 2.85), (-4.2, 2.9)]);
    c.team().cuboid(v(0.0, 2.62, -4.33), v(0.13, 0.3, 0.42));
    c.paint(sand());
    c.both(|c| wing(c, (0.05, 1.95, -3.3, -3.8), (0.95, 1.95, -3.45, -3.8), 0.07));
    for k in 0..2 {
        c.set(v(0.2, 2.3, -4.25), turn(0.0, k as f32 * PI + 0.7, 0.0), |c| {
            c.metal(rgb(0.15, 0.15, 0.15)).cuboid(v(0.0, 0.0, 0.36), v(0.03, 0.13, 0.7));
        });
    }
    // The engine: a block, its cylinders, a bent exhaust.
    gunmetal(c).cuboid(v(0.0, 2.5, -0.85), v(0.7, 0.45, 0.9));
    c.both(|c| {
        for z in [-1.1, -0.65] {
            c.turned(v(0.3, 2.5, z), Vec3::X, &[(0.0, 0.16), (0.12, 0.19), (0.24, 0.15), (0.36, 0.18), (0.4, 0.1)], 9);
        }
    });
    c.metal(rgb(0.3, 0.18, 0.12)).wire(&[v(0.35, 2.45, -1.2), v(0.55, 2.4, -1.6), v(0.6, 2.6, -2.0)], 0.08, 7);
    c.rod(v(0.0, 2.3, 0.0), v(0.0, 3.0, 0.0), 0.1, 9);
    rotor(c, v(0.0, 2.95, 0.0), 3.3, 2, 0.32, primer(), 1.0);
    // Skids, and the boom with its nozzles and hoses.
    c.metal(rgb(0.3, 0.24, 0.2));
    c.both(|c| {
        c.wire(&[v(1.0, 0.1, -1.6), v(1.0, 0.1, 1.9), v(1.0, 0.35, 2.4)], 0.06, 6);
        for z in [-0.9, 1.2] {
            c.rod(v(1.0, 0.1, z), v(0.6, 0.8, z), 0.05, 5);
        }
    });
    c.rod(v(-2.3, 1.05, 0.3), v(2.3, 1.05, 0.3), 0.07, 7);
    c.both(|c| {
        c.metal(rgb(0.3, 0.24, 0.2)).rod(v(0.7, 2.0, 0.3), v(1.7, 1.08, 0.3), 0.03, 4);
        for k in 0..4 {
            let x = 0.95 + k as f32 * 0.42;
            c.paint(toxin());
            c.turned(v(x, 1.02, 0.3), v(0.0, -1.0, 0.5), &[(0.0, 0.04), (0.1, 0.05), (0.24, 0.11)], 7);
        }
        c.matte(rgb(0.1, 0.1, 0.09)).wire(&[v(0.4, 1.7, -0.2), v(0.8, 1.4, 0.1), v(1.2, 1.1, 0.25)], 0.045, 5);
        c.team().cuboid(v(1.62, 1.05, 0.02), v(0.9, 0.28, 0.05));
        headlight(c, v(0.42, 0.85, 2.3), 0.09, rust());
    });
    Finish { dusty: 0.35, grain: 0.9, ..finish() }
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
    c.prop(v(0.0, 1.08, -1.28), super::support::SPIN, |c| {
        for k in 0..3 {
            c.set(v(0.0, 1.08, -1.28), Quat::from_rotation_z(k as f32 * TAU / 3.0 + 0.3), |c| {
                c.metal(rgb(0.12, 0.12, 0.13)).cuboid(v(0.0, 0.34, 0.0), v(0.09, 0.6, 0.025));
            });
        }
    });
    Finish { dusty: 0.08, grain: 0.8, ..finish() }
}

/// The rocket tank: two square boxes of rockets either side of a low turret.
pub(super) fn rocket_tank(c: &mut Clay) -> Finish {
    use apa::*;
    chassis(c);
    bricks(c, 260);
    deck(c, 1.49, 1.35, -2.3, 2.1, steel(), deep());
    let ring = v(0.0, 1.5, -0.2);
    c.paint(deep()).turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.05), (0.14, 1.02)], 26);
    c.moving(Motion::Turret(ring));
    c.bevel = 0.05;
    c.paint(steel());
    c.set(ring + Vec3::Y * 0.08, FLAT, |c| {
        c.plan(0.0, 0.55, 0.16, &oct([-0.62, 0.62, -1.15, 0.95], 0.3));
        c.slab(-0.3, 0.3, &[(-0.95, 0.5), (0.35, 0.5), (0.15, 0.9), (-0.8, 0.9)]);
        c.team().cuboid(v(0.0, 0.91, -0.35), v(0.5, 0.06, 0.65));
        c.paint(red()).turned(v(0.0, 0.9, 0.02), Vec3::Y, &[(0.0, 0.14), (0.2, 0.12), (0.25, 0.05)], 12);
        c.both(|c| c.paint(deep()).cuboid(v(0.72, 0.42, -0.1), v(0.35, 0.36, 0.6)));
    });
    hatch(c, ring + v(0.0, 0.62, 0.6), 0.22, steel());
    let trunnion = ring + v(0.0, 0.55, -0.1);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.both(|c| {
        c.set(trunnion + v(1.2, 0.12, 0.2), FLAT, |c| {
            c.bevel = 0.05;
            c.paint(steel()).cuboid(Vec3::ZERO, v(0.86, 0.9, 2.2));
            c.paint(deep());
            for z in [-0.75, 0.0, 0.75] {
                c.cuboid(v(0.0, 0.0, z), v(0.94, 0.98, 0.14));
            }
            c.team().cuboid(v(0.0, 0.49, -0.38), v(0.6, 0.06, 0.5));
            c.paint(brick()).cuboid(v(0.47, 0.0, 0.38), v(0.06, 0.6, 0.55));
            for row in 0..3 {
                for col in 0..3 {
                    let at = v((col as f32 - 1.0) * 0.27, (row as f32 - 1.0) * 0.28, 1.08);
                    c.matte(rgb(0.03, 0.03, 0.03)).turned(at, Vec3::Z, &[(0.0, 0.125), (0.05, 0.125)], 9);
                    c.paint(red()).turned(at, Vec3::Z, &[(0.0, 0.09), (0.08, 0.09), (0.26, 0.0)], 8);
                }
            }
        });
    });
    finish()
}

/// The toxin tank: the scorpion with its gun bored out into a sprayer, fed from tanks on its
/// back.
pub(super) fn toxin_tank(c: &mut Clay) -> Finish {
    use gla::*;
    let fin = super::tanks::scorpion(c);
    let ring = v(0.0, 1.52, -0.1);
    let at = v(0.0, 1.95, ring.z);
    // Still laid with the gun: a sleeve, coils of hose and a flared nozzle over its muzzle.
    c.paint(toxin());
    c.turned(at + Vec3::Z * 2.55, Vec3::Z, &[(0.0, 0.17), (0.05, 0.21), (0.6, 0.21), (0.65, 0.17)], 14);
    c.metal(rgb(0.25, 0.19, 0.14));
    let bell = [(0.0, 0.18), (0.25, 0.2), (0.7, 0.34), (0.7, 0.28), (0.3, 0.14)];
    c.turned(at + Vec3::Z * 3.45, Vec3::Z, &bell, 14);
    c.paint(toxin()).turned(at + Vec3::Z * 3.75, Vec3::Z, &[(0.0, 0.17), (0.02, 0.0)], 10);
    c.matte(rgb(0.1, 0.1, 0.09));
    c.wire(&[at + v(0.2, 0.15, 1.1), at + v(0.3, 0.05, 1.8), at + v(0.2, 0.1, 2.6)], 0.055, 6);
    c.moving(Motion::Turret(ring));
    // Two pressure bottles on the turret's flanks.
    c.both(|c| {
        c.paint(toxin() * 0.85);
        let bottle = [(0.0, 0.08), (0.08, 0.24), (0.2, 0.29), (1.25, 0.29), (1.4, 0.24), (1.48, 0.08)];
        c.turned(ring + v(1.42, 0.5, -0.85), Vec3::Z, &bottle, 14);
        c.metal(rust());
        for z in [-0.5, 0.2] {
            hoop(c, ring + v(1.42, 0.5, z), Vec3::Z, 0.31, 0.09);
        }
        c.matte(rgb(0.1, 0.1, 0.09));
        c.wire(&[ring + v(1.42, 0.5, 0.6), ring + v(1.1, 0.6, 1.0), ring + v(0.35, 0.55, 1.15)], 0.055, 6);
    });
    c.moving(Motion::Still);
    // The big one across the engine deck.
    c.paint(toxin() * 0.7);
    let tank = [(0.0, 0.12), (0.1, 0.36), (0.25, 0.44), (1.75, 0.44), (1.9, 0.36), (2.0, 0.12)];
    c.turned(v(-1.0, 2.05, -2.65), Vec3::X, &tank, 16);
    c.paint(rust());
    for x in [-0.65, 0.5] {
        hoop(c, v(x, 2.05, -2.65), Vec3::X, 0.465, 0.12);
        c.cuboid(v(x + 0.06, 1.6, -2.65), v(0.14, 0.4, 0.75));
    }
    fin
}

/// The toxin artillery: a flatbed with three fat mortars laid together, green shells racked
/// behind the cab.
pub(super) fn toxin_artillery(c: &mut Clay) -> Finish {
    use gla::*;
    for z in [1.95, -0.85, -1.95] {
        axle(c, 1.18, z, 0.5, 0.36, primer());
    }
    c.bevel = 0.05;
    c.paint(rust() * 0.6).cuboid(v(0.0, 0.8, -0.15), v(1.2, 0.3, 5.5));
    cab(c, 1.95, 1.05, 2.8, 0.82, 1.95, 0.7, sand(), rust());
    c.matte(rgb(0.36, 0.27, 0.17)).cuboid(v(0.0, 1.03, -1.0), v(2.45, 0.16, 3.7));
    c.both(|c| {
        c.paint(green()).set(v(1.24, 1.32, -0.95), turn(0.0, 0.0, 0.04), |c| c.cuboid(Vec3::ZERO, v(0.06, 0.45, 1.6)));
        c.paint(primer()).set(v(1.24, 1.3, -2.25), turn(0.0, 0.03, -0.05), |c| c.cuboid(Vec3::ZERO, v(0.06, 0.4, 0.9)));
        gunmetal(c).rod(v(1.12, 1.0, -2.75), v(1.12, 0.35, -2.75), 0.07, 8);
        c.turned(v(1.12, 0.3, -2.75), Vec3::Y, &[(0.0, 0.22), (0.1, 0.16)], 10);
    });
    for k in 0..6 {
        let x = (k as f32 - 2.5) * 0.36;
        c.paint(if k % 2 == 0 { toxin() } else { toxin() * 0.75 });
        c.turned(v(x, 1.1, 0.62), Vec3::Y, &[(0.0, 0.1), (0.1, 0.16), (0.65, 0.16), (0.95, 0.03)], 10);
    }
    c.metal(rust()).cuboid(v(0.0, 1.45, 0.62), v(2.25, 0.07, 0.42));
    let ring = v(0.0, 1.12, -1.25);
    c.metal(rgb(0.26, 0.2, 0.15)).turned(ring, Vec3::Y, &[(0.0, 0.95), (0.12, 0.92), (0.14, 0.6)], 20);
    c.moving(Motion::Turret(ring));
    c.paint(rust());
    c.both(|c| c.slab(0.82, 0.95, &[(-2.0, 1.24), (-0.6, 1.24), (-0.95, 2.15), (-1.5, 2.15)]));
    c.team().cuboid(v(0.0, 1.32, -2.05), v(1.6, 0.12, 0.35));
    let trunnion = ring + v(0.0, 0.85, 0.0);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.set(trunnion, FLAT, |c| {
        gunmetal(c).rod(v(-0.9, 0.0, 0.0), v(0.9, 0.0, 0.0), 0.12, 9);
        for x in [-0.52, 0.0, 0.52] {
            c.paint(if x == 0.0 { tan() } else { sand() });
            let tube = [
                (-0.85, 0.12),
                (-0.75, 0.25),
                (-0.3, 0.26),
                (1.9, 0.23),
                (1.92, 0.28),
                (2.15, 0.28),
                (2.15, 0.2),
                (1.6, 0.18),
            ];
            c.turned(v(x, 0.0, 0.0), Vec3::Z, &tube, 14);
            c.paint(toxin()).turned(v(x, 0.0, 1.45), Vec3::Z, &[(0.0, 0.245), (0.2, 0.242)], 14);
        }
        c.metal(rust());
        for z in [0.35, 1.1] {
            c.cuboid(v(0.0, 0.0, z), v(1.65, 0.14, 0.16));
        }
    });
    c.moving(Motion::Still);
    bags(c, v(-0.7, 1.1, -2.65), 4, 200);
    finish()
}
