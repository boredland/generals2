//! Menus: main menu, controls, skirmish page, missions and their briefings, the network lobby's
//! pages (their sessions are in `lobby.rs`), in-match pause and the score screen. What they do is
//! here; what they look like is in `pages.rs` (docs/STYLE.md, "Menus").
//!
//! The menu is UI drawn over the battlefield: the `Sim` resource always exists and is frozen
//! (`speed = 0`) while a menu covers it, so opening or closing a menu needs no scene teardown.
//! Starting a match swaps the world instead: `MatchEntity` spawns are despawned, a fresh `Sim`
//! replaces the old, and the `MatchEpoch` bump makes every scene system respawn in the same
//! frame (they run after `MenuSet`, so nothing renders between teardown and rebuild).
//!
//! UI state is one `Ui` resource. Clicks and keys become `Act`s; the exclusive `apply` system
//! carries them out; `rebuild` redraws whichever screen `Ui` now names. Buttons are plain UI
//! nodes with `RelativeCursorPosition` (kept current by `bevy_ui`'s focus system), so no
//! picking backend is involved. The official-map catalogue parses off-thread, so the setup
//! screen shows a placeholder until it lands.

mod pages;

use std::sync::mpsc;

use bevy::input::keyboard::Key;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use g2_sim::mission::Difficulty;
use g2_sim::{AiLevel, CommandKind, Faction, GeneralId, PlayerId, PlayerSetup};

use crate::hud::clock;
use crate::keys::Action;
use crate::profile::Profile;
use crate::saves;
use crate::settings::Settings;
use crate::sim::Sim;

/// Spawns that belong to the running match (scene, models, HUD, camera). `swap_world`
/// despawns them and `scene_start` respawns them from the new `Sim`; `despawn` takes their
/// children with them.
#[derive(Component)]
pub struct MatchEntity;

/// Spawns that belong to the menu overlay. Despawned and rebuilt whenever `Ui` changes.
#[derive(Component)]
pub struct MenuUi;

/// Bumped on every world swap; `scene_start` runs the scene systems once per bump.
#[derive(Resource, Default)]
pub struct MatchEpoch(pub u64);

/// Queued menu actions, drained by `apply`.
#[derive(Resource, Default)]
pub struct Pending(pub Vec<Act>);

/// Menu systems run as one ordered group; scene systems respawn after it, in the same frame.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct MenuSet;

/// Every menu click and key press, as one value `apply` can carry out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    ShowControls,
    /// The main menu's Skirmish: the skirmish page, with Onslaught AIs back to Normal.
    OpenSetup,
    BackToMain,
    QuitGame,
    Start,
    ChangeSetup,
    MapPage(i32),
    MapPick(usize),
    /// A skirmish row's Player cell: the seat's AI level, or `None` to close the last seat
    /// (two players always stay); on an Open row, adds an AI player at that level.
    SetPlayer(usize, Option<AiLevel>),
    /// A skirmish row's Faction cell: a faction, or one of its generals.
    SetSide(usize, Faction, Option<GeneralId>),
    /// A skirmish row's Team cell: 0 for no team, else teams 1 to 4.
    SetTeam(usize, u8),
    /// Opens the map selection over the skirmish page, or closes it keeping the pick (Use this map).
    ToggleMapList,
    /// Closes the map selection and restores the map from before it opened (the way back).
    CancelMapList,
    /// The main menu's Onslaught: the skirmish page with every AI playing Onslaught.
    OpenOnslaught,
    SetCredits(i64),
    SetFog(bool),
    SetOutages(bool),
    SetSeed(u64),
    /// Opens a combo cell's list of choices, or closes the open one (`None`). Any other act
    /// closes it too.
    Combo(Option<Combo>),
    Pause,
    Resume,
    Surrender,
    QuitToMenu,
    /// The Generals screen, on the general it shows.
    OpenGenerals,
    ShowGeneral(GeneralId),
    /// The options page, from the main menu or the in-game menu (it returns to either).
    OpenOptions,
    /// An options cell's choice (its place in `option_choices`); changes apply at once and
    /// Save keeps them.
    SetOption(Opt, u8),
    /// Reset all: every option back to its default (not kept until Save).
    DefaultOptions,
    /// Save: keep the options and go back.
    AcceptOptions,
    /// Back: drop the changes made on the page and go back.
    CancelOptions,
    /// The page of keys, from the options or the controls; its way back is the options.
    OpenKeys,
    /// The page waits for the key of an action, or no longer does.
    Listen(Option<Action>),
    /// The key pressed for it, and the character it types.
    Bind(Action, KeyCode, Option<char>),
    DefaultKeys,
    /// The main menu's Missions: the campaign page.
    OpenMissions,
    /// A mission in the campaign list: its briefing shows beside it.
    PickMission(u16),
    /// The campaign page's Difficulty cell.
    SetDifficulty(Difficulty),
    /// Start mission: plays the picked mission at the difficulty picked.
    StartMission,
    /// The main menu's Challenge: the ladder page, on the first battle not yet won.
    OpenChallenge,
    /// Whose ladder it shows.
    PickChallenger(GeneralId),
    /// A battle on it.
    PickBattle(usize),
    /// Start battle: plays the picked one at the difficulty picked.
    StartBattle,
    /// The main menu's Online: the lobby, listing the open games.
    OpenLobby,
    /// Back into the online match this browser was in when its page went away.
    Rejoin,
    /// The lobby's way back: stop looking for games, back to the main menu.
    LeaveLobby,
    /// Starts typing into a lobby text field, or stops (`None`).
    Type(Option<crate::lobby::Entry>),
    /// Selects a game of the lobby's list; its info shows beside it.
    PickGame(usize),
    /// Host game: opens a game for others to join.
    HostGame,
    /// Join game: joins the game picked in the list.
    JoinGame,
    /// Join the game whose code is typed in.
    JoinByCode,
    /// Send the hosted game's link to someone.
    InviteFriend,
    /// The game options' way back: leave the game (closing it, for the host), back to the lobby.
    LeaveGame,
    /// Host: versus (`false`) or co-op Onslaught (`true`).
    NetMode(bool),
    NetOutages(bool),
    /// Host: the map picked from the map list (its place in `MapList`); the list closes.
    NetMap(usize),
    /// The local player's side: a faction, or one of its generals.
    NetSide(Faction, Option<GeneralId>),
    /// Host: what a seat is for (its row); past the last row it is a new seat.
    NetSeat(usize, crate::lobby::Fill),
    /// Host: a computer player's side.
    NetRowSide(usize, Faction, Option<GeneralId>),
    /// Host: a row's team.
    NetTeam(usize, u8),
    /// Joiner: accept the game as it stands, or take the accept back.
    NetAccept,
    /// Host: start the accepted game.
    NetStart,
    /// The main menu's Training: a first match with step-by-step instructions (`training.rs`).
    StartTraining,
    /// The in-game menu's Save game.
    SaveGame,
    /// The main menu's Load game and Replays: the files page on that list.
    OpenFiles(saves::Kind),
    /// A file of the list.
    PickFile(usize),
    /// The files page further along its list, or back.
    FilePage(i32),
    /// Load or watch: opens the picked file.
    OpenPicked,
    /// Delete: asks first, and deletes the picked file on the second click.
    DeletePicked,
}

/// A combo cell whose list of choices is open (`Ui::combo`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Combo {
    Player(usize),
    Side(usize),
    Team(usize),
    Credits,
    Fog,
    Outages,
    Seed,
    Option(Opt),
    Difficulty,
    Challenger,
    /// The lobby's and the game options' own side.
    NetSide,
    NetMode,
    NetOutages,
    /// The host's cells, a row each.
    NetSeat(usize),
    NetRowSide(usize),
    NetTeam(usize),
}

/// One setting on the options page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Opt {
    Camera,
    Scheme,
    Pan,
    AlternatePan,
    EdgePan,
    LockMouse,
    PanSpeed,
    ZoomSpeed,
    ZoomModifier,
    Fullscreen,
    HudSize,
    Shake,
    Sound,
    Music,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Screen {
    #[default]
    Main,
    Controls,
    Setup,
    Match,
    End,
    Generals,
    Options,
    /// The keys, a part of the options (`keys.rs`).
    Keys,
    /// The campaign: missions down the left, the picked one's briefing and objectives.
    Missions,
    /// The challenge: the ladder down the left, the picked battle beside it.
    Challenge,
    /// Generals' LAN lobby: the games on the local network, hosting and joining.
    Lobby,
    /// Generals' LAN game options: the hosted or joined game's seats, map and mode.
    NetGame,
    /// Saved games or replays (`Ui::files`).
    Files,
    /// A saved game on its way back (`saves::Loading`).
    Loading,
}

/// One skirmish player: slot 0 is the human at the keyboard, the rest are AI.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Slot {
    pub faction: Faction,
    pub general: Option<GeneralId>,
    pub ai: Option<AiLevel>,
    /// `PlayerSetup::team`: 0 alone, else allied with every slot of the same team.
    pub team: u8,
}

/// Everything the setup screen edits, and everything a match needs to start.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SkirmishConfig {
    pub map: String,
    pub slots: Vec<Slot>,
    pub credits: i64,
    pub fog: bool,
    /// `MatchSetup::outages`.
    pub outages: bool,
    pub seed: u64,
}

impl Default for SkirmishConfig {
    fn default() -> Self {
        SkirmishConfig {
            map: "Crater Ridge".to_owned(),
            slots: vec![
                Slot { faction: Faction::Eu, general: None, ai: None, team: 0 },
                Slot { faction: Faction::Gla, general: None, ai: Some(AiLevel::Normal), team: 0 },
            ],
            credits: g2_sim::defs::START_CREDITS,
            fog: true,
            outages: true,
            seed: 1,
        }
    }
}

impl SkirmishConfig {
    /// Builds the match this config describes. Slot 0 is the human player (`Sim::local`),. Refused
    /// when every player is on one team: there would be no one to fight.
    pub fn build(&self) -> Result<Sim, String> {
        if self.slots[0].team != 0 && self.slots.iter().all(|s| s.team == self.slots[0].team) {
            return Err("Every player is on one team: there is no one to fight.".to_owned());
        }
        let source = if self.map.contains(':') {
            Some(g2_maps::load_file_named(&g2_maps::vendored_root(), &self.map)?)
        } else {
            None
        };
        let map = match &source {
            Some(file) => file.to_map_def(&self.map),
            None => g2_maps::resolve(&self.map)?,
        };
        if map.spawns.len() < self.slots.len() {
            return Err(format!("{} has {} starts for {} players", self.map, map.spawns.len(), self.slots.len()));
        }
        let players: Vec<PlayerSetup> = self
            .slots
            .iter()
            .map(|s| PlayerSetup {
                faction: s.faction,
                starting_credits: self.credits,
                ai: s.ai,
                general: s.general,
                team: s.team,
            })
            .collect();
        let setup = g2_sim::MatchSetup { map, seed: self.seed, players, outages: self.outages };
        let mut sim = Sim::start(setup, source, None);
        sim.fog = self.fog;
        Ok(sim)
    }

