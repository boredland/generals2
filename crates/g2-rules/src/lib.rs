//! The rules of the four factions (the data files in `data/`, read by `data`), the campaign
//! and the built-in map.
use std::sync::OnceLock;

use g2_sim::defs::Rules;
use g2_sim::{Fx, MapDef, Vec2};

pub mod data;
pub mod missions;

/// Declares each id constant and `KEYS`, every constant's name with its id. The data files
/// name entries by these names in lower case (`EU_CC` is `eu_cc`); loading puts each at its id,
/// so code that names one finds it, and puts what a mod adds after them.
macro_rules! keyed_ids {
    ($ty:ident { $($(#[$doc:meta])* $name:ident = $n:literal,)* }) => {
        $($(#[$doc])* pub const $name: $ty = $ty($n);)*
        /// Every constant above by name, in id order.
        pub const KEYS: &[(&str, $ty)] = &[$((stringify!($name), $name)),*];
    };
}

/// Stable ids into `rules().defs`: loading puts each entry at its id here.
pub mod ids {
    use g2_sim::DefId;
    keyed_ids!(DefId {
        SUPPLY_PILE = 0,
        OIL_WELL = 1,
        EU_CC = 2,
        EU_POWER = 3,
        EU_SUPPLY = 4,
        EU_BARRACKS = 5,
        EU_FACTORY = 6,
        EU_CANNON_TURRET = 7,
        EU_TECH_LAB = 8,
        EU_DROP_ZONE = 9,
        EU_AIRFIELD = 10,
        EU_ROCKET_TURRET = 11,
        EU_ORBITAL_CANNON = 12,
        APA_CC = 13,
        APA_POWER = 14,
        APA_SUPPLY = 15,
        APA_BARRACKS = 16,
        APA_FACTORY = 17,
        APA_GATLING_TURRET = 18,
        APA_TECH_LAB = 19,
        APA_AIRFIELD = 20,
        APA_TOWER = 21,
        APA_NETWORK = 22,
        APA_BUNKER = 23,
        APA_SILO = 24,
        GLA_CC = 25,
        GLA_STASH = 26,
        GLA_BARRACKS = 27,
        GLA_FACTORY = 28,
        GLA_TECH_LAB = 29,
        GLA_BLACK_MARKET = 30,
        GLA_TUNNEL = 31,
        GLA_SNEAK_TUNNEL = 32,
        GLA_ROCKET_SITE = 33,
        GLA_DEMO_TRAP = 34,
        GLA_SCUD = 35,
        GLA_BUS_WRECK = 36,
        EU_DOZER = 37,
        EU_HARVESTER = 38,
        EU_RANGER = 39,
        EU_ROCKETS = 40,
        EU_SNIPER = 41,
        EU_COMMANDO = 42,
        EU_FOX = 43,
        EU_AEGIS = 44,
        EU_HOWITZER = 45,
        EU_APC = 46,
        EU_LASER = 47,
        EU_ASSAULT_APC = 48,
        EU_RAILGUN = 49,
        EU_SENTRY = 50,
        APA_CRANE = 51,
        APA_HARVESTER = 52,
        APA_RED_GUARD = 53,
        APA_TANK_HUNTER = 54,
        APA_SABOTEUR = 55,
        APA_COMMANDO = 56,
        APA_WARLORD = 57,
        APA_HEAVY_TANK = 58,
        APA_GATLING = 59,
        APA_DRAGON = 60,
        APA_THUNDERFIST = 61,
        APA_SHADOW = 62,
        APA_TROOP_CARRIER = 63,
        APA_LISTENING_POST = 64,
        APA_SUNSTORM = 65,
        GLA_WORKER = 66,
        GLA_REBEL = 67,
        GLA_RPG = 68,
        GLA_TERRORIST = 69,
        GLA_MOB = 70,
        GLA_HIJACKER = 71,
        GLA_SABOTEUR = 72,
        GLA_AGENT = 73,
        GLA_TECHNICAL = 74,
        GLA_SCORPION = 75,
        GLA_SHRAPNEL_TANK = 76,
        GLA_ROCKET_BUGGY = 77,
        GLA_MOBILE_CHEMIST = 78,
        GLA_GUN_TRUCK = 79,
        GLA_CYCLE = 80,
        GLA_RADAR_VAN = 81,
        GLA_BATTLE_BUS = 82,
        GLA_BOMB_TRUCK = 83,
        GLA_ARTILLERY = 84,
        EU_LONGBOW = 85,
        EU_FIGHTER = 86,
        EU_STEALTH = 87,
        EU_BOMBER = 88,
        APA_FIGHTER = 89,
        APA_TRANSPORT = 90,
        EU_SPY_DRONE = 91,
        EU_CARGO_PLANE = 92,
        EU_STRIKE_JET = 93,
        EU_GUNSHIP = 94,
        APA_CARGO_PLANE = 95,
        APA_BOMBER = 96,
        GLA_CARGO_PLANE = 97,
        SHANTY = 98,
        TOWN_HOUSE = 99,
        URBAN_BLOCK = 100,
        APA_TRANSPORT_GATLING = 101,
        APA_TRANSPORT_SPEAKER = 102,
        APA_TRANSPORT_BUNKER = 103,
        GLA_BOMB_TRUCK_HE = 104,
        GLA_BOMB_TRUCK_BIO = 105,
        EU_BATTLE_DRONE = 106,
        EU_SCOUT_DRONE = 107,
        EU_HELLFIRE_DRONE = 108,
        APA_HEAVY_TANK_GATLING = 109,
        APA_HEAVY_TANK_SPEAKER = 110,
        APA_HEAVY_TANK_BUNKER = 111,
        AOC_CC = 112,
        AOC_POWER = 113,
        AOC_SUPPLY = 114,
        AOC_BARRACKS = 115,
        AOC_FACTORY = 116,
        AOC_AIRFIELD = 117,
        AOC_TECH_LAB = 118,
        AOC_CROWDFUNDER = 119,
        AOC_PITCHFORK = 120,
        AOC_EAVESDROPPER = 121,
        AOC_POND = 122,
        AOC_TRACTOR = 123,
        AOC_COMBINE = 124,
        AOC_VOLUNTEER = 125,
        AOC_CAN_OPENER = 126,
        AOC_GAMER = 127,
        AOC_FPV = 128,
        AOC_HAND_ME_DOWN = 129,
        AOC_DOORSTOP = 130,
        AOC_TORPEDO = 131,
        AOC_LOANER = 132,
        AOC_BABUSHKA = 133,
        AOC_NEIGHBOUR = 134,
        AOC_BEEKEEPER = 135,
        AOC_DELIVERY = 136,
        AOC_BUDGET_CRUISE = 137,
        AOC_SWATTER = 138,
        AOC_FLAMBOYANT = 139,
        AOC_ATTACK_EMS = 140,
        AOC_BEE = 141,
        AOC_CRUISE_MISSILE = 142,
        AOC_LOOKOUT = 143,
        AOC_RAMP = 144,
        AOC_BATHTUB = 145,
        AOC_DUCK = 146,
        APA_FLAGSHIP = 147,
    });
}

/// Stable ids into `rules().upgrades`.
pub mod upgrades {
    use g2_sim::defs::UpgradeId;
    keyed_ids!(UpgradeId {
        SENTRY_GUN = 0,
        CAPTURE = 1,
    });
}

/// Stable ids into `rules().generals`.
pub mod generals {
    use g2_sim::defs::GeneralId;
    keyed_ids!(GeneralId {
        ZENITH = 0,
        PRISM = 1,
        SKYHAMMER = 2,
        IRON_TIDE = 3,
        TEN_THOUSAND = 4,
        CRITICAL_MASS = 5,
        GREEN_WIND = 6,
        MIRAGE = 7,
        SHORT_FUSE = 8,
        HIVE_MIND = 9,
        LONG_SHOT = 10,
        OPEN_SECRET = 11,
    });
}

static RULES: OnceLock<Result<Rules, data::LoadError>> = OnceLock::new();

/// The rules: the data files embedded in the binary, or `G2_RULES_DIR`'s copies of them
/// (`docs/RULES.md`), read once. A program checks them at startup with `try_rules`; after
/// that this can't fail.
pub fn rules() -> &'static Rules {
    try_rules().unwrap_or_else(|e| panic!("bad rules file: {e}"))
}

/// The rules, or what is wrong with a file `G2_RULES_DIR` gives.
pub fn try_rules() -> Result<&'static Rules, &'static data::LoadError> {
    RULES.get_or_init(|| data::load(rules_dir().as_deref())).as_ref()
}

fn rules_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("G2_RULES_DIR").map(Into::into)
}

/// Original two-player test map: mirrored bases, four supply piles, four oil wells.
pub fn crater_ridge() -> MapDef {
    let v = Vec2::from_int;
    let (near, middle) = (30_000, 45_000);
    MapDef {
        name: "Crater Ridge".to_owned(),
        width: Fx::from_int(400),
        height: Fx::from_int(400),
        spawns: vec![v(80, 80), v(320, 320)],
        supply_piles: vec![(v(130, 60), near), (v(270, 340), near), (v(200, 140), middle), (v(200, 260), middle)],
        oil_wells: vec![(v(60, 150), 3000), (v(340, 250), 3000), (v(120, 280), 5000), (v(280, 120), 5000)],
        terrain: Vec::new(),
        water: Vec::new(),
        decks: Vec::new(),
        civilians: Vec::new(),
        bridges: Vec::new(),
        heights: Default::default(),
        trains: Vec::new(),
    }
}

pub fn map_by_name(name: &str) -> Option<MapDef> {
    (name == "Crater Ridge").then(crater_ridge)
}

#[cfg(test)]
mod tests {
    use g2_sim::defs::{Class, Faction, GeneralId, ScienceId};

    use super::*;
    use crate::ids::*;

    /// All there is to `d` but whose it is.
    fn figures(d: &g2_sim::Def) -> String {
        format!("{:?}", g2_sim::Def { like: None, ..d.clone() })
    }

    #[test]
    fn every_id_constant_names_its_own_entry() {
        let r = rules();
        assert!(ids::KEYS.len() <= r.defs.len());
        for (id, name) in [
            (SUPPLY_PILE, "Supply Pile"),
            (EU_CC, "EU Command Center"),
            (GLA_BUS_WRECK, "GLA Battle Bus Wreck"),
            (EU_DOZER, "EU Bulldozer"),
            (APA_CRANE, "APA Crane"),
            (GLA_WORKER, "GLA Worker"),
            (GLA_CARGO_PLANE, "GLA Cargo Plane"),
            (URBAN_BLOCK, "Urban Block"),
        ] {
            assert_eq!(r.def(id).name, name);
        }
    }

    #[test]
    fn every_faction_has_one_command_center_with_a_constructor() {
        let r = rules();
        for f in Faction::ALL {
            let dozer = r.starting_constructor(f);
            assert_eq!(r.def(dozer).faction, Some(f));
            for &b in r.def(dozer).builds {
                assert_eq!(r.def(b).faction, Some(f), "{} builds a foreign building", r.def(dozer).name);
            }
        }
    }

    #[test]
    fn gla_buildings_neither_supply_nor_draw_power() {
        for d in rules().defs.iter().filter(|d| d.faction == Some(Faction::Gla)) {
            if let Class::Building { power, .. } = d.class {
                assert_eq!(power, 0, "{}", d.name);
            }
        }
    }

    /// Every faction can train something that fires at aircraft, so nothing that flies is out of
    /// every enemy's reach; shells never hit aircraft.
    #[test]
    fn every_faction_has_anti_air() {
        let r = rules();
        for f in Faction::ALL {
            let trained: Vec<_> = r
                .defs
                .iter()
                .filter(|d| d.faction == Some(f) && d.is_building())
                .flat_map(|b| b.produces.iter().map(|&u| r.def(u)))
                .collect();
            assert!(
                trained.iter().any(|d| !d.flies() && d.weapon().is_some_and(|w| w.range_vs(true).is_some())),
                "{f:?} has nothing on the ground that fires at aircraft"
            );
            for w in trained.iter().filter_map(|d| d.weapon().or(d.deploy.map(|x| x.weapon))) {
                assert!(w.shell.is_none() || w.range_vs(true).is_none(), "a shell weapon targets the air");
            }
        }
    }

    /// Three generals a side, each with versions of their own side's defs that are otherwise like
    /// those: made where those are, and named by all that names them.
    #[test]
    fn generals_change_only_their_own_side() {
        let r = rules();
        for f in Faction::ALL {
            assert_eq!(r.generals.iter().filter(|g| g.faction == f).count(), 3, "{f:?}");
        }
        let mut versions = 0;
        for (i, g) in r.generals.iter().enumerate() {
            let me = Some(GeneralId(i as u16));
            assert_eq!(r.find_general(g.name), me);
            for &(base, own) in g.changes {
                versions += 1;
                let (b, o) = (r.def(base), r.def(own));
                assert_eq!(o.faction, Some(g.faction), "{}: {}", g.name, o.name);
                assert_eq!((o.like, r.kind(own), r.own(me, base)), (Some(r.kind(base)), r.kind(base), own));
                assert_eq!(b.radius, o.radius, "{}: placed and drawn at the size of the side's", o.name);
                assert_eq!((b.role(), b.is_unit(), b.flies()), (o.role(), o.is_unit(), o.flies()), "{}", o.name);
                assert!(!g.without.contains(&base), "{} changes and does without {}", g.name, b.name);
                // It differs, and can be had.
                assert_ne!(figures(b), figures(o), "{}: {}", g.name, o.name);
                let made = r.defs.iter().enumerate().filter(|(_, m)| m.faction == Some(g.faction) && m.like.is_none());
                let mut makers = made.map(|(m, _)| r.own(me, g2_sim::DefId(m as u16)));
                let had = makers.any(|m| {
                    let brings = r.def(m).comes_with == Some(base) || r.def(m).payload.is_some_and(|p| p.0 == base);
                    let into = |a: &g2_sim::defs::Ability| matches!(a.kind, g2_sim::defs::AbilityKind::Refit { into, .. } if into == base);
                    r.offers_for(me, m).contains(&own) || brings || r.def(m).abilities.iter().any(into)
                });
                assert!(had, "{}: nothing makes the {}", g.name, o.name);
            }
            for &w in g.without {
                assert_eq!(r.def(w).faction, Some(g.faction));
                assert!(!g.changes.iter().any(|c| c.0 == w));
            }
        }
        assert_eq!(versions, r.defs.len() - ids::KEYS.len());
    }

    /// A general is never left with a science that brings them nothing, nor with a unit, a
    /// building or a power no science or building of theirs leads to.
    #[test]
    fn what_a_general_can_buy_is_of_use() {
        let r = rules();
        let generals = (0..r.generals.len()).map(|i| GeneralId(i as u16));
        let sides = generals.map(|g| (r.general(g).faction, Some(g))).chain(Faction::ALL.map(|f| (f, None)));
        for (f, g) in sides {
            let who = g.map_or(f.name(), |g| r.general(g).name);
            let offered: Vec<g2_sim::DefId> = (0..r.defs.len() as u16)
                .map(g2_sim::DefId)
                .filter(|&m| r.def(m).faction == Some(f) && r.def(m).like.is_none())
                .flat_map(|m| r.offers_for(g, r.own(g, m)))
                .collect();
            let powers = r.support_powers(f, g);
            let open = |s: ScienceId| r.science_open(s, f, g);
            for s in (0..r.sciences.len() as u16).map(ScienceId).filter(|&s| open(s)) {
                let sc = r.science(s);
                let of_use = powers.iter().any(|p| p.science == Some(s) || p.levels.iter().any(|l| l.0 == s))
                    || offered.iter().any(|&d| r.def(d).science == Some(s) || r.names(sc.trains, d))
                    || sc.bounty > 0;
                assert!(of_use, "{who} has no use for {}", sc.name);
                assert!(
                    sc.after.is_none_or(|a| open(a) && r.science_rank(a, g) <= r.science_rank(s, g)),
                    "{}",
                    sc.name
                );
            }
            for &d in &offered {
                let d = r.def(d);
                assert!(d.science.is_none_or(open), "{who} can never have the {}", d.name);
                for group in d.needs {
                    assert!(offered.iter().any(|&o| r.names(group, o)), "{who} can never have the {}", d.name);
                }
            }
            for p in &powers {
                assert!(p.science.is_none_or(open), "{who} can never have {}", p.name);
                assert!(p.requires.is_none_or(|b| offered.iter().any(|&o| r.kind(o) == b)), "{who}: {}", p.name);
            }
            let mut names: Vec<&str> = powers.iter().map(|p| p.name).collect();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), powers.len(), "{who} has a power twice");
            assert!(powers.len() <= 9, "{who}: a power a key, F1 to F9");
        }
    }
}
