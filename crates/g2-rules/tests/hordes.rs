//! Strength in numbers: the APA's soldiers and Warlords fire faster together (Zero Hour's
//! hordes), and upgrades better their figures.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::rules;
use g2_sim::defs::UpgradeId;
use g2_sim::mission::Force;
use g2_sim::{CommandKind, DefId, EntityId, Faction, Order, PlayerId, World};

/// `men` of the APA's and a GLA palace to fire at, 100 away from the first of them.
fn field(men: &[(DefId, i64, i64)]) -> World {
    let mut all =
        vec![Force::new(0, APA_CC, 40, 40), Force::new(1, GLA_CC, 360, 360), Force::new(0, APA_TECH_LAB, 60, 330)];
    all.extend(men.iter().map(|&(d, x, y)| Force::new(0, d, x, y)));
    stage(&[Faction::Apa, Faction::Gla], all).w
}

fn massed(w: &World, def: DefId) -> Vec<bool> {
    all(w, P0, def).into_iter().map(|u| w.entity(u).unwrap().massed).collect()
}

/// Five soldiers of either kind within 30 (7.5 of ours) make a horde; four don't.
#[test]
fn five_soldiers_together_are_a_horde() {
    let men = [
        (APA_RED_GUARD, 200, 200),
        (APA_TANK_HUNTER, 203, 200),
        (APA_RED_GUARD, 200, 203),
        (APA_RED_GUARD, 197, 200),
        (APA_TANK_HUNTER, 200, 197),
    ];
    for n in [4, 5] {
        let mut w = field(&men[..n]);
        run(&mut w, S + 1);
        let of = [massed(&w, APA_RED_GUARD), massed(&w, APA_TANK_HUNTER)].concat();
        assert!(of.iter().all(|&m| m == (n == 5)), "{n}: {of:?}");
    }
}

/// Tanks count only their own kind, and one a little way off has its share of it.
#[test]
fn a_tank_horde_is_of_one_kind_and_rubs_off() {
    let five: Vec<_> = (0..5).map(|i| (APA_WARLORD, 200 + i * 8, 200)).collect();
    let mut w = field(&five);
    run(&mut w, S + 1);
    assert_eq!(massed(&w, APA_WARLORD), vec![true; 5]);

    let mut mixed = five.clone();
    mixed[4].0 = APA_GATLING;
    let mut w = field(&mixed);
    run(&mut w, S + 1);
    assert_eq!(massed(&w, APA_WARLORD), vec![false; 4]);

    let mut six = five.clone();
    six.extend([(APA_WARLORD, 260, 200), (APA_WARLORD, 330, 200)]);
    let mut w = field(&six);
    run(&mut w, S + 1);
    assert_eq!(massed(&w, APA_WARLORD), [vec![true; 6], vec![false]].concat());
}

fn upgrade(name: &str) -> UpgradeId {
    UpgradeId(rules().upgrades.iter().position(|u| u.name == name).unwrap() as u16)
}

fn research(w: &mut World, owner: PlayerId, producer: EntityId, name: &str) {
    let upgrade = upgrade(name);
    assert_eq!(order(w, owner, CommandKind::Research { producer, upgrade }), vec![]);
    until(w, 70 * S, name, |w| w.player(owner).upgrades.contains(&upgrade));
}

/// How often one of `n` Warlords together fires in the 16 seconds after its first shot.
fn shots(n: i64, nationalism: bool) -> u32 {
    let mut men: Vec<_> = (0..n).map(|i| (APA_WARLORD, 200, 200 + i * 8)).collect();
    men.push((APA_POWER, 90, 300));
    let mut all_forces =
        vec![Force::new(0, APA_CC, 40, 40), Force::new(0, APA_TECH_LAB, 60, 330), Force::new(1, GLA_CC, 320, 200)];
    all_forces.extend(men.iter().map(|&(d, x, y)| Force::new(0, d, x, y)));
    let mut w = stage(&[Faction::Apa, Faction::Gla], all_forces).w;
    if nationalism {
        let lab = first(&w, P0, APA_TECH_LAB);
        research(&mut w, P0, lab, "Nationalism");
    }
    let (tank, cc) = (first(&w, P0, APA_WARLORD), first(&w, P1, GLA_CC));
    let units = all(&w, P0, APA_WARLORD);
    order(&mut w, P0, CommandKind::AttackMove { units, target: g2_sim::Vec2::from_int(300, 200) });
    until(&mut w, 60 * S, "the walk", |w| w.entity(tank).unwrap().order == Order::Idle);
    let units = all(&w, P0, APA_WARLORD);
    order(&mut w, P0, CommandKind::Attack { units, target: cc });
    until(&mut w, 60 * S, "the first shot", |w| hit(w, tank, cc));
    (0..16 * S)
        .map(|_| {
            w.step();
            hit(&w, tank, cc) as u32
        })
        .sum()
}

/// A Warlord fires every two seconds, in a horde half as often again, and a quarter more with
/// Nationalism, which does nothing for one alone.
#[test]
fn a_horde_fires_faster() {
    let (alone, horde, proud) = (shots(1, false), shots(5, false), shots(5, true));
    assert!(alone == 8, "{alone}");
    assert!((11..=12).contains(&horde), "{horde}");
    assert!((13..=14).contains(&proud), "{proud}");
    assert_eq!(shots(1, true), alone);
}

/// Composite Armour adds a hundred to the EU's tanks, those it has already included.
#[test]
fn composite_armour_adds_to_tanks() {
    let forces = vec![
        Force::new(0, EU_CC, 40, 40),
        Force::new(0, EU_POWER, 90, 300),
        Force::new(0, EU_TECH_LAB, 60, 330),
        Force::new(0, EU_AEGIS, 200, 200),
        Force::new(1, GLA_CC, 360, 360),
    ];
    let mut w = stage(&[Faction::Eu, Faction::Gla], forces).w;
    let (lab, tank) = (first(&w, P0, EU_TECH_LAB), first(&w, P0, EU_AEGIS));
    let hp = |w: &World| (w.entity(tank).unwrap().hp, w.max_hp(w.entity(tank).unwrap()));
    let before = hp(&w);
    research(&mut w, P0, lab, "Composite Armour");
    let more = 100 * g2_sim::defs::HP_SCALE;
    assert_eq!(hp(&w), (before.0 + more, before.1 + more));
}

/// A tank wider than the gap between two buildings, through which its route may lead, squeezes
/// through instead of standing in it for good.
#[test]
fn a_wide_tank_gets_through_a_narrow_gap() {
    // What is left between them is wider than a small unit, narrower than a tank.
    let r = |d: DefId| rules().def(d).radius.floor_int();
    let apart = r(APA_BARRACKS) * 2 + 5;
    let mut forces =
        vec![Force::new(0, APA_CC, 40, 40), Force::new(1, GLA_CC, 360, 360), Force::new(0, APA_WARLORD, 170, 200)];
    forces.extend((-3..=3).map(|i| Force::new(0, APA_BARRACKS, 200, 200 + (i * 2 + 1) * apart / 2)));
    let mut w = stage(&[Faction::Apa, Faction::Gla], forces).w;
    let tank = first(&w, P0, APA_WARLORD);
    order(&mut w, P0, CommandKind::Move { units: vec![tank], target: g2_sim::Vec2::from_int(230, 200) });
    until(&mut w, 30 * S, "through the gap", |w| w.entity(tank).unwrap().pos.x > g2_sim::Fx::from_int(222));
}
