//! Clean vocals: the add-on that takes the voice out of a song, and what is
//! made with it. The models are in the crate `corvio-clean`; without the
//! add-on nothing here does anything.

use super::*;
use corvio_core::audio::buffer::AudioBuffer;
use corvio_core::practice::take::Note;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// Separated songs are kept up to this much, about 45 of them.
const ROOM: u64 = 2_000_000_000;

/// How far something is, and whether to give up.
#[derive(Default)]
struct Far(AtomicU32, AtomicBool);

impl Far {
    fn at(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }

    fn on(&self, at: f32) -> bool {
        self.0.store(at.to_bits(), Ordering::Relaxed);
        !self.1.load(Ordering::Relaxed)
    }
}

struct Job {
    track: SharedTrack,
    far: Arc<Far>,
    rx: Receiver<Result<sing::Tune>>,
}

#[derive(Default)]
pub(super) struct Clean {
    /// Whether the add-on is there, once that was looked up.
    there: Option<bool>,
    fetch: Option<(Arc<Far>, Receiver<Result<()>>)>,
    job: Option<Job>,
    /// It did not work with this song, or it is through with it.
    done: Option<SharedTrack>,
}

impl Drop for Clean {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Clean {
    fn stop(&mut self) {
        if let Some(j) = self.job.take() {
            j.far.1.store(true, Ordering::Relaxed);
        }
    }
}

fn addon() -> PathBuf {
    #[cfg(test)]
    if let Some(there) = std::env::var_os("CORVIO_ADDON") {
        return there.into();
    }
    root_dir().join("Clean vocals")
}

fn kept() -> PathBuf {
    root_dir().join("Separated")
}

/// A name for what a song sounds like, so that a moved file is known again.
fn name_of(b: &AudioBuffer) -> String {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |x: u64| h = (h ^ x).wrapping_mul(0x100_0000_01b3);
    eat(b.len() as u64);
    for c in &b.channels {
        c.iter().step_by(61).for_each(|x| eat(x.to_bits() as u64));
    }
    format!("{h:016x}")
}

/// The notes in one line each, the tuning first.
fn write_notes(notes: &[Note], tuning: f32) -> String {
    let line = |n: &Note| format!("{:.3} {:.3} {}\n", n.start, n.end, n.midi);
    format!("{tuning}\n{}", notes.iter().map(line).collect::<String>())
}

fn read_notes(text: &str) -> Option<(Vec<Note>, f32)> {
    let mut lines = text.lines();
    let tuning = lines.next()?.parse().ok()?;
    let note = |l: &str| {
        let mut p = l.split(' ');
        Some(Note {
            start: p.next()?.parse().ok()?,
            end: p.next()?.parse().ok()?,
            midi: p.next()?.parse().ok()?,
        })
    };
    Some((lines.map(note).collect::<Option<_>>()?, tuning))
}

/// Makes room for new ones: the longest unused go first.
fn tidy(dir: &Path, room: u64) {
    let Ok(all) = std::fs::read_dir(dir) else {
        return;
    };
    let mut all: Vec<_> = all
        .flatten()
        .filter_map(|f| {
            let m = f.metadata().ok()?;
            Some((m.modified().ok()?, m.len(), f.path()))
        })
        .collect();
    all.sort();
    let mut sum: u64 = all.iter().map(|f| f.1).sum();
    for (_, size, path) in all {
        if sum <= room {
            break;
        }
        if std::fs::remove_file(path).is_ok() {
            sum -= size;
        }
    }
}

/// The song without its voice goes into the track as soon as it is there; the
/// notes of the voice follow.
fn separate(track: &SharedTrack, far: &Far, dir: &Path, addon: &Path) -> Result<(Vec<Note>, f32)> {
    let song = &track.original;
    let name = name_of(song);
    let (wav, txt) = (
        dir.join(format!("{name}.wav")),
        dir.join(format!("{name}.txt")),
    );
    let same = |b: &AudioBuffer| b.sample_rate == song.sample_rate && b.len() == song.len();
    let old = decode_file(&wav).ok().map(|x| x.0).filter(same);
    let found = old.is_some();
    let quiet = match old {
        Some(b) => {
            // Used just now: not among the first to go.
            let f = std::fs::File::options().append(true).open(&wav);
            let _ = f.and_then(|f| f.set_modified(std::time::SystemTime::now()));
            b
        }
        None => corvio_clean::instruments(song, addon, &|x| far.on(x * 0.7))?,
    };
    let quiet = track.clean.get_or_init(|| quiet);
    if !found {
        std::fs::create_dir_all(dir)?;
        let half = wav.with_extension("part");
        corvio_core::practice::take::write_wav(&half, quiet)?;
        std::fs::rename(&half, &wav)?;
        tidy(dir, ROOM);
    }
    let old = std::fs::read_to_string(&txt).ok();
    if let Some(n) = old.as_deref().and_then(read_notes) {
        return Ok(n);
    }
    let mut voice = song.to_mono();
    for (v, q) in voice.iter_mut().zip(quiet.to_mono()) {
        *v -= q;
    }
    let rate = song.sample_rate;
    let n = corvio_clean::notes(&voice, rate, addon, &|x| far.on(0.7 + x * 0.3))?;
    std::fs::write(&txt, write_notes(&n.0, n.1))?;
    Ok(n)
}

impl Song {
    /// Whether it can be heard without its singer.
    pub(super) fn can_hush(&self) -> bool {
        self.karaoke_ok || self.track.clean.get().is_some()
    }
}

/// `f` with the song without its voice, or as it is if that can't be done.
/// Slow without the add-on.
pub(super) fn with_quiet<T>(track: &Track, can: bool, f: impl FnOnce(&AudioBuffer) -> T) -> T {
    match track.clean.get() {
        Some(clean) if can => f(clean),
        None if can => f(&karaoke::make_karaoke(&track.original).0),
        _ => f(&track.original),
    }
}

impl App {
    pub(super) fn clean_there(&mut self) -> bool {
        let there = &mut self.clean.there;
        *there.get_or_insert_with(|| corvio_clean::installed(&addon()))
    }

