//! The building in hand, on the ground where it would stand: its own model over the ground it
//! takes, filled green where it may go up and red (model and all) where it may not, with the
//! ground its neighbours take ringed around it, so what is in the way shows. The sim keeps
//! buildings apart by circles (`World::check_placement`), so circles are what is drawn.

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use g2_sim::{BuildingRole, Class, DefId};

use crate::camera::RtsCamera;
use crate::input::Placement;
use crate::sim::{Sim, to_sim};
use crate::theme::{BAD, GOOD};

/// Where the building is held in a frame rendered without a cursor (`--place`).
#[derive(Resource)]
pub struct HeldAt(pub Vec3);

pub struct GhostPlugin;

impl Plugin for GhostPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (hold, rings).chain().after(crate::input::InputSet).after(crate::view::ViewSet));
    }
}

/// The root of what is drawn: which building, and whether it may stand there.
#[derive(Component)]
struct Ghost {
    def: DefId,
    ok: bool,
}

/// The filled footprint under it.
#[derive(Component)]
struct Ground;

/// How far around the footprint the neighbours' are ringed.
const NEAR: f32 = 30.0;
/// The fill lies this far over the ground: over the paving the buildings stand on, which would
/// hide it, and under their walls.
const LIFT: f32 = 1.2;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn hold(
    mut commands: Commands,
    sim: Res<Sim>,
    placing: Res<Placement>,
    ui: Option<Res<crate::menu::Ui>>,
    held: Option<Res<HeldAt>>,
    window: Query<&Window, With<PrimaryWindow>>,
    cam: Query<(&Camera, &GlobalTransform), With<RtsCamera>>,
    panels: crate::hud::Panels,
    assets: Option<Res<crate::view::Assets3d>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut ghosts: Query<(Entity, &Ghost, &mut Transform)>,
    grounds: Query<&Mesh3d, With<Ground>>,
) {
    let cursor = || {
        let window = window.single().ok()?;
        if crate::hud::over_hud(&panels, window.cursor_position()?) {
            return None;
        }
        crate::input::cursor_ground(&sim, window, cam.single().ok()?)
    };
    let at = held.map(|h| h.0).or_else(cursor);
    let want = placing.0.filter(|_| crate::menu::playing(ui)).zip(at);
    let Some((def, ground)) = want else {
        for (e, ..) in &ghosts {
            commands.entity(e).despawn();
        }
        return;
    };
    let world = &sim.world;
    let d = world.rules.def(def);
    // Where the click would put it: the sim's whole units.
    let spot = to_sim(ground);
    let at = sim.to_world(spot);
    let turned = sim.quay(d, spot);
    let ok = world.check_placement(def, spot).is_ok();
    let r = d.radius.to_f32();
    let color = if ok { GOOD } else { BAD };

    if let Ok((_, g, mut tf)) = ghosts.single_mut()
        && g.def == def
        && g.ok == ok
    {
        if tf.translation != at {
            tf.translation = at;
            tf.rotation = turned;
            if let Some(mut mesh) = grounds.single().ok().and_then(|m| meshes.get_mut(&m.0)) {
                *mesh = disc(&sim, at, r, turned);
            }
        }
        return;
    }
    for (e, ..) in &ghosts {
        commands.entity(e).despawn();
    }
    let fill = materials.add(StandardMaterial {
        base_color: color.with_alpha(0.45),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    let refused =
        (!ok).then(|| materials.add(StandardMaterial { base_color: BAD, perceptual_roughness: 0.9, ..default() }));
    let me = world.player(sim.local).faction;
    let parts =
        assets.map(|a| crate::view::still_model(&a, d, Some(me), sim.teams[sim.local.0 as usize])).unwrap_or_default();
    commands
        .spawn((
            crate::menu::MatchEntity,
            Ghost { def, ok },
            Transform::from_translation(at).with_rotation(turned),
            Visibility::default(),
        ))
        .with_children(|g| {
            g.spawn((Ground, Mesh3d(meshes.add(disc(&sim, at, r, turned))), MeshMaterial3d(fill), NotShadowCaster));
            for (mesh, material, tf) in parts {
                let material = refused.clone().map_or(material, MeshMaterial3d);
                g.spawn((mesh, material, tf, NotShadowCaster));
            }
        });
}

/// Rings the ground the building would take and what its neighbours have, in red where they meet.
fn rings(mut gizmos: Gizmos, sim: Res<Sim>, ghosts: Query<(&Ghost, &Transform)>) {
    let Ok((ghost, tf)) = ghosts.single() else { return };
    let (world, at) = (&sim.world, tf.translation);
    let d = world.rules.def(ghost.def);
    let r = d.radius.to_f32();
    let color = if ghost.ok { GOOD } else { BAD };
    let flat =
        |p: Vec3| Isometry3d::new(p + Vec3::Y * (LIFT + 0.1), Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
    gizmos.circle(flat(at), r, color);
    let depot = d.role() == Some(BuildingRole::SupplyCenter);
    for e in world.entities() {
        let od = world.rules.def(e.def);
        if od.is_unit() || !sim.sees(e) {
            continue;
        }
        // A supply center keeps further off a pile than anything else does.
        let border =
            if depot && matches!(od.class, Class::SupplyPile) { g2_sim::defs::SUPPLY_BORDER.to_f32() } else { 0.0 };
        let (there, own) = (sim.to_world(e.pos), od.radius.to_f32() + border);
        let gap = there.xz().distance(at.xz()) - own - r;
        if gap < NEAR {
            gizmos.circle(flat(there), own, if gap < 0.0 { BAD } else { Color::WHITE.with_alpha(0.35) });
        }
    }
}

/// A disc of radius `r` about `at`, laid over the ground's rise and fall, relative to `at` and to be
/// turned by `turned` there.
fn disc(sim: &Sim, at: Vec3, r: f32, turned: Quat) -> Mesh {
    const RINGS: u32 = 6;
    const ROUND: u32 = 40;
    let mut points = vec![[0.0, LIFT, 0.0]];
    for ring in 1..=RINGS {
        for k in 0..ROUND {
            let (s, c) = (k as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
            let (x, z) = (c * r * ring as f32 / RINGS as f32, s * r * ring as f32 / RINGS as f32);
            let on = at + turned * Vec3::new(x, 0.0, z);
            points.push([x, sim.ground_y(on.x, on.z) - at.y + LIFT, z]);
        }
    }
    let mut faces: Vec<u32> = Vec::new();
    for k in 0..ROUND {
        let next = (k + 1) % ROUND;
        faces.extend([0, 1 + next, 1 + k]);
        for ring in 0..RINGS - 1 {
            let (a, b) = (1 + ring * ROUND, 1 + (ring + 1) * ROUND);
            faces.extend([a + k, a + next, b + k, a + next, b + next, b + k]);
        }
    }
    let up = vec![[0.0, 1.0, 0.0]; points.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
        .with_inserted_indices(Indices::U32(faces))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The preview is the size the sim keeps clear, and turns with what the sim says of the spot:
    /// free ground, then on top of the command center, then nothing in hand.
    #[test]
    fn the_preview_follows_the_sims_verdict() {
        let players = Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Gla], false);
        let sim = Sim::new(g2_rules::crater_ridge(), None, 1, players);
        let def = g2_rules::ids::EU_POWER;
        let home = sim.world.entities().find(|e| e.owner == Some(sim.local)).unwrap().pos;
        let home = sim.to_world(home);
        let free = (0..60)
            .map(|k| home + Vec3::new(k as f32 * 2.0 - 60.0, 0.0, 45.0))
            .find(|&p| sim.world.check_placement(def, to_sim(p)).is_ok())
            .unwrap();
        let r = sim.world.rules.def(def).radius.to_f32();
        let mesh = disc(&sim, free, r, Quat::IDENTITY);
        let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let reach = points.iter().map(|p| p[0].hypot(p[2])).fold(0.0, f32::max);
        assert!((reach - r).abs() < 0.01, "{reach} of {r}");
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(sim)
            .insert_resource(Placement(Some(def)))
            .insert_resource(HeldAt(free))
            .add_systems(Update, hold);
        let verdicts = |app: &mut App| {
            app.update();
            app.world_mut().query::<&Ghost>().iter(app.world()).map(|g| g.ok).collect::<Vec<_>>()
        };
        assert_eq!(verdicts(&mut app), [true]);
        app.insert_resource(HeldAt(home));
        assert_eq!(verdicts(&mut app), [false]);
        app.insert_resource(Placement(None));
        assert_eq!(verdicts(&mut app), [] as [bool; 0]);
    }
}
