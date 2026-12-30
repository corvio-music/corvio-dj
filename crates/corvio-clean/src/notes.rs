//! The notes of a voice alone, with GAME. How its parts fit together is in
//! https://github.com/openvpi/GAME/blob/main/ONNX.md

use std::path::Path;

use anyhow::{ensure, Result};
use corvio_core::practice::take::Note;
use ort::session::Session;
use ort::value::{DynValue, Tensor};

use crate::model::{open, resample, RATE};
use crate::parts::GAME;

/// The model looks at everything at once: twice as long takes four times as
/// long. So a song is cut where the voice is quietest.
const LONGEST: usize = 14 * RATE as usize;
const SHORTEST: usize = 7 * RATE as usize;
/// Rounds in which it settles where notes begin. Eight are hardly better.
const ROUNDS: usize = 4;
const SURE: f32 = 0.2;

/// A note as it is sung, between the keys of a piano too.
type Sung = (f64, f64, f32);

/// The notes in `voice`, and how far all of it is from concert pitch, in
/// semitones. Takes about a quarter of its length. `on` as in `instruments`.
pub fn notes(
    voice: &[f32],
    rate: u32,
    dir: &Path,
    on: &dyn Fn(f32) -> bool,
) -> Result<(Vec<Note>, f32)> {
    let voice = resample(voice, rate, RATE);
    let mut nets = Vec::new();
    for name in GAME {
        nets.push(open(dir, name, false)?);
    }
    let mut all = Vec::new();
    let mut from = 0;
    while from < voice.len() {
        ensure!(on(from as f32 / voice.len() as f32), "Stopped");
        let end = cut(&voice, from);
        let piece = &voice[from..end];
        let loud = piece.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        // A few samples would be less than one step for it.
        if loud > 0.01 && piece.len() > RATE as usize / 10 {
            let start = from as f64 / RATE as f64;
            let found = sung(&mut nets, piece)?;
            all.extend(found.into_iter().map(|(a, b, p)| (start + a, start + b, p)));
        }
        from = end;
    }
    all.retain_mut(|n| to_the_end_of_the_sound(&voice, n));
    Ok(to_keys(&all))
}

/// Where the piece from `from` on ends: at the quietest moment in reach.
fn cut(voice: &[f32], from: usize) -> usize {
    if voice.len() - from <= LONGEST {
        return voice.len();
    }
    const STEP: usize = RATE as usize / 20;
    let level = |i: &usize| voice[*i..i + STEP].iter().map(|x| x * x).sum::<f32>();
    let quiet = (from + SHORTEST..from + LONGEST - STEP).step_by(STEP);
    let best = quiet.min_by(|a, b| level(a).total_cmp(&level(b)));
    best.unwrap_or(from + LONGEST) + STEP / 2
}

fn sung(nets: &mut [Session], piece: &[f32]) -> Result<Vec<Sung>> {
    let [encoder, starts, segmenter, lengths, estimator] = nets else {
        anyhow::bail!("The model is incomplete");
    };
    let secs = piece.len() as f32 / RATE as f32;
    let wave = Tensor::from_array(([1, piece.len()], piece.to_vec()))?;
    let mut o = encoder.run(ort::inputs![
        "waveform" => wave,
        "duration" => Tensor::from_array(([1], vec![secs]))?,
    ])?;
    let mut take = |name: &str| -> Result<DynValue> {
        o.remove(name)
            .ok_or_else(|| anyhow::anyhow!("The model gave back nothing"))
    };
    let (seg, est, times) = (take("x_seg")?, take("x_est")?, take("maskT")?);
    let one = |x: f32| Tensor::from_array(([0usize; 0], vec![x]));

    let mut o = starts.run(ort::inputs![
        "durations" => Tensor::from_array(([1, 1], vec![secs]))?,
        "maskT" => &times,
    ])?;
    let known = o.remove("boundaries").unwrap();
    drop(o);
    let mut found: Option<DynValue> = None;
    for round in 0..ROUNDS {
        let mut o = segmenter.run(ort::inputs![
            "x_seg" => &seg,
            "language" => Tensor::from_array(([1], vec![0i64]))?,
            "known_boundaries" => &known,
            "prev_boundaries" => found.as_ref().unwrap_or(&known),
            "t" => Tensor::from_array(([1], vec![round as f32 / ROUNDS as f32]))?,
            "maskT" => &times,
            "threshold" => one(SURE)?,
            "radius" => Tensor::from_array(([0usize; 0], vec![2i64]))?,
        ])?;
        found = o.remove("boundaries");
    }
    let found = found.unwrap_or(known);
    let o = lengths.run(ort::inputs!["boundaries" => &found, "maskT" => &times])?;
    let (_, long) = o["durations"].try_extract_tensor::<f32>()?;
    let (_, real) = o["maskN"].try_extract_tensor::<bool>()?;
    let p = estimator.run(ort::inputs![
        "x_est" => &est,
        "boundaries" => &found,
        "maskT" => &times,
        "maskN" => &o["maskN"],
        "threshold" => one(SURE)?,
    ])?;
    let (_, there) = p["presence"].try_extract_tensor::<bool>()?;
    let (_, pitch) = p["scores"].try_extract_tensor::<f32>()?;
    let mut at = 0.0;
    let mut out = Vec::new();
    for (i, long) in long.iter().enumerate() {
        let from = at;
        at += *long as f64;
        if real[i] && there[i] {
            out.push((from, at, pitch[i]));
        }
    }
    Ok(out)
}

