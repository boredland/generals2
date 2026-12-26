//! Sound. The effects are recordings (`sound/effects.pack`, made by `scripts/make-sounds.py`),
//! which a browser fetches once the game runs; until they are there, and for the few cues that
//! have none, `synth` makes them at startup. A decoded 2013 alpha a native build finds
//! (`alpha.rs`, a development aid) comes before ours: then units also answer in the alpha's
//! voices, and the menu plays its music in place of ours (`music.rs`). What calls for a cue is in `cues`, which of them get to play in `mixer`, what
//! runs on and on in `engines`; this plays them through `bevy_audio`, or in a browser
//! `web`, with the voices (`voice.rs`) and the music.
//!
//! The sim's events drive the cues. Like the effects in `view.rs`, combat is heard only where
//! the local player can see one end of it, and the further from the camera's focus the
//! quieter. `M` mutes.

mod cues;
mod engines;
mod mixer;
mod synth;
#[cfg(target_arch = "wasm32")]
mod web;

pub use cues::{Cue, Engine, Gun, sim_cues};
use engines::{Bed, Beds};

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::audio::{AddAudioSource, AudioPlayer, ChannelCount, Decodable, PlaybackSettings, SampleRate, Volume};
#[cfg(not(target_arch = "wasm32"))]
use bevy::audio::{AudioSink, AudioSinkPlayback};
use bevy::prelude::*;

use crate::camera::RtsCamera;
use crate::music::Track;
use crate::sim::Sim;
#[cfg(target_arch = "wasm32")]
use web::AudioSink;

/// Output sample rate of every sound, synthesized or imported.
pub const RATE: u32 = 44_100;
/// Placed cues are at full volume within this distance (world units) of the camera's focus,
/// about a screen's width, and fade out to silence at `HEARING`.
const NEAR: f32 = 60.0;
const HEARING: f32 = 180.0;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        // Without bevy's audio (the tests), sounds are still started, so tests can count them,
        // but never played: each test app opening its own sound device at once crashed
        // Windows test runs. A browser plays them itself (`web.rs`).
        let bevys = app.is_plugin_added::<bevy::audio::AudioPlugin>();
        if bevys {
            app.add_audio_source::<Sound>();
        } else {
            app.init_asset::<Sound>();
        }
        #[cfg(target_arch = "wasm32")]
        web::build(app);
        if bevys || crate::platform::WEB {
            app.add_systems(Startup, (compose, crate::voice::fetch, fetch_effects.after(load_sounds)))
                .add_systems(Update, (take_music.before(play_music), take_effects.before(play_cues)));
        }
        app.init_resource::<Muted>()
            .init_resource::<Music>()
            .init_resource::<Mood>()
            .init_resource::<Floor>()
            .init_resource::<Beds>()
            .add_systems(Startup, load_sounds)
            .add_systems(Update, crate::voice::take)
            // Before the menu applies its queued actions, so each one is heard as a click.
            .add_systems(
                Update,
                (toggle_mute.run_if(not(crate::menu::typing)), engines::run, play_cues, speak, play_music)
                    .chain()
                    .before(crate::menu::MenuSet),
            );
    }
}

#[derive(Resource, Default)]
pub struct Muted(pub bool);

/// A sound at its own rate, mono or stereo (`samples` interleaved). It plays in stereo at
/// `pan` (-1 left .. 1 right): a mono sound on both sides, a stereo one each side from its
/// own channel. With `loop_from` (a frame), it plays to the end and then repeats from that
/// frame on, without end (music after its intro). The mixer resamples to the device's rate.
#[derive(Asset, TypePath, Clone)]
pub struct Sound {
    samples: Arc<[f32]>,
    channels: u16,
    rate: u32,
    pan: f32,
    loop_from: Option<usize>,
    /// Its end runs into its start: a repeat needs no fade.
    seamless: bool,
}

impl Sound {
    /// `channels` is 1 or 2.
    pub fn new(samples: Arc<[f32]>, channels: u16, rate: u32) -> Sound {
        debug_assert!(matches!(channels, 1 | 2) && samples.len().is_multiple_of(usize::from(channels)));
        Sound { samples, channels, rate, pan: 0.0, loop_from: None, seamless: false }
    }

    /// A synthesized cue: mono at `RATE`.
    fn synth(samples: Vec<f32>) -> Sound {
        Sound::new(samples.into(), 1, RATE)
    }

    fn panned(mut self, pan: f32) -> Sound {
        self.pan = pan;
        self
    }

    pub fn looping(mut self, from: usize) -> Sound {
        self.loop_from = Some(from);
        self
    }

    /// Repeats without end, made so that its end runs into its start.
    fn seamless(self) -> Sound {
        Sound { seamless: true, ..self.looping(0) }
    }

    #[cfg(test)]
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    pub fn frames(&self) -> usize {
        self.samples.len() / usize::from(self.channels)
    }

    pub fn secs(&self) -> f32 {
        self.frames() as f32 / self.rate as f32
    }

    #[cfg(test)]
    pub fn rate(&self) -> u32 {
        self.rate
    }

    #[cfg(test)]
    pub fn channels(&self) -> u16 {
        self.channels
    }

    #[cfg(test)]
    pub fn loop_from(&self) -> Option<usize> {
        self.loop_from
    }
}

impl Decodable for Sound {
    type Decoder = Playback;

    fn decoder(&self) -> Playback {
        // Constant-power panning: the sum of both channels' power stays the same at any pan.
        let angle = (self.pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        let frames = self.frames();
        Playback {
            samples: self.samples.clone(),
            channels: usize::from(self.channels),
            frames,
            rate: self.rate,
            gains: [angle.cos(), angle.sin()],
            at: 0,
            loop_from: self.loop_from.filter(|&f| f < frames),
            fade: if self.seamless { 0 } else { self.rate as usize / 200 },
            wrapped: false,
        }
    }
}

/// Plays a `Sound`'s frames once, interleaved left/right, or on from its loop start forever.
pub struct Playback {
    samples: Arc<[f32]>,
    channels: usize,
    frames: usize,
    rate: u32,
    gains: [f32; 2],
    /// Index into the interleaved stereo output: frame `at / 2`, channel `at % 2`.
    at: usize,
    loop_from: Option<usize>,
    /// Frames a repeat fades in over (5 ms). The alpha's music loop ends in silence and starts
    /// loud mid-phrase, which follows the intro seamlessly but would click after its own end.
    fade: usize,
    /// The loop has repeated at least once: its start now follows its end, not the intro.
    wrapped: bool,
}

impl Iterator for Playback {
    type Item = bevy::audio::Sample;

    fn next(&mut self) -> Option<Self::Item> {
        if self.at / 2 == self.frames
            && let Some(from) = self.loop_from
        {
            self.at = from * 2;
            self.wrapped = true;
        }
        let (frame, side) = (self.at / 2, self.at % 2);
        if frame >= self.frames {
            return None;
        }
        // A mono frame feeds both sides; a stereo one each side from its own channel.
        let source = frame * self.channels + side.min(self.channels - 1);
        let mut out = self.samples[source] * self.gains[side];
        if self.wrapped
            && let Some(into) = self.loop_from.map(|from| frame - from).filter(|&k| k < self.fade)
        {
            out *= into as f32 / self.fade as f32;
        }
        self.at += 1;
        Some(out)
    }
}

impl bevy::audio::Source for Playback {
    fn current_span_len(&self) -> Option<usize> {
        // A loop never ends; the format holds throughout, so there is no span to report.
        if self.loop_from.is_some() { None } else { Some(self.frames * 2 - self.at) }
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).unwrap()
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(self.rate).unwrap()
    }

