//! Onslaught: a human (here scripted or passive) against scheduled waves, through public
//! commands and the match setup only.

use g2_rules::{crater_ridge, rules};
use g2_sim::onslaught::{WAVES, next_wave, wave_size, wave_tick};
use g2_sim::world::Event;
use g2_sim::{AiLevel, Faction, MatchSetup, PlayerId, PlayerSetup, Replay, World, record, verify_replay};

const HUMAN: PlayerId = PlayerId(0);
const WAVES_PLAYER: PlayerId = PlayerId(1);

fn setup(human: Option<AiLevel>, f: [Faction; 2]) -> MatchSetup {
    let players = vec![
        PlayerSetup { faction: f[0], starting_credits: 10_000, ai: human, general: None, team: 0 },
        PlayerSetup { faction: f[1], starting_credits: 10_000, ai: Some(AiLevel::Onslaught), general: None, team: 0 },
    ];
    MatchSetup { map: crater_ridge(), seed: 1, players, outages: true }
}

/// Each wave appears on its tick with its size, all of the onslaught's faction, on open ground,
/// and nothing else of the onslaught's ever appears: it has no economy, builds nothing and its
/// credits never move.
#[test]
fn waves_appear_on_schedule_and_nothing_else_does() {
    let s = setup(None, [Faction::Eu, Faction::Apa]);
    let mut w = World::new(&s, rules());
    let start_credits = w.player(WAVES_PLAYER).credits;
    let mut seen = Vec::new();
    while w.tick() <= wave_tick(2) {
        w.step();
        let wave: Vec<_> = w
            .events()
            .iter()
            .filter_map(|e| match *e {
                Event::Produced { player, def, at } if player == WAVES_PLAYER => Some((def, at)),
                Event::Completed { player, .. } if player == WAVES_PLAYER => panic!("the onslaught built something"),
                _ => None,
            })
            .collect();
        if !wave.is_empty() {
            assert!(wave.iter().all(|&(d, at)| rules().def(d).faction == Some(Faction::Apa) && w.map.walkable(at)));
            seen.push((w.tick() - 1, wave.len() as u32));
        }
    }
    assert_eq!(seen, (0..3).map(|k| (wave_tick(k), wave_size(k))).collect::<Vec<_>>());
    assert_eq!(w.player(WAVES_PLAYER).credits, start_credits);
}

/// Left alone, the player is overrun: the waves find the base and destroy it.
#[test]
fn an_idle_player_is_overrun() {
    let s = setup(None, [Faction::Gla, Faction::Eu]);
    let mut w = World::new(&s, rules());
    while w.winner().is_none() && w.tick() < wave_tick(WAVES) + 30 * 300 {
        w.step();
    }
    assert_eq!(w.winner(), Some(WAVES_PLAYER), "at {} s", w.tick() / 30);
    assert!(w.player(HUMAN).defeated);
}

/// A `Hard` AI in the player's seat, every pairing of sides on Crater Ridge: every match ends,
/// with the onslaught beaten only once its last wave is out and gone, and replays exactly.
#[test]
fn the_waves_end_one_way_or_the_other_and_replay_exactly() {
    for f0 in Faction::ALL {
        for f1 in Faction::ALL {
            let s = setup(Some(AiLevel::Hard), [f0, f1]);
            let mut w = World::new(&s, rules());
            while w.winner().is_none() && w.tick() < wave_tick(WAVES) + 30 * 600 {
                w.step();
            }
            match w.winner() {
                Some(HUMAN) => assert!(next_wave(w.tick()).is_none(), "{f0:?}/{f1:?}: beaten before its last wave"),
                Some(WAVES_PLAYER) => {}
                other => panic!("{f0:?}/{f1:?}: no result ({other:?}) at {} s", w.tick() / 30),
            }
            let (end, replay) = record(World::new(&s, rules()), &s, w.tick(), |_| {});
            assert_eq!(end.state_hash(), w.state_hash());
            let decoded = Replay::decode(&replay.encode()).unwrap();
            assert_eq!(decoded.players[1].ai, Some(AiLevel::Onslaught));
            assert_eq!(verify_replay(&decoded, crater_ridge(), rules()), Ok(w.state_hash()), "{f0:?}/{f1:?}");
        }
    }
}

/// A wave is made of what fights: an unarmed specialist would sit hidden for good, and the match
/// would never end.
#[test]
fn every_unit_of_a_wave_is_armed() {
    for f in Faction::ALL {
        let mut w = World::new(&setup(None, [Faction::Eu, f]), rules());
        let mut seen = 0;
        while w.winner().is_none() && w.tick() < wave_tick(WAVES) {
            w.step();
            for e in w.events() {
                if let Event::Produced { player: WAVES_PLAYER, def, .. } = *e {
                    let d = rules().def(def);
                    assert!(d.weapon().is_some() && !d.unique && d.science.is_none(), "{}", d.name);
                    seen += 1;
                }
            }
        }
        assert!(seen > 0);
    }
}
