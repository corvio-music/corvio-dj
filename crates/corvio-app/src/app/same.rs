//! The words of the songs on the decks: along the wave, to start from any of
//! them, and the songs that sing the same ones.

use super::*;
use std::sync::mpsc::TryRecvError;

use corvio_core::lyrics::shared::{Library, Shared, Spot};

/// Height of the words below a wave.
pub(super) const LANE: f32 = 16.0;

pub(super) type Words = Vec<Vec<WordTick>>;

/// What a thread found for a deck. The text only if it is new.
pub(super) type Heard = Option<(Option<String>, Words)>;

/// A song to be loaded to sing on from a word.
pub(super) struct Want {
    pub path: PathBuf,
    to: Spot,
    start: f64,
}

/// Lyrics being looked for, for a whole list.
struct Search {
    rx: Receiver<(String, String)>,
    done: usize,
    all: usize,
}

#[derive(Default)]
pub(super) struct Same {
    library: Option<Arc<Library>>,
    rx: Option<Receiver<(Arc<Library>, Vec<Shared>)>>,
    /// The song and the line these were looked for.
    made_for: Option<(PathBuf, Option<usize>)>,
    found: Vec<Shared>,
    /// Only what shares this line.
    pub line: Option<usize>,
    search: Option<Search>,
}

/// Lyrics with times, from the file or from beside it.
fn lyrics_near(path: &Path, title: &str, inside: Option<&str>) -> Option<String> {
    let found = auto::from_embedded(inside).filter(|f| f.synced);
    let found = found.or_else(|| auto::find_sidecar(path, title).filter(|f| f.synced));
    found.map(|f| f.text)
}

fn lyrics_online(title: &str, artist: &str, duration: f64) -> Result<Option<String>> {
    let found = auto::find_online(&Query {
        title: title.into(),
        artist: artist.into(),
        album: None,
        duration: (duration > 0.0).then_some(duration),
    })?;
    let timed = found.filter(|m| m.track.is_synced());
    Ok(timed.and_then(|m| m.track.best_text().map(String::from)))
}

pub(super) struct Ask {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    /// From the tags of the file.
    pub inside: Option<String>,
    /// Kept in the library.
    pub kept: Option<String>,
    pub online: bool,
    /// Move them if they are early or late against the recording.
    pub check: bool,
}

/// Find the words of a song and when each is sung. Takes about a second, so
/// it is not for the thread that draws.
pub(super) fn hear(track: &Track, ask: Ask) -> Heard {
    let buf = &track.original;
    let duration = buf.duration_secs();
    let timed = ask.kept.as_deref().filter(|t| lrc::parse(t).is_synced());
    let old = timed.is_some();
    let text = timed.map(String::from);
    let text = text.or_else(|| lyrics_near(&ask.path, &ask.title, ask.inside.as_deref()));
    let text = text.or_else(|| {
        let found = ask
            .online
            .then(|| lyrics_online(&ask.title, &ask.artist, duration));
        found?.ok()?
    })?;
    let mut l = lrc::parse(&text);
    l.compute_ends(duration);
    if ask.check && !old {
        let found = align::estimate_offset(&align::vocal_envelope(buf), &l);
        if let Some(r) = found.filter(|r| r.confident) {
            align::shift(&mut l, r.offset);
            l.recompute_ends(duration);
        }
    }
    let words = coach::find_words(&l.lines, &words::listen(buf));
    // Lyrics someone wrote without times are theirs, and stay.
    let new = ask.kept.is_none().then(|| l.to_lrc());
    Some((new, words))
}

/// When a word is sung.
fn when(words: &Words, (line, word): Spot) -> Option<f64> {
    let line = words.get(line)?;
    // Times from the lyrics may cut a line in other places.
    Some(line.get(word).or(line.last())?.start)
}

impl App {
    /// The words of a deck came.
    pub(super) fn dj_heard(&mut self, i: usize, heard: Heard) {
        let Some((text, words)) = heard else { return };
        let plays = self.deck_plays(i);
        let s = &mut self.dj.decks[i];
        let Some(d) = &mut s.disc else { return };
        d.words = words;
        let want = s.want.take().filter(|w| w.path == d.path);
        let to = want.and_then(|w| when(&d.words, w.to));
        if let (Some(text), Some(st), Some(id)) = (text, &self.store, d.id) {
            let _ = st.set_lyrics(id, &text);
        }
        self.same_again();
        if let Some(to) = to {
            self.dj_cue_at(i, to, plays);
        }
    }

    /// Cue goes there. The song too, unless it plays.
    fn dj_cue_at(&mut self, i: usize, to: f64, plays: bool) {
        self.dj.decks[i].cue = to;
        if !plays && self.dj.decks[i].hand.is_none() {
            self.deck_do(i, Do::Seek(to));
        }
    }

