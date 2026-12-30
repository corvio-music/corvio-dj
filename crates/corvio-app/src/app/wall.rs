//! The front page: a shelf with the last songs, Crovious and his nest, and
//! below it rows of whole covers, with a divider before each group as in a
//! record shop.

use super::*;
use crate::hud;
use crate::parts;
use crate::theme::{on, shade};
use egui::{pos2, vec2, Align2, FontId, Rect, Stroke};

#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum Group {
    #[default]
    Artist,
    Genre,
    Decade,
}

/// What the library is narrowed down to.
#[derive(Default, Clone, PartialEq)]
pub(super) struct Sieve {
    pub genre: Option<String>,
    pub decade: Option<i64>,
    pub format: Option<String>,
}

impl Sieve {
    pub(super) fn any(&self) -> bool {
        *self != Self::default()
    }

    pub(super) fn lets(&self, t: &corvio_core::library::TrackRow) -> bool {
        self.genre.as_ref().is_none_or(|g| *g == t.genre)
            && self.decade.is_none_or(|d| d == t.year / 10 * 10)
            && self
                .format
                .as_ref()
                .is_none_or(|f| *f == format_of(&t.path))
    }
}

fn format_of(path: &str) -> String {
    let x = Path::new(path).extension().and_then(|x| x.to_str());
    x.unwrap_or_default().to_ascii_uppercase()
}

/// How many songs there are of each kind, the largest first.
#[derive(Default)]
pub(super) struct Kinds {
    genre: Vec<(String, usize)>,
    decade: Vec<(i64, usize)>,
    format: Vec<(String, usize)>,
}

impl Kinds {
    pub(super) fn count<'a>(
        tracks: impl Iterator<Item = &'a corvio_core::library::TrackRow>,
    ) -> Self {
        use std::collections::HashMap;
        let (mut g, mut d, mut f) = (HashMap::new(), HashMap::new(), HashMap::new());
        for t in tracks {
            if !t.genre.is_empty() {
                *g.entry(t.genre.clone()).or_insert(0) += 1;
            }
            if t.year > 0 {
                *d.entry(t.year / 10 * 10).or_insert(0) += 1;
            }
            *f.entry(format_of(&t.path)).or_insert(0) += 1;
        }
        let mut k = Self {
            genre: g.into_iter().collect(),
            decade: d.into_iter().collect(),
            format: f.into_iter().collect(),
        };
        k.genre.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        k.format.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        k.decade.sort();
        k
    }
}

#[derive(Clone)]
enum What {
    /// The divider before a group, and whether it leads anywhere.
    Head(String, bool),
    /// Position in the list of albums, and whether to say whose it is.
    Album(usize, bool),
}

#[derive(Clone)]
struct Tile {
    what: What,
    color: Color32,
    /// The cover or the divider; the name goes below it.
    at: Rect,
}

/// What was clicked on the shelf.
enum Shelved {
    Song(usize),
    /// The last song, to learn it or to sing along.
    Learn(usize),
    Sing(usize),
    Pick(usize),
    /// A pinned song, by its path.
    Track(String),
    /// A pinned album.
    Album(usize),
    Line(usize),
    /// A recording in the nest.
    Best(usize),
    Open,
    Folder,
    Demo,
}

#[derive(Default)]
pub(super) struct Wall {
    pub(super) group: Group,
    pub(super) sieve: Sieve,
    pub(super) kinds: Kinds,
    tiles: Vec<Tile>,
    /// What the tiles were laid out for.
    made_for: Option<(u32, u64, bool)>,
    tall: f32,
    /// Goes up when the songs change.
    pub(super) edition: u64,
    /// When Crovious last jumped.
    jumped: Option<f64>,
}

fn hash(s: &str) -> u32 {
    let s = s.to_lowercase();
    s.bytes().fold(2_166_136_261, |h, b| {
        (h ^ b as u32).wrapping_mul(16_777_619)
    })
}

/// The colour of an artist or group: always the same one.
pub(super) fn colour_of(name: &str) -> Color32 {
    hue(((hash(name) >> 7) % 14) as f32 / 14.0)
}

/// A colour for one of several groups, `h` from 0 to 1.
pub(super) fn hue(h: f32) -> Color32 {
    let (s, v) = if th().is_light() {
        (0.55, 0.72)
    } else {
        (0.62, 0.70)
    };
    egui::ecolor::HsvaGamma { h, s, v, a: 1.0 }.into()
}

const GAP: f32 = 12.0;
/// A divider is this wide.
const CARD: f32 = 38.0;
/// Room for the name below a cover.
const NAME: f32 = 38.0;
/// How far the shelf's board is below the top of the page.
const BOARD: f32 = 178.0;
/// The cover of the last song, and of the others beside it.
const LAST: f32 = 160.0;
const SMALL: f32 = 84.0;

