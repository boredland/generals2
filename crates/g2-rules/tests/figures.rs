//! Zero Hour's plain figures and flags at work: who sees how far, who fires unasked, what bad
//! damage does to a unit's speed, what a building does for the men who fire from it, how veterans
//! mend, and what a building site is worth.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::{crater_ridge, rules};
use g2_sim::entity::DeployState;
use g2_sim::map::House;
use g2_sim::mission::Force;
use g2_sim::world::Event;
use g2_sim::{Angle, CommandKind, DefId, EntityId, Faction, Fx, Order, Vec2, World};

/// A second's way of `id`, in the original's units.
fn pace(w: &World, id: EntityId) -> i64 {
    ((w.speed_of(w.entity(id).unwrap()).0 * 4 * S as i64) + (1 << 15)) >> 16
}

/// A duel on open ground: P0's `ours` at (200, 200), P1's `theirs` `gap` to the east of it.
fn duel(ours: (Faction, DefId), theirs: (Faction, DefId), gap: i64) -> (World, EntityId, EntityId) {
    let forces = vec![Force::new(0, ours.1, 200, 200), Force::new(1, theirs.1, 200 + gap, 200)];
    let w = stage(&[ours.0, theirs.0], forces).w;
    let (a, b) = (first(&w, P0, ours.1), first(&w, P1, theirs.1));
    (w, a, b)
}

/// Sight is counted from the middle and has nothing to do with a unit's reach: the howitzer
/// shoots further than it sees.
#[test]
fn everyone_sees_as_far_as_in_zero_hour() {
    let sees = |def: DefId| (rules().def(def).sight.0 * 4) >> 16;
    for (def, far) in [(EU_HOWITZER, 200), (EU_RANGER, 400), (GLA_RADAR_VAN, 500), (EU_CC, 300), (GLA_ROCKET_SITE, 400)]
    {
        assert_eq!(sees(def), far, "{}", rules().def(def).name);
    }
    assert!(rules().def(EU_HOWITZER).weapon().unwrap().range > rules().def(EU_HOWITZER).sight);
    let (mut w, _, _) = duel((Faction::Eu, EU_HOWITZER), (Faction::Gla, GLA_WORKER), 100);
    w.step();
    // 50 far, less than a fog cell's diagonal either way.
    assert!(w.vision(P0).is_visible(Vec2::from_int(242, 200)));
    assert!(!w.vision(P0).is_visible(Vec2::from_int(260, 200)));
}

/// Artillery holds its fire until it is told, set up or not; a tank doesn't.
#[test]
fn artillery_waits_for_orders() {
    // The howitzer sees less far than it shoots: a radar van looks for it.
    for (side, gun, fires) in
        [(Faction::Eu, EU_HOWITZER, false), (Faction::Apa, APA_SUNSTORM, false), (Faction::Eu, EU_AEGIS, true)]
    {
        let gap = if gun == EU_AEGIS { 30 } else { 55 };
        let forces = vec![
            Force::new(0, gun, 200, 200),
            Force::new(0, GLA_RADAR_VAN, 200, 170),
            Force::new(1, GLA_WORKER, 200 + gap, 200),
        ];
        let mut w = stage(&[side, Faction::Gla], forces).w;
        let (gun, man) = (first(&w, P0, gun), first(&w, P1, GLA_WORKER));
        let mut seen = false;
        let mut fired = false;
        for _ in 0..20 * S {
            w.step();
            let Some(m) = w.entity(man) else {
                fired = true;
                break;
            };
            seen |= w.sees(P0, m);
            fired |=
                w.entity(gun).unwrap().order != Order::Idle || w.entity(gun).unwrap().deploy != DeployState::Packed;
        }
        assert!(seen, "it is in sight");
        assert_eq!(fired, fires);
        if !fires {
            let at = w.entity(gun).unwrap().pos;
            assert_eq!(order(&mut w, P0, CommandKind::AttackMove { units: vec![gun], target: at }), vec![]);
            until(&mut w, 40 * S, "told to, it kills him", |w| w.entity(man).is_none());
        }
    }
}

/// Who is hidden doesn't give himself away; a Gun Truck's man doesn't mind.
#[test]
fn the_hidden_hold_their_fire() {
    let (mut w, agent, man) = duel((Faction::Gla, GLA_AGENT), (Faction::Eu, EU_ROCKETS), 40);
    run(&mut w, 10 * S);
    assert_eq!(w.entity(agent).unwrap().order, Order::Idle);
    assert!(w.hidden(w.entity(agent).unwrap()));
    assert_eq!(order(&mut w, P0, CommandKind::Attack { units: vec![agent], target: man }), vec![]);
    until(&mut w, 10 * S, "a shot", |w| hit(w, agent, man));
}

/// At 35% of its hit points and below a unit is slowed down, and only then.
#[test]
fn the_badly_damaged_are_slow() {
    let (mut w, target, gun) = duel((Faction::Gla, GLA_RPG), (Faction::Eu, EU_RANGER), 30);
    assert_eq!(order(&mut w, P1, CommandKind::Attack { units: vec![gun], target }), vec![]);
    let (mut whole, mut slow) = (false, false);
    for _ in 0..30 * S {
        let Some(e) = w.entity(target).filter(|e| e.hp > 0) else { break };
        let bad = e.hp as i64 * 100 <= w.max_hp(e) as i64 * 35;
        assert_eq!(pace(&w, target), if bad { 10 } else { 20 });
        (whole, slow) = (whole || !bad, slow || bad);
        w.step();
    }
    assert!(whole && slow);
}

