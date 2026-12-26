//! The twelve generals: their own versions of their side's units and buildings are what their
//! player gets wherever a rule names the side's, and what only they have works. Hit points and
//! damage are in hundredths, distances a quarter of Zero Hour's.

mod common;

use common::{P0, P1, S, order, run, until};
use g2_rules::generals::*;
use g2_rules::ids::*;
use g2_rules::{crater_ridge, rules};
use g2_sim::command::{Aim, Reject};
use g2_sim::defs::GeneralId;
use g2_sim::mission::{Difficulty, Force, Goal, Mission, MissionId, Objective, Side};
use g2_sim::world::Event;
use g2_sim::{Angle, CommandKind, DefId, EntityId, Faction, PlayerId, Rules, Vec2, World};

/// `general` against `enemy` on Crater Ridge, with points and ranks enough for any science, a
/// command center each in far corners, and `forces` named by the sides' defs.
fn scene(general: GeneralId, enemy: Faction, forces: Vec<Force>) -> World {
    let base = rules();
    let side = base.general(general).faction;
    let seat = |faction, general| Side { faction, credits: 50_000, ai: None, general, builds: None };
    let mut all =
        vec![Force::new(0, base.command_center(side), 30, 370), Force::new(1, base.command_center(enemy), 370, 30)];
    all.extend(forces);
    let mission = Mission {
        key: "test",
        name: "Test",
        map: "Crater Ridge",
        briefing: "",
        sides: Box::leak(Box::new([seat(side, Some(general)), seat(enemy, None)])),
        forces: Box::leak(all.into_boxed_slice()),
        objectives: Box::leak(Box::new([Objective { text: "", goal: Goal::Survive { ticks: 9_000 * S } }])),
        triggers: &[],
    };
    let r: &'static Rules = Box::leak(Box::new(Rules {
        missions: Box::leak(Box::new([mission])),
        ranks: &[(0, 30), (0, 0), (0, 0), (0, 0), (0, 0)],
        ..*base
    }));
    World::with_mission(&r.missions[0].setup(crater_ridge(), 1, None), r, MissionId(0), Difficulty::Normal)
}

/// Player 0's version of `def`, those of `who` that stand or are inside something.
fn all(w: &World, who: PlayerId, def: DefId) -> Vec<EntityId> {
    let own = w.rules.own(w.player(who).general, def);
    w.entities().filter(|e| e.owner == Some(who) && e.def == own && e.hp > 0).map(|e| e.id).collect()
}

fn the(w: &World, who: PlayerId, def: DefId) -> EntityId {
    *all(w, who, def).first().unwrap_or_else(|| panic!("no {}", w.rules.def(def).name))
}

fn hp(w: &World, id: EntityId) -> i32 {
    w.entity(id).map_or(0, |e| e.hp / 100)
}

/// Researches player 0's `upgrade` at their `at` and waits for it.
fn research(w: &mut World, at: DefId, upgrade: &str) {
    let i = w.rules.upgrades.iter().position(|u| u.name == upgrade).unwrap_or_else(|| panic!("no {upgrade}"));
    let upgrade = g2_sim::defs::UpgradeId(i as u16);
    let producer = the(w, P0, at);
    assert_eq!(order(w, P0, CommandKind::Research { producer, upgrade }), vec![]);
    until(w, 90 * S, "research", |w| w.player(P0).upgrades.contains(&upgrade));
}

/// The slot of player 0's power `name`.
fn slot(w: &World, name: &str) -> u8 {
    let p = w.player(P0);
    let powers = w.rules.support_powers(p.faction, p.general);
    powers.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no {name}")) as u8
}

fn buy(w: &mut World, name: &str) -> Vec<Reject> {
    let science = w.rules.find_science(name).unwrap_or_else(|| panic!("no {name}"));
    order(w, P0, CommandKind::BuyScience { science })
}

fn hits(w: &World, by: EntityId) -> usize {
    w.events().iter().filter(|e| matches!(**e, Event::Hit { shooter, .. } if shooter == by)).count()
}

const V: fn(i64, i64) -> Vec2 = Vec2::from_int;

