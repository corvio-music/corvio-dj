//! Dubbing a scene: its lines, how close a performance comes to the one it
//! replaces, and the scene with the new voices in it.

use std::sync::Arc;

use super::take::{self, Take};
use crate::audio::buffer::{AudioBuffer, Track};
use crate::dsp::karaoke::{make_karaoke, vocal_guide};
use crate::dsp::yin::{yin, YinConfig};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Line {
    pub start: f64,
    pub end: f64,
    /// Who says it, if the subtitles tell.
    pub who: String,
    pub text: String,
}

/// Subtitles. A line that begins with a name and a colon is said by them.
pub fn read_srt(text: &str) -> Vec<Line> {
    let secs = |t: &str| {
        let t = t.trim().replace(',', ".");
        let mut all = 0.0;
        for part in t.split_whitespace().next()?.split(':') {
            all = all * 60.0 + part.parse::<f64>().ok()?;
        }
        Some(all)
    };
    let text = text.trim_start_matches('\u{feff}').replace('\r', "");
    let block = |b: &str| {
        let mut rows = b.lines().skip_while(|l| !l.contains("-->"));
        let (a, b) = rows.next()?.split_once("-->")?;
        let (start, end) = (secs(a)?, secs(b)?);
        let said = rows.collect::<Vec<_>>().join(" ");
        // <i> and the like.
        let mut tag = false;
        let said: String = said
            .chars()
            .filter(|c| {
                tag |= *c == '<';
                let keep = !tag;
                tag &= *c != '>';
                keep
            })
            .collect();
        let who = said.split_once(':').filter(|(w, _)| {
            w.len() < 24 && w.split_whitespace().count() < 4 && w.chars().any(char::is_alphabetic)
        });
        let (who, said) = who.unwrap_or(("", &said));
        (end > start && end.is_finite()).then(|| Line {
            start,
            end,
            who: who.trim().into(),
            text: said.trim().into(),
        })
    };
    let mut all: Vec<_> = text.split("\n\n").filter_map(block).collect();
    all.sort_by(|a, b| a.start.total_cmp(&b.start));
    all
}

/// Frames of [`loud`].
const HOP: f64 = 0.02;

/// How loud each moment is, in dB.
fn loud(x: &[f32], sr: u32) -> Vec<f32> {
    let n = ((sr as f64 * HOP) as usize).max(1);
    let db = |c: &[f32]| 10.0 * (c.iter().map(|v| v * v).sum::<f32>() / n as f32 + 1e-9).log10();
    x.chunks(n).map(db).collect()
}

/// Where someone speaks, for a scene without subtitles: what stands out from
/// the quietest parts, joined over short breaks.
/// shortcut: loud music counts as speech; subtitles are better.
pub fn find_lines(sound: &AudioBuffer) -> Vec<Line> {
    const BREAK: f64 = 0.45;
    const LONGEST: f64 = 7.0;
    let e = loud(&vocal_guide(sound), sound.sample_rate);
    let mut sorted = e.clone();
    sorted.sort_by(f32::total_cmp);
    let at = |f: f32| sorted.get((sorted.len() as f32 * f) as usize).copied();
    let (Some(low), Some(high)) = (at(0.1), at(0.95)) else {
        return Vec::new();
    };
    if high - low < 6.0 {
        return Vec::new();
    }
    let gate = (low + (high - low) * 0.45).max(high - 25.0);
    let mut all: Vec<Line> = Vec::new();
    for (i, _) in e.iter().enumerate().filter(|(_, v)| **v > gate) {
        let t = i as f64 * HOP;
        match all.last_mut() {
            Some(l) if t - l.end < BREAK && t - l.start < LONGEST => l.end = t + HOP,
            _ => all.push(Line {
                start: t,
                end: t + HOP,
                ..Line::default()
            }),
        }
    }
    all.retain(|l| l.end - l.start > 0.35);
    all
}

/// How close a performance is to the original, each 0 to 100.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marks {
    /// Begins, pauses and ends when the original does.
    pub timing: f32,
    /// Louder and softer where the original is.
    pub force: f32,
    /// The voice rises and falls as the original does.
    pub tone: f32,
}

impl Marks {
    pub fn total(&self) -> f32 {
        self.timing * 0.4 + self.force * 0.3 + self.tone * 0.3
    }

