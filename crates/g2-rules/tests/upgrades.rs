//! What research and fittings bring besides better figures: other armour and weapons, mines, rods,
//! netting, traps, and an Overlord's three towers.

mod common;

use common::*;
use g2_rules::rules;
use g2_sim::command::{Aim, Reject};
use g2_sim::defs::{DamageKind, HP_SCALE, UpgradeId};
use g2_sim::mission::Force;
use g2_sim::world::Event;
use g2_sim::{CommandKind, DefId, EntityId, Faction, Fx, PlayerId, Vec2, World};

fn def(name: &str) -> DefId {
    rules().find(name).unwrap_or_else(|| panic!("no {name}"))
}

/// The first two sides' forces, a building of one of them ("…CC") in each corner included.
fn scene(sides: [Faction; 2], forces: &[(u8, &str, i64, i64)]) -> World {
    let cc = |f| match f {
        Faction::Eu => "EU Command Center",
        Faction::Apa => "APA Command Center",
        Faction::Gla => "GLA Command Center",
        Faction::Aoc => "AOC Dugout",
    };
    let mut all = vec![Force::new(0, def(cc(sides[0])), 30, 370), Force::new(1, def(cc(sides[1])), 370, 30)];
    all.extend(forces.iter().map(|&(who, name, x, y)| Force::new(who, def(name), x, y)));
    stage(&sides, all).w
}

fn the(w: &World, who: PlayerId, name: &str) -> EntityId {
    first(w, who, def(name))
}

fn research(w: &mut World, who: PlayerId, at: &str, name: &str) {
    let producer = the(w, who, at);
    let upgrade = UpgradeId(rules().upgrades.iter().position(|u| u.name == name).unwrap() as u16);
    assert_eq!(order(w, who, CommandKind::Research { producer, upgrade }), vec![]);
    until(w, 90 * S, name, |w| w.player(who).upgrades.contains(&upgrade));
}

fn does(w: &mut World, who: PlayerId, unit: EntityId, name: &str, aim: Aim) -> Vec<Reject> {
    let d = rules().def(w.entity(unit).unwrap().def);
    let slot = d.abilities.iter().position(|a| a.name == name).unwrap_or_else(|| panic!("{} has no {name}", d.name));
    order(w, who, CommandKind::Ability { units: vec![unit], slot: slot as u8, aim })
}

/// Drives up until the target is in sight, then attacks it.
fn attack(w: &mut World, who: PlayerId, unit: EntityId, target: EntityId) {
    let to = w.entity(target).unwrap().pos;
    if !w.sees(who, w.entity(target).unwrap()) {
        order(w, who, CommandKind::Move { units: vec![unit], target: to });
        until(w, 60 * S, "sight of it", |w| w.sees(who, w.entity(target).unwrap()));
    }
    assert_eq!(order(w, who, CommandKind::Attack { units: vec![unit], target }), vec![]);
}

fn hp(w: &World, id: EntityId) -> i32 {
    w.entity(id).map_or(0, |e| e.hp) / HP_SCALE
}

use Faction::{Apa, Eu, Gla};

#[test]
fn figures_that_research_replaces() {
    let mut w = scene(
        [Eu, Gla],
        &[
            (0, "EU Tech Lab", 60, 300),
            (0, "EU Airfield", 60, 200),
            (0, "EU Recon Trooper", 200, 200),
            (0, "EU Longbow", 200, 220),
            (1, "GLA Tech Lab", 330, 100),
            (1, "GLA Black Market", 330, 160),
            (1, "GLA Worker", 200, 30),
            (1, "GLA Barracks", 280, 30),
        ],
    );
    let takes = |w: &World, id, kind: DamageKind| w.resists_of(w.entity(id).unwrap())[kind as usize];
    let (man, copter) = (the(&w, P0, "EU Recon Trooper"), the(&w, P0, "EU Longbow"));
    assert_eq!((takes(&w, man, DamageKind::Poison), takes(&w, man, DamageKind::Flame)), (100, 150));
    research(&mut w, P0, "EU Tech Lab", "Chemical Suits");
    assert_eq!((takes(&w, man, DamageKind::Poison), takes(&w, man, DamageKind::Flame)), (20, 150));
    research(&mut w, P0, "EU Airfield", "Countermeasures");
    assert_eq!(takes(&w, copter, DamageKind::Gatling), 75);

    let (barracks, cc) = (the(&w, P1, "GLA Barracks"), the(&w, P1, "GLA Command Center"));
    research(&mut w, P1, "GLA Tech Lab", "Fortified Structures");
    assert_eq!(takes(&w, barracks, DamageKind::ArmourPiercing), 75);
    assert_eq!(takes(&w, cc, DamageKind::Explosion), 60);
    let worker = the(&w, P1, "GLA Worker");
    let speed = |w: &World| (w.speed_of(w.entity(worker).unwrap()).0 * 1_200) >> 16;
    assert_eq!(speed(&w), 249);
    research(&mut w, P1, "GLA Black Market", "Worker Shoes");
    assert_eq!(speed(&w), 300);
}

