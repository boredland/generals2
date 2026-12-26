//! What buildings are put together from. They are modelled at 0.7 of the size Zero Hour's rules
//! give them, so that a door, a rail and a crate are as big on one as on the next, their front
//! toward `+Z`, standing on a slab whose top is at `G`.

use super::kit::*;
use super::tanks::{turn, v};
use super::*;

/// The top of the slab.
pub(super) const G: f32 = 0.32;

/// A building's finish, of its side's dust and bare metal.
pub(super) fn done(fin: Finish) -> Finish {
    Finish { scale: 1.0, dusty: 0.45, dust_height: 0.9, reach: 4.0, grain: 1.5, ..fin }
}

/// The rectangle `[x0, x1, z0, z1]` with its corners cut.
pub(super) fn oct(r: [f32; 4], cut: f32) -> [(f32, f32); 8] {
    let [x0, x1, z0, z1] = r;
    [
        (x0, z0 + cut),
        (x0 + cut, z0),
        (x1 - cut, z0),
        (x1, z0 + cut),
        (x1, z1 - cut),
        (x1 - cut, z1),
        (x0 + cut, z1),
        (x0, z1 - cut),
    ]
}

/// `r` larger all round by `d`.
pub(super) fn grown(r: [f32; 4], d: f32) -> [f32; 4] {
    [r[0] - d, r[1] + d, r[2] - d, r[3] + d]
}

/// The slab everything stands on, `h` either way.
pub(super) fn pad(c: &mut Clay, h: f32, cut: f32) {
    c.speck = 0.9;
    c.bevel = 0.08;
    c.stuff(Slot::Concrete, Vec3::ONE, 0.3);
    c.plan(0.0, G, 0.06, &oct([-h, h, -h, h], cut));
    c.bevel = 0.04;
}

/// A darker strip of ground: a drive or a yard.
pub(super) fn drive(c: &mut Clay, r: [f32; 4], shade: f32) {
    c.stuff(Slot::Concrete, Vec3::splat(shade), 0.0);
    c.tapered(G - 0.02, r, G + 0.03, r);
}

/// The side's cladding.
pub(super) fn clad(c: &mut Clay) -> &mut Clay {
    c.stuff(Slot::Hull, Vec3::ONE, 0.4)
}

/// A kerb along the closed `outline` at `y`, `h` high and `t` thick.
pub(super) fn rim(c: &mut Clay, outline: &[(f32, f32)], y: f32, h: f32, t: f32) {
    for k in 0..outline.len() {
        let (a, b) = (Vec2::from(outline[k]), Vec2::from(outline[(k + 1) % outline.len()]));
        let (mid, d) = ((a + b) / 2.0, b - a);
        c.set(v(mid.x, y + h / 2.0, mid.y), turn((-d.y).atan2(d.x), 0.0, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(d.length() + t * 0.8, h, t));
        });
    }
}

