//! The Player: a deck with a record to turn by hand, a display, cue points,
//! an equaliser and knobs.

use super::panes::Pane;
use super::*;
use crate::hud::{self, Dial};
use crate::parts::{self, Part};
use crate::theme::shade;
use crate::widgets::Move;
use egui::{pos2, vec2, Align2, FontId, Rect, Sense, Stroke};

/// How high the board below the record and the waveform are.
const CONSOLE: f32 = 122.0;
const WAVE: f32 = 36.0;

/// Beats repeated while a pad is held. The song goes on behind it.
pub(super) struct Roll {
    pad: usize,
    from: f64,
    since: std::time::Instant,
}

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
            let wide = all.width() > 1500.0;
            let wave = if self.popped(Pane::Song) {
                0.0
            } else {
                WAVE + gap
            };
            let mut top = all;
            top.max.y = all.bottom() - CONSOLE - gap - wave;
            // The record, as large as the height allows.
            let side = top.height().min(all.width() * 0.5);
            let plate = top.with_max_x(top.left() + side);
            let mut middle = top.with_min_x(plate.right() + gap);
            let queue = wide && !self.popped(Pane::Queue);
            if queue {
                middle.max.x = top.right() - (all.width() * 0.2).clamp(260.0, 380.0) - gap;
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
                let at = pos2(all.left(), top.bottom() + gap);
                let r = Rect::from_min_size(at, vec2(all.width(), WAVE));
                self.wave_row(&mut place(ui, r, "wave"), WAVE);
            }
            let low = all.with_min_y(all.bottom() - CONSOLE);
            self.console(&mut place(ui, low, "low"), low);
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
        let c = rect.center() + vec2(-rect.width() * 0.04, rect.height() * 0.03);
        let r = rect.width().min(rect.height()) * 0.442;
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
        let hinge = c + vec2(r * 1.0, -r * 0.80);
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
            let bpm = song.beat.map(|b| format!("   {:.0} BPM", 60.0 / b));
            let text = song.format.clone() + &bpm.unwrap_or_default();
            line(65.0, &text, 12.0, t.weak);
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
        k.spacing_mut().item_spacing.x = 0.0;
        k.visuals_mut().button_frame = false;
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

    /// One board: play, pads, loop, equaliser, knobs and levels.
    fn console(&mut self, ui: &mut egui::Ui, all: Rect) {
        const PLAY: f32 = 200.0;
        const KNOBS: f32 = 5.0 * 56.0;
        let t = th();
        let p = ui.painter().clone();
        p.add(hud::slab(&p, all, if t.simple { 18 } else { 8 }));
        let inner = all.shrink2(vec2(16.0, 10.0));
        let part = |ui: &mut egui::Ui, x: f32, wide: f32, name: &str| {
            let r = Rect::from_min_size(pos2(x, inner.top()), vec2(wide, inner.height()));
            ui.new_child(egui::UiBuilder::new().max_rect(r).id_salt(name))
        };
        let split = |x: f32| {
            let line = Stroke::new(1.0, t.weak.gamma_multiply(0.18));
            p.vline(x, inner.y_range().shrink(4.0), line);
        };

        let mut x = inner.left();
        let mut own = part(ui, x, PLAY, "play");
        own.add_space(4.0);
        own.horizontal(|ui| self.transport(ui, 52.0));
        own.add_space(8.0);
        own.horizontal(|ui| {
            ui.visuals_mut().button_frame = false;
            ui.spacing_mut().item_spacing.x = 0.0;
            self.order_keys(ui, vec2(34.0, 24.0));
            self.build_up_key(ui, vec2(66.0, 24.0));
            self.timer_key(ui);
        });
        x += PLAY + 14.0;
        split(x - 7.0);

        let last = inner.right() - 26.0;
        let sound = last - 14.0 - KNOBS;
        split(sound - 9.0);
        self.board(&mut part(ui, x + 4.0, sound - 18.0 - x - 4.0, "board"));
        self.mixer(&mut part(ui, sound, KNOBS, "mixer"));
        let levels = Rect::from_min_max(pos2(last, inner.top()), inner.max);
        self.levels(ui, levels);
    }

    /// What is under the hand: cue points, beats and the loop, or the
    /// equaliser. With enough room, all of them.
    fn board(&mut self, ui: &mut egui::Ui) {
        const HEAD: f32 = 22.0;
        const LOOP: f32 = 132.0;
        let all = ui.max_rect();
        let id = egui::Id::new("deck page");
        let mut page: usize = ui.data(|d| d.get_temp(id)).unwrap_or(0);
        let eq = !self.popped(Pane::Eq);
        let roomy = all.width() > 560.0;
        let both = all.width() > 980.0 && eq;
        let names: &[(usize, &str)] = match (roomy, eq && !both) {
            (true, true) => &[(0, "Pads"), (2, "Equaliser")],
            (true, false) => &[(0, "Pads")],
            (false, true) => &[(0, "Cues"), (1, "Beats"), (2, "Equaliser")],
            (false, false) => &[(0, "Cues"), (1, "Beats")],
        };
        if !names.iter().any(|n| n.0 == page) {
            page = 0;
        }
        let head = all.with_max_y(all.top() + HEAD);
        let row = egui::Layout::left_to_right(Align::Center);
        let mut own = ui.new_child(egui::UiBuilder::new().max_rect(head).layout(row));
        own.visuals_mut().button_frame = false;
        own.spacing_mut().interact_size.y = 20.0;
        own.spacing_mut().button_padding.x = 6.0;
        for (n, name) in names {
            if names.len() == 1 {
                own.label(RichText::new(*name).size(12.0).weak());
            } else if own.add(Key::new(*name).on(page == *n).text(12.0)).clicked() {
                page = *n;
            }
        }
        let mut out = None;
        if page == 2 || both {
            Self::pop_key(&mut own, &mut out, Pane::Eq);
        }
        if page != 2 {
            Self::pop_key(&mut own, &mut out, Pane::Song);
        }
        ui.data_mut(|d| d.insert_temp(id, page));
        let mut rest = all.with_min_y(all.top() + HEAD + 2.0);
        if both {
            let own = rest.with_min_x(rest.right() - 400.0);
            rest.max.x = own.left() - 20.0;
            let tall = all.height();
            let own = own.with_min_y(all.top());
            self.eq_body(
                &mut ui.new_child(egui::UiBuilder::new().max_rect(own)),
                tall,
            );
        }
        if page == 2 {
            self.eq_body(
                &mut ui.new_child(egui::UiBuilder::new().max_rect(rest)),
                rest.height(),
            );
        } else {
            let ends = rest.with_min_x(rest.right() - LOOP);
            rest.max.x = ends.left() - 14.0;
            if roomy {
                let half = (rest.width() - 14.0) * 0.5;
                self.cue_pads(ui, rest.with_max_x(rest.left() + half));
                self.beat_pads(ui, rest.with_min_x(rest.right() - half));
            } else if page == 0 {
                self.cue_pads(ui, rest);
            } else {
                self.beat_pads(ui, rest);
            }
            self.loop_keys(&mut ui.new_child(egui::UiBuilder::new().max_rect(ends)));
        }
        if let Some(o) = out {
            self.pop_out(o);
        }
    }

    /// Eight moments to jump to.
    pub(super) fn cue_pads(&mut self, ui: &mut egui::Ui, all: Rect) {
        for i in 0..8 {
            let (name, tip) = match self.pads[i] {
                Some(t) => (widgets::fmt_time(t), "Go there. Right-click to clear"),
                None => (format!("Cue {}", i + 1), "Click to keep this moment"),
            };
            let color = wall::hue(i as f32 / 8.0);
            let r = pad(ui, all, i, &name, color, self.pads[i].is_some());
            let r = r.on_hover_text(tip);
            if r.clicked() {
                self.press_pad(i);
            }
            if r.secondary_clicked() {
                self.set_pad(i, None);
            }
        }
    }

    /// Above: beats to repeat while held. Below: beats to jump.
    fn beat_pads(&mut self, ui: &mut egui::Ui, all: Rect) {
        let beat = self.song.as_ref().and_then(|s| s.beat).unwrap_or(0.5);
        let busy = self.practice.is_some() || self.singing.is_some();
        let mut held = None;
        ui.add_enabled_ui(!busy, |ui| {
            let rolls = [("1/4", 0.25), ("1/2", 0.5), ("1", 1.0), ("2", 2.0)];
            for (i, (name, beats)) in rolls.into_iter().enumerate() {
                let on = self.roll.as_ref().is_some_and(|r| r.pad == i);
                let r = pad(ui, all, i, name, th().song, on);
                if r.is_pointer_button_down_on() && ui.is_enabled() {
                    held = Some((i, beats * beat));
                }
                r.on_hover_text("Repeats this many beats while held");
            }
            let jumps = [("-4", -4.0), ("-1", -1.0), ("+1", 1.0), ("+4", 4.0)];
            for (i, (name, beats)) in jumps.into_iter().enumerate() {
                let r = pad(ui, all, i + 4, name, th().you, false);
                if r.on_hover_text("Jumps this many beats").clicked() {
                    let end = self.song.as_ref().map_or(0.0, |s| s.duration);
                    let to = self.position_secs() + beats * beat;
                    self.jump(to.clamp(0.0, end), true);
                }
            }
        });
        self.hold_roll(held);
    }

    /// A pad and the seconds it repeats, or none: let go.
    fn hold_roll(&mut self, held: Option<(usize, f64)>) {
        if held.map(|h| h.0) == self.roll.as_ref().map(|r| r.pad) {
            return;
        }
        let old = self.roll.take().map(|r| {
            // Where the song would be without it.
            r.from + r.since.elapsed().as_secs_f64() * self.speed
        });
        let from = old.unwrap_or_else(|| self.position_secs());
        match held {
            Some((pad, secs)) => {
                self.send(Command::PlayRegion(Region {
                    start: self.secs_to_frame(from),
                    end: self.secs_to_frame(from + secs.max(0.05)),
                    mode: RegionMode::Loop,
                }));
                let since = std::time::Instant::now();
                self.roll = Some(Roll { pad, from, since });
            }
            None => {
                self.apply_loop();
                self.seek_secs(from);
            }
        }
    }

    /// The loop: its ends, its length, the line being sung.
    pub(super) fn loop_keys(&mut self, ui: &mut egui::Ui) {
        let size = vec2((ui.available_width() - 4.0) * 0.5, 24.0);
        ui.spacing_mut().item_spacing = Vec2::splat(4.0);
        ui.spacing_mut().interact_size.y = size.y;
        ui.spacing_mut().button_padding.x = 2.0;
        let any = self.loop_line || self.ab != [None, None];
        let ends = self.ab[0].zip(self.ab[1]);
        let last = self.song.as_ref().map_or(0.0, |s| s.duration);
        // Shorter than this it is a buzz.
        let long = |by: f64| {
            let to = ends.map(|(a, b)| a + (b - a) * by);
            to.filter(|b| *b <= last && ends.is_some_and(|(a, _)| b - a >= 0.05))
        };
        let keys = [
            (
                "Loop in",
                self.ab[0].is_some(),
                true,
                "The loop begins here",
            ),
            ("Loop out", self.ab[1].is_some(), true, "The loop ends here"),
            ("Half", false, long(0.5).is_some(), "A loop half as long"),
            ("Double", false, long(2.0).is_some(), "A loop twice as long"),
            (
                "Loop line",
                self.loop_line,
                true,
                "Repeat the line being sung",
            ),
            ("No loop", false, any, "Play on"),
        ];
        let mut did = None;
        for row in 0..3 {
            ui.horizontal(|ui| {
                for k in [row * 2, row * 2 + 1] {
                    let (name, on, can, tip) = keys[k];
                    let key = Key::new(name).on(on).text(11.5).min_size(size);
                    if ui.add_enabled(can, key).on_hover_text(tip).clicked() {
                        did = Some(k);
                    }
                }
            });
        }
        match did {
            Some(k @ (0 | 1)) => self.set_ab(k, Some(self.position_secs())),
            Some(2) => self.set_ab(1, long(0.5)),
            Some(3) => self.set_ab(1, long(2.0)),
            Some(4) => {
                self.loop_line ^= true;
                self.selected = self.lyrics.line_at(self.position_secs());
                self.apply_loop();
            }
            Some(_) => self.no_loop(),
            None => {}
        }
    }

    /// Five knobs in a row, the singer above them.
    fn mixer(&mut self, ui: &mut egui::Ui) {
        const SIZE: f32 = 46.0;
        let quiet_ok = self.song.as_ref().is_some_and(|s| s.can_hush());
        let tip = self.singer_tip();
        let mut singer = self.vocal == VocalMode::Original;
        let fits = self.key_for_voice().filter(|b| *b != self.pitch);
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.horizontal(|ui| {
            ui.set_height(22.0);
            ui.visuals_mut().button_frame = false;
            ui.spacing_mut().interact_size.y = 20.0;
            ui.add_enabled_ui(quiet_ok, |ui| {
                ui.add_space(4.0);
                let r = ui.switch(&mut singer, "Vocals").on_hover_text(tip);
                r.on_disabled_hover_text("Mono recording: the singer can't be separated");
            });
            if let Some(best) = fits {
                let k = ui.add(Key::new(format!("Fits {}", key_text(best))).text(12.0));
                if k.on_hover_text("The key that suits your range").clicked() {
                    self.change_key(best);
                }
            }
        });
        self.set_singer(singer);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.add_space(5.0);
            self.pace_knobs(ui, SIZE);
            let mut v = self.filter * 100.0;
            let shown = match v {
                v if v < 0.0 => format!("Low {:.0}", -v),
                v if v > 0.0 => format!("High {v:.0}"),
                _ => "Off".into(),
            };
            let d = Dial {
                name: "Filter",
                shown: &shown,
                range: (-100.0, 100.0),
                from: 0.0,
                step: 5.0,
                home: 0.0,
            };
            if hud::knob(ui, &mut v, &d, SIZE).changed() {
                self.filter = v / 100.0;
                self.send(Command::Filter(self.filter as f32));
            }
            let mut v = self.echo * 100.0;
            let shown = match v {
                0.0 => "Off".into(),
                v => format!("{v:.0}%"),
            };
            let d = Dial {
                name: "Echo",
                shown: &shown,
                range: (0.0, 100.0),
                from: 0.0,
                step: 5.0,
                home: 0.0,
            };
            if hud::knob(ui, &mut v, &d, SIZE).changed() {
                self.echo = v / 100.0;
                self.send_echo();
            }
            self.volume_knob(ui, SIZE);
        });
    }

    /// The echo comes a beat later, whatever the song's speed.
    pub(super) fn send_echo(&mut self) {
        let beat = self.song.as_ref().and_then(|s| s.beat).unwrap_or(0.5);
        let secs = beat / self.speed.max(0.1);
        self.send(Command::Echo(self.echo as f32 * 0.8, secs as f32));
    }

    /// How loud the left and the right side are at this moment.
    fn levels(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let t = th();
        let p = ui.painter();
        let song = self.song.as_ref().unwrap();
        let sound = &song.track.original;
        let from = (self.position_secs() * sound.sample_rate as f64) as isize;
        const LAMPS: usize = 16;
        let step = rect.height() / LAMPS as f32;
        for k in 0..2 {
            let side = k.min(sound.num_channels() - 1);
            let level = if self.is_playing() {
                let all = (0..512).map(|i| sound.get(side, from + i * 3).powi(2));
                // From -36 dB to 0, as the ear judges loudness.
                let db = 10.0 * (all.sum::<f32>() / 512.0 * 2.0).max(1e-6).log10();
                (db / 36.0 + 1.0).clamp(0.0, 1.0)
            } else {
                0.0
            };
            for i in 0..LAMPS {
                let f = i as f32 / LAMPS as f32;
                let color = match f {
                    f if f > 0.88 => t.miss,
                    f if f > 0.70 => t.song,
                    _ => t.you,
                };
                let color = color.gamma_multiply(if f < level { 1.0 } else { 0.13 });
                let at = pos2(
                    rect.left() + 4.0 + 12.0 * k as f32,
                    rect.bottom() - step * (i + 1) as f32,
                );
                let lamp = Rect::from_min_size(at, vec2(9.0, step - 2.0));
                p.rect_filled(lamp, 1.0, color);
            }
        }
    }

    /// What is being repeated: from A to B, or the line.
    pub(super) fn looped(&self) -> Option<(f64, f64)> {
        match self.ab {
            [Some(a), Some(b)] if !self.loop_line => Some((a, b)),
            _ if self.loop_line => self.selected.and_then(|i| self.sung_from(i)),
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

    pub(super) fn singer_tip(&self) -> String {
        if let Some(at) = self.separating() {
            return format!("Taking out the vocals, {:.0}%", at * 100.0);
        }
        if self
            .song
            .as_ref()
            .is_some_and(|s| s.track.clean.get().is_some())
        {
            return "Clean vocals add-on".into();
        }
        let tip = if self.song.as_ref().is_some_and(|s| s.centre > 0.9) {
            "Turning the vocals off also removes some instruments in this song"
        } else {
            "Turning the vocals off leaves a faint echo"
        };
        tip.into()
    }

    pub(super) fn sound_block(&mut self, ui: &mut egui::Ui) {
        let quiet_ok = self.song.as_ref().is_some_and(|s| s.can_hush());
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
                    ui.switch(&mut singer, "Vocals")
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
            && self.song.as_ref().is_some_and(|s| s.can_hush())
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
        self.pace_knobs(ui, size);
        self.volume_knob(ui, size);
    }

    fn pace_knobs(&mut self, ui: &mut egui::Ui, size: f32) {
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

/// One of eight pads in two rows: rubber with a light under it.
pub(super) fn pad(
    ui: &mut egui::Ui,
    all: Rect,
    i: usize,
    name: &str,
    color: Color32,
    lit: bool,
) -> egui::Response {
    const GAP: f32 = 5.0;
    let t = th();
    let size = (all.size() + Vec2::splat(GAP)) / vec2(4.0, 2.0) - Vec2::splat(GAP);
    let at = vec2((i % 4) as f32, (i / 4) as f32) * (size + Vec2::splat(GAP));
    let r = Rect::from_min_size(all.min + at, size);
    let resp = ui.interact(r, ui.id().with(("pad", name, i)), Sense::click());
    let kind = egui::WidgetType::Button;
    resp.widget_info(|| egui::WidgetInfo::labeled(kind, ui.is_enabled(), name));
    let down = resp.is_pointer_button_down_on();
    let near = resp.hovered() || resp.has_focus();
    let round = if t.simple { 10 } else { 5 };
    let p = ui.painter();
    let light = match (down, lit, near) {
        (true, ..) => 0.85,
        (_, true, true) => 0.55,
        (_, true, _) => 0.42,
        (_, _, true) => 0.16,
        _ => 0.0,
    };
    let rubber = t.over(shade(t.well, if t.simple { 0.06 } else { 0.10 }));
    p.rect_filled(r, round, rubber);
    p.rect_filled(r, round, color.gamma_multiply(light));
    let edge = match light > 0.3 {
        true => color,
        false => t.weak.gamma_multiply(0.22),
    };
    p.rect_stroke(r, round, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let ink = if light > 0.3 { t.lit } else { t.weak };
    let font = FontId::proportional((r.width() * 0.22).clamp(10.0, 12.5));
    p.text(r.center(), Align2::CENTER_CENTER, name, font, ink);
    resp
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
        look.run(&format!(
            "open:{};click:Player;click:Karaoke;wait:0.2",
            demo.display()
        ));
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
    fn a_pad_repeats_beats_and_the_song_goes_on_behind_it() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};click:Player;wait:0.2", demo.display()));
        look.app.state().app().seek_secs(8.0);
        look.run("wait:0.2");
        let from = look.app.state().app().position_secs();
        look.app.state_mut().app().hold_roll(Some((0, 0.25)));
        let since = std::time::Instant::now();
        // The pad is not under the mouse, so the next picture would let go.
        std::thread::sleep(std::time::Duration::from_millis(900));
        {
            let state = look.app.state();
            let app = state.app();
            let at = app.position_secs();
            assert!(at >= from - 0.05 && at < from + 0.35, "{at} from {from}");
        }
        look.app.state_mut().app().hold_roll(None);
        std::thread::sleep(std::time::Duration::from_millis(200));
        let gone = since.elapsed().as_secs_f64();
        let at = look.app.state().app().position_secs();
        assert!((at - from - gone).abs() < 0.25, "{at} after {gone}");
    }

    #[test]
    fn a_line_in_learn_builds_up_by_itself() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};click:Learn;wait:0.2", demo.display()));
        look.run("click:Recall;wait:0.1;click:Player;wait:0.1;click:Player;click:Karaoke;click:Learn;wait:0.1");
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
        for _ in 0..1500 {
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
