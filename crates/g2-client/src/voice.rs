//! What the announcers and the units say: `voice/lines.toml`, spoken by text-to-speech models
//! and packed by `scripts/make-voices.py` (which describes the file). A browser fetches the
//! pack once the game runs, so the start doesn't wait for it; until then, or without it,
//! warnings are tones and units are silent. A line is decoded when it is said. The recorded
//! effects (`audio.rs`) come in a pack of the same kind.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};

use bevy::prelude::*;
use g2_sim::Faction;
use lewton::audio::{PreviousWindowRight, read_audio_packet_generic};
use lewton::header::{IdentHeader, SetupHeader, read_header_ident, read_header_setup};

use crate::alerts::Kind;
use crate::alpha::Response;
use crate::audio::Sound;

/// One line's Vorbis packets, and its length in samples.
struct Line {
    packets: Vec<Range<usize>>,
    frames: usize,
}

/// The opened pack.
#[derive(Resource)]
pub struct Lines {
    ident: IdentHeader,
    setup: SetupHeader,
    rate: u32,
    lines: BTreeMap<String, Vec<Line>>,
    data: Vec<u8>,
}

/// Reads little-endian fields one after another.
struct Fields<'a>(&'a [u8], usize);

impl Fields<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let bytes = self.0.get(self.1..self.1.checked_add(n)?)?;
        self.1 += n;
        Some(bytes)
    }

    fn u8(&mut self) -> Option<usize> {
        self.take(1).map(|b| b[0].into())
    }

    fn u16(&mut self) -> Option<usize> {
        self.take(2).map(|b| u16::from_le_bytes([b[0], b[1]]).into())
    }

    fn u32(&mut self) -> Option<usize> {
        self.take(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    }
}

impl Lines {
    pub fn open(data: Vec<u8>) -> Option<Lines> {
        let mut f = Fields(&data, 0);
        if f.take(8)? != b"G2VOICE1" {
            return None;
        }
        let rate = f.u32()? as u32;
        let size = f.u32()?;
        let ident = read_header_ident(f.take(size)?).ok()?;
        // The comment.
        let size = f.u32()?;
        f.take(size)?;
        let size = f.u32()?;
        let blocks = (ident.blocksize_0, ident.blocksize_1);
        let setup = read_header_setup(f.take(size)?, ident.audio_channels, blocks).ok()?;
        let mut lines: BTreeMap<String, Vec<Line>> = BTreeMap::new();
        let mut sizes = Vec::new();
        for _ in 0..f.u32()? {
            let n = f.u8()?;
            let key = std::str::from_utf8(f.take(n)?).ok()?.to_owned();
            let frames = f.u32()?;
            let n = f.u16()?;
            let packets: Option<Vec<usize>> = (0..n).map(|_| f.u16()).collect();
            sizes.push((key, frames, packets?));
        }
        let mut at = f.1;
        for (key, frames, packets) in sizes {
            let packets = packets
                .into_iter()
                .map(|n| {
                    at += n;
                    at - n..at
                })
                .collect();
            lines.entry(key).or_default().push(Line { packets, frames });
        }
        (at == data.len()).then_some(Lines { ident, setup, rate, lines, data })
    }

    /// How many lines there are under `key`.
    pub fn count(&self, key: &str) -> usize {
        self.lines.get(key).map_or(0, Vec::len)
    }

    /// The line under `key`, the `turn`th of those there are.
    pub fn say(&self, key: &str, turn: usize) -> Option<Sound> {
        let lines = self.lines.get(key)?;
        let line = &lines[turn % lines.len()];
        let mut window = PreviousWindowRight::new();
        let mut samples = Vec::with_capacity(line.frames);
        for p in &line.packets {
            let packet = &self.data[p.clone()];
            let part: Vec<Vec<f32>> = read_audio_packet_generic(&self.ident, &self.setup, packet, &mut window).ok()?;
            samples.extend_from_slice(part.first()?);
        }
        // The last packet is filled up with silence.
        samples.truncate(line.frames);
        Some(Sound::new(samples.into(), 1, self.rate))
    }

    /// What the unit called `def` answers with; a general's own version speaks as the unit it
    /// stands in for.
    pub fn unit(&self, def: &str, r: Response, turn: usize) -> Option<Sound> {
        self.say(&format!("{}/{}", crate::alpha::stands_for(def), r.suffix()), turn)
    }

