//! Which of our models (`sculpt/town.rs`) stands for each building of an imported map, how large
//! and which way round. The sim knows a house by its walls and one of three sizes
//! (`Rules::civilian_for`); what it looks like goes by its template's name.

use std::collections::BTreeMap;

use bevy::prelude::*;
use g2_maps::MapFile;

use crate::models::Part;
use crate::sculpt;

/// How a building is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub at: Vec2,
    pub yaw: f32,
    /// How far above the ground: on top of another.
    pub lift: f32,
    model: u8,
    /// Half its length and depth, and its height, in world units.
    size: [f32; 3],
    /// How many copies stand side by side and behind one another to fill it.
    rows: (u32, u32),
    /// Whether snow lies on it.
    snow: bool,
}

/// The looks of a map's buildings.
#[derive(Default)]
pub struct Town {
    /// By where they stand in the sim, whose entities have no name for what they were on the map.
    houses: BTreeMap<(i64, i64), Stand>,
    /// What nobody can live in.
    pub landmarks: Vec<Stand>,
    /// The cars of each train that runs (`trains.rs`), the engine first.
    pub trains: Vec<Vec<Stand>>,
}

/// The models that may stand for a template, one picked by where the building stands: the first
/// whose name `template` begins with. Ours are drawn after what each is, never after its look.
const LOOKS: &[(&str, &[&str])] = &[
    // The north.
    ("GermanTownHouse1", &["Timbered House", "Plastered House"]),
    ("GermanTownHouse2", &["Plastered House", "Timbered House"]),
    ("GermanPub", &["Inn"]),
    ("GermanCotage", &["Chalet"]),
    ("GermanWindMill", &["Windmill"]),
    ("GermanTownHall", &["Town Hall"]),
    ("GermanMuseum", &["Town Hall"]),
    ("GermanCastle", &["Town Hall"]),
    ("EuropeanMuseum", &["Town Hall"]),
    ("FarmHouse", &["Plastered House"]),
    ("Chalet", &["Chalet"]),
    ("RiverHouse", &["Chalet"]),
    ("Barn", &["Barn"]),
    ("AmericanHome", &["Chalet"]),
    ("AmericanShop01", &["High-Rise"]),
    ("AmericanShop", &["Shop House", "Corner Shop"]),
    ("AmericanDriveInSnacks", &["Store"]),
    ("AmericanDriveInEntrance", &["Shop House"]),
    ("AmericanHangar", &["Hangar"]),
    ("AmericanAirport", &["Hangar"]),
    ("EuropeanParkingGarage", &["Flats"]),
    ("EuroHighrise", &["High-Rise"]),
    ("CINE_EuroHighrise", &["High-Rise"]),
    ("CivilianHighrise", &["High-Rise"]),
    ("Greek", &["Merchant's House"]),
    ("Crypt", &["Domed Hall"]),
    ("EnglishTVStatio", &["Offices"]),
    ("ConvienceStore", &["Corner Shop", "Shop House"]),
    // The far east.
    ("AsianApartment01", &["High-Rise"]),
    ("AsianApartment", &["Flats"]),
    ("AsiaApartment", &["High-Rise"]),
    ("AsianHotel", &["High-Rise"]),
    ("AsianOffice", &["Offices"]),
    ("AsianSkyScraper", &["Offices"]),
    ("AsianBank", &["Offices"]),
    ("AsianTVStation", &["Offices"]),
    ("AsianMegaHotel", &["Offices"]),
    ("InternationalHotel", &["Offices"]),
    ("OceanConventionCenter", &["Offices"]),
    ("AsianMegaMall", &["Offices"]),
    ("AsianRetailStore", &["Shop House", "Corner Shop"]),
    ("AsianArcade", &["Corner Shop", "Shop House"]),
    ("AsianNightClub", &["Store"]),
    ("AsianDealership", &["Store"]),
    ("AsianElectricRetail", &["Store"]),
    ("AsianTrainStation", &["Warehouse"]),
    ("Subway", &["Corner Shop"]),
    ("AsiaGovernmentBuilding", &["Ministry"]),
    ("AsiaTownHall", &["Temple"]),
    ("ChinaRetail", &["Tea House"]),
    ("ChineeseSpyPost", &["Tea House"]),
    ("ChineeseFireworksFactory", &["Shop House"]),
    ("ForbiddenCityWall", &["Rampart"]),
    ("ForbiddenCity", &["Temple"]),
    ("TempleOfHeaven", &["Temple"]),
    ("TiananmenGate", &["Temple"]),
    ("FortressWall", &["Rampart"]),
    // The desert.
    ("MogadishuHighrise", &["Tenement"]),
    ("CINE_M", &["Tenement"]),
    ("MogadishuTower", &["Minaret"]),
    ("StanTallTower", &["Minaret"]),
    ("StanWatchTowerTall", &["Minaret"]),
    ("TallTower", &["Minaret"]),
    ("MogadishuDome", &["Domed Hall"]),
    ("MogadishuArchedHouse", &["Courtyard House", "Yard House"]),
    ("MogadishuGarage", &["Town House", "Courtyard House"]),
    ("MogadishuShop", &["Courtyard House", "Yard House", "Town House"]),
    ("MogadishuSmallApartment", &["Yard House", "Courtyard House"]),
    ("MogadishuHouse02", &["Urban Block", "Bazaar House"]),
    ("MogadishuHouse05", &["Merchant's House", "Bazaar House"]),
    ("MogadishuHouse10", &["Bazaar House", "Merchant's House"]),
    ("MogadishuHouse13", &["Urban Block"]),
    ("MogadishuHouse17", &["Merchant's House", "Town House"]),
    ("MogadishuHouse", &["Courtyard House", "Yard House"]),
    ("StanApartment02", &["Urban Block", "Bazaar House"]),
    ("StanApartment", &["Urban Block"]),
    ("StanHotel", &["Urban Block"]),
    ("StanGasStation", &["Filling Station"]),
    ("StanHanger", &["Hangar"]),
    ("CINE_StanSovietOffice", &["Ministry"]),
    ("StanSovietOffice", &["Ministry"]),
    ("StanTownHall", &["Domed Hall"]),
    ("StanSchoolhouse", &["Courtyard House"]),
    ("StanRestaurant", &["Merchant's House", "Bazaar House"]),
    ("StanConvenienceStore", &["Bazaar House", "Merchant's House", "Town House"]),
    ("StanSmallRetail", &["Bazaar House", "Merchant's House"]),
    ("MidEastCathedral", &["Domed Hall"]),
    ("Shack", &["Shanty"]),
    // States and their works.
    ("SovietGovernmentBuildingSmall", &["Flats"]),
    ("Soviet", &["Ministry"]),
    ("SecretLab", &["Ministry"]),
    ("CivilianTEROutPost", &["Bunker"]),
    ("CBGerbl", &["Tenement"]),
    ("CBNuke", &["Refinery"]),
    ("IndustrialBuilding", &["Warehouse"]),
    ("WaterfrontWherehouse", &["Warehouse"]),
    ("OilRefinery", &["Refinery"]),
    ("WaterPlant", &["Refinery"]),
    ("GasStorageFacility", &["Refinery"]),
    ("ValveStation", &["Refinery"]),
    ("GasStation03", &["Corner Shop"]),
    ("GasStation", &["Filling Station"]),
    // Armies.
    ("GuardTower", &["Guard Tower"]),
    ("WoodTower", &["Guard Tower"]),
    ("WatchTower", &["Guard Tower"]),
    ("QuonsetHut", &["Hangar"]),
    ("VehicleHanger", &["Hangar"]),
    ("AirfieldHanger", &["Hangar"]),
    ("CivilianAirport", &["Hangar"]),
    ("CivilianHangar", &["Hangar"]),
    ("CivilianBunker", &["Bunker"]),
    ("NukeBunker", &["Bunker"]),
    ("Tent", &["Tent"]),
    ("GrassHut", &["Grass Hut"]),
    ("Outhouse", &["Outhouse"]),
    // What nobody lives in (`g2_maps::landmark`).
    ("ShippingContainer", &["Red Container", "Blue Container", "Green Container"]),
    ("Crane", &["Gantry Crane"]),
    ("CargoLoadingCranes", &["Gantry Crane"]),
    ("WaterTower", &["Water Tower"]),
    ("GasStorageTank", &["Gas Tanks"]),
    ("OilStorageTank", &["Oil Tank"]),
    ("StanOilTank", &["Oil Tank"]),
    ("TrainTunnel", &["Tunnel Mouth"]),
    ("TrainTank", &["Tank Wagon"]),
    ("TrainCoal", &["Coal Wagon"]),
    ("TrainCarFlat", &["Flat Wagon"]),
    ("TrainCarRocket", &["Flat Wagon"]),
    ("TrainCar", &["Goods Wagon"]),
    ("TrainCab", &["Brake Van"]),
    ("TrainEngine", &["Locomotive"]),
];

