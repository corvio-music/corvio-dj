//! Skins made for Winamp 2, on Corvio's small window. A skin is a zip file of
//! pictures; where each part lies in them is written down below, as listed in
//! Webamp (MIT). People open their own files: none come with Corvio.

use super::widget::outside;
use super::*;
use anyhow::{bail, Context};
use egui::{pos2, vec2, Color32, Pos2, Rect, Sense, TextureHandle, Vec2, ViewportCommand};
use std::collections::HashMap;

/// The size of the main window in the skin's own dots, and how many dots of
/// ours each one gets. 1998's screens were small.
const WINDOW: Vec2 = vec2(275.0, 116.0);
const TIMES: f32 = 2.0;
pub(super) const SIZE: Vec2 = vec2(WINDOW.x * TIMES, WINDOW.y * TIMES);
/// Larger files are not skins.
const MOST: usize = 24 << 20;

pub(super) struct Skin {
    /// The name of its file, without the end.
    pub name: String,
    sheets: HashMap<String, TextureHandle>,
    /// Colours of the moving bars, from the top down.
    bars: Vec<Color32>,
    /// What letters look like that the skin has none for.
    ink: Color32,
}

fn u16_at(b: &[u8], i: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?) as usize)
}

fn u32_at(b: &[u8], i: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize)
}

/// The files of a zip, by name in small letters and without folders. What is
/// damaged or packed in a way other than the usual is left out.
fn unzip(b: &[u8]) -> Result<HashMap<String, Vec<u8>>> {
    let from = b.len().saturating_sub(65_557);
    let end = b[from..].windows(4).rposition(|w| w == b"PK\x05\x06");
    let end = from + end.context("This is not a skin file")?;
    let n = u16_at(b, end + 10).unwrap_or(0);
    let mut at = u32_at(b, end + 16).context("This is not a skin file")?;
    let mut out = HashMap::new();
    let mut left = MOST;
    for _ in 0..n {
        if b.get(at..at + 4) != Some(b"PK\x01\x02") {
            break;
        }
        let one = || {
            let how = u16_at(b, at + 10)?;
            let (packed, size) = (u32_at(b, at + 20)?, u32_at(b, at + 24)?);
            let name = b.get(at + 46..at + 46 + u16_at(b, at + 28)?)?;
            let name = String::from_utf8_lossy(name).to_lowercase();
            let name = name.rsplit(['/', '\\']).next()?.to_string();
            let head = u32_at(b, at + 42)?;
            let data = head + 30 + u16_at(b, head + 26)? + u16_at(b, head + 28)?;
            let data = b.get(data..data.checked_add(packed)?)?;
            if name.is_empty() || size > left {
                return None;
            }
            let file = match how {
                0 => data.to_vec(),
                8 => miniz_oxide::inflate::decompress_to_vec_with_limit(data, size).ok()?,
                _ => return None,
            };
            Some((name, file))
        };
        if let Some((name, file)) = one() {
            left -= file.len().min(left);
            out.insert(name, file);
        }
        let long = |i| u16_at(b, at + i).unwrap_or(0);
        at += 46 + long(28) + long(30) + long(32);
    }
    Ok(out)
}

/// The colours of `viscolor.txt`: "24,132,8, // comment" on each line.
fn colours(text: &str) -> Vec<Color32> {
    let line = |l: &str| {
        let mut n = l.split(',').map(|x| x.trim().parse::<u8>().ok());
        Some(Color32::from_rgb(n.next()??, n.next()??, n.next()??))
    };
    text.lines().filter_map(line).collect()
}

