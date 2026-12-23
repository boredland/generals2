//! The soldiers: one figure a unit, a little larger than life so that he is seen beside a tank.
//! He faces +Z, his right hand on the -X side, his gun modelled as he fires it; `procanim.rs`
//! lowers it when he doesn't. Legs, body and arms are a piece each, as every piece is a draw
//! and there are many soldiers.

use super::kit::*;
use super::tanks::{turn, v};
use super::*;
use crate::models::Limb;

/// The height of the hips and the shoulders.
const HIP: f32 = 1.22;
const SHOULDER: f32 = 1.94;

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

/// Legs in `cloth` and `boots`, padded at the knees in `pad`.
fn legs(c: &mut Clay, cloth: Vec3, boots: Vec3, pad: Vec3) {
    c.speck = 0.3;
    for (limb, s) in [(Limb::LeftLeg, 1.0), (Limb::RightLeg, -1.0)] {
        c.moving(on(limb));
        c.matte(cloth);
        c.turned(v(s * 0.19, HIP, 0.0), v(s * 0.03, -0.58, 0.05), &[(0.0, 0.19), (0.3, 0.17), (0.6, 0.13)], 8);
        c.turned(v(s * 0.22, 0.68, 0.05), v(s * 0.02, -0.5, -0.07), &[(0.0, 0.135), (0.18, 0.14), (0.45, 0.10)], 8);
        c.matte(pad).lump(v(s * 0.22, 0.68, 0.13), FLAT, v(0.22, 0.26, 0.16), 7);
        c.matte(boots);
        c.turned(v(s * 0.24, 0.06, -0.03), Vec3::Y, &[(0.0, 0.12), (0.36, 0.13)], 8);
        c.lump(v(s * 0.24, 0.11, 0.08), FLAT, v(0.24, 0.24, 0.50), 8);
    }
}

/// Hips, chest and neck in `cloth`, and a head.
fn trunk(c: &mut Clay, cloth: Vec3, skin: Vec3) {
    c.moving(on(Limb::Body));
    c.matte(cloth);
    c.lump(v(0.0, 1.27, 0.0), FLAT, v(0.66, 0.44, 0.46), 10);
    c.lump(v(0.0, 1.66, 0.0), FLAT, v(0.78, 0.92, 0.50), 12);
    c.matte(skin);
    c.rod(v(0.0, 1.98, 0.0), v(0.0, 2.2, 0.02), 0.1, 7);
    c.lump(v(0.0, 2.32, 0.04), FLAT, v(0.31, 0.40, 0.35), 10);
}

/// A body-armour vest over the chest, with a row of pouches.
fn vest(c: &mut Clay, tint: Vec3, pouch: Vec3) {
    c.bevel = 0.06;
    c.matte(tint);
    c.tapered(1.36, [-0.35, 0.35, -0.27, 0.29], 2.0, [-0.31, 0.31, -0.22, 0.22]);
    c.bevel = 0.025;
    c.matte(pouch);
    for x in [-0.24, 0.0, 0.24] {
        c.cuboid(v(x, 1.44, 0.32), v(0.19, 0.24, 0.12));
    }
}

/// Team colour on both shoulders, where the steep camera sees it.
fn shoulders(c: &mut Clay) {
    c.team();
    c.both(|c| c.lump(v(0.40, 2.0, 0.0), turn(0.0, 0.0, -0.45), v(0.34, 0.17, 0.40), 9));
}

/// A pack on the back, its lid in the team's colour.
fn pack(c: &mut Clay, tint: Vec3, w: f32, h: f32, d: f32) {
    c.bevel = 0.05;
    let z = -0.24 - d / 2.0;
    c.matte(tint).cuboid(v(0.0, 1.98 - h / 2.0, z), v(w, h, d));
    c.team().cuboid(v(0.0, 2.0, z), v(w * 0.92, 0.08, d * 0.94));
    c.bevel = 0.025;
}

/// Arms from the shoulders to hands at `right` and `left`, sleeves in `cloth`.
fn arms(c: &mut Clay, cloth: Vec3, glove: Vec3, right: Vec3, left: Vec3) {
    for (s, hand) in [(-1.0, right), (1.0, left)] {
        let shoulder = v(s * 0.40, SHOULDER, 0.0);
        let elbow = (shoulder + hand) / 2.0 + v(s * 0.13, -0.2, -0.03);
        c.matte(cloth);
        c.lump(shoulder, FLAT, v(0.27, 0.27, 0.29), 8);
        c.rod(shoulder, elbow, 0.105, 7);
        c.rod(elbow, hand, 0.085, 7);
        c.lump(elbow, FLAT, Vec3::splat(0.21), 7);
        c.matte(glove).lump(hand, FLAT, v(0.17, 0.17, 0.2), 7);
    }
}

/// Where the hands hold a long gun, and its line.
const GRIP: Vec3 = Vec3::new(-0.2, 1.8, 0.48);
const FORE: Vec3 = Vec3::new(-0.16, 1.87, 0.92);
const LINE: Vec3 = Vec3::new(-0.2, 1.94, 0.0);

/// `f` shapes a gun along +Z from the shoulder, in the arms' piece, all of it in dull steel.
fn gun(c: &mut Clay, cloth: Vec3, glove: Vec3, f: impl FnOnce(&mut Clay)) {
    c.moving(on(Limb::Arms(SHOULDER)));
    arms(c, cloth, glove, GRIP, FORE);
    c.matte(steel());
    c.set(LINE, FLAT, f);
}

/// The same for a launcher that rests on the right shoulder.
fn launcher(c: &mut Clay, cloth: Vec3, glove: Vec3, f: impl FnOnce(&mut Clay)) {
    c.moving(on(Limb::Launcher));
    arms(c, cloth, glove, v(-0.38, 1.94, 0.42), v(-0.24, 1.96, 0.74));
    c.set(v(-0.38, 2.14, 0.0), FLAT, f);
}

fn steel() -> Vec3 {
    rgb(0.13, 0.135, 0.14)
}

