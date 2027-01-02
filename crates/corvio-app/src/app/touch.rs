//! The decks for fingers, opened by `--touch`: made for a screen of 7 inches,
//! as on a Raspberry Pi. Only what it looks like; what the keys do is in
//! `dj.rs`.
//!
//! egui knows one pointer. The first finger is that pointer, and any other is
//! told of but moves nothing. So the others are followed here, and keys and
//! faders ask for them: Cue can be held with one finger while another plays.
//! Waves, the line of the whole song and the list take the first finger only.

use super::*;

/// The screen is always this wide, and at least this high: everything grows
/// with the screen in place of moving about.
const WIDE: f32 = 800.0;
const HIGH: f32 = 450.0;
/// 9 mm on a screen of 7 inches. No key is smaller, either way.
const KEY: f32 = 47.0;
const GAP: f32 = 4.0;
const HEAD: f32 = 40.0;

struct Finger {
    id: egui::TouchId,
    from: egui::Pos2,
    at: egui::Pos2,
}

#[derive(Default)]
pub(in crate::app) struct Touch {
    /// Started with `--touch`. Without it nothing here is ever used.
    there: bool,
    pub on: bool,
    /// The screen was made larger.
    zoomed: bool,
    songs: bool,
    /// The one egui takes for the mouse.
    first: Option<egui::TouchId>,
    others: Vec<Finger>,
    /// Put down since the last picture; maybe gone again.
    new: Vec<egui::Pos2>,
    /// The pointer already did something since it went down.
    acted: bool,
    /// Cue is held, for each deck.
    cue: [bool; DECKS],
    /// The message shown, and since when.
    note: (String, f64),
    #[cfg(test)]
    keys: Vec<(String, Rect)>,
}

impl Touch {
    /// The same order of things as in egui-winit, or the wrong finger would
    /// count twice.
    fn follow(&mut self, events: &[egui::Event]) {
        use egui::TouchPhase::*;
        self.new.clear();
        for e in events {
            let egui::Event::Touch { id, phase, pos, .. } = e else {
                continue;
            };
            let (id, at) = (*id, *pos);
            match phase {
                Start if self.first.is_none() => self.first = Some(id),
                Start => {
                    self.new.push(at);
                    self.others.push(Finger { id, from: at, at });
                }
                Move => {
                    if let Some(f) = self.others.iter_mut().find(|f| f.id == id) {
                        f.at = at;
                    }
                }
                End | Cancel => {
                    self.others.retain(|f| f.id != id);
                    self.first = self.first.filter(|f| *f != id);
                }
            }
        }
    }

    /// Where another finger is now that was put down in here.
    pub fn other(&self, r: Rect) -> Option<egui::Pos2> {
        let mut all = self.others.iter();
        all.find(|f| r.contains(f.from)).map(|f| f.at)
    }
}

/// Just pressed, and down for as long as it is held.
#[derive(Default, Clone, Copy)]
struct Hit {
    new: bool,
    down: bool,
}

fn music_dir() -> Option<PathBuf> {
    #[cfg(test)]
    return Some(crate::look::data_dir().join("Music"));
    #[cfg(not(test))]
    {
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
        home.map(|h| PathBuf::from(h).join("Music"))
    }
}

/// `n` keys beside each other.
fn split<const N: usize>(r: Rect) -> [Rect; N] {
    let wide = (r.width() - GAP * (N - 1) as f32) / N as f32;
    std::array::from_fn(|k| {
        let at = r.min + vec2(k as f32 * (wide + GAP), 0.0);
        Rect::from_min_size(at, vec2(wide, r.height()))
    })
}

impl App {
    /// Started for a touch screen.
    pub fn touch_start(&mut self) {
        (self.dj.touch.there, self.dj.touch.on) = (true, true);
    }

    #[cfg(test)]
    pub fn touch_there(&self) -> bool {
        self.dj.touch.there
    }

