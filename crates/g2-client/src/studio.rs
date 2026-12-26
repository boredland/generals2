//! A model sheet: chosen models on bare ground under the battlefield's sun, saved to a PNG
//! (`--screenshot FILE --models "EU Aegis Tank,GLA Scorpion Tank"`), for judging a model without
//! waiting for a match to be built around it. Each model stands there twice, seen from the
//! front and from behind.

use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::{PollType, TextureFormat};
use bevy::render::renderer::RenderDevice;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;

/// What to stand on the sheet and how to look at it.
#[derive(Resource, Clone)]
pub struct Sheet {
    pub models: Vec<String>,
    pub size: (u32, u32),
    /// The camera's height above the horizon in degrees; the game's is 57.
    pub pitch: f32,
    /// How many models' radii apart they stand; smaller fills the picture more.
    pub zoom: f32,
    /// Show the plainer models of a zoomed-out view.
    pub far: bool,
    /// With the snow on them that lies there in winter.
    pub snow: bool,
    /// Show buildings going up, once at each of these shares of the work, instead of the finished
    /// model from two sides.
    pub built: Vec<f32>,
}

pub fn run(sheet: Sheet, path: String) -> AppExit {
    if let Err(e) = std::fs::remove_file(&path)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        eprintln!("can't replace {path}: {e}");
        return AppExit::error();
    }
    if let Some(m) = sheet.models.iter().find(|m| crate::sculpt::model_of(m).is_none()) {
        eprintln!("--models: there is no {m:?}");
        return AppExit::error();
    }
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() })
            .set(crate::look::offscreen())
            .disable::<WinitPlugin>()
            .disable::<bevy::audio::AudioPlugin>(),
    )
    .add_plugins(crate::site::plugin)
    .insert_resource(sheet.clone())
    .add_systems(Startup, (crate::view::setup_scene, crate::look::reflect, stand).chain());
    let frames = crate::thumbs::count(&mut app);
    app.finish();
    app.cleanup();
    let mut apps = std::mem::take(app.sub_apps_mut());
    let mut image = Image::new_target_texture(sheet.size.0, sheet.size.1, TextureFormat::Rgba8UnormSrgb, None);
    image.asset_usage = bevy::asset::RenderAssetUsages::RENDER_WORLD;
    let target: RenderTarget = apps.main.world_mut().resource_mut::<Assets<Image>>().add(image).into();
    let (reach, _) = row(&sheet);
    let aspect = sheet.size.0 as f32 / sheet.size.1 as f32;
    let half = (crate::look::FOV_DEGREES.to_radians() / 2.0).tan();
    let distance = reach / (half * aspect) * 1.02;
    let away = Quat::from_rotation_x(-sheet.pitch.to_radians()) * Vec3::Z * distance;
    let at = Vec3::Y * 1.5;
    apps.main
        .world_mut()
        .spawn((crate::look::camera_bundle(), target.clone(), Transform::from_translation(at + away).looking_at(at, Vec3::Y)))
        // The sheet shows what a phone's browser would, which has no ambient occlusion pass.
        .remove::<(bevy::pbr::ScreenSpaceAmbientOcclusion, bevy::pbr::DistanceFog, bevy::post_process::effect_stack::Vignette)>();
    let frame = |apps: &mut bevy::app::SubApps| {
        apps.update();
        let device = apps.main.world().resource::<RenderDevice>().clone();
        device.wgpu_device().poll(PollType::Wait { submission_index: None, timeout: None }).expect("GPU poll failed");
    };
    frame(&mut apps);
    // Shaders load in the background: on a busy machine two frames can go by with nothing drawn.
    for _ in 0..600 {
        frame(&mut apps);
        if frames.complete() > 1 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    apps.main
        .world_mut()
        .spawn(Screenshot::image(target.as_image().unwrap().clone()))
        .observe(save_to_disk(path.clone()));
    for _ in 0..30 {
        frame(&mut apps);
        if std::path::Path::new(&path).exists() {
            println!("saved {path}");
            return AppExit::Success;
        }
    }
    eprintln!("screenshot was not written to {path}");
    AppExit::error()
}

fn own_box(name: &str) -> Option<[f32; 3]> {
    crate::sculpt::body(crate::sculpt::model_of(name)?)
}

