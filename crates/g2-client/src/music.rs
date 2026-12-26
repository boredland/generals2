//! The game's own music, written here as notes and synthesized at startup like every other
//! sound (`audio.rs`): a slow theme for the menus, a sparse one for a match and a driving one for its fights, all in D
//! with the lowered second of the maqam-coloured desert scores the setting calls for. Each is
//! a loop: a note's tail past the end is mixed into the beginning, so the repeat has no seam.
//! An imported alpha's menu music replaces the menu theme.
//!
//! The AntiOrcCoalition has two of its own, for a bandura: a calm one in the mode Ukrainian ballads
//! are sung in, and for its fights Mykola Leontovych's "Shchedryk" (1916, in the public domain), the
//! rest of the world's Carol of the Bells, in our own arrangement.

use std::f32::consts::TAU;

/// Half the effects' rate: nothing here is brighter than 8 kHz, and it halves the memory.
const RATE: u32 = 22_050;
/// Peak after normalising, leaving room for the effects on top.
const PEAK: f32 = 0.8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    Menu,
    /// A match while nobody shoots.
    Calm,
    /// A match in a fight.
    Fight,
    /// The AntiOrcCoalition's own two.
    AocCalm,
    AocFight,
}

impl Track {
    /// Volume against the effects, before the options'.
    pub fn level(self) -> f32 {
        match self {
            Track::Menu => 0.8,
            Track::Calm | Track::AocCalm => 0.45,
            Track::Fight | Track::AocFight => 0.5,
        }
    }
}

/// Renders `track` as a looping stereo sound.
pub fn render(track: Track) -> crate::audio::Sound {
    let samples = mix(track);
    crate::audio::Sound::new(samples.into(), 2, RATE).looping(0)
}

/// Equal-tempered pitch, `n` semitones above the D below middle C.
fn pitch(n: i32) -> f32 {
    146.832 * 2f32.powf(n as f32 / 12.0)
}

/// One cycle of a waveform, as harmonic strengths from the fundamental up.
struct Wave(Vec<f32>);

impl Wave {
    fn new(harmonics: &[f32]) -> Wave {
        const N: usize = 2_048;
        let at = |i: usize| {
            let x = i as f32 / N as f32;
            harmonics.iter().enumerate().map(|(h, a)| a * (TAU * (h + 1) as f32 * x).sin()).sum()
        };
        Wave((0..N).map(at).collect())
    }

    /// The wave at `cycles` cycles in.
    fn at(&self, cycles: f32) -> f32 {
        self.0[(cycles.fract() * self.0.len() as f32) as usize % self.0.len()]
    }
}

/// The loop being mixed: interleaved stereo.
struct Mix(Vec<f32>);

impl Mix {
    fn new(secs: f32) -> Mix {
        Mix(vec![0.0; (secs * RATE as f32).round() as usize * 2])
    }

    /// Adds `secs` of `f(t)` from `start` on, at `pan` (-1 left .. 1 right), wrapping past the
    /// end.
    fn add(&mut self, start: f32, secs: f32, pan: f32, mut f: impl FnMut(f32) -> f32) {
        let angle = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
        let (l, r) = (angle.cos(), angle.sin());
        let frames = self.0.len() / 2;
        let from = (start * RATE as f32) as usize;
        for i in 0..(secs * RATE as f32) as usize {
            let v = f(i as f32 / RATE as f32);
            let at = (from + i) % frames * 2;
            self.0[at] += v * l;
            self.0[at + 1] += v * r;
        }
    }
}

/// White noise in -1..1.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

struct Band {
    mix: Mix,
    strings: Wave,
    bass: Wave,
    horn: Wave,
    noise: Noise,
}

impl Band {
    fn new(secs: f32) -> Band {
        Band {
            mix: Mix::new(secs),
            strings: Wave::new(&[1.0, 0.5, 0.33, 0.2, 0.12, 0.07, 0.04]),
            bass: Wave::new(&[1.0, 0.6, 0.25, 0.12]),
            horn: Wave::new(&[0.8, 1.0, 0.7, 0.45, 0.25, 0.12, 0.06]),
            noise: Noise(0x2545_f491),
        }
    }

    /// A held string chord: each note three players, slightly apart in tune and place.
    fn strings(&mut self, start: f32, secs: f32, notes: &[i32], gain: f32) {
        for (k, &n) in notes.iter().enumerate() {
            for (cents, pan) in [(-0.004, -0.6), (0.0, 0.1 * k as f32), (0.005, 0.6)] {
                let f = pitch(n) * (1.0 + cents);
                let wave = &self.strings;
                self.mix.add(start, secs + 1.2, pan, |t| {
                    let swell = (t / 0.7).min(1.0) * if t > secs { (1.0 - (t - secs) / 1.2).max(0.0) } else { 1.0 };
                    wave.at(f * t) * swell * swell * gain
                });
            }
        }
    }

