//! How vehicles and helicopters get up to speed and brake (Zero Hour's `Acceleration` and
//! `Braking`). Infantry and most tanks reach theirs at once.

use crate::entity::EntityId;
use crate::fixed::Fx;
use crate::world::World;

impl World {
    /// How far `id` gets this tick if it means to go at `speed` and has `left` to go until it
    /// stops. It starts from a standstill if it didn't drive the tick before.
    pub(crate) fn ease(&mut self, id: EntityId, left: Fx, speed: Fx) -> Fx {
        let e = self.entities.get(id).unwrap();
        let Some(go) = self.rules.def(e.def).momentum else { return speed };
        let gain = if self.battered(e) { go.damaged } else { go.gain };
        let (was, tick) = e.pace;
        let was = if tick + 1 == self.tick { was } else { Fx::ZERO };
        // No faster than it can still brake from, but it always gets there.
        let brakes = (go.brakes * left * Fx::from_int(2)).sqrt().max(go.brakes);
        let to = if was > speed { speed.max(was - go.brakes) } else { speed.min(was + gain) };
        let to = to.min(brakes);
        self.entities.get_mut(id).unwrap().pace = (to, self.tick);
        to
    }
}
