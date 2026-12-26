//! Moves the procedural models' parts (`models::Motion`) by what their sim entity is doing, as
//! `rig.rs` plays the alpha's clips on its models: soldiers walk at their unit's pace, shift
//! their weight standing, raise their guns at what they attack and kick when they fire, and fall
//! when killed; treads run and wheels roll with the ground they cover; turrets turn to their
//! target, barrels lay to the elevation of their shot and kick back; a pumpjack nods while its
//! well pays; rotors, fans and radar feeds turn, cranes swing and flags fly in the wind.
//!
//! A pose is computed, not accumulated: from the sim tick (plus the frame's share of the next)
//! and a phase per sim entity, so a headless frame shows the same pose on every run. Only the
//! distance a vehicle has covered and its turret's bearing carry over from frame to frame, and
//! both follow the sim's positions and targets. Only the transforms of the parts already there
//! change (and a tread's mesh, swapped between a few pre-built phases of its run), so a moving
//! part costs a few multiplies a frame.

use std::f32::consts::TAU;

use bevy::prelude::*;
use g2_sim::entity::DeployState;
use g2_sim::{EntityId, Order};

use crate::alpha::Action;
use crate::haul::Haul;
use crate::models::{Gear, Limb, Motion, Rig, SOLDIER_HIP};
use crate::sim::{Sim, to_world};
use crate::surface::{TREAD_PHASES, TREAD_PITCH};
use crate::view::SimRef;

/// A moving part: the root of the sim entity it belongs to, its place in the model at rest and
/// how it moves.
#[derive(Component)]
pub struct Moving {
    pub owner: Entity,
    pub rest: Transform,
    pub motion: Motion,
}

/// A track band's meshes, one per step of its run.
#[derive(Component)]
pub struct Tread {
    pub near: [Handle<Mesh>; TREAD_PHASES],
    /// The same links plainer, for a view from far off.
    pub far: [Handle<Mesh>; TREAD_PHASES],
}

/// A root's model state: what its parts show this frame (`pose`), its phase, and what carries
/// over between frames.
#[derive(Component)]
pub struct Drive {
    phase: f32,
    last: Option<Vec3>,
    seen: Option<f32>,
    /// How the hull rocks on its springs, and the shot that last rocked it.
    pub rock: Rock,
    shot: u32,
    /// Its speed over the last step, as a share of its top speed.
    pace: f32,
    /// When each of its twin cannon last fired, in sim seconds, the one on the `+X` side first.
    sides: [f32; 2],
    /// How fast its rotary guns turn, radians a second.
    spin: f32,
    /// How far its model is from where it stands, in its own frame (`haul::berth`).
    berth: Vec3,
    pub pose: Pose,
}

/// A vehicle's springs: how far its hull tips at most, how hard it is pulled back level and how
/// much of its swing each frame of a thirtieth takes away, fore and aft and sideways.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Springs {
    limit: f32,
    pitch: (f32, f32),
    roll: (f32, f32),
}

/// The springs of `def`'s hull; none for what walks, flies or stands.
///
/// src: Zero Hour's locomotors: `AccelerationPitchLimit`, `PitchStiffness`, `PitchDamping`,
/// `RollStiffness` and `RollDamping`, of each unit's own or of the kind it is of.
fn springs(def: &g2_sim::Def) -> Option<Springs> {
    let gait = crate::fx::Gait::of(def);
    let has = |s: &str| def.name.contains(s);
    let of = |limit: f32, pitch, roll| Some(Springs { limit: limit.to_radians(), pitch, roll });
    match gait {
        _ if !def.is_unit() || has("Fox") || has("Drone") => None,
        _ if has("Heavy Tank") || has("Colossus") => of(2.0, (0.05, 0.8), (0.05, 0.3)),
        _ if has("Gun Truck") => of(3.0, (0.1, 0.85), (0.1, 0.85)),
        _ if has("Technical") => of(6.0, (0.5, 0.5), (0.5, 0.5)),
        _ if has("Buggy") => of(5.0, (0.1, 0.1), (0.05, 0.1)),
        crate::fx::Gait::Tracked => of(5.0, (0.05, 0.8), (0.025, 0.3)),
        crate::fx::Gait::Wheeled => of(5.0, (0.1, 0.5), (0.1, 0.5)),
        _ => None,
    }
}

/// How a hull stands on its springs: nose up and right side up, radians, how fast each changes a
/// frame of a thirtieth, and where it stood a frame before.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Rock {
    at: Vec2,
    rate: Vec2,
    was: Vec2,
}

impl Rock {
    fn step(&mut self, s: &Springs) {
        self.was = self.at;
        let pull = Vec2::new(s.pitch.0, s.roll.0) * self.at + Vec2::new(s.pitch.1, s.roll.1) * self.rate;
        self.rate -= pull;
        self.at = (self.at + self.rate).clamp(Vec2::splat(-s.limit), Vec2::splat(s.limit));
        if self.at.abs().max_element() < 1e-4 && self.rate.abs().max_element() < 1e-4 {
            (self.at, self.rate) = (Vec2::ZERO, Vec2::ZERO);
        }
    }

    /// The hull's lean `share` of the way from the last frame to this one.
    pub fn lean(&self, share: f32) -> Quat {
        let at = self.was.lerp(self.at, share);
        Quat::from_rotation_x(-at.x) * Quat::from_rotation_z(at.y)
    }
}

/// What firing `w` pushes a hull with, radians a frame: tanks' guns and howitzers do.
///
/// src: Zero Hour's `WeaponRecoil`: 5 degrees, the Marauder's 10.
fn recoil(def: &g2_sim::Def, w: g2_sim::defs::Weapon) -> f32 {
    let gun = (w.speed.is_some() || w.shell.is_some()) && !w.is_missile() && !def.flies();
    if !gun {
        0.0
    } else if def.name.contains("Shrapnel") {
        10f32.to_radians()
    } else {
        5f32.to_radians()
    }
}

impl Drive {
    /// A fresh model of sim entity `id`. Golden-ratio steps put neighbouring ids far apart in
    /// a cycle, so squads side by side don't step in time.
    pub fn new(id: EntityId) -> Drive {
        let pose = Pose { fired: f32::INFINITY, ..Pose::default() };
        let phase = (id.index as f32 * 0.618_034).fract() * 30.0;
        Drive {
            phase,
            last: None,
            seen: None,
            rock: Rock::default(),
            shot: 0,
            pace: 0.0,
            sides: [-1e3; 2],
            spin: 0.0,
            berth: Vec3::ZERO,
            pose,
        }
    }
}

