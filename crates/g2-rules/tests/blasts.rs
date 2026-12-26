//! What shots and blasts do besides hitting: stray from infantry, take aim first, and harm the
//! side they come from.

mod common;

use common::*;
use g2_rules::rules;
use g2_sim::defs::Spares;
use g2_sim::mission::Force;
use g2_sim::world::Event;
use g2_sim::{CommandKind, DefId, EntityId, Faction, PlayerId, World};

fn def(name: &str) -> DefId {
    rules().find(name).unwrap_or_else(|| panic!("no {name}"))
}

fn scene(forces: &[(u8, &str, i64, i64)]) -> World {
    let mut all =
        vec![Force::new(0, def("GLA Command Center"), 30, 370), Force::new(1, def("EU Command Center"), 370, 30)];
    all.extend(forces.iter().map(|&(who, name, x, y)| Force::new(who, def(name), x, y)));
    stage(&[Faction::Gla, Faction::Eu], all).w
}

fn the(w: &World, who: PlayerId, name: &str) -> EntityId {
    first(w, who, def(name))
}

fn attack(w: &mut World, who: PlayerId, unit: EntityId, target: EntityId) {
    assert_eq!(order(w, who, CommandKind::Attack { units: vec![unit], target }), vec![]);
}

fn hp(w: &World, id: EntityId) -> i32 {
    w.entity(id).map_or(0, |e| e.hp)
}

/// A rocket buggy's shots at a soldier go up to 20 of Zero Hour's units astray: some hit, others
/// only burst nearby. At
/// a truck every one hits.
#[test]
fn rockets_miss_soldiers_now_and_then() {
    let volley = |name: &str| {
        let buggies = (0..6).map(|k| (0, "GLA Rocket Buggy", 200, 170 + 12 * k));
        let mut w = scene(&buggies.chain([(1, name, 240, 200)]).collect::<Vec<_>>());
        let (t, d) = (the(&w, P1, name), rules().def(def(name)));
        let at = w.entity(t).unwrap().pos;
        let full = rules().def(def("GLA Rocket Buggy")).weapon().unwrap().damage_to(d);
        let (mut fired, mut struck, mut off) = (0, 0, 0.0f32);
        until(&mut w, 20 * S, "death", |w| {
            for e in w.events() {
                match *e {
                    Event::Struck { def: by, at: spot, .. } if by == def("GLA Rocket Buggy") => {
                        fired += 1;
                        off = off.max(spot.distance(at).to_f32() * 4.0);
                    }
                    Event::Hit { damage, target, .. } if target == t => struck += (damage == full) as u32,
                    _ => {}
                }
            }
            w.entity(t).is_none()
        });
        (fired, struck, off)
    };
    let (fired, struck, off) = volley("EU Bulldozer");
    assert!(fired == struck && off == 0.0, "{struck} of {fired}, {off} off");
    let (fired, struck, off) = volley("EU Rocket Trooper");
    assert!(0 < struck && struck < fired, "{struck} of {fired}");
    assert!((10.0..20.1).contains(&off), "{off} off");
}

/// The rocket launcher aims for half a second before it fires.
#[test]
fn the_rocket_launcher_takes_aim() {
    let mut w =
        scene(&[(0, "GLA Rocket Artillery", 200, 200), (0, "GLA Radar Van", 250, 200), (1, "EU Barracks", 270, 200)]);
    let (gun, t) = (the(&w, P0, "GLA Rocket Artillery"), the(&w, P1, "EU Barracks"));
    let aim = rules().def(def("GLA Rocket Artillery")).weapon().unwrap().aim_ticks;
    assert_eq!(aim, S / 2);
    w.submit(P0, CommandKind::Attack { units: vec![gun], target: t });
    let from = until(&mut w, 10 * S, "aim", |w| w.entity(gun).unwrap().aim.is_some());
    let waited = until(&mut w, 2 * S, "shot", |w| {
        w.events().iter().any(|e| matches!(e, Event::Fired { shooter, .. } if *shooter == gun))
    });
    assert_eq!(waited, aim, "after {from}");
}

/// A terrorist's pack spares other terrorists, but not the rebel beside them; its owner gets
/// neither a kill nor points for that one.
#[test]
fn a_bomb_harms_its_own_side() {
    let mut w = scene(&[
        (0, "GLA Terrorist", 200, 200),
        (0, "GLA Terrorist", 200, 203),
        (0, "GLA Rebel", 203, 200),
        (1, "EU Bulldozer", 206, 206),
    ]);
    let (rebel, t) = (the(&w, P0, "GLA Rebel"), the(&w, P1, "EU Bulldozer"));
    let bomb = the(&w, P0, "GLA Terrorist");
    attack(&mut w, P0, bomb, t);
    until(&mut w, 10 * S, "the blast", |w| all(w, P0, def("GLA Terrorist")).len() < 2);
    run(&mut w, 2);
    assert!(w.entity(rebel).is_none(), "the rebel stands");
    assert_eq!(all(&w, P0, def("GLA Terrorist")).len(), 1);
    assert!(hp(&w, t) < rules().def(def("EU Bulldozer")).hp);
    let s = w.stats(P0);
    assert_eq!((s.kills, s.units_lost), (w.entity(t).is_none() as u32, 2));
}

/// Poison lies there for everyone: a rebel who walks into his own side's falls ill.
#[test]
fn poison_takes_no_sides() {
    let mut w =
        scene(&[(0, "GLA Mobile Chemist", 200, 200), (0, "GLA Rebel", 219, 200), (1, "EU Rocket Trooper", 222, 200)]);
    let (tank, rebel, t) =
        (the(&w, P0, "GLA Mobile Chemist"), the(&w, P0, "GLA Rebel"), the(&w, P1, "EU Rocket Trooper"));
    attack(&mut w, P0, tank, t);
    run(&mut w, S / 2);
    let whole = rules().def(def("GLA Rebel")).hp;
    assert!(hp(&w, rebel) < whole, "{} of {whole}", hp(&w, rebel));
}

/// Mines and Short Fuse's suicide packs are the only blasts that spare all of their side.
#[test]
fn few_blasts_spare_their_side() {
    let side: Vec<&str> =
        rules().defs.iter().filter(|d| d.blast.is_some_and(|b| b.spares == Spares::Side)).map(|d| d.name).collect();
    assert!(side.contains(&"GLA Terrorist") && side.contains(&"GLA Rebel"), "{side:?}");
    assert!(!side.contains(&"GLA Blast Trap") && !side.contains(&"GLA Bomb Truck"), "{side:?}");
}
