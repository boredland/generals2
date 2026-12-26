//! Buildings going up. The finished model is there from the start, cut off at the height the
//! work has reached (`site.wesl`), so it rises panel by panel at its true shape instead of
//! being stretched; its frame and its scaffolding (`sculpt/site.rs`) run ahead of the walls,
//! a crane swings over them, and all of it comes down again as the roof closes. How far it is
//! comes from the sim, so every viewer and a replay see the same.
//!
//! Only the procedural look: with an imported alpha the old scaffold (`models::scaffold`)
//! stays.

use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Face};
use bevy::shader::ShaderRef;

use crate::sculpt::site::Layer;
use crate::sim::Sim;
use crate::view::{Assets3d, Body, SimRef};

pub type RisingMaterial = ExtendedMaterial<StandardMaterial, Rising>;

/// Cuts a material off above a height.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Rising {
    /// The height reached, how high a row of panels is (0: a clean cut), and the ground.
    #[uniform(100)]
    rise: Vec4,
}

pub(crate) const SHADER: &str = "embedded://g2_client/site.wesl";

impl MaterialExtension for Rising {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// What draws the sites; `view::ViewPlugin` runs `build`.
pub fn plugin(app: &mut App) {
    bevy::asset::embedded_asset!(app, "site.wesl");
    app.add_plugins(MaterialPlugin::<RisingMaterial>::default());
}

/// How high a row of wall panels is.
const PANEL: f32 = 0.95;
/// The least that is there from the first moment, whatever is painted on the slab with it.
const SLAB: f32 = 0.06;

/// Where `layer` is cut off when `done` (0 to 1) of a building with its roof at `top` is built.
fn cut(layer: Layer, done: f32, top: f32, slab: f32) -> f32 {
    let slab = slab + SLAB;
    let part = |from: f32, to: f32| ((done - from) / (to - from)).clamp(0.0, 1.0);
    match layer {
        Layer::Walls => slab + (top + PANEL * 1.6 - slab) * part(0.12, 0.93),
        Layer::Frame => slab + top * part(0.03, 0.62),
        // Down again from the top, as the roof closes.
        Layer::Scaffold => slab + (top + 2.5) * part(0.07, 0.70).min(1.0 - part(0.90, 1.0)),
        Layer::Crane => (top + 6.0) * part(0.0, 0.07).min(1.0 - part(0.94, 1.0)),
        Layer::Yard => 5.2 * part(0.0, 0.03).min(1.0 - part(0.93, 1.0)),
    }
}

/// On the root of a building going up.
#[derive(Component)]
pub struct Site {
    top: f32,
    slab: f32,
    ground: f32,
    materials: Vec<(Layer, Handle<RisingMaterial>)>,
    /// The parts of the building, and what they wear when it is finished.
    walls: Vec<(Entity, Handle<StandardMaterial>)>,
    furniture: Entity,
    done: f32,
    /// Seconds since work last went on.
    idle: f32,
}

/// Work stopped for this long shows no more sparks.
const IDLE_SECS: f32 = 0.25;

/// The materials of one site: one a layer and base, each with a uniform of its own that is set
/// as the work goes on.
pub struct Wardrobe {
    pub worn: Vec<(Layer, AssetId<StandardMaterial>, Handle<RisingMaterial>)>,
    pub done: f32,
    pub top: f32,
    pub slab: f32,
    pub ground: f32,
}

impl Wardrobe {
    /// `base` as `layer` wears it while the building goes up.
    pub fn wear(
        &mut self,
        layer: Layer,
        base: &Handle<StandardMaterial>,
        plain: &Assets<StandardMaterial>,
        rising: &mut Assets<RisingMaterial>,
    ) -> Handle<RisingMaterial> {
        if let Some((.., m)) = self.worn.iter().find(|w| (w.0, w.1) == (layer, base.id())) {
            return m.clone();
        }
        let m = rising.add(ExtendedMaterial {
            base: StandardMaterial {
                // Seen from within, too; and the shadow needs its fragment stage.
                double_sided: true,
                cull_mode: if layer == Layer::Walls { None } else { Some(Face::Back) },
                alpha_mode: AlphaMode::Mask(0.5),
                ..plain.get(base).cloned().unwrap_or_default()
            },
            extension: Rising { rise: rise(layer, self.done, self.top, self.slab, self.ground) },
        });
        self.worn.push((layer, base.id(), m.clone()));
        m
    }
}

/// How far `e` is, 0 to 1, or `None` if it stands.
fn progress(sim: &Sim, e: &g2_sim::Entity) -> Option<f32> {
    let done = e.construction?;
    Some((done as f32 / sim.world.build_ticks_of(e.def).max(1) as f32).clamp(0.0, 1.0))
}

/// Opens a site for every building that has begun, moves them on, and clears them away.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn build(
    mut commands: Commands,
    assets: Option<ResMut<Assets3d>>,
    sim: Res<Sim>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    plain: Res<Assets<StandardMaterial>>,
    mut rising: ResMut<Assets<RisingMaterial>>,
    mut roots: Query<(Entity, &SimRef, &Children, Option<&mut Site>)>,
    bodies: Query<&Children, With<Body>>,
    parts: Query<&MeshMaterial3d<StandardMaterial>>,
    living: Option<ResMut<crate::fx::Living>>,
) {
    let Some(mut assets) = assets.filter(|a| a.sculpted_look()) else { return };
    let assets = assets.bypass_change_detection();
    let mut living = living;
    if let Some(l) = &mut living {
        l.welds.clear();
    }
    for (root, r, children, site) in &mut roots {
        let Some(e) = sim.world.entity(r.0) else { continue };
        let now = progress(&sim, e);
        let Some(mut site) = site else {
            let Some(done) = now else { continue };
            let def = sim.world.rules.def(e.def);
            let faction = e.owner.map(|o| sim.world.player(o).faction);
            let team = e.owner.map_or(0, |o| sim.teams[o.0 as usize]);
            let ground = sim.to_world(e.pos).y;
            let (top, slab) = assets.site(def, faction, &mut meshes);
            let mut wardrobe = Wardrobe { worn: Vec::new(), done, top, slab, ground };
            let mut wear = |layer, base: &Handle<StandardMaterial>| wardrobe.wear(layer, base, &plain, &mut rising);
            let mut walls = Vec::new();
            for part in children.iter().filter_map(|c| bodies.get(c).ok()).flatten() {
                let Ok(own) = parts.get(*part) else { continue };
                let m = wear(Layer::Walls, &own.0);
                commands.entity(*part).remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(m));
                walls.push((*part, own.0.clone()));
            }
            let furniture = commands.spawn((Transform::default(), Visibility::default(), ChildOf(root))).id();
            for (layer, part, mesh) in assets.site_pieces(def.name) {
                let m = wear(*layer, &assets.material(faction, team, part.slot));
                let rest = part.transform();
                let mut piece = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(m), rest, ChildOf(furniture)));
                if part.motion != crate::models::Motion::Still {
                    piece.insert(crate::procanim::Moving { owner: root, rest, motion: part.motion });
                }
            }
            let materials = wardrobe.worn.into_iter().map(|(l, _, m)| (l, m)).collect();
            commands.entity(root).insert(Site { top, slab, ground, materials, walls, furniture, done, idle: 0.0 });
            continue;
        };
        if !sim.sees(e) {
            continue;
        }
        let Some(done) = now else {
            // It stands: its own materials back, everything else away.
            for (part, own) in site.walls.drain(..) {
                commands.entity(part).remove::<MeshMaterial3d<RisingMaterial>>().insert(MeshMaterial3d(own));
            }
            commands.entity(site.furniture).despawn();
            commands.entity(root).remove::<Site>();
            if let Some(l) = &mut living {
                let at = sim.to_world(e.pos);
                l.finished.push((at, sim.world.rules.def(e.def).radius.to_f32()));
            }
            continue;
        };
        if done != site.done {
            (site.done, site.idle) = (done, 0.0);
            for (layer, m) in &site.materials {
                if let Some(mut m) = rising.get_mut(m) {
                    m.extension.rise = rise(*layer, done, site.top, site.slab, site.ground);
                }
            }
        } else {
            site.idle += time.delta_secs();
        }
        if site.idle < IDLE_SECS
            && done > 0.05
            && let (Some(l), Some(relief)) = (&mut living, assets.relief(sim.world.rules.def(e.def)))
        {
            // The welders work where the walls end, or on the frame above them.
            let spot = |k: u32| {
                let n = (sim.world.tick() / 9).wrapping_add(r.0.index.wrapping_mul(97)).wrapping_add(k * 53);
                let part = |s: u32| (n.wrapping_mul(0x9e37_79b1).rotate_left(s) >> 16) as f32 / 65536.0;
                let at = relief.work(part(3), part(17));
                let edge = cut(Layer::Walls, done, site.top, site.slab)
                    .max(cut(Layer::Frame, done, site.top, site.slab) - 0.4 * k as f32);
                sim.to_world(e.pos) + Quat::from_rotation_y(crate::sim::facing(e)) * at.with_y(at.y.min(edge))
            };
            l.welds.extend([(r.0, spot(0)), (r.0, spot(3))]);
        }
    }
}

fn rise(layer: Layer, done: f32, top: f32, slab: f32, ground: f32) -> Vec4 {
    let panel = if layer == Layer::Walls { PANEL } else { 0.0 };
    Vec4::new(ground + cut(layer, done, top, slab), panel, ground, ground + slab + SLAB)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The slab is poured at once; the frame is up before the walls, and the walls before the
    /// scaffolding goes; at the end the building is whole and nothing else is left.
    #[test]
    fn a_site_goes_up_and_away_in_order() {
        let top = 9.0;
        assert_eq!(cut(Layer::Walls, 0.0, top, 0.32), 0.32 + SLAB);
        for k in 1..60 {
            let done = k as f32 / 100.0;
            assert!(cut(Layer::Frame, done, top, 0.32) >= cut(Layer::Walls, done, top, 0.32) - 0.4, "at {done}");
        }
        assert!(cut(Layer::Walls, 0.95, top, 0.32) > top + PANEL);
        assert!(cut(Layer::Scaffold, 0.8, top, 0.32) > top);
        for l in [Layer::Scaffold, Layer::Crane, Layer::Yard] {
            assert!(cut(l, 1.0, top, 0.32) <= 0.32 + SLAB, "{l:?} is left");
        }
    }
}