/// What a model's moving parts show, in its own frame (+Z its front).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Pose {
    /// Sim seconds plus the entity's phase.
    pub t: f32,
    /// Metres a second the unit walks; 0 standing.
    pub pace: f32,
    /// A soldier stands to fire, gun up.
    pub aiming: bool,
    /// The turret's bearing from the front.
    pub turret: f32,
    /// Radians the gun is laid above level; it moves toward its shot's at `ELEVATE_SPEED`.
    pub elevation: f32,
    /// Seconds since the gun last fired; large when it hasn't lately.
    pub fired: f32,
    /// Whether that is a tank's gun or a howitzer, whose barrel runs far back and slowly out again.
    pub cannon: bool,
    /// Of twin cannon: seconds since each last fired, the one on the `+X` side first.
    pub twin: Option<[f32; 2]>,
    /// How far its rotary guns have turned, radians.
    pub spun: f32,
    /// Metres the vehicle has driven forward (backing up runs it back).
    pub travel: f32,
    /// A unit, whose rotors and fans always turn.
    pub unit: bool,
    /// A building at work: complete and powered; a derrick, complete on a well with oil left,
    /// since it pays with power or without (`World::update_derricks`).
    pub working: bool,
    /// Bearing the wind blows toward, from the model's +X toward its -Z (`fx::WIND`).
    pub wind: f32,
    /// How hard it blows, 0 to 1 (`fx::gust`).
    pub gust: f32,
    /// How much wind has blown so far (`fx::blown`).
    pub blown: f32,
    /// How many of a crowd have fallen, of those its model shows.
    pub fallen: u8,
    /// On his belly.
    pub prone: bool,
    /// What it carries, or what is left of a pile.
    pub haul: Haul,
}

/// How many people the model of a crowd shows, however many it stands for (`Def::crowd`).
const CROWD: u8 = 6;

/// How many of a crowd's `CROWD` have fallen with `hp` of `max` hit points left: the last stands
/// as long as it has any.
fn fallen(hp: i32, max: i32) -> u8 {
    let (hp, max) = (hp.max(1) as i64, max.max(1) as i64);
    CROWD - ((hp * CROWD as i64 + max - 1) / max).clamp(1, CROWD as i64) as u8
}

/// Radians a second at most of what turns to a target without a turret in the rules, which have
/// their own rates for those (`g2_sim::defs::Turret`): the men on a roof, a gunship's guns.
const TURRET_SPEED: f32 = std::f32::consts::PI;
/// Radians a second a gun lays up or down: our own, so a howitzer reaches its longest shot's
/// 50 degrees in about a second, before its first shell (which takes its 2-6.5 s cooldown).
const ELEVATE_SPEED: f32 = 0.9;
/// The steepest a gun lays: about 70 degrees, a howitzer's limit; also the cap on a long
/// shell's arc.
pub const MAX_ELEVATION: f32 = 1.2;
/// Metres a soldier covers per stride cycle (a step with each foot).
const STRIDE: f32 = 1.6;
/// Radians a leg swings either way from the hip at a walk.
const LEG_SWING: f32 = 0.5;
/// Radians a sculpted soldier's gun points down while he isn't firing.
const LOWERED: f32 = 0.7;
/// Radians a worker bends down for a box.
const STOOP: f32 = 1.0;
/// Radians a man on his belly is tipped forward.
const LYING: f32 = 1.45;
/// Metres a gun kicks back when it fires, and seconds it takes to run out again.
const KICK: f32 = 0.35;
const KICK_SECS: f32 = 0.3;
/// Metres a tank's barrel runs back and seconds it takes to run out again.
///
/// src: Zero Hour's default `RecoilDamping`, `MaxRecoilDistance` (3 of its units) and
/// `RecoilSettleSpeed` (0.065 a frame).
const RECOIL: f32 = 0.75;
const RECOIL_SECS: f32 = 1.5;
/// Radians a second rotary barrels turn while they fire, and how fast they run up to that and down
/// again, `SPIN_HOLD` seconds after the last shot. Slow enough that six barrels are seen to turn
/// the way they do.
const SPIN: f32 = 14.0;
const SPIN_UP: f32 = 20.0;
const SPIN_DOWN: f32 = 7.0;
const SPIN_HOLD: f32 = 0.5;
/// A fallen soldier tips this far, over `FALL_SECS`.
const FALL: f32 = 1.45;
const FALL_SECS: f32 = 0.6;

