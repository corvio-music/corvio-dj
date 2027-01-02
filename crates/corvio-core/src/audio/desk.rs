//! The DJ's desk: two decks and the mixer between them, on one audio thread.
//!
//! The rules are those of [`super::engine`]: the audio thread never locks,
//! allocates or frees. Orders come through a ring buffer, what is no longer
//! needed goes back through another, and the state is read from atomics.
//!
//! One deck: song, tempo and key (WSOLA), gain, three bands, filter, effects,
//! fader, crossfader. Then the samples, the main volume and a limiter.

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use anyhow::{anyhow, Result};
use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{FromSample, SizedSample};

use super::buffer::{AudioBuffer, SharedTrack};
use super::engine::{Clock, EngineStatus, Hand};
use crate::dsp::effects::Effects;
use crate::dsp::karaoke::Cancel;
use crate::dsp::rack::{Rack, Set};
use crate::dsp::tempo::Grid;
use crate::dsp::tiny;
use crate::dsp::wsola::Wsola;

pub const DECKS: usize = 2;
pub const UNITS: usize = 2;
pub const SAMPLES: usize = 8;

/// What one deck is told. Times are seconds of the song.
pub enum Do {
    Load(SharedTrack, Box<Wsola>, Option<Grid>),
    Play,
    Pause,
    Seek(f64),
    /// So many seconds on or back from wherever it is by then, so that quick
    /// ones add up.
    Jump(f64),
    /// The platter is held and stands here. None: let go.
    Hold(Option<f64>),
    /// Repeat from here to there. None: play on.
    Loop(Option<(f64, f64)>),
    /// Repeat this much from now on, and afterwards be where the song would
    /// have been without it. None: end it.
    Roll(Option<f64>),
    /// Remember where the song would be without what comes now (slip).
    Leave,
    /// And go there.
    Back,
    /// Backwards for as long as it is on, as a record turned by hand.
    Reverse(bool),
    /// Stop as a record does whose motor is switched off, in so many seconds.
    Brake(f64),
    /// 1 is the speed of the recording.
    Tempo(f64),
    /// Faster or slower for as long as a key is held: 0.03 is 3% faster.
    Bend(f64),
    /// The tempo leaves the key as it is.
    KeyLock(bool),
    /// Semitones up or down.
    Key(f64),
    /// Take tempo and beat from the other deck.
    Sync(bool),
    Grid(Option<Grid>),
    /// Loudness before the bands, 1 is as it is.
    Gain(f32),
    /// Low, middle, high: 0 silent, 1 as it is.
    Bands([f32; 3]),
    Filter(f32),
    Fader(f32),
    Vocals(bool),
    /// Heard in the headphones.
    Listen(bool),
}

pub enum Order {
    Deck(usize, Do),
    /// -1 is deck A alone, 1 deck B alone.
    Cross(f32),
    /// 0: a slow blend. 1: a cut close to the edges.
    Curve(f32),
    Volume(f32),
    /// An effect, and which decks it works on.
    Unit(usize, Set, [bool; DECKS]),
    Sample(usize, Option<Arc<AudioBuffer>>),
    /// Play a sample from its start: once, or until it is hit again.
    Hit(usize, bool),
    SampleVolume(f32),
    /// In the headphones: 0 only what is listened to, 1 only the main sound.
    PhonesMix(f32),
    PhonesVolume(f32),
    /// The headphones on the left, the main sound on the right, both in mono:
    /// for one output and a cable that splits it.
    Split(bool),
    /// Where the headphones' sound goes, left and right in turn.
    Phones(Option<rtrb::Producer<f32>>),
    /// The same for a recording of the main sound.
    Record(Option<rtrb::Producer<f32>>),
}

enum Garbage {
    Song(
        #[allow(dead_code)] SharedTrack,
        #[allow(dead_code)] Box<Wsola>,
    ),
    Sample(#[allow(dead_code)] Arc<AudioBuffer>),
    Pipe(#[allow(dead_code)] rtrb::Producer<f32>),
}

/// What one deck shows.
#[derive(Default)]
pub struct DeckStatus {
    clock: EngineStatus,
    playing: AtomicBool,
    peak: AtomicU32,
    tempo: AtomicU32,
}

impl DeckStatus {
    /// Seconds into the song.
    pub fn position(&self) -> f64 {
        self.clock.exactly()
    }
    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }
    pub fn peak(&self) -> f32 {
        f32::from_bits(self.peak.load(Ordering::Relaxed))
    }
    /// With Sync this is not what the fader says.
    pub fn tempo(&self) -> f64 {
        f32::from_bits(self.tempo.load(Ordering::Relaxed)) as f64
    }
}

#[derive(Default)]
pub struct Status {
    pub decks: [DeckStatus; DECKS],
    peaks: [AtomicU32; 2],
    /// The limiter had to turn the sound down in the last block.
    pub limited: AtomicBool,
}

impl Status {
    /// The main sound, left and right, before the limiter.
    pub fn peaks(&self) -> [f32; 2] {
        [0, 1].map(|c| f32::from_bits(self.peaks[c].load(Ordering::Relaxed)))
    }
}

/// Two poles, in the form that stays steady while it is turned.
#[derive(Clone, Copy, Default)]
struct Pole {
    z: [[f32; 2]; 2],
}

impl Pole {
    /// Low and high part. `g`: tan(pi * hz / rate).
    fn run(&mut self, g: f32, c: usize, x: f32) -> (f32, f32) {
        const K: f32 = std::f32::consts::SQRT_2;
        let z = &mut self.z[c];
        let high = (x - (g + K) * z[0] - z[1]) / (1.0 + g * (g + K));
        let mid = g * high + z[0];
        let low = g * mid + z[1];
        *z = [g * high + mid, g * mid + low];
        (low, high)
    }
}

/// Splits the sound at 250 and 2500 Hz. All bands at 1 give back every
/// frequency as loud as it was.
#[derive(Default)]
struct Bands {
    gain: [f32; 3],
    now: [f32; 3],
    g: [f32; 2],
    poles: [Pole; 9],
}

impl Bands {
    fn new(rate: f32) -> Self {
        Self {
            gain: [1.0; 3],
            now: [1.0; 3],
            g: [250.0, 2500.0].map(|hz: f32| (PI * hz / rate).min(1.4).tan()),
            ..Default::default()
        }
    }

