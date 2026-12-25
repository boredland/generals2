//! The network lobby behind the menu's NETWORK pages: the open games, hosting one, joining one
//! from the list or by its code, and the game options both players agree on before the match.
//!
//! Generals' LAN lobby (`LANAPI.cpp` in EA's GPL release) works the same way once two players
//! have met: a host waits for players with its game options open, players change their own seat
//! and accept, and any change the host makes clears every accept. Here they meet in a room on
//! the multiplayer server (`wire.rs`), which also keeps the list of open games.
//!
//! Nothing blocks the frame: the list and the link are looked at once a frame.

use std::path::Path;
use std::time::Duration;

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use g2_sim::net::{Message, PROTOCOL, Seat, build_id};
use g2_sim::{Faction, GeneralId, MapDef, PlayerId, PlayerSetup, Replay};

use crate::menu::{Act, Screen, Ui};
use crate::net::{COOP_TEAM, Heard, Link, Online};
use crate::rejoin::Return;
use crate::sim::Sim;
use crate::wire::{self, Socket};

/// A text field of the lobby pages.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entry {
    Name,
    Code,
}

impl Entry {
    /// Whether `c` may be typed here.
    fn takes(self, c: char) -> bool {
        match self {
            Entry::Name => !c.is_control(),
            Entry::Code => c.is_ascii_alphanumeric(),
        }
    }

    /// The longest the text may get.
    fn max(self) -> usize {
        match self {
            Entry::Name => NAME_LENGTH,
            Entry::Code => CODE_LENGTH,
        }
    }
}

/// What the lobby pages edit: the fields, the picked game, the side this player plays, and
/// the game a host opens with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Form {
    pub name: String,
    pub code: String,
    pub typing: Option<Entry>,
    /// The game picked in the list, by its code.
    pub picked: Option<String>,
    pub faction: Faction,
    pub general: Option<GeneralId>,
    pub map: String,
    pub coop: bool,
    /// The last thing that went wrong (a refused host, a lost link), shown until the next act.
    pub note: Option<String>,
    /// A match this browser was in when its page went away, and may come back to.
    pub kept: Option<crate::rejoin::Kept>,
}

impl Default for Form {
    fn default() -> Self {
        Form {
            name: default_name(),
            code: String::new(),
            typing: None,
            picked: None,
            faction: Faction::Eu,
            general: None,
            map: "Crater Ridge".into(),
            coop: false,
            note: None,
            kept: crate::rejoin::kept(),
        }
    }
}

impl Form {
    pub fn text(&self, e: Entry) -> &str {
        match e {
            Entry::Name => &self.name,
            Entry::Code => &self.code,
        }
    }

    fn text_mut(&mut self, e: Entry) -> &mut String {
        match e {
            Entry::Name => &mut self.name,
            Entry::Code => &mut self.code,
        }
    }

    /// Puts `typed` into a field, as far as the field takes it.
    pub fn enter(&mut self, e: Entry, typed: &str) {
        let taken = typed.trim().chars().filter(|&c| e.takes(c)).take(e.max());
        *self.text_mut(e) = if e == Entry::Code { taken.collect::<String>().to_uppercase() } else { taken.collect() };
    }

    fn name_or_default(&self) -> String {
        if self.name.trim().is_empty() { default_name() } else { self.name.clone() }
    }
}