/// `f` in the frame of one wall of the block `r`: `x` along it from its middle, `y` up from the
/// ground, `z` out of it; and its length. Side 0 faces `+Z`, 1 `+X`, 2 `-Z`, 3 `-X`.
pub(super) fn wall(c: &mut Clay, r: [f32; 4], side: usize, f: impl FnOnce(&mut Clay, f32)) {
    let [x0, x1, z0, z1] = r;
    let (mx, mz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let (at, len) =
        [(v(mx, 0.0, z1), x1 - x0), (v(x1, 0.0, mz), z1 - z0), (v(mx, 0.0, z0), x1 - x0), (v(x0, 0.0, mz), z1 - z0)]
            [side];
    c.set(at, turn(side as f32 * PI / 2.0, 0.0, 0.0), |c| f(c, len));
}

/// A band of `n` panes on a wall from `x0` to `x1`, `h` high about `y`; some have the light on.
pub(super) fn panes(c: &mut Clay, x0: f32, x1: f32, y: f32, h: f32, n: usize, seed: u32) {
    c.paint(rgb(0.12, 0.13, 0.14));
    c.cuboid(v((x0 + x1) / 2.0, y, 0.0), v(x1 - x0, h, 0.16));
    let w = (x1 - x0) / n as f32;
    for k in 0..n {
        if scatter(seed.wrapping_mul(31).wrapping_add(k as u32)) > 0.5 {
            c.glow();
        } else {
            c.paint(rgb(0.10, 0.20, 0.25));
        }
        c.cuboid(v(x0 + (k as f32 + 0.5) * w, y, 0.02), v(w * 0.8, h * 0.7, 0.18));
    }
}

/// A louvred vent in a wall.
pub(super) fn louvre(c: &mut Clay, x: f32, y: f32, w: f32, h: f32) {
    c.paint(rgb(0.12, 0.13, 0.14)).cuboid(v(x, y, 0.0), v(w, h, 0.14));
    c.metal(rgb(0.24, 0.25, 0.26));
    let n = (h / 0.18).max(2.0) as usize;
    for k in 0..n {
        c.set(v(x, y + ((k as f32 + 0.5) / n as f32 - 0.5) * h, 0.08), turn(0.0, 0.5, 0.0), |c| {
            c.cuboid(Vec3::ZERO, v(w * 0.92, 0.03, 0.2))
        });
    }
}

/// Buttresses up a wall, `n` of them, `d` deep at the foot.
pub(super) fn ribs(c: &mut Clay, len: f32, y0: f32, y1: f32, n: usize, w: f32, d: f32) {
    for k in 0..n {
        let x = ((k as f32 + 0.5) / n as f32 - 0.5) * len;
        c.tapered(y0, [x - w / 2.0, x + w / 2.0, -0.1, d], y1, [x - w / 2.0, x + w / 2.0, -0.1, d * 0.45]);
    }
}

/// A gate in a wall, `w` by `h`: posts and a lintel in `frame`, slats in `leaf`, a lamp over it.
pub(super) fn gate(c: &mut Clay, x: f32, w: f32, h: f32, frame: Vec3, leaf: Vec3) {
    c.paint(frame);
    for s in [-1.0, 1.0] {
        c.tapered(
            G,
            [x + s * (w / 2.0 + 0.2) - 0.25, x + s * (w / 2.0 + 0.2) + 0.25, -0.1, 0.55],
            G + h + 0.1,
            [x + s * (w / 2.0 + 0.2) - 0.22, x + s * (w / 2.0 + 0.2) + 0.22, -0.1, 0.38],
        );
    }
    c.cuboid(v(x, G + h + 0.25, 0.18), v(w + 1.1, 0.45, 0.6));
    let n = (h / 0.42) as usize;
    for k in 0..n {
        c.paint(leaf * if k % 2 == 0 { 1.0 } else { 0.88 });
        c.cuboid(v(x, G + (k as f32 + 0.5) * h / n as f32, 0.04), v(w, h / n as f32 - 0.04, 0.12));
    }
    c.glow();
    c.cuboid(v(x, G + h + 0.02, 0.32), v(w * 0.6, 0.06, 0.16));
}

/// A door for people, with a step.
pub(super) fn door(c: &mut Clay, x: f32, frame: Vec3) {
    c.paint(frame).cuboid(v(x, G + 1.0, 0.03), v(1.15, 2.0, 0.16));
    c.paint(rgb(0.13, 0.14, 0.15)).cuboid(v(x, G + 0.92, 0.08), v(0.85, 1.75, 0.14));
    c.stuff(Slot::Concrete, Vec3::splat(0.8), 0.2).cuboid(v(x, G + 0.07, 0.4), v(1.5, 0.16, 0.8));
    c.glow().cuboid(v(x, G + 2.1, 0.16), v(0.5, 0.08, 0.16));
}

/// A guard rail along `path`, `h` high.
pub(super) fn rail(c: &mut Clay, path: &[Vec3], h: f32) {
    if !c.far {
        super::factory::rail(c, path, h);
    }
}

/// A crate `s` across, strapped.
pub(super) fn crate_(c: &mut Clay, at: Vec3, yaw: f32, s: f32, tint: Vec3) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        c.paint(tint).cuboid(v(0.0, s * 0.45, 0.0), v(s, s * 0.9, s * 1.15));
        c.metal(rgb(0.2, 0.2, 0.2));
        for z in [-0.35, 0.35] {
            c.cuboid(v(0.0, s * 0.45, z * s), v(s + 0.05, s * 0.92, 0.09));
        }
    });
}