/// A general starts a match with their side's command center and constructor in their own
/// version, trains and builds only their own, and is refused what they do without; what needs a
/// building of the side is content with theirs.
#[test]
fn a_general_builds_and_trains_their_own() {
    let r = rules();
    let mut setup = common::skirmish([Faction::Apa, Faction::Eu], 50_000);
    setup.players[0].general = Some(TEN_THOUSAND);
    let mut w = World::new(&setup, r);
    let crane = the(&w, P0, APA_CRANE);
    let own = |d| r.own(Some(TEN_THOUSAND), d);
    assert_eq!(r.def(own(APA_BUNKER)).name, "APA Stronghold");
    let build = |w: &mut World, def: DefId, x, y| {
        assert_eq!(order(w, P0, CommandKind::Build { builder: crane, def, pos: V(x, y), facing: Angle(0) }), vec![]);
        until(w, 120 * S, "building", |w| all(w, P0, r.kind(def)).iter().any(|&b| w.entity(b).unwrap().is_complete()));
    };
    build(&mut w, own(APA_BARRACKS), 80, 120);
    let refused =
        order(&mut w, P0, CommandKind::Build { builder: crane, def: APA_BUNKER, pos: V(110, 110), facing: Angle(0) });
    assert_eq!(refused, vec![Reject::CannotBuild], "the side's own bunker");
    // It needs the barracks: Ten Thousand's will do.
    build(&mut w, own(APA_BUNKER), 110, 110);
    let barracks = the(&w, P0, APA_BARRACKS);
    let gunner = common::train(&mut w, barracks, own(APA_RED_GUARD));
    assert_eq!(all(&w, P0, APA_RED_GUARD), vec![gunner], "one an order, not two");
    assert_eq!(w.rank(w.entity(gunner).unwrap()), 1, "trained men");
    assert_eq!(hp(&w, gunner), 144);
}

/// What comes with something, rides in it or falls from a plane is the general's own too, and a
/// science that trains a unit trains theirs, on top of what they are trained to anyway.
#[test]
fn what_comes_along_is_their_own() {
    let mut w = scene(IRON_TIDE, Faction::Gla, vec![Force::new(0, APA_FACTORY, 60, 330)]);
    assert_eq!(buy(&mut w, "Warlord Training"), vec![]);
    assert_eq!(buy(&mut w, "Red Guard Training"), vec![]);
    let factory = the(&w, P0, APA_FACTORY);
    let own = w.rules.own(Some(IRON_TIDE), APA_WARLORD);
    let tank = common::train(&mut w, factory, own);
    assert_eq!(w.rank(w.entity(tank).unwrap()), 2);
    assert_eq!(buy(&mut w, "Cash Hack 1"), vec![Reject::Locked], "not Iron Tide's");

    let mut w = scene(IRON_TIDE, Faction::Gla, vec![Force::new(0, APA_WARLORD, 200, 225)]);
    for level in ["Tank Drop 1", "Tank Drop 2"] {
        assert_eq!(buy(&mut w, level), vec![]);
    }
    let slot = slot(&w, "Tank Drop");
    assert_eq!(order(&mut w, P0, CommandKind::Power { slot, at: V(200, 200) }), vec![]);
    until(&mut w, 60 * S, "the drop", |w| all(w, P0, APA_WARLORD).len() == 3);

    let mut w = scene(TEN_THOUSAND, Faction::Gla, vec![Force::new(0, APA_FACTORY, 60, 330)]);
    let factory = the(&w, P0, APA_FACTORY);
    let own = w.rules.own(Some(TEN_THOUSAND), APA_TROOP_CARRIER);
    let carrier = common::train(&mut w, factory, own);
    let men = w.occupants(carrier);
    assert_eq!(men.len(), 8);
    assert!(men.iter().all(|&m| w.rules.def(w.entity(m).unwrap().def).name == "APA Minigunner"));
}

/// Zenith's turrets stop a vehicle for ten seconds with each hit, and one is all an aircraft in
/// the air takes; men walk on.
#[test]
fn pulse_missiles_stop_vehicles_and_down_aircraft() {
    let forces = vec![
        Force::new(0, EU_POWER, 60, 330),
        Force::new(0, EU_ROCKET_TURRET, 200, 200),
        Force::new(1, GLA_SCORPION, 200, 250),
    ];
    let mut w = scene(ZENITH, Faction::Gla, forces);
    let (turret, tank) = (the(&w, P0, EU_ROCKET_TURRET), the(&w, P1, GLA_SCORPION));
    until(&mut w, 5 * S, "a hit", |w| hits(w, turret) > 0);
    w.step();
    assert!(w.entity(tank).unwrap().stunned());
    let at = w.entity(tank).unwrap().pos;
    order(&mut w, P1, CommandKind::Move { units: vec![tank], target: V(300, 300) });
    run(&mut w, 2 * S);
    assert_eq!(w.entity(tank).unwrap().pos, at);

    let forces = vec![
        Force::new(0, EU_POWER, 60, 330),
        Force::new(0, EU_ROCKET_TURRET, 200, 200),
        Force::new(1, APA_TRANSPORT, 200, 330),
    ];
    let mut w = scene(ZENITH, Faction::Apa, forces);
    let plane = the(&w, P1, APA_TRANSPORT);
    order(&mut w, P1, CommandKind::Move { units: vec![plane], target: V(200, 200) });
    until(&mut w, 40 * S, "its fall", |w| w.entity(plane).is_none());
}

