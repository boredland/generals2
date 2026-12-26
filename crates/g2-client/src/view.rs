//! Mirrors sim entities as procedural models (`models.rs`), or, when a native build finds a
//! decoded copy of the 2013 alpha (`alpha.rs`), as the alpha's own models.
//!
//! Each sim entity gets one root (`SimRef` + `Transform` at its ground position) with the model's
//! parts as children. Foundations are `site.rs`'s.
//! Overlays (collector counts, health bars) are drawn by `hud.rs`; `overlay_anchor` and
//! `depot_label` supply their position and data.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use g2_sim::{BuildingRole, Class, EntityId, Faction};

use crate::models::{self, Part, Prim, Slot};
use crate::sculpt::PieceMeshes;
use crate::sculpt::site::{Layer, Relief};
use crate::sim::{Previous, Sim, to_world};

/// Links a render entity to its sim entity.
#[derive(Component)]
pub struct SimRef(pub EntityId);

/// What the model under a root was made for: the def, in whose colours. Another one is made when a
/// unit is refitted, changes hands, or drops its disguise.
#[derive(Component, Clone, Copy, PartialEq)]
struct Made(g2_sim::DefId, Option<g2_sim::PlayerId>);

/// The finished model under a root; scaled vertically while under construction.
#[derive(Component)]
pub(crate) struct Body;

/// Scaffold shown while the building is a foundation.
#[derive(Component)]
struct Scaffold;

/// A deployable unit's stabiliser legs: they slide out while it sets up (scaled across by the
/// deploy progress) and are hidden while it is packed.
#[derive(Component)]
struct Outriggers;

/// A dark ring under an own stealth unit, shown while it is hidden from the enemy.
#[derive(Component)]
struct StealthHalo;

/// What a kill leaves behind: it sits on the ground for `life` seconds, then sinks out of sight
/// over the last `SINK_SECS` and goes.
#[derive(Component)]
struct Wreck {
    age: f32,
    life: f32,
    depth: f32,
    ground: f32,
}

impl Wreck {
    /// Lowers `tf` as far as the wreck has sunk by its age (not at all before its last
    /// `SINK_SECS`).
    fn sink(&self, tf: &mut Transform) {
        let sunk = ((self.age - (self.life - SINK_SECS)) / SINK_SECS).clamp(0.0, 1.0);
        if sunk > 0.0 {
            tf.translation.y =
                self.ground - self.depth * sunk + (tf.translation.y - self.ground).max(0.0) * (1.0 - sunk);
        }
    }
}

/// What is left of a vehicle, or its turret, on its way through the air: `vel` and `spin` a
/// second. One that `bursts` goes up in a second blast, `size` wide, where it comes down.
#[derive(Component)]
struct Flung {
    vel: Vec3,
    spin: Vec3,
    ground: f32,
    bursts: bool,
    size: f32,
}

/// Leaves the hulk of each vehicle and aircraft shot down in plain sight, burnt black, for its
/// root to go without (`sync_entities`). As in Zero Hour a tank's turret is blown off it, a light
/// vehicle is thrown up into the air and goes up again where it lands, and an aircraft falls. What
/// was run over is pressed flat where it stood.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn leave_hulks(
    mut commands: Commands,
    sim: Res<Sim>,
    assets: Res<Assets3d>,
    mirror: Res<Mirror>,
    hits: Res<crate::sim::Hits>,
    roots: Query<(&Transform, &Children, &InheritedVisibility), With<SimRef>>,
    bodies: Query<(&GlobalTransform, &Children), With<Body>>,
    parts: Query<(&crate::procanim::Moving, &Transform), Without<SimRef>>,
) {
    use crate::models::Motion;
    for shot in &hits.0 {
        let crate::sim::Shot::Hit { killed: true, target: Some(what), on: Some(id), at: spot, crushed, .. } = *shot
        else {
            continue;
        };
        let def = sim.world.rules.def(what);
        let vehicle = def.is_unit() && def.armour != g2_sim::Armour::Infantry;
        if !vehicle || sim.world.entity(id).is_some() || assets.alpha.contains_key(def.name) {
            continue;
        }
        let Some((root, children, seen)) = mirror.0.get(&id).and_then(|&r| roots.get(r).ok()) else { continue };
        let Some(body) = children.iter().find(|&c| bodies.contains(c)).filter(|_| seen.get()) else { continue };
        let (at, inside) = bodies.get(body).unwrap();
        let mut at = at.compute_transform();
        if crushed {
            at.scale.y *= FLAT;
        }
        let ground = sim.ground_y(at.translation.x, at.translation.z);
        let r = def.radius.to_f32();
        let salt = (id.index as f32 * 0.618_034).fract() * std::f32::consts::TAU;
        let side = Vec3::new(salt.cos(), 0.0, salt.sin());
        let fling = |vel: Vec3, spin: Vec3, bursts: bool| Flung { vel, spin, ground, bursts, size: r };
        let wreck = Wreck { age: 0.0, life: UNIT_WRECK_SECS, depth: r + 1.0, ground };
        for part in inside.iter() {
            commands.entity(part).remove::<crate::procanim::Moving>();
        }
        commands.entity(body).remove::<(ChildOf, Body)>().insert((crate::menu::MatchEntity, at, wreck));
        // One that burns first keeps its paint, and its turret, until it goes up.
        if let Some(secs) = crate::fx::burns(def, id).filter(|_| !crushed) {
            commands.entity(body).insert(Burning(secs, spot));
            continue;
        }
        for part in inside.iter() {
            commands.entity(part).insert(MeshMaterial3d(assets.rubble.clone()));
        }
        if crushed {
            continue;
        }
        let gait = crate::fx::Gait::of(def);
        if gait == crate::fx::Gait::Airborne {
            let ahead = root.rotation * Vec3::Z * 9.0;
            commands.entity(body).insert(fling(ahead, Vec3::new(0.7, 2.6, 0.0), true));
        } else if gait == crate::fx::Gait::Wheeled {
            commands.entity(body).insert(fling(side * 2.5 + Vec3::Y * 13.0, side.cross(Vec3::Y) * -4.2, true));
        } else {
            let hub = |p: Entity| match parts.get(p).ok()?.0.motion {
                Motion::Turret(hub) | Motion::Barrel { pivot: hub, .. } => Some(hub),
                Motion::Rotary { mount: Some((hub, _)), .. } => Some(hub),
                _ => None,
            };
            let top: Vec<Entity> = inside.iter().filter(|&p| hub(p).is_some()).collect();
            if let Some(hub) = top.first().and_then(|&p| hub(p)) {
                // It turns over once about its own middle in the air, and lies where it drops: it is
                // hollow below, so it lands the right way up.
                let hub = hub + Vec3::Y * LYING;
                for &part in &top {
                    let mut tf = *parts.get(part).unwrap().1;
                    tf.translation -= hub;
                    commands.entity(part).insert(tf);
                }
                let at = Transform { translation: at.transform_point(hub), ..at };
                let wreck = Wreck { age: 0.0, life: UNIT_WRECK_SECS, depth: 3.0, ground };
                let (up, drop) = (15.0, (at.translation.y - ground - LYING).max(0.0));
                let turn = std::f32::consts::TAU * FALL / (up + (up * up + 2.0 * FALL * drop).sqrt());
                let hop = Flung {
                    ground: ground + LYING,
                    ..fling(side * 6.5 + Vec3::Y * up, side.cross(Vec3::Y) * -turn, false)
                };
                let turret = (crate::menu::MatchEntity, at, Visibility::default(), wreck, hop);
                commands.spawn(turret).add_children(&top);
            }
        }
    }
}

/// A vehicle on fire, for so many seconds yet, and where: then it goes up and is burnt black.
#[derive(Component)]
struct Burning(f32, g2_sim::Vec2);

fn burn(
    mut commands: Commands,
    sim: Res<Sim>,
    time: Res<Time>,
    assets: Res<Assets3d>,
    mut heard: Option<ResMut<crate::sim::Heard>>,
    mut q: Query<(Entity, &mut Burning, &Children)>,
) {
    for (id, mut b, parts) in &mut q {
        // As the fire on it does (`fx::live`).
        b.0 -= if sim.speed == 0 { 0.0 } else { time.delta_secs() };
        if b.0 > 0.0 {
            continue;
        }
        commands.entity(id).remove::<Burning>();
        for part in parts.iter() {
            commands.entity(part).insert(MeshMaterial3d(assets.rubble.clone()));
        }
        if let Some(heard) = &mut heard {
            heard.0.push((crate::audio::Cue::Kill { building: false }, Some(b.1)));
        }
    }
}

/// How much of its height a vehicle keeps that was run over.
const FLAT: f32 = 0.35;
/// How high the middle of a turret that lies on the ground is.
const LYING: f32 = 0.7;
/// How fast what is flung falls, metres a second each second.
const FALL: f32 = 32.0;

/// Moves what was `Flung` until it comes down.
fn fling(
    mut commands: Commands,
    sim: Res<Sim>,
    time: Res<Time>,
    living: Option<ResMut<crate::fx::Living>>,
    mut q: Query<(Entity, &mut Flung, &mut Transform)>,
) {
    let Some(mut living) = living else { return };
    let dt = time.delta_secs() * sim.speed as f32;
    for (id, mut f, mut tf) in &mut q {
        f.vel.y -= FALL * dt;
        tf.translation += f.vel * dt;
        tf.rotation = Quat::from_scaled_axis(f.spin * dt) * tf.rotation;
        if f.vel.y < 0.0 && tf.translation.y <= f.ground {
            tf.translation.y = f.ground;
            commands.entity(id).remove::<Flung>();
            // It comes to rest nearly flat.
            let flat = Vec3::new(0.1, 1.0, 0.06).normalize();
            tf.rotation = Quat::from_rotation_arc(tf.rotation * Vec3::Y, flat) * tf.rotation;
            if f.bursts {
                living.later.push((0.0, tf.translation + Vec3::Y, f.size * 0.7));
                commands.entity(id).despawn();
            }
        }
    }
}

