//! The Player: cover, song, lyrics, queue and equaliser.

use super::panes::Pane;
use std::time::Instant;

use super::*;
use corvio_core::dsp::eq;

/// The cover, or the song's first letter on a plain square.
pub(super) fn cover(
    p: &egui::Painter,
    at: egui::Rect,
    art: Option<&egui::TextureHandle>,
    title: &str,
) {
    let t = th();
    if !t.simple {
        p.rect_filled(at.expand(1.0), 0.0, t.edge);
    }
    let round = if t.simple { t.corner } else { 0 };
    if let Some(c) = art {
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        let shape = egui::epaint::RectShape::filled(at, round, Color32::WHITE);
        p.add(shape.with_texture(c.id(), uv));
        return;
    }
    p.rect_filled(at, round, theme::shade(t.key, -0.2));
    let first = title.chars().next().unwrap_or(' ').to_uppercase();
    p.text(
        at.center(),
        egui::Align2::CENTER_CENTER,
        first.to_string(),
        egui::FontId::proportional(at.height() * 0.5),
        t.weak,
    );
}

/// A cover with a name and a smaller line below, to click.
pub(super) fn tile(
    ui: &mut egui::Ui,
    art: Option<&egui::TextureHandle>,
    name: &str,
    sub: &str,
    side: f32,
) -> egui::Response {
    let t = th();
    let size = Vec2::new(side, side + 42.0);
    let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
    let kind = egui::WidgetType::Button;
    r.widget_info(|| egui::WidgetInfo::labeled(kind, true, name));
    let at = egui::Rect::from_min_size(rect.min, Vec2::splat(side));
    cover(ui.painter(), at, art, name);
    if r.hovered() || r.has_focus() {
        let line = egui::Stroke::new(2.0, t.song);
        let round = if t.simple { t.corner } else { 0 };
        let inside = egui::StrokeKind::Inside;
        ui.painter().rect_stroke(at, round, line, inside);
    }
    let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let body = egui::TextStyle::Body.resolve(ui.style());
    let small = egui::TextStyle::Small.resolve(ui.style());
    for (y, text, font, color) in [(4.0, name, body, t.text), (22.0, sub, small, t.weak)] {
        let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(side);
        let g = p.layout_job(job);
        p.galley(at.left_bottom() + Vec2::new(0.0, y), g, color);
    }
    r
}

