//! Lakes and rivers of an imported map: a sheet on each water area, on the ground's own grid and
//! only where the ground lies below it, that knows how deep it is at every point. The shader
//! (`water.wesl`) makes shallows clear and sandy and the middle dark, ruffles the surface and
//! breaks it into foam along the shore.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::MaterialExtension;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;

use super::{Layout, cell_size, hash, mip_chain};

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub(super) struct Ripples {
    /// Slope of the ruffled surface in red and green, its height in blue; it tiles.
    #[texture(101)]
    #[sampler(102)]
    waves: Handle<Image>,
}

pub(super) const SHADER: &str = "embedded://g2_client/terrain/water.wesl";

impl MaterialExtension for Ripples {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

impl Ripples {
    pub fn new(images: &mut Assets<Image>) -> Ripples {
        Ripples { waves: images.add(waves()) }
    }
}

/// Noise in four octaves that repeats at the edges, as slopes and a height.
fn waves() -> Image {
    const N: usize = 256;
    // Gradient noise: each lattice point is a slope of its own, and the lattice doesn't show.
    let noise = |x: f32, y: f32, cells: i32, seed: u32| {
        let (fx, fy) = (x * cells as f32, y * cells as f32);
        let (xi, yi) = (fx.floor() as i32, fy.floor() as i32);
        let (u, v) = (fx - xi as f32, fy - yi as f32);
        let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let g = |a: i32, b: i32| {
            let way = Vec2::from_angle(hash((xi + a).rem_euclid(cells), (yi + b).rem_euclid(cells), seed) * TAU);
            way.dot(Vec2::new(u - a as f32, v - b as f32))
        };
        let top = g(0, 0) + (g(1, 0) - g(0, 0)) * s(u);
        let bottom = g(0, 1) + (g(1, 1) - g(0, 1)) * s(u);
        (top + (bottom - top) * s(v)) * 1.4
    };
    let height: Vec<f32> = (0..N * N)
        .map(|k| {
            let (x, y) = ((k % N) as f32 / N as f32, (k / N) as f32 / N as f32);
            // Crests are sharper than troughs: the noise is folded about its middle.
            [(6, 0.42), (13, 0.28), (27, 0.19), (54, 0.11)]
                .iter()
                .map(|&(cells, amp)| amp * (1.0 - (noise(x, y, cells, 1800 + cells as u32) * 1.6).abs()))
                .sum()
        })
        .collect();
    let at = |x: usize, y: usize| height[(y % N) * N + x % N];
    let mut data = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let dx = at(x + 1, y) - at(x + N - 1, y);
            let dy = at(x, y + 1) - at(x, y + N - 1);
            let byte = |v: f32| ((v * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            data.extend([byte(dx * 6.0), byte(dy * 6.0), (at(x, y).clamp(0.0, 1.0) * 255.0) as u8, 255]);
        }
    }
    let size = Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 };
    let mut image =
        Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    mip_chain(&mut image);
    let mut sampler = ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    };
    sampler.set_anisotropic_filter(4);
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

/// How far past its outline a lake may run on over ground that lies below it: outlines are
/// drawn roughly along the bank and often stop short of it.
pub(super) const SPILL: f32 = 9.0;

/// Whether `p` is within `reach` of the closed line `poly`.
pub(super) fn beside(poly: &[(f32, f32)], p: Vec2, reach: f32) -> bool {
    (0..poly.len()).any(|k| {
        let (a, b) = (Vec2::from(poly[k]), Vec2::from(poly[(k + 1) % poly.len()]));
        let d = b - a;
        let q = a + d * ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
        q.distance_squared(p) < reach * reach
    })
}

/// The surface of `w` as far as the ground goes, its depth in the vertices' red, or nothing
/// where all of it lies underground.
pub(super) fn mesh(layout: &Layout, w: &g2_maps::Water) -> Option<Mesh> {
    let file = layout.source?;
    let y = (w.z - file.base_height) / g2_maps::SAGE_PER_WORLD as f32;
    let outline: Vec<Vec2> = w.outline.iter().map(|&(x, z)| Vec2::from(file.to_world(x, z))).collect();
    let cell = cell_size(layout);
    // From the ground's first corner to its last.
    let from = Vec2::splat(-layout.margin());
    let size = ((Vec2::new(layout.width, layout.height) - from * 2.0) / cell).floor() * cell;
    let lo = (outline.iter().copied().reduce(Vec2::min)? - SPILL - from).clamp(Vec2::ZERO, size);
    let hi = (outline.iter().copied().reduce(Vec2::max)? + SPILL - from).clamp(Vec2::ZERO, size);
    let (i0, j0) = ((lo.x / cell).floor() as usize, (lo.y / cell).floor() as usize);
    let (nx, nz) = ((hi.x / cell).ceil() as usize - i0 + 1, (hi.y / cell).ceil() as usize - j0 + 1);
    let points: Vec<(Vec2, bool, f32)> = (0..nx * nz)
        .map(|k| {
            let p = (Vec2::new((i0 + k % nx) as f32, (j0 + k / nx) as f32) * cell).min(size) + from;
            (p, layout.wets(w, p), y - layout.height(p))
        })
        .collect();
    let mut used = vec![u32::MAX; points.len()];
    let (mut positions, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..nz - 1 {
        for i in 0..nx - 1 {
            let a = j * nx + i;
            let corners = [a, a + nx, a + 1, a + 1, a + nx, a + nx + 1];
            let four = [a, a + 1, a + nx, a + nx + 1].map(|k| points[k]);
            if !four.iter().any(|p| p.1) || four.iter().all(|p| p.2 < 0.0) {
                continue;
            }
            for k in corners {
                if used[k] == u32::MAX {
                    used[k] = positions.len() as u32;
                    let (p, _, deep) = points[k];
                    positions.push([p.x, y, p.y]);
                    colors.push([deep, 0.0, 0.0, 1.0]);
                }
                indices.push(used[k]);
            }
        }
    }
    if indices.is_empty() {
        return None;
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; positions.len()]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    Some(mesh)
}
