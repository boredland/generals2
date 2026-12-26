//! Built-in opponent. It runs inside the simulation and only issues ordinary commands, so a
//! replay of an AI match reproduces exactly without recording AI decisions separately.
//!
//! How it runs its base, its economy, its training and its powers is in `base`; how its army
//! fights is here. `Easy` keeps the few small teams of Zero Hour's (`Rules::easy`), sends them out by
//! the clock and defends with the units at home; in a mission it sends its army in waves of five. The
//! others judge the battle first: they keep an estimate of the enemy army they have seen, attack
//! only with an army that outweighs it, pull units out of a fight they are losing, call the
//! field army home when the base is attacked by more than its guards can hold, keep their
//! guns at the far end of their band and route constructors home around enemies.

use crate::command::CommandKind;
use crate::defs::{BuildingRole, Class, DefId};
use crate::entity::{DeployState, Entity, EntityId, Order, PlayerId};
use crate::fixed::{Angle, Fx, Vec2};
use crate::map::{AiLevel, Pace};
use crate::world::{TICKS_PER_SECOND, World};

mod base;
mod navy;
mod roles;

/// Decisions every second, not every tick: cheaper and closer to a human's pace.
const THINK_INTERVAL: u32 = TICKS_PER_SECOND;
/// Idle combat units gather at the factory until there are this many, then attack together.
const WAVE: usize = 5;
/// Normal's first waves are bigger: a wave of five met defenders it couldn't beat.
const NORMAL_WAVE: usize = 7;
/// Each time this long has passed without an attack, an army insists on less of an edge: first on
/// being as strong as the enemy, then half as strong, then on nothing. Zero Hour's never ask.
const PATIENCE: u32 = 3 * 60 * TICKS_PER_SECOND;
/// Enemy units this close to the edge of one of our buildings trigger the whole army's
/// defence; the zone grows with the buildings themselves.
const DEFEND_RADIUS: Fx = Fx::from_int(40);
/// A wave's own fight: enemies this close to its centre count against it.
const BATTLE_RADIUS: Fx = Fx::from_int(60);
/// One enemy unit in `Ai::known`: it is forgotten over some minutes.
const SEEN: i64 = 64;
/// Constructors move home when an armed enemy comes this close.
const DANGER_RADIUS: Fx = Fx::from_int(45);

/// How many units it attacks with. The enemy has turrets and an economy that keeps growing, so
/// waves grow too, by one a minute up to twice the size.
fn wave(world: &World) -> usize {
    NORMAL_WAVE + 1 + (world.tick() / (60 * TICKS_PER_SECOND)).min(8) as usize
}

pub struct Ai {
    player: PlayerId,
    level: AiLevel,
    pace: Pace,
    /// A skirmish Easy, which goes by `Rules::easy`.
    teams: bool,
    /// Those of its teams' units that are on their way to the enemy: they fight on until they fall.
    sent: Vec<EntityId>,
    /// Combat strength of the largest enemy army seen lately (see `strength`), fading by a
    /// 64th every second, so an army out of sight still counts for a while.
    enemy_seen: i64,
    /// By kind, the most of the enemy's armed units seen at once lately, times `SEEN`, fading
    /// likewise: what it arms against (`Ai::foes`). Things sent count too (`Ai::fought`).
    known: Vec<(DefId, i64)>,
    /// No new wave before this tick: set by a retreat, so the army regroups first.
    regroup_until: u32,
    /// When it last sent its army out.
    last_wave: u32,
}

/// What a unit adds to a fight: hit points times damage per second, so a fresh tank counts
/// for more than a damaged one and a fast gun for more than a slow one, with its owner's
/// upgrades and its rank. Unarmed units and every building (a base defence holds its ground,
/// it is no army to outweigh): 0.
pub fn strength(world: &World, e: &Entity) -> i64 {
    let d = world.rules.def(e.def);
    if !d.is_unit() {
        return 0;
    }
    let Some(w) = d.weapon_for(e.deploy == DeployState::Deployed).or(d.deploy.map(|dep| dep.weapon)) else {
        return 0;
    };
    let w = world.unit_weapon(e, w);
    // Its own charge, or interference, is no fire to stand up to.
    let damage = if w.suicidal || w.kind.subdues() { w.damage / 10 } else { w.damage };
    e.hp.max(0) as i64 * base::per_second(d, &w, damage)
}

impl Ai {
    /// An AI for `player`. In a mission, whose difficulty sets its own pace, every level plays
    /// at full pace, `Easy` without its teams, and `Normal` plays as `Hard`: the missions were measured
    /// that way.
    pub fn new(player: PlayerId, level: AiLevel, mission: bool) -> Ai {
        let level = if mission && level == AiLevel::Normal { AiLevel::Hard } else { level };
        let pace = if mission { AiLevel::Hard.pace() } else { level.pace() };
        let teams = !mission && level == AiLevel::Easy;
        Ai {
            player,
            level,
            pace,
            teams,
            sent: Vec::new(),
            enemy_seen: 0,
            known: Vec::new(),
            regroup_until: 0,
            last_wave: 0,
        }
    }

    pub fn level(&self) -> AiLevel {
        self.level
    }

    /// Hash input: the state it decides on. `Onslaught` keeps none, nor does `Easy` in a mission.
    pub(crate) fn hash_into(&self, mut put: impl FnMut(u64)) {
        if self.level.judges() {
            put(self.enemy_seen as u64);
            for &(d, n) in &self.known {
                put((d.0 as u64) << 48 | n as u64);
            }
            put(self.regroup_until as u64);
            put(self.last_wave as u64);
        }
        for e in &self.sent {
            put((e.index as u64) << 32 | e.generation as u64);
        }
    }

