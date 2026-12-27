//! The marked parts of a song, in the Player's display: play one slowly, and
//! "Got it" or "Again" decide the next speed.

use super::*;
use corvio_core::practice::trainer::{self, Marked};
use egui::{vec2, Rect};

#[derive(Default)]
pub(super) struct Trainer {
    pub open: bool,
    pub parts: Vec<Marked>,
    chosen: Option<usize>,
}

impl App {
    /// Those of the song that has just been opened.
    pub(super) fn load_parts(&mut self) {
        let id = self.song.as_ref().and_then(|s| s.id);
        let text = id.and_then(|id| {
            let st = self.store.as_ref()?;
            st.setting(&format!("parts_{id}")).ok().flatten()
        });
        self.trainer.parts = trainer::read(&text.unwrap_or_default());
    }

    fn save_parts(&mut self) {
        let id = self.song.as_ref().and_then(|s| s.id);
        if let (Some(st), Some(id)) = (&self.store, id) {
            let text = trainer::write(&self.trainer.parts);
            if st.set_setting(&format!("parts_{id}"), &text).is_err() {
                self.status = "The parts could not be saved.".into();
            }
        }
    }

    /// The part that is being repeated. Another loop is not that part.
    pub(super) fn part_now(&self) -> Option<usize> {
        let i = self.trainer.chosen?;
        let p = self.trainer.parts.get(i)?;
        (self.looped() == Some((p.start, p.end))).then_some(i)
    }

    /// From its beginning, at its own speed.
    fn play_part(&mut self, i: usize) {
        let p = &self.trainer.parts[i];
        let (start, end, speed) = (p.start, p.end, p.speed);
        self.trainer.chosen = Some(i);
        self.climb = None;
        self.loop_line = false;
        self.ab = [Some(start), Some(end)];
        self.apply_loop();
        self.change_speed(speed as f64 / 100.0);
        self.seek_secs(start);
        self.send(Command::Play);
    }

    fn keep_loop(&mut self) {
        let Some(span) = self.looped() else { return };
        let line = self.lyrics.line_at(span.0 + 0.05);
        let name = line.map(|i| self.lyrics.lines[i].text.trim().to_string());
        let name = name.filter(|n| !n.is_empty());
        let name = name.unwrap_or_else(|| format!("Part {}", self.trainer.parts.len() + 1));
        self.trainer.parts.push(Marked::new(name, span));
        self.trainer
            .parts
            .sort_by(|a, b| a.start.total_cmp(&b.start));
        let own = |p: &Marked| (p.start, p.end) == span;
        let i = self.trainer.parts.iter().position(own);
        self.save_parts();
        if let Some(i) = i {
            self.play_part(i);
        }
    }

    pub(super) fn parts_key(&mut self, ui: &mut egui::Ui) {
        let r = ui.switch(&mut self.trainer.open, "Parts");
        r.on_hover_text("Tricky parts, slowly at first");
    }

    pub(super) fn parts_view(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt("parts"));
        ui.add_space(8.0);
        let now = self.part_now();
        let (mut keep, mut save, mut delete, mut answer) = (false, false, false, None);
        let tall = 44.0;
        ui.horizontal(|ui| {
            ui.set_height(tall);
            let Some(i) = now else {
                let k = Key::new("Keep loop").min_size(vec2(110.0, tall));
                let r = ui.add_enabled(self.looped().is_some(), k);
                let r = r.on_disabled_hover_text("Set a loop first");
                keep = r.on_hover_text("As a part of this song").clicked();
                return;
            };
            let size = vec2(92.0, tall);
            for (name, well, tip) in [
                ("Again", false, "5% slower"),
                ("Got it", true, "10% faster, up to 100%"),
            ] {
                let mut k = Key::new(name).text(16.0).min_size(size);
                if well {
                    k = k.fill(th().you);
                }
                if ui.add(k).on_hover_text(tip).clicked() {
                    answer = Some(well);
                }
            }
            let speed = format!("{:.0}%", self.speed * 100.0);
            ui.label(RichText::new(speed).size(24.0).color(th().song));
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.menu_button("Delete", |ui| {
                    if ui.key("Delete this part").clicked() {
                        delete = true;
                        ui.close_menu();
                    }
                });
                let name = &mut self.trainer.parts[i].name;
                let edit = egui::TextEdit::singleline(name).char_limit(80);
                let r = ui.add(edit.desired_width(ui.available_width().min(220.0)));
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, "Name of the part")
                });
                save = r.lost_focus();
            });
        });
        ui.add_space(8.0);
        let mut play = None;
        egui::ScrollArea::vertical()
            .id_salt("parts")
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for (i, p) in self.trainer.parts.iter().enumerate() {
                    let at = widgets::fmt_time(p.start);
                    let how = match p.reached {
                        0 => at,
                        n => format!("{n}%   {at}"),
                    };
                    let r = widgets::row(ui, &p.name, &how, now == Some(i));
                    if r.on_hover_text("Play it slowly, again and again").clicked() {
                        play = Some(i);
                    }
                }
            });
        if keep {
            self.keep_loop();
        }
        if let (Some(i), Some(well)) = (now, answer) {
            let at = (self.speed * 100.0).round() as u32;
            let p = &mut self.trainer.parts[i];
            if well {
                p.got_it(at);
            } else {
                p.again(at);
            }
            save = true;
            play = Some(i);
        }
        if let (Some(i), true) = (now, save) {
            let p = &mut self.trainer.parts[i];
            if p.name.trim().is_empty() {
                p.name = format!("Part {}", i + 1);
            }
            self.save_parts();
        }
        if let (Some(i), true) = (now, delete) {
            self.trainer.parts.remove(i);
            self.save_parts();
            self.no_loop();
        } else if let Some(i) = play {
            self.play_part(i);
        }
    }

    /// A part's speed is for that part only.
    pub(super) fn leave_part(&mut self) {
        if self.trainer.chosen.take().is_some() {
            self.change_speed(1.0);
        }
    }

    /// Play on.
    pub(super) fn no_loop(&mut self) {
        self.leave_part();
        self.loop_line = false;
        self.ab = [None; 2];
        self.apply_loop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;

    #[test]
    fn a_part_is_kept_and_its_speed_follows_the_answers() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!(
            "open:{};click:Player;click:Parts;wait:0.2",
            demo.display()
        ));
        {
            let state = look.app.state();
            let mut app = state.app();
            app.set_ab(0, Some(6.0));
            app.set_ab(1, Some(8.0));
        }
        look.run("wait:0.1;click:Keep loop;wait:0.1");
        let seen = |look: &Look| {
            let state = look.app.state();
            let app = state.app();
            let p = &app.trainer.parts[0];
            (app.speed, p.speed, p.reached, app.is_playing())
        };
        assert_eq!(seen(&look), (0.6, 60, 0, true));
        look.run("click:Got it;wait:0.1;click:Got it;wait:0.1;click:Again;wait:0.1");
        assert_eq!(seen(&look), (0.75, 75, 70, true));
        look.run("click:No loop;wait:0.1");
        {
            let state = look.app.state();
            let mut app = state.app();
            assert!(app.part_now().is_none() && app.speed == 1.0);
            // As when the song is opened the next day.
            let before = app.trainer.parts.clone();
            app.load_parts();
            assert_eq!(app.trainer.parts, before);
            app.play_part(0);
            assert_eq!((app.speed, app.part_now()), (0.75, Some(0)));
            // Another loop is not this part.
            app.set_ab(1, Some(9.0));
            assert!(app.part_now().is_none());
        }
    }
}