impl Skin {
    pub(super) fn read(ctx: &egui::Context, path: &Path) -> Result<Self> {
        let size = path.metadata()?.len();
        if size > MOST as u64 {
            bail!("This is not a skin file");
        }
        let files = unzip(&std::fs::read(path)?)?;
        let mut sheets = HashMap::new();
        let mut ink = Color32::from_rgb(0, 226, 0);
        for (name, bytes) in &files {
            let Some(short) = name.strip_suffix(".bmp") else {
                continue;
            };
            let Ok(pic) = image::load_from_memory(bytes) else {
                continue;
            };
            let pic = pic.to_rgb8();
            let size = [pic.width() as usize, pic.height() as usize];
            if size[0] * size[1] > 4_000_000 || size.contains(&0) {
                continue;
            }
            if short == "text" {
                let light = |p: &&image::Rgb<u8>| p.0.iter().map(|x| *x as u32).sum::<u32>();
                if let Some(p) = pic.pixels().max_by_key(light) {
                    ink = Color32::from_rgb(p.0[0], p.0[1], p.0[2]);
                }
            }
            let pic = egui::ColorImage::from_rgb(size, pic.as_raw());
            let how = egui::TextureOptions::NEAREST;
            sheets.insert(short.to_string(), ctx.load_texture(name, pic, how));
        }
        if !sheets.contains_key("main") {
            bail!("There is no picture of the main window in it");
        }
        let text = files.get("viscolor.txt");
        let mut bars = text.map_or(Vec::new(), |t| colours(&String::from_utf8_lossy(t)));
        // The first two are the ground, the last ones are for the wave.
        bars = bars.into_iter().skip(2).take(16).collect();
        if bars.len() < 16 {
            bars = vec![ink; 16];
        }
        let name = path.file_stem().unwrap_or_default();
        Ok(Self {
            name: name.to_string_lossy().into_owned(),
            sheets,
            bars,
            ink,
        })
    }

    /// Draw a part of a sheet, `[x, y, width, height]`, at a place of the
    /// window.
    fn put(&self, p: &egui::Painter, zero: Pos2, dot: f32, name: &str, from: [f32; 4], to: Pos2) {
        let Some(t) = self.sheets.get(name) else {
            return;
        };
        let size = t.size_vec2();
        let [x, y, w, h] = from;
        // Some sheets are cut short.
        let (w, h) = (w.min(size.x - x), h.min(size.y - y));
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let at = Rect::from_min_size(zero + to.to_vec2() * dot, vec2(w, h) * dot);
        let uv = Rect::from_min_max(
            pos2(x / size.x, y / size.y),
            pos2((x + w) / size.x, (y + h) / size.y),
        );
        p.image(t.id(), at, uv, Color32::WHITE);
    }

    /// The window as it looks when nothing plays, `wide` points wide.
    pub(super) fn preview(&self, p: &egui::Painter, zero: Pos2, wide: f32) {
        let dot = wide / WINDOW.x;
        let put = |name, from, to| self.put(p, zero, dot, name, from, to);
        put("main", [0.0, 0.0, 275.0, 116.0], pos2(0.0, 0.0));
        put("titlebar", [27.0, 0.0, 275.0, 14.0], pos2(0.0, 0.0));
        put("cbuttons", [0.0, 0.0, 114.0, 18.0], pos2(16.0, 88.0));
        put("cbuttons", [114.0, 0.0, 22.0, 16.0], pos2(136.0, 89.0));
        put("shufrep", [28.0, 0.0, 47.0, 15.0], pos2(164.0, 89.0));
        put("shufrep", [0.0, 0.0, 28.0, 15.0], pos2(210.0, 89.0));
        put("shufrep", [0.0, 61.0, 46.0, 12.0], pos2(219.0, 58.0));
        put("posbar", [0.0, 0.0, 248.0, 10.0], pos2(16.0, 72.0));
        put("volume", [0.0, 285.0, 68.0, 13.0], pos2(107.0, 57.0));
        put("volume", [15.0, 422.0, 14.0, 11.0], pos2(140.0, 58.0));
        put("balance", [9.0, 0.0, 38.0, 13.0], pos2(177.0, 57.0));
        put("balance", [15.0, 422.0, 14.0, 11.0], pos2(189.0, 58.0));
        put("monoster", [29.0, 12.0, 27.0, 12.0], pos2(212.0, 41.0));
        put("monoster", [0.0, 12.0, 29.0, 12.0], pos2(239.0, 41.0));
    }