    /// How much of the open song is separated, while that goes on.
    pub(super) fn separating(&self) -> Option<f32> {
        self.clean.job.as_ref().map(|j| j.far.at())
    }

    pub(super) fn tick_clean(&mut self) {
        if let Some((_, rx)) = &self.clean.fetch {
            if let Ok(r) = rx.try_recv() {
                self.clean.fetch = None;
                self.clean.there = None;
                match r {
                    Ok(()) => self.set.clean = true,
                    Err(e) => self.status = format!("Clean vocals: {e:#}"),
                }
            }
        }
        // The song that needs it: the open one, or one on a deck.
        let sung = self.vocal == VocalMode::Karaoke || self.tab == Tab::Practice;
        let open = self.song.as_ref().map(|s| &s.track).filter(|_| sung);
        let new = |t: &&SharedTrack| {
            let done = self.clean.done.as_ref();
            !done.is_some_and(|d| Arc::ptr_eq(d, t))
        };
        let want = if self.tab == Tab::Dj {
            self.dj_hushed()
        } else {
            open.cloned()
        };
        let want = want.filter(|t| self.set.clean && new(&t));
        let same = match (&self.clean.job, &want) {
            (Some(j), Some(w)) => Arc::ptr_eq(&j.track, w),
            (None, None) => true,
            _ => false,
        };
        if !same {
            // Leaving the page is no reason to begin anew later.
            let still = self.song.as_ref().map(|s| &s.track);
            let still = still.zip(self.clean.job.as_ref());
            if want.is_none()
                && self.set.clean
                && still.is_some_and(|(s, j)| Arc::ptr_eq(s, &j.track))
            {
                return self.take_tune();
            }
            self.clean.stop();
            if let Some(track) = want.filter(|_| self.clean_there()) {
                self.start_clean(track);
            }
        }
        self.take_tune();
    }

    fn start_clean(&mut self, track: SharedTrack) {
        let far = Arc::new(Far::default());
        let (tx, rx) = channel();
        let (t, f, ctx) = (track.clone(), far.clone(), self.ctx.clone());
        let (dir, addon) = (kept(), addon());
        std::thread::spawn(move || {
            let tune = separate(&t, &f, &dir, &addon)
                .map(|(lead, tuning)| sing::tune(&t.original, lead, tuning));
            let _ = tx.send(tune);
            ctx.request_repaint();
        });
        self.clean.job = Some(Job { track, far, rx });
    }

    /// The notes of the clean voice, in place of those guessed at first. Not
    /// while someone is measured by them.
    fn take_tune(&mut self) {
        let busy = self.singing.is_some() || self.practice.is_some();
        if busy || self.map.notes_rx.is_some() {
            return;
        }
        let got = self.clean.job.as_ref().and_then(|j| j.rx.try_recv().ok());
        let Some(got) = got else { return };
        let track = self.clean.job.take().map(|j| j.track);
        let open = self.song.as_ref().map(|s| &s.track);
        let here = open
            .zip(track.as_ref())
            .is_some_and(|(a, b)| Arc::ptr_eq(a, b));
        match got {
            Ok(t) if here => {
                self.map.set_tune(t);
                self.hummed = None;
            }
            Ok(_) => {}
            Err(e) => self.status = format!("The vocals could not be taken out: {e:#}"),
        }
        self.clean.done = track;
    }

