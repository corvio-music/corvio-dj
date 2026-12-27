//! Pictures of real parts: knobs, faders, the record player, the shelf.
//! `tools/render_parts.py` makes them in grey; the theme's colours are laid
//! over them here.

use egui::{pos2, vec2, Color32, Mesh, Painter, Pos2, Rect, Shape, TextureHandle, Vec2};

use std::sync::Arc;

use crate::theme::th;

macro_rules! parts {
    ($($id:ident $file:literal)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum Part { $($id),* }
        #[cfg(test)]
        const ALL: &[Part] = &[$(Part::$id),*];
        fn file(p: Part) -> &'static [u8] {
            match p {
                $(Part::$id => include_bytes!(concat!("../assets/parts/", $file, ".png"))),*
            }
        }
    };
}
parts! {
    Knob "knob" Volume "volume" Fader "fader_cap" Arm "arm" Base "base"
    Platter "platter" Spine "spine" Board "board"
}

/// Knobs come in this many positions, eight in a row.
const TURNS: usize = 46;

fn picture(p: &Painter, part: Part) -> TextureHandle {
    let id = egui::Id::new(("part", part));
    if let Some(t) = p.ctx().data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let pic = eframe::icon_data::from_png_bytes(file(part)).expect("built in");
    let size = [pic.width as usize, pic.height as usize];
    let pic = egui::ColorImage::from_rgba_unmultiplied(size, &pic.rgba);
    let how = egui::TextureOptions {
        mipmap_mode: Some(egui::TextureFilter::Linear),
        ..egui::TextureOptions::LINEAR
    };
    let t = p.ctx().load_texture(format!("{part:?}"), pic, how);
    p.ctx().data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

const ALL_OF_IT: Rect = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));

pub fn draw(p: &Painter, part: Part, r: Rect, tint: Color32) {
    p.image(picture(p, part).id(), r, ALL_OF_IT, tint);
}

/// A knob turned so far, from 0 to 1. The picture is made smaller once for each
/// size and position, to the pixels of this screen: the graphics card alone
/// leaves the edge ragged.
pub fn turned_to(p: &Painter, part: Part, r: Rect, far: f32, tint: Color32) {
    let k = (far.clamp(0.0, 1.0) * (TURNS - 1) as f32).round() as u32;
    let dots = p.ctx().pixels_per_point();
    let side = (r.width() * dots).round().max(1.0) as u32;
    let at = Rect::from_min_size(
        (r.min * dots).round() / dots,
        Vec2::splat(side as f32 / dots),
    );
    let id = egui::Id::new(("knob", part, k, side));
    let made = p.ctx().data(|d| d.get_temp::<TextureHandle>(id));
    let t = made.unwrap_or_else(|| {
        let t = one_turn(p, part, k, side);
        p.ctx().data_mut(|d| d.insert_temp(id, t.clone()));
        t
    });
    p.image(t.id(), at, ALL_OF_IT, tint);
}

fn one_turn(p: &Painter, part: Part, k: u32, side: u32) -> TextureHandle {
    // The sheet is unpacked once.
    let id = egui::Id::new(("sheet", part));
    let sheet = p.ctx().data(|d| d.get_temp::<Arc<image::RgbaImage>>(id));
    let sheet = sheet.unwrap_or_else(|| {
        let mut pic = image::load_from_memory(file(part))
            .expect("built in")
            .to_rgba8();
        for px in pic.pixels_mut() {
            // Or the colour of what cannot be seen comes into the edge.
            let a = px.0[3] as u16;
            (0..3).for_each(|i| px.0[i] = (px.0[i] as u16 * a / 255) as u8);
        }
        let pic = Arc::new(pic);
        p.ctx().data_mut(|d| d.insert_temp(id, pic.clone()));
        pic
    });
    let one = sheet.width() / 8;
    let cell = image::imageops::crop_imm(&*sheet, k % 8 * one, k / 8 * one, one, one).to_image();
    let how = image::imageops::FilterType::CatmullRom;
    let small = image::imageops::resize(&cell, side, side, how);
    let px = small.pixels().map(|c| {
        let [r, g, b, a] = c.0;
        Color32::from_rgba_premultiplied(r.min(a), g.min(a), b.min(a), a)
    });
    let pic = egui::ColorImage {
        size: [side as usize; 2],
        pixels: px.collect(),
    };
    p.ctx()
        .load_texture("knob", pic, egui::TextureOptions::LINEAR)
}

