//! How the AI runs its base: its economy, what it builds and trains, what its general's points buy
//! and what it does with them. How its army fights is in `super`.

use super::{Ai, find_spot, find_spot_toward, near_base, other_starts, roles, stand_off, strength};
use crate::command::{Aim, CommandKind};
use crate::defs::{
    AbilityKind, Act, Blast, BuildingRole, Cargo, Class, Def, DefId, Fitting, Origin, Power, PowerKind, Rules,
    ScienceId, UpgradeId, Weapon,
};
use crate::entity::{Entity, EntityId, FlightPhase, Order};
use crate::fixed::{Fx, Vec2};
use crate::map::AiLevel;
use crate::world::{TICKS_PER_SECOND, World};

/// Credits it keeps when it buys what it could do without.
const RESERVE: i64 = 2_000;
/// A supply pile this close to a supply center, edge to edge, is that center's.
const SUPPLY_REACH: Fx = Fx::from_int(60);

/// Damage a second at `damage` a shot, clip and spin counted; a plane's clip is filled at home.
pub(super) fn per_second(d: &Def, w: &Weapon, damage: i32) -> i64 {
    let second = TICKS_PER_SECOND as i64;
    let trip = if d.jet.is_some() { 20 * second } else { 0 };
    let spin = w.spin.map_or(100, |s| s.steps[1].1 as i64);
    let (shots, ticks) = match w.clip {
        Some(c) => (c.shots as i64, w.cooldown_ticks as i64 * (c.shots as i64 - 1) + c.reload_ticks as i64 + trip),
        None => (1, w.cooldown_ticks as i64 + trip),
    };
    damage as i64 * shots * second * spin / 100 / ticks.max(1)
}

/// The weapons `d` fights with: not a marker or a jammer, nor its own charge.
fn guns(d: &Def) -> impl Iterator<Item = Weapon> {
    let main = d.weapon().or(d.deploy.map(|p| p.weapon));
    main.into_iter().chain(d.second).filter(|w| !w.suicidal && w.mark.is_none() && !w.kind.subdues())
}

/// A unit worth less than this share of the best it could make, in percent, does poorly: soldiers
/// against Gun Trucks. It comes out of what better ones leave. (Measured: at 40 the APA goes on
/// feeding them and wins 19% against the GLA, at 70 there is too little left to buy.)
const POOR: i64 = 50;

/// How many who find what hides go with the army.
const FINDERS: usize = 2;

/// Whether finding what hides is all that `d` is for.
fn finds(d: &Def) -> bool {
    d.is_unit() && d.detection > Fx::ZERO && !d.unique && (d.weapon().is_none() || d.armed_by.is_some())
}

/// How many seconds one that is driven at people takes to run each over, the way there and
/// round again included.
const RUN_OVER_SECONDS: i64 = 6;

/// The damage a second `a` does to `b` with the gun that suits best, or by driving over it, and
/// how far that reaches.
fn hurts_from(a: &Def, b: &Def) -> (i64, i64) {
    let shots = guns(a).filter(|w| w.harms(b)).map(|w| (per_second(a, &w, w.damage_to(b)), w.range.floor_int()));
    let shot = shots.max().unwrap_or((0, 0));
    let drives = a.fires_driving() && !a.wary && b.is_unit() && !b.flies() && a.crusher > b.crushable;
    let man = b.hp as i64 / b.crowd.max(1) as i64;
    if drives && man / RUN_OVER_SECONDS > shot.0 { (man / RUN_OVER_SECONDS, shot.1) } else { shot }
}

fn hurts(a: &Def, b: &Def) -> i64 {
    hurts_from(a, b).0
}

/// What a unit is worth against `foes` (each with how many), for its price: how fast it kills
/// them times how long it lasts, the two over what so many credits buy (Lanchester's square
/// law), a longer reach counting for more, but only that of the gun it uses on each. Its root, so
/// the best doesn't crowd out all others. How fast it is doesn't count: that made every side
/// play worse. Staged, $7,000 of one kind against $7,000 of another
/// for sixteen kinds, it puts 94% of the pairs in the order they came out in.
fn worth(rules: &Rules, unit: DefId, foes: &[(DefId, i64)]) -> i64 {
    let u = rules.def(unit);
    let all: i64 = foes.iter().map(|f| f.1).sum::<i64>().max(1);
    let kills: i64 = foes
        .iter()
        .map(|&(f, n)| {
            let (hurt, reach) = hurts_from(u, rules.def(f));
            let reach = reach.min(90) + 12;
            n * (hurt * 100_000 / rules.def(f).hp.max(1) as i64) * (reach * reach / 50) / 50
        })
        .sum::<i64>()
        / all;
    let taken = foes.iter().map(|&(f, n)| n * hurts(rules.def(f), u)).sum::<i64>() / all;
    let hp = u.hp as i64;
    // Nobody lasts forever.
    let lasts = hp * 100 / taken.max(hp / 60).max(1);
    let price = (u.cost.credits / u.batch.max(1) as i64).max(50);
    (kills * lasts * 50 / (price * price)).max(0).isqrt()
}

/// What it must have to spare before a building goes ahead of the army it is meant to follow:
/// enough to keep every factory at work for a minute as well.
const ARMY_FIRST: i64 = 6_000;

/// The fighters it wants per supply center before it takes another pile while the old ones
/// still pay.
const GUARDS: usize = 2;

/// What one fighter costs on average: the army's size is its price in these, or a crowd of
/// cheap riflemen would pass for an army that can spare the money for a superweapon.
pub(super) const FIGHTER: i64 = 700;

/// How far a constructor goes for a vehicle nobody is in.
const TOW: Fx = Fx::from_int(150);

/// No collector is trained at a supply center with an armed enemy this close.
const RAIDED: Fx = Fx::from_int(40);

/// What the AI wants next, and what it must have left to pay for it.
struct Plan {
    want: Option<DefId>,
    /// Where, if it is a supply center for a new pile.
    pile: Option<Vec2>,
    /// It comes before the army.
    first: bool,
}

/// How many turrets `Hard` keeps men in, and who sits in each: so many with rockets against aircraft
/// and so many others (`hand`).
///
/// src: Zero Hour's SkirmishScripts.scb: "USA H Fire Base Units 1" and "2", three Missile Defenders
/// and a Ranger each, on Hard only, and not before its count of `_ESCALATION` is past 20: they come
/// on top of an army that is there already. Taken off the front at once, they cost it missions.
const POSTS: usize = 2;
const CREW: [usize; 2] = [3, 1];
/// From how big an army in the field on it builds turrets that take men, and mans them.
const POSTS_FROM: usize = 17;

/// A turret with a gun of its own that men fire from (the EU's cannon).
pub(super) fn takes_men(d: &Def) -> bool {
    d.role() == Some(BuildingRole::Defense) && d.weapon().is_some() && d.garrison.is_some_and(|g| g.fires)
}

/// Which of `CREW` a plain soldier can be; none for a hero, a sniper or a specialist.
pub(super) fn hand(d: &Def) -> Option<usize> {
    let w = d.weapon().filter(|_| d.can_garrison() && !d.unique && !d.stealth && !d.is_constructor())?;
    Some(!w.targets.hits(true) as usize)
}

/// Its first `POSTS` turrets that take men, with who is missing from each: neither inside nor on
/// the way. Nobody is, while its army is too small to spare them.
pub(super) fn posts<'a>(world: &World, mine: &[&'a Entity]) -> Vec<(&'a Entity, [usize; 2])> {
    let turrets = mine.iter().copied().filter(|e| e.is_complete() && takes_men(world.rules.def(e.def)));
    let out = mine.iter().filter(|e| e.inside.is_none()).map(|e| world.rules.def(e.def));
    let out = out.filter(|d| d.is_unit() && d.weapon().is_some() && !roles::apart(d));
    let army = out.map(|d| d.cost.credits / d.batch.max(1) as i64).sum::<i64>() / FIGHTER;
    let crew = if army < POSTS_FROM as i64 { [0; 2] } else { CREW };
    let missing = |t: &'a Entity| {
        let mut left = crew;
        for e in mine {
            let bound = matches!(e.order, crate::entity::Order::Garrison { container } if container == t.id);
            if (bound || e.inside == Some(t.id))
                && let Some(k) = hand(world.rules.def(e.def))
            {
                left[k] = left[k].saturating_sub(1);
            }
        }
        (t, left)
    };
    turrets.take(POSTS).map(missing).collect()
}

