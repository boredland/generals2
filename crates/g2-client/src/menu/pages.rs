//! What each menu screen looks like (docs/STYLE.md, "Menus"). `rebuild` replaces the whole overlay
//! whenever `Ui` changes. Every page is a 1280x720 canvas as large as the window lets it be, over
//! the battlefield behind a scrim: a title with the way back at its left, cards, and the page's
//! actions along the bottom with the main one at the right. All rectangles below are in the
//! canvas's coordinates.

use bevy::text::LineHeight;

use super::*;
use crate::hud::{HudArt, Icon, thousands};
use crate::keys::Keys;
use crate::theme::{
    ACCENT, BAD, FAINT, Fonts, GOOD, HAIRLINE, MUTED, ON_ACCENT, RAISED, ROUND, ROUND_SMALL, SCRIM, SURFACE, TEXT,
    TRACK, WARN, veil,
};
use crate::thumbs::Key;

/// What a clickable element looks like and how it lights up under the cursor.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    /// The thing to press on a page: filled with the accent.
    Primary,
    Button,
    /// A button straight on the battlefield.
    Tile,
    /// A button without a box until the cursor is on it.
    Quiet,
    /// A field: what it holds, changed by a click.
    Cell,
    /// A list row; `on` is the selected one.
    Row {
        on: bool,
    },
}

impl Look {
    fn fill(self, hot: bool) -> Color {
        match self {
            Look::Primary if hot => ACCENT.lighter(0.08),
            Look::Primary => ACCENT,
            Look::Tile if hot => RAISED,
            Look::Tile => SURFACE.with_alpha(0.87),
            Look::Button if hot => veil(0.26),
            Look::Button => veil(0.15),
            Look::Quiet if hot => veil(0.2),
            Look::Cell if hot => veil(0.17),
            Look::Cell => veil(0.09),
            Look::Row { on: true } => ACCENT.with_alpha(if hot { 0.14 } else { 0.09 }),
            Look::Row { .. } if hot => veil(0.15),
            Look::Quiet | Look::Row { .. } => Color::NONE,
        }
    }

    fn edge(self, hot: bool) -> Color {
        match self {
            Look::Tile if hot => ACCENT,
            Look::Tile => HAIRLINE,
            Look::Button | Look::Cell if hot => veil(0.45),
            Look::Button | Look::Cell => veil(0.21),
            Look::Row { on: true } => ACCENT.with_alpha(0.4),
            _ => Color::NONE,
        }
    }

    fn ink(self) -> Color {
        if self == Look::Primary { ON_ACCENT } else { TEXT }
    }
}

/// The element under the cursor lights up.
pub(super) fn hover(
    mut buttons: Query<(&Look, &RelativeCursorPosition, &mut BackgroundColor, &mut BorderColor, Has<Focused>)>,
) {
    for (look, cur, mut bg, mut edge, focused) in &mut buttons {
        let over = cur.cursor_over();
        bg.set_if_neq(BackgroundColor(look.fill(over)));
        edge.set_if_neq(BorderColor::all(if focused { ACCENT } else { look.edge(over) }));
    }
}

/// The field whose list is open or which is typed in: its edge stays lit.
#[derive(Component)]
pub(super) struct Focused;

/// Type and scale for this rebuild.
struct Kit<'a> {
    fonts: Option<&'a Fonts>,
    art: Option<&'a HudArt>,
    server: Option<&'a AssetServer>,
    /// A decoded copy of the 2013 alpha is there: its general portraits show.
    alpha: bool,
    /// Fingers play (`touch.rs`): the help is theirs.
    touch: bool,
    fit: Fit,
}

/// How the canvas sits in the window.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Fit {
    /// The canvas's height over the window's: 1, or less in a window narrower than 16:9.
    height: f32,
    /// A window as low as a phone's gets bigger type, else it is unreadable.
    small: bool,
}

impl Default for Fit {
    fn default() -> Self {
        Fit { height: 1.0, small: false }
    }
}

impl Fit {
    fn new(window: Vec2) -> Fit {
        if window.min_element() <= 0.0 {
            return Fit::default();
        }
        let height = (window.x / window.y * 9.0 / 16.0).min(1.0);
        // To a thousandth, so dragging a window's edge doesn't redraw the page for nothing.
        Fit { height: (height * 1000.0).round() / 1000.0, small: window.y < crate::hud::COMPACT }
    }
}

/// How much bigger type is on a phone.
const SMALL_TYPE: f32 = 1.22;

impl Kit<'_> {
    /// A length of the canvas.
    fn u(&self, v: f32) -> Val {
        Val::Vh(v / 7.2 * self.fit.height)
    }

    fn round(&self, v: f32) -> BorderRadius {
        BorderRadius::all(self.u(v))
    }

    fn text(&self, s: &str, size: f32, color: Color, bold: bool) -> impl Bundle {
        // Headings are big enough on a phone as they are.
        let size = if self.fit.small && size < 26.0 { size * SMALL_TYPE } else { size };
        let font = crate::theme::font(self.fonts, FontSize::Vh(size / 7.2 * self.fit.height), bold);
        (Text::new(s), font, TextColor(color))
    }

    /// An image from the import, or `None` without one.
    fn art(&self, rel: &str) -> Option<Handle<Image>> {
        let server = self.server.filter(|_| self.alpha)?;
        Some(crate::alpha_hud::image(server, rel))
    }

    /// One of the interface's signs, `size` square.
    fn sign(&self, c: &mut ChildSpawnerCommands, icon: Icon, size: f32, color: Color) {
        if let Some(art) = self.art {
            let node = Node { width: self.u(size), height: self.u(size), flex_shrink: 0.0, ..default() };
            c.spawn((node, ImageNode::new(art.icon(icon)).with_color(color)));
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn rebuild(
    mut commands: Commands,
    ui: Res<Ui>,
    sim: Res<Sim>,
    profile: Res<Profile>,
    settings: Res<Settings>,
    maps: Option<Res<MapList>>,
    (fonts, art): (Option<Res<Fonts>>, Option<Res<HudArt>>),
    cache: Option<Res<crate::alpha::Cache>>,
    server: Option<Res<AssetServer>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut preview: Local<Option<(String, Option<Handle<Image>>)>>,
    net: Res<crate::lobby::Net>,
    touch: Option<Res<crate::touch::Touch>>,
    (window, headless, mut last): (Query<&Window>, Option<Res<crate::hud::HeadlessScreen>>, Local<Fit>),
    old: Query<Entity, With<MenuUi>>,
) {
    let screen = window.iter().next().map(Window::size).or(headless.map(|h| h.0));
    let fit = screen.map_or_else(Fit::default, Fit::new);
    let resized = std::mem::replace(&mut *last, fit) != fit;
    if !ui.is_changed()
        && !resized
        && !profile.is_changed()
        && !settings.is_changed()
        && !fonts.as_ref().is_some_and(|f| f.is_added())
        && !art.as_ref().is_some_and(|a| a.is_added())
    {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    // A running match shows the HUD alone: no overlay, no dimming.
    if ui.screen == Screen::Match && !ui.paused {
        return;
    }
    // The map preview is decoded once per map, not on every rebuild: the skirmish page's map,
    // the campaign page's picked mission's, or the network game's as offered.
    let shown = match ui.screen {
        Screen::Setup => Some(ui.config.map.clone()),
        Screen::Missions => Some(g2_rules::rules().mission(ui.mission).map.to_owned()),
        Screen::Challenge => Some(ui.battle().map(g2_rules::rules()).to_owned()),
        Screen::NetGame => net.offered_map(),
        _ => None,
    };
    if let Some(map) = shown
        && preview.as_ref().is_none_or(|(m, _)| *m != map)
    {
        let handle = crate::front::map_preview(&map).and_then(|img| images.as_mut().map(|i| i.add(img)));
        *preview = Some((map, handle));
    }
    let map_image = preview.as_ref().and_then(|(_, h)| h.clone());
    let maps = maps.as_ref().map(|m| m.0.as_slice());
    let kit = Kit {
        fonts: fonts.as_deref(),
        art: art.as_deref(),
        server: server.as_deref(),
        alpha: cache.is_some(),
        touch: touch.is_some_and(|t| t.active),
        fit,
    };
    // The main menu lies at the left of the battlefield, dark behind it and clear beyond; every
    // other page needs the battlefield quiet.
    let main = ui.screen == Screen::Main;
    let mut root = commands.spawn((
        MenuUi,
        GlobalZIndex(10),
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: if main { JustifyContent::FlexStart } else { JustifyContent::Center },
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            ..default()
        },
    ));
    if main {
        root.insert(BackgroundGradient::from(LinearGradient::to_right(vec![
            ColorStop::new(SCRIM.with_alpha(0.95), percent(0)),
            ColorStop::new(SCRIM.with_alpha(0.9), percent(30)),
            ColorStop::new(SCRIM.with_alpha(0.0), percent(66)),
        ])));
    } else {
        let paused = ui.screen == Screen::Match;
        root.insert(BackgroundColor(if paused { SCRIM.with_alpha(0.55) } else { SCRIM }));
    }
    root.with_children(|root| {
        root.spawn(Node { width: kit.u(1280.0), height: kit.u(720.0), flex_shrink: 0.0, ..default() }).with_children(
            |c| match ui.screen {
                Screen::Main => main_menu(c, &kit, &ui),
                Screen::Controls => controls(c, &kit, &settings.keys),
                Screen::Setup => setup(c, &kit, &ui, maps, map_image),
                Screen::Match => pause(c, &kit, &sim, &ui),
                Screen::Files => files(c, &kit, &ui.files),
                Screen::Loading => match &*net {
                    crate::lobby::Net::Returning(r) => loading(c, &kit, r.stage(), r.percent()),
                    _ => loading(c, &kit, "Loading the saved game", ui.loading),
                },
                Screen::End => end_screen(c, &kit, &sim, &ui),
                Screen::Generals => generals(c, &kit, &ui),
                Screen::Options => options(c, &kit, &ui, &settings),
                Screen::Keys => keys(c, &kit, &ui, &settings.keys),
                Screen::Missions => missions(c, &kit, &ui, &profile, map_image),
                Screen::Challenge => challenge(c, &kit, &ui, &profile, map_image),
                Screen::Lobby => lobby(c, &kit, &ui, &net),
                Screen::NetGame => net_game(c, &kit, &ui, &net, maps, map_image),
            },
        );
    });
}

// ---- parts --------------------------------------------------------------------------------------

/// A rectangle of the canvas, by its corners.
fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(x0 / 12.8),
        top: percent(y0 / 7.2),
        width: percent((x1 - x0) / 12.8),
        height: percent((y1 - y0) / 7.2),
        ..default()
    }
}