/// Sets each root's `Pose` from its sim entity: its action as `rig.rs` reads it (a unit that
/// moved over the last step walks), the target its order or last shot says, and how far it
/// went since the last frame. A root whose entity is gone, or out of sight, keeps its last pose,
/// as `view.rs` keeps a remembered building's look.
pub fn drive(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    prev: Option<Res<crate::sim::Previous>>,
    fire: Option<Res<crate::sim::Fire>>,
    mut roots: Query<(&SimRef, &Transform, &mut Drive)>,
) {
    let world = &sim.world;
    let now = crate::rig::sim_seconds(&sim, &fixed);
    let tick_secs = 1.0 / g2_sim::TICKS_PER_SECOND as f32;
    for (r, tf, mut d) in &mut roots {
        let Some(e) = world.entity(r.0).filter(|e| sim.sees(e) || e.disguise.is_some()) else { continue };
        let def = world.rules.def(e.def);
        let shot = fire.as_ref().and_then(|f| f.0.get(&r.0)).copied();
        let fired = shot.map_or(1e3, |(tick, ..)| now - tick as f32 * tick_secs);
        let aimed = aim_target(&sim, r.0);
        let target = aimed.map(|(at, _)| at).or_else(|| shot.map(|(_, at, _)| to_world(at)));
        let aim = target.map(|at| {
            let local = tf.rotation.inverse() * (at - tf.translation);
            local.x.atan2(local.z)
        });
        // A gun lays for the weapon it has now: packed, a Thunderfist's direct-fire cannon
        // holds it about level; set up, its howitzer raises it.
        let weapon = def.weapon_for(e.deploy == DeployState::Deployed);
        let lift = match (target, weapon) {
            (Some(at), Some(w)) => {
                let (here, there) = (tf.translation.with_y(0.0), at.with_y(0.0));
                let ground = |p: Vec3| sim.ground_y(p.x, p.z);
                let air = aimed.map_or(0.0, |(_, h)| h);
                elevation(here.distance(there), ground(there) + air - ground(here), w)
            }
            _ => 0.0,
        };
        // Forward distance since the last frame; the first frame after spawning covers none.
        let at = tf.translation;
        let forward = tf.rotation * Vec3::Z;
        let travel = d.last.map_or(0.0, |before| (at - before).dot(forward));
        d.last = Some(at);
        // A turret seen for the first time is already on its target (a frame rendered mid-
        // fight), and its gun laid; after that they swing at their rates over the sim time
        // passed.
        let want = aim.unwrap_or(0.0);
        let (turret, elevation) = match d.seen {
            None => (want, lift),
            Some(then) => {
                let secs = (now - then).max(0.0);
                let step = secs * TURRET_SPEED;
                let delta = (want - d.pose.turret + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
                let lay = ELEVATE_SPEED * secs;
                (
                    d.pose.turret + delta.clamp(-step, step),
                    d.pose.elevation + (lift - d.pose.elevation).clamp(-lay, lay),
                )
            }
        };
        // One the rules turn is where they have it; a vehicle without one has turned as a whole.
        let alpha = if sim.speed == 0 { 1.0 } else { fixed.overstep_fraction() };
        let turret = match (&prev, def.turret) {
            (Some(p), Some(_)) => p.bearings(e, alpha)[1],
            (None, Some(_)) => crate::sim::Previous::default().bearings(e, 1.0)[1],
            (_, None) if def.is_unit() && e.flight.is_none() => 0.0,
            _ => turret,
        };
        // The hull rocks by the frames that went by: back from a shot, and as it starts and stops.
        let frame = |t: f32| (t / tick_secs + 1e-3).floor();
        let frames = d.seen.map_or(0.0, |then| frame(now) - frame(then)).clamp(0.0, 10.0) as u32;
        if let (Some(s), true) = (springs(def), frames > 0) {
            let turned = |bearing: f32| Vec2::new(bearing.cos(), bearing.sin());
            if let (Some((tick, at, _)), Some(w)) = (shot, weapon)
                && tick != d.shot
            {
                d.shot = tick;
                let local = tf.rotation.inverse() * (to_world(at) - tf.translation);
                d.rock.rate += turned(local.x.atan2(local.z)) * recoil(def, w);
            }
            // A start or stop tips it as far as it goes; a little slower or faster, not at all.
            let top = def.speed().to_f32();
            let went =
                prev.as_ref().and_then(|p| p.0.get(&r.0)).map_or(0.0, |&b| (to_world(e.pos) - to_world(b)).length());
            let pace = went / (sim.speed.max(1) as f32 * top.max(1e-3));
            let jump = (pace - d.pace).clamp(-1.0, 1.0);
            if jump.abs() > 0.3 {
                d.rock.rate.x += jump * s.limit;
            }
            d.pace = pace;
            for _ in 0..frames {
                d.rock.step(&s);
            }
        }
        // Of twin cannon each runs back by itself.
        let cannon = weapon.is_some_and(|w| recoil(def, w) > 0.0);
        let mut twin = None;
        if cannon && crate::fx::twin(e.def) {
            if let Some((_, _, nth)) = shot {
                d.sides[(crate::fx::muzzle(e.def, nth, crate::sculpt::Arm::Gun).at.x < 0.0) as usize] = now - fired;
            }
            twin = Some(d.sides.map(|at| now - at));
        }
        // Rotary guns are quick to run up and slow to run down.
        let secs = d.seen.map_or(0.0, |then| (now - then).clamp(0.0, 0.5));
        // Those on top of a tank turn as they fire, not as its cannon does.
        let top = fire.as_ref().and_then(|f| f.1.get(&r.0)).map_or(1e3, |s| now - s.0 as f32 * tick_secs);
        let turned = if crate::fx::hits_from_top(def) { top } else { fired };
        let (want, by) = if turned < SPIN_HOLD { (SPIN, SPIN_UP) } else { (0.0, SPIN_DOWN) };
        d.spin += (want - d.spin).clamp(-by * secs, by * secs);
        let spun = (d.pose.spun + d.spin * secs).rem_euclid(TAU);
        d.seen = Some(now);
        let (pace, aiming) = if def.is_unit() {
            let moved = prev.as_ref().and_then(|p| p.0.get(&r.0)).map(|&b| (to_world(e.pos) - to_world(b)).length());
            match crate::rig::action(&sim, r.0, moved) {
                Action::Moving => {
                    let per_tick = match e.order {
                        Order::Move { pace, .. } | Order::AttackMove { pace, .. } => pace.to_f32(),
                        _ => def.speed().to_f32(),
                    };
                    (per_tick * g2_sim::TICKS_PER_SECOND as f32, false)
                }
                Action::Attacking => (0.0, aim.is_some()),
                // Whoever fires from inside has no order to.
                _ => (0.0, e.inside.is_some() && aim.is_some()),
            }
        } else {
            (0.0, false)
        };
        let working = e.owner.is_some() && e.is_complete() && e.powered;
        let wind = tf.rotation.inverse() * crate::fx::WIND;
        d.berth = tf.rotation.inverse() * crate::haul::berth(&sim, e, alpha);
        d.pose = Pose {
            haul: crate::haul::of(&sim, e, tf, alpha),
            t: now + d.phase,
            pace,
            aiming,
            turret,
            elevation,
            fired,
            cannon,
            twin,
            spun,
            travel: d.pose.travel + travel,
            unit: def.is_unit(),
            working,
            wind: (-wind.z).atan2(wind.x),
            gust: crate::fx::gust(now),
            blown: crate::fx::blown(now),
            fallen: if def.crowd > 0 { fallen(e.hp, world.max_hp(e)) } else { 0 },
            // The sniper goes unseen on his belly.
            prone: pace > 0.0 && def.name == "EU Sniper",
        };
    }
}

/// What entity `id` attacks, by its order: where it stands and how high it flies.
fn aim_target(sim: &Sim, id: EntityId) -> Option<(Vec3, f32)> {
    let t = sim.world.entity(sim.world.entity(id)?.aims_at(sim.world.tick())?)?;
    Some((to_world(t.pos), crate::view::flight_height(sim, t)))
}

/// Radians above level a gun of weapon `w` lays to hit a point `run` away across the ground and
/// `rise` above its own ground: for a shell, the angle it leaves at on the curve `fx.rs` draws, so
/// the barrel points along the shell's first stretch; for direct fire, the line from muzzle to
/// target, as the tracer runs. Never below level nor past `MAX_ELEVATION`.
pub fn elevation(run: f32, rise: f32, w: g2_sim::defs::Weapon) -> f32 {
    use crate::fx::{SHELL_LAND, SHELL_MUZZLE, TRACER_HIT, TRACER_MUZZLE};
    let slope = match w.shell {
        Some(s) => {
            let land = rise + SHELL_LAND - SHELL_MUZZLE;
            match s.arc {
                Some(a) => {
                    let share = a.percent[0] as f32 / 100.0;
                    (land.max(0.0) + a.heights[0].to_f32()) / (share * run).max(1.0)
                }
                None => {
                    // The view draws a shell from the tick it was fired, one more than it flies.
                    let ticks = w.shell_ticks(s, g2_sim::Fx::from_ratio((run * 256.0) as i64, 256)) + 1;
                    crate::fx::launch_slope(run, ticks as f32 / g2_sim::TICKS_PER_SECOND as f32, land)
                }
            }
        }
        None => (rise + TRACER_HIT - TRACER_MUZZLE) / run.max(1.0),
    };
    slope.atan().clamp(0.0, MAX_ELEVATION)
}

/// Puts every moving part where its root's `Pose` has it, and a tread on the mesh of its run.
/// Parts at rest are left untouched, so they cost nothing downstream.
#[allow(clippy::type_complexity)]
pub fn pose_parts(
    far: Option<Res<crate::view::FarView>>,
    roots: Query<&Drive>,
    mut parts: Query<(&Moving, &mut Transform, Option<(&Tread, &mut Mesh3d)>)>,
) {
    let far = far.is_some_and(|f| f.0);
    for (m, mut tf, tread) in &mut parts {
        let Ok(d) = roots.get(m.owner) else { continue };
        tf.set_if_neq(place(m.motion, &m.rest, &d.pose));
        if let Some((tread, mut mesh)) = tread {
            let want = &if far { &tread.far } else { &tread.near }[tread_phase(d.pose.travel)];
            if mesh.0 != *want {
                mesh.0 = want.clone();
            }
        }
    }
}

/// Which of a tread's `TREAD_PHASES` meshes shows it `travel` metres along: one step per
/// `TREAD_PITCH / TREAD_PHASES` driven, backwards when backing up.
pub fn tread_phase(travel: f32) -> usize {
    let step = TREAD_PITCH / TREAD_PHASES as f32;
    ((travel / step).floor() as i64).rem_euclid(TREAD_PHASES as i64) as usize
}

/// Where a part that moves by `motion` and sits at `rest` is in pose `p`.
pub fn place(motion: Motion, rest: &Transform, p: &Pose) -> Transform {
    match motion {
        Motion::Still | Motion::Tread => *rest,
        Motion::Spin { pivot, rate } if p.unit || p.working => {
            turn(rest, pivot, Quat::from_rotation_y((p.t * rate).rem_euclid(TAU)))
        }
        Motion::Spin { .. } => *rest,
        Motion::Prop { pivot, rate } => turn(rest, pivot, Quat::from_rotation_z((p.t * rate).rem_euclid(TAU))),
        Motion::Slew { pivot, swing, rate } => turn(rest, pivot, Quat::from_rotation_y(swing * (p.t * rate).sin())),
        Motion::Turret(pivot) => turn(rest, pivot, Quat::from_rotation_y(p.turret)),
        Motion::Barrel { pivot, trunnion } => {
            // Back along the bore, then laid about the trunnion, then turned with the turret.
            let back = Transform { translation: rest.translation - Vec3::Z * run_back(p, trunnion.x), ..*rest };
            let laid = turn(&back, trunnion, Quat::from_rotation_x(-p.elevation));
            turn(&laid, pivot, Quat::from_rotation_y(p.turret))
        }
        Motion::Rotary { hub, mount } => {
            let spun = turn(rest, hub, Quat::from_rotation_z(p.spun));
            match mount {
                Some((pivot, trunnion)) => place(Motion::Barrel { pivot, trunnion }, &spun, p),
                None => spun,
            }
        }
        Motion::Flag { pole, k, len } => flag(rest, pole, k, len, p),
        Motion::Wheel(radius) => {
            Transform { rotation: Quat::from_rotation_x((p.travel / radius).rem_euclid(TAU)) * rest.rotation, ..*rest }
        }
        Motion::Soldier { k, feet, hip, limb } => soldier(rest, k, feet, hip, limb, p),
        Motion::Haul(gear) => haul(rest, gear, p),
    }
}

/// Part `gear` of a load and its lifting gear (`haul.rs`).
fn haul(rest: &Transform, gear: Gear, p: &Pose) -> Transform {
    let h = &p.haul;
    let gone = Transform { scale: Vec3::ZERO, ..*rest };
    let swing = Quat::from_rotation_y(h.swing);
    // Where the line runs down from, and how far off that the hook is: it swings a little.
    let top = |r: Rig| match r.foot {
        Some(foot) => foot + swing * (r.top - foot - Vec3::Z * h.reach),
        None => r.top,
    };
    let sway = 0.035 * h.drop;
    let down = Vec3::new(sway * (p.t * 2.1).sin(), -h.drop, sway * (p.t * 1.7).cos());
    let hanging = |r: Rig| Transform {
        translation: top(r) + swing * (rest.translation - r.top) + down,
        rotation: swing * rest.rotation,
        scale: rest.scale,
    };
    // Shares are whole numbers of things but for rounding.
    let there = |k: u8, of: u8| h.full * of as f32 > k as f32 + 0.01;
    match gear {
        Gear::Load { k, of } if there(k, of) => *rest,
        Gear::Slung { k, of, .. } if there(k, of) => {
            Transform { translation: rest.translation + if h.whole { down } else { Vec3::ZERO }, ..*rest }
        }
        Gear::Slung { k, of, rig } if h.hung && (k == 0 || there(k - 1, of)) => {
            // It comes up under the middle, no further than its place, and slides over to that.
            let low = Vec3::new(rest.translation.x, rig.top.y - SLING, rig.top.z) + down;
            let low = low.with_y(low.y.min(rest.translation.y));
            Transform { translation: low.lerp(rest.translation, h.stow), ..*rest }
        }
        Gear::Load { .. } | Gear::Slung { .. } => gone,
        Gear::Line(r) => {
            let (from, long) = (top(r), rest.scale.y);
            let to = from + down - Vec3::Y * long;
            let run = to - from;
            Transform {
                translation: from + run / 2.0,
                rotation: Quat::from_rotation_arc(Vec3::NEG_Y, run.normalize_or(Vec3::NEG_Y)),
                scale: rest.scale.with_y(run.length()),
            }
        }
        Gear::Hook(r) => hanging(r),
        Gear::Held(r) if h.hung => hanging(r),
        Gear::Held(_) => gone,
        Gear::Boom(r) => turn(rest, r.foot.unwrap_or(r.top), swing),
        Gear::Slide(r) => {
            let long = rest.scale.z;
            let out = Transform {
                translation: rest.translation - Vec3::Z * h.reach / 2.0,
                scale: rest.scale.with_z(long + h.reach),
                ..*rest
            };
            turn(&out, r.foot.unwrap_or(r.top), swing)
        }
    }
}

/// How far below the top of its line, reeled in, the middle of what hangs on the lifter's hook is.
pub const SLING: f32 = 0.7;

/// `tf` turned by `q` about `pivot`. No turn leaves it exactly as it is, so a part at rest
/// keeps its rest transform to the bit and `pose_parts` doesn't touch it.
fn turn(tf: &Transform, pivot: Vec3, q: Quat) -> Transform {
    if q == Quat::IDENTITY {
        return *tf;
    }
    Transform { translation: pivot + q * (tf.translation - pivot), rotation: q * tf.rotation, scale: tf.scale }
}

/// Segment `k` of a flag on a pole through `pole`, each segment `len` long: a chain from the
/// pole streaming downwind (`Pose::wind`), every joint swinging a little further than the one
/// before it in a wave that runs out to the fly, faster and wider in a gust; in a lull the
/// cloth sags toward the pole.
fn flag(rest: &Transform, pole: Vec3, k: u8, len: f32, p: &Pose) -> Transform {
    // Radians the wave has run: 4 a second in a lull, 9 in a full gust.
    let run = 4.0 * p.t + 5.0 * p.blown;
    let swing = 0.12 + 0.22 * p.gust;
    let sag = Quat::from_rotation_z(-(1.0 - p.gust) * 0.7);
    let joint = |j: u8| {
        let yaw = p.wind + swing * (j as f32 + 1.0) * (run - j as f32 * 0.9).sin();
        Quat::from_rotation_y(yaw) * sag
    };
    let start = (0..k).fold(pole, |at, j| at + joint(j) * Vec3::X * len);
    let q = joint(k);
    Transform { translation: start + q * Vec3::X * (len / 2.0), rotation: q * rest.rotation, scale: rest.scale }
}

/// How far back a barrel is whose trunnion is `x` to the side.
fn run_back(p: &Pose, x: f32) -> f32 {
    let fired = match p.twin {
        // What twin cannon share stays where it is.
        Some(_) if x == 0.0 => return 0.0,
        Some(sides) => sides[(x < 0.0) as usize],
        None => p.fired,
    };
    if !p.cannon {
        KICK * kick(fired)
    } else if fired < 0.0 {
        0.0
    } else {
        RECOIL * (1.0 - fired / RECOIL_SECS).max(0.0)
    }
}

/// Leans every hull as its springs have it, and holds a lifter over its dock.
pub fn rock_hulls(
    fixed: Res<Time<Fixed>>,
    roots: Query<(&Drive, &Children)>,
    mut hulls: Query<&mut Transform, With<crate::view::Body>>,
) {
    for (d, children) in &roots {
        for &c in children {
            if let Ok(mut tf) = hulls.get_mut(c) {
                let lean = d.rock.lean(fixed.overstep_fraction());
                if tf.rotation != lean {
                    tf.rotation = lean;
                }
                if tf.translation != d.berth {
                    tf.translation = d.berth;
                }
            }
        }
    }
}

/// How far back a gun is, as a share of `KICK`, `s` seconds after it fired: all the way at
/// once, then running out again.
fn kick(s: f32) -> f32 {
    if s < 0.0 { 0.0 } else { (1.0 - s / KICK_SECS).max(0.0).powi(2) }
}

/// Soldier `k`'s part `limb`: walking, legs swing from the hip and the body bobs and leans
/// into the stride; standing, the body shifts its weight a little; attacking, the rifle comes
/// up to the shoulder, kicks as it fires, and the whole soldier faces the target. His squad
/// mates step and sway out of time with him.
fn soldier(rest: &Transform, k: u8, feet: Vec3, hip: f32, limb: Limb, p: &Pose) -> Transform {
    let t = p.t + k as f32 * 0.37;
    if k > 0 && k >= CROWD - p.fallen {
        return Transform { scale: Vec3::ZERO, ..*rest };
    }
    let shown = match limb {
        Limb::Arms(_) => !p.haul.hands,
        Limb::Hold(_) => p.haul.hands,
        Limb::Parcel(_) => p.haul.boxed,
        _ => true,
    };
    if !shown {
        return Transform { scale: Vec3::ZERO, ..*rest };
    }
    let leg = matches!(limb, Limb::LeftLeg | Limb::RightLeg);
    let mut tf = *rest;
    if let Limb::Hold(shoulder) | Limb::Parcel(shoulder) = limb {
        // Down to the ground in front of him as he bends, the rest is his back's.
        tf = turn(&tf, feet + Vec3::Y * shoulder, Quat::from_rotation_x(p.haul.stoop * 0.35));
    }
    if !leg && p.haul.stoop > 0.0 {
        tf = turn(&tf, feet + Vec3::Y * hip, Quat::from_rotation_x(p.haul.stoop * STOOP));
    }
    // Longer legs take longer steps.
    let stride = TAU * t * p.pace / (STRIDE * hip / SOLDIER_HIP);
    if let Limb::Arms(shoulder) = limb {
        if p.aiming {
            tf.translation -= Vec3::Z * 0.4 * KICK * kick(p.fired);
        } else {
            tf = turn(&tf, feet + Vec3::Y * shoulder, Quat::from_rotation_x(LOWERED));
        }
    }
    if p.prone {
        // Along the ground on his belly, a leg drawn up and an arm out in turn, the gun ahead.
        let reach = 0.16 * stride.sin();
        match limb {
            Limb::LeftLeg | Limb::RightLeg => {
                let side = if limb == Limb::LeftLeg { 1.0 } else { -1.0 };
                let hip = Vec3::new(rest.translation.x, feet.y + hip, rest.translation.z);
                tf = turn(rest, hip, Quat::from_rotation_z(side * (0.12 + reach)));
            }
            Limb::Arms(shoulder) => {
                tf = turn(rest, feet + Vec3::Y * shoulder, Quat::from_rotation_x(-LYING + 0.1));
                tf.translation.y += reach * 0.5;
            }
            _ => tf = *rest,
        }
        tf = turn(&tf, feet, Quat::from_rotation_x(LYING));
        tf.translation += Vec3::new(0.0, 0.3, -hip);
        return tf;
    }
    if p.pace > 0.0 {
        if leg {
            let side = if limb == Limb::LeftLeg { 1.0 } else { -1.0 };
            let hip = Vec3::new(rest.translation.x, feet.y + hip, rest.translation.z);
            tf = turn(&tf, hip, Quat::from_rotation_x(side * LEG_SWING * stride.sin()));
        } else {
            // Up at each footfall's push, twice a stride, leaning into the walk.
            tf.translation.y += 0.07 * (0.5 - 0.5 * (2.0 * stride).cos());
            tf = turn(&tf, feet + Vec3::Y * hip, Quat::from_rotation_x(0.12));
        }
    } else if !leg {
        let sway = 0.035 * (t * 1.1).sin();
        tf = turn(&tf, feet, Quat::from_rotation_z(sway));
        tf.translation.y += 0.015 * (t * 2.3).sin();
    }
    if p.aiming {
        let gun = match limb {
            Limb::Launcher => Some(Vec3::ZERO),
            _ => None,
        };
        if let Some(up) = gun {
            tf.translation += up - Vec3::Z * 0.4 * KICK * kick(p.fired);
        }
    }
    tf
}

/// A soldier's part where he fell: it tips over about his feet from `since` (sim seconds), lies
/// there, then sinks into the ground over the last `rig::SINK_SECS` of `rig::BODY_SECS` and goes,
/// as the alpha's bodies do.
#[derive(Component)]
pub struct Fallen {
    since: f32,
    rest: Transform,
    feet: Vec3,
    axis: Vec3,
    /// Run over: down at once, and flatter than he was.
    crushed: bool,
}

/// How long one run over takes to fall, and how thick he still is.
const CRUSH_SECS: f32 = 0.12;
const CRUSHED: f32 = 0.35;

/// Leaves the parts of each soldier who went out of the sim in plain sight (a soldier leaves
/// it by dying, or when his side is out) where he stood, taken off the root `view.rs` is about
/// to despawn, to fall over (`lay_bodies`). Bodies are decoration, like wrecks.
#[allow(clippy::type_complexity)]
pub fn leave_bodies(
    mut commands: Commands,
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    hits: Res<crate::sim::Hits>,
    parts: Query<(Entity, &Moving, &Transform, &GlobalTransform, &InheritedVisibility)>,
    roots: Query<(&SimRef, &Drive)>,
) {
    let now = crate::rig::sim_seconds(&sim, &fixed);
    for (e, m, local, global, visible) in &parts {
        let Motion::Soldier { k, feet, .. } = m.motion else { continue };
        let Ok((r, d)) = roots.get(m.owner) else { continue };
        if sim.world.entity(r.0).is_some() || sim.remembers(r.0) || !visible.get() || local.scale == Vec3::ZERO {
            continue;
        }
        let crushed = hits.0.iter().any(|s| matches!(s, crate::sim::Shot::RunOver { man, .. } if *man == r.0));
        // The model's frame in the world: the part's global placement without its own.
        let model = global.affine() * local.compute_affine().inverse();
        // Each falls his own way, mostly backwards, by his place in the squad and his squad's
        // phase.
        let a = std::f32::consts::PI + (k as f32 - 1.0) * 0.8 + (d.phase.fract() - 0.5) * 0.6;
        let away = model.transform_vector3(Vec3::new(a.sin(), 0.0, a.cos())).with_y(0.0).normalize_or(Vec3::NEG_Z);
        commands.entity(e).remove::<(ChildOf, Moving)>().insert((
            crate::menu::MatchEntity,
            global.compute_transform(),
            Fallen {
                since: now,
                rest: global.compute_transform(),
                feet: model.transform_point3(feet),
                axis: Vec3::Y.cross(away),
                crushed,
            },
        ));
    }
}

/// Tips each fallen soldier's parts over, as a body falls: slowly, then all at once; then they
/// lie, sink and go.
pub fn lay_bodies(
    mut commands: Commands,
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    mut bodies: Query<(Entity, &Fallen, &mut Transform)>,
) {
    let now = crate::rig::sim_seconds(&sim, &fixed);
    for (e, f, mut tf) in &mut bodies {
        let age = now - f.since;
        if !(0.0..crate::rig::BODY_SECS).contains(&age) {
            commands.entity(e).despawn();
            continue;
        }
        let secs = if f.crushed { CRUSH_SECS } else { FALL_SECS };
        let fallen = (age / secs).clamp(0.0, 1.0).powi(2);
        let mut at = turn(&f.rest, f.feet, Quat::from_axis_angle(f.axis, FALL * fallen));
        if f.crushed {
            // What was his front to his back is up and down now.
            at.scale.z *= 1.0 - (1.0 - CRUSHED) * fallen;
        }
        let sunk = ((age - (crate::rig::BODY_SECS - crate::rig::SINK_SECS)) / crate::rig::SINK_SECS).clamp(0.0, 1.0);
        at.translation.y -= sunk * 1.2;
        tf.set_if_neq(at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Part;

    /// Every part of every model, at rest transform.
    fn all_parts() -> Vec<Part> {
        let mut out = Vec::new();
        for def in g2_rules::rules().defs {
            out.extend(crate::models::parts_for(def));
            out.extend(crate::models::scaffold(def.radius.to_f32() * 1.75, 7.0));
        }
        out
    }

    /// A unit that stands, has driven nowhere, has no target and hasn't fired holds its rest
    /// pose: legs, wheels, treads, turrets, barrels, all of it; only a soldier's weight shift
    /// moves him, never his legs. Its rotors still turn; an idle building's fans, dish and
    /// pumpjack don't. A walking soldier swings his legs from the hip, opposite ways.
    #[test]
    fn a_standing_unit_holds_its_rest_pose() {
        let still = Pose { t: 12.3, fired: 1e3, unit: true, ..Pose::default() };
        let idle = Pose { unit: false, ..still };
        for p in all_parts() {
            let rest = p.transform();
            let at = place(p.motion, &rest, &still);
            match p.motion {
                Motion::Spin { .. } => assert_eq!(place(p.motion, &rest, &idle), rest, "{p:?} turns idle"),
                Motion::Prop { .. } | Motion::Slew { .. } | Motion::Flag { .. } => {}
                Motion::Soldier { limb: Limb::Body | Limb::Launcher, .. } => {
                    // The shift is a small lean about the feet, so a taller figure (a hero)
                    // moves its head further: the limit is a soldier's, scaled by height.
                    let tall = (rest.translation.y / 1.4).max(1.0);
                    assert!((at.translation - rest.translation).length() < 0.06 * tall, "{p:?} shifts too far: {at:?}");
                }
                Motion::Soldier { limb: Limb::Arms(_), .. } => {
                    // Down while he stands, and as modelled while he takes aim.
                    assert!(at.rotation.angle_between(rest.rotation) > 0.5, "{p:?} is held up: {at:?}");
                    let aimed = place(p.motion, &rest, &Pose { aiming: true, ..still });
                    let off = (aimed.translation - rest.translation).length();
                    assert!(off < 0.09 && aimed.rotation.angle_between(rest.rotation) < 0.06, "{p:?}: {aimed:?}");
                }
                // It has nothing with it, but would show it in its place.
                Motion::Soldier { limb: Limb::Hold(_) | Limb::Parcel(_), .. }
                | Motion::Haul(Gear::Load { .. } | Gear::Slung { .. } | Gear::Held(_)) => {
                    assert_eq!(at.scale, Vec3::ZERO, "{p:?} shows")
                }
                Motion::Haul(_) => {
                    let off = at.translation.distance(rest.translation);
                    assert!(off < 1e-3 && at.rotation.angle_between(rest.rotation) < 1e-3, "{p:?} moves: {at:?}");
                }
                _ => assert_eq!(at, rest, "{p:?} moves standing"),
            }
        }
        let walk = Pose { pace: 2.0, ..still };
        let legs: Vec<f32> = all_parts()
            .into_iter()
            .filter_map(|p| match p.motion {
                Motion::Soldier { limb: Limb::LeftLeg | Limb::RightLeg, .. } => {
                    Some(place(p.motion, &p.transform(), &walk).rotation.to_euler(EulerRot::XYZ).0)
                }
                _ => None,
            })
            .collect();
        assert!(legs.chunks(2).all(|pair| pair[0] * pair[1] < 0.0), "legs swing opposite ways: {legs:?}");
    }

    /// The tread under a tank that hasn't moved is on its first phase, and it steps on with the
    /// distance driven: one phase per `TREAD_PITCH / TREAD_PHASES`, so twice the speed runs it
    /// twice as fast, backwards when backing up. A wheel turns by the distance over its radius,
    /// its top going forward.
    #[test]
    fn treads_and_wheels_run_with_the_distance_driven() {
        let step = TREAD_PITCH / TREAD_PHASES as f32;
        assert_eq!(tread_phase(0.0), 0);
        assert_eq!(tread_phase(step * 1.5), 1);
        assert_eq!(tread_phase(step * 3.5), 3, "three times the distance, three times the run");
        assert_eq!(tread_phase(-step * 0.5), TREAD_PHASES - 1, "backing up runs it back");
        assert_eq!(tread_phase(TREAD_PITCH + step * 0.5), 0, "one link on, the same look");
        let wheel =
            crate::models::parts_for(g2_rules::rules().defs.iter().find(|d| d.name == "GLA Technical").unwrap())
                .into_iter()
                .find(|p| matches!(p.motion, Motion::Wheel(_)))
                .unwrap();
        let Motion::Wheel(radius) = wheel.motion else { unreachable!() };
        let rest = wheel.transform();
        let pose = |travel: f32| Pose { travel, ..Pose::default() };
        assert_eq!(place(wheel.motion, &rest, &pose(0.0)), rest);
        // A quarter turn forward: the wheel's top point is now at its front.
        let top = |tf: Transform| tf.rotation * (rest.rotation.inverse() * Vec3::Y);
        let quarter = top(place(wheel.motion, &rest, &pose(radius * std::f32::consts::FRAC_PI_2)));
        assert!(quarter.z > 0.99, "rolled forward: {quarter:?}");
        let back = top(place(wheel.motion, &rest, &pose(-radius * std::f32::consts::FRAC_PI_2)));
        assert!(back.z < -0.99, "rolled back: {back:?}");
    }

    /// A shell's gun points the way its shell leaves, whatever the range, and never past the
    /// steepest it can go; a direct-fire gun lays along the line to its target, about level on
    /// flat ground.
    #[test]
    fn a_gun_points_where_its_shell_goes() {
        let rules = g2_rules::rules();
        let mut guns = 0;
        for def in rules.defs.iter() {
            let Some(w) = def.weapon_for(true).filter(|w| w.shell.is_some_and(|s| s.arc.is_some())) else { continue };
            let arc = w.shell.unwrap().arc.unwrap();
            let near = w.min_range.to_f32().max(4.0);
            for k in 0..=10 {
                let run = near + (w.range.to_f32() - near) * k as f32 / 10.0;
                let e = elevation(run, 0.0, w);
                let first = arc.heights[0].to_f32() / (run * arc.percent[0] as f32 / 100.0);
                assert!((0.3..=MAX_ELEVATION).contains(&e), "{}: {e} at {run}", def.name);
                assert!((e - first.atan().min(MAX_ELEVATION)).abs() < 0.01, "{}: {e} at {run}", def.name);
            }
            guns += 1;
        }
        assert!(guns >= 4, "the howitzer, Thunderfist, Sunstorm and rocket artillery: {guns}");
        let tank = rules.def(rules.find("EU Aegis Tank").unwrap()).weapon().unwrap();
        assert!(elevation(40.0, 0.0, tank) < 0.05, "a tank's gun about level");
        assert!(elevation(20.0, 16.5, tank) > 0.6, "raised at a helicopter overhead");
        assert_eq!(elevation(30.0, -20.0, tank), 0.0, "never below level");
    }

    /// A tank's shot rocks its hull back off the target, nose up when it fires ahead, never past
    /// its springs' limit, and it comes to rest level again; so does every vehicle's.
    #[test]
    fn a_shot_rocks_the_hull_and_it_settles() {
        let mut rocked = 0;
        for def in g2_rules::rules().defs {
            let Some(s) = springs(def) else { continue };
            for push in [Vec2::X, Vec2::Y, -Vec2::X] {
                let mut r = Rock { rate: push * 5f32.to_radians(), ..Rock::default() };
                r.step(&s);
                let tip = r.at.dot(push);
                assert!(tip > 0.01 && tip <= s.limit + 1e-6, "{}: {tip}", def.name);
                for _ in 0..600 {
                    r.step(&s);
                    assert!(r.at.abs().max_element() <= s.limit + 1e-6, "{}", def.name);
                }
                assert_eq!(r.at, Vec2::ZERO, "{} never settles", def.name);
            }
            rocked += 1;
        }
        assert!(rocked >= 15, "{rocked}");
        let ahead = Rock { at: Vec2::X * 0.05, was: Vec2::X * 0.05, ..Rock::default() };
        assert!((ahead.lean(1.0) * Vec3::Z).y > 0.0, "nose up");
        let right = Rock { at: Vec2::Y * 0.05, was: Vec2::Y * 0.05, ..Rock::default() };
        assert!((right.lean(1.0) * Vec3::X).y > 0.0, "the side it fires to comes up");
    }

    /// A laid barrel pitches up about its breech, its muzzle rising by its length times the
    /// sine of the elevation, and still turns with the turret; firing kicks it back along its
    /// bore. The breech stays where it was.
    #[test]
    fn a_laid_barrel_pitches_about_its_breech() {
        let (pivot, trunnion, len) = (Vec3::new(0.0, 1.5, -1.0), Vec3::new(0.0, 2.0, -0.5), 3.0);
        let motion = Motion::Barrel { pivot, trunnion };
        let rest = Transform::from_translation(trunnion + Vec3::Z * len / 2.0);
        let laid = Pose { elevation: 0.8, fired: 1e3, ..Pose::default() };
        let at = place(motion, &rest, &laid);
        let muzzle = |tf: Transform| tf.translation + tf.rotation * Vec3::Z * len / 2.0;
        let breech = |tf: Transform| tf.translation - tf.rotation * Vec3::Z * len / 2.0;
        assert!((muzzle(at).y - muzzle(rest).y - len * 0.8f32.sin()).abs() < 1e-3);
        assert!(breech(at).distance(trunnion) < 1e-3, "{} vs {trunnion}", breech(at));
        let fired = place(motion, &rest, &Pose { fired: 0.0, ..laid });
        let back = at.translation - fired.translation;
        assert!((back.length() - KICK).abs() < 1e-3 && back.y > 0.0, "kicked back along the bore: {back}");
        let run = |fired: f32| {
            place(motion, &rest, &Pose { fired, cannon: true, ..laid }).translation.distance(at.translation)
        };
        assert!(
            (run(0.0) - RECOIL).abs() < 1e-3 && run(0.7) > 0.3 && run(RECOIL_SECS) < 1e-3,
            "a cannon's runs out slowly"
        );
    }

    /// Of twin cannon only the one that fired runs back, and rotary barrels turn about their own
    /// middle, wherever the gun points.
    #[test]
    fn twin_guns_move_by_themselves() {
        let pivot = Vec3::new(0.0, 1.5, 0.0);
        let rest = |x: f32| Transform::from_xyz(x, 2.0, 2.0);
        let p = Pose { cannon: true, twin: Some([0.0, 1e3]), ..Pose::default() };
        let back = |x: f32| {
            let motion = Motion::Barrel { pivot, trunnion: Vec3::new(x, 2.0, 0.5) };
            rest(x).translation.distance(place(motion, &rest(x), &p).translation)
        };
        assert!((back(0.4) - RECOIL).abs() < 1e-3 && back(-0.4) == 0.0 && back(0.0) == 0.0);
        let hub = Vec3::new(1.0, 2.0, 0.0);
        let motion = Motion::Rotary { hub, mount: Some((pivot, Vec3::new(0.0, 2.0, 0.5))) };
        let p = Pose { turret: 1.0, elevation: 0.3, spun: 0.0, fired: 1e3, ..Pose::default() };
        let still = place(motion, &rest(1.0), &p);
        let spun = place(motion, &rest(1.0), &Pose { spun: 2.0, ..p });
        assert!(still.translation.distance(spun.translation) < 1e-3);
        assert!((still.rotation * Vec3::Z).distance(spun.rotation * Vec3::Z) < 1e-3);
        assert!((still.rotation * Vec3::X).angle_between(spun.rotation * Vec3::X) > 1.9);
    }

    /// A sculpted gun turns about a point in its rear half, so that laying it
    /// raises the muzzle and doesn't drop the breech through the deck.
    #[test]
    fn a_sculpted_gun_pivots_near_its_breech() {
        let mut guns: Vec<(crate::models::Prim, Vec3, f32, f32)> = Vec::new();
        for p in crate::sculpt::all_parts() {
            let (Motion::Barrel { trunnion, .. } | Motion::Rotary { mount: Some((_, trunnion)), .. }) = p.motion else {
                continue;
            };
            // Twin cannon and what they share lie on one axis.
            let trunnion = trunnion.with_x(0.0);
            let (back, front) = (p.at.z - p.size.z / 2.0, p.at.z + p.size.z / 2.0);
            match guns.last_mut().filter(|g| g.1 == trunnion) {
                Some(g) => (g.2, g.3) = (g.2.min(back), g.3.max(front)),
                None => guns.push((p.prim, trunnion, back, front)),
            }
        }
        assert!(guns.len() >= 10, "{} guns", guns.len());
        for (prim, trunnion, back, front) in guns {
            let along = (trunnion.z - back) / (front - back);
            assert!((-0.2..0.5).contains(&along), "{prim:?} turns {along} of the way along");
        }
    }

    /// A flag's segments join end to end from the pole and fly downwind, out toward where the
    /// wind blows; they move from one moment to the next, and the same moment gives the same
    /// cloth.
    #[test]
    fn flags_fly_downwind_in_one_piece() {
        let def = g2_rules::rules().defs.iter().find(|d| d.name == "EU Barracks").unwrap();
        let parts = crate::models::parts_for(def);
        let cloth: Vec<&Part> = parts.iter().filter(|p| matches!(p.motion, Motion::Flag { .. })).collect();
        assert!(cloth.len() >= 4, "the yard flag and the masts' are cloth strips");
        for wind in [0.0, 1.0, -2.5] {
            let p = Pose { t: 7.0, wind, gust: 0.8, ..Pose::default() };
            let mut end: Option<Vec3> = None;
            let first = cloth[0].motion;
            let same_pole = |c: &&&Part| matches!((c.motion, first), (Motion::Flag { pole: a, .. }, Motion::Flag { pole: b, .. }) if a == b);
            for part in cloth.iter().filter(same_pole) {
                let Motion::Flag { pole, k, len } = part.motion else { unreachable!() };
                let tf = place(part.motion, &part.transform(), &p);
                let dir = tf.rotation * Vec3::X;
                let start = tf.translation - dir * len / 2.0;
                assert!(start.distance(end.unwrap_or(pole)) < 1e-3, "segment {k} joins the last");
                end = Some(tf.translation + dir * len / 2.0);
                let downwind = Vec3::new(wind.cos(), 0.0, -wind.sin());
                assert!(dir.with_y(0.0).normalize().dot(downwind) > 0.5, "segment {k} flies downwind: {dir}");
            }
            assert!(end.is_some());
        }
        let flag = cloth[cloth.len() - 1];
        let at = |t: f32| place(flag.motion, &flag.transform(), &Pose { t, gust: 0.5, ..Pose::default() });
        assert_ne!(at(1.0), at(1.3), "it waves");
        assert_eq!(at(1.0), at(1.0));
    }

    /// A flag waves no faster an hour into the match than at its start, as gusts come and go.
    #[test]
    fn flags_wave_at_one_speed_all_match() {
        let motion = Motion::Flag { pole: Vec3::ZERO, k: 0, len: 1.0 };
        let at = |t: f32| {
            let p = Pose { t, gust: crate::fx::gust(t), blown: crate::fx::blown(t), ..Pose::default() };
            place(motion, &Transform::IDENTITY, &p).rotation
        };
        // The most the cloth turns in a 60th of a second, over a minute from `from`.
        let fastest = |from: f32| {
            (0..3600)
                .map(|i| from + i as f32 / 60.0)
                .map(|t| at(t).angle_between(at(t + 1.0 / 60.0)))
                .fold(0.0, f32::max)
        };
        for from in [0.0, 600.0, 3600.0] {
            let turn = fastest(from);
            // 9 radians a second on a swing of 0.34, and a little for the sag.
            assert!((0.01..0.07).contains(&turn), "{turn} radians a frame from {from} s");
        }
    }

    /// The mirror of a match at one tick shows every moving part in the same place however
    /// many frames were drawn before it, and a tick later, with the sim stepped, the parts of
    /// running fans and walking squads have moved. Poses come from the tick, not from frames.
    #[test]
    fn poses_come_from_the_tick_not_from_frames_drawn() {
        use crate::sim::{Hits, Previous};
        use g2_sim::{Faction, PlayerSetup};
        let make = |frames: usize| {
            let players = Sim::players([Faction::Eu, Faction::Gla], false).map(|p| PlayerSetup { ai: None, ..p });
            let mut sim = Sim::new(g2_rules::crater_ridge(), None, 1, players);
            sim.fog = false;
            sim.speed = 0;
            for _ in 0..30 {
                sim.world.step();
            }
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>()
                .init_asset::<Image>()
                .insert_resource(sim)
                .init_resource::<Previous>()
                .init_resource::<Hits>()
                .add_plugins(crate::view::ViewPlugin);
            for _ in 0..frames {
                app.update();
            }
            app
        };
        let poses = |app: &mut App| {
            let mut out: Vec<(EntityId, [f32; 7])> = app
                .world_mut()
                .query::<(&Moving, &Transform)>()
                .iter(app.world())
                .map(|(m, tf)| (m.owner, tf))
                .collect::<Vec<_>>()
                .into_iter()
                .map(|(owner, tf)| {
                    let id = app.world().get::<SimRef>(owner).unwrap().0;
                    let (t, r) = (tf.translation, tf.rotation);
                    (id, [t.x, t.y, t.z, r.x, r.y, r.z, r.w])
                })
                .collect();
            out.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.partial_cmp(&b.1).unwrap()));
            out
        };
        let (mut once, mut often) = (make(2), make(9));
        let first = poses(&mut once);
        assert!(!first.is_empty(), "the starting forces have moving parts");
        assert_eq!(first, poses(&mut often), "the same tick, the same poses");
        once.world_mut().resource_mut::<Sim>().world.step();
        once.update();
        assert_ne!(first, poses(&mut once), "a tick later, something has moved");
    }
}
