//! What a weapon sends (docs/AOC.md): drones that can be shot down, jammed and cut off, and the
//! outages that cut them off.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::rules;
use g2_sim::defs::UpgradeId;
use g2_sim::link::{FIRST, GAP, LENGTH, Outage, Signal, WARNING};
use g2_sim::mission::Force;
use g2_sim::world::Event;
use g2_sim::{CommandKind, EntityId, Faction, PlayerId, World};

const SIDES: [Faction; 2] = [Faction::Aoc, Faction::Apa];

/// A Gamer at 100/200 and what else is given, all of the second side's holding their fire for
/// nobody; each has a building in a corner.
fn scene(sides: [Faction; 2], forces: Vec<Force>) -> Stage {
    let mut all = vec![Force::new(0, AOC_CC, 30, 370), Force::new(1, APA_CC, 370, 30)];
    all.extend(forces);
    stage(&sides, all)
}

fn drones(w: &World) -> Vec<EntityId> {
    all(w, P0, AOC_FPV)
}

fn attack(w: &mut World, unit: EntityId, target: EntityId) {
    assert_eq!(order(w, P0, CommandKind::Attack { units: vec![unit], target }), vec![]);
}

fn hp(w: &World, id: EntityId) -> i32 {
    w.entity(id).map_or(0, |e| e.hp)
}

fn fibre(w: &mut World, who: PlayerId) {
    let producer = first(w, who, AOC_TECH_LAB);
    let upgrade = UpgradeId(rules().upgrades.iter().position(|u| u.name == "Fibre Optics").unwrap() as u16);
    assert_eq!(order(w, who, CommandKind::Research { producer, upgrade }), vec![]);
    until(w, 120 * S, "Fibre Optics", |w| w.player(who).upgrades.contains(&upgrade));
}

/// A drone flies there and does the harm where it arrives, not before; its sender has two out at
/// once, and no more until he has fetched new ones.
#[test]
fn a_drone_hurts_what_it_reaches() {
    let forces = vec![Force::new(0, AOC_GAMER, 100, 200), Force::new(1, APA_FACTORY, 135, 200)];
    let mut w = scene(SIDES, forces).w;
    let (gamer, target) = (first(&w, P0, AOC_GAMER), first(&w, P1, APA_FACTORY));
    let full = hp(&w, target);
    attack(&mut w, gamer, target);
    until(&mut w, 5 * S, "a drone", |w| !drones(w).is_empty());
    assert_eq!(hp(&w, target), full);
    let mut most = 0;
    until(&mut w, 5 * S, "harm", |w| {
        most = most.max(drones(w).len());
        hp(w, target) < full
    });
    assert!((1..=2).contains(&most), "{most} at once");
    let flown = until(&mut w, 5 * S, "both to arrive", |w| drones(w).is_empty());
    let left = hp(&w, target);
    run(&mut w, 3 * S);
    assert_eq!((hp(&w, target), drones(&w).len()), (left, 0), "he waits for new ones after {flown}");
    until(&mut w, 8 * S, "two more", |w| !drones(w).is_empty());
}

/// He strikes as far as somebody sees: alone he has to walk up, with a spotter he needn't.
#[test]
fn a_gamer_needs_somebody_to_look() {
    let first_drone = |spotter: bool| {
        let mut forces = vec![Force::new(0, AOC_GAMER, 100, 200), Force::new(1, APA_FACTORY, 180, 200)];
        if spotter {
            forces.push(Force::new(0, AOC_VOLUNTEER, 165, 225));
        }
        let mut w = scene(SIDES, forces).w;
        let gamer = first(&w, P0, AOC_GAMER);
        let from = w.entity(gamer).unwrap().pos;
        let target = g2_sim::Vec2::from_int(180, 200);
        assert_eq!(order(&mut w, P0, CommandKind::AttackMove { units: vec![gamer], target }), vec![]);
        until(&mut w, 60 * S, "a drone", |w| !drones(w).is_empty());
        w.entity(gamer).unwrap().pos.distance(from).to_f32()
    };
    let (alone, helped) = (first_drone(false), first_drone(true));
    assert!(alone > helped + 10.0, "walks {alone} alone, {helped} with a spotter");
}