    /// Where an area power for our own side (`defs::Field`) does most: over our combat units in a
    /// fight, the spot with the most of them within its radius, at least three, with an armed
    /// enemy unit within 40 of that spot; a healing one also once a good part of a tank's hit
    /// points is missing there.
    fn field_target(&self, world: &World, mine: &[&Entity], f: crate::defs::Field) -> Option<Vec2> {
        let best = |points: &[Vec2], weight: &dyn Fn(Vec2) -> i64| {
            points.iter().map(|&p| (weight(p), p)).filter(|&(w, _)| w > 0).max_by_key(|&(w, p)| (w, p.x, p.y))
        };
        let enemies: Vec<&Entity> = world
            .entities()
            .filter(|e| world.hostile(self.player, e.owner) && e.hp > 0 && world.sees(self.player, e))
            .filter(|e| world.rules.def(e.def).is_unit() && !world.rules.def(e.def).flies())
            .collect();
        let army: Vec<&&Entity> = mine
            .iter()
            .filter(|e| world.rules.def(e.def).is_unit() && world.rules.def(e.def).weapon().is_some())
            .filter(|e| e.inside.is_none() && !world.rules.def(e.def).flies())
            .collect();
        let points: Vec<Vec2> = army.iter().map(|e| e.pos).collect();
        let near = |p: Vec2| army.iter().filter(move |e| e.pos.distance(p) <= f.radius);
        let fight = |p: Vec2| {
            enemies.iter().any(|e| world.rules.def(e.def).weapon().is_some() && e.pos.distance(p) <= Fx::from_int(40))
        };
        let hurt = |p: Vec2| near(p).map(|e| (world.max_hp(e) - e.hp).max(0) as i64).sum::<i64>();
        let weight = |p: Vec2| {
            let n = near(p).count() as i64;
            if n >= 3 && (fight(p) || (f.hp > 0 && hurt(p) >= 600)) { n } else { 0 }
        };
        best(&points, &weight).map(|(_, p)| p)
    }

    pub(crate) fn think(&mut self, world: &World, out: &mut Vec<CommandKind>) {
        if world.tick() % THINK_INTERVAL != self.player.0 as u32 % THINK_INTERVAL {
            return;
        }
        if self.level == AiLevel::Onslaught {
            self.onslaught(world, out);
            return;
        }
        let me = self.player;
        let rules = world.rules;
        let mine: Vec<_> = world.entities().filter(|e| e.owner == Some(me)).collect();
        let cc = mine.iter().find(|e| rules.def(e.def).role() == Some(BuildingRole::CommandCenter));
        // Endangered constructors get away first; one sent off this second builds nothing.
        let fleeing = self.protect_constructors(world, &mine, cc.map(|c| c.pos), out);
        let idle_constructor = mine
            .iter()
            .find(|e| {
                // One mending a building is as good as idle: anything to build comes first.
                rules.def(e.def).is_constructor()
                    && matches!(e.order, Order::Idle | Order::Repair { .. })
                    && !fleeing.contains(&e.id)
            })
            .map(|e| e.id);
        // Before the decisions below, so an order to build given this second replaces it.
        self.mend(world, &mine, idle_constructor, out);
        let home = cc.map(|c| c.pos).or_else(|| mine.first().map(|e| e.pos));
        self.remember(world);
        let busy = self.manage(world, &mine, home, &fleeing, out);
        self.fight(world, &mine, home, &busy, out);
    }

    /// Keeps count of what the enemy has in the field (`Ai::known`).
    fn remember(&mut self, world: &World) {
        if !self.level.judges() {
            return;
        }
        let mut now: Vec<(DefId, i64)> = Vec::new();
        for e in world.entities().filter(|e| world.hostile(self.player, e.owner) && world.sees(self.player, e)) {
            if strength(world, e) > 0 || e.sent.is_some() {
                match now.iter_mut().find(|k| k.0 == e.def) {
                    Some(k) => k.1 += SEEN,
                    None => now.push((e.def, SEEN)),
                }
            }
        }
        for k in &mut self.known {
            k.1 -= k.1 / SEEN + 1;
        }
        for (d, n) in now {
            match self.known.iter_mut().find(|k| k.0 == d) {
                Some(k) => k.1 = k.1.max(n),
                None => self.known.push((d, n)),
            }
        }
        self.known.retain(|k| k.1 > 0);
    }

    /// The army: armed units (not base defences, which don't move) but for the `busy`. Units
    /// inside a garrison hold it; they aren't sent anywhere. A mission's scripted squads
    /// (patrols, guards, routed waves) follow their script instead, planes `Ai::planes`, and
    /// whoever is at something with their hands finishes it.
    fn fight(
        &mut self,
        world: &World,
        mine: &[&Entity],
        home: Option<Vec2>,
        busy: &[EntityId],
        out: &mut Vec<CommandKind>,
    ) {
        let rules = world.rules;
        let army: Vec<_> = mine
            .iter()
            .copied()
            .filter(|e| rules.def(e.def).is_unit() && rules.def(e.def).weapon().is_some() && e.inside.is_none())
            .filter(|e| !world.scripted(e.id))
            .filter(|e| rules.def(e.def).jet.is_none() && !busy.contains(&e.id))
            .filter(|e| !matches!(e.order, Order::Cast { .. } | Order::Escort { .. } | Order::Strike { .. }))
            .collect();
        let placed = self.place_guns(world, &army, home, out);
        let posted = self.man_turrets(world, mine, &army, out);
        let army: Vec<_> = army.into_iter().filter(|e| !placed.contains(&e.id) && !posted.contains(&e.id)).collect();
        // One that fires only set up (the Sunstorm) has no place in the army: it guards the base.
        let siege = |e: &&&Entity| {
            let d = rules.def(e.def);
            d.weapon().is_none() && d.deploy.is_some() && e.inside.is_none() && !world.scripted(e.id)
        };
        let waiting: Vec<_> = army.iter().copied().chain(mine.iter().filter(siege).copied()).collect();
        self.give_the_word(world, &waiting, out);
        if self.teams {
            self.send_teams(world, mine, &army, home, out);
        } else if self.level == AiLevel::Easy {
            self.waves(world, mine, &army, home, out);
        } else {
            self.command_army(world, mine, &army, home, out);
        }
    }

    /// `Hard` puts men into its first turrets that take any (`base::posts`); returns those on their
    /// way in, whom the army leaves alone. Idle ones near the base go, the nearest first.
    fn man_turrets(
        &self,
        world: &World,
        mine: &[&Entity],
        army: &[&Entity],
        out: &mut Vec<CommandKind>,
    ) -> Vec<EntityId> {
        // With nothing coming in they are wanted for the last attack.
        if self.level != AiLevel::Hard || !base::earning(world, self.player, mine) {
            return Vec::new();
        }
        let posts = base::posts(world, mine);
        let post = |id: EntityId| posts.iter().any(|p| p.0.id == id);
        let bound = |e: &&&Entity| matches!(e.order, Order::Garrison { container } if post(container));
        let mut sent: Vec<EntityId> = army.iter().filter(bound).map(|e| e.id).collect();
        for &(turret, wanted) in &posts {
            let mut men: Vec<&&Entity> = army
                .iter()
                .filter(|e| e.order == Order::Idle && !sent.contains(&e.id) && near_base(world, mine, e.pos))
                .collect();
            men.sort_by_key(|e| (e.pos.distance(turret.pos), e.id));
            let mut units = Vec::new();
            for (k, &n) in wanted.iter().enumerate() {
                let fit = men.iter().filter(|e| base::hand(world.rules.def(e.def)) == Some(k));
                units.extend(fit.take(n).map(|e| e.id));
            }
            if !units.is_empty() {
                sent.extend(&units);
                out.push(CommandKind::Garrison { units, container: turret.id });
            }
        }
        sent
    }

