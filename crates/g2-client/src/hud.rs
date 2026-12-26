//! HUD (docs/STYLE.md, "Interface"): conventional RTS zones as rounded panels floating clear of
//! the screen's edges, in the look the menus share (`theme.rs`). Every element shows live sim
//! data.
//!
//! - Top centre: the match pill, every side's tag around the clock.
//! - Top left: the menu and the game speed.
//! - Bottom left: the minimap, with team and resource dots.
//! - Bottom centre: the build tray, two rows of six, each button filled by its picture, with its
//!   name, price and the progress of what it is training; money and power on top of it.
//! - Bottom right: the selection's card (a picture of the model, name, health, status, training
//!   queue with progress).
//! - Up the right edge from there: the general's points and the support powers as tiles with a
//!   cooldown sweep.
//! - World overlays: collector count over own supply centers (red at the faction cap), health bars
//!   over the selection and damaged entities.
//!
//! Everything scales with the window's height over 720 lines, so the HUD keeps its share of the
//! screen (and its text stays legible) at 1080p and above, times the player's HUD Size option.
//! A window as low as a phone on its side gets the compact layout instead (`COMPACT`), which has
//! no width for three zones: money over a smaller minimap, the powers beside it, and the card over
//! a tray of three columns bottom right, there only with a selection, in cells as big as a fingertip.

mod art;
mod points;

use bevy::color::Mix;
use bevy::prelude::*;
use bevy::text::LineHeight;
use bevy::ui::RelativeCursorPosition;
use g2_sim::entity::Product;
use g2_sim::{Class, Faction, TICKS_PER_SECOND};

use crate::camera::RtsCamera;
use crate::input::{Placement, PowerAim, Selection};
use crate::sim::Sim;
use crate::theme::{
    ACCENT, BAD, FAINT, GOOD, MUTED, ON_ACCENT, RAISED, ROUND_SMALL, SURFACE, TEXT, TRACK, WARN, shadow, veil,
};
use art::Face;
pub(crate) use art::{HudArt, Icon, trim};

pub(crate) const TEAL: Color = Color::srgb(0.18, 0.78, 0.86);
const MINIMAP: f32 = 196.0;
/// The keys that arm each power slot (`input::POWER_KEYS`), as the tiles label them.
const POWER_LABELS: [&str; crate::input::POWER_KEYS.len()] = ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9"];

#[derive(Component)]
pub(crate) enum Field {
    Clock,
    /// A player's tag in the match bar, dimmed once that player is defeated.
    Tag(g2_sim::PlayerId),
    Power,
    /// The same without a colour of its own, for the alpha's power slot; "-" for the GLA.
    PowerFigures,
    Money,
    /// Every power with its key and countdown, a line each, for the alpha bar.
    Powers,
    /// What an armed power or special shot waits for ("click to aim"); empty otherwise. The
    /// power tiles show the rest of what `Powers` says.
    Aim,
    /// Countdown to the next Onslaught wave; empty without an Onslaught opponent.
    Waves,
    Status,
    SelName,
    SelInfo,
    Queue,
    /// A build-tray button's name.
    GridCell(usize),
    /// A build-tray button's price, red when the player can't pay it.
    GridCost(usize),
    /// An alpha build button's corner text: its price (the icon names the def).
    GridTag(usize),
}

/// A bar that fills to a live fraction: power drawn of supplied, the selection's health, the
/// training item's progress, and each build button's share of it.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Meter {
    Power,
    Health,
    Queue,
    Grid(usize),
}

#[derive(Component)]
struct MinimapDot;

#[derive(Component)]
pub(crate) struct MinimapView;

/// A build-grid button's icon in the alpha HUD, shown when its cell has something to build.
#[derive(Component)]
struct GridIcon(usize);

/// A build-tray button's class silhouette in our HUD.
#[derive(Component)]
struct GridGlyph(usize);

/// How many of a build-tray button's item the selection has queued.
#[derive(Component)]
struct GridCount(usize);

/// The shade its name and price stand on, over a picture only.
#[derive(Component)]
struct GridShade(usize);

/// The selection card's silhouette, hidden without a selection.
#[derive(Component)]
struct Portrait;

/// A support-power tile's face, by power slot (as `input::POWER_KEYS`).
#[derive(Component)]
pub(crate) struct PowerTile(pub u8);

/// A HUD button besides the build cells: the in-match menu, a game speed (0 pauses), or a
/// power tile (clicking it is pressing its key). Each sits in a `HudPanel`.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum HudButton {
    Menu,
    Speed(u32),
    Power(u8),
    /// Opens and closes the sheet generals' points are spent on.
    Points,
    /// Spends one there.
    Learn(g2_sim::defs::ScienceId),
}

/// The speeds the HUD's speed buttons offer, as the +/- keys step them; 0 pauses.
pub(crate) const SPEEDS: [u32; 5] = [0, 1, 2, 4, 8];

/// Top left: the menu, then pause and the `speeds` there are, the running one lit. `k` scales it
/// as the rest of the HUD. The menu is a menu button (`menu::Btn`), so the menu's own click
/// handling opens the in-game menu.
fn hud_buttons(
    commands: &mut Commands,
    k: f32,
    fonts: Option<&crate::theme::Fonts>,
    art: Option<&HudArt>,
    speeds: &[u32],
) {
    let mut row = abs(px(MARGIN * k), auto(), px(MARGIN * k), auto());
    row.column_gap = px(8.0 * k);
    let button = |b: HudButton| {
        (
            Node {
                width: px(30.0 * k),
                height: px(28.0 * k),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(ROUND_SMALL * k)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            RelativeCursorPosition::default(),
            b,
        )
    };
    let group = || Node { padding: UiRect::all(px(2.0 * k)), column_gap: px(1.0 * k), ..default() };
    let sign = |b: &mut EntityCommands, i: Icon| {
        if let Some(art) = art {
            let size = Node { width: px(16.0 * k), height: px(16.0 * k), ..default() };
            b.with_child((size, ImageNode::new(art.icon(i)).with_color(TEXT)));
        }
    };
    commands.spawn((root(), row, HudPanel)).with_children(|r| {
        r.spawn(crate::theme::panel(group(), SURFACE, k)).with_children(|g| {
            let mut e = g.spawn((button(HudButton::Menu), crate::menu::Btn(crate::menu::Act::Pause)));
            sign(&mut e, Icon::Menu);
        });
        if speeds.is_empty() {
            return;
        }
        r.spawn(crate::theme::panel(group(), SURFACE, k)).with_children(|g| {
            for &speed in speeds {
                let mut e = g.spawn(button(HudButton::Speed(speed)));
                if speed == 0 {
                    sign(&mut e, Icon::Pause);
                } else {
                    let font = crate::theme::font(fonts, FontSize::Px(14.0 * k), true);
                    e.with_child((Text::new(format!("{speed}x")), font, TextColor(TEXT)));
                }
            }
        });
    });
}

/// Lights the speed button for the running speed and any button under the cursor.
#[allow(clippy::type_complexity)]
fn hud_button_faces(
    sim: Res<Sim>,
    mut buttons: Query<
        (&HudButton, &RelativeCursorPosition, &Children, &mut BackgroundColor),
        (Without<PowerTile>, Without<points::PointsTile>),
    >,
    mut ink: Query<&mut TextColor>,
    mut signs: Query<&mut ImageNode, Without<HudButton>>,
) {
    for (b, cursor, children, mut fill) in &mut buttons {
        if matches!(b, HudButton::Power(_) | HudButton::Learn(_)) {
            continue;
        }
        let on = matches!(*b, HudButton::Speed(s) if s == sim.speed);
        let (back, front) = match (on, cursor.cursor_over()) {
            (true, _) => (ACCENT, ON_ACCENT),
            (_, true) => (veil(0.26), TEXT),
            _ => (Color::NONE, MUTED),
        };
        fill.set_if_neq(BackgroundColor(back));
        for &c in children {
            if let Ok(mut t) = ink.get_mut(c) {
                t.set_if_neq(TextColor(front));
            }
            if let Ok(mut i) = signs.get_mut(c)
                && i.color != front
            {
                i.color = front;
            }
        }
    }
}

/// The shade over a recharging power's tile, swept away clockwise as it charges.
#[derive(Component)]
struct PowerSweep(u8);

/// A power tile's countdown, READY, or AIM.
#[derive(Component)]
struct PowerTimer(u8);

/// An alpha power frame's icon, by power slot: the alpha's own button art for the power in
/// that slot, hidden while the slot is empty.
#[derive(Component)]
struct AlphaPowerIcon(u8);

#[derive(Component)]
struct QueueRow;

/// Floating world-space labels, positioned each frame by projecting their anchor to the screen.
/// Overlays are rebuilt every frame; these markers find last frame's to despawn.
#[derive(Component)]
struct WorldLabel;

/// Per-frame world overlays (health bars, cargo pips), despawned and rebuilt every frame.
#[derive(Component)]
struct Overlay;

/// A "+credits" pop-up over a supply center: rises and fades over `POPUP_SECS`.
#[derive(Component)]
struct Popup {
    depot: g2_sim::EntityId,
    age: f32,
}

const POPUP_SECS: f32 = 1.5;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (load_alpha_layout, art::make))
            .init_resource::<HudScale>()
            .add_systems(
                Update,
                spawn
                    .run_if(crate::menu::scene_start.or_eager(resized_in_match).or_eager(other_powers))
                    .after(crate::menu::MenuSet),
            )
            .add_systems(Update, (measure.before(crate::menu::MenuSet), selection_panel.after(spawn)))
            .add_systems(
                Update,
                (update_fields, tags, minimap, overlays, popups, grid_icons, selection_portrait, alpha_power_icons)
                    .after(spawn),
            )
            .add_systems(
                Update,
                (
                    meters,
                    grid_faces,
                    power_tiles,
                    portrait,
                    hud_button_faces,
                    points::figures,
                    points::sheet,
                    learn_faces,
                )
                    .after(spawn),
            );
    }
}

/// The window's size or the player's HUD Size changed while a match HUD exists: rebuild it (the
/// alpha's is placed for the window, whatever the scale).
fn resized_in_match(
    mut resized: MessageReader<bevy::window::WindowResized>,
    hud: Query<(), With<HudRoot>>,
    scale: Res<HudScale>,
    mut last: Local<Option<HudScale>>,
) -> bool {
    let changed = last.replace(*scale).is_some_and(|l| l != *scale);
    (resized.read().count() > 0 || changed) && !hud.is_empty()
}

/// The local player has other powers than the last time asked: rebuild the HUD with their tiles.
fn other_powers(sim: Option<Res<Sim>>, hud: Query<(), With<HudRoot>>, mut last: Local<Vec<bool>>) -> bool {
    let Some(sim) = sim else { return false };
    let now: Vec<bool> = sim.powers().iter().map(Option::is_some).collect();
    let changed = *last != now;
    *last = now;
    changed && !hud.is_empty()
}

/// Lights what can be bought under the cursor.
fn learn_faces(mut cards: Query<(&HudButton, &RelativeCursorPosition, &mut BackgroundColor)>) {
    for (b, cursor, mut fill) in &mut cards {
        if matches!(b, HudButton::Learn(_)) {
            fill.set_if_neq(BackgroundColor(ACCENT.with_alpha(if cursor.cursor_over() { 0.25 } else { 0.08 })));
        }
    }
}

/// Keeps `HudScale` at what the window and the HUD Size option ask for.
fn measure(
    window: Query<&Window>,
    headless: Option<Res<HeadlessScreen>>,
    settings: Option<Res<crate::settings::Settings>>,
    mut scale: ResMut<HudScale>,
) {
    let screen = screen(&window, headless.as_deref());
    scale.set_if_neq(HudScale::new(screen, settings.map_or_else(Default::default, |s| s.hud)));
}

/// What the HUD is laid out on: the window, else the frame rendered without one.
fn screen(window: &Query<&Window>, headless: Option<&HeadlessScreen>) -> Vec2 {
    match (window.iter().next(), headless) {
        (Some(w), _) => w.size(),
        (None, Some(h)) => h.0,
        (None, None) => Vec2::new(1280.0, 720.0),
    }
}

/// Every node the HUD spawns at the root, so a resize can rebuild the HUD (the alpha's is
/// placed for the window size it was spawned at).
#[derive(Component)]
pub(crate) struct HudRoot;

fn root() -> (crate::menu::MatchEntity, HudRoot) {
    (crate::menu::MatchEntity, HudRoot)
}

/// A HUD area that owns the screen under it: clicks there are the HUD's, and world labels
/// anchored there are not drawn.
#[derive(Component)]
pub(crate) struct HudPanel;

/// A build-grid cell in either HUD: clicking it is pressing its hotkey.
#[derive(Component)]
pub(crate) struct GridButton(pub usize);

