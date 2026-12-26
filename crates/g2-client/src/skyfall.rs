//! What generals' powers bring down from the sky and the simulation keeps (`World::drops`,
//! `World::blasts`, `World::beams`): soldiers on parachutes, bombs falling, mines on their way,
//! and the orbital cannon's beam; and the lights on charges stuck to something, and the
//! ring round a spot looked at from above. Each is drawn from the simulation's own state every
//! frame, so nothing here can drift from it.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use g2_sim::defs::Cargo;
use g2_sim::{Fx, TICKS_PER_SECOND, Vec2 as SimVec2};

use crate::menu::MatchEntity;
use crate::sim::Sim;
use crate::view::SUPPORT_HEIGHT;

/// How high the beam comes from: out of the picture at any zoom.
const SKY: f32 = 160.0;
/// What the shaft above a beam's foot is wide, of the burn's radius.
const SHAFT: f32 = 0.32;

pub struct SkyfallPlugin;

impl Plugin for SkyfallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, (falling, beams, charges, scans).after(crate::menu::MenuSet));
    }
}

#[derive(Resource)]
struct Kit {
    canopy: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    bomb: Handle<Mesh>,
    cloth: [Handle<StandardMaterial>; 3],
    dark: Handle<StandardMaterial>,
    core: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
    pool: Handle<StandardMaterial>,
    bulb: Handle<Mesh>,
    red: Handle<StandardMaterial>,
    goods: Handle<Mesh>,
    ring: Handle<Mesh>,
}

fn setup(
    mut commands: Commands,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else { return };
    let cloth = [(0.42, 0.45, 0.36), (0.45, 0.2, 0.17), (0.55, 0.45, 0.28)].map(|(r, g, b)| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: 0.95,
            double_sided: true,
            cull_mode: None,
            ..default()
        })
    });
    let mut light = |c: Color, alpha: f32| {
        materials.add(StandardMaterial {
            base_color: c.with_alpha(alpha),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            ..default()
        })
    };
    let core = light(Color::srgb(2.4, 2.6, 3.0), 0.9);
    let glow = light(Color::srgb(0.35, 0.8, 1.6), 0.32);
    let pool = light(Color::srgb(0.5, 1.0, 1.8), 0.4);
    let red = light(Color::srgb(3.0, 0.25, 0.12), 0.85);
    commands.insert_resource(Kit {
        canopy: meshes.add(canopy()),
        cylinder: meshes.add(Cylinder::new(1.0, 1.0)),
        bomb: meshes.add(Capsule3d::new(0.32, 1.3)),
        cloth,
        dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.13, 0.14, 0.13),
            perceptual_roughness: 0.6,
            ..default()
        }),
        core,
        glow,
        pool,
        bulb: meshes.add(Sphere::new(0.45)),
        red,
        goods: meshes.add(Cuboid::new(1.5, 1.1, 1.5)),
        ring: meshes.add(Torus::new(0.985, 1.0)),
    });
}

/// A parachute's canopy of radius 1: twelve gores, each bulging between its cords, the top open.
fn canopy() -> Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    const GORES: usize = 12;
    const STEPS: usize = 5;
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut index: Vec<u32> = Vec::new();
    let around = GORES * 2;
    for ring in 0..=STEPS {
        let a = 0.12 + (1.45 - 0.12) * ring as f32 / STEPS as f32;
        for k in 0..around {
            let bulge = if k % 2 == 0 { 0.93 } else { 1.0 };
            let t = k as f32 / around as f32 * std::f32::consts::TAU;
            let r = a.sin() * bulge;
            pos.push([t.sin() * r, a.cos() * 0.62, t.cos() * r]);
        }
    }
    for ring in 0..STEPS {
        for k in 0..around {
            let n = |r: usize, k: usize| (r * around + k % around) as u32;
            let (a, b, c, d) = (n(ring, k), n(ring, k + 1), n(ring + 1, k), n(ring + 1, k + 1));
            index.extend([a, c, b, b, c, d]);
        }
    }
    let uv = vec![[0.0, 0.0]; pos.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(index))
        .with_computed_smooth_normals()
}

/// Something falling, by where and when it lands: the simulation has no other name for it.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
struct Falling {
    at: SimVec2,
    lands: u32,
    chute: bool,
    /// Crates, not a man, under the parachute.
    goods: bool,
}

/// How long a thing is seen falling.
fn fall(chute: bool) -> f32 {
    if chute { 4.0 } else { 0.9 }
}