    /// Whoever doesn't fire unasked (`World::waits`: artillery, the hidden) and stands about with an
    /// enemy in reach is told to, on the spot, as a player would. Without this the APA's Sunstorm
    /// never fired a shot, and it won 5 of 64 against the GLA (Normal).
    fn give_the_word(&self, world: &World, army: &[&Entity], out: &mut Vec<CommandKind>) {
        for e in army.iter().filter(|e| e.order == Order::Idle && world.waits(e)) {
            let d = world.rules.def(e.def);
            let set_up = d.deploy.map(|dep| world.unit_weapon(e, d.other.filter(|_| e.switched).unwrap_or(dep.weapon)));
            let Some(mut w) = set_up.or(world.weapon_of(e)).filter(|w| !w.suicidal) else { continue };
            let radius = d.radius;
            w.range += radius;
            w.air_range = w.air_range.map(|r| r + radius);
            if world.enemy_in_band(self.player, e.pos, w, crate::world::ACQUIRE).is_some() {
                out.push(CommandKind::AttackMove { units: vec![e.id], target: e.pos });
            }
        }
    }

    /// `Normal`'s artillery (a unit whose main gun fires shells), placed on purpose from its
    /// band, the main gun's minimum range to its range; returns the guns given an order this
    /// second, which the army leaves alone until the next. Against the nearest armed ground
    /// enemy it sees: inside the minimum range plus 5, a gun that fires on the move steps back
    /// (as far as the middle of its band) along a way clear of the enemies in its reach
    /// (`escape`), and a deployed one packs up to its direct-fire gun; nearer than the middle
    /// of its band, a packed gun steps back to 5 inside its range, behind its line; standing
    /// idle with the enemy in its band, a deployable gun sets up. Measured on its own, Normal
    /// against Easy on all 86 skirmish maps (Easy firing its powers): Normal lost 1,016 of
    /// 8,162 guns (1,425 of 8,429 without) and won 1,396 to 151, 1 undecided (1,392 to 151,
    /// 5). Also tried: re-aiming a ready gun at the enemy with the most units around it (lost
    /// 1,073 and left 7 matches undecided), and stepping a deployed gun back instead of
    /// packing it up (no change).
    fn place_guns(
        &self,
        world: &World,
        army: &[&Entity],
        home: Option<Vec2>,
        out: &mut Vec<CommandKind>,
    ) -> Vec<EntityId> {
        let (me, rules) = (self.player, world.rules);
        let mut sent = Vec::new();
        let Some(home) = home.filter(|_| self.level.judges()) else { return sent };
        let armed: Vec<&Entity> = world
            .entities()
            .filter(|e| {
                world.hostile(me, e.owner)
                    && e.inside.is_none()
                    && !rules.def(e.def).flies()
                    && strength(world, e) > 0
                    && world.sees(me, e)
            })
            .collect();
        for g in army {
            let d = rules.def(g.def);
            let Some(w) = d.weapon_for(d.deploy.is_some()) else { continue };
            if w.shell.is_none() && w.sends.is_none() {
                continue;
            }
            let gap = |e: &Entity| e.pos.distance(g.pos) - rules.def(e.def).radius;
            let Some(near) = armed.iter().map(|e| gap(e)).min() else { continue };
            let nearest = armed.iter().filter(|e| gap(e) == near).min_by_key(|e| e.id).unwrap();
            let moving = matches!(g.order, Order::Move { .. });
            let middle = (w.min_range + w.range) / Fx::from_int(2);
            let order = if near < w.min_range + Fx::from_int(5) {
                if d.deploy.is_some() {
                    (g.deploy == DeployState::Deployed)
                        .then(|| CommandKind::Deploy { units: vec![g.id], deployed: false })
                } else {
                    let threats: Vec<Vec2> = armed.iter().filter(|e| gap(e) <= w.range).map(|e| e.pos).collect();
                    (!moving).then(|| CommandKind::Move {
                        units: vec![g.id],
                        target: escape(world, g.pos, home, &threats, middle),
                    })
                }
            } else if near < middle && g.deploy == DeployState::Packed && !moving {
                let away = g.pos - nearest.pos;
                let hold = w.range - Fx::from_int(5);
                let target = world.map.clamp(g.pos + away.scale((hold - near) / away.length().max(Fx::ONE)));
                Some(CommandKind::Move { units: vec![g.id], target })
            } else if d.deploy.is_some() && g.deploy == DeployState::Packed && g.order == Order::Idle && near <= w.range
            {
                Some(CommandKind::Deploy { units: vec![g.id], deployed: true })
            } else {
                None
            };
            if let Some(order) = order {
                out.push(order);
                sent.push(g.id);
            }
        }
        sent
    }

    /// Repairs, but for a mission's Easy: a constructor with nothing else to do mends the nearest of
    /// our finished buildings below three quarters of its hit points that hasn't been hit for
    /// 10 s, and stays on it until it is whole.
    fn mend(&self, world: &World, mine: &[&Entity], idle: Option<EntityId>, out: &mut Vec<CommandKind>) {
        let Some(c) = idle.filter(|_| self.teams || self.level.judges()).and_then(|id| world.entity(id)) else {
            return;
        };
        if c.order != Order::Idle || c.inside.is_some() {
            return;
        }
        let hurt = mine
            .iter()
            .filter(|b| b.hp < world.max_hp(b) * 3 / 4 && world.repairs_at(c.id, b.id))
            .filter(|b| b.last_hit.is_none_or(|h| world.tick() >= h + 10 * THINK_INTERVAL))
            .min_by_key(|b| (b.pos.distance(c.pos), b.id));
        if let Some(b) = hurt {
            out.push(CommandKind::Repair { units: vec![c.id], target: b.id });
        }
    }

