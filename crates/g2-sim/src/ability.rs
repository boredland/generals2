//! Unit abilities (`Def::abilities`): up to `MAX_ABILITIES` per unit, each with its own
//! recharge, used where the unit stands or on an enemy (`AbilityKind::aim`). Aimed ones walk the
//! unit within reach first (`Order::Cast`).
//!
//! Kept apart from `world.rs` so the combat code there stays as it was; `World` calls in from
//! its command handling (`order_ability`), the unit update (`cast_step`), the step
//! (`spring_mines`) and production (`has_or_trains`).

use crate::command::{Aim, CommandKind, Reject};
use crate::defs::{AbilityAim, AbilityKind, Act, Blast, DefId};
use crate::entity::{EntityId, Order, PlayerId, Product};
use crate::fixed::{Fx, Vec2};
use crate::world::{Event, POWER_SOURCE, PendingBlast, SLACK, ShellSource, World};

/// A mine a support plane (`Cargo::Mines`) or a unit (`AbilityKind::Lay`) has strewn: hidden from every other player, it lies at
/// `at` until an enemy of `owner` on the ground comes within `radius`, then lets off its `blast`.
/// Part of the state hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mine {
    pub owner: PlayerId,
    /// What strewed it, for drawing it.
    pub source: ShellSource,
    pub at: Vec2,
    pub radius: Fx,
    pub blast: Blast,
}

impl World {
    /// The mines lying in wait, in order of setting. The client shows only its own player's.
    pub fn mines(&self) -> &[Mine] {
        &self.mines
    }

    /// Ticks until unit `e`'s ability in `slot` is ready (0: now); `None` if it has none there.
    pub fn ability_wait(&self, e: &crate::Entity, slot: u8) -> Option<u32> {
        self.rules.def(e.def).abilities.get(slot as usize)?;
        Some(e.ability_at[slot as usize].saturating_sub(self.tick))
    }

    /// Whether `player` has a `def` standing or in a queue.
    pub fn has_or_trains(&self, player: PlayerId, def: DefId) -> bool {
        self.entities
            .iter()
            .filter(|e| e.owner == Some(player))
            .any(|e| (e.def == def && e.hp > 0) || e.queue.iter().any(|q| q.item == Product::Unit(def)))
    }

    /// `CommandKind::Ability`: the units with ability `slot` ready use it at once, or, for one
    /// aimed elsewhere, are sent to (`Order::Cast`). The target must be an
    /// enemy the player may attack and the ability can be done to. Units whose ability
    /// there doesn't take that aim are left alone; with none left the order is refused.
    pub(crate) fn order_ability(
        &mut self,
        player: PlayerId,
        units: &[EntityId],
        slot: u8,
        aim: Aim,
    ) -> Result<(), Reject> {
        let tick = self.tick;
        let ready: Vec<EntityId> = self
            .able(player, units, |d| d.abilities.len() > slot as usize)
            .into_iter()
            .filter(|&u| {
                let e = self.entities.get(u).unwrap();
                let needs = self.rules.def(e.def).abilities[slot as usize].needs;
                needs.is_none_or(|u| self.player(player).upgrades.contains(&u))
                    && e.ability_at[slot as usize] <= tick
                    && e.inside.is_none()
                    && !e.stunned()
                    && self.fit_for(e, self.rules.def(e.def).abilities[slot as usize].kind)
            })
            .collect();
        if ready.is_empty() {
            return Err(Reject::AbilityNotReady);
        }
        let fits = |w: &World, u: EntityId| {
            let kind = w.rules.def(w.entities.get(u).unwrap().def).abilities[slot as usize].kind;
            match (kind.aim(), aim) {
                (AbilityAim::Here, Aim::Here) => true,
                (AbilityAim::Do(_, act), Aim::Unit(t)) if act.any_side() => {
                    let seen = w.entity(t).is_some_and(|t| t.id != u && w.sees(player, t));
                    seen && w.can_do(act, t) && w.open_to(act, player, t)
                }
                (AbilityAim::Do(_, act), Aim::Unit(t)) => w.attackable(player, t) && w.can_do(act, t),
                (AbilityAim::At(_), Aim::Point(p)) => w.map.contains(p),
                _ => false,
            }
        };
        let fitting: Vec<EntityId> = ready.into_iter().filter(|&u| fits(self, u)).collect();
        if fitting.is_empty() {
            return Err(Reject::InvalidTarget);
        }
        for u in fitting {
            let kind = self.rules.def(self.entities.get(u).unwrap().def).abilities[slot as usize].kind;
            // Of several, as many as there is money for.
            if self.player(player).credits < kind.price() {
                return Err(Reject::InsufficientFunds);
            }
            let distant = matches!(kind, AbilityKind::Scan { .. } | AbilityKind::Act { act: Act::Disguise, .. });
            if aim == Aim::Here && !matches!(kind, AbilityKind::Earn { .. }) || distant {
                self.use_ability(u, slot, aim)
            } else {
                self.send_to_cast(u, slot, aim)
            }
        }
        Ok(())
    }