    fn run(&mut self, x: [f32; 2], slow: f32) -> [f32; 2] {
        for (n, g) in self.now.iter_mut().zip(self.gain) {
            *n += (g - *n) * slow;
        }
        let [g, h] = self.g;
        let p = &mut self.poles;
        [0, 1].map(|c| {
            // Fourth order each way: the same filter twice.
            let (l, u) = p[0].run(g, c, x[c]);
            let low = p[1].run(g, c, l).0;
            let rest = p[2].run(g, c, u).1;
            let (l, u) = p[3].run(h, c, rest);
            let mid = p[4].run(h, c, l).0;
            let high = p[5].run(h, c, u).1;
            // The low band has to turn as the others do at the second split.
            let (l, u) = p[6].run(h, c, low);
            let low = p[7].run(h, c, l).0 + p[8].run(h, c, u).1;
            low * self.now[0] + mid * self.now[1] + high * self.now[2]
        })
    }
}

/// The song read at any speed, also backwards, with the pitch that goes with it.
struct Spin {
    /// In frames of the song.
    at: f64,
    /// 1 is as fast as recorded.
    speed: f64,
    /// How much slower it gets in a second.
    slower: f64,
    /// Let go: it fades out.
    over: bool,
    gain: f32,
}

struct Deck {
    song: Option<(SharedTrack, Box<Wsola>)>,
    grid: Option<Grid>,
    running: bool,
    /// Up and down when it starts and stops, without a click.
    ramp: f32,
    tempo: f64,
    bend: f64,
    /// What the other deck's beat asks for on top.
    pull: f64,
    /// Beats it was pushed off the other's beat by hand, and is to stay there.
    push: f64,
    sync: bool,
    /// Jump onto the other deck's beat at the next block.
    align: bool,
    lock: bool,
    key: f64,
    repeat: Option<(f64, f64)>,
    /// During a roll or a slip: where the song would be, in seconds.
    slip: Option<f64>,
    spin: Option<Spin>,
    hand: Hand,
    cancel: Cancel,
    vocals: bool,
    quiet: f32,

    gain: f32,
    fader: f32,
    /// Gain and fader with the crossfader, as they are now.
    now: [f32; 2],
    bands: Bands,
    filter: Effects,
    listen: bool,

    step: f64,
    phase: f64,
    a: [f32; 2],
    b: [f32; 2],
    /// Where this stretch of playing began, for the clock.
    from: f64,
    jumped: bool,
}

impl Deck {
    fn new(rate: u32) -> Self {
        Self {
            song: None,
            grid: None,
            running: false,
            ramp: 0.0,
            tempo: 1.0,
            bend: 0.0,
            pull: 0.0,
            push: 0.0,
            sync: false,
            align: false,
            lock: true,
            key: 0.0,
            repeat: None,
            slip: None,
            spin: None,
            hand: Hand::default(),
            cancel: Cancel::new(rate),
            vocals: true,
            quiet: 0.0,
            gain: 1.0,
            fader: 1.0,
            now: [1.0, 0.0],
            bands: Bands::new(rate as f32),
            filter: Effects::new(rate),
            listen: false,
            step: 1.0,
            phase: 0.0,
            a: [0.0; 2],
            b: [0.0; 2],
            from: 0.0,
            jumped: false,
        }
    }

    fn rate(&self) -> f64 {
        let song = self.song.as_ref();
        song.map_or(44_100.0, |s| s.0.original.sample_rate as f64)
    }

    /// Seconds into the song.
    fn at(&self) -> f64 {
        if let Some(s) = self.spin.as_ref().filter(|s| !s.over) {
            return s.at / self.rate();
        }
        let song = self.song.as_ref();
        song.map_or(0.0, |s| s.1.next_sample()) / self.rate()
    }

    fn seek(&mut self, secs: f64) {
        let rate = self.rate();
        if let Some((_, w)) = &mut self.song {
            w.set_position((secs * rate).max(0.0));
            self.from = secs.max(0.0);
            self.jumped = true;
        }
    }

    fn pace(&self) -> f64 {
        (self.tempo + self.bend + self.pull).clamp(0.25, 3.0)
    }

    /// Without key lock the song is simply played faster, as a record is.
    fn apply(&mut self, device: f64) {
        let pace = self.pace();
        let key = 2f64.powf(self.key / 12.0);
        let pitch = if self.lock { key } else { key * pace };
        self.step = self.rate() / device * pitch;
        if let Some((_, w)) = &mut self.song {
            w.set_speed(pace / pitch);
        }
    }

    fn frame(&mut self, slow: f32) -> [f32; 2] {
        let Some((track, w)) = &mut self.song else {
            return [0.0; 2];
        };
        if self.ramp <= 0.0 && !self.running {
            return [0.0; 2];
        }
        if w.needs_hop() {
            let (pos, rate) = (w.position(), track.original.sample_rate as f64);
            // shortcut: a loop turns at the next step of the stretcher, up to
            // 12 ms late, and makes up for it at its start. The beat stays.
            if let Some((from, to)) = self.repeat {
                let long = (to - from) * rate;
                if pos >= to * rate && long > 1.0 {
                    w.set_position(from * rate + (pos - to * rate) % long);
                    self.from = from;
                    self.jumped = true;
                }
            }
            if pos >= track.original.len() as f64 {
                self.running = false;
            }
            // From the next step of the stretcher on, which blends them.
            let clean = track.clean.get().filter(|_| !self.vocals);
            w.hop(clean.unwrap_or(&track.original));
        }
        let mut f = w.pop();
        let cancel = !self.vocals && track.clean.get().is_none();
        let want = if cancel { 1.0 } else { 0.0 };
        if want > 0.0 || self.quiet > 0.001 {
            self.quiet += (want - self.quiet) * slow;
            let without = self.cancel.run(f);
            f = [0, 1].map(|c| f[c] + (without[c] - f[c]) * self.quiet);
        }
        f
    }