/// A card: what a page groups its things in.
fn card(c: &mut ChildSpawnerCommands, kit: &Kit, r: Node) {
    c.spawn((
        Node { border: UiRect::all(px(1)), border_radius: kit.round(ROUND), ..r },
        BackgroundColor(SURFACE),
        BorderColor::all(HAIRLINE),
    ));
}

/// Text in a rectangle, vertically centred; `centre` centres it across too.
fn label(c: &mut ChildSpawnerCommands, kit: &Kit, s: &str, r: Node, size: f32, color: Color, centre: bool) {
    let (across, lines) =
        if centre { (JustifyContent::Center, Justify::Center) } else { (JustifyContent::FlexStart, Justify::Left) };
    c.spawn(Node { align_items: AlignItems::Center, justify_content: across, ..r }).with_children(|t| {
        t.spawn((kit.text(s, size, color, false), TextLayout { justify: lines, ..default() }));
    });
}

/// The same in bold.
fn strong(c: &mut ChildSpawnerCommands, kit: &Kit, s: &str, r: Node, size: f32, color: Color) {
    c.spawn(Node { align_items: AlignItems::Center, ..r }).with_child(kit.text(s, size, color, true));
}

/// A column's or a field's name, small and quiet over what it names.
fn heading(c: &mut ChildSpawnerCommands, kit: &Kit, s: &str, r: Node) {
    label(c, kit, s, r, 14.0, MUTED, false);
}

/// Wrapped text from the top of a rectangle, a paragraph an entry.
fn prose(c: &mut ChildSpawnerCommands, kit: &Kit, r: Node, lines: &[(&str, f32, Color, bool)]) {
    let column = Node { flex_direction: FlexDirection::Column, row_gap: kit.u(7.0), overflow: Overflow::clip(), ..r };
    c.spawn(column).with_children(|t| {
        for &(s, size, color, bold) in lines {
            t.spawn(kit.text(s, size, color, bold));
        }
    });
}

/// A page's title, with the way back at its left.
fn header(c: &mut ChildSpawnerCommands, kit: &Kit, title: &str, back: Act) {
    icon_button(c, kit, Icon::Left, back, rect(64.0, 34.0, 108.0, 78.0));
    strong(c, kit, title, rect(126.0, 34.0, 900.0, 78.0), 36.0, TEXT);
}

/// Places along the bottom of a page, counted from the right: the main action at 0.
fn action(slot: usize) -> Node {
    let right = 1216.0 - 206.0 * slot as f32;
    rect(right - 194.0, 648.0, right, 694.0)
}

/// Beside the actions: why something was refused, or a word on what is there.
fn footnote(c: &mut ChildSpawnerCommands, kit: &Kit, s: &str, color: Color) {
    label(c, kit, s, rect(64.0, 648.0, 780.0, 694.0), 15.0, color, false);
}

/// What every clickable element shares.
fn clickable(kit: &Kit, act: Act, look: Look, r: Node) -> impl Bundle {
    // Centred top to bottom, whichever way it lays out what it holds.
    let align = if r.flex_direction == FlexDirection::Column { AlignItems::FlexStart } else { AlignItems::Center };
    (
        Btn(act),
        look,
        RelativeCursorPosition::default(),
        Node { border: UiRect::all(px(1)), border_radius: kit.round(ROUND_SMALL), align_items: align, ..r },
        BackgroundColor(look.fill(false)),
        BorderColor::all(look.edge(false)),
    )
}

/// A clickable rectangle: `hover` lights it, a click queues its `Act`.
fn button(c: &mut ChildSpawnerCommands, kit: &Kit, s: &str, act: Act, look: Look, r: Node, size: f32) {
    let row = matches!(look, Look::Row { .. } | Look::Quiet);
    let node = Node {
        justify_content: if row { JustifyContent::FlexStart } else { JustifyContent::Center },
        padding: UiRect::horizontal(kit.u(if look == Look::Quiet {
            18.0
        } else if row {
            12.0
        } else {
            6.0
        })),
        overflow: Overflow::clip(),
        ..r
    };
    c.spawn(clickable(kit, act, look, node)).with_child((
        kit.text(s, size, look.ink(), !matches!(look, Look::Row { .. })),
        TextLayout::default().with_no_wrap(),
    ));
}

fn icon_button(c: &mut ChildSpawnerCommands, kit: &Kit, icon: Icon, act: Act, r: Node) {
    let node = Node { justify_content: JustifyContent::Center, ..r };
    c.spawn(clickable(kit, act, Look::Button, node)).with_children(|b| kit.sign(b, icon, 18.0, TEXT));
}

/// A row of an open combo list. While a list is open it takes the click alone (`interact`): a
/// click anywhere else only closes it, so a list over other cells never presses them too.
#[derive(Component)]
pub(super) struct ListRow;

/// A field with a list: its value and the arrow; a click opens the list of `choices` under it
/// (over it, near the bottom of the page), the value lit, and a click on a choice picks it.
/// `at` is the field's rectangle.
#[allow(clippy::too_many_arguments)]
fn combo(
    c: &mut ChildSpawnerCommands,
    kit: &Kit,
    ui: &Ui,
    value: &str,
    which: Combo,
    choices: Vec<Choice>,
    (x0, y0, x1, y1): (f32, f32, f32, f32),
) {
    let open = ui.combo == Some(which);
    let node = Node {
        padding: UiRect::horizontal(kit.u(12.0)),
        justify_content: JustifyContent::SpaceBetween,
        ..rect(x0, y0, x1, y1)
    };
    let mut cell = c.spawn(clickable(kit, Act::Combo(Some(which)), Look::Cell, node));
    if open {
        cell.insert(Focused);
    }
    cell.with_children(|b| {
        b.spawn((kit.text(value, 15.0, TEXT, false), TextLayout::default().with_no_wrap()));
        kit.sign(b, if open { Icon::Up } else { Icon::Down }, 13.0, MUTED);
    });
    if !open {
        return;
    }
    // A fingertip needs taller rows, as far as the longest list still fits the canvas.
    let most = if kit.touch { 40.0 } else { 29.0 };
    let row = ((700.0 - 10.0) / choices.len() as f32).min(most);
    // At least wide enough for the longest choice ("Global Liberation Army", a general with
    // its faction tag), kept on the canvas.
    const WIDE: f32 = 230.0;
    let h = row * choices.len() as f32 + 10.0;
    let top = if y1 + 4.0 + h <= 712.0 { y1 + 4.0 } else { (y0 - 4.0 - h).max(8.0) };
    let right = (x0 + (x1 - x0).max(WIDE)).min(1272.0);
    let left = (right - (x1 - x0).max(WIDE)).max(8.0);
    c.spawn((
        GlobalZIndex(20),
        Node {
            border: UiRect::all(px(1)),
            border_radius: kit.round(ROUND_SMALL + 2.0),
            padding: UiRect::all(kit.u(4.0)),
            flex_direction: FlexDirection::Column,
            ..rect(left, top, right, top + h)
        },
        BackgroundColor(RAISED),
        BorderColor::all(veil(0.3)),
    ))
    .with_children(|list| {
        for (label, act, on) in choices {
            let node = Node {
                height: kit.u(row),
                flex_shrink: 1.0,
                padding: UiRect::horizontal(kit.u(10.0)),
                justify_content: JustifyContent::SpaceBetween,
                overflow: Overflow::clip(),
                ..default()
            };
            list.spawn((clickable(kit, act, Look::Row { on }, node), ListRow)).with_children(|r| {
                r.spawn((kit.text(&label, 15.0, TEXT, false), TextLayout::default().with_no_wrap()));
                if on {
                    kit.sign(r, Icon::Check, 14.0, ACCENT);
                }
            });
        }
    });
}

/// A value that can't change here: the human's own row, a free seat.
fn fixed(c: &mut ChildSpawnerCommands, kit: &Kit, s: &str, r: Node, color: Color) {
    let node = Node {
        border: UiRect::all(px(1)),
        border_radius: kit.round(ROUND_SMALL),
        padding: UiRect::horizontal(kit.u(12.0)),
        align_items: AlignItems::Center,
        ..r
    };
    c.spawn((node, BorderColor::all(veil(0.16)))).with_child(kit.text(s, 15.0, color, false));
}

/// Lines of a name and a value.
fn stats(c: &mut ChildSpawnerCommands, kit: &Kit, x: (f32, f32, f32), y0: f32, lines: &[(&str, String)]) {
    for (k, (name, value)) in lines.iter().enumerate() {
        let y = y0 + 27.0 * k as f32;
        label(c, kit, name, rect(x.0, y, x.1, y + 27.0), 15.0, MUTED, false);
        strong(c, kit, value, rect(x.1, y, x.2, y + 27.0), 15.0, TEXT);
    }
}

/// A side's colour in the match, as a swatch in a row.
fn swatch(c: &mut ChildSpawnerCommands, kit: &Kit, color: Color, r: Node) {
    c.spawn((Node { border_radius: kit.round(6.0), ..r }, BackgroundColor(color)));
}

/// A picture in a rounded frame.
fn picture(c: &mut ChildSpawnerCommands, kit: &Kit, image: Option<Handle<Image>>, r: Node) {
    let node = Node { border_radius: kit.round(ROUND_SMALL), ..r };
    match image {
        Some(img) => c.spawn((node, ImageNode::new(img))),
        None => c.spawn((node, BackgroundColor(veil(0.09)))),
    };
}

/// A text field: its text, and while typing a caret; a click starts typing into it.
fn entry(c: &mut ChildSpawnerCommands, kit: &Kit, ui: &Ui, e: crate::lobby::Entry, r: Node) {
    let typing = ui.lobby.typing == Some(e);
    let node = Node { padding: UiRect::horizontal(kit.u(12.0)), column_gap: kit.u(1.0), ..r };
    let mut cell = c.spawn(clickable(kit, Act::Type(Some(e)), Look::Cell, node));
    if typing {
        cell.insert(Focused);
    }
    cell.with_children(|t| {
        t.spawn(kit.text(ui.lobby.text(e), 15.0, TEXT, false));
        if typing {
            t.spawn((Node { width: kit.u(2.0), height: kit.u(18.0), ..default() }, BackgroundColor(ACCENT)));
        }
    });
}

/// A general's picture: the alpha portrait when imported, else a tile in the faction's colour
/// with its tag.
fn portrait(c: &mut ChildSpawnerCommands, kit: &Kit, faction: Faction, general: Option<GeneralId>, r: Node) {
    if let Some(img) = kit.art(&crate::front::portrait(faction, general)) {
        picture(c, kit, Some(img), r);
        return;
    }
    let colour = crate::models::TEAM_PALETTE[faction as usize];
    c.spawn((
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: kit.round(ROUND_SMALL),
            ..r
        },
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            ColorStop::auto(colour.with_alpha(0.55)),
            ColorStop::auto(colour.with_alpha(0.12)),
        ])),
    ))
    .with_children(|t| match general {
        Some(g) => kit.sign(t, Icon::of_general(g), 96.0, TEXT),
        None => {
            t.spawn(kit.text(faction_tag(faction), 34.0, TEXT, true));
        }
    });
}

