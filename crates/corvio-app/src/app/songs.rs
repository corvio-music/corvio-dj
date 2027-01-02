//! The songs below the decks: where they come from at the left, the list, and
//! what is played next at the right.

use super::*;

const TALL: f32 = 26.0;

#[derive(Clone, PartialEq, Default)]
pub(super) enum Place {
    #[default]
    All,
    /// What goes with the song that plays, in tempo and key.
    Fits,
    /// Sings the same words as the song that plays.
    Same,
    /// What sounded since the start, in that order.
    Played,
    List(i64),
    Folder(PathBuf),
}

#[derive(Clone, Copy, PartialEq)]
enum By {
    Title,
    Artist,
    Tempo,
    Key,
    Time,
}

/// A folder with songs in it or below it.
pub(in crate::app) struct Dir {
    path: PathBuf,
    depth: usize,
    kids: bool,
}

struct Waiting {
    path: PathBuf,
    title: String,
    artist: String,
    secs: f64,
}

#[derive(Default)]
pub(in crate::app) struct Songs {
    pub(super) place: Place,
    /// A column, and whether from its end. Without one, as the place has them.
    sort: Option<(By, bool)>,
    /// What is shown, as places in the index.
    pub(super) list: Vec<usize>,
    /// Tempo and key the list was made for.
    made_for: String,
    /// The list has to be made again.
    pub(in crate::app) stale: bool,
    pub(in crate::app) dirs: Vec<Dir>,
    open: HashSet<PathBuf>,
    next: Vec<Waiting>,
    /// `next` was read from the last time.
    read: bool,
    history: Vec<PathBuf>,
    /// Name of a new playlist while it is typed.
    name: String,
}

/// Tempo, key and deck of the song others have to go with.
pub(super) type Lead = (f64, String, usize);

/// Whether tempo and key go with it. Half and twice the tempo do too.
fn goes(lead: &Lead, bpm: f64, key: &str) -> (bool, bool) {
    let near = [0.5, 1.0, 2.0].map(|m| (bpm * m / lead.0 - 1.0).abs() < 0.06);
    (near.contains(&true), fits_key(&lead.1, key))
}

/// The folders between the songs and the folders of the library.
fn dirs<'a>(songs: impl Iterator<Item = &'a str>, roots: &[String]) -> Vec<Dir> {
    let mut all = std::collections::BTreeSet::new();
    for song in songs {
        let up = Path::new(song).ancestors().skip(1);
        for d in up.take_while(|d| roots.iter().any(|r| d.starts_with(r))) {
            if !all.insert(d.to_path_buf()) {
                break;
            }
        }
    }
    let depth = |d: &PathBuf| d.ancestors().skip(1).filter(|a| all.contains(*a)).count();
    let depths: Vec<usize> = all.iter().map(depth).collect();
    let deeper = |k: usize| depths.get(k + 1).is_some_and(|d| *d > depths[k]);
    let kids: Vec<bool> = (0..all.len()).map(deeper).collect();
    let both = depths.into_iter().zip(kids);
    let one = |(path, (depth, kids))| Dir { path, depth, kids };
    all.into_iter().zip(both).map(one).collect()
}

/// A line at the left: a place songs come from. Gives also whether its arrow
/// was clicked.
fn place_row(
    ui: &mut egui::Ui,
    name: &str,
    depth: usize,
    open: Option<bool>,
    on: bool,
) -> (egui::Response, bool) {
    let t = th();
    let size = vec2(ui.available_width(), 22.0);
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let kind = egui::WidgetType::SelectableLabel;
    resp.widget_info(|| egui::WidgetInfo::selected(kind, true, on, name));
    widgets::row_back(ui, r, 0, on, resp.hovered() || resp.has_focus());
    if resp.dnd_hover_payload::<PathBuf>().is_some() {
        let inside = egui::StrokeKind::Inside;
        ui.painter()
            .rect_stroke(r, 3, Stroke::new(1.5, t.lit), inside);
    }
    let x = r.left() + 6.0 + 12.0 * depth.min(6) as f32;
    if let Some(open) = open {
        let c = pos2(x + 4.0, r.center().y);
        let shape = match open {
            true => [vec2(-4.0, -2.0), vec2(4.0, -2.0), vec2(0.0, 3.0)],
            false => [vec2(-2.0, -4.0), vec2(3.0, 0.0), vec2(-2.0, 4.0)],
        };
        let points = shape.map(|v| c + v).to_vec();
        let arrow = egui::Shape::convex_polygon(points, t.weak, Stroke::NONE);
        ui.painter().add(arrow);
    }
    let at = pos2(x + 14.0, r.center().y - 9.0);
    let ink = if on { t.lit } else { t.text };
    wall::one_line(ui.painter(), at, r.right() - at.x - 4.0, name, 13.0, ink);
    let arrow = |p: egui::Pos2| open.is_some() && p.x < x + 14.0;
    let hit = resp.clicked() && resp.interact_pointer_pos().is_some_and(arrow);
    (resp, hit)
}

