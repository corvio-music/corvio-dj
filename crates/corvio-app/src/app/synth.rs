//! The synth, a small window: two octaves of keys, four sounds, four knobs.
//! Hum a tune and it is played back, by Crovious if he is there.

use super::*;
use crate::hud::{self, Dial};
use corvio_core::dsp::synth::Knobs;
use corvio_core::practice::coach::note_name;
use corvio_core::practice::take::{hummed, Note};
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense};
use std::time::Instant;

/// The computer's keys, a semitone apart: one octave in the lower rows, one
/// in the upper. By their place on the keyboard, whatever is printed on them.
const KEYS: [(egui::Key, &str); 25] = {
    use egui::Key::*;
    [
        (Z, "Z"),
        (S, "S"),
        (X, "X"),
        (D, "D"),
        (C, "C"),
        (V, "V"),
        (G, "G"),
        (B, "B"),
        (H, "H"),
        (N, "N"),
        (J, "J"),
        (M, "M"),
        (Q, "Q"),
        (Num2, "2"),
        (W, "W"),
        (Num3, "3"),
        (E, "E"),
        (R, "R"),
        (Num5, "5"),
        (T, "T"),
        (Num6, "6"),
        (Y, "Y"),
        (Num7, "7"),
        (U, "U"),
        (I, "I"),
    ]
};
/// The longest tune that is listened to.
const HUM_SECS: f64 = 30.0;
/// Seconds across the display.
const SHOWN: f64 = 6.0;

fn is_black(semitone: i32) -> bool {
    matches!(semitone.rem_euclid(12), 1 | 3 | 6 | 8 | 10)
}

struct Hum {
    mic: ManuallyDrop<Recorder>,
    rec: Vec<f32>,
    since: Instant,
}

pub(super) struct Synth {
    /// Held by hand: with which key, or the mouse, and the note.
    held: Vec<(Option<egui::Key>, i32)>,
    began: Instant,
    /// What was played: from, to (endless while held), note, and by whom.
    played: Vec<(f64, f64, i32, bool)>,
    hum: Option<Hum>,
    finder: Option<Receiver<Vec<Note>>>,
    tune: Vec<Note>,
    /// When the tune began, and how many of its notes were played.
    playing: Option<(f64, usize)>,
    hopped: f64,
}

impl Default for Synth {
    fn default() -> Self {
        Self {
            held: Vec::new(),
            began: Instant::now(),
            played: Vec::new(),
            hum: None,
            finder: None,
            tune: Vec::new(),
            playing: None,
            hopped: -9.0,
        }
    }
}

impl App {
    fn synth_sound(&self) -> Sound {
        let named = |s: &&(Sound, &str)| s.1 == self.set.synth_sound;
        Sound::ALL.iter().find(named).map_or(Sound::Keys, |s| s.0)
    }

    fn synth_knobs(&mut self) {
        let s = &self.set;
        let [tone, attack, release, echo] =
            [s.synth_tone, s.synth_attack, s.synth_release, s.synth_echo].map(|v| v as f32 / 100.0);
        self.send(Command::Knobs(Knobs {
            tone,
            attack,
            release,
            echo,
        }));
    }

    /// Without `secs` it sounds until it is let go.
    fn synth_press(&mut self, midi: i32, secs: Option<f64>, by_him: bool) {
        self.synth_knobs();
        let sound = self.synth_sound();
        self.send(Command::Press(midi, sound, secs.map(|s| s as f32)));
        let now = self.synth.began.elapsed().as_secs_f64();
        let end = secs.map_or(f64::INFINITY, |s| now + s);
        self.synth.played.push((now, end, midi, by_him));
    }

    fn synth_let_go(&mut self, midi: i32) {
        self.send(Command::Release(midi));
        let now = self.synth.began.elapsed().as_secs_f64();
        for p in &mut self.synth.played {
            if p.2 == midi && p.1 == f64::INFINITY {
                p.1 = now;
            }
        }
    }

    /// Nothing held, nothing listened to: the window closes or is rolled up.
    pub(super) fn synth_quiet(&mut self) {
        for (_, midi) in std::mem::take(&mut self.synth.held) {
            self.synth_let_go(midi);
        }
        self.synth.playing = None;
        self.end_hum();
    }

    fn start_hum(&mut self) {
        self.synth_quiet();
        // The song would be heard by the microphone too.
        self.send(Command::Pause);
        self.set_checking(false);
        if let Some(mut mic) = self.open_mic() {
            mic.clear();
            self.synth.hum = Some(Hum {
                mic,
                rec: Vec::new(),
                since: Instant::now(),
            });
        }
    }

