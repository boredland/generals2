//! What runs: a machine is heard to set off, and while it goes its kind is one steady sound,
//! louder the more of them are near the camera's focus: tracks, wheels, bikes, rotors, drones, jets and boats.
//! Under all of it blows a little wind. A player hears only what they see.

use std::collections::{BTreeMap, BTreeSet};

#[cfg(not(target_arch = "wasm32"))]
use bevy::audio::AudioSinkPlayback;
use bevy::audio::{AudioPlayer, PlaybackSettings, Volume};
use bevy::prelude::*;
use g2_sim::EntityId;

use super::{AudioSink, Cue, Engine, Muted, Sound, attenuation};
use crate::camera::RtsCamera;
use crate::sim::Sim;

/// A sound that goes on.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Bed {
    Engine(Engine),
    Wind,
}

impl Bed {
    pub const ALL: [Bed; 9] = [
        Bed::Engine(Engine::Tracks),
        Bed::Engine(Engine::Wheels),
        Bed::Engine(Engine::Bike),
        Bed::Engine(Engine::Rotor),
        Bed::Engine(Engine::Drone),
        Bed::Engine(Engine::Bees),
        Bed::Engine(Engine::Jet),
        Bed::Engine(Engine::Boat),
        Bed::Wind,
    ];

    /// Its name in the pack of recordings.
    pub fn key(self) -> &'static str {
        match self {
            Bed::Engine(Engine::Tracks) => "run-tracks",
            Bed::Engine(Engine::Wheels) => "run-wheels",
            Bed::Engine(Engine::Bike) => "run-bike",
            Bed::Engine(Engine::Rotor) => "run-rotor",
            Bed::Engine(Engine::Drone) => "run-drone",
            Bed::Engine(Engine::Bees) => "run-bees",
            Bed::Engine(Engine::Jet) => "run-jet",
            Bed::Engine(Engine::Boat) => "run-boat",
            Bed::Engine(Engine::Duck) => "run-duck",
            Bed::Wind => "wind",
        }
    }

    /// Its volume at its loudest: under the guns.
    pub fn level(self) -> f32 {
        match self {
            Bed::Engine(Engine::Tracks) => 0.2,
            Bed::Engine(Engine::Rotor) => 0.22,
            Bed::Engine(Engine::Jet) => 0.2,
            Bed::Engine(_) => 0.14,
            Bed::Wind => 0.05,
        }
    }
}

/// The beds' sounds, once they are there.
#[derive(Resource, Default)]
pub struct Beds(pub BTreeMap<Bed, Handle<Sound>>);

/// Ticks a machine counts as moving after its last step, and has to have stood for to be heard
/// setting off again: one that waits a moment in a queue doesn't start its engine anew.
const RUNS_ON: u32 = 6;
const STOOD: u32 = 45;
/// Ticks before it is there that something sent is heard coming down.
const DIVES: f32 = 27.0;

/// Where each machine was, the tick it last moved on (or was first seen) and whether it has
/// moved at all; what sent has been heard coming down; and the tick this was.
#[derive(Default)]
pub struct Seen {
    at: BTreeMap<EntityId, (g2_sim::Vec2, u32, bool)>,
    dived: BTreeSet<EntityId>,
    tick: Option<u32>,
}

impl Seen {
    /// Takes in the world as it is: which machines have just set off, and which drones come down on
    /// their targets. One seen for the first time hasn't set off unless somebody has just sent it,
    /// and neither has any in the first step of a match.
    pub fn observe(&mut self, world: &g2_sim::World) -> Vec<(Cue, EntityId, g2_sim::Vec2)> {
        let tick = world.tick();
        if self.tick == Some(tick) {
            return Vec::new();
        }
        if self.tick.is_none_or(|t| t > tick) {
            self.at.clear();
            self.dived.clear();
        }
        let begun = self.tick.is_some_and(|t| t < tick);
        self.tick = Some(tick);
        let (mut off, mut now) = (Vec::new(), BTreeMap::new());
        for e in world.entities().filter(|e| e.inside.is_none()) {
            let Some(engine) = Engine::of(world.rules.def(e.def)) else { continue };
            let sent = matches!(e.order, g2_sim::Order::Strike { .. });
            if sent && begun && !self.at.contains_key(&e.id) {
                off.push((if engine == Engine::Jet { Cue::Launch } else { Cue::Off(engine) }, e.id, e.pos));
            }
            if let g2_sim::Order::Strike { at, .. } = e.order
                && engine == Engine::Drone
                && e.pos.distance(at).to_f32() < world.rules.def(e.def).speed().to_f32() * DIVES
                && self.dived.insert(e.id)
            {
                off.push((Cue::Dive, e.id, e.pos));
            }
            let (was, moved, ever) = self.at.get(&e.id).copied().unwrap_or((e.pos, tick, false));
            let moves = was != e.pos;
            if moves && tick - moved > STOOD {
                off.push((Cue::Off(engine), e.id, e.pos));
            }
            now.insert(e.id, (e.pos, if moves { tick } else { moved }, ever || moves));
        }
        self.at = now;
        self.dived.retain(|id| self.at.contains_key(id));
        off
    }

