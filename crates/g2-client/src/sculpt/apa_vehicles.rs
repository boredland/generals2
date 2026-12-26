//! The APA's vehicles: heavy green-grey steel, cast curves, bolted bricks, red.

use super::kit::apa::*;
use super::kit::*;
use super::tanks::{grille, hatch, headlight, rope, smoke, turn, v};
use super::*;
use crate::models::{Gear, Rig};

/// The constructor: a six-wheeled crane truck, its lattice boom laid forward over the cab.
pub(super) fn crane(c: &mut Clay) -> Finish {
    for z in [2.0, -0.95, -2.1] {
        axle(c, 1.3, z, 0.52, 0.42, red());
    }
    c.bevel = 0.05;
    c.paint(deep());
    c.cuboid(v(0.0, 0.85, -0.2), v(1.3, 0.34, 5.9));
    c.paint(steel());
    c.cuboid(v(0.0, 1.17, -1.15), v(2.5, 0.22, 3.9));
    // The cab sits low on the left of the nose, the boom's rest beside it.
    c.within(Affine3A::from_translation(v(-0.45, 0.0, 0.0)), |c| {
        cab(c, 1.45, 1.2, 2.95, 0.85, 2.05, 0.3, steel(), deep())
    });
    c.paint(deep());
    c.cuboid(v(0.8, 1.15, 2.1), v(0.9, 0.6, 1.5));
    c.team();
    c.cuboid(v(-0.45, 2.07, 1.8), v(1.1, 0.06, 0.8));
    c.both(|c| {
        // Outriggers folded against the frame.
        c.paint(red());
        c.cuboid(v(1.32, 1.12, 0.45), v(0.25, 0.4, 0.5));
        gunmetal(c).rod(v(1.4, 1.0, 0.45), v(1.4, 0.45, 0.45), 0.07, 8);
        c.turned(v(1.4, 0.36, 0.45), Vec3::Y, &[(0.0, 0.22), (0.1, 0.18)], 10);
    });
    // The machinery house on its turntable, counterweight behind.
    c.paint(deep());
    c.turned(v(0.0, 1.27, -1.45), Vec3::Y, &[(0.0, 0.95), (0.16, 0.92)], 20);
    c.paint(red());
    c.tapered(1.43, [-0.95, 0.35, -2.55, -0.7], 2.35, [-0.88, 0.28, -2.5, -0.85]);
    c.paint(steel());
    c.slab(-0.95, 0.95, &[(-3.05, 1.45), (-2.55, 1.45), (-2.55, 2.2), (-2.95, 2.2)]);
    glass(c);
    c.set(v(-0.3, 2.0, -0.76), turn(0.0, -0.16, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.9, 0.5, 0.05)));
    grille(c, v(-0.3, 2.35, -1.9), 0.8, 0.7, 5, deep());
    // The boom: three chords and their lacing, a sheave head, the hook hanging before the nose.
    let (from, to) = (v(0.65, 1.95, -1.6), v(0.65, 2.75, 3.3));
    c.metal(rgb(0.52, 0.12, 0.08));
    let chord = [v(-0.24, 0.2, 0.0), v(0.24, 0.2, 0.0), v(0.0, -0.2, 0.0)];
    for o in chord {
        c.rod(from + o, to + o * 0.6, 0.055, 5);
    }
    for k in 0..7 {
        let at = |j: usize, k: usize| from.lerp(to, k as f32 / 7.0) + chord[j] * (1.0 - 0.4 * k as f32 / 7.0);
        c.rod(at(0, k), at(2, k + 1), 0.03, 4);
        c.rod(at(1, k), at(2, k + 1), 0.03, 4);
        c.rod(at(0, k), at(1, k + 1), 0.03, 4);
    }
    c.paint(deep());
    c.turned(to + v(-0.14, 0.0, 0.1), Vec3::X, &[(0.0, 0.24), (0.1, 0.2), (0.18, 0.2), (0.28, 0.24)], 14);
    gunmetal(c);
    c.rod(to + v(0.0, 0.0, 0.32), v(0.65, 1.75, 3.62), 0.025, 5);
    c.paint(red());
    c.cuboid(v(0.65, 1.62, 3.62), v(0.24, 0.32, 0.2));
    gunmetal(c).turned(v(0.6, 1.32, 3.62), Vec3::X, &[(0.0, 0.15), (0.1, 0.15)], 9);
    // Tie rods back to a mast.
    c.rod(v(0.65, 1.9, -1.7), v(0.65, 3.1, -1.9), 0.07, 6);
    c.rod(v(0.65, 3.1, -1.9), to + Vec3::Y * 0.15, 0.025, 4);
    c.rod(v(0.65, 3.1, -1.9), v(0.4, 2.2, -2.8), 0.025, 4);
    finish()
}