    fn bass(&mut self, start: f32, n: i32, gain: f32) {
        let (f, wave) = (pitch(n), &self.bass);
        self.mix.add(start, 0.9, 0.0, |t| wave.at(f * t) * (t / 0.006).min(1.0) * (-t * 4.5).exp() * gain);
    }

    /// A horn line's note, with a little vibrato once it has settled.
    fn horn(&mut self, start: f32, secs: f32, n: i32, gain: f32) {
        let (f, wave) = (pitch(n), &self.horn);
        self.mix.add(start, secs + 0.3, -0.25, |t| {
            let bend = 0.6 * (t / 0.8).min(1.0) * (TAU * 5.0 * t).sin() / TAU;
            let shape = (t / 0.08).min(1.0) * if t > secs { (1.0 - (t - secs) / 0.3).max(0.0) } else { 1.0 };
            wave.at(f * t + bend * 0.05 + 1.0) * shape * gain
        });
    }

    /// A plucked string (Karplus-Strong): a burst of noise going round a short delay line.
    fn pluck(&mut self, start: f32, n: i32, pan: f32, gain: f32) {
        let len = (RATE as f32 / pitch(n)).round().max(2.0) as usize;
        let mut line: Vec<f32> = (0..len).map(|_| self.noise.next()).collect();
        let mut i = 0;
        self.mix.add(start, 1.6, pan, |t| {
            let next = (i + 1) % len;
            let v = line[i];
            line[i] = (line[i] + line[next]) * 0.4965;
            i = next;
            v * gain * (1.0 - t / 1.6)
        });
    }

    /// A big frame drum: a falling thump under a slap of dull noise.
    fn drum(&mut self, start: f32, gain: f32, pan: f32) {
        let noise = &mut self.noise;
        let mut dull = 0.0;
        self.mix.add(start, 0.8, pan, |t| {
            dull += 0.12 * (noise.next() - dull);
            // The phase of a tone falling from 110 to 48 Hz.
            let cycles = 48.0 * t + 62.0 / 18.0 * (1.0 - (-t * 18.0).exp());
            (TAU * cycles).sin() * (-t * 7.0).exp() * gain + dull * (-t * 28.0).exp() * gain * 1.5
        });
    }

    /// A bandura's note: a pluck with its octave beside it. Its many strings ring on.
    fn bandura(&mut self, start: f32, n: i32, gain: f32) {
        self.pluck(start, n, 0.3, gain);
        self.pluck(start + 0.012, n + 12, -0.25, gain * 0.45);
    }

    /// A wooden flute's note: nearly a pure tone, with breath in it.
    fn flute(&mut self, start: f32, secs: f32, n: i32, gain: f32) {
        let f = pitch(n);
        let noise = &mut self.noise;
        let mut breath = 0.0;
        self.mix.add(start, secs + 0.2, -0.3, |t| {
            breath += 0.3 * (noise.next() - breath);
            let shape = (t / 0.06).min(1.0) * if t > secs { (1.0 - (t - secs) / 0.2).max(0.0) } else { 1.0 };
            let bend = 0.05 * (t / 0.6).min(1.0) * (TAU * 5.4 * t).sin();
            let tone = (TAU * f * t + bend).sin() + 0.18 * (2.0 * TAU * f * t).sin();
            (tone + breath * 0.25) * shape * gain
        });
    }

    fn shaker(&mut self, start: f32, gain: f32) {
        let noise = &mut self.noise;
        let mut last = 0.0;
        self.mix.add(start, 0.09, 0.45, |t| {
            let n = noise.next();
            let bright = n - last;
            last = n;
            bright * (t / 0.01).min(1.0) * (-t * 45.0).exp() * gain
        });
    }
}

/// The chords, as (bass, notes above it), a minor home with the lowered second leaning on it.
const HOME: (i32, [i32; 3]) = (-12, [0, 3, 7]);
const FLAT_TWO: (i32, [i32; 3]) = (-11, [1, 5, 8]);
const SEVEN: (i32, [i32; 3]) = (-14, [-2, 3, 7]);
const SIX: (i32, [i32; 3]) = (-16, [-4, 3, 8]);
const FOUR: (i32, [i32; 3]) = (-19, [-2, 5, 8]);
const FIVE: (i32, [i32; 3]) = (-17, [-5, 1, 7]);

