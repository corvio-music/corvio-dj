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
        }
        let held = (0..len).map(|i| (i as f32 * 0.06).sin()).collect();
        assert_eq!(beat(&AudioBuffer::new(rate, vec![held])), None);
    }
}