    /// Whether the touch view is what to draw now. Makes the whole screen as
    /// large as it needs, and puts it back.
    pub(in crate::app) fn touch_on(&mut self, ctx: &egui::Context) -> bool {
        if !self.dj.touch.there {
            return false;
        }
        ctx.input(|i| self.dj.touch.follow(&i.raw.events));
        let on = self.dj.touch.on && self.tab == Tab::Dj;
        if on {
            let size = ctx.screen_rect().size();
            let by = (size.x / WIDE).min(size.y / HIGH);
            if by > 0.1 && (by - 1.0).abs() > 0.002 {
                ctx.set_zoom_factor(ctx.zoom_factor() * by);
                ctx.request_repaint();
            }
        } else if self.dj.touch.zoomed {
            ctx.set_zoom_factor(1.0);
        }
        if on != self.dj.touch.zoomed {
            self.dj.touch.zoomed = on;
            // A finger is never quite still: 2 mm are not a pull yet.
            // And egui lets go of a key by itself after 0.8 s, to open a menu:
            // Cue would stop. Not without end, as it waits for that moment.
            let usual = egui::Options::default().input_options;
            let (far, long) = match on {
                true => (10.0, 86_400.0),
                false => (usual.max_click_dist, usual.max_click_duration),
            };
            ctx.options_mut(|o| {
                o.input_options.max_click_dist = far;
                o.input_options.max_click_duration = long;
            });
        }
        on
    }

    /// In the usual view, back to this one.
    pub(super) fn touch_key(&mut self, ui: &mut egui::Ui) {
        if self.dj.touch.there && ui.key("Touch").clicked() {
            self.touch_to(true);
        }
    }