fn mix(track: Track) -> Vec<f32> {
    let band = match track {
        Track::Menu => menu(),
        Track::Calm => calm(),
        Track::Fight => battle(),
        Track::AocCalm => ballad(),
        Track::AocFight => shchedryk(),
    };
    let mut s = band.mix.0;
    let peak = s.iter().fold(0f32, |m, v| m.max(v.abs())).max(1e-6);
    // Loud moments are rounded off rather than setting the level of all the rest.
    s.iter_mut().for_each(|v| *v = (*v / peak * 1.8).tanh() / 1.8f32.tanh() * PEAK);
    s
}

/// 16 bars at 66 beats a minute: held strings, a far drum, an oud's answer to a horn call.
fn menu() -> Band {
    let beat = 60.0 / 66.0;
    let bar = 4.0 * beat;
    let mut b = Band::new(16.0 * bar);
    let chords = [HOME, HOME, SIX, SEVEN, HOME, FLAT_TWO, SEVEN, HOME];
    for (k, (root, notes)) in chords.into_iter().enumerate() {
        let at = 2.0 * bar * k as f32;
        b.strings(at, 2.0 * bar, &notes, 0.05);
        b.strings(at, 2.0 * bar, &[root], 0.07);
        b.drum(at, 0.5, -0.1);
        b.drum(at + 3.5 * beat, 0.2, 0.2);
        b.drum(at + bar, 0.35, 0.1);
    }
    // The call, twice, the second time ending home.
    for (from, last) in [(4.0, 1), (12.0, 0)] {
        for (at, len, n) in
            [(0.0, 1.5, 7), (1.5, 0.5, 8), (2.0, 2.0, 7), (4.0, 1.0, 5), (5.0, 1.0, 3), (6.0, 2.0, last)]
        {
            b.horn(from * bar + at * beat, len * beat * 0.95, n, 0.1);
        }
    }
    let answer = [
        (0.0, 12),
        (0.5, 13),
        (1.0, 12),
        (1.75, 10),
        (2.0, 8),
        (2.5, 7),
        (3.0, 8),
        (3.5, 7),
        (4.0, 3),
        (5.0, 1),
        (6.0, 0),
    ];
    for from in [0.0, 6.0, 8.0, 14.0] {
        for (at, n) in answer {
            b.pluck(from * bar + at * beat, n, 0.35, 0.2);
        }
    }
    b
}

/// 20 bars at 80 beats a minute: low strings, a pulse in the bass, the oud thinking aloud, and a
/// far drum: room to build a base in.
fn calm() -> Band {
    let beat = 60.0 / 80.0;
    let bar = 4.0 * beat;
    let mut b = Band::new(20.0 * bar);
    let chords = [HOME, SIX, HOME, FLAT_TWO, HOME, FOUR, SEVEN, HOME, SIX, FIVE];
    for (k, (root, notes)) in chords.into_iter().enumerate() {
        let at = 2.0 * bar * k as f32;
        b.strings(at, 2.0 * bar, &notes, 0.045);
        b.strings(at, 2.0 * bar, &[root], 0.05);
        for e in [0.0, 3.0, 4.0, 5.5, 7.0] {
            b.bass(at + e * beat, root, if e == 0.0 { 0.22 } else { 0.12 });
        }
        b.drum(at, 0.3, -0.2);
        if k % 2 == 1 {
            b.drum(at + 6.5 * beat, 0.15, 0.3);
        }
        for e in 0..8 {
            b.shaker(at + (e as f32 + 0.5) * beat, 0.04);
        }
    }
    let ask = [(0.0, 0), (0.5, 1), (1.5, 0), (3.0, -2), (4.0, 3), (5.5, 1), (6.0, 0)];
    let tell = [(0.0, 7), (1.0, 8), (1.5, 7), (2.5, 5), (3.0, 3), (4.5, 5), (5.0, 3), (6.0, 1)];
    for (from, figure) in [(2.0, &ask[..]), (6.0, &tell), (8.0, &ask), (12.0, &tell), (14.0, &tell), (18.0, &ask)] {
        for &(at, n) in figure {
            b.pluck(from * bar + at * beat, n + 12, 0.35, 0.18);
        }
    }
    // One long call over the second half.
    for (at, len, n) in [(0.0, 3.0, 7), (3.0, 1.0, 5), (4.0, 4.0, 3)] {
        b.horn(10.0 * bar + at * beat, len * beat * 0.95, n, 0.06);
    }
    b
}

