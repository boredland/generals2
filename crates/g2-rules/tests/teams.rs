//! Teams: allies never shoot or splash each other, share their vision and win together; the
//! Onslaught's waves come at two allied defenders from a start of their own. Through public
//! commands and the match setup only.

mod common;

use g2_rules::ids::*;
use g2_rules::{crater_ridge, rules};
use g2_sim::mission::Force;
use g2_sim::onslaught::{WAVES, wave_tick};
use g2_sim::world::Event;
use g2_sim::{
    AiLevel, CommandKind, EntityId, Faction, MapDef, MatchSetup, Order, PlayerId, PlayerSetup, Replay, Vec2, World,
    record, verify_replay,
};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn player(faction: Faction, ai: Option<AiLevel>, team: u8) -> PlayerSetup {
    PlayerSetup { faction, starting_credits: 100_000, ai, general: None, team }
}

/// Crater Ridge with a third start in its free north-west corner, for two allies and an enemy.
fn three_starts() -> MapDef {
    let mut map = crater_ridge();
    map.spawns.push(Vec2::from_int(80, 320));
    map
}

/// GLA and EU allied on team 1 against an APA player of no team.
fn allies() -> MatchSetup {
    let players = vec![player(Faction::Gla, None, 1), player(Faction::Eu, None, 1), player(Faction::Apa, None, 0)];
    MatchSetup { map: three_starts(), seed: 1, players, outages: true }
}

fn first(w: &World, owner: PlayerId, def: g2_sim::DefId) -> Option<EntityId> {
    w.entities().find(|e| e.owner == Some(owner) && e.def == def).map(|e| e.id)
}

fn order(w: &mut World, player: PlayerId, kind: CommandKind) -> Vec<g2_sim::Reject> {
    w.submit(player, kind);
    let mut out = Vec::new();
    for _ in 0..=g2_sim::world::INPUT_DELAY {
        w.step();
        out.extend(w.events().iter().filter_map(|e| match e {
            Event::Rejected { player: p, reason } if *p == player => Some(*reason),
            _ => None,
        }));
    }
    out
}

/// Team 0 is alone: two players of no team are enemies, as every match before teams.
#[test]
fn team_zero_plays_alone() {
    let mut s = allies();
    s.players[1].team = 0;
    let w = World::new(&s, rules());
    assert!(w.allied(P0, P0));
    assert!(!w.allied(P0, P1) && !w.allied(P1, P2) && !w.allied(P0, P2));
    assert!(w.allied(P0, P0) && w.hostile(P0, Some(P2)) && !w.hostile(P0, None));
    let w = World::new(&allies(), rules());
    assert!(w.allied(P0, P1) && w.allied(P1, P0) && !w.allied(P0, P2) && !w.allied(P2, P1));
}

/// GLA and EU allied on team 1 against the APA, with `forces`.
fn staged(forces: &[Force]) -> World {
    let mut all = vec![Force::new(0, GLA_CC, 60, 60), Force::new(1, EU_CC, 60, 340), Force::new(2, APA_CC, 340, 340)];
    all.extend_from_slice(forces);
    common::stage_on(three_starts(), &[Faction::Gla, Faction::Eu, Faction::Apa], &[1, 1, 0], all).w
}

/// An ally's units can't be ordered attacked, and a guard never fires at them: an EU tank
/// parked beside a GLA worker sits idle; an APA crane rolling up beside them is shot.
#[test]
fn allies_never_shoot_each_other() {
    let mut w = staged(&[
        Force::new(1, EU_AEGIS, 208, 200),
        Force::new(0, GLA_WORKER, 200, 200),
        Force::new(2, APA_CRANE, 260, 200),
    ]);
    let (tank, worker) = (first(&w, P1, EU_AEGIS).unwrap(), first(&w, P0, GLA_WORKER).unwrap());
    let refused = order(&mut w, P1, CommandKind::Attack { units: vec![tank], target: worker });
    assert_eq!(refused, vec![g2_sim::Reject::CannotAttack], "an ally is no target");
    let hit = |w: &World, id| w.events().iter().any(|e| matches!(e, Event::Hit { target, .. } if *target == id));
    for _ in 0..30 * 5 {
        w.step();
        assert!(!hit(&w, worker));
    }
    let crane = first(&w, P2, APA_CRANE).unwrap();
    w.submit(P2, CommandKind::Move { units: vec![crane], target: Vec2::from_int(200, 215) });
    let shot = (0..30 * 60).any(|_| {
        w.step();
        hit(&w, crane)
    });
    assert!(shot, "the enemy's crane is shot on sight");
}

/// A shell's blast hurts the shooter's allies right next to the enemy it hits, which earns the
/// gun's owner nothing: the GLA gun shells an APA crane with the EU ally's dozer touching it.
#[test]
fn splash_hits_allies() {
    let gun = GLA_ARTILLERY;
    let blast = rules().def(gun).weapon().unwrap().shell.unwrap().radius;
    let mut w = staged(&[
        Force::new(0, gun, 140, 200),
        Force::new(0, GLA_RADAR_VAN, 170, 170),
        Force::new(2, APA_CRANE, 200, 200),
        Force::new(1, EU_DOZER, 200, 208),
    ]);
    let (crane, dozer) = (first(&w, P2, APA_CRANE).unwrap(), first(&w, P1, EU_DOZER).unwrap());
    w.step();
    w.submit(P0, CommandKind::Attack { units: vec![first(&w, P0, gun).unwrap()], target: crane });
    for _ in 0..30 * 60 {
        // It may not outlive the shell.
        let stood = w.entity(dozer).map(|e| (e.pos, rules().def(e.def).radius));
        w.step();
        let Some(&Event::Landed { at, .. }) = w.events().iter().find(|e| matches!(e, Event::Landed { .. })) else {
            continue;
        };
        let hit = |id| w.events().iter().any(|e| matches!(e, Event::Hit { target, .. } if *target == id));
        let inside = stood.is_some_and(|(pos, radius)| pos.distance(at) - radius <= blast);
        assert_eq!(hit(dozer), inside, "the ally's dozer");
        if hit(crane) && inside {
            let dead = |id| w.entity(id).is_none_or(|e| e.hp <= 0) as u32;
            assert_eq!(w.stats(P0).kills, dead(crane), "only the enemy counts");
            return;
        }
    }
    panic!("no shell caught the enemy with the ally's dozer in the blast");
}