    fn spin(&mut self, speed: f64, slower: f64) {
        let at = self.at() * self.rate();
        self.spin = Some(Spin {
            at,
            speed,
            slower,
            over: false,
            gain: 0.0,
        });
    }

    /// Reverse and brake: over `x`, with a short blend at both ends.
    fn turn(&mut self, x: [f32; 2], device: f64) -> [f32; 2] {
        let Some(s) = &mut self.spin else { return x };
        let Some((track, _)) = &self.song else {
            return x;
        };
        let clean = track.clean.get().filter(|_| !self.vocals);
        let sound = clean.unwrap_or(&track.original);
        let (i, f) = (s.at.floor() as isize, s.at.fract() as f32);
        let y = [0, 1].map(|c| {
            let c = c.min(sound.num_channels() - 1);
            let a = sound.get(c, i);
            (a + (sound.get(c, i + 1) - a) * f) * self.ramp
        });
        let step = (250.0 / device) as f32;
        s.gain = (s.gain + if s.over { -step } else { step }).clamp(0.0, 1.0);
        let g = s.gain;
        s.at = (s.at + s.speed * sound.sample_rate as f64 / device).clamp(0.0, sound.len() as f64);
        if s.slower > 0.0 && !s.over {
            s.speed -= s.slower / device;
            if s.speed <= 0.0 {
                let at = s.at / sound.sample_rate as f64;
                (self.spin, self.running, self.ramp) = (None, false, 0.0);
                self.seek(at);
                return [0.0; 2];
            }
        } else if s.over && g == 0.0 {
            self.spin = None;
        }
        [0, 1].map(|c| x[c] + (y[c] - x[c]) * g)
    }

    /// The next sample of the device, before the fader.
    fn next(&mut self, device: f64, slow: f32) -> [f32; 2] {
        // 4 ms: a start on the beat should still sound like one.
        let step = (250.0 / device) as f32;
        let want = if self.running { 1.0 } else { 0.0 };
        self.ramp += (want - self.ramp).clamp(-step, step);
        let t = self.phase as f32;
        let mut x = [0, 1].map(|c| (self.a[c] + (self.b[c] - self.a[c]) * t) * self.ramp);
        self.phase += self.step;
        while self.phase >= 1.0 {
            self.phase -= 1.0;
            self.a = self.b;
            self.b = self.frame(slow);
        }
        x = self.turn(x, device);
        if let Some((track, _)) = &self.song {
            if self.hand.moves() {
                let rate = track.original.sample_rate as f64 / device;
                let h = self.hand.next(&track.original, rate, device);
                x = [x[0] + h[0], x[1] + h[1]];
            }
        }
        self.now[0] += (self.gain - self.now[0]) * slow;
        let x = x.map(|v| v * self.now[0]);
        self.filter.run(self.bands.run(x, slow))
    }
}

struct Voice {
    sound: Option<Arc<AudioBuffer>>,
    at: f64,
    going: bool,
    again: bool,
    gain: f32,
}

struct Mixer {
    decks: [Deck; DECKS],
    units: [[Rack; DECKS]; UNITS],
    cross: f32,
    curve: f32,
    volume: f32,
    volume_now: f32,
    samples: [Voice; SAMPLES],
    sample_volume: f32,
    phones_mix: f32,
    phones_volume: f32,
    split: bool,
    phones: Option<rtrb::Producer<f32>>,
    record: Option<rtrb::Producer<f32>>,
    limit: f32,
    device: f64,
    orders: rtrb::Consumer<Order>,
    garbage: rtrb::Producer<Garbage>,
    status: Arc<Status>,
}

/// How far a deck is behind another's beat, in beats from -0.5 to 0.5, and
/// what its tempo must be to go along. Half or twice the beat also fits.
fn against(own: (Grid, f64), other: (Grid, f64, f64)) -> (f64, f64) {
    let (grid, at) = own;
    let (lead, lead_at, lead_tempo) = other;
    let want = |k: f64| lead_tempo * grid.beat * k / lead.beat;
    let near = |k: &f64| want(*k).log2().abs();
    let ks = [1.0, 0.5, 2.0];
    let k = ks.into_iter().min_by(|a, b| near(a).total_cmp(&near(b)));
    let k = k.unwrap();
    let off = (lead_at - lead.first) / lead.beat - (at - grid.first) / (grid.beat * k);
    (off - off.round(), want(k))
}

impl Mixer {
    fn new(
        rate: u32,
        orders: rtrb::Consumer<Order>,
        garbage: rtrb::Producer<Garbage>,
        status: Arc<Status>,
    ) -> Self {
        Self {
            decks: [0; DECKS].map(|_| Deck::new(rate)),
            units: [0; UNITS].map(|_| [0; DECKS].map(|_| Rack::new(rate))),
            cross: 0.0,
            curve: 0.0,
            volume: 1.0,
            volume_now: 1.0,
            samples: [0; SAMPLES].map(|_| Voice {
                sound: None,
                at: 0.0,
                going: false,
                again: false,
                gain: 0.0,
            }),
            sample_volume: 0.8,
            phones_mix: 0.0,
            phones_volume: 0.8,
            split: false,
            phones: None,
            record: None,
            limit: 1.0,
            device: rate as f64,
            orders,
            garbage,
            status,
        }
    }

    fn throw(&mut self, old: Option<Garbage>) {
        if let Some(old) = old {
            if let Err(rtrb::PushError::Full(old)) = self.garbage.push(old) {
                // Freeing here could stutter; losing it is only memory.
                std::mem::forget(old);
            }
        }
    }

