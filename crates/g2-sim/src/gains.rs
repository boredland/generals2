//! What a player's research makes of their units and buildings (`Effect`), beyond the figures
//! `World::unit_weapon` and `World::max_hp` see to.

use crate::defs::{Aura, DamageKind, Effect, Resists, Weapon};
use crate::entity::{Entity, EntityId, PlayerId};
use crate::fixed::Fx;
use crate::rng::Pcg32;
use crate::world::World;

impl World {
    fn gains(&self, e: &Entity) -> impl Iterator<Item = Effect> + '_ {
        let def = e.def;
        e.owner.into_iter().flat_map(move |o| self.effects(o, def))
    }

    /// What share of each kind of damage `e` takes.
    pub fn resists_of(&self, e: &Entity) -> &'static Resists {
        let better = self.gains(e).filter_map(|x| if let Effect::Resists(r) = x { Some(r) } else { None });
        better.last().unwrap_or(self.rules.def(e.def).resists)
    }

    /// How far `e` goes in a tick.
    pub fn speed_of(&self, e: &Entity) -> Fx {
        let faster = self.gains(e).filter_map(|x| if let Effect::Speed { speed } = x { Some(speed) } else { None });
        faster.fold(self.rules.def(e.def).speed(), Fx::max)
    }

    pub fn aura_of(&self, e: &Entity) -> Option<Aura> {
        let mut aura = self.rules.def(e.def).aura?;
        for x in self.gains(e) {
            if let Effect::Aura { share, rate } = x {
                aura.share = aura.share * share / 100;
                aura.rate += rate;
            }
        }
        Some(aura)
    }

    /// `e`'s second weapon as its def or research has it, and whether it leads.
    pub fn second_of(&self, e: &Entity) -> Option<(Weapon, bool)> {
        let d = self.rules.def(e.def);
        let added = || {
            self.gains(e)
                .find_map(|x| if let Effect::Second { weapon, leads } = x { Some((*weapon, leads)) } else { None })
        };
        d.second.map(|w| (w, d.second_leads)).or_else(added)
    }

    /// The weapon research has put in place of `e`'s first.
    pub(crate) fn rearmed(&self, e: &Entity) -> Option<Weapon> {
        self.gains(e).filter_map(|x| if let Effect::Weapon(w) = x { Some(*w) } else { None }).last()
    }

    /// Hit points `e` regains a second by research.
    pub(crate) fn mending(&self, e: &Entity) -> i32 {
        self.gains(e).map(|x| if let Effect::Mend { hp } = x { hp } else { 0 }).sum()
    }

    /// What a load of `e`'s is worth on top of what it carries.
    pub(crate) fn bonus_load(&self, e: &Entity) -> i64 {
        self.gains(e).map(|x| if let Effect::Load { credits } = x { credits } else { 0 }).sum()
    }

    /// What `e` learns, in percent of normal.
    pub(crate) fn learning(&self, e: &Entity) -> u32 {
        let more: i32 =
            self.gains(e).map(|x| if let Effect::Experience { percent } = x { percent - 100 } else { 0 }).sum();
        (100 + more).max(0) as u32
    }

    /// Whether `e` goes up when it is destroyed no longer.
    pub(crate) fn made_safe(&self, e: &Entity) -> bool {
        self.gains(e).any(|x| x == Effect::Safe)
    }

    /// What its hits do to whoever is in a building, and with what.
    pub(crate) fn busts(&self, e: &Entity, kind: DamageKind) -> Option<(i32, DamageKind)> {
        self.gains(e).find_map(|x| if let Effect::Busts { damage } = x { Some((damage, kind)) } else { None })
    }

    /// Whether the missile `shooter` fires at `target` this tick goes after its flares. Drawn as a
    /// stray shot is (`World::stray`), so the order in which units fire makes no difference.
    pub(crate) fn evades(&self, target: EntityId, shooter: EntityId) -> bool {
        let Some(t) = self.entity(target).filter(|t| self.aloft(t)) else { return false };
        let share: i32 = self.gains(t).map(|x| if let Effect::Evade { percent } = x { percent } else { 0 }).sum();
        let seed = (self.tick() as u64) << 32 | shooter.index as u64;
        share > 0 && (Pcg32::new(seed, target.index as u64).below(100) as i32) < share
    }

    pub(crate) fn has(&self, player: PlayerId, upgrade: crate::defs::UpgradeId) -> bool {
        self.player(player).upgrades.contains(&upgrade)
    }
}
