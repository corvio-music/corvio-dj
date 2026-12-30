//! A guided warm-up of about six minutes: what to sing, when, and what to
//! read meanwhile. Built from exercises published by voice clinics and music
//! schools; the sources are in `docs/DESIGN.md`, section 10.

use super::coach::WordTick;
use super::take::Note;

/// A pause, in place of a note.
pub(super) const R: i32 = -99;

pub(super) enum Shape {
    /// Counts to breathe in and to let out again, without a pitch.
    Breath(&'static [(f64, f64)]),
    /// Semitones above the starting note, and beats.
    Notes(&'static [(i32, f64)]),
    /// The same, but the voice slides there in that many beats.
    Slide(&'static [(i32, f64)]),
    /// Phrases in semitones above do, a beat each and the last note two.
    /// Each is heard first and then sung. With `false` only do is heard.
    Echo(&'static [&'static [i32]], bool),
}

/// The name of a note so many semitones above do.
pub fn solfa(step: i32) -> &'static str {
    match step.rem_euclid(12) {
        0 => "do",
        2 => "re",
        4 => "mi",
        5 => "fa",
        7 => "sol",
        9 => "la",
        11 => "ti",
        _ => "",
    }
}

pub struct Exercise {
    pub name: &'static str,
    /// What to sing it on.
    pub sound: &'static str,
    pub tell: &'static str,
    pub beat: f64,
    pub(super) shape: Shape,
    /// It is sung once for each of these, so many semitones higher.
    pub(super) shifts: &'static [i32],
}

pub const EXERCISES: [Exercise; 8] = [
    Exercise {
        name: "Breath",
        sound: "sss",
        tell: "Hiss evenly",
        beat: 1.0,
        shape: Shape::Breath(&[(4.0, 8.0), (4.0, 8.0), (4.0, 12.0), (4.0, 12.0)]),
        shifts: &[0],
    },
    Exercise {
        name: "Hum",
        sound: "mmm",
        tell: "Lips closed",
        beat: 1.0,
        shape: Shape::Notes(&[(5, 4.0), (R, 2.0)]),
        shifts: &[0; 5],
    },
    Exercise {
        name: "Lip trill",
        sound: "brrr",
        tell: "Loose lips, follow the notes",
        beat: 0.75,
        shape: Shape::Notes(&[
            (0, 0.5),
            (2, 0.5),
            (4, 0.5),
            (5, 0.5),
            (7, 0.5),
            (5, 0.5),
            (4, 0.5),
            (2, 0.5),
            (0, 2.0),
            (R, 2.0),
        ]),
        shifts: &[0, 1, 2, 3, 4, 3, 2, 1],
    },
    Exercise {
        name: "Siren",
        sound: "oo",
        tell: "Slide, do not step",
        beat: 1.0,
        shape: Shape::Slide(&[
            (0, 0.0),
            (7, 4.0),
            (0, 4.0),
            (R, 2.0),
            (0, 0.0),
            (7, 4.0),
            (0, 4.0),
            (R, 2.0),
            (0, 0.0),
            (12, 4.0),
            (0, 4.0),
            (R, 2.0),
            (0, 0.0),
            (12, 4.0),
            (0, 4.0),
            (R, 2.0),
            (0, 0.0),
            (12, 4.0),
            (0, 4.0),
            (R, 2.0),
        ]),
        shifts: &[0],
    },
    Exercise {
        name: "Five notes down",
        sound: "na",
        tell: "One breath each",
        beat: 0.625,
        shape: Shape::Notes(&[(7, 1.0), (5, 1.0), (4, 1.0), (2, 1.0), (0, 2.0), (R, 2.0)]),
        shifts: &[0, 1, 2, 3, 4, 5, 4, 3, 2, 1],
    },
    Exercise {
        name: "Wide steps",
        sound: "nah",
        tell: "Leave out any note that strains",
        beat: 0.625,
        shape: Shape::Notes(&[
            (0, 1.0),
            (4, 1.0),
            (7, 1.0),
            (12, 1.0),
            (7, 1.0),
            (4, 1.0),
            (0, 2.0),
            (R, 2.0),
        ]),
        shifts: &[0, 1, 2, 3, 2, 1],
    },
    Exercise {
        name: "Long notes",
        sound: "oo",
        tell: "Hold it steady, stop before you run out",
        beat: 1.0,
        shape: Shape::Notes(&[
            (5, 4.0),
            (R, 4.0),
            (5, 8.0),
            (R, 4.0),
            (7, 8.0),
            (R, 4.0),
            (3, 12.0),
            (R, 4.0),
        ]),
        shifts: &[0],
    },
    Exercise {
        name: "Cool-down",
        sound: "mmm",
        tell: "Slide down softly",
        beat: 1.0,
        shape: Shape::Slide(&[(7, 0.0), (0, 4.0), (R, 2.0)]),
        shifts: &[5, 4, 3, 2, 1, 0],
    },
];

/// Do re mi: the steps of a scale by their names.
pub const SOLFEGE: [Exercise; 4] = [
    Exercise {
        name: "Do re mi fa sol",
        sound: "do",
        tell: "Listen, then sing it back",
        beat: 0.7,
        shape: Shape::Echo(
            &[&[0, 2, 4], &[4, 2, 0], &[0, 2, 4, 5, 7], &[7, 5, 4, 2, 0]],
            true,
        ),
        shifts: &[0, 2],
    },
    Exercise {
        name: "Whole scale",
        sound: "do",
        tell: "Listen, then sing it back",
        beat: 0.7,
        shape: Shape::Echo(
            &[
                &[0, 2, 4, 5],
                &[7, 9, 11, 12],
                &[0, 2, 4, 5, 7, 9, 11, 12],
                &[12, 11, 9, 7, 5, 4, 2, 0],
            ],
            true,
        ),
        shifts: &[0],
    },
    Exercise {
        name: "Skips",
        sound: "do",
        tell: "Listen, then sing it back",
        beat: 0.8,
        shape: Shape::Echo(
            &[
                &[0, 4],
                &[0, 7],
                &[0, 4, 7],
                &[0, 5],
                &[0, 9],
                &[7, 0],
                &[0, 12],
            ],
            true,
        ),
        shifts: &[0, 2],
    },
    Exercise {
        name: "Only do is given",
        sound: "do",
        tell: "Hear do, find the rest yourself",
        beat: 0.8,
        shape: Shape::Echo(
            &[
                &[0, 2, 4],
                &[0, 4],
                &[0, 7, 4, 0],
                &[0, 5, 4],
                &[0, 2, 7, 0],
            ],
            false,
        ),
        shifts: &[0, 2],
    },
];

/// An exercise worked out for a voice, in seconds from its start.
#[derive(Default)]
pub struct Plan {
    pub notes: Vec<Note>,
    /// When the piano plays which note.
    pub strikes: Vec<(f64, i32)>,
    /// Breathing: from, to, and whether it goes in.
    pub breaths: Vec<(f64, f64, bool)>,
    /// The names of the notes to sing, and when to listen instead.
    pub words: Vec<WordTick>,
    pub listen: Vec<(f64, f64)>,
    pub end: f64,
}

/// A comfortable low note for someone who sings from `low` to `high`.
pub fn first_note(low: i32, high: i32) -> i32 {
    // The highest note of all is 15 above it.
    (low + 3).min(high - 15).max(low)
}

impl Plan {
    /// The same with everything `by` times as long, after the first `wait`.
    pub fn slower(mut self, by: f64, wait: f64) -> Self {
        let at = |t: &mut f64| *t = wait + (*t - wait) * by;
        for n in &mut self.notes {
            (at(&mut n.start), at(&mut n.end));
        }
        for w in &mut self.words {
            (at(&mut w.start), at(&mut w.end));
        }
        self.strikes.iter_mut().for_each(|s| at(&mut s.0));
        for (a, b, _) in &mut self.breaths {
            (at(a), at(b));
        }
        for (a, b) in &mut self.listen {
            (at(a), at(b));
        }
        at(&mut self.end);
        self
    }
}

impl Exercise {
    /// How far its highest note is above its first.
    pub fn top(&self) -> i32 {
        let all: Vec<i32> = match &self.shape {
            Shape::Breath(_) => return 0,
            Shape::Echo(phrases, _) => phrases.concat(),
            Shape::Notes(n) | Shape::Slide(n) => n.iter().map(|s| s.0).collect(),
        };
        let most = |all: &[i32]| all.iter().copied().max().unwrap_or(0);
        most(&all) + most(self.shifts)
    }