    fn touch_to(&mut self, on: bool) {
        self.dj.touch.on = on;
        let full = egui::ViewportCommand::Fullscreen(on);
        self.ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, full);
    }

    pub(in crate::app) fn touch_view(&mut self, ui: &mut egui::Ui) {
        #[cfg(test)]
        self.dj.touch.keys.clear();
        if ui.input(|i| i.pointer.primary_pressed()) {
            self.dj.touch.acted = false;
        }
        self.dj.touch.cue = [false; DECKS];
        let all = ui.max_rect().shrink(GAP);
        // Most of what a higher screen has more goes to the waves.
        let tall = KEY + (ui.max_rect().height() - HIGH).max(0.0) * 0.1;
        let bar = all.with_min_y(all.bottom() - tall);
        let rest = all.with_max_y(bar.top() - GAP);
        match self.dj.touch.songs {
            true => self.touch_songs(ui, rest, tall),
            false => self.touch_decks(ui, rest, tall),
        }
        self.touch_bar(ui, bar);
        for i in 0..DECKS {
            if !self.dj.touch.cue[i] && self.dj.hands.free() {
                self.let_go_keys(i);
            }
            if !ui.input(|i| i.pointer.any_down()) {
                self.let_go_hand(i);
            }
        }
    }

    /// A key that answers to any finger, as soon as it is touched.
    fn touch_hit(&mut self, ui: &mut egui::Ui, r: Rect, key: Key, on: bool) -> Hit {
        let resp = self.touch_put(ui, r, key, on);
        if !on {
            return Hit::default();
        }
        let t = &mut self.dj.touch;
        let first = resp.is_pointer_button_down_on();
        let pressed = first && ui.input(|i| i.pointer.primary_pressed());
        // Down and up again between two pictures: only the click is seen.
        let quick = resp.clicked() && !t.acted;
        t.acted |= pressed || quick;
        let other = t.other(r).is_some();
        if other {
            let round = th().corner;
            let light = th().lit.gamma_multiply(0.2);
            ui.painter().rect_filled(r, round, light);
        }
        Hit {
            new: pressed || quick || t.new.iter().any(|p| r.contains(*p)),
            down: first || other,
        }
    }

    pub(super) fn touch_put(
        &mut self,
        ui: &mut egui::Ui,
        r: Rect,
        key: Key,
        on: bool,
    ) -> egui::Response {
        #[cfg(test)]
        self.dj.touch.keys.push((key.name().into(), r));
        let mut own = boxed(ui, r, ("key", r.min.x as i32, r.min.y as i32), true);
        own.add_enabled(on, key.min_size(r.size()))
    }

    /// Along the bottom of both pages.
    fn touch_bar(&mut self, ui: &mut egui::Ui, r: Rect) {
        let p = ui.painter().clone();
        let page = r.with_max_x(r.left() + 92.0);
        let leave = r.with_min_x(r.right() - 72.0);
        let songs = self.dj.touch.songs;
        let name = if songs { "Decks" } else { "Songs" };
        if self
            .touch_hit(ui, page, Key::new(name).text(16.0), true)
            .new
        {
            self.dj.touch.songs = !songs;
        }
        // Not at the first touch: a thumb rests here easily.
        let key = Key::new("Leave").text(13.0);
        if self.touch_put(ui, leave, key, true).clicked() {
            self.touch_to(false);
        }
        let cross = Rect::from_x_y_ranges(page.right() + GAP..=leave.left() - GAP, r.y_range());
        p.add(hud::slab(&p, cross, th().corner));
        self.crossfader(ui, cross.shrink2(vec2(10.0, 0.0)));
        #[cfg(test)]
        self.dj.touch.keys.push(("Crossfader".into(), cross));
    }

    fn touch_decks(&mut self, ui: &mut egui::Ui, r: Rect, tall: f32) {
        let low = r.with_min_y(r.bottom() - HEAD - 4.0 * tall - 4.0 * GAP);
        let waves = r.with_max_y(low.top() - GAP);
        let high = (waves.height() - 2.0) * 0.5;
        for i in 0..DECKS {
            let top = waves.top() + i as f32 * (high + 2.0);
            let one = Rect::from_min_size(pos2(r.left(), top), vec2(r.width(), high));
            let lane = one.with_min_y(one.bottom() - same::LANE);
            self.running_wave(ui, one.with_max_y(lane.top() - 1.0), i);
            self.words_lane(ui, lane, i);
        }
        let [a, b] = split(low);
        self.touch_deck(ui, a, tall, 0);
        self.touch_deck(ui, b, tall, 1);
        // Over the waves, as there is no room beside them.
        if let Some(text) = self.touch_note(ui) {
            let r = waves.with_max_y(waves.top() + 28.0);
            ui.painter().rect_filled(r, 0, th().panel);
            let at = r.left_top() + vec2(10.0, 5.0);
            wall::one_line(ui.painter(), at, r.width() - 20.0, &text, 14.0, th().lit);
        }
    }

    fn touch_deck(&mut self, ui: &mut egui::Ui, r: Rect, tall: f32, i: usize) {
        self.deck_head(ui, r.with_max_y(r.top() + HEAD), i);
        let low = r.with_min_y(r.top() + HEAD + GAP);
        // The levels stand beside each other in the middle, as on a mixer.
        const LEVEL: f32 = 54.0;
        let (level, keys) = match i {
            0 => {
                let x = low.right() - LEVEL;
                (low.with_min_x(x), low.with_max_x(x - GAP))
            }
            _ => {
                let x = low.left() + LEVEL;
                (low.with_max_x(x), low.with_min_x(x + GAP))
            }
        };
        self.touch_level(ui, level, i);
        let row = |k: usize| {
            let top = keys.top() + k as f32 * (tall + GAP);
            Rect::from_min_size(pos2(keys.left(), top), vec2(keys.width(), tall))
        };
        self.overview(ui, row(0), i);
        #[cfg(test)]
        self.dj
            .touch
            .keys
            .push((format!("Song {}", NAMES[i]), row(0)));

        let there = self.dj.decks[i].disc.is_some();
        let [cue, play, sync] = split(row(1));
        let hit = self.touch_hit(ui, cue, Key::new("Cue").text(17.0), there);
        if hit.new {
            self.dj_cue(i);
        }
        self.dj.touch.cue[i] = hit.down;
        let plays = self.deck_plays(i) && self.dj.decks[i].held.is_none();
        let (icon, name) = match plays {
            true => (Icon::Pause, "Pause"),
            false => (Icon::Play, "Play"),
        };
        let key = Key::icon(icon, name).ink(colour(i));
        if self.touch_hit(ui, play, key.on(plays), there).new {
            // While Cue is held it goes on, and does not stop.
            match self.dj.decks[i].held.is_some() {
                true => self.dj.decks[i].held = None,
                false => self.dj_play(i),
            }
        }
        let on = self.dj.decks[i].sync;
        if self
            .touch_hit(ui, sync, Key::new("Sync").text(17.0).on(on), there)
            .new
        {
            self.dj_sync(i, !on);
        }

        let beats = self.dj.decks[i].beats;
        let named = match beats < 1.0 {
            true => format!("Loop 1/{:.0}", 1.0 / beats),
            false => format!("Loop {beats:.0}"),
        };
        let on = self.dj.decks[i].around.is_some();
        let [half, all, twice] = split(row(2));
        if self
            .touch_hit(ui, half, Key::new("Half").text(15.0), there)
            .new
        {
            self.loop_beats(i, beats * 0.5);
        }
        if self
            .touch_hit(ui, all, Key::new(named).text(15.0).on(on), there)
            .new
        {
            self.dj_loop_key(i);
        }
        if self
            .touch_hit(ui, twice, Key::new("Double").text(15.0), there)
            .new
        {
            self.loop_beats(i, beats * 2.0);
        }

        for (k, r) in split::<4>(row(3)).into_iter().enumerate() {
            let cue = self.dj.decks[i].disc.as_ref().and_then(|d| d.cues[k]);
            let name = match cue {
                Some(at) => widgets::fmt_clock(at),
                None => format!("{}", k + 1),
            };
            let mut key = Key::new(name).text(16.0);
            if cue.is_some() {
                key = key.fill(wall::hue(k as f32 / 8.0));
            }
            if self.touch_hit(ui, r, key, there).new {
                self.press_cue(i, k);
            }
        }
    }

    fn touch_level(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let p = ui.painter().clone();
        p.add(hud::slab(&p, r, th().corner));
        #[cfg(test)]
        self.dj.touch.keys.push((format!("Level {}", NAMES[i]), r));
        let old = self.dj.decks[i].fader;
        let mut v = old;
        let d = Dial {
            name: "Level",
            shown: "",
            range: (0.0, 100.0),
            step: 1.0,
            home: 0.0,
            from: 0.0,
        };
        let mut own = boxed(ui, r, ("level", i), false);
        let resp = hud::fader(&mut own, &mut v, &d, r.size());
        // Two quick taps would jump to silence.
        if resp.double_clicked() {
            v = old;
        }
        if let Some(at) = self.dj.touch.other(r) {
            let way = r.shrink2(vec2(0.0, 24.0));
            let f = (way.bottom() - at.y) / way.height();
            v = (f.clamp(0.0, 1.0) as f64 * 100.0).round();
        }
        if v != old {
            self.dj.decks[i].fader = v;
            self.send_deck(i);
        }
    }

    /// What just happened, for a few seconds.
    fn touch_note(&mut self, ui: &egui::Ui) -> Option<String> {
        let now = ui.input(|i| i.time);
        if self.dj.touch.note.0 != self.status {
            self.dj.touch.note = (self.status.clone(), now);
        }
        let last = 5.0 + self.status.len() as f64 * 0.05;
        if self.status.is_empty() || now - self.dj.touch.note.1 > last {
            self.status.clear();
            return None;
        }
        Some(self.status.clone())
    }

    fn touch_songs(&mut self, ui: &mut egui::Ui, r: Rect, tall: f32) {
        let top = r.with_max_y(r.top() + tall);
        let list = r.with_min_y(top.bottom() + GAP);
        let mut x = top.left();
        let mut next = |wide: f32| {
            let one = Rect::from_min_size(pos2(x, top.top()), vec2(wide, tall));
            x += wide + GAP;
            one
        };
        let lead = self.lead();
        for (place, name, wide) in [
            (songs::Place::All, "All", 70.0),
            (songs::Place::Fits, "Fits", 70.0),
            (songs::Place::Same, "Same words", 118.0),
        ] {
            let on = self.dj.songs.place == place;
            let key = Key::new(name).text(15.0).on(on);
            if self.touch_hit(ui, next(wide), key, true).new && !on {
                self.dj.songs.place = place;
                self.dj.songs.stale = true;
            }
        }
        // Fits only knows songs whose tempo was found.
        let finds = self.dj.finding.as_ref().map(|f| (f.done, f.all));
        let name = match finds {
            Some((done, all)) => format!("Stop {done}/{all}"),
            None => "Find tempo".into(),
        };
        let some = finds.is_some() || !self.index.tracks.is_empty();
        if self
            .touch_hit(ui, next(118.0), Key::new(name).text(15.0), some)
            .new
        {
            if self.dj.finding.take().is_some() {
                self.dj.songs.stale = true;
            } else {
                self.dj.songs.place = songs::Place::All;
                self.dj.songs.stale = true;
                self.make_list(None);
                self.find_tempos();
            }
        }
        let left = next(0.0).left() + 8.0;
        let text = self.touch_note(ui).unwrap_or_else(|| {
            let n = self.dj.songs.list.len();
            format!("{n} songs")
        });
        let at = pos2(left, top.center().y - 9.0);
        wall::one_line(ui.painter(), at, top.right() - left, &text, 14.0, th().text);

        self.make_list(lead.as_ref());
        ui.painter()
            .rect_filled(list, th().corner.min(6), th().over(th().panel));
        if self.index.tracks.is_empty() {
            let r = Rect::from_center_size(list.center(), vec2(240.0, 60.0));
            let key = Key::new("Add the folder Music").text(16.0);
            if self.touch_put(ui, r, key, true).clicked() {
                match music_dir().filter(|d| d.is_dir()) {
                    Some(d) => self.add_music(&d),
                    None => self.status = "There is no folder Music".into(),
                }
            }
            return;
        }
        let mut own = boxed(ui, list.shrink(GAP), "touch songs", false);
        self.touch_list(&mut own, lead, tall);
    }
}

#[cfg(test)]
#[path = "touch_tests.rs"]
mod tests;