/// Rows that end at both edges, `heads` being dividers. A row has large
/// covers and, between them, small ones two on top of each other; which are
/// which changes from row to row, so that it does not look like a table.
fn rows(heads: &[bool], width: f32) -> Vec<Rect> {
    /// Below the upper of two small ones: its name, and a gap.
    const BETWEEN: f32 = NAME + 6.0;
    const TALL: [f32; 3] = [236.0, 268.0, 220.0];
    /// Large ones, by row and place; the rest stand in twos.
    const LARGE: [[bool; 5]; 3] = [
        [true, false, false, true, false],
        [false, true, false, false, true],
        [false, false, true, false, true],
    ];
    let mut out = Vec::with_capacity(heads.len());
    let (mut y, mut from, mut row) = (0.0, 0, 0);
    while from < heads.len() {
        let want = TALL[row % 3].min(width * 0.45);
        // Columns: where each begins, and how many covers it has (0: a divider).
        let mut columns: Vec<(usize, usize)> = Vec::new();
        // A row this tall is `fixed` wide and `part` times its height.
        let wide = |c: &[(usize, usize)]| {
            let mut fixed = -GAP;
            let mut part = 0.0;
            for (_, n) in c {
                fixed += GAP;
                match n {
                    0 => fixed += CARD,
                    1 => part += 1.0,
                    _ => {
                        part += 0.5;
                        fixed -= BETWEEN * 0.5;
                    }
                }
            }
            (fixed, part)
        };
        let mut to = from;
        let mut place = 0;
        let mut full = false;
        while to < heads.len() && !full {
            let n = if heads[to] {
                0
            } else {
                let two = heads.get(to + 1) == Some(&false);
                let large = LARGE[row % 3][place % 5];
                place += 1;
                if two && !large {
                    2
                } else {
                    1
                }
            };
            columns.push((to, n));
            to += n.max(1);
            let (fixed, part) = wide(&columns);
            full = fixed + part * want >= width;
        }
        // A divider belongs to what comes after it.
        while full && columns.len() > 1 && columns.last().is_some_and(|c| c.1 == 0) {
            columns.pop();
            to -= 1;
        }
        let (fixed, part) = wide(&columns);
        let fits = (width - fixed) / part.max(0.5);
        let tall = if full { fits.min(want * 1.35) } else { want };
        let small = (tall - BETWEEN) * 0.5;
        let mut x = 0.0;
        for (_, n) in columns {
            let (w, high) = match n {
                0 => (CARD, tall),
                1 => (tall, tall),
                _ => (small, small),
            };
            for k in 0..n.max(1) {
                let at = pos2(x, y + k as f32 * (small + BETWEEN));
                out.push(Rect::from_min_size(at, vec2(w, high)));
            }
            x += w + GAP;
        }
        y += tall + NAME + 6.0;
        (from, row) = (to, row + 1);
    }
    out
}

/// Covers of one size in even rows.
fn even(heads: &[bool], width: f32) -> Vec<Rect> {
    let across = ((width + GAP) / (168.0 + GAP)).floor().max(2.0);
    let side = (width + GAP) / across - GAP;
    let (mut x, mut y) = (0.0, 0.0);
    let mut out = Vec::with_capacity(heads.len());
    for (i, head) in heads.iter().enumerate() {
        let w = if *head { CARD } else { side };
        // A divider belongs to what comes after it.
        let need = w + if *head && i + 1 < heads.len() {
            GAP + side
        } else {
            0.0
        };
        if x > 0.0 && x + need > width + 0.5 {
            (x, y) = (0.0, y + side + NAME + 6.0);
        }
        out.push(Rect::from_min_size(pos2(x, y), vec2(w, side)));
        x += w + GAP;
    }
    out
}

/// Text of one line in this width, with dots if there is more.
pub(super) fn one_line(
    p: &egui::Painter,
    at: egui::Pos2,
    wide: f32,
    text: &str,
    size: f32,
    ink: Color32,
) {
    let font = FontId::proportional(size);
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(wide);
    p.galley(at, p.layout_job(job), ink);
}

impl App {
    /// The tiles, laid out once for each width and choice of songs.
    fn lay_out(&mut self, width: f32) {
        let w = &self.shelf.wall;
        let key = (width as u32, w.edition, self.set.library_look == "Scroll");
        if w.made_for == Some(key) {
            return;
        }
        let by_artist = w.group == Group::Artist;
        let albums = &self.shelf.albums;
        let name = |a: &library::Album| {
            let t = &self.index.tracks[a.tracks[0]];
            match w.group {
                Group::Artist => a.artist.clone(),
                Group::Genre if t.genre.is_empty() => "Other".into(),
                Group::Genre => t.genre.clone(),
                Group::Decade if t.year == 0 => "No year".into(),
                Group::Decade => format!("{}s", t.year / 10 * 10),
            }
        };
        let mut groups: std::collections::BTreeMap<String, Vec<usize>> = Default::default();
        for (i, a) in albums.iter().enumerate() {
            groups.entry(name(a)).or_default().push(i);
        }
        // Those with one album would be as many dividers as covers.
        let (mut groups, alone): (Vec<_>, Vec<_>) = groups.into_iter().partition(|g| g.1.len() > 1);
        let alone: Vec<usize> = alone.into_iter().flat_map(|g| g.1).collect();
        if !alone.is_empty() {
            groups.push((String::new(), alone));
        }
        let only = groups.len() == 1;
        let mut list = Vec::new();
        for (name, all) in groups {
            let whose = !by_artist || name.is_empty();
            if !name.is_empty() {
                let c = colour_of(&name);
                list.push((What::Head(name, true), c));
            } else if !only {
                list.push((What::Head("More".into(), false), th().weak));
            }
            for i in all {
                list.push((What::Album(i, whose), colour_of(&albums[i].artist)));
            }
        }
        let heads: Vec<bool> = list.iter().map(|l| matches!(l.0, What::Head(..))).collect();
        let places = match self.set.library_look.as_str() {
            "Scroll" => even(&heads, width),
            _ => rows(&heads, width),
        };
        let w = &mut self.shelf.wall;
        w.tall = places
            .iter()
            .fold(0.0, |a: f32, r| a.max(r.bottom() + NAME));
        let tiles = list.into_iter().zip(places);
        let tiles = tiles.map(|((what, color), at)| Tile { what, color, at });
        w.tiles = tiles.collect();
        w.made_for = Some(key);
    }

