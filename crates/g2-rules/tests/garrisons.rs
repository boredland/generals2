//! Garrisons, through public commands only: infantry enter civilian buildings and transports,
//! fire out of buildings from their edge, can't be shot inside, die with what they are in, and
//! leave it neutral again once out.

mod common;

use common::*;
use g2_rules::ids::*;
use g2_rules::{crater_ridge, rules};
use g2_sim::command::Reject;
use g2_sim::map::House;
use g2_sim::mission::Force;
use g2_sim::{AiLevel, Angle, CommandKind, EntityId, Faction, Fx, MapDef, Order, PlayerId, Vec2, World};

/// Crater Ridge with a town house in the middle.
fn town(sides: [Faction; 2], forces: &[Force]) -> Stage {
    town_of([Fx::from_ratio(27, 10); 2], sides, forces)
}

/// The same, its walls `body` from the middle and turned by 30 degrees.
fn town_of(body: [Fx; 2], sides: [Faction; 2], forces: &[Force]) -> Stage {
    let mut map: MapDef = crater_ridge();
    let facing = Angle::degrees(30);
    map.civilians = vec![House { at: Vec2::from_int(200, 200), radius: Fx::from_int(3), body, facing }];
    let cc = |f| rules().command_center(f);
    let mut all = vec![Force::new(0, cc(sides[0]), 60, 60), Force::new(1, cc(sides[1]), 340, 340)];
    all.extend_from_slice(forces);
    stage_on(map, &sides, &[], all)
}

fn garrison(w: &mut World, who: PlayerId, units: &[EntityId], container: EntityId) {
    assert_eq!(order(w, who, CommandKind::Garrison { units: units.to_vec(), container }), vec![]);
    until(w, 60 * S, "getting in", |w| {
        units.iter().all(|&u| w.entity(u).is_none_or(|e| e.inside.is_some() || e.order == Order::Idle))
    });
}

/// A map's houses are the civilian buildings that fit their footprint best, a thin tower the
/// smallest.
#[test]
fn a_maps_houses_become_buildings_by_size() {
    let r = rules();
    for (radius, def) in
        [(1, SHANTY), (2, SHANTY), (3, TOWN_HOUSE), (4, TOWN_HOUSE), (5, URBAN_BLOCK), (30, URBAN_BLOCK)]
    {
        assert_eq!(r.civilian_for(Fx::from_int(radius)), Some(def), "{radius}");
    }
}

/// A town house holds ten soldiers, and only infantry: an eleventh and a tank are refused. It
/// becomes its occupants' while they are inside and neutral again once they leave.
#[test]
fn infantry_take_a_civilian_building_up_to_its_capacity() {
    let forces = [Force::new(0, EU_RANGER, 180, 180).times(11), Force::new(0, EU_AEGIS, 215, 215)];
    let mut w = town([Faction::Eu, Faction::Gla], &forces).w;
    let (house, tank) = (first(&w, None, TOWN_HOUSE), first(&w, P0, EU_AEGIS));
    let into = CommandKind::Garrison { units: vec![tank], container: house };
    assert_eq!(order(&mut w, P0, into), vec![Reject::CannotGarrison]);
    let squad = all(&w, P0, EU_RANGER);
    garrison(&mut w, P0, &squad, house);
    let inside: Vec<_> = squad.iter().filter(|&&s| w.entity(s).unwrap().inside == Some(house)).copied().collect();
    assert_eq!((inside.len(), w.occupants(house).len()), (10, 10), "ten fit");
    assert_eq!(w.entity(house).unwrap().owner, Some(P0));
    assert_eq!(order(&mut w, P1, CommandKind::Evacuate { container: house }), vec![Reject::NotOwner]);
    assert_eq!(order(&mut w, P0, CommandKind::Evacuate { container: house }), vec![]);
    assert!(w.occupants(house).is_empty());
    assert_eq!(w.entity(house).unwrap().owner, None, "empty again, so neutral");
    for &s in &inside {
        let gap = w.entity(s).unwrap().pos.distance(w.entity(house).unwrap().pos);
        assert!(gap >= rules().def(TOWN_HOUSE).radius, "stepped out at {gap:?}, inside the walls");
    }
}

