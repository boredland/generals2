//! Fog of war over the ground: a sheet just above it that is black where the local player has
//! never been and half dark where nobody of theirs looks now. The sim keeps the fog in cells of 8
//! units; they go into a small texture, one texel each, which the shader (`fog.wesl`) samples so
//! smoothly that no cell shows. What stands on the ground and grows there is drawn with the same
//! shader, so that it is as dark as the ground at its foot.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::pbr::MaterialExtension;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;

use super::{Layout, cell_size};
use crate::sim::Sim;

/// How dark it is where the player has never been, where nobody looks now, and in sight.
const DARK: [f32; 3] = [1.0, 0.5, 0.0];
/// Seconds that all of the dark takes to lift, and to fall again.
const LIFTS: f32 = 0.5;
const FALLS: f32 = 1.6;
/// How far the sheet hangs down over the edge of the ground.
const HEM: f32 = 3.0;

pub(super) const SHADER: &str = "embedded://g2_client/terrain/fog.wesl";

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub(super) struct Fogged {
    /// Size of the playable area, and between which distances from it the dusk falls.
    #[uniform(100)]
    map: Vec4,
    /// Size in world units of what the texture covers; and 1 for the sheet itself, 0 for what is to
    /// be darkened.
    #[uniform(100)]
    cells: Vec4,
    #[texture(101)]
    #[sampler(102)]
    dark: Handle<Image>,
}

impl MaterialExtension for Fogged {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// The fog as it is drawn at the moment, a value per cell of the sim's.
#[derive(Component)]
pub(super) struct Fog {
    dark: Vec<f32>,
    image: Handle<Image>,
}

impl Fog {
    /// The fog of a new match, and the material extensions of its sheet and of what it darkens.
    pub fn new(layout: &Layout, sim: &Sim, images: &mut Assets<Image>) -> (Fog, [Fogged; 2]) {
        let v = sim.world.vision(sim.local);
        let mut states = Vec::new();
        sim.fog_states(&mut states);
        let dark: Vec<f32> = states.iter().map(|&s| DARK[s as usize]).collect();
        let size = Extent3d { width: v.w as u32, height: v.h as u32, depth_or_array_layers: 1 };
        // Kept here too, to be written again.
        let mut image =
            Image::new(size, TextureDimension::D2, bytes(&dark), TextureFormat::R8Unorm, RenderAssetUsages::default());
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
        let image = images.add(image);
        let (from, to) = layout.dusk_falls();
        let cell = g2_sim::fog::CELL as f32;
        let material = |sheet: f32| Fogged {
            map: Vec4::new(layout.width, layout.height, from, to),
            cells: Vec4::new(v.w as f32 * cell, v.h as f32 * cell, sheet, 0.0),
            dark: image.clone(),
        };
        let materials = [material(1.0), material(0.0)];
        (Fog { dark, image }, materials)
    }
}

fn bytes(dark: &[f32]) -> Vec<u8> {
    dark.iter().map(|d| (d * 255.0).round() as u8).collect()
}

/// Brings `dark` nearer to what `states` (`Sim::fog_states`) call for, by as much as `seconds` allow.
/// Whether anything changed.
fn fade(dark: &mut [f32], states: &[u8], seconds: f32) -> bool {
    let mut changed = false;
    for (d, &s) in dark.iter_mut().zip(states) {
        let to = DARK[s as usize];
        if *d != to {
            *d = to.clamp(*d - seconds / LIFTS, *d + seconds / FALLS);
            changed = true;
        }
    }
    changed
}

/// Lets the drawn fog follow the player's.
pub(super) fn update(
    sim: Res<Sim>,
    time: Res<Time<Real>>,
    mut states: Local<Vec<u8>>,
    mut fogs: Query<&mut Fog>,
    mut images: ResMut<Assets<Image>>,
) {
    for mut fog in &mut fogs {
        sim.fog_states(&mut states);
        let fog = fog.bypass_change_detection();
        if fade(&mut fog.dark, &states, time.delta_secs())
            && let Some(mut image) = images.get_mut(&fog.image)
        {
            image.data = Some(bytes(&fog.dark));
        }
    }
}

/// The sheet, on the same points as the ground's, over the `water` and with a hem round it.
pub(super) fn sheet(layout: &Layout, water: &[Mesh]) -> Mesh {
    let cell = cell_size(layout);
    let margin = layout.margin();
    let nx = ((layout.width + 2.0 * margin) / cell) as usize + 1;
    let nz = ((layout.height + 2.0 * margin) / cell) as usize + 1;
    let at = |i: usize, j: usize| Vec2::new(i as f32, j as f32) * cell - margin;
    let mut tops: Vec<f32> = (0..nx * nz).map(|k| layout.height(at(k % nx, k / nx))).collect();
    // The water's meshes have the same points. The sheet lies on them, or they would cover it.
    for mesh in water {
        let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { continue };
        for &[x, y, z] in points {
            let (i, j) = (((x + margin) / cell).round() as usize, ((z + margin) / cell).round() as usize);
            let top = &mut tops[j * nx + i];
            *top = top.max(y);
        }
    }
    // One more row of points all round hangs down as a hem, or the ground's own edge would show
    // below the sheet's.
    let (mx, mz) = (nx + 2, nz + 2);
    let mut positions = Vec::with_capacity(mx * mz);
    for j in 0..mz {
        for i in 0..mx {
            let (x, z) = (i.clamp(1, nx) - 1, j.clamp(1, nz) - 1);
            let out = Vec2::new(i as f32 - 1.0 - x as f32, j as f32 - 1.0 - z as f32);
            let p = at(x, z) + out * 0.05;
            let drop = if out == Vec2::ZERO { 0.0 } else { HEM };
            positions.push([p.x, tops[z * nx + x] + 0.25 - drop, p.y]);
        }
    }
    let mut indices = Vec::with_capacity((mx - 1) * (mz - 1) * 6);
    for j in 0..mz - 1 {
        for i in 0..mx - 1 {
            let a = (j * mx + i) as u32;
            let (b, c, d) = (a + 1, a + mx as u32, a + mx as u32 + 1);
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The dark lifts quickly and falls slowly, never past what the sim says, and stops there.
    #[test]
    fn the_dark_follows_the_sim() {
        let states = [2, 1, 0, 1];
        let mut dark = [1.0, 0.0, 1.0, 0.5];
        assert!(fade(&mut dark, &states, 0.1));
        assert!((dark[0] - 0.8).abs() < 1e-5 && (dark[1] - 0.0625).abs() < 1e-5, "{dark:?}");
        assert_eq!(dark[2..], [1.0, 0.5]);
        for _ in 0..20 {
            fade(&mut dark, &states, 0.1);
        }
        assert_eq!(dark, [0.0, 0.5, 1.0, 0.5]);
        assert!(!fade(&mut dark, &states, 0.1), "it writes the texture for nothing");
    }
}