    fn end_hum(&mut self) {
        let Some(mut h) = self.synth.hum.take() else {
            return;
        };
        h.mic.drain(&mut h.rec);
        let (rate, rec) = (h.mic.sample_rate(), h.rec);
        self.mic = Some(h.mic);
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(hummed(&rec, rate));
            ctx.request_repaint();
        });
        self.synth.finder = Some(rx);
    }

    fn play_tune(&mut self) {
        let notes = &self.synth.tune;
        let low = notes.iter().map(|n| n.midi).min();
        if let Some(low) = low {
            self.set.synth_octave = (low.div_euclid(12) - 1).clamp(1, 6) as f64;
            let now = self.synth.began.elapsed().as_secs_f64();
            self.synth.playing = Some((now + 0.25, 0));
        }
    }

    fn tick_synth(&mut self) {
        if let Some(h) = &mut self.synth.hum {
            h.mic.drain(&mut h.rec);
            if h.since.elapsed().as_secs_f64() > HUM_SECS {
                self.end_hum();
            }
        }
        if let Some(notes) = self.synth.finder.as_ref().and_then(|r| r.try_recv().ok()) {
            self.synth.finder = None;
            self.synth.tune = notes;
            if self.synth.tune.is_empty() {
                self.status = "Heard no notes".into();
            }
            self.play_tune();
        }
        let now = self.synth.began.elapsed().as_secs_f64();
        while let Some((from, i)) = self.synth.playing {
            let Some(n) = self.synth.tune.get(i).copied() else {
                self.synth.playing = None;
                break;
            };
            if from + n.start > now {
                break;
            }
            self.synth_press(n.midi, Some(n.end - n.start), true);
            self.synth.playing = Some((from, i + 1));
            self.synth.hopped = now;
        }
        self.synth.played.retain(|p| p.1 > now - SHOWN);
    }

    pub(super) fn synth_body(&mut self, ui: &mut egui::Ui) {
        self.tick_synth();
        let busy = self.singing.is_some() || self.practice.is_some();
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    for (_, name) in Sound::ALL {
                        let on = self.set.synth_sound == name;
                        let k = Key::new(name).on(on).min_size(vec2(62.0, 30.0));
                        if ui.add(k).clicked() {
                            self.set.synth_sound = name.into();
                        }
                    }
                });
                ui.horizontal(|ui| {
                    let small = vec2(30.0, 30.0);
                    for (name, by) in [("-", -1.0), ("+", 1.0)] {
                        let k = Key::new(name).min_size(small);
                        if ui.add(k).on_hover_text("Octave").clicked() {
                            let to = self.set.synth_octave + by;
                            self.set.synth_octave = to.clamp(1.0, 6.0);
                        }
                    }
                    let wide = vec2(98.0, 30.0);
                    let hum = match self.synth.hum {
                        Some(_) => Key::new("Stop").fill(th().miss),
                        None => Key::with_icon(Icon::Mic, "Hum"),
                    };
                    if ui.add_enabled(!busy, hum.min_size(wide)).clicked() {
                        match self.synth.hum {
                            Some(_) => self.end_hum(),
                            None => self.start_hum(),
                        }
                    }
                    let can = !self.synth.tune.is_empty() && self.synth.hum.is_none();
                    let k = Key::new("Play tune").min_size(wide);
                    if ui.add_enabled(can, k).clicked() {
                        self.play_tune();
                    }
                });
            });
            let s = &mut self.set;
            let mut turned = false;
            for (name, v, home) in [
                ("Tone", &mut s.synth_tone, 100.0),
                ("Attack", &mut s.synth_attack, 0.0),
                ("Release", &mut s.synth_release, 20.0),
                ("Echo", &mut s.synth_echo, 0.0),
            ] {
                let shown = format!("{v:.0}%");
                let d = Dial {
                    name,
                    shown: &shown,
                    range: (0.0, 100.0),
                    from: 0.0,
                    step: 5.0,
                    home,
                };
                turned |= hud::knob(ui, v, &d, 44.0).changed();
            }
            if turned {
                self.synth_knobs();
            }
        });
        let now = self.synth.began.elapsed().as_secs_f64();
        let wide = ui.available_width();
        let (row, _) = ui.allocate_exact_size(vec2(wide, 74.0), Sense::hover());
        let mut lit = row;
        if self.set.crovious {
            let size = crate::mascot::size(72.0);
            let seat = Rect::from_min_size(row.right_bottom() - size, size);
            lit.max.x = seat.left() - 8.0;
            let r = ui.interact(seat, ui.id().with("crow"), Sense::click());
            r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Crovious"));
            if r.clicked() {
                self.send(Command::Press(60, Sound::Caw, Some(0.32)));
                self.synth.hopped = now;
            }
            self.crow_sits(ui, seat, now - self.synth.hopped, 7.0);
        }
        self.synth_display(ui, lit, now);
        ui.add_space(-6.0);
        let (keys, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        self.synth_keys(ui, keys, now);
        let moving = !self.synth.played.is_empty() || now - self.synth.hopped < 0.5;
        if moving || self.synth.hum.is_some() || self.synth.playing.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
    }

    /// The last seconds: what was played, or how loud the humming is.
    fn synth_display(&self, ui: &egui::Ui, r: Rect, now: f64) {
        let t = th();
        hud::glass(ui.painter(), r);
        let r = r.shrink(7.0);
        let p = ui.painter().with_clip_rect(r);
        let ink = t.song;
        if let Some(h) = &self.synth.hum {
            let secs = format!("{:.0}", h.since.elapsed().as_secs_f64().floor());
            let font = FontId::proportional(20.0);
            p.text(r.left_center(), Align2::LEFT_CENTER, secs, font, ink);
            let bar = Rect::from_center_size(r.center(), vec2(r.width() * 0.6, 16.0));
            hud::ladder(&p, bar, (h.mic.level() * 3.0).min(1.0));
            return;
        }
        let base = self.synth_base();
        let roll = r.with_min_x(r.left() + 76.0);
        let each = roll.width() / SHOWN as f32;
        let x = |at: f64| roll.right() - (now - at.min(now)) as f32 * each;
        let mut names = Vec::new();
        for &(from, to, midi, by_him) in &self.synth.played {
            if to > now {
                names.push(note_name(midi));
            }
            let far = ((midi - base) as f32 / 24.0).clamp(0.0, 1.0);
            let y = roll.bottom() - 3.0 - far * (roll.height() - 6.0);
            let bar = Rect::from_x_y_ranges(x(from)..=x(to).max(x(from) + 2.0), y - 2.0..=y + 2.0);
            let bar = bar.intersect(roll);
            let c = if by_him { t.song } else { t.you };
            p.rect_filled(bar, 0.0, c);
        }
        names.truncate(3);
        let (text, size) = match names.len() {
            0 => (note_name(base), 17.0),
            1 => (names[0].clone(), 20.0),
            _ => (names.join("\n"), 13.0),
        };
        let ink = if names.is_empty() { t.weak } else { ink };
        let font = FontId::proportional(size);
        p.text(r.left_center(), Align2::LEFT_CENTER, text, font, ink);
    }

    /// The lowest key.
    fn synth_base(&self) -> i32 {
        (self.set.synth_octave as i32 + 1) * 12
    }

    fn synth_keys(&mut self, ui: &mut egui::Ui, all: Rect, now: f64) {
        let base = self.synth_base();
        let whites = (0..=24).filter(|s| !is_black(*s)).count() as f32;
        let wide = all.width() / whites;
        // Whites first, so that the blacks lie on top of them.
        let mut keys: Vec<(i32, Rect)> = Vec::with_capacity(25);
        let mut x = all.left();
        for s in (0..=24).filter(|s| !is_black(*s)) {
            let r = Rect::from_min_size(pos2(x, all.top()), vec2(wide, all.height()));
            keys.push((s, r.shrink2(vec2(0.75, 0.0))));
            x += wide;
        }
        for s in (0..=24).filter(|s| is_black(*s)) {
            let left = (0..s).filter(|s| !is_black(*s)).count() as f32;
            let c = pos2(all.left() + left * wide, all.top() + all.height() * 0.3);
            keys.push((
                s,
                Rect::from_center_size(c, vec2(wide * 0.62, all.height() * 0.6)),
            ));
        }
        self.synth_hands(ui, all, &keys, base);
        let t = th();
        let lum = |c: Color32| c.r() as u32 + c.g() as u32 + c.b() as u32;
        let (pale, dark) = if lum(t.text) > lum(t.panel) {
            (t.text, t.well)
        } else {
            (t.well, t.text)
        };
        let sounding = |midi: i32| {
            let on = |p: &&(f64, f64, i32, bool)| p.2 == midi && p.1 > now;
            self.synth.played.iter().rev().find(on).map(|p| p.3)
        };
        let p = ui.painter();
        for (s, r) in &keys {
            let by = sounding(base + s);
            let lit = by.map(|him| if him { t.song } else { t.you });
            let down = if lit.is_some() { 2.0 } else { 0.0 };
            let (face, ink) = if is_black(*s) {
                (dark, pale)
            } else {
                (pale, dark)
            };
            let c = lit.unwrap_or(face);
            p.rect_filled(*r, 2.0, theme::shade(dark, -0.4));
            let top = r.with_max_y(r.bottom() - 4.0 + down);
            // Rounded at the front only: the back is below the case.
            let round = egui::CornerRadius {
                sw: 3,
                se: 3,
                ..Default::default()
            };
            p.rect_filled(top, round, theme::shade(c, -0.22));
            let front = if is_black(*s) { 8.0 } else { 5.0 };
            let play = top
                .with_max_y(top.bottom() - front + down)
                .shrink2(vec2(if is_black(*s) { 2.0 } else { 0.0 }, 0.0));
            p.rect_filled(play, round, c);
            let mut ink = if lit.is_some() { theme::on(c) } else { ink };
            let small = FontId::proportional(10.0);
            let name = KEYS[*s as usize].1;
            let at = play.center_bottom() - vec2(0.0, 5.0);
            ink = ink.gamma_multiply(0.75);
            p.text(at, Align2::CENTER_BOTTOM, name, small.clone(), ink);
            if s % 12 == 0 {
                let at = at - vec2(0.0, 13.0);
                p.text(at, Align2::CENTER_BOTTOM, note_name(base + s), small, ink);
            }
        }
        // The case's shadow on the keys.
        for k in 0..5 {
            let r = all.with_max_y(all.top() + 2.0 + 2.0 * k as f32);
            p.rect_filled(r, 0.0, Color32::from_black_alpha(26));
        }
    }

    /// What the mouse and the computer's keys do.
    fn synth_hands(&mut self, ui: &mut egui::Ui, all: Rect, keys: &[(i32, Rect)], base: i32) {
        let old = self.synth.held.iter().find(|h| h.0.is_none()).map(|h| h.1);
        let mut single = None;
        for (s, r) in keys {
            let r = ui.interact(*r, ui.id().with(("key", *s)), Sense::click());
            let name = note_name(base + s);
            r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
            // By a screen reader, or a click too short to be seen as held.
            if r.clicked() && old.is_none() {
                single = Some(base + s);
            }
        }
        let (at, events, focused) = ui.input(|i| {
            let p = &i.pointer;
            let from = p.press_origin().filter(|o| all.contains(*o));
            let at = from.filter(|_| p.primary_down()).and(p.latest_pos());
            (at, i.events.clone(), i.focused)
        });
        // The blacks are last and lie on top.
        let under = |at| keys.iter().rev().find(|k| k.1.contains(at));
        let new = at.and_then(under).map(|k| base + k.0);
        if new != old {
            if let Some(midi) = old {
                self.synth.held.retain(|h| h.0.is_some());
                self.synth_let_go(midi);
            }
            if let Some(midi) = new {
                self.synth.held.push((None, midi));
                self.synth_press(midi, None, false);
            }
        } else if let Some(midi) = single {
            self.synth_press(midi, Some(0.3), false);
        }
        for e in events {
            let egui::Event::Key {
                key,
                physical_key,
                pressed,
                repeat: false,
                modifiers,
            } = e
            else {
                continue;
            };
            let key = physical_key.unwrap_or(key);
            let held = self.synth.held.iter().position(|h| h.0 == Some(key));
            if let (Some(i), false) = (held, pressed) {
                let midi = self.synth.held.remove(i).1;
                self.synth_let_go(midi);
            }
            let step = KEYS.iter().position(|k| k.0 == key);
            if let (Some(s), true, None, false) = (step, pressed, held, modifiers.command) {
                let midi = base + s as i32;
                self.synth.held.push((Some(key), midi));
                self.synth_press(midi, None, false);
            }
        }
        // Letting go is not told to a window that lost the keyboard.
        if !focused {
            for (_, midi) in std::mem::take(&mut self.synth.held) {
                self.synth_let_go(midi);
            }
        }
    }
}

#[cfg(test)]
impl App {
    pub fn synth_held(&self) -> Vec<i32> {
        self.synth.held.iter().map(|h| h.1).collect()
    }

    pub fn synth_played(&self) -> usize {
        self.synth.played.len()
    }

    pub fn synth_tune_for_test(&mut self, notes: &[i32]) {
        let note = |(i, &midi): (usize, &i32)| Note {
            start: i as f64 * 0.2,
            end: i as f64 * 0.2 + 0.15,
            midi,
        };
        self.synth.tune = notes.iter().enumerate().map(note).collect();
        self.play_tune();
    }
}