    fn take_orders(&mut self) {
        while let Ok(order) = self.orders.pop() {
            match order {
                Order::Deck(i, d) => self.tell(i.min(DECKS - 1), d),
                Order::Cross(x) => self.cross = x.clamp(-1.0, 1.0),
                Order::Curve(x) => self.curve = x.clamp(0.0, 1.0),
                Order::Volume(x) => self.volume = x.clamp(0.0, 2.0),
                Order::Unit(i, set, to) => {
                    for (r, to) in self.units[i].iter_mut().zip(to) {
                        let on = set.on && to;
                        r.set(Set { on, ..set });
                    }
                }
                Order::Sample(i, sound) => {
                    let v = &mut self.samples[i];
                    v.going = false;
                    let old = std::mem::replace(&mut v.sound, sound);
                    self.throw(old.map(Garbage::Sample));
                }
                Order::Hit(i, again) => {
                    let v = &mut self.samples[i];
                    let ends = v.going && v.again && again;
                    (v.at, v.again) = (0.0, again);
                    v.going = !ends && v.sound.is_some();
                }
                Order::SampleVolume(x) => self.sample_volume = x.clamp(0.0, 1.5),
                Order::PhonesMix(x) => self.phones_mix = x.clamp(0.0, 1.0),
                Order::PhonesVolume(x) => self.phones_volume = x.clamp(0.0, 1.5),
                Order::Split(on) => self.split = on,
                Order::Phones(p) => {
                    let old = std::mem::replace(&mut self.phones, p);
                    self.throw(old.map(Garbage::Pipe));
                }
                Order::Record(p) => {
                    let old = std::mem::replace(&mut self.record, p);
                    self.throw(old.map(Garbage::Pipe));
                }
            }
        }
    }

    fn tell(&mut self, i: usize, what: Do) {
        let device = self.device;
        let d = &mut self.decks[i];
        match what {
            Do::Load(track, mut w, grid) => {
                w.reset(0.0);
                d.cancel = Cancel::new(track.original.sample_rate);
                let old = d.song.replace((track, w));
                (d.grid, d.running, d.ramp) = (grid, false, 0.0);
                (d.phase, d.a, d.b) = (0.0, [0.0; 2], [0.0; 2]);
                (d.repeat, d.slip, d.spin, d.from) = (None, None, None, 0.0);
                d.pull = 0.0;
                self.throw(old.map(|o| Garbage::Song(o.0, o.1)));
            }
            Do::Play => {
                d.align = d.sync && !d.running;
                // Play during a brake: on from here.
                if d.spin.as_ref().is_some_and(|s| s.slower > 0.0) {
                    let at = d.at();
                    d.spin = None;
                    d.seek(at);
                }
                d.running = d.song.is_some();
            }
            Do::Pause => d.running = false,
            Do::Jump(by) => {
                let at = d.at() + by;
                return self.tell(i, Do::Seek(at));
            }
            Do::Seek(at) => {
                d.spin = None;
                d.seek(at);
                d.align = d.sync && d.running;
            }
            Do::Hold(at) => {
                let rate = d.rate();
                d.hand.hold(at.map(|a| a * rate));
            }
            Do::Loop(r) => d.repeat = r.filter(|r| r.1 > r.0),
            Do::Roll(Some(long)) => {
                let at = d.at();
                d.slip = d.slip.or(Some(at));
                d.repeat = Some((at, at + long.max(0.01)));
            }
            Do::Roll(None) => {
                if let Some(at) = d.slip.take() {
                    d.repeat = None;
                    d.seek(at);
                }
            }
            Do::Leave => d.slip = d.slip.or(Some(d.at())),
            Do::Back => {
                if let Some(at) = d.slip.take() {
                    d.spin = None;
                    d.seek(at);
                }
            }
            Do::Reverse(true) if d.running => d.spin(-d.pace(), 0.0),
            Do::Brake(secs) if d.running => d.spin(d.pace(), d.pace() / secs.max(0.05)),
            Do::Reverse(true) | Do::Brake(_) => {}
            Do::Reverse(false) => {
                if let Some(s) = d.spin.as_ref().filter(|s| s.speed < 0.0 && !s.over) {
                    let at = s.at / d.rate();
                    d.seek(at);
                    d.spin.as_mut().unwrap().over = true;
                }
            }
            Do::Tempo(x) => d.tempo = x.clamp(0.25, 3.0),
            Do::Bend(x) => d.bend = x.clamp(-0.5, 0.5),
            Do::KeyLock(on) => d.lock = on,
            Do::Key(x) => d.key = x.clamp(-12.0, 12.0),
            Do::Sync(on) => {
                (d.sync, d.align) = (on, on);
                if !on {
                    d.pull = 0.0;
                } else {
                    // They cannot both follow.
                    self.decks[1 - i].sync = false;
                    self.decks[1 - i].pull = 0.0;
                }
            }
            Do::Grid(g) => d.grid = g,
            Do::Gain(x) => d.gain = x.clamp(0.0, 8.0),
            Do::Bands(x) => d.bands.gain = x.map(|x| x.clamp(0.0, 4.0)),
            Do::Filter(x) => d.filter.filter(x),
            Do::Fader(x) => d.fader = x.clamp(0.0, 1.0),
            Do::Vocals(on) => d.vocals = on,
            Do::Listen(on) => d.listen = on,
        }
        self.decks[i].apply(device);
    }

    /// Keep a deck on the other one's beat.
    fn follow(&mut self) {
        for i in 0..DECKS {
            let lead = &self.decks[1 - i];
            let d = &self.decks[i];
            if !d.sync || d.spin.is_some() {
                continue;
            }
            let (Some(own), Some(grid)) = (d.grid, lead.grid) else {
                continue;
            };
            if lead.song.is_none() {
                continue;
            }
            let (off, tempo) = against((own, d.at()), (grid, lead.at(), lead.pace()));
            let going = lead.running && d.running;
            let (align, beat) = (d.align && going, own.beat);
            let d = &mut self.decks[i];
            if align {
                d.push = 0.0;
            } else if d.bend != 0.0 {
                d.push = off;
            }
            let off = off - d.push;
            let off = off - off.round();
            d.tempo = tempo.clamp(0.25, 3.0);
            d.pull = 0.0;
            if align && off.abs() * beat > 0.004 {
                d.seek(d.at() + off * beat);
            } else if going && d.repeat.is_none() && off.abs() * beat > 0.004 {
                // A little faster or slower until it fits again: too little to
                // be heard as another tempo.
                d.pull = d.tempo * (off * 0.25).clamp(-0.02, 0.02);
            }
            if going {
                d.align = false;
            }
            d.apply(self.device);
        }
    }

