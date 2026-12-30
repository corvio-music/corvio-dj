//! Effects for the DJ's decks. One is chosen, one knob says how much of it, and
//! its length follows the beat. All memory is taken at the start.

use super::effects::Effects;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Echo,
    Reverb,
    Flanger,
    Phaser,
    Repeat,
    Gate,
    Crush,
}

pub const KINDS: [(Kind, &str); 7] = [
    (Kind::Echo, "Echo"),
    (Kind::Reverb, "Reverb"),
    (Kind::Flanger, "Flanger"),
    (Kind::Phaser, "Phaser"),
    (Kind::Repeat, "Repeat"),
    (Kind::Gate, "Gate"),
    (Kind::Crush, "Crush"),
];

/// How an effect is set.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Set {
    pub kind: Kind,
    pub on: bool,
    /// 0 to 1.
    pub amount: f32,
    /// One echo, one repeat, one turn of the flanger: in seconds.
    pub secs: f32,
}

impl Default for Set {
    fn default() -> Self {
        Self {
            kind: Kind::Echo,
            on: false,
            amount: 0.5,
            secs: 0.5,
        }
    }
}

/// Lengths of the reverb's combs and allpasses at 44.1 kHz (Freeverb's).
const COMBS: [usize; 6] = [1116, 1188, 1277, 1356, 1422, 1491];
const PASSES: [usize; 2] = [556, 225];
/// The right side hears a slightly larger room.
const WIDER: usize = 23;
/// The longest repeat.
const LONGEST: f32 = 4.0;

struct Line {
    past: Vec<f32>,
    at: usize,
    dull: f32,
}

impl Line {
    fn new(len: usize) -> Self {
        Self {
            past: vec![0.0; len.max(1)],
            at: 0,
            dull: 0.0,
        }
    }
    fn comb(&mut self, x: f32) -> f32 {
        let y = self.past[self.at];
        self.dull = y * 0.75 + self.dull * 0.25 + 1e-20;
        self.past[self.at] = x + self.dull * 0.84;
        self.at = (self.at + 1) % self.past.len();
        y
    }
    fn pass(&mut self, x: f32) -> f32 {
        let old = self.past[self.at];
        self.past[self.at] = x + old * 0.5;
        self.at = (self.at + 1) % self.past.len();
        old - x
    }
}

pub struct Rack {
    rate: f32,
    set: Set,
    /// How far it is on, so that it comes and goes without a click.
    wet: f32,
    echo: Effects,
    room: [(Vec<Line>, Vec<Line>); 2],
    turn: f32,
    /// What was heard, for the flanger and the repeats.
    past: Vec<[f32; 2]>,
    at: usize,
    phase: [[[f32; 2]; 6]; 2],
    back: [f32; 2],
    /// Frames since the repeats began.
    since: usize,
    held: [f32; 2],
    hold: f32,
}

impl Rack {
    pub fn new(rate: u32) -> Self {
        let by = rate as f32 / 44_100.0;
        let long = |n: &usize, side: usize| ((n + side * WIDER) as f32 * by) as usize;
        let room = [0, 1].map(|s| {
            let lines = |of: &[usize]| of.iter().map(|n| Line::new(long(n, s))).collect();
            (lines(&COMBS), lines(&PASSES))
        });
        Self {
            rate: rate as f32,
            set: Set::default(),
            wet: 0.0,
            echo: Effects::new(rate),
            room,
            turn: 0.0,
            past: vec![[0.0; 2]; (LONGEST * rate as f32) as usize + 1],
            at: 0,
            phase: Default::default(),
            back: [0.0; 2],
            since: 0,
            held: [0.0; 2],
            hold: 0.0,
        }
    }

    pub fn set(&mut self, set: Set) {
        if set.kind != self.set.kind {
            self.wet = 0.0;
        }
        if set.on && (!self.set.on || set.kind != self.set.kind) {
            self.since = 0;
            self.turn = 0.0;
        }
        self.set = set;
        let echo = set.on && set.kind == Kind::Echo;
        self.echo
            .echo(if echo { set.amount } else { 0.0 }, set.secs);
    }

