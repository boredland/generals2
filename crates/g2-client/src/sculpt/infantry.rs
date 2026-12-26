//! The soldiers: one figure a unit, a little larger than life so that he is seen beside a tank.
//! He faces +Z, his right hand on the -X side, his gun modelled as he fires it; `procanim.rs`
//! lowers it when he doesn't. Legs, body and arms are a piece each, as every piece is a draw
//! and there are many soldiers; for the same reason they are all cloth and team colour.
//! Here is what a figure is put together from; each side's men have a file of their own.

mod aoc_men;
mod apa_men;
mod eu_men;
mod gla_men;

pub(super) use aoc_men::*;
pub(super) use apa_men::*;
pub(super) use eu_men::*;
pub(super) use gla_men::*;

use super::kit::*;
use super::tanks::{turn, v};
use super::*;
use crate::models::Limb;

/// The height of the hips and the shoulders.
const HIP: f32 = 1.22;
const SHOULDER: f32 = 1.94;

/// Where a long gun lies: along +Z from here, held at `GRIP` and `FORE`.
const LINE: Vec3 = Vec3::new(-0.2, 1.94, 0.0);
const GRIP: Vec3 = Vec3::new(-0.2, 1.81, 0.47);
const FORE: Vec3 = Vec3::new(-0.17, 1.83, 0.86);

fn on(limb: Limb) -> Motion {
    Motion::Soldier { k: 0, feet: Vec3::ZERO, hip: HIP, limb }
}

/// Soldiers aren't scaled up as vehicles are, and what shades them is close.
fn done(fin: Finish) -> Finish {
    Finish { scale: 1.0, dust_height: 0.5, reach: 0.5, ..fin }
}

fn skin(k: usize) -> Vec3 {
    [rgb(0.60, 0.43, 0.32), rgb(0.62, 0.46, 0.33), rgb(0.44, 0.30, 0.21)][k]
}

fn steel() -> Vec3 {
    rgb(0.13, 0.135, 0.14)
}

fn wood() -> Vec3 {
    rgb(0.36, 0.21, 0.11)
}

fn black() -> Vec3 {
    rgb(0.05, 0.05, 0.05)
}

fn brass() -> Vec3 {
    rgb(0.62, 0.44, 0.16)
}

/// A body part drawn along `path`, each point with its half width across `side` and its half
/// depth, smoothed between them; `loose` cloth creases by that share.
fn limb(c: &mut Clay, side: Vec3, path: &[(Vec3, f32, f32)], sides: usize, full: f32, loose: f32) {
    const STEPS: usize = 3;
    let last = path.len() - 1;
    let point = |k: usize| Vec4::new(path[k].0.x, path[k].0.y, path[k].0.z, path[k].1);
    let mut line = Vec::new();
    for k in 0..last {
        let (a, b, d, e) = (point(k.saturating_sub(1)), point(k), point(k + 1), point((k + 2).min(last)));
        for s in 0..STEPS + usize::from(k + 1 == last) {
            let t = s as f32 / STEPS as f32;
            let p = (b * 2.0
                + (d - a) * t
                + (a * 2.0 - b * 5.0 + d * 4.0 - e) * t * t
                + (b * 3.0 - a - d * 3.0 + e) * t * t * t)
                / 2.0;
            line.push((p.truncate(), p.w, path[k].2 + (path[k + 1].2 - path[k].2) * t));
        }
    }
    let rings: Vec<_> = (0..line.len())
        .map(|k| {
            let dir = (line[(k + 1).min(line.len() - 1)].0 - line[k.saturating_sub(1)].0).normalize();
            let x = (side - dir * side.dot(dir)).normalize();
            (line[k].0, x * line[k].1, dir.cross(x) * line[k].2)
        })
        .collect();
    c.skin(&rings, sides, full, |along, a| {
        // Creases run round the limb at a slant and cross each other.
        1.0 + loose * (0.6 * (2.0 * a + 2.1 * along).sin() + 0.5 * (a * 3.0 - 1.35 * along + 1.0).sin())
    });
}

