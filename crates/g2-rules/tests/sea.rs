//! Boats (`g2_sim::sea`): they keep to the water and land units to the land, a shore building launches
//! them, ducks and torpedo runs go off at what stands by the water, and bridges come down from below.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::rules;
use g2_sim::command::Reject;
use g2_sim::mission::{Difficulty, Force, MissionId};
use g2_sim::world::Event;
use g2_sim::{Angle, CommandKind, EntityId, Faction, Fx, Order, Rules, Vec2, World};

/// The river, the AntiOrcCoalition west of it and the EU east.
fn banks(more: &[Force]) -> World {
    let mut forces = vec![Force::new(0, AOC_CC, 60, 60), Force::new(1, EU_CC, 350, 60)];
    forces.extend_from_slice(more);
    stage_on(river(), &[Faction::Aoc, Faction::Eu], &[], forces).w
}

fn wet(w: &World, id: EntityId) -> bool {
    w.map.wet(w.entity(id).unwrap().pos)
}

/// A boat goes under the bridges, and as near to a place ashore as the water lets it.
#[test]
fn boats_keep_to_the_water() {
    let mut w = banks(&[Force::new(0, AOC_BATHTUB, 200, 60).times(3), Force::new(0, AOC_VOLUNTEER, 170, 200)]);
    let boats = all(&w, P0, AOC_BATHTUB);
    for (to, near) in [((200, 380), 20), ((120, 300), 85), ((300, 40), 105)] {
        let to = Vec2::from_int(to.0, to.1);
        assert_eq!(order(&mut w, P0, CommandKind::Move { units: boats.clone(), target: to }), vec![]);
        until(&mut w, 60 * S, "the boats", |w| {
            assert!(boats.iter().all(|&b| wet(w, b)), "a boat ashore");
            boats.iter().all(|&b| w.entity(b).unwrap().order == Order::Idle)
        });
        for &b in &boats {
            let at = w.entity(b).unwrap().pos;
            assert!(at.distance(to) < Fx::from_int(near), "{at:?} for {to:?}");
        }
    }
    // Sent off together, each goes its own way.
    let man = first(&w, P0, AOC_VOLUNTEER);
    let units = vec![man, boats[0]];
    order(&mut w, P0, CommandKind::Move { units, target: Vec2::from_int(186, 200) });
    until(&mut w, 60 * S, "both", |w| [man, boats[0]].iter().all(|&u| w.entity(u).unwrap().order == Order::Idle));
    assert!(wet(&w, boats[0]) && w.entity(man).unwrap().pos.distance(Vec2::from_int(186, 200)) < Fx::from_int(4));
}

/// The ramp stands by the water or not at all, puts its boats in it, and mends them.
#[test]
fn a_ramp_launches_boats() {
    let mut w = banks(&[Force::new(0, AOC_FACTORY, 60, 110), Force::new(0, AOC_TRACTOR, 160, 90)]);
    let dozer = first(&w, P0, AOC_TRACTOR);
    let build = |x: i64| CommandKind::Build {
        builder: dozer,
        def: AOC_RAMP,
        pos: Vec2::from_int(x, 90),
        facing: Angle::degrees(45),
    };
    assert_eq!(order(&mut w, P0, build(140)), vec![Reject::InvalidPlacement]);
    assert_eq!(order(&mut w, P0, build(178)), vec![]);
    until(&mut w, 120 * S, "the ramp", |w| all(w, P0, AOC_RAMP).iter().any(|&r| w.entity(r).unwrap().is_complete()));
    let ramp = first(&w, P0, AOC_RAMP);
    order(&mut w, P0, CommandKind::Train { producer: ramp, def: AOC_BATHTUB });
    until(&mut w, 60 * S, "a boat", |w| !all(w, P0, AOC_BATHTUB).is_empty());
    assert_eq!(w.entity(ramp).unwrap().hull, Angle(0), "it faces the water, however it was turned");
    let boat = first(&w, P0, AOC_BATHTUB);
    assert!(wet(&w, boat));
    assert!(w.offers_of(P0, AOC_TRACTOR).contains(&AOC_RAMP));
}

