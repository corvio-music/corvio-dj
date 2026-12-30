//! The dub game: a few lines of the song, a word to use in each, and a clock.
//! Write your own words, sing them over the backing, get points, hear it.
//! Its recording is not one of the voices in Karaoke.

use super::sing::{free_name, recordings_dir};
use super::voices::Mix;
use super::*;
use crate::hud;
use corvio_core::lyrics::dub;
use corvio_core::practice::take::{self, Take};
use egui::{pos2, vec2, Align2, FontId, Rect, Sense};
use std::time::Instant;

/// Seconds to write in, from the first letter on.
const TIME: f64 = 90.0;

struct Line {
    /// Which line of the lyrics.
    at: usize,
    song: String,
    /// The word that has to be in it.
    give: Option<String>,
    own: String,
    /// Syllables of the song's line.
    want: usize,
    /// Points, once it is sung.
    points: f32,
}

/// The pages of Dub.
#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum Page {
    /// The scenes of films; see `movie.rs`.
    #[default]
    Movie,
    /// The game with a song.
    Song,
    /// Your own words to the whole song.
    Own,
}

#[derive(Default)]
pub(super) struct Round {
    pub page: Page,
    lines: Vec<Line>,
    since: Option<Instant>,
    /// Your words with the song's times, while singing.
    words: Vec<Vec<WordTick>>,
    take: Option<Take>,
    rx: Option<Receiver<(Vec<Option<f32>>, Mix)>>,
    pub mix: Option<Mix>,
    /// The result is loaded in place of the song.
    pub hearing: bool,
    /// Points of this round, and the most there were for this song.
    total: Option<u32>,
    best: Option<u32>,
    saved: bool,
}

impl Round {
    pub fn key(&self) -> i32 {
        self.take.as_ref().map_or(0, |t| t.key)
    }

    fn left(&self) -> f64 {
        let gone = self.since.map_or(0.0, |s| s.elapsed().as_secs_f64());
        (TIME - gone).max(0.0)
    }

    fn sung(&self) -> bool {
        self.take.is_some()
    }

    fn own(&self) -> Vec<(usize, String)> {
        let own = self.lines.iter().filter(|l| !l.own.trim().is_empty());
        own.map(|l| (l.at, l.own.clone())).collect()
    }
}

impl App {
    fn singing_round(&self) -> bool {
        self.singing.as_ref().is_some_and(|s| s.game)
    }

    fn best_name(&self) -> Option<String> {
        Some(format!("dub_game_{}", self.song.as_ref()?.id?))
    }

    fn new_round(&mut self) {
        self.leave_take();
        self.send(Command::Pause);
        let (lang, counts) = self.syllable_counts();
        let lines = &self.lyrics.lines;
        let sung = |i: usize| self.sung(i).filter(|_| has_words(&lines[i].text));
        let sung: Vec<_> = (0..lines.len()).map(sung).collect();
        let all: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
        let turn = (seed() / 1000) as usize;
        let mut picked = dub::round(&sung, turn);
        let old: Vec<usize> = self.round.lines.iter().map(|l| l.at).collect();
        if picked == old {
            picked = dub::round(&sung, turn + 1);
        }
        let make = |(k, at): (usize, usize)| {
            let song = all[at].to_string();
            Line {
                at,
                give: dub::given(&all, &song, lang, &counts, turn / 7 + k * 5),
                own: String::new(),
                want: dub::count(&song, lang, &counts),
                points: 0.0,
                song,
            }
        };
        let lines = picked.into_iter().enumerate().map(make).collect();
        let best = self.best_name().zip(self.store.as_ref());
        let best = best.and_then(|(k, st)| st.setting(&k).ok()??.parse().ok());
        self.round = Round {
            lines,
            best,
            page: self.round.page,
            ..Round::default()
        };
    }

