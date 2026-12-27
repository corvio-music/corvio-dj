//! A small synthesizer: eight voices, four sounds and Crovious's caw. All
//! memory is taken when it is made, so it can run on the audio thread.

use std::f32::consts::{PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sound {
    #[default]
    Keys,
    Organ,
    Strings,
    /// Crovious, singing smoothly.
    Crow,
    /// Not sung: one short, rough call.
    Caw,
}

impl Sound {
    /// Those to choose from.
    pub const ALL: [(Sound, &'static str); 4] = [
        (Sound::Keys, "Keys"),
        (Sound::Organ, "Organ"),
        (Sound::Strings, "Strings"),
        (Sound::Crow, "Crow"),
    ];
}

/// The knobs, each from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Knobs {
    pub tone: f32,
    pub attack: f32,
    pub release: f32,
    pub echo: f32,
}

impl Default for Knobs {
    fn default() -> Self {
        Self {
            tone: 1.0,
            attack: 0.0,
            release: 0.2,
            echo: 0.0,
        }
    }
}

const VOICES: usize = 8;
/// Slow changes (pitch bends, the shape of the mouth) are worked out this often.
const SLOW: u32 = 32;
const ECHO_SECS: f32 = 0.28;
const QUIET: f32 = 1e-4;

/// Hz, width and strength of what a mouth lets through.
type Formants = [(f32, f32, f32); 3];
const SMOOTH: Formants = [
    (900.0, 200.0, 1.0),
    (1500.0, 250.0, 0.6),
    (2600.0, 500.0, 0.2),
];
const ROUGH: Formants = [
    (1300.0, 300.0, 1.0),
    (1900.0, 300.0, 1.0),
    (3300.0, 700.0, 0.5),
];

/// Lets one band through, with a peak of 1.
#[derive(Clone, Copy, Default)]
struct Band {
    a: [f32; 3],
    k: f32,
    s: [f32; 2],
}

impl Band {
    fn tune(&mut self, hz: f32, width: f32, rate: f32) {
        let g = (PI * (hz / rate).min(0.45)).tan();
        self.k = width / hz;
        let a = 1.0 / (1.0 + g * (g + self.k));
        self.a = [a, g * a, g * g * a];
    }

    fn run(&mut self, x: f32) -> f32 {
        let v = x - self.s[1];
        let band = self.a[0] * self.s[0] + self.a[1] * v;
        let low = self.s[1] + self.a[1] * self.s[0] + self.a[2] * v;
        self.s = [2.0 * band - self.s[0], 2.0 * low - self.s[1]];
        band * self.k
    }
}

/// A saw wave without the harsh mirror tones of a plain one.
fn saw(at: f32, step: f32) -> f32 {
    let edge = if at < step {
        let t = at / step;
        t + t - t * t - 1.0
    } else if at > 1.0 - step {
        let t = (at - 1.0) / step;
        t * t + t + t + 1.0
    } else {
        0.0
    };
    2.0 * at - 1.0 - edge
}

#[derive(Clone, Copy, Default)]
struct Voice {
    midi: i32,
    sound: Sound,
    down: bool,
    /// Samples since it began, and after which it lets go by itself.
    age: u32,
    until: u32,
    at: [f32; 2],
    step: f32,
    level: f32,
    /// Dies away while the key is held, as a struck string does.
    fade: f32,
    bands: [Band; 3],
    noise: u32,
}

impl Voice {
    fn shape(&mut self, rate: f32) {
        let t = self.age as f32 / rate;
        let left = self.until.saturating_sub(self.age) as f32 / rate;
        let bend = match self.sound {
            // Scoops up to the note, and wavers a little once it is held.
            Sound::Crow => {
                let waver = ((t - 0.3) / 0.4).clamp(0.0, 1.0) * 0.18 * (TAU * 5.2 * t).sin();
                -2.0 * (-t / 0.035).exp() + waver
            }
            Sound::Caw => 3.0 - 16.0 * t - 5.0 * (-t / 0.02).exp(),
            _ => 0.0,
        };
        let hz = 440.0 * 2f32.powf((self.midi as f32 + bend - 69.0) / 12.0);
        self.step = (hz / rate).min(0.45);
        let shape = match self.sound {
            Sound::Crow => SMOOTH,
            Sound::Caw => ROUGH,
            _ => return,
        };
        // From "k" over "aa" to "w".
        let mouth = 0.75 + 0.3 * (t / 0.06).min(1.0) - 0.25 * (1.0 - left / 0.15).clamp(0.0, 1.0);
        for (b, (hz, width, _)) in self.bands.iter_mut().zip(shape) {
            b.tune(hz * mouth, width, rate);
        }
    }

    fn next(&mut self, rate: f32, up: f32, off: f32) -> f32 {
        if self.level < QUIET && !self.down {
            return 0.0;
        }
        if self.age % SLOW == 0 {
            self.shape(rate);
        }
        self.age = self.age.saturating_add(1);
        self.down &= self.age < self.until;
        if self.down {
            self.level += (1.0 - self.level) * up;
        } else {
            self.level -= self.level * off;
        }
        self.at[0] = (self.at[0] + self.step).fract();
        let w = self.at[0] * TAU;
        let s = match self.sound {
            Sound::Keys => {
                self.fade *= 1.0 - 3.5 / rate;
                self.fade * (w.sin() + 0.35 * (2.0 * w).sin() + 0.12 * (3.0 * w).sin())
            }
            Sound::Organ => {
                let [a, b, c, d] = [1.0, 2.0, 3.0, 4.0].map(|k: f32| (k * w).sin());
                0.45 * a + 0.4 * b + 0.2 * c + 0.2 * d
            }
            Sound::Strings => {
                self.at[1] = (self.at[1] + self.step * 1.006).fract();
                0.35 * (saw(self.at[0], self.step) + saw(self.at[1], self.step))
            }
            Sound::Crow | Sound::Caw => self.throat(),
        };
        s * self.level
    }

    fn throat(&mut self) -> f32 {
        let (shape, rough, breath) = match self.sound {
            Sound::Caw => (ROUGH, 0.8, 0.12),
            _ => (SMOOTH, 0.12, 0.02),
        };
        // Every second swing of a crow's voice is weaker.
        self.at[1] = (self.at[1] + self.step * 0.5).fract();
        let rasp = 1.0 - rough * 0.5 * (1.0 + (self.at[1] * TAU).sin());
        self.noise = self
            .noise
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let hiss = (self.noise >> 8) as f32 / (1 << 23) as f32 - 1.0;
        let x = saw(self.at[0], self.step) * rasp + hiss * breath;
        let mut out = 0.15 * x;
        for (b, (_, _, strength)) in self.bands.iter_mut().zip(shape) {
            out += 2.2 * strength * b.run(x);
        }
        out
    }
}

pub struct Synth {
    rate: f32,
    voices: [Voice; VOICES],
    knobs: Knobs,
    low: f32,
    echo: Box<[f32]>,
    echo_at: usize,
    /// Samples until nothing can be heard any more.
    ringing: u32,
}

impl Synth {
    pub fn new(rate: u32) -> Self {
        let rate = rate as f32;
        Self {
            rate,
            voices: Default::default(),
            knobs: Knobs::default(),
            low: 0.0,
            echo: vec![0.0; (rate * ECHO_SECS) as usize + 1].into(),
            echo_at: 0,
            ringing: 0,
        }
    }

    pub fn turn(&mut self, knobs: Knobs) {
        self.knobs = knobs;
    }

    /// `secs`: how long it is held; without it, until [`Self::release`].
    pub fn press(&mut self, midi: i32, sound: Sound, secs: Option<f32>) {
        // The same key again, else a free voice, else the quietest.
        let same = |v: &Voice| v.midi == midi && v.sound == sound && v.level > QUIET;
        let i = self.voices.iter().position(same).unwrap_or_else(|| {
            let rank = |v: &Voice| (v.down, v.level);
            let less = |a: &usize, b: &usize| {
                let (a, b) = (rank(&self.voices[*a]), rank(&self.voices[*b]));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            };
            (0..VOICES).min_by(less).unwrap_or(0)
        });
        let old = self.voices[i];
        self.voices[i] = Voice {
            midi: midi.clamp(12, 120),
            sound,
            down: true,
            until: secs.map_or(u32::MAX, |s| (s * self.rate) as u32),
            // Goes on from where the last note was, so it does not click.
            at: old.at,
            level: old.level,
            bands: old.bands,
            fade: 1.0,
            noise: old.noise.wrapping_add(midi as u32 + 1),
            ..Default::default()
        };
    }

    pub fn release(&mut self, midi: i32) {
        for v in self.voices.iter_mut().filter(|v| v.midi == midi) {
            v.down &= v.until != u32::MAX;
        }
    }

    pub fn next(&mut self) -> f32 {
        let sounding = |v: &Voice| v.down || v.level > QUIET;
        if self.voices.iter().any(sounding) {
            // The echo comes back until it is a thousandth.
            self.ringing = self.echo.len() as u32 * 8;
        } else if self.ringing == 0 {
            return 0.0;
        } else {
            self.ringing -= 1;
        }
        let k = self.knobs;
        let slow = |secs: f32| 1.0 / (secs * self.rate);
        let up = slow(0.003 + 0.5 * k.attack * k.attack);
        let off = slow(0.02 + 0.8 * k.release * k.release);
        let mut sum = 0.0;
        for v in &mut self.voices {
            sum += v.next(self.rate, up, off);
        }
        // Tone: from 300 Hz to everything.
        let open = (300.0 * 60f32.powf(k.tone) / self.rate * TAU).min(1.0);
        self.low += (sum - self.low) * open;
        let back = self.echo[self.echo_at];
        self.echo[self.echo_at] = self.low + 0.42 * back;
        self.echo_at = (self.echo_at + 1) % self.echo.len();
        self.low + 0.6 * k.echo * back
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::yin::{hz_to_midi, yin, YinConfig};

    fn hear(s: &mut Synth, secs: f32) -> Vec<f32> {
        (0..(48_000.0 * secs) as usize).map(|_| s.next()).collect()
    }

    fn loudest(x: &[f32]) -> f32 {
        x.iter().fold(0.0, |m, v| m.max(v.abs()))
    }

    #[test]
    fn every_sound_is_in_tune_and_ends() {
        for (sound, name) in Sound::ALL {
            for midi in [48, 60, 72] {
                let mut s = Synth::new(48_000);
                s.press(midi, sound, None);
                let x = hear(&mut s, 0.8);
                let track = yin(&x[14_400..], 48_000, YinConfig::default());
                let mut heard: Vec<f32> =
                    track.f0.iter().flatten().map(|f| hz_to_midi(*f)).collect();
                heard.sort_by(f32::total_cmp);
                let mid = heard[heard.len() / 2];
                assert!((mid - midi as f32).abs() < 0.15, "{name} {midi}: {mid}");
                let loud = loudest(&x);
                assert!((0.3..2.5).contains(&loud), "{name} {midi}: {loud}");
                s.release(midi);
                hear(&mut s, 4.0);
                assert_eq!(loudest(&hear(&mut s, 0.1)), 0.0, "{name}");
            }
        }
    }

    #[test]
    fn more_keys_than_voices_and_all_let_go() {
        let mut s = Synth::new(48_000);
        s.turn(Knobs {
            echo: 1.0,
            ..Default::default()
        });
        for midi in 40..60 {
            s.press(midi, Sound::Organ, None);
            assert!(hear(&mut s, 0.01).iter().all(|x| x.is_finite()));
        }
        assert_eq!(s.voices.iter().filter(|v| v.down).count(), VOICES);
        (40..60).for_each(|m| s.release(m));
        hear(&mut s, 4.0);
        assert_eq!(loudest(&hear(&mut s, 0.1)), 0.0);
    }

    #[test]
    fn a_note_with_a_length_ends_by_itself() {
        let mut s = Synth::new(48_000);
        s.press(60, Sound::Caw, Some(0.3));
        assert!(loudest(&hear(&mut s, 0.3)) > 0.2);
        hear(&mut s, 3.0);
        assert_eq!(loudest(&hear(&mut s, 0.1)), 0.0);
    }
}