    /// Constructors in danger get away; returns the ones sent off. `Normal` moves one away as
    /// soon as an armed enemy it sees comes within `DANGER_RADIUS`, home along a way that
    /// keeps clear of every armed enemy it sees nearby (`escape`), and changes course when one
    /// of them comes within 20 of the way it is taking. `Easy` only pulls one that was hit in
    /// the last 2 s straight back home. Measured on their own, Normal against Easy on all 86
    /// skirmish maps: Normal lost 264 constructors (281 going straight home), Easy 3,550
    /// (4,665 left alone); Easy against Easy lost 2,348 (3,318), and Normal won 1,390 to 153
    /// (1,397 to 147).
    fn protect_constructors(
        &self,
        world: &World,
        mine: &[&Entity],
        home: Option<Vec2>,
        out: &mut Vec<CommandKind>,
    ) -> Vec<EntityId> {
        let (me, rules) = (self.player, world.rules);
        let mut sent = Vec::new();
        let Some(home) = home.or_else(|| mine.first().map(|e| e.pos)) else { return sent };
        let armed: Vec<&Entity> = world
            .entities()
            .filter(|e| world.hostile(me, e.owner) && strength(world, e) > 0 && world.sees(me, e))
            .collect();
        for c in mine.iter().filter(|e| rules.def(e.def).is_constructor() && e.inside.is_none()) {
            if c.pos.distance(home) <= Fx::from_int(20) {
                continue;
            }
            let target = if self.level == AiLevel::Easy {
                let hit = c.last_hit.is_some_and(|h| world.tick() < h + 2 * THINK_INTERVAL);
                (hit && !matches!(c.order, Order::Move { .. })).then_some(home)
            } else {
                let threats: Vec<Vec2> = armed
                    .iter()
                    .filter(|e| e.pos.distance(c.pos) <= DANGER_RADIUS * Fx::from_int(2))
                    .map(|e| e.pos)
                    .collect();
                let close = threats.iter().any(|t| t.distance(c.pos) <= DANGER_RADIUS);
                let blocked = match c.order {
                    Order::Move { target, .. } => {
                        threats.iter().any(|&t| clearance(c.pos, target, t) < Fx::from_int(20))
                    }
                    _ => true,
                };
                (close && blocked).then(|| escape(world, c.pos, home, &threats, DANGER_RADIUS))
            };
            if let Some(target) = target
                && !matches!(c.order, Order::Move { target: t, .. } if t == target)
            {
                out.push(CommandKind::Move { units: vec![c.id], target });
                sent.push(c.id);
            }
        }
        sent
    }

    /// `Easy` in a skirmish: whoever is at home goes out at the signal (`Teams::every`) and never turns
    /// back. Until then they defend the base and return to it.
    fn send_teams(
        &mut self,
        world: &World,
        mine: &[&Entity],
        army: &[&Entity],
        home: Option<Vec2>,
        out: &mut Vec<CommandKind>,
    ) {
        self.sent.retain(|&e| world.entity(e).is_some_and(|e| e.owner == Some(self.player)));
        let Some(home) = home else { return };
        let broke = world.tick() >= self.pace.first_attack && !base::earning(world, self.player, mine);
        let signal = self.signal(world) || broke;
        let idle = |e: &&&Entity| e.order == Order::Idle;
        let (gone, guards): (Vec<&Entity>, Vec<&Entity>) =
            army.iter().copied().partition(|e| signal || self.sent.contains(&e.id));
        let target = self.enemy_base(world, home);
        // Those in a fight finish it first; their next idle second sends them on.
        let on: Vec<EntityId> = gone.iter().filter(idle).map(|e| e.id).collect();
        self.sent.extend(gone.iter().map(|e| e.id).filter(|e| !self.sent.contains(e)).collect::<Vec<_>>());
        if let Some(target) = target.filter(|_| !on.is_empty()) {
            out.push(CommandKind::AttackMove { units: on, target });
        }
        if self.defend(world, mine, &guards, out) {
            return;
        }
        let strayed = |e: &&&Entity| idle(e) && !near_base(world, mine, e.pos);
        let strayed: Vec<EntityId> = guards.iter().filter(strayed).map(|e| e.id).collect();
        if !strayed.is_empty() {
            out.push(CommandKind::AttackMove { units: strayed, target: home });
        }
    }

    /// Whether its teams leave this second.
    fn signal(&self, world: &World) -> bool {
        let p = world.player(self.player);
        world.tick() >= self.pace.first_attack
            && world.rules.easy_teams(p.faction, p.general).is_some_and(|t| world.tick() % t.every < THINK_INTERVAL)
    }

    /// `Easy`: sends those of `army` who are at home at an armed intruder it sees; whether there was
    /// one for them. A passing harvester or dozer is no threat, and idle guards shoot it anyway if it
    /// comes within range.
    fn defend(&self, world: &World, mine: &[&Entity], army: &[&Entity], out: &mut Vec<CommandKind>) -> bool {
        let (me, rules) = (self.player, world.rules);
        let intruder = world.entities().find(|e| {
            world.hostile(me, e.owner)
                && rules.def(e.def).is_unit()
                && rules.def(e.def).weapon().is_some()
                && !rules.def(e.def).floats
                && world.sees(me, e)
                && near_base(world, mine, e.pos)
        });
        if let Some(intruder) = intruder {
            // Only units at home defend: a wave already under way keeps going, and a unit
            // already fighting keeps its target.
            let home: Vec<EntityId> = army
                .iter()
                .filter(|e| {
                    !matches!(e.order, Order::Attack { .. } | Order::AttackMove { engaged: Some(_), .. })
                        && near_base(world, mine, e.pos)
                })
                .map(|e| e.id)
                .collect();
            if !home.is_empty() {
                out.push(CommandKind::Attack { units: home, target: intruder.id });
                return true;
            }
        }
        false
    }

    /// `Easy` in a mission: defend with the units at home, attack in waves of five.
    fn waves(&self, world: &World, mine: &[&Entity], army: &[&Entity], home: Option<Vec2>, out: &mut Vec<CommandKind>) {
        let me = self.player;
        if self.defend(world, mine, army, out) {
            // Those units are busy this second; the wave check waits for the next.
            return;
        }
        let idle: Vec<EntityId> = army.iter().filter(|e| e.order == Order::Idle).map(|e| e.id).collect();
        if world.tick() >= self.pace.first_attack
            && (idle.len() >= WAVE || (!base::earning(world, me, mine) && !idle.is_empty()))
            && let Some(home) = home
            && let Some(target) = self.enemy_base(world, home)
        {
            out.push(CommandKind::AttackMove { units: idle, target });
        }
    }

