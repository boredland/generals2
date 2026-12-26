//! What units and buildings are fitted out with, switched over to and told to do: drones, refits,
//! disguises, storming, battle plans, scans, and the rest of `g2_sim::outfit`.

mod common;

use common::*;
use g2_rules::rules;
use g2_sim::command::{Aim, Reject};
use g2_sim::defs::{HP_SCALE, Plan};
use g2_sim::mission::Force;
use g2_sim::world::Event;
use g2_sim::{CommandKind, DefId, EntityId, Faction, Fx, Order, PlayerId, Vec2, World};

fn def(name: &str) -> DefId {
    rules().find(name).unwrap_or_else(|| panic!("no {name}"))
}

/// `sides[0]`'s forces and `sides[1]`'s, with a command center each in the corners.
fn scene(sides: [Faction; 2], forces: &[(u8, &str, i64, i64)]) -> World {
    staged(sides, forces).w
}

fn staged(sides: [Faction; 2], forces: &[(u8, &str, i64, i64)]) -> Stage {
    let cc = |f| {
        rules()
            .defs
            .iter()
            .position(|d| d.faction == Some(f) && d.role() == Some(g2_sim::BuildingRole::CommandCenter))
            .unwrap()
    };
    let mut all =
        vec![Force::new(0, DefId(cc(sides[0]) as u16), 30, 370), Force::new(1, DefId(cc(sides[1]) as u16), 370, 30)];
    all.extend(forces.iter().map(|&(who, name, x, y)| Force::new(who, def(name), x, y)));
    stage(&sides, all)
}

fn the(w: &World, who: impl Into<Option<PlayerId>>, name: &str) -> EntityId {
    first(w, who, def(name))
}

/// The slot of the ability called `name` of `unit`.
fn slot(w: &World, unit: EntityId, name: &str) -> u8 {
    let d = rules().def(w.entity(unit).unwrap().def);
    d.abilities.iter().position(|a| a.name == name).unwrap_or_else(|| panic!("{} has no {name}", d.name)) as u8
}

fn does(w: &mut World, who: PlayerId, unit: EntityId, name: &str, aim: Aim) -> Vec<Reject> {
    let slot = slot(w, unit, name);
    order(w, who, CommandKind::Ability { units: vec![unit], slot, aim })
}

fn power(w: &World, who: PlayerId, name: &str) -> u8 {
    w.powers_of(who).iter().position(|p| p.is_some_and(|p| p.name == name)).unwrap() as u8
}

fn hp(w: &World, id: EntityId) -> i32 {
    w.entity(id).map_or(0, |e| e.hp) / HP_SCALE
}

fn research(w: &mut World, who: PlayerId, at: &str, name: &str) {
    let lab = the(w, who, at);
    let upgrade = g2_sim::defs::UpgradeId(rules().upgrades.iter().position(|u| u.name == name).unwrap() as u16);
    assert_eq!(order(w, who, CommandKind::Research { producer: lab, upgrade }), vec![]);
    until(w, 90 * S, name, |w| w.player(who).upgrades.contains(&upgrade));
}

const EG: [Faction; 2] = [Faction::Eu, Faction::Gla];
const GE: [Faction; 2] = [Faction::Gla, Faction::Eu];
const AE: [Faction; 2] = [Faction::Apa, Faction::Eu];
const EA: [Faction; 2] = [Faction::Eu, Faction::Apa];

/// A drone costs what it says, comes after 5 s, follows its vehicle, mends it up to 60% and goes
/// with it.
#[test]
fn a_drone_follows_mends_and_dies_with_its_vehicle() {
    let mut s = staged(EG, &[(0, "EU Aegis Tank", 200, 200), (1, "GLA Scorpion Tank", 226, 200)]);
    let w = &mut s.w;
    let (tank, foe) = (the(w, P0, "EU Aegis Tank"), the(w, P1, "GLA Scorpion Tank"));
    assert_eq!(does(w, P0, tank, "Battle Drone", Aim::Here), vec![]);
    assert_eq!(w.player(P0).credits, 49_700);
    assert_eq!(does(w, P0, tank, "Scout Drone", Aim::Here), vec![Reject::AbilityNotReady], "one at a time");
    until(w, 5 * S, "the drone", |w| w.drone_of(tank).is_some());
    let drone = w.drone_of(tank).unwrap();
    assert_eq!(does(w, P0, tank, "Scout Drone", Aim::Here), vec![Reject::AbilityNotReady], "one a vehicle");
    until(w, 120 * S, "a dead scorpion", |w| w.entity(foe).is_none());
    assert_eq!(order(w, P0, CommandKind::Move { units: vec![tank], target: Vec2::from_int(300, 200) }), vec![]);
    run(w, 30 * S);
    let (t, d) = (w.entity(tank).unwrap(), w.entity(drone).unwrap());
    assert!(t.pos.distance(d.pos) < Fx::from_int(9), "{:?} {:?}", t.pos, d.pos);
    assert!(hp(w, tank) >= 480 * 6 / 10 - 1, "{}", hp(w, tank));
    assert_eq!(order(w, P0, CommandKind::Move { units: vec![drone], target: Vec2::from_int(10, 10) }).len(), 1);
    s.replays();
}