fn wood() -> Vec3 {
    rgb(0.36, 0.21, 0.11)
}

/// The EU's fatigues, plates and closed helmet with a dark visor.
fn eu_kit(c: &mut Clay) {
    legs(c, eu::slate(), eu::dark(), eu::pale());
    trunk(c, eu::slate(), skin(0));
    vest(c, eu::grey(), eu::slate());
    shoulders(c);
    c.matte(eu::pale());
    c.lump(v(0.0, 2.42, 0.0), FLAT, v(0.45, 0.42, 0.50), 12);
    c.both(|c| c.lump(v(0.2, 2.33, 0.02), FLAT, v(0.1, 0.24, 0.24), 7));
    c.team().lump(v(0.0, 2.56, -0.03), FLAT, v(0.17, 0.2, 0.44), 8);
    c.matte(rgb(0.05, 0.09, 0.12));
    c.lump(v(0.0, 2.36, 0.17), FLAT, v(0.33, 0.16, 0.18), 9);
}

/// The recon trooper: plates, a closed helmet and a short boxy rifle.
pub(super) fn recon_trooper(c: &mut Clay) -> Finish {
    eu_kit(c);
    pack(c, eu::slate(), 0.52, 0.62, 0.24);
    c.matte(eu::dark()).rod(v(0.2, 1.9, -0.4), v(0.24, 2.75, -0.46), 0.02, 5);
    gun(c, eu::slate(), eu::dark(), |c| {
        c.cuboid(v(0.0, 0.0, 0.42), v(0.11, 0.22, 0.80));
        c.matte(eu::grey()).cuboid(v(0.0, 0.03, 0.55), v(0.125, 0.12, 0.42));
        c.matte(steel());
        c.cuboid(v(0.0, -0.17, 0.28), v(0.08, 0.26, 0.14));
        c.rod(v(0.0, 0.03, 0.8), v(0.0, 0.03, 1.32), 0.035, 7);
        c.rod(v(0.0, 0.17, 0.32), v(0.0, 0.17, 0.62), 0.05, 7);
    });
    done(eu::finish())
}

/// The rocket trooper: a square launcher with a sight, reloads in a rack on his back.
pub(super) fn rocket_trooper(c: &mut Clay) -> Finish {
    eu_kit(c);
    pack(c, eu::dark(), 0.50, 0.50, 0.18);
    c.matte(eu::pale());
    for x in [-0.14, 0.14] {
        c.turned(v(x, 1.3, -0.5), Vec3::Y, &[(0.0, 0.09), (0.86, 0.09), (1.02, 0.02)], 8);
    }
    launcher(c, eu::slate(), eu::dark(), |c| {
        c.bevel = 0.04;
        c.matte(eu::pale()).cuboid(v(0.0, 0.05, 0.12), v(0.30, 0.30, 1.75));
        c.matte(eu::slate());
        c.cuboid(v(0.0, 0.05, 1.0), v(0.35, 0.35, 0.14));
        c.cuboid(v(0.0, 0.05, -0.76), v(0.35, 0.35, 0.14));
        c.matte(rgb(0.03, 0.03, 0.03)).cuboid(v(0.0, 0.05, 1.075), v(0.22, 0.22, 0.01));
        c.matte(eu::orange()).cuboid(v(0.0, 0.05, 0.62), v(0.31, 0.31, 0.07));
        c.matte(eu::dark()).cuboid(v(0.22, 0.16, 0.42), v(0.14, 0.18, 0.30));
    });
    done(eu::finish())
}

/// The sniper: a hooded cape of cut strips and a long rifle on a bipod.
pub(super) fn sniper(c: &mut Clay) -> Finish {
    let (moss, dun) = (rgb(0.27, 0.31, 0.23), rgb(0.37, 0.36, 0.27));
    legs(c, eu::slate(), eu::dark(), moss);
    trunk(c, eu::slate(), skin(0));
    vest(c, eu::slate(), eu::dark());
    c.matte(moss);
    c.turned(v(0.0, 1.12, -0.08), Vec3::Y, &[(0.0, 0.50), (0.45, 0.44), (0.82, 0.36), (0.98, 0.15)], 11);
    c.lump(v(0.0, 2.40, -0.04), turn(0.0, -0.2, 0.0), v(0.46, 0.52, 0.52), 11);
    for k in 0..14u32 {
        let (a, y) = (k as f32 * 2.4, 1.2 + scatter(k + 5) * 0.7);
        let out = 0.52 - (y - 1.12) * 0.17;
        let at = v(a.sin() * out, y, a.cos() * out - 0.08);
        c.matte(if k % 2 == 0 { dun } else { moss * 0.75 });
        c.set(at, turn(a, 0.25, 0.2), |c| c.cuboid(Vec3::ZERO, v(0.17, 0.34, 0.03)));
    }
    c.matte(rgb(0.05, 0.09, 0.12)).lump(v(0.0, 2.36, 0.17), FLAT, v(0.27, 0.13, 0.14), 8);
    shoulders(c);
    c.team().lump(v(0.0, 2.63, -0.12), turn(0.0, -0.35, 0.0), v(0.2, 0.12, 0.42), 8);
    gun(c, moss, eu::dark(), |c| {
        c.cuboid(v(0.0, -0.02, 0.32), v(0.09, 0.18, 0.62));
        c.matte(eu::grey()).cuboid(v(0.0, 0.0, 0.78), v(0.10, 0.11, 0.42));
        c.matte(steel());
        c.rod(v(0.0, 0.01, 0.9), v(0.0, 0.01, 1.85), 0.032, 7);
        c.rod(v(0.0, 0.01, 1.8), v(0.0, 0.01, 1.98), 0.055, 7);
        c.turned(
            v(0.0, 0.17, 0.25),
            Vec3::Z,
            &[(0.0, 0.05), (0.1, 0.04), (0.38, 0.04), (0.5, 0.075), (0.58, 0.075)],
            8,
        );
        for x in [-0.12, 0.12] {
            c.rod(v(0.0, -0.03, 1.15), v(x, -0.30, 1.22), 0.02, 5);
        }
    });
    done(eu::finish())
}

