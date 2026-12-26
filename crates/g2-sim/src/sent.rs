//! What a weapon sends (`Weapon::sends`): a thing of its own that flies to its target and does the
//! weapon's harm there, if nobody shoots it down on the way.

use crate::defs::{Blast, DefId, Origin, Power, PowerKind, Weapon};
use crate::entity::{EntityId, Order, PlayerId, Sent};
use crate::fixed::{Fx, Vec2};
use crate::outfit::Ping;
use crate::world::{Event, POWER_SOURCE, ShellSource, TICKS_PER_SECOND, World};

/// How much further than its drones go for things a swarm sees, and for how long after the last.
const SWARM_SEES: Fx = Fx::from_int(25);
const SWARM_STAYS: u32 = 5 * TICKS_PER_SECOND;

/// One of a volley (`PowerKind::Volley`) still to set out, on tick `at_tick`. Part of the state hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Launch {
    pub owner: PlayerId,
    pub def: DefId,
    pub at_tick: u32,
    /// The building it leaves from (`Origin::Site`).
    pub site: Option<EntityId>,
    pub from: Vec2,
    pub to: Vec2,
    /// It goes for an enemy this near to `to`.
    pub homes: Option<Fx>,
    pub blast: Blast,
}

/// `owner` sees what the building `on` sees, until the tick `until` (`Act::Bug`). Part of the state
/// hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bug {
    pub owner: PlayerId,
    pub on: EntityId,
    pub until: u32,
}

impl World {
    /// `shooter` of `owner`'s sends a `def` at `target`, to do there what `w` does.
    pub(crate) fn send(&mut self, shooter: EntityId, owner: PlayerId, def: DefId, target: EntityId, w: Weapon) {
        let e = self.entities.get(shooter).unwrap();
        let at = self.entities.get(target).unwrap().pos;
        let sent = Sent { weapon: w, def: e.def, wired: self.wired(e) };
        let from = e.pos.step_toward(at, self.rules.def(e.def).radius);
        let id = self.spawn_owned(def, owner, from);
        let e = self.entities.get_mut(id).unwrap();
        e.hull = (at - from).bearing();
        e.order = Order::Strike { target: Some(target), at, by: shooter };
        e.sent = Some(Box::new(sent));
    }

    /// How many of what `shooter` has sent are on their way.
    pub(crate) fn sent_by(&self, shooter: EntityId) -> usize {
        let theirs = |o: Order| matches!(o, Order::Strike { by, .. } if by == shooter);
        self.entities.iter().filter(|e| e.hp > 0 && theirs(e.order)).count()
    }

    /// A tick of something sent: straight on, and what it carries goes off where it arrives.
    pub(crate) fn fly_strike(&mut self, id: EntityId, target: Option<EntityId>, at: Vec2, by: EntityId) {
        let e = self.entities.get(id).unwrap();
        if self.cut_off(e) || e.hp <= 0 {
            return;
        }
        if self.rules.def(e.def).floats {
            self.swim(id, at, by);
            return;
        }
        let (pos, owner, speed, wired, def) = (e.pos, e.owner.unwrap(), self.speed_of(e), self.wired(e), e.def);
        // Bees know their way, and what a volley sends is too big for a point defence.
        let felt = self.rules.def(def).linked || e.sent.as_ref().is_some_and(|s| s.weapon.is_missile());
        if felt && self.intercepted(owner, pos, wired) {
            self.entities.get_mut(id).unwrap().hp = 0;
            return;
        }
        // Once lost from sight a target isn't looked for again.
        let live = target.and_then(|t| self.live_enemy(owner, t)).filter(|t| self.sees(owner, t));
        let at = live.map_or(at, |t| t.pos);
        // It hits a large thing's side, not its middle.
        let near = live.map_or(Fx::ZERO, |t| self.rules.def(t.def).radius / Fx::from_int(2));
        let target = live.map(|t| t.id);
        if pos.distance(at) > near + speed {
            let e = self.entities.get_mut(id).unwrap();
            e.pos = pos.step_toward(at, speed);
            e.order = Order::Strike { target, at, by };
            return;
        }
        let e = self.entities.get_mut(id).unwrap();
        e.hp = 0;
        let Some(sent) = e.sent.as_deref().copied() else { return };
        self.events.push(if sent.def == def && target.is_none() {
            Event::Landed { at, radius: sent.weapon.splash, source: ShellSource::Blast { def } }
        } else {
            Event::Struck { def: sent.def, target, at }
        });
        self.strike(by, owner, sent.def, target, sent.weapon, at, None, true);
    }

