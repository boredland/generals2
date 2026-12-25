//! Terrain line of sight (`g2_sim::sight`): a direct-fire unit doesn't shoot through a ridge;
//! it closes in until it sees its target, and on flat ground fires from its full range.

mod common;

use common::*;
use g2_rules::crater_ridge;
use g2_rules::ids::*;
use g2_sim::map::Heights;
use g2_sim::mission::Force;
use g2_sim::{CommandKind, Faction, Fx, MapDef, Vec2};

/// Crater Ridge with a ring of ridge 5 high (30 SAGE units) 22 to 27 from the GLA command
/// center at (320, 320), so a tank outside the ring can't see the building's centre over it.
fn ringed() -> MapDef {
    let mut map = crater_ridge();
    let (step, n) = (Fx::from_int(2), 201u32);
    let cc = Vec2::from_int(320, 320);
    let z = (0..n * n)
        .map(|i| {
            let p = Vec2::new(step * Fx::from_int((i % n) as i64), step * Fx::from_int((i / n) as i64));
            let d = p.distance(cc);
            if d >= Fx::from_int(22) && d <= Fx::from_int(27) { Fx::from_int(5) } else { Fx::ZERO }
        })
        .collect();
    map.heights = Heights { step, w: n, h: n, z };
    map
}

/// The tank's distance from the command center at its first hit, attacking from (290, 290).
fn first_shot_distance(map: MapDef) -> Fx {
    let forces = vec![Force::new(0, EU_AEGIS, 290, 290), Force::new(1, GLA_CC, 320, 320)];
    let mut w = stage_on(map, &[Faction::Eu, Faction::Gla], &[], forces).w;
    let (tank, cc) = (first(&w, P0, EU_AEGIS), first(&w, P1, GLA_CC));
    run(&mut w, S);
    assert_eq!(order(&mut w, P0, CommandKind::Attack { units: vec![tank], target: cc }), vec![]);
    until(&mut w, 60 * S, "the first shot", |w| hit(w, tank, cc));
    w.entity(tank).unwrap().pos.distance(w.entity(cc).unwrap().pos)
}

#[test]
fn a_tank_behind_a_ridge_closes_in_until_it_sees_its_target() {
    let flat = first_shot_distance(crater_ridge());
    let ringed = first_shot_distance(ringed());
    assert!(flat > Fx::from_int(40), "on flat ground it fires from its range: {flat:?}");
    assert!(ringed < Fx::from_int(30), "behind the ridge it fires only from on top of it: {ringed:?}");
}
