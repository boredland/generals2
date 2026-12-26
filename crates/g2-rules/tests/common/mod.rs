//! Staged scenes: a mission places every unit and building exactly, and the test gives orders
//! through public commands.
#![allow(dead_code)]

use g2_rules::{crater_ridge, rules};
use g2_sim::command::Reject;
use g2_sim::mission::{Difficulty, Force, Goal, Mission, MissionId, Objective, Side};
use g2_sim::world::{Event, INPUT_DELAY};
use g2_sim::{
    CommandKind, DefId, EntityId, Faction, Fx, MapDef, MatchSetup, Order, PlayerId, PlayerSetup, Replay, Rules, Vec2,
    World, verify_replay,
};

pub const P0: PlayerId = PlayerId(0);
pub const P1: PlayerId = PlayerId(1);
pub const S: u32 = g2_sim::TICKS_PER_SECOND;

/// A match and what it takes to replay it.
pub struct Stage {
    pub w: World,
    pub setup: MatchSetup,
    pub rules: &'static Rules,
}

impl Stage {
    /// The match so far, through a replay file, ends in the same state.
    pub fn replays(&self) -> Replay {
        let replay = self.w.replay(&self.setup);
        let decoded = Replay::decode(&replay.encode()).unwrap();
        assert_eq!(decoded, replay);
        assert_eq!(verify_replay(&decoded, self.setup.map.clone(), self.rules), Ok(self.w.state_hash()));
        replay
    }
}

/// `sides` on `map` with $50,000 each and only `forces`; nobody wins within the hour.
pub fn stage_on(map: MapDef, sides: &[Faction], teams: &[u8], forces: Vec<Force>) -> Stage {
    let sides: Vec<_> = sides.iter().map(|&f| (f, None)).collect();
    let mut stage = seated(map, &sides, forces);
    if !teams.is_empty() {
        for (p, &team) in stage.setup.players.iter_mut().zip(teams) {
            p.team = team;
        }
        stage.w = World::with_mission(&stage.setup, stage.rules, MissionId(0), Difficulty::Normal);
    }
    stage
}

/// The same with a computer player where there is a level, every side for itself.
pub fn seated(map: MapDef, sides: &[(Faction, Option<g2_sim::AiLevel>)], forces: Vec<Force>) -> Stage {
    let sides = sides.iter().map(|&(faction, ai)| Side { faction, credits: 50_000, ai, general: None, builds: None });
    let mission = Mission {
        key: "test",
        name: "Test",
        map: "Crater Ridge",
        briefing: "",
        sides: Box::leak(sides.collect()),
        forces: Box::leak(forces.into_boxed_slice()),
        objectives: Box::leak(Box::new([Objective { text: "", goal: Goal::Survive { ticks: 3_600 * S } }])),
        triggers: &[],
    };
    let rules: &'static Rules = Box::leak(Box::new(Rules { missions: Box::leak(Box::new([mission])), ..*rules() }));
    let setup = rules.missions[0].setup(map, 1, None);
    Stage { w: World::with_mission(&setup, rules, MissionId(0), Difficulty::Normal), setup, rules }
}

/// The same on Crater Ridge, every side for itself.
pub fn stage(sides: &[Faction], forces: Vec<Force>) -> Stage {
    stage_on(crater_ridge(), sides, &[], forces)
}

/// A skirmish's real start on Crater Ridge, nobody a computer's.
pub fn skirmish(factions: [Faction; 2], credits: i64) -> MatchSetup {
    let player = |faction| PlayerSetup { faction, starting_credits: credits, ai: None, general: None, team: 0 };
    MatchSetup { map: crater_ridge(), seed: 1, players: factions.map(player).to_vec(), outages: true }
}

pub fn run(w: &mut World, ticks: u32) {
    (0..ticks).for_each(|_| w.step());
}