/// Everything one second's decisions look at.
pub(super) struct Look<'a> {
    pub(super) world: &'a World,
    pub(super) mine: &'a [&'a Entity],
    pub(super) home: Vec2,
    /// Its fighters, those in training included.
    heads: usize,
    /// What they cost.
    price: i64,
    /// How many average fighters its army is worth (`FIGHTER`).
    pub(super) army: usize,
}

impl Look<'_> {
    fn def(&self, id: DefId) -> &Def {
        self.world.rules.def(id)
    }

    /// Ours of a kind, foundations included.
    fn count(&self, pred: impl Fn(&Def) -> bool) -> usize {
        self.mine.iter().filter(|e| pred(self.def(e.def))).count()
    }

    fn queued(&self, def: DefId) -> usize {
        self.mine.iter().flat_map(|e| &e.queue).filter(|p| p.unit() == Some(def)).count()
    }

    /// Ours of a kind, those in training and those refitted into another of its versions included.
    fn owned(&self, def: DefId) -> usize {
        let rules = self.world.rules;
        self.mine.iter().filter(|e| rules.kind(e.def) == rules.kind(def)).count() + self.queued(def)
    }

    /// What the grid would have to spare once every foundation stands.
    fn spare_power(&self) -> i32 {
        self.mine
            .iter()
            .map(|e| {
                let d = self.def(e.def);
                let rods = d.abilities.iter().find_map(|a| match a.kind {
                    AbilityKind::Fit { what: Fitting::Rods { power }, .. } if e.fitted => Some(power),
                    _ => None,
                });
                match d.class {
                    Class::Building { power, .. } => power + rods.unwrap_or(0),
                    _ => 0,
                }
            })
            .sum()
    }
}

/// Whether a pile with something left lies in reach of supply center `c`.
fn supplied(world: &World, c: &Entity) -> bool {
    let radius = world.rules.def(c.def).radius;
    world.entities().any(|p| {
        matches!(world.rules.def(p.def).class, Class::SupplyPile)
            && p.resource > 0
            && p.pos.distance(c.pos) - radius <= SUPPLY_REACH
    })
}

/// Whether money still comes in: something that earns by itself, a collector while there is a
/// pile left, or a supply center at a pile and the price of a collector for it.
pub(super) fn earning(world: &World, player: crate::entity::PlayerId, mine: &[&Entity]) -> bool {
    let rules = world.rules;
    let piles = world.entities().any(|p| matches!(rules.def(p.def).class, Class::SupplyPile) && p.resource > 0);
    mine.iter().any(|e| {
        let d = rules.def(e.def);
        let collector = d.produces.iter().map(|&u| rules.def(u)).find(|u| u.collector().is_some());
        (d.collector().is_some() && (piles || e.cargo > 0))
            || d.income.is_some()
            || collector
                .is_some_and(|u| is_supply(d) && world.player(player).credits >= u.cost.credits && supplied(world, e))
    })
}

/// Whether it makes what marches or flies: boats are an extra.
fn makes_army(d: &Def) -> bool {
    d.role() == Some(BuildingRole::Factory) && !d.shore
}

/// Whether it makes nothing that stays on the ground.
fn airfield(rules: &Rules, b: DefId) -> bool {
    let d = rules.def(b);
    let mut makes = d.produces.iter().map(|&u| rules.def(u)).peekable();
    d.hangar.is_some() || d.role() == Some(BuildingRole::Factory) && makes.peek().is_some() && makes.all(|u| u.flies())
}

fn is_supply(d: &Def) -> bool {
    d.role() == Some(BuildingRole::SupplyCenter)
}

/// How many collectors keep a supply center busy: big loads need few, small ones many.
fn crew(d: &Def) -> u32 {
    match d.collector().map_or(0, |c| c.capacity) {
        ..=100 => 7,
        101..=400 => 3,
        _ => 2,
    }
}

impl Ai {
    /// Its base, economy, training, points and powers for this second. `fleeing` constructors
    /// are left alone. Returns the fighters who have something better to do than march.
    pub(super) fn manage(
        &self,
        world: &World,
        mine: &[&Entity],
        home: Option<Vec2>,
        fleeing: &[EntityId],
        out: &mut Vec<CommandKind>,
    ) -> Vec<EntityId> {
        let Some(home) = home else { return Vec::new() };
        let trained = mine.iter().flat_map(|e| &e.queue).filter_map(|p| p.unit());
        let fighters: Vec<&Def> = mine
            .iter()
            .filter(|e| !matches!(e.order, Order::Escort { .. } | Order::Strike { .. }))
            .map(|e| e.def)
            .chain(trained)
            .map(|d| world.rules.def(d))
            .filter(|d| d.is_unit() && d.weapon().is_some() && !roles::apart(d))
            .collect();
        let price: i64 = fighters.iter().map(|d| d.cost.credits / d.batch.max(1) as i64).sum();
        let look = Look { world, mine, home, heads: fighters.len(), price, army: (price / FIGHTER) as usize };
        self.learn(&look, out);
        let saving = self.hide_base(&look, out);
        self.call_powers(&look, out);
        let (mut credits, busy) = self.build(&look, fleeing, out);
        self.staff(&look, &mut credits, out);
        self.fit_out(&look, &mut credits, out);
        self.sell_up(&look, out);
        self.train(&look, credits - saving, out);
        let hands = [fleeing, &busy].concat();
        let mut at_it = self.specialists(&look, &hands, out);
        // Whoever is at something with their hands is left at it.
        at_it.extend(self.roles(&look, out));
        at_it.extend(self.navy(&look, out));
        at_it.extend(self.finders(&look, out));
        self.planes(&look, out);
        // Idle collectors back to work.
        let idle: Vec<EntityId> = mine
            .iter()
            .filter(|e| world.rules.def(e.def).collector().is_some() && e.order == Order::Idle)
            .filter(|e| !fleeing.contains(&e.id) && !busy.contains(&e.id))
            .map(|e| e.id)
            .collect();
        if let Some(pile) = idle.first().and_then(|&i| world.nearest_pile(world.entity(i)?.pos))
            && mine.iter().any(|e| e.is_complete() && is_supply(world.rules.def(e.def)))
        {
            out.push(CommandKind::Gather { units: idle, pile });
        }
        at_it
    }

    /// Research that hides the base itself comes before all but the first few fighters: nobody
    /// attacks what they can't see. (Mirage, Hard against each side on 16 maps: from 12-79 to 21-57
    /// with the enemy bringing `finders`, and to 15-20 without, the rest without an end.) Returns
    /// what it sets aside for it.
    fn hide_base(&self, look: &Look, out: &mut Vec<CommandKind>) -> i64 {
        let (world, me, rules) = (look.world, self.player, look.world.rules);
        if self.level == AiLevel::Easy || look.army < 2 {
            return 0;
        }
        for f in look.mine.iter().filter(|e| e.is_complete()) {
            let hides = |u: UpgradeId| {
                look.mine
                    .iter()
                    .filter(|e| rules.def(e.def).is_building() && rules.def(e.def).stealth_by == Some(u))
                    .count()
                    >= 3
            };
            let Some(&upgrade) =
                rules.def(f.def).researches.iter().find(|&&u| !world.researched_or_queued(me, u) && hides(u))
            else {
                continue;
            };
            let price = rules.upgrade(upgrade).cost.credits;
            if world.player(me).credits >= price && f.queue.is_empty() {
                out.push(CommandKind::Research { producer: f.id, upgrade });
            }
            return price;
        }
        0
    }

    /// Spends a general's point: on what hits the enemy first, then on what makes one of those
    /// better, then on units and money.
    fn learn(&self, look: &Look, out: &mut Vec<CommandKind>) {
        let (world, me) = (look.world, self.player);
        if world.player(me).points == 0 {
            return;
        }
        let rules = world.rules;
        let value = |s: ScienceId| {
            let p = world.player(me);
            let power = rules
                .support_powers(p.faction, p.general)
                .into_iter()
                .filter_map(|p| {
                    if p.science == Some(s) {
                        return Some(match p.kind {
                            PowerKind::Volley { origin: Origin::Water, .. } if !self.has_waterside(world) => 0,
                            PowerKind::Shelling { .. } | PowerKind::Gunship { .. } | PowerKind::Volley { .. } => 9,
                            PowerKind::Flyby { cargo: Cargo::Bomb(_), .. } => 9,
                            PowerKind::Flyby { cargo: Cargo::Unit(_), .. } | PowerKind::Ambush { count: 2.., .. } => 7,
                            PowerKind::Flyby { cargo: Cargo::Field(_), .. } => 6,
                            PowerKind::CashHack { .. } => 5,
                            PowerKind::Field(_) => 3,
                            PowerKind::Scramble { .. } | PowerKind::Flyby { .. } => 2,
                            // Its tunnel, its drone: nothing it knows what to do with.
                            _ => 0,
                        });
                    }
                    p.levels.iter().any(|l| l.0 == s).then_some(4)
                })
                .max();
            let trains = rules.defs.iter().any(|d| d.science == Some(s) && d.is_unit());
            power.unwrap_or(if trains || rules.science(s).bounty > 0 { 5 } else { 1 })
        };
        let best = (0..rules.sciences.len() as u16)
            .map(ScienceId)
            .filter(|&s| world.can_buy(me, s).is_ok())
            .max_by_key(|&s| (value(s), std::cmp::Reverse(s)));
        if let Some(science) = best {
            out.push(CommandKind::BuyScience { science });
        }
    }