#[test]
fn a_dead_vehicles_drone_falls() {
    let mut w = scene(EG, &[(0, "EU Fox LRV", 200, 200), (1, "GLA Bomb Truck", 230, 200)]);
    let (fox, truck) = (the(&w, P0, "EU Fox LRV"), the(&w, P1, "GLA Bomb Truck"));
    does(&mut w, P0, fox, "Scout Drone", Aim::Here);
    until(&mut w, 6 * S, "the drone", |w| w.drone_of(fox).is_some());
    let drone = w.drone_of(fox).unwrap();
    order(&mut w, P1, CommandKind::Attack { units: vec![truck], target: fox });
    until(&mut w, 60 * S, "the end of it", |w| w.entity(fox).is_none());
    run(&mut w, 2);
    assert!(w.entity(drone).is_none());
}

/// The bigger bomb makes the truck another one, which looks like a tank to the enemy until it is
/// near what it goes for.
#[test]
fn a_bomb_truck_is_refitted_and_disguised() {
    let mut s = staged(
        GE,
        &[
            (0, "GLA Bomb Truck", 200, 200),
            (0, "GLA Radar Van", 175, 190),
            (1, "EU Aegis Tank", 215, 240),
            (1, "EU Barracks", 280, 200),
        ],
    );
    let w = &mut s.w;
    let (truck, tank, goal) = (the(w, P0, "GLA Bomb Truck"), the(w, P1, "EU Aegis Tank"), the(w, P1, "EU Barracks"));
    assert_eq!(does(w, P0, truck, "High Explosive Bomb", Aim::Here), vec![]);
    until(w, 6 * S, "the bomb", |w| w.entity(truck).is_some_and(|e| e.def == def("GLA Bomb Truck (High Explosive)")));
    assert_eq!(w.player(P0).credits, 49_500);
    assert_eq!(does(w, P0, truck, "Disguise", Aim::Unit(tank)), vec![]);
    let e = w.entity(truck).unwrap();
    assert_eq!(e.disguise, Some(def("EU Aegis Tank")));
    assert!(!w.sees(P1, e));
    assert_eq!(w.seen_as(P1, e), Some(def("EU Aegis Tank")));
    assert_eq!(w.seen_as(P0, e), Some(def("GLA Bomb Truck (High Explosive)")));
    assert_eq!(order(w, P0, CommandKind::Attack { units: vec![truck], target: goal }), vec![]);
    until(w, 60 * S, "the unmasking", |w| w.entity(truck).unwrap().disguise.is_none());
    let gap = w.entity(truck).unwrap().pos.distance(w.entity(goal).unwrap().pos);
    assert!(gap > Fx::from_int(30), "{gap:?}");
    until(w, 20 * S, "the blast", |w| w.entity(truck).is_none());
    run(w, 2);
    assert!(w.entity(goal).is_none(), "2,000 of 1,000");
    s.replays();
}

