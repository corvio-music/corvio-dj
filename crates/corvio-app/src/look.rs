//! Drives the whole app without a window, for tests and for looking at
//! screens. Nothing appears on the desktop and no library is opened but an
//! empty one of its own.
//!
//! `CORVIO_STEPS="click:Player;click:Karaoke;wait:1;shot:sing" cargo test look -- --ignored --nocapture`
//! writes `sing.png` into `target/look`. Steps, separated by `;`:
//! `music:folder` (into the library), `open:file or folder`, `theme:file`, `double:name`, `click:name`, `right:name`, `tap:x,y`, `drag:x,y,x,y`, `wheel:x,y,by`,
//! `key:name`, `hold:key,ms`, `type:text`, `wait:secs`, `size:w,h`,
//! `text:part` (prints matching labels), `cost:secs`, `shot:file`.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{pos2, vec2, Event, Key, Modifiers, PointerButton, Pos2, Vec2};
use egui_kittest::{kittest::Queryable, Harness};

use crate::app::{panes::Pane, App};
use crate::shared::Shared;

/// Many screens are set to 150%, the owner's too: pictures at 100% hide
/// what is rough there. `CORVIO_SCALE=1.5`.
fn scale() -> f32 {
    let s = std::env::var("CORVIO_SCALE").ok();
    s.and_then(|s| s.parse().ok()).unwrap_or(1.0)
}

pub struct Look<'a> {
    pub app: Harness<'a, Shared>,
    /// Of the screen, whatever the program makes larger on it.
    size: Vec2,
    /// How long working out each frame took.
    frames: Vec<Duration>,
}

/// Each run gets a folder of its own, never the user's library.
pub fn data_dir() -> PathBuf {
    thread_local! {
        static DIR: PathBuf = {
            use std::sync::atomic::{AtomicU32, Ordering};
            static N: AtomicU32 = AtomicU32::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            let name = format!("corvio-test-{}-{n}", std::process::id());
            let dir = std::env::temp_dir().join(name);
            let _ = std::fs::create_dir_all(&dir);
            // A copy of a library to look at, never the library itself.
            if let Some(copy) = std::env::var_os("CORVIO_LIBRARY_COPY") {
                std::fs::copy(copy, dir.join("corvio.db")).expect("the copy of the library");
            }
            clear_old();
            dir
        };
    }
    DIR.with(Clone::clone)
}

/// Take away what runs of more than an hour ago left behind.
fn clear_old() {
    let Ok(all) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for f in all.flatten() {
        let ours = f.file_name().to_string_lossy().starts_with("corvio-test-");
        let made = f.metadata().and_then(|m| m.modified()).ok();
        let old = made.and_then(|t| t.elapsed().ok());
        if ours && old.is_some_and(|t| t.as_secs() > 3600) {
            let _ = std::fs::remove_dir_all(f.path());
        }
    }
}

/// The list of sound devices is one for the whole program, and gone once no
/// thread uses COM. A window keeps it; between tests there is none, and the
/// next one to ask for devices crashed.
fn keep_com() {
    #[cfg(windows)]
    {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                let _ = tx.send(());
                loop {
                    std::thread::park();
                }
            });
            let _ = rx.recv();
        });
    }
}

