//! How a person's units take care of themselves, as Zero Hour's do. Without an order they fire at what is
//! in their reach and in view, but don't go after it, and leave buildings alone that can't fight
//! (`World::seek`). When an enemy on the ground hits one of them or a building from near by, those
//! who stand idle around it go after him and return. The computer's units look further by
//! themselves and never strike back.

use crate::defs::{BuildingRole, StrikesBack, Weapon};
use crate::entity::{Entity, EntityId, Order, PlayerId};
use crate::fixed::Fx;
use crate::world::World;

/// How near who hits somebody must be, edge to edge (`MaxRetaliationDistance`, 200).
const NEAR: Fx = Fx::from_int(50);
/// Who stands this near to the victim's edge comes to help (`RetaliationFriendsRadius`, 120).
const FRIENDS: Fx = Fx::from_int(30);

/// How far from its post it goes, and how far from it its target may get: 1.8 times what it watches
/// (`GuardInnerModifierHuman`), and half as much again.
fn leash(watch: Fx) -> (Fx, Fx) {
    let near = watch * Fx::from_ratio(9, 5);
    (near, near * Fx::from_ratio(3, 2))
}

impl World {
    /// Whether a person commands `player`'s units: not the computer, nor a mission's script.
    pub fn is_human(&self, player: PlayerId) -> bool {
        !self.is_ai(player) && (self.mission().is_none() || player == crate::mission::PLAYER)
    }

    /// Whether `e` is a building that can't fight: no turret, no tunnel, and nobody inside who fires.
    pub(crate) fn harmless(&self, e: &Entity) -> bool {
        let d = self.rules.def(e.def);
        d.is_building()
            && !matches!(d.role(), Some(BuildingRole::Defense | BuildingRole::Tunnel))
            && !(d.garrison.is_some_and(|g| g.fires) && self.occupants(e.id).into_iter().any(|u| self.armed(u)))
    }

    /// `victim` has been hit by `by`: whoever stands idle near it goes after him.
    pub(crate) fn call_avengers(&mut self, victim: EntityId, by: EntityId) {
        let (Some(v), Some(b)) = (self.entities.get(victim), self.entities.get(by)) else { return };
        let Some(owner) = v.owner.filter(|&o| self.is_human(o) && self.hostile(o, b.owner)) else { return };
        let vd = self.rules.def(v.def);
        let apart = v.pos.distance(b.pos) - vd.radius - self.rules.def(b.def).radius;
        if b.hp <= 0
            || b.inside.is_some()
            || self.aloft(b)
            || vd.strikes_back == StrikesBack::Drone
            || v.sent.is_some()
            || apart > NEAR
        {
            return;
        }
        let friends: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| e.owner.is_some_and(|o| self.allied(owner, o)) && e.hp > 0)
            .filter(|e| e.order == Order::Idle && e.steps.is_empty() && e.inside.is_none() && !e.stunned())
            .filter(|e| e.pos.distance(v.pos) <= FRIENDS + vd.radius)
            .filter(|e| self.avenges(e, b))
            .map(|e| e.id)
            .collect();
        for id in friends {
            let e = self.entities.get_mut(id).unwrap();
            e.order = Order::Avenge { post: e.pos, target: Some(by) };
        }
    }

    /// Whether `e` is one to go after `foe`: it can hurt him, and moving wouldn't give it away.
    fn avenges(&self, e: &Entity, foe: &Entity) -> bool {
        let d = self.rules.def(e.def);
        let seen = foe.owner.is_some_and(|o| self.visions[o.0 as usize].detected.contains(&e.id));
        d.is_unit()
            && !d.is_support_jet()
            && d.jet.is_none()
            && !d.floats
            && d.strikes_back == StrikesBack::Yes
            && e.sent.is_none()
            && e.disguise.is_none()
            && (!self.hidden(e) || seen)
            && e.owner.is_some_and(|o| self.sees(o, foe))
            && self.guns_of(e).any(|w| w.harms_at(self.rules.def(foe.def), self.aloft(foe)))
    }

    /// Everything `e` may fire at somebody, set up or not.
    fn guns_of(&self, e: &Entity) -> impl Iterator<Item = Weapon> {
        let d = self.rules.def(e.def);
        let ready = d.armed_by.is_none_or(|u| e.owner.is_some_and(|o| self.player(o).upgrades.contains(&u)));
        let guns = [self.first_weapon(e), d.deploy.map(|dep| dep.weapon), self.second_of(e).map(|s| s.0)];
        guns.into_iter().flatten().filter(move |_| ready).chain(self.guns_inside(e))
    }

    /// Whom an avenger goes after now: the same as before while neither of them has got too far
    /// from the post, else whoever has come near that.
    pub(crate) fn avenge(&mut self, id: EntityId) {
        let e = self.entities.get(id).unwrap();
        let Order::Avenge { post, target } = e.order else { return };
        let owner = e.owner.unwrap();
        let (near, far) = leash(self.rules.def(e.def).watch);
        let held = target.and_then(|t| self.live_enemy(owner, t)).filter(|t| {
            t.pos.distance(post) <= far
                && e.pos.distance(post) <= near
                && self.sees(owner, t)
                && self.guns_of(e).any(|w| w.harms_at(self.rules.def(t.def), self.aloft(t)))
        });
        let next = held.map(|t| t.id).or_else(|| {
            // Out as far as it may go, it comes back a little first, or it would only stand there.
            if e.pos.distance(post) > near * Fx::from_ratio(3, 4) {
                return None;
            }
            self.guns_of(e).find_map(|w| {
                let all = Weapon { min_range: Fx::ZERO, range: near, air_range: w.air_range.map(|_| near), ..w };
                self.seek(None, owner, post, all, Fx::ZERO, false)
            })
        });
        if next != target {
            let e = self.entities.get_mut(id).unwrap();
            (e.order, e.route) = (Order::Avenge { post, target: next }, crate::entity::Route::default());
        }
    }
}
