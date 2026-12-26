//! Destructible bridges, through public commands only: fire brings a deck down, what stands on
//! it dies, routes go round by another bridge, and a constructor repairs it.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_sim::mission::{Difficulty, Force, MissionId};
use g2_sim::world::Event;
use g2_sim::{CommandKind, EntityId, Faction, Fx, Order, Vec2, World};

/// An EU tank and dozer west of the river.
fn west(more: &[Force]) -> Stage {
    let mut forces = vec![
        Force::new(0, EU_CC, 60, 60),
        Force::new(0, EU_AEGIS, 150, 200),
        Force::new(0, EU_DOZER, 150, 230),
        Force::new(1, GLA_CC, 350, 60),
    ];
    forces.extend_from_slice(more);
    stage_on(river(), &[Faction::Eu, Faction::Gla], &[], forces)
}

/// Walks `u` to `to` and returns the furthest south (largest y) it went.
fn round(w: &mut World, u: EntityId, to: Vec2) -> Fx {
    assert_eq!(order(w, P0, CommandKind::Move { units: vec![u], target: to }), vec![]);
    let mut south = Fx::ZERO;
    until(w, 240 * S, "arrival", |w| {
        let e = w.entity(u).unwrap();
        south = south.max(e.pos.y);
        e.order == Order::Idle
    });
    assert!(w.entity(u).unwrap().pos.distance(to) < Fx::from_int(6), "{u:?} reached {to:?}");
    south
}

#[test]
fn a_bridge_falls_to_fire_routes_go_round_and_a_constructor_repairs_it() {
    let mut w = west(&[Force::new(0, EU_RANGER, 200, 200)]).w;
    let (tank, squad) = (first(&w, P0, EU_AEGIS), first(&w, P0, EU_RANGER));
    // Over the near bridge and back while it stands: the short way.
    assert!(round(&mut w, tank, Vec2::from_int(250, 200)) < Fx::from_int(230));
    assert!(round(&mut w, tank, Vec2::from_int(150, 200)) < Fx::from_int(230));
    walk(&mut w, squad, Vec2::from_int(200, 200));
    assert_eq!(w.bridge_at(w.entity(squad).unwrap().pos), Some(0), "the squad stands on the deck");

    w.submit(P0, CommandKind::AttackBridge { units: vec![tank], bridge: 0 });
    let mut fell = false;
    until(&mut w, 30 * 600, "the bridge falling", |w| {
        fell |= w.events().iter().any(|e| matches!(e, Event::BridgeDown { bridge: 0, .. }));
        fell
    });
    assert!(w.bridge(0).unwrap().down && w.bridge(0).unwrap().hp == 0);
    assert!(w.entity(squad).is_none(), "the squad on the deck fell with it");
    assert_eq!(w.bridge(1).unwrap().hp, 200_000, "the other bridge is untouched");
    w.step();
    assert_eq!(w.entity(tank).unwrap().order, Order::Idle, "nothing left to fire at");
    // Across now means round by the far bridge.
    assert!(round(&mut w, tank, Vec2::from_int(250, 200)) > Fx::from_int(340), "went round by the south bridge");

    // A dozer repairs it from the near end; the deck opens once it is done.
    let dozer = first(&w, P0, EU_DOZER);
    w.submit(P0, CommandKind::RepairBridge { units: vec![dozer], bridge: 0 });
    let mut up = false;
    until(&mut w, 30 * 240, "the repair", |w| {
        up |= w.events().iter().any(|e| matches!(e, Event::BridgeUp { bridge: 0 }));
        up
    });
    assert_eq!(w.bridge(0).unwrap().hp, 200_000);
    assert!(round(&mut w, tank, Vec2::from_int(150, 200)) < Fx::from_int(230), "the short way again");
}

/// Nothing is hashed for bridges nobody touched, and a match with a fallen bridge replays.
#[test]
fn bridges_replay_and_hash_only_once_hurt() {
    let mut s = west(&[]);
    let mut plain = s.setup.clone();
    plain.map.bridges.clear();
    let bare = World::with_mission(&plain, s.rules, MissionId(0), Difficulty::Normal);
    assert_eq!(s.w.state_hash(), bare.state_hash());
    let tank = first(&s.w, P0, EU_AEGIS);
    s.w.submit(P0, CommandKind::AttackBridge { units: vec![tank], bridge: 0 });
    until(&mut s.w, 600 * S, "the bridge falling", |w| w.bridge(0).unwrap().down);
    s.replays();
}
