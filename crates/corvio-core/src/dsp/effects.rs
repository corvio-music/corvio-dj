//! What a DJ turns while a song plays: one knob that filters, one that echoes.
//! All memory is taken at the start, so the audio thread may use both.

use std::f32::consts::PI;

/// The longest time between a sound and its echo.
const LONGEST: f32 = 2.0;

pub struct Effects {
    rate: f32,
    /// -1: only what is low. 0: everything. 1: only what is high.
    filter: f32,
    filter_now: f32,
    /// How the filter is set (g, k), and what each side remembers.
    set: [f32; 2],
    left: u32,
    z: [[f32; 2]; 2],
    /// 0 to 1.
    echo: f32,
    echo_now: f32,
    /// Frames until the echo.
    gap: usize,
    past: Vec<[f32; 2]>,
    at: usize,
}

impl Effects {
    pub fn new(rate: u32) -> Self {
        Self {
            rate: rate as f32,
            filter: 0.0,
            filter_now: 0.0,
            set: [0.0; 2],
            left: 0,
            z: Default::default(),
            echo: 0.0,
            echo_now: 0.0,
            gap: rate as usize / 2,
            past: vec![[0.0; 2]; (LONGEST * rate as f32) as usize + 1],
            at: 0,
        }
    }

    pub fn filter(&mut self, by: f32) {
        self.filter = by.clamp(-1.0, 1.0);
    }

    /// How loud the echo is, and how many seconds later it comes.
    pub fn echo(&mut self, by: f32, secs: f32) {
        self.echo = by.clamp(0.0, 1.0);
        let most = self.past.len() - 1;
        self.gap = ((secs * self.rate) as usize).clamp(1, most);
    }

    #[inline]
    pub fn run(&mut self, mut x: [f32; 2]) -> [f32; 2] {
        // Knobs move in steps; the sound must not.
        let slow = 60.0 / self.rate;
        self.filter_now += (self.filter - self.filter_now) * slow;
        self.echo_now += (self.echo - self.echo_now) * slow;

        let by = self.filter_now;
        if by.abs() > 0.02 {
            if self.left == 0 {
                self.left = 32;
                // Evenly by ear: from everything down to 150 Hz, or up to 7 kHz.
                let hz = if by < 0.0 {
                    18_000.0 * (150.0f32 / 18_000.0).powf(-by)
                } else {
                    25.0 * (7_000.0f32 / 25.0).powf(by)
                };
                self.set = [(PI * (hz / self.rate).min(0.45)).tan(), 1.1];
            }
            self.left -= 1;
            // A state variable filter: steady while it is turned.
            let [g, k] = self.set;
            let a = 1.0 / (1.0 + g * (g + k));
            for (x, z) in x.iter_mut().zip(&mut self.z) {
                let high = (*x - (g + k) * z[0] - z[1]) * a;
                let mid = g * high + z[0];
                let low = g * mid + z[1];
                *z = [g * high + mid, g * mid + low];
                // Comes in over the first bit of the knob, without a click.
                let wet = ((by.abs() - 0.02) * 20.0).min(1.0);
                let out = if by < 0.0 { low } else { high };
                *x += (out - *x) * wet;
            }
        } else {
            self.z = Default::default();
        }

        let n = self.past.len();
        let old = self.past[(self.at + n - self.gap) % n];
        let on = self.echo_now;
        // What has begun to echo dies away after the knob is back at 0.
        self.past[self.at] = [0, 1].map(|c| {
            let keep = x[c] * on + old[c] * (0.25 + 0.4 * on);
            if keep.abs() < 1e-9 {
                0.0
            } else {
                keep
            }
        });
        self.at = (self.at + 1) % n;
        [x[0] + old[0] * 0.8, x[1] + old[1] * 0.8]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(by: f32, hz: f32) -> f32 {
        let mut e = Effects::new(48_000);
        e.filter(by);
        let turn = std::f32::consts::TAU * hz / 48_000.0;
        let out = (0..48_000).map(|i| e.run([(turn * i as f32).sin(); 2])[0]);
        out.skip(30_000).fold(0f32, |m, x| m.max(x.abs()))
    }

    #[test]
    fn one_way_leaves_the_low_the_other_the_high() {
        assert!((level(0.0, 1000.0) - 1.0).abs() < 0.001, "off is off");
        assert!(level(-0.9, 60.0) > 0.8 && level(-0.9, 4000.0) < 0.02);
        assert!(level(0.8, 10_000.0) > 0.8 && level(0.8, 60.0) < 0.02);
    }

    #[test]
    fn a_click_comes_back_quieter_each_time_and_ends() {
        let mut e = Effects::new(1000);
        e.echo(0.5, 0.1);
        (0..500).for_each(|_| {
            e.run([0.0; 2]);
        });
        let out: Vec<f32> = (0..3000)
            .map(|i| e.run([(i == 0) as u8 as f32; 2])[1])
            .collect();
        assert_eq!(out[0], 1.0);
        assert!(out[100] > 0.2 && out[200] < out[100] && out[200] > 0.05);
        assert!(out[50] == 0.0 && out[2900].abs() < 1e-3);
    }
}