    /// The skirmish page's settings for a match like `sim` (a saved one brought back).
    fn of(sim: &Sim) -> SkirmishConfig {
        SkirmishConfig {
            map: sim.setup.map.name.to_owned(),
            slots: (sim.setup.players.iter())
                .map(|p| Slot { faction: p.faction, general: p.general, ai: p.ai, team: p.team })
                .collect(),
            credits: sim.setup.players[0].starting_credits,
            fog: sim.fog,
            outages: sim.setup.outages,
            seed: sim.setup.seed,
        }
    }

    fn clamp_slots(&mut self, starts: usize) {
        while self.slots.len() > starts.max(2) {
            self.slots.pop();
        }
        while self.slots.len() < 2.min(starts) {
            self.add_slot();
        }
    }

    fn add_slot(&mut self) {
        let faction = Faction::ALL[self.slots.len() % Faction::ALL.len()];
        self.slots.push(Slot { faction, general: None, ai: Some(AiLevel::Normal), team: 0 });
    }
}

#[derive(Resource)]
pub struct Ui {
    pub screen: Screen,
    pub paused: bool,
    pub config: SkirmishConfig,
    pub map_page: usize,
    /// The map selection is open over the skirmish page; it holds the map (and its slots)
    /// from before, which going back restores.
    pub map_select: Option<(String, Vec<Slot>)>,
    /// The general the Generals screen shows.
    pub shown_general: GeneralId,
    /// Why Start match was last refused on the skirmish page, shown until the next action.
    pub start_refused: Option<String>,
    /// The settings as they were when the options page opened, for going back.
    pub options_before: Option<Settings>,
    /// The mission the campaign page shows, and the one PLAY AGAIN replays after a mission.
    pub mission: g2_sim::MissionId,
    /// The difficulty the campaign page plays its missions at.
    pub difficulty: g2_sim::mission::Difficulty,
    /// Whose ladder the challenge page shows, and which battle on it.
    pub challenger: GeneralId,
    pub rung: usize,
    /// The match running is that mission (else a skirmish): the end screen offers the
    /// campaign, and a win is saved to the profile.
    pub in_mission: bool,
    /// What the lobby pages edit.
    pub lobby: crate::lobby::Form,
    /// The combo cell whose list of choices is open, if any.
    pub combo: Option<Combo>,
    /// The match running is the training match: PLAY AGAIN starts it over.
    pub in_training: bool,
    /// What the files page shows.
    pub files: Files,
    /// The speed the match ran at when the in-game menu opened, for when it closes.
    pub speed: u32,
    /// Percent of a saved game played through so far, on the loading page.
    pub loading: u32,
    /// The last word on a save made from the in-game menu, until it closes.
    pub notice: Option<String>,
    /// The keys page: the action it wants a key for, and what became of the last one.
    pub listening: Option<Action>,
    pub key_note: String,
}

/// The files page: a list, its page, the file picked, whether DELETE was clicked once, and why
/// the last file couldn't be opened.
#[derive(Default)]
pub struct Files {
    pub kind: saves::Kind,
    pub list: Vec<saves::Entry>,
    pub page: usize,
    pub picked: Option<usize>,
    pub deleting: bool,
    pub refused: Option<String>,
}

impl Default for Ui {
    fn default() -> Self {
        Ui {
            screen: Screen::Main,
            paused: false,
            config: SkirmishConfig::default(),
            map_page: 0,
            map_select: None,
            shown_general: GeneralId(0),
            start_refused: None,
            options_before: None,
            mission: g2_sim::MissionId(0),
            difficulty: g2_sim::mission::Difficulty::Normal,
            challenger: GeneralId(0),
            rung: 0,
            in_mission: false,
            lobby: crate::lobby::Form::default(),
            combo: None,
            in_training: false,
            files: Files::default(),
            speed: 1,
            loading: 0,
            notice: None,
            listening: None,
            key_note: String::new(),
        }
    }
}

impl Ui {
    /// The battle the challenge page shows.
    pub fn battle(&self) -> crate::challenge::Battle {
        crate::challenge::Battle { me: self.challenger, rung: self.rung, difficulty: self.difficulty }
    }
}

/// A clickable node: left-click queues its `Act`. `bevy_ui`'s focus system keeps the sibling
/// `RelativeCursorPosition` current.
#[derive(Component)]
pub struct Btn(pub Act);

/// The map list the setup screen pages through. Parsing every official map takes a moment, so
/// `MenuPlugin` starts it on a thread and `poll_maps` picks the result up.
#[derive(Resource)]
struct MapList(Vec<g2_maps::SkirmishMap>);

#[derive(Resource)]
struct MapListChannel(std::sync::Mutex<mpsc::Receiver<Vec<g2_maps::SkirmishMap>>>);

/// Whether gameplay input (orders, camera) is accepted: no menu covers the match. Tests that
/// run without a menu count as playing. The lobby's text fields are on pages that cover it, so
/// letters typed there never reach the game.
pub fn playing(ui: Option<Res<Ui>>) -> bool {
    ui.is_none_or(|u| u.screen == Screen::Match && !u.paused)
}

/// Whether a lobby text field or the keys page takes the keys, so the global keys (M mutes)
/// leave them to it.
pub fn typing(ui: Option<Res<Ui>>) -> bool {
    ui.is_some_and(|u| u.lobby.typing.is_some() || u.listening.is_some())
}

/// True once per `MatchEpoch` bump, so scene systems run again after a world swap (and once at
/// startup, to build the battlefield behind the menu).
pub fn scene_start(epoch: Option<Res<MatchEpoch>>, mut seen: Local<Option<u64>>) -> bool {
    let now = epoch.map_or(0, |e| e.0);
    if *seen != Some(now) {
        *seen = Some(now);
        true
    } else {
        false
    }
}

/// `blocking`: load the map list before the first frame (headless screenshots) instead of on a
/// thread (the window, which must not stall on parsing every official map).
pub struct MenuPlugin {
    pub blocking: bool,
}

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        let (tx, rx) = mpsc::channel();
        if self.blocking {
            let _ = tx.send(g2_maps::skirmish_maps(&g2_maps::vendored_root()));
        } else {
            crate::platform::background(move || {
                let _ = tx.send(g2_maps::skirmish_maps(&g2_maps::vendored_root()));
            });
        }
        if !app.world().contains_resource::<Profile>() {
            app.insert_resource(Profile::load(Profile::default_path(), g2_rules::rules()));
        }
        if !app.world().contains_resource::<Settings>() {
            app.insert_resource(Settings::load(Settings::default_path()));
        }
        app.init_resource::<Ui>()
            .init_resource::<Pending>()
            .init_resource::<MatchEpoch>()
            .init_resource::<crate::lobby::Net>()
            .init_resource::<saves::Library>()
            .init_resource::<crate::training::Training>()
            .add_message::<bevy::input::keyboard::KeyboardInput>()
            .insert_resource(MapListChannel(std::sync::Mutex::new(rx)))
            .add_systems(Startup, crate::theme::load_fonts)
            .add_systems(
                Update,
                (
                    poll_maps,
                    crate::lobby::type_text,
                    interact,
                    apply,
                    crate::lobby::poll,
                    poll_loading,
                    saves::autosave,
                    watch_winner,
                    save_win,
                    pages::rebuild,
                    pages::hover,
                    pages::pictures,
                    hide_hud,
                )
                    .chain()
                    .in_set(MenuSet)
                    .run_if(resource_exists::<Sim>),
            );
    }
}

fn poll_maps(mut commands: Commands, rx: Option<Res<MapListChannel>>, done: Option<Res<MapList>>) {
    if done.is_some() {
        return;
    }
    if let Ok(maps) = rx.expect("map channel").0.lock().unwrap().try_recv() {
        commands.insert_resource(MapList(maps));
    }
}

/// Clicks on buttons and the menu keys (Esc, Enter) become `Act`s. Runs under menus too, which
/// is how the pause and end screens are driven.
#[allow(clippy::too_many_arguments)]
fn interact(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    typed: Option<Res<ButtonInput<Key>>>,
    ui: Res<Ui>,
    mut placing: Option<ResMut<crate::input::Placement>>,
    mut aim: Option<ResMut<crate::input::PowerAim>>,
    buttons: Query<(&Btn, &RelativeCursorPosition, Has<pages::ListRow>)>,
    mut pending: ResMut<Pending>,
) {
    if mouse.just_pressed(MouseButton::Left) {
        // An open list lies over other cells: a click on one of its rows picks it alone, and a
        // click anywhere else only closes it.
        let listing = ui.combo.is_some();
        let hit = buttons.iter().filter(|(_, cur, row)| cur.cursor_over() && (*row || !listing)).map(|(b, ..)| b.0);
        let hit: Vec<Act> = hit.collect();
        if listing && hit.is_empty() {
            pending.0.push(Act::Combo(None));
        }
        pending.0.extend(hit);
    }
    // The keys page takes the next key, whatever it is; Esc leaves the action the one it has.
    if let Some(action) = ui.listening {
        if let Some(&code) = keys.get_just_pressed().find(|&&k| !crate::keys::modifier(k)) {
            let types = typed.iter().flat_map(|t| t.get_just_pressed()).find_map(|k| match k {
                Key::Character(c) => c.chars().next(),
                _ => None,
            });
            pending.0.push(match code {
                KeyCode::Escape => Act::Listen(None),
                _ => Act::Bind(action, code, types),
            });
        }
        return;
    }
    // Esc while typing only ends the typing (`lobby::type_text`).
    if keys.just_pressed(KeyCode::Escape) && ui.combo.is_some() {
        pending.0.push(Act::Combo(None));
        return;
    }
    if keys.just_pressed(KeyCode::Escape) && ui.lobby.typing.is_none() {
        // Esc closes whatever is open: a placement or an armed power first, then a menu.
        let placed = placing.as_mut().is_some_and(|p| p.0.take().is_some());
        let aimed = aim.as_mut().is_some_and(|a| a.0.take().is_some());
        if !placed && !aimed {
            pending.0.push(match (ui.screen, ui.paused) {
                (Screen::Setup | Screen::NetGame, _) if ui.map_select.is_some() => Act::CancelMapList,
                (Screen::Options, _) => Act::CancelOptions,
                (Screen::Keys, _) => Act::OpenOptions,
                (
                    Screen::Setup
                    | Screen::Controls
                    | Screen::Generals
                    | Screen::Missions
                    | Screen::Challenge
                    | Screen::Files
                    | Screen::Loading,
                    _,
                ) => Act::BackToMain,
                (Screen::Lobby, _) => Act::LeaveLobby,
                (Screen::NetGame, _) => Act::LeaveGame,
                (Screen::Match, false) => Act::Pause,
                (Screen::Match, true) => Act::Resume,
                (Screen::End, _) => Act::QuitToMenu,
                (Screen::Main, _) if crate::platform::WEB => return,
                (Screen::Main, _) => Act::QuitGame,
            });
        }
    }
    if keys.just_pressed(KeyCode::Enter) && ui.screen == Screen::Setup {
        pending.0.push(Act::Start);
    }
    if keys.just_pressed(KeyCode::Enter) && ui.screen == Screen::Missions {
        pending.0.push(Act::StartMission);
    }
    if keys.just_pressed(KeyCode::Enter) && ui.screen == Screen::Challenge {
        pending.0.push(Act::StartBattle);
    }
    if keys.just_pressed(KeyCode::Enter) && ui.screen == Screen::Files && ui.files.picked.is_some() {
        pending.0.push(Act::OpenPicked);
    }
}