/// Carries out the lobby pages' acts. `maps`: every map a game may be hosted on.
pub fn apply(world: &mut World, act: Act, maps: &[String]) {
    let mut ui = world.resource_mut::<Ui>();
    ui.lobby.note = None;
    if !matches!(act, Act::Type(_)) {
        ui.lobby.typing = None;
    }
    let form = ui.lobby.clone();
    if crate::platform::WEB && matches!(act, Act::HostGame | Act::JoinGame | Act::JoinByCode) {
        // Without storage they are asked again next time.
        let _ = crate::platform::write(Path::new(NAME_FILE), form.name_or_default().as_bytes());
    }
    let mut net = world.remove_resource::<Net>().unwrap_or_default();
    let mut note = None;
    match act {
        Act::OpenLobby | Act::LeaveGame => {
            net = Net::Browsing(Discovery::new());
            let mut ui = world.resource_mut::<Ui>();
            if act == Act::OpenLobby {
                // The side the skirmish page last had, as the player left it.
                let own = ui.config.slots[0].clone();
                (ui.lobby.faction, ui.lobby.general) = (own.faction, own.general);
                ui.lobby.picked = None;
            }
            ui.screen = Screen::Lobby;
        }
        Act::Rejoin => {
            if let Some(kept) = form.kept {
                net = Net::Returning(Box::new(Return::new(kept)));
                world.resource_mut::<Ui>().screen = Screen::Loading;
            }
        }
        Act::LeaveLobby => {
            net = Net::Idle;
            world.resource_mut::<Ui>().screen = Screen::Main;
        }
        // On a touch screen the browser asks, with its own keyboard.
        Act::Type(Some(e)) if world.get_resource::<crate::touch::Touch>().is_some_and(|t| t.active) => {
            let question = match e {
                Entry::Name => "Your name in the game:",
                Entry::Code => "The code of the game to join:",
            };
            if let Some(typed) = crate::platform::ask(question, form.text(e)) {
                world.resource_mut::<Ui>().lobby.enter(e, &typed);
            }
        }
        Act::Type(e) => world.resource_mut::<Ui>().lobby.typing = e,
        Act::PickGame(i) => {
            if let Net::Browsing(d) = &net {
                world.resource_mut::<Ui>().lobby.picked = d.games.get(i).map(|g| g.at.code.clone());
            }
        }
        Act::HostGame => {
            let seed = world.resource::<Ui>().config.seed;
            let offer = Offer {
                map: form.map.clone(),
                coop: form.coop,
                seed,
                own: Pick { faction: form.faction, general: form.general },
            };
            match Host::open(form.name_or_default(), offer) {
                Ok(h) => {
                    net = Net::Hosting(Box::new(h));
                    world.resource_mut::<Ui>().screen = Screen::NetGame;
                }
                Err(e) => note = Some(e),
            }
        }
        Act::JoinGame | Act::JoinByCode => {
            let code = match (&net, act) {
                (_, Act::JoinByCode) if form.code.chars().count() != CODE_LENGTH => {
                    Err(format!("a game's code has {CODE_LENGTH} letters and digits: the host's page shows it"))
                }
                (_, Act::JoinByCode) => Ok(form.code.to_uppercase()),
                (Net::Browsing(d), _) => match d.games.iter().find(|g| Some(&g.at.code) == form.picked.as_ref()) {
                    Some(g) if !g.compatible => Err("that game runs a different version".to_owned()),
                    Some(g) if !g.at.open => Err("that game is full".to_owned()),
                    Some(g) => Ok(g.at.code.clone()),
                    None => Err("pick a game in the list first".to_owned()),
                },
                _ => Err("pick a game in the list first".to_owned()),
            };
            match code {
                Ok(code) => {
                    let own = Pick { faction: form.faction, general: form.general };
                    net = Net::Joined(Box::new(Guest::connect(&code, form.name_or_default(), own)));
                    world.resource_mut::<Ui>().screen = Screen::NetGame;
                }
                Err(e) => note = Some(e),
            }
        }
        Act::InviteFriend => {
            if let Net::Hosting(h) = &net
                && let Some(code) = &h.code
            {
                crate::platform::invite(code);
            }
        }
        Act::NetMode(_) | Act::NetMap(_) | Act::NetSide(..) | Act::NetAccept | Act::NetStart => {
            let (faction, general) = match act {
                Act::NetSide(f, g) => (f, g),
                _ => (form.faction, form.general),
            };
            let side = Pick { faction, general };
            let done = match (&mut net, act) {
                (Net::Hosting(h), Act::NetMode(coop)) => h.change(|o| o.coop = coop),
                (Net::Hosting(h), Act::NetMap(i)) => match maps.get(i) {
                    Some(m) => h.change(|o| o.map = m.clone()),
                    None => Ok(()),
                },
                (Net::Hosting(h), Act::NetSide(..)) => h.change(|o| o.own = side),
                (Net::Hosting(h), Act::NetStart) => h.start(),
                (Net::Joined(g), Act::NetSide(..)) => {
                    g.pick(side);
                    Ok(())
                }
                (Net::Joined(g), Act::NetAccept) => {
                    g.toggle_ready();
                    Ok(())
                }
                _ => Ok(()),
            };
            let mut ui = world.resource_mut::<Ui>();
            if let Act::NetSide(..) = act {
                (ui.lobby.faction, ui.lobby.general) = (faction, general);
            }
            if let Net::Hosting(h) = &net {
                (ui.lobby.map, ui.lobby.coop) = (h.offer().map.clone(), h.offer().coop);
            }
            note = done.err();
        }
        _ => unreachable!("not a lobby act: {act:?}"),
    }
    world.resource_mut::<Ui>().lobby.note = note;
    world.insert_resource(net);
}

