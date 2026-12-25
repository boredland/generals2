//! The GLA tunnel network, through public commands only: units that go in at one tunnel come
//! out at any other of their player's, the network holds ten, units inside heal, and they live
//! on while one tunnel stands and die with the last.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::rules;
use g2_sim::mission::Force;
use g2_sim::{CommandKind, EntityId, Faction, Order, Vec2, World};

/// Two tunnels of the GLA's far apart, and `forces`.
fn network(forces: &[Force]) -> (World, EntityId, EntityId) {
    let mut all_forces = vec![
        Force::new(0, GLA_CC, 60, 330),
        Force::new(0, GLA_TUNNEL, 110, 70),
        Force::new(0, GLA_TUNNEL, 200, 190),
        Force::new(1, EU_CC, 340, 340),
    ];
    all_forces.extend_from_slice(forces);
    let w = stage(&[Faction::Gla, Faction::Eu], all_forces).w;
    let t = all(&w, P0, GLA_TUNNEL);
    (w, t[0], t[1])
}

fn get_in(w: &mut World, units: &[EntityId], tunnel: EntityId) {
    assert_eq!(order(w, P0, CommandKind::Garrison { units: units.to_vec(), container: tunnel }), vec![]);
    until(w, 90 * S, "getting in", |w| {
        units.iter().all(|&u| w.entity(u).is_none_or(|e| e.inside.is_some() || e.order == Order::Idle))
    });
}

#[test]
fn units_entering_one_tunnel_leave_by_another() {
    let (mut w, a, b) = network(&[Force::new(0, GLA_REBEL, 110, 90).times(3)]);
    let squad = all(&w, P0, GLA_REBEL);
    get_in(&mut w, &squad, a);
    assert!(squad.iter().all(|&s| w.entity(s).unwrap().inside == Some(a)), "all in by tunnel A");
    assert_eq!(w.occupants(b).len(), 3, "the far tunnel holds the same three");
    assert_eq!(order(&mut w, P0, CommandKind::Evacuate { container: b }), vec![]);
    let bpos = w.entity(b).unwrap().pos;
    for &s in &squad {
        let e = w.entity(s).unwrap();
        assert!(e.inside.is_none(), "out");
        assert!(e.pos.distance(bpos) < g2_sim::Fx::from_int(20), "out at tunnel B, not A: {:?}", e.pos);
    }
    assert!(w.occupants(a).is_empty());
}

#[test]
fn the_network_holds_ten() {
    assert_eq!(rules().def(GLA_TUNNEL).garrison.unwrap().capacity, 10);
    let (mut w, a, b) =
        network(&[Force::new(0, GLA_REBEL, 110, 90).times(6), Force::new(0, GLA_REBEL, 200, 210).times(5)]);
    let squad = all(&w, P0, GLA_REBEL);
    get_in(&mut w, &squad[..6], a);
    get_in(&mut w, &squad[6..], b);
    let inside = squad.iter().filter(|&&s| w.entity(s).unwrap().inside.is_some()).count();
    assert_eq!(inside, 10, "ten fit in the whole network, whichever tunnel they use");
    assert_eq!((w.garrison_room(P0, a), w.garrison_room(P0, b)), (Some(0), Some(0)));
    assert_eq!(w.garrison_room(P1, a), None, "an enemy can't use our network");
}

#[test]
fn units_inside_heal_to_full_within_five_seconds() {
    let (mut w, a, _) = network(&[Force::new(0, GLA_REBEL, 110, 100), Force::new(1, EU_RANGER, 110, 125)]);
    let (rebel, enemy) = (first(&w, P0, GLA_REBEL), first(&w, P1, EU_RANGER));
    let max = w.max_hp(w.entity(rebel).unwrap());
    until(&mut w, 60 * S, "wounded", |w| w.entity(rebel).unwrap().hp < max / 2);
    w.submit(P1, CommandKind::Move { units: vec![enemy], target: Vec2::from_int(110, 250) });
    get_in(&mut w, &[rebel], a);
    assert_eq!(w.entity(rebel).expect("it got away").inside, Some(a));
    until(&mut w, 6 * S, "healed", |w| w.entity(rebel).unwrap().hp >= max);
}

#[test]
fn units_inside_survive_a_tunnel_and_die_with_the_last() {
    let (mut w, a, b) =
        network(&[Force::new(0, GLA_REBEL, 110, 90).times(2), Force::new(1, EU_AEGIS, 160, 60).times(6)]);
    let (squad, tanks) = (all(&w, P0, GLA_REBEL), all(&w, P1, EU_AEGIS));
    get_in(&mut w, &squad, a);
    let assault = |w: &mut World, x, y| {
        assert_eq!(
            order(w, P1, CommandKind::AttackMove { units: tanks.clone(), target: Vec2::from_int(x, y) }),
            vec![]
        );
    };
    assault(&mut w, 110, 95);
    until(&mut w, 240 * S, "tunnel A falls", |w| w.entity(a).is_none());
    for &s in &squad {
        let e = w.entity(s).expect("alive after the first tunnel falls");
        assert_eq!(e.inside, Some(b), "moved over to the standing tunnel");
    }
    assault(&mut w, 200, 215);
    until(&mut w, 240 * S, "tunnel B falls", |w| w.entity(b).is_none());
    assert!(squad.iter().all(|&s| w.entity(s).is_none()), "everyone inside dies with the last tunnel");
}