/// On a map without water there is nothing to do with any of it, so it isn't offered.
#[test]
fn a_dry_map_has_no_navy() {
    let w = stage(&[Faction::Aoc, Faction::Eu], vec![Force::new(0, AOC_CC, 60, 60), Force::new(1, EU_CC, 350, 60)]).w;
    assert!(!w.has_sea() && !w.offers_of(P0, AOC_TRACTOR).contains(&AOC_RAMP));
    let run = rules().find_science("Torpedo Run").unwrap();
    assert!(!w.science_open(P0, run) && banks(&[]).science_open(P0, run));
}

/// Land and water shoot at each other within reach, and nobody drives into the river after a boat.
#[test]
fn nobody_wades_in_after_a_boat() {
    let mut w = banks(&[Force::new(0, AOC_BATHTUB, 200, 120), Force::new(1, EU_RANGER, 262, 120).times(2)]);
    let (boat, men) = (first(&w, P0, AOC_BATHTUB), all(&w, P1, EU_RANGER));
    let units = men.clone();
    // Past the boat, just out of reach of it.
    order(&mut w, P1, CommandKind::AttackMove { units, target: Vec2::from_int(262, 200) });
    until(&mut w, 60 * S, "the walk", |w| men.iter().all(|&m| w.entity(m).unwrap().order == Order::Idle));
    assert!(men.iter().all(|&m| w.entity(m).unwrap().pos.y > Fx::from_int(190)));
    let full = w.entity(men[0]).unwrap().hp;
    order(&mut w, P0, CommandKind::Attack { units: vec![boat], target: men[0] });
    run(&mut w, 20 * S);
    assert!(wet(&w, boat) && w.entity(men[0]).is_none_or(|e| e.hp == full), "out of its reach they are safe");
}

/// A duck is hidden, waits for the word, and takes 600 off the one thing it is sent at.
#[test]
fn a_duck_goes_off_at_what_it_is_sent_at() {
    let mut w = banks(&[Force::new(0, AOC_DUCK, 200, 60), Force::new(1, EU_BARRACKS, 224, 140)]);
    let (duck, hall) = (first(&w, P0, AOC_DUCK), first(&w, P1, EU_BARRACKS));
    assert!(w.hidden(w.entity(duck).unwrap()));
    let full = w.entity(hall).unwrap().hp;
    order(&mut w, P0, CommandKind::Move { units: vec![duck], target: Vec2::from_int(204, 140) });
    run(&mut w, 30 * S);
    assert_eq!(w.entity(hall).unwrap().hp, full);
    assert_eq!(order(&mut w, P0, CommandKind::Attack { units: vec![duck], target: hall }), vec![]);
    run(&mut w, 5 * S);
    assert!(w.entity(duck).is_none() && w.entity(hall).unwrap().hp < full);
}

/// Ducks bring a bridge down from below, and are spent on it.
#[test]
fn ducks_bring_a_bridge_down() {
    let mut w = banks(&[Force::new(0, AOC_DUCK, 200, 100).times(4)]);
    let ducks = all(&w, P0, AOC_DUCK);
    order(&mut w, P0, CommandKind::AttackBridge { units: ducks, bridge: 0 });
    until(&mut w, 60 * S, "the bridge", |w| w.bridge(0).unwrap().down);
    run(&mut w, 2 * S);
    assert!(all(&w, P0, AOC_DUCK).is_empty());
}

