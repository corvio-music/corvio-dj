//! The bar at the top, and going from one screen to another and back.

use super::*;
use crate::hud;
use egui::vec2;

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

/// The places of the two programs. The rest of the screens are pages of them.
#[derive(Clone, Copy, PartialEq)]
enum Home {
    Learn,
    Library,
    Player,
    Dj,
}

/// A screen: the tab, and for `Tab::Practice` which of its two.
pub(super) type Leaf = (Tab, Way);

impl Home {
    fn first(self) -> Leaf {
        match self {
            Home::Learn => (Tab::Practice, Way::Learn),
            Home::Library => (Tab::Library, Way::Learn),
            Home::Player => (Tab::Player, Way::Learn),
            Home::Dj => (Tab::Dj, Way::Learn),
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
            (Tab::Practice | Tab::Words | Tab::Warm | Tab::Course | Tab::Videos, _) => {
                Some(Home::Learn)
            }
            (Tab::Library, _) => Some(Home::Library),
            (Tab::Dj, _) => Some(Home::Dj),
            _ => None,
        }
    }

    pub(super) fn top_bar(&mut self, ctx: &egui::Context) {
        let t = th();
        let frame = egui::Frame::new().fill(t.over(t.case));
        egui::TopBottomPanel::top("top")
            .frame(frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(TALL);
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(8.0);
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
                    let places: &[_] = if self.dj_only {
                        &[(Home::Dj, "Decks", None), (Home::Library, "Library", None)]
                    } else {
                        &[
                            (Home::Learn, "Learn", Some(learn_colour())),
                            (Home::Library, "Library", None),
                            (Home::Player, "Player", None),
                        ]
                    };
                    for &(place, name, color) in places {
                        let k = tab(name, None, here == Some(place), color, size);
                        if hud::tab(ui, &k).clicked() {
                            // A place opens where it was left; from inside,
                            // its name leads to its first page.
                            to = Some(match place {
                                Home::Library | Home::Dj => place.first(),
                                p if here == Some(p) => p.first(),
                                Home::Learn => self.last_learn,
                                Home::Player => self.last_player,
                            });
                        }
                    }
                    if let Some(leaf) = to {
                        self.open_leaf(leaf);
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
                        let song = self.song.is_some();
                        ui.add_enabled_ui(song && !busy, |ui| {
                            if self.dj_only {
                                return;
                            }
                            let small = tab("", Some(Icon::Small), false, None, 15.0);
                            if named(hud::tab(ui, &small), "Small window").clicked() {
                                self.show_mini(true);
                            }
                        });
                        self.note(ui);
                    });
                });
            });
        self.pages(ctx);
    }

    fn open_leaf(&mut self, (tab, way): Leaf) {
        match tab {
            Tab::Practice => self.go_way(way),
            _ => self.go_to(tab),
        }
    }

    /// The pages of the place someone is in, as the Library has its views.
    fn pages(&mut self, ctx: &egui::Context) {
        let t = th();
        let warm = (Tab::Warm, Way::Learn);
        let words = (Tab::Words, Way::Learn);
        let (pages, colour): (&[_], _) = match self.place() {
            Some(Home::Learn) => (
                &[
                    (Home::Learn.first(), "Lines"),
                    ((Tab::Course, Way::Learn), "Course"),
                    (warm, "Warm-up"),
                    (words, "Words"),
                    ((Tab::Videos, Way::Learn), "Videos"),
                ],
                learn_colour(),
            ),
            Some(Home::Player) => (
                &[
                    (Home::Player.first(), "Listen"),
                    ((Tab::Practice, Way::Along), "Karaoke"),
                ],
                t.song,
            ),
            Some(Home::Dj) => (&[], t.song),
            _ => return,
        };
        let here = self.page();
        let mut to = None;
        egui::TopBottomPanel::top("pages")
            .frame(egui::Frame::new().fill(t.over(t.back())))
            .exact_height(34.0)
            .show_separator_line(false)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(12.0);
                    ui.visuals_mut().button_frame = false;
                    ui.spacing_mut().item_spacing.x = 10.0;
                    for (page, name) in pages {
                        let k = Key::new(*name).on(here == *page).ink(colour);
                        if ui.add(k.text(14.0).min_size(vec2(0.0, 28.0))).clicked() {
                            to = Some(*page);
                        }
                    }
                    if here.0 == Tab::Dj {
                        self.dj_keys(ui);
                    }
                });
            });
        if let Some(leaf) = to {
            self.open_leaf(leaf);
        }
    }

    /// The singing that was left in this song.
    fn left_here(&self) -> Option<&Left> {
        let here = self.song.as_ref().map(|s| &s.path);
        self.left.as_ref().filter(|l| Some(&l.song) == here)
    }

    /// To where the song is playing, with the name of that place. Returns
    /// where the key begins.
    pub(super) fn to_song_key(&mut self, ui: &mut egui::Ui) -> f32 {
        let name = match self.left_here() {
            Some(l) => {
                let place = match l.way {
                    Way::Learn => "Learn",
                    Way::Along => "Karaoke",
                };
                format!("Back to {place}  {}", widgets::fmt_clock(l.pos))
            }
            None => "Open player".into(),
        };
        let r = ui.add(Key::new(name).min_size(vec2(96.0, 30.0)));
        if r.clicked() {
            self.to_song();
        }
        r.rect.left()
    }

    pub(super) fn to_song(&mut self) {
        if self.left_here().is_some() {
            self.go_back();
        } else {
            self.go_to(Tab::Player);
        }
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
        let own = matches!(tab, Tab::Dj | Tab::Library | Tab::Settings);
        if self.tab == tab || self.dj_only && !own {
            return;
        }
        self.leave_here();
        if matches!(self.tab, Tab::Warm | Tab::Course) {
            self.stop_warm();
        }
        self.tab = tab;
        self.stop_singing();
        if self.practice.is_some() {
            self.stop_practice();
        }
        if matches!(tab, Tab::Warm | Tab::Course) {
            self.send(Command::Pause);
        }
        if tab == Tab::Dj {
            self.dj_open();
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
            if !self.dj_only {
                ui.separator();
                self.lyrics_items(ui);
            }
        });
        let r = r.response;
        let ink = if r.hovered() { th().lit } else { th().text };
        crate::controls::symbol(ui, Icon::Menu, r.rect.center(), 15.0, ink);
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
    fn there_is_a_way_back_from_every_screen() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};wait:0.1", demo.display()));
        let steps = [
            "Player", "Karaoke", "Learn", "Recall", "Tune", "Player", "Listen", "Learn", "Words",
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