    pub fn letter(&self) -> &'static str {
        match self.total() {
            t if t >= 85.0 => "S",
            t if t >= 70.0 => "A",
            t if t >= 55.0 => "B",
            t if t >= 40.0 => "C",
            _ => "D",
        }
    }
}

/// How alike two curves move, -1 to 1.
fn alike(a: impl Iterator<Item = (f32, f32)> + Clone) -> f32 {
    let n = a.clone().count().max(1) as f32;
    let (sa, sb) = a.clone().fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
    let (ma, mb) = (sa / n, sb / n);
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a {
        ab += (x - ma) * (y - mb);
        aa += (x - ma).powi(2);
        bb += (y - mb).powi(2);
    }
    ab / (aa * bb).sqrt().max(1e-6)
}

/// Judge `yours` against `theirs`, both beginning when the line does.
pub fn judge(theirs: (&[f32], u32), yours: (&[f32], u32)) -> Marks {
    let gate = |e: &[f32]| e.iter().fold(-90f32, |m, v| m.max(*v)) - 22.0;
    let (a, b) = (loud(theirs.0, theirs.1), loud(yours.0, yours.1));
    let (ga, gb) = (gate(&a), gate(&b));
    // Nothing was said.
    if gb < -67.0 || a.is_empty() {
        return Marks::default();
    }
    let n = a.len();
    let hear = |e: &[f32], g: f32, i: isize| {
        let v = usize::try_from(i).ok().and_then(|i| e.get(i));
        ((v.copied().unwrap_or(-90.0) - g) / 22.0).clamp(0.0, 1.0)
    };
    // A reaction of a tenth of a second is human, and heard by nobody.
    let (a, b) = (&a, &b);
    let late = |lag: isize| (0..n as isize).map(move |i| (hear(a, ga, i), hear(b, gb, i + lag)));
    let mut best = (f32::MIN, 0);
    for lag in -20..=20 {
        let r = alike(late(lag));
        if r > best.0 {
            best = (r, lag);
        }
    }
    let off = (best.1.abs() as f32 * HOP as f32 - 0.1).max(0.0);
    let same = |r: f32| ((r - 0.1) / 0.7).clamp(0.0, 1.0);
    let on = late(best.1).map(|(x, y)| ((x > 0.0) as u8 as f32, (y > 0.0) as u8 as f32));
    let agree = on.clone().filter(|(x, y)| x == y).count() as f32 / n as f32;
    let timing = ((agree - 0.4) / 0.5).clamp(0.0, 1.0) * (1.0 - off / 0.35).clamp(0.0, 1.0);

    let cfg = YinConfig {
        fmax: 500.0,
        hop_secs: HOP as f32,
        ..YinConfig::default()
    };
    let curve = |x: &[f32], sr: u32| {
        let p = yin(x, sr, cfg).semitones();
        let mut v: Vec<f32> = p.iter().flatten().copied().collect();
        v.sort_by(f32::total_cmp);
        let mid = v.get(v.len() / 2).copied();
        // An octave too high or low is the finder's mistake.
        let near = move |s: f32| mid.map(|m| s - m).filter(|d| d.abs() < 10.0);
        p.into_iter().map(|s| s.and_then(near)).collect::<Vec<_>>()
    };
    let (ta, tb) = (curve(theirs.0, theirs.1), curve(yours.0, yours.1));
    let both: Vec<_> = ta
        .iter()
        .enumerate()
        .filter_map(|(i, x)| {
            let j = usize::try_from(i as isize + best.1).ok()?;
            // Nobody keeps the time to a fiftieth of a second.
            let near = (j.saturating_sub(3)..=j + 3).filter_map(|j| *tb.get(j)?);
            let x = (*x)?;
            let y = near.min_by(|p, q| (p - x).abs().total_cmp(&(q - x).abs()))?;
            Some((x, y))
        })
        .collect();
    // Few voiced moments say nothing about the tone: judge by the rest.
    let tone = if both.len() < 12 {
        (timing + same(best.0)) * 0.5
    } else {
        let far = both.iter().map(|(x, y)| (x - y).abs()).sum::<f32>() / both.len() as f32;
        let near = (1.0 - (far - 0.6) / 4.0).clamp(0.0, 1.0);
        0.5 * near + 0.5 * same(alike(both.iter().copied()))
    };
    Marks {
        timing: timing * 100.0,
        force: same(best.0) * 100.0,
        tone: tone * 100.0,
    }
}

