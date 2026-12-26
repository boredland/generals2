//! What the ground of an imported map is coloured: each of the original's terrain types has a tone
//! from a palette of ours, so grass is green in the Alps and straw in the desert.
//!
//! The tones were picked by measuring: a type's tone lies near the average colour of the original
//! texture (types that look alike share one), and `Fleck` says what is scattered over it. Only the
//! types' names are the original's, as they stand in its map files; no texture of it is used.

use std::collections::HashMap;
use std::sync::OnceLock;

use bevy::prelude::*;

use super::Ground;

/// What lies in patches over a tone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Fleck {
    Plain,
    /// Thin snow with the ground showing through.
    Frost,
    /// Fallen leaves.
    Leaves,
    /// Dry grass on sand.
    Tufts,
}

impl Fleck {
    /// Its colour (sRGB), the share of the ground it lies on, and how much it hides there.
    pub fn look(self) -> Option<(Vec3, f32, f32)> {
        match self {
            Fleck::Plain => None,
            Fleck::Frost => Some((Vec3::new(0.80, 0.81, 0.80), 0.45, 0.5)),
            Fleck::Leaves => Some((Vec3::new(0.34, 0.25, 0.17), 0.45, 0.6)),
            Fleck::Tufts => Some((Vec3::new(0.50, 0.48, 0.32), 0.35, 0.5)),
        }
    }
}

