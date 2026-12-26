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

    /// How far `e` goes in a tick, whole and badly damaged.
    fn speeds_of(&self, e: &Entity) -> (Fx, Fx) {
        let d = self.rules.def(e.def);
        self.gains(e).fold((d.speed(), d.damaged_speed), |best, x| match x {
            Effect::Speed { speed, damaged } if speed > best.0 => (speed, damaged),
            _ => best,
        })
    }

    /// How far `e` goes in a tick.
    pub fn speed_of(&self, e: &Entity) -> Fx {
        let (whole, damaged) = self.speeds_of(e);
        if self.battered(e) { damaged } else { whole }
    }

    /// How far `e` would go in a tick if it were whole: what a group sets its pace by, so that one
    /// damaged unit falls back instead of holding up the rest.
    pub(crate) fn full_speed_of(&self, e: &Entity) -> Fx {
        self.speeds_of(e).0
    }

    /// Whether `e` is so badly damaged that it is slowed down: 35% of its hit points or less (Zero
    /// Hour's `UnitReallyDamagedThreshold` and `MovementPenaltyDamageState`).
    pub fn battered(&self, e: &Entity) -> bool {
        e.hp as i64 * 100 <= self.max_hp(e) as i64 * 35
    }

    /// How fast the plane `e` flies to an attack and home.
    pub(crate) fn jet_speeds(&self, e: &Entity) -> Option<[Fx; 2]> {
        let jet = self.rules.def(e.def).jet?;
        Some(if self.battered(e) { jet.damaged } else { [jet.attack_speed, jet.return_speed] })
    }

    /// Whether `e` lets what comes near pass until it is told to fire: artillery always does, and
    /// who is hidden, so as not to give itself away. One hidden by a general's power needn't mind.
    pub(crate) fn waits(&self, e: &Entity) -> bool {
        use crate::defs::Unasked;
        let d = self.rules.def(e.def);
        match d.unasked {
            Unasked::Never => true,
            Unasked::Hidden => false,
            Unasked::InSight => {
                let own = d.stealth
                    || d.stealth_by.is_some_and(|u| e.owner.is_some_and(|o| self.player(o).upgrades.contains(&u)));
                own && self.hidden(e)
            }
        }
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
