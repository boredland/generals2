//! What makes and takes time in the economy: collectors' trips, factory doors, sales and power.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_sim::mission::Force;
use g2_sim::world::Event;
use g2_sim::{CommandKind, DefId, Faction, Vec2, World};

/// A supply center, a pile `far` of Zero Hour's units away and a collector.
fn field(faction: Faction, depot: DefId, collector: DefId, far: i64) -> World {
    let all = vec![Force::new(1, EU_CC, 370, 370), Force::new(0, depot, 100, 200), Force::new(0, collector, 120, 170)];
    let mut map = g2_rules::crater_ridge();
    map.supply_piles = vec![(Vec2::from_int(100 + far / 4, 200), 30_000)];
    stage_on(map, &[faction, Faction::Eu], &[], all).w
}

/// Seconds from one delivery to the next, once they run.
fn trip(faction: Faction, depot: DefId, collector: DefId, far: i64) -> f32 {
    let mut w = field(faction, depot, collector, far);
    let pile = first(&w, None, SUPPLY_PILE);
    let units = all(&w, P0, collector);
    assert_eq!(order(&mut w, P0, CommandKind::Gather { units, pile }), vec![]);
    let mut at = Vec::new();
    while at.len() < 9 {
        w.step();
        at.extend(w.events().iter().filter(|e| matches!(e, Event::Delivered { .. })).map(|_| w.tick()));
    }
    (at[8] - at[2]) as f32 / 6.0 / S as f32
}

/// By a model of its locomotors and docks, to within 2 s. One collector alone, 300 and 600 from
/// its supply center.
#[test]
fn trips_take_as_long_as_in_zero_hour() {
    for (faction, depot, collector, want) in [
        (Faction::Eu, EU_SUPPLY, EU_HARVESTER, [24.0, 28.0]),
        (Faction::Apa, APA_SUPPLY, APA_HARVESTER, [21.0, 36.0]),
        (Faction::Gla, GLA_STASH, GLA_WORKER, [20.0, 44.0]),
    ] {
        let took = [300, 600].map(|far| trip(faction, depot, collector, far));
        assert!(took.iter().zip(want).all(|(t, w)| (t - w).abs() < 1.0), "{faction:?}: {took:?}, not {want:?}");
    }
}

/// Seconds until each of `units`, ordered at once, is out.
fn out(plants: usize, factory: DefId, units: &[DefId]) -> Vec<f32> {
    let mut all = vec![Force::new(1, EU_CC, 370, 370), Force::new(0, EU_CC, 60, 60), Force::new(0, factory, 200, 200)];
    all.extend((0..plants).map(|i| Force::new(0, EU_POWER, 60 + 40 * i as i64, 340)));
    let mut w = stage(&[Faction::Eu; 2], all).w;
    let producer = first(&w, P0, factory);
    for &def in units {
        w.submit(P0, CommandKind::Train { producer, def });
    }
    let mut at = Vec::new();
    while at.len() < units.len() {
        w.step();
        at.extend(w.events().iter().filter(|e| matches!(e, Event::Produced { .. })).map(|_| w.tick() as f32 / 30.0));
    }
    at
}

fn about(got: &[f32], want: &[f32]) {
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.3), "{got:?}, not {want:?}");
}

/// A tank waits 3.25 s for the War Factory's door and the next begins after it; the door has closed
/// by then. What is ready while it is open walks right out, and a barracks has none.
#[test]
fn factory_doors_take_their_time() {
    about(&out(1, EU_FACTORY, &[EU_AEGIS; 2]), &[13.25, 26.5]);
    about(&out(1, EU_FACTORY, &[EU_AEGIS, EU_SENTRY]), &[13.25, 26.5]);
    about(&out(1, EU_BARRACKS, &[EU_RANGER; 2]), &[5.0, 10.0]);
}

/// With no power at all everything takes twice as long, even while nothing draws any.
#[test]
fn without_any_power_work_goes_half_as_fast() {
    about(&out(0, EU_BARRACKS, &[EU_RANGER; 2]), &[10.0, 20.0]);
    about(&out(0, GLA_BARRACKS, &[GLA_REBEL; 2]), &[10.0, 20.0]);
}

/// A building being sold pays nothing if it is destroyed before it is down.
#[test]
fn a_building_shot_while_it_is_sold_pays_nothing() {
    let all = vec![
        Force::new(0, EU_CC, 60, 60),
        Force::new(0, EU_POWER, 200, 200),
        Force::new(1, EU_CC, 370, 370),
        Force::new(1, EU_AEGIS, 235, 200).times(8),
    ];
    let mut w = stage(&[Faction::Eu; 2], all).w;
    let plant = first(&w, P0, EU_POWER);
    until(&mut w, 60 * S, "nearly down", |w| w.entity(plant).unwrap().hp < 30_000);
    let credits = w.player(P0).credits;
    order(&mut w, P0, CommandKind::Sell { building: plant });
    until(&mut w, 5 * S, "its end", |w| w.entity(plant).is_none());
    run(&mut w, 8 * S);
    assert_eq!(w.player(P0).credits, credits);
}