    pub(super) fn tick_round(&mut self) {
        if self.on_movie() {
            return self.tick_movie();
        }
        if self.tab != Tab::Round || self.round.page != Page::Song {
            if self.singing_round() {
                self.stop_singing();
            }
            if self.round.hearing {
                self.leave_take();
            }
            return;
        }
        // Other lyrics, or another song.
        let same = |l: &Line| {
            self.lyrics
                .lines
                .get(l.at)
                .is_some_and(|x| x.text == l.song)
        };
        let there = !self.round.lines.is_empty() && self.round.lines.iter().all(same);
        if !there && self.singing.is_none() && self.lyrics.is_synced() {
            self.new_round();
        }
        let done = self.round.rx.as_ref().and_then(|r| r.try_recv().ok());
        if let Some((tunes, mix)) = done {
            self.round.rx = None;
            self.round.mix = Some(mix);
            self.count_points(&tunes);
        }
    }

    fn count_points(&mut self, tunes: &[Option<f32>]) {
        let (lang, counts) = self.syllable_counts();
        let r = &mut self.round;
        for (l, tune) in r.lines.iter_mut().zip(tunes) {
            let have = dub::count(&l.own, lang, &counts);
            let used = l.give.as_ref().map(|w| dub::uses(&l.own, w));
            l.points = dub::points(have, l.want, used, *tune);
        }
        let sum: f32 = r.lines.iter().map(|l| l.points).sum();
        let total = (sum / r.lines.len().max(1) as f32).round() as u32;
        r.total = Some(total);
        if r.best.is_none_or(|b| total > b) {
            r.best = Some(total);
            if let Some((k, st)) = self.best_name().zip(self.store.as_ref()) {
                if let Err(e) = st.set_setting(&k, &total.to_string()) {
                    self.status = format!("Could not save the points: {e}");
                }
            }
        }
    }

    /// Sing the words, or stop.
    pub(super) fn sing_round(&mut self) {
        if self.on_movie() {
            return self.say_line();
        }
        if self.singing.is_some() {
            return self.stop_singing();
        }
        if self.round.own().is_empty() || self.map.busy() {
            return;
        }
        let r = &self.round.lines;
        let (Some(first), Some(last)) = (r.first(), r.last()) else {
            return;
        };
        let (Some(a), Some(b)) = (self.sung(first.at), self.sung(last.at)) else {
            return;
        };
        let (lang, counts) = self.syllable_counts();
        let words = self.round.lines.iter().map(|l| {
            let old = self.map.unit(l.at, l.at);
            let new = dub::retime(&old, &l.own, lang, &counts);
            if new.is_empty() {
                old
            } else {
                new
            }
        });
        let words = words.collect();
        let start = (a.0 - self.set.run_up.max(2.0) * self.speed).max(0.0);
        if !self.record(start, b.1 + 0.3, self.speed, self.pitch) {
            return;
        }
        if let Some(s) = &mut self.singing {
            s.game = true;
        }
        if self.song.as_ref().is_some_and(|s| s.karaoke_ok) {
            self.send(Command::SetVocal(VocalMode::Karaoke));
        }
        let r = &mut self.round;
        (r.words, r.take, r.mix, r.rx) = (words, None, None, None);
        (r.total, r.saved) = (None, false);
        self.status = "Recording. Use headphones.".into();
    }

