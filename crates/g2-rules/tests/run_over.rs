//! What Zero Hour's vehicles do that a gun alone doesn't: they run people over, the heaviest
//! flatten other vehicles, and a turret fires on the move.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::rules;
use g2_sim::mission::Force;
use g2_sim::{CommandKind, EntityId, Faction, Fx, Order, Vec2, World};

fn field(forces: &[Force]) -> World {
    let mut all = vec![Force::new(0, APA_CC, 40, 40), Force::new(1, GLA_CC, 360, 360)];
    all.extend_from_slice(forces);
    stage(&[Faction::Apa, Faction::Gla], all).w
}

fn drive(w: &mut World, u: EntityId, x: i64, y: i64) {
    let owner = w.entity(u).unwrap().owner.unwrap();
    assert_eq!(order(w, owner, CommandKind::Move { units: vec![u], target: Vec2::from_int(x, y) }), vec![]);
    until(w, 60 * S, "the drive", |w| w.entity(u).is_none_or(|e| e.order == Order::Idle));
}

/// A truck without a gun runs over the soldiers in its way, and only those: not one beside it.
#[test]
fn a_vehicle_runs_over_the_soldiers_in_its_way() {
    let mut w = field(&[
        Force::new(0, APA_TROOP_CARRIER, 180, 200),
        Force::new(1, GLA_WORKER, 200, 200),
        Force::new(1, GLA_WORKER, 210, 200),
        Force::new(1, GLA_WORKER, 205, 209),
    ]);
    let truck = first(&w, P0, APA_TROOP_CARRIER);
    let beside = all(&w, P1, GLA_WORKER)[2];
    drive(&mut w, truck, 235, 200);
    assert_eq!(all(&w, P1, GLA_WORKER), vec![beside]);
}

#[test]
fn its_own_side_and_heroes_are_safe() {
    for (owner, def) in [(0, APA_RED_GUARD), (1, GLA_AGENT)] {
        let mut w = field(&[Force::new(0, APA_TROOP_CARRIER, 180, 200), Force::new(owner, def, 200, 200)]);
        let (truck, man) = (first(&w, P0, APA_TROOP_CARRIER), first(&w, g2_sim::PlayerId(owner), def));
        drive(&mut w, truck, 235, 200);
        assert!(w.entity(man).is_some(), "{}", rules().def(def).name);
    }
}

/// One that stands doesn't: soldiers may come right up to it.
#[test]
fn a_standing_vehicle_runs_over_nobody() {
    let mut w = field(&[Force::new(0, APA_TROOP_CARRIER, 200, 200), Force::new(1, GLA_WORKER, 206, 200)]);
    run(&mut w, 5 * S);
    assert_eq!(all(&w, P1, GLA_WORKER).len(), 1);
}

/// Only the heaviest tank flattens vehicles; another is held up by them.
#[test]
fn a_heavy_tank_flattens_vehicles() {
    for (tank, left) in [(APA_HEAVY_TANK, 0), (APA_TROOP_CARRIER, 1)] {
        let mut w = field(&[Force::new(0, tank, 180, 200), Force::new(1, GLA_RADAR_VAN, 194, 200)]);
        let u = first(&w, P0, tank);
        drive(&mut w, u, 215, 200);
        assert_eq!(all(&w, P1, GLA_RADAR_VAN).len(), left, "{}", rules().def(tank).name);
    }
}

/// A tank fires at what it passes and keeps its way and pace; one without a turret (the GLA's
/// Shrapnel Tank) and a soldier don't.
#[test]
fn a_turret_fires_on_the_move() {
    for (def, fires) in [(APA_WARLORD, true), (GLA_SHRAPNEL_TANK, false), (APA_RED_GUARD, false)] {
        let mut w = field(&[Force::new(0, def, 180, 200), Force::new(1, GLA_BARRACKS, 200, 220)]);
        let (u, target) = (first(&w, P0, def), first(&w, P1, GLA_BARRACKS));
        order(&mut w, P0, CommandKind::Move { units: vec![u], target: Vec2::from_int(230, 200) });
        let (mut shots, from) = (0, w.entity(u).unwrap().pos);
        run(&mut w, 1);
        let mut last = w.entity(u).unwrap().pos;
        for _ in 0..3 * S {
            w.step();
            shots += hit(&w, u, target) as u32;
            let at = w.entity(u).unwrap().pos;
            assert!(at.x > last.x, "it never stops");
            last = at;
        }
        assert!(last.distance(from) > Fx::from_int(10));
        assert_eq!(shots > 0, fires, "{}: {shots} shots", rules().def(def).name);
    }
}

/// Two tanks against as many credits' worth of riflemen, and against rocket soldiers: how many
/// tanks and soldiers are left.
fn fight(soldier: g2_sim::DefId, count: u8, from: i64, through: bool) -> (usize, usize) {
    let mut w = field(&[Force::new(0, APA_WARLORD, from, 200).times(2), Force::new(1, soldier, 200, 200).times(count)]);
    let tanks = all(&w, P0, APA_WARLORD);
    for k in 0..12 {
        let units: Vec<_> = tanks.iter().copied().filter(|&t| w.entity(t).is_some()).collect();
        if units.is_empty() || all(&w, P1, soldier).is_empty() {
            break;
        }
        let target = Vec2::from_int(if k % 2 == 0 { 225 } else { 175 }, 200);
        let go = if through {
            CommandKind::Move { units, target }
        } else {
            CommandKind::AttackMove { units, target: Vec2::from_int(200, 200) }
        };
        order(&mut w, P0, go);
        run(&mut w, 8 * S);
    }
    (tanks.iter().filter(|&&t| w.entity(t).is_some()).count(), all(&w, P1, soldier).len())
}

/// Tanks that stand and trade shots with as many credits' worth of riflemen lose; driven through
/// them they win. Rocket soldiers stop them from the front, as in Zero Hour.
#[test]
fn tanks_beat_riflemen_by_driving_through_them() {
    let of = |soldier, count, from| [false, true].map(|through| fight(soldier, count, from, through));
    let (rifles, rockets) = (of(GLA_REBEL, 10, 160), of(GLA_RPG, 5, 150));
    println!("(tanks, soldiers) left, standing and driving: rifles {rifles:?}, rockets {rockets:?}");
    assert!(rifles[0].1 > 0, "standing: {rifles:?}");
    assert!(rifles[1].0 > 0 && rifles[1].1 == 0, "driving: {rifles:?}");
    assert_eq!(rockets[1].0, 0, "{rockets:?}");
}