/// Half the width of the row, and where along it each copy of each model stands: front and
/// back, or its stages.
fn row(sheet: &Sheet) -> (f32, Vec<(usize, usize, f32)>) {
    let (mut x, mut out) = (0.0, Vec::new());
    for (k, name) in sheet.models.iter().enumerate() {
        let r = sheet.zoom
            * match (crate::sculpt::def(name), own_box(name)) {
                (_, Some([x, z, _])) => x.hypot(z) * 0.9,
                (Some(d), _) => d.radius.to_f32() * if d.is_building() { 1.45 } else { 1.75 },
                _ => unreachable!("checked by run"),
            };
        for copy in 0..if sheet.built.is_empty() { 2 } else { sheet.built.len() } {
            out.push((k, copy, x + r));
            x += 2.0 * r;
        }
    }
    out.iter_mut().for_each(|(.., at)| *at -= x / 2.0);
    (x / 2.0, out)
}

fn stand(
    mut commands: Commands,
    sheet: Res<Sheet>,
    mut assets: ResMut<crate::view::Assets3d>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut rising: ResMut<Assets<crate::site::RisingMaterial>>,
) {
    // The sheet is small: a coarser shadow map does, and a software renderer has far less to fill.
    commands.insert_resource(bevy::light::DirectionalLightShadowMap { size: 2048 });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(600.0, 600.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.50, 0.42, 0.28),
            perceptual_roughness: 0.95,
            ..default()
        })),
    ));
    let (_, places) = row(&sheet);
    for (k, copy, x) in places {
        let Some(def) = crate::sculpt::def(&sheet.models[k]) else {
            // Nobody's: a house or a landmark.
            let Some((model, own)) = crate::sculpt::model_of(&sheet.models[k]).zip(own_box(&sheet.models[k])) else {
                continue;
            };
            let mut parts = crate::sculpt::parts_in(model, own);
            parts.extend(crate::sculpt::snow_in(model, own).filter(|_| sheet.snow));
            let turned = Quat::from_rotation_y(if copy == 1 { std::f32::consts::PI + 0.45 } else { 0.4 });
            commands
                .spawn((Transform::from_xyz(x, 0.0, 0.0).with_rotation(turned), Visibility::Visible))
                .with_children(|s| {
                    for (mut mesh, material, tf) in crate::view::still_parts(&assets, &parts, None, 0, false) {
                        if sheet.far {
                            mesh = assets.far_mesh(&mesh);
                        }
                        s.spawn((mesh, material, tf));
                    }
                });
            continue;
        };
        let faction = def.faction;
        let team = faction.map_or(0, |f| f as usize);
        let snow = crate::sculpt::snow_for(def.name, def.radius.to_f32()).filter(|_| sheet.snow);
        let mut model = crate::view::still_model(&assets, def, faction, team);
        model.extend(crate::view::still_parts(&assets, snow.as_slice(), faction, team, false));
        let done = sheet.built.get(copy).copied();
        let back = done.is_none() && copy == 1;
        let yaw = if back { std::f32::consts::PI + 0.65 } else { 0.6 };
        let yaw = if def.is_building() { yaw * 0.6 + if back { 1.9 } else { 0.0 } } else { yaw };
        // What flies is brought down to where the camera looks.
        let low =
            crate::models::parts_for(def).iter().map(|p| p.at.y - p.size.y / 2.0).fold(f32::MAX, f32::min).max(0.0);
        if let Some(done) = done {
            let (top, slab) = assets.site(def, faction, &mut meshes);
            let mut wardrobe = crate::site::Wardrobe { worn: Vec::new(), done, top, slab, ground: 0.0 };
            let mut wear = |layer, base: &_| MeshMaterial3d(wardrobe.wear(layer, base, &materials, &mut rising));
            let turned = Transform::from_xyz(x, 0.0, 0.0).with_rotation(Quat::from_rotation_y(yaw));
            commands.spawn((turned, Visibility::Visible)).with_children(|s| {
                for (mesh, material, tf) in model {
                    s.spawn((mesh, wear(crate::sculpt::site::Layer::Walls, &material.0), tf));
                }
                for (layer, part, mesh) in assets.site_pieces(def.name) {
                    let material = wear(*layer, &assets.material(faction, team, part.slot));
                    s.spawn((Mesh3d(mesh.clone()), material, part.transform()));
                }
            });
            continue;
        }
        commands
            .spawn((Transform::from_xyz(x, -low, 0.0).with_rotation(Quat::from_rotation_y(yaw)), Visibility::Visible))
            .with_children(|s| {
                for (mut mesh, material, tf) in model {
                    if sheet.far {
                        mesh = assets.far_mesh(&mesh);
                    }
                    s.spawn((mesh, material, tf));
                }
            });
    }
}
