//! Vehicles run over enemy infantry, and the heaviest over other vehicles, as in Zero Hour
//! (`SquishCollide`).

mod common;

use common::*;
use g2_rules::rules;
use g2_sim::mission::Force;
use g2_sim::world::Event;
use g2_sim::{CommandKind, DefId, EntityId, Faction, Vec2, World};

fn def(name: &str) -> DefId {
    rules().find(name).unwrap_or_else(|| panic!("no {name}"))
}

/// A `vehicle` of P0's drives through eight of `side`'s `men` to a spot behind them. How many are
/// left, how many it ran over, and whether it arrived.
fn drive(vehicle: &str, men: &str, side: u8) -> (World, usize, usize, bool) {
    let mut w = stage(
        &[Faction::Eu, Faction::Gla],
        vec![
            Force::new(0, def("EU Command Center"), 30, 370),
            Force::new(1, def("GLA Command Center"), 370, 30),
            Force::new(0, def(vehicle), 150, 200),
            Force::new(side, def(men), 180, 200).times(8),
        ],
    )
    .w;
    let player = [P0, P1][side as usize];
    let (tank, to) = (first(&w, P0, def(vehicle)), Vec2::from_int(215, 200));
    let there: Vec<EntityId> = all(&w, player, def(men));
    order(&mut w, P0, CommandKind::Move { units: vec![tank], target: to });
    let mut over = 0;
    for _ in 0..20 * S {
        w.step();
        over += w.events().iter().filter(|e| matches!(e, Event::RunOver { by, .. } if *by == tank)).count();
    }
    let left = there.iter().filter(|&&m| w.entity(m).is_some()).count();
    let arrived = w.entity(tank).is_some_and(|e| e.pos.distance(to) < g2_sim::Fx::from_int(4));
    (w, left, over, arrived)
}

/// A dozer has no gun: whoever falls was under it. Its own side's men step aside unhurt.
#[test]
fn a_vehicle_runs_over_the_enemys_men_alone() {
    let (w, left, over, arrived) = drive("EU Bulldozer", "GLA Worker", 1);
    assert!(arrived && over >= 2 && left == 8 - over, "{left} left, {over} run over");
    assert_eq!(w.stats(P0).kills as usize, over);
    let (_, left, over, arrived) = drive("EU Bulldozer", "EU Recon Trooper", 0);
    assert!(arrived && over == 0 && left == 8, "{left} left, {over} run over");
}

/// Heroes take more than a common vehicle, and only the heaviest tank goes over them; what is light
/// goes over nobody.
#[test]
fn how_heavy_it_is_counts() {
    let heavy = |name: &str| rules().def(def(name)).crusher;
    let takes = |name: &str| rules().def(def(name)).crushable;
    for hero in ["EU Commando", "APA Commando", "GLA Agent"] {
        assert!(heavy("EU Aegis Tank") <= takes(hero) && takes(hero) < heavy("APA Heavy Tank"), "{hero}");
    }
    for light in ["GLA Combat Cycle", "EU Sentry Drone", "EU Recon Trooper"] {
        assert_eq!(heavy(light), 0, "{light}");
    }
}

/// A crowd loses its people one after the other, not all at once.
#[test]
fn a_crowd_goes_down_one_by_one() {
    let mob = rules().defs.iter().find(|d| d.crowd > 0).unwrap().name;
    let mut w = stage(
        &[Faction::Eu, Faction::Gla],
        vec![
            Force::new(0, def("EU Command Center"), 30, 370),
            Force::new(1, def("GLA Command Center"), 370, 30),
            Force::new(0, def("APA Heavy Tank"), 160, 200),
            Force::new(1, def(mob), 180, 200),
        ],
    )
    .w;
    let (tank, mob) = (first(&w, P0, def("APA Heavy Tank")), first(&w, P1, def(mob)));
    order(&mut w, P0, CommandKind::Move { units: vec![tank], target: Vec2::from_int(215, 200) });
    let (mut last, mut steps) = (w.entity(mob).unwrap().hp, 0);
    for _ in 0..15 * S {
        w.step();
        let Some(m) = w.entity(mob) else { break };
        let ran = w.events().iter().any(|e| matches!(e, Event::RunOver { man, .. } if *man == mob));
        if ran {
            assert!(m.hp < last && last - m.hp <= w.max_hp(m) / 2, "{} of {last} at once", last - m.hp);
            steps += 1;
        }
        last = m.hp;
    }
    assert!(steps >= 2, "{steps} trodden down");
}

/// `by` of P0's drives over an unarmed match of `side`'s `other`, stood across its way. Whether that
/// is gone, and how often it was run over.
fn meet(by: &str, other: &str, side: u8) -> (bool, usize) {
    let mut w = stage(
        &[Faction::Apa, Faction::Apa],
        vec![
            Force::new(0, def("APA Command Center"), 30, 370),
            Force::new(1, def("APA Command Center"), 370, 30),
            Force::new(0, def(by), 150, 200),
            // Near enough that the tank, which fires as it drives, is over it before it has shot it.
            Force::new(side, def(other), 163, 200),
        ],
    )
    .w;
    let tank = first(&w, P0, def(by));
    let there = all(&w, [P0, P1][side as usize], def(other)).into_iter().find(|&o| o != tank).unwrap();
    let mut over = 0;
    for tick in 0..12 * S {
        // Told again and again, so that it doesn't stop to fight.
        if tick % 10 == 0 {
            w.submit(P0, CommandKind::Move { units: vec![tank], target: Vec2::from_int(230, 200) });
        }
        w.step();
        let ran = |e: &&Event| matches!(e, Event::RunOver { by, man, .. } if *by == tank && *man == there);
        over += w.events().iter().filter(ran).count();
    }
    (w.entity(there).is_none(), over)
}

/// The Heavy Tank drives over any enemy vehicle but another of its kind; no other vehicle does, and
/// it spares its own side's.
#[test]
fn the_heaviest_tank_runs_over_vehicles() {
    for other in ["APA Crane", "GLA Radar Van", "EU Bulldozer", "APA Listening Post"] {
        assert_eq!(meet("APA Heavy Tank", other, 1), (true, 1), "{other}");
        assert_eq!(meet("APA Crane", other, 1), (false, 0), "a crane over a {other}");
        assert_eq!(meet("APA Heavy Tank", other, 0), (false, 0), "its own {other}");
    }
    assert_eq!(meet("APA Heavy Tank", "APA Heavy Tank", 1).1, 0);
    let takes = |name: &str| rules().def(def(name)).crushable;
    let crushes = |name: &str| rules().def(def(name)).crusher;
    for tank in ["APA Warlord Tank", "EU Aegis Tank", "GLA Shrapnel Tank", "GLA Combat Cycle", "EU Sentry Drone"] {
        assert!(takes(tank) < crushes("APA Heavy Tank") && crushes(tank) <= takes(tank), "{tank}");
    }
    for d in rules().defs.iter().filter(|d| d.crusher > 2) {
        assert_eq!(d.crushable, 3, "{}", d.name);
    }
}