    fn moves(&self, id: EntityId) -> bool {
        self.at.get(&id).is_some_and(|&(_, moved, ever)| ever && self.tick.is_some_and(|t| t - moved <= RUNS_ON))
    }
}

/// How loud a bed is with machines heard at `gains`: the first counts most, and a whole army
/// comes to the bed's own level and no more.
fn crowd(gains: impl Iterator<Item = f32>) -> f32 {
    1.0 - (-0.9 * gains.map(|g| g * g).sum::<f32>().sqrt()).exp()
}

/// A bed playing, and how far it is up (0-1).
#[derive(Component)]
pub struct Running {
    bed: Bed,
    up: f32,
    set: f32,
}

/// How fast a bed comes up and goes down, a share a second.
const SWELL: f32 = 1.6;

#[allow(clippy::too_many_arguments)]
pub fn run(
    mut commands: Commands,
    sim: Res<Sim>,
    mut heard: ResMut<crate::sim::Heard>,
    beds: Res<Beds>,
    ui: Option<Res<crate::menu::Ui>>,
    muted: Res<Muted>,
    settings: Option<Res<crate::settings::Settings>>,
    cam: Query<&RtsCamera>,
    time: Res<Time>,
    mut seen: Local<Seen>,
    mut running: Query<(Entity, &mut Running, Option<&mut AudioSink>)>,
) {
    let world = &sim.world;
    let vision = world.vision(sim.local);
    let sees = |p: g2_sim::Vec2| !sim.fog || vision.is_visible(p);
    let off = seen.observe(world);
    heard.0.extend(off.into_iter().filter(|o| sees(o.2)).map(|(cue, _, at)| (cue, Some(at))));

    let volume = settings.map_or(1.0, |s| f32::from(s.sound) / 100.0);
    let playing = ui.is_none_or(|u| u.screen == crate::menu::Screen::Match && !u.paused);
    let quiet = muted.0 || volume <= 0.0 || !playing || sim.speed == 0;
    let mut want: BTreeMap<Bed, f32> = BTreeMap::new();
    if let (false, false, Some(cam)) = (quiet, beds.0.is_empty(), cam.iter().next()) {
        let focus = Vec2::new(cam.pivot.x, cam.pivot.z);
        let mut near: BTreeMap<Engine, Vec<f32>> = BTreeMap::new();
        for e in world.entities().filter(|e| e.inside.is_none()) {
            let Some(engine) = Engine::of(world.rules.def(e.def)) else { continue };
            if engine == Engine::Duck {
                continue;
            }
            // What hovers has its rotor turning.
            if (matches!(engine, Engine::Rotor | Engine::Drone | Engine::Bees) || seen.moves(e.id)) && sees(e.pos) {
                let gain = attenuation(Vec2::new(e.pos.x.to_f32(), e.pos.y.to_f32()).distance(focus));
                near.entry(engine).or_default().push(gain);
            }
        }
        want = near.into_iter().map(|(engine, gains)| (Bed::Engine(engine), crowd(gains.into_iter()))).collect();
        want.insert(Bed::Wind, 1.0);
    }
    let step = time.delta_secs() * SWELL;
    let mut there = Vec::new();
    for (id, mut r, sink) in &mut running {
        there.push(r.bed);
        let to = want.get(&r.bed).copied().unwrap_or(0.0);
        r.up += (to - r.up).clamp(-step, step);
        if muted.0 || (r.up <= 0.0 && to <= 0.0) {
            commands.entity(id).despawn();
            continue;
        }
        let loud = r.up * r.bed.level() * volume;
        if (loud - r.set).abs() > 1e-3
            && let Some(mut sink) = sink
        {
            sink.set_volume(Volume::Linear(loud));
            r.set = loud;
        }
    }
    for (bed, to) in want {
        if to > 0.01
            && !there.contains(&bed)
            && let Some(sound) = beds.0.get(&bed)
        {
            commands.spawn((
                AudioPlayer(sound.clone()),
                PlaybackSettings::ONCE.with_volume(Volume::Linear(0.0)),
                Running { bed, up: 0.0, set: 0.0 },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use g2_rules::crater_ridge;
    use g2_sim::{CommandKind, Faction};

    /// A machine is heard to set off once for a drive, not at the start of the match, and again
    /// after it has stood a while; it moves until it is there.
    #[test]
    fn a_machine_sets_off_once_a_drive() {
        let mut sim = Sim::new(crater_ridge(), None, 3, Sim::players([Faction::Eu, Faction::Gla], false));
        let me = sim.local;
        let dozer = {
            let rules = sim.world.rules;
            sim.world.entities().find(|e| e.owner == Some(me) && rules.def(e.def).is_constructor()).unwrap()
        };
        assert!(Engine::of(sim.world.rules.def(dozer.def)).is_some());
        let (id, at) = (dozer.id, dozer.pos);
        let mut seen = Seen::default();
        let mut drive = |sim: &mut Sim, by: i64, ticks: usize| {
            let target = at + g2_sim::Vec2::from_int(by, 0);
            sim.order(CommandKind::Move { units: vec![id], target });
            let mut offs = 0;
            let mut moved = false;
            for _ in 0..ticks {
                sim.world.step();
                offs += seen.observe(&sim.world).iter().filter(|o| o.1 == id).count();
                assert!(seen.observe(&sim.world).is_empty(), "a step is taken in once");
                moved |= seen.moves(id);
            }
            (offs, moved, seen.moves(id))
        };
        assert_eq!(drive(&mut sim, 0, 90), (0, false, false), "it stands");
        assert_eq!(drive(&mut sim, 12, 600), (1, true, false), "there");
        assert_eq!(drive(&mut sim, 0, 600), (1, true, false), "and back");
    }

    /// A drone is heard as it leaves and as it comes down, each once.
    #[test]
    fn a_drone_is_heard_leaving_and_diving() {
        use g2_rules::ids::*;
        use g2_sim::mission::{Difficulty, Force, Goal, Mission, Objective, Side};
        let side = |faction| Side { faction, credits: 0, ai: None, general: None, builds: None };
        let forces = vec![
            Force::new(0, AOC_CC, 30, 370),
            Force::new(1, EU_CC, 370, 30),
            Force::new(0, AOC_GAMER, 100, 200),
            Force::new(0, AOC_VOLUNTEER, 140, 200),
            Force::new(1, APA_BUNKER, 165, 200),
        ];
        let mission = Mission {
            key: "test",
            name: "Test",
            map: "Crater Ridge",
            briefing: "",
            sides: Box::leak(Box::new([side(Faction::Aoc), side(Faction::Eu)])),
            forces: Box::leak(forces.into_boxed_slice()),
            objectives: Box::leak(Box::new([Objective { text: "", goal: Goal::Survive { ticks: 9_000 } }])),
            triggers: &[],
        };
        let rules = g2_sim::Rules { missions: Box::leak(Box::new([mission])), ..*g2_rules::rules() };
        let rules: &'static g2_sim::Rules = Box::leak(Box::new(rules));
        let setup = rules.missions[0].setup(crater_ridge(), 1, None);
        let mut world = g2_sim::World::with_mission(&setup, rules, g2_sim::MissionId(0), Difficulty::Normal);
        let (mut seen, mut heard) = (Seen::default(), Vec::new());
        let mut out = std::collections::BTreeSet::new();
        for _ in 0..400 {
            world.step();
            heard.extend(seen.observe(&world).into_iter().map(|h| h.0));
            out.extend(world.entities().filter(|e| e.def == AOC_FPV).map(|e| e.id));
        }
        let count = |c: Cue| heard.iter().filter(|&&h| h == c).count();
        assert!(out.len() >= 2, "two are sent: {heard:?}");
        assert_eq!((count(Cue::Off(Engine::Drone)), count(Cue::Dive)), (out.len(), out.len()), "{heard:?}");
    }

    /// What small propellers drive sounds of it, and what has a motor behind it of that.
    #[test]
    fn what_flies_sounds_of_what_drives_it() {
        let of = |name: &str| Engine::of(g2_rules::rules().defs.iter().find(|d| d.name == name).unwrap());
        for name in ["AOC FPV Drone", "AOC Babushka", "AOC Swatter", "AOC Lookout", "EU Spy Drone"] {
            assert_eq!(of(name), Some(Engine::Drone), "{name}");
        }
        for name in ["AOC Cruise Missile", "AOC Flamboyant", "AOC Attack 'Ems"] {
            assert_eq!(of(name), Some(Engine::Jet), "{name}");
        }
        assert_eq!((of("AOC Bee"), of("AOC Gamer")), (Some(Engine::Bees), None));
        assert_eq!(of("AOC Special Delivery"), Some(Engine::Wheels));
        assert_eq!((of("AOC Bathtub"), of("APA Flagship")), (Some(Engine::Boat), Some(Engine::Boat)));
        assert_eq!(of("AOC Rubber Duck"), Some(Engine::Duck));
    }

    /// More machines are louder, nearer ones too, and no army gets over the bed's own level.
    #[test]
    fn a_column_is_louder_than_a_tank() {
        let of = |n: usize, g: f32| crowd(std::iter::repeat_n(g, n));
        assert_eq!(of(0, 1.0), 0.0);
        assert!(of(1, 0.2) < of(1, 1.0) && of(1, 1.0) < of(6, 1.0) && of(200, 1.0) <= 1.0);
        assert!(of(1, 1.0) > 0.4, "one tank is heard");
    }
}
