//! Classic RTS camera: a pivot on the ground, viewed from a fixed pitch, driven the way
//! OpenRA's viewport is (`Viewport.cs`, `ViewportControllerWidget.cs`) under the player's
//! settings (`settings.rs`). WASD/arrows or the screen edge pan; so does dragging with the pan
//! button, per Pan Behaviour. The wheel zooms toward the cursor (with the zoom modifier held),
//! `]` and `[` zoom in and out, `.` toggles between the default and the closest view; Q/E
//! rotate.

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::keys::Action;
use crate::settings::{Pan, Settings};
use crate::sim::Sim;

#[derive(Component)]
pub struct RtsCamera {
    pub pivot: Vec3,
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
}

impl RtsCamera {
    pub fn transform(&self) -> Transform {
        let offset = Quat::from_euler(EulerRot::YXZ, self.yaw, -self.pitch, 0.0) * Vec3::new(0.0, 0.0, self.distance);
        Transform::from_translation(self.pivot + offset).looking_at(self.pivot, Vec3::Y)
    }

    /// Where the ray through window point `cursor` (logical pixels, in a window of `size`) meets
    /// the pivot's level: the ground around the focus, without marching the terrain.
    fn on_pivot_plane(&self, cursor: Vec2, size: Vec2) -> Option<Vec3> {
        let tf = self.transform();
        let half = (crate::look::FOV_DEGREES.to_radians() / 2.0).tan();
        let ndc = Vec2::new(2.0 * cursor.x / size.x - 1.0, 1.0 - 2.0 * cursor.y / size.y);
        let dir = tf.rotation * Vec3::new(ndc.x * half * size.x / size.y, ndc.y * half, -1.0);
        (dir.y < -1e-4).then(|| tf.translation + dir * ((self.pivot.y - tf.translation.y) / dir.y))
    }

    /// World units per logical pixel at the pivot, in a window `height` pixels tall.
    fn units_per_pixel(&self, height: f32) -> f32 {
        2.0 * self.distance * (crate::look::FOV_DEGREES.to_radians() / 2.0).tan() / height
    }

    /// Moves the view so the ground under window point `from` comes under `to`.
    pub fn drag_ground(&mut self, from: Vec2, to: Vec2, size: Vec2) {
        if let (Some(a), Some(b)) = (self.on_pivot_plane(from, size), self.on_pivot_plane(to, size)) {
            self.pivot += Vec3::new(a.x - b.x, 0.0, a.z - b.z);
        }
    }

    /// Zooms by `ratio` about window point `at`, as far as `control` lets it.
    pub fn pinch(&mut self, ratio: f32, at: Vec2, size: Vec2) {
        self.zoom_to(self.distance * ratio, Some((at, size)));
    }

    /// Moves the camera to `distance`, keeping the ground under `cursor` (if given) in place,
    /// as OpenRA's `AdjustZoom(dz, center)` does.
    fn zoom_to(&mut self, distance: f32, cursor: Option<(Vec2, Vec2)>) {
        let before = cursor.and_then(|(c, size)| self.on_pivot_plane(c, size));
        self.distance = distance;
        let after = cursor.and_then(|(c, size)| self.on_pivot_plane(c, size));
        if let (Some(a), Some(b)) = (before, after) {
            self.pivot += Vec3::new(a.x - b.x, 0.0, a.z - b.z);
        }
    }
}

/// Keyboard and screen-edge panning in camera distances per second at the default Pan Speed
/// (30), so a pan covers the same share of the view at every zoom.
const PAN_SPEED: f32 = 1.2;
/// Logical pixels at the window's rim where edge panning runs at full speed.
const EDGE: f32 = 8.0;
/// How far in from the rim edge panning starts, as a share of the window's shorter side and
/// within these logical pixels. It gathers speed from there to `EDGE`.
const EDGE_REACH: f32 = 0.06;
const EDGE_REACH_PIXELS: (f32, f32) = (32.0, 80.0);
/// A drag with the pan button shorter than this (logical pixels) is a click (OpenRA's
/// `MouseScrollDeadzone`).
pub const PAN_DEADZONE: f32 = 8.0;
/// Joystick panning moves the view by 0.01 × Pan Speed of the drag's length every frame in
/// OpenRA; at 60 frames a second that is 0.6 × Pan Speed of it a second.
const JOYSTICK_RATE: f32 = 0.6;
/// `]` and `[` zoom by this much (OpenRA's zoom keys: `AdjustZoom(±0.25)`).
const KEY_ZOOM: f32 = 0.25;
/// Pixel-unit scrolling (touchpads) counts as one wheel notch per this many pixels.
const PIXELS_PER_NOTCH: f32 = 100.0;