    /// `Onslaught`: no economy, no base building. Every idle unit (a wave the sim has just
    /// placed, or what is left of one) attack-moves on the nearest enemy building it knows, else
    /// scouts for one, so every wave reaches the player. Without a start of its own (co-op, the
    /// waves coming from `World::onslaught_origin`) each wave splits evenly between the enemy
    /// players still in the game, in unit order, so no defender is left out.
    fn onslaught(&self, world: &World, out: &mut Vec<CommandKind>) {
        let (me, rules) = (self.player, world.rules);
        let idle: Vec<EntityId> = world
            .entities()
            .filter(|e| {
                e.owner == Some(me)
                    && e.order == Order::Idle
                    && rules.def(e.def).is_unit()
                    && rules.def(e.def).weapon().is_some()
                    && e.inside.is_none()
            })
            .map(|e| e.id)
            .collect();
        if idle.is_empty() {
            return;
        }
        let Some(home) = world.start(me) else {
            let origin = world.onslaught_origin();
            let targets: Vec<PlayerId> = (0..world.players().len() as u8)
                .map(PlayerId)
                .filter(|&p| world.hostile(me, Some(p)) && !world.player(p).defeated && world.start(p).is_some())
                .collect();
            for (k, &p) in targets.iter().enumerate() {
                let units: Vec<EntityId> = idle.iter().skip(k).step_by(targets.len()).copied().collect();
                if let (false, Some(target)) = (units.is_empty(), self.base_of(world, p, origin)) {
                    out.push(CommandKind::AttackMove { units, target });
                }
            }
            return;
        };
        if let Some(target) = self.enemy_base(world, home) {
            out.push(CommandKind::AttackMove { units: idle, target });
        }
    }

    /// Where a split wave sent at `player` heads: just outside the building of theirs this AI
    /// remembers nearest `from`, else outside their start's command center while it is out of
    /// sight, else wherever `enemy_base` scouts (their last buildings stand elsewhere).
    fn base_of(&self, world: &World, player: PlayerId, from: Vec2) -> Option<Vec2> {
        let vision = world.vision(self.player);
        let seen = vision
            .memory
            .iter()
            .filter(|(_, s)| s.owner == player)
            .min_by_key(|(id, s)| (s.pos.distance(from), **id))
            .map(|(_, s)| (s.pos, world.rules.def(s.def).radius));
        let cc = world.rules.def(world.rules.command_center(world.player(player).faction)).radius;
        match (seen, world.start(player)) {
            (Some((pos, radius)), _) => Some(stand_off(pos, radius, from)),
            (None, Some(start)) if !vision.is_visible(start) => Some(stand_off(start, cc, from)),
            _ => self.enemy_base(world, from),
        }
    }

    /// When its first wave may leave. `Hard` waits as long as `Normal` does, in a mission too: the
    /// few units it had sent ahead before were lost for nothing, to an enemy whose army comes later
    /// but whose turrets stand.
    fn first_attack(&self) -> u32 {
        if self.level == AiLevel::Hard {
            self.pace.first_attack.max(AiLevel::Normal.pace().first_attack)
        } else {
            self.pace.first_attack
        }
    }