impl Look<'_> {
    pub fn new() -> Self {
        Self::of(false)
    }

    /// Corvio DJ.
    pub fn dj() -> Self {
        Self::of(true)
    }

    /// Corvio DJ on a touch screen of this size.
    pub fn touch(size: Vec2) -> Self {
        let mut look = Self::of(true);
        look.app.state().app().touch_start();
        look.run(&format!("size:{},{};wait:0.1", size.x, size.y));
        look
    }

    fn of(dj: bool) -> Self {
        keep_com();
        // A silent engine and a microphone that hears nothing.
        if std::env::var_os("CORVIO_TEST_MIC").is_none() {
            std::env::set_var("CORVIO_TEST_MIC", "none");
        }
        let app = Harness::builder()
            .with_size(vec2(1200.0, 760.0))
            .with_pixels_per_point(scale())
            .with_step_dt(1.0 / 60.0)
            .build_eframe(move |cc| {
                let mut app = App::new(cc, dj);
                app.offline();
                Shared::new(app)
            });
        let mut look = Self {
            app,
            size: vec2(1200.0, 760.0),
            frames: Vec::new(),
        };
        look.wait(0.1);
        look
    }

    pub fn step(&mut self, events: Vec<Event>) {
        if self.app.state().app().touch_there() {
            // A real window tells its size in points, fewer if they are large.
            let size = self.size / self.app.ctx.zoom_factor();
            let all = egui::Rect::from_min_size(Pos2::ZERO, size);
            self.app.input_mut().screen_rect = Some(all);
        }
        self.app.input_mut().events.extend(events);
        let t = Instant::now();
        self.app.step();
        self.frames.push(t.elapsed());
    }

    /// Wait on the real clock and on egui's, which moves 1/60 s per frame. On a
    /// busy computer egui's is behind, and two clicks become a double-click.
    pub fn wait(&mut self, secs: f64) {
        let until = Instant::now() + Duration::from_secs_f64(secs);
        let mut left = (secs * 60.0).ceil() as i64;
        loop {
            self.step(Vec::new());
            left -= 1;
            if left <= 0 && Instant::now() >= until {
                return;
            }
            if Instant::now() < until {
                std::thread::sleep(Duration::from_millis(12));
            }
        }
    }

    /// Names on the screen that `fits` accepts, with where they are.
    pub fn names(&self, fits: impl Fn(&str) -> bool) -> Vec<(String, Pos2)> {
        let all = self.app.query_all_by(|_| true);
        all.filter_map(|n| {
            let name = n.label().or_else(|| n.value())?;
            let r = n.raw_bounds()?;
            let at = pos2((r.x0 + r.x1) as f32 * 0.5, (r.y0 + r.y1) as f32 * 0.5);
            fits(&name).then_some((name, at))
        })
        .collect()
    }

    pub fn shows(&self, part: &str) -> bool {
        !self.names(|n| n.contains(part)).is_empty()
    }

    pub fn press(&mut self, at: Pos2, button: PointerButton) {
        let click = |pressed| Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.step(vec![Event::PointerMoved(at)]);
        self.step(vec![click(true)]);
        self.step(vec![click(false)]);
        self.step(Vec::new());
    }

    pub fn drag(&mut self, a: Pos2, b: Pos2) {
        let click = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.step(vec![Event::PointerMoved(a)]);
        self.step(vec![click(a, true)]);
        for k in 1..=8 {
            self.step(vec![Event::PointerMoved(a + (b - a) * k as f32 / 8.0)]);
        }
        self.step(vec![click(b, false)]);
        self.step(Vec::new());
    }

    /// Click what has this name, waiting a little for it to appear.
    pub fn click(&mut self, name: &str) -> bool {
        self.click_with(name, PointerButton::Primary)
    }

    fn click_with(&mut self, name: &str, button: PointerButton) -> bool {
        for _ in 0..40 {
            if let Some((_, at)) = self.names(|n| n == name).into_iter().next() {
                self.press(at, button);
                return true;
            }
            self.wait(0.1);
        }
        false
    }

    pub fn key(&mut self, key: Key, pressed: bool, modifiers: Modifiers) {
        self.app.input_mut().modifiers = modifiers;
        self.step(vec![Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        }]);
        self.app.input_mut().modifiers = Modifiers::NONE;
    }

    pub fn shot(&mut self, file: &str) {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/look");
        let _ = std::fs::create_dir_all(&dir);
        match self.app.render() {
            Ok(i) => i
                .save(dir.join(format!("{file}.png")))
                .expect("the picture is saved"),
            Err(e) => println!("no picture: {e}"),
        }
    }

    pub fn run(&mut self, steps: &str) {
        for s in steps.split(';').filter(|s| !s.is_empty()) {
            let (what, arg) = s.split_once(':').unwrap_or((s, ""));
            let n: Vec<f32> = arg.split(',').filter_map(|x| x.parse().ok()).collect();
            match what {
                "open" => {
                    let mut all = songs(arg.as_ref());
                    all.truncate(40);
                    self.app.state().app().open_list(all, 0, true);
                    for _ in 0..400 {
                        self.wait(0.05);
                        if !self.app.state().app().playing.opening() {
                            break;
                        }
                    }
                }
                "music" => {
                    self.app.state().app().add_music(arg.as_ref());
                    self.wait(1.0);
                }
                "theme" => self.app.state().app().open_theme(arg.as_ref()),
                "double" => {
                    self.click(arg);
                    self.click(arg);
                }
                "click" if !self.click(arg) => println!("MISSING {arg}"),
                "right" if !self.click_with(arg, PointerButton::Secondary) => {
                    println!("MISSING {arg}");
                }
                "click" | "right" => {}
                "tap" => self.press(pos2(n[0], n[1]), PointerButton::Primary),
                "drag" => self.drag(pos2(n[0], n[1]), pos2(n[2], n[3])),
                "wheel" => {
                    self.step(vec![Event::PointerMoved(pos2(n[0], n[1]))]);
                    self.step(vec![Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: vec2(0.0, n[2]),
                        modifiers: Modifiers::NONE,
                    }]);
                    self.wait(0.2);
                }
                "key" => {
                    let mut m = Modifiers::NONE;
                    let mut parts = arg.split('+').collect::<Vec<_>>();
                    let name = parts.pop().unwrap_or_default();
                    m.ctrl = parts.contains(&"Ctrl");
                    m.command = m.ctrl;
                    m.shift = parts.contains(&"Shift");
                    let key = Key::from_name(name).expect("no such key");
                    self.key(key, true, m);
                    self.key(key, false, m);
                }
                "hold" => {
                    let (name, ms) = arg.split_once(',').expect("hold:key,ms");
                    let key = Key::from_name(name).expect("no such key");
                    self.key(key, true, Modifiers::NONE);
                    self.wait(ms.parse::<f64>().unwrap() / 1000.0);
                    self.key(key, false, Modifiers::NONE);
                }
                "type" => self.step(vec![Event::Text(arg.into())]),
                "wait" => self.wait(n[0] as f64),
                "size" => {
                    self.size = vec2(n[0], n[1]);
                    self.app.set_size(self.size);
                    self.wait(0.05);
                }
                "text" => {
                    let found = self.names(|x| x.contains(arg));
                    let found: Vec<String> = found.into_iter().map(|x| x.0).collect();
                    println!("{arg}: {found:?}");
                }
                "cost" => {
                    self.frames.clear();
                    self.wait(n[0] as f64);
                    self.frames.sort();
                    let ms = |k: usize| self.frames[k].as_secs_f64() * 1000.0;
                    let len = self.frames.len();
                    println!(
                        "a frame takes {:.2} ms, the slowest 1% {:.2} ms",
                        ms(len / 2),
                        ms(len * 99 / 100)
                    );
                }
                "shot" => self.shot(arg),
                _ => println!("no such step: {what}"),
            }
        }
    }
}