/// Which way, and at what share of full speed, a cursor at `c` in a window of `size` pans the
/// view when panning starts `reach` pixels from the rim.
fn edge_push(c: Vec2, size: Vec2, reach: f32) -> Vec2 {
    let push = |gap: f32| ((reach - gap) / (reach - EDGE).max(1.0)).clamp(0.0, 1.0);
    Vec2::new(push(size.x - c.x) - push(c.x), push(size.y - c.y) - push(c.y))
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PanDrag>()
            .add_systems(
                Update,
                (control, shake, fit_view).chain().run_if(crate::menu::playing).before(crate::input::InputSet),
            )
            .add_systems(Update, lock_cursor.run_if(resource_exists::<Settings>))
            .add_systems(Update, rehome.run_if(crate::menu::scene_start).after(crate::menu::MenuSet));
    }
}

/// The Close battlefield camera's default framing: a command center spans about a fifth of
/// the screen width.
pub const DEFAULT_DISTANCE: f32 = 105.0;

/// The pan button's drag: where it went down, where the cursor was last frame, whether it
/// has moved past the deadzone, and whether a pan ended this frame. `input` leaves a press
/// that panned alone, so dragging with the right button never also orders or deselects.
#[derive(Resource, Default)]
pub struct PanDrag {
    start: Option<Vec2>,
    last: Vec2,
    panning: bool,
    /// The pan button went up this frame at the end of a pan.
    pub ended: bool,
}

pub fn spawn(commands: &mut Commands, pivot: Vec3, distance: f32) {
    let cam = RtsCamera { pivot, distance, yaw: crate::look::YAW, pitch: crate::look::PITCH };
    commands.spawn((crate::look::camera_bundle(), cam.transform(), cam));
}

/// Moves the camera over the local base when a match starts, at the battlefield camera's
/// default view; the camera itself outlives matches.
pub fn rehome(
    sim: Res<Sim>,
    settings: Option<Res<Settings>>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut cam: Query<&mut RtsCamera>,
) {
    let Ok(mut cam) = cam.single_mut() else { return };
    let home = sim.world.entities().find(|e| e.owner == Some(sim.local)).map_or(Vec3::ZERO, |e| sim.to_world(e.pos));
    cam.pivot = home;
    cam.distance = settings.map_or(DEFAULT_DISTANCE, |s| s.camera.distance());
    // The HUD covers the lower part of the screen, on a phone the lower third: the base goes in the
    // middle of what is left, or the first builder starts behind the build tray.
    if let Ok(size) = window.single().map(Window::size) {
        let middle = if size.y < crate::hud::COMPACT { 0.33 } else { 0.36 };
        cam.drag_ground(size / 2.0, Vec2::new(size.x * 0.5, size.y * middle), size);
    }
}

