//! The AI playing by Zero Hour's rules (`g2_rules::zero_hour`).

use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use g2_rules::zero_hour;
use g2_sim::world::Event;
use g2_sim::{AiLevel, DefId, Faction, MatchSetup, PlayerId, PlayerSetup, World, record, verify_replay};

const S: u32 = g2_sim::TICKS_PER_SECOND;
const MAPS: [&str; 3] = ["zh:Tournament Desert", "gen:Alpine Assault", "zh:Winding River"];

fn seat(faction: Faction, level: AiLevel) -> PlayerSetup {
    PlayerSetup {
        faction,
        starting_credits: zero_hour().economy.credits,
        ai: Some(level),
        general: None,
        perks: Vec::new(),
        rank: 1,
        team: 0,
    }
}

fn setup(map: &str, seats: [(Faction, AiLevel); 2]) -> MatchSetup {
    let players = seats.map(|(f, l)| seat(f, l)).to_vec();
    MatchSetup { map: g2_maps::resolve(map).unwrap(), seed: 1, players }
}

fn game(map: &str, seats: [(Faction, AiLevel); 2]) -> World {
    World::new(&setup(map, seats), zero_hour())
}

/// Runs `job` for every one of `jobs`, shared out over half the machine's cores; the results in
/// their order.
fn share<J: Sync, R: Send>(jobs: &[J], job: impl Fn(&J) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::new());
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..(cores / 2).clamp(1, jobs.len().max(1)) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Relaxed);
                    let Some(j) = jobs.get(i) else { return };
                    let r = job(j);
                    done.lock().unwrap().push((i, r));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

type Tally = std::collections::BTreeMap<String, (i64, i64)>;

fn line(w: &World, id: PlayerId) -> String {
    let p = w.player(id);
    let mut count = std::collections::BTreeMap::new();
    for e in w.entities().filter(|e| e.owner == Some(id) && e.hp > 0) {
        let name = w.rules.def(e.def).name.split_once(' ').unwrap().1;
        *count.entry(if e.is_complete() { name.to_string() } else { format!("({name})") }).or_insert(0) += 1;
    }
    let count: Vec<String> = count.iter().map(|(n, k)| format!("{n} {k}")).collect();
    format!(
        "{:?} ${} earned {} power {}/{} rank {} points {} knows {} | {}",
        p.faction,
        p.credits,
        w.stats(id).earned,
        p.power_drain,
        p.power_supply,
        w.match_rank(id),
        p.points,
        p.sciences.len(),
        count.join(", ")
    )
}

/// Each level against the one below, every pairing of sides from both starts on one map: the
/// stronger wins clearly (measured, with Alpine Assault and Winding River: Hard against Normal
/// 38 of 54 with 2 undecided, 11 of 18 here; Normal against Easy 49 of 54, 17 here).
#[test]
fn each_level_beats_the_one_below() {
    for (strong, weak, least) in [(AiLevel::Hard, AiLevel::Normal, 10), (AiLevel::Normal, AiLevel::Easy, 13)] {
        let mut jobs = Vec::new();
        for f in Faction::ALL {
            for g in Faction::ALL {
                jobs.push(([(f, strong), (g, weak)], PlayerId(0)));
                jobs.push(([(f, weak), (g, strong)], PlayerId(1)));
            }
        }
        let won = share(&jobs, |&(seats, by)| {
            let mut w = game(MAPS[0], seats);
            while w.winner().is_none() && w.tick() < 30 * 60 * S {
                w.step();
            }
            w.winner() == Some(by)
        });
        let wins = won.iter().filter(|&&w| w).count();
        assert!(wins >= least, "{strong:?} won {wins} of {} against {weak:?}", won.len());
    }
}

/// Two Hard AIs of each side: they get to every building they are after, spend their points,
/// call on what those bring, launch their superweapon, and the match replays exactly.
#[test]
fn hard_plays_the_whole_game() {
    share(&Faction::ALL, |&f| {
        let s = setup(MAPS[2], [(f, AiLevel::Hard); 2]);
        let mut seen = std::collections::BTreeSet::new();
        let (end, replay) = record(World::new(&s, zero_hour()), &s, 15 * 60 * S, |w| {
            for ev in w.events() {
                match *ev {
                    Event::Completed { def, .. } => {
                        seen.insert(format!("{:?}", w.rules.def(def).role().unwrap()));
                    }
                    Event::PowerUsed { player, slot, .. } => {
                        let p = w.power_in(player, slot).unwrap();
                        seen.insert(if p.science.is_some() { "power" } else { "launch" }.into());
                    }
                    Event::Learnt { .. } => {
                        seen.insert("science".into());
                    }
                    _ => {}
                }
            }
        });
        for what in ["Factory", "Lab", "Defense", "Superweapon", "launch", "science", "power"] {
            assert!(seen.contains(what), "{f:?} never got to {what}: {seen:?}");
        }
        assert_eq!(verify_replay(&replay, s.map.clone(), zero_hour()), Ok(end.state_hash()), "{f:?}");
    });
}

