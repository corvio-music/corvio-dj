//! Dubbing a film scene: hear a line, say it in its place, see how close it
//! came, and watch the scene with the new voices. Scenes are films with
//! subtitles of the same name in the folder `Scenes`; three are built in.

use super::sing::free_name;
use super::wall::one_line;
use super::*;
use crate::film::{self, Film, Reel};
use crate::hud;
use corvio_core::audio::buffer::{Quiet, Track};
use corvio_core::practice::scene::{self, Marks, VOICES};
use corvio_core::practice::take::Take;
use egui::{pos2, vec2, Align2, FontId, Rect, Sense, Stroke, TextureHandle};

/// From "Tears of Steel"; see docs/CREDITS.md.
const BUILT_IN: [(&str, &[u8], &str); 3] = [
    (
        "On the bridge",
        include_bytes!("../../assets/scenes/On the bridge.mp4"),
        include_str!("../../assets/scenes/On the bridge.srt"),
    ),
    (
        "A broken heart",
        include_bytes!("../../assets/scenes/A broken heart.mp4"),
        include_str!("../../assets/scenes/A broken heart.srt"),
    ),
    (
        "Are you ready",
        include_bytes!("../../assets/scenes/Are you ready.mp4"),
        include_str!("../../assets/scenes/Are you ready.srt"),
    ),
];
const CREDIT: &str = "Tears of Steel, Blender Foundation, CC BY 3.0";
const FILMS: &[&str] = &["mp4", "mov", "m4v", "mkv", "webm", "avi", "wmv"];
/// Seconds of a scene, at most: its sound is held in memory whole.
const LONGEST: f64 = 600.0;
/// What is heard before a line, to come in on time.
const RUN_UP: f64 = 1.4;

pub(super) struct Scene {
    pub name: String,
    pub path: PathBuf,
    pub track: SharedTrack,
    guide: Vec<f32>,
    pub lines: Vec<scene::Line>,
    long: f64,
    /// Everyone in it, in order.
    pub cast: Vec<String>,
}

/// A line that was dubbed.
#[derive(Clone)]
pub(super) struct Said {
    pub take: Take,
    pub voice: &'static str,
    pub marks: Marks,
}

struct Poster {
    path: PathBuf,
    picture: Option<TextureHandle>,
}

type Opened = Result<Scene, String>;

#[derive(Default)]
pub(super) struct Movie {
    shelf: Vec<Poster>,
    posters: Option<Receiver<(usize, egui::ColorImage)>>,
    opening: Option<Receiver<Opened>>,
    pub scene: Option<Scene>,
    film: Option<Film>,
    frame: Option<TextureHandle>,
    /// The line it is about.
    pub at: usize,
    pub said: Vec<Option<Said>>,
    judging: Option<Receiver<(usize, Said)>>,
    mixing: Option<Receiver<SharedTrack>>,
    pub mix: Option<SharedTrack>,
    /// The sound in the player is this one of a scene, not the song.
    pub loaded: Option<SharedTrack>,
    /// The line being recorded.
    recording: Option<usize>,
    /// All of it is playing, not a line.
    whole: bool,
    /// Begin with your line once the mix is there.
    then_hear: bool,
    words: bool,
    saving: Option<Receiver<String>>,
}

fn is_film(p: &Path) -> bool {
    let e = p.extension().and_then(|e| e.to_str()).unwrap_or_default();
    FILMS.contains(&e.to_lowercase().as_str())
}

fn name_of(p: &Path) -> String {
    p.file_stem().unwrap_or_default().to_string_lossy().into()
}

/// The scenes there are, the built-in ones first.
pub(super) fn scenes(dir: &Path) -> Vec<PathBuf> {
    let _ = std::fs::create_dir_all(dir);
    let mut all = Vec::new();
    for (name, film, words) in BUILT_IN {
        let path = dir.join(format!("{name}.mp4"));
        let there = std::fs::metadata(&path).is_ok_and(|m| m.len() == film.len() as u64);
        if there || std::fs::write(&path, film).is_ok() {
            let _ = std::fs::write(path.with_extension("srt"), words);
            all.push(path);
        }
    }
    let more = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut more: Vec<_> = more.map(|f| f.path()).filter(|p| is_film(p)).collect();
    more.retain(|p| !all.contains(p));
    more.sort();
    all.extend(more);
    all
}