// ---- pages --------------------------------------------------------------------------------------

/// The main menu: the name, the ways to play as big rows with a word on each, and the rest small
/// under them, all at the left of the battlefield.
fn main_menu(c: &mut ChildSpawnerCommands, kit: &Kit, ui: &Ui) {
    c.spawn((Node { border_radius: kit.round(3.0), ..rect(64.0, 60.0, 70.0, 104.0) }, BackgroundColor(ACCENT)));
    strong(c, kit, "Half Past Zero", rect(84.0, 54.0, 560.0, 110.0), 54.0, TEXT);
    let play = [
        ("Training", "Learn the game in a first match, step by step", Act::StartTraining),
        ("Missions", "A campaign, each mission opening the next", Act::OpenMissions),
        ("Challenge", "One general against the eleven others in turn", Act::OpenChallenge),
        ("Skirmish", "Any map, up to eight sides, your rules", Act::OpenSetup),
        ("Onslaught", "Hold your base against ten waves", Act::OpenOnslaught),
        ("Online", "Up to eight, against each other or together", Act::OpenLobby),
    ];
    for (k, (name, what, act)) in play.into_iter().enumerate() {
        let y = 126.0 + 65.0 * k as f32;
        let node = Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            padding: UiRect::horizontal(kit.u(18.0)),
            ..rect(64.0, y, 504.0, y + 60.0)
        };
        c.spawn(clickable(kit, act, Look::Tile, node)).with_children(|b| {
            b.spawn((kit.text(name, 24.0, TEXT, true), LineHeight::RelativeToFont(1.1)));
            b.spawn((kit.text(what, 15.0, MUTED, false), LineHeight::RelativeToFont(1.2)));
        });
    }
    let rest = [
        ("Load game", Act::OpenFiles(saves::Kind::Save)),
        ("Replays", Act::OpenFiles(saves::Kind::Replay)),
        ("Generals", Act::OpenGenerals),
        ("Options", Act::OpenOptions),
        ("Controls", Act::ShowControls),
        // A page is left by closing it.
        ("Exit", Act::QuitGame),
    ];
    let here = |a: &Act| match a {
        Act::QuitGame => !crate::platform::WEB,
        Act::OpenGenerals => !g2_rules::rules().generals.is_empty(),
        _ => true,
    };
    for (k, (name, act)) in rest.into_iter().filter(|(_, a)| here(a)).enumerate() {
        let (x, y) = (64.0 + 148.0 * (k % 3) as f32, 522.0 + 50.0 * (k / 3) as f32);
        button(c, kit, name, act, Look::Quiet, rect(x, y, x + 144.0, y + 44.0), 18.0);
    }
    if ui.lobby.kept.is_some() {
        // Beside the menu at the bottom: the page's soundtrack player opens at the top right.
        card(c, kit, rect(528.0, 516.0, 948.0, 692.0));
        strong(c, kit, "Your match is still on", rect(556.0, 532.0, 920.0, 568.0), 22.0, TEXT);
        let what = "The page closed in the middle of an online match. Its seat is kept for five minutes.";
        label(c, kit, what, rect(556.0, 570.0, 920.0, 620.0), 15.0, MUTED, false);
        button(c, kit, "Rejoin", Act::Rejoin, Look::Primary, rect(556.0, 628.0, 920.0, 676.0), 18.0);
    }
    label(c, kit, "Free and open source", rect(82.0, 650.0, 504.0, 676.0), 14.0, FAINT, false);
}

fn controls(c: &mut ChildSpawnerCommands, kit: &Kit, mine: &Keys) {
    header(c, kit, "Controls", Act::BackToMain);
    let powers = ("F1–F9, {points}", "Powers and superweapons; spend general's points");
    let touch = [
        ("Tap", "Select one of yours; with units selected, order them: move, attack, gather, build, repair"),
        ("Double tap", "Select every one of its kind on screen"),
        ("Drag", "Look around"),
        ("Hold still, then drag", "Draw a box: selects the units in it that fight, or all if none do"),
        ("Pinch", "Zoom; two fingers also look around"),
        ("Tap the grid", "Build, train, research; holding a cell cancels one (full refund)"),
        (
            "Drag a building or a power",
            "Lifting the finger sets it down; a second finger beside it, or Turn, turns the building",
        ),
        ("Tap the minimap", "Go there"),
        ("Army, Builder", "Select every unit that fights; the next idle constructor"),
        ("Attack, then tap", "Attack-move: fight whatever is on the way"),
        ("Guard, then tap; Hold", "Keep to a spot or a unit and fight who comes near; stand and shoot"),
        ("Queue", "While it is lit, orders wait for the ones before them, and buildings follow each other"),
        ("Stop, Deploy, Unload", "Shown when the selection has them; abilities are in the build grid"),
        ("Deselect", "Select nothing, so the next tap selects instead of ordering"),
    ];
    let keyboard = [
        (
            "Left click, drag; double click",
            "Select (a box: fighting units first, Ctrl takes all); add every one of its kind on screen",
        ),
        (
            "Right click",
            "Context order: attack, gather, build, repair, move; with a factory on the ground: rally point",
        ),
        ("Ctrl + right click", "Attack-move: fight whatever is on the way"),
        ("Shift (or {queue}) + an order", "Do it after the orders before it; with a building in hand, place several"),
        ("{stop}, {hold}, {guard}", "Stop; hold the position; guard the spot or the unit clicked next"),
        (
            "Click / right-click the grid",
            "Build (drag as you place it to turn it), train, research, abilities; right-click cancels one",
        ),
        ("Ctrl + 0–9, 0–9", "Make a control group, select it (twice: go there)"),
        ("Shift / Alt + 0–9", "Add the group to the selection / go to it; Ctrl + Shift adds to it"),
        ("{select-all}, {select-kind}", "Select all fighting units on screen, select more of the selected kinds"),
        (
            "Wheel; edge, middle drag",
            "Zoom, look around; {up}, {left}, {down}, {right} and the arrows too, {turn-left} / {turn-right} turn",
        ),
        (
            "{deploy}, {unload}",
            "Deploy or transform; everyone out; abilities: {ability-1}, {ability-2}, {ability-3}, {ability-4}",
        ),
        powers,
        ("{collector}, {builder}, {last-alert}", "Next collector; next idle constructor; go to the last attack"),
        (
            "{pause}, + / -, Esc, {mute}",
            "Pause, speed (or the buttons top left), menu, mute; {cancel-last} cancels the last",
        ),
    ];
    card(c, kit, rect(64.0, 100.0, 1216.0, 660.0));
    if !kit.touch {
        let r = rect(1022.0, 44.0, 1216.0, 88.0);
        button(c, kit, "Change the keys", Act::OpenKeys, Look::Button, r, 16.0);
    }
    for (k, (keys, what)) in if kit.touch { touch } else { keyboard }.into_iter().enumerate() {
        let y = 108.0 + 39.0 * k as f32;
        if k > 0 {
            c.spawn((Node { height: px(1), ..rect(88.0, y, 1192.0, y) }, BackgroundColor(HAIRLINE)));
        }
        strong(c, kit, &mine.fill(keys), rect(88.0, y, 390.0, y + 39.0), 16.0, TEXT);
        label(c, kit, &mine.fill(what), rect(400.0, y, 1192.0, y + 39.0), 16.0, MUTED, false);
    }
}

/// Every action and its key, a click on it asks for another.
fn keys(c: &mut ChildSpawnerCommands, kit: &Kit, ui: &Ui, mine: &Keys) {
    use crate::keys::{Action, GROUPS};
    header(c, kit, "Keys", Act::OpenOptions);
    let actions: Vec<Action> = Action::all().collect();
    for (k, (name, range)) in GROUPS.into_iter().enumerate() {
        let x = 64.0 + 389.0 * k as f32;
        card(c, kit, rect(x, 100.0, x + 374.0, 628.0));
        strong(c, kit, name, rect(x + 20.0, 112.0, x + 354.0, 146.0), 20.0, TEXT);
        for (i, &a) in actions[range].iter().enumerate() {
            let y = 154.0 + 46.5 * i as f32;
            label(c, kit, a.label(), rect(x + 20.0, y, x + 240.0, y + 38.0), 16.0, MUTED, false);
            let waits = ui.listening == Some(a);
            let (said, look) =
                if waits { ("Press a key".to_owned(), Look::Primary) } else { (mine.shown(a), Look::Cell) };
            let act = Act::Listen((!waits).then_some(a));
            button(c, kit, &said, act, look, rect(x + 244.0, y, x + 354.0, y + 38.0), 15.0);
        }
    }
    let said = match ui.listening {
        _ if !ui.key_note.is_empty() => ui.key_note.clone(),
        Some(a) => format!("Press the key for: {}. Esc leaves it as it is.", a.label()),
        None => "Click a key to change it. Numbers, F keys, arrows, + and - stay as they are.".to_owned(),
    };
    footnote(c, kit, &said, if ui.key_note.is_empty() { MUTED } else { ACCENT });
    button(c, kit, "Usual keys", Act::DefaultKeys, Look::Button, action(1), 18.0);
    button(c, kit, "Done", Act::OpenOptions, Look::Primary, action(0), 18.0);
}

/// The in-game menu: going on first, leaving last.
fn pause(c: &mut ChildSpawnerCommands, kit: &Kit, sim: &Sim, ui: &Ui) {
    // A match shared with another machine can't be saved, and one only watched not lost.
    let saving = saves::savable(sim).then_some(("Save game", Act::SaveGame));
    let losing = sim.playback.is_none().then_some(("Surrender", Act::Surrender));
    let items: Vec<(&str, Act)> = [
        Some(("Resume", Act::Resume)),
        saving,
        Some(("Options", Act::OpenOptions)),
        losing,
        Some(("Leave the match", Act::QuitToMenu)),
    ]
    .into_iter()
    .flatten()
    .collect();
    let tall = 104.0 + 56.0 * items.len() as f32 + if ui.notice.is_some() { 34.0 } else { 0.0 };
    let top = (720.0 - tall) / 2.0;
    card(c, kit, rect(460.0, top, 820.0, top + tall));
    strong(c, kit, "Menu", rect(492.0, top + 22.0, 788.0, top + 66.0), 30.0, TEXT);
    let first = top + 84.0;
    for (k, &(s, act)) in items.iter().enumerate() {
        let y = first + 56.0 * k as f32;
        let look = if k == 0 { Look::Primary } else { Look::Button };
        button(c, kit, s, act, look, rect(492.0, y, 788.0, y + 48.0), 18.0);
    }
    if let Some(said) = &ui.notice {
        let y = first + 56.0 * items.len() as f32;
        label(c, kit, said, rect(480.0, y, 800.0, y + 28.0), 15.0, ACCENT, true);
    }
}

