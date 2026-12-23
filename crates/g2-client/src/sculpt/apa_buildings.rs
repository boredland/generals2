//! The APA's buildings: heavy green-grey steel and concrete, leaning walls, thick buttresses,
//! cast round forms and long red banners.

use super::factory::{chiller, lamp, ventilator};
use super::kit::apa::*;
use super::kit::*;
use super::tanks::{turn, v};
use super::yard::*;
use super::*;

/// A leaning buttressed block with a parapet of teeth. Returns the height of its deck.
fn bastion(c: &mut Clay, r: [f32; 4], cut: f32, y0: f32, y1: f32, lean: f32) -> f32 {
    let top = block(c, r, cut, y0, y1, lean, deep(), steel());
    c.bevel = 0.05;
    for side in 0..4 {
        wall(c, grown(r, -lean), side, |c, len| {
            let n = ((len - 2.0 * cut) / 1.5).max(1.0) as usize;
            c.paint(brick());
            for k in 0..n {
                let x = ((k as f32 + 0.5) / n as f32 - 0.5) * (len - 2.0 * cut);
                c.cuboid(v(x, y1 + 0.42, 0.02), v(0.8, 0.34, 0.42));
            }
        });
    }
    top
}

/// Leaning buttresses up a wall that leans in itself.
fn piers(c: &mut Clay, len: f32, y0: f32, y1: f32, n: usize) {
    c.paint(deep());
    ribs(c, len, y0, y1, n, 0.62, 0.85);
}

/// A long banner down a wall in the owner's colour, with a bone border and a bar.
fn banner(c: &mut Clay, x: f32, y0: f32, y1: f32, w: f32, z: f32) {
    let mid = (y0 + y1) / 2.0;
    c.metal(rgb(0.2, 0.2, 0.2)).rod(v(x - w * 0.62, y1, z + 0.05), v(x + w * 0.62, y1, z + 0.05), 0.06, 6);
    c.matte(bone() * 0.8).cuboid(v(x, mid, z), v(w + 0.16, y1 - y0, 0.05));
    c.team().cuboid(v(x, mid + 0.04, z + 0.03), v(w, y1 - y0 - 0.16, 0.05));
    c.matte(bone() * 0.8);
    for k in 0..3 {
        c.cuboid(v(x, y0 + 0.4 + k as f32 * 0.24, z + 0.06), v(w * (0.7 - k as f32 * 0.18), 0.09, 0.04));
    }
}

/// A cast dome on a drum: a gun position or a radar house.
fn dome(c: &mut Clay, at: Vec3, r: f32, tint: Vec3) {
    c.paint(deep()).turned(at, Vec3::Y, &[(0.0, r * 1.1), (0.4, r * 1.08), (0.42, r)], 20);
    c.paint(tint);
    c.turned(
        at + Vec3::Y * 0.4,
        Vec3::Y,
        &[(0.0, r), (r * 0.3, r * 0.97), (r * 0.55, r * 0.8), (r * 0.72, r * 0.5), (r * 0.78, r * 0.18)],
        20,
    );
}

/// Four loudspeaker horns pointing outward from `at`.
fn horns(c: &mut Clay, at: Vec3, r: f32) {
    for k in 0..4 {
        c.set(at, turn((k as f32 + 0.5) * PI / 2.0, 0.12, 0.0), |c| {
            c.paint(bone());
            c.turned(v(0.0, 0.0, r * 0.3), Vec3::Z, &[(0.0, r * 0.16), (r * 0.5, r * 0.2), (r * 1.2, r * 0.6)], 12);
            c.matte(rgb(0.05, 0.05, 0.05)).turned(
                v(0.0, 0.0, r * 1.45),
                Vec3::Z,
                &[(0.0, r * 0.5), (0.06, r * 0.5)],
                12,
            );
        });
    }
}

/// The command center: a fortress of two steps with towers at its corners, a round command block
/// cast like a turret on top, a gate between banners.
pub(super) fn command_center(c: &mut Clay) -> Finish {
    pad(c, 9.6, 1.0);
    drive(c, [-2.6, 2.6, 6.0, 9.5], 0.6);
    stripes(c, -2.5, 2.5, 9.0, 0.5, red());
    let base = [-7.6, 7.6, -7.6, 5.9];
    let low = bastion(c, base, 1.2, G, 4.4, 0.35);
    wall(c, base, 0, |c, _| {
        c.set(v(0.0, 0.0, -0.05), FLAT, |c| gate(c, 0.0, 3.9, 2.9, deep(), red()));
        for s in [-1.0, 1.0] {
            banner(c, s * 3.6, 0.9, 4.0, 1.2, 0.12);
        }
    });
    for side in 1..4 {
        wall(c, base, side, |c, len| {
            piers(c, len - 4.4, G, 3.9, 4);
            for x in [-0.25, 0.0, 0.25] {
                c.set(v(x * (len - 4.4), 0.0, -0.18), FLAT, |c| louvre(c, 0.0, 2.6, 1.4, 0.9));
            }
        });
    }
    // Corner towers, each with a cast cupola.
    for (k, (x, z)) in [(-7.0, 5.3), (7.0, 5.3), (7.0, -7.0), (-7.0, -7.0)].into_iter().enumerate() {
        c.set(v(x, 0.0, z), FLAT, |c| {
            c.bevel = 0.06;
            clad(c).plan(G, 5.3, 0.25, &oct([-1.7, 1.7, -1.7, 1.7], 0.8));
            c.paint(steel());
            rim(c, &oct([-1.55, 1.55, -1.55, 1.55], 0.75), 5.2, 0.35, 0.3);
            if k < 2 {
                dome(c, v(0.0, 5.3, 0.0), 1.05, steel());
                gunmetal(c);
                c.both(|c| c.rod(v(0.25, 5.9, 0.7), v(0.3, 6.05, 2.0), 0.08, 7));
            } else {
                vessel(c, v(0.0, 5.3, 0.0), 0.9, 1.3, steel(), red());
            }
        });
    }
    let keep = [-4.9, 4.9, -5.6, 2.2];
    let mid = bastion(c, keep, 1.4, low, 7.0, 0.3);
    for side in 0..4 {
        wall(c, keep, side, |c, len| {
            c.set(v(0.0, 0.0, -0.12), FLAT, |c| {
                panes(c, -len * 0.3, len * 0.3, 5.9, 0.5, 5, 100 + side as u32);
            });
        });
    }
    // The command block: a cast round tier under a wide disc in the owner's colour.
    let hub = v(0.0, mid, -1.7);
    c.paint(steel());
    c.turned(hub, Vec3::Y, &[(0.0, 3.3), (0.3, 3.3), (0.5, 3.0), (1.5, 2.8), (1.6, 2.9)], 24);
    glass(c).turned(hub + Vec3::Y * 1.55, Vec3::Y, &[(0.0, 2.6), (0.75, 2.75)], 24);
    for k in 0..12 {
        let a = k as f32 * TAU / 12.0;
        if scatter(k + 77) > 0.45 {
            c.glow();
            c.set(hub + v(a.sin() * 2.66, 1.92, a.cos() * 2.66), turn(a, 0.18, 0.0), |c| {
                c.cuboid(Vec3::ZERO, v(1.05, 0.42, 0.1))
            });
        }
    }
    c.paint(brick());
    c.turned(hub + Vec3::Y * 2.3, Vec3::Y, &[(0.0, 2.9), (0.1, 3.45), (0.32, 3.45), (0.7, 2.6), (0.72, 0.0)], 28);
    c.team().turned(hub + Vec3::Y * 2.72, Vec3::Y, &[(0.0, 3.0), (0.32, 2.58), (0.33, 2.0)], 28);
    c.paint(deep()).turned(hub + Vec3::Y * 3.0, Vec3::Y, &[(0.0, 1.6), (0.5, 1.4), (0.52, 0.0)], 18);
    c.set(hub + v(0.0, 3.5, 0.0), FLAT, |c| dish(c, Vec3::ZERO, 1.2, steel(), 0.8));
    c.bevel = 0.05;
    for x in [-6.0, 6.0] {
        chiller(c, v(x, low, -1.4), v(1.4, 0.9, 1.6), brick());
        lamp(c, v(x * 0.62, G, 8.6), 3.2);
    }
    ventilator(c, v(-3.2, low, 4.0), 0.7, steel());
    ventilator(c, v(3.2, low, 4.0), 0.7, steel());
    flag(c, v(-8.6, G, 8.6), 6.2);
    for (x, z) in [(7.2, 8.3), (7.9, 7.6), (8.2, 8.6)] {
        barrel(c, x, z, red());
    }
    done(finish())
}

