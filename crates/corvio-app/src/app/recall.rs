//! Recall, the third exercise of Learn: words of the line are hidden, and you
//! type or click them. It goes on from line to line by itself, and through the
//! song again with more hidden. It needs no microphone and no times.

use super::*;
use corvio_core::learn::gaps::{self, Gaps, Hide};

#[derive(Default)]
pub(super) struct Recall {
    /// The line in `gaps`, and its text, to notice new lyrics.
    line: Option<(usize, String)>,
    gaps: Gaps,
    hide: Hide,
    /// Goes up with every try, so that other words are hidden.
    turn: usize,
    typed: String,
    choices: Vec<String>,
    /// A wrong word was tried just now.
    miss: bool,
    /// Lines filled in without help, as far as `hide` goes.
    known: Vec<bool>,
    /// When the last word was filled in, until the next line is there.
    done: Option<std::time::Instant>,
    /// The same, but kept.
    ended: Option<std::time::Instant>,
    /// Nothing is left to ask.
    over: bool,
}

impl App {
    pub(super) fn recalling(&self) -> bool {
        self.way == Way::Learn && self.set.recall && self.practice.is_none()
    }

    /// The line to fill in, made anew when another is chosen.
    fn tick_recall(&mut self) {
        let i = self.selected.unwrap_or(0);
        let lines = &self.lyrics.lines;
        let r = &mut self.recall;
        let old = r.line.as_ref();
        let same_song = r.known.len() == lines.len()
            && old.is_some_and(|(k, text)| lines.get(*k).is_some_and(|l| l.text == *text));
        if !same_song {
            // Lines without words have nothing to ask.
            r.known = lines.iter().map(|l| !has_words(&l.text)).collect();
            r.hide = Hide::Gaps;
            r.line = None;
            r.gaps = Gaps::default();
        }
        if i >= lines.len() {
            return;
        }
        if !has_words(&lines[i].text) {
            // Such as a note for an instrumental start.
            if let Some(k) = gaps::next_line(i, &r.known) {
                self.selected = Some(k);
                self.start_recall(k);
            }
            return;
        }
        if self.recall.line.as_ref().is_none_or(|l| l.0 != i) {
            return self.start_recall(i);
        }
        let seen = |d: std::time::Instant| d.elapsed().as_secs_f64() > 0.5;
        if !self.recall.done.is_some_and(seen) {
            return;
        }
        let r = &mut self.recall;
        r.done = None;
        let next = gaps::next_line(i, &r.known).or_else(|| {
            // All known: once more from the top, with more hidden.
            r.hide = r.hide.harder()?;
            r.known = lines.iter().map(|l| !has_words(&l.text)).collect();
            gaps::next_line(lines.len() - 1, &r.known)
        });
        match next {
            Some(k) => {
                // The line just filled in may still be heard.
                self.selected = Some(k);
                self.start_recall(k);
            }
            None => self.recall.over = true,
        }
    }

    fn start_recall(&mut self, i: usize) {
        let r = &mut self.recall;
        let text = self.lyrics.lines[i].text.clone();
        r.turn += 1;
        r.gaps = Gaps::new(&text, r.hide, r.turn);
        r.line = Some((i, text));
        r.typed.clear();
        r.done = None;
        r.over = false;
        r.miss = false;
        self.new_choices();
    }

    fn new_choices(&mut self) {
        let r = &mut self.recall;
        let Some((i, _)) = r.line else { return };
        // Words from nearby lines are the ones to mix it up with.
        let lines = &self.lyrics.lines;
        let others: Vec<&str> = (1..6)
            .filter_map(|k| lines.get((i + k * 2) % lines.len()))
            .map(|l| l.text.as_str())
            .collect();
        r.choices = r.gaps.choices(&others.join(" "), 3);
    }

    /// Space: hear the line, or stop it. The Space that ends the last word is
    /// no wish to stop it.
    pub(super) fn hear_recall(&mut self) {
        let just_now = |t: std::time::Instant| t.elapsed().as_secs_f64() < 0.7;
        if self.recall.ended.is_some_and(just_now) {
            return;
        }
        match self.recall.line {
            _ if self.is_playing() => self.send(Command::Pause),
            Some((i, _)) if self.lyrics.span(i).is_some() => {
                self.loop_line = false;
                self.play_line(i);
            }
            _ => {}
        }
    }

    fn try_word(&mut self, word: &str, typed: bool) {
        let song = self.lyrics.plain_text();
        let r = &mut self.recall;
        let right = r.gaps.fill(word, typed, &song);
        r.miss = !right;
        r.typed.clear();
        if right {
            self.filled();
        }
    }

