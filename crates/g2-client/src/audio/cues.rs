//! What there is to hear: the kinds of sound, how each takes its place among the others, and
//! what the sim's events call for.

use g2_sim::defs::DamageKind;
use g2_sim::world::Event;
use g2_sim::{Armour, Def};

use super::mixer::Mix;
use crate::fx::Look;
use crate::sim::Sim;

/// How a shot sounds.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Gun {
    Rifle,
    /// Heavier rounds, one after the other.
    Machine,
    /// Barrels in a ring: a tearing burst.
    Gatling,
    /// One aimed round and its echo.
    Sniper,
    Cannon,
    /// The biggest tank guns.
    Heavy,
    Rocket,
    Flame,
    /// A hose of poison.
    Spray,
    Laser,
    /// A railgun's slug.
    Rail,
    /// What stops a machine without harming it.
    Pulse,
}

impl Gun {
    fn of(look: Look) -> Gun {
        match look {
            Look::Bullets { heavy: false } | Look::Mob => Gun::Rifle,
            Look::Bullets { heavy: true } => Gun::Machine,
            Look::Cannon { heavy: true } => Gun::Heavy,
            Look::Cannon { .. } | Look::Shell { .. } | Look::Strike { .. } => Gun::Cannon,
            Look::Rocket { .. } | Look::Bomb => Gun::Rocket,
            Look::Flame => Gun::Flame,
            Look::Toxin | Look::Hose => Gun::Spray,
            Look::Beam { rail: false } => Gun::Laser,
            Look::Beam { rail: true } => Gun::Rail,
            Look::Ray { .. } => Gun::Pulse,
        }
    }

    /// What `shooter` has just hit something with at once.
    fn of_hit(world: &g2_sim::World, shooter: &g2_sim::Entity) -> Gun {
        let (look, def) = (Look::of_hit(world, shooter), world.rules.def(shooter.def));
        let deployed = shooter.deploy == g2_sim::entity::DeployState::Deployed;
        match (look, def.weapon_for(deployed).map(|w| w.kind)) {
            _ if crate::fx::hits_from_top(def) => Gun::of(look),
            (Look::Bullets { .. }, Some(DamageKind::Gatling)) => Gun::Gatling,
            (Look::Bullets { .. } | Look::Cannon { .. }, Some(DamageKind::Sniper)) => Gun::Sniper,
            _ => Gun::of(look),
        }
    }
}

/// What a machine runs on, by the sound of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Engine {
    Tracks,
    Wheels,
    Bike,
    Rotor,
    /// Small propellers, wound up tight.
    Drone,
    Bees,
    Jet,
    /// An outboard motor, and the water it stirs.
    Boat,
    /// Nothing: it is heard to quack as it sets off, and makes no more noise about it.
    Duck,
}

impl Engine {
    /// What `def` runs on; `None` for who walks and what stands.
    pub fn of(def: &Def) -> Option<Engine> {
        if !def.is_unit() {
            return None;
        }
        Some(match def.armour {
            _ if def.name == "AOC Bee" => Engine::Bees,
            _ if def.name == "AOC Rubber Duck" => Engine::Duck,
            _ if def.floats => Engine::Boat,
            _ if def.flies() && (def.linked || def.name.ends_with(" Drone") || def.name == "AOC Lookout") => {
                Engine::Drone
            }
            // Missiles that are things of their own.
            _ if def.flies() && def.name.starts_with("AOC ") => Engine::Jet,
            _ if def.jet.is_some() || def.is_support_jet() => Engine::Jet,
            _ if def.flies() => Engine::Rotor,
            Armour::Heavy => Engine::Tracks,
            Armour::Light if def.name.contains("Cycle") => Engine::Bike,
            Armour::Light => Engine::Wheels,
            _ => return None,
        })
    }
}

/// Something worth hearing, by kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Cue {
    /// A direct-fire shot.
    Shot(Gun),
    /// An artillery shell leaving the barrel.
    Launch,
    /// A tank's shell or a rocket going off.
    Burst,
    /// A bullet off armour.
    Ping,
    /// A shell landing.
    Blast,
    /// What a power sent coming down, or a charge going off.
    Strike,
    /// Someone under a tank's tracks.
    Crush,
    /// The wheels of a train on a joint of the rails, and what it says to those in its way.
    Rails,
    Horn,
    /// A soldier killed.
    Fall,
    /// A vehicle, an aircraft or a building destroyed.
    Kill {
        building: bool,
    },
    /// A machine setting off.
    Off(Engine),
    /// A drone coming down on its target.
    Dive,
    /// The satellite link lost, or a drone's.
    Static,
    /// One of our units rolled out, or one of our researches finished.
    Ready,
    /// One of our buildings finished.
    Built,
    /// A collector unloaded at one of our depots.
    Cash,
    /// An order or a menu choice acknowledged.
    Click,
    /// One of our orders refused (no money, bad placement).
    Refused,
    /// One of our units reached a new rank.
    Promoted,
    /// Bad news from the announcer (`alerts`): a warning over the battle.
    Alert,
    /// Good news from the announcer.
    News,
}

