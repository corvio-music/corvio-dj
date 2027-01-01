//! What a DJ's hands use: the keys of a laptop and controllers (MIDI). Both
//! end in the same [`Act`], so whatever one can do, the other can.
//!
//! The page Controller shows a drawn one. It sends the bytes a real one would,
//! through everything that reads them, so all of it can be tried without one.

use super::dj::{colour, Pads};
use super::*;
use crate::hud;
use crate::theme::shade;
use corvio_core::audio::desk::{Do, Order, DECKS};
use egui::{pos2, vec2, Align2, FontId, Key as K, Rect, Sense, Stroke};
use std::collections::HashMap;
use std::sync::mpsc::{RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Act {
    // Keys: down and up.
    Play,
    Cue,
    Sync,
    Slower,
    Faster,
    Loop,
    Half,
    Double,
    In,
    Out,
    Reverse,
    Brake,
    Slip,
    Vocals,
    Listen,
    Load,
    JumpBack,
    JumpOn,
    /// The hand on the platter.
    Touch,
    Pad(Pads, u8),
    Clear(u8),
    Effect(u8),
    /// The crossfader on one side, or in the middle: -1, 0, 1.
    Cut(i8),
    // Turned step by step.
    Turn,
    Browse,
    Jump,
    JumpSize,
    // From 0 to 1.
    Tempo,
    Level,
    Gain,
    High,
    Mid,
    Low,
    Filter,
    Cross,
    Volume,
    PhonesMix,
    PhonesVolume,
}

use self::Act::*;

impl Act {
    fn slides(self) -> bool {
        matches!(
            self,
            Tempo
                | Level
                | Gain
                | High
                | Mid
                | Low
                | Filter
                | Cross
                | Volume
                | PhonesMix
                | PhonesVolume
        )
    }

    fn turns(self) -> bool {
        matches!(self, Turn | Browse | Jump | JumpSize)
    }

    /// As it is called in a kept map.
    fn text(self) -> String {
        format!("{self:?}")
    }

    fn parse(s: &str) -> Option<Self> {
        let plain = PIONEER.iter().map(|m| m.act).chain([Reverse, Brake, Slip]);
        let more = [Vocals, Slower, Faster, Effect(0), Effect(1)];
        let more = more.into_iter().chain(JUMPS.map(|j| j.1));
        plain.chain(more).find(|a| a.text() == s)
    }
}

/// The keys of one deck, in the same shape for both hands, and their names.
const DECK_KEYS: [([K; DECKS], Act, &str); 16] = [
    ([K::Num1, K::Num7], Pad(Pads::Here, 0), "Pad 1"),
    ([K::Num2, K::Num8], Pad(Pads::Here, 1), "Pad 2"),
    ([K::Num3, K::Num9], Pad(Pads::Here, 2), "Pad 3"),
    ([K::Num4, K::Num0], Pad(Pads::Here, 3), "Pad 4"),
    ([K::Q, K::I], Cue, "Cue"),
    ([K::W, K::O], Sync, "Sync"),
    ([K::E, K::P], Slower, "Slower"),
    ([K::R, K::OpenBracket], Faster, "Faster"),
    ([K::A, K::K], Play, "Play"),
    ([K::S, K::L], Loop, "Loop"),
    ([K::D, K::Semicolon], Half, "Half"),
    ([K::F, K::Quote], Double, "Double"),
    ([K::Z, K::M], Vocals, "Vocals"),
    ([K::X, K::Comma], Listen, "Listen"),
    ([K::C, K::Period], Reverse, "Reverse"),
    ([K::V, K::Slash], Brake, "Brake"),
];

/// Those of the whole desk. The deck does not matter.
const DESK_KEYS: [(K, Act, &str); 5] = [
    (K::Num5, Effect(0), "Effect 1"),
    (K::Num6, Effect(1), "Effect 2"),
    (K::T, Cut(-1), "A"),
    (K::Y, Cut(0), "Middle"),
    (K::U, Cut(1), "B"),
];

/// Jumps have keys of their own on few controllers. The drawn one has them, to
/// try them and to teach them to another: the kind of message for each.
const JUMPS: [(u8, Act); 4] = [
    (0x90, JumpBack),
    (0x90, JumpOn),
    (0xB0, Jump),
    (0xB0, JumpSize),
];

fn jumps() -> impl Iterator<Item = Entry> {
    let deck = |i: usize| {
        let all = JUMPS.into_iter().enumerate();
        all.map(move |(k, (kind, act))| e(kind + i as u8, 0x70 + k as u8, i, act))
    };
    (0..DECKS).flat_map(deck)
}

/// How a control says where it is.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// Pressed or not, or 0 to 127.
    Plain,
    /// Steps around 64.
    Middle,
    /// Steps: 1 is one on, 127 one back.
    Wrap,
}

/// One control: the two bytes that name it.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Entry {
    kind: u8,
    number: u8,
    deck: usize,
    act: Act,
    way: Way,
}

const fn e(kind: u8, number: u8, deck: usize, act: Act) -> Entry {
    let way = match act {
        Turn => Way::Middle,
        Browse | Jump | JumpSize => Way::Wrap,
        _ => Way::Plain,
    };
    Entry {
        kind,
        number,
        deck,
        act,
        way,
    }
}

/// The DDJ-200, DDJ-400 and DDJ-FLX4, from the maker's own lists ("List of
/// MIDI messages"). The two decks differ in the channel only; see [`pioneer`].
const PIONEER: &[Entry] = &[
    e(0x90, 0x0B, 0, Play),
    e(0x90, 0x0C, 0, Cue),
    e(0x90, 0x58, 0, Sync),
    e(0x90, 0x36, 0, Touch),
    e(0xB0, 0x22, 0, Turn),
    e(0xB0, 0x23, 0, Turn),
    e(0xB0, 0x21, 0, Turn),
    e(0xB0, 0x00, 0, Tempo),
    e(0x90, 0x10, 0, In),
    e(0x90, 0x11, 0, Out),
    e(0x90, 0x4D, 0, Loop),
    e(0x90, 0x51, 0, Half),
    e(0x90, 0x53, 0, Double),
    e(0x90, 0x54, 0, Listen),
    e(0xB0, 0x04, 0, Gain),
    e(0xB0, 0x07, 0, High),
    e(0xB0, 0x0B, 0, Mid),
    e(0xB0, 0x0F, 0, Low),
    e(0xB0, 0x13, 0, Level),
    e(0x96, 0x46, 0, Load),
    e(0x96, 0x47, 1, Load),
    e(0xB6, 0x17, 0, Filter),
    e(0xB6, 0x18, 1, Filter),
    e(0xB6, 0x1F, 0, Cross),
    e(0xB6, 0x08, 0, Volume),
    e(0xB6, 0x0C, 0, PhonesMix),
    e(0xB6, 0x0D, 0, PhonesVolume),
    e(0xB6, 0x40, 0, Browse),
];

