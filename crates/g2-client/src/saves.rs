//! Saved games and replays on disk, and bringing one back.
//!
//! The sim is deterministic, so a saved game is its replay so far (`g2_sim::replay`: the setup,
//! the player's orders and a state hash a second): loading plays it through again at full
//! speed, tens of thousands of ticks a second, on a thread of its own, and checks every hash on
//! the way. A save made by a version whose rules or sim differ is caught there and refused,
//! never continued as another match. A few minutes of play are a few kilobytes.
//!
//! In the game's data folder (`g2_frostbite::import::data_dir`), or under `$G2_SAVES`:
//! - `saves/*.g2sv`: `G2SV`, one byte for the fog setting, then the replay. `autosave.g2sv` is
//!   written every `AUTOSAVE_TICKS` of a match and when one is left unfinished.
//! - `replays/*.g2rp`: every finished match, the newest `KEEP_REPLAYS`; plain replay files, so
//!   `g2-tools verify` reads them too.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use g2_sim::{PlayerId, Replay, TICKS_PER_SECOND};

use crate::sim::{Playback, Sim};

const MAGIC: &[u8; 4] = b"G2SV";
const AUTOSAVE: &str = "autosave.g2sv";
/// Match time between autosaves: two minutes.
pub const AUTOSAVE_TICKS: u32 = 2 * 60 * TICKS_PER_SECOND;
/// Finished matches kept as replays; the oldest beyond them go.
const KEEP_REPLAYS: usize = 30;

/// The two lists the files page shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind {
    #[default]
    Save,
    Replay,
}

impl Kind {
    fn folder(self) -> &'static str {
        match self {
            Kind::Save => "saves",
            Kind::Replay => "replays",
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Kind::Save => "g2sv",
            Kind::Replay => "g2rp",
        }
    }
}

/// Where saves and replays go; `None` writes and lists nothing (tests, headless runs).
#[derive(Resource, Default, Clone)]
pub struct Library(pub Option<PathBuf>);

/// One file of a list, as the files page shows it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub auto: bool,
    pub replay_of: Summary,
    pub modified: SystemTime,
}

/// What a file holds, read from its replay without playing it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Summary {
    pub map: String,
    pub mission: Option<(g2_sim::MissionId, g2_sim::mission::Difficulty)>,
    pub sides: Vec<g2_sim::Faction>,
    pub ticks: u32,
}

impl Library {
    /// The folder saves are kept in for a real game.
    pub fn at_home() -> Library {
        Library(std::env::var_os("G2_SAVES").map(PathBuf::from).or_else(g2_frostbite::import::data_dir))
    }

    fn folder(&self, kind: Kind) -> Option<PathBuf> {
        self.0.as_ref().map(|d| d.join(kind.folder()))
    }

    /// Saves the match under a new name; `auto` overwrites the one autosave instead.
    pub fn save(&self, sim: &Sim, auto: bool) -> Result<(), String> {
        let folder = self.folder(Kind::Save).ok_or("no folder to save in")?;
        let mut bytes = MAGIC.to_vec();
        bytes.push(sim.fog as u8);
        bytes.extend(sim.world.replay(&sim.setup).encode());
        let path = if auto { folder.join(AUTOSAVE) } else { fresh(&folder, "save", Kind::Save) };
        write(&path, &bytes)
    }

    /// Keeps the finished match as a replay and drops the oldest beyond `KEEP_REPLAYS`.
    pub fn keep_replay(&self, sim: &Sim) -> Result<(), String> {
        let Some(folder) = self.folder(Kind::Replay) else { return Ok(()) };
        write(&fresh(&folder, "match", Kind::Replay), &sim.world.replay(&sim.setup).encode())?;
        // Only the game's own files: one the player put there or renamed is theirs to keep.
        let mut own: Vec<PathBuf> = files(&folder, Kind::Replay)
            .into_iter()
            .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("match-")))
            .collect();
        own.sort_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH));
        for old in &own[..own.len().saturating_sub(KEEP_REPLAYS)] {
            let _ = std::fs::remove_file(old);
        }
        Ok(())
    }

    /// The files of `kind`, newest first. One that can't be read is left out.
    pub fn list(&self, kind: Kind) -> Vec<Entry> {
        let Some(folder) = self.folder(kind) else { return Vec::new() };
        let mut out: Vec<Entry> = files(&folder, kind)
            .into_iter()
            .filter_map(|path| {
                let (r, _) = read(&path).ok()?;
                let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok()?;
                let auto = path.file_name().is_some_and(|n| n == AUTOSAVE);
                let sides = r.players.iter().map(|p| p.faction).collect();
                let replay_of = Summary { map: r.map, mission: r.mission, sides, ticks: r.length_ticks };
                Some(Entry { path, auto, replay_of, modified })
            })
            .collect();
        out.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| b.path.cmp(&a.path)));
        out
    }
}