/// 60 more a load.
#[test]
fn supply_lines_pay_more_a_load() {
    let mut w = scene([Eu, Gla], &[(0, "EU Tech Lab", 60, 300), (0, "EU Supply Center", 100, 330)]);
    research(&mut w, P0, "EU Tech Lab", "Supply Lines");
    let center = the(&w, P0, "EU Supply Center");
    let harvester = train(&mut w, center, def("EU Harvester"));
    let pile = w.nearest_pile(w.entity(harvester).unwrap().pos).unwrap();
    order(&mut w, P0, CommandKind::Gather { units: vec![harvester], pile });
    for _ in 0..240 * S {
        w.step();
        let paid = w.events().iter().find_map(|e| match *e {
            Event::Delivered { credits, .. } => Some(credits),
            _ => None,
        });
        if let Some(credits) = paid {
            assert_eq!(credits, 660);
            return;
        }
    }
    panic!("nothing delivered");
}

/// A kill is worth twice the experience.
#[test]
fn advanced_training_teaches_twice_as_much() {
    let gained = |train: bool| {
        let mut w = scene(
            [Eu, Gla],
            &[(0, "EU Tech Lab", 60, 300), (0, "EU Aegis Tank", 200, 200), (1, "GLA Technical", 380, 380)],
        );
        if train {
            research(&mut w, P0, "EU Tech Lab", "Advanced Training");
        }
        let (tank, foe) = (the(&w, P0, "EU Aegis Tank"), the(&w, P1, "GLA Technical"));
        attack(&mut w, P1, foe, tank);
        until(&mut w, 120 * S, "a kill", |w| w.entity(foe).is_none());
        w.entity(tank).unwrap().experience
    };
    let plain = gained(false);
    assert!(plain > 0);
    assert_eq!(gained(true), 2 * plain);
}

/// Its missile reaches what flies.
#[test]
fn a_fox_with_a_missile_hits_aircraft() {
    let mut w =
        scene([Eu, Eu], &[(0, "EU War Factory", 60, 300), (0, "EU Fox LRV", 60, 200), (1, "EU Longbow", 340, 200)]);
    let (fox, copter) = (the(&w, P0, "EU Fox LRV"), the(&w, P1, "EU Longbow"));
    research(&mut w, P0, "EU War Factory", "TOW Missile");
    order(&mut w, P1, CommandKind::Move { units: vec![copter], target: Vec2::from_int(100, 200) });
    let whole = hp(&w, copter);
    until(&mut w, 60 * S, "a hit on it", |w| hit(w, fox, copter));
    // 50 of explosion, of which a helicopter takes 130%.
    assert_eq!(whole - hp(&w, copter), 65);
}

/// A rocket first, then the gun while the next is loaded.
#[test]
fn a_scorpion_opens_with_its_rocket() {
    let mut w = scene(
        [Gla, Eu],
        &[(0, "GLA Tech Lab", 60, 300), (0, "GLA Scorpion Tank", 60, 200), (1, "EU Cannon Turret", 200, 200)],
    );
    research(&mut w, P0, "GLA Tech Lab", "Scorpion Rocket");
    research(&mut w, P0, "GLA Tech Lab", "Toxin Shells");
    let (tank, foe) = (the(&w, P0, "GLA Scorpion Tank"), the(&w, P1, "EU Cannon Turret"));
    let whole = hp(&w, foe);
    attack(&mut w, P0, tank, foe);
    let rocket = |w: &World| w.bolts().iter().any(|b| b.shooter == tank && b.weapon.is_missile());
    until(&mut w, 60 * S, "a shot", |w| w.bolts().iter().any(|b| b.shooter == tank));
    assert!(rocket(&w), "the rocket is its first");
    // The shells after it are faster, and there first.
    until(&mut w, 3 * S, "a shell", |w| hit(w, tank, foe));
    let shell = whole - hp(&w, foe);
    let mut most = 0;
    until(&mut w, 3 * S, "the rocket", |w| {
        most = most.max(whole - hp(w, foe));
        !rocket(w)
    });
    assert!(shell > 0 && most >= 5 * shell, "{shell}, then {most}");
    assert!(!w.clouds().is_empty(), "they leave poison");
}

