//! Zero Hour's damage rules (`g2_rules::zero_hour`): armour tables, clips, outer blasts,
//! minimum ranges and ranks, each on a staged scene. Hit points and damage are in hundredths.

use g2_rules::{crater_ridge, zero_hour};
use g2_sim::mission::{Difficulty, Force, Goal, Mission, MissionId, Objective, Side};
use g2_sim::world::{Event, INPUT_DELAY};
use g2_sim::{CommandKind, DefId, EntityId, Faction, Fx, Order, PlayerId, Rules, World};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const S: u32 = g2_sim::TICKS_PER_SECOND;

fn def(name: &str) -> DefId {
    zero_hour().find(name).unwrap_or_else(|| panic!("no {name}"))
}

/// Crater Ridge with `forces`: `(seat, unit, x, y)`, the seats' command centers in far corners.
fn scene(forces: &[(u8, &str, i64, i64)]) -> World {
    let base = zero_hour();
    let side = |faction| Side { faction, credits: 0, ai: None, general: None, builds: None };
    let mut all =
        vec![Force::new(0, def("EU Command Center"), 30, 370), Force::new(1, def("GLA Command Center"), 370, 30)];
    all.extend(forces.iter().map(|&(seat, name, x, y)| Force::new(seat, def(name), x, y)));
    let objectives = vec![Objective { text: "", goal: Goal::Survive { ticks: 3_600 * S } }];
    let mission = Mission {
        key: "test",
        name: "Test",
        map: "Crater Ridge",
        briefing: "",
        sides: Box::leak(vec![side(Faction::Eu), side(Faction::Gla)].into_boxed_slice()),
        forces: Box::leak(all.into_boxed_slice()),
        objectives: Box::leak(objectives.into_boxed_slice()),
        triggers: &[],
    };
    let r: &'static Rules =
        Box::leak(Box::new(Rules { missions: Box::leak(vec![mission].into_boxed_slice()), ..*base }));
    let s = r.missions[0].setup(r, crater_ridge(), 1, None);
    World::with_mission(&s, r, MissionId(0), Difficulty::Normal)
}

/// `owner`'s only `name`.
fn the(w: &World, owner: PlayerId, name: &str) -> EntityId {
    let mut all = w.entities().filter(|e| e.owner == Some(owner) && e.def == def(name));
    let id = all.next().unwrap_or_else(|| panic!("no {name}")).id;
    assert!(all.next().is_none(), "more than one {name}");
    id
}

/// `shooter`'s hits over the next `ticks`: `(tick, target, damage)`.
fn hits(w: &mut World, shooter: EntityId, ticks: u32) -> Vec<(u32, EntityId, i32)> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        w.step();
        for e in w.events() {
            if let Event::Hit { shooter: s, target, damage, .. } = *e
                && s == shooter
            {
                out.push((w.tick(), target, damage));
            }
        }
    }
    out
}

/// One rifle shot of 5 does what each armour lets through: all of it to infantry, a quarter to
/// a tank (1.25, not rounded away), half to a truck and to a building.
#[test]
fn armour_says_how_much_of_each_kind_gets_through() {
    for (target, damage) in
        [("GLA Rebel", 500), ("GLA Scorpion Tank", 125), ("GLA Technical", 250), ("GLA Barracks", 250)]
    {
        // At the edge of a building the size of a barracks, or a few steps from a unit.
        let gap = zero_hour().def(def(target)).radius.floor_int() + 10;
        let mut w = scene(&[(0, "EU Recon Trooper", 200, 200), (1, target, 200 + gap, 200)]);
        let (gun, t) = (the(&w, P0, "EU Recon Trooper"), the(&w, P1, target));
        let hits = hits(&mut w, gun, 5);
        assert!(!hits.is_empty(), "{target}: never shot at");
        assert!(hits.iter().all(|h| (h.1, h.2) == (t, damage)), "{target}: {hits:?}");
    }
}

/// A sniper can't scratch a tank: it won't pick one as a target, an order to attack one is
/// refused, and it shoots the infantry behind it instead, for twice its damage.
#[test]
fn a_weapon_leaves_alone_what_is_proof_against_it() {
    let mut w = scene(&[(0, "EU Sniper", 200, 200), (1, "GLA Scorpion Tank", 260, 200), (1, "GLA Worker", 268, 200)]);
    let (sniper, tank, worker) =
        (the(&w, P0, "EU Sniper"), the(&w, P1, "GLA Scorpion Tank"), the(&w, P1, "GLA Worker"));
    w.submit(P0, CommandKind::Attack { units: vec![sniper], target: tank });
    let hits = hits(&mut w, sniper, INPUT_DELAY + 5);
    assert!(!matches!(w.entity(sniper).unwrap().order, Order::Attack { .. }), "the order was taken");
    assert_eq!(hits.iter().map(|h| (h.1, h.2)).collect::<Vec<_>>(), [(worker, 20_000)]);
}