    /// Places the next building and finishes what stands about unfinished. Returns the credits
    /// left for units, and the constructors it gave something to do.
    fn build(&self, look: &Look, fleeing: &[EntityId], out: &mut Vec<CommandKind>) -> (i64, Vec<EntityId>) {
        let (world, me, rules) = (look.world, self.player, look.world.rules);
        let mut busy: Vec<EntityId> = Vec::new();
        let credits = world.player(me).credits;
        // Whoever is free, else one gathering with empty hands: a worker does both.
        let builder = |near: Vec2, busy: &[EntityId]| {
            look.mine
                .iter()
                .filter(|e| rules.def(e.def).is_constructor() && e.inside.is_none() && !e.stunned())
                .filter(|e| !fleeing.contains(&e.id) && !busy.contains(&e.id))
                .filter_map(|e| {
                    let rank = match e.order {
                        Order::Idle | Order::Repair { .. } => 0,
                        Order::Gather { .. } if e.cargo == 0 => 1,
                        Order::Gather { .. } => 2,
                        _ => return None,
                    };
                    Some((rank, e.pos.distance(near), e.id))
                })
                .min()
                .map(|b| b.2)
        };
        for site in look.mine.iter().filter(|e| !e.is_complete()) {
            let tended = look.mine.iter().any(|e| e.order == (Order::Construct { site: site.id }));
            if !tended && let Some(b) = builder(site.pos, &busy) {
                out.push(CommandKind::Construct { units: vec![b], site: site.id });
                busy.push(b);
            }
        }
        let plan = self.plan(look);
        let Some(def) = plan.want else { return (credits, busy) };
        let price = world.cost_of(def).credits;
        if credits < price {
            return (if plan.first { 0 } else { credits }, busy);
        }
        let d = rules.def(def);
        let front = other_starts(world, me, look.home).into_iter().min_by_key(|&s| (s.distance(look.home), s.x, s.y));
        let pos = match (plan.pile, d.role()) {
            (Some(pile), _) => find_spot_toward(world, def, pile, look.home),
            (None, Some(BuildingRole::SupplyCenter)) => {
                let pile = world.nearest_pile(look.home).and_then(|p| world.entity(p)).map_or(look.home, |p| p.pos);
                find_spot_toward(world, def, look.home, pile)
            }
            (None, Some(BuildingRole::Defense)) => find_spot_toward(
                world,
                def,
                look.home,
                front.map_or(look.home, |f| look.home.step_toward(f, Fx::from_int(40))),
            ),
            _ if d.shore => {
                let hand = builder(look.home, &busy).and_then(|b| world.entity(b));
                hand.and_then(|b| self.harbour(look, def, b.pos))
            }
            _ => find_spot(world, def, look.home),
        };
        if let Some(pos) = pos
            && let Some(b) = builder(pos, &busy)
        {
            out.push(CommandKind::Build { builder: b, def, pos, facing: crate::fixed::Angle(0) });
            busy.push(b);
            return (credits - price, busy);
        }
        (if plan.first { credits - price } else { credits }, busy)
    }

    /// The next building: the core base first, then, as the army grows, defences, technology,
    /// more money and a superweapon.
    fn plan(&self, look: &Look) -> Plan {
        let (world, me, rules) = (look.world, self.player, look.world.rules);
        let none = Plan { want: None, pile: None, first: false };
        let Some(maker) = look.mine.iter().find(|e| rules.def(e.def).is_constructor()).map(|e| e.def) else {
            return none;
        };
        let offers = world.offers_of(me, maker);
        let find = |pred: &dyn Fn(&Def) -> bool| offers.iter().copied().find(|&b| pred(rules.def(b)));
        let have = |b: DefId| look.count(|d| std::ptr::eq(d, rules.def(b)));
        let role = |r: BuildingRole| move |d: &Def| d.role() == Some(r);
        let price = |b: Option<DefId>| b.map_or(0, |b| rules.def(b).cost.credits);
        let easy = self.level == AiLevel::Easy;
        let hard = self.level == AiLevel::Hard;
        let credits = world.player(me).credits;

        let mut factories: Vec<DefId> = offers.iter().copied().filter(|&b| makes_army(rules.def(b))).collect();
        factories.sort_by_key(|&b| (airfield(rules, b), rules.def(b).cost.credits));
        let field = factories.iter().copied().find(|&b| airfield(rules, b));
        let ground: Vec<DefId> = factories.iter().copied().filter(|&b| Some(b) != field).collect();
        // A tech building is one that others wait for; the rest of the labs bring money.
        let needed = |b: DefId| offers.iter().any(|&o| rules.def(o).needs.iter().any(|g| rules.names(g, b)));
        let labs = |money: bool| {
            offers.iter().copied().find(|&b| {
                let d = rules.def(b);
                let earns = d.income.is_some() || d.garrison.is_some_and(|g| g.earn.is_some());
                d.role() == Some(BuildingRole::Lab) && earns == money && (money || needed(b))
            })
        };
        let gun = |air: bool| {
            offers.iter().copied().find(|&b| {
                let d = rules.def(b);
                let hits = |a| d.weapon().into_iter().chain(d.second).any(|w| w.targets.hits(a));
                d.role() == Some(BuildingRole::Defense) && hits(air) && d.blast.is_none()
            })
        };
        // Against the ground rather one that takes men as well (the EU's cannon).
        let manned = find(&takes_men).or(gun(false));
        // What finds who hides, where the guns don't.
        let blind = gun(true).is_some_and(|g| rules.def(g).detection == Fx::ZERO);
        let ear = find(&|d| d.weapon().is_none() && d.detection > Fx::ZERO).filter(|_| blind);
        // What launches boats, where they get anywhere.
        let ramp = find(&|d| d.shore).filter(|&r| !easy && have(r) == 0).filter(|&r| {
            let hand = look.mine.iter().find(|e| rules.def(e.def).is_constructor() && e.inside.is_none());
            hand.is_some_and(|b| self.harbour(look, r, b.pos).is_some())
        });
        // What it wants, how many of it, and from how big an army on.
        let mut goals: Vec<(Option<DefId>, usize, usize)> = vec![(find(&is_supply), 1, 0)];
        goals.extend(ground.iter().map(|&f| (Some(f), 1, 0)));
        goals.push((find(&role(BuildingRole::CommandCenter)), 1, 0));
        if self.teams {
            // By the clock, as Zero Hour's Easy builds; what brings money and the superweapon out of
            // what is left over.
            let after = |s: u32, b: Option<DefId>| b.filter(|_| self.clock(look) >= s * TICKS_PER_SECOND);
            let lab = labs(false);
            goals.push((after(200, gun(true)), 1, 0));
            goals.push((after(800, lab), 1, 0));
            if lab.is_some_and(|l| have(l) > 0) {
                goals.push((labs(true).filter(|_| credits >= 3_000), 1, 0));
                let last = find(&role(BuildingRole::Superweapon));
                goals.push((after(3_600, last).filter(|_| credits >= 6_000), 1, 0));
            }
        } else if easy {
            goals.push((gun(true), 1, 6));
            goals.push((labs(false), 1, 9));
        } else {
            goals.extend([
                (gun(true), 1, 5),
                (labs(false), 1, 7),
                (ear, 1, 8),
                (field, 1, 9),
                (labs(true), 1, 11),
                (ramp, 1, 12),
                (find(&role(BuildingRole::Superweapon)), 1, 13),
                (gun(true), 3, 15),
                (manned, 2, POSTS_FROM),
                (ear, 2, 18),
                (labs(true), 3, 19),
            ]);
        }
        // A side with more money than one factory can spend.
        if !easy {
            goals.push((ground.last().copied(), 2, 12));
        }
        if hard || (!easy && self.pace.extra_factories) {
            goals.push((ground.last().copied(), 3, 24));
        }
        let core = 2 + ground.len();
        // A new pile, once home's runs low or its time has come.
        let center = find(&is_supply);
        let paying = look.mine.iter().filter(|c| is_supply(rules.def(c.def)) && supplied(world, c)).count();
        let pile =
            (look.count(is_supply) > 0 && paying < 4).then(|| self.new_pile(look)).flatten().filter(|_| !self.teams);
        if let Some(pile) = pile
            && look.count(is_supply) > 0
            && ground.iter().all(|&f| have(f) > 0)
            && let Some(want) = center
        {
            return Plan { want: Some(want), pile: Some(pile), first: true };
        }
        // Who faces the stronger army has other things to buy than a superweapon.
        let outgunned = self.enemy_seen > look.mine.iter().map(|e| strength(world, e)).sum::<i64>();
        for (i, &(goal, n, army)) in goals.iter().enumerate() {
            let Some(goal) = goal.filter(|&g| have(g) < n && !(rules.def(g).unique && have(g) > 0)) else { continue };
            if outgunned && rules.def(goal).role() == Some(BuildingRole::Superweapon) {
                continue;
            }
            if i >= core && look.army < army && credits < price(Some(goal)) + ARMY_FIRST {
                continue;
            }
            // What it needs first; nothing while that is on its way.
            let mut want = goal;
            let mut waits = false;
            while let Some(group) = rules
                .def(want)
                .needs
                .iter()
                .find(|g| !look.mine.iter().any(|e| e.is_complete() && rules.names(g, e.def)))
            {
                if look.mine.iter().any(|e| rules.names(group, e.def)) {
                    waits = true;
                    break;
                }
                want = rules.own(world.player(me).general, group[0]);
            }
            if waits || rules.def(want).science.is_some_and(|_| !world.unlocked(me, want)) {
                continue;
            }
            let Class::Building { power, .. } = rules.def(want).class else { continue };
            if power < 0
                && look.spare_power() + power < 0
                && let Some(plant) = find(&role(BuildingRole::PowerPlant))
            {
                // One already on its way will do.
                want = plant;
            }
            return Plan { want: Some(want), pile: None, first: i < core || look.army >= army };
        }
        // Short of power for whatever reason (a plant lost).
        if world.player(me).power_supply < world.player(me).power_drain && look.spare_power() < 0 {
            return Plan { want: find(&role(BuildingRole::PowerPlant)), pile: None, first: true };
        }
        none
    }