const SINK_SECS: f32 = 6.0;
/// Unit and building wrecks stay this long.
const UNIT_WRECK_SECS: f32 = 25.0;
const BUILDING_WRECK_SECS: f32 = 70.0;

/// Present in screenshot mode: effects keep their spawn state so the captured frame shows them.
#[derive(Resource)]
pub struct FreezeEffects;

#[derive(Resource, Default)]
pub struct Mirror(pub BTreeMap<EntityId, Entity>);

/// The meshes of the box-built parts there still are, by `surface::key`: the legs of units that
/// deploy. UVs in metres for the part's size, so the surface maps keep their scale.
fn part_meshes(meshes: &mut Assets<Mesh>) -> PartMeshes {
    let mut out = PartMeshes::default();
    for def in g2_rules::rules().defs.iter().filter(|d| d.deploy.is_some()) {
        for p in models::outriggers(def) {
            let key = crate::surface::key(&p);
            out.parts.entry(key).or_insert_with(|| meshes.add(crate::surface::part_mesh(key)));
        }
    }
    out
}

#[derive(Default)]
struct PartMeshes {
    parts: BTreeMap<(u8, [i32; 3]), Handle<Mesh>>,
    treads: BTreeMap<(u8, [i32; 3]), [Handle<Mesh>; crate::surface::TREAD_PHASES]>,
}

/// The sculpted models' meshes. They take a while to make and much memory, so a model's are made
/// when a match first needs it, and kept for the matches after.
#[derive(Default)]
struct SculptMeshes {
    /// And whether with the snow on it.
    made: BTreeMap<u8, bool>,
    /// The far version of each mesh, by the near one's id.
    far: BTreeMap<AssetId<Mesh>, Handle<Mesh>>,
    pieces: PartMeshes,
    /// How high each model stands where, for its building site.
    reliefs: BTreeMap<u8, Relief>,
}

/// What stands on a def's building site (`site.rs`), and the building's outline.
struct SiteMeshes {
    relief: Relief,
    pieces: Vec<(Layer, Part, Handle<Mesh>)>,
}

impl SculptMeshes {
    /// Makes the meshes of the def called `name`, if it is sculpted and they aren't there yet.
    fn stock(&mut self, name: &str, snow: bool, meshes: &mut Assets<Mesh>) {
        if let Some(model) = crate::sculpt::model_of(name) {
            self.stock_model(model, snow, meshes);
        }
    }

    fn stock_model(&mut self, model: u8, snow: bool, meshes: &mut Assets<Mesh>) {
        let snow = snow && crate::sculpt::holds_snow(model);
        if self.made.get(&model).is_some_and(|&with| with >= snow) {
            return;
        }
        self.made.insert(model, snow);
        let (pieces, relief) = crate::sculpt::meshes(model, snow);
        self.reliefs.insert(model, relief);
        for (part, piece) in pieces {
            let mut add = |pair: [Mesh; 2]| {
                let [near, far] = pair.map(|m| meshes.add(m));
                self.far.insert(near.id(), far);
                near
            };
            let key = crate::surface::key(&part);
            match piece {
                PieceMeshes::Still(pair) => drop(self.pieces.parts.insert(key, add(*pair))),
                PieceMeshes::Belt(run) => {
                    let mut run = run.into_iter().map(&mut add);
                    let run = std::array::from_fn(|_| run.next().expect("a mesh for every phase"));
                    self.pieces.treads.insert(key, run);
                }
            }
        }
    }
}

#[derive(Resource)]
pub(crate) struct Assets3d {
    cube: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    /// `part_meshes`; none with an imported alpha: a part it has no model for (scaffolds,
    /// mostly) is drawn on the plain primitives above.
    parts: PartMeshes,
    sculpts: SculptMeshes,
    /// The factions whose sculpted models are all made (`stock_match`), without snow or with it.
    stocked: Vec<(Option<Faction>, bool)>,
    /// Every slot but `Team` per faction (`None` for neutral resources); `SlotKey::vehicle`
    /// keys hold the vehicles' variants of the metal slots.
    materials: BTreeMap<(Option<Faction>, SlotKey), Handle<StandardMaterial>>,
    /// `Slot::Team` per `models::TEAM_PALETTE` entry.
    team: Vec<Handle<StandardMaterial>>,
    /// Rubble left where something died (its scorch mark is `fx::Palette::scorch`).
    rubble: Handle<StandardMaterial>,
    /// A toxin cloud's low green haze.
    toxin: Handle<StandardMaterial>,
    /// Imported alpha models by def name: scene and the offset that puts its footprint's
    /// centre on the entity.
    alpha: BTreeMap<&'static str, (Handle<WorldAsset>, Vec3)>,
    /// Building sites by def name, each made when the first of its kind goes up.
    sites: BTreeMap<&'static str, SiteMeshes>,
    /// A flat unit-radius ring, the team marker under alpha models.
    ring: Handle<Mesh>,
}

impl Assets3d {
    /// The plainer mesh that stands for `near` in a view from far off, or `near` itself.
    pub(crate) fn far_mesh(&self, near: &Mesh3d) -> Mesh3d {
        Mesh3d(self.sculpts.far.get(&near.id()).unwrap_or(&near.0).clone())
    }

    /// Whether the models are our own and not an imported alpha's.
    pub(crate) fn sculpted_look(&self) -> bool {
        !self.parts.parts.is_empty()
    }

    /// Makes what stands on `def`'s building site if it isn't there yet; how high its roof is, and its
    /// slab.
    pub(crate) fn site(
        &mut self,
        def: &g2_sim::Def,
        faction: Option<Faction>,
        meshes: &mut Assets<Mesh>,
    ) -> (f32, f32) {
        if !self.sites.contains_key(def.name) {
            let r = def.radius.to_f32();
            let relief = crate::sculpt::model_of(def.name)
                .and_then(|m| Some(self.sculpts.reliefs.get(&m)?.scaled(r / crate::sculpt::radius(m))))
                .unwrap_or_else(|| Relief::new(r * 0.95));
            let pieces = crate::sculpt::site::site(def.faction.or(faction), &relief);
            let pieces = pieces.into_iter().map(|p| (p.layer, p.part, meshes.add(p.mesh))).collect();
            self.sites.insert(def.name, SiteMeshes { relief, pieces });
        }
        let relief = &self.sites[def.name].relief;
        (relief.top(), relief.slab)
    }

    pub(crate) fn site_pieces(&self, name: &str) -> &[(Layer, Part, Handle<Mesh>)] {
        self.sites.get(name).map_or(&[], |s| &s.pieces)
    }

    pub(crate) fn relief(&self, def: &g2_sim::Def) -> Option<&Relief> {
        self.sites.get(def.name).map(|s| &s.relief)
    }

    /// What `slot` is made of on a building of `faction` in palette entry `team`.
    pub(crate) fn material(&self, faction: Option<Faction>, team: usize, slot: Slot) -> Handle<StandardMaterial> {
        match slot {
            Slot::Team => self.team[team].clone(),
            _ => self.materials[&(faction, SlotKey::from(slot))].clone(),
        }
    }

    /// Makes the meshes that `def`'s model needs and that aren't there yet.
    fn stock(&mut self, def: &g2_sim::Def, snow: bool, meshes: &mut Assets<Mesh>) {
        if !self.alpha.contains_key(def.name) {
            self.sculpts.stock(def.name, snow, meshes);
            if def.name == "AOC FPV Drone" {
                self.sculpts.stock(crate::sculpt::WIRED_FPV, false, meshes);
            }
        }
    }

    /// Those of every def of the factions in `sim`: its players' and any whose units are there.
    fn stock_match(&mut self, sim: &Sim, meshes: &mut Assets<Mesh>) {
        let world = &sim.world;
        let there = world.entities().filter_map(|e| world.rules.def(e.def).faction);
        let sides = world.players().iter().map(|p| p.faction).chain(there).map(Some);
        let snow = sim.snowy();
        // And what is nobody's: supplies, oil, the map's own houses.
        for f in sides.chain([None]) {
            if !self.stocked.contains(&(f, snow)) {
                self.stocked.push((f, snow));
                world.rules.defs.iter().filter(|d| d.faction == f).for_each(|d| self.stock(d, snow, meshes));
                if f.is_none() && self.alpha.is_empty() {
                    sim.town.models().into_iter().for_each(|m| self.sculpts.stock_model(m, snow, meshes));
                }
            }
        }
    }

    /// The table `key` is in: sculpted pieces have their own.
    fn table(&self, p: &Part) -> &PartMeshes {
        if matches!(p.prim, Prim::Sculpt { .. }) { &self.sculpts.pieces } else { &self.parts }
    }

    fn mesh(&self, p: &Part) -> Handle<Mesh> {
        let (key, table) = (crate::surface::key(p), self.table(p));
        match (table.parts.get(&key), table.treads.get(&key)) {
            (Some(mesh), _) if p.motion != models::Motion::Tread => mesh.clone(),
            (_, Some(run)) if p.motion == models::Motion::Tread => run[0].clone(),
            // A sculpted piece is always in stock; were one not, a box is better than a crash.
            _ => self.cube.clone(),
        }
    }
}

/// `Slot` with crate colours folded to an index, so it can key a map.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct SlotKey(u8);

impl From<Slot> for SlotKey {
    fn from(s: Slot) -> SlotKey {
        SlotKey(s.index())
    }
}

