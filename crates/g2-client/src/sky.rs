//! What the battlefield mirrors: a hazy afternoon sky with drifts of cloud, a bright patch round
//! the sun, a dark line of hills and sunlit sand below, worked out once and hung on the camera as
//! an environment map. Without it glass and bare metal have nothing to reflect and read as grey
//! plastic. The browser has no compute shaders, so the blurring for rough surfaces is done here
//! rather than by the engine.
//!
//! It takes the place of the flat ambient light (`look::AMBIENT`): what faces straight up gets
//! exactly as much as before, so the ground keeps the brightness it was measured at.

use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::light::EnvironmentMapLight;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};

use crate::terrain::fbm;

/// Texels along a face of the sharpest reflection, and how many ever blurrier ones follow it.
const SIDE: usize = 64;
const LEVELS: usize = 7;
/// Texels along a face of the light that falls on dull surfaces, which changes very slowly.
const SOFT: usize = 8;
/// How much of the flat ambient light the engine lets a dull surface have: its fit of the
/// surface's response (`F_AB` in bevy_pbr) comes to 0.45 at full roughness. An environment map's
/// light counts in full, so what falls on dull surfaces is brought down to match.
const DULL: f32 = 0.45;
/// Directions sampled for each texel of a blurred level.
const SAMPLES: u32 = 64;

/// The battlefield's sky, for every camera that looks at it; missing under an imported alpha,
/// whose look stays what it was.
#[derive(Resource, Clone)]
pub struct Sky(pub EnvironmentMapLight);

impl Sky {
    pub fn new(images: &mut Assets<Image>) -> Sky {
        let (soft, sharp) = maps();
        Sky(EnvironmentMapLight {
            diffuse_map: images.add(soft),
            specular_map: images.add(sharp),
            intensity: crate::look::AMBIENT,
            ..default()
        })
    }
}

/// How bright the surroundings are toward `d` (a world direction), 1 being the ambient light's.
fn radiance(d: Vec3) -> Vec3 {
    let sun = (crate::look::sun() * Vec3::Z).dot(d).max(0.0);
    let hills = 0.035 + 0.035 * fbm(d.x.atan2(d.z) * 3.0 + 20.0, 0.5, 3, 903);
    if d.y < 0.0 {
        // Sunlit sand, darker nearer by, where the thing reflecting it stands in its own shade.
        let patch = 0.8 + 0.4 * fbm(d.x / (0.15 - d.y) * 1.5 + 40.0, d.z / (0.15 - d.y) * 1.5 + 40.0, 3, 901);
        return Vec3::new(1.0, 0.77, 0.50) * (0.85 - 0.5 * -d.y) * patch;
    }
    if d.y < hills {
        return Vec3::new(0.34, 0.30, 0.27);
    }
    let haze = (-d.y * 4.0).exp();
    let clear = Vec3::new(0.30, 0.47, 0.74).lerp(Vec3::new(1.75, 1.50, 1.15), haze);
    // Clouds on a flat layer, thinning out toward the horizon.
    let at = Vec2::new(d.x, d.z) / (d.y + 0.25) * 2.2 + 50.0;
    let cloud = ((fbm(at.x, at.y, 4, 902) - 0.5) * 5.0).clamp(0.0, 1.0) * (1.0 - haze);
    let glare = Vec3::new(1.0, 0.86, 0.62) * (5.0 * sun.powi(90) + 0.9 * sun.powi(9));
    clear.lerp(Vec3::new(2.1, 1.95, 1.75), cloud) + glare
}

/// The way texel `(x, y)` of `face` looks out of a cube `n` texels wide. The shader turns z
/// round before it looks a cube map up; so does this.
fn direction(face: usize, x: usize, y: usize, n: usize) -> Vec3 {
    let u = (x as f32 + 0.5) / n as f32 * 2.0 - 1.0;
    let v = (y as f32 + 0.5) / n as f32 * 2.0 - 1.0;
    let d = match face {
        0 => Vec3::new(1.0, -v, -u),
        1 => Vec3::new(-1.0, -v, u),
        2 => Vec3::new(u, 1.0, v),
        3 => Vec3::new(u, -1.0, -v),
        4 => Vec3::new(u, -v, 1.0),
        _ => Vec3::new(-u, -v, -1.0),
    };
    Vec3::new(d.x, d.y, -d.z).normalize()
}

