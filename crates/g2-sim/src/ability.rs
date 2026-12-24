//! Unit abilities (`Def::abilities`): up to `MAX_ABILITIES` per unit, each with its own
//! recharge, used where the unit stands, at a point on the ground or at an enemy
//! (`AbilityKind::aim`). Aimed ones walk the unit within reach first (`Order::Cast`). The
//! heroes' abilities are built from the same pieces as the powers: timed statuses, shells, a
//! field, blasts with lingering clouds, a direct shot; the one new piece is the trap, a hidden
//! charge that waits for enemy aircraft.
//!
//! Kept apart from `world.rs` so the combat code there stays as it was; `World` calls in from
//! its command handling (`order_ability`), the unit update (`cast_step`), the step
//! (`spring_traps`) and production (`has_or_trains`).

use crate::command::{Aim, CommandKind, Reject};
use crate::defs::{AbilityAim, AbilityKind, Act, Armour, Blast, Burst, DefId, Weapon};
use crate::entity::{EntityId, Order, PlayerId, Product};
use crate::fixed::{Fx, Vec2};
use crate::world::{
    Cloud, Event, PendingBlast, PendingField, SLACK, STEALTH_REVEAL_TICKS, ShellInFlight, ShellSource, World, around,
};

/// The `PendingField::slot` of a unit ability's field: this flag over its ability slot, so it
/// is never taken for a power slot.
pub const ABILITY_FIELD: u8 = 0x80;

/// A trap a unit ability set (`AbilityKind::Trap`): hidden from every other player, it lies at
/// `at` until an aircraft of an enemy of `owner` comes within `radius`, then deals `damage` to
/// every such aircraft that near and is spent. One with a `blast` waits for what is on the ground
/// instead, and lets that off (a support plane's mines). Part of the state hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trap {
    pub shooter: EntityId,
    pub owner: PlayerId,
    /// What set it, for drawing it.
    pub source: ShellSource,
    pub at: Vec2,
    pub radius: Fx,
    pub damage: i32,
    pub blast: Option<Blast>,
}

impl World {
    /// The traps lying in wait, in order of setting. The client shows only its own player's.
    pub fn traps(&self) -> &[Trap] {
        &self.traps
    }

    /// Ticks until unit `e`'s ability in `slot` is ready (0: now); `None` if it has none there.
    pub fn ability_wait(&self, e: &crate::Entity, slot: u8) -> Option<u32> {
        self.rules.def(e.def).abilities.get(slot as usize)?;
        Some(e.ability_at[slot as usize].saturating_sub(self.tick))
    }

    /// Whether `player` has a `def` standing (a real one, not a hologram) or in a queue.
    pub fn has_or_trains(&self, player: PlayerId, def: DefId) -> bool {
        self.entities.iter().filter(|e| e.owner == Some(player)).any(|e| {
            (e.def == def && e.hp > 0 && e.decoy_until.is_none())
                || e.queue.iter().any(|q| q.item == Product::Unit(def))
        })
    }

    /// A splash weapon's hit on `target` at `at` reaches the other enemy ground units and
    /// buildings around it (`Weapon::splash`), by their edge: full damage within three quarters
    /// of the splash and 40% beyond, or, from a weapon with a `kind`, what its burst does.
    pub(crate) fn splash(&mut self, shooter: EntityId, owner: PlayerId, target: EntityId, at: Vec2, w: Weapon) {
        let inner = w.splash * Fx::from_ratio(3, 4);
        let hit: Vec<(EntityId, i32)> = self
            .entities
            .iter()
            .filter(|e| e.id != target && self.hostile(owner, e.owner) && e.hp > 0 && e.inside.is_none())
            .filter_map(|e| {
                let d = self.rules.def(e.def);
                let gap = e.pos.distance(at) - d.radius;
                if self.aloft(e) {
                    return None;
                }
                if w.kind.is_some() {
                    let burst =
                        Burst { damage: w.damage, bonus: w.bonus, radius: w.splash, kind: w.kind, outer: w.outer };
                    return burst.damage_at(d, gap).map(|damage| (e.id, damage));
                }
                if gap > w.splash {
                    return None;
                }
                let full = w.damage_vs(d.armour);
                Some((e.id, if gap <= inner { full } else { (full * 2 / 5).max(1) }))
            })
            .collect();
        for (e, damage) in hit {
            self.shots.push((shooter, owner, e, damage, true));
        }
    }

