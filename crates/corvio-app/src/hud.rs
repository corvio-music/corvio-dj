//! The deck's parts: knobs, faders, lit displays, level ladders, covers that
//! lean towards the mouse. Everything is drawn from the theme's colours and
//! moves only when it is touched.

use egui::{
    epaint::{RectShape, Tessellator, Vertex, WHITE_UV},
    pos2, vec2, Align2, Color32, CursorIcon, FontId, Id, Mesh, Painter, Pos2, Rect, Response,
    Sense, Shape, Stroke, TextureId, Ui, Vec2, WidgetInfo, WidgetType,
};

use crate::controls::{symbol, Icon};
use crate::parts::{self, Part};
use crate::theme::{on, shade, th};

const TAU: f32 = std::f32::consts::TAU;

fn flat(pos: Pos2, color: Color32) -> Vertex {
    Vertex {
        pos,
        uv: WHITE_UV,
        color,
    }
}

/// A rectangle that goes from one colour to another, downwards.
pub fn fade(p: &Painter, r: Rect, top: Color32, bottom: Color32) {
    let mut m = Mesh::default();
    m.vertices.extend([
        flat(r.left_top(), top),
        flat(r.right_top(), top),
        flat(r.left_bottom(), bottom),
        flat(r.right_bottom(), bottom),
    ]);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 2, 3);
    p.add(m);
}

/// A disc lit from the upper left.
pub fn dome(p: &Painter, c: Pos2, r: f32, face: Color32) {
    if !th().bevel {
        p.circle_filled(c, r, face);
        return;
    }
    const N: u32 = 36;
    let mut m = Mesh::default();
    m.vertices
        .push(flat(c - Vec2::splat(r * 0.25), shade(face, 0.16)));
    for k in 0..N {
        let d = Vec2::angled(k as f32 / N as f32 * TAU);
        let light = d.dot(vec2(-0.6, -0.8));
        m.vertices.push(flat(c + d * r, shade(face, light * 0.30)));
        m.add_triangle(0, 1 + k, 1 + (k + 1) % N);
    }
    p.add(m);
}

/// Text that shines a little, as in a lit display.
pub fn glow(p: &Painter, at: Pos2, align: Align2, text: &str, size: f32, color: Color32) -> Rect {
    let g = p.layout_no_wrap(text.to_owned(), FontId::proportional(size), color);
    let r = align.anchor_size(at, g.size());
    halo(p, r.min, &g, color);
    p.galley(r.min, g, color);
    r
}

/// The light around text that shines.
pub fn halo(p: &Painter, at: Pos2, g: &std::sync::Arc<egui::Galley>, color: Color32) {
    if th().is_light() || !th().bevel {
        return;
    }
    let soft = color.gamma_multiply(0.10);
    for k in 0..6 {
        let d = Vec2::angled(k as f32 / 6.0 * TAU) * (1.0 + g.size().y * 0.04);
        p.galley_with_override_text_color(at + d, g.clone(), soft);
    }
}

/// Light that falls from a place to the right and downwards and is gone at the
/// edges, in the colours of a picture.
pub fn cast(p: &Painter, r: Rect, picture: TextureId, strong: f32) {
    const N: u32 = 12;
    let mut m = Mesh::with_texture(picture);
    for j in 0..=N {
        for i in 0..=N {
            let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
            let along = 1.0 - (u * u * (3.0 - 2.0 * u));
            let down = (v * std::f32::consts::PI).sin();
            m.vertices.push(Vertex {
                pos: r.min + r.size() * vec2(u, v),
                uv: pos2(u, v),
                color: Color32::WHITE.gamma_multiply((along * down * strong).max(0.0)),
            });
        }
    }
    for j in 0..N {
        for i in 0..N {
            let a = j * (N + 1) + i;
            m.add_triangle(a, a + 1, a + N + 1);
            m.add_triangle(a + 1, a + N + 1, a + N + 2);
        }
    }
    p.add(m);
}

/// Give a white mesh a colour that changes downwards. Its soft edges stay.
fn dye(m: &mut Mesh, r: Rect, top: Color32, bottom: Color32) {
    for v in &mut m.vertices {
        let f = ((v.pos.y - r.top()) / r.height()).clamp(0.0, 1.0);
        let soft = v.color.a() as f32 / 255.0;
        v.color = top.lerp_to_gamma(bottom, f).gamma_multiply(soft);
    }
}

