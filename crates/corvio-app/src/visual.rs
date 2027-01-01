//! What moves in the header while a song plays: bars, a wave, or the record
//! itself, which can be turned by hand.

use corvio_core::audio::buffer::AudioBuffer;
use corvio_core::dsp::spectrum::Spectrum;
use egui::{Color32, Pos2, Rect, Sense, Shape, Stroke, TextureHandle, TextureId, Ui, Vec2};

use crate::theme::{on, shade, th};

/// The choices, in the order a click goes through them.
pub const KINDS: [&str; 3] = ["Bars", "Wave", "Record"];
/// Seconds for one turn at 33 and a third.
pub const TURN: f64 = 1.8;
const BARS: usize = 24;

#[derive(Default)]
pub struct Visual {
    spectrum: Option<Spectrum>,
    level: [f32; BARS],
    /// Markers that fall slowly from the top of each bar.
    top: [f32; BARS],
    /// The record's grooves, and the song and colours they were cut for.
    disc: Option<((usize, usize, Color32, Color32, usize), TextureHandle)>,
    /// Hairlines, dust and prints of fingers, by which it is seen to turn.
    wear: Option<TextureHandle>,
}

pub enum Hand {
    /// Clicked: show the next kind.
    Next,
    /// The record is being turned: move the song by this many seconds.
    Turn(f64),
}

pub struct Show<'a> {
    pub kind: &'a str,
    pub sound: &'a AudioBuffer,
    pub pos: f64,
    pub playing: bool,
    pub cover: Option<TextureId>,
    /// Printed on the label when there is no cover.
    pub title: &'a str,
    pub artist: &'a str,
    /// The song may be moved by hand.
    pub free: bool,
}

impl Visual {
    pub fn paint(&mut self, ui: &mut Ui, rect: Rect, s: &Show) -> Option<Hand> {
        let r = ui.interact(rect, ui.id().with("visual"), Sense::click_and_drag());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Visual"));
        let r = r.on_hover_text("Click to change");
        let p = ui.painter().with_clip_rect(rect);
        match s.kind {
            "Bars" => self.bars(&p, rect, s),
            "Wave" => wave(&p, rect, s),
            // A ring is drawn by the deck it is on, and held like a record.
            "Record" | "Ring" => {
                let c = rect.center();
                if s.kind == "Record" {
                    self.record(&p, c, rect.height() * 0.5, s);
                }
                if s.free {
                    if r.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                    }
                    if let (true, Some(now)) = (r.dragged(), r.interact_pointer_pos()) {
                        let (a, b) = (now - r.drag_delta() - c, now - c);
                        // Near the middle a small move would be half a turn.
                        if a.length() > 6.0 && b.length() > 6.0 {
                            let by = (a.x * b.y - a.y * b.x).atan2(a.dot(b)) as f64;
                            return Some(Hand::Turn(by / std::f64::consts::TAU * TURN));
                        }
                        return Some(Hand::Turn(0.0));
                    }
                }
            }
            _ => {}
        }
        r.clicked().then_some(Hand::Next)
    }

    /// How high each bar is now; they fall slower than they rise.
    pub fn levels(&mut self, s: &Show, dt: f32) -> [f32; BARS] {
        let mut now = [0.0; BARS];
        if s.playing {
            let sp = self.spectrum.get_or_insert_with(Spectrum::default);
            sp.bands(s.sound, s.pos, &mut now);
        }
        for (level, n) in self.level.iter_mut().zip(now) {
            *level = n.max(*level - 2.2 * dt);
        }
        self.level
    }

    fn bars(&mut self, p: &egui::Painter, rect: Rect, s: &Show) {
        let dt = p.ctx().input(|i| i.stable_dt).min(0.1);
        let t = th();
        let step = rect.width() / BARS as f32;
        for (k, _) in self.levels(s, dt).into_iter().enumerate() {
            self.top[k] = self.level[k].max(self.top[k] - 0.5 * dt);
            let x = rect.left() + k as f32 * step;
            let y = |v: f32| rect.bottom() - 2.0 - v * (rect.height() - 6.0);
            let bar = |a: f32, b: f32| Rect::from_x_y_ranges(x + 1.0..=x + step - 1.0, a..=b);
            p.rect_filled(bar(y(self.level[k]), rect.bottom()), 1.0, t.song);
            let cap = y(self.top[k]) - 3.0;
            p.rect_filled(bar(cap, cap + 2.0), 0.0, t.text.gamma_multiply(0.6));
        }
    }

    /// Still falling after the song stopped?
    pub fn settling(&self) -> bool {
        self.top.iter().any(|x| *x > 0.0)
    }
}

