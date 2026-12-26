//! The AntiOrcCoalition's own tricks (docs/AOC.md): bees, a van full of drones, a missile one can
//! shoot down, ramming, mines, bugs and towing.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::rules;
use g2_sim::command::{Aim, Reject};
use g2_sim::link::WARNING;
use g2_sim::mission::Force;
use g2_sim::world::Event;
use g2_sim::{CommandKind, DefId, EntityId, Faction, PlayerId, Vec2, World};

/// A stage with `forces`, a building of each side's in a corner.
fn scene(other: Faction, forces: Vec<Force>) -> Stage {
    let theirs = rules().command_center(other);
    let mut all = vec![Force::new(0, AOC_CC, 30, 370), Force::new(1, theirs, 370, 30)];
    all.extend(forces);
    stage(&[Faction::Aoc, other], all)
}

fn does(w: &mut World, unit: EntityId, ability: &str, aim: Aim) -> Vec<Reject> {
    let d = rules().def(w.entity(unit).unwrap().def);
    let slot = d.abilities.iter().position(|a| a.name == ability).unwrap_or_else(|| panic!("no {ability}")) as u8;
    order(w, P0, CommandKind::Ability { units: vec![unit], slot, aim })
}

fn attack(w: &mut World, unit: EntityId, target: EntityId) {
    assert_eq!(order(w, P0, CommandKind::Attack { units: vec![unit], target }), vec![]);
}

fn hp(w: &World, id: EntityId) -> i32 {
    w.entity(id).map_or(0, |e| e.hp)
}

fn count(w: &World, owner: PlayerId, def: DefId) -> usize {
    all(w, owner, def).len()
}

fn find(name: &str) -> DefId {
    rules().find(name).unwrap_or_else(|| panic!("no {name}"))
}

/// Bees get past a Shadow Tank, whose beam finds nothing in them, and past an outage.
#[test]
fn nothing_jams_a_bee() {
    let forces = vec![Force::new(0, AOC_BEEKEEPER, 100, 200), Force::new(1, APA_SHADOW, 200, 200)];
    let mut w = scene(Faction::Apa, forces).w;
    let (keeper, tank) = (first(&w, P0, AOC_BEEKEEPER), first(&w, P1, APA_SHADOW));
    while w.outage().is_none() {
        w.step();
    }
    let full = hp(&w, tank);
    let target = Vec2::from_int(200, 200);
    w.submit(P0, CommandKind::AttackMove { units: vec![keeper], target });
    run(&mut w, WARNING);
    let mut most = 0;
    while w.link_down() {
        w.step();
        most = most.max(count(&w, P0, AOC_BEE));
    }
    assert!((1..=4).contains(&most), "{most} at once");
    assert!(hp(&w, tank) <= full - 4 * 30 * 100, "{} of {full}", hp(&w, tank));
}

/// What a van in disguise passes for, it is until it is told whom to attack; then six drones leave
/// it, and no more for a minute. Five fit in.
#[test]
fn a_special_delivery_comes_as_somebody_else() {
    let mut forces = vec![Force::new(0, AOC_DELIVERY, 100, 200), Force::new(1, APA_WARLORD, 60, 200)];
    forces.push(Force::new(1, APA_FACTORY, 150, 200));
    forces.push(Force::new(0, AOC_EAVESDROPPER, 125, 245));
    forces.extend((0..6).map(|i| Force::new(0, AOC_VOLUNTEER, 90 + 3 * i, 180)));
    let mut s = scene(Faction::Apa, forces);
    let w = &mut s.w;
    let (van, tank, goal) = (first(w, P0, AOC_DELIVERY), first(w, P1, APA_WARLORD), first(w, P1, APA_FACTORY));
    assert_eq!(does(w, van, "Disguise", Aim::Unit(tank)), vec![]);
    run(w, 5 * S);
    assert_eq!((w.entity(van).unwrap().disguise, count(w, P0, AOC_FPV)), (Some(APA_WARLORD), 0), "it waits");
    let men = all(w, P0, AOC_VOLUNTEER);
    order(w, P0, CommandKind::Garrison { units: men, container: van });
    until(w, 30 * S, "five inside", |w| w.occupants(van).len() == 5);
    let (mut sent, mut before) = (0, 0);
    attack(w, van, goal);
    for _ in 0..20 * S {
        w.step();
        let now = count(w, P0, AOC_FPV);
        sent += now.saturating_sub(before);
        before = now;
    }
    assert_eq!((sent, w.entity(van).unwrap().disguise), (6, None));
    s.replays();
}

