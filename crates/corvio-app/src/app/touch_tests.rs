use super::*;
use crate::look::Look;
use egui::{Event, Pos2, TouchPhase};

const SIZES: [Vec2; 3] = [vec2(800.0, 480.0), vec2(1024.0, 600.0), vec2(1280.0, 720.0)];

/// Three songs of made-up tones, and the decks at this size.
fn open(size: Vec2) -> Look<'static> {
    let look = Look::touch(size);
    let dir = crate::look::data_dir().join("Music");
    std::fs::create_dir_all(&dir).unwrap();
    crate::look::tones(&dir, &[20.0, 21.0, 22.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0]);
    look
}

fn keys(look: &Look) -> Vec<(String, Rect)> {
    look.app.state().app().dj.touch.keys.clone()
}

/// Where the keys of this name are, those of deck A first.
fn at(look: &Look, name: &str, nth: usize) -> Pos2 {
    let all = keys(look);
    let mut found = all.iter().filter(|k| k.0 == name);
    let Some(k) = found.nth(nth) else {
        panic!("no {name} {nth} in {all:?}");
    };
    k.1.center()
}

fn tap(look: &mut Look, name: &str, nth: usize) {
    let at = at(look, name, nth);
    look.press(at, egui::PointerButton::Primary);
    look.run("wait:0.05");
}

/// A finger as egui-winit tells of it: the first is also the mouse.
fn finger(id: u64, phase: TouchPhase, pos: Pos2) -> Vec<Event> {
    let mut all = vec![Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(id),
        phase,
        pos,
        force: None,
    }];
    if id == 0 {
        let button = |pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        match phase {
            TouchPhase::Start => all.extend([Event::PointerMoved(pos), button(true)]),
            TouchPhase::Move => all.push(Event::PointerMoved(pos)),
            _ => all.extend([button(false), Event::PointerGone]),
        }
    }
    all
}

fn loaded(look: &mut Look) {
    tap(look, "Songs", 0);
    look.run("click:Add the folder Music;wait:0.5");
    for i in 0..DECKS {
        tap(look, NAMES[i], i);
        for _ in 0..200 {
            look.run("wait:0.05");
            if look.app.state().app().dj.decks[i].disc.is_some() {
                break;
            }
        }
        assert!(look.app.state().app().dj.decks[i].disc.is_some());
    }
}

fn fits(look: &Look, size: Vec2, page: &str) {
    let all = keys(look);
    assert!(all.len() > 4, "{page}: {all:?}");
    let screen = Rect::from_min_size(Pos2::ZERO, look.app.ctx.screen_rect().size());
    assert!(screen.width() >= WIDE - 0.5 && screen.height() >= HIGH - 0.5);
    for (k, (name, r)) in all.iter().enumerate() {
        let small = r.width().min(r.height());
        assert!(small > KEY - 0.1, "{page} {size}: {name} is {r}");
        assert!(screen.contains_rect(*r), "{page} {size}: {name} leaves");
        for (other, s) in &all[..k] {
            let both = r.intersect(*s);
            let apart = both.width() < 0.1 || both.height() < 0.1;
            assert!(apart, "{page} {size}: {name} lies on {other}");
        }
    }
}

#[test]
fn every_key_is_large_enough_for_a_finger() {
    for size in SIZES {
        let mut look = open(size);
        fits(&look, size, "empty");
        loaded(&mut look);
        // Rows that are cut by the edge of the list are not whole keys.
        let list = look.app.ctx.screen_rect().bottom() - KEY - 20.0;
        look.app
            .state()
            .app()
            .dj
            .touch
            .keys
            .retain(|k| k.1.bottom() < list || k.0.len() > 1);
        fits(&look, size, "songs");
        tap(&mut look, "Decks", 0);
        fits(&look, size, "decks");
        let n = keys(&look).len();
        assert_eq!(n, 2 * (3 + 3 + 4 + 2) + 3, "all of them are there");
    }
}

#[test]
fn a_finger_loads_plays_and_mixes() {
    for size in [SIZES[0], SIZES[1]] {
        let mut look = open(size);
        loaded(&mut look);
        tap(&mut look, "Decks", 0);
        tap(&mut look, "Play", 0);
        look.run("wait:0.3");
        // The first is called Pause now.
        tap(&mut look, "Play", 0);
        look.run("wait:0.3");
        {
            let state = look.app.state();
            let app = state.app();
            assert!(app.deck_plays(0) && app.deck_plays(1));
            assert!(app.deck_at(0) > 0.2);
        }
        let cross = |look: &Look| look.app.state().app().dj.cross;
        let (a, b) = {
            let all = keys(&look);
            let r = all.iter().find(|k| k.0 == "Crossfader").unwrap().1;
            (r.center(), pos2(r.right() - 20.0, r.center().y))
        };
        look.drag(a, b);
        assert!(cross(&look) > 0.95, "{}", cross(&look));
        // Two quick taps and a finger that rests leave it where it is.
        look.press(a, egui::PointerButton::Primary);
        look.press(a, egui::PointerButton::Primary);
        assert!(cross(&look) > 0.95);
        let level = at(&look, "Level A", 0);
        look.drag(level, level + vec2(0.0, 300.0));
        assert_eq!(look.app.state().app().dj.decks[0].fader, 0.0);
        // Cue while it plays: back, and quiet.
        tap(&mut look, "Cue", 0);
        look.run("wait:0.2");
        assert!(!look.app.state().app().deck_plays(0));
        tap(&mut look, "1", 0);
        let state = look.app.state();
        let app = state.app();
        assert!(app.dj.decks[0].disc.as_ref().unwrap().cues[0].is_some());
    }
}