fn wave(p: &egui::Painter, rect: Rect, s: &Show) {
    let t = th();
    let mid = rect.center().y;
    if !s.playing {
        p.hline(rect.x_range(), mid, Stroke::new(1.5, t.weak));
        return;
    }
    let sr = s.sound.sample_rate as f64;
    let at = (s.pos * sr) as isize;
    let x = |i: isize| s.sound.get(0, i);
    // Start where the wave rises through zero, so it stands still.
    let from = (at..at + 1200)
        .find(|&i| x(i) <= 0.0 && x(i + 1) > 0.0)
        .unwrap_or(at);
    let n = rect.width() as isize / 2;
    let line = (0..n).map(|k| {
        let v = x(from + k * 6).clamp(-1.0, 1.0);
        Pos2::new(rect.left() + k as f32 * 2.0, mid - v * rect.height() * 0.48)
    });
    p.add(Shape::line(line.collect(), Stroke::new(1.5, t.song)));
}

/// Where on a record the grooves begin and end, and its label ends, as parts
/// of its radius.
const GROOVES: (f32, f32) = (0.955, 0.475);
const LABEL: f32 = 0.40;

/// A record cut from this sound: loud parts are rough and catch the light,
/// quiet ones are smooth and dark. The light stays where it is while a record
/// turns and its grooves are circles, so this picture never has to turn.
/// It is `side` pixels wide.
fn cut(sound: &AudioBuffer, black: Color32, light: Color32, side: usize) -> egui::ColorImage {
    const TURNS: usize = 150;
    let step = (sound.len() / TURNS).max(1);
    let mut loud: Vec<f32> = (0..TURNS)
        .map(|k| {
            let some = (0..200).map(|i| sound.get(0, (k * step + i * step / 200) as isize));
            (some.map(|x| x * x).sum::<f32>() / 200.0).sqrt()
        })
        .collect();
    let most = loud.iter().fold(1e-4_f32, |a, b| a.max(*b));
    loud.iter_mut().for_each(|x| *x = (*x / most).sqrt());
    let rough = |k: i32| {
        let h = (k as u32).wrapping_mul(2_654_435_761) >> 16;
        h as f32 / 65_536.0
    };
    let half = side as f32 * 0.5;
    let mut px = Vec::with_capacity(side * side);
    for y in 0..side {
        for x in 0..side {
            let at = Vec2::new(x as f32 + 0.5 - half, y as f32 + 0.5 - half) / half;
            let d = at.length();
            if d >= 1.0 {
                px.push(Color32::TRANSPARENT);
                continue;
            }
            let way = at / d.max(1e-3);
            // The lamp is above, a little to the left. Grooves throw its light
            // along two opposite wedges, a wide one and a narrow one in it.
            let to = (way.x * -0.42 + way.y * -0.907).abs();
            let across = (way.x * 0.93 + way.y * -0.36).abs();
            let wedge = to.powi(26) * 0.34 + to.powi(5) * 0.10 + across.powi(40) * 0.10;
            let shine = if d > 0.988 {
                // The rounded edge: lit on the side of the lamp.
                0.05 + 0.40 * (-way.y * 0.9 - way.x * 0.42).max(0.0)
            } else if d > GROOVES.0 {
                0.03 + wedge * 0.55
            } else if d > GROOVES.1 {
                let f = (GROOVES.0 - d) / (GROOVES.0 - GROOVES.1);
                let turn = f * TURNS as f32;
                let k = (turn as usize).min(TURNS - 1);
                let next = loud[(k + 1).min(TURNS - 1)];
                let l = loud[k] + (next - loud[k]) * turn.fract();
                let line = rough((d * half * 0.9) as i32) - 0.5;
                0.015
                    + l * 0.035
                    + line * 0.030 * (0.4 + l)
                    + wedge * (0.45 + 0.75 * l + line * 0.7)
            } else {
                // Smooth up to the label, with the groove the needle runs out in.
                let out = (d - 0.445).abs() < 0.0022;
                0.02 + wedge * 0.5 + if out { 0.10 } else { 0.0 }
            };
            let c = mixed(black, light, shine.clamp(0.0, 1.0));
            // A soft outer edge.
            let a = ((1.0 - d) * half).min(1.0);
            px.push(c.gamma_multiply(a));
        }
    }
    egui::ColorImage {
        size: [side, side],
        pixels: px,
    }
}

