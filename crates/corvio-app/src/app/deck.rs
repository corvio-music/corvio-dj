//! The Player: a deck with a record to turn by hand, a display, cue points,
//! an equaliser and knobs.

use super::panes::Pane;
use super::*;
use crate::hud::{self, Dial};
use crate::parts::{self, Part};
use crate::theme::shade;
use crate::widgets::Move;
use egui::{pos2, vec2, Align2, FontId, Rect, Sense, Stroke};

/// "-2", "0", "+1".
pub(super) fn key_text(k: i32) -> String {
    if k > 0 {
        format!("+{k}")
    } else {
        k.to_string()
    }
}

impl App {
    pub(super) fn deck_screen(&mut self, ctx: &egui::Context) {
        if self.song.is_some() && self.set.player_look == "Cover and lyrics" {
            return self.cover_screen(ctx);
        }
        let gap = if th().simple { 10.0 } else { 6.0 };
        let frame = egui::Frame::new().fill(th().back()).inner_margin(gap);
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            if self.song.is_none() {
                section(
                    ui,
                    "Player",
                    |_| {},
                    |ui| {
                        self.shelf.covers.take_in(ui.ctx());
                        self.wall_view(ui)
                    },
                );
                return;
            }
            ui.spacing_mut().item_spacing = Vec2::splat(gap);
            let all = ui.available_rect_before_wrap();
            let wide = all.width() > 1080.0;
            let edge = if th().simple { 52.0 } else { 42.0 };
            let foot = 122.0 + edge;
            let wave = if self.popped(Pane::Song) {
                0.0
            } else {
                52.0 + gap
            };
            let mut top = all;
            top.max.y = all.bottom() - foot - gap - wave;
            // The record, as large as the height allows.
            let side = top.height().min(all.width() * 0.36);
            let plate = top.with_max_x(top.left() + side);
            let mut middle = top.with_min_x(plate.right() + gap);
            let queue = wide && !self.popped(Pane::Queue);
            if queue {
                middle.max.x = top.right() - (all.width() * 0.22).clamp(230.0, 380.0) - gap;
            }
            let place = |ui: &mut egui::Ui, r: Rect, name: &str| {
                let b = egui::UiBuilder::new().max_rect(r).id_salt(name.to_owned());
                ui.new_child(b)
            };
            self.platter(&mut place(ui, plate, "platter"), plate);
            self.display(&mut place(ui, middle, "display"), middle, wide);
            if queue {
                let mut r = top.with_min_x(middle.right() + gap);
                if self.album_now().is_some() {
                    let low = r.with_min_y(r.top() + r.height() * 0.45 + gap);
                    self.album_view(&mut place(ui, low, "album"));
                    r.max.y = low.top() - gap;
                }
                self.queue_view(&mut place(ui, r, "queue"));
            }
            if wave > 0.0 {
                let r = Rect::from_min_size(
                    pos2(all.left(), top.bottom() + gap),
                    vec2(all.width(), 52.0),
                );
                self.wave_row(&mut place(ui, r, "wave"), 52.0);
            }
            let low = all.with_min_y(all.bottom() - foot);
            let ui = &mut place(ui, low, "low");
            self.controls_row(ui, wide);
        });
    }

    /// The song as a waveform. A click goes there, whatever is going on.
    pub(super) fn wave_row(&mut self, ui: &mut egui::Ui, high: f32) {
        let pos = self.position_secs();
        let lines = self.lyrics.lines.iter();
        let spans: Vec<_> = lines.filter_map(|l| Some((l.start?, l.end?))).collect();
        let song = self.song.as_ref().unwrap();
        let marks = widgets::Marks {
            ab: self.ab,
            pads: &self.pads,
        };
        let line = self.selected.filter(|_| self.tab == Tab::Practice);
        let moved = widgets::waveform(
            ui,
            &song.peaks,
            song.duration,
            &spans,
            line,
            pos,
            high,
            &marks,
        );
        match moved {
            Some(Move::To(t)) => self.jump(t, !ui.input(|i| i.pointer.any_down())),
            Some(Move::Edge(k, t)) if self.singing.is_none() && self.practice.is_none() => {
                // The edges may not pass each other while held.
                let t = match (k, self.ab) {
                    (0, [_, Some(b)]) => t.min(b - 0.2),
                    (1, [Some(a), _]) => t.max(a + 0.2),
                    _ => t,
                };
                self.set_ab(k, Some(t));
            }
            _ => {}
        }
    }

    /// Go to a moment. While recording, what was sung is kept and recording
    /// goes on from there, once the mouse is let go.
    pub(super) fn jump(&mut self, t: f64, let_go: bool) {
        if self.practice.is_some() {
            return;
        }
        if let Some(s) = &self.singing {
            if let_go && s.open_end() {
                self.stop_singing();
                let line = self.lyrics.line_at(t).unwrap_or(0);
                self.sing_on_from(line, t);
            }
            return;
        }
        self.seek_secs(t);
        if let Some(i) = self.lyrics.line_at(t) {
            self.selected = Some(i);
            self.apply_loop();
        }
    }

    /// The record on its plate. Turn it by hand, or move the arm.
    fn platter(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let t = th();
        let p = ui.painter().clone();
        p.rect_filled(rect, t.corner, t.edge);
        let base = rect.shrink(1.0);
        if t.simple {
            p.rect_filled(base, t.corner, t.over(t.panel));
        } else {
            hud::fade(&p, base, shade(t.panel, 0.10), shade(t.panel, -0.15));
        }
        let c = rect.center() + vec2(-rect.width() * 0.04, rect.height() * 0.02);
        let r = rect.width().min(rect.height()) * 0.44;
        let pos = self.position_secs();
        for k in 1..=4 {
            let c = c + vec2(1.0, 2.0) * k as f32;
            p.circle_filled(c, r + 7.0, Color32::from_black_alpha(48));
        }
        p.circle_filled(c, r, t.edge);
        let rim = Rect::from_center_size(c, Vec2::splat((r + 7.0) * 2.0 * 1.02));
        parts::draw(&p, Part::Platter, rim, parts::metal());
        let disc = Rect::from_center_size(c, Vec2::splat(r * 2.0 - 8.0));
        let song = self.song.as_ref().unwrap();
        let (duration, free) = (song.duration, self.practice.is_none());
        let show = crate::visual::Show {
            kind: "Record",
            sound: &song.track.original,
            pos,
            playing: self.is_playing(),
            cover: song.cover.as_ref().map(|c| c.id()),
            title: &song.title,
            artist: &song.artist,
            free,
        };
        match self.visual.paint(ui, disc, &show) {
            Some(crate::visual::Hand::Next) => self.toggle_play(),
            Some(crate::visual::Hand::Turn(by)) => self.scrub_by(by),
            None => {}
        }

        // The arm: its needle is as far in as the song has come.
        let hinge = c + vec2(r * 1.02, -r * 0.86);
        let long = r * 1.32;
        let (out, inside) = (r * 0.93, r * 0.47);
        let done = (pos / duration.max(0.1)).clamp(0.0, 1.0) as f32;
        let needle = |d: f32| {
            // Where the arm's circle meets the groove, below the hinge.
            let to = c - hinge;
            let gap = to.length();
            let a = (long * long - d * d + gap * gap) / (2.0 * gap);
            let h = (long * long - a * a).max(0.0).sqrt();
            let u = to / gap;
            hinge + u * a + vec2(u.y, -u.x) * h
        };
        let at = needle(out + (inside - out) * done);
        let grip = Rect::from_center_size(at, Vec2::splat(34.0));
        let arm = ui.interact(grip, ui.id().with("arm"), Sense::drag());
        arm.widget_info(|| egui::WidgetInfo::slider(true, done as f64 * 100.0, "Needle"));
        if arm.hovered() || arm.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        if let (true, Some(m)) = (arm.dragged() && free, arm.interact_pointer_pos()) {
            let f = ((out - (m - c).length()) / (out - inside)).clamp(0.0, 1.0);
            self.seek_secs(f as f64 * duration);
        }
        let near = arm.hovered() || arm.dragged();
        for k in 1..=3 {
            let c = hinge + vec2(1.0, 2.0) * k as f32;
            p.circle_filled(c, r * 0.185, Color32::from_black_alpha(50));
        }
        let foot = Rect::from_center_size(hinge, Vec2::splat(r * 0.38));
        parts::draw(&p, Part::Base, foot, parts::metal());
        parts::arm(&p, hinge, at, near);
    }

    /// Lit glass with the song, its time, its sound and its words.
    fn display(&mut self, ui: &mut egui::Ui, rect: Rect, wide: bool) {
        let t = th();
        let p = ui.painter().clone();
        hud::glass(&p, rect);
        let inner = rect.shrink2(vec2(16.0, 14.0));
        let song = self.song.as_ref().unwrap();
        let side = (inner.height() * 0.30).clamp(64.0, 128.0);
        let art = Rect::from_min_size(inner.min, Vec2::splat(side));
        let r = ui.interact(art, ui.id().with("cover"), Sense::hover());
        let lean = hud::lean(ui, r.id, &r);
        match &song.large {
            Some(l) if !t.simple => {
                let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                hud::plate(&p, art, lean, Ok((l.id(), whole)));
            }
            l => player::cover(&p, art, l.as_ref(), &song.title),
        }
        let (pos, duration) = (self.position_secs(), song.duration);
        let x = art.right() + 16.0;
        let clock = widgets::fmt_clock(pos);
        let big = if inner.width() > 420.0 { 34.0 } else { 24.0 };
        let right = pos2(inner.right(), inner.top() + big * 0.5);
        let c = hud::glow(&p, right, Align2::RIGHT_CENTER, &clock, big, t.song);
        let end = widgets::fmt_clock(duration);
        let small = FontId::proportional(13.0);
        let under = pos2(inner.right(), c.bottom() + 8.0);
        p.text(under, Align2::RIGHT_CENTER, end, small.clone(), t.weak);
        let room = inner.right() - x - c.width().max(100.0) - 12.0;
        let line = |y: f32, text: &str, size: f32, ink: Color32| {
            let font = FontId::proportional(size);
            let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, ink);
            job.wrap = egui::text::TextWrapping::truncate_at_width(room);
            p.galley(pos2(x, inner.top() + y), p.layout_job(job), ink);
        };
        line(0.0, &song.title, 22.0, t.lit);
        line(28.0, &song.artist, 14.0, t.text);
        let album = song.album.clone().unwrap_or_default();
        if side > 84.0 {
            line(47.0, &album, 13.0, t.weak);
        }
        if side > 104.0 {
            line(65.0, &song.format, 12.0, t.weak);
        }

        // Bars or a wave, below the names. The record is beside it already.
        let mut show = Rect::from_min_max(
            pos2(x, inner.top() + side * 0.72),
            pos2(inner.right(), art.bottom()),
        );
        if show.height() > 40.0 {
            show.min.y = show.max.y - 40.0;
        }
        let kind = if self.set.visual == "Wave" {
            "Wave"
        } else {
            "Bars"
        };
        let view = crate::visual::Show {
            kind,
            sound: &song.track.original,
            pos,
            playing: self.is_playing(),
            cover: None,
            title: "",
            artist: "",
            free: false,
        };
        let mut own = ui.new_child(egui::UiBuilder::new().max_rect(show).id_salt("show"));
        if let Some(crate::visual::Hand::Next) = self.visual.paint(&mut own, show, &view) {
            self.set.visual = if kind == "Bars" { "Wave" } else { "Bars" }.into();
        }

        let mut words = inner;
        words.min.y = art.bottom() + 14.0;
        p.hline(
            words.x_range(),
            art.bottom() + 7.0,
            Stroke::new(1.0, t.weak.gamma_multiply(0.35)),
        );
        // Without room for the queue at the side it shares this place.
        let id = ui.id().with("queue here");
        let mut queue = ui.data(|d| d.get_temp(id)).unwrap_or(false);
        let mut keys = words;
        keys.max.y = keys.min.y + 26.0;
        let lyrics_out = self.popped(Pane::Lyrics);
        let (mut out, mut big) = (None, false);
        let mut k = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(keys)
                .layout(egui::Layout::right_to_left(Align::Center)),
        );
        k.spacing_mut().item_spacing.x = 4.0;
        if !queue && !lyrics_out {
            Self::pop_key(&mut k, &mut out, Pane::Lyrics);
            big = k.key("Full screen").clicked();
            self.sync_key(&mut k);
            self.about_key(&mut k);
        }
        if !queue || wide {
            self.parts_key(&mut k);
        }
        if !wide {
            k.pick(&mut queue, true, "Queue");
            k.pick(&mut queue, false, "Lyrics");
            ui.data_mut(|d| d.insert_temp(id, queue));
        }
        words.min.y = keys.bottom() + 4.0;
        if queue && !wide {
            let mut own = ui.new_child(egui::UiBuilder::new().max_rect(words));
            self.queue_list(&mut own);
        } else if self.trainer.open {
            self.parts_view(ui, words);
        } else if !lyrics_out {
            if self.lyrics.lines.is_empty() {
                let c = words.center();
                p.text(c, Align2::CENTER_CENTER, "No lyrics", small, t.weak);
            } else {
                self.words_view(ui, words, false);
            }
        }
        if big {
            self.show_big(true);
        }
        if let Some(o) = out {
            self.pop_out(o);
        }
    }

    /// Buttons, cue points, equaliser, knobs, and the way to Learn.
    fn controls_row(&mut self, ui: &mut egui::Ui, wide: bool) {
        let gap = ui.spacing().item_spacing.x;
        let margin = if th().simple { 28.0 } else { 14.0 };
        let (last, knobs) = (136.0, 3.0 * 68.0 + 8.0 + margin);
        let rest = ui.available_width() - last - knobs - 2.0 * gap;
        let eq_out = self.popped(Pane::Eq);
        let both = wide && !eq_out;
        let deck = if both { 372.0 + margin } else { rest };
        let area = ui.available_rect_before_wrap();
        let high = area.height();
        let mut x = area.left();
        let mut block = |ui: &mut egui::Ui, w: f32, body: &mut dyn FnMut(&mut egui::Ui)| {
            let r = Rect::from_min_size(pos2(x, area.top()), vec2(w, high));
            x += w + gap;
            let b = egui::UiBuilder::new().max_rect(r).id_salt(x as i32);
            body(&mut ui.new_child(b));
        };
        if both || !self.eq_open || eq_out {
            block(ui, deck, &mut |ui| self.cue_block(ui, !wide && !eq_out));
        }
        if both || self.eq_open && !eq_out {
            let w = if both { rest - deck - gap } else { rest };
            block(ui, w, &mut |ui| self.eq_block(ui, !wide));
        }
        block(ui, knobs, &mut |ui| self.sound_block(ui));
        block(ui, last, &mut |ui| {
            let levels = 58.0;
            let k = Key::new("Learn").fill(shell::learn_colour()).text(26.0);
            let size = vec2(last, high - gap - levels);
            if ui.add(k.min_size(size)).clicked() {
                self.go_way(Way::Learn);
            }
            let (r, _) = ui.allocate_exact_size(vec2(last, levels), Sense::hover());
            self.levels(ui, r);
        });
    }

    /// How loud the left and the right side are at this moment.
    fn levels(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let t = th();
        let p = ui.painter();
        hud::glass(p, rect);
        let song = self.song.as_ref().unwrap();
        let sound = &song.track.original;
        let from = (self.position_secs() * sound.sample_rate as f64) as isize;
        let inner = rect.shrink2(vec2(14.0, 14.0));
        let tall = ((inner.height() - 24.0) * 0.5).clamp(8.0, 18.0);
        for (k, name) in ["L", "R"].into_iter().enumerate() {
            let side = k.min(sound.num_channels() - 1);
            let level = if self.is_playing() {
                let all = (0..512).map(|i| sound.get(side, from + i * 3).powi(2));
                // From -36 dB to 0, as the ear judges loudness.
                let db = 10.0 * (all.sum::<f32>() / 512.0 * 2.0).max(1e-6).log10();
                (db / 36.0 + 1.0).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let y = inner.center().y + (k as f32 - 0.5) * (tall + 14.0);
            let font = FontId::proportional(11.0);
            let at = pos2(inner.left(), y);
            p.text(at, Align2::LEFT_CENTER, name, font, t.weak);
            let bar = Rect::from_center_size(inner.center(), vec2(inner.width(), tall));
            let bar = bar.with_min_x(inner.left() + 14.0);
            hud::ladder(p, bar.translate(vec2(0.0, y - inner.center().y)), level);
        }
    }

    fn cue_block(&mut self, ui: &mut egui::Ui, swap: bool) {
        let mut out = None;
        let mut eq = false;
        section(
            ui,
            "Deck",
            |ui| {
                Self::pop_key(ui, &mut out, Pane::Song);
                if swap {
                    eq = ui.key("Equaliser").clicked();
                }
            },
            |ui| {
                ui.set_height(122.0);
                ui.spacing_mut().item_spacing = vec2(4.0, 5.0);
                ui.horizontal(|ui| {
                    self.transport(ui, 54.0);
                    ui.add_space(6.0);
                    ui.spacing_mut().item_spacing.x = 4.0;
                    self.order_keys(ui, vec2(40.0, 40.0));
                    self.loop_keys(ui);
                });
                self.cues(ui);
            },
        );
        if eq {
            self.eq_open = true;
        }
        if let Some(p) = out {
            self.pop_out(p);
        }
    }

    /// Slowly to full speed, and the loop half or twice as long.
    fn loop_keys(&mut self, ui: &mut egui::Ui) {
        let size = vec2(46.0, 19.0);
        if ui.available_width() < 58.0 + size.x + 4.0 {
            return;
        }
        self.build_up_key(ui, vec2(58.0, 40.0));
        let ends = self.ab[0].zip(self.ab[1]);
        let last = self.song.as_ref().map_or(0.0, |s| s.duration);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.spacing_mut().interact_size.y = size.y;
            ui.spacing_mut().button_padding.x = 2.0;
            for (name, by, tip) in [
                ("Half", 0.5, "A loop half as long"),
                ("Double", 2.0, "A loop twice as long"),
            ] {
                // Shorter than this it is a buzz.
                let to = ends.map(|(a, b)| a + (b - a) * by);
                let to = to.filter(|b| *b <= last && ends.is_some_and(|(a, _)| b - a >= 0.05));
                let key = Key::new(name).text(11.0).min_size(size);
                let r = ui.add_enabled(to.is_some(), key);
                if r.on_hover_text(tip).clicked() {
                    self.set_ab(1, to);
                }
            }
        });
    }

    /// What is being repeated: from A to B, or the line.
    pub(super) fn looped(&self) -> Option<(f64, f64)> {
        match self.ab {
            [Some(a), Some(b)] if !self.loop_line => Some((a, b)),
            _ if self.loop_line => self.selected.and_then(|i| self.sung(i)),
            _ => None,
        }
    }

    /// Slowly at first, and a little faster each time round.
    pub(super) fn build_up_key(&mut self, ui: &mut egui::Ui, size: Vec2) {
        let on = self.climb.is_some();
        let key = Key::new("Build up").on(on).text(11.5).min_size(size);
        // Without a loop it takes the line.
        let line = self
            .selected
            .or_else(|| self.lyrics.line_at(self.position_secs()));
        let line = line.or(Some(0)).filter(|i| self.lyrics.span(*i).is_some());
        let can = self.looped().is_some() || line.is_some();
        let r = ui.add_enabled(can, key);
        let r = r.on_hover_text("The loop, or this line, gets 5% faster each time, up to 100%");
        if r.on_disabled_hover_text("Set a loop first").clicked() {
            self.climb = (!on).then(|| self.position_secs());
            if !on && self.speed > 0.95 {
                self.change_speed(0.6);
            }
            if let (false, None, Some(i)) = (on, self.looped(), line) {
                self.select_line(i, false);
                self.loop_line = true;
                self.play_line(i);
                self.climb = self.lyrics.span(i).map(|s| s.0);
            }
        }
    }

    /// Notices when the loop begins again.
    pub(super) fn tick_climb(&mut self) {
        let Some(last) = self.climb else { return };
        let Some((a, b)) = self.looped() else {
            self.climb = None;
            return;
        };
        if self.practice.is_some() || self.singing.is_some() {
            self.climb = None;
            return;
        }
        let now = self.position_secs();
        self.climb = Some(now);
        // Going back by hand is not a time round.
        let edge = ((b - a) * 0.4).min(1.0);
        if self.is_playing() && last > b - edge && now < a + edge {
            self.change_speed(self.speed + 0.05);
            if self.speed >= 1.0 {
                self.climb = None;
            }
        }
    }

    /// Eight cue points and the loop, in two rows.
    pub(super) fn cues(&mut self, ui: &mut egui::Ui) {
        let own = if ui.available_width() > 420.0 {
            84.0
        } else {
            68.0
        };
        let w = (ui.available_width() - 5.0 * 4.0 - 10.0 - 2.0 * own) * 0.25;
        let size = vec2(w.min(84.0), 29.0);
        ui.spacing_mut().button_padding.x = 2.0;
        for row in 0..2 {
            ui.horizontal(|ui| {
                for i in row * 4..row * 4 + 4 {
                    let (name, tip) = match self.pads[i] {
                        Some(t) => (widgets::fmt_time(t), "Go there. Right-click to clear"),
                        None => (format!("Cue {}", i + 1), "Click to keep this moment"),
                    };
                    let mut k = Key::new(name).text(12.5).min_size(size);
                    if self.pads[i].is_some() {
                        k = k.fill(th().song);
                    }
                    let r = ui.add(k).on_hover_text(tip);
                    if r.clicked() {
                        self.press_pad(i);
                    }
                    if r.secondary_clicked() {
                        self.set_pad(i, None);
                    }
                }
                ui.add_space(6.0);
                let loops: &[usize] = if row == 0 { &[0, 1] } else { &[2, 3] };
                for &k in loops {
                    let (name, on, tip) = [
                        ("Loop in", self.ab[0].is_some(), "The loop begins here"),
                        ("Loop out", self.ab[1].is_some(), "The loop ends here"),
                        ("Loop line", self.loop_line, "Repeat the line being sung"),
                        ("No loop", false, "Play on"),
                    ][k];
                    let any = self.loop_line || self.ab != [None, None];
                    let key = Key::new(name).on(on).text(12.0).min_size(vec2(own, 29.0));
                    if !ui
                        .add_enabled(k < 3 || any, key)
                        .on_hover_text(tip)
                        .clicked()
                    {
                        continue;
                    }
                    match k {
                        0 | 1 => {
                            let now = self.position_secs();
                            self.set_ab(k, Some(now));
                        }
                        2 => {
                            self.loop_line ^= true;
                            self.selected = self.lyrics.line_at(self.position_secs());
                            self.apply_loop();
                        }
                        _ => self.no_loop(),
                    }
                }
            });
        }
    }

    fn eq_block(&mut self, ui: &mut egui::Ui, swap: bool) {
        let mut out = None;
        let mut back = false;
        section(
            ui,
            "Equaliser",
            |ui| {
                Self::pop_key(ui, &mut out, Pane::Eq);
                if swap {
                    back = ui.key("Deck").clicked();
                }
            },
            |ui| self.eq_body(ui, 122.0),
        );
        if back {
            self.eq_open = false;
        }
        if let Some(p) = out {
            self.pop_out(p);
        }
    }

    pub(super) fn singer_tip(&self) -> &'static str {
        if self.song.as_ref().is_some_and(|s| s.centre > 0.9) {
            "Turning the singer off also removes some instruments in this song"
        } else {
            "Turning the singer off leaves a faint echo"
        }
    }

    pub(super) fn sound_block(&mut self, ui: &mut egui::Ui) {
        let quiet_ok = self.song.as_ref().is_some_and(|s| s.karaoke_ok);
        let tip = self.singer_tip();
        let mut singer = self.vocal == VocalMode::Original;
        let fits = self.key_for_voice().filter(|b| *b != self.pitch);
        let mut fit = false;
        let learned = self.tab == Tab::Practice && self.lamps.values().any(|l| l.timing && l.tune);
        let mut leave = self.set.leave_known;
        section(
            ui,
            "Sound",
            |ui| {
                ui.add_enabled_ui(quiet_ok, |ui| {
                    ui.switch(&mut singer, "Singer")
                        .on_hover_text(tip)
                        .on_disabled_hover_text("Mono recording: the singer can't be separated");
                    if learned && singer {
                        ui.switch(&mut leave, "New lines only")
                            .on_hover_text("The singer is silent in lines you have learned");
                    }
                });
                if let Some(best) = fits {
                    let k = ui.key(format!("Fits {}", key_text(best)));
                    fit = k.on_hover_text("The key that suits your range").clicked();
                }
            },
            |ui| {
                ui.set_height(122.0);
                ui.add_space(8.0);
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.horizontal(|ui| self.sound_knobs(ui, 68.0));
            },
        );
        if fit {
            self.change_key(fits.unwrap());
        }
        self.set.leave_known = leave;
        self.set_singer(singer);
    }

    /// The singer sings what you do not know yet and leaves you the rest.
    pub(super) fn leave_known(&mut self) {
        if self.practice.is_some() || self.hearing_take {
            // Those have their own sound, and bring the usual one back.
            self.hushed = false;
            return;
        }
        let leave = self.set.leave_known
            && self.tab == Tab::Practice
            && self.way == Way::Along
            && self.vocal == VocalMode::Original
            && self.song.as_ref().is_some_and(|s| s.karaoke_ok)
            && self
                .lyrics
                .line_at(self.position_secs())
                .and_then(|i| self.lamps.get(&(i as i64)))
                .is_some_and(|l| l.timing && l.tune);
        if leave != self.hushed {
            self.hushed = leave;
            self.send(Command::SetVocal(if leave {
                VocalMode::Karaoke
            } else {
                self.vocal
            }));
        }
    }

    pub(super) fn set_singer(&mut self, on: bool) {
        let to = if on {
            VocalMode::Original
        } else {
            VocalMode::Karaoke
        };
        if self.vocal != to {
            self.vocal = to;
            self.send(Command::SetVocal(to));
        }
    }

    /// Speed, key and volume.
    pub(super) fn sound_knobs(&mut self, ui: &mut egui::Ui, size: f32) {
        let locked = self.singing.is_some() || self.practice.is_some() || self.hearing_take;
        ui.add_enabled_ui(!locked, |ui| {
            let mut v = self.speed * 100.0;
            let shown = format!("{v:.0}%");
            let d = Dial {
                name: "Speed",
                shown: &shown,
                range: (50.0, 125.0),
                from: 100.0,
                step: 5.0,
                home: 100.0,
            };
            if hud::knob(ui, &mut v, &d, size).changed() {
                self.change_speed(v / 100.0);
            }
            let mut k = self.pitch as f64;
            let shown = key_text(self.pitch);
            let d = Dial {
                name: "Key",
                shown: &shown,
                range: (-6.0, 6.0),
                from: 0.0,
                step: 1.0,
                home: 0.0,
            };
            if hud::knob(ui, &mut k, &d, size).changed() {
                self.change_key(k.round() as i32);
            }
        });
        self.volume_knob(ui, size);
    }

    /// The volume where the knobs are, with its name below.
    fn volume_knob(&mut self, ui: &mut egui::Ui, size: f32) {
        let (rect, _) = ui.allocate_exact_size(vec2(size, size + 30.0), Sense::hover());
        let at = Rect::from_min_size(rect.min, Vec2::splat(size));
        self.volume_dial(&mut ui.new_child(egui::UiBuilder::new().max_rect(at)), size);
        let p = ui.painter();
        let small = FontId::proportional(11.0);
        let below = pos2(rect.center().x, rect.top() + size + 2.0);
        let c = Align2::CENTER_TOP;
        p.text(below, c, "Volume", small.clone(), th().weak);
        let shown = format!("{:.0}%", self.set.volume * 100.0);
        p.text(below + vec2(0.0, 14.0), c, shown, small, th().text);
    }

    pub(super) fn volume_dial(&mut self, ui: &mut egui::Ui, size: f32) {
        self.volume_with(ui, |ui, v, d| hud::volume(ui, v, d, size));
    }

    pub(super) fn volume_line(&mut self, ui: &mut egui::Ui, wide: f32) {
        self.volume_with(ui, |ui, v, d| hud::slim(ui, v, d, wide));
    }

    fn volume_with(
        &mut self,
        ui: &mut egui::Ui,
        show: impl FnOnce(&mut egui::Ui, &mut f64, &Dial) -> egui::Response,
    ) {
        let mut v = self.set.volume * 100.0;
        let shown = format!("Volume {v:.0}%");
        let d = Dial {
            name: "Volume",
            shown: &shown,
            range: (0.0, 150.0),
            from: 0.0,
            step: 5.0,
            home: 100.0,
        };
        let r = show(ui, &mut v, &d);
        if r.changed() {
            self.set.volume = v / 100.0;
            self.send(Command::SetVolume(self.set.volume as f32));
        }
        r.on_hover_text(shown);
    }
}