/// A steel box as ships carry, `l` long, with its ribs and doors.
pub(super) fn container(c: &mut Clay, at: Vec3, yaw: f32, l: f32, tint: Vec3) {
    c.set(at, turn(yaw, 0.0, 0.0), |c| {
        c.paint(tint).cuboid(v(0.0, 0.75, 0.0), v(1.4, 1.5, l));
        c.paint(tint * 0.82);
        let n = (l / 0.42) as usize;
        for k in 0..n {
            let z = ((k as f32 + 0.5) / n as f32 - 0.5) * (l - 0.2);
            c.cuboid(v(0.0, 0.75, z), v(1.48, 1.3, 0.14));
            c.cuboid(v(0.0, 1.5, z), v(1.2, 0.06, 0.14));
        }
        c.metal(rgb(0.25, 0.25, 0.25));
        for x in [-0.35, -0.12, 0.12, 0.35] {
            c.cuboid(v(x, 0.75, l / 2.0 + 0.03), v(0.04, 1.35, 0.05));
        }
    });
}

/// A drum standing on its end.
pub(super) fn barrel(c: &mut Clay, x: f32, z: f32, tint: Vec3) {
    c.paint(tint);
    drum(c, v(x, G, z), Vec3::Y, 1.05, 0.34);
}

/// A flag on a pole at `foot`, `h` high; the cloth is strips that wave (`procanim.rs`).
pub(super) fn flag(c: &mut Clay, foot: Vec3, h: f32) {
    c.metal(rgb(0.3, 0.3, 0.31));
    c.turned(foot, Vec3::Y, &[(0.0, 0.2), (0.25, 0.18), (0.27, 0.07), (h, 0.05), (h + 0.1, 0.1), (h + 0.2, 0.0)], 8);
    let (pole, len) = (foot + Vec3::Y * (h - 0.75), 0.62);
    for k in 0..4u8 {
        c.moving(Motion::Flag { pole, k, len });
        c.team().cuboid(pole + Vec3::X * len * (k as f32 + 0.5), v(len * 1.15, 1.2, 0.05));
    }
    c.moving(Motion::Still);
}

/// A radar dish on a pedestal that turns, its bowl tipped up and toward the front.
pub(super) fn dish(c: &mut Clay, at: Vec3, r: f32, tint: Vec3, rate: f32) {
    c.paint(tint * 0.6);
    c.turned(at, Vec3::Y, &[(0.0, r * 0.45), (0.2, r * 0.4), (0.24, r * 0.2), (r * 0.9, r * 0.16)], 12);
    let hub = at + Vec3::Y * r * 0.95;
    c.spinning(hub, rate);
    c.set(hub, turn(0.0, -0.75, 0.0), |c| {
        c.paint(tint);
        let bowl = [
            (0.0, r * 0.18),
            (r * 0.12, r * 0.55),
            (r * 0.42, r),
            (r * 0.46, r),
            (r * 0.2, r * 0.55),
            (r * 0.1, r * 0.1),
            (r * 0.1, 0.0),
        ];
        c.turned(Vec3::ZERO, Vec3::Z, &bowl, 20);
        for k in 0..3 {
            let a = k as f32 * TAU / 3.0;
            c.rod(v(a.sin() * r * 0.8, a.cos() * r * 0.8, r * 0.36), v(0.0, 0.0, r * 0.95), 0.03, 4);
        }
        c.turned(v(0.0, 0.0, r * 0.85), Vec3::Z, &[(0.0, r * 0.12), (r * 0.2, r * 0.08)], 8);
    });
    c.moving(Motion::Still);
}

/// A band round something of radius `r` along `dir`, `w` wide, open through the middle.
pub(super) fn hoop(c: &mut Clay, at: Vec3, dir: Vec3, r: f32, w: f32) {
    let inner = r * 0.93;
    c.turned(at, dir, &[(0.0, inner), (0.0, r), (w, r), (w, inner), (0.0, inner)], 22);
}

