//! What Zero Hour's units are fitted out with and told to do besides fighting: refits and
//! drones, disguises, storming troops, cars with bombs in them, battle plans, scans from the
//! sky, and the hose that washes poison away. How an ability gets that far is in `ability.rs`.

use crate::command::Aim;
use crate::defs::{
    Ability, AbilityKind, Act, Blast, Cargo, DamageKind, Def, DefId, PLAN_CHANGE_TICKS, PLAN_TICKS, Plan, StatusEffect,
    StatusKind, Targets, Weapon,
};
use crate::entity::{DeployState, Entity, EntityId, Order, PlayerId, Route};
use crate::fixed::{Fx, Vec2};
use crate::powers::PendingDrop;
use crate::world::{Event, PendingBlast, SLACK, ShellSource, TICKS_PER_SECOND, World, around};

/// The slot of a plane that brings supplies (`Def::supplied_by`), and of its crates.
pub const SUPPLIES: u8 = u8::MAX;
/// Ours: how long the crates take to come down.
const CRATE_TICKS: u32 = 3 * TICKS_PER_SECOND;
/// src: Zero Hour's `RevealDistanceFromTarget` (100 of its units).
const UNMASK: Fx = Fx::from_int(25);
/// src: `RequestAssistRange` of the Patriot's missile (200 of its units).
const ASSIST: Fx = Fx::from_int(50);
/// How long a gun counts as at work after a shot, for its neighbours.
const AT_WORK: u32 = TICKS_PER_SECOND;
/// How far from its vehicle a drone keeps (Zero Hour: anywhere within 35 of its units).
const DRONE_KEEPS: Fx = Fx::from_int(6);
/// A bomb in a car goes off this near to what it is sent at, from its centre.
const CAR_REACH: Fx = Fx::from_ratio(9, 2);

/// A spot `owner` has a look at from above. Part of the state hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ping {
    pub owner: PlayerId,
    pub at: Vec2,
    pub radius: Fx,
    pub until: u32,
}

/// Which battle plans a player's labs have in force (`Plan`, in its order).
pub type Plans = [bool; 3];

impl Weapon {
    /// What a car with `blast` in it is armed with.
    pub(crate) fn car_bomb(blast: Blast) -> Weapon {
        Weapon {
            damage: blast.damage,
            range: CAR_REACH,
            cooldown_ticks: TICKS_PER_SECOND,
            shell: None,
            speed: None,
            targets: Targets::Ground,
            air_range: None,
            suicidal: true,
            splash: Fx::ZERO,
            kind: DamageKind::Explosion,
            outer: None,
            clip: None,
            spin: None,
            min_range: Fx::ZERO,
            missile: false,
            mark: None,
            jolt: 0,
            residue: None,
            scatter: Fx::ZERO,
            scatter_infantry: Fx::ZERO,
            aim_ticks: 0,
            spares: blast.spares,
            air_damage: None,
            clears: None,
            jolt_radius: Fx::ZERO,
            thrust: None,
            neutron: Fx::ZERO,
            sends: None,
            rams: false,
        }
    }
}

/// Whether battle plans are for `d`: whatever fights on the ground (Zero Hour leaves dozers,
/// aircraft and drones out).
pub fn drilled(d: &Def) -> bool {
    d.is_unit() && !d.flies() && !d.is_constructor()
}

impl World {
    /// Percent of its hit points below which a drone mends its vehicle.
    pub const DRONE_MENDS: i64 = 60;

    /// Spots being looked at from above.
    pub fn pings(&self) -> &[Ping] {
        &self.pings
    }

    /// The first weapon `e` has as it is: its other one once switched over, or the bomb in it.
    pub(crate) fn first_weapon(&self, e: &Entity) -> Option<Weapon> {
        if let Some(blast) = e.rigged {
            return Some(Weapon::car_bomb(blast));
        }
        let d = self.rules.def(e.def);
        let set_up = e.deploy == DeployState::Deployed;
        let other = d.other.filter(|_| e.switched && (set_up || d.deploy.is_none()));
        other.or_else(|| self.rearmed(e).filter(|_| !set_up)).or(d.weapon_for(set_up))
    }

