//! Orders and what they do whatever the units: building and paying, queues and refunds, moves
//! in formation, attacks and guards, and how a match ends.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::{crater_ridge, rules};
use g2_sim::command::Reject;
use g2_sim::entity::Product;
use g2_sim::mission::Force;
use g2_sim::world::Event;
use g2_sim::{Angle, CommandKind, EntityId, Faction, Fx, Order, PlayerId, Vec2, World};

const START: i64 = 10_000;

fn eu() -> World {
    World::new(&skirmish([Faction::Eu, Faction::Gla], START), rules())
}

/// A match opens with a command center and one constructor a side.
#[test]
fn a_skirmish_starts_with_a_command_center_and_a_constructor() {
    for f in Faction::ALL {
        let w = World::new(&skirmish([f, Faction::Eu], START), rules());
        let mut own: Vec<_> = w.entities().filter(|e| e.owner == Some(P0)).map(|e| e.def).collect();
        let mut want = vec![rules().command_center(f), rules().starting_constructor(f)];
        own.sort();
        want.sort();
        assert_eq!(own, want, "{f:?}");
        assert_eq!(w.player(P0).credits, START);
    }
}

#[test]
fn foundations_cost_up_front_and_need_a_constructor_on_site() {
    let mut w = eu();
    let dozer = first(&w, P0, EU_DOZER);
    let pos = Vec2::from_int(130, 110);
    assert_eq!(order(&mut w, P0, CommandKind::Build { builder: dozer, def: EU_POWER, pos, facing: Angle(0) }), vec![]);
    assert_eq!(w.player(P0).credits, START - rules().def(EU_POWER).cost.credits);
    let site = first(&w, P0, EU_POWER);
    order(&mut w, P0, CommandKind::Stop { units: vec![dozer] });
    let frozen = w.entity(site).unwrap().construction;
    run(&mut w, 90);
    assert_eq!(w.entity(site).unwrap().construction, frozen, "no progress without a builder");
    assert_eq!(order(&mut w, P0, CommandKind::Construct { units: vec![dozer], site }), vec![]);
    run(&mut w, rules().def(EU_POWER).build_ticks + 20 * S);
    assert!(w.entity(site).unwrap().is_complete());
    assert_eq!(w.entity(dozer).unwrap().order, Order::Idle);
}

/// What a building trains comes out of its front, whichever way that was turned; out of one nobody
/// turned, toward the map's centre. Either way it all replays.
#[test]
fn units_come_out_where_a_turned_building_faces() {
    for (facing, out) in [(0, Vec2::from_int(0, 1)), (90, Vec2::from_int(1, 0)), (225, Vec2::from_int(-1, -1))] {
        let mut setup = skirmish([Faction::Eu, Faction::Gla], 100_000);
        setup.map = crater_ridge();
        let mut w = World::new(&setup, rules());
        let build = |w: &mut World, def, x, y, facing| {
            let builder = first(w, P0, EU_DOZER);
            let (pos, facing) = (Vec2::from_int(x, y), Angle::degrees(facing));
            assert_eq!(order(w, P0, CommandKind::Build { builder, def, pos, facing }), vec![]);
            let site = first(w, P0, def);
            assert_eq!(w.entity(site).unwrap().hull, facing);
            until(w, 120 * S, "construction", |w| w.entity(site).unwrap().is_complete());
            site
        };
        build(&mut w, EU_POWER, 60, 110, 0);
        let barracks = build(&mut w, EU_BARRACKS, 40, 80, facing);
        order(&mut w, P0, CommandKind::Train { producer: barracks, def: EU_RANGER });
        until(&mut w, 60 * S, "training", |w| !all(w, P0, EU_RANGER).is_empty());
        let off = w.entity(first(&w, P0, EU_RANGER)).unwrap().pos - w.entity(barracks).unwrap().pos;
        assert!(off.bearing().off(out.bearing()).abs() < 400, "{facing}: {off:?}");
        let replay = w.replay(&setup);
        let decoded = g2_sim::Replay::decode(&replay.encode()).unwrap();
        assert_eq!(g2_sim::verify_replay(&decoded, setup.map.clone(), rules()), Ok(w.state_hash()));
    }
}