/// Prism's tanks draw power, and hold their fire on a grid that is short of it.
#[test]
fn laser_tanks_need_power() {
    let tanks = |plants: bool| {
        let mut forces = vec![Force::new(0, EU_AEGIS, 200, 200), Force::new(1, GLA_BLACK_MARKET, 200, 235)];
        if plants {
            forces.push(Force::new(0, EU_POWER, 60, 330));
        }
        scene(PRISM, Faction::Gla, forces)
    };
    let mut w = tanks(true);
    assert_eq!((w.player(P0).power_drain, w.player(P0).power_supply), (1, 8));
    let tank = the(&w, P0, EU_AEGIS);
    let target = the(&w, P1, GLA_BLACK_MARKET);
    order(&mut w, P0, CommandKind::Attack { units: vec![tank], target });
    until(&mut w, 5 * S, "a shot", |w| hits(w, tank) > 0);
    let mut w = tanks(false);
    let (tank, target) = (the(&w, P0, EU_AEGIS), the(&w, P1, GLA_BLACK_MARKET));
    order(&mut w, P0, CommandKind::Attack { units: vec![tank], target });
    for _ in 0..10 * S {
        w.step();
        assert_eq!(hits(&w, tank), 0, "with no power");
    }
}

/// Critical Mass's shells leave radiation where they hit, and their tanks take what stands
/// around along.
#[test]
fn fission_tanks_burn_the_ground() {
    let forces = vec![Force::new(0, APA_WARLORD, 200, 200), Force::new(1, GLA_SCORPION, 200, 230)];
    let mut w = scene(CRITICAL_MASS, Faction::Gla, forces);
    until(&mut w, 5 * S, "radiation", |w| !w.clouds().is_empty());
    assert_eq!(w.clouds()[0].owner, P0);
    // Shot by enough of them, it goes with a blast that hits those near it.
    let forces = vec![
        Force::new(0, APA_WARLORD, 200, 200),
        Force::new(1, GLA_SCORPION, 200, 214),
        Force::new(1, GLA_ROCKET_BUGGY, 200, 260).times(12),
    ];
    let mut w2 = scene(CRITICAL_MASS, Faction::Gla, forces);
    let (tank, near) = (the(&w2, P0, APA_WARLORD), the(&w2, P1, GLA_SCORPION));
    until(&mut w2, 30 * S, "its end", |w| w.entity(tank).is_none());
    let before = hp(&w2, near);
    run(&mut w2, 2);
    assert!(hp(&w2, near) <= before - 100, "{before} to {}", hp(&w2, near));
}

/// Mirage's men and tunnels are hidden from the start, and one research hides the buildings that
/// stand and those still to come.
#[test]
fn camouflage_netting_hides_the_base() {
    let forces = vec![
        Force::new(0, GLA_TECH_LAB, 60, 330),
        Force::new(0, GLA_BARRACKS, 200, 200),
        Force::new(0, GLA_REBEL, 200, 180),
        Force::new(1, EU_RANGER, 200, 220),
    ];
    let mut w = scene(MIRAGE, Faction::Eu, forces);
    run(&mut w, 1);
    let sees = |w: &World, id| w.sees(P1, w.entity(id).unwrap());
    let (barracks, rebel) = (the(&w, P0, GLA_BARRACKS), the(&w, P0, GLA_REBEL));
    assert!(sees(&w, barracks) && !sees(&w, rebel));
    let watcher = the(&w, P1, EU_RANGER);
    order(&mut w, P0, CommandKind::Move { units: vec![rebel], target: V(200, 100) });
    research(&mut w, GLA_TECH_LAB, "Camouflage Netting");
    assert!(w.entity(watcher).is_some_and(|e| e.pos.distance(V(200, 200)) < g2_sim::Fx::from_int(40)));
    until(&mut w, 20 * S, "it to vanish", |w| !sees(w, barracks));
    let e = w.entity(barracks).unwrap();
    assert!(e.scrambled);
}