    /// The recording is over: score and mix it beside the window.
    pub(super) fn round_sung(&mut self, take: Take) {
        if self.movie.loaded.is_some() {
            return self.line_said(take);
        }
        self.send(Command::SetVocal(self.vocal));
        let Some(song) = &self.song else { return };
        let (track, quiet) = (song.track.clone(), song.karaoke_ok);
        let (notes, tuning) = (self.map.notes.clone(), self.map.tuning);
        let lines = self.round.lines.iter();
        let spans: Vec<_> = lines
            .map(|l| self.sung(l.at).unwrap_or((-1.0, -1.0)))
            .collect();
        let (tx, rx) = channel();
        let (t, ctx) = (take.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let scores = t.score(&t.pitch(tuning), &notes, &spans);
            let tune = |(i, s): (usize, &(f64, f64))| {
                let score = scores.iter().find(|l| l.line == i).map(|l| l.score);
                // Not sung to its end is nothing; no melody is no question.
                score.or((s.1 > t.end + 0.3).then_some(0.0))
            };
            let tunes = spans.iter().enumerate().map(tune).collect();
            let made = quiet.then(|| karaoke::make_karaoke(&track.original).0);
            let mix = Mix {
                track: Arc::new(t.mix(made.as_ref().unwrap_or(&track.original))),
                start: t.start,
                end: t.end,
                speed: t.speed,
            };
            let _ = tx.send((tunes, mix));
            ctx.request_repaint();
        });
        self.round.take = Some(take);
        self.round.rx = Some(rx);
        self.status = String::new();
    }

    fn hear_round(&mut self) {
        let Some((track, start)) = self.round.mix.as_ref().map(|m| (m.track.clone(), m.start))
        else {
            return;
        };
        self.leave_take();
        self.round.hearing = true;
        self.hear_mix(track, start);
        self.send(Command::SetVocal(VocalMode::Original));
    }

    fn save_round(&mut self) {
        let (Some(mix), Some(song)) = (&self.round.mix, &self.song) else {
            return;
        };
        let path = free_name(&song.title, "dub", "wav");
        let res = std::fs::create_dir_all(recordings_dir())
            .map_err(Into::into)
            .and_then(|()| take::write_wav(&path, &mix.track.original));
        self.round.saved = res.is_ok();
        self.status = match res {
            Ok(()) => format!("Saved {}", path.display()),
            Err(e) => format!("Could not save the recording: {e}"),
        };
    }

    // ---- the screen ----------------------------------------------------------------

    pub(super) fn round_screen(&mut self, ctx: &egui::Context) {
        let bare = egui::Frame::new().fill(th().back()).inner_margin(10);
        if self.song.is_some() && self.round.page == Page::Song {
            egui::TopBottomPanel::bottom("round_bar")
                .frame(bare)
                .show_separator_line(false)
                .show(ctx, |ui| self.round_bar(ui));
        }
        egui::CentralPanel::default().frame(bare).show(ctx, |ui| {
            let before = self.round.page;
            ui.horizontal(|ui| {
                ui.visuals_mut().button_frame = false;
                let page = &mut self.round.page;
                ui.pick(page, Page::Movie, "Film");
                ui.pick(page, Page::Song, "Song");
                ui.pick(page, Page::Own, "Own words");
                let weak = |s: String| RichText::new(s).color(th().weak);
                let best = self.round.best.filter(|_| self.song.is_some());
                if let (Page::Song, Some(b)) = (*page, best) {
                    ui.label(weak(format!("Best {b}")));
                }
                if *page == Page::Movie {
                    ui.add_space(8.0);
                    ui.unfold(&mut self.together.shown, "Together");
                }
                let name = self.movie.scene.as_ref().map(|s| s.name.clone());
                if let (Page::Movie, Some(name)) = (*page, name) {
                    ui.add_space(12.0);
                    ui.label(weak(name));
                    if ui.key("Other scene").clicked() {
                        self.close_scene();
                    }
                }
            });
            if self.round.page != before {
                // Nothing goes on behind another page.
                if self.singing_round() {
                    self.stop_singing();
                }
                self.leave_take();
                self.send(Command::Pause);
            }
            ui.add_space(6.0);
            if self.round.page == Page::Movie {
                self.movie_screen(ui);
            } else if self.song.is_none() {
                self.shelf.covers.take_in(ui.ctx());
                self.wall_view(ui);
            } else if self.round.page == Page::Own {
                self.dub_view(ui);
            } else if self.round.lines.is_empty() {
                let why = match self.lyrics.lines.is_empty() {
                    true => "No lyrics",
                    false => "Lyrics have no times",
                };
                ui.label(RichText::new(why).weak());
            } else if self.singing_round() {
                self.round_words(ui);
            } else {
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| self.round_lines(ui));
            }
        });
    }

    /// The lines to write.
    fn round_lines(&mut self, ui: &mut egui::Ui) {
        const GAP: f32 = 6.0;
        let t = th();
        let (lang, counts) = self.syllable_counts();
        let n = self.round.lines.len();
        let tall = (ui.available_height() + GAP) / n as f32 - GAP;
        let size = vec2(ui.available_width(), tall.clamp(94.0, 140.0));
        let locked = self.round.sung() || self.round.left() == 0.0;
        let total = self.round.total;
        ui.spacing_mut().item_spacing.y = GAP;
        let field = |i: usize| egui::Id::new(("round line", i));
        let (mut hear, mut next, mut typed) = (None, None, false);
        for (i, l) in self.round.lines.iter_mut().enumerate() {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            hud::glass(ui.painter(), rect);
            // What is put in it must not move the next one.
            let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(rect));
            let inner = rect.shrink2(vec2(14.0, 10.0));
            let right = inner.with_min_x(inner.right() - 130.0);
            let mid = Rect::from_min_max(
                inner.min + vec2(44.0, 0.0),
                pos2(right.left() - 14.0, inner.bottom()),
            );
            let key = Rect::from_center_size(
                pos2(inner.left() + 15.0, rect.center().y),
                Vec2::splat(30.0),
            );
            let name = format!("Play line {}", i + 1);
            if ui.put(key, Key::icon(Icon::Play, &name)).clicked() {
                hear = Some(l.at);
            }

            // The song's line, yours, and a lamp for each syllable.
            let y = rect.center().y - 40.0;
            let font = FontId::proportional(15.0);
            let mut job = egui::text::LayoutJob::simple_singleline(l.song.clone(), font, t.weak);
            job.wrap = egui::text::TextWrapping::truncate_at_width(mid.width());
            let g = ui.painter().layout_job(job);
            ui.painter().galley(pos2(mid.left(), y), g, t.weak);
            let seat = Rect::from_min_size(pos2(mid.left(), y + 22.0), vec2(mid.width(), 34.0));
            let edit = egui::TextEdit::singleline(&mut l.own)
                .id(field(i))
                .font(widgets::lyric_font(20.0))
                .margin(vec2(8.0, 4.0))
                .interactive(!locked);
            let r = ui.put(seat, edit);
            r.widget_info(|| {
                let name = format!("Your line {}", i + 1);
                egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, !locked, name)
            });
            typed |= r.changed();
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                next = Some(i + 1);
            }
            let have = dub::count(&l.own, lang, &counts);
            let step = (mid.width() / have.max(l.want).max(1) as f32).min(30.0);
            for k in 0..have.max(l.want) {
                let at = pos2(mid.left() + step * k as f32, y + 64.0);
                let lamp = Rect::from_min_size(at, vec2(step - 4.0, 7.0));
                let c = match (k < have, k < l.want) {
                    (true, true) => t.you,
                    (true, false) => t.miss,
                    _ => t.weak.gamma_multiply(0.3),
                };
                ui.painter().rect_filled(lamp, 2.0, c);
            }

            // The word to use, or the points.
            let c = Align2::CENTER_CENTER;
            if total.is_some() {
                let points = format!("{:.0}", l.points);
                let at = right.center();
                hud::glow(ui.painter(), at - vec2(0.0, 8.0), c, &points, 32.0, t.you);
                if let Some(w) = &l.give {
                    let ink = if dub::uses(&l.own, w) { t.you } else { t.miss };
                    let font = FontId::proportional(13.0);
                    ui.painter().text(at + vec2(0.0, 22.0), c, w, font, ink);
                }
            } else if let Some(w) = &l.give {
                let used = dub::uses(&l.own, w);
                let ink = if used { t.you } else { t.lit };
                let p = ui.painter();
                let x = right.center().x;
                let small = FontId::proportional(12.0);
                p.text(pos2(x, y + 16.0), c, "Use", small, t.weak);
                let g = p.layout_no_wrap(w.clone(), widgets::lyric_font(21.0), ink);
                let at = pos2(x - g.size().x * 0.5, y + 28.0);
                p.galley(at, g, ink);
            }
        }
        if typed && self.round.since.is_none() {
            self.round.since = Some(Instant::now());
        }
        if let Some(i) = next.filter(|i| *i < n) {
            ui.memory_mut(|m| m.request_focus(field(i)));
        }
        if let Some(at) = hear {
            self.leave_take();
            self.loop_line = false;
            self.play_line(at);
        }
    }

    /// Your words, each lighting up when it is to be sung.
    fn round_words(&mut self, ui: &mut egui::Ui) {
        let t = th();
        let rect = ui.available_rect_before_wrap();
        hud::glass(ui.painter(), rect);
        let pos = self.position_secs();
        let words = &self.round.words;
        let size = (rect.height() / words.len() as f32 * 0.42).min(rect.width() * 0.05);
        let size = size.clamp(20.0, 46.0);
        let mut inner = rect.shrink2(vec2(20.0, 34.0));
        // About the middle; long lines take a second row and go lower.
        let high = words.len() as f32 * size * 1.8;
        inner.min.y += ((inner.height() - high) * 0.5).max(0.0);
        let mut own = ui.new_child(egui::UiBuilder::new().max_rect(inner));
        own.spacing_mut().item_spacing.y = size * 0.55;
        for line in words {
            let line: Vec<&WordTick> = line.iter().collect();
            widgets::sung_line(&mut own, &line, pos, size);
        }
        // Lamps that go out until the first word.
        let first = words.iter().flatten().next().map_or(0.0, |w| w.start);
        for k in 0..5 {
            let x = rect.center().x + (k as f32 - 2.0) * 20.0;
            if first - pos > k as f64 * 0.5 {
                let at = pos2(x, rect.top() + 18.0);
                ui.painter().circle_filled(at, 4.0, t.you);
            }
        }
    }

    /// The clock, the button to sing, and what comes after.
    fn round_bar(&mut self, ui: &mut egui::Ui) {
        const TALL: f32 = 64.0;
        let t = th();
        let size = vec2(ui.available_width(), TALL);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let singing = self.singing_round();
        let mid = Rect::from_center_size(rect.center(), Vec2::splat(TALL));
        let ready = !self.round.own().is_empty() && !self.map.busy() && self.round.rx.is_none();
        let mut m = ui.new_child(egui::UiBuilder::new().max_rect(mid));
        let name = match () {
            _ if singing => "Stop",
            _ if self.round.sung() => "Sing again",
            _ => "Sing",
        };
        let r = m.add_enabled_ui(ready || singing, |ui| match singing {
            true => hud::round_key(ui, Icon::Stop, name, TALL, t.miss),
            false => hud::round_key(ui, Icon::Mic, name, TALL, t.you),
        });
        if r.inner.clicked() {
            self.sing_round();
        }
        let font = FontId::proportional(17.0);
        let at = mid.right_center() + vec2(12.0, 0.0);
        ui.painter()
            .text(at, Align2::LEFT_CENTER, name, font, t.lit);

        let part = |r: Rect, layout| egui::UiBuilder::new().max_rect(r).layout(layout);
        let left = rect.with_max_x(mid.left() - 12.0);
        let mut l = ui.new_child(part(left, egui::Layout::left_to_right(Align::Center)));
        l.spacing_mut().item_spacing.x = 8.0;
        let (seat, _) = l.allocate_exact_size(vec2(84.0, TALL), Sense::hover());
        let (text, ink) = match self.round.total {
            Some(n) => (n.to_string(), t.you),
            None if singing => (String::new(), t.weak),
            None => {
                let left = self.round.left();
                let ink = if left < 10.0 { t.miss } else { t.song };
                (widgets::fmt_clock(left.ceil()), ink)
            }
        };
        let c = Align2::CENTER_CENTER;
        hud::glow(l.painter(), seat.center(), c, &text, 32.0, ink);
        let big = vec2(0.0, 42.0);
        if !singing && !self.round.lines.is_empty() {
            if l.add(Key::new("New lines").min_size(big)).clicked() {
                self.new_round();
            }
            let any = self.round.mix.is_none();
            if any && l.add(Key::new("Hear song").min_size(big)).clicked() {
                self.hear_song_lines();
            }
        }

        let right = rect.with_min_x(mid.right() + 100.0);
        let mut r = ui.new_child(part(right, egui::Layout::right_to_left(Align::Center)));
        r.spacing_mut().item_spacing.x = 8.0;
        if let Some(s) = &self.singing {
            let room = (r.available_width() - 8.0).clamp(40.0, 260.0);
            let (bar, _) = r.allocate_exact_size(vec2(room, 14.0), Sense::hover());
            hud::ladder(r.painter(), bar, (s.mic.level() * 3.0).min(1.0));
            if s.silent() || s.quiet() {
                r.label(RichText::new("No sound from the microphone").color(t.miss));
            }
        } else if self.round.rx.is_some() {
            r.label(RichText::new("Scoring").weak());
        } else if self.map.busy() {
            r.label(RichText::new("Finding the melody").weak());
        } else if self.round.mix.is_some() {
            let own = self.round.own();
            let free = self.can_keep_lines(&own);
            let k = Key::new("Keep words").min_size(big);
            let tip = "Adds them to Own words";
            if r.add_enabled(free, k).on_hover_text(tip).clicked() {
                self.keep_lines(&own);
            }
            let k = Key::new("Save").min_size(big);
            if r.add_enabled(!self.round.saved, k).clicked() {
                self.save_round();
            }
            let playing = self.round.hearing && self.is_playing();
            let k = Key::new(if playing { "Stop" } else { "Hear it" });
            if r.add(k.fill(t.you).min_size(vec2(84.0, 42.0))).clicked() {
                if playing {
                    self.send(Command::Pause);
                } else {
                    self.hear_round();
                }
            }
        }
    }

    /// The song itself, from the first of the lines to the last.
    fn hear_song_lines(&mut self) {
        let lines = &self.round.lines;
        let ends = lines.first().zip(lines.last());
        let ends = ends.and_then(|(a, b)| Some((self.sung(a.at)?.0, self.sung(b.at)?.1)));
        let Some((a, b)) = ends else { return };
        self.leave_take();
        self.send(Command::PlayRegion(Region {
            start: self.secs_to_frame(a),
            end: self.secs_to_frame(b),
            mode: RegionMode::Once,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::look::Look;
    use corvio_core::audio::{decode::decode_file, input::Recorder};
    use std::{mem::ManuallyDrop, path::PathBuf};

    #[test]
    fn a_round_is_written_sung_and_counted() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!(
            "open:{};click:Menu;click:Dub;click:Song;wait:0.3",
            demo.display()
        ));
        let until = |look: &mut Look, fits: &dyn Fn(&crate::app::App) -> bool| {
            for _ in 0..600 {
                if fits(&look.app.state().app()) {
                    return;
                }
                look.wait(0.05);
            }
            panic!("waited too long");
        };
        until(&mut look, &|a| !a.map.busy() && a.round.lines.len() == 4);
        look.run("click:Your line 1;type:Bring;wait:0.1");
        {
            let mut app = look.app.state_mut().app();
            assert!(app.round.since.is_some(), "the clock runs");
            app.round.lines[0].own = "Bring it back to tea".into();
            // The song itself is a voice of a kind.
            let (sound, _) = decode_file(&demo).unwrap();
            let mic = Recorder::simulated(sound.to_mono(), sound.sample_rate);
            app.mic = Some(ManuallyDrop::new(mic));
        }
        look.run("wait:0.1;click:Sing;wait:0.4");
        assert!(look.shows("Bring it back to tea") && look.shows("Slowly line by line"));
        look.run("wait:5.5;click:Stop");
        until(&mut look, &|a| a.round.total.is_some());
        {
            let state = look.app.state();
            let app = state.app();
            assert!(app.voices.all.is_empty(), "not a voice of Karaoke");
            let r = &app.round;
            assert!(r.lines[0].points > 0.0 && r.lines[1].points == 0.0);
            assert_eq!(r.best, r.total);
        }
        look.run("click:Hear it;wait:0.3");
        assert!(look.app.state().app().round.hearing);
        look.run("click:Keep words;click:Own words;wait:0.2");
        {
            let state = look.app.state();
            let app = state.app();
            assert!(!app.round.hearing && !app.hearing_take, "the song is back");
            assert_eq!(app.own_line(0), Some("Bring it back to tea"));
        }
    }
}
