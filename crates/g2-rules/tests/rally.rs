//! Rally points (OpenRA's `RallyPoint`), through public commands only: units a building trains
//! walk to its rally point, collectors from a supply center still go gathering, and only the
//! owner of a building that trains units can set one.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::rules;
use g2_sim::mission::Force;
use g2_sim::{CommandKind, Faction, GatherPhase, Order, Reject, Vec2, World};

fn base() -> Stage {
    let forces = vec![
        Force::new(0, EU_CC, 60, 120),
        Force::new(0, EU_POWER, 60, 190),
        Force::new(0, EU_BARRACKS, 120, 130),
        Force::new(0, EU_SUPPLY, 120, 90),
        Force::new(1, GLA_CC, 320, 320),
    ];
    stage(&[Faction::Eu, Faction::Gla], forces)
}

/// A unit trained after `SetRally` walks to the rally point and stops there; the rally is
/// the building's from then on, for every unit it trains.
#[test]
fn trained_units_walk_to_the_rally_point() {
    let mut s = base();
    let w = &mut s.w;
    let barracks = first(w, P0, EU_BARRACKS);
    let rally = Vec2::from_int(180, 170);
    assert_eq!(order(w, P0, CommandKind::SetRally { producer: barracks, at: rally }), vec![]);
    assert_eq!(w.entity(barracks).unwrap().rally, Some(rally));
    let squad = [train(w, barracks, EU_RANGER), train(w, barracks, EU_RANGER)];
    let new = w.entity(squad[1]).unwrap().order;
    assert!(matches!(new, Order::Move { .. }), "a new soldier sets off for the rally point: {new:?}");
    until(w, 60 * S, "both arrive", |w| squad.iter().all(|&u| w.entity(u).unwrap().order == Order::Idle));
    for u in squad {
        let d = w.entity(u).unwrap().pos.distance(rally);
        assert!(d <= g2_sim::Fx::from_int(8), "stopped {d:?} from the rally point");
    }
    s.replays();
}

/// A collector trained at a supply center with a rally point still goes to the nearest pile.
#[test]
fn collectors_keep_gathering_past_a_rally_point() {
    let mut w = base().w;
    let depot = first(&w, P0, EU_SUPPLY);
    let at = Vec2::from_int(60, 250);
    assert_eq!(order(&mut w, P0, CommandKind::SetRally { producer: depot, at }), vec![]);
    let new = train(&mut w, depot, EU_HARVESTER);
    let order = w.entity(new).unwrap().order;
    assert!(matches!(order, Order::Gather { phase: GatherPhase::ToPile, .. }), "{order:?}");
}

/// Only a building of one's own that trains units takes a rally point: not a power plant, a
/// unit, or an enemy's command center; a rejection changes nothing.
#[test]
fn set_rally_needs_an_own_producer() {
    let mut w = base().w;
    let at = Vec2::from_int(150, 150);
    let ranger = {
        let barracks = first(&w, P0, EU_BARRACKS);
        train(&mut w, barracks, EU_RANGER)
    };
    for (producer, why) in [
        (first(&w, P0, EU_POWER), Reject::CannotProduce),
        (ranger, Reject::CannotProduce),
        (first(&w, P1, GLA_CC), Reject::NotOwner),
    ] {
        assert_eq!(order(&mut w, P0, CommandKind::SetRally { producer, at }), vec![why]);
    }
    assert!(w.entities().all(|e| e.rally.is_none()), "no rally point was set");
}

/// The AI never sets rally points.
#[test]
fn the_ai_sets_no_rally_points() {
    let mut s = skirmish([Faction::Eu, Faction::Gla], 10_000);
    for p in &mut s.players {
        p.ai = Some(g2_sim::AiLevel::Hard);
    }
    let mut w = World::new(&s, rules());
    for _ in 0..4 * 60 * S {
        w.step();
        assert!(w.entities().all(|e| e.rally.is_none()));
    }
}