/// Top-level match spawns that are UI nodes: the HUD panels, not the 3D scene.
type HudRoots = (With<MatchEntity>, With<Node>);

/// The match HUD is hidden behind the full-screen menus (everything but the in-game menu and
/// the options opened from it, which keep it, dimmed, as context).
fn hide_hud(ui: Res<Ui>, mut roots: Query<&mut Visibility, HudRoots>) {
    let hidden = match ui.screen {
        Screen::Match => false,
        Screen::Options | Screen::Keys => !ui.paused,
        Screen::Main
        | Screen::Controls
        | Screen::Setup
        | Screen::Generals
        | Screen::End
        | Screen::Missions
        | Screen::Challenge
        | Screen::Lobby
        | Screen::NetGame
        | Screen::Files
        | Screen::Loading => true,
    };
    for mut v in &mut roots {
        v.set_if_neq(if hidden { Visibility::Hidden } else { Visibility::Inherited });
    }
}

/// Carries out queued acts. Exclusive: starting a match needs the world itself (swap `Sim`,
/// despawn the old scene).
fn apply(world: &mut World) {
    let acts = core::mem::take(&mut world.resource_mut::<Pending>().0);
    for act in acts {
        apply_one(world, act);
    }
}

fn apply_one(world: &mut World, act: Act) {
    if world.resource::<Ui>().start_refused.is_some() {
        world.resource_mut::<Ui>().start_refused = None;
    }
    // Picking from a list, or doing anything else, closes the list that was open.
    if world.resource::<Ui>().combo.is_some() && !matches!(act, Act::Combo(_)) {
        world.resource_mut::<Ui>().combo = None;
    }
    match act {
        Act::QuitGame => {
            world.write_message(AppExit::Success);
        }
        // Starting always rolls a fresh world, so "start" after quitting a match is a new game
        // and never a silent resume of the frozen one.
        Act::StartMission => {
            let (id, difficulty) = (world.resource::<Ui>().mission, world.resource::<Ui>().difficulty);
            let unlocked = world.resource::<Profile>().unlocked(g2_rules::rules(), id.0 as usize);
            if !unlocked {
                return;
            }
            match Sim::mission(id, difficulty, None, 1) {
                Ok(sim) => enter(world, sim, |ui| ui.in_mission = true),
                Err(e) => error!("cannot start mission: {e}"),
            }
        }
        Act::StartBattle => {
            let battle = world.resource::<Ui>().battle();
            if !world.resource::<Profile>().open(g2_rules::rules(), battle) {
                return;
            }
            match battle.build(1) {
                Ok(sim) => enter(world, sim, |_| {}),
                Err(e) => error!("cannot start the battle: {e}"),
            }
        }
        Act::Start => {
            let mut config = world.resource::<Ui>().config.clone();
            if let Some(starts) = map_starts(world, &config.map) {
                config.clamp_slots(starts);
            }
            match config.build() {
                Ok(sim) => enter(world, sim, |ui| ui.config = config),
                Err(e) => world.resource_mut::<Ui>().start_refused = Some(e),
            }
        }
        Act::StartTraining => match crate::training::config().build() {
            Ok(sim) => {
                enter(world, sim, |ui| ui.in_training = true);
                world.insert_resource(crate::training::Training::begin());
            }
            Err(e) => error!("cannot start the training match: {e}"),
        },
        Act::OpenPicked => {
            let files = &world.resource::<Ui>().files;
            let Some(entry) = files.picked.and_then(|i| files.list.get(i)) else { return };
            let path = entry.path.clone();
            match files.kind {
                saves::Kind::Save => {
                    world.insert_resource(saves::Loading::start(path));
                    let mut ui = world.resource_mut::<Ui>();
                    ui.loading = 0;
                    ui.screen = Screen::Loading;
                }
                saves::Kind::Replay => match saves::watch(&path) {
                    Ok(sim) => enter(world, sim, |_| {}),
                    Err(e) => world.resource_mut::<Ui>().files.refused = Some(e),
                },
            }
        }
        Act::DeletePicked => {
            let mut ui = world.resource_mut::<Ui>();
            let files = &mut ui.files;
            let Some(entry) = files.picked.and_then(|i| files.list.get(i)) else { return };
            if !files.deleting {
                files.deleting = true;
                return;
            }
            let gone = crate::platform::remove(&entry.path).map_err(|e| format!("It can't be deleted: {e}"));
            let kind = files.kind;
            open_files(world, kind);
            world.resource_mut::<Ui>().files.refused = gone.err();
        }
        Act::OpenFiles(kind) => open_files(world, kind),
        Act::SaveGame => {
            let sim = world.resource::<Sim>();
            let said = if saves::savable(sim) {
                world.resource::<saves::Library>().save(sim, false).map_or_else(|e| e, |()| "Game saved.".to_owned())
            } else {
                "This match can't be saved.".to_owned()
            };
            world.resource_mut::<Ui>().notice = Some(said);
        }
        // Everything below only edits `Ui` and the live `Sim`. The two borrow the world
        // mutably, so arms touch them one at a time.
        _ => match act {
            Act::ShowControls => world.resource_mut::<Ui>().screen = Screen::Controls,
            Act::OpenSetup => {
                let mut ui = world.resource_mut::<Ui>();
                ui.screen = Screen::Setup;
                for s in ui.config.slots.iter_mut().filter(|s| s.ai == Some(AiLevel::Onslaught)) {
                    s.ai = Some(AiLevel::Normal);
                }
            }
            Act::OpenOnslaught => {
                let mut ui = world.resource_mut::<Ui>();
                ui.screen = Screen::Setup;
                for s in ui.config.slots.iter_mut().skip(1) {
                    s.ai = Some(AiLevel::Onslaught);
                }
            }
            Act::PickFile(i) => {
                let mut ui = world.resource_mut::<Ui>();
                (ui.files.picked, ui.files.deleting, ui.files.refused) = (Some(i), false, None);
            }
            Act::FilePage(d) => {
                let files = &mut world.resource_mut::<Ui>().files;
                let pages = files.list.len().div_ceil(FILES_PER_PAGE).max(1);
                files.page = files.page.saturating_add_signed(d as isize).min(pages - 1);
                (files.picked, files.deleting) = (None, false);
            }
            Act::BackToMain => {
                // A saved game still loading is dropped; its thread ends on its own.
                world.remove_resource::<saves::Loading>();
                // So is the way back into an online match, which stays open.
                if matches!(*world.resource::<crate::lobby::Net>(), crate::lobby::Net::Returning(_)) {
                    world.insert_resource(crate::lobby::Net::Idle);
                }
                let mut ui = world.resource_mut::<Ui>();
                ui.screen = Screen::Main;
                ui.map_select = None;
            }
            Act::ChangeSetup => {
                world.resource_mut::<Ui>().screen = Screen::Setup;
                world.resource_mut::<Sim>().speed = 0;
            }
            Act::QuitToMenu => {
                saves::leave(world.resource::<Sim>(), world.resource::<saves::Library>());
                let mut ui = world.resource_mut::<Ui>();
                ui.screen = Screen::Main;
                ui.paused = false;
                ui.notice = None;
                let mut sim = world.resource_mut::<Sim>();
                sim.speed = 0;
                // The others of an online match play on (`Online::drop`).
                sim.online = None;
            }
            // Online the menu opens over a running match: the clock is shared, so stopping it
            // here would only stall the others.
            Act::Pause => {
                let speed = world.resource::<Sim>().speed;
                let mut ui = world.resource_mut::<Ui>();
                (ui.paused, ui.notice, ui.speed) = (true, None, speed.max(1));
                let mut sim = world.resource_mut::<Sim>();
                if sim.online.is_none() {
                    sim.speed = 0;
                }
            }
            Act::Resume => {
                let mut ui = world.resource_mut::<Ui>();
                ui.paused = false;
                let speed = ui.speed;
                world.resource_mut::<Sim>().speed = speed;
            }
            Act::Surrender => {
                world.resource_mut::<Ui>().paused = false;
                world.resource_mut::<Sim>().speed = 1;
                let mut sim = world.resource_mut::<Sim>();
                sim.order(CommandKind::Surrender);
                // The button already clicked as a menu choice; the order is the same action.
                sim.unheard_orders = sim.unheard_orders.saturating_sub(1);
            }
            Act::MapPage(d) => {
                let pages = map_list(world).map_or(1, |m| m.len().div_ceil(MAPS_PER_PAGE).max(1));
                let mut ui = world.resource_mut::<Ui>();
                ui.map_page = ui.map_page.saturating_add_signed(d as isize).min(pages - 1);
            }
            // Picking keeps the list open, as Generals' map selection: the preview follows the
            // pick, and Use this map closes it.
            Act::MapPick(i) => {
                if let Some(m) = map_list(world).and_then(|m| m.get(i).cloned()) {
                    let mut ui = world.resource_mut::<Ui>();
                    ui.config.map = m.name;
                    ui.config.clamp_slots(m.starts);
                    ui.map_page = i / MAPS_PER_PAGE;
                }
            }
            Act::SetPlayer(i, level) => {
                let starts = map_starts(world, &world.resource::<Ui>().config.map).unwrap_or(MAX_PLAYERS);
                let mut ui = world.resource_mut::<Ui>();
                let n = ui.config.slots.len();
                match level {
                    Some(level) if i >= n => {
                        if n < starts.min(MAX_PLAYERS) {
                            ui.config.add_slot();
                            ui.config.slots[n].ai = Some(level);
                        }
                    }
                    Some(level) if i > 0 => ui.config.slots[i].ai = Some(level),
                    None if i > 1 && i == n - 1 => {
                        ui.config.slots.pop();
                    }
                    _ => {}
                }
            }
            Act::SetSide(i, faction, general) => {
                if let Some(s) = world.resource_mut::<Ui>().config.slots.get_mut(i) {
                    (s.faction, s.general) = (faction, general);
                }
            }
            Act::SetTeam(i, team) => {
                if let Some(s) = world.resource_mut::<Ui>().config.slots.get_mut(i) {
                    s.team = team.min(MAX_TEAMS);
                }
            }
            Act::ToggleMapList => {
                let mut ui = world.resource_mut::<Ui>();
                ui.map_select = match ui.map_select.take() {
                    Some(_) => None,
                    None => Some((ui.config.map.clone(), ui.config.slots.clone())),
                };
            }
            Act::CancelMapList => {
                let mut ui = world.resource_mut::<Ui>();
                if let Some((map, slots)) = ui.map_select.take() {
                    ui.config.map = map;
                    ui.config.slots = slots;
                }
            }
            Act::SetCredits(c) => world.resource_mut::<Ui>().config.credits = c,
            Act::SetFog(f) => world.resource_mut::<Ui>().config.fog = f,
            Act::SetOutages(o) => world.resource_mut::<Ui>().config.outages = o,
            Act::SetSeed(s) => world.resource_mut::<Ui>().config.seed = s,
            Act::Combo(d) => {
                let mut ui = world.resource_mut::<Ui>();
                // A second click on the open cell closes its list.
                ui.combo = if ui.combo == d { None } else { d };
            }
            // Opens on the general the player last chose in the setup, if any.
            Act::OpenGenerals => {
                let mut ui = world.resource_mut::<Ui>();
                ui.screen = Screen::Generals;
                if let Some(g) = ui.config.slots[0].general {
                    ui.shown_general = g;
                }
            }
            Act::ShowGeneral(g) => world.resource_mut::<Ui>().shown_general = g,
            Act::OpenKeys => {
                let before = world.resource::<Settings>().clone();
                let mut ui = world.resource_mut::<Ui>();
                ui.options_before.get_or_insert(before);
                ui.screen = Screen::Keys;
                (ui.listening, ui.key_note) = (None, String::new());
            }
            Act::Listen(action) => {
                let mut ui = world.resource_mut::<Ui>();
                (ui.listening, ui.key_note) = (action, String::new());
            }
            Act::Bind(action, code, types) => {
                let mut settings = world.resource_mut::<Settings>();
                let (note, done) = match settings.keys.bind(action, code, types) {
                    Ok(Some(o)) => (format!("{} now has {}.", o.label(), settings.keys.shown(o)), true),
                    Ok(None) => (String::new(), true),
                    Err(()) => ("The game needs that key itself. Press another one.".to_owned(), false),
                };
                let mut ui = world.resource_mut::<Ui>();
                ui.key_note = note;
                if done {
                    ui.listening = None;
                }
            }
            Act::DefaultKeys => {
                world.resource_mut::<Settings>().keys = Default::default();
                let mut ui = world.resource_mut::<Ui>();
                (ui.listening, ui.key_note) = (None, String::new());
            }
            Act::OpenOptions => {
                let before = world.resource::<Settings>().clone();
                let mut ui = world.resource_mut::<Ui>();
                // Back from the keys, which are part of the options, it is still open.
                ui.options_before.get_or_insert(before);
                // From the in-game menu the match stays paused behind the page.
                (ui.screen, ui.listening) = (Screen::Options, None);
            }
            // Opens on the first mission not yet won, also from the end of a mission, so a win
            // leads on to the next one.
            Act::OpenMissions => {
                world.resource_mut::<Sim>().speed = 0;
                let rules = g2_rules::rules();
                let profile = world.resource::<Profile>();
                let next = rules.missions.iter().position(|m| !profile.won(m.key)).unwrap_or(0);
                let mut ui = world.resource_mut::<Ui>();
                ui.screen = Screen::Missions;
                ui.paused = false;
                ui.mission = g2_sim::MissionId(next as u16);
            }
            Act::OpenChallenge | Act::PickChallenger(_) => {
                world.resource_mut::<Sim>().speed = 0;
                let rules = g2_rules::rules();
                let mut ui = world.resource::<Ui>().battle();
                if let Act::PickChallenger(g) = act {
                    ui.me = g;
                }
                let profile = world.resource::<Profile>();
                let at = |rung| crate::challenge::Battle { rung, ..ui };
                let next = (0..crate::challenge::RUNGS).find(|&k| profile.beaten(rules, at(k)).is_empty());
                let me = ui.me;
                let mut ui = world.resource_mut::<Ui>();
                (ui.screen, ui.paused) = (Screen::Challenge, false);
                (ui.challenger, ui.rung) = (me, next.unwrap_or(0));
            }
            Act::PickBattle(rung) => world.resource_mut::<Ui>().rung = rung,
            Act::PickMission(i) => world.resource_mut::<Ui>().mission = g2_sim::MissionId(i),
            Act::SetDifficulty(d) => world.resource_mut::<Ui>().difficulty = d,
            Act::SetOption(opt, i) => set_option(&mut world.resource_mut::<Settings>(), opt, i as usize),
            Act::DefaultOptions => world.resource_mut::<Settings>().reset(),
            Act::AcceptOptions | Act::CancelOptions => {
                let before = world.resource_mut::<Ui>().options_before.take();
                if act == Act::AcceptOptions {
                    world.resource::<Settings>().save();
                } else if let Some(before) = before {
                    world.insert_resource(before);
                }
                let mut ui = world.resource_mut::<Ui>();
                ui.screen = if ui.paused { Screen::Match } else { Screen::Main };
            }
            Act::OpenLobby
            | Act::Rejoin
            | Act::LeaveLobby
            | Act::Type(_)
            | Act::PickGame(_)
            | Act::HostGame
            | Act::JoinGame
            | Act::JoinByCode
            | Act::InviteFriend
            | Act::LeaveGame
            | Act::NetMode(_)
            | Act::NetOutages(_)
            | Act::NetMap(_)
            | Act::NetSide(..)
            | Act::NetSeat(..)
            | Act::NetRowSide(..)
            | Act::NetTeam(..)
            | Act::NetAccept
            | Act::NetStart => {
                // Every map a game may be hosted on, in the map list's order (so `NetMap`'s
                // index is the row picked); before the list lands, the built-in one.
                let maps: Vec<String> = map_list(world)
                    .map_or_else(|| vec!["Crater Ridge".to_owned()], |m| m.iter().map(|m| m.name.clone()).collect());
                crate::lobby::apply(world, act, &maps);
                if let Act::NetMap(_) = act {
                    world.resource_mut::<Ui>().map_select = None;
                }
            }
            Act::Start
            | Act::StartMission
            | Act::StartBattle
            | Act::QuitGame
            | Act::StartTraining
            | Act::OpenPicked
            | Act::DeletePicked
            | Act::OpenFiles(_)
            | Act::SaveGame => unreachable!("handled above"),
        },
    }
}