    fn write(&self, p: &egui::Painter, zero: Pos2, text: &str, at: Pos2) {
        for (k, c) in text.chars().enumerate() {
            let (x, y) = letter(c).unwrap_or((30, 0));
            let from = [x as f32 * 5.0, y as f32 * 6.0, 5.0, 6.0];
            self.put(p, zero, TIMES, "text", from, at + vec2(5.0 * k as f32, 0.0));
        }
    }
}

/// Column and row of a letter in the sheet of letters.
fn letter(c: char) -> Option<(usize, usize)> {
    const ROWS: [&str; 2] = [
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ\"@   ",
        "0123456789\u{2026}.:()-'!_+\\/[]^&%,=$#",
    ];
    let c = c.to_uppercase().next()?;
    ROWS.iter()
        .enumerate()
        .find_map(|(y, row)| Some((row.chars().position(|x| x == c)?, y)))
        .or(match c {
            '\u{c5}' => Some((0, 2)),
            '\u{d6}' => Some((1, 2)),
            '\u{c4}' => Some((2, 2)),
            '?' => Some((3, 2)),
            '*' => Some((4, 2)),
            _ => None,
        })
}

pub(super) fn folder() -> PathBuf {
    data_dir().join("Skins")
}

impl App {
    /// The skins in the folder, read when they are looked at for the first
    /// time.
    pub(super) fn find_skins(&mut self) {
        let all = std::fs::read_dir(folder()).into_iter().flatten().flatten();
        let mut all: Vec<_> = all.map(|e| e.path()).filter(|p| is_skin(p)).collect();
        all.sort();
        self.skins = Some(
            all.iter()
                .filter_map(|p| Skin::read(&self.ctx, p).ok())
                .collect(),
        );
    }

    /// Keep a copy, so that the skin stays when the file is moved.
    pub(super) fn add_skin(&mut self, path: &Path) {
        let new = Skin::read(&self.ctx, path).and_then(|s| {
            std::fs::create_dir_all(folder())?;
            let to = folder().join(path.file_name().context("no name")?);
            if to != path {
                std::fs::copy(path, &to)?;
            }
            Ok(s.name)
        });
        match new {
            Ok(name) => {
                self.set.skin = name;
                self.set.widget = "Winamp".into();
                self.skins = None;
            }
            Err(e) => self.status = format!("Can't open the skin: {e:#}"),
        }
    }