    fn sides(&self) -> [f32; 2] {
        let cut = 1.0 + 18.0 * self.curve * self.curve;
        [-self.cross, self.cross].map(|x| {
            // 1 on its own side, 0 on the other.
            let near = (x + 1.0) * 0.5;
            let slow = (near * FRAC_PI_2).sin();
            let fast = (near * 2.0 * cut).min(1.0);
            slow + (fast - slow) * self.curve
        })
    }

    fn sample(&mut self) -> f32 {
        let mut sum = 0.0;
        for v in &mut self.samples {
            let Some(s) = &v.sound else { continue };
            let want = if v.going { 1.0 } else { 0.0 };
            v.gain += (want - v.gain) * (300.0 / self.device as f32);
            if !v.going && v.gain < 1e-3 {
                continue;
            }
            let (i, f) = (v.at as isize, v.at.fract() as f32);
            let c = s.num_channels();
            let mean = |i| (s.get(0, i) + s.get(c - 1, i)) * 0.5;
            sum += (mean(i) + (mean(i + 1) - mean(i)) * f) * v.gain;
            v.at += s.sample_rate as f64 / self.device;
            if v.at >= s.len() as f64 {
                v.at = 0.0;
                v.going &= v.again;
                if !v.going {
                    v.gain = 0.0;
                }
            }
        }
        sum * self.sample_volume
    }

    fn render<T: SizedSample + FromSample<f32>>(
        &mut self,
        out: &mut [T],
        channels: usize,
        delay: f64,
    ) {
        self.take_orders();
        self.follow();
        let slow = (90.0 / self.device) as f32;
        let sides = self.sides();
        let heard = [0, 1].map(|i| self.status.decks[i].clock.now() + delay);
        let first = [0, 1].map(|i| self.decks[i].at());
        let mut decks_peak = [0f32; DECKS];
        let mut peak = [0f32; 2];
        let mut limited = false;
        for frame in out.chunks_mut(channels) {
            let sample = self.sample();
            let (mut main, mut ear) = ([sample; 2], [0f32; 2]);
            for (i, d) in self.decks.iter_mut().enumerate() {
                let mut x = d.next(self.device, slow);
                for racks in &mut self.units {
                    x = racks[i].run(x);
                }
                let want = d.fader * d.fader * sides[i];
                d.now[1] += (want - d.now[1]) * slow;
                decks_peak[i] = decks_peak[i].max(x[0].abs()).max(x[1].abs());
                for c in 0..2 {
                    main[c] += x[c] * d.now[1];
                    if d.listen {
                        ear[c] += x[c];
                    }
                }
            }
            self.volume_now += (self.volume - self.volume_now) * slow;
            let main = main.map(|x| x * self.volume_now);
            let loud = main[0].abs().max(main[1].abs());
            peak = [peak[0].max(main[0].abs()), peak[1].max(main[1].abs())];
            // Down at once, up again within a fifth of a second.
            let most = if loud > 0.98 { 0.98 / loud } else { 1.0 };
            limited |= loud > 0.98;
            self.limit = (self.limit + (1.0 - self.limit) * (5.0 / self.device as f32)).min(most);
            let main = main.map(|x| x * self.limit);
            let ear = [0, 1].map(|c| {
                let x = ear[c] + (main[c] - ear[c]) * self.phones_mix;
                (x * self.phones_volume).clamp(-1.0, 1.0)
            });
            if let Some(p) = &mut self.record {
                if p.slots() >= 2 {
                    main.iter().for_each(|x| {
                        let _ = p.push(*x);
                    });
                }
            }
            if let Some(p) = &mut self.phones {
                if p.slots() >= 2 {
                    ear.iter().for_each(|x| {
                        let _ = p.push(*x);
                    });
                }
            }
            let main = if self.split {
                [(ear[0] + ear[1]) * 0.5, (main[0] + main[1]) * 0.5]
            } else {
                main
            };
            for (c, o) in frame.iter_mut().enumerate() {
                // A sound card with four outputs has the headphones on 3 and 4.
                *o = T::from_sample(match c {
                    2 | 3 => ear[c - 2],
                    _ => main[c.min(1)],
                });
            }
        }
        let secs = (out.len() / channels.max(1)) as f64 / self.device;
        for (i, d) in self.decks.iter_mut().enumerate() {
            if let Some(at) = &mut d.slip {
                *at += secs * (d.tempo + d.bend + d.pull);
            }
            let last = d.at();
            if d.spin.is_some() {
                (d.from, d.jumped) = (last, true);
            }
            let first = if std::mem::take(&mut d.jumped) || last < first[i] {
                d.from.min(last)
            } else {
                first[i]
            };
            let s = &self.status.decks[i];
            s.clock.set_clock(Clock {
                first,
                last,
                from: d.from.min(first),
                rate: (last - first) / secs.max(1e-6),
                heard: heard[i],
            });
            s.playing.store(d.running, Ordering::Relaxed);
            s.peak.store(decks_peak[i].to_bits(), Ordering::Relaxed);
            let pace = (d.tempo as f32).to_bits();
            s.tempo.store(pace, Ordering::Relaxed);
        }
        for (a, p) in self.status.peaks.iter().zip(peak) {
            a.store(p.to_bits(), Ordering::Relaxed);
        }
        self.status.limited.store(limited, Ordering::Relaxed);
    }
}

/// The desk, as the rest of the program holds it.
pub struct Desk {
    _stream: Option<cpal::Stream>,
    orders: Mutex<rtrb::Producer<Order>>,
    garbage: Mutex<rtrb::Consumer<Garbage>>,
    pub status: Arc<Status>,
    pub rate: u32,
    /// The device has outputs of its own for headphones.
    pub four: bool,
}

type Ends = (Mixer, rtrb::Producer<Order>, rtrb::Consumer<Garbage>);

fn mixer(rate: u32) -> Ends {
    let (orders, rx) = rtrb::RingBuffer::new(512);
    let (tx, garbage) = rtrb::RingBuffer::new(32);
    let m = Mixer::new(rate, rx, tx, Arc::new(Status::default()));
    (m, orders, garbage)
}

impl Desk {
    pub fn new(name: &str) -> Result<Self> {
        let _alone = super::devices::alone();
        let device = super::devices::output(name)?;
        let supported = device.default_output_config()?;
        let format = supported.sample_format();
        let config: cpal::StreamConfig = supported.into();
        let rate = config.sample_rate.0;
        let (m, orders, garbage) = mixer(rate);
        let status = m.status.clone();
        let stream = match format {
            cpal::SampleFormat::F32 => play::<f32>(&device, &config, m)?,
            cpal::SampleFormat::I16 => play::<i16>(&device, &config, m)?,
            cpal::SampleFormat::U16 => play::<u16>(&device, &config, m)?,
            cpal::SampleFormat::I32 => play::<i32>(&device, &config, m)?,
            other => return Err(anyhow!("unsupported output sample format {other:?}")),
        };
        stream.play()?;
        Ok(Self {
            _stream: Some(stream),
            orders: Mutex::new(orders),
            garbage: Mutex::new(garbage),
            status,
            rate,
            four: config.channels >= 4,
        })
    }