#[test]
fn cue_counts_while_held_and_a_second_finger_works() {
    use TouchPhase::*;
    let mut look = open(SIZES[0]);
    loaded(&mut look);
    tap(&mut look, "Decks", 0);
    let plays = |look: &Look, i| look.app.state().app().deck_plays(i);
    let cues = [at(&look, "Cue", 0), at(&look, "Cue", 1)];
    let play = at(&look, "Play", 1);
    // One finger: for as long as it is down.
    // Longer than egui waits before it takes a finger for a long touch.
    look.step(finger(0, Start, cues[0]));
    look.run("wait:1.2");
    assert!(plays(&look, 0));
    // Another on deck B, and the first one goes.
    look.step(finger(1, Start, cues[1]));
    look.run("wait:0.3");
    assert!(plays(&look, 0) && plays(&look, 1));
    look.step(finger(0, End, cues[0]));
    look.run("wait:0.3");
    assert!(!plays(&look, 0) && plays(&look, 1));
    // Play while Cue is held: it goes on after both are let go.
    look.step(finger(0, Start, play));
    look.step(finger(0, End, play));
    look.step(finger(1, End, cues[1]));
    look.run("wait:0.3");
    assert!(plays(&look, 1));
    // Both faders at once.
    let (cross, level) = (at(&look, "Crossfader", 0), at(&look, "Level B", 0));
    look.step(finger(0, Start, cross));
    look.step(finger(1, Start, level));
    look.run("wait:1.2");
    for k in 1..=10 {
        let far = vec2(-30.0 * k as f32, 0.0);
        look.step(finger(0, Move, cross + far));
        look.step(finger(1, Move, level - far.yx()));
    }
    look.step(finger(0, End, cross - vec2(300.0, 0.0)));
    look.step(finger(1, End, level));
    {
        let state = look.app.state();
        let app = state.app();
        assert!(app.dj.cross < -0.9, "{}", app.dj.cross);
        assert_eq!(app.dj.decks[1].fader, 0.0);
        assert!(app.dj.touch.others.is_empty() && app.dj.touch.first.is_none());
    }
    // Down and up between two pictures, as on a slow computer.
    let mut quick = finger(0, Start, play);
    quick.extend(finger(0, End, play));
    look.step(quick);
    look.run("wait:0.3");
    assert!(!plays(&look, 1), "once, not twice");
}

#[test]
fn play_tries_again_when_there_was_no_sound() {
    let mut look = open(SIZES[0]);
    loaded(&mut look);
    tap(&mut look, "Decks", 0);
    look.app.state().app().dj.desk = None;
    look.run("wait:0.1");
    tap(&mut look, "Play", 1);
    look.run("wait:0.3");
    let state = look.app.state();
    let app = state.app();
    assert!(app.deck_plays(1) && !app.deck_plays(0));
    assert!(app.deck_at(1) > 0.1);
}

#[test]
fn the_list_is_pulled_and_a_pull_loads_nothing() {
    let mut look = open(SIZES[0]);
    loaded(&mut look);
    look.run("wait:0.5");
    let first = |look: &Look| {
        let mut all = look.names(|n| n.starts_with("Song "));
        all.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
        all.into_iter().map(|a| a.0).next()
    };
    let was = first(&look);
    let from = at(&look, "A", 4);
    look.drag(from, from - vec2(0.0, 150.0));
    look.run("wait:0.3");
    assert_ne!(first(&look), was);
    assert!(look.app.state().app().dj.decks[0].rx.is_none());
}

#[test]
fn the_usual_view_is_one_touch_away_and_as_large_as_ever() {
    let mut look = open(SIZES[1]);
    assert!((look.app.ctx.zoom_factor() - 1.28).abs() < 0.01);
    tap(&mut look, "Leave", 0);
    look.run("wait:0.1");
    assert!(look.shows("Arrange"));
    assert_eq!(look.app.ctx.zoom_factor(), 1.0);
    look.run("click:Touch;wait:0.1");
    assert!(!look.shows("Arrange") && look.shows("Crossfader"));
}
