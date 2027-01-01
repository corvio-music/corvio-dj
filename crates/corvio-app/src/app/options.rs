//! The Settings screen: everything on one page, with an index and a search
//! field at the left.

use super::*;
use crate::keys::ACTS;
use crate::scene::{self, Scene};
use crate::theme::{self, Theme};
use crate::{fonts, hud, settings::Settings};

const SOURCE: &str = "https://github.com/pranavshantagiri/corvio";

pub(super) const PARTS: [&str; 11] = [
    "Profile", "Look", "Text", "Sound", "Playing", "Singing", "Lyrics", "Library", "Keys",
    "System", "About",
];

/// Where the controls begin, from the left of a row.
const NAMES: f32 = 210.0;

thread_local! {
    /// What is searched for, in small letters. Rows that do not have it in
    /// their name are left out.
    static DJ: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FIND: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// What Corvio DJ has no use for.
const NOT_DJ: [&str; 28] = [
    "Crovious",
    "Crovious's text box",
    "Names in the library",
    "Lyric font",
    "Sung line size",
    "Lyric list size",
    "Note names",
    "Player",
    "Small window",
    "Small window size",
    "Behind the notes",
    "Dimming behind the notes",
    "Pale notes",
    "Note borders",
    "Cover behind the song name",
    "Cover dimming",
    "Headphone delay",
    "Measure headphone delay",
    "Microphone",
    "Microphone level",
    "Voice delay",
    "Open the last song",
    "Pictures a second, singing",
    "Playing",
    "Singing",
    "Lyrics",
    "Keys",
    "Winamp skins",
];

fn fits(name: &str) -> bool {
    if DJ.get() && NOT_DJ.contains(&name) {
        return false;
    }
    FIND.with_borrow(|f| f.is_empty() || name.to_lowercase().contains(f.as_str()))
}

/// Nothing is searched for, so what is not a row shows as well.
fn whole() -> bool {
    FIND.with_borrow(String::is_empty)
}

/// A row: name, then the control, with a thin line below.
fn row(ui: &mut egui::Ui, name: &str, add: impl FnOnce(&mut egui::Ui)) {
    if !fits(name) {
        return;
    }
    let r = ui.horizontal(|ui| {
        ui.set_min_size(Vec2::new(ui.available_width(), 34.0));
        let from = ui.max_rect().left();
        ui.label(name);
        ui.add_space(from + NAMES - ui.cursor().left());
        add(ui);
    });
    let r = r.response.rect;
    let line = egui::Stroke::new(1.0, th().weak.gamma_multiply(0.16));
    ui.painter().hline(r.x_range(), r.bottom() + 1.0, line);
}

fn yes(ui: &mut egui::Ui, name: &str, v: &mut bool) {
    row(ui, name, |ui| {
        hud::rocker(ui, v, name);
    });
}

/// Pick a device by name, or leave it to Windows.
fn device(ui: &mut egui::Ui, name: &str, v: &mut String, found: &[String]) {
    const USUAL: &str = "Windows default";
    row(ui, name, |ui| {
        let missing = !v.is_empty() && !found.is_empty() && !found.contains(v);
        let shown = match v.as_str() {
            "" => USUAL.to_string(),
            v if missing => format!("{v} (not connected)"),
            v => v.to_string(),
        };
        egui::ComboBox::from_id_salt(name)
            .width(320.0)
            .selected_text(shown)
            .show_ui(ui, |ui| {
                ui.selectable_value(v, String::new(), USUAL);
                for d in found {
                    ui.selectable_value(v, d.clone(), d);
                }
            });
    });
}

fn num(
    ui: &mut egui::Ui,
    name: &str,
    v: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    step: f64,
    unit: &str,
) {
    row(ui, name, |ui| {
        let shown = format!("{v:.0}{unit}");
        let d = hud::Dial {
            name,
            shown: &shown,
            range: (*range.start(), *range.end()),
            step,
            home: *range.start(),
            from: *range.start(),
        };
        hud::bar(ui, v, &d, Vec2::new(240.0, 22.0));
        ui.label(&shown);
    });
}

/// A theme, shown by parts of Corvio wearing it. True when it is chosen.
fn theme_card(
    ui: &mut egui::Ui,
    name: &str,
    t: Theme,
    back: Option<&egui::TextureHandle>,
    on: bool,
) -> bool {
    use egui::{pos2, vec2, Align2, FontId, Rect, Stroke};
    let (r, resp) = ui.allocate_exact_size(vec2(208.0, 158.0), egui::Sense::click());
    let kind = egui::WidgetType::Button;
    resp.widget_info(|| egui::WidgetInfo::selected(kind, true, on, name));
    let near = resp.hovered() || resp.has_focus();
    let face = r.with_max_y(r.bottom() - 26.0);
    let ui = &*ui;
    let p = ui.painter().with_clip_rect(face);
    theme::wearing(t, || {
        hud::wall(&p, face);
        if let Some(b) = back {
            let b_size = b.size_vec2();
            let scale = (face.width() / b_size.x).max(face.height() / b_size.y);
            let half = face.size() / (b_size * scale) * 0.5;
            let mid = pos2(0.5, 0.5);
            let uv = Rect::from_min_max(mid - half, mid + half);
            hud::picture(&p, b.id(), face, uv, t.picture.veil());
        }
        let panel = face.shrink(10.0);
        p.rect_filled(panel, t.corner, t.over(t.panel));
        // A line being sung.
        let well = panel.shrink(8.0).with_max_y(panel.top() + 50.0);
        p.rect_filled(well, t.corner.min(10), t.well);
        let font = FontId::proportional(17.0);
        let sung = p.layout_no_wrap("Slowly ".into(), font.clone(), t.song);
        let rest = p.layout_no_wrap("line by line".into(), font, t.text);
        let wide = sung.size().x + rest.size().x;
        let at = well.center() - vec2(wide, sung.size().y) * 0.5;
        let then = at + vec2(sung.size().x, 0.0);
        p.galley(at, sung, t.song);
        p.galley(then, rest, t.text);
        // Play, a knob, a key that is on and one that is off.
        let y = panel.bottom() - 26.0;
        let c = pos2(panel.left() + 28.0, y);
        hud::cap(&p, c, 38.0, t.song, false);
        crate::controls::symbol(ui, Icon::Pause, c, 12.0, theme::on(t.song));
        let c = pos2(panel.left() + 70.0, y);
        hud::body(&p, c, 34.0, crate::parts::Part::Knob, 0.75, false);
        for (k, (name, lit)) in [("On", true), ("Off", false)].into_iter().enumerate() {
            let x = panel.right() - 88.0 + 42.0 * k as f32;
            let key = Rect::from_center_size(pos2(x + 18.0, y), vec2(38.0, 24.0));
            hud::dent(&p, key, t.corner + 2, lit.then_some(t.song), false, lit);
            let ink = if lit { t.song } else { t.text };
            let font = FontId::proportional(12.0);
            p.text(key.center(), Align2::CENTER_CENTER, name, font, ink);
        }
    });
    let t = th();
    let (wide, c) = match (on, near) {
        (true, _) => (2.5, t.song),
        (_, true) => (1.5, t.lit),
        _ => (1.0, t.edge),
    };
    let line = Stroke::new(wide, c);
    let p = ui.painter();
    p.rect_stroke(face, 0.0, line, egui::StrokeKind::Outside);
    let at = pos2(r.left() + 1.0, r.bottom() - 9.0);
    let ink = if on || near { t.lit } else { t.text };
    p.text(
        at,
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(13.5),
        ink,
    );
    if on {
        widgets::lamp(p, pos2(r.right() - 7.0, at.y), true);
    }
    resp.clicked()
}

fn shown_name(name: &str, i: usize) -> String {
    if name.is_empty() {
        format!("Profile {}", i + 1)
    } else {
        name.to_string()
    }
}

/// A round picture, or the first letter of the name on a colour of its own.
fn face(
    ui: &mut egui::Ui,
    size: f32,
    name: &str,
    pic: Option<&egui::TextureHandle>,
    on: bool,
) -> egui::Response {
    use egui::{pos2, Rect, Stroke};
    let t = th();
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click());
    let kind = egui::WidgetType::Button;
    resp.widget_info(|| egui::WidgetInfo::selected(kind, true, on, name));
    let p = ui.painter();
    let round = (size * 0.5) as u8;
    match pic {
        Some(x) => {
            let all = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            let s = egui::epaint::RectShape::filled(r, round, Color32::WHITE);
            p.add(s.with_texture(x.id(), all));
        }
        None => {
            let c = wall::colour_of(name);
            hud::dome(p, r.center(), size * 0.5, c);
            let mark = name.strip_prefix("Profile ").unwrap_or(name);
            let first: String = mark.chars().take(1).flat_map(char::to_uppercase).collect();
            let font = egui::FontId::proportional(size * 0.46);
            let mid = egui::Align2::CENTER_CENTER;
            p.text(r.center(), mid, first, font, theme::on(c));
        }
    }
    let near = resp.hovered() || resp.has_focus();
    let line = match (on, near) {
        (true, _) => Stroke::new(3.0, t.song),
        (_, true) => Stroke::new(2.0, t.lit),
        _ => Stroke::new(1.0, t.edge),
    };
    p.circle_stroke(r.center(), size * 0.5, line);
    resp
}