    fn send_to_cast(&mut self, unit: EntityId, slot: u8, aim: Aim) {
        self.give(unit, Order::Cast { slot, aim });
        self.entities.get_mut(unit).unwrap().busy_until = 0;
    }

    /// One tick of `Order::Cast` for unit `id` at `pos`: close to within the ability's reach
    /// of its aim, then use it and stop. A target lost (dead, gone into stealth or inside
    /// something) or the ability no longer ready drops the order.
    pub(crate) fn cast_step(&mut self, id: EntityId, slot: u8, aim: Aim, pos: Vec2, speed: Fx) -> (Vec2, Order) {
        let e = self.entities.get(id).unwrap();
        let owner = e.owner.unwrap();
        let order = Order::Cast { slot, aim };
        let Some(a) = self.rules.def(e.def).abilities.get(slot as usize).copied() else { return (pos, Order::Idle) };
        if e.ability_at[slot as usize] > self.tick {
            return (pos, Order::Idle);
        }
        if let AbilityKind::Earn { ticks, credits, every } = a.kind {
            self.earn_step(id, ticks, credits, every);
            return (pos, order);
        }
        if let (AbilityKind::Clear { radius, ticks }, Aim::Point(at)) = (a.kind, aim) {
            let (p, done) = self.clear_step(id, at, radius, ticks, speed);
            return (p, if done { Order::Idle } else { order });
        }
        let (at, reach, edge) = match (a.kind.aim(), aim) {
            (AbilityAim::At(Some(range)), Aim::Point(p)) => (p, range, Fx::ZERO),
            (AbilityAim::Do(range, act), Aim::Unit(t)) if act.any_side() => {
                let Some(t) = self.entity(t).filter(|t| t.hp > 0 && self.open_to(act, owner, t.id)) else {
                    return (pos, Order::Idle);
                };
                (t.pos, range, self.rules.def(t.def).radius + self.rules.def(e.def).radius)
            }
            (AbilityAim::Do(range, act), Aim::Unit(t)) => {
                let detected = |t: &crate::Entity| self.visions[owner.0 as usize].detected.contains(&t.id);
                let Some(t) = self.live_enemy(owner, t).filter(|t| !self.hidden(t) || detected(t)) else {
                    return (pos, Order::Idle);
                };
                if !self.can_do(act, t.id) {
                    return (pos, Order::Idle);
                }
                // From edge to edge: some of it is done at arm's length.
                (t.pos, range, self.rules.def(t.def).radius + self.rules.def(e.def).radius)
            }
            _ => return (pos, Order::Idle),
        };
        if at.distance(pos) - edge > reach {
            // Just inside reach, so separation can't push it back out.
            let contact = (edge + reach - SLACK).max(Fx::ZERO);
            self.entities.get_mut(id).unwrap().busy_until = 0;
            return (self.approach(id, at, contact, speed).0, order);
        }
        if let (AbilityKind::Act { act: Act::Storm, .. }, Aim::Unit(t)) = (a.kind, aim) {
            // Until it is destroyed (`live_enemy`).
            self.entities.get_mut(id).unwrap().route = crate::entity::Route::default();
            self.storm(id, t);
            return (pos, order);
        }
        if let (AbilityKind::Act { ticks, act, .. }, Aim::Unit(t)) = (a.kind, aim) {
            // A knife isn't seen coming.
            let shown = self.entity(id).unwrap().revealed_until;
            let done = self.busy(id, ticks);
            if matches!(act, Act::Knife { .. }) {
                self.entities.get_mut(id).unwrap().revealed_until = shown;
            }
            if !done {
                return (pos, order);
            }
            if let Act::Disable { ticks, hold: true, .. } = act {
                // Again just before it would come round.
                self.entities.get_mut(id).unwrap().busy_until = self.tick + ticks.saturating_sub(2).max(1);
                self.acts.push((id, t, act));
                return (pos, order);
            }
            self.entities.get_mut(id).unwrap().busy_until = 0;
        }
        self.use_ability(id, slot, aim);
        (pos, Order::Idle)
    }

