//! Vehicles and aircraft keep out of each other's hulls and out of buildings, whatever they are
//! sent to do, and infantry gets out of their way.

mod common;

use common::*;
use g2_rules::rules;
use g2_sim::entity::GatherPhase;
use g2_sim::mission::Force;
use g2_sim::{Angle, CommandKind, DefId, EntityId, Faction, Fx, Order, Vec2, World};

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

/// Runs on for `ticks`: the share of ticks and pairs in which two of `units` alive are more than a
/// quarter of a unit into each other, in thousandths, and the deepest at the end.
fn overlaps(w: &mut World, units: &[EntityId], ticks: u32) -> (f32, f32) {
    let (mut n, mut last) = (0, 0.0_f32);
    for _ in 0..ticks {
        w.step();
        last = 0.0;
        for (i, &a) in units.iter().enumerate() {
            for &b in &units[i + 1..] {
                let there = |id| w.entity(id).is_some_and(|e| e.hp > 0);
                // On the ground and in the air they pass each other.
                if there(a) && there(b) && w.aloft(w.entity(a).unwrap()) == w.aloft(w.entity(b).unwrap()) {
                    let d = deep(w, a, b);
                    n += u32::from(d > 0.25);
                    last = last.max(d);
                }
            }
        }
    }
    (n as f32 * 1_000.0 / (ticks as usize * units.len() * (units.len() - 1) / 2) as f32, last)
}

fn field(forces: &[Force]) -> World {
    let mut all =
        vec![Force::new(0, def("EU Command Center"), 30, 370), Force::new(1, def("GLA Command Center"), 370, 30)];
    all.extend_from_slice(forces);
    stage(&[Faction::Eu, Faction::Gla], all).w
}

/// Groups on the move, all sent to one spot one by one, and two groups through each other: at
/// most brief touches, and in the end nobody stands in anybody.
#[test]
fn groups_keep_out_of_each_other() {
    for (name, n) in [("EU Aegis Tank", 9), ("EU Fox LRV", 12), ("APA Heavy Tank", 9), ("EU Longbow", 8)] {
        let mut w = field(&[Force::new(0, def(name), 120, 200).times(n)]);
        let units = all(&w, P0, def(name));
        run(&mut w, 5 * S);
        let idle = |w: &World| units.iter().all(|&u| w.entity(u).unwrap().order == Order::Idle);
        order(&mut w, P0, CommandKind::Move { units: units.clone(), target: Vec2::from_int(200, 200) });
        let (often, last) = overlaps(&mut w, &units, 25 * S);
        assert!(often < 15.0 && last < 0.25 && idle(&w), "{name} as a group: {often}, {last}");
        for &u in &units {
            order(&mut w, P0, CommandKind::Move { units: vec![u], target: Vec2::from_int(150, 230) });
        }
        let (often, last) = overlaps(&mut w, &units, 25 * S);
        assert!(often < 40.0 && last < 0.25 && idle(&w), "{name} to one spot: {often}, {last}");
    }
    for name in ["EU Aegis Tank", "EU Longbow"] {
        let six = |x| Force::new(0, def(name), x, 200).times(6);
        let mut w = field(&[six(120), six(220)]);
        let units = all(&w, P0, def(name));
        run(&mut w, 2 * S);
        let west = |&&u: &&EntityId| w.entity(u).unwrap().pos.x < Fx::from_int(170);
        let (left, right): (Vec<EntityId>, Vec<EntityId>) = units.iter().partition(west);
        order(&mut w, P0, CommandKind::Move { units: left, target: Vec2::from_int(220, 200) });
        order(&mut w, P0, CommandKind::Move { units: right, target: Vec2::from_int(120, 200) });
        let (often, last) = overlaps(&mut w, &units, 30 * S);
        assert!(often < 30.0 && last < 0.25, "{name} through each other: {often}, {last}");
    }
}

