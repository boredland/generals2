//! The skirmish's Easy opponent, which plays by Zero Hour's teams (`opponent.toml`).

use std::collections::{BTreeMap, BTreeSet};

use g2_rules::{crater_ridge, rules};
use g2_sim::defs::GeneralId;
use g2_sim::world::Event;
use g2_sim::{AiLevel, DefId, Faction, MatchSetup, PlayerId, PlayerSetup, Rules, World};

const S: u32 = g2_sim::TICKS_PER_SECOND;
const US: PlayerId = PlayerId(0);
const EASY: PlayerId = PlayerId(1);

/// Every side and general an Easy opponent may play.
fn sides() -> Vec<(Faction, Option<GeneralId>)> {
    let generals = rules().generals.iter().enumerate().map(|(i, g)| (g.faction, Some(GeneralId(i as u16))));
    Faction::ALL.into_iter().map(|f| (f, None)).chain(generals).collect()
}

/// We play the EU, `ai` or nobody, against Easy.
fn setup((faction, general): (Faction, Option<GeneralId>), ai: Option<AiLevel>) -> MatchSetup {
    let seat = |faction, ai, general| PlayerSetup { faction, starting_credits: 10_000, ai, general, team: 0 };
    MatchSetup {
        map: crater_ridge(),
        seed: 1,
        players: vec![seat(Faction::Eu, ai, None), seat(faction, Some(AiLevel::Easy), general)],
        outages: true,
    }
}

fn armed(w: &World, r: &Rules) -> BTreeMap<DefId, u32> {
    let mut count = BTreeMap::new();
    for e in w.entities().filter(|e| e.owner == Some(EASY) && e.inside.is_none()) {
        let d = r.def(e.def);
        if d.is_unit() && d.weapon().is_some() {
            *count.entry(r.kind(e.def)).or_insert(0) += 1;
        }
    }
    count
}

/// Whoever plays, has its teams' units to train without buying a science first, and one team is
/// up by the first signal.
#[test]
fn every_side_can_train_its_teams() {
    let r = rules();
    for (f, g) in sides() {
        let teams = r.easy_teams(f, g).unwrap();
        for &(_, def, n) in teams.units {
            let own = r.own(g, def);
            let made = |d: usize| r.offers_for(g, DefId(d as u16)).contains(&own);
            let maker = (0..r.defs.len()).any(|d| r.defs[d].is_building() && made(d));
            let bare = g.is_some_and(|g| r.general(g).without.contains(&def));
            // Zero Hour's Superweapon and Air Force generals have Crusader teams on paper only.
            let on_paper = bare && r.def(def).name == "EU Aegis Tank";
            assert!((maker && !bare) || on_paper, "{f:?} {g:?}: {}", r.def(def).name);
            assert!(r.def(own).science.is_none() && n > 0, "{f:?} {g:?}: {}", r.def(own).name);
        }
        assert!(teams.units.iter().any(|t| t.0 <= 420 * S));
    }
}

/// It has what its teams need and no more; they all stay at home until the first signal, and go at
/// it; what it trains after that waits for the next.
#[test]
fn easy_sends_its_teams_at_the_signal_only() {
    let r = rules();
    for (f, g) in sides() {
        let teams = r.easy_teams(f, g).unwrap();
        let first = (420 * S).div_ceil(teams.every) * teams.every;
        let mut w = World::new(&setup((f, g), None), r);
        let mut allowed: BTreeMap<DefId, u32> = BTreeMap::new();
        for &(_, def, n) in teams.units.iter().filter(|t| t.0 <= first) {
            *allowed.entry(r.kind(r.own(g, def))).or_default() += n;
        }
        // Who carries men comes with them.
        let carried: BTreeSet<DefId> = r.defs.iter().filter_map(|d| d.payload).map(|p| p.0).collect();
        while w.tick() < first {
            w.step();
            assert!(!w.events().iter().any(|e| matches!(e, Event::Hit { victim: Some(US), .. })), "{f:?} {g:?}");
            for (def, n) in armed(&w, r) {
                let most = allowed.get(&def).copied().unwrap_or(0);
                assert!(n <= most || carried.contains(&def), "{f:?} {g:?}: {n} {}", r.def(def).name);
            }
        }
        let army = armed(&w, r).values().sum::<u32>();
        assert!(army >= 3, "{f:?} {g:?} goes out with {army}");
        // Away from every building of its own.
        let far = |w: &World| {
            let base: Vec<_> = w.entities().filter(|b| b.owner == Some(EASY) && r.def(b.def).is_building()).collect();
            let gone = |e: &&g2_sim::Entity| {
                let d = r.def(e.def);
                let away = base.iter().all(|b| (b.pos.distance(e.pos) - r.def(b.def).radius).to_f32() > 40.0);
                e.owner == Some(EASY) && d.is_unit() && d.weapon().is_some() && away
            };
            w.entities().filter(gone).count()
        };
        assert_eq!(far(&w), 0, "{f:?} {g:?}");
        (0..50 * S).for_each(|_| w.step());
        assert!(far(&w) >= 3, "{f:?} {g:?}: {} on their way", far(&w));
    }
}

/// With every general's point there is to spend, it calls on none of the powers; Normal does.
#[test]
fn easy_uses_no_generals_powers() {
    let r = rules();
    let rich: &'static Rules = Box::leak(Box::new(Rules { ranks: &[(0, 1), (0, 20)], ..*r }));
    let powers = |level: AiLevel| {
        let mut s = setup((Faction::Apa, None), Some(level));
        s.players[1].ai = Some(level);
        let mut w = World::new(&s, rich);
        let mut used = 0;
        while w.winner().is_none() && w.tick() < 15 * 60 * S {
            w.step();
            used += w.events().iter().filter(|e| matches!(e, Event::PowerUsed { .. })).count();
        }
        used
    };
    assert_eq!(powers(AiLevel::Easy), 0);
    assert!(powers(AiLevel::Normal) > 0);
}

/// Its shots do what anybody's do: no slower, and no weaker against people.
#[test]
fn easy_has_no_handicap() {
    let r = rules();
    let hit = |level: AiLevel| {
        let mut s = setup((Faction::Gla, None), None);
        s.players[1].ai = Some(level);
        let mut w = World::new(&s, r);
        while w.tick() < 20 * 60 * S {
            w.step();
            let rebel = r.find("GLA Rebel").unwrap();
            for e in w.events() {
                if let Event::Hit { shooter, victim: Some(US), damage, target_def, .. } = *e
                    && w.entity(shooter).is_some_and(|s| s.def == rebel && s.experience == 0)
                    && r.def(target_def).role() == Some(g2_sim::BuildingRole::CommandCenter)
                {
                    return damage;
                }
            }
        }
        panic!("{level:?} never got there");
    };
    assert_eq!(hit(AiLevel::Easy), hit(AiLevel::Hard));
}