/// The page for a report opens in the browser. Nothing is sent by the app;
/// the address holds only the version.
fn feedback(ui: &mut egui::Ui) {
    for (name, button, form) in [
        ("Something is wrong", "Report", "problem.yml"),
        ("Something is missing", "Suggest", "idea.yml"),
        ("Your own theme", "Share", "theme.yml"),
    ] {
        row(ui, name, |ui| {
            if ui.key(button).clicked() {
                let version = env!("CARGO_PKG_VERSION");
                ui.ctx().open_url(egui::OpenUrl::new_tab(format!(
                    "{SOURCE}/issues/new?template={form}&version={version}"
                )));
            }
            ui.label(RichText::new("Public, on GitHub").small().weak());
        });
    }
}

/// The licences travel inside the program, since it is a single file.
fn open_licences() -> std::io::Result<()> {
    let file = data_dir().join("Licences and credits.txt");
    let text = concat!(
        include_str!("../../../../LICENSE"),
        "\n\n",
        include_str!("../../../../docs/CREDITS.md"),
        "\n\n",
        include_str!("../../assets/licences.txt"),
    );
    std::fs::write(&file, text)?;
    std::process::Command::new("explorer").arg(file).spawn()?;
    Ok(())
}

impl App {
    /// The theme named in the settings.
    fn chosen_theme(&self) -> Theme {
        if self.set.theme == "Custom" {
            return Theme::parse(&self.set.custom);
        }
        let own = self.themes.iter().map(|(n, t)| (n.as_str(), *t));
        theme::BUILT_IN
            .into_iter()
            .chain(own)
            .find(|x| x.0 == self.set.theme)
            .map_or(theme::BLACK, |x| x.1)
    }