/// A file, or the songs in a folder.
fn songs(at: &std::path::Path) -> Vec<PathBuf> {
    let Ok(dir) = std::fs::read_dir(at) else {
        return vec![at.into()];
    };
    let mut all: Vec<_> = dir.flatten().map(|f| f.path()).collect();
    all.sort();
    all
}

#[test]
#[ignore = "for looking at screens, see the top of this file"]
fn look() {
    let steps = std::env::var("CORVIO_STEPS").unwrap_or_default();
    // "dj;" at the beginning: the other program. "touch;": that with --touch.
    match (steps.strip_prefix("dj;"), steps.strip_prefix("touch;")) {
        (_, Some(steps)) => Look::touch(vec2(800.0, 480.0)).run(steps),
        (Some(steps), _) => Look::dj().run(steps),
        _ => Look::new().run(&steps),
    }
}

#[test]
fn every_screen_opens() {
    let mut app = Look::new();
    for (tab, shows) in [
        ("Library", "No music folders"),
        ("Player", "Open file"),
        ("Karaoke", "Demo song"),
        ("Learn", "Demo song"),
        ("Warm-up", "Find range"),
        ("Words", "0 cards, none due"),
        ("Settings", "Theme"),
    ] {
        assert!(app.click(tab), "no button {tab}");
        app.wait(0.05);
        assert!(app.shows(shows), "{tab} shows no {shows}");
    }
}

