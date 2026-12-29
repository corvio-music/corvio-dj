//! The bar at the top, going from one screen to another and back, and the
//! small bar the window can shrink to.

use super::*;
use crate::hud;
use egui::{vec2, ViewportCommand};

/// Where someone was when they went to another screen, to go on from there.
pub(super) struct Left {
    way: Way,
    song: PathBuf,
    pos: f64,
    /// A recording or an exercise was going on.
    going: bool,
}

/// A screen, as far as Back is concerned.
#[derive(Clone)]
pub(super) struct Place {
    tab: Tab,
    way: Way,
    recall: bool,
    view: library::View,
    page: Option<library::Page>,
}

/// The three places of Corvio. The rest of its screens are pages of them.
#[derive(Clone, Copy, PartialEq)]
enum Home {
    Learn,
    Library,
    Player,
}

/// A screen: the tab, and for `Tab::Practice` which of its two.
pub(super) type Leaf = (Tab, Way);

impl Home {
    fn first(self) -> Leaf {
        match self {
            Home::Learn => (Tab::Practice, Way::Learn),
            Home::Library => (Tab::Library, Way::Learn),
            Home::Player => (Tab::Player, Way::Learn),
        }
    }
}

const TALL: f32 = 44.0;
/// How many steps Back remembers.
const TRAIL: usize = 50;

/// The colour that stands for learning.
pub(super) fn learn_colour() -> Color32 {
    let t = th();
    let hue = |c: Color32| egui::ecolor::HsvaGamma::from(c).h;
    let apart = (hue(t.throat) - hue(t.miss)).abs();
    if apart.min(1.0 - apart) < 0.12 {
        // Stop has this colour already.
        let (h, s, v) = (0.76, 0.48, if t.is_light() { 0.72 } else { 0.98 });
        return egui::ecolor::HsvaGamma { h, s, v, a: 1.0 }.into();
    }
    let by = if t.is_light() { -0.15 } else { 0.38 };
    crate::theme::shade(t.throat, by)
}

impl App {
    fn page(&self) -> Leaf {
        let way = if self.tab == Tab::Practice {
            self.way
        } else {
            Way::Learn
        };
        (self.tab, way)
    }

    /// Which of the three places is open. None: the dub game or Settings.
    fn place(&self) -> Option<Home> {
        match self.page() {
            (Tab::Practice, Way::Along) | (Tab::Player, _) => Some(Home::Player),
            (Tab::Practice | Tab::Words | Tab::Warm, _) => Some(Home::Learn),
            (Tab::Library, _) => Some(Home::Library),
            _ => None,
        }
    }

