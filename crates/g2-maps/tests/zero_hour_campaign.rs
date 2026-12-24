//! The campaign under Zero Hour's rules (`campaign.rs` tests the older rules' one): every
//! mission valid on its map, its bases powered, and won by the `Normal` AI in the player's seat
//! on Easy and Normal.

use g2_sim::defs::Rules;
use g2_sim::mission::{Action, Difficulty, Goal};
use g2_sim::{AiLevel, World};

const S: u32 = g2_sim::TICKS_PER_SECOND;

/// Zero Hour's rules, chosen first so the built-in map is the one they are played on.
fn rules() -> &'static Rules {
    g2_rules::play_by(g2_rules::zero_hour());
    g2_rules::played()
}

/// Whether the player wins mission `key` at `d` with the `Normal` AI in their seat, and the
/// second it ends (30 minutes at most).
fn play(key: &str, d: Difficulty) -> (Option<bool>, u32) {
    let r = rules();
    let id = r.find_mission(key).unwrap();
    let m = r.mission(id);
    let s = m.setup(r, g2_maps::resolve(m.map).unwrap(), 1, Some(AiLevel::Normal));
    let mut w = World::with_mission(&s, r, id, d);
    while w.winner().is_none() && w.tick() < 30 * 60 * S {
        w.step();
    }
    let run = w.mission().unwrap();
    assert!(run.fired.iter().any(|&f| f > 0), "{key}: its triggers fire");
    (run.result, w.tick() / S)
}

/// As `the_campaign_is_valid`, and no side starts short of power.
#[test]
fn the_campaign_is_valid_and_powered() {
    let r = rules();
    let old: Vec<_> = g2_rules::rules().missions.iter().map(|m| (m.key, m.name, m.map)).collect();
    assert_eq!(r.missions.iter().map(|m| (m.key, m.name, m.map)).collect::<Vec<_>>(), old);
    let mut wrong = Vec::new();
    for m in r.missions {
        let map = g2_maps::resolve(m.map).unwrap();
        wrong.extend(g2_sim::mission::validate(r, m, &map).err());
        let s = m.setup(r, map, 1, None);
        let w = World::with_mission(&s, r, r.find_mission(m.key).unwrap(), Difficulty::Normal);
        for (i, p) in w.players().iter().enumerate() {
            if p.power_drain > p.power_supply {
                wrong.push(format!("{}: seat {i} has {} power for {}", m.name, p.power_supply, p.power_drain));
            }
        }
        assert!(!m.triggers.iter().flat_map(|t| t.then).any(|a| matches!(a, Action::Say(""))));
        assert!(m.objectives.iter().any(|o| !matches!(o.goal, Goal::Protect { .. })));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The `Normal` AI in the player's seat wins every mission on Easy and Normal; Hard is played
/// and reported, not required. The missions are fixed (no randomness), so so are these results.
#[test]
fn the_normal_ai_wins_every_mission() {
    let runs: Vec<_> = rules()
        .missions
        .iter()
        .flat_map(|m| Difficulty::ALL.map(|d| (m.key, d, std::thread::spawn(move || play(m.key, d)))))
        .collect();
    let mut lost = Vec::new();
    for (key, d, run) in runs {
        let (result, secs) = run.join().unwrap();
        println!("{key} on {}: {result:?} at {}:{:02}", d.name(), secs / 60, secs % 60);
        if d != Difficulty::Hard && result != Some(true) {
            lost.push(format!("{key} on {}", d.name()));
        }
    }
    assert!(lost.is_empty(), "not won: {}", lost.join(", "));
}