pub(crate) type Panels<'w, 's> = Query<
    'w,
    's,
    (&'static ComputedNode, &'static bevy::ui::UiGlobalTransform, &'static InheritedVisibility),
    With<HudPanel>,
>;

/// Whether `point` (logical window pixels) is over a visible HUD panel.
pub(crate) fn over_hud(panels: &Panels, point: Vec2) -> bool {
    panels.iter().any(|(node, tf, vis)| vis.get() && node.contains_point(*tf, point / node.inverse_scale_factor()))
}

/// Whether any part of `area` (logical window pixels) is under a visible HUD panel.
fn under_hud(panels: &Panels, area: Rect) -> bool {
    panels.iter().any(|(node, tf, vis)| {
        let scale = node.inverse_scale_factor();
        let panel = Rect::from_center_size(tf.translation * scale, node.size() * scale);
        vis.get() && !panel.intersect(area).is_empty()
    })
}

/// The side of the square the minimap draws the map in. Our panel is MINIMAP square; the
/// alpha's slot is whatever its layout says, so the map fills its smaller laid-out side
/// (before the first layout pass, the node's own width).
pub(crate) fn minimap_side(computed: &ComputedNode, node: &Node) -> f32 {
    let laid_out = computed.size() * computed.inverse_scale_factor();
    match (laid_out.min_element(), node.width) {
        (s, _) if s > 0.0 => s,
        (_, Val::Px(w)) => w,
        _ => MINIMAP,
    }
}

/// With an imported alpha, reads its HUD layout once; `spawn` then builds the alpha's HUD.
fn load_alpha_layout(mut commands: Commands, cache: Option<Res<crate::alpha::Cache>>) {
    if let Some(layout) = cache.and_then(|c| crate::alpha_hud::Layout::load(&c)) {
        commands.insert_resource(layout);
    }
}

/// Dims a defeated player's tag in the match bar.
fn tags(sim: Res<Sim>, mut q: Query<(&Field, &mut TextColor)>) {
    for (f, mut c) in &mut q {
        if let Field::Tag(id) = *f {
            c.set_if_neq(TextColor(if sim.world.player(id).defeated { FAINT } else { TEXT }));
        }
    }
}

/// Spawns a pop-up per local delivery and moves the live ones; they track the depot on screen.
fn popups(
    mut commands: Commands,
    sim: Res<Sim>,
    time: Res<Time>,
    scale: Res<HudScale>,
    mut deliveries: ResMut<crate::sim::Deliveries>,
    cam: Query<(&Camera, &GlobalTransform), With<RtsCamera>>,
    mut live: Query<(Entity, &mut Popup, &mut Node, &mut TextColor)>,
) {
    let k = scale.over();
    for (depot, credits) in deliveries.0.drain(..) {
        commands.spawn((
            abs(px(-100.0), auto(), px(-100.0), auto()),
            text(&format!("+{credits}"), 15.0 * k, ACCENT),
            shadow(),
            Popup { depot, age: 0.0 },
        ));
    }
    let Ok((camera, cam_tf)) = cam.single() else { return };
    for (id, mut p, mut node, mut color) in &mut live {
        p.age += time.delta_secs();
        let anchor = sim.world.entity(p.depot).map(|e| crate::view::overlay_anchor(&sim, e));
        let screen = anchor.and_then(|a| camera.world_to_viewport(cam_tf, a).ok());
        let (Some(screen), true) = (screen, p.age < POPUP_SECS) else {
            commands.entity(id).despawn();
            continue;
        };
        let t = p.age / POPUP_SECS;
        node.left = px(screen.x - 14.0 * k);
        node.top = px(screen.y - (60.0 + t * 24.0) * k);
        color.0 = ACCENT.with_alpha(1.0 - t * t);
    }
}

/// The scale moved on since what `M` marks was drawn, for modules that draw their own panels once
/// a match and then have to again.
pub(crate) fn rescaled<M: Component>(scale: Option<Res<HudScale>>, drawn: Query<(), With<M>>) -> bool {
    scale.is_some_and(|s| s.is_changed() && !s.is_added()) && !drawn.is_empty()
}

pub(crate) fn text(s: &str, size: f32, color: Color) -> impl Bundle {
    (Text::new(s), TextFont { font_size: FontSize::Px(size), ..default() }, TextColor(color))
}

pub(crate) fn abs(left: Val, right: Val, top: Val, bottom: Val) -> Node {
    Node { position_type: PositionType::Absolute, left, right, top, bottom, ..default() }
}

/// The panel of what pops up over the HUD (tooltips and the like).
pub(crate) fn panel_node(mut node: Node, k: f32) -> impl Bundle {
    node.padding = UiRect::axes(px(12.0 * k), px(10.0 * k));
    crate::theme::panel(node, RAISED, k)
}

/// `12500` as `12,500`.
pub(crate) fn thousands(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    if n < 0 {
        out.push('-');
    }
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn faction_initial(f: Faction) -> &'static str {
    match f {
        Faction::Eu => "EU",
        Faction::Apa => "APA",
        Faction::Gla => "GLA",
        Faction::Aoc => "AOC",
    }
}

/// The render target's size where there is no window (`--screenshot`), so the alpha HUD is
/// laid out for the frame it will be drawn in.
#[derive(Resource)]
pub struct HeadlessScreen(pub Vec2);

/// Windows lower than this (logical pixels) get the compact layout: a phone on its side has
/// 320 to 440, the smallest laptop window worth playing in more than 500.
pub(crate) const COMPACT: f32 = 500.0;

/// How the HUD is scaled now: for what other modules draw over the battlefield too.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub(crate) struct HudScale {
    pub k: f32,
    pub compact: bool,
}

impl Default for HudScale {
    fn default() -> Self {
        HudScale { k: 1.0, compact: false }
    }
}

impl HudScale {
    pub fn new(screen: Vec2, size: crate::settings::HudSize) -> HudScale {
        let compact = screen.y < COMPACT;
        let k = if compact {
            // Laid out for 390 lines; the minimap, one power tile and the build grid side by
            // side must fit whatever is asked for.
            (screen.y / 390.0 * size.factor()).clamp(0.8, 1.4).min(screen.x / 520.0)
        } else {
            // The bottom panels span about 1160 of 1280 columns, so a narrower window scales by
            // its width; below 0.85 the 11.5 px labels would drop under 10 px.
            let fit = (screen.y / 720.0).min(screen.x / 1280.0);
            (fit * size.factor()).clamp(0.85, 4.0).min(screen.x / 1180.0)
        };
        HudScale { k, compact }
    }

    /// For text and marks over the battlefield: as the HUD, but never smaller than laid out.
    pub fn over(&self) -> f32 {
        self.k.max(1.0)
    }

    /// Where a panel under the menu and speed buttons starts; a phone's buttons are taller.
    pub fn under_bar(&self) -> f32 {
        (if self.compact { 58.0 } else { 52.0 }) * self.over()
    }
}

/// How far the panels stay off the screen's edges, and off each other.
const MARGIN: f32 = 10.0;

/// The sizes that differ between the full and the compact layout.
struct Sizes {
    minimap: f32,
    /// A build-tray button.
    cell: (f32, f32),
    /// A support-power tile's face.
    power: f32,
    /// The selection card's width; on a phone it lies over the build tray and is as wide.
    card: f32,
    margin: f32,
    /// Inside a panel.
    pad: f32,
}

impl Sizes {
    /// A phone's.
    fn compact(&self) -> bool {
        self.power < FULL.power
    }
}

const FULL: Sizes =
    Sizes { minimap: MINIMAP, cell: (104.0, 65.0), power: 56.0, card: 226.0, margin: MARGIN, pad: 10.0 };
/// A finger needs about 44 px each way.
const SMALL: Sizes = Sizes { minimap: 108.0, cell: (88.0, 44.0), power: 46.0, card: 0.0, margin: 6.0, pad: 6.0 };
/// Between the build tray's buttons.
const GAP: f32 = 5.0;
/// Between the minimap and its panel's edge.
const BEZEL: f32 = 6.0;

impl Sizes {
    /// Where the minimap's panel ends.
    fn left_plate(&self) -> f32 {
        self.margin + self.minimap + 2.0 * BEZEL + 2.0
    }

    /// The selection's panel and its margin.
    fn right_plate(&self) -> f32 {
        let inside = if self.compact() { self.tray() } else { self.card };
        self.margin + 2.0 * self.pad + 2.0 + inside
    }

    /// Buttons in a row of the build tray.
    fn columns(&self) -> usize {
        if self.compact() { 3 } else { 6 }
    }

    /// The build tray's buttons, across.
    fn tray(&self) -> f32 {
        let n = self.columns() as f32;
        n * self.cell.0 + (n - 1.0) * GAP
    }

    /// The build tray's two rows with their panel, where it is always there: how tall.
    fn bar(&self) -> f32 {
        2.0 * self.cell.1 + GAP + 2.0 * self.pad + 2.0
    }
}

/// Support-power tiles in a column up the right edge, and how wide a column is with its gap.
const POWERS_UP: usize = 5;
const POWERS_WIDE: f32 = 76.0;

/// How much of the right edge the column of powers takes, in layout pixels: the touch buttons
/// stand beside it. None in the compact layout, which has them beside the minimap.
pub(crate) fn powers_width(sim: &Sim, compact: bool) -> f32 {
    let tiles = sim.powers().iter().flatten().count() + usize::from(points::any(&sim.world));
    if compact || tiles == 0 { 0.0 } else { tiles.div_ceil(POWERS_UP) as f32 * POWERS_WIDE + 18.0 }
}

/// Sizes and type for one HUD build: everything is laid out for 1280x720 (compact: 844x390)
/// and scaled by `k`, so the HUD keeps its share of the screen at any size.
struct Pen {
    k: f32,
    sizes: &'static Sizes,
    fonts: Option<crate::theme::Fonts>,
}

impl Pen {
    fn new(scale: HudScale, fonts: Option<&crate::theme::Fonts>) -> Self {
        Pen {
            k: scale.k,
            sizes: if scale.compact { &SMALL } else { &FULL },
            fonts: fonts.map(|f| crate::theme::Fonts { regular: f.regular.clone(), bold: f.bold.clone() }),
        }
    }

    fn px(&self, v: f32) -> Val {
        px(v * self.k)
    }

    fn text(&self, s: &str, size: f32, color: Color, bold: bool) -> impl Bundle {
        let font = crate::theme::font(self.fonts.as_ref(), FontSize::Px(size * self.k), bold);
        (Text::new(s), font, TextColor(color))
    }

    /// Corners of a control inside a panel.
    fn round(&self) -> BorderRadius {
        BorderRadius::all(self.px(ROUND_SMALL))
    }

    /// A meter's track, `height` thick, and its bar at nothing.
    fn meter(&self, p: &mut ChildSpawnerCommands, mut track: Node, height: f32, color: Color, what: impl Bundle) {
        let round = BorderRadius::all(self.px(height / 2.0));
        track.height = self.px(height);
        track.border_radius = round;
        p.spawn((track, BackgroundColor(TRACK))).with_child((
            Node { width: percent(0), height: percent(100), border_radius: round, ..default() },
            BackgroundColor(color),
            what,
        ));
    }
}

/// The compact layout's panel of the selection, there only while something is selected.
#[derive(Component)]
struct SelectionPanel;

/// The build tray in it, there only for a selection that makes something. The full layout's is
/// always there, its buttons empty without one, so nothing on the bar moves.
#[derive(Component)]
struct Tray;