/// Level rings `(y, z, half width, half depth)` about the middle: trunk, collar, helmet.
fn rounds(c: &mut Clay, rings: &[(f32, f32, f32, f32)], sides: usize, full: f32, loose: f32) {
    let rings: Vec<_> = rings.iter().map(|&(y, z, w, d)| (v(0.0, y, z), Vec3::X * w, Vec3::Z * d)).collect();
    c.skin(&rings, sides, full, |along, a| 1.0 + loose * ((2.0 * a + 1.9 * along).sin() + (3.0 * a - along).cos()));
}

/// `f` in a frame whose ground lies against something: `y` out of it, `x` to its side, `-z` up.
fn against(c: &mut Clay, at: Vec3, yaw: f32, back: f32, f: impl FnOnce(&mut Clay)) {
    c.set(at, turn(yaw, PI / 2.0 - back, 0.0), f);
}

/// The middle joint of a limb from `a` to `b` of two lengths, bent towards `pole`.
fn joint(a: Vec3, b: Vec3, upper: f32, lower: f32, pole: Vec3) -> Vec3 {
    let d = (b - a).length().min((upper + lower) * 0.995);
    let dir = (b - a).normalize();
    let along = (d * d + upper * upper - lower * lower) / (2.0 * d);
    let out = (pole - dir * pole.dot(dir)).normalize();
    a + dir * along + out * (upper * upper - along * along).max(0.0).sqrt()
}

/// How a trouser leg ends.
#[derive(Clone, Copy)]
enum Shin {
    /// Bloused over the boot, with hard pads on knee and shin.
    Pads(Vec3),
    /// Wound in cloth from the knee down.
    Wraps(Vec3),
    /// Hanging over the shoe.
    Loose,
}

/// Trousers and boots; `sides` under ten is for one of a crowd, who gets no laces.
#[derive(Clone, Copy)]
struct Legs {
    cloth: Vec3,
    boot: Vec3,
    shin: Shin,
    sides: usize,
}

/// Both legs in a fighting stance, the left foot forward.
fn stand(c: &mut Clay, w: Legs) {
    c.speck = 0.3;
    for (s, foot, limb) in [(1.0, v(0.25, 0.0, 0.17), Limb::LeftLeg), (-1.0, v(-0.27, 0.0, -0.17), Limb::RightLeg)] {
        c.moving(on(limb));
        leg(c, s, foot, w);
    }
}

