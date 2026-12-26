//! The APA's buildings: heavy green-grey steel and concrete, leaning walls, thick buttresses,
//! cast round forms and long red banners.

use super::factory::{chiller, lamp, ventilator};
use super::kit::apa::*;
use super::kit::*;
use super::tanks::{hatch, turn, v};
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
pub(super) fn dome(c: &mut Clay, at: Vec3, r: f32, tint: Vec3) {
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
pub(super) fn horns(c: &mut Clay, at: Vec3, r: f32) {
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

/// The supply center: a tall store under a swept steel roof, a curved porch over the loading dock
/// before it, silos in pointed hats down its side, a weighbridge with a boom at the way in.
pub(super) fn supply_center(c: &mut Clay) -> Finish {
    pad(c, 7.8, 0.9);
    drive(c, [-7.1, 3.4, 1.7, 7.0], 0.62);

    // The store, piers between its windows.
    let store = [-6.7, 2.9, -6.7, -1.7];
    let mid = (store[0] + store[1]) / 2.0;
    c.bevel = 0.07;
    c.paint(deep()).plan(G - 0.02, G + 0.7, 0.06, &oct(grown(store, 0.2), 0.4));
    clad(c).plan(G, 4.7, 0.22, &oct(store, 0.35));
    c.paint(steel());
    rim(c, &oct(grown(store, -0.05), 0.35), 3.25, 0.24, 0.22);
    for (side, n) in [(0, 6), (1, 3), (2, 6), (3, 3)] {
        wall(c, store, side, |c, len| {
            let bay = (len - 0.4) / n as f32;
            c.bevel = 0.0;
            for k in 0..n {
                let x = (k as f32 + 0.5 - n as f32 / 2.0) * bay;
                c.set(v(x, 0.0, -0.16), FLAT, |c| {
                    panes(c, -0.5, 0.5, 4.0, 0.5, 3, 210 + 9 * side as u32 + k as u32);
                    c.paint(steel()).cuboid(v(0.0, 4.32, 0.12), v(1.15, 0.1, 0.34));
                });
                if side != 0 {
                    c.set(v(x, 0.0, -0.04), FLAT, |c| louvre(c, 0.0, 1.9, 0.95, 0.9));
                }
            }
            c.bevel = 0.07;
            c.paint(deep());
            for k in 0..=n {
                let x = (k as f32 - n as f32 / 2.0) * bay;
                c.tapered(G, [x - 0.2, x + 0.2, -0.3, 0.5], 4.6, [x - 0.16, x + 0.16, -0.4, 0.1]);
            }
        });
    }
    let eaves = grown(store, 0.62);
    let (y, h) = (4.75, 2.35);
    swept_roof(c, eaves, y, h, 3.0, 0.55);
    roof_cloth(c, eaves, y, h, 1.5);
    // A lantern astride the ridge lets the dust out.
    c.set(v(mid, y + h, (store[2] + store[3]) / 2.0), FLAT, |c| {
        c.paint(steel()).cuboid(v(0.0, -0.05, 0.0), v(2.1, 0.9, 1.0));
        for s in [0.0, PI] {
            c.set(Vec3::ZERO, turn(s, 0.0, 0.0), |c| {
                c.set(v(0.0, 0.0, 0.48), FLAT, |c| louvre(c, 0.0, 0.1, 1.7, 0.46));
            });
        }
        swept_roof(c, [-1.35, 1.35, -0.85, 0.85], 0.42, 0.55, 0.7, 0.4);
    });

    // The dock under its porch: three gates, goods waiting, bumpers along the edge.
    let dock = [-6.5, 2.7, -1.75, 1.45];
    c.stuff(Slot::Concrete, Vec3::splat(0.85), 0.4).tapered(G - 0.02, dock, G + 0.62, grown(dock, -0.03));
    c.matte(rgb(0.05, 0.05, 0.05));
    for k in 0..9 {
        c.cuboid(v(-6.0 + k as f32 * 1.02, G + 0.34, 1.5), v(0.3, 0.42, 0.16));
    }
    c.paint(red()).cuboid(v(mid, G + 0.6, 1.4), v(9.2, 0.1, 0.12));
    for (k, x) in [-3.05, 0.0, 3.05].into_iter().enumerate() {
        c.set(v(mid + x, 0.6, -1.78), FLAT, |c| gate(c, 0.0, 1.9, 2.0, deep(), if k == 1 { red() } else { brick() }));
    }
    let fall = |t: f32| {
        // Steep where it leaves the wall, flat at the eave, its lip turned up.
        let (z, drop) = (-1.75 + 4.5 * t, 1.0 - (1.0 - t).powf(1.9));
        (z, 4.05 - 0.98 * drop + 0.16 * t.powi(8))
    };
    let porch = |u: f32, t: f32, up: f32| {
        let ((z, y), x) = (fall(t), (u - 0.5) * 2.0);
        v(mid + x * (4.75 + 0.18 * t), y + up + 0.42 * x.abs().powi(9) * t.powi(3), z + 0.15 * x.abs().powi(9) * t)
    };
    c.stuff(Slot::Hull, Vec3::splat(1.3), 0.4);
    c.sheet((20, 8), 0.14, |u, t| porch(u, t, 0.0));
    c.bevel = 0.0;
    c.paint(deep() * 1.35);
    for k in 1..18 {
        let u = k as f32 / 18.0;
        if (u - 0.5).abs() > 0.16 {
            let line: Vec<_> = (0..=4).map(|i| porch(u, i as f32 / 4.0, 0.1)).collect();
            strap(c, &line, Vec3::X, 0.09, 0.09);
        }
    }
    c.team().sheet((4, 8), 0.06, |u, t| porch(0.345 + 0.31 * u, 0.02 + 0.94 * t, 0.12));
    c.paint(bone());
    for u in [0.335, 0.665] {
        let line: Vec<_> = (0..=5).map(|i| porch(u, i as f32 / 5.0 * 0.97, 0.13)).collect();
        strap(c, &line, Vec3::X, 0.16, 0.1);
    }
    c.bevel = 0.05;
    c.paint(steel());
    for u in [0.0, 1.0] {
        let line: Vec<_> = (0..=6).map(|i| porch(u, i as f32 / 6.0, 0.08)).collect();
        strap(c, &line, Vec3::X, 0.24, 0.2);
    }
    let lip: Vec<_> = (0..=14).map(|k| porch(k as f32 / 14.0, 1.0, 0.04)).collect();
    strap(c, &lip, Vec3::Z, 0.2, 0.2);
    // Its posts, each with an arm to either side, and lamps between them.
    for k in 0..4 {
        let x = mid + (k as f32 - 1.5) * 2.75;
        c.paint(red());
        c.turned(v(x, G, 1.95), Vec3::Y, &[(0.0, 0.3), (0.3, 0.28), (0.32, 0.17), (2.62, 0.15)], 12);
        c.paint(deep());
        c.turned(v(x, G, 1.95), Vec3::Y, &[(0.0, 0.42), (0.42, 0.38), (0.45, 0.3)], 8);
        c.cuboid(v(x, 2.92, 1.95), v(0.5, 0.18, 0.5));
        for s in [-1.0, 1.0] {
            strap(c, &[v(x, 2.3, 1.95), v(x + s * 0.55, 2.72, 1.95), v(x + s * 0.8, 3.02, 1.95)], Vec3::Z, 0.18, 0.14);
        }
        strap(c, &[v(x, 3.0, 2.6), v(x, 3.1, 1.2), v(x, 3.45, -0.6)], Vec3::X, 0.2, 0.18);
    }
    c.glow();
    for k in 0..3 {
        c.cuboid(v(mid + (k as f32 - 1.0) * 2.75, 3.0, 1.3), v(1.2, 0.07, 0.18));
    }
    let (olive, wood) = (rgb(0.29, 0.33, 0.22), rgb(0.42, 0.34, 0.22));
    for (k, (x, z, y, s)) in [
        (-6.0, 0.6, 0.0, 0.95),
        (-5.0, 0.75, 0.0, 0.8),
        (-5.6, 0.65, 0.86, 0.75),
        (-3.3, 0.8, 0.0, 0.85),
        (-0.6, 0.6, 0.0, 0.9),
        (0.35, 0.75, 0.0, 0.75),
        (2.05, 0.4, 0.0, 0.9),
    ]
    .into_iter()
    .enumerate()
    {
        crate_(
            c,
            v(x, G + 0.62 + y, z),
            0.2 * (scatter(90 + k as u32) - 0.5),
            s,
            if k % 3 == 0 { wood } else { olive },
        );
    }
    bags(c, v(-2.6, G + 0.62, 0.9), 4, 71);
    c.stuff(Slot::Concrete, Vec3::splat(0.75), 0.3);
    for k in 0..3 {
        c.cuboid(v(2.95 + k as f32 * 0.3, G + 0.27 - k as f32 * 0.1, 0.7), v(0.3, 0.6 - k as f32 * 0.2, 1.2));
    }

    // Silos down the right: ringed drums under pointed hats, a walk and an auger over them.
    for (k, z) in [-5.6, -2.85, -0.1].into_iter().enumerate() {
        let at = v(5.75, G, z);
        c.paint(if k == 1 { brick() } else { steel() });
        c.turned(at, Vec3::Y, &[(0.0, 1.32), (0.4, 1.3), (0.45, 1.18), (4.5, 1.18)], 20);
        c.paint(deep());
        for y in [0.95, 1.75, 3.45, 4.2] {
            hoop(c, at + Vec3::Y * y, Vec3::Y, 1.25, 0.12);
        }
        c.paint(red()).turned(at + Vec3::Y * 2.35, Vec3::Y, &[(0.0, 1.21), (0.6, 1.21)], 20);
        c.stuff(Slot::Hull, Vec3::splat(1.3), 0.4);
        let hat = [(-0.1, 1.42), (0.0, 1.52), (0.12, 1.42), (0.45, 0.95), (0.95, 0.45), (1.3, 0.16), (1.35, 0.0)];
        c.turned(at + Vec3::Y * 4.5, Vec3::Y, &hat, 20);
        c.bevel = 0.0;
        c.paint(deep() * 1.35);
        for j in 0..10 {
            let a = (j as f32 + 0.5) * TAU / 10.0;
            let p = |r: f32, y: f32| at + v(a.sin() * r, 4.52 + y, a.cos() * r);
            strap(c, &[p(1.5, 0.04), p(0.95, 0.47), p(0.45, 0.97)], v(a.cos(), 0.0, -a.sin()), 0.08, 0.08);
        }
        c.bevel = 0.05;
        c.paint(red()).lump(at + Vec3::Y * 5.92, FLAT, v(0.36, 0.42, 0.36), 10);
        c.metal(rgb(0.28, 0.28, 0.28));
        for s in [-0.16, 0.16] {
            c.rod(at + v(1.3, 0.3, s), at + v(1.3, 4.6, s), 0.035, 5);
        }
        if !c.far {
            for j in 0..11 {
                let y = 0.5 + j as f32 * 0.38;
                c.rod(at + v(1.3, y, -0.16), at + v(1.3, y, 0.16), 0.025, 4);
            }
        }
        // A spout low down toward the drive.
        c.paint(deep());
        c.turned(at + v(-1.05, 0.95, 0.0), v(-1.0, -0.5, 0.0), &[(0.0, 0.3), (0.5, 0.18), (0.75, 0.18)], 10);
    }
    c.paint(red());
    c.turned(v(2.6, 3.9, -2.85), v(3.0, 2.0, 0.0), &[(0.0, 0.24), (3.5, 0.24)], 12);
    c.paint(deep());
    for t in [0.3, 1.7, 3.1] {
        hoop(c, v(2.6, 3.9, -2.85) + v(3.0, 2.0, 0.0).normalize() * t, v(3.0, 2.0, 0.0), 0.31, 0.14);
    }

    // The weighbridge: a glazed hut under a small roof of the same kind, plates in the ground.
    let hut = [4.35, 6.75, 3.3, 5.7];
    c.bevel = 0.06;
    c.paint(deep()).plan(G - 0.02, G + 0.45, 0.05, &oct(grown(hut, 0.14), 0.35));
    clad(c).plan(G, 2.75, 0.1, &oct(hut, 0.3));
    for side in 0..4 {
        wall(c, hut, side, |c, _| {
            c.set(v(0.0, 0.0, -0.05), FLAT, |c| {
                if side == 0 {
                    door(c, 0.55, red());
                    panes(c, -0.95, -0.15, 1.9, 0.7, 1, 121);
                } else {
                    panes(c, -0.8, 0.8, 1.9, 0.7, 3, 121 + side as u32);
                }
                c.paint(steel()).cuboid(v(0.0, 2.45, 0.06), v(2.1, 0.14, 0.2));
            });
        });
    }
    swept_roof(c, grown(hut, 0.5), 2.85, 1.15, 0.35, 0.42);
    horns(c, v(5.55, 4.4, 4.5), 0.3);
    aerial(c, v(6.4, 3.1, 3.5), 2.2);
    c.metal(rgb(0.24, 0.245, 0.24)).cuboid(v(2.3, G + 0.05, 4.5), v(2.4, 0.06, 3.0));
    c.paint(bone());
    for x in [1.05, 3.55] {
        c.cuboid(v(x, G + 0.09, 4.5), v(0.14, 0.12, 3.1));
    }
    // The boom, up.
    let post = v(3.95, G, 6.55);
    c.paint(deep()).cuboid(post + Vec3::Y * 0.5, v(0.4, 1.0, 0.45));
    let along = v(-1.0, 0.62, 0.0).normalize();
    for k in 0..6 {
        c.paint(if k % 2 == 0 { red() } else { bone() });
        let at = post + Vec3::Y * 0.95 + along * (k as f32 * 0.58 - 0.4);
        c.rod(at, at + along * 0.58, 0.075, 6);
    }
    c.paint(deep()).cuboid(post + v(0.4, 0.72, 0.0), v(0.35, 0.35, 0.35));

    // The yard: a stack of boxes, drums, a hand cart, stripes where lorries stop.
    stripes(c, -6.8, 0.8, 6.7, 0.4, red());
    container(c, v(-6.3, G, 4.6), 0.0, 3.0, rgb(0.42, 0.17, 0.11));
    container(c, v(-6.25, G + 1.52, 4.3), 0.06, 2.4, olive);
    for (x, z, t) in [(-4.9, 5.7, red()), (-4.2, 5.85, steel()), (-4.6, 5.1, olive)] {
        barrel(c, x, z, t);
    }
    crate_(c, v(5.2, G, 6.75), 0.2, 0.85, olive);
    c.set(v(-2.2, G, 3.4), turn(0.5, 0.0, 0.0), |c| {
        c.matte(wood).cuboid(v(0.0, 0.45, 0.0), v(1.0, 0.1, 1.6));
        c.metal(rgb(0.2, 0.2, 0.2));
        for x in [-0.42, 0.42] {
            c.wire(&[v(x, 0.45, -0.8), v(x, 1.1, -1.15)], 0.04, 5);
            c.turned(v(x - 0.05, 0.24, 0.3), Vec3::X, &[(0.0, 0.24), (0.1, 0.24)], 12);
            c.rod(v(x, 0.0, -0.5), v(x, 0.42, -0.5), 0.04, 5);
        }
        c.rod(v(-0.42, 1.1, -1.15), v(0.42, 1.1, -1.15), 0.04, 5);
        bags(c, v(-0.2, 0.5, 0.1), 2, 73);
    });
    lamp(c, v(-7.1, G, 1.9), 3.0);
    flag(c, v(3.9, G, 2.75), 6.0);
    done(finish())
}

/// A band of the owner's colour, `half` either way of the middle, down both long slopes of the
/// `swept_roof` over `r`, a bone batten along its edges.
fn roof_cloth(c: &mut Clay, r: [f32; 4], y: f32, h: f32, half: f32) {
    let wz = (r[3] - r[2]) / 2.0;
    let line = [(wz - 0.05, y + 0.02), (wz * 0.55, y + h * 0.33), (0.2, y + h - 0.04)];
    c.set(v((r[0] + r[1]) / 2.0, 0.0, (r[2] + r[3]) / 2.0), FLAT, |c| {
        for yaw in [0.0, PI] {
            c.set(Vec3::ZERO, turn(yaw, 0.0, 0.0), |c| {
                for s in line.windows(2) {
                    let ((z0, y0), (z1, y1)) = (s[0], s[1]);
                    let slope = |a: f32, b: f32, up: f32| {
                        [v(b, y1 + up, z1), v(a, y1 + up, z1), v(a, y0 + up, z0), v(b, y0 + up, z0)]
                    };
                    c.team();
                    sheet(c, slope(-half, half, 0.1), 0.09);
                    c.paint(bone());
                    for x in [-half - 0.12, half + 0.12] {
                        sheet(c, slope(x - 0.08, x + 0.08, 0.12), 0.12);
                    }
                }
            });
        }
    });
}

/// A roof of two pitches over `r`, its eaves at `y` and far out, its ridge `2 * ridge` long and
/// `h` higher: seams down it, heavy hips whose feet turn up, a beam along the ridge.
fn swept_roof(c: &mut Clay, r: [f32; 4], y: f32, h: f32, ridge: f32, seam: f32) {
    let (mx, mz) = ((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0);
    let (wx, wz) = ((r[1] - r[0]) / 2.0, (r[3] - r[2]) / 2.0);
    let top = [ridge, 0.16];
    let mid = [ridge + (wx - ridge) * 0.55, wz * 0.55];
    // The corners of the eave, the bend and the ridge.
    let tiers = [([wx, wz], y), (mid, y + h * 0.33), (top, y + h)];
    let rect = |[x, z]: [f32; 2]| [mx - x, mx + x, mz - z, mz + z];
    c.bevel = 0.05;
    c.paint(deep()).tapered(y - 0.2, rect([wx - 0.12, wz - 0.12]), y, rect([wx, wz]));
    for w in tiers.windows(2) {
        c.stuff(Slot::Hull, Vec3::splat(1.3), 0.4).tapered(w[0].1, rect(w[0].0), w[1].1, rect(w[1].0));
    }
    for w in tiers.windows(2) {
        let ((lo, y0), (hi, y1)) = (w[0], w[1]);
        c.paint(deep() * 1.35);
        c.bevel = 0.0;
        // Seams on the four slopes, each stopping where a hip does.
        for (long, across) in [(0, 1), (1, 0)] {
            let n = (lo[long] / seam) as i32;
            for k in -n..=n {
                let x = k as f32 * seam;
                let t = ((lo[long] - x.abs()) / (lo[long] - hi[long]).max(1e-3)).min(1.0);
                if t < 0.15 {
                    continue;
                }
                for s in [-1.0, 1.0] {
                    let at = |t: f32| {
                        let out = s * (lo[across] + (hi[across] - lo[across]) * t);
                        let (px, pz) = if long == 0 { (x, out) } else { (out, x) };
                        v(mx + px, y0 + (y1 - y0) * t + 0.02, mz + pz)
                    };
                    let wide = if long == 0 { Vec3::X } else { Vec3::Z };
                    strap(c, &[at(0.0), at(t)], wide, 0.09, 0.09);
                }
            }
        }
        c.bevel = 0.05;
        c.paint(steel());
        for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let at = |p: [f32; 2], y: f32| v(mx + sx * p[0], y + 0.05, mz + sz * p[1]);
            let (foot, head, out) = (at(lo, y0), at(hi, y1), v(sx, 0.0, sz).normalize());
            let wide = v(-sz, 0.0, sx).normalize();
            strap(c, &[foot, head], wide, seam * 0.42, 0.2);
            if y0 == y {
                strap(
                    c,
                    &[foot - Vec3::Y * 0.02, foot + out * seam * 0.6 + Vec3::Y * seam * 0.32],
                    wide,
                    seam * 0.42,
                    0.2,
                );
            }
        }
    }
    c.paint(deep()).cuboid(v(mx, y + h + 0.1, mz), v(2.0 * ridge + 0.5, 0.34, 0.42));
    c.paint(steel());
    for s in [-1.0, 1.0] {
        let end = mx + s * (ridge + 0.2);
        c.slab(
            end - 0.16,
            end + 0.16,
            &[(mz - 0.3, y + h - 0.1), (mz + 0.3, y + h - 0.1), (mz + 0.24, y + h + 0.6), (mz - 0.24, y + h + 0.6)],
        );
    }
}

/// Where soldiers are drilled: a long two-storey hall under a swept steel roof, a gatehouse
/// with banners before it, a watchtower at one end, and a walled yard with its obstacles.
pub(super) fn barracks(c: &mut Clay) -> Finish {
    pad(c, 6.5, 0.8);
    drive(c, [-4.3, 4.3, 0.7, 6.3], 0.68);

    // The hall, leaning in, piers between its windows.
    let hall = [-5.35, 5.35, -5.6, -1.5];
    c.bevel = 0.07;
    c.paint(deep()).plan(G - 0.02, G + 0.7, 0.06, &oct(grown(hall, 0.2), 0.4));
    clad(c).plan(G, 4.0, 0.22, &oct(hall, 0.35));
    c.paint(steel());
    rim(c, &oct(grown(hall, -0.02), 0.35), 2.3, 0.26, 0.22);
    for (side, n) in [(0, 7), (1, 3), (2, 7), (3, 3)] {
        wall(c, hall, side, |c, len| {
            let bay = (len - 0.4) / n as f32;
            for k in 0..n {
                let x = (k as f32 + 0.5 - n as f32 / 2.0) * bay;
                if side == 0 && x.abs() < 1.8 {
                    continue;
                }
                for (y, h, d) in [(1.62, 0.62, 0.0), (3.1, 0.55, -0.13)] {
                    c.set(v(x, 0.0, d), FLAT, |c| {
                        panes(c, -0.42, 0.42, y, h, 2, 130 + 9 * side as u32 + k as u32 + y as u32);
                        c.paint(steel()).cuboid(v(0.0, y + h / 2.0 + 0.06, 0.12), v(1.0, 0.1, 0.34));
                    });
                }
            }
            c.paint(deep());
            for k in 0..=n {
                let x = (k as f32 - n as f32 / 2.0) * bay;
                if side == 0 && x.abs() < 1.6 {
                    continue;
                }
                c.tapered(G, [x - 0.2, x + 0.2, -0.3, 0.5], 3.9, [x - 0.16, x + 0.16, -0.4, 0.1]);
            }
        });
    }
    swept_roof(c, grown(hall, 0.62), 4.05, 2.15, 3.3, 0.55);
    // The owner's colour over the middle of both slopes, ventilators and dormers beside it.
    c.set(v(0.0, 0.0, (hall[2] + hall[3]) / 2.0), FLAT, |c| {
        for s in [-1.0, 1.0] {
            c.set(Vec3::ZERO, turn(if s > 0.0 { 0.0 } else { PI }, 0.0, 0.0), |c| {
                let slope = |x0: f32, x1: f32, lift: f32, (z0, y0): (f32, f32), (z1, y1): (f32, f32)| {
                    [v(x1, y1 + lift, z1), v(x0, y1 + lift, z1), v(x0, y0 + lift, z0), v(x1, y0 + lift, z0)]
                };
                let (eave, bend, ridge) = ((2.62, 4.07), (1.47, 4.76), (0.2, 6.16));
                c.team();
                sheet(c, slope(-1.38, 1.38, 0.1, eave, bend), 0.09);
                sheet(c, slope(-1.38, 1.38, 0.1, bend, ridge), 0.09);
                c.paint(bone());
                for x in [-1.5, 1.5] {
                    sheet(c, slope(x - 0.08, x + 0.08, 0.12, eave, bend), 0.12);
                    sheet(c, slope(x - 0.08, x + 0.08, 0.12, bend, ridge), 0.12);
                }
                for x in [-2.75, 2.75] {
                    c.paint(steel()).cuboid(v(x, 4.95, 1.3), v(0.95, 0.75, 1.1));
                    c.set(v(x, 5.36, 1.32), FLAT, |c| {
                        c.paint(deep()).tapered(0.0, [-0.62, 0.62, -0.7, 0.72], 0.3, [-0.2, 0.2, -0.7, 0.55]);
                    });
                    c.set(v(x, 0.0, 1.86), FLAT, |c| louvre(c, 0.0, 4.98, 0.7, 0.46));
                }
            });
        }
    });
    // A stove chimney through the back.
    stack(c, v(-4.1, 4.2, -4.4), 0.26, 2.5, steel(), red());

    // The gatehouse, its door deep between two buttresses under a heavy lintel.
    let house = [-1.7, 1.7, -2.0, 0.35];
    let top = bastion(c, house, 0.35, G, 4.35, 0.18);
    wall(c, house, 0, |c, _| {
        gate(c, 0.0, 1.5, 2.1, deep(), red());
        c.paint(steel()).tapered(2.8, [-1.35, 1.35, -0.1, 0.95], 3.0, [-1.25, 1.25, -0.1, 0.8]);
        c.paint(bone()).cuboid(v(0.0, 3.55, -0.06), v(1.9, 0.56, 0.2));
        c.paint(red()).cuboid(v(0.0, 3.55, -0.02), v(1.6, 0.24, 0.22));
        c.stuff(Slot::Concrete, Vec3::splat(0.85), 0.2);
        c.cuboid(v(0.0, G + 0.08, 0.75), v(2.3, 0.18, 1.0));
        c.cuboid(v(0.0, G + 0.03, 1.15), v(2.9, 0.12, 1.1));
    });
    for s in [-1.0, 1.0] {
        c.set(v(s * 1.62, 0.0, 0.3), turn(s * 0.0, 0.0, 0.0), |c| {
            c.paint(deep()).tapered(G, [-0.34, 0.34, -0.5, 0.62], 3.7, [-0.27, 0.27, -0.5, 0.2]);
            c.paint(steel()).cuboid(v(0.0, 3.78, -0.08), v(0.72, 0.2, 0.8));
        });
        // Long banners down the hall on both sides of it.
        c.set(v(s * 2.62, 0.0, -1.18), FLAT, |c| banner(c, 0.0, 0.95, 3.75, 0.92, 0.12));
        lamp(c, v(s * 2.2, G, 1.3), 2.1);
    }
    c.set(v(0.0, top, -0.7), FLAT, |c| {
        ventilator(c, v(-0.7, 0.0, 0.0), 0.42, steel());
        hatch(c, v(0.6, 0.0, 0.2), 0.3, steel());
    });

    // The watchtower: a leaning shaft, a glazed cabin on brackets, a roof like the hall's.
    let shaft = [4.15, 5.85, -0.85, 0.85];
    c.bevel = 0.06;
    c.paint(deep()).plan(G - 0.02, G + 0.6, 0.05, &oct(grown(shaft, 0.16), 0.3));
    clad(c).plan(G, 5.7, 0.26, &oct(shaft, 0.3));
    c.paint(steel());
    for y in [2.2, 4.1] {
        rim(c, &oct(grown(shaft, 0.02 - 0.05 * y), 0.3), y, 0.2, 0.2);
    }
    for side in 0..4 {
        wall(c, shaft, side, |c, _| {
            c.paint(deep());
            for x in [-0.42, 0.42] {
                c.slab(x - 0.09, x + 0.09, &[(-0.3, 4.75), (-0.2, 4.75), (0.42, 5.6), (0.42, 5.75), (-0.3, 5.75)]);
            }
            if side != 3 {
                c.set(v(0.0, 0.0, -0.14), FLAT, |c| panes(c, -0.2, 0.2, 3.15, 0.7, 1, 170 + side as u32));
            }
        });
    }
    let cabin = grown(shaft, 0.3);
    c.paint(steel()).plan(5.7, 6.35, 0.0, &oct(cabin, 0.35));
    c.paint(rgb(0.10, 0.13, 0.15)).plan(6.3, 6.95, 0.0, &oct(grown(cabin, -0.18), 0.35));
    c.paint(deep());
    for (x, z) in oct(grown(cabin, -0.12), 0.35) {
        c.rod(v(x, 6.3, z), v(x, 7.0, z), 0.07, 6);
    }
    c.glow().cuboid(v(5.0, 6.62, 0.0), v(1.6, 0.16, 1.92));
    swept_roof(c, grown(cabin, 0.38), 7.0, 0.95, 0.25, 0.42);
    horns(c, v(5.0, 8.35, 0.0), 0.42);
    c.metal(rgb(0.3, 0.3, 0.3)).rod(v(5.0, 7.9, 0.0), v(5.0, 8.35, 0.0), 0.07, 6);
    c.set(v(4.15, 6.4, 1.2), turn(-0.35, 0.35, 0.0), |c| {
        c.paint(deep()).turned(
            v(0.0, 0.12, -0.2),
            Vec3::Z,
            &[(0.0, 0.14), (0.1, 0.25), (0.42, 0.27), (0.42, 0.22)],
            14,
        );
        c.glow().turned(v(0.0, 0.12, 0.17), Vec3::Z, &[(0.0, 0.23), (0.03, 0.15)], 14);
    });
    c.metal(rgb(0.22, 0.22, 0.22));
    c.set(v(4.12, 0.0, 0.0), FLAT, |c| {
        for s in [-0.22, 0.22] {
            c.rod(v(-0.12, G, s), v(0.12, 5.6, s), 0.035, 5);
        }
        if !c.far {
            for k in 0..14 {
                let t = (k as f32 + 0.5) / 14.0;
                let at = v(-0.12 + 0.24 * t, G + 5.28 * t, 0.0);
                c.rod(at - Vec3::Z * 0.22, at + Vec3::Z * 0.22, 0.025, 4);
            }
        }
    });

    // A low wall round the yard, posts along it, a taller pair with lamps at the way in.
    let run = |c: &mut Clay, a: Vec3, b: Vec3| {
        let (mid, d) = ((a + b) / 2.0, b - a);
        c.set(mid, turn((-d.z).atan2(d.x), 0.0, 0.0), |c| {
            c.bevel = 0.05;
            c.stuff(Slot::Concrete, Vec3::splat(0.82), 0.25);
            c.tapered(
                G,
                [-d.length() / 2.0, d.length() / 2.0, -0.2, 0.2],
                G + 0.75,
                [-d.length() / 2.0, d.length() / 2.0, -0.13, 0.13],
            );
            c.paint(steel()).cuboid(v(0.0, G + 0.8, 0.0), v(d.length() + 0.1, 0.12, 0.36));
            let n = (d.length() / 1.5).round().max(1.0);
            c.paint(deep());
            for k in 0..=n as i32 {
                let x = (k as f32 / n - 0.5) * d.length();
                c.tapered(G, [x - 0.19, x + 0.19, -0.27, 0.27], G + 1.05, [x - 0.14, x + 0.14, -0.2, 0.2]);
            }
        });
    };
    run(c, v(-5.95, 0.0, -0.3), v(-5.95, 0.0, 5.95));
    run(c, v(-5.95, 0.0, 5.95), v(-1.9, 0.0, 5.95));
    run(c, v(1.9, 0.0, 5.95), v(5.95, 0.0, 5.95));
    run(c, v(5.95, 0.0, 5.95), v(5.95, 0.0, 1.5));
    for s in [-1.0, 1.0] {
        c.bevel = 0.06;
        c.paint(steel()).tapered(
            G,
            [s * 1.7 - 0.36, s * 1.7 + 0.36, 5.55, 6.3],
            G + 1.9,
            [s * 1.7 - 0.27, s * 1.7 + 0.27, 5.65, 6.2],
        );
        c.paint(red()).cuboid(v(s * 1.7, G + 1.35, 5.925), v(0.68, 0.2, 0.7));
        c.paint(deep()).cuboid(v(s * 1.7, G + 1.98, 5.925), v(0.78, 0.18, 0.78));
        c.glow().cuboid(v(s * 1.7, G + 2.17, 5.925), v(0.3, 0.22, 0.3));
        c.paint(deep()).tapered(
            G + 2.27,
            [s * 1.7 - 0.3, s * 1.7 + 0.3, 5.625, 6.225],
            G + 2.48,
            [s * 1.7 - 0.06, s * 1.7 + 0.06, 5.86, 5.98],
        );
    }

    // Drill marks in rows before the door.
    c.set(v(0.0, G + 0.04, 3.4), FLAT, |c| {
        c.paint(bone());
        for r in 0..3 {
            for k in 0..5 {
                let (x, z) = (-1.6 + k as f32 * 0.8, -0.9 + r as f32 * 0.95);
                c.mark(&[(x - 0.12, z - 0.12), (x + 0.12, z - 0.12), (x + 0.12, z + 0.12), (x - 0.12, z + 0.12)]);
            }
        }
        for x in [-2.35, 2.35] {
            c.mark(&[(x - 0.06, -1.5), (x + 0.06, -1.5), (x + 0.06, 2.1), (x - 0.06, 2.1)]);
        }
    });
    // Obstacles down the left: a plank wall with ropes, a beam on trestles, a frame with a net.
    let timber = rgb(0.40, 0.29, 0.18);
    c.set(v(-4.15, G, 1.0), FLAT, |c| {
        for k in 0..6 {
            c.matte(timber * (0.85 + 0.25 * scatter(40 + k)));
            c.cuboid(v(0.0, 0.2 + k as f32 * 0.32, 0.0), v(2.0, 0.29, 0.12));
        }
        c.matte(timber * 0.7);
        for x in [-0.9, 0.9] {
            c.cuboid(v(x, 1.05, -0.1), v(0.16, 2.1, 0.14));
            c.rod(v(x, 1.7, -0.12), v(x, 0.0, -0.85), 0.06, 5);
        }
        c.matte(rgb(0.66, 0.58, 0.42));
        for x in [-0.45, 0.4] {
            c.wire(&[v(x, 1.98, -0.1), v(x, 2.02, 0.09), v(x + 0.03, 1.1, 0.12), v(x, 0.05, 0.16)], 0.035, 5);
        }
    });
    c.set(v(-4.15, G, 2.45), FLAT, |c| {
        c.matte(timber).cuboid(v(0.0, 0.72, 0.0), v(2.3, 0.16, 0.2));
        c.matte(timber * 0.7);
        for x in [-0.85, 0.85] {
            for z in [-0.35, 0.35] {
                c.rod(v(x, 0.7, 0.0), v(x, 0.0, z), 0.055, 5);
            }
        }
    });
    c.set(v(-4.15, G, 4.1), FLAT, |c| {
        c.metal(rgb(0.32, 0.31, 0.29));
        for x in [-1.05, 1.05] {
            c.wire(&[v(x, 0.0, -0.75), v(x, 1.75, 0.0), v(x, 0.0, 0.75)], 0.06, 6);
        }
        c.rod(v(-1.15, 1.75, 0.0), v(1.15, 1.75, 0.0), 0.07, 6);
        c.matte(rgb(0.60, 0.53, 0.38));
        for s in [-1.0, 1.0] {
            for k in 1..6 {
                let t = k as f32 / 6.0;
                c.rod(v(-1.05, 1.75 * t, s * 0.75 * (1.0 - t)), v(1.05, 1.75 * t, s * 0.75 * (1.0 - t)), 0.028, 4);
            }
            for k in 0..7 {
                let x = -0.9 + k as f32 * 0.3;
                c.rod(v(x, 1.75, 0.0), v(x, 0.1, s * 0.7), 0.028, 4);
            }
        }
    });
    // Down the right: straw men to stab at, a rack of rifles, stores, the flag.
    for k in 0..3 {
        let at = v(5.05, G, 2.1 + k as f32 * 1.05);
        c.matte(timber * 0.8).rod(at, at + v(0.0, 1.75, 0.0), 0.07, 6);
        c.rod(at + v(0.0, 1.32, -0.42), at + v(0.0, 1.32, 0.42), 0.05, 6);
        c.matte(rgb(0.60, 0.50, 0.30));
        let ring = |y: f32, x: f32, z: f32| (at + v(-0.02, y, 0.0), Vec3::X * x, Vec3::Z * z);
        c.skin(
            &[
                ring(0.62, 0.1, 0.13),
                ring(0.72, 0.17, 0.2),
                ring(1.0, 0.15, 0.19),
                ring(1.3, 0.18, 0.27),
                ring(1.42, 0.08, 0.1),
            ],
            9,
            2.4,
            |_, _| 1.0,
        );
        c.lump(at + v(0.0, 1.62, 0.0), FLAT, v(0.3, 0.36, 0.3), 8);
        c.matte(red()).turned(at + v(-0.02, 1.02, 0.0), Vec3::Y, &[(0.0, 0.2), (0.09, 0.2)], 9);
    }
    c.set(v(3.3, G, 1.25), turn(0.0, 0.0, 0.0), |c| {
        c.matte(timber * 0.8);
        c.cuboid(v(0.0, 0.12, 0.0), v(1.5, 0.12, 0.45));
        c.cuboid(v(0.0, 0.85, -0.12), v(1.5, 0.1, 0.1));
        for x in [-0.72, 0.72] {
            c.cuboid(v(x, 0.5, -0.12), v(0.1, 1.0, 0.12));
        }
        c.metal(rgb(0.12, 0.12, 0.12));
        for k in 0..5 {
            let x = -0.52 + k as f32 * 0.26;
            c.rod(v(x, 0.15, 0.12), v(x, 1.3, -0.14), 0.035, 5);
            c.cuboid(v(x, 0.62, 0.02), v(0.05, 0.42, 0.14));
        }
    });
    crate_(c, v(5.3, G, 5.2), 0.1, 0.8, rgb(0.29, 0.33, 0.22));
    crate_(c, v(4.4, G, 5.3), -0.15, 0.65, rgb(0.29, 0.33, 0.22));
    bags(c, v(-3.3, G, 6.35), 4, 31);
    bags(c, v(2.3, G, 6.35), 4, 37);
    flag(c, v(2.85, G, 5.35), 5.2);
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
        c.rotary(at, Some((hub, trunnion)), |c| {
            for k in 0..6 {
                let a = k as f32 * TAU / 6.0;
                let o = v(a.sin() * 0.15, a.cos() * 0.15, 0.0);
                c.rod(at + o, at + o + v(0.0, 0.0, 1.95), 0.05, 5);
            }
        });
        c.muzzle(at + Vec3::Z * 1.95);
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

/// The airfield: four shelters sunk in one bank of earth behind heavy portals, blast doors run
/// back between them, a control tower under two swept roofs, the runway in front.
pub(super) fn airfield(c: &mut Clay) -> Finish {
    apron(c, [-12.6, 12.6, -8.3, 8.3], 0.8);
    runway(c, [-11.9, 11.9, 3.6, 7.4], bone());
    drive(c, [-12.1, 6.4, -3.0, 3.0], 0.6);
    // Where the rules' stands are: a plane's tail is in the vault, its nose out.
    let bays = [0, 1, 2, 3].map(|k| -10.0 + 4.7 * k as f32);
    let (half, n) = (2.35, 12);
    // Steep at the foot, so that wings fit under it.
    let vault = |k: usize, w: f32, h: f32| {
        let (s, x) = (k as f32 / n as f32 * PI).sin_cos();
        (x.signum() * x.abs().powf(0.55) * w, s.abs().powf(0.75) * h)
    };
    // The bank: earth over all four, dipping between them, down to the ground at its back.
    let (left, right) = (bays[0] - half - 0.05, bays[3] + half + 0.05);
    let bank = |x: f32, z: f32| {
        let near = bays.into_iter().map(|b| ((x - b) / half).abs()).fold(f32::MAX, f32::min).min(1.0);
        let over = 2.95 + 0.72 * (near * PI / 2.0).cos().max(0.0).powf(0.8);
        let back = ((z + 8.15) / 1.9).clamp(0.0, 1.0);
        let ends = ((x - left).min(right - x) / 1.0).clamp(0.0, 1.0);
        let lumpy = 0.07 * (x * 1.9 + z * 1.3).sin() + 0.05 * (x * 3.7 - z * 2.9).cos();
        G + 0.05 + (over + lumpy) * (back * (2.0 - back)).powf(0.8) * (0.62 + 0.38 * ends)
    };
    c.matte(rgb(0.25, 0.22, 0.13));
    c.sheet((56, 10), 0.1, |u, t| {
        let (x, z) = (left + (right - left) * u, -8.15 + 4.75 * t);
        v(x, bank(x, z), z)
    });
    c.bevel = 0.06;
    for x in [left, right] {
        c.stuff(Slot::Concrete, Vec3::splat(0.75), 0.3);
        let s = if x < 0.0 { 0.16 } else { -0.16 };
        c.slab(x - 0.16 + s, x + 0.16 + s, &[(-8.1, G), (-3.1, G), (-3.1, 2.5), (-6.4, 2.35), (-8.1, 0.7)]);
    }
    if !c.far {
        for k in 0..64u32 {
            let (x, z) = (left + (right - left) * scatter(800 + k), -7.6 + 3.8 * scatter(870 + k));
            c.matte(rgb(0.20, 0.25, 0.10) * (0.8 + 0.5 * scatter(940 + k)));
            for j in 0..3 {
                let b = (k * 3 + j) as f32 * 2.1;
                let tuft = [(0.0, 0.07), (0.3 + 0.14 * scatter(k * 5 + j), 0.0)];
                c.turned(v(x, bank(x, z), z), v(b.sin() * 0.45, 1.0, b.cos() * 0.45), &tuft, 4);
            }
        }
    }
    for (k, x) in bays.into_iter().enumerate() {
        c.set(v(x, G, 0.0), FLAT, |c| {
            c.bevel = 0.0;
            // The vault's lining, ribbed, a lit back wall, stores along it.
            let lining: Vec<_> = (0..=n).map(|j| vault(j, 2.16, 3.0)).collect();
            c.stuff(Slot::Concrete, Vec3::splat(0.55), 0.0);
            c.sheet((n, 1), 0.06, |u, t| {
                let (x, y) = lining[(u * n as f32).round() as usize];
                v(x, y, -7.9 + 4.6 * t)
            });
            c.paint(deep());
            for z in [-6.6, -5.0] {
                for w in lining.windows(2) {
                    strap(c, &[v(w[0].0, w[0].1 - 0.05, z), v(w[1].0, w[1].1 - 0.05, z)], Vec3::Z, 0.16, 0.12);
                }
            }
            c.paint(deep() * 0.8);
            super::factory::bay(c, -7.95, -7.8, &lining);
            c.glow();
            c.cuboid(v(0.0, 2.15, -7.75), v(2.4, 0.16, 0.06));
            for s in [-1.0, 1.0] {
                c.cuboid(v(s * 1.62, 2.38, -5.6), v(0.08, 0.08, 3.0));
            }
            let olive = rgb(0.29, 0.33, 0.22);
            for (j, s) in [0.75, 0.6, 0.7].into_iter().enumerate() {
                crate_(c, v(-1.4 + 1.1 * ((j + k) % 3) as f32, 0.0, -7.3), 0.1 * j as f32, s, olive);
            }
            // The portal: a cast arch as deep as a man is tall, a painted lip, a keystone.
            let (inner, outer) = (
                |j| vault(j, 2.16, 3.0),
                |j| {
                    let (x, y) = vault(j, half, 3.0);
                    (x, y + 0.62 * (j as f32 / n as f32 * PI).sin().max(0.0).powf(0.4))
                },
            );
            c.bevel = 0.05;
            c.stuff(Slot::Concrete, Vec3::splat(0.86), 0.4);
            for j in 0..n {
                super::factory::bay(c, -3.55, -2.75, &[inner(j), inner(j + 1), outer(j + 1), outer(j)]);
            }
            c.bevel = 0.0;
            c.paint(red());
            for j in 1..n - 1 {
                let p = |j: usize| (Vec2::from(inner(j)) * 0.62 + Vec2::from(outer(j)) * 0.38).extend(-2.73);
                strap(c, &[p(j), p(j + 1)], Vec3::Y - Vec3::X * (0.5 - j as f32 / n as f32), 0.12, 0.05);
            }
            c.paint(steel()).slab(-0.42, 0.42, &[(-3.4, 2.92), (-2.6, 2.92), (-2.5, 3.2), (-2.6, 3.92), (-3.4, 3.92)]);
            c.team().slab(-0.32, 0.32, &[(-2.62, 3.1), (-2.46, 3.2), (-2.55, 3.78), (-2.64, 3.78)]);
            c.set(v(0.0, 3.93, -3.0), FLAT, |c| {
                c.paint(bone());
                c.stencil(["1", "2", "3", "4"][k], 0.5);
            });
            // The line out to the runway, and where to stop.
            c.set(v(0.0, 0.04, 0.0), FLAT, |c| {
                c.paint(red());
                c.mark(&[(-0.07, -7.0), (0.07, -7.0), (0.07, 3.4), (-0.07, 3.4)]);
                c.mark(&[(-1.2, 2.55), (1.2, 2.55), (1.2, 2.4), (-1.2, 2.4)]);
                c.paint(bone());
                for s in [-1.0, 1.0] {
                    c.mark(&[(s * 0.5, 1.5), (s * 0.95, 1.5), (s * 0.95, 1.62), (s * 0.5, 1.62)]);
                }
            });
        });
        // A cloth in the owner's colour pegged over the bank, a vent beside it.
        c.team();
        c.sheet((6, 6), 0.05, |u, t| {
            let (px, pz) = (x - 0.85 + 1.7 * u, -6.7 + 2.6 * t);
            v(px, bank(px, pz) + 0.1, pz)
        });
        let at = v(x + 1.45, 0.0, -5.2 - 0.6 * (k % 2) as f32);
        c.paint(steel());
        c.turned(
            at + Vec3::Y * (bank(at.x, at.z) - 0.1),
            Vec3::Y,
            &[(0.0, 0.26), (0.55, 0.24), (0.57, 0.4), (0.68, 0.38), (0.86, 0.0)],
            14,
        );
    }
    // Between the portals: buttresses, and the blast doors run back flat against them.
    for k in 0..5 {
        let x = bays[0] - half + 4.7 * k as f32;
        c.bevel = 0.06;
        c.paint(deep());
        c.slab(x - 0.17, x + 0.17, &[(-3.2, G), (-1.9, G), (-2.0, 0.9), (-2.55, 2.5), (-2.6, 2.95), (-3.2, 2.95)]);
        c.paint(red()).slab(x - 0.19, x + 0.19, &[(-2.9, 1.5), (-2.17, 1.4), (-2.25, 1.65), (-2.9, 1.72)]);
        c.paint(steel()).cuboid(v(x, 3.36, -2.95), v(0.5, 0.2, 0.62));
        c.glow().cuboid(v(x, 3.54, -2.9), v(0.24, 0.18, 0.24));
    }

    // The control tower: a keep, a leaning shaft, a gallery and a glazed cab, a roof to each.
    let keep = [7.1, 12.1, -7.9, -3.1];
    let mid = v(9.6, 0.0, -5.5);
    c.bevel = 0.07;
    c.paint(deep()).plan(G - 0.02, G + 0.7, 0.06, &oct(grown(keep, 0.16), 0.5));
    clad(c).plan(G, 3.3, 0.2, &oct(keep, 0.45));
    for side in 0..4 {
        wall(c, keep, side, |c, len| {
            if side == 0 {
                c.set(v(0.0, 0.0, -0.05), FLAT, |c| gate(c, 0.0, 1.5, 1.95, deep(), red()));
                for s in [-1.0, 1.0] {
                    banner(c, s * 1.75, 0.8, 3.0, 0.72, 0.04);
                }
            } else {
                c.bevel = 0.0;
                for x in [-1.1, 0.0, 1.1] {
                    c.set(v(x, 0.0, -0.1), FLAT, |c| {
                        panes(c, -0.36, 0.36, 2.35, 0.55, 2, 180 + side as u32 * 3 + x as u32)
                    });
                }
                c.bevel = 0.07;
            }
            c.paint(deep());
            for x in [-len / 2.0 + 0.5, -0.55, 0.55, len / 2.0 - 0.5] {
                if side != 0 || x.abs() > 1.0 {
                    c.tapered(G, [x - 0.18, x + 0.18, -0.3, 0.42], 3.2, [x - 0.14, x + 0.14, -0.4, 0.05]);
                }
            }
        });
    }
    swept_roof(c, grown(keep, 0.42), 3.35, 1.25, 1.5, 0.5);
    let ring = |w: f32| oct([mid.x - w, mid.x + w, mid.z - w, mid.z + w], w * 0.586);
    c.bevel = 0.06;
    c.paint(steel()).plan(3.9, 4.75, 0.1, &ring(1.55));
    clad(c).plan(4.6, 8.0, 0.22, &ring(1.22));
    c.paint(red());
    for y in [5.35, 6.6] {
        rim(c, &ring(1.25 - 0.065 * (y - 4.6)), y, 0.22, 0.14);
    }
    c.set(mid, FLAT, |c| {
        for k in 0..8 {
            c.set(Vec3::ZERO, turn(k as f32 * PI / 4.0, 0.0, 0.0), |c| {
                c.paint(deep());
                c.slab(-0.09, 0.09, &[(0.8, 7.0), (1.02, 7.0), (1.75, 7.85), (1.75, 8.0), (0.8, 8.0)]);
                if k % 2 == 0 {
                    c.bevel = 0.0;
                    c.set(v(0.0, 0.0, 1.1), FLAT, |c| panes(c, -0.2, 0.2, 6.0, 0.6, 1, 190 + k as u32));
                    c.bevel = 0.06;
                }
            });
        }
    });
    c.paint(steel()).plan(7.95, 8.25, 0.0, &ring(1.95));
    c.paint(red());
    let rail_: Vec<_> = ring(1.85).into_iter().chain([ring(1.85)[0]]).map(|(x, z)| v(x, 8.25, z)).collect();
    rail(c, &rail_, 0.45);
    glass(c).plan(8.25, 9.35, -0.12, &ring(1.42));
    c.paint(deep());
    for (p, q) in ring(1.45).into_iter().zip(ring(1.57)) {
        c.rod(v(p.0, 8.25, p.1), v(q.0, 9.4, q.1), 0.08, 6);
    }
    c.glow().plan(8.32, 8.46, 0.0, &ring(1.5));
    let eaves = [mid.x - 2.15, mid.x + 2.15, mid.z - 2.15, mid.z + 2.15];
    swept_roof(c, eaves, 9.45, 1.35, 0.4, 0.42);
    roof_cloth(c, eaves, 9.45, 1.35, 0.42);
    horns(c, mid + v(0.0, 11.6, 0.0), 0.42);
    c.metal(rgb(0.3, 0.3, 0.3)).rod(mid + Vec3::Y * 10.7, mid + Vec3::Y * 11.6, 0.07, 6);
    aerial(c, mid + v(-1.55, 8.25, -1.0), 2.6);

    // The radar on a mound of its own, fuel beside it, bombs in a rack, a tractor to tow with.
    dome(c, v(11.35, G, -0.6), 0.85, steel());
    dish(c, v(11.35, G + 0.95, -0.6), 0.85, steel(), 1.1);
    for (x, z) in [(8.75, -0.9), (8.75, 1.3)] {
        c.paint(steel());
        c.turned(v(x, G, z), Vec3::Y, &[(0.0, 0.98), (0.25, 0.96), (0.28, 0.85), (1.7, 0.85)], 18);
        c.paint(deep());
        for y in [0.6, 1.45] {
            hoop(c, v(x, G + y, z), Vec3::Y, 0.91, 0.1);
        }
        c.paint(red()).turned(v(x, G + 0.95, z), Vec3::Y, &[(0.0, 0.875), (0.32, 0.875)], 18);
        c.stuff(Slot::Hull, Vec3::splat(1.3), 0.4);
        c.turned(
            v(x, G + 1.68, z),
            Vec3::Y,
            &[(0.0, 1.04), (0.08, 1.08), (0.3, 0.66), (0.6, 0.28), (0.78, 0.1), (0.8, 0.0)],
            18,
        );
        c.paint(red()).lump(v(x, G + 2.52, z), FLAT, v(0.24, 0.28, 0.24), 8);
    }
    c.metal(rgb(0.3, 0.3, 0.29));
    c.wire(&[v(9.55, 0.7, -0.9), v(9.95, 0.7, -0.9), v(9.95, 0.7, 1.3), v(9.55, 0.7, 1.3)], 0.09, 7);
    c.wire(&[v(9.95, 0.7, 0.2), v(10.4, 0.7, 0.2), v(10.4, G, 0.2)], 0.09, 7);
    c.set(v(11.4, G, 1.7), turn(-0.1, 0.0, 0.0), |c| {
        c.paint(deep());
        for z in [-0.4, 0.4] {
            c.cuboid(v(0.0, 0.2, z), v(1.5, 0.12, 0.12));
        }
        for (x, y) in [(-0.48, 0.42), (0.0, 0.42), (0.48, 0.42), (-0.24, 0.8), (0.24, 0.8)] {
            c.paint(rgb(0.29, 0.33, 0.22));
            c.turned(v(x, y, -0.8), Vec3::Z, &[(0.0, 0.08), (0.2, 0.2), (1.1, 0.21), (1.45, 0.12), (1.6, 0.0)], 10);
            c.paint(red()).turned(v(x, y, 0.2), Vec3::Z, &[(0.0, 0.215), (0.08, 0.212)], 10);
        }
    });
    c.set(v(bays[1] + half, G, -0.4), FLAT, |c| {
        c.matte(rgb(0.07, 0.07, 0.07));
        for (z, r) in [(-0.5, 0.24), (0.45, 0.17)] {
            c.both(|c| c.turned(v(0.18, r, z), Vec3::X, &[(0.0, r), (0.1, r)], 12));
        }
        c.paint(red()).slab(
            -0.24,
            0.24,
            &[(-0.8, 0.25), (0.75, 0.25), (0.75, 0.58), (0.05, 0.62), (0.0, 0.5), (-0.8, 0.5)],
        );
        c.paint(deep()).cuboid(v(0.0, 0.62, -0.35), v(0.34, 0.24, 0.1));
        c.rod(v(0.0, 0.25, -0.8), v(0.0, 0.2, -1.5), 0.04, 5);
    });
    for x in [bays[0] + half, bays[2] + half] {
        crate_(c, v(x, G, -0.9), 0.0, 0.42, rgb(0.42, 0.34, 0.22));
        c.paint(steel());
        c.turned(v(x, G, -0.2), Vec3::Y, &[(0.0, 0.16), (0.5, 0.16), (0.58, 0.06)], 10);
    }
    sock(c, v(7.0, G, 3.0), 2.6, red());
    flag(c, v(-11.9, G, 7.85), 5.4);
    lamp(c, v(-12.2, G, -0.8), 3.4);
    lamp(c, v(6.8, G, -2.2), 3.4);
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

/// The bunker's walls, its slits and guns, the earth on its roof and what lies about it.
pub(super) fn casemate(c: &mut Clay) {
    pad(c, 3.2, 0.9);
    let ring = |w: f32| oct([-w, w, -w, w], w * 0.586);
    let cast = |c: &mut Clay, shade: f32| {
        c.stuff(Slot::Concrete, Vec3::splat(shade), 0.4);
    };
    c.bevel = 0.08;
    c.paint(deep()).plan(G - 0.02, 0.62, 0.05, &ring(2.72));
    cast(c, 0.82);
    c.plan(0.55, 1.32, 0.18, &ring(2.62));
    c.matte(rgb(0.02, 0.02, 0.02)).plan(1.25, 2.05, 0.0, &ring(2.02));
    cast(c, 0.8);
    c.plan(1.98, 2.36, 0.1, &ring(2.66));
    c.plan(2.32, 2.62, 0.32, &ring(2.56));
    // Side by side: a splayed slit between two cheeks, a gun in every other one, a rib at the
    // corner that runs from the ground to the roof.
    for k in 0..8 {
        c.set(Vec3::ZERO, turn(k as f32 * PI / 4.0, 0.0, 0.0), |c| {
            let door = k == 4;
            cast(c, 0.76);
            for s in [-1.0f32, 1.0] {
                let (a, b) = (s * 0.52, s * 1.12);
                let floor = |y: f32| [v(a, y, 1.86), v(b, y, 1.86), v(b * 0.92, y, 2.46), v(s * 0.86, y, 2.46)];
                if s > 0.0 {
                    c.loft(&floor(1.25), &floor(2.04));
                } else {
                    let mirrored = |y: f32| {
                        let mut p = floor(y);
                        p.reverse();
                        p
                    };
                    c.loft(&mirrored(1.25), &mirrored(2.04));
                }
            }
            if !door {
                // The sill slopes out; a painted lip over the slit keeps the rain off.
                c.loft(
                    &[v(-0.9, 1.2, 1.9), v(0.9, 1.2, 1.9), v(0.9, 1.2, 2.5), v(-0.9, 1.2, 2.5)],
                    &[v(-0.9, 1.56, 1.9), v(0.9, 1.56, 1.9), v(0.9, 1.34, 2.5), v(-0.9, 1.34, 2.5)],
                );
                c.paint(red()).cuboid(v(0.0, 2.06, 2.62), v(1.9, 0.12, 0.16));
                c.paint(steel());
                c.set(v(0.0, 1.93, 2.4), turn(0.0, 0.25, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.15, 0.07, 0.5)));
            }
            if k % 2 == 0 && !door {
                gunmetal(c);
                c.cuboid(v(0.0, 1.72, 2.0), v(0.2, 0.2, 0.7));
                c.turned(
                    v(0.0, 1.74, 2.3),
                    v(0.0, -0.05, 1.0),
                    &[(0.0, 0.085), (0.5, 0.085), (0.52, 0.045), (0.95, 0.045), (0.97, 0.07), (1.12, 0.07)],
                    10,
                );
            }
            // The rib.
            c.set(Vec3::ZERO, turn(PI / 8.0, 0.0, 0.0), |c| {
                cast(c, 0.7);
                c.slab(
                    -0.2,
                    0.2,
                    &[(2.1, G), (3.12, G), (2.98, 0.72), (2.78, 1.9), (2.8, 2.3), (2.55, 2.5), (2.1, 2.5)],
                );
                c.paint(deep()).cuboid(v(0.0, 0.5, 2.98), v(0.5, 0.36, 0.34));
            });
        });
    }
    // Earth thrown over the roof, held in by bags, tufts growing on it.
    c.bevel = 0.04;
    c.matte(rgb(0.25, 0.22, 0.13));
    let mound = [(0.0, 2.05), (0.14, 1.96), (0.27, 1.7), (0.36, 1.3), (0.38, 0.0)];
    c.turned(v(0.0, 2.5, 0.0), Vec3::Y, &mound, 18);
    for k in 0..22u32 {
        let a = k as f32 * TAU / 22.0;
        c.matte(gla::sack() * (0.78 + 0.32 * scatter(600 + k)));
        c.lump(v(a.sin() * 2.06, 2.68, a.cos() * 2.06), turn(a, 0.0, 0.0), v(0.56, 0.23, 0.36), 8);
    }
    for k in 0..16u32 {
        let (a, r) = (k as f32 * 2.4, 1.25 + 0.5 * scatter(630 + k));
        let at = v(a.sin() * r, 2.72 + 0.1 * (1.8 - r), a.cos() * r);
        c.matte(rgb(0.20, 0.25, 0.10) * (0.8 + 0.5 * scatter(650 + k)));
        for j in 0..3 {
            let b = a + j as f32 * 2.1;
            c.turned(
                at,
                v(b.sin() * 0.45, 1.0, b.cos() * 0.45),
                &[(0.0, 0.07), (0.3 + 0.12 * scatter(k * 3 + j), 0.0)],
                4,
            );
        }
    }
    // Colours hung either side of the slit in front.
    for a in [-1.0, 1.0] {
        c.set(Vec3::ZERO, turn(a * PI / 4.0, 0.0, 0.0), |c| {
            c.team().set(v(0.0, 0.94, 2.62), turn(0.0, -0.23, 0.0), |c| c.cuboid(Vec3::ZERO, v(1.5, 0.52, 0.07)));
            c.paint(bone());
            for x in [-0.8, 0.8] {
                c.set(v(x, 0.94, 2.63), turn(0.0, -0.23, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.08, 0.56, 0.09)));
            }
        });
    }
    // The way in at the back: steps down between two walls, a steel door.
    c.set(Vec3::ZERO, turn(PI, 0.0, 0.0), |c| {
        cast(c, 0.78);
        c.both(|c| c.slab(0.62, 0.9, &[(1.9, G), (3.15, G), (3.15, 0.95), (2.75, 1.6), (2.6, 2.05), (1.9, 2.05)]));
        c.paint(steel()).cuboid(v(0.0, 2.0, 2.62), v(2.0, 0.2, 0.5));
        c.paint(deep()).cuboid(v(0.0, 1.15, 2.42), v(1.3, 1.65, 0.3));
        c.paint(red()).cuboid(v(0.0, 1.1, 2.6), v(0.95, 1.5, 0.08));
        c.metal(rgb(0.25, 0.25, 0.25));
        for y in [0.65, 1.1, 1.55] {
            c.cuboid(v(0.0, y, 2.66), v(0.95, 0.07, 0.05));
        }
        c.turned(v(0.28, 1.1, 2.66), Vec3::Z, &[(0.06, 0.13), (0.1, 0.13)], 10);
        c.glow().cuboid(v(0.0, 2.0, 2.89), v(0.6, 0.08, 0.05));
    });
    // Bags at the front corners, a coil of wire between them, shells in boxes.
    for (x, yaw) in [(-2.75, -0.75), (1.75, 0.75)] {
        c.set(v(x, G, if x < 0.0 { 2.2 } else { 3.0 }), turn(yaw, 0.0, 0.0), |c| bags(c, Vec3::ZERO, 4, 61));
    }
    if !c.far {
        c.metal(rgb(0.30, 0.27, 0.24));
        let coil: Vec<_> = (0..=66)
            .map(|k| {
                let (a, x) = (k as f32 * TAU / 11.0, -1.35 + k as f32 * 2.7 / 66.0);
                v(x, G + 0.28 + 0.27 * a.sin(), 3.08 + 0.2 * a.cos())
            })
            .collect();
        c.wire(&coil, 0.016, 4);
    }
    crate_(c, v(-2.75, G, -2.2), 0.5, 0.6, rgb(0.29, 0.33, 0.22));
    crate_(c, v(2.8, G, -2.1), -0.4, 0.55, rgb(0.29, 0.33, 0.22));
}

/// The lookout on it: a cast cupola with sights all round under a lid in the owner's colour.
pub(super) fn lookout(c: &mut Clay, at: Vec3) {
    c.paint(deep()).turned(at, Vec3::Y, &[(0.0, 1.16), (0.2, 1.1), (0.22, 0.98)], 20);
    c.paint(steel()).turned(at + Vec3::Y * 0.2, Vec3::Y, &[(0.0, 1.0), (0.18, 0.96), (0.2, 0.8)], 20);
    c.glow().turned(at + Vec3::Y * 0.38, Vec3::Y, &[(0.0, 0.8), (0.22, 0.8)], 16);
    c.paint(deep());
    for k in 0..8 {
        let a = k as f32 * TAU / 8.0;
        c.set(at + v(a.sin() * 0.84, 0.48, a.cos() * 0.84), turn(a, 0.0, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(0.26, 0.26, 0.2))
        });
    }
    c.paint(steel());
    c.turned(at + Vec3::Y * 0.58, Vec3::Y, &[(0.0, 1.0), (0.05, 1.08), (0.14, 1.06), (0.3, 0.78), (0.31, 0.0)], 20);
    c.team().turned(at + Vec3::Y * 0.74, Vec3::Y, &[(0.0, 1.02), (0.16, 0.76), (0.2, 0.6), (0.2, 0.0)], 20);
    hatch(c, at + v(0.0, 0.92, 0.0), 0.36, steel());
    c.paint(steel()).cuboid(at + v(0.62, 1.12, 0.3), v(0.2, 0.55, 0.24));
    c.glow().cuboid(at + v(0.62, 1.28, 0.43), v(0.13, 0.13, 0.05));
    aerial(c, at + v(-1.15, 0.0, -1.25), 2.0);
}

/// The bunker: a cast pillbox under a roof of earth, guns in deep splayed slits all round, an
/// armoured lookout on top, bags and wire before it.
pub(super) fn bunker(c: &mut Clay) -> Finish {
    casemate(c);
    lookout(c, v(0.0, 2.7, -0.1));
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
