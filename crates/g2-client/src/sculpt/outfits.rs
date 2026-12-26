//! What is added in the field (`Refit` and `Drone` in `abilities.toml`): the drones that follow an
//! EU vehicle, and the heavy tank, the transport and the bomb truck as they are fitted out.

use super::aircraft::{apa_transport, hull, slung};
use super::apa_buildings::horns;
use super::apa_vehicles::heavy_tank;
use super::gla_vehicles::bomb_truck;
use super::kit::*;
use super::own::{colossus, toxin};
use super::support::SPIN;
use super::tanks::{grille, hatch, turn, v};
use super::yard::*;
use super::*;

/// A fan in a round shroud of radius `r` at `at`, `h` tall, turning either way.
fn fan(c: &mut Clay, at: Vec3, r: f32, h: f32, shell: Vec3, lip: Vec3, dir: f32) {
    c.paint(shell).turned(
        at - Vec3::Y * h * 0.5,
        Vec3::Y,
        &[(0.0, r * 0.84), (0.0, r * 0.95), (h * 0.5, r), (h, r * 0.96), (h, r * 0.86), (0.0, r * 0.84)],
        20,
    );
    c.paint(lip);
    hoop(c, at + Vec3::Y * h * 0.36, Vec3::Y, r * 1.02, h * 0.2);
    gunmetal(c);
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0;
        c.rod(at - Vec3::Y * h * 0.2, at + v(a.sin() * r * 0.88, -h * 0.2, a.cos() * r * 0.88), 0.028, 5);
    }
    c.turned(at - Vec3::Y * h * 0.35, Vec3::Y, &[(0.0, r * 0.12), (h * 0.55, r * 0.17), (h * 0.8, 0.0)], 8);
    c.moving(Motion::Spin { pivot: at, rate: SPIN * dir });
    for k in 0..4 {
        c.set(at + Vec3::Y * 0.02, turn(k as f32 * TAU / 4.0, 0.0, 0.0), |c| {
            c.metal(rgb(0.10, 0.10, 0.11)).cuboid(v(0.0, 0.0, r * 0.47), v(r * 0.2, 0.02, r * 0.68));
        });
    }
    c.moving(Motion::Still);
}

/// The battle drone: a stub of a hull slung between four fans, a gun under its chin and an arm
/// with a torch for its vehicle.
pub(super) fn battle_drone(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.2;
    c.bevel = 0.04;
    c.paint(pale());
    hull(
        c,
        &[(1.25, 0.16, 0.78, 1.0), (0.8, 0.42, 0.66, 1.26), (-0.7, 0.42, 0.66, 1.3), (-1.25, 0.24, 0.85, 1.15)],
        0.5,
    );
    grille(c, v(0.0, 1.29, -0.35), 0.4, 0.5, 4, slate());
    c.team().cuboid(v(0.0, 1.27, 0.35), v(0.42, 0.05, 0.42));
    for (x, z, dir) in [(1.05, 0.85, 1.0), (-1.05, 0.85, -1.0), (1.05, -0.95, -1.0), (-1.05, -0.95, 1.0f32)] {
        let s = f32::signum(x);
        c.paint(grey()).loft(
            &[
                v(s * 0.3, 0.86, z * 0.3),
                v(s * 0.3, 0.86, z * 0.62),
                v(s * 0.3, 1.1, z * 0.62),
                v(s * 0.3, 1.1, z * 0.3),
            ],
            &[
                v(s * 0.62, 0.95, z * 0.6),
                v(s * 0.6, 0.95, z * 0.82),
                v(s * 0.6, 1.08, z * 0.82),
                v(s * 0.62, 1.08, z * 0.6),
            ],
        );
        fan(c, v(x, 1.02, z), 0.6, 0.3, slate(), orange(), dir);
    }
    // The gun, its belt box behind it, a lens beside it.
    c.paint(dark()).cuboid(v(0.0, 0.52, 0.35), v(0.3, 0.26, 0.75));
    gunmetal(c);
    c.muzzle(v(0.0, 0.5, 1.5));
    for x in [-0.07, 0.07] {
        c.rod(v(x, 0.5, 0.7), v(x, 0.5, 1.5), 0.04, 7);
    }
    c.paint(orange()).turned(v(0.0, 0.5, 1.3), Vec3::Z, &[(0.0, 0.13), (0.1, 0.13)], 10);
    glass(c).lump(v(0.0, 0.92, 1.22), FLAT, v(0.24, 0.2, 0.16), 10);
    // The arm, folded back under the tail.
    gunmetal(c).wire(&[v(0.0, 0.68, -0.4), v(0.0, 0.32, -0.75), v(0.0, 0.42, -1.45)], 0.055, 6);
    c.glow().turned(v(0.0, 0.42, -1.45), v(0.0, -0.1, -1.0), &[(0.0, 0.07), (0.14, 0.02)], 7);
    Finish { dusty: 0.08, grain: 0.8, ..finish() }
}