/// A chimney with a collar in `band`, open at the top.
pub(super) fn stack(c: &mut Clay, at: Vec3, r: f32, h: f32, tint: Vec3, band: Vec3) {
    c.paint(tint);
    let ring = [
        (0.0, r * 1.45),
        (0.6, r * 1.4),
        (0.7, r * 1.08),
        (h - 0.8, r),
        (h - 0.75, r * 1.18),
        (h, r * 1.14),
        (h, r * 0.86),
        (h - 0.5, r * 0.84),
    ];
    c.turned(at, Vec3::Y, &ring, 16);
    c.paint(band);
    hoop(c, at + Vec3::Y * (h - 0.5), Vec3::Y, r * 1.24, 0.28);
    c.matte(rgb(0.02, 0.02, 0.02)).turned(at + Vec3::Y * (h - 0.35), Vec3::Y, &[(0.0, r * 0.9), (0.02, r * 0.9)], 12);
}

/// A cooling tower: waisted, open, its inside dark.
pub(super) fn cooling(c: &mut Clay, at: Vec3, r: f32, h: f32, tint: Vec3, band: Vec3) {
    let waist = |t: f32| r * (0.64 + 0.36 * ((t - 0.72) / 0.72).powi(2));
    let mut ring: Vec<_> = (0..=8).map(|k| k as f32 / 8.0).map(|t| (t * h, waist(t))).collect();
    ring.extend([(h, waist(1.0) - 0.16), (h * 0.8, waist(0.8) - 0.16)]);
    c.stuff(Slot::Paint, tint, 0.0).turned(at, Vec3::Y, &ring, 26);
    c.matte(rgb(0.05, 0.05, 0.05));
    c.turned(at + Vec3::Y * h * 0.82, Vec3::Y, &[(0.0, waist(0.82) - 0.1), (0.02, waist(0.82) - 0.1)], 20);
    c.paint(band);
    for t in [0.86, 0.95] {
        hoop(c, at + Vec3::Y * h * t, Vec3::Y, waist(t + 0.035) + 0.05, h * 0.035);
    }
    // Legs and the dark intake between them.
    c.stuff(Slot::Concrete, Vec3::splat(0.75), 0.0);
    c.turned(at, Vec3::Y, &[(0.0, r * 1.1), (0.35, r * 1.08)], 26);
}

/// A tank on end with a domed top and a ladder.
pub(super) fn vessel(c: &mut Clay, at: Vec3, r: f32, h: f32, tint: Vec3, band: Vec3) {
    c.paint(tint);
    let dome = r * 0.4;
    c.turned(
        at,
        Vec3::Y,
        &[(0.0, r * 1.08), (0.25, r * 1.08), (0.27, r), (h, r), (h + dome * 0.6, r * 0.75), (h + dome, r * 0.2)],
        18,
    );
    c.paint(band).turned(at + Vec3::Y * h * 0.7, Vec3::Y, &[(0.0, r * 1.02), (h * 0.12, r * 1.02)], 18);
    c.metal(rgb(0.25, 0.25, 0.25));
    for s in [-0.14, 0.14] {
        c.rod(at + v(s, 0.1, r + 0.1), at + v(s, h, r + 0.1), 0.03, 4);
    }
    if !c.far {
        for k in 0..(h / 0.35) as usize {
            c.cuboid(at + v(0.0, 0.3 + k as f32 * 0.35, r + 0.1), v(0.28, 0.03, 0.03));
        }
    }
}

/// A lattice tower at `at`, `w0` wide at the foot and `w1` at the top, in `n` braced bays.
pub(super) fn lattice(c: &mut Clay, at: Vec3, w0: f32, w1: f32, h: f32, n: usize) {
    c.metal(rgb(0.33, 0.34, 0.35));
    let corner = |k: usize, t: f32| {
        let w = (w0 + (w1 - w0) * t) / 2.0;
        let (x, z) = [(-w, -w), (w, -w), (w, w), (-w, w)][k % 4];
        at + v(x, h * t, z)
    };
    for k in 0..4 {
        c.rod(corner(k, 0.0), corner(k, 1.0), 0.08, 5);
        for b in 0..n {
            let (t, u) = (b as f32 / n as f32, (b + 1) as f32 / n as f32);
            c.rod(corner(k, u), corner(k + 1, u), 0.045, 4);
            let (p, q) = if (b + k) % 2 == 0 { (k, k + 1) } else { (k + 1, k) };
            c.rod(corner(p, t), corner(q, u), 0.04, 4);
        }
    }
}