/// One leg, its foot at `foot`.
fn leg(c: &mut Clay, s: f32, foot: Vec3, Legs { cloth, boot, shin, sides }: Legs) {
    let hip = v(s * 0.165, HIP + 0.05, 0.0);
    let ankle = foot + v(0.0, 0.2, -0.05);
    let knee = joint(hip, ankle, 0.555, 0.55, v(s * 0.25, 0.0, 1.0));
    let (thigh, calf) = (|t: f32| hip.lerp(knee, t), |t: f32| knee.lerp(ankle, t));
    let upper = [(hip, 0.165, 0.19), (thigh(0.4), 0.158, 0.178), (thigh(0.8), 0.128, 0.142), (knee, 0.118, 0.13)];
    let back = Vec3::Z * 0.02;
    let lower = match shin {
        Shin::Pads(_) => [(calf(0.3) - back, 0.122, 0.142), (calf(0.72), 0.124, 0.136), (calf(0.84), 0.085, 0.095)],
        Shin::Wraps(_) => [(calf(0.2) - back, 0.118, 0.138), (calf(0.32) - back, 0.1, 0.118), (calf(0.5), 0.08, 0.09)],
        Shin::Loose => [(calf(0.3) - back, 0.122, 0.14), (calf(0.75), 0.118, 0.132), (calf(1.12), 0.112, 0.13)],
    };
    c.matte(cloth);
    limb(c, Vec3::X, &[&upper[..], &lower].concat(), sides, 2.2, if matches!(shin, Shin::Loose) { 0.07 } else { 0.05 });
    if let Shin::Wraps(tint) = shin {
        c.matte(tint);
        for k in 0..7 {
            let at = |t: f32| calf(0.26 + (k as f32 + t) * 0.085) - back * (1.0 - k as f32 / 7.0);
            let w = 0.112 - (k as f32 - 1.5).abs() * 0.006;
            limb(c, Vec3::X, &[(at(-0.1), w, w * 1.12), (at(1.0), w * 0.97, w * 1.08)], sides, 2.0, 0.0);
        }
    }

    // Boots: a shaft, laces, a shaped foot on a thick sole.
    c.matte(boot);
    let shaft = if matches!(shin, Shin::Loose) { 0.8 } else { 1.0 };
    let shaft = [(0.0, 0.105), (0.12, 0.1), (0.22, 0.112), (0.24, 0.09)].map(|(y, r)| (y * shaft, r * shaft));
    c.turned(foot + v(0.0, 0.15, -0.05), Vec3::Y, &shaft, sides);
    c.set(foot, turn(s * 0.2, 0.0, 0.0), |c| {
        let ring = |z: f32, y: f32, w: f32, h: f32| (v(0.0, y, z), Vec3::X * w, Vec3::Y * h);
        c.skin(
            &[
                ring(-0.17, 0.11, 0.05, 0.06),
                ring(-0.14, 0.125, 0.088, 0.09),
                ring(-0.02, 0.14, 0.092, 0.105),
                ring(0.12, 0.105, 0.105, 0.075),
                ring(0.24, 0.085, 0.1, 0.055),
                ring(0.3, 0.075, 0.06, 0.035),
            ],
            sides.min(10),
            2.6,
            |_, _| 1.0,
        );
        if sides < 10 {
            return;
        }
        c.matte(boot * 0.55);
        c.plan(
            0.0,
            0.05,
            0.0,
            &[
                (-0.07, -0.18),
                (0.07, -0.18),
                (0.1, -0.05),
                (0.115, 0.14),
                (0.07, 0.31),
                (-0.07, 0.31),
                (-0.115, 0.14),
                (-0.1, -0.05),
            ],
        );
        for k in 0..3 {
            c.cuboid(v(0.0, 0.225 - k as f32 * 0.028, 0.035 + k as f32 * 0.05), v(0.1, 0.02, 0.02));
        }
    });
    let Shin::Pads(pad) = shin else { return };
    let along = (ankle - knee).normalize();
    let tip = along.z.atan2(-along.y);
    c.matte(boot);
    limb(c, Vec3::X, &[(knee + Vec3::Y * 0.09, 0.132, 0.145), (knee + Vec3::Y * 0.05, 0.13, 0.145)], 10, 2.0, 0.0);
    limb(c, Vec3::X, &[(knee - Vec3::Y * 0.1, 0.13, 0.145), (knee - Vec3::Y * 0.14, 0.13, 0.145)], 10, 2.0, 0.0);
    c.matte(pad);
    against(c, knee + v(s * 0.02, 0.0, 0.105), s * 0.15, 0.0, |c| {
        c.bevel = 0.02;
        c.plan(
            0.0,
            0.075,
            0.035,
            &[(-0.07, -0.15), (0.07, -0.15), (0.115, -0.04), (0.09, 0.11), (-0.09, 0.11), (-0.115, -0.04)],
        );
        c.matte(pad * 0.75).cuboid(v(0.0, 0.075, -0.02), v(0.1, 0.02, 0.1));
    });
    c.matte(pad);
    against(c, calf(0.42) + v(0.0, 0.0, 0.1), s * 0.15, tip, |c| {
        c.plan(0.0, 0.04, 0.025, &[(-0.08, -0.11), (0.08, -0.11), (0.055, 0.12), (-0.055, 0.12)]);
    });
}