fn read_scene(path: &Path, own: Option<String>) -> anyhow::Result<Scene> {
    let reel = Reel::open(path)?;
    anyhow::ensure!(
        reel.long <= LONGEST,
        "a scene can be 10 minutes long at most"
    );
    let (sound, _) = decode_file(path)?;
    let srt = std::fs::read(path.with_extension("srt")).ok();
    let srt = own.or_else(|| Some(String::from_utf8_lossy(&srt?).into_owned()));
    let mut lines = srt.map(|s| scene::read_srt(&s)).unwrap_or_default();
    if lines.is_empty() {
        lines = scene::find_lines(&sound);
    }
    let long = sound.duration_secs();
    lines.retain(|l| l.start < long - 0.2);
    for l in &mut lines {
        l.end = l.end.min(long);
    }
    anyhow::ensure!(!lines.is_empty(), "nobody speaks in it");
    let mut cast: Vec<String> = Vec::new();
    for l in &lines {
        if !cast.contains(&l.who) {
            cast.push(l.who.clone());
        }
    }
    let spans: Vec<_> = lines.iter().map(|l| (l.start, l.end)).collect();
    let quiet = Quiet::Other(scene::hush(&sound, &spans));
    Ok(Scene {
        name: name_of(path),
        path: path.into(),
        guide: karaoke::vocal_guide(&sound),
        track: Arc::new(Track::new(sound, quiet)),
        lines,
        long,
        cast,
    })
}

/// The part of `x` from `a` to `b` seconds.
fn part(x: &[f32], sr: u32, a: f64, b: f64) -> &[f32] {
    let at = |s: f64| ((s.max(0.0) * sr as f64) as usize).min(x.len());
    &x[at(a)..at(b).max(at(a))]
}

impl Scene {
    fn subtitles(&self) -> String {
        let said = self.lines.iter().map(|l| match l.who.as_str() {
            "" => l.text.clone(),
            who => format!("{who}: {}", l.text),
        });
        let said: Vec<String> = said.collect();
        let lines = self.lines.iter().zip(&said);
        corvio_core::lyrics::dub::srt(lines.map(|(l, s)| (l.start, l.end, s.as_str())))
    }

    fn ink(&self, i: usize) -> Color32 {
        let t = th();
        let who = self.cast.iter().position(|c| *c == self.lines[i].who);
        [t.song, super::shell::learn_colour(), t.throat][who.unwrap_or(0) % 3]
    }
}

impl App {
    pub(super) fn on_movie(&self) -> bool {
        self.tab == Tab::Round && self.round.page == super::round::Page::Movie
    }

    pub(super) fn scenes_dir() -> PathBuf {
        root_dir().join("Scenes")
    }

    pub(super) fn open_scene(&mut self, path: PathBuf) {
        self.close_scene();
        let own = self.store.as_ref();
        let own = own.and_then(|s| s.setting(&words_name(&path)).ok()?);
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        self.movie.opening = Some(rx);
        std::thread::spawn(move || {
            let res = read_scene(&path, own);
            let _ = tx.send(res.map_err(|e| format!("Can't open this film: {e:#}")));
            ctx.request_repaint();
        });
    }

    pub(super) fn close_scene(&mut self) {
        if self.movie.recording.is_some() {
            self.stop_singing();
        }
        if self.movie.loaded.is_some() {
            self.leave_take();
        }
        let shelf = std::mem::take(&mut self.movie.shelf);
        let posters = self.movie.posters.take();
        self.movie = Movie {
            shelf,
            posters,
            ..Movie::default()
        };
    }

    pub(super) fn tick_movie(&mut self) {
        let m = &mut self.movie;
        if let Some(res) = m.opening.as_ref().and_then(|r| r.try_recv().ok()) {
            m.opening = None;
            match res {
                Ok(s) => {
                    m.said = vec![None; s.lines.len()];
                    m.film = Some(Film::open(&s.path, self.ctx.clone()));
                    m.at = 0;
                    m.scene = Some(s);
                    self.tell_room_scene();
                }
                Err(e) => self.status = e,
            }
        }
        let m = &mut self.movie;
        if let Some((i, said)) = m.judging.as_ref().and_then(|r| r.try_recv().ok()) {
            m.judging = None;
            if let Some(place) = m.said.get_mut(i) {
                *place = Some(said);
            }
            m.then_hear = true;
            self.mix_scene();
        }
        let m = &mut self.movie;
        if let Some(mix) = m.mixing.as_ref().and_then(|r| r.try_recv().ok()) {
            m.mixing = None;
            m.mix = Some(mix);
            if std::mem::take(&mut m.then_hear) && self.singing.is_none() {
                self.hear_line(true);
            }
        }
        let m = &mut self.movie;
        if let Some(said) = m.saving.as_ref().and_then(|r| r.try_recv().ok()) {
            m.saving = None;
            self.status = said;
        }
    }