/// How high above the ground something `left` seconds from landing is.
fn height(chute: bool, left: f32) -> f32 {
    let part = (left / fall(chute)).clamp(0.0, 1.0);
    // A parachute sinks evenly; a bomb starts level with its plane and gathers speed.
    SUPPORT_HEIGHT * if chute { part } else { 1.0 - (1.0 - part).powi(2) }
}

/// What is in the air now and near enough to landing to be seen.
fn in_the_air(sim: &Sim) -> Vec<Falling> {
    let w = &sim.world;
    let vision = w.vision(sim.local);
    let near = |f: &Falling| {
        let left = f.lands.saturating_sub(w.tick()) as f32 / TICKS_PER_SECOND as f32;
        left > 0.0 && left <= fall(f.chute) && (!sim.fog || vision.is_visible(f.at))
    };
    let drops = w.drops().iter().filter_map(|d| match d.cargo {
        // A tunnel comes from below.
        Cargo::Unit(def) if w.rules.def(def).is_building() => None,
        cargo => {
            let goods = matches!(cargo, Cargo::Supplies(_));
            Some(Falling { at: d.at, lands: d.lands, chute: goods || matches!(cargo, Cargo::Unit(_)), goods })
        }
    });
    // A blast with a flight of its own is drawn as the shell it is (`Event::Fired`).
    let bombs = w.blasts().iter().filter(|b| b.launch.is_none() && b.shooter == g2_sim::world::POWER_SOURCE);
    let bombs = bombs.map(|b| Falling { at: b.at, lands: b.lands, chute: false, goods: false });
    drops.chain(bombs).filter(near).collect()
}

/// Seconds since the last step of the simulation, for what moves between two.
fn since(sim: &Sim, fixed: &Time<Fixed>) -> f32 {
    if sim.speed == 0 { 0.0 } else { fixed.overstep_fraction() / TICKS_PER_SECOND as f32 }
}

fn falling(
    mut commands: Commands,
    sim: Res<Sim>,
    kit: Option<Res<Kit>>,
    fixed: Res<Time<Fixed>>,
    mut drawn: Query<(Entity, &Falling, &mut Transform)>,
) {
    let Some(kit) = kit else { return };
    let mut now = in_the_air(&sim);
    let place = |f: &Falling| {
        let left = f.lands.saturating_sub(sim.world.tick()) as f32 / TICKS_PER_SECOND as f32 - since(&sim, &fixed);
        let sway = if f.chute { (left * 2.1 + f.at.x.to_f32()).sin() * 0.12 } else { 0.0 };
        Transform::from_translation(sim.to_world(f.at) + Vec3::Y * height(f.chute, left))
            .with_rotation(Quat::from_rotation_z(sway))
    };
    for (e, f, mut tf) in &mut drawn {
        match now.iter().position(|n| n == f) {
            Some(k) => {
                now.swap_remove(k);
                *tf = place(f);
            }
            None => commands.entity(e).despawn(),
        }
    }
    for f in now {
        let cloth = &kit.cloth[(f.at.x.floor_int().unsigned_abs() % 3) as usize];
        commands.spawn((MatchEntity, f, place(&f), Visibility::default())).with_children(|c| {
            if !f.chute {
                c.spawn((Mesh3d(kit.bomb.clone()), MeshMaterial3d(kit.dark.clone())));
                return;
            }
            c.spawn((
                Mesh3d(kit.canopy.clone()),
                MeshMaterial3d(cloth.clone()),
                Transform::from_xyz(0.0, 3.6, 0.0).with_scale(Vec3::splat(2.0)),
            ));
            for k in 0..4 {
                let a = (k as f32 + 0.5) * std::f32::consts::FRAC_PI_2;
                let (rim, man) = (Vec3::new(a.sin() * 1.85, 3.7, a.cos() * 1.85), Vec3::Y * 1.5);
                c.spawn((
                    Mesh3d(kit.cylinder.clone()),
                    MeshMaterial3d(kit.dark.clone()),
                    NotShadowCaster,
                    Transform::from_translation((rim + man) / 2.0)
                        .with_rotation(Quat::from_rotation_arc(Vec3::Y, (rim - man).normalize()))
                        .with_scale(Vec3::new(0.025, rim.distance(man), 0.025)),
                ));
            }
            if f.goods {
                let at = Transform::from_xyz(0.0, 0.75, 0.0).with_rotation(Quat::from_rotation_y(0.4));
                c.spawn((Mesh3d(kit.goods.clone()), MeshMaterial3d(kit.cloth[2].clone()), at));
                for wide in [Vec3::new(1.03, 1.03, 0.12), Vec3::new(0.12, 1.03, 1.03)] {
                    let strap = at.with_scale(wide);
                    c.spawn((Mesh3d(kit.goods.clone()), MeshMaterial3d(kit.dark.clone()), strap));
                }
                return;
            }
            // The man, small under it: a body, a head.
            for (y, size) in [(1.05, Vec3::new(0.26, 0.95, 0.2)), (1.7, Vec3::new(0.17, 0.32, 0.17))] {
                c.spawn((
                    Mesh3d(kit.cylinder.clone()),
                    MeshMaterial3d(kit.dark.clone()),
                    Transform::from_xyz(0.0, y, 0.0).with_scale(size),
                ));
            }
        });
    }
}

