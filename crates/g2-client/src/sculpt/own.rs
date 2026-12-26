//! What single generals have in place of their side's: one version each of a tank, a turret or a
//! building that carries a name of its own (`change.*` in `generals.toml`). Their soldiers are
//! with the others in `infantry`.

use super::aircraft::{canopy, exhaust, fin, hull, leg, slung, wing};
use super::apa_buildings::{casemate, dome, horns, lookout};
use super::apa_vehicles::coach;
use super::kit::*;
use super::tanks::{aegis_hull, grille, hatch, rope, smoke, turn, v, warlord};
use super::yard::*;
use super::*;

/// A poison no paint maker sells.
pub(super) fn toxin() -> Vec3 {
    rgb(0.38, 0.62, 0.12)
}

fn hazard() -> Vec3 {
    rgb(0.80, 0.60, 0.07)
}

/// The sign for what radiates, flat on the ground of the frame, `r` across its blades.
fn trefoil(c: &mut Clay, r: f32) {
    for k in 0..3 {
        c.set(Vec3::Y * 0.004, turn(k as f32 * TAU / 3.0, 0.0, 0.0), |c| {
            let rim = |a: f32, r: f32| (a.sin() * r, a.cos() * r);
            c.mark(&[rim(-0.52, r * 0.3), rim(-0.52, r), rim(0.0, r * 1.06), rim(0.52, r), rim(0.52, r * 0.3)]);
        });
    }
    c.turned(Vec3::ZERO, Vec3::Y, &[(0.0, r * 0.19), (0.012, r * 0.18)], 10);
}

/// A laser along +Z from `at`: a finned housing, a lit core through focusing rings that narrow
/// toward the lens, `l` long.
fn emitter(c: &mut Clay, at: Vec3, l: f32, r: f32) {
    use eu::*;
    let from = |z: f32| at + Vec3::Z * z;
    c.paint(slate());
    c.turned(at, Vec3::Z, &[(0.0, r * 0.8), (0.06, r), (l * 0.24, r), (l * 0.28, r * 0.62)], 18);
    c.metal(rgb(0.30, 0.31, 0.32));
    for k in 0..6 {
        let z = l * (0.03 + k as f32 * 0.032);
        c.turned(from(z), Vec3::Z, &[(0.0, r * 1.18), (l * 0.012, r * 1.18)], 18);
    }
    c.glow().turned(from(l * 0.27), Vec3::Z, &[(0.0, r * 0.4), (l * 0.6, r * 0.34)], 12);
    // Three rails carry the rings.
    c.paint(dark());
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0 + PI / 2.0;
        let o = v(a.cos(), a.sin(), 0.0) * r * 0.78;
        c.rod(from(l * 0.2) + o, from(l * 0.9) + o * 0.86, r * 0.14, 6);
    }
    for k in 0..4 {
        let (z, out) = (l * (0.36 + k as f32 * 0.135), r * (1.12 - k as f32 * 0.05));
        c.paint(if k == 1 { orange() } else { pale() });
        c.turned(
            from(z),
            Vec3::Z,
            &[(0.0, r * 0.56), (0.0, out), (l * 0.045, out), (l * 0.045, r * 0.56), (0.0, r * 0.56)],
            18,
        );
    }
    // The lens in its hood.
    c.paint(slate());
    let hood = [(0.0, r * 0.5), (l * 0.03, r), (l * 0.14, r * 1.12), (l * 0.14, r * 0.9), (l * 0.09, r * 0.8)];
    c.turned(from(l * 0.86), Vec3::Z, &hood, 18);
    c.glow().turned(from(l * 0.93), Vec3::Z, &[(0.0, r * 0.84), (l * 0.03, r * 0.55), (l * 0.04, 0.0)], 16);
}

