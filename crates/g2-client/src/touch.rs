//! Playing with fingers, as mobile strategy games do.
//!
//! - A tap selects one of ours, else orders the selection there (the Classic scheme's left
//!   click); a double tap selects every one of the kind on screen.
//! - One finger dragged holds the ground and pans; held still first, it draws the selection band.
//! - Two fingers pan and pinch to zoom.
//! - While a building is placed or a power aimed, the finger carries it and lifting it sets it
//!   down; two fingers together pan instead. A second finger beside the one that carries a building
//!   shows which way that is to face, as dragging the mouse does, and the tray's Turn turns it an
//!   eighth, under a thumb while the other hand carries.
//! - On the HUD and in menus a tap is a click (on the nearest button, if it just misses one),
//!   and holding a build-grid cell is the right click that cancels one.
//! - A tray of buttons stands in for the keys: whatever the selection can do now.
//!
//! Gestures become the cursor, mouse buttons and keys every other system reads, ahead of the
//! frame's UI focus pass, so there is one set of rules for clicks. The first touch turns touch
//! mode on (`Touch::active`), a moving mouse turns it off.

use std::collections::VecDeque;

use bevy::input::InputSystems;
use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::ui::{UiGlobalTransform, UiSystems};
use bevy::window::{CursorMoved, PrimaryWindow};

use crate::camera::RtsCamera;
use crate::hud::HudPanel;
use crate::input::{Placement, PowerAim, Selection, Turning};
use crate::keys::{Action, Keys};
use crate::sim::Sim;
use crate::theme::{ACCENT, HAIRLINE, ON_ACCENT, SURFACE, TEXT};

/// Whether the player's fingers drive the game, whether the tray's Attack is on (the next order
/// is an attack-move), and its Queue (orders wait for those before them, until it is tapped
/// again).
#[derive(Resource, Default)]
pub struct Touch {
    pub active: bool,
    pub attack: bool,
    pub queue: bool,
    /// Where in the window a second finger is that shows what the carried building is to face.
    pub toward: Option<Vec2>,
}

/// A finger that strays less than this (logical pixels) is tapping, not dragging.
const SLOP: f32 = 12.0;
/// A finger held still this long (seconds) draws the band, or right-clicks the HUD.
const HOLD: f64 = 0.4;
/// A second finger down within this long (seconds) of the first came with it: they pan.
const TOGETHER: f64 = 0.15;
/// A tap this far off a button still presses it.
const REACH: f32 = 14.0;

/// One frame's worth of synthetic input.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    Press(MouseButton, Vec2),
    Release(MouseButton),
    Key(KeyCode),
    KeyUp(KeyCode),
    /// The finger is gone: nothing is hovered.
    Away,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Gesture {
    #[default]
    None,
    /// One finger down, not yet a tap, drag or hold. `ui`: on the HUD or a menu.
    Down { id: u64, start: Vec2, held: f64, ui: bool },
    /// It pans the view.
    Pan { id: u64, last: Vec2 },
    /// It draws the selection band: the left button is held.
    Band { id: u64 },
    /// It carries a placement or an aim, for `held` seconds. `other`: a second finger, and
    /// whether that turns the building rather than having pressed a button.
    Carry { id: u64, held: f64, other: Option<(u64, bool)> },
    /// Two fingers: their distance and middle last frame.
    Pinch { apart: f32, middle: Vec2 },
    /// Over, until every finger is up.
    Spent,
}

/// What the tray's buttons do.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Tool {
    /// The key it stands in for.
    Key(KeyCode),
    Attack,
    Queue,
    /// Turns the building in hand.
    Turn,
    /// Selects every unit that fights, wherever it is.
    Army,
    Deselect,
}

#[derive(Component)]
struct Tray;

pub struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Touch>()
            .add_systems(PreUpdate, fingers.after(InputSystems).before(UiSystems::Focus))
            .add_systems(Update, tray.after(crate::menu::MenuSet).run_if(resource_exists::<Sim>));
    }
}

/// Everything a tap can press.
type Pressable = Or<(With<Tool>, With<crate::menu::Btn>, With<crate::hud::GridButton>, With<crate::hud::HudButton>)>;

