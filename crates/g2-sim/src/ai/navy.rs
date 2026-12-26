//! Boats: a ramp once there is money for more than the army, where the water by its base leads to
//! something of the enemy's; boats for the guns there, ducks for the buildings.

use super::base::Look;
use super::{Ai, narrows};
use crate::command::CommandKind;
use crate::defs::{Def, DefId};
use crate::entity::{Entity, EntityId, Order};
use crate::fixed::{Fx, Vec2};
use crate::map::AiLevel;
use crate::world::World;

/// The most it has of each kind of boat; it sails once it has this many.
const BOATS: usize = 3;
const SQUADRON: usize = 2;
/// How far from one of its buildings it goes for a place by the water.
const HARBOUR: Fx = Fx::from_int(70);
/// How far around the water nearest to a building it looks for one, and in what steps.
const SEARCH: i64 = 4;
const STEP: Fx = Fx::from_int(6);

/// Something of the enemy's a boat can get at, a building or another boat: which, the water next to it, and
/// its price.
struct Mark {
    id: EntityId,
    pos: Vec2,
    water: Vec2,
    price: i64,
}

impl Ai {
    /// What boats have to go for: the enemy's buildings it knows of within `reach` of the water, edge to boat,
    /// and the boats it sees.
    fn waterside(&self, world: &World, reach: Fx) -> Vec<Mark> {
        if !world.has_sea() {
            return Vec::new();
        }
        let known = world.vision(self.player).memory.iter();
        let boats = world.entities().filter(|e| {
            let me = self.player;
            world.rules.def(e.def).floats && e.hp > 0 && world.hostile(me, e.owner) && world.attackable(me, e.id)
        });
        let price = |d: &Def| d.cost.credits.max(1);
        let boats = boats.map(|e| Mark { id: e.id, pos: e.pos, water: e.pos, price: price(world.rules.def(e.def)) });
        known
            .filter(|(_, s)| world.hostile(self.player, Some(s.owner)))
            .filter_map(|(&id, s)| {
                let d = world.rules.def(s.def);
                let water = world.water_near(s.pos, d.radius + reach)?;
                Some(Mark { id, pos: s.pos, water, price: price(d) })
            })
            .chain(boats)
            .collect()
    }

    /// Whether a power that comes by water has anything to go for.
    pub(super) fn has_waterside(&self, world: &World) -> bool {
        !self.waterside(world, crate::sea::REACH).is_empty()
    }

    /// Where it puts `def`, a building that launches boats: by water near its base that leads to
    /// the enemy, on ground `builder` gets to.
    pub(super) fn harbour(&self, look: &Look, def: DefId, builder: Vec2) -> Option<Vec2> {
        let (world, rules) = (look.world, look.world.rules);
        let d = rules.def(def);
        let reach = d.produces.iter().filter_map(|&u| rules.def(u).weapon()).map(|w| w.range).max()?;
        let marks = self.waterside(world, reach);
        if marks.is_empty() {
            return None;
        }
        let base = look.mine.iter().filter(|e| rules.def(e.def).is_base() && e.is_complete());
        let mut shores: Vec<Vec2> = base
            .filter_map(|b| world.water_near(b.pos, HARBOUR))
            .filter(|&w| marks.iter().any(|m| world.joined(w, m.water)))
            .collect();
        shores.sort_by_key(|p| (p.distance(look.home), p.x, p.y));
        shores.dedup();
        let good = |p: Vec2| {
            world.check_placement(def, p, crate::fixed::Angle(0)).is_ok()
                && world.nav.same_area(p, builder)
                && !narrows(world, def, p)
                && world.slipway(d, p).is_some_and(|w| marks.iter().any(|m| world.joined(w, m.water)))
        };
        shores.into_iter().find_map(|w| {
            let steps = || -SEARCH..=SEARCH;
            let near = steps().flat_map(|y| steps().map(move |x| (x, y)));
            near.map(|(x, y)| w + Vec2::new(STEP * Fx::from_int(x), STEP * Fx::from_int(y)))
                .filter(|&p| good(p))
                .min_by_key(|p| (p.distance(look.home), p.x, p.y))
        })
    }

    /// How many of the boat `d` it wants: none without something for them to go for.
    pub(super) fn boats_wanted(&self, look: &Look, d: &Def) -> usize {
        let Some(w) = d.weapon() else { return 0 };
        if self.level == AiLevel::Easy || self.waterside(look.world, w.range).is_empty() { 0 } else { BOATS }
    }

    /// Sends the boats: ducks at the dearest building in reach that no other is under way to, the
    /// others together to the water by the nearest. Returns them all: the army has no use for them.
    pub(super) fn navy(&self, look: &Look, out: &mut Vec<CommandKind>) -> Vec<EntityId> {
        let (world, rules) = (look.world, look.world.rules);
        let boats: Vec<&&Entity> = look.mine.iter().filter(|e| rules.def(e.def).floats).collect();
        let idle = |e: &&&&Entity| e.order == Order::Idle && e.hp > 0 && !e.stunned() && !world.scripted(e.id);
        let mut taken: Vec<EntityId> = boats.iter().filter_map(|e| e.order.target()).collect();
        let mut squadron: Vec<&&Entity> = Vec::new();
        // Knowing of nothing, it goes and looks: the water it hasn't seen nearest to where an enemy started,
        // or when it has seen it all, what it can't see now.
        let vision = world.vision(self.player);
        let starts = super::other_starts(world, self.player, look.home);
        let look_there = |u: &Entity| {
            let near = |p: Vec2| starts.iter().map(|s| s.distance(p)).min().unwrap_or(Fx::ZERO);
            let cells = |new: bool| {
                let unseen = move |p: &Vec2| if new { !vision.is_explored(*p) } else { !vision.is_visible(*p) };
                world.sea_around(u.pos).filter(unseen).min_by_key(|&p| (near(p), p.x, p.y))
            };
            let target = cells(true).or_else(|| cells(false))?;
            Some(CommandKind::Move { units: vec![u.id], target })
        };
        for &u in boats.iter().filter(idle) {
            let Some(w) = rules.def(u.def).weapon().filter(|_| world.tick() >= self.pace.first_attack) else {
                continue;
            };
            if !w.suicidal {
                squadron.push(u);
                continue;
            }
            let marks = self.waterside(world, w.range);
            let mark = marks
                .iter()
                .filter(|m| world.joined(u.pos, m.water) && world.attackable(self.player, m.id))
                .max_by_key(|m| (!taken.contains(&m.id), m.price, m.id));
            if let Some(m) = mark {
                taken.push(m.id);
                out.push(CommandKind::Attack { units: vec![u.id], target: m.id });
            } else {
                out.extend(look_there(u));
            }
        }
        if squadron.len() >= SQUADRON {
            let from = squadron[0].pos;
            let reach = rules.def(squadron[0].def).weapon().map_or(Fx::ZERO, |w| w.range);
            let marks = self.waterside(world, reach);
            let next = marks
                .iter()
                .filter(|m| world.joined(from, m.water))
                .min_by_key(|m| (m.water.distance(from), m.pos.x, m.pos.y));
            if let Some(m) = next {
                let units = squadron.iter().map(|e| e.id).collect();
                // There already, and nothing shot at: at the building itself.
                let there = m.water.distance(from) <= Fx::from_int(6) && world.attackable(self.player, m.id);
                out.push(if there {
                    CommandKind::Attack { units, target: m.id }
                } else {
                    CommandKind::AttackMove { units, target: m.water }
                });
            } else {
                out.extend(squadron.iter().filter_map(|u| look_there(u)));
            }
        }
        boats.iter().map(|e| e.id).collect()
    }
}