#[cfg(test)]
mod tests {
    use crate::look::Look;
    use corvio_core::audio::engine::{Command, VocalMode};
    use std::path::PathBuf;

    #[test]
    fn the_singer_leaves_only_learned_lines() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};click:Karaoke;wait:0.2", demo.display()));
        let mut at = |line: usize, on: bool| {
            {
                let state = look.app.state_mut();
                let mut app = state.app();
                let l = app.lamps.entry(1).or_default();
                (l.timing, l.tune) = (true, true);
                app.set.leave_known = on;
                app.vocal = VocalMode::Original;
                let t = app.lyrics.lines[line].start.unwrap() + 0.5;
                app.seek_secs(t);
            }
            look.run("wait:0.2");
            look.app.state().app().hushed
        };
        assert!(at(1, true));
        assert!(!at(2, true));
        assert!(!at(1, false));
    }

    #[test]
    fn a_loop_can_be_halved_and_doubled() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};click:Player;wait:0.2", demo.display()));
        {
            let state = look.app.state();
            let mut app = state.app();
            app.set_ab(0, Some(4.0));
            app.set_ab(1, Some(8.0));
        }
        look.run("wait:0.1;click:Half;wait:0.1");
        assert_eq!(look.app.state().app().ab, [Some(4.0), Some(6.0)]);
        look.run("click:Double;wait:0.1;click:Double;wait:0.1;click:Double;wait:0.1;click:Double;wait:0.1");
        // The song ends before a loop of 32 seconds would.
        assert_eq!(look.app.state().app().ab, [Some(4.0), Some(20.0)]);
    }

    #[test]
    fn a_line_in_learn_builds_up_by_itself() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};click:Learn;wait:0.2", demo.display()));
        look.run("click:Recall;wait:0.1;click:Player;wait:0.1;click:Karaoke;click:Learn;wait:0.1");
        look.run("click:Slowly line by line;wait:0.1;click:Build up;wait:0.1");
        let state = look.app.state();
        let app = state.app();
        assert!(!app.set.recall, "Learn begins with singing");
        assert!(app.loop_line && app.climb.is_some());
        assert_eq!((app.selected, app.speed), (Some(1), 0.6));
    }

    #[test]
    fn a_loop_gets_faster_each_time_round() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};click:Player;wait:0.2", demo.display()));
        {
            let state = look.app.state();
            let mut app = state.app();
            app.set_ab(0, Some(4.0));
            app.set_ab(1, Some(5.0));
        }
        look.run("wait:0.1;click:Build up;wait:0.1");
        assert_eq!(look.app.state().app().speed, 0.6);
        let pass = |from: f64, to: f64| {
            let state = look.app.state();
            let mut app = state.app();
            app.climb = Some(from);
            app.seek_secs(to);
            app.send(Command::Play);
            app.tick_climb();
            app.speed
        };
        assert_eq!(pass(4.5, 4.1), 0.6, "moved by hand");
        // The engine begins on a thread of its own, late on a busy computer.
        for _ in 0..200 {
            if look.app.state().app().is_playing() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(pass(4.95, 4.05), 0.65);
        for _ in 0..7 {
            pass(4.95, 4.05);
        }
        let state = look.app.state();
        let app = state.app();
        assert!(app.speed == 1.0 && app.climb.is_none());
    }
}