    /// The nearest pile worth a supply center that nobody on its side has one at, once those it
    /// has run low; `Normal` and `Hard` also as time goes by.
    fn new_pile(&self, look: &Look) -> Option<Vec2> {
        let (world, rules) = (look.world, look.world.rules);
        let near = |c: &Entity, p: Vec2| c.pos.distance(p) - rules.def(c.def).radius <= SUPPLY_REACH;
        let piles = || world.entities().filter(|e| matches!(rules.def(e.def).class, Class::SupplyPile));
        let left: i64 = look
            .mine
            .iter()
            .filter(|c| is_supply(rules.def(c.def)))
            .map(|c| piles().filter(|p| near(c, p.pos)).map(|p| p.resource).sum::<i64>())
            .sum();
        let centers = look.count(is_supply) as u32;
        let every = if self.level == AiLevel::Hard { 120 } else { 240 };
        let by_time = self.level != AiLevel::Easy && world.tick() >= centers * every * TICKS_PER_SECOND;
        // Another while those it has still pay comes when they are at work and guarded: one more
        // to lose is no use to who can't hold the last.
        let settled = || {
            look.army >= GUARDS * centers as usize
                && look
                    .mine
                    .iter()
                    .filter(|c| is_supply(rules.def(c.def)))
                    .all(|c| c.is_complete() && world.depot_load(c.id) > 0)
        };
        if left >= 4_000 && !(by_time && settled()) {
            return None;
        }
        piles()
            // It has to pay for the center several times over, with what lies beside it.
            .filter(|p| {
                let beside = piles().filter(|q| q.pos.distance(p.pos) <= SUPPLY_REACH);
                p.resource >= 3_000 && beside.map(|q| q.resource).sum::<i64>() >= 7_000
            })
            .filter(|p| {
                !world.entities().any(|c| {
                    c.owner.is_some_and(|o| world.allied(self.player, o))
                        && is_supply(rules.def(c.def))
                        && near(c, p.pos)
                })
            })
            // Not under the enemy's nose.
            .filter(|p| {
                !world
                    .vision(self.player)
                    .memory
                    .values()
                    .any(|s| world.hostile(self.player, Some(s.owner)) && s.pos.distance(p.pos) < Fx::from_int(75))
            })
            .min_by_key(|p| (p.pos.distance(look.home), p.id))
            .map(|p| p.pos)
    }

    /// Constructors and collectors.
    fn staff(&self, look: &Look, credits: &mut i64, out: &mut Vec<CommandKind>) {
        let (world, me, rules) = (look.world, self.player, look.world.rules);
        let mut train = |producer: &Entity, def: DefId| {
            let price = world.cost_of(def).credits;
            // The first constructor and whoever earns come before everything saved for.
            let last = !look.mine.iter().any(|e| rules.def(e.def).is_constructor());
            let collects = rules.def(def).collector().is_some();
            let purse = if last || collects { world.player(me).credits } else { *credits };
            if purse >= price {
                *credits = (*credits - price).max(0);
                out.push(CommandKind::Train { producer: producer.id, def });
            }
        };
        let wanted = if self.level == AiLevel::Easy { 1 } else { 2 };
        let builders = look.mine.iter().map(|e| &e.def).chain(look.mine.iter().flat_map(|e| &e.queue).filter_map(
            |p| match &p.item {
                crate::entity::Product::Unit(d) => Some(d),
                _ => None,
            },
        ));
        let builders = builders.filter(|&&d| rules.def(d).is_constructor()).count();
        if builders < wanted
            && let Some(maker) = look.mine.iter().find(|e| {
                e.is_complete() && e.queue.is_empty() && rules.def(e.def).role() == Some(BuildingRole::CommandCenter)
            })
            && let Some(def) = world.offers_of(me, maker.def).into_iter().find(|&u| rules.def(u).is_constructor())
        {
            train(maker, def);
        }
        // Those whose center is gone find work at another before more are trained.
        let collects = |d: DefId| rules.def(d).collector().is_some();
        let hands = look.mine.iter().filter(|e| collects(e.def)).count()
            + look.mine.iter().flat_map(|e| &e.queue).filter(|p| p.unit().is_some_and(collects)).count();
        // No more than its roads hold: the others would only wait beside them.
        let crew = |center: &Entity, collector: DefId| {
            let room = world.road_room(center.id).map_or(u32::MAX, |r| r as u32);
            crew(rules.def(collector)).min(room)
        };
        let paying: Vec<&&Entity> =
            look.mine.iter().filter(|c| is_supply(rules.def(c.def)) && c.is_complete() && supplied(world, c)).collect();
        for center in look.mine.iter().filter(|e| e.is_complete() && e.queue.is_empty()) {
            let d = rules.def(center.def);
            if !is_supply(d) {
                continue;
            }
            let offers = world.offers_of(me, center.def);
            let Some(collector) = offers.into_iter().find(|&u| rules.def(u).collector().is_some()) else { continue };
            // Workers build as well as they gather.
            let both = if rules.def(collector).is_constructor() { wanted } else { 0 };
            if hands >= paying.iter().map(|c| crew(c, collector) as usize).sum::<usize>() + both {
                continue;
            }
            // Not into the guns that just shot the last one.
            let raided = world.entities().any(|e| {
                world.hostile(me, e.owner)
                    && e.pos.distance(center.pos) <= RAIDED
                    && strength(world, e) > 0
                    && world.sees(me, e)
            });
            if supplied(world, center) && !raided && world.depot_load(center.id) < crew(center, collector) {
                train(center, collector);
            }
        }
    }