    /// `CommandKind::Ability`: the units with ability `slot` ready use it at once, or, for one
    /// aimed elsewhere, are sent to (`Order::Cast`). A point must be on the map and explored,
    /// an enemy one the player may attack and the ability's shot can hit. Units whose ability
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
                    && e.decoy_until.is_none()
            })
            .collect();
        if ready.is_empty() {
            return Err(Reject::AbilityNotReady);
        }
        let fits = |w: &World, u: EntityId| {
            let kind = w.rules.def(w.entities.get(u).unwrap().def).abilities[slot as usize].kind;
            match (kind.aim(), aim) {
                (AbilityAim::Here, Aim::Here) => true,
                (AbilityAim::Point(_), Aim::Point(p)) => {
                    w.map.contains(p) && w.visions[player.0 as usize].is_explored(p)
                }
                (AbilityAim::Unit(weapon), Aim::Unit(t)) => {
                    w.attackable(player, t) && weapon.harms(w.rules.def(w.entities.get(t).unwrap().def))
                }
                (AbilityAim::Do(_, act), Aim::Unit(t)) => w.attackable(player, t) && w.can_do(act, t),
                _ => false,
            }
        };
        let fitting: Vec<EntityId> = ready.into_iter().filter(|&u| fits(self, u)).collect();
        if fitting.is_empty() {
            return Err(Reject::InvalidTarget);
        }
        for u in fitting {
            let kind = self.rules.def(self.entities.get(u).unwrap().def).abilities[slot as usize].kind;
            if aim == Aim::Here && !matches!(kind, AbilityKind::Earn { .. }) {
                self.use_ability(u, slot, aim)
            } else {
                self.send_to_cast(u, slot, aim)
            }
        }
        Ok(())
    }

    fn send_to_cast(&mut self, unit: EntityId, slot: u8, aim: Aim) {
        let e = self.entities.get_mut(unit).unwrap();
        e.order = Order::Cast { slot, aim };
        e.home = None;
        e.busy_until = 0;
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
        let (at, reach, edge) = match (a.kind.aim(), aim) {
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
            (AbilityAim::Point(range), Aim::Point(p)) => (p, range, Fx::ZERO),
            (AbilityAim::Unit(w), Aim::Unit(t)) => {
                let detected = |t: &crate::Entity| self.visions[owner.0 as usize].detected.contains(&t.id);
                let Some(t) = self.live_enemy(owner, t).filter(|t| !self.hidden(t) || detected(t)) else {
                    return (pos, Order::Idle);
                };
                let d = self.rules.def(t.def);
                let Some(range) = w.range_vs(d.flies()) else { return (pos, Order::Idle) };
                (t.pos, range, d.radius)
            }
            _ => return (pos, Order::Idle),
        };
        if at.distance(pos) - edge > reach {
            // Just inside reach, so separation can't push it back out.
            let contact = (edge + reach - SLACK).max(Fx::ZERO);
            self.entities.get_mut(id).unwrap().busy_until = 0;
            return (self.approach(id, at, contact, speed).0, order);
        }
        if let (AbilityKind::Act { ticks, act, .. }, Aim::Unit(t)) = (a.kind, aim) {
            if !self.busy(id, ticks) {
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
            Aim::Unit(t) => self.entities.get(t).map(|t| (t.id, t.pos, self.rules.def(t.def))),
            _ => None,
        };
        let at = match aim {
            Aim::Here => pos,
            Aim::Point(p) => p,
            Aim::Unit(_) => target.map_or(pos, |t| t.1),
        };
        self.entities.get_mut(id).unwrap().ability_at[slot as usize] = tick + a.cooldown_ticks;
        match a.kind {
            AbilityKind::Boost { statuses, radius, infantry, cloak_ticks } => {
                for u in self.entities.ids() {
                    let e = self.entities.get(u).unwrap();
                    let d = self.rules.def(e.def);
                    let near = radius > Fx::ZERO
                        && e.owner == Some(owner)
                        && d.is_unit()
                        && !d.is_support_jet()
                        && e.hp > 0
                        && e.inside.is_none()
                        && (!infantry || d.armour == Armour::Infantry)
                        && e.pos.distance(pos) <= radius;
                    if u == id || near {
                        let e = self.entities.get_mut(u).unwrap();
                        for s in statuses.into_iter().flatten() {
                            e.add_status(s, tick);
                        }
                    }
                }
                if cloak_ticks > 0 {
                    self.entities.get_mut(id).unwrap().cloaked_until = Some(tick + cloak_ticks);
                }
            }
            AbilityKind::Detonate => {
                // Its blast goes off as it is swept away (`cleanup`).
                self.go_off(id);
            }
            AbilityKind::Throw { blast, shells, every_ticks, spread, speed, .. } => {
                let mut last = tick;
                // A fixed pattern, not the RNG: the point first, then rings of eight at half
                // and at the whole spread in turn.
                for k in 0..shells {
                    let spot = if k == 0 {
                        at
                    } else {
                        let ring = Fx::from_ratio(1 + ((k - 1) / 8 % 2) as i64, 2);
                        self.map.clamp(at + around((k - 1) % 8, spread * ring))
                    };
                    let fired = tick + k * every_ticks;
                    let lands = fired + (pos.distance(spot) / speed.max(Fx::ONE)).floor_int().max(1) as u32;
                    last = last.max(lands);
                    self.shells.push(ShellInFlight {
                        shooter: id,
                        owner,
                        from: pos,
                        at: spot,
                        fired,
                        lands,
                        damage: blast.damage,
                        bonus: blast.bonus,
                        radius: blast.radius,
                        garrison_bonus: 0,
                        kind: blast.kind,
                        outer: blast.outer,
                        source: ShellSource::Ability { def, slot },
                    });
                }
                if blast.cloud_ticks > 0 {
                    let (radius, damage) = (blast.cloud_radius, blast.cloud_damage);
                    let until = last + blast.cloud_ticks;
                    self.clouds.push(Cloud { owner, at, radius, damage, kind: blast.cloud_kind, from: last, until });
                }
            }
            AbilityKind::Area { field, .. } => {
                let lands = tick + field.delay_ticks;
                self.fields.push(PendingField { owner, slot: ABILITY_FIELD | slot, at, lands, field });
            }
            AbilityKind::Shot { weapon } => {
                if let Some((t, tpos, tdef)) = target {
                    self.shots.push((id, owner, t, weapon.damage_to(tdef), false));
                    // As any shot: a stealth unit is given away, a cloak's cover ends.
                    let stealthy = self.stealthy(self.entities.get(id).unwrap());
                    let e = self.entities.get_mut(id).unwrap();
                    if stealthy {
                        e.revealed_until = Some(tick + STEALTH_REVEAL_TICKS);
                    }
                    e.cloaked_until = None;
                    self.events.push(Event::SpecialFired { shooter: id, target: t, from: pos, at: tpos });
                }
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
            AbilityKind::Earn { .. } => unreachable!("earned step by step"),
            AbilityKind::Trap { radius, damage, .. } => {
                let source = ShellSource::Ability { def, slot };
                self.traps.push(Trap { shooter: id, owner, source, at, radius, damage, blast: None });
            }
            AbilityKind::Sacrifice { radius, blast, .. } => {
                let fallen: Vec<(EntityId, Vec2)> = self
                    .entities
                    .iter()
                    .filter(|e| {
                        let d = self.rules.def(e.def);
                        e.id != id
                            && e.owner == Some(owner)
                            && d.is_unit()
                            && !d.flies()
                            && d.armour == Armour::Infantry
                            && d.weapon().is_some()
                            && e.hp > 0
                            && e.inside.is_none()
                            && e.decoy_until.is_none()
                            && e.pos.distance(at) - d.radius <= radius
                    })
                    .map(|e| (e.id, e.pos))
                    .collect();
                for (u, upos) in fallen {
                    self.entities.get_mut(u).unwrap().hp = 0;
                    self.stats[owner.0 as usize].units_lost += 1;
                    let lands = tick + 1;
                    let source = ShellSource::Blast { def };
                    self.blasts.push(PendingBlast {
                        shooter: u,
                        owner,
                        source,
                        at: upos,
                        lands,
                        blast,
                        on: None,
                        launch: None,
                    });
                }
            }
        }
        self.events.push(Event::AbilityUsed { player: owner, unit: id, def, slot, at });
    }

    /// Traps whose owner is out are dropped; the rest go off once an enemy aircraft is within
    /// reach, hitting every enemy aircraft that near (the damage joins this tick's shots), or,
    /// mines, once an enemy on the ground is.
    pub(crate) fn spring_traps(&mut self) {
        if self.traps.is_empty() {
            return;
        }
        let traps = core::mem::take(&mut self.traps);
        for t in traps {
            if self.players[t.owner.0 as usize].defeated {
                continue;
            }
            let caught: Vec<EntityId> = self
                .entities
                .iter()
                .filter(|e| {
                    let d = self.rules.def(e.def);
                    d.is_unit()
                        && d.flies() == t.blast.is_none()
                        && self.hostile(t.owner, e.owner)
                        && e.hp > 0
                        && e.inside.is_none()
                        && e.pos.distance(t.at) - d.radius <= t.radius
                })
                .map(|e| e.id)
                .collect();
            if caught.is_empty() {
                self.traps.push(t);
                continue;
            }
            if let Some(blast) = t.blast {
                self.blasts.push(PendingBlast {
                    shooter: t.shooter,
                    owner: t.owner,
                    source: t.source,
                    at: t.at,
                    lands: self.tick + 1,
                    blast,
                    on: None,
                    launch: None,
                });
                continue;
            }
            for e in caught {
                self.shots.push((t.shooter, t.owner, e, t.damage, true));
            }
            self.events.push(Event::Landed { at: t.at, radius: t.radius, source: t.source });
        }
    }
}

/// `units` use ability `slot` where they stand: the command an AI or a test gives for one that
/// needs no aim.
pub fn in_place(units: Vec<EntityId>, slot: u8) -> CommandKind {
    CommandKind::Ability { units, slot, aim: Aim::Here }
}
