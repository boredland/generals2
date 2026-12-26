//! Sculpted models: vehicles and buildings shaped by code out of bevelled plates, turned
//! shapes and track links, instead of the plain boxes and cylinders of `models.rs`. Each is
//! our own design, drawn from the roles and the general look in docs/STYLE.md, never from a
//! model or texture of EA's.
//!
//! `Clay` collects the solids of one model. When it is done, everything that moves together and
//! is made of the same stuff becomes one mesh (a `Piece`), so a tank with hundreds of details
//! is about a dozen draws. What textures can't know is baked into the vertex colours: paint
//! worn to metal along edges, dust low down and on top, and the shade in corners and under
//! overhangs, which also stands in for ambient occlusion where the browser has none.

mod aircraft;
mod aoc;
mod aoc_buildings;
mod aoc_vehicles;
mod apa_buildings;
mod apa_vehicles;
mod boats;
mod eu_buildings;
mod eu_vehicles;
mod factory;
mod gla_buildings;
mod gla_vehicles;
mod infantry;
mod kit;
mod neutral;
mod outfits;
mod own;
pub mod site;
mod snow;
mod support;
mod tanks;
mod town;
mod yard;

use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

use bevy::asset::RenderAssetUsages;
use bevy::math::Affine3A;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use g2_sim::Faction;

use crate::models::{Limb, Motion, Part, Prim, Slot};
use crate::surface::{TILE, TREAD_PHASES};
pub(crate) use eu_buildings::CANNON_WALKWAY;

/// A sculpted model: the def it stands for, the def's radius at which it is drawn as large as it
/// was shaped (it is scaled to any other), and what shapes it. These set the sizes against each
/// other, after the boxes Zero Hour gives its units and buildings (`Def::hull`, STYLE.md): a tank
/// is as wide as its box, whatever its barrel reaches; other vehicles and buildings cover as much
/// ground, a building at most twice its radius a side; people stand 12 of Zero Hour's units tall.
struct Model {
    name: &'static str,
    radius: f32,
    /// Half its length and depth and its height, for one that is stretched to any box (`parts_in`).
    /// Those of `town` stand for no def.
    body: Option<[f32; 3]>,
    shape: fn(&mut Clay) -> Finish,
}

const fn model(name: &'static str, radius: f32, shape: fn(&mut Clay) -> Finish) -> Model {
    Model { name, radius, body: None, shape }
}

/// A model for the box `body`, its front on one of the long sides.
const fn boxed(name: &'static str, radius: f32, body: [f32; 3], shape: fn(&mut Clay) -> Finish) -> Model {
    Model { name, radius, body: Some(body), shape }
}

const fn house(name: &'static str, body: [f32; 3], shape: fn(&mut Clay) -> Finish) -> Model {
    // The largest of them, seldom more than one on a map, may have more in them.
    boxed(name, if body[0] > 6.5 { 6.0 } else { 5.0 }, body, shape)
}

/// The Gamer's drone on a fibre: what `AOC FPV Drone` looks like once that is researched.
pub const WIRED_FPV: &str = "AOC FPV Drone (Fibre)";

/// In the order of the stored shade (`SHADE`); a part names its model by its place here.
static MODELS: [Model; 217] = [
    model("EU Aegis Tank", 4.04, tanks::aegis),
    model("APA Warlord Tank", 4.67, tanks::warlord),
    model("GLA Scorpion Tank", 4.45, tanks::scorpion),
    model("EU War Factory", 9.13, factory::eu_war_factory),
    model("EU Bulldozer", 3.73, eu_vehicles::bulldozer),
    model("EU Harvester", 3.5, eu_vehicles::harvester),
    model("EU Fox LRV", 2.5, eu_vehicles::fox),
    model("EU Howitzer", 3.69, eu_vehicles::howitzer),
    model("APA Crane", 3.0, apa_vehicles::crane),
    model("APA Harvester", 3.46, apa_vehicles::harvester),
    model("APA Heavy Tank", 5.12, apa_vehicles::heavy_tank),
    model("APA Dragon Tank", 3.96, apa_vehicles::dragon),
    model("APA Thunderfist", 4.14, apa_vehicles::thunderfist),
    model("APA Gatling Tank", 3.96, apa_vehicles::gatling),
    model("GLA Technical", 2.76, gla_vehicles::technical),
    model("GLA Shrapnel Tank", 3.89, gla_vehicles::shrapnel_tank),
    model("GLA Rocket Buggy", 2.75, gla_vehicles::buggy),
    model("GLA Mobile Chemist", 2.75, gla_vehicles::chemist),
    model("GLA Gun Truck", 3.0, gla_vehicles::gun_truck),
    model("GLA Combat Cycle", 1.98, gla_vehicles::cycle),
    model("EU Recon Trooper", 1.5, infantry::recon_trooper),
    model("EU Rocket Trooper", 1.5, infantry::rocket_trooper),
    model("EU Sniper", 1.5, infantry::sniper),
    model("APA Red Guard", 1.5, infantry::red_guard),
    model("APA Tank Hunter", 1.5, infantry::tank_hunter),
    model("GLA Worker", 1.5, infantry::worker),
    model("GLA Rebel", 1.5, infantry::rebel),
    model("GLA RPG Trooper", 1.5, infantry::rpg),
    model("EU Command Center", 9.59, eu_buildings::command_center),
    model("EU Power Plant", 4.24, eu_buildings::power_plant),
    model("EU Supply Center", 7.09, eu_buildings::supply_center),
    model("EU Barracks", 7.78, eu_buildings::barracks),
    model("EU Cannon Turret", 4.64, eu_buildings::cannon_turret),
    model("EU Tech Lab", 8.39, eu_buildings::tech_lab),
    model("EU Supply Drop Zone", 4.43, eu_buildings::drop_zone),
    model("APA Command Center", 9.59, apa_buildings::command_center),
    model("APA Power Plant", 4.89, apa_buildings::power_plant),
    model("APA Supply Center", 7.78, apa_buildings::supply_center),
    model("APA Barracks", 6.64, apa_buildings::barracks),
    model("APA War Factory", 9.41, apa_buildings::war_factory),
    model("APA Gatling Turret", 2.86, apa_buildings::gatling_turret),
    model("APA Tech Lab", 7.19, apa_buildings::tech_lab),
    model("GLA Command Center", 9.4, gla_buildings::command_center),
    model("GLA Supply Stash", 5.68, gla_buildings::stash),
    model("GLA Barracks", 7.48, gla_buildings::barracks),
    model("GLA War Factory", 8.01, gla_buildings::war_factory),
    model("GLA Tech Lab", 8.01, gla_buildings::tech_lab),
    model("GLA Black Market", 5.52, gla_buildings::black_market),
    model("EU APC", 2.94, eu_vehicles::apc),
    model("EU Heavy Assault Laser", 3.86, eu_vehicles::laser),
    model("EU Assault APC", 3.5, eu_vehicles::assault_apc),
    model("EU Railgun Tank", 3.86, eu_vehicles::railgun),
    model("EU Sentry Drone", 2.44, eu_vehicles::sentry),
    model("APA Shadow Tank", 3.96, apa_vehicles::shadow),
    model("APA Troop Carrier", 3.75, apa_vehicles::troop_carrier),
    model("APA Listening Post", 3.75, apa_vehicles::listening_post),
    model("APA Sunstorm", 5.96, apa_vehicles::sunstorm),
    model("GLA Radar Van", 3.65, gla_vehicles::radar_van),
    model("GLA Battle Bus", 4.53, gla_vehicles::battle_bus),
    model("GLA Bomb Truck", 3.31, gla_vehicles::bomb_truck),
    model("GLA Rocket Artillery", 3.43, gla_vehicles::artillery),
    model("GLA Battle Bus Wreck", 4.53, gla_vehicles::bus_wreck),
    model("EU Commando", 1.52, infantry::eu_commando),
    model("APA Saboteur", 1.75, infantry::apa_saboteur),
    model("APA Commando", 1.5, infantry::apa_commando),
    model("GLA Terrorist", 1.53, infantry::terrorist),
    model("GLA Angry Mob", 3.0, infantry::mob),
    model("GLA Hijacker", 1.53, infantry::hijacker),
    model("GLA Saboteur", 1.55, infantry::gla_saboteur),
    model("GLA Agent", 1.53, infantry::gla_agent),
    model("EU Airfield", 16.07, eu_buildings::airfield),
    model("EU Rocket Turret", 2.86, eu_buildings::rocket_turret),
    model("EU Orbital Cannon", 8.4, eu_buildings::orbital_cannon),
    model("APA Airfield", 14.29, apa_buildings::airfield),
    model("APA Propaganda Tower", 1.43, apa_buildings::tower),
    model("APA Network Center", 8.19, apa_buildings::network),
    model("APA Bunker", 3.57, apa_buildings::bunker),
    model("APA Nuclear Silo", 9.29, apa_buildings::silo),
    model("GLA Tunnel Network", 3.83, gla_buildings::tunnel),
    model("GLA Rocket Site", 5.62, gla_buildings::rocket_site),
    model("GLA Demo Trap", 1.07, gla_buildings::demo_trap),
    model("GLA Scud Storm", 10.1, gla_buildings::scud_storm),
    model("EU Longbow", 3.5, aircraft::longbow),
    model("EU Fighter", 2.5, aircraft::eu_fighter),
    model("EU Stealth Helicopter", 2.5, aircraft::eu_stealth),
    model("EU Bomber", 2.5, aircraft::eu_bomber),
    model("APA Fighter", 2.5, aircraft::apa_fighter),
    model("APA Air Transport", 6.0, aircraft::apa_transport),
    model("Supply Pile", 4.0, neutral::supply_pile),
    model("Oil Well", 5.0, neutral::oil_well),
    boxed("Shanty", 2.0, [2.05, 1.8, 2.9], neutral::shanty),
    boxed("Town House", 3.0, [2.6, 2.25, 7.1], neutral::town_house),
    boxed("Urban Block", 5.0, [3.9, 3.5, 9.9], neutral::urban_block),
    model("APA Bomber", 2.5, aircraft::apa_bomber),
    model("EU Spy Drone", 2.5, support::spy_drone),
    model("EU Cargo Plane", 6.0, support::eu_cargo),
    model("EU Strike Jet", 3.0, support::eu_strike_jet),
    model("EU Gunship", 6.0, support::eu_gunship),
    model("APA Cargo Plane", 6.0, support::apa_cargo),
    model("GLA Cargo Plane", 6.0, support::gla_cargo),
    model("GLA Sneak Tunnel", 4.46, support::sneak_tunnel),
    model("EU Pulse Turret", 2.86, own::pulse_turret),
    model("EU Laser Tank", 4.04, own::laser_tank),
    model("EU Laser Turret", 2.86, own::laser_turret),
    model("EU Storm Fighter", 2.5, own::storm_fighter),
    model("APA Colossus Tank", 5.22, own::colossus),
    model("APA Minigunner", 1.5, infantry::minigunner),
    model("APA Assault Carrier", 4.45, own::assault_carrier),
    model("APA Stronghold", 3.57, own::stronghold),
    model("APA Breeder Reactor", 4.89, own::breeder_reactor),
    model("APA Fission Tank", 4.67, own::fission_tank),
    model("GLA Toxin Rebel", 1.5, infantry::toxin_rebel),
    model("GLA Toxin Tank", 4.45, own::toxin_tank),
    model("GLA Phantom", 1.5, infantry::phantom),
    model("GLA Blast Trap", 1.07, own::blast_trap),
    model("EU Battle Drone", 1.79, outfits::battle_drone),
    model("EU Scout Drone", 1.79, outfits::scout_drone),
    model("EU Hellfire Drone", 1.79, outfits::hellfire_drone),
    model("APA Heavy Tank (Gatling)", 5.12, outfits::heavy_gatling),
    model("APA Heavy Tank (Speaker)", 5.12, outfits::heavy_speaker),
    model("APA Heavy Tank (Bunker)", 5.12, outfits::heavy_bunker),
    model("APA Colossus Tank (Gatling)", 5.22, outfits::colossus_gatling),
    model("APA Air Transport (Gatling)", 6.0, outfits::transport_gatling),
    model("APA Air Transport (Speaker)", 6.0, outfits::transport_speaker),
    model("APA Air Transport (Bunker)", 6.0, outfits::transport_bunker),
    model("GLA Bomb Truck (High Explosive)", 3.34, outfits::bomb_truck_he),
    model("GLA Bomb Truck (Bio)", 3.31, outfits::bomb_truck_bio),
    model("AOC Gamer", 1.62, infantry::gamer),
    model("AOC Pro Gamer", 1.62, infantry::pro_gamer),
    model("AOC FPV Drone", 1.79, aoc::fpv),
    model("AOC Babushka", 3.0, aoc::babushka),
    model("AOC Great-Babushka", 3.0, aoc::great_babushka),
    model("AOC Hand-Me-Down", 3.5, aoc::hand_me_down),
    model("AOC Garage", 9.0, aoc::garage),
    model("AOC Tractor", 3.0, aoc_vehicles::tractor),
    model("AOC Combine", 3.25, aoc_vehicles::combine),
    model("AOC Volunteer", 1.5, infantry::volunteer),
    model("AOC Passer-By", 1.5, infantry::passer_by),
    model("AOC Can Opener", 1.5, infantry::can_opener),
    model("AOC Nosy Neighbour", 1.55, infantry::neighbour),
    model("AOC Beekeeper", 1.56, infantry::beekeeper),
    model("AOC Doorstop", 2.25, aoc_vehicles::doorstop),
    model("AOC Dry-Dock Torpedo", 2.25, aoc_vehicles::torpedo),
    model("AOC Swatter", 1.79, aoc_vehicles::swatter),
    model("AOC Special Delivery", 3.5, aoc_vehicles::delivery),
    model("AOC Budget Cruise", 3.5, aoc_vehicles::budget_cruise),
    model("AOC Two-for-One Cruise", 3.5, aoc_vehicles::two_for_one),
    model("AOC Flamboyant", 2.5, aoc_vehicles::flamboyant),
    model("AOC Dugout", 10.7, aoc_buildings::dugout),
    model("AOC Generator", 4.64, aoc_buildings::generator),
    model("AOC Post Office", 7.86, aoc_buildings::post_office),
    model("AOC Internet Cafe", 8.57, aoc_buildings::cafe),
    model("AOC Drone Meadow", 12.5, aoc_buildings::meadow),
    model("AOC Think Shed", 9.29, aoc_buildings::think_shed),
    model("AOC Crowdfunder", 6.25, aoc_buildings::crowdfunder),
    model("AOC Pitchfork", 2.86, aoc_buildings::pitchfork),
    model("AOC Eavesdropper", 1.9, aoc_buildings::eavesdropper),
    model("AOC Garden Gnome", 1.9, aoc_buildings::garden_gnome),
    model("AOC Flamingo Pond", 9.29, aoc_buildings::pond),
    model("AOC Paddling Pool", 9.29, aoc_buildings::paddling_pool),
    model("AOC Loaner", 3.5, aoc_vehicles::loaner),
    model("AOC Attack 'Ems", 2.5, aoc_vehicles::attack_ems),
    model("AOC Bee", 0.75, aoc::bee),
    model("AOC Cruise Missile", 1.25, aoc_vehicles::cruise_missile),
    model("AOC Lookout", 1.4, aoc::lookout),
    model("AOC Boat Ramp", 9.0, boats::ramp),
    model("AOC Bathtub", 3.5, boats::bathtub),
    model("AOC Rubber Duck", 2.25, boats::duck),
    model("APA Flagship", 10.0, boats::flagship),
    model(WIRED_FPV, 1.79, aoc::fpv_wired),
    // What stands for no def but for a building of a map's own.
    house("Timbered House", [4.20, 2.70, 8.30], town::timbered),
    house("Plastered House", [4.20, 2.70, 8.30], town::plastered),
    house("Inn", [4.20, 2.70, 8.30], town::inn),
    house("Chalet", [5.05, 3.60, 6.80], town::chalet),
    house("Barn", [4.40, 3.50, 4.40], town::barn),
    house("Windmill", [4.40, 2.50, 8.00], town::windmill),
    house("Ministry", [7.80, 4.90, 9.00], town::ministry),
    house("Town Hall", [7.80, 4.90, 12.00], town::town_hall),
    house("Flats", [6.00, 3.10, 9.20], town::flats),
    house("High-Rise", [5.00, 4.20, 15.60], town::high_rise),
    house("Offices", [7.00, 6.00, 17.20], town::offices),
    house("Shop House", [3.35, 2.70, 8.20], town::shop_house_red),
    house("Corner Shop", [3.35, 2.70, 8.20], town::shop_house_blue),
    house("Store", [5.00, 4.35, 4.80], town::store),
    house("Temple", [5.20, 3.85, 7.50], town::temple),
    house("Tea House", [4.00, 3.20, 8.30], town::tea_house),
    house("Rampart", [6.00, 2.75, 5.20], town::rampart),
    house("Bazaar House", [3.35, 3.40, 7.60], town::bazaar_ochre),
    house("Merchant's House", [3.35, 3.40, 7.60], town::bazaar_white),
    house("Courtyard House", [4.25, 3.55, 4.40], town::courtyard_ochre),
    house("Yard House", [4.25, 3.55, 4.40], town::courtyard_white),
    house("Tenement", [5.10, 3.30, 11.50], town::tenement),
    house("Domed Hall", [6.80, 5.00, 8.20], town::domed_hall),
    house("Minaret", [1.40, 1.40, 12.80], town::minaret),
    house("Guard Tower", [1.85, 1.75, 7.90], town::guard_tower),
    house("Warehouse", [5.80, 4.50, 5.50], town::warehouse),
    house("Hangar", [4.60, 3.50, 3.90], town::hangar),
    house("Bunker", [3.20, 2.90, 2.40], town::bunker),
    house("Tent", [2.80, 2.30, 2.40], town::tent),
    house("Grass Hut", [2.20, 2.00, 3.70], town::grass_hut),
    house("Outhouse", [0.80, 0.80, 2.50], town::outhouse),
    house("Filling Station", [5.80, 5.30, 4.40], town::filling_station),
    house("Refinery", [9.40, 9.40, 8.40], town::refinery),
    house("Red Container", [4.80, 1.30, 2.50], town::freight_red),
    house("Blue Container", [4.80, 1.30, 2.50], town::freight_blue),
    house("Green Container", [4.80, 1.30, 2.50], town::freight_green),
    house("Gantry Crane", [4.20, 2.50, 8.50], town::gantry),
    house("Water Tower", [2.25, 2.25, 7.20], town::water_tower),
    house("Gas Tanks", [4.10, 2.40, 3.40], town::gas_tanks),
    house("Oil Tank", [5.80, 5.80, 7.20], town::oil_tank),
    house("Goods Wagon", [4.85, 1.25, 3.70], town::wagon),
    house("Tank Wagon", [4.85, 1.25, 3.60], town::tank_wagon),
    house("Coal Wagon", [4.85, 1.25, 3.00], town::coal_wagon),
    house("Locomotive", [4.95, 1.25, 3.80], town::locomotive),
    house("Tunnel Mouth", [4.70, 2.60, 5.80], town::tunnel_mouth),
    house("Flat Wagon", [4.85, 1.25, 2.60], town::flat_wagon),
    house("Brake Van", [4.85, 1.25, 3.70], town::brake_van),
];