    fn total_duration(&self) -> Option<Duration> {
        if self.loop_from.is_some() {
            return None;
        }
        Some(Duration::from_secs_f64(self.frames as f64 / f64::from(self.rate)))
    }
}

/// Pan positions a placed cue snaps to, from hard left to hard right; each is its own handle
/// on the same samples.
const PANS: usize = 9;
/// Placed cues never pan further than this, so nothing plays in one ear only.
const MAX_PAN: f32 = 0.8;

/// Each cue's sounds, one handle per (variation, pan slot); a cue with several variations
/// plays them in turn.
#[derive(Resource)]
struct Bank {
    sounds: BTreeMap<Cue, Vec<[Handle<Sound>; PANS]>>,
    /// Those that are synthesized, for the recordings to replace.
    stand_ins: Vec<Cue>,
}

impl Bank {
    fn put(&mut self, sounds: &mut Assets<Sound>, cue: Cue, variations: Vec<Sound>) {
        let handles = variations
            .into_iter()
            .map(|sound| std::array::from_fn(|k| sounds.add(sound.clone().panned(pan_of_slot(k)))))
            .collect();
        self.sounds.insert(cue, handles);
    }
}

/// The alpha's voice lines, by (def name, response), when there are any: they come before our
/// own (`voice.rs`).
#[derive(Resource, Default)]
pub struct Voices(pub BTreeMap<(&'static str, crate::alpha::Response), Vec<Handle<Sound>>>);

fn load_sounds(mut commands: Commands, mut sounds: ResMut<Assets<Sound>>, cache: Option<Res<crate::alpha::Cache>>) {
    let alpha = cache.map(|c| crate::alpha::Sounds::load(&c)).unwrap_or_default();
    let mut bank = Bank { sounds: BTreeMap::new(), stand_ins: Vec::new() };
    for cue in Cue::ALL {
        let variations = alpha.effects.get(&cue).cloned().unwrap_or_else(|| {
            bank.stand_ins.push(cue);
            at_pitches(cue, vec![Sound::synth(synth::synth(cue))])
        });
        bank.put(&mut sounds, cue, variations);
    }
    commands.insert_resource(bank);
    let voices = alpha
        .voices
        .into_iter()
        .map(|(key, v)| (key, v.into_iter().map(|sound| sounds.add(sound)).collect()))
        .collect();
    commands.insert_resource(Voices(voices));
    commands.insert_resource(Music { menu: alpha.music.map(|m| sounds.add(m)), ..default() });
}

/// `takes` of a cue, those heard over and over each at a few pitches (its samples shared, played
/// faster or slower), so a volley doesn't sound like one shot repeated: in turn, every take
/// comes up before one does again, and then at another pitch.
fn at_pitches(cue: Cue, takes: Vec<Sound>) -> Vec<Sound> {
    let pitches: &[f32] = if cue.varies() { &[1.0, 0.94, 1.05, 0.97] } else { &[1.0] };
    let rounds = 0..pitches.len();
    rounds
        .flat_map(|round| {
            takes.iter().enumerate().map(move |(k, take)| {
                let pitch = pitches[(k + round) % pitches.len()];
                Sound { rate: (take.rate as f32 * pitch) as u32, ..take.clone() }
            })
        })
        .collect()
}

/// The recordings on their way.
#[derive(Resource)]
struct Coming(std::sync::Mutex<std::sync::mpsc::Receiver<Vec<u8>>>);

/// The recordings being unpacked: what is still to do, and the takes of the one under way.
#[derive(Resource)]
struct Unpacking {
    pack: crate::voice::Lines,
    left: Vec<Recorded>,
    takes: Vec<Sound>,
}

/// What there may be a recording of.
#[derive(Clone, Copy)]
enum Recorded {
    Cue(Cue),
    Bed(Bed),
}

impl Recorded {
    fn key(self) -> &'static str {
        match self {
            Recorded::Cue(cue) => cue.key(),
            Recorded::Bed(bed) => bed.key(),
        }
    }
}

/// What a fight's sounds are turned down by. Nothing limits their sum, and a headquarters falling
/// in the middle of one would be cut off at full scale.
const HEADROOM: f32 = 0.75;

/// Samples unpacked a frame, about: some milliseconds' work, so the game doesn't stop for it.
const UNPACKED: usize = 30_000;

fn fetch_effects(mut commands: Commands) {
    let (tx, rx) = std::sync::mpsc::channel();
    crate::platform::pack(crate::platform::Pack::Effects, move |bytes| {
        let _ = tx.send(bytes);
    });
    commands.insert_resource(Coming(std::sync::Mutex::new(rx)));
}

/// Unpacks the recordings a few a frame, each kind's in place of its stand-in once it has all.
fn take_effects(
    mut commands: Commands,
    coming: Option<Res<Coming>>,
    unpacking: Option<ResMut<Unpacking>>,
    (bank, mut beds): (Option<ResMut<Bank>>, ResMut<Beds>),
    mut sounds: ResMut<Assets<Sound>>,
) {
    let Some(mut bank) = bank else { return };
    if let Some(bytes) = coming.and_then(|c| c.0.lock().unwrap().try_recv().ok()) {
        commands.remove_resource::<Coming>();
        let Some(pack) = crate::voice::Lines::open(bytes) else {
            warn!("the recorded effects can't be read");
            return;
        };
        let cues = bank.stand_ins.iter().map(|&c| Recorded::Cue(c));
        let left = cues.chain(Bed::ALL.map(Recorded::Bed)).filter(|r| pack.count(r.key()) > 0).collect();
        commands.insert_resource(Unpacking { pack, left, takes: Vec::new() });
    }
    let Some(mut u) = unpacking else { return };
    let mut done = 0;
    while done < UNPACKED {
        let Some(&next) = u.left.last() else {
            commands.remove_resource::<Unpacking>();
            return;
        };
        let take = u.pack.say(next.key(), u.takes.len());
        done += take.as_ref().map_or(UNPACKED, Sound::frames);
        let broken = take.is_none();
        u.takes.extend(take);
        if !broken && u.takes.len() < u.pack.count(next.key()) {
            continue;
        }
        u.left.pop();
        let takes = core::mem::take(&mut u.takes);
        match next {
            _ if takes.is_empty() => {}
            Recorded::Cue(cue) => bank.put(&mut sounds, cue, at_pitches(cue, takes)),
            Recorded::Bed(bed) => {
                let sound = takes.into_iter().next().map(Sound::seamless);
                beds.0.extend(sound.map(|s| (bed, sounds.add(s))));
            }
        }
    }
}

/// The menus' and the match's music, once there is any: the alpha's menu music when imported,
/// else our own as it is synthesized.
#[derive(Resource, Default)]
pub struct Music {
    pub menu: Option<Handle<Sound>>,
    pub calm: Option<Handle<Sound>>,
    pub fight: Option<Handle<Sound>>,
    /// The AntiOrcCoalition's own two, made when it first plays.
    pub aoc: [Option<Handle<Sound>>; 2],
}

impl Music {
    fn of(&mut self, track: Track) -> &mut Option<Handle<Sound>> {
        match track {
            Track::Menu => &mut self.menu,
            Track::Calm => &mut self.calm,
            Track::Fight => &mut self.fight,
            Track::AocCalm => &mut self.aoc[0],
            Track::AocFight => &mut self.aoc[1],
        }
    }
}

/// How much fighting the player has heard lately: the match's music follows it.
#[derive(Resource, Default)]
struct Mood {
    heat: f32,
    fighting: bool,
}

impl Mood {
    /// What a cue of a fight adds at full volume, how much is lost a second, and the most there
    /// is: a skirmish of a few seconds turns the music, and it turns back some twelve after
    /// the last shot.
    const HOT: f32 = 14.0;
    const COOLS: f32 = 3.0;
    const MOST: f32 = 36.0;

    fn hear(&mut self, gain: f32) {
        self.heat = (self.heat + gain).min(Mood::MOST);
    }

    fn cool(&mut self, dt: f32) {
        self.heat = (self.heat - dt * Mood::COOLS).max(0.0);
        self.fighting = self.heat > if self.fighting { 0.0 } else { Mood::HOT };
    }
}

/// Until when somebody has the floor, a unit's voice or the announcer: the music steps back.
#[derive(Resource, Default)]
struct Floor(f32);

fn pan_of_slot(k: usize) -> f32 {
    (k as f32 / (PANS - 1) as f32 * 2.0 - 1.0) * MAX_PAN
}

/// The pan slot for a sound `offset` world units right of the camera's focus, along the
/// camera's own right direction: full pan a screen-half (`NEAR`) to the side.
fn pan_slot(offset: f32) -> usize {
    let pan = (offset / NEAR).clamp(-1.0, 1.0);
    ((pan + 1.0) / 2.0 * (PANS - 1) as f32).round() as usize
}

fn toggle_mute(keys: crate::keys::Pressed, mut muted: ResMut<Muted>) {
    if keys.just(crate::keys::Action::Mute) {
        muted.0 = !muted.0;
    }
}

/// Plays what the sim gathered since the last frame (`sim::Heard`), a click for each order the
/// local player gave since (`Sim::unheard_orders`, drained here, so a new match starts at
/// zero) and each menu choice about to apply.
#[allow(clippy::too_many_arguments)]
fn play_cues(
    mut commands: Commands,
    mut sim: ResMut<Sim>,
    mut heard: ResMut<crate::sim::Heard>,
    pending: Option<Res<crate::menu::Pending>>,
    bank: Option<Res<Bank>>,
    muted: Res<Muted>,
    settings: Option<Res<crate::settings::Settings>>,
    cam: Query<&RtsCamera>,
    sounds: Res<Assets<Sound>>,
    time: Res<Time>,
    (mut mood, mut floor): (ResMut<Mood>, ResMut<Floor>),
    (mut mixer, mut turns): (Local<mixer::Mixer>, Local<BTreeMap<Cue, usize>>),
) {
    let now = time.elapsed_secs();
    mood.cool(time.delta_secs());
    let mut cues = core::mem::take(&mut heard.0);
    let orders = core::mem::take(&mut sim.bypass_change_detection().unheard_orders) as usize;
    cues.extend(std::iter::repeat_n((Cue::Click, None), orders + pending.map_or(0, |p| p.0.len())));
    let Some(bank) = bank else { return };
    let volume = settings.map_or(1.0, |s| f32::from(s.sound) / 100.0);
    if muted.0 || volume <= 0.0 {
        return;
    }
    // The camera's focus and its right-hand direction on the ground: placed cues pan by how
    // far right of the focus they are, as seen on screen whatever the camera's yaw.
    let view = cam.iter().next().map(|c| {
        let right = c.transform().right();
        (Vec2::new(c.pivot.x, c.pivot.z), Vec2::new(right.x, right.z).normalize_or_zero())
    });
    let mut cues: Vec<(Cue, f32, usize)> = cues
        .into_iter()
        .map(|(cue, at)| match (at, view) {
            (Some(p), Some((focus, right))) => {
                let p = Vec2::new(p.x.to_f32(), p.y.to_f32());
                (cue, attenuation(p.distance(focus)), pan_slot((p - focus).dot(right)))
            }
            _ => (cue, 1.0, PANS / 2),
        })
        .collect();
    cues.iter().filter(|(c, ..)| c.is_fight()).for_each(|&(_, gain, _)| mood.hear(gain));
    // What matters most and is nearest first: the gap after it silences the rest of a volley.
    cues.sort_by(|a, b| b.0.mix().priority.cmp(&a.0.mix().priority).then(b.1.total_cmp(&a.1)));
    for (cue, gain, slot) in cues {
        let Some(admit) = mixer.admit(cue, gain, now) else { continue };
        if let mixer::Admit::Instead(e) = admit {
            commands.entity(e).try_despawn();
        }
        // Variations in turn: local counters, never the sim's RNG, so sound can't touch
        // the match.
        let variations = &bank.sounds[&cue];
        let turn = turns.entry(cue).or_default();
        *turn = turn.wrapping_add(1);
        let handle = variations[*turn % variations.len()][slot].clone();
        let secs = sounds.get(&handle).map_or(1.0, Sound::secs);
        let room = if cue.is_fight() { HEADROOM } else { 1.0 };
        let volume = Volume::Linear(gain * cue.mix().level * room * volume);
        let e = commands.spawn((AudioPlayer(handle), PlaybackSettings::DESPAWN.with_volume(volume))).id();
        mixer.start(e, cue, gain, now, secs, admit);
        if matches!(cue, Cue::Alert | Cue::News) {
            floor.0 = floor.0.max(now + secs);
        }
    }
}

/// Seconds a unit stays quiet after speaking, at least, so a burst of orders isn't a burst of lines;
/// and the breath after a line longer than that.
const SPEECH_GAP: f32 = 1.5;
const BREATH: f32 = 0.3;

/// Who speaks, and until when nobody else does.
#[derive(Default)]
struct Speaker {
    line: Option<Entity>,
    until: f32,
}

/// Says the announcer's news (`alerts.rs`), which cuts off whoever speaks, and the units'
/// answers: to a selection, to an order to move or attack, and a new unit's announcement. One line at a
/// time: while one is said and `SPEECH_GAP` after its start, the next unit's passes silently.
#[allow(clippy::too_many_arguments)]
fn speak(
    mut commands: Commands,
    mut sim: ResMut<Sim>,
    alerts: Option<ResMut<crate::alerts::Alerts>>,
    (voices, lines): (Option<Res<Voices>>, Option<Res<crate::voice::Lines>>),
    muted: Res<Muted>,
    settings: Option<Res<crate::settings::Settings>>,
    time: Res<Time>,
    mut sounds: ResMut<Assets<Sound>>,
    mut floor: ResMut<Floor>,
    mut speaker: Local<Speaker>,
    mut turn: Local<usize>,
) {
    use crate::alpha::Response;
    let sim = sim.bypass_change_detection();
    let (answering, rolled_out, selected) = (sim.answering.take(), sim.rolled_out.take(), sim.selected.take());
    let news = alerts.and_then(|mut a| a.bypass_change_detection().said.take());
    let now = time.elapsed_secs();
    let volume = settings.map_or(1.0, |s| f32::from(s.sound) / 100.0);
    if muted.0 || volume <= 0.0 {
        return;
    }
    let rules = sim.world.rules;
    let unit_says = |unit, r| sim.world.entity(unit).map(|e| (rules.def(e.def).name, r));
    // An order's answer beats a selection's, and both beat a new unit's announcement: the
    // player is waiting on the answer.
    let line = match (answering, selected, rolled_out) {
        (Some((unit, attack)), ..) => unit_says(unit, if attack { Response::Attack } else { Response::Move }),
        (None, Some(unit), _) => unit_says(unit, Response::Select),
        (None, None, Some(def)) => Some((rules.def(def).name, Response::Create)),
        _ => None,
    };
    let side = sim.world.player(sim.local).faction;
    let announced = news.and_then(|kind| lines.as_ref()?.announcer(side, kind)).map(|s| sounds.add(s));
    let (handle, level) = if let Some(handle) = announced {
        if let Some(e) = speaker.line {
            commands.entity(e).try_despawn();
        }
        (handle, 1.0)
    } else {
        let Some((name, r)) = line.filter(|_| now >= speaker.until) else { return };
        *turn = turn.wrapping_add(1);
        let said = voices.and_then(|v| v.0.get(&(name, r)).map(|v| v[*turn % v.len()].clone()));
        let said = said.or_else(|| lines.and_then(|l| l.unit(name, r, *turn)).map(|s| sounds.add(s)));
        let Some(handle) = said else { return };
        (handle, 0.8)
    };
    let secs = sounds.get(&handle).map_or(0.0, Sound::secs);
    floor.0 = floor.0.max(now + secs);
    let volume = Volume::Linear(level * volume);
    let e = commands.spawn((AudioPlayer(handle), PlaybackSettings::DESPAWN.with_volume(volume))).id();
    *speaker = Speaker { line: Some(e), until: now + SPEECH_GAP.max(secs + BREATH) };
}

/// The side whose music the page was last asked to play and how loud, whether it does, and when that was.
type Asked = Option<((&'static str, f32), bool, f32)>;
/// Seconds until the page is asked again though nothing changed: its music takes
/// a moment to load, and the player can close it.
const ASK_AGAIN: f32 = 1.0;

/// A piece of music playing: which, how far it has faded in (0-1), and the volume last set.
#[derive(Component)]
struct NowPlaying {
    track: Track,
    fade: f32,
    set: f32,
}

/// Seconds one piece takes to fade out and the next in, both at once.
const FADE: f32 = 2.0;
/// What is left of the music while somebody speaks, and how fast it steps back (a share a second).
const UNDER: f32 = 0.45;
const DUCK: f32 = 3.0;

/// The tracks' synthesis (`music.rs`), under way on threads of its own; `aoc`: the
/// AntiOrcCoalition's too.
#[derive(Resource)]
struct Composing {
    to: std::sync::mpsc::Sender<(Track, Sound)>,
    done: std::sync::Mutex<std::sync::mpsc::Receiver<(Track, Sound)>>,
    aoc: bool,
}

impl Composing {
    fn start(&self, tracks: &'static [Track]) {
        let to = self.to.clone();
        crate::platform::background(move || {
            for &track in tracks {
                let _ = to.send((track, crate::music::render(track)));
            }
        });
    }
}

fn compose(mut commands: Commands) {
    let (to, done) = std::sync::mpsc::channel();
    let composing = Composing { to, done: std::sync::Mutex::new(done), aoc: false };
    composing.start(&[Track::Menu, Track::Calm, Track::Fight]);
    commands.insert_resource(composing);
}

/// Takes the finished tracks; an imported menu music is kept over ours. Has the
/// AntiOrcCoalition's made once somebody here plays it.
fn take_music(
    mut composing: ResMut<Composing>,
    mut music: ResMut<Music>,
    mut sounds: ResMut<Assets<Sound>>,
    sim: Option<Res<Sim>>,
    settings: Option<Res<crate::settings::Settings>>,
) {
    let heard = settings.is_none_or(|s| s.music > 0);
    if !composing.aoc && heard && sim.is_some_and(|s| s.world.player(s.local).faction == g2_sim::Faction::Aoc) {
        composing.aoc = true;
        composing.start(&[Track::AocCalm, Track::AocFight]);
    }
    while let Ok((track, sound)) = composing.done.lock().unwrap().try_recv() {
        let slot = music.of(track);
        if slot.is_none() {
            *slot = Some(sounds.add(sound));
        }
    }
}

/// The menu's track while a menu covers the battlefield (main menu, setup, end screen), in a
/// match the calm one or the one for a fight, each fading into the next and looping (the sound
/// repeats itself), at the music volume of the options, which applies as it is changed.
#[allow(clippy::too_many_arguments)]
fn play_music(
    mut commands: Commands,
    mut music: ResMut<Music>,
    ui: Option<Res<crate::menu::Ui>>,
    muted: Res<Muted>,
    settings: Option<Res<crate::settings::Settings>>,
    mut playing: Query<(Entity, &mut NowPlaying, Option<&mut AudioSink>)>,
    movie: Option<Res<crate::movie::Playing>>,
    (time, mood, floor): (Res<Time>, Res<Mood>, Res<Floor>),
    mut duck: Local<Option<f32>>,
    (sim, mut asked): (Option<Res<Sim>>, Local<Asked>),
) {
    let in_menu = ui.is_some_and(|u| u.screen != crate::menu::Screen::Match && !u.paused);
    let faction = sim.map(|s| s.world.player(s.local).faction);
    let pair = match faction {
        Some(g2_sim::Faction::Aoc) => [Track::AocCalm, Track::AocFight],
        _ => [Track::Calm, Track::Fight],
    };
    // Whichever of a match's two is ready first plays until the other is.
    let (now, other) = (pair[usize::from(mood.fighting)], pair[usize::from(!mood.fighting)]);
    let track = match in_menu {
        true => Track::Menu,
        false if music.of(now).is_none() => other,
        false => now,
    };
    let volume = settings.map_or(1.0, |s| f32::from(s.music) / 100.0);
    // The soundtrack the page plays, where it can: it steps back for a voice as ours does.
    let now = time.elapsed_secs();
    let loud = if muted.0 { 0.0 } else { volume * if now < floor.0 { UNDER } else { 1.0 } };
    let side = faction.filter(|_| !in_menu).map_or("", crate::voice::side_key);
    if asked.is_none_or(|(was, _, then)| was != (side, loud) || now - then >= ASK_AGAIN) {
        *asked = Some(((side, loud), crate::platform::page_music(side, loud), now));
    }
    let theirs = asked.is_some_and(|(_, theirs, _)| theirs);
    // The intro movie has its own soundtrack; the music starts once it is over.
    if theirs || muted.0 || movie.is_some() || volume <= 0.0 {
        playing.iter().for_each(|(e, ..)| commands.entity(e).despawn());
        return;
    }
    let dt = time.delta_secs();
    let duck = duck.get_or_insert(1.0);
    let floor = if time.elapsed_secs() < floor.0 { UNDER } else { 1.0 };
    *duck += (floor - *duck).clamp(-dt * DUCK, dt * DUCK);
    let first = playing.is_empty();
    let mut there = false;
    for (e, mut now, sink) in &mut playing {
        there |= now.track == track;
        let step = if now.track == track { dt } else { -dt };
        now.fade = (now.fade + step / FADE).clamp(0.0, 1.0);
        if now.fade <= 0.0 && now.track != track {
            commands.entity(e).despawn();
            continue;
        }
        let want = now.track.level() * volume * *duck * now.fade;
        if (now.set - want).abs() > 1e-3
            && let Some(mut sink) = sink
        {
            sink.set_volume(Volume::Linear(want));
            now.set = want;
        }
    }
    if let (false, Some(handle)) = (there, music.of(track)) {
        // The first piece starts at once, the next ones fade in.
        let fade = if first { 1.0 } else { 0.0 };
        let set = track.level() * volume * *duck * fade;
        commands.spawn((
            AudioPlayer(handle.clone()),
            PlaybackSettings::ONCE.with_volume(Volume::Linear(set)),
            NowPlaying { track, fade, set },
        ));
    }
}

/// Gain for a cue `d` world units from the camera's focus.
fn attenuation(d: f32) -> f32 {
    if d <= NEAR { 1.0 } else { (1.0 - (d - NEAR) / (HEARING - NEAR)).max(0.0).powi(2) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use g2_rules::crater_ridge;
    use g2_sim::Faction;
    use g2_sim::world::Event;

    /// Every cue renders to a short sound that never clips, starts and ends at silence (no
    /// click), and carries real signal.
    #[test]
    fn every_cue_is_a_short_clean_sound() {
        for cue in Cue::ALL {
            let s = synth::synth(cue);
            let secs = s.len() as f32 / RATE as f32;
            assert!((0.04..3.0).contains(&secs), "{cue:?}: {secs} s");
            assert!(s.iter().all(|v| v.is_finite() && v.abs() <= 0.9 + 1e-6), "{cue:?} clips");
            assert!(s[0].abs() < 0.05 && s[s.len() - 1].abs() < 1e-3, "{cue:?} clicks at an edge");
            let rms = (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
            assert!(rms > 0.05, "{cue:?} is nearly silent (rms {rms})");
        }
    }

    fn recorded() -> crate::voice::Lines {
        crate::voice::Lines::open(include_bytes!("../sound/effects.pack").to_vec()).expect("the pack opens")
    }

    /// Everything heard of a fight and every machine is recorded, what is heard most in several
    /// takes; each take decodes to a short sound that doesn't clip or click. If this fails after
    /// a change to `sounds.toml`, run `scripts/make-sounds.py`.
    #[test]
    fn the_battle_is_recorded() {
        let pack = recorded();
        for cue in Cue::ALL {
            let count = pack.count(cue.key());
            // The train is synthesized: nobody has recorded it yet.
            let several = cue.varies() && cue != Cue::Rails;
            assert!(count >= if several { 2 } else { 0 }, "{cue:?}: {count} takes");
            assert!(count >= 3 || !matches!(cue, Cue::Shot(_) | Cue::Fall | Cue::Blast), "{cue:?}: {count} takes");
            for k in 0..count {
                let s = pack.say(cue.key(), k).unwrap();
                assert!((0.05..5.0).contains(&s.secs()), "{cue:?} {k}: {} s", s.secs());
                let v = s.samples();
                let peak = v.iter().fold(0.0f32, |m, x| m.max(x.abs()));
                assert!((0.2..=1.0).contains(&peak), "{cue:?} {k}: peak {peak}");
                assert!(v[0].abs() < 0.03 && v[v.len() - 1].abs() < 0.03, "{cue:?} {k}: clicks");
            }
        }
    }

    /// What runs on has one sound each, whose end runs into its start without a jump, and which
    /// repeats without a fade.
    #[test]
    fn what_runs_runs_on() {
        let pack = recorded();
        for bed in Bed::ALL {
            assert_eq!(pack.count(bed.key()), 1, "{bed:?}");
            let s = pack.say(bed.key(), 0).unwrap().seamless();
            let v = s.samples();
            let steps = |v: &[f32]| v.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
            let seam = (v[0] - v[v.len() - 1]).abs();
            assert!(seam <= steps(v) * 1.2, "{bed:?}: jumps {seam} at the seam");
            let gain = std::f32::consts::FRAC_PI_4.cos();
            let out: Vec<f32> = s.decoder().step_by(2).skip(v.len()).take(200).collect();
            assert!(out.iter().zip(v).all(|(o, x)| (o - x * gain).abs() < 1e-5), "{bed:?}: fades at the repeat");
        }
    }

    /// The pack holds what `sounds.toml` says: as many takes of each kind, and nothing that no
    /// cue or bed asks for.
    #[test]
    fn the_recordings_are_up_to_date() {
        let (pack, text) = (recorded(), include_str!("../sound/sounds.toml"));
        let known: Vec<&str> = Cue::ALL.map(Cue::key).into_iter().chain(Bed::ALL.map(Bed::key)).collect();
        let kinds = text.split("\n[").skip(1).filter(|k| !k.starts_with("recordings]"));
        for kind in kinds {
            let key = kind.split(']').next().unwrap();
            let takes = kind.lines().find(|l| l.starts_with("takes = ")).unwrap();
            assert!(known.contains(&key), "nothing plays {key}");
            assert_eq!(pack.count(key), takes.matches("[\"").count(), "{key}");
        }
    }

    /// The recordings take the place of what is synthesized a few a frame, and leave the
    /// alpha's alone.
    #[test]
    fn recordings_replace_their_stand_ins() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Sound>().init_resource::<Beds>();
        app.add_systems(Startup, load_sounds).add_systems(Update, take_effects);
        app.update();
        let own = Cue::Shot(Gun::Rifle);
        app.world_mut().resource_mut::<Bank>().stand_ins.retain(|&c| c != own);
        let mine = app.world().resource::<Bank>().sounds[&own].clone();
        app.world_mut().run_system_once(fetch_effects).unwrap();
        let mut frames = 0;
        while app.world().contains_resource::<Coming>() || app.world().contains_resource::<Unpacking>() {
            app.update();
            frames += 1;
            assert!(frames < 2_000, "never done");
        }
        assert!(frames > 20, "all at once: {frames} frames");
        let (bank, pack) = (app.world().resource::<Bank>(), recorded());
        assert_eq!(bank.sounds.keys().count(), Cue::ALL.len());
        let cannon = Cue::Shot(Gun::Cannon);
        assert_eq!(bank.sounds[&cannon].len(), pack.count("cannon") * 4, "each take at four pitches");
        assert_eq!(bank.sounds[&Cue::News].len(), 1, "a tone stays");
        assert_eq!(app.world().resource::<Beds>().0.len(), Bed::ALL.len());
        assert_eq!(bank.sounds[&own], mine, "the alpha's stays");
    }

    /// A sound with a loop plays its intro once, then repeats from the loop's start without
    /// end; one without a loop plays once and stops. Each repeat fades in over 5 ms, but the
    /// first pass from the intro into the loop is left alone (the track leads into it).
    #[test]
    fn looped_sounds_repeat_from_their_loop_start() {
        let left = |sound: Sound, n: usize| sound.decoder().step_by(2).take(n).collect::<Vec<f32>>();
        let gain = std::f32::consts::FRAC_PI_4.cos();
        // A constant 1.0 at 48 kHz (a 240-frame fade): two fades' worth of intro, then a
        // loop of three fades' worth.
        let fade = 240;
        let (intro, body) = (2 * fade, 3 * fade);
        let samples: Arc<[f32]> = vec![1.0; intro + body].into();
        let looped = Sound::new(samples.clone(), 1, 48_000).looping(intro);
        let out = left(looped, intro + 3 * body);
        assert_eq!(out.len(), intro + 3 * body, "a loop never ends");
        assert!(out[..intro + body].iter().all(|&s| s == gain), "first pass: intro into loop untouched");
        for pass in 1..3 {
            let start = intro + pass * body;
            let ramp = &out[start..start + fade];
            assert_eq!(ramp[0], 0.0, "repeat {pass} starts from silence");
            assert!(ramp.windows(2).all(|w| w[1] > w[0]), "repeat {pass} fades in");
            assert!(ramp[fade - 1] < gain && out[start + fade] == gain, "full level after the fade");
            assert!(out[start + fade..start + body].iter().all(|&s| s == gain), "rest of repeat {pass} untouched");
        }
        let once = left(Sound::new(samples, 1, 48_000), intro + 3 * body);
        assert_eq!(once.len(), intro + body, "without a loop: played once");
    }

    /// A stereo sound keeps its channels apart (left from left, right from right) at its own
    /// rate, at the same centred level as a mono one; a mono one feeds both sides.
    #[test]
    fn stereo_sounds_keep_their_channels_and_rate() {
        let gain = std::f32::consts::FRAC_PI_4.cos();
        let stereo = Sound::new([0.5, -0.25, 1.0, 0.0].into(), 2, 48_000);
        let d = stereo.decoder();
        assert_eq!((bevy::audio::Source::sample_rate(&d).get(), bevy::audio::Source::channels(&d).get()), (48_000, 2));
        assert_eq!(d.collect::<Vec<f32>>(), [0.5 * gain, -0.25 * gain, gain, 0.0]);
        let mono = Sound::new([0.5, 1.0].into(), 1, 44_100);
        assert_eq!(mono.decoder().collect::<Vec<f32>>(), [0.5 * gain, 0.5 * gain, gain, gain]);
        assert_eq!(bevy::audio::Source::total_duration(&mono.decoder()), Some(Duration::from_secs_f64(2.0 / 44_100.0)));
    }

    /// A sound right of the camera's focus is louder in the right channel and one on the left
    /// in the left, mirrored; one at the focus is balanced; and panning keeps the total power
    /// (so a sound doesn't get louder or quieter as it crosses the screen).
    #[test]
    fn sounds_pan_with_their_side_of_the_screen() {
        let channels = |offset: f32| {
            let sound = Sound::synth(synth::synth(Cue::Click)).panned(pan_of_slot(pan_slot(offset)));
            let out: Vec<f32> = sound.decoder().collect();
            let power = |ch: usize| out.iter().skip(ch).step_by(2).map(|v| v * v).sum::<f32>();
            (power(0), power(1))
        };
        let (l0, r0) = channels(0.0);
        assert!((l0 - r0).abs() < 1e-3 * l0, "centred: {l0} / {r0}");
        let (lr, rr) = channels(NEAR);
        let (ll, rl) = channels(-NEAR);
        assert!(rr > 5.0 * lr, "right: {lr} / {rr}");
        assert!((lr - rl).abs() < 1e-3 * l0 && (rr - ll).abs() < 1e-3 * l0, "mirrored");
        assert!(lr > 0.0, "never in one ear only");
        for offset in [-200.0, -NEAR / 2.0, 7.0, NEAR / 3.0, 500.0] {
            let (l, r) = channels(offset);
            assert!(((l + r) - (l0 + r0)).abs() < 1e-3 * (l0 + r0), "power at {offset}");
        }
    }

    /// Notifications are the local player's own: in an AI match the local side's every
    /// finished unit, building and science is announced, the enemy's never are.
    #[test]
    fn only_our_production_is_announced() {
        let mut sim = Sim::new(crater_ridge(), None, 3, Sim::players([Faction::Eu, Faction::Gla], true));
        let (mut ours, mut theirs, mut ready, mut built) = (0, 0, 0, 0);
        for _ in 0..30 * 240 {
            sim.world.step();
            for e in sim.world.events() {
                match *e {
                    Event::Produced { player, .. } | Event::Completed { player, .. } | Event::Learnt { player, .. }
                        if player == sim.local =>
                    {
                        ours += 1
                    }
                    Event::Produced { .. } | Event::Completed { .. } => theirs += 1,
                    _ => {}
                }
            }
            for (cue, _) in sim_cues(&sim) {
                ready += usize::from(cue == Cue::Ready);
                built += usize::from(cue == Cue::Built);
            }
        }
        assert!(ours > 0 && theirs > 0, "both sides built something: {ours} / {theirs}");
        assert_eq!(ready + built, ours);
    }

    /// Combat is heard only where the local player sees one end of it: with the fog on, no shot
    /// in a fight between two hidden units is heard; with the fog off, every one is.
    #[test]
    fn fights_in_the_fog_are_silent() {
        // Few pairings fire a shot out of sight of both ends within ten minutes: two Easy ones never do.
        let players = Sim::players([Faction::Apa, Faction::Eu], true)
            .map(|p| g2_sim::PlayerSetup { ai: Some(g2_sim::AiLevel::Normal), ..p });
        let mut sim = Sim::new(crater_ridge(), None, 3, players);
        let (mut hidden, mut heard_hidden, mut heard_with_fog_off) = (0, 0, 0);
        for _ in 0..30 * 600 {
            sim.world.step();
            let vision = sim.world.vision(sim.local);
            let unseen_hits = sim
                .world
                .events()
                .iter()
                .filter(|e| match **e {
                    Event::Hit { shooter, at, splash: false, .. } => {
                        let from = sim.world.entity(shooter).map_or(at, |s| s.pos);
                        !vision.is_visible(at) && !vision.is_visible(from)
                    }
                    _ => false,
                })
                .count();
            if unseen_hits == 0 {
                continue;
            }
            hidden += unseen_hits;
            let shots = |sim: &Sim| sim_cues(sim).iter().filter(|(c, _)| matches!(c, Cue::Shot { .. })).count();
            let all_hits = sim.world.events().iter().filter(|e| matches!(e, Event::Hit { splash: false, .. })).count();
            heard_hidden += all_hits - shots(&sim);
            sim.fog = false;
            heard_with_fog_off += usize::from(shots(&sim) == all_hits);
            sim.fog = true;
        }
        assert!(hidden > 0, "no fight happened out of the local player's sight");
        // Every unseen hit is exactly the part not heard.
        assert_eq!(heard_hidden, hidden);
        assert!(heard_with_fog_off > 0);
    }

    /// Left and right are the screen's: a point the in-game camera draws right of the screen's
    /// centre pans right, at every yaw the camera can turn to.
    #[test]
    fn the_right_of_the_screen_pans_right() {
        for yaw in [0.0, 0.7, std::f32::consts::PI, -2.0] {
            let cam =
                RtsCamera { pivot: Vec3::new(100.0, 0.0, 100.0), distance: 105.0, yaw, pitch: crate::look::PITCH };
            let tf = cam.transform();
            let right = tf.right();
            let ground_right = Vec2::new(right.x, right.z).normalize();
            let p = Vec3::new(100.0, 0.0, 100.0) + Vec3::new(ground_right.x, 0.0, ground_right.y) * 30.0;
            // Camera space: +X is right on screen.
            let in_view = tf.compute_affine().inverse().transform_point3(p);
            assert!(in_view.x > 0.0, "yaw {yaw}: the point is drawn left of centre");
            let offset = (Vec2::new(p.x, p.z) - Vec2::new(100.0, 100.0)).dot(ground_right);
            assert!(pan_of_slot(pan_slot(offset)) > 0.0, "yaw {yaw}");
        }
    }

    /// Through the real schedule: an order clicks once, a played minute turns into sounds with
    /// no frame starting two of one kind, and muting stops new sounds
    /// while the match goes on. Counts the `AudioPlayer`s spawned; the test app has no sound
    /// device, so they are never played.
    #[test]
    fn a_match_is_heard_until_muted() {
        use bevy::time::TimeUpdateStrategy;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(33)))
            .insert_resource(Sim::new(crater_ridge(), None, 3, Sim::players([Faction::Eu, Faction::Gla], false)))
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins((crate::sim::SimPlugin, SoundPlugin));
        let started = |app: &mut App| {
            let mut q = app.world_mut().query_filtered::<Entity, With<AudioPlayer<Sound>>>();
            let ids: Vec<Entity> = q.iter(app.world()).collect();
            for &e in &ids {
                app.world_mut().despawn(e);
            }
            ids.len()
        };
        // An order clicks once (the match is paused, so nothing else is heard).
        app.world_mut().resource_mut::<Sim>().speed = 0;
        app.update();
        started(&mut app);
        let dozer = {
            let sim = app.world().resource::<Sim>();
            let rules = sim.world.rules;
            sim.world.entities().find(|e| e.owner == Some(sim.local) && rules.def(e.def).is_constructor()).unwrap().id
        };
        app.world_mut()
            .resource_mut::<Sim>()
            .order(g2_sim::CommandKind::Move { units: vec![dozer], target: g2_sim::Vec2::from_int(150, 150) });
        app.update();
        assert_eq!(started(&mut app), 1, "the order's click");
        // A minute of play at ×8.
        app.world_mut().resource_mut::<Sim>().speed = 8;
        let (mut per_frame_max, mut total) = (0, 0);
        for _ in 0..30 * 60 {
            app.update();
            let n = started(&mut app);
            per_frame_max = per_frame_max.max(n);
            total += n;
        }
        assert!(total > 0, "a minute of play made no sound");
        assert!(per_frame_max <= Cue::ALL.len(), "{per_frame_max} sounds in one frame");
        // Muted: the player keeps giving orders and the match runs on, in silence. (The
        // human side gives no orders of its own, so the clicks are what would be heard.)
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyM);
        let mut while_muted = 0;
        for k in 0..30 * 30 {
            if k % 30 == 0 {
                let target = g2_sim::Vec2::from_int(150 + k / 30, 150);
                app.world_mut().resource_mut::<Sim>().order(g2_sim::CommandKind::Move { units: vec![dozer], target });
            }
            app.update();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
            while_muted += started(&mut app);
        }
        assert!(app.world().resource::<Muted>().0);
        assert_eq!(while_muted, 0);
    }

    /// With voice lines loaded: an order is answered by the unit given it, as a move or an
    /// attack line of its own kind; a second order within `SPEECH_GAP` passes silently; and
    /// selecting answers with a select line. Lines are tagged by their sample value.
    #[test]
    fn ordered_units_answer_once_per_gap_in_their_own_voice() {
        use crate::alpha::Response;
        use bevy::time::TimeUpdateStrategy;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .insert_resource(Sim::new(crater_ridge(), None, 3, Sim::players([Faction::Eu, Faction::Gla], false)))
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins((crate::sim::SimPlugin, SoundPlugin));
        app.world_mut().resource_mut::<Sim>().speed = 0;
        app.update();
        // Replace the (empty) bank: each (def, response) line is one sample of a distinct value.
        let rules = g2_rules::rules();
        let mut voices = Voices::default();
        for (i, def) in rules.defs.iter().enumerate() {
            for (k, r) in Response::ALL.into_iter().enumerate() {
                let tag = (i * 4 + k) as f32;
                let h = app.world_mut().resource_mut::<Assets<Sound>>().add(Sound::new(vec![tag].into(), 1, RATE));
                voices.0.insert((def.name, r), vec![h]);
            }
        }
        let tag_of = |name: &str, r: Response| {
            let i = rules.defs.iter().position(|d| d.name == name).unwrap();
            (i * 4 + Response::ALL.iter().position(|&x| x == r).unwrap()) as f32
        };
        app.insert_resource(voices);
        let spoken = |app: &mut App| -> Vec<f32> {
            let mut q = app.world_mut().query::<(Entity, &AudioPlayer<Sound>)>();
            let found: Vec<(Entity, Handle<Sound>)> = q.iter(app.world()).map(|(e, p)| (e, p.0.clone())).collect();
            let sounds = app.world().resource::<Assets<Sound>>();
            // Voices are single-sample; clicks and cues are longer and are left out.
            let tags = found
                .iter()
                .filter_map(|(_, h)| sounds.get(h))
                .filter(|s| s.samples.len() == 1)
                .map(|s| s.samples[0])
                .collect();
            for (e, _) in found {
                app.world_mut().despawn(e);
            }
            tags
        };
        let (dozer, dozer_name) = {
            let sim = app.world().resource::<Sim>();
            let e =
                sim.world.entities().find(|e| e.owner == Some(sim.local) && rules.def(e.def).is_constructor()).unwrap();
            (e.id, rules.def(e.def).name)
        };
        let order = |app: &mut App, x| {
            let target = g2_sim::Vec2::from_int(x, 150);
            app.world_mut().resource_mut::<Sim>().order(g2_sim::CommandKind::Move { units: vec![dozer], target });
        };
        order(&mut app, 150);
        app.update();
        assert_eq!(spoken(&mut app), [tag_of(dozer_name, Response::Move)]);
        // Within the gap: the next order is acknowledged by a click only.
        order(&mut app, 151);
        app.update();
        assert!(spoken(&mut app).is_empty());
        // After the gap (frames of 100 ms), selecting the unit answers with a select line.
        for _ in 0..20 {
            app.update();
        }
        app.world_mut().resource_mut::<Sim>().selected = Some(dozer);
        app.update();
        assert_eq!(spoken(&mut app), [tag_of(dozer_name, Response::Select)]);
    }

    /// With the spoken lines there, a new unit announces itself, the announcer's news cuts it
    /// off, and while that is said units keep quiet.
    #[test]
    fn the_announcer_has_the_floor() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .insert_resource(Sim::new(crater_ridge(), None, 3, Sim::players([Faction::Eu, Faction::Gla], false)))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::alerts::Alerts>()
            .insert_resource(crate::voice::Lines::open(include_bytes!("../voice/lines.pack").to_vec()).unwrap())
            .add_plugins((crate::sim::SimPlugin, SoundPlugin));
        app.world_mut().resource_mut::<Sim>().speed = 0;
        app.update();
        let ranger = g2_rules::rules().defs.iter().position(|d| d.name == "EU Recon Trooper").unwrap();
        let speaking = |app: &mut App| -> Vec<Handle<Sound>> {
            app.world_mut().query::<&AudioPlayer<Sound>>().iter(app.world()).map(|p| p.0.clone()).collect()
        };
        let train = |app: &mut App| {
            app.world_mut().resource_mut::<Sim>().rolled_out = Some(g2_sim::DefId(ranger as u16));
            app.update();
        };
        train(&mut app);
        let unit = speaking(&mut app);
        assert_eq!(unit.len(), 1, "the unit announces itself");
        app.world_mut().resource_mut::<crate::alerts::Alerts>().said = Some(crate::alerts::Kind::Base);
        app.update();
        let announcer = speaking(&mut app);
        assert_eq!(announcer.len(), 1, "one voice at a time");
        assert_ne!(announcer, unit);
        train(&mut app);
        assert_eq!(speaking(&mut app), announcer, "the next unit waits its turn");
        for _ in 0..30 {
            app.update();
        }
        train(&mut app);
        assert_eq!(speaking(&mut app).len(), 2, "and speaks once the news is out");
    }

    /// After a match with many orders, a fresh match (the menu swaps in a new `Sim`) clicks for
    /// its very first order: acknowledgements don't wait for the old match's count.
    #[test]
    fn a_new_match_clicks_from_its_first_order() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins((crate::sim::SimPlugin, SoundPlugin));
        let fresh = || {
            let mut sim = Sim::new(crater_ridge(), None, 3, Sim::players([Faction::Eu, Faction::Gla], false));
            sim.speed = 0;
            sim
        };
        let clicks_for = |app: &mut App, orders: usize| {
            let dozer = {
                let sim = app.world().resource::<Sim>();
                let rules = sim.world.rules;
                sim.world
                    .entities()
                    .find(|e| e.owner == Some(sim.local) && rules.def(e.def).is_constructor())
                    .unwrap()
                    .id
            };
            for k in 0..orders {
                let target = g2_sim::Vec2::from_int(100 + k as i64, 100);
                app.world_mut().resource_mut::<Sim>().order(g2_sim::CommandKind::Move { units: vec![dozer], target });
            }
            app.update();
            let mut q = app.world_mut().query_filtered::<Entity, With<AudioPlayer<Sound>>>();
            let ids: Vec<Entity> = q.iter(app.world()).collect();
            ids.iter().for_each(|&e| {
                app.world_mut().despawn(e);
            });
            ids.len()
        };
        app.insert_resource(fresh());
        app.update();
        for _ in 0..10 {
            assert_eq!(clicks_for(&mut app, 2), 1, "orders given at once click once");
        }
        app.insert_resource(fresh());
        assert_eq!(clicks_for(&mut app, 1), 1, "the new match's first order");
    }

    /// Through the menu: each choice clicks once (Surrender too, though it is also an order),
    /// and a match's cues still queued when the next match starts are dropped, not heard over it.
    #[test]
    fn menu_choices_click_once_and_a_new_match_starts_quiet() {
        use crate::menu::{Act, MenuPlugin, Pending};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .insert_resource(Sim::new(crater_ridge(), None, 3, Sim::players([Faction::Eu, Faction::Gla], false)))
            .init_resource::<crate::input::Selection>()
            .init_resource::<crate::input::Placement>()
            .init_resource::<crate::view::Mirror>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::settings::Settings>()
            .add_plugins((crate::sim::SimPlugin, MenuPlugin { blocking: true }, SoundPlugin));
        // Two frames per choice: the sound runs before the menu applies it, so an order the
        // choice gives is heard on the next frame.
        let act = |app: &mut App, a: Act| {
            app.world_mut().resource_mut::<Pending>().0.push(a);
            let mut n = 0;
            for _ in 0..2 {
                app.update();
                let mut q = app.world_mut().query_filtered::<Entity, With<AudioPlayer<Sound>>>();
                let ids: Vec<Entity> = q.iter(app.world()).collect();
                ids.iter().for_each(|&e| {
                    app.world_mut().despawn(e);
                });
                n += ids.len();
            }
            n
        };
        act(&mut app, Act::Start);
        assert_eq!(act(&mut app, Act::Pause), 1, "pause");
        assert_eq!(act(&mut app, Act::Surrender), 1, "surrender: one click, not two");
        // A blast of the old match still queued (gathered by a fixed step after this frame's
        // sound ran) when the next match is swapped in: the new match must not hear it.
        app.world_mut().resource_mut::<crate::sim::Heard>().0.push((Cue::Blast, None));
        let fresh = Sim::new(crater_ridge(), None, 4, Sim::players([Faction::Eu, Faction::Gla], false));
        crate::menu::swap_world(app.world_mut(), fresh);
        assert!(app.world().resource::<crate::sim::Heard>().0.is_empty(), "the swap dropped the old match's cues");
    }

    /// Letters typed into a lobby field go to the field alone: 'm' doesn't mute, and F1 doesn't
    /// arm the first power (ready, so it would). Once typing ends, M mutes; in the match, F1
    /// arms. Keys arrive as the window sends them, through bevy's input plugin.
    #[test]
    fn typing_in_a_field_takes_the_keys() {
        use crate::menu::{Act, MenuPlugin, Pending, Screen, Ui};
        use bevy::input::ButtonState;
        use bevy::input::keyboard::{Key, KeyboardInput};
        let players = Sim::players([Faction::Eu, Faction::Gla], false);
        let mut sim = Sim::new(crater_ridge(), None, 3, players);
        let drone = sim.world.rules.sciences.iter().position(|s| s.name == "Spy Drone").unwrap() as u16;
        let science = g2_sim::defs::ScienceId(drone);
        sim.world.submit(sim.local, g2_sim::CommandKind::BuyScience { science });
        for _ in 0..sim.world.rules.support_powers(Faction::Eu, None)[0].first_ticks + 30 {
            sim.world.step();
        }
        sim.speed = 0;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), bevy::input::InputPlugin))
            .insert_resource(sim)
            .init_resource::<crate::input::Selection>()
            .init_resource::<crate::input::Placement>()
            .init_resource::<crate::input::PowerAim>()
            .init_resource::<crate::view::Mirror>()
            .init_resource::<crate::settings::Settings>()
            .init_resource::<crate::profile::Profile>()
            .add_plugins((crate::sim::SimPlugin, MenuPlugin { blocking: true }, SoundPlugin))
            .add_systems(Update, crate::input::keyboard.in_set(crate::input::InputSet).run_if(crate::menu::playing));
        let key = |app: &mut App, code: KeyCode, logical: Key| {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                let window = Entity::PLACEHOLDER;
                let (key_code, logical_key) = (code, logical.clone());
                app.world_mut().write_message(KeyboardInput {
                    key_code,
                    logical_key,
                    state,
                    text: None,
                    repeat: false,
                    window,
                });
                app.update();
            }
        };
        let letter = |app: &mut App, code: KeyCode, c: &str| key(app, code, Key::Character(c.into()));
        let state = |app: &App| {
            let w = app.world();
            (w.resource::<Muted>().0, w.resource::<crate::input::PowerAim>().0, w.resource::<Ui>().lobby.name.clone())
        };
        app.world_mut().resource_mut::<Ui>().screen = Screen::Lobby;
        app.world_mut().resource_mut::<Pending>().0.push(Act::Type(Some(crate::lobby::Entry::Name)));
        app.update();
        app.world_mut().resource_mut::<Ui>().lobby.name.clear();
        letter(&mut app, KeyCode::KeyM, "m");
        letter(&mut app, KeyCode::KeyG, "g");
        key(&mut app, KeyCode::F1, Key::F1);
        assert_eq!(state(&app), (false, None, "mg".to_owned()), "typed, not muted, not armed");
        key(&mut app, KeyCode::Enter, Key::Enter);
        letter(&mut app, KeyCode::KeyM, "m");
        assert_eq!(state(&app), (true, None, "mg".to_owned()), "done typing: M mutes");
        app.world_mut().resource_mut::<Ui>().screen = Screen::Match;
        key(&mut app, KeyCode::F1, Key::F1);
        assert_eq!(state(&app).1, Some(0), "in the match, F1 arms the ready power");
    }
}