/// Polls the lobby once a frame: new games, the other player's seat, the match starting (it
/// replaces the world, as the skirmish page's START does) or the session ending.
pub fn poll(world: &mut World) {
    let Some(mut net) = world.get_resource_mut::<Net>() else { return };
    match net.poll() {
        Polled::Quiet => {}
        Polled::Changed => world.resource_mut::<Ui>().set_changed(),
        Polled::Started(sim) => {
            let (map, seed) = (sim.setup.map.name.clone(), sim.setup.seed);
            world.insert_resource(Net::Idle);
            world.resource_mut::<Ui>().lobby.kept = None;
            crate::menu::enter(world, *sim, |ui| (ui.config.map, ui.config.seed) = (map, seed));
        }
        // Back to the game list, saying why, as Generals' lobby does when a host leaves.
        Polled::Failed(why) => {
            let returning = matches!(*net, Net::Returning(_));
            world.insert_resource(Net::Browsing(Discovery::new()));
            let mut ui = world.resource_mut::<Ui>();
            if returning {
                crate::rejoin::forget();
                ui.lobby.kept = None;
            }
            ui.lobby.note = Some(why);
            ui.screen = Screen::Lobby;
        }
    }
}

/// Whoever opened the page by a hosted game's link (`?join=CODE`) goes straight to that game.
pub fn follow_invitation(mut ui: ResMut<Ui>, mut pending: ResMut<crate::menu::Pending>) {
    if let Some(code) = crate::platform::invitation() {
        ui.lobby.enter(Entry::Code, &code);
        pending.0.extend([Act::OpenLobby, Act::JoinByCode]);
    }
}

/// Typing into the lobby field being edited: characters it takes, Backspace, and Enter or Esc
/// to finish (a click elsewhere finishes too, in `apply`).
pub fn type_text(mut keys: MessageReader<KeyboardInput>, mut ui: ResMut<Ui>) {
    let Some(entry) = ui.lobby.typing else {
        keys.clear();
        return;
    };
    for k in keys.read().filter(|k| k.state == ButtonState::Pressed) {
        let text = ui.lobby.text_mut(entry);
        match &k.logical_key {
            Key::Backspace => {
                text.pop();
            }
            Key::Enter | Key::Escape => ui.lobby.typing = None,
            Key::Character(s) => {
                for c in s.chars().filter(|&c| entry.takes(c)) {
                    if text.chars().count() < entry.max() {
                        text.push(c);
                    }
                }
            }
            Key::Space if entry == Entry::Name && text.chars().count() < entry.max() => text.push(' '),
            _ => {}
        }
    }
}

/// One seat of the game options as drawn: who, which side, whether accepted.
pub struct Row {
    pub name: String,
    pub faction: Faction,
    pub general: Option<GeneralId>,
    /// The host's seat counts as accepted, as in Generals.
    pub ready: bool,
    /// The local player's own seat, which they can change.
    pub own: bool,
    /// The waves, in co-op.
    pub waves: bool,
}

impl Net {
    /// The map of the game hosted or joined, once known.
    pub fn offered_map(&self) -> Option<String> {
        match self {
            Net::Hosting(h) => Some(h.offer.map.clone()),
            Net::Joined(g) => g.offered.as_ref().map(|o| o.setup.map.clone()),
            _ => None,
        }
    }