    pub(super) fn skins_part(&mut self, ui: &mut egui::Ui) {
        if self.skins.is_none() {
            self.find_skins();
        }
        let worn = |app: &App, name: &str| app.set.widget == "Winamp" && app.set.skin == name;
        let mut pick = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(16.0);
            for s in self.skins.as_deref().unwrap_or_default() {
                let size = vec2(220.0, 220.0 / WINDOW.x * WINDOW.y + 22.0);
                let (r, resp) = ui.allocate_exact_size(size, Sense::click());
                let on = worn(self, &s.name);
                let kind = egui::WidgetType::RadioButton;
                resp.widget_info(|| egui::WidgetInfo::selected(kind, true, on, &s.name));
                let p = ui.painter();
                s.preview(p, r.min, r.width());
                let t = th();
                let ink = match (on, resp.hovered() || resp.has_focus()) {
                    (true, _) => t.song,
                    (_, true) => t.lit,
                    _ => t.text,
                };
                if on || resp.hovered() {
                    let pic = r.with_max_y(r.bottom() - 22.0).expand(3.0);
                    let line = egui::Stroke::new(2.0, ink);
                    p.rect_stroke(pic, 3.0, line, egui::StrokeKind::Outside);
                }
                let at = pos2(r.left(), r.bottom() - 17.0);
                wall::one_line(p, at, r.width(), &s.name, 13.0, ink);
                if resp.clicked() {
                    pick = Some(s.name.clone());
                }
            }
        });
        if let Some(name) = pick {
            self.set.skin = name;
            self.set.widget = "Winamp".into();
        }
        ui.horizontal(|ui| {
            if ui.key("Add skins...").clicked() {
                let ask = rfd::FileDialog::new().add_filter("Winamp skins", &["wsz", "zip"]);
                for p in ask.pick_files().unwrap_or_default() {
                    self.add_skin(&p);
                }
            }
            let r = ui.key("Find skins");
            if r.on_hover_text("skins.webamp.org, in the browser")
                .clicked()
            {
                ui.ctx()
                    .open_url(egui::OpenUrl::new_tab("https://skins.webamp.org"));
            }
            if ui.key("Folder").clicked() {
                let _ = std::fs::create_dir_all(folder());
                let _ = std::process::Command::new("explorer").arg(folder()).spawn();
                // What is put there is found the next time.
                self.skins = None;
            }
            let ready = self.song.is_some() && !self.set.skin.is_empty();
            if ui.add_enabled(ready, Key::new("Show")).clicked() {
                self.set.widget = "Winamp".into();
                self.show_mini(true);
            }
        });
    }

    /// The main window of Winamp, wearing the chosen skin. Gives what to
    /// change to, like the other small windows.
    pub(super) fn skin_widget(&mut self, ui: &mut egui::Ui, all: Rect) -> Option<&'static str> {
        if self.skins.is_none() {
            self.find_skins();
        }
        let skins = self.skins.take().unwrap_or_default();
        let worn = skins.iter().find(|s| s.name == self.set.skin);
        let to = match worn.or(skins.first()) {
            Some(s) => self.wear(ui, all, s),
            // The file is gone.
            None => Some("Dash"),
        };
        self.skins = Some(skins);
        to
    }

    fn wear(&mut self, ui: &mut egui::Ui, all: Rect, skin: &Skin) -> Option<&'static str> {
        let p = ui.painter().with_clip_rect(all);
        let zero = all.min;
        let put = |name, from, to| skin.put(&p, zero, TIMES, name, from, to);
        let place = |x: f32, y: f32, w: f32, h: f32| {
            Rect::from_min_size(zero + vec2(x, y) * TIMES, vec2(w, h) * TIMES)
        };
        let key = |name: &str, r: Rect| {
            let resp = ui.interact(r, ui.id().with(("skin", name)), Sense::click_and_drag());
            let kind = egui::WidgetType::Button;
            resp.widget_info(|| egui::WidgetInfo::labeled(kind, true, name));
            resp.on_hover_text(name)
        };
        let mut to = None;
        let (playing, pos) = (self.is_playing(), self.position_secs());
        let song = self.song.as_ref().unwrap();
        let duration = song.duration.max(0.1);
        let rate = song.track.original.sample_rate;
        let stereo = song.track.original.num_channels() > 1;

        put("main", [0.0, 0.0, 275.0, 116.0], pos2(0.0, 0.0));
        let front = ui.input(|i| i.focused);
        let y = if front { 0.0 } else { 15.0 };
        put("titlebar", [27.0, y, 275.0, 14.0], pos2(0.0, 0.0));
        for (name, x, from) in [
            ("Minimise", 244.0, 9.0),
            ("Other window", 254.0, 0.0),
            ("Full window", 264.0, 18.0),
        ] {
            let r = key(name, place(x, 3.0, 9.0, 9.0));
            if r.is_pointer_button_down_on() {
                put("titlebar", [from, 9.0, 9.0, 9.0], pos2(x, 3.0));
            }
            if r.clicked() {
                match x {
                    244.0 => ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true)),
                    254.0 => to = Some("Dash"),
                    _ => to = Some(""),
                }
            }
        }

        // The clock, the light beside it, the bars.
        let secs = pos as usize;
        let digits = [secs / 600 % 10, secs / 60 % 10, secs / 10 % 6, secs % 10];
        let numbers = if skin.sheets.contains_key("numbers") {
            "numbers"
        } else {
            "nums_ex"
        };
        for (d, x) in digits.into_iter().zip([48.0, 60.0, 78.0, 90.0]) {
            put(numbers, [d as f32 * 9.0, 0.0, 9.0, 13.0], pos2(x, 26.0));
        }
        let state = if playing { 0.0 } else { 9.0 };
        put("playpaus", [state, 0.0, 9.0, 9.0], pos2(26.0, 28.0));
        let show = crate::visual::Show {
            kind: "Bars",
            sound: &song.track.original,
            pos,
            playing,
            cover: None,
            title: "",
            artist: "",
            free: false,
        };
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        for (k, v) in self.visual.levels(&show, dt).iter().take(19).enumerate() {
            let tall = (v * 16.0).round() as usize;
            for up in 0..tall.min(16) {
                let r = place(24.0 + 4.0 * k as f32, 58.0 - up as f32, 3.0, 1.0);
                p.rect_filled(r, 0.0, skin.bars[15 - up]);
            }
        }

        // The song's name, running if it is too long.
        let line = format!(
            "{} - {} ({})",
            song.artist,
            song.title,
            widgets::fmt_clock(duration)
        );
        let field = place(111.0, 27.0, 154.0, 6.0);
        if line.chars().all(|c| c == ' ' || letter(c).is_some()) {
            const FIT: usize = 30;
            let all: Vec<char> = format!("{line}  ***  ").chars().collect();
            let from = if line.chars().count() > FIT && playing {
                (pos * 4.0) as usize
            } else {
                0
            };
            let seen: String = if line.chars().count() > FIT {
                (0..FIT).map(|k| all[(from + k) % all.len()]).collect()
            } else {
                line
            };
            skin.write(&p, zero, &seen, pos2(111.0, 27.0));
        } else {
            // Scripts that no skin has letters for.
            let at = field.left_top() - vec2(0.0, 3.0);
            wall::one_line(&p, at, field.width(), &line, 13.0, skin.ink);
        }
        let size = song.path.metadata().map_or(0, |m| m.len());
        let kbps = format!("{:>3}", (size as f64 * 8.0 / duration / 1000.0) as u64);
        if kbps.len() == 3 {
            skin.write(&p, zero, &kbps, pos2(111.0, 43.0));
        }
        skin.write(&p, zero, &format!("{:>2}", rate / 1000), pos2(156.0, 43.0));
        let y = |on: bool| if on { 0.0 } else { 12.0 };
        put(
            "monoster",
            [29.0, y(!stereo), 27.0, 12.0],
            pos2(212.0, 41.0),
        );
        put("monoster", [0.0, y(stereo), 29.0, 12.0], pos2(239.0, 41.0));

        // Volume. The frames show it getting louder.
        let r = key("Volume", place(107.0, 57.0, 68.0, 13.0));
        let mut v = self.set.volume.min(1.0) as f32;
        if let Some(m) = r.interact_pointer_pos() {
            v = ((m.x - r.rect.left()) / TIMES - 7.0).clamp(0.0, 51.0) / 51.0;
            self.set.volume = v as f64;
            self.send(Command::SetVolume(v));
        }
        let frame = (v * 27.0).round() * 15.0;
        put("volume", [0.0, frame, 68.0, 13.0], pos2(107.0, 57.0));
        let x = if r.is_pointer_button_down_on() {
            0.0
        } else {
            15.0
        };
        put(
            "volume",
            [x, 422.0, 14.0, 11.0],
            pos2(107.0 + (v * 51.0).round(), 58.0),
        );
        // shortcut: Corvio has no balance; the lever stands in the middle.
        put("balance", [9.0, 0.0, 38.0, 13.0], pos2(177.0, 57.0));
        put("balance", [15.0, 422.0, 14.0, 11.0], pos2(189.0, 58.0));

        // Where in the song.
        put("posbar", [0.0, 0.0, 248.0, 10.0], pos2(16.0, 72.0));
        let r = key("Position", place(16.0, 72.0, 248.0, 10.0));
        let mut f = (pos / duration).clamp(0.0, 1.0) as f32;
        if let Some(m) = r.interact_pointer_pos() {
            f = ((m.x - r.rect.left()) / TIMES - 14.5).clamp(0.0, 219.0) / 219.0;
            self.seek_secs(f as f64 * duration);
        }
        let x = if r.is_pointer_button_down_on() {
            278.0
        } else {
            248.0
        };
        put(
            "posbar",
            [x, 0.0, 29.0, 10.0],
            pos2(16.0 + (f * 219.0).round(), 72.0),
        );

        for (name, x, w) in [
            ("Previous song", 0.0, 23.0),
            ("Play", 23.0, 23.0),
            ("Pause", 46.0, 23.0),
            ("Stop", 69.0, 23.0),
            ("Next song", 92.0, 22.0),
            ("Open song", 114.0, 22.0),
        ] {
            let open = x == 114.0;
            let (at, h) = if open {
                (pos2(136.0, 89.0), 16.0)
            } else {
                (pos2(16.0 + x, 88.0), 18.0)
            };
            let r = key(name, place(at.x, at.y, w, h));
            let y = if r.is_pointer_button_down_on() {
                h
            } else {
                0.0
            };
            put("cbuttons", [x, y, w, h], at);
            if r.clicked() {
                match name {
                    "Previous song" => self.playing.press(Press::Previous),
                    "Next song" => self.playing.press(Press::Next),
                    "Play" if !playing => self.toggle_play(),
                    "Pause" => self.toggle_play(),
                    "Stop" => {
                        self.send(Command::Pause);
                        self.seek_secs(0.0);
                    }
                    "Open song" => self.open_song_dialog(),
                    _ => {}
                }
            }
        }
        let eq = self.set.eq_on;
        for (name, sheet, size, at, on) in [
            (
                "Shuffle",
                [28.0, 0.0],
                [47.0, 15.0],
                pos2(164.0, 89.0),
                self.set.shuffle,
            ),
            (
                "Repeat",
                [0.0, 0.0],
                [28.0, 15.0],
                pos2(210.0, 89.0),
                self.set.repeat != "Off",
            ),
            (
                "Equaliser",
                [0.0, 61.0],
                [23.0, 12.0],
                pos2(219.0, 58.0),
                eq,
            ),
            (
                "Playlist",
                [23.0, 61.0],
                [23.0, 12.0],
                pos2(242.0, 58.0),
                false,
            ),
        ] {
            let r = key(name, place(at.x, at.y, size[0], size[1]));
            let down = r.is_pointer_button_down_on();
            // Pressed ones are below, those of the lower two beside.
            let small = sheet[1] > 0.0;
            let mut from = sheet;
            match small {
                true => {
                    from[0] += if down { 46.0 } else { 0.0 };
                    from[1] += if on { 12.0 } else { 0.0 };
                }
                false => {
                    from[1] += if on { 30.0 } else { 0.0 } + if down { 15.0 } else { 0.0 };
                }
            }
            put("shufrep", [from[0], from[1], size[0], size[1]], at);
            if r.clicked() {
                match name {
                    "Shuffle" => self.turn_shuffle(),
                    "Repeat" => self.turn_repeat(),
                    "Equaliser" => {
                        self.set.eq_on ^= true;
                        self.send_sound();
                    }
                    _ => {
                        self.go_to(Tab::Player);
                        to = Some("");
                    }
                }
            }
        }
        to
    }
}

