//! Selling a building (Zero Hour's `BuildAssistant::sellObject`): it stops working at once, comes
//! down and pays only then. Until it has, it can be shot, and then there is no money.

use crate::TICKS_PER_SECOND;
use crate::command::Reject;
use crate::entity::{Entity, EntityId, Order, PlayerId};
use crate::world::{Event, World};

/// The scaffolding goes up, the building comes down, the scaffolding goes: 1.5, 3 and 1.5 s.
const SCAFFOLD: u32 = TICKS_PER_SECOND * 3 / 2;
const DOWN: u32 = TICKS_PER_SECOND * 3;
/// How long a sale takes.
pub const SALE_TICKS: u32 = SCAFFOLD + DOWN + SCAFFOLD;

impl World {
    pub(crate) fn sell(&mut self, player: PlayerId, building: EntityId) -> Result<(), Reject> {
        self.owned(player, building)?;
        self.sale_price(building).ok_or(Reject::CannotSell)?;
        let tick = self.tick;
        let b = self.entities.get_mut(building).unwrap();
        (b.selling, b.order) = (Some(tick), Order::Idle);
        for p in core::mem::take(&mut b.queue) {
            self.pay(player, p.item, -1);
        }
        self.leave_for_good(building);
        Ok(())
    }

    /// Pays for what has come down.
    pub(crate) fn update_sales(&mut self) {
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let done = e.hp > 0 && e.selling.is_some_and(|t| self.tick >= t + SALE_TICKS);
            let Some(player) = e.owner.filter(|_| done) else { continue };
            let (def, at, credits) = (e.def, e.pos, self.price_of(e.def));
            self.players[player.0 as usize].credits += credits;
            self.entities.despawn(id);
            self.events.push(Event::Sold { player, def, at, credits });
        }
    }

    /// How much of building `e` stands, 0 to 1, while it goes up or comes down.
    pub fn standing_share(&self, e: &Entity) -> Option<f32> {
        if let Some(t) = e.selling {
            let down = (self.tick - t).saturating_sub(SCAFFOLD) as f32 / DOWN as f32;
            return Some((1.0 - down).clamp(0.0, 0.99));
        }
        Some((e.construction? as f32 / self.build_ticks_of(e.def).max(1) as f32).clamp(0.0, 1.0))
    }
}
