//! DJ: two decks, the mixer between them, the songs below. The sound is in
//! core `audio/desk.rs`; the layout is the one DJ programs share, so that
//! hands which know one know this too.

use super::hands::Act;
use super::*;
use crate::hud::{self, Dial};
use crate::theme::shade;
use corvio_core::audio::desk::{tape, Desk, Do, Order, Phones, DECKS, SAMPLES, UNITS};
use corvio_core::dsp::rack::{Set as Effect, KINDS};
use corvio_core::dsp::tempo::Grid;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

use egui::{pos2, vec2, Align2, FontId, Mesh, Rect, Sense, Stroke};

#[path = "layouts.rs"]
mod layouts;
#[path = "same.rs"]
mod same;
#[path = "songs.rs"]
mod songs;
#[path = "touch.rs"]
mod touch;

const JUMPS: [f64; 8] = [-32.0, -16.0, -4.0, -1.0, 32.0, 16.0, 4.0, 1.0];
const GRID: [(&str, &str); 8] = [
    ("Here", "The first beat of a bar is here"),
    ("Left", "All beats 5 ms earlier"),
    ("Right", "All beats 5 ms later"),
    ("Tap", "Tap the beat, four times or more"),
    ("1/2", "Half the tempo"),
    ("x2", "Twice the tempo"),
    ("Bar", "The bar begins one beat later"),
    ("Reset", "As it was found"),
];
/// Columns of a wave for each second of the song.
const FINE: f64 = 150.0;
/// Seconds of a song that fit on its wave.
const SECS: f64 = 7.0;
const NAMES: [&str; DECKS] = ["A", "B"];

type Tape = std::thread::JoinHandle<Result<PathBuf>>;

/// A song on a deck, looked at once when it is loaded.
pub(super) struct Disc {
    path: PathBuf,
    id: Option<SongId>,
    title: String,
    artist: String,
    track: SharedTrack,
    duration: f64,
    grid: Option<Grid>,
    /// As it was found, before it was moved by hand.
    found: Option<Grid>,
    key: String,
    peaks: Vec<(f32, f32)>,
    /// How loud low, middle and high are, for each column.
    wave: Vec<[u8; 3]>,
    cover: Option<egui::TextureHandle>,
    pub cues: [Option<f64>; 8],
    /// Line by line, once they are found.
    words: same::Words,
}

/// What a thread sends back.
struct Read {
    path: PathBuf,
    meta: corvio_core::audio::decode::TrackMeta,
    print: Vec<u32>,
    track: SharedTrack,
    grid: Option<Grid>,
    key: String,
    peaks: Vec<(f32, f32)>,
    wave: Vec<[u8; 3]>,
    cover: Option<egui::ColorImage>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Pads {
    /// Whatever the deck shows.
    Here,
    Cues,
    Rolls,
    Jumps,
    Samples,
    Grid,
}

const PADS: [(Pads, &str); 5] = [
    (Pads::Cues, "Cues"),
    (Pads::Rolls, "Rolls"),
    (Pads::Jumps, "Jumps"),
    (Pads::Samples, "Samples"),
    (Pads::Grid, "Beats"),
];

/// A short sound under a pad.
struct Sample {
    path: PathBuf,
    name: String,
    /// Over and over until it is hit again.
    again: bool,
}

type Sound = (
    usize,
    PathBuf,
    Result<Arc<corvio_core::audio::buffer::AudioBuffer>>,
);

/// Tempo and key being found for a whole list.
struct Finding {
    rx: Receiver<(String, Option<(f64, String)>)>,
    done: usize,
    all: usize,
}

pub(super) struct Side {
    pub disc: Option<Disc>,
    rx: Option<Receiver<Result<Read>>>,
    words: Option<Receiver<same::Heard>>,
    /// The word the song being loaded is to start on.
    want: Option<same::Want>,
    /// Where it sings what the other deck waits to sing.
    meet: Option<f64>,
    /// Where Cue goes, in seconds.
    cue: f64,
    /// Cue or a pad is held, and the deck goes back when it is let go.
    held: Option<f64>,
    /// The platter: where the hand has it, and whether the song was playing.
    pub hand: Option<(f64, bool)>,
    pub around: Option<(f64, f64)>,
    /// Beats of a loop.
    pub beats: f64,
    /// Beats of a jump.
    pub hop: f64,
    roll: Option<usize>,
    pub pads: Pads,
    pub gain: f64,
    /// Low, middle, high in percent.
    pub bands: [f64; 3],
    pub filter: f64,
    pub fader: f64,
    /// Percent faster or slower, and how far the fader goes.
    pub tempo: f64,
    pub range: f64,
    lock: bool,
    key: f64,
    pub sync: bool,
    pub listen: bool,
    pub vocals: bool,
    /// A song that waits for a second click, as another is playing.
    /// After a loop, a scratch or a reverse, go on where the song would be.
    pub slip: bool,
    /// Moments the beat was tapped.
    taps: Vec<Instant>,
    ask: Option<PathBuf>,
    disc_view: crate::visual::Visual,
}

impl Side {
    fn new() -> Self {
        Self {
            disc: None,
            rx: None,
            words: None,
            want: None,
            meet: None,
            cue: 0.0,
            held: None,
            hand: None,
            around: None,
            beats: 4.0,
            hop: 4.0,
            roll: None,
            pads: Pads::Cues,
            gain: 0.0,
            bands: [100.0; 3],
            filter: 0.0,
            fader: 100.0,
            tempo: 0.0,
            range: 8.0,
            lock: true,
            key: 0.0,
            sync: false,
            listen: false,
            vocals: true,
            slip: false,
            taps: Vec::new(),
            ask: None,
            disc_view: Default::default(),
        }
    }

    pub(super) fn beat(&self) -> f64 {
        let grid = self.disc.as_ref().and_then(|d| d.grid);
        grid.map_or(0.5, |g| g.beat)
    }

    /// The nearest beat, if the song has one.
    fn snap(&self, at: f64) -> f64 {
        let grid = self.disc.as_ref().and_then(|d| d.grid);
        grid.map_or(at, |g| g.snap(at, 1.0)).max(0.0)
    }
}

pub(super) struct Unit {
    pub set: Effect,
    beats: f64,
    to: [bool; DECKS],
}

pub(super) struct Dj {
    pub hands: hands::Hands,
    desk: Option<Desk>,
    pub decks: [Side; DECKS],
    pub units: [Unit; UNITS],
    pub cross: f64,
    curve: bool,
    pub volume: f64,
    /// The decks show all their keys, in the open layout.
    full: bool,
    layouts: crate::arrange::Arrange,
    /// The layouts kept last time were read; new ones wait to be kept.
    read: bool,
    wait: bool,
    moment: layouts::Moment,
    pub songs: songs::Songs,
    touch: touch::Touch,
    same: same::Same,
    pub phones_mix: f64,
    pub phones_volume: f64,
    split: bool,
    samples: [Option<Sample>; SAMPLES],
    sounds: Option<(std::sync::mpsc::Sender<Sound>, Receiver<Sound>)>,
    /// The chosen row of the songs, and whether it was just moved to.
    pick: usize,
    picked: bool,
    played: HashSet<PathBuf>,
    finding: Option<Finding>,
    /// The device of the headphones, by its name.
    phones: Option<(String, Phones)>,
    tape: Option<(Tape, Instant)>,
    /// The next song comes by itself: since when they change over.
    auto: bool,
    change: Option<Instant>,
    cross_to: usize,
    /// Whether the player sounded a moment ago.
    player: bool,
    /// Tempo and key of songs that were on a deck, by path.
    known: HashMap<String, Option<(f64, String)>>,
}

impl Default for Dj {
    fn default() -> Self {
        Self {
            hands: Default::default(),
            desk: None,
            decks: [Side::new(), Side::new()],
            units: [0, 1].map(|k| Unit {
                set: Effect {
                    kind: KINDS[k].0,
                    ..Default::default()
                },
                beats: 1.0,
                to: [true; DECKS],
            }),
            cross: 0.0,
            curve: false,
            volume: 100.0,
            full: true,
            layouts: {
                let mut all = crate::arrange::Arrange::new(&layouts::KINDS, &layouts::BASE);
                all.now = 1;
                all
            },
            read: false,
            wait: false,
            moment: Default::default(),
            songs: Default::default(),
            touch: Default::default(),
            same: Default::default(),
            phones_mix: 0.0,
            phones_volume: 0.55,
            split: false,
            samples: Default::default(),
            sounds: None,
            pick: 0,
            picked: false,
            played: HashSet::new(),
            finding: None,
            phones: None,
            tape: None,
            auto: false,
            change: None,
            cross_to: 1,
            player: false,
            known: HashMap::new(),
        }
    }
}

/// Deck A has the colour of the song everywhere else, deck B that of the
/// singer.
pub(super) fn colour(i: usize) -> Color32 {
    [th().song, th().you][i]
}

fn read(path: PathBuf) -> Result<Read> {
    use corvio_core::practice::harmony;
    let (buf, meta) = decode_file(&path)?;
    let failed = |_| anyhow::anyhow!("The song could not be read");
    let (print, gain, grid, key, wave, cover) = std::thread::scope(|s| {
        let print = s.spawn(|| fingerprint::fingerprint(&buf));
        let gain = s.spawn(|| corvio_core::dsp::loudness::gain(&buf));
        let grid = s.spawn(|| corvio_core::dsp::tempo::grid(&buf));
        let key = s.spawn(|| harmony::Key::find(&harmony::chroma(&buf), &[]).name());
        let wave = s.spawn(|| columns(&buf));
        let cover = s.spawn(|| {
            let bytes = corvio_core::audio::cover::find(&path)?;
            read_cover(&bytes)
        });
        anyhow::Ok((
            print.join().map_err(failed)?,
            gain.join().map_err(failed)?,
            grid.join().map_err(failed)?,
            key.join().map_err(failed)?,
            wave.join().map_err(failed)?,
            cover.join().unwrap_or_default(),
        ))
    })?;
    let peaks = buf.peaks(1200);
    let quiet = if karaoke::can_cancel(&buf) {
        Quiet::Cancel
    } else {
        Quiet::Same
    };
    Ok(Read {
        path,
        meta,
        print,
        track: Arc::new(Track {
            gain,
            ..Track::new(buf, quiet)
        }),
        grid,
        key,
        peaks,
        wave,
        cover: cover.map(|c| c.art),
    })
}

/// How loud the low, middle and high parts are, all along the song.
fn columns(buf: &corvio_core::audio::buffer::AudioBuffer) -> Vec<[u8; 3]> {
    let rate = buf.sample_rate as f64;
    let step = rate / FINE;
    let n = (buf.len() as f64 / step) as usize;
    let part = |hz: f64| (1.0 - (-std::f64::consts::TAU * hz / rate).exp()) as f32;
    let (a, b) = (part(180.0), part(2500.0));
    let left = &buf.channels[0];
    let (mut low, mut mid) = (0f32, 0f32);
    let all: Vec<[f32; 3]> = (0..n)
        .map(|k| {
            let from = (k as f64 * step) as usize;
            let mut most = [0f32; 3];
            for x in &left[from..(from + step as usize).min(left.len())] {
                low += (x - low) * a;
                mid += (x - mid) * b;
                for (m, v) in most.iter_mut().zip([low, mid - low, x - mid]) {
                    *m = m.max(v.abs());
                }
            }
            // High sounds are quiet; they would not be seen.
            let by = [1.1, 1.0, 1.5];
            std::array::from_fn(|i| most[i] * by[i])
        })
        .collect();
    // As tall as there is room for, but for the few loudest moments.
    let mut tall: Vec<f32> = all.iter().map(|c| c[0].max(c[1]).max(c[2])).collect();
    tall.sort_unstable_by(f32::total_cmp);
    let full = tall.get(tall.len() * 99 / 100).map_or(1.0, |x| x.max(0.01));
    let small = |x: f32| (x / full * 255.0).min(255.0) as u8;
    all.into_iter().map(|c| c.map(small)).collect()
}

fn text(p: &egui::Painter, at: egui::Pos2, to: Align2, s: &str, size: f32, ink: Color32) -> Rect {
    p.text(at, to, s, FontId::proportional(size), ink)
}

/// Lamps from below: green, and the last ones in the warning colour.
fn lamps(p: &egui::Painter, r: Rect, level: f32) {
    let t = th();
    const N: usize = 16;
    let tall = r.height() / N as f32;
    for k in 0..N {
        let f = k as f32 / N as f32;
        let ink = match f {
            f if f > 0.88 => t.miss,
            f if f > 0.72 => t.song,
            _ => t.you,
        };
        let y = r.bottom() - (k as f32 + 1.0) * tall;
        let one = Rect::from_min_size(pos2(r.left(), y + 1.0), vec2(r.width(), tall - 2.0));
        // Evenly by ear.
        let on = level > 0.002 && (20.0 * level.log10() + 48.0) / 48.0 > f;
        p.rect_filled(one, 1.0, ink.gamma_multiply(if on { 1.0 } else { 0.16 }));
    }
}

pub(super) fn boxed(
    ui: &mut egui::Ui,
    r: Rect,
    name: impl std::hash::Hash,
    across: bool,
) -> egui::Ui {
    let l = if across {
        egui::Layout::left_to_right(Align::Center)
    } else {
        egui::Layout::top_down(Align::Center)
    };
    let mut own = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(l).id_salt(name));
    own.spacing_mut().item_spacing = vec2(4.0, 4.0);
    own.spacing_mut().button_padding.x = 4.0;
    own.spacing_mut().interact_size.y = 24.0;
    own
}