/// Saved games or replays, the newest first, and what can be done with the picked one.
fn files(c: &mut ChildSpawnerCommands, kit: &Kit, f: &Files) {
    let (name, open, none) = match f.kind {
        saves::Kind::Save => ("Load game", "Load", "No saved games yet. Save game is in the in-game menu."),
        saves::Kind::Replay => ("Replays", "Watch", "No replays yet. Every finished match is kept here."),
    };
    header(c, kit, name, Act::BackToMain);
    let columns = [(88.0, 520.0), (540.0, 860.0), (880.0, 990.0), (1010.0, 1192.0)];
    card(c, kit, rect(64.0, 100.0, 1216.0, 628.0));
    if f.list.is_empty() {
        label(c, kit, none, rect(88.0, 330.0, 1192.0, 390.0), 18.0, MUTED, true);
    } else {
        for (s, (x0, x1)) in ["Match", "Sides", "Length", "Saved"].into_iter().zip(columns) {
            heading(c, kit, s, rect(x0, 110.0, x1, 136.0));
        }
    }
    for (row, (i, e)) in f.list.iter().enumerate().skip(f.page * FILES_PER_PAGE).take(FILES_PER_PAGE).enumerate() {
        let y = 138.0 + 44.0 * row as f32;
        let on = f.picked == Some(i);
        button(c, kit, "", Act::PickFile(i), Look::Row { on }, rect(74.0, y, 1206.0, y + 41.0), 12.0);
        let r = &e.replay_of;
        let what = match r.mission.and_then(|(id, d)| Some((g2_rules::rules().missions.get(id.0 as usize)?, d))) {
            Some((m, d)) => format!("{} ({})", m.name, d.name()),
            None => map_title(&r.map),
        };
        let what = if e.auto { format!("Autosave: {what}") } else { what };
        let sides: Vec<&str> = r.sides.iter().map(|&s| faction_tag(s)).collect();
        let cells = [what, sides.join(", "), clock(r.ticks), saves::ago(e.modified)];
        for (k, (s, (x0, x1))) in cells.iter().zip(columns).enumerate() {
            c.spawn(Node { align_items: AlignItems::Center, overflow: Overflow::clip(), ..rect(x0, y, x1, y + 41.0) })
                .with_child((
                    kit.text(s, 16.0, if k == 0 { TEXT } else { MUTED }, k == 0),
                    TextLayout::default().with_no_wrap(),
                ));
        }
    }
    if let Some(why) = &f.refused {
        label(c, kit, why, rect(180.0, 648.0, 800.0, 694.0), 15.0, BAD, false);
    }
    if f.list.len() > FILES_PER_PAGE {
        icon_button(c, kit, Icon::Left, Act::FilePage(-1), rect(64.0, 648.0, 110.0, 694.0));
        icon_button(c, kit, Icon::Right, Act::FilePage(1), rect(118.0, 648.0, 164.0, 694.0));
    }
    if f.picked.is_some() {
        let ask = if f.deleting { "Really delete?" } else { "Delete" };
        button(c, kit, ask, Act::DeletePicked, Look::Button, action(1), 18.0);
        button(c, kit, open, Act::OpenPicked, Look::Primary, action(0), 18.0);
    }
}

/// A saved game being played through to where it was left.
fn loading(c: &mut ChildSpawnerCommands, kit: &Kit, what: &str, percent: u32) {
    card(c, kit, rect(440.0, 268.0, 840.0, 452.0));
    strong(c, kit, what, rect(472.0, 286.0, 740.0, 322.0), 18.0, TEXT);
    label(c, kit, &format!("{percent}%"), rect(760.0, 286.0, 808.0, 322.0), 18.0, MUTED, false);
    let track = Node { border_radius: kit.round(4.0), ..rect(472.0, 336.0, 808.0, 344.0) };
    c.spawn((track, BackgroundColor(TRACK))).with_child((
        Node {
            width: Val::Percent(percent.min(100) as f32),
            height: Val::Percent(100.0),
            border_radius: kit.round(4.0),
            ..default()
        },
        BackgroundColor(ACCENT),
    ));
    button(c, kit, "Cancel", Act::BackToMain, Look::Button, rect(560.0, 372.0, 720.0, 420.0), 18.0);
}

/// The settings, each a field with its choices, and beside them what the mouse (or a finger) does
/// under the scheme chosen.
fn options(c: &mut ChildSpawnerCommands, kit: &Kit, ui: &Ui, s: &Settings) {
    use crate::settings::{Modifier, Pan, Scheme};
    header(c, kit, "Options", Act::CancelOptions);
    let screen = [
        ("Fullscreen", Opt::Fullscreen),
        ("Interface size", Opt::HudSize),
        ("Sound volume", Opt::Sound),
        ("Music volume", Opt::Music),
        ("Battlefield camera", Opt::Camera),
        ("Shake the view at blasts", Opt::Shake),
    ];
    let mouse = [
        ("Control scheme", Opt::Scheme),
        ("Panning", Opt::Pan),
        ("Alternate mouse panning", Opt::AlternatePan),
        ("Pan at the screen's edge", Opt::EdgePan),
        ("Keep the mouse in the window", Opt::LockMouse),
        ("Pan speed", Opt::PanSpeed),
        ("Zoom speed", Opt::ZoomSpeed),
        ("Zoom key", Opt::ZoomModifier),
    ];
    let rows = |c: &mut ChildSpawnerCommands, name: &str, rows: &[(&str, Opt)], x: f32| {
        strong(c, kit, name, rect(x, 112.0, x + 460.0, 146.0), 20.0, TEXT);
        for (k, &(name, opt)) in rows.iter().enumerate() {
            let y = 158.0 + 54.0 * k as f32;
            label(c, kit, name, rect(x, y, x + 270.0, y + 38.0), 16.0, MUTED, false);
            let (names, at) = option_choices(s, opt);
            let value = names[at].clone();
            let choices =
                names.into_iter().enumerate().map(|(i, n)| (n, Act::SetOption(opt, i as u8), i == at)).collect();
            combo(c, kit, ui, &value, Combo::Option(opt), choices, (x + 280.0, y, x + 512.0, y + 38.0));
        }
    };
    card(c, kit, rect(64.0, 100.0, 632.0, 628.0));
    card(c, kit, rect(648.0, 100.0, 1216.0, 628.0));
    let (select, order) = match s.scheme {
        Scheme::Classic => ("left", "left"),
        Scheme::Modern => ("left", "right"),
    };
    let pan_button = if s.pan_button() == MouseButton::Right { "right" } else { "middle" };
    let zoom = match s.zoom_modifier {
        Modifier::None => "the wheel".to_owned(),
        m => format!("{m:?} and the wheel"),
    };
    let mut lines = vec![
        format!("Select with the {select} mouse button, order with the {order} one."),
        "Place buildings and aim powers with the left one.".to_owned(),
        format!("Zoom with {zoom}."),
    ];
    if s.pan != Pan::Disabled {
        let edge = if s.edge_pan { " or at the screen's edge" } else { "" };
        lines.push(format!("Pan with the {pan_button} mouse button{edge}."));
    } else if s.edge_pan {
        lines.push("Pan at the screen's edge.".to_owned());
    }
    if kit.touch {
        lines = [
            "Tap to select, and again to order the selected units.",
            "Drag to look around, pinch to zoom.",
            "Hold a finger still, then drag, to select many.",
            "The settings at the right are a mouse's.",
        ]
        .map(str::to_owned)
        .to_vec();
    }
    strong(c, kit, "With these settings", rect(88.0, 484.0, 608.0, 512.0), 16.0, TEXT);
    let lines: Vec<_> = lines.iter().map(|l| (l.as_str(), 15.0, MUTED, false)).collect();
    prose(c, kit, rect(88.0, 516.0, 608.0, 626.0), &lines);
    rows(c, "Display and sound", &screen, 88.0);
    rows(c, "Mouse", &mouse, 672.0);
    button(c, kit, "Keys", Act::OpenKeys, Look::Button, action(2), 18.0);
    button(c, kit, "Reset all", Act::DefaultOptions, Look::Button, action(1), 18.0);
    button(c, kit, "Save", Act::AcceptOptions, Look::Primary, action(0), 18.0);
}

/// The skirmish page: a row a side (who plays it, colour, faction or general, team), the map
/// beside them, the match's rules and the player's general under them, and what kind of match it
/// is. With the map list open, that replaces it.
/// What the setting is about, on the skirmish page.
const OUTAGES: &str = "The AntiOrcCoalition's drones hang for 12 s now and then.";