/// A house gives whoever fires from it a third more range and a quarter more damage; a vehicle
/// gives its passengers neither.
#[test]
fn men_in_a_house_shoot_further_and_harder() {
    let mut map = crater_ridge();
    let (radius, body) = (Fx::from_int(3), [Fx::from_int(2); 2]);
    map.civilians = vec![House { at: Vec2::from_int(200, 200), radius, body, facing: Angle(0) }];
    let forces = vec![
        Force::new(0, GLA_REBEL, 195, 195).times(2),
        Force::new(0, GLA_BATTLE_BUS, 180, 180),
        Force::new(1, EU_DOZER, 320, 320),
    ];
    let mut w = stage_on(map, &[Faction::Gla, Faction::Eu], &[], forces).w;
    let men = all(&w, P0, GLA_REBEL);
    let plain = rules().def(GLA_REBEL).weapon().unwrap();
    for (man, into, range, damage) in
        [(men[0], first(&w, None, TOWN_HOUSE), 133, 125), (men[1], first(&w, P0, GLA_BATTLE_BUS), 100, 100)]
    {
        assert_eq!(order(&mut w, P0, CommandKind::Garrison { units: vec![man], container: into }), vec![]);
        until(&mut w, 60 * S, "getting in", |w| w.entity(man).unwrap().inside.is_some());
        let has = w.weapon_of(w.entity(man).unwrap()).unwrap();
        assert_eq!(has.range.0, plain.range.0 * range / 100);
        assert_eq!(has.damage, plain.damage * damage / 100);
    }
}

/// A building starts at one hit point and gains the rest evenly; knocking one down unfinished
/// teaches nobody anything.
#[test]
fn a_building_site_starts_weak() {
    let forces =
        vec![Force::new(0, EU_DOZER, 200, 200), Force::new(0, EU_CC, 60, 60), Force::new(1, EU_AEGIS, 200, 240)];
    let mut w = stage(&[Faction::Eu, Faction::Eu], forces).w;
    let (builder, tank) = (first(&w, P0, EU_DOZER), first(&w, P1, EU_AEGIS));
    assert_eq!(order(&mut w, P1, CommandKind::Move { units: vec![tank], target: Vec2::from_int(200, 320) }), vec![]);
    let build = CommandKind::Build { builder, def: EU_POWER, pos: Vec2::from_int(200, 180), facing: Angle(0) };
    assert_eq!(order(&mut w, P0, build), vec![]);
    let site = first(&w, P0, EU_POWER);
    let whole = w.max_hp(w.entity(site).unwrap());
    assert!(w.entity(site).unwrap().hp <= whole / 20, "it starts with next to nothing");
    let total = rules().def(EU_POWER).build_ticks;
    until(&mut w, 120 * S, "half of it", |w| w.entity(site).unwrap().construction.is_none_or(|c| c >= total / 2));
    let half = w.entity(site).unwrap().hp;
    assert!((half * 100 / whole - 50).abs() <= 3, "{half} of {whole}");
    assert_eq!(order(&mut w, P0, CommandKind::Move { units: vec![builder], target: Vec2::from_int(200, 150) }), vec![]);
    assert_eq!(order(&mut w, P1, CommandKind::Move { units: vec![tank], target: Vec2::from_int(200, 215) }), vec![]);
    until(&mut w, 60 * S, "in sight", |w| w.sees(P1, w.entity(site).unwrap()));
    assert_eq!(order(&mut w, P1, CommandKind::Attack { units: vec![tank], target: site }), vec![]);
    until(&mut w, 60 * S, "its end", |w| w.entity(site).is_none());
    assert_eq!(w.entity(tank).unwrap().experience, 0);
    // Left alone it is whole when it is finished.
    let build = CommandKind::Build { builder, def: EU_POWER, pos: Vec2::from_int(200, 120), facing: Angle(0) };
    assert_eq!(order(&mut w, P0, build), vec![]);
    let site = first(&w, P0, EU_POWER);
    until(&mut w, 120 * S, "a finished one", |w| w.entity(site).unwrap().is_complete());
    assert_eq!(w.entity(site).unwrap().hp, whole);
}

/// From the second rank on a unit mends itself, 10 hit points a second, five seconds after it
/// was last hit.
#[test]
fn the_elite_mend_themselves_in_peace() {
    // One after the other, or it doesn't live to see it.
    let mut forces = vec![Force::new(0, APA_GATLING, 40, 200), Force::new(1, GLA_CC, 340, 340)];
    forces.extend((0..26).map(|i| Force::new(1, GLA_REBEL, 80 + i * 12, 200)));
    let mut w = stage(&[Faction::Apa, Faction::Gla], forces).w;
    let tank = first(&w, P0, APA_GATLING);
    let to = Vec2::from_int(380, 200);
    assert_eq!(order(&mut w, P0, CommandKind::AttackMove { units: vec![tank], target: to }), vec![]);
    let gains = rules().def(APA_GATLING).veterancy.unwrap().gains;
    assert_eq!(gains.heal, 1_000);
    let mut healed = [0u32; 4];
    for _ in 0..240 * S {
        let before = w.entity(tank).map(|e| (e.hp, w.rank(e), e.last_hit));
        w.step();
        let (Some((hp, rank, last)), Some(e)) = (before, w.entity(tank)) else { break };
        let struck = w.events().iter().any(|e| matches!(*e, Event::Hit { target, .. } if target == tank));
        if e.hp > hp && w.rank(e) == rank && !struck {
            assert!(rank >= 2 && last.is_none_or(|h| w.tick() >= h + 5 * S), "rank {rank}");
            assert!(e.hp - hp == gains.heal || e.hp == w.max_hp(e));
            healed[rank as usize] += 1;
        }
    }
    assert!(healed[2] + healed[3] > 0, "it never mended: {healed:?}");
}