/// The nuclear plant: one great cooling tower, the reactor under its dome, turbines alongside.
pub(super) fn power_plant(c: &mut Clay) -> Finish {
    pad(c, 4.9, 0.6);
    cooling(c, v(-1.9, G, -1.9), 2.55, 6.6, bone() * 0.75, red());
    // The reactor: a ribbed drum with a cast dome, a red collar, a hatch lit from within.
    let core = v(2.5, G, -2.3);
    clad(c).turned(core, Vec3::Y, &[(0.0, 1.95), (0.3, 1.95), (0.32, 1.8), (2.6, 1.75)], 22);
    c.paint(deep());
    for k in 0..10 {
        let a = k as f32 * TAU / 10.0;
        c.set(core, turn(a, 0.0, 0.0), |c| c.tapered(0.0, [-0.18, 0.18, 1.6, 2.2], 2.6, [-0.18, 0.18, 1.6, 1.95]));
    }
    c.paint(red());
    hoop(c, core + Vec3::Y * 2.55, Vec3::Y, 2.02, 0.32);
    dome(c, core + Vec3::Y * 2.6, 1.75, steel());
    c.team().turned(core + Vec3::Y * 4.3, Vec3::Y, &[(0.0, 1.0), (0.12, 0.85), (0.14, 0.0)], 18);
    // The turbine hall in front, under a barrel roof.
    let hall = [-4.1, 1.4, 1.2, 4.0];
    clad(c);
    let arch: Vec<_> =
        (0..=8).map(|k| k as f32 / 8.0 * PI).map(|a| (2.6 + a.cos() * 1.4, 2.0 + a.sin() * 0.9)).collect();
    let mut side = vec![(1.2, G), (4.0, G)];
    side.extend(arch);
    c.slab(hall[0], hall[1], &side);
    c.paint(deep());
    for k in 0..4 {
        let x = hall[0] + 0.3 + k as f32 * 1.63;
        let arch: Vec<_> =
            (0..=8).map(|k| k as f32 / 8.0 * PI).map(|a| (2.6 + a.cos() * 1.52, 2.0 + a.sin() * 1.02)).collect();
        let mut side = vec![(1.08, G), (4.12, G)];
        side.extend(arch);
        c.slab(x - 0.16, x + 0.16, &side);
    }
    wall(c, hall, 0, |c, _| {
        for x in [-1.63, 0.0, 1.63] {
            c.set(v(x, 0.0, 0.0), FLAT, |c| panes(c, -0.55, 0.55, 1.4, 0.6, 2, (x * 3.0) as i32 as u32));
        }
    });
    wall(c, hall, 1, |c, _| door(c, 0.0, red()));
    c.team().cuboid(v(-1.35, 2.93, 2.6), v(2.6, 0.08, 0.7));
    // Pipes from the reactor to the hall and the tower, a stack, a tank.
    c.metal(rgb(0.34, 0.35, 0.33));
    for (x, y) in [(2.1, 1.6), (2.7, 1.1)] {
        c.wire(&[v(x, y, -0.6), v(x, y, 2.4), v(1.2, y, 2.4)], 0.16, 8);
    }
    c.wire(&[v(1.0, 0.9, -2.4), v(0.0, 0.9, -2.4)], 0.24, 9);
    stack(c, v(4.1, G, 0.4), 0.28, 5.6, steel(), red());
    vessel(c, v(3.3, G, 3.4), 0.75, 1.5, steel(), bone());
    rail(c, &[v(-4.6, G, 4.6), v(4.6, G, 4.6)], 0.8);
    done(finish())
}

/// The supply center: a drive-through under a heavy canopy, silos behind, an office tower.
pub(super) fn supply_center(c: &mut Clay) -> Finish {
    pad(c, 7.8, 0.9);
    drive(c, [-7.0, 3.0, 0.2, 5.6], 0.6);
    stripes(c, -6.8, 2.8, 5.9, 0.45, red());
    let store = [-7.0, 3.2, -6.8, -0.8];
    let top = bastion(c, store, 0.7, G, 3.9, 0.2);
    wall(c, store, 0, |c, _| {
        for x in [-3.2, 0.0, 3.2] {
            c.set(v(x, 0.0, -0.05), FLAT, |c| gate(c, 0.0, 2.2, 2.3, deep(), if x == 0.0 { red() } else { brick() }));
        }
    });
    for side in [2, 3] {
        wall(c, store, side, |c, len| piers(c, len - 1.6, G, 3.5, (len / 1.9) as usize));
    }
    // The canopy: four fat legs, a slab with a team stripe, lamps under it.
    for (x, z) in [(-6.3, 5.0), (-2.0, 5.0), (2.3, 5.0)] {
        c.paint(deep());
        c.turned(v(x, G, z), Vec3::Y, &[(0.0, 0.55), (0.4, 0.5), (0.42, 0.34), (3.6, 0.3), (3.7, 0.5)], 12);
        c.paint(red());
        hoop(c, v(x, G + 1.0, z), Vec3::Y, 0.38, 0.3);
    }
    c.paint(brick());
    c.slab(-7.2, 3.3, &[(-0.9, 3.75), (5.6, 3.9), (5.8, 4.15), (5.4, 4.45), (-0.9, 4.3)]);
    c.paint(steel());
    for k in 0..6 {
        c.slab(-6.9 + k as f32 * 1.95, -6.65 + k as f32 * 1.95, &[(-0.9, 4.25), (5.45, 4.4), (5.3, 4.6), (-0.9, 4.45)]);
    }
    c.team();
    c.set(v(-1.9, 4.42, 3.6), turn(0.0, -0.02, 0.0), |c| c.cuboid(Vec3::ZERO, v(9.4, 0.16, 1.5)));
    c.glow();
    for x in [-5.0, -2.0, 1.0] {
        c.cuboid(v(x, 3.78, 3.4), v(1.4, 0.08, 0.3));
    }
    // Silos along the right, joined by a conveyor over the top.
    for (k, z) in [-5.6, -2.9, -0.2].into_iter().enumerate() {
        vessel(c, v(5.7, G, z), 1.3, 4.6, if k == 1 { brick() } else { steel() }, red());
    }
    c.paint(deep()).cuboid(v(5.7, 5.75, -2.9), v(0.8, 0.5, 7.2));
    c.matte(rgb(0.1, 0.1, 0.1)).cuboid(v(5.7, 6.02, -2.9), v(0.5, 0.06, 7.2));
    c.set(v(4.2, 4.95, -4.2), turn(0.0, 0.0, 0.42), |c| {
        c.paint(red()).cuboid(Vec3::ZERO, v(3.2, 0.3, 0.7));
        c.matte(rgb(0.1, 0.1, 0.1)).cuboid(v(0.0, 0.17, 0.0), v(3.2, 0.05, 0.5));
    });
    // The weighbridge office.
    let office = [4.3, 7.1, 3.0, 6.0];
    let up = block(c, office, 0.35, G, 3.6, 0.1, deep(), steel());
    wall(c, office, 3, |c, _| panes(c, -1.0, 1.0, 2.7, 0.7, 3, 120));
    wall(c, office, 0, |c, _| {
        panes(c, -1.0, 1.0, 2.7, 0.7, 3, 121);
        door(c, 0.0, red());
    });
    c.team().cuboid(v(5.7, up + 0.03, 4.5), v(1.9, 0.07, 2.0));
    aerial(c, v(6.6, up, 3.5), 2.0);
    c.bevel = 0.05;
    ventilator(c, v(-5.2, top, -4.4), 0.8, steel());
    ventilator(c, v(-2.9, top, -4.4), 0.8, steel());
    chiller(c, v(0.6, top, -4.6), v(1.9, 0.9, 1.5), brick());
    for (x, z, s, y) in [(-6.6, 1.0, 1.1, 0.0), (-6.6, 1.05, 0.9, 1.0), (-5.3, 0.7, 0.9, 0.0), (3.5, 6.9, 1.1, 0.0)] {
        crate_(c, v(x, G + y, z), x * 0.07, s, if s > 1.0 { rgb(0.29, 0.33, 0.22) } else { rgb(0.42, 0.34, 0.22) });
    }
    done(finish())
}