    /// `Normal`: weigh the fight before every move. Strength is `strength` summed; the army
    /// attacks once it is half again as strong as the enemy army seen lately (and at least a
    /// wave), a unit whose own fight goes worse than one to two falls back with the units
    /// near it to regroup, and a base attacked by more than its guards can hold calls the
    /// field army home.
    fn command_army(
        &mut self,
        world: &World,
        mine: &[&Entity],
        army: &[&Entity],
        home: Option<Vec2>,
        out: &mut Vec<CommandKind>,
    ) {
        let (me, rules) = (self.player, world.rules);
        let Some(home) = home else { return };
        let vision = world.vision(me);
        let enemies: Vec<&Entity> =
            world.entities().filter(|e| world.hostile(me, e.owner) && e.hp > 0 && world.sees(me, e)).collect();
        let sum = |units: &mut dyn Iterator<Item = &&Entity>| units.map(|e| strength(world, e)).sum::<i64>();
        // Boats are no army to outweigh: none comes ashore.
        let seen_now = sum(&mut enemies.iter().filter(|e| !rules.def(e.def).floats));
        // Slow fade (a 64th per second): an army that walked out of sight still exists.
        self.enemy_seen = (self.enemy_seen - self.enemy_seen / 64).max(seen_now);
        let near_base = |p: Vec2| near_base(world, mine, p);
        let at_home = |e: &&Entity| near_base(e.pos);

        self.use_charges(world, mine, &enemies, out);

        // Defence: armed intruders near the base. Guards at home fight them; if the intruders
        // outweigh the guards, every wave comes home too.
        let near = enemies.iter().filter(|e| strength(world, e) > 0 && near_base(e.pos));
        let (boats, intruders): (Vec<&&Entity>, Vec<&&Entity>) = near.partition(|e| rules.def(e.def).floats);
        if let Some(first) = intruders.iter().min_by_key(|e| (e.pos.distance(home), e.id)) {
            let threat = sum(&mut intruders.iter().copied());
            let guards: Vec<&&Entity> = army.iter().filter(|e| at_home(e)).collect();
            let free: Vec<EntityId> = guards
                .iter()
                .filter(|e| !matches!(e.order, Order::Attack { .. } | Order::AttackMove { engaged: Some(_), .. }))
                .map(|e| e.id)
                .collect();
            if !free.is_empty() {
                out.push(CommandKind::AttackMove { units: free, target: first.pos });
            }
            if sum(&mut guards.iter().copied()) < threat {
                let away: Vec<EntityId> = army.iter().filter(|e| !at_home(e)).map(|e| e.id).collect();
                if !away.is_empty() {
                    out.push(CommandKind::AttackMove { units: away, target: first.pos });
                }
            }
            return;
        }

        // A boat comes no further than the bank: whoever can hit it from there goes, the rest carry on.
        if let Some(boat) = boats.iter().min_by_key(|e| (e.pos.distance(home), e.id)) {
            let bank = world.nav.free_point(boat.pos);
            let gap = bank.distance(boat.pos);
            let reaches = |e: &&&Entity| {
                let w = rules.def(e.def).weapon();
                w.is_some_and(|w| w.harms(rules.def(boat.def)) && w.range >= gap + Fx::from_int(3))
            };
            let units: Vec<EntityId> = army
                .iter()
                .filter(|e| e.order == Order::Idle && at_home(e) && e.pos.distance(bank) > Fx::from_int(8))
                .filter(reaches)
                .map(|e| e.id)
                .collect();
            if !units.is_empty() {
                out.push(CommandKind::AttackMove { units, target: bank });
            }
        }

        // Units in the field: each one in a fight judges the fight around itself, so two waves
        // in different places don't average out. A losing group falls back to regroup; units
        // already on their way home are left alone, so a retreat is issued once.
        let out_there: Vec<&&Entity> = army.iter().filter(|e| !at_home(e)).collect();
        let retreating = |e: &&Entity| matches!(e.order, Order::Move { target, .. } if target == home);
        let mut fleeing: Vec<EntityId> = Vec::new();
        for e in out_there.iter().filter(|e| !retreating(e)) {
            let near = |p: Vec2| p.distance(e.pos) <= BATTLE_RADIUS;
            let theirs = sum(&mut enemies.iter().filter(|x| near(x.pos)));
            if theirs == 0 {
                continue;
            }
            let ours = sum(&mut out_there.iter().copied().filter(|x| near(x.pos)));
            if ours * 2 < theirs {
                fleeing.push(e.id);
            }
        }
        if !fleeing.is_empty() {
            out.push(CommandKind::Move { units: fleeing, target: home });
            self.regroup_until = world.tick() + 20 * TICKS_PER_SECOND;
        }

        // Nothing comes in and nobody is left outside: whoever sits in a house or a turret comes out for a last
        // attack, or two such sides would sit there for good.
        let broke = !base::earning(world, me, mine);
        if broke && army.is_empty() {
            let holds = |d: &crate::defs::Def| d.role() == Some(BuildingRole::Civilian) || base::takes_men(d);
            let houses = mine.iter().filter(|e| holds(rules.def(e.def)));
            out.extend(houses.map(|e| CommandKind::Evacuate { container: e.id }));
            return;
        }

        // Garrisons: idle infantry at home take an empty civilian building near the base, one
        // building at a time, so the base's approaches have a strongpoint.
        if let Some(house) = world
            .entities()
            .filter(|e| {
                !broke
                    && e.owner.is_none()
                    && rules.def(e.def).role() == Some(BuildingRole::Civilian)
                    && near_base(e.pos)
                    && vision.is_visible(e.pos)
            })
            .min_by_key(|e| (e.pos.distance(home), e.id))
            && let Some(room) = world.garrison_room(me, house.id)
        {
            let squads: Vec<EntityId> = army
                .iter()
                .filter(|e| e.order == Order::Idle && at_home(e) && rules.def(e.def).can_garrison())
                .take(room as usize)
                .map(|e| e.id)
                .collect();
            if !squads.is_empty() {
                out.push(CommandKind::Garrison { units: squads, container: house.id });
            }
        }

        // New wave: every idle armed unit, at home or left in the field by an earlier wave,
        // once it outweighs the enemy army seen lately by half, the army isn't regrouping and
        // its pace lets it attack; or, with no income left, whatever is idle (`base::earning`).
        if world.tick() < self.regroup_until.max(self.first_attack()) {
            return;
        }
        let idle: Vec<&&Entity> = army.iter().filter(|e| e.order == Order::Idle).collect();
        let ready = sum(&mut idle.iter().copied());
        // An army that isn't growing (its side saves up, or can't pay) gains nothing by waiting.
        let growing =
            mine.iter().flat_map(|e| &e.queue).filter_map(|p| p.unit()).any(|u| rules.def(u).weapon().is_some());
        // Nor does one that has waited this long: two sides who each want an edge over the other
        // would sit at home for good once the money has run out.
        let waited = world.tick() - self.last_wave.max(self.first_attack()).min(world.tick());
        let restless = waited / PATIENCE;
        let size = if growing && restless < 2 { wave(world) } else { NORMAL_WAVE };
        // Four heavy tanks are as good as a dozen riflemen.
        let price = idle.iter().map(|e| rules.def(e.def)).map(|d| d.cost.credits / d.batch.max(1) as i64).sum::<i64>();
        let heads = idle.len().max((price / base::FIGHTER) as usize);
        // Word of an outage: whose army flies over the link waits for its end, whose enemy's does
        // makes do with less of an edge.
        let cut = world.outage().is_some() && true;
        let cost = |d: DefId| rules.def(d).cost.credits / rules.def(d).batch.max(1) as i64;
        let link = idle.iter().filter(|e| rules.def(e.def).linked && !world.wired(e)).map(|e| cost(e.def)).sum::<i64>();
        if cut && link * 4 >= price {
            return;
        }
        let theirs =
            |of: &dyn Fn(DefId) -> bool| self.known.iter().filter(|k| of(k.0)).map(|&(d, n)| n * cost(d)).sum::<i64>();
        let hung = cut && theirs(&|d| rules.def(d).linked) * 4 >= theirs(&|_| true).max(1);
        let strong = heads >= size && ready * 2 >= self.enemy_seen * if hung { 2 } else { 3 - restless.min(3) as i64 };
        if (strong || (broke && !idle.is_empty()))
            && let Some(target) = self.enemy_base(world, home)
        {
            self.last_wave = world.tick();
            out.push(CommandKind::AttackMove { units: idle.iter().map(|e| e.id).collect(), target });
        }
    }

    /// Units that carry a charge of their own let it off: one whose weapon it is (the Bomb Truck)
    /// beside an enemy building or two enemy units its blast would reach, any other once down to
    /// a quarter of its hit points with an enemy in reach.
    fn use_charges(&self, world: &World, mine: &[&Entity], enemies: &[&Entity], out: &mut Vec<CommandKind>) {
        use crate::defs::AbilityKind;
        let rules = world.rules;
        for u in mine.iter().filter(|e| e.inside.is_none() && !e.stunned()) {
            let d = rules.def(u.def);
            let charge = d.abilities.iter().enumerate().find_map(|(slot, a)| match a.kind {
                AbilityKind::Detonate { blast } => Some((slot, a.needs, blast.or(d.blast)?)),
                _ => None,
            });
            let Some((slot, needs, b)) = charge else { continue };
            if needs.is_some_and(|n| !world.player(self.player).upgrades.contains(&n)) {
                continue;
            }
            let near: Vec<&&Entity> = enemies
                .iter()
                .filter(|e| !rules.def(e.def).flies())
                .filter(|e| e.pos.distance(u.pos) - rules.def(e.def).radius <= b.radius)
                .collect();
            let worth = if d.weapon().is_some_and(|w| w.suicidal) {
                near.iter().any(|e| rules.def(e.def).is_building()) || near.len() >= 2
            } else {
                !near.is_empty() && u.hp * 4 <= world.max_hp(u)
            };
            if worth {
                out.push(crate::ability::in_place(vec![u.id], slot as u8));
            }
        }
    }

