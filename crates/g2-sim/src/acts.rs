//! What a unit does to one enemy with its hands (`AbilityKind::Act`): capturing and disabling
//! buildings, stealing money and vehicles, sabotage and charges. `ability.rs` walks it there;
//! while it is busy (`Entity::busy_until`) this keeps the time, and what everyone finished in a
//! tick is done together after the shots (`World::resolve_acts`).

use crate::defs::{Act, BuildingRole, StatusEffect, StatusKind};
use crate::entity::{EntityId, Order, PlayerId, Route};
use crate::world::{Event, PendingBlast, STEALTH_REVEAL_TICKS, ShellSource, World};

/// src: Zero Hour's `AwardXPForTriggering` for a building captured and for money stolen.
const EXPERIENCE: u32 = 20;

impl World {
    /// Whether `act` can be done to `target` as it stands.
    pub(crate) fn can_do(&self, act: Act, target: EntityId) -> bool {
        self.entities.get(target).is_some_and(|t| t.hp > 0 && t.is_complete() && act.takes(self.rules.def(t.def)))
    }

    /// Whether `vehicle` stands about with its crew dead (`Act::Unman`), for any infantry to get
    /// into (`CommandKind::Garrison`).
    pub fn crewless(&self, vehicle: EntityId) -> bool {
        self.entities.get(vehicle).is_some_and(|v| v.owner.is_none() && v.hp > 0 && self.rules.def(v.def).is_unit())
    }

    /// Whether one of `player`'s can do `act`, for which the target need not be an enemy's
    /// (`Act::any_side`), to `target`.
    pub(crate) fn open_to(&self, act: Act, player: PlayerId, target: EntityId) -> bool {
        match act {
            Act::Disguise => true,
            Act::Trap { .. } => {
                self.entities.get(target).is_some_and(|t| !self.hostile(player, t.owner) && t.trap.is_none())
            }
            _ => self.crewless(target),
        }
    }

    /// Another tick of unit `id` being at something that takes `ticks`: whether it is done. A
    /// stealthy unit is seen at it.
    pub(crate) fn busy(&mut self, id: EntityId, ticks: u32) -> bool {
        let tick = self.tick;
        let stealthy = self.stealthy(self.entities.get(id).unwrap());
        let e = self.entities.get_mut(id).unwrap();
        e.route = Route::default();
        if stealthy {
            e.revealed_until = Some(tick + STEALTH_REVEAL_TICKS);
        }
        if e.busy_until == 0 {
            e.busy_until = tick + ticks;
        }
        tick >= e.busy_until
    }

    /// One tick of `AbilityKind::Earn`.
    pub(crate) fn earn_step(&mut self, id: EntityId, ticks: u32, credits: [i64; 4], every: u32) {
        if !self.busy(id, ticks + every) {
            return;
        }
        let tick = self.tick;
        let credits = credits[self.rank(self.entities.get(id).unwrap()) as usize];
        let e = self.entities.get_mut(id).unwrap();
        e.busy_until = tick + every;
        let owner = e.owner.unwrap().0 as usize;
        self.players[owner].credits += credits;
        self.stats[owner].earned += credits;
        self.gain_experience(id, 1);
    }

    /// Charges stuck to something go where it is and are lost with it; those waiting for the
    /// word are lost with who set them.
    pub(crate) fn carry_charges(&mut self) {
        let entities = &self.entities;
        let alive = |id: EntityId| entities.get(id).filter(|e| e.hp > 0);
        self.blasts.retain_mut(|b| {
            let Some(on) = b.on else { return true };
            let Some(e) = alive(on) else { return false };
            b.at = e.pos;
            b.lands != u32::MAX || alive(b.shooter).is_some()
        });
    }

    /// Everything finished this tick takes effect. Two players who would have the same thing
    /// in one tick both fail, so that it doesn't matter who was asked first.
    pub(crate) fn resolve_acts(&mut self) {
        let acts = core::mem::take(&mut self.acts);
        let taking = |a: &Act| matches!(a, Act::Capture | Act::Hijack | Act::Unman | Act::Rig { .. } | Act::Tow);
        let owner = |w: &World, id: EntityId| w.entities.get(id).and_then(|e| e.owner);
        let owners: Vec<Option<PlayerId>> = acts.iter().map(|a| owner(self, a.0)).collect();
        let contested = |k: usize| {
            taking(&acts[k].2)
                && acts.iter().zip(&owners).any(|(b, o)| b.1 == acts[k].1 && taking(&b.2) && *o != owners[k])
        };
        let clear: Vec<bool> = (0..acts.len()).map(|k| !contested(k)).collect();
        for (k, &(unit, target, act)) in acts.iter().enumerate() {
            // Both may be gone or changed hands by now: a unit shot while at it, a building
            // another of the same player's has just taken.
            let Some(player) = owner(self, unit).filter(|_| clear[k] && self.entities.get(unit).unwrap().hp > 0) else {
                continue;
            };
            let victim = owner(self, target);
            let free =
                act == Act::Hijack && self.crewless(target) || act.any_side() && self.open_to(act, player, target);
            if !free && !self.hostile(player, victim) || !self.can_do(act, target) {
                continue;
            }
            self.done(unit, player, target, victim, act);
        }
    }