/// The texel `d` falls on: `direction` the other way round.
fn texel(d: Vec3, n: usize) -> usize {
    let d = Vec3::new(d.x, d.y, -d.z);
    let a = d.abs();
    let (face, u, v) = if a.x >= a.y && a.x >= a.z {
        if d.x > 0.0 { (0, -d.z / a.x, -d.y / a.x) } else { (1, d.z / a.x, -d.y / a.x) }
    } else if a.y >= a.z {
        if d.y > 0.0 { (2, d.x / a.y, d.z / a.y) } else { (3, d.x / a.y, -d.z / a.y) }
    } else if d.z > 0.0 {
        (4, d.x / a.z, -d.y / a.z)
    } else {
        (5, -d.x / a.z, -d.y / a.z)
    };
    let to = |c: f32| (((c + 1.0) / 2.0 * n as f32) as usize).min(n - 1);
    (face * n + to(v)) * n + to(u)
}

/// Every texel's place and direction in a cube `n` texels wide.
fn directions(n: usize) -> impl Iterator<Item = Vec3> {
    (0..6 * n * n).map(move |i| direction(i / (n * n), i % n, i / n % n, n))
}

/// The cube at half the size.
fn halved(cube: &[Vec3], n: usize) -> Vec<Vec3> {
    let m = n / 2;
    let at = |f: usize, x: usize, y: usize| cube[(f * n + y) * n + x];
    (0..6 * m * m)
        .map(|i| {
            let (f, x, y) = (i / (m * m), i % m * 2, i / m % m * 2);
            (at(f, x, y) + at(f, x + 1, y) + at(f, x, y + 1) + at(f, x + 1, y + 1)) / 4.0
        })
        .collect()
}

/// The light on dull surfaces, and the reflections in shiny ones.
fn maps() -> (Image, Image) {
    let mut shrunk = vec![directions(SIDE).map(radiance).collect::<Vec<_>>()];
    while shrunk.len() < LEVELS {
        shrunk.push(halved(shrunk.last().unwrap(), SIDE >> (shrunk.len() - 1)));
    }
    let levels: Vec<Vec<Vec3>> = (0..LEVELS)
        .map(|level| {
            if level == 0 {
                shrunk[0].clone()
            } else {
                blurred(&shrunk, SIDE >> level, level as f32 / (LEVELS - 1) as f32)
            }
        })
        .collect();
    (image(SOFT, &[soft(&shrunk[2], SIDE >> 2)]), image(SIDE, &levels))
}

/// What a surface facing each way gathers from the half of `cube` it sees, scaled so that one
/// facing up is lit as the ambient light lit it.
fn soft(cube: &[Vec3], n: usize) -> Vec<Vec3> {
    let sources: Vec<(Vec3, Vec3)> = directions(n)
        .zip(cube)
        // A texel at a face's corner covers less of the sphere than one at its middle.
        .map(|(d, &c)| (d, c * d.abs().max_element().powi(3)))
        .collect();
    let gather = |n: Vec3| sources.iter().map(|&(d, c)| c * d.dot(n).max(0.0)).sum::<Vec3>();
    let up = crate::look::ambient_color() * DULL / gather(Vec3::Y);
    directions(SOFT).map(|n| gather(n) * up).collect()
}

/// The surroundings as a surface of `roughness` mirrors them (the GGX lobe, seen head on).
fn blurred(shrunk: &[Vec<Vec3>], n: usize, roughness: f32) -> Vec<Vec3> {
    let a2 = roughness.powi(4);
    // Half vectors about +Z, evenly spread over the lobe, with the reflected ray of each.
    let rays: Vec<(Vec3, usize)> = (0..SAMPLES)
        .map(|i| {
            let (s, t) = ((i as f32 + 0.5) / SAMPLES as f32, i.reverse_bits() as f32 / 2f32.powi(32));
            let cos2 = (1.0 - s) / (1.0 + (a2 - 1.0) * s);
            let (cos, sin) = (cos2.sqrt(), (1.0 - cos2).max(0.0).sqrt());
            let l = Vec3::new(2.0 * cos * sin * (TAU * t).cos(), 2.0 * cos * sin * (TAU * t).sin(), 2.0 * cos2 - 1.0);
            // The patch of sky this ray stands for, and the level whose texels are that large.
            let density = a2 / (PI * (cos2 * (a2 - 1.0) + 1.0).powi(2)) / 4.0;
            let patch = 1.0 / (SAMPLES as f32 * density);
            let own = 4.0 * PI / (6 * SIDE * SIDE) as f32;
            (l, (0.5 * (patch / own).log2() + 0.5).clamp(0.0, (LEVELS - 2) as f32) as usize)
        })
        .filter(|(l, _)| l.z > 0.0)
        .collect();
    let weight: f32 = rays.iter().map(|(l, _)| l.z).sum();
    directions(n)
        .map(|d| {
            let (s, t) = d.any_orthonormal_pair();
            let sum: Vec3 =
                rays.iter().map(|&(l, k)| shrunk[k][texel(s * l.x + t * l.y + d * l.z, SIDE >> k)] * l.z).sum();
            sum / weight
        })
        .collect()
}