/// What an arm wears: `fore` other than `cloth` is a sleeve rolled to the elbow, and any of
/// them the same as `hand` is bare. `sides` under ten is for one of a crowd.
#[derive(Clone, Copy)]
struct Sleeve {
    cloth: Vec3,
    fore: Vec3,
    hand: Vec3,
    pad: Option<Vec3>,
    sides: usize,
}

/// A long sleeve in `cloth` down to a hand or glove in `hand`.
fn sleeve(cloth: Vec3, hand: Vec3) -> Sleeve {
    Sleeve { cloth, fore: cloth, hand, pad: None, sides: 10 }
}

/// An arm to `hand` from `from`, bent down and out, whose fingers close on what it holds,
/// turned by `grip`.
fn arm(c: &mut Clay, s: f32, from: Vec3, hand: Vec3, grip: Quat, w: Sleeve) {
    let elbow = joint(from, hand, 0.51, 0.5, v(s * 0.55, -1.0, -0.1));
    let wrist = elbow.lerp(hand, 0.82);
    let root = from + v(-s * 0.05, 0.03, 0.0);
    // Rounded off above, as the arm turns down in its shoulder when the gun is lowered.
    let cap = root - (elbow - from).normalize() * 0.085;
    let (bare, rolled) = (w.cloth == w.hand, w.fore != w.cloth);
    if bare || rolled {
        c.matte(w.fore);
        let below = [
            (elbow, 0.076, 0.08),
            (elbow.lerp(wrist, 0.3), 0.088, 0.086),
            (elbow.lerp(wrist, 0.65), 0.072, 0.07),
            (wrist, 0.052, 0.056),
            (hand, 0.045, 0.05),
        ];
        limb(c, Vec3::Y, &below, w.sides, 2.0, 0.0);
    }
    c.matte(w.cloth);
    let upper: &[_] = if bare {
        &[
            (root, 0.115, 0.125),
            (from.lerp(elbow, 0.2), 0.122, 0.125),
            (from.lerp(elbow, 0.42), 0.092, 0.095),
            (from.lerp(elbow, 0.65), 0.098, 0.1),
            (elbow, 0.074, 0.078),
        ]
    } else if rolled {
        &[
            (root, 0.115, 0.125),
            (from.lerp(elbow, 0.3), 0.11, 0.115),
            (from.lerp(elbow, 0.75), 0.1, 0.105),
            (from.lerp(elbow, 0.95), 0.104, 0.108),
        ]
    } else {
        &[
            (root, 0.115, 0.125),
            (from.lerp(elbow, 0.3), 0.108, 0.11),
            (from.lerp(elbow, 0.75), 0.09, 0.093),
            (elbow, 0.092, 0.095),
            (elbow.lerp(wrist, 0.35), 0.092, 0.095),
            (wrist, 0.066, 0.062),
        ]
    };
    limb(c, Vec3::Y, &[&[(cap, 0.055, 0.06)], upper].concat(), w.sides, 2.0, if bare { 0.0 } else { 0.06 });
    if rolled {
        let (a, dir) = (from.lerp(elbow, 0.84), (elbow - from).normalize());
        c.matte(w.cloth * 0.85);
        c.turned(a, dir, &[(0.0, 0.1), (0.015, 0.118), (0.075, 0.118), (0.09, 0.09)], w.sides);
    }
    if let Some(pad) = w.pad {
        let out = (elbow - (from + hand) / 2.0).normalize();
        c.matte(pad).lump(elbow + out * 0.055, Quat::from_rotation_arc(Vec3::Y, out), v(0.17, 0.1, 0.19), 8);
    }
    c.matte(w.hand);
    if w.fore != w.hand {
        let dir = (hand - elbow).normalize();
        c.turned(wrist - dir * 0.05, dir, &[(0.0, 0.074), (0.07, 0.078), (0.1, 0.06), (0.16, 0.055)], w.sides.min(9));
    }
    c.set(hand, grip, |c| {
        c.lump(Vec3::ZERO, FLAT, v(0.115, 0.17, 0.14), w.sides.min(8));
        if w.sides < 10 {
            return;
        }
        for k in 0..4 {
            let y = 0.06 - k as f32 * 0.04;
            c.wire(&[v(-s * 0.03, y, 0.05), v(-s * 0.075, y, 0.055), v(-s * 0.085, y, 0.0)], 0.022, 5);
        }
        c.wire(&[v(0.0, 0.05, -0.05), v(s * 0.05, 0.085, 0.02)], 0.026, 5);
    });
}