/// Buildings take the box they stand on, turned as they are: two may stand wall to wall, a narrow
/// gap takes a long one only end on, and the ground in front of what trains units stays free.
#[test]
fn buildings_are_kept_apart_by_their_boxes() {
    let w = stage(
        &[Faction::Eu, Faction::Gla],
        vec![Force::new(0, EU_ORBITAL_CANNON, 200, 200), Force::new(0, EU_BARRACKS, 300, 180)],
    )
    .w;
    let half = |d| rules().def(d).body.unwrap();
    let hair = Fx::from_ratio(1, 10);
    let at = |x: Fx, y: Fx| Vec2::from_int(200, 200) + Vec2::new(x, y);
    let ok = |def, pos, facing| w.check_placement(def, pos, Angle::degrees(facing)).is_ok();
    let [wide, long] = half(EU_ORBITAL_CANNON);
    assert!(long > wide + Fx::from_int(3));
    // Beside it, side to side; then with its long side across.
    let beside = at(wide * Fx::from_int(2) + hair, Fx::ZERO);
    assert!(ok(EU_ORBITAL_CANNON, beside, 0) && ok(EU_ORBITAL_CANNON, beside, 180));
    assert!(!ok(EU_ORBITAL_CANNON, beside, 90) && !ok(EU_ORBITAL_CANNON, beside, 45));
    assert!(!ok(EU_ORBITAL_CANNON, at(wide * Fx::from_int(2) - hair, Fx::ZERO), 0));
    assert!(ok(EU_ORBITAL_CANNON, at(wide + long + hair, Fx::ZERO), 90));
    // The barracks trains toward the middle of the map (+y here): nothing right there, but behind it.
    let (b, plant) = (Vec2::from_int(300, 180), half(EU_POWER));
    let near = half(EU_BARRACKS)[1] + plant[1] + hair;
    let exit = rules().def(EU_BARRACKS).exit;
    assert!(exit > Fx::from_int(6));
    assert!(!ok(EU_POWER, b + Vec2::new(Fx::ZERO, near), 0));
    assert!(ok(EU_POWER, b + Vec2::new(Fx::ZERO, near + exit), 0));
    assert!(ok(EU_POWER, b - Vec2::new(Fx::ZERO, near), 0));
    // Its own way out must be free as well: a second one may turn its back to the first, not its front.
    let behind = b - Vec2::new(Fx::ZERO, half(EU_BARRACKS)[1] * Fx::from_int(2) + hair);
    assert!(ok(EU_BARRACKS, behind, 180) && !ok(EU_BARRACKS, behind, 0));
}

#[test]
fn unaffordable_and_foreign_commands_are_rejected_without_side_effects() {
    let mut w = World::new(&skirmish([Faction::Eu; 2], 100), rules());
    let (dozer, theirs) = (first(&w, P0, EU_DOZER), first(&w, P1, EU_DOZER));
    let build = CommandKind::Build { builder: dozer, def: EU_POWER, pos: Vec2::from_int(130, 110), facing: Angle(0) };
    assert_eq!(order(&mut w, P0, build), vec![Reject::InsufficientFunds]);
    assert_eq!(w.player(P0).credits, 100);
    assert!(all(&w, P0, EU_POWER).is_empty(), "no foundation placed");
    assert_eq!(w.entity(dozer).unwrap().order, Order::Idle);
    let away = CommandKind::Move { units: vec![theirs], target: Vec2::from_int(10, 10) };
    assert_eq!(order(&mut w, P0, away), vec![Reject::NotOwner]);
    assert_eq!(w.entity(theirs).unwrap().order, Order::Idle);
}

/// Cancelling a foundation removes it and pays its price back in full; its builder stops
/// working on it. A finished building can't be cancelled.
#[test]
fn cancelling_a_foundation_refunds_it_in_full() {
    let mut w = eu();
    let (dozer, cc) = (first(&w, P0, EU_DOZER), first(&w, P0, EU_CC));
    let pos = Vec2::from_int(130, 110);
    order(&mut w, P0, CommandKind::Build { builder: dozer, def: EU_POWER, pos, facing: Angle(0) });
    let site = first(&w, P0, EU_POWER);
    until(&mut w, 20 * S, "under way", |w| w.entity(site).unwrap().construction.is_some_and(|t| t > 0));
    assert_eq!(order(&mut w, P0, CommandKind::CancelConstruction { site }), vec![]);
    assert!(w.entity(site).is_none(), "the foundation is gone");
    assert_eq!((w.player(P0).credits, w.stats(P0).spent), (START, 0), "paid back in full");
    assert_eq!(w.entity(dozer).unwrap().order, Order::Idle, "its builder stops");
    assert_eq!(order(&mut w, P0, CommandKind::CancelConstruction { site: cc }), vec![Reject::NoSuchEntity]);
}