impl SlotKey {
    /// The key of `s` on a vehicle: hull, panel, dark metal and paint have their own materials there
    /// (`surface::Style::Armour`, `Paint`), the rest are shared with buildings.
    fn vehicle(s: Slot) -> SlotKey {
        match s {
            Slot::Hull | Slot::Panel | Slot::Dark | Slot::Paint => SlotKey(32 + SlotKey::from(s).0),
            _ => SlotKey::from(s),
        }
    }
}
/// The view's frame systems, so others (`rig.rs`) can run after the mirror is in sync.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ViewSet;

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(crate::site::plugin);
        app.init_resource::<Mirror>().init_resource::<FarView>().add_systems(
            Update,
            (
                (setup_scene, spawn_landmarks, crate::trains::spawn).chain().run_if(crate::menu::scene_start),
                crate::look::reflect,
                // Before the mirror despawns a dead squad's root, so its soldiers can stay.
                (crate::procanim::leave_bodies, leave_hulks).chain(),
                stock,
                (sync_entities, leave_planks).chain(),
                crate::site::build,
                (interpolate, crate::trains::drive),
                choose_detail,
                crate::procanim::drive,
                crate::procanim::pose_parts,
                (crate::procanim::rock_hulls, burn, fling, crate::procanim::lay_bodies).chain(),
                crate::fx::setup.run_if(crate::menu::scene_start),
                crate::birds::setup.run_if(crate::menu::scene_start),
                // Before the shots are drained, so the bangs scatter the birds.
                crate::birds::fly,
                spawn_effects,
                crate::fx::age,
                crate::fx::face_camera,
                age_wrecks,
                sync_clouds,
                sync_mines,
            )
                .chain()
                .in_set(ViewSet)
                .after(crate::menu::MenuSet),
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut surfaces: Local<BTreeMap<crate::surface::Style, SurfaceMaps>>,
    cache: Option<Res<crate::alpha::Cache>>,
    server: Res<AssetServer>,
    before: Option<ResMut<Assets3d>>,
    (sim, sheet): (Option<Res<Sim>>, Option<Res<crate::studio::Sheet>>),
    sky: Option<Res<crate::sky::Sky>>,
) {
    let mut table = BTreeMap::new();
    let all_slots = [
        Slot::Hull,
        Slot::Panel,
        Slot::Dark,
        Slot::Tread,
        Slot::Team,
        Slot::Hazard,
        Slot::Concrete,
        Slot::Glow,
        Slot::Oil,
        Slot::Wood,
        Slot::Deck,
        Slot::Paint,
        Slot::Metal,
        Slot::Matte,
        Slot::Glass,
    ]
    .into_iter()
    .chain((0..5).map(Slot::Crate));
    let factions = [None].into_iter().chain(Faction::ALL.map(Some));
    // The procedural look's parts get the surface maps of `surface.rs`; with an imported alpha
    // the few parts still drawn (scaffolds, defs it has no model for) keep plain colours, so
    // that look is exactly what it was.
    let textured = cache.is_none();
    let mut material = |base_color: Color, faction: Option<Faction>, slot: Slot, vehicle: bool| {
        let (roughness, metallic, emissive) = match slot {
            Slot::Glow => (0.3, 0.0, base_color.to_linear() * 1.5),
            Slot::Oil => (0.08, 0.0, LinearRgba::BLACK),
            Slot::Hull | Slot::Panel | Slot::Deck | Slot::Dark | Slot::Tread => (0.55, 0.35, LinearRgba::BLACK),
            Slot::Paint => (0.52, 0.1, LinearRgba::BLACK),
            Slot::Metal => (0.38, 0.8, LinearRgba::BLACK),
            Slot::Matte => (0.95, 0.0, LinearRgba::BLACK),
            Slot::Glass => (0.06, 0.0, LinearRgba::BLACK),
            _ => (0.8, 0.0, LinearRgba::BLACK),
        };
        // Three times as much of a mirror as real glass: a window is a few pixels wide.
        let reflectance = if slot == Slot::Glass { 0.87 } else { 0.5 };
        let plain = StandardMaterial {
            base_color,
            perceptual_roughness: roughness,
            metallic,
            reflectance,
            emissive,
            ..default()
        };
        match crate::surface::style(faction, slot, vehicle).filter(|_| textured) {
            Some(style) => {
                let maps = surfaces.entry(style).or_insert_with(|| {
                    let m = crate::surface::maps(style, roughness, metallic);
                    SurfaceMaps {
                        albedo: images.add(m.albedo),
                        normal: images.add(m.normal),
                        surface: images.add(m.surface),
                        mean: m.mean,
                    }
                });
                with_maps(plain, maps)
            }
            None => plain,
        }
    };
    for slot in all_slots.filter(|&s| s != Slot::Team) {
        for f in factions.clone() {
            let color = models::color(f, slot);
            table.insert((f, SlotKey::from(slot)), materials.add(material(color, f, slot, false)));
            if SlotKey::vehicle(slot) != SlotKey::from(slot) {
                table.insert((f, SlotKey::vehicle(slot)), materials.add(material(color, f, slot, true)));
            }
        }
    }
    let team = models::TEAM_PALETTE.iter().map(|&c| materials.add(material(c, None, Slot::Team, false))).collect();
    let mut assets = Assets3d {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        cylinder: meshes.add(Cylinder::new(0.5, 1.0)),
        parts: if textured { part_meshes(&mut meshes) } else { PartMeshes::default() },
        sculpts: before.map(|mut b| std::mem::take(&mut b.sculpts)).unwrap_or_default(),
        stocked: Vec::new(),
        sites: BTreeMap::new(),
        materials: table,
        team,
        rubble: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.14, 0.12),
            perceptual_roughness: 0.95,
            ..default()
        }),
        toxin: materials.add(StandardMaterial {
            base_color: Color::srgba(0.4, 0.75, 0.15, 0.22),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        alpha: cache.map_or_else(BTreeMap::new, |c| alpha_models(&c, &server)),
        ring: meshes.add(Torus::new(0.94, 1.0)),
    };
    if let Some(sim) = sim {
        assets.stock_match(&sim, &mut meshes);
    }
    for sheet in sheet.iter() {
        sheet.models.iter().for_each(|name| assets.sculpts.stock(name, sheet.snow, &mut meshes));
    }
    commands.insert_resource(assets);
    if textured {
        let sky = sky.map_or_else(|| crate::sky::Sky::new(&mut images), |s| s.clone());
        commands.insert_resource(sky);
    } else {
        commands.remove_resource::<crate::sky::Sky>();
    }
    crate::look::spawn_lights(&mut commands, textured);
}

/// One surface style's maps (`surface::Maps`) once they are assets.
pub(crate) struct SurfaceMaps {
    albedo: Handle<Image>,
    normal: Handle<Image>,
    surface: Handle<Image>,
    mean: Vec3,
}

/// `m` drawn with `maps`: its colour divided by the albedo map's mean, so the palette in
/// `models::color` (calibrated against the footage) keeps its average, and its roughness and
/// metallic moved into the surface map, which holds them per texel.
fn with_maps(m: StandardMaterial, maps: &SurfaceMaps) -> StandardMaterial {
    let c = m.base_color.to_linear();
    StandardMaterial {
        base_color: LinearRgba::rgb(c.red / maps.mean.x, c.green / maps.mean.y, c.blue / maps.mean.z).into(),
        base_color_texture: Some(maps.albedo.clone()),
        normal_map_texture: Some(maps.normal.clone()),
        metallic_roughness_texture: Some(maps.surface.clone()),
        perceptual_roughness: 1.0,
        metallic: 1.0,
        ..m
    }
}

/// A sculpted part's two meshes.
#[derive(Component)]
struct Detail {
    near: Handle<Mesh>,
    far: Handle<Mesh>,
}

/// Whether the view is zoomed out far enough for the plainer models.
#[derive(Resource, Default)]
pub(crate) struct FarView(pub bool);

/// How far out the camera swaps to them, and how far in it swaps back: apart, so that a view
/// resting on the line doesn't flicker. A tank is some 50 pixels long there at 720p.
const FAR_OUT: f32 = 135.0;
const NEAR_IN: f32 = 125.0;

fn choose_detail(
    cam: Query<&crate::camera::RtsCamera>,
    mut far: ResMut<FarView>,
    mut parts: Query<(Ref<Detail>, &mut Mesh3d)>,
) {
    let Ok(cam) = cam.single() else { return };
    let want = cam.distance > if far.0 { NEAR_IN } else { FAR_OUT };
    let turned = want != far.0;
    if turned {
        far.0 = want;
    }
    for (d, mut mesh) in &mut parts {
        if turned || (want && d.is_added()) {
            mesh.0 = if want { d.far.clone() } else { d.near.clone() };
        }
    }
}

/// One part of a model in `faction`'s materials, team-coloured in palette entry `team`; a
/// `vehicle`'s metal in its own finer finish.
fn part_bundle(
    assets: &Assets3d,
    faction: Option<Faction>,
    team: usize,
    vehicle: bool,
    p: &Part,
) -> (Mesh3d, MeshMaterial3d<StandardMaterial>, Transform) {
    let faction = match p.prim {
        // The same white on everybody's.
        _ if crate::sculpt::is_snow(p) => None,
        Prim::Sculpt { model, .. } => crate::sculpt::faction(model),
        _ => faction,
    };
    let key = if vehicle { SlotKey::vehicle(p.slot) } else { SlotKey::from(p.slot) };
    let material = match p.slot {
        Slot::Team => assets.team[team].clone(),
        _ => assets.materials[&(faction, key)].clone(),
    };
    (Mesh3d(assets.mesh(p)), MeshMaterial3d(material), p.transform())
}