/// The Budget Cruise's missile does its harm if it gets there, and guns that see it coming bring
/// it down.
#[test]
fn a_cruise_missile_can_be_shot_down() {
    for guns in [0, 6] {
        let mut forces = vec![Force::new(0, AOC_BUDGET_CRUISE, 100, 200), Force::new(0, AOC_EAVESDROPPER, 120, 250)];
        forces.push(Force::new(1, APA_FACTORY, 175, 200));
        forces.extend((0..guns).map(|i| Force::new(1, APA_GATLING, 172, 175 + 5 * i)));
        let mut w = scene(Faction::Apa, forces).w;
        let (truck, goal) = (first(&w, P0, AOC_BUDGET_CRUISE), first(&w, P1, APA_FACTORY));
        let full = hp(&w, goal);
        attack(&mut w, truck, goal);
        until(&mut w, 10 * S, "a missile", |w| count(w, P0, AOC_CRUISE_MISSILE) > 0);
        until(&mut w, 10 * S, "its end", |w| count(w, P0, AOC_CRUISE_MISSILE) == 0);
        assert_eq!(hp(&w, goal) < full, guns == 0, "{guns} guns");
    }
}

/// A Swatter flies into a helicopter by itself and is gone; of three only as many go as it takes.
/// It has nothing for the ground.
#[test]
fn a_swatter_rams_what_flies() {
    let heli = find("EU Longbow");
    let mut forces = vec![Force::new(1, heli, 200, 200), Force::new(1, find("EU Bulldozer"), 170, 230)];
    forces.extend((0..5).map(|i| Force::new(0, AOC_SWATTER, 150, 190 + 5 * i)));
    let mut w = scene(Faction::Eu, forces).w;
    let target = first(&w, P1, heli);
    let full = hp(&w, target);
    let ran = |w: &World| {
        w.events().iter().any(|e| matches!(e, Event::Hit { target: t, damage, .. } if *t == target && *damage > 0))
    };
    until(&mut w, 20 * S, "a hit", ran);
    assert!(hp(&w, target) < full);
    until(&mut w, 20 * S, "the helicopter's end", |w| w.entity(target).is_none());
    let left = count(&w, P0, AOC_SWATTER);
    assert!(left >= 1, "one each hit is enough");
    run(&mut w, 5 * S);
    assert_eq!(count(&w, P0, AOC_SWATTER), left, "they leave the ground alone");
}

/// Eight mines come to lie below a Babushka; an enemy's tank sets them off, her own doesn't.
#[test]
fn a_babushka_lays_mines() {
    let forces = vec![
        Force::new(0, AOC_BABUSHKA, 160, 200),
        Force::new(0, AOC_TRACTOR, 200, 230),
        Force::new(1, APA_HARVESTER, 200, 100),
    ];
    let mut s = scene(Faction::Apa, forces);
    let w = &mut s.w;
    let (drone, own, tank) = (first(w, P0, AOC_BABUSHKA), first(w, P0, AOC_TRACTOR), first(w, P1, APA_HARVESTER));
    let at = Vec2::from_int(200, 200);
    assert_eq!(does(w, drone, "Lay Mines", Aim::Point(at)), vec![]);
    until(w, 10 * S, "mines", |w| !w.mines().is_empty());
    let laid = w.mines().len();
    assert!((5..=8).contains(&laid), "{laid}");
    assert!(w.mines().iter().all(|m| m.owner == P0 && m.at.distance(at).to_f32() <= 10.1));
    assert_eq!(does(w, drone, "Lay Mines", Aim::Point(at)), vec![Reject::AbilityNotReady]);
    walk(w, own, at);
    assert_eq!(w.mines().len(), laid);
    walk(w, own, Vec2::from_int(230, 260));
    let full = hp(w, tank);
    w.submit(P1, CommandKind::Move { units: vec![tank], target: at });
    until(w, 60 * S, "a mine to go off", |w| w.mines().len() < laid && hp(w, tank) < full);
    s.replays();
}