fn files(folder: &Path, kind: Kind) -> Vec<PathBuf> {
    let Ok(dir) = std::fs::read_dir(folder) else { return Vec::new() };
    dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == kind.extension())).collect()
}

/// A name not taken yet: the second it is saved, then a count.
fn fresh(folder: &Path, stem: &str, kind: Kind) -> PathBuf {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    (0..)
        .map(|n| {
            let count = if n == 0 { String::new() } else { format!("-{n}") };
            folder.join(format!("{stem}-{secs}{count}.{}", kind.extension()))
        })
        .find(|p| !p.exists())
        .expect("some name is free")
}

/// Writes beside the target and renames over it, so a crash or a full disk mid-write never
/// leaves a broken save where a good one was.
fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("can't write {}: {e}", path.display());
    std::fs::create_dir_all(path.parent().expect("a folder")).map_err(fail)?;
    let part = path.with_extension("part");
    std::fs::write(&part, bytes).map_err(fail)?;
    std::fs::rename(&part, path).map_err(fail)
}

/// Reads a saved game or a replay: the replay and the fog setting (on, for a replay).
fn read(path: &Path) -> Result<(Replay, bool), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
    let (fog, replay) = match bytes.strip_prefix(MAGIC) {
        Some([fog, rest @ ..]) => (*fog != 0, rest),
        _ => (true, &bytes[..]),
    };
    let replay = Replay::decode(replay).map_err(|e| match e {
        g2_sim::replay::DecodeError::UnsupportedVersion(_) => "It was made by a newer version of the game.".to_owned(),
        e => format!("The file is damaged ({e:?})."),
    })?;
    Ok((replay, fog))
}

/// The match of `replay` at its first tick, seen by its first human player.
fn begin(replay: &Replay) -> Result<Sim, String> {
    let (map, source) = crate::net::resolve_map(&replay.map)?;
    replay.check(&map, g2_rules::rules())?;
    let setup = g2_sim::MatchSetup { map, seed: replay.seed, players: replay.players.clone() };
    let mut sim = Sim::start(setup, source, replay.mission);
    sim.local = PlayerId(replay.players.iter().position(|p| p.ai.is_none()).unwrap_or(0) as u8);
    for c in &replay.commands {
        sim.world.schedule(c.clone());
    }
    Ok(sim)
}

/// The replay at `path`, ready to be watched from its start.
pub fn watch(path: &Path) -> Result<Sim, String> {
    let (replay, _) = read(path)?;
    let mut sim = begin(&replay)?;
    sim.fog = false;
    sim.playback = Some(Playback { length: replay.length_ticks, hashes: replay.hashes, strayed: false });
    Ok(sim)
}

/// The saved game at `path`, played up to where it was saved. `progress` counts percent.
pub fn load(path: &Path, progress: &AtomicU32) -> Result<Sim, String> {
    let (replay, fog) = read(path)?;
    let mut sim = begin(&replay)?;
    sim.fog = fog;
    let end = replay.length_ticks;
    while sim.world.tick() < end {
        sim.world.step();
        if strayed(&sim.world, &replay.hashes) {
            return Err("It was saved by another version of the game, whose rules differ.".to_owned());
        }
        progress.store((sim.world.tick() as u64 * 100 / end as u64) as u32, Ordering::Relaxed);
    }
    Ok(sim)
}