    /// Everything said so far, put into the scene.
    fn mix_scene(&mut self) {
        let m = &mut self.movie;
        m.mix = None;
        let Some(s) = &m.scene else { return };
        let track = s.track.clone();
        let said = s.lines.iter().zip(&m.said);
        let said = said.filter_map(|(l, d)| Some(((l.start, l.end), d.clone()?)));
        let (spans, said): (Vec<_>, Vec<Said>) = said.unzip();
        if said.is_empty() {
            return;
        }
        let (tx, rx) = channel();
        m.mixing = Some(rx);
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let voices: Vec<Take> = said
                .iter()
                .map(|d| scene::change(&d.take, d.voice))
                .collect();
            let _ = tx.send(Arc::new(scene::dub(&track.original, &spans, &voices)));
            ctx.request_repaint();
        });
    }

    /// Put this sound of the scene in the player, in place of the song.
    fn load_scene(&mut self, track: &SharedTrack) -> bool {
        if self.playing.opening() {
            self.status = "Another song is being opened".into();
            return false;
        }
        if self.movie.loaded.is_none() {
            self.leave_take();
            self.hearing_take = true;
            self.round.hearing = true;
        }
        let Some(e) = &mut self.engine else {
            self.status = "No sound output found.".into();
            return false;
        };
        let there = self.movie.loaded.as_ref();
        if !there.is_some_and(|t| Arc::ptr_eq(t, track)) {
            e.load(track.clone());
            self.movie.loaded = Some(track.clone());
        }
        self.send(Command::SetSpeed(1.0));
        self.send(Command::SetPitch(0.0));
        true
    }

    fn play_scene(&mut self, track: SharedTrack, from: f64, to: f64) {
        if self.singing.is_some() || !self.load_scene(&track) {
            return;
        }
        self.send(Command::SetVocal(VocalMode::Original));
        self.send(Command::PlayRegion(Region {
            start: self.secs_to_frame(from),
            end: self.secs_to_frame(to),
            mode: RegionMode::Once,
        }));
    }

    /// Hear the line, as it was or with your voice.
    pub(super) fn hear_line(&mut self, yours: bool) {
        let m = &mut self.movie;
        let Some(s) = &m.scene else { return };
        let l = &s.lines[m.at];
        let track = match yours {
            true => m.mix.clone(),
            false => Some(s.track.clone()),
        };
        let (from, to) = ((l.start - 0.3).max(0.0), l.end + 0.3);
        m.whole = false;
        if let Some(track) = track {
            self.play_scene(track, from, to);
        }
    }

    fn hear_scene(&mut self) {
        let m = &self.movie;
        let track = m.scene.as_ref().map(|s| s.track.clone());
        if let Some(track) = m.mix.clone().or(track) {
            self.hear_whole(track);
        }
    }

    pub(super) fn hear_whole(&mut self, track: SharedTrack) {
        self.movie.whole = true;
        let long = self.movie.scene.as_ref().map_or(0.0, |s| s.long);
        self.play_scene(track, 0.0, long);
    }

    /// Record the line, or stop.
    pub(super) fn say_line(&mut self) {
        if self.singing.is_some() {
            return self.stop_singing();
        }
        let m = &self.movie;
        let Some(s) = m.scene.as_ref().filter(|_| m.judging.is_none()) else {
            return;
        };
        let (at, l, track) = (m.at, s.lines[m.at].clone(), s.track.clone());
        if !self.load_scene(&track) {
            return;
        }
        // Its own voice is silent while you speak.
        self.send(Command::SetVocal(VocalMode::Karaoke));
        let (from, to) = ((l.start - RUN_UP).max(0.0), l.end + 0.4);
        if self.record(from, to, 1.0, 0) {
            self.movie.recording = Some(at);
            self.movie.whole = false;
            if let Some(s) = &mut self.singing {
                s.game = true;
            }
            self.status = "Recording. Use headphones.".into();
        }
    }

    pub(super) fn line_said(&mut self, take: Take) {
        self.status = String::new();
        let m = &mut self.movie;
        let (Some(i), Some(s)) = (m.recording.take(), &m.scene) else {
            return;
        };
        let l = s.lines[i].clone();
        // Stopped before a word of it: nothing to keep.
        if take.end < l.start + 0.3 {
            return;
        }
        let voice = m.said[i].as_ref().map_or(VOICES[0], |d| d.voice);
        let sr = s.track.original.sample_rate;
        let theirs = part(&s.guide, sr, l.start, l.end).to_vec();
        let (tx, rx) = channel();
        m.judging = Some(rx);
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let own = scene::cut_out(&take, l.start, l.end);
            let marks = scene::judge((&theirs, sr), (&own.voice, own.voice_sr));
            // A word may begin early or end late.
            let take = scene::cut_out(&take, (l.start - 0.25).max(take.start), l.end + 0.35);
            let _ = tx.send((i, Said { take, voice, marks }));
            ctx.request_repaint();
        });
    }

    fn save_scene(&mut self) {
        let m = &mut self.movie;
        let (Some(s), Some(mix)) = (&m.scene, m.mix.clone()) else {
            return;
        };
        let (from, to) = (s.path.clone(), free_name(&s.name, "dub", "mp4"));
        let (tx, rx) = channel();
        m.saving = Some(rx);
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let dir = std::fs::create_dir_all(to.parent().unwrap_or(&to));
            let res = dir.map_err(Into::into);
            let res = res.and_then(|()| film::save(&from, &to, &mix.original));
            let said = match res {
                Ok(()) => format!("Saved {}", to.display()),
                Err(e) => {
                    let _ = std::fs::remove_file(&to);
                    format!("Could not save the film: {e:#}")
                }
            };
            let _ = tx.send(said);
            ctx.request_repaint();
        });
    }

    fn step_line(&mut self, by: isize) {
        let m = &mut self.movie;
        let n = m.scene.as_ref().map_or(1, |s| s.lines.len());
        m.at = m.at.saturating_add_signed(by).min(n - 1);
        if self.is_playing() {
            self.send(Command::Pause);
        }
    }

    // ---- the screen ----------------------------------------------------------------

    pub(super) fn movie_screen(&mut self, ui: &mut egui::Ui) {
        if !film::can() {
            let why = if cfg!(windows) {
                "Films need the Media Feature Pack: Windows Settings, Optional features"
            } else {
                "Films need Windows for now"
            };
            ui.label(RichText::new(why).weak());
            return;
        }
        if self.together.shown {
            let mut side = ui.available_rect_before_wrap();
            side.min.x = side.right() - super::together::WIDE;
            let mut own = ui.new_child(egui::UiBuilder::new().max_rect(side));
            self.room_panel(&mut own);
        }
        // Its own part of the page: beside the row above, `ui` cannot get
        // narrower any more.
        let mut left = ui.available_rect_before_wrap();
        if self.together.shown {
            left.max.x -= super::together::WIDE + 14.0;
        }
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(left));
        if self.movie.scene.is_some() {
            self.film_stage(ui);
        } else {
            self.posters(ui);
        }
    }

    /// Every scene as a picture from it.
    fn posters(&mut self, ui: &mut egui::Ui) {
        let t = th();
        let ctx = ui.ctx().clone();
        let m = &mut self.movie;
        if m.shelf.is_empty() {
            let all = scenes(&Self::scenes_dir());
            let (tx, rx) = channel();
            m.posters = Some(rx);
            let blank = |path: &PathBuf| Poster {
                path: path.clone(),
                picture: None,
            };
            m.shelf = all.iter().map(blank).collect();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                for (i, p) in all.iter().enumerate() {
                    let picture = Reel::open(p).and_then(|mut r| r.at(r.long * 0.45));
                    if let Ok(Some(picture)) = picture {
                        if tx.send((i, picture)).is_err() {
                            return;
                        }
                        ctx.request_repaint();
                    }
                }
            });
        }
        for (i, picture) in m.posters.iter().flat_map(|r| r.try_iter()) {
            let name = m.shelf[i].path.to_string_lossy();
            let look = egui::TextureOptions::LINEAR;
            m.shelf[i].picture = Some(ctx.load_texture(name, picture, look));
        }
        let opening = m.opening.is_some();
        let mut open = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                const GAP: f32 = 18.0;
                let wide = ui.available_width() - 4.0;
                let across = ((wide + GAP) / 400.0).floor().clamp(1.0, 3.0);
                let w = (wide + GAP) / across - GAP;
                let size = vec2(w, (w / 2.0).round());
                ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                ui.horizontal_wrapped(|ui| {
                    for s in &self.movie.shelf {
                        let name = name_of(&s.path);
                        let (r, resp) = ui.allocate_exact_size(size, Sense::click());
                        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                        resp.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name)
                        });
                        poster(ui, r, s.picture.as_ref(), &name, resp.hovered());
                        if resp.clicked() {
                            open = Some(s.path.clone());
                        }
                    }
                    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    let name = "Open a film";
                    resp.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name)
                    });
                    let ink = if resp.hovered() { t.lit } else { t.weak };
                    ui.painter().rect_stroke(
                        r.shrink(0.5),
                        t.corner,
                        Stroke::new(1.0, ink.gamma_multiply(0.4)),
                        egui::StrokeKind::Inside,
                    );
                    let font = FontId::proportional(17.0);
                    let c = Align2::CENTER_CENTER;
                    ui.painter().text(r.center(), c, name, font, ink);
                    if resp.clicked() {
                        let ask = rfd::FileDialog::new().add_filter("Films", FILMS);
                        open = ask.pick_file();
                    }
                });
                ui.label(RichText::new(CREDIT).size(12.0).color(t.weak));
                if opening {
                    ui.spinner();
                }
            });
        if let Some(path) = open.filter(|_| !opening) {
            self.open_scene(path);
        }
    }

    /// The film, what is said, the lines along the scene, and the keys.
    fn film_stage(&mut self, ui: &mut egui::Ui) {
        const KEYS: f32 = 66.0;
        const LINES: f32 = 54.0;
        const WORDS: f32 = 62.0;
        let all = ui.available_rect_before_wrap();
        let keys = all.with_min_y(all.bottom() - KEYS);
        let lines = Rect::from_min_max(
            pos2(all.left(), keys.top() - LINES - 6.0),
            pos2(all.right(), keys.top() - 6.0),
        );
        let words = Rect::from_min_max(
            pos2(all.left(), lines.top() - WORDS - 4.0),
            pos2(all.right(), lines.top() - 4.0),
        );
        let screen = all.with_max_y(words.top() - 4.0);

        let playing = self.is_playing() && self.movie.loaded.is_some();
        let pos = self.position_secs();
        let m = &mut self.movie;
        let s = m.scene.as_ref().unwrap();
        if playing && m.whole {
            // The words go with the film.
            if let Some(i) = s.lines.iter().rposition(|l| l.start <= pos + 0.1) {
                m.at = i;
            }
        }
        let l = &s.lines[m.at];
        let show = if playing {
            pos
        } else {
            (l.start + 0.4).min(l.end)
        };
        if let Some(new) = m.film.as_mut().and_then(|f| f.at(show)) {
            let look = egui::TextureOptions::LINEAR;
            match &mut m.frame {
                Some(f) => f.set(new, look),
                None => m.frame = Some(ui.ctx().load_texture("film", new, look)),
            }
        }
        self.film_picture(ui, screen, playing, pos);
        self.film_words(ui, words, playing, pos);
        self.film_lines(ui, lines, playing.then_some(pos));
        self.film_keys(ui, keys, playing);
        if playing {
            // Films have 24 or 30 pictures a second.
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
    }

    fn film_picture(&mut self, ui: &mut egui::Ui, screen: Rect, playing: bool, pos: f64) {
        let t = th();
        let m = &self.movie;
        let p = ui.painter().with_clip_rect(screen);
        let Some(f) = &m.frame else {
            p.rect_filled(screen, 0.0, Color32::BLACK);
            return;
        };
        let size = f.size_vec2();
        let r = Rect::from_center_size(
            screen.center(),
            size * (screen.width() / size.x).min(screen.height() / size.y),
        );
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        p.image(f.id(), r, uv, Color32::WHITE);
        self.draw_calls(&p, r);
        let Some(s) = &m.scene else { return };
        if let Some(i) = m.recording {
            // Three lamps until the line, then one that stays.
            let left = s.lines[i].start - pos;
            for k in 0..3 {
                let on = !playing || left > k as f64 * RUN_UP / 3.0;
                let at = r.center_top() + vec2((k as f32 - 1.0) * 26.0, 22.0);
                if on {
                    p.circle_filled(at, 7.0, Color32::from_black_alpha(150));
                    p.circle_filled(at, 5.0, t.you);
                }
            }
            if left <= 0.0 {
                let at = r.right_top() + vec2(-22.0, 22.0);
                p.circle_filled(at, 9.0, Color32::from_black_alpha(150));
                p.circle_filled(at, 6.0, t.miss);
            }
        } else if let (Some(d), false) = (&m.said[m.at], playing && m.whole) {
            let at = r.right_top() + vec2(-44.0, 42.0);
            p.circle_filled(at, 32.0, Color32::from_black_alpha(170));
            let c = Align2::CENTER_CENTER;
            hud::glow(&p, at, c, d.marks.letter(), 40.0, t.you);
        }
    }

    /// What is said and by whom. It lights up as it is to be said.
    fn film_words(&mut self, ui: &mut egui::Ui, r: Rect, playing: bool, pos: f64) {
        let t = th();
        let saying = self.movie.recording.is_some();
        let m = &mut self.movie;
        let s = m.scene.as_mut().unwrap();
        let ink = s.ink(m.at);
        let l = &mut s.lines[m.at];
        let p = ui.painter().clone();
        let c = Align2::CENTER_CENTER;
        let top = pos2(r.center().x, r.top() + 9.0);
        p.text(top, c, &l.who, FontId::proportional(13.0), ink);
        let seat = r.with_min_y(r.top() + 19.0);
        if (m.words || l.text.is_empty()) && !saying && !playing {
            let seat = Rect::from_center_size(seat.center(), vec2(r.width().min(760.0), 36.0));
            let edit = egui::TextEdit::singleline(&mut l.text)
                .font(widgets::lyric_font(20.0))
                .horizontal_align(Align::Center)
                .margin(vec2(8.0, 5.0));
            let e = ui.put(seat, edit);
            e.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, "Words"));
            if e.lost_focus() {
                let kept = self.store.as_ref();
                let kept = kept.map(|st| st.set_setting(&words_name(&s.path), &s.subtitles()));
                if let Some(Err(e)) = kept {
                    self.status = format!("Could not keep the words: {e}");
                }
            }
            return;
        }
        let lay = |size: f32, ink| p.layout_no_wrap(l.text.clone(), widgets::lyric_font(size), ink);
        let wide = lay(26.0, t.lit).size().x;
        let size = (26.0 * (r.width() - 24.0) / wide.max(1.0)).clamp(13.0, 26.0);
        let dim = lay(size, if saying { t.weak } else { t.lit });
        let at = seat.center() - dim.size() * 0.5;
        let wide = dim.size().x;
        p.galley(at, dim, t.lit);
        if saying && pos >= l.start {
            let f = ((pos - l.start) / (l.end - l.start)).clamp(0.0, 1.0) as f32;
            let on = Rect::from_min_max(
                pos2(at.x - 4.0, seat.top()),
                pos2(at.x + wide * f, seat.bottom()),
            );
            p.with_clip_rect(on).galley(at, lay(size, t.you), t.you);
        }
    }

    /// The whole scene from left to right: who speaks when, how it sounds,
    /// and what each line of yours was worth.
    fn film_lines(&mut self, ui: &mut egui::Ui, r: Rect, now: Option<f64>) {
        let t = th();
        let m = &self.movie;
        let s = m.scene.as_ref().unwrap();
        let p = ui.painter().with_clip_rect(r);
        p.rect_filled(r, t.corner, t.well);
        let sr = s.track.original.sample_rate;
        let x = |secs: f64| r.left() + (secs / s.long) as f32 * r.width();
        let mut go = None;
        for (i, l) in s.lines.iter().enumerate() {
            let b = Rect::from_x_y_ranges(
                x(l.start)..=(x(l.end) - 1.0).max(x(l.start) + 3.0),
                r.top() + 4.0..=r.bottom() - 4.0,
            );
            let resp = ui.interact(b, ui.id().with(("film line", i)), Sense::click());
            let name = format!("Line {}", i + 1);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
            let on = i == m.at;
            let ink = s.ink(i);
            let back = if on { 0.34 } else { 0.13 } + 0.08 * resp.hovered() as u8 as f32;
            p.rect_filled(b, 4.0, ink.gamma_multiply(back));
            // Its voice above the middle, yours below.
            let n = (b.width() / 3.0) as usize;
            let bars = |sound: &[f32], up: f32, ink: Color32| {
                let top = sound.iter().fold(0.02f32, |m, v| m.max(v.abs()));
                for k in 0..n {
                    let part = &sound[k * sound.len() / n..(k + 1) * sound.len() / n];
                    let v = part.iter().step_by(8).fold(0f32, |m, v| m.max(v.abs())) / top;
                    let at = pos2(b.left() + 1.5 + k as f32 * 3.0, b.center().y);
                    let end = at - vec2(0.0, up * (1.0 + v * (b.height() * 0.42 - 1.0)));
                    p.line_segment([at, end], Stroke::new(1.6, ink));
                }
            };
            let faint = if on { 0.95 } else { 0.55 };
            let theirs = part(&s.guide, sr, l.start, l.end);
            bars(theirs, 1.0, ink.gamma_multiply(faint));
            if let Some(d) = &m.said[i] {
                let own = scene_part(&d.take, l);
                bars(own, -1.0, t.you.gamma_multiply(faint));
                let font = FontId::proportional(13.0);
                let at = b.right_top() + vec2(-4.0, 2.0);
                p.text(at, Align2::RIGHT_TOP, d.marks.letter(), font, t.lit);
            }
            if resp.clicked() {
                go = Some(i);
            }
        }
        if let Some(now) = now {
            p.vline(x(now), r.y_range(), Stroke::new(1.5, t.lit));
        }
        if let Some(i) = go.filter(|_| self.singing.is_none()) {
            self.movie.at = i;
            self.hear_line(false);
        }
    }

    fn film_keys(&mut self, ui: &mut egui::Ui, r: Rect, playing: bool) {
        let t = th();
        let saying = self.movie.recording.is_some();
        let side = r.height() - 4.0;
        let mid = Rect::from_center_size(r.center(), Vec2::splat(side));
        let part = |r: Rect, layout| egui::UiBuilder::new().max_rect(r).layout(layout);
        let row = egui::Layout::left_to_right(Align::Center);
        let back = egui::Layout::right_to_left(Align::Center);
        let mut c = ui.new_child(egui::UiBuilder::new().max_rect(mid));
        let ready = self.movie.judging.is_none();
        let pressed = c
            .add_enabled_ui(ready, |ui| match saying {
                true => hud::round_key(ui, Icon::Stop, "Stop", side, t.miss),
                false => hud::round_key(ui, Icon::Mic, "Record", side, t.you),
            })
            .inner
            .clicked();

        // Beside it: the line as it was, and as you said it.
        let small = side * 0.66;
        let near = |k: f32| {
            let at = mid.center() + vec2(k * (side * 0.5 + 16.0 + small * 0.5), 0.0);
            Rect::from_center_size(at, Vec2::splat(small))
        };
        let (mut hear, mut whole) = (None, false);
        let own = self.movie.said[self.movie.at].is_some() && self.movie.mix.is_some();
        for (k, name, on) in [(-1.0, "Original", true), (1.0, "Yours", own)] {
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(near(k)));
            let r = c.add_enabled_ui(on && !saying, |ui| {
                hud::round_key(ui, Icon::Play, name, small, t.over(t.key))
            });
            if r.inner.clicked() {
                hear = Some(k > 0.0);
            }
            let ink = if on { t.text } else { t.weak };
            let at = near(k).center() + vec2(k * (small * 0.5 + 10.0), 0.0);
            let side = if k > 0.0 {
                Align2::LEFT_CENTER
            } else {
                Align2::RIGHT_CENTER
            };
            let font = FontId::proportional(14.0);
            ui.painter().text(at, side, name, font, ink);
        }

        let room = small + side * 0.5 + 92.0;
        let mut l = ui.new_child(part(r.with_max_x(mid.center().x - room), row));
        l.spacing_mut().item_spacing.x = 4.0;
        l.visuals_mut().button_frame = false;
        let mut to = 0;
        if l.add(Key::icon(Icon::Back, "Line before")).clicked() {
            to = -1;
        }
        let m = &mut self.movie;
        let n = m.said.len();
        l.label(RichText::new(format!("{} / {n}", m.at + 1)).color(t.text));
        if l.add(Key::icon(Icon::Next, "Next line")).clicked() {
            to = 1;
        }
        if let Some(d) = m.said[m.at].as_ref().filter(|_| !saying) {
            l.add_space(8.0);
            for (name, v) in [
                ("Timing", d.marks.timing),
                ("Force", d.marks.force),
                ("Tone", d.marks.tone),
            ] {
                let (r, _) = l.allocate_exact_size(vec2(58.0, 34.0), Sense::hover());
                let p = l.painter();
                one_line(p, r.min, 58.0, name, 12.0, t.weak);
                let bar = Rect::from_min_size(r.min + vec2(0.0, 21.0), vec2(52.0, 5.0));
                p.rect_filled(bar, 2.0, t.well);
                let f = bar.with_max_x(bar.left() + bar.width() * v / 100.0);
                p.rect_filled(f, 2.0, t.you);
            }
        }

        let mut e = ui.new_child(part(r.with_min_x(mid.center().x + room), back));
        e.spacing_mut().item_spacing.x = 6.0;
        e.visuals_mut().button_frame = false;
        if let Some(s) = &self.singing {
            let room = (e.available_width() - 8.0).clamp(40.0, 220.0);
            let (bar, _) = e.allocate_exact_size(vec2(room, 12.0), Sense::hover());
            hud::ladder(e.painter(), bar, (s.mic.level() * 3.0).min(1.0));
        } else {
            let any = self.movie.mix.is_some();
            let free = any && self.movie.saving.is_none();
            if e.add_enabled(free, Key::new("Save film")).clicked() {
                self.save_scene();
            }
            let going = playing && self.movie.whole;
            let name = if going { "Stop" } else { "Whole scene" };
            whole = e.key(name).clicked();
            e.switch(&mut self.movie.words, "Words");
            let at = self.movie.at;
            if let Some(d) = &mut self.movie.said[at] {
                let next = VOICES.iter().position(|v| *v == d.voice).unwrap_or(0) + 1;
                let tip = "How your voice sounds in this line";
                if e.key(d.voice).on_hover_text(tip).clicked() {
                    d.voice = VOICES[next % VOICES.len()];
                    self.movie.then_hear = true;
                    self.mix_scene();
                }
            }
        }
        if pressed {
            self.say_line();
        } else if let Some(yours) = hear {
            self.hear_line(yours);
        } else if whole {
            if playing && self.movie.whole {
                self.send(Command::Pause);
            } else {
                self.hear_scene();
            }
        } else if to != 0 && !saying {
            self.step_line(to);
        }
    }
}