/// The rifle fires bursts of three, 0.1 s between shots and 0.7 s between bursts.
#[test]
fn a_clip_empties_and_reloads() {
    let mut w = scene(&[(0, "EU Recon Trooper", 200, 200), (1, "GLA Barracks", 221, 200)]);
    let gun = the(&w, P0, "EU Recon Trooper");
    let ticks: Vec<u32> = hits(&mut w, gun, 60).iter().map(|h| h.0).collect();
    let gaps: Vec<u32> = ticks.windows(2).map(|p| p[1] - p[0]).collect();
    assert_eq!(gaps[..5], [3, 3, 21, 3, 3], "{ticks:?}");
}

/// A howitzer shell does its full 150 where it lands and 50 out to its outer radius, and
/// nothing beyond; the gun can't fire at what stands within its minimum range.
#[test]
fn an_outer_blast_is_weaker_and_near_targets_are_safe() {
    // The shell's outer radius is 25 of Zero Hour's units, 6.25 here, to a building's edge.
    let r = zero_hour().def(def("GLA Barracks")).radius.floor_int();
    let mut w = scene(&[
        (0, "EU Howitzer", 150, 200),
        (1, "GLA Worker", 200, 200),
        (1, "GLA Barracks", 200, 200 + r + 5),
        (1, "GLA Supply Stash", 200, 200 - 9 - 10),
    ]);
    let (gun, worker, barracks) = (the(&w, P0, "EU Howitzer"), the(&w, P1, "GLA Worker"), the(&w, P1, "GLA Barracks"));
    let mut got: Vec<_> = hits(&mut w, gun, 4 * S).iter().map(|h| (h.1, h.2)).collect();
    got.sort();
    assert_eq!(got, [(worker, 15_000), (barracks, 5_000)]);

    let mut w = scene(&[(0, "EU Howitzer", 200, 200), (1, "GLA Barracks", 200 + r + 20, 200)]);
    let gun = the(&w, P0, "EU Howitzer");
    assert!(hits(&mut w, gun, 5 * S).is_empty(), "fired inside its minimum range");
}

/// Experience comes from the victim's worth: a Technical's 25 and two barracks' 100 make the
/// Aegis a veteran at 200. It then has a fifth more hit points, its share of them kept, does a
/// tenth more damage and fires a fifth faster.
#[test]
fn a_rank_is_a_percentage_of_everything() {
    let mut w = scene(&[
        (0, "EU Aegis Tank", 200, 200),
        (1, "GLA Technical", 225, 200),
        (1, "GLA Barracks", 200, 240),
        (1, "GLA Barracks", 200, 160),
        (1, "GLA Supply Stash", 145, 200),
    ]);
    let tank = the(&w, P0, "EU Aegis Tank");
    let stash = the(&w, P1, "GLA Supply Stash");
    assert_eq!(w.max_hp(w.entity(tank).unwrap()), 48_000);
    let (mut before, mut promoted) = (0, false);
    for _ in 0..100 * S {
        before = w.entity(tank).unwrap().hp;
        w.step();
        if w.events().iter().any(|e| matches!(e, Event::Promoted { unit, rank: 1, .. } if *unit == tank)) {
            promoted = true;
            break;
        }
    }
    assert!(promoted, "at {}", w.entity(tank).unwrap().experience);
    let e = w.entity(tank).unwrap();
    assert!(before < 48_000, "never hit");
    assert_eq!((e.experience, e.hp, w.max_hp(e)), (225, before * 6 / 5, 57_600));
    w.submit(P0, CommandKind::Attack { units: vec![tank], target: stash });
    let shots: Vec<_> = hits(&mut w, tank, 20 * S).into_iter().filter(|h| h.1 == stash).collect();
    assert!(shots.len() >= 3, "{shots:?}");
    assert!(shots.iter().all(|h| h.2 == 6_600), "{shots:?}");
    assert!(shots.windows(2).all(|p| p[1].0 - p[0].0 == 50), "{shots:?}");
}

/// The rules hold together: every side starts with a command center, a constructor and a supply
/// center, everything has an armour table, and nothing is armed with a weapon without a kind.
#[test]
fn the_rules_are_whole() {
    let r = zero_hour();
    for f in Faction::ALL {
        assert!(r.def(r.starting_constructor(f)).is_constructor());
        assert!(r.def(r.supply_center(f)).cost.credits > 0);
        assert!(r.def(r.command_center(f)).hp == 500_000);
    }
    for d in r.defs {
        assert!(d.resists.is_some(), "{}", d.name);
        assert!(d.weapon().is_none_or(|w| w.kind.is_some() && w.range > Fx::ZERO), "{}", d.name);
    }
}