/// Whether the hash `world` last took differs from the one recorded at that tick.
pub fn strayed(world: &g2_sim::World, hashes: &[(u32, u64)]) -> bool {
    let Some((tick, hash)) = world.last_checkpoint() else { return false };
    hashes.binary_search_by_key(&tick, |h| h.0).is_ok_and(|i| hashes[i].1 != hash)
}

/// A saved game on its way back, played through on a thread of its own.
#[derive(Resource)]
pub struct Loading {
    progress: Arc<AtomicU32>,
    done: Mutex<mpsc::Receiver<Result<Sim, String>>>,
}

impl Loading {
    pub fn start(path: PathBuf) -> Loading {
        let progress = Arc::new(AtomicU32::new(0));
        let (tx, rx) = mpsc::channel();
        let p = progress.clone();
        std::thread::spawn(move || {
            let _ = tx.send(load(&path, &p));
        });
        Loading { progress, done: Mutex::new(rx) }
    }

    pub fn percent(&self) -> u32 {
        self.progress.load(Ordering::Relaxed)
    }

    /// The match, once it is there.
    pub fn poll(&self) -> Option<Result<Sim, String>> {
        match self.done.lock().unwrap().try_recv() {
            Ok(r) => Some(r),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err("The game could not be loaded.".to_owned())),
        }
    }
}

/// Whether the running match is one to save: the player's own, on this machine, undecided.
pub fn savable(sim: &Sim) -> bool {
    sim.online.is_none()
        && sim.playback.is_none()
        && !sim.world.is_ai(sim.local)
        && sim.world.winner().is_none()
        && sim.world.tick() > 0
}

/// Writes the autosave every `AUTOSAVE_TICKS` of a match.
pub fn autosave(
    sim: Res<Sim>,
    library: Res<Library>,
    mut last: Local<(u64, u32)>,
    epoch: Res<crate::menu::MatchEpoch>,
) {
    let tick = sim.world.tick();
    if last.0 != epoch.0 {
        *last = (epoch.0, tick);
    }
    if tick < last.1 + AUTOSAVE_TICKS || library.0.is_none() || !savable(&sim) {
        return;
    }
    last.1 = tick;
    if let Err(e) = library.save(&sim, true) {
        error!("autosave: {e}");
    }
}

/// Leaving the game mid-match (closing the window, Ctrl-C) keeps it as the autosave.
pub fn autosave_on_exit(
    mut exits: MessageReader<AppExit>,
    sim: Res<Sim>,
    library: Res<Library>,
    ui: Res<crate::menu::Ui>,
) {
    if exits.read().next().is_some() && ui.screen == crate::menu::Screen::Match {
        leave(&sim, &library);
    }
}

/// Keeps an unfinished match that is being left as the autosave.
pub fn leave(sim: &Sim, library: &Library) {
    if library.0.is_some()
        && savable(sim)
        && let Err(e) = library.save(sim, true)
    {
        error!("autosave: {e}");
    }
}