    /// The game as it stands, for the game options page: its setup (`None` until a joiner has
    /// heard from the host), its seats and whether this machine hosts it.
    pub fn game(&self) -> Option<(Replay, Vec<Row>, bool)> {
        let (setup, names, ready, host) = match self {
            Net::Hosting(h) => {
                let guest = h.guest().map(|s| s.name.clone());
                let joiner = match (&guest, h.has_guest()) {
                    (Some(n), _) => n.clone(),
                    (None, true) => "Joining...".into(),
                    (None, false) => "Open".into(),
                };
                (h.setup(), [h.name.clone(), joiner], h.guest_ready(), true)
            }
            Net::Joined(g) => {
                let o = g.offered.as_ref()?;
                (o.setup.clone(), [o.host.clone(), g.seat.name.clone()], g.ready(), false)
            }
            _ => return None,
        };
        let rows = setup
            .players
            .iter()
            .enumerate()
            .map(|(i, p)| Row {
                name: names.get(i).cloned().unwrap_or_else(|| "Onslaught".into()),
                faction: p.faction,
                general: p.general,
                ready: i == 0 || (i == 1 && ready),
                own: i == usize::from(!host),
                waves: i == 2,
            })
            .collect();
        Some((setup, rows, host))
    }

    /// The page's system lines: who came and went, while hosting; the connection, joining.
    pub fn log(&self) -> Vec<String> {
        match self {
            Net::Hosting(h) => h.log.clone(),
            Net::Joined(g) => match &g.offered {
                None => vec![format!("Joining game {}...", g.code)],
                Some(o) => vec![format!("Joined {}'s game.", o.host)],
            },
            _ => Vec::new(),
        }
    }
}

/// Generals' `g_lanPlayerNameLength`: 12 characters.
pub const NAME_LENGTH: usize = 12;
/// As `CODE_LENGTH` in `server/protocol.js`.
pub const CODE_LENGTH: usize = 5;
/// A lobby asks for the open games this often.
const ASK_EVERY: Duration = Duration::from_secs(4);

/// This build as the server lists it: only games of the same build can be joined.
fn build() -> String {
    format!("{:x}-{PROTOCOL}", build_id(g2_rules::rules()))
}

/// Where a browser keeps the player's name between visits.
const NAME_FILE: &str = "name";

/// The player name to start with: the one typed before in this browser; else the account's, as Generals takes the login name.
pub fn default_name() -> String {
    if let Ok(name) = crate::platform::read_to_string(Path::new(NAME_FILE))
        && crate::platform::WEB
    {
        return name.chars().take(NAME_LENGTH).collect();
    }
    let name = std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_else(|_| "Player".into());
    name.chars().take(NAME_LENGTH).collect()
}

/// What the lobby is doing: nothing (another page), looking for games, hosting one, or seated
/// in someone else's.
#[derive(Resource, Default)]
pub enum Net {
    #[default]
    Idle,
    Browsing(Discovery),
    Hosting(Box<Host>),
    Joined(Box<Guest>),
    /// On the way back into a match.
    Returning(Box<Return>),
}

/// What a poll brought: nothing to redraw, a change to show, the match starting, or the
/// session ended with a reason.
pub enum Polled {
    Quiet,
    Changed,
    Started(Box<Sim>),
    Failed(String),
}

impl Net {
    pub fn poll(&mut self) -> Polled {
        match self {
            Net::Idle => Polled::Quiet,
            Net::Browsing(d) => {
                if d.poll() {
                    Polled::Changed
                } else {
                    Polled::Quiet
                }
            }
            Net::Hosting(h) => h.poll(),
            Net::Joined(g) => g.poll(),
            Net::Returning(r) => r.poll(),
        }
    }
}

/// An open game in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub at: wire::Listed,
    /// Same protocol and build as this one: only these can be joined.
    pub compatible: bool,
}

/// The lobby page's game list: asks the server every `ASK_EVERY`.
pub struct Discovery {
    server: wire::Games,
    asked: Option<Instant>,
    /// The server has answered at least once.
    pub answered: bool,
    /// Why the last question got no answer.
    pub trouble: Option<String>,
    pub games: Vec<Found>,
}

impl Discovery {
    pub fn new() -> Discovery {
        Discovery { server: wire::Games, asked: None, answered: false, trouble: None, games: Vec::new() }
    }