/// A squad storms from its carrier, comes back when badly hurt or done.
#[test]
fn a_troop_carrier_storms() {
    let mut forces = vec![(0, "APA Troop Carrier", 200, 200), (1, "EU Bulldozer", 240, 200)];
    forces.extend((0..8).map(|k| (0, "APA Red Guard", 185, 190 + 3 * k)));
    let mut w = scene(AE, &forces);
    let (c, t) = (the(&w, P0, "APA Troop Carrier"), the(&w, P1, "EU Bulldozer"));
    let units = all(&w, P0, def("APA Red Guard"));
    order(&mut w, P0, CommandKind::Garrison { units, container: c });
    until(&mut w, 20 * S, "all aboard", |w| w.occupants(c).len() == 8);
    assert_eq!(does(&mut w, P0, c, "Storm", Aim::Unit(t)), vec![]);
    until(&mut w, 10 * S, "the squad", |w| w.occupants(c).is_empty());
    until(&mut w, 60 * S, "a dead dozer", |w| w.entity(t).is_none());
    until(&mut w, 30 * S, "their return", |w| w.occupants(c).len() == 8);
}

/// Three plans, one at a time: seven seconds until one holds.
#[test]
fn battle_plans() {
    let mut s = staged(
        EG,
        &[
            (0, "EU Tech Lab", 200, 200),
            (0, "EU Aegis Tank", 260, 260),
            (0, "EU Harvester", 235, 230),
            (1, "GLA Barracks", 280, 200),
        ],
    );
    let w = &mut s.w;
    let (lab, tank, foe) = (the(w, P0, "EU Tech Lab"), the(w, P0, "EU Aegis Tank"), the(w, P1, "GLA Barracks"));
    let whole = hp(w, lab);
    assert_eq!(does(w, P0, lab, "Bombardment", Aim::Here), vec![]);
    assert_eq!(w.plans(P0), [false; 3]);
    run(w, 8 * S);
    assert_eq!(w.plans(P0), [true, false, false]);
    let before = hp(w, foe);
    until(w, 20 * S, "the lab's gun", |w| hp(w, foe) < before);
    assert_eq!(does(w, P0, lab, "Hold the Line", Aim::Here), vec![]);
    assert!(w.entity(tank).unwrap().stunned(), "told of the new plan");
    run(w, 15 * S);
    assert!(!w.entity(tank).unwrap().stunned());
    assert_eq!((w.plan_at(w.entity(lab).unwrap()), hp(w, lab)), (Some(Plan::Hold), 2 * whole));
    assert_eq!(does(w, P0, lab, "Search and Destroy", Aim::Here), vec![]);
    assert_eq!(hp(w, lab), whole);
    run(w, 15 * S);
    assert_eq!(w.plans(P0), [false, false, true]);
    s.replays();
}

/// A scan shows a place and what hides there for ten seconds.
#[test]
fn a_radar_van_scans() {
    let mut w =
        scene(GE, &[(0, "GLA Black Market", 60, 330), (0, "GLA Radar Van", 100, 330), (1, "EU Barracks", 300, 200)]);
    let (van, there) = (the(&w, P0, "GLA Radar Van"), Vec2::from_int(300, 200));
    assert_eq!(does(&mut w, P0, van, "Radar Scan", Aim::Point(there)).len(), 1, "not researched");
    research(&mut w, P0, "GLA Black Market", "Radar Scan");
    let foe = the(&w, P1, "EU Barracks");
    let sees = |w: &World| w.sees(P0, w.entity(foe).unwrap());
    assert!(!sees(&w));
    assert_eq!(does(&mut w, P0, van, "Radar Scan", Aim::Point(there)), vec![]);
    run(&mut w, S);
    assert!(sees(&w));
    run(&mut w, 11 * S);
    assert!(!sees(&w));
}

/// The EU's satellite and its look through the enemy's eyes.
#[test]
fn satellites_see() {
    let mut w =
        scene(EA, &[(0, "EU Tech Lab", 60, 320), (0, "EU Power Plant", 60, 290), (1, "APA Barracks", 300, 200)]);
    let foe = the(&w, P1, "APA Barracks");
    let sees = |w: &World| w.sees(P0, w.entity(foe).unwrap());
    let (cc, lab) = (the(&w, P0, "EU Command Center"), the(&w, P0, "EU Tech Lab"));
    assert!(!sees(&w));
    let there = Aim::Point(Vec2::from_int(300, 200));
    assert_eq!(does(&mut w, P0, cc, "Spy Satellite", there), vec![]);
    run(&mut w, S);
    assert!(sees(&w));
    run(&mut w, 13 * S);
    assert!(!sees(&w));
    assert_eq!(does(&mut w, P0, cc, "Spy Satellite", there), vec![Reject::AbilityNotReady]);
    assert_eq!(does(&mut w, P0, lab, "Intelligence", Aim::Here), vec![]);
    run(&mut w, S);
    assert!(sees(&w));
    run(&mut w, 31 * S);
    assert!(!sees(&w));
}

