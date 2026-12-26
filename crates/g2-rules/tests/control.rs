//! Standing orders and orders in line: hold position, guard, and `CommandKind::Queue`.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_sim::command::{Aim, Reject};
use g2_sim::mission::Force;
use g2_sim::{Angle, CommandKind, EntityId, Faction, Fx, Order, Vec2, World};

fn at(x: i64, y: i64) -> Vec2 {
    Vec2::from_int(x, y)
}

fn queue(kind: CommandKind) -> CommandKind {
    CommandKind::Queue(Box::new(kind))
}

fn go(units: &[EntityId], x: i64, y: i64) -> CommandKind {
    CommandKind::Move { units: units.to_vec(), target: at(x, y) }
}

/// Two bases out of each other's sight and `forces` between them.
fn field(forces: &[Force]) -> Stage {
    let mut all = vec![Force::new(0, EU_CC, 60, 60), Force::new(1, GLA_CC, 340, 340)];
    all.extend_from_slice(forces);
    stage(&[Faction::Eu, Faction::Gla], all)
}

fn near(w: &World, u: EntityId, x: i64, y: i64, by: i64) -> bool {
    w.entity(u).is_some_and(|e| e.pos.distance(at(x, y)) <= Fx::from_int(by))
}

/// Steps until `u` is idle with nothing waiting, checking that it passes each of `spots` in order.
fn passes(w: &mut World, u: EntityId, spots: &[(i64, i64)]) {
    let mut next = 0;
    until(w, 200 * S, "the round", |w| {
        if next < spots.len() && near(w, u, spots[next].0, spots[next].1, 4) {
            next += 1;
        }
        let e = w.entity(u).unwrap();
        e.order == Order::Idle && e.steps.is_empty()
    });
    assert_eq!(next, spots.len(), "every spot, in order");
}

#[test]
fn queued_moves_are_walked_one_after_the_other_and_replay() {
    let mut s = field(&[Force::new(0, EU_AEGIS, 100, 200)]);
    let tank = first(&s.w, P0, EU_AEGIS);
    let w = &mut s.w;
    assert_eq!(order(w, P0, queue(go(&[tank], 150, 200))), vec![], "nothing to wait for: it sets off");
    assert!(matches!(w.entity(tank).unwrap().order, Order::Move { .. }));
    order(w, P0, queue(go(&[tank], 150, 240)));
    order(w, P0, queue(go(&[tank], 100, 240)));
    assert_eq!(w.entity(tank).unwrap().steps.len(), 2);
    passes(w, tank, &[(150, 200), (150, 240), (100, 240)]);
    s.replays();
}

/// An order given without the queue takes the place of all that waited; one refused leaves them.
#[test]
fn a_plain_order_drops_the_line_and_a_refused_one_does_not() {
    let mut w = field(&[Force::new(0, EU_AEGIS, 100, 200), Force::new(0, EU_DOZER, 100, 100)]).w;
    let (tank, dozer) = (first(&w, P0, EU_AEGIS), first(&w, P0, EU_DOZER));
    order(&mut w, P0, go(&[tank], 150, 200));
    order(&mut w, P0, queue(go(&[tank], 150, 240)));
    let refused = CommandKind::Attack { units: vec![tank], target: dozer };
    assert_eq!(order(&mut w, P0, refused.clone()), vec![Reject::CannotAttack]);
    assert_eq!(order(&mut w, P0, queue(refused)), vec![Reject::CannotAttack]);
    assert_eq!(w.entity(tank).unwrap().steps.len(), 1);
    order(&mut w, P0, CommandKind::Stop { units: vec![tank] });
    let e = w.entity(tank).unwrap();
    assert!(e.order == Order::Idle && e.steps.is_empty());
    let never = CommandKind::Train { producer: first(&w, P0, EU_CC), def: EU_DOZER };
    assert_eq!(order(&mut w, P0, queue(never)), vec![Reject::InvalidTarget], "only what units do waits");
}

