//! Half Past Zero's deterministic simulation.
//!
//! Rules for everything in this crate:
//! - No floating point in state or logic (`Fx` fixed point only; `to_f32` is for rendering).
//! - No `HashMap`/`HashSet` iteration and no system time, threads or IO.
//! - Iterate entities in index order; any new state field goes into `World::state_hash`.
//!
//! The same setup plus the same command list must give the same state hash on every
//! platform and build profile. `tests/determinism.rs` and the golden replay enforce that.

pub mod ability;
mod aboard;
mod acts;
pub mod ai;
mod avenge;
pub mod bridge;
pub mod command;
pub mod defs;
pub mod entity;
pub mod fixed;
mod flight;
pub mod fog;
mod gains;
mod hash;
mod lanes;
pub mod link;
pub mod map;
pub mod minefield;
pub mod mission;
pub mod nav;
pub mod net;
pub mod onslaught;
pub mod outfit;
mod pace;
pub mod powers;
pub mod replay;
pub mod rng;
pub mod sale;
pub mod sea;
mod sent;
pub mod sight;
pub mod train;
pub mod world;

pub use command::{Command, CommandKind, Reject};
pub use defs::{Armour, BuildingRole, Class, Cost, Def, DefId, Faction, General, GeneralId, Rules, Weapon};
pub use entity::{Entity, EntityId, GatherPhase, Order, PlayerId};
pub use fixed::{Angle, Fx, Vec2};
pub use map::{AiLevel, MapDef, MatchSetup, PlayerSetup};
pub use mission::MissionId;
pub use replay::Replay;
pub use world::{Event, Player, Stats, TICKS_PER_SECOND, World};

/// Runs a replay from its setup and reports the first checkpoint whose hash differs.
pub fn verify_replay(replay: &Replay, map: MapDef, rules: &'static Rules) -> Result<u64, Divergence> {
    let setup = MatchSetup { map, seed: replay.seed, players: replay.players.clone(), outages: replay.outages };
    let mut world = World::begin(&setup, rules, replay.mission);
    for c in &replay.commands {
        world.schedule(c.clone());
    }
    let mut checks = replay.hashes.iter().peekable();
    while world.tick() < replay.length_ticks {
        if let Some(&&(tick, expected)) = checks.peek()
            && tick == world.tick()
        {
            let actual = world.state_hash();
            if actual != expected {
                return Err(Divergence { tick, expected, actual });
            }
            checks.next();
        }
        world.step();
    }
    Ok(world.state_hash())
}

#[derive(Debug, PartialEq, Eq)]
pub struct Divergence {
    pub tick: u32,
    pub expected: u64,
    pub actual: u64,
}

/// Steps `world` to `length_ticks` and returns it with the recorded replay. `drive` runs before
/// every step to inject live input.
pub fn record(
    mut world: World,
    setup: &MatchSetup,
    length_ticks: u32,
    mut drive: impl FnMut(&mut World),
) -> (World, Replay) {
    while world.tick() < length_ticks {
        drive(&mut world);
        world.step();
    }
    let replay = world.replay(setup);
    (world, replay)
}