    /// Broke, with nobody left to earn: sells the dearest building it can do without, to start
    /// over from what that pays.
    fn sell_up(&self, look: &Look, out: &mut Vec<CommandKind>) {
        let (world, rules) = (look.world, look.world.rules);
        // What the mission is about isn't for sale.
        let named = |e: &Entity| world.mission().is_some_and(|m| m.tags.iter().any(|t| t.1 == e.id));
        let centers = || look.mine.iter().filter(|c| is_supply(rules.def(c.def)) && c.is_complete());
        let earns = |d: &Def| d.collector().is_some() || d.income.is_some();
        let coming = |e: &Entity| e.queue.iter().filter_map(|p| p.unit()).any(|u| rules.def(u).collector().is_some());
        if look.mine.iter().any(|e| earns(rules.def(e.def)) || coming(e)) {
            return;
        }
        // What starting over takes: a collector, and the center for it if none stands.
        let price = |ds: &mut dyn Iterator<Item = &Def>| ds.map(|d| d.cost.credits).min().unwrap_or(0);
        let faction = Some(world.player(self.player).faction);
        let ours = || rules.defs.iter().filter(|d| d.faction == faction);
        let mut need = price(&mut ours().filter(|d| d.collector().is_some()));
        if !centers().any(|c| supplied(world, c)) {
            need += price(&mut ours().filter(|d| is_supply(d)));
        }
        if world.player(self.player).credits >= need {
            return;
        }
        let spare = look.mine.iter().filter(|e| {
            // The last center stays, for what needs one; one at an empty pile is spare.
            let kept = match rules.def(e.def).role() {
                Some(BuildingRole::CommandCenter) => true,
                Some(BuildingRole::SupplyCenter) => supplied(world, e) || centers().count() < 2,
                _ => false,
            };
            !kept && !named(e) && world.sale_price(e.id).is_some()
        });
        if let Some(b) = spare.max_by_key(|e| (world.sale_price(e.id), std::cmp::Reverse(e.id))) {
            out.push(CommandKind::Sell { building: b.id });
        }
    }

    /// The units among what it has seen (`Ai::known`): arming against each drone as well, on top of
    /// who sends them, helped the GLA alone (measured, 198 matches: it won 78% of those with
    /// the AntiOrcCoalition in place of 62, the others no more than before).
    pub(super) fn fought(&self, rules: &Rules) -> impl Iterator<Item = (DefId, i64)> {
        self.known.iter().copied().filter(|k| rules.def(k.0).cost.credits > 0)
    }

    /// The enemies it arms against: what each of them can train from the start, and, for all
    /// but `Easy`, what it has seen of them lately, counting for more.
    fn foes(&self, look: &Look) -> Vec<(DefId, i64)> {
        let (world, rules) = (look.world, look.world.rules);
        let mut foes: Vec<(DefId, i64)> = Vec::new();
        let mut add = |d: DefId, n: i64| match foes.iter_mut().find(|f| f.0 == d) {
            Some(f) => f.1 += n,
            None => foes.push((d, n)),
        };
        for p in world
            .players()
            .iter()
            .enumerate()
            .filter(|(i, p)| !p.defeated && world.hostile(self.player, Some(crate::entity::PlayerId(*i as u8))))
        {
            for (b, d) in rules.defs.iter().enumerate() {
                let theirs = d.faction == Some(p.1.faction) && d.like.is_none();
                if !theirs || !makes_army(d) || d.hangar.is_some() {
                    continue;
                }
                let b = rules.own(p.1.general, DefId(b as u16));
                add(b, 1);
                for u in rules.offers_for(p.1.general, b) {
                    let ud = rules.def(u);
                    if ud.needs.is_empty() && ud.science.is_none() && ud.weapon().is_some() {
                        add(u, 1);
                    }
                }
            }
        }
        for f in &mut foes {
            f.1 *= super::SEEN;
        }
        for (d, n) in self.fought(rules) {
            match foes.iter_mut().find(|f| f.0 == d) {
                Some(f) => f.1 += n * 3,
                None => foes.push((d, n * 3)),
            }
        }
        foes
    }

    /// What a skirmish `Normal` may have in its army, in credits: five average fighters
    /// at four minutes, eleven at six, thirty at ten. It
    /// grows with the square of time, so the first attacks are ones a new player can meet, and
    /// later on it is the economy that decides: held to the clock alone, a side that lives by a
    /// big one got nothing for it, and the GLA won 84% of `Normal`'s games.
    fn army_limit(&self, world: &World) -> i64 {
        if !self.pace.limited {
            return i64::MAX;
        }
        let seconds = (world.tick() / TICKS_PER_SECOND) as i64;
        seconds * seconds * FIGHTER / 12_000
    }

    /// The time Easy's teams and buildings go by: the match's, 200 seconds on while an enemy has a
    /// building that others wait for.
    fn clock(&self, look: &Look) -> u32 {
        let (world, rules) = (look.world, look.world.rules);
        let tech = |e: &Entity| {
            rules.def(e.def).role() == Some(BuildingRole::Lab)
                && e.is_complete()
                && world.hostile(self.player, e.owner)
                && rules.defs.iter().any(|d| d.needs.iter().any(|g| rules.names(g, e.def)))
        };
        world.tick() + if world.entities().any(tech) { 200 * TICKS_PER_SECOND } else { 0 }
    }

    /// Trains what is missing of Easy's teams, the latest first.
    fn train_teams(&self, look: &Look, credits: i64, out: &mut Vec<CommandKind>) {
        let (world, me, rules) = (look.world, self.player, look.world.rules);
        let p = world.player(me);
        let Some(teams) = rules.easy_teams(p.faction, p.general) else { return };
        let now = self.clock(look);
        let mut credits = credits;
        // What to train, how many are missing, and since when they are wanted.
        let mut missing: Vec<(DefId, i64, u32)> = Vec::new();
        for &(from, def, n) in teams.units.iter().filter(|t| t.0 <= now) {
            match missing.iter_mut().find(|m| rules.kind(m.0) == rules.kind(def)) {
                Some(m) => (m.1, m.2) = (m.1 + n as i64, m.2.max(from)),
                None => missing.push((rules.own(p.general, def), n as i64, from)),
            }
        }
        for m in &mut missing {
            let stand = look.mine.iter().filter(|e| rules.kind(e.def) == rules.kind(m.0)).count();
            m.1 -= (stand + look.queued(m.0) * rules.def(m.0).batch.max(1) as usize) as i64;
        }
        for f in look.mine.iter().filter(|e| e.is_complete() && e.queue.is_empty()) {
            let offers = world.offers_of(me, f.def);
            let can = |u: DefId| offers.contains(&u) && world.unlocked(me, u) && world.has_needs(me, u);
            let next = missing.iter_mut().filter(|m| m.1 > 0 && can(m.0)).max_by_key(|m| (m.2, std::cmp::Reverse(m.0)));
            let Some(m) = next else { continue };
            let price = world.cost_of(m.0).credits;
            if credits >= price {
                credits -= price;
                m.1 -= rules.def(m.0).batch.max(1) as i64;
                out.push(CommandKind::Train { producer: f.id, def: m.0 });
            }
        }
    }