/// The barracks: a long vaulted hall behind a parade ground, a gatehouse with banners.
pub(super) fn barracks(c: &mut Clay) -> Finish {
    pad(c, 6.5, 0.8);
    drive(c, [-5.8, 5.8, 0.6, 5.9], 0.68);
    let arch = |w: f32, y: f32, h: f32| {
        let mut o = vec![(-6.0 + 2.9 - w, G), (-6.0 + 2.9 + w, G)];
        o.extend((0..=10).map(|k| k as f32 / 10.0 * PI).map(|a| (-3.1 + a.cos() * w, y + a.sin() * h)));
        o
    };
    clad(c).slab(-5.7, 5.7, &arch(2.6, 2.3, 1.9));
    for k in 0..7 {
        c.paint(if k == 1 || k == 5 { red() } else { deep() });
        let x = -5.55 + k as f32 * 1.85;
        c.slab(x - 0.17, x + 0.17, &arch(2.75, 2.3, 2.04));
    }
    c.team();
    c.slab(-3.5, 3.5, &[(-3.9, 4.22), (-2.3, 4.22), (-2.4, 4.4), (-3.8, 4.4)]);
    c.set(v(0.0, 0.0, -0.5), FLAT, |c| {
        for (k, x) in [-4.62, -2.77, 2.77, 4.62].into_iter().enumerate() {
            c.set(v(x, 0.0, 0.02), FLAT, |c| panes(c, -0.6, 0.6, 1.6, 0.8, 2, 130 + k as u32));
        }
    });
    // The gatehouse, taller than the hall.
    let house = [-1.75, 1.75, -1.6, 1.0];
    let top = bastion(c, house, 0.4, G, 4.9, 0.2);
    wall(c, house, 0, |c, _| {
        gate(c, 0.0, 1.5, 2.2, deep(), red());
        c.paint(bone()).cuboid(v(0.0, 3.9, 0.0), v(1.9, 0.5, 0.2));
        c.paint(red()).cuboid(v(0.0, 3.9, 0.04), v(1.6, 0.2, 0.22));
    });
    for side in [1, 3] {
        wall(c, house, side, |c, _| banner(c, 0.0, 1.0, 4.4, 1.1, 0.06));
    }
    c.set(v(0.0, top, -0.3), FLAT, |c| {
        c.metal(rgb(0.3, 0.3, 0.3)).rod(Vec3::ZERO, v(0.0, 1.3, 0.0), 0.08, 6);
        horns(c, v(0.0, 1.35, 0.0), 0.55);
    });
    // Drill marks, straw men on posts, a wall to climb, the flag.
    c.set(v(0.0, G + 0.04, 3.6), FLAT, |c| {
        c.paint(bone());
        for r in 0..3 {
            for k in 0..6 {
                let (x, z) = (-2.0 + k as f32 * 0.8, -1.2 + r as f32 * 1.2);
                c.mark(&[(x - 0.13, z - 0.13), (x + 0.13, z - 0.13), (x + 0.13, z + 0.13), (x - 0.13, z + 0.13)]);
            }
        }
    });
    for k in 0..3 {
        let at = v(-5.4, G, 1.7 + k as f32 * 1.4);
        c.matte(rgb(0.34, 0.24, 0.15)).rod(at, at + v(0.0, 1.8, 0.0), 0.07, 6);
        c.rod(at + v(0.0, 1.35, -0.45), at + v(0.0, 1.35, 0.45), 0.05, 6);
        c.matte(rgb(0.60, 0.50, 0.30)).lump(at + v(0.0, 1.1, 0.0), FLAT, v(0.45, 0.95, 0.55), 8);
        c.lump(at + v(0.0, 1.8, 0.0), FLAT, v(0.32, 0.36, 0.32), 8);
    }
    c.stuff(Slot::Concrete, Vec3::splat(0.85), 0.2).cuboid(v(5.2, G + 0.8, 3.2), v(0.35, 1.6, 2.6));
    c.matte(rgb(0.45, 0.36, 0.2)).rod(v(5.0, G + 1.6, 3.2), v(4.6, G, 3.2), 0.05, 5);
    bags(c, v(-3.0, G, 6.0), 4, 31);
    bags(c, v(1.9, G, 6.0), 4, 37);
    flag(c, v(4.6, G, 5.7), 6.0);
    crate_(c, v(5.6, G, 0.9), 0.1, 0.9, rgb(0.29, 0.33, 0.22));
    done(finish())
}