fn setup(
    c: &mut ChildSpawnerCommands,
    kit: &Kit,
    ui: &Ui,
    maps: Option<&[g2_maps::SkirmishMap]>,
    preview: Option<Handle<Image>>,
) {
    if ui.map_select.is_some() {
        map_select(c, kit, ui, maps, preview, &ui.config.map, Act::MapPick);
        return;
    }
    let onslaught = ui.config.slots.iter().any(|s| s.ai == Some(AiLevel::Onslaught));
    header(c, kit, if onslaught { "Onslaught" } else { "Skirmish" }, Act::BackToMain);
    card(c, kit, rect(64.0, 100.0, 836.0, 458.0));
    card(c, kit, rect(64.0, 474.0, 836.0, 628.0));
    card(c, kit, rect(852.0, 100.0, 1216.0, 458.0));
    card(c, kit, rect(852.0, 474.0, 1216.0, 628.0));
    // The rules first: the lists of the rows above open over them.
    for (s, x) in [("Starting money", 88.0), ("Fog of war", 334.0), ("Seed", 580.0)] {
        heading(c, kit, s, rect(x, 484.0, x + 230.0, 508.0));
    }
    let cash = |c: i64| format!("${}", thousands(c));
    let credits = CREDITS.iter().map(|&k| (cash(k), Act::SetCredits(k), k == ui.config.credits)).collect();
    combo(c, kit, ui, &cash(ui.config.credits), Combo::Credits, credits, (88.0, 510.0, 318.0, 548.0));
    let on = |b: bool| if b { "On" } else { "Off" }.to_owned();
    let fog = [true, false].map(|f| (on(f), Act::SetFog(f), f == ui.config.fog)).into();
    combo(c, kit, ui, &on(ui.config.fog), Combo::Fog, fog, (334.0, 510.0, 564.0, 548.0));
    let seeds = (1..=SEEDS).map(|s| (s.to_string(), Act::SetSeed(s), s == ui.config.seed)).collect();
    combo(c, kit, ui, &ui.config.seed.to_string(), Combo::Seed, seeds, (580.0, 510.0, 812.0, 548.0));
    // Only who flies over the link feels them.
    if ui.config.slots.iter().any(|s| s.faction == Faction::Aoc) {
        strong(c, kit, "Skylink outages", rect(88.0, 566.0, 230.0, 604.0), 16.0, TEXT);
        label(c, kit, OUTAGES, rect(230.0, 566.0, 564.0, 604.0), 14.0, MUTED, false);
        let outages = [true, false].map(|o| (on(o), Act::SetOutages(o), o == ui.config.outages)).into();
        combo(c, kit, ui, &on(ui.config.outages), Combo::Outages, outages, (580.0, 566.0, 812.0, 604.0));
    }
    for (s, x) in [("Player", 88.0), ("Side", 378.0), ("Team", 666.0)] {
        heading(c, kit, s, rect(x, 108.0, x + 140.0, 134.0));
    }
    let starts = maps.and_then(|m| m.iter().find(|m| m.name == ui.config.map)).map_or(2, |m| m.starts);
    let colours = crate::models::team_slots(&ui.config.slots.iter().map(|s| s.faction).collect::<Vec<_>>());
    let n = ui.config.slots.len();
    for (i, y) in (0..MAX_PLAYERS.min(starts.max(n))).map(|i| (i, 136.0 + 39.5 * i as f32)) {
        let at = |x0: f32, x1: f32| rect(x0, y, x1, y + 35.0);
        let span = |x0: f32, x1: f32| (x0, y, x1, y + 35.0);
        // An AI seat's levels; the last seat beyond two may also be closed.
        let levels = |now: Option<AiLevel>, closable: bool| {
            let mut v: Vec<Choice> = [AiLevel::Easy, AiLevel::Normal, AiLevel::Hard, AiLevel::Onslaught]
                .into_iter()
                .map(|l| (ai_name(l).to_owned(), Act::SetPlayer(i, Some(l)), now == Some(l)))
                .collect();
            if closable {
                v.push(("Closed".to_owned(), Act::SetPlayer(i, None), false));
            }
            v
        };
        match ui.config.slots.get(i).zip(colours.get(i)) {
            Some((slot, &colour)) => {
                match slot.ai {
                    None => fixed(c, kit, "You", at(88.0, 318.0), TEXT),
                    Some(level) => {
                        let choices = levels(Some(level), i > 1 && i == n - 1);
                        combo(c, kit, ui, ai_name(level), Combo::Player(i), choices, span(88.0, 318.0));
                    }
                }
                let chip = rect(330.0, y + 4.5, 366.0, y + 30.5);
                swatch(c, kit, crate::models::TEAM_PALETTE[colour], chip);
                let sides = side_choices((slot.faction, slot.general), |f, g| Act::SetSide(i, f, g));
                let side = side_name(slot.faction, slot.general);
                combo(c, kit, ui, &side, Combo::Side(i), sides, span(378.0, 654.0));
                let teams = (0..=MAX_TEAMS).map(|t| (team_name(t), Act::SetTeam(i, t), t == slot.team)).collect();
                combo(c, kit, ui, &team_name(slot.team), Combo::Team(i), teams, span(666.0, 812.0));
            }
            None if i == n => {
                combo(c, kit, ui, "Add a player", Combo::Player(i), levels(None, false), span(88.0, 318.0))
            }
            None => fixed(c, kit, "Open", at(88.0, 318.0), FAINT),
        }
    }
    // The map: preview, name, and the button to the map selection.
    picture(c, kit, preview, rect(924.0, 116.0, 1144.0, 336.0));
    strong(c, kit, &map_title(&ui.config.map), rect(876.0, 344.0, 1090.0, 392.0), 18.0, TEXT);
    label(c, kit, &format!("{starts} starts"), rect(1100.0, 344.0, 1192.0, 392.0), 15.0, MUTED, false);
    button(c, kit, "Change map", Act::ToggleMapList, Look::Button, rect(876.0, 398.0, 1192.0, 442.0), 16.0);
    // What this match is.
    let mode = if onslaught {
        "The enemy has no base. Ten waves of its army come at you, the first at 2:30, then one every 75 seconds. \
         Outlast the last one."
    } else {
        "Destroy every enemy base building; defences don't count. Players on one team win together."
    };
    prose(c, kit, rect(876.0, 490.0, 1192.0, 620.0), &[("How to win", 16.0, TEXT, true), (mode, 15.0, MUTED, false)]);
    if let Some(why) = &ui.start_refused {
        footnote(c, kit, why, WARN);
    }
    button(c, kit, "Start match", Act::Start, Look::Primary, action(0), 18.0);
}

/// The map list with the picked map's preview beside it. `current` is lit; a row does `pick` (the
/// skirmish page keeps the list open on a pick, the network host's closes it).
fn map_select(
    c: &mut ChildSpawnerCommands,
    kit: &Kit,
    ui: &Ui,
    maps: Option<&[g2_maps::SkirmishMap]>,
    preview: Option<Handle<Image>>,
    current: &str,
    pick: fn(usize) -> Act,
) {
    header(c, kit, "Choose a map", Act::CancelMapList);
    card(c, kit, rect(64.0, 100.0, 836.0, 628.0));
    card(c, kit, rect(852.0, 100.0, 1216.0, 628.0));
    let Some(maps) = maps else {
        label(c, kit, "Loading the maps…", rect(88.0, 330.0, 812.0, 390.0), 18.0, MUTED, true);
        return;
    };
    let pages = maps.len().div_ceil(MAPS_PER_PAGE).max(1);
    let page = ui.map_page.min(pages - 1);
    for (line, (i, m)) in maps.iter().enumerate().skip(page * MAPS_PER_PAGE).take(MAPS_PER_PAGE).enumerate() {
        let (column, row) = (line / (MAPS_PER_PAGE / 2), line % (MAPS_PER_PAGE / 2));
        let (x, y) = (76.0 + 376.0 * column as f32, 112.0 + 42.0 * row as f32);
        let node = Node {
            padding: UiRect::horizontal(kit.u(12.0)),
            justify_content: JustifyContent::SpaceBetween,
            overflow: Overflow::clip(),
            ..rect(x, y, x + 372.0, y + 39.0)
        };
        c.spawn(clickable(kit, pick(i), Look::Row { on: m.name == current }, node)).with_children(|r| {
            r.spawn((kit.text(&map_title(&m.name), 16.0, TEXT, false), TextLayout::default().with_no_wrap()));
            r.spawn((kit.text(&m.starts.to_string(), 15.0, MUTED, false), TextLayout::default().with_no_wrap()));
        });
    }
    picture(c, kit, preview, rect(876.0, 124.0, 1192.0, 440.0));
    strong(c, kit, &map_title(current), rect(876.0, 452.0, 1192.0, 500.0), 22.0, TEXT);
    let starts = maps.iter().find(|m| m.name == current).map_or(2, |m| m.starts);
    label(c, kit, &format!("For up to {starts} players"), rect(876.0, 500.0, 1192.0, 526.0), 15.0, MUTED, false);
    icon_button(c, kit, Icon::Left, Act::MapPage(-1), rect(64.0, 648.0, 110.0, 694.0));
    icon_button(c, kit, Icon::Right, Act::MapPage(1), rect(118.0, 648.0, 164.0, 694.0));
    let count = format!("Page {} of {pages}, {} maps", page + 1, maps.len());
    label(c, kit, &count, rect(182.0, 648.0, 700.0, 694.0), 15.0, MUTED, false);
    button(c, kit, "Use this map", Act::ToggleMapList, Look::Primary, action(0), 18.0);
}

/// The lobby: the open games, the picked one's details, who the player is, and a code to join by.
fn lobby(c: &mut ChildSpawnerCommands, kit: &Kit, ui: &Ui, net: &crate::lobby::Net) {
    use crate::lobby::Entry;
    header(c, kit, "Online", Act::LeaveLobby);
    card(c, kit, rect(64.0, 100.0, 780.0, 628.0));
    card(c, kit, rect(796.0, 100.0, 1216.0, 262.0));
    card(c, kit, rect(796.0, 278.0, 1216.0, 498.0));
    card(c, kit, rect(796.0, 514.0, 1216.0, 628.0));
    let (games, state) = match net {
        crate::lobby::Net::Browsing(d) => {
            let state = match &d.trouble {
                Some(why) => why.as_str(),
                None if !d.answered => "Asking the server…",
                None => "No open games right now. Host one, and send others its link.",
            };
            (d.games.as_slice(), state)
        }
        _ => (&[][..], ""),
    };
    strong(c, kit, "Open games", rect(88.0, 112.0, 756.0, 146.0), 20.0, TEXT);
    for (i, g) in games.iter().take(10).enumerate() {
        let y = 154.0 + 46.0 * i as f32;
        let state = match (g.compatible, g.at.open()) {
            (false, _) => "Other version".to_owned(),
            (_, false) => "Full".to_owned(),
            _ => format!("{} of {}", g.at.taken, g.at.total),
        };
        let on = ui.lobby.picked.as_ref() == Some(&g.at.code);
        let node = Node {
            padding: UiRect::horizontal(kit.u(12.0)),
            column_gap: kit.u(12.0),
            overflow: Overflow::clip(),
            ..rect(76.0, y, 768.0, y + 43.0)
        };
        c.spawn(clickable(kit, Act::PickGame(i), Look::Row { on }, node)).with_children(|r| {
            r.spawn((kit.text(&g.at.name, 16.0, TEXT, true), TextLayout::default().with_no_wrap()));
            let map = Node { flex_grow: 1.0, ..default() };
            r.spawn(map).with_child((
                kit.text(&map_title(&g.at.map), 15.0, MUTED, false),
                TextLayout::default().with_no_wrap(),
            ));
            r.spawn((kit.text(&state, 15.0, MUTED, false), TextLayout::default().with_no_wrap()));
        });
    }
    if games.is_empty() {
        label(c, kit, state, rect(120.0, 330.0, 724.0, 400.0), 16.0, MUTED, true);
    }
    match games.iter().find(|g| Some(&g.at.code) == ui.lobby.picked.as_ref()) {
        Some(g) => {
            strong(c, kit, &g.at.name, rect(820.0, 290.0, 1192.0, 324.0), 20.0, TEXT);
            let info = [
                ("Map", map_title(&g.at.map)),
                ("Mode", (if g.at.waves { "Onslaught together" } else { "Versus" }).to_owned()),
                ("Players", format!("{} of {}", g.at.taken, g.at.total)),
                ("Code", g.at.code.clone()),
            ];
            stats(c, kit, (820.0, 920.0, 1192.0), 330.0, &info);
        }
        None => prose(
            c,
            kit,
            rect(820.0, 296.0, 1192.0, 490.0),
            &[
                ("Up to eight players", 20.0, TEXT, true),
                (
                    "Host opens a game with a seat for every start of the map. Others take one from the list, by its \
                     code or by the link you send, and the computer can play too. Join takes the game picked in the \
                     list.",
                    15.0,
                    MUTED,
                    false,
                ),
            ],
        ),
    }
    heading(c, kit, "Join by code", rect(820.0, 524.0, 1192.0, 552.0));
    entry(c, kit, ui, Entry::Code, rect(820.0, 556.0, 1040.0, 600.0));
    button(c, kit, "Join", Act::JoinByCode, Look::Button, rect(1052.0, 556.0, 1192.0, 600.0), 16.0);
    // Last: its list opens over the cards below.
    label(c, kit, "Name", rect(820.0, 124.0, 890.0, 166.0), 15.0, MUTED, false);
    entry(c, kit, ui, Entry::Name, rect(896.0, 124.0, 1192.0, 166.0));
    label(c, kit, "Side", rect(820.0, 186.0, 890.0, 228.0), 15.0, MUTED, false);
    let sides = side_choices((ui.lobby.faction, ui.lobby.general), Act::NetSide);
    let side = side_name(ui.lobby.faction, ui.lobby.general);
    combo(c, kit, ui, &side, Combo::NetSide, sides, (896.0, 186.0, 1192.0, 228.0));
    if let Some(note) = &ui.lobby.note {
        footnote(c, kit, note, WARN);
    }
    let (host, join) =
        if ui.lobby.picked.is_some() { (Look::Button, Look::Primary) } else { (Look::Primary, Look::Button) };
    button(c, kit, "Join game", Act::JoinGame, join, action(1), 18.0);
    button(c, kit, "Host game", Act::HostGame, host, action(0), 18.0);
}