impl App {
    pub(super) fn desk(&self) -> Option<&Desk> {
        self.dj.desk.as_ref()
    }

    pub(super) fn deck_do(&self, i: usize, what: Do) {
        if let Some(d) = self.desk() {
            d.tell(i, what);
        }
    }

    pub(super) fn deck_at(&self, i: usize) -> f64 {
        self.desk().map_or(0.0, |d| d.status.decks[i].position())
    }

    pub(super) fn deck_plays(&self, i: usize) -> bool {
        self.desk().is_some_and(|d| d.status.decks[i].is_playing())
    }

    /// Whether the decks sound: then they are what the song key leads to.
    pub(super) fn dj_plays(&self) -> bool {
        (0..DECKS).any(|i| self.deck_plays(i))
    }

    pub(super) fn dj_stop(&mut self) {
        (0..DECKS).for_each(|i| self.deck_do(i, Do::Pause));
    }

    /// The desk is made when DJ is opened for the first time.
    pub(super) fn dj_open(&mut self) {
        self.send(Command::Pause);
        self.dj.songs.stale = true;
        if self.dj.desk.is_none() {
            self.desk_open();
        }
        // After that: the search must not hold the device the desk needs.
        self.look_for_devices();
    }

    fn desk_open(&mut self) {
        let new = if std::env::var_os("CORVIO_TEST_MIC").is_some() {
            Ok(Desk::silent())
        } else {
            Desk::new(&self.set.output)
        };
        match new {
            Ok(d) => {
                self.dj.desk = Some(d);
                self.hands_open();
                self.samples_open();
            }
            Err(e) => self.status = format!("Can't play sound: {e:#}"),
        }
    }

    /// Other speakers were chosen: the same songs and places on a new desk.
    pub(super) fn desk_again(&mut self) {
        let Some(old) = self.dj.desk.take() else {
            return;
        };
        let at: [f64; DECKS] = std::array::from_fn(|i| old.status.decks[i].position());
        drop(old);
        self.dj_phones(None);
        self.dj_open();
        self.desk_fill(at);
    }

    /// There was no sound when DJ was opened, maybe as another program had the
    /// device. Who presses a key wants to hear something: try again.
    fn desk_there(&mut self) {
        if self.dj.desk.is_none() {
            self.desk_open();
            self.desk_fill([0.0; DECKS]);
        }
    }

    fn desk_fill(&mut self, at: [f64; DECKS]) {
        let Some(desk) = &self.dj.desk else { return };
        for (i, at) in at.into_iter().enumerate() {
            if let Some(d) = &self.dj.decks[i].disc {
                desk.load(i, d.track.clone(), d.grid);
                self.deck_do(i, Do::Seek(at));
                self.send_deck(i);
            }
        }
        (0..self.dj.units.len()).for_each(|k| self.send_unit(k));
        self.send_cross();
    }

    /// Where a song goes when nobody says where.
    pub(super) fn free_deck(&self) -> usize {
        let decks = &self.dj.decks;
        let empty = |i: &usize| decks[*i].disc.is_none() && decks[*i].rx.is_none();
        let quiet = |i: &usize| !self.deck_plays(*i);
        let find = |f: &dyn Fn(&usize) -> bool| (0..DECKS).find(f);
        find(&empty).or(find(&quiet)).unwrap_or(0)
    }

