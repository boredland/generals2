//! The synthesized cues: each a fraction of a second of filtered noise, sine sweeps and
//! envelopes, the same on every run. They stand in until the recordings are there
//! (`sound/effects.pack`), and for what has none.

use super::{Cue, Engine, Gun, RATE};

/// Renders `cue`, normalised to a peak of 0.9 so no sound clips on its own.
pub fn synth(cue: Cue) -> Vec<f32> {
    let mut noise = Noise(0x9e37_79b9 ^ cue_seed(cue));
    let mut s = match cue {
        // A crack: bright noise with a 15 ms decay, over a short 900 Hz snap.
        Cue::Shot(Gun::Rifle) => render(0.12, |t, _| {
            let n = noise.next();
            (n * 0.8 + sine(900.0, t) * 0.3) * env(t, 0.001, 0.015)
        }),
        // Three heavier rounds close together.
        Cue::Shot(Gun::Machine) => {
            let mut lp = Lowpass::new(3_200.0);
            render(0.26, |t, _| {
                let u = t % 0.07;
                let on = if t < 0.21 { 1.0 } else { 0.0 };
                (lp.apply(noise.next()) * 1.6 * env(u, 0.001, 0.018) + sine(160.0, u) * env(u, 0.001, 0.025) * 0.7) * on
            })
        }
        // Nine light rounds, too close together to count.
        Cue::Shot(Gun::Gatling) => {
            let mut lp = Lowpass::new(2_600.0);
            render(0.42, |t, _| {
                let u = t % 0.04;
                let on = if t < 0.36 { 1.0 } else { 0.0 };
                (lp.apply(noise.next()) * 1.5 * env(u, 0.001, 0.012) + sine(130.0, u) * env(u, 0.001, 0.018) * 0.8) * on
            })
        }
        // The rifle's crack, bigger, and what comes back from the hills.
        Cue::Shot(Gun::Sniper) => {
            let mut lp = Lowpass::new(1_400.0);
            render(0.9, |t, _| {
                let n = noise.next();
                let echo = lp.apply(n) * (env(t, 0.03, 0.25) * 0.5);
                n * env(t, 0.001, 0.03) + sine_sweep(170.0, 70.0, 0.1, t) * env(t, 0.001, 0.07) * 0.8 + echo
            })
        }
        // A sine dropping 90 to 45 Hz under low-passed noise.
        Cue::Shot(Gun::Cannon) => {
            let mut lp = Lowpass::new(1_200.0);
            render(0.4, |t, _| {
                let thump = sine_sweep(90.0, 45.0, 0.25, t) * env(t, 0.002, 0.12);
                thump + lp.apply(noise.next()) * env(t, 0.001, 0.05) * 1.2
            })
        }
        // The cannon's big brother: lower, longer.
        Cue::Shot(Gun::Heavy) => {
            let mut lp = Lowpass::new(900.0);
            render(0.7, |t, _| {
                let thump = sine_sweep(75.0, 36.0, 0.35, t) * env(t, 0.002, 0.2);
                thump + lp.apply(noise.next()) * env(t, 0.001, 0.09) * 1.4
            })
        }
        // A pop, then the motor: noise that brightens as it leaves and dies away.
        Cue::Shot(Gun::Rocket) => {
            let mut lp = Lowpass::new(800.0);
            render(0.75, |t, _| {
                lp.set(700.0 + 3_800.0 * (t / 0.18).min(1.0) * (-t * 2.5).exp());
                let motor = lp.apply(noise.next()) * env(t, 0.05, 0.22) * 1.5;
                motor + sine_sweep(140.0, 60.0, 0.1, t) * env(t, 0.002, 0.05) * 0.7
            })
        }
        // A roar without an edge, flickering.
        Cue::Shot(Gun::Flame) => {
            let mut lp = Lowpass::new(900.0);
            render(0.5, |t, _| {
                lp.set(700.0 + 350.0 * sine(11.0, t));
                lp.apply(noise.next()) * (t / 0.12).min(1.0) * ((0.5 - t) / 0.3).clamp(0.0, 1.0)
            })
        }
        // A hiss: what a low-pass leaves out.
        Cue::Shot(Gun::Spray) => {
            let mut lp = Lowpass::new(3_000.0);
            render(0.45, |t, _| {
                let n = noise.next();
                (n - lp.apply(n)) * (t / 0.08).min(1.0) * ((0.45 - t) / 0.25).clamp(0.0, 1.0) * 0.8
            })
        }
        // A falling tone, bright with harmonics, and the crackle it leaves.
        Cue::Shot(Gun::Laser) => render(0.28, |t, _| {
            let tone = sine_sweep(2_400.0, 500.0, 0.18, t) + sine_sweep(3_620.0, 760.0, 0.18, t) * 0.5;
            tone * env(t, 0.002, 0.07) + noise.next() * env(t, 0.001, 0.012) * 0.5
        }),
        // A crack, and a tone that falls away under it.
        Cue::Shot(Gun::Rail) => render(0.5, |t, _| {
            let tone = sine_sweep(1_800.0, 90.0, 0.25, t) * env(t, 0.002, 0.12);
            tone + noise.next() * env(t, 0.001, 0.02) + sine_sweep(110.0, 45.0, 0.2, t) * env(t, 0.002, 0.12)
        }),
        // A wavering hum.
        Cue::Shot(Gun::Pulse) => render(0.5, |t, _| {
            let hum = sine(110.0, t) + sine(220.0, t) * 0.6 + sine(331.0, t) * 0.4;
            hum * (0.6 + 0.4 * sine(23.0, t)) * (t / 0.1).min(1.0) * ((0.5 - t) / 0.25).clamp(0.0, 1.0)
        }),
        // A howitzer: deeper and longer than the cannon, with a ringing tail.
        Cue::Launch => {
            let mut lp = Lowpass::new(700.0);
            render(0.7, |t, _| {
                sine_sweep(70.0, 35.0, 0.4, t) * env(t, 0.003, 0.2) + lp.apply(noise.next()) * env(t, 0.002, 0.12) * 1.4
            })
        }
        // A round going off on what it hit: a sharp slap, a short thud under it and metal shaken.
        Cue::Burst => {
            let mut lp = Lowpass::new(3_000.0);
            render(0.6, |t, _| {
                lp.set(3_000.0 * (-t * 9.0).exp() + 250.0);
                let slap = lp.apply(noise.next()) * env(t, 0.001, 0.12) * 2.0;
                let plate = (sine(410.0, t) + sine(655.0, t) * 0.6) * env(t, 0.002, 0.06) * 0.2;
                slap + plate + sine_sweep(105.0, 48.0, 0.2, t) * env(t, 0.002, 0.11) * 0.8
            })
        }
        // A tick, then the whine of a bullet glancing off, falling as it goes.
        Cue::Ping => render(0.3, |t, _| {
            let whine = sine_sweep(3_100.0, 1_700.0, 0.28, t) * env(t, 0.004, 0.08);
            whine * 0.6 + noise.next() * env(t, 0.0005, 0.006)
        }),
        // A shell landing: rumbling noise that closes down from bright to dark.
        Cue::Blast => {
            let mut lp = Lowpass::new(2_500.0);
            render(1.1, |t, _| {
                lp.set(2_500.0 * (-t * 4.0).exp() + 150.0);
                lp.apply(noise.next()) * env(t, 0.004, 0.35) * 2.0 + sine_sweep(55.0, 30.0, 0.6, t) * env(t, 0.005, 0.3)
            })
        }
        // Heavier than any shell: a crack, a fall below hearing, and a long rolling tail.
        Cue::Strike => {
            let (mut lp, mut roll) = (Lowpass::new(4_000.0), Lowpass::new(220.0));
            render(2.6, |t, _| {
                lp.set(4_000.0 * (-t * 5.0).exp() + 120.0);
                let crack = lp.apply(noise.next()) * env(t, 0.003, 0.4) * 2.2;
                let tail = roll.apply(noise.next()) * env(t, 0.25, 0.8) * (1.0 + 0.4 * sine(3.0, t)) * 2.5;
                crack + tail + sine_sweep(60.0, 24.0, 0.9, t) * env(t, 0.004, 0.55) * 1.2
            })
        }
        // Under the tracks: a dull thud and kit giving way.
        Cue::Crush => {
            let mut lp = Lowpass::new(700.0);
            render(0.4, |t, _| {
                let give = lp.apply(noise.next()) * (env(t, 0.002, 0.05) + env((t - 0.09).max(0.0), 0.004, 0.07));
                give * 1.8 + sine_sweep(95.0, 42.0, 0.2, t) * env(t, 0.003, 0.1) * 0.8
            })
        }
        // Two axles over a joint, and the weight behind them rolling on until the next.
        Cue::Rails => {
            let (mut lp, mut low) = (Lowpass::new(1_500.0), Lowpass::new(170.0));
            render(0.95, |t, _| {
                let knock = |t: f32| if t < 0.0 { 0.0 } else { env(t, 0.002, 0.028) };
                let n = lp.apply(noise.next());
                let iron = |t: f32| (n * 1.3 + sine(210.0, t) * 0.5 + sine(94.0, t) * 0.7) * knock(t);
                let swell = (t / 0.25).min(1.0) * ((0.95 - t) / 0.45).clamp(0.0, 1.0);
                iron(t) + iron(t - 0.085) * 0.8 + low.apply(noise.next()) * swell * 2.6
            })
        }
        // A diesel's horn: a chord of three reeds that swells, holds and stops.
        Cue::Horn => render(1.5, |t, _| {
            let reed = |f: f32| sine(f, t) + sine(2.0 * f, t) * 0.55 + sine(3.0 * f, t) * 0.3;
            let breath = (t / 0.07).min(1.0) * ((1.5 - t) / 0.18).clamp(0.0, 1.0);
            (reed(277.0) + reed(330.0) * 0.9 + reed(415.0) * 0.7) * breath * (0.94 + 0.06 * sine(5.0, t)) * 0.4
        }),
        // A grunt: a falling buzz, as through a mouth.
        Cue::Fall => {
            let mut lp = Lowpass::new(900.0);
            render(0.35, |t, _| {
                let f = 210.0 - 260.0 * t;
                let throat = (0..6).map(|k| sine(f * (k + 1) as f32, t) / (k + 1) as f32).sum::<f32>();
                lp.apply(throat + noise.next() * 0.2) * env(t, 0.03, 0.1)
            })
        }
        // A machine setting off: what turns over in it, quickening.
        Cue::Off(engine) => {
            let (low, high, cut) = match engine {
                Engine::Tracks => (28.0, 46.0, 420.0),
                Engine::Wheels => (38.0, 70.0, 600.0),
                Engine::Bike => (60.0, 150.0, 1_200.0),
                Engine::Rotor => (11.0, 14.0, 500.0),
                Engine::Drone => (140.0, 320.0, 3_000.0),
                Engine::Bees => (190.0, 230.0, 2_000.0),
                Engine::Jet => (90.0, 240.0, 1_800.0),
                Engine::Boat => (30.0, 80.0, 700.0),
                Engine::Duck => (420.0, 300.0, 2_500.0),
            };
            let mut lp = Lowpass::new(cut);
            render(1.4, |t, _| {
                let beat = 0.5 + 0.5 * sine_sweep(low, high, 0.9, t);
                lp.apply(noise.next()) * beat * (t / 0.25).min(1.0) * ((1.4 - t) / 0.7).clamp(0.0, 1.0)
            })
        }
        // Small propellers screaming higher until something stops them.
        Cue::Dive => {
            let mut lp = Lowpass::new(4_000.0);
            render(0.9, |t, _| {
                let scream = (1..5).map(|k| sine_sweep(230.0, 520.0, 0.9, t * k as f32) / k as f32).sum::<f32>();
                (scream + lp.apply(noise.next()) * 0.4)
                    * (t / 0.7).min(1.0).powi(2)
                    * ((0.9 - t) / 0.06).clamp(0.0, 1.0)
            })
        }
        // A whistle that slides away under hash.
        Cue::Static => {
            let mut lp = Lowpass::new(3_500.0);
            render(1.2, |t, _| {
                let hash = lp.apply(noise.next()) * (0.5 + 0.5 * sine(7.0, t) * sine(31.0, t));
                (hash + sine_sweep(2_600.0, 500.0, 0.7, t) * 0.35)
                    * (t / 0.02).min(1.0)
                    * ((1.2 - t) / 0.5).clamp(0.0, 1.0)
            })
        }
        // A vehicle lost: a crunch, then debris.
        Cue::Kill { building: false } => {
            let (mut lp, mut debris_lp) = (Lowpass::new(1_200.0), Lowpass::new(2_500.0));
            render(0.7, |t, _| {
                let crunch = lp.apply(noise.next()) * env(t, 0.002, 0.18) * 1.6;
                let rattle = if (t * 37.0).fract() < 0.08 { noise.next() } else { 0.0 };
                let debris = debris_lp.apply(rattle) * 0.8 * env(t, 0.1, 0.25);
                crunch + debris + sine_sweep(120.0, 50.0, 0.3, t) * env(t, 0.002, 0.15) * 0.6
            })
        }
        // A building collapsing: a long, low roar.
        Cue::Kill { building: true } => {
            let mut lp = Lowpass::new(900.0);
            render(1.6, |t, _| {
                lp.set(900.0 * (-t * 1.5).exp() + 80.0);
                lp.apply(noise.next()) * env(t, 0.01, 0.6) * 2.4 + sine_sweep(45.0, 25.0, 1.2, t) * env(t, 0.01, 0.5)
            })
        }
        // Two rising tones.
        Cue::Ready => chime(&[660.0, 880.0], 0.09),
        // Three rising tones, a major triad.
        Cue::Built => chime(&[523.25, 659.25, 783.99], 0.11),
        // A coin tick.
        Cue::Cash => render(0.06, |t, _| sine(1_760.0, t) * env(t, 0.001, 0.02)),
        // A short UI blip.
        Cue::Click => render(0.05, |t, _| (sine(1_200.0, t) * 0.7 + sine(2_400.0, t) * 0.3) * env(t, 0.001, 0.012)),
        // Two low, buzzy pulses.
        Cue::Refused => render(0.32, |t, _| {
            let gate = if t < 0.12 || (0.18..0.30).contains(&t) { 1.0 } else { 0.0 };
            let buzz = (sine(170.0, t) + sine(340.0, t) * 0.5 + sine(510.0, t) * 0.33).clamp(-0.8, 0.8);
            buzz * gate * 0.8
        }),
        // Four rising tones, a bugle-like arpeggio to the octave.
        Cue::Promoted => chime(&[523.25, 659.25, 783.99, 1_046.5], 0.09),
        // A two-tone siren, high-low twice: a warning, unlike the rising "done" chimes.
        Cue::Alert => render(0.6, |t, _| {
            let f = if ((t / 0.15) as u32).is_multiple_of(2) { 880.0 } else { 660.0 };
            (sine(f, t) + sine(2.0 * f, t) * 0.3) * env(t % 0.15, 0.005, 0.08)
        }),
        // Two soft notes a fourth apart, the second held: word from headquarters.
        Cue::News => render(0.7, |t, _| {
            let note = |f: f32, u: f32, d: f32| {
                if u < 0.0 { 0.0 } else { (sine(f, u) + sine(2.0 * f, u) * 0.2) * env(u, 0.01, d) }
            };
            note(587.33, t, 0.09) + note(783.99, t - 0.13, 0.18)
        }),
    };
    fade_out(&mut s, 0.01);
    let peak = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if peak > 0.0 {
        s.iter_mut().for_each(|v| *v *= 0.9 / peak);
    }
    s
}