/// The network center's two hacks: round the enemy's command center, then all they see at times.
#[test]
fn hacked_satellites_show_the_enemy() {
    let mut w =
        scene(AE, &[(0, "APA Network Center", 60, 320), (0, "APA Power Plant", 60, 280), (1, "EU Barracks", 200, 60)]);
    let (cc, barracks) = (the(&w, P1, "EU Command Center"), the(&w, P1, "EU Barracks"));
    let sees = |w: &World, id| w.sees(P0, w.entity(id).unwrap());
    assert!(!sees(&w, cc));
    research(&mut w, P0, "APA Network Center", "Satellite Hack 1");
    run(&mut w, 2);
    assert!(sees(&w, cc) && !sees(&w, barracks));
    research(&mut w, P0, "APA Network Center", "Satellite Hack 2");
    until(&mut w, 240 * S, "the second", |w| sees(w, barracks));
    until(&mut w, 21 * S, "its end", |w| !sees(w, barracks));
}

/// An overcharged plant gives half as much again and wears out.
#[test]
fn an_overcharged_plant_wears_out() {
    let mut w = scene(AE, &[(0, "APA Power Plant", 60, 280)]);
    let plant = the(&w, P0, "APA Power Plant");
    let whole = hp(&w, plant);
    let supplied = |w: &World| w.player(P0).power_supply;
    let plain = supplied(&w);
    assert_eq!(does(&mut w, P0, plant, "Overcharge", Aim::Here), vec![]);
    run(&mut w, 10 * S);
    assert_eq!(supplied(&w), plain + 5);
    let left = hp(&w, plant);
    assert!((whole * 69 / 100..=whole * 74 / 100).contains(&left), "{left} of {whole}");
    assert_eq!(does(&mut w, P0, plant, "Overcharge", Aim::Here), vec![]);
    run(&mut w, S);
    let left = hp(&w, plant);
    run(&mut w, 5 * S);
    assert_eq!((supplied(&w), hp(&w, plant)), (plain, left));
}

/// Three men man a rocket site: with all of them dead it is silent until others come.
#[test]
fn a_rocket_sites_men_can_be_killed() {
    let mut w = scene(GE, &[(0, "GLA Rocket Site", 200, 200), (1, "EU Sniper", 260, 200), (1, "EU Sniper", 260, 206)]);
    let site = the(&w, P0, "GLA Rocket Site");
    let men = |w: &World| w.crew(w.entity(site).unwrap()).unwrap();
    assert_eq!(men(&w), (3, 3));
    let snipers = all(&w, P1, def("EU Sniper"));
    assert_eq!(order(&mut w, P1, CommandKind::Attack { units: snipers.clone(), target: site }), vec![]);
    until(&mut w, 60 * S, "their deaths", |w| men(w).0 == 0);
    assert!(hp(&w, site) > 500, "the site itself stands: {}", hp(&w, site));
    order(&mut w, P1, CommandKind::Move { units: snipers, target: Vec2::from_int(390, 390) });
    until(&mut w, 31 * S, "new men", |w| men(w).0 == 3);
}

/// Flash bangs clear a bunker man by man, and so does the EU Railgun Tank; nobody else gets at them.
#[test]
fn garrisons_are_cleared() {
    for (who, clears) in [("EU Railgun Tank", true), ("EU Recon Trooper", true), ("EU Fox LRV", false)] {
        let mut forces = vec![(0, "EU Barracks", 60, 320), (0, who, 130, 200), (0, "EU Harvester", 215, 240)];
        forces.extend([(1, "APA Bunker", 215, 200), (1, "APA Red Guard", 222, 200), (1, "APA Red Guard", 222, 205)]);
        let mut w = scene(EA, &forces);
        let (unit, bunker) = (the(&w, P0, who), the(&w, P1, "APA Bunker"));
        let guards = all(&w, P1, def("APA Red Guard"));
        order(&mut w, P1, CommandKind::Garrison { units: guards, container: bunker });
        until(&mut w, 20 * S, "them in it", |w| w.occupants(bunker).len() == 2);
        if who == "EU Recon Trooper" {
            research(&mut w, P0, "EU Barracks", "Flash Bangs");
            assert_eq!(does(&mut w, P0, unit, "Flash Bangs", Aim::Here), vec![]);
        }
        assert_eq!(order(&mut w, P0, CommandKind::Attack { units: vec![unit], target: bunker }), vec![]);
        run(&mut w, 40 * S);
        let left = w.occupants(bunker).len();
        assert_eq!(left == 0, clears, "{who}: {left} left, bunker {}", hp(&w, bunker));
        assert!(w.entity(bunker).is_some());
    }
}