/// Starts playing (or watching) `sim`: swaps it in and shows it running. `set` marks what kind
/// of match it is; one that isn't marked is a skirmish.
pub(crate) fn enter(world: &mut World, sim: Sim, set: impl FnOnce(&mut Ui)) {
    swap_world(world, sim);
    world.resource_mut::<Sim>().speed = 1;
    let mut ui = world.resource_mut::<Ui>();
    (ui.in_mission, ui.in_training) = (false, false);
    (ui.screen, ui.paused, ui.notice) = (Screen::Match, false, None);
    set(&mut ui);
}

/// Shows the files page on `kind`'s list, read afresh, the newest file picked.
fn open_files(world: &mut World, kind: saves::Kind) {
    let list = world.resource::<saves::Library>().list(kind);
    let mut ui = world.resource_mut::<Ui>();
    let picked = (!list.is_empty()).then_some(0);
    ui.files = Files { kind, list, picked, ..default() };
    ui.screen = Screen::Files;
}

/// Follows a saved game being played through, and enters it once it is back: as the mission or
/// the skirmish it was, so PLAY AGAIN and a mission's win work as in the match it continues.
fn poll_loading(world: &mut World) {
    let Some(loading) = world.get_resource::<saves::Loading>() else { return };
    let (done, percent) = (loading.poll(), loading.percent());
    match done {
        None => {
            if world.resource::<Ui>().loading != percent {
                world.resource_mut::<Ui>().loading = percent;
            }
        }
        Some(result) => {
            world.remove_resource::<saves::Loading>();
            match result {
                Ok(sim) => {
                    let mission = sim.world.mission().map(|r| (r.id, r.difficulty));
                    let config = SkirmishConfig::of(&sim);
                    let battle = crate::challenge::Battle::of(&sim);
                    enter(world, sim, |ui| match (mission, battle) {
                        (Some(m), _) => (ui.in_mission, (ui.mission, ui.difficulty)) = (true, m),
                        (_, Some(b)) => (ui.challenger, ui.rung, ui.difficulty) = (b.me, b.rung, b.difficulty),
                        _ => ui.config = config,
                    });
                }
                Err(e) => {
                    let mut ui = world.resource_mut::<Ui>();
                    ui.screen = Screen::Files;
                    ui.files.refused = Some(e);
                }
            }
        }
    }
}

/// Swaps in a fresh match: the old scene goes, the new world arrives, and the epoch bump
/// respawns everything from it this same frame (scene systems run after `MenuSet`).
pub(crate) fn swap_world(world: &mut World, sim: Sim) {
    world.despawn_all::<With<MatchEntity>>();
    world.insert_resource(sim);
    world.insert_resource(crate::view::Mirror::default());
    world.insert_resource(crate::sim::Previous::default());
    world.insert_resource(crate::sim::Hits::default());
    world.insert_resource(crate::sim::Deliveries::default());
    world.insert_resource(crate::sim::Heard::default());
    world.insert_resource(crate::alerts::Alerts::default());
    world.insert_resource(crate::input::Selection::default());
    world.insert_resource(crate::input::Placement::default());
    world.insert_resource(crate::select::Groups::default());
    world.insert_resource(crate::feedback::Marks::default());
    world.insert_resource(crate::input::PowerAim::default());
    world.insert_resource(crate::training::Training::default());
    world.resource_mut::<MatchEpoch>().0 += 1;
}