/// A map's building may be much longer than wide: men get in at its end wall as well as at its
/// side, a tank drives round it and not through its ends, and flamethrowers reach it.
#[test]
fn a_long_house_is_as_long_as_its_walls() {
    let half = [Fx::from_int(3), Fx::from_int(14)];
    let forces = [
        // Off its end, off its side, and a tank beyond the far end.
        Force::new(0, EU_RANGER, 220, 235).times(2),
        Force::new(0, EU_RANGER, 180, 210).times(2),
        Force::new(0, EU_AEGIS, 217, 182),
        Force::new(1, APA_DRAGON, 270, 290).times(4),
    ];
    let mut w = town_of(half, [Faction::Eu, Faction::Apa], &forces).w;
    let (house, tank) = (first(&w, None, TOWN_HOUSE), first(&w, P0, EU_AEGIS));
    let squad = all(&w, P0, EU_RANGER);
    // The end wall lies about there, 12 along the way it faces (30 degrees from +y).
    let end = Vec2::from_int(206, 210);
    order(&mut w, P0, CommandKind::Move { units: vec![tank], target: Vec2::from_int(190, 218) });
    for _ in 0..30 * S {
        run(&mut w, 1);
        let gap = w.entity(tank).unwrap().pos.distance(end);
        assert!(gap > Fx::from_int(3), "the tank is in the house, {gap:?} from its end");
    }
    assert!(w.entity(tank).unwrap().pos.distance(Vec2::from_int(190, 218)) < Fx::from_int(4), "it got round");
    garrison(&mut w, P0, &squad, house);
    assert_eq!(w.occupants(house).len(), 4, "all got in");
    let dragons = all(&w, P1, APA_DRAGON);
    let hp = w.entity(house).unwrap().hp;
    let near = Vec2::from_int(212, 222);
    assert_eq!(order(&mut w, P1, CommandKind::AttackMove { units: dragons, target: near }), vec![]);
    until(&mut w, 60 * S, "the house burns", |w| w.entity(house).is_none_or(|h| h.hp < hp));
}

/// Building beside a long house, its walls count and not a circle: there is room off its side
/// where there is none off its end.
#[test]
fn a_long_house_keeps_only_the_ground_within_its_walls() {
    let half = [Fx::from_int(3), Fx::from_int(14)];
    let w = town_of(half, [Faction::Eu, Faction::Apa], &[]).w;
    let at = w.entity(first(&w, None, TOWN_HOUSE)).unwrap().pos;
    let [wide, long] = rules().def(EU_POWER).body.unwrap();
    let off = half[0] + wide + long;
    let place = |deg| w.check_placement(EU_POWER, at + Angle::degrees(deg).ahead().scale(off), Angle(0));
    assert_eq!([place(30), place(210)], [Err(Reject::InvalidPlacement); 2], "off its ends");
    assert_eq!([place(120), place(300)], [Ok(()); 2], "off its sides");
}

/// Riflemen inside reach their range from the building's edge. They can't be targeted; the
/// building is shot instead.
#[test]
fn a_garrison_fires_from_the_edge_and_cannot_be_targeted() {
    let rifle = rules().def(EU_RANGER).weapon().unwrap().range;
    let edge = rules().def(TOWN_HOUSE).radius;
    // Out of a rifle's reach from the middle, within it from the wall.
    let far = 200 + (edge + rifle).floor_int() - 1;
    let forces = [
        Force::new(0, EU_RANGER, 185, 200),
        Force::new(1, GLA_WORKER, far, 200),
        Force::new(1, GLA_SCORPION, 200, 290),
    ];
    let mut w = town([Faction::Eu, Faction::Gla], &forces).w;
    let (house, squad) = (first(&w, None, TOWN_HOUSE), first(&w, P0, EU_RANGER));
    let (worker, tank) = (first(&w, P1, GLA_WORKER), first(&w, P1, GLA_SCORPION));
    garrison(&mut w, P0, &[squad], house);
    until(&mut w, 30 * S, "the garrison shoots the worker", |w| hit(w, squad, worker));
    order(&mut w, P1, CommandKind::Move { units: vec![tank], target: Vec2::from_int(200, 230) });
    until(&mut w, 60 * S, "the tank is there", |w| w.entity(tank).unwrap().pos.y < Fx::from_int(240));
    let at = CommandKind::Attack { units: vec![tank], target: squad };
    assert_eq!(order(&mut w, P1, at), vec![Reject::CannotAttack]);
    let hp = w.entity(squad).unwrap().hp;
    run(&mut w, 10 * S);
    assert_eq!(w.entity(squad).unwrap().hp, hp, "the soldier inside was hit");
    assert!(w.entity(house).unwrap().hp < rules().def(TOWN_HOUSE).hp, "the tank fired at the house");
}

/// Units inside die with the building.
#[test]
fn a_garrison_dies_with_its_building() {
    let forces = [Force::new(0, GLA_REBEL, 185, 200).times(2), Force::new(1, APA_WARLORD, 200, 290).times(4)];
    let mut w = town([Faction::Gla, Faction::Apa], &forces).w;
    let house = first(&w, None, TOWN_HOUSE);
    let (squad, tanks) = (all(&w, P0, GLA_REBEL), all(&w, P1, APA_WARLORD));
    garrison(&mut w, P0, &squad, house);
    order(&mut w, P1, CommandKind::AttackMove { units: tanks, target: Vec2::from_int(200, 215) });
    until(&mut w, 120 * S, "the house falls", |w| w.entity(house).is_none());
    assert!(squad.iter().all(|&s| w.entity(s).is_none()), "someone survived their building");
}