/// The sides' own buildings come under a general's name too.
const ENDS: &[(&str, &[&str])] = &[
    ("_ChinaBunker", &["Bunker"]),
    ("ChinaBunker", &["Bunker"]),
    ("Boss_Bunker", &["Bunker"]),
    ("AmericaFireBase", &["Bunker"]),
    ("GLAPalace", &["Domed Hall"]),
];

/// Models that make a street or a longer hall when they stand in a row.
const ROWS: &[&str] = &[
    "Flats",
    "Tenement",
    "Warehouse",
    "Rampart",
    "Shop House",
    "Corner Shop",
    "Store",
    "Oil Tank",
    "Refinery",
    "Hangar",
    "Offices",
    "Urban Block",
    "Bazaar House",
    "Merchant's House",
    "High-Rise",
    "Barn",
    "Courtyard House",
    "Yard House",
    "Grass Hut",
    "Temple",
];

fn looks(template: &str) -> Option<&'static [&'static str]> {
    let begins = LOOKS.iter().find(|(name, _)| template.starts_with(name));
    begins.or_else(|| ENDS.iter().find(|(name, _)| template.ends_with(name))).map(|&(_, l)| l)
}

impl Stand {
    /// `template`'s, on a box `size` (half its length the way it faces, half its width, its height)
    /// turned by `angle` from the map's X toward its north.
    fn of(template: &str, at: Vec2, angle: f32, size: [f32; 3]) -> Option<Stand> {
        let choice = looks(template)?;
        // Not the raw bits: neighbours in a street differ by a few in the last places only.
        let pick = (at.x * 7.13 + at.y * 3.71).rem_euclid(choice.len() as f32) as usize;
        let name = choice[pick.min(choice.len() - 1)];
        let model = sculpt::model_of(name)?;
        let own = sculpt::body(model)?;
        let [long, wide, high] = size;
        // Our fronts are on the long side.
        let (long, wide, yaw) =
            if long >= wide { (long, wide, angle) } else { (wide, long, angle + std::f32::consts::FRAC_PI_2) };
        let rows = |to: f32, own: f32| if ROWS.contains(&name) { (to / own).round().max(1.0) } else { 1.0 };
        // Copies are scaled as a whole first: a block twice as wide and deep is a larger block, but
        // one only twice as wide is two.
        let most = if name == "Temple" { f32::MAX } else { 1.3 };
        let whole = (wide / own[1]).clamp(0.7, most);
        let (nx, nz) = (rows(long, own[0] * whole), rows(wide, own[1] * whole));
        let (sx, sz) = (long / nx / own[0], wide / nz / own[1]);
        let mean = (sx * sz).sqrt();
        let high = high.clamp(own[2] * mean * 0.75, own[2] * mean * 1.5);
        Some(Stand { at, yaw, lift: 0.0, model, size: [long, wide, high], rows: (nx as u32, nz as u32), snow: false })
    }

