//! Dubbing a scene with others over the internet: a panel beside the film.
//! One hosts and gives the code away; everyone dubs, hears the others and
//! gives stars. What a room is: core `room.rs`; how messages travel: the
//! crate `corvio-net`.

use super::movie::Said;
use super::wall::one_line;
use super::*;
use corvio_core::practice::scene;
use corvio_core::room::{About, Do, Room, Voice, CALLS};
use egui::{pos2, vec2, Align2, FontId, Rect, Sense};
use std::time::Instant;

pub(super) const WIDE: f32 = 250.0;
/// How long a call stays over the film.
const CALL: f32 = 2.2;

#[derive(Default)]
pub(super) struct Together {
    /// The panel is there.
    pub shown: bool,
    name: String,
    /// Typed by a guest, or given to the host.
    code: String,
    line: Option<corvio_net::Line>,
    pub room: Option<Room>,
    ready: Option<Receiver<SharedTrack>>,
    pub calls: Vec<(Instant, String, &'static str)>,
    /// What was given to whom from here.
    given: std::collections::HashMap<u64, u8>,
}

fn about(path: &Path) -> About {
    About {
        name: path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into(),
        bytes: std::fs::metadata(path).map_or(0, |m| m.len()),
    }
}

impl App {
    fn begin_room(&mut self, host: bool) {
        let ctx = self.ctx.clone();
        let wake = move || ctx.request_repaint();
        let film = self.movie.scene.as_ref().map(|s| about(&s.path));
        let r = &mut self.together;
        if host {
            r.room = Some(Room::open(&r.name, film.unwrap_or_default()));
            r.code.clear();
            r.line = Some(corvio_net::host(wake));
        } else {
            r.room = Some(Room::enter(&r.name));
            r.line = Some(corvio_net::join(&r.code, wake));
        }
        r.given.clear();
        self.status = String::new();
    }

    fn leave_room(&mut self) {
        let old = std::mem::take(&mut self.together);
        self.together.shown = old.shown;
        self.together.name = old.name;
    }

    /// Messages in and out. Runs whatever page is shown: a room goes on.
    pub(super) fn tick_room(&mut self) {
        use corvio_net::Event;
        let r = &mut self.together;
        let (Some(line), Some(room)) = (&r.line, &mut r.room) else {
            return;
        };
        let mut todo = Vec::new();
        let mut over = None;
        for e in line.events.try_iter() {
            match e {
                Event::Code(c) => r.code = c,
                Event::Came(_) => {}
                Event::Left(who) => {
                    room.left(who);
                    r.given.remove(&who);
                }
                Event::Got(who, bytes) => todo.extend(room.take_in(who, &bytes)),
                Event::Failed(why) => over = Some(why),
            }
        }
        for (to, bytes) in room.out.drain(..) {
            line.send(to, bytes);
        }
        for d in todo {
            match d {
                Do::Open(film) => self.follow_room(film),
                Do::Play(who) => self.hear_dub(who),
                Do::Call { who, what } => {
                    let name = self.together.room.as_ref().map(|r| r.name(who).to_string());
                    self.show_call(name.unwrap_or_default(), what);
                }
            }
        }
        if let Some(track) = self.together.ready.as_ref().and_then(|r| r.try_recv().ok()) {
            self.together.ready = None;
            if self.on_movie() {
                self.hear_whole(track);
            }
        }
        if let Some(why) = over {
            self.leave_room();
            self.status = format!("Room: {why}");
        }
    }

    /// The host is at another film: go there, if it is here.
    fn follow_room(&mut self, film: About) {
        self.together.given.clear();
        let here = self.movie.scene.as_ref().map(|s| about(&s.path));
        if film.name.is_empty() || here.as_ref() == Some(&film) {
            return;
        }
        let all = movie::scenes(&Self::scenes_dir());
        match all.into_iter().find(|p| about(p) == film) {
            Some(p) => self.open_scene(p),
            None => {
                // The name comes from someone else, so only its beginning.
                let name: String = film.name.chars().take(60).collect();
                self.status = format!("The room is at \"{name}\", which is not in your Scenes");
            }
        }
    }

    /// The host opened another scene.
    pub(super) fn tell_room_scene(&mut self) {
        let film = self.movie.scene.as_ref().map(|s| about(&s.path));
        if let (Some(room), Some(film)) = (&mut self.together.room, film) {
            if room.host && room.about != film {
                room.go_to(film);
                self.together.given.clear();
            }
        }
    }