/// The laser tank: the Aegis's hull under a flat turret built round a laser, its capacitors along
/// the flanks and a radiator behind.
pub(super) fn laser_tank(c: &mut Clay) -> Finish {
    use eu::*;
    aegis_hull(c);
    let ring = v(0.0, 1.56, -0.25);
    c.paint(dark());
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.22), (0.14, 1.18)], 32);
    c.moving(Motion::Turret(ring));
    let z = ring.z;
    c.bevel = 0.045;
    c.paint(slate());
    c.plan_both(1.66, 2.12, 0.1, &[(0.55, z + 1.6), (1.2, z + 0.7), (1.25, z - 1.3), (0.95, z - 1.7)]);
    c.paint(pale());
    c.plan_both(2.1, 2.36, 0.16, &[(0.42, z + 0.85), (0.86, z + 0.3), (0.9, z - 0.95), (0.6, z - 1.35)]);
    c.both(|c| {
        // Cheeks swept back from the laser, a dark gap behind them.
        c.paint(grey());
        c.loft(
            &[
                v(0.46, 1.70, z + 1.95),
                v(1.66, 1.70, z + 0.75),
                v(1.72, 1.70, z + 0.1),
                v(1.28, 1.70, z + 0.35),
                v(0.46, 1.70, z + 1.2),
            ],
            &[
                v(0.46, 2.14, z + 1.5),
                v(1.44, 2.14, z + 0.55),
                v(1.5, 2.14, z + 0.1),
                v(1.2, 2.14, z + 0.35),
                v(0.46, 2.14, z + 1.1),
            ],
        );
        // Capacitors on the flank, lit between their bands.
        let bank = v(1.46, 1.96, z - 1.5);
        c.paint(pale());
        c.turned(bank, Vec3::Z, &[(0.0, 0.12), (0.06, 0.27), (1.42, 0.27), (1.48, 0.12)], 16);
        c.glow();
        for k in 0..3 {
            c.turned(bank + Vec3::Z * (0.28 + k as f32 * 0.42), Vec3::Z, &[(0.0, 0.285), (0.09, 0.285)], 16);
        }
        c.paint(slate());
        for k in 0..2 {
            c.cuboid(bank + v(-0.12, -0.05, 0.53 + k as f32 * 0.42), v(0.5, 0.5, 0.1));
        }
        c.matte(rgb(0.07, 0.07, 0.07));
        c.wire(&[bank + v(0.0, 0.05, 1.42), bank + v(-0.1, 0.12, 1.85), v(0.5, 2.1, z + 1.0)], 0.06, 6);
        c.team();
        c.set(v(1.62, 1.93, z + 0.42), turn(0.09, 0.0, 0.46), |c| c.cuboid(Vec3::ZERO, v(0.07, 0.3, 0.55)));
        smoke(c, v(1.05, 2.12, z - 1.2), 3, slate());
    });
    // The radiator: upright fins between two frames.
    c.paint(slate());
    for y in [1.74, 2.3] {
        c.cuboid(v(0.0, y, z - 2.0), v(2.0, 0.07, 0.62));
    }
    c.metal(rgb(0.34, 0.35, 0.36));
    for k in 0..11 {
        c.cuboid(v((k as f32 - 5.0) * 0.185, 2.02, z - 2.0), v(0.045, 0.54, 0.54));
    }
    c.paint(orange()).cuboid(v(0.0, 2.02, z - 1.72), v(1.9, 0.08, 0.06));
    c.team();
    c.set(Vec3::Y * 2.365, FLAT, |c| {
        c.both(|c| c.mark(&[(0.0, z + 0.7), (0.3, z + 0.7), (0.7, z + 0.2), (0.7, z - 0.05), (0.0, z + 0.36)]));
    });
    c.paint(rgb(0.85, 0.85, 0.82));
    c.set(v(0.32, 2.365, z - 0.98), Quat::from_rotation_y(PI), |c| c.stencil("12", 0.34));
    hatch(c, v(-0.42, 2.35, z - 0.45), 0.27, grey());
    // The sight that lays it.
    c.paint(slate());
    c.turned(
        v(0.48, 2.35, z - 0.22),
        Vec3::Y,
        &[(0.0, 0.2), (0.1, 0.19), (0.12, 0.13), (0.2, 0.19), (0.44, 0.17), (0.46, 0.08)],
        14,
    );
    c.glow().cuboid(v(0.48, 2.67, z - 0.05), v(0.17, 0.12, 0.04));
    aerial(c, v(-0.95, 2.1, z - 1.55), 1.5);
    let trunnion = v(0.0, 1.95, z + 0.9);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.paint(grey());
    c.loft(
        &[v(-0.42, 1.68, z + 0.8), v(0.42, 1.68, z + 0.8), v(0.42, 2.24, z + 0.8), v(-0.42, 2.24, z + 0.8)],
        &[v(-0.3, 1.74, z + 1.75), v(0.3, 1.74, z + 1.75), v(0.3, 2.18, z + 1.75), v(-0.3, 2.18, z + 1.75)],
    );
    emitter(c, v(0.0, 1.95, z + 1.7), 3.1, 0.28);
    finish()
}

/// The foot of the EU's special turrets: a round keep of `n` buttresses, lit between them.
fn keep(c: &mut Clay, n: usize) {
    use eu::*;
    pad(c, 2.5, 0.8);
    c.bevel = 0.05;
    c.paint(slate()).turned(v(0.0, G, 0.0), Vec3::Y, &[(0.0, 2.12), (0.24, 2.06), (0.26, 1.8)], 24);
    clad(c).turned(v(0.0, G + 0.2, 0.0), Vec3::Y, &[(0.0, 1.75), (0.35, 1.7), (0.85, 1.36), (0.95, 1.3)], 24);
    c.glow().turned(v(0.0, G + 0.62, 0.0), Vec3::Y, &[(0.0, 1.62), (0.09, 1.57)], 24);
    for k in 0..n {
        c.set(Vec3::ZERO, turn((k as f32 + 0.5) * TAU / n as f32, 0.0, 0.0), |c| {
            c.paint(pale());
            c.slab(-0.24, 0.24, &[(1.2, G), (2.2, G), (2.12, 0.62), (1.6, 1.28), (1.2, 1.28)]);
            c.paint(orange()).cuboid(v(0.0, 0.52, 2.14), v(0.3, 0.12, 0.08));
        });
    }
}

