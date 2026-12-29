//! The Words page: the song's lyrics, what a word means, and what was saved
//! to come back later. Words singers meet are in the dictionary already.

use super::*;

const ALL: &str = include_str!("../../assets/words.txt");

/// Group, word and meaning.
fn all() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    ALL.lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
        let mut p = l.splitn(3, " | ");
        Some((p.next()?, p.next()?, p.next()?))
    })
}

fn small(text: impl Into<String>) -> RichText {
    RichText::new(text).size(12.0).weak()
}

impl App {
    pub(super) fn words_screen(&mut self, ctx: &egui::Context) {
        let gap = if th().simple { 10 } else { 6 };
        let around = |left, right| {
            let m = egui::Margin {
                left,
                right,
                top: gap,
                bottom: gap,
            };
            egui::Frame::new().fill(th().back()).inner_margin(m)
        };
        let wide = ctx.screen_rect().width();
        egui::SidePanel::right("words saved")
            .exact_width((wide * 0.26).clamp(220.0, 320.0))
            .resizable(false)
            .frame(around(0, gap))
            .show_separator_line(false)
            .show(ctx, |ui| {
                let due = self.due_cards.len();
                let count = |ui: &mut egui::Ui| {
                    if due > 0 {
                        ui.label(small(format!("{due} due")));
                    }
                };
                section(ui, "Saved", count, |ui| self.saved_view(ui));
            });
        if self.song.is_some() {
            egui::SidePanel::left("words lyrics")
                .exact_width(wide * 0.36)
                .resizable(false)
                .frame(around(gap, 0))
                .show_separator_line(false)
                .show(ctx, |ui| {
                    section(ui, "Lyrics", |_| {}, |ui| self.lyrics_view(ui));
                });
        }
        egui::CentralPanel::default()
            .frame(around(gap, gap))
            .show(ctx, |ui| {
                section(
                    ui,
                    "Dictionary",
                    |_| {},
                    |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false; 2])
                            .show(ui, |ui| self.dictionary_view(ui));
                    },
                );
            });
    }

    /// Look a word up: one of the line, or any other.
    fn dictionary_view(&mut self, ui: &mut egui::Ui) {
        let line = self.selected.filter(|&i| i < self.lyrics.lines.len());
        let mut find = self.lookup_word.clone().unwrap_or_default();
        if ui
            .add(
                egui::TextEdit::singleline(&mut find)
                    .hint_text("Word")
                    .desired_width(f32::INFINITY),
            )
            .changed()
        {
            self.lookup_word = Some(find.clone()).filter(|w| !w.is_empty());
        }
        if let Some(i) = line {
            let text = self.lyrics.lines[i].text.clone();
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.visuals_mut().button_frame = false;
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                ui.spacing_mut().button_padding.x = 5.0;
                for w in tokenize(&text) {
                    let on = self.lookup_word.as_deref() == Some(w.as_str());
                    if ui.add(Key::new(&w).on(on).ink(th().song)).clicked() {
                        self.note_word = w.clone();
                        self.lookup_word = Some(w);
                    }
                }
            });
            if let Some(r) = roman::romanise(&text) {
                ui.label(small(r));
            }
        }
        ui.add_space(8.0);
        let find = self.lookup_word.clone().unwrap_or_default();
        let find = find.trim();
        if !find.is_empty() {
            self.meaning(ui, find);
        }

        // Words singers meet, narrowed down to what is typed.
        let low = find.to_lowercase();
        let exact = all().any(|w| w.1.to_lowercase() == low);
        let fits = |w: &str| !exact && w.to_lowercase().contains(&low);
        let mut last = "";
        let names = (ui.available_width() * 0.3).clamp(90.0, 130.0);
        for (group, word, text) in all().filter(|w| fits(w.1)) {
            if group != last {
                ui.add_space(if last.is_empty() { 0.0 } else { 10.0 });
                ui.label(small(group));
                last = group;
            }
            let size = Vec2::new(ui.available_width(), 23.0);
            let (r, resp) = ui.allocate_exact_size(size, egui::Sense::click());
            let kind = egui::WidgetType::Button;
            resp.widget_info(|| egui::WidgetInfo::labeled(kind, true, word));
            if !ui.is_rect_visible(r) {
                continue;
            }
            let near = resp.hovered() || resp.has_focus();
            let ink = if near { th().lit } else { th().text };
            let p = ui.painter();
            wall::one_line(p, r.min + Vec2::new(0.0, 3.0), names, word, 13.5, ink);
            let at = r.min + Vec2::new(names + 8.0, 4.0);
            let room = r.width() - names - 26.0;
            wall::one_line(p, at, room, text, 12.5, th().weak);
            if self.card_fronts.contains(word) {
                p.circle_filled(r.right_center() - Vec2::new(8.0, 0.0), 2.5, th().you);
            }
            if resp.clicked() {
                self.lookup_word = Some(word.into());
            }
        }
        if let Some(i) = line {
            ui.add_space(14.0);
            self.notes_view(ui, i);
        }
    }

    /// One word: what it means, how it is said, and a key to save it.
    fn meaning(&mut self, ui: &mut egui::Ui, word: &str) {
        let own = all().find(|w| w.1.eq_ignore_ascii_case(word));
        let dict = self.dict.clone();
        let entries = dict.as_ref().map(|d| d.lookup(word)).unwrap_or_default();
        let gloss = entries.first().and_then(|e| e.glosses.first());
        let back = own.map(|w| w.2.to_string()).or_else(|| gloss.cloned());
        ui.horizontal(|ui| {
            ui.label(RichText::new(word).size(17.0).color(th().lit));
            let said = roman::romanise(word);
            let ipa = entries.iter().find_map(|e| e.ipa.clone());
            for s in said.into_iter().chain(ipa) {
                ui.label(small(s));
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if self.card_fronts.contains(own.map_or(word, |w| w.1)) {
                    ui.label(small("Saved").color(th().you));
                } else if let Some(back) = &back {
                    if ui.key("Save").clicked() {
                        self.add_card(own.map_or(word, |w| w.1), back);
                    }
                }
            });
        });
        if let Some(w) = own {
            ui.label(w.2);
        }
        for e in entries.iter().take(4) {
            ui.label(small(&e.pos));
            for g in e.glosses.iter().take(3) {
                ui.label(g);
            }
        }
        if own.is_none() && entries.is_empty() {
            let why = match dict {
                Some(_) => "Not in dictionary",
                None => "No dictionary loaded",
            };
            ui.horizontal(|ui| {
                ui.label(small(why));
                if dict.is_none() && ui.key("Load dictionary").clicked() {
                    self.load_dictionary_dialog();
                }
            });
        }
        ui.add_space(12.0);
    }

    fn add_card(&mut self, front: &str, back: &str) {
        let song = self.song.as_ref().and_then(|s| s.id);
        let Some(st) = &self.store else { return };
        match st.add_card(song, front, back) {
            Ok(_) => self.refresh_review(),
            Err(e) => self.status = format!("Could not save the word: {e}"),
        }
    }

    /// What was written about a line.
    fn notes_view(&mut self, ui: &mut egui::Ui, i: usize) {
        ui.label(small(format!("Notes on line {}", i + 1)));
        let mut delete = None;
        for a in self.annotations.iter().filter(|a| a.line_index == i as i64) {
            ui.horizontal(|ui| {
                ui.visuals_mut().button_frame = false;
                let word = a.word.as_deref().filter(|w| !w.is_empty());
                let head = word.map_or(a.kind.clone(), |w| format!("{}, {w}", a.kind));
                ui.label(small(head).color(th().song));
                ui.label(&a.text);
                if ui.add(Key::icon(Icon::Close, "Delete note")).clicked() {
                    delete = Some(a.id);
                }
            });
        }
        if let (Some(id), Some(st)) = (delete, &self.store) {
            let _ = st.delete_annotation(id);
            self.reload_song_data();
        }
        let song = self.song.as_ref().and_then(|s| s.id);
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("note_kind")
                .width(96.0)
                .selected_text(&self.note_kind)
                .show_ui(ui, |ui| {
                    for k in ANNOTATION_KINDS {
                        ui.selectable_value(&mut self.note_kind, k.to_string(), k);
                    }
                });
            let word = egui::TextEdit::singleline(&mut self.note_word);
            ui.add(word.hint_text("Word").desired_width(80.0));
            let ok = song.is_some() && !self.note_text.trim().is_empty();
            let room = (ui.available_width() - 62.0).max(60.0);
            let text = egui::TextEdit::singleline(&mut self.note_text);
            let r = ui.add(text.hint_text("Note").desired_width(room));
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let save = ui.add_enabled(ok, Key::new("Add")).clicked();
            if let (true, Some(st), Some(id)) = (ok && (save || enter), &self.store, song) {
                let word = Some(self.note_word.trim()).filter(|w| !w.is_empty());
                let text = self.note_text.trim();
                let _ = st.add_annotation(id, i as i64, word, &self.note_kind, text);
                self.note_text.clear();
                self.reload_song_data();
            }
        });
    }

    /// What is due today: a word on a card, and lines to sing again.
    fn saved_view(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("saved")
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                self.card_view(ui);
                if !self.due_lines.is_empty() {
                    ui.add_space(16.0);
                    ui.label(small("Lines to sing again"));
                }
                let mut open = None;
                for d in &self.due_lines {
                    let best = format!("{:.0}", d.progress.best_score);
                    let r = widgets::row(ui, &d.text, &best, false);
                    let whose = format!("{}, {}", d.song.artist, d.song.title);
                    if r.on_hover_text(whose).clicked() {
                        open = Some((d.song.clone(), d.line as usize));
                    }
                }
                if let Some((song, line)) = open {
                    self.practise_line(&song, line);
                }
                ui.add_space(16.0);
                ui.label(small("New card"));
                for (text, hint) in [
                    (&mut self.card_front, "Front"),
                    (&mut self.card_back, "Back"),
                ] {
                    let edit = egui::TextEdit::singleline(text).hint_text(hint);
                    ui.add(edit.desired_width(f32::INFINITY));
                }
                let (front, back) = (self.card_front.trim(), self.card_back.trim());
                let ok = !front.is_empty() && !back.is_empty();
                if ui.add_enabled(ok, Key::new("Add card")).clicked() {
                    let (front, back) = (front.to_string(), back.to_string());
                    self.add_card(&front, &back);
                    self.card_front.clear();
                    self.card_back.clear();
                }
            });
    }

    fn card_view(&mut self, ui: &mut egui::Ui) {
        let Some(card) = self.due_cards.first().cloned() else {
            let n = self.store.as_ref().and_then(|s| s.card_count().ok());
            let n = library::count(n.unwrap_or(0) as usize, "card");
            ui.label(small(format!("{n}, none due")));
            return;
        };
        let (mut grade, mut delete) = (None, false);
        well(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add_space(8.0);
            ui.label(RichText::new(&card.front).size(18.0));
            if self.card_revealed {
                ui.label(&card.back);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.visuals_mut().button_frame = false;
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.spacing_mut().button_padding.x = 6.0;
                if !self.card_revealed {
                    self.card_revealed = ui.key("Show answer").clicked();
                    return;
                }
                for (name, q) in [("Again", 1u8), ("Hard", 3), ("Good", 4), ("Easy", 5)] {
                    if ui.key(name).clicked() {
                        grade = Some(q);
                    }
                }
                delete = ui.add(Key::icon(Icon::Close, "Delete card")).clicked();
            });
        });
        if grade.is_none() && !delete {
            return;
        }
        if let Some(st) = &self.store {
            let _ = match grade {
                Some(q) => st.review_card(&card, q, srs::now()).map(|_| ()),
                None => st.delete_card(card.id),
            };
        }
        self.due_cards.remove(0);
        self.card_revealed = false;
        if delete {
            self.refresh_review();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;

    #[test]
    fn a_word_is_found_saved_once_and_comes_up_again() {
        let n = all().count();
        let mut names: Vec<_> = all().map(|w| w.1).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), n, "a word is there twice");
        let mut look = Look::new();
        look.run("click:Learn;click:Words;wait:0.1");
        assert!(look.shows("Twang"), "without a song the words are there");
        look.app.state_mut().app().lookup_word = Some("vibrato".into());
        look.run("wait:0.1;click:Save;wait:0.1");
        assert!(!look.shows("Twang") && look.shows("Saved"));
        assert!(look.shows("1 due"));
        look.run("click:Show answer;wait:0.1;click:Good;wait:0.1");
        assert!(look.shows("1 card, none due"));
    }
}
