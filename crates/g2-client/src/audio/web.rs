//! Playing sounds in a browser. Bevy's own audio mixes on the game's thread there, a few hundredths
//! of a second ahead: a slow frame tears it, and it stays torn until its clock has caught up.
//! Here each sound is handed to the browser, which mixes them on a thread of its own; a slow
//! frame can only start one late. The rest of the game sees what it sees of Bevy's: an
//! `AudioPlayer` gets an `AudioSink`, and a sound that is over despawns if it was to.

use std::collections::BTreeMap;
use std::f32::consts::FRAC_1_SQRT_2;
use std::sync::{Arc, Weak};

use bevy::audio::{AudioPlayer, PlaybackMode, PlaybackSettings, Volume};
use bevy::prelude::*;
use send_wrapper::SendWrapper;
use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, GainNode};

use super::Sound;

/// Seconds (time constant) a change of volume and a cut-off sound take, so neither clicks.
const SMOOTH: f64 = 0.005;

pub fn build(app: &mut App) {
    app.add_systems(PreStartup, open).add_systems(PostUpdate, (clear, play).chain());
}

/// The page's audio, and the sounds the browser has a copy of, by the address of their samples.
/// The `Weak` keeps an address from being used again while it is listed.
#[derive(Resource)]
struct Output(SendWrapper<(AudioContext, Buffers)>);

type Buffers = BTreeMap<usize, (Weak<[f32]>, AudioBuffer)>;

fn open(mut commands: Commands) {
    match AudioContext::new() {
        Ok(context) => commands.insert_resource(Output(SendWrapper::new((context, Buffers::new())))),
        Err(e) => warn!("no sound: {e:?}"),
    }
}

/// A sound that is playing. Dropping it, with its entity, stops it.
#[derive(Component)]
pub struct AudioSink(SendWrapper<Voice>);

struct Voice {
    context: AudioContext,
    source: AudioBufferSourceNode,
    gain: GainNode,
    /// What a stereo sound is turned down by, as `Sound`'s centred pan does.
    level: f32,
    /// When it is over, by the context's clock; a loop never is.
    ends: Option<f64>,
}

impl AudioSink {
    pub fn set_volume(&mut self, volume: Volume) {
        let v = &self.0;
        let to = volume.to_linear() * v.level;
        let _ = v.gain.gain().set_target_at_time(to, v.context.current_time(), SMOOTH);
    }

    fn over(&self) -> bool {
        self.0.ends.is_some_and(|t| self.0.context.current_time() > t)
    }
}

impl Drop for Voice {
    fn drop(&mut self) {
        let now = self.context.current_time();
        let _ = self.gain.gain().set_target_at_time(0.0, now, SMOOTH);
        #[allow(deprecated)] // `stop` moved to a parent interface; this is the same call.
        let _ = self.source.stop_with_when(now + 8.0 * SMOOTH);
    }
}

/// The browser's copy of `sound`'s samples, made when it is first played.
fn buffer(context: &AudioContext, buffers: &mut Buffers, sound: &Sound) -> Option<AudioBuffer> {
    let key = sound.samples.as_ptr() as usize;
    if let Some((_, b)) = buffers.get(&key) {
        return Some(b.clone());
    }
    // Lines are decoded anew each time they are said.
    buffers.retain(|_, (samples, _)| samples.strong_count() > 0);
    let channels = usize::from(sound.channels);
    let made = context.create_buffer(channels as u32, sound.frames() as u32, sound.rate as f32).ok()?;
    if channels == 1 {
        made.copy_to_channel(&sound.samples, 0).ok()?;
    } else {
        for c in 0..channels {
            let one: Vec<f32> = sound.samples.iter().skip(c).step_by(channels).copied().collect();
            made.copy_to_channel(&one, c as i32).ok()?;
        }
    }
    buffers.insert(key, (Arc::downgrade(&sound.samples), made.clone()));
    Some(made)
}

fn start(context: &AudioContext, buffers: &mut Buffers, sound: &Sound, volume: f32) -> Option<Voice> {
    let buffer = buffer(context, buffers, sound)?;
    let source = context.create_buffer_source().ok()?;
    source.set_buffer(Some(&buffer));
    // The same samples at another pitch have a rate of their own.
    source.playback_rate().set_value(sound.rate as f32 / buffer.sample_rate());
    let gain = context.create_gain().ok()?;
    let level = if sound.channels == 1 {
        // It pans a mono sound at constant power, as `Sound`'s own decoder does.
        let pan = context.create_stereo_panner().ok()?;
        pan.pan().set_value(sound.pan);
        source.connect_with_audio_node(&pan).ok()?;
        pan.connect_with_audio_node(&gain).ok()?;
        1.0
    } else {
        source.connect_with_audio_node(&gain).ok()?;
        FRAC_1_SQRT_2
    };
    gain.gain().set_value(volume * level);
    gain.connect_with_audio_node(&context.destination()).ok()?;
    if let Some(from) = sound.loop_from {
        source.set_loop(true);
        source.set_loop_start(from as f64 / f64::from(buffer.sample_rate()));
        source.set_loop_end(buffer.duration());
    }
    source.start().ok()?;
    let ends = sound.loop_from.is_none().then(|| context.current_time() + f64::from(sound.secs()) + 0.1);
    Some(Voice { context: context.clone(), source, gain, level, ends })
}

type Waiting = (With<AudioPlayer<Sound>>, Without<AudioSink>);

fn play(
    mut commands: Commands,
    output: Option<ResMut<Output>>,
    sounds: Res<Assets<Sound>>,
    waiting: Query<(Entity, &AudioPlayer<Sound>, &PlaybackSettings), Waiting>,
) {
    let Some(mut output) = output else { return };
    let (context, buffers) = &mut *output.0;
    for (e, player, settings) in &waiting {
        let Some(sound) = sounds.get(&player.0) else { continue };
        // Until the browser lets the page be heard its clock stands, and all that was started
        // would sound at once when it does: only what goes on (music) waits for that.
        let heard = context.state() == AudioContextState::Running || sound.loop_from.is_some();
        let voice = heard.then(|| start(context, buffers, sound, settings.volume.to_linear())).flatten();
        match voice {
            Some(v) => drop(commands.entity(e).try_insert(AudioSink(SendWrapper::new(v)))),
            None => commands.entity(e).try_despawn(),
        }
    }
}

fn clear(mut commands: Commands, playing: Query<(Entity, &AudioSink, &PlaybackSettings)>) {
    for (e, sink, settings) in &playing {
        if matches!(settings.mode, PlaybackMode::Despawn) && sink.over() {
            commands.entity(e).try_despawn();
        }
    }
}