    /// One that keeps time but makes no sound, for tests and computers without
    /// a device.
    pub fn silent() -> Self {
        let rate = 48_000;
        let (mut m, orders, garbage) = mixer(rate);
        let status = m.status.clone();
        std::thread::spawn(move || {
            let from = Instant::now();
            let (mut done, mut block) = (0, [0f32; 960]);
            while !m.orders.is_abandoned() {
                while done < (from.elapsed().as_secs_f64() * rate as f64) as usize {
                    tiny::without(|| m.render(&mut block, 2, 0.0));
                    done += 480;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        });
        Self {
            _stream: None,
            orders: Mutex::new(orders),
            garbage: Mutex::new(garbage),
            status,
            rate,
            four: false,
        }
    }

    pub fn send(&self, order: Order) {
        // 512 orders fit; a screen sends far fewer each time it is drawn.
        let _ = self.orders.lock().unwrap().push(order);
    }

    pub fn tell(&self, deck: usize, what: Do) {
        self.send(Order::Deck(deck, what));
    }

    pub fn load(&self, deck: usize, track: SharedTrack, grid: Option<Grid>) {
        let w = Box::new(Wsola::new(track.original.sample_rate));
        self.tell(deck, Do::Load(track, w, grid));
    }

    /// Free what the audio thread has put aside. Call now and then.
    pub fn collect_garbage(&self) {
        let mut g = self.garbage.lock().unwrap();
        while g.pop().is_ok() {}
    }
}

/// Writes what comes down the returned pipe into a WAV file, until the desk
/// lets go of it. The length is written every second, so that a crash loses no
/// more than that.
pub fn tape(
    path: std::path::PathBuf,
    rate: u32,
) -> Result<(
    std::thread::JoinHandle<Result<std::path::PathBuf>>,
    rtrb::Producer<f32>,
)> {
    use std::io::{Seek, SeekFrom, Write};
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut f = std::fs::File::create_new(&path)?;
    let head = move |bytes: u32| {
        let mut h = Vec::with_capacity(44);
        h.extend(b"RIFF");
        h.extend((36 + bytes).to_le_bytes());
        h.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
        h.extend(rate.to_le_bytes());
        h.extend((rate * 4).to_le_bytes());
        h.extend(b"\x04\0\x10\0data");
        h.extend(bytes.to_le_bytes());
        h
    };
    f.write_all(&head(0))?;
    // Two seconds: a busy disk may keep it waiting.
    let (tx, mut rx) = rtrb::RingBuffer::<f32>::new(rate as usize * 4);
    let thread = std::thread::spawn(move || {
        let (mut bytes, mut told) = (0u32, 0u32);
        let mut out = Vec::new();
        loop {
            let over = rx.is_abandoned();
            out.clear();
            while let Ok(x) = rx.pop() {
                let x = (x.clamp(-1.0, 1.0) * 32767.0).round() as i16;
                out.extend(x.to_le_bytes());
            }
            // A WAV file ends at 4 GB: six hours.
            if bytes > u32::MAX - (1 << 24) {
                out.clear();
            }
            f.write_all(&out)?;
            bytes += out.len() as u32;
            if over || bytes - told > rate * 4 {
                told = bytes;
                f.seek(SeekFrom::Start(0))?;
                f.write_all(&head(bytes))?;
                f.seek(SeekFrom::End(0))?;
            }
            if over {
                f.sync_all()?;
                return Ok(path);
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    });
    Ok((thread, tx))
}

/// Plays what the desk sends to the headphones, on a device of their own.
pub struct Phones {
    _stream: cpal::Stream,
}

impl Phones {
    /// Returns the end to give the desk.
    /// shortcut: two devices never run at exactly one speed. When the gap gets
    /// too long or empty, a few hundredths of a second are left out or silent.
    pub fn new(name: &str, desk_rate: u32) -> Result<(Self, rtrb::Producer<f32>)> {
        let _alone = super::devices::alone();
        let device = super::devices::output(name)?;
        let supported = device.default_output_config()?;
        anyhow::ensure!(
            supported.sample_format() == cpal::SampleFormat::F32,
            "This device can't be used for the headphones."
        );
        let config: cpal::StreamConfig = supported.into();
        let channels = config.channels as usize;
        let step = desk_rate as f64 / config.sample_rate.0 as f64;
        let (tx, mut rx) = rtrb::RingBuffer::<f32>::new(desk_rate as usize);
        let (mut phase, mut a, mut b) = (0.0, [0f32; 2], [0f32; 2]);
        let mut ready = false;
        let few = desk_rate as usize / 25;
        let stream = device.build_output_stream(
            &config,
            move |data: &mut [f32], _| {
                let full = rx.slots();
                if full > few * 8 {
                    for _ in 0..(full - few * 2) / 2 * 2 {
                        let _ = rx.pop();
                    }
                }
                ready = if ready { full >= 2 } else { full >= few * 2 };
                for frame in data.chunks_mut(channels) {
                    if ready {
                        phase += step;
                        while phase >= 1.0 {
                            phase -= 1.0;
                            a = b;
                            b = match (rx.pop(), rx.pop()) {
                                (Ok(l), Ok(r)) => [l, r],
                                _ => [0.0; 2],
                            };
                        }
                    }
                    for (c, o) in frame.iter_mut().enumerate() {
                        let c = c.min(1);
                        *o = if ready {
                            a[c] + (b[c] - a[c]) * phase as f32
                        } else {
                            0.0
                        };
                    }
                }
            },
            |e| eprintln!("headphones: {e}"),
            None,
        )?;
        stream.play()?;
        Ok((Self { _stream: stream }, tx))
    }
}

fn play<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut m: Mixer,
) -> Result<cpal::Stream> {
    let channels = config.channels as usize;
    Ok(device.build_output_stream(
        config,
        move |data: &mut [T], info| {
            let t = info.timestamp();
            let delay = t.playback.duration_since(&t.callback);
            // Some drivers report nonsense; no real device takes a second.
            let delay = delay.map_or(0.0, |d| d.as_secs_f64().min(1.0));
            tiny::without(|| m.render(data, channels, delay))
        },
        |e| eprintln!("audio output error: {e}"),
        None,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::buffer::{Quiet, Track};

    const RATE: u32 = 48_000;

    /// A short click on every beat, `first` seconds in.
    fn clicks(grid: Grid) -> SharedTrack {
        let mut x = vec![0f32; RATE as usize * 60];
        let mut at = grid.first;
        while at < 59.0 {
            let i = (at * RATE as f64) as usize;
            (0..200).for_each(|k| x[i + k] = (k as f32 * 0.5).sin() * (1.0 - k as f32 / 200.0));
            at += grid.beat;
        }
        let sound = AudioBuffer::new(RATE, vec![x.clone(), x]);
        Arc::new(Track::new(sound, Quiet::Same))
    }

    fn tone(hz: f32) -> SharedTrack {
        let turn = std::f32::consts::TAU * hz / RATE as f32;
        let x: Vec<f32> = (0..RATE * 30)
            .map(|i| (i as f32 * turn).sin() * 0.5)
            .collect();
        Arc::new(Track::new(
            AudioBuffer::new(RATE, vec![x.clone(), x]),
            Quiet::Same,
        ))
    }

    struct Rig(
        Mixer,
        rtrb::Producer<Order>,
        #[allow(dead_code)] rtrb::Consumer<Garbage>,
    );

    impl Rig {
        fn new() -> Self {
            let (m, o, g) = mixer(RATE);
            Self(m, o, g)
        }
        fn tell(&mut self, deck: usize, what: Do) {
            assert!(self.1.push(Order::Deck(deck, what)).is_ok());
        }
        fn load(&mut self, deck: usize, t: SharedTrack, grid: Option<Grid>) {
            self.tell(deck, Do::Load(t, Box::new(Wsola::new(RATE)), grid));
        }
        fn hear(&mut self, secs: f64) -> Vec<f32> {
            let mut out = vec![0f32; (secs * RATE as f64) as usize * 2];
            out.chunks_mut(960).for_each(|b| self.0.render(b, 2, 0.0));
            out.iter().step_by(2).copied().collect()
        }
    }

    fn loudness(x: &[f32]) -> f32 {
        (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn sync_takes_tempo_and_beat_of_the_other_deck_and_stays_there() {
        let (a, b) = (
            Grid {
                first: 0.31,
                beat: 60.0 / 120.0,
            },
            Grid {
                first: 0.77,
                beat: 60.0 / 127.0,
            },
        );
        let mut r = Rig::new();
        r.load(0, clicks(a), Some(a));
        r.load(1, clicks(b), Some(b));
        r.tell(0, Do::Play);
        r.hear(1.13);
        r.tell(1, Do::Sync(true));
        r.tell(1, Do::Play);
        r.hear(30.0);
        let (x, y) = (r.0.decks[0].at(), r.0.decks[1].at());
        let (off, tempo) = against((b, y), (a, x, 1.0));
        assert!((off * a.beat).abs() < 0.015, "{off} beats apart");
        assert!((tempo - 120.0 / 127.0).abs() < 1e-6);
        // Half the tempo is the same beat.
        let slow = Grid {
            first: 0.0,
            beat: 1.0,
        };
        assert!((against((slow, 0.0), (a, a.first, 1.0)).1 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_push_by_hand_stays_under_sync() {
        let g = Grid {
            first: 0.0,
            beat: 0.5,
        };
        let mut r = Rig::new();
        (0..2).for_each(|i| r.load(i, clicks(g), Some(g)));
        r.tell(0, Do::Play);
        r.tell(1, Do::Sync(true));
        r.tell(1, Do::Play);
        r.hear(2.0);
        let off = |r: &Rig| {
            let [a, b] = [0, 1].map(|i| r.0.decks[i].at());
            against((g, b), (g, a, 1.0)).0 * g.beat
        };
        assert!(off(&r).abs() < 0.01);
        r.tell(1, Do::Bend(0.03));
        r.hear(1.0);
        r.tell(1, Do::Bend(0.0));
        let pushed = off(&r);
        assert!((pushed + 0.03).abs() < 0.012, "{pushed}");
        r.hear(10.0);
        assert!((off(&r) - pushed).abs() < 0.01, "{}", off(&r));
        // Sync again puts it back on the beat.
        r.tell(1, Do::Sync(true));
        r.hear(1.0);
        assert!(off(&r).abs() < 0.015, "{}", off(&r));
    }

    #[test]
    fn a_loop_repeats_and_a_roll_ends_where_the_song_would_be() {
        let mut r = Rig::new();
        r.load(0, tone(440.0), None);
        r.tell(0, Do::Play);
        r.hear(2.0);
        r.tell(0, Do::Loop(Some((1.0, 2.0))));
        r.hear(5.3);
        let at = r.0.decks[0].at();
        assert!((1.0..2.05).contains(&at), "{at}");
        assert!((at - 1.3).abs() < 0.05, "in time after five rounds: {at}");
        r.tell(0, Do::Loop(None));
        r.tell(0, Do::Roll(Some(0.25)));
        r.hear(1.0);
        assert!(r.0.decks[0].at() < at + 0.3);
        r.tell(0, Do::Roll(None));
        r.hear(0.02);
        assert!((r.0.decks[0].at() - at - 1.02).abs() < 0.06);
    }

    #[test]
    fn quick_jumps_add_up() {
        let mut r = Rig::new();
        r.load(0, tone(440.0), None);
        r.tell(0, Do::Seek(1.0));
        r.tell(0, Do::Play);
        // Three at once, as from a knob turned fast: none is lost.
        for _ in 0..3 {
            r.tell(0, Do::Jump(0.5));
        }
        r.hear(0.1);
        let at = r.0.decks[0].at();
        assert!((at - 2.6).abs() < 0.05, "{at}");
        r.tell(0, Do::Jump(-60.0));
        r.hear(0.1);
        let at = r.0.decks[0].at();
        assert!((0.0..0.15).contains(&at), "not before the start: {at}");
    }

    #[test]
    fn backwards_braking_and_slip() {
        let mut r = Rig::new();
        r.load(0, tone(440.0), None);
        r.tell(0, Do::Seek(5.0));
        r.tell(0, Do::Play);
        r.hear(1.0);
        r.tell(0, Do::Leave);
        r.tell(0, Do::Reverse(true));
        let x = r.hear(0.5);
        let at = r.0.decks[0].at();
        assert!((at - 5.5).abs() < 0.03, "{at}");
        assert!(loudness(&x[4800..]) > 0.2, "it is heard");
        // No click where it turns: a sine of this pitch moves little in a step.
        let jump = x.windows(2).fold(0f32, |m, w| m.max((w[1] - w[0]).abs()));
        assert!(jump < 0.05, "{jump}");
        r.tell(0, Do::Reverse(false));
        r.tell(0, Do::Back);
        r.hear(0.1);
        let at = r.0.decks[0].at();
        assert!(
            (at - 6.6).abs() < 0.05,
            "slip goes on where it would be: {at}"
        );
        r.tell(0, Do::Brake(0.5));
        r.hear(0.6);
        let d = &r.0.decks[0];
        assert!(!d.running && d.spin.is_none());
        assert!((d.at() - 6.85).abs() < 0.06, "{}", d.at());
        assert_eq!(loudness(&r.hear(0.1)), 0.0);
        r.tell(0, Do::Play);
        assert!(loudness(&r.hear(0.3)) > 0.2, "and starts again");
    }

    #[test]
    fn split_puts_the_headphones_left_and_the_room_right() {
        let mut r = Rig::new();
        r.load(0, tone(440.0), None);
        r.tell(0, Do::Fader(0.0));
        r.tell(0, Do::Listen(true));
        r.tell(0, Do::Play);
        r.1.push(Order::Split(true)).ok();
        r.hear(0.3);
        let mut out = vec![0f32; 9600];
        r.0.render(&mut out, 2, 0.0);
        let side = |c: usize| loudness(&out.iter().skip(c).step_by(2).copied().collect::<Vec<_>>());
        assert!(side(0) > 0.1 && side(1) < 1e-3, "{} {}", side(0), side(1));
    }

    #[test]
    fn faders_bands_and_the_limiter_do_what_they_say() {
        let mut r = Rig::new();
        r.load(0, tone(80.0), None);
        r.load(1, tone(6000.0), None);
        r.tell(0, Do::Play);
        r.hear(0.5);
        let middle = loudness(&r.hear(0.5));
        r.1.push(Order::Cross(-1.0)).ok();
        r.hear(0.3);
        let alone = loudness(&r.hear(0.5));
        assert!(
            (alone - 0.5 * FRAC_PI_2.sin() * 0.707).abs() < 0.02,
            "{alone}"
        );
        assert!((middle / alone - 0.707).abs() < 0.03);
        r.tell(0, Do::Bands([0.0, 1.0, 1.0]));
        r.hear(0.3);
        assert!(loudness(&r.hear(0.3)) < 0.02, "no bass");
        r.tell(0, Do::Bands([4.0, 1.0, 1.0]));
        r.tell(0, Do::Gain(4.0));
        r.hear(0.3);
        let most = r.hear(0.5).iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!((0.9..=0.985).contains(&most), "{most}");
        r.1.push(Order::Cross(1.0)).ok();
        r.hear(0.3);
        assert!(loudness(&r.hear(0.3)) < 0.001);
        r.tell(1, Do::Play);
        r.hear(0.3);
        assert!(
            (loudness(&r.hear(0.3)) - 0.354).abs() < 0.03,
            "the high band"
        );
    }

    #[test]
    fn faster_with_and_without_the_key() {
        let hz = |x: &[f32]| {
            let up = x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
            up as f32 / (x.len() as f32 / RATE as f32)
        };
        let mut r = Rig::new();
        r.load(0, tone(500.0), None);
        r.tell(0, Do::Tempo(1.2));
        r.tell(0, Do::Play);
        r.hear(0.5);
        assert!((hz(&r.hear(2.0)) - 500.0).abs() < 6.0);
        r.tell(0, Do::KeyLock(false));
        r.hear(0.5);
        assert!((hz(&r.hear(2.0)) - 600.0).abs() < 4.0);
        assert!((r.0.decks[0].at() - 5.0 * 1.2).abs() < 0.05);
    }

    #[test]
    fn a_mix_is_written_as_it_sounds() {
        let path = std::env::temp_dir().join(format!("corvio-mix-{}.wav", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let (thread, mut tx) = tape(path.clone(), 48_000).unwrap();
        for k in 0..9600 {
            tx.push(if k % 2 == 0 { 0.5 } else { -0.25 }).unwrap();
        }
        drop(tx);
        thread.join().unwrap().unwrap();
        let (buf, _) = crate::audio::decode::decode_file(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!((buf.len(), buf.num_channels()), (4800, 2));
        assert!((buf.channels[0][100] - 0.5).abs() < 1e-3);
        assert!((buf.channels[1][4000] + 0.25).abs() < 1e-3);
    }
}
