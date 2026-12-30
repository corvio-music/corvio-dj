//! Learn, Course and Videos: the levels and lessons, what is due today, the
//! drills and their results. What is in the course and how it is judged is in
//! core `practice/course.rs`; a drill runs on the board of the warm-up.

use super::shell::learn_colour;
use super::*;
use crate::hud;
use corvio_core::practice::course::{self, Drill, Mark, Progress, LEVELS, VIDEOS};
use egui::{vec2, Align2, FontId};

const KEPT: &str = "course";

#[derive(Default)]
pub(super) struct Course {
    /// Read from the store when it is first needed.
    progress: Option<Progress>,
    /// The lesson that is open; none for the one that comes next.
    lesson: Option<usize>,
    /// What is still to come of today, by its place in the course.
    queue: Vec<usize>,
    /// Drills from before, sung without seeing the own pitch.
    again: Vec<usize>,
    slow: bool,
    /// The drill that is over, and how it went.
    pub result: Option<(usize, Mark)>,
}

pub(super) fn drill(i: usize) -> (usize, &'static Drill) {
    course::drills().nth(i).expect("a drill of the course")
}

/// A row that opens a page in the browser.
pub(super) fn link_row(ui: &mut egui::Ui, name: &str, who: &str, link: impl FnOnce() -> String) {
    let t = th();
    let size = vec2(ui.available_width(), 40.0);
    let (r, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Link, true, name));
    let near = resp.hovered() || resp.has_focus();
    widgets::row_back(ui, r, 0, false, near);
    let ink = if near { t.lit } else { t.text };
    let p = ui.painter().with_clip_rect(r);
    let left = Align2::LEFT_CENTER;
    let at = r.left_top() + vec2(8.0, 12.0);
    p.text(at, left, name, FontId::proportional(14.0), ink);
    let at = r.left_top() + vec2(8.0, 29.0);
    p.text(at, left, who, FontId::proportional(11.5), t.weak);
    if resp.on_hover_text("Opens in the browser").clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(link()));
    }
}

fn video_row(ui: &mut egui::Ui, v: &course::Video) {
    let who = format!("{}, {} min", v.who, v.minutes);
    link_row(ui, v.name, &who, || {
        format!("https://www.youtube.com/watch?v={}", v.id)
    });
}

impl App {
    fn progress(&mut self) -> &mut Progress {
        let store = &self.store;
        self.course.progress.get_or_insert_with(|| {
            let text = store.as_ref().and_then(|s| s.setting(KEPT).ok()?);
            Progress::read(&text.unwrap_or_default())
        })
    }

    /// A drill was sung to its end.
    pub(super) fn drill_over(&mut self, i: usize, mark: Mark) {
        // Slowed down it is practice; it counts at its own speed.
        if !self.course.slow {
            let text = {
                let p = self.progress();
                p.note(drill(i).1, &mark, srs::now());
                p.write()
            };
            let kept = self.store.as_ref().map(|s| s.set_setting(KEPT, &text));
            if let Some(Err(e)) = kept {
                self.status = format!("The result was not saved: {e}");
            }
        }
        self.course.result = Some((i, mark));
    }

    fn begin_drill(&mut self, i: usize, slow: bool) {
        self.course.slow = slow;
        self.course.result = None;
        self.course.lesson = Some(drill(i).0);
        self.course.queue.retain(|q| *q != i);
        let blind = self.course.again.contains(&i);
        self.start_drill(i, slow, blind);
    }

