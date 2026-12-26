//! A move to where a unit can't get ends as near as it can, and a unit on the edge of a cliff finds
//! its way back: neither keeps its order for good, for which the computer would take it as busy.

mod common;

use common::*;
use g2_rules::{crater_ridge, rules};
use g2_sim::mission::Force;
use g2_sim::nav::Grid;
use g2_sim::{Angle, CommandKind, DefId, Faction, Fx, Order, Vec2, World};

fn def(name: &str) -> DefId {
    rules().find(name).unwrap_or_else(|| panic!("no {name}"))
}

/// A field with rock where `rock` says so of a point.
fn field(rock: impl Fn(i64, i64) -> bool, forces: &[Force]) -> World {
    let mut map = crater_ridge();
    let (w, h) = Grid::dims(map.width, map.height);
    let centre = |i: usize| Grid::centre((i % w) as i32, (i / w) as i32);
    map.terrain = (0..w * h).map(centre).map(|c| rock(c.x.floor_int(), c.y.floor_int())).collect();
    let mut all =
        vec![Force::new(0, def("EU Command Center"), 30, 370), Force::new(1, def("GLA Command Center"), 370, 30)];
    all.extend_from_slice(forces);
    stage_on(map, &[Faction::Eu, Faction::Gla], &[], all).w
}

fn idle(w: &World, unit: g2_sim::EntityId) -> bool {
    w.entity(unit).unwrap().order == Order::Idle
}

/// The spot it was sent to is built on while it is under way.
#[test]
fn a_move_ends_at_what_was_built_on_its_goal() {
    let (tank, dozer) = (def("EU Aegis Tank"), def("EU Bulldozer"));
    let goal = Vec2::from_int(280, 200);
    for attack in [false, true] {
        let mut w = field(|_, _| false, &[Force::new(0, tank, 120, 200), Force::new(0, dozer, 280, 225)]);
        let (tank, dozer) = (first(&w, P0, tank), first(&w, P0, dozer));
        let units = vec![tank];
        let go = if attack {
            CommandKind::AttackMove { units, target: goal }
        } else {
            CommandKind::Move { units, target: goal }
        };
        assert_eq!(order(&mut w, P0, go), vec![]);
        let plant = CommandKind::Build { builder: dozer, def: g2_rules::ids::EU_POWER, pos: goal, facing: Angle(0) };
        assert_eq!(order(&mut w, P0, plant), vec![]);
        until(&mut w, 60 * S, "done", |w| idle(w, tank));
        let far = w.entity(tank).unwrap().pos.distance(goal);
        assert!(far < Fx::from_int(30), "as near as it gets: {far:?}");
    }
}

/// A free cell in the middle of the rock, nearer to it than open ground, leads nowhere.
#[test]
fn one_on_a_cliff_finds_its_way_down() {
    let rock = |x: i64, y: i64| (140..180).contains(&x) && (180..220).contains(&y) && (x / 2, y / 2) != (84, 100);
    let tank = def("EU Aegis Tank");
    let mut w = field(rock, &[Force::new(0, tank, 170, 200)]);
    let tank = first(&w, P0, tank);
    walk(&mut w, tank, Vec2::from_int(250, 200));
}

/// Two on either side of a plateau nobody can get onto, which the middle between them lies on.
#[test]
fn a_group_round_a_plateau_goes_where_it_is_sent() {
    let rock = |x: i64, y: i64| {
        let far = (x - 200).abs().max((y - 200).abs());
        (24..32).contains(&far)
    };
    let tank = def("EU Aegis Tank");
    let mut w = field(rock, &[Force::new(0, tank, 150, 200), Force::new(0, tank, 250, 200)]);
    let tanks = all(&w, P0, tank);
    let target = Vec2::from_int(200, 280);
    assert_eq!(order(&mut w, P0, CommandKind::Move { units: tanks.clone(), target }), vec![]);
    until(&mut w, 60 * S, "done", |w| tanks.iter().all(|&t| idle(w, t)));
    for t in tanks {
        let far = w.entity(t).unwrap().pos.distance(target);
        assert!(far < Fx::from_int(15), "{far:?}");
    }
}