/// The war factory: a hall under a saw-tooth roof whose glass faces the back, a gate tanks two
/// abreast fit through, stacks, and a gantry crane over the assembly yard at its side.
pub(super) fn war_factory(c: &mut Clay) -> Finish {
    pad(c, 9.4, 0.9);
    let (l, r) = (-8.6, 3.4);
    drive(c, [-7.0, 1.8, 3.8, 9.3], 0.6);
    stripes(c, -6.9, 1.7, 8.9, 0.5, red());
    let hall = [l, r, -8.4, 3.6];
    c.bevel = 0.07;
    c.paint(deep()).cuboid(v((l + r) / 2.0, G + 0.35, -2.4), v(r - l + 0.4, 0.8, 12.4));
    clad(c).tapered(G, hall, 4.6, [l + 0.25, r - 0.25, -8.15, 3.35]);
    // Four teeth across the roof.
    for k in 0..4 {
        let z = -8.1 + k as f32 * 2.85;
        c.paint(if k % 2 == 0 { steel() } else { brick() });
        c.slab(l + 0.2, r - 0.2, &[(z, 4.55), (z + 2.8, 4.55), (z + 2.75, 4.85), (z + 0.35, 6.3), (z + 0.05, 6.3)]);
        for p in 0..6 {
            if scatter(k as u32 * 7 + p) > 0.5 {
                c.glow();
            } else {
                glass(c);
            }
            c.cuboid(v(l + 1.2 + p as f32 * 1.92, 5.45, z + 0.02), v(1.65, 1.2, 0.1));
        }
        c.metal(rgb(0.24, 0.24, 0.24));
        c.set(v((l + r) / 2.0, 5.6, z + 1.57), turn(0.0, (1.45f32 / 2.4).atan(), 0.0), |c| {
            for p in 0..7 {
                c.cuboid(v((p as f32 - 3.0) * 1.75, 0.04, 0.0), v(0.12, 0.14, 2.6));
            }
            if k == 1 || k == 2 {
                c.team().cuboid(v(0.0, 0.03, 0.0), v(8.4, 0.1, 1.9));
            }
        });
    }
    for side in [1, 2, 3] {
        wall(c, hall, side, |c, len| {
            piers(c, len - 1.2, G, 4.4, 6);
            for k in 0..5 {
                let x = (k as f32 - 2.0) * (len - 1.2) / 6.0;
                c.set(v(x, 0.0, -0.1), FLAT, |c| louvre(c, 0.0, 3.0, 0.9, 1.0));
            }
        });
    }
    // The gatehouse: slab-sided piers, a lintel with the owner's colour, leaves half drawn up.
    for x in [-7.2, 2.0] {
        c.paint(deep());
        c.tapered(G, [x - 1.1, x + 1.1, 2.9, 5.4], 6.0, [x - 0.85, x + 0.85, 2.9, 4.8]);
        c.paint(red());
        c.cuboid(v(x, 1.2, 5.25), v(1.9, 0.3, 0.3));
        c.cuboid(v(x, 1.8, 5.2), v(1.85, 0.3, 0.3));
        c.paint(steel()).cuboid(v(x, 6.05, 3.9), v(2.1, 0.35, 2.3));
        c.glow().cuboid(v(x, 3.9, 5.08), v(0.24, 1.8, 0.12));
    }
    c.paint(steel()).slab(-6.4, 1.2, &[(3.2, 4.3), (4.7, 4.3), (5.0, 4.6), (4.7, 5.8), (3.2, 5.8)]);
    c.team();
    c.set(v(-2.6, 5.2, 4.9), turn(0.0, -0.24, 0.0), |c| c.cuboid(Vec3::ZERO, v(6.4, 0.85, 0.12)));
    c.matte(rgb(0.05, 0.05, 0.05)).cuboid(v(-2.6, 1.9, 3.62), v(7.2, 3.2, 0.1));
    for k in 0..4 {
        c.paint(if k == 0 { red() } else { brick() * 0.9 });
        c.cuboid(v(-2.6, 3.0 + k as f32 * 0.4, 4.0), v(7.4, 0.36, 0.16));
    }
    c.glow();
    for x in [-5.0, -2.6, -0.2] {
        c.cuboid(v(x, 1.9, 3.7), v(1.3, 0.2, 0.08));
    }
    stack(c, v(-7.4, 4.5, -7.2), 0.62, 5.2, brick(), red());
    stack(c, v(-5.4, 4.5, -7.2), 0.62, 4.6, brick(), red());
    // The yard: rails, a travelling gantry, a hull and its turret, plate and drums.
    c.metal(rgb(0.25, 0.24, 0.22));
    for x in [4.6, 8.6] {
        c.cuboid(v(x, G + 0.08, -0.6), v(0.18, 0.16, 15.0));
    }
    c.paint(red());
    let z = -1.4;
    for x in [4.6, 8.6] {
        c.slab(x - 0.16, x + 0.16, &[(z - 1.3, G + 0.2), (z - 0.9, G + 0.2), (z - 0.2, 4.7), (z - 0.6, 4.7)]);
        c.slab(x - 0.16, x + 0.16, &[(z + 0.9, G + 0.2), (z + 1.3, G + 0.2), (z + 0.6, 4.7), (z + 0.2, 4.7)]);
        c.paint(deep()).cuboid(v(x, G + 0.35, z), v(0.5, 0.4, 3.0));
        c.paint(red());
    }
    c.cuboid(v(6.6, 4.95, z), v(5.0, 0.6, 0.9));
    c.paint(deep()).cuboid(v(6.2, 5.35, z), v(1.1, 0.5, 1.3));
    c.metal(rgb(0.12, 0.12, 0.12));
    for x in [5.9, 6.5] {
        c.rod(v(x, 4.7, z), v(x, 2.7, z), 0.03, 4);
    }
    c.paint(steel());
    c.turned(v(6.2, 2.1, z), Vec3::Y, &[(0.0, 1.0), (0.3, 1.05), (0.55, 0.8), (0.68, 0.3)], 16);
    gunmetal(c).rod(v(6.2, 2.35, z + 0.8), v(6.2, 2.4, z + 3.2), 0.12, 9);
    c.paint(brick()).slab(5.3, 7.1, &[(-3.4, 0.8), (1.0, 0.8), (1.5, 1.15), (0.6, 1.55), (-3.4, 1.5)]);
    c.paint(deep());
    for x in [5.0, 7.4] {
        c.cuboid(v(x, 0.75, -1.1), v(0.5, 0.75, 4.8));
    }
    c.metal(rgb(0.33, 0.30, 0.27));
    for k in 0..4 {
        c.set(v(6.6, G + 0.1 + k as f32 * 0.13, 4.6), turn(0.05 * k as f32, 0.0, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(2.6, 0.1, 1.6))
        });
    }
    for (x, z) in [(5.0, 7.4), (5.7, 7.7), (5.2, 8.2)] {
        barrel(c, x, z, if x > 5.5 { red() } else { steel() });
    }
    crate_(c, v(7.9, G, 7.4), 0.2, 1.3, rgb(0.29, 0.33, 0.22));
    crate_(c, v(6.6, G, -7.6), 0.1, 1.2, rgb(0.42, 0.34, 0.22));
    crate_(c, v(8.1, G, -7.4), -0.1, 1.0, rgb(0.29, 0.33, 0.22));
    lamp(c, v(-8.6, G, 7.2), 3.4);
    lamp(c, v(3.4, G, 7.2), 3.4);
    done(finish())
}