    /// Keeps every factory at work: each trains, of the units it can, the one it has fewest of
    /// for what it is worth (`worth`). Upgrades and specialists come out of a surplus.
    fn train(&self, look: &Look, credits: i64, out: &mut Vec<CommandKind>) {
        if self.teams {
            return self.train_teams(look, credits, out);
        }
        let (world, me, rules) = (look.world, self.player, look.world.rules);
        let foes = self.foes(look);
        let mut credits = credits;
        let mut army = look.heads;
        let mut army_price = look.price;
        let limit = self.army_limit(world);
        let mut planes = look.count(|d| d.flies() && d.weapon().is_some());
        // The best any of its factories could make, busy or not, and its price.
        let best = look
            .mine
            .iter()
            .filter(|e| e.is_complete() && !airfield(rules, e.def))
            .flat_map(|e| world.offers_of(me, e.def))
            .filter(|&u| {
                rules.def(u).is_unit() && world.unlocked(me, u) && world.has_needs(me, u) && !rules.def(u).unique
            })
            .filter(|&u| guns(rules.def(u)).next().is_some() && !rules.def(u).floats)
            .map(|u| (worth(rules, u, &foes), world.cost_of(u).credits))
            .max()
            .unwrap_or((0, 0));
        let mut chosen: Vec<DefId> = Vec::new();
        let posts = if self.level == AiLevel::Hard { posts(world, look.mine) } else { Vec::new() };
        let wanted = posts.iter().fold([0; 2], |s, p| [s[0] + p.1[0], s[1] + p.1[1]]);
        for f in look.mine.iter().filter(|e| e.is_complete() && e.queue.is_empty()) {
            let fd = rules.def(f.def);
            if fd.researches.is_empty() && !matches!(fd.role(), Some(BuildingRole::Factory | BuildingRole::Lab)) {
                continue;
            }
            if self.level != AiLevel::Easy
                && credits >= RESERVE
                && let Some(&upgrade) =
                    fd.researches.iter().find(|&&u| !world.researched_or_queued(me, u) && self.has_use(look, u))
                && credits >= rules.upgrade(upgrade).cost.credits + RESERVE
            {
                credits -= rules.upgrade(upgrade).cost.credits;
                out.push(CommandKind::Research { producer: f.id, upgrade });
                continue;
            }
            let offers: Vec<DefId> = world
                .offers_of(me, f.def)
                .into_iter()
                .filter(|&u| world.unlocked(me, u) && world.has_needs(me, u))
                .filter(|&u| !rules.def(u).unique || !(world.has_or_trains(me, u) || chosen.contains(&u)))
                .filter(|&u| rules.def(u).jet.is_none() || world.stand_to_spare(f.id))
                .filter(|&u| rules.def(u).armed_by.is_none_or(|g| world.player(me).upgrades.contains(&g)))
                .collect();
            // One of each who fights with their hands.
            let special = offers.iter().copied().find(|&u| {
                let d = rules.def(u);
                if finds(d) {
                    let have = look.owned(u) + chosen.iter().filter(|&&c| c == u).count();
                    return have < FINDERS && self.level != AiLevel::Easy && world.player(me).hit_by_stealth;
                }
                if let Some(want) = self.role_wanted(look, u) {
                    let have = look.owned(u) + chosen.iter().filter(|&&c| c == u).count();
                    // What answers the enemy is bought at once; the rest out of a surplus, as it
                    // keeps the money and the factory from the army. (Measured, Hard against each
                    // side, 198 matches: 55% won so, 43% with spies bought at once, 30% with
                    // driven charges.)
                    let spare = match () {
                        _ if roles::rams(d) || d.weapon().is_some_and(|w| w.kind.subdues()) => 0,
                        _ if roles::points(d) => RESERVE / 2,
                        _ => RESERVE,
                    };
                    return have < want && credits >= world.cost_of(u).credits + spare;
                }
                let earns = d.abilities.iter().any(|a| matches!(a.kind, AbilityKind::Earn { .. }));
                let hands =
                    d.abilities.iter().any(|a| matches!(a.kind, AbilityKind::Act { act, .. } if act != Act::Storm));
                let most = if earns { 4 } else { hands as usize };
                self.level != AiLevel::Easy
                    && d.weapon().is_none()
                    && look.owned(u) + chosen.iter().filter(|&&c| c == u).count() < most
                    && credits >= world.cost_of(u).credits + RESERVE
            });
            let fights = || {
                offers
                    .iter()
                    .copied()
                    .filter(|&u| guns(rules.def(u)).next().is_some() && !rules.def(u).floats)
                    // One flying transport draws fire off the others; more are too dear for that.
                    .filter(|&u| {
                        let carries = rules.def(u).flies() && rules.def(u).garrison.is_some();
                        !carries || look.owned(u) + chosen.iter().filter(|&&c| c == u).count() == 0
                    })
                    .map(|u| {
                        let n = look.owned(u) + chosen.iter().filter(|&&c| c == u).count();
                        (worth(rules, u, &foes) * 1_000 / (n as i64 + 1), std::cmp::Reverse(u))
                    })
                    .max()
                    .map(|b| b.1.0)
            };
            // Men for the turrets.
            let crew = || {
                let rules = |u: DefId| hand(rules.def(u));
                offers.iter().copied().find(|&u| {
                    rules(u).is_some_and(|k| {
                        let coming = look.mine.iter().flat_map(|e| &e.queue).filter_map(|p| p.unit());
                        coming.chain(chosen.iter().copied()).filter(|&c| rules(c) == Some(k)).count() < wanted[k]
                    })
                })
            };
            let crew = special.is_none().then(crew).flatten();
            let pick = special.or(crew).or_else(|| {
                let room = army_price < limit && (!airfield(rules, f.def) || planes * 3 <= army);
                room.then(fights).flatten()
            });
            let Some(unit) = pick else { continue };
            let price = world.cost_of(unit).credits;
            // What does poorly against this enemy waits until the next two good ones are paid for.
            let poor = crew.is_none()
                && guns(rules.def(unit)).next().is_some()
                && worth(rules, unit, &foes) * 100 < best.0 * POOR;
            if credits >= price + if poor { 2 * best.1 } else { 0 } {
                credits -= price;
                chosen.push(unit);
                let apart = roles::apart(rules.def(unit));
                army += (rules.def(unit).weapon().is_some() && !apart) as usize;
                army_price += if apart { 0 } else { price };
                planes += rules.def(unit).flies() as usize;
                out.push(CommandKind::Train { producer: f.id, def: unit });
            }
        }
    }

    /// Units that do something with their hands (`Act`): money and vehicles stolen, buildings
    /// taken, stopped, bugged and blown up; and hackers, who earn at home. `builders` have other
    /// work.
    fn specialists(&self, look: &Look, builders: &[EntityId], out: &mut Vec<CommandKind>) -> Vec<EntityId> {
        let mut sent = Vec::new();
        if self.level == AiLevel::Easy {
            return sent;
        }
        let (world, me, rules) = (look.world, self.player, look.world.rules);
        let tick = world.tick();
        let mut taken: Vec<EntityId> = look
            .mine
            .iter()
            .filter_map(|e| match e.order {
                Order::Cast { aim: Aim::Unit(t), .. } => Some(t),
                _ => None,
            })
            .collect();
        let known: Vec<&Entity> =
            world.entities().filter(|e| world.hostile(me, e.owner) && e.hp > 0 && world.attackable(me, e.id)).collect();
        let guarded = |p: Vec2| {
            known.iter().any(|e| {
                let d = rules.def(e.def);
                d.weapon().is_some() && e.is_complete() && world.sees(me, e) && e.pos.distance(p) < Fx::from_int(45)
            })
        };
        for u in look.mine.iter().filter(|e| e.inside.is_none() && !e.stunned() && e.hp > 0) {
            let d = rules.def(u.def);
            if d.abilities.is_empty() || !matches!(u.order, Order::Idle | Order::AttackMove { .. }) {
                continue;
            }
            // A charge is about to go off beside it.
            let reach = |b: &Blast| b.outer.map_or(b.radius, |o| o.radius) + d.radius;
            let charge = world.blasts().iter().filter(|b| b.on.is_some() && b.lands != u32::MAX);
            if let Some(c) = charge.into_iter().find(|b| b.at.distance(u.pos) <= reach(&b.blast)) {
                let to = world.map.clamp(stand_off(c.at, reach(&c.blast) + Fx::from_int(4), look.home));
                out.push(CommandKind::Move { units: vec![u.id], target: to });
                sent.push(u.id);
                continue;
            }
            for (slot, a) in d.abilities.iter().enumerate() {
                if u.ability_at[slot] > tick || a.needs.is_some_and(|n| !world.player(me).upgrades.contains(&n)) {
                    continue;
                }
                let slot = slot as u8;
                let order = match a.kind {
                    AbilityKind::Earn { .. } => {
                        let office = look.mine.iter().find(|b| {
                            b.is_complete()
                                && rules.def(b.def).garrison.is_some_and(|g| g.earn.is_some())
                                && world.garrison_room(me, b.id).is_some_and(|r| r > 0)
                        });
                        Some(match office {
                            Some(b) => CommandKind::Garrison { units: vec![u.id], container: b.id },
                            None => CommandKind::Ability { units: vec![u.id], slot, aim: Aim::Here },
                        })
                    }
                    AbilityKind::Act { act: Act::Disguise, .. } if u.disguise.is_some() => None,
                    // Its traps are for people to lay.
                    AbilityKind::Act { act: Act::Trap { .. }, .. } => None,
                    AbilityKind::Act { act: Act::Tow, .. } => {
                        let near = world
                            .entities()
                            .filter(|t| world.crewless(t.id) && world.can_do(Act::Tow, t.id) && world.sees(me, t))
                            .filter(|t| !builders.contains(&u.id) && !taken.contains(&t.id) && !guarded(t.pos))
                            .filter(|t| t.pos.distance(u.pos) <= TOW)
                            .min_by_key(|t| (t.pos.distance(u.pos), t.id));
                        near.map(|t| {
                            taken.push(t.id);
                            CommandKind::Ability { units: vec![u.id], slot, aim: Aim::Unit(t.id) }
                        })
                    }
                    AbilityKind::Act { act, .. } => {
                        // How far it goes for it: those with a gun take what they pass.
                        // A disguise is put on from anywhere.
                        let stays = guns(d).next().is_some() && act != Act::Disguise;
                        let far = if stays { Fx::from_int(40) } else { Fx::from_int(1_000) };
                        let target = known
                            .iter()
                            .filter(|t| world.can_do(act, t.id) && !taken.contains(&t.id))
                            .filter(|t| t.pos.distance(u.pos) <= far)
                            .filter(|t| match act {
                                Act::Capture => !guarded(t.pos),
                                Act::Disguise => world.sees(me, t) && rules.def(t.def).weapon().is_some(),
                                Act::Bug { .. } => {
                                    let works = [BuildingRole::Lab, BuildingRole::Factory, BuildingRole::CommandCenter];
                                    !guarded(t.pos)
                                        && rules.def(t.def).role().is_some_and(|r| works.contains(&r))
                                        && !world.bugs().iter().any(|b| b.owner == me && b.on == t.id)
                                }
                                // She sees more than she breaks.
                                Act::Sabotage { .. } if roles::points(d) => false,
                                Act::Charge { .. } => rules.def(t.def).is_building(),
                                Act::Disable { vehicle: true, .. } | Act::Hijack | Act::Unman => {
                                    rules.def(t.def).cost.credits >= 800
                                }
                                _ => true,
                            })
                            .max_by_key(|t| {
                                let near = t.pos.distance(u.pos).floor_int() / 50;
                                (rules.def(t.def).cost.credits / 500 - near, std::cmp::Reverse(t.id))
                            });
                        target.map(|t| {
                            taken.push(t.id);
                            CommandKind::Ability { units: vec![u.id], slot, aim: Aim::Unit(t.id) }
                        })
                    }
                    _ => None,
                };
                if let Some(order) = order {
                    out.push(order);
                    sent.push(u.id);
                    break;
                }
            }
        }
        sent
    }

