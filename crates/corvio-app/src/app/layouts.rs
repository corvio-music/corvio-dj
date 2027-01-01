//! The blocks of Corvio DJ, the layouts that come with it, and when a layout
//! opens by itself. How blocks are moved is in `arrange.rs`.

use super::*;
use crate::arrange::{Kind, Node};

const ANY: f32 = f32::INFINITY;

const fn kind(
    name: &'static str,
    low: [f32; 2],
    full: [f32; 2],
    high: [f32; 2],
    own: [f32; 2],
    grows: [bool; 2],
) -> Kind {
    Kind {
        name,
        low,
        full,
        high,
        own,
        grows,
        spare: matches!(
            name.as_bytes(),
            b"Effects" | b"Next" | b"Pads A" | b"Pads B"
        ),
    }
}

pub(super) const WAVES: usize = 0;
pub(super) const DECK_A: usize = 1;
pub(super) const DECK_B: usize = 2;
pub(super) const SONGS: usize = 3;
pub(super) const MIXER: usize = 4;
pub(super) const CONTROLLER: usize = 5;
pub(super) const EFFECTS: usize = 6;
pub(super) const NEXT: usize = 7;
pub(super) const PADS_A: usize = 8;
pub(super) const PADS_B: usize = 9;

/// Below this a deck is flat: its song, its wave and Play.
pub(super) const DECK: f32 = 250.0;

const fn deck(name: &'static str) -> Kind {
    let (low, full) = ([300.0, 96.0], [318.0, DECK]);
    kind(name, low, full, [ANY; 2], [500.0, 300.0], [true, false])
}
const fn pads(name: &'static str) -> Kind {
    let low = [210.0, 56.0];
    kind(name, low, low, [ANY; 2], [420.0, 110.0], [true, false])
}

pub(super) static KINDS: [Kind; 10] = [
    kind(
        "Waves",
        [240.0, 70.0],
        [240.0, 90.0],
        [ANY; 2],
        [600.0, 130.0],
        [true, false],
    ),
    deck("Deck A"),
    deck("Deck B"),
    kind(
        "Songs",
        [420.0, 100.0],
        [420.0, 150.0],
        [ANY; 2],
        [600.0, 260.0],
        [true, true],
    ),
    kind(
        "Mixer",
        [196.0, DECK],
        [196.0, DECK],
        [320.0, ANY],
        [236.0, 300.0],
        [false, false],
    ),
    kind(
        "Controller",
        [700.0, DECK],
        [700.0, DECK],
        [ANY; 2],
        [900.0, 300.0],
        [true, false],
    ),
    kind(
        "Effects",
        [700.0, 40.0],
        [700.0, 40.0],
        [ANY, 40.0],
        [700.0, 40.0],
        [true, false],
    ),
    kind(
        "Next",
        [170.0, 100.0],
        [170.0, 100.0],
        [ANY; 2],
        [250.0, 200.0],
        [false, true],
    ),
    pads("Pads A"),
    pads("Pads B"),
];

pub(super) static BASE: [&str; 4] = [
    "Simple|0||y(130 Waves,324 x(500 Deck-A,236 Mixer,500 Deck-B),260 Songs)",
    "Full|1||y(130 Waves,324 x(500 Deck-A,236 Mixer,500 Deck-B),40 Effects,220 Songs)",
    "Songs|1||y(130 Waves,96 x(600 Deck-A,600 Deck-B),440 Songs)",
    "Controller|1||y(130 Waves,324 Controller,260 Songs)",
];

/// What decides which layout opens by itself.
#[derive(Default)]
pub(super) struct Moment {
    /// Decks that play, and since when.
    plays: usize,
    next: Option<(usize, Instant)>,
    /// Controllers that are there.
    names: Vec<String>,
    /// Shown before a controller was plugged in.
    before: Option<usize>,
}

/// How a layout for a controller is kept.
fn with(name: &str) -> String {
    format!("with {}", name.replace('|', " "))
}

impl App {
    /// Songs large while the key left of 1 is held.
    fn peek(&self) -> Option<Node> {
        let held = self.ctx.input(|i| i.key_down(egui::Key::Backtick));
        let typing = self.ctx.wants_keyboard_input();
        let waves = (130.0, Node::One(WAVES));
        (held && !typing).then(|| Node::Split(1, vec![waves, (600.0, Node::One(SONGS))]))
    }

    pub(super) fn places(&mut self, all: Rect) -> Vec<(usize, Rect)> {
        if !self.dj.read {
            self.dj.read = true;
            let kept = self
                .store
                .as_ref()
                .and_then(|st| st.setting("dj_layouts").ok());
            if let Some(text) = kept.flatten() {
                self.dj.layouts.read(&text);
            }
        }
        if self.dj.layouts.take_changed() {
            self.dj.wait = true;
        }
        // Not at every step of a pull.
        if self.dj.wait && !self.ctx.input(|i| i.pointer.any_down()) {
            self.dj.wait = false;
            if let Some(st) = &self.store {
                let _ = st.set_setting("dj_layouts", &self.dj.layouts.write());
            }
        }
        let more = self.dj.layouts.layout().more;
        if self.dj.full != more {
            self.dj.full = more;
            for s in self.dj.decks.iter_mut().filter(|_| !more) {
                s.pads = Pads::Cues;
            }
        }
        let peek = self.peek();
        self.dj.layouts.places(all, peek.as_ref(), &[])
    }

