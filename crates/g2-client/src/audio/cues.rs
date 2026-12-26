//! What there is to hear: the kinds of sound, how each takes its place among the others, and
//! what the sim's events call for.

use g2_sim::Armour;
use g2_sim::world::Event;

use super::mixer::Mix;
use crate::fx::Look;
use crate::sim::Sim;

/// How a shot sounds.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Gun {
    Rifle,
    /// Heavier rounds, one after the other.
    Machine,
    Cannon,
    Rocket,
    Flame,
    /// A hose of poison.
    Spray,
    Laser,
    /// What stops a machine without harming it.
    Pulse,
}

impl Gun {
    fn of(look: Look) -> Gun {
        match look {
            Look::Bullets { heavy: false } | Look::Mob => Gun::Rifle,
            Look::Bullets { heavy: true } => Gun::Machine,
            Look::Cannon { .. } | Look::Shell { .. } | Look::Strike { .. } => Gun::Cannon,
            Look::Rocket { .. } | Look::Bomb => Gun::Rocket,
            Look::Flame => Gun::Flame,
            Look::Toxin | Look::Hose => Gun::Spray,
            Look::Beam { .. } => Gun::Laser,
            Look::Ray { .. } => Gun::Pulse,
        }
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
    /// A unit or building destroyed.
    Kill {
        building: bool,
    },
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
    pub const ALL: [Cue; 26] = [
        Cue::Shot(Gun::Rifle),
        Cue::Shot(Gun::Machine),
        Cue::Shot(Gun::Cannon),
        Cue::Shot(Gun::Rocket),
        Cue::Shot(Gun::Flame),
        Cue::Shot(Gun::Spray),
        Cue::Shot(Gun::Laser),
        Cue::Shot(Gun::Pulse),
        Cue::Launch,
        Cue::Burst,
        Cue::Ping,
        Cue::Blast,
        Cue::Strike,
        Cue::Crush,
        Cue::Kill { building: false },
        Cue::Kill { building: true },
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
            Cue::Shot(Gun::Machine) => (0.24, 1, 5, 0.05),
            Cue::Shot(Gun::Cannon) => (0.35, 2, 5, 0.05),
            Cue::Shot(Gun::Rocket) => (0.32, 2, 5, 0.06),
            // These fire many times a second: their sounds overlap into one stream.
            Cue::Shot(Gun::Flame) => (0.22, 1, 4, 0.14),
            Cue::Shot(Gun::Spray) => (0.16, 1, 4, 0.14),
            Cue::Shot(Gun::Laser) => (0.26, 2, 4, 0.06),
            Cue::Shot(Gun::Pulse) => (0.18, 1, 3, 0.2),
            Cue::Launch => (0.4, 3, 4, 0.06),
            Cue::Burst => (0.34, 2, 5, 0.06),
            Cue::Ping => (0.12, 0, 3, 0.12),
            Cue::Blast => (0.55, 3, 6, 0.05),
            Cue::Strike => (0.85, 5, 4, 0.08),
            Cue::Crush => (0.4, 3, 3, 0.08),
            Cue::Rails => (0.34, 2, 3, 0.09),
            Cue::Horn => (0.5, 6, 1, 2.5),
            Cue::Kill { building: false } => (0.45, 4, 5, 0.05),
            Cue::Kill { building: true } => (0.7, 5, 3, 0.1),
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

    /// Its name among a player's own sounds (`EFFECTS` in `web/sounds.js`); `None` keeps ours.
    pub fn key(self) -> Option<&'static str> {
        Some(match self {
            Cue::Shot(Gun::Rifle) => "rifle",
            Cue::Shot(Gun::Machine) => "machine",
            Cue::Shot(Gun::Cannon) => "cannon",
            Cue::Shot(Gun::Rocket) => "rocket",
            Cue::Launch => "launch",
            Cue::Burst => "burst",
            Cue::Ping => "ping",
            Cue::Blast => "blast",
            Cue::Strike => "strike",
            Cue::Kill { building: true } => "building",
            Cue::Kill { building: false } => "unit",
            Cue::Cash => "cash",
            Cue::Click => "click",
            Cue::Refused => "refused",
            Cue::Promoted => "promoted",
            _ => return None,
        })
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
                | Cue::Crush
                | Cue::Kill { .. }
        )
    }

    /// Heard over and over, so it is played at a few pitches in turn.
    pub fn varies(self) -> bool {
        self.is_fight() || self == Cue::Rails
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
                    let gun = shooter.map_or(Gun::Rifle, |s| Gun::of(Look::of_hit(world, s)));
                    out.push((Cue::Shot(gun), Some(from)));
                    // One bullet in four rings off a vehicle.
                    let hard = matches!(world.rules.def(target_def).armour, Armour::Light | Armour::Heavy);
                    if hard
                        && matches!(gun, Gun::Rifle | Gun::Machine)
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
                    out.push((if burns { Cue::Burst } else { Cue::Kill { building: d.is_building() } }, Some(at)));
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
            Event::Washed { at, .. } if seen(at) => out.push((Cue::Shot(Gun::Spray), Some(at))),
            _ => {}
        }
    }
    out.extend(crate::trains::knocks(sim).into_iter().map(|at| (Cue::Rails, Some(at))));
    out
}
