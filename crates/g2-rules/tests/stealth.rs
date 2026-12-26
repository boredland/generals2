//! Stealth and detection, through public commands only: a stealth unit can't be seen, targeted
//! or attacked unless a detector of the enemy's has it in range or it just fired; base defences
//! detect and fire on their own while powered.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::rules;
use g2_sim::command::Reject;
use g2_sim::mission::Force;
use g2_sim::world::STEALTH_REVEAL_TICKS;
use g2_sim::{CommandKind, Faction, Fx, Order, Vec2};

/// Agent (a sniper of the GLA's, always hidden) against the EU.
fn agent(forces: &[Force]) -> Stage {
    let mut all = vec![Force::new(0, GLA_CC, 60, 60), Force::new(1, EU_CC, 340, 340)];
    all.extend_from_slice(forces);
    stage(&[Faction::Gla, Faction::Eu], all)
}

/// The Agent in plain view of an enemy tank is invisible to it: the tank doesn't engage, can't
/// be ordered to attack, and does no harm. Once the Agent fires, the tank shoots back.
#[test]
fn a_stealth_unit_is_unseen_until_it_fires() {
    let forces =
        [Force::new(0, GLA_AGENT, 171, 200), Force::new(1, EU_AEGIS, 205, 200), Force::new(1, EU_ROCKETS, 300, 210)];
    let mut w = agent(&forces).w;
    let (agent, tank, prey) = (first(&w, P0, GLA_AGENT), first(&w, P1, EU_AEGIS), first(&w, P1, EU_ROCKETS));
    run(&mut w, 5 * S);
    assert!(w.vision(P1).is_visible(w.entity(agent).unwrap().pos));
    assert!(!w.sees(P1, w.entity(agent).unwrap()), "hidden in plain view");
    let at = |target| CommandKind::Attack { units: vec![tank], target };
    assert_eq!(order(&mut w, P1, at(agent)), vec![Reject::CannotAttack]);
    let hp = w.entity(agent).unwrap().hp;
    assert_eq!(w.entity(tank).unwrap().order, Order::Idle, "the tank engaged what it can't see");
    // A soldier walks into the Agent's reach.
    order(&mut w, P1, CommandKind::Move { units: vec![prey], target: Vec2::from_int(215, 210) });
    run(&mut w, 15 * S);
    assert!(w.hidden(w.entity(agent).unwrap()), "he waits for the word");
    assert_eq!(order(&mut w, P0, CommandKind::Attack { units: vec![agent], target: prey }), vec![]);
    until(&mut w, 30 * S, "the Agent fires", |w| hit(w, agent, prey));
    assert!(w.sees(P1, w.entity(agent).unwrap()), "firing didn't give the Agent away");
    until(&mut w, 10 * S, "the tank fires back", |w| hit(w, tank, agent));
    assert!(w.entity(agent).is_none_or(|e| e.hp < hp));
}

/// A stealth unit is revealed from its shot for `STEALTH_REVEAL_TICKS`, then hidden again.
#[test]
fn a_stealth_unit_hides_again_after_its_reveal() {
    let mut w = agent(&[Force::new(0, GLA_AGENT, 200, 200), Force::new(1, EU_RANGER, 245, 200)]).w;
    let (agent, prey) = (first(&w, P0, GLA_AGENT), first(&w, P1, EU_RANGER));
    w.step();
    w.submit(P0, CommandKind::Attack { units: vec![agent], target: prey });
    until(&mut w, 20 * S, "he fires", |w| w.entity(agent).unwrap().revealed_until.is_some());
    assert!(w.entity(prey).is_none(), "one shot is enough for a soldier");
    let end = w.entity(agent).unwrap().revealed_until.unwrap();
    assert_eq!(end + 1, w.tick() + STEALTH_REVEAL_TICKS);
    until(&mut w, STEALTH_REVEAL_TICKS, "the end of it", |w| w.tick() + 1 == end);
    assert!(!w.hidden(w.entity(agent).unwrap()), "revealed until the end of its window");
    run(&mut w, 1);
    assert!(w.hidden(w.entity(agent).unwrap()), "still revealed after {STEALTH_REVEAL_TICKS} ticks");
}

/// A base defence detects stealth units in its range: a hidden enemy walking up to a Rocket
/// Turret is seen and shot, while one beyond the detection range stays hidden.
#[test]
fn a_turret_detects_and_shoots_stealth_units() {
    let detect = rules().def(EU_ROCKET_TURRET).detection.floor_int();
    let forces = [
        Force::new(1, EU_POWER, 340, 280),
        Force::new(1, EU_ROCKET_TURRET, 200, 200),
        Force::new(0, GLA_AGENT, 200 - detect - 10, 200),
    ];
    let mut w = agent(&forces).w;
    let (turret, agent) = (first(&w, P1, EU_ROCKET_TURRET), first(&w, P0, GLA_AGENT));
    run(&mut w, 2);
    assert!(w.entity(turret).unwrap().powered, "the turret has power");
    order(&mut w, P0, CommandKind::Stop { units: vec![agent] });
    assert!(!w.sees(P1, w.entity(agent).unwrap()), "beyond detection range, still hidden");
    w.submit(P0, CommandKind::Move { units: vec![agent], target: Vec2::from_int(170, 200) });
    until(&mut w, 30 * S, "found", |w| w.vision(P1).detected.contains(&agent));
    assert!(w.sees(P1, w.entity(agent).unwrap()));
    until(&mut w, 30 * S, "the turret fires at it", |w| hit(w, turret, agent));
}

#[test]
fn matches_with_stealth_replay_exactly() {
    let forces =
        [Force::new(0, GLA_AGENT, 200, 200), Force::new(1, EU_AEGIS, 260, 200), Force::new(1, EU_RANGER, 262, 210)];
    let mut s = agent(&forces);
    let (agent, prey) = (first(&s.w, P0, GLA_AGENT), first(&s.w, P1, EU_RANGER));
    order(&mut s.w, P0, CommandKind::Attack { units: vec![agent], target: prey });
    run(&mut s.w, 20 * S);
    assert!(s.w.entity(prey).is_none());
    s.replays();
}

/// What can't be hidden: everything else is seen as soon as it stands in sight.
#[test]
fn an_ordinary_unit_is_seen_in_the_open() {
    let mut w = agent(&[Force::new(0, GLA_REBEL, 200, 200), Force::new(1, EU_AEGIS, 200, 235)]).w;
    run(&mut w, 2);
    let rebel = w.entity(first(&w, P0, GLA_REBEL)).unwrap();
    assert!(w.sees(P1, rebel) && !w.hidden(rebel) && rebel.pos.x > Fx::ZERO);
}
