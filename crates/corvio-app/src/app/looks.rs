//! Other ways to show the same things, chosen in Settings: the library as a
//! carousel or as even rows, and the Player as a cover beside its lyrics.

use super::*;
use crate::hud;
use crate::theme::shade;
use crate::visual::mixed;
use egui::{pos2, vec2, Align2, FontId, Pos2, Rect, Sense, Stroke};

pub const LIBRARY: [&str; 3] = ["Wall", "Carousel", "Scroll"];
pub const NAMES: [&str; 2] = ["Titles", "Spines"];
pub const PLAYER: [&str; 2] = ["Record player", "Cover and lyrics"];

/// A name running up its strip like the title of a film: thin capitals set
/// wide apart, and a fine line in the artist's colour.
pub(super) fn title_strip(p: &egui::Painter, r: Rect, name: &str, color: Color32, near: bool) {
    let t = th();
    let ink = if near {
        t.lit
    } else {
        mixed(t.text, t.lit, 0.4)
    };
    let long = r.height() - 26.0;
    let set = |size: f32| {
        let mut job = egui::text::LayoutJob::default();
        let format = egui::TextFormat {
            font_id: FontId::new(size, egui::FontFamily::Name("title".into())),
            color: ink,
            extra_letter_spacing: size * 0.26,
            ..Default::default()
        };
        job.append(&name.to_uppercase(), 0.0, format);
        job.wrap = egui::text::TextWrapping::truncate_at_width(long);
        p.layout_job(job)
    };
    // A long name is set smaller before it is cut.
    let mut g = set(21.0);
    for size in [17.0, 14.0, 12.0] {
        if !g.elided {
            break;
        }
        g = set(size);
    }
    let x = r.right() - 4.0;
    let edge = Stroke::new(if near { 2.0 } else { 1.0 }, color);
    p.vline(x, r.y_range(), edge);
    // A short thick piece where the name begins.
    p.rect_filled(
        Rect::from_min_max(pos2(x - 1.5, r.bottom() - 26.0), pos2(x + 1.5, r.bottom())),
        0.0,
        color,
    );
    let at = pos2(x - 8.0 - g.size().y, r.bottom());
    let text = egui::epaint::TextShape::new(at, g, ink);
    p.add(text.with_angle(-std::f32::consts::FRAC_PI_2));
}

/// A soft wash of colour from the upper left down to the dark.
fn wash(p: &egui::Painter, r: Rect, from: Color32, to: Color32) {
    let mut m = egui::Mesh::default();
    let mid = mixed(from, to, 0.45);
    for (at, c) in [
        (r.left_top(), from),
        (r.right_top(), mid),
        (r.left_bottom(), mid),
        (r.right_bottom(), to),
    ] {
        m.colored_vertex(at, c);
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 2, 3);
    p.add(m);
}

impl App {
    /// The albums as records to leaf through, the chosen one in the middle.
    /// Some((album, play)) when one is opened or played.
    pub(super) fn carousel(&mut self, ui: &mut egui::Ui) -> Option<(usize, bool)> {
        let t = th();
        let n = self.shelf.albums.len();
        let area = ui.available_rect_before_wrap();
        let back = ui.allocate_rect(area, Sense::click_and_drag());
        if n == 0 {
            return None;
        }
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(area));
        ui.set_clip_rect(area.intersect(ui.clip_rect()));
        let side = (area.height() * 0.66).min(area.width() * 0.36).max(80.0);
        let step = side * 0.40;
        let mut to = self.shelf.at.min((n - 1) as f32);
        if back.dragged() {
            to -= back.drag_delta().x / step;
        }
        let over = back.contains_pointer();
        // The arrow keys belong to the song.
        let wheel = ui.input(|i| match over {
            true => i.raw_scroll_delta.x + i.raw_scroll_delta.y,
            false => 0.0,
        });
        if wheel != 0.0 {
            to = to.round() - wheel.signum();
        }
        if !back.dragged() {
            to = to.round();
        }
        to = to.clamp(0.0, (n - 1) as f32);
        self.shelf.at = to;
        let id = ui.id().with("turn");
        let glide = if back.dragged() { 0.0 } else { 0.22 };
        let at = ui.ctx().animate_value_with_time(id, to, glide);