impl Cue {
    pub const ALL: [Cue; 42] = [
        Cue::Shot(Gun::Rifle),
        Cue::Shot(Gun::Machine),
        Cue::Shot(Gun::Gatling),
        Cue::Shot(Gun::Sniper),
        Cue::Shot(Gun::Cannon),
        Cue::Shot(Gun::Heavy),
        Cue::Shot(Gun::Rocket),
        Cue::Shot(Gun::Flame),
        Cue::Shot(Gun::Spray),
        Cue::Shot(Gun::Laser),
        Cue::Shot(Gun::Rail),
        Cue::Shot(Gun::Pulse),
        Cue::Launch,
        Cue::Burst,
        Cue::Ping,
        Cue::Blast,
        Cue::Strike,
        Cue::Crush,
        Cue::Fall,
        Cue::Kill { building: false },
        Cue::Kill { building: true },
        Cue::Off(Engine::Tracks),
        Cue::Off(Engine::Wheels),
        Cue::Off(Engine::Bike),
        Cue::Off(Engine::Rotor),
        Cue::Off(Engine::Drone),
        Cue::Off(Engine::Bees),
        Cue::Off(Engine::Jet),
        Cue::Off(Engine::Boat),
        Cue::Off(Engine::Duck),
        Cue::Dive,
        Cue::Static,
        Cue::Ready,
        Cue::Built,
        Cue::Cash,
        Cue::Click,
        Cue::Refused,
        Cue::Promoted,
        Cue::Alert,
        Cue::News,
        Cue::Rails,
        Cue::Horn,
    ];

    /// Level, priority, how many at once and seconds between two: gunfire under the blasts, what
    /// concerns the player above the battle.
    pub fn mix(self) -> Mix {
        let (level, priority, limit, gap) = match self {
            Cue::Shot(Gun::Rifle) => (0.22, 1, 6, 0.045),
            Cue::Shot(Gun::Machine) => (0.24, 1, 5, 0.06),
            Cue::Shot(Gun::Gatling) => (0.24, 1, 5, 0.09),
            Cue::Shot(Gun::Sniper) => (0.34, 2, 3, 0.1),
            Cue::Shot(Gun::Cannon) => (0.35, 2, 5, 0.05),
            Cue::Shot(Gun::Heavy) => (0.42, 3, 5, 0.06),
            Cue::Shot(Gun::Rocket) => (0.32, 2, 5, 0.06),
            // These fire many times a second: their sounds overlap into one stream.
            Cue::Shot(Gun::Flame) => (0.22, 1, 4, 0.2),
            Cue::Shot(Gun::Spray) => (0.16, 1, 4, 0.2),
            Cue::Shot(Gun::Laser) => (0.26, 2, 4, 0.06),
            Cue::Shot(Gun::Rail) => (0.36, 2, 4, 0.06),
            Cue::Shot(Gun::Pulse) => (0.18, 1, 3, 0.2),
            Cue::Launch => (0.4, 3, 4, 0.06),
            Cue::Burst => (0.34, 2, 5, 0.06),
            Cue::Ping => (0.12, 0, 3, 0.12),
            Cue::Blast => (0.45, 3, 6, 0.05),
            Cue::Strike => (0.6, 5, 4, 0.08),
            Cue::Crush => (0.4, 3, 3, 0.08),
            Cue::Rails => (0.34, 2, 3, 0.09),
            Cue::Horn => (0.5, 6, 1, 2.5),
            Cue::Fall => (0.26, 3, 3, 0.15),
            Cue::Kill { building: false } => (0.45, 4, 5, 0.05),
            Cue::Kill { building: true } => (0.5, 5, 3, 0.1),
            // A column setting off is a few engines, not one each.
            Cue::Off(Engine::Jet) => (0.3, 2, 2, 0.5),
            Cue::Off(Engine::Drone | Engine::Bees) => (0.2, 2, 3, 0.15),
            Cue::Off(_) => (0.24, 2, 3, 0.3),
            Cue::Dive => (0.26, 3, 3, 0.12),
            Cue::Static => (0.34, 5, 2, 0.3),
            Cue::Cash => (0.15, 6, 2, 0.08),
            Cue::Ready | Cue::Built | Cue::Promoted => (0.45, 7, 1, 0.4),
            Cue::Click => (0.3, 8, 2, 0.03),
            // A clipped buzz: dense, so it sits lower than the click.
            Cue::Refused => (0.18, 8, 1, 0.2),
            Cue::Alert => (0.5, 9, 1, 0.5),
            Cue::News => (0.4, 9, 1, 0.5),
        };
        Mix { level, priority, limit, gap }
    }