#[allow(clippy::too_many_arguments)]
fn control(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    window: Query<&Window, With<PrimaryWindow>>,
    time: Res<Time>,
    sim: Res<Sim>,
    settings: Res<Settings>,
    panels: crate::hud::Panels,
    mut drag: ResMut<PanDrag>,
    mut q: Query<(&mut RtsCamera, &mut Transform)>,
    mut preset: Local<Option<crate::settings::Battlefield>>,
    touch: Option<Res<crate::touch::Touch>>,
) {
    let Ok((mut cam, mut tf)) = q.single_mut() else { return };
    let dt = time.delta_secs();
    let default = settings.camera.distance();
    let (near, far) = settings.zoom_range();
    // A new battlefield camera starts at its default view, as OpenRA's does.
    if preset.is_some_and(|p| p != settings.camera) {
        cam.distance = default;
    }
    *preset = Some(settings.camera);
    let window = window.single().ok();
    let size = window.map(Window::size);
    let cursor = window.and_then(Window::cursor_position);

    let mut dir = Vec2::ZERO;
    let key = |a, arrow| keys.any_pressed([settings.keys.code(a), arrow]);
    if key(Action::Up, KeyCode::ArrowUp) {
        dir.y -= 1.0;
    }
    if key(Action::Down, KeyCode::ArrowDown) {
        dir.y += 1.0;
    }
    if key(Action::Left, KeyCode::ArrowLeft) {
        dir.x -= 1.0;
    }
    if key(Action::Right, KeyCode::ArrowRight) {
        dir.x += 1.0;
    }
    // The screen edge pans only while the window has focus and no drag is panning.
    let touching = touch.is_some_and(|t| t.active);
    if settings.edge_pan
        && !touching
        && drag.start.is_none()
        && let Some(w) = window.filter(|w| w.focused)
        && let Some(c) = cursor
    {
        // Over the HUD, or while a selection box is drawn, only the rim itself pans: the cursor is
        // there for something else.
        let busy = buttons.pressed(MouseButton::Left) || crate::hud::over_hud(&panels, c);
        let (least, most) = EDGE_REACH_PIXELS;
        let reach = if busy { EDGE } else { (w.size().min_element() * EDGE_REACH).clamp(least, most) };
        dir += edge_push(c, w.size(), reach);
    }
    if keys.pressed(settings.keys.code(Action::TurnLeft)) {
        cam.yaw += 1.5 * dt;
    }
    if keys.pressed(settings.keys.code(Action::TurnRight)) {
        cam.yaw -= 1.5 * dt;
    }
    let pace = settings.pan_speed / 30.0;
    let rot = Quat::from_rotation_y(cam.yaw);
    if dir != Vec2::ZERO {
        let step = dir.clamp_length_max(1.0) * PAN_SPEED * pace * cam.distance * dt;
        cam.pivot += rot * Vec3::new(step.x, 0.0, step.y);
    }

    // Dragging with the pan button. A press on the HUD is the HUD's.
    drag.ended = false;
    let button = settings.pan_button();
    if settings.pan != Pan::Disabled
        && buttons.just_pressed(button)
        && let Some(c) = cursor.filter(|&c| !crate::hud::over_hud(&panels, c))
    {
        *drag = PanDrag { start: Some(c), last: c, panning: false, ended: false };
    }
    if let (Some(start), Some(c), Some(size)) = (drag.start, cursor, size) {
        drag.panning |= start.distance(c) > PAN_DEADZONE;
        if drag.panning {
            match settings.pan {
                Pan::Standard | Pan::Inverted => {
                    if let (Some(a), Some(b)) = (cam.on_pivot_plane(drag.last, size), cam.on_pivot_plane(c, size)) {
                        // Standard: the ground under the cursor follows it, as if grabbed.
                        let d = Vec3::new(a.x - b.x, 0.0, a.z - b.z);
                        cam.pivot += if settings.pan == Pan::Inverted { -d } else { d };
                    }
                }
                Pan::Joystick => {
                    let step = (c - start) * JOYSTICK_RATE * settings.pan_speed * dt * cam.units_per_pixel(size.y);
                    cam.pivot += rot * Vec3::new(step.x, 0.0, step.y);
                }
                Pan::Disabled => {}
            }
        }
        drag.last = c;
    }
    if drag.start.is_some() && !buttons.pressed(button) {
        drag.ended = drag.panning;
        drag.start = None;
        drag.panning = false;
    }

    // Zoom: exponential, so equal steps in and out cancel (OpenRA's `AdjustZoom`).
    if settings.zoom_modifier.held(&keys) && scroll.delta.y != 0.0 {
        let notches = match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / PIXELS_PER_NOTCH,
        };
        let to = (cam.distance / (notches * settings.zoom_speed).exp()).clamp(near, far);
        cam.zoom_to(to, cursor.zip(size));
    }
    for (key, dz) in [(Action::ZoomIn, KEY_ZOOM), (Action::ZoomOut, -KEY_ZOOM)] {
        if keys.just_pressed(settings.keys.code(key)) {
            let to = (cam.distance / dz.exp()).clamp(near, far);
            cam.zoom_to(to, None);
        }
    }
    // `.`: OpenRA's ToggleZoom. Zoomed in or out: back to the default
    // view; at the default view: the closest one.
    if keys.just_pressed(settings.keys.code(Action::ZoomToggle)) {
        let at_default = (cam.distance - default).abs() < 0.01;
        cam.distance = if at_default { near } else { default };
    }
    cam.distance = cam.distance.clamp(near, far);

    let map = &sim.world.map;
    cam.pivot.x = cam.pivot.x.clamp(0.0, map.width.to_f32());
    cam.pivot.z = cam.pivot.z.clamp(0.0, map.height.to_f32());
    // Ride the terrain; eased so panning over a cliff edge doesn't jolt the view.
    let ground = sim.ground_y(cam.pivot.x, cam.pivot.z);
    cam.pivot.y += (ground - cam.pivot.y) * (1.0 - (-8.0 * dt).exp());
    *tf = cam.transform();
}