/// About three missiles in ten are drawn off.
#[test]
fn flares_draw_missiles_off() {
    let mut w = scene([Eu, Gla], &[(0, "EU Airfield", 60, 300), (1, "GLA Rocket Site", 200, 200)]);
    research(&mut w, P0, "EU Airfield", "Countermeasures");
    let field = the(&w, P0, "EU Airfield");
    let (mut hits, mut off) = (0, 0);
    for _ in 0..6 {
        let copter = train(&mut w, field, def("EU Longbow"));
        order(&mut w, P0, CommandKind::Move { units: vec![copter], target: Vec2::from_int(200, 170) });
        for _ in 0..60 * S {
            w.step();
            for e in w.events() {
                match *e {
                    Event::Hit { target, .. } if target == copter => hits += 1,
                    Event::Intercepted { by, .. } if by == copter => off += 1,
                    _ => {}
                }
            }
            if w.entity(copter).is_none() {
                break;
            }
        }
    }
    let share = off * 100 / (hits + off);
    assert!(hits + off > 20 && (12..=50).contains(&share), "{off} of {}", hits + off);
}

/// Bunker busters drive out whoever is in a building, hurt.
#[test]
fn bunker_busters_empty_a_building() {
    let mut w = scene(
        [Eu, Apa],
        &[
            (0, "EU Airfield", 60, 300),
            (0, "EU Stealth Helicopter", 60, 300),
            (0, "EU Fox LRV", 200, 262),
            (1, "APA Bunker", 200, 200),
            (1, "APA Red Guard", 200, 188),
        ],
    );
    let (bunker, man) = (the(&w, P1, "APA Bunker"), the(&w, P1, "APA Red Guard"));
    order(&mut w, P1, CommandKind::Garrison { units: vec![man], container: bunker });
    until(&mut w, 20 * S, "a man inside", |w| w.entity(man).unwrap().inside.is_some());
    research(&mut w, P0, "EU Airfield", "Bunker Busters");
    // The Fox only looks.
    let (plane, fox) = (the(&w, P0, "EU Stealth Helicopter"), the(&w, P0, "EU Fox LRV"));
    walk(&mut w, fox, Vec2::from_int(200, 240));
    attack(&mut w, P0, plane, bunker);
    until(&mut w, 60 * S, "the man out", |w| w.entity(man).is_none_or(|m| m.inside.is_none()));
    assert!(w.entity(bunker).is_some(), "it still stands");
    run(&mut w, 2);
    assert!(hp(&w, man) <= 20, "{}", hp(&w, man));
}

/// Nuclear tanks are faster and go up when destroyed; before the research they do neither.
#[test]
fn nuclear_tanks_drive_faster_and_blow_up() {
    let mut w = scene(
        [Apa, Apa],
        &[
            (0, "APA Nuclear Silo", 60, 300),
            (0, "APA Warlord Tank", 100, 280),
            (1, "APA Warlord Tank", 210, 200),
            (1, "APA Warlord Tank", 210, 212),
            (1, "APA Warlord Tank", 210, 188),
        ],
    );
    let (tank, foe) = (the(&w, P0, "APA Warlord Tank"), the(&w, P1, "APA Warlord Tank"));
    let speed = |w: &World, id| w.speed_of(w.entity(id).unwrap());
    let slow = speed(&w, tank);
    research(&mut w, P0, "APA Nuclear Silo", "Nuclear Tanks");
    assert_eq!(speed(&w, foe), slow, "only its own side's");
    let ratio = speed(&w, tank).0 * 100 / slow.0;
    assert!((139..=140).contains(&ratio), "{ratio}");
    // Two of the three lose their fight, one after the other; none of theirs blows up.
    order(&mut w, P0, CommandKind::Move { units: vec![tank], target: Vec2::from_int(200, 200) });
    let blast = |e: &Event| matches!(e, Event::Landed { radius, .. } if *radius == Fx::from_ratio(25, 4));
    for _ in 0..240 * S {
        w.step();
        if w.events().iter().any(blast) {
            assert!(w.entity(tank).is_none_or(|t| t.hp <= 0), "somebody else blew up");
            return;
        }
    }
    panic!("no blast");
}

