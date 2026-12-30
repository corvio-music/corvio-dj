//! A window that is not a rectangle. Windows cuts a window only by whole
//! pixels, so the ragged edge lies under a thin rim with soft edges: a second
//! window above it that the mouse goes through and that moves along.

use egui::{pos2, vec2, Color32, Pos2};

/// Room around the shape for its shadow, in pixels.
const ROOM: usize = 18;

/// The rim and the shadow of a shape `w` by `h` pixels large, with `ROOM`
/// around it: blue, green, red and how much covers what is behind, for each
/// pixel. `dots` is the pixels of a point.
fn rim(outline: &[Pos2], (w, h): (usize, usize), dots: f32, metal: Color32) -> Vec<u8> {
    let (wide, high) = (w + 2 * ROOM, h + 2 * ROOM);
    let mut out = vec![0; wide * high * 4];
    let thick = 2.6 * dots;
    for y in 0..high {
        for x in 0..wide {
            let at = pos2(x as f32 + 0.5, y as f32 + 0.5) - vec2(ROOM as f32, ROOM as f32);
            let (mut near, mut to, mut inside) = (f32::MAX, vec2(0.0, 0.0), false);
            for (k, &b) in outline.iter().enumerate() {
                let a = outline[(k + outline.len() - 1) % outline.len()];
                let ab = b - a;
                let f = ((at - a).dot(ab) / ab.length_sq().max(1e-6)).clamp(0.0, 1.0);
                let d = at - (a + ab * f);
                if d.length_sq() < near {
                    (near, to) = (d.length_sq(), d);
                }
                if (a.y > at.y) != (b.y > at.y) && at.x < a.x + (at.y - a.y) / ab.y * ab.x {
                    inside = !inside;
                }
            }
            // Below 0 inside, above 0 outside.
            let d = near.sqrt() * if inside { -1.0 } else { 1.0 };
            let edge = (0.5 - d).clamp(0.0, 1.0) * (0.5 + d + thick).clamp(0.0, 1.0);
            let far = (d / ROOM as f32).clamp(0.0, 1.0);
            let shadow = if d > -0.5 {
                0.42 * (1.0 - far).powi(2)
            } else {
                0.0
            };
            // Light from above.
            let up = -to.y / near.sqrt().max(1e-3) * if inside { -1.0 } else { 1.0 };
            let light = 0.55 + 0.75 * up.max(0.0) - 0.25 * (-up).max(0.0);
            let all = edge + shadow * (1.0 - edge);
            let px = &mut out[(y * wide + x) * 4..][..4];
            for (p, c) in px.iter_mut().zip([metal.b(), metal.g(), metal.r()]) {
                *p = (c as f32 * light * edge).min(255.0 * all) as u8;
            }
            px[3] = (all * 255.0) as u8;
        }
    }
    out
}

#[cfg(windows)]
pub use real::{cut, mouse, whole};