    /// Bring colours, sizes and fonts in line with the settings.
    pub(super) fn apply_look(&mut self, ctx: &egui::Context) {
        let s = &self.set;
        let theme = self.chosen_theme();
        let font = |name: &str| match name {
            fonts::BY_THEME => theme.font().to_string(),
            name => name.to_string(),
        };
        let fonts_now = (font(&s.font), font(&s.lyric_font));
        if self.fonts_in_use.as_ref() != Some(&fonts_now) {
            fonts::install(ctx, &fonts_now.0, &fonts_now.1);
            self.fonts_in_use = Some(fonts_now);
        }
        let mut theme = theme;
        let from = (theme.picture, s.picture.clone());
        if from != self.picture_from {
            self.load_picture(from);
        }
        if self.picture.is_some() {
            theme.glass = self.set.glass as f32;
        }
        let s = &self.set;
        let look = (theme, s.text_size as f32, s.roomy);
        if self.look_in_use != Some(look) {
            look.0.apply(ctx, look.1, look.2);
            self.look_in_use = Some(look);
            // Crovious changes with it.
            self.crow = None;
        }
    }

    /// Read the theme's picture, or the user's own, off this thread.
    fn load_picture(&mut self, from: (theme::Picture, String)) {
        let (built_in, own) = from.clone();
        self.picture_from = from;
        self.picture_rx = None;
        if own.is_empty() && built_in == theme::Picture::None {
            self.picture = None;
            return;
        }
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let bytes = if own.is_empty() {
                built_in.file().map(<[u8]>::to_vec)
            } else {
                std::fs::read(own).ok()
            };
            let _ = tx.send(bytes.and_then(|b| read_picture(&b)));
            ctx.request_repaint();
        });
        self.picture_rx = Some(rx);
    }

    /// Fill the window with the picture, cutting off what does not fit.
    pub(super) fn paint_picture(&mut self, ctx: &egui::Context) {
        if let Some(done) = self.picture_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.picture_rx = None;
            let own = !self.picture_from.1.is_empty();
            if done.is_none() && own {
                self.status = format!("Could not open picture: {}", self.picture_from.1);
            }
            let options = egui::TextureOptions::LINEAR;
            self.picture = done.map(|p| ctx.load_texture("picture", p, options));
            // The panels change with it on the next frame.
            ctx.request_repaint();
        }
        let rect = ctx.screen_rect();
        let p = ctx.layer_painter(egui::LayerId::background());
        hud::wall(&p, rect);
        let Some(pic) = &self.picture else { return };
        let veil = match self.picture_from.1.is_empty() {
            true => self.picture_from.0.veil(),
            false => [Color32::WHITE; 2],
        };
        let size = pic.size_vec2();
        let scale = (rect.width() / size.x).max(rect.height() / size.y);
        let part = rect.size() / (size * scale) * 0.5;
        let middle = egui::pos2(0.5, 0.5);
        let uv = egui::Rect::from_min_max(middle - part, middle + part);
        hud::picture(&p, pic.id(), rect, uv, veil);
    }

    /// Save changed settings, but not on every step of a dragged slider.
    pub(super) fn save_settings(&mut self, ctx: &egui::Context) {
        if self.devices_set.0 != self.set.output {
            self.devices_set.0.clone_from(&self.set.output);
            self.open_output();
        }
        if self.devices_set.1 != self.set.mic {
            self.devices_set.1.clone_from(&self.set.mic);
            self.change_mic();
        }
        if self.set != self.saved && !ctx.input(|i| i.pointer.any_down()) {
            if let Some(st) = &self.store {
                self.set.save(&mut self.saved, st);
            }
        }
    }

    pub(super) fn settings_view(&mut self, ui: &mut egui::Ui) {
        let dj = self.dj_only;
        DJ.set(dj);
        let mut here = "";
        egui::SidePanel::left("settings_index")
            .exact_width(176.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(8))
            .show_inside(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.settings_find)
                        .hint_text("Search settings")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(10.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                for name in PARTS.into_iter().filter(|n| !(dj && NOT_DJ.contains(n))) {
                    let on = self.settings_find.is_empty() && self.settings_here == name;
                    if wall::choice(ui, name, "", on, None) {
                        self.settings_find.clear();
                        self.settings_go = Some(name);
                    }
                }
            });
        let find = self.settings_find.trim().to_lowercase();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(egui::Margin {
                left: 14,
                right: 4,
                top: 8,
                bottom: 0,
            }))
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        let top = ui.clip_rect().top();
                        ui.set_max_width(ui.available_width().min(900.0) - 14.0);
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for name in PARTS.into_iter().filter(|n| !(dj && NOT_DJ.contains(n))) {
                            // A part whose name is searched for shows whole.
                            let own = name.to_lowercase().contains(&find);
                            let rows = if own { String::new() } else { find.clone() };
                            FIND.set(rows);
                            if own {
                                let y = self.settings_head(ui, name);
                                if here.is_empty() || y < top + 90.0 {
                                    here = name;
                                }
                            }
                            ui.push_id(name, |ui| self.settings_part(ui, name));
                        }
                        FIND.set(String::new());
                        // So that the last part can come to the top as well.
                        if find.is_empty() {
                            ui.add_space(ui.clip_rect().height() - 260.0);
                        }
                    });
            });
        self.settings_here = here;
    }

    /// The name of a part, large. Gives how far down it is.
    fn settings_head(&mut self, ui: &mut egui::Ui, name: &'static str) -> f32 {
        let first = name == PARTS[0];
        ui.add_space(if first { 0.0 } else { 30.0 });
        let r = ui
            .label(RichText::new(name).size(21.0).color(th().lit))
            .rect;
        if self.settings_go == Some(name) {
            self.settings_go = None;
            let to = r.expand2(Vec2::new(0.0, 8.0));
            let quick = egui::style::ScrollAnimation::none();
            ui.scroll_to_rect_animation(to, Some(Align::TOP), quick);
        }
        ui.add_space(4.0);
        r.top()
    }

    /// Look again who there is.
    pub(super) fn read_people(&mut self) {
        let me = data_dir();
        self.people = crate::people::all(&root_dir())
            .into_iter()
            .map(|p| {
                let pic = std::fs::read(p.face()).ok().and_then(|b| read_picture(&b));
                let own = p.dir == me;
                if own {
                    self.my_name.clone_from(&p.name);
                }
                let options = egui::TextureOptions::LINEAR;
                let tex = pic.map(|x| self.ctx.load_texture("face", x, options));
                (p, tex)
            })
            .collect();
    }

    /// Close, and open again for someone else.
    fn change_person(&mut self, dir: &Path) {
        if let Err(e) = crate::people::choose(&root_dir(), dir) {
            self.status = format!("Could not change profile: {e}");
            return;
        }
        if let Some(st) = &self.store {
            self.set.save(&mut self.saved, st);
        }
        CHANGED.store(true, std::sync::atomic::Ordering::Relaxed);
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// The own picture, round, in the bar at the top.
    pub(super) fn face_key(&mut self, ui: &mut egui::Ui) {
        let me = data_dir();
        let Some(i) = self.people.iter().position(|(p, _)| p.dir == me) else {
            return;
        };
        let (p, tex) = &self.people[i];
        let name = shown_name(&p.name, i);
        if face(ui, 26.0, &name, tex.as_ref(), false)
            .on_hover_text(&name)
            .clicked()
        {
            self.go_to(Tab::Settings);
            self.settings_go = Some("Profile");
        }
    }

    fn profile_part(&mut self, ui: &mut egui::Ui) {
        let me = data_dir();
        let mut to = None;
        let mut gone = None;
        if whole() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                for (i, (p, tex)) in self.people.iter().enumerate() {
                    let own = p.dir == me;
                    ui.allocate_ui(Vec2::new(84.0, 104.0), |ui| {
                        ui.vertical_centered(|ui| {
                            let name = shown_name(&p.name, i);
                            let r = face(ui, 76.0, &name, tex.as_ref(), own);
                            if r.clicked() && !own {
                                to = Some(p.dir.clone());
                            }
                            ui.add(egui::Label::new(name).truncate().selectable(false));
                        });
                    });
                }
            });
            ui.add_space(6.0);
        }
        // Singing would be cut off, and a recording with it.
        let busy = self.singing.is_some() || self.practice.is_some();
        if let Some(dir) = to.filter(|_| !busy) {
            self.change_person(&dir);
        }
        row(ui, "Name", |ui| {
            let r = ui.add(
                egui::TextEdit::singleline(&mut self.my_name)
                    .char_limit(24)
                    .desired_width(240.0),
            );
            if r.lost_focus() {
                match crate::people::rename(&me, &self.my_name) {
                    Ok(()) => self.read_people(),
                    Err(e) => self.status = format!("Could not save the name: {e}"),
                }
            }
        });
        row(ui, "Your picture", |ui| {
            if ui.key("Choose").clicked() {
                let ask = rfd::FileDialog::new().add_filter("Pictures", &["png", "jpg", "jpeg"]);
                if let Some(p) = ask.pick_file() {
                    self.take_face(&p);
                }
            }
            let there = self.people.iter().any(|(p, t)| p.dir == me && t.is_some());
            if there && ui.key("Remove").clicked() {
                let _ = std::fs::remove_file(me.join("face.png"));
                self.read_people();
            }
        });
        row(ui, "Someone else", |ui| {
            if ui.key("Add profile").clicked() {
                if let Some(st) = &self.store {
                    match crate::people::add(&root_dir(), st) {
                        Ok(_) => self.read_people(),
                        Err(e) => self.status = format!("Could not add a profile: {e:#}"),
                    }
                }
            }
            // The first one's folder holds the others.
            let others = self.people.iter().enumerate().skip(1);
            let others: Vec<_> = others.filter(|(_, (p, _))| p.dir != me).collect();
            if whole() && !others.is_empty() {
                ui.menu_button("Delete", |ui| {
                    for (i, (p, _)) in others {
                        let name = shown_name(&p.name, i);
                        let what = format!("Delete {name}, with recordings");
                        if ui.button(what).clicked() {
                            gone = Some((p.dir.clone(), name));
                            ui.close_menu();
                        }
                    }
                })
                .response
                .on_hover_text("Goes to the recycle bin");
            }
            let what = "No password";
            ui.label(RichText::new(what).small().weak());
        });
        if let Some((dir, name)) = gone {
            self.status = match crate::people::remove(&root_dir(), &dir) {
                Ok(()) => format!("{name} is in the recycle bin"),
                Err(e) => format!("Could not delete {name}: {e}"),
            };
            self.read_people();
        }
    }

    /// Keep a small copy of the picture; the file itself is only read.
    pub(super) fn take_face(&mut self, file: &Path) {
        let pic = std::fs::read(file).ok().and_then(|b| decode_picture(&b));
        let filter = image::imageops::FilterType::Triangle;
        let kept = pic.is_some_and(|p| {
            let small = p.resize_to_fill(192, 192, filter).to_rgb8();
            small.save(data_dir().join("face.png")).is_ok()
        });
        if kept {
            self.read_people();
        } else {
            self.status = format!("Could not open picture: {}", file.display());
        }
    }

    fn settings_part(&mut self, ui: &mut egui::Ui, part: &str) {
        let s = &mut self.set;
        match part {
            "Profile" => self.profile_part(ui),
            "Look" => self.look_part(ui),
            "Text" => {
                for (name, v) in [
                    ("Interface font", &mut s.font),
                    ("Lyric font", &mut s.lyric_font),
                ] {
                    row(ui, name, |ui| {
                        egui::ComboBox::from_id_salt(name)
                            .width(240.0)
                            .selected_text(v.as_str())
                            .show_ui(ui, |ui| {
                                for f in fonts::available() {
                                    ui.selectable_value(v, f.to_string(), f);
                                }
                            });
                    });
                }
                num(
                    ui,
                    "Interface size",
                    &mut s.text_size,
                    11.0..=20.0,
                    1.0,
                    " px",
                );
                num(
                    ui,
                    "Sung line size",
                    &mut s.lyric_size,
                    20.0..=72.0,
                    1.0,
                    " px",
                );
                num(
                    ui,
                    "Lyric list size",
                    &mut s.list_size,
                    11.0..=26.0,
                    1.0,
                    " px",
                );
                yes(ui, "Wider spacing", &mut s.roomy);
                yes(ui, "Note names", &mut s.note_names);
            }
            "Sound" => self.sound_part(ui),
            "Playing" => {
                num(ui, "Arrow keys move", &mut s.step, 1.0..=30.0, 1.0, " s");
                yes(ui, "Lyrics follow the song", &mut s.follow);
                yes(ui, "Screen stays on while playing", &mut s.awake);
                let before = (s.crossfade, s.level);
                let fade = "Fade into the next song";
                num(ui, fade, &mut s.crossfade, 0.0..=12.0, 1.0, " s");
                yes(ui, "Equal loudness", &mut s.level);
                if before != (s.crossfade, s.level) {
                    self.send_sound();
                }
            }
            "Singing" => {
                num(
                    ui,
                    "Play before a line",
                    &mut s.run_up,
                    0.0..=10.0,
                    1.0,
                    " s",
                );
                num(ui, "Pass score", &mut s.pass_score, 30.0..=95.0, 1.0, "");
                let tries = "Misses before it slows down";
                num(ui, tries, &mut s.tries, 1.0..=20.0, 1.0, "");
                row(ui, "First speed in Learn", |ui| {
                    super::screen::speed_keys(ui, &mut s.first_speed);
                });
                yes(ui, "Next line after every try", &mut s.auto_next);
                yes(ui, "Vocals silent in learned lines", &mut s.leave_known);
            }
            "Lyrics" => {
                row(ui, "Search online automatically", |ui| {
                    hud::rocker(ui, &mut s.auto_lyrics, "Search online automatically");
                    let who = "lrclib.net receives the title and artist";
                    ui.label(RichText::new(who).small().weak());
                });
                yes(ui, "Correct shifted lyrics", &mut s.check_timing);
                row(ui, "Dictionary", |ui| {
                    if ui.key("Load").clicked() {
                        self.load_dictionary_dialog();
                    }
                    let shown = match &self.dict {
                        Some(d) => format!("{} words", d.len()),
                        None => "None".into(),
                    };
                    ui.label(RichText::new(shown).weak());
                });
            }
            "Library" => self.library_part(ui),
            "Keys" => self.keys_part(ui),
            "System" => self.system_part(ui),
            _ => self.about_part(ui),
        }
    }

    pub(super) fn look_for_devices(&mut self) {
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(devices::names());
            ctx.request_repaint();
        });
        self.devices_rx = Some(rx);
    }

    pub(super) fn devices_found(&mut self) {
        if let Some(Ok(found)) = self.devices_rx.as_ref().map(|rx| rx.try_recv()) {
            self.devices = found;
            self.devices_rx = None;
        }
    }

    fn sound_part(&mut self, ui: &mut egui::Ui) {
        self.devices_found();
        let level = self.mic.as_ref().filter(|_| self.checking.is_some());
        let level = level.map(|m| m.level());
        let mut listen = level.is_some();
        let s = &mut self.set;
        device(ui, "Headphones", &mut s.output, &self.devices.outputs);
        let mut ms = s.sound_delay * 1000.0;
        num(ui, "Headphone delay", &mut ms, 0.0..=500.0, 5.0, " ms");
        s.sound_delay = ms / 1000.0;
        row(ui, "Measure headphone delay", |ui| self.delay_keys(ui));
        let s = &mut self.set;
        device(ui, "Microphone", &mut s.mic, &self.devices.inputs);
        row(ui, "Microphone level", |ui| {
            ui.unfold(&mut listen, "Test");
            widgets::meter(ui, level.unwrap_or(0.0) * 3.0, Vec2::new(240.0, 12.0));
        });
        row(ui, "Clean vocals", |ui| self.clean_keys(ui));
        let s = &mut self.set;
        let mut ms = s.voice_delay * 1000.0;
        num(ui, "Voice delay", &mut ms, -500.0..=500.0, 5.0, " ms");
        s.voice_delay = ms / 1000.0;
        row(ui, "Devices", |ui| {
            if ui.key("Look again").clicked() {
                self.look_for_devices();
            }
        });
        let free = self.singing.is_none() && self.practice.is_none();
        if listen != level.is_some() && free {
            self.set_checking(listen);
        }
    }

    fn keys_part(&mut self, ui: &mut egui::Ui) {
        let mut key = |ui: &mut egui::Ui, act: Act, name: &str| {
            row(ui, name, |ui| {
                let waiting = self.new_key == Some(act);
                let text = match self.keys.1.get(act) {
                    _ if waiting => "Press a key".into(),
                    Some(k) => k.label(),
                    None => "None".into(),
                };
                let k = Key::new(text).on(waiting);
                let r = ui.add(k.min_size(Vec2::new(110.0, 0.0)));
                if r.on_hover_text("Click, then press the new key").clicked() {
                    self.new_key = (!waiting).then_some(act);
                }
            });
        };
        if whole() && ui.available_width() > 700.0 {
            let half = ACTS.len().div_ceil(2);
            ui.spacing_mut().item_spacing.x = 28.0;
            ui.columns(2, |cols| {
                for (ui, acts) in cols.iter_mut().zip(ACTS.chunks(half)) {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    acts.iter().for_each(|a| key(ui, a.0, a.2));
                }
            });
        } else {
            ACTS.iter().for_each(|a| key(ui, a.0, a.2));
        }
        row(ui, "All keys", |ui| {
            if ui.key("Reset keys").clicked() {
                self.set.keys.clear();
            }
        });
    }

    fn look_part(&mut self, ui: &mut egui::Ui) {
        if whole() {
            self.theme_cards(ui);
            ui.add_space(6.0);
        }
        let before = self.chosen_theme();
        let mut t = before;
        row(ui, "Theme", |ui| {
            ui.unfold(&mut self.theme_edit, "Edit");
            self.theme_file(ui, &t);
        });
        if self.theme_edit && whole() {
            self.edit_theme(ui, &mut t);
        }
        if t != before {
            self.set.custom = t.to_text();
            self.set.theme = "Custom".into();
        }
        if whole() {
            ui.add_space(6.0);
            if fits("Winamp skins") {
                ui.label(RichText::new("Winamp skins").size(15.0));
                self.skins_part(ui);
            }
            ui.add_space(6.0);
        }
        let s = &mut self.set;
        for (name, v, all) in [
            ("Library", &mut s.library_look, &looks::LIBRARY[..]),
            ("Names in the library", &mut s.names_look, &looks::NAMES),
            ("Player", &mut s.player_look, &looks::PLAYER),
            ("Small window", &mut s.widget, &widget::KINDS),
        ] {
            row(ui, name, |ui| {
                for x in all {
                    ui.pick(v, x.to_string(), *x);
                }
            });
        }
        let mut size = s.widget_size * 100.0;
        num(ui, "Small window size", &mut size, 50.0..=200.0, 5.0, "%");
        s.widget_size = size / 100.0;
        row(ui, "Picture behind the window", |ui| {
            if ui.key("Choose").clicked() {
                let ask = rfd::FileDialog::new().add_filter("Pictures", &["png", "jpg", "jpeg"]);
                if let Some(p) = ask.pick_file() {
                    self.set.picture = p.to_string_lossy().into_owned();
                }
            }
            if !self.set.picture.is_empty() {
                if ui.key("Remove").clicked() {
                    self.set.picture.clear();
                }
                let name = Path::new(&self.set.picture).file_name();
                let name = name.unwrap_or_default().to_string_lossy();
                ui.label(RichText::new(name).weak());
            }
        });
        if self.picture.is_some() {
            let mut glass = self.set.glass * 100.0;
            num(ui, "See-through panels", &mut glass, 2.0..=70.0, 1.0, "%");
            self.set.glass = glass / 100.0;
        }
        row(ui, "Behind the notes", |ui| {
            egui::ComboBox::from_id_salt("scene")
                .width(240.0)
                .selected_text(self.set.scene.as_str())
                .show_ui(ui, |ui| {
                    let all = Scene::NAMES.iter().map(|x| x.0);
                    for name in std::iter::once(scene::BY_THEME).chain(all) {
                        ui.selectable_value(&mut self.set.scene, name.to_string(), name);
                    }
                });
        });
        let s = &mut self.set;
        let mut dark = s.scene_dark * 100.0;
        num(
            ui,
            "Dimming behind the notes",
            &mut dark,
            0.0..=90.0,
            1.0,
            "%",
        );
        s.scene_dark = dark / 100.0;
        yes(ui, "Pale notes", &mut s.pale_notes);
        yes(ui, "Note borders", &mut s.note_edge);
        yes(ui, "Cover behind the song name", &mut s.backdrop);
        let mut dark = s.backdrop_dark * 100.0;
        num(ui, "Cover dimming", &mut dark, 40.0..=95.0, 1.0, "%");
        s.backdrop_dark = dark / 100.0;
    }

    fn theme_cards(&mut self, ui: &mut egui::Ui) {
        let own = self.themes.iter().map(|(n, t)| (n.clone(), *t));
        let built = theme::BUILT_IN.iter().map(|(n, t)| (n.to_string(), *t));
        let mut all: Vec<_> = built.chain(own).collect();
        if !self.set.custom.is_empty() {
            all.push(("Custom".into(), Theme::parse(&self.set.custom)));
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(16.0);
            for (name, mut t) in all {
                let back = t.picture.file().and_then(|file| {
                    let id = egui::Id::new(("theme picture", t.picture as u8));
                    let have = ui.data(|d| d.get_temp::<egui::TextureHandle>(id));
                    have.or_else(|| {
                        let pic = read_picture(file)?;
                        let how = egui::TextureOptions::LINEAR;
                        let h = ui.ctx().load_texture("theme picture", pic, how);
                        ui.data_mut(|d| d.insert_temp(id, h.clone()));
                        Some(h)
                    })
                });
                if back.is_some() {
                    t.glass = self.set.glass as f32;
                }
                if theme_card(ui, &name, t, back.as_ref(), self.set.theme == name) {
                    self.set.theme = name;
                }
            }
        });
    }

    /// Save the colours in use under a name.
    fn theme_file(&mut self, ui: &mut egui::Ui, t: &Theme) {
        ui.add(
            egui::TextEdit::singleline(&mut self.theme_name)
                .hint_text("Name")
                .desired_width(130.0),
        );
        let name: String = self.theme_name.trim().to_string();
        if ui.add_enabled(can_be(&name), Key::new("Save")).clicked() {
            self.keep_theme(name, t);
        }
        let tip =
            "A theme file, skin.xml of a Mixxx skin, or a base16 file. Only its colours are taken";
        if ui.key("Open").on_hover_text(tip).clicked() {
            let ask = rfd::FileDialog::new();
            if let Some(f) = ask
                .add_filter("Themes", &["theme", "xml", "yaml", "yml"])
                .pick_file()
            {
                self.open_theme(&f);
            }
        }
        if ui.key("Reload files").clicked() {
            self.themes = theme::saved(&themes_dir());
        }
        if ui.key("Folder").clicked() {
            let dir = themes_dir();
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::process::Command::new("explorer").arg(dir).spawn();
        }
    }

    fn keep_theme(&mut self, name: String, t: &Theme) {
        let dir = themes_dir();
        let file = dir.join(format!("{name}.theme"));
        let res = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&file, t.to_text()));
        match res {
            Ok(()) => {
                self.themes = theme::saved(&dir);
                self.status = format!("{name} is kept");
                self.set.theme = name;
                self.theme_name.clear();
            }
            Err(e) => self.status = format!("Could not save the theme: {e}"),
        }
    }

    /// Made into one of ours, kept with the others and put on.
    pub fn open_theme(&mut self, file: &std::path::Path) {
        let all = match crate::theme_from::open(file) {
            Ok(x) => x,
            Err(e) => {
                self.status = format!("Could not open the theme: {e}");
                return;
            }
        };
        // The first is put on, so it comes last.
        for (name, t) in all.into_iter().rev() {
            // One that is there already is never written over.
            let free = |n: &String| can_be(n) && self.themes.iter().all(|x| x.0 != *n);
            let more = (2..100).map(|k| format!("{name} {k}"));
            let name = std::iter::once(name.clone()).chain(more).find(free);
            if let Some(name) = name {
                self.keep_theme(name, &t);
            }
        }
    }

    fn edit_theme(&mut self, ui: &mut egui::Ui, t: &mut Theme) {
        ui.add_space(6.0);
        egui::Grid::new("colours")
            .num_columns(4)
            .spacing([24.0, 8.0])
            .min_col_width(130.0)
            .show(ui, |ui| {
                for (i, (_, name, c)) in t.colours().into_iter().enumerate() {
                    ui.label(name);
                    ui.horizontal(|ui| {
                        ui.color_edit_button_srgba(c);
                        let hex = format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b());
                        ui.label(RichText::new(hex).monospace().small().weak());
                    });
                    if i % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
        ui.add_space(6.0);
        let mut corner = t.corner as f64;
        let most = theme::MOST_ROUND as f64;
        num(ui, "Corners", &mut corner, 0.0..=most, 1.0, " px");
        t.corner = corner as u8;
        yes(ui, "Shine and shadows", &mut t.bevel);
        yes(ui, "Records on the decks", &mut t.record);
        yes(ui, "Large, simple controls", &mut t.simple);
    }

    fn library_part(&mut self, ui: &mut egui::Ui) {
        let (mut forget, mut add) = (None, false);
        let (mut check, busy) = (false, self.scan_rx.is_some());
        for f in &self.folders {
            row(ui, "Music folder", |ui| {
                let k = ui.add_enabled(!busy, Key::new("Remove"));
                if k.on_hover_text("Files are not deleted").clicked() {
                    forget = Some(f.clone());
                }
                ui.label(f);
            });
        }
        row(ui, "More music", |ui| {
            add = ui.key("Add folder").clicked();
            let any = !self.folders.is_empty() && !busy;
            check = ui.add_enabled(any, Key::new("Check for changes")).clicked();
            if busy {
                ui.spinner();
            }
        });
        yes(ui, "Check at start", &mut self.set.scan);
        if add {
            self.add_folder();
        }
        if let (Some(f), Some(st)) = (forget, &self.store) {
            let _ = st.remove_folder(&f);
            self.reload_tracks();
        }
        if check {
            self.start_scan();
        }
    }

    fn system_part(&mut self, ui: &mut egui::Ui) {
        let dj = self.dj_only;
        let s = &mut self.set;
        yes(ui, "Open the last song", &mut s.reopen);
        yes(ui, "Crovious", &mut s.crovious);
        if s.crovious {
            yes(ui, "Crovious's text box", &mut s.crovious_box);
        }
        let name = "Pictures a second, playing";
        num(ui, name, &mut s.fps, 10.0..=60.0, 5.0, "");
        let name = "Pictures a second, singing";
        num(ui, name, &mut s.fps_sing, 20.0..=60.0, 5.0, "");
        let name = "Pictures a second, behind";
        num(ui, name, &mut s.fps_away, 1.0..=30.0, 1.0, "");
        #[cfg(windows)]
        row(ui, "Start menu", |ui| {
            let there = crate::install::shortcut(dj).is_some_and(|s| s.exists());
            let text = if there { "Remove" } else { "Add" };
            if ui.key(text).clicked() {
                let done = if there {
                    crate::install::remove(dj)
                } else {
                    crate::install::add(dj)
                };
                self.status = match done {
                    Ok(()) if there => "Removed from the Start menu".into(),
                    Ok(()) => "Added to the Start menu".into(),
                    Err(e) => format!("Could not change the Start menu: {e}"),
                };
            }
        });
        row(ui, "All settings", |ui| {
            let k = Key::new("Reset").fill(th().miss);
            if ui.add(k).clicked() {
                self.set = Settings {
                    custom: self.set.custom.clone(),
                    last_song: self.set.last_song.clone(),
                    ..Settings::default()
                };
                self.send(Command::SetVolume(1.0));
            }
        });
    }

    fn about_part(&mut self, ui: &mut egui::Ui) {
        row(ui, "Version", |ui| {
            ui.label(env!("CARGO_PKG_VERSION"));
        });
        row(ui, "Data", |ui| {
            let dir = data_dir();
            if ui.key("Folder").clicked() {
                let _ = std::process::Command::new("explorer").arg(&dir).spawn();
            }
            ui.label(RichText::new(dir.display().to_string()).weak());
        });
        row(ui, "Source", |ui| {
            ui.hyperlink(SOURCE);
        });
        row(ui, "Licences and credits", |ui| {
            if ui.key("Open").clicked() {
                if let Err(e) = open_licences() {
                    self.status = format!("Could not open the licences: {e}");
                }
            }
        });
        feedback(ui);
    }
}

/// Whether a theme can have this name, which is also that of its file.
fn can_be(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*', '.'])
        && name != "Custom"
        && theme::BUILT_IN.iter().all(|b| b.0 != name)
}

pub(super) fn themes_dir() -> PathBuf {
    data_dir().join("Themes")
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_skin_is_opened_kept_and_put_on() {
        let dir = std::env::temp_dir().join(format!("corvio-skin-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("skin.xml");
        let scheme = |n: &str, c: &str| {
            let var = r#"<SetVariable name="SignalColor_12">"#;
            format!("<Scheme><Name>{n}</Name>{var}{c}</SetVariable></Scheme>")
        };
        let all = scheme("One", "#ff9000") + &scheme("T/wo", "#00b0ff");
        let style = "<Style>#Mixxx { background-color: #202020 }</Style>";
        std::fs::write(&file, format!("<skin>{all}{style}</skin>")).unwrap();
        let look = crate::look::Look::new();
        let state = look.app.state();
        let mut app = state.app();
        app.open_theme(&file);
        let base = dir.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(app.set.theme, format!("{base} One"));
        assert_eq!(
            app.chosen_theme().song,
            egui::Color32::from_rgb(255, 144, 0)
        );
        app.open_theme(&file);
        assert_eq!(
            app.set.theme,
            format!("{base} One 2"),
            "nothing is written over"
        );
        let names: Vec<_> = app.themes.iter().map(|t| t.0.clone()).collect();
        assert!(names.contains(&format!("{base} Two")), "{names:?}");
        std::fs::write(&file, "nothing").unwrap();
        app.open_theme(&file);
        assert!(app.status.starts_with("Could not open"), "{}", app.status);
        for n in names.iter().filter(|n| n.starts_with(&base)) {
            std::fs::remove_file(super::themes_dir().join(format!("{n}.theme"))).unwrap();
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn settings_are_found_by_name_and_by_part() {
        let mut look = crate::look::Look::new();
        look.run("click:Settings;wait:0.1");
        assert!(look.shows("Theme") && look.shows("Look"));
        look.run("click:Singing;wait:0.1");
        assert_eq!(look.app.state().app().settings_here, "Singing");
        look.app.state().app().settings_find = "delay".into();
        look.wait(0.1);
        assert!(look.shows("Voice delay") && look.shows("Headphone delay"));
        assert!(!look.shows("Pass score") && !look.shows("Theme"));
        look.app.state().app().settings_find = "singing".into();
        look.wait(0.1);
        assert!(look.shows("Pass score") && !look.shows("Voice delay"));
    }

    #[test]
    fn someone_else_gets_a_profile_and_a_picture() {
        use super::*;
        let mut look = crate::look::Look::new();
        look.run("click:Settings;wait:0.1");
        assert!(!look.shows("Delete"));
        look.run("click:Add profile;wait:0.2;click:Delete;wait:0.2");
        look.run("shot:profile_delete;click:Delete Profile 2, with recordings;wait:0.2");
        assert_eq!(look.app.state().app().people.len(), 1);
        look.run("click:Add profile;wait:0.2");
        let (first, two) = {
            let state = look.app.state();
            let mut app = state.app();
            assert_eq!(app.people.len(), 2);
            let file = root_dir().join("large.png");
            image::RgbImage::new(500, 300).save(&file).unwrap();
            app.take_face(&file);
            assert!(app.people[0].1.is_some() && app.people[1].1.is_none());
            let dirs = (app.people[0].0.dir.clone(), app.people[1].0.dir.clone());
            assert_eq!(data_dir(), dirs.0);
            app.change_person(&dirs.1);
            dirs
        };
        assert_eq!(data_dir(), two);
        assert!(first.join("corvio.db").exists());
        crate::people::choose(&root_dir(), &first).unwrap();
    }
}