    /// The add-on in the settings: get it, use it, delete it.
    pub(super) fn clean_keys(&mut self, ui: &mut egui::Ui) {
        if let Some((far, _)) = &self.clean.fetch {
            ui.label(format!("{:.0}%", far.at() * 100.0));
            if ui.key("Stop").clicked() {
                far.1.store(true, Ordering::Relaxed);
            }
            ui.ctx().request_repaint_after(Duration::from_millis(250));
            return;
        }
        if !self.clean_there() {
            let mb = corvio_clean::SIZE / 1_000_000;
            if ui.key(&format!("Download, {mb} MB")).clicked() {
                let far = Arc::new(Far::default());
                let (tx, rx) = channel();
                let (f, ctx, dir) = (far.clone(), self.ctx.clone(), addon());
                std::thread::spawn(move || {
                    let _ = tx.send(corvio_clean::fetch(&dir, &|x| f.on(x)));
                    ctx.request_repaint();
                });
                self.clean.fetch = Some((far, rx));
            }
            let what = "From github.com and pypi.org. Songs stay on this computer";
            ui.label(RichText::new(what).small().weak());
            return;
        }
        crate::hud::rocker(ui, &mut self.set.clean, "Clean vocals");
        if ui.key("Delete").clicked() {
            self.clean.stop();
            self.set.clean = false;
            self.clean.there = None;
            // Both folders hold only what this file put there. The library in
            // use stays until the program ends, if it was used.
            let gone = std::fs::remove_dir_all(addon());
            let _ = std::fs::remove_dir_all(kept());
            if gone.is_err() {
                self.status = "In use. Start Corvio again to delete it.".into();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_are_kept_and_old_songs_make_room() {
        let note = |start, end, midi| Note { start, end, midi };
        let all = vec![note(0.5, 1.25, 60), note(1.25, 2.0, 62)];
        assert_eq!(read_notes(&write_notes(&all, -0.25)), Some((all, -0.25)));
        assert_eq!(read_notes("0.1\n1 2"), None);
        assert_eq!(read_notes(""), None);

        let dir = data_dir().join("Tidy");
        std::fs::create_dir_all(&dir).unwrap();
        let now = std::time::SystemTime::now();
        for i in 0..4 {
            let p = dir.join(format!("{i}.wav"));
            std::fs::write(&p, [0; 100]).unwrap();
            let f = std::fs::File::options().append(true).open(&p).unwrap();
            f.set_modified(now - Duration::from_secs(i * 60)).unwrap();
        }
        tidy(&dir, 250);
        let left = |i: u64| dir.join(format!("{i}.wav")).exists();
        assert_eq!([0, 1, 2, 3].map(left), [true, true, false, false]);
    }

    #[test]
    fn a_song_is_known_by_its_sound() {
        let of = |x: f32| AudioBuffer::mono(8000, (0..9000).map(|i| x * i as f32).collect());
        assert_eq!(name_of(&of(0.1)), name_of(&of(0.1)));
        assert_ne!(name_of(&of(0.1)), name_of(&of(0.2)));
    }

    /// `CORVIO_ADDON=folder cargo test -p corvio-app separates -- --ignored --nocapture`,
    /// with a downloaded add-on: the whole way, and how long a picture takes
    /// meanwhile.
    #[test]
    #[ignore]
    fn separates_the_open_song() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let song = std::env::var_os("CORVIO_SONG").map(PathBuf::from);
        let song = song.unwrap_or(demo.join("Corvio Demo - Line by Line.wav"));
        let mut look = crate::look::Look::new();
        look.run(&format!(
            "open:{};wait:2;click:Player;click:Karaoke;wait:1",
            song.display()
        ));
        let draw = |look: &mut crate::look::Look| {
            let mut all: Vec<f64> = Vec::new();
            for _ in 0..20 {
                let t = std::time::Instant::now();
                look.app.render().unwrap();
                all.push(t.elapsed().as_secs_f64() * 1000.0);
                look.wait(0.02);
            }
            all.sort_by(f64::total_cmp);
            println!(
                "a picture: usual {:.0} ms, worst {:.0} ms",
                all[10], all[19]
            );
        };
        draw(&mut look);
        let before = look.app.state().app().map.notes.len();
        look.app.state().app().set.clean = true;
        look.wait(3.0);
        assert!(look.app.state().app().separating().is_some());
        draw(&mut look);
        let t = std::time::Instant::now();
        while look.app.state().app().separating().is_some() && t.elapsed().as_secs() < 300 {
            look.wait(0.1);
        }
        let state = look.app.state();
        let app = state.app();
        let clean = app.song.as_ref().unwrap().track.clean.get();
        println!(
            "{:.0} s, notes {before} -> {}, {}",
            3.0 + t.elapsed().as_secs_f64(),
            app.map.notes.len(),
            app.status
        );
        assert!(clean.is_some() && !app.map.notes.is_empty());
        assert_eq!(std::fs::read_dir(kept()).unwrap().count(), 2);
    }
}