/// Cancelling pays back in full: the last item in the queue, or the last of a kind; one of a
/// kind not queued is refused and nothing changes.
#[test]
fn cancelled_items_are_refunded() {
    let forces =
        vec![Force::new(0, EU_BARRACKS, 100, 100), Force::new(0, EU_POWER, 60, 60), Force::new(1, GLA_CC, 320, 320)];
    let mut w = stage(&[Faction::Eu, Faction::Gla], forces).w;
    let barracks = first(&w, P0, EU_BARRACKS);
    let credits = w.player(P0).credits;
    for def in [EU_RANGER, EU_ROCKETS, EU_RANGER, EU_RANGER] {
        assert_eq!(order(&mut w, P0, CommandKind::Train { producer: barracks, def }), vec![]);
    }
    let price = |d| rules().def(d).cost.credits;
    let queue = |w: &World| w.entity(barracks).unwrap().queue.iter().map(|p| p.item).collect::<Vec<_>>();
    order(&mut w, P0, CommandKind::CancelTrain { producer: barracks });
    let rockets = CommandKind::CancelItem { producer: barracks, item: Product::Unit(EU_ROCKETS) };
    assert_eq!(order(&mut w, P0, rockets.clone()), vec![]);
    assert_eq!(queue(&w), [Product::Unit(EU_RANGER); 2], "the rockets went, two rangers stay");
    let left = 2 * price(EU_RANGER);
    assert_eq!((w.player(P0).credits, w.stats(P0).spent), (credits - left, left));
    assert_eq!(order(&mut w, P0, rockets), vec![Reject::CannotProduce], "none of that kind left");
    assert_eq!(queue(&w).len(), 2);
}

/// A move into a spot enclosed by terrain ends on the free cell nearest the clicked point, and
/// the unit stays there; no route keeps searching.
#[test]
fn a_move_to_an_unreachable_point_stops_at_the_closest_reachable_one() {
    let mut setup = skirmish([Faction::Eu, Faction::Gla], START);
    // A square "lake" of terrain from (140,120) to (180,160); the target is inside it.
    let (cols, rows) = g2_sim::nav::Grid::dims(setup.map.width, setup.map.height);
    setup.map.terrain = (0..cols * rows)
        .map(|i| {
            let c = g2_sim::nav::Grid::centre((i % cols) as i32, (i / cols) as i32);
            (140..180).contains(&c.x.floor_int()) && (120..160).contains(&c.y.floor_int())
        })
        .collect();
    let mut w = World::new(&setup, rules());
    let dozer = first(&w, P0, EU_DOZER);
    walk(&mut w, dozer, Vec2::from_int(150, 140));
    let stop = w.entity(dozer).unwrap().pos;
    let (x, y) = (stop.x.to_f32(), stop.y.to_f32());
    assert!((134.0..=140.0).contains(&x) && (120.0..=160.0).contains(&y), "stops on the near shore, at {stop:?}");
    run(&mut w, 10 * S);
    assert_eq!(w.entity(dozer).unwrap().pos, stop, "waits there instead of wandering");
}

/// `forces` of the GLA's against an EU command center far off.
fn gla(forces: &[Force]) -> World {
    let mut all = vec![Force::new(0, GLA_CC, 40, 40), Force::new(1, EU_CC, 360, 360)];
    all.extend_from_slice(forces);
    stage(&[Faction::Gla, Faction::Eu], all).w
}

/// A group spreads out around where it is sent, and the straight lines from where its units
/// stood to where they are sent don't cross.
#[test]
fn a_group_moves_in_formation() {
    let mut w = gla(&[Force::new(0, GLA_REBEL, 110, 110).times(10)]);
    let squad = all(&w, P0, GLA_REBEL);
    run(&mut w, S);
    for target in [Vec2::from_int(300, 300), Vec2::from_int(60, 300), Vec2::from_int(300, 60)] {
        order(&mut w, P0, CommandKind::Move { units: squad.clone(), target });
        let leg = |&u: &EntityId| {
            let e = w.entity(u).unwrap();
            let Order::Move { target, .. } = e.order else { panic!("{u:?} has no move order") };
            (e.pos, target)
        };
        let legs: Vec<(Vec2, Vec2)> = squad.iter().map(leg).collect();
        let side = |p: Vec2, q: Vec2, r: Vec2| ((q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x)).0.signum();
        for (i, &(a, b)) in legs.iter().enumerate() {
            for &(c, d) in &legs[i + 1..] {
                let cross = side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0;
                assert!(!cross, "to {target:?}: paths cross: {a:?}-{b:?} {c:?}-{d:?}");
            }
        }
        until(&mut w, 90 * S, "arrival", |w| squad.iter().all(|&u| w.entity(u).unwrap().order == Order::Idle));
        let pos: Vec<Vec2> = squad.iter().map(|&id| w.entity(id).unwrap().pos).collect();
        let apart = rules().def(GLA_REBEL).radius;
        for (i, p) in pos.iter().enumerate() {
            assert!(p.distance(target) < Fx::from_int(20));
            assert!(pos[i + 1..].iter().all(|q| p.distance(*q) >= apart), "two stand on one spot");
        }
    }
}