    /// Put a song on a deck. One that plays is not replaced at once.
    pub(super) fn dj_load(&mut self, i: usize, path: PathBuf) {
        let plays = self.deck_plays(i);
        let side = &mut self.dj.decks[i];
        if plays && side.ask.as_ref() != Some(&path) {
            side.ask = Some(path);
            self.status = format!("Deck {} is playing. Load again to replace it", NAMES[i]);
            return;
        }
        side.ask = None;
        side.want = None;
        self.next_drop(&path);
        let side = &mut self.dj.decks[i];
        let (tx, rx) = channel();
        side.rx = Some(rx);
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(read(path));
            ctx.request_repaint();
        });
    }

    pub(super) fn tick_dj(&mut self) {
        // One of the two sounds: whatever was started last.
        let player = self.is_playing();
        if player && !self.dj.player {
            self.dj_stop();
        }
        self.dj.player = player;
        let decks = self.dj_plays();
        {
            let mut s = self.playing.state();
            (s.awake, s.decks) = (self.set.awake, decks);
            if let Some((_, volume)) = &mut s.sleep {
                *volume = self.set.volume as f32;
            }
        }
        for i in 0..DECKS {
            let Some(rx) = &self.dj.decks[i].rx else {
                continue;
            };
            let Ok(got) = rx.try_recv() else { continue };
            self.dj.decks[i].rx = None;
            match got {
                Ok(r) => self.dj_loaded(i, r),
                Err(e) => self.status = format!("Can't open it: {e:#}"),
            }
        }
        for i in 0..DECKS {
            let rx = self.dj.decks[i].words.as_ref();
            if let Some(heard) = rx.and_then(|rx| rx.try_recv().ok()) {
                self.dj.decks[i].words = None;
                self.dj_heard(i, heard);
            }
        }
        self.tick_same();
        if self.dj.desk.is_some() {
            self.tick_hands();
            self.tick_moment();
            self.tick_samples();
            self.tick_finding();
        }
        if self.dj.auto {
            self.dj_auto();
        }
        let done = self.dj.tape.as_ref().is_some_and(|t| t.0.is_finished());
        if let Some((t, _)) = self.dj.tape.take_if(|_| done) {
            self.status = match t.join() {
                Ok(Ok(p)) => format!("Saved {}", p.display()),
                Ok(Err(e)) => format!("Could not record: {e:#}"),
                Err(_) => "Could not record".into(),
            };
        }
        if let Some(d) = &self.dj.desk {
            d.collect_garbage();
            if self.tab == Tab::Dj && self.dj_plays() {
                self.ctx.request_repaint();
            }
        }
    }

    fn dj_loaded(&mut self, i: usize, r: Read) {
        let (fa, ft) = guess_from_filename(&r.path);
        let title = r.meta.title.unwrap_or(ft);
        let artist = r.meta.artist.unwrap_or(fa);
        let duration = r.track.original.duration_secs();
        let path = r.path.to_string_lossy().into_owned();
        let mut cues = [None; 8];
        let mut id = None;
        let mut grid = r.grid;
        if let Some(st) = &self.store {
            id = st
                .identify_song(&r.print, &title, &artist, &path, duration)
                .ok();
            let kept = id.and_then(|id| st.setting(&format!("pads_{id}")).ok().flatten());
            let mut kept = kept.iter().flat_map(|p| p.split(','));
            cues = std::array::from_fn(|_| kept.next().and_then(|x| x.parse().ok()));
            // Put right by hand before.
            let own = id.and_then(|id| st.setting(&format!("grid_{id}")).ok().flatten());
            let own = own.and_then(|t| {
                let (a, b) = t.split_once(',')?;
                Some((a.parse().ok()?, b.parse().ok()?))
            });
            if let Some((first, beat)) = own.filter(|g: &(f64, f64)| g.1 > 0.05) {
                grid = Some(Grid { first, beat });
            }
            if let Some(g) = grid {
                let text = format!("{:.2},{}", g.bpm(), r.key);
                let _ = st.set_setting(&tempo_name(&path), &text);
            }
        }
        self.dj.known.remove(&path);
        let cover = r.cover.map(|c| {
            self.ctx
                .load_texture("deck", c, egui::TextureOptions::LINEAR)
        });
        if let Some(d) = &self.dj.desk {
            d.load(i, r.track.clone(), grid);
        }
        let kept = id.and_then(|id| self.store.as_ref()?.lyrics(id).ok().flatten());
        let ask = same::Ask {
            path: r.path.clone(),
            title: title.clone(),
            artist: artist.clone(),
            inside: r.meta.lyrics,
            kept,
            online: self.set.auto_lyrics,
            check: self.set.check_timing,
        };
        let (tx, rx) = channel();
        let (track, ctx) = (r.track.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(same::hear(&track, ask));
            ctx.request_repaint();
        });
        // Begins where the first beat is, not in the silence before it.
        let first = self.first_cue(i, &r.path, grid.map_or(0.0, |g| g.first));
        // What was agreed with the song that lay here is over.
        if self.dj.decks[i].want.is_none() {
            self.dj.decks[1 - i].meet = None;
        }
        let s = &mut self.dj.decks[i];
        (s.cue, s.meet, s.words) = (first, None, Some(rx));
        (s.around, s.roll, s.hand, s.held) = (None, None, None, None);
        s.disc = Some(Disc {
            path: r.path,
            id,
            title,
            artist,
            duration,
            track: r.track,
            grid,
            found: r.grid,
            key: r.key,
            peaks: r.peaks,
            wave: r.wave,
            cover,
            cues,
            words: Vec::new(),
        });
        self.deck_do(i, Do::Seek(self.dj.decks[i].cue));
        self.send_deck(i);
    }

    /// A song on a deck whose vocals are off and still have to be taken out.
    pub(super) fn dj_hushed(&self) -> Option<SharedTrack> {
        let hushed = self.dj.decks.iter().filter(|s| !s.vocals);
        let mut songs = hushed.filter_map(|s| s.disc.as_ref()).map(|d| &d.track);
        songs.find(|t| t.clean.get().is_none()).cloned()
    }

    /// Go on with the next song of the list by itself, on the beat.
    /// shortcut: this runs with the screen, so not while the window is
    /// minimised.
    fn dj_auto(&mut self) {
        const BEATS: f64 = 32.0;
        let Some(lead) = (0..DECKS).find(|i| self.deck_plays(*i)) else {
            return;
        };
        let secs = {
            let s = &self.dj.decks[lead];
            let tempo = self.desk().map_or(1.0, |d| d.status.decks[lead].tempo());
            (BEATS * s.beat() / tempo.max(0.25)).min(20.0)
        };
        if let Some(from) = self.dj.change {
            // Towards the deck that was started last.
            let f = (from.elapsed().as_secs_f64() / secs).min(1.0);
            let to = if self.dj.cross_to == 1 { 1.0 } else { -1.0 };
            self.dj.cross = to * (2.0 * f - 1.0);
            if let Some(d) = self.desk() {
                d.send(Order::Cross(self.dj.cross as f32));
            }
            if f >= 1.0 {
                self.dj.change = None;
                let (new, old) = (self.dj.cross_to, 1 - self.dj.cross_to);
                self.dj_sync(new, false);
                self.deck_do(old, Do::Pause);
                self.dj.decks[old].disc = None;
            }
            self.ctx.request_repaint();
            return;
        }
        let other = 1 - lead;
        let (rest, now) = match &self.dj.decks[lead].disc {
            Some(d) => (d.duration - self.deck_at(lead), d.path.clone()),
            None => return,
        };
        let ready = &self.dj.decks[other];
        if ready.disc.is_none() && ready.rx.is_none() {
            if let Some(path) = self.after(&now) {
                self.dj_load(other, path);
            }
        } else if ready.disc.is_some() && rest < secs + 1.0 {
            self.dj.cross_to = other;
            self.dj.change = Some(Instant::now());
            self.dj_sync(other, true);
            self.dj_play(other);
        }
    }

    fn dj_record(&mut self) {
        let Some(desk) = &self.dj.desk else { return };
        if self.dj.tape.is_some() {
            desk.send(Order::Record(None));
            return;
        }
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let name = format!("Mix {}.wav", now.map_or(0, |t| t.as_secs()));
        match tape(mixes().join(name), desk.rate) {
            Ok((t, tx)) => {
                desk.send(Order::Record(Some(tx)));
                self.dj.tape = Some((t, Instant::now()));
            }
            Err(e) => self.status = format!("Could not record: {e:#}"),
        }
    }

    fn dj_phones(&mut self, name: Option<String>) {
        let Some(desk) = &self.dj.desk else { return };
        desk.send(Order::Phones(None));
        self.dj.phones = None;
        let Some(name) = name else { return };
        match Phones::new(&name, desk.rate) {
            Ok((p, tx)) => {
                desk.send(Order::Phones(Some(tx)));
                self.dj.phones = Some((name, p));
            }
            Err(e) => self.status = format!("Can't use {name}: {e:#}"),
        }
    }

    /// Tell the desk how a deck is set.
    pub(super) fn send_deck(&self, i: usize) {
        let s = &self.dj.decks[i];
        let level = s.disc.as_ref().map_or(1.0, |d| d.track.gain);
        let gain = level * 10f32.powf(s.gain as f32 / 20.0);
        for what in [
            Do::Gain(gain),
            Do::Bands(s.bands.map(|b| (b / 100.0) as f32)),
            Do::Filter((s.filter / 100.0) as f32),
            Do::Fader((s.fader / 100.0) as f32),
            Do::KeyLock(s.lock),
            Do::Key(s.key),
            Do::Vocals(s.vocals),
            Do::Listen(s.listen),
        ] {
            self.deck_do(i, what);
        }
        if !s.sync {
            self.deck_do(i, Do::Tempo(1.0 + s.tempo / 100.0));
        }
    }

    pub(super) fn send_unit(&self, k: usize) {
        let Some(d) = self.desk() else { return };
        let u = &self.dj.units[k];
        // The beat of the deck it works on, as fast as that one plays.
        let i = u.to.iter().position(|on| *on).unwrap_or(0);
        let tempo = d.status.decks[i].tempo().max(0.25);
        let secs = (self.dj.decks[i].beat() * u.beats / tempo) as f32;
        d.send(Order::Unit(k, Effect { secs, ..u.set }, u.to));
    }

    // ---- what the keys do ------------------------------------------------------

    pub(super) fn dj_play(&mut self, i: usize) {
        if self.dj.decks[i].disc.is_none() {
            return;
        }
        self.desk_there();
        // Held Cue and then Play: it goes on.
        self.dj.decks[i].held = None;
        let what = if self.deck_plays(i) && self.dj.decks[i].hand.is_none() {
            Do::Pause
        } else {
            self.send(Command::Pause);
            let path = self.dj.decks[i].disc.as_ref().map(|d| d.path.clone());
            if let Some(path) = path {
                self.note_played(path);
            }
            Do::Play
        };
        self.deck_do(i, what);
    }

    /// While playing: back to the cue, and stop. At the cue: play for as long
    /// as it is held. Elsewhere: the cue is here now.
    pub(super) fn dj_cue(&mut self, i: usize) {
        self.desk_there();
        let (at, plays) = (self.deck_at(i), self.deck_plays(i));
        let s = &mut self.dj.decks[i];
        if s.disc.is_none() {
            return;
        }
        let cue = s.cue;
        if plays {
            self.deck_do(i, Do::Pause);
            self.deck_do(i, Do::Seek(cue));
        } else if (at - cue).abs() < 0.03 {
            s.held = Some(cue);
            self.deck_do(i, Do::Play);
        } else {
            s.cue = s.snap(at);
            let to = s.cue;
            self.deck_do(i, Do::Seek(to));
        }
    }

    /// Go to a kept moment, or keep this one.
    fn press_cue(&mut self, i: usize, k: usize) {
        let at = self.dj.decks[i].snap(self.deck_at(i));
        let cue = self.dj.decks[i].disc.as_ref().map(|d| d.cues[k]);
        match cue {
            Some(Some(to)) => self.deck_do(i, Do::Seek(to)),
            Some(None) => self.keep_cue(i, k, Some(at)),
            None => {}
        }
    }

    /// Cue and pads that count only while they are held.
    pub(super) fn let_go_keys(&mut self, i: usize) {
        if let Some(to) = self.dj.decks[i].held.take() {
            self.deck_do(i, Do::Pause);
            self.deck_do(i, Do::Seek(to));
        }
        if self.dj.decks[i].roll.take().is_some() {
            self.deck_do(i, Do::Roll(None));
            self.deck_do(i, Do::Loop(self.dj.decks[i].around));
        }
    }

    pub(super) fn let_go_hand(&mut self, i: usize) {
        if let Some((at, played)) = self.dj.decks[i].hand.take() {
            self.deck_do(i, Do::Hold(None));
            self.deck_do(i, Do::Seek(at));
            if played {
                self.slip_back(i);
                self.deck_do(i, Do::Play);
            }
        }
    }

    fn slip_away(&self, i: usize) {
        if self.dj.decks[i].slip {
            self.deck_do(i, Do::Leave);
        }
    }

    fn slip_back(&self, i: usize) {
        if self.dj.decks[i].slip {
            self.deck_do(i, Do::Back);
        }
    }

    pub(super) fn dj_reverse(&mut self, i: usize, on: bool) {
        if on {
            self.slip_away(i);
        }
        self.deck_do(i, Do::Reverse(on));
        if !on {
            self.slip_back(i);
        }
    }

    pub(super) fn dj_brake(&mut self, i: usize) {
        self.deck_do(i, Do::Brake(0.8));
    }

    pub(super) fn send_cross(&self) {
        if let Some(d) = self.desk() {
            d.send(Order::Cross(self.dj.cross as f32));
            d.send(Order::Curve(if self.dj.curve { 1.0 } else { 0.0 }));
        }
    }

    /// Repeat so many beats from here, or go on.
    pub(super) fn dj_loop_key(&mut self, i: usize) {
        let s = &self.dj.decks[i];
        if s.disc.is_none() {
            return;
        }
        let from = s.snap(self.deck_at(i));
        let new = (from, from + s.beats * s.beat());
        self.dj_loop(i, s.around.is_none().then_some(new));
    }

    pub(super) fn dj_loop_in(&mut self, i: usize) {
        let s = &self.dj.decks[i];
        let from = s.snap(self.deck_at(i));
        let to = s.around.map(|a| a.1).filter(|b| *b > from + 0.02);
        let to = to.unwrap_or(from + s.beats * s.beat());
        self.dj_loop(i, Some((from, to)));
    }

    pub(super) fn dj_loop_out(&mut self, i: usize) {
        let s = &self.dj.decks[i];
        let to = s.snap(self.deck_at(i));
        let from = s.around.map_or(s.cue, |a| a.0);
        if to > from + 0.02 {
            self.dj_loop(i, Some((from, to)));
        }
    }

    /// A pad goes down, by hand, key or controller.
    pub(super) fn dj_pad(&mut self, i: usize, k: usize) {
        let s = &self.dj.decks[i];
        if s.disc.is_none() && s.pads != Pads::Samples {
            return;
        }
        match s.pads {
            Pads::Here | Pads::Cues => self.press_cue(i, k),
            Pads::Rolls => {
                let long = 2f64.powi(k as i32 - 5) * s.beat();
                self.dj.decks[i].roll = Some(k);
                self.deck_do(i, Do::Roll(Some(long)));
            }
            Pads::Jumps => {
                self.deck_do(i, Do::Jump(JUMPS[k] * s.beat()));
            }
            Pads::Samples => match &self.dj.samples[k] {
                Some(x) => {
                    let again = x.again;
                    if let Some(d) = self.desk() {
                        d.send(Order::Hit(k, again));
                    }
                }
                None => self.sample_new(i, k),
            },
            Pads::Grid => self.grid_pad(i, k),
        }
    }

    // ---- beats put right by hand -------------------------------------------------

    fn grid_pad(&mut self, i: usize, k: usize) {
        let at = self.deck_at(i);
        let s = &mut self.dj.decks[i];
        let Some(d) = &mut s.disc else { return };
        let mut g = d.grid.unwrap_or(Grid {
            first: at,
            beat: 0.5,
        });
        match k {
            0 => g.first = at,
            1 => g.first -= 0.005,
            2 => g.first += 0.005,
            3 => {
                let now = Instant::now();
                // After a pause it is a new count.
                if s.taps.last().is_some_and(|t| t.elapsed().as_secs() >= 2) {
                    s.taps.clear();
                }
                s.taps.push(now);
                let n = s.taps.len();
                if n < 4 {
                    return;
                }
                let desk = self.dj.desk.as_ref();
                let pace = desk.map_or(1.0, |d| d.status.decks[i].tempo());
                let long = (now - s.taps[0]).as_secs_f64() * pace;
                g = Grid {
                    first: at,
                    beat: long / (n - 1) as f64,
                };
            }
            4 => g.beat *= 2.0,
            5 => g.beat *= 0.5,
            6 => g.first += g.beat,
            _ => match d.found {
                Some(f) => g = f,
                None => return,
            },
        }
        // The first one is the first in the song.
        g.first = g.first.rem_euclid(g.beat * 4.0);
        d.grid = Some(g);
        if let (Some(st), Some(id)) = (&self.store, d.id) {
            let text = match k {
                7 => String::new(),
                _ => format!("{:.5},{:.7}", g.first, g.beat),
            };
            let _ = st.set_setting(&format!("grid_{id}"), &text);
        }
        self.deck_do(i, Do::Grid(Some(g)));
    }

    // ---- samples -----------------------------------------------------------------

    fn samples_open(&mut self) {
        let text = self.store.as_ref();
        let text = text.and_then(|s| s.setting("dj samples").ok().flatten());
        for (k, l) in text.unwrap_or_default().lines().enumerate().take(SAMPLES) {
            if let Some((again, path)) = l.split_once(' ') {
                self.sample_load(k, PathBuf::from(path), again == "1");
            }
        }
    }

    fn samples_keep(&self) {
        let line = |s: &Option<Sample>| match s {
            Some(s) => format!("{} {}", s.again as u8, s.path.display()),
            None => String::new(),
        };
        let text: Vec<String> = self.dj.samples.iter().map(line).collect();
        if let Some(st) = &self.store {
            let _ = st.set_setting("dj samples", &text.join("\n"));
        }
    }

    fn sample_load(&mut self, k: usize, path: PathBuf, again: bool) {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        self.dj.samples[k] = Some(Sample {
            name: name.into_owned(),
            path: path.clone(),
            again,
        });
        let (tx, _) = self.dj.sounds.get_or_insert_with(channel);
        let (tx, ctx) = (tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let sound = decode_file(&path).map(|d| Arc::new(d.0));
            let _ = tx.send((k, path, sound));
            ctx.request_repaint();
        });
    }

    fn tick_samples(&mut self) {
        let Some((_, rx)) = &self.dj.sounds else {
            return;
        };
        for (k, path, sound) in rx.try_iter().collect::<Vec<_>>() {
            // Another one was chosen meanwhile.
            if self.dj.samples[k].as_ref().is_none_or(|s| s.path != path) {
                continue;
            }
            match sound {
                Ok(s) => {
                    if let Some(d) = self.desk() {
                        d.send(Order::Sample(k, Some(s)));
                    }
                }
                Err(e) => {
                    self.status = format!("Can't open {}: {e:#}", path.display());
                    self.dj.samples[k] = None;
                }
            }
        }
    }

    /// An empty pad takes the loop of the deck, or asks for a file.
    fn sample_new(&mut self, i: usize, k: usize) {
        let s = &self.dj.decks[i];
        let path = if let (Some((a, b)), Some(d)) = (s.around, &s.disc) {
            let sound = &d.track.original;
            let at = |t: f64| ((t * sound.sample_rate as f64) as usize).min(sound.len());
            let cut = sound.channels.iter().map(|c| c[at(a)..at(b)].to_vec());
            let cut =
                corvio_core::audio::buffer::AudioBuffer::new(sound.sample_rate, cut.collect());
            let dir = data_dir().join("Samples");
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
            let name = format!("Loop {}.wav", now.map_or(0, |t| t.as_millis()));
            let path = dir.join(name);
            let kept = std::fs::create_dir_all(&dir).map_err(anyhow::Error::from);
            if let Err(e) = kept.and_then(|_| corvio_core::practice::take::write_wav(&path, &cut)) {
                self.status = format!("Could not keep the loop: {e:#}");
                return;
            }
            Some(path)
        } else {
            let ask = rfd::FileDialog::new().add_filter("Sounds", AUDIO_EXTS);
            ask.pick_file()
        };
        if let Some(path) = path {
            self.sample_load(k, path, false);
            self.samples_keep();
        }
    }

    // ---- tempo and key of the whole list -------------------------------------------

    fn find_tempos(&mut self) {
        let paths = self
            .dj
            .songs
            .list
            .iter()
            .map(|n| self.index.tracks[*n].path.clone());
        let paths: Vec<String> = paths.collect();
        let new = |p: &String| self.known(p).is_none();
        let todo: Vec<String> = paths.into_iter().filter(new).collect();
        if todo.is_empty() {
            self.status = "All songs in the list have their tempo and key".into();
            return;
        }
        let (tx, rx) = channel();
        self.dj.finding = Some(Finding {
            rx,
            done: 0,
            all: todo.len(),
        });
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            use corvio_core::practice::harmony;
            for path in todo {
                let found = decode_file(Path::new(&path)).ok().and_then(|(b, _)| {
                    let g = corvio_core::dsp::tempo::grid(&b)?;
                    let key = harmony::Key::find(&harmony::chroma(&b), &[]).name();
                    Some((g.bpm(), key))
                });
                // Nobody listens any more: it was stopped.
                if tx.send((path, found)).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        });
    }

    fn tick_finding(&mut self) {
        let Some(f) = &mut self.dj.finding else {
            return;
        };
        for (path, found) in f.rx.try_iter() {
            f.done += 1;
            if let (Some((bpm, key)), Some(st)) = (&found, &self.store) {
                let _ = st.set_setting(&tempo_name(&path), &format!("{bpm:.2},{key}"));
            }
            self.dj.known.insert(path, found);
        }
        if f.done >= f.all {
            self.dj.finding = None;
            self.dj.songs.stale = true;
        }
    }

    /// Move a deck by hand by so many seconds; it sounds as a record does.
    pub(super) fn dj_scrub(&mut self, i: usize, by: f64) {
        let (at, plays) = (self.deck_at(i), self.deck_plays(i));
        let s = &mut self.dj.decks[i];
        let Some(d) = &s.disc else { return };
        let last = d.duration;
        let fresh = s.hand.is_none();
        let (now, played) = s.hand.unwrap_or((at, plays));
        let to = (now + by).clamp(0.0, last);
        s.hand = Some((to, played));
        if fresh {
            if played {
                self.slip_away(i);
            }
            self.deck_do(i, Do::Pause);
        }
        self.deck_do(i, Do::Hold(Some(to)));
    }

    fn dj_loop(&mut self, i: usize, around: Option<(f64, f64)>) {
        let was = std::mem::replace(&mut self.dj.decks[i].around, around);
        if around.is_some() {
            self.slip_away(i);
        }
        self.deck_do(i, Do::Loop(around));
        if was.is_some() && around.is_none() {
            self.slip_back(i);
        }
    }

    /// So many jumps on, or back.
    pub(super) fn dj_jump(&mut self, i: usize, times: f64) {
        let s = &self.dj.decks[i];
        if s.disc.is_some() {
            self.deck_do(i, Do::Jump(times * s.hop * s.beat()));
        }
    }

    pub(super) fn loop_beats(&mut self, i: usize, beats: f64) {
        let s = &mut self.dj.decks[i];
        s.beats = beats.clamp(0.0625, 64.0);
        let long = s.beats * s.beat();
        if let Some((from, _)) = s.around {
            self.dj_loop(i, Some((from, from + long)));
        }
    }

    pub(super) fn dj_sync(&mut self, i: usize, on: bool) {
        self.dj.decks[i].sync = on;
        if on {
            self.dj.decks[1 - i].sync = false;
        } else if let Some(d) = self.desk() {
            // It stays as fast as it is.
            let now = (d.status.decks[i].tempo() - 1.0) * 100.0;
            let s = &mut self.dj.decks[i];
            s.range = s.range.max([8.0, 16.0, 50.0][(now.abs() > 8.0) as usize]);
            s.tempo = now.clamp(-s.range, s.range);
        }
        self.deck_do(i, Do::Sync(on));
        (0..DECKS).for_each(|k| self.send_deck(k));
    }

    pub(super) fn keep_cue(&mut self, i: usize, k: usize, at: Option<f64>) {
        let Some(d) = &mut self.dj.decks[i].disc else {
            return;
        };
        d.cues[k] = at;
        let text: Vec<String> = d
            .cues
            .iter()
            .map(|c| c.map_or(String::new(), |t| format!("{t:.3}")))
            .collect();
        if let (Some(st), Some(id)) = (&self.store, d.id) {
            let _ = st.set_setting(&format!("pads_{id}"), &text.join(","));
        }
    }

    // ---- the screen --------------------------------------------------------------

    pub(super) fn dj_view(&mut self, ui: &mut egui::Ui) {
        if !ui.input(|i| i.pointer.any_down()) && self.dj.hands.free() {
            for i in 0..DECKS {
                self.let_go_keys(i);
                self.let_go_hand(i);
            }
        }
        let all = ui.max_rect().shrink2(vec2(8.0, 4.0));
        let places = self.places(all);
        for &(k, r) in &places {
            let mut own = boxed(ui, r, ("block", k), false);
            self.dj.layouts.still(&mut own);
            self.block(&mut own, r, k, &places);
        }
        self.dj.layouts.handles(ui);
    }

    fn block(&mut self, ui: &mut egui::Ui, r: Rect, k: usize, all: &[(usize, Rect)]) {
        use layouts::*;
        let halves = |r: Rect| {
            let x = r.center().x;
            [r.with_max_x(x), r.with_min_x(x)]
        };
        // Where a song can be let go, for each deck.
        let mut falls = [Rect::NOTHING; DECKS];
        match k {
            WAVES => {
                let tall = (r.height() - 2.0) * 0.5;
                for i in 0..DECKS {
                    let top = r.top() + i as f32 * (tall + 2.0);
                    let one = Rect::from_min_size(pos2(r.left(), top), vec2(r.width(), tall));
                    let lane = one.with_min_y(one.bottom() - same::LANE);
                    self.running_wave(ui, one.with_max_y(lane.top() - 1.0), i);
                    self.words_lane(ui, lane, i);
                    falls[i] = one;
                }
            }
            DECK_A | DECK_B => {
                let i = k - DECK_A;
                match r.height() < DECK - 0.5 {
                    true => self.deck_flat(ui, r, i),
                    false => self.deck_panel(ui, r, i),
                }
                falls[i] = r;
            }
            MIXER => {
                self.mixer_panel(ui, r);
                falls = halves(r);
            }
            CONTROLLER => {
                self.controller(ui, r);
                falls = halves(r);
            }
            EFFECTS => self.units_row(ui, r),
            PADS_A | PADS_B => {
                let p = ui.painter().clone();
                p.add(hud::slab(&p, r, th().corner));
                self.deck_pads(ui, r.shrink(8.0), k - PADS_A);
            }
            SONGS if self.dj.hands.show_keys => self.keys_board(ui, r),
            SONGS => {
                let next = !all.iter().any(|b| b.0 == NEXT);
                self.dj_songs(ui, r, next);
            }
            NEXT => {
                let t = th();
                let p = ui.painter();
                p.rect_filled(r, t.corner.min(6), t.over(t.panel));
                self.songs_next(ui, r);
            }
            _ => {}
        }
        for (i, r) in falls.into_iter().enumerate() {
            if let Some(path) = self.caught(ui, r, colour(i)) {
                self.dj_load(i, path);
            }
        }
    }

    /// A song let go here: a row of the list, or a file from another program.
    /// Shows where it would fall.
    fn caught(&self, ui: &egui::Ui, r: Rect, ink: Color32) -> Option<PathBuf> {
        let ctx = ui.ctx();
        let (hung, fell) = ctx.input(|i| {
            (
                !i.raw.hovered_files.is_empty(),
                !i.raw.dropped_files.is_empty(),
            )
        });
        let mut at = ctx.input(|i| i.pointer.interact_pos());
        if hung || fell {
            #[cfg(windows)]
            {
                let dots = ctx.pixels_per_point();
                at = crate::shape::mouse(self.window).map_or(at, |m| Some(m / dots));
            }
            ctx.request_repaint_after(Duration::from_millis(30));
        }
        let row = egui::DragAndDrop::has_payload_of_type::<PathBuf>(ctx);
        if !at.is_some_and(|at| r.contains(at)) || !(hung || fell || row) {
            return None;
        }
        let edge = Stroke::new(2.0, ink);
        let top = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("fall"));
        let inside = egui::StrokeKind::Inside;
        ctx.layer_painter(top)
            .rect_stroke(r, th().corner.min(6), edge, inside);
        if fell {
            // Taken, so that nothing else gets it too.
            return ctx.input_mut(|i| std::mem::take(&mut i.raw.dropped_files).pop()?.path);
        }
        let let_go = ctx.input(|i| i.pointer.any_released());
        let song = let_go.then(|| egui::DragAndDrop::take_payload::<PathBuf>(ctx));
        song.flatten().map(|p| p.to_path_buf())
    }

    /// The wave running past a line in the middle. Both decks at the speed they
    /// are heard, so beats that sound together stand together.
    fn running_wave(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let t = th();
        let resp = ui.interact(r, ui.id().with(("wave", i)), Sense::drag());
        let name = format!("Wave {}", NAMES[i]);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, &name));
        let p = ui.painter().with_clip_rect(r);
        p.rect_filled(r, t.corner.min(4), t.well);
        let ink = colour(i);
        let bar = Rect::from_min_size(r.min, vec2(3.0, r.height()));
        let pace = self
            .desk()
            .map_or(1.0, |d| d.status.decks[i].tempo())
            .max(0.25);
        let at = self.dj.decks[i]
            .hand
            .map_or_else(|| self.deck_at(i), |h| h.0);
        let per = SECS * pace / r.width() as f64;
        if resp.dragged() {
            self.dj_scrub(i, -resp.drag_delta().x as f64 * per);
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        let s = &self.dj.decks[i];
        let Some(d) = &s.disc else {
            p.rect_filled(bar, 0.0, ink.gamma_multiply(0.4));
            return;
        };
        let c = r.center();
        let when = |x: f32| at + (x - c.x) as f64 * per;
        let place = |secs: f64| c.x + ((secs - at) / per) as f32;
        if let Some((a, b)) = s.around {
            let x = place(a)..=place(b);
            p.rect_filled(
                Rect::from_x_y_ranges(x, r.y_range()),
                0.0,
                ink.gamma_multiply(0.18),
            );
        }
        // Low sounds are widest and dark, high ones thin and bright.
        const STEP: f32 = 1.5;
        let inks = [
            shade(ink, -0.35).gamma_multiply(0.85),
            ink,
            shade(ink, 0.55),
        ];
        let mut m = Mesh::default();
        let mut x = r.left();
        while x < r.right() {
            let (a, b) = (when(x) * FINE, when(x + STEP) * FINE);
            if a >= 0.0 && (a as usize) < d.wave.len() {
                let to = (b.ceil() as usize).clamp(a as usize + 1, d.wave.len());
                let mut most = [0u8; 3];
                for w in &d.wave[a as usize..to] {
                    most = std::array::from_fn(|k| most[k].max(w[k]));
                }
                for (v, ink) in most.into_iter().zip(inks) {
                    let half = v as f32 / 255.0 * r.height() * 0.5;
                    let y = c.y - half..=c.y + half;
                    m.add_colored_rect(Rect::from_x_y_ranges(x..=x + STEP, y), ink);
                }
            }
            x += STEP;
        }
        p.add(m);
        if let Some(g) = d.grid {
            let first = ((when(r.left()) - g.first) / g.beat).ceil() as i64;
            let last = ((when(r.right()) - g.first) / g.beat).floor() as i64;
            for k in first.max(0)..=last {
                let x = place(g.first + k as f64 * g.beat);
                let one = k % 4 == 0;
                let (tall, by) = if one { (r.height(), 0.55) } else { (6.0, 0.45) };
                let line = Stroke::new(1.0, t.lit.gamma_multiply(by));
                p.vline(x, r.top()..=r.top() + tall, line);
                p.vline(x, r.bottom() - tall..=r.bottom(), line);
            }
        }
        for (k, cue) in d.cues.iter().enumerate() {
            if let Some(cue) = cue {
                let x = place(*cue);
                let ink = wall::hue(k as f32 / 8.0);
                p.vline(x, r.y_range(), Stroke::new(1.5, ink));
                let tag = Rect::from_min_size(pos2(x, r.top()), vec2(13.0, 13.0));
                p.rect_filled(tag, 0.0, ink);
                let n = (k + 1).to_string();
                text(&p, tag.center(), Align2::CENTER_CENTER, &n, 10.0, t.well);
            }
        }
        // Cue, and where both songs sing the same words.
        let x = place(s.cue);
        let foot = [vec2(-5.0, 0.0), vec2(5.0, 0.0), vec2(0.0, -7.0)];
        let foot = foot.map(|v| pos2(x, r.bottom()) + v).to_vec();
        p.add(egui::Shape::convex_polygon(foot, t.lit, Stroke::NONE));
        if let Some(meet) = s.meet {
            p.vline(place(meet), r.y_range(), Stroke::new(3.0, colour(1 - i)));
        }
        p.rect_filled(bar, 0.0, ink);
        p.vline(c.x, r.y_range(), Stroke::new(2.0, t.lit));
    }

    fn deck_panel(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let t = th();
        let ink = colour(i);
        let p = ui.painter().clone();
        p.add(hud::slab(&p, r, t.corner));
        let edge = r.with_max_y(r.top() + 2.0).shrink2(vec2(6.0, 0.0));
        p.rect_filled(edge, 1.0, ink);
        let inner = r.shrink(10.0);
        let head = inner.with_max_y(inner.top() + 44.0);
        self.deck_head(ui, head, i);
        let over = Rect::from_min_size(
            head.left_bottom() + vec2(0.0, 6.0),
            vec2(inner.width(), 26.0),
        );
        self.overview(ui, over, i);

        let keys = inner.with_min_y(inner.bottom() - 62.0);
        let body = Rect::from_min_max(
            pos2(inner.left(), over.bottom() + 6.0),
            pos2(inner.right(), keys.top() - 6.0),
        );
        // The tempo fader is at the outer edge, as on real decks.
        const FADER: f32 = 46.0;
        let round = body.height().min(body.width() * 0.45);
        let place = |from: f32, w: f32| {
            let x = if i == 0 {
                body.left() + from
            } else {
                body.right() - from - w
            };
            Rect::from_min_size(pos2(x, body.top()), vec2(w, body.height()))
        };
        self.tempo_fader(ui, place(0.0, FADER), i);
        // Without room for it the keys go first; the wave can be turned too.
        let from = if inner.width() > 360.0 {
            self.deck_platter(ui, place(FADER + 8.0, round), i);
            FADER + round + 18.0
        } else {
            FADER + 8.0
        };
        self.deck_side(ui, place(from, body.width() - from), i);

        let mut k = boxed(ui, keys.with_max_x(keys.left() + 166.0), ("keys", i), true);
        k.spacing_mut().item_spacing.x = 6.0;
        let loaded = self.dj.decks[i].disc.is_some();
        k.add_enabled_ui(loaded, |ui| {
            let r = hud::round_key(ui, Icon::Back, "Cue", 50.0, shade(t.key, 0.06));
            let r =
                r.on_hover_text("Back to the cue. Held there, it plays. Elsewhere, sets the cue");
            let new = ui.input(|i| i.pointer.any_pressed());
            if r.is_pointer_button_down_on() && new {
                self.dj_cue(i);
            }
            let (icon, name) = match self.deck_plays(i) {
                true => (Icon::Pause, "Pause"),
                false => (Icon::Play, "Play"),
            };
            if hud::round_key(ui, icon, name, 54.0, ink).clicked() {
                self.dj_play(i);
            }
            let on = self.dj.decks[i].sync;
            let key = Key::new("Sync").on(on).min_size(vec2(48.0, 34.0));
            let r = ui
                .add(key)
                .on_hover_text("Tempo and beat of the other deck");
            if r.clicked() {
                self.dj_sync(i, !on);
            }
        });
        self.deck_pads(ui, keys.with_min_x(keys.left() + 174.0), i);
    }

    /// A deck without its keys, when the songs need the room.
    fn deck_flat(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let p = ui.painter().clone();
        p.add(hud::slab(&p, r, th().corner));
        let inner = r.shrink(10.0);
        let key = inner.with_max_x(inner.left() + 56.0);
        let rest = inner.with_min_x(key.right() + 10.0);
        self.deck_head(ui, rest.with_max_y(rest.top() + 44.0), i);
        self.overview(ui, rest.with_min_y(rest.top() + 50.0), i);
        let loaded = self.dj.decks[i].disc.is_some();
        let (icon, name) = match self.deck_plays(i) {
            true => (Icon::Pause, "Pause"),
            false => (Icon::Play, "Play"),
        };
        let mut own = boxed(ui, key, ("flat", i), true);
        own.add_enabled_ui(loaded, |ui| {
            if hud::round_key(ui, icon, name, 54.0, colour(i)).clicked() {
                self.dj_play(i);
            }
        });
    }

    fn deck_head(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let t = th();
        let p = ui.painter().with_clip_rect(r);
        let s = &self.dj.decks[i];
        let art = Rect::from_min_size(r.min, Vec2::splat(r.height()));
        let Some(d) = &s.disc else {
            p.rect_filled(art, 3.0, t.well);
            let c = Align2::CENTER_CENTER;
            text(&p, art.center(), c, NAMES[i], 22.0, colour(i));
            let at = pos2(art.right() + 12.0, r.center().y);
            let what = if s.rx.is_some() {
                "Loading"
            } else {
                "Load a song from the list"
            };
            text(&p, at, Align2::LEFT_CENTER, what, 13.0, t.weak);
            return;
        };
        match &d.cover {
            Some(c) => {
                let all = Rect::from_min_max(egui::Pos2::ZERO, pos2(1.0, 1.0));
                p.image(c.id(), art, all, Color32::WHITE);
            }
            None => {
                p.rect_filled(art, 3.0, t.well);
                text(
                    &p,
                    art.center(),
                    Align2::CENTER_CENTER,
                    NAMES[i],
                    22.0,
                    colour(i),
                );
            }
        }
        let right = r.right_top() + vec2(0.0, 0.0);
        let tempo = self.desk().map_or(1.0, |d| d.status.decks[i].tempo());
        let bpm = d
            .grid
            .map_or("no beat".into(), |g| format!("{:.1}", g.bpm() * tempo));
        let a = text(&p, right, Align2::RIGHT_TOP, &bpm, 22.0, colour(i));
        let key = d.key.replace(" major", "").replace(" minor", "m");
        let b = text(
            &p,
            right + vec2(0.0, 27.0),
            Align2::RIGHT_TOP,
            &key,
            13.0,
            t.text,
        );
        let left = a.left().min(b.left()) - 14.0;
        let at = self.deck_at(i);
        let rest = (d.duration - at).max(0.0);
        // The song is about to end.
        let late = rest < 20.0 && self.deck_plays(i);
        let ink = if late { t.miss } else { t.text };
        let c = pos2(left, r.top() + 3.0);
        let clock = format!("-{}", widgets::fmt_clock(rest));
        let c1 = text(&p, c, Align2::RIGHT_TOP, &clock, 17.0, ink);
        let c = pos2(left, r.top() + 28.0);
        text(
            &p,
            c,
            Align2::RIGHT_TOP,
            &widgets::fmt_clock(at),
            12.0,
            t.weak,
        );
        let x = art.right() + 10.0;
        let room = c1.left() - x - 10.0;
        wall::one_line(&p, pos2(x, r.top() + 3.0), room, &d.title, 15.0, t.lit);
        let below = if s.rx.is_some() { "Loading" } else { &d.artist };
        wall::one_line(&p, pos2(x, r.top() + 25.0), room, below, 12.0, t.weak);
    }

    /// The whole song in a line, to go anywhere with a click.
    fn overview(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let t = th();
        let resp = ui.interact(r, ui.id().with(("whole", i)), Sense::click_and_drag());
        let p = ui.painter().with_clip_rect(r);
        p.rect_filled(r, 2.0, t.well);
        let at = self.deck_at(i);
        let Some(d) = &self.dj.decks[i].disc else {
            return;
        };
        let place = |s: f64| r.left() + (s / d.duration.max(0.1)) as f32 * r.width();
        let (now, ink) = (place(at), colour(i));
        let n = (r.width() / 2.0) as usize;
        let mut m = Mesh::default();
        for k in 0..n {
            let x = r.left() + k as f32 * 2.0;
            let (from, to) = (k * d.peaks.len() / n, (k + 1) * d.peaks.len() / n);
            let part = &d.peaks[from..to.max(from + 1).min(d.peaks.len())];
            let most = part.iter().fold(0f32, |m, p| m.max(p.1).max(-p.0));
            let half = (most * r.height() * 0.48).max(0.5);
            let y = r.center().y - half..=r.center().y + half;
            let ink = if x < now {
                ink.gamma_multiply(0.35)
            } else {
                ink
            };
            m.add_colored_rect(Rect::from_x_y_ranges(x..=x + 1.4, y), ink);
        }
        p.add(m);
        if let Some((a, b)) = self.dj.decks[i].around {
            let x = place(a)..=place(b).max(place(a) + 2.0);
            p.rect_filled(
                Rect::from_x_y_ranges(x, r.y_range()),
                0.0,
                t.lit.gamma_multiply(0.25),
            );
        }
        for (k, cue) in d.cues.iter().enumerate() {
            if let Some(cue) = cue {
                p.vline(
                    place(*cue),
                    r.y_range(),
                    Stroke::new(2.0, wall::hue(k as f32 / 8.0)),
                );
            }
        }
        // Where someone sings.
        let sung = d.words.iter().filter_map(|l| Some((l.first()?, l.last()?)));
        for (a, b) in sung {
            let x = place(a.start)..=place(b.end);
            let y = r.bottom() - 2.0..=r.bottom();
            p.rect_filled(Rect::from_x_y_ranges(x, y), 0.0, t.text);
        }
        if let Some(meet) = self.dj.decks[i].meet {
            p.vline(place(meet), r.y_range(), Stroke::new(3.0, colour(1 - i)));
        }
        p.vline(now, r.y_range(), Stroke::new(2.0, t.lit));
        if let Some(m) = resp.interact_pointer_pos() {
            let to = ((m.x - r.left()) / r.width()).clamp(0.0, 1.0) as f64 * d.duration;
            self.deck_do(i, Do::Seek(to));
        }
    }

    fn deck_platter(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let t = th();
        let side = r.width().min(r.height());
        let c = r.center();
        let p = ui.painter().clone();
        for k in 1..=if t.bevel { 3 } else { 0 } {
            p.circle_filled(
                c + vec2(0.5, 1.5) * k as f32,
                side * 0.5,
                Color32::from_black_alpha(40),
            );
        }
        let (face, line) = match t.record {
            true => (shade(t.panel, 0.12), colour(i).gamma_multiply(0.8)),
            false => (t.well, t.edge),
        };
        p.circle_filled(c, side * 0.5, face);
        p.circle_stroke(c, side * 0.5 - 1.0, Stroke::new(2.0, line));
        let disc = Rect::from_center_size(c, Vec2::splat(side - 8.0));
        let plays = self.deck_plays(i);
        let at = self.dj.decks[i]
            .hand
            .map_or_else(|| self.deck_at(i), |h| h.0);
        let tempo = self.desk().map_or(1.0, |d| d.status.decks[i].tempo());
        let s = &mut self.dj.decks[i];
        let Some(d) = &s.disc else {
            p.circle_filled(c, side * 0.5 - 4.0, t.well);
            text(
                &p,
                c,
                Align2::CENTER_CENTER,
                NAMES[i],
                34.0,
                colour(i).gamma_multiply(0.5),
            );
            return;
        };
        let show = crate::visual::Show {
            kind: if t.record { "Record" } else { "Ring" },
            sound: &d.track.original,
            pos: at,
            playing: plays,
            cover: d.cover.as_ref().map(|c| c.id()),
            title: &d.title,
            artist: &d.artist,
            free: true,
        };
        if !t.record {
            // How far the song is, a mark that turns, and the numbers.
            let far = side * 0.5 - 7.0;
            let done = (at / d.duration.max(0.1)).clamp(0.0, 1.0) as f32;
            let on = |f: f32| c + egui::Vec2::angled((f - 0.25) * std::f32::consts::TAU) * far;
            let n = (done * 90.0).ceil() as usize;
            let arc = (0..=n).map(|k| on(done * k as f32 / n.max(1) as f32));
            let ink = Stroke::new(4.0, colour(i));
            p.add(egui::Shape::line(arc.collect(), ink));
            let way = (on((at / crate::visual::TURN).fract() as f32) - c) / far;
            let ends = [c + way * (far - 12.0), c + way * (far + 2.0)];
            p.line_segment(ends, Stroke::new(3.0, t.lit));
            let bpm = d.grid.map(|g| format!("{:.1}", g.bpm() * tempo));
            let mid = Align2::CENTER_CENTER;
            let big = (side * 0.17).min(34.0);
            text(&p, c, mid, bpm.as_deref().unwrap_or(NAMES[i]), big, t.lit);
            if side > 90.0 {
                let small = (side * 0.08).clamp(10.0, 14.0);
                let by = vec2(0.0, big * 0.5 + small * 0.8);
                let pace = format!("{:+.1}%", (tempo - 1.0) * 100.0);
                text(&p, c - by, mid, &pace, small, t.weak);
                let clock = format!("-{}", widgets::fmt_clock((d.duration - at).max(0.0)));
                text(&p, c + by, mid, &clock, small, t.weak);
            }
        }
        let mut own = ui.new_child(egui::UiBuilder::new().max_rect(disc).id_salt(("disc", i)));
        match s.disc_view.paint(&mut own, disc, &show) {
            Some(crate::visual::Hand::Turn(by)) => self.dj_scrub(i, by),
            Some(crate::visual::Hand::Next) => self.dj_play(i),
            None => {}
        }
    }

    fn tempo_fader(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let now = self.desk().map_or(1.0, |d| d.status.decks[i].tempo());
        let s = &mut self.dj.decks[i];
        // Up is slower on every deck ever made; shown as it is.
        let mut v = if s.sync {
            -(now - 1.0) * 100.0
        } else {
            -s.tempo
        };
        let shown = format!("{:+.1}%", -v);
        let far = s.range;
        let d = Dial {
            name: "Tempo",
            shown: &shown,
            range: (-far, far),
            step: 0.05,
            home: 0.0,
            from: 0.0,
        };
        v = v.clamp(-far, far);
        let mut own = boxed(ui, r, ("tempo", i), false);
        let changed = hud::fader(&mut own, &mut v, &d, r.size()).changed();
        if changed {
            s.tempo = -v;
            if s.sync {
                self.dj_sync(i, false);
                self.dj.decks[i].tempo = -v;
            }
            self.send_deck(i);
        }
    }

    /// Loops, jumps, key, voice: beside the platter.
    fn deck_side(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let mut own = boxed(ui, r, ("side", i), false);
        let ui = &mut own;
        ui.spacing_mut().item_spacing.y = 5.0;
        let wide = r.width();
        let third = vec2((wide - 8.0) / 3.0, 26.0);
        if self.dj.decks[i].disc.is_none() {
            ui.disable();
        }
        let small = wide < 170.0;
        if small {
            ui.spacing_mut().button_padding.x = 1.0;
        }
        let key = |s: &str| Key::new(s).text(if small { 10.5 } else { 12.0 });
        // In a low window the last rows are left out.
        let fits = |ui: &egui::Ui| ui.cursor().top() + 26.0 <= r.bottom() + 1.0;
        let beats = self.dj.decks[i].beats;
        let on = self.dj.decks[i].around.is_some();
        let name = |beats: f64| match beats < 1.0 {
            true => format!("1/{:.0}", 1.0 / beats),
            false => format!("{beats:.0}"),
        };
        let named = name(beats);
        ui.horizontal(|ui| {
            if ui.add(key("Half").min_size(third)).clicked() {
                self.loop_beats(i, beats * 0.5);
            }
            let k = key(&format!("Loop {named}")).on(on).min_size(third);
            if ui.add(k).on_hover_text("Repeat so many beats").clicked() {
                self.dj_loop_key(i);
            }
            if ui.add(key("Double").min_size(third)).clicked() {
                self.loop_beats(i, beats * 2.0);
            }
        });
        if self.dj.full {
            ui.horizontal(|ui| {
                ui.spacing_mut().button_padding.x = 1.0;
                let five = vec2((wide - 16.0) / 5.0, 26.0);
                if ui
                    .add(key("In").min_size(five))
                    .on_hover_text("The loop begins here")
                    .clicked()
                {
                    self.dj_loop_in(i);
                }
                if ui
                    .add(key("Out").min_size(five))
                    .on_hover_text("The loop ends here")
                    .clicked()
                {
                    self.dj_loop_out(i);
                }
                let k = key("Slip").on(self.dj.decks[i].slip).min_size(five);
                let tip = "After a loop, a scratch or Reverse, go on where the song would be";
                if ui.add(k).on_hover_text(tip).clicked() {
                    self.dj.decks[i].slip ^= true;
                }
                let hop = self.dj.decks[i].hop;
                let long = name(hop);
                for (sign, way, times, by) in [("-", "back", -1.0, 0.5), ("+", "on", 1.0, 2.0)] {
                    let other = if by < 1.0 { "fewer" } else { "more" };
                    let tip = format!("Jump {long} beats {way}; right-click for {other}");
                    let k = key(&format!("{sign} {long}")).min_size(five);
                    let r = ui.add(k).on_hover_text(tip);
                    if r.clicked() {
                        self.dj_jump(i, times);
                    } else if r.secondary_clicked() {
                        self.dj.decks[i].hop = (hop * by).clamp(0.5, 64.0);
                    }
                }
            });
            ui.horizontal(|ui| {
                let four = vec2((wide - 12.0) / 4.0, 26.0);
                let bend = "While held, to bring the beats together";
                for (name, act, tip) in [
                    ("Slower", Act::Slower, bend),
                    ("Faster", Act::Faster, bend),
                    ("Reverse", Act::Reverse, "Backwards while held"),
                    ("Brake", Act::Brake, "Stop as a record does"),
                ] {
                    let r = ui.add(
                        key(name)
                            .text(if small { 9.5 } else { 11.5 })
                            .min_size(four),
                    );
                    let held = r.on_hover_text(tip).is_pointer_button_down_on();
                    let id = ui.id().with(name);
                    let was = ui.data_mut(|d| d.get_temp::<bool>(id)).unwrap_or(false);
                    if held != was {
                        ui.data_mut(|d| d.insert_temp(id, held));
                        self.dj_act(i, act, held as u8 as f64);
                    }
                }
            });
        }
        let (mut changed, mut matched) = (false, false);
        if fits(ui) {
            let full = self.dj.full;
            ui.horizontal(|ui| {
                let s = &mut self.dj.decks[i];
                if full {
                    let next = match s.range {
                        r if r < 10.0 => 16.0,
                        r if r < 20.0 => 50.0,
                        _ => 8.0,
                    };
                    let k = key(&format!("Range {:.0}%", s.range)).min_size(third);
                    if ui.add(k).on_hover_text("How far Tempo goes").clicked() {
                        s.range = next;
                        s.tempo = s.tempo.clamp(-next, next);
                        changed = true;
                    }
                    let k = key("Keep key").on(s.lock).min_size(third);
                    let r = ui.add(k).on_hover_text("Tempo leaves the key as it is");
                    if r.clicked() {
                        s.lock ^= true;
                        changed = true;
                    }
                }
                let size = if full { third } else { vec2(wide, 26.0) };
                let k = key("Vocals").on(s.vocals).min_size(size);
                if ui.add(k).on_hover_text("The singer, on or off").clicked() {
                    s.vocals ^= true;
                    changed = true;
                }
            });
        }
        if self.dj.full && fits(ui) {
            ui.horizontal(|ui| {
                let s = &mut self.dj.decks[i];
                if ui.add(key("Key -").min_size(third)).clicked() {
                    s.key = (s.key - 1.0).max(-6.0);
                    changed = true;
                }
                let k = key(&format!("{:+.0}", s.key))
                    .on(s.key != 0.0)
                    .min_size(third);
                let tip =
                    "Back to the song's key; from there, to one that goes with the other deck";
                if ui.add(k).on_hover_text(tip).clicked() {
                    match s.key {
                        0.0 => matched = true,
                        _ => s.key = 0.0,
                    }
                    changed = true;
                }
                if ui.add(key("Key +").min_size(third)).clicked() {
                    s.key = (s.key + 1.0).min(6.0);
                    changed = true;
                }
            });
        }
        if matched {
            let [a, b] = [i, 1 - i].map(|k| &self.dj.decks[k]);
            if let (Some(own), Some(other)) = (&a.disc, &b.disc) {
                let other = raise(&other.key, b.key as i32);
                let by = [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6];
                let by = by
                    .into_iter()
                    .find(|n| fits_key(&raise(&own.key, *n), &other));
                self.dj.decks[i].key = by.unwrap_or(0) as f64;
            }
        }
        if changed {
            self.send_deck(i);
        }
    }

    fn deck_pads(&mut self, ui: &mut egui::Ui, mut r: Rect, i: usize) {
        if self.dj.full {
            let modes = r.with_max_x(r.left() + 52.0);
            r.min.x = modes.right() + 6.0;
            let tall = modes.height() / PADS.len() as f32;
            for (k, (mode, name)) in PADS.into_iter().enumerate() {
                let at = modes.min + vec2(0.0, k as f32 * tall);
                let one = Rect::from_min_size(at, vec2(modes.width(), tall));
                let resp = ui.interact(one, ui.id().with(("mode", i, k)), Sense::click());
                let on = self.dj.decks[i].pads == mode;
                let kind = egui::WidgetType::SelectableLabel;
                resp.widget_info(|| egui::WidgetInfo::selected(kind, true, on, name));
                let ink = match (on, resp.hovered() || resp.has_focus()) {
                    (true, _) => colour(i),
                    (_, true) => th().lit,
                    _ => th().weak,
                };
                let c = Align2::CENTER_CENTER;
                text(ui.painter(), one.center(), c, name, 11.0, ink);
                if resp.clicked() {
                    self.dj.decks[i].pads = mode;
                }
            }
        }
        let mut own = boxed(ui, r, ("pads", i), true);
        let ui = &mut own;
        let mode = self.dj.decks[i].pads;
        if self.dj.decks[i].disc.is_none() && mode != Pads::Samples {
            ui.disable();
        }
        let new = ui.input(|i| i.pointer.any_pressed() && i.pointer.primary_down());
        for k in 0..8 {
            let s = &self.dj.decks[i];
            let mut ink = colour(i);
            let (name, tip, lit) = match mode {
                Pads::Here | Pads::Cues => {
                    ink = wall::hue(k as f32 / 8.0);
                    let cue = s.disc.as_ref().and_then(|d| d.cues[k]);
                    let clock = cue.filter(|_| r.width() > 160.0).map(widgets::fmt_clock);
                    let tip = match cue {
                        Some(_) => "Go there. Right-click to clear",
                        None => "Keep this moment",
                    };
                    (clock.unwrap_or(format!("{}", k + 1)), tip, cue.is_some())
                }
                Pads::Rolls => {
                    let beats = 2f64.powi(k as i32 - 5);
                    let name = match beats {
                        b if b < 1.0 => format!("1/{:.0}", 1.0 / b),
                        b => format!("{b:.0}"),
                    };
                    let tip = "Repeats while held, then goes on where the song would be";
                    (name, tip, s.roll == Some(k))
                }
                Pads::Jumps => (format!("{:+.0}", JUMPS[k]), "Jump so many beats", false),
                Pads::Samples => {
                    ink = wall::hue(k as f32 / 8.0);
                    match &self.dj.samples[k] {
                        Some(x) => {
                            let fits = (r.width() / 28.0) as usize;
                            let name = x.name.chars().take(fits.max(3)).collect();
                            (name, "Right-click for more", true)
                        }
                        None => {
                            let tip = "Take the loop of this deck, or a file";
                            (format!("{}", k + 1), tip, false)
                        }
                    }
                }
                Pads::Grid => {
                    let (name, tip) = GRID[k];
                    (name.to_string(), tip, false)
                }
            };
            let p = deck::pad(ui, r, k, &name, ink, lit).on_hover_text(tip);
            if mode == Pads::Samples {
                if let Some(path) = self.caught(ui, p.rect, ink) {
                    self.sample_load(k, path, false);
                    self.samples_keep();
                }
            }
            if p.is_pointer_button_down_on() && new {
                self.dj_pad(i, k);
            }
            if mode == Pads::Cues && p.secondary_clicked() {
                self.keep_cue(i, k, None);
            }
            if mode == Pads::Samples && self.dj.samples[k].is_some() {
                p.context_menu(|ui| self.sample_menu(ui, k));
            }
        }
    }

    fn sample_menu(&mut self, ui: &mut egui::Ui, k: usize) {
        let mut changed = false;
        if let Some(s) = &mut self.dj.samples[k] {
            changed |= ui.checkbox(&mut s.again, "Repeat").changed();
        }
        if ui.button("Clear").clicked() {
            self.dj.samples[k] = None;
            if let Some(d) = self.desk() {
                d.send(Order::Sample(k, None));
            }
            changed = true;
            ui.close_menu();
        }
        if changed {
            self.samples_keep();
        }
    }

    fn mixer_panel(&mut self, ui: &mut egui::Ui, r: Rect) {
        let t = th();
        let p = ui.painter().clone();
        p.add(hud::slab(&p, r, t.corner));
        let inner = r.shrink2(vec2(8.0, 8.0));
        const CROSS: f32 = 34.0;
        const LISTEN: f32 = 28.0;
        let up = inner.with_max_y(inner.bottom() - CROSS);
        const FADER: f32 = 32.0;
        let lane = (inner.width() - 58.0) * 0.5;
        for i in 0..DECKS {
            let x = if i == 0 {
                inner.left()
            } else {
                inner.right() - lane
            };
            let col = Rect::from_min_size(pos2(x, up.top()), vec2(lane, up.height()));
            let ear = col.with_min_y(col.bottom() - LISTEN + 2.0);
            let way = col.with_max_y(ear.top() - 4.0);
            // Knobs outside, the fader and its lamps beside them.
            let wide = lane - FADER - 12.0;
            let x = if i == 0 {
                way.left()
            } else {
                way.right() - wide
            };
            let knobs = Rect::from_min_size(pos2(x, way.top()), vec2(wide, way.height()));
            let mut own = boxed(ui, knobs, ("mix", i), false);
            let ui = &mut own;
            ui.spacing_mut().item_spacing.y = 4.0;
            let size = ((way.height() - 12.0) / 4.0 - 13.0).min(wide).min(46.0);
            let mut changed = false;
            let s = &mut self.dj.decks[i];
            let shown = format!("{:+.0} dB", s.gain);
            let d = Dial {
                name: "Gain",
                shown: &shown,
                range: (-12.0, 12.0),
                step: 0.5,
                home: 0.0,
                from: 0.0,
            };
            changed |= hud::small_knob(ui, &mut s.gain, &d, size).changed();
            for (k, name) in [(2, "High"), (1, "Mid"), (0, "Low")] {
                let shown = format!("{:.0}%", s.bands[k]);
                let d = Dial {
                    name,
                    shown: &shown,
                    range: (0.0, 200.0),
                    step: 1.0,
                    home: 100.0,
                    from: 100.0,
                };
                let r = hud::small_knob(ui, &mut s.bands[k], &d, size);
                let r = r.on_hover_text("Right-click: off and on");
                if r.secondary_clicked() {
                    s.bands[k] = if s.bands[k] == 0.0 { 100.0 } else { 0.0 };
                    changed = true;
                }
                changed |= r.changed();
            }
            let (f, m) = if i == 0 {
                (way.right() - 10.0 - FADER, way.right() - 8.0)
            } else {
                (way.left() + 10.0, way.left())
            };
            let f = Rect::from_min_size(pos2(f, way.top()), vec2(FADER, way.height()));
            let m = Rect::from_min_size(pos2(m, way.top() + 16.0), vec2(8.0, way.height() - 32.0));
            let shown = format!("{:.0}", s.fader);
            let d = Dial {
                name: "Level",
                shown: &shown,
                range: (0.0, 100.0),
                step: 1.0,
                home: 100.0,
                from: 0.0,
            };
            let mut own = boxed(ui, f, ("fader", i), false);
            changed |= hud::fader(&mut own, &mut s.fader, &d, f.size()).changed();
            let peak = self
                .dj
                .desk
                .as_ref()
                .map_or(0.0, |d| d.status.decks[i].peak());
            lamps(ui.painter(), m, peak);
            let mut own = boxed(ui, ear, ("ear", i), false);
            let k = Key::new("Listen").on(s.listen).text(11.5);
            let r = own.add(k.min_size(vec2(lane, 22.0)));
            if r.on_hover_text("This deck in the headphones").clicked() {
                s.listen ^= true;
                changed = true;
            }
            if changed {
                self.send_deck(i);
            }
        }
        // Between the two: filters, the main volume and its level.
        let mid = Rect::from_min_max(
            pos2(inner.left() + lane, up.top()),
            pos2(inner.right() - lane, up.bottom()),
        );
        let mut own = boxed(ui, mid, "middle", false);
        let ui = &mut own;
        ui.spacing_mut().item_spacing.y = 2.0;
        let shown = format!("{:.0}%", self.dj.volume);
        let d = Dial {
            name: "Volume",
            shown: &shown,
            range: (0.0, 150.0),
            step: 1.0,
            home: 100.0,
            from: 0.0,
        };
        if hud::small_knob(ui, &mut self.dj.volume, &d, 44.0).changed() {
            if let Some(d) = self.desk() {
                d.send(Order::Volume((self.dj.volume / 100.0) as f32));
            }
        }
        for i in 0..DECKS {
            let s = &mut self.dj.decks[i];
            let shown = match s.filter {
                v if v < 0.0 => "Low only",
                v if v > 0.0 => "High only",
                _ => "Off",
            };
            let name = format!("Filter {}", NAMES[i]);
            let d = Dial {
                name: &name,
                shown,
                range: (-100.0, 100.0),
                step: 1.0,
                home: 0.0,
                from: 0.0,
            };
            if hud::small_knob(ui, &mut s.filter, &d, 34.0).changed() {
                self.send_deck(i);
            }
        }
        let status = self.dj.desk.as_ref().map(|d| {
            let limited = d.status.limited.load(std::sync::atomic::Ordering::Relaxed);
            (d.status.peaks(), limited)
        });
        let (peaks, limited) = status.unwrap_or_default();
        let top = ui.cursor().top() + 4.0;
        let bottom = up.bottom() - LISTEN - 4.0;
        for (k, peak) in peaks.into_iter().enumerate() {
            let x = mid.center().x - 10.0 + 11.0 * k as f32;
            let m = Rect::from_min_max(pos2(x, top), pos2(x + 9.0, bottom));
            if m.height() > 20.0 {
                lamps(ui.painter(), m, peak);
            }
        }
        if limited {
            let at = pos2(mid.center().x, bottom + 14.0);
            text(
                ui.painter(),
                at,
                Align2::CENTER_CENTER,
                "Too loud",
                11.0,
                t.miss,
            );
        }
        self.crossfader(ui, inner.with_min_y(inner.bottom() - CROSS + 6.0));
    }

    fn crossfader(&mut self, ui: &mut egui::Ui, r: Rect) {
        let t = th();
        let resp = ui.interact(r, ui.id().with("cross"), Sense::click_and_drag());
        let resp = resp.on_hover_text("Double-click: middle. Right-click: smooth or cut");
        resp.widget_info(|| egui::WidgetInfo::slider(true, self.dj.cross, "Crossfader"));
        let way = r.shrink2(vec2(26.0, 0.0));
        let old = (self.dj.cross, self.dj.curve);
        let touch = self.dj.touch.on;
        let pulled = resp.interact_pointer_pos().filter(|_| resp.dragged());
        if let Some(m) = pulled.or(self.dj.touch.other(r)) {
            let f = ((m.x - way.left()) / way.width()).clamp(0.0, 1.0) as f64;
            // The middle holds a little.
            let x = f * 2.0 - 1.0;
            self.dj.cross = if x.abs() < 0.04 { 0.0 } else { x };
        }
        // A finger that rests is a right-click to egui, and two quick taps
        // happen: neither may change the mix.
        if resp.double_clicked() && !touch {
            self.dj.cross = 0.0;
        }
        if resp.secondary_clicked() && !touch {
            self.dj.curve ^= true;
        }
        if old != (self.dj.cross, self.dj.curve) {
            self.send_cross();
        }
        let p = ui.painter();
        let c = Align2::CENTER_CENTER;
        for (i, x) in [r.left() + 8.0, r.right() - 8.0].into_iter().enumerate() {
            text(p, pos2(x, r.center().y), c, NAMES[i], 15.0, colour(i));
        }
        let slot = Rect::from_center_size(way.center(), vec2(way.width(), 4.0));
        p.rect_filled(slot.expand(1.0), 2.0, t.edge);
        p.rect_filled(slot, 2.0, t.well);
        for k in 0..=8 {
            let x = way.left() + way.width() * k as f32 / 8.0;
            let half = if k == 4 { 10.0 } else { 6.0 };
            let dim = if k == 4 { 0.8 } else { 0.3 };
            let y = r.center().y - half..=r.center().y - 4.0;
            p.vline(x, y, Stroke::new(1.0, t.weak.gamma_multiply(dim)));
        }
        let x = way.left() + (self.dj.cross as f32 + 1.0) * 0.5 * way.width();
        let cap = if touch {
            vec2(34.0, 38.0)
        } else {
            vec2(17.0, 26.0)
        };
        let cap = Rect::from_center_size(pos2(x, r.center().y), cap);
        for k in 1..=if t.bevel { 3 } else { 0 } {
            let low = cap.translate(vec2(0.0, 1.5 * k as f32));
            p.rect_filled(low, 3.0, Color32::from_black_alpha(60));
        }
        let near = if resp.hovered() || resp.dragged() {
            0.24
        } else {
            0.16
        };
        p.add(hud::block(p, cap, 3, shade(t.key, near), false));
        p.vline(x, cap.shrink(4.0).y_range(), Stroke::new(2.0, t.lit));
    }

    fn units_row(&mut self, ui: &mut egui::Ui, r: Rect) {
        let t = th();
        let half = (r.width() - 6.0) * 0.5;
        for k in 0..UNITS {
            let x = r.left() + k as f32 * (half + 6.0);
            let one = Rect::from_min_size(pos2(x, r.top()), vec2(half, r.height()));
            let p = ui.painter().clone();
            p.add(hud::slab(&p, one, t.corner));
            let mut own = boxed(ui, one.shrink2(vec2(10.0, 4.0)), ("unit", k), true);
            let ui = &mut own;
            ui.spacing_mut().item_spacing.x = 6.0;
            let u = &mut self.dj.units[k];
            let old = (u.set, u.beats, u.to);
            let name = KINDS.iter().find(|n| n.0 == u.set.kind).unwrap().1;
            ui.menu_button(format!("Effect {}: {name}", k + 1), |ui| {
                for (kind, name) in KINDS {
                    if ui.button(name).clicked() {
                        u.set.kind = kind;
                        ui.close_menu();
                    }
                }
            });
            let name = if u.set.on { "On" } else { "Off" };
            ui.switch(&mut u.set.on, name);
            let mut v = u.set.amount as f64 * 100.0;
            let shown = format!("{v:.0}%");
            let d = Dial {
                name: "Amount",
                shown: &shown,
                range: (0.0, 100.0),
                step: 1.0,
                home: 50.0,
                from: 0.0,
            };
            let room = (ui.available_width() - 210.0).clamp(40.0, 320.0);
            hud::bar(ui, &mut v, &d, vec2(room, 20.0)).on_hover_text("Amount");
            u.set.amount = (v / 100.0) as f32;
            let small = vec2(26.0, 24.0);
            if ui.add(Key::new("-").min_size(small)).clicked() {
                u.beats = (u.beats * 0.5).max(0.125);
            }
            let long = match u.beats {
                b if b < 1.0 => format!("1/{:.0} beat", 1.0 / b),
                b if b > 1.0 => format!("{b:.0} beats"),
                _ => "1 beat".into(),
            };
            let size = vec2(56.0, 24.0);
            let middle = egui::Layout::centered_and_justified(egui::Direction::LeftToRight);
            ui.allocate_ui_with_layout(size, middle, |ui| ui.label(RichText::new(long).size(12.0)));
            if ui.add(Key::new("+").min_size(small)).clicked() {
                u.beats = (u.beats * 2.0).min(8.0);
            }
            for (i, name) in NAMES.into_iter().enumerate() {
                let key = Key::new(name).on(u.to[i]).min_size(small);
                if ui.add(key).on_hover_text("Works on this deck").clicked() {
                    u.to[i] ^= true;
                }
            }
            if old != (u.set, u.beats, u.to) {
                self.send_unit(k);
            }
        }
    }

    /// Tempo and key of a song that was on a deck before.
    fn known(&mut self, path: &str) -> Option<(f64, String)> {
        if let Some(k) = self.dj.known.get(path) {
            return k.clone();
        }
        let st = self.store.as_ref()?;
        let text = st.setting(&tempo_name(path)).ok().flatten();
        let found = text.and_then(|t| {
            let (bpm, key) = t.split_once(',')?;
            Some((bpm.parse().ok()?, key.to_string()))
        });
        self.dj.known.insert(path.into(), found.clone());
        found
    }

    /// The keys above the decks.
    pub(super) fn dj_keys(&mut self, ui: &mut egui::Ui) {
        self.devices_found();
        if self.dj.layouts.open {
            let whens = self.whens();
            return self.dj.layouts.keys(ui, &whens, "All deck keys");
        }
        self.dj.layouts.names(ui, 560.0, |n| format!("F{}", n + 1));
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            ui.visuals_mut().button_frame = true;
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add_space(8.0);
            self.touch_key(ui);
            if ui.key("Mixes").on_hover_text("Recorded mixes").clicked() {
                let _ = std::fs::create_dir_all(mixes());
                let _ = std::process::Command::new("explorer").arg(mixes()).spawn();
            }
            let r = ui.key("Arrange");
            if r.on_hover_text("Move, resize, add and take away").clicked() {
                self.dj.layouts.open = true;
            }
            let k = Key::new("Keys").on(self.dj.hands.show_keys);
            if ui.add(k).on_hover_text("What the keyboard does").clicked() {
                self.dj.hands.show_keys ^= true;
            }
            let since = self.dj.tape.as_ref().map(|t| t.1);
            let name = match since {
                Some(t) => format!("Stop  {}", widgets::fmt_clock(t.elapsed().as_secs_f64())),
                None => "Record".into(),
            };
            let key = Key::new(name).on(since.is_some()).ink(th().miss);
            if ui.add(key.min_size(vec2(84.0, 26.0))).clicked() {
                self.dj_record();
            }
            let r = ui.switch(&mut self.dj.auto, "Automatic");
            r.on_hover_text("The next song of the list comes by itself, on the beat");
            let now = self.dj.phones.as_ref().map(|p| p.0.clone());
            let shown = match &now {
                _ if self.dj.split => "left side".into(),
                Some(n) => n.chars().take(24).collect(),
                None if self.desk().is_some_and(|d| d.four) => "outputs 3 and 4".into(),
                None => "none".to_string(),
            };
            let mut pick = None;
            let r = ui.menu_button(format!("Headphones: {shown}"), |ui| {
                if ui.selectable_label(now.is_none(), "None").clicked() {
                    pick = Some(None);
                    ui.close_menu();
                }
                let split =
                    ui.selectable_label(self.dj.split, "Split: left headphones, right room");
                if split.clicked() {
                    self.dj.split ^= true;
                    if let Some(d) = &self.dj.desk {
                        d.send(Order::Split(self.dj.split));
                    }
                    ui.close_menu();
                }
                for n in &self.devices.outputs {
                    if ui.selectable_label(now.as_ref() == Some(n), n).clicked() {
                        pick = Some(Some(n.clone()));
                        ui.close_menu();
                    }
                }
            });
            r.response.on_hover_text("Where Listen is heard");
            if let Some(to) = pick {
                self.dj_phones(to);
            }
        });
    }
}