    /// Asks again when due and takes in the answer; whether there is something new to show.
    pub fn poll(&mut self) -> bool {
        let now = Instant::now();
        if self.asked.is_none_or(|t| now - t >= ASK_EVERY) {
            self.asked = Some(now);
            self.server.ask();
        }
        let Some(answer) = self.server.poll() else { return false };
        let before = (self.answered, self.trouble.clone(), self.games.clone());
        self.answered = true;
        match answer {
            Ok(list) => {
                let own = build();
                self.trouble = None;
                self.games = list.into_iter().map(|at| Found { compatible: at.build == own, at }).collect();
            }
            // The games known stay on the page.
            Err(e) => self.trouble = Some(e),
        }
        before != (self.answered, self.trouble.clone(), self.games.clone())
    }
}

/// What a player picks for their own seat: a faction and, optionally, one of its generals, as
/// Zero Hour's faction list holds each general.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick {
    pub faction: Faction,
    pub general: Option<GeneralId>,
}

impl Pick {
    pub fn plain(faction: Faction) -> Pick {
        Pick { faction, general: None }
    }

    fn player(&self, team: u8) -> PlayerSetup {
        PlayerSetup {
            faction: self.faction,
            starting_credits: g2_sim::defs::START_CREDITS,
            ai: None,
            general: self.general,
            team,
        }
    }
}

/// The game a host offers: map, mode and the host's own seat. Its changes clear the joiner's
/// accept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub map: String,
    pub coop: bool,
    pub seed: u64,
    pub own: Pick,
}

/// The seat a joiner sits in until they pick: the first faction the host doesn't play.
fn joiner_default(host: Faction) -> Pick {
    Pick::plain(Faction::ALL.into_iter().find(|&f| f != host).unwrap_or(Faction::Gla))
}

/// A hosted game, open for one joiner.
pub struct Host {
    link: Link,
    /// What another player joins by, once the server has given one.
    pub code: Option<String>,
    pub name: String,
    offer: Offer,
    map: MapDef,
    /// Bumped on every change to `offer`.
    revision: u32,
    /// The other player is there, and their seat once they sent it.
    here: bool,
    seat: Option<Seat>,
    /// `Hello` sent; waiting for the joiner's `Join`.
    starting: bool,
    /// System lines for the page, newest last, as Generals' chat window shows who came and went.
    pub log: Vec<String>,
}

impl Host {
    /// Opens a room for the game; its code comes with a later `poll`.
    pub fn open(name: String, offer: Offer) -> Result<Host, String> {
        let (map, _) = crate::net::resolve_map(&offer.map)?;
        Ok(Host {
            link: Link::new(Socket::host()),
            code: None,
            name,
            offer,
            map,
            revision: 0,
            here: false,
            seat: None,
            starting: false,
            log: Vec::new(),
        })
    }

    /// Lists the game as it is now.
    fn list(&self) {
        if self.code.is_some() {
            let o = &self.offer;
            self.link.tell(&format!("game\t{}\t{}\t{}\t{}", self.name, o.map, o.coop as u8, build()));
        }
    }

    pub fn offer(&self) -> &Offer {
        &self.offer
    }

    /// Changes the game: the joiner's accept no longer holds, and they see the new offer.
    pub fn change(&mut self, change: impl FnOnce(&mut Offer)) -> Result<(), String> {
        let mut next = self.offer.clone();
        change(&mut next);
        if next == self.offer || self.starting {
            return Ok(());
        }
        if next.map != self.offer.map {
            let (map, _) = crate::net::resolve_map(&next.map)?;
            if map.spawns.len() < 2 {
                return Err(format!("{} has {} starts", next.map, map.spawns.len()));
            }
            self.map = map;
        }
        self.offer = next;
        self.revision += 1;
        self.send_offer();
        self.list();
        Ok(())
    }

    /// The joiner's name and seat, once they sent one.
    pub fn guest(&self) -> Option<&Seat> {
        self.seat.as_ref()
    }

    pub fn has_guest(&self) -> bool {
        self.here
    }

    /// Whether the joiner accepted the game as it stands now.
    pub fn guest_ready(&self) -> bool {
        self.guest().is_some_and(|s| s.ready == Some(self.revision))
    }

