//! A vehicle drives round those that stand in its way, as in Zero Hour: it never shoves them along.

mod common;

use common::*;
use g2_rules::rules;
use g2_sim::mission::Force;
use g2_sim::{CommandKind, DefId, EntityId, Faction, Fx, Order, Vec2, World};

fn def(name: &str) -> DefId {
    rules().find(name).unwrap_or_else(|| panic!("no {name}"))
}

/// How deep the hulls of `a` and `b` are in each other, in world units; below zero they are apart.
fn deep(w: &World, a: EntityId, b: EntityId) -> f32 {
    let hull = |id| {
        let e = w.entity(id).unwrap();
        let d = w.rules.def(e.def);
        // The same boxes as the sim's: a building without one is nine tenths of its circle.
        let square = d.radius * Fx::from_ratio(9, 10);
        let man = Fx::from_ratio(3, 5);
        let (n, half) = (e.hull.ahead(), d.body.unwrap_or(if d.is_unit() { [man; 2] } else { [square; 2] }));
        let n = [n.x.to_f32(), n.y.to_f32()];
        ([e.pos.x.to_f32(), e.pos.y.to_f32()], [[n[1], -n[0]], n], half.map(|h| h.to_f32()))
    };
    let dot = |a: [f32; 2], b: [f32; 2]| a[0] * b[0] + a[1] * b[1];
    let ((p, ax, ha), (q, bx, hb)) = (hull(a), hull(b));
    let to = [q[0] - p[0], q[1] - p[1]];
    let reach = |x: [[f32; 2]; 2], h: [f32; 2], n| h[0] * dot(x[0], n).abs() + h[1] * dot(x[1], n).abs();
    let axes = [ax[0], ax[1], bx[0], bx[1]];
    axes.into_iter().map(|n| reach(ax, ha, n) + reach(bx, hb, n) - dot(to, n).abs()).fold(f32::MAX, f32::min)
}

fn field(forces: &[Force]) -> World {
    let mut all =
        vec![Force::new(0, def("EU Command Center"), 30, 370), Force::new(1, def("GLA Command Center"), 370, 30)];
    all.extend_from_slice(forces);
    stage(&[Faction::Eu, Faction::Gla], all).w
}

/// Sends `name` from (150, 200) to (230, 200) with `parked` in between: the ticks it takes (0: it
/// doesn't get there), the furthest one of them is moved and the deepest it gets into one.
fn past(name: &str, parked: &[(&str, i64, i64)]) -> (u32, f32, f32) {
    let mut forces = vec![Force::new(0, def(name), 150, 200)];
    forces.extend(parked.iter().map(|&(n, x, y)| Force::new(0, def(n), x, y)));
    let mut w = field(&forces);
    run(&mut w, 2 * S);
    let near = |w: &World, n: &str, x, y| {
        let at = |id: &EntityId| w.entity(*id).unwrap().pos.distance(Vec2::from_int(x, y));
        all(w, P0, def(n)).into_iter().min_by_key(at).unwrap()
    };
    let u = near(&w, name, 150, 200);
    let others: Vec<(EntityId, Vec2)> =
        parked.iter().map(|&(n, x, y)| near(&w, n, x, y)).map(|id| (id, w.entity(id).unwrap().pos)).collect();
    order(&mut w, P0, CommandKind::Move { units: vec![u], target: Vec2::from_int(230, 200) });
    let (mut moved, mut worst) = (0.0_f32, f32::MIN);
    for tick in 1..40 * S {
        w.step();
        for &(id, at) in &others {
            moved = moved.max(w.entity(id).unwrap().pos.distance(at).to_f32());
            worst = worst.max(deep(&w, u, id));
        }
        if w.entity(u).unwrap().order == Order::Idle && w.entity(u).unwrap().pos.x > Fx::from_int(224) {
            return (tick, moved, worst);
        }
    }
    (0, moved, worst)
}

#[test]
fn it_drives_round_them() {
    let (tank, car) = ("EU Aegis Tank", "EU Fox LRV");
    type Scene<'a> = (&'a str, &'a [(&'a str, i64, i64)]);
    let scenes: [Scene; 7] = [
        ("one", &[(tank, 190, 200)]),
        ("one off the line", &[(tank, 190, 203)]),
        ("the two of the report", &[(car, 186, 196), (tank, 193, 200)]),
        ("a row across", &[(tank, 190, 184), (tank, 190, 192), (tank, 190, 200), (tank, 190, 208), (tank, 190, 216)]),
        ("a row along", &[(tank, 180, 200), (tank, 190, 200), (tank, 200, 200)]),
        ("a block", &[(tank, 185, 196), (tank, 185, 204), (tank, 195, 196), (tank, 195, 204)]),
        ("staggered", &[(tank, 175, 198), (car, 190, 203), (tank, 205, 198)]),
    ];
    let mut bad = Vec::new();
    for name in ["EU Bulldozer", "EU Aegis Tank", "EU Fox LRV"] {
        for (what, parked) in scenes {
            let alone = past(name, &[]).0;
            let (took, moved, worst) = past(name, parked);
            println!("{name} past {what}: {took} ticks (alone {alone}), moved them {moved:.2}, {worst:.2} deep");
            if took == 0 || took > alone * 2 || moved > 0.1 || worst > 0.5 {
                bad.push(format!("{name} past {what}: {took} ticks, moved them {moved:.2}, {worst:.2} deep"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Where they fill the only way through, friends drive aside for it, as in Zero Hour; those told to
/// hold their position stay.
#[test]
fn friends_make_way_where_there_is_no_way_round() {
    let (dozer, tank) = (def("EU Bulldozer"), def("EU Aegis Tank"));
    // A wall of buildings across the map with one gap, at y = 200.
    let wall = (0..20).map(|i| i * 20 + 10).filter(|y| (y - 200_i64).abs() > 12);
    let mut forces: Vec<Force> = wall.map(|y| Force::new(0, def("EU War Factory"), 200, y)).collect();
    forces.push(Force::new(0, dozer, 150, 200));
    forces.extend([188, 196, 204, 212].map(|y| Force::new(0, tank, 200, y)));
    for hold in [false, true] {
        let mut w = field(&forces);
        run(&mut w, 2 * S);
        let (dozer, tanks) = (first(&w, P0, dozer), all(&w, P0, tank));
        if hold {
            order(&mut w, P0, CommandKind::Hold { units: tanks.clone() });
        }
        let at = |w: &World| tanks.iter().map(|&t| w.entity(t).unwrap().pos).collect::<Vec<_>>();
        let before = at(&w);
        order(&mut w, P0, CommandKind::Move { units: vec![dozer], target: Vec2::from_int(250, 200) });
        run(&mut w, 40 * S);
        let there = w.entity(dozer).unwrap().pos.x > Fx::from_int(240);
        let after = at(&w);
        assert_eq!(there, !hold, "{:?}", w.entity(dozer).unwrap().pos);
        let moved = before.iter().zip(&after).any(|(a, b)| a.distance(*b) > Fx::ONE);
        assert_eq!(moved, !hold, "{before:?} {after:?}");
        assert!(tanks.iter().all(|&t| hold || w.entity(t).unwrap().order == Order::Idle));
    }
}