    /// A tick of a torpedo run: through the water to `at`, and there it goes off at the nearest
    /// building of an enemy's ashore or, with none, at whatever else of theirs is near, and at a bridge.
    fn swim(&mut self, id: EntityId, at: Vec2, by: EntityId) {
        let speed = self.speed_of(self.entities.get(id).unwrap());
        let (pos, there) = self.approach(id, at, Fx::ZERO, speed);
        let e = self.entities.get_mut(id).unwrap();
        e.pos = pos;
        if !there {
            return;
        }
        e.hp = 0;
        let (owner, Some(sent)) = (e.owner.unwrap(), e.sent.as_deref().copied()) else { return };
        let gap = |t: &crate::Entity| (t.pos.distance(pos) - self.rules.def(t.def).radius).max(Fx::ZERO);
        let target = self
            .entities
            .iter()
            .filter(|t| self.hostile(owner, t.owner) && t.hp > 0 && t.inside.is_none() && !self.aloft(t))
            .filter(|t| gap(t) <= crate::sea::REACH)
            .min_by_key(|t| (!self.rules.def(t.def).is_building(), gap(t), t.id))
            .map(|t| (t.id, t.pos, gap(t)));
        let spot = target.map_or(pos, |(_, to, gap)| pos.step_toward(to, gap));
        let bridge = (0..self.map.bridges.len() as u16).find(|&i| {
            let b = &self.map.bridges[i as usize];
            self.bridge_attackable(i) && b.distance(pos) <= crate::sea::REACH + b.width / Fx::from_int(2)
        });
        self.events.push(Event::Landed {
            at: spot,
            radius: sent.weapon.splash,
            source: ShellSource::Blast { def: sent.def },
        });
        if let Some(i) = bridge {
            let aim = self.map.bridges[i as usize].nearest(pos);
            self.hit_bridge(i, sent.weapon.damage, owner, pos, aim);
        }
        self.strike(by, owner, sent.def, target.map(|t| t.0), sent.weapon, spot, None, true);
    }

    /// Whether as many of `owner`'s as it takes are on their way to run into `target` with `w`.
    pub(crate) fn rammed(&self, target: EntityId, w: Weapon) -> bool {
        let t = self.entities.get(target).unwrap();
        let damage = w.damage_on(self.resists_of(t), self.aloft(t)).max(1);
        let on_it = |e: &&crate::Entity| {
            let rams = self.hostile_to(e, t) && e.hp > 0 && self.rules.def(e.def).weapon().is_some_and(|w| w.rams);
            rams && e.order.target() == Some(target)
        };
        self.entities.iter().filter(on_it).count() as i32 * damage >= t.hp
    }

    fn hostile_to(&self, a: &crate::Entity, b: &crate::Entity) -> bool {
        a.owner.is_some_and(|o| self.hostile(o, b.owner))
    }

    /// `PowerKind::Volley`: the spots are drawn now, each of it sets out in its time.
    pub(crate) fn call_volley(&mut self, player: PlayerId, power: &Power, at: Vec2) {
        let PowerKind::Volley { def, count, every_ticks, delay_ticks, spread, origin, blast } = power.kind else {
            return;
        };
        let first = self.tick + delay_ticks;
        let base = self.power_site(player, power);
        for k in 0..count {
            let spot = self.scatter(at, spread);
            let (site, from, to, homes) = match origin {
                Origin::Site => (base.map(|b| b.0), base.map_or(at, |b| b.1), spot, None),
                Origin::Edge => (None, self.flight_line(player, at).0, spot, None),
                Origin::There => (None, spot, at, Some(spread)),
                Origin::Water => {
                    let Some((from, to)) = self.torpedo_run(player, at) else { return };
                    (None, from, to, None)
                }
            };
            let at_tick = first + k * every_ticks;
            self.launches.push(Launch { owner: player, def, at_tick, site, from, to, homes, blast });
        }
        if origin == Origin::There {
            let until = first + count * every_ticks + SWARM_STAYS;
            self.pings.push(Ping { owner: player, at, radius: spread + SWARM_SEES, until });
        }
    }