/// The APA's long quilted coat, belt and broad steel helmet.
fn apa_kit(c: &mut Clay, coat: Vec3) {
    legs(c, apa::deep(), rgb(0.09, 0.085, 0.08), coat * 0.8);
    trunk(c, coat, skin(1));
    c.matte(coat);
    // The skirt of the coat, open in front.
    c.turned(v(0.0, 0.92, -0.03), Vec3::Y, &[(0.0, 0.41), (0.2, 0.38), (0.45, 0.33)], 10);
    c.bevel = 0.05;
    c.tapered(1.36, [-0.34, 0.34, -0.26, 0.28], 1.98, [-0.32, 0.32, -0.22, 0.22]);
    c.bevel = 0.02;
    c.matte(rgb(0.24, 0.15, 0.09));
    c.turned(v(0.0, 1.32, 0.0), Vec3::Y, &[(0.0, 0.36), (0.1, 0.36)], 10);
    c.matte(apa::bone() * 0.7);
    c.both(|c| c.cuboid(v(0.18, 1.42, 0.33), v(0.24, 0.2, 0.12)));
    shoulders(c);
    // A dished helmet with a brim all round, its crown in the team's colour.
    c.matte(apa::deep());
    c.turned(v(0.0, 2.38, 0.02), Vec3::Y, &[(0.0, 0.33), (0.05, 0.33), (0.09, 0.25), (0.2, 0.22)], 14);
    c.team();
    c.turned(v(0.0, 2.52, 0.02), Vec3::Y, &[(0.0, 0.245), (0.1, 0.20), (0.17, 0.09), (0.18, 0.0)], 14);
}

/// The red guard: coat, bedroll and a long rifle with a bayonet.
pub(super) fn red_guard(c: &mut Clay) -> Finish {
    let coat = rgb(0.33, 0.35, 0.25);
    apa_kit(c, coat);
    c.matte(apa::deep()).cuboid(v(0.0, 1.62, -0.36), v(0.46, 0.44, 0.2));
    c.matte(rgb(0.42, 0.37, 0.26)).rod(v(-0.36, 1.93, -0.37), v(0.36, 1.93, -0.37), 0.13, 9);
    c.matte(apa::red());
    c.turned(v(0.0, 2.0, 0.02), Vec3::Y, &[(0.0, 0.2), (0.07, 0.2), (0.13, 0.13)], 9);
    gun(c, coat, skin(1), |c| {
        c.matte(wood());
        c.slab(-0.05, 0.05, &[(-0.02, -0.12), (0.42, -0.07), (0.42, 0.05), (0.0, 0.05)]);
        c.cuboid(v(0.0, -0.01, 0.95), v(0.1, 0.11, 0.42));
        c.matte(steel());
        c.cuboid(v(0.0, 0.0, 0.58), v(0.09, 0.15, 0.38));
        c.cuboid(v(0.0, -0.18, 0.66), v(0.07, 0.26, 0.13));
        c.rod(v(0.0, 0.02, 1.1), v(0.0, 0.02, 1.52), 0.032, 7);
        c.matte(rgb(0.55, 0.56, 0.56)).cuboid(v(0.0, -0.02, 1.68), v(0.02, 0.06, 0.38));
    });
    done(apa::finish())
}

/// The tank hunter: a fat tube with the rocket's nose out in front, two more on his back.
pub(super) fn tank_hunter(c: &mut Clay) -> Finish {
    let coat = rgb(0.29, 0.31, 0.29);
    apa_kit(c, coat);
    c.matte(apa::deep()).cuboid(v(0.0, 1.6, -0.33), v(0.5, 0.5, 0.16));
    for x in [-0.15, 0.15] {
        c.matte(apa::brick());
        c.turned(v(x, 1.2, -0.48), Vec3::Y, &[(0.0, 0.06), (0.62, 0.06)], 8);
        c.matte(apa::red());
        c.turned(v(x, 1.8, -0.48), Vec3::Y, &[(0.0, 0.06), (0.06, 0.125), (0.24, 0.125), (0.5, 0.0)], 9);
    }
    launcher(c, coat, skin(1), |c| {
        c.matte(apa::steel());
        c.turned(
            v(0.0, 0.03, -0.85),
            Vec3::Z,
            &[(0.0, 0.2), (0.12, 0.14), (1.55, 0.14), (1.6, 0.17), (1.72, 0.17)],
            11,
        );
        c.matte(apa::red());
        c.turned(v(0.0, 0.03, 0.86), Vec3::Z, &[(0.0, 0.12), (0.1, 0.17), (0.28, 0.17), (0.6, 0.02)], 10);
        c.matte(apa::deep());
        c.cuboid(v(0.18, 0.14, 0.4), v(0.12, 0.2, 0.22));
        c.cuboid(v(0.0, -0.16, 0.42), v(0.08, 0.2, 0.1));
        for z in [-0.4, 0.15] {
            c.turned(v(0.0, 0.03, z), Vec3::Z, &[(0.0, 0.155), (0.06, 0.155)], 11);
        }
    });
    done(apa::finish())
}

/// The GLA's loose shirt and trousers, sash and head cloth, whose tail hangs down the back.
fn gla_kit(c: &mut Clay, shirt: Vec3, trousers: Vec3) {
    legs(c, trousers, rgb(0.19, 0.13, 0.09), trousers * 0.8);
    trunk(c, shirt, skin(2));
    c.matte(shirt);
    c.turned(v(0.0, 1.02, 0.0), Vec3::Y, &[(0.0, 0.38), (0.3, 0.34), (0.45, 0.33)], 10);
    c.team();
    c.turned(v(0.0, 1.26, 0.0), Vec3::Y, &[(0.0, 0.37), (0.14, 0.37)], 10);
    c.lump(v(0.0, 2.44, 0.0), turn(0.0, -0.12, 0.0), v(0.44, 0.34, 0.48), 11);
    c.lump(v(0.0, 2.02, 0.01), FLAT, v(0.52, 0.22, 0.48), 10);
    c.set(v(0.05, 2.0, -0.27), turn(0.1, 0.18, 0.1), |c| c.cuboid(Vec3::ZERO, v(0.24, 0.52, 0.05)));
}

