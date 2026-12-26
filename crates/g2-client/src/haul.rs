//! How collectors take on supplies and bring them in, as it is seen: the EU's lifter hovers over the
//! pile and winches crates up on a cable, two at a time, and lets the whole load down at the depot;
//! the APA's truck swings them into its hopper with its crane; a GLA worker bends down for a box and
//! walks off with it in both arms. A pile gets smaller by a thing at a time.
//!
//! src: in Zero Hour the Chinook lets a line down and hangs its load from it, the worker has his own
//! walk with a box in his hands, the truck shows a load only while it has one, and a warehouse hides
//! its boxes one by one (`W3DSupplyDraw`).
//!
//! All of it follows from the sim's state and the share of the tick gone by (`of`), so it needs
//! nothing of the sim beyond what it hashes anyway and looks the same in a replay.

use bevy::prelude::*;
use g2_sim::entity::GatherPhase;
use g2_sim::{Entity, Order};

use crate::sim::{Sim, to_world};

/// A pile this large shows everything the model has; src: Zero Hour's `StartingBoxes`, 400 of 75.
const FULL_PILE: f32 = 30_000.0;

/// How often the lifter's winch and the truck's crane go for a full load, and so how many bundles
/// their models have.
pub const HOISTS: u8 = 4;
pub const GRABS: u8 = 2;

/// How high above its own ground the lifter's model has the bottom of a bundle on its hook, reeled
/// in, and that of a whole load.
const ON_HOOK: f32 = 6.22;
const LOADED: f32 = 5.64;

/// Where the crane on the truck's back stands, and how far behind it the hook hangs at rest.
pub const CRANE: Vec3 = Vec3::new(0.0, 2.95, 0.42);
pub const JIB: f32 = 1.9;
/// How far the crane reaches at most, how short of a pile's middle it grabs, and how far down.
const REACH: f32 = 6.0;
const SHORT: f32 = 2.4;
const DIP: f32 = 1.1;

/// What a collector's load and gear show, or how much of a pile is left.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Haul {
    /// The share of a full load that lies in its place; of a pile, what is left.
    pub full: f32,
    /// Something hangs on the hook, and how far that has moved from there to its place.
    pub hung: bool,
    pub stow: f32,
    /// How far down the hook is, metres.
    pub drop: f32,
    /// The whole load goes down with it.
    pub whole: bool,
    /// How far the crane is turned from the hopper, and pushed out.
    pub swing: f32,
    pub reach: f32,
    /// A worker's arms are free for a box, he has one, and how far he bends down for it, 0 to 1.
    pub hands: bool,
    pub boxed: bool,
    pub stoop: f32,
}

/// A collector at its dock with its turn come: at which, how long it has been at it and how long it
/// takes, seconds.
struct Turn {
    at: g2_sim::EntityId,
    loads: bool,
    t: f32,
    of: f32,
}

fn turn(sim: &Sim, e: &Entity, alpha: f32) -> Option<Turn> {
    let spec = sim.world.rules.def(e.def).collector()?;
    let Order::Gather { pile, phase } = e.order else { return None };
    let (at, loads, left, of) = match phase {
        GatherPhase::Loading { ticks_left } => (pile, true, ticks_left, spec.load_ticks),
        GatherPhase::Unloading { depot, ticks_left } => (depot, false, ticks_left, spec.unload_ticks),
        _ => return None,
    };
    // One that still has all of it to go waits for whoever is before it.
    let gone = of.checked_sub(left).filter(|&g| g > 0)?;
    let secs = |t: f32| t / g2_sim::TICKS_PER_SECOND as f32;
    Some(Turn { at, loads, t: secs(gone as f32 - 1.0 + alpha), of: secs(of as f32) })
}