/// A game before it starts: a row a seat with a check once its player is ready, the map and the
/// mode, the code it is joined by, and who came and went. The host sets all of it but the others'
/// sides.
#[allow(clippy::too_many_arguments)]
fn net_game(
    c: &mut ChildSpawnerCommands,
    kit: &Kit,
    ui: &Ui,
    net: &crate::lobby::Net,
    maps: Option<&[g2_maps::SkirmishMap]>,
    preview: Option<Handle<Image>>,
) {
    use crate::lobby::{Fill, Kind};
    let game = net.game();
    if ui.map_select.is_some()
        && let Some(g) = game.as_ref().filter(|g| g.host)
    {
        map_select(c, kit, ui, maps, preview, &g.map, Act::NetMap);
        return;
    }
    header(c, kit, "Game lobby", Act::LeaveGame);
    card(c, kit, rect(64.0, 100.0, 836.0, 458.0));
    card(c, kit, rect(64.0, 474.0, 836.0, 628.0));
    let mut lines = net.log();
    let Some(game) = game else {
        label(c, kit, "Connecting…", rect(88.0, 230.0, 812.0, 290.0), 18.0, MUTED, true);
        lines.extend(ui.lobby.note.clone());
        let lines: Vec<_> = lines.iter().map(|l| (l.as_str(), 15.0, MUTED, false)).collect();
        prose(c, kit, rect(88.0, 486.0, 812.0, 620.0), &lines);
        return;
    };
    let host = game.host;
    // The code it is joined by, for the host; who came and went: the newest, as far back as there is room.
    let mut top = 484.0;
    if let crate::lobby::Net::Hosting(h) = net {
        match h.code.as_deref() {
            Some(code) => {
                strong(c, kit, code, rect(88.0, 482.0, 260.0, 526.0), 34.0, ACCENT);
                let how = "Others join with this code, or with the link Invite sends.";
                label(c, kit, how, rect(270.0, 482.0, 812.0, 526.0), 15.0, MUTED, false);
            }
            None => label(c, kit, "Opening the game…", rect(88.0, 482.0, 812.0, 526.0), 16.0, MUTED, false),
        }
        top = 532.0;
    }
    lines.push(
        (if host {
            "You can start once everyone is ready. Any change here asks them again; free seats stay empty."
        } else {
            "Press Ready when you are; the host starts the game. If the host changes something, you are asked again."
        })
        .to_owned(),
    );
    let shown = lines.len().saturating_sub(if host { 3 } else { 5 });
    let lines: Vec<_> = lines[shown..].iter().map(|l| (l.as_str(), 15.0, MUTED, false)).collect();
    prose(c, kit, rect(88.0, top, 812.0, 624.0), &lines);

    // The map and the mode: preview, name, the host's button and choice.
    card(c, kit, rect(852.0, 100.0, 1216.0, 458.0));
    card(c, kit, rect(852.0, 474.0, 1216.0, 628.0));
    picture(c, kit, preview, rect(924.0, 116.0, 1144.0, 336.0));
    strong(c, kit, &map_title(&game.map), rect(876.0, 344.0, 1192.0, 392.0), 18.0, TEXT);
    if host {
        button(c, kit, "Change map", Act::ToggleMapList, Look::Button, rect(876.0, 398.0, 1192.0, 442.0), 16.0);
    }
    let mode = if game.coop { "Onslaught together" } else { "Versus" };
    if host {
        let modes = [(false, "Versus"), (true, "Onslaught together")]
            .map(|(m, s)| (s.to_owned(), Act::NetMode(m), m == game.coop))
            .into();
        combo(c, kit, ui, mode, Combo::NetMode, modes, (876.0, 486.0, 1192.0, 522.0));
    } else {
        strong(c, kit, mode, rect(876.0, 486.0, 1192.0, 522.0), 16.0, TEXT);
    }
    let about = if game.coop {
        "Everyone on one team against ten waves from the far side of the map: the first at 2:30, then one every 75 \
         seconds."
    } else {
        "Destroy every enemy base building; defences don't count. Players on one team win together."
    };
    prose(c, kit, rect(876.0, 526.0, 1192.0, 588.0), &[(about, 15.0, MUTED, false)]);
    if game.rows.iter().any(|r| r.kind != Kind::Open && r.side.faction == Faction::Aoc) {
        let name = |on: bool| format!("Skylink outages: {}", if on { "on" } else { "off" });
        if host {
            let outages = [true, false].map(|o| (name(o), Act::NetOutages(o), o == game.outages)).into();
            let now = name(game.outages);
            combo(c, kit, ui, &now, Combo::NetOutages, outages, (876.0, 590.0, 1192.0, 622.0));
        } else {
            strong(c, kit, &name(game.outages), rect(876.0, 590.0, 1192.0, 622.0), 15.0, TEXT);
        }
    }

    for (s, x) in [("Ready", 82.0), ("Player", 136.0), ("Side", 394.0), ("Team", 676.0)] {
        heading(c, kit, s, rect(x, 108.0, x + 140.0, 134.0));
    }
    let colours = crate::models::team_slots(&game.rows.iter().map(|r| r.side.faction).collect::<Vec<_>>());
    let n = game.rows.len();
    let seat = |i: usize, now: Option<&Kind>| {
        let levels = [AiLevel::Easy, AiLevel::Normal, AiLevel::Hard];
        let mut v: Vec<Choice> = vec![("Open".to_owned(), Act::NetSeat(i, Fill::Open), now == Some(&Kind::Open))];
        v.extend(
            levels
                .map(|l| (ai_name(l).to_owned(), Act::NetSeat(i, Fill::Computer(l)), now == Some(&Kind::Computer(l)))),
        );
        if now.is_some() {
            v.push(("Closed".to_owned(), Act::NetSeat(i, Fill::Closed), false));
        }
        v
    };
    let row_y = |i: usize| 136.0 + 39.5 * i as f32;
    for (i, row) in game.rows.iter().enumerate() {
        let y = row_y(i);
        let at = |x0: f32, x1: f32| rect(x0, y, x1, y + 35.0);
        let span = |x0: f32, x1: f32| (x0, y, x1, y + 35.0);
        let name = match &row.kind {
            Kind::Open => "Open",
            Kind::Computer(level) => ai_name(*level),
            Kind::Waves => "Onslaught",
            Kind::Player { name, .. } => name,
        };
        // The mark: filled once ready; the host always is.
        if let Kind::Player { ready, .. } = row.kind {
            let (fill, edge) = if ready { (GOOD, GOOD) } else { (Color::NONE, veil(0.4)) };
            c.spawn((
                Node {
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::MAX,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..rect(90.0, y + 4.5, 116.0, y + 30.5)
                },
                BackgroundColor(fill),
                BorderColor::all(edge),
            ))
            .with_children(|m| {
                if ready {
                    kit.sign(m, Icon::Check, 15.0, ON_ACCENT);
                }
            });
        }
        let waves = row.kind == Kind::Waves;
        if host && i > 0 && !waves {
            combo(c, kit, ui, name, Combo::NetSeat(i), seat(i, Some(&row.kind)), span(136.0, 336.0));
        } else {
            let ink = match row.kind {
                _ if row.own => ACCENT,
                Kind::Open => FAINT,
                _ => TEXT,
            };
            fixed(c, kit, name, at(136.0, 336.0), ink);
        }
        let now = (row.side.faction, row.side.general);
        let side = side_name(now.0, now.1);
        // Whoever takes a free seat brings their own side.
        if row.kind != Kind::Open {
            swatch(c, kit, crate::models::TEAM_PALETTE[colours[i]], rect(347.0, y + 4.5, 383.0, y + 30.5));
        }
        match row.kind {
            Kind::Open => {}
            _ if row.own => {
                combo(c, kit, ui, &side, Combo::NetSide, side_choices(now, Act::NetSide), span(394.0, 664.0));
            }
            Kind::Computer(_) if host => {
                let sides = side_choices(now, |f, g| Act::NetRowSide(i, f, g));
                combo(c, kit, ui, &side, Combo::NetRowSide(i), sides, span(394.0, 664.0));
            }
            _ => fixed(c, kit, &side, at(394.0, 664.0), TEXT),
        }
        if host && !game.coop {
            let teams = (0..=MAX_TEAMS).map(|t| (team_name(t), Act::NetTeam(i, t), t == row.team)).collect();
            combo(c, kit, ui, &team_name(row.team), Combo::NetTeam(i), teams, span(676.0, 812.0));
        } else {
            fixed(c, kit, &team_name(row.team), at(676.0, 812.0), TEXT);
        }
    }
    if game.more {
        let y = row_y(n);
        // The waves' row is none of the host's.
        let i = n - usize::from(game.coop);
        combo(c, kit, ui, "Add a seat", Combo::NetSeat(i), seat(i, None), (136.0, y, 336.0, y + 35.0));
    }
    if let Some(note) = &ui.lobby.note {
        footnote(c, kit, note, WARN);
    }
    if host {
        if matches!(net, crate::lobby::Net::Hosting(h) if h.code.is_some()) {
            button(c, kit, "Invite", Act::InviteFriend, Look::Button, action(1), 18.0);
        }
        let s = if game.ready { "Starting…" } else { "Start match" };
        button(c, kit, s, Act::NetStart, Look::Primary, action(0), 18.0);
    } else {
        let (s, look) = if game.ready { ("Not ready", Look::Button) } else { ("Ready", Look::Primary) };
        button(c, kit, s, Act::NetAccept, look, action(0), 18.0);
    }
}