/// An EU Cannon Turret with `men` told to get in, and what stands around it.
fn manned_turret(men: usize, around: &[(u8, &str, i64, i64)]) -> (World, EntityId) {
    let mut forces = vec![(0, "EU Cannon Turret", 200, 200)];
    forces.extend((0..men as i64).map(|i| (0, "EU Recon Trooper", 185 + 5 * i, 175)));
    forces.extend(around);
    let mut w = scene([Faction::Eu; 2], &forces);
    let (turret, squad) = (the(&w, P0, "EU Cannon Turret"), all(&w, P0, def("EU Recon Trooper")));
    assert_eq!(order(&mut w, P0, CommandKind::Garrison { units: squad, container: turret }), vec![]);
    until(&mut w, 20 * S, "them in it", |w| w.occupants(turret).len() == men.min(4));
    (w, turret)
}

/// Four men fit in an EU Cannon Turret, and no vehicle. They fire from it while its gun does,
/// and die with it.
#[test]
fn a_cannon_turret_holds_four_men() {
    let mut around = vec![(0, "EU Fox LRV", 180, 190)];
    around.extend([(1, "APA Heavy Tank", 330, 215), (1, "APA Heavy Tank", 330, 230), (1, "APA Red Guard", 330, 200)]);
    let (mut w, turret) = manned_turret(5, &around);
    let fox = the(&w, P0, "EU Fox LRV");
    let drive_in = CommandKind::Garrison { units: vec![fox], container: turret };
    assert_eq!(order(&mut w, P0, drive_in), vec![Reject::CannotGarrison]);
    let men = w.occupants(turret);
    run(&mut w, S);
    assert_eq!((w.occupants(turret).len(), w.garrison_room(P0, turret)), (4, Some(0)), "the fifth stays out");

    let mut foes = all(&w, P1, def("APA Heavy Tank"));
    foes.push(the(&w, P1, "APA Red Guard"));
    let near = Vec2::from_int(235, 200);
    assert_eq!(order(&mut w, P1, CommandKind::AttackMove { units: foes, target: near }), vec![]);
    let (mut gun, mut rifles) = (false, false);
    for _ in 0..120 * S {
        run(&mut w, 1);
        for e in w.events() {
            match *e {
                Event::Loosed { shooter, .. } | Event::Hit { shooter, .. } => {
                    gun |= shooter == turret;
                    rifles |= men.contains(&shooter);
                }
                _ => {}
            }
        }
        if w.entity(turret).is_none() {
            break;
        }
    }
    assert!(gun && rifles, "gun {gun}, men {rifles}");
    assert!(w.entity(turret).is_none(), "it still stands");
    assert!(men.iter().all(|&m| w.entity(m).is_none()), "someone survived it");
}

/// What empties a bunker gets at nobody in an EU Cannon Turret.
#[test]
fn a_cannon_turret_cannot_be_cleared() {
    for who in ["EU Recon Trooper", "EU Railgun Tank"] {
        let mut around = vec![(1, "EU Barracks", 340, 60)];
        around.extend((0..12).map(|i| (1, who, 290 + 12 * (i / 6), 160 + 14 * (i % 6))));
        let (mut w, turret) = manned_turret(4, &around);
        let men = w.occupants(turret);
        let units = all(&w, P1, def(who));
        if who == "EU Recon Trooper" {
            research(&mut w, P1, "EU Barracks", "Flash Bangs");
            // Not each of them is still there after the research.
            let units = all(&w, P1, def(who));
            assert!(units.iter().any(|&u| does(&mut w, P1, u, "Flash Bangs", Aim::Here).is_empty()));
        }
        order(&mut w, P1, CommandKind::Attack { units, target: turret });
        for _ in 0..20 * S {
            run(&mut w, 1);
            if w.entity(turret).is_none() {
                break;
            }
            assert_eq!(w.occupants(turret), men, "{who}");
        }
    }
}