/// How far big blasts shake the view, world units, and how far from its middle they still do.
///
/// src: Zero Hour's `ShakeIntensity`s in GameData.ini (1, 2.5 and 5 of its units, falling off to
/// nothing at 150; at most 3 at a time) and how its `W3DView` dies them down: to three quarters
/// each frame, to and fro.
pub const SHAKE: [f32; 3] = [0.25, 0.625, 1.25];
const SHAKE_REACH: f32 = 37.5;
const SHAKE_MOST: f32 = 0.75;

/// How hard blasts of strengths and places `jolts` shake a view whose middle is `pivot`.
fn shaken(pivot: Vec3, jolts: impl Iterator<Item = (Vec3, f32)>) -> f32 {
    jolts.map(|(at, k)| k * (1.0 - at.distance(pivot) / SHAKE_REACH).max(0.0)).sum()
}

/// Shakes the view where blasts say so (`fx::Living::jolts`), off where the player holds it.
fn shake(
    time: Res<Time>,
    living: Option<ResMut<crate::fx::Living>>,
    settings: Res<Settings>,
    mut state: Local<(f32, f32)>,
    mut q: Query<(&RtsCamera, &mut Transform)>,
) {
    let (Some(mut living), Ok((cam, mut tf))) = (living, q.single_mut()) else { return };
    let (amp, age) = &mut *state;
    let more = shaken(cam.pivot, living.jolts.drain(..));
    if !settings.shake {
        *amp = 0.0;
        return;
    }
    if more > 0.0 {
        (*amp, *age) = ((*amp + more).min(SHAKE_MOST), 0.0);
    }
    if *amp < 0.01 {
        return;
    }
    let frames = *age * 30.0;
    let off = *amp * 0.75f32.powf(frames) * (frames * std::f32::consts::PI).cos();
    let side = tf.rotation * Vec3::new(0.6, 0.8, 0.0);
    tf.translation += side * off;
    *age += time.delta_secs();
    if frames > 16.0 {
        *amp = 0.0;
    }
}

/// Keeps the haze and the sun's shadow range ahead of the camera as it zooms out
/// (`look::fit_fog`, `look::fit_cascades`). Headless shots run it too, so they match play.
pub fn fit_view(
    cam: Query<&RtsCamera>,
    mut fog: Query<&mut bevy::pbr::DistanceFog, With<RtsCamera>>,
    mut sun: Query<&mut bevy::light::CascadeShadowConfig>,
) {
    let Ok(cam) = cam.single() else { return };
    for mut fog in &mut fog {
        crate::look::fit_fog(cam.distance, &mut fog);
    }
    for mut cascades in &mut sun {
        crate::look::fit_cascades(cam.distance, &mut cascades);
    }
}