/// The scout drone: one great fan with a ring for a body, lenses all round it and an aerial that
/// sweeps above.
pub(super) fn scout_drone(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.2;
    c.bevel = 0.03;
    let at = v(0.0, 0.9, 0.0);
    fan(c, at, 1.2, 0.42, pale(), slate(), 1.0);
    c.paint(orange());
    hoop(c, at - Vec3::Y * 0.2, Vec3::Y, 1.21, 0.07);
    for k in 0..4 {
        c.set(at, turn((k as f32 + 0.5) * TAU / 4.0, 0.0, 0.0), |c| {
            c.paint(dark()).cuboid(v(0.0, 0.0, 1.28), v(0.44, 0.34, 0.3));
            glass(c).lump(v(0.0, 0.0, 1.46), FLAT, v(0.26, 0.22, 0.14), 10);
            // Feet with springs in them.
            gunmetal(c).rod(v(0.0, -0.15, 1.15), v(0.0, -0.72, 1.45), 0.035, 6);
            c.paint(slate()).turned(v(0.0, -0.76, 1.46), Vec3::Y, &[(0.0, 0.1), (0.05, 0.08)], 8);
        });
    }
    c.team();
    for s in [-1.0f32, 1.0] {
        c.set(at + v(s * 1.18, 0.02, 0.0), turn(s * PI / 2.0, 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.62, 0.2, 0.1)));
    }
    // The bridge across the fan and the aerial on it.
    c.paint(grey()).cuboid(at + v(0.0, 0.3, 0.0), v(0.26, 0.09, 2.2));
    c.paint(slate()).turned(at + v(0.0, 0.34, 0.0), Vec3::Y, &[(0.0, 0.24), (0.14, 0.2), (0.36, 0.09)], 12);
    let mast = at + v(0.0, 0.84, 0.0);
    c.spinning(v(0.0, 0.0, 0.0), 1.6);
    gunmetal(c).rod(mast - Vec3::Y * 0.18, mast, 0.05, 6);
    c.paint(pale());
    c.set(mast + Vec3::Y * 0.1, turn(0.0, -0.18, 0.0), |c| {
        c.sheet((6, 2), 0.05, |u, w| {
            let a = (u - 0.5) * 1.7;
            v(a.sin() * 0.8, (w - 0.5) * 0.42, a.cos() * 0.8 - 0.75)
        })
    });
    c.moving(Motion::Still);
    c.glow().lump(at + v(0.0, 0.36, -0.95), FLAT, v(0.12, 0.1, 0.12), 8);
    Finish { dusty: 0.06, grain: 0.8, ..finish() }
}

