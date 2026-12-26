//! Orders to fire at something for those who don't drive there themselves: the men inside a
//! vehicle or a building who fire out of it, the guns on top of a tank and a base's defences. Each
//! takes on what its vehicle or building is told to attack (Zero Hour's `TransportAIUpdate`).

use crate::defs::Weapon;
use crate::entity::{Entity, EntityId, Order};
use crate::fixed::Fx;
use crate::world::World;

impl World {
    /// What those inside `e` fire out of it, reaching from its middle.
    pub(crate) fn guns_inside(&self, e: &Entity) -> Vec<Weapon> {
        let d = self.rules.def(e.def);
        if !d.garrison.is_some_and(|g| g.fires) {
            return Vec::new();
        }
        let from_edge = |mut w: Weapon| {
            w.range += d.radius;
            w.air_range = w.air_range.map(|r| r + d.radius);
            w
        };
        let men = self.occupants(e.id);
        men.into_iter().filter_map(|u| self.weapon_of(self.entities.get(u)?)).map(from_edge).collect()
    }

    /// What building `e` fires with itself, and who is inside, reaching from its middle.
    fn guns_of_building(&self, e: &Entity) -> Vec<Weapon> {
        let d = self.rules.def(e.def);
        if !e.is_complete() || !e.powered || e.stunned() {
            return Vec::new();
        }
        let mut guns = self.guns_inside(e);
        for mut w in self.building_gun(e).into_iter().chain(d.second) {
            w.range += d.radius;
            w.air_range = w.air_range.map(|r| r + d.radius);
            guns.push(w);
        }
        guns
    }

    /// Whether `id` can be told to attack `target`: a unit that it, or somebody inside, can hurt
    /// it, a building only what is in its reach.
    pub fn takes_on(&self, id: EntityId, target: EntityId) -> bool {
        let (Some(e), Some(t)) = (self.entities.get(id), self.entities.get(target)) else { return false };
        let (d, td, aloft) = (self.rules.def(e.def), self.rules.def(t.def), self.aloft(t));
        let harms = |w: Weapon| w.harms_at(td, aloft);
        if !d.is_unit() {
            let Some(owner) = e.owner else { return false };
            return self.guns_of_building(e).into_iter().any(|w| self.in_reach(owner, target, e.pos, w, Fx::ZERO));
        }
        let main = self.first_weapon(e).or(d.deploy.map(|dep| dep.weapon));
        main.into_iter().chain(d.second).any(harms) || self.guns_inside(e).into_iter().any(harms)
    }

    /// Of those told to attack `target` by way of `id`, the one it fires at with `w`, if that is in
    /// reach.
    pub(crate) fn told(&self, id: EntityId, w: Weapon) -> Option<EntityId> {
        let e = self.entities.get(id)?;
        let Order::Attack { target } = e.order else { return None };
        self.in_reach(e.owner?, target, e.pos, w, Fx::ZERO).then_some(target)
    }

    /// How near `e`'s middle must come to `target`'s edge for all inside who can hurt it to fire.
    pub(crate) fn reach_inside(&self, id: EntityId, target: EntityId) -> Option<Fx> {
        let (e, t) = (self.entities.get(id)?, self.entities.get(target)?);
        let (td, aloft) = (self.rules.def(t.def), self.aloft(t));
        let guns = self.guns_inside(e).into_iter().filter(|w| w.harms_at(td, aloft));
        guns.filter_map(|w| w.range_vs(aloft)).min()
    }

    /// A building forgets what it was told to attack once that is gone or out of its reach.
    pub(crate) fn stand_down(&mut self, id: EntityId) {
        let e = self.entities.get(id).unwrap();
        if let Order::Attack { target } = e.order
            && !self.takes_on(id, target)
        {
            self.entities.get_mut(id).unwrap().order = Order::Idle;
        }
    }
}
