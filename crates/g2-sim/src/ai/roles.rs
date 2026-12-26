//! Units that don't march with the army because what they are for is something else: those that
//! run into aircraft, those that drive a charge into something, and spies.

use super::base::Look;
use super::{Ai, near_base, strength};
use crate::command::{Aim, CommandKind};
use crate::defs::{Class, Def, DefId};
use crate::entity::{Entity, EntityId, Order};
use crate::fixed::Fx;
use crate::map::AiLevel;
use crate::world::RAM_ACQUIRE;

/// The most it has of those that run into aircraft, and of those that drive a charge.
const RAMS: usize = 6;
const BOMBS: usize = 3;
/// The most it has of those that jam drones, one for every four it sees: they do nothing else.
/// (Measured: with none the APA won 29% against the AntiOrcCoalition, with these 39%.)
const JAMMERS: usize = 4;
/// How far from its base it goes for aircraft.
const CHASE: Fx = Fx::from_int(80);
/// A driven charge goes for what is this close to it, if that costs this much.
const DASH: Fx = Fx::from_int(70);
const DEAR: i64 = 800;

/// Whether running into aircraft is all that `d` is for.
pub(super) fn rams(d: &Def) -> bool {
    !d.floats && d.weapon().is_some_and(|w| w.rams)
}

/// Whether `d` is a charge on wheels with nobody in it. (Those with somebody in them wait for a
/// person's word.)
pub(super) fn driven(d: &Def) -> bool {
    d.robot && !d.floats && d.weapon().is_some_and(|w| w.suicidal)
}

/// Whether `d` only points at things.
pub(super) fn points(d: &Def) -> bool {
    d.weapon().is_some_and(|w| w.mark.is_some()) && d.second.is_none()
}

/// Whether `d` is one of those here, or a boat (`Ai::navy`): no part of the army.
pub(super) fn apart(d: &Def) -> bool {
    d.floats || rams(d) || driven(d) || points(d)
}

impl Ai {
    /// How many of `d` it wants, if `d` is one of those here: one to run into aircraft for every one
    /// it has seen lately and one to spare, charges once there is an army to go with, and a spy.
    pub(super) fn role_wanted(&self, look: &Look, id: DefId) -> Option<usize> {
        let rules = look.world.rules;
        let d = rules.def(id);
        if self.level == AiLevel::Easy {
            return apart(d).then_some(0);
        }
        if d.floats {
            return Some(self.boats_wanted(look, d));
        }
        if rams(d) {
            let seen: i64 = self.fought(rules).filter(|k| rules.def(k.0).flies()).map(|k| k.1).sum();
            let n = (seen + super::SEEN / 2) / super::SEEN;
            return Some(if n > 0 { (n as usize + 1).min(RAMS) } else { 0 });
        }
        if driven(d) {
            return Some(if look.army >= 5 { BOMBS } else { 0 });
        }
        // What brings drones down without a shot: against who flies them.
        if d.is_unit() && d.weapon().is_some_and(|w| w.kind.subdues()) {
            let seen: i64 = self.known.iter().filter(|k| rules.def(k.0).linked).map(|k| k.1).sum::<i64>();
            return Some(((seen / super::SEEN + 3) / 4).min(JAMMERS as i64) as usize);
        }
        points(d).then_some(usize::from(look.army >= 5))
    }

    /// Sends them, but for the spies (`Ai::specialists`). Returns them all: the army leaves them alone.
    pub(super) fn roles(&self, look: &Look, out: &mut Vec<CommandKind>) -> Vec<EntityId> {
        let (world, me, rules) = (look.world, self.player, look.world.rules);
        let of = |f: fn(&Def) -> bool| {
            look.mine.iter().filter(move |e| f(rules.def(e.def)) && e.hp > 0 && !world.scripted(e.id))
        };
        let enemies = || world.entities().filter(|e| world.hostile(me, e.owner) && e.hp > 0 && world.sees(me, e));

        // Those that fly wait at home for what flies in.
        let mut near: Vec<&Entity> = enemies()
            .filter(|e| rules.def(e.def).is_unit() && e.sent.is_none() && world.aloft(e))
            .filter(|e| e.pos.distance(look.home) <= CHASE || near_base(world, look.mine, e.pos))
            .collect();
        near.sort_by_key(|e| (std::cmp::Reverse(rules.def(e.def).cost.credits), e.id));
        let mut idle: Vec<&&Entity> = of(rams).filter(|e| e.order == Order::Idle).collect();
        for t in near {
            // What comes that close they go for by themselves.
            if idle.iter().any(|e| e.pos.distance(t.pos) <= RAM_ACQUIRE) {
                continue;
            }
            let w = |e: &Entity| rules.def(e.def).weapon().unwrap();
            let coming = of(rams).filter(|e| e.order.target() == Some(t.id)).count() as i32;
            while !idle.is_empty() {
                let hurt = w(idle[0]).damage_to(rules.def(t.def)).max(1);
                let sent = out.iter().filter(|c| matches!(c, CommandKind::Attack { target, .. } if *target == t.id));
                if (coming + sent.count() as i32) * hurt >= t.hp {
                    break;
                }
                let k = (0..idle.len()).min_by_key(|&k| (idle[k].pos.distance(t.pos), idle[k].id)).unwrap();
                out.push(CommandKind::Attack { units: vec![idle.swap_remove(k).id], target: t.id });
            }
        }
        let strays: Vec<EntityId> = idle.iter().filter(|e| !near_base(world, look.mine, e.pos)).map(|e| e.id).collect();
        if !strays.is_empty() {
            out.push(CommandKind::Move { units: strays, target: look.home });
        }

        // Charges go with whoever is furthest out, and at the dearest thing they get near.
        let fights = |e: &&&Entity| {
            let d = rules.def(e.def);
            d.is_unit() && !d.flies() && matches!(e.order, Order::AttackMove { .. }) && strength(world, e) > 0
        };
        let front = look
            .mine
            .iter()
            .filter(|e| !driven(rules.def(e.def)) && e.inside.is_none())
            .filter(fights)
            .max_by_key(|e| (e.pos.distance(look.home), e.id));
        let mut taken: Vec<EntityId> = of(driven).filter_map(|e| e.order.target()).collect();
        for u in of(driven).filter(|e| !e.stunned() && !matches!(e.order, Order::Attack { .. })) {
            let worth = |t: &&Entity| {
                let d = rules.def(t.def);
                let still = d.is_building() || strength(world, t) > 0;
                still && !world.aloft(t) && d.cost.credits >= DEAR && !matches!(d.class, Class::SupplyPile)
            };
            let target = enemies()
                .filter(worth)
                .filter(|t| t.pos.distance(u.pos) - rules.def(t.def).radius <= DASH)
                .max_by_key(|t| (!taken.contains(&t.id), rules.def(t.def).cost.credits, t.id));
            if let Some(t) = target {
                taken.push(t.id);
                out.push(CommandKind::Attack { units: vec![u.id], target: t.id });
                continue;
            }
            match (u.order, front) {
                (Order::Idle, Some(f)) => {
                    out.push(CommandKind::Guard { units: vec![u.id], what: Aim::Unit(f.id) });
                }
                (Order::Guard { ward: None, .. }, _) => {
                    out.push(CommandKind::Move { units: vec![u.id], target: look.home });
                }
                _ => {}
            }
        }

        look.mine.iter().filter(|e| apart(rules.def(e.def)) && !rules.def(e.def).floats).map(|e| e.id).collect()
    }
}