    /// Those of volleys that are due set out, if what they leave from still stands.
    pub(crate) fn launch_volleys(&mut self) {
        let tick = self.tick;
        let (due, later): (Vec<_>, Vec<_>) =
            core::mem::take(&mut self.launches).into_iter().partition(|l| l.at_tick <= tick);
        self.launches = later;
        for l in due {
            let stands =
                |s| self.entities.get(s).is_some_and(|e| e.hp > 0 && e.selling.is_none() && e.owner == Some(l.owner));
            if self.players[l.owner.0 as usize].defeated || !l.site.is_none_or(stands) {
                continue;
            }
            let weapon = Weapon {
                kind: l.blast.kind,
                splash: l.blast.radius,
                outer: l.blast.outer,
                spares: l.blast.spares,
                ..Weapon::car_bomb(l.blast)
            };
            let target = l.homes.and_then(|reach| self.prey(l.owner, l.to, reach, weapon));
            let at = target.map_or(if l.homes.is_some() { l.from } else { l.to }, |t| t.1);
            let from = self.map.clamp(l.from);
            let id = self.spawn_owned(l.def, l.owner, from);
            let e = self.entities.get_mut(id).unwrap();
            e.hull = (at - from).bearing();
            e.order = Order::Strike { target: target.map(|t| t.0), at, by: POWER_SOURCE };
            e.sent = Some(Box::new(Sent { weapon, def: e.def, wired: false }));
        }
    }

    /// What a drone of `owner`'s goes for within `reach` of `at`: what the fewest are on their way
    /// to, units before buildings, the nearest of those.
    fn prey(&self, owner: PlayerId, at: Vec2, reach: Fx, w: Weapon) -> Option<(EntityId, Vec2)> {
        let coming = |t: EntityId| {
            let on_it = |o: Order| matches!(o, Order::Strike { target: Some(x), .. } if x == t);
            self.entities.iter().filter(|e| e.owner == Some(owner) && e.hp > 0 && on_it(e.order)).count()
        };
        self.entities
            .iter()
            .filter(|t| self.hostile(owner, t.owner) && t.hp > 0 && t.inside.is_none() && self.sees(owner, t))
            .filter(|t| t.pos.distance(at) <= reach + self.rules.def(t.def).radius)
            .filter(|t| w.harms_at(self.rules.def(t.def), self.aloft(t)))
            .min_by_key(|t| (coming(t.id), self.rules.def(t.def).is_building(), t.pos.distance(at), t.id))
            .map(|t| (t.id, t.pos))
    }

    /// Bugged buildings, in order of bugging. The client shows only its own player's.
    pub fn bugs(&self) -> &[Bug] {
        &self.bugs
    }

    /// `player` sees what the building `on` sees from now on, for `ticks`.
    pub(crate) fn bug(&mut self, owner: PlayerId, on: EntityId, ticks: u32) {
        self.bugs.retain(|b| (b.owner, b.on) != (owner, on));
        self.bugs.push(Bug { owner, on, until: self.tick + ticks });
    }

    /// Bugs end with their time or their building, and once a detector of its owner's side is near.
    pub(crate) fn sweep_bugs(&mut self) {
        let mut bugs = core::mem::take(&mut self.bugs);
        bugs.retain(|b| {
            let Some(e) = self.entities.get(b.on) else { return false };
            let Some(whose) = e.owner.filter(|_| e.hp > 0 && b.until > self.tick) else { return false };
            let r = self.rules.def(e.def).radius;
            let finds = |f: &crate::Entity| {
                let far = self.rules.def(f.def).detection;
                let able = far > Fx::ZERO && f.hp > 0 && f.is_complete() && f.inside.is_none();
                able && f.owner.is_some_and(|o| self.allied(o, whose)) && f.pos.distance(e.pos) <= far + r
            };
            self.hostile(b.owner, e.owner) && !self.entities.iter().any(finds)
        });
        self.bugs = bugs;
    }

    /// Whose bugs see from where, and how far.
    pub(crate) fn bugged(&self) -> impl Iterator<Item = (PlayerId, Vec2, Fx)> + '_ {
        self.bugs.iter().filter_map(|b| {
            let e = self.entities.get(b.on)?;
            Some((b.owner, e.pos, crate::fog::sight(self.rules, e.def, true)))
        })
    }

    /// Whether `id` is something sent, which `amount` more interference from `by` of `owner`'s may
    /// bring down. One on a fibre feels nothing.
    pub(crate) fn jammed(&mut self, id: EntityId, amount: i32, by: EntityId, owner: PlayerId) -> bool {
        let Some(e) = self.entities.get(id).filter(|e| e.hp > 0) else { return false };
        let Some(sent) = &e.sent else { return false };
        if sent.wired {
            return true;
        }
        let max = self.max_hp(e);
        let e = self.entities.get_mut(id).unwrap();
        e.subdued = e.subdued.saturating_add(amount);
        if e.subdued >= max {
            e.hp = 0;
            let (at, victim, target_def) = (e.pos, e.owner, e.def);
            let (damage, killed, splash) = (amount, true, false);
            self.events.push(Event::Hit {
                shooter: by,
                target: id,
                at,
                damage,
                killed,
                splash,
                target_def,
                by: owner,
                victim,
            });
        }
        true
    }
}
