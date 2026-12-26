//! The building in hand, on the ground where it would stand: its own model over the ground it
//! takes, filled green where it may go up and red (model and all) where it may not, with the
//! ground its neighbours take outlined around it, so what is in the way shows, and an arrow where its
//! units will come out. What is
//! drawn are the boxes and circles the sim keeps apart (`World::check_placement`).

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use g2_sim::{Angle, BuildingRole, Class, Def, DefId};

use crate::camera::RtsCamera;
use crate::input::{Placement, Turning};
use crate::sim::{Sim, radians, to_sim};
use crate::theme::{BAD, GOOD};

/// Where the building is held in a frame rendered without a cursor (`--place`).
#[derive(Resource)]
pub struct HeldAt(pub Vec3);

pub struct GhostPlugin;

impl Plugin for GhostPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (hold, outlines).chain().after(crate::input::InputSet).after(crate::view::ViewSet));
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

/// The building itself, which is turned; the footprint follows the ground and stays as it is.
#[derive(Component)]
struct Model;

/// How far around the footprint the neighbours' are outlined.
const NEAR: f32 = 30.0;
/// The fill lies this far over the ground: over the paving the buildings stand on, which would
/// hide it, and under their walls.
const LIFT: f32 = 1.2;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn hold(
    mut commands: Commands,
    sim: Res<Sim>,
    (placing, turning): (Res<Placement>, Option<Res<Turning>>),
    ui: Option<Res<crate::menu::Ui>>,
    held: Option<Res<HeldAt>>,
    window: Query<&Window, With<PrimaryWindow>>,
    cam: Query<(&Camera, &GlobalTransform), With<RtsCamera>>,
    panels: crate::hud::Panels,
    assets: Option<Res<crate::view::Assets3d>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut ghosts: Query<(Entity, &Ghost, &mut Transform)>,
    mut model: Query<&mut Transform, (With<Model>, Without<Ghost>)>,
    grounds: Query<&Mesh3d, With<Ground>>,
) {
    let cursor = || {
        let window = window.single().ok()?;
        if crate::hud::over_hud(&panels, window.cursor_position()?) {
            return None;
        }
        crate::input::cursor_ground(&sim, window, cam.single().ok()?)
    };
    let pinned = turning.as_ref().and_then(|t| t.pinned).map(|(_, at)| at);
    let at = held.map(|h| h.0).or(pinned).or_else(cursor);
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
    let facing = d.faces(turning.map_or(Angle(0), |t| t.facing));
    let turned = if d.shore { sim.quay(d, spot) } else { Quat::from_rotation_y(radians(facing)) };
    let at = sim.to_world(spot);
    let ok = world.check_placement(def, spot, facing).is_ok();
    let color = if ok { GOOD } else { BAD };

    if let Ok((_, g, mut tf)) = ghosts.single_mut()
        && g.def == def
        && g.ok == ok
    {
        let spun = model.single_mut().is_ok_and(|mut m| m.set_if_neq(Transform::from_rotation(turned)));
        if spun || tf.translation != at {
            tf.translation = at;
            if let Some(mut mesh) = grounds.single().ok().and_then(|m| meshes.get_mut(&m.0)) {
                *mesh = self::ground(&sim, d, at, turned);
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
        .spawn((crate::menu::MatchEntity, Ghost { def, ok }, Transform::from_translation(at), Visibility::default()))
        .with_children(|g| {
            g.spawn((
                Ground,
                Mesh3d(meshes.add(self::ground(&sim, d, at, turned))),
                MeshMaterial3d(fill),
                NotShadowCaster,
            ));
            g.spawn((Model, Transform::from_rotation(turned), Visibility::default())).with_children(|m| {
                for (mesh, material, tf) in parts {
                    let material = refused.clone().map_or(material, MeshMaterial3d);
                    m.spawn((mesh, material, tf, NotShadowCaster));
                }
            });
        });
}

/// Outlines the ground the building would take and what its neighbours have, their ways out with
/// it, in red what is in the way.
fn outlines(mut gizmos: Gizmos, sim: Res<Sim>, turning: Option<Res<Turning>>, ghosts: Query<(&Ghost, &Transform)>) {
    let Ok((ghost, tf)) = ghosts.single() else { return };
    let (world, at) = (&sim.world, tf.translation);
    let d = world.rules.def(ghost.def);
    let facing = d.faces(turning.map_or(Angle(0), |t| t.facing));
    let spot = to_sim(at);
    let color = if ghost.ok { GOOD } else { BAD };
    let mut outline = |at: Vec3, facing: Angle, rim: Vec<Vec2>, color: Color| {
        let turned = Quat::from_rotation_y(radians(facing));
        let on = |p: Vec2| {
            let p = at + turned * Vec3::new(p.x, 0.0, p.y);
            p.with_y(sim.ground_y(p.x, p.z) + LIFT + 0.1)
        };
        let first = rim[0];
        gizmos.linestrip(rim.into_iter().chain([first]).map(on), color);
    };
    let halves = |half: [g2_sim::Fx; 2]| Vec2::new(half[0].to_f32(), half[1].to_f32());
    let far = |d: &Def, body: Option<_>| body.map_or(d.radius.to_f32(), |b| halves(b).length());
    outline(at, facing, rim(d, d.body, 0.0), color);
    if let Some((middle, half)) = world.exit_strip(ghost.def, spot, facing) {
        outline(sim.to_world(middle), facing, square(halves(half)), color);
    }
    let depot = d.role() == Some(BuildingRole::SupplyCenter);
    for e in world.entities() {
        let od = world.rules.def(e.def);
        if od.is_unit() || !sim.sees(e) {
            continue;
        }
        // A supply center keeps further off a pile than anything else does.
        let border =
            if depot && matches!(od.class, Class::SupplyPile) { g2_sim::defs::SUPPLY_BORDER.to_f32() } else { 0.0 };
        let body = e.body.or(od.body);
        let there = sim.to_world(e.pos);
        if there.xz().distance(at.xz()) - far(od, body) - far(d, d.body) - border >= NEAR {
            continue;
        }
        let color = if world.stands_in_way(e, ghost.def, spot, facing) { BAD } else { Color::WHITE.with_alpha(0.35) };
        outline(there, e.hull, rim(od, body, border), color);
        if let Some((middle, half)) = world.exit_strip(e.def, e.pos, e.hull) {
            outline(sim.to_world(middle), e.hull, square(halves(half)), color);
        }
    }
    // Planes leave an airfield by its runway.
    if d.hangar.is_none() && (!d.produces.is_empty() || d.comes_with.is_some()) {
        let way = world.exit_way(spot, facing);
        let way = if d.shore { sim.quay(d, spot) * Vec3::Z } else { Vec3::new(way.x.to_f32(), 0.0, way.y.to_f32()) };
        let edge = d.body.map_or(d.radius.to_f32(), |b| b[1].to_f32());
        let on = |far: f32| {
            let p = at + way * (edge + far);
            p.with_y(sim.ground_y(p.x, p.z) + LIFT)
        };
        gizmos.arrow(on(0.5), on(5.8), color).with_tip_length(2.0);
    }
}

/// How many points go round a building's ground.
const ROUND: usize = 40;

/// The edge of the ground a `d` takes, or one with walls of its own (`body`), about its middle and facing +y, `border` further out.
fn rim(d: &Def, body: Option<[g2_sim::Fx; 2]>, border: f32) -> Vec<Vec2> {
    if let Some([wide, long]) = body {
        return square(Vec2::new(wide.to_f32(), long.to_f32()) + border);
    }
    let r = d.radius.to_f32() + border;
    (0..ROUND).map(|k| Vec2::from_angle(k as f32 / ROUND as f32 * std::f32::consts::TAU) * r).collect()
}

/// Round a box of `half` its width and length, from corner to corner the same way as `rim`'s circle.
fn square(half: Vec2) -> Vec<Vec2> {
    let corners = [Vec2::new(1.0, -1.0), Vec2::ONE, Vec2::new(-1.0, 1.0), Vec2::NEG_ONE];
    let side = ROUND / 4;
    (0..ROUND)
        .map(|k| {
            let (from, to) = (corners[k / side], corners[(k / side + 1) % 4]);
            from.lerp(to, (k % side) as f32 / side as f32) * half
        })
        .collect()
}

/// The ground a `d` at `at` turned by `turned` takes, laid over its rise and fall, relative to `at`.
fn ground(sim: &Sim, d: &Def, at: Vec3, turned: Quat) -> Mesh {
    const RINGS: u32 = 6;
    let edge = rim(d, d.body, 0.0);
    let round = edge.len() as u32;
    let mut points = vec![[0.0, LIFT, 0.0]];
    for ring in 1..=RINGS {
        for p in &edge {
            let p = turned * Vec3::new(p.x, 0.0, p.y) * (ring as f32 / RINGS as f32);
            points.push([p.x, sim.ground_y(at.x + p.x, at.z + p.z) - at.y + LIFT, p.z]);
        }
    }
    let mut faces: Vec<u32> = Vec::new();
    for k in 0..round {
        let next = (k + 1) % round;
        faces.extend([0, 1 + next, 1 + k]);
        for ring in 0..RINGS - 1 {
            let (a, b) = (1 + ring * round, 1 + (ring + 1) * round);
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
            .find(|&p| sim.world.check_placement(def, to_sim(p), g2_sim::Angle(0)).is_ok())
            .unwrap();
        let d = sim.world.rules.def(def);
        let mesh = ground(&sim, d, free, Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let reach = [0, 2].map(|k| points.iter().map(|p| p[k].abs()).fold(0.0, f32::max));
        let [wide, long] = d.body.unwrap().map(|b| b.to_f32());
        assert!((reach[0] - long).abs() < 0.01 && (reach[1] - wide).abs() < 0.01, "a quarter turned: {reach:?}");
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