/// A model shaped twice: as it is seen close by, and from far off with its small fittings left
/// out. `far` matches `near` piece by piece.
struct Built {
    near: Vec<Piece>,
    far: Vec<Shape>,
}

/// How much sky every vertex of every model sees, worked out beforehand (it takes a second or
/// so a model): for each model's near and far shapes in turn a count and that many bytes. Write
/// it anew after changing a model: `G2_BAKE=1 cargo test --release -p g2-client shade`.
static SHADE: &[u8] = include_bytes!("sculpt/shade.bin");

/// The stored shade of `model`'s near or far shape.
fn stored(model: usize, far: bool) -> Option<&'static [u8]> {
    let mut rest = SHADE;
    for _ in 0..model * 2 + far as usize {
        let (n, tail) = rest.split_first_chunk::<4>()?;
        rest = tail.get(u32::from_le_bytes(*n) as usize..)?;
    }
    let (n, tail) = rest.split_first_chunk::<4>()?;
    tail.get(..u32::from_le_bytes(*n) as usize)
}

impl Model {
    /// Its pieces, shaded from `stored` if that fits, and the shade they were given.
    fn cast(&self, far: bool, stored: Option<&[u8]>) -> (Vec<(usize, Piece)>, Vec<u8>) {
        let mut clay = Clay::new(far);
        let fin = (self.shape)(&mut clay);
        clay.finish(&fin, stored)
    }
}

/// Model `k`, near or far, shaded from the store.
fn cast(k: usize, far: bool) -> Vec<(usize, Piece)> {
    let stored = stored(k, far);
    let (pieces, cast) = MODELS[k].cast(far, stored);
    // A stale store is no use: every count after the first difference is off.
    if stored.is_some_and(|s| s.len() == cast.len()) { pieces } else { MODELS[k].cast(far, None).0 }
}

/// Model `k`, shaped anew: it takes long and holds much, so what is made of it is what to keep.
fn built(k: usize) -> Built {
    let near = cast(k, false);
    let mut far: BTreeMap<usize, Piece> = cast(k, true).into_iter().collect();
    let far = near.iter().map(|(k, _)| far.remove(k).map(|p| p.shape).unwrap_or_default()).collect();
    Built { near: near.into_iter().map(|(_, p)| p).collect(), far }
}

/// The pieces of model `k` as parts at its own size: all that outlives the making of it.
fn parts(k: usize, shaped: Option<&[Piece]>) -> &'static [Part] {
    static PARTS: [OnceLock<Vec<Part>>; MODELS.len()] = [const { OnceLock::new() }; MODELS.len()];
    let part = |(piece, p): (usize, &Piece)| Part {
        prim: Prim::Sculpt { model: k as u8, piece: piece as u8 },
        slot: p.slot,
        at: p.at,
        size: p.size,
        yaw: 0.0,
        motion: p.motion,
    };
    PARTS[k].get_or_init(|| match shaped {
        Some(pieces) => pieces.iter().enumerate().map(part).collect(),
        None => cast(k, false).iter().map(|(_, p)| p).enumerate().map(part).collect(),
    })
}

/// Every sculpted piece as a part.
#[cfg(test)]
pub fn all_parts() -> Vec<Part> {
    (0..MODELS.len()).flat_map(|k| parts(k, None)).copied().collect()
}

/// Which sculpted model the def called `name` has, if any.
pub fn model_of(name: &str) -> Option<u8> {
    MODELS.iter().position(|m| m.name == name).map(|k| k as u8)
}