/// The hellfire drone: a wedge between two fans tilted at the ends of a stub wing, a missile
/// under either side.
pub(super) fn hellfire_drone(c: &mut Clay) -> Finish {
    use eu::*;
    c.speck = 0.2;
    c.bevel = 0.04;
    c.paint(slate());
    hull(c, &[(1.55, 0.1, 0.85, 0.98), (0.7, 0.4, 0.74, 1.24), (-0.8, 0.46, 0.74, 1.3), (-1.4, 0.3, 0.85, 1.2)], 0.5);
    c.paint(orange()).slab(-0.045, 0.045, &[(-0.75, 1.2), (-1.5, 1.2), (-1.75, 1.85), (-1.35, 1.85)]);
    grille(c, v(0.0, 1.29, -0.55), 0.42, 0.4, 4, dark());
    c.team().cuboid(v(0.0, 1.27, 0.1), v(0.46, 0.05, 0.5));
    c.both(|c| {
        c.paint(grey()).cuboid(v(0.72, 1.05, -0.15), v(0.8, 0.13, 0.5));
        gunmetal(c).cuboid(v(0.58, 0.88, 0.0), v(0.07, 0.24, 0.5));
        slung(c, v(0.58, 0.7, -0.75), 1.7, 0.11, orange());
        c.tube(v(0.58, 0.7, 0.95));
        c.bevel = 0.04;
    });
    fan(c, v(1.42, 1.08, -0.15), 0.62, 0.34, pale(), orange(), 1.0);
    fan(c, v(-1.42, 1.08, -0.15), 0.62, 0.34, pale(), orange(), -1.0);
    c.paint(dark()).lump(v(0.0, 0.74, 1.0), FLAT, v(0.34, 0.3, 0.4), 12);
    glass(c).turned(v(0.0, 0.72, 1.14), v(0.0, -0.15, 1.0), &[(0.0, 0.1), (0.08, 0.09), (0.1, 0.0)], 10);
    Finish { dusty: 0.08, grain: 0.8, ..finish() }
}

/// Where the heavy tank's turret turns, and the roof of it.
const RING: Vec3 = Vec3::new(0.0, 1.95, -0.4);
const ROOF: f32 = 3.3;

/// Two gatling guns either side of a drum, on a mount of their own at `at` on that roof.
fn roof_gatling(c: &mut Clay, at: Vec3) {
    use apa::*;
    c.moving(Motion::Turret(RING));
    c.bevel = 0.05;
    c.paint(deep()).turned(at, Vec3::Y, &[(0.0, 0.72), (0.18, 0.68), (0.22, 0.45), (0.5, 0.4)], 20);
    c.paint(steel()).cuboid(at + v(0.0, 0.78, -0.1), v(0.95, 0.62, 1.1));
    c.team().cuboid(at + v(0.0, 1.11, -0.1), v(0.5, 0.05, 0.7));
    c.paint(red());
    drum(c, at + v(-0.55, 0.85, -0.95), Vec3::X, 1.1, 0.42);
    c.both(|c| {
        let gun = at + v(0.68, 0.8, 0.0);
        c.paint(deep()).cuboid(gun, v(0.44, 0.5, 0.95));
        c.metal(rgb(0.24, 0.24, 0.25));
        let axle = at + v(0.0, 0.8, 0.5);
        c.rotary(gun, Some((RING, axle)), |c| {
            for k in 0..6 {
                let a = k as f32 * TAU / 6.0;
                let o = v(a.cos(), a.sin(), 0.0) * 0.14;
                c.rod(gun + o + Vec3::Z * 0.4, gun + o + Vec3::Z * 2.3, 0.045, 6);
            }
        });
        c.mouth(gun + Vec3::Z * 2.3, Arm::Top, Mount::Middle);
        c.paint(red());
        for z in [1.1, 2.0] {
            c.turned(gun + Vec3::Z * z, Vec3::Z, &[(0.0, 0.22), (0.11, 0.22)], 14);
        }
        gunmetal(c).wire(&[at + v(0.45, 1.1, -0.9), at + v(0.72, 1.3, -0.6), at + v(0.7, 1.05, -0.2)], 0.09, 6);
    });
    c.moving(Motion::Still);
}