/// The pulse turret: a coil that hums between two horns, six missiles round it.
pub(super) fn pulse_turret(c: &mut Clay) -> Finish {
    use eu::*;
    keep(c, 6);
    let hub = v(0.0, 1.4, 0.0);
    c.paint(dark()).turned(hub, Vec3::Y, &[(0.0, 1.15), (0.18, 1.1), (0.2, 0.8)], 20);
    c.moving(Motion::Turret(hub));
    c.set(hub + Vec3::Y * 0.18, FLAT, |c| {
        c.paint(grey()).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.95), (0.25, 0.9), (0.28, 0.62), (0.5, 0.6)], 18);
        c.both(|c| {
            // The fork that holds the launcher, a horn on each prong.
            c.paint(slate());
            c.slab(1.12, 1.4, &[(-0.7, 0.1), (0.6, 0.1), (0.42, 1.65), (-0.35, 1.65)]);
            c.cuboid(v(0.8, 0.22, 0.0), v(0.9, 0.3, 0.9));
            c.team().cuboid(v(1.42, 0.85, 0.0), v(0.05, 0.85, 0.5));
            c.paint(pale()).turned(v(1.26, 1.6, 0.0), Vec3::Y, &[(0.0, 0.22), (0.1, 0.2), (0.95, 0.07)], 12);
            c.glow();
            for k in 0..3 {
                hoop(c, v(1.26, 1.8 + k as f32 * 0.22, 0.0), Vec3::Y, 0.25 - k as f32 * 0.035, 0.07);
            }
            c.turned(v(1.26, 2.52, 0.0), Vec3::Y, &[(0.0, 0.05), (0.08, 0.1), (0.16, 0.05), (0.18, 0.0)], 10);
        });
    });
    let trunnion = hub + v(0.0, 1.3, 0.0);
    c.moving(Motion::Barrel { pivot: hub, trunnion });
    c.set(trunnion, FLAT, |c| {
        c.paint(slate()).rod(v(-1.15, 0.0, 0.0), v(1.15, 0.0, 0.0), 0.18, 12);
        c.paint(grey());
        c.turned(v(0.0, 0.0, -0.95), Vec3::Z, &[(0.0, 0.45), (0.12, 0.72), (0.5, 0.74), (0.55, 0.4)], 20);
        c.paint(orange()).turned(v(0.0, 0.0, 0.45), Vec3::Z, &[(0.0, 0.9), (0.1, 0.9)], 20);
        c.paint(dark()).turned(v(0.0, 0.0, -0.5), Vec3::Z, &[(0.0, 0.34), (1.6, 0.3)], 14);
        c.glow();
        for k in 0..4 {
            c.turned(v(0.0, 0.0, -0.1 + k as f32 * 0.32), Vec3::Z, &[(0.0, 0.36), (0.12, 0.36)], 14);
        }
        c.turned(v(0.0, 0.0, 1.08), Vec3::Z, &[(0.0, 0.29), (0.12, 0.2), (0.18, 0.0)], 14);
        for k in 0..6 {
            let a = (k as f32 + 0.5) * TAU / 6.0;
            let at = v(a.sin() * 0.62, a.cos() * 0.62, -0.75);
            c.tube(at + Vec3::Z * 1.75);
            c.paint(pale());
            c.turned(at, Vec3::Z, &[(0.0, 0.22), (0.05, 0.25), (1.75, 0.25), (1.75, 0.2), (1.6, 0.19)], 12);
            c.matte(rgb(0.03, 0.03, 0.035)).turned(at + Vec3::Z * 1.6, Vec3::Z, &[(0.0, 0.2), (0.03, 0.2)], 10);
            c.paint(rgb(0.75, 0.75, 0.72));
            c.turned(at + Vec3::Z * 1.6, Vec3::Z, &[(0.0, 0.12), (0.12, 0.11), (0.28, 0.0)], 8);
        }
    });
    c.moving(Motion::Still);
    done(finish())
}

/// The laser turret: a lens as tall as a man on a slim mast, a prism over it that shares out the
/// light, cables down to the grid.
pub(super) fn laser_turret(c: &mut Clay) -> Finish {
    use eu::*;
    keep(c, 4);
    c.matte(rgb(0.06, 0.06, 0.065));
    for k in 0..4 {
        c.set(Vec3::ZERO, turn(k as f32 * PI / 2.0, 0.0, 0.0), |c| {
            c.wire(&[v(0.0, G + 0.08, 2.3), v(0.0, G + 0.3, 2.0), v(0.0, 1.05, 1.62), v(0.0, 1.42, 1.0)], 0.09, 7);
        });
    }
    let hub = v(0.0, 1.38, 0.0);
    c.paint(dark()).turned(hub, Vec3::Y, &[(0.0, 1.1), (0.18, 1.05), (0.2, 0.7)], 20);
    c.moving(Motion::Turret(hub));
    c.set(hub + Vec3::Y * 0.18, FLAT, |c| {
        c.paint(grey()).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.8), (0.3, 0.72), (0.5, 0.4), (0.8, 0.36)], 16);
        // A shell of two leaves, open where the laser swings.
        c.both(|c| {
            c.paint(pale());
            c.slab(0.5, 0.78, &[(-1.05, 0.25), (0.75, 0.25), (1.05, 0.95), (0.35, 2.2), (-0.35, 2.5), (-1.05, 1.5)]);
            c.paint(slate());
            c.slab(0.74, 0.9, &[(-0.75, 0.45), (0.5, 0.45), (0.65, 0.95), (0.2, 1.75), (-0.75, 1.3)]);
            c.team().slab(0.86, 0.94, &[(-0.55, 0.62), (0.3, 0.62), (0.42, 0.95), (0.1, 1.45), (-0.55, 1.15)]);
        });
        grille(c, v(0.0, 0.45, -0.85), 0.9, 0.5, 5, dark());
        // The prism between the tips, lit from within.
        c.glow();
        c.loft(
            &[v(-0.46, 2.0, 0.42), v(-0.46, 2.0, -0.5), v(-0.46, 2.62, -0.04)],
            &[v(0.46, 2.0, 0.42), v(0.46, 2.0, -0.5), v(0.46, 2.62, -0.04)],
        );
        c.paint(orange());
        c.both(|c| c.cuboid(v(0.64, 2.12, -0.05), v(0.34, 0.14, 0.62)));
    });
    let trunnion = hub + v(0.0, 1.35, 0.0);
    c.moving(Motion::Barrel { pivot: hub, trunnion });
    c.paint(slate()).rod(trunnion - Vec3::X * 0.6, trunnion + Vec3::X * 0.6, 0.2, 12);
    emitter(c, trunnion - Vec3::Z * 0.95, 3.6, 0.36);
    c.moving(Motion::Still);
    done(finish())
}