/// The collector: a snub-nosed truck with round wings and a barred red grille, a crane behind the
/// cab whose arm slides out over it, an open hopper for whatever was found.
pub(super) fn harvester(c: &mut Clay) -> Finish {
    let zs = [2.05, -1.05, -2.15];
    for z in zs {
        axle(c, 1.27, z, 0.5, 0.4, deep());
    }
    c.bevel = 0.045;
    c.paint(deep() * 0.8);
    c.both(|c| c.cuboid(v(0.5, 0.82, -0.1), v(0.2, 0.3, 5.9)));
    for z in [2.6, 1.0, -0.4, -2.8] {
        c.cuboid(v(0.0, 0.82, z), v(1.2, 0.2, 0.2));
    }
    // The bonnet, rounded over, its sides stepping out to the wings.
    let ring = |z: f32, y: f32, w: f32, h: f32| (v(0.0, y, z), Vec3::X * w, Vec3::Y * h);
    c.paint(steel());
    c.skin(
        &[
            ring(1.5, 1.32, 0.86, 0.6),
            ring(2.2, 1.27, 0.76, 0.53),
            ring(2.72, 1.2, 0.68, 0.46),
            ring(2.92, 1.18, 0.6, 0.4),
        ],
        18,
        3.2,
        |_, _| 1.0,
    );
    c.paint(red());
    bar(c, v(0.0, 1.16, 0.0), (2.84, 2.99), (1.02, 0.7), 0.2);
    c.matte(rgb(0.05, 0.05, 0.05));
    bar(c, v(0.0, 1.16, 0.0), (2.95, 3.005), (0.84, 0.54), 0.14);
    c.metal(rgb(0.42, 0.42, 0.41));
    for k in 0..7 {
        c.cuboid(v(-0.33 + k as f32 * 0.11, 1.16, 3.01), v(0.045, 0.52, 0.04));
    }
    c.both(|c| {
        // A wing rolled over the wheel, lamp and marker on it, louvres in the bonnet's side.
        c.paint(steel() * 1.08);
        let arch = [
            v(1.08, 0.66, 2.78),
            v(1.08, 0.98, 2.66),
            v(1.08, 1.19, 2.38),
            v(1.08, 1.25, 2.05),
            v(1.08, 1.19, 1.72),
            v(1.08, 0.92, 1.42),
            v(1.08, 0.8, 1.05),
        ];
        strap(c, &arch, Vec3::X, 0.52, 0.07);
        c.cuboid(v(0.78, 1.02, 2.1), v(0.08, 0.4, 1.1));
        c.paint(deep());
        c.set(v(1.05, 1.24, 2.62), turn(0.0, 0.0, 0.0), |c| {
            c.turned(v(0.0, 0.0, -0.24), Vec3::Z, &[(0.0, 0.06), (0.1, 0.15), (0.24, 0.165)], 14);
            headlight(c, Vec3::Z * 0.04, 0.15, deep());
        });
        c.metal(rgb(0.2, 0.2, 0.2));
        for k in 0..5 {
            c.set(v(0.765, 1.38, 1.75 + k as f32 * 0.14), turn(0.35, 0.0, 0.0), |c| {
                c.cuboid(Vec3::ZERO, v(0.03, 0.24, 0.05))
            });
        }
        // Tank, steps, a tool chest.
        c.paint(red());
        drum(c, v(1.02, 0.78, 0.05), Vec3::Z, 0.85, 0.27);
        c.paint(deep());
        for y in [0.52, 0.78] {
            c.cuboid(v(1.16, y, 1.12), v(0.34, 0.06, 0.44));
        }
        // Mudguards over the back pair.
        let back = [v(1.09, 0.72, -0.42), v(1.09, 1.08, -0.62), v(1.09, 1.12, -2.55), v(1.09, 0.72, -2.8)];
        strap(c, &back, Vec3::X, 0.42, 0.06);
    });
    // A bumper of channel steel, a bar above it, hooks, a winch.
    c.paint(deep());
    c.slab(-1.24, 1.24, &[(3.0, 0.62), (3.2, 0.66), (3.2, 0.9), (3.0, 0.94)]);
    c.paint(red());
    c.both(|c| c.cuboid(v(0.72, 0.78, 3.21), v(0.2, 0.2, 0.05)));
    gunmetal(c);
    c.both(|c| {
        c.wire(&[v(0.6, 0.9, 3.12), v(0.6, 1.36, 3.16), v(0.5, 1.5, 3.1), v(0.0, 1.5, 3.1)], 0.045, 6);
        c.wire(&[v(0.6, 1.16, 3.15), v(0.0, 1.16, 3.15)], 0.03, 5);
    });

    // The cab: high and narrow-shouldered, a split screen under a visor.
    c.paint(steel());
    c.tapered(0.84, [-1.04, 1.04, 0.72, 1.62], 1.72, [-1.06, 1.06, 0.7, 1.66]);
    c.loft(
        &[v(-1.06, 1.72, 0.7), v(1.06, 1.72, 0.7), v(1.06, 1.72, 1.66), v(-1.06, 1.72, 1.66)],
        &[v(-0.94, 2.44, 0.76), v(0.94, 2.44, 0.76), v(0.94, 2.44, 1.42), v(-0.94, 2.44, 1.42)],
    );
    c.loft(
        &[v(-0.94, 2.44, 0.76), v(0.94, 2.44, 0.76), v(0.94, 2.44, 1.42), v(-0.94, 2.44, 1.42)],
        &[v(-0.7, 2.58, 0.88), v(0.7, 2.58, 0.88), v(0.7, 2.58, 1.28), v(-0.7, 2.58, 1.28)],
    );
    let lean = (0.24f32 / 0.72).atan();
    c.set(v(0.0, 2.08, 1.545), Quat::from_rotation_x(-lean), |c| {
        for x in [-0.47, 0.47] {
            c.paint(deep()).cuboid(v(x, 0.0, 0.0), v(0.88, 0.6, 0.05));
            glass(c).cuboid(v(x, 0.0, 0.03), v(0.78, 0.5, 0.03));
        }
        gunmetal(c);
        for x in [-0.6, 0.3] {
            c.rod(v(x, -0.27, 0.06), v(x + 0.32, 0.1, 0.06), 0.014, 4);
        }
    });
    c.paint(deep());
    c.slab(-0.98, 0.98, &[(1.38, 2.4), (1.72, 2.3), (1.74, 2.36), (1.38, 2.47)]);
    c.both(|c| {
        c.set(v(1.02, 2.06, 1.1), turn(0.0, 0.0, (0.12f32 / 0.72).atan()), |c| {
            c.paint(deep()).cuboid(Vec3::ZERO, v(0.05, 0.56, 0.62));
            glass(c).cuboid(v(0.025, 0.0, 0.0), v(0.03, 0.46, 0.52));
        });
        c.paint(deep()).cuboid(v(1.065, 1.28, 1.12), v(0.02, 0.72, 0.03));
        gunmetal(c).cuboid(v(1.075, 1.55, 0.92), v(0.03, 0.05, 0.16));
        c.wire(&[v(1.02, 2.3, 1.5), v(1.34, 2.3, 1.68), v(1.34, 1.8, 1.68), v(1.08, 1.75, 1.6)], 0.018, 5);
        c.paint(deep()).cuboid(v(1.34, 2.06, 1.68), v(0.17, 0.32, 0.05));
        glass(c).cuboid(v(1.34, 2.06, 1.652), v(0.13, 0.27, 0.012));
        // Air horns.
        c.metal(rgb(0.6, 0.52, 0.3));
        c.turned(v(0.3, 2.68, 1.0), Vec3::Z, &[(0.0, 0.035), (0.3, 0.03), (0.42, 0.08), (0.42, 0.06)], 9);
    });
    glass(c).cuboid(v(0.0, 2.1, 0.72), v(1.0, 0.36, 0.05));
    c.team();
    c.plan(2.575, 2.63, 0.02, &[(-0.66, 0.92), (0.66, 0.92), (0.66, 1.24), (-0.66, 1.24)]);
    for x in [-0.6, 0.0, 0.6] {
        headlight(c, v(x, 2.54, 1.42), 0.065, deep());
    }
    // Exhaust behind the cab on one side; the arm on the other.
    c.metal(rgb(0.27, 0.18, 0.13));
    let pipe = [(0.0, 0.09), (0.4, 0.09), (0.42, 0.14), (1.2, 0.14), (1.22, 0.08), (1.85, 0.08), (1.85, 0.055)];
    c.turned(v(-0.92, 0.95, 0.5), Vec3::Y, &pipe, 10);
    c.metal(rgb(0.14, 0.13, 0.13));
    for y in [1.5, 1.72, 1.94] {
        c.turned(v(-0.92, y, 0.5), Vec3::Y, &[(0.0, 0.152), (0.08, 0.152)], 10);
    }
    use crate::haul::{CRANE, GRABS, JIB};
    let rig = Rig { top: CRANE - Vec3::Z * JIB, foot: Some(CRANE) };
    let gear = |c: &mut Clay, g: Gear| c.moving(Motion::Haul(g));
    c.paint(deep());
    let post = [(0.0, 0.24), (1.3, 0.2), (1.32, 0.25), (1.72, 0.25)];
    c.turned(v(CRANE.x, 0.95, CRANE.z), Vec3::Y, &post, 12);
    gear(c, Gear::Boom(rig));
    c.set(CRANE, FLAT, |c| {
        c.paint(red());
        c.turned(v(0.0, -0.28, 0.0), Vec3::Y, &[(0.0, 0.26), (0.12, 0.26), (0.14, 0.2), (0.3, 0.2)], 12);
        // The arm, a cheek either side of what slides in it, and a counterweight.
        c.both(|c| c.slab(0.1, 0.16, &[(-1.5, -0.12), (0.4, -0.18), (0.4, 0.2), (-1.5, 0.12)]));
        c.cuboid(v(0.0, 0.17, -0.5), v(0.3, 0.05, 1.8));
        c.cuboid(v(0.0, 0.02, 0.42), v(0.42, 0.4, 0.26));
    });
    gear(c, Gear::Slide(rig));
    c.paint(steel() * 1.3);
    c.cuboid(CRANE - Vec3::Z * (JIB + 0.08) / 2.0, v(0.17, 0.19, JIB + 0.08));
    gear(c, Gear::Line(rig));
    let speck = std::mem::replace(&mut c.speck, 0.0);
    c.matte(rgb(0.05, 0.05, 0.05)).rod(rig.top, rig.top - Vec3::Y * 0.3, 0.045, 6);
    // Four claws half closed under a red weight, and the crate they bring.
    gear(c, Gear::Hook(rig));
    c.matte(red()).turned(rig.top - Vec3::Y * 0.46, Vec3::Y, &[(0.0, 0.12), (0.05, 0.18), (0.18, 0.12)], 10);
    c.matte(rgb(0.12, 0.12, 0.12));
    for k in 0..4 {
        let a = k as f32 * TAU / 4.0 + 0.4;
        let at = |r: f32, y: f32| rig.top + v(a.sin() * r, y, a.cos() * r);
        let claw = [at(0.12, -0.42), at(0.46, -0.56), at(0.5, -0.8), at(0.36, -0.95)];
        strap(c, &claw, v(a.cos(), 0.0, -a.sin()), 0.13, 0.045);
    }
    c.speck = speck;
    gear(c, Gear::Held(rig));
    c.set(rig.top - Vec3::Y * 0.92, turn(0.2, 0.0, 0.0), |c| {
        let tint = rgb(0.46, 0.33, 0.2);
        c.matte(tint).cuboid(Vec3::ZERO, v(0.84, 0.66, 0.84));
        c.matte(tint * 0.65);
        for z in [-0.4, 0.4] {
            c.cuboid(v(0.0, 0.0, z), v(0.9, 0.7, 0.1));
        }
    });
    c.moving(Motion::Still);

    // The hopper: sides leaning out, bowed between their ribs, open to its floor.
    let (z0, z1) = (-3.05, 0.12);
    c.paint(deep() * 0.7);
    c.cuboid(v(0.0, 1.06, (z0 + z1) / 2.0), v(2.1, 0.14, z1 - z0));
    c.both(|c| {
        c.paint(steel());
        c.sheet((12, 4), 0.06, |u, t| {
            let bow = 0.05 * (u * 6.0 * PI).sin().abs() * (t * PI).sin();
            v(1.06 + 0.3 * t + bow, 1.08 + 0.98 * t, z0 + (z1 - z0) * u)
        });
        c.paint(deep());
        for k in 0..7 {
            let z = z0 + (z1 - z0) * k as f32 / 6.0;
            strap(c, &[v(1.1, 1.0, z), v(1.42, 2.08, z)], Vec3::Z, 0.13, 0.09);
        }
        c.cuboid(v(1.4, 2.1, (z0 + z1) / 2.0), v(0.17, 0.13, z1 - z0 + 0.2));
        gunmetal(c);
        for k in 0..6 {
            let z = z0 + (z1 - z0) * (k as f32 + 0.5) / 6.0;
            c.turned(v(1.47, 2.0, z), Vec3::X, &[(0.0, 0.055), (0.05, 0.05)], 6);
        }
    });
    c.paint(steel());
    c.loft(
        &[v(-1.06, 1.08, z1 - 0.03), v(1.06, 1.08, z1 - 0.03), v(1.06, 1.08, z1 + 0.05), v(-1.06, 1.08, z1 + 0.05)],
        &[v(-1.36, 2.3, z1), v(1.36, 2.3, z1), v(1.36, 2.3, z1 + 0.08), v(-1.36, 2.3, z1 + 0.08)],
    );
    // The tailgate in the owner's colour, framed, chained, lamps under it.
    c.team();
    c.loft(
        &[v(-0.98, 1.12, z0 - 0.1), v(0.98, 1.12, z0 - 0.1), v(0.98, 1.12, z0), v(-0.98, 1.12, z0)],
        &[v(-1.24, 1.98, z0 - 0.1), v(1.24, 1.98, z0 - 0.1), v(1.24, 1.98, z0), v(-1.24, 1.98, z0)],
    );
    c.paint(deep());
    c.cuboid(v(0.0, 2.04, z0 - 0.05), v(2.84, 0.14, 0.15));
    c.cuboid(v(0.0, 1.1, z0 - 0.05), v(2.2, 0.14, 0.15));
    for x in [-0.42, 0.42] {
        c.cuboid(v(x, 1.55, z0 - 0.11), v(0.1, 0.86, 0.06));
    }
    c.cuboid(v(0.0, 0.78, z0 - 0.08), v(2.3, 0.16, 0.12));
    c.both(|c| c.paint(red()).cuboid(v(0.95, 0.8, z0 - 0.15), v(0.24, 0.1, 0.04)));

    // The load, which comes in two goes: crates, drums and sacks at the back, more and a roll of
    // canvas in front of them.
    let go = |c: &mut Clay, z: f32| {
        let k = u8::from(z > -1.2);
        c.moving(Motion::Haul(Gear::Load { k, of: GRABS }));
    };
    c.bevel = 0.03;
    let boxes = [
        (-0.62, 1.55, -0.45, 0.95, 0.1, 0),
        (0.5, 1.5, -0.5, 0.85, -0.15, 1),
        (0.62, 1.55, -2.45, 0.95, 0.08, 0),
        (-0.55, 1.5, -1.5, 0.9, 0.3, 2),
    ];
    for (x, y, z, s, a, t) in boxes {
        go(c, z);
        c.set(v(x, y, z), turn(a, 0.05, 0.04), |c| {
            let tint = [rgb(0.46, 0.33, 0.2), rgb(0.33, 0.39, 0.27), rgb(0.42, 0.40, 0.33)][t];
            c.matte(tint).cuboid(Vec3::ZERO, v(s, 0.9, s));
            c.matte(tint * 0.68);
            for (q, r) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                c.cuboid(v(q * s * 0.5, 0.0, r * s * 0.5), v(0.1, 0.94, 0.1));
                c.cuboid(v(q * s * 0.5, r * 0.42, 0.0), v(0.09, 0.09, s));
                c.cuboid(v(0.0, r * 0.42, q * s * 0.5), v(s, 0.09, 0.09));
            }
        });
    }
    for (x, z, lean, tint) in
        [(0.35, -1.45, 0.1, red()), (0.86, -1.3, -0.12, rgb(0.24, 0.33, 0.38)), (0.68, -1.75, 0.05, brick())]
    {
        go(c, -2.0);
        c.matte(tint);
        drum(c, v(x, 1.25, z), v(lean, 1.0, 0.05), 0.95, 0.25);
    }
    let heap = [
        (-0.75, 2.16, -0.35, 0.3, 0.0),
        (-0.3, 2.2, -0.7, 1.2, 0.5),
        (0.55, 2.08, -0.35, -0.4, 0.2),
        (-0.85, 1.95, -2.2, 1.4, 0.8),
        (-0.35, 1.9, -2.65, 0.2, 0.3),
        (-0.2, 2.02, -2.15, -0.7, 0.6),
        (-0.62, 2.12, -1.35, 0.9, 0.1),
    ];
    for (x, y, z, a, t) in heap {
        go(c, z);
        c.matte(rgb(0.56, 0.49, 0.35) * (0.75 + 0.35 * t));
        c.lump(v(x, y, z), turn(a, 0.1, 0.15), v(0.72, 0.34, 0.48), 10);
    }
    // One roll of canvas across it all, roped down.
    go(c, 0.0);
    c.matte(rgb(0.34, 0.38, 0.27));
    let roll = |x: f32, r: f32| (v(x, 2.24 + 0.03 * (x * 3.0).sin(), -1.02), Vec3::Y * r, Vec3::Z * r);
    c.skin(
        &[roll(-1.2, 0.1), roll(-1.15, 0.16), roll(-0.4, 0.17), roll(0.4, 0.155), roll(1.15, 0.16), roll(1.2, 0.09)],
        11,
        2.2,
        |k, a| 1.0 + 0.05 * (3.0 * a + 2.0 * k).sin(),
    );
    rope(c, &[v(-1.42, 2.12, -2.6), v(-0.55, 2.24, -2.1), v(0.4, 2.4, -1.05), v(1.42, 2.12, -0.4)]);
    rope(c, &[v(1.42, 2.12, -2.6), v(0.66, 2.24, -2.1), v(-0.3, 2.42, -1.05), v(-1.42, 2.12, -0.4)]);
    finish()
}