/// A beam drawn, by whose it is.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
struct Shaft(g2_sim::PlayerId, u8);

fn beams(
    mut commands: Commands,
    sim: Res<Sim>,
    kit: Option<Res<Kit>>,
    fixed: Res<Time<Fixed>>,
    mut drawn: Query<(Entity, &Shaft, &mut Transform)>,
) {
    let Some(kit) = kit else { return };
    let w = &sim.world;
    let t = w.tick() as f32 / TICKS_PER_SECOND as f32 + since(&sim, &fixed);
    // Over the last second before it burns it is a thread of light where it will strike.
    let on: Vec<_> = w.beams().iter().filter(|b| w.tick() + TICKS_PER_SECOND >= b.from).collect();
    let place = |b: &g2_sim::powers::Beam| {
        let burning = w.tick() >= b.from;
        let r = if burning { b.radius.max(Fx::ONE).to_f32() * (1.0 + 0.05 * (t * 31.0).sin()) } else { 0.8 };
        Transform::from_translation(sim.to_world(b.foot)).with_scale(Vec3::new(r, 1.0, r))
    };
    for (e, s, mut tf) in &mut drawn {
        match on.iter().find(|b| Shaft(b.owner, b.slot) == *s) {
            Some(b) => *tf = place(b),
            None => commands.entity(e).despawn(),
        }
    }
    for b in on {
        let s = Shaft(b.owner, b.slot);
        if drawn.iter().any(|(_, d, _)| *d == s) {
            continue;
        }
        commands.spawn((MatchEntity, s, place(b), Visibility::default())).with_children(|c| {
            for (m, r, h) in [(&kit.core, SHAFT * 0.45, SKY), (&kit.glow, SHAFT, SKY), (&kit.pool, 1.0, 0.5)] {
                c.spawn((
                    Mesh3d(kit.cylinder.clone()),
                    MeshMaterial3d(m.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, h / 2.0, 0.0).with_scale(Vec3::new(r, h, r)),
                ));
            }
            c.spawn((
                PointLight {
                    color: Color::srgb(0.55, 0.85, 1.0),
                    intensity: 3.0e7,
                    range: 70.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 6.0, 0.0),
            ));
        });
    }
}

/// The light on a charge, by what it is stuck to.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
struct Bulb(g2_sim::EntityId);

/// Whether a charge's light is lit `t` seconds into the match, `left` seconds before it goes off
/// (`None`: when it is told to): once a second, and ever faster over the last five.
fn lit(t: f32, left: Option<f32>) -> bool {
    let rate = left.map_or(1.0, |l| 1.0 + (5.0 - l.clamp(0.0, 5.0)));
    (t * rate).fract() < 0.45
}

/// A red light blinks over whatever carries a charge the player can see.
fn charges(
    mut commands: Commands,
    sim: Res<Sim>,
    kit: Option<Res<Kit>>,
    fixed: Res<Time<Fixed>>,
    mut drawn: Query<(Entity, &Bulb, &mut Transform, &mut Visibility)>,
) {
    let Some(kit) = kit else { return };
    let w = &sim.world;
    let t = w.tick() as f32 / TICKS_PER_SECOND as f32 + since(&sim, &fixed);
    let seen = |id| w.entity(id).filter(|e| sim.sees(e));
    let on: Vec<_> = w.blasts().iter().filter_map(|b| b.on.and_then(seen).map(|e| (e, b.lands))).collect();
    for (entity, bulb, mut tf, mut vis) in &mut drawn {
        let first = on.iter().filter(|(e, _)| e.id == bulb.0).min_by_key(|c| c.1);
        let Some(&(e, lands)) = first else {
            commands.entity(entity).despawn();
            continue;
        };
        tf.translation = crate::view::overlay_anchor(&sim, e);
        let left = (lands != u32::MAX).then(|| lands.saturating_sub(w.tick()) as f32 / TICKS_PER_SECOND as f32);
        vis.set_if_neq(if lit(t, left) { Visibility::Inherited } else { Visibility::Hidden });
    }
    let mut new: Vec<Bulb> = Vec::new();
    for (e, _) in &on {
        let bulb = Bulb(e.id);
        if new.contains(&bulb) || drawn.iter().any(|(_, b, ..)| *b == bulb) {
            continue;
        }
        new.push(bulb);
        commands.spawn((
            MatchEntity,
            bulb,
            Mesh3d(kit.bulb.clone()),
            MeshMaterial3d(kit.red.clone()),
            NotShadowCaster,
            Transform::from_translation(crate::view::overlay_anchor(&sim, e)),
        ));
    }
}