/// A shape made here, for the pixels of this screen, so that it can be dyed.
fn made(p: &Painter, shape: RectShape) -> Mesh {
    let dots = p.ctx().pixels_per_point();
    let mut m = Mesh::default();
    let mut t = Tessellator::new(dots, Default::default(), [1, 1], Vec::new());
    let half = shape.rect.width() * 0.5;
    if shape.rect.height() == 2.0 * half && shape.corner_radius.nw as f32 >= half {
        // A rectangle as round as this has two corners in one point at each
        // side, and a stray bright pixel there.
        let c = egui::epaint::CircleShape {
            center: shape.rect.center(),
            radius: half - shape.stroke.width * 0.5,
            fill: shape.fill,
            stroke: shape.stroke,
        };
        t.tessellate_circle(c, &mut m);
    } else {
        t.tessellate_rect(&shape, &mut m);
    }
    m
}

/// A smooth body, going from one colour to another.
fn solid(p: &Painter, r: Rect, round: u8, top: Color32, bottom: Color32) -> Shape {
    let mut m = made(p, RectShape::filled(r, round, Color32::WHITE));
    dye(&mut m, r, top, bottom);
    m.into()
}

/// A line one pixel wide just inside `r`.
fn rim(p: &Painter, r: Rect, round: u8, top: Color32, bottom: Color32) -> Shape {
    let line = Stroke::new(1.0 / p.ctx().pixels_per_point(), Color32::WHITE);
    let shape = RectShape::stroke(r, round, line, egui::StrokeKind::Inside);
    let mut m = made(p, shape);
    dye(&mut m, r, top, bottom);
    m.into()
}

/// The same without light or shadow: one colour and a thin line around it.
fn plain(p: &Painter, r: Rect, round: u8, face: Color32) -> Shape {
    let t = th();
    let line = Stroke::new(1.0 / p.ctx().pixels_per_point(), t.edge);
    RectShape::new(r, round, face, line, egui::StrokeKind::Inside).into()
}

/// Something of the same material as the panel it stands on: a soft shadow,
/// light from above, one bright line. Pressed, it lies in the panel.
pub fn block(p: &Painter, r: Rect, round: u8, face: Color32, down: bool) -> Shape {
    let t = th();
    let white = Color32::from_white_alpha;
    let black = Color32::from_black_alpha;
    let light = t.is_light();
    if !t.bevel {
        let face = if down { shade(face, -0.25) } else { face };
        return plain(p, r, round, face);
    }
    if down {
        return Shape::Vec(vec![
            solid(
                p,
                r,
                round,
                shade(face, if light { -0.16 } else { -0.34 }),
                shade(face, if light { -0.08 } else { -0.20 }),
            ),
            rim(p, r, round, black(120), white(if light { 120 } else { 16 })),
        ]);
    }
    let shadow = egui::Shadow {
        offset: [0, 1],
        blur: 4,
        spread: 0,
        color: black(if light { 60 } else { 130 }),
    };
    Shape::Vec(vec![
        shadow.as_shape(r, round).into(),
        solid(p, r, round, shade(face, 0.03), shade(face, -0.03)),
        rim(p, r, round, white(if light { 170 } else { 20 }), white(8)),
    ])
}

/// A button: a hollow in whatever it lies on. Its upper edge throws a soft
/// shadow into it, its lower edge catches the light.
pub fn dent(p: &Painter, r: Rect, round: u8, tint: Option<Color32>, near: bool, down: bool) {
    let t = th();
    let light = t.is_light();
    let round = round.min((r.height() * 0.5) as u8);
    let mut face = t.key;
    if let Some(c) = tint {
        face = face.lerp_to_gamma(c, 0.14);
    }
    if near {
        face = shade(face, if light { 0.35 } else { 0.07 });
    }
    if !t.bevel {
        let face = if down { shade(face, -0.25) } else { face };
        p.add(plain(p, r, round, face));
        return;
    }
    let deep = match (light, down) {
        (true, false) => 0.05,
        (true, true) => 0.14,
        (false, false) => 0.52,
        (false, true) => 0.64,
    };
    p.add(solid(
        p,
        r,
        round,
        shade(face, -deep),
        shade(face, -deep * 0.85),
    ));
    let dot = 1.0 / p.ctx().pixels_per_point();
    let clear = Color32::TRANSPARENT;
    for (k, dark) in [90u8, 48, 22, 8].into_iter().enumerate() {
        let dark = if light { dark / 3 } else { dark };
        let within = r.shrink(k as f32 * dot);
        let round = round.saturating_sub(k as u8 / 2);
        p.add(rim(
            p,
            within,
            round,
            Color32::from_black_alpha(dark),
            clear,
        ));
    }
    let lip = Color32::from_white_alpha(if light { 230 } else { 20 });
    p.add(rim(p, r.expand(dot), round, clear, lip));
}