    /// Those who find what hides go along with whoever is furthest out, once somebody unseen has
    /// shot at this side. Returns them all.
    fn finders(&self, look: &Look, out: &mut Vec<CommandKind>) -> Vec<EntityId> {
        let (world, rules) = (look.world, look.world.rules);
        if self.level == AiLevel::Easy || !world.player(self.player).hit_by_stealth {
            return Vec::new();
        }
        let fights = |e: &&&Entity| {
            let d = rules.def(e.def);
            d.is_unit() && !d.flies() && !finds(d) && matches!(e.order, Order::AttackMove { .. }) && e.inside.is_none()
        };
        let front = look.mine.iter().filter(fights).max_by_key(|e| (e.pos.distance(look.home), e.id));
        let ours = look.mine.iter().filter(|e| finds(rules.def(e.def)) && e.hp > 0 && !world.scripted(e.id));
        let ours: Vec<_> = ours.collect();
        for e in &ours {
            match (e.order, front) {
                (Order::Idle, Some(f)) => {
                    out.push(CommandKind::Guard { units: vec![e.id], what: Aim::Unit(f.id) });
                }
                // Whoever it went with is dead.
                (Order::Guard { ward: None, .. }, _) => {
                    out.push(CommandKind::Move { units: vec![e.id], target: look.home });
                }
                _ => {}
            }
        }
        ours.iter().map(|e| e.id).collect()
    }

    /// Whether it would make anything of `upgrade`: not of another weapon to switch to, nor of what
    /// only units it hasn't got can do.
    fn has_use(&self, look: &Look, upgrade: UpgradeId) -> bool {
        let rules = look.world.rules;
        // Better figures pay once there is enough about that has them.
        let effects = rules.upgrade(upgrade).effects;
        if !effects.is_empty() {
            let bettered = |e: &&&Entity| effects.iter().any(|&(d, _)| rules.counts_as(e.def, d));
            let worth: i64 = look.mine.iter().filter(bettered).map(|e| rules.def(e.def).cost.credits).sum();
            return worth >= 2 * rules.upgrade(upgrade).cost.credits;
        }
        // Neutron mines are for who has mines.
        let mines = |d: &Def| {
            d.abilities.iter().any(
                |a| matches!(a.kind, AbilityKind::Fit { what: Fitting::Mines { better }, .. } if better == upgrade),
            )
        };
        if rules.defs.iter().any(mines) {
            return look.mine.iter().filter(|e| e.fitted && mines(rules.def(e.def))).count() >= 3;
        }
        let by_hand =
            |k: AbilityKind| k == AbilityKind::Switch || matches!(k, AbilityKind::Act { act: Act::Trap { .. }, .. });
        let mut needy = rules.defs.iter().enumerate().flat_map(|(i, d)| d.abilities.iter().map(move |a| (i, a)));
        let first = needy.clone().find(|(_, a)| a.needs == Some(upgrade));
        first.is_none()
            || needy.any(|(i, a)| a.needs == Some(upgrade) && !by_hand(a.kind) && look.owned(DefId(i as u16)) > 0)
    }

    /// What things are fitted out with and switched over to: a plan for the tech lab, plants
    /// overcharged while the grid is short, drones and better bombs while there is money to
    /// spare, looks from above at where it wants to go, rockets at whoever is near.
    fn fit_out(&self, look: &Look, credits: &mut i64, out: &mut Vec<CommandKind>) {
        if self.level == AiLevel::Easy {
            return;
        }
        let (world, me, rules) = (look.world, self.player, look.world.rules);
        let tick = world.tick();
        let vision = world.vision(me);
        let near = |p: Vec2| {
            let seen = world.entities().filter(|e| world.hostile(me, e.owner) && e.hp > 0 && world.sees(me, e));
            let ground = seen.filter(|e| !world.aloft(e));
            ground.min_by_key(|e| (e.pos.distance(p), e.id)).map(|e| e.pos)
        };
        let short = look.spare_power() < 0;
        // Of what a thing can be made into it takes the one it has fewest of; a bunker is for
        // people to fill.
        let next = |u: &Entity| {
            let into = rules.def(u.def).abilities.iter().filter_map(|a| match a.kind {
                AbilityKind::Refit { into, .. } if rules.def(into).garrison == rules.def(u.def).garrison => Some(into),
                _ => None,
            });
            into.min_by_key(|&i| (look.mine.iter().filter(|e| e.def == i).count(), i))
        };
        for u in look.mine.iter().filter(|e| e.is_complete() && e.inside.is_none() && !e.stunned() && e.hp > 0) {
            let abilities = rules.def(u.def).abilities.iter().enumerate();
            let order = abilities
                .filter(|&(slot, a)| {
                    u.ability_at[slot] <= tick
                        && a.needs.is_none_or(|n| world.player(me).upgrades.contains(&n))
                        && world.fit_for(u, a.kind)
                })
                .find_map(|(slot, a)| {
                    let aim = match a.kind {
                        AbilityKind::Plan(_) if u.plan.is_none() => Aim::Here,
                        AbilityKind::Spy { .. } if tick >= self.pace.first_attack => Aim::Here,
                        AbilityKind::Switch if rules.def(u.def).overcharge.is_some() => {
                            let whole = world.max_hp(u) as i64;
                            let (least, on) = if u.switched { (30, short) } else { (70, short) };
                            let run = on && u.hp as i64 * 100 >= whole * least;
                            (run != u.switched).then_some(Aim::Here)?
                        }
                        AbilityKind::Refit { into, .. } if next(u) != Some(into) => return None,
                        AbilityKind::Fit { what: Fitting::Rods { .. }, credits: price, .. }
                            if short && *credits >= price =>
                        {
                            *credits -= price;
                            Aim::Here
                        }
                        AbilityKind::Fit { what: Fitting::Mines { .. } | Fitting::Netting, credits: price, .. }
                            if *credits >= price + 4 * RESERVE =>
                        {
                            *credits -= price;
                            Aim::Here
                        }
                        AbilityKind::Drone { credits: price, .. } | AbilityKind::Refit { credits: price, .. }
                            if *credits >= price + RESERVE =>
                        {
                            *credits -= price;
                            Aim::Here
                        }
                        AbilityKind::Scan { .. } if tick >= self.pace.first_attack => {
                            let known =
                                vision.memory.values().filter(|s| world.hostile(me, Some(s.owner))).map(|s| s.pos);
                            let there = known.min_by_key(|p| (p.distance(look.home), p.x, p.y));
                            let start = || other_starts(world, me, look.home).into_iter().next();
                            Aim::Point(there.or_else(start)?)
                        }
                        AbilityKind::Salvo { range, .. } | AbilityKind::Lay { range, .. } => {
                            Aim::Point(near(u.pos).filter(|p| p.distance(u.pos) <= range + Fx::from_int(10))?)
                        }
                        _ => return None,
                    };
                    Some(CommandKind::Ability { units: vec![u.id], slot: slot as u8, aim })
                });
            out.extend(order);
        }
    }

