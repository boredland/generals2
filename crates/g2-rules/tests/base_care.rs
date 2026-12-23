//! Selling buildings and repairing: constructors mend buildings, units mend at the building
//! that trains them.

use g2_rules::ids::*;
use g2_rules::{crater_ridge, rules};
use g2_sim::world::{Event, INPUT_DELAY, SELL_PERCENT};
use g2_sim::{
    CommandKind, DefId, EntityId, Faction, MatchSetup, Order, PlayerId, PlayerSetup, Reject, Replay, Vec2, World,
    record, verify_replay,
};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn setup(faction: Faction) -> MatchSetup {
    let player = |faction| PlayerSetup {
        faction,
        starting_credits: 20_000,
        ai: None,
        general: None,
        perks: Vec::new(),
        rank: 1,
        team: 0,
    };
    MatchSetup { map: crater_ridge(), seed: 1, players: vec![player(faction), player(Faction::Eu)] }
}

fn first(w: &World, owner: PlayerId, def: DefId) -> EntityId {
    w.entities().find(|e| e.owner == Some(owner) && e.def == def).expect("an entity of that def").id
}

/// Issues a command and steps until it has been applied; returns its rejections.
fn order(w: &mut World, player: PlayerId, kind: CommandKind) -> Vec<Reject> {
    w.submit(player, kind);
    let mut out = Vec::new();
    for _ in 0..=INPUT_DELAY {
        w.step();
        out.extend(w.events().iter().filter_map(|e| match e {
            Event::Rejected { reason, .. } => Some(*reason),
            _ => None,
        }));
    }
    out
}

/// Builds `def` for `who` with an idle constructor and runs until it stands.
fn build(w: &mut World, who: PlayerId, ctor: DefId, def: DefId, pos: Vec2) -> EntityId {
    let free = |e: &g2_sim::Entity| e.owner == Some(who) && e.def == ctor && e.order == Order::Idle;
    let builder = w.entities().find(|e| free(e)).expect("an idle constructor").id;
    assert_eq!(order(w, who, CommandKind::Build { builder, def, pos }), vec![]);
    let site = w.entities().find(|e| e.owner == Some(who) && e.def == def && !e.is_complete()).unwrap().id;
    until(w, 20_000, |w| w.entity(site).unwrap().is_complete());
    site
}

/// Trains a `def` at `producer` and returns it.
fn train(w: &mut World, who: PlayerId, producer: EntityId, def: DefId) -> EntityId {
    let old: Vec<_> = w.entities().filter(|e| e.def == def).map(|e| e.id).collect();
    let new = |w: &World| w.entities().find(|e| e.def == def && !old.contains(&e.id)).map(|e| e.id);
    assert_eq!(order(w, who, CommandKind::Train { producer, def }), vec![]);
    until(w, 5_000, |w| new(w).is_some());
    new(w).unwrap()
}

fn until(w: &mut World, limit: u32, done: impl Fn(&World) -> bool) -> u32 {
    for t in 0..limit {
        if done(w) {
            return t;
        }
        w.step();
    }
    panic!("not within {limit} ticks");
}

/// P1 (the EU) builds a tank, drives it up to `target`, shoots that below `hp` and drives
/// off home.
fn wound(w: &mut World, target: EntityId, hp: i32) {
    let home = w.entity(first(w, P1, EU_CC)).unwrap().pos;
    let factory = build(w, P1, EU_DOZER, EU_FACTORY, home + Vec2::from_int(-30, -30));
    let tank = train(w, P1, factory, EU_AEGIS);
    let at = w.entity(target).unwrap().pos;
    order(w, P1, CommandKind::Move { units: vec![tank], target: at + Vec2::from_int(25, 25) });
    until(w, 3_000, |w| w.sees(P1, w.entity(target).unwrap()));
    assert_eq!(order(w, P1, CommandKind::Attack { units: vec![tank], target }), vec![]);
    until(w, 5_000, |w| w.entity(target).unwrap().hp < hp);
    order(w, P1, CommandKind::Move { units: vec![tank], target: home });
    for _ in 0..450 {
        w.step();
    }
}

#[test]
fn a_sold_building_pays_half_and_refunds_its_queue() {
    let mut w = World::new(&setup(Faction::Eu), rules());
    let barracks = build(&mut w, P0, EU_DOZER, EU_BARRACKS, Vec2::from_int(110, 80));
    let harvesters: Vec<_> = w.entities().filter(|e| e.def == EU_HARVESTER).map(|e| e.id).collect();
    w.submit(P0, CommandKind::Stop { units: harvesters });
    for _ in 0..5 {
        w.step();
    }
    let (credits, price) = (w.player(P0).credits, w.cost_for(P0, EU_BARRACKS).credits);
    order(&mut w, P0, CommandKind::Train { producer: barracks, def: EU_RECON });
    assert_eq!(order(&mut w, P1, CommandKind::Sell { building: barracks }), vec![Reject::NotOwner]);
    assert_eq!(order(&mut w, P0, CommandKind::Sell { building: barracks }), vec![]);
    assert!(w.entity(barracks).is_none(), "it goes at once");
    assert_eq!(w.player(P0).credits, credits + price * SELL_PERCENT / 100, "half its price, the squad in full");
    assert_eq!(order(&mut w, P0, CommandKind::Sell { building: barracks }), vec![Reject::NoSuchEntity]);
}