/// The storm fighter: a broad diamond of a wing, two engines apart under fins that lean out, a
/// laser in a blister on its back.
pub(super) fn storm_fighter(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.24;
    c.bevel = 0.05;
    c.paint(slate() * 1.35);
    let body = [
        (3.75, 0.03, 0.95, 1.0),
        (3.0, 0.24, 0.8, 1.14),
        (1.9, 0.44, 0.72, 1.34),
        (0.5, 0.92, 0.68, 1.4),
        (-1.3, 1.08, 0.7, 1.34),
        (-2.6, 0.9, 0.76, 1.16),
    ];
    hull(c, &body, 0.5);
    canopy(
        c,
        &[(2.6, 0.1, 1.12, 1.2), (2.15, 0.25, 1.15, 1.52), (1.45, 0.28, 1.24, 1.66), (0.5, 0.14, 1.34, 1.5)],
        &[(1.3, 0.285, 1.28, 1.66)],
        dark(),
    );
    c.both(|c| {
        // Intakes under the shoulders, their lips raked.
        c.paint(grey());
        c.loft(
            &[v(0.46, 0.66, 1.45), v(1.05, 0.72, 1.05), v(1.05, 1.16, 1.25), v(0.46, 1.24, 1.7)],
            &[v(0.5, 0.64, -1.3), v(1.18, 0.74, -1.3), v(1.12, 1.18, -1.3), v(0.5, 1.32, -1.3)],
        );
        c.paint(rgb(0.03, 0.03, 0.035));
        c.loft(
            &[v(0.54, 0.73, 1.45), v(0.98, 0.78, 1.12), v(0.98, 1.1, 1.26), v(0.54, 1.17, 1.63)],
            &[v(0.54, 0.73, 1.2), v(0.98, 0.78, 0.9), v(0.98, 1.1, 1.04), v(0.54, 1.17, 1.4)],
        );
        // The wing: a long root, both edges swept to a short tip.
        c.paint(slate() * 1.35);
        wing(c, (0.95, 1.02, 1.25, -2.25), (2.3, 0.99, -0.75, -1.65), 0.22);
        c.paint(pale());
        wing(c, (2.28, 0.99, -0.72, -1.62), (2.55, 0.98, -1.12, -1.6), 0.1);
        c.team();
        c.set(v(1.62, 1.12, -0.95), turn(0.0, 0.0, -0.075), |c| {
            c.plan(0.0, 0.035, 0.0, &[(-0.34, 0.95), (0.42, -0.2), (0.42, -0.62), (-0.34, 0.4)])
        });
        // The chine from nose to wing.
        c.paint(grey());
        wing(c, (0.3, 1.02, 3.1, 0.6), (0.95, 1.03, 1.5, 0.4), 0.08);
        // Tailplane and leaning fin, its tip in the owner's colour.
        c.paint(slate() * 1.35);
        wing(c, (0.92, 0.95, -2.05, -3.2), (1.95, 0.94, -2.85, -3.3), 0.1);
        fin(c, (0.86, 1.16), 0.5, 0.95, (-1.2, -2.6), (-2.0, -2.75), 0.13);
        c.team();
        fin(c, (1.31, 1.99), 0.5, 0.28, (-1.98, -2.74), (-2.2, -2.8), 0.1);
        exhaust(c, v(0.46, 0.98, -2.55), 0.32);
        c.paint(orange());
        c.set(v(0.5, 1.4, -0.9), FLAT, |c| c.mark(&[(-0.03, 0.8), (0.03, 0.8), (0.03, -0.8), (-0.03, -0.8)]));
        // Four missiles in all, and long ones at that.
        for (x, z) in [(1.35, -0.55), (1.85, -0.95)] {
            gunmetal(c).cuboid(v(x, 0.89, z), v(0.06, 0.12, 0.6));
            slung(c, v(x, 0.76, z - 0.75), 1.6, 0.085, orange());
            c.tube(v(x, 0.76, z + 0.85));
            c.bevel = 0.05;
        }
        leg(c, v(0.78, 0.8, -1.0), 0.24, pale());
    });
    // The blister with the laser that keeps missiles off.
    c.paint(pale());
    c.turned(v(0.0, 1.32, -0.75), Vec3::Y, &[(0.0, 0.34), (0.1, 0.32), (0.2, 0.22), (0.25, 0.0)], 16);
    c.glow().turned(v(0.0, 1.45, -0.5), v(0.0, 0.35, 1.0), &[(0.0, 0.13), (0.06, 0.1), (0.09, 0.0)], 12);
    leg(c, v(0.0, 0.8, 2.05), 0.18, pale());
    grille(c, v(0.0, 1.33, -1.65), 0.5, 0.7, 5, dark());
    let mut f = finish();
    (f.dusty, f.grain) = (0.08, 0.8);
    f
}

/// The Colossus: the heavy tank behind a ram, a tower of loudspeakers and colours on its turret.
pub(super) fn colossus(c: &mut Clay) -> Finish {
    use apa::*;
    let fin = super::apa_vehicles::heavy_tank(c);
    let ring = v(0.0, 1.95, -0.4);
    c.moving(Motion::Turret(ring));
    let top = v(0.0, 3.28, ring.z - 1.0);
    c.bevel = 0.04;
    // The tower over the turret's stern.
    c.paint(deep()).turned(top, Vec3::Y, &[(0.0, 0.62), (0.16, 0.58), (0.2, 0.36), (0.75, 0.3)], 18);
    c.paint(red());
    hoop(c, top + Vec3::Y * 0.5, Vec3::Y, 0.42, 0.14);
    horns(c, top + Vec3::Y * 1.02, 0.62);
    c.paint(steel());
    c.turned(top + Vec3::Y * 1.3, Vec3::Y, &[(0.0, 0.3), (0.12, 0.42), (0.2, 0.4), (0.32, 0.12)], 14);
    c.glow().turned(top + Vec3::Y * 1.6, Vec3::Y, &[(0.0, 0.1), (0.1, 0.13), (0.2, 0.05), (0.22, 0.0)], 10);
    c.both(|c| {
        // Colours on two staves either side of it.
        gunmetal(c).rod(v(1.35, 2.9, ring.z - 1.85), v(1.5, 4.7, ring.z - 2.0), 0.035, 6);
        c.team();
        c.sheet((2, 4), 0.03, |u, t| {
            v(1.5 + 0.05 * (u * 5.0).sin() * t, 4.62 - t * 1.05, ring.z - 2.02 - u * 0.62 - 0.08 * (t * 4.0).sin() * u)
        });
        // More armour hung on the cheeks, the bolts showing.
        c.paint(red() * 0.9);
        c.set(v(1.68, 2.52, ring.z + 1.52), turn(0.727, -0.25, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(1.05, 0.62, 0.12));
            c.metal(rgb(0.2, 0.2, 0.2));
            for (x, y) in [(-0.42, -0.22), (0.42, -0.22), (-0.42, 0.22), (0.42, 0.22)] {
                c.rod(v(x, y, 0.0), v(x, y, 0.09), 0.05, 6);
            }
        });
    });
    c.moving(Motion::Still);
    // The ram: two blades to a point, teeth along the foot, struts back to the hull.
    c.both(|c| {
        c.bevel = 0.05;
        c.paint(red());
        c.loft(
            &[v(0.0, 0.35, 5.25), v(2.45, 0.35, 4.75), v(2.45, 0.35, 4.55), v(0.0, 0.35, 5.0)],
            &[v(0.0, 1.35, 5.5), v(2.6, 1.35, 4.85), v(2.6, 1.35, 4.65), v(0.0, 1.35, 5.25)],
        );
        c.metal(rgb(0.32, 0.31, 0.30));
        for k in 0..6 {
            let x = 0.22 + k as f32 * 0.42;
            c.set(v(x, 0.34, 5.2 - x * 0.205), turn(0.2, 0.35, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.2, 0.12, 0.5)));
        }
        c.paint(hazard());
        c.loft(
            &[v(0.0, 1.35, 5.53), v(2.6, 1.35, 4.88), v(2.6, 1.35, 4.62), v(0.0, 1.35, 5.22)],
            &[v(0.0, 1.45, 5.53), v(2.6, 1.45, 4.88), v(2.6, 1.45, 4.62), v(0.0, 1.45, 5.22)],
        );
        c.paint(deep());
        c.rod(v(1.0, 0.95, 4.0), v(1.0, 0.85, 5.0), 0.14, 8);
        c.rod(v(1.9, 1.3, 4.0), v(2.0, 1.0, 4.75), 0.12, 8);
        // Chimneys off the engine, scorched at the lip.
        c.metal(rgb(0.24, 0.16, 0.11));
        c.turned(
            v(1.08, 2.15, -3.75),
            v(0.0, 1.0, -0.18),
            &[(0.0, 0.2), (0.1, 0.15), (0.95, 0.15), (0.97, 0.2), (1.12, 0.2), (1.12, 0.13), (0.8, 0.12)],
            12,
        );
    });
    fin
}