/// The gatling turret: two six-barrelled guns on a cast head, on a round pillbox.
pub(super) fn gatling_turret(c: &mut Clay) -> Finish {
    pad(c, 2.55, 0.7);
    c.speck = 0.5;
    c.paint(deep()).turned(v(0.0, G, 0.0), Vec3::Y, &[(0.0, 2.2), (0.35, 2.15), (0.37, 1.95)], 20);
    clad(c).turned(v(0.0, G + 0.3, 0.0), Vec3::Y, &[(0.0, 1.95), (1.1, 1.6), (1.25, 1.35)], 20);
    c.paint(brick());
    for k in 0..8 {
        let a = (k as f32 + 0.5) * TAU / 8.0;
        c.set(v(0.0, G + 0.3, 0.0), turn(a, 0.0, 0.0), |c| {
            c.tapered(0.1, [-0.42, 0.42, 1.75, 2.08], 0.85, [-0.36, 0.36, 1.55, 1.8]);
        });
    }
    c.team();
    hoop(c, v(0.0, G + 1.28, 0.0), Vec3::Y, 1.62, 0.18);
    let hub = v(0.0, 1.9, 0.0);
    c.paint(deep()).turned(hub, Vec3::Y, &[(0.0, 1.15), (0.2, 1.1), (0.22, 0.9)], 18);
    c.moving(Motion::Turret(hub));
    c.set(hub + Vec3::Y * 0.2, FLAT, |c| {
        c.paint(steel());
        c.turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.95), (0.35, 0.95), (0.7, 0.75), (0.9, 0.35), (0.92, 0.0)], 18);
        c.team().cuboid(v(0.0, 0.88, -0.35), v(0.8, 0.1, 0.7));
        c.both(|c| {
            c.paint(brick()).cuboid(v(1.05, 0.45, -0.05), v(0.5, 0.7, 1.0));
            c.paint(red()).turned(v(0.85, 0.45, -0.75), Vec3::X, &[(0.0, 0.42), (0.45, 0.42)], 14);
        });
        c.paint(steel()).slab(-0.45, 0.45, &[(-1.3, 0.1), (-0.6, 0.1), (-0.6, 0.75), (-1.2, 0.6)]);
        dish(c, v(0.0, 0.85, -0.75), 0.42, bone(), 1.4);
        c.moving(Motion::Turret(hub));
    });
    let trunnion = hub + v(0.0, 0.65, 0.1);
    c.moving(Motion::Barrel { pivot: hub, trunnion });
    for s in [-1.05, 1.05] {
        let at = trunnion + v(s, 0.0, 0.2);
        gunmetal(c);
        for k in 0..6 {
            let a = k as f32 * TAU / 6.0;
            let o = v(a.sin() * 0.15, a.cos() * 0.15, 0.0);
            c.rod(at + o, at + o + v(0.0, 0.0, 1.95), 0.05, 5);
        }
        c.paint(red());
        for z in [0.35, 1.2, 1.75] {
            c.turned(at + v(0.0, 0.0, z), Vec3::Z, &[(0.0, 0.235), (0.12, 0.235)], 12);
        }
    }
    bags(c, v(-1.9, G, 2.2), 3, 51);
    done(finish())
}

/// The propaganda center: a slab of a tower with a lit screen, horns on every corner.
pub(super) fn tech_lab(c: &mut Clay) -> Finish {
    pad(c, 7.1, 1.0);
    drive(c, [-2.2, 2.2, 3.6, 7.0], 0.62);
    let base = [-6.2, 6.2, -6.1, 3.0];
    let low = bastion(c, base, 1.0, G, 3.3, 0.25);
    wall(c, base, 0, |c, _| {
        c.set(v(0.0, 0.0, -0.05), FLAT, |c| gate(c, 0.0, 2.2, 2.1, deep(), red()));
        for s in [-1.0, 1.0] {
            banner(c, s * 3.9, 0.8, 3.0, 1.5, 0.06);
        }
    });
    for side in 1..4 {
        wall(c, base, side, |c, len| {
            piers(c, len - 2.6, G, 3.0, 5);
        });
    }
    // The tower: leaning in, ribbed, the screen in its face.
    let tower = [-3.9, 3.9, -4.9, -0.9];
    c.bevel = 0.09;
    clad(c).tapered(low, tower, 8.6, [-3.3, 3.3, -4.6, -1.3]);
    c.both(|c| {
        c.paint(deep()).tapered(low, [3.3, 4.4, -5.2, -0.4], 9.0, [2.95, 3.75, -4.8, -1.0]);
        c.paint(red()).tapered(low + 0.4, [3.6, 4.1, -0.5, -0.32], 8.6, [3.15, 3.5, -1.08, -0.92]);
    });
    let lean = (0.4f32 / (8.6 - low)).atan();
    c.set(v(0.0, 6.35, -1.1), turn(0.0, -lean, 0.0), |c| {
        c.paint(deep()).cuboid(v(0.0, 0.0, 0.06), v(5.6, 3.4, 0.3));
        c.glow().cuboid(v(0.0, 0.0, 0.16), v(5.1, 2.9, 0.16));
        // What it shows: bars rising to the right, in the owner's colour.
        c.team();
        for k in 0..5 {
            let h = 0.7 + k as f32 * 0.42;
            c.cuboid(v(-1.9 + k as f32 * 0.95, -1.3 + h / 2.0, 0.22), v(0.62, h, 0.1));
        }
        c.paint(steel());
        for y in [-0.98, 0.0, 0.98] {
            c.cuboid(v(0.0, y, 0.25), v(5.1, 0.04, 0.06));
        }
    });
    c.paint(brick()).tapered(8.6, [-3.9, 3.9, -5.0, -0.9], 9.1, [-3.6, 3.6, -4.8, -1.1]);
    c.team().cuboid(v(0.0, 9.12, -2.95), v(5.6, 0.1, 2.6));
    c.paint(deep()).cuboid(v(0.0, 9.3, -3.2), v(1.8, 0.5, 1.4));
    lattice(c, v(0.0, 9.5, -3.2), 0.8, 0.3, 2.4, 3);
    aerial(c, v(0.0, 11.9, -3.2), 1.3);
    for (x, y, z) in [(-5.0, low, 1.6), (5.0, low, 1.6), (-5.0, low, -4.8), (5.0, low, -4.8)] {
        c.paint(deep());
        c.turned(v(x, y, z), Vec3::Y, &[(0.0, 0.5), (0.2, 0.45), (0.22, 0.18), (2.2, 0.15)], 10);
        horns(c, v(x, y + 2.3, z), 0.72);
    }
    c.bevel = 0.05;
    chiller(c, v(-2.6, low, 1.2), v(1.6, 0.8, 1.2), brick());
    chiller(c, v(2.6, low, 1.2), v(1.6, 0.8, 1.2), brick());
    lamp(c, v(-3.0, G, 6.2), 3.0);
    lamp(c, v(3.0, G, 6.2), 3.0);
    crate_(c, v(5.8, G, 5.6), 0.2, 1.0, rgb(0.29, 0.33, 0.22));
    done(finish())
}