fn cue_seed(cue: Cue) -> u32 {
    (Cue::ALL.iter().position(|&c| c == cue).unwrap_or(0) as u32).wrapping_mul(0x85eb_ca6b)
}

/// `secs` of samples from `f(t, i)`.
fn render(secs: f32, mut f: impl FnMut(f32, usize) -> f32) -> Vec<f32> {
    let n = (secs * RATE as f32) as usize;
    (0..n).map(|i| f(i as f32 / RATE as f32, i)).collect()
}

/// Notes one after another, each a sine with its octave, `step` seconds apart.
fn chime(notes: &[f32], step: f32) -> Vec<f32> {
    let len = step * notes.len() as f32 + 0.25;
    render(len, |t, _| {
        notes
            .iter()
            .enumerate()
            .filter(|&(k, _)| t >= k as f32 * step)
            .map(|(k, &f)| {
                let u = t - k as f32 * step;
                (sine(f, u) + sine(2.0 * f, u) * 0.25) * env(u, 0.004, 0.12)
            })
            .sum()
    })
}

fn sine(freq: f32, t: f32) -> f32 {
    (std::f32::consts::TAU * freq * t).sin()
}

/// A sine gliding exponentially from `from` to `to` Hz over `secs` (phase-continuous).
fn sine_sweep(from: f32, to: f32, secs: f32, t: f32) -> f32 {
    let k = (to / from).ln() / secs;
    let u = t.min(secs);
    // Phase is the integral of the frequency; past `secs` the frequency stays at `to`.
    let phase = from * ((k * u).exp() - 1.0) / k + to * (t - u);
    (std::f32::consts::TAU * phase).sin()
}