/// The wall of the window, lighter above.
pub fn wall(p: &Painter, r: Rect) {
    let t = th();
    let plain = Rect::from_min_max(WHITE_UV, WHITE_UV);
    picture(p, TextureId::default(), r, plain, [t.case, t.low]);
}

/// A picture seen through one colour above and another below.
pub fn picture(p: &Painter, id: TextureId, r: Rect, uv: Rect, [top, bottom]: [Color32; 2]) {
    let mut m = Mesh::with_texture(id);
    m.add_rect_with_uv(r, uv, top);
    for v in &mut m.vertices {
        if v.pos.y == r.bottom() {
            v.color = bottom;
        }
    }
    p.add(m);
}

/// The glass of a display: dark, lying a little deeper than the panel.
pub fn glass(p: &Painter, r: Rect) {
    let t = th();
    if !t.bevel {
        p.add(plain(p, r, t.corner, t.well));
        return;
    }
    let light = Color32::from_white_alpha(if t.is_light() { 130 } else { 10 });
    p.add(solid(
        p,
        r,
        t.corner,
        shade(t.well, if t.is_light() { -0.02 } else { -0.08 }),
        t.well,
    ));
    if !t.simple {
        p.add(rim(p, r, t.corner, Color32::from_black_alpha(110), light));
    }
}

/// The bar that names or keys stand on.
pub fn slab(p: &Painter, r: Rect, round: u8) -> Shape {
    let t = th();
    let round = round.min((r.height() * 0.5) as u8);
    if t.simple {
        return Shape::Vec(vec![
            Shape::rect_filled(r.translate(vec2(0.0, 2.0)), round, t.edge),
            Shape::rect_filled(r, round, t.over(shade(t.panel, 0.05))),
        ]);
    }
    block(p, r, round, shade(t.panel, 0.02), false)
}

/// Change a value by dragging, by the wheel, or back with a double-click.
fn turn(ui: &Ui, r: &mut Response, v: &mut f64, (from, to): (f64, f64), step: f64, home: f64) {
    if r.hovered() || r.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
    }
    let old = *v;
    // The whole way is 160 points, finer with Shift. What is held is kept
    // unrounded, or small moves would be lost.
    let held = r.id.with("held");
    if r.drag_started() {
        ui.data_mut(|d| d.insert_temp(held, *v));
    }
    if r.dragged() {
        let d = r.drag_delta();
        let fine = if ui.input(|i| i.modifiers.shift) {
            0.2
        } else {
            1.0
        };
        let by = (d.x - d.y) as f64 / 160.0 * (to - from) * fine;
        let raw = ui.data(|d| d.get_temp::<f64>(held)).unwrap_or(*v) + by;
        let raw = raw.clamp(from, to);
        ui.data_mut(|d| d.insert_temp(held, raw));
        *v = (raw / step).round() * step;
    } else if r.hovered() {
        let y = ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta.y));
        let moved = ui.data(|d| d.get_temp::<f32>(held.with(0))).unwrap_or(0.0) + y;
        let ticks = (moved / 20.0).trunc();
        ui.data_mut(|d| d.insert_temp(held.with(0), moved - ticks * 20.0));
        *v = ((*v / step).round() + ticks as f64) * step;
    }
    if r.has_focus() {
        let by = ui.input(|i| {
            i.num_presses(egui::Key::ArrowUp) as f64 - i.num_presses(egui::Key::ArrowDown) as f64
        });
        *v += by * step;
    }
    if r.double_clicked() {
        *v = home;
    }
    *v = v.clamp(from, to);
    if *v != old {
        r.mark_changed();
    }
}

/// What a knob or fader stands for.
pub struct Dial<'a> {
    pub name: &'a str,
    /// The value in words, shown below it.
    pub shown: &'a str,
    pub range: (f64, f64),
    pub step: f64,
    /// Where a double-click puts it.
    pub home: f64,
    /// Where its row of lamps begins.
    pub from: f64,
}