/// The ring round a spot being looked at from above, by where and until when.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
struct Scan(SimVec2, u32);

/// What the player's side scans is ringed on the ground, a second ring sweeping out across it.
fn scans(
    mut commands: Commands,
    sim: Res<Sim>,
    kit: Option<Res<Kit>>,
    fixed: Res<Time<Fixed>>,
    mut drawn: Query<(Entity, &Scan, &mut Transform, Has<Sweep>)>,
) {
    let Some(kit) = kit else { return };
    let w = &sim.world;
    let t = w.tick() as f32 / TICKS_PER_SECOND as f32 + since(&sim, &fixed);
    let ours = |p: g2_sim::PlayerId| p == sim.local || w.allied(p, sim.local);
    // A bugged building is ringed as well, close by.
    let bugs = w.bugs().iter().filter_map(|b| {
        let e = w.entity(b.on)?;
        let radius = w.rules.def(e.def).radius + Fx::from_int(2);
        Some(g2_sim::outfit::Ping { owner: b.owner, at: e.pos, radius, until: b.until })
    });
    let on: Vec<_> = w.pings().iter().copied().chain(bugs).filter(|p| ours(p.owner)).collect();
    let place = |p: &g2_sim::outfit::Ping, sweep: bool| {
        let part = if sweep { (t * 0.6).fract() } else { 1.0 };
        let r = p.radius.to_f32() * part.max(0.02);
        Transform::from_translation(sim.to_world(p.at) + Vec3::Y * 1.2).with_scale(Vec3::new(r, 12.0, r))
    };
    for (e, s, mut tf, sweep) in &mut drawn {
        match on.iter().find(|p| Scan(p.at, p.until) == *s) {
            Some(p) => *tf = place(p, sweep),
            None => commands.entity(e).despawn(),
        }
    }
    for p in &on {
        let s = Scan(p.at, p.until);
        if drawn.iter().any(|(_, d, ..)| *d == s) {
            continue;
        }
        for sweep in [false, true] {
            let look = (Mesh3d(kit.ring.clone()), MeshMaterial3d(kit.glow.clone()), NotShadowCaster);
            let mut ring = commands.spawn((MatchEntity, s, look, place(p, sweep)));
            if sweep {
                ring.insert(Sweep);
            }
        }
    }
}

/// The ring that runs from the middle to the edge of a scan.
#[derive(Component)]
struct Sweep;

#[cfg(test)]
mod tests {
    use super::*;

    /// A charge blinks slowly while it waits and faster as its time comes.
    #[test]
    fn a_charge_blinks_faster_toward_the_end() {
        let blinks = |left: Option<f32>| {
            let on: Vec<bool> = (0..1000).map(|k| lit(k as f32 / 100.0, left)).collect();
            on.windows(2).filter(|w| !w[0] && w[1]).count()
        };
        assert_eq!(blinks(None), blinks(Some(8.0)));
        assert!(blinks(Some(0.5)) > 3 * blinks(Some(8.0)));
    }

    /// What falls leaves its plane's height and is on the ground when it lands.
    #[test]
    fn it_falls_from_the_plane_to_the_ground() {
        for chute in [false, true] {
            assert_eq!(height(chute, fall(chute)), SUPPORT_HEIGHT);
            assert_eq!(height(chute, 0.0), 0.0);
            let mut last = f32::MAX;
            for k in (0..=20).rev() {
                let h = height(chute, fall(chute) * k as f32 / 20.0);
                assert!(h < last, "falls");
                last = h;
            }
        }
    }

    /// A canopy is a skin over real numbers, wide at the rim.
    #[test]
    fn a_canopy_is_whole() {
        let m = canopy();
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("no positions")
        };
        assert!(p.iter().flatten().all(|v| v.is_finite()));
        assert!(p.iter().any(|v| v[0].hypot(v[2]) > 0.98));
        assert!(m.indices().unwrap().iter().all(|i| i < p.len()));
    }
}
