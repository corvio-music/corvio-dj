//! What the window shrinks to: the record alone with the song as a line around
//! it, or a display as in a car. Both stay above other windows.

use super::*;
use crate::hud;
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense, Stroke, ViewportCommand};

pub(super) const KINDS: [&str; 3] = ["Disc", "Dash", "Winamp"];
const DISC: Vec2 = vec2(208.0, 208.0);
const DASH: Vec2 = vec2(500.0, 92.0);
/// How far the sides of the dash are below the top of its middle, and where
/// that middle begins and ends.
const STEP: f32 = 24.0;
const MIDDLE: f32 = 122.0;

fn size(kind: &str) -> Vec2 {
    match kind {
        "Disc" => DISC,
        "Winamp" => skin::SIZE,
        _ => DASH,
    }
}

/// The corners of a plain window.
pub(super) fn outside(size: Vec2) -> Vec<Pos2> {
    let Vec2 { x, y } = size;
    vec![pos2(0.0, 0.0), pos2(x, 0.0), pos2(x, y), pos2(0.0, y)]
}

/// The upper edge of the dash, from left to right, this far inside.
fn ridge(by: f32) -> Vec<Pos2> {
    let mut line = Vec::new();
    let round = 24.0;
    for k in 0..=8 {
        let a = std::f32::consts::PI * (1.0 + k as f32 / 16.0);
        let c = pos2(round, STEP + round);
        line.push(c + egui::Vec2::angled(a) * (round - by));
    }
    // Up to the middle in a soft S.
    for k in 0..=14 {
        let f = k as f32 / 14.0;
        let up = f * f * (3.0 - 2.0 * f);
        let x = MIDDLE - 30.0 + 48.0 * f;
        line.push(pos2(x, STEP * (1.0 - up) + by));
    }
    let other: Vec<_> = line.iter().rev().map(|p| pos2(DASH.x - p.x, p.y)).collect();
    line.extend(other);
    line
}

fn outline(kind: &str) -> Vec<Pos2> {
    if kind == "Winamp" {
        return skin::edge();
    }
    if kind == "Disc" {
        let c = (DISC * 0.5).to_pos2();
        let turn = |k: usize| egui::Vec2::angled(k as f32 / 120.0 * std::f32::consts::TAU);
        return (0..120).map(|k| c + turn(k) * (DISC.x * 0.5)).collect();
    }
    let mut line = ridge(0.0);
    let round = 24.0;
    for (x, from) in [(DASH.x - round, 0.0), (round, 0.5)] {
        for k in 0..=8 {
            let a = std::f32::consts::PI * (from + k as f32 / 16.0);
            line.push(pos2(x, DASH.y - round) + egui::Vec2::angled(a) * round);
        }
    }
    line
}

/// The part of a line up to `f` of its length.
fn part(line: &[Pos2], f: f32) -> Vec<Pos2> {
    let long: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = long * f;
    let mut out = vec![line[0]];
    for w in line.windows(2) {
        let d = w[0].distance(w[1]);
        if d >= left {
            out.push(w[0].lerp(w[1], left / d.max(1e-3)));
            break;
        }
        left -= d;
        out.push(w[1]);
    }
    out
}