/// Warning stripes on the ground from `x0` to `x1`, `w` wide at `z`.
pub(super) fn stripes(c: &mut Clay, x0: f32, x1: f32, z: f32, w: f32, tint: Vec3) {
    c.paint(tint);
    let n = ((x1 - x0) / (w * 1.6)) as usize;
    let step = (x1 - x0) / n as f32;
    c.set(v(x0, G + 0.03, z), FLAT, |c| {
        for k in 0..n {
            let x = k as f32 * step;
            c.mark(&[(x, w / 2.0), (x + step * 0.5, w / 2.0), (x + step, -w / 2.0), (x + step * 0.5, -w / 2.0)]);
        }
    });
}

/// A thin sheet with corners `p` in order round it: cloth, corrugated iron.
pub(super) fn sheet(c: &mut Clay, p: [Vec3; 4], thick: f32) {
    let down = Vec3::Y * thick;
    c.loft(&p.map(|q| q - down), &p);
}

/// Corrugated iron, ribs running from `p[0]` to `p[1]`.
pub(super) fn iron(c: &mut Clay, p: [Vec3; 4], tint: Vec3) {
    c.paint(tint);
    sheet(c, p, 0.08);
    if c.far {
        return;
    }
    let n = (p[0].distance(p[3]) / 0.4).max(2.0) as usize;
    c.paint(tint * 0.8);
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        c.rod(p[0].lerp(p[3], t) + Vec3::Y * 0.02, p[1].lerp(p[2], t) + Vec3::Y * 0.02, 0.05, 4);
    }
}

/// A flat-roofed block with cut corners, as the EU and the APA build: a dark foot, cladding, a
/// kerb and a deck inside it. Returns the height of the deck.
#[allow(clippy::too_many_arguments)]
pub(super) fn block(c: &mut Clay, r: [f32; 4], cut: f32, y0: f32, y1: f32, lean: f32, foot: Vec3, kerb: Vec3) -> f32 {
    c.bevel = 0.07;
    c.paint(foot).plan(y0 - 0.02, y0 + 0.5, 0.04, &oct(grown(r, 0.16), cut));
    clad(c).plan(y0, y1, lean, &oct(r, cut));
    let top = oct(grown(r, 0.08 - lean), cut);
    c.paint(kerb);
    rim(c, &top, y1 - 0.15, 0.5, 0.26);
    c.bevel = 0.03;
    c.stuff(Slot::Deck, Vec3::ONE, 0.3).plan(y1 - 0.05, y1 + 0.06, 0.0, &oct(grown(r, -0.1 - lean), cut));
    y1 + 0.06
}

/// A slab `r` for what isn't square.
pub(super) fn apron(c: &mut Clay, r: [f32; 4], cut: f32) {
    c.speck = 0.9;
    c.bevel = 0.08;
    c.stuff(Slot::Concrete, Vec3::ONE, 0.3).plan(0.0, G, 0.06, &oct(r, cut));
    c.bevel = 0.04;
}

