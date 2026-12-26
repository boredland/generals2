//! Match statistics: running totals that must agree with what actually happened.

use g2_rules::{crater_ridge, rules};
use g2_sim::{AiLevel, Faction, MatchSetup, PlayerId, PlayerSetup, World, world::Event};

/// Three AIs on a 4-start map, played out to one survivor while every event is tallied
/// independently. The stats must match the tallies, credits must balance, and every player but
/// the winner must be recorded as defeated on the tick its assets went.
#[test]
fn stats_agree_with_the_match() {
    for (map, factions) in [
        (crater_ridge(), vec![Faction::Eu, Faction::Gla]),
        (g2_maps::resolve("gen:Tournament Tundra").unwrap(), vec![Faction::Apa, Faction::Gla, Faction::Eu]),
    ] {
        let n = factions.len();
        let setup = MatchSetup {
            map,
            seed: 1,
            players: factions
                .iter()
                .enumerate()
                .map(|(i, &faction)| PlayerSetup {
                    faction,
                    starting_credits: 10_000,
                    ai: Some(if i == 0 { AiLevel::Hard } else { AiLevel::Easy }),
                    general: None,
                    team: 0,
                })
                .collect(),
        };
        let name = setup.map.name.clone();
        let mut w = World::new(&setup, rules());
        let owner_of: std::collections::BTreeMap<g2_sim::EntityId, PlayerId> =
            w.entities().filter_map(|e| Some((e.id, e.owner?))).collect();
        let mut owner_of = owner_of;
        let (mut sold, mut stolen) = (vec![0i64; n], vec![0i64; n]);
        let (mut earned, mut kills, mut lost, mut gone) = (vec![0i64; n], vec![0u32; n], vec![0u32; n], vec![None; n]);
        // Units inside a building or vehicle as of the last tick; and losses that are no kill:
        // those that died with it, and those of a side's own doing.
        let (mut inside, mut no_kill) = (Vec::new(), 0u32);
        let mut seen_units = vec![0u32; n];
        let mut seen: std::collections::BTreeSet<g2_sim::EntityId> = w.entities().map(|e| e.id).collect();
        while w.winner().is_none() && w.tick() < 30 * 60 * 30 {
            let before: Vec<i64> = w.players().iter().map(|p| p.credits).collect();
            w.step();
            for e in w.events() {
                match *e {
                    Event::Delivered { player, credits, .. } => earned[player.0 as usize] += credits,
                    Event::PowerUsed { player, slot, at, .. } => {
                        // What a hacker takes is the thief's earnings, but nothing the victim spent.
                        if let g2_sim::defs::PowerKind::CashHack { credits } = w.power_in(player, slot).unwrap().kind {
                            let near = w.entities().filter(|e| e.owner.is_some_and(|o| o != player));
                            let victim = near.min_by_key(|e| e.pos.distance(at)).unwrap().owner.unwrap();
                            stolen[victim.0 as usize] += credits.min(before[victim.0 as usize]);
                        }
                    }
                    Event::Sold { player, credits, .. } => sold[player.0 as usize] += credits,
                    Event::Hit { shooter, target, killed: true, target_def, by, victim, .. } => {
                        // One that rolled out into its death was never there between two ticks.
                        let d = rules().def(target_def);
                        if seen.insert(target) && d.is_unit() && !d.is_support_jet() {
                            seen_units[victim.unwrap().0 as usize] += 1;
                        }
                        // One caught in a blast of its own side's is no one's kill.
                        let own = victim == Some(by);
                        no_kill += own as u32;
                        if let Some(&by) = owner_of.get(&shooter).filter(|_| !own) {
                            kills[by.0 as usize] += 1;
                        }
                        lost[victim.unwrap().0 as usize] += 1;
                        for &(_, o) in inside.iter().filter(|&&(c, _)| c == target) {
                            lost[o] += 1;
                            no_kill += 1;
                        }
                    }
                    _ => {}
                }
            }
            inside = w.entities().filter_map(|e| Some((e.inside?, e.owner?.0 as usize))).collect();
            for e in w.entities() {
                if seen.insert(e.id) {
                    let o = e.owner.unwrap();
                    // A support power's jets are launched, not built.
                    if rules().def(e.def).is_unit() && !rules().def(e.def).is_support_jet() {
                        seen_units[o.0 as usize] += 1;
                    }
                }
                // A civilian building belongs to whoever garrisons it.
                if let Some(o) = e.owner {
                    owner_of.insert(e.id, o);
                }
            }
            for (p, g) in gone.iter_mut().enumerate() {
                if g.is_none() && w.player(PlayerId(p as u8)).defeated {
                    *g = Some(w.tick() - 1);
                }
            }
        }
        let winner = w.winner().unwrap_or_else(|| panic!("{name}: no winner"));
        for p in 0..n {
            let id = PlayerId(p as u8);
            let s = w.stats(id);
            // Derricks pay too, so deliveries are a lower bound on earnings.
            assert!(
                s.earned >= earned[p] && earned[p] > 0,
                "{name} p{p}: earned {} vs delivered {}",
                s.earned,
                earned[p]
            );
            assert_eq!(
                w.player(id).credits,
                10_000 + s.earned + sold[p] - stolen[p] - s.spent,
                "{name} p{p}: credits don't balance"
            );
            assert_eq!(s.units_built, seen_units[p], "{name} p{p}: units built");
            assert_eq!(s.units_lost + s.buildings_lost, lost[p], "{name} p{p}: losses");
            assert!(s.kills >= kills[p], "{name} p{p}: kills {} vs tallied {}", s.kills, kills[p]);
            assert!(s.buildings_built >= 1, "{name} p{p}: built nothing");
            assert_eq!(s.defeated_at, gone[p], "{name} p{p}: defeat tick");
            assert_eq!(s.defeated_at.is_none(), id == winner, "{name} p{p}");
        }
        let total_kills: u32 = (0..n).map(|p| w.stats(PlayerId(p as u8)).kills).sum();
        assert_eq!(total_kills + no_kill, lost.iter().sum::<u32>(), "{name}: every other loss is someone's kill");
    }
}