/// The rebel: a head cloth, crossed cartridge belts and a rifle with a curved magazine.
pub(super) fn rebel(c: &mut Clay) -> Finish {
    gla_kit(c, gla::tan(), gla::green());
    c.matte(rgb(0.25, 0.16, 0.09));
    for s in [-1.0, 1.0] {
        for z in [0.27, -0.26] {
            c.set(v(0.0, 1.68, z), turn(0.0, 0.0, s * 0.72), |c| c.cuboid(Vec3::ZERO, v(0.11, 0.86, 0.05)));
        }
    }
    c.matte(rgb(0.62, 0.44, 0.16));
    for (s, k) in (-3..=3).flat_map(|k| [(-1.0, k), (1.0, k)]) {
        let at = v(-s * k as f32 * 0.072, 1.68 + k as f32 * 0.082, 0.305);
        c.set(at, turn(0.0, 0.0, s * 0.72), |c| c.cuboid(Vec3::ZERO, v(0.09, 0.04, 0.04)));
    }
    gun(c, gla::tan(), skin(2), |c| {
        c.matte(wood());
        c.slab(-0.04, 0.04, &[(0.0, -0.14), (0.4, -0.05), (0.4, 0.04), (0.0, -0.01)]);
        c.cuboid(v(0.0, 0.0, 0.92), v(0.1, 0.1, 0.32));
        c.matte(steel());
        c.cuboid(v(0.0, 0.0, 0.58), v(0.08, 0.13, 0.38));
        c.slab(-0.035, 0.035, &[(0.58, -0.05), (0.7, -0.05), (0.84, -0.34), (0.73, -0.38)]);
        c.rod(v(0.0, 0.02, 1.05), v(0.0, 0.02, 1.45), 0.03, 7);
        c.cuboid(v(0.0, 0.08, 1.38), v(0.02, 0.12, 0.04));
    });
    done(gla::finish())
}

/// The rocket man: a thin tube with a bulbous grenade in it, three more in a bag.
pub(super) fn rpg(c: &mut Clay) -> Finish {
    gla_kit(c, gla::blue(), gla::sand());
    c.matte(rgb(0.30, 0.20, 0.12));
    c.bevel = 0.05;
    c.tapered(1.38, [-0.33, 0.33, -0.27, 0.28], 1.92, [-0.33, 0.33, -0.23, 0.23]);
    c.matte(gla::sack()).lump(v(0.0, 1.5, -0.40), FLAT, v(0.52, 0.62, 0.30), 9);
    for (x, lean) in [(-0.16, 0.12), (0.0, -0.02), (0.16, -0.14)] {
        c.matte(gla::green() * 0.8);
        c.turned(
            v(x, 1.7, -0.42),
            v(-lean, 1.0, -0.1),
            &[(0.0, 0.04), (0.2, 0.05), (0.3, 0.11), (0.42, 0.10), (0.66, 0.0)],
            8,
        );
    }
    launcher(c, gla::blue(), skin(2), |c| {
        c.matte(gla::green() * 0.7);
        c.turned(
            v(0.0, 0.0, -0.95),
            Vec3::Z,
            &[(0.0, 0.17), (0.18, 0.08), (0.7, 0.075), (0.75, 0.1), (1.2, 0.1), (1.25, 0.075), (1.75, 0.075)],
            9,
        );
        c.matte(wood());
        c.turned(v(0.0, 0.0, -0.2), Vec3::Z, &[(0.0, 0.115), (0.42, 0.115)], 9);
        c.matte(steel());
        c.cuboid(v(0.0, -0.14, 0.42), v(0.06, 0.2, 0.09));
        c.matte(gla::rust());
        c.turned(v(0.0, 0.0, 0.8), Vec3::Z, &[(0.0, 0.05), (0.14, 0.15), (0.34, 0.14), (0.68, 0.01)], 9);
    });
    done(gla::finish())
}

/// The worker: rolled sleeves, a basket of tools and a shovel.
pub(super) fn worker(c: &mut Clay) -> Finish {
    gla_kit(c, gla::sack(), gla::rust());
    // An apron and a wicker basket with what it takes to build a house.
    c.matte(rgb(0.29, 0.19, 0.12));
    c.set(v(0.0, 1.2, 0.3), turn(0.0, -0.08, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.48, 0.80, 0.05)));
    c.matte(rgb(0.48, 0.34, 0.17));
    c.turned(v(0.0, 1.25, -0.5), Vec3::Y, &[(0.0, 0.2), (0.6, 0.29), (0.66, 0.3), (0.66, 0.25), (0.3, 0.2)], 11);
    c.matte(steel());
    c.rod(v(-0.12, 1.4, -0.5), v(-0.22, 2.35, -0.6), 0.025, 6);
    c.cuboid(v(-0.22, 2.35, -0.6), v(0.12, 0.12, 0.32));
    c.matte(wood());
    c.rod(v(0.1, 1.4, -0.5), v(0.2, 2.45, -0.58), 0.045, 6);
    c.rod(v(0.12, 1.4, -0.42), v(0.06, 2.25, -0.38), 0.04, 6);
    c.moving(on(Limb::Arms(SHOULDER)));
    let (right, left) = (v(-0.32, 1.72, 0.42), v(0.3, 1.86, 0.62));
    arms(c, gla::sack(), skin(2), right, left);
    let (butt, neck) = (v(-0.7, 1.6, 0.31), v(0.62, 1.93, 0.72));
    c.matte(wood()).rod(butt, neck, 0.035, 7);
    c.matte(rgb(0.33, 0.32, 0.30));
    c.bevel = 0.01;
    c.set(neck, Quat::from_rotation_arc(Vec3::X, (neck - butt).normalize()), |c| {
        c.cuboid(v(0.05, 0.0, 0.0), v(0.16, 0.09, 0.09));
        c.plan(-0.03, 0.03, 0.0, &[(0.1, -0.17), (0.1, 0.17), (0.4, 0.15), (0.54, 0.0), (0.4, -0.15)]);
    });
    done(gla::finish())
}