/// Marks on the vinyl, in white. They turn with it and catch the light.
fn wear() -> egui::ColorImage {
    const SIDE: usize = 640;
    let mut a = vec![0.0f32; SIDE * SIDE];
    // Always the same marks: a small generator with a fixed start.
    let mut seed = 7u32;
    let mut some = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    let half = SIDE as f32 * 0.5;
    let mut dab = |x: f32, y: f32, by: f32| {
        let (fx, fy) = (x.floor(), y.floor());
        for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            let part = (1.0 - (x - fx - dx).abs()) * (1.0 - (y - fy - dy).abs());
            let (i, j) = ((fx + dx) as usize, (fy + dy) as usize);
            if i < SIDE && j < SIDE {
                a[j * SIDE + i] = a[j * SIDE + i].max(by * part);
            }
        }
    };
    let on = |d: f32| (LABEL + 0.05..0.97).contains(&d);
    for k in 0..24 {
        // Hairlines lie nearly along the grooves; some cross them.
        let (mut d, mut turn) = (0.47 + 0.48 * some(), some() * std::f32::consts::TAU);
        let long = 0.08 + 0.5 * some();
        let out = (some() - 0.5) * if k % 5 == 0 { 0.9 } else { 0.05 };
        let by = 0.05 + 0.13 * some();
        let steps = (long * half) as usize;
        for i in 0..steps {
            let f = i as f32 / steps as f32;
            if on(d) {
                let at = Vec2::angled(turn) * d * half;
                dab(half + at.x, half + at.y, by * (f * (1.0 - f) * 4.0).sqrt());
            }
            turn += 1.0 / (half * d);
            d += out / half;
        }
    }
    for _ in 0..70 {
        let d = 0.47 + 0.48 * some();
        let at = Vec2::angled(some() * std::f32::consts::TAU) * d * half;
        dab(half + at.x, half + at.y, 0.12 + 0.3 * some());
    }
    // No record is quite flat: one side is a little brighter than the other.
    let mut px = Vec::with_capacity(SIDE * SIDE);
    for (i, mark) in a.into_iter().enumerate() {
        let (x, y) = (
            (i % SIDE) as f32 + 0.5 - half,
            (i / SIDE) as f32 + 0.5 - half,
        );
        let at = Vec2::new(x, y) / half;
        let d = at.length();
        let slope = match on(d) {
            true => 0.055 * (0.5 + 0.5 * at.x / d).powi(3) + 0.03 * (0.5 - 0.5 * at.y / d).powi(8),
            false => 0.0,
        };
        px.push(Color32::from_white_alpha(
            ((mark + slope).min(1.0) * 255.0) as u8,
        ));
    }
    egui::ColorImage {
        size: [SIDE, SIDE],
        pixels: px,
    }
}

pub fn mixed(a: Color32, b: Color32, f: f32) -> Color32 {
    let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * f).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