/// The fission tank: the Warlord with a reactor where its engine was and hazard paint to say so.
pub(super) fn fission_tank(c: &mut Clay) -> Finish {
    use apa::*;
    let fin = warlord(c);
    c.moving(Motion::Still);
    c.bevel = 0.04;
    let core = v(0.0, 1.5, -2.62);
    c.paint(deep()).turned(core, Vec3::Y, &[(0.0, 0.82), (0.16, 0.8), (0.2, 0.62)], 20);
    c.glow().turned(core + Vec3::Y * 0.18, Vec3::Y, &[(0.0, 0.56), (0.55, 0.56)], 18);
    c.paint(steel());
    for k in 0..10 {
        c.set(core + Vec3::Y * 0.46, turn(k as f32 * TAU / 10.0, 0.0, 0.0), |c| {
            c.cuboid(v(0.0, 0.0, 0.58), v(0.15, 0.58, 0.16));
        });
    }
    c.paint(hazard()).turned(
        core + Vec3::Y * 0.72,
        Vec3::Y,
        &[(0.0, 0.68), (0.12, 0.68), (0.22, 0.5), (0.24, 0.0)],
        20,
    );
    c.matte(black_());
    c.set(core + Vec3::Y * 0.965, Quat::from_rotation_y(PI), |c| trefoil(c, 0.4));
    c.both(|c| {
        // Cooling pipes from the reactor over the fenders, a rack of spent rods on each.
        c.metal(rgb(0.42, 0.42, 0.40));
        for k in 0..2 {
            let z = core.z + 0.2 - k as f32 * 0.32;
            c.wire(&[v(0.5, 1.95, z), v(1.05, 1.98, z), v(1.35, 1.8, z), v(1.38, 1.3, z)], 0.075, 7);
        }
        c.paint(hazard());
        c.cuboid(v(1.62, 1.36, -2.45), v(0.5, 0.2, 1.1));
        c.glow();
        for k in 0..4 {
            c.turned(v(1.62, 1.42, -2.84 + k as f32 * 0.26), Vec3::Y, &[(0.0, 0.08), (0.34, 0.08), (0.4, 0.04)], 8);
        }
    });
    rope(c, &[v(-0.9, 1.1, 3.15), v(0.0, 0.98, 3.25), v(0.9, 1.1, 3.15)]);
    let ring = v(0.0, 1.55, 0.05);
    c.moving(Motion::Turret(ring));
    c.both(|c| {
        c.paint(hazard());
        c.set(ring + v(1.36, 0.42, -0.62), turn(2.05, -0.42, 0.0), |c| {
            c.tapered(-0.13, [-0.3, 0.3, 0.05, 0.13], 0.17, [-0.26, 0.26, 0.02, 0.1]);
            c.matte(black_());
            c.set(v(0.0, 0.02, 0.125), turn(0.0, PI / 2.0 - 0.1, 0.0), |c| trefoil(c, 0.13));
        });
    });
    // The gun ends in a flask of a muzzle that glows after the shot.
    let trunnion = ring + v(0.0, 0.42, 1.0);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    let muzzle = ring + v(0.0, 0.42, 4.55);
    c.paint(hazard()).turned(muzzle, Vec3::Z, &[(0.0, 0.17), (0.08, 0.27), (0.2, 0.27), (0.24, 0.18)], 16);
    c.paint(deep()).turned(
        muzzle + Vec3::Z * 0.24,
        Vec3::Z,
        &[(0.0, 0.18), (0.12, 0.25), (0.45, 0.25), (0.5, 0.2), (0.5, 0.12), (0.4, 0.11)],
        16,
    );
    c.glow().turned(muzzle + Vec3::Z * 0.36, Vec3::Z, &[(0.0, 0.262), (0.09, 0.262)], 16);
    fin
}

fn black_() -> Vec3 {
    rgb(0.05, 0.05, 0.05)
}