/// A neutron shell kills the men and leaves the tank standing, for whoever gets in.
#[test]
fn a_neutron_shell_leaves_tanks_without_a_crew() {
    let mut w = scene(
        [Apa, Eu],
        &[
            (0, "APA Nuclear Silo", 60, 300),
            (0, "APA Sunstorm", 200, 200),
            (1, "EU Aegis Tank", 200, 330),
            (1, "EU Rocket Trooper", 204, 334),
        ],
    );
    let (gun, tank) = (the(&w, P0, "APA Sunstorm"), the(&w, P1, "EU Aegis Tank"));
    let man = the(&w, P1, "EU Rocket Trooper");
    assert_eq!(does(&mut w, P0, gun, "Neutron Shells", Aim::Here), vec![Reject::AbilityNotReady]);
    research(&mut w, P0, "APA Nuclear Silo", "Neutron Shells");
    assert_eq!(does(&mut w, P0, gun, "Neutron Shells", Aim::Here), vec![]);
    attack(&mut w, P0, gun, tank);
    until(&mut w, 120 * S, "a dead crew", |w| w.crewless(tank));
    assert!(hp(&w, tank) >= 478, "{}", hp(&w, tank));
    run(&mut w, 2);
    assert_eq!(hp(&w, man), 0);
}

#[test]
fn control_rods_add_to_a_plant() {
    let mut w = scene([Eu, Gla], &[(0, "EU Power Plant", 60, 300)]);
    let plant = the(&w, P0, "EU Power Plant");
    assert_eq!(does(&mut w, P0, plant, "Control Rods", Aim::Here), vec![]);
    assert_eq!((w.player(P0).credits, w.player(P0).power_supply), (49_500, 5));
    assert_eq!(does(&mut w, P0, plant, "Control Rods", Aim::Here), vec![Reject::AbilityNotReady]);
    run(&mut w, 31 * S);
    assert_eq!(w.player(P0).power_supply, 10);
    assert_eq!(does(&mut w, P0, plant, "Control Rods", Aim::Here), vec![Reject::AbilityNotReady], "once");
}

#[test]
fn netting_hides_a_tunnel() {
    let mut w = scene([Gla, Eu], &[(0, "GLA Tunnel Network", 200, 200)]);
    let tunnel = the(&w, P0, "GLA Tunnel Network");
    assert!(!w.hidden(w.entity(tunnel).unwrap()));
    does(&mut w, P0, tunnel, "Camouflage Netting", Aim::Here);
    run(&mut w, 6 * S);
    assert!(w.hidden(w.entity(tunnel).unwrap()));
}

/// Mines around a building kill who walks in, grow back, and go with it.
#[test]
fn mines_guard_a_building() {
    // Its own side is safe.
    let mut w = scene([Apa, Eu], &[(0, "APA Barracks", 200, 200), (0, "APA Harvester", 200, 250)]);
    let (home, own) = (the(&w, P0, "APA Barracks"), the(&w, P0, "APA Harvester"));
    does(&mut w, P0, home, "Mines", Aim::Here);
    run(&mut w, 21 * S);
    let whole = hp(&w, own);
    walk(&mut w, own, Vec2::from_int(200, 222));
    assert_eq!(hp(&w, own), whole);

    let mut w = scene([Apa, Eu], &[(0, "APA Barracks", 200, 200), (1, "EU Recon Trooper", 200, 290)]);
    let (home, man) = (the(&w, P0, "APA Barracks"), the(&w, P1, "EU Recon Trooper"));
    assert_eq!(does(&mut w, P0, home, "Mines", Aim::Here), vec![]);
    run(&mut w, 21 * S);
    let fields = w.minefields().len();
    assert!(fields >= 6, "{fields}");
    order(&mut w, P1, CommandKind::Move { units: vec![man], target: Vec2::from_int(200, 222) });
    until(&mut w, 60 * S, "a dead man", |w| w.entity(man).is_none());
    let left: i32 = w.minefields().iter().map(|f| f.mines()).sum();
    assert!(left < fields as i32 * 8);
    run(&mut w, 90 * S);
    assert_eq!(w.minefields().iter().map(|f| f.mines()).sum::<i32>(), fields as i32 * 8, "grown back");
    order(&mut w, P0, CommandKind::Sell { building: home });
    run(&mut w, 60 * S);
    assert!(w.minefields().is_empty());
}