/// "Song 0", "Song 1"... of these lengths in seconds, by "Tester".
pub fn tones(dir: &std::path::Path, secs: &[f32]) -> Vec<PathBuf> {
    use corvio_core::{audio::buffer::AudioBuffer, practice::take::write_wav};
    let song = |(i, secs): (usize, &f32)| {
        let turn = std::f32::consts::TAU * 200.0 * (i + 1) as f32 / 22_050.0;
        let x = (0..(22_050.0 * secs) as usize).map(|n| (turn * n as f32).sin() * 0.3);
        let file = dir.join(format!("Tester - Song {i}.wav"));
        write_wav(&file, &AudioBuffer::mono(22_050, x.collect())).unwrap();
        file
    };
    secs.iter().enumerate().map(song).collect()
}

#[test]
fn library_sorts_and_keeps_playlists() {
    let mut look = Look::new();
    let dir = data_dir().join("Music");
    std::fs::create_dir_all(&dir).unwrap();
    tones(&dir, &[3.0, 1.0, 2.0]);
    look.app.state().app().add_music(&dir);
    look.run("click:Library;click:Songs");
    // egui takes two quick clicks for a double-click, wherever they are.
    look.wait(0.35);
    assert!(look.click("Song 2"), "the folder was not read");
    let order = |l: &Look| {
        let mut all = l.names(|n| n.starts_with("Song "));
        all.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
        all.dedup_by(|a, b| a.0 == b.0);
        all.into_iter().map(|a| a.0).collect::<Vec<_>>()
    };
    assert!(look.click("Sort by Time"));
    look.wait(0.05);
    assert_eq!(order(&look), ["Song 1", "Song 2", "Song 0"]);
    look.run("right:Song 2;click:Add to playlist;click:New playlist;wait:0.1");
    look.run("type:Evening;click:Save;wait:0.05");
    assert!(look.shows("Evening") && look.shows("Song 2") && !look.shows("Song 1"));
    look.run("click:Songs;right:Song 0;click:Add to playlist;click:Evening");
    look.run("click:Playlists;click:Evening;wait:0.05");
    assert_eq!(order(&look), ["Song 2", "Song 0"]);
    // Drag the second above the first.
    let at = |l: &Look, name: &str| l.names(|n| n == name)[0].1;
    let (from, to) = (at(&look, "Song 0"), at(&look, "Song 2"));
    look.drag(from, to);
    assert_eq!(order(&look), ["Song 0", "Song 2"]);
}

#[test]
fn full_screen_lyrics_come_and_go() {
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
    let demo = demo.join("Corvio Demo - Line by Line.wav");
    let mut look = Look::new();
    look.run(&format!("open:{};wait:1;click:Player", demo.display()));
    assert!(look.shows("Library") && look.shows("Slowly line by line"));
    look.run("key:F11;wait:0.1");
    assert!(!look.shows("Library") && look.shows("Slowly line by line"));
    look.run("key:Escape;wait:0.1");
    assert!(look.shows("Library"));
    look.run("click:Full screen;wait:0.1");
    assert!(!look.shows("Library"));
}

/// Draws one small window, telling it that it is where it asked to be.
struct OnePane(App, Pane);

impl eframe::App for OnePane {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.0.pane_window(ctx, self.1);
    }
}

fn pane(size: Vec2, which: Pane, open: &[Pane]) -> Harness<'static, OnePane> {
    if std::env::var_os("CORVIO_TEST_MIC").is_none() {
        std::env::set_var("CORVIO_TEST_MIC", "none");
    }
    let open = open.to_vec();
    // Real frame times, or two clicks are too far apart to be a double-click.
    let b = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0);
    let b = b.with_pixels_per_point(scale());
    b.build_eframe(|cc| {
        let mut app = App::new(cc, false);
        app.offline();
        app.open_for_test(&open);
        OnePane(app, which)
    })
}