/// Prints how matches go. `LEVELS="Hard,Hard"`, `DETAIL=1` for what each side has every two
/// minutes: `cargo test -p g2-maps --test zero_hour_ai survey -- --ignored --nocapture`.
#[test]
#[ignore = "prints, doesn't check"]
fn survey() {
    let level = |s: &str| *AiLevel::ALL.iter().find(|l| l.name() == s).unwrap();
    let levels = std::env::var("LEVELS").unwrap_or("Hard,Hard".into());
    let (a, b) = levels.split_once(',').unwrap();
    let (a, b) = (level(a), level(b));
    let detail = std::env::var("DETAIL").is_ok();
    let mut jobs = Vec::new();
    for map in if detail { &MAPS[..1] } else { &MAPS } {
        for f in Faction::ALL {
            for g in Faction::ALL {
                if !detail || (f as usize + 1) % 3 == g as usize {
                    jobs.push((*map, [(f, a), (g, b)]));
                    if !detail && a != b {
                        jobs.push((*map, [(f, b), (g, a)]));
                    }
                }
            }
        }
    }
    let out = share(&jobs, |&(map, seats)| {
        let mut w = game(map, seats);
        let mut text = format!("{map}: {seats:?}");
        // By def: credits spent on it, and the price of what it shot away.
        let mut tally: Tally = Tally::new();
        let mut who = std::collections::BTreeMap::new();
        for t in 1..=30 * 60 * S {
            for e in w.entities().filter(|e| e.owner.is_some()) {
                who.insert(e.id, e.def);
            }
            w.step();
            let name = |d: DefId| w.rules.def(d).name.to_string();
            for ev in w.events() {
                match *ev {
                    Event::Produced { def, .. } | Event::Completed { def, .. } => {
                        let d = w.rules.def(def);
                        tally.entry(name(def)).or_default().0 += d.cost.credits / d.batch.max(1) as i64;
                    }
                    Event::Hit { shooter, target_def, damage, by, .. } => {
                        let from = who.get(&shooter).map_or(format!("{:?} power", w.player(by).faction), |&d| name(d));
                        let t = w.rules.def(target_def);
                        tally.entry(from).or_default().1 += t.cost.credits * 100 * damage as i64 / t.hp as i64;
                    }
                    Event::PowerUsed { player, slot, .. } => {
                        let power = w.power_in(player, slot).unwrap().name;
                        tally.entry(format!("uses of {power}")).or_default().0 += 1;
                    }
                    Event::Learnt { science, .. } => {
                        tally.entry(format!("bought {}", w.rules.science(science).name)).or_default().0 += 1;
                    }
                    Event::Rejected { reason, .. } => {
                        tally.entry(format!("refused {reason:?}")).or_default().0 += 1;
                    }
                    _ => {}
                }
            }
            let over = w.winner().is_some();
            if detail && (t.is_multiple_of(120 * S) || over) {
                for i in 0..2 {
                    text += &format!("\n {:>2}:{:02} {}", t / S / 60, t / S % 60, line(&w, PlayerId(i)));
                }
            }
            if over {
                break;
            }
        }
        let won = w.winner().map(|p| seats[p.0 as usize]);
        (format!("{text}: {won:?} at {}:{:02}", w.tick() / S / 60, w.tick() / S % 60), won, tally)
    });
    let mut wins = std::collections::BTreeMap::new();
    let mut all = Tally::new();
    for (text, won, tally) in &out {
        for (d, t) in tally {
            let a = all.entry(d.clone()).or_default();
            (a.0, a.1) = (a.0 + t.0, a.1 + t.1 / 100);
        }
        println!("{text}");
        *wins.entry(won.map(|(f, l)| format!("{f:?} {l:?}"))).or_insert(0) += 1;
    }
    for (d, (spent, shot)) in all {
        println!("{d:<28} spent {spent:>7} shot away {shot:>7} {:>5}%", shot * 100 / spent.max(1));
    }
    println!("{wins:?}");
}