/// The EU Commando: no helmet but a bandanna, bare arms, a heavy vest hung with charges and a
/// short gun with a drum.
pub(super) fn eu_commando(c: &mut Clay) -> Finish {
    legs(c, rgb(0.26, 0.28, 0.24), eu::dark(), eu::slate());
    trunk(c, rgb(0.22, 0.24, 0.23), skin(0));
    vest(c, eu::dark(), eu::orange() * 0.6);
    shoulders(c);
    c.matte(rgb(0.2, 0.13, 0.08)).lump(v(0.0, 2.45, -0.03), FLAT, v(0.34, 0.28, 0.38), 10);
    c.team();
    c.turned(v(0.0, 2.38, 0.03), v(0.0, 1.0, -0.12), &[(0.0, 0.185), (0.09, 0.185), (0.1, 0.14)], 12);
    c.set(v(0.03, 2.3, -0.24), turn(0.2, 0.3, 0.15), |c| c.cuboid(Vec3::ZERO, v(0.12, 0.3, 0.03)));
    // The charges he sets: three bricks with a lit timer each, on a rack behind.
    pack(c, eu::slate(), 0.56, 0.6, 0.2);
    for (k, y) in [1.5, 1.68, 1.86].into_iter().enumerate() {
        c.matte(rgb(0.66, 0.60, 0.42)).cuboid(v(0.0, y, -0.5), v(0.42, 0.13, 0.12));
        c.matte(if k == 1 { eu::orange() } else { eu::dark() }).cuboid(v(0.1, y, -0.57), v(0.12, 0.1, 0.04));
    }
    // A knife down the thigh.
    c.matte(steel());
    c.set(v(0.36, 1.12, 0.05), turn(0.0, 0.1, 0.1), |c| c.cuboid(Vec3::ZERO, v(0.05, 0.4, 0.1)));
    gun(c, skin(0), eu::dark(), |c| {
        c.cuboid(v(0.0, 0.0, 0.42), v(0.11, 0.2, 0.74));
        c.rod(v(0.0, 0.02, 0.7), v(0.0, 0.02, 1.5), 0.045, 7);
        c.turned(v(0.0, 0.02, 0.86), Vec3::Z, &[(0.0, 0.07), (0.42, 0.07)], 8);
        c.turned(v(-0.07, -0.18, 0.6), Vec3::X, &[(0.0, 0.17), (0.15, 0.17)], 12);
        c.matte(eu::grey()).cuboid(v(0.0, 0.14, 0.42), v(0.07, 0.09, 0.34));
    });
    done(eu::finish())
}

/// The APA Saboteur: a coat, a satchel of batteries with an aerial, a flat cap, and a computer
/// open on one arm.
pub(super) fn apa_saboteur(c: &mut Clay) -> Finish {
    let coat = rgb(0.23, 0.27, 0.31);
    legs(c, apa::deep(), rgb(0.09, 0.085, 0.08), apa::deep());
    trunk(c, coat, skin(1));
    c.matte(coat);
    c.turned(v(0.0, 0.8, -0.03), Vec3::Y, &[(0.0, 0.43), (0.3, 0.39), (0.6, 0.34)], 10);
    shoulders(c);
    c.matte(apa::bone() * 0.55);
    c.lump(v(0.0, 2.5, 0.0), FLAT, v(0.40, 0.2, 0.42), 11);
    c.cuboid(v(0.0, 2.45, 0.24), v(0.28, 0.03, 0.18));
    // Earphones, and glasses that catch the light.
    c.matte(rgb(0.07, 0.07, 0.07));
    c.both(|c| c.lump(v(0.18, 2.34, 0.02), FLAT, v(0.09, 0.2, 0.18), 7));
    c.matte(rgb(0.55, 0.7, 0.72)).cuboid(v(0.0, 2.36, 0.2), v(0.26, 0.07, 0.04));
    pack(c, apa::steel(), 0.54, 0.66, 0.26);
    c.matte(apa::red());
    for x in [-0.15, 0.0, 0.15] {
        c.rod(v(x, 1.42, -0.52), v(x, 1.78, -0.52), 0.06, 7);
    }
    c.matte(steel());
    c.rod(v(0.2, 1.95, -0.4), v(0.26, 3.0, -0.46), 0.018, 5);
    c.wire(&[v(-0.2, 1.9, -0.45), v(-0.45, 1.7, -0.2), v(-0.35, 1.6, 0.2), v(-0.1, 1.62, 0.5)], 0.025, 5);
    c.moving(on(Limb::Arms(SHOULDER)));
    arms(c, coat, skin(1), v(-0.16, 1.68, 0.5), v(0.22, 1.58, 0.52));
    c.bevel = 0.015;
    c.matte(rgb(0.16, 0.17, 0.18)).cuboid(v(0.04, 1.6, 0.62), v(0.58, 0.05, 0.4));
    c.set(v(0.04, 1.8, 0.84), turn(0.0, 0.3, 0.0), |c| {
        c.cuboid(Vec3::ZERO, v(0.58, 0.4, 0.04));
        c.glow();
        c.cuboid(v(0.0, 0.0, -0.025), v(0.5, 0.32, 0.02));
    });
    done(apa::finish())
}