/// The heavy tank: a fortress on four separate track units, a slab-sided stepped turret and two
/// great guns.
pub(super) fn heavy_tank(c: &mut Clay) -> Finish {
    let ends = [(3.85, 0.95, 0.42), (0.55, 0.95, 0.42)];
    let back = [(-0.5, 0.95, 0.42), (-3.95, 0.95, 0.42)];
    tracks(c, &Tracks { x: 1.95, width: 0.95, r: 0.42, zs: &[1.2, 2.2, 3.2], ends: &ends, disc: deep() });
    tracks(c, &Tracks { x: 1.95, width: 0.95, r: 0.42, zs: &[-3.3, -2.25, -1.2], ends: &back, disc: deep() });
    c.bevel = 0.07;
    c.paint(deep());
    c.slab(-1.45, 1.45, &[(-4.1, 0.65), (3.5, 0.6), (4.3, 1.2), (-4.3, 1.3)]);
    c.paint(steel());
    c.slab(-1.55, 1.55, &[(-4.4, 1.25), (4.35, 1.15), (4.42, 1.3), (2.9, 1.95), (-4.4, 1.9)]);
    c.both(|c| {
        // A slab of armour over each track unit, bricked at the front.
        for (z0, z1, front) in [(0.1, 4.35, true), (-4.45, -0.05, false)] {
            c.paint(steel() * if front { 1.0 } else { 0.92 });
            c.slab(1.5, 2.55, &[(z0, 1.5), (z1, 1.5), (z1 - 0.35, 1.9), (z0 + 0.12, 1.9)]);
            c.paint(brick());
            for k in 0..4 {
                let z = z0 + 0.55 + k as f32 * 1.02;
                c.slab(2.5, 2.66, &[(z - 0.46, 0.95), (z + 0.46, 0.95), (z + 0.46, 1.62), (z - 0.46, 1.62)]);
            }
        }
        headlight(c, v(1.15, 1.72, 3.55), 0.13, deep());
        c.metal(rgb(0.22, 0.14, 0.09));
        c.tapered(1.88, [0.75, 1.4, -4.3, -3.1], 2.2, [0.82, 1.33, -4.2, -3.2]);
    });
    let slope = (0.65f32 / 1.52).atan();
    c.set(v(0.0, 1.63, 3.66), turn(0.0, slope, 0.0), |c| {
        c.bevel = 0.03;
        for row in 0..3 {
            for col in 0..4 {
                c.paint(brick() * (0.86 + 0.26 * scatter(row * 5 + col + 60)));
                c.cuboid(v((col as f32 - 1.5) * 0.7, 0.07, 0.5 - row as f32 * 0.46), v(0.65, 0.15, 0.42));
            }
        }
    });
    hatch(c, v(-0.75, 1.93, 2.55), 0.3, steel());
    grille(c, v(0.0, 1.92, -3.5), 1.3, 1.3, 9, deep());
    // Drums across the back.
    for x in [-1.75, 0.35] {
        c.paint(if x < 0.0 { red() * 0.9 } else { deep() });
        drum(c, v(x, 1.6, -4.7), Vec3::X, 1.4, 0.36);
    }
    let ring = v(0.0, 1.95, -0.4);
    c.paint(deep());
    c.turned(ring - Vec3::Y * 0.06, Vec3::Y, &[(0.0, 1.75), (0.2, 1.7)], 32);
    c.moving(Motion::Turret(ring));
    let (y, z) = (ring.y + 0.12, ring.z);
    c.bevel = 0.08;
    c.paint(steel());
    c.plan_both(y, y + 0.85, 0.22, &[(1.05, z + 2.0), (1.85, z + 1.1), (2.0, z - 1.0), (1.5, z - 2.1)]);
    c.paint(steel() * 1.1);
    c.plan_both(y + 0.83, y + 1.25, 0.2, &[(0.7, z + 1.1), (1.3, z + 0.5), (1.35, z - 0.9), (0.95, z - 1.6)]);
    c.bevel = 0.03;
    c.both(|c| {
        // Bricks down the cheeks, a team plate on the flank.
        for k in 0..3 {
            let t = k as f32 / 3.0 + 0.16;
            let at = v(1.05, 0.0, 2.0).lerp(v(1.85, 0.0, 1.1), t);
            for row in 0..2 {
                c.paint(brick() * (0.86 + 0.26 * scatter(k * 3 + row + 90)));
                c.set(
                    v(at.x - 0.02 - row as f32 * 0.09, y + 0.22 + row as f32 * 0.38, z + at.z - row as f32 * 0.09),
                    turn(0.727, -0.25, 0.0),
                    |c| {
                        c.cuboid(v(0.0, 0.0, 0.06), v(0.38, 0.34, 0.16));
                    },
                );
            }
        }
        c.team();
        c.set(v(1.86, y + 0.42, z + 0.05), turn(0.0, 0.0, 0.25), |c| c.cuboid(Vec3::ZERO, v(0.1, 0.55, 1.5)));
        smoke(c, v(1.55, y + 0.85, z + 0.75), 5, deep());
        c.paint(deep());
        c.cuboid(v(1.55, y + 0.45, z - 1.75), v(0.55, 0.6, 0.8));
    });
    c.team();
    c.set(v(0.0, y + 1.255, z - 0.15), FLAT, |c| {
        c.both(|c| c.mark(&[(0.0, 0.85), (0.55, 0.85), (0.95, 0.4), (0.95, 0.1), (0.5, 0.52), (0.0, 0.52)]))
    });
    c.paint(bone());
    c.set(v(0.0, y + 1.255, z - 1.1), Quat::from_rotation_y(PI), |c| c.stencil("806", 0.42));
    hatch(c, v(-0.6, y + 1.25, z - 0.35), 0.32, steel());
    // The commander's gun behind a shield.
    let top = v(0.62, y + 1.25, z - 0.35);
    c.paint(deep());
    c.turned(top, Vec3::Y, &[(0.0, 0.42), (0.18, 0.4), (0.19, 0.3)], 18);
    gunmetal(c);
    c.turned(
        top + v(0.0, 0.5, 0.0),
        Vec3::Z,
        &[(0.0, 0.09), (0.6, 0.09), (0.62, 0.045), (1.6, 0.045), (1.61, 0.075), (1.78, 0.075)],
        8,
    );
    c.paint(steel());
    for s in [-0.3, 0.3] {
        c.cuboid(top + v(s, 0.45, 0.32), v(0.36, 0.5, 0.05));
    }
    c.matte(rgb(0.34, 0.33, 0.24));
    c.rod(v(-1.0, y + 0.95, z - 1.95), v(1.0, y + 0.95, z - 1.95), 0.2, 9);
    aerial(c, v(-1.2, y + 0.85, z - 1.55), 2.0);
    let trunnion = v(0.0, y + 0.46, z + 1.5);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.bevel = 0.06;
    c.paint(deep());
    c.tapered(y + 0.08, [-0.85, 0.85, z + 1.6, z + 2.55], y + 0.84, [-0.75, 0.75, z + 1.6, z + 2.35]);
    c.both(|c| {
        // Each on a trunnion of its own side, so that it runs back alone.
        let side = c.frame.transform_vector3(Vec3::X * 0.42);
        c.moving(Motion::Barrel { pivot: ring, trunnion: trunnion + side });
        c.paint(steel());
        let gun = [
            (0.0, 0.26),
            (0.2, 0.26),
            (0.24, 0.19),
            (1.3, 0.175),
            (1.32, 0.26),
            (1.85, 0.26),
            (1.9, 0.165),
            (2.7, 0.155),
            (2.72, 0.24),
            (3.05, 0.24),
            (3.05, 0.11),
            (2.9, 0.1),
        ];
        c.muzzle(v(0.42, y + 0.46, z + 5.5));
        c.turned(v(0.42, y + 0.46, z + 2.45), Vec3::Z, &gun, 14);
        c.paint(red());
        c.turned(v(0.42, y + 0.46, z + 4.7), Vec3::Z, &[(0.0, 0.172), (0.12, 0.171)], 14);
    });
    finish()
}