/// The model lets a note last until the next. It ends where the voice does.
/// False if nothing is heard of it.
fn to_the_end_of_the_sound(voice: &[f32], n: &mut Sung) -> bool {
    const STEP: usize = RATE as usize / 100;
    let at = |t: f64| ((t * RATE as f64) as usize).min(voice.len());
    let level: Vec<f32> = voice[at(n.0)..at(n.1)]
        .chunks(STEP)
        .map(|c| c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32)
        .collect();
    let most = level.iter().copied().fold(0.0, f32::max);
    // 25 dB below its loudest moment.
    let last = level.iter().rposition(|l| *l > most * 0.003);
    let Some(last) = last.filter(|_| most > 1e-6) else {
        return false;
    };
    n.1 = n.1.min(n.0 + (last + 1) as f64 / 100.0);
    n.1 - n.0 >= 0.05
}

/// To whole semitones, by the tuning of the song itself.
fn to_keys(all: &[Sung]) -> (Vec<Note>, f32) {
    let (mut x, mut y) = (0.0, 0.0);
    for (a, b, p) in all {
        let turn = p.fract() * std::f32::consts::TAU;
        let long = (b - a) as f32;
        (x, y) = (x + long * turn.cos(), y + long * turn.sin());
    }
    let off = y.atan2(x) / std::f32::consts::TAU;
    let key = |&(start, end, p): &Sung| Note {
        start,
        end,
        midi: (p - off).round() as i32,
    };
    (all.iter().map(key).collect(), off)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_is_cut_where_it_is_quiet_and_loses_nothing() {
        let rate = RATE as usize;
        let mut x = vec![0.5; 40 * rate];
        x[10 * rate..10 * rate + 9000].fill(0.0);
        let (mut at, mut cuts) = (0, Vec::new());
        while at < x.len() {
            let to = cut(&x, at);
            assert!(to > at && to - at <= LONGEST);
            cuts.push(to);
            at = to;
        }
        assert_eq!(at, x.len());
        assert!((10 * rate..10 * rate + 9000).contains(&cuts[0]), "{cuts:?}");
    }

    #[test]
    fn a_song_tuned_low_keeps_its_steps() {
        let all = [(0.0, 1.0, 59.6), (1.0, 2.0, 61.55), (2.0, 3.0, 63.62)];
        let (n, off) = to_keys(&all);
        assert_eq!(n.iter().map(|n| n.midi).collect::<Vec<_>>(), [60, 62, 64]);
        assert!((off + 0.41).abs() < 0.02, "{off}");
    }

    #[test]
    fn a_note_ends_with_the_sound() {
        let rate = RATE as usize;
        let mut x = vec![0.3; rate];
        x.extend(vec![0.0; rate]);
        let mut n = (0.0, 2.0, 60.0);
        assert!(to_the_end_of_the_sound(&x, &mut n) && (n.1 - 1.0).abs() < 0.02);
        assert!(!to_the_end_of_the_sound(&x, &mut (1.2, 1.9, 60.0)));
    }
}