/// A knob in a ring of lamps. `size` is its width.
pub fn knob(ui: &mut Ui, v: &mut f64, d: &Dial, size: f32) -> Response {
    let r = dial(ui, v, d, size, 30.0, Part::Knob);
    let t = th();
    let below = pos2(r.rect.center().x, r.rect.top() + size + 2.0);
    let (p, small) = (ui.painter(), FontId::proportional(11.0));
    p.text(below, Align2::CENTER_TOP, d.name, small.clone(), t.weak);
    let at = below + vec2(0.0, 14.0);
    p.text(at, Align2::CENTER_TOP, d.shown, small, t.text);
    r
}

/// A knob where there is little room: its name below, its value as a tip.
pub fn small_knob(ui: &mut Ui, v: &mut f64, d: &Dial, size: f32) -> Response {
    let r = dial(ui, v, d, size, 13.0, Part::Knob);
    let below = pos2(r.rect.center().x, r.rect.top() + size);
    let font = FontId::proportional(10.5);
    let p = ui.painter();
    p.text(below, Align2::CENTER_TOP, d.name, font, th().weak);
    let r = r.on_hover_text(d.shown);
    if r.dragged() {
        egui::show_tooltip_text(ui.ctx(), ui.layer_id(), r.id.with("now"), d.shown);
    }
    r
}

/// The volume: larger, of bright metal, so a hand finds it on every screen.
pub fn volume(ui: &mut Ui, v: &mut f64, d: &Dial, size: f32) -> Response {
    dial(ui, v, d, size, 0.0, Part::Volume)
}

/// The knob itself, turned `far` from 0 to 1.
pub fn body(p: &Painter, c: Pos2, side: f32, part: Part, far: f32, near: bool) {
    let t = th();
    if !t.bevel {
        let r = side * 0.44;
        let face = shade(t.key, if near { 0.16 } else { 0.06 });
        p.circle(c, r, face, Stroke::new(1.0, shade(t.key, 0.22)));
        let to = Vec2::angled((0.375 + 0.75 * far) * TAU);
        let wide = (side * 0.055).max(1.5);
        p.line_segment([c + to * r * 0.4, c + to * r * 0.9], (wide, t.text));
        return;
    }
    for k in 1..=3 {
        let c = c + vec2(0.0, side * (0.05 + 0.03 * k as f32));
        p.circle_filled(c, side * 0.42, Color32::from_black_alpha(50));
    }
    let light = if near { 1.0 } else { 0.88 };
    // The small ones are dark, so that their pointer stands out.
    let light = if part == Part::Knob {
        light * 0.78
    } else {
        light
    };
    let tint = parts::metal().gamma_multiply(light).to_opaque();
    let at = Rect::from_center_size(c, Vec2::splat(side));
    parts::turned_to(p, part, at, far, tint);
}

/// `below` is room for its name.
fn dial(ui: &mut Ui, v: &mut f64, d: &Dial, size: f32, below: f32, part: Part) -> Response {
    let t = th();
    let sense = Sense::click_and_drag();
    let (rect, mut r) = ui.allocate_exact_size(vec2(size, size + below), sense);
    if ui.is_enabled() {
        turn(ui, &mut r, v, d.range, d.step, d.home);
    }
    r.widget_info(|| WidgetInfo::slider(ui.is_enabled(), *v, d.name));
    let p = ui.painter();
    let c = rect.center_top() + vec2(0.0, size * 0.5 + 1.0);
    let far = |v: f64| ((v - d.range.0) / (d.range.1 - d.range.0)) as f32;
    let (now, from) = (far(*v), far(d.from));
    // The lamps lie on the panel around it, seen from the same low seat.
    const LAMPS: usize = 19;
    for k in 0..LAMPS {
        let f = k as f32 / (LAMPS - 1) as f32;
        // There is always one lit, or it would look switched off.
        let (a, b) = (now.min(from) - 0.029, now.max(from) + 0.029);
        let lit = f >= a && f <= b;
        let at = Vec2::angled((0.375 + 0.75 * f) * TAU) * size * 0.47;
        let at = c + vec2(at.x, at.y * 0.94 + size * 0.02);
        let dot = (size * 0.021).max(1.0);
        if lit {
            if t.bevel {
                p.circle_filled(at, dot * 2.4, t.song.gamma_multiply(0.16));
            }
            p.circle_filled(at, dot, t.song);
        } else {
            p.circle_filled(at, dot, t.weak.gamma_multiply(0.35));
        }
    }
    body(p, c, size * 0.84, part, now, r.hovered() || r.dragged());
    if r.has_focus() {
        p.circle_stroke(c, size * 0.5, Stroke::new(1.0, t.lit));
    }
    r
}