/// A cube map of half floats from its levels, the largest `side` texels along a face.
fn image(side: usize, levels: &[Vec<Vec3>]) -> Image {
    let mut data = Vec::new();
    for face in 0..6 {
        for (k, level) in levels.iter().enumerate() {
            let area = (side >> k).pow(2);
            for c in &level[face * area..(face + 1) * area] {
                data.extend([c.x, c.y, c.z, 1.0].into_iter().flat_map(|v| half(v).to_le_bytes()));
            }
        }
    }
    let size = Extent3d { width: side as u32, height: side as u32, depth_or_array_layers: 6 };
    // `Image::new` checks the data against the first level alone.
    let mut image =
        Image::new_uninit(size, TextureDimension::D2, TextureFormat::Rgba16Float, RenderAssetUsages::RENDER_WORLD);
    image.texture_descriptor.mip_level_count = levels.len() as u32;
    image.texture_view_descriptor =
        Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    image.data = Some(data);
    image
}

/// `v` as a half float; light is never negative, nor here anywhere near the format's ends.
fn half(v: f32) -> u16 {
    ((v.clamp(6.2e-5, 60_000.0).to_bits() >> 13) - (112 << 10)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_direction_finds_its_own_texel() {
        for n in [1, 4, SIDE] {
            assert!(directions(n).enumerate().all(|(i, d)| texel(d, n) == i), "{n}");
        }
    }

    #[test]
    fn half_floats_keep_their_value() {
        assert_eq!((half(1.0), half(2.0), half(0.5), half(1.5)), (0x3c00, 0x4000, 0x3800, 0x3e00));
    }

    /// The ground was measured under the flat ambient light, and must not change with the sky.
    #[test]
    fn what_faces_up_is_lit_as_before() {
        let n = SIDE >> 2;
        let cube: Vec<Vec3> = directions(n).map(radiance).collect();
        let light = soft(&cube, n);
        let up = crate::look::ambient_color() * DULL;
        assert!((light[texel(Vec3::new(0.01, 1.0, 0.01), SOFT)] / up - 1.0).abs().max_element() < 0.05);
        // What faces down gets the sand's glow: less, but not nothing.
        let down = light[texel(Vec3::new(0.01, -1.0, 0.01), SOFT)] / up;
        assert!(down.max_element() < 0.9 && down.min_element() > 0.1, "{down}");
    }

    #[test]
    fn rougher_reflections_are_blurrier() {
        let (soft, sharp) = maps();
        let bytes = |side: usize, levels: usize| (0..levels).map(|k| (side >> k).pow(2) * 6 * 8).sum::<usize>();
        assert_eq!(soft.data.unwrap().len(), bytes(SOFT, 1));
        assert_eq!(sharp.data.unwrap().len(), bytes(SIDE, LEVELS));
        let mut shrunk = vec![directions(SIDE).map(radiance).collect::<Vec<_>>()];
        while shrunk.len() < LEVELS {
            shrunk.push(halved(shrunk.last().unwrap(), SIDE >> (shrunk.len() - 1)));
        }
        let peak = |c: &[Vec3]| c.iter().map(|c| c.element_sum()).fold(0.0, f32::max);
        let peaks: Vec<f32> = [0.3, 0.6, 1.0].iter().map(|&r| peak(&blurred(&shrunk, 8, r))).collect();
        assert!(peak(&shrunk[0]) > peaks[0] && peaks[0] > peaks[1] && peaks[1] > peaks[2], "{peaks:?}");
    }
}