/// The match is over: freeze it and show the results. A network match needs the router's
/// forward no more.
fn watch_winner(sim: Res<Sim>, mut ui: ResMut<Ui>, library: Res<saves::Library>) {
    if ui.screen == Screen::Match && (sim.world.winner().is_some() || sim.playback_over()) {
        ui.screen = Screen::End;
        ui.paused = false;
        if sim.playback.is_none()
            && let Err(e) = library.keep_replay(&sim)
        {
            error!("replay: {e}");
        }
    }
}

/// A mission or a battle of the challenge won is saved, with its difficulty, so the next one opens. Watching it earns nothing.
fn save_win(sim: Res<Sim>, ui: Res<Ui>, mut profile: ResMut<Profile>) {
    let watched = sim.world.is_ai(sim.local) || sim.playback.is_some();
    if ui.screen != Screen::End || watched {
        return;
    }
    if let Some(run) = sim.world.mission().filter(|r| r.result == Some(true) && ui.in_mission)
        && !profile.won_at(run.def.key, run.difficulty)
    {
        profile.win(run.def.key, run.difficulty);
        profile.save();
    }
    if sim.world.won(sim.local)
        && let Some(battle) = crate::challenge::Battle::of(&sim)
        && !profile.beaten(g2_rules::rules(), battle).contains(&battle.difficulty)
    {
        profile.beat(g2_rules::rules(), battle);
        profile.save();
    }
}

/// Two columns of twelve.
const MAPS_PER_PAGE: usize = 24;
const FILES_PER_PAGE: usize = 11;

/// The skirmish page has eight player rows.
const MAX_PLAYERS: usize = 8;

/// The Team list holds no team and teams 1 to 4.
pub(crate) const MAX_TEAMS: u8 = 4;

fn map_list(world: &World) -> Option<&Vec<g2_maps::SkirmishMap>> {
    world.get_resource::<MapList>().map(|m| &m.0)
}

fn map_starts(world: &World, map: &str) -> Option<usize> {
    map_list(world).and_then(|maps| maps.iter().find(|m| m.name == map).map(|m| m.starts))
}

/// The skirmish page's starting credits.
const CREDITS: [i64; 4] = [2_500, 5_000, 10_000, 20_000];

/// Seeds the Seed cell lists (a match started from the command line may use any other).
const SEEDS: u64 = 10;

/// A side cell's list: each faction, then its generals; `now` is
/// lit, and `act` is what picking a side does.
fn side_choices(now: (Faction, Option<GeneralId>), act: impl Fn(Faction, Option<GeneralId>) -> Act) -> Vec<Choice> {
    let rules = g2_rules::rules();
    let mut out = Vec::new();
    for f in Faction::ALL {
        out.push((faction_name(f).to_owned(), act(f, None), now == (f, None)));
        for (i, g) in rules.generals.iter().enumerate().filter(|(_, g)| g.faction == f) {
            let id = GeneralId(i as u16);
            out.push((format!("   {} {}", faction_tag(f), g.name), act(f, Some(id)), now == (f, Some(id))));
        }
    }
    out
}

/// One entry of a combo's list: its label, what picking it does, and whether it is the value
/// now.
type Choice = (String, Act, bool);

/// An options cell's choices in list order, and which of them the settings hold.
fn option_choices(s: &Settings, opt: Opt) -> (Vec<String>, usize) {
    use crate::settings::{Battlefield, HudSize, Modifier, PAN_SPEEDS, Pan, Scheme, VOLUMES, ZOOM_SPEEDS};
    fn of<T: Copy + PartialEq>(all: &[T], v: T, name: fn(T) -> &'static str) -> (Vec<String>, usize) {
        (all.iter().map(|&x| name(x).to_owned()).collect(), all.iter().position(|&x| x == v).unwrap_or(0))
    }
    let on = |b: bool| (vec!["Off".to_owned(), "On".to_owned()], b as usize);
    // A slider's seven ticks, as "1 of 7" ... "7 of 7".
    let ticks = |ticks: &[f32; 7], v: f32| {
        let at = ticks.iter().position(|&t| (t - v).abs() < 1e-3).unwrap_or(0);
        ((1..=7).map(|i| format!("{i} of 7")).collect(), at)
    };
    let volume = |v: u8| {
        let name = |&p: &u8| if p == 0 { "Off".to_owned() } else { format!("{p}%") };
        (VOLUMES.iter().map(name).collect(), VOLUMES.iter().position(|&p| p == v).unwrap_or(0))
    };
    match opt {
        Opt::Fullscreen => on(s.fullscreen),
        Opt::HudSize => of(&HudSize::ALL, s.hud, |h| match h {
            HudSize::Small => "Small",
            HudSize::Normal => "Normal",
            HudSize::Large => "Large",
        }),
        Opt::Sound => volume(s.sound),
        Opt::Music => volume(s.music),
        Opt::Camera => of(&Battlefield::ALL, s.camera, |b| match b {
            Battlefield::Close => "Close",
            Battlefield::Medium => "Medium",
            Battlefield::Far => "Far",
        }),
        Opt::Scheme => of(&[Scheme::Classic, Scheme::Modern], s.scheme, |m| match m {
            Scheme::Classic => "Classic",
            Scheme::Modern => "Modern",
        }),
        Opt::Pan => of(&Pan::ALL, s.pan, |p| match p {
            Pan::Disabled => "Disabled",
            Pan::Standard => "Standard",
            Pan::Inverted => "Inverted",
            Pan::Joystick => "Joystick",
        }),
        Opt::AlternatePan => on(s.alternate_pan),
        Opt::EdgePan => on(s.edge_pan),
        Opt::LockMouse => on(s.lock_mouse),
        Opt::Shake => on(s.shake),
        Opt::PanSpeed => ticks(&PAN_SPEEDS, s.pan_speed),
        Opt::ZoomSpeed => ticks(&ZOOM_SPEEDS, s.zoom_speed),
        Opt::ZoomModifier => of(&Modifier::ALL, s.zoom_modifier, |m| match m {
            Modifier::None => "None",
            Modifier::Alt => "Alt",
            Modifier::Ctrl => "Ctrl",
            Modifier::Meta => "Meta",
            Modifier::Shift => "Shift",
        }),
    }
}

/// Sets option `opt` to its `i`th choice (`option_choices`' order).
fn set_option(s: &mut Settings, opt: Opt, i: usize) {
    use crate::settings::{Battlefield, HudSize, Modifier, PAN_SPEEDS, Pan, Scheme, VOLUMES, ZOOM_SPEEDS};
    fn pick<T: Copy>(all: &[T], i: usize, v: &mut T) {
        if let Some(&x) = all.get(i) {
            *v = x;
        }
    }
    match opt {
        Opt::Fullscreen => s.fullscreen = i == 1,
        Opt::HudSize => pick(&HudSize::ALL, i, &mut s.hud),
        Opt::Sound => pick(&VOLUMES, i, &mut s.sound),
        Opt::Music => pick(&VOLUMES, i, &mut s.music),
        Opt::Camera => pick(&Battlefield::ALL, i, &mut s.camera),
        Opt::Scheme => pick(&[Scheme::Classic, Scheme::Modern], i, &mut s.scheme),
        Opt::Pan => pick(&Pan::ALL, i, &mut s.pan),
        Opt::AlternatePan => s.alternate_pan = i == 1,
        Opt::EdgePan => s.edge_pan = i == 1,
        Opt::LockMouse => s.lock_mouse = i == 1,
        Opt::Shake => s.shake = i == 1,
        Opt::PanSpeed => pick(&PAN_SPEEDS, i, &mut s.pan_speed),
        Opt::ZoomSpeed => pick(&ZOOM_SPEEDS, i, &mut s.zoom_speed),
        Opt::ZoomModifier => pick(&Modifier::ALL, i, &mut s.zoom_modifier),
    }
}

/// A Team cell: "–" for no team.
fn team_name(team: u8) -> String {
    if team == 0 { "–".to_owned() } else { format!("Team {team}") }
}

/// A side as the menus name it: the faction, or the general with its faction's tag.
fn side_name(faction: Faction, general: Option<GeneralId>) -> String {
    match general {
        Some(g) => format!("{} {}", faction_tag(faction), g2_rules::rules().general(g).name),
        None => faction_name(faction).to_owned(),
    }
}

/// An objective's mark and colour: open, done (green) or failed (red).
pub(crate) fn objective_mark(s: g2_sim::mission::Status) -> (&'static str, Color) {
    match s {
        g2_sim::mission::Status::Active => ("•", crate::theme::TEXT),
        g2_sim::mission::Status::Done => ("Done:", crate::theme::GOOD),
        g2_sim::mission::Status::Failed => ("Failed:", crate::theme::BAD),
    }
}

/// An AI seat's name in the Player column.
fn ai_name(level: AiLevel) -> &'static str {
    match level {
        AiLevel::Easy => "Easy AI",
        AiLevel::Normal => "Normal AI",
        AiLevel::Hard => "Hard AI",
        AiLevel::Onslaught => "Onslaught",
    }
}

/// A map's name as the menus show it: the original game's maps without their `gen:` prefix,
/// Zero Hour's marked as such.
fn map_title(name: &str) -> String {
    match name.split_once(':') {
        Some(("zh", n)) => format!("{n} (Zero Hour)"),
        Some((_, n)) => n.to_owned(),
        None => name.to_owned(),
    }
}

fn faction_name(f: Faction) -> &'static str {
    match f {
        Faction::Eu => "European Union",
        Faction::Apa => "Asia-Pacific Alliance",
        Faction::Gla => "Global Liberation Army",
        Faction::Aoc => "AntiOrcCoalition",
    }
}

