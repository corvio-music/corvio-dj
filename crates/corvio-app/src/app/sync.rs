//! Bringing the words in time with the singing: the voice of the recording as
//! a strip under a needle, with the words on it to push to where they belong.

use super::*;
use crate::hud;
use egui::{pos2, vec2, Align2, FontId, Sense, Stroke};
use std::ops::Range;

/// Seconds of the song on the strip.
const SPAN: f64 = 7.0;
/// What one press of Earlier or Later is worth.
const STEP: f64 = 0.05;

#[derive(Default, PartialEq, Clone, Copy)]
enum Scope {
    #[default]
    All,
    /// The line at the needle and all after it.
    Rest,
    Line,
}

#[derive(Default)]
pub(super) struct Sync {
    pub(super) open: bool,
    scope: Scope,
    /// The lines in the hand, and how far they were pushed.
    held: Option<(Range<usize>, f64)>,
    /// The lyrics before the first change here, for Undo.
    before: Option<Lyrics>,
}

impl Sync {
    /// The lyrics are others now, or were changed elsewhere: what is held and
    /// what Undo would bring back no longer fit them.
    pub(super) fn forget(&mut self) {
        (self.held, self.before) = (None, None);
    }

    pub(super) fn dragging(&self) -> bool {
        self.held.is_some()
    }
}

/// Name, page and what to look for besides artist and title.
const ABOUT: [(&str, &str, &str); 4] = [
    ("Meaning, on Genius", "https://genius.com/search?q=", ""),
    (
        "Story, on Wikipedia",
        "https://en.wikipedia.org/w/index.php?search=",
        "song",
    ),
    (
        "Interviews",
        "https://duckduckgo.com/?q=",
        "songwriter interview inspiration",
    ),
    (
        "Versions and writers",
        "https://musicbrainz.org/search?type=recording&query=",
        "",
    ),
];

/// Text as part of an address.
fn in_link(text: &str) -> String {
    let mut out = String::new();
    for b in text.trim().bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out += &format!("%{b:02X}"),
        }
    }
    out
}

impl App {
    pub(super) fn sync_key(&mut self, ui: &mut egui::Ui) {
        let any = !self.lyrics.lines.is_empty();
        let k = Key::new("Sync").on(self.sync.open);
        let r = ui.add_enabled(any, k);
        if r.on_hover_text("Bring the words in time").clicked() {
            self.sync.open ^= true;
        }
    }

    /// Where to read about the song. Nothing is fetched or shown here: the
    /// pages open in the browser, and only when asked.
    pub(super) fn about_key(&mut self, ui: &mut egui::Ui) {
        let Some(song) = &self.song else { return };
        let what = format!("{} {}", song.artist, song.title);
        ui.menu_button("About", |ui| {
            for (name, page, more) in ABOUT {
                let r = ui.button(name).on_hover_text("Opens in the browser");
                if r.clicked() {
                    let link = format!("{page}{}", in_link(&format!("{what} {more}")));
                    ui.ctx().open_url(egui::OpenUrl::new_tab(link));
                    ui.close_menu();
                }
            }
        });
    }

    /// The line at the needle, or the next one.
    fn line_here(&self) -> usize {
        let pos = self.position_secs();
        let lines = &self.lyrics.lines;
        let after = || lines.iter().position(|l| l.start.is_some_and(|s| s > pos));
        let last = lines.len().saturating_sub(1);
        self.lyrics.line_at(pos).or_else(after).unwrap_or(last)
    }

    fn sync_lines(&self) -> Range<usize> {
        let (n, here) = (self.lyrics.lines.len(), self.line_here());
        match self.sync.scope {
            Scope::All => 0..n,
            Scope::Rest => here..n,
            Scope::Line => here..here + 1,
        }
    }

    fn remember_lyrics(&mut self) {
        if self.sync.before.is_none() {
            self.sync.before = Some(self.lyrics.clone());
        }
    }

    pub(super) fn move_lines(&mut self, which: Range<usize>, secs: f64) {
        self.remember_lyrics();
        align::shift_lines(&mut self.lyrics, which, secs);
        let dur = self.song.as_ref().map_or(f64::INFINITY, |s| s.duration);
        self.lyrics.recompute_ends(dur);
        self.save_lyrics();
        self.apply_loop();
    }