/// How a rifleman's chest is turned: into the shot, the left shoulder leading.
fn chest() -> Quat {
    turn(-0.3, 0.0, 0.0)
}

fn shoulder(chest: Quat, s: f32) -> Vec3 {
    chest * v(s * 0.385, 1.92, 0.0)
}

/// Both arms to `right` and `left`, from a chest turned by `chest`.
fn reach(c: &mut Clay, chest: Quat, w: Sleeve, right: Vec3, left: Vec3) {
    arm(c, -1.0, shoulder(chest, -1.0), right, FLAT, w);
    arm(c, 1.0, shoulder(chest, 1.0), left, turn(0.0, 0.0, 0.7), w);
}

/// Arms on a long gun, which `f` shapes along +Z from the shoulder; it starts in dull steel.
fn gun(c: &mut Clay, w: Sleeve, f: impl FnOnce(&mut Clay)) {
    c.moving(on(Limb::Arms(SHOULDER)));
    reach(c, chest(), w, GRIP, FORE);
    c.bevel = 0.012;
    c.matte(steel());
    c.set(LINE, FLAT, f);
}

/// The same for a launcher that rests on the right shoulder.
fn launcher(c: &mut Clay, w: Sleeve, f: impl FnOnce(&mut Clay)) {
    c.moving(on(Limb::Launcher));
    reach(c, chest(), w, v(-0.37, 1.95, 0.42), v(-0.33, 1.98, 0.76));
    c.bevel = 0.02;
    c.matte(steel());
    c.set(v(-0.37, 2.2, 0.0), FLAT, f);
}

/// Hips in `cloth` and a buckled belt over them, in the body's piece.
fn hips(c: &mut Clay, cloth: Vec3, belt: Vec3) {
    c.moving(on(Limb::Body));
    pelvis(c, cloth, 14);
    c.matte(belt);
    rounds(c, &[(1.31, 0.0, 0.298, 0.222), (1.385, 0.0, 0.292, 0.216)], 14, 2.4, 0.0);
    c.cuboid(v(0.0, 1.348, 0.222), v(0.1, 0.07, 0.03));
}

fn pelvis(c: &mut Clay, cloth: Vec3, sides: usize) {
    c.matte(cloth);
    let rings = [
        (1.04, 0.0, 0.14, 0.12),
        (1.1, 0.0, 0.26, 0.2),
        (1.22, 0.0, 0.295, 0.215),
        (1.34, 0.0, 0.275, 0.2),
        (1.44, 0.0, 0.265, 0.19),
    ];
    rounds(c, &rings, sides, 2.3, 0.012);
}

/// Pouches of the widths given at the angles round the belt.
fn pouches(c: &mut Clay, tint: Vec3, at: &[(f32, f32)]) {
    for &(a, w) in at {
        c.set(v(a.sin() * 0.3, 1.27, a.cos() * 0.225), turn(a, 0.0, 0.0), |c| {
            c.matte(tint).cuboid(v(0.0, 0.0, 0.045), v(w, 0.17, 0.1));
            c.matte(tint * 0.7).cuboid(v(0.0, 0.06, 0.05), v(w + 0.015, 0.06, 0.115));
        });
    }
}

