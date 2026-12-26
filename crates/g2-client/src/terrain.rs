//! Terrain in the look of docs/STYLE.md: ochre and olive grass over tan dirt, worn light dirt
//! roads with tyre ruts, scorched patches, dark rocky ridges past the map edge, acacias, palms
//! and bushes, and small junk (crates, drums, sandbags, fences, poles, tyres, rubble, cars)
//! along the roads and around the bases. All generated here; no textures or game assets.
//!
//! On the built-in map the layout is procedural and the playable area stays flat. On an
//! imported Generals / Zero Hour map, the original's relief, painted ground types, roads,
//! water areas and tree positions drive it, in the colours of that map (`tones.rs`,
//! `roads.rs`): green in the Alps, white in winter, sand in the desert. Terrain is visual only: the
//! sim stays flat and models are lifted onto the ground (`Sim::to_world`).

mod clutter;
mod grain;
mod marks;
mod plants;
mod roads;
mod shapes;
mod tones;
mod water;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{ExtendedMaterial, MaterialPlugin};
use bevy::prelude::*;
use g2_maps::MapFile;

use crate::sim::{Sim, to_world};
use plants::{Kind, Prop};
use roads::Road;
use shapes::{Clutter, Prims};

type GroundMaterial = ExtendedMaterial<StandardMaterial, marks::GroundMarks>;
type WaterMaterial = ExtendedMaterial<StandardMaterial, water::Ripples>;

/// Vertex spacing in world units. Imported maps are larger, so they use a coarser grid; the
/// source height map has one sample per 10/6 world units anyway.
fn cell_size(layout: &Layout) -> f32 {
    if layout.source.is_some() { 3.0 } else { 2.0 }
}
/// The tone of the rock an imported map has most of (sRGB), or a plain grey-brown one's.
fn commonest_rock(file: &MapFile) -> Vec3 {
    let mut count: std::collections::BTreeMap<&str, usize> = Default::default();
    for j in 0..file.grid_h {
        for i in 0..file.grid_w {
            if let Some(class) = file.texture_class(i, j).filter(|c| Ground::of(c) == Ground::Rock) {
                *count.entry(class).or_default() += 1;
            }
        }
    }
    let most = count.into_iter().max_by_key(|&(_, n)| n);
    most.map_or(Vec3::new(0.50, 0.47, 0.42), |(class, _)| tones::tone(class).0)
}

/// What an imported map's surroundings are filled with where its author didn't paint them: one type
/// of ground nearly all over, or the asphalt that a new map is made of.
fn unpainted(file: &MapFile) -> Option<&str> {
    let (w, h, b) = (file.grid_w, file.grid_h, file.border);
    let mut count: std::collections::BTreeMap<&str, usize> = Default::default();
    let around = |i, j| i < b || j < b || i >= w - b || j >= h - b;
    for (i, j) in (0..h).flat_map(|j| (0..w).map(move |i| (i, j))).filter(|&(i, j)| around(i, j)) {
        *count.entry(file.texture_class(i, j).unwrap_or("")).or_default() += 1;
    }
    let all: usize = count.values().sum();
    let (class, n) = count.into_iter().max_by_key(|&(_, n)| n)?;
    let share = if class == "AsphaltType1" { 0.4 } else { 0.8 };
    (n as f32 >= all as f32 * share).then_some(class)
}

/// Ground beyond the playable area: a ridge round our own map, and about as much of an imported
/// map's own surroundings. It lies in ever deeper dark (`Layout::dusk`), so that the camera never
/// sees the edge of the world.
const APRON: f32 = 120.0;
const SURROUNDINGS: f32 = 60.0;

pub struct TerrainPlugin;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        bevy::asset::embedded_asset!(app, "terrain/ground.wesl");
        bevy::asset::embedded_asset!(app, "terrain/water.wesl");
        app.add_plugins((MaterialPlugin::<GroundMaterial>::default(), MaterialPlugin::<WaterMaterial>::default()))
            .add_systems(Update, spawn_terrain.run_if(crate::menu::scene_start).after(crate::menu::MenuSet))
            .add_systems(Update, (clear_under_buildings, hide_clutter, update_fog, show_bridges).after(spawn_terrain));
    }
}

/// A scatter prop with its ground footprint, so buildings placed later can hide it.
#[derive(Component)]
pub(crate) struct Scenery {
    pub at: Vec2,
    pub radius: f32,
}

/// What hides scenery: every shown building's footprint (an enemy building in the fog must
/// not clear its trees, or the gap would give it away) and every ghost's (a remembered
/// building destroyed out of sight: its trees growing back would give the kill away), and
/// (under fog) ground the local player hasn't explored, since props stand taller than the fog
/// sheet. Returns the footprints and the count of explored cells, which together change
/// whenever the answer for any prop can.
fn covers(sim: &Sim) -> (Vec<(Vec2, f32)>, usize) {
    let world = &sim.world;
    let ghosts = world
        .vision(sim.local)
        .memory
        .iter()
        .filter(|(id, _)| sim.fog && world.entity(**id).is_none())
        .map(|(_, s)| (s.pos, s.def));
    let buildings: Vec<(Vec2, f32)> = world
        .entities()
        .filter(|e| world.rules.def(e.def).is_building() && sim.shows(e))
        .map(|e| (e.pos, e.def))
        .chain(ghosts)
        .map(|(pos, def)| (to_world(pos).xz(), world.rules.def(def).radius.to_f32()))
        .collect();
    let v = world.vision(sim.local);
    let explored = (0..v.h).flat_map(|y| (0..v.w).map(move |x| (x, y))).filter(|&(x, y)| v.cell_state(x, y).0).count();
    (buildings, explored)
}

fn hidden(sim: &Sim, buildings: &[(Vec2, f32)], at: Vec2, radius: f32) -> bool {
    let size = Vec2::new(sim.world.map.width.to_f32(), sim.world.map.height.to_f32());
    // What stands outside the map is seen once the ground beside it is.
    let by = at.clamp(Vec2::ZERO, size - 0.01);
    buildings.iter().any(|&(c, r)| c.distance(at) < r + radius) || !sim.explored_at(by.x, by.y)
}

/// Props are placed once from the map; players build anywhere. Hides every prop `covers`
/// says is covered. Props never move, so this only reruns when the footprints or the explored
/// area change.
fn clear_under_buildings(
    sim: Res<Sim>,
    mut seen: Local<(Vec<(Vec2, f32)>, usize)>,
    mut props: Query<(&Scenery, &mut Visibility)>,
    fresh: Query<(), Added<Scenery>>,
) {
    if !fresh.is_empty() {
        *seen = Default::default();
    }
    let now = covers(&sim);
    if now == *seen {
        return;
    }
    for (prop, mut vis) in &mut props {
        let hide = hidden(&sim, &now.0, prop.at, prop.radius);
        vis.set_if_neq(if hide { Visibility::Hidden } else { Visibility::Inherited });
    }
    *seen = now;
}

/// A patch of ground's clutter, merged into one mesh. Each item owns a run of the full index
/// list, so hiding one (by the same rule as `clear_under_buildings`) just leaves its run out
/// of the mesh's indices.
#[derive(Component)]
struct ClutterChunk {
    mesh: Handle<Mesh>,
    indices: Vec<u32>,
    items: Vec<clutter::Run>,
    shown: Vec<bool>,
}

fn hide_clutter(
    sim: Res<Sim>,
    mut seen: Local<(Vec<(Vec2, f32)>, usize)>,
    mut chunks: Query<&mut ClutterChunk>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if chunks.iter_mut().any(|c| c.is_added()) {
        *seen = Default::default();
    }
    let now = covers(&sim);
    if now == *seen {
        return;
    }
    for mut chunk in &mut chunks {
        let shown: Vec<bool> = chunk.items.iter().map(|&(at, r, _)| !hidden(&sim, &now.0, at, r)).collect();
        if shown == chunk.shown {
            continue;
        }
        let indices: Vec<u32> = chunk
            .items
            .iter()
            .zip(&shown)
            .filter(|(_, show)| **show)
            .flat_map(|((_, _, run), _)| chunk.indices[run.clone()].iter().copied())
            .collect();
        if let Some(mut mesh) = meshes.get_mut(&chunk.mesh) {
            mesh.insert_indices(Indices::U32(indices));
        }
        chunk.shown = shown;
    }
    *seen = now;
}

/// Darkness drawn over the ground: unexplored, explored but not seen, and visible.
const FOG_ALPHA: [f32; 3] = [0.88, 0.5, 0.0];

/// The fog overlay: a sheet just above the ground whose vertex alpha follows the local
/// player's fog cells, interpolated between cell centres so edges are soft.
#[derive(Component)]
struct FogSheet {
    mesh: Handle<Mesh>,
    /// Vertex positions in sim units (x, y), in mesh order, and how dark it is there anyway.
    points: Vec<(Vec2, f32)>,
}

fn fog_sheet(layout: &Layout) -> (Mesh, Vec<(Vec2, f32)>) {
    let cell = cell_size(layout);
    // The same points as the ground's.
    let margin = layout.margin();
    let nx = ((layout.width + 2.0 * margin) / cell) as usize + 1;
    let nz = ((layout.height + 2.0 * margin) / cell) as usize + 1;
    let mut points = Vec::with_capacity(nx * nz);
    let mut positions = Vec::with_capacity(nx * nz);
    for j in 0..nz {
        for i in 0..nx {
            let p = Vec2::new(i as f32, j as f32) * cell - margin;
            points.push((p, layout.dusk(p)));
            // Over water the sheet lies on the surface, not the bed, or the water would cover it.
            let top = layout.height(p) + layout.water_depth(p).unwrap_or(0.0);
            positions.push([p.x, top + 0.25, p.y]);
        }
    }
    let mut indices = Vec::with_capacity((nx - 1) * (nz - 1) * 6);
    for j in 0..nz - 1 {
        for i in 0..nx - 1 {
            let a = (j * nx + i) as u32;
            let (b, c, d) = (a + 1, a + nx as u32, a + nx as u32 + 1);
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32, 0.0, 0.0, FOG_ALPHA[0]]; nx * nz]);
    mesh.insert_indices(Indices::U32(indices));
    (mesh, points)
}