/// Once Short Fuse has the research, what is destroyed goes up, and any of theirs can do so when
/// told, far worse.
#[test]
fn demolitions_make_everyone_a_bomb() {
    let forces = vec![
        Force::new(0, GLA_TECH_LAB, 60, 330),
        Force::new(0, GLA_RADAR_VAN, 100, 330),
        Force::new(0, GLA_RADAR_VAN, 200, 200),
        Force::new(1, EU_APC, 200, 206),
        Force::new(1, EU_RANGER, 340, 60).times(10),
    ];
    let mut w = scene(SHORT_FUSE, Faction::Eu, forces);
    let vans = all(&w, P0, GLA_RADAR_VAN);
    let boom = |van| CommandKind::Ability { units: vec![van], slot: 1, aim: Aim::Here };
    assert_ne!(order(&mut w, P0, boom(vans[0])), vec![], "not researched");
    research(&mut w, GLA_TECH_LAB, "Demolitions");
    let (apc, rangers) = (the(&w, P1, EU_APC), all(&w, P1, EU_RANGER));
    assert_eq!(order(&mut w, P1, CommandKind::Attack { units: rangers, target: vans[1] }), vec![]);
    until(&mut w, 120 * S, "the van's end", |w| w.entity(vans[1]).is_none());
    run(&mut w, 2);
    let left = hp(&w, apc);
    assert!((100..230).contains(&left), "shot, it hurts who stands near: {left} of 240");

    // On command, beside the one it has just come up to.
    order(&mut w, P0, CommandKind::Move { units: vec![vans[0]], target: V(200, 196) });
    let rangers = all(&w, P1, EU_RANGER);
    order(&mut w, P1, CommandKind::Move { units: rangers, target: V(340, 60) });
    let there = |w: &World| w.entity(vans[0]).unwrap().pos.distance(w.entity(apc).unwrap().pos);
    until(&mut w, 60 * S, "its arrival", |w| there(w) < g2_sim::Fx::from_int(11));
    assert_eq!(order(&mut w, P0, boom(vans[0])), vec![]);
    run(&mut w, 2);
    assert!(w.entity(vans[0]).is_none() && w.entity(apc).is_none());
}

/// Sciences at another rank, powers of their own in the side's slots, and one that takes no
/// point: the general's sheet and keys.
#[test]
fn powers_and_sciences_are_the_generals() {
    let r = rules();
    let rank = |name: &str, g| r.science_rank(r.find_science(name).unwrap(), g);
    assert_eq!((rank("Leaflet Drop", None), rank("Leaflet Drop", Some(ZENITH))), (5, 3));
    assert_eq!((rank("Frenzy 1", None), rank("Frenzy 1", Some(TEN_THOUSAND))), (3, 1));
    let names = |f, g| r.support_powers(f, g).iter().map(|p| p.name).collect::<Vec<_>>();
    let cannon = |g| r.support_powers(Faction::Eu, g).into_iter().find(|p| p.name == "Orbital Cannon").unwrap();
    assert_eq!((cannon(None).cooldown_ticks, cannon(Some(ZENITH)).cooldown_ticks), (240 * S, 180 * S));
    // In the slot the side has it in, so its key is the same.
    let place = |v: Vec<&str>| v.iter().position(|n| *n == "Leaflet Drop");
    assert_eq!(place(names(Faction::Eu, None)), place(names(Faction::Eu, Some(ZENITH))));
    assert!(!names(Faction::Eu, None).contains(&"Carpet Bombing"));

    let forces = vec![Force::new(0, EU_TECH_LAB, 60, 330), Force::new(1, GLA_SCUD, 200, 200)];
    let mut w = scene(SKYHAMMER, Faction::Gla, forces);
    let carpet = slot(&w, "Carpet Bombing");
    assert_eq!(w.power_wait(P0, carpet), Some(240 * S), "for no point, once the lab stands");
    let refused = |w: &World, name| w.can_buy(P0, w.rules.find_science(name).unwrap());
    assert_eq!(refused(&w, "Gunship"), Err(Reject::Locked), "Skyhammer's comes in three levels");
    assert_eq!(buy(&mut w, "Gunship 1"), vec![]);
    assert_eq!(w.power_wait(P0, slot(&w, "Gunship")), Some(0));
}