    /// Turns its front to `there` if that lies behind it.
    fn face(&mut self, there: Vec2) {
        let front = Vec2::new(self.yaw.sin(), self.yaw.cos());
        if front.dot(there - self.at) < 0.0 {
            self.yaw += std::f32::consts::PI;
        }
    }

    pub fn model(&self) -> u8 {
        self.model
    }

    pub fn name(&self) -> &'static str {
        sculpt::name(self.model)
    }

    pub fn height(&self) -> f32 {
        self.size[2]
    }

    /// Half its length and depth.
    pub fn half(&self) -> Vec2 {
        Vec2::new(self.size[0], self.size[1])
    }

    /// Whether the point `off` from its middle is on it or within `margin` of it.
    pub fn covers(&self, off: Vec3, margin: f32) -> bool {
        let p = self.turn().inverse() * off;
        p.x.abs() <= self.size[0] + margin && p.z.abs() <= self.size[1] + margin
    }

    pub fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    /// Its parts about its middle, before it is turned.
    pub fn parts(&self) -> Vec<Part> {
        let (nx, nz) = self.rows;
        let half = Vec2::new(self.size[0] / nx as f32, self.size[1] / nz as f32);
        let size = [half.x, half.y, self.size[2]];
        let mut one = sculpt::parts_in(self.model, size);
        one.extend(sculpt::snow_in(self.model, size).filter(|_| self.snow));
        let mut out = Vec::with_capacity(one.len() * (nx * nz) as usize);
        for i in 0..nx {
            for j in 0..nz {
                let place = |k: u32, n: u32, half: f32| (2.0 * k as f32 + 1.0 - n as f32) * half;
                let by = Vec3::new(place(i, nx, half.x), 0.0, place(j, nz, half.y));
                out.extend(one.iter().map(|p| Part { at: p.at + by, motion: p.motion.moved(by), ..*p }));
            }
        }
        out
    }
}