    /// How far `e` is with what it is busy with, as ticks left of how many: an act that takes
    /// time, being fitted out, or a plan taking hold.
    pub fn progress(&self, e: &Entity) -> Option<(u32, u32)> {
        let kinds = || self.rules.def(e.def).abilities.iter().map(|a| a.kind);
        let (until, whole) = if let Some((what, until)) = e.fitting {
            let of = |k| match k {
                AbilityKind::Refit { into: d, ticks, .. } | AbilityKind::Drone { drone: d, ticks, .. } if d == what => {
                    Some(ticks)
                }
                AbilityKind::Fit { ticks, .. } if what == e.def => Some(ticks),
                _ => None,
            };
            (until, kinds().find_map(of)?)
        } else if let Some((_, until)) = e.plan.filter(|p| p.1 > self.tick) {
            (until, crate::defs::PLAN_TICKS)
        } else {
            let Order::Cast { slot, .. } = e.order else { return None };
            let whole = match kinds().nth(slot as usize)? {
                AbilityKind::Act { ticks, .. } | AbilityKind::Clear { ticks, .. } => ticks,
                _ => return None,
            };
            (e.busy_until, whole)
        };
        (until > self.tick && whole > 0).then(|| ((until - self.tick).min(whole), whole))
    }

    /// Whether unit `id` has something to attack with.
    pub fn armed(&self, id: EntityId) -> bool {
        self.entity(id).is_some_and(|e| e.rigged.is_some() || self.rules.def(e.def).weapon().is_some())
    }

    /// The drone that follows `leader`.
    pub fn drone_of(&self, leader: EntityId) -> Option<EntityId> {
        self.entities.iter().find(|e| e.order == Order::Escort { leader } && e.hp > 0).map(|e| e.id)
    }

    /// Whether `e` is at work on mines, which know better than to go off under it.
    pub(crate) fn clearing(&self, e: &Entity) -> bool {
        let Order::Cast { slot, aim: Aim::Point(_) } = e.order else { return false };
        let a = self.rules.def(e.def).abilities.get(slot as usize);
        a.is_some_and(|a| matches!(a.kind, AbilityKind::Clear { .. }))
    }

    /// Whether `e` could use `kind` as things are with it, its price apart.
    pub fn fit_for(&self, e: &Entity, kind: AbilityKind) -> bool {
        match kind {
            AbilityKind::Refit { .. } => e.fitting.is_none(),
            AbilityKind::Fit { .. } => e.fitting.is_none() && !e.fitted,
            AbilityKind::Drone { .. } => e.fitting.is_none() && self.drone_of(e.id).is_none(),
            AbilityKind::Plan(plan) => e.plan.is_none_or(|p| p.0 != plan),
            _ => true,
        }
    }

    /// `use_ability`, for what this file is about.
    pub(crate) fn use_outfit(&mut self, id: EntityId, a: Ability, aim: Aim, player: PlayerId) {
        let tick = self.tick;
        let price = a.kind.price();
        self.players[player.0 as usize].credits -= price;
        self.stats[player.0 as usize].spent += price;
        let e = self.entities.get_mut(id).unwrap();
        match (a.kind, aim) {
            (AbilityKind::Switch, _) => {
                e.switched = !e.switched;
                // The magazine is changed.
                e.cooldown = e.cooldown.max(TICKS_PER_SECOND);
                e.clip_spent = 0;
            }
            (AbilityKind::Refit { into: what, ticks, .. } | AbilityKind::Drone { drone: what, ticks, .. }, _) => {
                e.fitting = Some((what, tick + ticks));
            }
            // It stays what it is.
            (AbilityKind::Fit { ticks, .. }, _) => e.fitting = Some((e.def, tick + ticks)),
            (AbilityKind::Scan { radius, ticks }, Aim::Point(at)) => {
                self.pings.push(Ping { owner: player, at, radius, until: tick + ticks });
            }
            (AbilityKind::Spy { ticks }, _) => self.players[player.0 as usize].spy_until = tick + ticks,
            (AbilityKind::Plan(plan), _) => self.set_plan(id, player, plan),
            (AbilityKind::Lay { count, spread, trip, blast, .. }, Aim::Point(at)) => {
                let source = ShellSource::Blast { def: e.def };
                self.strew(player, source, at, count, spread, trip, blast);
            }
            (AbilityKind::Salvo { count, every_ticks, spread, speed, blast, .. }, Aim::Point(at)) => {
                let (from, def) = (e.pos, e.def);
                for k in 0..count {
                    let spot = self.scatter(at, spread);
                    let fired = tick + 1 + k * every_ticks;
                    let flight = (from.distance(spot) / speed).floor_int().max(1) as u32;
                    self.blasts.push(PendingBlast {
                        shooter: id,
                        owner: player,
                        source: ShellSource::Blast { def },
                        at: spot,
                        lands: fired + flight,
                        blast,
                        on: None,
                        launch: Some((fired, from)),
                    });
                }
            }
            _ => {}
        }
    }