/// A runway along `X`, its markings in `mark`: keys and a number at both ends, a broken line,
/// shoulders, the rubber of many landings, lamps down the sides.
pub(super) fn runway(c: &mut Clay, r: [f32; 4], mark: Vec3) {
    let [x0, x1, z0, z1] = r;
    let (mid, w) = ((z0 + z1) / 2.0, z1 - z0);
    drive(c, r, 0.34);
    c.set(v(0.0, G + 0.032, 0.0), FLAT, |c| {
        let bar =
            |c: &mut Clay, a: f32, b: f32, z: f32, h: f32| c.mark(&[(a, z + h), (b, z + h), (b, z - h), (a, z - h)]);
        c.matte(rgb(0.045, 0.043, 0.04));
        for k in 0..14u32 {
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            let from = (x1 - x0) * (0.17 + 0.16 * scatter(700 + k));
            let long = 1.5 + 2.6 * scatter(720 + k);
            let x = (x0 + x1) / 2.0 + s * ((x1 - x0) / 2.0 - from);
            let z = mid + (0.32 + 0.1 * scatter(740 + k)) * if k % 4 < 2 { 1.0 } else { -1.0 };
            bar(c, x - long / 2.0, x + long / 2.0, z, 0.045);
        }
    });
    c.set(v(0.0, G + 0.04, 0.0), FLAT, |c| {
        c.paint(mark);
        let bar =
            |c: &mut Clay, a: f32, b: f32, z: f32, h: f32| c.mark(&[(a, z + h), (b, z + h), (b, z - h), (a, z - h)]);
        for k in 0..6 {
            let z = mid + (k as f32 - 2.5) * w / 6.6;
            bar(c, x0 + 0.5, x0 + 2.0, z, w * 0.045);
            bar(c, x1 - 2.0, x1 - 0.5, z, w * 0.045);
        }
        for z in [z0 + 0.14, z1 - 0.14] {
            bar(c, x0 + 0.3, x1 - 0.3, z, 0.045);
        }
        for (x, yaw, number) in [(x0 + 2.9, -PI / 2.0, "09"), (x1 - 2.9, PI / 2.0, "27")] {
            c.set(v(x, 0.0, mid), turn(yaw, 0.0, 0.0), |c| c.stencil(number, 1.0));
        }
        let n = ((x1 - x0 - 9.0) / 2.0) as usize;
        for k in 0..n {
            let x = x0 + 4.9 + k as f32 * (x1 - x0 - 9.8) / (n - 1) as f32;
            bar(c, x - 0.55, x + 0.55, mid, 0.09);
        }
    });
    let n = ((x1 - x0) / 2.2) as usize;
    for k in 0..=n {
        let x = x0 + 0.2 + k as f32 * (x1 - x0 - 0.4) / n as f32;
        for z in [z0 - 0.12, z1 + 0.12] {
            c.paint(rgb(0.14, 0.15, 0.15)).turned(v(x, G, z), Vec3::Y, &[(0.0, 0.14), (0.08, 0.11)], 8);
            c.glow().turned(v(x, G + 0.08, z), Vec3::Y, &[(0.0, 0.08), (0.07, 0.06), (0.1, 0.0)], 8);
        }
    }
}

/// A wind sock on a mast at `foot`, streaming along `+X` in rings of `band` and white.
pub(super) fn sock(c: &mut Clay, foot: Vec3, h: f32, band: Vec3) {
    c.metal(rgb(0.35, 0.35, 0.35)).rod(foot, foot + Vec3::Y * h, 0.05, 6);
    let (mut at, mut r) = (foot + v(0.1, h - 0.2, 0.0), 0.26);
    for k in 0..5 {
        let next = at + v(0.36, -0.05 * k as f32, 0.02);
        c.matte(if k % 2 == 0 { band } else { rgb(0.80, 0.79, 0.74) });
        c.turned(at, next - at, &[(0.0, r), (0.37, r - 0.035)], 12);
        (at, r) = (next, r - 0.035);
    }
}

/// A missile standing at `at`, `l` long and `r` thick, along `dir`.
pub(super) fn missile(c: &mut Clay, at: Vec3, dir: Vec3, l: f32, r: f32, body: Vec3, nose: Vec3) {
    c.paint(body);
    let foot = [(0.0, r * 0.7), (l * 0.03, r * 0.86), (l * 0.06, r), (l * 0.7, r)];
    c.turned(at, dir, &foot, 14);
    c.paint(nose);
    let tip = [(l * 0.7, r), (l * 0.8, r * 0.88), (l * 0.9, r * 0.56), (l * 0.97, r * 0.2), (l, 0.0)];
    c.turned(at, dir, &tip, 14);
    c.turned(at, dir, &[(l * 0.34, r * 1.03), (l * 0.38, r * 1.03)], 14);
    let q = Quat::from_rotation_arc(Vec3::Y, dir.normalize());
    for k in 0..4 {
        c.set(at, q * turn((k as f32 + 0.5) * PI / 2.0, 0.0, 0.0), |c| {
            c.slab(-0.04, 0.04, &[(r * 0.8, 0.0), (r * 2.1, 0.0), (r * 2.1, l * 0.07), (r * 0.8, l * 0.19)]);
        });
    }
}