/// There is nobody to kill or throw out in what drives itself.
#[test]
fn robots_have_no_crew() {
    use g2_sim::defs::Act;
    let r = rules();
    for (def, robot) in [(AOC_DOORSTOP, true), (AOC_TORPEDO, true), (AOC_HAND_ME_DOWN, false)] {
        assert_eq!((Act::Hijack.takes(r.def(def)), Act::Unman.takes(r.def(def))), (!robot, !robot), "{def:?}");
    }
}

/// She shows her player what a building sees for two minutes and is still there; a detector of its
/// owner's side ends it.
#[test]
fn a_bug_sees_what_the_building_sees() {
    let radar = APA_LISTENING_POST;
    for found in [false, true] {
        let mut forces = vec![Force::new(0, AOC_NEIGHBOUR, 180, 200), Force::new(1, APA_FACTORY, 200, 200)];
        if found {
            forces.push(Force::new(1, radar, 280, 280));
        }
        let mut s = scene(Faction::Apa, forces);
        let w = &mut s.w;
        let (she, there) = (first(w, P0, AOC_NEIGHBOUR), first(w, P1, APA_FACTORY));
        assert_eq!(does(w, she, "Bug Building", Aim::Unit(there)), vec![]);
        until(w, 30 * S, "the bug", |w| !w.bugs().is_empty());
        walk(w, she, Vec2::from_int(60, 200));
        let at = w.entity(there).unwrap().pos;
        assert!(w.vision(P0).is_visible(at));
        if found {
            let van = first(w, P1, radar);
            w.submit(P1, CommandKind::Move { units: vec![van], target: Vec2::from_int(215, 225) });
            until(w, 60 * S, "the find", |w| w.bugs().is_empty());
        } else {
            until(w, 121 * S, "its end", |w| w.bugs().is_empty());
        }
        run(w, 2);
        assert!(!w.vision(P0).is_visible(at) && w.entity(she).is_some());
        s.replays();
    }
}

/// Bees in the hatch, the crew gets out, and the Tractor hooks on: it is still a Tractor, and has a
/// tank. One with its crew in it stays where it is.
#[test]
fn a_tractor_tows_an_empty_tank() {
    let forces = vec![
        Force::new(0, AOC_BEEKEEPER, 150, 200),
        Force::new(0, AOC_TRACTOR, 120, 200),
        Force::new(1, APA_WARLORD, 190, 200),
    ];
    let mut s = scene(Faction::Apa, forces);
    let w = &mut s.w;
    let (keeper, tractor) = (first(w, P0, AOC_BEEKEEPER), first(w, P0, AOC_TRACTOR));
    let tank = first(w, P1, APA_WARLORD);
    assert_eq!(does(w, tractor, "Tow Vehicle", Aim::Unit(tank)), vec![Reject::InvalidTarget]);
    assert_eq!(does(w, keeper, "Kill Vehicle Crew", Aim::Unit(tank)), vec![]);
    until(w, 10 * S, "an empty tank", |w| w.crewless(tank));
    assert_eq!(does(w, tractor, "Tow Vehicle", Aim::Unit(tank)), vec![]);
    until(w, 60 * S, "the tow", |w| w.entity(tank).unwrap().owner == Some(P0));
    assert_eq!(count(w, P0, AOC_TRACTOR), 1);
    s.replays();
}

