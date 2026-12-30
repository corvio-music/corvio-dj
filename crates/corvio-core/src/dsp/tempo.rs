//! How long a beat is, for loops and jumps that fit the song.

use crate::audio::buffer::AudioBuffer;

/// Looks at sound this often each second.
const RATE: f64 = 100.0;

/// Seconds from one beat to the next, or None where nothing repeats. Half or
/// twice the tempo a person would tap also fits the song, and may come out.
pub fn beat(sound: &AudioBuffer) -> Option<f64> {
    let step = sound.sample_rate as f64 / RATE;
    // Two minutes from the first fifth on: enough, and past most openings.
    let from = sound.len() / 5;
    let n = (((sound.len() - from) as f64 / step) as usize).min(12_000);
    if n < 800 {
        return None;
    }
    // Where it gets louder. Differences bring out drums over held notes.
    let left = &sound.channels[0];
    let loud = |k: usize| {
        let a = from + (k as f64 * step) as usize;
        let part = &left[a..(a + step as usize).min(left.len())];
        let sum: f32 = part.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
        (sum / part.len().max(1) as f32 + 1e-9).ln()
    };
    let level: Vec<f32> = (0..n).map(loud).collect();
    let mut rise: Vec<f32> = level.windows(2).map(|w| (w[1] - w[0]).max(0.0)).collect();
    let mean = rise.iter().sum::<f32>() / rise.len() as f32;
    rise.iter_mut().for_each(|x| *x -= mean);

    let like = |lag: usize| {
        let both = rise.iter().zip(&rise[lag..]);
        both.map(|(a, b)| a * b).sum::<f32>() / (rise.len() - lag) as f32
    };
    let whole = like(0);
    // A held note only trembles a little.
    if whole < 0.005 {
        return None;
    }
    // 60 to 200 beats a minute, those near 115 a little more likely. A beat
    // also fits after two and four of them.
    let score = |lag: usize| {
        let bpm = 60.0 * RATE as f32 / lag as f32;
        let far = (bpm / 115.0).log2();
        let fits = like(lag) + 0.5 * like(lag * 2) + 0.5 * like(lag * 4);
        fits / whole * (-0.5 * (far / 0.7).powi(2)).exp()
    };
    let lags = 30..=100;
    let (lag, best) = lags
        .map(|l| (l, score(l)))
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    if best < 0.12 {
        return None;
    }
    // Finer than the steps: from sixteen beats, near sixteen times it.
    let far = 16;
    let near = lag * far;
    if near + far >= rise.len() {
        return Some(lag as f64 / RATE);
    }
    let near = (near - far / 2..=near + far / 2).max_by(|a, b| like(*a).total_cmp(&like(*b)))?;
    Some(near as f64 / far as f64 / RATE)
}

/// The beats of a song at one tempo: when the first comes, and how long each
/// lasts, in seconds.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Grid {
    pub first: f64,
    pub beat: f64,
}

impl Grid {
    pub fn bpm(self) -> f64 {
        60.0 / self.beat
    }

    /// The nearest beat, or part of one, to this moment.
    pub fn snap(self, at: f64, beats: f64) -> f64 {
        let long = self.beat * beats;
        self.first + ((at - self.first) / long).round() * long
    }
}

/// Where the beats are: [`beat`] made exact over the whole song.
/// shortcut: one tempo for the whole song. Bands without a click drift away
/// from it; that needs beats found one by one.
pub fn grid(sound: &AudioBuffer) -> Option<Grid> {
    const FINE: f64 = 200.0;
    let rough = beat(sound)?;
    let step = sound.sample_rate as f64 / FINE;
    let n = (sound.len() as f64 / step) as usize;
    let left = &sound.channels[0];
    let level: Vec<f32> = (0..n)
        .map(|k| {
            let a = (k as f64 * step) as usize;
            let part = &left[a..(a + step as usize).min(left.len())];
            part.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f32>()
        })
        .collect();
    // Loud parts must not decide alone: against the loudness around.
    let mut mean = level[0];
    let rise: Vec<f32> = level
        .windows(2)
        .map(|w| {
            mean += (w[1] - mean) * 0.01;
            ((w[1] - w[0]).max(0.0) / (mean + 1e-6)).min(8.0)
        })
        .collect();
    // How much of the rises falls on one place in the beat, and which.
    let fit = |beat: f64| -> (f32, f64) {
        let mut at = [0f32; 48];
        for (k, r) in rise.iter().enumerate().filter(|r| *r.1 > 0.0) {
            let place = ((k as f64 + 1.0) / FINE / beat).fract() * 48.0;
            let (i, f) = (place as usize % 48, place.fract() as f32);
            at[i] += r * (1.0 - f);
            at[(i + 1) % 48] += r * f;
        }
        let near = |i: usize| at[i] + 0.5 * (at[(i + 1) % 48] + at[(i + 47) % 48]);
        let best = (0..48)
            .max_by(|a, b| near(*a).total_cmp(&near(*b)))
            .unwrap();
        // Between the steps, by the weight of its neighbours.
        let (l, m, r) = (at[(best + 47) % 48], at[best], at[(best + 1) % 48]);
        let part = (r - l) as f64 / (l + m + r).max(1e-6) as f64;
        (
            near(best),
            (best as f64 + part).rem_euclid(48.0) / 48.0 * beat,
        )
    };
    // Ever smaller steps: at the end one beat is right to a few millionths.
    let mut beat = rough;
    let long = n as f64 / FINE;
    let mut reach = 0.006;
    let least = 0.2 * rough / long;
    while reach > least * 0.02 {
        let around = (-12..=12).map(|k| beat * (1.0 + reach * k as f64 / 12.0));
        beat = around.max_by(|a, b| fit(*a).0.total_cmp(&fit(*b).0))?;
        reach /= 5.0;
    }
    // Most music has a whole number of beats a minute.
    let whole = 60.0 / (60.0 / beat).round();
    if (whole / beat - 1.0).abs() * long < rough * 0.1 {
        beat = whole;
    }
    Some(Grid {
        first: fit(beat).1,
        beat,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drum_gives_its_beat_and_a_held_note_none() {
        let rate = 22_050u32;
        let len = rate as usize * 40;
        for bpm in [84.0, 120.0, 143.0] {
            let gap = 60.0 / bpm * rate as f64;
            let hit = |i: usize| {
                let k = i as f64 % gap;
                // Every other one softer, and something held under them.
                let strong = if (i as f64 / gap) as usize % 2 == 0 {
                    1.0
                } else {
                    0.6
                };
                let drum = (k * 0.9).sin() * (-k / 900.0).exp() * strong;
                (drum + 0.1 * (i as f64 * 0.06).sin()) as f32
            };
            let sound = AudioBuffer::new(rate, vec![(0..len).map(hit).collect()]);
            let found = 60.0 / beat(&sound).unwrap();
            assert!((found - bpm).abs() < 1.0, "{bpm}: {found}");
            let g = grid(&sound).unwrap();
            assert!((g.bpm() - bpm).abs() < 0.02, "{bpm}: {}", g.bpm());
            let off = (g.first / g.beat + 0.5).fract() - 0.5;
            assert!((off * g.beat).abs() < 0.012, "{bpm}: {off}");
        }
        let held = (0..len).map(|i| (i as f32 * 0.06).sin()).collect();
        assert_eq!(beat(&AudioBuffer::new(rate, vec![held])), None);
    }
}