    pub(super) fn top_bar(&mut self, ctx: &egui::Context) {
        let t = th();
        let frame = egui::Frame::new().fill(t.over(t.case));
        egui::TopBottomPanel::top("top")
            .frame(frame)
            .show(ctx, |ui| {
                // The plate is only as long as the names on it.
                let plate = ui.painter().add(egui::Shape::Noop);
                ui.horizontal(|ui| {
                    ui.set_height(TALL);
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(8.0);
                    let from = ui.cursor().left();
                    let tab = |name, icon, on, color, size| hud::Tab {
                        name,
                        icon,
                        on,
                        color,
                        size,
                        tall: TALL,
                    };
                    self.main_menu(ui);
                    let back = tab("", Some(Icon::Left), false, None, 13.0);
                    let any = !self.trail.is_empty();
                    ui.add_enabled_ui(any, |ui| {
                        if named(hud::tab(ui, &back), "Back").clicked() {
                            self.step_back();
                        }
                    });
                    hud::divider(ui, TALL);
                    let narrow = ui.available_width() < 760.0;
                    let size = if narrow { 13.0 } else { 14.0 };
                    let here = self.place();
                    let mut to = None;
                    for (place, name, color) in [
                        (Home::Learn, "Learn", Some(learn_colour())),
                        (Home::Library, "Library", None),
                        (Home::Player, "Player", None),
                    ] {
                        let k = tab(name, None, here == Some(place), color, size);
                        if hud::tab(ui, &k).clicked() {
                            // A place opens where it was left; from inside,
                            // its name leads to its first page.
                            to = Some(match place {
                                Home::Library => (Tab::Library, Way::Learn),
                                p if here == Some(p) => p.first(),
                                Home::Learn => self.last_learn,
                                Home::Player => self.last_player,
                            });
                        }
                    }
                    let own = egui::Rect::from_x_y_ranges(
                        from..=ui.cursor().left() + 6.0,
                        ui.max_rect().center().y - 15.0..=ui.max_rect().center().y + 15.0,
                    );
                    let round = if t.simple { 15 } else { 8 };
                    let slab = hud::slab(ui.painter(), own, round);
                    ui.painter().set(plate, slab);

                    // The pages of the place someone is in.
                    ui.add_space(if narrow { 10.0 } else { 20.0 });
                    let words = (Tab::Words, Way::Learn);
                    let warm = (Tab::Warm, Way::Learn);
                    let pages: &[_] = match here {
                        Some(Home::Learn) => &[
                            (Home::Learn.first(), "Lines"),
                            (warm, "Warm-up"),
                            (words, "Words"),
                        ],
                        Some(Home::Player) => &[
                            (Home::Player.first(), "Deck"),
                            ((Tab::Practice, Way::Along), "Karaoke"),
                        ],
                        _ => &[],
                    };
                    ui.visuals_mut().button_frame = false;
                    let colour = match here {
                        Some(Home::Learn) => learn_colour(),
                        _ => t.song,
                    };
                    for (page, name) in pages {
                        let on = self.page() == *page;
                        let k = Key::new(*name).on(on).ink(colour).text(size - 0.5);
                        if ui.add(k.min_size(vec2(0.0, 30.0))).clicked() {
                            to = Some(*page);
                        }
                    }
                    match to {
                        Some((Tab::Practice, way)) => self.go_way(way),
                        Some((tab, _)) => self.go_to(tab),
                        None => {}
                    }
                    if self.playing.opening()
                        || self.lyrics_rx.is_some()
                        || self.search_rx.is_some()
                        || self.dict_rx.is_some()
                    {
                        ui.add_space(10.0);
                        ui.spinner();
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let on = self.tab == Tab::Settings;
                        let gear = tab("", Some(Icon::Gear), on, None, 15.0);
                        if named(hud::tab(ui, &gear), "Settings").clicked() {
                            self.go_to(Tab::Settings);
                        }
                        self.face_key(ui);
                        ui.add_space(4.0);
                        let busy = self.singing.is_some() || self.practice.is_some();
                        ui.add_enabled_ui(self.song.is_some() && !busy, |ui| {
                            let small = tab("", Some(Icon::Small), false, None, 15.0);
                            if named(hud::tab(ui, &small), "Small bar").clicked() {
                                self.show_mini(true);
                            }
                        });
                        self.back_key(ui);
                        self.note(ui);
                    });
                });
            });
    }

    /// Back to the singing that was left, and on with it.
    fn back_key(&mut self, ui: &mut egui::Ui) {
        let here = self.song.as_ref().map(|s| &s.path);
        let left = self.left.as_ref().filter(|l| Some(&l.song) == here);
        // In Learn or the Player it is one of the names beside this already.
        let there = |l: &&Left| {
            let home = match l.way {
                Way::Learn => Home::Learn,
                Way::Along => Home::Player,
            };
            self.place() == Some(home)
        };
        let Some(l) = left.filter(|l| !there(l)) else {
            return;
        };
        let name = if l.way == Way::Learn {
            "Learn"
        } else {
            "Karaoke"
        };
        let name = format!("Back to {name}  {}", widgets::fmt_clock(l.pos));
        ui.visuals_mut().button_frame = false;
        let k = Key::new(name).glow(th().song);
        if ui.add(k.min_size(vec2(0.0, 28.0))).clicked() {
            self.go_back();
        }
        ui.add_space(8.0);
    }

    pub(super) fn go_back(&mut self) {
        let Some(l) = self.left.take() else { return };
        self.go_way(l.way);
        self.left = None;
        self.seek_secs(l.pos);
        if l.going && l.way == Way::Learn {
            self.drill_line(self.selected.unwrap_or(0));
        } else if l.going {
            let line = self.lyrics.line_at(l.pos).unwrap_or(0);
            self.sing_on_from(line, l.pos);
        }
    }

    /// Whether this screen is the one shown. What cannot be seen does not
    /// count, such as the page of the Library while in Karaoke.
    fn is_here(&self, p: &Place) -> bool {
        fn page(p: &Option<library::Page>) -> Option<(u8, &str, i64)> {
            p.as_ref().map(library::Page::key)
        }
        self.tab == p.tab
            && match self.tab {
                Tab::Practice => self.way == p.way && self.recalling() == p.recall,
                Tab::Library => {
                    self.shelf.view == p.view && page(&self.shelf.page) == page(&p.page)
                }
                _ => true,
            }
    }

    /// Remember every screen that is left, however it was left.
    pub(super) fn tick_trail(&mut self) {
        match self.place() {
            Some(Home::Learn) => self.last_learn = self.page(),
            Some(Home::Player) => self.last_player = self.page(),
            _ => {}
        }
        if self.here.as_ref().is_some_and(|p| self.is_here(p)) {
            return;
        }
        let now = Place {
            tab: self.tab,
            way: self.way,
            recall: self.recalling(),
            view: self.shelf.view,
            page: self.shelf.page.clone(),
        };
        if let Some(old) = self.here.replace(now) {
            self.trail.push(old);
            if self.trail.len() > TRAIL {
                self.trail.remove(0);
            }
        }
    }

    /// The library was read again: what was opened from it is out of date.
    pub(super) fn forget_pages(&mut self) {
        self.trail.iter_mut().for_each(|p| p.page = None);
    }

    /// To the screen before this one.
    pub(super) fn step_back(&mut self) {
        let Some(p) = self.trail.pop() else { return };
        // Karaoke and Learn also go back to the moment in the song.
        let song = self.song.as_ref().map(|s| &s.path);
        let left = self.left.as_ref();
        let left = left.filter(|l| p.tab == Tab::Practice && l.way == p.way);
        let pos = left.filter(|l| Some(&l.song) == song).map(|l| l.pos);
        if p.tab == Tab::Practice {
            if self.practice.is_some() {
                self.stop_practice();
            }
            self.go_way(p.way);
            self.set.recall = p.recall;
        } else {
            self.go_to(p.tab);
        }
        if let Some(pos) = pos {
            self.left = None;
            self.seek_secs(pos);
        }
        (self.shelf.view, self.shelf.page) = (p.view, p.page.clone());
        if let Some(library::Page::List(id)) = self.shelf.page {
            self.open_playlist(id);
        }
        self.here = Some(p);
    }

    /// Learn this line, and come back to where the song was.
    pub(super) fn drill_here(&mut self, i: usize) {
        self.leave_here();
        self.leave_take();
        self.way = Way::Learn;
        self.drill_line(i);
        if let Some(p) = &mut self.practice {
            p.session.stay(true);
        }
    }

    /// Note where someone is before another screen comes up.
    pub(super) fn leave_here(&mut self) {
        if self.tab != Tab::Practice {
            return;
        }
        let Some(song) = &self.song else { return };
        let going = self.singing.as_ref().is_some_and(|s| s.open_end());
        let sung = self.singing.as_ref().map(|s| s.at);
        let going = going || self.practice.is_some();
        let pos = sung.unwrap_or_else(|| self.position_secs());
        // Passing through Learn on the way to one of its pages is no stop.
        let passing = |l: &Left| l.song == song.path && (l.pos - pos).abs() < 0.5;
        if !going && self.left.as_ref().is_some_and(passing) {
            return;
        }
        self.left = Some(Left {
            way: self.way,
            song: song.path.clone(),
            pos,
            going,
        });
    }

    pub(super) fn go_to(&mut self, tab: Tab) {
        if self.tab == tab {
            return;
        }
        self.leave_here();
        if self.tab == Tab::Warm {
            self.stop_warm();
        }
        self.tab = tab;
        self.stop_singing();
        if self.practice.is_some() {
            self.stop_practice();
        }
        if tab == Tab::Warm {
            self.send(Command::Pause);
        }
        if tab == Tab::Settings {
            self.look_for_devices();
        }
        if matches!(tab, Tab::Words | Tab::Library) {
            self.refresh_review();
        }
    }

    fn main_menu(&mut self, ui: &mut egui::Ui) {
        let quiet = egui::Button::new(RichText::new("Menu").color(Color32::TRANSPARENT));
        let quiet = quiet.frame(false).min_size(vec2(40.0, TALL));
        let r = egui::menu::menu_custom_button(ui, quiet, |ui| {
            ui.set_min_width(220.0);
            self.file_items(ui);
            ui.separator();
            self.lyrics_items(ui);
        });
        let r = r.response;
        let ink = if r.hovered() { th().lit } else { th().text };
        crate::controls::symbol(ui, Icon::Menu, r.rect.center(), 15.0, ink);
    }

    // ---- the small bar -------------------------------------------------------------

    /// Shrink the window to a bar that stays on top, or bring it back.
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
        }
        let (size, full) = was.unwrap_or((vec2(1200.0, 760.0), false));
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
            tell(ViewportCommand::MinInnerSize(vec2(300.0, 44.0)));
            tell(ViewportCommand::Decorations(false));
            tell(ViewportCommand::InnerSize(vec2(430.0, 44.0)));
        } else {
            tell(ViewportCommand::Decorations(true));
            tell(ViewportCommand::MinInnerSize(vec2(860.0, 540.0)));
            tell(ViewportCommand::InnerSize(size));
            tell(ViewportCommand::Maximized(full));
        }
        tell(ViewportCommand::WindowLevel(level));
    }

    /// The song, 44 points high: its sleeve, the record that comes out of it
    /// and turns while it plays, and the line being sung. The keys come with
    /// the mouse. Drag it by any free place; a double-click brings the window
    /// back.
    pub(super) fn mini_bar(&mut self, ctx: &egui::Context) {
        let t = th();
        let frame = egui::Frame::new().fill(t.panel);
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            let all = ui.max_rect();
            let p = ui.painter().clone();
            let rim = egui::Stroke::new(1.0, crate::theme::shade(t.key, 0.2));
            p.rect_stroke(all, 0.0, rim, egui::StrokeKind::Inside);
            let back = ui.interact(all, ui.id().with("move"), egui::Sense::click_and_drag());
            if back.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            let mut large = back.double_clicked();
            let (playing, pos) = (self.is_playing(), self.position_secs());
            let song = self.song.as_ref().unwrap();
            let duration = song.duration;

            // Seen first: the record, half in its sleeve. It turns and stops
            // like the one in the Player, and by hand too.
            let art = egui::Rect::from_min_size(all.min, vec2(44.0, 44.0)).shrink(5.0);
            let out = ctx.animate_bool_with_time(ui.id().with("out"), playing, 0.35);
            let disc = egui::Rect::from_center_size(
                art.center() + vec2(26.0 * out, 0.0),
                egui::Vec2::splat(33.0),
            );
            let mut hand = None;
            if out > 0.0 {
                let show = crate::visual::Show {
                    kind: "Record",
                    sound: &song.track.original,
                    pos,
                    playing,
                    cover: song.tiny.as_ref().map(|c| c.id()),
                    title: "",
                    artist: "",
                    free: self.practice.is_none(),
                };
                hand = self.visual.paint(ui, disc, &show);
            }
            player::cover(&p, art, song.tiny.as_ref(), &song.title);

            let mouse = ui.input(|i| i.pointer.hover_pos().is_some() || i.pointer.any_down());
            let keys = if mouse { 256.0 } else { 58.0 };
            let left = art.right().max(disc.right()) + 9.0;
            let room = (all.right() - keys - left).max(0.0);
            let row = |y: f32, text: &str, size: f32, ink| {
                wall::one_line(&p, egui::pos2(left, all.top() + y), room, text, size, ink)
            };
            row(7.0, &song.title, 12.0, t.lit);
            let sung = self.lyrics.line_at(pos).map(|i| &self.lyrics.lines[i].text);
            match sung.filter(|s| !s.trim().is_empty()) {
                Some(line) => row(22.0, line, 11.0, t.song),
                None => row(22.0, &song.artist, 11.0, t.weak),
            }
            match hand {
                Some(crate::visual::Hand::Next) => self.toggle_play(),
                Some(crate::visual::Hand::Turn(by)) => self.scrub_by(by),
                None => {}
            }

            // Where in the song: the lower edge, thicker under the mouse.
            let line = all.with_min_y(all.bottom() - 5.0);
            let sense = egui::Sense::click_and_drag();
            let r = ui.interact(line, ui.id().with("place"), sense);
            let tall = if r.hovered() || r.dragged() { 4.0 } else { 2.0 };
            let line = line.with_min_y(all.bottom() - tall);
            p.rect_filled(line, 0.0, t.well);
            let f = (pos / duration.max(0.1)).clamp(0.0, 1.0) as f32;
            let done = line.with_max_x(line.left() + f * line.width());
            p.rect_filled(done, 0.0, t.song);
            if let Some(at) = r.interact_pointer_pos() {
                let f = ((at.x - line.left()) / line.width()).clamp(0.0, 1.0);
                self.seek_secs(f as f64 * duration);
            }
            if !mouse {
                let at = all.right_center() - vec2(13.0, 1.0);
                let clock = widgets::fmt_clock(pos);
                hud::glow(&p, at, egui::Align2::RIGHT_CENTER, &clock, 13.0, t.song);
                return;
            }
            let area = all.with_min_x(all.right() - keys).shrink2(vec2(6.0, 0.0));
            let area = area.with_max_y(all.bottom() - 4.0);
            let mut ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(area)
                    .layout(egui::Layout::right_to_left(Align::Center)),
            );
            ui.spacing_mut().item_spacing.x = 8.0;
            let up = hud::Tab {
                name: "",
                icon: Some(Icon::Large),
                on: false,
                color: None,
                size: 12.0,
                tall: 34.0,
            };
            large |= named(hud::tab(&mut ui, &up), "Full window").clicked();
            self.volume_line(&mut ui, 72.0);
            ui.allocate_ui_with_layout(
                vec2(96.0, 32.0),
                egui::Layout::left_to_right(Align::Center),
                |ui| self.transport(ui, 30.0),
            );
            if large {
                self.show_mini(false);
            }
        });
        // At this size the record's rim moves two pixels at a time with 30.
        let fps = if self.is_playing() {
            self.set.fps.min(30.0)
        } else {
            1.0
        };
        ctx.request_repaint_after(Duration::from_secs_f64(1.0 / fps + 1.0 / 60.0));
    }

    /// What just happened, for a few seconds, in what is left of the bar.
    fn note(&mut self, ui: &mut egui::Ui) {
        let now = ui.input(|i| i.time);
        // What to do while tapping stays until the tapping ends.
        if self.noted.0 != self.status || self.word_taps.is_some() {
            self.noted = (self.status.clone(), now);
        }
        // Long ones take longer to read.
        let last = 5.0 + self.status.len() as f64 * 0.05;
        if self.status.is_empty() || now - self.noted.1 > last {
            // So that the same message can come again.
            self.status.clear();
            return;
        }
        let room = ui.available_rect_before_wrap();
        let room = room.shrink2(vec2(12.0, 0.0));
        if room.width() < 90.0 {
            return;
        }
        let font = egui::FontId::proportional(12.5);
        let text = self.status.clone();
        let mut job = egui::text::LayoutJob::simple(text, font, th().text, room.width());
        job.wrap.max_rows = 2;
        job.halign = Align::RIGHT;
        let g = ui.painter().layout_job(job);
        let at = egui::pos2(room.right(), room.center().y - g.size().y * 0.5);
        ui.painter().galley(at, g, th().text);
        ui.interact(room, ui.id().with("note"), egui::Sense::hover())
            .on_hover_text(&self.status);
    }
}