/// 32 bars at 100 beats a minute: drums and a running bass throughout, strings over them, the
/// oud's figure in the quiet half, the horns in the other.
fn battle() -> Band {
    let beat = 60.0 / 100.0;
    let bar = 4.0 * beat;
    let mut b = Band::new(32.0 * bar);
    let chords = [HOME, HOME, FLAT_TWO, HOME, SIX, SEVEN, FOUR, FIVE];
    for k in 0..32 {
        let at = bar * k as f32;
        let (root, notes) = chords[k / 2 % chords.len()];
        let full = k >= 16;
        if k % 2 == 0 {
            b.strings(at, 2.0 * bar, &notes, if full { 0.05 } else { 0.035 });
        }
        // The bass runs in eighths, leaning on the off-beats of a 3 + 3 + 2 bar.
        for e in 0..8 {
            let gain = if matches!(e, 0 | 3 | 6) { 0.26 } else { 0.13 };
            b.bass(at + e as f32 * beat / 2.0, if e == 7 { root + 12 } else { root }, gain);
        }
        for (e, gain) in [(0.0, 0.6), (1.5, 0.4), (3.0, 0.45)] {
            b.drum(at + e * beat, gain, -0.1);
        }
        if full || k % 4 == 3 {
            for e in [2.5, 3.5, 3.75] {
                b.drum(at + e * beat, 0.25, 0.3);
            }
        }
        for e in 0..8 {
            b.shaker(at + e as f32 * beat / 2.0, if e % 2 == 1 { 0.12 } else { 0.06 });
        }
    }
    let figure = [(0.0, 0), (0.75, 1), (1.5, 3), (2.0, 1), (3.0, 0), (4.0, 7), (4.75, 8), (5.5, 7), (6.0, 5), (7.0, 3)];
    for from in [0.0, 2.0, 6.0, 8.0, 10.0, 14.0] {
        for (at, n) in figure {
            b.pluck(from * bar + at * beat, n + 12, 0.4, 0.16);
        }
    }
    for (from, line) in [
        (16.0, [(0.0, 3.0, 7), (3.0, 1.0, 8), (4.0, 4.0, 7)]),
        (20.0, [(0.0, 3.0, 8), (3.0, 1.0, 7), (4.0, 4.0, 5)]),
        (24.0, [(0.0, 3.0, 8), (3.0, 1.0, 10), (4.0, 4.0, 12)]),
        (28.0, [(0.0, 3.0, 10), (3.0, 1.0, 8), (4.0, 4.0, 7)]),
    ] {
        for (at, len, n) in line {
            b.horn(from * bar + at * beat, len * beat * 0.95, n, 0.11);
            b.horn(from * bar + at * beat, len * beat * 0.95, n - 12, 0.08);
        }
    }
    b
}

/// 18 bars at 72 beats a minute, minor with a raised fourth, whose second step is a major chord: a
/// bandura under a flute, and the four notes of `shchedryk` going by far off.
fn ballad() -> Band {
    const TWO: (i32, [i32; 3]) = (-10, [2, 6, 9]);
    let beat = 60.0 / 72.0;
    let bar = 4.0 * beat;
    let mut b = Band::new(18.0 * bar);
    let chords = [HOME, TWO, HOME, SEVEN, HOME, TWO, SIX, TWO, HOME];
    for (k, (root, notes)) in chords.into_iter().enumerate() {
        let at = 2.0 * bar * k as f32;
        b.strings(at, 2.0 * bar, &notes, 0.04);
        b.strings(at, 2.0 * bar, &[root], 0.05);
        b.bass(at, root, 0.2);
        b.bass(at + bar, root, 0.14);
        b.drum(at, 0.22, -0.2);
        // Broken chords, up and down again.
        for (e, i) in [0usize, 1, 2, 3, 2, 1, 2, 3, 0, 1, 2, 3, 2, 1, 2, 1].into_iter().enumerate() {
            let n = if i == 3 { notes[0] + 12 } else { notes[i] };
            b.bandura(at + e as f32 * beat / 2.0, n, if e % 4 == 0 { 0.11 } else { 0.07 });
        }
    }
    // In beats, and how long each is held.
    let song = [
        (0.0, 1.5, 7),
        (1.5, 0.5, 9),
        (2.0, 1.0, 10),
        (3.0, 1.0, 9),
        (4.0, 0.5, 7),
        (4.5, 0.5, 6),
        (5.0, 2.5, 7),
        (8.0, 1.0, 6),
        (9.0, 0.5, 7),
        (9.5, 0.5, 9),
        (10.0, 1.0, 6),
        (11.0, 1.0, 3),
        (12.0, 1.0, 2),
        (13.0, 2.5, 0),
    ];
    for from in [2.0, 8.0] {
        for (at, len, n) in song {
            b.flute(from * bar + at * beat, len * beat * 0.95, n + 12, 0.075);
        }
    }
    for k in 0..4 {
        for (at, n) in BELLS {
            b.bandura(14.0 * bar + (k as f32 * 3.0 + at) * beat, n + 12, 0.12);
        }
    }
    b
}