    pub fn announcer(&self, side: Faction, kind: Kind) -> Option<Sound> {
        self.say(&format!("{}/{}", side_key(side), kind.key()), 0)
    }
}

pub fn side_key(side: Faction) -> &'static str {
    match side {
        Faction::Eu => "eu",
        Faction::Apa => "apa",
        Faction::Gla => "gla",
    }
}

/// The player's own sound for `key`, which is named like the lines here (`web/sounds.js`).
pub fn own(key: &str, turn: usize) -> Option<Sound> {
    let bytes = crate::platform::own_sound(key, turn)?;
    crate::alpha::read_wav(&bytes).map_err(|e| warn!("{key}: {e}")).ok().map(crate::alpha::Wav::into_sound)
}

/// The pack on its way.
#[derive(Resource)]
pub struct Coming(Mutex<Receiver<Vec<u8>>>);

pub fn fetch(mut commands: Commands) {
    let (tx, rx) = channel();
    crate::platform::pack(crate::platform::Pack::Voices, move |bytes| {
        let _ = tx.send(bytes);
    });
    commands.insert_resource(Coming(Mutex::new(rx)));
}

pub fn take(mut commands: Commands, coming: Option<Res<Coming>>) {
    let Some(bytes) = coming.and_then(|c| c.0.lock().unwrap().try_recv().ok()) else { return };
    match Lines::open(bytes) {
        Some(lines) => commands.insert_resource(lines),
        None => warn!("the voices can't be read"),
    }
    commands.remove_resource::<Coming>();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack() -> Lines {
        Lines::open(include_bytes!("../voice/lines.pack").to_vec()).expect("the pack opens")
    }

    /// Every unit a player can train has a line for each occasion and every side's announcer one for each
    /// kind of news; all decode to speech: audible, short, unclipped, silent at both ends. If this fails after a change to
    /// `lines.toml`, run `scripts/make-voices.py`.
    #[test]
    fn everyone_has_something_to_say() {
        let lines = pack();
        let mut spoken = Vec::new();
        let r = g2_rules::rules();
        for def in r.defs.iter().filter(|d| d.is_unit() && d.cost.credits > 0) {
            for answer in Response::ALL {
                let s = lines.unit(def.name, answer, 0);
                spoken.push((format!("{} {answer:?}", def.name), s));
            }
        }
        for side in Faction::ALL {
            for kind in Kind::ALL {
                spoken.push((format!("{side:?} {kind:?}"), lines.announcer(side, kind)));
            }
        }
        for (who, s) in spoken {
            let s = s.unwrap_or_else(|| panic!("{who}: no line"));
            assert!((0.25..4.0).contains(&s.secs()), "{who}: {} s", s.secs());
            let v = s.samples();
            let peak = v.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!((0.2..=1.0).contains(&peak), "{who}: peak {peak}");
            assert!(v[0].abs() < 0.02 && v[v.len() - 1].abs() < 0.02, "{who}: clicks");
        }
    }

    /// The pack holds what `lines.toml` says: as many lines for each key.
    #[test]
    fn the_pack_is_up_to_date() {
        let lines = pack();
        let text = include_str!("../voice/lines.toml");
        let (mut who, mut want) = (String::new(), BTreeMap::new());
        for l in text.lines() {
            if let Some(w) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                who = w.trim_start_matches("unit.").trim_start_matches("announcer.").trim_matches('"').to_owned();
            } else if let Some((k, v)) = l.split_once(" = ")
                && !l.starts_with('#')
                && !["voice", "by", "tag", "how", "said", "sound"].contains(&k)
            {
                want.insert(format!("{who}/{k}"), v.matches('"').count() / 2);
            }
        }
        let have: BTreeMap<_, _> = lines.lines.iter().map(|(k, v)| (k.clone(), v.len())).collect();
        assert_eq!(have, want);
    }

    /// A pack cut short anywhere is refused, not a crash.
    #[test]
    fn a_broken_pack_is_refused() {
        let whole = include_bytes!("../voice/lines.pack");
        for n in [0, 7, 11, 40, 300, 5000, 20_000, whole.len() - 1] {
            assert!(Lines::open(whole[..n].to_vec()).is_none(), "{n} bytes");
        }
    }
}
