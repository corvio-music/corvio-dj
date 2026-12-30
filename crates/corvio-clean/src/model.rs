//! The song in pieces through the model, and back together.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use anyhow::{ensure, Result};
use corvio_core::audio::buffer::AudioBuffer;
use ort::ep::directml::PerformancePreference;
use ort::ep::DirectML;
use ort::session::Session;
use ort::value::Tensor;
use rustfft::{num_complex::Complex32, Fft, FftPlanner};

use crate::parts::{DLLS, NET};

/// What the model was trained with.
pub(crate) const RATE: u32 = 44_100;
const SIZE: usize = 5120;
const BANDS: usize = 2560;
const TIMES: usize = 256;
const HOP: usize = 1024;
/// It gives back a little less than it should.
const LOUDER: f32 = 1.019;

/// A piece of the song, and how much at each end is only there to be heard
/// by the model, as it knows nothing of what is outside.
const PIECE: usize = HOP * (TIMES - 1);
const EDGE: usize = SIZE / 2;
const STEP: usize = PIECE - 2 * EDGE;

/// The song without its voice. Takes about a third of the song's length on a
/// graphics chip built into a processor, and more than its length without
/// one. `dir` holds the add-on; `on` is told how far it is, from 0 to 1, and
/// says whether to go on.
pub fn instruments(
    song: &AudioBuffer,
    dir: &Path,
    on: &dyn Fn(f32) -> bool,
) -> Result<AudioBuffer> {
    let right = song.channels.get(1).unwrap_or(&song.channels[0]);
    let own = [&song.channels[0], right];
    let mix = own.map(|c| resample(c, song.sample_rate, RATE));
    let mut graphics = true;
    let mut net = open(dir, NET, graphics)?;
    let turn = Turn::new();
    let len = mix[0].len();
    let mut voice = [vec![0.0; len], vec![0.0; len]];
    for from in (0..len).step_by(STEP) {
        ensure!(on(from as f32 / len as f32), "Stopped");
        let piece: Vec<Complex32> = (0..PIECE)
            .map(|i| {
                let at = (from + i).wrapping_sub(EDGE);
                let s = |c: usize| mix[c].get(at).copied().unwrap_or(0.0);
                Complex32::new(s(0), s(1))
            })
            .collect();
        let input = turn.forth(&piece);
        let out = match run(&mut net, input.clone()) {
            // Some graphics chips can't do it. Then the processor does.
            Err(_) if graphics => {
                graphics = false;
                net = open(dir, NET, false)?;
                run(&mut net, input)?
            }
            out => out?,
        };
        let out = turn.back(&out);
        for i in 0..STEP.min(len - from) {
            let rest = out[EDGE + i] * LOUDER;
            voice[0][from + i] = mix[0][from + i] - rest.re;
            voice[1][from + i] = mix[1][from + i] - rest.im;
        }
    }
    // Taken from the song as it is, so that nothing else changes.
    let voice = voice.map(|v| resample(&v, RATE, song.sample_rate));
    let less = |(c, v): (&Vec<f32>, &Vec<f32>)| {
        let v = v.iter().copied().chain(std::iter::repeat(0.0));
        c.iter().zip(v).map(|(x, v)| x - v).collect()
    };
    let channels = song.channels.iter().zip(&voice).map(less).collect();
    Ok(AudioBuffer::new(song.sample_rate, channels))
}

pub(crate) fn open(dir: &Path, name: &str, graphics: bool) -> Result<Session> {
    static LOADED: OnceLock<std::result::Result<(), String>> = OnceLock::new();
    let loaded = LOADED.get_or_init(|| {
        let [graphics, runtime] = DLLS.map(|d| dir.join(d));
        // First, or Windows' own older one would be taken.
        ort::util::preload_dylib(graphics).map_err(|e| e.to_string())?;
        ort::init_from(runtime).map_err(|e| e.to_string())?.commit();
        Ok(())
    });
    if let Err(e) = loaded {
        anyhow::bail!("The add-on could not be opened: {e}");
    }
    let failed = |e: String| anyhow::anyhow!("The model could not be opened: {e}");
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut b = Session::builder()
        .and_then(|b| Ok(b.with_memory_pattern(!graphics)?))
        // Half of them, so that the computer stays usable.
        .and_then(|b| Ok(b.with_intra_threads((cores / 2).max(1))?))
        .map_err(|e| failed(e.to_string()))?;
    if graphics {
        let fast = PerformancePreference::HighPerformance;
        let ep = DirectML::default()
            .with_performance_preference(fast)
            .build();
        b = b
            .with_execution_providers([ep])
            .map_err(|e| failed(e.to_string()))?;
    }
    b.commit_from_file(dir.join(name))
        .map_err(|e| failed(e.to_string()))
}

fn run(net: &mut Session, input: Vec<f32>) -> Result<Vec<f32>> {
    let input = Tensor::from_array(([1, 4, BANDS, TIMES], input))?;
    let out = net.run(ort::inputs![input])?;
    let (_, out) = out[0].try_extract_tensor::<f32>()?;
    ensure!(
        out.len() == 4 * BANDS * TIMES,
        "The model gave back nothing"
    );
    // A chip that miscounts gives this instead of an error.
    ensure!(
        out.iter().all(|x| x.is_finite()),
        "The model gave back nothing"
    );
    Ok(out.to_vec())
}