/// The four notes "Shchedryk" is made of, by the beat of a bar of three.
const BELLS: [(f32, i32); 4] = [(0.0, 3), (1.0, 2), (1.5, 3), (2.0, 0)];

/// 56 bars of three at 150 beats a minute: the four notes from first to last, over a bass that
/// steps down under them; the drums come in, then the strings, then the horns.
fn shchedryk() -> Band {
    let beat = 60.0 / 150.0;
    let bar = 3.0 * beat;
    let mut b = Band::new(56.0 * bar);
    let steps = [HOME, (-14, [-2, 2, 7]), SIX, (-17, [-5, -1, 2])];
    for k in 0..56 {
        let at = bar * k as f32;
        let (root, notes) = steps[k / 2 % 4];
        let part = k / 8;
        for (t, n) in BELLS {
            b.bandura(at + t * beat, n + 12, if t == 0.0 { 0.2 } else { 0.14 });
            if matches!(part, 2 | 4 | 6) {
                b.pluck(at + t * beat, n + 24, -0.4, 0.09);
            }
        }
        if part >= 1 {
            for (t, gain) in [(0.0, 0.28), (1.0, 0.13), (1.5, 0.13), (2.0, 0.2)] {
                b.bass(at + t * beat, root, gain);
            }
        }
        b.drum(at, if part == 0 { 0.35 } else { 0.6 }, -0.1);
        if part >= 1 {
            b.drum(at + 1.5 * beat, 0.32, 0.2);
            b.drum(at + 2.0 * beat, 0.4, -0.2);
        }
        if part >= 2 && k % 4 == 3 {
            for t in [1.0, 1.25, 1.75, 2.25, 2.5, 2.75] {
                b.drum(at + t * beat, 0.26, 0.35);
            }
        }
        for e in 0..6 {
            b.shaker(at + e as f32 * beat / 2.0, if e % 2 == 1 { 0.05 } else { 0.1 });
        }
        if part >= 2 && k % 2 == 0 {
            b.strings(at, 2.0 * bar, &notes, 0.045);
        }
    }
    // Over it a line that falls as the bass does, then a run up to its top.
    let falls = [(0.0, 6.0, 12), (6.0, 6.0, 10), (12.0, 6.0, 8), (18.0, 3.0, 7), (21.0, 3.0, 11)];
    for from in [24.0, 40.0, 48.0] {
        for (at, len, n) in falls {
            b.horn(from * bar + at * beat, len * beat * 0.95, n, 0.09);
            b.horn(from * bar + at * beat, len * beat * 0.95, n - 12, 0.07);
        }
    }
    for from in [32.0, 36.0] {
        for (k, n) in [7, 9, 11, 12, 14, 15, 14, 12, 11, 12, 14, 7].into_iter().enumerate() {
            let at = from * bar + k as f32 * beat;
            b.horn(at, beat * 0.9, n, 0.1);
            b.bandura(at, n + 12, 0.12);
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All tracks are music-length, never clip, are never silent for a second, and repeat
    /// without a click: the step over the seam is no bigger than steps elsewhere.
    #[test]
    fn the_tracks_are_clean_loops() {
        for track in [Track::Menu, Track::Calm, Track::Fight, Track::AocCalm, Track::AocFight] {
            let s = mix(track);
            let secs = s.len() as f32 / 2.0 / RATE as f32;
            assert!((50.0..90.0).contains(&secs), "{track:?}: {secs} s");
            assert!(s.iter().all(|v| v.is_finite() && v.abs() <= PEAK), "{track:?} clips");
            for (k, second) in s.chunks(RATE as usize * 2).enumerate() {
                let rms = (second.iter().map(|v| v * v).sum::<f32>() / second.len() as f32).sqrt();
                assert!(rms > 0.01, "{track:?} falls silent at {k} s (rms {rms})");
            }
            let left: Vec<f32> = s.iter().step_by(2).copied().collect();
            let widest = left.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0f32, f32::max);
            assert!((left[0] - left[left.len() - 1]).abs() <= widest, "{track:?} clicks at its seam");
        }
    }
}