    fn done(&mut self, unit: EntityId, player: PlayerId, target: EntityId, victim: Option<PlayerId>, act: Act) {
        let tick = self.tick;
        let (at, def) = {
            let t = self.entities.get(target).unwrap();
            (t.pos, t.def)
        };
        match act {
            Act::Trap { blast } => self.entities.get_mut(target).unwrap().trap = Some((player, blast)),
            Act::Capture if self.spring_trap(target, Some(unit)) => return,
            Act::Capture => {
                self.hand_over(target, Some(player));
                self.gain_experience(unit, EXPERIENCE);
            }
            Act::Hijack => {
                self.hand_over(target, Some(player));
                self.spend(unit);
            }
            Act::Unman => self.hand_over(target, None),
            Act::Tow => self.hand_over(target, Some(player)),
            Act::Bug { ticks } => self.bug(player, target, ticks),
            Act::Rig { .. } if !self.crewless(target) => return,
            Act::Rig { .. } => {
                self.outfit_done(unit, player, target, act);
                self.hand_over(target, Some(player));
                self.spend(unit);
            }
            Act::Knife { .. } | Act::Disguise => self.outfit_done(unit, player, target, act),
            Act::Storm => {}
            Act::Disable { ticks, .. } => self.stun(target, ticks),
            Act::Steal { credits } => {
                self.steal(player, victim, credits);
                self.gain_experience(unit, EXPERIENCE);
            }
            Act::Sabotage { ticks, credits } => {
                match self.rules.def(def).role() {
                    Some(BuildingRole::SupplyCenter) => self.steal(player, victim, credits),
                    Some(BuildingRole::PowerPlant) => {
                        let plants: Vec<EntityId> = self
                            .entities
                            .iter()
                            .filter(|e| {
                                e.owner == victim && self.rules.def(e.def).role() == Some(BuildingRole::PowerPlant)
                            })
                            .map(|e| e.id)
                            .collect();
                        for p in plants {
                            self.stun(p, ticks);
                        }
                    }
                    // It has to start over.
                    Some(BuildingRole::Superweapon) => {
                        let kind = self.rules.kind(def);
                        let powers = victim.map_or(Vec::new(), |v| self.powers_of(v));
                        let wait = powers.iter().flatten().find(|p| p.requires == Some(kind)).map(|p| p.cooldown_ticks);
                        if let Some(wait) = wait {
                            self.entities.get_mut(target).unwrap().launch_at = Some(tick + wait);
                        }
                    }
                    _ => self.stun(target, ticks),
                }
                self.spend(unit);
            }
            Act::Charge { fuse, blast } => {
                let lands = fuse.map_or(u32::MAX, |f| tick + f);
                let source = ShellSource::Blast { def: self.entities.get(unit).unwrap().def };
                self.blasts.push(PendingBlast {
                    shooter: unit,
                    owner: player,
                    source,
                    at,
                    lands,
                    blast,
                    on: Some(target),
                    launch: None,
                });
            }
        }
        self.events.push(Event::Done { player, unit, target, at, act });
    }

    fn stun(&mut self, id: EntityId, ticks: u32) {
        let tick = self.tick;
        self.entities.get_mut(id).unwrap().add_status(StatusEffect { kind: StatusKind::Stun, percent: 0, ticks }, tick);
    }

    pub(crate) fn steal(&mut self, player: PlayerId, victim: Option<PlayerId>, credits: i64) {
        let Some(v) = victim else { return };
        let from = &mut self.players[v.0 as usize].credits;
        let taken = credits.min(*from).max(0);
        *from -= taken;
        self.players[player.0 as usize].credits += taken;
        self.stats[player.0 as usize].earned += taken;
        self.stats[v.0 as usize].stolen += taken;
    }

    /// `unit` is used up in what it did: gone, but not lost to anyone, and without the blast it
    /// may have in it.
    fn spend(&mut self, unit: EntityId) {
        let e = self.entities.get_mut(unit).unwrap();
        (e.hp, e.owner) = (0, None);
    }

    /// `id` changes sides: whoever is in it gets out, what it was making or doing is dropped.
    pub(crate) fn hand_over(&mut self, id: EntityId, to: Option<PlayerId>) {
        self.evacuate(id);
        let e = self.entities.get_mut(id).unwrap();
        e.owner = to;
        e.order = Order::Idle;
        e.home = None;
        e.rally = None;
        e.queue.clear();
        e.route = Route::default();
        e.busy_until = 0;
    }
}