/// One shot down on the way does nothing.
#[test]
fn a_drone_shot_down_does_nothing() {
    let mut forces = vec![Force::new(0, AOC_GAMER, 100, 200), Force::new(1, APA_FACTORY, 135, 200)];
    forces.extend((0..4).map(|i| Force::new(1, APA_GATLING, 160, 185 + 10 * i)));
    let mut w = scene(SIDES, forces).w;
    let (gamer, target) = (first(&w, P0, AOC_GAMER), first(&w, P1, APA_FACTORY));
    let full = hp(&w, target);
    attack(&mut w, gamer, target);
    let (mut sent, mut before, mut killed) = (0, 0, 0);
    for _ in 0..12 * S {
        w.step();
        let now = drones(&w).len();
        sent += now.saturating_sub(before);
        before = now;
        let down = |e: &&Event| matches!(e, Event::Hit { target_def, killed: true, .. } if *target_def == AOC_FPV);
        killed += w.events().iter().filter(down).count();
    }
    assert!(sent >= 2 && killed == sent, "{sent} sent, {killed} shot down");
    assert_eq!(hp(&w, target), full);
    assert_eq!((w.stats(P1).kills, w.player(P1).skill), (0, 0), "a drone is no kill");
}

/// A Shadow Tank's beam brings one down, unless it flies on a fibre.
#[test]
fn jamming_takes_drones_but_not_fibres() {
    for wired in [false, true] {
        let mut forces = vec![Force::new(0, AOC_GAMER, 100, 200), Force::new(1, APA_SHADOW, 135, 200)];
        forces.push(Force::new(0, AOC_TECH_LAB, 40, 300));
        forces.push(Force::new(0, AOC_POWER, 80, 340));
        let mut w = scene(SIDES, forces).w;
        let (gamer, target) = (first(&w, P0, AOC_GAMER), first(&w, P1, APA_SHADOW));
        if wired {
            fibre(&mut w, P0);
        }
        let full = hp(&w, target);
        attack(&mut w, gamer, target);
        until(&mut w, 10 * S, "a drone", |w| !drones(w).is_empty());
        until(&mut w, 10 * S, "its end", |w| drones(w).is_empty());
        assert_eq!(hp(&w, target) < full, wired, "wired: {wired}");
    }
}

/// While the link is gone a drone hangs where it is and nobody sends another; it flies on when the
/// link is back. A fibre doesn't notice. The match repeats exactly from its replay.
#[test]
fn an_outage_stops_drones() {
    for wired in [false, true] {
        let mut forces = vec![Force::new(0, AOC_GAMER, 80, 200), Force::new(1, APA_FACTORY, 135, 200)];
        forces.push(Force::new(0, AOC_TECH_LAB, 40, 300));
        forces.push(Force::new(0, AOC_POWER, 80, 340));
        let mut stage = scene(SIDES, forces);
        let w = &mut stage.w;
        let (gamer, target) = (first(w, P0, AOC_GAMER), first(w, P1, APA_FACTORY));
        if wired {
            fibre(w, P0);
        }
        let mut heard = Vec::new();
        while !heard.contains(&Signal::Warning) {
            assert!(w.tick() < FIRST + GAP[1], "no outage");
            w.step();
            heard.extend(w.events().iter().filter_map(|e| if let Event::Link(s) = e { Some(*s) } else { None }));
        }
        let Outage { from, until: over } = w.outage().expect("announced");
        assert_eq!((from + 1 - w.tick(), over - from), (WARNING, LENGTH));
        // He walks into sight of it just in time to send his two.
        run(w, WARNING - 4 * S);
        let to = g2_sim::Vec2::from_int(120, 200);
        assert_eq!(order(w, P0, CommandKind::AttackMove { units: vec![gamer], target: to }), vec![]);
        while !w.link_down() {
            w.step();
        }
        run(w, S);
        let (full, up) = (hp(w, target), drones(w));
        let at: Vec<_> = up.iter().map(|&d| w.entity(d).unwrap().pos).collect();
        run(w, LENGTH - 3 * S);
        assert!(w.link_down());
        if wired {
            assert!(hp(w, target) < full, "a fibre flies on");
        } else {
            assert!(!up.is_empty(), "one was on its way");
            assert_eq!(drones(w), up, "nobody sends another");
            assert_eq!(up.iter().map(|&d| w.entity(d).unwrap().pos).collect::<Vec<_>>(), at, "they hang still");
            assert_eq!(hp(w, target), full);
            until(w, 10 * S, "harm once it is back", |w| hp(w, target) < full);
        }
        stage.replays();
    }
}

/// No link, no outages: not in a match without the side, nor where they are turned off.
#[test]
fn only_its_own_matches_have_outages() {
    for (sides, wanted, any) in [
        ([Faction::Eu, Faction::Apa], true, false),
        ([Faction::Aoc, Faction::Eu], false, false),
        ([Faction::Aoc, Faction::Eu], true, true),
    ] {
        let mut setup = skirmish(sides, 10_000);
        setup.outages = wanted;
        let mut w = World::new(&setup, rules());
        let mut seen = false;
        for _ in 0..FIRST + GAP[1] {
            w.step();
            seen |= w.link_down();
        }
        assert_eq!(seen, any, "{sides:?}, wanted: {wanted}");
    }
}