/// The assault carrier: eight wheels under a keel-sided hull, rifles out of every port, two
/// gunners on the roof and a wedge before the cab.
pub(super) fn assault_carrier(c: &mut Clay) -> Finish {
    use apa::*;
    coach(c, &[2.35, 0.15, -1.3, -2.75], 2.35);
    c.bevel = 0.05;
    c.paint(brick());
    c.tapered(1.05, [-1.34, 1.34, -3.65, 1.75], 1.95, [-1.58, 1.58, -3.65, 1.75]);
    c.paint(steel());
    c.tapered(1.95, [-1.58, 1.58, -3.65, 1.75], 2.78, [-1.12, 1.12, -3.45, 1.55]);
    c.both(|c| {
        // Skirts over the wheels, in plates.
        for k in 0..4 {
            let z = 1.62 - k as f32 * 1.33;
            c.paint(if k % 2 == 0 { steel() } else { deep() });
            c.slab(1.56, 1.68, &[(z - 1.24, 1.2), (z - 0.12, 1.2), (z, 1.4), (z, 1.96), (z - 1.24, 1.96)]);
        }
        // A port in every plate of the upper side and a rifle out of it.
        for k in 0..4 {
            let z = 1.0 - k as f32 * 1.33;
            c.set(v(1.4, 2.3, z), turn(PI / 2.0, 0.0, 0.0) * turn(0.0, -0.5, 0.0), |c| {
                c.paint(deep()).cuboid(v(0.0, 0.0, 0.0), v(0.62, 0.42, 0.1));
                c.matte(black_()).cuboid(v(0.0, 0.0, 0.05), v(0.44, 0.17, 0.03));
                c.team().cuboid(v(0.0, 0.27, 0.0), v(0.9, 0.12, 0.08));
            });
            gunmetal(c).rod(v(1.4, 2.32, z), v(2.12, 2.26, z + 0.08), 0.034, 6);
            c.rod(v(1.42, 2.27, z), v(1.72, 2.25, z + 0.05), 0.055, 6);
        }
        gunmetal(c);
        c.wire(&[v(0.95, 2.8, 1.3), v(0.95, 2.95, 1.2), v(0.95, 2.95, -3.1), v(0.95, 2.8, -3.2)], 0.035, 5);
    });
    // The gunners: a tub each, a heavy gun behind a shield.
    for (z, yaw) in [(0.75, 0.0), (-2.45, PI)] {
        c.set(v(0.0, 2.76, z), turn(yaw, 0.0, 0.0), |c| {
            c.paint(deep()).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.6), (0.24, 0.56), (0.25, 0.46), (0.1, 0.44)], 18);
            c.paint(steel());
            c.both(|c| c.set(v(0.24, 0.42, 0.5), turn(0.3, -0.12, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.36, 0.46, 0.05))));
            gunmetal(c);
            c.turned(
                v(0.0, 0.46, 0.05),
                Vec3::Z,
                &[(0.0, 0.08), (0.55, 0.08), (0.57, 0.04), (1.35, 0.04), (1.36, 0.065), (1.5, 0.065)],
                8,
            );
            c.paint(red()).cuboid(v(-0.2, 0.42, 0.25), v(0.2, 0.22, 0.28));
        });
    }
    c.team().cuboid(v(0.0, 2.8, -0.85), v(1.5, 0.07, 1.1));
    c.paint(bone());
    c.set(v(0.0, 2.84, -0.85), Quat::from_rotation_y(PI), |c| c.stencil("27", 0.6));
    // The wedge, and the ramp behind.
    c.both(|c| {
        c.paint(red());
        c.loft(
            &[v(0.0, 0.3, 4.15), v(1.6, 0.3, 3.75), v(1.6, 0.3, 3.62), v(0.0, 0.3, 3.98)],
            &[v(0.0, 1.0, 4.0), v(1.65, 1.0, 3.7), v(1.65, 1.0, 3.55), v(0.0, 1.0, 3.8)],
        );
    });
    c.paint(red()).cuboid(v(0.0, 1.72, -3.68), v(1.8, 1.5, 0.12));
    c.paint(deep());
    for y in [1.25, 1.75, 2.25] {
        c.cuboid(v(0.0, y, -3.75), v(1.6, 0.09, 0.05));
    }
    aerial(c, v(-1.05, 2.5, 1.3), 1.4);
    finish()
}

/// The stronghold: the bunker with a second floor of slits on it and the lookout on top of that.
pub(super) fn stronghold(c: &mut Clay) -> Finish {
    use apa::*;
    casemate(c);
    let ring = |w: f32| oct([-w, w, -w, w], w * 0.586);
    let cast = |c: &mut Clay, shade: f32| {
        c.stuff(Slot::Concrete, Vec3::splat(shade), 0.4);
    };
    c.bevel = 0.07;
    cast(c, 0.84);
    c.plan(2.6, 3.22, 0.1, &ring(1.86));
    c.matte(rgb(0.02, 0.02, 0.02)).plan(3.15, 3.75, 0.0, &ring(1.42));
    cast(c, 0.8);
    c.plan(3.68, 4.02, 0.1, &ring(1.92));
    c.paint(red());
    rim(c, &ring(1.9), 3.6, 0.1, 0.14);
    for k in 0..8 {
        c.set(Vec3::ZERO, turn(k as f32 * PI / 4.0, 0.0, 0.0), |c| {
            if k % 2 == 1 {
                c.paint(steel()).cuboid(v(0.0, 3.2, 1.8), v(0.9, 0.12, 0.3));
                gunmetal(c).turned(
                    v(0.0, 3.44, 1.35),
                    v(0.0, -0.06, 1.0),
                    &[(0.0, 0.08), (0.5, 0.08), (0.52, 0.042), (0.95, 0.042), (0.97, 0.065), (1.1, 0.065)],
                    10,
                );
            } else {
                // A shutter let down over the slit, the owner's colour on it.
                c.paint(steel());
                c.set(v(0.0, 3.42, 1.72), turn(0.0, -0.3, 0.0), |c| {
                    c.cuboid(Vec3::ZERO, v(1.05, 0.5, 0.08));
                    c.team().cuboid(v(0.0, 0.0, 0.05), v(0.8, 0.3, 0.04));
                });
            }
            c.set(Vec3::ZERO, turn(PI / 8.0, 0.0, 0.0), |c| {
                cast(c, 0.72);
                c.slab(-0.17, 0.17, &[(1.5, 2.6), (2.2, 2.6), (2.02, 3.0), (1.98, 3.75), (2.05, 4.0), (1.5, 4.0)]);
            });
        });
    }
    c.matte(gla::sack());
    for k in 0..14u32 {
        let a = k as f32 * TAU / 14.0;
        c.matte(gla::sack() * (0.78 + 0.32 * scatter(700 + k)));
        c.lump(v(a.sin() * 1.55, 4.1, a.cos() * 1.55), turn(a, 0.0, 0.0), v(0.6, 0.23, 0.32), 8);
    }
    lookout(c, v(0.0, 4.0, 0.0));
    done(finish())
}