/// Vehicles use the tunnels as men do, and a helicopter lifts one with two men.
#[test]
fn vehicles_ride_too() {
    let mut w = scene(
        GE,
        &[(0, "GLA Tunnel Network", 100, 200), (0, "GLA Tunnel Network", 300, 300), (0, "GLA Scorpion Tank", 120, 200)],
    );
    let tank = the(&w, P0, "GLA Scorpion Tank");
    let tunnels = all(&w, P0, def("GLA Tunnel Network"));
    assert_eq!(order(&mut w, P0, CommandKind::Garrison { units: vec![tank], container: tunnels[0] }), vec![]);
    until(&mut w, 30 * S, "it to get in", |w| w.entity(tank).unwrap().inside.is_some());
    assert_eq!(order(&mut w, P0, CommandKind::Evacuate { container: tunnels[1] }), vec![]);
    run(&mut w, S);
    let e = w.entity(tank).unwrap();
    assert!(e.inside.is_none() && e.pos.distance(Vec2::from_int(300, 300)) < Fx::from_int(30), "{:?}", e.pos);

    let mut w = scene(
        AE,
        &[
            (0, "APA Air Transport", 200, 200),
            (0, "APA Warlord Tank", 215, 200),
            (0, "APA Gatling Tank", 215, 215),
            (0, "APA Heavy Tank", 185, 200),
            (0, "APA Red Guard", 200, 215),
        ],
    );
    let heli = the(&w, P0, "APA Air Transport");
    let units: Vec<_> = ["APA Warlord Tank", "APA Gatling Tank", "APA Heavy Tank", "APA Red Guard"]
        .iter()
        .flat_map(|n| all(&w, P0, def(n)))
        .collect();
    order(&mut w, P0, CommandKind::Garrison { units, container: heli });
    run(&mut w, 20 * S);
    let inside: Vec<_> = w.occupants(heli).iter().map(|&u| rules().def(w.entity(u).unwrap().def).name).collect();
    assert_eq!(inside.iter().filter(|n| n.contains("Tank")).count(), 1, "{inside:?}");
    assert!(inside.contains(&"APA Red Guard") && !inside.contains(&"APA Heavy Tank"), "{inside:?}");
}

/// The commando's knife: one dead man, and nobody saw who it was.
#[test]
fn a_knife_kills_unseen() {
    let mut w = scene(EG, &[(0, "EU Commando", 200, 200), (1, "GLA RPG Trooper", 239, 200)]);
    let (c, t) = (the(&w, P0, "EU Commando"), the(&w, P1, "GLA RPG Trooper"));
    assert_eq!(does(&mut w, P0, c, "Knife Attack", Aim::Unit(t)), vec![]);
    let mut seen = false;
    until(&mut w, 30 * S, "his death", |w| {
        seen |= w.sees(P1, w.entity(c).unwrap());
        w.entity(t).is_none()
    });
    assert!(!seen);
}

/// A car whose crew the GLA Agent has shot becomes a terrorist's bomb.
#[test]
fn a_car_becomes_a_bomb() {
    let mut w = scene(
        GE,
        &[
            (0, "GLA Agent", 200, 200),
            (0, "GLA Terrorist", 205, 200),
            (1, "EU Fox LRV", 225, 200),
            (1, "EU Barracks", 252, 200),
        ],
    );
    let (agent, bomber) = (the(&w, P0, "GLA Agent"), the(&w, P0, "GLA Terrorist"));
    let (car, goal) = (the(&w, P1, "EU Fox LRV"), the(&w, P1, "EU Barracks"));
    assert_eq!(does(&mut w, P0, bomber, "Car Bomb", Aim::Unit(car)).len(), 1, "someone is in it");
    assert_eq!(does(&mut w, P0, agent, "Kill Vehicle Crew", Aim::Unit(car)), vec![]);
    until(&mut w, 10 * S, "an empty car", |w| w.crewless(car));
    assert_eq!(does(&mut w, P0, bomber, "Car Bomb", Aim::Unit(car)), vec![]);
    until(&mut w, 30 * S, "the bomb", |w| w.entity(car).unwrap().rigged.is_some());
    assert!(w.entity(bomber).is_none() && w.entity(car).unwrap().owner == Some(P0));
    let whole = hp(&w, goal);
    assert_eq!(order(&mut w, P0, CommandKind::Attack { units: vec![car], target: goal }), vec![]);
    until(&mut w, 30 * S, "the blast", |w| w.entity(car).is_none());
    run(&mut w, 2);
    assert!((whole - hp(&w, goal)).abs_diff(700) < 20, "{} of {whole}", hp(&w, goal));
}