    /// Its name in the pack of recordings (`sound/sounds.toml`), which may lack it.
    pub fn key(self) -> &'static str {
        match self {
            Cue::Shot(Gun::Rifle) => "rifle",
            Cue::Shot(Gun::Machine) => "machine",
            Cue::Shot(Gun::Gatling) => "gatling",
            Cue::Shot(Gun::Sniper) => "sniper",
            Cue::Shot(Gun::Cannon) => "cannon",
            Cue::Shot(Gun::Heavy) => "heavy",
            Cue::Shot(Gun::Rocket) => "rocket",
            Cue::Shot(Gun::Flame) => "flame",
            Cue::Shot(Gun::Spray) => "spray",
            Cue::Shot(Gun::Laser) => "laser",
            Cue::Shot(Gun::Rail) => "rail",
            Cue::Shot(Gun::Pulse) => "pulse",
            Cue::Launch => "launch",
            Cue::Burst => "burst",
            Cue::Ping => "ping",
            Cue::Blast => "blast",
            Cue::Strike => "strike",
            Cue::Crush => "crush",
            Cue::Fall => "fall",
            Cue::Kill { building: true } => "building",
            Cue::Kill { building: false } => "unit",
            Cue::Off(Engine::Tracks) => "off-tracks",
            Cue::Off(Engine::Wheels) => "off-wheels",
            Cue::Off(Engine::Bike) => "off-bike",
            Cue::Off(Engine::Rotor) => "off-rotor",
            Cue::Off(Engine::Drone) => "off-drone",
            Cue::Off(Engine::Bees) => "off-bees",
            Cue::Off(Engine::Jet) => "off-jet",
            Cue::Off(Engine::Boat) => "off-boat",
            Cue::Off(Engine::Duck) => "off-duck",
            Cue::Dive => "dive",
            Cue::Static => "static",
            Cue::Ready => "ready",
            Cue::Built => "built",
            Cue::Cash => "cash",
            Cue::Click => "click",
            Cue::Refused => "refused",
            Cue::Promoted => "promoted",
            Cue::Alert => "alert",
            Cue::News => "news",
            Cue::Rails => "rails",
            Cue::Horn => "horn",
        }
    }

    /// Whether it is part of a fight, for the music.
    pub fn is_fight(self) -> bool {
        matches!(
            self,
            Cue::Shot(_)
                | Cue::Launch
                | Cue::Burst
                | Cue::Ping
                | Cue::Blast
                | Cue::Strike
                | Cue::Dive
                | Cue::Crush
                | Cue::Fall
                | Cue::Kill { .. }
        )
    }

    /// Heard over and over, so it is played at a few pitches in turn.
    pub fn varies(self) -> bool {
        self.is_fight() || matches!(self, Cue::Off(_) | Cue::Rails)
    }
}