    /// Load a song from the list. One that shares words with the deck that
    /// plays starts on them.
    pub(super) fn dj_load_same(&mut self, i: usize, path: PathBuf, lead: Option<usize>) {
        let shared = self.same_as(&path).cloned();
        self.dj_load(i, path.clone());
        let Some((s, lead)) = shared.zip(lead).filter(|(_, l)| *l != i) else {
            return;
        };
        // Refused, as another plays there.
        if self.dj.decks[i].rx.is_none() {
            return;
        }
        let (to, start) = (s.to, s.start);
        self.dj.decks[i].want = Some(Want { path, to, start });
        let on = &mut self.dj.decks[lead];
        let d = on.disc.as_ref();
        on.meet = d.and_then(|d| when(&d.words, s.from));
    }

    /// Where a song just loaded begins, until its words are found.
    pub(super) fn first_cue(&self, i: usize, path: &Path, other: f64) -> f64 {
        let want = self.dj.decks[i].want.as_ref();
        want.filter(|w| w.path == path).map_or(other, |w| w.start)
    }

    pub(super) fn same_as(&self, path: &Path) -> Option<&Shared> {
        let all = self.dj.same.found.iter();
        all.into_iter().find(|s| Path::new(&s.path) == path)
    }

    /// When the song on the deck sings what this one shares.
    pub(super) fn same_at(&self, lead: usize, s: &Shared) -> Option<f64> {
        when(&self.dj.decks[lead].disc.as_ref()?.words, s.from)
    }