/// Drag inside the window from `a`, moving by `by` on the screen.
fn drag_pane(h: &mut Harness<'_, OnePane>, a: Pos2, by: Vec2) {
    let which = h.state().1;
    let from = h.state().0.pane_rect(which).min;
    let click = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let step = |h: &mut Harness<'_, OnePane>, on_screen: Pos2, press: Option<bool>| {
        let place = h.state().0.pane_rect(which);
        let root = h.input_mut().viewports.get_mut(&egui::ViewportId::ROOT);
        root.unwrap().outer_rect = Some(place);
        let at = on_screen - place.min.to_vec2();
        h.input_mut().events.push(Event::PointerMoved(at));
        if let Some(p) = press {
            h.input_mut().events.push(click(at, p));
        }
        h.step();
    };
    let a = from + a.to_vec2();
    step(h, a, None);
    step(h, a, Some(true));
    for k in 1..=10 {
        step(h, a + by * k as f32 / 10.0, None);
    }
    step(h, a + by, Some(false));
    step(h, a + by, None);
}

#[test]
fn small_windows_snap_and_move_together() {
    use Pane::*;
    let all = [Song, Lyrics, Queue];
    let grip = pos2(100.0, 12.0);
    let mut h = pane(vec2(320.0, 446.0), Queue, &all);
    let start = h.state().0.pane_rect(Queue);
    // Away, and nearly back: it snaps to where it was.
    drag_pane(&mut h, grip, vec2(120.0, 60.0));
    let away = h.state().0.pane_rect(Queue);
    assert_eq!(away.min, start.min + vec2(120.0, 60.0));
    drag_pane(&mut h, grip, vec2(-114.0, -65.0));
    assert_eq!(h.state().0.pane_rect(Queue), start);

    // The player takes along what is docked to it.
    let mut h = pane(vec2(470.0, 166.0), Song, &all);
    let before = all.map(|p| h.state().0.pane_rect(p));
    drag_pane(&mut h, grip, vec2(40.0, 30.0));
    for (p, r) in all.into_iter().zip(before) {
        assert_eq!(h.state().0.pane_rect(p), r.translate(vec2(40.0, 30.0)));
    }
    // Rolled up, what hangs below follows.
    // Long enough after the last click not to count as a third one.
    h.run_steps(40);
    for pressed in [true, false, true, false] {
        h.input_mut().events.push(Event::PointerButton {
            pos: grip,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.step();
    }
    let (song, lyrics) = (h.state().0.pane_rect(Song), h.state().0.pane_rect(Lyrics));
    assert_eq!(song.height(), 24.0);
    assert_eq!(lyrics.top(), song.bottom());
}

#[test]
fn the_synth_is_played_by_mouse_keys_and_tune() {
    let mut h = pane(vec2(560.0, 330.0), Pane::Synth, &[]);
    h.step();
    let held = |h: &Harness<'_, OnePane>| h.state().0.synth_held();
    // Black keys lie on top of the white ones.
    let at = h.get_by_label("C#3").raw_bounds().unwrap();
    let at = pos2(at.x0 as f32 + 5.0, at.y1 as f32 - 9.0);
    h.input_mut().events.push(egui::Event::PointerMoved(at));
    let press = |down| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: down,
        modifiers: Default::default(),
    };
    h.input_mut().events.push(press(true));
    h.step();
    h.step();
    assert_eq!(held(&h), [49]);
    h.input_mut().events.push(press(false));
    h.step();
    assert!(held(&h).is_empty());
    let key = |key, pressed| egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Default::default(),
    };
    for k in [egui::Key::Z, egui::Key::C, egui::Key::Q] {
        h.input_mut().events.push(key(k, true));
    }
    h.step();
    assert_eq!(held(&h), [48, 52, 60]);
    h.input_mut().events.push(key(egui::Key::C, false));
    h.step();
    assert_eq!(held(&h), [48, 60]);
    if std::env::var_os("CORVIO_LOOK").is_some() {
        for _ in 0..60 {
            h.step();
            std::thread::sleep(Duration::from_millis(16));
        }
        h.render()
            .unwrap()
            .save("../../target/look/pane_synth.png")
            .unwrap();
    }
    h.input_mut().focused = false;
    h.step();
    assert!(held(&h).is_empty(), "the window lost the keyboard");
    h.state_mut().0.synth_tune_for_test(&[62, 67]);
    let end = Instant::now() + Duration::from_secs(3);
    while h.state().0.synth_played() < 6 && Instant::now() < end {
        h.step();
        std::thread::sleep(Duration::from_millis(10));
    }
    // Four by hand, and two by him.
    assert_eq!(h.state().0.synth_played(), 6);
}