/// Spawns `parts` (`part_bundle`). Parts that move (`procanim.rs`) follow the pose of `owner`,
/// the sim entity's root; without one they stand still.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_parts(
    parent: &mut ChildSpawnerCommands,
    assets: &Assets3d,
    owner: Option<Entity>,
    faction: Option<Faction>,
    team: usize,
    vehicle: bool,
    parts: &[Part],
) {
    for p in parts {
        let bundle = part_bundle(assets, faction, team, vehicle, p);
        let rest = bundle.2;
        let far = assets.sculpts.far.get(&bundle.0.id()).cloned();
        let near = bundle.0.0.clone();
        let mut e = parent.spawn(bundle);
        if let Some(far) = far.filter(|_| p.motion != models::Motion::Tread) {
            e.insert(Detail { near, far });
        }
        if let Some(owner) = owner.filter(|_| p.motion != models::Motion::Still) {
            e.insert(crate::procanim::Moving { owner, rest, motion: p.motion });
        }
        if let (models::Motion::Tread, Some(run)) = (p.motion, assets.table(p).treads.get(&crate::surface::key(p))) {
            let far = std::array::from_fn(|k| assets.far_mesh(&Mesh3d(run[k].clone())).0);
            e.insert(crate::procanim::Tread { near: run.clone(), far });
        }
    }
}

/// `def`'s finished model at rest, as the battlefield draws it for `faction` and palette entry
/// `team`: the HUD's thumbnails (`thumbs.rs`) stand it in a studio of their own.
pub(crate) fn still_model(
    assets: &Assets3d,
    def: &g2_sim::Def,
    faction: Option<Faction>,
    team: usize,
) -> Vec<(Mesh3d, MeshMaterial3d<StandardMaterial>, Transform)> {
    let vehicle = def.is_unit() && def.armour != g2_sim::Armour::Infantry;
    still_parts(assets, &models::parts_for(def), faction, team, vehicle)
}

pub(crate) fn still_parts(
    assets: &Assets3d,
    parts: &[Part],
    faction: Option<Faction>,
    team: usize,
    vehicle: bool,
) -> Vec<(Mesh3d, MeshMaterial3d<StandardMaterial>, Transform)> {
    let seen = parts.iter().filter(|p| !p.motion.out_of_sight());
    seen.map(|p| part_bundle(assets, faction, team, vehicle, p)).collect()
}

/// Which way a plane stands on its airfield: to the runway, which turns with the building.
fn stand_faces(sim: &Sim, flight: g2_sim::entity::Flight) -> Quat {
    let field = flight.field.and_then(|f| sim.world.entity(f));
    Quat::from_rotation_y(field.map_or(0.0, crate::sim::facing))
}

/// How `e` is drawn if it is a house of an imported map.
pub fn house<'a>(sim: &'a Sim, e: &g2_sim::Entity) -> Option<&'a crate::town::Stand> {
    let civilian = sim.world.rules.def(e.def).role() == Some(BuildingRole::Civilian);
    sim.town.house(e.pos).filter(|_| civilian)
}

/// Stands a map's cranes, tanks and wagons on it, once.
fn spawn_landmarks(mut commands: Commands, assets: Res<Assets3d>, sim: Res<Sim>) {
    if !assets.sculpted_look() {
        return;
    }
    for l in &sim.town.landmarks {
        // On a slope it stands as deep as its lowest corner.
        let (half, turn) = (l.half() * 0.8, l.turn());
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (0.0, 0.0)];
        let ground = corners
            .map(|(x, z)| turn * Vec3::new(x * half.x, 0.0, z * half.y))
            .map(|p| sim.ground_y(l.at.x + p.x, l.at.y + p.z))
            .into_iter()
            .fold(f32::MAX, f32::min);
        commands
            .spawn((
                crate::menu::MatchEntity,
                crate::terrain::Scenery { at: l.at, radius: half.min_element() },
                Transform::from_xyz(l.at.x, ground + l.lift, l.at.y).with_rotation(turn),
                Visibility::Hidden,
            ))
            .with_children(|c| spawn_parts(c, &assets, None, None, 0, false, &l.parts()));
    }
}

fn spawn_entity(commands: &mut Commands, assets: &Assets3d, sim: &Sim, e: &g2_sim::Entity) -> Entity {
    let (what, owner) = sim.looks(e);
    let def = sim.world.rules.def(what);
    let faction = owner.map(|o| sim.world.player(o).faction);
    let team = owner.map_or(0, |o| sim.teams[o.0 as usize]);
    let vehicle = def.is_unit() && def.armour != g2_sim::Armour::Infantry;
    let alpha = assets.alpha.get(def.name);
    let stand = house(sim, e).filter(|_| alpha.is_none());
    // A drone on a fibre has a look of its own.
    let wired = e.sent.as_ref().is_some_and(|s| s.wired) && def.name == "AOC FPV Drone";
    let wired = wired.then(|| crate::sculpt::model_of(crate::sculpt::WIRED_FPV)).flatten();
    let parts = match (stand, wired) {
        _ if alpha.is_some() => Vec::new(),
        (Some(stand), _) => stand.parts(),
        (None, Some(k)) => crate::sculpt::parts_for(k, def.radius.to_f32()),
        (None, None) => {
            let snow = sim.snowy().then(|| crate::sculpt::snow_for(def.name, def.radius.to_f32()));
            models::parts_for(def).into_iter().chain(snow.flatten()).collect()
        }
    };
    let mut root = commands.spawn((
        crate::menu::MatchEntity,
        SimRef(e.id),
        Made(what, owner),
        crate::procanim::Drive::new(e.id),
        Transform::from_translation(sim.to_world(e.pos) + Vec3::Y * flight_height(sim, e)).with_rotation(
            // A plane comes into view on its course.
            match e.flight {
                Some(f) if f.aloft() => Quat::from_rotation_y(e.vel.x.to_f32().atan2(e.vel.y.to_f32())),
                Some(f) => stand_faces(sim, f),
                None if stand.is_some() => stand.map_or(Quat::IDENTITY, |s| s.turn()),
                None if !def.is_unit() => Quat::from_rotation_y(crate::sim::facing(e)),
                None => Quat::IDENTITY,
            },
        ),
        Visibility::default(),
    ));
    let owner = root.id();
    root.with_children(|c| {
        c.spawn((Body, Transform::default(), Visibility::default())).with_children(|b| match alpha {
            Some((scene, offset)) => {
                // The alpha's models carry no team colour: a thin ring on the ground in the
                // team's colour keeps the sides apart, as the alpha's selection rings did.
                // Civilian buildings change hands, so they have none; a garrison's pips show
                // who holds one.
                let r = def.radius.to_f32();
                if def.role() != Some(g2_sim::BuildingRole::Civilian) {
                    b.spawn((
                        Mesh3d(assets.ring.clone()),
                        MeshMaterial3d(assets.team[team].clone()),
                        Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::new(r, 1.0, r)),
                    ));
                }
                b.spawn((WorldAssetRoot(scene.clone()), Transform::from_translation(*offset)));
            }
            None => spawn_parts(b, assets, Some(owner), faction, team, vehicle, &parts),
        });
        // Our own models get a whole building site (`site.rs`); the alpha's keep a still scaffold.
        if def.is_building() && !assets.sculpted_look() {
            let w = def.radius.to_f32() * 1.75;
            let scaffold: Vec<Part> = models::scaffold(w, 7.0);
            c.spawn((Scaffold, Transform::default(), Visibility::Hidden))
                .with_children(|s| spawn_parts(s, assets, None, faction, team, false, &scaffold));
        }
        if def.deploy.is_some() && alpha.is_none() {
            let legs = models::outriggers(def);
            c.spawn((Outriggers, Transform::default(), Visibility::Hidden))
                .with_children(|s| spawn_parts(s, assets, Some(owner), faction, team, vehicle, &legs));
        }
        // Stealth units, and any unit a cloaking power may cover: a dark ring on the ground
        // while hidden, so their owner sees which ones the enemy can't.
        if def.is_unit() && !def.is_support_jet() {
            let r = def.radius.to_f32() * 1.6;
            c.spawn((
                StealthHalo,
                Mesh3d(assets.ring.clone()),
                MeshMaterial3d(assets.materials[&(Some(Faction::Gla), SlotKey::from(Slot::Dark))].clone()),
                Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::new(r, 1.0, r)),
                Visibility::Hidden,
            ));
        }
    });
    root.id()
}

/// The alpha's models for our defs, at the alpha's own size: our footprints are its blueprints'
/// (`g2-rules`: `EntityRadius`, build-grid half extents), in the same units as its meshes, so
/// every model keeps the size it has next to every other, a tank against a war factory as in
/// the alpha. Each is moved so the centre of its footprint sits on the entity: the alpha's
/// origins are often off-centre. Height is left alone: the alpha's origin is at ground level,
/// and parts below it (a derrick's well, 3.2 m down) belong under the ground.
fn alpha_models(
    cache: &crate::alpha::Cache,
    server: &AssetServer,
) -> BTreeMap<&'static str, (Handle<WorldAsset>, Vec3)> {
    let bounds = cache.bounds();
    let mut out = BTreeMap::new();
    for def in g2_rules::rules().defs {
        let Some((path, (lo, hi))) = cache.model(def, &bounds) else { continue };
        let centre = (lo + hi) / 2.0;
        let offset = Vec3::new(-centre.x, 0.0, -centre.z);
        let handle =
            server.load(GltfAssetLabel::Scene(0).from_asset(bevy::asset::AssetPath::from(path).with_source("alpha")));
        out.insert(def.name, (handle, offset));
    }
    out
}

/// Whether every imported alpha model is loaded (true without an import). A model that
/// failed to load counts as not loaded, so a broken cache fails the headless check.
pub fn alpha_models_loaded(world: &World) -> bool {
    let (Some(assets), Some(server)) = (world.get_resource::<Assets3d>(), world.get_resource::<AssetServer>()) else {
        return true;
    };
    assets.alpha.values().all(|(scene, ..)| server.is_loaded_with_dependencies(scene))
}

