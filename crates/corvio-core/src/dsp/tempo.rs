//! How long a beat is, for loops and jumps that fit the song.

use crate::audio::buffer::AudioBuffer;

/// Looks at sound this often each second.
const RATE: f64 = 100.0;

/// The sum of all products, eight at a time: a song needs thousands of these.
fn both(a: &[f32], b: &[f32]) -> f32 {
    let mut sums = [0f32; 8];
    for (a, b) in a.chunks_exact(8).zip(b.chunks_exact(8)) {
        for k in 0..8 {
            sums[k] += a[k] * b[k];
        }
    }
    sums.iter().sum()
}

/// How loud everything below 120 Hz is, for `n` steps of so many samples.
fn bass(left: &[f32], rate: u32, step: f64, n: usize) -> Vec<f32> {
    let soft = 1.0 - (-std::f32::consts::TAU * 120.0 / rate as f32).exp();
    let (mut a, mut b) = (0f32, 0f32);
    let one = |k: usize| {
        let from = (k as f64 * step) as usize;
        let part = &left[from..(((k + 1) as f64 * step) as usize).min(left.len())];
        let sum = part.iter().map(|x| {
            a += (x - a) * soft;
            b += (a - b) * soft;
            b * b
        });
        sum.sum::<f32>() / part.len().max(1) as f32
    };
    (0..n).map(one).collect()
}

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
    let left = &sound.channels[0];
    let part = |k: usize| {
        let a = from + (k as f64 * step) as usize;
        a..(a + step as usize).min(left.len())
    };
    // Where it gets louder. Differences bring out drums over held notes.
    let high = |k: usize| {
        let part = &left[part(k)];
        let sum: f32 = part.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
        (sum / part.len().max(1) as f32 + 1e-9).ln()
    };
    // The bass by itself: a cymbal between the beats is as sudden as the drum
    // on them, but not as low.
    let bass = bass(&left[from..], sound.sample_rate, step, n);
    let floor = bass.iter().sum::<f32>() / n as f32 * 0.02 + 1e-9;
    // Three steps together, or each swing of a low note would count.
    let low = |k: usize| {
        let near = &bass[k.saturating_sub(1)..(k + 2).min(n)];
        (near.iter().sum::<f32>() / near.len() as f32 + floor).ln()
    };
    let rises = |level: Vec<f32>| {
        let mut rise: Vec<f32> = level.windows(2).map(|w| (w[1] - w[0]).max(0.0)).collect();
        let mean = rise.iter().sum::<f32>() / rise.len() as f32;
        rise.iter_mut().for_each(|x| *x -= mean);
        let whole = rise.iter().map(|x| x * x).sum::<f32>() / rise.len() as f32;
        // A held note only trembles a little.
        (whole >= 0.005).then_some((rise, whole))
    };
    let (rise, whole) = rises((0..n).map(high).collect())?;
    let deep = rises((0..n).map(low).collect());
    let one = |rise: &[f32], whole: f32, lag: usize| {
        both(rise, &rise[lag..]) / (rise.len() - lag) as f32 / whole
    };
    let like = |lag: usize| {
        let high = one(&rise, whole, lag);
        deep.as_ref()
            .map_or(high, |(d, w)| 0.5 * (high + one(d, *w, lag)))
    };
    // 60 to 200 beats a minute, those near 118 a little more likely. A beat
    // also fits after two, four, eight and sixteen of them, which a wrong one
    // does not: bars and parts of a song are that long. It rarely lasts a whole
    // number of steps, so each time it is put right by the best one near.
    let all: Vec<f32> = (0..(rise.len() * 2 / 3).min(1700)).map(like).collect();
    let score = |lag: usize| {
        let (mut at, mut times, mut fits) = (lag, 1, all[lag]);
        while times < 16 && 100 * times * 2 + times < all.len() {
            let near = 2 * at - 1..=2 * at + 1;
            at = near.max_by(|a, b| all[*a].total_cmp(&all[*b])).unwrap();
            times *= 2;
            fits += 0.5 * all[at];
        }
        (at as f64 / times as f64, fits)
    };
    let likely = |(exact, fits): (f64, f32)| {
        let far = (60.0 * RATE / exact / 118.0).log2() as f32;
        fits * (-0.5 * (far / 1.2).powi(2)).exp()
    };
    let (mut exact, fits) = (30..=100)
        .map(score)
        .max_by(|a, b| likely(*a).total_cmp(&likely(*b)))?;
    if likely((exact, fits)) < 0.12 {
        return None;
    }
    // Slow, but the drum is as strong twice as often: then that is the beat.
    if exact > 60.0 * RATE / 82.0 {
        let half = score((exact / 2.0).round() as usize);
        if half.1 > 0.85 * fits {
            exact = half.0;
        }
    }
    Some(exact / RATE)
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
    let mut first = fit(beat).1;
    // A cymbal between the beats can be sharper than the drum on them. The
    // beat is where the bass gets louder.
    let low = bass(left, sound.sample_rate, step, n);
    let grows = |from: f64| -> f32 {
        let at = |s: f64| {
            low.get((s * FINE).max(0.0) as usize)
                .map_or(0.0, |x| x.sqrt())
        };
        let beats = (0..).map(|k| from + k as f64 * beat);
        let beats = beats.take_while(|s| *s < long);
        beats.map(|s| at(s + 0.04) - at(s - 0.015)).sum()
    };
    let between = (first + beat * 0.5) % beat;
    if grows(between) > 1.5 * grows(first).max(0.0) + 1e-3 {
        first = between;
    }
    Some(Grid { first, beat })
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

    /// A drum on every beat, a cymbal between them, a clap on two and four,
    /// at every tempo people dance to.
    #[test]
    fn the_usual_dance_beat_has_its_own_tempo() {
        let rate = 22_050u32;
        let len = rate as usize * 40;
        let mut wrong = Vec::new();
        for (bpm, clap) in (80..=160).step_by(3).flat_map(|b| [(b, false), (b, true)]) {
            let gap = 60.0 / bpm as f64 * rate as f64;
            let mut noise = 1u32;
            let hit = |i: usize| {
                let (k, half) = (i as f64 % gap, (i as f64 + gap * 0.5) % gap);
                noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let hiss = noise as f64 / u32::MAX as f64 * 2.0 - 1.0;
                let drum = (k * 0.02).sin() * (-k / 1500.0).exp();
                let two = clap && (i as f64 / gap) as usize % 2 == 1;
                let hat = 0.25 * hiss * (-half / 250.0).exp();
                let hand = if two {
                    0.5 * hiss * (-k / 900.0).exp()
                } else {
                    0.0
                };
                (drum + hat + hand + 0.1 * (i as f64 * 0.06).sin()) as f32
            };
            let sound = AudioBuffer::new(rate, vec![(0..len).map(hit).collect()]);
            let found = beat(&sound).map_or(0.0, |b| 60.0 / b);
            // With a clap on every other beat, very fast ones may be counted slow.
            let half = clap && bpm > 150 && (found * 2.0 - bpm as f64).abs() < 1.0;
            if (found - bpm as f64).abs() > 1.0 && !half {
                wrong.push(format!("{bpm} {clap}: {found:.0}"));
            } else if !half {
                // On the drum, not on the cymbal.
                let g = grid(&sound).unwrap();
                let off = ((g.first / g.beat + 0.5).fract() - 0.5) * g.beat;
                if off.abs() > 0.02 {
                    wrong.push(format!("{bpm} {clap}: {off:.3} s beside it"));
                }
            }
        }
        assert!(wrong.is_empty(), "{} wrong: {wrong:?}", wrong.len());
    }
}