/// Fog darkness at sim point `p`: bilinear between the centres of the fog cells around it.
fn fog_alpha(states: &[u8], w: i32, h: i32, p: Vec2) -> f32 {
    let c = g2_sim::fog::CELL as f32;
    let (fx, fy) = (p.x / c - 0.5, p.y / c - 0.5);
    let (x0, y0) = (fx.floor(), fy.floor());
    let (tx, ty) = (fx - x0, fy - y0);
    let at = |x: i32, y: i32| FOG_ALPHA[states[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize] as usize];
    let (x0, y0) = (x0 as i32, y0 as i32);
    let top = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * tx;
    let bot = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * tx;
    top + (bot - top) * ty
}

/// Rewrites the fog sheet's alpha when the local player's fog cells change.
fn update_fog(
    sim: Res<Sim>,
    mut last: Local<Vec<u8>>,
    mut now: Local<Vec<u8>>,
    sheets: Query<&FogSheet>,
    fresh: Query<(), Added<FogSheet>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if !fresh.is_empty() {
        last.clear();
    }
    sim.fog_states(&mut now);
    if *now == *last {
        return;
    }
    std::mem::swap(&mut *now, &mut *last);
    let v = sim.world.vision(sim.local);
    for sheet in &sheets {
        let Some(mut mesh) = meshes.get_mut(&sheet.mesh) else { continue };
        let colors: Vec<[f32; 4]> = sheet
            .points
            .iter()
            .map(|&(p, dusk)| [0.0, 0.0, 0.0, 1.0 - (1.0 - fog_alpha(&last, v.w, v.h, p)) * (1.0 - dusk)])
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    }
}

// ---- deterministic value noise ------------------------------------------------------------

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h =
        (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0x00ff_ffff) as f32 / 0x00ff_ffff as f32
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - xi as f32, y - yi as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (s(fx), s(fy));
    let a = hash(xi, yi, seed);
    let b = hash(xi + 1, yi, seed);
    let c = hash(xi, yi + 1, seed);
    let d = hash(xi + 1, yi + 1, seed);
    (a + (b - a) * sx) + ((c + (d - c) * sx) - (a + (b - a) * sx)) * sy
}

/// Fractal noise in 0..1.
pub fn fbm(x: f32, y: f32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut freq, mut norm) = (0.0, 0.5, 1.0, 0.0);
    for o in 0..octaves {
        sum += value_noise(x * freq, y * freq, seed + o * 101) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum / norm
}

// ---- layout ---------------------------------------------------------------------------------

/// How far from its start a base's buildings reach, footprint included. Measured: the AI's
/// buildings away from resources, sampled every 10 s over 12-minute Normal and Easy matches
/// (three faction pairings) on Crater Ridge, Tournament Desert and Red Rock, reach a median
/// 34-36 units and 52-60 for nine in ten.
const BASE_SITE: f32 = 52.0;
/// Around a supply pile or oil well, the ground its supply center or derrick takes.
const RESOURCE_SITE: f32 = 20.0;

struct Layout<'a> {
    width: f32,
    height: f32,
    roads: Vec<Road>,
    /// Command centers and resources: kept clear of trees and rocks. Small on purpose, so groves
    /// grow right up to the bases; later buildings hide what they cover (`clear_under_buildings`).
    clearings: Vec<(Vec2, f32)>,
    /// Trampled dirt painted around bases, resources and civilian buildings; larger than the
    /// scenery clearings.
    pads: Vec<(Vec2, f32)>,
    /// Where buildings will stand: each base's build area, the ground beside each resource and
    /// every civilian building's footprint. Clutter stays off all of it, so it never pokes
    /// through a building or a base layout.
    sites: Vec<(Vec2, f32)>,
    /// Start positions, and each resource (true for an oil well).
    bases: Vec<Vec2>,
    resources: Vec<(Vec2, bool)>,
    /// From the map's name: the same map always gets the same scatter, clutter and marks.
    seed: u32,
    /// The type of ground its author left round it unpainted (`unpainted`).
    unpainted: Option<&'a str>,
    /// What an imported map's steep faces are made of: its commonest rock.
    cliff: Vec3,
    /// The original map when one is imported: heights, painted ground and water come from it.
    source: Option<&'a MapFile>,
}

/// What a retail terrain texture class reads as, for our own palette.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Ground {
    Grass,
    Dirt,
    Sand,
    Rock,
    Snow,
    Paved,
}

impl Ground {
    /// Classifies by the texture class name (`GrassMediumType3`, `CliffLargeType1snow`, ...).
    pub(crate) fn of(class: &str) -> Ground {
        let c = class.to_ascii_lowercase();
        // Many a type with snow in its name is only dusted with it (`tones::Fleck::Frost`).
        if c.starts_with("snow") || (c.starts_with("dirt") && c.contains("snow")) {
            Ground::Snow
        } else if c.contains("cliff") || c.starts_with("rock") || c.contains("mountain") {
            Ground::Rock
        } else if ["asphalt", "concrete", "parking", "cobble", "wood", "bridge"].iter().any(|k| c.contains(k)) {
            Ground::Paved
        } else if c.starts_with("sand") {
            Ground::Sand
        } else if c.contains("grass") || c.contains("crops") || c.contains("field") {
            Ground::Grass
        } else if c.contains("sand") || c.contains("desert") || c.contains("beach") {
            Ground::Sand
        } else {
            Ground::Dirt
        }
    }
}