/// Sees to it that the models of a side that turns up in the middle of a match are there.
fn stock(mut assets: ResMut<Assets3d>, mut meshes: ResMut<Assets<Mesh>>, sim: Res<Sim>) {
    let assets = assets.bypass_change_detection();
    assets.stock_match(&sim, &mut meshes);
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn sync_entities(
    mut commands: Commands,
    mut mirror: ResMut<Mirror>,
    assets: Res<Assets3d>,
    sim: Res<Sim>,
    (roots, made): (Query<&Children, With<SimRef>>, Query<&Made>),
    mut bodies: Query<&mut Transform, (With<Body>, Without<SimRef>, Without<Scaffold>, Without<Outriggers>)>,
    mut scaffolds: Query<&mut Visibility, (With<Scaffold>, Without<SimRef>, Without<Outriggers>)>,
    mut legs: Query<(&mut Transform, &mut Visibility), (With<Outriggers>, Without<SimRef>, Without<Body>)>,
    mut halos: Query<&mut Visibility, (With<StealthHalo>, Without<SimRef>, Without<Scaffold>, Without<Outriggers>)>,
    mut root_tf: Query<
        (&mut Transform, &mut Visibility),
        (With<SimRef>, Without<Body>, Without<Scaffold>, Without<Outriggers>, Without<StealthHalo>),
    >,
) {
    let world = &sim.world;
    // A model goes when its entity does, except a remembered building destroyed out of sight:
    // it stays as a ghost until the player sees its spot again (and the sim forgets it).
    mirror.0.retain(|id, &mut e| {
        let keep = world.entity(*id).is_some() || sim.remembers(*id);
        if !keep {
            commands.entity(e).despawn();
        }
        keep
    });
    for e in world.entities() {
        let def = world.rules.def(e.def);
        // Kept as it was last seen while it is out of sight.
        if (sim.sees(e) || e.disguise.is_some())
            && let Some(&old) = mirror.0.get(&e.id)
            && made.get(old).is_ok_and(|&Made(what, owner)| (what, owner) != sim.looks(e))
        {
            commands.entity(old).despawn();
            mirror.0.remove(&e.id);
        }
        let root = *mirror.0.entry(e.id).or_insert_with(|| spawn_entity(&mut commands, &assets, &sim, e));
        if let Ok((mut tf, mut vis)) = root_tf.get_mut(root) {
            if !def.is_unit() {
                tf.translation = sim.to_world(e.pos);
                if def.shore {
                    tf.rotation = sim.quay(def, e.pos);
                }
            }
            // Those in an open turret can be seen in it, though they can't be picked.
            let crew = || crate::crew::stands_in(world, e).is_some_and(|c| sim.sees(c)) && assets.sculpted_look();
            vis.set_if_neq(if sim.shows(e) || crew() { Visibility::Inherited } else { Visibility::Hidden });
        }
        // A remembered building out of sight keeps the look it had when last seen.
        if !sim.sees(e) {
            continue;
        }
        let Ok(children) = roots.get(root) else { continue };
        // Foundations: an imported model rises inside the scaffold (ours: `site.rs`); an
        // imported supply pile sinks as it is used up (ours: `haul.rs`).
        let rise = match (def.class, e.construction) {
            (_, Some(done)) if !assets.sculpted_look() => {
                (done as f32 / world.build_ticks_of(e.def) as f32).clamp(0.04, 1.0)
            }
            (Class::SupplyPile, _) if !assets.sculpted_look() => (e.resource as f32 / 25_000.0).clamp(0.3, 1.2),
            _ => 1.0,
        };
        // Outriggers: 0 packed, 1 deployed, in between while setting up or packing up.
        let out = match (e.deploy, def.deploy) {
            (g2_sim::entity::DeployState::Deployed, _) => 1.0,
            (g2_sim::entity::DeployState::Deploying(t), Some(d)) => 1.0 - t as f32 / d.ticks.max(1) as f32,
            (g2_sim::entity::DeployState::Packing(t), Some(d)) => t as f32 / d.ticks.max(1) as f32,
            _ => 0.0,
        };
        // Hidden from the enemy right now: the owner's ring shows it.
        let hidden = e.owner == Some(sim.local) && world.hidden(e);
        for &child in children {
            if let Ok(mut tf) = bodies.get_mut(child) {
                tf.scale = Vec3::new(1.0, rise, 1.0);
            }
            if let Ok(mut v) = scaffolds.get_mut(child) {
                *v = if e.construction.is_some() { Visibility::Inherited } else { Visibility::Hidden };
            }
            if let Ok((mut tf, mut v)) = legs.get_mut(child) {
                tf.scale = Vec3::new(0.4 + 0.6 * out, 1.0, 1.0);
                v.set_if_neq(if out > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
            }
            if let Ok(mut v) = halos.get_mut(child) {
                v.set_if_neq(if hidden { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
    }
}

/// The planks a supply pile stood on, once it is used up: the place in the map's list it had.
#[derive(Component)]
struct BarePlanks(usize);

/// Leaves the planks of every used-up pile, as Zero Hour's empty warehouses stay. The sim is done
/// with them, so they go by what the map began with, and are there in a loaded match too. A building
/// put up on the spot hides them, and so does ground nobody has explored.
fn leave_planks(
    mut commands: Commands,
    assets: Res<Assets3d>,
    sim: Res<Sim>,
    mut planks: Query<(&BarePlanks, &mut Visibility)>,
) {
    if !assets.sculpted_look() {
        return;
    }
    let world = &sim.world;
    let pile = |e: &g2_sim::Entity| matches!(world.rules.def(e.def).class, Class::SupplyPile);
    let clear = |at: g2_sim::Vec2| {
        let (x, z) = (at.x.to_f32(), at.y.to_f32());
        sim.explored_at(x, z)
            && !world.entities().any(|e| {
                let d = world.rules.def(e.def);
                d.is_building() && e.pos.distance(at) < d.radius && sim.shows(e)
            })
    };
    let seen = |at| if clear(at) { Visibility::Inherited } else { Visibility::Hidden };
    let mut there = BTreeSet::new();
    for (p, mut vis) in &mut planks {
        there.insert(p.0);
        vis.set_if_neq(seen(world.map.supply_piles[p.0].0));
    }
    if there.len() == world.map.supply_piles.len() {
        return;
    }
    let left: Vec<g2_sim::Vec2> = world.entities().filter(|e| pile(e)).map(|e| e.pos).collect();
    for (k, &(at, _)) in world.map.supply_piles.iter().enumerate() {
        if there.contains(&k) || left.contains(&at) {
            continue;
        }
        let mut parts = models::parts_for(world.rules.def(world.rules.supply_pile()));
        parts.retain(|p| p.motion == models::Motion::Still);
        let spot = Transform::from_translation(sim.to_world(at));
        commands
            .spawn((crate::menu::MatchEntity, BarePlanks(k), spot, seen(at)))
            .with_children(|c| spawn_parts(c, &assets, None, None, 0, false, &parts));
    }
}

/// Units are drawn between their previous and current sim positions, so motion is smooth at any
/// display rate even though the sim runs at 30 Hz.
fn interpolate(
    sim: Res<Sim>,
    prev: Res<Previous>,
    fixed: Res<Time<Fixed>>,
    time: Res<Time>,
    fire: Option<Res<crate::sim::Fire>>,
    mut q: Query<(&SimRef, &mut Transform)>,
) {
    let alpha = if sim.speed == 0 { 1.0 } else { fixed.overstep_fraction() };
    for (r, mut tf) in &mut q {
        let Some(e) = sim.world.entity(r.0) else { continue };
        if !sim.world.rules.def(e.def).is_unit() {
            continue;
        }
        if let Some(c) = crate::crew::stands_in(&sim.world, e) {
            let gun: f32 = prev.bearings(c, alpha).iter().sum();
            let off = crate::crew::place(&sim.world, e, gun).unwrap_or(Vec3::ZERO);
            let at = sim.to_world(c.pos) + off;
            // He faces what he shoots at, and looks out over the wall between fights.
            let fights = fire.as_ref().is_some_and(|f| f.0.contains_key(&e.id));
            let way = if fights { prev.bearings(e, alpha)[0] } else { off.x.atan2(off.z) };
            let first = sim.speed == 0 || tf.translation.distance(at) > 2.0;
            let k = if first { 1.0 } else { (10.0 * time.delta_secs() * sim.speed as f32).min(1.0) };
            tf.translation = at;
            tf.rotation = tf.rotation.slerp(Quat::from_rotation_y(way), k);
            continue;
        }
        // Lerp on the flat sim plane, then sample the ground once, so a unit follows the
        // terrain between ticks instead of cutting through it. Aircraft ride above it.
        let now = to_world(e.pos);
        let before = prev.0.get(&r.0).map_or(now, |&p| to_world(p));
        let mut at = before.lerp(now, alpha);
        let ground = sim.ground_y(at.x, at.z);
        let heading = now - before;
        let yaw = |d: Vec3| Quat::from_rotation_y(d.x.atan2(d.z));
        if let Some(height) = way_height(&sim, e, at) {
            // Something sent looks where it goes: up from its sender, down at its target.
            let ahead = heading.with_y(0.0).normalize_or_zero() * 0.5;
            let rise = way_height(&sim, e, at + ahead).unwrap_or(height) - height;
            let mut nose = -(rise * 2.0).atan();
            let def = sim.world.rules.def(e.def);
            // A drone leans into its flight, and one whose link is cut hangs level.
            if def.linked && ahead != Vec3::ZERO {
                nose += 0.35;
            }
            at.y = ground + height;
            let first = tf.translation.distance(at) > 8.0;
            tf.translation = at;
            let facing = || Quat::from_rotation_y(prev.bearings(e, alpha)[0]);
            let way = if ahead == Vec3::ZERO { facing() } else { yaw(ahead) };
            // Interference shakes it.
            let shaken = (e.subdued as f32 / sim.world.max_hp(e).max(1) as f32).min(1.0) * 0.7;
            let t = time.elapsed_secs() * 23.0 + e.id.index as f32;
            let want = way * Quat::from_rotation_x(nose) * Quat::from_rotation_z(shaken * t.sin());
            let dt = time.delta_secs() * sim.speed as f32;
            let k = if first || sim.speed == 0 { 1.0 } else { (12.0 * dt).min(1.0) };
            tf.rotation = tf.rotation.slerp(want, k);
            continue;
        }
        let Some(flight) = e.flight else {
            let want = flight_height(&sim, e);
            at.y = ground + want;
            let was = tf.translation.y - ground;
            let def = sim.world.rules.def(e.def);
            if def.floats {
                // It rides on the water, lower than a bridge, bobs there and lifts its bow under way.
                let r = def.radius.to_f32();
                let t = time.elapsed_secs() + e.id.index as f32 * 1.7;
                let heave = (0.22 / r.sqrt()).min(0.1);
                at.y = sim.water_y(at.x, at.z).unwrap_or(ground) + heave * (t * 1.9).sin();
                let speed = heading.length() * g2_sim::TICKS_PER_SECOND as f32;
                let pitch = -(speed * 0.35 / r).min(0.14) + heave * 0.4 * (t * 1.3).sin();
                tf.translation = at;
                tf.rotation = Quat::from_rotation_y(prev.bearings(e, alpha)[0])
                    * Quat::from_rotation_x(pitch)
                    * Quat::from_rotation_z(heave * 0.6 * (t * 1.55).cos());
                continue;
            }
            if def.flies() && def.collector().is_some() && (0.0..=LIFT).contains(&was) {
                // It climbs from where it stood rather than jumping up.
                let dt = if sim.speed == 0 { 0.0 } else { time.delta_secs() * sim.speed as f32 };
                at.y = ground + was + (want - was).clamp(-14.0 * dt, 14.0 * dt);
            }
            tf.translation = at;
            tf.rotation = Quat::from_rotation_y(prev.bearings(e, alpha)[0]);
            continue;
        };
        // A plane climbs from its stand and comes down to it, leans into its turns, and is
        // pushed back to face the runway once it stands.
        let dt = if sim.speed == 0 { 0.0 } else { time.delta_secs() * sim.speed as f32 };
        let was = tf.translation.y - ground;
        let want = flight_height(&sim, e);
        at.y = ground + was + (want - was).clamp(-22.0 * dt, 11.0 * dt);
        tf.translation = at;
        let nose = tf.rotation * Vec3::Z;
        let (to, haste) = if matches!(flight.phase, g2_sim::entity::FlightPhase::Taxi { .. }) {
            (heading.normalize_or(nose), 6.0)
        } else if !flight.aloft() {
            (stand_faces(&sim, flight) * Vec3::Z, 1.5)
        } else if heading.length_squared() > 1e-6 {
            (heading.normalize(), 7.0)
        } else {
            continue;
        };
        let lag = nose.with_y(0.0).normalize_or(Vec3::Z).cross(to).y.clamp(-1.0, 1.0);
        let lean = if flight.aloft() { -lag * 2.2 } else { 0.0 };
        let want = yaw(to) * Quat::from_rotation_z(lean.clamp(-0.9, 0.9));
        tf.rotation = tf.rotation.slerp(want, (haste * dt).min(1.0));
    }
}

/// How high an aircraft flies above the ground: the alpha helicopters' `AirCeiling` (16.5).
pub const FLIGHT_HEIGHT: f32 = 16.5;

/// How much higher each of three support planes flies than the one before, so those that meet pass
/// over each other.
const TIER: f32 = 2.5;

/// How high up the lowest of the support planes flies, and what it drops falls from.
///
/// src: Zero Hour's `PreferredHeight` is 100 for helicopters and jets, 130 for the Spectre, 150 for
/// the A-10, 90 for the spy drone and 50 for the other drones. Its cargo planes and bombers are at
/// 100 too and fly through helicopters, as nothing in the air collides there; ours go as high as
/// the gunship.
pub const SUPPORT_HEIGHT: f32 = FLIGHT_HEIGHT * 1.3;

/// How high above the ground the `def` with this `id` flies on its way.
pub fn cruise(def: &g2_sim::Def, id: EntityId) -> f32 {
    let tier = (id.index % 3) as f32 * TIER;
    match def.name {
        _ if !def.flies() => 0.0,
        // Its model hovers this high.
        _ if def.collector().is_some() => 7.2,
        "EU Strike Jet" => FLIGHT_HEIGHT * 1.5 + tier,
        "EU Spy Drone" | "AOC Lookout" => FLIGHT_HEIGHT * 0.9,
        "AOC Bee" => FLIGHT_HEIGHT * 0.3,
        "AOC Cruise Missile" => FLIGHT_HEIGHT * 0.7,
        n if n.ends_with("Drone") => FLIGHT_HEIGHT * 0.5,
        _ if def.is_support_jet() => SUPPORT_HEIGHT + tier,
        _ => FLIGHT_HEIGHT,
    }
}

/// How far a flying collector rises over the roofs between pile and depot, and over either, to have
/// room for its line below it (`haul.rs`).
const LIFT: f32 = 5.0;

fn lift(sim: &Sim, e: &g2_sim::Entity) -> f32 {
    use g2_sim::Order;
    let to = match e.order {
        Order::Gather { .. } => return LIFT,
        Order::Move { target, .. } => Some((target, e.def)),
        _ => None,
    };
    to.map_or(0.0, |(at, def)| {
        let edge = sim.world.rules.def(def).radius.to_f32() + sim.world.rules.def(e.def).radius.to_f32();
        ((at.distance(e.pos).to_f32() - edge - 2.0) * 0.5).clamp(0.0, LIFT)
    })
}

/// How high up an airfield's stands are.
const STAND_HEIGHT: f32 = 0.34;

/// Where `e`, sent by `by`, was launched, if that is still there: a volley comes from its side's
/// superweapon, unless it flew in from the edge of the map or appeared in the air.
fn launcher(sim: &Sim, e: &g2_sim::Entity, by: EntityId) -> Option<g2_sim::Vec2> {
    use g2_sim::defs::{Origin, PowerKind};
    if let Some(by) = sim.world.entity(by) {
        return Some(by.pos);
    }
    let powers = sim.world.powers_of(e.owner?);
    let site = powers.iter().flatten().find_map(|p| match p.kind {
        PowerKind::Volley { def, origin: Origin::Site, .. } if def == e.def => p.requires,
        _ => None,
    })?;
    let ours = sim.world.entities().filter(|b| b.owner == e.owner && b.def == site);
    ours.map(|b| b.pos).min_by_key(|p| p.distance(e.pos))
}

/// How high above the ground something sent (`Order::Strike`) flies at `at`, which is on its way: it
/// comes up from what sent it and down on what it was sent at. `None` for anything else.
fn way_height(sim: &Sim, e: &g2_sim::Entity, at: Vec3) -> Option<f32> {
    let g2_sim::Order::Strike { at: to, by, .. } = e.order else { return None };
    if sim.world.rules.def(e.def).floats {
        return None;
    }
    let far = |p: g2_sim::Vec2| to_world(p).with_y(0.0).distance(at.with_y(0.0));
    let from = launcher(sim, e, by).map_or(f32::MAX, |p| 1.5 + far(p) * 0.6);
    Some(cruise(sim.world.rules.def(e.def), e.id).min(1.0 + far(to) * 0.5).min(from))
}

/// How high `e` is above the ground: `FLIGHT_HEIGHT` for aircraft, 0 for ground units, and for a
/// plane in between as it comes in to land. The collector's model hovers of itself; this is how
/// much higher it goes.
pub fn flight_height(sim: &Sim, e: &g2_sim::Entity) -> f32 {
    use g2_sim::entity::FlightPhase;
    let def = sim.world.rules.def(e.def);
    match e.flight {
        _ if !def.flies() => 0.0,
        _ if def.collector().is_some() => lift(sim, e),
        _ if let Some(height) = way_height(sim, e, to_world(e.pos)) => height,
        _ if def.is_support_jet() => cruise(def, e.id),
        Some(f) if !f.aloft() => STAND_HEIGHT,
        Some(g2_sim::entity::Flight { field: Some(field), phase: FlightPhase::Landing, .. }) => {
            let left = sim.world.touchdown(field, e.pos).map_or(f32::MAX, |at| at.distance(e.pos).to_f32());
            (STAND_HEIGHT + (left - 3.0) * 0.45).clamp(STAND_HEIGHT, FLIGHT_HEIGHT)
        }
        _ => FLIGHT_HEIGHT,
    }
}

/// Combat effects (`fx.rs`) for every shot since the last frame, and the wreck of every kill;
/// then the battlefield's own life (`fx::live`): damage smoke, wreck smoke, dust, tread marks
/// and steaming stacks.
#[allow(clippy::too_many_arguments)]
fn spawn_effects(
    mut commands: Commands,
    assets: Res<Assets3d>,
    palette: Option<Res<crate::fx::Palette>>,
    living: Option<ResMut<crate::fx::Living>>,
    aftermath: Option<ResMut<crate::fx::Aftermath>>,
    sim: Res<Sim>,
    time: Res<Time>,
    frozen: Option<Res<FreezeEffects>>,
    mirror: Res<Mirror>,
    mut hits: ResMut<crate::sim::Hits>,
    roots: Query<&Transform, With<SimRef>>,
    ambient: Query<(), With<crate::fx::Ambient>>,
    camera: Query<&crate::camera::RtsCamera>,
) {
    let (Some(palette), Some(mut living)) = (palette, living) else { return };
    if let Some(mut aftermath) = aftermath {
        let past = std::mem::take(&mut aftermath.0);
        for (at, def, age) in crate::fx::replay_aftermath(&mut commands, &palette, &sim, &mut living, past) {
            spawn_wreck(&mut commands, &assets, &palette, &sim, &mut living, at, def, age);
        }
    }
    for (at, def) in
        crate::fx::spawn_shots(&mut commands, &palette, &sim, &mut living, hits.0.drain(..), frozen.is_some())
    {
        spawn_wreck(&mut commands, &assets, &palette, &sim, &mut living, at, def, 0.0);
    }
    let dt = if sim.speed == 0 { 0.0 } else { time.delta_secs() };
    let root =
        |id: EntityId| mirror.0.get(&id).and_then(|&e| roots.get(e).ok()).map(|tf| (tf.translation, tf.rotation));
    crate::fx::live(
        &mut commands,
        &palette,
        &sim,
        &mut living,
        dt,
        frozen.is_some(),
        &|name| assets.alpha.contains_key(name),
        &root,
        ambient.iter().count(),
        camera.iter().next().map(|c| c.pivot),
    );
}

/// Leaves a scorch mark and a few tumbled slabs where a unit or building died, `age` seconds
/// ago, and sets it smouldering (`fx::Living::wreck`). Wrecks are decoration only: they are
/// not sim entities, never block anything and are not hashed. Their shapes come from the spot,
/// so a replay or a second viewer draws the same ones.
#[allow(clippy::too_many_arguments)]
fn spawn_wreck(
    commands: &mut Commands,
    assets: &Assets3d,
    palette: &crate::fx::Palette,
    sim: &Sim,
    living: &mut crate::fx::Living,
    at: g2_sim::Vec2,
    def: g2_sim::DefId,
    age: f32,
) {
    let d = sim.world.rules.def(def);
    let building = d.is_building();
    let r = d.radius.to_f32().max(1.5);
    // The water closes over it.
    if sim.over_water(at) {
        return;
    }
    let ground = sim.ground_y(at.x.to_f32(), at.y.to_f32());
    let origin = sim.to_world(at).with_y(ground);
    let life = if building { BUILDING_WRECK_SECS } else { UNIT_WRECK_SECS };
    if age >= life {
        return;
    }
    living.wreck(origin, r, building, age, life);
    let seed = (at.x.0 as u32).wrapping_mul(0x9e37_79b1) ^ (at.y.0 as u32).wrapping_mul(0x85eb_ca6b);
    let rnd = |k: u32| {
        let mut h = seed ^ k.wrapping_mul(0xc2b2_ae35);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
        (h & 0xffff) as f32 / 65_535.0
    };
    let wreck = |depth: f32| Wreck { age, life, depth, ground };
    // The scorch: a soft charred patch on the ground, wider than what died, at its own angle.
    let mut tf = Transform::from_translation(origin + Vec3::Y * 0.08)
        .with_rotation(Quat::from_rotation_y(rnd(97) * std::f32::consts::TAU))
        .with_scale(Vec3::new(r * 3.4, 1.0, r * 3.4));
    wreck(0.3).sink(&mut tf);
    commands.spawn((
        crate::menu::MatchEntity,
        Mesh3d(palette.decal.clone()),
        MeshMaterial3d(palette.scorch.clone()),
        tf,
        bevy::light::NotShadowCaster,
        wreck(0.3),
    ));
    let slabs = if building { 5 } else { 2 };
    for k in 0..slabs {
        let (a, dist) = (rnd(k * 3) * std::f32::consts::TAU, rnd(k * 3 + 1) * r * 0.8);
        let size =
            Vec3::new(0.5 + rnd(k * 3 + 2) * r * 0.5, 0.25 + rnd(k * 5 + 7) * 0.5, 0.5 + rnd(k * 7 + 3) * r * 0.4);
        let mut tf = Transform::from_translation(origin + Vec3::new(a.cos() * dist, size.y * 0.35, a.sin() * dist))
            .with_rotation(Quat::from_euler(
                EulerRot::YXZ,
                rnd(k * 11) * std::f32::consts::TAU,
                (rnd(k * 13) - 0.5) * 0.4,
                (rnd(k * 17) - 0.5) * 0.4,
            ))
            .with_scale(size);
        wreck(size.y + 0.4).sink(&mut tf);
        commands.spawn((
            crate::menu::MatchEntity,
            Mesh3d(assets.cube.clone()),
            MeshMaterial3d(assets.rubble.clone()),
            tf,
            wreck(size.y + 0.4),
        ));
    }
}

/// A drawn toxin cloud, by its centre.
#[derive(Component)]
struct CloudHaze(g2_sim::Vec2);

/// One flat green haze per active toxin cloud the local player can see, rebuilt whenever the
/// set of active clouds changes.
fn sync_clouds(
    mut commands: Commands,
    sim: Res<Sim>,
    assets: Option<Res<Assets3d>>,
    drawn: Query<(Entity, &CloudHaze)>,
) {
    let Some(assets) = assets else { return };
    let world = &sim.world;
    let vision = world.vision(sim.local);
    let active: Vec<_> =
        world.clouds().iter().filter(|c| c.from <= world.tick() && (!sim.fog || vision.is_visible(c.at))).collect();
    if active.len() == drawn.iter().count() && drawn.iter().all(|(_, h)| active.iter().any(|c| c.at == h.0)) {
        return;
    }
    for (e, _) in &drawn {
        commands.entity(e).despawn();
    }
    for c in active {
        let r = c.radius.to_f32();
        commands.spawn((
            crate::menu::MatchEntity,
            CloudHaze(c.at),
            Mesh3d(assets.cylinder.clone()),
            MeshMaterial3d(assets.toxin.clone()),
            Transform::from_translation(sim.to_world(c.at) + Vec3::Y * 0.6).with_scale(Vec3::new(
                r * 2.0,
                1.2,
                r * 2.0,
            )),
        ));
    }
}

#[derive(Component)]
struct MineMark(g2_sim::Vec2);

/// The local player's own mines lying in wait (`Cargo::Mines`): a low hazard-striped
/// canister where each was set, so its owner knows the cover is there. Nobody else sees one.
fn sync_mines(mut commands: Commands, sim: Res<Sim>, assets: Option<Res<Assets3d>>, drawn: Query<(Entity, &MineMark)>) {
    let Some(assets) = assets else { return };
    let mut mine: Vec<g2_sim::Vec2> = sim.world.mines().iter().filter(|t| t.owner == sim.local).map(|t| t.at).collect();
    for f in sim.world.minefields().iter().filter(|f| f.owner == sim.local) {
        mine.extend(f.spots());
    }
    if mine.len() * 2 == drawn.iter().count() && drawn.iter().all(|(_, m)| mine.contains(&m.0)) {
        return;
    }
    for (e, _) in &drawn {
        commands.entity(e).despawn();
    }
    let faction = Some(sim.world.player(sim.local).faction);
    let (Some(hazard), Some(dark)) = (
        assets.materials.get(&(faction, SlotKey::from(Slot::Hazard))),
        assets.materials.get(&(faction, SlotKey::from(Slot::Dark))),
    ) else {
        return;
    };
    for at in mine {
        let base = sim.to_world(at);
        let parts = [(dark, Vec3::new(1.4, 0.5, 1.4), 0.25), (hazard, Vec3::new(1.0, 0.25, 1.0), 0.6)];
        for (material, size, y) in parts {
            commands.spawn((
                crate::menu::MatchEntity,
                MineMark(at),
                Mesh3d(assets.cylinder.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(base + Vec3::Y * y).with_scale(size),
            ));
        }
    }
}

/// Wrecks sit still, then sink into the ground over their last seconds and go. Frozen with the
/// effects in screenshot mode.
fn age_wrecks(
    mut commands: Commands,
    time: Res<Time>,
    sim: Res<Sim>,
    frozen: Option<Res<FreezeEffects>>,
    mut q: Query<(Entity, &mut Wreck, &mut Transform)>,
) {
    if frozen.is_some() || sim.speed == 0 {
        return;
    }
    for (id, mut w, mut tf) in &mut q {
        w.age += time.delta_secs() * sim.speed as f32;
        if w.age >= w.life {
            commands.entity(id).despawn();
            continue;
        }
        w.sink(&mut tf);
    }
}

/// World-space anchor for overlays above an entity.
pub fn overlay_anchor(sim: &Sim, e: &g2_sim::Entity) -> Vec3 {
    let def = sim.world.rules.def(e.def);
    let height = match def.class {
        _ if let Some(stand) = house(sim, e) => stand.height() + 1.0,
        Class::Building { role: BuildingRole::CommandCenter, .. } => 12.0,
        // Civilian buildings are low: a shanty is 3 tall, a town house 7, a block 10.
        Class::Building { role: BuildingRole::Civilian, .. } => 2.6 + def.radius.to_f32() * 1.6,
        Class::Building { .. } => 8.0,
        Class::Unit { collector: Some(_), .. }
            if e.owner.is_some_and(|o| sim.world.player(o).faction == Faction::Eu) =>
        {
            10.0
        }
        _ => 4.0,
    };
    sim.to_world(e.pos) + crate::haul::berth(sim, e, 1.0) + Vec3::Y * (height + flight_height(sim, e))
}

/// How many collectors bring their loads to `e`, for the label over the local player's supply
/// centers.
pub fn depot_label(sim: &Sim, e: &g2_sim::Entity) -> Option<u32> {
    let depot = sim.world.rules.def(e.def).role() == Some(BuildingRole::SupplyCenter);
    (depot && e.owner == Some(sim.local) && e.is_complete()).then(|| sim.world.depot_load(e.id))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Models are kept from match to match: a building made for a summer map gets its snow when a
    /// winter map comes, and keeps it.
    #[test]
    fn winter_comes_after_summer() {
        let (mut sculpts, mut meshes) = (SculptMeshes::default(), Assets::<Mesh>::default());
        let snow = crate::sculpt::snow_for("EU Barracks", 7.0).unwrap();
        for (winter, there) in [(false, false), (true, true), (false, true)] {
            sculpts.stock("EU Barracks", winter, &mut meshes);
            assert_eq!(sculpts.pieces.parts.contains_key(&crate::surface::key(&snow)), there, "winter: {winter}");
        }
    }
    use g2_sim::{CommandKind, PlayerId, PlayerSetup, Vec2};

    /// Support planes fly clear above every other aircraft, and those that meet above each other.
    #[test]
    fn support_planes_fly_above_the_rest() {
        let id = |index| EntityId { index, generation: 0 };
        let (support, rest): (Vec<_>, Vec<_>) = g2_rules::rules()
            .defs
            .iter()
            .filter(|d| d.is_unit() && d.flies())
            .partition(|d| cruise(d, id(0)) > FLIGHT_HEIGHT);
        let names: Vec<_> = support.iter().map(|d| d.name).collect();
        for name in
            ["EU Strike Jet", "EU Gunship", "EU Cargo Plane", "APA Cargo Plane", "APA Bomber", "GLA Cargo Plane"]
        {
            assert!(names.contains(&name), "{name}");
        }
        let top = rest.iter().map(|d| cruise(d, id(0))).fold(0.0, f32::max);
        for d in support {
            assert!((0..3).all(|k| cruise(d, id(k)) > top + 4.0), "{}", d.name);
            assert!((cruise(d, id(0)) - cruise(d, id(1))).abs() > 2.0, "{}", d.name);
        }
    }

    /// A remembered enemy building destroyed out of sight keeps its model (a ghost), so the
    /// player doesn't learn of the kill; once its spot is seen again the ghost goes.
    #[test]
    fn a_building_destroyed_out_of_sight_stays_as_a_ghost_until_seen() {
        let players = Sim::players([Faction::Eu, Faction::Gla], false).map(|p| PlayerSetup { ai: None, ..p });
        let sim = Sim::new(g2_rules::crater_ridge(), None, 1, players);
        let enemy = PlayerId(1);
        let rules = sim.world.rules;
        let first = |s: &Sim, owner, pred: fn(&g2_sim::Def) -> bool| {
            s.world.entities().find(|e| e.owner == Some(owner) && pred(rules.def(e.def))).unwrap().id
        };
        let dozer = first(&sim, sim.local, |d| d.is_constructor());
        let cc = first(&sim, enemy, |d| d.is_building());
        let (home, cc_pos) = (sim.world.entity(dozer).unwrap().pos, sim.world.entity(cc).unwrap().pos);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(sim)
            .init_resource::<Previous>()
            .init_resource::<crate::sim::Hits>()
            .add_plugins(ViewPlugin);
        let step_until = |app: &mut App, done: &dyn Fn(&Sim) -> bool, what: &str| {
            for _ in 0..30 * 120 {
                if done(app.world().resource::<Sim>()) {
                    return;
                }
                app.world_mut().resource_mut::<Sim>().world.step();
            }
            panic!("timed out: {what}");
        };
        let order = |app: &mut App, target: Vec2| {
            app.world_mut().resource_mut::<Sim>().order(CommandKind::Move { units: vec![dozer], target });
        };
        // Scout the enemy command center, then drive home until it is out of sight.
        order(&mut app, cc_pos - Vec2::from_int(21, 0));
        step_until(&mut app, &|s| s.remembers(cc), "scouted");
        order(&mut app, home);
        step_until(&mut app, &|s| !s.sees(s.world.entity(cc).unwrap()), "out of sight");
        app.update();
        assert!(app.world().resource::<Mirror>().0.contains_key(&cc), "drawn while remembered");
        // The GLA surrenders: its buildings go at the next cleanup, where we can't see them.
        app.world_mut().resource_mut::<Sim>().world.submit(enemy, CommandKind::Surrender);
        step_until(&mut app, &|s| s.world.entity(cc).is_none(), "destroyed");
        app.update();
        assert!(app.world().resource::<Sim>().remembers(cc));
        assert!(app.world().resource::<Mirror>().0.contains_key(&cc), "a ghost stays");
        // Back in sight of the spot: the sim forgets it and the ghost goes.
        order(&mut app, cc_pos - Vec2::from_int(21, 0));
        step_until(&mut app, &|s| !s.remembers(cc), "seen again");
        app.update();
        assert!(!app.world().resource::<Mirror>().0.contains_key(&cc), "the ghost is gone");
    }

    /// A kill leaves a scorch mark and rubble where it happened, a plain hit leaves nothing; the
    /// wreckage sits on the ground, then sinks out of sight and goes, and never touches the sim.
    #[test]
    fn a_kill_leaves_wreckage_that_sinks_and_goes() {
        let players = Sim::players([Faction::Eu, Faction::Gla], false).map(|p| PlayerSetup { ai: None, ..p });
        let mut sim = Sim::new(g2_rules::crater_ridge(), None, 1, players);
        sim.fog = false;
        let target = sim
            .world
            .entities()
            .find(|e| e.owner == Some(PlayerId(1)) && sim.world.rules.def(e.def).is_unit())
            .unwrap();
        let (at, def) = (target.pos, target.def);
        let hash = sim.world.state_hash();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(sim)
            .init_resource::<Previous>()
            .init_resource::<crate::sim::Hits>()
            .add_plugins(ViewPlugin);
        app.update();
        let wrecks = |app: &mut App| app.world_mut().query::<&Wreck>().iter(app.world()).count();
        let hit = |killed| crate::sim::Shot::Hit {
            from: at,
            at,
            killed,
            tracer: false,
            target: killed.then_some(def),
            look: None,
            air: (0.0, 0.0),
            gun: None,
            on: None,
            nth: 0,
            hull: 0.0,
            crushed: false,
        };
        app.world_mut().resource_mut::<crate::sim::Hits>().0.push(hit(true));
        app.update();
        let n = wrecks(&mut app);
        assert!(n >= 3, "a scorch and rubble: {n}");
        // Not a kill: nothing is left behind.
        app.world_mut().resource_mut::<crate::sim::Hits>().0.push(hit(false));
        app.update();
        assert_eq!(wrecks(&mut app), n, "a plain hit leaves no wreck");
        // Time passes: the wreck sinks before it goes.
        let top = |app: &mut App| {
            app.world_mut()
                .query::<(&Wreck, &Transform)>()
                .iter(app.world())
                .map(|(_, t)| t.translation.y)
                .fold(f32::MIN, f32::max)
        };
        let high = top(&mut app);
        for mut w in app.world_mut().query::<&mut Wreck>().iter_mut(app.world_mut()) {
            w.age = w.life - SINK_SECS / 2.0;
        }
        app.update();
        assert!(top(&mut app) < high, "sinking");
        for mut w in app.world_mut().query::<&mut Wreck>().iter_mut(app.world_mut()) {
            w.age = w.life;
        }
        app.update();
        assert_eq!(wrecks(&mut app), 0, "gone");
        assert_eq!(app.world().resource::<Sim>().world.state_hash(), hash, "decoration never touches the sim");
    }

    /// A shell handed over partway through its flight (a screenshot of one fired earlier)
    /// starts at that point of its arc, not at the muzzle, and still lands on time.
    #[test]
    fn a_shell_partway_through_its_flight_starts_where_it_is() {
        let players = Sim::players([Faction::Eu, Faction::Gla], false).map(|p| PlayerSetup { ai: None, ..p });
        let sim = Sim::new(g2_rules::crater_ridge(), None, 1, players);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(sim)
            .init_resource::<Previous>()
            .init_resource::<crate::sim::Hits>()
            .insert_resource(FreezeEffects)
            .add_plugins(ViewPlugin);
        let (from, at) = (Vec2::from_int(100, 100), Vec2::from_int(160, 100));
        let look = crate::fx::Look::Shell { toxic: false, napalm: false };
        for done in [0.0, 0.5] {
            app.world_mut().resource_mut::<crate::sim::Hits>().0.push(crate::sim::Shot::Shell {
                from,
                at,
                flight: 20,
                done,
                look,
                arc: None,
                gun: None,
                stand: (0.0, 0.0),
            });
        }
        app.update();
        let mut shells: Vec<(f32, f32, f32)> = app
            .world_mut()
            .query_filtered::<(&crate::fx::Flight, &Transform), Without<crate::fx::Billboard>>()
            .iter(app.world())
            .map(|(f, tf)| (tf.translation.x, f.age, f.life))
            .collect();
        shells.sort_by(|a, b| a.0.total_cmp(&b.0));
        let [(x0, age0, life0), (x1, age1, life1)] = shells[..] else { panic!("two shells: {shells:?}") };
        assert!((x0 - 100.0).abs() < 0.01, "a fresh shell starts at the muzzle: {x0}");
        assert!((x1 - 130.0).abs() < 0.01, "a half-flown shell starts halfway: {x1}");
        let tick = 1.0 / g2_sim::TICKS_PER_SECOND as f32;
        assert!(age0 == 0.0 && (life0 - 20.0 * tick).abs() < 1e-4);
        assert!((life1 - age1 - 20.0 * tick).abs() < 1e-4, "lands after the 20 ticks still left");
    }

    /// A used-up pile leaves its planks, once, and only it does.
    #[test]
    fn a_used_up_pile_leaves_its_planks() {
        let map = g2_rules::crater_ridge();
        let mut sim = Sim::new(map, None, 1, Sim::players([Faction::Eu, Faction::Gla], false));
        // As a match is loaded in which the first is gone already.
        let mut fewer = sim.world.map.clone();
        fewer.supply_piles.remove(0);
        let all =
            std::mem::replace(&mut sim, Sim::new(fewer, None, 1, Sim::players([Faction::Eu, Faction::Gla], false)));
        sim.world.map.supply_piles = all.world.map.supply_piles.clone();
        sim.fog = false;
        let want = sim.to_world(sim.world.map.supply_piles[0].0);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(sim)
            .init_resource::<Previous>()
            .init_resource::<crate::sim::Hits>()
            .add_plugins(ViewPlugin);
        for _ in 0..4 {
            app.update();
        }
        let mut q = app.world_mut().query::<(&BarePlanks, &Transform, &Children)>();
        let found: Vec<_> = q.iter(app.world()).map(|(p, tf, c)| (p.0, tf.translation, c.len())).collect();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].0 == 0 && found[0].1 == want && found[0].2 >= 1, "{found:?}");
    }
}
