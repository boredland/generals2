//! How a person's units take care of themselves (Zero Hour's `getNextMoodTarget` and retaliation):
//! seat 0 is a person, seat 1 a script, whose units behave as the computer's do.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::rules;
use g2_sim::command::Aim;
use g2_sim::mission::Force;
use g2_sim::{CommandKind, DefId, Faction, Fx, Order, PlayerId, Vec2, World};

fn scene(forces: &[(u8, DefId, i64, i64)]) -> Stage {
    let mut all = vec![Force::new(0, EU_CC, 40, 360), Force::new(1, GLA_CC, 360, 40)];
    all.extend(forces.iter().map(|&(p, d, x, y)| Force::new(p, d, x, y)));
    stage(&[Faction::Eu, Faction::Gla], all)
}

fn pos(w: &World, p: PlayerId, d: DefId) -> Vec2 {
    w.entity(first(w, p, d)).unwrap().pos
}

fn hp(w: &World, p: PlayerId, d: DefId) -> i32 {
    all(w, p, d).first().map_or(0, |&id| w.entity(id).unwrap().hp)
}

/// Two of them and a van a few steps out of their reach: the script's goes after it, the
/// person's doesn't, neither standing about nor at the end of an attack-move.
#[test]
fn a_person_s_units_wait_for_what_comes_into_reach() {
    let away = |who: u8, moved: bool| {
        let mut w = scene(&[(who, EU_AEGIS, 200, 200), (1 - who, GLA_RADAR_VAN, 252, 200)]).w;
        let me = PlayerId(who);
        let tank = first(&w, me, EU_AEGIS);
        if moved {
            let target = Vec2::from_int(202, 200);
            assert_eq!(order(&mut w, me, CommandKind::AttackMove { units: vec![tank], target }), vec![]);
        }
        run(&mut w, 8 * S);
        (hp(&w, PlayerId(1 - who), GLA_RADAR_VAN) < 20_000, w)
    };
    for moved in [false, true] {
        let (hit, w) = away(0, moved);
        assert!(!hit && pos(&w, P0, EU_AEGIS).x < Fx::from_int(204), "it went after the van");
        assert_eq!(w.entity(first(&w, P0, EU_AEGIS)).unwrap().order, Order::Idle);
        assert!(away(1, moved).0, "the script's let it be");
    }
}

/// A barracks beside a person's tank stands until it is told, or guards the place. The script's
/// tank razes it by itself.
#[test]
fn a_person_s_units_spare_buildings_that_can_t_fight() {
    let field = |who: u8| scene(&[(who, EU_AEGIS, 200, 200), (1 - who, GLA_BARRACKS, 232, 200)]).w;
    let mut w = field(1);
    run(&mut w, 8 * S);
    assert!(hp(&w, P0, GLA_BARRACKS) < 100_000);

    let mut w = field(0);
    run(&mut w, 8 * S);
    assert_eq!(hp(&w, P1, GLA_BARRACKS), 100_000);
    let (tank, target) = (first(&w, P0, EU_AEGIS), first(&w, P1, GLA_BARRACKS));
    assert_eq!(order(&mut w, P0, CommandKind::Attack { units: vec![tank], target }), vec![]);
    run(&mut w, 5 * S);
    assert!(hp(&w, P1, GLA_BARRACKS) < 100_000);

    let mut w = field(0);
    let what = Aim::Point(Vec2::from_int(200, 200));
    assert_eq!(order(&mut w, P0, CommandKind::Guard { units: vec![tank], what }), vec![]);
    run(&mut w, 5 * S);
    assert!(hp(&w, P1, GLA_BARRACKS) < 100_000, "a guard spares nothing");
}

/// Base defences are fair game, and a house once riflemen fire from it. The GLA's Rocket Site
/// takes any building by itself (ATTACK_BUILDINGS), the EU's Rocket Turret doesn't.
#[test]
fn what_fights_back_is_fired_at() {
    for d in [APA_BUNKER, GLA_TUNNEL] {
        let mut w = scene(&[(0, EU_AEGIS, 200, 200), (1, d, 230, 200)]).w;
        let whole = hp(&w, P1, d);
        run(&mut w, 5 * S);
        assert!(hp(&w, P1, d) < whole, "{}", rules().def(d).name);
    }
    for (d, fires) in [(GLA_ROCKET_SITE, true), (EU_ROCKET_TURRET, false)] {
        let mut w = scene(&[(0, d, 200, 200), (0, EU_POWER, 100, 300), (1, GLA_BARRACKS, 230, 200)]).w;
        run(&mut w, 5 * S);
        assert_eq!(hp(&w, P1, GLA_BARRACKS) < 100_000, fires, "{}", rules().def(d).name);
    }
}