/// The common tank chassis under the APA's lighter turrets.
pub(super) fn chassis(c: &mut Clay) {
    tracks(
        c,
        &Tracks {
            x: 1.4,
            width: 0.6,
            r: 0.38,
            zs: &[-1.9, -0.95, 0.0, 0.95, 1.9],
            ends: &[(2.75, 0.78, 0.33), (-2.8, 0.76, 0.34)],
            disc: deep(),
        },
    );
    c.bevel = 0.05;
    c.paint(deep());
    c.slab(-1.05, 1.05, &[(-3.0, 0.5), (2.25, 0.45), (2.95, 0.95), (-3.1, 1.0)]);
    c.paint(steel());
    c.slab(-1.12, 1.12, &[(-3.15, 0.98), (2.95, 0.95), (3.0, 1.05), (1.6, 1.5), (-3.15, 1.45)]);
    c.both(|c| {
        c.paint(steel());
        c.cuboid(v(1.42, 1.23, -0.1), v(0.7, 0.08, 5.6));
        c.set(v(1.42, 1.12, 2.88), turn(0.0, 0.5, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.7, 0.06, 0.55)));
        c.paint(brick());
        for k in 0..6 {
            let z = 2.3 - k as f32 * 0.88;
            c.slab(1.74, 1.86, &[(z - 0.82, 0.82), (z, 0.82), (z, 1.27), (z - 0.82, 1.27)]);
        }
        headlight(c, v(0.85, 1.32, 2.45), 0.1, deep());
    });
}