/// The score screen: the outcome, a row of totals a player, the match's details below.
fn end_screen(c: &mut ChildSpawnerCommands, kit: &Kit, sim: &Sim, ui: &Ui) {
    let world = &sim.world;
    let winner = world.winner();
    // Watching two AIs play (the local player is one of them) has no victory to claim.
    let watched = world.is_ai(sim.local) || sim.playback.is_some();
    // A side wins together: an ally who fell before the end won too, as in Generals.
    let (headline, ink) = match winner {
        // A mission's result is the mission's, whoever played the seat.
        _ if let Some(won) = world.mission().and_then(|r| r.result) => {
            if won {
                ("Mission accomplished", ACCENT)
            } else {
                ("Mission failed", BAD)
            }
        }
        _ if watched => ("Match over", TEXT),
        Some(_) if world.won(sim.local) => ("Victory", ACCENT),
        Some(_) => ("Defeat", BAD),
        None => ("Match over", TEXT),
    };
    strong(c, kit, headline, rect(64.0, 34.0, 900.0, 104.0), 60.0, ink);
    let map = &sim.setup.map.name;
    let about = format!("{}  ·  {}  ·  seed {}", map_title(map), clock(world.tick()), sim.setup.seed);
    label(c, kit, &about, rect(66.0, 106.0, 900.0, 136.0), 17.0, MUTED, false);
    let columns = [
        ("Player", 116.0, 330.0),
        ("Units built", 330.0, 436.0),
        ("Units lost", 436.0, 542.0),
        ("Buildings built", 542.0, 658.0),
        ("Buildings lost", 658.0, 774.0),
        ("Kills", 774.0, 870.0),
        ("Money", 870.0, 1010.0),
        ("Result", 1010.0, 1196.0),
    ];
    let rows = world.players().len();
    let end = 192.0 + 38.0 * rows as f32;
    card(c, kit, rect(64.0, 150.0, 1216.0, end + 8.0));
    for (k, (s, x0, x1)) in columns.into_iter().enumerate() {
        label(c, kit, s, rect(x0, 158.0, x1, 188.0), 14.0, MUTED, k > 0);
    }
    for i in 0..rows {
        let id = PlayerId(i as u8);
        let s = world.stats(id);
        let y = 192.0 + 38.0 * i as f32;
        c.spawn((Node { height: px(1), ..rect(84.0, y, 1196.0, y) }, BackgroundColor(HAIRLINE)));
        swatch(c, kit, sim.team_color(id), rect(84.0, y + 11.0, 102.0, y + 27.0));
        let won = world.won(id);
        let result = match s.defeated_at {
            Some(t) => format!("Out at {}", clock(t)),
            None if won => "Winner".to_owned(),
            None => String::new(),
        };
        let values = [
            side_name(world.player(id).faction, world.player(id).general),
            s.units_built.to_string(),
            s.units_lost.to_string(),
            s.buildings_built.to_string(),
            s.buildings_lost.to_string(),
            s.kills.to_string(),
            format!("${}", thousands(s.earned)),
            result,
        ];
        for (k, (v, (_, x0, x1))) in values.iter().zip(columns).enumerate() {
            let color = if won && k == 7 { ACCENT } else { TEXT };
            label(c, kit, v, rect(x0, y, x1, y + 38.0), 16.0, color, k > 0);
        }
    }
    let mut lines: Vec<(String, Color, bool)> = Vec::new();
    if sim.playback.as_ref().is_some_and(|p| p.strayed) {
        let why = "The replay stops here: it was recorded by another version of the game, whose rules differ.";
        lines.push((why.to_owned(), WARN, false));
    }
    if let Some(run) = world.mission() {
        let outcome = match run.result {
            Some(true) => "accomplished",
            Some(false) => "failed",
            None => "abandoned",
        };
        lines.push((format!("{}: {outcome}", run.def.name), TEXT, true));
        for (o, s) in run.def.objectives.iter().zip(&run.objectives) {
            let (_, ink) = objective_mark(*s);
            lines.push((o.text.to_owned(), ink, false));
        }
    }
    if !lines.is_empty() && end < 560.0 {
        card(c, kit, rect(64.0, end + 24.0, 1216.0, 628.0));
        let lines: Vec<_> = lines.iter().map(|(s, ink, bold)| (s.as_str(), 16.0, *ink, *bold)).collect();
        prose(c, kit, rect(88.0, end + 38.0, 1192.0, 622.0), &lines);
    }
    let menu = |c: &mut ChildSpawnerCommands| {
        button(c, kit, "Main menu", Act::QuitToMenu, Look::Button, rect(64.0, 648.0, 258.0, 694.0), 18.0);
    };
    menu(c);
    if sim.playback.is_some() {
        button(c, kit, "Replays", Act::OpenFiles(saves::Kind::Replay), Look::Primary, action(0), 18.0);
        return;
    }
    if let Some(battle) = crate::challenge::Battle::of(sim) {
        // A win leads on to the next battle, the ladder's page opening there.
        let on = world.won(sim.local) && battle.rung + 1 < crate::challenge::RUNGS;
        let (next, again) = if on { (Look::Primary, Look::Button) } else { (Look::Button, Look::Primary) };
        let (a, b) = if on { (1, 0) } else { (0, 1) };
        button(c, kit, if on { "Next battle" } else { "Challenge" }, Act::OpenChallenge, next, action(b), 18.0);
        button(c, kit, "Play again", Act::StartBattle, again, action(a), 18.0);
        return;
    }
    let (again, other, other_label) = if ui.in_mission {
        (Act::StartMission, Act::OpenMissions, "Missions")
    } else if ui.in_training {
        (Act::StartTraining, Act::OpenMissions, "Missions")
    } else {
        (Act::Start, Act::ChangeSetup, "Change setup")
    };
    button(c, kit, other_label, other, Look::Button, action(1), 18.0);
    button(c, kit, "Play again", again, Look::Primary, action(0), 18.0);
}

/// Waits for the picture of a unit (`thumbs.rs`) and then shows it.
#[derive(Component)]
pub(super) struct Picture(Key);

pub(super) fn pictures(
    mut commands: Commands,
    thumbs: Option<ResMut<crate::thumbs::Thumbs>>,
    waiting: Query<(Entity, &Picture), Without<ImageNode>>,
) {
    let Some(mut thumbs) = thumbs else { return };
    for (e, p) in &waiting {
        if let Some(image) = thumbs.get(p.0) {
            commands.entity(e).insert(ImageNode::new(image));
        }
    }
}

/// The Generals page: the twelve down the left under their sides' colours, and beside them the
/// picked one's picture and what they do otherwise than their side.
fn generals(c: &mut ChildSpawnerCommands, kit: &Kit, ui: &Ui) {
    let rules = g2_rules::rules();
    header(c, kit, "Generals", Act::BackToMain);
    let Some(general) = rules.generals.get(ui.shown_general.0 as usize) else { return };
    card(c, kit, rect(64.0, 100.0, 364.0, 628.0));
    let pitch = 512.0 / rules.generals.len() as f32;
    for (i, g) in rules.generals.iter().enumerate() {
        let id = GeneralId(i as u16);
        let y = 108.0 + pitch * i as f32;
        let node = Node {
            padding: UiRect::horizontal(kit.u(12.0)),
            column_gap: kit.u(14.0),
            ..rect(74.0, y, 354.0, y + pitch - 4.0)
        };
        let on = id == ui.shown_general;
        c.spawn(clickable(kit, Act::ShowGeneral(id), Look::Row { on }, node)).with_children(|r| {
            kit.sign(r, Icon::of_general(id), 34.0, crate::hud::trim(g.faction));
            r.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
                t.spawn((kit.text(g.name, 17.0, TEXT, true), LineHeight::RelativeToFont(1.15)));
                t.spawn((kit.text(faction_name(g.faction), 13.0, MUTED, false), LineHeight::RelativeToFont(1.15)));
            });
        });
    }
    card(c, kit, rect(380.0, 100.0, 1216.0, 628.0));
    portrait(c, kit, general.faction, Some(ui.shown_general), rect(400.0, 120.0, 530.0, 250.0));
    // Pictures of what only they have, from the right.
    let own = crate::dossier::own(rules, ui.shown_general);
    let left = 1196.0 - own.len() as f32 * 118.0;
    for (k, &def) in own.iter().enumerate() {
        let x = left + 8.0 + k as f32 * 118.0;
        let team = general.faction as usize;
        let node = Node {
            border_radius: kit.round(ROUND_SMALL),
            ..rect(x, 140.0, x + 110.0, 140.0 + 110.0 / crate::thumbs::ASPECT)
        };
        c.spawn((
            node,
            BackgroundColor(veil(0.09)),
            Picture(Key { def, faction: Some(general.faction), team, model: None }),
        ));
        let name = rules.def(def).name.split_once(' ').map_or("", |n| n.1);
        label(c, kit, name, rect(x - 4.0, 212.0, x + 114.0, 233.0), 12.0, MUTED, true);
    }
    strong(c, kit, general.name, rect(552.0, 118.0, left, 152.0), 26.0, TEXT);
    prose(
        c,
        kit,
        rect(552.0, 154.0, left, 256.0),
        &[(faction_name(general.faction), 14.0, MUTED, false), (general.text, 16.0, TEXT, false)],
    );
    let column = Node {
        flex_direction: FlexDirection::Column,
        row_gap: kit.u(8.0),
        overflow: Overflow::clip(),
        ..rect(400.0, 268.0, 1196.0, 622.0)
    };
    c.spawn(column).with_children(|t| {
        for (kind, what) in crate::dossier::lines(rules, ui.shown_general) {
            t.spawn(Node { column_gap: kit.u(12.0), flex_shrink: 0.0, ..default() }).with_children(|r| {
                r.spawn(Node { width: kit.u(150.0), flex_shrink: 0.0, ..default() })
                    .with_child((kit.text(kind, 14.0, MUTED, true), LineHeight::RelativeToFont(1.25)));
                r.spawn(Node { flex_grow: 1.0, flex_basis: px(0), ..default() })
                    .with_child((kit.text(&what, 14.0, TEXT, false), LineHeight::RelativeToFont(1.25)));
            });
        }
    });
}