    /// The front page.
    pub(super) fn wall_view(&mut self, ui: &mut egui::Ui) {
        if self.set.library_look == "Carousel" {
            if let Some((i, play)) = self.carousel(ui) {
                let a = self.shelf.albums[i].clone();
                if play {
                    self.play_tracks(&a.tracks, 0);
                } else {
                    self.go_to(Tab::Library);
                    self.shelf.page = Some(library::Page::Album(a));
                }
            }
            return;
        }
        let width = ui.available_width() - 14.0;
        self.lay_out(width);
        let tiles = std::mem::take(&mut self.shelf.wall.tiles);
        let tall = self.shelf.wall.tall;
        // Looking for something, the shelf would be in the way.
        let narrowed = self.shelf.wall.sieve.any() || !self.search.is_empty();
        let (mut did, mut took) = (None, None);
        egui::ScrollArea::vertical()
            .id_salt("wall")
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                if !narrowed {
                    let size = vec2(width, BOARD + 62.0);
                    let (r, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    if ui.is_rect_visible(r) {
                        // Its keys must not move what comes below.
                        let own = egui::UiBuilder::new().max_rect(r).id_salt("shelf");
                        took = self.shelf_board(&mut ui.new_child(own), r);
                    }
                }
                let size = vec2(width, tall);
                let (all, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                for (i, t) in tiles.iter().enumerate() {
                    let at = t.at.translate(all.min.to_vec2());
                    if !ui.is_rect_visible(at.with_max_y(at.bottom() + NAME)) {
                        continue;
                    }
                    if let Some(k) = self.tile(ui, i, at, t) {
                        did = Some((i, k));
                    }
                }
            });
        let what = did.map(|(i, k)| (tiles[i].what.clone(), k));
        // A new layout may have been asked for meanwhile.
        self.shelf.wall.tiles = tiles;
        match what {
            Some((What::Album(i, _), play)) => {
                let a = self.shelf.albums[i].clone();
                if play {
                    self.play_tracks(&a.tracks, 0);
                } else {
                    self.go_to(Tab::Library);
                    self.shelf.page = Some(library::Page::Album(a));
                }
            }
            Some((What::Head(name, _), _)) => match self.shelf.wall.group {
                Group::Artist => {
                    self.go_to(Tab::Library);
                    self.shelf.page = Some(library::Page::Artist(name));
                }
                Group::Genre if name != "Other" => {
                    self.shelf.wall.sieve.genre = Some(name);
                    self.search_again();
                }
                Group::Decade => {
                    let year = name.trim_end_matches('s').parse().ok();
                    self.shelf.wall.sieve.decade = year.or(Some(0));
                    self.search_again();
                }
                _ => {}
            },
            None => {}
        }
        match took {
            Some(Shelved::Song(i)) => {
                let p = PathBuf::from(&self.library[i].path);
                if !p.exists() {
                    self.status = format!("File not found: {}", p.display());
                } else if self.tab == Tab::Library {
                    self.go_to(Tab::Player);
                    self.open_list(vec![p], 0, true);
                } else {
                    self.open_song(p);
                }
            }
            Some(k @ (Shelved::Learn(i) | Shelved::Sing(i))) => {
                let s = &self.library[i];
                let (id, path) = (s.id, PathBuf::from(&s.path));
                if !path.exists() {
                    self.status = format!("File not found: {}", path.display());
                    return;
                }
                self.go_way(match k {
                    Shelved::Sing(_) => Way::Along,
                    _ => Way::Learn,
                });
                if self.song.as_ref().and_then(|s| s.id) != Some(id) {
                    self.open_song(path);
                }
            }
            Some(Shelved::Track(path)) => {
                self.go_to(Tab::Player);
                self.open_list(vec![path.into()], 0, true);
            }
            Some(Shelved::Album(i)) => {
                self.go_to(Tab::Library);
                self.shelf.page = Some(library::Page::Album(self.shelf.albums[i].clone()));
            }
            Some(Shelved::Pick(i)) => {
                let tracks = self.shelf.albums[i].tracks.clone();
                self.play_tracks(&tracks, 0);
            }
            Some(Shelved::Line(i)) => {
                let d = &self.due_lines[i];
                let (song, line) = (d.song.clone(), d.line as usize);
                self.go_way(Way::Learn);
                self.practise_line(&song, line);
            }
            Some(Shelved::Best(i)) => {
                let song = &self.best[i].0;
                let (id, path) = (song.id, PathBuf::from(&song.path));
                self.go_way(Way::Along);
                if self.song.as_ref().and_then(|s| s.id) != Some(id) {
                    self.open_song(path);
                }
            }
            Some(Shelved::Folder) => self.add_folder(),
            Some(k @ (Shelved::Open | Shelved::Demo)) => {
                match k {
                    Shelved::Open => self.open_song_dialog(),
                    _ => self.open_demo(),
                }
                if self.tab == Tab::Library && self.playing.opening() {
                    self.go_to(Tab::Player);
                }
            }
            None => {}
        }
    }

    /// A cover to click, leaning towards the mouse. The name is for those
    /// who cannot see it.
    fn sleeve(
        &mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        r: Rect,
        (name, title, song): (&str, &str, &str),
        color: Color32,
    ) -> egui::Response {
        let t = th();
        let resp = ui.interact(r, id, egui::Sense::click());
        let kind = egui::WidgetType::Button;
        resp.widget_info(|| egui::WidgetInfo::labeled(kind, true, name));
        let art = self.shelf.covers.get(song).map(|a| a.id());
        let lean = hud::lean(ui, id, &resp);
        let near = resp.hovered() || resp.has_focus();
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        // Without a picture: a plain sleeve with its title.
        let plain = shade(color, -0.62);
        let p = ui.painter();
        if t.simple {
            let round = t.corner.min(14);
            p.rect_filled(r, round, plain);
            if let Some(a) = art {
                let s = egui::epaint::RectShape::filled(r, round, Color32::WHITE);
                p.add(s.with_texture(a, whole));
            }
        } else {
            let low = r.translate(vec2(0.0, 3.0));
            p.rect_filled(low, 1.0, t.edge.gamma_multiply(0.7));
            let face = art.map(|a| (a, whole)).ok_or(plain);
            let corners = hud::plate(p, r.shrink(lean.length() * 3.0), lean, face);
            if near {
                hud::outline(p, corners, Stroke::new(1.5, t.lit));
            }
        }
        if art.is_none() {
            let font = FontId::proportional((r.height() * 0.12).clamp(11.0, 18.0));
            let ink = shade(color, 0.35);
            let inner = r.shrink(r.height() * 0.09);
            let g = p.layout(title.into(), font, ink, inner.width());
            p.with_clip_rect(inner)
                .galley(inner.min + lean * 4.0, g, ink);
        }
        resp
    }