/// The parts of `model` at radius `r`.
pub fn parts_for(model: u8, r: f32) -> Vec<Part> {
    let s = r / radius(model);
    let part = |p: &Part| Part { at: p.at * s, size: p.size * s, motion: p.motion.scaled(s), ..*p };
    parts(model as usize, None).iter().map(part).collect()
}

/// The box `model` was shaped for, if it can be stretched to another.
pub fn body(model: u8) -> Option<[f32; 3]> {
    MODELS[model as usize].body
}

/// The parts of `model` stretched to the box `to`: half its length and depth, and its height.
pub fn parts_in(model: u8, to: [f32; 3]) -> Vec<Part> {
    let own = body(model).unwrap_or(to);
    let s = Vec3::new(to[0] / own[0], to[2] / own[2], to[1] / own[1]);
    let part = |p: &Part| Part { at: p.at * s, size: p.size * s, motion: p.motion.scaled(s.y), ..*p };
    parts(model as usize, None).iter().map(part).collect()
}

/// Where one barrel or tube of a model with several ends, its gun pointing to the front.
#[derive(Clone, Copy, Debug)]
pub struct Muzzle {
    pub at: Vec3,
    pub arm: Arm,
    pub mount: Mount,
}

/// What comes out of a muzzle.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arm {
    Gun,
    Rocket,
    /// What is lobbed, where a gun fires beside it.
    Shell,
    /// A gun on top that fires by itself (`Def::guns`).
    Top,
}

/// How a muzzle comes to point at the target.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mount {
    /// It turns about the model's middle.
    Middle,
    /// It turns about this point: a man who stands there.
    About(Vec3),
    /// It doesn't: the model turns that side to the target.
    Hull,
}

/// The muzzles of the def called `name` with radius `r` in the order they fire, a side at a time;
/// none for one whose single gun is the end of its barrel.
pub fn muzzles(name: &str, r: f32) -> Vec<Muzzle> {
    let Some(model) = model_of(name) else { return Vec::new() };
    let mut clay = Clay::new(true);
    let s = (MODELS[model as usize].shape)(&mut clay).scale * r / radius(model);
    let (near, off): (Vec<Muzzle>, Vec<Muzzle>) = clay.muzzles.into_iter().partition(|m| m.at.x >= 0.0);
    let turns = (0..near.len().max(off.len())).flat_map(|k| [near.get(k), off.get(k)]).flatten();
    let mount = |m: Mount| if let Mount::About(p) = m { Mount::About(p * s) } else { m };
    turns.map(|m| Muzzle { at: m.at * s, mount: mount(m.mount), ..*m }).collect()
}

/// The mouths of the chimneys on the sculpted model of the def called `name` with radius `r`,
/// where it steams.
pub fn stacks(name: &str, r: f32) -> Vec<Vec3> {
    let Some(model) = model_of(name) else { return Vec::new() };
    let at: &[[f32; 3]] = match name {
        "EU Power Plant" => &[[-1.95, 5.7, -1.95], [1.95, 5.7, -1.95]],
        "EU War Factory" => &[[-8.35, 9.7, -7.0], [-8.35, 9.0, -5.55], [-8.35, 8.3, -4.1]],
        "APA Power Plant" => &[[-1.9, 6.9, -1.9], [4.1, 5.9, 0.4]],
        "APA Breeder Reactor" => &[[-2.15, 7.5, -2.2], [4.35, 6.5, -0.35]],
        "APA War Factory" => &[[-7.4, 9.7, -7.2], [-5.4, 9.1, -7.2]],
        "GLA War Factory" => &[[4.9, 8.5, -6.0], [3.4, 7.7, -6.0]],
        _ => &[],
    };
    at.iter().map(|&p| Vec3::from(p) * r / radius(model)).collect()
}

/// Whose materials sculpted model `model` is drawn in, whoever holds it.
pub fn faction(model: u8) -> Option<Faction> {
    let name = MODELS[model as usize].name;
    def(name)?.faction
}

/// The def called `name`.
pub fn def(name: &str) -> Option<&'static g2_sim::Def> {
    g2_rules::rules().defs.iter().find(|d| d.name == name)
}

/// The meshes of one piece, near and far, each filling the unit cube about the origin as every
/// part mesh does (the part's transform scales it up).
pub enum PieceMeshes {
    /// Boxed as a mesh is hundreds of bytes itself.
    Still(Box<[Mesh; 2]>),
    /// A track band's, near and then far, at every phase of its run.
    Belt(Vec<[Mesh; 2]>),
}

/// The radius `model` was shaped for.
pub fn radius(model: u8) -> f32 {
    MODELS[model as usize].radius
}

/// The meshes of every piece of `model`, in order, with the `snow` on it if that is wanted, and its
/// outline at its own size.
pub fn meshes(model: u8, snow: bool) -> (Vec<(Part, PieceMeshes)>, site::Relief) {
    let built = built(model as usize);
    let relief = site::Relief::of(&built.near);
    let parts = parts(model as usize, Some(&built.near));
    let of = |((part, p), far): ((&Part, &Piece), &Shape)| {
        let mesh = match &p.belt {
            Some(belt) => PieceMeshes::Belt(
                (0..TREAD_PHASES).map(|k| [false, true].map(|far| belt.shape(k, far).mesh(p.at, p.size))).collect(),
            ),
            None => PieceMeshes::Still(Box::new([p.shape.mesh(p.at, p.size), far.mesh(p.at, p.size)])),
        };
        (*part, mesh)
    };
    let mut made: Vec<_> = parts.iter().zip(&built.near).zip(&built.far).map(of).collect();
    if snow && holds_snow(model) {
        let manned = body(model).is_none();
        let near = snow::over(built.near.iter().map(|p| (p.slot, p.motion, &p.shape)), manned);
        let far = snow::over(built.near.iter().zip(&built.far).map(|(p, far)| (p.slot, p.motion, far)), manned);
        let part = *SNOW[model as usize].get_or_init(|| snow_part(model, &near));
        let pair = [near.mesh(part.at, part.size), far.mesh(part.at, part.size)];
        made.push((part, PieceMeshes::Still(Box::new(pair))));
    }
    (made, relief)
}

/// Whether snow stays on `model`: on a house or wagon of a map's and on a building, not on what
/// drives, flies or walks. The original keeps the same to it.
pub fn holds_snow(model: u8) -> bool {
    body(model).is_some() || def(name(model)).is_some_and(|d| d.is_building())
}

/// Whether `p` is the snow on a model.
pub fn is_snow(p: &Part) -> bool {
    matches!(p.prim, Prim::Sculpt { piece: u8::MAX, .. })
}

/// The snow on each model that holds any, as a part at its own size.
static SNOW: [OnceLock<Part>; MODELS.len()] = [const { OnceLock::new() }; MODELS.len()];

fn snow_part(model: u8, shape: &Shape) -> Part {
    let (at, size) = if shape.pos.is_empty() { (Vec3::ZERO, Vec3::ONE) } else { shape.bounds() };
    // After any piece of the model's own.
    Part { prim: Prim::Sculpt { model, piece: u8::MAX }, slot: Slot::Matte, at, size, yaw: 0.0, motion: Motion::Still }
}

fn snow_on(model: u8) -> Option<Part> {
    let snow = || {
        let near = built(model as usize).near;
        snow_part(model, &snow::over(near.iter().map(|p| (p.slot, p.motion, &p.shape)), body(model).is_none()))
    };
    holds_snow(model).then(|| *SNOW[model as usize].get_or_init(snow))
}

/// The snow on `model` stretched to the box `to`, as `parts_in`, if it can lie on it.
pub fn snow_in(model: u8, to: [f32; 3]) -> Option<Part> {
    let own = body(model)?;
    let s = Vec3::new(to[0] / own[0], to[2] / own[2], to[1] / own[1]);
    snow_on(model).map(|p| Part { at: p.at * s, size: p.size * s, ..p })
}

/// The snow on the building called `name` with radius `r`.
pub fn snow_for(name: &str, r: f32) -> Option<Part> {
    let model = model_of(name)?;
    let s = r / radius(model);
    snow_on(model).map(|p| Part { at: p.at * s, size: p.size * s, ..p })
}

/// What `model` is called.
pub fn name(model: u8) -> &'static str {
    MODELS[model as usize].name
}

/// Everything of one material that moves as one.
struct Piece {
    slot: Slot,
    motion: Motion,
    /// The centre and size of its bounding box, in metres.
    at: Vec3,
    size: Vec3,
    shape: Shape,
    belt: Option<Belt>,
}

/// A triangle list in metres in the model's frame.
#[derive(Default)]
struct Shape {
    pos: Vec<Vec3>,
    normal: Vec<Vec3>,
    uv: Vec<Vec2>,
    /// Which way the map's `u` and `v` run at each vertex.
    run: Vec<[Vec3; 2]>,
    color: Vec<Vec3>,
    /// How much of the sky each vertex sees; none for a track band's.
    open: Vec<f32>,
    index: Vec<u32>,
}

impl Shape {
    fn push(&mut self, pos: Vec3, normal: Vec3, face: Vec3, color: Vec3) -> u32 {
        // The map is laid flat on the axis the face looks along, `v` running down walls so
        // that rain streaks hang the right way.
        let a = face.abs();
        let [u, v, flat] = if a.y >= a.x && a.y >= a.z {
            [Vec3::X, Vec3::Z, Vec3::Y]
        } else if a.x >= a.z {
            [Vec3::Z, Vec3::NEG_Y, Vec3::X]
        } else {
            [Vec3::X, Vec3::NEG_Y, Vec3::Z]
        };
        self.pos.push(pos);
        self.normal.push(normal);
        self.uv.push(Vec2::new(pos.dot(u), pos.dot(v)) / TILE);
        // On the face itself, which may slope away from that axis.
        self.run.push([u, v].map(|d| d - flat * (face.dot(d) / face.dot(flat))));
        self.color.push(color);
        self.pos.len() as u32 - 1
    }

    fn bounds(&self) -> (Vec3, Vec3) {
        let lo = self.pos.iter().copied().fold(Vec3::MAX, Vec3::min);
        let hi = self.pos.iter().copied().fold(Vec3::MIN, Vec3::max);
        ((lo + hi) / 2.0, (hi - lo).max(Vec3::splat(0.01)))
    }

    /// The tangent the normal map is laid along at vertex `k`, in the unit cube's space, and
    /// which side of it `v` runs. The map lies flat, so it needs no working out from triangles.
    fn tangent(&self, k: usize, size: Vec3) -> [f32; 4] {
        let (n, [u, v]) = (self.normal[k], self.run[k]);
        let t = (u - n * n.dot(u)).normalize_or(n.any_orthonormal_vector());
        // The sign the engine expects, whose maps count `v` upward.
        let side = if n.cross(t).dot(v) < 0.0 { 1.0 } else { -1.0 };
        (t / size).normalize().extend(side).to_array()
    }

