//! The AI's levels against each other, what they get to, and the four sides' balance.

use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use g2_rules::rules;
use g2_sim::world::Event;
use g2_sim::{AiLevel, DefId, Faction, MatchSetup, PlayerId, PlayerSetup, World, record, verify_replay};

const S: u32 = g2_sim::TICKS_PER_SECOND;
const MAPS: [&str; 3] = ["zh:Tournament Desert", "gen:Alpine Assault", "zh:Winding River"];

fn seat(faction: Faction, level: AiLevel) -> PlayerSetup {
    PlayerSetup { faction, starting_credits: g2_sim::defs::START_CREDITS, ai: Some(level), general: None, team: 0 }
}

fn setup(map: &str, seats: [(Faction, AiLevel); 2]) -> MatchSetup {
    let players = seats.map(|(f, l)| seat(f, l)).to_vec();
    MatchSetup { map: g2_maps::resolve(map).unwrap(), seed: 1, players, outages: true }
}

fn game(map: &str, seats: [(Faction, AiLevel); 2]) -> World {
    World::new(&setup(map, seats), rules())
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

/// By def: credits spent on it, and the price of what it shot away.
type Tally = std::collections::BTreeMap<String, (i64, i64)>;

#[derive(Default)]
struct Tallies {
    of: Tally,
    who: std::collections::BTreeMap<g2_sim::EntityId, DefId>,
}

impl Tallies {
    /// Steps the match and counts what happened.
    fn step(&mut self, w: &mut World) {
        for e in w.entities().filter(|e| e.owner.is_some()) {
            self.who.insert(e.id, e.def);
        }
        w.step();
        let (who, tally) = (&self.who, &mut self.of);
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
                    let worth = t.cost.credits / t.batch.max(1) as i64 * 100 * damage as i64 / t.hp as i64;
                    tally.entry(from).or_default().1 += worth;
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
    }
}

fn line(w: &World, id: PlayerId) -> String {
    let p = w.player(id);
    let mut count = std::collections::BTreeMap::new();
    for e in w.entities().filter(|e| e.owner == Some(id) && e.hp > 0) {
        let name = w.rules.def(e.def).name.split_once(' ').map_or("house", |n| n.1);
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
/// stronger wins clearly (measured: Hard against Normal 19 of 32, Normal against Easy all 32).
#[test]
fn each_level_beats_the_one_below() {
    for (strong, weak, least) in [(AiLevel::Hard, AiLevel::Normal, 18), (AiLevel::Normal, AiLevel::Easy, 23)] {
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

/// Against a player who builds nothing, Easy and Normal hold their first attack until their
/// pace allows it, and Easy keeps its army small: measured on Crater Ridge, nothing has come from
/// Easy after six minutes (its first teams leave at seven), the first hit lands at 277-310 s from
/// Normal as from Hard, and at 6:00
/// Easy has 3 or 4 armed units, Normal 19-21 and Hard, whose waves are at it, 12-29.
#[test]
fn easy_and_normal_give_a_new_player_time() {
    let r = rules();
    for level in [AiLevel::Easy, AiLevel::Normal, AiLevel::Hard] {
        for f in Faction::ALL {
            let s = MatchSetup {
                map: g2_rules::crater_ridge(),
                seed: 1,
                players: vec![
                    PlayerSetup { ai: None, ..seat(Faction::Eu, level) },
                    PlayerSetup { team: 1, ..seat(f, level) },
                ],
                outages: true,
            };
            let mut w = World::new(&s, r);
            let mut first_hit = None;
            while w.tick() < 30 * 60 * 6 {
                w.step();
                let hit_ours = w.events().iter().any(|e| matches!(*e, Event::Hit { victim: Some(PlayerId(0)), .. }));
                if hit_ours && first_hit.is_none() {
                    first_hit = Some(w.tick());
                }
            }
            let army = w
                .entities()
                .filter(|e| e.owner == Some(PlayerId(1)) && r.def(e.def).is_unit() && r.def(e.def).weapon().is_some())
                .count();
            println!("{level:?} {f:?}: {army} armed, first hit {first_hit:?}");
            let pace = level.pace();
            assert!(
                first_hit.is_none_or(|t| t >= pace.first_attack),
                "{level:?} {f:?} hit us at {first_hit:?}, before its first attack at {}",
                pace.first_attack
            );
            match level {
                AiLevel::Easy => assert!(army <= 6, "{f:?} Easy has {army} armed units at 6:00"),
                AiLevel::Normal => assert!(army <= 32, "{f:?} Normal has {army} armed units at 6:00"),
                _ => assert!(army >= 9 && first_hit.is_some(), "{f:?} Hard: {army} units, first hit {first_hit:?}"),
            }
        }
    }
}

/// Mirage hides its base before long, and whom its hidden guns hit brings somebody along who
/// finds them.
#[test]
fn hard_hides_and_finds_what_hides() {
    let r = rules();
    let mirage = g2_sim::defs::GeneralId(r.generals.iter().position(|g| g.name == "Mirage").unwrap() as u16);
    let netting = r.upgrades.iter().position(|u| u.name == "Camouflage Netting").unwrap() as u16;
    let seen = share(&Faction::ALL, |&f| {
        // Far enough apart that it gets that old.
        let mut s = setup(MAPS[2], [(Faction::Gla, AiLevel::Hard), (f, AiLevel::Hard)]);
        s.players[0].general = Some(mirage);
        let mut w = World::new(&s, r);
        let (mut hid, mut found) = (None, false);
        while w.winner().is_none() && w.tick() < 20 * 60 * S {
            w.step();
            if hid.is_none() && w.player(PlayerId(0)).upgrades.contains(&g2_sim::defs::UpgradeId(netting)) {
                hid = Some(w.tick() / S);
            }
            found |= w.entities().any(|e| {
                let finds = r.def(e.def).detection > g2_sim::Fx::ZERO;
                e.owner == Some(PlayerId(1)) && finds && matches!(e.order, g2_sim::Order::Guard { ward: Some(_), .. })
            });
        }
        (hid, found)
    });
    assert!(seen.iter().all(|s| s.0.is_some_and(|t| t < 10 * 60)), "{seen:?}");
    assert!(seen.iter().filter(|s| s.1).count() >= 2, "{seen:?}");
}

/// The Onslaught's waves are a real threat that can be held: a Hard AI of every side against
/// every side's waves (measured: 13 of 16 held).
#[test]
fn hard_holds_some_onslaughts() {
    let pairs: Vec<_> = Faction::ALL.iter().flat_map(|&f| Faction::ALL.map(|g| (f, g))).collect();
    let held = share(&pairs, |&(f, g)| {
        let mut w = game("zh:Winter Wolf", [(f, AiLevel::Hard), (g, AiLevel::Onslaught)]);
        while w.winner().is_none() && w.tick() < 30 * 60 * S {
            w.step();
        }
        w.winner().expect("a match without end") == PlayerId(0)
    });
    let held = held.iter().filter(|&&h| h).count();
    assert!((4..=14).contains(&held), "held {held} of 16");
}

/// Two Hard AIs of each side on three maps: between them they get to every building they are after,
/// spend their points, call on what those bring and launch their superweapon, and each match
/// replays exactly.
#[test]
fn hard_plays_the_whole_game() {
    // A long way apart: the matches last until a superweapon is charged.
    let maps = ["zh:Killing Fields", "gen:Heartland Shield", "zh:Winding River"];
    let jobs: Vec<_> = Faction::ALL.into_iter().flat_map(|f| maps.map(|m| (f, m))).collect();
    let seen = share(&jobs, |&(f, map)| {
        let s = setup(map, [(f, AiLevel::Hard); 2]);
        let mut seen = std::collections::BTreeSet::new();
        let (end, replay) = record(World::new(&s, rules()), &s, 20 * 60 * S, |w| {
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
        assert_eq!(verify_replay(&replay, s.map.clone(), rules()), Ok(end.state_hash()), "{f:?}");
        seen
    });
    for (f, seen) in Faction::ALL.iter().zip(seen.chunks(maps.len())) {
        for what in ["Factory", "Lab", "Defense", "Superweapon", "launch", "science", "power"] {
            assert!(seen.iter().any(|s| s.contains(what)), "{f:?} never got to {what}: {seen:?}");
        }
    }
}

/// Hard uses what only the AntiOrcCoalition has, and the APA the Shadow Tank it has against it: a
/// match on each of nine maps against each other side, as a Beekeeper and a Tractor meet over an empty
/// vehicle in one match of some twenty.
#[test]
fn hard_plays_the_drones_side() {
    use g2_rules::ids::*;
    let others = [Faction::Eu, Faction::Apa, Faction::Gla];
    let more = ["zh:Bitter Winter", "zh:Leipzig Lowlands", "gen:Final Crusade"];
    let more = more.into_iter().chain(["gen:Heartland Shield", "gen:Desert Fury", "gen:Winter Wolf"]);
    let maps: Vec<&str> = MAPS.into_iter().chain(more).collect();
    let jobs: Vec<_> = others.iter().flat_map(|&f| maps.iter().map(move |&m| (f, m))).collect();
    let seen = share(&jobs, |&(f, map)| {
        let mut w = game(map, [(Faction::Aoc, AiLevel::Hard), (f, AiLevel::Hard)]);
        let me = PlayerId(0);
        let mut seen = std::collections::BTreeSet::new();
        let mut abandoned = std::collections::BTreeSet::new();
        while w.winner().is_none() && w.tick() < 25 * 60 * S {
            w.step();
            if !w.bugs().is_empty() {
                seen.insert("a bug");
            }
            for e in w.entities() {
                if w.crewless(e.id) {
                    abandoned.insert(e.id);
                }
                let what = match e.def {
                    _ if e.owner == Some(me) && abandoned.contains(&e.id) => "a vehicle towed",
                    AOC_DELIVERY if e.disguise.is_some() => "a disguise",
                    AOC_SWATTER if e.order.target().is_some() => "a Swatter sent",
                    AOC_TORPEDO if matches!(e.order, g2_sim::Order::Attack { .. }) => "a Torpedo sent",
                    AOC_EAVESDROPPER => "an Eavesdropper",
                    APA_SHADOW => "a Shadow Tank",
                    _ => continue,
                };
                seen.insert(what);
            }
            if w.mines().iter().any(|m| m.owner == me) {
                seen.insert("mines");
            }
        }
        seen
    });
    for ((f, m), s) in jobs.iter().zip(&seen) {
        println!("{f:?} {m}: {s:?}");
    }
    let tricks = ["a bug", "a vehicle towed", "a disguise", "a Swatter sent", "a Torpedo sent", "mines"];
    for what in tricks.into_iter().chain(["an Eavesdropper", "a Shadow Tank"]) {
        assert!(seen.iter().any(|s| s.contains(what)), "never {what}: {seen:?}");
    }
}

/// A Hard AI under each general against its own side without one: it trains and builds the
/// general's own, researches what is theirs, nothing it orders is out of reach, and the match
/// replays exactly.
#[test]
fn hard_plays_every_general() {
    let r = rules();
    let generals: Vec<_> = (0..r.generals.len() as u16).map(g2_sim::GeneralId).collect();
    let lacking = share(&generals, |&g| {
        let mut s = setup(MAPS[0], [(r.general(g).faction, AiLevel::Hard); 2]);
        s.players[0].general = Some(g);
        let mut made = std::collections::BTreeSet::new();
        let mut upgrades = 0;
        let (end, replay) = record(World::new(&s, r), &s, 15 * 60 * S, |w| {
            for ev in w.events() {
                match *ev {
                    Event::Produced { player: PlayerId(0), def, .. }
                    | Event::Completed { player: PlayerId(0), def, .. } => {
                        assert!(!r.general(g).changes.iter().any(|c| c.0 == def), "the side's {}", r.def(def).name);
                        assert!(!r.general(g).without.contains(&def), "{}", r.def(def).name);
                        made.insert(def);
                    }
                    Event::Researched { player: PlayerId(0), .. } => upgrades += 1,
                    _ => {}
                }
            }
        });
        assert_eq!(verify_replay(&replay, s.map.clone(), r), Ok(end.state_hash()), "{}", r.general(g).name);
        let own = made.iter().filter(|&&d| r.def(d).like.is_some()).count();
        (own < 3).then(|| format!("{}: {own} of their own, {upgrades} upgrades", r.general(g).name))
    });
    let lacking: Vec<String> = lacking.into_iter().flatten().collect();
    assert!(lacking.is_empty(), "{}", lacking.join("\n"));
}

/// Prints how matches go. `LEVELS="Hard,Hard"`, `DETAIL=1` for what each side has every two
/// minutes: `cargo test -p g2-maps --test ai_balance survey -- --ignored --nocapture`.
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
                if !detail || (f as usize + 1) % Faction::ALL.len() == g as usize {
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
        let mut tally = Tallies::default();
        for t in 1..=30 * 60 * S {
            tally.step(&mut w);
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
        (format!("{text}: {won:?} at {}:{:02}", w.tick() / S / 60, w.tick() / S % 60), won, tally.of)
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

/// How even the sides are (measured, `EVERY=1`, 198 matches, "Balance" in
/// docs/ZERO_HOUR.md): each against each other, equal levels, from both starts of
/// many two-player maps. `LEVEL=Hard`, `EVERY=4` for every fourth map, `PAIR=Eu-Apa`, `Apa-Gla`,
/// `Gla-Eu`, `Aoc-Eu`, `Aoc-Apa` or `Aoc-Gla` for just one, `PAIR=Aoc` for its three, `EXTRA=100` for other matches (more money to
/// start with; the seed changes next to nothing), `TALLY=1` for what each unit shot away,
/// `G2_RULES_DIR` for figures to try:
/// `cargo test -p g2-maps --test ai_balance balance -- --ignored --nocapture`.
#[test]
#[ignore = "prints, doesn't check"]
fn balance() {
    let var = |name: &str, or: &str| std::env::var(name).unwrap_or(or.into());
    let level = *AiLevel::ALL.iter().find(|l| l.name() == var("LEVEL", "Hard")).unwrap();
    let maps = g2_maps::skirmish_maps(&g2_maps::vendored_root()).into_iter().filter(|m| m.starts == 2);
    let maps: Vec<String> = maps.step_by(var("EVERY", "4").parse().unwrap()).map(|m| m.name).collect();
    let (only, extra) = (var("PAIR", ""), var("EXTRA", "0").parse::<i64>().unwrap());
    let mut jobs = Vec::new();
    for map in &maps {
        for (a, b) in [(0, 1), (1, 2), (2, 0), (3, 0), (3, 1), (3, 2)] {
            let (a, b) = (Faction::ALL[a], Faction::ALL[b]);
            if !format!("{a:?}-{b:?}").contains(&only) {
                continue;
            }
            jobs.extend([(map, [a, b]), (map, [b, a])]);
        }
    }
    let out = share(&jobs, |&(map, sides)| {
        let mut s = setup(map, sides.map(|f| (f, level)));
        s.players.iter_mut().for_each(|p| p.starting_credits += extra);
        let mut w = World::new(&s, rules());
        let mut tally = Tallies::default();
        // Every two minutes, per side: earned so far, and the price of its army.
        let mut course: Vec<[[i64; 2]; 2]> = Vec::new();
        while w.winner().is_none() && w.tick() < 30 * 60 * S {
            tally.step(&mut w);
            if w.tick().is_multiple_of(120 * S) {
                course.push([0, 1].map(|i| {
                    let id = PlayerId(i);
                    let army = w.entities().filter(|e| e.owner == Some(id)).map(|e| w.rules.def(e.def));
                    let army = army.filter(|d| d.is_unit() && d.weapon().is_some());
                    [w.stats(id).earned, army.map(|d| d.cost.credits / d.batch.max(1) as i64).sum()]
                }));
            }
        }
        (w.winner().map(|p| p.0 as usize), w.tick(), course, tally.of)
    });
    // Over the matches still going: a side's average income and army.
    for minute in 0..6 {
        let mut line = format!("{:>2}:00", minute * 2 + 2);
        for f in Faction::ALL {
            let at = |c: usize| {
                let all = jobs.iter().zip(&out).flat_map(|((_, sides), o)| {
                    (0..2).filter(|&i| sides[i] == f).filter_map(move |i| o.2.get(minute).map(|m| m[i][c]))
                });
                let all: Vec<i64> = all.collect();
                all.iter().sum::<i64>() / all.len().max(1) as i64
            };
            line += &format!("  {f:?} earned {:>6} army {:>6}", at(0), at(1));
        }
        println!("{line}");
    }
    // Per pairing: wins of the first, of the second, undecided.
    let mut table = std::collections::BTreeMap::<String, [u32; 3]>::new();
    let mut total = std::collections::BTreeMap::<String, [u32; 2]>::new();
    let mut lengths: Vec<u32> = Vec::new();
    for ((map, sides), (won, ticks, ..)) in jobs.iter().zip(&out) {
        let mut names = sides.map(|f| format!("{f:?}"));
        let winner = won.map(|i| names[i].clone());
        names.sort();
        let row = table.entry(format!("{} - {}", names[0], names[1])).or_default();
        row[winner.as_ref().map_or(2, |w| usize::from(*w == names[1]))] += 1;
        for n in names {
            let t = total.entry(n.clone()).or_default();
            t[0] += u32::from(winner.as_ref() == Some(&n));
            t[1] += u32::from(winner.is_some());
        }
        lengths.push(ticks / S);
        if !var("DETAIL", "").is_empty() {
            println!("{map} {sides:?} {winner:?} {}:{:02}", ticks / S / 60, ticks / S % 60);
        }
    }
    lengths.sort();
    for (pair, r) in table {
        println!("{pair}: {}-{}, {} undecided", r[0], r[1], r[2]);
    }
    let share: Vec<String> = total.iter().map(|(n, t)| format!("{n} {}%", t[0] * 100 / t[1].max(1))).collect();
    println!(
        "{} matches on {} maps, median {} s: {}",
        jobs.len(),
        maps.len(),
        lengths[lengths.len() / 2],
        share.join(", ")
    );
    if !var("TALLY", "").is_empty() {
        let mut all = Tally::new();
        for (d, t) in out.iter().flat_map(|o| &o.3) {
            let a = all.entry(d.clone()).or_default();
            (a.0, a.1) = (a.0 + t.0, a.1 + t.1 / 100);
        }
        for (d, (spent, shot)) in all {
            println!("{d:<28} spent {spent:>7} shot away {shot:>7} {:>5}%", shot * 100 / spent.max(1));
        }
    }
}

/// What the AntiOrcCoalition's drones come to in Hard's hands against each other side, two seeds
/// and both starts on three maps: `cargo test --release -p g2-maps --test ai_balance drones -- --ignored --nocapture`.
#[test]
#[ignore = "prints, doesn't check"]
fn drones() {
    use g2_rules::ids::{AOC_CRUISE_MISSILE, AOC_FPV};
    let mut jobs = Vec::new();
    for f in Faction::ALL.into_iter().filter(|&f| f != Faction::Aoc) {
        for map in MAPS {
            for seed in [2, 3] {
                jobs.extend([(f, map, seed, 0), (f, map, seed, 1)]);
            }
        }
    }
    let seen = share(&jobs, |&(f, map, seed, at)| {
        let mut seats = [(f, AiLevel::Hard); 2];
        seats[at].0 = Faction::Aoc;
        let mut s = setup(map, seats);
        s.seed = seed;
        let mut w = World::new(&s, rules());
        let me = PlayerId(at as u8);
        let mut flown = std::collections::BTreeSet::new();
        let (mut arrived, mut down, mut hung, mut harm, mut all, mut most) = (0, 0, 0, 0i64, 0i64, 0);
        while w.winner().is_none() && w.tick() < 30 * 60 * S {
            w.step();
            let up: Vec<_> = w.entities().filter(|e| e.sent.is_some() && e.hp > 0).map(|e| e.id).collect();
            most = most.max(up.len());
            hung += if w.link_down() { up.len() } else { 0 };
            flown.extend(up);
            for e in w.events() {
                match *e {
                    Event::Struck { def, .. } if rules().def(def).weapon().is_some_and(|w| w.sends.is_some()) => {
                        arrived += 1
                    }
                    Event::Hit { target_def, killed: true, .. }
                        if [AOC_FPV, AOC_CRUISE_MISSILE].contains(&target_def) =>
                    {
                        down += 1
                    }
                    Event::Hit { shooter, damage, by, victim, .. } if by == me && victim != Some(me) => {
                        all += i64::from(damage);
                        let shooter = w.entity(shooter).and_then(|e| rules().def(e.def).weapon());
                        harm += if shooter.is_some_and(|w| w.sends.is_some()) { i64::from(damage) } else { 0 };
                    }
                    _ => {}
                }
            }
        }
        (w.winner().map(|p| p == me), w.tick() / S, [flown.len(), arrived, down, hung / S as usize, most], [harm, all])
    });
    for f in Faction::ALL.into_iter().filter(|&f| f != Faction::Aoc) {
        let of: Vec<_> = jobs.iter().zip(&seen).filter(|(j, _)| j.0 == f).map(|(_, s)| s).collect();
        let sum = |k: usize| of.iter().map(|s| s.2[k]).sum::<usize>();
        let [harm, all] = [0, 1].map(|k| of.iter().map(|s| s.3[k]).sum::<i64>());
        println!(
            "against {f:?}: won {}, lost {}, open {}; {} flown, {} arrived, {} shot down, {} drone-seconds hung, at most {} up; {}% of all harm",
            of.iter().filter(|s| s.0 == Some(true)).count(),
            of.iter().filter(|s| s.0 == Some(false)).count(),
            of.iter().filter(|s| s.0.is_none()).count(),
            sum(0),
            sum(1),
            sum(2),
            sum(3),
            of.iter().map(|s| s.2[4]).max().unwrap(),
            harm * 100 / all.max(1),
        );
    }
}