/// Poison is gone a second after the EU APC has stopped beside it.
#[test]
fn an_apc_washes_poison_away() {
    let mut w = scene(EG, &[(1, "GLA Bomb Truck", 200, 200), (0, "EU Bulldozer", 200, 225), (0, "EU APC", 330, 200)]);
    let (truck, bait, apc) = (the(&w, P1, "GLA Bomb Truck"), the(&w, P0, "EU Bulldozer"), the(&w, P0, "EU APC"));
    does(&mut w, P1, truck, "Bio Bomb", Aim::Here);
    run(&mut w, 6 * S);
    order(&mut w, P1, CommandKind::Attack { units: vec![truck], target: bait });
    until(&mut w, 120 * S, "the blast", |w| w.entity(truck).is_none());
    run(&mut w, 2);
    assert!(!w.clouds().is_empty());
    order(&mut w, P0, CommandKind::Move { units: vec![apc], target: Vec2::from_int(200, 210) });
    let took = until(&mut w, 44 * S, "clean ground", |w| w.clouds().is_empty());
    assert!(took < 42 * S);
}

/// Rocket turrets help one another out at twice their reach.
#[test]
fn rocket_turrets_help_each_other() {
    let mut w = scene(
        EG,
        &[
            (0, "EU Power Plant", 60, 280),
            (0, "EU Power Plant", 80, 280),
            (0, "EU Rocket Turret", 200, 200),
            (0, "EU Rocket Turret", 160, 200),
            (1, "GLA Scorpion Tank", 250, 200),
        ],
    );
    let turrets = all(&w, P0, def("EU Rocket Turret"));
    let far = turrets.into_iter().min_by_key(|&t| w.entity(t).unwrap().pos.x).unwrap();
    let foe = the(&w, P1, "GLA Scorpion Tank");
    until(&mut w, 20 * S, "help", |w| {
        w.events().iter().any(|e| matches!(*e, Event::Hit { shooter, target, .. } if shooter == far && target == foe))
    });
}

/// Every superweapon has its own time, and the one that is ready goes first.
#[test]
fn superweapons_each_have_a_timer() {
    let mut w = scene(GE, &[(0, "GLA Scud Storm", 200, 200)]);
    run(&mut w, 100 * S);
    let slot = power(&w, P0, "Scud Storm");
    let left = |w: &World| w.launchers(P0, slot).iter().map(|l| l.1 / S).collect::<Vec<_>>();
    assert_eq!(left(&w), vec![200]);
    until(&mut w, 201 * S, "the first", |w| left(w) == vec![0]);
    run(&mut w, S);
    let target = Vec2::from_int(350, 200);
    assert_eq!(order(&mut w, P0, CommandKind::Power { slot, at: target }), vec![]);
    assert!(left(&w)[0] >= 299, "{:?}", left(&w));
}

/// The pods' twenty rockets fall around a spot of bare ground.
#[test]
fn rocket_pods() {
    let mut w = scene(EG, &[(0, "EU Airfield", 60, 300), (0, "EU Longbow", 200, 200), (1, "GLA Scud Storm", 250, 200)]);
    let (heli, foe) = (the(&w, P0, "EU Longbow"), the(&w, P1, "GLA Scud Storm"));
    research(&mut w, P0, "EU Airfield", "Rocket Pods");
    order(&mut w, P0, CommandKind::Stop { units: vec![heli] });
    let mut landed = 0;
    let before = hp(&w, foe);
    assert_eq!(does(&mut w, P0, heli, "Rocket Pods", Aim::Point(Vec2::from_int(240, 200))), vec![]);
    until(&mut w, 12 * S, "twenty rockets", |w| {
        landed += w
            .events()
            .iter()
            .filter(|e| matches!(e, Event::Landed { radius, .. } if *radius == Fx::from_ratio(5, 4)))
            .count();
        landed >= 20
    });
    assert!(hp(&w, foe) < before);
    let e = w.entity(heli).unwrap();
    assert!(!matches!(e.order, Order::Cast { .. }), "{:?}", e.order);
}