    /// Only the renderer gets it: nothing here reads a model's mesh back.
    fn mesh(&self, at: Vec3, size: Vec3) -> Mesh {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
        // What is buried in other solids left corners behind that no triangle uses.
        let mut place = vec![u32::MAX; self.pos.len()];
        let mut used = Vec::new();
        let index: Vec<u32> = self
            .index
            .iter()
            .map(|&i| {
                let to = &mut place[i as usize];
                if *to == u32::MAX {
                    *to = used.len() as u32;
                    used.push(i as usize);
                }
                *to
            })
            .collect();
        if used.is_empty() {
            // Nothing of the piece is left this far off; a point draws nothing.
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3]);
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; 3]);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; 3]);
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; 3]);
            mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, vec![[1.0f32, 0.0, 0.0, 1.0]; 3]);
            mesh.insert_indices(Indices::U32(vec![0, 1, 2]));
            return mesh;
        }
        let pos: Vec<[f32; 3]> = used.iter().map(|&k| ((self.pos[k] - at) / size).to_array()).collect();
        // The part's transform stretches the unit mesh, and normals by the inverse of that.
        let normal: Vec<[f32; 3]> = used.iter().map(|&k| (self.normal[k] * size).normalize().to_array()).collect();
        let uv: Vec<[f32; 2]> = used.iter().map(|&k| self.uv[k].to_array()).collect();
        let color: Vec<[f32; 4]> = used.iter().map(|&k| self.color[k].extend(1.0).to_array()).collect();
        let tangent: Vec<[f32; 4]> = used.iter().map(|&k| self.tangent(k, size)).collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normal);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, color);
        mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangent);
        mesh.insert_indices(Indices::U32(index));
        mesh
    }
}

/// An sRGB colour as the linear factor vertex colours are.
fn rgb(r: f32, g: f32, b: f32) -> Vec3 {
    let c = Color::srgb(r, g, b).to_linear();
    Vec3::new(c.red, c.green, c.blue)
}

/// One flat polygon: its corners with their shading normals, and how far each is along an edge
/// that wears.
struct Face {
    group: usize,
    slot: Slot,
    /// Which solid it belongs to, whose own bulk doesn't shade it.
    block: usize,
    normal: Vec3,
    corners: Vec<(Vec3, Vec3)>,
    edge: bool,
    tint: Vec3,
    wear: f32,
}

/// How a model's vertex colours are finished.
struct Finish {
    /// The size everything was modelled at to the size it is drawn.
    scale: f32,
    /// Dust and mud: its colour, how much there is, and how high it reaches (drawn metres).
    dust: Vec3,
    dusty: f32,
    dust_height: f32,
    /// Bare metal under the paint.
    bare: Vec3,
    /// How far away something still shades a corner, and the longest edge a face is left with,
    /// so that shade has vertices to fall on (drawn metres).
    reach: f32,
    grain: f32,
}

/// A solid as something that shades others: its box.
#[derive(Clone, Copy)]
struct Block {
    /// From the model into the unit cube the box is.
    to_box: Affine3A,
    /// The solid fills its box, so whatever is in the box is buried.
    full: bool,
    /// The sphere round it, to pass over the many that are too far away.
    at: Vec3,
    radius: f32,
    /// The group it moves with.
    group: usize,
}

struct Clay {
    /// Shaping the far version: no bevels, coarser rounds, and nothing smaller than `speck`.
    far: bool,
    speck: f32,
    groups: Vec<Motion>,
    group: usize,
    slot: Slot,
    tint: Vec3,
    /// How readily this paint wears off along edges, 0 to 1.
    wear: f32,
    bevel: f32,
    frame: Affine3A,
    faces: Vec<Face>,
    blocks: Vec<Block>,
    belts: Vec<Belt>,
    muzzles: Vec<Muzzle>,
}

impl Clay {
    fn new(far: bool) -> Clay {
        Clay {
            far,
            speck: 0.7,
            groups: vec![Motion::Still],
            group: 0,
            slot: Slot::Paint,
            tint: Vec3::ONE,
            wear: 0.6,
            bevel: 0.03,
            frame: Affine3A::IDENTITY,
            faces: Vec::new(),
            blocks: Vec::new(),
            belts: Vec::new(),
            muzzles: Vec::new(),
        }
    }

    /// What follows moves with `motion`.
    fn moving(&mut self, motion: Motion) {
        self.group = self.groups.iter().position(|m| *m == motion).unwrap_or_else(|| {
            self.groups.push(motion);
            self.groups.len() - 1
        });
    }

    /// What follows spins about the upright through `pivot`, a point of the current frame.
    fn spinning(&mut self, pivot: Vec3, rate: f32) {
        let pivot = self.frame.transform_point3(pivot);
        self.moving(Motion::Spin { pivot, rate });
    }

    /// `f`'s shapes turn as a propeller about the model's length through `hub`, a point of the
    /// current frame; on the mirrored side they turn the other way.
    fn prop(&mut self, hub: Vec3, rate: f32, f: impl FnOnce(&mut Clay)) {
        let was = self.group;
        let side = self.frame.matrix3.determinant().signum();
        self.moving(Motion::Prop { pivot: self.frame.transform_point3(hub), rate: rate * side });
        f(self);
        self.group = was;
    }

    /// `f`'s shapes turn about the model's length through `hub`, a point of the current frame, as
    /// they fire, on the gun mount `mount` if they have one (`Motion::Rotary`).
    fn rotary(&mut self, hub: Vec3, mount: Option<(Vec3, Vec3)>, f: impl FnOnce(&mut Clay)) {
        let was = self.group;
        self.moving(Motion::Rotary { hub: self.frame.transform_point3(hub), mount });
        f(self);
        self.group = was;
    }

    /// One of several guns ends at `at`, a point of the current frame.
    fn muzzle(&mut self, at: Vec3) {
        self.mouth(at, Arm::Gun, Mount::Middle);
    }

    /// A rocket leaves its tube or rail at `at`, a point of the current frame.
    fn tube(&mut self, at: Vec3) {
        self.mouth(at, Arm::Rocket, Mount::Middle);
    }

    /// `arm` ends at `at`, a point of the current frame as that of `mount` is.
    fn mouth(&mut self, at: Vec3, arm: Arm, mount: Mount) {
        let mount = if let Mount::About(p) = mount { Mount::About(self.frame.transform_point3(p)) } else { mount };
        self.muzzles.push(Muzzle { at: self.frame.transform_point3(at), arm, mount });
    }

    /// Wheels of radius `r` on one axle, rolling together; `f` shapes them, centred on it.
    fn axle(&mut self, r: f32, f: impl FnOnce(&mut Clay)) {
        let was = self.group;
        self.groups.push(Motion::Wheel(r));
        self.group = self.groups.len() - 1;
        f(self);
        self.group = was;
    }

    /// Whether a solid from `lo` to `hi` is too small to be seen from far off.
    fn lost(&self, lo: Vec3, hi: Vec3) -> bool {
        self.far && self.frame.transform_vector3(hi - lo).abs().max_element() < self.speck
    }

    fn paint(&mut self, tint: Vec3) -> &mut Self {
        self.stuff(Slot::Paint, tint, 0.6)
    }

    fn metal(&mut self, tint: Vec3) -> &mut Self {
        self.stuff(Slot::Metal, tint, 0.8)
    }

    /// Rubber, cloth, sacking, wood.
    fn matte(&mut self, tint: Vec3) -> &mut Self {
        self.stuff(Slot::Matte, tint, 0.0)
    }

    fn team(&mut self) -> &mut Self {
        self.stuff(Slot::Team, Vec3::ONE, 0.25)
    }

    fn glow(&mut self) -> &mut Self {
        self.stuff(Slot::Glow, Vec3::ONE, 0.0)
    }

    fn stuff(&mut self, slot: Slot, tint: Vec3, wear: f32) -> &mut Self {
        (self.slot, self.tint, self.wear) = (slot, tint, wear);
        self
    }

    /// `f`'s shapes in a frame of their own, set at `at` and turned by `q`.
    fn set(&mut self, at: Vec3, q: Quat, f: impl FnOnce(&mut Clay)) {
        self.within(Affine3A::from_rotation_translation(q, at), f);
    }

    /// `f`'s shapes on the right (`+X`) side and, mirrored, on the left.
    fn both(&mut self, mut f: impl FnMut(&mut Clay)) {
        let stuff = (self.slot, self.tint, self.wear);
        f(self);
        (self.slot, self.tint, self.wear) = stuff;
        self.within(Affine3A::from_scale(Vec3::new(-1.0, 1.0, 1.0)), f);
    }

    fn within(&mut self, t: Affine3A, f: impl FnOnce(&mut Clay)) {
        let outer = self.frame;
        self.frame = outer * t;
        f(self);
        self.frame = outer;
    }

    /// Takes the box from `lo` to `hi` in the current frame as something that shades others.
    fn block(&mut self, lo: Vec3, hi: Vec3, full: bool) -> usize {
        let size = (hi - lo).max(Vec3::splat(1e-3));
        // A little smaller than the solid, whose corners seldom fill their box.
        let to_box =
            self.frame * Affine3A::from_scale_rotation_translation(size * 0.94, Quat::IDENTITY, (lo + hi) / 2.0);
        let half = to_box.matrix3 * bevy::math::Vec3A::splat(0.5);
        let radius = [Vec3::new(-0.5, 0.5, 0.5), Vec3::new(0.5, -0.5, 0.5), Vec3::new(0.5, 0.5, -0.5)]
            .into_iter()
            .map(|c| to_box.transform_vector3(c).length())
            .fold(half.length(), f32::max);
        self.blocks.push(Block {
            to_box: to_box.inverse(),
            full,
            at: to_box.translation.into(),
            radius,
            group: self.group,
        });
        self.blocks.len() - 1
    }

    fn face(&mut self, block: usize, edge: bool, corners: Vec<(Vec3, Vec3)>) {
        let turn = self.frame.matrix3.inverse().transpose();
        let mut corners: Vec<(Vec3, Vec3)> = corners
            .into_iter()
            .map(|(p, n)| (self.frame.transform_point3(p), Vec3::from(turn * bevy::math::Vec3A::from(n)).normalize()))
            .collect();
        if self.frame.matrix3.determinant() < 0.0 {
            corners.reverse();
        }
        let normal = newell(corners.iter().map(|c| c.0));
        if normal == Vec3::ZERO {
            return;
        }
        let (group, slot, tint, wear) = (self.group, self.slot, self.tint, self.wear);
        self.faces.push(Face { group, slot, block, normal, corners, edge, tint, wear });
    }