/// In the compact layout, shows the selection's panel with a selection, the build tray with
/// something in it, and only the tray's rows with something in them.
fn selection_panel(
    sim: Res<Sim>,
    sel: Res<Selection>,
    scale: Res<HudScale>,
    mut panels: Query<&mut Visibility, With<SelectionPanel>>,
    mut trays: Query<&mut Node, (With<Tray>, Without<GridButton>)>,
    mut cells: Query<(&GridButton, &mut Node), Without<GridIcon>>,
) {
    for mut v in &mut panels {
        v.set_if_neq(if sel.0.is_empty() { Visibility::Hidden } else { Visibility::Inherited });
    }
    let show = |node: &mut Mut<Node>, used: bool, display: Display| {
        let display = if used { display } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    };
    let menu = build_menu(&sim, &sel);
    for mut node in &mut trays {
        show(&mut node, menu.iter().any(Option::is_some), Display::Grid);
    }
    for (b, mut node) in &mut cells {
        let row = b.0 / 3 * 3;
        let used = !scale.compact || (row..row + 3).any(|i| menu.get(i).is_some_and(Option::is_some));
        show(&mut node, used, Display::Flex);
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn(
    mut commands: Commands,
    sim: Res<Sim>,
    layout: Option<Res<crate::alpha_hud::Layout>>,
    server: Option<Res<AssetServer>>,
    art: Option<Res<HudArt>>,
    fonts: Option<Res<crate::theme::Fonts>>,
    window: Query<&Window>,
    headless: Option<Res<HeadlessScreen>>,
    scale: Res<HudScale>,
    old: Query<Entity, With<HudRoot>>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let world = &sim.world;
    let screen = screen(&window, headless.as_deref());
    let (scale, compact) = (*scale, scale.compact);
    let faction = world.player(sim.local).faction;
    // The clock is shared online; and a phone has no room for the last speed beside the match bar.
    let speeds = if sim.online.is_some() { &[] } else { &SPEEDS[..if compact { 4 } else { 5 }] };
    // The alpha's bar was drawn for a desktop: its buttons are too small for a finger.
    if !compact
        && let (Some(layout), Some(server)) = (layout, server)
        && crate::alpha_hud::spawn(&mut commands, &layout, &server, faction, screen)
    {
        spawn_alpha_extras(&mut commands, scale.over());
        hud_buttons(&mut commands, scale.over(), fonts.as_deref(), art.as_deref(), speeds);
        return;
    }
    let Some(art) = art else { return };
    let trim = art::trim(faction);
    let pen = Pen::new(scale, fonts.as_deref());
    let k = pen.k;
    let sizes = pen.sizes;
    let panel = |node: Node| crate::theme::panel(node, SURFACE, k);

    hud_buttons(&mut commands, if compact { 1.2 * k } else { k }, fonts.as_deref(), Some(&art), speeds);

    // Top centre: the match pill. The local side's tag, the clock, then every other's (dimmed once
    // defeated), each behind a dot in its team colour; a general shows after its faction, where
    // there is room.
    let middle = |top: f32| Node { justify_content: JustifyContent::Center, ..abs(px(0), px(0), pen.px(top), auto()) };
    commands.spawn((root(), middle(sizes.margin))).with_children(|m| {
        let mut pill = Node {
            height: pen.px(34.0),
            padding: UiRect::horizontal(pen.px(16.0)),
            align_items: AlignItems::Center,
            column_gap: pen.px(14.0),
            ..default()
        };
        if compact {
            (pill.height, pill.padding, pill.column_gap) =
                (pen.px(28.0), UiRect::horizontal(pen.px(12.0)), pen.px(10.0));
        }
        m.spawn((panel(pill), HudPanel)).with_children(|t| {
            let label = |p: &g2_sim::Player| match p.general {
                Some(g) if !compact => format!("{} {}", faction_initial(p.faction), world.rules.general(g).name),
                _ => faction_initial(p.faction).to_owned(),
            };
            for (i, p) in world.players().iter().enumerate() {
                let id = g2_sim::PlayerId(i as u8);
                t.spawn(Node { align_items: AlignItems::Center, column_gap: pen.px(6.0), ..default() }).with_children(
                    |side| {
                        side.spawn((
                            Node {
                                width: pen.px(8.0),
                                height: pen.px(8.0),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor(sim.team_color(id)),
                        ));
                        side.spawn((pen.text(&label(p), 14.0, TEXT, true), Field::Tag(id)));
                    },
                );
                if id == sim.local {
                    t.spawn((pen.text("0:00", 19.0, TEXT, true), Field::Clock));
                }
            }
        });
    });
    // Onslaught's wave countdown or the superweapons' under the pill, and the status line (link, placement, pause,
    // speed) under that.
    for (top, field) in [(48.0, Field::Waves), (68.0, Field::Status)] {
        commands.spawn((root(), middle(top))).with_children(|s| {
            s.spawn((pen.text("", 15.0, WARN, true), shadow(), field));
        });
    }

    // Money and power on one strip: over the build tray, on a phone over the minimap.
    let money = |p: &mut ChildSpawnerCommands| {
        let strip = Node {
            height: pen.px(if compact { 24.0 } else { 32.0 }),
            padding: UiRect::horizontal(pen.px(if compact { 8.0 } else { 16.0 })),
            column_gap: pen.px(if compact { 8.0 } else { 22.0 }),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        };
        p.spawn((panel(strip), HudPanel)).with_children(|h| {
            let (sign, size) = if compact { (11.0, 13.0) } else { (14.0, 19.0) };
            h.spawn((pen.text("$0", size, TEXT, true), Field::Money));
            // GLA runs without power: nothing to show.
            if faction.uses_power() {
                h.spawn(Node { align_items: AlignItems::Center, column_gap: pen.px(5.0), ..default() }).with_children(
                    |pw| {
                        pw.spawn((
                            Node { width: pen.px(sign), height: pen.px(sign), ..default() },
                            ImageNode::new(art.icon(Icon::Bolt)).with_color(ACCENT),
                        ));
                        pw.spawn((pen.text("0/0", size - 3.0, TEXT, true), Field::Power));
                        // The compact strip has no room for a meter.
                        if !compact {
                            pen.meter(pw, Node { width: pen.px(64.0), ..default() }, 5.0, ACCENT, Meter::Power);
                        }
                    },
                );
            }
        });
    };

    // Bottom left: the minimap.
    let mut corner = abs(pen.px(sizes.margin), auto(), auto(), pen.px(sizes.margin));
    corner.flex_direction = FlexDirection::Column;
    corner.row_gap = pen.px(6.0);
    commands.spawn((root(), corner)).with_children(|p| {
        if compact {
            money(p);
        }
        p.spawn((panel(Node { padding: UiRect::all(pen.px(BEZEL)), ..default() }), HudPanel)).with_children(|w| {
            w.spawn((
                // The fog layer overshoots the map by part of a cell; the clip cuts it.
                Node {
                    width: pen.px(sizes.minimap),
                    height: pen.px(sizes.minimap),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.10, 0.11, 0.08)),
                MinimapView,
            ));
        });
    });

    let powers: Vec<(usize, g2_sim::defs::Power)> =
        sim.powers().into_iter().enumerate().filter_map(|(slot, p)| Some((slot, p?))).collect();
    let points = points::any(world);
    let buttons = |g: &mut ChildSpawnerCommands| {
        for i in 0..GRID_CELLS {
            grid_button(g, &pen, &art, i);
        }
    };
    let tray = Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::px(sizes.columns() as u16, sizes.cell.0 * k),
        row_gap: pen.px(GAP),
        column_gap: pen.px(GAP),
        ..default()
    };
    // What an armed power or ability waits for.
    let hint = || (pen.text("", 15.0, WARN, true), shadow(), Field::Aim);

    if compact {
        // Beside the minimap: the general's points and the powers, with the hint above them. As
        // many side by side as fit beside the selection's panel, the rest in a row above.
        let tray_left = sizes.left_plate() + 8.0;
        let tile = sizes.power + 4.0;
        let row = ((screen.x / k - tray_left - sizes.right_plate() - 10.0) / tile).floor().max(1.0);
        let rows = ((powers.len() + usize::from(points)) as f32 / row).ceil().max(1.0);
        let mut over = abs(pen.px(tray_left + 4.0), auto(), auto(), pen.px(74.0 + (rows - 1.0) * tile));
        over.width = pen.px(420.0);
        commands.spawn((root(), over)).with_child(hint());
        if points || !powers.is_empty() {
            let mut node = abs(pen.px(tray_left), auto(), auto(), pen.px(sizes.margin));
            (node.column_gap, node.row_gap) = (pen.px(4.0), pen.px(4.0));
            node.padding = UiRect::all(pen.px(6.0));
            node.flex_wrap = FlexWrap::WrapReverse;
            node.align_items = AlignItems::FlexStart;
            node.max_width = pen.px(row * tile + 12.0);
            commands.spawn((root(), panel(node), HudPanel)).with_children(|t| {
                if points {
                    points::tile(t, &pen, &art);
                }
                for (slot, p) in &powers {
                    power_tile(t, &pen, &art, *slot, p);
                }
            });
        }
        // Bottom right: the selection's card, without its portrait, over the build tray, for the
        // battlefield is what there is to see.
        let mut right = abs(auto(), pen.px(sizes.margin), auto(), pen.px(sizes.margin));
        right.flex_direction = FlexDirection::Column;
        right.row_gap = pen.px(4.0);
        right.padding = UiRect::all(pen.px(sizes.pad));
        commands.spawn((root(), panel(right), HudPanel, SelectionPanel, Visibility::Hidden)).with_children(|p| {
            p.spawn(Node { flex_direction: FlexDirection::Column, width: pen.px(sizes.tray()), ..default() })
                .with_children(|c| selection_card(c, &pen, &art, trim));
            p.spawn((tray, Tray)).with_children(buttons);
        });
        return;
    }

    // Bottom centre: the build tray between the minimap and the selection's card, the money on top
    // of it and the hint on top of that.
    let mut middle = abs(pen.px(sizes.left_plate()), pen.px(sizes.right_plate()), auto(), pen.px(sizes.margin));
    middle.flex_direction = FlexDirection::Column;
    middle.align_items = AlignItems::Center;
    middle.row_gap = pen.px(6.0);
    commands.spawn((root(), middle)).with_children(|m| {
        m.spawn(hint());
        money(m);
        m.spawn((panel(Node { padding: UiRect::all(pen.px(sizes.pad)), ..default() }), HudPanel)).with_children(|p| {
            p.spawn(tray).with_children(buttons);
        });
    });

    // Bottom right: the selection's card, and up the edge from it the general's points and the
    // powers, a second column to the left of a full one.
    let mut right = abs(auto(), pen.px(sizes.margin), auto(), pen.px(sizes.margin));
    right.flex_direction = FlexDirection::Column;
    right.align_items = AlignItems::FlexEnd;
    right.row_gap = pen.px(8.0);
    commands.spawn((root(), right)).with_children(|r| {
        // `None` is the points' tile, nearest the card.
        let tiles: Vec<Option<&(usize, g2_sim::defs::Power)>> =
            points.then_some(None).into_iter().chain(powers.iter().map(Some)).collect();
        if !tiles.is_empty() {
            let node = Node {
                flex_direction: FlexDirection::RowReverse,
                align_items: AlignItems::FlexEnd,
                column_gap: pen.px(4.0),
                padding: UiRect::all(pen.px(6.0)),
                ..default()
            };
            r.spawn((panel(node), HudPanel)).with_children(|t| {
                for column in tiles.chunks(POWERS_UP) {
                    let up = Node { flex_direction: FlexDirection::ColumnReverse, row_gap: pen.px(4.0), ..default() };
                    t.spawn(up).with_children(|t| {
                        for tile in column {
                            match tile {
                                None => points::tile(t, &pen, &art),
                                Some((slot, p)) => power_tile(t, &pen, &art, *slot, p),
                            }
                        }
                    });
                }
            });
        }
        let card = Node {
            flex_direction: FlexDirection::Column,
            row_gap: pen.px(6.0),
            width: pen.px(sizes.card + 2.0 * sizes.pad + 2.0),
            min_height: pen.px(sizes.bar()),
            padding: UiRect::all(pen.px(sizes.pad)),
            ..default()
        };
        r.spawn((panel(card), HudPanel)).with_children(|c| selection_card(c, &pen, &art, trim));
    });
}

/// The selection's card: its picture beside its name and health, then its status and what it is
/// training. A phone's has no picture.
fn selection_card(c: &mut ChildSpawnerCommands, pen: &Pen, art: &HudArt, trim: Color) {
    let compact = pen.sizes.compact();
    let small = if compact { 12.0 } else { 13.0 };
    c.spawn(Node { column_gap: pen.px(10.0), ..default() }).with_children(|top| {
        top.spawn((
            Node {
                width: pen.px(PORTRAIT * crate::thumbs::ASPECT),
                height: pen.px(PORTRAIT),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: pen.round(),
                overflow: Overflow::clip(),
                display: if compact { Display::None } else { Display::Flex },
                ..default()
            },
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::auto(trim.mix(&Color::BLACK, 0.55)),
                ColorStop::auto(trim.mix(&Color::BLACK, 0.86)),
            ])),
        ))
        .with_child((
            Node { height: percent(PORTRAIT_GLYPH), aspect_ratio: Some(1.0), ..default() },
            ImageNode::new(art.icon(Icon::Building)),
            Visibility::Hidden,
            Portrait,
        ));
        let names = Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            flex_grow: 1.0,
            flex_basis: px(0),
            row_gap: pen.px(4.0),
            ..default()
        };
        top.spawn(names).with_children(|col| {
            col.spawn((
                pen.text("", if compact { 14.0 } else { 16.0 }, TEXT, true),
                LineHeight::RelativeToFont(1.1),
                Field::SelName,
            ));
            pen.meter(col, Node::default(), 5.0, GOOD, Meter::Health);
        });
    });
    c.spawn((pen.text("", small, MUTED, false), Field::SelInfo));
    // Training: hidden (display none) until the selection has something queued.
    c.spawn((
        Node { flex_direction: FlexDirection::Column, row_gap: pen.px(4.0), display: Display::None, ..default() },
        QueueRow,
    ))
    .with_children(|q| {
        q.spawn((pen.text("", small, TEXT, false), Field::Queue));
        pen.meter(q, Node::default(), 5.0, ACCENT, Meter::Queue);
    });
}