/// The breeder reactor: two reactors under domes with a pool of spent rods between them and a
/// gantry over it, one great cooling tower behind.
pub(super) fn breeder_reactor(c: &mut Clay) -> Finish {
    use apa::*;
    pad(c, 4.9, 0.6);
    cooling(c, v(-2.15, G, -2.2), 2.45, 7.2, bone() * 0.8, hazard());
    for (at, k) in [(v(2.55, G, -2.45), 0), (v(2.55, G, 1.75), 1)] {
        clad(c).turned(at, Vec3::Y, &[(0.0, 1.9), (0.3, 1.9), (0.32, 1.75), (2.2, 1.7)], 22);
        c.glow().turned(at + Vec3::Y * 1.35, Vec3::Y, &[(0.0, 1.78), (0.24, 1.77)], 22);
        c.paint(deep());
        for j in 0..9 {
            c.set(at, turn(j as f32 * TAU / 9.0, 0.0, 0.0), |c| {
                c.tapered(0.0, [-0.16, 0.16, 1.55, 2.1], 2.2, [-0.16, 0.16, 1.55, 1.9]);
            });
        }
        c.paint(hazard());
        hoop(c, at + Vec3::Y * 2.12, Vec3::Y, 1.96, 0.28);
        dome(c, at + Vec3::Y * 2.2, 1.66, steel());
        c.team().turned(at + Vec3::Y * 3.75, Vec3::Y, &[(0.0, 1.0), (0.12, 0.85), (0.14, 0.0)], 18);
        c.matte(black_());
        c.set(at + v(0.0, 3.9, 0.0), Quat::from_rotation_y(0.4 + k as f32), |c| trefoil(c, 0.6));
    }
    // Steam pipes from both to the tower.
    c.metal(rgb(0.36, 0.37, 0.35));
    c.wire(&[v(1.0, 1.2, -2.6), v(0.0, 1.2, -2.5)], 0.26, 10);
    c.wire(&[v(1.0, 1.1, 1.2), v(-0.1, 1.1, 1.2), v(-0.1, 1.1, -1.4), v(-0.7, 1.1, -1.7)], 0.22, 10);
    c.wire(&[v(2.55, 1.0, -0.8), v(2.55, 1.0, 0.2)], 0.2, 9);
    // The pool, its rods standing in light.
    let pool = [-4.3, -0.5, 1.0, 4.1];
    let basin = oct(pool, 0.4);
    c.paint(deep()).plan(G, 0.55, 0.0, &basin);
    c.paint(steel());
    rim(c, &basin, G, 0.62, 0.3);
    c.glow().plan(0.55, 0.62, 0.0, &oct(grown(pool, -0.3), 0.3));
    c.paint(bone() * 0.7);
    for k in 0..12 {
        let (x, z) = (-3.65 + (k % 4) as f32 * 0.82, 1.75 + (k / 4) as f32 * 0.8);
        c.turned(v(x, 0.5, z), Vec3::Y, &[(0.0, 0.17), (0.5, 0.17), (0.58, 0.08)], 8);
    }
    // The gantry on its rails, a rod on the hook.
    for x in [-4.45, -0.35] {
        c.paint(deep()).cuboid(v(x, G + 0.05, 2.55), v(0.2, 0.1, 3.6));
        c.paint(hazard());
        for z in [2.0, 3.0] {
            c.rod(v(x, 0.4, z), v(x, 2.75, 2.5 + (z - 2.5) * 0.4), 0.09, 6);
        }
        c.cuboid(v(x, 0.5, 2.5), v(0.26, 0.26, 1.4));
    }
    c.cuboid(v(-2.4, 2.85, 2.5), v(4.5, 0.3, 0.55));
    c.paint(red()).cuboid(v(-1.75, 3.1, 2.5), v(0.8, 0.35, 0.8));
    gunmetal(c).rod(v(-1.75, 1.6, 2.5), v(-1.75, 2.8, 2.5), 0.03, 5);
    c.glow().turned(v(-1.75, 0.95, 2.5), Vec3::Y, &[(0.0, 0.1), (0.6, 0.1), (0.68, 0.05)], 8);
    stack(c, v(4.35, G, -0.35), 0.26, 6.2, steel(), hazard());
    rail(c, &[v(-4.6, G, 4.6), v(4.6, G, 4.6)], 0.8);
    c.set(v(2.6, 0.0, 0.0), FLAT, |c| stripes(c, -1.6, 1.6, 4.1, 0.3, hazard()));
    done(finish())
}