    /// A closed solid of flat faces (each a loop of indices into `points`, all wound the same
    /// way), its edges cut back by `self.bevel` and shaded round.
    fn solid(&mut self, points: &[Vec3], mut loops: Vec<Vec<usize>>) {
        let lo = points.iter().copied().fold(Vec3::MAX, Vec3::min);
        let hi = points.iter().copied().fold(Vec3::MIN, Vec3::max);
        if self.lost(lo, hi) {
            return;
        }
        let mid = (lo + hi) / 2.0;
        // Wound inside out if the volume comes out negative.
        let volume: f32 = loops
            .iter()
            .flat_map(|l| (1..l.len() - 1).map(move |k| (l[0], l[k], l[k + 1])))
            .map(|(a, b, c)| (points[a] - mid).dot((points[b] - mid).cross(points[c] - mid)))
            .sum();
        if volume < 0.0 {
            loops.iter_mut().for_each(|l| l.reverse());
        }
        let corner = |p: &Vec3| (0..3).all(|a| (p[a] - lo[a]).min(hi[a] - p[a]) < 1e-3);
        let block = self.block(lo, hi, points.iter().all(corner));
        let shortest = loops
            .iter()
            .flat_map(|l| (0..l.len()).map(move |k| (l[k], l[(k + 1) % l.len()])))
            .map(|(a, b)| points[a].distance(points[b]))
            .fold(f32::MAX, f32::min);
        // Slats and fittings keep sharp edges: nobody sees a millimetre of bevel, and it is most
        // of a small solid's triangles.
        let small = (hi - lo).max_element() < 0.3 || shortest < 0.045;
        let b = if small || self.far { 0.0 } else { self.bevel.min(shortest * 0.3) };
        let normals: Vec<Vec3> = loops.iter().map(|l| newell(l.iter().map(|&i| points[i]))).collect();
        if b < 1e-4 {
            for (l, &n) in loops.iter().zip(&normals) {
                self.face(block, false, l.iter().map(|&i| (points[i], n)).collect());
            }
            return;
        }
        // Each face shrinks within its plane; the gaps left along the edges and at the corners
        // are the bevel.
        let inset: Vec<Vec<Vec3>> = loops
            .iter()
            .zip(&normals)
            .map(|(l, &n)| {
                (0..l.len())
                    .map(|k| {
                        let (prev, p) = (points[l[(k + l.len() - 1) % l.len()]], points[l[k]]);
                        let next = points[l[(k + 1) % l.len()]];
                        let (a, c) = (n.cross((p - prev).normalize_or_zero()), n.cross((next - p).normalize_or_zero()));
                        p + (a + c) * b / (1.0 + a.dot(c)).max(0.35)
                    })
                    .collect()
            })
            .collect();
        // Which face runs along the edge from one point to the next, and where in its loop.
        let mut along = BTreeMap::new();
        for (f, l) in loops.iter().enumerate() {
            for k in 0..l.len() {
                along.insert((l[k], l[(k + 1) % l.len()]), (f, k));
            }
        }
        for (f, l) in loops.iter().enumerate() {
            self.face(block, false, inset[f].iter().map(|&p| (p, normals[f])).collect());
            for k in 0..l.len() {
                let (a, z) = (l[k], l[(k + 1) % l.len()]);
                let Some(&(g, gk)) = along.get(&(z, a)).filter(|_| a < z) else { continue };
                let gl = loops[g].len();
                let (fa, fz) = (inset[f][k], inset[f][(k + 1) % l.len()]);
                let (gz, ga) = (inset[g][gk], inset[g][(gk + 1) % gl]);
                let (nf, ng) = (normals[f], normals[g]);
                self.face(block, true, vec![(fz, nf), (fa, nf), (ga, ng), (gz, ng)]);
            }
        }
        for v in 0..points.len() {
            let Some(start) = loops.iter().position(|l| l.contains(&v)) else { continue };
            let (mut f, mut ring) = (start, Vec::new());
            while ring.len() < 12 {
                let l = &loops[f];
                let k = l.iter().position(|&i| i == v).expect("walks faces round v");
                ring.push((inset[f][k], normals[f]));
                let Some(&(g, _)) = along.get(&(l[(k + 1) % l.len()], v)) else { break };
                f = g;
                if f == start {
                    break;
                }
            }
            if ring.len() > 2 {
                ring.reverse();
                self.face(block, true, ring);
            }
        }
    }

    fn cuboid(&mut self, at: Vec3, size: Vec3) {
        let (x, z) = (size.x / 2.0, size.z / 2.0);
        let r = [at.x - x, at.x + x, at.z - z, at.z + z];
        self.tapered(at.y - size.y / 2.0, r, at.y + size.y / 2.0, r);
    }

    /// Between two level rectangles `[x0, x1, z0, z1]`: `lo` at height `y0`, `hi` at `y1`.
    fn tapered(&mut self, y0: f32, lo: [f32; 4], y1: f32, hi: [f32; 4]) {
        let ring = |r: [f32; 4], y: f32| {
            [(r[0], r[2]), (r[1], r[2]), (r[1], r[3]), (r[0], r[3])].map(|(x, z)| Vec3::new(x, y, z))
        };
        self.loft(&ring(lo, y0), &ring(hi, y1));
    }

    /// Between two loops of as many points.
    fn loft(&mut self, lo: &[Vec3], hi: &[Vec3]) {
        let n = lo.len();
        let points: Vec<Vec3> = lo.iter().chain(hi).copied().collect();
        let mut loops: Vec<Vec<usize>> = vec![(0..n).collect(), (n..2 * n).rev().collect()];
        loops.extend((0..n).map(|k| vec![(k + 1) % n, k, n + k, n + (k + 1) % n]));
        self.solid(&points, loops);
    }

    /// The outline `(z, y)` seen from the side, `x0` to `x1` wide.
    fn slab(&mut self, x0: f32, x1: f32, outline: &[(f32, f32)]) {
        let ring = |x: f32| outline.iter().map(|&(z, y)| Vec3::new(x, y, z)).collect::<Vec<_>>();
        self.loft(&ring(x0), &ring(x1));
    }

    /// The outline `(x, z)` seen from above, from `y0` up to `y1`, its walls leaning in by
    /// `lean` at the top.
    fn plan(&mut self, y0: f32, y1: f32, lean: f32, outline: &[(f32, f32)]) {
        let lo: Vec<Vec3> = outline.iter().map(|&(x, z)| Vec3::new(x, y0, z)).collect();
        let n = lo.len();
        let up = newell(lo.iter().copied());
        let hi: Vec<Vec3> = (0..n)
            .map(|k| {
                let (a, p, c) = (lo[(k + n - 1) % n], lo[k], lo[(k + 1) % n]);
                let (i, j) = (up.cross((p - a).normalize()), up.cross((c - p).normalize()));
                (p + (i + j) * lean / (1.0 + i.dot(j)).max(0.35)).with_y(y1)
            })
            .collect();
        self.loft(&lo, &hi);
    }

    /// The half outline `(x, z)` with `x` positive, front to back, mirrored to a whole one.
    fn plan_both(&mut self, y0: f32, y1: f32, lean: f32, half: &[(f32, f32)]) {
        let outline: Vec<_> = half.iter().copied().chain(half.iter().rev().map(|&(x, z)| (-x, z))).collect();
        self.plan(y0, y1, lean, &outline);
    }

    /// A shape turned on a lathe: rings `(along, radius)` along `dir` from `from`, `sides` round.
    /// Rings that come back to the first make a hollow one, open through the middle.
    fn turned(&mut self, from: Vec3, dir: Vec3, rings: &[(f32, f32)], sides: usize) {
        let turn = Quat::from_rotation_arc(Vec3::Y, dir.normalize());
        let sides = if self.far { (sides / 2).clamp(4, 8) } else { sides };
        self.set(from, turn, |c| {
            let reach = rings.iter().map(|r| r.1).fold(0.0, f32::max);
            let (lo, hi) = (
                rings.iter().map(|r| r.0).fold(f32::MAX, f32::min),
                rings.iter().map(|r| r.0).fold(f32::MIN, f32::max),
            );
            let long = Vec3::new(reach, hi, reach);
            if c.lost(Vec3::new(-reach, lo, -reach), long) || c.far && reach < 0.035 {
                return;
            }
            // The box within a round shape, so its own corners don't shade the neighbours.
            let w = reach * 0.85;
            let block = c.block(Vec3::new(-w, lo, -w), Vec3::new(w, hi, w), false);
            let dir =
                |k: usize| Vec3::new((k as f32 * TAU / sides as f32).sin(), 0.0, (k as f32 * TAU / sides as f32).cos());
            let at = |k: usize, (y, r): (f32, f32)| dir(k) * r + Vec3::Y * y;
            // The slope of each band, and at each ring the blend of the bands it joins, unless
            // they meet at a corner.
            let slope: Vec<Vec2> =
                rings.windows(2).map(|w| Vec2::new(w[1].0 - w[0].0, w[0].1 - w[1].1).normalize_or_zero()).collect();
            let blend = |own: usize, other: Option<usize>| match other.map(|o| slope[o]) {
                Some(o) if o.dot(slope[own]) > 0.75 => (o + slope[own]).normalize(),
                _ => slope[own],
            };
            for b in 0..slope.len() {
                if slope[b] == Vec2::ZERO {
                    continue;
                }
                let (n0, n1) = (blend(b, b.checked_sub(1)), blend(b, Some(b + 1).filter(|&o| o < slope.len())));
                let lean = |k: usize, n: Vec2| dir(k) * n.x + Vec3::Y * n.y;
                for k in 0..sides {
                    let (a, z) = (k, (k + 1) % sides);
                    let mut corners = vec![
                        (at(a, rings[b]), lean(a, n0)),
                        (at(z, rings[b]), lean(z, n0)),
                        (at(z, rings[b + 1]), lean(z, n1)),
                        (at(a, rings[b + 1]), lean(a, n1)),
                    ];
                    // A band that runs to a point is triangles.
                    corners.dedup_by(|x, y| x.0.distance_squared(y.0) < 1e-9);
                    c.face(block, false, corners);
                }
            }
            let hollow = rings[0] == rings[rings.len() - 1];
            for (ring, up) in [(rings[0], -1.0), (rings[rings.len() - 1], 1.0)] {
                if ring.1 > 1e-3 && !hollow {
                    let mut cap: Vec<_> = (0..sides).map(|k| (at(k, ring), Vec3::Y * up)).collect();
                    if up < 0.0 {
                        cap.reverse();
                    }
                    c.face(block, false, cap);
                }
            }
        });
    }

    fn rod(&mut self, from: Vec3, to: Vec3, r: f32, sides: usize) {
        self.turned(from, to - from, &[(0.0, r), (from.distance(to), r)], sides);
    }

    /// A line of rods through `path`: cables, rails, pipes.
    fn wire(&mut self, path: &[Vec3], r: f32, sides: usize) {
        path.windows(2).for_each(|w| self.rod(w[0], w[1], r, sides));
    }

    /// A lump `size` across: sandbags, bundles, domes.
    fn lump(&mut self, at: Vec3, q: Quat, size: Vec3, sides: usize) {
        let ring = |k: usize| {
            let a = k as f32 / 6.0 * PI;
            // Fuller than a ball, as a stuffed sack is.
            (-a.cos() / 2.0, a.sin().max(0.0).powf(0.7) / 2.0)
        };
        let rings: Vec<_> = (0..=6).map(ring).collect();
        self.within(Affine3A::from_scale_rotation_translation(size, q, at), |c| {
            c.turned(Vec3::ZERO, Vec3::Y, &rings, sides);
        });
    }