fn pioneer() -> Vec<Entry> {
    let mut all = PIONEER.to_vec();
    let one = |m: &Entry| m.kind & 0x0F == 0;
    all.extend(PIONEER.iter().filter(|m| one(m)).map(|m| Entry {
        kind: m.kind + 1,
        deck: 1,
        ..*m
    }));
    for deck in 0..DECKS {
        let kind = 0x97 + 2 * deck as u8;
        for k in 0..8 {
            for (from, mode) in [
                (0x00, Pads::Cues),
                (0x60, Pads::Rolls),
                (0x20, Pads::Jumps),
                (0x30, Pads::Samples),
            ] {
                all.push(e(kind, from + k, deck, Pad(mode, k)));
            }
            // With Shift.
            all.push(e(kind + 1, k, deck, Clear(k)));
        }
    }
    all
}

fn keep(map: &[Entry]) -> String {
    let line = |m: &Entry| {
        let (a, w) = (m.act.text(), m.way as u8);
        format!("{} {} {} {w} {a}", m.kind, m.number, m.deck)
    };
    map.iter().map(line).collect::<Vec<_>>().join("\n")
}

fn read_map(text: &str) -> Vec<Entry> {
    let line = |l: &str| {
        let mut p = l.splitn(5, ' ');
        let mut n = || p.next()?.parse::<u8>().ok();
        let (kind, number, deck, way) = (n()?, n()?, n()? as usize, n()?);
        let act = p.next()?;
        let pads = pioneer().into_iter().map(|m| m.act);
        let act = Act::parse(act).or_else(|| pads.into_iter().find(|a| a.text() == act))?;
        let way = [Way::Plain, Way::Middle, Way::Wrap][(way as usize).min(2)];
        (deck < DECKS).then_some(Entry {
            kind,
            number,
            deck,
            act,
            way,
        })
    };
    text.lines().filter_map(line).collect()
}

/// A message, where it came from and when.
type Heard = (String, [u8; 3], Instant);

/// The controllers, on a thread of their own: finding one can take a moment.
/// It ends when this is dropped.
struct Ports {
    heard: Receiver<Heard>,
    send: Sender<[u8; 3]>,
    names: Arc<std::sync::Mutex<Vec<String>>>,
}

impl Ports {
    fn open(ctx: egui::Context) -> Self {
        let (tx, heard) = channel::<Heard>();
        let (send, lamps) = channel();
        let names = Arc::new(std::sync::Mutex::new(Vec::new()));
        let shown = names.clone();
        std::thread::spawn(move || listen(tx, lamps, &shown, ctx));
        Self { heard, send, names }
    }
}

