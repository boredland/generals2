//! Mirrors sim entities as procedural models (`models.rs`), or, when the player imported their
//! copy of the 2013 alpha (`alpha.rs`), as the alpha's own models.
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

/// A glowing double ring under an own hologram (Misdirection's), so its owner tells copies
/// from the real units; the enemy sees a unit like any other.
#[derive(Component)]
struct DecoyHalo;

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
    for def in g2_rules::played().defs.iter().filter(|d| d.deploy.is_some()) {
        for p in models::outriggers(def.radius.to_f32()) {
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
    made: BTreeSet<u8>,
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
    fn stock(&mut self, name: &str, meshes: &mut Assets<Mesh>) {
        let Some(model) = crate::sculpt::model_of(name).filter(|&m| self.made.insert(m)) else { return };
        let (pieces, relief) = crate::sculpt::meshes(model);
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
    /// The factions whose sculpted models are all made (`stock_match`).
    stocked: Vec<Option<Faction>>,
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
    fn stock(&mut self, def: &g2_sim::Def, meshes: &mut Assets<Mesh>) {
        if !self.alpha.contains_key(def.name) {
            self.sculpts.stock(def.name, meshes);
        }
    }

    /// Those of every def of the factions in `sim`: its players' and any whose units are there.
    fn stock_match(&mut self, sim: &Sim, meshes: &mut Assets<Mesh>) {
        let world = &sim.world;
        let there = world.entities().filter_map(|e| world.rules.def(e.def).faction);
        let sides = world.players().iter().map(|p| p.faction).chain(there).map(Some);
        // And what is nobody's: supplies, oil, houses.
        for f in sides.chain([None]) {
            if !self.stocked.contains(&f) {
                self.stocked.push(f);
                world.rules.defs.iter().filter(|d| d.faction == f).for_each(|d| self.stock(d, meshes));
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
                setup_scene.run_if(crate::menu::scene_start),
                crate::look::reflect,
                // Before the mirror despawns a dead squad's root, so its soldiers can stay.
                crate::procanim::leave_bodies,
                stock,
                sync_entities,
                crate::site::build,
                interpolate,
                choose_detail,
                crate::procanim::drive,
                crate::procanim::pose_parts,
                crate::procanim::lay_bodies,
                crate::fx::setup.run_if(crate::menu::scene_start),
                crate::birds::setup.run_if(crate::menu::scene_start),
                // Before the shots are drained, so the bangs scatter the birds.
                crate::birds::fly,
                spawn_effects,
                crate::fx::age,
                crate::fx::face_camera,
                age_wrecks,
                sync_clouds,
                sync_traps,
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
    let factions = [None, Some(Faction::Eu), Some(Faction::Apa), Some(Faction::Gla)];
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
        for f in factions {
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
    for def in sheet.iter().flat_map(|s| &s.models).filter_map(|m| crate::sculpt::def(m)) {
        assets.stock(def, &mut meshes);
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
fn spawn_parts(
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
    models::parts_for(def).iter().map(|p| part_bundle(assets, faction, team, vehicle, p)).collect()
}

fn spawn_entity(commands: &mut Commands, assets: &Assets3d, sim: &Sim, e: &g2_sim::Entity) -> Entity {
    let def = sim.world.rules.def(e.def);
    let faction = e.owner.map(|o| sim.world.player(o).faction);
    let team = e.owner.map_or(0, |o| sim.teams[o.0 as usize]);
    let vehicle = def.is_unit() && def.armour != g2_sim::Armour::Infantry;
    let alpha = assets.alpha.get(def.name);
    let parts = if alpha.is_some() { Vec::new() } else { models::parts_for(def) };
    let mut root = commands.spawn((
        crate::menu::MatchEntity,
        SimRef(e.id),
        crate::procanim::Drive::new(e.id),
        Transform::from_translation(sim.to_world(e.pos) + Vec3::Y * flight_height(sim, e)).with_rotation(
            // A plane comes into view on its course.
            if e.flight.is_some() {
                Quat::from_rotation_y(e.vel.x.to_f32().atan2(e.vel.y.to_f32()))
            } else {
                Quat::IDENTITY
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
                // A squad is three soldiers in the procedural model's wedge; a hero stands alone.
                let spots: &[Vec3] = if def.armour == g2_sim::Armour::Infantry && !def.unique {
                    &[Vec3::new(0.0, 0.0, 0.7), Vec3::new(-0.8, 0.0, -0.4), Vec3::new(0.8, 0.0, -0.4)]
                } else {
                    &[Vec3::ZERO]
                };
                for &at in spots {
                    b.spawn((WorldAssetRoot(scene.clone()), Transform::from_translation(at + *offset)));
                }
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
            let legs = models::outriggers(def.radius.to_f32());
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
            // Only a hologram of ours shows it: built hidden for everything else, and an
            // entity is never turned into one.
            let mine = e.decoy_until.is_some() && e.owner == Some(sim.local);
            for (k, scale) in [(0, 1.35), (1, 1.75)] {
                let r = def.radius.to_f32() * scale;
                c.spawn((
                    DecoyHalo,
                    Mesh3d(assets.ring.clone()),
                    MeshMaterial3d(assets.materials[&(Some(Faction::Eu), SlotKey::from(Slot::Glow))].clone()),
                    Transform::from_xyz(0.0, 0.14 + 0.02 * k as f32, 0.0).with_scale(Vec3::new(r, 1.0, r)),
                    if mine { Visibility::Inherited } else { Visibility::Hidden },
                ));
            }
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
    for def in g2_rules::played().defs {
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
    roots: Query<&Children, With<SimRef>>,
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
        let root = *mirror.0.entry(e.id).or_insert_with(|| spawn_entity(&mut commands, &assets, &sim, e));
        if let Ok((mut tf, mut vis)) = root_tf.get_mut(root) {
            if !def.is_unit() {
                tf.translation = sim.to_world(e.pos);
            }
            vis.set_if_neq(if sim.shows(e) { Visibility::Inherited } else { Visibility::Hidden });
        }
        // A remembered building out of sight keeps the look it had when last seen.
        if !sim.sees(e) {
            continue;
        }
        let Ok(children) = roots.get(root) else { continue };
        // Foundations: an imported model rises inside the scaffold (ours: `site.rs`); supply piles shrink as they deplete.
        let rise = match (def.class, e.construction, e.owner) {
            (_, Some(done), Some(owner)) if !assets.sculpted_look() => {
                (done as f32 / world.build_ticks_for(owner, e.def) as f32).clamp(0.04, 1.0)
            }
            (Class::SupplyPile, _, _) => (e.resource as f32 / 6000.0).clamp(0.3, 1.4),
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

/// Units are drawn between their previous and current sim positions, so motion is smooth at any
/// display rate even though the sim runs at 30 Hz.
fn interpolate(
    sim: Res<Sim>,
    prev: Res<Previous>,
    fixed: Res<Time<Fixed>>,
    time: Res<Time>,
    mut q: Query<(&SimRef, &mut Transform)>,
) {
    let alpha = if sim.speed == 0 { 1.0 } else { fixed.overstep_fraction() };
    for (r, mut tf) in &mut q {
        let Some(e) = sim.world.entity(r.0) else { continue };
        if !sim.world.rules.def(e.def).is_unit() {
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
        let Some(flight) = e.flight else {
            at.y = ground + flight_height(&sim, e);
            tf.translation = at;
            if heading.length_squared() > 1e-6 {
                tf.rotation = yaw(heading);
            }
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
        let (to, haste) = if !flight.aloft() {
            (Vec3::Z, 1.5)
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

/// How high up an airfield's stands are.
const STAND_HEIGHT: f32 = 0.34;

/// How high `e` is above the ground: `FLIGHT_HEIGHT` for aircraft, 0 for ground units, and for a
/// plane in between as it comes in to land. The collector's model hovers of itself.
pub fn flight_height(sim: &Sim, e: &g2_sim::Entity) -> f32 {
    use g2_sim::entity::FlightPhase;
    let def = sim.world.rules.def(e.def);
    match e.flight {
        _ if !def.flies() || def.collector().is_some() => 0.0,
        Some(f) if !f.aloft() => STAND_HEIGHT,
        Some(g2_sim::entity::Flight { field: Some(field), phase: FlightPhase::Landing, .. }) => {
            let left = sim.world.entity(field).map_or(f32::MAX, |f| f.pos.distance(e.pos).to_f32());
            (STAND_HEIGHT + (left - 8.0) * 0.45).clamp(STAND_HEIGHT, FLIGHT_HEIGHT)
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
    for (at, def) in crate::fx::spawn_shots(&mut commands, &palette, &sim, &mut living, hits.0.drain(..)) {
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
struct TrapMark(g2_sim::Vec2);

/// The local player's own traps lying in wait (a hero's flak trap): a low hazard-striped
/// canister where each was set, so its owner knows the cover is there. Nobody else sees one.
fn sync_traps(mut commands: Commands, sim: Res<Sim>, assets: Option<Res<Assets3d>>, drawn: Query<(Entity, &TrapMark)>) {
    let Some(assets) = assets else { return };
    let mine: Vec<_> = sim.world.traps().iter().filter(|t| t.owner == sim.local).collect();
    if mine.len() * 2 == drawn.iter().count() && drawn.iter().all(|(_, m)| mine.iter().any(|t| t.at == m.0)) {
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
    for t in mine {
        let base = sim.to_world(t.at);
        let parts = [(dark, Vec3::new(1.4, 0.5, 1.4), 0.25), (hazard, Vec3::new(1.0, 0.25, 1.0), 0.6)];
        for (material, size, y) in parts {
            commands.spawn((
                crate::menu::MatchEntity,
                TrapMark(t.at),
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
    sim.to_world(e.pos) + Vec3::Y * (height + flight_height(sim, e))
}

/// Whether the local player should see a collector-count label on this entity.
pub fn depot_label(sim: &Sim, e: &g2_sim::Entity) -> Option<(u32, u32)> {
    match sim.world.rules.def(e.def).role() {
        Some(BuildingRole::SupplyCenter { collector_cap }) if e.owner == Some(sim.local) && e.is_complete() => {
            Some((sim.world.depot_load(e.id), collector_cap))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use g2_sim::{CommandKind, PlayerId, PlayerSetup, Vec2};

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
        order(&mut app, cc_pos - Vec2::from_int(14, 14));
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
        order(&mut app, cc_pos - Vec2::from_int(14, 14));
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
            air: (false, false),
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
            });
        }
        app.update();
        let mut shells: Vec<(f32, f32, f32)> = app
            .world_mut()
            .query::<(&crate::fx::Flight, &Transform)>()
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
}