/// An upright fader. Its value is written on top, its name below.
pub fn fader(ui: &mut Ui, v: &mut f64, d: &Dial, size: Vec2) -> Response {
    let t = th();
    let (rect, mut r) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let way = rect.shrink2(vec2(0.0, 24.0));
    let part = ((*v - d.range.0) / (d.range.1 - d.range.0)) as f32;
    let y = way.bottom() - part * way.height();
    if ui.is_enabled() {
        turn(ui, &mut r, v, d.range, d.step, d.home);
        // It follows the hand exactly, unlike a knob. With Shift it moves less.
        let fine = ui.input(|i| i.modifiers.shift);
        if let Some(at) = r.interact_pointer_pos().filter(|_| r.dragged() && !fine) {
            let f = ((way.bottom() - at.y) / way.height()).clamp(0.0, 1.0) as f64;
            let to = d.range.0 + f * (d.range.1 - d.range.0);
            *v = ((to / d.step).round() * d.step).clamp(d.range.0, d.range.1);
            r.mark_changed();
        }
    }
    r.widget_info(|| WidgetInfo::slider(ui.is_enabled(), *v, d.name));
    let p = ui.painter();
    let x = rect.center().x;
    let home = ((d.home - d.range.0) / (d.range.1 - d.range.0)) as f32;
    for k in 0..=8 {
        let y = way.top() + way.height() * k as f32 / 8.0;
        let main = (1.0 - k as f32 / 8.0 - home).abs() < 0.01;
        let (half, dim) = if main { (11.0, 0.8) } else { (7.0, 0.3) };
        let line = Stroke::new(1.0, t.weak.gamma_multiply(dim));
        p.hline(x - half..=x + half, y, line);
    }
    let slot = Rect::from_center_size(way.center(), vec2(4.0, way.height() + 8.0));
    p.rect_filled(
        slot,
        2.0,
        shade(t.key, if t.is_light() { -0.1 } else { -0.3 }),
    );
    let rest = way.bottom() - home * way.height();
    let lit = Rect::from_x_y_ranges(slot.x_range(), y.min(rest)..=y.max(rest));
    p.rect_filled(lit, 0.0, t.song);
    let cap = Rect::from_center_size(pos2(x, y), vec2(rect.width().min(26.0) - 2.0, 15.0));
    let near = r.hovered() || r.dragged();
    if t.bevel {
        for k in 1..=3 {
            let low = cap.translate(vec2(0.0, 1.5 * k as f32));
            p.rect_filled(low, 3.0, Color32::from_black_alpha(60));
        }
        let light = Color32::from_gray(if near { 255 } else { 225 });
        parts::draw(p, Part::Fader, cap.expand2(vec2(1.0, 0.8)), light);
    } else {
        p.rect_filled(cap, 2.0, shade(t.weak, if near { 0.35 } else { 0.1 }));
        let line = Stroke::new(1.5, t.well);
        p.hline(cap.shrink(3.0).x_range(), cap.center().y, line);
    }
    let small = FontId::proportional(11.0);
    let c = Align2::CENTER_CENTER;
    p.text(pos2(x, rect.top() + 6.0), c, d.shown, small.clone(), t.text);
    p.text(pos2(x, rect.bottom() - 6.0), c, d.name, small, t.weak);
    if r.has_focus() {
        p.rect_stroke(rect, 2.0, Stroke::new(1.0, t.lit), egui::StrokeKind::Inside);
    }
    r
}