#[test]
fn foundations_and_units_cannot_be_sold() {
    let mut w = World::new(&setup(Faction::Eu), rules());
    let dozer = first(&w, P0, EU_DOZER);
    assert_eq!(order(&mut w, P0, CommandKind::Sell { building: dozer }), vec![Reject::CannotSell]);
    order(&mut w, P0, CommandKind::Build { builder: dozer, def: EU_BARRACKS, pos: Vec2::from_int(110, 80) });
    let site = first(&w, P0, EU_BARRACKS);
    assert_eq!(order(&mut w, P0, CommandKind::Sell { building: site }), vec![Reject::CannotSell]);
    assert!(w.entity(site).is_some());
}

/// Everyone inside a sold tunnel steps out, unless another tunnel of the network stands.
#[test]
fn selling_a_tunnel_lets_its_infantry_out() {
    let mut w = World::new(&setup(Faction::Gla), rules());
    let a = build(&mut w, P0, GLA_WORKER, GLA_TUNNEL, Vec2::from_int(110, 70));
    let b = build(&mut w, P0, GLA_WORKER, GLA_TUNNEL, Vec2::from_int(200, 190));
    let barracks = build(&mut w, P0, GLA_WORKER, GLA_BARRACKS, Vec2::from_int(110, 110));
    let squad = train(&mut w, P0, barracks, GLA_RABBLE);
    order(&mut w, P0, CommandKind::Garrison { units: vec![squad], container: a });
    until(&mut w, 600, |w| w.entity(squad).unwrap().inside == Some(a));
    order(&mut w, P0, CommandKind::Sell { building: a });
    assert_eq!(w.entity(squad).unwrap().inside, Some(b), "still in the network");
    order(&mut w, P0, CommandKind::Sell { building: b });
    let e = w.entity(squad).expect("the squad lives");
    assert!(e.inside.is_none() && e.hp > 0);
}

/// A dozer mends a building at 2% of its hit points a second, two no faster than one, and
/// stops when it is whole; a whole building needs no one.
#[test]
fn a_constructor_mends_a_damaged_building() {
    let mut w = World::new(&setup(Faction::Eu), rules());
    let cc = first(&w, P0, EU_CC);
    let dozer = first(&w, P0, EU_DOZER);
    let whole = CommandKind::Repair { units: vec![dozer], target: cc };
    assert_eq!(order(&mut w, P0, whole.clone()), vec![Reject::CannotRepair]);
    let max = w.max_hp(w.entity(cc).unwrap());
    wound(&mut w, cc, max / 2);
    let helper = train(&mut w, P0, cc, EU_DOZER);
    order(&mut w, P0, CommandKind::Repair { units: vec![dozer, helper], target: cc });
    until(&mut w, 600, |w| {
        [dozer, helper].iter().all(|&d| {
            let gap = w.entity(d).unwrap().pos.distance(w.entity(cc).unwrap().pos);
            gap <= rules().def(EU_CC).radius + rules().def(EU_DOZER).radius + g2_sim::Fx::ONE
        })
    });
    let before = w.entity(cc).unwrap().hp;
    for _ in 0..300 {
        w.step();
    }
    assert_eq!(w.entity(cc).unwrap().hp - before, 10 * (max * 2 / 100), "ten seconds at 2%, one dozer's worth");
    until(&mut w, 1_500, |w| w.entity(cc).unwrap().hp == max);
    w.step();
    assert_eq!(w.entity(dozer).unwrap().order, Order::Idle, "done");
}

/// A damaged tank mends in about 5 s at a war factory, and nowhere else.
#[test]
fn a_tank_mends_at_the_war_factory() {
    let mut w = World::new(&setup(Faction::Eu), rules());
    let barracks = build(&mut w, P0, EU_DOZER, EU_BARRACKS, Vec2::from_int(110, 80));
    let factory = build(&mut w, P0, EU_DOZER, EU_FACTORY, Vec2::from_int(110, 120));
    let tank = train(&mut w, P0, factory, EU_AEGIS);
    let max = w.max_hp(w.entity(tank).unwrap());
    wound(&mut w, tank, max / 2);
    let at = |target| CommandKind::Repair { units: vec![tank], target };
    assert_eq!(order(&mut w, P0, at(barracks)), vec![Reject::CannotRepair]);
    assert_eq!(order(&mut w, P0, at(factory)), vec![]);
    let took = until(&mut w, 900, |w| w.entity(tank).unwrap().hp == max);
    assert!(took >= 60, "over a few seconds, not at once: {took} ticks");
    for _ in 0..3 {
        w.step();
    }
    assert!(!matches!(w.entity(tank).unwrap().order, Order::Repair { .. }), "done");
}

/// Both commands survive the replay file and replay to the same state.
#[test]
fn sales_and_repairs_replay_exactly() {
    let s = setup(Faction::Eu);
    let w = World::new(&s, rules());
    let (cc, dozer) = (first(&w, P0, EU_CC), first(&w, P0, EU_DOZER));
    let supply = first(&w, P0, EU_SUPPLY);
    let (end, replay) = record(w, &s, 300, |w| match w.tick() {
        10 => {
            w.submit(P0, CommandKind::Repair { units: vec![dozer], target: cc });
        }
        60 => {
            w.submit(P0, CommandKind::Sell { building: supply });
        }
        _ => {}
    });
    assert!(end.entity(supply).is_none());
    let decoded = Replay::decode(&replay.encode()).unwrap();
    assert_eq!(decoded, replay);
    assert_eq!(verify_replay(&decoded, s.map.clone(), rules()), Ok(end.state_hash()));
}
