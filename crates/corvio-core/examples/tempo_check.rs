//! Is the tempo right? Judged by the singers, who mostly begin their words on
//! an eighth or a sixteenth of it: the times of all words in 79 real songs.
//!
//! `cargo run -q -p corvio-core --example tempo_check -- bench/jamendo`
//! (`python tools/get_jamendo.py` once). Half and twice the tempo count as
//! right. Songs whose singers keep to no beat are left out.

use corvio_core::{audio::decode::decode_file, dsp::tempo::beat};
use std::path::{Path, PathBuf};

/// How well the words keep to one place in a time that comes again and again.
fn keeps(words: &[f64], every: f64) -> f64 {
    let turn = |w: &f64| (w / every * std::f64::consts::TAU).sin_cos();
    let (s, c) = words
        .iter()
        .map(turn)
        .fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    (s * s + c * c).sqrt() / words.len() as f64
}

fn judge(words: &Path, song: &Path) -> Option<(f64, f64)> {
    let text = std::fs::read_to_string(words).ok()?;
    let first = |l: &str| l.split(',').next()?.parse().ok();
    let words: Vec<f64> = text.lines().filter_map(first).collect();
    let fit = |bpm: f64| {
        let beat = 60.0 / bpm;
        keeps(&words, beat / 2.0).max(0.9 * keeps(&words, beat / 4.0))
    };
    let all = (0..9000).map(|k| 80.0 + k as f64 * 0.01);
    let best = all.max_by(|a, b| fit(*a).total_cmp(&fit(*b)))?;
    if fit(best) < (3.6 / (words.len() as f64).sqrt()).max(0.3) {
        return None;
    }
    let found = beat(&decode_file(song).ok()?.0).map_or(0.0, |b| 60.0 / b);
    Some((best, found))
}

fn main() {
    let at = PathBuf::from(std::env::args().nth(1).expect("the folder bench/jamendo"));
    let songs = std::fs::read_dir(at.join("mp3")).expect("tools/get_jamendo.py was run");
    let mut songs: Vec<PathBuf> = songs.map(|e| e.unwrap().path()).collect();
    songs.sort();
    let todo = std::sync::Mutex::new(songs.iter());
    let count = std::sync::Mutex::new((0, 0));
    std::thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| loop {
                let Some(song) = todo.lock().unwrap().next() else {
                    return;
                };
                let name = song.file_stem().unwrap().to_string_lossy();
                let words = at.join(format!("annotations/words/{name}.csv"));
                let Some((want, got)) = judge(&words, song) else {
                    continue;
                };
                let right = [0.5, 1.0, 2.0]
                    .iter()
                    .any(|m| (got * m / want - 1.0).abs() < 0.015);
                let mut n = count.lock().unwrap();
                n.0 += right as usize;
                n.1 += 1;
                if !right {
                    println!("{got:6.1}, words say {want:6.1}  {name}");
                }
            });
        }
    });
    let (right, all) = *count.lock().unwrap();
    println!("right: {right} of {all}");
}