/// The APA Commando: a slim dark suit, a hood with a red band, a long scarf, tools on the wrist
/// and a pistol she hardly needs.
pub(super) fn apa_commando(c: &mut Clay) -> Finish {
    let suit = rgb(0.105, 0.11, 0.125);
    legs(c, suit, rgb(0.05, 0.05, 0.05), apa::red() * 0.7);
    c.moving(on(Limb::Body));
    c.matte(suit);
    c.lump(v(0.0, 1.27, 0.0), FLAT, v(0.58, 0.42, 0.42), 10);
    c.lump(v(0.0, 1.66, 0.0), FLAT, v(0.64, 0.9, 0.44), 12);
    c.lump(v(0.0, 2.36, -0.01), FLAT, v(0.40, 0.48, 0.44), 12);
    c.matte(skin(1)).lump(v(0.0, 2.33, 0.13), FLAT, v(0.25, 0.26, 0.22), 9);
    c.matte(apa::red());
    c.turned(v(0.0, 2.40, 0.0), v(0.0, 1.0, -0.1), &[(0.0, 0.212), (0.07, 0.212), (0.08, 0.15)], 12);
    c.set(v(0.0, 1.62, 0.02), turn(0.0, 0.0, 0.7), |c| c.cuboid(Vec3::ZERO, v(0.09, 0.95, 0.46)));
    c.turned(v(0.0, 1.32, 0.0), Vec3::Y, &[(0.0, 0.31), (0.09, 0.31)], 10);
    // A scarf in her side's colour, flying out behind.
    c.team();
    c.lump(v(0.0, 2.06, 0.0), FLAT, v(0.46, 0.2, 0.42), 10);
    for (k, (y, z, a)) in [(1.94, -0.36, 0.95), (1.76, -0.62, 1.05), (1.64, -0.92, 1.25)].into_iter().enumerate() {
        c.set(v(0.06 * k as f32, y, z), turn(0.1, a, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.28, 0.36, 0.035)));
    }
    c.both(|c| c.lump(v(0.34, 1.98, 0.0), turn(0.0, 0.0, -0.45), v(0.24, 0.13, 0.3), 8));
    c.moving(on(Limb::Arms(SHOULDER)));
    arms(c, suit, apa::red() * 0.8, v(-0.2, 1.86, 0.78), v(0.16, 1.66, 0.46));
    c.matte(steel());
    c.cuboid(v(-0.2, 1.94, 0.92), v(0.06, 0.1, 0.36));
    c.cuboid(v(-0.2, 1.85, 0.8), v(0.05, 0.16, 0.08));
    c.glow();
    c.set(v(0.14, 1.75, 0.42), turn(0.0, -0.5, 0.0), |c| c.cuboid(Vec3::ZERO, v(0.16, 0.03, 0.2)));
    done(apa::finish())
}

/// The terrorist: a heavy coat over a belt of sticks, wires, and a switch held up.
pub(super) fn terrorist(c: &mut Clay) -> Finish {
    gla_kit(c, rgb(0.34, 0.30, 0.24), gla::rust() * 0.8);
    c.matte(rgb(0.40, 0.33, 0.24));
    c.both(|c| c.set(v(0.29, 1.5, 0.12), turn(0.35, 0.0, 0.05), |c| c.cuboid(Vec3::ZERO, v(0.2, 0.95, 0.34))));
    c.cuboid(v(0.0, 1.45, -0.26), v(0.66, 1.05, 0.12));
    c.matte(rgb(0.62, 0.12, 0.07));
    for k in 0..5 {
        let x = (k as f32 - 2.0) * 0.105;
        c.rod(v(x, 1.42, 0.33), v(x, 1.8, 0.32), 0.05, 7);
        c.rod(v(x, 1.42, -0.38), v(x, 1.8, -0.38), 0.055, 7);
    }
    c.matte(rgb(0.09, 0.08, 0.07));
    c.cuboid(v(0.0, 1.6, 0.36), v(0.58, 0.06, 0.07));
    c.cuboid(v(0.0, 1.6, -0.42), v(0.6, 0.06, 0.07));
    c.wire(&[v(-0.2, 1.8, 0.34), v(-0.3, 2.0, 0.2), v(-0.46, 1.9, 0.12)], 0.02, 5);
    c.glow();
    c.cuboid(v(0.0, 1.5, 0.4), v(0.12, 0.07, 0.03));
    c.moving(on(Limb::Arms(SHOULDER)));
    arms(c, rgb(0.40, 0.33, 0.24), skin(2), v(-0.42, 2.0, 0.62), v(0.36, 1.68, 0.42));
    c.matte(rgb(0.1, 0.1, 0.1)).rod(v(-0.42, 1.92, 0.62), v(-0.42, 2.2, 0.64), 0.05, 7);
    c.matte(rgb(0.8, 0.1, 0.05)).rod(v(-0.42, 2.18, 0.64), v(-0.42, 2.24, 0.645), 0.035, 7);
    done(gla::finish())
}