/// The heavy tank with gatling guns on its turret.
pub(super) fn heavy_gatling(c: &mut Clay) -> Finish {
    let fin = heavy_tank(c);
    roof_gatling(c, v(0.0, ROOF, RING.z - 0.55));
    fin
}

/// The colossus with them, before its tower.
pub(super) fn colossus_gatling(c: &mut Clay) -> Finish {
    let fin = colossus(c);
    roof_gatling(c, v(0.0, ROOF, RING.z + 0.45));
    fin
}

/// The heavy tank with a tower of loudspeakers over its turret's stern.
pub(super) fn heavy_speaker(c: &mut Clay) -> Finish {
    use apa::*;
    let fin = heavy_tank(c);
    c.moving(Motion::Turret(RING));
    c.bevel = 0.04;
    let foot = v(0.0, ROOF, RING.z - 0.85);
    c.paint(deep()).turned(foot, Vec3::Y, &[(0.0, 0.66), (0.16, 0.6), (0.2, 0.34), (0.9, 0.28)], 18);
    c.paint(red());
    hoop(c, foot + Vec3::Y * 0.5, Vec3::Y, 0.42, 0.14);
    horns(c, foot + Vec3::Y * 1.2, 0.66);
    c.paint(steel()).turned(foot + Vec3::Y * 1.5, Vec3::Y, &[(0.0, 0.3), (0.12, 0.4), (0.2, 0.38), (0.32, 0.1)], 14);
    c.glow().turned(foot + Vec3::Y * 1.8, Vec3::Y, &[(0.0, 0.1), (0.1, 0.13), (0.22, 0.0)], 10);
    c.moving(Motion::Still);
    fin
}

/// The heavy tank with a casemate on its turret, a slit in each side and rifles out of them.
pub(super) fn heavy_bunker(c: &mut Clay) -> Finish {
    use apa::*;
    let fin = heavy_tank(c);
    c.moving(Motion::Turret(RING));
    c.bevel = 0.07;
    let (y, z) = (ROOF - 0.05, RING.z - 0.45);
    c.paint(steel());
    c.tapered(y, [-1.2, 1.2, z - 1.25, z + 1.25], y + 1.05, [-0.95, 0.95, z - 1.0, z + 1.0]);
    c.paint(deep()).cuboid(v(0.0, y + 1.1, z), v(2.2, 0.16, 2.3));
    c.team().cuboid(v(0.0, y + 1.21, z - 0.35), v(1.1, 0.05, 0.9));
    hatch(c, v(0.0, y + 1.18, z + 0.6), 0.3, steel());
    for k in 0..4 {
        c.set(v(0.0, y + 0.72, z), turn(k as f32 * PI / 2.0, 0.0, 0.0), |c| {
            c.matte(rgb(0.03, 0.03, 0.03)).cuboid(v(0.0, 0.0, 1.08), v(1.35, 0.17, 0.14));
            c.paint(red()).cuboid(v(0.0, -0.36, 1.17), v(1.5, 0.12, 0.08));
            for x in [-0.4, 0.4] {
                gunmetal(c).rod(v(x, 0.0, 1.0), v(x, 0.0, 1.7), 0.045, 6);
            }
        });
    }
    c.moving(Motion::Still);
    fin
}