/// Where tempo and key of a file are kept. The number goes up when they are
/// found in a better way, so that old ones are not used.
fn tempo_name(path: &str) -> String {
    format!("disc2 {path}")
}

/// Where recorded mixes are kept.
fn mixes() -> PathBuf {
    data_dir().join("Mixes")
}

const TONES: [&str; 12] = [
    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
];

/// A key some semitones higher.
fn raise(key: &str, by: i32) -> String {
    let (tonic, kind) = key.split_once(' ').unwrap_or((key, ""));
    match TONES.iter().position(|x| *x == tonic) {
        Some(n) => {
            let to = (n as i32 + by).rem_euclid(12) as usize;
            format!("{} {kind}", TONES[to])
        }
        None => key.into(),
    }
}

/// Place on the circle of fifths of the major key with the same notes, and
/// whether it is minor.
fn circle(key: &str) -> Option<(i32, bool)> {
    let (tonic, kind) = key.split_once(' ')?;
    let n = TONES.iter().position(|x| *x == tonic)? as i32;
    let minor = kind == "minor";
    Some((((n + if minor { 3 } else { 0 }) * 7).rem_euclid(12), minor))
}

/// Whether two keys sound well together: the same, its relative, or a fifth
/// away (one step on the circle).
fn fits_key(a: &str, b: &str) -> bool {
    let (Some((x, m)), Some((y, n))) = (circle(a), circle(b)) else {
        return false;
    };
    let far = (x - y).rem_euclid(12).min((y - x).rem_euclid(12));
    far == 0 || far == 1 && m == n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;

    #[test]
    fn keys_that_go_together() {
        for (a, b, yes) in [
            ("C major", "C major", true),
            ("C major", "A minor", true),
            ("C major", "G major", true),
            ("A minor", "D minor", true),
            ("C major", "F# major", false),
            ("C major", "E minor", false),
        ] {
            assert_eq!(fits_key(a, b), yes, "{a} {b}");
        }
    }

    #[test]
    fn the_two_programs_keep_to_their_own() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let look = Look::new();
        assert!(look.shows("Learn") && look.shows("Player") && !look.shows("Decks"));
        let mut look = Look::dj();
        assert!(look.shows("Decks") && !look.shows("Learn") && !look.shows("Player"));
        // A song chosen in the library goes onto a deck.
        look.run(&format!("music:{};click:Library", demo.display()));
        look.run("double:Line by Line;wait:0.1");
        {
            let state = look.app.state();
            let app = state.app();
            assert!(app.tab == Tab::Dj && app.dj.decks[0].rx.is_some());
        }
        look.run("click:Settings;wait:0.1");
        look.app.state().app().go_way(Way::Learn);
        assert!(look.app.state().app().tab == Tab::Settings);
        assert!(look.shows("Sound") && !look.shows("Lyrics") && !look.shows("Pass score"));
    }

    #[test]
    fn two_songs_play_and_the_player_is_quiet() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::dj();
        look.app.state().app().dj_load(0, demo.clone());
        look.app.state().app().dj_load(1, demo);
        for _ in 0..200 {
            look.run("wait:0.1");
            let state = look.app.state();
            if state.app().dj.decks.iter().all(|d| d.disc.is_some()) {
                break;
            }
        }
        {
            let state = look.app.state();
            let mut app = state.app();
            app.dj_play(0);
            app.dj_sync(1, true);
            app.dj_play(1);
        }
        look.run("wait:0.8");
        {
            let state = look.app.state();
            let mut app = state.app();
            assert!(app.deck_plays(0) && app.deck_plays(1) && !app.is_playing());
            assert!(app.deck_at(0) > 0.3);
            // Another song does not push out one that plays.
            app.dj_load(0, PathBuf::from("other.wav"));
            assert!(app.dj.decks[0].rx.is_none());
            app.dj_cue(0);
        }
        look.run("wait:0.3");
        assert!(!look.app.state().app().deck_plays(0));
    }

    #[test]
    fn beats_and_samples_are_kept() {
        assert_eq!(raise("A minor", 3), "C minor");
        assert_eq!(raise("C major", -1), "B major");
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::dj();
        let load = |look: &mut Look| {
            look.app.state().app().dj.decks[0].disc = None;
            look.app.state().app().dj_load(0, demo.clone());
            for _ in 0..200 {
                look.run("wait:0.1");
                if look.app.state().app().dj.decks[0].disc.is_some() {
                    break;
                }
            }
        };
        load(&mut look);
        let grid = |look: &Look| {
            let state = look.app.state();
            let app = state.app();
            app.dj.decks[0].disc.as_ref().unwrap().grid.unwrap()
        };
        let found = grid(&look);
        look.run("click:Beats;click:Right;click:1/2");
        let own = grid(&look);
        assert!((own.beat - 2.0 * found.beat).abs() < 1e-9);
        load(&mut look);
        assert!(
            (grid(&look).beat - own.beat).abs() < 1e-6,
            "kept with the song"
        );
        look.run("click:Reset");
        assert!((grid(&look).beat - found.beat).abs() < 1e-6);
        // A row pulled onto the other deck, and a file let go over a pad.
        look.app.state().app().dj.decks[0].disc = None;
        look.run(&format!("music:{}", demo.parent().unwrap().display()));
        let at = |look: &Look, name: &str| look.names(|n| n == name)[0].1;
        let (row, to) = (at(&look, "Line by Line"), at(&look, "Wave B"));
        look.drag(row, to);
        assert!(look.app.state().app().dj.decks[1].rx.is_some());
        load(&mut look);
        // An empty pad takes the loop; the sound is a file and loads again.
        look.run("click:Loop 4;click:Samples;click:3;wait:0.5");
        {
            let state = look.app.state();
            let mut app = state.app();
            let s = app.dj.samples[2].as_ref().expect("a sample");
            assert!(s.path.exists() && s.name.starts_with("Loop"));
            app.dj.samples = Default::default();
            app.samples_open();
            assert!(app.dj.samples[2].is_some());
        }
    }
}