/// The flame tank: pressure tanks on its back feeding two shrouded projectors.
pub(super) fn dragon(c: &mut Clay) -> Finish {
    chassis(c);
    c.paint(red() * 0.9);
    c.set(v(0.0, 1.28, 2.3), turn(0.0, 0.312, 0.0), |c| {
        for s in [-1.0, 1.0] {
            c.mark(&[(s * 0.2, 0.55), (s * 0.95, 0.55), (s * 0.95, 0.3), (s * 0.2, 0.05)]);
        }
    });
    hatch(c, v(0.0, 1.5, 1.35), 0.26, steel());
    // Four pressure tanks in cradles, joined by a scorched manifold.
    c.both(|c| {
        for (x, r) in [(0.38, 0.36), (1.12, 0.32)] {
            c.paint(if x < 1.0 { red() } else { steel() });
            c.turned(
                v(x, 1.85, -3.1),
                Vec3::Z,
                &[(0.0, 0.1), (0.1, r * 0.8), (0.28, r), (1.75, r), (1.93, r * 0.8), (2.03, 0.1)],
                16,
            );
            gunmetal(c);
            for z in [-2.7, -1.6] {
                c.turned(v(x, 1.85, z), Vec3::Z, &[(0.0, r + 0.02), (0.1, r + 0.02)], 16);
                c.cuboid(v(x, 1.5, z + 0.05), v(r * 1.6, 0.25, 0.14));
            }
        }
        c.metal(rgb(0.30, 0.18, 0.11));
        c.wire(&[v(0.38, 1.85, -1.1), v(0.38, 1.85, -0.85), v(0.6, 1.7, -0.6)], 0.07, 7);
        c.wire(&[v(1.12, 1.85, -1.1), v(1.12, 1.8, -0.75), v(0.8, 1.7, -0.5)], 0.07, 7);
    });
    let ring = v(0.0, 1.5, 0.15);
    c.paint(deep());
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.0), (0.14, 0.97)], 26);
    c.moving(Motion::Turret(ring));
    c.paint(steel());
    c.turned(
        ring + Vec3::Y * 0.08,
        Vec3::Y,
        &[(0.0, 0.96), (0.18, 1.02), (0.4, 0.92), (0.58, 0.66), (0.66, 0.3), (0.67, 0.0)],
        28,
    );
    c.both(|c| {
        // Heat shields like gills either side.
        for k in 0..3 {
            c.paint(if k == 1 { deep() } else { brick() });
            let a = 0.9 + k as f32 * 0.42;
            c.set(ring + v(a.sin() * 1.08, 0.32, a.cos() * 1.08), turn(a, -0.3, 0.0), |c| {
                c.cuboid(Vec3::ZERO, v(0.42, 0.5, 0.08))
            });
        }
    });
    c.team();
    c.set(ring + v(0.0, 0.68, -0.45), turn(0.0, -0.32, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.0, 0.06, 0.45)));
    hatch(c, ring + v(-0.3, 0.7, -0.02), 0.25, steel());
    let trunnion = ring + v(0.0, 0.32, 0.7);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.paint(deep());
    c.cuboid(ring + v(0.0, 0.32, 0.95), v(1.05, 0.42, 0.55));
    c.both(|c| {
        c.muzzle(ring + v(0.3, 0.32, 2.83));
        // A slotted shroud over each projector, burnt at the lip.
        c.paint(red());
        c.turned(ring + v(0.3, 0.32, 1.2), Vec3::Z, &[(0.0, 0.17), (0.3, 0.17), (0.32, 0.14), (0.9, 0.14)], 12);
        c.metal(rgb(0.22, 0.14, 0.10));
        for k in 0..4 {
            c.turned(ring + v(0.3, 0.32, 2.1 + k as f32 * 0.14), Vec3::Z, &[(0.0, 0.17), (0.07, 0.17)], 12);
        }
        c.turned(
            ring + v(0.3, 0.32, 2.08),
            Vec3::Z,
            &[(0.0, 0.1), (0.6, 0.1), (0.75, 0.2), (0.75, 0.15), (0.5, 0.08)],
            12,
        );
        c.glow();
        c.turned(ring + v(0.3, 0.14, 2.6), Vec3::Z, &[(0.0, 0.03), (0.16, 0.012)], 6);
    });
    finish()
}

/// The gatling tank: two clusters of six barrels either side of a small round turret.
pub(super) fn gatling(c: &mut Clay) -> Finish {
    chassis(c);
    bricks(c, 210);
    deck(c, 1.49, 1.35, -2.3, 2.1, steel(), deep());
    rope(c, &[v(-1.3, 1.31, 2.0), v(-1.6, 1.31, 1.2), v(-1.55, 1.31, -0.2)]);
    c.paint(steel());
    c.both(|c| c.cuboid(v(1.44, 1.42, -1.6), v(0.55, 0.3, 1.3)));
    let ring = v(0.0, 1.5, -0.1);
    c.paint(deep());
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.05), (0.14, 1.02)], 26);
    c.moving(Motion::Turret(ring));
    c.paint(steel());
    c.turned(ring + Vec3::Y * 0.08, Vec3::Y, &[(0.0, 0.84), (0.2, 0.86), (0.7, 0.72), (0.9, 0.45), (0.95, 0.0)], 24);
    // Ammunition drums on the shoulders, feed chutes round to the guns.
    c.both(|c| {
        c.paint(red());
        drum(c, ring + v(0.62, 0.42, -0.75), Vec3::X, 0.65, 0.36);
        gunmetal(c);
        c.wire(&[ring + v(0.95, 0.75, -0.7), ring + v(1.0, 0.95, -0.2), ring + v(0.98, 0.72, 0.35)], 0.1, 6);
        c.team();
        c.set(ring + v(0.78, 0.38, 0.1), turn(PI / 2.0, -0.3, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.8, 0.4, 0.07)));
    });
    // A dish that sweeps for aircraft.
    c.paint(deep());
    c.turned(ring + v(0.0, 0.95, -0.45), Vec3::Y, &[(0.0, 0.14), (0.35, 0.09)], 8);
    c.paint(bone() * 0.8);
    c.turned(
        ring + v(0.0, 1.5, -0.5),
        v(0.0, 0.35, 1.0),
        &[(0.0, 0.08), (0.05, 0.32), (0.16, 0.48), (0.18, 0.46), (0.08, 0.2), (0.07, 0.0)],
        16,
    );
    hatch(c, ring + v(0.0, 0.98, 0.12), 0.26, steel());
    let trunnion = ring + v(0.0, 0.5, 0.1);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.both(|c| {
        let at = ring + v(1.0, 0.5, 0.15);
        c.paint(deep());
        c.cuboid(at + v(0.0, 0.0, 0.1), v(0.42, 0.5, 0.9));
        c.turned(at + Vec3::Z * 0.5, Vec3::Z, &[(0.0, 0.24), (0.2, 0.24), (0.22, 0.2)], 14);
        c.metal(rgb(0.24, 0.24, 0.25));
        c.rotary(at, Some((ring, trunnion)), |c| {
            for k in 0..6 {
                let a = k as f32 * TAU / 6.0;
                let o = v(a.cos(), a.sin(), 0.0) * 0.13;
                c.rod(at + o + Vec3::Z * 0.7, at + o + Vec3::Z * 2.35, 0.042, 6);
            }
        });
        c.muzzle(at + Vec3::Z * 2.35);
        c.paint(red());
        for z in [1.35, 2.1] {
            c.turned(at + Vec3::Z * z, Vec3::Z, &[(0.0, 0.2), (0.1, 0.2)], 14);
        }
    });
    finish()
}