const CURVES: [(&str, [f32; 10]); 4] = [
    ("Flat", [0.0; 10]),
    ("Bass", [5.0, 5.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    (
        "Voice",
        [-4.0, -3.0, -1.0, 0.0, 1.0, 3.0, 4.0, 2.0, 0.0, -1.0],
    ),
    ("Treble", [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 4.0, 5.0, 5.0]),
];

impl App {
    /// To play the song from screens that have no player: a slim plate, and
    /// three round keys that stand out of it.
    pub(super) fn strip(&mut self, ctx: &egui::Context) {
        let t = th();
        let busy = self.practice.is_some() || self.singing.is_some();
        egui::TopBottomPanel::bottom("strip")
            .frame(egui::Frame::new().fill(t.back()))
            .exact_height(62.0)
            .show_separator_line(false)
            .show(ctx, |ui| {
                if busy {
                    ui.disable();
                }
                self.strip_row(ui)
            });
    }

    fn strip_row(&mut self, ui: &mut egui::Ui) {
        const PLAY: f32 = 46.0;
        // Play, and two of its neighbours.
        const KEYS: f32 = PLAY + 2.0 * 36.0 + 2.0 * 5.0;
        const DIAL: f32 = 46.0;
        let all = ui.max_rect();
        let mut plate = all.shrink2(Vec2::new(8.0, 0.0));
        plate.min.y = all.top() + 4.0;
        plate.max.y = all.bottom() - 4.0;
        let line = egui::Stroke::new(1.0, th().weak.gamma_multiply(0.14));
        ui.painter().hline(all.x_range(), all.top() + 0.5, line);
        let part = |r: egui::Rect| {
            let l = egui::Layout::left_to_right(Align::Center);
            egui::UiBuilder::new().max_rect(r).layout(l)
        };
        let keys = egui::Rect::from_min_size(
            egui::pos2(plate.left() + 10.0, plate.center().y - 24.0),
            Vec2::new(KEYS, 48.0),
        );
        self.transport(&mut ui.new_child(part(keys)), PLAY);
        let end = egui::Rect::from_min_size(
            egui::pos2(plate.right() - DIAL - 10.0, plate.center().y - DIAL * 0.5),
            Vec2::splat(DIAL),
        );
        self.volume_dial(&mut ui.new_child(part(end)), DIAL);
        let across = egui::Rect::from_min_max(
            egui::pos2(keys.right() + 12.0, plate.top()),
            egui::pos2(end.left() - 12.0, plate.bottom()),
        );
        let turned = egui::Layout::right_to_left(Align::Center);
        let turned = egui::UiBuilder::new().max_rect(across).layout(turned);
        let glass = across.shrink2(Vec2::new(0.0, 6.0));
        let glass = glass.with_max_x(self.to_song_key(&mut ui.new_child(turned)) - 12.0);
        self.lit_display(ui, glass);
    }

    /// The song in the display: time, its name, what kind of file it is.
    fn lit_display(&mut self, ui: &mut egui::Ui, glass: egui::Rect) {
        let t = th();
        let mut inner = glass.shrink2(Vec2::new(4.0, 3.0));
        let pos = self.position_secs();
        let song = self.song.as_ref().unwrap();
        let duration = song.duration;
        let r = ui.interact(glass, ui.id().with("name"), egui::Sense::click());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Show song"));
        let p = ui.painter().with_clip_rect(glass);
        if let Some(c) = &song.tiny {
            let art = inner.with_max_x(inner.left() + inner.height());
            let all = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
            p.image(c.id(), art, all, Color32::WHITE);
            inner.min.x = art.right() + 14.0;
        }
        let (left, right) = (egui::Align2::LEFT_CENTER, egui::Align2::RIGHT_CENTER);
        let dim = t.weak;
        // As wide as the longest time in the song, so that nothing moves.
        let clock = widgets::fmt_clock(pos);
        let size = egui::FontId::proportional(19.0);
        let room = widgets::fmt_clock(duration.max(pos)).replace(|c: char| c.is_ascii_digit(), "0");
        let room = p.layout_no_wrap(room, size.clone(), dim).size().x;
        p.text(inner.left_center(), left, &clock, size, t.song);

        let from = inner.left() + room + 16.0;
        let wide = ((inner.right() - from) * 0.4).clamp(120.0, 340.0).round();
        let lit = if r.hovered() { t.lit } else { t.text };
        let at = egui::pos2(from, inner.top());
        wall::one_line(&p, at + Vec2::new(0.0, 2.0), wide, &song.title, 14.0, lit);
        let at = egui::pos2(from, inner.bottom() - 18.0);
        wall::one_line(&p, at, wide, &song.artist, 12.0, dim);
        let end = widgets::fmt_clock(duration);
        let end = p.text(
            inner.right_center(),
            right,
            end,
            egui::FontId::proportional(12.0),
            dim,
        );
        let marks = widgets::Marks {
            ab: self.ab,
            pads: &self.pads,
        };
        let middle = inner
            .with_min_x(from + wide + 14.0)
            .with_max_x(end.left() - 12.0);
        if middle.width() > 60.0 {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(middle));
            let moved = widgets::waveform(
                &mut child,
                &song.peaks,
                duration,
                &[],
                None,
                pos,
                middle.height(),
                &marks,
            );
            if let Some(widgets::Move::To(t)) = moved {
                self.seek_secs(t);
            }
        }
        if r.clicked() {
            self.to_song();
        }
    }

    /// Previous, play and next as round keys. `size` is that of play.
    pub(super) fn transport(&mut self, ui: &mut egui::Ui, size: f32) {
        ui.spacing_mut().item_spacing.x = size * 0.11;
        let (side, plain) = ((size * 0.79).round(), theme::shade(th().key, 0.06));
        if crate::hud::round_key(ui, Icon::Back, "Previous song", side, plain).clicked() {
            self.playing.press(Press::Previous);
        }
        let (icon, name) = if self.is_playing() {
            (Icon::Pause, "Pause")
        } else {
            (Icon::Play, "Play")
        };
        if crate::hud::round_key(ui, icon, name, size, th().song).clicked() {
            self.toggle_play();
        }
        if crate::hud::round_key(ui, Icon::Next, "Next song", side, plain).clicked() {
            self.playing.press(Press::Next);
        }
    }

    pub(super) fn show_big(&mut self, on: bool) {
        self.big_lyrics = on;
        let full = egui::ViewportCommand::Fullscreen(on);
        self.ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, full);
    }

    /// The whole screen for the lyrics. The mouse brings up the buttons.
    pub(super) fn big_screen(&mut self, ctx: &egui::Context) {
        let t = th();
        let frame = egui::Frame::new().fill(t.panel);
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            let rect = ui.max_rect();
            let song = self.song.as_ref().unwrap();
            if let (Some(back), true) = (&song.backdrop, self.set.backdrop) {
                let (w, h) = (rect.width(), rect.height());
                let part = Vec2::new(w, h) / w.max(h) * 0.5;
                let middle = egui::pos2(0.5, 0.5);
                let uv = egui::Rect::from_min_max(middle - part, middle + part);
                ui.painter().image(back.id(), rect, uv, Color32::WHITE);
                let dark = t.panel.gamma_multiply(self.set.backdrop_dark as f32);
                ui.painter().rect_filled(rect, 0.0, dark);
            }
            let side = rect.width() * 0.1;
            let words = rect.shrink2(Vec2::new(side, 24.0));
            if self.lyrics.lines.is_empty() {
                let at = rect.center();
                let line = |up: f32, text: &str, size: f32, color| {
                    let font = widgets::lyric_font(size);
                    let align = egui::Align2::CENTER_CENTER;
                    ui.painter()
                        .text(at + Vec2::new(0.0, up), align, text, font, color);
                };
                line(-24.0, &song.title, 48.0, t.text);
                line(28.0, &song.artist, 26.0, t.weak);
            } else {
                self.words_view(ui, words, true);
            }

            let still = ui.input(|i| i.pointer.time_since_last_movement());
            let pointed = ui.input(|i| i.pointer.hover_pos()).is_some();
            if !pointed || still > 2.5 && !ui.input(|i| i.pointer.any_down()) {
                if pointed {
                    ctx.set_cursor_icon(egui::CursorIcon::None);
                }
                return;
            }
            let mut bar = rect;
            bar.min.y = rect.bottom() - 108.0;
            ui.painter().rect_filled(bar, 0.0, t.panel);
            let inside = bar.shrink2(Vec2::new(16.0, 10.0));
            let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(inside));
            self.transport_body(&mut ui);
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_big(false);
        }
        let fps = if self.is_playing() { 15.0 } else { 4.0 };
        ctx.request_repaint_after(Duration::from_secs_f64(1.0 / self.set.fps.min(fps)));
    }

    /// The lyrics, with the line being sung in the middle. Click one to go
    /// there.
    pub(super) fn words_view(&mut self, ui: &mut egui::Ui, rect: egui::Rect, big: bool) {
        let t = th();
        let pos = self.position_secs();
        let now = self.lyrics.line_at(pos);
        let synced = self.lyrics.lines.iter().any(|l| l.start.is_some());
        let size = if big {
            (rect.height() * 0.07).clamp(24.0, 96.0)
        } else {
            (self.set.lyric_size as f32 * 0.85)
                .min(rect.width() * 0.075)
                .clamp(15.0, 44.0)
        };
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        let mut go = None;
        let mut area = egui::ScrollArea::vertical().auto_shrink([false; 2]);
        if synced {
            area = area.scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        }
        let across = if big { Align::Center } else { Align::Min };
        let down = egui::Layout::top_down(across);
        area.show(&mut child, |ui| {
            ui.with_layout(down, |ui| {
                ui.spacing_mut().item_spacing.y = size * 0.45;
                // Room for the first and last line to reach the middle.
                let half = if synced { rect.height() * 0.42 } else { 0.0 };
                ui.add_space(half);
                // The line each place that shows lyrics was last moved to.
                let place = ui.id().with(("listed", big, rect.height() as i32));
                let listed = ui.data(|d| d.get_temp::<Option<usize>>(place)).flatten();
                if now.is_none() {
                    ui.data_mut(|d| d.insert_temp(place, now));
                }
                for (i, l) in self.lyrics.lines.iter().enumerate() {
                    let on = now == Some(i);
                    let color = match (synced, on) {
                        (true, true) => t.song,
                        (true, false) => t.weak,
                        _ => t.text,
                    };
                    let text = RichText::new(&l.text)
                        .font(widgets::lyric_font(size))
                        .color(color);
                    let label = egui::Label::new(text).selectable(false);
                    let r = ui.add(label.sense(egui::Sense::click()));
                    if on && listed != now {
                        ui.data_mut(|d| d.insert_temp(place, now));
                        r.scroll_to_me(Some(Align::Center));
                    }
                    if r.clicked() {
                        go = l.start;
                    }
                }
                ui.add_space(half);
            })
        });
        if let Some(at) = go {
            self.seek_secs(at);
        }
    }

    /// Title and "artist, time" of a file.
    pub(super) fn name_of(&self, path: &Path) -> (String, String) {
        match self.by_path.get(path).map(|i| &self.index.tracks[*i]) {
            Some(t) => (
                t.title.clone(),
                format!("{}   {}", t.artist, fmt_time(t.duration)),
            ),
            None => {
                let (artist, title) = guess_from_filename(path);
                (title, artist)
            }
        }
    }

    /// This song in the library, and its album if there is more on it.
    pub(super) fn album_now(&self) -> Option<(usize, &library::Album)> {
        let now = *self.by_path.get(&self.song.as_ref()?.path)?;
        let own = |a: &&library::Album| a.tracks.contains(&now) && a.tracks.len() > 1;
        Some((now, self.shelf.albums.iter().find(own)?))
    }

    /// The songs of this album, below the queue.
    pub(super) fn album_view(&mut self, ui: &mut egui::Ui) {
        let Some((now, album)) = self.album_now() else {
            return;
        };
        let (name, tracks) = (album.name.clone(), album.tracks.clone());
        let full = ui.available_height();
        let mut play = None;
        section(
            ui,
            &name,
            |_| {},
            |ui| {
                ui.set_height(full - if th().simple { 52.0 } else { 42.0 });
                egui::ScrollArea::vertical()
                    .id_salt("album")
                    .auto_shrink([false; 2])
                    .show_rows(ui, 22.0, tracks.len(), |ui, rows| {
                        for k in rows {
                            let t = &self.index.tracks[tracks[k]];
                            let long = widgets::fmt_clock(t.duration);
                            if wall::choice(ui, &t.title, &long, tracks[k] == now, None) {
                                play = Some(k);
                            }
                        }
                    });
            },
        );
        if let Some(k) = play {
            self.play_tracks(&tracks, k);
        }
    }

    pub(super) fn queue_view(&mut self, ui: &mut egui::Ui) {
        let full = ui.available_height();
        let len = self.playing.state().queue.list().len();
        let (mut save, mut out) = (false, None);
        section(
            ui,
            "Queue",
            |ui| {
                Self::pop_key(ui, &mut out, Pane::Queue);
                let k = ui.add_enabled(len > 0, Key::new("Save"));
                save = k.on_hover_text("As a playlist").clicked();
            },
            |ui| {
                ui.set_height(full - if th().simple { 52.0 } else { 42.0 });
                self.queue_list(ui);
            },
        );
        if save {
            let s = self.playing.state();
            let list = s.queue.list().iter();
            let paths: Vec<String> = list.map(|p| p.to_string_lossy().into_owned()).collect();
            drop(s);
            self.new_playlist(&paths);
        }
        if let Some(p) = out {
            self.pop_out(p);
        }
    }

    pub(super) fn queue_list(&mut self, ui: &mut egui::Ui) {
        let (len, now) = {
            let s = self.playing.state();
            (s.queue.list().len(), s.queue.now())
        };
        let wish = self.path_list(ui, len, now, |rows| {
            let s = self.playing.state();
            let list = s.queue.list();
            list.get(rows).map(<[_]>::to_vec).unwrap_or_default()
        });
        if let Some((a, b)) = wish.shift {
            self.playing.state().queue.shift(a, b);
        }
        if let Some(i) = wish.remove {
            self.playing.state().queue.remove(i);
        }
        if let Some(i) = wish.play {
            let path = self.playing.state().queue.jump(i).map(Path::to_path_buf);
            if let Some(p) = path {
                self.playing.open(p, true);
            }
        }
    }

    /// The waveform and the buttons, small: for the song's own window and the
    /// full screen.
    pub(super) fn transport_body(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.y = 6.0;
        let (pos, duration) = (self.position_secs(), self.song.as_ref().unwrap().duration);
        self.wave_row(ui, 30.0);
        ui.horizontal(|ui| {
            self.transport(ui, 32.0);
            ui.add_space(4.0);
            ui.spacing_mut().item_spacing.x = 3.0;
            self.order_keys(ui, Vec2::new(32.0, 28.0));
            self.timer_key(ui);
            ui.add_space(8.0);
            well(ui, |ui| {
                ui.set_height(20.0);
                widgets::clock(ui, pos, duration, 15.0);
                ui.label(RichText::new(widgets::fmt_clock(duration)).weak());
            });
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                self.volume_dial(ui, 44.0);
            });
        });
    }

    /// Shuffle and repeat.
    pub(super) fn order_keys(&mut self, ui: &mut egui::Ui, side: Vec2) {
        let shuffle = Key::icon(Icon::Shuffle, "Shuffle").on(self.set.shuffle);
        if ui.add(shuffle.min_size(side)).clicked() {
            self.turn_shuffle();
        }
        let (icon, name) = match self.set.repeat.as_str() {
            "One" => (Icon::RepeatOne, "Repeat song"),
            "All" => (Icon::Repeat, "Repeat all"),
            _ => (Icon::Repeat, "Repeat off"),
        };
        let repeat = Key::icon(icon, name).on(self.set.repeat != "Off");
        if ui.add(repeat.min_size(side)).clicked() {
            self.turn_repeat();
        }
    }

    /// Stop after a while, or after this song.
    pub(super) fn timer_key(&mut self, ui: &mut egui::Ui) {
        let (last, sleep) = {
            let s = self.playing.state();
            (s.last, s.sleep)
        };
        let now = Instant::now();
        let name = match sleep {
            Some((at, _)) => {
                let left = at.saturating_duration_since(now).as_secs().div_ceil(60);
                format!("Timer {left} min")
            }
            None if last => "Timer: this song".into(),
            None => "Timer".into(),
        };
        ui.menu_button(name, |ui| {
            let set = |last, minutes: Option<u64>| {
                let mut s = self.playing.state();
                let volume = self.set.volume as f32;
                s.last = last;
                s.sleep = minutes.map(|m| (now + Duration::from_secs(m * 60), volume));
            };
            if ui
                .selectable_label(!last && sleep.is_none(), "Off")
                .clicked()
            {
                set(false, None);
                ui.close_menu();
            }
            if ui.selectable_label(last, "After this song").clicked() {
                set(true, None);
                ui.close_menu();
            }
            for m in [15, 30, 45, 60, 90] {
                if ui.button(format!("{m} minutes")).clicked() {
                    set(false, Some(m));
                    ui.close_menu();
                }
            }
        });
    }

    pub(super) fn turn_shuffle(&mut self) {
        self.set.shuffle ^= true;
        let on = self.set.shuffle;
        self.playing.state().queue.shuffle(on, seed());
    }

    /// Off, all, one, off.
    pub(super) fn turn_repeat(&mut self) {
        let (to, name) = match self.set.repeat.as_str() {
            "Off" => (Repeat::All, "All"),
            "All" => (Repeat::One, "One"),
            _ => (Repeat::Off, "Off"),
        };
        self.set.repeat = name.into();
        self.playing.state().queue.repeat = to;
    }

    /// Ten faders in `tall` points of height.
    pub(super) fn eq_body(&mut self, ui: &mut egui::Ui, tall: f32) {
        let mut db = self.set.eq().map(f64::from);
        let (before, was_on) = (db, self.set.eq_on);
        ui.scope(|ui| {
            ui.set_height(tall);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(70.0);
                    ui.spacing_mut().item_spacing.y = 8.0;
                    ui.add_space(8.0);
                    let name = if self.set.eq_on { "On" } else { "Off" };
                    ui.switch(&mut self.set.eq_on, name);
                    ui.menu_button("Curves", |ui| {
                        for (name, curve) in CURVES {
                            if ui.button(name).clicked() {
                                db = curve.map(f64::from);
                                ui.close_menu();
                            }
                        }
                    });
                });
                if !self.set.eq_on {
                    ui.set_opacity(0.55);
                }
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(6.0);
                let wide = ui.available_width() / 10.0;
                for (hz, v) in eq::BANDS.into_iter().zip(&mut db) {
                    let name = if hz < 1000.0 {
                        format!("{hz}")
                    } else {
                        format!("{}k", hz / 1000.0)
                    };
                    let shown = match *v {
                        0.0 => String::new(),
                        v => format!("{v:+.1}"),
                    };
                    let most = eq::MOST_DB as f64;
                    let d = crate::hud::Dial {
                        name: &name,
                        shown: &shown,
                        range: (-most, most),
                        step: 0.5,
                        home: 0.0,
                        from: 0.0,
                    };
                    crate::hud::fader(ui, v, &d, Vec2::new(wide, tall));
                }
            });
        });
        if db != before {
            // Moving a fader means wanting to hear it.
            self.set.eq_on = db != [0.0; 10] || self.set.eq_on;
            self.set.eq = db.map(|v| v.to_string()).join(",");
        }
        if db != before || self.set.eq_on != was_on {
            self.send_sound();
        }
    }
}