/// What `def`'s sender has in the air within two seconds of the first.
fn volley(w: &mut World, def: DefId) -> usize {
    until(w, 30 * S, "the first", |w| !all(w, P0, def).is_empty());
    let mut up = std::collections::BTreeSet::new();
    for _ in 0..2 * S {
        up.extend(all(w, P0, def));
        w.step();
    }
    up.len()
}

/// Hive Mind's gamers send three drones at once.
#[test]
fn hive_minds_drones_come_in_threes() {
    let forces = vec![
        Force::new(0, AOC_GAMER, 200, 200),
        Force::new(0, AOC_LOOKOUT, 200, 240),
        Force::new(1, APA_BARRACKS, 200, 280),
    ];
    let mut w = scene(HIVE_MIND, Faction::Apa, forces);
    let gamer = the(&w, P0, AOC_GAMER);
    let target = the(&w, P1, APA_BARRACKS);
    assert_eq!(order(&mut w, P0, CommandKind::Attack { units: vec![gamer], target }), vec![]);
    assert_eq!(volley(&mut w, AOC_FPV), 3);
}

/// Long Shot's lorries fire two missiles where the side's fires one, the first Attack 'Ems takes the
/// first rank, and their pond is cheap and quick.
#[test]
fn long_shot_fires_two_for_one() {
    let r = rules();
    let first = r.find_science("Attack 'Ems 1").unwrap();
    assert_eq!((r.science_rank(first, None), r.science_rank(first, Some(LONG_SHOT))), (3, 1));
    let pond = |g| {
        let p = r.support_powers(Faction::Aoc, g).into_iter().find(|p| p.name == "The Flamboyance").unwrap();
        (r.def(r.own(g, AOC_POND)).cost.credits, p.cooldown_ticks)
    };
    assert_eq!((pond(None), pond(Some(LONG_SHOT))), ((5000, 300 * S), (2500, 225 * S)));

    let forces = vec![
        Force::new(0, AOC_BUDGET_CRUISE, 200, 100),
        Force::new(0, AOC_LOOKOUT, 200, 240),
        Force::new(1, APA_BARRACKS, 200, 280),
    ];
    let mut w = scene(LONG_SHOT, Faction::Apa, forces);
    let (lorry, target) = (the(&w, P0, AOC_BUDGET_CRUISE), the(&w, P1, APA_BARRACKS));
    assert_eq!(order(&mut w, P0, CommandKind::Attack { units: vec![lorry], target }), vec![]);
    assert_eq!(volley(&mut w, AOC_CRUISE_MISSILE), 2);
}

/// Open Secret's passers-by and gnomes go unseen, the Neighbour comes without a Garage, and one point hides
/// whatever stands in one place.
#[test]
fn nobody_sees_open_secret() {
    let forces = vec![
        Force::new(0, AOC_BARRACKS, 60, 330),
        Force::new(0, AOC_VOLUNTEER, 200, 180),
        Force::new(0, AOC_EAVESDROPPER, 220, 180),
        Force::new(0, AOC_COMBINE, 180, 180),
        Force::new(1, APA_RED_GUARD, 200, 210),
    ];
    let mut w = scene(OPEN_SECRET, Faction::Apa, forces);
    run(&mut w, 1);
    let sees = |w: &World, def| w.sees(P1, w.entity(the(w, P0, def)).unwrap());
    assert!(!sees(&w, AOC_VOLUNTEER) && !sees(&w, AOC_EAVESDROPPER) && sees(&w, AOC_COMBINE));
    let cafe = the(&w, P0, AOC_BARRACKS);
    let neighbour = common::train(&mut w, cafe, rules().own(Some(OPEN_SECRET), AOC_NEIGHBOUR));
    assert!(w.entity(neighbour).is_some());

    assert_eq!(buy(&mut w, "Nobody Home"), vec![]);
    let power = slot(&w, "Nobody Home");
    let use_it = CommandKind::Power { slot: power, at: V(180, 180) };
    until(&mut w, 200 * S, "the power", |w| w.power_wait(P0, power) == Some(0));
    assert_eq!(order(&mut w, P0, use_it), vec![]);
    run(&mut w, 5 * S);
    assert!(!sees(&w, AOC_COMBINE));
}