    /// Begins after `wait` seconds on `first`; what would go above `high` is
    /// left out.
    pub fn plan(&self, first: i32, high: i32, wait: f64) -> Plan {
        let mut p = Plan::default();
        let mut t = wait;
        let steps = match &self.shape {
            Shape::Breath(all) => {
                for &(i, o) in *all {
                    let (i, o) = (i * self.beat, o * self.beat);
                    p.breaths.push((t, t + i, true));
                    p.breaths.push((t + i, t + i + o, false));
                    t += i + o;
                }
                p.end = t;
                return p;
            }
            Shape::Echo(phrases, all) => {
                self.echo(&mut p, phrases, *all, first, high, t);
                return p;
            }
            Shape::Notes(n) | Shape::Slide(n) => *n,
        };
        let slides = matches!(self.shape, Shape::Slide(_));
        let top = steps.iter().map(|s| s.0).max().unwrap_or(0);
        // One round is always sung, or there would be nothing to do.
        let mut shifts: Vec<i32> = self.shifts.to_vec();
        shifts.retain(|s| first + s + top <= high);
        if shifts.is_empty() {
            shifts.push(0);
        }
        for shift in shifts {
            let mut from: Option<i32> = None;
            for &(step, beats) in steps {
                let long = beats * self.beat;
                if step == R {
                    (t, from) = (t + long, None);
                    continue;
                }
                let midi = (first + shift + step).min(high.max(first));
                match from.filter(|_| slides) {
                    // A slide is shown as the semitones it passes.
                    Some(a) if a != midi => {
                        let n: i32 = (midi - a).abs();
                        for k in 0..=n {
                            let each = long / (n + 1) as f64;
                            p.notes.push(Note {
                                start: t + k as f64 * each,
                                end: t + (k + 1) as f64 * each,
                                midi: a + k * (midi - a).signum(),
                            });
                        }
                        if midi > a {
                            p.strikes.push((t + long, midi));
                        }
                    }
                    _ => {
                        p.strikes.push((t, midi));
                        if long > 0.0 {
                            p.notes.push(Note {
                                start: t,
                                end: t + long - 0.03,
                                midi,
                            });
                        }
                    }
                }
                t += long;
                from = Some(midi);
            }
        }
        p.end = t;
        p
    }