/// Tanks ordered together with infantry don't pull ahead.
#[test]
fn a_group_moves_at_its_slowest_members_pace() {
    let mut w = gla(&[Force::new(0, GLA_REBEL, 110, 110).times(3), Force::new(0, GLA_SCORPION, 120, 130).times(3)]);
    let group: Vec<EntityId> = all(&w, P0, GLA_REBEL).into_iter().chain(all(&w, P0, GLA_SCORPION)).collect();
    let (slow, fast) = (rules().def(GLA_REBEL).speed(), rules().def(GLA_SCORPION).speed());
    assert!(fast > slow, "the test needs two speeds");
    order(&mut w, P0, CommandKind::Move { units: group.clone(), target: Vec2::from_int(300, 300) });
    let start: Vec<Vec2> = group.iter().map(|&u| w.entity(u).unwrap().pos).collect();
    run(&mut w, 10 * S);
    for (&u, &from) in group.iter().zip(&start) {
        let moved = w.entity(u).unwrap().pos.distance(from);
        // A little sideways separation is allowed for.
        assert!(moved <= slow * Fx::from_int(10 * S as i64) + Fx::from_int(4), "{u:?} moved {moved:?}, ahead");
    }
}

/// Shots in one tick resolve together, after every unit has moved and aimed: of two tanks that
/// kill each other with the same tick's shots both die, whichever comes first in entity order.
#[test]
fn mutual_kills_resolve_together() {
    let forces = vec![
        Force::new(0, APA_CC, 40, 40),
        Force::new(1, APA_CC, 360, 360),
        Force::new(0, APA_WARLORD, 185, 200),
        Force::new(1, APA_WARLORD, 215, 200),
    ];
    let mut w = stage(&[Faction::Apa; 2], forces).w;
    let tanks = [first(&w, P0, APA_WARLORD), first(&w, P1, APA_WARLORD)];
    w.step();
    for (p, t) in tanks.iter().enumerate() {
        w.submit(PlayerId(p as u8), CommandKind::AttackMove { units: vec![*t], target: Vec2::from_int(200, 200) });
    }
    let mut kills = 0;
    until(&mut w, 120 * S, "one falls", |w| {
        kills += w.events().iter().filter(|e| matches!(e, Event::Hit { killed: true, .. })).count();
        tanks.iter().any(|&t| w.entity(t).is_none())
    });
    assert!(tanks.iter().all(|&t| w.entity(t).is_none()), "both tanks die together");
    assert_eq!(kills, 2, "each kill is reported once");
}

/// One Warlord of the APA's against the EU.
fn warlord(forces: &[Force]) -> (World, EntityId) {
    let mut all = vec![
        Force::new(0, APA_CC, 60, 60),
        Force::new(0, APA_WARLORD, 150, 150),
        Force::new(1, EU_CC, 330, 330),
        Force::new(1, EU_DOZER, 330, 280),
    ];
    all.extend_from_slice(forces);
    let w = stage(&[Faction::Apa, Faction::Eu], all).w;
    let tank = first(&w, P0, APA_WARLORD);
    (w, tank)
}

#[test]
fn attacks_on_friendly_or_neutral_targets_and_unarmed_attackers_are_rejected() {
    let (mut w, tank) = warlord(&[Force::new(0, APA_CRANE, 130, 150)]);
    let (crane, enemy) = (first(&w, P0, APA_CRANE), first(&w, P1, EU_CC));
    let pile = w.nearest_pile(Vec2::from_int(0, 0)).unwrap();
    for (unit, target) in [(tank, crane), (tank, pile), (crane, enemy)] {
        assert_eq!(order(&mut w, P0, CommandKind::Attack { units: vec![unit], target }), vec![Reject::CannotAttack]);
    }
    assert_eq!(w.entity(tank).unwrap().order, Order::Idle);
}