/// Lock Mouse to Window: the cursor is confined to the window while the setting is on (macOS
/// can't confine a cursor and leaves it free).
fn lock_cursor(settings: Res<Settings>, mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    let mode = if settings.lock_mouse { CursorGrabMode::Confined } else { CursorGrabMode::None };
    for mut c in &mut cursor {
        if c.grab_mode != mode {
            c.grab_mode = mode;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cam() -> RtsCamera {
        RtsCamera { pivot: Vec3::new(100.0, 0.0, 100.0), distance: 105.0, yaw: 0.3, pitch: crate::look::PITCH }
    }

    /// The screen centre looks at the pivot, and zooming toward a point off-centre keeps the
    /// ground under that point where it was.
    #[test]
    fn zooming_toward_the_cursor_keeps_its_ground() {
        let size = Vec2::new(1280.0, 720.0);
        let c = cam();
        let centre = c.on_pivot_plane(size / 2.0, size).unwrap();
        assert!(centre.distance(c.pivot) < 0.01, "centre ray hits {centre}");
        let mut c = cam();
        let at = Vec2::new(1000.0, 200.0);
        let before = c.on_pivot_plane(at, size).unwrap();
        c.zoom_to(60.0, Some((at, size)));
        let after = c.on_pivot_plane(at, size).unwrap();
        assert!(before.distance(after) < 0.01, "{before} moved to {after}");
        assert!(c.pivot.distance(cam().pivot) > 1.0, "the pivot moved toward the cursor");
    }

    /// A blast shakes the view less the further off it is, and beyond a point not at all.
    #[test]
    fn far_blasts_shake_less() {
        let at = |x: f32| shaken(Vec3::ZERO, [(Vec3::X * x, SHAKE[1])].into_iter());
        assert_eq!(at(0.0), SHAKE[1]);
        assert!(at(20.0) > 0.0 && at(20.0) < at(10.0));
        assert_eq!(at(SHAKE_REACH + 1.0), 0.0);
    }

    /// Drives `control` frame by frame on a 1280 × 720 window over Crater Ridge.
    struct Rig {
        app: App,
    }

    impl Rig {
        fn new(settings: Settings) -> Rig {
            use bevy::time::TimeUpdateStrategy;
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(16)))
                .insert_resource(Sim::new(
                    g2_rules::crater_ridge(),
                    None,
                    1,
                    Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Gla], false),
                ))
                .insert_resource(settings)
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<ButtonInput<MouseButton>>()
                .init_resource::<AccumulatedMouseScroll>()
                .init_resource::<PanDrag>()
                .add_systems(Update, control);
            let mut window = Window { focused: true, ..default() };
            window.resolution.set(1280.0, 720.0);
            window.set_cursor_position(Some(Vec2::new(640.0, 360.0)));
            app.world_mut().spawn((window, PrimaryWindow));
            let distance = app.world().resource::<Settings>().camera.distance();
            app.world_mut().spawn((
                RtsCamera { pivot: Vec3::new(200.0, 0.0, 200.0), distance, yaw: 0.0, pitch: crate::look::PITCH },
                Transform::default(),
            ));
            app.update();
            Rig { app }
        }

        fn cam(&mut self) -> (Vec3, f32) {
            let c = self.app.world_mut().query::<&RtsCamera>().single(self.app.world()).unwrap();
            (c.pivot, c.distance)
        }

        fn cursor(&mut self, at: Vec2) {
            let mut q = self.app.world_mut().query::<&mut Window>();
            q.single_mut(self.app.world_mut()).unwrap().set_cursor_position(Some(at));
        }

        /// One frame; presses and wheel notches last only for it.
        fn frame(&mut self, press: &[MouseButton], release: &[MouseButton], keys: &[KeyCode], notches: f32) {
            let w = self.app.world_mut();
            let mut b = w.resource_mut::<ButtonInput<MouseButton>>();
            b.clear();
            press.iter().for_each(|&p| b.press(p));
            release.iter().for_each(|&r| b.release(r));
            let mut k = w.resource_mut::<ButtonInput<KeyCode>>();
            k.clear();
            k.release_all();
            keys.iter().for_each(|&p| k.press(p));
            *w.resource_mut::<AccumulatedMouseScroll>() =
                AccumulatedMouseScroll { unit: MouseScrollUnit::Line, delta: Vec2::new(0.0, notches) };
            self.app.update();
        }

        /// Drags the pan button from the centre `by` logical pixels over `n` frames, then lets go.
        fn drag(&mut self, by: Vec2, n: usize) -> bool {
            let button = self.app.world().resource::<Settings>().pan_button();
            self.cursor(Vec2::new(640.0, 360.0));
            self.frame(&[button], &[], &[], 0.0);
            for k in 1..=n {
                self.cursor(Vec2::new(640.0, 360.0) + by * k as f32 / n as f32);
                self.frame(&[], &[], &[], 0.0);
            }
            self.frame(&[], &[button], &[], 0.0);
            self.app.world().resource::<PanDrag>().ended
        }
    }

    /// The screen edge pans from well inside the window, faster toward the rim; with the left button
    /// held only the rim does, and off the edge or with the setting off nothing does.
    #[test]
    fn the_screen_edge_pans_faster_toward_the_rim() {
        let moved = |at: Vec2, press: &[MouseButton], edge_pan: bool| {
            let mut rig = Rig::new(Settings { edge_pan, ..Settings::default() });
            let before = rig.cam().0;
            rig.cursor(at);
            rig.frame(press, &[], &[], 0.0);
            rig.cam().0 - before
        };
        let left = |x: f32| -moved(Vec2::new(x, 360.0), &[], true).x;
        assert_eq!(left(60.0), 0.0, "further in than 6% of 720");
        assert!(left(35.0) > 0.0 && left(20.0) > left(35.0) && left(5.0) > left(20.0));
        assert_eq!(left(5.0), left(0.0), "full speed at the rim");
        assert!((moved(Vec2::new(1279.0, 360.0), &[], true).x - left(0.0)).abs() < 1e-3, "right as fast as left");
        let corner = moved(Vec2::ZERO, &[], true);
        assert!((corner.xz().length() - left(0.0)).abs() < 1e-3, "a corner is no faster");
        assert_eq!(moved(Vec2::new(20.0, 360.0), &[MouseButton::Left], true).x, 0.0, "drawing a box");
        assert!(moved(Vec2::new(2.0, 360.0), &[MouseButton::Left], true).x < 0.0, "a box can still reach on");
        assert_eq!(moved(Vec2::new(2.0, 360.0), &[], false).x, 0.0, "switched off");
    }

    /// OpenRA's pan behaviours, through the real system: Standard drags the battlefield with
    /// the cursor, Inverted moves the view the other way, Joystick keeps the view running
    /// toward the cursor while held, Disabled does nothing; a drag inside the deadzone is a
    /// click and pans nothing.
    #[test]
    fn pan_behaviours_move_the_view_as_openra_does() {
        let moved = |pan: Pan, by: Vec2| {
            let mut rig = Rig::new(Settings { pan, edge_pan: false, ..Settings::default() });
            let before = rig.cam().0;
            let ended = rig.drag(by, 10);
            (rig.cam().0 - before, ended)
        };
        let right = Vec2::new(200.0, 0.0);
        let (standard, ended) = moved(Pan::Standard, right);
        assert!(standard.x < -10.0 && ended, "grabbed ground follows the cursor right: view moves left, {standard}");
        let (inverted, _) = moved(Pan::Inverted, right);
        assert!((inverted + standard).length() < 0.5, "inverted mirrors standard: {inverted} vs {standard}");
        let (joystick, _) = moved(Pan::Joystick, right);
        assert!(joystick.x > 1.0, "joystick runs toward the cursor: {joystick}");
        let (none, ended) = moved(Pan::Disabled, right);
        assert_eq!((none, ended), (Vec3::ZERO, false));
        let (click, ended) = moved(Pan::Standard, Vec2::new(PAN_DEADZONE - 2.0, 0.0));
        assert_eq!((click, ended), (Vec3::ZERO, false), "inside the deadzone a press is a click");
    }

    /// The wheel zooms in to half the default view and out to four times the Close one, at the
    /// zoom speed; `]`/`[` step by OpenRA's 0.25 and `.` toggles the default and the closest
    /// view. A held zoom modifier is needed when one is set. Medium and Far start further out and
    /// end at the same view.
    #[test]
    fn zoom_stays_in_range() {
        let mut rig = Rig::new(Settings::default());
        let default = rig.cam().1;
        rig.frame(&[], &[], &[], -100.0);
        assert_eq!(rig.cam().1, default * 4.0, "furthest is four times the default");
        rig.frame(&[], &[], &[KeyCode::Period], 0.0);
        assert_eq!(rig.cam().1, default, "back to the default view");
        rig.frame(&[], &[], &[], 1.0);
        assert!((rig.cam().1 - default / 0.04f32.exp()).abs() < 1e-3, "one notch at 0.04: {}", rig.cam().1);
        rig.frame(&[], &[], &[], 100.0);
        assert_eq!(rig.cam().1, default / 2.0, "closest is half the default");
        rig.frame(&[], &[], &[KeyCode::Period], 0.0);
        assert_eq!(rig.cam().1, default, "toggle back to the default view");
        rig.frame(&[], &[], &[KeyCode::Period], 0.0);
        assert_eq!(rig.cam().1, default / 2.0, "toggle to the closest view");
        rig.frame(&[], &[], &[KeyCode::BracketLeft], 0.0);
        assert!((rig.cam().1 - default / 2.0 * 0.25f32.exp()).abs() < 1e-3, "[ zooms out by 0.25");

        let mut ctrl = Rig::new(Settings { zoom_modifier: crate::settings::Modifier::Ctrl, ..Settings::default() });
        ctrl.frame(&[], &[], &[], 3.0);
        assert_eq!(ctrl.cam().1, default, "the wheel alone doesn't zoom with a modifier set");
        ctrl.frame(&[], &[], &[KeyCode::ControlLeft], 3.0);
        assert!(ctrl.cam().1 < default, "it does with the modifier held");

        for (camera, k) in [(crate::settings::Battlefield::Medium, 1.4), (crate::settings::Battlefield::Far, 2.0)] {
            let mut rig = Rig::new(Settings { camera, ..Settings::default() });
            assert_eq!(rig.cam().1, default * k);
            rig.frame(&[], &[], &[], -100.0);
            assert_eq!(rig.cam().1, default * 4.0);
        }
    }
}