#[test]
#[ignore = "pictures of the small windows"]
fn look_at_panes() {
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
    let demo = demo.join("Corvio Demo - Line by Line.wav");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/look");
    for (which, size) in [
        (Pane::Song, vec2(470.0, 166.0)),
        (Pane::Lyrics, vec2(470.0, 260.0)),
        (Pane::Queue, vec2(320.0, 300.0)),
        (Pane::Eq, vec2(470.0, 156.0)),
    ] {
        let mut h = pane(size, which, &[]);
        h.state_mut().0.open_list(vec![demo.clone()], 0, true);
        for _ in 0..80 {
            h.step();
            std::thread::sleep(Duration::from_millis(50));
        }
        let picture = h.render().unwrap();
        picture
            .save(dir.join(format!("pane_{which:?}.png")))
            .unwrap();
    }
}

/// Songs that end before the next one is read.
#[test]
fn short_songs_do_not_stop_the_queue() {
    let mut look = Look::new();
    let mut files = tones(&data_dir(), &[0.25; 12]);
    let last = data_dir().join("Last");
    std::fs::create_dir_all(&last).unwrap();
    files.extend(tones(&last, &[30.0]));
    look.click("Player");
    look.app.state().app().open_list(files, 0, true);
    let mut seen = (None, Instant::now());
    while seen.0 != Some(12) {
        look.wait(0.05);
        let now = look.app.state().app().playing.state().queue.now();
        if now != seen.0 {
            seen = (now, Instant::now());
        }
        assert!(seen.1.elapsed().as_secs() < 8, "stopped at {:?}", seen.0);
    }
}

#[test]
fn the_queue_plays_on_by_itself() {
    use crate::playing::Press;
    use corvio_core::queue::Repeat;
    let mut look = Look::new();
    let dir = data_dir();
    // Long enough to be seen on a busy computer.
    let mut files = tones(&dir, &[3.0, 3.0, 60.0]);
    let broken = dir.join("Tester - Broken.wav");
    std::fs::write(&broken, b"nothing").unwrap();
    files.insert(1, broken);

    let now = |l: &Look| l.app.state().app().playing.state().queue.now();
    let until = |l: &mut Look, what: &str, yes: &dyn Fn(&Look) -> bool| {
        // It takes a second or two; a busy computer may need far longer.
        for _ in 0..800 {
            if yes(l) {
                return;
            }
            l.wait(0.05);
        }
        panic!("waited too long: {what}");
    };
    look.click("Player");
    look.app.state().app().open_list(files, 0, true);
    until(&mut look, "first", &|l| {
        now(l) == Some(0) && l.shows("Pause")
    });
    // The broken file is left out, and the rest follow without a hand.
    until(&mut look, "third", &|l| {
        now(l) == Some(2) && l.shows("Pause")
    });
    assert_eq!(look.app.state().app().playing.state().queue.list().len(), 3);
    look.app.state().app().playing.press(Press::Previous);
    until(&mut look, "back", &|l| now(l) == Some(1));
    look.app.state().app().playing.state().queue.repeat = Repeat::One;
    // Longer than the song: it repeats.
    look.wait(4.0);
    assert_eq!(now(&look), Some(1));
    assert!(look.shows("Pause"));
    look.app.state().app().playing.press(Press::Next);
    until(&mut look, "next", &|l| now(l) == Some(2));
    look.app.state().app().playing.press(Press::Pause);
    until(&mut look, "pause", &|l| {
        l.shows("Play") && !l.shows("Pause")
    });
}

/// `CORVIO_SONGS=folder cargo test -p corvio-app opening -- --ignored --nocapture`
#[test]
#[ignore = "times opening songs"]
fn time_opening() {
    let dir = std::env::var("CORVIO_SONGS").unwrap();
    for p in std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()) {
        let mut took: Vec<_> = (0..3)
            .filter_map(|_| {
                let t = Instant::now();
                crate::app::load_song(p.clone()).ok()?;
                Some(t.elapsed().as_millis())
            })
            .collect();
        took.sort();
        println!("{took:?} ms {:?}", p.file_name().unwrap());
    }
}