    /// Where an attack wave heads: just outside the nearest enemy building this AI remembers,
    /// on the side facing home (not its centre, a blocked cell no route can end on). With none
    /// remembered, it scouts the nearest place it can't see: start positions, oil wells and
    /// supply piles first (the map is public; enemies build there), then any cell it has
    /// never explored whose centre can be walked to, so a hidden last building is always found.
    /// Unexplored cells are searched outward from the other players' starts, where their last
    /// buildings most likely stand, rather than outward from home. (A cell in a lake may stay
    /// unexplored for good: no unit gets close enough to see it, and scouting it would send
    /// every wave there forever.) With all of it explored, it looks where it can't see now, somewhere
    /// else each time. Units engage whatever they meet once they are close anyway.
    fn enemy_base(&self, world: &World, home: Vec2) -> Option<Vec2> {
        let vision = world.vision(self.player);
        let seen = vision
            .memory
            .iter()
            .min_by_key(|(id, s)| (s.pos.distance(home), **id))
            .map(|(_, s)| (s.pos, world.rules.def(s.def).radius));
        let scout = || {
            let resources = world
                .entities()
                .filter(|e| matches!(world.rules.def(e.def).class, Class::OilWell | Class::SupplyPile))
                .map(|e| e.pos);
            let nearest = |points: &mut dyn Iterator<Item = Vec2>| points.min_by_key(|&p| (p.distance(home), p.x, p.y));
            let likely: Vec<Vec2> = world.map.spawns.iter().copied().chain(resources).collect();
            let theirs = other_starts(world, self.player, home);
            let near_theirs = |p: Vec2| theirs.iter().map(|&s| s.distance(p)).min().unwrap_or(Fx::ZERO);
            // The starts come before the supply piles, which lie all round home: a whole army went
            // from one to the next for minutes.
            nearest(&mut theirs.iter().copied().filter(|&p| !vision.is_explored(p)))
                .or_else(|| nearest(&mut likely.iter().copied().filter(|&p| !vision.is_explored(p))))
                .or_else(|| {
                    vision
                        .unexplored_centres()
                        .filter(|&p| world.map.walkable(p))
                        .min_by_key(|&p| (near_theirs(p), p.distance(home), p.x, p.y))
                })
                // All of it seen once, and still someone hides (a last few workers, say): here
                // today and there tomorrow, as an army sent to one spot would wait there.
                .or_else(|| {
                    let cells = vision.unseen_centres().filter(|&p| world.map.walkable(p));
                    let unseen: Vec<Vec2> =
                        likely.iter().copied().filter(|&p| !vision.is_visible(p)).chain(cells).collect();
                    let turn = (world.tick() / (20 * TICKS_PER_SECOND)) as u64 + self.player.0 as u64;
                    let k = turn.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 33;
                    (!unseen.is_empty()).then(|| unseen[k as usize % unseen.len()])
                })
                .map(|p| (p, Fx::from_int(5)))
        };
        let (pos, radius) = seen.or_else(scout)?;
        Some(stand_off(pos, radius, home))
    }
}

/// Just outside a building of `radius` at `pos`, on the side facing `from`: not its centre, a
/// blocked cell no route can end on.
fn stand_off(pos: Vec2, radius: Fx, from: Vec2) -> Vec2 {
    let delta = from - pos;
    let dist = delta.length();
    if dist == Fx::ZERO {
        return pos;
    }
    let gap = radius + Fx::from_int(8);
    pos + delta.scale(gap.min(dist) / dist)
}

/// How close the straight way from `from` to `to` comes to `threat`.
fn clearance(from: Vec2, to: Vec2, threat: Vec2) -> Fx {
    let (way, rel) = (to - from, threat - from);
    let len_sq = way.length_sq();
    if len_sq == Fx::ZERO {
        return rel.length();
    }
    let s = ((way.x * rel.x + way.y * rel.y) / len_sq).max(Fx::ZERO).min(Fx::ONE);
    threat.distance(from + way.scale(s))
}

/// Where a unit at `from` gets away from `threats` (enemy positions) to: of `toward` itself and
/// 16 walkable points `step` away around it, the one whose straight way there keeps farthest
/// from every threat, ties going to the point nearest `toward`. Every way starts beside the
/// nearest threat, so the best keep that distance: they lead straight away from all of them,
/// and home when home lies that way, else to the side.
fn escape(world: &World, from: Vec2, toward: Vec2, threats: &[Vec2], step: Fx) -> Vec2 {
    let safety = |to: Vec2| threats.iter().map(|&t| clearance(from, to, t)).min().unwrap_or(Fx::ZERO);
    let around = (0..16).map(|k| {
        let (dx, dy) = ring_offset(2, k);
        let dir = Vec2::from_int(dx, dy);
        from + dir.scale(step / dir.length())
    });
    let open = |p: Vec2| {
        world.map.walkable(p) && {
            let (cx, cy) = world.nav.cell(p);
            !world.nav.blocked(cx, cy)
        }
    };
    std::iter::once(toward)
        .chain(around.filter(|&p| open(p)))
        .max_by_key(|&p| (safety(p), std::cmp::Reverse(p.distance(toward)), p.x, p.y))
        .unwrap_or(toward)
}

/// Whether `p` is within `DEFEND_RADIUS` of the edge of one of the base's buildings (a held
/// civilian building or a bunker is no base to defend or fall back to).
fn near_base(world: &World, mine: &[&Entity], p: Vec2) -> bool {
    mine.iter().any(|b| {
        let d = world.rules.def(b.def);
        d.is_base() && b.pos.distance(p) <= DEFEND_RADIUS + d.radius
    })
}