/// The siege gun: a stub-winged hull and one enormous short howitzer in an open mount.
pub(super) fn thunderfist(c: &mut Clay) -> Finish {
    chassis(c);
    bricks(c, 230);
    hatch(c, v(-0.55, 1.5, 1.35), 0.25, steel());
    // Spades that dig in behind, and shells racked on the fenders.
    c.both(|c| {
        c.paint(red());
        c.slab(0.3, 1.3, &[(-3.15, 0.45), (-3.35, 0.4), (-3.85, 1.0), (-3.6, 1.15)]);
        gunmetal(c).rod(v(0.8, 1.35, -2.9), v(0.8, 0.95, -3.6), 0.07, 8);
        for k in 0..4 {
            c.paint(if k % 2 == 0 { rgb(0.42, 0.38, 0.22) } else { red() });
            c.turned(v(1.45, 1.3, 1.4 - k as f32 * 0.42), Vec3::Y, &[(0.0, 0.17), (0.45, 0.17), (0.7, 0.03)], 10);
        }
        c.paint(deep());
        c.cuboid(v(1.72, 1.42, 0.75), v(0.06, 0.24, 1.9));
    });
    let ring = v(0.0, 1.5, -1.0);
    c.paint(deep());
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.15), (0.2, 1.1)], 26);
    c.moving(Motion::Turret(ring));
    c.bevel = 0.06;
    // Cheek plates either side of an open cradle, a shield before the crew.
    c.both(|c| {
        c.paint(steel());
        c.slab(0.62, 0.9, &[(-2.3, 1.65), (0.35, 1.65), (0.2, 2.35), (-0.55, 2.95), (-1.6, 2.85), (-2.3, 2.2)]);
        c.team();
        c.slab(0.89, 0.94, &[(-1.75, 1.95), (-0.35, 1.95), (-0.5, 2.4), (-1.6, 2.4)]);
        c.paint(deep());
        c.turned(v(0.9, 2.35, -0.75), Vec3::X, &[(0.0, 0.32), (0.12, 0.3), (0.14, 0.15)], 14);
    });
    c.paint(brick());
    c.set(v(0.0, 2.2, 0.36), turn(0.0, -0.3, 0.0), |c| {
        for x in [-0.98, 0.98] {
            c.cuboid(v(x, 0.0, 0.0), v(0.9, 1.15, 0.1));
        }
    });
    c.paint(deep());
    c.cuboid(v(0.0, 1.75, -1.9), v(1.2, 0.2, 0.9));
    let trunnion = v(0.0, 2.35, -0.75);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.paint(deep());
    c.cuboid(v(0.0, 2.35, -1.35), v(0.85, 0.8, 1.0));
    c.paint(steel());
    c.turned(
        v(0.0, 2.35, -0.9),
        Vec3::Z,
        &[
            (0.0, 0.5),
            (0.9, 0.48),
            (0.95, 0.38),
            (2.5, 0.33),
            (2.52, 0.45),
            (2.62, 0.47),
            (3.05, 0.47),
            (3.1, 0.43),
            (3.1, 0.26),
            (2.8, 0.24),
        ],
        18,
    );
    c.paint(red());
    for z in [1.1, 1.32] {
        c.turned(v(0.0, 2.35, z), Vec3::Z, &[(0.0, 0.372), (0.12, 0.368)], 18);
    }
    c.both(|c| {
        c.metal(rgb(0.52, 0.52, 0.5));
        c.rod(v(0.28, 2.82, -0.8), v(0.28, 2.76, 0.7), 0.1, 9);
        gunmetal(c).rod(v(0.28, 2.82, -1.0), v(0.28, 2.79, 0.0), 0.14, 9);
    });
    finish()
}

/// The shadow tank: a squat dome bristling with rods, coils round its middle, cables everywhere.
pub(super) fn shadow(c: &mut Clay) -> Finish {
    chassis(c);
    bricks(c, 250);
    deck(c, 1.49, 1.35, -2.35, 2.1, steel(), deep());
    c.both(|c| {
        // Battery racks on the fenders, cables from them to the dome.
        for z in [0.75, -0.25, -1.25] {
            c.paint(deep());
            c.cuboid(v(1.45, 1.47, z), v(0.56, 0.38, 0.8));
            c.paint(red());
            c.cuboid(v(1.45, 1.67, z), v(0.4, 0.05, 0.5));
        }
        c.matte(rgb(0.1, 0.1, 0.1));
        c.wire(&[v(1.4, 1.68, -1.3), v(1.35, 1.95, -1.5), v(0.95, 1.8, -1.3), v(0.75, 1.6, -0.9)], 0.07, 7);
        c.wire(&[v(1.4, 1.68, -0.3), v(1.3, 1.9, -0.4), v(1.05, 1.75, -0.4)], 0.06, 7);
    });
    let ring = v(0.0, 1.5, -0.15);
    c.paint(deep());
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.12), (0.16, 1.08)], 26);
    c.moving(Motion::Turret(ring));
    c.paint(steel());
    c.turned(ring + Vec3::Y * 0.1, Vec3::Y, &[(0.0, 0.98), (0.3, 0.95), (0.62, 0.7), (0.78, 0.4), (0.8, 0.0)], 24);
    c.metal(rgb(0.45, 0.26, 0.14));
    for k in 0..3 {
        c.turned(ring + Vec3::Y * (0.16 + k as f32 * 0.13), Vec3::Y, &[(0.0, 1.02), (0.07, 1.02)], 24);
    }
    // A crown of whips, no two of a height, on insulators.
    for k in 0..6 {
        let a = (k as f32 + 0.5) * TAU / 6.0;
        let at = ring + v(a.cos() * 0.62, 0.72, a.sin() * 0.62 - 0.1);
        let out = v(a.cos() * 0.35, 1.0, a.sin() * 0.35);
        c.paint(bone());
        c.turned(at, out, &[(0.0, 0.1), (0.07, 0.06), (0.11, 0.09), (0.18, 0.05), (0.22, 0.03)], 8);
        gunmetal(c);
        c.turned(at, out, &[(0.2, 0.025), (0.8 + 0.4 * scatter(260 + k), 0.015)], 5);
    }
    c.team();
    c.both(|c| c.set(ring + v(0.62, 0.62, 0.35), turn(0.9, 0.75, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.42, 0.42, 0.06))));
    hatch(c, ring + v(0.0, 0.88, -0.25), 0.25, steel());
    let trunnion = ring + v(0.0, 0.42, 0.65);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.paint(deep());
    c.cuboid(ring + v(0.0, 0.42, 0.85), v(0.8, 0.5, 0.6));
    // The projector: a coil gun in stacked rings between two prongs.
    c.paint(steel());
    c.turned(trunnion + Vec3::Z * 0.4, Vec3::Z, &[(0.0, 0.2), (1.5, 0.14)], 14);
    c.metal(rgb(0.45, 0.26, 0.14));
    for k in 0..5 {
        let r = 0.31 - k as f32 * 0.022;
        c.turned(trunnion + Vec3::Z * (0.6 + k as f32 * 0.22), Vec3::Z, &[(0.0, r), (0.12, r)], 16);
    }
    c.paint(red());
    c.both(|c| c.slab(0.2, 0.3, &[(1.95, 1.85), (2.2, 1.8), (2.95, 1.86), (2.95, 1.96), (2.2, 2.05), (1.95, 2.0)]));
    c.glow();
    c.turned(trunnion + Vec3::Z * 1.9, Vec3::Z, &[(0.0, 0.13), (0.1, 0.17), (0.22, 0.13), (0.28, 0.0)], 14);
    finish()
}