#[test]
fn neutron_mines_take_the_crew_only() {
    let mut w = scene(
        [Apa, Eu],
        &[(0, "APA Barracks", 200, 200), (0, "APA Tech Lab", 60, 300), (1, "EU Aegis Tank", 200, 330)],
    );
    let (home, tank) = (the(&w, P0, "APA Barracks"), the(&w, P1, "EU Aegis Tank"));
    does(&mut w, P0, home, "Mines", Aim::Here);
    research(&mut w, P0, "APA Tech Lab", "Neutron Mines");
    order(&mut w, P1, CommandKind::Move { units: vec![tank], target: Vec2::from_int(200, 222) });
    until(&mut w, 60 * S, "a dead crew", |w| w.crewless(tank));
    assert_eq!(hp(&w, tank), 480);
}

/// The gun on top fires at men and at what flies while the cannon has a tank to shoot at.
#[test]
fn a_heavy_tanks_gatling_fires_by_itself() {
    let mut w = scene(
        [Apa, Eu],
        &[(0, "APA Heavy Tank", 60, 200), (1, "EU Cannon Turret", 200, 200), (1, "EU Recon Trooper", 172, 195)],
    );
    let tank = the(&w, P0, "APA Heavy Tank");
    let whole = hp(&w, tank);
    assert_eq!(does(&mut w, P0, tank, "Gatling Cannon", Aim::Here), vec![]);
    run(&mut w, 21 * S);
    assert_eq!(w.entity(tank).unwrap().def, def("APA Heavy Tank (Gatling)"));
    assert_eq!(hp(&w, tank), whole);
    let (turret, man) = (the(&w, P1, "EU Cannon Turret"), the(&w, P1, "EU Recon Trooper"));
    order(&mut w, P0, CommandKind::AttackMove { units: vec![tank], target: Vec2::from_int(200, 200) });
    let (mut gun, mut cannon) = (false, false);
    for _ in 0..60 * S {
        w.step();
        gun |= hit(&w, tank, man);
        cannon |= hit(&w, tank, turret);
        if gun && cannon {
            return;
        }
    }
    panic!("gun {gun}, cannon {cannon}");
}

#[test]
fn a_heavy_tank_carries_a_bunker() {
    let mut w = scene([Apa, Eu], &[(0, "APA Heavy Tank", 60, 200), (0, "APA Tank Hunter", 60, 215)]);
    let (tank, man) = (the(&w, P0, "APA Heavy Tank"), the(&w, P0, "APA Tank Hunter"));
    does(&mut w, P0, tank, "Battle Bunker", Aim::Here);
    run(&mut w, 16 * S);
    assert_eq!(order(&mut w, P0, CommandKind::Garrison { units: vec![man], container: tank }), vec![]);
    until(&mut w, 20 * S, "a man inside", |w| w.entity(man).unwrap().inside == Some(tank));
}

/// A trapped house blows up in the face of the enemy who would go in; its own side may.
#[test]
fn a_trap_waits_for_the_enemy() {
    let mut w = scene(
        [Gla, Eu],
        &[(0, "GLA Barracks", 60, 300), (0, "GLA Rebel", 200, 180), (1, "EU Recon Trooper", 340, 240)],
    );
    research(&mut w, P0, "GLA Barracks", "Booby Trap");
    let (rebel, barracks) = (the(&w, P0, "GLA Rebel"), the(&w, P0, "GLA Barracks"));
    assert_eq!(does(&mut w, P0, rebel, "Booby Trap", Aim::Unit(barracks)), vec![]);
    until(&mut w, 60 * S, "the trap", |w| w.entity(barracks).unwrap().trap.is_some());
    assert_eq!(
        does(&mut w, P0, rebel, "Booby Trap", Aim::Unit(barracks)),
        vec![Reject::InvalidTarget],
        "one is enough"
    );
    order(&mut w, P0, CommandKind::Move { units: vec![rebel], target: Vec2::from_int(20, 200) });
    run(&mut w, 30 * S);
    // Capture is the other way in.
    let mut w2 = scene(
        [Gla, Eu],
        &[
            (0, "GLA Barracks", 200, 200),
            (0, "GLA Rebel", 200, 170),
            (1, "EU Barracks", 340, 240),
            (1, "EU Recon Trooper", 340, 270),
        ],
    );
    research(&mut w2, P0, "GLA Barracks", "Booby Trap");
    research(&mut w2, P1, "EU Barracks", "Capture Building");
    let (rebel, barracks) = (the(&w2, P0, "GLA Rebel"), the(&w2, P0, "GLA Barracks"));
    does(&mut w2, P0, rebel, "Booby Trap", Aim::Unit(barracks));
    until(&mut w2, 60 * S, "the trap", |w| w.entity(barracks).unwrap().trap.is_some());
    walk(&mut w2, rebel, Vec2::from_int(20, 200));
    let man = the(&w2, P1, "EU Recon Trooper");
    walk(&mut w2, man, Vec2::from_int(200, 228));
    assert_eq!(does(&mut w2, P1, man, "Capture Building", Aim::Unit(barracks)), vec![]);
    until(&mut w2, 60 * S, "the end of the captor", |w| w.entity(man).is_none());
    assert_eq!(w2.entity(barracks).unwrap().owner, Some(P0));
}