    /// Unit `id` uses its ability in `slot` now, aimed at `aim`; it recharges from this tick.
    pub(crate) fn use_ability(&mut self, id: EntityId, slot: u8, aim: Aim) {
        let tick = self.tick;
        let e = self.entities.get(id).unwrap();
        let a = self.rules.def(e.def).abilities[slot as usize];
        let (owner, def, pos) = (e.owner.unwrap(), e.def, e.pos);
        let target = match aim {
            Aim::Unit(t) => self.entities.get(t).map(|t| (t.id, t.pos)),
            Aim::Here | Aim::Point(_) => None,
        };
        let at = match aim {
            Aim::Point(p) => p,
            _ => target.map_or(pos, |t| t.1),
        };
        self.entities.get_mut(id).unwrap().ability_at[slot as usize] = tick + a.cooldown_ticks;
        match a.kind {
            AbilityKind::Detonate { blast } => {
                if let Some(blast) = blast {
                    self.blasts.push(crate::world::PendingBlast {
                        shooter: id,
                        owner,
                        source: crate::world::ShellSource::Blast { def },
                        at: pos,
                        lands: tick + 1,
                        blast,
                        on: None,
                        launch: None,
                    });
                }
                // Its blast goes off as it is swept away (`cleanup`).
                self.go_off(id);
            }
            AbilityKind::Act { act, .. } => {
                if let Some((t, ..)) = target {
                    self.acts.push((id, t, act));
                }
            }
            AbilityKind::TouchOff => {
                for b in self.blasts.iter_mut().filter(|b| b.shooter == id && b.lands == u32::MAX) {
                    b.lands = tick + 1;
                }
            }
            AbilityKind::Earn { .. } | AbilityKind::Clear { .. } => unreachable!("done step by step"),
            _ => self.use_outfit(id, a, aim, owner),
        }
        self.events.push(Event::AbilityUsed { player: owner, unit: id, def, slot, at });
    }

    /// `count` mines of `player`'s come to lie at random spots within `spread` of `at`, those on
    /// open ground.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn strew(
        &mut self,
        owner: PlayerId,
        source: ShellSource,
        at: Vec2,
        count: u32,
        spread: Fx,
        radius: Fx,
        blast: Blast,
    ) {
        for _ in 0..count {
            let at = self.scatter(at, spread);
            if self.map.walkable(at) {
                self.mines.push(Mine { owner, source, at, radius, blast });
            }
        }
    }

    /// Mines whose owner is out are dropped; the rest go off once an enemy on the ground is within
    /// reach.
    pub(crate) fn spring_mines(&mut self) {
        for m in core::mem::take(&mut self.mines) {
            if self.players[m.owner.0 as usize].defeated {
                continue;
            }
            let near = self.entities.iter().any(|e| {
                let d = self.rules.def(e.def);
                d.is_unit()
                    && !d.flies()
                    && !self.clearing(e)
                    && self.hostile(m.owner, e.owner)
                    && e.hp > 0
                    && e.inside.is_none()
                    && e.pos.distance(m.at) - d.radius <= m.radius
            });
            if !near {
                self.mines.push(m);
                continue;
            }
            self.blasts.push(PendingBlast {
                shooter: POWER_SOURCE,
                owner: m.owner,
                source: m.source,
                at: m.at,
                lands: self.tick + 1,
                blast: m.blast,
                on: None,
                launch: None,
            });
        }
    }
}

/// `units` use ability `slot` where they stand: the command an AI or a test gives for one that
/// needs no aim.
pub fn in_place(units: Vec<EntityId>, slot: u8) -> CommandKind {
    CommandKind::Ability { units, slot, aim: Aim::Here }
}