/// What of a recording lies in the line.
fn scene_part<'a>(t: &'a Take, l: &scene::Line) -> &'a [f32] {
    let first = t.shift - t.start;
    part(&t.voice, t.voice_sr, l.start + first, l.end + first)
}

/// Where your own words to a film are kept.
fn words_name(path: &Path) -> String {
    let long = std::fs::metadata(path).map_or(0, |m| m.len());
    format!("scene_words_{}_{long}", name_of(path))
}

fn poster(ui: &egui::Ui, r: Rect, picture: Option<&TextureHandle>, name: &str, near: bool) {
    let p = ui.painter().with_clip_rect(r);
    p.rect_filled(r, 0.0, Color32::BLACK);
    if let Some(f) = picture {
        // Filled, not squeezed; a little nearer under the mouse.
        let size = f.size_vec2();
        let near = ui.ctx().animate_bool(egui::Id::new(name), near) * 0.04 + 1.0;
        let k = (r.width() / size.x).max(r.height() / size.y) * near;
        let (w, h) = (r.width() / (size.x * k), r.height() / (size.y * k));
        let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(w, h));
        p.image(f.id(), r, uv, Color32::WHITE);
    }
    let low = r.with_min_y(r.bottom() - 64.0);
    hud::fade(
        &p,
        low,
        Color32::TRANSPARENT,
        Color32::from_black_alpha(200),
    );
    let at = r.left_bottom() + vec2(14.0, -34.0);
    one_line(&p, at, r.width() - 28.0, name, 18.0, Color32::WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;
    use corvio_core::audio::input::Recorder;
    use std::mem::ManuallyDrop;

    #[test]
    fn a_scene_is_dubbed_judged_and_saved() {
        if !film::can() {
            println!("no Media Foundation here");
            return;
        }
        let mut look = Look::new();
        let until = |look: &mut Look, fits: &dyn Fn(&App) -> bool| {
            for _ in 0..600 {
                if fits(&look.app.state().app()) {
                    return;
                }
                look.wait(0.05);
            }
            panic!("waited too long: {}", look.app.state().app().status);
        };
        look.run("click:Menu;click:Dub;wait:0.2;click:On the bridge");
        until(&mut look, &|a| a.movie.scene.is_some());
        {
            let mut app = look.app.state_mut().app();
            let s = app.movie.scene.as_ref().unwrap();
            assert_eq!((s.lines.len(), s.cast.len()), (8, 2));
            // The one in the film says it again.
            let sound = &s.track.original;
            let mic = Recorder::simulated(sound.to_mono(), sound.sample_rate);
            app.mic = Some(ManuallyDrop::new(mic));
        }
        look.run("click:Line 2;wait:0.3");
        assert!(look.app.state().app().is_playing(), "a line is heard");
        look.run("click:Record");
        until(&mut look, &|a| a.movie.mix.is_some());
        let marks = {
            let state = look.app.state();
            let app = state.app();
            assert!(app.voices.all.is_empty() && app.singing.is_none());
            app.movie.said[1].as_ref().unwrap().marks
        };
        assert!(marks.total() > 70.0, "{marks:?}");
        look.run("wait:0.2");
        assert!(look.app.state().app().is_playing(), "yours is heard");
        look.run("click:Save film");
        until(&mut look, &|a| a.status.starts_with("Saved"));
        look.run("click:Song;wait:0.2");
        let state = look.app.state();
        let app = state.app();
        assert!(app.movie.loaded.is_none() && !app.hearing_take);
    }
}