/// A torpedo run comes up the water, whoever's it is, and hits what stands by it; far from the water it can't be
/// called.
#[test]
fn a_torpedo_run_comes_by_water() {
    let forces = vec![
        Force::new(0, AOC_CC, 60, 60),
        Force::new(1, EU_CC, 350, 60),
        Force::new(1, EU_BARRACKS, 226, 300),
        Force::new(0, AOC_VOLUNTEER, 214, 280),
    ];
    let st = stage_on(river(), &[Faction::Aoc, Faction::Eu], &[], forces);
    const ALL: &[(u32, u32)] = &[(0, 30), (0, 0), (0, 0), (0, 0), (0, 0)];
    let all_ranks: &'static Rules = Box::leak(Box::new(Rules { ranks: ALL, ..*st.rules }));
    let mut w = World::with_mission(&st.setup, all_ranks, MissionId(0), Difficulty::Normal);
    let hall = first(&w, P1, EU_BARRACKS);
    let full = w.entity(hall).unwrap().hp;
    let science = rules().find_science("Torpedo Run").unwrap();
    assert_eq!(order(&mut w, P0, CommandKind::BuyScience { science }), vec![]);
    let slot = rules().support_powers(Faction::Aoc, None).iter().position(|p| p.name == "Torpedo Run").unwrap() as u8;
    let call = |x: i64| CommandKind::Power { slot, at: Vec2::from_int(x, 300) };
    assert_eq!(order(&mut w, P0, call(236)), vec![Reject::InvalidTarget], "too far from the water");
    assert_eq!(order(&mut w, P0, call(220)), vec![]);
    run(&mut w, S);
    let ducks = all(&w, P0, AOC_DUCK);
    assert!(!ducks.is_empty());
    let units = ducks.clone();
    assert_eq!(order(&mut w, P0, CommandKind::Stop { units }), vec![Reject::NotOwner], "they take no orders");
    let mut landed = 0;
    for _ in 0..60 * S {
        w.step();
        landed += w.events().iter().filter(|e| matches!(e, Event::Landed { .. })).count();
    }
    assert_eq!(landed, 3);
    assert!(
        w.entity(hall).is_none_or(|h| h.hp <= full - 1000 * 100 / 2),
        "{:?} of {full}",
        w.entity(hall).map(|h| h.hp)
    );
}

/// A computer player whose water leads to the enemy builds a ramp and sends boats and ducks; on a dry map it does
/// neither.
#[test]
fn the_computer_puts_to_sea() {
    let hq = [
        Force::new(1, AOC_CC, 130, 60),
        Force::new(1, AOC_POWER, 100, 40),
        Force::new(1, AOC_POWER, 100, 70),
        Force::new(1, AOC_POWER, 70, 40),
        Force::new(1, AOC_SUPPLY, 60, 80),
        Force::new(1, AOC_BARRACKS, 100, 110),
        Force::new(1, AOC_FACTORY, 60, 130),
        Force::new(1, AOC_TRACTOR, 130, 90),
        Force::new(1, AOC_LOANER, 120, 140).times(12),
        Force::new(0, EU_CC, 350, 60),
        Force::new(0, EU_CC, 234, 260),
        Force::new(0, EU_CC, 228, 310),
        // Somebody who has seen it.
        Force::new(1, AOC_BATHTUB, 200, 240),
    ];
    for map in [river(), g2_rules::crater_ridge()] {
        let sea = !map.water.is_empty();
        let forces = hq.iter().copied().filter(|f| sea || f.def != AOC_BATHTUB).collect();
        let mut w = seated(map, &[(Faction::Eu, None), (Faction::Aoc, Some(g2_sim::AiLevel::Hard))], forces).w;
        let (mut ramp, mut boats, mut spent) = (false, 0, 0);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..6 * 60 * S {
            w.step();
            ramp |= !all(&w, P1, AOC_RAMP).is_empty();
            boats = boats.max(all(&w, P1, AOC_BATHTUB).len());
            for id in all(&w, P1, AOC_DUCK) {
                spent += seen.insert(id) as usize;
            }
        }
        assert_eq!((ramp, boats > 1, spent > 0), (sea, sea, sea), "{boats} boats, {spent} ducks");
    }
}