    /// Planes wait on their stands for a target worth the trip: an intruder at once, else, two
    /// of them together, what is dearest of all it knows of the enemy.
    fn planes(&self, look: &Look, out: &mut Vec<CommandKind>) {
        let (world, me, rules) = (look.world, self.player, look.world.rules);
        let tick = world.tick();
        let ready: Vec<&&Entity> = look
            .mine
            .iter()
            .filter(|e| e.order == Order::Idle)
            .filter(|e| matches!(e.flight.map(|f| f.phase), Some(FlightPhase::Parked { loaded }) if loaded <= tick))
            .collect();
        if ready.is_empty() {
            return;
        }
        let reach = |t: &Entity| ready.iter().filter(|p| hurts(rules.def(p.def), rules.def(t.def)) > 0).count();
        let known = || {
            world
                .entities()
                .filter(|e| world.hostile(me, e.owner) && e.hp > 0 && world.attackable(me, e.id))
                .filter(|e| reach(e) > 0)
        };
        let dear = |e: &&Entity| (rules.def(e.def).cost.credits, std::cmp::Reverse(e.id));
        let intruder = known()
            .filter(|e| rules.def(e.def).is_unit() && strength(world, e) > 0 && near_base(world, look.mine, e.pos))
            .max_by_key(dear);
        let far = || {
            (ready.len() >= 2 && tick >= self.pace.first_attack)
                .then(|| known().filter(|e| rules.def(e.def).is_building() || strength(world, e) > 0).max_by_key(dear))
                .flatten()
        };
        if let Some(target) = intruder.or_else(far) {
            out.push(CommandKind::Attack { units: ready.iter().map(|e| e.id).collect(), target: target.id });
        }
    }

    /// Uses one ready power, if there is something worth it. A skirmish `Easy` has none but its
    /// superweapon.
    fn call_powers(&self, look: &Look, out: &mut Vec<CommandKind>) {
        let (world, me) = (look.world, self.player);
        if world.tick() < self.pace.first_attack {
            return;
        }
        for (slot, power) in world.powers_of(me).into_iter().enumerate() {
            let slot = slot as u8;
            let own = |p: &Power| {
                let launcher = p.requires.is_some_and(|r| world.rules.def(r).role() == Some(BuildingRole::Superweapon));
                launcher || !self.teams
            };
            if let Some(p) = power.filter(|p| own(p) && world.power_wait(me, slot) == Some(0))
                && let Some(at) = self.aim(look, &p)
            {
                out.push(CommandKind::Power { slot, at });
                return;
            }
        }
    }

    /// Where `power` pays most, if it pays at all.
    fn aim(&self, look: &Look, power: &Power) -> Option<Vec2> {
        let (world, me, rules) = (look.world, self.player, look.world.rules);
        let vision = world.vision(me);
        // What it knows of the enemy: units in sight, buildings also from memory; where, and
        // the price of each.
        let units: Vec<(Vec2, i64)> = world
            .entities()
            .filter(|e| world.hostile(me, e.owner) && e.hp > 0 && world.sees(me, e))
            .filter(|e| rules.def(e.def).is_unit() && !world.aloft(e))
            .map(|e| (e.pos, rules.def(e.def).cost.credits))
            .collect();
        let buildings: Vec<(Vec2, i64)> = vision
            .memory
            .values()
            .filter(|s| world.hostile(me, Some(s.owner)))
            .map(|s| (s.pos, rules.def(s.def).cost.credits))
            .collect();
        // What of its own side stands near `p`: a bomb doesn't choose.
        let own = |p: Vec2, radius: Fx| {
            let near = |e: &&Entity| e.pos.distance(p) <= radius && e.hp > 0 && e.inside.is_none() && !world.aloft(e);
            let ours = world.entities().filter(|e| e.owner.is_some_and(|o| !world.hostile(me, Some(o))));
            ours.filter(near).map(|e| rules.def(e.def).cost.credits).sum::<i64>()
        };
        let best = |things: &[(Vec2, i64)], radius: Fx, least: i64, harms: bool| {
            things
                .iter()
                .filter(|t| world.map.contains(t.0) && (power.blind || vision.is_explored(t.0)))
                .map(|&(p, _)| (things.iter().filter(|t| t.0.distance(p) <= radius).map(|t| t.1).sum::<i64>(), p))
                .map(|(w, p)| (if harms { w - own(p, radius) } else { w }, p))
                .filter(|b| b.0 >= least)
                .max_by_key(|&(w, p)| (w, p.x, p.y))
                .map(|b| b.1)
        };
        let mut all: Vec<(Vec2, i64)> = units.iter().chain(&buildings).copied().collect();
        if matches!(power.kind, PowerKind::Volley { origin: Origin::Water, .. }) {
            all.retain(|t| world.water_near(t.0, crate::sea::REACH).is_some());
        }
        let front = other_starts(world, me, look.home).into_iter().min_by_key(|&s| (s.distance(look.home), s.x, s.y));
        // Beside the enemy building with the fewest guns around it, for those who land there.
        let landing = || {
            let (at, _) = buildings.iter().min_by_key(|b| {
                let guns = |p: Vec2| units.iter().filter(|u| u.0.distance(p) < Fx::from_int(40)).count();
                (guns(b.0), std::cmp::Reverse(b.1), b.0.x, b.0.y)
            })?;
            let p = stand_off(*at, Fx::from_int(18), look.home);
            (world.map.walkable(p) && !world.map.terrain_within(p, Fx::from_int(2)) && vision.is_explored(p))
                .then_some(p)
        };
        // Easy lets most chances go by.
        let least = if self.level == AiLevel::Easy { 4_000 } else { 2_000 };
        let weapon = power.requires.is_some_and(|r| rules.def(r).role() == Some(BuildingRole::Superweapon));
        match power.kind {
            PowerKind::Shelling { spread, blast, .. } => {
                let reach = spread.max(blast.radius).max(blast.outer.map_or(Fx::ZERO, |o| o.radius));
                best(if weapon { &buildings } else { &all }, reach, if weapon { 1 } else { least }, true)
            }
            PowerKind::Volley { spread, blast, .. } => {
                let reach = spread.max(blast.radius).max(blast.outer.map_or(Fx::ZERO, |o| o.radius));
                best(if weapon { &buildings } else { &all }, reach, if weapon { 1 } else { least }, true)
            }
            PowerKind::Beam { length, .. } => best(&buildings, length, 1, true),
            PowerKind::Gunship { area, .. } => best(&all, area, least, true),
            PowerKind::Flyby { cargo: Cargo::Bomb(b), spacing, count, .. } => {
                let run = spacing * Fx::from_int(count as i64) / Fx::from_int(3);
                best(&all, b.radius.max(b.cloud_radius).max(run), least, true)
            }
            PowerKind::Flyby { cargo: Cargo::Field(f), .. } => best(&units, f.radius, least, false),
            PowerKind::Flyby { cargo: Cargo::Unit(_), .. } => landing(),
            PowerKind::Ambush { def, .. } if rules.def(def).weapon().is_some() => landing(),
            // The drone looks at what an attack would head for.
            PowerKind::Ambush { .. } => best(&buildings, Fx::from_int(50), 1, false).or(front),
            PowerKind::Flyby { cargo: Cargo::Mines { .. }, .. } => front
                .map(|f| look.home.step_toward(f, Fx::from_int(65)))
                .filter(|&p| vision.is_explored(p) && !near_base(world, look.mine, p)),
            PowerKind::CashHack { .. } => world
                .entities()
                .filter(|e| world.hostile(me, e.owner) && e.hp > 0 && is_supply(rules.def(e.def)) && world.sees(me, e))
                .min_by_key(|e| e.id)
                .map(|e| e.pos),
            PowerKind::Scramble { radius } => {
                let ours: Vec<(Vec2, i64)> =
                    look.mine.iter().filter(|e| strength(world, e) > 0 && !e.scrambled).map(|e| (e.pos, 1)).collect();
                best(&ours, radius, 6, false)
            }
            PowerKind::Field(f) => self.field_target(world, look.mine, f),
            _ => None,
        }
    }
}