/// Buildings placed in a row are paid for and laid out at once, and built in that order.
#[test]
fn a_constructor_builds_what_is_queued_one_after_the_other() {
    let mut w = field(&[Force::new(0, EU_DOZER, 120, 90)]).w;
    let dozer = first(&w, P0, EU_DOZER);
    let build = |x, y| CommandKind::Build { builder: dozer, def: EU_POWER, pos: at(x, y), facing: Angle(0) };
    assert_eq!(order(&mut w, P0, build(130, 110)), vec![]);
    assert_eq!(order(&mut w, P0, queue(build(160, 110))), vec![]);
    assert_eq!(order(&mut w, P0, queue(go(&[dozer], 120, 150))), vec![]);
    let sites = all(&w, P0, EU_POWER);
    assert_eq!(sites.len(), 2);
    until(&mut w, 200 * S, "the first", |w| w.entity(sites[0]).unwrap().is_complete());
    assert!(!w.entity(sites[1]).unwrap().is_complete());
    until(&mut w, 200 * S, "the second", |w| w.entity(sites[1]).unwrap().is_complete());
    until(&mut w, 60 * S, "and off", |w| near(w, dozer, 120, 150, 4));
}

/// A collector has no end of work: the next order starts at once, and gathering can wait its turn.
#[test]
fn gathering_does_not_hold_up_the_line_and_can_end_it() {
    let mut w = field(&[Force::new(0, EU_SUPPLY, 110, 60), Force::new(0, EU_HARVESTER, 120, 90)]).w;
    let truck = first(&w, P0, EU_HARVESTER);
    let pile = w.nearest_pile(at(110, 60)).unwrap();
    order(&mut w, P0, CommandKind::Gather { units: vec![truck], pile });
    order(&mut w, P0, queue(go(&[truck], 150, 150)));
    assert!(matches!(w.entity(truck).unwrap().order, Order::Move { .. }));
    order(&mut w, P0, queue(CommandKind::Gather { units: vec![truck], pile }));
    let before = w.player(P0).credits;
    until(&mut w, 200 * S, "a load home", |w| w.player(P0).credits > before);
}

/// On hold a tank stays where it is: it leaves alone what an idle one would drive up to, and
/// fires at what comes within reach.
#[test]
fn a_tank_on_hold_fires_but_never_moves() {
    let mut s = field(&[Force::new(0, EU_AEGIS, 150, 150), Force::new(1, EU_DOZER, 150, 260)]);
    let w = &mut s.w;
    let (tank, dozer) = (first(w, P0, EU_AEGIS), first(w, P1, EU_DOZER));
    assert_eq!(order(w, P0, CommandKind::Hold { units: vec![tank] }), vec![]);
    let post = w.entity(tank).unwrap().pos;
    let range = w.rules.def(EU_AEGIS).weapon().unwrap().range.floor_int();
    walk(w, dozer, at(150, 150 + range + 10));
    run(w, 5 * S);
    assert!(w.entity(dozer).is_some_and(|e| e.hp == w.max_hp(e)), "out of reach: left alone");
    order(w, P1, go(&[dozer], 150, 150 + range - 10));
    until(w, 30 * S, "the kill", |w| w.entity(dozer).is_none());
    run(w, 2);
    let e = w.entity(tank).unwrap();
    assert_eq!((e.pos, e.order), (post, Order::Hold { engaged: None }));
    s.replays();
}

/// A tank guarding a spot drives out to who comes near it, further than an idle one would, and
/// comes back; it lets go of one who leads it away.
#[test]
fn a_guard_drives_off_who_comes_near_and_returns() {
    let mut s = field(&[
        Force::new(0, EU_AEGIS, 100, 150),
        Force::new(0, EU_RANGER, 185, 215),
        Force::new(1, EU_DOZER, 150, 290),
    ]);
    let w = &mut s.w;
    // The tank doesn't see that far itself: a scout, told to hold, does.
    let scout = first(w, P0, EU_RANGER);
    order(w, P0, CommandKind::Hold { units: vec![scout] });
    let (tank, dozer) = (first(w, P0, EU_AEGIS), first(w, P1, EU_DOZER));
    let guard = CommandKind::Guard { units: vec![tank], what: Aim::Point(at(150, 150)) };
    assert_eq!(order(w, P0, guard), vec![]);
    until(w, 60 * S, "at its post", |w| near(w, tank, 150, 150, 3));
    let range = w.rules.def(EU_AEGIS).weapon().unwrap().range.floor_int();
    walk(w, dozer, at(150, 150 + range + 28));
    let mut out = false;
    until(w, 60 * S, "the kill", |w| {
        out |= !near(w, tank, 150, 150, 5);
        w.entity(dozer).is_none()
    });
    assert!(out, "it went for it");
    until(w, 60 * S, "back", |w| near(w, tank, 150, 150, 3));
    assert!(matches!(w.entity(tank).unwrap().order, Order::Guard { engaged: None, .. }), "and stays on guard");
    s.replays();
}