    /// A word was filled in or shown.
    fn filled(&mut self) {
        if !self.recall.gaps.done() {
            return self.new_choices();
        }
        let r = &mut self.recall;
        r.choices.clear();
        r.done = Some(std::time::Instant::now());
        r.ended = r.done;
        let clean = r.gaps.shown + r.gaps.wrong == 0;
        let Some((i, _)) = r.line else { return };
        r.known[i] = clean;
        if clean && r.hide == Hide::All {
            self.lamps.entry(i as i64).or_default().words = true;
            let id = self.song.as_ref().and_then(|s| s.id);
            if let (Some(st), Some(id)) = (&self.store, id) {
                let _ = st.light_words(id, i as i64);
            }
        }
        if self.lyrics.span(i).is_some() {
            self.loop_line = false;
            self.play_line(i);
        }
    }

    /// The line with its gaps, the box to type in and the words to click.
    pub(super) fn recall_board(&mut self, ui: &mut egui::Ui, size: Vec2) {
        self.tick_recall();
        let t = th();
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        ui.painter().rect_filled(rect, t.corner, t.well);
        self.recall_steps(ui, rect.shrink2(Vec2::new(16.0, 12.0)));
        let r = &self.recall;
        let Some((at_line, line)) = r.line.clone().filter(|_| !r.gaps.words.is_empty()) else {
            return;
        };
        let next = r.gaps.next();
        // One long string with a mark for each gap, laid out by egui so that
        // long lines wrap.
        let big = (rect.height() * 0.15).clamp(22.0, 44.0);
        let font = widgets::lyric_font(big);
        let mut job = egui::text::LayoutJob::default();
        job.halign = Align::Center;
        job.wrap.max_width = rect.width() - 48.0;
        for (i, w) in r.gaps.words.iter().enumerate() {
            let (text, color) = match (r.gaps.hidden[i], next == Some(i)) {
                (true, true) if r.miss => ("____".to_string(), t.miss),
                (true, true) => ("____".to_string(), t.you),
                (true, false) => ("____".to_string(), t.weak),
                _ if next.is_none() => (w.clone(), t.song),
                _ => (w.clone(), t.text),
            };
            let gap = if i == 0 { 0.0 } else { big * 0.35 };
            job.append(&text, gap, egui::TextFormat::simple(font.clone(), color));
            job.append(" ", 0.0, egui::TextFormat::simple(font.clone(), color));
        }
        let g = ui.painter().layout_job(job);
        let at = egui::pos2(
            rect.center().x,
            rect.top() + rect.height() * 0.34 - g.size().y * 0.5,
        );
        ui.painter().galley(at, g, t.text);
        // The line before leads into this one, unless it gives it away.
        let before = at_line.checked_sub(1).map(|k| &self.lyrics.lines[k].text);
        if let Some(b) = before.filter(|b| !gaps::same_line(b, &line)) {
            let font = widgets::lyric_font(big * 0.55);
            let ink = t.weak.gamma_multiply(0.7);
            let g = ui
                .painter()
                .layout(b.clone(), font, ink, rect.width() - 48.0);
            let x = rect.center().x - g.size().x * 0.5;
            let y = at.y - big * 0.35 - g.size().y;
            if y > rect.top() + 26.0 {
                ui.painter().galley(egui::pos2(x, y), g, ink);
            }
        }
        if r.over {
            let at = egui::pos2(rect.center().x, rect.top() + rect.height() * 0.62);
            let font = egui::FontId::proportional(18.0);
            let c = egui::Align2::CENTER_CENTER;
            ui.painter().text(at, c, "Every line known", font, t.you);
        }
        if next.is_none() {
            return;
        }
        let mut low = rect.shrink(16.0);
        low.min.y = rect.top() + rect.height() * 0.56;
        let mut ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(low)
                .layout(egui::Layout::top_down(Align::Center)),
        );
        let (mut tried, mut picked) = (false, None);
        let edit = egui::TextEdit::singleline(&mut self.recall.typed)
            .frame(false)
            .font(widgets::lyric_font(18.0))
            .horizontal_align(Align::Center)
            .desired_width(220.0)
            .hint_text("Next word");
        let (seat, _) = ui.allocate_exact_size(Vec2::new(240.0, 34.0), egui::Sense::hover());
        let line = egui::Stroke::new(1.5, t.weak);
        let inside = egui::StrokeKind::Inside;
        ui.painter().rect(seat, t.corner, t.panel, line, inside);
        let e = ui.put(seat.shrink(5.0), edit);
        ui.add_space(10.0);
        // Centred by hand: a wrapped row does not centre itself.
        let font = egui::TextStyle::Button.resolve(ui.style());
        let gaps = ui.spacing().item_spacing.x + 2.0 * ui.spacing().button_padding.x;
        let choices = self.recall.choices.iter();
        let guess: f32 = choices
            .map(|w| {
                let g = ui.painter().layout_no_wrap(w.clone(), font.clone(), t.text);
                g.size().x + gaps
            })
            .sum();
        let side = ((ui.available_width() - guess) * 0.5).max(0.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_space(side);
            for w in &self.recall.choices {
                if ui.key(w).clicked() {
                    picked = Some(w.clone());
                }
            }
        });
        let ends = |i: &egui::InputState| {
            i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space)
        };
        if e.has_focus() || e.lost_focus() {
            tried = ui.input(ends) && !self.recall.typed.trim().is_empty();
        }
        if let Some(w) = picked {
            self.try_word(&w, false);
        } else if tried {
            let w = self.recall.typed.trim().to_string();
            self.try_word(&w, true);
            e.request_focus();
        }
    }

    /// One lamp for each line, along the top: known, being asked, or to come.
    fn recall_steps(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let t = th();
        let n = self.lyrics.lines.len().max(1);
        let step = (rect.width() / n as f32).min(34.0);
        let left = rect.center().x - step * n as f32 * 0.5;
        let now = self.recall.line.as_ref().map(|l| l.0);
        let mut go = None;
        for i in 0..self.lyrics.lines.len() {
            if !has_words(&self.lyrics.lines[i].text) {
                continue;
            }
            let at = egui::pos2(left + step * i as f32, rect.top());
            let r = egui::Rect::from_min_size(at, Vec2::new(step, 14.0));
            let hit = ui.interact(r, ui.id().with(("step", i)), egui::Sense::click());
            let name = format!("Line {}", i + 1);
            let kind = egui::WidgetType::Button;
            hit.widget_info(|| egui::WidgetInfo::labeled(kind, true, &name));
            let lit = self.lamps.get(&(i as i64)).is_some_and(|l| l.words);
            let known = self.recall.known.get(i) == Some(&true);
            let c = match () {
                _ if now == Some(i) => t.lit,
                _ if lit => t.you,
                _ if known => t.you.gamma_multiply(0.5),
                _ => t.weak.gamma_multiply(if hit.hovered() { 0.6 } else { 0.25 }),
            };
            let tall = if now == Some(i) { 8.0 } else { 5.0 };
            let gap = (step * 0.12).min(2.0);
            let lamp = egui::Rect::from_center_size(r.center(), Vec2::new(step - 2.0 * gap, tall));
            ui.painter().rect_filled(lamp, 1.5, c);
            if hit.on_hover_text(name).clicked() {
                go = Some(i);
            }
        }
        if let Some(i) = go {
            self.select_line(i, false);
            self.start_recall(i);
        }
    }

    /// The keys below the board.
    pub(super) fn recall_keys(&mut self, ui: &mut egui::Ui, size: Vec2) {
        let Some((i, _)) = self.recall.line.clone() else {
            return;
        };
        for (hide, name) in [
            (Hide::Gaps, "Gaps"),
            (Hide::End, "Second half"),
            (Hide::All, "Whole line"),
        ] {
            let k = Key::new(name).on(self.recall.hide == hide);
            if ui.add(k.min_size(Vec2::new(76.0, size.y))).clicked() {
                self.recall.hide = hide;
                let lines = self.lyrics.lines.iter();
                self.recall.known = lines.map(|l| !has_words(&l.text)).collect();
                self.start_recall(i);
            }
        }
        ui.add_space(10.0);
        let small = Vec2::new(64.0, size.y);
        let can = self.lyrics.span(i).is_some();
        if ui
            .add_enabled(can, Key::new("Hear").min_size(small))
            .clicked()
        {
            self.loop_line = false;
            self.play_line(i);
        }
        let open = !self.recall.gaps.done();
        let k = Key::new("Show word").min_size(small);
        if ui.add_enabled(open, k).clicked() {
            self.recall.gaps.show();
            self.recall.miss = false;
            self.filled();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::look::Look;
    use std::path::PathBuf;

    #[test]
    fn a_line_without_words_is_passed_over() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};click:Learn", demo.display()));
        {
            let state = look.app.state_mut();
            let mut app = state.app();
            app.set_lyrics_text("[00:01.00]\u{266a}\n[00:02.60]Sing it back to me\n", true);
            app.selected = None;
        }
        look.run("click:Recall;wait:0.2");
        let state = look.app.state();
        let r = &state.app().recall;
        assert!(r.line.as_ref().unwrap().0 == 1 && !r.gaps.done());
    }

    #[test]
    fn words_are_hidden_until_filled_in() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};click:Learn", demo.display()));
        look.run("click:Recall;wait:0.1;click:Line 2;wait:0.1;click:Whole line;wait:0.1");
        assert!(
            !look.shows("Slowly line by line"),
            "the answer can be read"
        );
        for word in ["slowly", "line", "by", "line"] {
            assert!(look.click(word), "no key for {word}");
            look.wait(0.05);
        }
        assert!(
            look.app.state().app().lamps[&1].words,
            "the lamp is off"
        );
        // Space right after the last word, and once more later.
        for _ in 0..2 {
            look.run("key:Space;wait:0.8");
            let state = look.app.state();
            let app = state.app();
            assert!(app.practice.is_none() && app.recalling(), "left Recall");
        }
        // It went on by itself.
        let state = look.app.state();
        let r = &state.app().recall;
        assert!(r.line.as_ref().unwrap().0 == 2 && !r.gaps.done());
    }
}