/// One build-tray button, filled by the slot's picture (its class icon until the picture is
/// taken), with its name along the top and price at the foot on a shade, the progress of what the selection is training from it
/// along the bottom edge, and the count queued.
fn grid_button(g: &mut ChildSpawnerCommands, pen: &Pen, art: &HudArt, i: usize) {
    let (_, tall) = pen.sizes.cell;
    let compact = pen.sizes.card == 0.0;
    let (fill, edge) = Face::Empty.colors();
    g.spawn((
        Node {
            height: pen.px(tall),
            padding: UiRect::new(pen.px(7.0), pen.px(4.0), pen.px(if compact { 2.0 } else { 4.0 }), pen.px(4.0)),
            border: UiRect::all(px(1)),
            border_radius: pen.round(),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(edge),
        RelativeCursorPosition::default(),
        GridButton(i),
    ))
    .with_children(|b| {
        // `grid_faces` sizes it for what it shows.
        let picture = abs(auto(), px(0), auto(), px(0));
        b.spawn((picture, ImageNode::new(art.icon(Icon::Vehicle)), Visibility::Hidden, GridGlyph(i)))
            // Dark behind the name and the price, clear between them.
            .with_child((
                abs(px(0), px(0), px(0), px(0)),
                BackgroundGradient::from(LinearGradient::to_bottom(vec![
                    ColorStop::percent(Color::BLACK.with_alpha(0.7), 0.0),
                    ColorStop::percent(Color::BLACK.with_alpha(0.0), 48.0),
                    ColorStop::percent(Color::BLACK.with_alpha(0.0), 62.0),
                    ColorStop::percent(Color::BLACK.with_alpha(0.75), 100.0),
                ])),
                Visibility::Hidden,
                GridShade(i),
            ));
        b.spawn(Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|t| {
            t.spawn((
                pen.text("", 12.5, TEXT, true),
                TextLayout::default(),
                LineHeight::RelativeToFont(1.0),
                shadow(),
                Field::GridCell(i),
            ));
            t.spawn((pen.text("", 12.5, MUTED, true), shadow(), Field::GridCost(i)));
        });
        let mut track = abs(px(0), px(0), auto(), px(0));
        track.height = pen.px(3.0);
        b.spawn(track).with_child((
            Node { width: percent(0), height: percent(100), ..default() },
            BackgroundColor(ACCENT),
            Meter::Grid(i),
        ));
        b.spawn((
            abs(auto(), pen.px(6.0), pen.px(2.0), auto()),
            pen.text("", 13.0, ACCENT, true),
            shadow(),
            GridCount(i),
        ));
    });
}

/// One support-power tile: its icon with its key, a sweep that uncovers the tile as the power
/// recharges, the time left (or that it is ready), and its name under it.
fn power_tile(t: &mut ChildSpawnerCommands, pen: &Pen, art: &HudArt, slot: usize, power: &g2_sim::defs::Power) {
    let face = pen.sizes.power;
    let named = face >= FULL.power;
    let (fill, edge) = Face::Off.colors();
    t.spawn(Node {
        width: pen.px(if named { 72.0 } else { face }),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: pen.px(4.0),
        ..default()
    })
    .with_children(|c| {
        c.spawn((
            Node {
                width: pen.px(face),
                height: pen.px(face),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: pen.round(),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(edge),
            PowerTile(slot as u8),
            HudButton::Power(slot as u8),
            RelativeCursorPosition::default(),
        ))
        .with_children(|f| {
            f.spawn((
                Node {
                    width: pen.px(face - 24.0),
                    height: pen.px(face - 24.0),
                    margin: UiRect::bottom(pen.px(6.0)),
                    ..default()
                },
                ImageNode::new(art.icon(Icon::of_power(&power.kind))),
            ));
            f.spawn((
                Node { border_radius: BorderRadius::all(pen.px(ROUND_SMALL - 1.0)), ..abs(px(0), px(0), px(0), px(0)) },
                BackgroundGradient::default(),
                PowerSweep(slot as u8),
            ));
            f.spawn((
                abs(pen.px(5.0), auto(), pen.px(2.0), auto()),
                pen.text(POWER_LABELS[slot], 11.5, MUTED, true),
                shadow(),
            ));
            let mut foot = abs(px(0), px(0), auto(), pen.px(2.0));
            foot.justify_content = JustifyContent::Center;
            f.spawn(foot).with_child((pen.text("", 13.0, TEXT, true), shadow(), PowerTimer(slot as u8)));
        });
        if named {
            c.spawn((
                pen.text(power.name, 11.5, MUTED, true),
                LineHeight::RelativeToFont(1.0),
                TextLayout::default().with_justify(Justify::Center),
            ));
        }
    });
}

/// One of the alpha bar's power frames, filled like our tray's tiles: the alpha's button art
/// for the power in `slot`, the charging sweep over it, its key in the corner and the time
/// left (or READY, AIM) along the bottom. Hidden while the slot is empty.
pub(crate) fn alpha_power(t: &mut ChildSpawnerCommands, slot: u8, font: TextFont) {
    t.spawn((
        Node { width: percent(100), height: percent(100), ..default() },
        ImageNode::default(),
        AlphaPowerIcon(slot),
        HudButton::Power(slot),
        RelativeCursorPosition::default(),
        Visibility::Hidden,
    ))
    .with_children(|f| {
        f.spawn((abs(px(0), px(0), px(0), px(0)), BackgroundGradient::default(), PowerSweep(slot)));
        f.spawn((
            abs(px(3), auto(), px(1), auto()),
            Text::new(POWER_LABELS[slot as usize]),
            font.clone(),
            TextColor(TEXT),
            shadow(),
        ));
        let mut foot = abs(px(0), px(0), auto(), px(2));
        foot.justify_content = JustifyContent::Center;
        f.spawn(foot).with_child((Text::new(""), font, TextColor(TEXT), shadow(), PowerTimer(slot)));
    });
}

/// Puts each alpha power frame's button art up for the power now in its slot (a perk power
/// fills the frame after the faction's, a level change keeps the name) and hides empty ones.
fn alpha_power_icons(
    mut commands: Commands,
    sim: Res<Sim>,
    server: Option<Res<AssetServer>>,
    mut cells: Query<(Entity, &AlphaPowerIcon, &mut Visibility, &ImageNode)>,
) {
    let Some(server) = server else { return };
    let powers = sim.powers();
    for (e, cell, mut vis, img) in &mut cells {
        let icon = powers.get(cell.0 as usize).copied().flatten().and_then(|p| crate::alpha_hud::power_icon(p.name));
        match icon {
            Some(icon) => {
                let handle = crate::alpha_hud::image(&server, icon);
                if img.image != handle {
                    commands.entity(e).insert(ImageNode::new(handle));
                }
                vis.set_if_neq(Visibility::Inherited);
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// What the alpha bar has no slot for, placed where its own debug and message windows sat:
/// the menu key top-left, the powers and Onslaught waves above the minimap, the
/// status line top-centre, and the selection's name, state and training queue in the
/// bottom-right panel's unit area.
fn spawn_alpha_extras(commands: &mut Commands, k: f32) {
    let mut corner = abs(px(8.0 * k), auto(), auto(), percent(36));
    corner.flex_direction = FlexDirection::Column;
    commands.spawn((root(), corner)).with_children(|p| {
        p.spawn((text("", 13.0 * k, TEXT), shadow(), Field::Powers));
        p.spawn((text("", 13.0 * k, WARN), shadow(), Field::Waves));
    });
    let mut status = abs(percent(50), auto(), px(58.0 * k), auto());
    status.margin = UiRect::left(px(-200.0 * k));
    status.width = px(400.0 * k);
    status.justify_content = JustifyContent::Center;
    commands.spawn((root(), status)).with_children(|s| {
        s.spawn((text("", 14.0 * k, WARN), shadow(), Field::Status));
    });
    // The selection's text sits over the bottom-right panel's unit area (the alpha drew its
    // own unit card there, which this game doesn't have).
    let mut sel = abs(auto(), percent(23), auto(), percent(2));
    sel.flex_direction = FlexDirection::Column;
    sel.width = percent(13);
    sel.row_gap = px(2.0 * k);
    commands.spawn((root(), sel)).with_children(|p| {
        p.spawn((text("", 13.0 * k, TEXT), shadow(), Field::SelName));
        p.spawn((text("", 11.0 * k, MUTED), shadow(), Field::SelInfo));
        p.spawn((
            Node { align_items: AlignItems::Center, column_gap: px(6.0 * k), display: Display::None, ..default() },
            QueueRow,
        ))
        .with_children(|q| {
            q.spawn((text("", 11.0 * k, TEXT), Field::Queue));
            q.spawn((
                Node { width: px(60.0 * k), height: px(6.0 * k), ..default() },
                BackgroundColor(Color::srgb(0.05, 0.05, 0.05)),
            ))
            .with_children(|bar| {
                bar.spawn((
                    Node { width: percent(0), height: percent(100), ..default() },
                    BackgroundColor(ACCENT),
                    Meter::Queue,
                ));
            });
        });
    });
}

/// The alpha's 6×3 ability grid, filled with this game's build slots along its first two
/// rows. Each button is the alpha's build icon for that def, with the price in its corner.
pub(crate) fn alpha_grid(g: &mut ChildSpawnerCommands, w: f32, h: f32) {
    let (cw, ch) = (w / 6.0, h / 3.0);
    for i in 0..GRID_CELLS {
        let (col, row) = (i % 6, i / 6);
        g.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(col as f32 * cw + 1.0),
                top: px(row as f32 * ch + 1.0),
                width: px(cw - 2.0),
                height: px(ch - 2.0),
                align_items: AlignItems::FlexEnd,
                justify_content: JustifyContent::FlexStart,
                padding: UiRect::all(px(2)),
                ..default()
            },
            GridIcon(i),
            GridButton(i),
            Visibility::Hidden,
        ))
        .with_children(|c| {
            c.spawn((text("", 10.0, TEXT), shadow(), Field::GridTag(i)));
        });
    }
}

/// Shows each alpha build button that has something to build, with that slot's icon.
fn grid_icons(
    mut commands: Commands,
    sim: Res<Sim>,
    sel: Res<Selection>,
    server: Option<Res<AssetServer>>,
    mut cells: Query<(Entity, &GridIcon, &mut Visibility, Option<&ImageNode>)>,
) {
    let Some(server) = server else { return };
    let menu = build_menu(&sim, &sel);
    for (e, cell, mut vis, img) in &mut cells {
        let want = menu.get(cell.0).and_then(Option::as_ref).and_then(|slot| slot.icon(sim.world.rules));
        match want {
            Some(icon) => {
                let handle = crate::alpha_hud::image(&server, icon);
                if img.is_none_or(|i| i.image != handle) {
                    commands.entity(e).insert(ImageNode::new(handle));
                }
                vis.set_if_neq(Visibility::Inherited);
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// The bottom bar's portrait: the selected unit's or building's own portrait, else the
/// faction's general.
fn selection_portrait(
    sim: Res<Sim>,
    sel: Res<Selection>,
    server: Option<Res<AssetServer>>,
    mut slot: Query<(&crate::alpha_hud::PortraitSlot, &mut ImageNode)>,
) {
    let (Some(server), Ok((general, mut img))) = (server, slot.single_mut()) else { return };
    let world = &sim.world;
    let focus = sel.0.first().and_then(|&id| world.entity(id));
    let want = focus
        .and_then(|e| crate::alpha_hud::icon_for(world.rules.def(e.def).name))
        .map_or_else(|| general.0.clone(), |(_, portrait)| crate::alpha_hud::image(&server, portrait));
    if img.image != want {
        img.image = want;
    }
}

/// Fills the meters: power drawn of supplied (red over supply), the selection's health (green,
/// yellow, red as the world bars), the first training item's progress, and that progress again
/// along the build button it came from.
fn meters(sim: Res<Sim>, sel: Res<Selection>, mut bars: Query<(&Meter, &mut Node, &mut BackgroundColor)>) {
    let world = &sim.world;
    let me = world.player(sim.local);
    let focus = sel.0.first().and_then(|&id| world.entity(id));
    let training = focus
        .and_then(|e| e.queue.first())
        .map(|p| (p.item, p.progress as f32 / world.item_ticks(p.item).max(1) as f32));
    let menu = build_menu(&sim, &sel);
    for (meter, mut node, mut color) in &mut bars {
        let frac = match *meter {
            Meter::Power => {
                let over = me.power_drain > me.power_supply;
                color.set_if_neq(BackgroundColor(if over { BAD } else { ACCENT }));
                me.power_drain as f32 / me.power_supply.max(1) as f32
            }
            Meter::Health => focus.map_or(0.0, |e| {
                let f = e.hp as f32 / world.max_hp(e).max(1) as f32;
                color.set_if_neq(BackgroundColor(health_color(f)));
                f
            }),
            Meter::Queue => training.map_or(0.0, |(_, f)| f),
            Meter::Grid(i) => match (training, menu.get(i).and_then(Option::as_ref)) {
                (Some((item, f)), Some(&slot)) if slot.is(item) => f,
                _ => 0.0,
            },
        };
        let width = percent(frac.clamp(0.0, 1.0) * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
}

/// Health bar colour: green above half, yellow above a quarter, red below.
fn health_color(frac: f32) -> Color {
    if frac > 0.5 {
        GOOD
    } else if frac > 0.25 {
        WARN
    } else {
        BAD
    }
}

/// Sets each build-tray button's face and picture from its slot: off when empty or
/// unaffordable, pressed while held or while its building is being placed, lit under the
/// cursor; and the count of its item in the selection's queue. A def's picture is its model
/// (`thumbs.rs`), its class icon until that is taken; an upgrade's is the upgrade icon.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn grid_faces(
    sim: Res<Sim>,
    sel: Res<Selection>,
    placing: Res<Placement>,
    art: Option<Res<HudArt>>,
    mut thumbs: Option<ResMut<crate::thumbs::Thumbs>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    forced: Option<Res<crate::tooltip::HoverSlot>>,
    mut faces: Query<(&GridButton, &RelativeCursorPosition, &mut BackgroundColor, &mut BorderColor), Without<GridIcon>>,
    mut glyphs: Query<(&GridGlyph, &mut ImageNode, &mut Node, &mut Visibility), Without<GridButton>>,
    mut counts: Query<(&GridCount, &mut Text)>,
    mut shades: Query<(&GridShade, &mut Visibility), Without<GridGlyph>>,
) {
    let Some(art) = art else { return };
    let world = &sim.world;
    let credits = world.player(sim.local).credits;
    let menu = build_menu(&sim, &sel);
    let held = mouse.is_some_and(|m| m.pressed(MouseButton::Left));
    let queue = sel.0.first().and_then(|&id| world.entity(id)).map_or(&[][..], |e| &e.queue[..]);
    // An upgrade being researched here is paid for: its button stays lit, whatever the credits.
    let researching = |slot: Slot| matches!(slot, Slot::Upgrade(_)) && queue.iter().any(|p| slot.is(p.item));
    let focus = sel.0.first().and_then(|&id| world.entity(id));
    let usable = |i: usize| {
        menu.get(i).and_then(Option::as_ref).is_some_and(|&slot| {
            if let (Slot::Ability(_, n), Some(e)) = (slot, focus)
                && unready(world, e, n).is_some()
            {
                return switched(world, e, n);
            }
            let open = !matches!(slot, Slot::Def(d) if locked(world, sim.local, d).is_some());
            open && (researching(slot) || slot_cost(&sim, slot) <= credits)
        })
    };
    let mut pictured = [false; GRID_CELLS];
    let mut states = [Face::Off; GRID_CELLS];
    for (button, cursor, mut fill, mut edge) in &mut faces {
        let slot = menu.get(button.0).copied().flatten();
        // A headless shot's `--hover-slot` lights its button as the cursor would.
        let over = cursor.cursor_over() || forced.as_ref().is_some_and(|f| f.0 == button.0);
        let face = match slot {
            None => Face::Empty,
            Some(Slot::Def(d)) if placing.0 == Some(d) => Face::Pressed,
            Some(Slot::Ability(_, n)) if focus.is_some_and(|e| switched(world, e, n)) => Face::Pressed,
            _ if !usable(button.0) => Face::Off,
            _ if over && held => Face::Pressed,
            _ if over => Face::Hover,
            _ => Face::Idle,
        };
        if let Some(s) = states.get_mut(button.0) {
            *s = face;
        }
        let (back, rim) = face.colors();
        fill.set_if_neq(BackgroundColor(back));
        edge.set_if_neq(BorderColor::all(rim));
    }
    for (glyph, mut img, mut node, mut vis) in &mut glyphs {
        let Some(&slot) = menu.get(glyph.0).and_then(Option::as_ref) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let picture = match (slot, thumbs.as_deref_mut()) {
            (Slot::Def(d), Some(t)) => t.get(crate::thumbs::Key::of(&sim, d, Some(sim.local))),
            (_, Some(t)) => {
                slot.ability_icon(world.rules).and_then(|i| t.get(crate::thumbs::Key::of(&sim, i.1?, Some(sim.local))))
            }
            _ => None,
        };
        let tint = match picture {
            Some(_) => picture_tint(states.get(glyph.0).copied().unwrap_or(Face::Off)),
            // An unaffordable button's icon fades with its face.
            None if usable(glyph.0) => Color::WHITE,
            None => Color::srgba(1.0, 1.0, 1.0, 0.35),
        };
        pictured[glyph.0] = picture.is_some();
        // A picture fills the button; an icon stands at its right, clear of the name.
        let (wide, right) = if picture.is_some() { (percent(100), px(0)) } else { (Val::Auto, percent(4)) };
        let (tall, ratio) = if picture.is_some() { (percent(100), None) } else { (percent(66), Some(1.0)) };
        if node.height != tall {
            (node.width, node.right, node.height, node.aspect_ratio) = (wide, right, tall, ratio);
        }
        let want = picture.unwrap_or_else(|| {
            art.icon(match slot {
                Slot::Def(d) => Icon::of_def(world.rules.def(d)),
                Slot::Upgrade(_) => Icon::Upgrade,
                Slot::Ability(..) => slot.ability_icon(world.rules).map_or(Icon::Upgrade, |i| i.0),
                Slot::Cancel | Slot::Sell => Icon::Building,
            })
        });
        if img.image != want {
            img.image = want;
        }
        if img.color != tint {
            img.color = tint;
        }
        vis.set_if_neq(Visibility::Inherited);
    }
    for (shade, mut vis) in &mut shades {
        vis.set_if_neq(if pictured[shade.0] { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (count, mut t) in &mut counts {
        let n = menu
            .get(count.0)
            .and_then(Option::as_ref)
            .map_or(0, |&slot| queue.iter().filter(|p| slot.is(p.item)).count());
        let want = if n > 0 { format!("{n}") } else { String::new() };
        if t.0 != want {
            t.0 = want;
        }
    }
}

/// Each support-power tile: lit when ready, pressed while being aimed, dim while recharging
/// or unavailable; a dark sweep over the part of the charge still to come (clockwise from
/// the top, as a clock hand); and the time left, READY, or AIM.
#[allow(clippy::type_complexity)]
fn power_tiles(
    sim: Res<Sim>,
    aim: Option<Res<PowerAim>>,
    mut faces: Query<(&PowerTile, &mut BackgroundColor, &mut BorderColor)>,
    mut sweeps: Query<(&PowerSweep, &mut BackgroundGradient)>,
    mut timers: Query<(&PowerTimer, &mut Text, &mut TextColor)>,
) {
    let aim = aim.and_then(|a| a.0);
    let powers = sim.powers();
    let wait = |slot: u8| sim.power_wait(slot);
    for (tile, mut fill, mut edge) in &mut faces {
        let face = match wait(tile.0) {
            _ if aim == Some(tile.0) => Face::Pressed,
            _ if sim.can_aim(tile.0) => Face::Hover,
            Some(_) => Face::Idle,
            None => Face::Off,
        };
        let (back, rim) = face.colors();
        fill.set_if_neq(BackgroundColor(back));
        edge.set_if_neq(BorderColor::all(rim));
    }
    for (sweep, mut grad) in &mut sweeps {
        // A charge runs `first_ticks` at the start and `cooldown_ticks` after each use (the
        // same figure for every power so far); the longer one keeps the sweep from jumping.
        let total =
            powers.get(sweep.0 as usize).copied().flatten().map_or(1, |p| p.cooldown_ticks.max(p.first_ticks).max(1));
        let left = match wait(sweep.0) {
            Some(t) => (t as f32 / total as f32).min(1.0),
            None => 1.0,
        };
        let shade = Color::srgba(0.0, 0.0, 0.0, 0.55);
        let want = if left <= 0.0 {
            BackgroundGradient::default()
        } else {
            // The charged part is clear, with a glow in the accent fading in behind the
            // hand so the sweep reads on a dark tile; the part still to charge is shaded.
            let done = (1.0 - left) * std::f32::consts::TAU;
            BackgroundGradient::from(ConicGradient::new(
                UiPosition::CENTER,
                vec![
                    AngularColorStop::new(Color::NONE, 0.0),
                    AngularColorStop::new(ACCENT.with_alpha(0.0), (done - 0.9).max(0.0)),
                    AngularColorStop::new(ACCENT.with_alpha(0.35), done),
                    AngularColorStop::new(shade, done),
                    AngularColorStop::new(shade, std::f32::consts::TAU),
                ],
            ))
        };
        if *grad != want {
            *grad = want;
        }
    }
    for (timer, mut t, mut color) in &mut timers {
        let (want, c) = match wait(timer.0) {
            _ if aim == Some(timer.0) => ("Aim".to_owned(), WARN),
            Some(0) => ("Ready".to_owned(), ACCENT),
            // At work, and it goes where it is sent.
            Some(_) if sim.can_aim(timer.0) => ("Steer".to_owned(), ACCENT),
            Some(w) => {
                let s = w.div_ceil(TICKS_PER_SECOND);
                (format!("{}:{:02}", s / 60, s % 60), TEXT)
            }
            None => ("–".to_owned(), FAINT),
        };
        if t.0 != want {
            t.0 = want;
        }
        color.set_if_neq(TextColor(c));
    }
}

/// The selection card's picture of the selected entity's model in its owner's colours
/// (`thumbs.rs`), filling its tile; until that is taken, the silhouette of its class, tinted
/// toward the faction trim. Hidden without a selection.
#[allow(clippy::type_complexity)]
fn portrait(
    sim: Res<Sim>,
    sel: Res<Selection>,
    art: Option<Res<HudArt>>,
    mut thumbs: Option<ResMut<crate::thumbs::Thumbs>>,
    mut icon: Query<(&mut ImageNode, &mut Node, &mut Visibility), With<Portrait>>,
) {
    let Some(art) = art else { return };
    let world = &sim.world;
    let focus = sel.0.first().and_then(|&id| world.entity(id));
    let Ok((mut img, mut node, mut vis)) = icon.single_mut() else { return };
    let Some(e) = focus else {
        // Nothing selected: the general's star.
        vis.set_if_neq(Visibility::Inherited);
        let star = art.icon(Icon::Star);
        if img.image != star {
            img.image = star;
            img.color = art::trim(world.player(sim.local).faction);
            (node.height, node.aspect_ratio) = (percent(PORTRAIT_GLYPH), Some(1.0));
        }
        return;
    };
    {
        vis.set_if_neq(Visibility::Inherited);
        let picture = thumbs.as_deref_mut().and_then(|t| t.get(crate::thumbs::Key::of_entity(&sim, e)));
        let (want, tint, side) = match picture {
            Some(p) => (p, Color::WHITE, (percent(100), Some(crate::thumbs::ASPECT))),
            None => (
                art.icon(Icon::of_def(world.rules.def(e.def))),
                Color::WHITE.mix(&art::trim(world.player(sim.local).faction), 0.3),
                (percent(PORTRAIT_GLYPH), Some(1.0)),
            ),
        };
        if img.image != want {
            img.image = want;
        }
        if img.color != tint {
            img.color = tint;
        }
        if (node.height, node.aspect_ratio) != side {
            (node.height, node.aspect_ratio) = side;
        }
    }
}

/// How tall the portrait is.
const PORTRAIT: f32 = 66.0;
/// The portrait silhouette's share of its tile.
const PORTRAIT_GLYPH: f32 = 82.0;

/// A build-tray picture's tint by its button's face: as it is when idle, a little lifted under
/// the cursor, darker while held, and dim and faded when off, so the face's state still reads
/// over a colourful picture (the UI tint multiplies, so "off" can only dim, not desaturate).
/// The tint multiplies in linear light: sRGB 0.7 lets through under half of it.
fn picture_tint(face: Face) -> Color {
    match face {
        Face::Idle => Color::WHITE,
        Face::Hover => Color::srgb(1.12, 1.12, 1.12),
        Face::Pressed => Color::srgb(0.82, 0.82, 0.82),
        Face::Off | Face::Empty => Color::srgba(0.7, 0.7, 0.7, 0.7),
    }
}

/// One entry of the build grid: a building to place, a unit to train, an upgrade to research,
/// or (for a foundation of ours) cancelling it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Slot {
    Def(g2_sim::DefId),
    Upgrade(g2_sim::defs::UpgradeId),
    Cancel,
    /// What the selected do on command, by the slot of `Def::abilities`.
    Ability(g2_sim::DefId, u8),
    /// Selling the building, always the last cell of the grid's rows in use; asks for a second click.
    Sell,
}

impl Slot {
    pub(crate) fn name(self, rules: &g2_sim::Rules) -> &'static str {
        match self {
            Slot::Def(d) => rules.def(d).name,
            Slot::Upgrade(u) => rules.upgrade(u).name,
            Slot::Ability(d, n) => rules.def(d).abilities[n as usize].name,
            Slot::Cancel => "Cancel construction",
            Slot::Sell => "Sell building",
        }
    }

    /// The alpha's icon for the slot, under `ui/images/`.
    fn icon(self, rules: &g2_sim::Rules) -> Option<&'static str> {
        match self {
            Slot::Def(d) => crate::alpha_hud::icon_for(rules.def(d).name).map(|(icon, _)| icon),
            Slot::Upgrade(u) => crate::alpha_hud::upgrade_icon(rules.upgrade(u).name),
            Slot::Ability(..) => Some("AbilitiesUpgrades/AdvancedOrdinance"),
            Slot::Cancel | Slot::Sell => None,
        }
    }

    /// Whether a production queue item is this slot's.
    pub(crate) fn is(self, item: Product) -> bool {
        match (self, item) {
            (Slot::Def(d), Product::Unit(u)) => d == u,
            (Slot::Upgrade(a), Product::Upgrade(b)) => a == b,
            _ => false,
        }
    }

    /// The queue item a right click on the slot cancels.
    pub(crate) fn product(self) -> Option<Product> {
        match self {
            Slot::Def(d) => Some(Product::Unit(d)),
            Slot::Upgrade(u) => Some(Product::Upgrade(u)),
            Slot::Ability(..) | Slot::Cancel | Slot::Sell => None,
        }
    }

    /// The picture of an ability: what comes of it, or what sort of thing it is.
    fn ability_icon(self, rules: &g2_sim::Rules) -> Option<(Icon, Option<g2_sim::DefId>)> {
        use g2_sim::defs::{AbilityKind, Act};
        let Slot::Ability(d, n) = self else { return None };
        Some(match rules.def(d).abilities[n as usize].kind {
            AbilityKind::Refit { into: what, .. } | AbilityKind::Drone { drone: what, .. } => {
                (Icon::of_def(rules.def(what)), Some(what))
            }
            AbilityKind::Scan { .. } | AbilityKind::Spy { .. } => (Icon::Recon, None),
            AbilityKind::Earn { .. } => (Icon::Supply, None),
            AbilityKind::Switch if rules.def(d).is_building() => (Icon::Power, None),
            AbilityKind::Switch | AbilityKind::Salvo { .. } => (Icon::Missile, None),
            AbilityKind::Detonate { .. } | AbilityKind::TouchOff | AbilityKind::Lay { .. } => (Icon::Barrage, None),
            AbilityKind::Clear { .. } => (Icon::Dozer, None),
            AbilityKind::Fit { what, .. } => (
                match what {
                    g2_sim::defs::Fitting::Rods { .. } => Icon::Power,
                    g2_sim::defs::Fitting::Netting => Icon::Cloak,
                    g2_sim::defs::Fitting::Mines { .. } => Icon::Barrage,
                },
                None,
            ),
            AbilityKind::Plan(plan) => (
                match plan {
                    g2_sim::defs::Plan::Bombardment => Icon::Barrage,
                    g2_sim::defs::Plan::Hold => Icon::Defense,
                    g2_sim::defs::Plan::Search => Icon::Recon,
                },
                None,
            ),
            AbilityKind::Act { act, .. } => (
                match act {
                    Act::Capture => Icon::Building,
                    Act::Disguise => Icon::Cloak,
                    Act::Steal { .. } => Icon::Supply,
                    Act::Hijack | Act::Unman | Act::Rig { .. } | Act::Tow => Icon::Vehicle,
                    Act::Bug { .. } => Icon::Recon,
                    Act::Disable { .. } => Icon::Power,
                    Act::Charge { .. } | Act::Trap { .. } | Act::Sabotage { .. } => Icon::Barrage,
                    Act::Knife { .. } | Act::Storm => Icon::Infantry,
                },
                None,
            ),
        })
    }
}

/// Whether the ability in `slot` of `e`, one of the local player's, is on: a plan in force or on
/// its way, a weapon or an overcharge switched to.
fn switched(world: &g2_sim::World, e: &g2_sim::Entity, slot: u8) -> bool {
    use g2_sim::defs::AbilityKind;
    match world.rules.def(e.def).abilities.get(slot as usize).map(|a| a.kind) {
        Some(AbilityKind::Switch) => e.switched,
        Some(AbilityKind::Plan(p)) => e.plan.is_some_and(|now| now.0 == p),
        _ => false,
    }
}

/// Why the local player's `e` can't use ability `slot` now, in a word for its button: the upgrade
/// it takes, the time until it is ready, a dash where it makes no sense. `None`: it can.
fn unready(world: &g2_sim::World, e: &g2_sim::Entity, slot: u8) -> Option<String> {
    let a = world.rules.def(e.def).abilities.get(slot as usize)?;
    if let Some(u) = a.needs.filter(|u| !e.owner.is_some_and(|o| world.player(o).upgrades.contains(u))) {
        let _ = u;
        return Some("Research".into());
    }
    match world.ability_wait(e, slot) {
        Some(0) if e.fitting.is_some() && a.kind.price() > 0 => Some("At it".into()),
        Some(0) if !world.fit_for(e, a.kind) => Some(if switched(world, e, slot) { "On" } else { "Has one" }.into()),
        Some(0) => None,
        Some(left) => Some(clock(left.next_multiple_of(TICKS_PER_SECOND))),
        None => Some(String::new()),
    }
}

/// What the selection can build, train or research right now, in grid order: a building's
/// units first (with the local player's general's), then its upgrades not yet researched or
/// queued anywhere else. One queued at this building keeps its button until it is done, so
/// the button shows its progress and a right click on it cancels it, as a unit's does.
pub(crate) fn build_menu(sim: &Sim, sel: &Selection) -> Vec<Option<Slot>> {
    let world = &sim.world;
    let Some(e) = sel.0.first().and_then(|&id| world.entity(id)) else { return Vec::new() };
    let d = world.rules.def(e.def);
    let ours = e.owner == Some(sim.local);
    if !e.is_complete() {
        return if ours && e.construction.is_some() { vec![Some(Slot::Cancel)] } else { Vec::new() };
    }
    let mut menu: Vec<Option<Slot>> =
        world.offers_of(sim.local, e.def).into_iter().map(|d| Some(Slot::Def(d))).collect();
    let can = (0..d.abilities.len() as u8).map(|n| Some(Slot::Ability(e.def, n)));
    if d.is_unit() {
        if ours {
            menu.extend(can);
        }
        return menu;
    }
    let open = |u| queued_here(e, u) || !world.researched_or_queued(sim.local, u);
    menu.extend(d.researches.iter().filter(|&&u| open(u)).map(|&u| Some(Slot::Upgrade(u))));
    if ours {
        menu.extend(can);
    }
    if ours && world.sale_price(e.id).is_some() {
        // Always the last cell, so it is never where a thing to build was.
        menu.resize(menu.len().max(GRID_CELLS - 1), None);
        menu.push(Some(Slot::Sell));
    }
    menu
}

/// Cells in the build grid: two rows of six, a phone's four of three.
const GRID_CELLS: usize = 12;

/// Why `player` can't have a `def` yet, whatever their money: in a word for its button, and in
/// a sentence for its tooltip.
pub(crate) fn locked(world: &g2_sim::World, player: g2_sim::PlayerId, def: g2_sim::DefId) -> Option<(String, String)> {
    let rules = world.rules;
    let d = rules.def(def);
    if let Some(s) = d.science.filter(|_| !world.unlocked(player, def)) {
        let s = rules.science(s);
        return Some(("Points".into(), format!("Takes a general's point: {} (B)", s.name)));
    }
    let short = |b: g2_sim::DefId| {
        let name = rules.def(b).name;
        name.split_once(' ').map_or(name, |(_, rest)| rest)
    };
    let standing = |b: &g2_sim::DefId| {
        world.entities().any(|e| e.owner == Some(player) && e.def == *b && e.is_complete() && e.hp > 0)
    };
    let group = d.needs.iter().find(|g| !g.iter().any(standing));
    if let Some(group) = group {
        let a = |n: &str| format!("{} {n}", if n.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" });
        let names: Vec<String> = group.iter().map(|&b| a(short(b))).collect();
        return Some((short(group[0]).into(), format!("Needs {} first", names.join(" or "))));
    }
    (d.unique && world.has_or_trains(player, def)).then(|| ("Only one".into(), "Only one of it at a time".into()))
}

/// Whether `upgrade` is in `building`'s own production queue.
pub(crate) fn queued_here(building: &g2_sim::Entity, upgrade: g2_sim::defs::UpgradeId) -> bool {
    building.queue.iter().any(|p| p.item == Product::Upgrade(upgrade))
}

/// What a slot costs the local player (a cancel pays back instead: 0 here).
fn slot_cost(sim: &Sim, slot: Slot) -> i64 {
    match slot {
        Slot::Def(d) => sim.world.cost_of(d).credits,
        Slot::Upgrade(u) => sim.world.rules.upgrade(u).cost.credits,
        Slot::Ability(d, n) => sim.world.rules.def(d).abilities[n as usize].kind.price(),
        Slot::Cancel | Slot::Sell => 0,
    }
}

/// What cancelling the selected foundation pays back, its price in full, or selling the
/// selected building.
pub(crate) fn refund(sim: &Sim, sel: &Selection) -> Option<i64> {
    let e = sel.0.first().and_then(|&id| sim.world.entity(id))?;
    if e.construction.is_none() {
        return sim.world.sale_price(e.id);
    }
    Some(sim.world.cost_of(e.def).credits)
}

pub(crate) fn clock(ticks: u32) -> String {
    let s = ticks / TICKS_PER_SECOND;
    match s / 3600 {
        0 => format!("{}:{:02}", s / 60, s % 60),
        h => format!("{h}:{:02}:{:02}", (s / 60) % 60, s % 60),
    }
}

/// "Wave 3/10 in 0:41", or "Last wave" once every wave is out; `None` without an
/// `Onslaught` opponent.
fn onslaught_status(world: &g2_sim::World) -> Option<String> {
    use g2_sim::onslaught::{WAVES, next_wave};
    let onslaught = (0..world.players().len()).any(|i| {
        let p = g2_sim::PlayerId(i as u8);
        world.ai_level(p) == Some(g2_sim::AiLevel::Onslaught) && !world.player(p).defeated
    });
    onslaught.then(|| match next_wave(world.tick()) {
        Some((k, at)) => format!("Wave {}/{WAVES} in {}", k + 1, clock(at - world.tick())),
        None => "Last wave: hold out".into(),
    })
}

/// Every side's superweapon and how long until it can fire, as Zero Hour shows them to all:
/// "APA Nuclear Silo 4:12  ·  EU Orbital Cannon ready". `None` while nobody has one.
fn superweapons(world: &g2_sim::World) -> Option<String> {
    let rules = world.rules;
    let mut lines = Vec::new();
    for i in 0..world.players().len() {
        let p = g2_sim::PlayerId(i as u8);
        for (slot, power) in world.powers_of(p).into_iter().enumerate() {
            let Some(def) = power.and_then(|p| p.requires).map(|d| rules.def(d)) else { continue };
            if def.role() != Some(g2_sim::BuildingRole::Superweapon) {
                continue;
            }
            if world.player(p).defeated {
                continue;
            }
            // Each stands for itself, the first ready first; those ready are counted.
            let mut waits: Vec<u32> = world.launchers(p, slot as u8).into_iter().map(|l| l.1).collect();
            waits.sort_unstable();
            let ready = waits.iter().filter(|w| **w == 0).count();
            let ready = match ready {
                0 => None,
                1 => Some("ready".to_owned()),
                n => Some(format!("{n} ready")),
            };
            // Rounded up, as on the power's tile.
            let left = waits.into_iter().filter(|w| *w > 0).map(|t| clock(t.next_multiple_of(TICKS_PER_SECOND)));
            let all: Vec<String> = ready.into_iter().chain(left).collect();
            if !all.is_empty() {
                lines.push(format!("{} {}", def.name, all.join(", ")));
            }
        }
    }
    (!lines.is_empty()).then(|| lines.join("  ·  "))
}

/// The line shown while an aimed ability of the selection is armed: "Capture: click an enemy".
/// `None` while a power is armed (its own line says so).
fn aim_label(sim: &Sim, sel: &Selection, aim: u8) -> Option<String> {
    use g2_sim::defs::AbilityAim;
    let world = &sim.world;
    let defs = || sel.0.iter().filter_map(|&id| world.entity(id)).map(|e| world.rules.def(e.def));
    if aim == crate::input::GUARD {
        return Some("Guard: click a spot, or who to go along with".to_owned());
    }
    let slot = aim.checked_sub(crate::input::ABILITY)? as usize;
    let a = defs().find_map(|d| d.abilities.get(slot))?;
    let at = match a.kind.aim() {
        AbilityAim::At(_) => "the ground",
        AbilityAim::Do(_, act) if act.any_side() => "a vehicle",
        _ => "an enemy",
    };
    Some(format!("{}: click {at}", a.name))
}

#[allow(clippy::too_many_arguments)]
fn update_fields(
    sim: Res<Sim>,
    ui: Option<Res<crate::menu::Ui>>,
    frozen: Option<Res<crate::view::FreezeEffects>>,
    sel: Res<Selection>,
    placing: Res<Placement>,
    aim: Option<Res<PowerAim>>,
    touch: Option<Res<crate::touch::Touch>>,
    settings: Res<crate::settings::Settings>,
    mut fields: Query<(&Field, &mut Text, &mut TextColor)>,
    mut queue_row: Query<&mut Node, With<QueueRow>>,
) {
    let aim = aim.and_then(|a| a.0);
    let world = &sim.world;
    let rules = world.rules;
    let me = world.player(sim.local);
    let focus = sel.0.first().and_then(|&id| world.entity(id));
    if let Ok(mut row) = queue_row.single_mut() {
        let training = focus.is_some_and(|e| !e.queue.is_empty());
        row.display = if training { Display::Flex } else { Display::None };
    }
    let menu = build_menu(&sim, &sel);
    for (field, mut t, mut color) in &mut fields {
        match field {
            Field::Clock => t.0 = clock(world.tick()),
            Field::Tag(_) => {}
            Field::Power => {
                t.0 = format!("{}/{}", me.power_drain, me.power_supply);
                color.set_if_neq(TextColor(if me.power_drain > me.power_supply { BAD } else { TEXT }));
            }
            Field::PowerFigures => {
                t.0 =
                    if me.faction.uses_power() { format!("{}/{}", me.power_drain, me.power_supply) } else { "-".into() }
            }
            Field::Money => t.0 = format!("${}", thousands(me.credits)),
            Field::Powers => {
                // One line per power, its key first: ready, recharging, or being aimed.
                let lines: Vec<String> = sim
                    .powers()
                    .iter()
                    .enumerate()
                    .filter_map(|(slot, p)| {
                        let (p, key) = (p.as_ref()?, POWER_LABELS.get(slot)?);
                        let name = p.name;
                        Some(match sim.power_wait(slot as u8) {
                            _ if aim == Some(slot as u8) => format!("{name}: click to aim"),
                            Some(0) => format!("{key}  {name}  ready"),
                            Some(t) => format!("{key}  {name}  {}", clock(t)),
                            None => return None,
                        })
                    })
                    .chain(aim.and_then(|a| aim_label(&sim, &sel, a)))
                    .collect();
                t.0 = lines.join("\n");
            }
            Field::Aim => {
                let power = |slot: u8| sim.powers().get(slot as usize).copied().flatten();
                t.0 = match aim {
                    Some(a) if a >= crate::input::GUARD => aim_label(&sim, &sel, a).unwrap_or_default(),
                    Some(slot) => power(slot).map_or(String::new(), |p| format!("{}: click to aim", p.name)),
                    None => String::new(),
                }
            }
            Field::Waves => t.0 = onslaught_status(world).or_else(|| superweapons(world)).unwrap_or_default(),
            Field::Status => {
                // The end screen and the Esc pause menu announce themselves; Space pauses
                // with no menu, so that one needs its label here. A network problem comes
                // first: the match is stuck until it clears, or for good.
                let menu_open = ui.as_ref().is_some_and(|u| u.paused || u.screen != crate::menu::Screen::Match);
                let link = sim.online.as_ref().and_then(|n| n.status(world));
                t.0 = match (link, world.winner(), sim.speed, placing.0) {
                    (Some(s), _, _, _) => s,
                    (_, Some(_), _, _) => String::new(),
                    // Against the computer alone that is the end; here the others play on.
                    _ if sim.online.is_some() && world.player(sim.local).defeated => {
                        "You are beaten. The others play on".into()
                    }
                    // The tray says CANCEL, and a phone has no room for more.
                    (_, _, _, Some(_)) if touch.as_ref().is_some_and(|t| t.active) => String::new(),
                    (_, _, _, Some(def)) => {
                        format!("Place {}  ·  drag to turn it  ·  Esc cancels", rules.def(def).name)
                    }
                    // Screenshot mode freezes the frame; a "Paused" label there would be a lie.
                    (_, _, 0, _) if !menu_open && frozen.is_none() => "Paused".into(),
                    (_, _, 0 | 1, _) => String::new(),
                    (_, _, s, _) => format!("{s}x speed"),
                }
            }
            Field::SelName => {
                t.0 = match (sel.0.len(), focus) {
                    (0, _) | (_, None) => me.general.map_or(me.faction.name(), |g| rules.general(g).name).to_owned(),
                    (1, Some(e)) => crate::view::house(&sim, e).map_or(rules.def(e.def).name, |h| h.name()).to_owned(),
                    (n, Some(_)) => format!("{n} units"),
                }
            }
            Field::SelInfo => {
                t.0 = focus.map_or(String::new(), |e| {
                    let d = rules.def(e.def);
                    // A last sliver still counts as one.
                    let shown = |hp: i32| (hp + g2_sim::defs::HP_SCALE - 1) / g2_sim::defs::HP_SCALE;
                    let mut s = format!("{}/{}", shown(e.hp), shown(world.max_hp(e)));
                    if d.veterancy.is_some() {
                        s += &format!("  ·  {}", rank_label(world.rank(e)));
                    }
                    if e.massed {
                        s += "  ·  Horde";
                    }
                    if let Some(done) = e.construction {
                        s += &format!("  ·  building {}%", done * 100 / world.build_ticks_of(e.def));
                    }
                    if let Class::Building { power, .. } = d.class
                        && power < 0
                        && e.is_complete()
                    {
                        s += if e.powered { "  ·  powered" } else { "  ·  no power" };
                    }
                    if e.cargo > 0 {
                        s += &format!("  ·  carrying ${}", e.cargo);
                    }
                    if d.deploy.is_some() {
                        use g2_sim::entity::DeployState;
                        s += match e.deploy {
                            DeployState::Packed => "  ·  mobile (T: deploy)",
                            DeployState::Deploying(_) => "  ·  setting up",
                            DeployState::Deployed => "  ·  deployed (T: pack up)",
                            DeployState::Packing(_) => "  ·  packing up",
                        };
                    }
                    let ready = |name: &str, at: u32| {
                        let secs = at.saturating_sub(world.tick()).div_ceil(TICKS_PER_SECOND);
                        format!("  ·  {} {}:{:02}", name.to_lowercase(), secs / 60, secs % 60)
                    };
                    if let Some((what, at)) = e.fitting.filter(|_| e.owner == Some(sim.local)) {
                        s += &ready(rules.def(what).name, at);
                    }
                    if let Some((standing, men)) = world.crew(e) {
                        s += &format!("  ·  crew {standing}/{men}");
                    }
                    s += &crate::fx::status_text(world, e);
                    if let Some(g) = d.garrison {
                        let n = world.occupants(e.id).len();
                        s += &format!("  ·  garrison {n}/{}", g.capacity);
                        if n > 0 && e.owner == Some(sim.local) {
                            s += " (E: evacuate)";
                        }
                    }
                    if d.stealth {
                        s += if world.hidden(e) { "  ·  stealthed" } else { "  ·  revealed" };
                    } else if world.hidden(e) {
                        s += "  ·  cloaked";
                    }
                    s
                })
            }
            Field::Queue => {
                t.0 = focus.and_then(|e| e.queue.first()).map_or(String::new(), |p| {
                    let n = focus.unwrap().queue.len();
                    match p.item {
                        Product::Unit(d) => format!("Training {} ({n})", rules.def(d).name),
                        Product::Upgrade(u) => format!("Researching {} ({n})", rules.upgrade(u).name),
                    }
                })
            }
            Field::GridCell(i) => {
                t.0 = menu.get(*i).and_then(Option::as_ref).map_or(String::new(), |&slot| {
                    let name = slot.name(rules);
                    match slot {
                        Slot::Def(_) => name.split_once(' ').map_or(name, |(_, rest)| rest),
                        Slot::Upgrade(_) | Slot::Ability(..) => name,
                        Slot::Cancel => "Cancel",
                        Slot::Sell if sim.selling == focus.map(|e| e.id) => "Sure?",
                        Slot::Sell => "Sell",
                    }
                    .to_owned()
                })
            }
            Field::GridCost(i) => {
                let slot = menu.get(*i).copied().flatten();
                if matches!(slot, Some(Slot::Cancel | Slot::Sell)) {
                    t.0 = refund(&sim, &sel).map_or(String::new(), |c| format!("+${}", thousands(c)));
                    color.set_if_neq(TextColor(GOOD));
                } else if let Some(Slot::Def(d)) = slot
                    && let Some((word, _)) = locked(world, sim.local, d)
                {
                    t.0 = word;
                    color.set_if_neq(TextColor(MUTED));
                } else if let (Some(Slot::Ability(_, n)), Some(e)) = (slot, focus) {
                    let price = slot_cost(&sim, slot.unwrap());
                    let wait = unready(world, e, n);
                    color.set_if_neq(TextColor(match wait {
                        Some(_) if switched(world, e, n) => ACCENT,
                        Some(_) => FAINT,
                        None if price > me.credits => BAD,
                        None => MUTED,
                    }));
                    t.0 = wait.unwrap_or_else(|| match price {
                        0 if switched(world, e, n) => "On".into(),
                        0 => settings.keys.shown(crate::keys::ABILITIES[n as usize]),
                        p => format!("${}", thousands(p)),
                    });
                } else {
                    let cost = slot.map(|slot| slot_cost(&sim, slot));
                    t.0 = cost.map_or(String::new(), |c| format!("${}", thousands(c)));
                    color.set_if_neq(TextColor(if cost.is_some_and(|c| c > me.credits) { BAD } else { MUTED }));
                }
            }
            Field::GridTag(i) => {
                t.0 = match menu.get(*i).and_then(Option::as_ref) {
                    Some(Slot::Cancel | Slot::Sell) => refund(&sim, &sel).map_or(String::new(), |c| format!("+${c}")),
                    Some(&slot) if slot_cost(&sim, slot) == 0 => slot.name(rules).to_owned(),
                    Some(&slot) => format!("${}", slot_cost(&sim, slot)),
                    None => String::new(),
                }
            }
        }
    }
}

/// Minimap: a fog layer (the local player's cells: black unexplored, dimmed out of sight),
/// then one dot per shown entity, team-coloured; resources neutral; refreshed every frame.
#[allow(clippy::too_many_arguments)]
fn minimap(
    mut commands: Commands,
    sim: Res<Sim>,
    view: Query<(Entity, &ComputedNode, &Node), With<MinimapView>>,
    dots: Query<Entity, With<MinimapDot>>,
    mut fog_image: Local<Option<Handle<Image>>>,
    mut states: Local<Vec<u8>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Ok((map_node, computed, node)) = view.single() else { return };
    let side = minimap_side(computed, node);
    for d in &dots {
        commands.entity(d).despawn();
    }
    let world = &sim.world;
    let (w, h) = (world.map.width.to_f32(), world.map.height.to_f32());
    let v = world.vision(sim.local);
    sim.fog_states(&mut states);
    let shade = [[0u8, 0, 0, 255], [0, 0, 0, 140], [0, 0, 0, 0]];
    let pixels: Vec<u8> = states.iter().flat_map(|&s| shade[s as usize]).collect();
    let handle = fog_image.get_or_insert_with(|| {
        let size =
            bevy::render::render_resource::Extent3d { width: v.w as u32, height: v.h as u32, depth_or_array_layers: 1 };
        let mut image = Image::new(
            size,
            bevy::render::render_resource::TextureDimension::D2,
            pixels.clone(),
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::default(),
        );
        image.sampler = bevy::image::ImageSampler::linear();
        images.add(image)
    });
    if let Some(mut image) = images.get_mut(&*handle)
        && image.data.as_deref() != Some(&pixels[..])
    {
        image.data = Some(pixels);
    }
    // The fog grid overshoots the map by part of a cell; scale it so cell edges line up.
    let cell = g2_sim::fog::CELL as f32;
    let (fw, fh) = (v.w as f32 * cell / w * side, v.h as f32 * cell / h * side);
    commands.entity(map_node).with_children(|m| {
        m.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: px(fw),
                height: px(fh),
                ..default()
            },
            ImageNode::new(handle.clone()),
            MinimapDot,
        ));
        // Shown entities, plus ghosts: remembered buildings destroyed out of sight, drawn where
        // they were seen.
        let ghosts = world
            .vision(sim.local)
            .memory
            .iter()
            .filter(|(id, _)| sim.fog && world.entity(**id).is_none())
            .map(|(_, s)| (s.def, Some(s.owner), s.pos));
        let dots =
            world.entities().filter(|e| sim.shows(e)).map(|e| (sim.looks(e).0, sim.looks(e).1, e.pos)).chain(ghosts);
        for (def_id, owner, pos) in dots {
            let def = world.rules.def(def_id);
            let (color, size) = match (def.class, owner) {
                // Resources in neutral greys, so they never read as a faction.
                (Class::SupplyPile, _) => (Color::srgb(0.80, 0.80, 0.78), 4.0),
                (Class::OilWell, _) => (Color::srgb(0.35, 0.35, 0.35), 4.0),
                (_, Some(o)) => {
                    // Same team colours as the match bar and the models.
                    (sim.team_color(o), if def.is_building() { 6.0 } else { 3.0 })
                }
                _ => continue,
            };
            let (x, y) = (pos.x.to_f32() / w * side, pos.y.to_f32() / h * side);
            m.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x - size / 2.0),
                    top: px(y - size / 2.0),
                    width: px(size),
                    height: px(size),
                    ..default()
                },
                BackgroundColor(color),
                MinimapDot,
            ));
        }
    });
}

/// World-anchored overlays: collector counts over own supply centers and health bars.
#[allow(clippy::too_many_arguments)]
fn overlays(
    mut commands: Commands,
    sim: Res<Sim>,
    sel: Res<Selection>,
    cam: Query<(&Camera, &GlobalTransform), With<RtsCamera>>,
    labels: Query<Entity, With<WorldLabel>>,
    bars: Query<Entity, With<Overlay>>,
    panels: Panels,
    (scale, art): (Res<HudScale>, Res<art::HudArt>),
    ui: Option<Res<crate::menu::Ui>>,
) {
    // Labels, pips and bars grow with the HUD, so they stay legible on a big screen.
    let k = scale.over();
    for e in labels.iter().chain(bars.iter()) {
        commands.entity(e).despawn();
    }
    // A page over the battlefield has nothing to do with what is on it.
    if ui.is_some_and(|u| u.screen != crate::menu::Screen::Match) {
        return;
    }
    let Ok((camera, cam_tf)) = cam.single() else { return };
    let view = camera.logical_viewport_size().unwrap_or(Vec2::ZERO);
    // An anchor outside the viewport draws no overlay: clamping one to the edge would detach it
    // from what it labels. For an anchor on screen, only the width is kept inside, and a label
    // that would run off the top goes below its anchor instead of pinning to the frame.
    let place = |screen: Vec2, half_w: f32| -> Option<Vec2> {
        if screen.x < -half_w || screen.y < -20.0 || screen.x > view.x + half_w || screen.y > view.y + 20.0 {
            return None;
        }
        let lo = (half_w + 2.0).min(view.x / 2.0);
        let hi = (view.x - half_w - 2.0).max(view.x / 2.0);
        Some(Vec2::new(screen.x.clamp(lo, hi), screen.y))
    };
    let world = &sim.world;
    for e in world.entities().filter(|e| sim.shows(e) && !sim.fooled_by(e)) {
        let anchor = crate::view::overlay_anchor(&sim, e);
        // Raw placement is what decides whether an overlay is drawn at all: the HUD corners
        // (menu and clock along the top, minimap and selection panel at the bottom) would
        // cover a label here, and clamping one in from off-screen would pin it to the chrome.
        let raw = match camera.world_to_viewport(cam_tf, anchor) {
            Ok(p) if p.x >= 8.0 && p.x <= view.x - 8.0 && p.y >= 8.0 && p.y <= view.y - 8.0 => p,
            _ => continue,
        };
        // The HUD's panels own the screen under them: nothing anchored there is drawn.
        if over_hud(&panels, raw) {
            continue;
        }
        let Some(screen) = place(raw, 52.0 * k) else { continue };
        // The label sits 44 px above its anchor: it needs that much clear sky, or it goes
        // below the anchor instead of into the HUD strip along the top.
        let label_y = if screen.y >= 88.0 * k { screen.y - 44.0 * k } else { screen.y + 10.0 * k };
        // A label is far wider than the point it hangs on: beside a panel it goes where there is
        // room for all of it, or nowhere.
        let corner = |y: f32| Vec2::new(screen.x - 50.0 * k, y);
        let label_y = [label_y, screen.y + 10.0 * k].into_iter().find(|&y| {
            let at = corner(y);
            !under_hud(&panels, Rect::from_corners(at, at + Vec2::new(112.0, 16.0) * k))
        });
        if let (Some(n), Some(label_y)) = (crate::view::depot_label(&sim, e), label_y) {
            commands.spawn((
                abs(px(screen.x - 50.0 * k), auto(), px(label_y), auto()),
                text(&format!("Collectors {n}"), 14.0 * k, TEXT),
                shadow(),
                WorldLabel,
            ));
        }
        let def = world.rules.def(e.def);
        // The link is gone, and it can do nothing without: everybody may see that.
        if world.cut_off(e)
            && let Some(at) = place(screen, 14.0 * k)
        {
            let size = 24.0 * k;
            commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(at.x - size / 2.0 - 2.0 * k),
                        top: px(at.y - 34.0 * k - size / 2.0),
                        padding: UiRect::all(px(2.0 * k)),
                        border_radius: BorderRadius::all(px(4.0 * k)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
                    Overlay,
                ))
                .with_child((
                    Node { width: px(size), height: px(size), ..default() },
                    ImageNode::new(art.icon(art::Icon::Unlinked)).with_color(BAD),
                ));
        }
        // Cargo pips over own collectors: five segments, filled by load.
        if e.owner == Some(sim.local)
            && let Some(spec) = def.collector()
        {
            let filled = cargo_pips(e.cargo, spec.capacity);
            let Some(screen) = place(screen, 22.0 * k) else { continue };
            commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(screen.x - 20.0 * k),
                        top: px(screen.y - 18.0 * k),
                        column_gap: px(2.0 * k),
                        padding: UiRect::all(px(k)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
                    Overlay,
                ))
                .with_children(|row| {
                    for i in 0..5 {
                        let c = if i < filled { GOOD } else { Color::srgb(0.18, 0.20, 0.20) };
                        row.spawn((Node { width: px(6.0 * k), height: px(5.0 * k), ..default() }, BackgroundColor(c)));
                    }
                });
        }
        // What a plane of ours has left to fire.
        if let Some((left, of)) = world.load(e).filter(|_| e.owner == Some(sim.local))
            && let Some(at) = place(screen, 22.0 * k)
        {
            commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(at.x - 4.0 * k * of as f32),
                        top: px(at.y - 18.0 * k),
                        column_gap: px(2.0 * k),
                        padding: UiRect::all(px(k)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
                    Overlay,
                ))
                .with_children(|row| {
                    for i in 0..of {
                        let c = if i < left { Color::srgb(0.95, 0.72, 0.2) } else { Color::srgb(0.18, 0.20, 0.20) };
                        row.spawn((Node { width: px(6.0 * k), height: px(5.0 * k), ..default() }, BackgroundColor(c)));
                    }
                });
        }
        // Garrison pips over a building or vehicle with units inside: one per place, filled
        // in its holder's team colour.
        if let (Some(g), Some(owner)) = (def.garrison, e.owner) {
            let n = world.occupants(e.id).len();
            if n > 0 {
                let team = crate::models::TEAM_PALETTE[sim.teams[owner.0 as usize]];
                let Some(at) = place(screen, 30.0 * k) else { continue };
                commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(at.x - 4.0 * k * g.capacity as f32),
                            top: px(at.y - 28.0 * k),
                            column_gap: px(2.0 * k),
                            padding: UiRect::all(px(k)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
                        Overlay,
                    ))
                    .with_children(|row| {
                        for i in 0..g.capacity as usize {
                            let c = if i < n { team } else { Color::srgb(0.18, 0.20, 0.20) };
                            row.spawn((
                                Node { width: px(6.0 * k), height: px(6.0 * k), ..default() },
                                BackgroundColor(c),
                            ));
                        }
                    });
            }
        }
        // How far along one of ours is with what it is busy with.
        if let Some((left, whole)) = world.progress(e).filter(|_| e.owner == Some(sim.local))
            && let Some(at) = place(screen, 16.0 * k)
        {
            commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(at.x - 14.0 * k),
                        top: px(at.y - 15.0 * k),
                        width: px(28.0 * k),
                        height: px(5.0 * k),
                        padding: UiRect::all(px(k)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
                    Overlay,
                ))
                .with_children(|b| {
                    let done = 100.0 * (1.0 - left as f32 / whole as f32);
                    let bar = Node { width: percent(done), height: percent(100), ..default() };
                    b.spawn((bar, BackgroundColor(ACCENT)));
                });
        }
        let selected = sel.0.contains(&e.id);
        let max = world.max_hp(e);
        let damaged = e.hp < max;
        let rank = world.rank(e);
        if e.owner.is_some() && (selected || damaged || rank > 0) {
            let w = if def.is_building() { 46.0 } else { 22.0 } * k;
            let frac = (e.hp as f32 / max.max(1) as f32).clamp(0.0, 1.0);
            let color = health_color(frac);
            let Some(screen) = place(screen, w / 2.0) else { continue };
            commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(screen.x - w / 2.0),
                        top: px(screen.y - 8.0 * k),
                        width: px(w),
                        height: px(4.0 * k),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
                    Overlay,
                ))
                .with_children(|b| {
                    b.spawn((
                        Node { width: percent(frac * 100.0), height: percent(100), ..default() },
                        BackgroundColor(color),
                    ));
                });
            // Rank chevrons at the bar's left end, one amber mark per rank.
            if rank > 0 {
                commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(screen.x - w / 2.0 - (4.0 * rank as f32 + 2.0) * k),
                            top: px(screen.y - 10.0 * k),
                            column_gap: px(k),
                            ..default()
                        },
                        Overlay,
                    ))
                    .with_children(|row| {
                        for _ in 0..rank {
                            row.spawn((
                                Node { width: px(3.0 * k), height: px(8.0 * k), ..default() },
                                BackgroundColor(WARN),
                            ));
                        }
                    });
            }
        }
    }
}