/// A value on a row of lamps, to drag along.
pub fn bar(ui: &mut Ui, v: &mut f64, d: &Dial, size: Vec2) -> Response {
    let t = th();
    let (rect, mut r) = ui.allocate_exact_size(size, Sense::click_and_drag());
    if ui.is_enabled() {
        let old = *v;
        if let Some(at) = r.interact_pointer_pos() {
            let f = ((at.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
            let to = d.range.0 + f * (d.range.1 - d.range.0);
            *v = (to / d.step).round() * d.step;
        }
        if r.has_focus() {
            let n = |k| ui.input(|i| i.num_presses(k)) as f64;
            *v += (n(egui::Key::ArrowRight) - n(egui::Key::ArrowLeft)) * d.step;
        }
        *v = v.clamp(d.range.0, d.range.1);
        if *v != old {
            r.mark_changed();
        }
    }
    r.widget_info(|| WidgetInfo::slider(ui.is_enabled(), *v, d.name));
    let part = ((*v - d.range.0) / (d.range.1 - d.range.0)) as f32;
    let near = r.hovered() || r.dragged() || r.has_focus();
    let p = ui.painter();
    p.rect_filled(rect, t.corner.min(6), t.edge);
    p.rect_filled(rect.shrink(1.0), t.corner.min(5), t.well);
    let inner = rect.shrink2(vec2(5.0, 5.0));
    let n = (inner.width() / 7.0) as usize;
    for k in 0..n {
        let x = inner.left() + k as f32 * inner.width() / n as f32;
        let lamp = Rect::from_min_size(pos2(x, inner.top()), vec2(4.5, inner.height()));
        let on = (k as f32 + 0.5) / n as f32 <= part;
        let c = if on {
            t.song
        } else {
            t.weak.gamma_multiply(0.2)
        };
        p.rect_filled(lamp, 1.0, c);
    }
    let x = inner.left() + part * inner.width();
    let grip = Rect::from_center_size(pos2(x, rect.center().y), vec2(7.0, rect.height() + 4.0));
    let grip = grip.translate(vec2((3.5 - part * 7.0).clamp(-3.5, 3.5), 0.0));
    p.rect_filled(grip.expand(1.0), 2.0, t.edge);
    p.rect_filled(grip, 2.0, if near { t.lit } else { shade(t.key, 0.45) });
    r
}

/// A switch that slides over, with a lamp.
pub fn rocker(ui: &mut Ui, on: &mut bool, name: &str) -> Response {
    let t = th();
    let (rect, mut r) = ui.allocate_exact_size(vec2(54.0, 24.0), Sense::click());
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    r.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *on, name));
    let way = ui.ctx().animate_bool_with_time(r.id, *on, 0.10);
    let near = r.hovered() || r.has_focus();
    let p = ui.painter();
    let round = if t.simple { 12 } else { 5 };
    p.rect_filled(rect, round, t.edge);
    let back = if *on {
        t.you.gamma_multiply(0.45)
    } else {
        t.well
    };
    p.rect_filled(rect.shrink(1.0), round, back);
    let grip = Rect::from_min_size(rect.min + vec2(2.0 + way * 24.0, 2.0), vec2(26.0, 20.0));
    let face = shade(t.key, if near { 0.30 } else { 0.18 });
    if t.simple {
        p.rect_filled(grip, round.min(10), face);
    } else {
        p.add(block(p, grip, round, face, false));
    }
    let lamp = if *on {
        t.you
    } else {
        t.weak.gamma_multiply(0.4)
    };
    p.circle_filled(grip.center(), 3.5, lamp);
    r
}

/// A ladder of lamps, from left to right.
pub fn ladder(p: &Painter, r: Rect, level: f32) {
    let t = th();
    let n = (r.width() / 7.0).floor().max(1.0) as usize;
    for k in 0..n {
        let f = k as f32 / n as f32;
        let color = match f {
            f if f > 0.88 => t.miss,
            f if f > 0.70 => t.song,
            _ => t.you,
        };
        let on = f < level;
        let color = color.gamma_multiply(if on { 1.0 } else { 0.14 });
        let x = r.left() + k as f32 * 7.0;
        let lamp = Rect::from_min_size(pos2(x, r.top()), vec2(5.0, r.height()));
        p.rect_filled(lamp, 1.0, color);
    }
}

/// A name in a flat bar. Only light tells which is chosen.
pub struct Tab<'a> {
    pub name: &'a str,
    pub icon: Option<Icon>,
    pub on: bool,
    /// Stands out in this colour.
    pub color: Option<Color32>,
    pub size: f32,
    pub tall: f32,
}