/// The airfield: vaulted bunkers for the aircraft under a shared parapet, a cast watch tower, the
/// runway in front.
pub(super) fn airfield(c: &mut Clay) -> Finish {
    apron(c, [-12.6, 12.6, -8.3, 8.3], 1.0);
    runway(c, [-11.9, 11.9, 3.4, 7.2], bone());
    drive(c, [-11.8, 5.2, -2.4, 2.4], 0.6);
    for (k, x) in [-9.6, -5.4, -1.2, 3.0].into_iter().enumerate() {
        shelter(c, v(x, G, -7.7), 1.6, 2.6, 5.0, 0.42, 8, steel(), if k % 2 == 0 { red() } else { deep() });
        c.team();
        c.set(v(x, G + 3.0, -6.0), FLAT, |c| c.cuboid(Vec3::ZERO, v(0.9, 0.16, 1.5)));
        c.set(v(x, G + 0.04, 0.0), FLAT, |c| {
            c.paint(red());
            c.mark(&[(-0.07, 3.2), (0.07, 3.2), (0.07, -4.0), (-0.07, -4.0)]);
            c.mark(&[(-1.2, -1.0), (1.2, -1.0), (1.2, -1.14), (-1.2, -1.14)]);
        });
    }
    // Fat walls between the bunkers.
    for x in [-11.7, -7.5, -3.3, 0.9, 5.1] {
        c.bevel = 0.07;
        c.paint(deep()).tapered(G, [x - 0.42, x + 0.42, -7.9, -2.6], 2.0, [x - 0.3, x + 0.3, -7.8, -3.3]);
        c.paint(red()).cuboid(v(x, 1.0, -2.75), v(0.6, 0.24, 0.2));
    }
    c.bevel = 0.04;
    // The watch tower on its keep.
    let keep = [6.4, 11.9, -7.7, -2.7];
    let low = bastion(c, keep, 0.8, G, 3.4, 0.22);
    wall(c, keep, 0, |c, _| {
        c.set(v(0.0, 0.0, -0.05), FLAT, |c| gate(c, 0.0, 1.8, 2.0, deep(), red()));
        for s in [-1.0, 1.0] {
            banner(c, s * 1.95, 0.9, 3.1, 0.8, 0.08);
        }
    });
    for side in 1..4 {
        wall(c, keep, side, |c, len| piers(c, len - 1.8, G, 3.0, 3));
    }
    let hub = v(9.2, 0.0, -5.2);
    clad(c).turned(hub + Vec3::Y * low, Vec3::Y, &[(0.0, 1.5), (0.3, 1.45), (0.4, 1.1), (3.6, 0.95), (4.1, 1.7)], 20);
    c.paint(red());
    for y in [1.6, 2.4] {
        hoop(c, hub + Vec3::Y * (low + y), Vec3::Y, 1.12, 0.26);
    }
    glass(c).turned(hub + Vec3::Y * 7.5, Vec3::Y, &[(0.0, 1.55), (1.0, 1.75)], 20);
    c.paint(deep());
    for k in 0..8 {
        let (s, z) = (k as f32 * TAU / 8.0).sin_cos();
        c.rod(hub + v(s * 1.6, 7.45, z * 1.6), hub + v(s * 1.82, 8.55, z * 1.82), 0.08, 5);
    }
    c.glow().turned(hub + Vec3::Y * 7.55, Vec3::Y, &[(0.0, 1.62), (0.12, 1.64)], 20);
    c.paint(brick());
    c.turned(hub + Vec3::Y * 8.45, Vec3::Y, &[(0.0, 1.8), (0.08, 2.2), (0.28, 2.2), (0.55, 1.6), (0.56, 0.0)], 24);
    c.team().turned(hub + Vec3::Y * 8.75, Vec3::Y, &[(0.0, 2.02), (0.27, 1.62), (0.28, 1.2)], 24);
    dish(c, hub + Vec3::Y * 8.98, 0.95, steel(), 1.1);
    horns(c, v(7.2, low + 1.0, -3.6), 0.5);
    c.paint(deep()).rod(v(7.2, low, -3.6), v(7.2, low + 1.0, -3.6), 0.1, 7);
    // Fuel and bombs.
    vessel(c, v(10.9, G, 0.2), 0.95, 1.9, steel(), red());
    vessel(c, v(8.5, G, 0.2), 0.95, 1.9, steel(), bone());
    c.metal(rgb(0.3, 0.3, 0.29)).wire(
        &[v(10.9, 0.8, 1.3), v(10.9, 0.8, 1.9), v(8.5, 0.8, 1.9), v(8.5, 0.8, 1.3)],
        0.1,
        7,
    );
    for (k, x) in [5.4, 5.9, 6.4].into_iter().enumerate() {
        c.paint(rgb(0.29, 0.33, 0.22));
        c.turned(v(x, G + 0.2, -1.4), Vec3::Z, &[(0.0, 0.06), (0.25, 0.19), (1.1, 0.19), (1.5, 0.0)], 9);
        crate_(c, v(5.2 + k as f32 * 0.9, G, 1.4), 0.1 * k as f32, 0.75, rgb(0.42, 0.34, 0.22));
    }
    flag(c, v(-11.9, G, 7.8), 5.4);
    lamp(c, v(-11.9, G, -1.6), 3.2);
    lamp(c, v(4.4, G, 2.8), 3.2);
    done(finish())
}

/// The propaganda tower: a ribbed mast on a plinth, two rings of horns, a beacon.
pub(super) fn tower(c: &mut Clay) -> Finish {
    c.speck = 0.3;
    c.bevel = 0.05;
    c.stuff(Slot::Concrete, Vec3::ONE, 0.3).plan(0.0, 0.25, 0.05, &oct([-1.3, 1.3, -1.3, 1.3], 0.45));
    c.paint(deep()).plan(0.22, 0.75, 0.25, &oct([-1.0, 1.0, -1.0, 1.0], 0.35));
    clad(c).tapered(0.7, [-0.5, 0.5, -0.5, 0.5], 5.4, [-0.3, 0.3, -0.3, 0.3]);
    for side in 0..4 {
        c.set(Vec3::ZERO, turn(side as f32 * PI / 2.0, 0.0, 0.0), |c| {
            c.paint(red());
            c.tapered(0.72, [-0.12, 0.12, 0.45, 0.85], 3.0, [-0.1, 0.1, 0.35, 0.5]);
            if side % 2 == 0 {
                banner(c, 0.0, 1.2, 4.1, 0.62, 0.52);
            } else {
                c.glow().cuboid(v(0.0, 4.5, 0.36), v(0.24, 0.5, 0.06));
            }
        });
    }
    c.paint(deep()).cuboid(v(0.0, 4.75, 0.0), v(1.0, 0.14, 1.0));
    horns(c, v(0.0, 5.0, 0.0), 0.85);
    c.set(v(0.0, 5.95, 0.0), turn(PI / 4.0, 0.0, 0.0), |c| horns(c, Vec3::ZERO, 0.62));
    c.paint(steel()).turned(v(0.0, 5.3, 0.0), Vec3::Y, &[(0.0, 0.42), (0.9, 0.32), (1.1, 0.4), (1.2, 0.2)], 12);
    c.team().turned(v(0.0, 6.35, 0.0), Vec3::Y, &[(0.0, 0.46), (0.14, 0.46), (0.3, 0.2)], 14);
    c.glow().turned(v(0.0, 6.6, 0.0), Vec3::Y, &[(0.0, 0.16), (0.25, 0.14), (0.34, 0.0)], 10);
    aerial(c, v(0.2, 6.4, -0.2), 1.0);
    done(finish())
}