/// Told to, turrets take on a barracks in their reach, and so do the men in a bunker or a bus,
/// which drives up first.
#[test]
fn turrets_and_passengers_do_as_they_are_told() {
    let mut w = scene(&[(0, EU_CANNON_TURRET, 200, 200), (0, EU_POWER, 100, 300), (1, GLA_BARRACKS, 230, 200)]).w;
    let (gun, target) = (first(&w, P0, EU_CANNON_TURRET), first(&w, P1, GLA_BARRACKS));
    run(&mut w, 5 * S);
    assert_eq!(hp(&w, P1, GLA_BARRACKS), 100_000);
    assert_eq!(order(&mut w, P0, CommandKind::Attack { units: vec![gun], target }), vec![]);
    run(&mut w, 5 * S);
    assert!(hp(&w, P1, GLA_BARRACKS) < 100_000);

    for (hold, x) in [(APA_BUNKER, 230), (GLA_BATTLE_BUS, 255)] {
        let men = [(0, hold, 200, 200), (0, EU_RANGER, 200, 190), (1, GLA_BARRACKS, x, 200)];
        let mut s = scene(&men);
        let w = &mut s.w;
        let (container, man, target) = (first(w, P0, hold), first(w, P0, EU_RANGER), first(w, P1, GLA_BARRACKS));
        let attack = CommandKind::Attack { units: vec![container], target };
        assert_ne!(order(w, P0, attack.clone()), vec![], "nobody inside");
        assert_eq!(order(w, P0, CommandKind::Garrison { units: vec![man], container }), vec![]);
        run(w, 8 * S);
        assert_eq!((w.entity(man).unwrap().inside, hp(w, P1, GLA_BARRACKS)), (Some(container), 100_000));
        assert_eq!(order(w, P0, attack), vec![]);
        run(w, 8 * S);
        assert!(hp(w, P1, GLA_BARRACKS) < 100_000, "{}", rules().def(hold).name);
        s.replays();
    }
}

/// An enemy tank fires at a power plant from beyond the reach of the tank beside it.
fn raid(who: u8, friend: DefId, at: (i64, i64), raider: DefId, from: i64) -> Stage {
    let mut s = scene(&[(who, EU_POWER, 200, 200), (who, friend, at.0, at.1), (1 - who, raider, from, 200)]);
    let (by, target) = (first(&s.w, PlayerId(1 - who), raider), first(&s.w, PlayerId(who), EU_POWER));
    assert_eq!(order(&mut s.w, PlayerId(1 - who), CommandKind::Attack { units: vec![by], target }), vec![]);
    s
}

/// Whether `friend` went after the raider within the first ten seconds.
fn answers(who: u8, friend: DefId, at: (i64, i64), raider: DefId, from: i64) -> bool {
    let mut w = raid(who, friend, at, raider, from).w;
    let whole = hp(&w, PlayerId(who), EU_POWER);
    let mut went = false;
    for _ in 0..10 * S {
        w.step();
        went |= all(&w, PlayerId(who), friend)
            .iter()
            .any(|&u| matches!(w.entity(u).unwrap().order, Order::Avenge { target: Some(_), .. }));
    }
    assert!(hp(&w, PlayerId(who), EU_POWER) < whole, "nothing was hit");
    went
}

/// It goes after him, kills him, returns to its post and stands there again.
#[test]
fn who_stands_by_strikes_back_and_returns() {
    let mut s = raid(0, EU_AEGIS, (170, 200), GLA_SCORPION, 256);
    let (w, post) = (&mut s.w, Vec2::from_int(170, 200));
    until(w, 60 * S, "revenge", |w| all(w, P1, GLA_SCORPION).is_empty());
    let tank = first(w, P0, EU_AEGIS);
    assert!(w.entity(tank).unwrap().pos.distance(post) > Fx::from_int(5), "it never left");
    until(w, 60 * S, "the way home", |w| w.entity(tank).unwrap().order == Order::Idle);
    assert!(w.entity(tank).unwrap().pos.distance(post) < Fx::from_int(5));
    s.replays();
}

/// Those too far from the victim don't, nor does anybody for a shot from far away or from the
/// air, nor the script's, nor the kinds that never do.
#[test]
fn who_does_not_strike_back() {
    let near = (170, 200);
    assert!(answers(0, EU_AEGIS, near, GLA_SCORPION, 256));
    assert!(!answers(0, EU_AEGIS, (140, 200), GLA_SCORPION, 256), "too far from the victim");
    assert!(!answers(0, EU_AEGIS, near, GLA_ROCKET_BUGGY, 270), "hit from too far");
    assert!(!answers(0, EU_ROCKETS, near, EU_LONGBOW, 256), "hit from the air");
    assert!(!answers(1, EU_AEGIS, near, GLA_SCORPION, 256), "a script's");
    assert!(!answers(0, EU_COMMANDO, near, GLA_SCORPION, 256), "never does");
}

/// One who runs is followed only as far as 1.8 times what the tank watches.
#[test]
fn it_does_not_follow_for_ever() {
    let mut s = raid(0, EU_AEGIS, (170, 200), GLA_TECHNICAL, 256);
    let (w, post) = (&mut s.w, Vec2::from_int(170, 200));
    let (tank, raider) = (first(w, P0, EU_AEGIS), first(w, P1, GLA_TECHNICAL));
    until(w, 20 * S, "an answer", |w| matches!(w.entity(tank).unwrap().order, Order::Avenge { .. }));
    let target = Vec2::from_int(390, 200);
    order(w, P1, CommandKind::Move { units: vec![raider], target });
    let mut furthest = Fx::ZERO;
    for _ in 0..60 * S {
        w.step();
        furthest = furthest.max(w.entity(tank).unwrap().pos.distance(post));
    }
    let leash = rules().def(EU_AEGIS).watch * Fx::from_ratio(9, 5);
    assert!(furthest <= leash + Fx::from_int(2), "{furthest:?}");
    assert_eq!(w.entity(tank).unwrap().order, Order::Idle);
    assert!(w.entity(tank).unwrap().pos.distance(post) < Fx::from_int(5));
}