/// Steps until `done`, `limit` ticks at most; how many it took.
pub fn until(w: &mut World, limit: u32, what: &str, mut done: impl FnMut(&World) -> bool) -> u32 {
    for t in 0..limit {
        if done(w) {
            return t;
        }
        w.step();
    }
    panic!("{what}: not within {limit} ticks");
}

/// Gives `player`'s order and steps until it has run; why it was refused, if it was.
pub fn order(w: &mut World, player: PlayerId, kind: CommandKind) -> Vec<Reject> {
    w.submit(player, kind);
    let mut out = Vec::new();
    for _ in 0..=INPUT_DELAY {
        w.step();
        out.extend(w.events().iter().filter_map(|e| match *e {
            Event::Rejected { player: p, reason } if p == player => Some(reason),
            _ => None,
        }));
    }
    out
}

/// Sends `unit` to `to` and waits for it.
pub fn walk(w: &mut World, unit: EntityId, to: Vec2) {
    let owner = w.entity(unit).unwrap().owner.unwrap();
    assert_eq!(order(w, owner, CommandKind::Move { units: vec![unit], target: to }), vec![]);
    until(w, 120 * S, "arrival", |w| w.entity(unit).unwrap().order == Order::Idle);
}

pub fn all(w: &World, owner: impl Into<Option<PlayerId>>, def: DefId) -> Vec<EntityId> {
    let owner = owner.into();
    w.entities().filter(|e| e.owner == owner && e.def == def).map(|e| e.id).collect()
}

pub fn first(w: &World, owner: impl Into<Option<PlayerId>>, def: DefId) -> EntityId {
    *all(w, owner, def).first().unwrap_or_else(|| panic!("no {}", rules().def(def).name))
}

/// Whether `shooter` hit `target` in the last step.
pub fn hit(w: &World, shooter: EntityId, target: EntityId) -> bool {
    w.events().iter().any(|e| matches!(*e, Event::Hit { shooter: s, target: t, .. } if (s, t) == (shooter, target)))
}

/// Trains a `def` at `producer` and returns it.
pub fn train(w: &mut World, producer: EntityId, def: DefId) -> EntityId {
    let owner = w.entity(producer).unwrap().owner.unwrap();
    let old = all(w, owner, def);
    let new = |w: &World| all(w, owner, def).into_iter().find(|id| !old.contains(id));
    assert_eq!(order(w, owner, CommandKind::Train { producer, def }), vec![]);
    until(w, 120 * S, "training", |w| new(w).is_some());
    new(w).unwrap()
}

/// Crater Ridge cut in two by a river at x 190..210, crossed by two bridges: one at y 200 and
/// one far to the south at y 360.
pub fn river() -> MapDef {
    let mut map = g2_rules::crater_ridge();
    let (w, h) = g2_sim::nav::Grid::dims(map.width, map.height);
    let centre = |i: usize| g2_sim::nav::Grid::centre((i % w) as i32, (i / w) as i32);
    let water: Vec<bool> = (0..w * h).map(|i| (190..210).contains(&centre(i).x.floor_int())).collect();
    let deck = |y: i64| {
        move |i: usize| {
            let c = centre(i);
            (178..=222).contains(&c.x.floor_int()) && (c.y - Fx::from_int(y)).abs() <= Fx::from_int(6)
        }
    };
    let bridge = |y: i64| {
        let cells: Vec<u32> = (0..w * h).filter(|&i| deck(y)(i)).map(|i| i as u32).collect();
        let gap = cells.iter().copied().filter(|&i| water[i as usize]).collect();
        g2_sim::map::BridgeDef {
            a: Vec2::from_int(180, y),
            b: Vec2::from_int(220, y),
            width: Fx::from_int(12),
            hp: Some(2000),
            cells,
            gap,
        }
    };
    map.bridges = vec![bridge(200), bridge(360)];
    map.decks = (0..w * h).map(|i| deck(200)(i) || deck(360)(i)).collect();
    map.water = water.clone();
    map.terrain = (0..w * h).map(|i| water[i] && !map.decks[i]).collect();
    map
}