/// Between sound and spectrum. Left and right go through one transform, as
/// its real and imaginary part.
struct Turn {
    forth: Arc<dyn Fft<f32>>,
    back: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
}

/// Where a value is in what the model takes and gives: left and right, each
/// with a real and an imaginary part; then the pitch; then the time.
fn place(part: usize, band: usize, time: usize) -> usize {
    (part * BANDS + band) * TIMES + time
}

impl Turn {
    fn new() -> Self {
        let mut plan = FftPlanner::new();
        let turn = std::f32::consts::TAU / SIZE as f32;
        Self {
            forth: plan.plan_fft_forward(SIZE),
            back: plan.plan_fft_inverse(SIZE),
            window: (0..SIZE)
                .map(|i| 0.5 - 0.5 * (turn * i as f32).cos())
                .collect(),
        }
    }

    fn forth(&self, piece: &[Complex32]) -> Vec<f32> {
        let mut out = vec![0.0; 4 * BANDS * TIMES];
        let mut z = vec![Complex32::default(); SIZE];
        for t in 0..TIMES {
            for (i, (z, w)) in z.iter_mut().zip(&self.window).enumerate() {
                // Mirrored at both ends.
                let at = (t * HOP + i) as isize - EDGE as isize;
                let last = piece.len() as isize - 1;
                let at = at.abs().min(2 * last - at.abs());
                *z = piece[at as usize] * w;
            }
            self.forth.process(&mut z);
            // The lowest three bands are left empty, as in its training.
            for k in 3..BANDS {
                let (a, b) = (z[k], z[SIZE - k].conj());
                let (left, right) = ((a + b) * 0.5, (a - b) * Complex32::new(0.0, -0.5));
                for (p, x) in [left.re, left.im, right.re, right.im]
                    .into_iter()
                    .enumerate()
                {
                    out[place(p, k, t)] = x;
                }
            }
        }
        out
    }

    fn back(&self, spec: &[f32]) -> Vec<Complex32> {
        let whole = PIECE + SIZE;
        let mut sum = vec![Complex32::default(); whole];
        let mut weight = vec![0.0f32; whole];
        let mut z = vec![Complex32::default(); SIZE];
        for t in 0..TIMES {
            z.fill(Complex32::default());
            for k in 0..BANDS {
                let at = |p| spec[place(p, k, t)];
                let i = Complex32::new(0.0, 1.0);
                let (left, right) = (Complex32::new(at(0), at(1)), Complex32::new(at(2), at(3)));
                z[k] = left + right * i;
                if k > 0 {
                    z[SIZE - k] = left.conj() + right.conj() * i;
                }
            }
            self.back.process(&mut z);
            for (i, (z, w)) in z.iter().zip(&self.window).enumerate() {
                sum[t * HOP + i] += z * (w / SIZE as f32);
                weight[t * HOP + i] += w * w;
            }
        }
        let inside = EDGE..EDGE + PIECE;
        let pairs = sum[inside.clone()].iter().zip(&weight[inside]);
        pairs.map(|(s, w)| s / w.max(1e-8)).collect()
    }
}

/// To another rate, by a windowed sinc.
pub(crate) fn resample(x: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to {
        return x.to_vec();
    }
    const REACH: f64 = 24.0;
    let step = from as f64 / to as f64;
    let cut = (to as f64 / from as f64).min(1.0);
    let reach = REACH / cut;
    let len = (x.len() as f64 / step) as usize;
    (0..len)
        .map(|i| {
            let at = i as f64 * step;
            let first = (at - reach).ceil().max(0.0) as usize;
            let last = ((at + reach) as usize + 1).min(x.len());
            let one = |j: usize| {
                let d = (j as f64 - at) * cut;
                let a = std::f64::consts::PI * d;
                let sinc = if a.abs() < 1e-9 { 1.0 } else { a.sin() / a };
                x[j] as f64 * sinc * (0.5 + 0.5 * (a / REACH).cos())
            };
            ((first..last).map(one).sum::<f64>() * cut) as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(rate: u32, len: usize) -> Vec<Complex32> {
        let wave = |f: f32, i: usize| (std::f32::consts::TAU * f * i as f32 / rate as f32).sin();
        (0..len)
            .map(|i| Complex32::new(0.3 * wave(330.0, i), 0.2 * wave(1234.5, i)))
            .collect()
    }

    #[test]
    fn a_piece_comes_back_as_it_was() {
        let piece = song(RATE, PIECE);
        let turn = Turn::new();
        let back = turn.back(&turn.forth(&piece));
        for i in EDGE..EDGE + STEP {
            let off = (back[i] - piece[i]).norm();
            assert!(off < 2e-3, "{off} at {i}");
        }
    }

    #[test]
    fn another_rate_and_back_changes_little() {
        let x: Vec<f32> = song(48_000, 48_000).iter().map(|z| z.re + z.im).collect();
        let there = resample(&x, 48_000, RATE);
        assert!(there.len().abs_diff(44_100) <= 1);
        let back = resample(&there, RATE, 48_000);
        for i in 100..47_900 {
            assert!((back[i] - x[i]).abs() < 2e-3, "{i}");
        }
    }
}