/// Four planes take off, attack one building and land again, twice: never two in each other on
/// the runway, and all are back on their stands in time.
#[test]
fn planes_share_the_runway() {
    let target = def("GLA Command Center");
    let mut w = field(&[
        Force::new(0, def("EU Power Plant"), 30, 330),
        Force::new(0, def("EU Airfield"), 80, 200),
        Force::new(0, def("EU Recon Trooper"), 205, 200),
        Force::new(1, target, 230, 200),
    ]);
    let airfield = first(&w, P0, def("EU Airfield"));
    let jets: Vec<EntityId> = (0..4).map(|_| train(&mut w, airfield, def("EU Fighter"))).collect();
    let target = all(&w, P1, target)[1];
    for _ in 0..2 {
        order(&mut w, P0, CommandKind::Attack { units: jets.clone(), target });
        let (mut on_ground, mut flew) = (0.0_f32, 0);
        for _ in 0..50 * S {
            w.step();
            flew = flew.max(jets.iter().filter(|&&j| w.aloft(w.entity(j).unwrap())).count());
            for (i, &a) in jets.iter().enumerate() {
                for &b in jets[i + 1..].iter().filter(|&&b| !w.aloft(w.entity(b).unwrap())) {
                    if !w.aloft(w.entity(a).unwrap()) {
                        on_ground = on_ground.max(deep(&w, a, b));
                    }
                }
            }
        }
        assert!(on_ground < 0.25, "two planes were {on_ground} into each other on the ground");
        assert!(flew >= 2, "they fly together");
        let parked = |&j: &EntityId| {
            matches!(w.entity(j).unwrap().flight.unwrap().phase, g2_sim::entity::FlightPhase::Parked { .. })
        };
        assert!(jets.iter().all(parked), "not all are home");
    }
}

/// The nearest pile to the middle of the map, and a `depot` a `far` south of it with `n` collectors.
fn haulers(depot: &str, truck: DefId, far: i64, n: u8) -> (World, Vec<EntityId>, Vec2) {
    let heap = def("Supply Pile");
    let middle = Vec2::from_int(200, 200);
    let pile = |w: &World| {
        w.entities().filter(|e| e.def == heap).min_by_key(|e| (e.pos.distance(middle), e.id)).map(|e| (e.id, e.pos))
    };
    let (_, at) = pile(&field(&[])).unwrap();
    let (x, y) = (at.x.floor_int(), at.y.floor_int() + far);
    let mut w = field(&[Force::new(0, def(depot), x, y), Force::new(0, truck, x + 16, y - 4).times(n)]);
    let units = all(&w, P0, truck);
    let (pile, at) = pile(&w).unwrap();
    order(&mut w, P0, CommandKind::Gather { units: units.clone(), pile });
    (w, units, at)
}

/// Collectors never drive through each other between a pile and a depot, however near and however
/// many: those driving out keep to one lane and those driving in to the other, and all the while
/// they bring in about what the dock can give.
#[test]
fn collectors_have_a_lane_each_way() {
    let sides = [
        ("APA Harvester", "APA Supply Center", 3, 3_000),
        ("EU Harvester", "EU Supply Center", 2, 2_400),
        ("GLA Worker", "GLA Supply Stash", 5, 1_100),
    ];
    for (name, depot, n, least) in sides {
        for far in [24, 35, 60] {
            let truck = def(name);
            let (mut w, units, pile) = haulers(depot, truck, far, n);
            // They begin in one heap.
            run(&mut w, 20 * S);
            let before = w.stats(P0).earned;
            let (mut worst, mut often, mut out, mut home) = (f32::MIN, 0, Vec::new(), Vec::new());
            for _ in 0..90 * S {
                w.step();
                for (i, &a) in units.iter().enumerate() {
                    let e = w.entity(a).unwrap();
                    let half_way = (e.pos.y - pile.y - Fx::from_int(far / 2)).abs() < Fx::from_int(2);
                    if let (true, Order::Gather { phase, .. }) = (half_way, e.order) {
                        match phase {
                            GatherPhase::ToPile => out.push((e.pos.x - pile.x).to_f32()),
                            GatherPhase::ToDepot { .. } => home.push((e.pos.x - pile.x).to_f32()),
                            _ => {}
                        }
                    }
                    for &b in &units[i + 1..] {
                        let d = deep(&w, a, b);
                        worst = worst.max(d);
                        often += u32::from(d > 0.5);
                    }
                }
            }
            let earned = w.stats(P0).earned - before;
            // A corner may brush another's as one turns off from the pile.
            let pairs = 90 * S as usize * units.len() * (units.len() - 1) / 2;
            let often = often as f32 * 1_000.0 / pairs as f32;
            assert!(worst < 1.7 && often < 10.0, "{name}, {far} apart: {worst} into each other, {often} thousandths");
            assert!(earned >= least, "{name}, {far} apart: only {earned}");
            // Driving north to the pile the lane out is on the right, east or west by the map's sense.
            let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
            if far == 60 {
                assert!((mean(&out) - mean(&home)).abs() > 1.0, "{name}: out {}, home {}", mean(&out), mean(&home));
            }
        }
    }
}

/// More collectors than a road holds wait beside it, clear of those that drive.
#[test]
fn spare_collectors_wait_beside_the_road() {
    let (mut w, units, _) = haulers("APA Supply Center", def("APA Harvester"), 35, 6);
    run(&mut w, 30 * S);
    let before = w.stats(P0).earned;
    let (often, _) = overlaps(&mut w, &units, 60 * S);
    assert!(often < 60.0, "{often} thousandths of the time in each other");
    assert!(w.stats(P0).earned - before >= 2_400, "{}", w.stats(P0).earned - before);
}