/// A bus-long hull on `zs` wheels for the APA's carriers: `y0` to `y1` and the cab forward.
pub(super) fn coach(c: &mut Clay, zs: &[f32], y1: f32) {
    for &z in zs {
        axle(c, 1.42, z, 0.54, 0.44, red());
    }
    c.bevel = 0.05;
    c.paint(deep());
    c.cuboid(v(0.0, 0.86, -0.1), v(1.6, 0.4, 6.7));
    c.paint(steel());
    // The nose: an upright armoured face with a deep screen.
    c.slab(-1.3, 1.3, &[(1.85, 0.8), (3.35, 0.72), (3.5, 1.15), (3.35, 1.6), (2.95, y1), (1.85, y1)]);
    glass(c);
    let lean = (0.4 / (y1 - 1.6)).atan();
    c.set(v(0.0, (1.6 + y1) / 2.0, 3.16), turn(0.0, -lean, 0.0), |c| {
        c.both(|c| c.cuboid(v(0.58, 0.02, 0.02), v(0.98, (y1 - 1.6) * 0.78, 0.07)));
    });
    c.both(|c| {
        glass(c);
        c.cuboid(v(1.3, (1.6 + y1) / 2.0, 2.4), v(0.05, (y1 - 1.6) * 0.68, 0.7));
        headlight(c, v(0.95, 1.2, 3.5), 0.13, deep());
        c.paint(deep());
        c.slab(1.24, 1.44, &[(1.35, 1.15), (3.05, 1.15), (2.85, 1.3), (1.5, 1.3)]);
        gunmetal(c);
        c.wire(&[v(1.28, 1.9, 3.1), v(1.6, 2.0, 3.2), v(1.62, 1.75, 3.2)], 0.03, 5);
        c.matte(rgb(0.08, 0.08, 0.08)).cuboid(v(1.62, 1.8, 3.2), v(0.08, 0.36, 0.22));
    });
    c.paint(red());
    c.cuboid(v(0.0, 0.86, 3.5), v(2.6, 0.28, 0.25));
    gunmetal(c);
    for k in 0..4 {
        c.cuboid(v(0.0, 1.12 + k as f32 * 0.1, 3.46), v(1.0, 0.05, 0.07));
    }
}

/// The troop carrier: a six-wheeled lorry with a ribbed armoured box and doors down its sides.
pub(super) fn troop_carrier(c: &mut Clay) -> Finish {
    coach(c, &[2.35, -1.15, -2.45], 2.35);
    c.paint(brick());
    c.tapered(1.1, [-1.35, 1.35, -3.6, 1.7], 2.6, [-1.18, 1.18, -3.5, 1.65]);
    c.paint(steel());
    for k in 0..6 {
        let z = -3.4 + k as f32 * 0.98;
        c.both(|c| c.set(v(1.3, 1.85, z), turn(0.0, 0.0, 0.113), |c| c.cuboid(Vec3::ZERO, v(0.12, 1.5, 0.14))));
        c.cuboid(v(0.0, 2.62, z), v(2.36, 0.12, 0.14));
    }
    c.both(|c| {
        // Slits to shoot from, the owner's band, lockers below.
        for k in 0..5 {
            let z = -2.91 + k as f32 * 0.98;
            c.set(v(1.25, 2.15, z), turn(0.0, 0.0, 0.113), |c| {
                gunmetal(c).cuboid(v(0.02, 0.05, 0.0), v(0.06, 0.16, 0.5));
                c.team();
                c.cuboid(v(0.0, -0.42, 0.0), v(0.06, 0.3, 0.82));
            });
        }
        c.paint(deep());
        c.cuboid(v(1.28, 0.95, 0.2), v(0.4, 0.5, 1.5));
        hatch(c, v(0.55, 2.6, -2.4), 0.3, steel());
        gunmetal(c);
        c.wire(&[v(1.0, 2.7, 1.4), v(1.0, 2.85, 1.3), v(1.0, 2.85, -3.1), v(1.0, 2.7, -3.2)], 0.035, 5);
    });
    // Rolled packs on the roof, a tail door with a step.
    for k in 0..4 {
        c.matte(rgb(0.27, 0.29, 0.2) * (0.85 + 0.3 * scatter(280 + k)));
        let at = v(-0.85 + 0.3 * scatter(290 + k), 2.8, 1.1 - k as f32 * 0.5);
        c.turned(at, v(1.0, 0.0, 0.1), &[(0.0, 0.1), (0.02, 0.17), (1.38, 0.17), (1.4, 0.1)], 10);
    }
    c.paint(red());
    c.cuboid(v(0.0, 1.75, -3.62), v(1.5, 1.4, 0.1));
    gunmetal(c).cuboid(v(0.0, 0.85, -3.7), v(1.6, 0.08, 0.4));
    aerial(c, v(-1.05, 2.35, 1.95), 1.4);
    finish()
}