impl<'a> Layout<'a> {
    fn from_sim(sim: &'a Sim) -> Layout<'a> {
        let map = &sim.world.map;
        let p = |v: g2_sim::Vec2| Vec2::new(v.x.to_f32(), v.y.to_f32());
        let spawns: Vec<Vec2> = map.spawns.iter().map(|&s| p(s)).collect();
        let mut roads = Vec::new();
        // Just past the command center (radius 10); everything else at a base is built later.
        let mut clearings: Vec<(Vec2, f32)> = spawns.iter().map(|&s| (s, 13.0)).collect();
        let mut pads: Vec<(Vec2, f32)> = spawns.iter().map(|&s| (s, 38.0)).collect();
        let mut sites: Vec<(Vec2, f32)> = spawns.iter().map(|&s| (s, BASE_SITE)).collect();
        let mut resources = Vec::new();
        for (k, &(pos, _)) in map.supply_piles.iter().chain(map.oil_wells.iter()).enumerate() {
            clearings.push((p(pos), 8.0));
            pads.push((p(pos), 16.0));
            sites.push((p(pos), RESOURCE_SITE));
            resources.push((p(pos), k >= map.supply_piles.len()));
        }
        for h in &map.civilians {
            pads.push((p(h.at), h.reach().to_f32() + 3.0));
            sites.push((p(h.at), h.reach().to_f32() + 1.0));
        }
        for l in &sim.town.landmarks {
            pads.push((l.at, l.half().length() + 1.0));
            sites.push((l.at, l.half().length() + 0.5));
        }
        // FNV-1a of the name.
        let seed = map.name.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
        match &sim.source {
            // The original road network, its corners rounded off as they were.
            Some(file) => {
                let bends =
                    |name: &str| roads::Kind::of(name).map_or(0.0, |k| k.bend()) * g2_maps::SAGE_PER_WORLD as f32;
                for way in file.tracks().into_iter().chain(file.streets(bends)) {
                    if let Some(kind) = roads::Kind::of(&way.road.name) {
                        let points = way.points.iter().map(|p| file.to_world(p.0, p.1).into()).collect();
                        roads.push(Road::along(kind, points, way.joined));
                    }
                }
            }
            // Built-in map: a main road between the bases, plus a spur from each resource.
            None => {
                if let [a, b, ..] = spawns.as_slice() {
                    roads.push(Road::new(roads::Kind::WORN, *a, *b, 60.0));
                }
                for (i, &(pos, _)) in map.supply_piles.iter().chain(map.oil_wells.iter()).enumerate() {
                    let q = p(pos);
                    let nearest =
                        spawns.iter().copied().min_by(|x, y| x.distance(q).total_cmp(&y.distance(q))).unwrap_or(q);
                    let bend = if i % 2 == 0 { 18.0 } else { -18.0 };
                    roads.push(Road::new(roads::Kind::WORN, nearest, q, bend));
                }
            }
        }
        Layout {
            width: map.width.to_f32(),
            height: map.height.to_f32(),
            roads,
            clearings,
            pads,
            sites,
            bases: spawns,
            resources,
            seed,
            unpainted: sim.source.as_ref().and_then(unpainted),
            cliff: sim.source.as_ref().map_or(Vec3::ZERO, commonest_rock),
            source: sim.source.as_ref(),
        }
    }

    /// Distance from `p` to the nearest road's edge, negative on a road.
    fn road(&self, p: Vec2) -> f32 {
        self.roads.iter().map(|r| r.distance(p)).fold(f32::MAX, f32::min)
    }

    /// How far the ground goes on past the playable area: whole cells, so that water and darkness
    /// lie on the ground's own points.
    fn margin(&self) -> f32 {
        let cell = cell_size(self);
        (if self.source.is_some() { SURROUNDINGS } else { APRON } / cell).ceil() * cell
    }

    /// How dark it is at `p`: 0 on the map, rising to 1 before the ground ends.
    fn dusk(&self, p: Vec2) -> f32 {
        let out = p.distance(p.clamp(Vec2::ZERO, Vec2::new(self.width, self.height)));
        let (from, to) = if self.source.is_some() { (3.0, 0.85) } else { (35.0, 0.95) };
        let t = ((out - from) / (self.margin() * to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// 0 inside the playable area, rising to 1 a little past its edge; nothing stands or grows where
    /// it isn't 0. An imported map goes on past its edge, so there it is 0 until it gets dark.
    fn border(&self, p: Vec2) -> f32 {
        if self.source.is_some() {
            return if self.dusk(p) < 0.35 { 0.0 } else { 1.0 };
        }
        let out = (-p.x).max(-p.y).max(p.x - self.width).max(p.y - self.height);
        let wobble = (fbm(p.x * 0.03, p.y * 0.03, 7, 3) - 0.5) * 30.0;
        ((out + 18.0 + wobble) / 40.0).clamp(0.0, 1.0)
    }

    fn height(&self, p: Vec2) -> f32 {
        if let Some(file) = self.source {
            // The original's relief, which models are placed on; past the playable area it is what
            // the map's author made round it. Where even that ends, the relief around the nearest
            // edge point, averaged over a window that widens with distance (5×5 samples), so that
            // it softens instead of streaking outward.
            let more = file.border as f32 * g2_maps::SAGE_PER_CELL as f32 / g2_maps::SAGE_PER_WORLD as f32;
            let (lo, hi) = (Vec2::splat(-more), Vec2::new(self.width, self.height) + more);
            let edge = p.clamp(lo, hi);
            let out = p.distance(edge);
            if out == 0.0 {
                return file.ground_y(p.x, p.y);
            }
            let spread = out * 0.5;
            let mut sum = 0.0;
            for j in -2..=2 {
                for i in -2..=2 {
                    let q = (edge + Vec2::new(i as f32, j as f32) * spread).clamp(lo, hi);
                    sum += file.ground_y(q.x, q.y);
                }
            }
            return sum / 25.0;
        }
        let b = self.border(p);
        let ridge = b * b * (14.0 + fbm(p.x * 0.05, p.y * 0.05, 4, 11) * 22.0);
        // Gentle undulation only; the sim ground is flat, so keep it within ±0.3.
        let undulate = (fbm(p.x * 0.02, p.y * 0.02, 3, 5) - 0.5) * 0.6 * (1.0 - b);
        ridge + undulate
    }

    /// Where to look up the painted ground for `p`: moved by noise and averaged over four samples
    /// ±1.5 units apart, so the borders between types are ragged and soft instead of following the
    /// source's square cells (we don't read its blend tiles).
    fn samples(&self, p: Vec2) -> [Vec2; 4] {
        let warp = Vec2::new(fbm(p.x * 0.09, p.y * 0.09, 3, 71) - 0.5, fbm(p.x * 0.09, p.y * 0.09, 3, 73) - 0.5) * 9.0;
        [(-1.5, -1.5), (1.5, -1.5), (-1.5, 1.5), (1.5, 1.5)].map(|(x, y)| p + warp + Vec2::new(x, y))
    }

    /// The type of ground an imported map has at `p`. Where its author left the surroundings
    /// unpainted, it is that of the map's own ground on the other side of the edge.
    fn class(&self, p: Vec2) -> Option<&str> {
        let file = self.source?;
        let class = file.class_at(p.x, p.y);
        let size = Vec2::new(self.width, self.height);
        if class.is_none() || class != self.unpainted || p == p.clamp(Vec2::ZERO, size) {
            return class;
        }
        let q = (size - (p.abs() - size).abs()).clamp(Vec2::ZERO, size - 0.01);
        file.class_at(q.x, q.y)
    }

    /// Painted ground around `p` as weights per `Ground` (Grass, Dirt, Sand, Rock, Snow, Paved).
    fn ground_mix(&self, p: Vec2) -> Option<[f32; 6]> {
        self.source?;
        let mut mix = [0.0; 6];
        for q in self.samples(p) {
            mix[self.class(q).map_or(Ground::Dirt, Ground::of) as usize] += 0.25;
        }
        Some(mix)
    }

    /// The colour an imported map's ground is painted around `p`.
    fn ground_tone(&self, p: Vec2) -> Option<Vec3> {
        self.source?;
        Some(self.samples(p).map(|q| tones::tone(self.class(q).unwrap_or("")).0).iter().sum::<Vec3>() / 4.0)
    }

    /// How much of the ground around `p` has `fleck` scattered over it, 0 to 1.
    fn flecked(&self, p: Vec2, fleck: tones::Fleck) -> f32 {
        let has = |q: &Vec2| self.class(*q).is_some_and(|c| tones::tone(c).1 == fleck);
        self.samples(p).iter().filter(|q| has(q)).count() as f32 / 4.0
    }

    /// Steepness of the rendered ground at `p` (rise per unit run).
    fn slope(&self, p: Vec2) -> f32 {
        let e = 1.0;
        let dx = self.height(p + Vec2::X * e) - self.height(p - Vec2::X * e);
        let dz = self.height(p + Vec2::Y * e) - self.height(p - Vec2::Y * e);
        Vec2::new(dx, dz).length() / (2.0 * e)
    }

    /// The ground's colour at `p` (linear), and in its fourth part how much of it is bare rock, which
    /// the shader draws as such.
    fn color(&self, p: Vec2) -> [f32; 4] {
        self.ground(p).0
    }

    /// The colour, and how much of the ground at `p` is grass, dirt, sand and snow, for its grain
    /// (`grain.rs`). The rest is paved; the built-in map, which has one grain all over, is all rest.
    fn ground(&self, p: Vec2) -> ([f32; 4], Vec4) {
        // Measured against the 2013 alpha frames: its ground is warm brown-ochre dry grass
        // (about sRGB 135/103/62), with darker olive only in scattered tufts and patches.
        let dirt = Vec3::new(0.56, 0.41, 0.24);
        let road = Vec3::new(0.68, 0.53, 0.34);
        let ochre = Vec3::new(0.53, 0.40, 0.21);
        let olive = Vec3::new(0.38, 0.33, 0.16);
        let rock = Vec3::new(0.24, 0.20, 0.16);
        let sand = Vec3::new(0.72, 0.58, 0.38);
        let big = fbm(p.x * 0.012, p.y * 0.012, 4, 21);
        let fine = fbm(p.x * 0.25, p.y * 0.25, 3, 31);
        let grass = ochre.lerp(olive, ((fbm(p.x * 0.04, p.y * 0.04, 3, 41) - 0.35) * 1.6).clamp(0.0, 0.7));
        // Mid-scale breakup, as in the footage, where the savanna is never one flat tone
        // between the roads: bleached straw patches and darker, denser grass, 10-30 units across.
        let straw = Vec3::new(0.62, 0.50, 0.30);
        let bleach = ((fbm(p.x * 0.05, p.y * 0.05, 3, 43) - 0.55) * 3.0).clamp(0.0, 0.4);
        let dense = ((0.42 - fbm(p.x * 0.07, p.y * 0.07, 3, 47)) * 3.0).clamp(0.0, 0.45);
        let grass = grass.lerp(straw, bleach).lerp(olive * 0.85, dense);
        let compacted = Vec3::new(0.60, 0.46, 0.29);
        let mut bare = 0.0;
        let mix = self.ground_mix(p);
        // Between rocks lies dirt.
        let mut kinds =
            mix.map_or(Vec4::ZERO, |[grass, dirt, sand, rock, snow, _]| Vec4::new(grass, dirt + rock, sand, snow));
        let imported = if mix.is_some() { 1.0 } else { 0.0 };
        let (mut c, compacted, rock) = match self.ground_tone(p) {
            // Mostly dry grass, with large dirt patches and fine breakup.
            None => {
                let grass_amt = ((big - 0.18) * 4.0 + (fine - 0.5) * 1.4).clamp(0.0, 1.0);
                let c = dirt.lerp(grass, grass_amt);
                // Worn road: bright centre, soft shoulders; the tyre ruts are marks (`marks.rs`).
                // An imported map's roads are painted (`roads.rs`).
                let edge = fbm(p.x * 0.15, p.y * 0.15, 2, 51) * 3.0;
                let on_road = (1.0 - ((self.road(p) + edge) / 4.0)).clamp(0.0, 1.0);
                (c.lerp(road, on_road), compacted, rock)
            }
            // Imported map: the original's painting in our tones, with our breakup.
            Some(tone) => {
                // The grade (`look::grading`) adds a good deal of colour of its own.
                let tone = Vec3::splat(tone.dot(Vec3::new(0.3, 0.59, 0.11))).lerp(tone, 0.72) * 0.94;
                let c = tone * (1.0 + bleach * 0.3 - dense * 0.3 + (fine - 0.5) * 0.12);
                // Steep faces read as cliffs whatever was painted on them.
                let steep = ((self.slope(p) - 0.6) * 2.0).clamp(0.0, 1.0);
                let c = c.lerp(self.cliff * (0.8 + fine * 0.4), steep);
                let painted = mix.map_or(0.0, |m| m[Ground::Rock as usize]);
                bare = (painted * 0.75).max(steep);
                // Trodden ground is the ground itself, darker and earthier.
                (c, (tone * 0.8).lerp(compacted * 0.8, 0.35), self.cliff * 0.5)
            }
        };
        // Bare compacted dirt under the bases and around resources, as the footage's bases
        // stand on: solid out to about half the pad, then breaking up raggedly into the grass.
        let rag = fbm(p.x * 0.08, p.y * 0.08, 3, 53) - 0.5;
        for &(centre, r) in &self.pads {
            let x = centre.distance(p) / r + rag * 0.5;
            let k = ((0.9 - x) / 0.4).clamp(0.0, 1.0);
            c = c.lerp(compacted * (0.94 + fine * 0.12), k * 0.8);
            kinds = kinds.lerp(Vec4::Y * imported, k * 0.8);
        }
        // Water: a sandy bank, wet and dark at the edge, and a dim bed; the surface is a
        // separate mesh.
        if let Some(deep) = self.shore(p) {
            let bank = ((deep + 1.3 + (fine - 0.5) * 1.2) / 0.9).clamp(0.0, 1.0);
            let wet = ((deep + 0.45) / 0.4).clamp(0.0, 1.0);
            // Under snow the bank is frozen mud and shingle.
            let cold = mix.map_or(0.0, |m| m[Ground::Snow as usize]);
            let sand = sand.lerp(Vec3::new(0.60, 0.59, 0.57), cold);
            kinds = kinds.lerp(Vec4::new(0.0, cold, 1.0 - cold, 0.0) * imported, bank * 0.8);
            c = c.lerp(sand * 0.94, bank * 0.6).lerp(sand * Vec3::new(0.56, 0.52, 0.46), wet * 0.85);
            c = c.lerp(Vec3::new(0.18, 0.20, 0.16), (deep / 3.0).clamp(0.0, 0.9));
        }
        // Our own map's ridges go dark and rocky.
        let b = if self.source.is_some() { 0.0 } else { self.border(p) };
        c = c.lerp(rock * (0.7 + fine * 0.6), (b * 1.4).clamp(0.0, 1.0));
        // Fine luminance grain everywhere, and dark speckle (stones, burnt tufts) as in the
        // footage's busy ground.
        let grain = 0.86 + fbm(p.x * 0.7, p.y * 0.7, 2, 61) * 0.28;
        let speckle = if fbm(p.x * 1.9, p.y * 1.9, 1, 67) > 0.78 { 0.8 } else { 1.0 };
        let c = c * grain * speckle;
        // Authored in sRGB; vertex colours are linear.
        let c = Color::srgb(c.x, c.y, c.z).to_linear();
        ([c.red, c.green, c.blue, bare], kinds)
    }

    fn is_clear(&self, p: Vec2, margin: f32) -> bool {
        self.road(p) > margin
            && self.clearings.iter().all(|&(c, r)| c.distance(p) > r + margin)
            && self.border(p) < 0.05
            && self.water_depth(p).is_none()
            && self.slope(p) < 0.5
    }

    /// Whether `w` covers `p` if the ground there is low enough: inside its outline or just past it.
    fn wets(&self, w: &g2_maps::Water, p: Vec2) -> bool {
        let Some(file) = self.source else { return false };
        let (x, y) = file.to_sage(p.x, p.y);
        inside(&w.outline, x, y)
            || water::beside(&w.outline, Vec2::new(x, y), water::SPILL * g2_maps::SAGE_PER_WORLD as f32)
    }

    /// How far the ground at `p` lies below the water of the area it is in, negative above it.
    /// Maps draw their water areas generously, many as one rectangle under the whole map that
    /// comes to the surface only in the hollows.
    fn shore(&self, p: Vec2) -> Option<f32> {
        let file = self.source?;
        let z = file.water.iter().filter(|w| self.wets(w, p)).map(|w| w.z).reduce(f32::max)?;
        Some((z - file.base_height) / g2_maps::SAGE_PER_WORLD as f32 - self.height(p))
    }

    /// Depth of the water at `p`, if it is under water.
    fn water_depth(&self, p: Vec2) -> Option<f32> {
        self.shore(p).filter(|&d| d > 0.0)
    }

    /// How thickly grass grows at `p`, 0 to 1.
    fn lushness(&self, p: Vec2) -> f32 {
        let patchy = ((fbm(p.x * 0.04, p.y * 0.04, 3, 41) - 0.3) * 2.2).clamp(0.15, 1.0);
        patchy
            * match self.ground_mix(p) {
                None => 0.75,
                Some([grass, dirt, sand, ..]) => grass * 0.85 + dirt * 0.35 + sand * 0.12,
            }
    }
}

/// Whether world `(x, z)` lies under one of an imported map's water surfaces.
pub(crate) fn over_water(file: &MapFile, x: f32, z: f32) -> bool {
    let (sx, sy) = file.to_sage(x, z);
    let ground = file.ground_y(x, z) * g2_maps::SAGE_PER_WORLD as f32 + file.base_height;
    file.water.iter().any(|w| w.z > ground && inside(&w.outline, sx, sy))
}

/// Even-odd point-in-polygon test.
fn inside(poly: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut hit = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            hit = !hit;
        }
        j = i;
    }
    hit
}

// ---- meshes ---------------------------------------------------------------------------------

fn ground_mesh(layout: &Layout) -> Mesh {
    let cell = cell_size(layout);
    let margin = layout.margin();
    let nx = ((layout.width + 2.0 * margin) / cell) as usize + 1;
    let nz = ((layout.height + 2.0 * margin) / cell) as usize + 1;
    let mut positions = Vec::with_capacity(nx * nz);
    let mut colors = Vec::with_capacity(nx * nz);
    let mut uvs = Vec::with_capacity(nx * nz);
    let mut uvs_b = Vec::with_capacity(nx * nz);
    for j in 0..nz {
        for i in 0..nx {
            let p = Vec2::new(i as f32, j as f32) * cell - margin;
            positions.push([p.x, layout.height(p), p.y]);
            let (color, kinds) = layout.ground(p);
            colors.push(color);
            // The shader finds its textures by position, so these carry something else to it.
            uvs.push([kinds.x, kinds.y]);
            uvs_b.push([kinds.z, kinds.w]);
        }
    }
    let mut indices = Vec::with_capacity((nx - 1) * (nz - 1) * 6);
    for j in 0..nz - 1 {
        for i in 0..nx - 1 {
            let a = (j * nx + i) as u32;
            let (b, c, d) = (a + 1, a + nx as u32, a + nx as u32 + 1);
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uvs_b);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// Appends a box-filtered mip chain to a level-0 image (wgpu wants the levels concatenated).
pub(crate) fn mip_chain(image: &mut Image) {
    let mut data = image.data.clone().expect("level 0");
    let (mut w, mut h) = (image.texture_descriptor.size.width as usize, image.texture_descriptor.size.height as usize);
    let mut prev = data.clone();
    let mut levels = 1;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = Vec::with_capacity(nw * nh * 4);
        for y in 0..nh {
            for x in 0..nw {
                let mut acc = [0u32; 4];
                let mut count = 0u32;
                for dy in 0..2 {
                    for dx in 0..2 {
                        let (sx, sy) = ((x * 2 + dx).min(w - 1), (y * 2 + dy).min(h - 1));
                        let i = (sy * w + sx) * 4;
                        for c in 0..4 {
                            acc[c] += prev[i + c] as u32;
                        }
                        count += 1;
                    }
                }
                next.extend(acc.iter().map(|&a| (a / count) as u8));
            }
        }
        data.extend_from_slice(&next);
        prev = next;
        w = nw;
        h = nh;
        levels += 1;
    }
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
}
/// Scenery placement. Imported maps keep the original positions of every tree, bush and rock
/// (drawn as our own shapes, species by species); the built-in map uses a deterministic jittered-grid scatter.
fn scatter(layout: &Layout) -> Vec<(Prop, Vec2, f32, f32)> {
    if let Some(file) = layout.source {
        return imported_scenery(layout, file);
    }
    let mut out = Vec::new();
    let step = 6.5;
    let (nx, nz) = ((layout.width / step) as i32, (layout.height / step) as i32);
    for j in 0..nz {
        for i in 0..nx {
            let r = |k: u32| hash(i, j, 900 + k);
            let p = Vec2::new((i as f32 + r(0)) * step, (j as f32 + r(1)) * step);
            // Trees cluster where the big grass noise is high, forming groves, but stay sparse:
            // the footage's savanna is open ground with trees standing apart.
            let density = fbm(p.x * 0.015, p.y * 0.015, 3, 77);
            let roll = r(2);
            let kind = if roll < (density - 0.42).max(0.0) * 0.45 + 0.012 {
                Prop::new(Kind::Acacia)
            } else if roll < (density - 0.30).max(0.0) * 0.9 + 0.03 {
                Prop::new(Kind::Bush)
            } else if roll > 0.985 {
                Prop::new(Kind::Rock)
            } else {
                continue;
            };
            if layout.is_clear(p, 3.0) {
                out.push((kind, p, 0.6 + r(3) * 0.45, r(4) * std::f32::consts::TAU));
            }
        }
    }
    // Road-side clumps, as along the footage's roads: a few bushes, and now and then a palm
    // or two, on a shoulder every 20 units or so.
    for (k, road) in layout.roads.iter().enumerate() {
        let steps = (road.length() / 20.0) as u32;
        for n in 0..steps {
            let r = |q: u32| hash(k as i32, n as i32, layout.seed.wrapping_add(1600 + q));
            if r(0) > 0.55 {
                continue;
            }
            let t = (n as f32 + r(1)) / steps as f32;
            let side = if r(2) < 0.5 { -1.0 } else { 1.0 };
            let centre = road.point(t) + road.normal(t) * side * (road.kind.half + 5.0 + r(3) * 4.0);
            let palms = if r(4) < 0.4 { 1 + (r(5) * 2.0) as u32 } else { 0 };
            for m in 0..palms + 2 + (r(6) * 2.0) as u32 {
                let p = centre + Vec2::from_angle(r(10 + m) * std::f32::consts::TAU) * r(20 + m) * 3.5;
                let (kind, scale) = if m < palms {
                    (Prop::new(Kind::Palm), 0.8 + r(30 + m) * 0.3)
                } else {
                    (Prop::new(Kind::Bush), 0.6 + r(30 + m) * 0.45)
                };
                if layout.is_clear(p, 2.0) && out.iter().all(|&(_, q, _, _)| q.distance(p) > 1.8) {
                    out.push((kind, p, scale, r(40 + m) * std::f32::consts::TAU));
                }
            }
        }
    }
    out
}

fn imported_scenery(layout: &Layout, file: &MapFile) -> Vec<(Prop, Vec2, f32, f32)> {
    let mut out = Vec::new();
    for (k, o) in file.objects.iter().enumerate() {
        let template = o.name.rsplit('/').next().unwrap_or(&o.name).to_ascii_lowercase();
        let Some((kind, size)) = Prop::of_template(&template) else { continue };
        let p = Vec2::from(file.to_world(o.x, o.y));
        // The original map already keeps scenery off roads and slopes; only bases and
        // resources (our footprints differ) need clearing, and what is far outside in the dark.
        let clear = layout.clearings.iter().all(|&(c, r)| c.distance(p) > r + 2.0)
            && layout.border(p) < 0.05
            && layout.water_depth(p).is_none();
        if clear {
            let r = |n: u32| hash(k as i32, 0, 950 + n);
            out.push((kind, p, (0.9 + r(0) * 0.2) * size, -o.angle));
        }
    }
    out
}

fn spawn_terrain(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut ground_materials: ResMut<Assets<GroundMaterial>>,
    mut water_materials: ResMut<Assets<WaterMaterial>>,
    mut images: ResMut<Assets<Image>>,
    sim: Res<Sim>,
) {
    let layout = Layout::from_sim(&sim);
    let props = scatter(&layout);
    let trees: Vec<_> = props.iter().map(|&(prop, p, scale, _)| (p, prop.kind.clearance() * scale)).collect();
    let mut items = clutter::place(&layout, trees.clone());
    let wrecks: Vec<Vec2> = items.iter().filter(|i| i.kind == Clutter::Wreck).map(|i| i.at).collect();
    let marks = marks::paint(&layout, &wrecks);
    // Nothing grows on burnt ground.
    items.extend(clutter::growth(&layout, &trees).into_iter().filter(|i| marks.at(i.at).2 < 0.15));
    let marks = images.add(marks.image());
    let paint = roads::Paint::of(&layout);
    let (painted, paint) = (paint.area(), images.add(paint.image()));
    let ground = ground_materials.add(GroundMaterial {
        base: StandardMaterial {
            // Both are only for the ground's own shader, which works out the colour itself.
            base_color_texture: Some(images.add(grain::near(layout.source.is_some()))),
            emissive_texture: layout.source.map(|_| images.add(grain::kinds())),
            perceptual_roughness: 0.95,
            reflectance: 0.2,
            ..default()
        },
        extension: marks::GroundMarks::new(&layout, marks, paint, painted),
    });
    commands.spawn((crate::menu::MatchEntity, Mesh3d(meshes.add(ground_mesh(&layout))), MeshMaterial3d(ground)));
    let (sheet, points) = fog_sheet(&layout);
    let sheet = meshes.add(sheet);
    let fog = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        // Distance haze would tint the black sheet; it sits on the ground and needs none.
        fog_enabled: false,
        ..default()
    });
    commands.spawn((
        crate::menu::MatchEntity,
        Mesh3d(sheet.clone()),
        MeshMaterial3d(fog),
        FogSheet { mesh: sheet, points },
    ));
    if let Some(file) = layout.source {
        spawn_bridges(&mut commands, &mut meshes, &mut materials, file);
        // Opaque: blended water would be sorted against the blended fog sheet per mesh, and
        // draw over it wherever its centre lies nearer the camera.
        let water = water_materials.add(WaterMaterial {
            base: StandardMaterial { perceptual_roughness: 0.13, reflectance: 0.4, ..default() },
            extension: water::Ripples::new(&mut images),
        });
        for w in &file.water {
            if let Some(mesh) = water::mesh(&layout, w) {
                commands.spawn((
                    crate::menu::MatchEntity,
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(water.clone()),
                    bevy::light::NotShadowCaster,
                ));
            }
        }
    }

    // Everything that grows and lies about carries its colours per vertex, under one white
    // material. Leaves are single sheets, seen from both sides.
    let foliage = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.9,
        reflectance: 0.25,
        cull_mode: None,
        ..default()
    });
    let prims = Prims::new();
    // A handful of prebuilt shapes per kind, each one mesh, so a map's thousands of trees
    // draw a few meshes many times.
    let mut built: std::collections::BTreeMap<(Kind, bool), Vec<Handle<Mesh>>> = Default::default();
    let mut shapes = |prop: Prop, r: f32| {
        let n = prop.kind.variants();
        let set = built
            .entry((prop.kind, prop.snow))
            .or_insert_with(|| (0..n).map(|v| meshes.add(prop.mesh(&prims, v))).collect());
        set[(r * n as f32) as usize % set.len()].clone()
    };
    for (prop, p, scale, yaw) in props {
        // Per-tree variant from its position, so neighbours differ.
        let mesh = shapes(prop, hash((p.x * 8.0) as i32, (p.y * 8.0) as i32, 1300));
        commands.spawn((
            crate::menu::MatchEntity,
            Scenery { at: p, radius: prop.kind.reach() * scale },
            Mesh3d(mesh),
            MeshMaterial3d(foliage.clone()),
            Transform::from_xyz(p.x, layout.height(p), p.y)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::new(1.0, prop.stretch, 1.0) * scale),
        ));
    }
    // Broken rock along our own map's edges: heaps with gaps between them, big ones up the slope,
    // sunk in it and tipped with it.
    let (w, h) = (layout.width, layout.height);
    let perimeter = 2.0 * (w + h);
    let heaps = if layout.source.is_some() { 0 } else { (perimeter / 3.2) as i32 };
    for k in 0..heaps {
        let r = |n: i32| hash(k, n, 1700);
        let t = k as f32 * 3.2 + r(0) * 3.0;
        let heap = fbm(t * 0.045, 0.5, 3, 1701);
        if r(3) > (heap - 0.38) * 4.0 {
            continue;
        }
        let (edge_p, outward) = if t < w {
            (Vec2::new(t, 0.0), Vec2::NEG_Y)
        } else if t < w + h {
            (Vec2::new(w, t - w), Vec2::X)
        } else if t < 2.0 * w + h {
            (Vec2::new(2.0 * w + h - t, h), Vec2::Y)
        } else {
            (Vec2::new(0.0, perimeter - t), Vec2::NEG_X)
        };
        let out = 2.0 + r(1) * 17.0;
        let p = edge_p + outward * out;
        let s = 0.5 + r(2).powi(3) * 2.6 + out * 0.045;
        let tip = Quat::from_euler(EulerRot::YXZ, r(4) * std::f32::consts::TAU, (r(5) - 0.5) * 0.7, (r(6) - 0.5) * 0.7);
        commands.spawn((
            crate::menu::MatchEntity,
            // Hidden until the ground beside it is explored; no building reaches it.
            Scenery { at: p, radius: 0.0 },
            Mesh3d(shapes(Prop::new(Kind::Rock), r(7))),
            MeshMaterial3d(foliage.clone()),
            Transform::from_xyz(p.x, layout.height(p) - s * 0.25, p.y).with_rotation(tip).with_scale(Vec3::splat(s)),
        ));
    }
    for (shape, runs) in clutter::chunks(&layout, &prims, &items) {
        let indices = shape.indices.clone();
        let mesh = meshes.add(shape.mesh());
        let shown = vec![true; runs.len()];
        commands.spawn((
            crate::menu::MatchEntity,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(foliage.clone()),
            ClutterChunk { mesh, indices, items: runs, shown },
        ));
    }
}

