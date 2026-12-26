//! The rules, each on a staged scene: armour tables, clips, outer
//! blasts, minimum ranges and ranks; then the economy: what needs what, power, docks, income.
//! Hit points and damage are in hundredths.

use g2_rules::{crater_ridge, rules};
use g2_sim::command::{Aim, Reject};
use g2_sim::mission::{Difficulty, Force, Goal, Mission, MissionId, Objective, Side};
use g2_sim::world::{Event, INPUT_DELAY};
use g2_sim::{
    Angle, CommandKind, DefId, EntityId, Faction, Fx, MatchSetup, Order, PlayerId, PlayerSetup, Rules, Vec2, World,
};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const S: u32 = g2_sim::TICKS_PER_SECOND;

fn def(name: &str) -> DefId {
    rules().find(name).unwrap_or_else(|| panic!("no {name}"))
}

/// Crater Ridge with `forces`: `(seat, unit, x, y)`, the seats' command centers in far corners.
fn scene(forces: &[(u8, &str, i64, i64)]) -> World {
    scene_with(Goal::Survive { ticks: 3_600 * S }, "", forces)
}

/// The same with something else to do about `tagged`, whose tag is 7.
fn scene_with(goal: Goal, tagged: &str, forces: &[(u8, &str, i64, i64)]) -> World {
    let base = rules();
    let side = |faction| Side { faction, credits: 50_000, ai: None, general: None, builds: None };
    let mut all =
        vec![Force::new(0, def("EU Command Center"), 30, 370), Force::new(1, def("GLA Command Center"), 370, 30)];
    all.extend(forces.iter().map(|&(seat, name, x, y)| {
        let force = Force::new(seat, def(name), x, y);
        if name == tagged { force.tagged(7) } else { force }
    }));
    let long = Goal::Survive { ticks: 3_600 * S };
    let objectives = vec![Objective { text: "", goal }, Objective { text: "", goal: long }];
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
    let s = r.missions[0].setup(crater_ridge(), 1, None);
    World::with_mission(&s, r, MissionId(0), Difficulty::Normal)
}

/// `owner`'s only `name`.
fn the(w: &World, owner: PlayerId, name: &str) -> EntityId {
    let mut all = w.entities().filter(|e| e.owner == Some(owner) && e.def == def(name));
    let id = all.next().unwrap_or_else(|| panic!("no {name}")).id;
    assert!(all.next().is_none(), "more than one {name}");
    id
}

/// `shooter`'s shots over the next `ticks` that hit at once or set out, by tick.
fn shots(w: &mut World, shooter: EntityId, ticks: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        w.step();
        let from = |e: &&Event| match **e {
            Event::Hit { shooter: s, splash: false, .. } | Event::Loosed { shooter: s, .. } => s == shooter,
            _ => false,
        };
        out.extend(w.events().iter().filter(from).map(|_| w.tick()));
    }
    out
}