/// Twelve rockets before the buggy reloads, not six.
#[test]
fn a_buggy_carries_twelve_rockets() {
    let rockets = |research_it: bool| {
        let mut w = scene(
            [Gla, Eu],
            &[(0, "GLA Black Market", 60, 300), (0, "GLA Rocket Buggy", 60, 200), (1, "EU Barracks", 250, 200)],
        );
        if research_it {
            research(&mut w, P0, "GLA Black Market", "Buggy Ammo");
        }
        let (buggy, foe) = (the(&w, P0, "GLA Rocket Buggy"), the(&w, P1, "EU Barracks"));
        w.submit(P0, CommandKind::Move { units: vec![buggy], target: Vec2::from_int(200, 200) });
        until(&mut w, 60 * S, "a rocket", |w| hit(w, buggy, foe));
        let mut n = 1;
        for _ in 0..5 * S {
            w.step();
            n += hit(&w, buggy, foe) as i32;
        }
        n
    };
    assert_eq!((rockets(false), rockets(true)), (6, 12));
}

/// Rebels nobody looks for are out of sight until they shoot; vehicles mend; a mob is armed.
#[test]
fn camouflage_and_junk_repair() {
    let mut w = scene(
        [Gla, Eu],
        &[
            (0, "GLA Tech Lab", 60, 300),
            (0, "GLA Black Market", 60, 240),
            (0, "GLA Rebel", 200, 200),
            (0, "GLA Scorpion Tank", 200, 100),
            (1, "EU Cannon Turret", 230, 100),
        ],
    );
    let (rebel, tank) = (the(&w, P0, "GLA Rebel"), the(&w, P0, "GLA Scorpion Tank"));
    until(&mut w, 8 * S, "a hit", |w| hp(w, tank) < 370);
    order(&mut w, P0, CommandKind::Move { units: vec![tank], target: Vec2::from_int(100, 200) });
    assert!(!w.hidden(w.entity(rebel).unwrap()));
    research(&mut w, P0, "GLA Tech Lab", "Camouflage");
    run(&mut w, 5 * S);
    assert!(w.hidden(w.entity(rebel).unwrap()));
    let before = hp(&w, tank);
    research(&mut w, P0, "GLA Black Market", "Junk Repair");
    run(&mut w, 10 * S);
    let mended = hp(&w, tank) - before;
    assert!((18..=26).contains(&mended), "2 a second: {mended}");
}

/// Mines, fittings and a fight over them come out the same from a replay.
#[test]
fn it_replays() {
    let force = |who, name, x, y| Force::new(who, def(name), x, y);
    let mut s = stage(
        &[Apa, Gla],
        vec![
            force(0, "APA Command Center", 30, 370),
            force(1, "GLA Command Center", 370, 30),
            force(0, "APA Barracks", 200, 200),
            force(0, "APA Heavy Tank", 170, 200),
            force(0, "APA Tech Lab", 60, 300),
            force(1, "GLA Scorpion Tank", 200, 290),
            force(1, "GLA Rebel", 204, 290),
        ],
    );
    let w = &mut s.w;
    let (home, tank) = (the(w, P0, "APA Barracks"), the(w, P0, "APA Heavy Tank"));
    does(w, P0, home, "Mines", Aim::Here);
    does(w, P0, tank, "Gatling Cannon", Aim::Here);
    research(w, P0, "APA Tech Lab", "Neutron Mines");
    let raiders = [all(w, P1, def("GLA Scorpion Tank")), all(w, P1, def("GLA Rebel"))].concat();
    order(w, P1, CommandKind::Move { units: raiders, target: Vec2::from_int(200, 222) });
    run(w, 30 * S);
    assert!(!w.minefields().is_empty());
    s.replays();
}
