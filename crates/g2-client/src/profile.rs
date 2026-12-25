//! The player's progress: the campaign's missions won, by difficulty.
//!
//! Saved as plain text at `$G2_PROFILE`, else `profile` in the game's data folder
//! (`g2_frostbite::import::data_dir`: `~/.local/share/generals2` on Linux), as one line:
//! `missions <key>:<difficulty>,..` (a key alone, as older profiles saved it, is a win on
//! Normal). Other lines, such as the `general ..` ones of versions before 0.18, are ignored.

use std::path::PathBuf;

use bevy::prelude::*;
use g2_sim::defs::Rules;
use g2_sim::mission::Difficulty;

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    /// Missions won, by `Mission::key` and difficulty, in the order they were first won.
    pub missions: Vec<(String, Difficulty)>,
    /// Where it is saved; `None` keeps it in memory only (tests).
    pub path: Option<PathBuf>,
}

impl Profile {
    /// The default save location.
    pub fn default_path() -> Option<PathBuf> {
        if let Some(p) = std::env::var_os("G2_PROFILE") {
            return Some(PathBuf::from(p));
        }
        Some(g2_frostbite::import::data_dir()?.join("profile"))
    }

    /// Reads the profile at `path`; a missing file is an empty profile. Lines that don't parse,
    /// or name a mission `rules` don't have, are dropped, so an old file never breaks the game.
    pub fn load(path: Option<PathBuf>, rules: &Rules) -> Profile {
        let text = path.as_ref().and_then(|p| crate::platform::read_to_string(p).ok()).unwrap_or_default();
        let mut p = Profile { missions: Vec::new(), path };
        for e in text.lines().filter_map(|l| l.strip_prefix("missions ")).flat_map(|l| l.split(',')) {
            let (key, d) = match e.split_once(':') {
                Some((k, d)) => (k, Difficulty::from_name(d)),
                None => (e, Some(Difficulty::Normal)),
            };
            if let Some(d) = d.filter(|_| rules.find_mission(key).is_some()) {
                p.win(key, d);
            }
        }
        p
    }

    /// Writes the profile; errors are reported and ignored (progress is not worth a crash).
    pub fn save(&self) {
        let Some(path) = &self.path else { return };
        let entries: Vec<String> =
            self.missions.iter().map(|(k, d)| format!("{k}:{}", d.name().to_lowercase())).collect();
        let out = if entries.is_empty() { String::new() } else { format!("missions {}\n", entries.join(",")) };
        if let Err(e) = crate::platform::write(path, out.as_bytes()) {
            eprintln!("profile: can't save {}: {e}", path.display());
        }
    }

    /// Whether the mission with `key` has been won, at any difficulty.
    pub fn won(&self, key: &str) -> bool {
        self.missions.iter().any(|(k, _)| k == key)
    }

    /// Whether the mission with `key` has been won at `d`.
    pub fn won_at(&self, key: &str, d: Difficulty) -> bool {
        self.missions.iter().any(|(k, w)| k == key && *w == d)
    }

    /// Records a win of the mission with `key` at `d`; winning it again there changes nothing.
    pub fn win(&mut self, key: &str, d: Difficulty) {
        if !self.won_at(key, d) {
            self.missions.push((key.to_owned(), d));
        }
    }

    /// Missions are played in order: the first, and each one after a mission won (at any
    /// difficulty).
    pub fn unlocked(&self, rules: &Rules, i: usize) -> bool {
        i == 0 || rules.missions.get(i - 1).is_some_and(|m| self.won(m.key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> &'static Rules {
        g2_rules::rules()
    }

    /// Missions won are saved by key and difficulty and read back; a key alone (an older
    /// profile) is a win on Normal; unknown keys and difficulties are dropped; each mission
    /// opens once the one before it is won, at any difficulty.
    #[test]
    fn missions_won_round_trip_and_unlock_in_order() {
        let dir = std::env::temp_dir().join(format!("g2-profile-missions-{}", std::process::id()));
        let path = dir.join("profile");
        let keys: Vec<&str> = rules().missions.iter().map(|m| m.key).collect();
        let mut p = Profile { path: Some(path.clone()), ..Default::default() };
        assert!(p.unlocked(rules(), 0) && !p.unlocked(rules(), 1));
        p.win(keys[0], Difficulty::Hard);
        p.win(keys[0], Difficulty::Hard);
        p.win(keys[0], Difficulty::Easy);
        assert_eq!(p.missions, [(keys[0].to_owned(), Difficulty::Hard), (keys[0].to_owned(), Difficulty::Easy)]);
        assert!(p.won_at(keys[0], Difficulty::Hard) && !p.won_at(keys[0], Difficulty::Normal));
        assert!(p.unlocked(rules(), 1) && !p.unlocked(rules(), 2));
        p.save();
        assert_eq!(Profile::load(Some(path.clone()), rules()), p);
        std::fs::write(
            &path,
            format!(
                "general Nobody xp 5 rank 2 bought 1 slotted 1\nmissions nowhere,{},{}:brutal,{}:hard\n",
                keys[1], keys[2], keys[3]
            ),
        )
        .unwrap();
        let q = Profile::load(Some(path), rules()).missions;
        assert_eq!(q, [(keys[1].to_owned(), Difficulty::Normal), (keys[3].to_owned(), Difficulty::Hard)]);
        let _ = std::fs::remove_dir_all(dir);
    }
}
