//! A train goes round its line for good and through whatever is on it (`g2_sim::train`).

mod common;

use common::*;
use g2_rules::{crater_ridge, rules};
use g2_sim::mission::Force;
use g2_sim::train::{Point, TrainDef};
use g2_sim::world::Event;
use g2_sim::{CommandKind, DefId, Faction, Fx, MapDef, Vec2, World};

fn def(name: &str) -> DefId {
    rules().find(name).unwrap_or_else(|| panic!("no {name}"))
}

/// Crater Ridge with an engine and three wagons on a square of track, 100 a side from (100, 100),
/// whose east side is a tunnel.
fn ringed() -> MapDef {
    let corners = [(100, 100), (200, 100), (200, 200), (100, 200), (100, 100)];
    let line = corners.iter().enumerate().map(|(k, &(x, y))| Point {
        at: Vec2::from_int(x, y),
        along: Fx::from_int(100 * k as i64),
        under: k == 1,
    });
    let mut map = crater_ridge();
    map.trains = vec![TrainDef { line: line.collect(), cars: vec![Fx::from_int(5); 4] }];
    map
}

fn staged(forces: &[(u8, &str, i64, i64)]) -> Stage {
    let mut all =
        vec![Force::new(0, def("EU Command Center"), 30, 370), Force::new(1, def("GLA Command Center"), 370, 30)];
    all.extend(forces.iter().map(|&(side, name, x, y)| Force::new(side, def(name), x, y)));
    stage_on(ringed(), &[Faction::Eu, Faction::Gla], &[], all)
}

fn has(w: &World, name: &str) -> bool {
    w.entities().any(|e| e.def == def(name))
}

/// At full speed it does Zero Hour's 150 units a second, round and round, and a replay runs it the
/// same way.
#[test]
fn it_goes_round_and_replays() {
    let mut s = staged(&[(0, "EU Aegis Tank", 150, 100)]);
    run(&mut s.w, 10 * S);
    let was = s.w.trains()[0];
    run(&mut s.w, 4 * S);
    let now = s.w.trains()[0];
    let gone = (now.along - was.along).to_f32().rem_euclid(400.0);
    assert!((gone - 100.0).abs() < 0.5, "{gone} in four seconds");
    run(&mut s.w, 60 * S);
    s.replays();
}

/// Tanks and men of either side die under it, once each and lost to nobody's credit; so does a
/// power plant on the line. A supply center and what stands beside the track do not.
#[test]
fn what_is_on_the_line_is_destroyed() {
    let mut s = staged(&[
        (0, "EU Aegis Tank", 150, 100),
        (1, "GLA Rebel", 170, 100),
        (0, "EU Power Plant", 150, 200),
        (0, "EU Supply Center", 100, 150),
        (0, "EU Bulldozer", 130, 110),
    ]);
    let mut hit = Vec::new();
    for _ in 0..30 * S {
        s.w.step();
        hit.extend(s.w.events().iter().filter_map(|e| match *e {
            Event::HitByTrain { def, .. } => Some(rules().def(def).name),
            _ => None,
        }));
    }
    hit.sort_unstable();
    assert_eq!(hit, ["EU Aegis Tank", "EU Power Plant", "GLA Rebel"]);
    assert!(has(&s.w, "EU Supply Center") && has(&s.w, "EU Bulldozer") && !has(&s.w, "EU Power Plant"));
    let (me, foe) = (s.w.stats(P0), s.w.stats(P1));
    assert_eq!((me.units_lost, me.buildings_lost, me.kills), (1, 1, 0));
    assert_eq!((foe.units_lost, foe.kills), (1, 0));
}

/// Over a tunnel nothing happens.
#[test]
fn a_tunnel_is_safe_to_stand_on() {
    let mut s = staged(&[(0, "EU Aegis Tank", 200, 150), (0, "EU Recon Trooper", 200, 130)]);
    run(&mut s.w, 40 * S);
    assert!(has(&s.w, "EU Aegis Tank") && has(&s.w, "EU Recon Trooper"));
}

/// A tank that drives at the wagons is held off while they pass, then crosses; the engine would
/// have killed it.
#[test]
fn wagons_push_vehicles_aside() {
    let mut s = staged(&[(0, "EU Aegis Tank", 150, 108)]);
    let tank = first(&s.w, P0, def("EU Aegis Tank"));
    let front = |w: &World| w.trains()[0].along.floor_int();
    // Its engine is past the tank, the wagons are next to it.
    until(&mut s.w, 60 * S, "the engine passes", |w| (62..66).contains(&front(w)));
    order(&mut s.w, P0, CommandKind::Move { units: vec![tank], target: Vec2::from_int(150, 85) });
    let y = |w: &World| w.entity(tank).expect("the tank lives").pos.y;
    until(&mut s.w, 5 * S, "the wagons pass", |w| {
        assert!(y(w) > Fx::from_int(102), "it is among them at {:?}", y(w));
        front(w) >= 90
    });
    until(&mut s.w, 10 * S, "it crosses", |w| y(w) < Fx::from_int(90));
}