/// The song under the mouse while it is pulled.
fn pulled(ui: &egui::Ui, resp: &egui::Response, path: &Path, title: &str) {
    resp.dnd_set_drag_payload(path.to_path_buf());
    if let (true, Some(at)) = (resp.dragged(), resp.interact_pointer_pos()) {
        let top = egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("held"));
        let p = ui.ctx().layer_painter(top);
        wall::one_line(&p, at + vec2(14.0, 6.0), 260.0, title, 13.0, th().lit);
    }
}

fn short(key: &str) -> String {
    key.replace(" major", "").replace(" minor", "m")
}

impl App {
    pub(in crate::app) fn dj_pick(&mut self, by: i32) {
        let last = self.dj.songs.list.len().saturating_sub(1);
        self.dj.pick = self.dj.pick.saturating_add_signed(by as isize).min(last);
        self.dj.picked = true;
    }

    pub(in crate::app) fn dj_load_picked(&mut self, i: usize) {
        if let Some(n) = self.dj.songs.list.get(self.dj.pick) {
            let path = PathBuf::from(&self.index.tracks[*n].path);
            self.dj_load(i, path);
        }
    }

    pub(super) fn note_played(&mut self, path: PathBuf) {
        self.dj.played.insert(path.clone());
        let s = &mut self.dj.songs;
        if s.history.last() != Some(&path) {
            s.history.push(path);
            s.stale |= s.place == Place::Played;
        }
    }

    /// What Automatic plays after this song: the first of Next, or the next of
    /// the list that did not sound yet.
    pub(super) fn after(&self, now: &Path) -> Option<PathBuf> {
        let s = &self.dj.songs;
        if let Some(w) = s.next.first() {
            return Some(w.path.clone());
        }
        let path = |n: &usize| Path::new(&self.index.tracks[*n].path);
        let from = s.list.iter().position(|n| path(n) == now);
        let from = from.map_or(0, |k| k + 1);
        let round = || s.list.iter().cycle().skip(from).take(s.list.len());
        let new = round().find(|n| !self.dj.played.contains(path(n)));
        new.or_else(|| round().next()).map(|n| path(n).into())
    }

    /// Put a song into Next before the one at `at`, or move it there.
    pub(in crate::app) fn next_put(&mut self, path: PathBuf, mut at: usize) {
        self.next_read();
        let next = &mut self.dj.songs.next;
        let w = match next.iter().position(|w| w.path == path) {
            Some(k) => {
                at -= (k < at && at != usize::MAX) as usize;
                next.remove(k)
            }
            None => self.waiting(path),
        };
        let next = &mut self.dj.songs.next;
        next.insert(at.min(next.len()), w);
        self.next_keep();
    }

    /// It is on a deck now.
    pub(super) fn next_drop(&mut self, path: &Path) {
        self.next_read();
        self.dj.songs.next.retain(|w| w.path != path);
        self.next_keep();
    }

    fn waiting(&self, path: PathBuf) -> Waiting {
        let known = self
            .index
            .tracks
            .iter()
            .find(|t| Path::new(&t.path) == path);
        let (artist, title, secs) = match known {
            Some(t) => (t.artist.clone(), t.title.clone(), t.duration),
            None => {
                let (artist, title) = guess_from_filename(&path);
                (artist, title, 0.0)
            }
        };
        Waiting {
            path,
            title,
            artist,
            secs,
        }
    }

    fn next_read(&mut self) {
        if std::mem::replace(&mut self.dj.songs.read, true) {
            return;
        }
        let kept = self
            .store
            .as_ref()
            .and_then(|st| st.setting("dj_next").ok());
        for path in kept.flatten().iter().flat_map(|t| t.lines()) {
            let w = self.waiting(path.into());
            self.dj.songs.next.push(w);
        }
    }

    fn next_keep(&self) {
        let paths = self.dj.songs.next.iter().map(|w| w.path.to_string_lossy());
        if let Some(st) = &self.store {
            let _ = st.set_setting("dj_next", &paths.collect::<Vec<_>>().join("\n"));
        }
    }

    /// The deck others have to go with: one that plays, or one with a song.
    pub(super) fn lead_deck(&self) -> Option<usize> {
        let there = |i: &usize| self.dj.decks[*i].disc.is_some();
        let i = (0..DECKS).find(|i| self.deck_plays(*i));
        i.or_else(|| (0..DECKS).find(there))
    }

    pub(super) fn lead(&self) -> Option<Lead> {
        let i = self.lead_deck()?;
        let d = self.dj.decks[i].disc.as_ref()?;
        let tempo = self.desk()?.status.decks[i].tempo();
        Some((d.grid?.bpm() * tempo, d.key.clone(), i))
    }