/// The chest up to the neck, in its own frame.
fn ribs(c: &mut Clay, cloth: Vec3, sides: usize, loose: f32) {
    c.matte(cloth);
    let rings = [
        (1.38, 0.0, 0.265, 0.19),
        (1.55, 0.0, 0.29, 0.2),
        (1.74, 0.0, 0.34, 0.215),
        (1.9, 0.0, 0.37, 0.205),
        (2.0, -0.01, 0.31, 0.17),
        (2.07, 0.0, 0.17, 0.13),
        (2.12, 0.01, 0.125, 0.12),
    ];
    rounds(c, &rings, sides, 2.4, loose);
}

/// Something stuffed, standing about `at`.
fn sack(c: &mut Clay, at: Vec3, w: f32, h: f32, d: f32) {
    let ring = |t: f32, k: f32| (at + Vec3::Y * h * (t - 0.5), Vec3::X * w * k / 2.0, Vec3::Z * d * k / 2.0);
    let rings = [ring(0.0, 0.8), ring(0.06, 0.95), ring(0.3, 1.04), ring(0.6, 1.0), ring(0.9, 0.96), ring(1.0, 0.82)];
    c.skin(&rings, 14, 4.0, |along, a| 1.0 + 0.015 * (3.0 * a + 2.0 * along).sin());
}

/// Cloth hanging from `top` to `hem`, both `(y, z, half width, half depth)`: open by `gap` at
/// the angle `open` round the body, in `folds` that deepen by `deep` towards the hem.
fn skirt(
    c: &mut Clay,
    [top, hem]: [(f32, f32, f32, f32); 2],
    (open, gap): (f32, f32),
    (folds, deep): (f32, f32),
    steps: (usize, usize),
) {
    c.sheet(steps, 0.022, |u, t| {
        let gap = gap * (0.35 + 0.65 * t);
        let a = open + gap / 2.0 + u * (TAU - gap);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let r = 1.0 + deep * t * ((folds * a + 1.3 * (2.0 * a).sin()).cos() + 0.4 * (folds * 0.5 * a + 1.0).sin());
        v(
            a.sin() * mix(top.2, hem.2) * r,
            mix(top.0, hem.0) + 0.012 * t * (folds * a).sin(),
            mix(top.1, hem.1) + a.cos() * mix(top.3, hem.3) * r,
        )
    });
}

/// A cloth's loose end `w` wide along `path`, tapering to `tip` of that, rippling as it hangs.
fn tail(c: &mut Clay, path: &[Vec3], wide: Vec3, w: f32, tip: f32) {
    let last = path.len() - 1;
    c.sheet((3, last * 2), 0.02, |u, t| {
        let at = t * last as f32;
        let k = (at as usize).min(last - 1);
        let along = (path[k + 1] - path[k]).normalize();
        let out = along.cross(wide).normalize();
        let half = w * (1.0 + (tip - 1.0) * t);
        path[k].lerp(path[k + 1], at - k as f32)
            + wide * (u - 0.5) * half
            + out * 0.02 * (u * 7.0 + t * 6.0).sin() * t.min(0.5)
    });
}

/// Over the shoulder on side `s` and down to the other hip, in front from first to last.
fn slung(s: f32) -> [Vec3; 7] {
    [
        v(s * 0.2, 2.075, 0.03),
        v(s * 0.19, 2.02, 0.17),
        v(s * 0.1, 1.86, 0.235),
        v(0.0, 1.7, 0.245),
        v(-s * 0.14, 1.54, 0.225),
        v(-s * 0.26, 1.42, 0.14),
        v(-s * 0.315, 1.38, 0.0),
    ]
}

/// A belt slung over the shoulder on side `s`, all the way round.
fn sling(c: &mut Clay, s: f32, w: f32, t: f32) {
    let front = slung(s);
    hug(c, &front, w, t);
    hug(c, &front.map(|p| p * v(1.0, 1.0, -1.0)), w, t);
}