/// The selection panel's rank: "Recruit", or "Rank 2".
fn rank_label(rank: u8) -> String {
    match rank {
        0 => "Recruit".into(),
        n => format!("Rank {n}"),
    }
}

/// Filled cargo pips out of five: any cargo lights the first, a full load lights all five.
fn cargo_pips(cargo: i64, capacity: i64) -> i64 {
    ((cargo * 5 + capacity - 1) / capacity.max(1)).clamp(0, 5)
}

#[cfg(test)]
mod tests {
    #[test]
    fn cargo_pips_round_up_and_cap_at_five() {
        let pips = [0, 1, 20, 21, 99, 100, 140].map(|c| super::cargo_pips(c, 100));
        assert_eq!(pips, [0, 1, 1, 2, 5, 5, 5]);
        assert_eq!(super::cargo_pips(40, 40), 5, "a GLA worker's full 40-credit load");
    }

    /// Every building's units and upgrades leave the last cell of the build grid free for Sell,
    /// whichever general the player has.
    #[test]
    fn sell_always_has_the_last_cell_to_itself() {
        for rules in [g2_rules::rules(), g2_rules::rules()] {
            for (i, d) in rules.defs.iter().enumerate() {
                let maker = g2_sim::DefId(i as u16);
                let generals = std::iter::once(None)
                    .chain((0..rules.generals.len()).map(|g| Some(g2_sim::defs::GeneralId(g as u16))));
                for general in generals {
                    let offers = rules.offers_for(general, maker).len();
                    // A constructor has nothing to sell.
                    let entries = offers + if d.is_building() { d.researches.len() + d.abilities.len() + 1 } else { 0 };
                    assert!(entries <= super::GRID_CELLS, "{}: {entries} entries", d.name);
                }
            }
        }
    }