/// The part of a recording that belongs to a line, with soft ends, so that
/// what was heard before it is not in the scene.
pub fn cut_out(t: &Take, from: f64, to: f64) -> Take {
    let sr = t.voice_sr as f64;
    let at = |s: f64| ((t.shift + s - t.start) * sr).max(0.0) as usize;
    let (a, b) = (at(from), at(to).min(t.voice.len()));
    let mut voice = t.voice.get(a.min(b)..b).unwrap_or_default().to_vec();
    let soft = ((0.05 * sr) as usize).max(1);
    let n = voice.len();
    for (i, x) in voice.iter_mut().enumerate() {
        *x *= (i.min(n - 1 - i) as f32 / soft as f32).min(1.0);
    }
    Take {
        voice: Arc::new(voice),
        start: from,
        end: to,
        shift: t.shift + from - t.start - a as f64 / sr,
        ..t.clone()
    }
}

/// The scene without the voices of these lines. In stereo what is in the
/// middle goes; what is left, or a mono sound, is turned down.
pub fn hush(sound: &AudioBuffer, spans: &[(f64, f64)]) -> AudioBuffer {
    let (without, can) = make_karaoke(sound);
    let left = if can { 0.7 } else { 0.08 };
    let sr = sound.sample_rate as f64;
    let mut out = sound.clone();
    for (i, t) in (0..sound.len()).map(|i| (i, i as f64 / sr)) {
        let inside = spans
            .iter()
            .map(|s| ((t - s.0).min(s.1 - t) / 0.06 + 1.0).clamp(0.0, 1.0));
        let f = inside.fold(0.0, f64::max) as f32;
        if f > 0.0 {
            for (o, w) in out.channels.iter_mut().zip(&without.channels) {
                o[i] = o[i] * (1.0 - f) + w[i] * left * f;
            }
        }
    }
    out
}

/// What a voice can be made to sound like.
pub const VOICES: [&str; 4] = ["Normal", "Deep", "High", "Radio"];

pub fn change(t: &Take, kind: &str) -> Take {
    let buf = |x: Vec<f32>| AudioBuffer::mono(t.voice_sr, x);
    let moved = |key| {
        let b = buf(t.voice.to_vec());
        let end = b.duration_secs();
        take::backing(&b, 0.0, end, 1.0, key)
            .channels
            .swap_remove(0)
    };
    let voice = match kind {
        "Deep" => moved(-5),
        "High" => moved(6),
        "Radio" => {
            use crate::dsp::karaoke::Biquad;
            let q = std::f32::consts::FRAC_1_SQRT_2;
            let mut f = [
                Biquad::highpass(t.voice_sr, 500.0, q),
                Biquad::lowpass(t.voice_sr, 2800.0, q),
            ];
            let thin = |x: &f32| f.iter_mut().fold(*x, |x, f| f.process(x));
            let thin: Vec<f32> = t.voice.iter().map(thin).collect();
            let top = thin.iter().fold(1e-4f32, |m, x| m.max(x.abs()));
            thin.iter().map(|x| (x / top * 4.0).tanh() * top).collect()
        }
        _ => return t.clone(),
    };
    Take {
        voice: Arc::new(voice),
        ..t.clone()
    }
}