/// The network center: a squat fort of server halls, louvred all round, a cast core with a great
/// dish on top and trunks of cable running in.
pub(super) fn network(c: &mut Clay) -> Finish {
    pad(c, 8.2, 1.4);
    drive(c, [-1.9, 1.9, 5.0, 8.1], 0.62);
    let base = [-6.9, 6.9, -6.9, 5.0];
    let low = bastion(c, base, 1.6, G, 3.2, 0.28);
    wall(c, base, 0, |c, _| {
        c.set(v(0.0, 0.0, -0.06), FLAT, |c| gate(c, 0.0, 2.0, 2.0, deep(), red()));
        for s in [-1.0, 1.0] {
            banner(c, s * 2.4, 0.8, 2.9, 1.0, 0.06);
            c.set(v(s * 4.2, 0.0, -0.14), FLAT, |c| louvre(c, 0.0, 1.8, 1.9, 1.4));
        }
    });
    for side in 1..4 {
        wall(c, base, side, |c, len| {
            piers(c, len - 3.0, G, 2.8, 5);
            for k in 0..4 {
                let x = (k as f32 - 1.5) * (len - 3.0) / 5.0;
                c.set(v(x, 0.0, -0.14), FLAT, |c| {
                    louvre(c, 0.0, 1.9, 1.2, 1.1);
                    c.glow().cuboid(v(0.0, 1.2, 0.02), v(1.0, 0.08, 0.14));
                });
            }
        });
    }
    // Rows of racks on the roof, their lamps on, under cooling fans.
    for (k, x) in [-5.2, 5.2].into_iter().enumerate() {
        for z in [-4.6, -2.2, 0.2] {
            c.bevel = 0.05;
            c.paint(deep()).cuboid(v(x, low + 0.6, z), v(1.9, 1.2, 1.7));
            c.paint(brick()).cuboid(v(x, low + 1.24, z), v(2.05, 0.12, 1.85));
            c.glow();
            for y in [0.35, 0.65, 0.95] {
                let s = if k == 0 { 1.0 } else { -1.0 };
                c.cuboid(v(x + s * 0.95, low + y, z), v(0.06, 0.08, 1.2));
            }
        }
        ventilator(c, v(x, low, 2.7), 0.85, steel());
    }
    // The core: eight-sided, stepped, a ring of light round its waist.
    let ring = |w: f32| oct([-w, w, -w, w], w * 0.58);
    c.set(v(0.0, 0.0, -2.0), FLAT, |c| {
        c.bevel = 0.08;
        c.paint(deep()).plan(low - 0.05, low + 0.6, 0.1, &ring(3.4));
        clad(c).plan(low + 0.5, 5.6, 0.45, &ring(3.15));
        c.glow().plan(5.55, 5.95, 0.0, &ring(2.6));
        c.paint(deep());
        for p in ring(2.66) {
            c.rod(v(p.0, 5.5, p.1), v(p.0, 6.0, p.1), 0.14, 6);
        }
        c.paint(brick()).plan(5.95, 6.5, 0.3, &ring(3.1));
        c.team().plan(6.49, 6.6, 0.05, &ring(2.6));
        c.paint(deep()).plan(6.55, 7.0, 0.2, &ring(1.5));
        for k in 0..4 {
            c.set(Vec3::ZERO, turn(k as f32 * PI / 2.0, 0.0, 0.0), |c| {
                c.paint(red()).tapered(low + 0.4, [-0.4, 0.4, 2.9, 3.7], 5.4, [-0.3, 0.3, 2.5, 2.8]);
            });
        }
        dish(c, v(0.0, 6.95, 0.0), 2.1, steel(), 0.45);
    });
    // Smaller ears, and cables in over the wall.
    for (x, yaw) in [(-2.6, 0.5), (2.6, -0.6)] {
        c.set(v(x, low, 3.3), turn(yaw, 0.0, 0.0), |c| {
            c.paint(deep()).turned(Vec3::ZERO, Vec3::Y, &[(0.0, 0.4), (0.2, 0.36), (0.22, 0.14), (0.9, 0.12)], 10);
            c.paint(bone());
            c.turned(
                v(0.0, 1.0, 0.0),
                v(0.0, 0.7, 0.8),
                &[(0.0, 0.14), (0.1, 0.5), (0.34, 0.85), (0.3, 0.74), (0.14, 0.3)],
                16,
            );
        });
    }
    c.matte(rgb(0.07, 0.07, 0.07));
    for k in 0..4 {
        let z = -6.2 + k as f32 * 0.34;
        c.wire(&[v(8.0, G + 0.1, z), v(7.3, G + 0.1, z), v(7.0, 3.5, z), v(5.0, low + 0.2, z)], 0.11, 6);
    }
    lattice(c, v(-5.6, low, -6.0), 0.9, 0.4, 4.2, 5);
    aerial(c, v(-5.6, low + 4.2, -6.0), 1.8);
    lamp(c, v(-2.6, G, 7.4), 3.0);
    lamp(c, v(2.6, G, 7.4), 3.0);
    crate_(c, v(6.4, G, 6.6), 0.2, 1.0, rgb(0.29, 0.33, 0.22));
    done(finish())
}

/// The bunker: a cast pillbox half sunk in the ground, slits all round, bags on its roof.
pub(super) fn bunker(c: &mut Clay) -> Finish {
    pad(c, 3.2, 0.9);
    c.bevel = 0.1;
    let ring = |w: f32| oct([-w, w, -w, w], w * 0.56);
    c.paint(deep()).plan(G, 0.85, 0.12, &ring(2.85));
    c.stuff(Slot::Concrete, Vec3::splat(0.82), 0.4).plan(0.8, 1.45, 0.12, &ring(2.7));
    // The slit all round, posts across it.
    c.matte(rgb(0.02, 0.02, 0.02)).plan(1.4, 2.05, 0.0, &ring(2.3));
    c.stuff(Slot::Concrete, Vec3::splat(0.78), 0.4);
    for (k, p) in ring(2.4).into_iter().enumerate() {
        let q = ring(2.4)[(k + 1) % 8];
        for t in [0.0, 0.5] {
            let at = Vec2::from(p).lerp(Vec2::from(q), t);
            c.set(v(at.x, 1.72, at.y), turn(at.x.atan2(at.y), 0.0, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.42, 0.7, 0.5)));
        }
    }
    c.plan(2.0, 2.45, 0.5, &ring(2.65));
    c.paint(red());
    rim(c, &ring(2.62), 2.02, 0.12, 0.1);
    c.team().plan(2.43, 2.51, 0.03, &ring(1.95));
    c.stuff(Slot::Concrete, Vec3::splat(0.7), 0.4).plan(2.43, 2.56, 0.05, &ring(1.5));
    c.paint(deep()).turned(v(0.0, 2.5, -0.5), Vec3::Y, &[(0.0, 0.62), (0.18, 0.6), (0.24, 0.3), (0.25, 0.0)], 16);
    c.metal(rgb(0.2, 0.2, 0.2)).cuboid(v(0.0, 2.76, -0.5), v(0.5, 0.05, 0.08));
    c.set(v(-1.05, 2.45, 1.75), FLAT, |c| bags(c, Vec3::ZERO, 7, 61));
    for (x, yaw) in [(-1.55, 1.2), (1.6, 1.9)] {
        c.set(v(x, 2.45, 0.9), turn(yaw, 0.0, 0.0), |c| bags(c, Vec3::ZERO, 4, 67));
    }
    // The way in at the back, a periscope, an aerial.
    c.bevel = 0.05;
    c.set(v(0.0, 0.0, -2.75), turn(PI, 0.0, 0.0), |c| {
        c.paint(deep()).cuboid(v(0.0, 0.95, 0.1), v(1.5, 1.4, 0.5));
        c.paint(red()).cuboid(v(0.0, 0.9, 0.36), v(0.95, 1.15, 0.08));
    });
    c.paint(steel()).cuboid(v(1.1, 2.75, -1.1), v(0.24, 0.6, 0.3));
    c.glow().cuboid(v(1.1, 2.92, -0.94), v(0.16, 0.12, 0.06));
    aerial(c, v(-1.1, 2.45, -1.3), 1.6);
    done(finish())
}