    fn echo(&self, p: &mut Plan, phrases: &[&[i32]], all: bool, first: i32, high: i32, mut t: f64) {
        for shift in self.shifts {
            let low = first + shift;
            for phrase in phrases {
                // What is too high for this voice is left out, but never the
                // first phrase: its low notes are always there to sing.
                let inside: Vec<i32> = phrase.iter().copied().filter(|s| low + s <= high).collect();
                let begun = !p.notes.is_empty();
                if inside.len() < phrase.len() && begun || inside.is_empty() {
                    continue;
                }
                let from = t;
                if all {
                    for (k, s) in inside.iter().enumerate() {
                        p.strikes.push((t + k as f64 * self.beat, low + s));
                    }
                    t += (inside.len() + 1) as f64 * self.beat;
                } else {
                    p.strikes.push((t, low));
                    t += 2.0 * self.beat;
                }
                p.listen.push((from, t));
                for (k, s) in inside.iter().enumerate() {
                    let beats = if k + 1 == inside.len() { 2.0 } else { 1.0 };
                    let end = t + beats * self.beat;
                    p.notes.push(Note {
                        start: t,
                        end: end - 0.03,
                        midi: low + s,
                    });
                    p.words.push(WordTick {
                        start: t,
                        end: end - 0.03,
                        text: solfa(*s).into(),
                        estimated: false,
                        sure: 1.0,
                        note: Some(low + s),
                    });
                    t = end;
                }
                t += self.beat;
            }
        }
        p.end = t;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_minutes_within_the_voice() {
        let first = first_note(48, 72);
        assert_eq!(first, 51);
        let mut all = 0.0;
        for e in &EXERCISES {
            let p = e.plan(first, 72, 0.0);
            assert!(p.notes.iter().all(|n| (48..=72).contains(&n.midi)));
            assert!(p.notes.windows(2).all(|w| w[0].end <= w[1].start + 1e-9));
            assert!(p.strikes.windows(2).all(|w| w[0].0 <= w[1].0));
            assert!(!p.notes.is_empty() || !p.breaths.is_empty(), "{}", e.name);
            all += p.end;
        }
        assert!((330.0..380.0).contains(&all), "{all}");
    }

    #[test]
    fn do_re_mi_is_heard_and_then_sung() {
        let p = SOLFEGE[0].plan(50, 74, 1.0);
        let names: Vec<_> = p.words[..3].iter().map(|w| w.text.as_str()).collect();
        assert_eq!(names, ["do", "re", "mi"]);
        assert_eq!(p.words.len(), p.notes.len());
        for (i, e) in SOLFEGE.iter().enumerate() {
            let p = e.plan(50, 74, 1.0);
            assert!(p.words.iter().all(|w| !w.text.is_empty()));
            // Nothing sounds while you sing, and nothing is sung meanwhile.
            for n in &p.notes {
                assert!(
                    p.listen.iter().all(|l| n.end <= l.0 || n.start >= l.1),
                    "{i}"
                );
                assert!(
                    p.strikes.iter().all(|s| s.0 < n.start || s.0 > n.end),
                    "{i}"
                );
            }
            let heard = p.strikes.len();
            let all = p.notes.len();
            assert!(if i < 3 {
                heard == all
            } else {
                heard == p.listen.len()
            });
        }
    }

    #[test]
    fn a_small_voice_is_not_asked_for_more() {
        for (low, high) in [(50, 60), (45, 46), (60, 90)] {
            let first = first_note(low, high);
            for e in EXERCISES.iter().chain(&SOLFEGE) {
                let p = e.plan(first, high, 2.0);
                assert!(!p.notes.is_empty() || !p.breaths.is_empty());
                assert!(p.notes.iter().all(|n| n.midi <= high && n.midi >= low));
            }
        }
    }
}