    /// One tile. Some(true) to play it, Some(false) to open it.
    fn tile(&mut self, ui: &mut egui::Ui, i: usize, r: Rect, tile: &Tile) -> Option<bool> {
        let t = th();
        let id = ui.id().with(("tile", i));
        let (i, whose) = match &tile.what {
            What::Head(name, leads) => {
                let titles = self.set.names_look != "Spines";
                return divider(ui, id, r, (name, *leads, titles), tile.color).then_some(false);
            }
            What::Album(i, whose) => (*i, *whose),
        };
        let a = &self.shelf.albums[i];
        let first = self.index.tracks[a.tracks[0]].path.clone();
        let (name, artist) = (a.name.clone(), a.artist.clone());
        let resp = self.sleeve(ui, id, r, (&name, &name, &first), tile.color);
        let near = resp.hovered() || resp.has_focus();
        let p = ui.painter();
        let ink = if near { t.lit } else { t.text };
        let below = r.left_bottom() + vec2(0.0, 7.0);
        one_line(p, below, r.width(), &name, 12.5, ink);
        if whose {
            let at = below + vec2(0.0, 15.0);
            one_line(p, at, r.width(), &artist, 11.0, t.weak);
        }
        // The mouse leaves the cover for its menu.
        if !near && !resp.context_menu_opened() {
            return None;
        }
        let c = r.right_bottom() - vec2(22.0, 22.0);
        let over = ui.input(|x| x.pointer.hover_pos());
        let over = over.is_some_and(|m| m.distance(c) < 17.0);
        let fill = if over { t.lit } else { t.song };
        p.circle_filled(c, 15.0, fill);
        crate::controls::symbol(ui, Icon::Play, c, 12.0, on(fill));
        let tracks = self.shelf.albums[i].tracks.clone();
        let (mut did, mut to) = (None, None);
        resp.context_menu(|ui| {
            if ui.button("Play").clicked() {
                did = Some(true);
                ui.close_menu();
            }
            to = self.track_menu(ui, &tracks);
        });
        if let Some(to) = to {
            self.keep(to, &tracks);
        }
        if resp.clicked() && over || resp.double_clicked() {
            return Some(true);
        }
        did.or(resp.clicked().then_some(false))
    }