/// A troop carrier's passengers ride along and get out where it stops.
#[test]
fn an_apc_carries_infantry() {
    let forces = [Force::new(0, EU_APC, 150, 120), Force::new(0, EU_ROCKETS, 140, 110).times(2)];
    let mut w = town([Faction::Eu, Faction::Gla], &forces).w;
    let (apc, squad) = (first(&w, P0, EU_APC), all(&w, P0, EU_ROCKETS));
    garrison(&mut w, P0, &squad, apc);
    assert!(squad.iter().all(|&s| w.entity(s).unwrap().inside == Some(apc)));
    let dest = Vec2::from_int(250, 150);
    walk(&mut w, apc, dest);
    for &s in &squad {
        assert_eq!(w.entity(s).unwrap().pos, w.entity(apc).unwrap().pos, "a passenger was left behind");
    }
    assert_eq!(order(&mut w, P0, CommandKind::Evacuate { container: apc }), vec![]);
    for &s in &squad {
        let e = w.entity(s).unwrap();
        assert!(e.inside.is_none() && e.pos.distance(dest) < Fx::from_int(15));
    }
}

/// A player defeated while holding a civilian building leaves it standing and neutral, and
/// holding one doesn't keep them in.
#[test]
fn a_defeated_players_building_turns_neutral() {
    let mut w = town([Faction::Gla, Faction::Eu], &[Force::new(1, EU_RANGER, 185, 200)]).w;
    let (house, squad) = (first(&w, None, TOWN_HOUSE), first(&w, P1, EU_RANGER));
    garrison(&mut w, P1, &[squad], house);
    assert_eq!(order(&mut w, P1, CommandKind::Surrender), vec![]);
    run(&mut w, 2);
    assert_eq!(w.entity(house).expect("the house was removed with its holder").owner, None);
    assert!(w.occupants(house).is_empty() && w.player(P1).defeated);
}

#[test]
fn matches_with_garrisons_replay_exactly() {
    let mut s = town([Faction::Eu, Faction::Gla], &[Force::new(0, EU_RANGER, 185, 185)]);
    let (house, squad) = (first(&s.w, None, TOWN_HOUSE), first(&s.w, P0, EU_RANGER));
    garrison(&mut s.w, P0, &[squad], house);
    run(&mut s.w, 5 * S);
    assert_eq!(order(&mut s.w, P0, CommandKind::Evacuate { container: house }), vec![]);
    run(&mut s.w, 5 * S);
    assert!(s.replays().commands.iter().any(|c| matches!(c.kind, CommandKind::Garrison { .. })));
}

/// A Hard AI keeps three men with rockets and another in each of its first two cannon turrets, and
/// trains those it lacks, as Zero Hour's does. Easy leaves them empty (and so does Normal, which in a
/// mission plays as Hard).
#[test]
fn hard_mans_its_cannon_turrets() {
    for level in [AiLevel::Easy, AiLevel::Hard] {
        let forces = vec![
            Force::new(1, rules().command_center(Faction::Eu), 60, 60),
            Force::new(1, EU_POWER, 60, 110),
            Force::new(1, EU_BARRACKS, 110, 60),
            Force::new(1, EU_CANNON_TURRET, 110, 110),
            Force::new(1, EU_CANNON_TURRET, 135, 85),
            Force::new(1, EU_CANNON_TURRET, 85, 135),
            // Money comes in: without any, everyone goes out for a last attack.
            Force::new(1, EU_SUPPLY, 100, 75),
            Force::new(1, EU_HARVESTER, 120, 75),
            // An army that can spare them, and some of the men.
            Force::new(1, EU_AEGIS, 150, 110).times(14),
            Force::new(1, EU_ROCKETS, 95, 95).times(2),
            Force::new(0, rules().command_center(Faction::Gla), 340, 340),
        ];
        let mut w = seated(crater_ridge(), &[(Faction::Gla, None), (Faction::Eu, Some(level))], forces).w;
        let turrets = all(&w, P1, EU_CANNON_TURRET);
        let crews = |w: &World| -> Vec<[usize; 2]> {
            let count = |t, def| w.occupants(t).into_iter().filter(|&m| w.entity(m).unwrap().def == def).count();
            turrets.iter().map(|&t| [count(t, EU_ROCKETS), count(t, EU_RANGER)]).collect()
        };
        run(&mut w, 150 * S);
        let want = if level == AiLevel::Hard { [[3, 1], [3, 1], [0, 0]] } else { [[0, 0]; 3] };
        assert_eq!(crews(&w), want, "{level:?}");
        // They stay in there.
        run(&mut w, 60 * S);
        assert_eq!(crews(&w), want, "{level:?}, later");
    }
}