/// Every bridge of an imported map as a concrete deck: a slab along the walkable deck
/// (`MapFile::bridge_deck_at`, `g2_maps::bridge_deck_width` wide), a low parapet on each side and
/// piers down to the ground. Our own shapes; the original bridge models aren't used.
fn spawn_bridges(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    file: &MapFile,
) {
    if file.bridges.is_empty() {
        return;
    }
    let deck = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.43, 0.38),
        perceptual_roughness: 0.9,
        ..default()
    });
    let rail = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.34, 0.30),
        perceptual_roughness: 0.9,
        ..default()
    });
    let plain = |c: [f32; 3]| StandardMaterial {
        base_color: Color::srgb(c[0], c[1], c[2]),
        perceptual_roughness: 0.95,
        ..default()
    };
    let asphalt = materials.add(plain([0.17, 0.165, 0.16]));
    let paint = materials.add(plain([0.62, 0.58, 0.46]));
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let scaffolding = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.48, 0.26),
        perceptual_roughness: 0.85,
        ..default()
    });
    let per = g2_maps::SAGE_PER_WORLD as f32;
    for (k, b) in file.bridges.iter().enumerate() {
        let width = g2_maps::bridge_deck_width(&b.name) / per;
        let a = Vec2::from(file.to_world(b.a.0, b.a.1));
        let z = Vec2::from(file.to_world(b.b.0, b.b.1));
        let len = a.distance(z);
        if len < 1.0 {
            continue;
        }
        let dir = (z - a) / len;
        // The walkable deck reaches one height cell past each end so it meets the banks.
        let reach = g2_maps::SAGE_PER_CELL as f32 / per;
        let (ya, yz) = (file.surface_y(a.x, a.y), file.surface_y(z.x, z.y));
        let mid = (a + z) / 2.0;
        let pitch = ((yz - ya) / len).atan();
        let rot = Quat::from_rotation_y(-dir.y.atan2(dir.x)) * Quat::from_rotation_z(pitch);
        let thick = 0.8;
        let centre = Vec3::new(mid.x, (ya + yz) / 2.0 - thick / 2.0, mid.y);
        commands
            .spawn((
                crate::menu::MatchEntity,
                BridgePart { index: k as u16, shown: Shown::Standing },
                Transform::from_translation(centre).with_rotation(rot),
                Visibility::default(),
            ))
            .with_children(|c| {
                c.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(deck.clone()),
                    Transform::from_scale(Vec3::new(len + 2.0 * reach, thick, width)),
                ));
                for side in [-1.0, 1.0] {
                    c.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(rail.clone()),
                        Transform::from_xyz(0.0, thick / 2.0 + 0.5, side * (width / 2.0 - 0.35)).with_scale(Vec3::new(
                            len + 2.0 * reach,
                            1.0,
                            0.7,
                        )),
                    ));
                }
                // A worn road down the middle with its line, joints across it, posts along the rails.
                let whole = len + 2.0 * reach;
                let top = thick / 2.0;
                let mut bar = |m: &Handle<StandardMaterial>, at: Vec3, size: Vec3| {
                    c.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(m.clone()),
                        Transform::from_translation(at).with_scale(size),
                    ));
                };
                let road = (width - 3.6).max(width * 0.6);
                bar(&asphalt, Vec3::new(0.0, top, 0.0), Vec3::new(whole - 0.4, 0.08, road));
                for side in [-1.0, 1.0] {
                    let z = side * (road / 2.0 - 0.45);
                    bar(&paint, Vec3::new(0.0, top + 0.03, z), Vec3::new(whole - 1.2, 0.06, 0.16));
                }
                let along = |n: i32, k: i32| whole * ((k as f32 + 0.5) / n as f32 - 0.5);
                let dashes = (whole / 5.0).round().max(1.0) as i32;
                for k in 0..dashes {
                    bar(&paint, Vec3::new(along(dashes, k), top + 0.03, 0.0), Vec3::new(2.4, 0.06, 0.2));
                }
                let joints = (whole / 12.0).round().max(1.0) as i32;
                for k in 0..joints {
                    let x = along(joints, k);
                    bar(&rail, Vec3::new(x, top + 0.035, 0.0), Vec3::new(0.3, 0.07, width - 1.0));
                    for side in [-1.0, 1.0] {
                        let z = side * (width / 2.0 - 0.35);
                        bar(&deck, Vec3::new(x, top + 0.75, z), Vec3::new(0.9, 1.5, 0.95));
                        bar(&deck, Vec3::new(x, -0.55, z), Vec3::new(0.7, 1.0, 0.8));
                    }
                }
            });
        // Piers every ~12 units, from the deck down to the ground below (bed or bank).
        let piers = (len / 12.0).floor() as i32;
        for k in 1..piers {
            let t = k as f32 / piers as f32;
            let p = a.lerp(z, t);
            let top = ya + (yz - ya) * t - thick;
            let bottom = file.ground_y(p.x, p.y) - 1.0;
            let h = top - bottom;
            if h < 0.5 {
                continue;
            }
            commands.spawn((
                crate::menu::MatchEntity,
                Mesh3d(cube.clone()),
                MeshMaterial3d(rail.clone()),
                Transform::from_translation(Vec3::new(p.x, bottom + h / 2.0, p.y))
                    .with_rotation(Quat::from_rotation_y(-dir.y.atan2(dir.x)))
                    .with_scale(Vec3::new(1.6, h, width * 0.8)),
            ));
        }
        // The fallen deck: a broken stub at each end, hinged at the bank and sagging over the
        // gap, and slabs of deck and rail jutting out of the water (or lying on the dry bed)
        // below. Hidden until the sim says the deck is down.
        let yaw = Quat::from_rotation_y(-dir.y.atan2(dir.x));
        let stub = (len * 0.3).max(4.0);
        let mut ruin = commands.spawn((
            crate::menu::MatchEntity,
            BridgePart { index: k as u16, shown: Shown::Down },
            Transform::default(),
            Visibility::Hidden,
        ));
        ruin.with_children(|c| {
            for (end, y, sign) in [(a, ya, 1.0_f32), (z, yz, -1.0)] {
                let hinge = Vec3::new(end.x, y - thick / 2.0, end.y) - Vec3::new(dir.x, 0.0, dir.y) * sign * reach;
                let tilt = yaw * Quat::from_rotation_z(-0.35 * sign);
                let length = stub + reach;
                c.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(deck.clone()),
                    Transform::from_translation(hinge + tilt * Vec3::X * sign * length / 2.0)
                        .with_rotation(tilt)
                        .with_scale(Vec3::new(length, thick, width)),
                ));
            }
            let below = |p: Vec2| {
                let (sx, sy) = file.to_sage(p.x, p.y);
                let water = file.water.iter().find(|w| inside(&w.outline, sx, sy));
                let ground = file.ground_y(p.x, p.y);
                water.map_or(ground, |w| ground.max((w.z - file.base_height) / per))
            };
            for j in 0..9 {
                let r = |n: u32| hash(k as i32, j, 2100 + n);
                let p = a.lerp(z, 0.3 + 0.4 * r(0)) + Vec2::new(-dir.y, dir.x) * (r(1) - 0.5) * width * 0.9;
                let size = Vec3::new(2.0 + r(2) * 5.0, 0.6 + r(3) * 0.6, 1.5 + r(4) * width * 0.4);
                c.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(if j % 3 == 0 { rail.clone() } else { deck.clone() }),
                    Transform::from_translation(Vec3::new(p.x, below(p) + size.y * 0.2, p.y))
                        .with_rotation(
                            Quat::from_rotation_y(r(5) * std::f32::consts::TAU)
                                * Quat::from_rotation_x((r(6) - 0.5) * 1.2)
                                * Quat::from_rotation_z((r(7) - 0.5) * 0.9),
                        )
                        .with_scale(size),
                ));
            }
        });
        // Repair scaffolding: a lattice of posts and beams along the gap while a constructor
        // works on the fallen deck (Zero Hour raises `BridgeScaffold01` pieces the same way).
        let mut scaffold = commands.spawn((
            crate::menu::MatchEntity,
            BridgePart { index: k as u16, shown: Shown::Repairing },
            Transform::default(),
            Visibility::Hidden,
        ));
        scaffold.with_children(|c| {
            let posts = ((len / 4.0).floor() as i32).max(2);
            for j in 0..=posts {
                let t = j as f32 / posts as f32;
                let p = a.lerp(z, t);
                let top = ya + (yz - ya) * t;
                let bottom = file.ground_y(p.x, p.y) - 0.5;
                let h = (top - bottom).max(0.5);
                for side in [-1.0, 1.0] {
                    let q = p + Vec2::new(-dir.y, dir.x) * side * (width / 2.0 - 0.5);
                    c.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(scaffolding.clone()),
                        Transform::from_translation(Vec3::new(q.x, bottom + h / 2.0, q.y))
                            .with_scale(Vec3::new(0.35, h, 0.35)),
                    ));
                }
            }
            c.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(scaffolding.clone()),
                Transform::from_translation(centre + Vec3::Y * (thick / 2.0))
                    .with_rotation(rot)
                    .with_scale(Vec3::new(len, 0.3, width)),
            ));
        });
    }
}