/// The hijacker: a mechanic's jacket and cap, a crowbar, a bag of number plates.
pub(super) fn hijacker(c: &mut Clay) -> Finish {
    let jacket = rgb(0.20, 0.16, 0.13);
    legs(c, gla::blue() * 0.8, rgb(0.12, 0.09, 0.07), gla::blue() * 0.7);
    trunk(c, jacket, skin(2));
    c.bevel = 0.05;
    c.matte(jacket);
    c.tapered(1.24, [-0.36, 0.36, -0.28, 0.28], 1.98, [-0.33, 0.33, -0.23, 0.23]);
    c.matte(gla::sack()).cuboid(v(0.0, 1.62, 0.27), v(0.14, 0.66, 0.06));
    shoulders(c);
    // A scarf over the mouth, goggles pushed up on the cap.
    c.team();
    c.lump(v(0.0, 2.2, 0.06), FLAT, v(0.36, 0.22, 0.36), 9);
    c.set(v(0.0, 2.05, 0.22), turn(0.0, -0.2, 0.785), |c| c.cuboid(Vec3::ZERO, v(0.24, 0.24, 0.05)));
    c.matte(gla::primer()).lump(v(0.0, 2.47, 0.0), FLAT, v(0.38, 0.24, 0.42), 11);
    c.cuboid(v(0.0, 2.44, 0.24), v(0.26, 0.03, 0.2));
    c.matte(rgb(0.12, 0.2, 0.22));
    c.both(|c| c.turned(v(0.08, 2.52, 0.17), v(0.0, 0.3, 1.0), &[(0.0, 0.08), (0.05, 0.07)], 8));
    c.matte(gla::rust());
    c.lump(v(0.2, 1.3, -0.4), turn(0.0, 0.0, 0.2), v(0.5, 0.44, 0.3), 9);
    c.matte(rgb(0.72, 0.70, 0.62));
    c.set(v(0.16, 1.55, -0.42), turn(0.0, 0.0, 0.3), |c| c.cuboid(Vec3::ZERO, v(0.42, 0.14, 0.03)));
    c.matte(rgb(0.25, 0.16, 0.09));
    c.set(v(0.0, 1.66, 0.0), turn(0.0, 0.0, 0.72), |c| c.cuboid(Vec3::ZERO, v(0.07, 0.98, 0.62)));
    c.moving(on(Limb::Arms(SHOULDER)));
    let (right, left) = (v(-0.34, 1.7, 0.48), v(0.22, 1.72, 0.52));
    arms(c, jacket, rgb(0.14, 0.12, 0.1), right, left);
    c.matte(rgb(0.45, 0.12, 0.08));
    c.wire(&[v(-0.5, 1.66, 0.4), v(0.5, 1.78, 0.66), v(0.62, 1.82, 0.66), v(0.66, 1.92, 0.62)], 0.035, 6);
    done(gla::finish())
}

/// The GLA Saboteur: workman's overalls and a hard hat to pass for one, a tool box in hand and a
/// coil of cable over the shoulder.
pub(super) fn gla_saboteur(c: &mut Clay) -> Finish {
    let cloth = rgb(0.24, 0.31, 0.40);
    legs(c, cloth, rgb(0.17, 0.12, 0.08), cloth * 0.8);
    trunk(c, gla::sack(), skin(2));
    c.bevel = 0.05;
    c.matte(cloth);
    c.tapered(1.2, [-0.35, 0.35, -0.27, 0.28], 1.76, [-0.32, 0.32, -0.23, 0.25]);
    c.both(|c| c.cuboid(v(0.18, 1.86, 0.0), v(0.09, 0.3, 0.52)));
    c.matte(rgb(0.72, 0.52, 0.10));
    c.turned(
        v(0.0, 2.4, 0.02),
        Vec3::Y,
        &[(0.0, 0.30), (0.03, 0.30), (0.05, 0.235), (0.18, 0.2), (0.26, 0.09), (0.27, 0.0)],
        13,
    );
    c.cuboid(v(0.0, 2.58, 0.0), v(0.07, 0.14, 0.36));
    shoulders(c);
    c.team().lump(v(0.0, 2.05, 0.02), FLAT, v(0.44, 0.17, 0.42), 9);
    c.matte(rgb(0.09, 0.08, 0.08));
    for k in 0..3 {
        let o = 0.05 * k as f32;
        let ring: Vec<Vec3> = (0..=8)
            .map(|i| {
                let a = i as f32 * TAU / 8.0;
                v(0.12 + a.cos() * (0.42 - o * 0.3), 1.72 + a.sin() * 0.46, 0.05 - a.cos() * 0.1 + o - 0.05)
            })
            .collect();
        c.wire(&ring, 0.035, 5);
    }
    c.moving(on(Limb::Arms(SHOULDER)));
    arms(c, gla::sack(), skin(2), v(-0.46, 1.36, 0.24), v(0.34, 1.6, 0.46));
    c.bevel = 0.02;
    c.matte(rgb(0.52, 0.12, 0.08)).cuboid(v(-0.48, 1.1, 0.26), v(0.24, 0.26, 0.56));
    c.matte(steel());
    c.wire(&[v(-0.48, 1.22, 0.08), v(-0.48, 1.34, 0.12), v(-0.48, 1.34, 0.4), v(-0.48, 1.22, 0.44)], 0.025, 5);
    c.rod(v(0.34, 1.5, 0.4), v(0.34, 1.86, 0.62), 0.03, 6);
    c.lump(v(0.34, 1.9, 0.64), FLAT, v(0.08, 0.14, 0.14), 6);
    done(gla::finish())
}

/// The GLA Agent: a long desert coat and head cloth and the longest rifle of all, wrapped in rag.
pub(super) fn gla_agent(c: &mut Clay) -> Finish {
    let coat = rgb(0.50, 0.43, 0.31);
    gla_kit(c, coat, gla::rust() * 0.7);
    c.matte(coat);
    c.turned(v(0.0, 0.55, -0.05), Vec3::Y, &[(0.0, 0.5), (0.35, 0.45), (0.8, 0.36)], 11);
    c.matte(rgb(0.42, 0.35, 0.25));
    c.set(v(0.0, 1.62, 0.02), turn(0.0, 0.0, -0.7), |c| c.cuboid(Vec3::ZERO, v(0.12, 1.0, 0.6)));
    c.matte(rgb(0.62, 0.44, 0.16));
    for k in 0..6 {
        let t = (k as f32 - 2.5) * 0.12;
        c.set(v(t * 0.64, 1.62 + t * 0.76, 0.33), turn(0.0, 0.0, -0.7), |c| c.cuboid(Vec3::ZERO, v(0.15, 0.045, 0.05)));
    }
    // A short beard, dark glasses, a bedroll low on the back.
    c.matte(rgb(0.10, 0.075, 0.06)).lump(v(0.0, 2.22, 0.16), FLAT, v(0.24, 0.2, 0.18), 8);
    c.matte(rgb(0.03, 0.03, 0.03)).cuboid(v(0.0, 2.37, 0.21), v(0.27, 0.07, 0.05));
    c.matte(gla::green()).rod(v(-0.34, 1.42, -0.38), v(0.34, 1.42, -0.38), 0.12, 9);
    gun(c, coat, skin(2), |c| {
        c.matte(wood());
        c.slab(-0.045, 0.045, &[(-0.04, -0.15), (0.4, -0.06), (0.4, 0.05), (-0.04, 0.0)]);
        c.cuboid(v(0.0, -0.01, 0.92), v(0.09, 0.1, 0.62));
        c.matte(steel());
        c.cuboid(v(0.0, 0.01, 0.55), v(0.085, 0.13, 0.36));
        c.rod(v(0.0, 0.03, 1.1), v(0.0, 0.03, 2.15), 0.03, 7);
        c.turned(v(0.0, 0.03, 2.05), Vec3::Z, &[(0.0, 0.055), (0.22, 0.055)], 8);
        c.turned(v(0.0, 0.18, 0.3), Vec3::Z, &[(0.0, 0.05), (0.12, 0.04), (0.42, 0.04), (0.56, 0.07), (0.62, 0.07)], 8);
        c.matte(gla::sack());
        for z in [0.8, 1.0, 1.5] {
            c.turned(v(0.0, 0.01, z), v(0.1, 0.0, 1.0), &[(0.0, 0.07), (0.1, 0.07)], 7);
        }
    });
    done(gla::finish())
}