    pub(super) fn course_screen(&mut self, ui: &mut egui::Ui) {
        self.tick_warm();
        let side = egui::Frame::new().inner_margin(egui::Margin {
            left: 6,
            ..Default::default()
        });
        egui::SidePanel::right("course")
            .exact_width(268.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(side)
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| self.course_levels(ui))
            });
        if self.warm_running() || self.course.result.is_some() {
            self.drill_view(ui);
        } else {
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .show(ui, |ui| self.lesson_view(ui));
        }
    }

    /// Today, and the way through the levels.
    fn course_levels(&mut self, ui: &mut egui::Ui) {
        let t = th();
        let (new, again) = self.progress().today(srs::now());
        let next = self.progress().next().map(|i| drill(i).0);
        let open = self.course.lesson.or(next).unwrap_or(0);
        let running = self.warm_running();
        let mut start = false;
        section(
            ui,
            "Today",
            |_| {},
            |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                let row = |ui: &mut egui::Ui, name: &str, n: usize| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(name).weak());
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            ui.label(n.to_string());
                        });
                    });
                };
                row(ui, "New drills", new.len());
                row(ui, "From before", again.len());
                let k = Key::new("Start today").fill(learn_colour()).text(16.0);
                let k = k.min_size(vec2(ui.available_width(), 40.0));
                let any = !running && !(new.is_empty() && again.is_empty());
                start = ui.add_enabled(any, k).clicked();
            },
        );
        ui.add_space(6.0);
        let mut n = 0;
        let mut go = None;
        for level in LEVELS {
            let mut passed = 0;
            let mut of = 0;
            let rows: Vec<_> = level
                .lessons
                .iter()
                .map(|l| {
                    let p = self.progress();
                    let good = l.drills.iter().filter(|d| p.passed(d)).count();
                    passed += good;
                    of += l.drills.len();
                    (l.name, good, l.drills.len())
                })
                .collect();
            section(
                ui,
                level.name,
                |ui| {
                    ui.label(RichText::new(format!("{passed} of {of}")).size(12.0).weak());
                },
                |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (name, good, of) in rows {
                        let size = vec2(ui.available_width(), 27.0);
                        let (r, resp) = ui.allocate_exact_size(size, egui::Sense::click());
                        let on = n == open;
                        let kind = egui::WidgetType::SelectableLabel;
                        resp.widget_info(|| egui::WidgetInfo::selected(kind, true, on, name));
                        widgets::row_back(ui, r, n, on, resp.hovered() || resp.has_focus());
                        let p = ui.painter();
                        // Half a lesson is half a lamp's worth: one for each.
                        for k in 0..of {
                            let x = r.right() - 10.0 - (of - 1 - k) as f32 * 14.0;
                            widgets::lamp(p, egui::pos2(x, r.center().y), k < good);
                        }
                        let ink = if on { t.lit } else { t.text };
                        let at = r.left_center() + vec2(8.0, 0.0);
                        p.text(
                            at,
                            Align2::LEFT_CENTER,
                            name,
                            FontId::proportional(14.0),
                            ink,
                        );
                        if resp.clicked() {
                            go = Some(n);
                        }
                        n += 1;
                    }
                },
            );
            ui.add_space(6.0);
        }
        let note = "Stop if it hurts or you feel dizzy. Rest a hoarse voice; \
                    see a doctor if it lasts two weeks.";
        ui.label(RichText::new(note).small().weak());
        if let Some(n) = go {
            self.stop_warm();
            self.course.result = None;
            self.course.queue.clear();
            self.course.lesson = Some(n);
        }
        if start {
            self.course.again = again.clone();
            self.course.queue = new.into_iter().chain(again).collect();
            self.begin_drill(self.course.queue[0], false);
        }
    }

    /// What a lesson is about, its drills, and lessons by others on it.
    fn lesson_view(&mut self, ui: &mut egui::Ui) {
        let t = th();
        let next = self.progress().next().map(|i| drill(i).0);
        let n = self.course.lesson.or(next).unwrap_or(0);
        let Some(lesson) = course::lessons().nth(n) else {
            return;
        };
        let mut go = None;
        section(
            ui,
            lesson.name,
            |_| {},
            |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.add_space(2.0);
                ui.label(RichText::new(lesson.aim).size(16.0).color(t.lit));
                ui.add_space(8.0);
                let of_lesson = course::drills().enumerate().filter(|(_, d)| d.0 == n);
                for (i, (_, d)) in of_lesson {
                    let size = vec2(ui.available_width(), 56.0);
                    let (r, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    let key = egui::Rect::from_min_size(
                        egui::pos2(r.right() - 92.0, r.center().y - 18.0),
                        vec2(84.0, 36.0),
                    );
                    let slow = egui::Rect::from_min_size(
                        egui::pos2(key.left() - 80.0, key.top()),
                        vec2(74.0, 36.0),
                    );
                    let p = ui.painter().with_clip_rect(r);
                    p.rect_filled(r, t.corner, t.over(t.well));
                    let left = Align2::LEFT_CENTER;
                    widgets::lamp(
                        &p,
                        r.left_center() + vec2(16.0, 0.0),
                        self.progress().passed(d),
                    );
                    let words = p.with_clip_rect(r.with_max_x(slow.left() - 8.0));
                    let at = r.left_center() + vec2(34.0, -11.0);
                    let name = words.text(at, left, d.ex.name, FontId::proportional(16.0), t.text);
                    let at = egui::pos2(name.right() + 12.0, at.y + 1.0);
                    words.text(at, left, d.ex.sound, FontId::proportional(14.0), t.you);
                    let best = self.progress().best(d).map(|b| format!("Best: {b}"));
                    let below = best.as_deref().unwrap_or(d.ex.tell);
                    let at = r.left_center() + vec2(34.0, 12.0);
                    words.text(at, left, below, FontId::proportional(13.0), t.weak);
                    let start = Key::new("Start").fill(learn_colour()).min_size(key.size());
                    let resp = ui.push_id(i, |ui| {
                        let a = ui
                            .put(slow, Key::new("Slower").min_size(slow.size()))
                            .clicked();
                        (a, ui.put(key, start).clicked())
                    });
                    match resp.inner {
                        (true, _) => go = Some((i, true)),
                        (_, true) => go = Some((i, false)),
                        _ => {}
                    }
                }
            },
        );
        ui.add_space(6.0);
        section(
            ui,
            "Videos",
            |_| {},
            |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let of = |v: &&course::Video| lesson.videos.contains(&v.id);
                    VIDEOS.iter().filter(of).for_each(|v| video_row(ui, v));
                });
            },
        );
        if let Some((i, slow)) = go {
            self.course.queue.clear();
            self.course.again.clear();
            self.begin_drill(i, slow);
        }
    }

    /// The board while a drill is sung, and afterwards with its result.
    fn drill_view(&mut self, ui: &mut egui::Ui) {
        let t = th();
        let result = self.course.result.clone();
        let size = vec2(ui.available_width(), 86.0);
        match &result {
            None => self.tell(ui, size),
            Some((i, m)) => {
                let (r, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                hud::glass(ui.painter(), r);
                let p = ui.painter().with_clip_rect(r);
                widgets::lamp(&p, r.left_center() + vec2(24.0, 0.0), m.passed);
                let at = r.left_center() + vec2(46.0, 0.0);
                let c = hud::glow(&p, at, Align2::LEFT_CENTER, &m.shown, 30.0, t.you);
                let name = drill(*i).1.ex.name;
                let name = match self.course.slow {
                    true => format!("{name}, slower"),
                    false => name.into(),
                };
                let at = egui::pos2(r.right() - 20.0, c.center().y);
                let font = FontId::proportional(16.0);
                p.text(at, Align2::RIGHT_CENTER, name, font, t.text);
            }
        }
        ui.add_space(6.0);
        let height = (ui.available_height() - 100.0).max(120.0);
        let blind = self.warm_blind();
        section(
            ui,
            "Drill",
            |ui| {
                if blind {
                    ui.label(RichText::new("Your pitch is shown afterwards").weak());
                }
            },
            |ui| self.voice_board(ui, vec2(ui.available_width(), height)),
        );
        ui.add_space(6.0);
        let mut go = None;
        let mut close = false;
        ui.horizontal(|ui| {
            let size = vec2(120.0, 42.0);
            let Some((i, _)) = result else {
                close = ui
                    .add(Key::new("Stop").fill(t.miss).min_size(size))
                    .clicked();
                return;
            };
            if ui.add(Key::new("Again").min_size(size)).clicked() {
                go = Some((i, false));
            }
            if ui.add(Key::new("Slower").min_size(size)).clicked() {
                go = Some((i, true));
            }
            // From today, or else the next of the course.
            let next = self.course.queue.first().copied().or(Some(i + 1));
            if let Some(n) = next.filter(|n| *n < course::drills().count()) {
                let name = format!("Next: {}", drill(n).1.ex.name);
                let k = Key::new(name).fill(learn_colour()).min_size(size);
                if ui.add(k).clicked() {
                    go = Some((n, false));
                }
            }
            close = ui.add(Key::new("Lesson").min_size(size)).clicked();
        });
        if close {
            self.stop_warm();
            self.course.result = None;
            self.course.queue.clear();
        }
        if let Some((i, slow)) = go {
            self.begin_drill(i, slow);
        }
    }

    /// Lessons by others, by what they are about.
    pub(super) fn videos_screen(&mut self, ui: &mut egui::Ui) {
        let mut topics: Vec<&str> = VIDEOS.iter().map(|v| v.topic).collect();
        topics.dedup();
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let n = ((ui.available_width() / 330.0) as usize).clamp(1, 3);
                ui.columns(n, |cols| {
                    // Each to the column that is shortest so far.
                    let mut long = vec![0; n];
                    for topic in topics {
                        let of = || VIDEOS.iter().filter(|v| v.topic == topic);
                        let c = (0..n).min_by_key(|c| long[*c]).unwrap_or(0);
                        long[c] += of().count() + 1;
                        let ui = &mut cols[c];
                        section(
                            ui,
                            topic,
                            |_| {},
                            |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    of().for_each(|v| video_row(ui, v));
                                });
                            },
                        );
                        ui.add_space(6.0);
                    }
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drill_waits_with_its_result_and_is_remembered() {
        let mut look = crate::look::Look::new();
        look.run("click:Learn;click:Course;wait:0.1;click:Start today;wait:0.2");
        {
            let state = look.app.state();
            let mut app = state.app();
            assert!(app.warm_running(), "{}", app.status);
            let good = Mark {
                score: 1.0,
                passed: true,
                shown: "3 of 3 breaths even".into(),
            };
            app.stop_warm();
            app.drill_over(0, good);
        }
        // It stays there until told to go on.
        look.wait(0.3);
        {
            let state = look.app.state();
            let mut app = state.app();
            assert!(!app.warm_running() && app.course.result.is_some());
            app.course.progress = None; // as after a new start
            assert!(app.progress().passed(drill(0).1));
        }
        look.run("click:Next: Quick breath;wait:0.2");
        assert!(look.app.state().app().warm_running());
        look.run("click:Lines;wait:0.1");
        assert!(!look.app.state().app().warm_running());
    }
}