#[cfg(windows)]
mod real {
    use super::*;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};

    type Handle = *mut std::ffi::c_void;
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Point(i32, i32);
    #[repr(C)]
    #[derive(Default)]
    struct Box4(i32, i32, i32, i32);
    /// BITMAPINFO, without colours.
    #[repr(C)]
    #[derive(Default)]
    struct Head {
        size: u32,
        w: i32,
        h: i32,
        planes: u16,
        bits: u16,
        rest: [u32; 7],
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetClientRect(h: Handle, r: *mut Box4) -> i32;
        fn GetCursorPos(p: *mut Point) -> i32;
        fn GetWindowRect(h: Handle, r: *mut Box4) -> i32;
        fn ClientToScreen(h: Handle, p: *mut Point) -> i32;
        fn SetWindowRgn(h: Handle, region: Handle, draw: i32) -> i32;
        fn CreateWindowExW(
            ex: u32,
            class: *const u16,
            name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            owner: Handle,
            menu: Handle,
            program: Handle,
            extra: Handle,
        ) -> Handle;
        fn ShowWindow(h: Handle, how: i32) -> i32;
        fn SetWindowPos(h: Handle, after: Handle, x: i32, y: i32, w: i32, d: i32, f: u32) -> i32;
        fn UpdateLayeredWindow(
            h: Handle,
            screen: Handle,
            at: *const Point,
            size: *const Point,
            from: Handle,
            corner: *const Point,
            key: u32,
            blend: *const [u8; 4],
            how: u32,
        ) -> i32;
        fn SetWindowLongPtrW(h: Handle, what: i32, to: isize) -> isize;
        fn CallWindowProcW(f: isize, h: Handle, msg: u32, w: usize, l: isize) -> isize;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreatePolygonRgn(p: *const Point, n: i32, fill: i32) -> Handle;
        fn CreateCompatibleDC(dc: Handle) -> Handle;
        fn CreateDIBSection(
            dc: Handle,
            head: *const Head,
            how: u32,
            bits: *mut *mut u8,
            section: Handle,
            from: u32,
        ) -> Handle;
        fn SelectObject(dc: Handle, what: Handle) -> Handle;
        fn DeleteObject(what: Handle) -> i32;
        fn DeleteDC(dc: Handle) -> i32;
    }

    /// The window with the rim, and what answered the main window's messages
    /// before. There is one main window.
    static OVER: AtomicIsize = AtomicIsize::new(0);
    static BEFORE: AtomicIsize = AtomicIsize::new(0);

    /// Where the inside of a window begins on the screen, and its size.
    fn place(window: Handle) -> (Point, (usize, usize)) {
        let (mut at, mut r) = (Point::default(), Box4::default());
        unsafe {
            GetClientRect(window, &mut r);
            ClientToScreen(window, &mut at);
        }
        (at, (r.2.max(0) as usize, r.3.max(0) as usize))
    }

    /// The rim goes where the window goes, also while Windows moves it.
    unsafe extern "system" fn answer(h: Handle, msg: u32, w: usize, l: isize) -> isize {
        const MOVED: u32 = 0x47;
        let done = CallWindowProcW(BEFORE.load(Relaxed), h, msg, w, l);
        let over = OVER.load(Relaxed) as Handle;
        if msg == MOVED && !over.is_null() {
            let (at, _) = place(h);
            let m = ROOM as i32;
            // No new size, no new order, not made active.
            SetWindowPos(over, null_mut(), at.0 - m, at.1 - m, 0, 0, 0x1 | 0x4 | 0x10);
        }
        done
    }

    /// Give the window this outline, in points. False while it does not have
    /// its new size yet.
    pub fn cut(window: isize, outline: &[Pos2], size: egui::Vec2, dots: f32, c: Color32) -> bool {
        let h = window as Handle;
        let (at, (w, high)) = place(h);
        let want = size * dots;
        if (w as f32 - want.x).abs() > 2.0 || (high as f32 - want.y).abs() > 2.0 {
            return false;
        }
        let line: Vec<Pos2> = outline.iter().map(|p| *p * dots).collect();
        let picture = rim(&line, (w, high), dots, c);
        let mut frame = Box4::default();
        let m = ROOM as i32;
        let (wide, tall) = ((w + 2 * ROOM) as i32, (high + 2 * ROOM) as i32);
        // Every pointer is to something that lives until the end of this.
        unsafe {
            GetWindowRect(h, &mut frame);
            let by = Point(at.0 - frame.0, at.1 - frame.1);
            // Its ragged edge lies in the middle of the rim.
            let mid = size.to_pos2() * dots * 0.5;
            let cut: Vec<Point> = line
                .iter()
                .map(|p| {
                    let p = *p + (mid - *p).normalized() * 1.2 * dots;
                    Point(p.x.round() as i32 + by.0, p.y.round() as i32 + by.1)
                })
                .collect();
            // Windows owns the region from here on.
            SetWindowRgn(h, CreatePolygonRgn(cut.as_ptr(), cut.len() as i32, 2), 1);

            let mut over = OVER.load(Relaxed) as Handle;
            if over.is_null() {
                let class: Vec<u16> = "Static\0".encode_utf16().collect();
                // Soft edges, not for the mouse, not in the taskbar, never active.
                let ex = 0x80000 | 0x20 | 0x80 | 0x0800_0000 | 0x8;
                over = CreateWindowExW(
                    ex,
                    class.as_ptr(),
                    null(),
                    0x8000_0000,
                    at.0 - m,
                    at.1 - m,
                    wide,
                    tall,
                    h,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                );
                OVER.store(over as isize, Relaxed);
                if BEFORE.load(Relaxed) == 0 {
                    let new = answer as *const () as isize;
                    BEFORE.store(SetWindowLongPtrW(h, -4, new), Relaxed);
                }
            }
            let dc = CreateCompatibleDC(null_mut());
            let head = Head {
                size: 40,
                w: wide,
                // From the top down.
                h: -tall,
                planes: 1,
                bits: 32,
                ..Default::default()
            };
            let mut bits = null_mut();
            let map = CreateDIBSection(dc, &head, 0, &mut bits, null_mut(), 0);
            if !map.is_null() && !bits.is_null() {
                std::ptr::copy_nonoverlapping(picture.as_ptr(), bits, picture.len());
                let old = SelectObject(dc, map);
                let (to, all, zero) = (Point(at.0 - m, at.1 - m), Point(wide, tall), Point(0, 0));
                // Each pixel says itself how much it covers.
                let blend = [0, 0, 255, 1];
                UpdateLayeredWindow(over, null_mut(), &to, &all, dc, &zero, 0, &blend, 2);
                SelectObject(dc, old);
                DeleteObject(map);
                ShowWindow(over, 8);
            }
            DeleteDC(dc);
        }
        true
    }

    /// Where the mouse is in a window, in pixels. While a file is dragged from
    /// another program, the window itself is not told.
    pub fn mouse(window: isize) -> Option<Pos2> {
        let mut m = Point::default();
        // The pointer is to something that lives until the end of this.
        let ok = window != 0 && unsafe { GetCursorPos(&mut m) } != 0;
        let (at, _) = place(window as Handle);
        ok.then(|| pos2((m.0 - at.0) as f32, (m.1 - at.1) as f32))
    }

    /// A rectangle again.
    pub fn whole(window: isize) {
        let over = OVER.load(Relaxed) as Handle;
        unsafe {
            SetWindowRgn(window as Handle, null_mut(), 1);
            if !over.is_null() {
                ShowWindow(over, 0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rim_covers_the_edge_and_nothing_inside() {
        let c = pos2(50.0, 50.0);
        let turn = |k: usize| egui::Vec2::angled(k as f32 / 90.0 * std::f32::consts::TAU);
        let line: Vec<_> = (0..90).map(|k| c + turn(k) * 48.0).collect();
        let px = rim(&line, (100, 100), 1.0, Color32::GRAY);
        let at = |x: usize, y: usize| px[((y + ROOM) * (100 + 2 * ROOM) + x + ROOM) * 4 + 3];
        assert_eq!(at(50, 50), 0, "the middle is free");
        assert_eq!(at(50, 3), 255, "the edge is covered");
        assert!(at(87, 87) > 0 && at(87, 87) < 130, "outside is only shadow");
        assert_eq!(px[3], 0, "far away is nothing");
        // Light is on top.
        let ink = |x: usize, y: usize| px[((y + ROOM) * (100 + 2 * ROOM) + x + ROOM) * 4];
        assert!(ink(50, 3) > ink(50, 96));
    }
}