/// From 0 at `a` to 1 at `b`, starting and ending gently.
fn ease(t: f32, a: f32, b: f32) -> f32 {
    let x = ((t - a) / (b - a).max(1e-4)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Turn {
    /// When the lifter is over its dock and when it leaves again, seconds.
    fn over(&self) -> [f32; 2] {
        if self.loads { [0.8, self.of - 0.6] } else { [self.of * 0.2, self.of * 0.84] }
    }
}

/// How far from where the sim has it lifter `e` is drawn: over the pile or the landing pad it works
/// at, which the sim keeps it beside.
pub fn berth(sim: &Sim, e: &Entity, alpha: f32) -> Vec3 {
    let def = sim.world.rules.def(e.def);
    if !def.flies() || def.collector().is_none() {
        return Vec3::ZERO;
    }
    let Some(turn) = turn(sim, e, alpha) else { return Vec3::ZERO };
    let Some(dock) = sim.world.entity(turn.at) else { return Vec3::ZERO };
    let [a, b] = turn.over();
    let to = to_world(dock.pos) + pad(sim, dock) - to_world(e.pos);
    to.with_y(0.0) * (ease(turn.t, 0.0, a) - ease(turn.t, b, turn.of))
}

/// Where the lifter lets its load down at `dock`, from its middle.
fn pad(sim: &Sim, dock: &Entity) -> Vec3 {
    let def = sim.world.rules.def(dock.def);
    let turned = Quat::from_rotation_y(crate::sim::facing(dock));
    // The marked pad of the EU's own center (`eu_buildings::supply_center`), else the front yard.
    turned
        * match def.name {
            "EU Supply Center" => Vec3::new(2.6, 0.0, 2.3) * def.radius.to_f32() / 7.09,
            _ if def.is_building() => Vec3::Z * def.radius.to_f32() * 0.8,
            _ => Vec3::ZERO,
        }
}

/// How high what is left of a pile stands.
fn heap(share: f32) -> f32 {
    1.0 + 2.6 * share.clamp(0.0, 1.0)
}

fn left(e: &Entity) -> f32 {
    (e.resource as f32 / FULL_PILE).min(1.0)
}

/// What `e` shows, its model standing at `root`.
pub fn of(sim: &Sim, e: &Entity, root: &Transform, alpha: f32) -> Haul {
    let def = sim.world.rules.def(e.def);
    if matches!(def.class, g2_sim::Class::SupplyPile) {
        return Haul { full: left(e), ..Haul::default() };
    }
    let Some(spec) = def.collector() else { return Haul::default() };
    let share = |credits: i64| (credits as f32 / spec.capacity.max(1) as f32).min(1.0);
    let idle = Haul { full: share(e.cargo), ..Haul::default() };
    let turn = turn(sim, e, alpha);
    let dock = turn.as_ref().and_then(|t| sim.world.entity(t.at));
    if def.is_constructor() {
        // A worker who builds has his shovel in his hands.
        let builds = matches!(e.order, Order::Construct { .. } | Order::Repair { .. });
        let has = e.cargo > 0 && !builds;
        let Some(turn) = turn else { return Haul { hands: has, boxed: has, ..idle } };
        let u = turn.t / turn.of;
        let stoop = ease(u, 0.0, 0.45) - ease(u, 0.55, 1.0);
        return Haul { hands: true, boxed: (u >= 0.5) == turn.loads, stoop, ..idle };
    }
    let (Some(turn), Some(dock)) = (turn, dock) else { return idle };
    let hoists = if def.flies() { HOISTS } else { GRABS } as f32;
    // It goes no more often than there is something for it.
    let times = |credits: i64| (share(credits) * hoists).ceil().max(1.0);
    if def.flies() {
        let [a, b] = turn.over();
        let u = (turn.t - a) / (b - a);
        let at = to_world(dock.pos);
        let above = root.translation.y - sim.ground_y(at.x, at.z);
        if !turn.loads {
            let drop = (above + LOADED - 0.35).max(0.0) * (ease(u, 0.0, 0.5) - ease(u, 0.58, 1.0));
            let down = u >= 0.54;
            return Haul { full: if down { 0.0 } else { idle.full }, drop, whole: !down, ..idle };
        }
        let deep = (above + ON_HOOK - heap(left(dock))).max(0.0);
        let times = times(e.cargo + dock.resource.min(spec.capacity));
        let (k, v) = step(u, times);
        let drop = deep * (ease(v, 0.0, 0.34) - ease(v, 0.46, 0.86));
        return Haul { full: k / hoists, hung: (0.41..1.0).contains(&v), stow: ease(v, 0.84, 1.0), drop, ..idle };
    }
    let u = turn.t / turn.of;
    if !turn.loads {
        return Haul { full: idle.full * (1.0 - u).max(0.0), ..idle };
    }
    let times = times(e.cargo + dock.resource.min(spec.capacity));
    let (k, v) = step(u, times);
    // To the pile the short way round, seen from the crane.
    let to = root.rotation.inverse() * (to_world(dock.pos) - root.translation) - CRANE;
    let away = (-to.x).atan2(-to.z);
    let out = ease(v, 0.0, 0.34) - ease(v, 0.5, 0.86);
    let far = (to.with_y(0.0).length() - SHORT).clamp(JIB, REACH) - JIB;
    let drop = DIP * (ease(v, 0.28, 0.4) - ease(v, 0.44, 0.56)) + 0.5 * (ease(v, 0.84, 0.93) - ease(v, 0.95, 1.0));
    let hung = (0.42..0.94).contains(&v);
    let full = (k + f32::from(v >= 0.94)) / hoists;
    Haul { full, hung, drop, swing: away * out, reach: far * out, ..idle }
}

/// Which of `times` goes `u` of the way through is in, and how far into it.
fn step(u: f32, times: f32) -> (f32, f32) {
    let at = (u.clamp(0.0, 1.0) * times).min(times);
    let k = at.floor();
    (k, if k >= times { 0.0 } else { at - k })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Gear, Limb, Motion};
    use crate::procanim::{Pose, place};
    use g2_sim::Faction;

    /// Round after round each side's collector shows its load where the sim has it: none on the way
    /// out, all of it on the way home; a lifter's and a truck's grows by a bundle at a time, and
    /// nothing that stays in sight jumps on the way.
    #[test]
    fn collectors_are_seen_to_load_and_unload() {
        for (faction, jump) in [(Faction::Eu, 2.0), (Faction::Apa, 1.8), (Faction::Gla, 0.6)] {
            let mut sim = Sim::new(g2_rules::crater_ridge(), None, 3, Sim::players([faction, faction], true));
            sim.fog = false;
            let parts: Vec<_> = sim
                .world
                .rules
                .defs
                .iter()
                .filter(|d| d.faction == Some(faction) && d.collector().is_some())
                .flat_map(crate::models::parts_for)
                .filter(|p| {
                    let load = Motion::comes_and_goes(p.motion);
                    load || matches!(p.motion, Motion::Haul(_) | Motion::Soldier { limb: Limb::Body, .. })
                })
                .collect();
            let (mut one, mut before) = (None, Vec::<Transform>::new());
            let (mut loads, mut trips, mut most, mut was) = (std::collections::BTreeSet::new(), 0, 0.0f32, 0);
            for _ in 0..4500 {
                sim.world.step();
                let found = sim.world.entities().find(|e| {
                    one.is_none_or(|id| id == e.id)
                        && e.owner == Some(sim.local)
                        && matches!(e.order, Order::Gather { .. })
                });
                let Some(e) = found else {
                    // Called away to build: on to another.
                    (one, was) = (None, 0);
                    before.clear();
                    continue;
                };
                one = Some(e.id);
                let root =
                    Transform::from_translation(sim.to_world(e.pos) + Vec3::Y * crate::view::flight_height(&sim, e));
                let h = of(&sim, e, &root, 1.0);
                let off = berth(&sim, e, 1.0);
                match e.order {
                    Order::Gather { phase: GatherPhase::ToPile, .. } if e.cargo == 0 => {
                        assert!(h.full == 0.0 && !h.boxed && !h.hung && off == Vec3::ZERO, "{faction:?}: {h:?}");
                    }
                    Order::Gather { phase: GatherPhase::ToDepot { .. }, .. } => {
                        assert!(h.full > 0.0 && !h.hung && h.drop == 0.0 && off == Vec3::ZERO, "{faction:?}: {h:?}");
                        assert!(faction != Faction::Gla || h.boxed);
                    }
                    Order::Gather { phase: GatherPhase::Loading { .. }, .. } => {
                        loads.insert((h.full * 100.0) as i32);
                        most = most.max(h.drop);
                    }
                    _ => {}
                }
                trips += i32::from(was > 0 && e.cargo == 0);
                was = e.cargo;
                let pose =
                    Pose { t: sim.world.tick() as f32 / 30.0, fired: 1e3, unit: true, haul: h, ..Pose::default() };
                let now: Vec<_> = parts.iter().map(|p| place(p.motion, &p.transform(), &pose)).collect();
                for ((a, b), p) in before.iter().zip(&now).zip(&parts) {
                    let seen = a.scale != Vec3::ZERO && b.scale != Vec3::ZERO;
                    let far = a.translation.distance(b.translation);
                    assert!(!seen || far < jump, "{faction:?}: {p:?} jumps {far} at {h:?}");
                    assert!(b.is_finite(), "{p:?}");
                }
                before = now;
            }
            assert!(trips >= 2, "{faction:?}: {trips} trips");
            let hoists = [i32::from(HOISTS), i32::from(GRABS), 1][faction as usize];
            assert!(loads.len() as i32 >= hoists, "{faction:?}: {loads:?}");
            assert!(faction != Faction::Eu || most > 5.0, "the line goes {most} down");
        }
    }

    /// Of a pile everything is there while it is full, less and less after, something to the last.
    #[test]
    fn a_pile_goes_a_thing_at_a_time() {
        let pile = g2_rules::rules().defs.iter().find(|d| d.name == "Supply Pile").unwrap();
        let parts = crate::models::parts_for(pile);
        let shown = |full: f32| {
            let pose = Pose { haul: Haul { full, ..Haul::default() }, ..Pose::default() };
            let load = parts.iter().filter(|p| matches!(p.motion, Motion::Haul(Gear::Load { .. })));
            load.filter(|p| place(p.motion, &p.transform(), &pose).scale != Vec3::ZERO).count()
        };
        assert!(shown(1.0) >= 12 && shown(0.0) == 0 && shown(0.05) >= 1);
        assert!((1..=20).all(|k| shown(k as f32 / 20.0) >= shown((k - 1) as f32 / 20.0)));
    }
}