    pub(super) fn make_list(&mut self, lead: Option<&Lead>) {
        let made_for = match (&self.dj.songs.place, lead) {
            (Place::Fits, Some((bpm, key, _))) => format!("{bpm:.0} {key}"),
            (Place::Same, _) => {
                let d = self
                    .lead_deck()
                    .and_then(|i| self.dj.decks[i].disc.as_ref());
                d.map_or(String::new(), |d| d.path.to_string_lossy().into())
            }
            _ => String::new(),
        };
        if !std::mem::take(&mut self.dj.songs.stale) && made_for == self.dj.songs.made_for {
            return;
        }
        self.dj.songs.made_for = made_for;
        let picked = self.dj.songs.list.get(self.dj.pick).copied();
        let same = match self.dj.songs.place {
            Place::Same => self.same_paths(self.lead_deck()),
            _ => Vec::new(),
        };
        let tracks = &self.index.tracks;
        let in_order = |paths: &mut dyn Iterator<Item = String>| -> Vec<usize> {
            let found = self.found.iter().map(|n| (tracks[*n].path.as_str(), *n));
            let found: HashMap<&str, usize> = found.collect();
            paths
                .filter_map(|p| found.get(p.as_str()).copied())
                .collect()
        };
        let mut list = match &self.dj.songs.place {
            Place::All => self.found.clone(),
            Place::Fits => {
                let all = self.found.clone();
                let fits = |n: &usize| {
                    let path = self.index.tracks[*n].path.clone();
                    let known = lead.zip(self.known(&path));
                    known.is_some_and(|(l, (bpm, key))| goes(l, bpm, &key) == (true, true))
                };
                all.into_iter().filter(fits).collect()
            }
            Place::Same => in_order(&mut same.into_iter()),
            Place::Played => {
                let paths = self.dj.songs.history.iter();
                in_order(&mut paths.map(|p| p.to_string_lossy().into_owned()))
            }
            Place::List(id) => {
                let st = self.store.as_ref();
                let paths = st.and_then(|st| st.playlist(*id).ok());
                in_order(&mut paths.unwrap_or_default().into_iter())
            }
            Place::Folder(f) => {
                let inside = |n: &&usize| Path::new(&tracks[**n].path).starts_with(f);
                self.found.iter().filter(inside).copied().collect()
            }
        };
        if let Some((by, back)) = self.dj.songs.sort {
            // Songs nobody looked at yet go last, both ways.
            let key = |n: &usize| {
                let song = &self.index.tracks[*n];
                let (title, artist, secs) = (
                    song.title.to_lowercase(),
                    song.artist.to_lowercase(),
                    song.duration,
                );
                let path = song.path.clone();
                let hundredths = |x: f64| (x * 100.0) as i64;
                match by {
                    By::Title => (false, 0, title),
                    By::Artist => (artist.is_empty(), 0, artist),
                    By::Time => (false, hundredths(secs), title),
                    By::Tempo => match self.known(&path) {
                        Some((bpm, _)) => (false, hundredths(bpm), title),
                        None => (true, 0, title),
                    },
                    By::Key => match self.known(&path).and_then(|k| circle(&k.1)) {
                        Some((n, minor)) => (false, 2 * n as i64 + minor as i64, title),
                        None => (true, 0, title),
                    },
                }
            };
            let mut keyed: Vec<_> = list.iter().map(key).zip(list.iter().copied()).collect();
            keyed.sort_by(|((x, a, b), _), ((y, c, d), _)| {
                let o = (a, b).cmp(&(c, d));
                x.cmp(y).then(if back { o.reverse() } else { o })
            });
            list = keyed.into_iter().map(|k| k.1).collect();
        }
        let again = picked.and_then(|n| list.iter().position(|m| *m == n));
        self.dj.pick = again.unwrap_or(0);
        self.dj.songs.list = list;
    }

    /// `with_next`: the songs that wait stand at the right.
    pub(super) fn dj_songs(&mut self, ui: &mut egui::Ui, r: Rect, with_next: bool) {
        const GAP: f32 = 6.0;
        let (left, right) = match r.width() > 1000.0 {
            true => (180.0, 250.0),
            false => (140.0, 170.0),
        };
        let t = th();
        let from = r.with_max_x(r.left() + left);
        let next = r.with_min_x(r.right() - right);
        let mut mid = r.with_min_x(from.right() + GAP);
        if with_next {
            mid.max.x = next.left() - GAP;
        }
        for r in [from, mid, next].into_iter().take(2 + with_next as usize) {
            ui.painter()
                .rect_filled(r, t.corner.min(6), t.over(t.panel));
        }
        let lead = self.lead();
        let place = self.dj.songs.place.clone();
        let mut own = boxed(ui, from.shrink(4.0), "from", false);
        self.songs_from(&mut own);
        self.dj.songs.stale |= self.dj.songs.place != place;
        self.make_list(lead.as_ref());
        let mut own = boxed(ui, mid.shrink2(vec2(8.0, 4.0)), "songs", false);
        self.songs_list(&mut own, lead);
        if with_next {
            self.songs_next(ui, next);
        }
    }