        let mid = pos2(
            area.center().x,
            area.top() + side * 0.5 + area.height() * 0.06,
        );
        let near = |i: usize| (i as f32 - at).abs();
        let reach = (area.width() * 0.5 / step).ceil() as usize + 1;
        let first = (at as usize).saturating_sub(reach);
        let mut shown: Vec<usize> = (first..(at as usize + reach + 1).min(n)).collect();
        // The nearest to the middle lies on top.
        shown.sort_by(|a, b| near(*b).total_cmp(&near(*a)));
        let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
        let mut did = None;
        for i in shown {
            let away = i as f32 - at;
            let turn = away.clamp(-1.0, 1.0);
            let x = away * step + turn * side * 0.42;
            let size = side * (1.0 - 0.24 * turn.abs());
            let r = Rect::from_center_size(mid + vec2(x, 0.0), Vec2::splat(size));
            if r.right() < area.left() || r.left() > area.right() {
                continue;
            }
            let a = &self.shelf.albums[i];
            let song = self.index.tracks[a.tracks[0]].path.clone();
            let color = wall::colour_of(&a.artist);
            let name = a.name.clone();
            let art = self.shelf.covers.get(&song).map(|c| (c.id(), whole));
            // Turned towards the middle, and darker the further out.
            let lean = vec2(-turn * 2.6, 0.0);
            let hit =
                Rect::from_center_size(r.center(), vec2(size * (1.0 - 0.45 * turn.abs()), size));
            let resp = ui.interact(hit, ui.id().with(("record", i)), Sense::click());
            let kind = egui::WidgetType::Button;
            resp.widget_info(|| egui::WidgetInfo::labeled(kind, true, &name));
            let p = ui.painter();
            let shadow = r.translate(vec2(0.0, 6.0)).expand(2.0);
            if turn.abs() < 0.5 {
                p.rect_filled(shadow, 3.0, Color32::from_black_alpha(90));
            }
            let edge = hud::plate(p, r, lean, art.ok_or(shade(color, -0.5)));
            if art.is_none() {
                let font = FontId::proportional((size * 0.09).clamp(11.0, 22.0));
                let ink = shade(color, 0.45);
                let inner = r.shrink(size * 0.1);
                let g = p.layout(name.clone(), font, ink, inner.width());
                if turn.abs() < 0.5 {
                    p.with_clip_rect(inner).galley(inner.min, g, ink);
                }
            }
            if resp.hovered() || resp.has_focus() {
                p.add(egui::Shape::closed_line(edge, Stroke::new(1.5, t.lit)));
            }
            if resp.clicked() {
                if near(i) < 0.5 {
                    did = Some((i, false));
                } else {
                    self.shelf.at = i as f32;
                }
            }
            if resp.double_clicked() {
                did = Some((i, true));
            }
        }
        let a = &self.shelf.albums[at.round() as usize];
        let year = self.index.tracks[a.tracks[0]].year;
        let p = ui.painter();
        let y = mid.y + side * 0.5 + 24.0;
        let c = Align2::CENTER_CENTER;
        let font = FontId::proportional(20.0);
        p.text(pos2(mid.x, y), c, &a.name, font, t.lit);
        let by = match year {
            0 => a.artist.clone(),
            y => format!("{}   {y}", a.artist),
        };
        p.text(
            pos2(mid.x, y + 24.0),
            c,
            by,
            FontId::proportional(14.0),
            t.weak,
        );
        did
    }

    /// The cover at the left, the lyrics at the right, one slim bar below.
    pub(super) fn cover_screen(&mut self, ctx: &egui::Context) {
        let t = th();
        let song = self.song.as_ref().unwrap();
        let tint = song.tint.unwrap_or(t.panel);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(t.panel))
            .show(ctx, |ui| {
                let all = ui.max_rect();
                let (from, to) = if t.is_light() {
                    (mixed(t.panel, tint, 0.35), t.panel)
                } else {
                    (shade(tint, -0.35), shade(tint, -0.78))
                };
                wash(ui.painter(), all, from, to);
                let bar = all.with_min_y(all.bottom() - 78.0);
                let line = Stroke::new(1.0, t.lit.gamma_multiply(0.10));
                let dark = Color32::from_black_alpha(if t.is_light() { 14 } else { 60 });
                ui.painter().rect_filled(bar, 0.0, dark);
                ui.painter().hline(bar.x_range(), bar.top(), line);
                let top = all.with_max_y(bar.top());

                let side = (top.height() - 96.0).min(top.width() * 0.40).max(120.0);
                let art = Rect::from_min_size(
                    pos2(top.left() + top.width() * 0.06, top.center().y - side * 0.5),
                    Vec2::splat(side),
                );
                let song = self.song.as_ref().unwrap();
                let p = ui.painter();
                for k in 1..=6 {
                    let r = art.translate(vec2(0.0, 10.0)).expand(k as f32 * 3.0);
                    p.rect_filled(r, 10.0, Color32::from_black_alpha(14));
                }
                match &song.large {
                    Some(l) => {
                        let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
                        let s = egui::epaint::RectShape::filled(art, 4.0, Color32::WHITE);
                        p.add(s.with_texture(l.id(), whole));
                    }
                    None => player::cover(p, art, None, &song.title),
                }
                let left = art.right() + top.width() * 0.07;
                let words = Rect::from_min_max(
                    pos2(left, top.top()),
                    pos2(all.right() - 32.0, bar.top() - 8.0),
                );
                if self.lyrics.lines.is_empty() {
                    let at = pos2(left, top.center().y);
                    let (l, small) = (Align2::LEFT_CENTER, FontId::proportional(16.0));
                    p.text(at, l, "No lyrics", small, t.weak);
                } else {
                    self.lit_lyrics(ui, words);
                }
                let keys = Rect::from_min_size(
                    pos2(all.right() - 300.0, top.top() + 10.0),
                    vec2(288.0, 28.0),
                );
                let l = egui::Layout::right_to_left(Align::Center);
                let b = egui::UiBuilder::new().max_rect(keys).layout(l);
                let mut k = ui.new_child(b);
                if k.key("Full screen").clicked() {
                    self.show_big(true);
                }
                self.sync_key(&mut k);
                self.cover_bar(ui, bar);
            });
    }

    /// Large lines from the left; the one being sung is bright.
    fn lit_lyrics(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let t = th();
        let pos = self.position_secs();
        let now = self.line_sung(pos);
        let synced = self.lyrics.is_synced();
        let size = (rect.height() * 0.045).clamp(17.0, 34.0);
        let mut own = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        let mut go = None;
        egui::ScrollArea::vertical()
            .id_salt("lit lyrics")
            .auto_shrink([false; 2])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(&mut own, |ui| {
                ui.spacing_mut().item_spacing.y = size * 0.85;
                ui.add_space(rect.height() * 0.40);
                let place = ui.id().with("lit");
                let was = ui.data(|d| d.get_temp::<Option<usize>>(place)).flatten();
                for (i, l) in self.lyrics.lines.iter().enumerate() {
                    let on = now == Some(i);
                    let ink = match synced && !on {
                        true => t.text.gamma_multiply(0.42),
                        false => t.lit,
                    };
                    let text = RichText::new(&l.text)
                        .font(widgets::lyric_font(size))
                        .color(ink);
                    let r = ui.add(
                        egui::Label::new(text)
                            .selectable(false)
                            .sense(Sense::click()),
                    );
                    if on && was != now {
                        r.scroll_to_me(Some(Align::Center));
                    }
                    if r.clicked() {
                        go = l.start;
                    }
                }
                ui.data_mut(|d| d.insert_temp(place, now));
                ui.add_space(rect.height() * 0.5);
            });
        if let Some(at) = go {
            self.seek_secs(at);
        }
    }

    /// Name at the left, keys over a thin line in the middle, sound right.
    fn cover_bar(&mut self, ui: &mut egui::Ui, bar: Rect) {
        let t = th();
        let song = self.song.as_ref().unwrap();
        let duration = song.duration;
        let third = bar.width() * 0.28;
        let p = ui.painter();
        let at = bar.left_top() + vec2(20.0, 18.0);
        wall::one_line(p, at, third - 30.0, &song.title, 15.0, t.lit);
        let low = at + vec2(0.0, 21.0);
        wall::one_line(p, low, third - 30.0, &song.artist, 12.5, t.weak);

        let mid = Rect::from_min_max(
            pos2(bar.left() + third, bar.top()),
            pos2(bar.right() - third, bar.bottom()),
        );
        let gap = 14.0;
        let sizes = [16.0, 17.0, 26.0, 17.0, 16.0];
        let step = 38.0;
        let icons = [
            (Icon::Shuffle, "Shuffle"),
            (Icon::Back, "Previous song"),
            if self.is_playing() {
                (Icon::Pause, "Pause")
            } else {
                (Icon::Play, "Play")
            },
            (Icon::Next, "Next song"),
            match self.set.repeat.as_str() {
                "One" => (Icon::RepeatOne, "Repeat"),
                _ => (Icon::Repeat, "Repeat"),
            },
        ];
        for (k, ((icon, name), size)) in icons.into_iter().zip(sizes).enumerate() {
            let c = pos2(
                mid.center().x + (k as f32 - 2.0) * (step + gap * 0.5),
                bar.top() + 25.0,
            );
            let r = Rect::from_center_size(c, Vec2::splat(step));
            let resp = ui.interact(r, ui.id().with(("bar", k)), Sense::click());
            let kind = egui::WidgetType::Button;
            resp.widget_info(|| egui::WidgetInfo::labeled(kind, true, name));
            let lit = match k {
                0 => self.set.shuffle,
                4 => self.set.repeat != "Off",
                _ => false,
            };
            let ink = match () {
                _ if resp.hovered() || resp.has_focus() => t.lit,
                _ if lit => t.song,
                _ if k == 2 => t.lit,
                _ => t.text.gamma_multiply(0.75),
            };
            crate::controls::symbol(ui, icon, c, size * 0.8, ink);
            if resp.on_hover_text(name).clicked() {
                match k {
                    0 => self.turn_shuffle(),
                    1 => self.playing.press(Press::Previous),
                    2 => self.toggle_play(),
                    3 => self.playing.press(Press::Next),
                    _ => self.turn_repeat(),
                }
            }
        }
        // Where in the song.
        let y = bar.bottom() - 17.0;
        let line = Rect::from_min_max(
            pos2(mid.left() + 44.0, y - 2.0),
            pos2(mid.right() - 44.0, y + 2.0),
        );
        let r = ui.interact(
            line.expand2(vec2(4.0, 9.0)),
            ui.id().with("seek"),
            Sense::click_and_drag(),
        );
        let pos = self.position_secs();
        let f = (pos / duration.max(0.1)).clamp(0.0, 1.0) as f32;
        let p = ui.painter();
        p.rect_filled(line, 2.0, t.lit.gamma_multiply(0.22));
        let done = line.with_max_x(line.left() + f * line.width());
        p.rect_filled(done, 2.0, t.lit);
        if r.hovered() || r.dragged() {
            p.circle_filled(done.right_center(), 6.0, t.lit);
        }
        let small = FontId::proportional(12.0);
        for (x, a, secs) in [
            (line.left() - 10.0, Align2::RIGHT_CENTER, pos),
            (line.right() + 10.0, Align2::LEFT_CENTER, duration),
        ] {
            p.text(
                pos2(x, y),
                a,
                widgets::fmt_clock(secs),
                small.clone(),
                t.weak,
            );
        }
        if let Some(at) = r.interact_pointer_pos() {
            let f = ((at.x - line.left()) / line.width()).clamp(0.0, 1.0);
            self.seek_secs(f as f64 * duration);
        }
        let right = Rect::from_min_max(pos2(mid.right(), bar.top()), bar.max - vec2(14.0, 0.0));
        let l = egui::Layout::right_to_left(Align::Center);
        let mut r = ui.new_child(egui::UiBuilder::new().max_rect(right).layout(l));
        self.volume_dial(&mut r, 46.0);
        r.add_space(8.0);
        if r.add(Key::new("Learn").glow(shell::learn_colour()))
            .clicked()
        {
            self.go_way(Way::Learn);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::look::Look;

    #[test]
    fn looks_are_chosen_in_settings() {
        let mut look = Look::new();
        look.run(
            "click:Settings;wait:0.2;click:Look;wait:0.2;click:Carousel;click:Cover and lyrics",
        );
        let app = look.app.state_mut().app().set.clone();
        assert_eq!(app.library_look, "Carousel");
        assert_eq!(app.player_look, "Cover and lyrics");
        // With nothing in it the carousel is empty, and does not fall over.
        look.run("click:Library;wait:0.1");
        let demo = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../demo/Corvio Demo - Line by Line.wav"
        );
        look.run(&format!("open:{demo};click:Player;wait:0.5;click:Repeat"));
        assert!(look.shows("Pause") && look.shows("Slowly line by line"));
        assert_eq!(look.app.state_mut().app().set.repeat, "All");
    }
}