fn is_skin(p: &Path) -> bool {
    let end = p.extension().unwrap_or_default().to_ascii_lowercase();
    end == "wsz" || end == "zip"
}

/// The edge of the window: a skin fills its rectangle.
pub(super) fn edge() -> Vec<Pos2> {
    outside(SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;

    /// A zip as other programs write it, unpacked or packed.
    fn zip(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let (mut out, mut list) = (Vec::new(), Vec::new());
        for (k, (name, data)) in files.iter().enumerate() {
            let how = if k % 2 == 0 { 8u16 } else { 0 };
            let packed = if how == 8 {
                miniz_oxide::deflate::compress_to_vec(data, 6)
            } else {
                data.clone()
            };
            let at = out.len() as u32;
            let mut both = Vec::new();
            both.extend([20, 0, 0, 0]);
            both.extend(how.to_le_bytes());
            both.extend([0; 8]);
            both.extend((packed.len() as u32).to_le_bytes());
            both.extend((data.len() as u32).to_le_bytes());
            both.extend((name.len() as u16).to_le_bytes());
            both.extend([0; 2]);
            out.extend(b"PK\x03\x04");
            out.extend(&both);
            out.extend(name.as_bytes());
            out.extend(packed);
            list.extend(b"PK\x01\x02\x14\x00");
            list.extend(&both);
            list.extend([0; 10]);
            list.extend(at.to_le_bytes());
            list.extend(name.as_bytes());
        }
        let at = out.len() as u32;
        let n = (files.len() as u16).to_le_bytes();
        out.extend(&list);
        out.extend(b"PK\x05\x06\0\0\0\0");
        out.extend(n);
        out.extend(n);
        out.extend((list.len() as u32).to_le_bytes());
        out.extend(at.to_le_bytes());
        out.extend([0; 2]);
        out
    }

    fn bmp(w: u32, h: u32, c: [u8; 3]) -> Vec<u8> {
        let pic = image::RgbImage::from_pixel(w, h, image::Rgb(c));
        let mut out = std::io::Cursor::new(Vec::new());
        pic.write_to(&mut out, image::ImageFormat::Bmp).unwrap();
        out.into_inner()
    }

    #[test]
    fn a_skin_is_opened_and_its_buttons_work() {
        let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
        let demo = demo.join("Corvio Demo - Line by Line.wav");
        let mut look = Look::new();
        look.run(&format!("open:{};wait:0.3;click:Player", demo.display()));
        let file = crate::look::data_dir().join("Made up.wsz");
        let parts = [
            ("Skin/MAIN.BMP", bmp(275, 116, [30, 40, 60])),
            ("Skin/cbuttons.bmp", bmp(136, 36, [90, 90, 120])),
            ("Skin/text.bmp", bmp(155, 18, [200, 220, 255])),
            ("Skin/viscolor.txt", b"0,0,0,\n1,2,3, // ground\n".to_vec()),
        ];
        std::fs::write(&file, zip(&parts)).unwrap();
        look.app.state().app().add_skin(&file);
        assert_eq!(look.app.state().app().set.skin, "Made up");
        look.app.state().app().show_mini(true);
        look.run("size:550,232;wait:0.2");
        look.app.state().app().send(Command::Pause);
        look.run("wait:0.2;click:Play;wait:0.3");
        assert!(look.app.state().app().is_playing());
        look.run("click:Stop;wait:0.3");
        let state = look.app.state();
        assert!(!state.app().is_playing() && state.app().position_secs() < 0.1);
    }

    #[test]
    fn damaged_files_are_refused() {
        assert!(unzip(b"").is_err());
        assert!(unzip(b"hello").is_err());
        let good = zip(&[("main.bmp", bmp(4, 4, [1, 2, 3])), ("a", vec![1; 9])]);
        assert_eq!(unzip(&good).unwrap().len(), 2);
        for k in 0..good.len() {
            let mut bad = good.clone();
            bad[k] ^= 0xff;
            let _ = unzip(&bad);
            let _ = unzip(&good[..k]);
        }
    }
}