/// The angry mob: a knot of townspeople with whatever they had, one with a banner.
pub(super) fn mob(c: &mut Clay) -> Finish {
    let shirts = [
        gla::sand() * 1.2,
        gla::blue() * 1.2,
        rgb(0.50, 0.24, 0.17),
        rgb(0.66, 0.62, 0.52),
        gla::green() * 1.1,
        rgb(0.36, 0.28, 0.36),
    ];
    let at = [(0.1, 1.75), (-1.5, 0.75), (1.55, 0.6), (-0.75, -0.6), (0.85, -0.95), (-1.6, -1.55)];
    for (k, ((x, z), shirt)) in at.into_iter().zip(shirts).enumerate() {
        let feet = v(x, 0.0, z);
        let on = |limb: Limb| Motion::Soldier { k: k as u8, feet, hip: HIP, limb };
        let trousers = [gla::rust() * 0.8, gla::sack() * 0.7, gla::green() * 0.8][k % 3];
        c.speck = 0.3;
        c.set(feet, FLAT, |c| {
            for (limb, s) in [(Limb::LeftLeg, 1.0), (Limb::RightLeg, -1.0)] {
                c.moving(on(limb));
                c.matte(trousers);
                c.turned(v(s * 0.19, HIP, 0.0), v(s * 0.05, -1.05, 0.0), &[(0.0, 0.19), (0.5, 0.15), (1.1, 0.11)], 7);
                c.matte(rgb(0.17, 0.12, 0.09)).lump(v(s * 0.24, 0.1, 0.06), FLAT, v(0.22, 0.22, 0.46), 7);
            }
            c.moving(on(Limb::Body));
            c.matte(shirt);
            c.lump(v(0.0, 1.27, 0.0), FLAT, v(0.64, 0.42, 0.44), 9);
            c.lump(v(0.0, 1.66, 0.0), FLAT, v(0.72, 0.92, 0.46), 10);
            c.turned(v(0.0, 1.0, 0.0), Vec3::Y, &[(0.0, 0.36), (0.3, 0.33)], 9);
            c.matte(skin([2, 1, 2][k % 3])).lump(v(0.0, 2.3, 0.04), FLAT, v(0.31, 0.42, 0.35), 9);
            if k % 2 == 0 {
                c.team();
                c.lump(v(0.0, 2.45, -0.02), FLAT, v(0.42, 0.3, 0.46), 9);
                c.set(v(0.04, 2.1, -0.25), turn(0.1, 0.2, 0.1), |c| c.cuboid(Vec3::ZERO, v(0.24, 0.5, 0.05)));
            } else {
                c.matte(rgb(0.09, 0.065, 0.05)).lump(v(0.0, 2.42, -0.03), FLAT, v(0.35, 0.28, 0.4), 9);
                c.team();
                c.turned(v(0.0, 1.27, 0.0), Vec3::Y, &[(0.0, 0.355), (0.13, 0.355)], 9);
            }
            // The banner stays up whatever its bearer does.
            if k != 3 {
                c.moving(on(Limb::Arms(SHOULDER)));
            }
            let up = v(-0.42, 2.45, 0.42);
            if k == 3 {
                // The banner, on two poles' worth of broom handle.
                arms(c, shirt, skin(2), v(-0.2, 1.75, 0.45), v(0.16, 2.05, 0.42));
                c.matte(wood()).rod(v(-0.3, 1.5, 0.46), v(0.32, 3.6, 0.36), 0.035, 6);
                c.team();
                c.set(v(0.24, 3.2, 0.37), turn(0.0, 0.0, -0.29), |c| c.cuboid(v(-0.62, 0.0, 0.0), v(1.15, 0.62, 0.04)));
            } else {
                arms(c, shirt, skin(2), if k % 2 == 0 { up } else { v(-0.24, 1.86, 0.62) }, v(0.34, 1.62, 0.4));
                match k {
                    0 | 4 => {
                        // A bottle with a rag alight.
                        c.matte(rgb(0.12, 0.26, 0.14));
                        c.turned(
                            up - Vec3::Y * 0.02,
                            Vec3::Y,
                            &[(0.0, 0.08), (0.24, 0.08), (0.34, 0.03), (0.42, 0.03)],
                            8,
                        );
                        c.matte(rgb(1.0, 0.45, 0.08)).lump(up + Vec3::Y * 0.5, FLAT, v(0.1, 0.24, 0.1), 7);
                    }
                    2 => {
                        c.matte(rgb(0.42, 0.40, 0.37)).lump(up + v(0.0, 0.12, 0.02), FLAT, v(0.26, 0.22, 0.24), 7);
                    }
                    _ => {
                        c.matte(steel()).cuboid(v(-0.24, 1.95, 0.76), v(0.06, 0.1, 0.36));
                        c.cuboid(v(-0.24, 1.86, 0.65), v(0.05, 0.16, 0.08));
                    }
                }
            }
        });
    }
    done(gla::finish())
}