    /// Both sides' superweapons are counted down for everyone to see, and only finished ones.
    #[test]
    fn every_superweapon_is_counted_down() {
        use g2_rules::ids::*;
        use g2_sim::mission::{Difficulty, Force, Goal, Mission, MissionId, Objective, Side};
        use g2_sim::{Faction, Rules, World};
        static SIDES: [Side; 2] = [
            Side { faction: Faction::Eu, credits: 0, ai: None, general: None, builds: None },
            Side { faction: Faction::Gla, credits: 0, ai: None, general: None, builds: None },
        ];
        static ALONE: [Force; 2] = [Force::new(0, EU_CC, 60, 60), Force::new(1, GLA_CC, 340, 340)];
        static ARMED: [Force; 7] = [
            Force::new(0, EU_CC, 60, 60),
            Force::new(1, GLA_CC, 340, 340),
            Force::new(0, EU_POWER, 60, 100),
            Force::new(0, EU_POWER, 60, 120),
            Force::new(0, EU_POWER, 60, 140),
            Force::new(0, EU_ORBITAL_CANNON, 100, 60),
            Force::new(1, GLA_SCUD, 340, 300),
        ];
        static GOAL: [Objective; 1] = [Objective { text: "", goal: Goal::Survive { ticks: 1_000_000 } }];
        let start = |forces: &'static [Force]| {
            let m = Mission {
                key: "test",
                name: "Test",
                map: "Crater Ridge",
                briefing: "",
                sides: &SIDES,
                forces,
                objectives: &GOAL,
                triggers: &[],
            };
            let rules: &'static Rules =
                Box::leak(Box::new(Rules { missions: Box::leak(vec![m].into_boxed_slice()), ..*g2_rules::rules() }));
            let setup = rules.missions[0].setup(g2_rules::crater_ridge(), 1, None);
            World::with_mission(&setup, rules, MissionId(0), Difficulty::Normal)
        };
        assert_eq!(super::superweapons(&start(&ALONE)), None);
        let line = super::superweapons(&start(&ARMED)).unwrap();
        assert_eq!(line, "EU Orbital Cannon 4:00  ·  GLA Scud Storm 5:00");
    }

    /// An upgrade being researched keeps its build-grid button at the building researching
    /// it, so the button shows its progress and a right click on it can cancel it; the button
    /// goes once the research is done.
    #[test]
    fn a_researching_upgrade_keeps_its_button_until_done() {
        use g2_rules::ids::*;
        use g2_sim::CommandKind;
        let (mut sim, _) = crate::select::tests::sim_with_units();
        let barracks = sim.world.entities().find(|e| e.def == GLA_BARRACKS).unwrap().id;
        let sel = crate::input::Selection(vec![barracks]);
        let fuses = super::Slot::Upgrade(sim.world.rules.def(GLA_BARRACKS).researches[0]);
        assert!(super::build_menu(&sim, &sel).contains(&Some(fuses)), "offered before");
        let super::Slot::Upgrade(upgrade) = fuses else { unreachable!() };
        sim.world.submit(sim.local, CommandKind::Research { producer: barracks, upgrade });
        for _ in 0..=g2_sim::world::INPUT_DELAY + 30 {
            sim.world.step();
        }
        let e = sim.world.entity(barracks).unwrap();
        assert!(e.queue.first().is_some_and(|p| fuses.is(p.item) && p.progress > 0), "researching");
        assert!(super::build_menu(&sim, &sel).contains(&Some(fuses)), "still on the grid while researching");
        while !sim.world.player(sim.local).upgrades.contains(&upgrade) {
            sim.world.step();
        }
        assert!(!super::build_menu(&sim, &sel).contains(&Some(fuses)), "gone once researched");
    }

    /// The HUD keeps its share of the screen from a laptop to 4K, follows the HUD Size option,
    /// always fits across, and turns compact on phones, where a cell stays a fingertip big.
    #[test]
    fn the_hud_fits_every_screen() {
        use super::{FULL, HudScale, SMALL};
        use crate::settings::HudSize;
        use bevy::math::Vec2;
        let at = |w: f32, h: f32, size| HudScale::new(Vec2::new(w, h), size);
        assert_eq!(at(1280.0, 720.0, HudSize::Normal).k, 1.0);
        assert_eq!(at(1920.0, 1080.0, HudSize::Normal).k, 1.5);
        assert_eq!(at(3840.0, 2160.0, HudSize::Normal).k, 3.0);
        assert!(at(1920.0, 1080.0, HudSize::Small).k < 1.5 && at(1920.0, 1080.0, HudSize::Large).k > 1.5);
        for (w, h) in [(568.0, 320.0), (667.0, 375.0), (844.0, 390.0), (932.0, 430.0), (1024.0, 768.0), (1366.0, 640.0)]
        {
            for size in HudSize::ALL {
                let s = at(w, h, size);
                let sizes = if s.compact { &SMALL } else { &FULL };
                let between = if s.compact { sizes.power + 14.0 } else { sizes.tray() + 2.0 * sizes.pad + 2.0 + 8.0 };
                let across = sizes.left_plate() + 8.0 + between + sizes.right_plate();
                assert!(across * s.k <= w, "{w}x{h} {size:?}: {} across", across * s.k);
                assert_eq!(s.compact, h < 500.0);
                if s.compact && size != HudSize::Small && w > 600.0 {
                    assert!(s.k * sizes.cell.1 >= 40.0, "{w}x{h} {size:?}: cells {}", s.k * sizes.cell.1);
                }
            }
        }
    }

    /// A window resize rebuilds the HUD in place: after the first build and after each
    /// resize there is exactly one HUD (the same root count), and frames without a resize
    /// leave it alone.
    #[test]
    fn a_resize_rebuilds_the_hud_once() {
        use bevy::prelude::*;
        use bevy::window::WindowResized;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .add_message::<WindowResized>()
            .init_asset::<Image>()
            .insert_resource(crate::sim::Sim::new(
                g2_rules::crater_ridge(),
                None,
                1,
                crate::sim::Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Gla], false),
            ))
            .init_resource::<crate::input::Selection>()
            .init_resource::<crate::input::Placement>()
            .init_resource::<crate::sim::Deliveries>()
            .init_resource::<crate::settings::Settings>()
            .add_plugins(super::HudPlugin);
        let roots = |app: &mut App| {
            app.world_mut().query_filtered::<Entity, With<super::HudRoot>>().iter(app.world()).collect::<Vec<_>>()
        };
        app.update();
        let first = roots(&mut app);
        assert!(!first.is_empty(), "the HUD spawns at the start");
        app.update();
        assert_eq!(roots(&mut app), first, "no resize: the same HUD");
        let window = app.world_mut().spawn_empty().id();
        app.world_mut().write_message(WindowResized { window, width: 1920.0, height: 1080.0 });
        app.update();
        let rebuilt = roots(&mut app);
        assert_eq!(rebuilt.len(), first.len(), "rebuilt, not stacked");
        assert!(rebuilt.iter().all(|e| !first.contains(e)), "every old root is gone");
    }
}