fn key(at: g2_sim::Vec2) -> (i64, i64) {
    (at.x.0, at.y.0)
}

impl Town {
    pub fn of(file: Option<&MapFile>) -> Town {
        let Some(file) = file else { return Town::default() };
        let line = |r: &g2_maps::Road| [r.a, r.b].map(|p| Vec2::from(file.to_world(p.0, p.1)));
        let streets: Vec<_> = file.roads().iter().filter(|r| !r.name.contains("Track")).map(line).collect();
        let nearest = |to: &[[Vec2; 2]], p: Vec2| {
            let foot = |&[a, b]: &[Vec2; 2]| {
                let d = b - a;
                a + d * ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0)
            };
            to.iter().map(foot).min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
        };
        let per = g2_maps::SAGE_PER_WORLD as f32;
        let size = |s: &g2_maps::Footprint| [s.long / per, s.wide / per, s.height / per];
        let mut town = Town::default();
        for b in file.buildings() {
            let at = Vec2::new(b.house.at.x.to_f32(), b.house.at.y.to_f32());
            let Some(mut stand) = Stand::of(b.template, at, b.angle, size(&b.size)) else { continue };
            if let Some(road) = nearest(&streets, at) {
                stand.face(road);
            }
            stand.snow = file.snowy();
            town.houses.insert(key(b.house.at), stand);
        }
        for l in file.landmarks() {
            let at = Vec2::from(file.to_world(l.x, l.y));
            let Some(mut stand) = Stand::of(l.template, at, l.angle, size(&l.size)) else { continue };
            // Maps heap containers up; we don't read how high each lies.
            let on =
                |o: &&Stand| l.template.starts_with("ShippingContainer") && o.at.distance(at) < stand.size[1] * 1.6;
            stand.lift = town.landmarks.iter().filter(on).map(|o| o.lift + o.size[2]).fold(0.0, f32::max);
            stand.snow = file.snowy();
            town.landmarks.push(stand);
        }
        for t in file.trains() {
            let car = |(name, s): &(&str, g2_maps::Footprint)| {
                let stand = Stand::of(name, Vec2::ZERO, 0.0, size(s))?;
                Some(Stand { snow: file.snowy(), ..stand })
            };
            town.trains.push(t.cars.iter().filter_map(car).collect());
        }
        town
    }

    /// How the house that stands at `at` in the sim is drawn.
    pub fn house(&self, at: g2_sim::Vec2) -> Option<&Stand> {
        self.houses.get(&key(at))
    }

    /// Every model the map needs.
    pub fn models(&self) -> std::collections::BTreeSet<u8> {
        self.houses.values().chain(&self.landmarks).chain(self.trains.iter().flatten()).map(|s| s.model).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every building a map can have is drawn as something, and as something that needs no
    /// stretching out of shape: with `--nocapture` it prints by how much.
    #[test]
    fn every_template_has_a_look_that_fits_it() {
        let per = g2_maps::SAGE_PER_WORLD as f32;
        let mut off = Vec::new();
        for (template, s) in g2_maps::garrisonables().chain(g2_maps::landmarks()) {
            if template == "ParticleTestObject" {
                continue;
            }
            let Some(names) = looks(template) else {
                off.push(format!("{template} has no look"));
                continue;
            };
            for (k, name) in names.iter().enumerate() {
                let model = sculpt::model_of(name).unwrap_or_else(|| panic!("no model is called {name}"));
                let own = sculpt::body(model).expect("it can be stretched");
                // A place that picks this one.
                let at = Vec2::new((k as f32 + 0.5) / 7.13, 0.0);
                let stand = Stand::of(template, at, 0.0, [s.long / per, s.wide / per, s.height / per]).unwrap();
                assert_eq!(stand.model, model);
                let by = [stand.size[0] / stand.rows.0 as f32 / own[0], stand.size[1] / stand.rows.1 as f32 / own[1]];
                let (lean, mean) = (by[0] / by[1], (by[0] * by[1]).sqrt());
                println!("{template}: {} {:?} by {by:.2?}, {:.2}", *name, stand.rows, stand.size[2] / own[2]);
                // A wall is as good thick as thin.
                if *name != "Rampart" && !(0.62..1.6).contains(&lean) || mean < 0.38 {
                    off.push(format!("{template}: {} stretched by {by:.2?}", *name));
                }
            }
        }
        assert!(off.is_empty(), "{off:#?}");
    }

    /// A model fills the box it says it was shaped for, so a house stands where its walls are.
    #[test]
    fn models_fill_their_boxes() {
        let mut off = Vec::new();
        let named = LOOKS.iter().chain(ENDS).flat_map(|(_, l)| *l).collect::<std::collections::BTreeSet<_>>();
        for name in named {
            let model = sculpt::model_of(name).unwrap_or_else(|| panic!("no model is called {name}"));
            let own = sculpt::body(model).unwrap();
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for p in sculpt::parts_in(model, own) {
                // Sails sweep; aerials are thin.
                if p.motion == crate::models::Motion::Still {
                    (lo, hi) = (lo.min(p.at - p.size / 2.0), hi.max(p.at + p.size / 2.0));
                }
            }
            println!("{name}: {lo:.2} to {hi:.2}, box {own:?}");
            let near = |drawn: f32, own: f32| (-0.35 - own * 0.1..0.45 + own * 0.12).contains(&(drawn - own));
            let wide = name == &"Windmill" || near(hi.x, own[0]) && near(-lo.x, own[0]);
            if !(wide && near(hi.z, own[1]) && near(-lo.z, own[1]) && (0.9..1.6).contains(&(hi.y / own[2])))
                || lo.y < -0.25
            {
                off.push(format!("{name}: {lo:.2} to {hi:.2}, box {own:?}"));
            }
        }
        assert!(off.is_empty(), "{off:#?}");
    }

    /// Snow lies on a house's roof and not on its walls, and only where the map says it is winter.
    #[test]
    fn snow_lies_on_roofs() {
        for name in ["Timbered House", "High-Rise", "Goods Wagon"] {
            let model = sculpt::model_of(name).unwrap();
            let own = sculpt::body(model).unwrap();
            let bare = Stand { at: Vec2::ZERO, yaw: 0.0, lift: 0.0, model, size: own, rows: (2, 1), snow: false };
            let white = Stand { snow: true, ..bare };
            assert_eq!(white.parts().len(), bare.parts().len() + 2, "a layer for each copy of {name}");
            let layer = sculpt::snow_in(model, own).unwrap();
            assert!(layer.at.y + layer.size.y / 2.0 > own[2] * 0.6, "{name}: {layer:?}");
            assert!(layer.size.x > own[0] && layer.size.z > own[1], "{name}: {layer:?}");
        }
    }
}