/// The toxin tank: the Scorpion with a sprayer slung under its gun, bottles on the turret and a
/// tank of the stuff across its deck.
pub(super) fn toxin_tank(c: &mut Clay) -> Finish {
    use gla::*;
    let fin = super::tanks::scorpion(c);
    let ring = v(0.0, 1.52, -0.1);
    let at = v(0.0, 1.95, ring.z);
    // Still laid with the gun: the sprayer beneath it, its hose looped back.
    c.paint(toxin());
    c.turned(at + Vec3::Z * 2.55, Vec3::Z, &[(0.0, 0.17), (0.05, 0.21), (0.6, 0.21), (0.65, 0.17)], 14);
    c.metal(rgb(0.30, 0.22, 0.15));
    let jet = at + v(0.0, -0.3, 1.0);
    c.turned(jet, Vec3::Z, &[(0.0, 0.12), (1.5, 0.1), (1.55, 0.14), (2.05, 0.24), (2.05, 0.19), (1.6, 0.08)], 12);
    c.paint(toxin()).turned(jet + Vec3::Z * 1.75, Vec3::Z, &[(0.0, 0.13), (0.02, 0.0)], 10);
    c.metal(rust());
    for z in [0.5, 1.2] {
        c.cuboid(jet + v(0.0, 0.17, z), v(0.1, 0.24, 0.12));
    }
    c.matte(rgb(0.1, 0.1, 0.09));
    c.wire(&[at + v(0.2, 0.15, 1.1), at + v(0.36, -0.1, 1.6), at + v(0.1, -0.3, 1.9)], 0.055, 6);
    c.moving(Motion::Turret(ring));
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
    // The big one across the engine deck, streaked where it leaks.
    c.paint(toxin() * 0.7);
    let tank = [(0.0, 0.12), (0.1, 0.36), (0.25, 0.44), (1.75, 0.44), (1.9, 0.36), (2.0, 0.12)];
    c.turned(v(-1.0, 2.05, -2.65), Vec3::X, &tank, 16);
    c.paint(rust());
    for x in [-0.65, 0.5] {
        hoop(c, v(x, 2.05, -2.65), Vec3::X, 0.465, 0.12);
        c.cuboid(v(x + 0.06, 1.6, -2.65), v(0.14, 0.4, 0.75));
    }
    c.glow().turned(v(0.0, 2.44, -2.65), Vec3::Y, &[(0.0, 0.14), (0.08, 0.14), (0.12, 0.06)], 10);
    fin
}

/// The blast trap: shells stood on end in a steel cradle round a red drum, wired to a clock.
pub(super) fn blast_trap(c: &mut Clay) -> Finish {
    use gla::*;
    c.speck = 0.2;
    c.bevel = 0.025;
    c.matte(rgb(0.36, 0.28, 0.18)).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 1.0), (0.08, 0.94), (0.1, 0.0)], 14);
    c.paint(primer() * 1.2);
    drum(c, v(0.0, 0.06, 0.0), Vec3::Y, 1.15, 0.36);
    c.paint(hazard()).turned(v(0.0, 0.55, 0.0), Vec3::Y, &[(0.0, 0.375), (0.2, 0.375)], 14);
    for k in 0..8 {
        let a = (k as f32 + 0.5) * TAU / 8.0;
        let at = v(a.sin() * 0.62, 0.06, a.cos() * 0.62);
        c.paint([green(), tan(), green() * 0.8, blue()][k % 4]);
        let shell = [(0.0, 0.13), (0.06, 0.155), (0.62, 0.155), (0.88, 0.1), (0.9, 0.0)];
        c.turned(at, Vec3::Y, &shell, 10);
        c.metal(brass_()).turned(at + Vec3::Y * 0.12, Vec3::Y, &[(0.0, 0.162), (0.06, 0.162)], 10);
        c.paint(rgb(0.6, 0.12, 0.08));
        c.turned(at + Vec3::Y * 0.84, Vec3::Y, &[(0.0, 0.085), (0.1, 0.05), (0.14, 0.0)], 8);
    }
    // The cradle: two hoops on four uprights, a cloth in the owner's colour tied to one side.
    c.metal(rgb(0.24, 0.17, 0.12));
    hoop(c, v(0.0, 0.26, 0.0), Vec3::Y, 0.84, 0.07);
    c.team();
    hoop(c, v(0.0, 0.58, 0.0), Vec3::Y, 0.85, 0.12);
    c.metal(rgb(0.24, 0.17, 0.12));
    for k in 0..4 {
        let a = k as f32 * PI / 2.0;
        let foot = v(a.sin() * 0.86, 0.05, a.cos() * 0.86);
        c.rod(foot, foot + Vec3::Y * 0.8, 0.035, 6);
        c.rod(foot + Vec3::Y * 0.78, v(a.sin() * 0.36, 1.2, a.cos() * 0.36), 0.03, 6);
    }
    // The clock on top, sticks bundled beside it, a lamp that burns while it is armed.
    c.matte(rgb(0.10, 0.10, 0.11));
    c.set(v(0.0, 1.32, 0.12), turn(0.0, -0.5, 0.0), |c| {
        c.cuboid(Vec3::ZERO, v(0.42, 0.24, 0.12));
        c.glow().cuboid(v(0.0, 0.0, 0.065), v(0.32, 0.13, 0.02));
    });
    c.matte(rgb(0.62, 0.13, 0.08));
    for k in 0..5 {
        c.rod(v(-0.2 + k as f32 * 0.1, 1.27, -0.2), v(-0.2 + k as f32 * 0.1, 1.27, 0.0), 0.045, 7);
    }
    c.matte(rgb(0.08, 0.08, 0.08));
    for k in 0..4u32 {
        let a = k as f32 * PI / 2.0 + PI / 8.0;
        c.wire(
            &[v(0.0, 1.3, 0.0), v(a.sin() * 0.4, 1.42, a.cos() * 0.4), v(a.sin() * 0.62, 0.98, a.cos() * 0.62)],
            0.022,
            5,
        );
    }
    c.paint(rust()).rod(v(0.28, 1.15, -0.1), v(0.28, 1.62, -0.1), 0.03, 6);
    c.glow().turned(v(0.28, 1.6, -0.1), Vec3::Y, &[(0.0, 0.06), (0.06, 0.08), (0.14, 0.04), (0.16, 0.0)], 9);
    done(finish())
}

fn brass_() -> Vec3 {
    rgb(0.62, 0.44, 0.16)
}