/// Guards go with a unit, fight for it, and hold the place where they lose it; a building can be
/// guarded too, an enemy or the guard itself can't.
#[test]
fn guards_go_with_their_ward() {
    let mut w = field(&[Force::new(0, EU_DOZER, 150, 100), Force::new(0, EU_AEGIS, 110, 100).times(3)]).w;
    let (dozer, tanks, enemy) = (first(&w, P0, EU_DOZER), all(&w, P0, EU_AEGIS), first(&w, P1, GLA_CC));
    let guard = |t| CommandKind::Guard { units: tanks.clone(), what: Aim::Unit(t) };
    assert_eq!(order(&mut w, P0, guard(enemy)), vec![Reject::InvalidTarget]);
    let itself = CommandKind::Guard { units: vec![dozer], what: Aim::Unit(dozer) };
    assert_eq!(order(&mut w, P0, itself), vec![Reject::InvalidTarget]);
    assert_eq!(order(&mut w, P0, guard(dozer)), vec![]);
    walk(&mut w, dozer, at(150, 220));
    run(&mut w, 10 * S);
    for &t in &tanks {
        assert!(near(&w, t, 150, 220, 45), "{:?}", w.entity(t).unwrap().pos);
    }
    let stood: Vec<_> = tanks.iter().map(|&t| w.entity(t).unwrap().pos).collect();
    run(&mut w, 5 * S);
    for (&t, &p) in tanks.iter().zip(&stood) {
        assert!(w.entity(t).unwrap().pos.distance(p) <= Fx::from_int(2), "they settle round it");
    }
    let cc = first(&w, P0, EU_CC);
    assert_eq!(order(&mut w, P0, guard(cc)), vec![]);
    until(&mut w, 120 * S, "home", |w| tanks.iter().all(|&t| near(w, t, 60, 60, 70)));
}

/// What waits can end in a guard or a hold, and an order behind one of those starts at once.
#[test]
fn a_line_can_end_in_a_guard() {
    let mut w = field(&[Force::new(0, EU_AEGIS, 100, 150)]).w;
    let tank = first(&w, P0, EU_AEGIS);
    order(&mut w, P0, go(&[tank], 130, 150));
    order(&mut w, P0, queue(CommandKind::Guard { units: vec![tank], what: Aim::Point(at(150, 180)) }));
    order(&mut w, P0, queue(CommandKind::Hold { units: vec![tank] }));
    assert_eq!(w.entity(tank).unwrap().steps, vec![Order::Hold { engaged: None }], "the guard would never end");
    until(&mut w, 60 * S, "holding", |w| w.entity(tank).unwrap().order == Order::Hold { engaged: None });
    order(&mut w, P0, queue(go(&[tank], 100, 150)));
    assert!(matches!(w.entity(tank).unwrap().order, Order::Move { .. }));
}

/// Planes can neither stand still nor stay near: Hold stops them, Guard is refused.
#[test]
fn planes_neither_hold_nor_guard() {
    let mut w = field(&[Force::new(0, EU_AIRFIELD, 110, 140), Force::new(0, EU_FIGHTER, 110, 140)]).w;
    let plane = first(&w, P0, EU_FIGHTER);
    let guard = CommandKind::Guard { units: vec![plane], what: Aim::Point(at(150, 150)) };
    assert_eq!(order(&mut w, P0, guard), vec![Reject::CannotAttack]);
    assert_eq!(order(&mut w, P0, CommandKind::Hold { units: vec![plane] }), vec![]);
    assert_eq!(w.entity(plane).unwrap().order, Order::Idle);
}

/// A plane attacks what is queued one after the other, fetching a new load in between.
#[test]
fn a_plane_works_through_its_targets() {
    let mut w = field(&[
        Force::new(0, EU_AIRFIELD, 110, 140),
        Force::new(0, EU_FIGHTER, 110, 140),
        Force::new(0, EU_APC, 210, 185),
        Force::new(1, GLA_RADAR_VAN, 200, 230),
        Force::new(1, GLA_STASH, 230, 200),
    ])
    .w;
    let plane = first(&w, P0, EU_FIGHTER);
    let targets = [first(&w, P1, GLA_RADAR_VAN), first(&w, P1, GLA_STASH)];
    run(&mut w, S);
    let attack = |target| CommandKind::Attack { units: vec![plane], target };
    assert_eq!(order(&mut w, P0, attack(targets[0])), vec![]);
    assert_eq!(order(&mut w, P0, queue(attack(targets[1]))), vec![]);
    until(&mut w, 200 * S, "a hit on the second", |w| hit(w, plane, targets[1]));
}