    /// The shelf at the top: the last songs at the left, at the right
    /// Crovious, the record he picked and his nest.
    fn shelf_board(&mut self, ui: &mut egui::Ui, r: Rect) -> Option<Shelved> {
        let t = th();
        let top = r.top() + BOARD;
        let p = ui.painter().clone();
        let mut took = None;
        // A name under what stands on the board, as on a shop's shelf.
        let label = |x: f32, wide: f32, name: &str, sub: &str| {
            let at = pos2(x, top + 18.0);
            one_line(&p, at, wide, name, 12.5, t.text);
            one_line(&p, at + vec2(0.0, 15.0), wide, sub, 11.0, t.weak);
        };
        // Light from the last cover, below everything else.
        let last = self.recent.first().and_then(|&i| self.library.get(i));
        if let Some(l) = last.and_then(|s| self.shelf.covers.light(&s.path)) {
            let strong = if t.is_light() { 0.25 } else { 0.42 };
            let far = Rect::from_min_max(r.min, pos2(r.right(), top + 34.0));
            hud::cast(&p, far.expand2(vec2(14.0, 0.0)), l, strong);
        }
        // A ledge of dark metal.
        let board = Rect::from_min_max(pos2(r.left(), top), pos2(r.right(), top + 5.0));
        let below = Rect::from_min_max(board.left_bottom(), board.right_bottom() + vec2(0.0, 9.0));
        hud::fade(
            &p,
            below,
            Color32::from_black_alpha(90),
            Color32::TRANSPARENT,
        );
        p.rect_filled(board, 1.0, shade(t.over(t.key), -0.05));
        let line = Stroke::new(1.0, shade(t.over(t.key), 0.28));
        p.hline(board.x_range(), top + 0.5, line);

        // From the right.
        let mut x = r.right() - 6.0;
        let lines = self.due_lines.iter().filter(|d| !d.text.is_empty()).count();
        if lines + self.best.len() > 0 {
            let wide = 104.0;
            x -= wide;
            let at = Rect::from_min_max(pos2(x, top - 46.0), pos2(x + wide, top));
            took = self.nest(ui, at, lines);
            let what = match lines {
                0 => library::count(self.best.len(), "recording"),
                n => library::count(n, "line"),
            };
            label(x, wide, "Nest", &what);
            x -= 14.0;
        }
        if self.set.crovious {
            if let Some(i) = self.his_pick() {
                let side = SMALL;
                x -= side;
                let at = Rect::from_min_size(pos2(x, top - side), Vec2::splat(side));
                let a = &self.shelf.albums[i];
                let (name, artist) = (a.name.clone(), a.artist.clone());
                let song = self.index.tracks[a.tracks[0]].path.clone();
                let id = ui.id().with("pick");
                let said = format!("Play {name}");
                let c = colour_of(&artist);
                if self
                    .sleeve(ui, id, at, (&said, &name, &song), c)
                    .on_hover_text(&said)
                    .clicked()
                {
                    took = Some(Shelved::Pick(i));
                }
                label(x, side, &name, &artist);
                x -= 8.0;
            }
            let size = crate::mascot::size(146.0);
            x -= size.x;
            let seat = Rect::from_min_size(pos2(x, top - size.y + 1.0), size);
            let left = (x - 300.0).max(r.left() + LAST + 230.0);
            self.crovious(ui, seat, r.with_min_x(left));
            if self.set.crovious_box && x - left > 110.0 {
                x = left;
            }
        }

        // From the left, as many as there is room for.
        let mut at = r.left();
        if self.recent.is_empty() {
            for (name, what) in [
                ("Open file", Shelved::Open),
                ("Add folder", Shelved::Folder),
                ("Demo song", Shelved::Demo),
            ] {
                let main = matches!(what, Shelved::Open);
                let key = Rect::from_min_size(pos2(at, top - 56.0), vec2(104.0, 40.0));
                let k = Key::new(name).min_size(key.size());
                let k = if main { k.fill(t.song) } else { k };
                if ui.put(key, k).clicked() {
                    took = Some(what);
                }
                at += 112.0;
            }
        }
        // Pinned ones first; what is gone from the library is passed over.
        let pins = self.set.pins.clone();
        for (n, pin) in pins.lines().enumerate() {
            let side = SMALL;
            if at + side > x - 8.0 {
                break;
            }
            let Some((kind, path)) = pin.split_once(' ') else {
                continue;
            };
            let Some(&i) = self.by_path.get(Path::new(path)) else {
                continue;
            };
            let own = |a: &library::Album| a.tracks.contains(&i);
            let album = self.shelf.albums.iter().position(own);
            let t = &self.index.tracks[i];
            let (name, artist) = (&t.title, t.artist.clone());
            let (name, to) = match album.filter(|_| kind == "album") {
                Some(a) => (self.shelf.albums[a].name.clone(), Shelved::Album(a)),
                None => (name.clone(), Shelved::Track(path.to_string())),
            };
            let cover = Rect::from_min_size(pos2(at, top - side), Vec2::splat(side));
            let id = ui.id().with(("pin", n));
            let said = format!("Pinned: {name}");
            let r = self.sleeve(ui, id, cover, (&said, &name, path), colour_of(&artist));
            let c = cover.right_top() + vec2(-9.0, 9.0);
            hud::dome(ui.painter(), c, 5.0, th().song);
            if r.clicked() {
                took = Some(to);
            }
            r.context_menu(|ui| {
                if ui.button("Unpin").clicked() {
                    let rest: Vec<&str> = pins.lines().filter(|p| *p != pin).collect();
                    self.set.pins = rest.join("\n");
                    ui.close_menu();
                }
            });
            label(at, side, &name, &artist);
            at += side + 10.0;
        }
        for (n, i) in self.recent.clone().into_iter().take(9).enumerate() {
            let side = if n == 0 { LAST } else { SMALL };
            if (n > 0 || !pins.is_empty()) && at + side > x - 8.0 {
                break;
            }
            let Some(s) = self.library.get(i) else {
                continue;
            };
            let (title, artist, path) = (s.title.clone(), s.artist.clone(), s.path.clone());
            let cover = Rect::from_min_size(pos2(at, top - side), Vec2::splat(side));
            let id = ui.id().with(("last", n));
            let c = colour_of(&artist);
            if self
                .sleeve(ui, id, cover, (&title, &title, &path), c)
                .clicked()
            {
                took = Some(Shelved::Song(i));
            }
            at += side + 10.0;
            if n > 0 {
                label(at - side - 10.0, side, &title, &artist);
                continue;
            }
            // What it is, beside it, and the two ways to sing it.
            at += 12.0;
            let wide = (x - at - 10.0).clamp(90.0, 230.0);
            let font = FontId::proportional(25.0);
            let mut job = egui::text::LayoutJob::simple(title.clone(), font, t.lit, wide);
            job.wrap.max_rows = 2;
            let g = p.layout_job(job);
            let foot = top - 44.0;
            let by = foot - 24.0;
            let name = pos2(at, by - 4.0 - g.size().y);
            let end = at + g.size().x.max(150.0).min(wide);
            p.galley(name, g, t.lit);
            one_line(&p, pos2(at, by), wide, &artist, 14.0, t.weak);
            let keys = Rect::from_min_max(pos2(at - 9.0, foot + 6.0), pos2(at + wide, top - 6.0));
            let row = egui::Layout::left_to_right(Align::Center);
            let mut own = ui.new_child(egui::UiBuilder::new().max_rect(keys).layout(row));
            own.visuals_mut().button_frame = false;
            own.spacing_mut().item_spacing.x = 0.0;
            let size = vec2(0.0, 30.0);
            let k = Key::new("Learn").glow(shell::learn_colour()).text(16.0);
            if own.add(k.min_size(size)).clicked() {
                took = Some(Shelved::Learn(i));
            }
            if own
                .add(Key::new("Karaoke").text(16.0).min_size(size))
                .clicked()
            {
                took = Some(Shelved::Sing(i));
            }
            at = end + 34.0;
        }
        took
    }

    /// An album that was not opened lately; another one at each click on him.
    fn his_pick(&self) -> Option<usize> {
        let albums = &self.shelf.albums;
        let start = self.talk.start() + self.talk.turn() * 7;
        let lately = |i: &usize| {
            let own = |t: &usize| &self.index.tracks[*t].path;
            let last = self.recent.iter().take(40);
            let last: Vec<_> = last.filter_map(|&k| self.library.get(k)).collect();
            albums[*i]
                .tracks
                .iter()
                .any(|t| last.iter().any(|s| s.path == *own(t)))
        };
        let all = (0..albums.len().min(50)).map(|k| (start + k) % albums.len());
        all.into_iter().find(|i| !lately(i))
    }