/// A sign needs its name for the tip and for screen readers.
fn named(r: egui::Response, name: &str) -> egui::Response {
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    r.on_hover_text(name)
}

#[cfg(test)]
mod tests {
    use crate::look::Look;
    use std::path::PathBuf;

    #[test]
    fn the_small_bar_sets_the_volume_and_its_record_stops_the_song() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};wait:0.3;click:Player", demo.display()));
        look.run("click:Small bar;size:430,44;wait:0.6");
        let at = |look: &Look, name| look.names(|n| n == name).first().map(|x| x.1);
        let knob = at(&look, "Volume").expect("no volume");
        // The left end of the line, and past it.
        look.run(&format!("tap:{},{};wait:0.1", knob.x - 34.0, knob.y));
        assert_eq!(look.app.state().app().set.volume, 0.0);
        if !look.app.state().app().is_playing() {
            look.app.state().app().toggle_play();
        }
        look.run("wait:0.6;tap:62,22;wait:0.2");
        assert!(!look.app.state().app().is_playing());
        // The record is back in its sleeve, and the keys still work.
        look.run("wait:0.6;click:Full window;wait:0.1");
        assert!(look.app.state().app().mini.is_none());
    }

    #[test]
    fn there_is_a_way_back_from_every_screen() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};wait:0.1", demo.display()));
        let steps = [
            "Player", "Karaoke", "Learn", "Recall", "Tune", "Player", "Deck", "Learn", "Words",
            "Warm-up", "Settings", "Library", "Artists",
        ];
        let shown = |look: &Look| {
            let state = look.app.state();
            let app = state.app();
            app.here.clone().unwrap()
        };
        let mut seen = vec![shown(&look)];
        for s in steps {
            look.run(&format!("click:{s};wait:0.1"));
            seen.push(shown(&look));
        }
        seen.pop();
        for place in seen.iter().rev() {
            look.run("click:Back;wait:0.1");
            assert!(look.app.state().app().is_here(place));
        }
        assert!(look.app.state().app().trail.is_empty());
    }
}