/// The transport with a gatling gun in a cheek on either side, fed from drums on the roof.
pub(super) fn transport_gatling(c: &mut Clay) -> Finish {
    use apa::*;
    let fin = apa_transport(c);
    // These do the shooting, not the gun under the chin.
    c.muzzles.clear();
    c.bevel = 0.05;
    c.both(|c| {
        let at = v(2.3, 1.55, 2.7);
        c.paint(deep()).cuboid(at + v(-0.45, 0.0, -0.3), v(0.75, 0.42, 0.7));
        c.paint(red()).turned(at - Vec3::Z * 1.1, Vec3::Z, &[(0.0, 0.2), (0.12, 0.4), (1.2, 0.4), (1.35, 0.3)], 16);
        c.metal(rgb(0.24, 0.24, 0.25));
        c.rotary(at, None, |c| {
            for k in 0..6 {
                let a = k as f32 * TAU / 6.0;
                let o = v(a.cos(), a.sin(), 0.0) * 0.17;
                c.rod(at + o + Vec3::Z * 0.2, at + o + Vec3::Z * 2.2, 0.055, 6);
            }
        });
        c.muzzle(at + Vec3::Z * 2.2);
        c.paint(deep());
        for z in [0.95, 1.95] {
            c.turned(at + Vec3::Z * z, Vec3::Z, &[(0.0, 0.26), (0.12, 0.26)], 14);
        }
        // The chute over the shoulder to the drum.
        gunmetal(c).wire(
            &[at + v(0.0, 0.38, -0.5), v(2.0, 3.0, 2.4), v(1.4, 3.75, 2.75), v(0.75, 3.95, 2.85)],
            0.13,
            6,
        );
    });
    c.paint(red());
    drum(c, v(-0.72, 4.0, 2.85), Vec3::X, 1.44, 0.46);
    c.paint(deep()).cuboid(v(0.0, 3.62, 2.85), v(1.3, 0.2, 0.8));
    fin
}

/// The transport with a tower of loudspeakers at either end of its roof.
pub(super) fn transport_speaker(c: &mut Clay) -> Finish {
    use apa::*;
    let fin = apa_transport(c);
    c.bevel = 0.04;
    for (z, r) in [(-3.15, 0.62), (2.95, 0.5)] {
        let foot = v(0.0, 3.5, z);
        c.paint(deep()).turned(foot, Vec3::Y, &[(0.0, 0.62), (0.16, 0.56), (0.2, 0.32), (0.85, 0.26)], 16);
        c.paint(red());
        hoop(c, foot + Vec3::Y * 0.45, Vec3::Y, 0.4, 0.14);
        horns(c, foot + Vec3::Y * 1.15, r);
        c.paint(steel()).turned(
            foot + Vec3::Y * 1.42,
            Vec3::Y,
            &[(0.0, 0.26), (0.1, 0.36), (0.18, 0.34), (0.3, 0.1)],
            14,
        );
        c.glow().turned(foot + Vec3::Y * 1.7, Vec3::Y, &[(0.0, 0.09), (0.1, 0.12), (0.2, 0.0)], 10);
    }
    c.both(|c| {
        c.team().cuboid(v(1.62, 2.75, -0.9), v(0.05, 0.6, 2.6));
        c.paint(red()).cuboid(v(1.61, 2.38, -0.9), v(0.05, 0.12, 2.7));
    });
    fin
}

/// The transport as a flying bunker: plate bolted round its hold with slits to fire from, and a
/// casemate on the roof.
pub(super) fn transport_bunker(c: &mut Clay) -> Finish {
    use apa::*;
    let fin = apa_transport(c);
    c.bevel = 0.06;
    c.both(|c| {
        // Shields down the flank, a slit in each.
        for z in [2.3, 0.75, -0.8, -2.35] {
            c.paint(deep()).slab(1.6, 1.86, &[(z - 0.7, 1.35), (z + 0.7, 1.35), (z + 0.62, 2.95), (z - 0.62, 2.95)]);
            c.matte(rgb(0.03, 0.03, 0.03)).cuboid(v(1.87, 2.42, z), v(0.04, 0.17, 0.85));
            c.paint(red()).cuboid(v(1.88, 2.62, z), v(0.05, 0.1, 1.0));
            gunmetal(c).rod(v(1.8, 2.42, z + 0.1), v(2.4, 2.4, z + 0.1), 0.045, 6);
        }
    });
    for (z, w) in [(2.75, 1.5), (-3.1, 1.6)] {
        c.paint(steel());
        c.tapered(3.45, [-w / 2.0, w / 2.0, z - 0.8, z + 0.8], 4.3, [-w * 0.4, w * 0.4, z - 0.6, z + 0.6]);
        c.paint(deep()).cuboid(v(0.0, 4.33, z), v(w * 0.92, 0.12, 1.4));
        c.team().cuboid(v(0.0, 4.41, z), v(w * 0.5, 0.05, 0.7));
        for s in [-1.0f32, 1.0] {
            c.matte(rgb(0.03, 0.03, 0.03)).cuboid(v(0.0, 4.02, z + s * 0.68), v(w * 0.6, 0.14, 0.1));
            gunmetal(c).rod(v(0.0, 4.02, z + s * 0.6), v(0.0, 4.02, z + s * 1.2), 0.045, 6);
        }
    }
    fin
}