fn faction_tag(f: Faction) -> &'static str {
    match f {
        Faction::Eu => "EU",
        Faction::Apa => "APA",
        Faction::Gla => "GLA",
        Faction::Aoc => "AOC",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// A minimal app with the menu logic and a bare entity standing in for the window, which
    /// the real app must never lose when a match is swapped.
    fn app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Sim::new(
                g2_rules::crater_ridge(),
                None,
                1,
                Sim::players([Faction::Eu, Faction::Gla], true),
            ))
            .init_resource::<crate::input::Selection>()
            .init_resource::<crate::input::Placement>()
            .init_resource::<crate::input::PowerAim>()
            .init_resource::<crate::sim::Previous>()
            .init_resource::<crate::sim::Hits>()
            .init_resource::<crate::sim::Deliveries>()
            .init_resource::<crate::view::Mirror>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Profile>()
            .init_resource::<crate::settings::Settings>()
            .add_plugins(MenuPlugin { blocking: true });
        let window = app.world_mut().spawn_empty().id();
        (app, window)
    }

    fn act(app: &mut App, a: Act) {
        app.world_mut().resource_mut::<Pending>().0.push(a);
        app.update();
    }

    fn screen(app: &App) -> Screen {
        app.world().resource::<Ui>().screen
    }

    fn scene_count(app: &mut App) -> usize {
        app.world_mut().query_filtered::<(), With<MatchEntity>>().iter(app.world()).count()
    }

    /// Starting a skirmish builds the configured match, replaces the old world and scene, and
    /// leaves everything that isn't the match (the window) alone.
    #[test]
    fn starting_a_skirmish_swaps_the_world_and_only_the_scene() {
        let (mut app, window) = app();
        let old_scene = app.world_mut().spawn(MatchEntity).id();
        act(&mut app, Act::OpenSetup);
        assert_eq!(screen(&app), Screen::Setup);
        let first_gla =
            g2_rules::rules().generals.iter().position(|g| g.faction == Faction::Gla).map(|i| GeneralId(i as u16));
        act(&mut app, Act::SetSide(1, Faction::Gla, first_gla));
        act(&mut app, Act::SetCredits(10_000));
        act(&mut app, Act::SetOutages(false));
        act(&mut app, Act::Start);
        assert_eq!(screen(&app), Screen::Match);
        let w = app.world();
        assert!(w.get_entity(old_scene).is_err(), "the old scene is gone");
        assert!(w.get_entity(window).is_ok(), "the window survives a swap");
        let sim = w.resource::<Sim>();
        assert_eq!((sim.world.players()[1].faction, sim.world.players()[1].general), (Faction::Gla, first_gla));
        assert_eq!(sim.world.player(PlayerId(0)).credits, 10_000, "credits from the setup screen");
        assert_eq!(sim.world.tick(), 0, "a fresh world");
        assert!(!sim.setup.outages, "no outages, as set");
        assert_eq!(sim.speed, 1);
        assert_eq!(w.resource::<MatchEpoch>().0, 1);
    }

    /// Each Start despawns the previous match's scene, so restarting never stacks scenes.
    #[test]
    fn restarting_never_stacks_scenes() {
        let (mut app, _) = app();
        for _ in 0..3 {
            act(&mut app, Act::Start);
            app.world_mut().spawn(MatchEntity);
            act(&mut app, Act::QuitToMenu);
        }
        act(&mut app, Act::Start);
        assert_eq!(scene_count(&mut app), 0, "the start despawned the previous scene");
    }

    /// Pause and resume freeze and thaw the match; surrender ends it and the end screen shows.
    #[test]
    fn pause_freezes_and_surrender_reaches_the_end_screen() {
        let (mut app, _) = app();
        act(&mut app, Act::Start);
        act(&mut app, Act::Pause);
        assert_eq!(app.world().resource::<Sim>().speed, 0);
        assert!(app.world().resource::<Ui>().paused);
        act(&mut app, Act::Resume);
        assert_eq!(app.world().resource::<Sim>().speed, 1);
        app.world_mut().resource_mut::<Sim>().speed = 4;
        act(&mut app, Act::Pause);
        act(&mut app, Act::Resume);
        assert_eq!(app.world().resource::<Sim>().speed, 4, "a fast match goes on as fast");
        act(&mut app, Act::Surrender);
        for _ in 0..8 {
            app.world_mut().resource_mut::<Sim>().world.step();
        }
        app.update();
        assert_eq!(screen(&app), Screen::End);
        let sim = app.world().resource::<Sim>();
        assert_eq!(sim.world.winner(), Some(PlayerId(1)));
        assert!(sim.world.stats(PlayerId(0)).defeated_at.is_some());
    }

    /// Setup edits respect the map: seats stay within its starts and at least two, the
    /// player's own row has no AI level, an AI takes the level picked, only the last seat
    /// beyond two can be closed, and a side and team are taken as picked.
    #[test]
    fn setup_edits_stay_valid() {
        let (mut app, _) = app();
        let slots = |app: &App| app.world().resource::<Ui>().config.slots.clone();
        act(&mut app, Act::OpenSetup);
        act(&mut app, Act::SetPlayer(2, Some(AiLevel::Easy)));
        assert_eq!(slots(&app).len(), 2, "Crater Ridge has two starts");
        act(&mut app, Act::SetPlayer(0, Some(AiLevel::Hard)));
        assert_eq!(slots(&app)[0].ai, None, "the human has no level");
        for level in [AiLevel::Easy, AiLevel::Hard, AiLevel::Onslaught, AiLevel::Normal] {
            act(&mut app, Act::SetPlayer(1, Some(level)));
            assert_eq!(slots(&app)[1].ai, Some(level));
        }
        act(&mut app, Act::SetPlayer(1, None));
        assert_eq!(slots(&app).len(), 2, "two players stay");
        let bulldog = GeneralId(0);
        act(&mut app, Act::SetSide(0, Faction::Eu, Some(bulldog)));
        assert_eq!((slots(&app)[0].faction, slots(&app)[0].general), (Faction::Eu, Some(bulldog)));
        act(&mut app, Act::SetTeam(1, 3));
        assert_eq!(slots(&app)[1].team, 3);
        act(&mut app, Act::SetTeam(1, 9));
        assert_eq!(slots(&app)[1].team, MAX_TEAMS, "no team beyond the fourth");
    }

    /// A side cell's list holds each faction and then only that faction's generals, the
    /// current side lit, as Zero Hour's list.
    #[test]
    fn the_side_list_groups_generals_under_their_faction() {
        let rules = g2_rules::rules();
        let list = side_choices((Faction::Apa, None), |f, g| Act::SetSide(0, f, g));
        let mut faction = None;
        for (label, act, on) in &list {
            let Act::SetSide(_, f, g) = *act else { panic!("{label}: {act:?}") };
            match g {
                None => faction = Some(f),
                Some(g) => assert_eq!((Some(rules.general(g).faction), Some(f)), (faction, faction), "{label}"),
            }
            assert_eq!(*on, (f, g) == (Faction::Apa, None), "{label}");
        }
        assert_eq!(list.len(), Faction::ALL.len() + rules.generals.len());
    }

    /// A many-start map takes more players through its Open seats, the last one closes again
    /// past Onslaught, and the match that starts has exactly that many. The map selection's
    /// Going back puts the map from before it opened back, with its seats.
    #[test]
    fn a_big_map_hosts_more_players() {
        let (mut app, _) = app();
        let maps = g2_maps::skirmish_maps(&g2_maps::vendored_root());
        let i = maps.iter().position(|m| m.name == "gen:Tournament Tundra").expect("listed");
        let config = |app: &App| app.world().resource::<Ui>().config.clone();
        act(&mut app, Act::OpenSetup);
        act(&mut app, Act::ToggleMapList);
        act(&mut app, Act::MapPick(i));
        act(&mut app, Act::ToggleMapList);
        for seat in 2..6 {
            act(&mut app, Act::SetPlayer(seat, Some(AiLevel::Normal)));
        }
        assert_eq!(config(&app).slots.len(), 4, "four starts, four seats");
        act(&mut app, Act::ToggleMapList);
        act(&mut app, Act::MapPick(maps.iter().position(|m| m.starts == 2).expect("a 1v1 map")));
        assert_eq!(config(&app).slots.len(), 2, "a smaller pick drops the extra seats");
        act(&mut app, Act::CancelMapList);
        assert_eq!((config(&app).map, config(&app).slots.len()), ("gen:Tournament Tundra".to_owned(), 4));
        // The last seat closes from its list; a seat in the middle can't.
        act(&mut app, Act::SetPlayer(2, None));
        assert_eq!(config(&app).slots.len(), 4, "only the last seat closes");
        act(&mut app, Act::SetPlayer(3, None));
        assert_eq!(config(&app).slots.len(), 3, "the last seat closed");
        act(&mut app, Act::Start);
        assert_eq!(app.world().resource::<Sim>().world.players().len(), 3);
    }

    /// Teams set on the skirmish page play as set: a 2v2 starts with them, and a match with
    /// every player on one team is refused (shown, nothing starts) until a team changes.
    #[test]
    fn teams_reach_the_match_and_one_team_alone_is_refused() {
        let (mut app, _) = app();
        let maps = g2_maps::skirmish_maps(&g2_maps::vendored_root());
        let i = maps.iter().position(|m| m.name == "gen:Tournament Tundra").expect("listed");
        act(&mut app, Act::OpenSetup);
        act(&mut app, Act::ToggleMapList);
        act(&mut app, Act::MapPick(i));
        act(&mut app, Act::ToggleMapList);
        act(&mut app, Act::SetPlayer(2, Some(AiLevel::Normal)));
        act(&mut app, Act::SetPlayer(3, Some(AiLevel::Normal)));
        for seat in 0..4 {
            act(&mut app, Act::SetTeam(seat, 1));
        }
        act(&mut app, Act::Start);
        assert_eq!(screen(&app), Screen::Setup, "four allies have no one to fight");
        assert!(app.world().resource::<Ui>().start_refused.is_some(), "and the page says why");
        assert_eq!(app.world().resource::<Sim>().world.players().len(), 2, "the old world stays");
        for seat in [2, 3] {
            act(&mut app, Act::SetTeam(seat, 2));
        }
        assert!(app.world().resource::<Ui>().start_refused.is_none(), "the next action clears it");
        act(&mut app, Act::Start);
        assert_eq!(screen(&app), Screen::Match);
        let w = &app.world().resource::<Sim>().world;
        assert_eq!(w.players().iter().map(|p| p.team).collect::<Vec<_>>(), [1, 1, 2, 2]);
        assert!(w.allied(PlayerId(0), PlayerId(1)) && !w.allied(PlayerId(1), PlayerId(2)));
    }

    /// Orders and camera input are accepted only while a match runs unpaused.
    #[test]
    fn gameplay_input_follows_the_screen() {
        let (mut app, _) = app();
        let playing_now = |app: &mut App| app.world_mut().run_system_once(playing).unwrap();
        assert!(!playing_now(&mut app), "the main menu covers the battlefield");
        act(&mut app, Act::Start);
        assert!(playing_now(&mut app));
        act(&mut app, Act::Pause);
        assert!(!playing_now(&mut app));
    }

    /// Esc with a power armed (or a building being placed) cancels that and opens
    /// no menu, whichever order the input and menu systems run in; a new match never starts
    /// with a power still armed from the last one.
    #[test]
    fn esc_disarms_a_power_and_a_new_match_starts_unarmed() {
        for input_first in [false, true] {
            let (mut app, _) = app();
            // The input system that reads Esc, ordered before or after the menu (the real app
            // leaves them unordered).
            let keyboard = crate::input::keyboard.in_set(crate::input::InputSet).run_if(playing);
            app.add_systems(Update, keyboard);
            if input_first {
                app.configure_sets(Update, MenuSet.after(crate::input::InputSet));
            } else {
                app.configure_sets(Update, MenuSet.before(crate::input::InputSet));
            }
            act(&mut app, Act::Start);
            let esc = |app: &mut App| {
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
                app.update();
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
            };
            let paused = |app: &App| app.world().resource::<Ui>().paused;
            app.world_mut().resource_mut::<crate::input::PowerAim>().0 = Some(0);
            esc(&mut app);
            assert_eq!(app.world().resource::<crate::input::PowerAim>().0, None, "Esc disarms ({input_first})");
            assert!(!paused(&app), "and opens no menu ({input_first})");
            app.world_mut().resource_mut::<crate::input::Placement>().0 = Some(g2_rules::ids::EU_BARRACKS);
            esc(&mut app);
            assert!(app.world().resource::<crate::input::Placement>().0.is_none());
            assert!(!paused(&app), "a placement too ({input_first})");
            esc(&mut app);
            assert!(paused(&app), "the next Esc pauses ({input_first})");
        }
        let (mut app, _) = app();
        act(&mut app, Act::Start);
        app.world_mut().resource_mut::<crate::input::PowerAim>().0 = Some(0);
        act(&mut app, Act::Surrender);
        act(&mut app, Act::Start);
        assert_eq!(app.world().resource::<crate::input::PowerAim>().0, None, "the new match starts unarmed");
    }

    /// Updates both apps, until `done` holds.
    fn both_until(apps: &mut [App; 2], what: &str, done: impl Fn(&[App; 2]) -> bool) {
        let started = std::time::Instant::now();
        while !done(apps) {
            assert!(started.elapsed() < std::time::Duration::from_secs(20), "never {what}");
            for a in apps.iter_mut() {
                a.update();
            }
        }
    }

    /// The NETWORK pages through their acts, two apps on this machine: one types its name and
    /// hosts co-op Onslaught, the other types its code and joins, picks its side and
    /// accepts; the host's Start match then starts the same three-player match on both, the
    /// host as player 0 and the joiner as player 1 on one team.
    #[test]
    fn hosting_and_joining_a_coop_game_through_the_lobby() {
        use bevy::input::keyboard::{Key, KeyboardInput};
        let mut apps = [app().0, app().0];
        let type_in = |app: &mut App, s: &str| {
            for c in s.chars() {
                app.world_mut().write_message(KeyboardInput {
                    key_code: KeyCode::KeyA,
                    logical_key: Key::Character(c.to_string().into()),
                    state: bevy::input::ButtonState::Pressed,
                    text: None,
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
            }
            app.update();
        };
        let lobby = |app: &App| app.world().resource::<Ui>().lobby.clone();
        for a in apps.iter_mut() {
            act(a, Act::OpenLobby);
            assert_eq!(screen(a), Screen::Lobby);
        }
        // The host: a name typed (Backspace takes the last letter back), co-op.
        act(&mut apps[0], Act::Type(Some(crate::lobby::Entry::Name)));
        apps[0].world_mut().resource_mut::<Ui>().lobby.name.clear();
        type_in(&mut apps[0], "Hostx");
        apps[0].world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Backspace,
            logical_key: Key::Backspace,
            state: bevy::input::ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        apps[0].update();
        assert_eq!(lobby(&apps[0]).name, "Host");
        act(&mut apps[0], Act::HostGame);
        assert_eq!(screen(&apps[0]), Screen::NetGame, "{:?}", lobby(&apps[0]).note);
        act(&mut apps[0], Act::NetMode(true));
        assert!(lobby(&apps[0]).coop);
        // Change map opens the map list over the page; a pick offers that map and closes it.
        act(&mut apps[0], Act::ToggleMapList);
        assert!(apps[0].world().resource::<Ui>().map_select.is_some(), "the map list is open");
        let maps = g2_maps::skirmish_maps(&g2_maps::vendored_root());
        let pick = maps.iter().position(|m| m.name == "zh:Tournament Desert").expect("listed");
        act(&mut apps[0], Act::NetMap(pick));
        assert!(apps[0].world().resource::<Ui>().map_select.is_none(), "a pick closes it");
        assert_eq!(lobby(&apps[0]).map, "zh:Tournament Desert", "and offers that map");
        // The joiner: no code yet is refused; then typed in (in small letters), joined.
        apps[0].update();
        let code = match apps[0].world().resource::<crate::lobby::Net>() {
            crate::lobby::Net::Hosting(h) => h.code.clone().expect("a code"),
            _ => unreachable!(),
        };
        act(&mut apps[1], Act::JoinByCode);
        assert_eq!((screen(&apps[1]), lobby(&apps[1]).note.is_some()), (Screen::Lobby, true));
        act(&mut apps[1], Act::Type(Some(crate::lobby::Entry::Code)));
        type_in(&mut apps[1], &format!("{}-X", code.to_lowercase()));
        act(&mut apps[1], Act::JoinByCode);
        assert_eq!(screen(&apps[1]), Screen::NetGame);
        let joined = |apps: &[App; 2]| match apps[0].world().resource::<crate::lobby::Net>() {
            crate::lobby::Net::Hosting(h) => !h.guests().is_empty(),
            _ => false,
        };
        both_until(&mut apps, "seated", |a| {
            joined(a) && a[1].world().resource::<crate::lobby::Net>().game().is_some_and(|g| g.rows.len() == 3)
        });
        act(&mut apps[1], Act::NetSide(Faction::Apa, None));
        act(&mut apps[1], Act::NetAccept);
        both_until(&mut apps, "accepted", |a| match a[0].world().resource::<crate::lobby::Net>() {
            crate::lobby::Net::Hosting(h) => h.guests().iter().any(|g| g.1),
            _ => false,
        });
        act(&mut apps[0], Act::NetStart);
        both_until(&mut apps, "started", |a| a.iter().all(|a| screen(a) == Screen::Match));
        let [h, j] = &apps;
        let (h, j) = (h.world().resource::<Sim>(), j.world().resource::<Sim>());
        assert_eq!(h.setup.players, j.setup.players);
        assert_eq!(h.setup.players.len(), 3, "co-op: the waves are the third player");
        assert_eq!(j.setup.players[1].faction, lobby(&apps[1]).faction, "the joiner's pick");
        assert_eq!((h.local, j.local), (PlayerId(0), PlayerId(1)));
        assert!(h.world.allied(PlayerId(0), PlayerId(1)));
        assert!(h.online.is_some() && j.online.is_some());
        assert_eq!(h.world.state_hash(), j.world.state_hash());
    }

    /// The options page edits the live settings: going back puts back what was there when it opened,
    /// Save keeps the changes and writes the file, and either returns to where the page was
    /// opened, the in-game menu still paused over the match.
    #[test]
    fn options_apply_at_once_and_back_undoes_them() {
        use crate::settings::{Battlefield, Settings};
        let (mut app, _) = app();
        let path = std::env::temp_dir().join(format!("g2-options-{}", std::process::id())).join("settings");
        app.world_mut().resource_mut::<Settings>().path = Some(path.clone());
        act(&mut app, Act::OpenOptions);
        assert_eq!(screen(&app), Screen::Options);
        act(&mut app, Act::SetOption(Opt::Camera, 1));
        assert_eq!(app.world().resource::<Settings>().camera, Battlefield::Medium, "applies at once");
        act(&mut app, Act::CancelOptions);
        assert_eq!((screen(&app), app.world().resource::<Settings>().camera), (Screen::Main, Battlefield::Close));
        assert!(!path.exists(), "going back saves nothing");

        act(&mut app, Act::Start);
        act(&mut app, Act::Pause);
        act(&mut app, Act::OpenOptions);
        act(&mut app, Act::SetOption(Opt::Camera, 2));
        act(&mut app, Act::AcceptOptions);
        let ui = app.world().resource::<Ui>();
        assert_eq!((ui.screen, ui.paused), (Screen::Match, true), "back to the in-game menu");
        assert_eq!(Settings::load(Some(path.clone())).camera, Battlefield::Far, "Save saves");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    /// The campaign: only the first mission opens at first; starting one plays it on its own
    /// map and forces at the difficulty the cell shows; winning it is saved at that difficulty
    /// and opens the next, and PLAY AGAIN replays the mission, not a skirmish.
    #[test]
    fn missions_start_and_a_win_opens_the_next() {
        let (mut app, _) = app();
        let rules = g2_rules::rules();
        act(&mut app, Act::OpenMissions);
        assert_eq!(screen(&app), Screen::Missions);
        act(&mut app, Act::PickMission(1));
        act(&mut app, Act::StartMission);
        assert_eq!(screen(&app), Screen::Missions, "the second mission is locked");
        act(&mut app, Act::PickMission(0));
        assert_eq!(app.world().resource::<Ui>().difficulty, Difficulty::Normal);
        act(&mut app, Act::SetDifficulty(Difficulty::Hard));
        assert_eq!(app.world().resource::<Ui>().difficulty, Difficulty::Hard);
        act(&mut app, Act::StartMission);
        assert_eq!(screen(&app), Screen::Match);
        let sim = app.world().resource::<Sim>();
        let run = sim.world.mission().expect("a mission is running");
        assert_eq!(run.def.key, rules.missions[0].key);
        assert_eq!(run.difficulty, Difficulty::Hard);
        assert_eq!(sim.setup.map.name, rules.missions[0].map);
        assert!(!sim.world.is_ai(sim.local), "the player plays their seat");
        assert!(app.world().resource::<Ui>().in_mission);

        // The enemy gives up: its headquarters goes with the rest of it, which is the
        // mission's objective.
        let hq = run.tagged(2).unwrap();
        let mut sim = app.world_mut().resource_mut::<Sim>();
        sim.world.submit(PlayerId(1), CommandKind::Surrender);
        while sim.world.winner().is_none() && sim.world.tick() < 30 {
            sim.world.step();
        }
        assert!(sim.world.entity(hq).is_none());
        assert_eq!(sim.world.winner(), Some(PlayerId(0)));
        app.update();
        assert_eq!(screen(&app), Screen::End);
        let profile = app.world().resource::<Profile>();
        assert!(profile.won_at(rules.missions[0].key, Difficulty::Hard));
        assert!(!profile.won_at(rules.missions[0].key, Difficulty::Normal));
        act(&mut app, Act::StartMission);
        assert_eq!(app.world().resource::<Sim>().world.tick(), 0, "PLAY AGAIN: a fresh run of the mission");
        assert!(app.world().resource::<Sim>().world.mission().is_some());
        act(&mut app, Act::Pause);
        act(&mut app, Act::QuitToMenu);
        act(&mut app, Act::OpenMissions);
        assert_eq!(app.world().resource::<Ui>().mission, g2_sim::MissionId(1), "opens on the next mission");
        act(&mut app, Act::StartMission);
        assert_eq!(app.world().resource::<Sim>().world.mission().unwrap().def.key, rules.missions[1].key);

        // A skirmish after a mission is a skirmish again.
        act(&mut app, Act::Pause);
        act(&mut app, Act::QuitToMenu);
        act(&mut app, Act::OpenSetup);
        act(&mut app, Act::Start);
        assert!(app.world().resource::<Sim>().world.mission().is_none());
        assert!(!app.world().resource::<Ui>().in_mission);
    }

    /// The challenge: a ladder a general, only its first battle open at first; a win is kept with
    /// its difficulty and leads on to the next battle.
    #[test]
    fn a_battle_won_opens_the_next() {
        let (mut app, _) = app();
        let rules = g2_rules::rules();
        act(&mut app, Act::OpenChallenge);
        assert_eq!(screen(&app), Screen::Challenge);
        act(&mut app, Act::PickChallenger(GeneralId(5)));
        act(&mut app, Act::PickBattle(1));
        act(&mut app, Act::StartBattle);
        assert_eq!(screen(&app), Screen::Challenge, "the second battle is locked");
        act(&mut app, Act::PickBattle(0));
        act(&mut app, Act::SetDifficulty(Difficulty::Easy));
        act(&mut app, Act::StartBattle);
        assert_eq!(screen(&app), Screen::Match);
        let battle = app.world().resource::<Ui>().battle();
        let mut sim = app.world_mut().resource_mut::<Sim>();
        assert_eq!(crate::challenge::Battle::of(&sim), Some(battle));
        assert_eq!(sim.setup.players[0].general, Some(GeneralId(5)));
        assert_eq!(sim.world.ai_level(PlayerId(1)), Some(AiLevel::Easy));
        sim.world.submit(PlayerId(1), CommandKind::Surrender);
        while sim.world.winner().is_none() && sim.world.tick() < 30 {
            sim.world.step();
        }
        app.update();
        assert_eq!(screen(&app), Screen::End);
        assert_eq!(app.world().resource::<Profile>().beaten(rules, battle), [Difficulty::Easy]);
        act(&mut app, Act::OpenChallenge);
        let ui = app.world().resource::<Ui>();
        assert_eq!((ui.screen, ui.challenger, ui.rung), (Screen::Challenge, GeneralId(5), 1));
        // Another general has a ladder of their own.
        act(&mut app, Act::PickChallenger(GeneralId(0)));
        assert_eq!(app.world().resource::<Ui>().rung, 0);
    }

    /// The keys page: a click asks for a key and the next one pressed is it, Esc leaves it be, a
    /// key the game needs is refused, and going back from the options drops it all.
    #[test]
    fn the_keys_page_takes_the_next_key() {
        let (mut app, _) = app();
        let press = |app: &mut App, code| {
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(code);
            app.update();
            let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            k.release(code);
            k.clear();
            app.update();
        };
        let stop = |app: &App| app.world().resource::<Settings>().keys.code(Action::Stop);
        let waits = |app: &App| app.world().resource::<Ui>().listening;
        let usual = stop(&app);
        act(&mut app, Act::OpenOptions);
        act(&mut app, Act::OpenKeys);
        act(&mut app, Act::Listen(Some(Action::Stop)));
        press(&mut app, KeyCode::ShiftLeft);
        press(&mut app, KeyCode::F1);
        assert_eq!((waits(&app), stop(&app)), (Some(Action::Stop), usual), "neither is a key to have");
        press(&mut app, KeyCode::Escape);
        assert_eq!((waits(&app), screen(&app), stop(&app)), (None, Screen::Keys, usual));
        act(&mut app, Act::Listen(Some(Action::Stop)));
        press(&mut app, KeyCode::KeyP);
        assert_eq!((waits(&app), stop(&app)), (None, KeyCode::KeyP));
        press(&mut app, KeyCode::Escape);
        assert_eq!((screen(&app), stop(&app)), (Screen::Options, KeyCode::KeyP), "still there on the options page");
        press(&mut app, KeyCode::Escape);
        assert_eq!((screen(&app), stop(&app)), (Screen::Main, usual), "not saved: as before");
        act(&mut app, Act::OpenKeys);
        act(&mut app, Act::Bind(Action::Stop, KeyCode::KeyP, None));
        act(&mut app, Act::OpenOptions);
        act(&mut app, Act::AcceptOptions);
        assert_eq!((screen(&app), stop(&app)), (Screen::Main, KeyCode::KeyP), "saved");
    }

    /// The acts a click queued, taken before `apply` so the page stays as it was.
    #[derive(Resource, Default)]
    struct Clicked(Vec<Act>);

    fn record(mut pending: ResMut<Pending>, mut got: ResMut<Clicked>) {
        got.0.append(&mut pending.0);
    }

    /// The menu app laid out for real in a 1280x720 window: `bevy_ui`'s layout and focus
    /// systems decide what is under the cursor, as in the game.
    fn laid_out() -> App {
        let (mut app, _) = app();
        app.add_plugins((
            bevy::transform::TransformPlugin,
            bevy::asset::AssetPlugin::default(),
            bevy::window::WindowPlugin {
                primary_window: Some(Window { resolution: (1280, 720).into(), ..default() }),
                exit_condition: bevy::window::ExitCondition::DontExit,
                close_when_requested: false,
                ..default()
            },
            bevy::image::ImagePlugin::default(),
            bevy::camera::CameraPlugin,
            bevy::text::TextPlugin,
            bevy::ui::UiPlugin,
        ))
        .add_plugins((
            bevy::input_focus::InputFocusPlugin,
            bevy::a11y::AccessibilityPlugin,
            bevy::mesh::MeshPlugin,
            bevy::image::TextureAtlasPlugin,
        ))
        .init_resource::<bevy::input::touch::Touches>()
        .init_resource::<Clicked>()
        .add_systems(Update, record.after(interact).before(apply));
        // No renderer writes the window's size into the camera here: a viewport the size of the
        // window stands in for it.
        let viewport = bevy::camera::Viewport { physical_size: UVec2::new(1280, 720), ..default() };
        app.world_mut().spawn((Camera2d, Camera { viewport: Some(viewport), ..default() }));
        app.update();
        app
    }

    /// Every clickable node on the page now: its act, centre and whether it is a list row.
    fn controls(app: &mut App) -> Vec<(Act, Vec2, bool)> {
        let w = app.world_mut();
        w.query::<(&Btn, &bevy::ui::UiGlobalTransform, Has<pages::ListRow>)>()
            .iter(w)
            .map(|(b, t, row)| (b.0, t.translation, row))
            .collect()
    }

    /// A left click at `at` (physical pixels): the acts it queued.
    fn click(app: &mut App, at: Vec2) -> Vec<Act> {
        let w = app.world_mut();
        let mut win = w.query_filtered::<&mut Window, With<bevy::window::PrimaryWindow>>().single_mut(w).unwrap();
        win.set_physical_cursor_position(Some(at.as_dvec2()));
        app.update();
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        app.update();
        let mut m = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        m.release(MouseButton::Left);
        m.clear();
        app.update();
        core::mem::take(&mut app.world_mut().resource_mut::<Clicked>().0)
    }

    /// Through the real layout and the cursor, every button and cell on every page takes a
    /// click at its centre and queues its own act, and only that one; every combo cell's list
    /// opens, each row picks its own choice alone (never a cell under the list), and a click
    /// beside an open list only closes it.
    #[test]
    fn every_control_takes_its_click_through_the_real_layout() {
        let mut app = laid_out();
        let pages = [
            (Screen::Main, false, false),
            (Screen::Controls, false, false),
            (Screen::Setup, false, false),
            (Screen::Setup, false, true),
            (Screen::Generals, false, false),
            (Screen::Options, false, false),
            (Screen::Keys, false, false),
            (Screen::Missions, false, false),
            (Screen::Challenge, false, false),
            (Screen::Lobby, false, false),
            (Screen::NetGame, false, false),
            (Screen::Match, true, false),
            (Screen::End, false, false),
        ];
        // A hosted game: a computer's seat, free ones, and the last one closed.
        let own = crate::lobby::Pick::plain(Faction::Eu);
        let offer = crate::lobby::Offer { map: crate::lobby::tests::wide_map(), coop: false, seed: 1, own };
        let mut host = crate::lobby::Host::open("Host".into(), offer).unwrap();
        host.fill(1, crate::lobby::Fill::Computer(AiLevel::Easy)).unwrap();
        host.fill(7, crate::lobby::Fill::Closed).unwrap();
        // The AntiOrcCoalition's, in both: what goes for it alone shows.
        host.fill(3, crate::lobby::Fill::Computer(AiLevel::Easy)).unwrap();
        app.world_mut().resource_mut::<Ui>().config.slots[1].faction = Faction::Aoc;
        app.world_mut().insert_resource(crate::lobby::Net::Hosting(Box::new(host)));
        let mut lists = 0;
        for (screen, paused, map_list) in pages {
            {
                let mut ui = app.world_mut().resource_mut::<Ui>();
                (ui.screen, ui.paused, ui.combo) = (screen, paused, None);
                ui.map_select = map_list.then(|| (ui.config.map.clone(), ui.config.slots.clone()));
            }
            app.update();
            let all = controls(&mut app);
            assert!(!all.is_empty(), "{screen:?}: no controls");
            for &(act, at, _) in &all {
                assert_eq!(click(&mut app, at), [act], "{screen:?}: the click at {at} on {act:?}");
            }
            for combo in all.iter().filter_map(|&(a, ..)| if let Act::Combo(Some(c)) = a { Some(c) } else { None }) {
                app.world_mut().resource_mut::<Ui>().combo = Some(combo);
                app.update();
                let rows: Vec<_> = controls(&mut app).into_iter().filter(|&(.., row)| row).collect();
                assert!(rows.len() >= 2, "{screen:?} {combo:?}: its list has {} rows", rows.len());
                for (act, at, _) in rows {
                    assert_eq!(click(&mut app, at), [act], "{screen:?} {combo:?}: the row at {at} picks {act:?}");
                }
                assert_eq!(click(&mut app, Vec2::new(4.0, 4.0)), [Act::Combo(None)], "{screen:?} {combo:?}");
                lists += 1;
            }
        }
        // Skirmish: 2 players' level, side and team for the AI, side and team for the human,
        // cash, fog, outages, seed; options 9; the difficulty; the lobby's side; a hosted game's
        // side, mode, outages, 6 seats, the one to add, two computers' sides and 7 teams.
        assert!(lists >= 20 + 19, "only {lists} lists opened");
    }
}