/// A plate of any size: its corners stay as they are, `edge` points wide, and
/// the rest is stretched. `scale` is points for a dot of the picture.
pub fn plate(p: &Painter, part: Part, r: Rect, edge: f32, scale: f32, tint: Color32) -> Shape {
    let t = picture(p, part);
    let edge = edge.min(r.width() * 0.5).min(r.height() * 0.5);
    let uv = vec2(edge, edge) / (t.size_vec2() * scale);
    let uv = uv.min(Vec2::splat(0.5));
    let mut m = Mesh::with_texture(t.id());
    let xs = [r.left(), r.left() + edge, r.right() - edge, r.right()];
    let ys = [r.top(), r.top() + edge, r.bottom() - edge, r.bottom()];
    let (us, vs) = ([0.0, uv.x, 1.0 - uv.x, 1.0], [0.0, uv.y, 1.0 - uv.y, 1.0]);
    for (y, v) in ys.into_iter().zip(vs) {
        for (x, u) in xs.into_iter().zip(us) {
            m.vertices.push(egui::epaint::Vertex {
                pos: pos2(x, y),
                uv: pos2(u, v),
                color: tint,
            });
        }
    }
    for j in 0..3 {
        for i in 0..3 {
            let a = j * 4 + i;
            m.add_triangle(a, a + 1, a + 4);
            m.add_triangle(a + 1, a + 4, a + 5);
        }
    }
    m.into()
}

/// A picture turned by `angle` around the point `pin` of it (0 to 1 each way),
/// which lies at `at`.
pub fn swung(
    p: &Painter,
    pic: egui::TextureId,
    size: Vec2,
    (at, pin): (Pos2, Vec2),
    angle: f32,
    tint: Color32,
) {
    let turn = egui::emath::Rot2::from_angle(angle);
    let mut m = Mesh::with_texture(pic);
    for (u, v) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        m.vertices.push(egui::epaint::Vertex {
            pos: at + turn * ((vec2(u, v) - pin) * size),
            uv: pos2(u, v),
            color: tint,
        });
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 2, 3);
    p.add(m);
}

/// The back of a box, standing. Its bands stay the same however tall it is.
pub fn spine(p: &Painter, r: Rect, tint: Color32) {
    let t = picture(p, Part::Spine);
    let (end, part) = (r.width() * 0.6, 0.12);
    let mut m = Mesh::with_texture(t.id());
    let ys = [r.top(), r.top() + end, r.bottom() - end, r.bottom()];
    for (y, v) in ys.into_iter().zip([0.0, part, 1.0 - part, 1.0]) {
        for (x, u) in [(r.left(), 0.02), (r.right(), 0.98)] {
            m.vertices.push(egui::epaint::Vertex {
                pos: pos2(x, y),
                uv: pos2(u, v),
                color: tint,
            });
        }
    }
    for a in [0, 2, 4] {
        m.add_triangle(a, a + 1, a + 2);
        m.add_triangle(a + 1, a + 2, a + 3);
    }
    p.add(m);
}

/// Where the arm turns, in its picture, and the way from there to the needle,
/// as parts of the picture's height.
const HINGE: Vec2 = vec2(0.5, 0.1714);
const NEEDLE: Vec2 = vec2(-0.0643, 0.7429);

/// The arm, from its hinge to its needle, with its shadow.
pub fn arm(p: &Painter, hinge: Pos2, needle: Pos2, near: bool) {
    let t = picture(p, Part::Arm);
    let way = needle - hinge;
    let tall = way.length() / NEEDLE.length();
    let size = vec2(tall * t.size_vec2().x / t.size_vec2().y, tall);
    let angle = way.angle() - NEEDLE.angle();
    // Higher above the plate at the hinge than at the needle: a soft, short one.
    for k in 0..4 {
        let by = vec2(2.0, 4.0) * (1.0 + k as f32 * 0.55);
        let dark = Color32::from_black_alpha(46);
        swung(p, t.id(), size, (hinge + by, HINGE), angle, dark);
    }
    let tint = Color32::from_gray(if near { 255 } else { 226 });
    swung(p, t.id(), size, (hinge, HINGE), angle, tint);
}

/// What to lay over a grey picture of this brightness to get `c`.
pub fn over(c: Color32, grey: f32) -> Color32 {
    // All three by the same amount, or the colour would change.
    let most = c.r().max(c.g()).max(c.b()).max(1) as f32;
    let by = (1.0 / grey).min(255.0 / most);
    let f = |x: u8| (x as f32 * by) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

/// Metal with a touch of the theme's colour.
pub fn metal() -> Color32 {
    let k = th().key;
    let most = k.r().max(k.g()).max(k.b()).max(1) as f32;
    let f = |x: u8| (255.0 * (0.62 + 0.38 * x as f32 / most)) as u8;
    Color32::from_rgb(f(k.r()), f(k.g()), f(k.b()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_stays_itself() {
        let c = over(Color32::from_rgb(255, 170, 60), 0.5);
        assert_eq!(c, Color32::from_rgb(255, 170, 60));
        assert_eq!(over(Color32::from_gray(50), 0.5), Color32::from_gray(100));
    }

    #[test]
    fn every_part_is_there() {
        for &part in ALL {
            let pic = eframe::icon_data::from_png_bytes(file(part)).unwrap();
            let wide = if matches!(part, Part::Knob | Part::Volume) {
                assert_eq!(pic.width / 8, pic.height / TURNS.div_ceil(8) as u32);
                pic.width / 8
            } else {
                pic.width
            };
            assert!(wide >= 80, "{part:?}");
        }
    }
}