    /// A smooth skin stretched over `rings`, each its middle and its two half axes: limbs, cloth,
    /// helmets, anything that isn't cut or turned. `full` is how square the rings are (2 is
    /// round, 4 a cushion), and `fold(along, angle)` swells it, `along` counted in rings.
    fn skin(&mut self, rings: &[(Vec3, Vec3, Vec3)], sides: usize, full: f32, fold: impl Fn(f32, f32) -> f32) {
        let kept: Vec<usize> = (0..rings.len()).filter(|&k| !self.far || k % 3 == 0 || k + 1 == rings.len()).collect();
        let sides = if self.far { (sides / 2).clamp(5, 8) } else { sides };
        let at = |k: usize, j: usize| {
            let ((mid, x, z), a) = (rings[k], j as f32 * TAU / sides as f32);
            let (s, c) = a.sin_cos();
            let r = (s.abs().powf(full) + c.abs().powf(full)).powf(-1.0 / full) * fold(k as f32, a);
            mid + (x * s + z * c) * r
        };
        let grid: Vec<Vec<Vec3>> = kept.iter().map(|&k| (0..sides).map(|j| at(k, j)).collect()).collect();
        let points = || grid.iter().flatten().copied();
        let (lo, hi) = (points().fold(Vec3::MAX, Vec3::min), points().fold(Vec3::MIN, Vec3::max));
        if self.lost(lo, hi) {
            return;
        }
        let inside = (hi - lo) * 0.075;
        let block = self.block(lo + inside, hi - inside, false);
        let last = grid.len() - 1;
        let across = |i: usize, j: usize| grid[i][(j + 1) % sides] - grid[i][(j + sides - 1) % sides];
        let along = |i: usize, j: usize| grid[(i + 1).min(last)][j] - grid[i.saturating_sub(1)][j];
        // Which way round the grid runs is the same all over it.
        let out: f32 = (0..=last)
            .flat_map(|i| (0..sides).map(move |j| (i, j)))
            .map(|(i, j)| across(i, j).cross(along(i, j)).dot(grid[i][j] - rings[kept[i]].0))
            .sum();
        let normal = |i: usize, j: usize| {
            let n = (across(i, j).cross(along(i, j)) * out.signum()).normalize_or_zero();
            // At a pole, straight out of the end.
            let end = rings[kept[(i + 1).min(last)]].0 - rings[kept[i.saturating_sub(1)]].0;
            if n == Vec3::ZERO { end.normalize_or_zero() * if i == 0 { -1.0 } else { 1.0 } } else { n }
        };
        for i in 0..last {
            for j in 0..sides {
                let z = (j + 1) % sides;
                let mut corners: Vec<_> =
                    [(i, j), (i, z), (i + 1, z), (i + 1, j)].map(|(i, j)| (grid[i][j], normal(i, j))).into();
                corners.dedup_by(|x, y| x.0.distance_squared(y.0) < 1e-9);
                if out < 0.0 {
                    corners.reverse();
                }
                self.face(block, false, corners);
            }
        }
        for (i, sign) in [(0, -1.0), (last, 1.0)] {
            let n = newell(grid[i].iter().copied());
            let end = (rings[kept[last]].0 - rings[kept[0]].0) * sign;
            let mut cap: Vec<_> = grid[i].iter().map(|&p| (p, n * n.dot(end).signum())).collect();
            if n.dot(end) < 0.0 {
                cap.reverse();
            }
            self.face(block, false, cap);
        }
    }

    /// A cloth `t` thick hung through `at(u, v)`, both running from 0 to 1, in `n` by `m` steps:
    /// skirts, capes, flags.
    fn sheet(&mut self, (n, m): (usize, usize), t: f32, at: impl Fn(f32, f32) -> Vec3) {
        let (n, m) = if self.far { ((n / 2).max(1), (m / 3).max(1)) } else { (n, m) };
        let at = |j: usize, i: usize| at(j as f32 / n as f32, i as f32 / m as f32);
        let grid: Vec<Vec<Vec3>> = (0..=m).map(|i| (0..=n).map(|j| at(j, i)).collect()).collect();
        let points = || grid.iter().flatten().copied();
        let (lo, hi) = (points().fold(Vec3::MAX, Vec3::min), points().fold(Vec3::MIN, Vec3::max));
        if self.lost(lo, hi) {
            return;
        }
        let inside = (hi - lo) * 0.1;
        let block = self.block(lo + inside, hi - inside, false);
        let normal = |i: usize, j: usize| {
            let across = grid[i][(j + 1).min(n)] - grid[i][j.saturating_sub(1)];
            let along = grid[(i + 1).min(m)][j] - grid[i.saturating_sub(1)][j];
            across.cross(along).normalize_or(Vec3::Y)
        };
        let corner = |(i, j): (usize, usize), side: f32| {
            let n = normal(i, j) * side;
            (grid[i][j] + n * t / 2.0, n)
        };
        for i in 0..m {
            for j in 0..n {
                let cell = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
                self.face(block, false, cell.map(|k| corner(k, 1.0)).into());
                self.face(block, false, cell.iter().rev().map(|&k| corner(k, -1.0)).collect());
            }
        }
        let rim = (0..n).map(|j| ((0, j + 1), (0, j)));
        let rim = rim.chain((0..n).map(|j| ((m, j), (m, j + 1))));
        let rim = rim.chain((0..m).map(|i| ((i, 0), (i + 1, 0))));
        let rim = rim.chain((0..m).map(|i| ((i + 1, n), (i, n))));
        for (a, b) in rim.filter(|_| !self.far).collect::<Vec<_>>() {
            let points = [corner(a, 1.0).0, corner(a, -1.0).0, corner(b, -1.0).0, corner(b, 1.0).0];
            let out = newell(points.iter().copied());
            self.face(block, false, points.map(|p| (p, out)).into());
        }
    }

    /// Paint on a surface: a flat outline in the current frame's XZ plane, just off it.
    fn mark(&mut self, outline: &[(f32, f32)]) {
        let size = |f: fn(&(f32, f32)) -> f32| {
            outline.iter().map(f).fold(f32::MIN, f32::max) - outline.iter().map(f).fold(f32::MAX, f32::min)
        };
        if self.far && size(|p| p.0).max(size(|p| p.1)) < self.speck {
            return;
        }
        let mut corners: Vec<_> = outline.iter().map(|&(x, z)| (Vec3::new(x, 0.012, z), Vec3::Y)).collect();
        if newell(corners.iter().map(|c| c.0)).y < 0.0 {
            corners.reverse();
        }
        self.face(usize::MAX, false, corners);
    }

    /// Stencilled digits in the current frame's XZ plane, `h` tall, read with `+X` to the right
    /// and `-Z` up, centred.
    fn stencil(&mut self, digits: &str, h: f32) {
        // The strokes of a seven-stroke numeral: top, upper left, upper right, middle, lower
        // left, lower right, bottom.
        const STROKES: [u8; 10] = [0x77, 0x24, 0x5d, 0x6d, 0x2e, 0x6b, 0x7b, 0x25, 0x7f, 0x6f];
        let (w, t, gap) = (h * 0.52, h * 0.15, h * 0.03);
        let step = w + h * 0.2;
        let left = -(digits.len() as f32 * step - h * 0.2) / 2.0;
        for (k, d) in digits.bytes().enumerate() {
            let x = left + k as f32 * step;
            let mask = STROKES[(d - b'0') as usize];
            let mid = h / 2.0;
            let bars = [
                (x + gap, x + w - gap, -mid, -mid + t),
                (x, x + t, -mid + gap, -gap),
                (x + w - t, x + w, -mid + gap, -gap),
                (x + gap + t, x + w - gap - t, -t / 2.0, t / 2.0),
                (x, x + t, gap, mid - gap),
                (x + w - t, x + w, gap, mid - gap),
                (x + gap, x + w - gap, mid - t, mid),
            ];
            for (b, (x0, x1, z0, z1)) in bars.into_iter().enumerate() {
                if mask >> b & 1 == 1 {
                    self.mark(&[(x0, z0), (x1, z0), (x1, z1), (x0, z1)]);
                }
            }
        }
    }

    /// A track belt round `wheels` `(z, y, radius)`, `width` wide about `x` in the model.
    fn belt(&mut self, x: f32, width: f32, wheels: &[(f32, f32, f32)], tint: Vec3) {
        self.belts.push(Belt::new(x, width, wheels, tint));
    }

    /// The model's pieces, each with the number of its group and material, and how much sky
    /// each vertex sees, in the order they were made; taken from `stored` where that is given.
    fn finish(self, fin: &Finish, stored: Option<&[u8]>) -> (Vec<(usize, Piece)>, Vec<u8>) {
        let mut cast: Vec<u8> = Vec::new();
        let coarse = if self.far { 2.5 } else { 1.0 };
        let grain = fin.grain * coarse;
        let s = fin.scale;
        // From drawn metres into each solid's box.
        let shrink = Affine3A::from_scale(Vec3::splat(1.0 / s));
        let drawn = |b: &Block| Block { to_box: b.to_box * shrink, at: b.at * s, radius: b.radius * s, ..*b };
        let holds = self.groups.iter().any(|m| matches!(m, Motion::Soldier { limb: Limb::Hold(_), .. }));
        let arms = |m: &Motion| holds && matches!(m, Motion::Soldier { limb: Limb::Arms(_), .. });
        let passing: Vec<bool> = self.groups.iter().map(|m| m.comes_and_goes() || arms(m)).collect();
        let blocks: Vec<Block> = self.blocks.iter().map(drawn).collect();
        let mut out: BTreeMap<(usize, u8), (Slot, Shape)> = BTreeMap::new();
        // Nothing is ever seen from below.
        for f in self.faces.iter().filter(|f| f.normal.y > -0.95) {
            let (_, shape) = out.entry((f.group, f.slot.index())).or_insert_with(|| (f.slot, Shape::default()));
            let corners: Vec<(Vec3, Vec3)> = f.corners.iter().map(|&(p, n)| (p * s, n)).collect();
            let mut colored: BTreeMap<[i32; 6], (f32, u32)> = BTreeMap::new();
            // Only faces with room for a shadow are cut up for one.
            let span = |axis: Vec3| {
                let along = corners.iter().map(|c| c.0.dot(axis));
                along.clone().fold(f32::MIN, f32::max) - along.fold(f32::MAX, f32::min)
            };
            let (t, b) = f.normal.any_orthonormal_pair();
            let roomy = span(t).min(span(b)) > grain * 0.5;
            let grain = if roomy {
                grain
            } else if f.edge {
                grain * 2.0
            } else {
                f32::MAX
            };
            let mid = corners.iter().map(|c| c.0).sum::<Vec3>() / corners.len() as f32;
            let size = corners.iter().map(|c| c.0.distance(mid)).fold(0.0, f32::max);
            // What isn't always there leaves the others as open as they are without it.
            let still = |b: &Block| b.group == f.group || !passing[b.group];
            let near: Vec<&Block> = blocks
                .iter()
                .take(if stored.is_some() { 0 } else { usize::MAX })
                .enumerate()
                .filter(|&(i, b)| i != f.block && still(b) && b.at.distance(mid) < b.radius + size + fin.reach)
                .map(|(_, b)| b)
                .collect();
            for tri in triangles(&corners, f.normal, grain) {
                let v = tri.map(|(p, n)| {
                    let q = |v: f32| (v * 1000.0).round() as i32;
                    let key = [q(p.x), q(p.y), q(p.z), q(n.x), q(n.y), q(n.z)];
                    *colored.entry(key).or_insert_with(|| {
                        let open = match stored {
                            Some(s) => s.get(cast.len()).copied().unwrap_or(0),
                            None => (sky(fin, &near, p + f.normal * 0.02, f.normal) * 255.0).round() as u8,
                        };
                        cast.push(open);
                        let open = open as f32 / 255.0;
                        shape.open.push(open);
                        (open, shape.push(p, n, f.normal, finish_color(fin, f, p, n, open)))
                    })
                });
                // Nor is what is buried in the solids around it.
                if v.iter().any(|&(open, _)| open > 0.03) {
                    shape.index.extend(v.map(|(_, i)| i));
                }
            }
        }
        let mut pieces: Vec<(usize, Piece)> = out
            .into_iter()
            .filter(|(_, (_, shape))| !shape.index.is_empty())
            .map(|((group, mat), (slot, shape))| {
                let (at, size) = shape.bounds();
                let piece = Piece { slot, motion: self.groups[group].scaled(s), at, size, shape, belt: None };
                (group * 256 + mat as usize, piece)
            })
            .collect();
        for (k, belt) in self.belts.into_iter().enumerate() {
            let belt = belt.scaled(s);
            // Links ride a little up and down as they run; the box must hold every phase.
            let shape = belt.shape(0, false);
            let (at, size) = shape.bounds();
            let piece = Piece { slot: Slot::Metal, motion: Motion::Tread, at, size, shape, belt: Some(belt) };
            pieces.push((usize::MAX - k, piece));
        }
        (pieces, cast)
    }
}