    /// All songs, playlists and folders.
    fn songs_from(&mut self, ui: &mut egui::Ui) {
        if self.dj.songs.dirs.is_empty() && !self.index.tracks.is_empty() {
            let roots = self.store.as_ref().and_then(|st| st.folders().ok());
            let songs = self.index.tracks.iter().map(|t| t.path.as_str());
            let all = dirs(songs, &roots.unwrap_or_default());
            let top = all.iter().filter(|d| d.depth == 0);
            self.dj.songs.open.extend(top.map(|d| d.path.clone()));
            self.dj.songs.dirs = all;
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        let area = egui::ScrollArea::vertical().auto_shrink([false; 2]);
        area.show(ui, |ui| {
            let head = |ui: &mut egui::Ui, name: &str| {
                let (r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
                let at = pos2(r.left() + 6.0, r.bottom() - 3.0);
                text(ui.painter(), at, Align2::LEFT_BOTTOM, name, 11.0, th().weak);
                r
            };
            let mut to = None;
            for (place, name, tip) in [
                (Place::All, "All songs", ""),
                (
                    Place::Fits,
                    "Fits",
                    "Goes with the deck that plays, in tempo and key",
                ),
                (
                    Place::Same,
                    "Same words",
                    "Sings words of the deck that plays, and starts on them",
                ),
                (Place::Played, "Played", "Since Corvio DJ was started"),
            ] {
                let (mut r, _) = place_row(ui, name, 0, None, self.dj.songs.place == place);
                if !tip.is_empty() {
                    r = r.on_hover_text(tip);
                }
                if r.clicked() {
                    to = Some(place);
                }
            }
            let r = head(ui, "Playlists");
            let mut own = boxed(ui, r.with_min_x(r.right() - 26.0), "new list", true);
            let mut made = false;
            let menu = own.menu_button("+", |ui| {
                let field = egui::TextEdit::singleline(&mut self.dj.songs.name);
                let f = ui.add(field.hint_text("Name").desired_width(150.0));
                let enter = f.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if !enter {
                    f.request_focus();
                }
                made = ui.key("Add").clicked() || enter;
                if made {
                    ui.close_menu();
                }
            });
            menu.response.on_hover_text("New playlist");
            let mut add = None;
            for (id, name) in &self.shelf.playlists {
                let place = Place::List(*id);
                let (r, _) = place_row(ui, name, 0, None, self.dj.songs.place == place);
                if let Some(song) = r.dnd_release_payload::<PathBuf>() {
                    add = Some((*id, song.to_string_lossy().into_owned()));
                }
                if r.clicked() {
                    to = Some(place);
                }
            }
            if let (Some((id, song)), Some(st)) = (add, &self.store) {
                let mut all = st.playlist(id).unwrap_or_default();
                all.push(song);
                let _ = st.set_playlist(id, &all);
                self.dj.songs.stale = true;
            }
            if made && !self.dj.songs.name.trim().is_empty() {
                let name = std::mem::take(&mut self.dj.songs.name);
                to = self.list_of(name.trim(), &[]).or(to);
            }
            if !self.dj.songs.dirs.is_empty() {
                head(ui, "Folders");
            }
            let s = &mut self.dj.songs;
            let mut shut: Option<&Path> = None;
            for d in &s.dirs {
                if shut.is_some_and(|f| d.path.starts_with(f)) {
                    continue;
                }
                let open = s.open.contains(&d.path);
                shut = (!open).then_some(&d.path);
                let name = d.path.file_name().unwrap_or(d.path.as_os_str());
                let on = matches!(&s.place, Place::Folder(f) if *f == d.path);
                let arrow = d.kids.then_some(open);
                let (r, hit) = place_row(ui, &name.to_string_lossy(), d.depth, arrow, on);
                if hit || r.double_clicked() {
                    if !s.open.remove(&d.path) {
                        s.open.insert(d.path.clone());
                    }
                } else if r.clicked() {
                    to = Some(Place::Folder(d.path.clone()));
                }
            }
            if let Some(to) = to {
                s.place = to;
            }
        });
    }

    /// Make a playlist of these songs; gives the place where it is.
    fn list_of(&mut self, name: &str, songs: &[String]) -> Option<Place> {
        let st = self.store.as_ref()?;
        let id = st.add_playlist(name).ok()?;
        let _ = st.set_playlist(id, songs);
        self.shelf.playlists = st.playlists().unwrap_or_default();
        Some(Place::List(id))
    }

    fn songs_list(&mut self, ui: &mut egui::Ui, lead: Option<Lead>) {
        let t = th();
        let mut again = false;
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut self.search).hint_text("Search");
            again = ui.add(field.desired_width(190.0)).changed();
            let n = self.dj.songs.list.len();
            ui.label(RichText::new(format!("{n} songs")).weak().size(12.0));
            ui.spacing_mut().button_padding.x = 10.0;
            ui.add_space(8.0);
            let same = self.dj.songs.place == Place::Same;
            if same {
                self.same_keys(ui);
            }
            match &self.dj.finding {
                _ if same => {}
                Some(f) => {
                    let name = format!("Stop: {} of {}", f.done, f.all);
                    if ui.key(name).clicked() {
                        self.dj.finding = None;
                        self.dj.songs.stale = true;
                    }
                }
                None => {
                    let r = ui.key("Find tempo and key");
                    if r.on_hover_text("Of every song in this list").clicked() {
                        self.find_tempos();
                    }
                }
            }
            let played = self.dj.songs.place == Place::Played && n > 0;
            if played && ui.key("Save as playlist").clicked() {
                let day = self.store.as_ref().and_then(|st| st.local_date());
                let songs = self.dj.songs.history.iter();
                let songs: Vec<String> = songs.map(|p| p.to_string_lossy().into()).collect();
                let name = format!("Set {}", day.unwrap_or_default());
                if let Some(to) = self.list_of(name.trim(), &songs) {
                    self.dj.songs.place = to;
                    self.dj.songs.stale = true;
                }
            }
        });
        if again {
            self.search_again();
        }
        let wide = ui.available_width() - 14.0;
        // Name, artist, tempo, key, time, and the two keys at the end.
        let ends = 70.0;
        let rest = wide - ends - 150.0;
        let cols = [
            0.0,
            rest * 0.56,
            rest,
            rest + 50.0,
            rest + 100.0,
            wide - ends,
        ];
        ui.spacing_mut().item_spacing.y = 0.0;
        let (head, _) = ui.allocate_exact_size(vec2(wide, 20.0), Sense::hover());
        for (k, (by, name)) in [
            (By::Title, "Title"),
            (By::Artist, "Artist"),
            (By::Tempo, "BPM"),
            (By::Key, "Key"),
            (By::Time, "Time"),
        ]
        .into_iter()
        .enumerate()
        {
            let same = k == 1 && self.dj.songs.place == Place::Same;
            let name = if same { "Shares" } else { name };
            let r = Rect::from_x_y_ranges(
                head.left() + cols[k]..=head.left() + cols[k + 1],
                head.y_range(),
            );
            let resp = ui.interact(r, ui.id().with(("by", k)), Sense::click());
            let sort = self.dj.songs.sort.filter(|s| s.0 == by).map(|s| s.1);
            let kind = egui::WidgetType::Button;
            resp.widget_info(|| egui::WidgetInfo::selected(kind, true, sort.is_some(), name));
            let ink = if sort.is_some() || resp.hovered() {
                t.text
            } else {
                t.weak
            };
            let at = pos2(r.left() + 8.0, r.center().y);
            let end = text(ui.painter(), at, Align2::LEFT_CENTER, name, 11.0, ink).right();
            if let Some(back) = sort {
                let d = if back { 2.5 } else { -2.5 };
                let c = pos2(end + 8.0, r.center().y);
                let points = vec![c + vec2(-3.5, -d), c + vec2(3.5, -d), c + vec2(0.0, d)];
                let arrow = egui::Shape::convex_polygon(points, ink, Stroke::NONE);
                ui.painter().add(arrow);
            }
            if resp.clicked() {
                // Up, down, and then as the place has them.
                self.dj.songs.sort = match sort {
                    None => Some((by, false)),
                    Some(false) => Some((by, true)),
                    Some(true) => None,
                };
                self.dj.songs.stale = true;
            }
        }
        let (mut load, mut out, mut keep) = (None, None, None);
        let mut area = egui::ScrollArea::vertical().auto_shrink([false; 2]);
        if std::mem::take(&mut self.dj.picked) {
            let to = self.dj.pick as f32 * TALL - ui.available_height() * 0.5;
            area = area.vertical_scroll_offset(to.max(0.0));
        }
        area.show_rows(ui, TALL, self.dj.songs.list.len(), |ui, rows| {
            for k in rows {
                let n = self.dj.songs.list[k];
                let path = self.index.tracks[n].path.clone();
                let known = self.known(&path);
                let (row, resp) = ui.allocate_exact_size(vec2(wide, TALL), Sense::click_and_drag());
                let on = (0..DECKS).find(|i| {
                    let d = self.dj.decks[*i].disc.as_ref();
                    d.is_some_and(|d| d.path.as_os_str() == path.as_str())
                });
                widgets::row_back(ui, row, k, on.is_some(), resp.hovered());
                if k == self.dj.pick {
                    let edge = row.with_max_x(row.left() + 3.0);
                    ui.painter().rect_filled(edge, 0.0, t.lit);
                }
                if resp.clicked() {
                    self.dj.pick = k;
                }
                resp.context_menu(|ui| {
                    if let Some(to) = self.track_menu(ui, &[n]) {
                        keep = Some((to, n));
                    }
                    let list = matches!(self.dj.songs.place, Place::List(_));
                    if list && ui.button("Remove from playlist").clicked() {
                        out = Some(path.clone());
                        ui.close_menu();
                    }
                });
                let song = &self.index.tracks[n];
                pulled(ui, &resp, Path::new(&path), &song.title);
                let kind = egui::WidgetType::SelectableLabel;
                let is = on.is_some();
                resp.widget_info(|| egui::WidgetInfo::selected(kind, true, is, &song.title));
                let p = ui.painter();
                let y = row.center().y;
                let line = |c: usize, s: &str, ink| {
                    let at = pos2(row.left() + 8.0 + cols[c], y - 9.0);
                    wall::one_line(p, at, cols[c + 1] - cols[c] - 12.0, s, 13.0, ink);
                };
                let was = self.dj.played.contains(Path::new(&path));
                let ink = on.map_or(if was { t.weak } else { t.text }, colour);
                line(0, &song.title, ink);
                let same = self.dj.songs.place == Place::Same;
                let same = self.same_as(Path::new(&path)).filter(|_| same);
                match same.zip(self.lead_deck()) {
                    Some((s, lead)) => {
                        let at = self.same_at(lead, s).map(widgets::fmt_clock);
                        let words = format!("{}  {}", at.unwrap_or_default(), s.words);
                        line(1, &words, colour(lead));
                    }
                    None => line(1, &song.artist, t.weak),
                }
                if let Some((bpm, key)) = known {
                    let (a, b) = lead.as_ref().map_or((false, false), |l| goes(l, bpm, &key));
                    let ink = |yes: bool| match &lead {
                        Some(l) if yes => colour(l.2),
                        _ => t.weak,
                    };
                    line(2, &format!("{bpm:.0}"), ink(a));
                    line(3, &short(&key), ink(b));
                }
                line(4, &widgets::fmt_clock(song.duration), t.weak);
                let mut own = boxed(ui, row.with_min_x(row.right() - ends), ("to", k), true);
                own.spacing_mut().interact_size.y = 20.0;
                for (i, name) in NAMES.into_iter().enumerate() {
                    let key = Key::new(name).text(12.0).ink(colour(i));
                    let r = own.add(key.min_size(vec2(30.0, 20.0)));
                    if r.on_hover_text(format!("Load on deck {name}")).clicked() {
                        load = Some((i, path.clone()));
                    }
                }
                if resp.double_clicked() {
                    load = Some((self.free_deck(), path));
                }
            }
        });
        if let Some((i, path)) = load {
            self.load_from_list(i, PathBuf::from(path));
        }
        if let Some((to, n)) = keep {
            self.keep(to, &[n]);
        }
        if let (Some(path), Place::List(id), Some(st)) = (out, &self.dj.songs.place, &self.store) {
            let mut all = st.playlist(*id).unwrap_or_default();
            all.retain(|p| *p != path);
            let _ = st.set_playlist(*id, &all);
            self.dj.songs.stale = true;
        }
    }

    fn load_from_list(&mut self, i: usize, path: PathBuf) {
        let same = self.dj.songs.place == Place::Same;
        let lead = self.lead_deck().filter(|_| same);
        self.dj_load_same(i, path, lead);
    }

    /// The same list for fingers: two lines a song, and a large key for each
    /// deck. It is pulled up and down anywhere.
    pub(super) fn touch_list(&mut self, ui: &mut egui::Ui, lead: Option<Lead>, tall: f32) {
        let t = th();
        ui.spacing_mut().item_spacing.y = 4.0;
        let wide = ui.available_width() - 10.0;
        let mut load = None;
        let area = egui::ScrollArea::vertical().auto_shrink([false; 2]);
        area.show_rows(ui, tall, self.dj.songs.list.len(), |ui, rows| {
            for k in rows {
                let n = self.dj.songs.list[k];
                let path = PathBuf::from(&self.index.tracks[n].path);
                let known = self.known(&path.to_string_lossy());
                let (row, resp) = ui.allocate_exact_size(vec2(wide, tall), Sense::hover());
                let song = &self.index.tracks[n];
                let on = (0..DECKS).find(|i| {
                    let d = self.dj.decks[*i].disc.as_ref();
                    d.is_some_and(|d| d.path == path)
                });
                let (kind, is) = (egui::WidgetType::SelectableLabel, on.is_some());
                resp.widget_info(|| egui::WidgetInfo::selected(kind, true, is, &song.title));
                widgets::row_back(ui, row, k, is, false);
                let keys = row.with_min_x(row.right() - 2.0 * 60.0 - 4.0);
                let p = ui.painter();
                let (x, y) = (row.left() + 8.0, row.top() + 4.0);
                let end = keys.left() - 190.0;
                let was = self.dj.played.contains(&path);
                let ink = on.map_or(if was { t.weak } else { t.text }, colour);
                wall::one_line(p, pos2(x, y), end - x, &song.title, 16.0, ink);
                let same = self.dj.songs.place == Place::Same;
                let same = self.same_as(&path).filter(|_| same);
                let (below, ink) = match same.zip(self.lead_deck()) {
                    Some((s, lead)) => (s.words.to_string(), colour(lead)),
                    None => (song.artist.clone(), t.weak),
                };
                wall::one_line(p, pos2(x, y + 21.0), end - x, &below, 13.0, ink);
                let right = |x: f32, s: &str, ink| {
                    let at = pos2(x, row.center().y);
                    text(p, at, Align2::RIGHT_CENTER, s, 15.0, ink);
                };
                if let Some((bpm, key)) = known {
                    let (a, b) = lead.as_ref().map_or((false, false), |l| goes(l, bpm, &key));
                    let ink = |yes: bool| match &lead {
                        Some(l) if yes => colour(l.2),
                        _ => t.weak,
                    };
                    right(end + 60.0, &format!("{bpm:.0}"), ink(a));
                    right(end + 115.0, &short(&key), ink(b));
                }
                right(end + 178.0, &widgets::fmt_clock(song.duration), t.weak);
                for (i, name) in NAMES.into_iter().enumerate() {
                    let at = keys.min + vec2(i as f32 * 64.0, 0.0);
                    let r = Rect::from_min_size(at, vec2(60.0, tall));
                    let key = Key::new(name).text(18.0).ink(colour(i));
                    // When the finger goes up, as it may be pulling the list.
                    if self.touch_put(ui, r, key, true).clicked() {
                        load = Some((i, path.clone()));
                    }
                }
            }
        });
        if let Some((i, path)) = load {
            self.load_from_list(i, path);
        }
    }

    /// What is played next, in the order it was pulled there.
    pub(super) fn songs_next(&mut self, ui: &mut egui::Ui, r: Rect) {
        const HEAD: f32 = 28.0;
        self.next_read();
        let t = th();
        let inner = r.shrink2(vec2(8.0, 4.0));
        let p = ui.painter().clone();
        let at = pos2(inner.left() + 2.0, inner.top() + HEAD * 0.5);
        let name = text(&p, at, Align2::LEFT_CENTER, "Next", 13.0, t.text);
        let n = self.dj.songs.next.len();
        if n > 0 {
            let secs: f64 = self.dj.songs.next.iter().map(|w| w.secs).sum();
            let all = format!("{n}, {}", widgets::fmt_clock(secs));
            let at = pos2(name.right() + 8.0, at.y);
            text(&p, at, Align2::LEFT_CENTER, &all, 12.0, t.weak);
            let r = Rect::from_min_max(
                pos2(inner.right() - 54.0, inner.top()),
                pos2(inner.right(), inner.top() + HEAD),
            );
            let mut own = boxed(ui, r, "clear", true);
            if own.key("Clear").clicked() {
                self.dj.songs.next.clear();
                self.next_keep();
            }
        } else {
            let c = pos2(r.center().x, r.center().y + 8.0);
            text(
                &p,
                c,
                Align2::CENTER_CENTER,
                "Pull songs here",
                13.0,
                t.weak,
            );
        }
        let list = inner.with_min_y(inner.top() + HEAD);
        let mut own = boxed(ui, list, "next", false);
        own.spacing_mut().item_spacing.y = 0.0;
        let (mut gone, mut load) = (None, None);
        let area = egui::ScrollArea::vertical().auto_shrink([false; 2]);
        let from = area.show(&mut own, |ui| {
            let wide = ui.available_width() - 6.0;
            for k in 0..self.dj.songs.next.len() {
                let path = self.dj.songs.next[k].path.clone();
                let known = self.known(&path.to_string_lossy());
                let w = &self.dj.songs.next[k];
                let (row, resp) = ui.allocate_exact_size(vec2(wide, TALL), Sense::click_and_drag());
                widgets::row_back(ui, row, k, false, resp.contains_pointer());
                pulled(ui, &resp, &path, &w.title);
                let kind = egui::WidgetType::Button;
                let label = format!("Next {}: {}", k + 1, w.title);
                resp.widget_info(|| egui::WidgetInfo::labeled(kind, true, &label));
                let p = ui.painter().clone();
                let y = row.center().y - 9.0;
                let mut end = row.right() - 6.0;
                if resp.contains_pointer() {
                    let x = Rect::from_min_max(pos2(row.right() - 26.0, row.top()), row.max);
                    let mut own = boxed(ui, x, ("gone", k), true);
                    let key = Key::icon(Icon::Close, "Remove").min_size(vec2(22.0, 20.0));
                    if own.add(key).clicked() {
                        gone = Some(k);
                    }
                    end = x.left();
                } else if let Some((bpm, key)) = known {
                    let at = pos2(end, row.center().y - 1.5);
                    let s = format!("{bpm:.0}  {}", short(&key));
                    end = text(&p, at, Align2::RIGHT_CENTER, &s, 12.0, t.weak).left();
                }
                let name = match w.artist.is_empty() {
                    true => w.title.clone(),
                    false => format!("{}, {}", w.title, w.artist),
                };
                let x = row.left() + 6.0;
                wall::one_line(&p, pos2(x, y), end - x - 8.0, &name, 13.0, t.text);
                if resp.double_clicked() {
                    load = Some(path);
                }
            }
            ui.min_rect().top()
        });
        if let Some(k) = gone {
            self.dj.songs.next.remove(k);
            self.next_keep();
        }
        if let Some(path) = load {
            self.dj_load(self.free_deck(), path);
        }
        if let Some(path) = self.caught(ui, r, t.lit) {
            let y = ui
                .input(|i| i.pointer.interact_pos())
                .map_or(f32::MAX, |p| p.y);
            let at = ((y - from.inner) / TALL).round().max(0.0);
            self.next_put(path, at as usize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;

    #[test]
    fn folders_above_the_songs() {
        let songs = ["m/a/1.wav", "m/a/b/2.wav", "m/c/3.wav", "other/4.wav"];
        let all = dirs(songs.into_iter(), &["m".into()]);
        let all = all
            .iter()
            .map(|d| (d.path.to_str().unwrap(), d.depth, d.kids));
        let all: Vec<_> = all.map(|(p, d, k)| (p.replace('\\', "/"), d, k)).collect();
        let is = |p: &str, d, k| (p.to_string(), d, k);
        let want = [
            is("m", 0, true),
            is("m/a", 1, true),
            is("m/a/b", 2, false),
            is("m/c", 1, false),
        ];
        assert_eq!(all, want);
    }

    #[test]
    fn songs_wait_in_their_order_and_come_by_themselves() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let mut look = Look::dj();
        look.run(&format!("music:{};click:Songs;wait:0.1", demo.display()));
        let at = |look: &Look, name: &str| look.names(|n| n == name)[0].1;
        let next = |look: &Look| -> Vec<String> {
            let state = look.app.state();
            let app = state.app();
            let name = |w: &Waiting| w.path.to_string_lossy().into_owned();
            app.dj.songs.next.iter().map(name).collect()
        };
        for x in ["x.wav", "y.wav", "z.wav"] {
            look.app.state().app().next_put(x.into(), usize::MAX);
        }
        look.app.state().app().next_put("x.wav".into(), 2);
        assert_eq!(next(&look), ["y.wav", "x.wav", "z.wav"]);
        look.app.state().app().next_put("z.wav".into(), 0);
        assert_eq!(next(&look), ["z.wav", "y.wav", "x.wav"]);
        // Kept for the next start.
        {
            let state = look.app.state();
            let mut app = state.app();
            app.dj.songs.next.clear();
            app.dj.songs.read = false;
            app.next_read();
        }
        assert_eq!(next(&look).len(), 3);
        assert_eq!(
            look.app.state().app().after(Path::new("now")),
            Some("z.wav".into())
        );
        look.run("wait:0.1;click:Clear;wait:0.1");
        // A row pulled there, and gone again once it is on a deck.
        let (row, to) = (at(&look, "Line by Line"), at(&look, "Mixes"));
        look.drag(row, to + vec2(0.0, 500.0));
        assert_eq!(next(&look).len(), 1);
        look.run("wait:0.6;double:Next 1: Line by Line;wait:0.1");
        assert!(next(&look).is_empty());
        assert!(look.app.state().app().dj.decks[0].rx.is_some());
        // A folder and what was played show their own songs only.
        look.run("click:Played;wait:0.1");
        assert!(look.app.state().app().dj.songs.list.is_empty());
        look.run("click:Fits;wait:0.6;double:demo;wait:0.1");
        let shut = |look: &Look| look.app.state().app().dj.songs.open.is_empty();
        assert!(shut(&look), "a double click shuts and opens it");
        look.run("wait:0.6;double:demo;wait:0.6");
        assert!(!shut(&look));
        assert!(!look.app.state().app().dj.songs.list.is_empty());
        let song = {
            let state = look.app.state();
            let app = state.app();
            PathBuf::from(&app.index.tracks[app.dj.songs.list[0]].path)
        };
        look.app.state().app().note_played(song);
        look.run("click:Played;wait:0.1;click:Save as playlist;wait:0.1");
        let state = look.app.state();
        let app = state.app();
        assert!(matches!(app.dj.songs.place, Place::List(_)));
        assert_eq!(app.dj.songs.list.len(), 1);
    }
}