/// At what she points out everyone fires half again as fast, and nobody sees who points.
#[test]
fn a_neighbour_marks_and_stays_hidden() {
    let forces = vec![Force::new(0, AOC_NEIGHBOUR, 170, 200), Force::new(1, APA_FACTORY, 200, 200)];
    let mut w = scene(Faction::Apa, forces).w;
    let (she, there) = (first(&w, P0, AOC_NEIGHBOUR), first(&w, P1, APA_FACTORY));
    attack(&mut w, she, there);
    until(&mut w, 20 * S, "a mark", |w| {
        w.entity(there).unwrap().status_percent(g2_sim::defs::StatusKind::Marked) == 150
    });
    assert!(!w.sees(P1, w.entity(she).unwrap()));
}

/// The same scene with Hard playing the AntiOrcCoalition.
fn played(other: Faction, forces: Vec<Force>) -> Stage {
    let mut s = scene(other, forces);
    s.setup.players[0].ai = Some(g2_sim::AiLevel::Hard);
    s.w = World::with_mission(&s.setup, s.rules, g2_sim::MissionId(0), g2_sim::mission::Difficulty::Normal);
    s
}

/// The AI keeps its Swatters at home until something flies in, and sends no more than it takes.
#[test]
fn the_ai_sends_swatters_at_aircraft() {
    let mut forces: Vec<Force> = (0..5).map(|i| Force::new(0, AOC_SWATTER, 6 + 6 * i, 385)).collect();
    forces.push(Force::new(1, EU_LONGBOW, 95, 330));
    // Somebody has to see it.
    forces.push(Force::new(0, AOC_VOLUNTEER, 75, 345));
    let mut s = played(Faction::Eu, forces);
    let w = &mut s.w;
    let plane = first(w, P1, EU_LONGBOW);
    let ram = rules().def(AOC_SWATTER).weapon().unwrap().damage_to(rules().def(EU_LONGBOW));
    let takes = (hp(w, plane) as usize).div_ceil(ram as usize);
    let mut most = 0;
    until(w, 20 * S, "the end of it", |w| {
        most = most.max(w.entities().filter(|e| e.def == AOC_SWATTER && e.order.target() == Some(plane)).count());
        hp(w, plane) == 0
    });
    assert!((1..=takes).contains(&most), "{most} sent, {takes} would do");
    assert!(count(w, P0, AOC_SWATTER) >= 5 - takes);
    s.replays();
}

/// Its Neighbour bugs what the enemy works in, its Beekeeper empties a tank that a Tractor then
/// fetches, and its Torpedo goes for what it is near.
#[test]
fn the_ai_spies_tows_and_rams() {
    let forces = vec![
        Force::new(0, AOC_NEIGHBOUR, 230, 60),
        Force::new(0, AOC_BEEKEEPER, 60, 330),
        Force::new(0, AOC_TRACTOR, 50, 340),
        Force::new(0, AOC_TRACTOR, 60, 350),
        Force::new(0, AOC_TRACTOR, 70, 360),
        Force::new(1, APA_WARLORD, 90, 320),
        Force::new(1, APA_FACTORY, 260, 60),
        Force::new(0, AOC_TORPEDO, 340, 200),
        Force::new(1, APA_POWER, 370, 200),
    ];
    let mut s = played(Faction::Apa, forces);
    let w = &mut s.w;
    let (tank, plant) = (first(w, P1, APA_WARLORD), first(w, P1, APA_POWER));
    let (works, full) = (first(w, P1, APA_FACTORY), hp(w, plant));
    let (mut bug, mut towed, mut rammed) = (false, false, false);
    until(w, 90 * S, "all three", |w| {
        bug |= w.bugs().iter().any(|b| b.owner == P0 && b.on == works);
        towed |= w.entity(tank).is_some_and(|t| t.owner == Some(P0));
        rammed |= hp(w, plant) < full && count(w, P0, AOC_TORPEDO) == 0;
        if w.tick() == 89 * S {
            println!("bug {bug}, towed {towed}, rammed {rammed}");
        }
        bug && towed && rammed
    });
    s.replays();
}