/// Allies share vision: what one ally's units see, the other sees, and stealth units of an
/// ally are always seen. Enemies see nothing of it.
#[test]
fn allies_share_vision() {
    let w = World::new(&allies(), rules());
    let (gla, eu, apa) = (w.map.spawns[0], w.map.spawns[1], w.map.spawns[2]);
    assert!(w.vision(P0).is_visible(eu), "GLA sees its ally's base");
    assert!(w.vision(P1).is_visible(gla), "EU sees its ally's base");
    assert!(!w.vision(P2).is_visible(gla) && !w.vision(P2).is_visible(eu), "APA sees neither");
    assert!(!w.vision(P0).is_visible(apa));
    let cc = first(&w, P1, EU_CC).unwrap();
    assert!(w.sees(P0, w.entity(cc).unwrap()));
    assert!(w.vision(P0).memory.is_empty(), "an ally's buildings are not remembered as enemies'");
}

/// The match ends when one side is left: two allies against one enemy have won when it falls,
/// even with one of them fallen first; the winner is a player of that side, and `won` holds for
/// both allies.
#[test]
fn the_last_team_standing_wins() {
    let mut w = World::new(&allies(), rules());
    assert_eq!(order(&mut w, P0, CommandKind::Surrender), vec![]);
    for _ in 0..4 {
        w.step();
    }
    assert!(w.player(P0).defeated);
    assert_eq!(w.winner(), None, "EU and APA are still at war");
    assert_eq!(order(&mut w, P2, CommandKind::Surrender), vec![]);
    for _ in 0..4 {
        w.step();
    }
    assert_eq!(w.winner(), Some(P1));
    assert!(w.won(P0) && w.won(P1) && !w.won(P2), "a side wins together");
}

/// Co-op Onslaught: two allied defenders on a two-start map, the waves a third player with no
/// start. Each wave appears where neither base is, and splits between both bases.
#[test]
fn coop_waves_split_between_both_defenders() {
    let players = vec![
        player(Faction::Eu, None, 1),
        player(Faction::Gla, None, 1),
        PlayerSetup { ai: Some(AiLevel::Onslaught), ..player(Faction::Apa, None, 0) },
    ];
    let s = MatchSetup { map: crater_ridge(), seed: 1, players, outages: true };
    let mut w = World::new(&s, rules());
    assert!(w.start(P2).is_none());
    let origin = w.onslaught_origin();
    for &start in &w.map.spawns {
        assert!(origin.distance(start) > g2_sim::Fx::from_int(200), "the waves come from far off {origin:?}");
    }
    while w.tick() <= wave_tick(1) + 30 * 2 {
        w.step();
    }
    // A unit heads at the base its destination lies nearer to: it may aim at a supply center
    // out by the pile rather than the command center.
    let toward = |p: PlayerId| {
        let other = w.map.spawns[1 - p.0 as usize];
        w.entities()
            .filter(|e| e.owner == Some(P2))
            .filter(|e| match e.order {
                Order::AttackMove { dest, .. } => dest.distance(w.map.spawns[p.0 as usize]) < dest.distance(other),
                _ => false,
            })
            .count()
    };
    assert!(toward(P0) > 0 && toward(P1) > 0, "both bases attacked: {} and {}", toward(P0), toward(P1));
    assert!(toward(P0).abs_diff(toward(P1)) <= 1, "evenly: {} and {}", toward(P0), toward(P1));
}

/// Two passive defenders are overrun by the waves; the setup records and verifies as a replay
/// (v13, teams included) with the Onslaught winning.
#[test]
fn coop_onslaught_ends_and_replays() {
    let players = vec![
        player(Faction::Gla, None, 1),
        player(Faction::Eu, None, 1),
        PlayerSetup { ai: Some(AiLevel::Onslaught), ..player(Faction::Apa, None, 0) },
    ];
    let s = MatchSetup { map: crater_ridge(), seed: 1, players, outages: true };
    let mut w = World::new(&s, rules());
    while w.winner().is_none() && w.tick() < wave_tick(WAVES) + 30 * 300 {
        w.step();
    }
    assert_eq!(w.winner(), Some(P2), "at {} s", w.tick() / 30);
    assert!(w.player(P0).defeated && w.player(P1).defeated);
    let (end, replay) = record(World::new(&s, rules()), &s, w.tick(), |_| {});
    assert_eq!(end.state_hash(), w.state_hash());
    let decoded = Replay::decode(&replay.encode()).unwrap();
    assert_eq!(decoded.players.iter().map(|p| p.team).collect::<Vec<_>>(), vec![1, 1, 0]);
    assert_eq!(decoded.check(&crater_ridge(), rules()), Ok(()));
    assert_eq!(verify_replay(&decoded, crater_ridge(), rules()), Ok(w.state_hash()));
}

/// A team changes the hash; no team at all hashes as before teams existed (the golden replay
/// guards the rest).
#[test]
fn only_teams_change_the_hash() {
    let mut s = allies();
    let with = World::new(&s, rules()).state_hash();
    for p in &mut s.players {
        p.team = 0;
    }
    assert_ne!(World::new(&s, rules()).state_hash(), with);
}