/// A small dark key on the widget, this large across.
fn key(ui: &mut egui::Ui, c: Pos2, across: f32, icon: Icon, name: &str) -> bool {
    let t = th();
    let r = Rect::from_center_size(c, Vec2::splat(across + 2.0));
    let resp = ui.interact(r, ui.id().with(name), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let near = resp.hovered() || resp.has_focus();
    let p = ui.painter();
    p.circle_filled(
        c,
        across * 0.5,
        Color32::from_black_alpha(if near { 220 } else { 165 }),
    );
    let ink = if near {
        t.song
    } else {
        Color32::from_gray(235)
    };
    crate::controls::symbol(ui, icon, c, across * 0.42, ink);
    resp.clicked()
}

/// The small cross that comes with the mouse and brings the window back.
fn cross(ui: &mut egui::Ui, c: Pos2) -> bool {
    let here = ui.input(|i| i.pointer.hover_pos().is_some());
    here && key(ui, c, 12.0, Icon::Close, "Close")
}

impl App {
    /// Shrink the window to a widget that stays on top, or bring it back.
    pub(super) fn show_mini(&mut self, on: bool) {
        if on == self.mini.is_some() {
            return;
        }
        let was = self.mini.take();
        if on {
            let v = self.ctx.input_for(egui::ViewportId::ROOT, |i| {
                let v = i.viewport();
                (v.inner_rect.map(|r| r.size()), v.maximized)
            });
            self.mini = Some((v.0.unwrap_or(vec2(1200.0, 760.0)), v.1 == Some(true)));
        } else {
            #[cfg(windows)]
            if self.window != 0 {
                crate::shape::whole(self.window);
            }
            self.shaped = None;
        }
        let (large, full) = was.unwrap_or((vec2(1200.0, 760.0), false));
        let tell = |c| {
            self.ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, c);
        };
        let level = if on {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        };
        if on {
            tell(ViewportCommand::Maximized(false));
            tell(ViewportCommand::Decorations(false));
        } else {
            let more = self.zoom(1.0);
            tell(ViewportCommand::Decorations(true));
            tell(ViewportCommand::MinInnerSize(vec2(860.0, 540.0) * more));
            tell(ViewportCommand::InnerSize(large * more));
            tell(ViewportCommand::Maximized(full));
        }
        tell(ViewportCommand::WindowLevel(level));
        if on {
            self.size_mini();
        }
    }

    /// Draw everything this much larger from the next picture on. Sizes sent
    /// to the window before that are still in the old measure: times this.
    fn zoom(&self, to: f32) -> f32 {
        let was = self.ctx.zoom_factor();
        self.ctx.set_zoom_factor(to);
        to / was
    }

    fn size_mini(&mut self) {
        let size = size(&self.set.widget) * self.zoom(self.set.widget_size as f32);
        let root = egui::ViewportId::ROOT;
        for c in [
            ViewportCommand::MinInnerSize(size),
            ViewportCommand::InnerSize(size),
        ] {
            self.ctx.send_viewport_cmd_to(root, c);
        }
        self.shaped = None;
    }

    /// Cut the window once it has its size, and again if the screen it is on
    /// has other dots.
    fn shape_mini(&mut self, ctx: &egui::Context) {
        let dots = ctx.pixels_per_point();
        if self.window == 0 || self.shaped == Some(dots) {
            return;
        }
        #[cfg(windows)]
        {
            let kind = self.set.widget.clone();
            let metal = crate::theme::shade(th().over(th().key), 0.12);
            if crate::shape::cut(self.window, &outline(&kind), size(&kind), dots, metal) {
                self.shaped = Some(dots);
            } else {
                ctx.request_repaint_after(Duration::from_millis(30));
            }
        }
    }

    pub(super) fn mini_bar(&mut self, ctx: &egui::Context) {
        self.shape_mini(ctx);
        let t = th();
        let frame = egui::Frame::new().fill(t.over(t.case));
        let mut to = None;
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            let all = Rect::from_min_size(ui.max_rect().min, size(&self.set.widget));
            let back = ui.interact(all, ui.id().with("move"), Sense::click_and_drag());
            if back.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            if back.double_clicked() {
                to = Some("");
            }
            to = to.or(match self.set.widget.as_str() {
                "Disc" => self.disc_widget(ui, all),
                "Winamp" => self.skin_widget(ui, all),
                _ => self.dash_widget(ui, all),
            });
        });
        match to {
            Some("") => self.show_mini(false),
            Some(kind) => {
                self.set.widget = kind.into();
                self.size_mini();
            }
            None => {}
        }
        let fps = if self.is_playing() {
            self.set.fps.min(30.0)
        } else {
            1.0
        };
        ctx.request_repaint_after(Duration::from_secs_f64(1.0 / fps + 1.0 / 60.0));
    }

    /// The record. A line around it shows how far the song is, and a click
    /// there goes to that moment. The cover in the middle stops and starts.
    /// Gives the widget to change to; "" is the whole window.
    fn disc_widget(&mut self, ui: &mut egui::Ui, all: Rect) -> Option<&'static str> {
        const RING: f32 = 9.0;
        let t = th();
        let p = ui.painter().clone();
        let (c, r) = (all.center(), all.width() * 0.5);
        let grooves = r - RING - 5.0;
        let (playing, pos) = (self.is_playing(), self.position_secs());
        let song = self.song.as_ref().unwrap();
        let duration = song.duration.max(0.1);
        p.circle_filled(c, r, t.over(t.case));
        let show = crate::visual::Show {
            kind: "Record",
            sound: &song.track.original,
            pos,
            playing,
            cover: song.cover.as_ref().map(|c| c.id()),
            title: &song.title,
            artist: &song.artist,
            free: false,
        };
        let disc = Rect::from_center_size(c, Vec2::splat(grooves * 2.0));
        self.visual.paint(ui, disc, &show);
        // It is held to move the window, not to turn the song.
        let hold = ui.interact(disc, ui.id().with("hold"), Sense::click_and_drag());
        if hold.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }

        // On top of the record, so that it gets the mouse first.
        let art = Rect::from_center_size(c, Vec2::splat(grooves * 0.72));
        let middle = ui.interact(art, ui.id().with("cover"), Sense::click_and_drag());
        let name = if playing { "Pause" } else { "Play" };
        middle.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
        if middle.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if middle.hovered() || !playing {
            let icon = if playing { Icon::Pause } else { Icon::Play };
            p.circle_filled(c, 17.0, Color32::from_black_alpha(150));
            crate::controls::symbol(ui, icon, c, 16.0, Color32::WHITE);
        }

        // The song, from the top once around.
        let way = r - RING * 0.5 - 2.5;
        p.circle_stroke(c, way, Stroke::new(3.0, t.well));
        let done = (pos / duration).clamp(0.0, 1.0) as f32;
        let at = |f: f32| c + egui::Vec2::angled((f - 0.25) * std::f32::consts::TAU) * way;
        let n = (done * 160.0).ceil() as usize;
        let arc = (0..=n).map(|k| at((k as f32 / 160.0).min(done))).collect();
        p.line(arc, Stroke::new(3.0, t.song));
        p.circle_filled(at(done), 4.5, t.song);

        let press = ui.input(|i| i.pointer.press_origin());
        let on_ring = |m: Pos2| m.distance(c) > grooves + 1.0;
        let now = ui.input(|i| {
            i.pointer
                .interact_pos()
                .filter(|_| i.pointer.primary_down())
        });
        if let (true, Some(m)) = (press.is_some_and(on_ring), now) {
            let turn = (m - c).angle() / std::f32::consts::TAU + 0.25;
            self.seek_secs(turn.rem_euclid(1.0) as f64 * duration);
        } else if middle.clicked() {
            self.toggle_play();
        }

        if !ui.input(|i| i.pointer.hover_pos().is_some()) {
            return hold.double_clicked().then_some("");
        }
        let out = grooves * 0.70;
        if key(ui, c - vec2(out, 0.0), 24.0, Icon::Back, "Previous song") {
            self.playing.press(Press::Previous);
        }
        if key(ui, c + vec2(out, 0.0), 24.0, Icon::Next, "Next song") {
            self.playing.press(Press::Next);
        }
        let mut to = hold.double_clicked().then_some("");
        if cross(ui, c - Vec2::splat(grooves * 0.62)) {
            to = Some("");
        }
        if key(ui, c + vec2(0.0, out), 24.0, Icon::Small, "Dash") {
            to = Some("Dash");
        }
        to
    }

    /// The display of a car: the song in the raised middle, what is played
    /// with at the sides. The upper edge shows how far the song is.
    fn dash_widget(&mut self, ui: &mut egui::Ui, all: Rect) -> Option<&'static str> {
        let t = th();
        let p = ui.painter().clone();
        let zero = all.min.to_vec2();
        let (light, dark) = (0.10, -0.12);
        let case = t.over(t.panel);
        hud::fade(
            &p,
            all,
            crate::theme::shade(case, light),
            crate::theme::shade(case, dark),
        );
        let edge: Vec<_> = outline("Dash").into_iter().map(|q| q + zero).collect();
        let rim = Stroke::new(1.0, crate::theme::shade(t.over(t.key), 0.2));
        p.add(egui::Shape::closed_line(edge, rim));

        let (playing, pos) = (self.is_playing(), self.position_secs());
        let song = self.song.as_ref().unwrap();
        let duration = song.duration.max(0.1);

        // Glass in the middle, with the colours of the cover behind it.
        let glass = Rect::from_min_max(
            all.min + vec2(MIDDLE + 12.0, 13.0),
            all.max - vec2(MIDDLE + 12.0, 8.0),
        );
        hud::glass(&p, glass);
        let bars = glass
            .shrink2(vec2(10.0, 4.0))
            .with_min_y(glass.bottom() - 17.0);
        let show = crate::visual::Show {
            kind: "Bars",
            sound: &song.track.original,
            pos,
            playing,
            cover: None,
            title: "",
            artist: "",
            free: false,
        };
        self.visual.paint(ui, bars, &show);
        let inner = glass.shrink2(vec2(12.0, 6.0));
        let clock = widgets::fmt_clock(pos);
        let at = pos2(inner.right(), inner.top() + 10.0);
        let c = hud::glow(&p, at, Align2::RIGHT_CENTER, &clock, 19.0, t.song);
        let room = inner.width() - c.width() - 12.0;
        wall::one_line(&p, inner.min, room, &song.title, 14.5, t.lit);
        let sung = self.lyrics.line_at(pos).map(|i| &self.lyrics.lines[i].text);
        let (line, ink) = match sung.filter(|s| !s.trim().is_empty()) {
            Some(line) => (line, t.song),
            None => (&song.artist, t.weak),
        };
        // A long line gets smaller, and then a second row.
        let lay = |size| {
            let font = egui::FontId::proportional(size);
            let mut job = egui::text::LayoutJob::simple(line.clone(), font, ink, inner.width());
            job.wrap.max_rows = 2;
            p.layout_job(job)
        };
        let mut words = lay(10.5);
        if words.rows.len() > 1 {
            words = lay(8.5);
        }
        p.galley(inner.min + vec2(0.0, 20.0), words, ink);

        // The song along the upper edge.
        let way: Vec<_> = ridge(8.0).into_iter().map(|q| q + zero).collect();
        let done = (pos / duration).clamp(0.0, 1.0) as f32;
        p.line(way.clone(), Stroke::new(3.0, t.well));
        let lit = part(&way, done);
        let end = *lit.last().unwrap();
        p.line(lit, Stroke::new(3.0, t.song));
        p.circle_filled(end, 4.0, t.song);
        let on_edge = |m: Pos2| {
            let near = way.windows(2).map(|w| {
                let f = ((m.x - w[0].x) / (w[1].x - w[0].x).max(0.1)).clamp(0.0, 1.0);
                m.distance(w[0].lerp(w[1], f))
            });
            near.fold(f32::MAX, f32::min) < 8.0
        };
        let press = ui.input(|i| i.pointer.press_origin());
        let now = ui.input(|i| {
            i.pointer
                .interact_pos()
                .filter(|_| i.pointer.primary_down())
        });
        if let (true, Some(m)) = (press.is_some_and(on_edge), now) {
            // Nearly as long as it is wide: the slopes are short.
            let f = (m.x - way[0].x) / (way[way.len() - 1].x - way[0].x);
            self.seek_secs(f.clamp(0.0, 1.0) as f64 * duration);
        }

        let y = all.top() + STEP + (DASH.y - STEP) * 0.5 + 3.0;
        let keys = Rect::from_center_size(pos2(all.left() + 14.0 + 54.0, y), vec2(108.0, 40.0));
        let row = egui::Layout::left_to_right(Align::Center);
        let mut own = ui.new_child(egui::UiBuilder::new().max_rect(keys).layout(row));
        self.transport(&mut own, 36.0);

        let x = all.right() - 14.0;
        let dial = Rect::from_center_size(pos2(x - 72.0, y), Vec2::splat(42.0));
        let mut own = ui.new_child(egui::UiBuilder::new().max_rect(dial).layout(row));
        self.volume_dial(&mut own, 42.0);
        let mut to = None;
        if key(ui, pos2(x - 24.0, y), 24.0, Icon::Disc, "Disc") {
            to = Some("Disc");
        }
        if cross(ui, all.min + vec2(29.0, STEP + 16.0)) {
            to = Some("");
        }
        to
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;

    #[test]
    fn the_dash_becomes_a_disc_whose_cover_stops_the_song() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};wait:0.3;click:Player", demo.display()));
        look.run("click:Small window;size:500,92;wait:0.3");
        assert_eq!(look.app.state().app().set.widget, "Dash");
        // The middle of the upper edge is the middle of the song.
        look.run("tap:250,6;wait:0.1");
        let at = |look: &Look| {
            let state = look.app.state();
            let app = state.app();
            app.position_secs() / app.song.as_ref().unwrap().duration
        };
        assert!((at(&look) - 0.5).abs() < 0.06, "{}", at(&look));
        look.run("click:Disc;size:208,208;wait:0.2");
        assert_eq!(look.app.state().app().set.widget, "Disc");
        // A quarter of the way around.
        look.run("tap:202,104;wait:0.1");
        assert!((at(&look) - 0.25).abs() < 0.06, "{}", at(&look));
        if !look.app.state().app().is_playing() {
            look.app.state().app().toggle_play();
        }
        look.run("wait:0.2;tap:104,104;wait:0.2");
        assert!(!look.app.state().app().is_playing());
        // Holding the record moves the window, not the song.
        let before = at(&look);
        look.run("drag:104,40,150,70;wait:0.1");
        assert!((at(&look) - before).abs() < 0.01);
        look.run("click:Close;wait:0.1");
        assert!(look.app.state().app().mini.is_none());
    }

    #[test]
    fn half_of_a_line_ends_in_its_middle() {
        let line = ridge(0.0);
        let end = *part(&line, 0.5).last().unwrap();
        assert!((end.x - DASH.x * 0.5).abs() < 1.0 && end.y < 0.1);
    }
}