/// "just now", "12 min ago", "3 h ago", "5 days ago".
pub fn ago(t: SystemTime) -> String {
    let s = t.elapsed().map_or(0, |d| d.as_secs());
    match s {
        ..60 => "just now".to_owned(),
        60..3_600 => format!("{} min ago", s / 60),
        3_600..86_400 => format!("{} h ago", s / 3_600),
        86_400..172_800 => "yesterday".to_owned(),
        _ => format!("{} days ago", s / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use g2_sim::{CommandKind, Faction, Vec2};

    fn library(name: &str) -> Library {
        let dir = std::env::temp_dir().join(format!("g2-saves-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Library(Some(dir))
    }

    /// A match against the AI with an order from the player, `ticks` in.
    fn played(ticks: u32) -> Sim {
        let mut sim = Sim::new(g2_rules::crater_ridge(), None, 7, Sim::players([Faction::Eu, Faction::Gla], false));
        for t in 0..ticks {
            if t == 40 {
                let dozer = sim.world.entities().find(|e| e.def == g2_rules::ids::EU_DOZER).unwrap().id;
                sim.order(CommandKind::Move { units: vec![dozer], target: Vec2::from_int(120, 120) });
            }
            sim.world.step();
        }
        sim
    }

    /// A loaded game is the saved one, tick, state and fog, and plays on exactly as the
    /// original does; saved again it still holds every order.
    #[test]
    fn a_saved_game_comes_back_as_it_was_and_plays_on() {
        let lib = library("round");
        let mut sim = played(3_000);
        sim.fog = false;
        lib.save(&sim, false).unwrap();
        let list = lib.list(Kind::Save);
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].auto, list[0].replay_of.ticks), (false, 3_000));
        let progress = AtomicU32::new(0);
        let mut back = load(&list[0].path, &progress).unwrap();
        assert_eq!(progress.load(Ordering::Relaxed), 100);
        assert_eq!((back.world.tick(), back.world.state_hash(), back.fog), (3_000, sim.world.state_hash(), false));
        for _ in 0..900 {
            sim.world.step();
            back.world.step();
        }
        assert_eq!(back.world.state_hash(), sim.world.state_hash());
        assert_eq!(back.world.replay(&back.setup), sim.world.replay(&sim.setup));
        std::fs::remove_dir_all(lib.0.unwrap()).unwrap();
    }

    /// A save whose recorded state this sim doesn't reach (another version's) is refused, and
    /// so is a broken file, which the list also leaves out.
    #[test]
    fn a_save_of_another_version_is_refused() {
        let lib = library("other");
        let sim = played(300);
        let mut r = sim.world.replay(&sim.setup);
        r.hashes[5].1 ^= 1;
        let folder = lib.folder(Kind::Save).unwrap();
        let path = folder.join("old.g2sv");
        write(&path, &[&MAGIC[..], &[1], &r.encode()].concat()).unwrap();
        assert!(load(&path, &AtomicU32::new(0)).err().unwrap().contains("another version"));
        write(&folder.join("broken.g2sv"), b"G2SV\x01nonsense").unwrap();
        assert!(load(&folder.join("broken.g2sv"), &AtomicU32::new(0)).is_err());
        assert_eq!(lib.list(Kind::Save).len(), 1);
        std::fs::remove_dir_all(lib.0.unwrap()).unwrap();
    }

    /// The one autosave is overwritten, saves by hand pile up, and only the newest
    /// `KEEP_REPLAYS` matches are kept, the player's own files among them untouched.
    #[test]
    fn autosaves_replace_and_replays_are_pruned() {
        let lib = library("prune");
        let sim = played(60);
        for _ in 0..2 {
            lib.save(&sim, true).unwrap();
            lib.save(&sim, false).unwrap();
        }
        assert_eq!(lib.list(Kind::Save).iter().filter(|e| e.auto).count(), 1);
        assert_eq!(lib.list(Kind::Save).len(), 3);
        let mine = lib.folder(Kind::Replay).unwrap().join("my best.g2rp");
        write(&mine, &sim.world.replay(&sim.setup).encode()).unwrap();
        for _ in 0..KEEP_REPLAYS + 3 {
            lib.keep_replay(&sim).unwrap();
        }
        assert_eq!(lib.list(Kind::Replay).len(), KEEP_REPLAYS + 1);
        assert!(mine.exists());
        std::fs::remove_dir_all(lib.0.unwrap()).unwrap();
    }

    /// A replay is watched from its start, with every order, seen whole, and reaches the same
    /// end; the watcher's own orders do nothing.
    #[test]
    fn a_replay_plays_the_match_again() {
        let lib = library("watch");
        let sim = played(900);
        lib.keep_replay(&sim).unwrap();
        let mut again = watch(&lib.list(Kind::Replay)[0].path).unwrap();
        assert_eq!((again.world.tick(), again.fog), (0, false));
        again.order(CommandKind::Surrender);
        while again.world.tick() < 900 {
            again.world.step();
            assert!(!strayed(&again.world, &again.playback.as_ref().unwrap().hashes));
        }
        assert_eq!(again.world.state_hash(), sim.world.state_hash());
        std::fs::remove_dir_all(lib.0.unwrap()).unwrap();
    }
}