    /// The match as offered: host, joiner (as seated, else a default seat) and in co-op the
    /// waves; a replay with no commands, as `Hello` carries it.
    pub fn setup(&self) -> Replay {
        let team = if self.offer.coop { COOP_TEAM } else { 0 };
        let joiner = match self.guest() {
            Some(s) => Pick { faction: s.faction, general: s.general },
            None => joiner_default(self.offer.own.faction),
        };
        let mut players = vec![self.offer.own.player(team), joiner.player(team)];
        if self.offer.coop {
            players.push(crate::net::waves(crate::net::wave_faction([players[0].faction, players[1].faction])));
        }
        Replay {
            map: self.offer.map.clone(),
            map_fingerprint: self.map.fingerprint(),
            seed: self.offer.seed,
            players,
            length_ticks: 0,
            commands: Vec::new(),
            hashes: Vec::new(),
            mission: None,
        }
    }

    /// Starts the match, once the joiner accepted it: they get `Hello`, and the match begins
    /// here when their `Join` arrives (`poll`).
    pub fn start(&mut self) -> Result<(), String> {
        if !self.guest_ready() {
            return Err("the other player hasn't accepted the game yet".into());
        }
        let setup = self.setup();
        crate::net::check_shape(&setup)?;
        self.link.send(&Message::Hello { protocol: PROTOCOL, build: build_id(g2_rules::rules()), setup });
        self.starting = true;
        Ok(())
    }

    fn send_offer(&self) {
        if self.here {
            self.link.send(&Message::Lobby {
                protocol: PROTOCOL,
                build: build_id(g2_rules::rules()),
                setup: self.setup(),
                revision: self.revision,
                name: self.name.clone(),
            });
        }
    }

    fn poll(&mut self) -> Polled {
        let mut changed = false;
        loop {
            match self.link.poll() {
                Ok(None) => break,
                Ok(Some(Heard::Code(code))) => {
                    self.code = Some(code);
                    self.list();
                }
                Ok(Some(Heard::Peer)) => {
                    self.here = true;
                    self.send_offer();
                }
                Ok(Some(Heard::Gone(why))) => self.lose(why),
                Ok(Some(Heard::Lost | Heard::Away | Heard::Back(_))) => {}
                Ok(Some(Heard::Message(Message::Seat(mut s)))) => {
                    s.name = s.name.chars().filter(|c| !c.is_control()).take(NAME_LENGTH).collect();
                    let before = self.seat.replace(s.clone());
                    if let Err(e) = self.setup().check(&self.map, g2_rules::rules()) {
                        // A seat this build can't play (a mod's general): the old one stays.
                        self.seat = before;
                        self.log.push(format!("{} picked a seat this game can't use: {e}", s.name));
                    } else if before.as_ref().is_none_or(|b| b.name != s.name) {
                        self.log.push(format!("{} joined.", s.name));
                    }
                }
                Ok(Some(Heard::Message(Message::Join { protocol, build }))) if self.starting => {
                    if protocol != PROTOCOL || build != build_id(g2_rules::rules()) {
                        self.lose("the other player runs a different game version".into());
                        return Polled::Changed;
                    }
                    self.link.tell("started");
                    return match crate::net::match_sim(&self.setup(), PlayerId(0)) {
                        Ok(mut sim) => {
                            // The room goes with the match; this one, never opened, is dropped.
                            let link = std::mem::replace(&mut self.link, Link::closed());
                            sim.online = Some(Online::new(link, PlayerId(0), PlayerId(1)));
                            Polled::Started(Box::new(sim))
                        }
                        Err(e) => Polled::Failed(e),
                    };
                }
                Ok(Some(Heard::Message(m))) => self.lose(format!("the other player sent {m:?} in the lobby")),
                Err(e) => return Polled::Failed(e),
            }
            changed = true;
        }
        if changed { Polled::Changed } else { Polled::Quiet }
    }

    /// The joiner is gone, or has to go; the game stays open for the next one.
    fn lose(&mut self, why: String) {
        self.link.tell("kick");
        (self.here, self.seat, self.starting) = (false, None, false);
        self.log.push(format!("{why}."));
    }
}

/// The offer as a joiner last received it.
#[derive(Clone, Debug)]
pub struct Offered {
    pub setup: Replay,
    pub revision: u32,
    pub host: String,
}