/// Linear attack over `attack` seconds, then exponential decay with time constant `decay`.
fn env(t: f32, attack: f32, decay: f32) -> f32 {
    if t < attack { t / attack } else { (-(t - attack) / decay).exp() }
}

/// Ramps the last `secs` to zero, so no sound ends on a click.
fn fade_out(s: &mut [f32], secs: f32) {
    let n = ((secs * RATE as f32) as usize).min(s.len());
    let len = s.len();
    for (k, v) in s[len - n..].iter_mut().enumerate() {
        *v *= 1.0 - (k + 1) as f32 / n as f32;
    }
}

/// White noise in -1..1 (xorshift), seeded per cue so every build sounds the same.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// Two cascaded one-pole low-pass stages (12 dB per octave): one stage alone leaves white
/// noise hissing well above the cutoff, and explosions should rumble.
struct Lowpass {
    a: f32,
    y: [f32; 2],
}

impl Lowpass {
    fn new(cutoff: f32) -> Lowpass {
        let mut f = Lowpass { a: 0.0, y: [0.0; 2] };
        f.set(cutoff);
        f
    }

    fn set(&mut self, cutoff: f32) {
        self.a = 1.0 - (-std::f32::consts::TAU * cutoff / RATE as f32).exp();
    }

    fn apply(&mut self, x: f32) -> f32 {
        self.y[0] += self.a * (x - self.y[0]);
        self.y[1] += self.a * (self.y[0] - self.y[1]);
        self.y[1]
    }
}