fn listen(
    tx: Sender<Heard>,
    lamps: Receiver<[u8; 3]>,
    names: &std::sync::Mutex<Vec<String>>,
    ctx: egui::Context,
) {
    let mut ins: Vec<(String, midir::MidiInputConnection<()>)> = Vec::new();
    let mut outs = Vec::new();
    let mut look = Instant::now();
    loop {
        if Instant::now() >= look {
            look = Instant::now() + Duration::from_secs(2);
            let mut now = Vec::new();
            if let Ok(m) = midir::MidiInput::new("Corvio") {
                now = m
                    .ports()
                    .iter()
                    .filter_map(|p| m.port_name(p).ok())
                    .collect();
            }
            let same = now.len() == ins.len() && ins.iter().all(|i| now.contains(&i.0));
            if !same {
                ins.clear();
                outs.clear();
                for name in &now {
                    ins.extend(plug(name, &tx, &ctx).map(|c| (name.clone(), c)));
                }
                if let Ok(m) = midir::MidiOutput::new("Corvio") {
                    for p in m.ports() {
                        // Windows' own synth is no controller: it would play.
                        let name = m.port_name(&p).unwrap_or_default();
                        if name.contains("GS Wavetable") {
                            continue;
                        }
                        let own = midir::MidiOutput::new("Corvio").ok();
                        outs.extend(own.and_then(|o| o.connect(&p, "lamps").ok()));
                    }
                }
                // One that another program holds is not listed, and tried
                // again.
                *names.lock().unwrap() = ins.iter().map(|i| i.0.clone()).collect();
                ctx.request_repaint();
            }
        }
        match lamps.recv_timeout(Duration::from_millis(500)) {
            Ok(m) => outs.iter_mut().for_each(|o| {
                let _ = o.send(&m);
            }),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn plug(
    name: &str,
    tx: &Sender<Heard>,
    ctx: &egui::Context,
) -> Option<midir::MidiInputConnection<()>> {
    let m = midir::MidiInput::new("Corvio").ok()?;
    let ports = m.ports();
    let port = ports
        .iter()
        .find(|p| m.port_name(p).is_ok_and(|n| n == name))?;
    let (tx, ctx, own) = (tx.clone(), ctx.clone(), name.to_string());
    let hear = move |_: u64, m: &[u8], _: &mut ()| {
        // Clock and the like are shorter or longer.
        if let [a, b, c] = *m {
            let _ = tx.send((own.clone(), [a, b, c], Instant::now()));
            // shortcut: the screen's thread does what was asked, so within one
            // picture (up to 17 ms). Faster: orders straight from here.
            ctx.request_repaint();
        }
    };
    m.connect(port, "keys", hear, ()).ok()
}

/// Who holds a key down.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    Key(K),
    Control,
}

#[derive(Default)]
pub(super) struct Hands {
    ports: Option<Ports>,
    /// Maps by the name of the controller.
    maps: HashMap<String, Vec<Entry>>,
    down: Vec<(Held, usize, Act)>,
    /// Upper halves of positions sent in two parts.
    upper: HashMap<(u8, u8), u8>,
    /// Those that send the lower half too: it is waited for.
    fine: HashMap<(u8, u8), ()>,
    /// Where a slider of the controller was last, and what it set.
    last: HashMap<(usize, Act), (f64, f64)>,
    /// What moved, for the drawn controller.
    lit: HashMap<(usize, Act), (Instant, f64)>,
    /// A wheel at its edge bends the tempo until this long after it moved.
    bent: [Option<Instant>; DECKS],
    lamps: HashMap<(u8, u8), bool>,
    /// Teaching: on, and which control comes next.
    learn: bool,
    next: Option<(usize, Act)>,
    /// How long the last message waited.
    waited: f64,
    pub show_keys: bool,
    #[cfg(test)]
    pub test: Vec<String>,
}

/// The name under which the drawn controller sends.
const DRAWN: &str = "Drawn controller";
/// shortcut: seconds of the song for one step of the platter, taken from 720
/// steps a turn at 33 a minute; not checked with a real one.
const STEP: f64 = 1.8 / 720.0;

impl Hands {
    /// Nothing is held by a key or a control.
    pub fn free(&self) -> bool {
        self.down.is_empty()
    }

    /// The controllers that are connected.
    pub fn names(&self) -> Vec<String> {
        #[cfg(test)]
        return self.test.clone();
        #[cfg(not(test))]
        match &self.ports {
            Some(p) => p.names.lock().unwrap().clone(),
            None => Vec::new(),
        }
    }
}

impl App {
    fn hands(&mut self) -> &mut Hands {
        &mut self.dj.hands
    }

    pub(super) fn hands_open(&mut self) {
        if self.dj.hands.ports.is_none() && std::env::var_os("CORVIO_TEST_MIC").is_none() {
            // Tests must not listen to what is plugged in.
            if !cfg!(test) {
                self.dj.hands.ports = Some(Ports::open(self.ctx.clone()));
            }
        }
    }

    /// What was pressed on the keyboard.
    pub(super) fn dj_press(&mut self, ctx: &egui::Context) {
        let events = ctx.input(|i| i.events.clone());
        for e in events {
            let egui::Event::Key {
                key,
                pressed: true,
                repeat,
                modifiers: m,
                ..
            } = e
            else {
                continue;
            };
            if m.ctrl || m.alt || m.command {
                continue;
            }
            match key {
                K::ArrowUp => self.dj_pick(-1),
                K::ArrowDown => self.dj_pick(1),
                K::ArrowLeft | K::ArrowRight => {
                    let by = if key == K::ArrowLeft { -1.0 } else { 1.0 };
                    if m.shift && !repeat {
                        self.dj_act((by > 0.0) as usize, Load, 1.0);
                    } else if !m.shift {
                        self.dj.cross = (self.dj.cross + by * 0.1).clamp(-1.0, 1.0);
                        self.send_cross();
                    }
                }
                _ if repeat || self.layout_key(key) => {}
                _ => {
                    let deck = |(ks, a, _): &([K; DECKS], Act, &str)| {
                        Some((ks.iter().position(|k| *k == key)?, *a))
                    };
                    let desk = |(k, a, _): &(K, Act, &str)| (*k == key).then_some((0, *a));
                    let found = DECK_KEYS.iter().find_map(deck);
                    let Some((i, act)) = found.or_else(|| DESK_KEYS.iter().find_map(desk)) else {
                        continue;
                    };
                    let act = match act {
                        Pad(_, k) if m.shift => Clear(k),
                        a => a,
                    };
                    self.hands().down.push((Held::Key(key), i, act));
                    self.dj_act(i, act, 1.0);
                }
            }
        }
    }

    /// Keys that are up again, messages of controllers, their lamps.
    pub(super) fn tick_hands(&mut self) {
        let down = self.ctx.input(|i| i.keys_down.clone());
        let up = |h: &(Held, usize, Act)| matches!(h.0, Held::Key(k) if !down.contains(&k));
        while let Some(k) = self.dj.hands.down.iter().position(up) {
            let (_, i, act) = self.dj.hands.down.remove(k);
            self.dj_act(i, act, 0.0);
        }
        let mut heard = Vec::new();
        if let Some(p) = &self.dj.hands.ports {
            heard.extend(p.heard.try_iter());
        }
        for (name, m, when) in heard {
            self.dj.hands.waited = when.elapsed().as_secs_f64();
            self.midi(&name, m);
        }
        for i in 0..DECKS {
            let over = |t: &mut Instant| t.elapsed() > Duration::from_millis(80);
            if self.dj.hands.bent[i].take_if(over).is_some() {
                self.deck_do(i, Do::Bend(0.0));
            }
        }
        if self.dj.hands.bent.iter().any(Option::is_some) {
            self.ctx.request_repaint();
        }
        self.light_lamps();
    }

    fn map_of(&mut self, name: &str) -> &Vec<Entry> {
        let st = &self.store;
        self.dj.hands.maps.entry(name.into()).or_insert_with(|| {
            let kept = st
                .as_ref()
                .and_then(|s| s.setting(&format!("midi {name}")).ok()?);
            match kept {
                Some(t) => read_map(&t),
                None if name == DRAWN => pioneer().into_iter().chain(jumps()).collect(),
                None if name.contains("DDJ") => pioneer(),
                None => Vec::new(),
            }
        })
    }

    fn midi(&mut self, name: &str, [kind, number, value]: [u8; 3]) {
        // Some send "off" as a message of its own.
        let (kind, value) = match kind & 0xF0 {
            0x80 => (kind + 0x10, 0),
            0x90 | 0xB0 => (kind, value),
            _ => return,
        };
        let learns = self.dj.hands.learn && name != DRAWN;
        if let (true, Some((deck, act))) = (learns, self.dj.hands.next) {
            // A key says that it is down before it says that it is up.
            if value == 0 && !act.slides() {
                return;
            }
            let way = match value {
                _ if !act.turns() => Way::Plain,
                48..=80 => Way::Middle,
                _ => Way::Wrap,
            };
            self.map_of(name);
            let map = self.dj.hands.maps.get_mut(name).unwrap();
            map.retain(|m| (m.kind, m.number) != (kind, number) && (m.deck, m.act) != (deck, act));
            map.push(Entry {
                kind,
                number,
                deck,
                act,
                way,
            });
            let text = keep(map);
            if let Some(st) = &self.store {
                let _ = st.set_setting(&format!("midi {name}"), &text);
            }
            self.status = format!("{} is kept", label(deck, act));
            self.hands().next = None;
            return;
        }
        let find = |map: &Vec<Entry>, n: u8| {
            let one = map.iter().find(|m| (m.kind, m.number) == (kind, n));
            one.copied()
        };
        if let Some(m) = find(self.map_of(name), number) {
            let v = match m.way {
                Way::Middle => value as f64 - 64.0,
                Way::Wrap if value > 63 => value as f64 - 128.0,
                Way::Wrap => value as f64,
                Way::Plain if m.act.slides() => {
                    let h = self.hands();
                    h.upper.insert((kind, number), value);
                    if h.fine.contains_key(&(kind, number)) {
                        return;
                    }
                    value as f64 / 127.0
                }
                Way::Plain => (value > 0) as u8 as f64,
            };
            return self.control(m.deck, m.act, v);
        }
        // The lower half of a position has a number 32 higher.
        if kind & 0xF0 == 0xB0 && (32..64).contains(&number) {
            let first = number - 32;
            let slides = |m: &Entry| m.act.slides() && m.way == Way::Plain;
            if let Some(m) = find(self.map_of(name), first).filter(slides) {
                let h = self.hands();
                h.fine.insert((kind, first), ());
                let Some(up) = h.upper.get(&(kind, first)) else {
                    return;
                };
                let v = ((*up as u16) << 7 | value as u16) as f64 / 16383.0;
                self.control(m.deck, m.act, v);
            }
        }
    }

    fn control(&mut self, i: usize, act: Act, v: f64) {
        let h = self.hands();
        h.lit.insert((i, act), (Instant::now(), v));
        if act.slides() {
            return self.slide(i, act, v);
        }
        if !act.turns() {
            h.down.retain(|d| *d != (Held::Control, i, act));
            if v > 0.0 {
                h.down.push((Held::Control, i, act));
            }
        }
        self.dj_act(i, act, v);
    }

    /// Where a slider is on the screen, 0 to 1.
    fn slid(&self, i: usize, act: Act) -> f64 {
        let s = &self.dj.decks[i];
        match act {
            Tempo => (s.tempo / s.range + 1.0) / 2.0,
            Level => s.fader / 100.0,
            Gain => (s.gain + 12.0) / 24.0,
            High => s.bands[2] / 200.0,
            Mid => s.bands[1] / 200.0,
            Low => s.bands[0] / 200.0,
            Filter => (s.filter / 100.0 + 1.0) / 2.0,
            Cross => (self.dj.cross + 1.0) / 2.0,
            Volume => self.dj.volume / 150.0,
            PhonesMix => self.dj.phones_mix,
            _ => self.dj.phones_volume,
        }
    }

    /// A slider was moved. If the screen has another value, for example that of
    /// a song loaded since, nothing jumps: it is taken along once it passes.
    fn slide(&mut self, i: usize, act: Act, v: f64) {
        let now = self.slid(i, act);
        let last = self.dj.hands.last.get(&(i, act)).copied();
        let mine = last.is_some_and(|(_, set)| (set - now).abs() < 1e-6);
        let passed = last.is_some_and(|(was, _)| (was - now) * (v - now) <= 0.0);
        let near = (v - now).abs() < 0.05;
        if !(mine || passed || near) {
            self.hands().last.insert((i, act), (v, f64::NAN));
            let way = if v < now { "up" } else { "down" };
            self.status = format!("{}: move it {way} to where the screen is", label(i, act));
            return;
        }
        // The middle is easy to miss by hand.
        let held = match act {
            Tempo | Filter | Cross | High | Mid | Low | Gain if (v - 0.5).abs() < 0.008 => 0.5,
            _ => v,
        };
        let s = &mut self.dj.decks[i];
        match act {
            Tempo => s.tempo = (held * 2.0 - 1.0) * s.range,
            Level => s.fader = held * 100.0,
            Gain => s.gain = held * 24.0 - 12.0,
            High => s.bands[2] = held * 200.0,
            Mid => s.bands[1] = held * 200.0,
            Low => s.bands[0] = held * 200.0,
            Filter => s.filter = (held * 2.0 - 1.0) * 100.0,
            Cross => self.dj.cross = held * 2.0 - 1.0,
            Volume => self.dj.volume = held * 150.0,
            PhonesMix => self.dj.phones_mix = held,
            _ => self.dj.phones_volume = held,
        }
        let set = self.slid(i, act);
        self.hands().last.insert((i, act), (v, set));
        match act {
            Cross => self.send_cross(),
            Volume => self.tell_desk(Order::Volume((held * 1.5) as f32)),
            PhonesMix => self.tell_desk(Order::PhonesMix(held as f32)),
            PhonesVolume => self.tell_desk(Order::PhonesVolume(held as f32 * 1.5)),
            Tempo if self.dj.decks[i].sync => {
                // By hand from here on.
                let own = self.dj.decks[i].tempo;
                self.dj_sync(i, false);
                self.dj.decks[i].tempo = own;
                self.send_deck(i);
            }
            _ => self.send_deck(i),
        }
    }

    fn tell_desk(&self, order: Order) {
        if let Some(d) = self.desk() {
            d.send(order);
        }
    }

    /// Everything that is pressed or turned. `v`: 1 down, 0 up; or steps.
    pub(super) fn dj_act(&mut self, i: usize, act: Act, v: f64) {
        let on = v > 0.0;
        match act {
            Play if on => self.dj_play(i),
            Cue if on => self.dj_cue(i),
            Cue => self.let_go_keys(i),
            Sync if on => self.dj_sync(i, !self.dj.decks[i].sync),
            Slower | Faster => {
                let by = if act == Slower { -0.03 } else { 0.03 };
                self.deck_do(i, Do::Bend(if on { by } else { 0.0 }));
            }
            Loop if on => self.dj_loop_key(i),
            Half | Double if on => {
                let by = if act == Half { 0.5 } else { 2.0 };
                self.loop_beats(i, self.dj.decks[i].beats * by);
            }
            In if on => self.dj_loop_in(i),
            Out if on => self.dj_loop_out(i),
            Reverse => self.dj_reverse(i, on),
            Brake if on => self.dj_brake(i),
            Slip if on => self.dj.decks[i].slip ^= true,
            Vocals | Listen if on => {
                let s = &mut self.dj.decks[i];
                if act == Vocals {
                    s.vocals ^= true;
                } else {
                    s.listen ^= true;
                }
                self.send_deck(i);
            }
            Load if on => self.dj_load_picked(i),
            Touch if on => self.dj_scrub(i, 0.0),
            Touch => self.let_go_hand(i),
            Turn => {
                if self.dj.decks[i].hand.is_some() {
                    self.dj_scrub(i, v * STEP);
                } else {
                    self.hands().bent[i] = Some(Instant::now());
                    self.deck_do(i, Do::Bend((v * 0.004).clamp(-0.1, 0.1)));
                }
            }
            Browse => self.dj_pick(v as i32),
            JumpBack if on => self.dj_jump(i, -1.0),
            JumpOn if on => self.dj_jump(i, 1.0),
            Jump => self.dj_jump(i, v),
            JumpSize => {
                let s = &mut self.dj.decks[i];
                s.hop = (s.hop * 2f64.powf(v)).clamp(0.5, 64.0);
            }
            Pad(mode, k) if on => {
                if mode != Pads::Here {
                    self.dj.decks[i].pads = mode;
                }
                self.dj_pad(i, k as usize);
            }
            Pad(..) => self.let_go_keys(i),
            Clear(k) if on => self.keep_cue(i, k as usize, None),
            Effect(k) if on => {
                self.dj.units[k as usize].set.on ^= true;
                self.send_unit(k as usize);
            }
            Cut(to) if on => {
                self.dj.cross = to as f64;
                self.send_cross();
            }
            _ => {}
        }
    }

    /// The lamps of the controllers follow the screen.
    fn light_lamps(&mut self) {
        let h = &self.dj.hands;
        let Some(p) = &h.ports else { return };
        let mut new = Vec::new();
        for name in p.names.lock().unwrap().iter() {
            for m in h.maps.get(name).into_iter().flatten() {
                if m.kind & 0xF0 != 0x90 {
                    continue;
                }
                let s = &self.dj.decks[m.deck];
                let on = match m.act {
                    Play => self.deck_plays(m.deck),
                    Cue => s.disc.is_some() && !self.deck_plays(m.deck),
                    Sync => s.sync,
                    Listen => s.listen,
                    Loop => s.around.is_some(),
                    Pad(Pads::Cues, k) => {
                        let d = s.disc.as_ref();
                        d.is_some_and(|d| d.cues[k as usize].is_some())
                    }
                    _ => continue,
                };
                if h.lamps.get(&(m.kind, m.number)) != Some(&on) {
                    new.push((m.kind, m.number, on));
                }
            }
        }
        for (kind, number, on) in new {
            let h = &mut self.dj.hands;
            h.lamps.insert((kind, number), on);
            if let Some(p) = &h.ports {
                let _ = p.send.send([kind, number, if on { 0x7F } else { 0 }]);
            }
        }
    }

    // ---- the screen --------------------------------------------------------------

    /// Which key does what, as they lie on the keyboard.
    pub(super) fn keys_board(&mut self, ui: &mut egui::Ui, all: Rect) {
        const ROWS: [(&str, f32); 4] = [
            ("1234567890", 0.0),
            ("QWERTYUIOP[", 0.5),
            ("ASDFGHJKL;'", 0.75),
            ("ZXCVBNM,./", 1.25),
        ];
        let t = th();
        let p = ui.painter().with_clip_rect(all);
        p.rect_filled(all, t.corner.min(6), t.over(t.panel));
        let r = all.shrink2(vec2(12.0, 8.0));
        let one = (r.width() / 11.8).min(96.0);
        let tall = ((r.height() - 26.0) / 4.0).clamp(26.0, 46.0);
        let left = r.center().x - one * 5.9;
        for (y, (keys, from)) in ROWS.into_iter().enumerate() {
            for (x, c) in keys.chars().enumerate() {
                let at = pos2(
                    left + (from + x as f32) * one,
                    r.top() + y as f32 * (tall + 3.0),
                );
                let k = Rect::from_min_size(at, vec2(one - 4.0, tall));
                let is = |key: &K| match c {
                    '\'' => *key == K::Quote,
                    c => key.symbol_or_name() == c.to_string(),
                };
                let deck = DECK_KEYS
                    .iter()
                    .find_map(|(ks, _, n)| Some((*n, colour(ks.iter().position(is)?))));
                let desk = DESK_KEYS.iter().find(|d| is(&d.0)).map(|d| (d.2, t.text));
                let found = deck.or(desk);
                let down = ui.input(|i| i.keys_down.iter().any(is));
                hud::dent(&p, k, 5, None, false, down);
                let ink = if found.is_some() { t.weak } else { t.edge };
                let at = k.left_top() + vec2(6.0, 3.0);
                p.text(at, Align2::LEFT_TOP, c, FontId::proportional(10.5), ink);
                if let Some((name, ink)) = found {
                    let at = pos2(k.center().x, k.bottom() - 4.0);
                    let font = FontId::proportional(12.0);
                    p.text(at, Align2::CENTER_BOTTOM, name, font, ink);
                }
            }
        }
        let more = "Shift and a pad: clear     Left, Right: crossfader     Up, Down: song     Shift and Left, Right: load on A, B";
        let at = pos2(r.center().x, r.bottom() - 2.0);
        p.text(
            at,
            Align2::CENTER_BOTTOM,
            more,
            FontId::proportional(12.0),
            t.weak,
        );
    }

    /// Send what the drawn controller would: bytes, read as those of a real one.
    fn draw_sends(&mut self, i: usize, act: Act, v: f64) {
        let map = self.map_of(DRAWN);
        let Some(m) = map.iter().find(|m| (m.deck, m.act) == (i, act)).copied() else {
            return;
        };
        if act.slides() {
            let all = (v.clamp(0.0, 1.0) * 16383.0) as u16;
            // The screen may have moved it: a hand here takes hold of what it
            // sees.
            let now = self.slid(i, act);
            self.hands().last.insert((i, act), (now, now));
            self.midi(DRAWN, [m.kind, m.number, (all >> 7) as u8]);
            self.midi(DRAWN, [m.kind, m.number + 32, (all & 127) as u8]);
        } else {
            let v = match m.way {
                Way::Plain => (v * 127.0) as u8,
                Way::Middle => (64.0 + v.clamp(-63.0, 63.0)) as u8,
                Way::Wrap => (v as i32).rem_euclid(128) as u8,
            };
            self.midi(DRAWN, [m.kind, m.number, v]);
        }
    }

    /// The drawn controller, in place of the decks: to try, and to teach.
    pub(super) fn controller(&mut self, ui: &mut egui::Ui, all: Rect) {
        let t = th();
        let p = ui.painter().clone();
        p.add(hud::slab(&p, all, t.corner));
        let top = all.shrink2(vec2(12.0, 6.0));
        let mut bar = super::dj::boxed(ui, top.with_max_y(top.top() + 28.0), "ports", true);
        bar.spacing_mut().item_spacing.x = 10.0;
        bar.spacing_mut().button_padding.x = 10.0;
        let names = self.dj.hands.names();
        let shown = match names.is_empty() {
            true => "No controller connected".into(),
            false => names.join(", "),
        };
        bar.label(egui::RichText::new(shown).color(t.text));
        if !names.is_empty() {
            let ms = self.dj.hands.waited * 1000.0;
            bar.label(egui::RichText::new(format!("{ms:.0} ms")).weak());
        }
        let k = Key::new("Teach").on(self.dj.hands.learn);
        let tip = "Click a control in the drawing, then move the one on your controller";
        if bar.add(k).on_hover_text(tip).clicked() {
            let h = self.hands();
            h.learn ^= true;
            h.next = None;
        }
        if let Some((i, a)) = self.dj.hands.next {
            let what = format!("Move {} on your controller", label(i, a));
            bar.label(egui::RichText::new(what).color(t.song));
        }

        let body = top.with_min_y(top.top() + 34.0);
        let mix = (body.width() * 0.2).clamp(150.0, 230.0);
        let deck = (body.width() - mix) * 0.5 - 8.0;
        for i in 0..DECKS {
            let x = if i == 0 {
                body.left()
            } else {
                body.right() - deck
            };
            let r = Rect::from_min_size(pos2(x, body.top()), vec2(deck, body.height()));
            self.drawn_deck(ui, r, i);
        }
        let r = Rect::from_center_size(body.center(), vec2(mix, body.height()));
        self.drawn_mixer(ui, r);
        ui.ctx().request_repaint_after(Duration::from_millis(100));
    }

    fn drawn_deck(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let pads = r.with_min_y(r.bottom() - 66.0);
        let up = r.with_max_y(pads.top() - 8.0);
        let side = up.height().min(up.width() - 160.0).max(60.0);
        let jog = Rect::from_center_size(up.center(), Vec2::splat(side));
        self.drawn_jog(ui, jog, i);
        // Keys at the left of the wheel, the tempo at its right, as on the
        // real ones.
        let keys = up.with_max_x(up.left() + 70.0);
        let column = [
            (Cue, "Cue"),
            (Play, "Play"),
            (Sync, "Sync"),
            (Loop, "Loop"),
            (Half, "Half"),
            (Double, "Double"),
            (JumpBack, "Jump -"),
            (JumpOn, "Jump +"),
        ];
        let tall = keys.height() / column.len() as f32;
        for (k, (act, name)) in column.into_iter().enumerate() {
            let at = keys.min + vec2(0.0, k as f32 * tall);
            let r = Rect::from_min_size(at, vec2(70.0, tall - 4.0));
            self.drawn_key(ui, r, i, act, name);
        }
        let fader = up.with_min_x(up.right() - 40.0);
        let knobs = fader.with_min_y(fader.bottom() - 100.0);
        self.drawn_slider(ui, fader.with_max_y(knobs.top()), i, Tempo, "Tempo");
        for (act, name, r) in [
            (Jump, "Jump", knobs.with_max_y(knobs.center().y)),
            (JumpSize, "Size", knobs.with_min_y(knobs.center().y)),
        ] {
            self.drawn_slider(ui, r.shrink2(vec2(0.0, 2.0)), i, act, name);
        }
        let one = (pads.size() + Vec2::splat(4.0)) / vec2(8.0, 2.0);
        for k in 0..8u8 {
            let at = pads.min + vec2(k as f32 * one.x, 0.0);
            let r = Rect::from_min_size(at, one - Vec2::splat(4.0));
            self.drawn_key(ui, r, i, Pad(Pads::Cues, k), &format!("{}", k + 1));
            let r = r.translate(vec2(0.0, one.y));
            self.drawn_key(ui, r, i, Pad(Pads::Samples, k), &format!("S{}", k + 1));
        }
    }

    fn drawn_mixer(&mut self, ui: &mut egui::Ui, r: Rect) {
        let cross = r.with_min_y(r.bottom() - 34.0);
        let up = r.with_max_y(cross.top() - 6.0);
        let lane = up.width() / 5.0;
        let col = |k: usize| {
            let x = up.left() + k as f32 * lane;
            Rect::from_min_size(pos2(x, up.top()), vec2(lane, up.height()))
        };
        for (i, c) in [(0, 0), (1, 4)] {
            let r = col(c);
            let tall = r.height() / 5.0;
            let knobs = [
                (Gain, "Gain"),
                (High, "High"),
                (Mid, "Mid"),
                (Low, "Low"),
                (Filter, "Filter"),
            ];
            for (k, (act, name)) in knobs.into_iter().enumerate() {
                let at = r.min + vec2(0.0, k as f32 * tall);
                let r = Rect::from_min_size(at, vec2(lane, tall));
                self.drawn_slider(ui, r, i, act, name);
            }
            let f = col(if i == 0 { 1 } else { 3 });
            let ear = f.with_min_y(f.bottom() - 24.0);
            self.drawn_slider(ui, f.with_max_y(ear.top() - 4.0), i, Level, "Level");
            self.drawn_key(ui, ear, i, Listen, "Ear");
        }
        let mid = col(2);
        let tall = mid.height() / 5.0;
        let part = |k: usize| {
            let at = mid.min + vec2(0.0, k as f32 * tall);
            Rect::from_min_size(at, vec2(lane, tall)).shrink2(vec2(2.0, 3.0))
        };
        self.drawn_slider(ui, part(0), 0, Volume, "Main");
        self.drawn_slider(ui, part(1), 0, PhonesVolume, "Ears");
        self.drawn_slider(ui, part(2), 0, Browse, "Songs");
        self.drawn_key(ui, part(3), 0, Load, "Load A");
        self.drawn_key(ui, part(4), 1, Load, "Load B");
        self.drawn_slider(ui, cross, 0, Cross, "Crossfader");
    }

    /// The ink of a control: lit when it was moved a moment ago. While
    /// teaching, a click chooses it; then nothing is sent.
    fn drawn(&mut self, r: &egui::Response, i: usize, act: Act, name: &str) -> (Color32, bool) {
        let kind = egui::WidgetType::Button;
        r.widget_info(|| egui::WidgetInfo::labeled(kind, true, format!("Controller {name}")));
        let h = &mut self.dj.hands;
        if h.learn && r.clicked() {
            h.next = Some((i, act));
        }
        let lit = h.lit.get(&(i, act));
        let lit = lit.is_some_and(|l| l.0.elapsed() < Duration::from_millis(300));
        let held = h.down.iter().any(|d| (d.1, d.2) == (i, act));
        let next = h.next == Some((i, act));
        let ink = if lit || held || next {
            colour(i)
        } else {
            th().weak
        };
        (ink, h.learn)
    }

    fn drawn_key(&mut self, ui: &mut egui::Ui, r: Rect, i: usize, act: Act, name: &str) {
        let id = ui.id().with(("drawn", i, act));
        let resp = ui.interact(r, id, Sense::click_and_drag());
        let (ink, learn) = self.drawn(&resp, i, act, &format!("{name} {}", ["A", "B"][i]));
        let down = resp.is_pointer_button_down_on();
        let was = ui
            .data_mut(|d| std::mem::replace(d.get_temp_mut_or_default::<bool>(id), down && !learn));
        if down != was && !learn {
            self.draw_sends(i, act, down as u8 as f64);
        }
        let p = ui.painter();
        hud::dent(p, r, 5, None, resp.hovered(), down);
        let font = FontId::proportional(11.5);
        p.text(r.center(), Align2::CENTER_CENTER, name, font, ink);
    }

    fn drawn_jog(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let id = ui.id().with(("jog", i));
        let resp = ui.interact(r, id, Sense::click_and_drag());
        let (ink, learn) = self.drawn(&resp, i, Turn, &format!("wheel {}", ["A", "B"][i]));
        let (c, t) = (r.center(), th());
        let round = r.width() * 0.5;
        if !learn {
            // The middle is the platter, the edge bends the tempo.
            let start = ui.input(|x| x.pointer.press_origin());
            let inside = start.is_some_and(|m| m.distance(c) < round * 0.78);
            if resp.drag_started() && inside {
                self.draw_sends(i, Touch, 1.0);
            }
            if let (true, Some(m)) = (resp.dragged(), resp.interact_pointer_pos()) {
                let was = m - resp.drag_delta() - c;
                let by = was.rot90().normalized().dot(resp.drag_delta()) / round;
                // What is less than a step is kept for the next time.
                let rest = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0);
                let all = rest + by * 720.0 / std::f32::consts::TAU;
                ui.data_mut(|d| d.insert_temp(id, all.fract()));
                if all.trunc() != 0.0 {
                    self.draw_sends(i, Turn, all.trunc() as f64);
                }
            }
            if resp.drag_stopped() && !self.dj.hands.free() {
                self.draw_sends(i, Touch, 0.0);
            }
        }
        let p = ui.painter();
        p.circle_filled(c, round, shade(t.panel, 0.10));
        p.circle_filled(c, round * 0.78, t.well);
        p.circle_stroke(c, round - 1.0, Stroke::new(1.5, ink));
        // One turn in 1.8 seconds, as a record.
        let at = self.dj.decks[i]
            .hand
            .map_or_else(|| self.deck_at(i), |h| h.0);
        let to = egui::Vec2::angled((at / 1.8 * std::f64::consts::TAU) as f32);
        p.line_segment(
            [c + to * round * 0.45, c + to * round * 0.74],
            Stroke::new(3.0, colour(i)),
        );
    }

    fn drawn_slider(&mut self, ui: &mut egui::Ui, r: Rect, i: usize, act: Act, name: &str) {
        let resp = ui.interact(r, ui.id().with(("slide", i, act)), Sense::click_and_drag());
        let (ink, learn) = self.drawn(&resp, i, act, &format!("{name} {}", ["A", "B"][i]));
        let t = th();
        let p = ui.painter().clone();
        let font = FontId::proportional(10.5);
        let across = act == Cross;
        let fader = matches!(act, Tempo | Level);
        // As it is on a real one: the knob keeps its own place.
        let now = match act {
            a if a.turns() => 0.5,
            _ => self.slid(i, act).clamp(0.0, 1.0),
        };
        let long = if across {
            r.width() - 24.0
        } else {
            r.height() - 34.0
        };
        if resp.dragged() && !learn {
            let d = resp.drag_delta();
            if act.turns() {
                let by = (d.x - d.y).trunc();
                if by != 0.0 {
                    self.draw_sends(i, act, by.signum() as f64);
                }
            } else {
                // Tempo is slower at the top, as on every deck.
                let by = match act {
                    Cross => d.x / long,
                    Tempo => d.y / long,
                    Level => -d.y / long,
                    _ => (d.x - d.y) / 120.0,
                };
                if by != 0.0 {
                    self.draw_sends(i, act, now + by as f64);
                }
            }
        }
        if across || fader {
            let c = r.center();
            let way = if across {
                Rect::from_center_size(c, vec2(long, 4.0))
            } else {
                Rect::from_center_size(c - vec2(0.0, 8.0), vec2(4.0, long))
            };
            p.rect_filled(way, 2.0, shade(t.key, -0.3));
            let up = if act == Tempo { now } else { 1.0 - now } as f32;
            let at = if across {
                pos2(way.left() + now as f32 * long, c.y)
            } else {
                pos2(c.x, way.top() + up * long)
            };
            let size = if across {
                vec2(14.0, 24.0)
            } else {
                vec2(26.0, 14.0)
            };
            let cap = Rect::from_center_size(at, size);
            p.add(hud::block(&p, cap, 3, shade(t.key, 0.14), false));
            p.rect_stroke(cap, 3.0, Stroke::new(1.0, ink), egui::StrokeKind::Inside);
            if !across {
                p.text(r.center_bottom(), Align2::CENTER_BOTTOM, name, font, ink);
            }
        } else {
            let round = ((r.height() - 16.0).min(r.width() - 6.0) * 0.5).clamp(6.0, 17.0);
            let c = pos2(r.center().x, r.top() + round + 1.0);
            p.circle_filled(c, round, shade(t.key, 0.05));
            p.circle_stroke(c, round, Stroke::new(1.0, ink));
            let far = (now as f32 - 0.5) * 1.5 * std::f32::consts::PI;
            let to = egui::Vec2::angled(far - std::f32::consts::FRAC_PI_2);
            p.line_segment([c + to * round * 0.3, c + to * round * 0.9], (2.0, t.lit));
            let at = pos2(c.x, c.y + round + 2.0);
            p.text(at, Align2::CENTER_TOP, name, font, ink);
        }
    }
}

fn label(i: usize, act: Act) -> String {
    let name = match act {
        Pad(Pads::Samples, k) => format!("Sample {}", k + 1),
        Pad(_, k) => format!("Pad {}", k + 1),
        Turn => "Wheel".into(),
        Browse => return "Songs".into(),
        Cross => return "Crossfader".into(),
        Volume => return "Main volume".into(),
        PhonesVolume => return "Headphones".into(),
        Jump => "Jump knob".into(),
        JumpSize => "Jump size".into(),
        JumpBack => "Jump back".into(),
        JumpOn => "Jump on".into(),
        a => a.text(),
    };
    format!("{name} {}", ["A", "B"][i])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;

    #[test]
    fn a_map_is_kept_whole() {
        let map = pioneer();
        assert_eq!(read_map(&keep(&map)), map);
        // No control means two things.
        for (k, m) in map.iter().enumerate() {
            let same = |x: &&Entry| (x.kind, x.number) == (m.kind, m.number);
            assert_eq!(map[k..].iter().filter(same).count(), 1, "{m:?}");
        }
        let own = [Reverse, Brake, Slip, Vocals, Slower, Faster, Effect(1)];
        let own = own.into_iter().chain(JUMPS.map(|j| j.1));
        let own: Vec<Entry> = own.map(|a| e(0x90, 1, 1, a)).collect();
        assert_eq!(read_map(&keep(&own)), own);
        assert!(read_map("nonsense\n1 2 9 0 Play\n999 1 0 0 Play").is_empty());
    }

    fn with_two_songs() -> Look<'static> {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::dj();
        for i in 0..DECKS {
            look.app.state().app().dj_load(i, demo.clone());
        }
        for _ in 0..200 {
            look.run("wait:0.1");
            let state = look.app.state();
            if state.app().dj.decks.iter().all(|d| d.disc.is_some()) {
                break;
            }
        }
        look
    }

    /// A knob and two keys of some controller, taught and then used.
    #[test]
    fn jumps_are_controls_of_their_own() {
        let mut look = with_two_songs();
        let beat = {
            let state = look.app.state();
            let mut app = state.app();
            app.deck_do(0, Do::Seek(4.0));
            app.dj.hands.learn = true;
            for (k, (kind, act)) in JUMPS.into_iter().enumerate() {
                app.dj.hands.next = Some((0, act));
                app.midi("Some", [kind, 10 + k as u8, 1]);
            }
            app.dj.hands.learn = false;
            app.dj.decks[0].beat()
        };
        look.run("wait:0.2");
        let mut go = |bytes: &[[u8; 3]]| {
            let from = look.app.state().app().deck_at(0);
            for b in bytes {
                look.app.state().app().midi("Some", *b);
            }
            look.run("wait:0.2");
            (look.app.state().app().deck_at(0) - from) / beat
        };
        let near = |is: f64, want: f64| assert!((is - want).abs() < 0.1, "{is}, not {want}");
        // Down and up again is one jump of four beats.
        near(go(&[[0x90, 11, 127], [0x90, 11, 0]]), 4.0);
        near(go(&[[0x90, 10, 127], [0x90, 10, 0]]), -4.0);
        // Two steps smaller, then the knob: three on at once, one back.
        near(go(&[[0xB0, 13, 127], [0xB0, 13, 127]]), 0.0);
        near(go(&[[0xB0, 12, 1], [0xB0, 12, 2]]), 3.0);
        near(go(&[[0xB0, 12, 127]]), -1.0);
    }

    /// A short set with the bytes a DDJ-400 sends.
    #[test]
    fn a_controller_plays_a_set() {
        const NAME: &str = "DDJ-400";
        let mut look = with_two_songs();
        let send = |look: &mut Look, all: &[[u8; 3]]| {
            for m in all {
                look.app.state().app().midi(NAME, *m);
            }
            look.run("wait:0.15");
        };
        send(&mut look, &[[0x90, 0x0B, 0x7F], [0x90, 0x0B, 0]]);
        {
            let state = look.app.state();
            let app = state.app();
            assert!(app.deck_plays(0) && !app.deck_plays(1));
        }
        // Cue is held on the other deck: it plays only for so long.
        send(&mut look, &[[0x91, 0x0C, 0x7F]]);
        assert!(look.app.state().app().deck_plays(1));
        look.run("wait:0.3");
        assert!(look.app.state().app().deck_plays(1), "while it is held");
        send(&mut look, &[[0x91, 0x0C, 0]]);
        assert!(!look.app.state().app().deck_plays(1));

        // A fader far from the screen waits until it passes; then in fine steps.
        send(&mut look, &[[0xB0, 0x13, 20], [0xB0, 0x33, 0]]);
        assert_eq!(look.app.state().app().dj.decks[0].fader, 100.0);
        send(&mut look, &[[0xB0, 0x13, 127], [0xB0, 0x33, 127]]);
        send(&mut look, &[[0xB0, 0x13, 64], [0xB0, 0x33, 1]]);
        let now = look.app.state().app().dj.decks[0].fader;
        assert!((now - 8193.0 / 163.83).abs() < 1e-6, "{now}");
        // To the left end: only deck A.
        let ends = [[0xB6, 0x1F, 64], [0xB6, 0x3F, 0], [0xB6, 0x1F, 0]];
        send(&mut look, &ends);
        send(&mut look, &[[0xB6, 0x3F, 0]]);
        assert_eq!(look.app.state().app().dj.cross, -1.0);

        // The hand on the wheel: it stands, moves back, and goes on.
        send(&mut look, &[[0x90, 0x36, 0x7F]]);
        let at = look.app.state().app().dj.decks[0].hand.unwrap().0;
        send(&mut look, &[[0xB0, 0x22, 64 - 40]; 5]);
        let to = look.app.state().app().dj.decks[0].hand.unwrap().0;
        assert!((at - to - 200.0 * STEP).abs() < 1e-6, "{at} {to}");
        send(&mut look, &[[0x90, 0x36, 0]]);
        let state = look.app.state();
        let mut app = state.app();
        assert!(app.dj.decks[0].hand.is_none() && app.deck_plays(0));

        // A pad keeps a moment; with Shift it is cleared again.
        app.midi(NAME, [0x97, 0x02, 0x7F]);
        app.midi(NAME, [0x97, 0x02, 0]);
        let cue = |app: &App| app.dj.decks[0].disc.as_ref().unwrap().cues[2];
        assert!(cue(&app).is_some());
        app.midi(NAME, [0x98, 0x02, 0x7F]);
        assert!(cue(&app).is_none());
        // Whatever else it may send does no harm.
        for m in pioneer() {
            for v in [0, 1, 63, 64, 65, 127] {
                if !matches!(m.act, Pad(Pads::Samples, _)) {
                    app.midi(NAME, [m.kind, m.number, v]);
                }
            }
        }
        app.midi(NAME, [0xF8, 0, 0]);
    }

    #[test]
    fn an_unknown_controller_can_be_taught() {
        let mut look = with_two_songs();
        look.run("click:Controller;click:Teach;click:Controller Play A;wait:0.1");
        let state = look.app.state();
        let mut app = state.app();
        assert_eq!(app.dj.hands.next, Some((0, Play)));
        app.midi("Other", [0x92, 5, 100]);
        app.midi("Other", [0x82, 5, 64]);
        assert!(!app.deck_plays(0), "that was only teaching");
        app.dj.hands.next = Some((1, Turn));
        app.midi("Other", [0xB2, 9, 127]);
        app.dj.hands.learn = false;
        assert_eq!(app.dj.hands.maps["Other"][1].way, Way::Wrap);
        app.dj.hands.maps.clear();
        app.midi("Other", [0x92, 5, 100]);
        assert!(
            app.dj.hands.down.contains(&(Held::Control, 0, Play)),
            "kept"
        );
        app.midi("Other", [0x82, 5, 0]);
        assert!(app.dj.hands.free());
    }

    /// The drawn one goes the same way as a real one.
    #[test]
    fn the_drawn_controller_works_the_desk() {
        let mut look = with_two_songs();
        look.run("click:Controller;click:Controller Play B;wait:0.3");
        assert!(look.app.state().app().deck_plays(1));
        look.run("click:Controller Listen A");
        look.run("click:Controller 1 A;wait:0.1");
        let state = look.app.state();
        let app = state.app();
        assert!(app.dj.hands.free());
        let cues = app.dj.decks[0].disc.as_ref().unwrap().cues;
        assert!(cues[0].is_some());
    }

    #[test]
    fn the_keyboard_plays_both_decks() {
        let mut look = with_two_songs();
        look.run("key:A;key:K;wait:0.3");
        {
            let state = look.app.state();
            let app = state.app();
            assert!(app.deck_plays(0) && app.deck_plays(1));
        }
        let at = look.app.state().app().deck_at(0);
        look.run("hold:C,400;wait:0.1");
        let now = look.app.state().app().deck_at(0);
        assert!(now < at + 0.1, "backwards: from {at} to {now}");
        look.run("key:ArrowLeft;key:ArrowLeft;key:S;key:D;key:3;key:Slash;wait:1");
        {
            let state = look.app.state();
            let app = state.app();
            let s = &app.dj.decks[0];
            assert!((app.dj.cross + 0.2).abs() < 1e-9);
            assert_eq!(s.beats, 2.0);
            assert!(s.around.is_some() && s.disc.as_ref().unwrap().cues[2].is_some());
            assert!(!app.deck_plays(1), "the brake");
        }
        look.run("key:Shift+3;key:U");
        let state = look.app.state();
        let app = state.app();
        assert!(app.dj.decks[0].disc.as_ref().unwrap().cues[2].is_none());
        assert_eq!(app.dj.cross, 1.0);
    }
}