/// The campaign: the missions down the left, the picked one's map, briefing and objectives beside
/// them, and the difficulty to play it at. A mission opens once the one before it is won.
fn missions(c: &mut ChildSpawnerCommands, kit: &Kit, ui: &Ui, profile: &Profile, preview: Option<Handle<Image>>) {
    let rules = g2_rules::rules();
    let picked = rules.mission(ui.mission);
    header(c, kit, "Missions", Act::BackToMain);
    let won = rules.missions.iter().filter(|m| profile.won(m.key)).count();
    let count = format!("{won} of {} won", rules.missions.len());
    c.spawn(Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::FlexEnd,
        ..rect(900.0, 34.0, 1216.0, 78.0)
    })
    .with_child(kit.text(&count, 16.0, MUTED, false));
    card(c, kit, rect(64.0, 100.0, 444.0, 628.0));
    let pitch = (512.0 / rules.missions.len() as f32).min(64.0);
    for (i, m) in rules.missions.iter().enumerate() {
        let y = 108.0 + pitch * i as f32;
        let open = profile.unlocked(rules, i);
        let won: Vec<&str> =
            Difficulty::ALL.into_iter().filter(|&d| profile.won_at(m.key, d)).map(|d| d.name()).collect();
        let state = match (won.is_empty(), open) {
            (false, _) => format!("Won on {}", won.join(", ").to_lowercase()),
            (true, true) => faction_name(m.sides[0].faction).to_owned(),
            (true, false) => "Locked".to_owned(),
        };
        let on = i == ui.mission.0 as usize;
        let ink = if open { TEXT } else { FAINT };
        let node = Node {
            padding: UiRect::horizontal(kit.u(14.0)),
            column_gap: kit.u(14.0),
            ..rect(74.0, y, 434.0, y + pitch - 4.0)
        };
        c.spawn(clickable(kit, Act::PickMission(i as u16), Look::Row { on }, node)).with_children(|r| {
            r.spawn(Node { width: kit.u(18.0), ..default() }).with_child(kit.text(
                &(i + 1).to_string(),
                20.0,
                if on { ACCENT } else { FAINT },
                true,
            ));
            r.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
                t.spawn((kit.text(m.name, 17.0, ink, true), LineHeight::RelativeToFont(1.15)));
                let ink = if !won.is_empty() {
                    ACCENT
                } else if open {
                    MUTED
                } else {
                    FAINT
                };
                t.spawn((kit.text(&state, 13.0, ink, false), LineHeight::RelativeToFont(1.15)));
            });
        });
    }
    // The picked mission: its map, briefing, objectives, and who fights.
    card(c, kit, rect(460.0, 100.0, 1216.0, 628.0));
    strong(c, kit, picked.name, rect(484.0, 112.0, 940.0, 152.0), 26.0, TEXT);
    let told: Vec<_> =
        [(picked.briefing, 16.0, MUTED, false), ("", 8.0, MUTED, false), ("Objectives", 16.0, TEXT, true)]
            .into_iter()
            .chain(picked.objectives.iter().map(|o| (o.text, 16.0, MUTED, false)))
            .collect();
    prose(c, kit, rect(484.0, 158.0, 940.0, 622.0), &told);
    picture(c, kit, preview, rect(964.0, 120.0, 1196.0, 352.0));
    label(c, kit, &map_title(picked.map), rect(964.0, 356.0, 1196.0, 382.0), 14.0, MUTED, true);
    // Short: the column is narrow on a phone.
    let side = |s: &g2_sim::mission::Side| match s.general {
        Some(_) => side_name(s.faction, s.general),
        None => faction_tag(s.faction).to_owned(),
    };
    let enemy = picked.sides[1..].iter().map(|s| ui.difficulty.credits(s.credits)).sum::<i64>();
    stats(
        c,
        kit,
        (968.0, 1054.0, 1200.0),
        392.0,
        &[
            ("You", side(&picked.sides[0])),
            ("Money", format!("${}", thousands(picked.sides[0].credits))),
            ("Enemy", side(&picked.sides[1])),
            ("Money", format!("${}", thousands(enemy))),
        ],
    );
    heading(c, kit, "Difficulty", rect(968.0, 516.0, 1196.0, 542.0));
    let levels = Difficulty::ALL.map(|d| (d.name().to_owned(), Act::SetDifficulty(d), d == ui.difficulty)).into();
    combo(c, kit, ui, ui.difficulty.name(), Combo::Difficulty, levels, (964.0, 544.0, 1196.0, 584.0));
    if profile.unlocked(rules, ui.mission.0 as usize) {
        button(c, kit, "Start mission", Act::StartMission, Look::Primary, action(0), 18.0);
    } else {
        footnote(c, kit, "Win the mission before this one first.", MUTED);
    }
}

/// The challenge: the eleven others down the left in the order the picked general meets them, and
/// beside them the one picked: who, where, with what.
fn challenge(c: &mut ChildSpawnerCommands, kit: &Kit, ui: &Ui, profile: &Profile, preview: Option<Handle<Image>>) {
    use crate::challenge::{Battle, RUNGS};
    let rules = g2_rules::rules();
    let picked = ui.battle();
    header(c, kit, "Challenge", Act::BackToMain);
    let at = |rung| Battle { rung, ..picked };
    let won = (0..RUNGS).filter(|&k| !profile.beaten(rules, at(k)).is_empty()).count();
    c.spawn(Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::FlexEnd,
        ..rect(900.0, 34.0, 1216.0, 78.0)
    })
    .with_child(kit.text(&format!("{won} of {RUNGS} won"), 16.0, MUTED, false));
    card(c, kit, rect(64.0, 100.0, 444.0, 628.0));
    let pitch = 512.0 / RUNGS as f32;
    for k in 0..RUNGS {
        let y = 108.0 + pitch * k as f32;
        let (foe, open) = (at(k).opponent(rules), profile.open(rules, at(k)));
        let general = rules.general(foe);
        let won: Vec<&str> = profile.beaten(rules, at(k)).into_iter().map(|d| d.name()).collect();
        let (state, ink) = match (won.is_empty(), open) {
            (false, _) => (format!("Won on {}", won.join(", ").to_lowercase()), ACCENT),
            (true, true) => (faction_name(general.faction).to_owned(), MUTED),
            (true, false) => ("Locked".to_owned(), FAINT),
        };
        let node = Node {
            padding: UiRect::horizontal(kit.u(12.0)),
            column_gap: kit.u(14.0),
            ..rect(74.0, y, 434.0, y + pitch - 4.0)
        };
        c.spawn(clickable(kit, Act::PickBattle(k), Look::Row { on: k == ui.rung }, node)).with_children(|r| {
            let tint = if open { crate::hud::trim(general.faction) } else { FAINT };
            kit.sign(r, Icon::of_general(foe), 34.0, tint);
            r.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
                let name = kit.text(general.name, 17.0, if open { TEXT } else { FAINT }, true);
                t.spawn((name, LineHeight::RelativeToFont(1.15)));
                t.spawn((kit.text(&state, 13.0, ink, false), LineHeight::RelativeToFont(1.15)));
            });
        });
    }
    card(c, kit, rect(460.0, 100.0, 1216.0, 628.0));
    let foe = picked.opponent(rules);
    let general = rules.general(foe);
    portrait(c, kit, general.faction, Some(foe), rect(484.0, 120.0, 604.0, 240.0));
    strong(c, kit, general.name, rect(624.0, 118.0, 940.0, 154.0), 26.0, TEXT);
    label(c, kit, faction_name(general.faction), rect(624.0, 154.0, 940.0, 178.0), 14.0, MUTED, false);
    prose(c, kit, rect(624.0, 180.0, 940.0, 246.0), &[(&format!("“{}”", picked.word(rules)), 16.0, ACCENT, false)]);
    let mut told = vec![(general.text.to_owned(), 16.0, TEXT, false), (String::new(), 8.0, MUTED, false)];
    told.extend(
        crate::dossier::lines(rules, foe)
            .into_iter()
            .map(|(kind, what)| (format!("{kind}: {what}"), 14.0, MUTED, false)),
    );
    let told: Vec<_> = told.iter().map(|(s, size, ink, bold)| (s.as_str(), *size, *ink, *bold)).collect();
    prose(c, kit, rect(484.0, 256.0, 940.0, 622.0), &told);
    picture(c, kit, preview, rect(964.0, 120.0, 1196.0, 352.0));
    label(c, kit, &map_title(picked.map(rules)), rect(964.0, 356.0, 1196.0, 382.0), 14.0, MUTED, true);
    let [mine, theirs] = picked.credits().map(|m| format!("${}", thousands(m)));
    stats(c, kit, (968.0, 1100.0, 1200.0), 384.0, &[("Your money", mine), ("Theirs", theirs)]);
    heading(c, kit, "Your general", rect(968.0, 442.0, 1196.0, 468.0));
    let me = |i: usize| GeneralId(i as u16);
    let all = rules.generals.iter().enumerate();
    let all = all.map(|(i, g)| (g.name.to_owned(), Act::PickChallenger(me(i)), me(i) == ui.challenger)).collect();
    let mine = rules.general(ui.challenger).name;
    combo(c, kit, ui, mine, Combo::Challenger, all, (964.0, 470.0, 1196.0, 510.0));
    heading(c, kit, "Difficulty", rect(968.0, 516.0, 1196.0, 542.0));
    let levels = Difficulty::ALL.map(|d| (d.name().to_owned(), Act::SetDifficulty(d), d == ui.difficulty)).into();
    combo(c, kit, ui, ui.difficulty.name(), Combo::Difficulty, levels, (964.0, 544.0, 1196.0, 584.0));
    if profile.open(rules, picked) {
        button(c, kit, "Start battle", Act::StartBattle, Look::Primary, action(0), 18.0);
    } else {
        footnote(c, kit, "Beat the one before first.", MUTED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The canvas fits every window whole, fills it one way, and only a phone gets bigger type.
    #[test]
    fn the_canvas_fits_every_window() {
        for (w, h) in
            [(1280.0, 720.0), (1920.0, 1080.0), (1024.0, 768.0), (2560.0, 1080.0), (844.0, 390.0), (568.0, 320.0)]
        {
            let fit = Fit::new(Vec2::new(w, h));
            let (across, down) = (h * fit.height * 16.0 / 9.0, h * fit.height);
            assert!(across <= w * 1.001 && down <= h * 1.001, "{w}x{h}: a canvas of {across}x{down}");
            assert!(across >= w * 0.998 || down >= h * 0.998, "{w}x{h}: a canvas of {across}x{down} leaves room");
            assert_eq!(fit.small, h < crate::hud::COMPACT, "{w}x{h}");
        }
        assert_eq!(Fit::new(Vec2::ZERO), Fit::default(), "a window not there yet");
    }
}
