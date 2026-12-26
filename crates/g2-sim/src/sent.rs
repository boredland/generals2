//! What a weapon sends (`Weapon::sends`): a thing of its own that flies to its target and does the
//! weapon's harm there, if nobody shoots it down on the way.

use crate::defs::{DefId, Weapon};
use crate::entity::{EntityId, Order, PlayerId, Sent};
use crate::fixed::{Fx, Vec2};
use crate::world::{Event, World};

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
        let (pos, owner, speed, wired) = (e.pos, e.owner.unwrap(), self.speed_of(e), self.wired(e));
        if self.intercepted(owner, pos, wired) {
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
        self.events.push(Event::Struck { def: sent.def, target, at });
        self.strike(by, owner, sent.def, target, sent.weapon, at, None, true);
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
