//! Which sounds may start: a few dozen at once, picked by how much they matter and how loud
//! they are where the player is looking, so a big battle stays readable instead of turning
//! into a roar. The rules are the genre's usual ones, the figures (`Cue::mix`) ours.

use std::collections::BTreeMap;

use bevy::prelude::Entity;

use super::Cue;

/// Sounds playing at once, voices and music aside.
pub const MOST: usize = 28;
/// How much louder than the quietest of its kind a sound must be to take its place: without a
/// margin two fights equally far away would keep cutting each other off.
const LOUDER: f32 = 1.25;

/// How a cue takes its place among the others.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mix {
    /// Volume at its loudest.
    pub level: f32,
    /// Of more sounds than fit, those of a lower one go first.
    pub priority: u8,
    /// How many of this cue may play at once.
    pub limit: usize,
    /// Seconds from one start to the next: closer together they only add up to noise.
    pub gap: f32,
}

struct Playing {
    entity: Entity,
    cue: Cue,
    gain: f32,
    until: f32,
}

#[derive(Default)]
pub struct Mixer {
    playing: Vec<Playing>,
    started: BTreeMap<Cue, f32>,
}

/// What a sound that may start pushes out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Admit {
    Free,
    Instead(Entity),
}

impl Mixer {
    /// Whether `cue` may start at `now` with `gain` (0-1: how near it is), and what has to stop
    /// for it.
    pub fn admit(&mut self, cue: Cue, gain: f32, now: f32) -> Option<Admit> {
        self.playing.retain(|p| p.until > now);
        let mix = cue.mix();
        if gain <= 0.0 || self.started.get(&cue).is_some_and(|&t| now < t + mix.gap) {
            return None;
        }
        let quietest = |a: &&Playing, b: &&Playing| a.gain.total_cmp(&b.gain);
        let same = self.playing.iter().filter(|p| p.cue == cue);
        if same.clone().count() >= mix.limit {
            let least = same.min_by(quietest)?;
            return (gain > least.gain * LOUDER).then_some(Admit::Instead(least.entity));
        }
        if self.playing.len() < MOST {
            return Some(Admit::Free);
        }
        let rank = |p: &Playing| p.cue.mix().priority;
        let least = self.playing.iter().min_by(|a, b| rank(a).cmp(&rank(b)).then(a.gain.total_cmp(&b.gain)))?;
        let below = rank(least) < mix.priority || (rank(least) == mix.priority && gain > least.gain * LOUDER);
        below.then_some(Admit::Instead(least.entity))
    }

    /// `entity` plays `cue` for `secs` from `now` on, in place of what `admit` named.
    pub fn start(&mut self, entity: Entity, cue: Cue, gain: f32, now: f32, secs: f32, admit: Admit) {
        if let Admit::Instead(e) = admit {
            self.playing.retain(|p| p.entity != e);
        }
        self.playing.push(Playing { entity, cue, gain, until: now + secs });
        self.started.insert(cue, now);
    }
}

#[cfg(test)]
mod tests {
    use super::super::Gun;
    use super::*;

    fn id(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    /// Starts `cue` if it may, `secs` long; what it pushed out.
    fn play(m: &mut Mixer, n: u32, cue: Cue, gain: f32, now: f32) -> Option<Admit> {
        let a = m.admit(cue, gain, now)?;
        m.start(id(n), cue, gain, now, 1.0, a);
        Some(a)
    }

    /// Of one kind only so many play at once and none on top of the last; one much nearer takes
    /// the furthest's place, one as far doesn't; when they are over there is room again.
    #[test]
    fn a_kind_keeps_to_its_limit() {
        let (mut m, cue) = (Mixer::default(), Cue::Shot(Gun::Rifle));
        let mix = cue.mix();
        assert_eq!(play(&mut m, 0, cue, 0.5, 0.0), Some(Admit::Free));
        assert_eq!(play(&mut m, 99, cue, 1.0, mix.gap / 2.0), None, "on top of the last");
        for n in 1..mix.limit as u32 {
            let gain = if n == 2 { 0.1 } else { 0.5 };
            assert_eq!(play(&mut m, n, cue, gain, n as f32 * mix.gap * 1.01), Some(Admit::Free));
        }
        let now = mix.limit as f32 * mix.gap * 1.01;
        assert_eq!(m.admit(cue, 0.1, now), None, "no nearer than any");
        assert_eq!(play(&mut m, 50, cue, 0.8, now), Some(Admit::Instead(id(2))));
        assert_eq!(play(&mut m, 51, cue, 0.05, 5.0), Some(Admit::Free), "the others are over");
        assert_eq!(m.admit(cue, 0.0, 9.0), None, "out of earshot");
    }

    /// With every place taken, what matters more cuts what matters least, and not the other way.
    #[test]
    fn what_matters_is_heard_over_the_battle() {
        let mut m = Mixer::default();
        let mut n = 0;
        // Fill it with everything but alerts, as often as each may play.
        for cue in Cue::ALL.into_iter().filter(|&c| c != Cue::Alert) {
            for k in 0..cue.mix().limit {
                if m.playing.len() < MOST {
                    n += 1;
                    let a = m.admit(cue, 0.6, k as f32 * 0.5).unwrap();
                    m.start(id(n), cue, 0.6, k as f32 * 0.5, 60.0, a);
                }
            }
        }
        assert_eq!(m.playing.len(), MOST);
        let lowest = m.playing.iter().map(|p| p.cue.mix().priority).min().unwrap();
        let Some(Admit::Instead(cut)) = m.admit(Cue::Alert, 1.0, 5.0) else { panic!("the alert isn't heard") };
        let cut = m.playing.iter().find(|p| p.entity == cut).unwrap();
        assert_eq!(cut.cue.mix().priority, lowest);
        m.playing.iter_mut().for_each(|p| p.cue = Cue::Alert);
        assert_eq!(m.admit(Cue::Shot(Gun::Laser), 1.0, 9.0), None, "a shot cuts no alert");
    }
}