/// Tone (sRGB), what is scattered over it, and the terrain types that have it, in lower case.
#[rustfmt::skip]
const TONES: &[([u8; 3], Fleck, &str)] = &[
    // Grass
    ([100, 105, 45], Fleck::Frost, "grasslargetype1snow"),
    ([90, 98, 55], Fleck::Leaves, "grassmediumtype12leaves"),
    ([108, 114, 70], Fleck::Leaves, "grassmediumtype13leaves"),
    ([85, 100, 45], Fleck::Plain, "grassmediumtype37b grassmediumtype38a grassmediumtype8"),
    ([115, 125, 70], Fleck::Plain, "grass02 grassmediumtype10 grassmediumtype11 grassmediumtype11b grassmediumtype12 grassmediumtype14 \
         grassmediumtype21 grassmediumtype3 grassmediumtype30 grassmediumtype31 grassmediumtype37a \
         grassmediumtype37d grassmediumtype37f grassmediumtype37g grassmediumtype4 grassmediumtype7 \
         grassmediumtype9 grasstype1"),
    ([135, 140, 100], Fleck::Plain, "grasslargetype1 grassmediumtype13 grassmediumtype15 grassmediumtype17 grassmediumtype22 \
         grassmediumtype23 grassmediumtype24 grassmediumtype25 grassmediumtype26 grassmediumtype27 \
         grassmediumtype33 grassmediumtype37c grassmediumtype6"),
    ([155, 150, 85], Fleck::Plain, "grasslargetype2 grassmediumtype1 grassmediumtype10b grassmediumtype34 grassmediumtype37e"),
    ([130, 170, 105], Fleck::Plain, "grassmediumtype18"),
    ([150, 150, 115], Fleck::Plain, "cropstype1 grassmediumtype13light grassmediumtype16 grassmediumtype19 grassmediumtype2 \
         grassmediumtype20 grassmediumtype27olive grassmediumtype28 grassmediumtype5"),
    ([180, 160, 100], Fleck::Plain, "grassmediumtype32 grassmediumtype36"),
    ([175, 165, 130], Fleck::Plain, "grassmediumtype23brown"),
    ([205, 185, 125], Fleck::Plain, "grassmediumtype29 grassmediumtype35"),
    ([215, 190, 150], Fleck::Plain, "grassmediumtype27brown"),
    // Dirt
    ([100, 105, 90], Fleck::Plain, "dirtmediumtype1 dirtmediumtype2"),
    ([135, 105, 80], Fleck::Plain, "dirttype2 dirttype3"),
    ([145, 135, 120], Fleck::Plain, "dirtmediumtype14 dirtmediumtype5 dirttype1"),
    ([200, 165, 105], Fleck::Plain, "dirtmediumtype10 dirtmediumtype12 dirtmediumtype13"),
    ([155, 160, 155], Fleck::Plain, "dirtmediumtype6 dirtmediumtype7"),
    ([180, 160, 135], Fleck::Plain, "dirtmediumtype3"),
    ([205, 180, 135], Fleck::Plain, "dirtmediumtype11 dirtmediumtype8 dirtmediumtype9"),
    ([180, 185, 180], Fleck::Plain, "dirtmediumtype4"),
    // Sand
    ([125, 90, 75], Fleck::Plain, "sandtoxicspill3 sandtype1darker"),
    ([155, 125, 65], Fleck::Plain, "sandtype1dark sandtype3wet"),
    ([90, 135, 180], Fleck::Plain, "sandmediumtype9blue"),
    ([205, 160, 90], Fleck::Plain, "greecesand01 sandlargetype4 sandmediumtype11 sandmediumtype9 sandtoxicspill1 sandtoxicspill2 \
         sandtype1 sandtype3 sandtype3wavy sandtype6"),
    ([120, 160, 180], Fleck::Plain, "sandmediumtype9blue2"),
    ([185, 165, 125], Fleck::Plain, "sandlargetype1 sandmediumtype1 sandmediumtype2 sandmediumtype8 sandmediumtype9b sandtype2 \
         sandtype2wavy"),
    ([160, 180, 185], Fleck::Plain, "sandmediumtype9blue3"),
    ([220, 185, 125], Fleck::Plain, "sandlargetype2 sandlargetype3 sandlargetype3rocky1 sandlargetype3rocky2 sandlargetype3rocky3 \
         sandmediumtype10 sandmediumtype10brown sandmediumtype3 sandmediumtype5b sandmediumtype6 \
         sandmediumtype7 sandmediumtype7rocky sandmediumtype9snow sandtype4"),
    ([240, 195, 100], Fleck::Plain, "sandmediumtype5c"),
    ([235, 215, 160], Fleck::Plain, "sandlargetype3light sandmediumtype4 sandmediumtype5 sandmediumtype6light sandmediumtype7light \
         sandmediumtype9snow2"),
    ([245, 230, 195], Fleck::Plain, "sandmediumtype13 sandmediumtype13b sandmediumtype13c sandmediumtype13d sandmediumtype14light \
         sandmediumtype9snow3"),
    ([220, 235, 235], Fleck::Plain, "sandmediumtype9blue4"),
    ([230, 195, 130], Fleck::Tufts, "sandlargetype2grassy sandlargetype3grassy sandlargetype3rocky&grassy sandlargetype4grassy \
         sandmediumtype12grassy sandmediumtype13grassy2 sandmediumtype7grassy"),
    ([245, 245, 210], Fleck::Tufts, "sandmediumtype13grassy sandmediumtype13grassy3 sandmediumtype13grassy4 sandmediumtype5grassy \
         sandmediumtype7grassylight"),
    // Rock
    ([95, 90, 85], Fleck::Frost, "rocksmediumtype1snow2"),
    ([140, 130, 120], Fleck::Frost, "clifflargetype1snow cliffmediumtype17bsnowy"),
    ([170, 170, 155], Fleck::Frost, "cliffmediumtype15snow cliffmediumtype6snow rocksmediumtype1snow"),
    ([90, 70, 80], Fleck::Plain, "clifflargetype4"),
    ([115, 115, 80], Fleck::Plain, "clifflargetype3 clifflargetype5"),
    ([145, 145, 135], Fleck::Plain, "clifflargetype1 clifflargetype13 clifflargetype3b clifflargetype6 clifflargetype6b clifflargetype7 \
         clifflargetype8 cliffmediumtype1 cliffmediumtype10 cliffmediumtype10b cliffmediumtype11 \
         cliffmediumtype12 cliffmediumtype15 cliffmediumtype15b cliffmediumtype16 cliffmediumtype17 \
         cliffmediumtype17b cliffmediumtype2 cliffmediumtype21 cliffmediumtype23 cliffmediumtype3 \
         cliffmediumtype4 cliffmediumtype5 cliffmediumtype5b cliffmediumtype6 cliffmediumtype6b \
         cliffmediumtype7 cliffmediumtype8 cliffmediumtype8b cliffmediumtype9 rockstype1 rockstype3 \
         rockstype4"),
    ([120, 145, 165], Fleck::Plain, "rockstype3blue"),
    ([190, 160, 115], Fleck::Plain, "clifflargetype10 clifflargetype11 clifflargetype12 clifflargetype9 cliffmediumtype18 \
         cliffmediumtype19 cliffmediumtype20"),
    ([195, 180, 145], Fleck::Plain, "cliffmediumtype13 cliffmediumtype13b cliffmediumtype24b cliffmediumtype6c cliffmediumtype9b \
         rocksmediumtype1 rockstype2 rockstype5 rockstype6 rockstype7"),
    ([220, 165, 135], Fleck::Plain, "rockstype5b"),
    ([200, 200, 200], Fleck::Plain, "cliffmediumtype22"),
    // Snow
    ([175, 170, 160], Fleck::Frost, "dirtsnowtype1"),
    ([195, 190, 170], Fleck::Plain, "snowtype7"),
    ([220, 220, 215], Fleck::Plain, "snowtype1 snowtype2 snowtype3 snowtype5 snowtype7b snowtype7c"),
    ([235, 240, 235], Fleck::Plain, "dirtmediumtype15snow snowlargetype1 snowtype4 snowtype6"),
    // Paved
    ([110, 110, 100], Fleck::Plain, "asphalttype1 asphalttype3 parkinglottype1a parkinglottype1b parkinglottype1c parkinglottype1d"),
    ([155, 130, 95], Fleck::Plain, "cobble04"),
    ([125, 130, 130], Fleck::Plain, "asphalttype2 bridgeasphaltblend"),
    ([155, 150, 140], Fleck::Plain, "cobble01 cobble03 cobblestonetype1 concretemediumtype1 concretetype1 concretetype2 concretetype4 \
         woodbridgeblend1 woodtype1 woodtype1small"),
    ([190, 190, 180], Fleck::Plain, "concretemediumtype1snow concretetype3 concretetype5 concretetype6 concretetype7"),
];