/// The normal of a loop of points, whichever way it bends.
fn newell(points: impl Iterator<Item = Vec3> + Clone) -> Vec3 {
    let next = points.clone().skip(1).chain(points.clone().take(1));
    points.zip(next).map(|(a, b)| a.cross(b)).sum::<Vec3>().normalize_or_zero()
}

type Corner = (Vec3, Vec3);

/// `corners` as triangles with no edge longer than `longest`.
fn triangles(corners: &[Corner], normal: Vec3, longest: f32) -> Vec<[Corner; 3]> {
    let mut todo = Vec::new();
    // Cut ears off until a triangle is left; for the common convex face that is a fan.
    let mut left: Vec<Corner> = corners.to_vec();
    while left.len() > 3 {
        let n = left.len();
        let ear = (0..n)
            .find(|&k| {
                let (a, b, c) = (left[(k + n - 1) % n].0, left[k].0, left[(k + 1) % n].0);
                let inside =
                    |p: Vec3| [(a, b), (b, c), (c, a)].iter().all(|&(u, v)| (v - u).cross(p - u).dot(normal) > 1e-7);
                (b - a).cross(c - b).dot(normal) > 1e-9 && !left.iter().any(|&(p, _)| inside(p))
            })
            .unwrap_or(0);
        todo.push([left[(ear + n - 1) % n], left[ear], left[(ear + 1) % n]]);
        left.remove(ear);
    }
    if let [a, b, c] = left[..] {
        todo.push([a, b, c]);
    }
    let mut out = Vec::new();
    while let Some(t) = todo.pop() {
        let len = |k: usize| t[k].0.distance_squared(t[(k + 1) % 3].0);
        // Compared in steps, so that a last digit another machine rounds otherwise can't change
        // which edge is cut, and with it the order of the stored shade.
        let step = |k: usize| (len(k) * 500.0).round() as i64;
        let k = (0..3).max_by_key(|&k| step(k)).expect("three edges");
        if len(k) <= longest * longest * 1.0003 {
            out.push(t);
            continue;
        }
        let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
        let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1).normalize());
        todo.extend([[a, mid, c], [mid, b, c]]);
    }
    out
}

/// The colour of the vertex at `p` of `f`: its paint, worn, dusty, and shaded by how much of
/// the sky is `open` to it.
fn finish_color(fin: &Finish, f: &Face, p: Vec3, n: Vec3, open: f32) -> Vec3 {
    let mut c = f.tint;
    // Only the sculpted finishes hold their whole colour here; on the others it multiplies the
    // slot's own.
    let own = matches!(f.slot, Slot::Paint | Slot::Metal | Slot::Matte | Slot::Glass);
    // Paint fades unevenly over a metre or two, and no two plates came out of the shop alike.
    c *= 1.0 + (noise3(p * 0.7) - 0.5) * 0.12;
    if f.block != usize::MAX && f.wear > 0.0 {
        c *= 1.0 + (scatter(f.block as u32 ^ 0x51ed) - 0.5) * 0.14;
    }
    // Hands, boots and branches rub the same few edges down to the metal; the rest only catch
    // the light.
    if f.edge {
        let often = ((noise3(p * 0.9 + 7.0) - 0.52) * 5.0).clamp(0.0, 1.0);
        let rubbed = often * (0.5 + 0.5 * noise3(p * 4.1 + 3.0)) * f.wear;
        c = (c * 1.2).lerp(if own { fin.bare } else { c * 1.4 }, rubbed);
    }
    // Oil and soot gather where neither rain nor a cloth gets to.
    if matches!(f.slot, Slot::Paint | Slot::Metal) {
        let shut = ((0.72 - open) * 2.2).clamp(0.0, 1.0) * (0.55 + 0.45 * noise3(p * 1.7 + 51.0));
        c = c.lerp(c * Vec3::new(0.44, 0.38, 0.31), shut);
    }
    if f.slot != Slot::Glow {
        let low = (-(p.y.max(0.0)) / fin.dust_height).exp();
        let top = n.y.max(0.0) * noise3(p * 1.1 + 31.0) * 0.35;
        let dust = ((low * (0.6 + 0.6 * noise3(p * 2.3 + 13.0)) + top) * fin.dusty).clamp(0.0, 0.85);
        // Whoever looks out of a window wipes it.
        let dust = if f.slot == Slot::Glass { dust * 0.3 } else { dust };
        c = if own { c.lerp(fin.dust, dust) } else { c * Vec3::ONE.lerp(Vec3::new(0.86, 0.80, 0.70), dust) };
    }
    c * (0.3 + 0.7 * open)
}

/// How much of the sky over a surface at `p` facing `n` is open, 0 to 1: rays spread over the
/// half sphere, against the boxes of the solids near it. Inside a box that its solid doesn't fill,
/// as a slope is in its wedge's, that solid says nothing.
fn sky(fin: &Finish, blocks: &[&Block], p: Vec3, n: Vec3) -> f32 {
    const RAYS: usize = 24;
    let (t, b) = n.any_orthonormal_pair();
    let mut around = Vec::with_capacity(blocks.len());
    for b in blocks {
        let o = b.to_box.transform_point3(p);
        match (o.abs().max_element() < 0.5, b.full) {
            (true, true) => return 0.0,
            (true, false) => {}
            _ => around.push((o, b.to_box.matrix3)),
        }
    }
    let mut open = 0.0;
    for k in 0..RAYS {
        // A sunflower spread, weighted toward the normal as light from the sky is.
        let r2 = (k as f32 + 0.5) / RAYS as f32;
        let (r, a) = (r2.sqrt(), k as f32 * 2.399_963);
        let d = t * (r * a.cos()) + b * (r * a.sin()) + n * (1.0 - r2).sqrt();
        let mut near = 1.0f32;
        for &(o, to_box) in &around {
            let v = Vec3::from(to_box * bevy::math::Vec3A::from(d * fin.reach));
            let (mut enter, mut leave) = (0.0f32, near);
            for axis in 0..3 {
                let (o, v) = (o[axis], v[axis]);
                if v.abs() < 1e-9 {
                    if o.abs() > 0.5 {
                        leave = -1.0;
                    }
                    continue;
                }
                let (x, y) = ((-0.5 - o) / v, (0.5 - o) / v);
                (enter, leave) = (enter.max(x.min(y)), leave.min(x.max(y)));
            }
            if enter < leave {
                near = enter;
            }
        }
        // The ground takes light too, but throws some back.
        if d.y < -1e-3 {
            near = near.min(0.45 + 0.55 * (p.y / (-d.y * fin.reach)).min(1.0));
        }
        open += near;
    }
    open / RAYS as f32
}

/// Smooth value noise in space, 0 to 1, a cell a metre.
fn noise3(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let f = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let at = |x: i32, y: i32, z: i32| {
        let (x, y, z) = (i.x as i32 + x, i.y as i32 + y, i.z as i32 + z);
        scatter(
            (x as u32).wrapping_mul(0x8da6_b343)
                ^ (y as u32).wrapping_mul(0xd816_3841)
                ^ (z as u32).wrapping_mul(0xcb1a_b31f),
        )
    };
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let plane = |z: i32| lerp(lerp(at(0, 0, z), at(1, 0, z), f.x), lerp(at(0, 1, z), at(1, 1, z), f.x), f.y);
    lerp(plane(0), plane(1), f.z)
}

/// A number from 0 to 1 out of `n`, for variety that is the same every time.
fn scatter(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9e37_79b9) ^ 0x85eb_ca6b;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    (x & 0xffff) as f32 / 65535.0
}

/// A track belt: links on a loop round the wheels.
struct Belt {
    x: f32,
    width: f32,
    /// The loop `(z, y)` the links ride on, one closed polygon.
    path: Vec<Vec2>,
    tint: Vec3,
}

/// How far the belt moves over all its phases, in drawn metres; the same for every vehicle, so
/// that `procanim::tread_phase` runs any belt at the speed of the ground.
const RUN: f32 = crate::surface::TREAD_PITCH;

impl Belt {
    fn new(x: f32, width: f32, wheels: &[(f32, f32, f32)], tint: Vec3) -> Belt {
        let round = |&(z, y, r): &(f32, f32, f32)| {
            (0..20).map(move |k| Vec2::new(z, y) + Vec2::from_angle(k as f32 * TAU / 20.0) * r)
        };
        let mut points: Vec<Vec2> = wheels.iter().flat_map(round).collect();
        // The belt pulls tight: the convex outline of the wheels, anticlockwise.
        points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        let half = |points: &mut dyn Iterator<Item = Vec2>| {
            let mut hull: Vec<Vec2> = Vec::new();
            for p in points {
                while hull.len() > 1
                    && (hull[hull.len() - 1] - hull[hull.len() - 2]).perp_dot(p - hull[hull.len() - 1]) <= 1e-6
                {
                    hull.pop();
                }
                hull.push(p);
            }
            hull.pop();
            hull
        };
        let mut path = half(&mut points.iter().copied());
        path.extend(half(&mut points.iter().rev().copied()));
        Belt { x, width, path, tint }
    }

    fn scaled(self, s: f32) -> Belt {
        Belt { x: self.x * s, width: self.width * s, path: self.path.iter().map(|p| p * s).collect(), ..self }
    }