/// A tank's shell flies at Zero Hour's 400 a second and hits when it gets there.
#[test]
fn shells_take_their_time() {
    let mut w = scene(&[(0, "EU Aegis Tank", 200, 200), (1, "GLA Barracks", 235, 200)]);
    let (tank, target) = (the(&w, P0, "EU Aegis Tank"), the(&w, P1, "GLA Barracks"));
    w.submit(P0, CommandKind::Attack { units: vec![tank], target });
    let mut fired = None;
    for _ in 0..3 * S {
        w.step();
        for e in w.events() {
            match *e {
                Event::Loosed { shooter, .. } if shooter == tank => fired = Some(w.tick()),
                // 140 of Zero Hour's units from centre to centre.
                Event::Hit { shooter, target: t, damage, .. } if shooter == tank => {
                    assert_eq!((w.tick() - fired.unwrap(), t), (140 * S / 400, target));
                    assert!(damage > 0);
                    return;
                }
                _ => {}
            }
        }
    }
    panic!("it never hit");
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
        [("GLA Rebel", 500), ("GLA Scorpion Tank", 125), ("GLA Technical", 250), ("APA Bunker", 250)]
    {
        // At the edge of a building the size of a barracks, or a few steps from a unit.
        let gap = rules().def(def(target)).radius.floor_int() + 10;
        let mut w = scene(&[(0, "EU Recon Trooper", 200, 200), (1, target, 200 + gap, 200)]);
        let (gun, t) = (the(&w, P0, "EU Recon Trooper"), the(&w, P1, target));
        let hits = hits(&mut w, gun, 10);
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

/// The first tick `gun` fires at `target`, told to attack it at the start.
fn first_shot(w: &mut World, gun: EntityId, target: EntityId) -> u32 {
    w.submit(P0, CommandKind::Attack { units: vec![gun], target });
    for _ in 0..12 * S {
        w.step();
        let fired = w.events().iter().any(|e| match *e {
            Event::Loosed { shooter, .. } | Event::Fired { shooter, .. } | Event::Hit { shooter, .. } => shooter == gun,
            _ => false,
        });
        if fired {
            return w.tick();
        }
    }
    panic!("never fired");
}

/// Units start out facing +y. A gun must be on its target before it fires, and comes round at its
/// own turret's rate, or its vehicle's if it has none.
#[test]
fn guns_turn_onto_their_target_first() {
    for (gun, a_second) in [
        ("EU Aegis Tank", 180),
        ("APA Warlord Tank", 120),
        ("APA Heavy Tank", 60),
        ("GLA Scorpion Tank", 100),
        ("GLA Gun Truck", 360),
        ("GLA Shrapnel Tank", 180),
        ("EU Recon Trooper", 500),
    ] {
        let wait = |dy: i64| {
            let mut w = scene(&[(0, gun, 200, 200), (1, "GLA Barracks", 200, 200 + dy)]);
            let (id, target) = (the(&w, P0, gun), the(&w, P1, "GLA Barracks"));
            first_shot(&mut w, id, target)
        };
        let (ahead, behind) = (wait(25), wait(-25));
        // Half a turn, but for the two degrees it may be off.
        let turn = (178 * S).div_ceil(a_second) - 1;
        assert!((behind - ahead).abs_diff(turn) <= 1, "{gun}: {ahead}, then {behind}, for {turn}");
    }
}

/// With nothing left to shoot at, a turret waits two seconds and goes back to the front at half
/// its rate; what its vehicle does meanwhile turns it along.
#[test]
fn an_idle_turret_goes_back_to_the_front() {
    let mut w = scene(&[(0, "EU Aegis Tank", 200, 200), (1, "GLA Worker", 220, 200)]);
    let (tank, worker) = (the(&w, P0, "EU Aegis Tank"), the(&w, P1, "GLA Worker"));
    w.submit(P0, CommandKind::Attack { units: vec![tank], target: worker });
    while w.entity(worker).is_some() {
        w.step();
    }
    let aside = |w: &World| g2_sim::Angle(0).off(w.entity(tank).unwrap().turret).abs();
    assert!(aside(&w).abs_diff(16_384) < 2_000, "{}", aside(&w));
    for _ in 0..2 * S - 5 {
        w.step();
    }
    assert!(aside(&w).abs_diff(16_384) < 2_000, "it waits: {}", aside(&w));
    for _ in 0..S + 10 {
        w.step();
    }
    assert_eq!(aside(&w), 0);
}

/// A rocket starts slowly and gets faster, so the first half of its way takes the longer.
#[test]
fn rockets_get_faster() {
    let w = rules().def(def("EU Rocket Trooper")).weapon().unwrap();
    let speed = w.speed.unwrap();
    // 150 of Zero Hour's units a second at first, 225 at most, 675 more a second: a ninth of a
    // second to get there, in which it goes 20.8 units.
    let ticks = |run| w.bolt_ticks(speed, Fx::from_ratio(run, 4));
    assert_eq!((ticks(20), ticks(95), ticks(170)), (3, 13, 23));
}

/// The rifle fires bursts of three, 0.1 s between shots and 0.7 s between bursts.
#[test]
fn a_clip_empties_and_reloads() {
    let mut w = scene(&[(0, "EU Recon Trooper", 200, 200), (1, "APA Bunker", 221, 200)]);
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
    let r = rules().def(def("GLA Barracks")).radius.floor_int();
    let mut w = scene(&[
        (0, "EU Howitzer", 150, 200),
        // It shoots further than it sees.
        (0, "EU Bulldozer", 170, 185),
        (1, "GLA Radar Van", 200, 200),
        (1, "GLA Barracks", 200, 200 + r + 5),
        (1, "GLA Supply Stash", 200, 200 - 9 - 10),
    ]);
    // Against infantry the shell strays, against a vehicle it does not.
    let (gun, van, barracks) = (the(&w, P0, "EU Howitzer"), the(&w, P1, "GLA Radar Van"), the(&w, P1, "GLA Barracks"));
    w.step();
    w.submit(P0, CommandKind::Attack { units: vec![gun], target: van });
    let mut got: Vec<_> = hits(&mut w, gun, 6 * S).iter().map(|h| (h.1, h.2)).collect();
    got.sort();
    assert_eq!(got, [(van, 15_000), (barracks, 5_000)]);

    let mut w = scene(&[(0, "EU Howitzer", 200, 200), (1, "GLA Barracks", 200 + r + 20, 200)]);
    let gun = the(&w, P0, "EU Howitzer");
    w.submit(P0, CommandKind::Hold { units: vec![gun] });
    assert!(hits(&mut w, gun, 7 * S).is_empty(), "fired inside its minimum range");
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
        // It leaves the barracks alone until told.
        let gone = !w.entities().any(|e| e.def == def("GLA Technical"));
        let next = w.entities().find(|e| e.owner == Some(P1) && e.def == def("GLA Barracks")).map(|e| e.id);
        if let Some(target) = next.filter(|_| gone && w.entity(tank).unwrap().order == Order::Idle) {
            w.submit(P0, CommandKind::Attack { units: vec![tank], target });
        }
        w.step();
        if w.events().iter().any(|e| matches!(e, Event::Promoted { unit, .. } if *unit == tank)) {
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
    let r = rules();
    for f in Faction::ALL {
        assert!(r.def(r.starting_constructor(f)).is_constructor());
        assert!(r.def(r.supply_center(f)).cost.credits > 0);
        assert!(r.def(r.command_center(f)).hp == 500_000);
    }
    for d in r.defs {
        let guns = d.weapon().into_iter().chain(d.second).chain(d.deploy.map(|dep| dep.weapon));
        for w in guns {
            assert!(w.range > Fx::ZERO, "{}", d.name);
        }
    }
}

/// Both sides' real start, with its $10,000.
fn skirmish(f: Faction) -> World {
    let seat = |faction| PlayerSetup { faction, starting_credits: 10_000, ai: None, general: None, team: 0 };
    World::new(
        &MatchSetup { map: crater_ridge(), seed: 1, players: vec![seat(f), seat(Faction::Gla)], outages: true },
        rules(),
    )
}

/// Submits `kind` for seat 0 and runs until it is applied; why it was refused, if it was.
fn order(w: &mut World, kind: CommandKind) -> Option<Reject> {
    w.submit(P0, kind);
    let mut refused = None;
    for _ in 0..=INPUT_DELAY {
        w.step();
        for e in w.events() {
            if let Event::Rejected { player: P0, reason } = *e {
                refused = Some(reason);
            }
        }
    }
    refused
}

fn count(w: &World, name: &str) -> usize {
    w.entities().filter(|e| e.owner == Some(P0) && e.def == def(name)).count()
}

/// Has the constructor `builder` build `name` at `(x, y)` and waits until it stands.
fn build(w: &mut World, builder: &str, name: &str, (x, y): (i64, i64)) {
    let builder = w.entities().find(|e| e.owner == Some(P0) && e.def == def(builder)).unwrap().id;
    assert_eq!(
        order(w, CommandKind::Build { builder, def: def(name), pos: Vec2::from_int(x, y), facing: Angle(0) }),
        None,
        "{name}"
    );
    let site = the(w, P0, name);
    for _ in 0..120 * S {
        if w.entity(site).unwrap().is_complete() {
            return;
        }
        w.step();
    }
    panic!("{name} never finished");
}

/// A match opens with a command center and one constructor. A supply center is refused before a
/// power plant stands; then it brings its first collector, which goes to work and delivers a
/// full load of eight boxes of 75. It can't be put right up against the supplies.
#[test]
fn a_base_grows_in_order_and_supplies_come_in() {
    let mut w = skirmish(Faction::Eu);
    let mine: Vec<_> = w.entities().filter(|e| e.owner == Some(P0)).map(|e| w.rules.def(e.def).name).collect();
    assert_eq!(mine, ["EU Command Center", "EU Bulldozer"]);
    let supply = |w: &World, x| CommandKind::Build {
        builder: the(w, P0, "EU Bulldozer"),
        def: def("EU Supply Center"),
        pos: Vec2::from_int(x, 60),
        facing: Angle(0),
    };
    let first = supply(&w, 105);
    assert_eq!(order(&mut w, first), Some(Reject::NeedsBuilding));
    build(&mut w, "EU Bulldozer", "EU Power Plant", (60, 110));
    let touching = supply(&w, 130 - 11 - 4 - 1);
    assert_eq!(order(&mut w, touching), Some(Reject::InvalidPlacement));
    build(&mut w, "EU Bulldozer", "EU Supply Center", (109, 60));
    assert_eq!((count(&w, "EU Harvester"), w.player(P0).credits), (1, 10_000 - 800 - 2_000));
    let delivered = (0..40 * S).find_map(|_| {
        w.step();
        w.events().iter().find_map(|e| match *e {
            Event::Delivered { player: P0, credits, .. } => Some(credits),
            _ => None,
        })
    });
    assert_eq!(delivered, Some(600));
}

/// One dock loads one truck at a time: of two one behind the other, the second drives up once
/// the first has gone, and leaves a whole load, four seconds, after that.
#[test]
fn a_dock_serves_one_truck_at_a_time() {
    let mut w =
        scene(&[(0, "APA Supply Center", 200, 175), (0, "APA Harvester", 197, 150), (0, "APA Harvester", 197, 161)]);
    let trucks: Vec<_> = w.entities().filter(|e| e.def == def("APA Harvester")).map(|e| e.id).collect();
    let pile = w.entities().find(|e| e.resource > 0 && e.pos == Vec2::from_int(200, 140)).unwrap().id;
    w.submit(P0, CommandKind::Gather { units: trucks.clone(), pile });
    let mut loaded = [None; 2];
    for _ in 0..20 * S {
        w.step();
        for (at, &t) in loaded.iter_mut().zip(&trucks) {
            if at.is_none() && w.entity(t).unwrap().cargo == 300 {
                *at = Some(w.tick());
            }
        }
    }
    let (a, b) = (loaded[0].unwrap(), loaded[1].unwrap());
    assert!((4 * S..=6 * S).contains(&a.abs_diff(b)), "{a} and {b}");
}

/// Four gatling turrets draw 12 of a plant's 10: they fall silent and the barracks trains at
/// 80% of its speed, however little is missing. A second plant brings both back.
#[test]
fn a_short_grid_slows_work_and_stops_turrets() {
    let run = |plants: usize| {
        let mut forces = vec![
            (0, "APA Barracks", 100, 200),
            (0, "APA Gatling Turret", 200, 200),
            (0, "APA Gatling Turret", 60, 100),
            (0, "APA Gatling Turret", 80, 100),
            (0, "APA Gatling Turret", 100, 100),
            (1, "APA Bunker", 240, 200),
        ];
        forces.extend([(0, "APA Power Plant", 100, 250), (0, "APA Power Plant", 130, 250)].into_iter().take(plants));
        let mut w = scene(&forces);
        let producer = the(&w, P0, "APA Barracks");
        assert_eq!(order(&mut w, CommandKind::Train { producer, def: def("APA Tank Hunter") }), None);
        let mut hits = 0;
        let ticks = (1..60 * S)
            .find(|_| {
                w.step();
                hits += w.events().iter().filter(|e| matches!(e, Event::Hit { by: P0, .. })).count();
                count(&w, "APA Tank Hunter") == 1
            })
            .unwrap();
        (w.build_speed(P0), ticks, hits > 0)
    };
    let (slow, full) = (run(1), run(2));
    assert_eq!((slow.0, slow.2), (80, false));
    assert_eq!((full.0, full.2), (100, true));
    // Five seconds, or that over 0.8; both less the ticks `order` ran on for.
    assert!((slow.1 as i64 - full.1 as i64 - (5 * S / 4) as i64).abs() <= 1, "{} against {}", slow.1, full.1);
}

/// A gatling tank fires at twice its rate from the third shot in a row and at three times from
/// the seventh. Ordered away for a few seconds, it starts from the beginning.
#[test]
fn a_gatling_spins_up_and_down_again() {
    let mut w = scene(&[(0, "APA Gatling Tank", 200, 200), (1, "APA Bunker", 200, 240)]);
    let tank = the(&w, P0, "APA Gatling Tank");
    let gaps = |w: &mut World| {
        let at: Vec<u32> = hits(w, tank, 10 * S).iter().map(|h| h.0).collect();
        at.windows(2).map(|p| p[1] - p[0]).take(9).collect::<Vec<_>>()
    };
    let normal = 4 * S / 10;
    let mut spun = vec![normal; 2];
    spun.extend([normal / 2; 4]);
    spun.extend([normal / 3; 3]);
    assert_eq!(gaps(&mut w), spun);
    w.submit(P0, CommandKind::Move { units: vec![tank], target: Vec2::from_int(200, 130) });
    for _ in 0..4 * S {
        w.step();
    }
    let target = the(&w, P1, "APA Bunker");
    w.submit(P0, CommandKind::Attack { units: vec![tank], target });
    assert_eq!(gaps(&mut w), spun);
}

/// One order for Red Guards brings two for its one price; a second tech lab is refused.
#[test]
fn red_guards_come_in_pairs_and_one_tech_lab_is_enough() {
    let mut w = scene(&[
        (0, "APA Barracks", 100, 200),
        (0, "EU War Factory", 140, 200),
        (0, "EU Tech Lab", 100, 250),
        (0, "EU Power Plant", 60, 200),
        (0, "EU Bulldozer", 150, 250),
    ]);
    let producer = the(&w, P0, "APA Barracks");
    assert_eq!(order(&mut w, CommandKind::Train { producer, def: def("APA Red Guard") }), None);
    for _ in 0..14 * S {
        w.step();
    }
    assert_eq!((count(&w, "APA Red Guard"), w.player(P0).credits), (2, 50_000 - 300));
    let builder = the(&w, P0, "EU Bulldozer");
    let again =
        CommandKind::Build { builder, def: def("EU Tech Lab"), pos: Vec2::from_int(200, 300), facing: Angle(0) };
    assert_eq!(order(&mut w, again), Some(Reject::LimitReached));
}

/// An EU building mends 0.3% of its hit points a second once it has been left alone for three;
/// a GLA one doesn't. Selling it pays half its price.
#[test]
fn eu_buildings_mend_themselves_and_sell_for_half() {
    let mut w = scene(&[
        (0, "EU Barracks", 200, 200),
        (0, "GLA Barracks", 200, 240),
        (1, "GLA Technical", 230, 200),
        (1, "GLA Technical", 230, 240),
    ]);
    for _ in 0..8 * S {
        w.step();
    }
    let foes: Vec<_> = w.entities().filter(|e| e.def == def("GLA Technical")).map(|e| e.id).collect();
    w.submit(P1, CommandKind::Move { units: foes, target: Vec2::from_int(350, 100) });
    // They fire on as they leave, for as long as they are in reach.
    for _ in 0..8 * S {
        w.step();
    }
    let hp = |w: &World| ["EU Barracks", "GLA Barracks"].map(|n| w.entity(the(w, P0, n)).unwrap().hp);
    let before = hp(&w);
    assert!(before.iter().all(|&h| h < 98_000), "{before:?}");
    for _ in 0..5 * S {
        w.step();
    }
    let after = hp(&w);
    assert_eq!([after[0] - before[0], after[1] - before[1]], [5 * 300, 0]);
    let building = the(&w, P0, "EU Barracks");
    assert_eq!(order(&mut w, CommandKind::Sell { building }), None);
    run(&mut w, 7);
    assert_eq!(w.player(P0).credits, 50_000 + 300);
}

/// The buildings that earn: a black market $20 every 2 s, a drop zone $1,500 every 2 minutes, once
/// a plane has brought it.
#[test]
fn markets_and_drop_zones_pay() {
    let mut w = scene(&[(0, "GLA Black Market", 200, 200)]);
    for _ in 0..10 * S - 1 {
        w.step();
    }
    assert!(w.player(P0).credits < 50_100, "paid early");
    w.step();
    assert_eq!(w.player(P0).credits, 50_100);

    let mut w = scene(&[(0, "EU Supply Drop Zone", 200, 200)]);
    for _ in 0..120 * S {
        w.step();
    }
    let plane = |w: &World| w.entities().find(|e| e.def == def("EU Cargo Plane") && e.owner == Some(P0)).map(|e| e.id);
    assert!(plane(&w).is_some() && w.player(P0).credits == 50_000);
    for _ in 0..30 * S {
        w.step();
    }
    assert_eq!(w.player(P0).credits, 51_500);
}

/// Runs `w` for `seconds`.
fn run(w: &mut World, seconds: u32) {
    for _ in 0..seconds * S {
        w.step();
    }
}

/// The Shadow Tank's beam stops a tank once it has done as much as the tank has hit points, does
/// it no harm, and lets go: soon after the beam ends the tank fires again.
#[test]
fn a_jammed_vehicle_stops_and_comes_round() {
    let mut w = scene(&[(0, "APA Shadow Tank", 200, 200), (1, "GLA Scorpion Tank", 225, 200)]);
    let (jammer, tank) = (the(&w, P0, "APA Shadow Tank"), the(&w, P1, "GLA Scorpion Tank"));
    w.step();
    assert_eq!(order(&mut w, CommandKind::Attack { units: vec![jammer], target: tank }), None);
    run(&mut w, 3);
    assert!(w.entity(tank).unwrap().stunned(), "still going");
    assert_eq!(w.entity(tank).unwrap().hp, 37_000);
    // What it had fired by then still lands.
    run(&mut w, 1);
    let before = w.entity(jammer).unwrap().hp;
    run(&mut w, 1);
    assert_eq!(w.entity(jammer).unwrap().hp, before, "a stunned tank fired");
    w.submit(P0, CommandKind::Move { units: vec![jammer], target: Vec2::from_int(60, 200) });
    run(&mut w, 8);
    assert!(!w.entity(tank).unwrap().stunned(), "never came round");
}

/// The Railgun Tank's beam shuts a building down: nothing is trained there. Its field kills the
/// infantry near it and leaves a tank alone.
#[test]
fn a_microwaved_building_stops_working() {
    let r = rules().def(def("GLA Barracks")).radius.floor_int();
    let mut w = scene(&[
        (0, "EU Railgun Tank", 200, 200),
        (1, "GLA Barracks", 200 + r + 15, 200),
        (1, "GLA Worker", 200, 218),
        (1, "GLA Radar Van", 200, 182),
    ]);
    let (barracks, worker, van) =
        (the(&w, P1, "GLA Barracks"), the(&w, P1, "GLA Worker"), the(&w, P1, "GLA Radar Van"));
    let tank = the(&w, P0, "EU Railgun Tank");
    w.submit(P0, CommandKind::Attack { units: vec![tank], target: barracks });
    run(&mut w, 5);
    assert!(w.entity(barracks).unwrap().stunned());
    assert_eq!(w.entity(barracks).unwrap().hp, 100_000);
    w.submit(P1, CommandKind::Train { producer: barracks, def: def("GLA Rebel") });
    run(&mut w, 8);
    assert_eq!(count(&w, "GLA Rebel"), 0, "trained in a dead building");
    assert!(w.entity(worker).is_none(), "the worker stood in the field and lived");
    assert_eq!(w.entity(van).unwrap().hp, 20_000);
}

/// A Heavy Assault Laser shoots down every rocket that comes at it a second apart, and a second
/// launcher's get through.
#[test]
fn a_point_defence_stops_a_missile_a_second() {
    let rockets = |n: usize| {
        let mut forces = vec![(0, "EU Heavy Assault Laser", 200, 200)];
        forces.extend([(1, "GLA RPG Trooper", 235, 200), (1, "GLA RPG Trooper", 235, 206)].iter().take(n));
        let mut w = scene(&forces);
        let tank = the(&w, P0, "EU Heavy Assault Laser");
        for _ in 0..2 * S {
            w.step();
        }
        50_000 - w.entity(tank).unwrap().hp
    };
    assert_eq!(rockets(1), 0);
    assert!(rockets(2) > 0);
}

/// Standing still a Sentry Drone is hidden and unarmed; driving it shows. With the upgrade it
/// shoots.
#[test]
fn a_sentry_hides_while_it_stands_and_needs_its_gun() {
    let mut w = scene(&[(0, "EU Sentry Drone", 200, 200), (0, "EU War Factory", 60, 340), (1, "GLA Worker", 220, 200)]);
    let (drone, worker) = (the(&w, P0, "EU Sentry Drone"), the(&w, P1, "GLA Worker"));
    run(&mut w, 2);
    assert!(w.hidden(w.entity(drone).unwrap()));
    assert_eq!(w.entity(worker).unwrap().hp, 10_000);
    w.submit(P0, CommandKind::Move { units: vec![drone], target: Vec2::from_int(190, 175) });
    run(&mut w, 1);
    assert!(!w.hidden(w.entity(drone).unwrap()), "hidden on the move");
    let lab = the(&w, P0, "EU War Factory");
    w.submit(P0, CommandKind::Research { producer: lab, upgrade: g2_sim::defs::UpgradeId(0) });
    run(&mut w, 34);
    assert!(w.entity(worker).is_some() && w.hidden(w.entity(drone).unwrap()), "it gave itself away");
    w.submit(P0, CommandKind::Attack { units: vec![drone], target: worker });
    run(&mut w, 34);
    assert!(w.entity(worker).is_none(), "the worker outlived the gun");
}

/// An APC mends the tank beside it, 5 hit points a second, and not itself; whoever rides in it is
/// whole again within 4 s.
#[test]
fn an_apc_mends_those_around_it() {
    let mut w = scene(&[(0, "EU Aegis Tank", 200, 200), (1, "GLA RPG Trooper", 235, 200), (0, "EU Sniper", 180, 200)]);
    let tank = the(&w, P0, "EU Aegis Tank");
    run(&mut w, 6);
    let hurt = w.entity(tank).unwrap().hp;
    assert!(hurt < 48_000);
    let healed = |with: bool| {
        let mut forces = vec![(0, "EU Aegis Tank", 200, 200), (1, "GLA RPG Trooper", 235, 200)];
        if with {
            forces.push((0, "EU APC", 200, 212));
        }
        let mut w = scene(&forces);
        let tank = the(&w, P0, "EU Aegis Tank");
        run(&mut w, 6);
        w.entity(tank).unwrap().hp
    };
    let gain = healed(true) - healed(false);
    assert!((2_000..=3_000).contains(&gain), "{gain} in 6 s");
}

/// A Troop Carrier rolls out with eight Red Guards aboard; a Battle Bus's riders fight on from
/// its wreck.
#[test]
fn riders_come_with_the_carrier_and_outlive_the_bus() {
    let mut w = skirmish(Faction::Apa);
    build(&mut w, "APA Crane", "APA Power Plant", (60, 110));
    build(&mut w, "APA Crane", "APA Supply Center", (108, 60));
    build(&mut w, "APA Crane", "APA War Factory", (113, 112));
    let factory = the(&w, P0, "APA War Factory");
    order(&mut w, CommandKind::Train { producer: factory, def: def("APA Troop Carrier") });
    run(&mut w, 21);
    let carrier = the(&w, P0, "APA Troop Carrier");
    assert_eq!(w.occupants(carrier).len(), 8);
    order(&mut w, CommandKind::Evacuate { container: carrier });
    assert!(w.occupants(carrier).is_empty());

    let mut w = scene(&[
        (1, "GLA Battle Bus", 200, 200),
        (1, "GLA Rebel", 206, 200),
        (0, "EU Aegis Tank", 170, 190),
        (0, "EU Aegis Tank", 170, 200),
    ]);
    let (bus, rebel) = (the(&w, P1, "GLA Battle Bus"), the(&w, P1, "GLA Rebel"));
    w.submit(P1, CommandKind::Garrison { units: vec![rebel], container: bus });
    run(&mut w, 12);
    let wreck = the(&w, P1, "GLA Battle Bus Wreck");
    assert_eq!(w.occupants(wreck), [rebel]);
}

/// A Sunstorm stops and sets up to fire on order, then its crater burns what stands in it; a
/// Bomb Truck takes the building it is sent at with it.
#[test]
fn heavy_ordnance_goes_off() {
    let r = rules().def(def("GLA Barracks")).radius.floor_int();
    let mut w = scene(&[(0, "APA Sunstorm", 200, 200), (1, "GLA Barracks", 280 + r, 200), (0, "EU Sniper", 270, 230)]);
    let (gun, target) = (the(&w, P0, "APA Sunstorm"), the(&w, P1, "GLA Barracks"));
    w.submit(P0, CommandKind::Attack { units: vec![gun], target });
    run(&mut w, 10);
    assert_eq!(w.entity(gun).unwrap().deploy, g2_sim::entity::DeployState::Deployed);
    assert_eq!(w.entity(target).unwrap().hp, 60_000);
    assert_eq!(w.clouds().len(), 1);

    let mut w = scene(&[(0, "GLA Bomb Truck", 200, 200), (1, "GLA Barracks", 215 + r, 200)]);
    let (truck, target) = (the(&w, P0, "GLA Bomb Truck"), the(&w, P1, "GLA Barracks"));
    w.submit(P0, CommandKind::Attack { units: vec![truck], target });
    run(&mut w, 5);
    assert!(w.entity(truck).is_none(), "never went off");
    let left = w.entity(target).map_or(0, |t| t.hp);
    assert!(left <= 10_000, "{left}");
}

/// A target an Assault APC points out is fired at half again as fast.
#[test]
fn a_marked_target_draws_faster_fire() {
    let shots = |marked: bool| {
        let r = rules().def(def("APA Bunker")).radius.floor_int();
        let mut forces = vec![(0, "EU Aegis Tank", 200, 200), (1, "APA Bunker", 230 + r, 200)];
        if marked {
            forces.push((0, "EU Assault APC", 200, 215));
        }
        let mut w = scene(&forces);
        let tank = the(&w, P0, "EU Aegis Tank");
        shots(&mut w, tank, 14 * S).len()
    };
    assert_eq!((shots(false), shots(true)), (7, 10));
}

/// Seat 0's `unit` uses ability `slot` on `target`; why it was refused, if it was.
fn act(w: &mut World, unit: EntityId, slot: u8, target: EntityId) -> Option<Reject> {
    order(w, CommandKind::Ability { units: vec![unit], slot, aim: Aim::Unit(target) })
}

/// How far from a barracks' centre to stand to be `gap` from its wall.
fn beside(gap: i64) -> i64 {
    rules().def(def("GLA Barracks")).radius.floor_int() + gap
}

/// Riflemen take buildings over once their barracks has researched it: 23 s at the wall. The
/// building is then their player's, its queue dropped, and trains what it always did. A
/// defence can't be taken.
#[test]
fn riflemen_capture_a_building_once_they_know_how() {
    let mut w = scene(&[
        (0, "EU Barracks", 60, 300),
        (0, "EU Recon Trooper", 200 - beside(3), 200),
        (1, "GLA Barracks", 200, 200),
    ]);
    let (own, man, target) = (the(&w, P0, "EU Barracks"), the(&w, P0, "EU Recon Trooper"), the(&w, P1, "GLA Barracks"));
    assert_eq!(act(&mut w, man, 0, target), Some(Reject::AbilityNotReady));
    let capture = g2_sim::defs::UpgradeId(1);
    assert_eq!(order(&mut w, CommandKind::Research { producer: own, upgrade: capture }), None);
    // He shoots at it meanwhile; it is still mostly there.
    run(&mut w, 31);
    w.submit(P1, CommandKind::Train { producer: target, def: def("GLA RPG Trooper") });
    assert_eq!(act(&mut w, man, 0, target), None);
    run(&mut w, 22);
    assert_eq!(w.entity(target).unwrap().owner, Some(P1), "too soon");
    run(&mut w, 2);
    let t = w.entity(target).unwrap();
    assert_eq!((t.owner, t.queue.len()), (Some(P0), 0));
    assert_eq!(order(&mut w, CommandKind::Train { producer: target, def: def("GLA Rebel") }), None);
    // Half as fast as with power.
    run(&mut w, 11);
    assert_eq!(count(&w, "GLA Rebel"), 1);

    let mut w = scene(&[(0, "APA Commando", 200, 200), (1, "APA Gatling Turret", 230, 200)]);
    let (lotus, turret) = (the(&w, P0, "APA Commando"), the(&w, P1, "APA Gatling Turret"));
    assert_eq!(act(&mut w, lotus, 0, turret), Some(Reject::InvalidTarget));
}

/// In a mission a captured building is lost to its side: whoever had to destroy it has, whoever
/// had to keep it has failed.
#[test]
fn a_captured_building_counts_as_lost() {
    use g2_sim::mission::Status;
    for (goal, seat, then) in
        [(Goal::Destroy { tag: 7 }, 0, Status::Done), (Goal::Protect { tag: 7 }, 1, Status::Failed)]
    {
        let mut w = scene_with(
            goal,
            "GLA Barracks",
            &[
                (seat, "EU Barracks", 60, 300),
                (seat, "EU Recon Trooper", 200 - beside(3), 200),
                (1 - seat, "GLA Barracks", 200, 200),
            ],
        );
        let me = PlayerId(seat);
        let (own, man) = (the(&w, me, "EU Barracks"), the(&w, me, "EU Recon Trooper"));
        let target = the(&w, PlayerId(1 - seat), "GLA Barracks");
        w.submit(me, CommandKind::Research { producer: own, upgrade: g2_sim::defs::UpgradeId(1) });
        run(&mut w, 31);
        w.submit(me, CommandKind::Ability { units: vec![man], slot: 0, aim: Aim::Unit(target) });
        run(&mut w, 20);
        assert_eq!(w.mission().unwrap().objectives[0], Status::Active, "{goal:?}: too soon");
        run(&mut w, 6);
        assert_eq!(w.mission().unwrap().objectives[0], then, "{goal:?}");
    }
}

/// Two who would get into one abandoned van in the same tick both fail, whichever was made
/// first: it stays nobody's.
#[test]
fn a_contested_vehicle_is_nobodys() {
    let mut w = scene(&[
        (0, "GLA Agent", 200, 160),
        (1, "GLA Radar Van", 200, 200),
        (0, "GLA Hijacker", 180, 200),
        (1, "GLA Hijacker", 220, 200),
    ]);
    let (agent, van) = (the(&w, P0, "GLA Agent"), the(&w, P1, "GLA Radar Van"));
    let (a, b) = (the(&w, P0, "GLA Hijacker"), the(&w, P1, "GLA Hijacker"));
    assert_eq!(act(&mut w, agent, 0, van), None);
    w.submit(P0, CommandKind::Move { units: vec![agent], target: Vec2::from_int(200, 60) });
    w.submit(P0, CommandKind::Garrison { units: vec![a], container: van });
    w.submit(P1, CommandKind::Garrison { units: vec![b], container: van });
    run(&mut w, 6);
    assert!(w.crewless(van));
    assert!(w.entity(a).is_some() && w.entity(b).is_some());
    // One gives up, and the other has it.
    w.submit(P1, CommandKind::Stop { units: vec![b] });
    run(&mut w, 1);
    assert_eq!(w.entity(van).unwrap().owner, Some(P0));
}

/// Black Lotus steals $1,000 from a supply center and stops a tank for 15 s from 150 off. She is
/// seen while she works and hidden again after.
#[test]
fn lotus_steals_and_stops_vehicles() {
    let mut w =
        scene(&[(0, "APA Commando", 200, 200), (1, "GLA Supply Stash", 230, 200), (1, "GLA Scorpion Tank", 200, 235)]);
    let (lotus, stash, tank) =
        (the(&w, P0, "APA Commando"), the(&w, P1, "GLA Supply Stash"), the(&w, P1, "GLA Scorpion Tank"));
    run(&mut w, 1);
    assert!(w.hidden(w.entity(lotus).unwrap()));
    // The tank would shoot her once she shows.
    assert_eq!(act(&mut w, lotus, 1, tank), None);
    run(&mut w, 1);
    assert!(!w.hidden(w.entity(lotus).unwrap()), "hidden at work");
    let left = w.entity(lotus).unwrap().hp;
    run(&mut w, 4);
    assert!(w.entity(tank).unwrap().stunned() && left > 0);
    let (mine, theirs) = (w.player(P0).credits, w.player(P1).credits);
    assert_eq!(act(&mut w, lotus, 2, stash), None);
    run(&mut w, 13);
    assert_eq!((w.player(P0).credits, w.player(P1).credits), (mine + 1_000, theirs - 1_000));
    assert_eq!(w.entity(lotus).unwrap().experience, 20);
    run(&mut w, 5);
    assert!(!w.entity(tank).unwrap().stunned());
}

/// A hacker shuts a building down for as long as it stays at it, and earns $5 every 2 s when
/// it settles down to that instead.
#[test]
fn a_hacker_disables_and_earns() {
    let mut w = scene(&[(0, "APA Saboteur", 200, 200), (1, "GLA Barracks", 200 + beside(20), 200)]);
    let (hacker, target) = (the(&w, P0, "APA Saboteur"), the(&w, P1, "GLA Barracks"));
    assert_eq!(act(&mut w, hacker, 0, target), None);
    run(&mut w, 10);
    assert!(!w.entity(target).unwrap().stunned());
    run(&mut w, 1);
    for _ in 0..10 * S {
        w.step();
        assert!(w.entity(target).unwrap().stunned());
    }
    let before = w.player(P0).credits;
    order(&mut w, CommandKind::Ability { units: vec![hacker], slot: 1, aim: Aim::Here });
    run(&mut w, 18);
    assert!(!w.entity(target).unwrap().stunned(), "no one is at it");
    assert_eq!(w.player(P0).credits, before + 25);
}

/// The Hijacker drives off in the tank and is gone. The Agent kills a tank's crew: it stands
/// there, nobody's, until infantry gets in.
#[test]
fn vehicles_change_hands() {
    let mut w = scene(&[(0, "GLA Hijacker", 200, 200), (1, "GLA Rocket Artillery", 230, 200)]);
    let (thief, truck) = (the(&w, P0, "GLA Hijacker"), the(&w, P1, "GLA Rocket Artillery"));
    assert_eq!(act(&mut w, thief, 0, truck), None);
    run(&mut w, 5);
    assert!(w.entity(thief).is_none());
    assert_eq!(w.entity(truck).unwrap().owner, Some(P0));

    let mut w = scene(&[
        (0, "GLA Agent", 200, 200),
        (1, "GLA Radar Van", 240, 200),
        (0, "EU Recon Trooper", 210, 220),
        (0, "EU Recon Trooper", 210, 230),
    ]);
    let (agent, van) = (the(&w, P0, "GLA Agent"), the(&w, P1, "GLA Radar Van"));
    let men: Vec<_> = w.entities().filter(|e| e.def == def("EU Recon Trooper")).map(|e| e.id).collect();
    assert_eq!(act(&mut w, agent, 0, van), None);
    run(&mut w, 2);
    assert_eq!(w.entity(van).unwrap().owner, None);
    assert_eq!(act(&mut w, agent, 0, van), Some(Reject::AbilityNotReady));
    assert_eq!(order(&mut w, CommandKind::Garrison { units: men.clone(), container: van }), None);
    run(&mut w, 8);
    assert_eq!(w.entity(van).unwrap().owner, Some(P0));
    assert_eq!(men.iter().filter(|&&m| w.entity(m).is_some()).count(), 1, "one drives");
}

/// The GLA Saboteur in a power plant takes the whole grid down for 30 s, in a supply center it
/// takes $1,000.
#[test]
fn a_saboteur_goes_in_and_is_gone() {
    let mut w = scene(&[
        (0, "GLA Saboteur", 200, 200),
        (1, "EU Power Plant", 220, 200),
        (1, "EU Power Plant", 300, 300),
        (1, "GLA Supply Stash", 200, 240),
    ]);
    let grid = |w: &World| w.player(P1).power_supply;
    run(&mut w, 1);
    let full = grid(&w);
    let man = the(&w, P0, "GLA Saboteur");
    let plant = w.entities().find(|e| e.def == def("EU Power Plant")).unwrap().id;
    assert_eq!(act(&mut w, man, 0, plant), None);
    run(&mut w, 4);
    assert!(w.entity(man).is_none());
    assert_eq!((full, grid(&w)), (10, 0));
    run(&mut w, 30);
    assert_eq!(grid(&w), full);
}

/// The Commando's charges: one on a fuse of 20 s, one for when he says. Neither goes off at
/// him if he is away, and the building is gone.
#[test]
fn charges_bring_a_building_down() {
    let mut w = scene(&[
        (0, "EU Commando", 200 - beside(4), 200),
        (1, "GLA Barracks", 200, 200),
        (1, "GLA Barracks", 200, 240),
    ]);
    let man = the(&w, P0, "EU Commando");
    let barracks: Vec<_> = w.entities().filter(|e| e.def == def("GLA Barracks")).map(|e| e.id).collect();
    assert_eq!(act(&mut w, man, 0, barracks[0]), None);
    run(&mut w, 6);
    assert_eq!(act(&mut w, man, 1, barracks[1]), None);
    run(&mut w, 15);
    assert!(w.entity(barracks[0]).is_some(), "went off early");
    assert_eq!(order(&mut w, CommandKind::Move { units: vec![man], target: Vec2::from_int(150, 220) }), None);
    run(&mut w, 8);
    assert!(w.entity(barracks[0]).is_none() && w.entity(barracks[1]).is_some());
    assert_eq!(order(&mut w, CommandKind::Ability { units: vec![man], slot: 2, aim: Aim::Here }), None);
    run(&mut w, 1);
    assert!(w.entity(barracks[1]).is_none());
    let man = w.entity(man).unwrap();
    assert_eq!(man.hp, w.max_hp(man), "hurt");
}

/// A mob of ten does what those left of it can, and its numbers come back in time. A Terrorist
/// is worth 500 at arm's length.
#[test]
fn a_mob_thins_out_and_a_terrorist_goes_off() {
    let mut w = scene(&[
        (0, "GLA Angry Mob", 200, 200),
        (1, "APA Bunker", 235, 200),
        (1, "GLA Combat Cycle", 200, 238),
        (1, "GLA Combat Cycle", 200, 162),
    ]);
    let mob = the(&w, P0, "GLA Angry Mob");
    let bikes = w.entities().filter(|e| e.def == def("GLA Combat Cycle")).map(|e| e.id).collect();
    w.submit(P1, CommandKind::Attack { units: bikes, target: mob });
    let shots = hits(&mut w, mob, 20 * S);
    let hurt = w.entity(mob).map_or(0, |m| m.hp);
    let last = shots.last().unwrap().2;
    assert!(hurt < 50_000 && last < 10_000 && last % 1_000 == 0, "{hurt} left, last did {last}");

    let mut w = scene(&[(0, "GLA Angry Mob", 200, 200), (1, "APA Bunker", 230, 200)]);
    let mob = the(&w, P0, "GLA Angry Mob");
    assert_eq!(hits(&mut w, mob, 5 * S)[0].2, 10_000);
    let mut w = scene(&[(0, "GLA Terrorist", 200, 200), (1, "GLA Scorpion Tank", 220, 200)]);
    let (man, tank) = (the(&w, P0, "GLA Terrorist"), the(&w, P1, "GLA Scorpion Tank"));
    w.submit(P0, CommandKind::Attack { units: vec![man], target: tank });
    run(&mut w, 5);
    assert!(w.entity(man).is_none() && w.entity(tank).is_none());
}

/// Hackers in the Network Center earn $5 each every 1.8 s and mend; nobody else gets in, and
/// nobody takes it from them.
#[test]
fn hackers_work_faster_in_their_center() {
    let mut w = scene(&[
        (0, "APA Network Center", 200, 200),
        (0, "APA Saboteur", 200, 185),
        (0, "APA Saboteur", 200, 215),
        (0, "GLA Rebel", 185, 200),
    ]);
    let container = the(&w, P0, "APA Network Center");
    let rebel = the(&w, P0, "GLA Rebel");
    let hackers: Vec<_> = w.entities().filter(|e| e.def == def("APA Saboteur")).map(|e| e.id).collect();
    let go = |units: &[EntityId]| CommandKind::Garrison { units: units.to_vec(), container };
    assert_eq!(order(&mut w, go(&[rebel])), Some(Reject::CannotGarrison));
    assert_eq!(order(&mut w, go(&[hackers[0], rebel, hackers[1]])), None);
    run(&mut w, 5);
    assert!(hackers.iter().all(|&h| w.entity(h).unwrap().inside == Some(container)));
    assert_eq!(w.entity(rebel).unwrap().inside, None);
    let before = w.player(P0).credits;
    run(&mut w, 18);
    assert_eq!(w.player(P0).credits - before, 2 * 10 * 5);
    let capture = g2_sim::defs::Act::Capture;
    assert!(
        !capture.takes(w.rules.def(def("APA Network Center"))) && capture.takes(w.rules.def(def("GLA Scud Storm")))
    );
}

/// Near a Propaganda Tower a tank fires at 125% of its rate and mends 2% a second; not while the
/// tower has no power.
#[test]
fn propaganda_mends_and_spurs_on() {
    let shots = |plant: bool| {
        let mut forces =
            vec![(0, "APA Propaganda Tower", 200, 180), (0, "EU Aegis Tank", 200, 200), (1, "APA Bunker", 200, 236)];
        forces.extend(plant.then_some((0, "APA Power Plant", 100, 250)));
        let mut w = scene(&forces);
        let tank = the(&w, P0, "EU Aegis Tank");
        let at: Vec<u32> = hits(&mut w, tank, 12 * S).iter().map(|h| h.0).collect();
        at.windows(2).map(|p| p[1] - p[0]).collect::<Vec<_>>()
    };
    let (with, without) = (shots(true), shots(false));
    assert!(without.iter().all(|&g| g == 2 * S), "{without:?}");
    assert!(with[1..].iter().all(|&g| g == 2 * S * 4 / 5), "{with:?}");

    let mut w = scene(&[
        (0, "APA Power Plant", 100, 250),
        (0, "APA Propaganda Tower", 200, 180),
        (0, "EU Aegis Tank", 200, 200),
        (1, "GLA Shrapnel Tank", 200, 225),
    ]);
    let tank = the(&w, P0, "EU Aegis Tank");
    let foe = the(&w, P1, "GLA Shrapnel Tank");
    while w.entity(foe).is_some() {
        w.step();
    }
    // Its last shell still lands.
    run(&mut w, 1);
    let hurt = w.entity(tank).unwrap().hp;
    run(&mut w, 1);
    assert!(hurt < 47_000, "{hurt}");
    assert_eq!(w.entity(tank).unwrap().hp - hurt, 960);
}

/// Five men fire out of a bunker; there is no room for a sixth, and it can be sold.
#[test]
fn a_bunker_holds_five_who_fire_out() {
    let mut forces = vec![(0, "APA Bunker", 200, 200), (1, "APA Bunker", 200, 238)];
    forces.extend((0..6).map(|k| (0, "EU Recon Trooper", 180 + 6 * k, 185)));
    let mut w = scene(&forces);
    let container = the(&w, P0, "APA Bunker");
    let men: Vec<_> = w.entities().filter(|e| e.def == def("EU Recon Trooper")).map(|e| e.id).collect();
    assert_eq!(order(&mut w, CommandKind::Garrison { units: men.clone(), container }), None);
    run(&mut w, 8);
    let inside: Vec<_> = men.iter().copied().filter(|&m| w.entity(m).unwrap().inside == Some(container)).collect();
    assert_eq!((inside.len(), w.garrison_room(P0, container)), (5, Some(0)));
    assert!(!hits(&mut w, inside[0], 2 * S).is_empty());
    assert_eq!(order(&mut w, CommandKind::Sell { building: container }), None);
    assert!(men.iter().all(|&m| w.entity(m).unwrap().inside.is_none()));
}

/// A finished tunnel has two RPG troopers in it, the next brings two more, and its gun fires.
#[test]
fn a_tunnel_brings_its_crew_and_shoots() {
    let mut w = skirmish(Faction::Gla);
    build(&mut w, "GLA Worker", "GLA Barracks", (60, 115));
    build(&mut w, "GLA Worker", "GLA Tunnel Network", (105, 105));
    let tunnel = the(&w, P0, "GLA Tunnel Network");
    assert_eq!((count(&w, "GLA RPG Trooper"), w.garrison_room(P0, tunnel)), (2, Some(8)));
    assert_eq!(order(&mut w, CommandKind::Evacuate { container: tunnel }), None);
    assert!(w.entities().filter(|e| e.def == def("GLA RPG Trooper")).all(|e| e.inside.is_none()));

    let mut w = scene(&[(0, "GLA Tunnel Network", 200, 200), (1, "GLA Technical", 200, 240)]);
    let tunnel = the(&w, P0, "GLA Tunnel Network");
    assert!(hits(&mut w, tunnel, S).len() >= 3);
}

/// The rocket defences fire in bursts: the EU's four and then two seconds' wait, the GLA's three
/// every two seconds. The EU's needs power.
#[test]
fn rocket_defences_fire_in_bursts() {
    let gaps = |name: &str, plant: bool| {
        let mut forces = vec![(0, name, 200, 200), (1, "APA Bunker", 200, 250)];
        forces.extend(plant.then_some((0, "EU Power Plant", 100, 250)));
        let mut w = scene(&forces);
        let gun = the(&w, P0, name);
        let at: Vec<u32> = hits(&mut w, gun, 5 * S).iter().map(|h| h.0).collect();
        at.windows(2).map(|p| p[1] - p[0]).take(5).collect::<Vec<_>>()
    };
    let short = S.div_ceil(4);
    assert_eq!(gaps("EU Rocket Turret", true), [short, short, short, 2 * S, short]);
    assert!(gaps("EU Rocket Turret", false).is_empty());
    let site = gaps("GLA Rocket Site", false);
    assert_eq!(site[..3].iter().sum::<u32>(), 2 * S, "{site:?}");
}

/// A Demo Trap isn't seen. An enemy who drives up to it is blown up with it, and so is the
/// owner's own beside it; it goes off when told to, but not while it is being built.
#[test]
fn a_demo_trap_waits() {
    let mut w = scene(&[
        (0, "GLA Demo Trap", 200, 200),
        (0, "GLA Scorpion Tank", 208, 200),
        (1, "GLA Scorpion Tank", 200, 260),
    ]);
    let (trap, foe) = (the(&w, P0, "GLA Demo Trap"), the(&w, P1, "GLA Scorpion Tank"));
    run(&mut w, 2);
    assert!(w.entity(trap).is_some());
    w.submit(P1, CommandKind::Move { units: vec![foe], target: Vec2::from_int(200, 232) });
    run(&mut w, 4);
    assert!(w.vision(P1).is_visible(Vec2::from_int(200, 200)), "in sight");
    assert!(!w.sees(P1, w.entity(trap).unwrap()) && !w.vision(P1).memory.contains_key(&trap));
    w.submit(P1, CommandKind::Move { units: vec![foe], target: Vec2::from_int(200, 196) });
    run(&mut w, 8);
    assert!(w.entity(trap).is_none() && w.entity(foe).is_none());
    assert_eq!(count(&w, "GLA Scorpion Tank"), 0);

    let mut w = scene(&[(0, "GLA Demo Trap", 200, 200), (1, "GLA Black Market", 200, 218)]);
    let (trap, market) = (the(&w, P0, "GLA Demo Trap"), the(&w, P1, "GLA Black Market"));
    let before = w.entity(market).unwrap().hp;
    assert_eq!(order(&mut w, CommandKind::Ability { units: vec![trap], slot: 0, aim: Aim::Here }), None);
    run(&mut w, 1);
    assert!(w.entity(trap).is_none());
    assert_eq!(before - w.entity(market).unwrap().hp, 40_000);
}

/// An airfield opens the way to the EU's tech lab as a war factory does.
#[test]
fn an_airfield_leads_to_the_tech_lab() {
    for (first, open) in [("EU Airfield", true), ("EU Barracks", false)] {
        let mut w = scene(&[(0, first, 100, 200), (0, "EU Bulldozer", 150, 250), (0, "EU Power Plant", 60, 260)]);
        let builder = the(&w, P0, "EU Bulldozer");
        let lab =
            CommandKind::Build { builder, def: def("EU Tech Lab"), pos: Vec2::from_int(200, 300), facing: Angle(0) };
        assert_eq!(order(&mut w, lab), (!open).then_some(Reject::NeedsBuilding));
    }
}

/// Every building a side has can be put up by its constructor, bar what a bus leaves behind.
#[test]
fn constructors_can_build_everything() {
    let r = rules();
    for f in Faction::ALL {
        let offers = r.def(r.starting_constructor(f)).builds;
        for (k, d) in r.defs.iter().enumerate().filter(|(_, d)| d.is_building() && d.faction == Some(f)) {
            if d.like.is_some() {
                continue;
            }
            assert_eq!(offers.contains(&DefId(k as u16)), d.build_ticks > 0, "{}", d.name);
        }
    }
}

/// A plane is trained onto a stand of its airfield and waits there.
fn plane(w: &mut World, field: EntityId, name: &str) -> EntityId {
    let had: Vec<_> = w.entities().map(|e| e.id).collect();
    assert_eq!(order(w, CommandKind::Train { producer: field, def: def(name) }), None, "{name}");
    for _ in 0..40 * S {
        w.step();
        if let Some(e) = w.entities().find(|e| e.def == def(name) && !had.contains(&e.id)) {
            assert!(!w.aloft(e), "{name} doesn't start on a stand");
            return e.id;
        }
    }
    panic!("no {name}");
}

fn landed(w: &World, jet: EntityId) -> bool {
    use g2_sim::entity::FlightPhase;
    matches!(w.entity(jet).unwrap().flight.unwrap().phase, FlightPhase::Parked { .. } | FlightPhase::Leaving { .. })
}

/// Runs until `jet` is on its stand again.
fn land(w: &mut World, jet: EntityId) -> u32 {
    for t in 0..60 * S {
        if landed(w, jet) {
            return t;
        }
        w.step();
    }
    panic!("never landed: {:?}", w.entity(jet).unwrap());
}

/// A fighter flies its load of four missiles at what it is sent at, comes home by itself, is
/// filled up in 8 s and only then goes again.
#[test]
fn a_plane_flies_its_load_and_comes_back_for_more() {
    let mut w = scene(&[(0, "EU Power Plant", 30, 330), (0, "EU Airfield", 80, 200)]);
    let field = the(&w, P0, "EU Airfield");
    let jet = plane(&mut w, field, "EU Fighter");
    let stand = w.entity(jet).unwrap().pos;
    run(&mut w, 15);
    assert_eq!(w.entity(jet).unwrap().pos, stand, "it waits on its stand");

    let mut w = scene(&[
        (0, "EU Power Plant", 30, 330),
        (0, "EU Airfield", 80, 200),
        (0, "EU Recon Trooper", 225, 200),
        (1, "GLA Tech Lab", 250, 200),
    ]);
    let (field, target) = (the(&w, P0, "EU Airfield"), the(&w, P1, "GLA Tech Lab"));
    let jet = plane(&mut w, field, "EU Fighter");
    let stand = w.entity(jet).unwrap().pos;
    let attack = CommandKind::Attack { units: vec![jet], target };
    assert_eq!(order(&mut w, attack.clone()), None);
    // The last it fires at the end of its pass takes a second more to get there.
    let out = hits(&mut w, jet, 6 * S);
    assert_eq!(out.len(), 4, "{out:?}");
    assert!(out.iter().all(|h| h.1 == target && h.2 == 10_000), "{out:?}");
    assert_eq!(w.load(w.entity(jet).unwrap()), Some((0, 4)));
    land(&mut w, jet);
    let e = w.entity(jet).unwrap();
    assert_eq!((e.pos, e.order), (stand, Order::Idle));
    // Sent off at once, it waits for its missiles.
    assert_eq!(order(&mut w, attack), None);
    let since = w.tick();
    run(&mut w, 7);
    assert!(landed(&w, jet));
    let out = hits(&mut w, jet, 12 * S);
    assert_eq!(out.len(), 4, "{out:?}");
    assert!(out[0].0 >= since + 8 * S - 10);
}

/// Planes roll out to the runway one behind the other and leave the ground at its far end; back
/// down, they roll to their stands. On the ground they are no planes in the air.
#[test]
fn planes_take_off_and_land_on_the_runway() {
    let w = scene(&[(0, "EU Power Plant", 30, 330), (0, "EU Airfield", 80, 200)]);
    let field = the(&w, P0, "EU Airfield");
    take_off_and_land(w, field);
}

/// The same from an airfield that was turned as it was placed: runway and stands turn with it.
#[test]
fn a_turned_airfield_has_its_runway_turned() {
    let facing = Angle::degrees(70);
    let builder = (0, "EU Bulldozer", 80, 240);
    let mut w = scene(&[(0, "EU Power Plant", 30, 330), (0, "EU Supply Center", 30, 290), builder]);
    let (builder, pos) = (the(&w, P0, "EU Bulldozer"), Vec2::from_int(80, 200));
    let build = CommandKind::Build { builder, def: def("EU Airfield"), pos, facing };
    assert_eq!(order(&mut w, build), None);
    let field = the(&w, P0, "EU Airfield");
    run(&mut w, 60 * S);
    assert!(w.entity(field).unwrap().is_complete());
    let [start, end] = w.runway(field).unwrap();
    // It runs along the building's side, a quarter turn from the front.
    assert!((end - start).bearing().off(Angle::degrees(160)).abs() < 200, "{start:?} {end:?}");
    take_off_and_land(w, field);
}

fn take_off_and_land(mut w: World, field: EntityId) {
    let jets = [plane(&mut w, field, "EU Fighter"), plane(&mut w, field, "EU Fighter")];
    let [start, end] = w.runway(field).unwrap();
    let away = CommandKind::Move { units: jets.to_vec(), target: Vec2::from_int(250, 200) };
    assert_eq!(order(&mut w, away), None);
    let near = |a: Vec2, b: Vec2, m: i64| a.distance(b) <= g2_sim::Fx::from_int(m);
    let (mut off, mut down) = ([None; 2], [None; 2]);
    let mut lined_up = [false; 2];
    for _ in 0..60 * S {
        let before = jets.map(|j| w.entity(j).unwrap().pos);
        w.step();
        for (k, &j) in jets.iter().enumerate() {
            let e = w.entity(j).unwrap();
            lined_up[k] |= e.pos == start;
            match (w.aloft(e), off[k], down[k]) {
                (true, None, _) => {
                    assert!(lined_up[k] && near(before[k], end, 3), "off at {:?}", e.pos);
                    off[k] = Some(w.tick());
                }
                (false, Some(_), None) => {
                    assert!(near(e.pos, start, 2) || near(e.pos, end, 2), "down at {:?}", e.pos);
                    down[k] = Some(w.tick());
                }
                (false, ..) => assert!(near(before[k], e.pos, 2), "it jumps"),
                _ => {}
            }
        }
    }
    let [a, b] = off.map(Option::unwrap);
    assert!(a.abs_diff(b) >= 10, "both at once");
    assert!(jets.iter().all(|&j| landed(&w, j)) && down.iter().all(Option::is_some));
}

/// Four planes an airfield, those on order counted; one shot down makes room for another. The
/// Longbow needs none.
#[test]
fn an_airfield_has_four_stands() {
    let mut w = scene(&[(0, "EU Power Plant", 30, 330), (0, "EU Airfield", 80, 200)]);
    let field = the(&w, P0, "EU Airfield");
    let train = |name| CommandKind::Train { producer: field, def: def(name) };
    for _ in 0..4 {
        assert_eq!(order(&mut w, train("EU Fighter")), None);
    }
    assert_eq!(order(&mut w, train("EU Fighter")), Some(Reject::NoStand));
    // And two seconds for the door each.
    run(&mut w, 90);
    let jets: Vec<_> = w.entities().filter(|e| e.def == def("EU Fighter")).map(|e| (e.id, e.pos)).collect();
    assert_eq!(jets.len(), 4);
    for (i, a) in jets.iter().enumerate() {
        assert!(jets[i + 1..].iter().all(|b| a.1.distance(b.1) > g2_sim::Fx::from_int(3)), "two on one stand");
    }
    assert_eq!(order(&mut w, train("EU Fighter")), Some(Reject::NoStand));
    assert_eq!(order(&mut w, train("EU Longbow")), None);
    assert_eq!(order(&mut w, train("EU Bomber")), Some(Reject::NeedsBuilding));
}

/// Without an airfield a plane stays up while it has something to fire, then loses a tenth of
/// its hit points a second; with another one it moves there.
#[test]
fn a_plane_without_an_airfield_runs_dry() {
    let forces = [
        (0, "EU Power Plant", 30, 330),
        (0, "EU Airfield", 80, 200),
        (0, "EU Recon Trooper", 225, 200),
        (1, "GLA Barracks", 250, 200),
        (0, "EU Airfield", 80, 120),
    ];
    for spare in [false, true] {
        let mut w = scene(&forces[..if spare { 5 } else { 4 }]);
        let field = w.entities().find(|e| e.def == def("EU Airfield")).unwrap().id;
        let target = the(&w, P1, "GLA Barracks");
        let jet = plane(&mut w, field, "EU Fighter");
        assert_eq!(order(&mut w, CommandKind::Attack { units: vec![jet], target }), None);
        run(&mut w, 1);
        assert_eq!(order(&mut w, CommandKind::Sell { building: field }), None);
        assert_eq!(hits(&mut w, jet, 6 * S).len(), 4);
        if spare {
            land(&mut w, jet);
            assert!(w.entity(jet).unwrap().pos.distance(Vec2::from_int(80, 120)) < g2_sim::Fx::from_int(20));
        } else {
            run(&mut w, 12);
            assert!(w.entity(jet).is_none(), "still flying");
        }
    }
}

/// Planes on the ground can be hit by what hits the ground, and go up with their airfield.
#[test]
fn planes_on_the_ground_are_targets() {
    let mut w = scene(&[
        (0, "EU Power Plant", 30, 330),
        (0, "EU Airfield", 80, 200),
        (1, "GLA Scorpion Tank", 80, 235),
        (1, "GLA Bomb Truck", 110, 235),
        (1, "GLA Bomb Truck", 120, 235),
    ]);
    let (field, tank) = (the(&w, P0, "EU Airfield"), the(&w, P1, "GLA Scorpion Tank"));
    let trucks: Vec<_> = w.entities().filter(|e| e.def == def("GLA Bomb Truck")).map(|e| e.id).collect();
    w.submit(P0, CommandKind::Train { producer: field, def: def("EU Fighter") });
    run(&mut w, 23);
    let jet = the(&w, P0, "EU Fighter");
    // Up in the air a shell can't be fired at it.
    let kill = CommandKind::Attack { units: vec![tank], target: jet };
    assert_eq!(order(&mut w, CommandKind::Move { units: vec![jet], target: Vec2::from_int(200, 200) }), None);
    run(&mut w, 6);
    w.submit(P1, kill.clone());
    let refused = (0..4).any(|_| {
        w.step();
        w.events().iter().any(|e| matches!(e, Event::Rejected { player: P1, reason: Reject::CannotAttack }))
    });
    assert!(refused, "a tank fires at a plane in the air");
    run(&mut w, 5);
    land(&mut w, jet);
    w.submit(P1, kill);
    assert!(!hits(&mut w, tank, 12 * S).is_empty(), "nor on its stand");

    let mut w = scene(&[
        (0, "EU Power Plant", 30, 330),
        (0, "EU Airfield", 80, 200),
        (1, "GLA Bomb Truck", 250, 235),
        (1, "GLA Bomb Truck", 260, 235),
    ]);
    let field = the(&w, P0, "EU Airfield");
    let jet = plane(&mut w, field, "EU Fighter");
    assert_eq!(trucks.len(), 2);
    let trucks: Vec<_> = w.entities().filter(|e| e.def == def("GLA Bomb Truck")).map(|e| e.id).collect();
    for (&t, x) in trucks.iter().zip([120, 160]) {
        w.submit(P1, CommandKind::Move { units: vec![t], target: Vec2::from_int(x, 200) });
    }
    run(&mut w, 12);
    // One after the other: the first's blast would set off the second.
    for t in trucks {
        w.submit(P1, CommandKind::Attack { units: vec![t], target: field });
        run(&mut w, 8);
    }
    assert!(w.entity(field).is_none(), "the airfield stands");
    assert!(w.entity(jet).is_none(), "its plane outlived it");
}

/// A plane never stands still in the air; with nothing to do it goes home after ten seconds, and
/// is mended there, 10 hit points a second.
#[test]
fn an_idle_plane_goes_home_and_is_mended() {
    let mut w = scene(&[(0, "EU Power Plant", 30, 330), (0, "EU Airfield", 80, 200), (1, "GLA RPG Trooper", 235, 200)]);
    let field = the(&w, P0, "EU Airfield");
    let jet = plane(&mut w, field, "EU Fighter");
    assert_eq!(order(&mut w, CommandKind::Move { units: vec![jet], target: Vec2::from_int(170, 200) }), None);
    run(&mut w, 1);
    let (mut last, mut low) = (Vec2::ZERO, i32::MAX);
    while !landed(&w, jet) {
        let e = w.entity(jet).unwrap();
        assert!(e.pos != last, "it hangs in the air");
        (last, low) = (e.pos, low.min(e.hp));
        w.step();
    }
    assert!(low < 16_000, "never hit");
    let hp = w.entity(jet).unwrap().hp;
    run(&mut w, 2);
    assert_eq!(w.entity(jet).unwrap().hp, (hp + 2_000).min(16_000));
    run(&mut w, 15);
    assert_eq!(order(&mut w, CommandKind::Move { units: vec![jet], target: Vec2::from_int(100, 330) }), None);
    run(&mut w, 9);
    assert!(!landed(&w, jet));
    assert!(land(&mut w, jet) > 5 * S);
    // Or sooner, when told to.
    assert_eq!(order(&mut w, CommandKind::Move { units: vec![jet], target: Vec2::from_int(100, 330) }), None);
    run(&mut w, 4);
    assert_eq!(order(&mut w, CommandKind::Repair { units: vec![jet], target: field }), None);
    assert!(land(&mut w, jet) < 7 * S);
}

/// One bomb from the bomber does two and a half times its 400 to a building, brought in at 480.
#[test]
fn the_bomber_drops_one_bomb() {
    let mut w = scene(&[
        (0, "EU Power Plant", 30, 330),
        (0, "EU Airfield", 80, 200),
        (0, "EU Tech Lab", 60, 290),
        (0, "EU Recon Trooper", 275, 200),
        (1, "GLA Barracks", 300, 200),
    ]);
    let (field, target) = (the(&w, P0, "EU Airfield"), the(&w, P1, "GLA Barracks"));
    let jet = plane(&mut w, field, "EU Bomber");
    assert_eq!(order(&mut w, CommandKind::Attack { units: vec![jet], target }), None);
    let out = hits(&mut w, jet, 5 * S);
    assert_eq!(out.iter().map(|h| h.2).collect::<Vec<_>>(), [100_000]);
    assert!(land(&mut w, jet) > 3 * S, "it comes home more slowly");
}

/// The Longbow's four missiles go at a tank first, then its gun while they are loaded; men get
/// the gun alone. It hovers, and needs no stand.
#[test]
fn the_longbow_uses_missiles_on_armour() {
    let fire = |target: &'static str| {
        let mut w = scene(&[(0, "EU Longbow", 200, 200), (1, target, 240, 200)]);
        let ship = the(&w, P0, "EU Longbow");
        let foe = the(&w, P1, target);
        let out = hits(&mut w, ship, 5 * S);
        assert!(out.iter().all(|h| h.1 == foe));
        out.into_iter().map(|h| h.2).collect::<Vec<_>>()
    };
    let tank = fire("GLA Scorpion Tank");
    assert_eq!(tank.iter().filter(|&&d| d == 5_000).count(), 4, "{tank:?}");
    assert!(tank.iter().all(|&d| d == 5_000 || d == 150), "{tank:?}");
    let man = fire("GLA Rebel");
    assert!(!man.is_empty() && man.iter().all(|&d| d == 600), "{man:?}");
}

/// The transport takes five men across a cliff or a river and lets them out where it is.
#[test]
fn the_air_transport_carries_five() {
    let mut forces = vec![(0, "APA Air Transport", 200, 200)];
    forces.extend((0..6).map(|k| (0, "APA Red Guard", 190 + 4 * k, 215)));
    let mut w = scene(&forces);
    let ship = the(&w, P0, "APA Air Transport");
    let men: Vec<_> = w.entities().filter(|e| e.def == def("APA Red Guard")).map(|e| e.id).collect();
    assert_eq!(order(&mut w, CommandKind::Garrison { units: men, container: ship }), None);
    run(&mut w, 5);
    assert_eq!(w.occupants(ship).len(), 5);
    let to = Vec2::from_int(120, 260);
    assert_eq!(order(&mut w, CommandKind::Move { units: vec![ship], target: to }), None);
    run(&mut w, 8);
    let riders = w.occupants(ship);
    assert_eq!(order(&mut w, CommandKind::Evacuate { container: ship }), None);
    for r in riders {
        let e = w.entity(r).unwrap();
        assert!(e.inside.is_none() && e.pos.distance(to) < g2_sim::Fx::from_int(20));
    }
}

/// The stealth plane is seen only by what detects it, or once it fires.
#[test]
fn the_stealth_plane_is_seen_when_it_fires() {
    let mut w = scene(&[
        (0, "EU Power Plant", 30, 330),
        (0, "EU Airfield", 80, 200),
        (0, "EU Recon Trooper", 225, 200),
        (1, "GLA Barracks", 250, 200),
        (1, "GLA RPG Trooper", 170, 200),
    ]);
    let science = w.rules.find_science("Stealth Helicopter").unwrap();
    assert_eq!(order(&mut w, CommandKind::BuyScience { science }), None);
    let (field, target) = (the(&w, P0, "EU Airfield"), the(&w, P1, "GLA Barracks"));
    let jet = plane(&mut w, field, "EU Stealth Helicopter");
    assert_eq!(order(&mut w, CommandKind::Attack { units: vec![jet], target }), None);
    let (mut seen, mut fired) = (None, None);
    for _ in 0..8 * S {
        w.step();
        if seen.is_none() && w.sees(P1, w.entity(jet).unwrap()) {
            seen = Some(w.tick());
        }
        if fired.is_none() && w.events().iter().any(|e| matches!(e, Event::Loosed { shooter, .. } if *shooter == jet)) {
            fired = Some(w.tick());
        }
    }
    assert!(fired.is_some() && seen >= fired, "seen {seen:?}, fired {fired:?}");
}

/// What Zero Hour gives a second gun against aircraft has one: gatlings and the gun truck.
#[test]
fn gatlings_reach_for_the_sky() {
    for (name, damage) in [("GLA Gun Truck", 250), ("APA Gatling Tank", 600), ("APA Gatling Turret", 250)] {
        let mut w = scene(&[(0, "EU Harvester", 200, 200), (1, "APA Power Plant", 300, 60), (1, name, 250, 200)]);
        let gun = the(&w, P1, name);
        let out = hits(&mut w, gun, 4 * S);
        assert!(out.len() > 3 && out.iter().all(|h| h.2 == damage), "{name}: {out:?}");
    }
}