/// However long the road, those on it never end up each waiting for the next all the way round.
#[test]
fn collectors_never_jam() {
    let sides = [
        ("APA Harvester", "APA Supply Center"),
        ("EU Harvester", "EU Supply Center"),
        ("GLA Worker", "GLA Supply Stash"),
    ];
    let runs: Vec<_> = sides
        .into_iter()
        .flat_map(|side| (22..=46).step_by(2).map(move |far| (side, far)))
        .map(|((name, depot), far)| {
            std::thread::spawn(move || {
                let (mut w, ..) = haulers(depot, def(name), far, 5);
                run(&mut w, 30 * S);
                let halt = (0..8).find(|_| {
                    let before = w.stats(P0).earned;
                    run(&mut w, 25 * S);
                    w.stats(P0).earned == before
                });
                halt.map(|k| format!("{name}, {far} apart, after {} s", 30 + 25 * k))
            })
        })
        .collect();
    let jams: Vec<_> = runs.into_iter().filter_map(|r| r.join().unwrap()).collect();
    assert!(jams.is_empty(), "nothing brought in: {}", jams.join("; "));
}

/// Tanks sent past a building, one after the other and as a group, go round it, and one sent into
/// it stops outside. On the way they may cut a corner.
#[test]
fn vehicles_keep_out_of_buildings() {
    let tank = def("EU Aegis Tank");
    for name in ["EU Barracks", "EU Airfield", "APA War Factory"] {
        let mut w = field(&[Force::new(0, def(name), 200, 200), Force::new(0, tank, 150, 200).times(6)]);
        let (house, tanks) = (first(&w, P0, def(name)), all(&w, P0, tank));
        let mut sent = |target: Vec2| {
            order(&mut w, P0, CommandKind::Move { units: tanks.clone(), target });
            let (mut n, mut worst) = (0, 0.0_f32);
            for _ in 0..30 * S {
                w.step();
                for &t in &tanks {
                    let d = deep(&w, t, house);
                    n += u32::from(d > 1.0);
                    worst = worst.max(d);
                }
            }
            let left = tanks.iter().map(|&t| deep(&w, t, house)).fold(f32::MIN, f32::max);
            assert!(tanks.iter().all(|&t| w.entity(t).unwrap().order == Order::Idle), "{name}: still on the way");
            (n as f32 * 1_000.0 / (30 * S * 6) as f32, worst, left)
        };
        for target in [Vec2::from_int(250, 200), Vec2::from_int(200, 200)] {
            let (often, worst, left) = sent(target);
            assert!(often < 40.0 && left < 0.25, "{name}, {target:?}: {often} thousandths, {worst}, at last {left}");
        }
    }
}

/// A constructor builds and a truck unloads at a building's edge, not inside it.
#[test]
fn work_is_done_at_the_wall() {
    let (dozer, plant) = (def("EU Bulldozer"), def("EU Power Plant"));
    for (x, y) in [(170, 200), (178, 178), (200, 165)] {
        let mut w = field(&[Force::new(0, dozer, x, y)]);
        let builder = first(&w, P0, dozer);
        let pos = Vec2::from_int(200, 200);
        assert_eq!(order(&mut w, P0, CommandKind::Build { builder, def: plant, pos, facing: Angle(0) }), vec![]);
        let site = first(&w, P0, plant);
        let mut worst = f32::MIN;
        for _ in 0..60 * S {
            if w.entity(site).unwrap().is_complete() {
                break;
            }
            w.step();
            worst = worst.max(deep(&w, builder, site));
        }
        assert!(w.entity(site).unwrap().is_complete() && worst < 0.5, "from {x}, {y}: {worst}");
    }
}

/// Infantry in the way of a tank steps aside, and the tank gets where it was sent.
#[test]
fn infantry_steps_aside() {
    let (tank, man) = (def("EU Aegis Tank"), def("EU Recon Trooper"));
    let mut w = field(&[Force::new(0, tank, 150, 200), Force::new(0, man, 180, 200).times(8)]);
    let (tank, men) = (first(&w, P0, tank), all(&w, P0, man));
    let to = Vec2::from_int(215, 200);
    order(&mut w, P0, CommandKind::Move { units: vec![tank], target: to });
    run(&mut w, 20 * S);
    assert!(w.entity(tank).unwrap().pos.distance(to) < Fx::from_int(3), "{:?}", w.entity(tank).unwrap().pos);
    let left = men.iter().map(|&m| deep(&w, m, tank)).fold(f32::MIN, f32::max);
    assert!(left < 0.25, "{left} into the tank");
}