/// Cartridges side by side on such a belt.
fn cartridges(c: &mut Clay, s: f32, n: usize) {
    c.matte(brass());
    let front = slung(s);
    for k in 0..n {
        let at = 1.1 + k as f32 / n as f32 * 3.9;
        let i = at as usize;
        let mid = front[i].lerp(front[i + 1], at - i as f32);
        let out = v(mid.x, 0.0, mid.z * 1.8).normalize();
        let side = (front[i + 1] - front[i]).cross(out).normalize();
        let mid = mid + out * 0.03;
        c.turned(mid - side * 0.055, side, &[(0.0, 0.017), (0.075, 0.017), (0.11, 0.005)], 6);
    }
}

/// Half width and half depth, at height `y`, of a jacket worn over the chest.
fn jacket(y: f32) -> (f32, f32) {
    const CUT: [(f32, f32, f32); 6] = [
        (2.07, 0.21, 0.165),
        (2.0, 0.345, 0.2),
        (1.9, 0.4, 0.235),
        (1.74, 0.375, 0.25),
        (1.55, 0.345, 0.25),
        (1.3, 0.335, 0.25),
    ];
    let k = CUT.windows(2).position(|s| y >= s[1].0).unwrap_or(CUT.len() - 2);
    let (a, b) = (CUT[k], CUT[k + 1]);
    let t = (a.0 - y) / (a.0 - b.0);
    (a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t)
}

/// Neck and face, with ears, a nose, and eyes under brows in `hair`; `beard` covers the jaw.
fn face(c: &mut Clay, tone: Vec3, hair: Vec3, beard: bool, sides: usize) {
    c.matte(tone);
    let rings = [
        (2.02, 0.0, 0.09, 0.09),
        (2.12, 0.02, 0.085, 0.085),
        (2.16, 0.055, 0.1, 0.12),
        (2.2, 0.06, 0.12, 0.14),
        (2.3, 0.05, 0.14, 0.155),
        (2.45, 0.03, 0.14, 0.16),
    ];
    rounds(c, &rings, sides, 2.2, 0.0);
    c.lump(v(0.0, 2.275, 0.215), FLAT, v(0.05, 0.08, 0.06), 6);
    c.matte(black());
    c.both(|c| c.lump(v(0.055, 2.318, 0.193), FLAT, v(0.05, 0.028, 0.03), 5));
    if sides >= 12 {
        c.both(|c| {
            c.matte(tone).lump(v(0.145, 2.3, 0.03), turn(0.3, 0.0, 0.0), v(0.035, 0.085, 0.06), 6);
            c.matte(hair).cuboid(v(0.058, 2.35, 0.197), v(0.07, 0.018, 0.03));
        });
    }
    if beard {
        c.matte(hair);
        let rings = [
            (2.1, 0.07, 0.06, 0.08),
            (2.14, 0.065, 0.115, 0.14),
            (2.21, 0.06, 0.133, 0.152),
            (2.27, 0.04, 0.148, 0.145),
        ];
        rounds(c, &rings, sides, 2.2, 0.03);
    }
}

/// A head of short hair.
fn hair(c: &mut Clay, tint: Vec3, sides: usize) {
    c.matte(tint);
    let rings = [
        (2.24, -0.05, 0.12, 0.11),
        (2.34, -0.03, 0.152, 0.155),
        (2.42, 0.0, 0.158, 0.182),
        (2.51, 0.0, 0.142, 0.17),
        (2.56, -0.01, 0.09, 0.115),
        (2.575, -0.01, 0.0, 0.0),
    ];
    rounds(c, &rings, sides, 2.2, 0.025);
}

/// The outline of a box `2w` by `2d` about `z`, its corners cut.
fn oct_(w: f32, d: f32, cut: f32, z: f32) -> [(f32, f32); 8] {
    super::yard::oct([-w, w, z - d, z + d], cut)
}