/// Every start but `me`'s own (the one nearest `home`; none for a startless onslaught, whose
/// home is where its waves appear) and its allies'.
fn other_starts(world: &World, me: PlayerId, home: Vec2) -> Vec<Vec2> {
    let own =
        world.start(me).and_then(|_| world.map.spawns.iter().copied().min_by_key(|&s| (s.distance(home), s.x, s.y)));
    let ally = |i: usize| i < world.players().len() && i != me.0 as usize && world.allied(me, PlayerId(i as u8));
    (world.map.spawns.iter().copied().enumerate())
        .filter(|&(i, s)| Some(s) != own && !ally(i))
        .map(|(_, s)| s)
        .collect()
}

/// Room a new unit needs where it leaves its building: a tank's footprint (3.5) and a margin.
const EXIT_ROOM: Fx = Fx::from_int(6);

/// Where units trained at a `d` at `pos` that faces `facing` appear, as `World` places them.
fn exit_of(world: &World, pos: Vec2, facing: Angle, d: &crate::defs::Def) -> Vec2 {
    pos + world.exit_way(pos, facing).scale(crate::world::front_edge(d) + EXIT_ROOM)
}

/// A building of `def` at `pos` would wall in a unit's way out: its own exit lies against
/// another building, or it stands on the exit of any building that trains units. Without
/// this, a war factory placed just behind the command center put every tank it trained into
/// the gap between them, where no route leads out (Easy EU against EU on Crater Ridge: the
/// whole vehicle army stood at home from the first wave on, and neither side ever won).
fn blocks_exit(world: &World, def: crate::defs::DefId, pos: Vec2) -> bool {
    let rules = world.rules;
    let d = rules.def(def);
    let trains = |d: &crate::defs::Def| d.produces.iter().any(|&u| rules.def(u).is_unit());
    let statics = || world.entities().filter(|e| !rules.def(e.def).is_unit());
    // The AI turns none of its own.
    let exit = exit_of(world, pos, Angle(0), d);
    (trains(d) && statics().any(|e| e.pos.distance(exit) < rules.def(e.def).radius + EXIT_ROOM))
        || statics().any(|e| {
            let od = rules.def(e.def);
            od.is_building() && trains(od) && exit_of(world, e.pos, e.hull, od).distance(pos) < d.radius + EXIT_ROOM
        })
}

/// The way the AI leaves between two buildings: as wide as its bulldozers and all but the biggest
/// tanks, which otherwise get stuck in its own base.
const LANE: Fx = Fx::from_int(7);

/// A building of `def` at `pos` would leave less than a `LANE` to another. A gun goes where it
/// covers best: moved out for a lane, two bases' guns held each other off for good.
fn narrows(world: &World, def: crate::defs::DefId, pos: Vec2) -> bool {
    if world.rules.def(def).weapon().is_some() {
        return false;
    }
    let half = crate::world::footprint(world.rules.def(def));
    // Nor may it stand on a road the collectors drive.
    let clear = half.map(|h| h + Fx::from_int(3));
    if world.roads.values().any(|r| r.crosses(pos, clear)) {
        return true;
    }
    world.entities().filter(|e| !world.rules.def(e.def).is_unit()).any(|e| {
        let other = crate::nav::span(world.walls(e), e.hull);
        let gap = |apart: Fx, k: usize| apart.abs() - half[k] - other[k];
        gap(e.pos.x - pos.x, 0) < LANE && gap(e.pos.y - pos.y, 1) < LANE
    })
}

/// Spiral search outward from `around` for the first valid foundation spot.
pub(crate) fn find_spot(world: &World, def: crate::defs::DefId, around: Vec2) -> Option<Vec2> {
    let step = world.rules.def(def).radius * Fx::from_int(2) + Fx::from_int(4);
    for ring in 1..12i64 {
        for k in 0..8 * ring {
            let pos = spiral_cell(world, around, step, ring, k);
            if world.check_placement(def, pos, Angle(0)).is_ok()
                && !world.on_railway(def, pos)
                && !blocks_exit(world, def, pos)
                && !narrows(world, def, pos)
            {
                return Some(pos);
            }
        }
    }
    None
}

/// The valid foundation spot nearest `toward` among the spiral's first rings around
/// `around`; ties go to the earlier ring cell.
pub(crate) fn find_spot_toward(world: &World, def: crate::defs::DefId, around: Vec2, toward: Vec2) -> Option<Vec2> {
    let step = world.rules.def(def).radius * Fx::from_int(2) + Fx::from_int(4);
    let mut best: Option<(Fx, Vec2)> = None;
    for ring in 1..4i64 {
        for k in 0..8 * ring {
            let pos = spiral_cell(world, around, step, ring, k);
            if world.check_placement(def, pos, Angle(0)).is_ok()
                && !world.on_railway(def, pos)
                && !blocks_exit(world, def, pos)
                && !narrows(world, def, pos)
                && best.is_none_or(|(d, _)| pos.distance(toward) < d)
            {
                best = Some((pos.distance(toward), pos));
            }
        }
    }
    best.map(|(_, p)| p).or_else(|| find_spot(world, def, around))
}

/// The `k`-th spiral cell around `around`, `step` apart, with both axes flipped to point at the
/// map centre. Starts that mirror each other through the centre (as on every 2-player map)
/// then scan mirrored cells in the same order and build mirrored bases.
fn spiral_cell(world: &World, around: Vec2, step: Fx, ring: i64, k: i64) -> Vec2 {
    let toward = |v: Fx, size: Fx| if v * Fx::from_int(2) > size { -1 } else { 1 };
    let (fx, fy) = (toward(around.x, world.map.width), toward(around.y, world.map.height));
    let (dx, dy) = ring_offset(ring, k);
    around + Vec2::new(step * Fx::from_int(dx * fx), step * Fx::from_int(dy * fy))
}

/// The `k`-th cell (0-based, `0..8*ring`) on the square ring at Chebyshev distance `ring`.
fn ring_offset(ring: i64, k: i64) -> (i64, i64) {
    let side = 2 * ring;
    let (edge, t) = (k / side, k % side);
    match edge {
        0 => (-ring + t, -ring),
        1 => (ring, -ring + t),
        2 => (ring - t, ring),
        _ => (-ring, ring - t),
    }
}

#[cfg(test)]
mod tests {
    use super::ring_offset;

    #[test]
    fn ring_covers_each_cell_once() {
        for ring in 1..5 {
            let mut cells: Vec<_> = (0..8 * ring).map(|k| ring_offset(ring, k)).collect();
            assert!(cells.iter().all(|&(x, y)| x.abs().max(y.abs()) == ring));
            cells.sort();
            cells.dedup();
            assert_eq!(cells.len() as i64, 8 * ring);
        }
    }
}