    /// Lines to sing again and the best recordings lie in it like things a
    /// crow has found.
    fn nest(&mut self, ui: &mut egui::Ui, r: Rect, lines: usize) -> Option<Shelved> {
        let t = th();
        let id = ui.id().with("nest");
        let resp = ui.interact(r, id, egui::Sense::click());
        let kind = egui::WidgetType::Button;
        resp.widget_info(|| egui::WidgetInfo::labeled(kind, true, "Nest"));
        let near = resp.hovered() || resp.has_focus();
        let p = ui.painter();
        let c = pos2(r.center().x, r.bottom());
        // Always the same twigs.
        let mut seed = 7_u32;
        let mut any = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as f32 / 65_536.0
        };
        let best = self.best.len().min(3);
        let shown = best + lines.min(7 - best);
        for k in 0..shown {
            let u = (k as f32 + 0.5) / shown as f32 * 2.0 - 1.0;
            let at = c + vec2(u * 30.0, -20.0 - 5.0 * (1.0 - u * u) - 3.0 * any());
            let c = if k < best { t.you } else { t.song };
            let ink = if near { shade(c, 0.25) } else { c };
            p.circle_filled(at, 6.5, shade(c, -0.35));
            p.circle_filled(at - vec2(0.5, 1.0), 5.5, ink);
            p.circle_filled(at - vec2(2.0, 2.8), 1.6, shade(ink, 0.6));
        }
        let wood = Color32::from(
            egui::ecolor::Rgba::from(t.beak) * 0.5 + egui::ecolor::Rgba::from(t.key) * 0.5,
        );
        for k in 0..64 {
            let deep = k as f32 / 64.0;
            // A bowl: wide at the rim, narrower below, round in front.
            let y = -29.0 + 21.0 * deep + 3.0 * any();
            let half = 48.0 - 22.0 * deep.powf(1.6);
            let from = -half + any() * half * 1.3;
            let to = (from + 22.0 + 26.0 * any()).min(half + 4.0 * any() * (1.0 - deep));
            let tilt = (any() - 0.5) * 5.0;
            let point = |x: f32| {
                let sag = 6.0 * (1.0 - (x / 50.0).powi(2));
                c + vec2(x, (y + sag + tilt * x / 50.0).min(-1.0))
            };
            let line: Vec<_> = (0..=6)
                .map(|i| point(from + (to - from) * i as f32 / 6.0))
                .collect();
            let ink = shade(wood, any() * 0.6 - 0.5);
            p.line(line, Stroke::new(1.2 + any(), ink));
        }
        let mut took = None;
        let open = ui.make_persistent_id("nest lines");
        if resp.clicked() {
            ui.memory_mut(|m| m.toggle_popup(open));
        }
        let close = egui::PopupCloseBehavior::CloseOnClick;
        egui::popup_below_widget(ui, open, &resp, close, |ui| {
            ui.set_width(330.0);
            let all = self.due_lines.iter().enumerate();
            for (i, d) in all.filter(|d| !d.1.text.is_empty()).take(10) {
                if widgets::row(ui, &d.text, &d.song.title, false).clicked() {
                    took = Some(Shelved::Line(i));
                }
            }
            if !self.best.is_empty() {
                ui.label(RichText::new("Best recordings").weak());
            }
            for (i, (song, score)) in self.best.iter().enumerate() {
                let score = format!("{score:.0}%");
                if widgets::row(ui, &song.title, &score, false).clicked() {
                    took = Some(Shelved::Best(i));
                }
            }
        });
        took
    }

    /// Draw him, `high` above his seat at most while he hops: `since` seconds
    /// after he began to.
    pub(super) fn crow_sits(&mut self, ui: &egui::Ui, seat: Rect, since: f64, high: f32) {
        let f = (since / 0.35) as f32;
        let up = if (0.0..1.0).contains(&f) {
            ui.ctx().request_repaint();
            (f * std::f32::consts::PI).sin() * high
        } else {
            0.0
        };
        if self.crow.is_none() {
            self.crow = crate::mascot::load(ui.ctx(), th());
        }
        if let Some(crow) = &self.crow {
            crate::mascot::sit(ui, seat.translate(vec2(0.0, -up)), crow);
        }
    }

    /// He jumps when clicked. `view` is what his box may take.
    fn crovious(&mut self, ui: &mut egui::Ui, seat: Rect, view: Rect) {
        let now = ui.input(|i| i.time);
        let r = ui.interact(seat, ui.id().with("crovious"), egui::Sense::click());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Crovious"));
        if r.clicked() {
            self.talk.poke();
            self.shelf.wall.jumped = Some(now);
            self.set.crovious_box = true;
        }
        let since = self.shelf.wall.jumped.map_or(9.0, |at| now - at);
        self.crow_sits(ui, seat, since, 16.0);
        if self.set.crovious_box && seat.left() - view.left() > 110.0 {
            self.bubble(ui, seat, view);
        }
    }

    /// What he says, with the tail of the box at his beak.
    fn bubble(&mut self, ui: &mut egui::Ui, seat: Rect, view: Rect) {
        let text = self.talk.line();
        let small = seat.left() - view.left() < 200.0;
        let font = FontId::proportional(if small { 12.5 } else { 14.0 });
        let room = (seat.left() - view.left() - 12.0).min(330.0);
        let g = ui
            .painter()
            .layout(text.into(), font, th().text, room - 58.0);
        let size = g.size() + vec2(58.0, 22.0);
        let mid = crate::mascot::beak(seat);
        let right = seat.left() - 8.0;
        let top = (mid - size.y * 0.5).max(view.top());
        let rect = Rect::from_min_size(pos2(right - size.x, top), size);
        let p = ui.painter();
        let fill = th().over(shade(th().panel, 0.07));
        p.rect_filled(rect, 12, fill);
        let tail = |x: f32, y: f32| pos2(rect.right() + x, mid + y);
        p.add(egui::Shape::convex_polygon(
            vec![tail(-1.0, -7.0), tail(8.0, 0.0), tail(-1.0, 7.0)],
            fill,
            Stroke::NONE,
        ));
        p.galley(rect.left_top() + vec2(14.0, 11.0), g, th().text);
        let x = Rect::from_center_size(rect.right_center() - vec2(22.0, 0.0), vec2(26.0, 22.0));
        let mut own = ui.new_child(egui::UiBuilder::new().max_rect(x));
        own.visuals_mut().button_frame = false;
        if own.put(x, Key::icon(Icon::Close, "Close")).clicked() {
            self.set.crovious_box = false;
        }
    }

    /// Filters and grouping, at the right of the library.
    pub(super) fn rail(&mut self, ui: &mut egui::Ui) {
        let before = (self.shelf.wall.sieve.clone(), self.shelf.wall.group);
        let (mut open, mut demo, mut folder) = (false, false, false);
        let foot = 116.0;
        let list = ui.available_height() - foot;
        let covers = self.shelf.view == library::View::Covers;
        egui::ScrollArea::vertical()
            .id_salt("rail")
            .max_height(list)
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let w = &mut self.shelf.wall;
                let name = |ui: &mut egui::Ui, text: &str| {
                    ui.add_space(8.0);
                    ui.label(RichText::new(text).small().weak());
                    ui.add_space(2.0);
                };
                ui.spacing_mut().item_spacing.y = 1.0;
                if covers {
                    name(ui, "Group by");
                    for (g, n) in [
                        (Group::Artist, "Artist"),
                        (Group::Genre, "Genre"),
                        (Group::Decade, "Decade"),
                    ] {
                        if choice(ui, n, "", w.group == g, None) {
                            w.group = g;
                        }
                    }
                }
                let Kinds {
                    genre,
                    decade,
                    format,
                } = &w.kinds;
                let s = &mut w.sieve;
                if !genre.is_empty() {
                    name(ui, "Genre");
                    for (g, n) in genre.iter().take(14) {
                        let on = s.genre.as_ref() == Some(g);
                        if choice(ui, g, &n.to_string(), on, Some(colour_of(g))) {
                            s.genre = (!on).then(|| g.clone());
                        }
                    }
                }
                if !decade.is_empty() {
                    name(ui, "Decade");
                    for (d, n) in decade {
                        let on = s.decade == Some(*d);
                        if choice(ui, &format!("{d}s"), &n.to_string(), on, None) {
                            s.decade = (!on).then_some(*d);
                        }
                    }
                }
                if format.len() > 1 || s.format.is_some() {
                    name(ui, "Format");
                    for (f, n) in format {
                        let on = s.format.as_ref() == Some(f);
                        if choice(ui, f, &n.to_string(), on, None) {
                            s.format = (!on).then(|| f.clone());
                        }
                    }
                }
                if s.any() {
                    ui.add_space(8.0);
                    if ui.key("Clear filters").clicked() {
                        *s = Sieve::default();
                    }
                }
            });
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.add_enabled_ui(!self.playing.opening(), |ui| {
            let size = vec2(ui.available_width(), 32.0);
            let main = Key::new("Open file").fill(th().song).min_size(size);
            open = ui.add(main).clicked();
            folder = ui.add(Key::new("Add folder").min_size(size)).clicked();
            demo = ui.add(Key::new("Demo song").min_size(size)).clicked();
        });
        if before != (self.shelf.wall.sieve.clone(), self.shelf.wall.group) {
            self.search_again();
        }
        if open {
            self.open_song_dialog();
        }
        if folder {
            self.add_folder();
        }
        if demo {
            self.open_demo();
        }
        if (open || demo) && self.playing.opening() && self.tab == Tab::Library {
            self.go_to(Tab::Player);
        }
    }
}