pub fn tab(ui: &mut Ui, tab: &Tab) -> Response {
    let t = th();
    let ink = match (tab.color, tab.on) {
        (Some(c), _) => c,
        (_, true) => t.lit,
        _ => t.weak,
    };
    // The chosen one is larger; it grows when it is clicked.
    let id = ui.id().with(("tab", tab.name, tab.icon.is_some()));
    let grown = ui.ctx().animate_bool_with_time(id, tab.on, 0.12);
    let size = tab.size + grown * 3.0;
    let font = FontId::proportional(size);
    let g = ui.painter().layout_no_wrap(tab.name.to_owned(), font, ink);
    let sign = if tab.icon.is_some() { size } else { 0.0 };
    let gap = if tab.icon.is_some() && !tab.name.is_empty() {
        8.0
    } else {
        0.0
    };
    let pad = tab.size * 0.85;
    let wide = g.size().x + sign + gap + 2.0 * pad;
    let (rect, r) = ui.allocate_exact_size(vec2(wide, tab.tall), Sense::click());
    r.widget_info(|| WidgetInfo::selected(WidgetType::Button, ui.is_enabled(), tab.on, tab.name));
    let p = ui.painter();
    let near = r.hovered() || r.has_focus();
    let ink = if near && tab.color.is_none() {
        t.text
    } else {
        ink
    };
    let down = if r.is_pointer_button_down_on() {
        1.0
    } else {
        0.0
    };
    let ink = match tab.on && tab.name.is_empty() {
        true => t.song,
        false => ink,
    };
    if tab.on && !tab.name.is_empty() {
        let c = tab.color.unwrap_or(t.song);
        if t.simple {
            let own = rect.shrink2(vec2(2.0, 6.0)).translate(vec2(0.0, down));
            p.rect_filled(own, 14, t.key);
        } else {
            // Light from below, as wide as the name.
            let line = rect.shrink2(vec2(pad, 0.0));
            let line = line.with_min_y(rect.bottom() - 2.0);
            let light = line.with_min_y(rect.center().y).with_max_y(line.top());
            fade(p, light, Color32::TRANSPARENT, c.gamma_multiply(0.12));
            p.rect_filled(line, 1.0, c);
        }
    } else if near {
        let glow = tab.color.unwrap_or(t.lit).gamma_multiply(0.10);
        p.rect_filled(rect.shrink2(vec2(1.0, 8.0)), 5.0, glow);
    }
    let mid = rect.center().y + down;
    let mut x = rect.left() + pad;
    if let Some(i) = tab.icon {
        symbol(ui, i, pos2(x + sign * 0.5, mid), sign * 0.8, ink);
        x += sign + gap;
    }
    // By its capitals, not by its line.
    let up = g.size().y * 0.5;
    if tab.color.is_some() {
        halo(p, pos2(x, mid - up), &g, ink);
    }
    p.galley_with_override_text_color(pos2(x, mid - up), g, ink);
    r
}

/// The thin line between two names of a flat bar.
pub fn divider(ui: &mut Ui, tall: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(1.0, tall), Sense::hover());
    let y = r.center().y - tall * 0.24..=r.center().y + tall * 0.24;
    let c = th().weak.gamma_multiply(0.35);
    ui.painter().vline(r.center().x, y, Stroke::new(1.0, c));
}

/// The body of a round key.
pub fn cap(p: &Painter, c: Pos2, size: f32, fill: Color32, down: bool) {
    if !th().bevel {
        let fill = if down { shade(fill, -0.2) } else { fill };
        p.circle_filled(c, size * 0.5 - 1.0, fill);
        return;
    }
    // It lies in a shallow ring, which is all that parts it from the bar.
    let ring = Rect::from_center_size(c, Vec2::splat(size));
    let round = |r: Rect| (r.width() * 0.5).round() as u8;
    let light = Color32::from_white_alpha(if th().is_light() { 120 } else { 22 });
    let dark = Color32::from_black_alpha;
    p.add(solid(p, ring, round(ring), dark(90), dark(40)));
    p.add(rim(p, ring, round(ring), dark(90), light));
    let own = ring.shrink((size * 0.055).round().max(2.0));
    p.add(block(p, own, round(own), fill, down));
}

/// A large round key with a symbol, for the one thing a screen is for.
pub fn round_key(ui: &mut Ui, icon: Icon, name: &str, size: f32, fill: Color32) -> Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), name));
    let p = ui.painter();
    let c = rect.center();
    let down = r.is_pointer_button_down_on();
    let near = r.hovered() || r.has_focus();
    if near {
        p.circle_filled(c, size * 0.5, fill.gamma_multiply(0.25));
    }
    cap(p, c, size, fill, down);
    let c = c + vec2(0.0, if down { size * 0.02 } else { 0.0 });
    symbol(ui, icon, c, size * 0.32, on(fill));
    r.on_hover_text(name)
}