    /// The links at `phase`: two to every `RUN`, every other one with a guide horn, so the run
    /// shows at speed. Rolling forward, the links on the ground go back and the top run forward.
    fn shape(&self, phase: usize, far: bool) -> Shape {
        let n = self.path.len();
        let edge = |k: usize| (self.path[k], self.path[(k + 1) % n]);
        let length: f32 = (0..n).map(|k| edge(k).0.distance(edge(k).1)).sum();
        // A whole number of pairs; each pitch is stretched to fit.
        let links = 2 * (length / RUN).round().max(2.0) as usize;
        let pitch = length / links as f32;
        let at = |s: f32| {
            let mut s = s.rem_euclid(length);
            for k in 0..n {
                let (a, b) = edge(k);
                let d = a.distance(b);
                if s <= d || k == n - 1 {
                    let along = (b - a) / d;
                    return (a + along * s, along);
                }
                s -= d;
            }
            unreachable!("the last edge takes the rest")
        };
        let mut shape = Shape::default();
        let top = self.path.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        // Anticlockwise in (z, y) the lower run goes toward +Z; the ground takes it back.
        let shift = -(phase as f32) / TREAD_PHASES as f32 * 2.0 * pitch;
        for k in 0..links {
            let s = k as f32 * pitch + shift;
            let ((a, _), (b, _)) = (at(s - pitch * 0.485), at(s + pitch * 0.485));
            let along = (b - a).normalize_or(Vec2::X);
            // Out of the loop is to the right of the way round it.
            let out = Vec2::new(along.y, -along.x);
            let mid = (a + b) / 2.0;
            // The top run is in the shade of the hull and the skirts.
            let light = 1.0 - 0.5 * (mid.y / top).clamp(0.0, 1.0);
            let tint = self.tint * light * (0.9 + 0.2 * scatter(k as u32 % 7));
            let (half, thick) = (a.distance(b) / 2.0, self.width * 0.13);
            let mut slab = |x0: f32, x1: f32, back: f32, front: f32, lo: f32, hi: f32, tint: Vec3| {
                let p = |x: f32, s: f32, h: f32| {
                    let v = mid + along * s + out * h;
                    Vec3::new(self.x + x, v.y, v.x)
                };
                let (w, u) = (Vec3::new(0.0, along.y, along.x), Vec3::new(0.0, out.y, out.x));
                for (n, quad) in [
                    (u, [p(x0, back, hi), p(x0, front, hi), p(x1, front, hi), p(x1, back, hi)]),
                    (w, [p(x0, front, lo), p(x1, front, lo), p(x1, front, hi), p(x0, front, hi)]),
                    (-w, [p(x0, back, lo), p(x0, back, hi), p(x1, back, hi), p(x1, back, lo)]),
                    (Vec3::X, [p(x1, back, lo), p(x1, back, hi), p(x1, front, hi), p(x1, front, lo)]),
                    (Vec3::NEG_X, [p(x0, back, lo), p(x0, front, lo), p(x0, front, hi), p(x0, back, hi)]),
                ] {
                    let i = quad.map(|q| shape.push(q, n, n, tint));
                    let flat = (quad[1] - quad[0]).cross(quad[2] - quad[0]).dot(n) > 0.0;
                    let order = if flat { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] };
                    shape.index.extend(order.map(|o| i[o]));
                }
            };
            let w = self.width / 2.0;
            // From far off the links' own shades tell the run.
            let plain = tint * if k % 2 == 0 { 1.5 } else { 1.0 };
            slab(-w, w, -half, half, -thick * 0.5, thick * 0.6, if far { plain } else { tint });
            if far {
                continue;
            }
            // Two rubber pads, one bar wider than the other so each link reads as a link.
            let pad = if k % 2 == 0 { 0.62 } else { 0.4 };
            slab(-w * 0.92, -w * 0.08, -half * pad, half * pad, thick * 0.6, thick * 1.3, tint * 1.5);
            slab(w * 0.08, w * 0.92, -half * pad, half * pad, thick * 0.6, thick * 1.3, tint * 1.5);
        }
        shape
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sculpted model stands for a def, is closed over real numbers, and keeps to its
    /// budget: triangles for phones, pieces because each is a draw.
    #[test]
    fn sculpted_models_are_sound_and_within_budget() {
        let mut heavy = Vec::new();
        for (k, &Model { name, .. }) in MODELS.iter().enumerate() {
            // The drone on a fibre is a second look of the plain one.
            let name = if name == WIRED_FPV { "AOC FPV Drone" } else { name };
            let def = def(name);
            assert!(def.is_some() || MODELS[k].body.is_some(), "no def is called {name}");
            let radius = def.map_or(MODELS[k].radius, |d| d.radius.to_f32());
            let built = built(k);
            let pieces = &built.near;
            let triangles: usize = pieces.iter().map(|p| p.shape.index.len() / 3).sum();
            let each: Vec<_> = pieces.iter().map(|p| (p.slot, p.shape.index.len() / 3)).collect();
            let far: usize = built.far.iter().map(|s| s.index.len() / 3).sum();
            println!("{name}: {} pieces, {triangles} triangles, {far} far off: {each:?}", pieces.len());
            if far * 3 >= triangles && far >= 1_000 {
                heavy.push(format!("{name} keeps {far} of {triangles} triangles far off"));
            }
            // A crowd stands for as many soldiers of five pieces each.
            let (most, draws) = match radius {
                _ if def.is_some_and(|d| d.crowd > 0) => (20_000, 32),
                // The one ship, of which a mission has one.
                _ if name == "APA Flagship" => (45_000, 40),
                r if r > 5.0 => (32_000, 24),
                // The biggest tanks, of which there are never many.
                r if r > 4.0 => (24_000, 20),
                _ => (20_000, 20),
            };
            if triangles > most {
                heavy.push(format!("{name} has {triangles} triangles"));
            }
            assert!(pieces.len() <= draws, "{name} has {} pieces", pieces.len());
            for p in pieces {
                assert!(!p.shape.index.is_empty(), "{name}: a {:?} piece came out empty", p.slot);
                let numbers = p.shape.pos.iter().chain(&p.shape.normal).chain(&p.shape.color);
                assert!(numbers.into_iter().all(|v| v.is_finite()), "{name}: not a number");
                assert!(
                    p.shape.normal.iter().all(|n| (n.length() - 1.0).abs() < 1e-3),
                    "{name}: a normal isn't a unit"
                );
                assert!(p.shape.color.iter().all(|c| c.min_element() >= 0.0), "{name}: a negative colour");
            }
        }
        assert!(heavy.is_empty(), "{heavy:#?}");
    }

    /// The tangents worked out from the map's lie are those the usual way finds from triangles.
    #[test]
    fn tangents_lie_along_the_map() {
        let of = |m: &Mesh| match m.attribute(Mesh::ATTRIBUTE_TANGENT) {
            Some(bevy::mesh::VertexAttributeValues::Float32x4(t)) => t.clone(),
            _ => panic!("no tangents"),
        };
        let (mut all, mut off, mut side) = (0, 0, 0);
        for name in ["EU Aegis Tank", "GLA Supply Stash", "APA Gatling Turret"] {
            let Some(k) = model_of(name) else { continue };
            for p in built(k as usize).near {
                let mine = p.shape.mesh(p.at, p.size);
                let mut usual = mine.clone();
                usual.generate_tangents().unwrap();
                for (a, b) in of(&mine).into_iter().zip(of(&usual)) {
                    all += 1;
                    side += (a[3] != b[3]) as usize;
                    off += (Vec3::from_slice(&a).dot(Vec3::from_slice(&b)) < 0.9) as usize;
                }
            }
        }
        // Where faces mapped along different axes share a rounded corner the two may differ.
        assert!(
            all > 10_000 && off * 20 < all && side * 1000 < all,
            "{off} of {all} tangents are off, {side} mirrored"
        );
    }

    /// Every muzzle is the front end of something drawn, those of either side match, and they fire
    /// in turn from side to side.
    #[test]
    fn muzzles_lie_at_the_ends_of_barrels() {
        let mut found = 0;
        for (k, m) in MODELS.iter().enumerate() {
            let all = muzzles(m.name, m.radius);
            if all.is_empty() {
                continue;
            }
            found += 1;
            let near = built(k).near;
            let ends = |at: Vec3| {
                let beside = |p: &Vec3| (p.x - at.x).hypot(p.y - at.y) < 0.35;
                near.iter().flat_map(|p| &p.shape.pos).filter(|p| beside(p)).any(|p| (p.z - at.z).abs() < 0.3)
            };
            for (n, a) in all.iter().enumerate() {
                assert!(ends(a.at), "{}: nothing ends at {}", m.name, a.at);
                if a.mount != Mount::Middle {
                    continue;
                }
                let other = Vec3::new(-a.at.x, a.at.y, a.at.z);
                assert!(all.iter().any(|b| b.at.distance(other) < 1e-3), "{}: {} alone", m.name, a.at);
                let next = all[(n + 1) % all.len()].at;
                assert!(a.at.x == 0.0 || next.x == 0.0 || a.at.x * next.x < 0.0, "{}: one side twice", m.name);
            }
        }
        assert!(found >= 15, "{found}");
        // Three men on their own feet, and the side the gunship turns to what it circles.
        let site = muzzles("GLA Rocket Site", 6.43);
        assert!(site.len() == 3 && site.iter().all(|m| matches!(m.mount, Mount::About(p) if p != Vec3::ZERO)));
        let ship = muzzles("EU Gunship", 6.0);
        assert!(ship.len() == 2 && ship.iter().all(|m| m.mount == Mount::Hull && m.at.x < -2.0));
        for (name, n) in
            [("APA Gatling Tank", 2), ("APA Heavy Tank", 2), ("APA Colossus Tank", 2), ("GLA Gun Truck", 4)]
        {
            assert_eq!(muzzles(name, 3.0).len(), n, "{name}");
        }
    }

    /// The stored shade is what the models cast today; with `G2_BAKE` set, it is written anew.
    #[test]
    fn the_stored_shade_is_the_models_own() {
        let casts: Vec<Vec<u8>> = std::thread::scope(|s| {
            let jobs: Vec<_> = MODELS
                .iter()
                .flat_map(|m| [(m, false), (m, true)])
                .map(|(m, far)| s.spawn(move || m.cast(far, None).1))
                .collect();
            jobs.into_iter().map(|j| j.join().unwrap()).collect()
        });
        if std::env::var_os("G2_BAKE").is_some() {
            let bytes: Vec<u8> = casts.iter().flat_map(|c| [&(c.len() as u32).to_le_bytes()[..], c].concat()).collect();
            std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/sculpt/shade.bin"), bytes).unwrap();
            return;
        }
        for (k, cast) in casts.iter().enumerate() {
            let name = MODELS[k / 2].name;
            let stored = stored(k / 2, k % 2 == 1).unwrap_or_default();
            assert!(
                stored.len() == cast.len() && stored.iter().zip(cast).all(|(a, b)| a.abs_diff(*b) <= 12),
                "{name} has changed: run G2_BAKE=1 cargo test --release -p g2-client shade"
            );
        }
    }

    /// What spins or swings does so about an axis through itself: a dish turns on its own mast
    /// and doesn't circle the yard.
    #[test]
    fn what_turns_turns_on_the_spot() {
        let mut astray = Vec::new();
        for p in all_parts() {
            let Prim::Sculpt { model, .. } = p.prim else { continue };
            if let Motion::Prop { pivot, .. } = p.motion {
                let off = Vec2::new(p.at.x - pivot.x, p.at.y - pivot.y).length();
                if off > p.size.x.max(p.size.y) * 0.25 {
                    astray.push(format!("{}: {off:.2} beside {pivot}", MODELS[model as usize].name));
                }
            }
            let (Motion::Spin { pivot, .. } | Motion::Flag { pole: pivot, .. }) = p.motion else { continue };
            let off = Vec2::new(p.at.x - pivot.x, p.at.z - pivot.z).length();
            if off > p.size.x.max(p.size.z) * if matches!(p.motion, Motion::Flag { .. }) { 5.0 } else { 0.5 } {
                astray.push(format!("{}: {:.2} beside {pivot}", MODELS[model as usize].name, off));
            }
        }
        assert!(astray.is_empty(), "{astray:#?}");
    }

    /// A bevelled box is closed: its triangles' area vectors sum to nothing, and every one of
    /// them faces away from the middle.
    #[test]
    fn a_solid_is_closed_and_faces_out() {
        for mirrored in [false, true] {
            let mut c = Clay::new(false);
            c.bevel = 0.1;
            let flip = Vec3::new(if mirrored { -1.0 } else { 1.0 }, 1.0, 1.0);
            c.within(Affine3A::from_scale(flip), |c| {
                c.tapered(0.0, [-1.0, 1.0, -2.0, 2.0], 1.0, [-0.5, 0.5, -1.0, 1.5])
            });
            let whole: Vec3 = c
                .faces
                .iter()
                .map(|f| {
                    let p: Vec<Vec3> = f.corners.iter().map(|c| c.0).collect();
                    let centre = p.iter().sum::<Vec3>() / p.len() as f32;
                    assert!(f.normal.dot(centre - Vec3::Y * 0.5) > 0.0, "a face looks in");
                    (1..p.len() - 1).map(|k| (p[k] - p[0]).cross(p[k + 1] - p[0])).sum::<Vec3>()
                })
                .sum();
            assert!(whole.length() < 1e-3, "it leaks: {whole}");
        }
    }
}