    /// The moments a layout can be chosen for.
    pub(super) fn whens(&self) -> Vec<(String, String)> {
        let mut all = vec![
            ("one".to_string(), "one deck plays".to_string()),
            ("both".into(), "both decks play".into()),
        ];
        let names = self.dj.hands.names();
        all.extend(names.iter().map(|n| (with(n), n.clone())));
        all
    }

    /// Open the layout of this moment, when the moment changes. Never under a
    /// hand, and never while arranging.
    pub(super) fn tick_moment(&mut self) {
        if self.dj.layouts.open || self.ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        let all = &self.dj.layouts.all;
        let named = |when: &str| all.iter().position(|l| l.when == when);
        let mut to = None;
        let names = self.dj.hands.names();
        let m = &mut self.dj.moment;
        if names != m.names {
            let new = names.iter().filter(|n| !m.names.contains(n));
            if let Some(n) = new.filter_map(|n| named(&with(n))).next() {
                m.before = Some(self.dj.layouts.now);
                to = Some(n);
            } else if m.names.iter().any(|n| !names.contains(n)) {
                to = m.before.take();
            }
            m.names = names;
        }
        let plays = (0..DECKS).filter(|i| {
            let desk = self.dj.desk.as_ref();
            desk.is_some_and(|d| d.status.decks[*i].is_playing())
        });
        let plays = plays.count();
        // A cue that is only tried is no change.
        if plays == m.plays {
            m.next = None;
        } else if m.next.is_none_or(|n| n.0 != plays) {
            m.next = Some((plays, Instant::now()));
            self.ctx.request_repaint_after(HOLD);
        } else if m.next.is_some_and(|n| n.1.elapsed() >= HOLD) {
            (m.plays, m.next) = (plays, None);
            to = to.or(match plays {
                0 => None,
                1 => named("one"),
                _ => named("both"),
            });
        }
        if let Some(n) = to {
            self.dj.layouts.go(n);
        }
    }

    /// F1 to F12 open the layouts.
    pub(in crate::app) fn layout_key(&mut self, key: egui::Key) -> bool {
        use egui::Key::*;
        let keys = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
        let Some(n) = keys.iter().position(|k| *k == key) else {
            return false;
        };
        self.dj.layouts.go(n);
        true
    }
}

/// So long something has to play to count.
const HOLD: Duration = Duration::from_millis(1500);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;

    #[test]
    fn the_screen_can_be_arranged() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let mut look = Look::dj();
        look.run(&format!("music:{};wait:0.1", demo.display()));
        let kept = |look: &Look| look.app.state().app().dj.layouts.write();
        let now = |look: &Look| look.app.state().app().dj.layouts.now;
        let first = kept(&look);
        look.run("click:Arrange;wait:0.1;click:Take away Effects;wait:0.1");
        assert!(look.names(|n| n == "Move Effects").is_empty());
        // Deck B to the left of deck A.
        let at = |look: &Look, name: &str| look.names(|n| n == name)[0].1;
        let (a, b) = (at(&look, "Move Deck A"), at(&look, "Move Deck B"));
        look.drag(b + vec2(0.0, 60.0), a - vec2(210.0, 0.0));
        look.run("wait:0.1");
        assert!(at(&look, "Move Deck B").x < at(&look, "Move Deck A").x);
        // Kept, and the same after the next start.
        let text = kept(&look);
        assert!(!text.contains("40 Effects"), "{text}");
        {
            let state = look.app.state();
            let mut app = state.app();
            let st = app.store.as_ref().unwrap();
            assert_eq!(st.setting("dj_layouts").unwrap(), Some(text));
            app.dj.layouts.read(&first);
            app.dj.read = false;
        }
        look.run("wait:0.1");
        assert!(at(&look, "Move Deck B").x < at(&look, "Move Deck A").x);
        look.run("click:Reset;wait:0.1;click:New;wait:0.1;click:Done;wait:0.1");
        assert!(look.names(|n| n.starts_with("Move ")).is_empty());
        assert_eq!(now(&look), 4);
        look.run("key:F3;wait:0.1");
        assert_eq!(now(&look), 2);
        // The songs can be had large for a moment.
        let high = |look: &Look| {
            let state = look.app.state();
            let mut app = state.app();
            let all = Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 700.0));
            let all = app.places(all);
            all.iter().find(|b| b.0 == SONGS).unwrap().1.height()
        };
        let backtick = |look: &mut Look, pressed: bool| {
            let event = egui::Event::Key {
                key: egui::Key::Backtick,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Default::default(),
            };
            look.app.input_mut().events.push(event);
        };
        look.run("key:F2;wait:0.1");
        let low = high(&look);
        backtick(&mut look, true);
        look.run("wait:0.1");
        assert!(high(&look) > low + 200.0);
        backtick(&mut look, false);
        look.run("wait:0.1");
        assert_eq!(high(&look), low);
    }

    #[test]
    fn a_layout_opens_at_its_moment() {
        let look = Look::dj();
        let state = look.app.state();
        let mut app = state.app();
        app.dj.layouts.all[2].when = with("DDJ");
        app.dj.hands.test = vec!["DDJ".into()];
        app.tick_moment();
        assert_eq!(app.dj.layouts.now, 2);
        app.dj.hands.test.clear();
        app.tick_moment();
        assert_eq!(app.dj.layouts.now, 1, "back when it is unplugged");
    }
}