/// Seated in someone else's game.
pub struct Guest {
    pub code: String,
    link: Link,
    pub offered: Option<Offered>,
    pub seat: Seat,
}

impl Guest {
    /// Joins the game with `code`; what comes of it comes with later polls.
    pub fn connect(code: &str, name: String, pick: Pick) -> Guest {
        let seat = Seat { name, faction: pick.faction, general: pick.general, ready: None };
        Guest { code: code.to_owned(), link: Link::new(Socket::join(code)), offered: None, seat }
    }

    /// Whether the offer as it stands is accepted.
    pub fn ready(&self) -> bool {
        self.offered.as_ref().is_some_and(|o| self.seat.ready == Some(o.revision))
    }

    /// Accepts the offer as it stands, or takes the accept back.
    pub fn toggle_ready(&mut self) {
        self.seat.ready = match (&self.offered, self.ready()) {
            (Some(o), false) => Some(o.revision),
            _ => None,
        };
        self.send_seat();
    }

    /// A new seat: the accept goes with it, as in Generals.
    pub fn pick(&mut self, pick: Pick) {
        self.seat = Seat { faction: pick.faction, general: pick.general, ready: None, ..self.seat.clone() };
        self.send_seat();
    }

    fn send_seat(&self) {
        self.link.send(&Message::Seat(self.seat.clone()));
    }