/// The cues in the sim's latest step the local player may hear. Combat is heard where one end
/// of it is visible (fog off: everywhere); production, construction, deliveries and refusals
/// only for the local player, so the enemy's base gives nothing away.
pub fn sim_cues(sim: &Sim) -> Vec<(Cue, Option<g2_sim::Vec2>)> {
    let world = &sim.world;
    let me = sim.local;
    let vision = world.vision(me);
    let seen = |p: g2_sim::Vec2| !sim.fog || vision.is_visible(p);
    let mut out = Vec::new();
    for e in world.events() {
        match *e {
            Event::Hit { shooter, target, at, killed, splash, target_def, .. } => {
                let shooter = world.entity(shooter);
                let from = shooter.map_or(at, |s| s.pos);
                if !seen(at) && !seen(from) {
                    continue;
                }
                if !splash {
                    // It sounds as it looks (`fx::Look`).
                    let gun = shooter.map_or(Gun::Rifle, |s| Gun::of_hit(world, s));
                    out.push((Cue::Shot(gun), Some(from)));
                    // One bullet in four rings off a vehicle.
                    let hard = matches!(world.rules.def(target_def).armour, Armour::Light | Armour::Heavy);
                    if hard
                        && matches!(gun, Gun::Rifle | Gun::Machine | Gun::Gatling)
                        && (world.tick() / 3 + target.index).is_multiple_of(4)
                    {
                        out.push((Cue::Ping, Some(at)));
                    }
                }
                // A man run over is heard as that (below); a vehicle goes up as well, and at once.
                let crushed = world.events().iter().any(|e| matches!(e, Event::RunOver { man, .. } if *man == target));
                if killed && !(crushed && world.rules.def(target_def).armour == Armour::Infantry) {
                    // One that burns first is heard to go up when it does (`view::burn`).
                    let d = world.rules.def(target_def);
                    let burns = d.is_unit() && !crushed && crate::fx::burns(d, target).is_some();
                    let cue = match d.armour {
                        _ if burns => Cue::Burst,
                        Armour::Infantry => Cue::Fall,
                        // Interference brings it down: that is heard first.
                        _ if d.flies() && shooter.is_some_and(|s| Gun::of_hit(world, s) == Gun::Pulse) => Cue::Static,
                        _ => Cue::Kill { building: d.is_building() },
                    };
                    out.push((cue, Some(at)));
                }
            }
            Event::Loosed { def, from, at, .. } if seen(from) || seen(at) => {
                out.push((Cue::Shot(Gun::of(Look::of_bolt(world.rules.def(def)))), Some(from)));
            }
            Event::RunOver { at, .. } if seen(at) => out.push((Cue::Crush, Some(at))),
            Event::HitByTrain { at, def, .. } if seen(at) => {
                let d = world.rules.def(def);
                let man = d.armour == Armour::Infantry && d.is_unit();
                out.push((if man { Cue::Crush } else { Cue::Kill { building: d.is_building() } }, Some(at)));
                out.push((Cue::Horn, Some(at)));
            }
            Event::Struck { at, .. } if seen(at) => out.push((Cue::Burst, Some(at))),
            Event::Fired { from, .. } if seen(from) => out.push((Cue::Launch, Some(from))),
            Event::Landed { at, source, .. } if seen(at) => {
                let strike = matches!(Look::of_shell(world, source), Look::Strike { .. });
                out.push((if strike { Cue::Strike } else { Cue::Blast }, Some(at)));
            }
            Event::FieldLanded { at, hostile: true, .. } if seen(at) => out.push((Cue::Blast, Some(at))),
            Event::AbilityUsed { player, at, .. } if player == me => out.push((Cue::Click, Some(at))),
            Event::Produced { player, .. } | Event::Researched { player, .. } if player == me => {
                out.push((Cue::Ready, None))
            }
            Event::Completed { player, .. } if player == me => out.push((Cue::Built, None)),
            // Ours always, the enemy's where it lands in sight: a power is a big moment.
            Event::PowerUsed { player, at, .. } if player == me || seen(at) => out.push((Cue::Launch, Some(at))),
            Event::Delivered { player, depot, .. } if player == me => {
                out.push((Cue::Cash, world.entity(depot).map(|d| d.pos)));
            }
            Event::Sold { player, at, .. } if player == me => out.push((Cue::Cash, Some(at))),
            Event::Rejected { player, .. } if player == me => out.push((Cue::Refused, None)),
            Event::Promoted { player, at, .. } if player == me => out.push((Cue::Promoted, Some(at))),
            Event::Ranked { player, .. } if player == me => out.push((Cue::Promoted, None)),
            Event::Learnt { player, .. } if player == me => out.push((Cue::Ready, None)),
            Event::Bounty { player, at, .. } if player == me => out.push((Cue::Cash, Some(at))),
            Event::Garrisoned { player, at, .. } if player == me => out.push((Cue::Click, Some(at))),
            Event::Fitted { player, at, .. } if player == me => out.push((Cue::Ready, Some(at))),
            Event::Cleared { player, at, .. } if player == me => out.push((Cue::Click, Some(at))),
            Event::Link(g2_sim::link::Signal::Lost) => out.push((Cue::Static, None)),
            Event::Washed { at, .. } if seen(at) => out.push((Cue::Shot(Gun::Spray), Some(at))),
            _ => {}
        }
    }
    out.extend(crate::trains::knocks(sim).into_iter().map(|at| (Cue::Rails, Some(at))));
    out
}