/// The nuclear silo: the shaft's two doors drawn back from a missile, the gantry that serves it,
/// a control bunker and tanks.
pub(super) fn silo(c: &mut Clay) -> Finish {
    pad(c, 8.6, 1.3);
    drive(c, [-7.8, 1.0, 5.2, 8.3], 0.62);
    let shaft = v(1.6, 0.0, -0.6);
    // The collar: a cast ring with teeth, striped, the shaft dark inside.
    c.bevel = 0.07;
    c.stuff(Slot::Concrete, Vec3::splat(0.8), 0.4);
    c.turned(shaft + Vec3::Y * G, Vec3::Y, &[(0.0, 5.4), (0.6, 5.1), (0.7, 4.6), (0.7, 0.0)], 32);
    c.paint(deep());
    c.turned(shaft + Vec3::Y * 1.0, Vec3::Y, &[(0.0, 4.2), (0.7, 4.0), (0.9, 3.7), (0.9, 2.7), (0.0, 2.7)], 32);
    for k in 0..16 {
        let a = k as f32 * TAU / 16.0;
        c.paint(if k % 2 == 0 { red() } else { bone() });
        c.set(shaft + Vec3::Y * 1.0, turn(a, 0.0, 0.0), |c| {
            c.tapered(0.0, [-0.6, 0.6, 3.6, 4.3], 0.72, [-0.55, 0.55, 3.6, 4.08]);
        });
    }
    c.matte(rgb(0.025, 0.025, 0.025)).turned(shaft + Vec3::Y * 1.1, Vec3::Y, &[(0.0, 2.75), (0.05, 2.75)], 28);
    c.glow();
    for k in 0..8 {
        let a = (k as f32 + 0.5) * TAU / 8.0;
        c.set(shaft + Vec3::Y * 1.65, turn(a, 0.0, 0.0), |c| c.cuboid(v(0.0, 0.0, 2.68), v(0.7, 0.14, 0.08)));
    }
    // The missile, standing well out of the shaft.
    missile(c, shaft + Vec3::Y * 1.12, Vec3::Y, 9.4, 1.05, bone(), red());
    c.team().turned(shaft + Vec3::Y * 5.6, Vec3::Y, &[(0.0, 1.075), (0.9, 1.075)], 18);
    // The doors: half discs slid apart on rails.
    for s in [-1.0f32, 1.0] {
        c.metal(rgb(0.27, 0.26, 0.25));
        for z in [-2.0, 2.0] {
            c.cuboid(shaft + v(s * 4.4, 1.5, z), v(3.0, 0.2, 0.24));
        }
        let mut half: Vec<_> =
            (0..=8).map(|k| (k as f32 / 8.0 * PI).sin_cos()).map(|(x, z)| (s * x * 2.9, z * 2.9)).collect();
        if s < 0.0 {
            half.reverse();
        }
        c.set(shaft + v(s * 3.45, 1.62, 0.0), FLAT, |c| {
            c.paint(steel()).plan(0.0, 0.5, 0.18, &half);
            c.paint(red()).cuboid(v(s * 0.12, 0.42, 0.0), v(0.22, 0.24, 4.9));
            c.team().cuboid(v(s * 1.3, 0.5, 0.0), v(1.1, 0.07, 1.9));
        });
    }
    // The gantry: a red lattice with arms to the missile.
    let foot = shaft + v(0.0, 1.0, -4.0);
    c.paint(red());
    for (x, z) in [(-0.8, -0.8), (0.8, -0.8), (0.8, 0.8), (-0.8, 0.8)] {
        c.cuboid(foot + v(x, 4.4, z), v(0.24, 8.8, 0.24));
    }
    for k in 0..5 {
        let y = 1.0 + k as f32 * 1.75;
        c.paint(red());
        for side in 0..4 {
            c.set(foot + Vec3::Y * y, turn(side as f32 * PI / 2.0, 0.0, 0.0), |c| {
                c.cuboid(v(0.0, 0.0, 0.8), v(1.6, 0.14, 0.14));
                c.rod(v(-0.8, 0.0, 0.8), v(0.8, 1.6, 0.8), 0.06, 5);
            });
        }
        c.paint(deep()).cuboid(foot + v(0.0, y, 0.0), v(1.5, 0.08, 1.5));
    }
    for y in [4.4, 7.0] {
        c.paint(steel()).cuboid(foot + v(0.0, y, 1.8), v(0.7, 0.3, 2.2));
        c.paint(red()).cuboid(foot + v(0.0, y, 2.75), v(1.5, 0.4, 0.3));
    }
    c.glow().turned(foot + Vec3::Y * 8.85, Vec3::Y, &[(0.0, 0.2), (0.25, 0.16), (0.35, 0.0)], 9);
    c.matte(rgb(0.07, 0.07, 0.07));
    for s in [-0.3, 0.3] {
        c.wire(&[foot + v(s, 6.2, 0.8), foot + v(s, 5.2, 1.9), foot + v(s, 5.6, 3.0)], 0.07, 6);
    }
    // The control bunker and its tanks.
    let post = [-7.9, -4.4, -7.4, -1.4];
    let top = bastion(c, post, 0.7, G, 2.9, 0.2);
    wall(c, post, 1, |c, len| c.set(v(0.0, 0.0, -0.1), FLAT, |c| panes(c, -len * 0.3, len * 0.3, 2.1, 0.5, 4, 160)));
    wall(c, post, 0, |c, _| {
        door(c, 0.0, red());
        c.set(v(0.0, 0.0, 0.0), FLAT, |c| banner(c, 1.25, 0.8, 2.6, 0.6, 0.1));
    });
    wall(c, post, 3, |c, len| piers(c, len - 1.6, G, 2.5, 3));
    dish(c, v(-6.2, top, -5.6), 0.95, steel(), 0.9);
    chiller(c, v(-6.2, top, -2.8), v(1.6, 0.8, 1.4), brick());
    for (x, k) in [(-6.9, 0), (-4.6, 1)] {
        vessel(c, v(x, G, 1.7), 0.95, 2.4, if k == 0 { bone() * 0.8 } else { steel() }, red());
    }
    c.metal(rgb(0.34, 0.35, 0.33)).wire(&[v(-4.6, 0.9, 1.7), v(-3.4, 0.9, 1.7), v(-2.6, 0.9, 0.6)], 0.16, 8);
    stripes(c, -7.6, 0.8, 5.4, 0.4, red());
    flag(c, v(-7.9, G, 7.9), 5.4);
    lamp(c, v(7.6, G, 7.0), 3.4);
    lamp(c, v(2.2, G, 7.6), 3.0);
    for (x, z) in [(6.9, -6.8), (7.6, -6.2), (7.7, -7.2)] {
        barrel(c, x, z, red());
    }
    done(finish())
}