/// Where a tap at `point` lands: there if it is on a button, else on the nearest one in reach.
fn snap(
    point: Vec2,
    buttons: &Query<(Option<&Tool>, &ComputedNode, &UiGlobalTransform, &InheritedVisibility), Pressable>,
) -> (Vec2, Option<Tool>) {
    let mut best: Option<(f32, Vec2, Option<Tool>)> = None;
    for (tool, node, tf, vis) in buttons {
        if !vis.get() || node.size().min_element() <= 0.0 {
            continue;
        }
        let k = node.inverse_scale_factor();
        let (centre, half) = (tf.translation * k, node.size() * k / 2.0);
        // Inside by a pixel, so the edge counts as on it.
        let inner = (half - 1.0).max(Vec2::ZERO);
        let near = point.clamp(centre - inner, centre + inner);
        let off = near.distance(point);
        if off <= REACH && best.is_none_or(|(b, ..)| off < b) {
            best = Some((off, near, tool.copied()));
        }
    }
    best.map_or((point, None), |(_, at, tool)| (at, tool))
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn fingers(
    touches: Res<Touches>,
    mut moved: MessageReader<CursorMoved>,
    time: Res<Time<Real>>,
    mut touch: ResMut<Touch>,
    mut gesture: Local<Gesture>,
    mut steps: Local<VecDeque<Step>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
    mut cam: Query<&mut RtsCamera>,
    ui: Option<Res<crate::menu::Ui>>,
    panels: crate::hud::Panels,
    buttons: Query<(Option<&Tool>, &ComputedNode, &UiGlobalTransform, &InheritedVisibility), Pressable>,
    mut sel: Option<ResMut<Selection>>,
    mut carried: (Option<Res<Placement>>, Option<Res<PowerAim>>, Option<ResMut<Turning>>),
    sim: Option<Res<Sim>>,
) {
    let Ok(mut window) = window.single_mut() else { return };
    let size = window.size();
    // Not a change bevy should pass on: a browser can't move the cursor, and on a desktop the
    // mouse's own stays where it is.
    let mut point = |at: Option<Vec2>| window.bypass_change_detection().set_cursor_position(at);
    if moved.read().count() > 0 && touches.iter().next().is_none() && *gesture == Gesture::None && steps.is_empty() {
        touch.active = false;
    }
    let playing = crate::menu::playing(ui);
    let placing = playing && carried.0.is_some_and(|p| p.0.is_some());
    let carrying = placing || playing && carried.1.is_some_and(|a| a.0.is_some());
    // A stutter is no hold: a quick tap across one long frame stays a tap.
    let passed = time.delta_secs_f64().min(0.05);
    let down: Vec<(u64, Vec2)> = touches.iter().map(|t| (t.id(), t.position())).collect();
    let at = |id: u64| down.iter().find(|d| d.0 == id).map(|d| d.1);
    if !down.is_empty() {
        touch.active = true;
    }

    // A second finger turns whatever the first was doing into a pinch, but for a building it has
    // carried for a moment.
    let steady = |g| matches!(g, Gesture::Carry { id, held, .. } if placing && held >= TOGETHER && at(id).is_some());
    if down.len() >= 2 && playing && !matches!(*gesture, Gesture::Pinch { .. } | Gesture::Spent) && !steady(*gesture) {
        if matches!(*gesture, Gesture::Band { .. }) {
            steps.push_back(Step::Release(MouseButton::Left));
        }
        steps.push_back(Step::Away);
        let (a, b) = (down[0].1, down[1].1);
        *gesture = Gesture::Pinch { apart: a.distance(b).max(1.0), middle: (a + b) / 2.0 };
    }
    let mut cam = cam.single_mut().ok().filter(|_| playing);
    *gesture = match *gesture {
        // A tap shorter than a frame is already over: only `iter_just_pressed` saw it.
        Gesture::None => touches.iter_just_pressed().next().map_or(Gesture::None, |t| {
            let start = t.start_position();
            let ui = !playing || crate::hud::over_hud(&panels, start);
            if carrying && !ui {
                point(Some(start));
                Gesture::Carry { id: t.id(), held: 0.0, other: None }
            } else {
                Gesture::Down { id: t.id(), start, held: 0.0, ui }
            }
        }),
        Gesture::Down { id, start, held, ui } => {
            let waiting = Gesture::Down { id, start, held: held + passed, ui };
            match at(id) {
                None => {
                    let (spot, tool) = if ui { snap(start, &buttons) } else { (start, None) };
                    match tool {
                        Some(Tool::Key(k)) => steps.extend([Step::Key(k), Step::KeyUp(k)]),
                        Some(Tool::Attack) => touch.attack = !touch.attack,
                        Some(Tool::Queue) => touch.queue = !touch.queue,
                        Some(Tool::Turn) => {
                            if let Some(t) = &mut carried.2 {
                                t.step();
                            }
                        }
                        Some(Tool::Army) => {
                            if let (Some(sel), Some(sim)) = (&mut sel, &sim) {
                                sel.0 = army(sim);
                            }
                        }
                        Some(Tool::Deselect) => {
                            if let Some(sel) = &mut sel {
                                sel.0.clear();
                            }
                            (touch.attack, touch.queue) = (false, false);
                        }
                        None if !touches.just_canceled(id) => {
                            let left = MouseButton::Left;
                            steps.extend([Step::Press(left, spot), Step::Release(left), Step::Away]);
                        }
                        None => {}
                    }
                    Gesture::None
                }
                Some(p) if p.distance(start) > SLOP => {
                    if ui {
                        // Fingers roll on glass: off a button is off, near it is still a tap.
                        if p.distance(start) > 2.0 * SLOP { Gesture::Spent } else { waiting }
                    } else {
                        Gesture::Pan { id, last: start }
                    }
                }
                // Not while the last tap still plays out: its button is this one's.
                Some(_) if held >= HOLD && !(ui && !playing) && steps.is_empty() => {
                    if ui {
                        let right = MouseButton::Right;
                        let (spot, _) = snap(start, &buttons);
                        steps.extend([Step::Press(right, spot), Step::Release(right), Step::Away]);
                        Gesture::Spent
                    } else {
                        point(Some(start));
                        mouse.press(MouseButton::Left);
                        Gesture::Band { id }
                    }
                }
                Some(_) => waiting,
            }
        }
        Gesture::Pan { id, last } => match at(id) {
            None => Gesture::None,
            Some(p) => {
                if let Some(cam) = &mut cam {
                    cam.drag_ground(last, p, size);
                }
                Gesture::Pan { id, last: p }
            }
        },
        g @ Gesture::Band { id } => match at(id) {
            None => {
                steps.extend([Step::Release(MouseButton::Left), Step::Away]);
                Gesture::None
            }
            Some(p) => {
                point(Some(p));
                g
            }
        },
        Gesture::Carry { id, held, other } => match at(id) {
            None => {
                if let Some(p) = window.cursor_position().filter(|_| !touches.just_canceled(id)) {
                    let left = MouseButton::Left;
                    steps.extend([Step::Press(left, p), Step::Release(left), Step::Away]);
                }
                Gesture::None
            }
            Some(p) => {
                point(Some(p));
                let second = down.iter().find(|d| d.0 != id);
                let other = second.map(|&(new, spot)| match other {
                    Some((old, turns)) if old == new => (new, turns),
                    // Just down: on the tray's button it turns the building a step.
                    _ => {
                        let on_hud = crate::hud::over_hud(&panels, spot);
                        if on_hud
                            && snap(spot, &buttons).1 == Some(Tool::Turn)
                            && let Some(t) = &mut carried.2
                        {
                            t.step();
                        }
                        (new, !on_hud)
                    }
                });
                Gesture::Carry { id, held: held + passed, other }
            }
        },
        Gesture::Pinch { .. } if down.len() < 2 => Gesture::Spent,
        Gesture::Pinch { apart, middle } => {
            let (a, b) = (down[0].1, down[1].1);
            let (now_apart, now_middle) = (a.distance(b).max(1.0), (a + b) / 2.0);
            if let Some(cam) = &mut cam {
                cam.drag_ground(middle, now_middle, size);
                cam.pinch(apart / now_apart, now_middle, size);
            }
            Gesture::Pinch { apart: now_apart, middle: now_middle }
        }
        Gesture::Spent => Gesture::Spent,
    };
    touch.toward = match *gesture {
        Gesture::Carry { other: Some((other, true)), .. } => at(other),
        _ => None,
    };
    if *gesture == Gesture::Spent && down.is_empty() {
        *gesture = Gesture::None;
    }
    // Last, so a tap acts in the frame its finger lifts.
    match steps.pop_front() {
        Some(Step::Press(b, at)) => {
            window.bypass_change_detection().set_cursor_position(Some(at));
            mouse.press(b);
        }
        Some(Step::Release(b)) => mouse.release(b),
        Some(Step::Key(k)) => keys.press(k),
        Some(Step::KeyUp(k)) => keys.release(k),
        Some(Step::Away) => window.bypass_change_detection().set_cursor_position(None),
        None => {}
    }
}

/// The local player's units that fight.
fn army(sim: &Sim) -> Vec<g2_sim::EntityId> {
    let mine = sim.world.entities().filter(|e| e.owner == Some(sim.local) && e.inside.is_none());
    mine.filter(|e| crate::select::fights(sim.world.rules.def(e.def))).map(|e| e.id).collect()
}

/// What the tray offers for the selection as it is: always the army and the next idle
/// constructor, then what the selected can do, then a way out.
fn tools(
    sim: &Sim,
    sel: &Selection,
    (placing, aiming): (bool, bool),
    touch: &Touch,
    keys: &Keys,
) -> Vec<(Tool, String, bool)> {
    let key = |a, s: &str| (Tool::Key(keys.code(a)), s.to_owned(), false);
    if placing || aiming {
        let cancel = (Tool::Key(KeyCode::Escape), "Cancel".to_owned(), false);
        let turn = placing.then(|| (Tool::Turn, "Turn".to_owned(), false));
        return [cancel].into_iter().chain(turn).collect();
    }
    let world = &sim.world;
    let rules = world.rules;
    let mut out = vec![(Tool::Army, "Army".to_owned(), false), key(Action::Builder, "Builder")];
    let chosen: Vec<_> = sel.0.iter().filter_map(|&id| world.entity(id)).collect();
    if chosen.is_empty() {
        return out;
    }
    let units = || chosen.iter().filter(|e| rules.def(e.def).is_unit());
    if units().any(|e| rules.def(e.def).weapon().is_some()) {
        out.push((Tool::Attack, "Attack".to_owned(), touch.attack));
    }
    if !crate::input::guards(sim, &sel.0).is_empty() {
        out.push(key(Action::Guard, "Guard"));
        out.push(key(Action::Hold, "Hold"));
    }
    if units().next().is_some() {
        out.push(key(Action::Stop, "Stop"));
        out.push((Tool::Queue, "Queue".to_owned(), touch.queue));
    }
    if chosen.iter().any(|e| rules.def(e.def).deploy.is_some()) {
        out.push(key(Action::Deploy, "Deploy"));
    }
    if chosen.iter().any(|e| !world.occupants(e.id).is_empty()) {
        out.push(key(Action::Unload, "Unload"));
    }
    out.push((Tool::Deselect, "Deselect".to_owned(), false));
    out
}

/// Keeps the tray above the build grid as `tools` says, while fingers play a match.
#[allow(clippy::too_many_arguments)]
fn tray(
    mut commands: Commands,
    touch: Res<Touch>,
    sim: Res<Sim>,
    sel: Option<Res<Selection>>,
    ui: Option<Res<crate::menu::Ui>>,
    fonts: Option<Res<crate::theme::Fonts>>,
    carried: (Option<Res<Placement>>, Option<Res<PowerAim>>),
    old: Query<Entity, With<Tray>>,
    (scale, settings): (Option<Res<crate::hud::HudScale>>, Res<crate::settings::Settings>),
    mut shown: Local<Vec<(Tool, String, bool)>>,
) {
    let carrying = (carried.0.is_some_and(|p| p.0.is_some()), carried.1.is_some_and(|a| a.0.is_some()));
    let want = match sel {
        Some(sel) if touch.active && crate::menu::playing(ui) && sim.playback.is_none() => {
            tools(&sim, &sel, carrying, &touch, &settings.keys)
        }
        _ => Vec::new(),
    };
    // A new match takes the tray with it.
    let rescaled = scale.as_ref().is_some_and(|s| s.is_changed());
    if *shown == want && !rescaled && (want.is_empty() || !old.is_empty()) {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    shown.clone_from(&want);
    if want.is_empty() {
        return;
    }
    let scale = scale.map_or_else(Default::default, |s| *s);
    let k = scale.over();
    // Beside the powers up the right edge. Three to a column on a phone, the first ones at the
    // edge, so they end above a build tray of four rows.
    let column = if scale.compact { 3 } else { 9 };
    let tray = Node {
        position_type: PositionType::Absolute,
        right: px((6.0 + crate::hud::powers_width(&sim, scale.compact)) * k),
        top: px((if scale.compact { 6.0 } else { 10.0 }) * k),
        flex_direction: FlexDirection::RowReverse,
        align_items: AlignItems::FlexStart,
        column_gap: px(5.0 * k),
        ..default()
    };
    commands.spawn((crate::menu::MatchEntity, Tray, tray, HudPanel)).with_children(|row| {
        for tools in want.chunks(column) {
            row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(5.0 * k), ..default() }).with_children(
                |t| {
                    for (tool, label, on) in tools {
                        let font = crate::theme::font(fonts.as_deref(), FontSize::Px(14.0 * k), true);
                        t.spawn((
                            *tool,
                            Node {
                                min_width: px(78.0 * k),
                                height: px(36.0 * k),
                                padding: UiRect::horizontal(px(6.0 * k)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(crate::theme::ROUND_SMALL * k)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(if *on { ACCENT } else { SURFACE }),
                            BorderColor::all(if *on { ACCENT } else { HAIRLINE }),
                        ))
                        .with_child((
                            Text::new(label.clone()),
                            font,
                            TextColor(if *on { ON_ACCENT } else { TEXT }),
                        ));
                    }
                },
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::touch::{TouchInput, TouchPhase};
    use g2_sim::Faction;

    const SIZE: Vec2 = Vec2::new(844.0, 390.0);
    const FRAME: f64 = 0.05;

    /// Fingers on a phone's window over a match, with the real input, camera and touch systems;
    /// the camera looks straight at the player's first constructor.
    struct Phone {
        app: App,
        window: Entity,
        dozer: g2_sim::EntityId,
    }

    impl Phone {
        fn new() -> Phone {
            use bevy::time::TimeUpdateStrategy;
            let sim = Sim::new(g2_rules::crater_ridge(), None, 1, Sim::players([Faction::Eu, Faction::Gla], false));
            let e = sim.world.entities().find(|e| e.def == g2_rules::ids::EU_DOZER).unwrap();
            let (dozer, at) = (e.id, sim.to_world(e.pos));
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::input::InputPlugin))
                .insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(FRAME)))
                .insert_resource(sim)
                .init_resource::<crate::settings::Settings>()
                .add_message::<CursorMoved>()
                .add_plugins((crate::camera::CameraPlugin, TouchPlugin));
            crate::input::without_overlays(&mut app);
            let mut w = Window::default();
            w.resolution.set(SIZE.x, SIZE.y);
            let window = app.world_mut().spawn((w, PrimaryWindow)).id();
            let rts = RtsCamera { pivot: at, distance: 80.0, yaw: 0.0, pitch: crate::look::PITCH };
            let projection = bevy::camera::PerspectiveProjection {
                fov: crate::look::FOV_DEGREES.to_radians(),
                aspect_ratio: SIZE.x / SIZE.y,
                ..default()
            };
            let mut camera = Camera::default();
            camera.computed.target_info =
                Some(bevy::camera::RenderTargetInfo { physical_size: SIZE.as_uvec2(), scale_factor: 1.0 });
            camera.computed.clip_from_view = bevy::camera::CameraProjection::get_clip_from_view(&projection);
            let tf = rts.transform();
            app.world_mut().spawn((camera, tf, GlobalTransform::from(tf), rts));
            let mut phone = Phone { app, window, dozer };
            phone.app.update();
            phone.app.world_mut().query::<&mut RtsCamera>().single_mut(phone.app.world_mut()).unwrap().pivot = at;
            phone
        }

        fn finger(&mut self, id: u64, phase: TouchPhase, position: Vec2) {
            let window = self.window;
            self.app.world_mut().write_message(TouchInput { phase, position, window, force: None, id });
        }

        fn frames(&mut self, n: usize) {
            (0..n).for_each(|_| self.app.update());
        }

        fn tap(&mut self, at: Vec2) {
            self.finger(1, TouchPhase::Started, at);
            self.frames(1);
            self.finger(1, TouchPhase::Ended, at);
            self.frames(5);
        }

        fn selected(&self) -> Vec<g2_sim::EntityId> {
            self.app.world().resource::<Selection>().0.clone()
        }

        fn cam(&mut self) -> (Vec3, f32) {
            let c = self.app.world_mut().query::<&RtsCamera>().single(self.app.world()).unwrap();
            (c.pivot, c.distance)
        }

        fn orders(&self) -> u32 {
            self.app.world().resource::<Sim>().unheard_orders
        }
    }

    const CENTRE: Vec2 = Vec2::new(422.0, 195.0);

    #[test]
    fn a_tap_selects_and_the_next_orders() {
        let mut p = Phone::new();
        p.tap(CENTRE);
        assert_eq!(p.selected(), [p.dozer]);
        assert!(p.app.world().resource::<Touch>().active);
        assert_eq!(p.orders(), 0);
        p.tap(CENTRE + Vec2::new(-150.0, 60.0));
        assert_eq!(p.orders(), 1, "a tap on open ground sends it there");
        assert_eq!(p.selected(), [p.dozer], "and keeps it selected");
    }

    #[test]
    fn a_tap_acts_when_the_finger_lifts() {
        let mut p = Phone::new();
        p.finger(1, TouchPhase::Started, CENTRE);
        p.frames(2);
        p.finger(1, TouchPhase::Ended, CENTRE);
        p.frames(1);
        assert!(p.app.world().resource::<ButtonInput<MouseButton>>().pressed(MouseButton::Left));
        p.frames(1);
        assert_eq!(p.selected(), [p.dozer]);
    }

    /// At a frame a second the finger is down for two frames of a quick tap.
    #[test]
    fn a_stutter_is_not_a_hold() {
        let mut p = Phone::new();
        let slow = bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs(1));
        p.app.insert_resource(slow);
        p.finger(1, TouchPhase::Started, CENTRE);
        p.frames(3);
        assert!(!p.app.world().resource::<ButtonInput<MouseButton>>().pressed(MouseButton::Left), "no band");
        p.finger(1, TouchPhase::Ended, CENTRE);
        p.frames(4);
        assert_eq!(p.selected(), [p.dozer]);
    }

    #[test]
    fn a_drag_pans_and_neither_selects_nor_orders() {
        let mut p = Phone::new();
        p.tap(CENTRE);
        let (before, _) = p.cam();
        p.finger(1, TouchPhase::Started, CENTRE);
        p.frames(1);
        for k in 1..=5 {
            p.finger(1, TouchPhase::Moved, CENTRE + Vec2::X * 20.0 * k as f32);
            p.frames(1);
        }
        p.finger(1, TouchPhase::Ended, CENTRE + Vec2::X * 100.0);
        p.frames(4);
        assert!(p.cam().0.x < before.x - 5.0, "the ground follows the finger: {} from {}", p.cam().0, before);
        assert_eq!((p.selected(), p.orders()), (vec![p.dozer], 0));
    }

    #[test]
    fn hold_and_drag_selects_what_it_covers() {
        let mut p = Phone::new();
        let corner = CENTRE - Vec2::splat(60.0);
        let before = p.cam();
        p.finger(1, TouchPhase::Started, corner);
        p.frames((HOLD / FRAME) as usize + 3);
        for k in 1..=4 {
            p.finger(1, TouchPhase::Moved, corner + Vec2::splat(30.0) * k as f32);
            p.frames(1);
        }
        p.finger(1, TouchPhase::Ended, CENTRE + Vec2::splat(60.0));
        p.frames(3);
        assert!(p.selected().contains(&p.dozer));
        assert!(p.cam().0.distance(before.0) < 0.5, "a band doesn't pan");
    }

    #[test]
    fn two_fingers_zoom_and_leave_no_click() {
        let mut p = Phone::new();
        let far = p.cam().1;
        let (a, b) = (CENTRE - Vec2::X * 50.0, CENTRE + Vec2::X * 50.0);
        p.finger(1, TouchPhase::Started, a);
        p.frames(1);
        p.finger(2, TouchPhase::Started, b);
        p.frames(2);
        p.finger(1, TouchPhase::Moved, a - Vec2::X * 10.0);
        p.finger(2, TouchPhase::Moved, b + Vec2::X * 10.0);
        p.frames(1);
        let near = p.cam().1;
        assert!((near - far * 100.0 / 120.0).abs() < 1.0, "spread fingers come closer: {near}");
        p.finger(1, TouchPhase::Ended, a);
        p.frames(1);
        p.finger(2, TouchPhase::Moved, b + Vec2::Y * 80.0);
        p.frames(1);
        p.finger(2, TouchPhase::Ended, b);
        p.frames(4);
        assert_eq!((p.selected(), p.orders()), (vec![], 0));
    }

    /// A building is carried by the finger, stays in hand over ground it can't stand on, and is
    /// ordered where the finger lifts.
    #[test]
    fn a_finger_carries_a_building_to_its_place() {
        let mut p = Phone::new();
        p.tap(CENTRE);
        let plant = g2_rules::ids::EU_POWER;
        p.app.world_mut().resource_mut::<Placement>().0 = Some(plant);
        // Where the constructor's command center stands, then the first open spot on screen.
        let spots: Vec<(Vec2, bool)> = {
            let (cam, tf) = p.app.world_mut().query::<(&Camera, &GlobalTransform)>().single(p.app.world()).unwrap();
            let sim = p.app.world().resource::<Sim>();
            let grid = (1..12).flat_map(|x| (1..6).map(move |y| Vec2::new(70.0 * x as f32, 65.0 * y as f32)));
            let free = |at: Vec2| {
                let ray = cam.viewport_to_world(tf, at).unwrap();
                let g = ray.origin + *ray.direction * (-ray.origin.y / ray.direction.y);
                sim.world.check_placement(plant, crate::sim::to_sim(g), g2_sim::Angle(0)).is_ok()
            };
            grid.map(|at| (at, free(at))).collect()
        };
        let find = |ok| spots.iter().find(|s| s.1 == ok).expect("such a spot").0;
        p.tap(find(false));
        assert_eq!((p.app.world().resource::<Placement>().0, p.orders()), (Some(plant), 0));
        p.finger(1, TouchPhase::Started, find(false));
        p.frames(1);
        p.finger(1, TouchPhase::Moved, find(true));
        p.frames(1);
        p.finger(1, TouchPhase::Ended, find(true));
        p.frames(4);
        assert_eq!((p.app.world().resource::<Placement>().0, p.orders()), (None, 1));
    }

    /// A finger beside the one that carries a building shows which way it is to face, also once it
    /// is up again; two put down together still pan.
    #[test]
    fn a_second_finger_turns_the_building() {
        let mut p = Phone::new();
        p.app.world_mut().resource_mut::<Placement>().0 = Some(g2_rules::ids::EU_POWER);
        let facing = |p: &Phone| p.app.world().resource::<Turning>().facing;
        let near = |p: &Phone, d| assert!(facing(p).off(g2_sim::Angle::degrees(d)).abs() < 200, "{:?}", facing(p));
        p.finger(1, TouchPhase::Started, CENTRE);
        p.frames(5);
        assert_eq!(facing(&p), g2_sim::Angle(0));
        let was = p.cam();
        p.finger(2, TouchPhase::Started, CENTRE + Vec2::X * 100.0);
        p.frames(2);
        near(&p, 90);
        p.finger(2, TouchPhase::Moved, CENTRE - Vec2::X * 100.0);
        p.frames(2);
        near(&p, 270);
        p.finger(2, TouchPhase::Ended, CENTRE - Vec2::X * 100.0);
        p.frames(2);
        near(&p, 270);
        assert_eq!(p.cam(), was, "the view stays");
        p.finger(1, TouchPhase::Canceled, CENTRE);
        p.frames(3);
        p.finger(1, TouchPhase::Started, CENTRE);
        p.finger(2, TouchPhase::Started, CENTRE + Vec2::X * 100.0);
        p.frames(2);
        p.finger(2, TouchPhase::Moved, CENTRE + Vec2::X * 200.0);
        p.frames(2);
        assert_ne!(p.cam(), was, "together they pan and zoom");
        near(&p, 270);
    }

    #[test]
    fn the_tray_offers_what_the_selection_can_do() {
        let mut p = Phone::new();
        let labels = |p: &Phone, placing| {
            let w = p.app.world();
            let t = tools(
                w.resource::<Sim>(),
                w.resource::<Selection>(),
                (placing, false),
                w.resource::<Touch>(),
                &Keys::default(),
            );
            t.into_iter().map(|(_, l, _)| l).collect::<Vec<_>>()
        };
        assert_eq!(labels(&p, false), ["Army", "Builder"]);
        p.tap(CENTRE);
        assert_eq!(labels(&p, false), ["Army", "Builder", "Stop", "Queue", "Deselect"], "an unarmed bulldozer");
        assert_eq!(labels(&p, true), ["Cancel", "Turn"]);
        let sim = p.app.world().resource::<Sim>();
        assert_eq!(army(sim), [], "a new base has builders and harvesters, no army");
    }
}