    #[inline]
    pub fn run(&mut self, x: [f32; 2]) -> [f32; 2] {
        // The echo dies away by itself after it is turned off.
        let x = self.echo.run(x);
        self.past[self.at] = x;
        let now = self.at;
        self.at = (self.at + 1) % self.past.len();
        let want = if self.set.on { 1.0 } else { 0.0 };
        self.wet += (want - self.wet) * (120.0 / self.rate);
        if self.set.kind == Kind::Echo || (self.wet < 1e-3 && !self.set.on) {
            return x;
        }
        let by = self.set.amount.clamp(0.0, 1.0);
        let long = (self.set.secs * self.rate).max(64.0);
        self.turn = (self.turn + 1.0 / long).fract();
        let out = match self.set.kind {
            Kind::Echo => x,
            Kind::Reverb => self.reverb(x, by),
            Kind::Flanger => self.flanger(x, by, now),
            Kind::Phaser => self.phaser(x, by),
            Kind::Repeat => self.repeat(x, by, now, long as usize),
            Kind::Gate => {
                // Open in the first half, with soft edges.
                let open = ((0.5 - (self.turn - 0.25).abs() * 2.0) * 60.0 + 0.5).clamp(0.0, 1.0);
                x.map(|v| v * (1.0 - by * (1.0 - open)))
            }
            Kind::Crush => {
                self.hold += 1.0;
                if self.hold >= 1.0 + by * by * 30.0 {
                    self.hold = 0.0;
                    let steps = 2f32.powf(12.0 - 8.0 * by);
                    self.held = x.map(|v| (v * steps).round() / steps);
                }
                self.held
            }
        };
        [0, 1].map(|c| x[c] + (out[c] - x[c]) * self.wet)
    }

    fn reverb(&mut self, x: [f32; 2], by: f32) -> [f32; 2] {
        let input = (x[0] + x[1]) * 0.02;
        [0, 1].map(|c| {
            let (combs, passes) = &mut self.room[c];
            let y: f32 = combs.iter_mut().map(|l| l.comb(input)).sum();
            let y = passes.iter_mut().fold(y, |y, l| l.pass(y));
            x[c] * (1.0 - by * 0.4) + y * by * 3.0
        })
    }

    fn flanger(&mut self, x: [f32; 2], by: f32, now: usize) -> [f32; 2] {
        let n = self.past.len();
        let sweep = 0.5 - 0.5 * (self.turn * TAU).cos();
        let late = (0.0008 + 0.007 * sweep) * self.rate;
        let (i, f) = (late as usize, late.fract());
        let old = |k: usize| self.past[(now + n - k) % n];
        let (a, b) = (old(i), old(i + 1));
        [0, 1].map(|c| (x[c] + (a[c] + (b[c] - a[c]) * f) * by) / (1.0 + by * 0.5))
    }

    fn phaser(&mut self, x: [f32; 2], by: f32) -> [f32; 2] {
        let sweep = 0.5 - 0.5 * (self.turn * TAU).cos();
        let hz = 200.0 * 20f32.powf(sweep);
        let g = (PI * hz / self.rate).min(1.3).tan();
        let a = (g - 1.0) / (g + 1.0);
        [0, 1].map(|c| {
            let mut y = x[c] + self.back[c] * 0.5 * by;
            for z in &mut self.phase[c] {
                let out = a * y + z[0] - a * z[1];
                *z = [y, out];
                y = out;
            }
            self.back[c] = y;
            (x[c] + y * by) / (1.0 + by * 0.5)
        })
    }

    /// What came when it was switched on, again and again.
    fn repeat(&mut self, x: [f32; 2], by: f32, now: usize, long: usize) -> [f32; 2] {
        let n = self.past.len();
        let long = long.min(n - 1);
        // The line of the past goes on being written, so what was caught is
        // written anew each time round.
        let out = if self.since < long {
            x
        } else {
            self.past[(now + n - long) % n]
        };
        self.since = self.since.saturating_add(1);
        self.past[now] = out;
        let edge = (self.since % long).min(long - self.since % long) as f32;
        let soft = (edge / (0.002 * self.rate)).min(1.0);
        [0, 1].map(|c| x[c] * (1.0 - by) + out[c] * by * soft)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_effect_is_silent_when_off_and_never_runs_away() {
        for (kind, name) in KINDS {
            let mut r = Rack::new(8000);
            let set = |on| Set {
                kind,
                on,
                amount: 1.0,
                secs: 0.1,
            };
            r.set(set(false));
            let tone = |i: usize| [(i as f32 * 0.3).sin() * 0.5; 2];
            for i in 0..4000 {
                assert_eq!(r.run(tone(i)), tone(i), "{name} is off");
            }
            r.set(set(true));
            let mut changed = 0.0f32;
            for i in 0..40_000 {
                let y = r.run(tone(i));
                assert!(y[0].abs() < 3.0, "{name}: {}", y[0]);
                changed = changed.max((y[0] - tone(i)[0]).abs());
            }
            assert!(changed > 0.05, "{name} does nothing");
            r.set(set(false));
            (0..80_000).for_each(|_| {
                r.run([0.0; 2]);
            });
            assert!(r.run([0.0; 2])[0].abs() < 1e-3, "{name} ends");
        }
    }
}