    pub(super) fn sync_window(&mut self, ctx: &egui::Context) {
        if !self.sync.open || self.song.is_none() || self.lyrics.lines.is_empty() {
            return;
        }
        let mut open = true;
        let middle = ctx.screen_rect().center_bottom() - vec2(0.0, 250.0);
        egui::Window::new("Sync")
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .pivot(Align2::CENTER_BOTTOM)
            .default_pos(middle)
            .fixed_size([680.0, 0.0])
            .show(ctx, |ui| self.sync_body(ui));
        self.sync.open = open;
    }

    fn sync_body(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = vec2(6.0, 8.0);
        let synced = self.lyrics.is_synced();
        let free = self.singing.is_none() && self.practice.is_none() && self.tap_sync.is_none();
        if synced {
            self.voice_strip(ui, free);
        }
        ui.add_enabled_ui(free, |ui| {
            if synced {
                self.sync_keys(ui);
            }
            ui.horizontal(|ui| {
                let k = Key::new("Match to the singing");
                let tip = "Listens to the recording and moves all lines by what it finds";
                if ui.add_enabled(synced, k).on_hover_text(tip).clicked() {
                    self.remember_lyrics();
                    self.status = self.auto_sync(true).unwrap_or_default();
                }
                let r = ui.key("Tap every line");
                if r.on_hover_text("From the top: Space when a line begins")
                    .clicked()
                {
                    self.remember_lyrics();
                    self.start_tap_sync();
                    self.sync.open = false;
                }
                let any = self.sync.before.is_some();
                if ui.add_enabled(any, Key::new("Undo")).clicked() {
                    if let Some(l) = self.sync.before.take() {
                        self.lyrics = l;
                        self.save_lyrics();
                        self.apply_loop();
                    }
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Headphone delay").weak());
                let mut ms = self.set.sound_delay * 1000.0;
                let shown = format!("{ms:.0} ms");
                let d = hud::Dial {
                    name: "Headphone delay",
                    shown: &shown,
                    range: (0.0, 500.0),
                    step: 5.0,
                    home: 0.0,
                    from: 0.0,
                };
                hud::bar(ui, &mut ms, &d, vec2(200.0, 22.0));
                self.set.sound_delay = ms / 1000.0;
                ui.label(&shown);
                self.delay_keys(ui);
            });
        });
    }

    fn sync_keys(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let icon = if self.is_playing() {
                Key::icon(Icon::Pause, "Pause")
            } else {
                Key::icon(Icon::Play, "Play")
            };
            if ui.add(icon.min_size(vec2(44.0, 0.0))).clicked() {
                self.toggle_play();
            }
            ui.add_space(6.0);
            let here = self.line_here() + 1;
            let s = &mut self.sync.scope;
            ui.pick(s, Scope::All, "All lines");
            ui.pick(s, Scope::Rest, format!("From line {here}"));
            ui.pick(s, Scope::Line, format!("Line {here} only"));
            ui.add_space(6.0);
            for (name, by) in [("Earlier", -STEP), ("Later", STEP)] {
                if ui.add(Key::new(name).min_size(vec2(72.0, 0.0))).clicked() {
                    self.move_lines(self.sync_lines(), by);
                }
            }
        });
    }

    /// The voice runs under the needle in the middle; the words lie on it and
    /// are pushed by hand.
    fn voice_strip(&mut self, ui: &mut egui::Ui, free: bool) {
        let t = th();
        let size = vec2(ui.available_width(), 118.0);
        let (rect, r) = ui.allocate_exact_size(size, Sense::drag());
        hud::glass(ui.painter(), rect);
        let p = ui.painter().with_clip_rect(rect.shrink(2.0));
        let pos = self.position_secs();
        let wide = rect.width() as f64;
        let x_of = |s: f64| rect.center().x + ((s - pos) / SPAN * wide) as f32;
        let mid = rect.top() + 44.0;

        if let Some(song) = &self.song {
            let env = &song.vocal_env;
            let n = (rect.width() / 3.0) as usize;
            let part = SPAN / n as f64;
            for k in 0..n {
                // Fixed to the song, so that the bars do not flicker.
                let from = ((pos - SPAN * 0.5) / part).floor() + k as f64;
                let a = (from * part * align::RATE).max(0.0) as usize;
                let b = ((from + 1.0) * part * align::RATE).max(0.0) as usize;
                let Some(own) = env.get(a..b.min(env.len())) else {
                    continue;
                };
                let loud = own.iter().copied().fold(-9.0, f32::max);
                let half = ((loud + 0.6) * 11.0).clamp(1.0, 30.0);
                let c = t.song.gamma_multiply(if half > 9.0 { 0.75 } else { 0.35 });
                let x = x_of(from * part);
                p.vline(x, mid - half..=mid + half, Stroke::new(2.0, c));
            }
        }

        let which = match &self.sync.held {
            Some((which, _)) => which.clone(),
            None => self.sync_lines(),
        };
        let by = self.sync.held.as_ref().map_or(0.0, |h| h.1);
        let lines = &self.lyrics.lines;
        let start = |i: usize| lines.get(i).and_then(|l| l.start);
        let from = start(which.start).unwrap_or(0.0) - 0.001;
        let to = start(which.end).unwrap_or(f64::INFINITY) - 0.001;
        let hand = r.hovered() && free || self.sync.held.is_some();
        let place = |s: f64| {
            let moves = s >= from && s < to;
            let ink = match (moves, hand) {
                (true, true) => t.lit,
                (true, false) => t.text,
                _ => t.weak,
            };
            (x_of(if moves { s + by } else { s }), ink)
        };
        for (i, l) in lines.iter().enumerate() {
            let Some(s) = l.start else { continue };
            let (x, ink) = place(s);
            if !rect.x_range().contains(x) {
                continue;
            }
            p.vline(x, rect.y_range(), Stroke::new(1.0, ink.gamma_multiply(0.6)));
            let at = pos2(x + 4.0, rect.top() + 9.0);
            let font = FontId::proportional(11.0);
            p.text(at, Align2::LEFT_CENTER, i + 1, font, ink);
        }
        for (k, w) in self.map.words.iter().enumerate() {
            let (x, ink) = place(w.start);
            if x < rect.left() - 120.0 || x > rect.right() {
                continue;
            }
            // In two rows, so that short words do not cover each other.
            let row = if k % 2 == 0 { 86.0 } else { 104.0 };
            let y = rect.top() + row;
            p.vline(x, mid..=y + 6.0, Stroke::new(1.5, ink));
            let font = widgets::lyric_font(14.0);
            p.text(pos2(x + 4.0, y), Align2::LEFT_CENTER, &w.text, font, ink);
        }
        let x = rect.center().x;
        p.vline(x, rect.y_range(), Stroke::new(2.0, t.you));

        if !free {
            return;
        }
        if r.hovered() || r.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if r.drag_started() {
            self.sync.held = Some((which, 0.0));
        }
        if let (true, Some(h)) = (r.dragged(), &mut self.sync.held) {
            h.1 += r.drag_delta().x as f64 / wide * SPAN;
        }
        if r.drag_stopped() {
            if let Some((which, by)) = self.sync.held.take() {
                self.move_lines(which, by);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::look::Look;
    use std::path::PathBuf;

    #[test]
    fn words_are_pushed_into_time_and_back() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};click:Player;click:Sync", demo.display()));
        look.run("wait:0.2");
        let first = |look: &Look| {
            let state = look.app.state();
            let app = state.app();
            app.lyrics.lines[0].start.unwrap()
        };
        let was = first(&look);
        look.run("click:Later;wait:0.1;click:Later;wait:0.1");
        assert!((first(&look) - was - 0.1).abs() < 0.011);
        look.run("click:Undo;wait:0.1");
        assert!((first(&look) - was).abs() < 0.011);

        // Other lyrics: nothing held, and no way back to the old ones.
        look.run("click:Later;wait:0.1");
        let state = look.app.state_mut();
        let mut app = state.app();
        app.sync.held = Some((0..40, 1.0));
        app.set_lyrics_text("[00:01.00]New\n[00:02.60]Sing it back to me\n", true);
        assert!(!app.sync.dragging() && app.sync.before.is_none());
    }

    #[test]
    fn a_song_name_fits_in_a_link() {
        assert_eq!(super::in_link("AC/DC Où & Why "), "AC%2FDC+O%C3%B9+%26+Why");
    }
}