/// The scene with these voices in place of its own.
pub fn dub(sound: &AudioBuffer, spans: &[(f64, f64)], voices: &[Take]) -> Track {
    let voices: Vec<_> = voices.iter().map(|t| (t.clone(), 1.0)).collect();
    take::sum(&hush(sound, spans), 0.0, &voices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtitles_give_who_says_what_when() {
        let l = read_srt(
            "\u{feff}1\r\n00:00:01,500 --> 00:00:02,000\r\nTHOM: <i>I</i> know.\r\n\r\n\
             2\r\n00:01:03.250 --> 00:01:05,000 X1:3\r\nTwo\r\nrows\r\n\r\nbroken\r\n",
        );
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].start, l[0].end), (1.5, 2.0));
        assert_eq!((l[0].who.as_str(), l[0].text.as_str()), ("THOM", "I know."));
        assert_eq!((l[1].start, l[1].text.as_str()), (63.25, "Two rows"));
        assert!(read_srt("").is_empty());
    }

    /// Two words with a break; `tone` is how the pitch moves.
    fn say(tone: impl Fn(f64) -> f64, late: f64) -> Vec<f32> {
        let sr = 16000.0;
        let mut turn = 0.0;
        (0..(2.0 * sr) as usize)
            .map(|i| {
                let t = i as f64 / sr - late;
                turn += tone(t) / sr;
                let on = (0.1..0.8).contains(&t) || (1.1..1.7).contains(&t);
                let swell = 0.15 + 0.5 * (t * 4.0).sin().abs();
                let x = (1..5).map(|k| (turn * std::f64::consts::TAU * k as f64).sin() / k as f64);
                (x.sum::<f64>() * swell * on as u8 as f64 * 0.4) as f32
            })
            .collect()
    }

    #[test]
    fn the_same_way_of_speaking_is_worth_the_most() {
        let up = |t: f64| 140.0 + 50.0 * (t * 3.0).sin();
        let theirs = say(up, 0.0);
        let mark = |x: &[f32]| judge((&theirs, 16000), (x, 16000));
        let same = mark(&theirs);
        assert!(same.total() > 98.0 && same.letter() == "S", "{same:?}");
        // Another voice, a fifth higher and softer, is as good.
        let other: Vec<f32> = say(|t| up(t) * 1.5, 0.05).iter().map(|x| x * 0.3).collect();
        let other = mark(&other);
        assert!(other.total() > 85.0, "{other:?}");
        let flat = mark(&say(|_| 140.0, 0.0));
        assert!(
            flat.tone < same.tone - 25.0 && flat.timing > 90.0,
            "{flat:?}"
        );
        let late = mark(&say(up, 0.35));
        assert!(late.timing < 40.0, "{late:?}");
        assert_eq!(mark(&vec![0.0; 32000]), Marks::default());
        assert_eq!(mark(&[]), Marks::default());
    }

    #[test]
    fn lines_are_found_where_someone_speaks() {
        let mut x = vec![0.001; 16000];
        x.extend(say(|_| 150.0, 0.0));
        x.extend(vec![0.001; 16000]);
        let l = find_lines(&AudioBuffer::mono(16000, x));
        assert_eq!(l.len(), 1, "the short break joins: {l:?}");
        assert!((l[0].start - 1.1).abs() < 0.1 && (l[0].end - 2.7).abs() < 0.1);
        assert!(find_lines(&AudioBuffer::mono(16000, vec![0.0; 9000])).is_empty());
    }

    #[test]
    fn a_new_voice_takes_the_place_of_the_old_one_only_in_its_line() {
        let sr = 8000;
        let scene = AudioBuffer::mono(sr, vec![0.5; 4 * sr as usize]);
        // Recorded from 0.5 s before the line; heard 0.1 s late.
        let mut voice = vec![0.0; 3 * sr as usize];
        let from = (0.6 * sr as f64) as usize;
        voice[from..from + sr as usize].fill(0.45);
        // A noise before the line.
        voice[..400].fill(0.45);
        let t = Take {
            voice: Arc::new(voice),
            voice_sr: sr,
            start: 0.5,
            end: 2.5,
            speed: 1.0,
            key: 0,
            shift: 0.1,
        };
        let t = cut_out(&t, 1.0, 2.0);
        let track = dub(&scene, &[(1.0, 2.0)], &[t]);
        let Some(voice) = (match &track.quiet {
            crate::audio::buffer::Quiet::Other(b) => Some(&b.channels[0]),
            _ => None,
        }) else {
            panic!("no voice alone")
        };
        let at = |x: &[f32], s: f64| x[(s * sr as f64) as usize];
        assert!(at(voice, 0.52) == 0.0 && at(voice, 1.5) > 0.4 && at(voice, 2.1) == 0.0);
        let all = &track.original.channels[0];
        assert!(at(all, 0.8) > 0.2 && at(all, 3.0) > 0.2);
        // Most of what is heard in the line is the new voice.
        assert!(at(all, 1.5) - at(voice, 1.5) < 0.1);
    }
}