/// The listening post: the same lorry with a windowless box of instruments, a great mesh drum
/// and dishes on a mast.
pub(super) fn listening_post(c: &mut Clay) -> Finish {
    coach(c, &[2.35, -1.15, -2.45], 2.3);
    c.paint(steel());
    c.cuboid(v(0.0, 1.75, -0.95), v(2.5, 1.35, 5.2));
    c.paint(deep());
    c.both(|c| {
        for z in [0.6, -0.9, -2.5] {
            grille(c, v(0.75, 2.44, z), 0.75, 0.8, 6, deep());
        }
        c.paint(brick());
        c.cuboid(v(1.27, 1.75, 0.45), v(0.08, 1.05, 1.5));
        c.team();
        c.cuboid(v(1.27, 1.85, -1.6), v(0.07, 0.4, 2.3));
        c.paint(red());
        c.cuboid(v(1.27, 1.35, -1.6), v(0.07, 0.12, 2.3));
        // Legs let down to steady it.
        gunmetal(c).rod(v(1.35, 1.2, -3.4), v(1.35, 0.35, -3.4), 0.08, 8);
        c.turned(v(1.35, 0.3, -3.4), Vec3::Y, &[(0.0, 0.24), (0.1, 0.18)], 10);
    });
    // Whips along the edge of the roof.
    for k in 0..4 {
        aerial(c, v(if k % 2 == 0 { 1.1 } else { -1.1 }, 2.42, 1.2 - k as f32 * 1.4), 1.0 + scatter(300 + k));
    }
    // A coil of cable and a generator behind the cab.
    c.paint(red());
    drum(c, v(-0.5, 2.7, 1.1), Vec3::X, 1.0, 0.32);
    let mast = v(0.0, 2.45, -1.2);
    c.paint(deep());
    c.turned(mast, Vec3::Y, &[(0.0, 0.62), (0.18, 0.58), (0.2, 0.25), (1.2, 0.2), (1.22, 0.3), (1.35, 0.3)], 16);
    gunmetal(c);
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0;
        c.rod(mast + v(a.cos() * 0.9, 0.0, a.sin() * 0.9), mast + v(a.cos() * 0.2, 0.95, a.sin() * 0.2), 0.05, 6);
    }
    c.moving(Motion::Spin { pivot: mast, rate: 0.7 });
    let at = mast + Vec3::Y * 1.75;
    c.paint(deep());
    c.cuboid(at - Vec3::Y * 0.28, v(0.5, 0.3, 0.7));
    c.paint(bone());
    // The great dish, ribbed behind, and a small one facing the other way.
    let up = v(0.0, 0.35, 1.0);
    c.turned(
        at + v(0.0, 0.1, 0.2),
        up,
        &[(0.0, 0.2), (0.08, 0.75), (0.3, 1.25), (0.38, 1.27), (0.35, 1.18), (0.15, 0.65), (0.09, 0.0)],
        26,
    );
    gunmetal(c);
    let focus = at + v(0.0, 0.1, 0.2) + up.normalize() * 1.15;
    for s in [-1.0, 1.0] {
        c.rod(at + v(s * 1.15, 0.2, 0.5), focus, 0.03, 5);
    }
    c.rod(at + v(0.0, 1.25, 0.1), focus, 0.03, 5);
    c.paint(red());
    c.turned(focus - up.normalize() * 0.18, up, &[(0.0, 0.14), (0.22, 0.1)], 10);
    c.paint(steel());
    c.turned(
        at + v(0.0, 0.05, -0.35),
        v(0.0, 0.2, -1.0),
        &[(0.0, 0.1), (0.06, 0.4), (0.18, 0.58), (0.2, 0.52), (0.1, 0.0)],
        18,
    );
    c.moving(Motion::Still);
    finish()
}

/// The nuclear gun: a barrel as long as the hull under it, laid on a rail carriage with four
/// folding legs.
pub(super) fn sunstorm(c: &mut Clay) -> Finish {
    for z in [3.6, 2.3, -2.4, -3.6] {
        axle(c, 1.55, z, 0.6, 0.5, red());
    }
    c.bevel = 0.06;
    c.paint(deep());
    c.slab(
        -0.95,
        0.95,
        &[(-4.6, 0.85), (4.4, 0.85), (4.4, 1.45), (1.6, 1.45), (1.2, 1.15), (-1.4, 1.15), (-1.8, 1.45), (-4.6, 1.45)],
    );
    // A tractor's cab before and a powered bogie behind, set low to clear the barrel.
    c.paint(steel());
    c.slab(-1.55, 1.55, &[(1.7, 1.42), (4.75, 1.35), (4.95, 1.65), (4.35, 2.1), (1.7, 2.1)]);
    c.slab(-1.55, 1.55, &[(-4.9, 1.42), (-1.8, 1.42), (-1.8, 1.95), (-4.7, 1.95)]);
    glass(c);
    c.both(|c| c.set(v(0.85, 1.9, 4.66), turn(0.0, -0.93, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.0, 0.44, 0.06))));
    c.both(|c| {
        headlight(c, v(1.2, 1.6, 4.9), 0.13, deep());
        c.paint(brick());
        for k in 0..3 {
            c.cuboid(v(1.57, 1.76, 3.9 - k as f32 * 0.95), v(0.1, 0.5, 0.85));
            c.cuboid(v(1.57, 1.7, -2.35 - k as f32 * 0.95), v(0.1, 0.4, 0.85));
        }
        grille(c, v(0.95, 1.96, -3.6), 0.8, 1.5, 8, deep());
        // The legs, swung out and planted.
        for (z, s) in [(1.0, 1.0), (-1.3, -1.0)] {
            c.paint(red());
            c.set(v(0.9, 1.15, z), turn(PI / 2.0 - s * 0.45, 0.0, 0.0), |c| {
                c.slab(-0.16, 0.16, &[(0.0, -0.2), (1.5, -0.12), (1.75, 0.08), (1.4, 0.2), (0.0, 0.22)]);
            });
            let foot = v(0.9 + 1.55 * 0.9, 0.0, z + s * 1.55 * 0.435);
            c.metal(rgb(0.5, 0.5, 0.5)).rod(foot + Vec3::Y * 1.2, foot + Vec3::Y * 0.2, 0.09, 8);
            c.paint(deep());
            c.turned(foot + Vec3::Y * 0.02, Vec3::Y, &[(0.0, 0.42), (0.1, 0.38), (0.22, 0.14)], 14);
        }
        // Warnings on the bogie's flank: yellow bars.
        c.paint(rgb(0.75, 0.58, 0.08));
        for k in 0..3 {
            let z = -4.35 + k as f32 * 0.28;
            c.slab(1.63, 1.65, &[(z, 1.55), (z + 0.12, 1.55), (z + 0.24, 1.88), (z + 0.12, 1.88)]);
        }
    });
    let ring = v(0.0, 1.2, -0.1);
    c.paint(deep());
    c.turned(ring - Vec3::Y * 0.05, Vec3::Y, &[(0.0, 1.05), (0.2, 1.0)], 26);
    c.moving(Motion::Turret(ring));
    // The cradle: two cheeks and the rams behind them.
    c.both(|c| {
        c.paint(steel());
        c.slab(0.62, 0.92, &[(-1.45, 1.4), (1.0, 1.4), (0.85, 2.1), (0.25, 2.95), (-0.5, 2.95), (-1.3, 2.1)]);
        c.team();
        c.slab(0.91, 0.96, &[(-0.95, 1.6), (0.65, 1.6), (0.55, 2.05), (-0.85, 2.05)]);
        c.paint(red());
        c.turned(v(0.9, 2.55, -0.1), Vec3::X, &[(0.0, 0.32), (0.14, 0.3), (0.16, 0.12)], 14);
    });
    c.paint(deep());
    c.cuboid(v(0.0, 1.75, -1.1), v(1.2, 0.5, 0.6));
    let trunnion = v(0.0, 2.55, -0.1);
    c.moving(Motion::Barrel { pivot: ring, trunnion });
    c.paint(steel());
    c.cuboid(v(0.0, 2.55, -1.3), v(1.05, 1.0, 1.9));
    c.paint(red());
    c.cuboid(v(0.0, 2.55, -2.3), v(0.85, 0.8, 0.2));
    gunmetal(c);
    c.turned(v(0.0, 2.55, -2.55), Vec3::Z, &[(0.0, 0.2), (0.2, 0.3)], 12);
    c.paint(steel());
    c.turned(
        v(0.0, 2.55, -0.4),
        Vec3::Z,
        &[
            (0.0, 0.46),
            (1.4, 0.44),
            (1.45, 0.36),
            (2.9, 0.31),
            (2.92, 0.36),
            (3.1, 0.36),
            (3.12, 0.29),
            (5.2, 0.24),
            (5.22, 0.36),
            (5.5, 0.38),
            (5.52, 0.28),
            (5.62, 0.28),
            (5.64, 0.38),
            (5.95, 0.36),
            (5.95, 0.19),
            (5.7, 0.18),
        ],
        18,
    );
    c.both(|c| {
        c.metal(rgb(0.5, 0.5, 0.5)).rod(v(0.36, 2.98, -1.9), v(0.36, 2.98, 1.1), 0.09, 8);
        c.paint(deep()).rod(v(0.36, 2.98, -1.9), v(0.36, 2.98, -0.2), 0.15, 10);
    });
    c.paint(rgb(0.75, 0.58, 0.08));
    for z in [2.75, 4.35] {
        c.turned(v(0.0, 2.55, z), Vec3::Z, &[(0.0, 0.33), (0.14, 0.33)], 16);
    }
    finish()
}