/// The tone and flecks of terrain type `class`; a type the table doesn't know has the usual tone of
/// its kind of ground.
pub(super) fn tone(class: &str) -> (Vec3, Fleck) {
    static BY_NAME: OnceLock<HashMap<&str, (Vec3, Fleck)>> = OnceLock::new();
    let known = BY_NAME.get_or_init(|| {
        let tone = |c: [u8; 3]| Vec3::from(c.map(|v| v as f32 / 255.0));
        TONES.iter().flat_map(|&(c, f, names)| names.split_whitespace().map(move |n| (n, (tone(c), f)))).collect()
    });
    known.get(class.to_ascii_lowercase().as_str()).copied().unwrap_or_else(|| {
        let usual = match Ground::of(class) {
            Ground::Grass => Vec3::new(0.50, 0.52, 0.33),
            Ground::Dirt => Vec3::new(0.62, 0.54, 0.44),
            Ground::Sand => Vec3::new(0.82, 0.68, 0.45),
            Ground::Rock => Vec3::new(0.56, 0.55, 0.51),
            Ground::Snow => Vec3::new(0.90, 0.91, 0.92),
            Ground::Paved => Vec3::new(0.50, 0.50, 0.47),
        };
        (usual, Fleck::Plain)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_type_is_listed_once() {
        let names: Vec<&str> = TONES.iter().flat_map(|t| t.2.split_whitespace()).collect();
        let mut unique = names.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), names.len());
    }

    /// Frosted grass is grass and sand with grass on it is sand: only what is snow all over is.
    #[test]
    fn names_with_snow_in_them_are_not_all_snow() {
        assert_eq!(Ground::of("GrassLargeType1Snow"), Ground::Grass);
        assert_eq!(Ground::of("CliffLargeType1snow"), Ground::Rock);
        assert_eq!(Ground::of("ConcreteMediumType1Snow"), Ground::Paved);
        assert_eq!(Ground::of("SandMediumType9Snow"), Ground::Sand);
        assert_eq!(Ground::of("DirtMediumType15Snow"), Ground::Snow);
        assert_eq!(Ground::of("SnowLargeType1"), Ground::Snow);
        assert_eq!(Ground::of("SandLargeType3Rocky&Grassy"), Ground::Sand);
        assert_eq!(tone("GrassLargeType1Snow").1, Fleck::Frost);
    }

    #[test]
    fn grass_is_green_where_the_original_is() {
        let (alpine, _) = tone("GrassMediumType8");
        assert!(alpine.y > alpine.x && alpine.x > alpine.z, "{alpine}");
        let (desert, _) = tone("GrassMediumType29");
        assert!(desert.x > desert.y, "{desert}");
    }
}