    fn same_scene(&self) -> bool {
        let here = self.movie.scene.as_ref().map(|s| about(&s.path));
        let room = self.together.room.as_ref();
        here.is_some() && here.as_ref() == room.map(|r| &r.about)
    }

    fn show_call(&mut self, name: String, what: usize) {
        let calls = &mut self.together.calls;
        calls.retain(|c| c.0.elapsed().as_secs_f32() < CALL);
        // Nobody can cover the film with them.
        if calls.len() < 8 {
            calls.push((Instant::now(), name, CALLS[what]));
        }
    }

    /// Someone's dub, or everyone's in one.
    fn hear_dub(&mut self, who: Option<u64>) {
        if self.singing.is_some() || !self.same_scene() {
            return;
        }
        let (Some(room), Some(s)) = (&self.together.room, &self.movie.scene) else {
            return;
        };
        let voices = match who {
            Some(w) => room.dubs.get(&w).cloned().unwrap_or_default(),
            None => {
                let part = |l: &scene::Line| s.cast.iter().position(|c| *c == l.who).unwrap_or(0);
                room.together(&s.lines.iter().map(part).collect::<Vec<_>>())
            }
        };
        let of = |v: Voice| {
            let l = s.lines.get(v.line)?;
            Some(((l.start, l.end), v))
        };
        let (spans, voices): (Vec<_>, Vec<Voice>) = voices.into_iter().filter_map(of).unzip();
        if voices.is_empty() {
            return;
        }
        let track = s.track.clone();
        let (tx, rx) = channel();
        self.together.ready = Some(rx);
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let takes: Vec<_> = voices
                .iter()
                .map(|v| scene::change(&v.take, v.voice))
                .collect();
            let _ = tx.send(Arc::new(scene::dub(&track.original, &spans, &takes)));
            ctx.request_repaint();
        });
    }

    pub(super) fn room_panel(&mut self, ui: &mut egui::Ui) {
        let t = th();
        ui.spacing_mut().item_spacing = vec2(6.0, 8.0);
        if self.together.room.is_none() {
            if self.together.name.is_empty() {
                self.together.name.clone_from(&self.my_name);
            }
            let r = &mut self.together;
            let field = |ui: &mut egui::Ui, v: &mut String, name: &str, long: usize| {
                let e = egui::TextEdit::singleline(v)
                    .hint_text(name)
                    .char_limit(long);
                let e = ui.add(e.desired_width(f32::INFINITY));
                let name = name.to_string();
                e.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, &name)
                });
            };
            field(ui, &mut r.name, "Your name", 24);
            let film = self.movie.scene.is_some();
            let can = !self.together.name.trim().is_empty();
            let k = Key::new("Host this scene").min_size(vec2(ui.available_width(), 30.0));
            let host = ui.add_enabled(can && film, k).clicked();
            ui.add_space(10.0);
            field(ui, &mut self.together.code, "Code", 200);
            let code = !self.together.code.trim().is_empty();
            let k = Key::new("Join").min_size(vec2(ui.available_width(), 30.0));
            let join = ui.add_enabled(can && code, k).clicked();
            ui.add_space(6.0);
            let note = "Others in the room can see your internet address.";
            ui.label(RichText::new(note).size(12.0).color(t.weak));
            if host || join {
                self.begin_room(host);
            }
            return;
        }

        let same = self.same_scene();
        let said = self.movie.said.iter().flatten().count();
        let (mut hear, mut leave, mut share, mut call) = (None, false, false, None);
        let mut give = None;
        let r = &self.together;
        let room = r.room.as_ref().unwrap();
        let waiting = room.people.is_empty() || room.host && r.code.is_empty();
        ui.horizontal(|ui| {
            if waiting {
                ui.spinner();
                ui.label(RichText::new("Connecting").color(t.weak));
            } else if room.host && ui.key("Copy code").clicked() {
                ui.ctx().copy_text(r.code.clone());
            }
            leave = ui.key("Leave").clicked();
        });
        ui.add_space(4.0);
        for p in &room.people {
            let dub = room.dubs.contains_key(&p.id);
            let size = vec2(ui.available_width(), 46.0);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let me = p.id == room.me;
            if dub {
                let k =
                    Rect::from_center_size(rect.left_center() + vec2(15.0, 0.0), Vec2::splat(28.0));
                let name = format!("Hear {}", p.name);
                let mut own = ui.new_child(egui::UiBuilder::new().max_rect(k));
                let key = crate::hud::round_key(&mut own, Icon::Play, &name, 28.0, t.you);
                if key.clicked() {
                    hear = Some(Some(p.id));
                }
            }
            let at = rect.min + vec2(38.0, if dub { 3.0 } else { 13.0 });
            let ink = if me { t.you } else { t.lit };
            let painter = ui.painter().clone();
            one_line(&painter, at, rect.width() - 74.0, &p.name, 15.0, ink);
            if p.stars > 0 {
                let c = Align2::RIGHT_TOP;
                let at = pos2(rect.right() - 4.0, rect.top() + 3.0);
                painter.text(at, c, p.stars, FontId::proportional(15.0), t.song);
            }
            if !dub || me {
                continue;
            }
            // Five lamps to give.
            let given = r.given.get(&p.id).copied().unwrap_or(0);
            for n in 1..=5u8 {
                let c = pos2(rect.left() + 31.0 + n as f32 * 16.0, rect.bottom() - 11.0);
                let b = Rect::from_center_size(c, Vec2::splat(16.0));
                let k = ui.interact(b, ui.id().with((p.id, n)), Sense::click());
                let name = format!("{n} for {}", p.name);
                k.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
                let on = n <= given || k.hovered();
                let ink = if on {
                    t.song
                } else {
                    t.weak.gamma_multiply(0.4)
                };
                painter.circle_filled(c, 4.5, ink);
                if k.clicked() {
                    give = Some((p.id, n));
                }
            }
        }
        if room.dubs.len() > 1 && ui.key("Hear all as one").clicked() {
            hear = Some(None);
        }
        if same {
            let k = Key::new("Show my dub").min_size(vec2(ui.available_width(), 32.0));
            let k = if said > 0 { k.fill(t.you) } else { k };
            share = ui.add_enabled(said > 0 && !waiting, k).clicked();
        }
        if !waiting {
            ui.horizontal(|ui| {
                ui.visuals_mut().button_frame = false;
                for (i, c) in CALLS.iter().enumerate() {
                    if ui.key(*c).clicked() {
                        call = Some(i);
                    }
                }
            });
        }

        if let Some(what) = call {
            if let Some(room) = &mut self.together.room {
                room.call(what);
            }
            self.show_call(String::new(), what);
        }
        if let (Some((who, n)), Some(room)) = (give, &mut self.together.room) {
            room.give(who, n);
            self.together.given.insert(who, n);
        }
        if share {
            let voice = |(line, d): (usize, &Option<Said>)| {
                let d = d.as_ref()?;
                Some(Voice {
                    line,
                    take: d.take.clone(),
                    voice: d.voice,
                })
            };
            let voices = self.movie.said.iter().enumerate().filter_map(voice);
            let voices = voices.collect();
            if let Some(room) = &mut self.together.room {
                room.show(voices);
            }
        }
        if let Some(who) = hear {
            if let Some(room) = self.together.room.as_mut().filter(|r| r.host) {
                // What the host plays, everyone hears.
                room.play(who);
            }
            self.hear_dub(who);
        }
        if leave {
            self.leave_room();
        }
    }

    /// Calls rise over the film and fade.
    pub(super) fn draw_calls(&self, p: &egui::Painter, film: Rect) {
        let t = th();
        for (i, (since, name, what)) in self.together.calls.iter().enumerate() {
            let f = since.elapsed().as_secs_f32() / CALL;
            if f >= 1.0 {
                continue;
            }
            let x = film.left() + film.width() * (0.14 + 0.24 * (i % 4) as f32);
            let y = film.bottom() - 30.0 - f * film.height() * 0.45;
            let fade = (3.0 - 3.0 * f).min(1.0);
            let c = Align2::CENTER_CENTER;
            let font = widgets::lyric_font(24.0);
            let ink = t.song.gamma_multiply(fade);
            let dark = Color32::BLACK.gamma_multiply(fade * 0.8);
            p.text(pos2(x + 1.0, y + 1.5), c, what, font.clone(), dark);
            p.text(pos2(x, y), c, what, font, ink);
            let small = FontId::proportional(12.0);
            let ink = t.lit.gamma_multiply(fade);
            p.text(pos2(x, y + 20.0), c, name, small, ink);
            p.ctx().request_repaint();
        }
    }
}