/// How far something leans towards the mouse, -1 to 1 each way.
pub fn lean(ui: &Ui, id: Id, r: &Response) -> Vec2 {
    let to = match r.hover_pos().filter(|_| r.hovered()) {
        Some(p) => {
            let d = (p - r.rect.center()) / (r.rect.size() * 0.5);
            d.clamp(Vec2::splat(-1.0), Vec2::splat(1.0))
        }
        None => Vec2::ZERO,
    };
    let near = |k: &str, v: f32| ui.ctx().animate_value_with_time(id.with(k), v, 0.12);
    vec2(near("x", to.x), near("y", to.y))
}

/// A flat picture or colour, leaning in space. Gives where its corners are.
pub fn plate(
    p: &Painter,
    r: Rect,
    lean: Vec2,
    face: Result<(TextureId, Rect), Color32>,
) -> [Pos2; 4] {
    const N: u32 = 8;
    let (sx, cx) = (lean.x * 0.30).sin_cos();
    let (sy, cy) = (-lean.y * 0.30).sin_cos();
    let far = r.width().max(r.height()) * 2.4;
    let c = r.center();
    let place = |u: f32, v: f32| {
        let (x, y) = ((u - 0.5) * r.width(), (v - 0.5) * r.height());
        let z = x * sx;
        let (x, y, z) = (x * cx, y * cy - z * sy, y * sy + z * cy);
        // Nearer is larger. The side the mouse is on goes down.
        let near = far / (far + z);
        c + vec2(x, y) * near
    };
    let (id, uv) = match face {
        Ok(x) => x,
        Err(_) => (TextureId::default(), Rect::from_min_max(WHITE_UV, WHITE_UV)),
    };
    let mut m = Mesh::with_texture(id);
    for j in 0..=N {
        for i in 0..=N {
            let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
            // A light above it slides over the face as it leans.
            let shine = ((u - 0.5) * lean.x + (v - 0.5) * lean.y) * -0.5;
            let base = face.err().unwrap_or(Color32::WHITE);
            let color = shade(base, (-0.06 * lean.length() + shine).clamp(-0.5, 0.0));
            m.vertices.push(Vertex {
                pos: place(u, v),
                uv: uv.min + uv.size() * vec2(u, v),
                color,
            });
        }
    }
    for j in 0..N {
        for i in 0..N {
            let a = j * (N + 1) + i;
            m.add_triangle(a, a + 1, a + N + 1);
            m.add_triangle(a + 1, a + N + 1, a + N + 2);
        }
    }
    if lean != Vec2::ZERO {
        soften(&mut m, N, 1.0 / p.ctx().pixels_per_point());
    }
    p.add(m);
    [
        place(0.0, 0.0),
        place(1.0, 0.0),
        place(1.0, 1.0),
        place(0.0, 1.0),
    ]
}

/// Let the slanted edges of a grid of `n` by `n` fade over one pixel.
fn soften(m: &mut Mesh, n: u32, pixel: f32) {
    let at = |i, j| j * (n + 1) + i;
    let sides: [&dyn Fn(u32) -> u32; 4] = [&|k| at(k, 0), &|k| at(n, k), &|k| at(n - k, n), &|k| {
        at(0, n - k)
    }];
    for side in sides {
        let (a, b) = (
            m.vertices[side(0) as usize].pos,
            m.vertices[side(n) as usize].pos,
        );
        let out = (b - a).normalized().rot90() * pixel;
        let first = m.vertices.len() as u32;
        for k in 0..=n {
            let mut v = m.vertices[side(k) as usize];
            v.pos += out;
            v.color = Color32::TRANSPARENT;
            m.vertices.push(v);
        }
        for k in 0..n {
            m.add_triangle(side(k), side(k + 1), first + k);
            m.add_triangle(side(k + 1), first + k, first + k + 1);
        }
    }
}

/// An outline around the corners a plate has.
pub fn outline(p: &Painter, corners: [Pos2; 4], line: Stroke) {
    p.add(Shape::closed_line(corners.to_vec(), line));
}