/// The bomb truck under high explosive: two bombs meant for aircraft lashed on over the drums.
pub(super) fn bomb_truck_he(c: &mut Clay) -> Finish {
    use gla::*;
    let fin = bomb_truck(c);
    c.bevel = 0.03;
    for (x, z, t) in [(-0.55, -2.95, green()), (0.55, -2.75, tan())] {
        let at = v(x, 3.22, z);
        let shell = [(0.0, 0.2), (0.35, 0.4), (0.7, 0.45), (2.3, 0.45), (2.9, 0.3), (3.2, 0.08), (3.22, 0.0)];
        c.paint(t).turned(at, Vec3::Z, &shell, 16);
        c.paint(rgb(0.62, 0.08, 0.05)).turned(at + Vec3::Z * 2.0, Vec3::Z, &[(0.0, 0.462), (0.22, 0.462)], 16);
        c.paint(t * 0.7);
        for k in 0..4 {
            c.set(at, Quat::from_rotation_z(PI / 4.0 + k as f32 * PI / 2.0), |c| {
                c.slab(-0.025, 0.025, &[(-0.35, 0.15), (0.4, 0.35), (0.15, 0.62), (-0.35, 0.62)]);
            });
        }
    }
    c.matte(rgb(0.36, 0.28, 0.18));
    for z in [-2.0, -0.7] {
        c.wire(&[v(-1.2, 2.3, z), v(-0.95, 3.5, z), v(0.0, 3.62, z), v(0.95, 3.5, z), v(1.2, 2.3, z)], 0.045, 5);
    }
    fin
}

/// The bomb truck under anthrax: a tank of it between glowing bottles.
pub(super) fn bomb_truck_bio(c: &mut Clay) -> Finish {
    use gla::*;
    let fin = bomb_truck(c);
    c.bevel = 0.03;
    let at = v(0.0, 3.2, -3.0);
    let tank = [(0.0, 0.1), (0.12, 0.42), (0.3, 0.52), (2.7, 0.52), (2.9, 0.42), (3.02, 0.1)];
    c.paint(toxin() * 0.75).turned(at, Vec3::Z, &tank, 18);
    c.paint(rust());
    for z in [0.55, 1.45, 2.35] {
        hoop(c, at + Vec3::Z * z, Vec3::Z, 0.55, 0.12);
    }
    c.glow();
    for z in [0.95, 1.95] {
        c.turned(at + v(0.0, 0.48, z), Vec3::Y, &[(0.0, 0.17), (0.1, 0.17), (0.16, 0.07)], 10);
    }
    c.both(|c| {
        for k in 0..3 {
            let foot = v(0.92, 2.42, -2.6 + k as f32 * 0.95);
            c.paint(toxin()).turned(foot, Vec3::Y, &[(0.0, 0.14), (0.08, 0.25), (0.75, 0.25), (0.92, 0.1)], 12);
            c.paint(rgb(0.6, 0.12, 0.06)).turned(foot + Vec3::Y * 0.92, Vec3::Y, &[(0.0, 0.1), (0.1, 0.07)], 8);
            c.matte(rgb(0.1, 0.1, 0.09)).wire(
                &[foot + Vec3::Y * 1.0, foot + v(-0.2, 1.25, 0.1), foot + v(-0.55, 1.12, 0.2)],
                0.045,
                5,
            );
        }
    });
    fin
}