/// Fog: an attack order needs a target the player sees or a building it remembers. A building
/// never seen can't be attacked; once scouted, it can be from anywhere, and the tank keeps the
/// order through the fog until it is in range.
#[test]
fn attacks_need_a_seen_or_remembered_target() {
    let (mut w, tank) = warlord(&[]);
    let enemy = first(&w, P1, EU_CC);
    let at = w.entity(enemy).unwrap().pos;
    let attack = CommandKind::Attack { units: vec![tank], target: enemy };
    assert_eq!(order(&mut w, P0, attack.clone()), vec![Reject::CannotAttack]);
    order(&mut w, P0, CommandKind::Move { units: vec![tank], target: at });
    until(&mut w, 120 * S, "scouted", |w| w.vision(P0).memory.contains_key(&enemy));
    walk(&mut w, tank, Vec2::from_int(150, 150));
    assert!(!w.vision(P0).is_visible(at), "the tank is back out of sight");
    assert_eq!(order(&mut w, P0, attack), vec![]);
    until(&mut w, 120 * S, "the shot", |w| {
        let done = hit(w, tank, enemy);
        assert!(done || w.entity(tank).unwrap().order == Order::Attack { target: enemy }, "it holds in the fog");
        done
    });
}

/// An idle armed unit engages an enemy that comes close, chases it while it lives, then
/// walks back to where it stood.
#[test]
fn idle_units_guard_their_spot() {
    let (mut w, tank) = warlord(&[]);
    let (post, dozer) = (w.entity(tank).unwrap().pos, first(&w, P1, EU_DOZER));
    w.submit(P1, CommandKind::Move { units: vec![dozer], target: post + Vec2::from_int(25, 0) });
    let mut engaged = false;
    until(&mut w, 120 * S, "gone and back", |w| {
        let e = w.entity(tank).unwrap();
        engaged |= matches!(e.order, Order::AttackMove { engaged: Some(t), .. } if t == dozer);
        w.entity(dozer).is_none() && e.order == Order::Idle
    });
    assert!(engaged, "the tank engaged the intruder");
    assert!(w.entity(tank).unwrap().pos.distance(post) <= Fx::from_int(2), "then returned to its post");
}

#[test]
fn surrender_defeats_the_player_and_the_last_one_standing_wins() {
    let mut w = eu();
    assert_eq!(w.winner(), None);
    order(&mut w, P1, CommandKind::Surrender);
    assert!(w.player(P1).defeated);
    assert!(w.entities().all(|e| e.owner != Some(P1)), "a defeated player's assets are removed");
    assert_eq!(w.winner(), Some(P0));
}

/// A player without base buildings is defeated, a constructor left or not, and the whole match
/// replays.
#[test]
fn razing_every_base_building_defeats_a_player() {
    let mut setup = skirmish([Faction::Apa, Faction::Eu], 100_000);
    setup.map = crater_ridge();
    let mut w = World::new(&setup, rules());
    let build = |w: &mut World, def, x, y| {
        let builder = first(w, P0, APA_CRANE);
        assert_eq!(
            order(w, P0, CommandKind::Build { builder, def, pos: Vec2::from_int(x, y), facing: Angle(0) }),
            vec![]
        );
        let site = first(w, P0, def);
        until(w, 120 * S, "construction", |w| w.entity(site).unwrap().is_complete());
        site
    };
    build(&mut w, APA_POWER, 130, 100);
    build(&mut w, APA_SUPPLY, 80, 130);
    let factory = build(&mut w, APA_FACTORY, 130, 150);
    let tanks: Vec<EntityId> = (0..4).map(|_| train(&mut w, factory, APA_WARLORD)).collect();
    let target = setup.map.spawns[1];
    order(&mut w, P0, CommandKind::AttackMove { units: tanks.clone(), target });
    // The dozer watches from far away.
    let dozer = first(&w, P1, EU_DOZER);
    w.submit(P1, CommandKind::Move { units: vec![dozer], target: Vec2::from_int(380, 20) });
    let mut alive = false;
    for _ in 0..600 * S {
        // Buildings that can't fight are only fired at on an order.
        let idle = tanks.iter().all(|&t| w.entity(t).is_none_or(|e| e.order == Order::Idle));
        let next = w.entities().find(|e| e.owner == Some(P1) && rules().def(e.def).is_building()).map(|e| e.id);
        if let Some(target) = next.filter(|_| idle) {
            w.submit(P0, CommandKind::Attack { units: tanks.clone(), target });
        }
        w.step();
        alive |= w.entity(dozer).is_some() && w.winner().is_none();
        if w.winner().is_some() {
            break;
        }
    }
    assert!(alive && w.player(P1).defeated && w.winner() == Some(P0));
    Stage { w, setup, rules: rules() }.replays();
}