impl Visual {
    fn record(&mut self, p: &egui::Painter, c: Pos2, radius: f32, s: &Show) {
        let t = th();
        let r = radius - 1.0;
        let angle = (s.pos / TURN).fract() as f32 * std::f32::consts::TAU;
        let black = shade(if t.is_light() { t.text } else { t.well }, -0.5);
        let light = if t.is_light() { t.panel } else { t.text };
        // A large picture made this small by the graphics card would be ragged.
        let tiny = r * p.ctx().pixels_per_point() < 60.0;
        let side = if tiny { 96 } else { 720 };
        let key = (
            s.sound as *const _ as usize,
            s.sound.len(),
            black,
            light,
            side,
        );
        if !t.bevel {
            // No light on it: a mark shows that it turns.
            p.circle_filled(c, r, black);
            p.circle_stroke(c, r, Stroke::new(1.0, t.edge));
            let way = Vec2::angled(angle) * r;
            let mark = Stroke::new((r * 0.025).max(1.5), t.text);
            p.line_segment([c + way * 0.80, c + way * 0.94], mark);
        } else if self.disc.as_ref().is_none_or(|d| d.0 != key) {
            let pic = cut(s.sound, black, light, side);
            self.disc = Some((
                key,
                p.ctx()
                    .load_texture("disc", pic, egui::TextureOptions::LINEAR),
            ));
        }
        let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        if let Some((_, disc)) = self.disc.as_ref().filter(|_| t.bevel) {
            let all = Rect::from_center_size(c, Vec2::splat(2.0 * r));
            p.image(disc.id(), all, whole, Color32::WHITE);
        }
        // The light stays; the marks on the vinyl and the label turn as one.
        if !tiny && t.bevel {
            let wear = self.wear.get_or_insert_with(|| {
                p.ctx()
                    .load_texture("wear", wear(), egui::TextureOptions::LINEAR)
            });
            let middle = Vec2::splat(0.5);
            let ink = light.gamma_multiply(0.75);
            crate::parts::swung(p, wear.id(), Vec2::splat(2.0 * r), (c, middle), angle, ink);
        }

        // The label: the cover cut round, or plain paper with the title.
        let turn = egui::emath::Rot2::from_angle(angle);
        let label = r * LABEL;
        p.circle_filled(c, label + 1.5, shade(black, -0.4));
        let mut m = match s.cover {
            Some(id) => egui::Mesh::with_texture(id),
            None => egui::Mesh::default(),
        };
        let paper = shade(t.song, -0.08);
        let mut corner = |at: Vec2, far: f32, solid: bool| {
            m.vertices.push(egui::epaint::Vertex {
                pos: c + turn * at * far,
                uv: match s.cover {
                    Some(_) => Pos2::new(0.5, 0.5) + at * 0.5,
                    None => egui::epaint::WHITE_UV,
                },
                color: match s.cover {
                    _ if !solid => Color32::TRANSPARENT,
                    Some(_) => Color32::WHITE,
                    None => paper,
                },
            });
        };
        corner(Vec2::ZERO, 0.0, true);
        const N: u32 = 64;
        // The rim fades over one pixel, or a small label would be jagged.
        let pixel = 1.0 / p.ctx().pixels_per_point();
        for (far, solid) in [(label, true), (label + pixel, false)] {
            for k in 0..N {
                let at = Vec2::angled(k as f32 / N as f32 * std::f32::consts::TAU);
                corner(at, far, solid);
            }
        }
        for k in 0..N {
            let (a, b) = (1 + k, 1 + (k + 1) % N);
            m.add_triangle(0, a, b);
            m.add_triangle(a, b, a + N);
            m.add_triangle(b, a + N, b + N);
        }
        p.add(m);
        let ink = shade(on(paper), 0.12);
        if s.cover.is_none() && label > 30.0 {
            let line = Stroke::new(1.0, ink.gamma_multiply(0.55));
            p.circle_stroke(c, label * 0.93, line);
            let print = |text: &str, y: f32, size: f32, wide: f32| {
                let font = egui::FontId::proportional(size);
                let mut job = egui::text::LayoutJob::simple(text.into(), font, ink, wide);
                job.halign = egui::Align::Center;
                job.wrap.max_rows = 1;
                let g = p.layout_job(job);
                let at = c + turn * Vec2::new(0.0, y - g.size().y * 0.5);
                p.add(egui::epaint::TextShape::new(at, g, ink).with_angle(angle));
            };
            print(s.title, -label * 0.45, label * 0.17, label * 1.45);
            print(s.artist, label * 0.42, label * 0.13, label * 1.45);
        }
        if s.cover.is_none() && label <= 30.0 {
            // Too small to print on; one line shows that it turns.
            let at = |x: f32| c + turn * Vec2::new(0.0, -label * x);
            p.line_segment([at(0.45), at(0.85)], Stroke::new(1.5, ink));
        }
        // Pressed into the vinyl: a dent around the hole, and the metal pin.
        p.circle_stroke(
            c,
            label * 0.36,
            Stroke::new(1.0, Color32::from_black_alpha(60)),
        );
        p.circle_stroke(c, label, Stroke::new(1.5, Color32::from_black_alpha(90)));
        let pin = (r * 0.032).max(2.0);
        p.circle_filled(
            c + Vec2::new(0.0, pin * 0.4),
            pin * 1.25,
            Color32::from_black_alpha(130),
        );
        p.circle_filled(c, pin, shade(t.key, 0.30));
        p.circle_filled(c - Vec2::splat(pin * 0.28), pin * 0.45, shade(t.key, 0.75));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loud_parts_of_a_record_catch_more_light() {
        // The first half silent, the second loud.
        let x = |i: usize| {
            if i < 40_000 {
                0.0
            } else {
                (i as f32 * 0.2).sin()
            }
        };
        let sound = AudioBuffer::mono(8000, (0..80_000).map(x).collect());
        let pic = cut(&sound, Color32::BLACK, Color32::WHITE, 720);
        let [w, _] = pic.size;
        // Along the brighter wedge, from the lamp's side.
        let bright = |d: f32| {
            let near = (0..60).map(|k| {
                let at = Vec2::new(-0.42, -0.907) * (d + k as f32 * 0.002);
                let at = (at + Vec2::splat(1.0)) * w as f32 * 0.5;
                pic.pixels[at.y as usize * w + at.x as usize].r() as f32
            });
            near.sum::<f32>() / 60.0
        };
        assert!(
            bright(0.52) > bright(0.80) * 1.3,
            "{} {}",
            bright(0.52),
            bright(0.80)
        );
        assert_eq!(pic.pixels[0], Color32::TRANSPARENT);
    }
}