/// Which state of its bridge a `BridgePart` is drawn in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    Standing,
    Down,
    Repairing,
}

/// Part of bridge `index`'s drawing: its standing deck, its ruin, or the repair scaffolding.
#[derive(Component)]
struct BridgePart {
    index: u16,
    shown: Shown,
}

/// Shows each bridge as the sim has it: the deck while it stands, the ruin once it fell, and the
/// ruin with scaffolding while a constructor repairs it.
fn show_bridges(sim: Res<Sim>, mut parts: Query<(&BridgePart, &mut Visibility)>) {
    for (part, mut vis) in &mut parts {
        let Some(b) = sim.world.bridge(part.index) else { continue };
        let repairing =
            b.down && sim.world.entities().any(|e| e.order == (g2_sim::Order::RepairBridge { bridge: part.index }));
        let on = match part.shown {
            Shown::Standing => !b.down,
            Shown::Down => b.down,
            Shown::Repairing => repairing,
        };
        let want = if on { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_deterministic_and_bounded() {
        for i in 0..500 {
            let (x, y) = (i as f32 * 1.37, i as f32 * -0.71);
            let a = fbm(x, y, 4, 9);
            assert_eq!(a, fbm(x, y, 4, 9));
            assert!((0.0..=1.0).contains(&a));
        }
    }

    fn built_in() -> Sim {
        Sim::new(g2_rules::crater_ridge(), None, 1, Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Gla], true))
    }

    #[test]
    fn playable_area_stays_flat_enough_for_the_flat_sim_ground() {
        let sim = built_in();
        let layout = Layout::from_sim(&sim);
        for j in 0..40 {
            for i in 0..40 {
                let p = Vec2::new(30.0 + i as f32 * 8.5, 30.0 + j as f32 * 8.5);
                assert!(layout.height(p).abs() < 0.5, "height {} at {p}", layout.height(p));
            }
        }
    }

    #[test]
    fn props_never_block_roads_bases_or_resources() {
        let sim = built_in();
        let layout = Layout::from_sim(&sim);
        let props = scatter(&layout);
        assert!(props.len() > 50, "{} props", props.len());
        for (_, p, _, _) in props {
            assert!(layout.road(p) > 0.0);
            for &(c, r) in &layout.clearings {
                assert!(c.distance(p) > r);
            }
        }
    }

    #[test]
    fn props_under_a_building_are_hidden_and_return_when_it_is_gone() {
        let mut sim = built_in();
        // Cover only: with the fog on, the far prop would stay hidden as unexplored.
        sim.fog = false;
        let cc = sim.world.entities().find(|e| sim.world.rules.def(e.def).is_building()).unwrap();
        let (at, owner) = (to_world(cc.pos).xz(), cc.owner.unwrap());
        let mut app = App::new();
        app.insert_resource(sim).add_systems(Update, clear_under_buildings);
        let under = app.world_mut().spawn((Scenery { at, radius: 1.0 }, Visibility::default())).id();
        let far =
            app.world_mut().spawn((Scenery { at: at + Vec2::splat(200.0), radius: 1.0 }, Visibility::default())).id();
        app.update();
        assert_eq!(app.world().get::<Visibility>(under), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(far), Some(&Visibility::Inherited));
        // Surrender removes all of that player's buildings at the next cleanup.
        let mut sim = app.world_mut().resource_mut::<Sim>();
        sim.world.submit(owner, g2_sim::CommandKind::Surrender);
        for _ in 0..10 {
            sim.world.step();
        }
        assert!(sim.world.entities().all(|e| e.owner != Some(owner)));
        app.update();
        assert_eq!(app.world().get::<Visibility>(under), Some(&Visibility::Inherited));
    }

    /// Under fog, props stand taller than the fog sheet, so those on unexplored ground are
    /// hidden; they appear once a unit has seen the spot.
    #[test]
    fn props_on_unexplored_ground_are_hidden_until_explored() {
        // A human local player and a passive opponent, so only our dozer explores.
        let players = Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Gla], false)
            .map(|p| g2_sim::PlayerSetup { ai: None, ..p });
        let sim = Sim::new(g2_rules::crater_ridge(), None, 1, players);
        let dozer = sim
            .world
            .entities()
            .find(|e| e.owner == Some(sim.local) && sim.world.rules.def(e.def).is_constructor())
            .unwrap();
        let (home, dozer) = (to_world(dozer.pos).xz(), dozer.id);
        // Away from the starting supply center (east of the command center) and its
        // collectors' trips to the pile, so nothing but the dozer explores it.
        let spot = home + Vec2::new(0.0, 70.0);
        let mut app = App::new();
        app.insert_resource(sim).add_systems(Update, clear_under_buildings);
        // Beside the dozer, clear of the command center's footprint: seen from the start.
        let (near, out) = (home + Vec2::new(8.0, 4.0), spot);
        let near = app.world_mut().spawn((Scenery { at: near, radius: 0.5 }, Visibility::default())).id();
        let out = app.world_mut().spawn((Scenery { at: out, radius: 0.5 }, Visibility::default())).id();
        app.update();
        assert_eq!(app.world().get::<Visibility>(near), Some(&Visibility::Inherited), "seen from the start");
        assert_eq!(app.world().get::<Visibility>(out), Some(&Visibility::Hidden), "not explored yet");
        let mut sim = app.world_mut().resource_mut::<Sim>();
        sim.order(g2_sim::CommandKind::Move {
            units: vec![dozer],
            target: crate::sim::to_sim(Vec3::new(spot.x, 0.0, spot.y)),
        });
        // 70 units at the dozer's speed is well under a minute.
        for _ in 0..30 * 60 {
            if sim.explored_at(spot.x, spot.y) {
                break;
            }
            sim.world.step();
        }
        assert!(sim.explored_at(spot.x, spot.y), "the dozer reached the spot");
        app.update();
        assert_eq!(app.world().get::<Visibility>(out), Some(&Visibility::Inherited), "explored now");
    }

    /// An enemy building raised in the fog leaves the props on its footprint alone: a clearing
    /// in an explored grove would give it away. The spot is explored (our dozer drove there and
    /// back) but out of sight when the enemy builds on it.
    #[test]
    fn an_unseen_enemy_building_does_not_clear_props() {
        let players = Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Gla], false)
            .map(|p| g2_sim::PlayerSetup { ai: None, ..p });
        let mut sim = Sim::new(g2_rules::crater_ridge(), None, 1, players);
        let mine = |sim: &Sim, owner| {
            sim.world
                .entities()
                .find(|e| e.owner == Some(owner) && sim.world.rules.def(e.def).is_constructor())
                .unwrap()
                .id
        };
        let (ours, theirs) = (mine(&sim, sim.local), mine(&sim, g2_sim::PlayerId(1)));
        let home = sim.world.entity(ours).unwrap().pos;
        let spot = g2_sim::Vec2::from_int(200, 140) + g2_sim::Vec2::from_int(30, 30);
        sim.order(g2_sim::CommandKind::Move { units: vec![ours], target: spot });
        for _ in 0..30 * 120 {
            if sim.world.vision(sim.local).is_visible(spot) {
                break;
            }
            sim.world.step();
        }
        sim.order(g2_sim::CommandKind::Move { units: vec![ours], target: home });
        for _ in 0..30 * 120 {
            if !sim.world.vision(sim.local).is_visible(spot) {
                break;
            }
            sim.world.step();
        }
        let explored_out_of_sight = |s: &Sim| {
            let v = s.world.vision(s.local);
            v.is_explored(spot) && !v.is_visible(spot)
        };
        assert!(explored_out_of_sight(&sim), "the spot is explored, then left");
        let barracks = sim.world.rules.find("GLA Barracks").unwrap();
        sim.world.submit(
            g2_sim::PlayerId(1),
            g2_sim::CommandKind::Build { builder: theirs, def: barracks, pos: spot, facing: g2_sim::Angle(0) },
        );
        let built = |s: &Sim| s.world.entities().any(|e| e.def == barracks && e.pos == spot);
        for _ in 0..30 * 120 {
            if built(&sim) {
                break;
            }
            sim.world.step();
        }
        assert!(built(&sim) && explored_out_of_sight(&sim), "a foundation stands on the spot, unseen");
        let at = to_world(spot).xz();
        let mut app = App::new();
        app.insert_resource(sim).add_systems(Update, clear_under_buildings);
        let prop = app.world_mut().spawn((Scenery { at, radius: 1.0 }, Visibility::default())).id();
        app.update();
        assert_eq!(app.world().get::<Visibility>(prop), Some(&Visibility::Inherited), "the grove gives nothing away");
        app.world_mut().resource_mut::<Sim>().fog = false;
        app.update();
        assert_eq!(app.world().get::<Visibility>(prop), Some(&Visibility::Hidden), "shown, the foundation clears it");
    }

    /// A remembered building destroyed out of sight keeps the props on its footprint hidden
    /// (trees growing back would give the kill away) until its spot is seen again.
    #[test]
    fn a_ghost_keeps_its_props_hidden_until_seen() {
        let players = Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Gla], false)
            .map(|p| g2_sim::PlayerSetup { ai: None, ..p });
        let sim = Sim::new(g2_rules::crater_ridge(), None, 1, players);
        let enemy = g2_sim::PlayerId(1);
        let rules = sim.world.rules;
        let dozer =
            sim.world.entities().find(|e| e.owner == Some(sim.local) && rules.def(e.def).is_constructor()).unwrap().id;
        let cc = sim.world.entities().find(|e| e.owner == Some(enemy) && rules.def(e.def).is_building()).unwrap();
        let (cc, cc_pos) = (cc.id, cc.pos);
        let home = sim.world.entity(dozer).unwrap().pos;
        let mut app = App::new();
        app.insert_resource(sim).add_systems(Update, clear_under_buildings);
        let prop =
            app.world_mut().spawn((Scenery { at: to_world(cc_pos).xz(), radius: 1.0 }, Visibility::default())).id();
        let step_until = |app: &mut App, done: &dyn Fn(&Sim) -> bool, what: &str| {
            for _ in 0..30 * 120 {
                if done(app.world().resource::<Sim>()) {
                    return;
                }
                app.world_mut().resource_mut::<Sim>().world.step();
            }
            panic!("timed out: {what}");
        };
        let order = |app: &mut App, target| {
            app.world_mut().resource_mut::<Sim>().order(g2_sim::CommandKind::Move { units: vec![dozer], target });
        };
        let near = cc_pos - g2_sim::Vec2::from_int(21, 0);
        order(&mut app, near);
        step_until(&mut app, &|s| s.remembers(cc), "scouted");
        order(&mut app, home);
        step_until(&mut app, &|s| !s.sees(s.world.entity(cc).unwrap()), "out of sight");
        app.world_mut().resource_mut::<Sim>().world.submit(enemy, g2_sim::CommandKind::Surrender);
        step_until(&mut app, &|s| s.world.entity(cc).is_none(), "destroyed");
        app.update();
        assert_eq!(app.world().get::<Visibility>(prop), Some(&Visibility::Hidden), "the ghost keeps its clearing");
        order(&mut app, near);
        step_until(&mut app, &|s| !s.remembers(cc), "seen again");
        app.update();
        assert_eq!(app.world().get::<Visibility>(prop), Some(&Visibility::Inherited), "trees back once seen");
    }

    fn imported(name: &str) -> Sim {
        let file = g2_maps::load_file_named(&g2_maps::vendored_root(), name).unwrap();
        let map = file.to_map_def(name);
        Sim::new(map, Some(file), 1, Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Gla], true))
    }

    /// Imported terrain: bases sit on the ground they were designed for, original trees are
    /// placed but never on a base or in water, and the land goes on past the edge.
    #[test]
    fn imported_terrain_keeps_the_original_layout() {
        let sim = imported("zh:Tournament Desert");
        let layout = Layout::from_sim(&sim);
        // Start positions are on the battlefield level (base_height), not on a hill or in a pit.
        for &s in &sim.world.map.spawns {
            let p = to_world(s).xz();
            assert!(layout.height(p).abs() < 4.0, "start at {p} is at height {}", layout.height(p));
        }
        let props = scatter(&layout);
        assert!(props.len() > 100, "{} props from the original placements", props.len());
        for (_, p, _, _) in &props {
            assert!(layout.water_depth(*p).is_none() && layout.border(*p) < 0.05);
            assert!(layout.clearings.iter().all(|&(c, r)| c.distance(*p) > r));
        }
        // Past the edge the author's own land goes on, up to where the file ends; from there on
        // it is smooth: no steps between neighbouring vertices.
        let file = sim.source.as_ref().unwrap();
        for i in 0..200 {
            let x = i as f32 * layout.width / 200.0;
            assert_eq!(layout.height(Vec2::new(x, -30.0)), file.ground_y(x, -30.0));
            let (a, b) = (layout.height(Vec2::new(x, -59.9)), layout.height(Vec2::new(x + 1.5, -59.9)));
            assert!((a - b).abs() < 4.0, "step {a} -> {b} at x {x}");
        }
    }

    /// Land outside the map that its author left as the editor filled it takes after the map's own.
    #[test]
    fn unpainted_surroundings_take_after_the_map() {
        for (name, filler) in [("zh:Bear Town Beatdown", "AsphaltType1"), ("zh:Winding River", "SandMediumType9blue2")]
        {
            let sim = imported(name);
            let layout = Layout::from_sim(&sim);
            assert_eq!(layout.unpainted, Some(filler), "{name}");
            for k in 1..60 {
                let (x, y) = (layout.width * k as f32 / 60.0 + 0.3, 20.3);
                assert_eq!(layout.class(Vec2::new(x, -y)), layout.class(Vec2::new(x, y)), "{name} at {x}");
            }
        }
        // What an author did paint stays.
        let sim = imported("zh:Alpine Assault");
        assert_eq!(Layout::from_sim(&sim).unpainted, None);
    }

    /// The map itself is as light as the fog leaves it, and the ground ends in full dark, on our own
    /// map and on imported ones: nobody sees the end of the world.
    #[test]
    fn the_ground_ends_in_the_dark() {
        for sim in [built_in(), imported("zh:Tournament Desert"), imported("zh:Red Rock")] {
            let layout = Layout::from_sim(&sim);
            let (w, h, m) = (layout.width, layout.height, layout.margin());
            for k in 0..=20 {
                let t = k as f32 / 20.0;
                for p in [Vec2::new(w * t, 0.0), Vec2::new(w, h * t), Vec2::new(w, h) * t] {
                    assert_eq!(layout.dusk(p), 0.0);
                }
                for p in [Vec2::new(w * t, -m), Vec2::new(w + m, h * t), Vec2::new(w * t, h + m)] {
                    assert_eq!(layout.dusk(p), 1.0);
                }
            }
            let (mesh, points) = fog_sheet(&layout);
            assert_eq!(mesh.count_vertices(), ground_mesh(&layout).count_vertices());
            // The outermost points lie within a cell of the end.
            assert!(points.iter().filter(|(p, _)| p.x < -m + 0.1 || p.y < -m + 0.1).all(|p| p.1 == 1.0));
        }
    }

    #[test]
    fn water_surfaces_stay_on_the_ground() {
        let sim = imported("gen:Golden Oasis");
        let layout = Layout::from_sim(&sim);
        let file = sim.source.as_ref().unwrap();
        assert!(!file.water.is_empty());
        let ((w, h), m) = (file.world_size(), layout.margin() + 0.01);
        for water in &file.water {
            let Some(mesh) = water::mesh(&layout, water) else { continue };
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no positions")
            };
            for p in pos {
                assert!((-m..=w + m).contains(&p[0]) && (-m..=h + m).contains(&p[2]), "{p:?}");
            }
        }
    }

    /// Many maps have one water area under all of them that surfaces only in the hollows. Ground
    /// above it is dry: it keeps its trees and isn't painted as a lake bed, and no lake is drawn
    /// where none can be seen.
    #[test]
    fn ground_above_a_water_area_is_dry_land() {
        let sim = imported("zh:Golden Oasis");
        let layout = Layout::from_sim(&sim);
        let props = scatter(&layout);
        let above = |p: Vec2| layout.shore(p).is_some_and(|d| d < -1.5);
        let dry = props.iter().filter(|(_, p, _, _)| above(*p)).count();
        assert!(dry > 20, "{dry} trees on dry land over a water area");
        assert!(props.iter().all(|(_, p, _, _)| layout.water_depth(*p).is_none()));
        for w in &sim.source.as_ref().unwrap().water {
            let Some(mesh) = water::mesh(&layout, w) else { continue };
            let Some(bevy::mesh::VertexAttributeValues::Float32x4(depth)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("no depths")
            };
            let deepest = depth.iter().map(|d| d[0]).fold(f32::MIN, f32::max);
            println!("deepest {deepest}");
            assert!(deepest > 0.3, "a lake {deepest} deep");
        }
    }

    /// A forest is thousands of trees, so none may cost more than the lumps they replaced.
    #[test]
    fn plants_and_rocks_stay_cheap() {
        let prims = Prims::new();
        let kinds = [
            Kind::Acacia,
            Kind::Broadleaf,
            Kind::Autumn,
            Kind::Blossom,
            Kind::Birch,
            Kind::Willow,
            Kind::Conifer,
            Kind::Bamboo,
            Kind::Palm,
            Kind::Stump,
            Kind::Bush,
            Kind::Rock,
        ];
        for kind in kinds {
            for (v, snow) in (0..kind.variants()).flat_map(|v| [(v, false), (v, true)]) {
                let mesh = Prop { snow, ..Prop::new(kind) }.mesh(&prims, v);
                let n = mesh.indices().unwrap().len() / 3;
                if v == 0 && !snow {
                    println!("{kind:?}: {n} triangles");
                }
                assert!((30..1700).contains(&n), "{kind:?} {v}: {n} triangles");
                let Some(bevy::mesh::VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("no positions")
                };
                let far = at.iter().map(|p| Vec2::new(p[0], p[2]).length()).fold(0.0, f32::max);
                assert!(far.is_finite() && far < kind.reach() * 1.35, "{kind:?} {v} reaches {far}");
            }
        }
    }

    /// Clutter, on the built-in map and on imported ones (Tournament Desert has civilian
    /// buildings and props of its own, Red Rock is the densest): plenty of it, and none on a
    /// base's build area, a resource's site or a civilian building, on a road (only an
    /// imported map's own cars and street lamps may be), in water, or on a tree.
    #[test]
    fn clutter_stays_off_bases_resources_buildings_and_roads() {
        for sim in [built_in(), imported("zh:Tournament Desert"), imported("zh:Red Rock")] {
            let layout = Layout::from_sim(&sim);
            let props = scatter(&layout);
            let trees: Vec<(Vec2, f32)> = props.iter().map(|&(k, p, s, _)| (p, k.kind.clearance() * s)).collect();
            let items = clutter::place(&layout, trees.clone());
            let name = &sim.world.map.name;
            assert!(items.len() > 80, "{name}: {} items", items.len());
            let map = &sim.world.map;
            let p = |v: g2_sim::Vec2| Vec2::new(v.x.to_f32(), v.y.to_f32());
            for item in &items {
                for (at, r) in item.footprint() {
                    for &s in &map.spawns {
                        assert!(p(s).distance(at) > BASE_SITE + r, "{name}: {item:?} in a base");
                    }
                    for &(res, _) in map.supply_piles.iter().chain(&map.oil_wells) {
                        assert!(p(res).distance(at) > RESOURCE_SITE + r, "{name}: {item:?} at a resource");
                    }
                    for h in &map.civilians {
                        assert!(p(h.at).distance(at) > h.reach().to_f32() + r, "{name}: {item:?} in a building");
                    }
                    let parked = layout.source.is_some() && item.kind.kerbside();
                    assert!(parked || layout.road(at) > 0.0, "{name}: {item:?} on a road");
                    assert!(layout.water_depth(at).is_none() && layout.border(at) < 0.05, "{name}: {item:?}");
                    assert!(trees.iter().all(|&(t, tr)| t.distance(at) > tr + r), "{name}: {item:?} on a tree");
                }
            }
        }
    }

    /// An Alpine map is green with grey roads and a real railway, not savanna criss-crossed by dirt
    /// roads, and one map's roads aren't laid over another's.
    #[test]
    fn an_imported_map_has_its_own_colours_and_roads() {
        use roads::Surface;
        let sim = imported("zh:Alpine Assault");
        let layout = Layout::from_sim(&sim);
        let (mut green, mut open) = (0, 0);
        for j in 0..60 {
            for i in 0..60 {
                let p = Vec2::new(i as f32 + 0.5, j as f32 + 0.5) / 60.0 * Vec2::new(layout.width, layout.height);
                if layout.ground_mix(p).unwrap()[Ground::Grass as usize] == 1.0 && layout.border(p) == 0.0 {
                    let [r, g, b, _] = layout.color(p);
                    open += 1;
                    green += usize::from(g > r && g > b);
                }
            }
        }
        assert!(open > 500 && green * 10 > open * 8, "{green} of {open} grassy points are green");
        let count = |f: fn(Surface) -> bool| layout.roads.iter().filter(|r| f(r.kind.surface)).count();
        assert!(count(|s| s == Surface::Rails) > 100);
        assert!(count(|s| matches!(s, Surface::Asphalt(_))) > 40);
        let start = std::time::Instant::now();
        let paint = roads::Paint::of(&layout);
        println!("painted {} x {} units in {:?}", layout.width, layout.height, start.elapsed());
        // The middle of a stretch of railway is painted over the ground.
        let rails = layout.roads.iter().filter(|r| r.kind.surface == Surface::Rails).map(|r| r.point(0.5));
        let inside = Rect::new(2.0, 2.0, layout.width - 2.0, layout.height - 2.0);
        let rails: Vec<Vec2> = rails.filter(|&p| inside.contains(p)).collect();
        assert!(rails.len() > 60 && rails.iter().all(|&p| paint.at(p).w > 0.8));
        // The built-in map has none of it: its roads are in the ground's own colours.
        let sim = built_in();
        assert_eq!(roads::Paint::of(&Layout::from_sim(&sim)).at(Vec2::splat(100.0)), Vec4::ZERO);
    }

    /// The same map always gets the same scenery, clutter and ground marks; a different map
    /// gets different ones.
    #[test]
    fn scenery_clutter_and_marks_are_deterministic_per_map() {
        let build = |sim: &Sim| {
            let layout = Layout::from_sim(sim);
            let props = scatter(&layout);
            let trees = props.iter().map(|&(k, p, s, _)| (p, k.kind.clearance() * s)).collect();
            let items = clutter::place(&layout, trees);
            let marks = marks::paint(&layout, &[]).image().data.unwrap();
            (props, items, marks)
        };
        let (a, b) = (build(&built_in()), build(&built_in()));
        assert!(a.0 == b.0 && a.1 == b.1 && a.2 == b.2, "Crater Ridge built twice differs");
        let (c, d) = (build(&imported("zh:Tournament Desert")), build(&imported("zh:Tournament Desert")));
        assert!(c.0 == d.0 && c.1 == d.1 && c.2 == d.2, "Tournament Desert built twice differs");
        assert_ne!(a.1, c.1);
    }

    /// Roads carry tyre ruts and the open field scorch marks, both inside the texture.
    #[test]
    fn marks_wear_the_roads_and_scorch_the_field() {
        let sim = built_in();
        let layout = Layout::from_sim(&sim);
        let m = marks::paint(&layout, &[]);
        let mut rutted = 0;
        let road = &layout.roads[0];
        for i in 0..200 {
            let t = i as f32 / 200.0;
            // Across the road at this point: some texel is darkened by a rut.
            if (-40..=40).any(|k| m.at(road.point(t) + road.normal(t) * k as f32 * 0.1).0 < 0.9) {
                rutted += 1;
            }
        }
        assert!(rutted > 100, "ruts at {rutted} of 200 points along the main road");
        let scorched = (0..400 * 400).filter(|n| m.at(Vec2::new((n % 400) as f32, (n / 400) as f32)).2 > 0.5).count();
        assert!(scorched > 100, "{scorched} scorched units");
        for &(c, r) in &layout.sites {
            assert!(m.at(c).2 < 0.01 && m.at(c + Vec2::X * r * 0.5).2 < 0.01, "a scorch in a base or resource site");
        }
    }

    /// A clutter chunk drops an item's triangles when a building covers it, and gets them back
    /// when the building is gone.
    #[test]
    fn clutter_under_a_building_is_hidden_and_returns() {
        let mut sim = built_in();
        sim.fog = false;
        let cc = sim.world.entities().find(|e| sim.world.rules.def(e.def).is_building()).unwrap();
        let (at, owner) = (to_world(cc.pos).xz(), cc.owner.unwrap());
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Mesh>();
        app.insert_resource(sim).add_systems(Update, hide_clutter);
        let prims = Prims::new();
        let mut shape = shapes::Shape::default();
        let mut items = Vec::new();
        for (k, p) in [at, at + Vec2::splat(200.0)].into_iter().enumerate() {
            let start = shape.indices.len();
            let place = bevy::math::Affine3A::from_translation(Vec3::new(p.x, 0.0, p.y));
            shapes::clutter(&prims, &mut shape, Clutter::Crates(2), place, k as u32, Vec3::ONE);
            items.push((p, Clutter::Crates(2).radius(), start..shape.indices.len()));
        }
        let (all, far) = (shape.indices.len(), items[1].2.len());
        let indices = shape.indices.clone();
        let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(shape.mesh());
        app.world_mut().spawn(ClutterChunk { mesh: mesh.clone(), indices, shown: vec![true; 2], items });
        let count = |app: &App| app.world().resource::<Assets<Mesh>>().get(&mesh).unwrap().indices().unwrap().len();
        app.update();
        assert_eq!(count(&app), far, "only the far crates are drawn");
        let mut sim = app.world_mut().resource_mut::<Sim>();
        sim.world.submit(owner, g2_sim::CommandKind::Surrender);
        for _ in 0..10 {
            sim.world.step();
        }
        app.update();
        assert_eq!(count(&app), all, "both drawn once the base is gone");
    }
}