    fn poll(&mut self) -> Polled {
        let mut changed = false;
        loop {
            match self.link.poll() {
                Ok(None) => break,
                Ok(Some(Heard::Peer)) => self.send_seat(),
                Ok(Some(Heard::Gone(why))) => return Polled::Failed(why.replace("the other player", "the host")),
                Ok(Some(Heard::Code(_) | Heard::Lost | Heard::Away | Heard::Back(_))) => {}
                Ok(Some(Heard::Message(Message::Lobby { protocol, build, setup, revision, name }))) => {
                    if protocol != PROTOCOL || build != build_id(g2_rules::rules()) {
                        return Polled::Failed("the host runs a different game version".into());
                    }
                    if let Err(e) = crate::net::check_shape(&setup) {
                        return Polled::Failed(e);
                    }
                    self.offered = Some(Offered { setup, revision, host: name.chars().take(NAME_LENGTH).collect() });
                    changed = true;
                }
                Ok(Some(Heard::Message(Message::Hello { protocol, build, setup }))) => {
                    if protocol != PROTOCOL || build != build_id(g2_rules::rules()) {
                        return Polled::Failed("the host runs a different game version".into());
                    }
                    let link = std::mem::replace(&mut self.link, Link::closed());
                    return match crate::net::match_sim(&setup, PlayerId(1)) {
                        Ok(mut sim) => {
                            crate::net::accept(&link);
                            sim.online = Some(Online::new(link, PlayerId(1), PlayerId(0)));
                            Polled::Started(Box::new(sim))
                        }
                        // Closing the link tells the host this machine can't play it.
                        Err(e) => Polled::Failed(e),
                    };
                }
                Ok(Some(Heard::Message(m))) => return Polled::Failed(format!("the host sent {m:?} in the lobby")),
                Err(e) => return Polled::Failed(e),
            }
        }
        if changed { Polled::Changed } else { Polled::Quiet }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(coop: bool) -> Offer {
        Offer { map: "Crater Ridge".into(), coop, seed: 4, own: Pick::plain(Faction::Eu) }
    }

    /// Polls both until `done` holds, as two menus would frame by frame.
    fn until(host: &mut Host, guest: &mut Guest, what: &str, mut done: impl FnMut(&Host, &Guest) -> bool) {
        let started = Instant::now();
        while !done(host, guest) {
            assert!(started.elapsed() < Duration::from_secs(10), "never {what}");
            for p in [host.poll(), guest.poll()] {
                match p {
                    Polled::Quiet | Polled::Changed => {}
                    Polled::Started(_) => panic!("started while waiting for {what}"),
                    Polled::Failed(e) => panic!("while waiting for {what}: {e}"),
                }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// The list shows a hosted game with its map and mode, and whether its seat is free; it
    /// goes when the host does.
    #[test]
    fn a_lobby_finds_a_hosted_game() {
        let mut host = Host::open("Hoster".into(), offer(true)).unwrap();
        host.poll();
        let code = host.code.clone().expect("a code");
        let mut d = Discovery::new();
        let mut look = || {
            d.poll();
            d.games.iter().find(|g| g.at.code == code).cloned()
        };
        let g = look().expect("listed");
        assert_eq!(
            (g.at.name.as_str(), g.at.map.as_str(), g.at.coop, g.at.open, g.compatible),
            ("Hoster", "Crater Ridge", true, true, true)
        );
        let guest = Guest::connect(&code, "Joiner".into(), Pick::plain(Faction::Apa));
        assert!(!look().expect("still listed").at.open, "its seat is taken");
        drop(guest);
        assert!(look().expect("still listed").at.open, "and free again");
        drop(host);
        assert_eq!(look(), None);
    }

    /// Codes no game has, and games with both seats taken, end the attempt with a reason; a
    /// joiner who leaves frees the seat for the next, and a host who leaves ends the joiner's.
    #[test]
    fn seats_are_refused_freed_and_closed() {
        let failed = |g: &mut Guest| match g.poll() {
            Polled::Failed(why) => why,
            _ => panic!("not refused"),
        };
        let mut host = Host::open("Hoster".into(), offer(false)).unwrap();
        host.poll();
        let code = host.code.clone().unwrap();
        let join = |code: &str, name: &str| Guest::connect(code, name.into(), Pick::plain(Faction::Apa));
        assert_eq!(failed(&mut join("NONE1", "Lost")), "no such game");
        let mut first = join(&code, "First");
        until(&mut host, &mut first, "seated", |h, _| h.guest().is_some());
        assert_eq!(failed(&mut join(&code, "Late")), "that game is full");
        drop(first);
        host.poll();
        assert!(!host.has_guest() && host.guest().is_none());
        let mut second = join(&code, "Second");
        until(&mut host, &mut second, "seated", |h, g| h.guest().is_some() && g.offered.is_some());
        assert_eq!(host.guest().unwrap().name, "Second");
        drop(host);
        assert_eq!(failed(&mut second), "the host left");
    }

    /// The host's change clears the joiner's accept; the joiner's pick reaches the host's
    /// match; only an accepted game starts, and then both sides hold the same co-op match.
    #[test]
    fn accepting_and_starting_a_coop_game() {
        let mut host = Host::open("Hoster".into(), offer(false)).unwrap();
        host.poll();
        let mut guest = Guest::connect(host.code.as_ref().unwrap(), "Joiner".into(), Pick::plain(Faction::Apa));
        until(&mut host, &mut guest, "seated", |h, g| h.guest().is_some() && g.offered.is_some());
        assert_eq!(host.setup().players[1].faction, Faction::Apa);
        assert!(host.start().is_err(), "not accepted yet");
        guest.toggle_ready();
        until(&mut host, &mut guest, "accepted", |h, _| h.guest_ready());
        host.change(|o| o.coop = true).unwrap();
        until(&mut host, &mut guest, "the new offer", |_, g| g.offered.as_ref().is_some_and(|o| o.revision == 1));
        assert!(!host.guest_ready() && !guest.ready(), "the change cleared the accept");
        guest.toggle_ready();
        until(&mut host, &mut guest, "accepted again", |h, _| h.guest_ready());
        host.start().unwrap();
        let (mut a, mut b) = (None, None);
        let started = Instant::now();
        while a.is_none() || b.is_none() {
            assert!(started.elapsed() < Duration::from_secs(10), "never started");
            if let Polled::Started(s) = guest.poll() {
                b = Some(s);
            }
            if let Polled::Started(s) = host.poll() {
                a = Some(s);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let (a, b) = (a.unwrap(), b.unwrap());
        assert_eq!(a.setup.players, b.setup.players);
        assert_eq!(a.setup.players.len(), 3);
        assert_eq!((a.local, b.local), (PlayerId(0), PlayerId(1)));
        assert!(a.world.allied(PlayerId(0), PlayerId(1)) && !a.world.allied(PlayerId(0), PlayerId(2)));
        assert_eq!(a.world.state_hash(), b.world.state_hash());
    }
}