/// The card before a group, with its name running up it.
fn divider(
    ui: &mut egui::Ui,
    id: egui::Id,
    r: Rect,
    (name, leads, title): (&str, bool, bool),
    color: Color32,
) -> bool {
    let t = th();
    let sense = match leads {
        true => egui::Sense::click(),
        false => egui::Sense::hover(),
    };
    let resp = ui.interact(r, id, sense);
    if leads {
        let kind = egui::WidgetType::Button;
        resp.widget_info(|| egui::WidgetInfo::labeled(kind, true, name));
    }
    let near = leads && (resp.hovered() || resp.has_focus());
    let p = ui.painter();
    if title {
        looks::title_strip(p, r, name, color, near);
        return resp.clicked();
    }
    let ink = if t.simple {
        p.rect_filled(r, 8, if near { t.key } else { shade(t.panel, 0.04) });
        let tab = Rect::from_min_size(r.min, vec2(r.width(), 4.0));
        p.rect_filled(tab, 1.0, color);
        if near {
            t.lit
        } else {
            t.text
        }
    } else {
        // The back of a box of records, in cloth of the artist's colour.
        for k in 1..=3 {
            let low = r.translate(vec2(1.0, 1.0) * k as f32);
            p.rect_filled(low, 2.0, Color32::from_black_alpha(55));
        }
        let cloth = shade(color, if near { -0.05 } else { -0.22 });
        parts::spine(p, r, parts::over(cloth, 0.78));
        // The name is printed on it in the paler colour of its bands.
        shade(color, 0.78)
    };
    let font = FontId::proportional(16.0);
    let mut job = egui::text::LayoutJob::simple_singleline(name.into(), font, ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(r.height() - 58.0);
    let g = p.layout_job(job);
    let at = pos2(r.center().x - g.size().y * 0.5, r.bottom() - 28.0);
    if !t.simple {
        // Pressed into the cloth.
        let dark = Color32::from_black_alpha(130);
        let low = egui::epaint::TextShape::new(at + vec2(-1.0, -1.0), g.clone(), dark);
        let low = low.with_override_text_color(dark);
        p.add(low.with_angle(-std::f32::consts::FRAC_PI_2));
    }
    let text = egui::epaint::TextShape::new(at, g, ink);
    p.add(text.with_angle(-std::f32::consts::FRAC_PI_2));
    resp.clicked()
}

/// A row of the rail: a lamp, a name and a number.
pub(super) fn choice(
    ui: &mut egui::Ui,
    name: &str,
    n: &str,
    on: bool,
    color: Option<Color32>,
) -> bool {
    let t = th();
    let size = vec2(ui.available_width(), 22.0);
    let (r, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let kind = egui::WidgetType::SelectableLabel;
    resp.widget_info(|| egui::WidgetInfo::selected(kind, true, on, name));
    let p = ui.painter().with_clip_rect(r);
    if on || resp.hovered() || resp.has_focus() {
        let by = if on { 0.16 } else { 0.07 };
        p.rect_filled(r, t.corner.min(6), t.lit.gamma_multiply(by));
    }
    if on {
        let bar = r.shrink2(vec2(0.0, 4.0)).with_max_x(r.left() + 2.0);
        p.rect_filled(bar, 1.0, color.unwrap_or(t.song));
    }
    let left = r.left() + if color.is_some() { 22.0 } else { 12.0 };
    if let Some(c) = color {
        p.circle_filled(r.left_center() + vec2(13.0, 0.0), 2.5, c);
    }
    let ink = if on { t.lit } else { t.text };
    let small = FontId::proportional(13.0);
    let mut job = egui::text::LayoutJob::simple_singleline(name.into(), small, ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(r.width() - 60.0);
    let g = p.layout_job(job);
    p.galley(pos2(left, r.center().y - g.size().y * 0.5), g, ink);
    let right = r.right_center() - vec2(6.0, 0.0);
    p.text(
        right,
        Align2::RIGHT_CENTER,
        n,
        FontId::proportional(11.0),
        t.weak,
    );
    resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missed_line_lies_in_the_nest() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = crate::look::Look::new();
        look.run(&format!("open:{};wait:0.2", demo.display()));
        assert!(!look.shows("Nest"));
        {
            let state = look.app.state();
            let app = state.app();
            let id = app.song.as_ref().unwrap().id.unwrap();
            let st = app.store.as_ref().unwrap();
            st.record_line_result(id, 1, 20.0, 0).unwrap();
            let voice = corvio_core::practice::keep::Kept {
                file: "a.wav".into(),
                start: 0.0,
                end: 9.0,
                speed: 1.0,
                key: 0,
                shift: 0.0,
                delay: 0.0,
                part: Default::default(),
                name: "Lead".into(),
                volume: 1.0,
                mute: false,
                score: Some(87.0),
            };
            st.set_voices(id, &[voice], &[], &[]).unwrap();
        }
        look.run("click:Player;click:Library;wait:0.2;click:Nest;wait:0.2;shot:nest;click:Slowly line by line;wait:0.2");
        let state = look.app.state();
        let app = state.app();
        assert!(app.tab == Tab::Practice && app.way == Way::Learn);
        assert_eq!(app.selected, Some(1));
        drop(app);
        // The setting that hides him leaves the nest.
        state.app().set.crovious = false;
        look.run("click:Library;wait:0.2");
        assert!(!look.shows("Crovious"));
        look.run("click:Nest;wait:0.2;click:Line by Line;wait:0.2");
        let state = look.app.state();
        let app = state.app();
        assert!(app.tab == Tab::Practice && app.way == Way::Along);
    }

    #[test]
    fn the_last_song_can_be_learned_from_the_shelf() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = crate::look::Look::new();
        look.run(&format!("open:{};click:Library;wait:0.3", demo.display()));
        // One in the bar at the top, one on the shelf below it.
        let keys = look.names(|n| n == "Learn");
        let shelf = keys.iter().find(|k| k.1.y > 44.0).expect("no key").1;
        look.run(&format!("tap:{},{};wait:0.2", shelf.x, shelf.y));
        let state = look.app.state();
        let app = state.app();
        assert!(app.tab == Tab::Practice && app.way == Way::Learn);
        assert!(app.song.is_some() && !app.playing.opening());
    }

    #[test]
    fn what_is_pinned_stands_on_the_shelf() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let mut look = crate::look::Look::new();
        look.run(&format!("music:{};click:Library;wait:0.3", demo.display()));
        let name = look.app.state().app().shelf.albums[0].name.clone();
        look.run(&format!("right:{name};wait:0.1;click:Pin;wait:0.2"));
        let kept = look.app.state().app().set.pins.clone();
        assert!(kept.starts_with("song ") && kept.lines().count() == 1);
        assert!(!look.names(|n| n.starts_with("Pinned: ")).is_empty());
        look.app.state().app().set.pins += "\nsong C:/gone.mp3";
        look.run(&format!("right:{name};wait:0.1;click:Unpin;wait:0.2"));
        assert_eq!(look.app.state().app().set.pins, "song C:/gone.mp3");
        assert!(look.names(|n| n.starts_with("Pinned: ")).is_empty());
    }

    #[test]
    fn rows_are_full_and_no_divider_ends_one() {
        for width in [420.0, 806.0, 1172.0, 1900.0] {
            let heads: Vec<bool> = (0..70).map(|i| i % 9 == 0 || i % 13 == 0).collect();
            let all = rows(&heads, width);
            assert_eq!(all.len(), heads.len());
            for (i, r) in all.iter().enumerate() {
                assert!(r.right() <= width + 0.5, "{width}: {i} sticks out");
                assert!(heads[i] || (r.width() - r.height()).abs() < 0.1);
                let Some(next) = all.get(i + 1) else { continue };
                if next.left() < r.left() {
                    assert!(!heads[i], "{width}: divider {i} ends a row");
                    assert!(r.right() > width * 0.75, "{width}: a gap after {i}");
                }
                for later in &all[i + 1..all.len().min(i + 12)] {
                    let named = r.with_max_y(r.bottom() + NAME);
                    assert!(!later.intersects(named), "{width}: {i} is covered");
                }
            }
            let large = all.iter().filter(|r| r.height() > 170.0).count();
            let small = all.len() - large;
            assert!(width < 800.0 || large > 5 && small > 5);
        }
        assert!(rows(&[], 800.0).is_empty());
    }
}