    /// Fittings that are ready: the unit is what it was refitted as, or its drone takes off.
    pub(crate) fn finish_fittings(&mut self) {
        let tick = self.tick;
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let Some((what, _)) = e.fitting.filter(|f| f.1 <= tick && e.hp > 0) else { continue };
            let Some(player) = e.owner else { continue };
            let (at, max) = (e.pos, self.max_hp(e));
            let fits = self.rules.def(e.def).abilities.iter().find_map(|a| match a.kind {
                AbilityKind::Fit { what, .. } => Some(what),
                _ => None,
            });
            if let Some(fitting) = fits.filter(|_| what == e.def) {
                self.entities.get_mut(id).unwrap().fitting = None;
                self.fit(id, player, fitting);
                self.events.push(Event::Fitted { player, unit: id, what, at });
                continue;
            }
            self.entities.get_mut(id).unwrap().fitting = None;
            if self.rules.def(what).is_support_jet() {
                let drone = self.spawn_owned(what, player, at);
                self.entities.get_mut(drone).unwrap().order = Order::Escort { leader: id };
            } else {
                let what = self.rules.own(self.player(player).general, what);
                let e = self.entities.get_mut(id).unwrap();
                e.def = what;
                e.ability_at = [0; crate::defs::MAX_ABILITIES];
                self.raise_hp(id, max);
            }
            self.events.push(Event::Fitted { player, unit: id, what, at });
        }
    }

    /// A drone's tick: beside its vehicle, a little ahead of it when that attacks something. It
    /// shoots at what is in reach, mends the vehicle, and goes with it.
    pub(crate) fn escort(&mut self, id: EntityId, leader: EntityId) {
        let tick = self.tick;
        let e = self.entities.get(id).unwrap();
        let (d, pos, owner) = (self.rules.def(e.def), e.pos, e.owner.unwrap());
        let Some(l) = self.entities.get(leader).filter(|l| l.hp > 0 && l.owner == Some(owner)) else {
            self.entities.get_mut(id).unwrap().hp = 0;
            return;
        };
        let front = l.order.target().and_then(|t| self.entities.get(t));
        let centre = front.map_or(l.pos, |t| l.pos.step_toward(t.pos, DRONE_KEEPS));
        let round = (tick / (3 * TICKS_PER_SECOND)).wrapping_add(id.index);
        let post = self.map.clamp(centre + around(round % 6, DRONE_KEEPS));
        let hurt = (l.hp as i64) * 100 < self.max_hp(l) as i64 * Self::DRONE_MENDS;
        if d.mends > 0 && hurt && tick.is_multiple_of(TICKS_PER_SECOND) {
            self.entities.get_mut(leader).unwrap().hp += d.mends;
        }
        let e = self.entities.get_mut(id).unwrap();
        e.pos = pos.step_toward(post, d.speed());
        e.cooldown = e.cooldown.saturating_sub(1);
        if let Some(w) = d.weapon()
            && let Some(t) = self.enemy_in_band(owner, pos, w, Fx::ZERO)
        {
            self.engage(id, t, w, Fx::ZERO);
        }
    }

    /// A storming carrier's tick (`Act::Storm`) within reach of `target`: whoever inside is whole
    /// gets out and goes at it.
    pub(crate) fn storm(&mut self, id: EntityId, target: EntityId) {
        let c = self.entities.get(id).unwrap();
        let (at, r) = (c.pos, self.rules.def(c.def).radius);
        for (k, u) in self.occupants(id).into_iter().enumerate() {
            let rider = self.entities.get(u).unwrap();
            let ur = self.rules.def(rider.def).radius;
            if rider.hp < self.max_hp(rider) || !self.armed(u) {
                continue;
            }
            let spot = self.nav.free_point(self.map.clamp(at + around(k as u32, r + ur + SLACK)));
            let e = self.entities.get_mut(u).unwrap();
            (e.inside, e.pos, e.route) = (None, spot, Route::default());
            (e.order, e.carrier) = (Order::Attack { target }, Some(id));
        }
    }

    /// Whether unit `id` came out of a carrier to storm something and goes back to it now: its
    /// work is done, or it has lost half its hit points.
    ///
    /// src: Zero Hour's `MembersGetHealedAtLifeRatio` (0.5).
    pub(crate) fn heads_back(&mut self, id: EntityId) {
        let e = self.entities.get(id).unwrap();
        let Some(carrier) = e.carrier else { return };
        let there = self.entity(carrier).is_some_and(|c| c.hp > 0 && c.owner == e.owner);
        let order = match e.order {
            _ if !there => None,
            Order::Idle => Some(Order::Garrison { container: carrier }),
            Order::Attack { .. } if e.hp as i64 * 2 < self.max_hp(e) as i64 => {
                Some(Order::Garrison { container: carrier })
            }
            _ => return,
        };
        let e = self.entities.get_mut(id).unwrap();
        e.carrier = None;
        e.order = order.unwrap_or(e.order);
    }

    /// One in disguise about to strike shows itself.
    pub(crate) fn unmask(&mut self, id: EntityId) {
        let e = self.entities.get(id).unwrap();
        let Some(target) = e.order.target() else { return };
        let near = self.entity(target).is_some_and(|t| t.pos.distance(e.pos) - self.rules.def(t.def).radius <= UNMASK);
        if e.disguise.is_some() && near {
            self.entities.get_mut(id).unwrap().disguise = None;
        }
    }

    /// `act` was done to `target`, for those this file is about.
    pub(crate) fn outfit_done(&mut self, unit: EntityId, player: PlayerId, target: EntityId, act: Act) {
        let def = self.entities.get(target).unwrap().def;
        match act {
            // The blow lands with the next tick's shots.
            Act::Knife { damage } => {
                let damage = crate::defs::resisted(
                    damage,
                    DamageKind::Melee,
                    self.resists_of(self.entities.get(target).unwrap()),
                );
                self.shots.push((unit, player, target, damage, false));
            }
            Act::Disguise => {
                let e = self.entities.get_mut(unit).unwrap();
                e.disguise = Some(def);
                // It lets go of whatever it was firing at from where it stands.
                if matches!(e.order, Order::AttackMove { dest, .. } if dest == e.pos) {
                    e.order = Order::Idle;
                }
            }
            Act::Rig { blast } => self.entities.get_mut(target).unwrap().rigged = Some(blast),
            _ => {}
        }
    }

    /// Plan `plan` is on its way at lab `id`; one it had is put away first, and the army has to
    /// be told.
    fn set_plan(&mut self, id: EntityId, player: PlayerId, plan: Plan) {
        let tick = self.tick;
        let e = self.entities.get(id).unwrap();
        let had = e.plan;
        let whole = self.max_hp(e);
        self.entities.get_mut(id).unwrap().plan = Some((plan, tick + PLAN_TICKS * if had.is_some() { 2 } else { 1 }));
        self.raise_hp(id, whole);
        if had.is_none() {
            return;
        }
        let rules = self.rules;
        for e in self.entities.iter_mut().filter(|e| e.owner == Some(player) && drilled(rules.def(e.def))) {
            e.add_status(StatusEffect { kind: StatusKind::Stun, percent: 0, ticks: PLAN_CHANGE_TICKS }, tick);
        }
    }

    /// The plan `e` has in force.
    pub fn plan_at(&self, e: &Entity) -> Option<Plan> {
        e.plan.filter(|p| p.1 <= self.tick && e.hp > 0).map(|p| p.0)
    }

    /// `player`'s battle plans in force, as the last tick left them.
    pub fn plans(&self, player: PlayerId) -> Plans {
        self.plans.get(player.0 as usize).copied().unwrap_or_default()
    }

    /// Finds every player's plans. One that takes hold now doubles its lab's hit points.
    pub(crate) fn update_plans(&mut self) {
        let mut plans = vec![Plans::default(); self.players.len()];
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let (Some((plan, from)), Some(owner)) = (e.plan, e.owner) else { continue };
            if from > self.tick || e.hp <= 0 {
                continue;
            }
            plans[owner.0 as usize][plan as usize] = true;
            if from == self.tick && plan == Plan::Hold {
                let e = self.entities.get_mut(id).unwrap();
                e.hp = e.hp.saturating_mul(2);
            }
        }
        self.plans = plans;
    }

    /// What goes on by itself: plants switched over wear out, hoses wash poison away, a crew's
    /// dead are replaced, looks from above end.
    pub(crate) fn update_outfits(&mut self) {
        let tick = self.tick;
        self.pings.retain(|p| p.until > tick);
        self.sweep_bugs();
        let second = tick.is_multiple_of(TICKS_PER_SECOND);
        for id in self.entities.ids() {
            let e = self.entities.get(id).unwrap();
            let d = self.rules.def(e.def);
            if e.hp <= 0 || !e.is_complete() || e.inside.is_some() {
                continue;
            }
            if let (Some((_, wear)), true, true) = (d.overcharge, e.switched, second) {
                let lost = (self.max_hp(e) as i64 * wear as i64 / 100) as i32;
                if e.hp > lost {
                    self.entities.get_mut(id).unwrap().hp -= lost;
                } else {
                    self.go_off(id);
                }
                continue;
            }
            let (pos, washes) = (e.pos, d.cleans > Fx::ZERO && e.vel == Vec2::ZERO && !e.stunned());
            if e.crew_lost > 0 && tick >= e.crew_back {
                self.entities.get_mut(id).unwrap().crew_lost = 0;
            }
            if washes {
                let end = tick + TICKS_PER_SECOND;
                let foul = |k: DamageKind| matches!(k, DamageKind::Poison | DamageKind::Radiation);
                for c in self.clouds.iter_mut().filter(|c| c.from <= tick && c.until > end && foul(c.kind)) {
                    if c.at.distance(pos) - c.radius <= d.cleans {
                        c.until = end;
                        self.events.push(Event::Washed { unit: id, at: c.at });
                    }
                }
            }
        }
    }

    /// What players see by satellites, plans and other people's eyes.
    pub(crate) fn extra_sight(&self) -> crate::fog::Extra {
        let tick = self.tick;
        let mut x = crate::fog::Extra {
            spots: self.pings.iter().map(|p| (p.owner, p.at, p.radius)).chain(self.bugged()).collect(),
            taps: self.players.iter().map(|p| (false, p.spy_until > tick)).collect(),
            ..Default::default()
        };
        for e in self.entities.iter().filter(|e| e.hp > 0 && e.is_complete()) {
            let (d, Some(owner)) = (self.rules.def(e.def), e.owner) else { continue };
            if e.sent.is_some() {
                x.sights.insert(e.id, (Fx::ZERO, Fx::ZERO));
                continue;
            }
            let who = &mut x.taps[owner.0 as usize];
            if let Some(t) = d.taps.filter(|_| e.powered && !e.stunned()) {
                let has = |u| self.player(owner).upgrades.contains(&u);
                who.0 |= has(t.first);
                who.1 |= has(t.second) && tick % t.every < t.ticks;
            }
            let sight = || crate::fog::sight(self.rules, e.def, true, crate::world::ACQUIRE);
            if self.plan_at(e) == Some(Plan::Search) {
                let far = sight() * Fx::from_int(2);
                x.sights.insert(e.id, (far, far));
            } else if self.plans(owner)[Plan::Search as usize] && drilled(d) {
                x.sights.insert(e.id, (sight() * Fx::from_ratio(crate::defs::PLAN_RANGE as i64, 100), d.detection));
            }
        }
        x
    }

    /// How many of `e`'s crew stand, and of how many.
    pub fn crew(&self, e: &Entity) -> Option<(i32, i32)> {
        let c = self.rules.def(e.def).crew?;
        Some(((c.men * c.hp - e.crew_lost + c.hp - 1).max(0) / c.hp, c.men))
    }

    /// `(building, damage to its men)` this tick.
    pub(crate) fn hurt_crews(&mut self) {
        let tick = self.tick;
        for (id, damage) in core::mem::take(&mut self.crew_hits) {
            let Some(before) = self.entity(id).and_then(|e| self.crew(e)) else { continue };
            let c = self.rules.def(self.entity(id).unwrap().def).crew.unwrap();
            let e = self.entities.get_mut(id).unwrap();
            e.crew_lost = (e.crew_lost + damage).min(c.men * c.hp);
            if self.crew(self.entity(id).unwrap()).unwrap().0 < before.0 {
                self.entities.get_mut(id).unwrap().crew_back = tick + c.back_ticks;
            }
        }
    }

    /// What a gun like `id` nearby is firing at, for one with nothing in its own reach
    /// (`Def::assist`).
    pub(crate) fn call_for_help(&self, id: EntityId, w: Weapon) -> Option<EntityId> {
        let (e, tick) = (self.entity(id)?, self.tick);
        let kind = self.rules.kind(e.def);
        let calls = self.entities.iter().filter(|o| {
            o.id != id && o.owner == e.owner && self.rules.kind(o.def) == kind && o.pos.distance(e.pos) <= ASSIST
        });
        let targets = calls.filter_map(|o| o.aim.filter(|a| a.1 > tick).map(|a| a.0));
        let owner = e.owner?;
        targets
            .filter(|&t| {
                self.live_enemy(owner, t).is_some_and(|t| {
                    let (d, aloft) = (self.rules.def(t.def), self.aloft(t));
                    let gap = t.pos.distance(e.pos) - d.radius;
                    self.sees(owner, t) && w.range_vs(aloft).is_some_and(|r| gap <= r) && w.harms_at(d, aloft)
                })
            })
            .min()
    }

    /// Gun `id` has just fired at `target`: those like it may help.
    pub(crate) fn at_work(&mut self, id: EntityId, target: EntityId) {
        let until = self.tick + AT_WORK;
        self.entities.get_mut(id).unwrap().aim = Some((target, until));
    }

    /// The plane with what building `id` earns sets out.
    pub(crate) fn send_supplies(&mut self, id: EntityId, player: PlayerId, plane: DefId) {
        let at = self.entity(id).unwrap().pos;
        let (entry, exit) = self.flight_line(player, at);
        self.launch(plane, player, entry, at, exit, SUPPLIES);
    }

    /// It is over `at`: its crates come down.
    pub(crate) fn drop_supplies(&mut self, player: PlayerId, at: Vec2) {
        let zone = self.supplied(player, at);
        let Some((credits, _)) = zone.and_then(|z| self.rules.def(self.entity(z)?.def).income) else { return };
        let lands = self.tick + CRATE_TICKS;
        self.drops.push(PendingDrop { owner: player, slot: SUPPLIES, at, lands, cargo: Cargo::Supplies(credits) });
    }

    /// `player`'s building at `at` that a plane supplies.
    pub(crate) fn supplied(&self, player: PlayerId, at: Vec2) -> Option<EntityId> {
        let mut all = self.entities.iter().filter(|e| e.owner == Some(player) && e.hp > 0);
        all.find(|e| self.rules.def(e.def).supplied_by.is_some() && e.pos.distance(at) <= Fx::ONE).map(|e| e.id)
    }

    /// A constructor's tick of clearing mines around `at`: the nearest is dug up in `ticks`; idle
    /// once none is left. They don't go off under it (`spring_mines`).
    pub(crate) fn clear_step(&mut self, id: EntityId, at: Vec2, radius: Fx, ticks: u32, speed: Fx) -> (Vec2, bool) {
        let e = self.entities.get(id).unwrap();
        let (pos, owner, r) = (e.pos, e.owner.unwrap(), self.rules.def(e.def).radius);
        let laid = self.laid(owner, at, radius);
        let Some(spot) = laid.into_iter().min_by_key(|m| (m.distance(pos), m.x, m.y)) else {
            return (pos, true);
        };
        let (p, arrived) = self.approach(id, spot, r, speed);
        if !arrived {
            self.entities.get_mut(id).unwrap().busy_until = 0;
            return (p, false);
        }
        if self.busy(id, ticks) {
            self.entities.get_mut(id).unwrap().busy_until = 0;
            // One a spot: of several, the first laid.
            if let Some(k) = self.mines.iter().position(|m| m.at == spot && self.hostile(owner, Some(m.owner))) {
                self.mines.remove(k);
            } else {
                let tick = self.tick;
                if let Some(k) = self.minefields.iter().position(|f| f.at == spot && self.hostile(owner, Some(f.owner)))
                {
                    self.minefields[k].clear(tick);
                }
            }
            self.events.push(Event::Cleared { player: owner, unit: id, at: spot });
        }
        (p, false)
    }

    /// What `e` looks like to `viewer`: one in disguise, to an enemy who hasn't seen through it,
    /// is what it pretends to be. `None`: not to be seen at all.
    pub fn seen_as(&self, viewer: PlayerId, e: &Entity) -> Option<DefId> {
        if self.sees(viewer, e) {
            return Some(e.def);
        }
        e.disguise.filter(|_| e.hp > 0 && e.inside.is_none() && self.vision(viewer).is_visible(e.pos))
    }
}
