//! The satellite link the AntiOrcCoalition flies its drones over, and its outages: what is
//! `Def::linked` sends nothing while the link is gone, and what flies hangs where it is. One
//! timetable for the whole match, and none without that side in it, so that the others' matches
//! draw no numbers for it. All of it is ours.

use crate::defs::{Effect, Faction};
use crate::entity::Entity;
use crate::world::{Event, TICKS_PER_SECOND, World};

/// No outage before this tick.
pub const FIRST: u32 = 300 * TICKS_PER_SECOND;
/// The shortest and the longest time from the end of one to the next.
pub const GAP: [u32; 2] = [150 * TICKS_PER_SECOND, 270 * TICKS_PER_SECOND];
/// How long before one everybody is told.
pub const WARNING: u32 = 8 * TICKS_PER_SECOND;
pub const LENGTH: u32 = 12 * TICKS_PER_SECOND;

/// An outage: the link is gone from tick `from` until `until`. Part of the state hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outage {
    pub from: u32,
    pub until: u32,
}

/// What there is to say about the link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Warning,
    Lost,
    Restored,
}

impl World {
    /// Draws the first outage, in a match that has any.
    pub(crate) fn plan_outages(&mut self, wanted: bool) {
        if wanted && self.players.iter().any(|p| p.faction == Faction::Aoc) {
            // Not always on the same tick.
            let from = FIRST + self.rng.below(GAP[1] - GAP[0] + 1);
            self.outage = Some(Outage { from, until: from + LENGTH });
        }
    }

    pub(crate) fn update_link(&mut self) {
        let (tick, Some(o)) = (self.tick, self.outage) else { return };
        let signal = match tick {
            t if t + WARNING == o.from => Signal::Warning,
            t if t == o.from => Signal::Lost,
            t if t == o.until => {
                let from = tick + GAP[0] + self.rng.below(GAP[1] - GAP[0] + 1);
                self.outage = Some(Outage { from, until: from + LENGTH });
                Signal::Restored
            }
            _ => return,
        };
        self.events.push(Event::Link(signal));
    }

    /// The outage everybody knows of by now: announced, or on.
    pub fn outage(&self) -> Option<Outage> {
        self.outage.filter(|o| self.tick + WARNING >= o.from && self.tick < o.until)
    }

    /// Whether the link is gone.
    pub fn link_down(&self) -> bool {
        self.outage.is_some_and(|o| (o.from..o.until).contains(&self.tick))
    }

    /// Whether `e` can do nothing without the link, and it is gone.
    pub fn cut_off(&self, e: &Entity) -> bool {
        self.link_down() && self.rules.def(e.def).linked && !self.wired(e)
    }

    /// Whether `e`, or what sent it as that was then, is flown over a fibre (`Effect::Wired`).
    pub fn wired(&self, e: &Entity) -> bool {
        match (&e.sent, e.owner) {
            (Some(s), _) => s.wired,
            (None, Some(owner)) => self.effects(owner, e.def).any(|x| x == Effect::Wired),
            _ => false,
        }
    }
}