    /// Songs that share words with the one on this deck, best first. They are
    /// looked for in the background and the list is made again when they come.
    pub(super) fn same_paths(&mut self, lead: Option<usize>) -> Vec<String> {
        let paths = |s: &Same| s.found.iter().map(|f| f.path.clone()).collect();
        let Some(d) = lead.and_then(|i| self.dj.decks[i].disc.as_ref()) else {
            self.dj.same.found.clear();
            return Vec::new();
        };
        let want = (d.path.clone(), self.dj.same.line);
        if self.dj.same.made_for.as_ref() == Some(&want) && self.dj.same.library.is_some() {
            return paths(&self.dj.same);
        }
        let text = |w: &Vec<WordTick>| {
            let words: Vec<&str> = w.iter().map(|w| w.text.as_str()).collect();
            words.join(" ")
        };
        let lines = d.words.iter().enumerate();
        let lines = lines.filter(|(n, _)| want.1.is_none_or(|l| l == *n));
        let lines: Vec<(usize, String)> = lines.map(|(n, w)| (n, text(w))).collect();
        let library = self.dj.same.library.clone();
        let all = match &library {
            None => self.store.as_ref().and_then(|st| st.all_lyrics().ok()),
            Some(_) => None,
        };
        let path = want.0.to_string_lossy().into_owned();
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let library = library.unwrap_or_else(|| {
                // The last text of a path counts.
                let all: HashMap<String, String> = all.unwrap_or_default().into_iter().collect();
                Arc::new(Library::new(all.into_iter()))
            });
            let found = library.like(&path, lines.iter().map(|(n, l)| (*n, l.as_str())));
            let _ = tx.send((library, found));
            ctx.request_repaint();
        });
        let s = &mut self.dj.same;
        (s.rx, s.made_for) = (Some(rx), Some(want));
        s.found.clear();
        Vec::new()
    }

    pub(super) fn tick_same(&mut self) {
        let s = &mut self.dj.same;
        if let Some((library, found)) = s.rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            (s.library, s.found, s.rx) = (Some(library), found, None);
            self.dj.songs.stale = true;
        }
        let Some(f) = &mut s.search else { return };
        loop {
            match f.rx.try_recv() {
                Ok((path, text)) => {
                    f.done += 1;
                    if let Some(st) = &self.store {
                        let _ = st.note_lyrics(&path, &text);
                    }
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => break,
            }
        }
        if f.done < f.all {
            self.status = "lrclib.net could not be reached".into();
        }
        self.same_stop();
    }

    fn same_stop(&mut self) {
        self.dj.same.search = None;
        self.same_again();
    }

    /// Lyrics changed. What is still being looked for knows only the old ones.
    fn same_again(&mut self) {
        let s = &mut self.dj.same;
        (s.library, s.rx, s.made_for) = (None, None, None);
        self.dj.songs.stale = true;
    }

    /// The keys over the list of songs with the same words.
    pub(super) fn same_keys(&mut self, ui: &mut egui::Ui) {
        if let Some(f) = &self.dj.same.search {
            if ui.key(format!("Stop: {} of {}", f.done, f.all)).clicked() {
                self.same_stop();
            }
        } else {
            let from = match self.set.auto_lyrics {
                true => "From the files, and from lrclib.net, which receives title and artist",
                false => "From the files and from beside them",
            };
            if ui.key("Find lyrics").on_hover_text(from).clicked() {
                self.find_lyrics();
            }
        }
        let one = self.dj.same.line.is_some();
        if one && ui.key("All lines").clicked() {
            self.dj.same.line = None;
            self.dj.songs.stale = true;
        }
    }

    /// Look for the lyrics of every song that has none yet.
    fn find_lyrics(&mut self) {
        let st = self.store.as_ref();
        let have = st.and_then(|st| st.all_lyrics().ok()).unwrap_or_default();
        let have: HashSet<String> = have.into_iter().map(|h| h.0).collect();
        let todo = self.found.iter().map(|n| &self.index.tracks[*n]);
        let todo = todo.filter(|t| !have.contains(&t.path));
        let one = |t: &corvio_core::library::TrackRow| {
            let name = (t.title.clone(), t.artist.clone());
            (t.path.clone(), name, t.duration)
        };
        let todo: Vec<_> = todo.map(one).collect();
        if todo.is_empty() {
            self.status = "Every song was looked at".into();
            return;
        }
        let (tx, rx) = channel();
        let all = todo.len();
        self.dj.same.search = Some(Search { rx, done: 0, all });
        let (ctx, online) = (self.ctx.clone(), self.set.auto_lyrics);
        std::thread::spawn(move || {
            use corvio_core::audio::decode::read_meta;
            for (path, (title, artist), duration) in todo {
                let file = Path::new(&path);
                let inside = read_meta(file).ok().and_then(|m| m.0.lyrics);
                let near = lyrics_near(file, &title, inside.as_deref());
                let text = match near {
                    Some(text) => Ok(Some(text)),
                    None if online => lyrics_online(&title, &artist, duration),
                    None => Ok(None),
                };
                // Without internet nothing is known about it: ask again later.
                let Ok(text) = text else { return };
                // Nobody listens any more: it was stopped.
                if tx.send((path, text.unwrap_or_default())).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        });
    }

    /// Seconds of the song at the left and the right edge of its wave.
    fn in_view(&self, i: usize) -> (f64, f64) {
        let pace = self.desk().map_or(1.0, |d| d.status.decks[i].tempo());
        let half = SECS * pace.max(0.25) * 0.5;
        let hand = self.dj.decks[i].hand;
        let at = hand.map_or_else(|| self.deck_at(i), |h| h.0);
        (at - half, at + half)
    }

    /// The words in view and where they are, from 0 at the left to 1.
    fn words_in_view(&self, i: usize) -> Vec<(Spot, f32, f32)> {
        let Some(d) = &self.dj.decks[i].disc else {
            return Vec::new();
        };
        let (a, b) = self.in_view(i);
        let place = |t: f64| ((t - a) / (b - a)) as f32;
        let lines = d.words.iter().enumerate();
        // Lines are in order; a word may reach a little over the next line.
        let near = lines.filter(|(_, l)| {
            let (first, last) = (l.first(), l.last());
            first.is_some_and(|w| w.start < b) && last.is_some_and(|w| w.end > a)
        });
        let each = near.flat_map(|(n, l)| l.iter().enumerate().map(move |(k, w)| ((n, k), w)));
        each.filter(|(_, w)| w.end > a && w.start < b)
            .map(|(at, w)| (at, place(w.start), place(w.end)))
            .collect()
    }

    /// The words under the wave. Red where both decks would sing at once. A
    /// click on one puts Cue there and looks for songs that share its line.
    pub(super) fn words_lane(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let t = th();
        let own = self.words_in_view(i);
        let other = self.words_in_view(1 - i);
        let p = ui.painter().with_clip_rect(r);
        let Some(d) = &self.dj.decks[i].disc else {
            return;
        };
        let (mut hit, mut end) = (None, r.left());
        for (spot, a, b) in own {
            let x = |k: f32| r.left() + k * r.width();
            let clash = other.iter().any(|(_, c, d)| *c < b && a < *d);
            let (ink, tall) = if clash {
                (t.miss, 4.0)
            } else {
                (colour(i), 2.0)
            };
            let bar = Rect::from_x_y_ranges(x(a)..=x(b) - 1.0, r.top()..=r.top() + tall);
            p.rect_filled(bar, 0.0, ink);
            let word = &d.words[spot.0][spot.1].text;
            // A word may stand a little late, but not over the one before it.
            let from = x(a).max(end);
            if from - x(a) > 24.0 {
                continue;
            }
            let at = pos2(from, r.top() + 3.0);
            let galley = p.layout_no_wrap(word.clone(), FontId::proportional(12.0), t.text);
            let whole = Rect::from_min_size(at, galley.size());
            end = whole.right() + 5.0;
            let touch = whole.union(bar).intersect(r);
            // Too small for a finger, which would make the song jump.
            let sense = match self.dj.touch.on {
                true => Sense::hover(),
                false => Sense::click(),
            };
            let resp = ui.interact(touch, ui.id().with(("word", i, spot)), sense);
            let kind = egui::WidgetType::Button;
            resp.widget_info(|| egui::WidgetInfo::labeled(kind, true, word));
            let ink = match (resp.hovered(), self.dj.same.line == Some(spot.0)) {
                (true, _) => t.lit,
                (_, true) => colour(i),
                _ => t.text,
            };
            p.galley_with_override_text_color(at, galley, ink);
            if resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                hit = Some(spot);
            }
        }
        let Some(spot) = hit else { return };
        if let Some(to) = when(&d.words, spot) {
            self.dj_cue_at(i, to, self.deck_plays(i));
        }
        if self.lead_deck() == Some(i) {
            self.dj.same.line = Some(spot.0);
            self.dj.songs.stale = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::look::Look;
    use std::path::PathBuf;

    /// Two songs that share words: the second is loaded from the list and
    /// waits on them.
    #[test]
    fn a_song_starts_on_the_words_it_shares() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let name = "Corvio Demo - Line by Line";
        let dir = tempfile_dir("same");
        for (to, text) in [
            ("One", None),
            (
                "Two",
                Some("[00:03.00]Nothing here\n[00:12.00]Know every word you say\n[00:15.00]"),
            ),
            ("Three", Some("[00:03.00]Nothing at all\n[00:15.00]")),
        ] {
            // Backwards it is another song to the library.
            let mut wav = std::fs::read(demo.join(format!("{name}.wav"))).unwrap();
            if to != "One" {
                let whole = (wav.len() - 44) / 4 * 4;
                let sound = &mut wav[44..44 + whole];
                sound.reverse();
                sound.chunks_exact_mut(2).for_each(|x| x.swap(0, 1));
            }
            std::fs::write(dir.join(format!("{to}.wav")), wav).unwrap();
            let lrc = dir.join(format!("{to}.lrc"));
            match text {
                Some(t) => std::fs::write(lrc, t).unwrap(),
                None => drop(std::fs::copy(demo.join(format!("{name}.lrc")), lrc).unwrap()),
            }
        }
        let mut look = Look::dj();
        look.run(&format!("music:{};wait:0.1", dir.display()));
        let words = |look: &mut Look, i: usize| {
            for _ in 0..200 {
                look.run("wait:0.1");
                let state = look.app.state();
                let app = state.app();
                let disc = app.dj.decks[i].disc.as_ref();
                if disc.is_some_and(|d| !d.words.is_empty()) {
                    return;
                }
            }
            panic!("no words on deck {i}");
        };
        // The list is open before there are any words.
        look.run("click:Same words;wait:0.1");
        look.app.state().app().dj_load(0, dir.join("One.wav"));
        words(&mut look, 0);
        // A word is clicked: the deck stands on it.
        look.run("wait:0.1;click:Sing;wait:0.2");
        {
            let state = look.app.state();
            let app = state.app();
            let sung = app.dj.decks[0].disc.as_ref().unwrap().words[0][0].start;
            assert!((app.dj.decks[0].cue - sung).abs() < 1e-6);
            assert_eq!(app.dj.same.line, Some(0));
        }
        look.run("click:All lines;click:Find lyrics");
        let list = |look: &Look| look.app.state().app().dj.songs.list.len();
        for _ in 0..100 {
            look.run("wait:0.1");
            if list(&look) > 0 {
                break;
            }
        }
        assert_eq!(list(&look), 1, "only the song that shares words");
        look.run("wait:0.6;double:Two;wait:0.1");
        assert!(look.app.state().app().dj.decks[1].rx.is_some(), "loading");
        words(&mut look, 1);
        let state = look.app.state();
        let app = state.app();
        let d = app.dj.decks[1].disc.as_ref().unwrap();
        // "every" of "Know every word you say".
        let to = d.words[1][1].start;
        assert!(to > 11.0 && (app.dj.decks[1].cue - to).abs() < 1e-6);
        let meet = app.dj.decks[0].meet.expect("where the first one sings it");
        assert!((meet - 13.04).abs() < 0.5, "{meet}");
        let _ = std::fs::remove_dir_all(dir);
    }

    fn tempfile_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("corvio-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
