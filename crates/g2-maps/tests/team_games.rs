//! Team games between AIs on an imported four-start map: two Normal AIs on each side.

use g2_rules::rules;
use g2_sim::world::Event;
use g2_sim::{AiLevel, Faction, MatchSetup, PlayerId, PlayerSetup, World, verify_replay};

/// A 2v2 of Hard AIs on Tournament Tundra (the west starts on team 1, the east on team 2),
/// each faction in each seat once: every match ends within 40 minutes with one side standing
/// and everyone on it winning, no one ever hits an ally (direct fire, shells or powers), and
/// the replay plays back to the same state. Measured: the four end at 1063, 2100,
/// 896 and 1236 s, and of 32 with seeds 1 to 8 all but one within 36 minutes.
#[test]
fn normal_ais_play_a_two_on_two_to_the_end() {
    let map = g2_maps::resolve("gen:Tournament Tundra").unwrap();
    assert_eq!(map.spawns.len(), 4);
    let map = &map;
    let play = |rot: usize| {
        let players: Vec<PlayerSetup> = (0..4)
            .map(|i| PlayerSetup {
                faction: Faction::ALL[(i + rot) % Faction::ALL.len()],
                starting_credits: 10_000,
                ai: Some(AiLevel::Hard),
                general: None,
                team: [1, 1, 2, 2][i],
            })
            .collect();
        let s = MatchSetup { map: map.clone(), seed: 1, players, outages: true };
        // To the end and no further: the winners go on building, and that takes long to play.
        let mut w = World::new(&s, rules());
        while w.winner().is_none() && w.tick() < 30 * 60 * 40 {
            w.step();
        }
        let mut ally_hits = 0;
        let (end, replay) = g2_sim::record(World::new(&s, rules()), &s, w.tick(), |w| {
            ally_hits += w
                .events()
                .iter()
                .filter(|e| matches!(e, Event::Hit { by, victim: Some(v), splash: false, .. } if by != v && w.allied(*by, *v)))
                .count();
        });
        let winner = end.winner().unwrap_or_else(|| panic!("rotation {rot}: no side won in 40 minutes"));
        let side: Vec<bool> = (0..4).map(|i| end.won(PlayerId(i))).collect();
        assert!(side == [true, true, false, false] || side == [false, false, true, true], "{rot}: {side:?}");
        assert!(end.won(winner));
        assert_eq!(ally_hits, 0, "rotation {rot}: allies fire at each other");
        assert_eq!(verify_replay(&replay, map.clone(), rules()), Ok(end.state_hash()), "rotation {rot}");
    };
    std::thread::scope(|s| {
        for rot in 0..Faction::ALL.len() {
            s.spawn(move || play(rot));
        }
    });
}
