//! Blocks of a screen that can be put elsewhere, made larger or taken away,
//! and layouts of them with names. It knows nothing of what is in a block:
//! the screen gives the kinds there are and draws each where it is told.

use egui::{pos2, vec2, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, Ui};

use crate::controls::{Controls, Key};
use crate::theme::th;

pub const GAP: f32 = 6.0;
/// So near the edge of a whole row, a block goes beside the row.
const EDGE: f32 = 14.0;
const ANY: f32 = f32::INFINITY;

/// What a block needs, across and down. Blocks that matter least come last in
/// the list of kinds: they go first when there is no room.
pub struct Kind {
    pub name: &'static str,
    /// Below this it cannot be used.
    pub low: [f32; 2],
    /// Below this it takes its small form: when made small by hand, or when
    /// the window is too small for all.
    pub full: [f32; 2],
    pub high: [f32; 2],
    /// When it is added.
    pub own: [f32; 2],
    /// Takes the room that is left, and gives it back first.
    pub grows: [bool; 2],
    /// Goes before the others have to be small.
    pub spare: bool,
}

pub type Kinds = &'static [Kind];

/// A block by its place in the list of kinds, or several beside (0) or below
/// (1) each other with their sizes in points. A size of 0 is as wide as high.
#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    One(usize),
    Split(usize, Vec<(f32, Node)>),
}
use Node::{One, Split};

impl Node {
    fn leaves(&self) -> Vec<usize> {
        match self {
            One(k) => vec![*k],
            Split(_, kids) => kids.iter().flat_map(|k| k.1.leaves()).collect(),
        }
    }

    pub fn has(&self, kind: usize) -> bool {
        self.leaves().contains(&kind)
    }

    fn write(&self, kinds: Kinds) -> String {
        match self {
            One(k) => kinds[*k].name.replace(' ', "-"),
            Split(axis, kids) => {
                let kid = |(size, n): &(f32, Node)| format!("{size:.0} {}", n.write(kinds));
                let kids: Vec<_> = kids.iter().map(kid).collect();
                format!("{}({})", ["x", "y"][*axis], kids.join(","))
            }
        }
    }

    /// From text, which may come from anyone: nothing twice, nothing unknown.
    fn read(text: &str, kinds: Kinds) -> Option<Self> {
        fn node(t: &mut &str, kinds: Kinds, deep: usize) -> Option<Node> {
            let axis = ["x(", "y("].iter().position(|a| t.starts_with(a));
            let Some(axis) = axis else {
                let end = t.find([',', ')']).unwrap_or(t.len());
                let name = t[..end].replace('-', " ");
                *t = &t[end..];
                return kinds.iter().position(|k| k.name == name).map(One);
            };
            *t = &t[2..];
            let mut kids = Vec::new();
            while deep < 8 {
                let (size, rest) = t.split_once(' ')?;
                let size: f32 = size.parse().ok().filter(|s: &f32| s.is_finite())?;
                *t = rest;
                let size = if size == 0.0 {
                    0.0
                } else {
                    size.clamp(20.0, 4000.0)
                };
                kids.push((size, node(t, kinds, deep + 1)?));
                let more = t.starts_with(',');
                *t = t.strip_prefix([',', ')'])?;
                if !more {
                    return Some(Split(axis, kids));
                }
            }
            None
        }
        let mut t = text.trim();
        let n = node(&mut t, kinds, 0).filter(|_| t.is_empty())?;
        let mut all = n.leaves();
        let many = all.len();
        all.sort_unstable();
        all.dedup();
        (all.len() == many).then(|| n.plain())
    }

    /// Without rows of one, and without a row inside a row.
    fn plain(self) -> Self {
        let Split(axis, kids) = self else { return self };
        let mut flat = Vec::new();
        for (size, kid) in kids {
            match kid.plain() {
                Split(a, inner) if a == axis => flat.extend(inner),
                kid => flat.push((size, kid)),
            }
        }
        match flat.len() {
            1 => flat.remove(0).1,
            _ => Split(axis, flat),
        }
    }

    fn without(&self, kind: usize) -> Option<Self> {
        match self {
            One(k) => (*k != kind).then(|| self.clone()),
            Split(axis, kids) => {
                let kids = kids.iter();
                let kids: Vec<_> = kids
                    .filter_map(|(s, n)| Some((*s, n.without(kind)?)))
                    .collect();
                (!kids.is_empty()).then(|| Split(*axis, kids).plain())
            }
        }
    }

    /// The innermost part that holds all of these.
    fn around(&mut self, these: &[usize]) -> &mut Self {
        let inside = match self {
            Split(_, kids) => kids.iter().position(|k| these.iter().all(|t| k.1.has(*t))),
            One(_) => None,
        };
        match (inside, self) {
            (Some(i), Split(_, kids)) => kids[i].1.around(these),
            (_, whole) => whole,
        }
    }

    fn put(&mut self, kind: usize, at: &Beside, kinds: Kinds) {
        let size = kinds[kind].own[at.axis].min((at.long * 0.5).max(kinds[kind].low[at.axis]));
        let here = self.around(&at.these);
        let new = (size, One(kind));
        let old = std::mem::replace(here, One(kind));
        let old = (at.long, old);
        *here = Split(
            at.axis,
            if at.after {
                vec![old, new]
            } else {
                vec![new, old]
            },
        );
        let whole = std::mem::replace(self, One(kind));
        *self = whole.plain();
    }

    fn swap(&mut self, a: usize, b: usize) {
        fn go(n: &mut Node, a: usize, b: usize) {
            match n {
                One(k) if *k == a => *k = b,
                One(k) if *k == b => *k = a,
                One(_) => {}
                Split(_, kids) => kids.iter_mut().for_each(|k| go(&mut k.1, a, b)),
            }
        }
        go(self, a, b);
        // Side by side, each keeps its size.
        if let Split(_, kids) = self.around(&[a, b]) {
            let at = |x| kids.iter().position(|k| k.1 == One(x));
            if let (Some(i), Some(j)) = (at(a), at(b)) {
                let s = kids[i].0;
                kids[i].0 = kids[j].0;
                kids[j].0 = s;
            }
        }
    }

    /// The least it needs along an axis when it was given `size` there.
    fn low(&self, axis: usize, size: f32, kinds: Kinds, tight: bool) -> f32 {
        match self {
            One(k) if !tight && (size == 0.0 || size >= kinds[*k].full[axis]) => {
                kinds[*k].full[axis]
            }
            One(k) => kinds[*k].low[axis],
            Split(a, kids) if *a == axis => {
                let all: f32 = kids
                    .iter()
                    .map(|(s, n)| n.low(axis, *s, kinds, tight))
                    .sum();
                all + GAP * (kids.len() - 1) as f32
            }
            Split(_, kids) => {
                let all = kids.iter().map(|k| k.1.low(axis, size, kinds, tight));
                all.fold(0.0, f32::max)
            }
        }
    }

    fn high(&self, axis: usize, kinds: Kinds) -> f32 {
        match self {
            One(k) => kinds[*k].high[axis],
            Split(a, kids) => {
                let all = kids.iter().map(|k| k.1.high(axis, kinds));
                match *a == axis {
                    true => all.sum::<f32>() + GAP * (kids.len() - 1) as f32,
                    false => all.fold(0.0, f32::max),
                }
            }
        }
    }

    fn grows(&self, axis: usize, kinds: Kinds) -> bool {
        self.leaves().iter().any(|k| kinds[*k].grows[axis])
    }

    /// What fits into this room, whether its blocks have to be small for it,
    /// and what had to go.
    fn fitting(&self, room: [f32; 2], kinds: Kinds) -> (Self, bool, Vec<usize>) {
        let (mut now, mut tight, mut gone) = (self.clone(), false, Vec::new());
        'again: loop {
            for (axis, room) in room.into_iter().enumerate() {
                let need = now.low(axis, ANY, kinds, tight);
                if need <= room + 0.5 {
                    continue;
                }
                let mut all = now.leaves();
                all.retain(|k| tight || kinds[*k].spare);
                all.sort_unstable();
                for k in all.into_iter().rev() {
                    let less = now.without(k);
                    if let Some(less) = less.filter(|l| l.low(axis, ANY, kinds, tight) < need) {
                        now = less;
                        gone.push(k);
                        continue 'again;
                    }
                }
                if !tight {
                    tight = true;
                    continue 'again;
                }
            }
            return (now, tight, gone);
        }
    }

    fn place(&self, r: Rect, size: [f32; 2], kinds: Kinds, out: &mut Placed) {
        let Split(axis, kids) = self else {
            let One(k) = self else { return };
            let high = kinds[*k].high;
            let most = vec2(r.width().min(high[0]), r.height().min(high[1]));
            out.blocks.push((*k, Rect::from_min_size(r.min, most)));
            return;
        };
        let axis = *axis;
        out.rows.push((self.leaves(), axis, r));
        let square = along(r, 1 - axis).min(along(r, axis) * 0.5);
        let want = |k: &(f32, Node)| if k.0 == 0.0 { square } else { k.0 };
        let want: Vec<f32> = kids.iter().map(want).collect();
        let each = |f: &dyn Fn(&(f32, Node)) -> f32| kids.iter().map(f).collect::<Vec<f32>>();
        let low = each(&|(s, n)| n.low(axis, *s, kinds, out.tight));
        let high = each(&|k| k.1.high(axis, kinds));
        let grows: Vec<bool> = kids.iter().map(|k| k.1.grows(axis, kinds)).collect();
        let room = along(r, axis) - GAP * (kids.len() - 1) as f32;
        let sizes = share(&want, &low, &high, &grows, room);
        let first: Vec<usize> = kids.iter().map(|k| k.1.leaves()[0]).collect();
        let mut at = r.min;
        for (i, (_, kid)) in kids.iter().enumerate() {
            let mut long = r.size();
            long[axis] = sizes[i];
            let one = Rect::from_min_size(at, long);
            let mut given = size;
            given[axis] = want[i];
            kid.place(one, given, kinds, out);
            at[axis] += sizes[i] + GAP;
            if i + 1 < kids.len() {
                let mut gap = one;
                gap.min[axis] = one.max[axis];
                gap.max[axis] = one.max[axis] + GAP;
                let next = &kids[i + 1].1;
                out.cuts.push(Cut {
                    axis,
                    at: i,
                    rect: gap,
                    sizes: first.iter().copied().zip(sizes.iter().copied()).collect(),
                    low: [kid, next].map(|n| n.low(axis, 0.0, kinds, true)),
                    high: [high[i], high[i + 1]],
                });
            }
        }
    }

    /// Sizes pulled by hand. They were shown without the blocks that had no
    /// room, so each is found by the first block in it.
    fn sizes(&mut self, sizes: &[(usize, f32)]) {
        let these: Vec<usize> = sizes.iter().map(|s| s.0).collect();
        if let Split(_, kids) = self.around(&these) {
            for (k, size) in sizes {
                if let Some(kid) = kids.iter_mut().find(|n| n.1.has(*k)) {
                    kid.0 = *size;
                }
            }
        }
    }
}

fn along(r: Rect, axis: usize) -> f32 {
    r.size()[axis]
}

/// Share out the room: first among those that grow, then among all.
fn share(want: &[f32], low: &[f32], high: &[f32], grows: &[bool], room: f32) -> Vec<f32> {
    let bound = |i: usize, x: f32| x.min(high[i]).max(low[i]);
    let mut s: Vec<f32> = (0..want.len()).map(|i| bound(i, want[i])).collect();
    for only in [true, false] {
        for _ in 0..s.len() {
            let left = room - s.iter().sum::<f32>();
            let moves = |i: &usize| match left > 0.0 {
                true => s[*i] < high[*i] - 0.01,
                false => s[*i] > low[*i] + 0.01,
            };
            let free: Vec<usize> = (0..s.len())
                .filter(|i| grows[*i] || !only)
                .filter(moves)
                .collect();
            if left.abs() < 0.5 || free.is_empty() {
                break;
            }
            let all: f32 = free.iter().map(|i| s[*i]).sum();
            for i in free {
                s[i] = bound(i, s[i] + left * s[i] / all);
            }
        }
    }
    s
}

/// The gap between two parts, to pull.
#[derive(Clone)]
struct Cut {
    axis: usize,
    at: usize,
    rect: Rect,
    /// Every part of the row by its first block, and how long it is.
    sizes: Vec<(usize, f32)>,
    /// Of the two beside the gap.
    low: [f32; 2],
    high: [f32; 2],
}

#[derive(Default)]
struct Placed {
    blocks: Vec<(usize, Rect)>,
    cuts: Vec<Cut>,
    rows: Vec<(Vec<usize>, usize, Rect)>,
    /// Blocks of the layout without room in this window.
    gone: Vec<usize>,
    tight: bool,
}

/// Where a block falls: before or after the part that holds `these`.
#[derive(Clone, Debug, PartialEq)]
struct Beside {
    these: Vec<usize>,
    axis: usize,
    after: bool,
    /// How long that part is now.
    long: f32,
}

#[derive(Clone, Debug, PartialEq)]
enum Fall {
    Beside(Beside),
    Swap(usize),
}

impl Placed {
    /// What letting go here would do, and the place to light up.
    fn aim(&self, kind: usize, m: Pos2) -> Option<(Fall, Rect)> {
        let strip = |r: Rect, axis: usize, after: bool, long: f32| {
            let mut s = r;
            match after {
                true => s.min[axis] = r.max[axis] - long,
                false => s.max[axis] = r.min[axis] + long,
            }
            s
        };
        for (these, axis, r) in &self.rows {
            let side = 1 - axis;
            let these: Vec<usize> = these.iter().copied().filter(|k| *k != kind).collect();
            if !r.contains(m) || these.is_empty() {
                continue;
            }
            for after in [false, true] {
                let edge = if after { r.max[side] } else { r.min[side] };
                if (m[side] - edge).abs() < EDGE {
                    let (axis, long) = (side, along(*r, side));
                    let to = Beside {
                        these,
                        axis,
                        after,
                        long,
                    };
                    return Some((Fall::Beside(to), strip(*r, side, after, EDGE)));
                }
            }
        }
        let (k, r) = self.blocks.iter().find(|b| b.1.contains(m))?;
        if *k == kind {
            return None;
        }
        // The nearest edge, or the middle.
        let f = (m - r.min) / r.size();
        let (axis, after, far) = [
            (0, false, f.x),
            (0, true, 1.0 - f.x),
            (1, false, f.y),
            (1, true, 1.0 - f.y),
        ]
        .into_iter()
        .min_by(|a, b| a.2.total_cmp(&b.2))?;
        if far > 0.28 {
            return Some((Fall::Swap(*k), *r));
        }
        let long = along(*r, axis);
        let to = Beside {
            these: vec![*k],
            axis,
            after,
            long,
        };
        Some((Fall::Beside(to), strip(*r, axis, after, long * 0.5)))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub name: String,
    /// What the screen makes of it: whether its blocks show all their keys.
    pub more: bool,
    /// When it opens by itself, in the screen's own words. Empty: by hand.
    pub when: String,
    pub tree: Node,
}

impl Layout {
    fn write(&self, kinds: Kinds) -> String {
        let (more, tree) = (self.more as u8, self.tree.write(kinds));
        format!("{}|{more}|{}|{tree}", self.name, self.when)
    }

    fn read(line: &str, kinds: Kinds) -> Option<Self> {
        let mut p = line.trim().splitn(4, '|');
        let mut next = || p.next();
        let name = tidy(next()?);
        let (more, when) = (next()? == "1", next()?.to_string());
        let tree = Node::read(next()?, kinds)?;
        (!name.is_empty()).then_some(Self {
            name,
            more,
            when,
            tree,
        })
    }
}

fn tidy(name: &str) -> String {
    let fine = name.chars().filter(|c| !c.is_control() && *c != '|');
    fine.take(18).collect::<String>().trim().into()
}

/// A gap while it is pulled.
struct Pull {
    cut: Cut,
    from: Pos2,
}

pub struct Arrange {
    kinds: Kinds,
    /// The layouts that come with the program. They stand first and can be
    /// changed, and go back to this.
    base: &'static [&'static str],
    pub all: Vec<Layout>,
    pub now: usize,
    pub open: bool,
    placed: Placed,
    drag: Option<usize>,
    pull: Option<Pull>,
    undo: Vec<(Vec<Layout>, usize)>,
    paste: String,
    /// To be kept by the screen.
    changed: bool,
}

impl Arrange {
    pub fn new(kinds: Kinds, base: &'static [&'static str]) -> Self {
        let line = |l: &&str| Layout::read(l, kinds).expect("a layout of the program");
        Self {
            kinds,
            base,
            all: base.iter().map(line).collect(),
            now: 0,
            open: false,
            placed: Default::default(),
            drag: None,
            pull: None,
            undo: Vec::new(),
            paste: String::new(),
            changed: false,
        }
    }

    /// Everything as text: the open one first, then a line for each.
    pub fn write(&self) -> String {
        let lines = self.all.iter().map(|l| l.write(self.kinds));
        let now = self.now.to_string();
        std::iter::once(now)
            .chain(lines)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// What was kept. A line that cannot be read leaves the program's own.
    pub fn read(&mut self, text: &str) {
        let mut lines = text.lines();
        let now = lines.next().and_then(|n| n.parse().ok()).unwrap_or(0);
        for (i, line) in lines.enumerate() {
            let Some(l) = Layout::read(line, self.kinds) else {
                continue;
            };
            match self.all.get_mut(i).filter(|_| i < self.base.len()) {
                Some(own) => *own = l,
                None => self.all.push(l),
            }
        }
        self.now = usize::min(now, self.all.len() - 1);
    }

    /// Whether something is to be kept since this was last asked.
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    pub fn layout(&self) -> &Layout {
        &self.all[self.now]
    }

    pub fn go(&mut self, n: usize) {
        if n < self.all.len() && n != self.now {
            self.now = n;
            self.changed = true;
        }
    }

    fn before(&mut self) {
        self.undo.push((self.all.clone(), self.now));
        if self.undo.len() > 50 {
            self.undo.remove(0);
        }
        self.changed = true;
    }

    fn tree(&mut self) -> &mut Node {
        &mut self.all[self.now].tree
    }

    fn add(&mut self, kind: usize, to: Fall) {
        self.before();
        let kinds = self.kinds;
        match to {
            Fall::Swap(other) if self.tree().has(kind) => self.tree().swap(kind, other),
            Fall::Swap(_) => {}
            Fall::Beside(to) => {
                if let Some(rest) = self.tree().without(kind) {
                    *self.tree() = rest;
                    self.tree().put(kind, &to, kinds);
                }
            }
        }
    }

    /// Where a block goes that was only asked for: a low one below all the
    /// others, the rest beside the largest block that can spare the room.
    fn room_for(&self, kind: usize) -> Beside {
        let (kinds, tree) = (self.kinds, &self.layout().tree);
        let new = &kinds[kind];
        let below = Beside {
            these: tree.leaves(),
            axis: 1,
            after: true,
            long: 2000.0,
        };
        let all = self.placed.blocks.iter().map(|b| b.1);
        let all = all.fold(Rect::NOTHING, |a, b| a.union(b));
        let spare = all.height() - tree.low(1, ANY, kinds, false) - GAP;
        if !new.grows[1] && spare >= new.low[1] {
            return below;
        }
        let mut blocks = self.placed.blocks.clone();
        blocks.sort_by(|a, b| b.1.area().total_cmp(&a.1.area()));
        for (k, r) in blocks {
            for axis in [0, 1] {
                let left = along(r, axis) - GAP - new.low[axis];
                if left >= kinds[k].low[axis] && along(r, 1 - axis) >= new.low[1 - axis] {
                    return Beside {
                        these: vec![k],
                        axis,
                        after: true,
                        long: along(r, axis),
                    };
                }
            }
        }
        below
    }

    /// Where each block goes. `instead` is shown in place of the layout;
    /// what is in `hide` is left out for now.
    pub fn places(
        &mut self,
        all: Rect,
        instead: Option<&Node>,
        hide: &[usize],
    ) -> Vec<(usize, Rect)> {
        let mut tree = instead.unwrap_or(&self.all[self.now].tree).clone();
        for k in hide {
            tree = tree.without(*k).unwrap_or(tree);
        }
        let (tree, tight, gone) = tree.fitting([all.width(), all.height()], self.kinds);
        let mut placed = Placed {
            tight,
            gone,
            ..Default::default()
        };
        tree.place(all, [ANY; 2], self.kinds, &mut placed);
        if instead.is_some() {
            placed.cuts.clear();
        }
        self.placed = placed;
        self.placed.blocks.clone()
    }

    /// For a block that is drawn while arranging: it does nothing and is dim.
    pub fn still(&self, ui: &mut Ui) {
        if self.open {
            ui.visuals_mut().widgets.noninteractive.weak_bg_fill = th().well;
            ui.disable();
        }
    }

    /// The gaps, and while arranging the blocks, to be drawn after them.
    pub fn handles(&mut self, ui: &mut Ui) {
        let t = th();
        for cut in self.placed.cuts.clone() {
            let beside = [cut.at, cut.at + 1].map(|i| cut.sizes[i].0);
            let id = ui.id().with(("cut", beside));
            let r = ui.interact(cut.rect, id, Sense::drag());
            if r.hovered() || r.dragged() {
                let way = [CursorIcon::ResizeHorizontal, CursorIcon::ResizeVertical];
                ui.ctx().set_cursor_icon(way[cut.axis]);
                let c = cut.rect.center();
                let line = match cut.axis {
                    0 => Rect::from_center_size(c, vec2(2.0, cut.rect.height())),
                    _ => Rect::from_center_size(c, vec2(cut.rect.width(), 2.0)),
                };
                ui.painter().rect_filled(line, 1.0, t.song);
            }
            let Some(m) = r.interact_pointer_pos() else {
                continue;
            };
            if r.drag_started() {
                self.before();
                let from = ui.input(|i| i.pointer.press_origin()).unwrap_or(m);
                self.pull = Some(Pull { cut, from });
            }
            if let Some(Pull { cut, from }) = self.pull.as_ref().filter(|_| r.dragged()) {
                let (a, b) = (cut.sizes[cut.at].1, cut.sizes[cut.at + 1].1);
                let most = (b - cut.low[1]).min(cut.high[0] - a);
                let least = (cut.low[0] - a).max(b - cut.high[1]);
                let by = (m - *from)[cut.axis].max(least).min(most);
                let mut sizes = cut.sizes.clone();
                sizes[cut.at].1 += by;
                sizes[cut.at + 1].1 -= by;
                self.tree().sizes(&sizes);
                self.changed = true;
            }
        }
        if self.pull.is_some() && !ui.input(|i| i.pointer.any_down()) {
            self.pull = None;
        }
        if self.open {
            self.blocks(ui);
        }
    }

    fn blocks(&mut self, ui: &mut Ui) {
        let t = th();
        let p = ui.painter().clone();
        let mut out = None;
        for (k, r) in self.placed.blocks.clone() {
            let name = self.kinds[k].name;
            let one = ui.interact(r, ui.id().with(("block", k)), Sense::drag());
            let say = format!("Move {name}");
            one.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &say));
            let held = self.drag == Some(k);
            let near = one.hovered() || held;
            p.rect_filled(
                r,
                t.corner,
                t.well.gamma_multiply(if held { 0.7 } else { 0.2 }),
            );
            let edge = Stroke::new(1.0, if near { t.lit } else { t.weak });
            p.rect_stroke(r, t.corner, edge, egui::StrokeKind::Inside);
            tag(&p, r.center(), name, if near { t.lit } else { t.text });
            if near {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
            if one.drag_started() {
                self.drag = Some(k);
            }
            if self.placed.blocks.len() > 1 {
                let x = Rect::from_center_size(r.right_top() + vec2(-15.0, 15.0), vec2(22.0, 22.0));
                let x = ui.put(x, Key::new("x").min_size(vec2(22.0, 22.0)));
                let say = format!("Take away {name}");
                x.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &say));
                if x.on_hover_text("Take away").clicked() {
                    out = Some(k);
                }
            }
        }
        if let Some(rest) = out.and_then(|k| self.tree().without(k)) {
            self.before();
            *self.tree() = rest;
        }
        let Some(kind) = self.drag else { return };
        let m = ui.input(|i| i.pointer.interact_pos());
        let aim = m.and_then(|m| self.placed.aim(kind, m));
        let top = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("held block"));
        let p = ui.ctx().layer_painter(top);
        if let Some((_, r)) = &aim {
            p.rect_filled(*r, t.corner, t.song.gamma_multiply(0.35));
            let edge = Stroke::new(2.0, t.song);
            p.rect_stroke(*r, t.corner, edge, egui::StrokeKind::Inside);
        }
        if let Some(m) = m {
            tag(&p, m, self.kinds[kind].name, t.lit);
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.drag = None;
        } else if !ui.input(|i| i.pointer.any_down()) {
            self.drag = None;
            if let Some((to, _)) = aim {
                self.add(kind, to);
            }
        }
    }

    /// The names of the layouts. `tip` is the key that opens one; `rest` is
    /// what the other keys of the row need.
    pub fn names(&mut self, ui: &mut Ui, rest: f32, tip: impl Fn(usize) -> String) {
        let names: Vec<String> = self.all.iter().map(|l| l.name.clone()).collect();
        let size = FontId::proportional(14.0);
        let long = |n: &String| {
            let text = ui.painter();
            let g = text.layout_no_wrap(n.clone(), size.clone(), Color32::WHITE);
            g.size().x + 30.0
        };
        let all: f32 = names.iter().map(long).sum();
        let mut to = None;
        if all < ui.available_width() - rest || names.len() <= self.base.len() {
            for (n, name) in names.iter().enumerate() {
                let k = Key::new(name).on(n == self.now).text(14.0);
                let k = ui.add(k.min_size(vec2(0.0, 28.0)));
                let tip = tip(n);
                let k = if tip.is_empty() {
                    k
                } else {
                    k.on_hover_text(tip)
                };
                if k.clicked() {
                    to = Some(n);
                }
            }
        } else {
            ui.menu_button(format!("Layout: {}", names[self.now]), |ui| {
                for (n, name) in names.iter().enumerate() {
                    if ui.selectable_label(n == self.now, name).clicked() {
                        to = Some(n);
                        ui.close_menu();
                    }
                }
            });
        }
        if let Some(n) = to {
            self.go(n);
        }
    }

    /// The keys while arranging, in place of those of the screen. `whens` are
    /// the moments at which a layout can open by itself: what is kept, and
    /// the words for it.
    pub fn keys(&mut self, ui: &mut Ui, whens: &[(String, String)], more: &str) {
        ui.visuals_mut().button_frame = true;
        ui.spacing_mut().item_spacing.x = 8.0;
        let mut l = self.layout().clone();
        let edit = egui::TextEdit::singleline(&mut l.name).desired_width(110.0);
        let r = ui.add(edit);
        r.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, "Name of the layout")
        });
        // Every letter is kept, but taken back as one.
        if r.gained_focus() {
            self.before();
        }
        l.name = l.name.chars().filter(|c| *c != '|').take(18).collect();
        if r.changed() {
            self.all[self.now].name = l.name.clone();
            self.changed = true;
        }
        if r.lost_focus() && l.name.trim().is_empty() {
            self.all[self.now].name = format!("Layout {}", self.now + 1);
        }
        ui.menu_button("Add", |ui| {
            let mut any = false;
            for (k, kind) in self.kinds.iter().enumerate() {
                let (there, gone) = (l.tree.has(k), self.placed.gone.contains(&k));
                if there && !gone {
                    continue;
                }
                any = true;
                let name = match gone {
                    true => format!("{}: no room", kind.name),
                    false => kind.name.to_string(),
                };
                if ui.add_enabled(!gone, egui::Button::new(name)).clicked() {
                    let to = self.room_for(k);
                    self.add(k, Fall::Beside(to));
                    ui.close_menu();
                }
            }
            if !any {
                ui.label("Everything is there");
            }
        });
        if !more.is_empty() && ui.add(Key::new(more).on(l.more)).clicked() {
            self.before();
            self.all[self.now].more ^= true;
        }
        let by_hand = (String::new(), "by hand".to_string());
        let whens = || std::iter::once(&by_hand).chain(whens);
        if whens().count() > 1 {
            let now = whens().find(|w| w.0 == l.when);
            // One for a controller that is not there keeps its name.
            let now = now.map_or(l.when.trim_start_matches("with "), |w| &w.1);
            let now: String = now.chars().take(26).collect();
            let r = ui.menu_button(format!("Opens: {now}"), |ui| {
                for (when, name) in whens() {
                    if ui.selectable_label(l.when == *when, name).clicked() {
                        self.before();
                        // One layout for each moment.
                        for other in self.all.iter_mut().filter(|o| o.when == *when) {
                            other.when.clear();
                        }
                        self.all[self.now].when = when.clone();
                        ui.close_menu();
                    }
                }
            });
            r.response.on_hover_text("When this layout opens by itself");
        }
        ui.menu_button("Share", |ui| {
            if ui.button("Copy this layout as text").clicked() {
                ui.ctx().copy_text(l.write(self.kinds));
                ui.close_menu();
            }
            let edit = egui::TextEdit::singleline(&mut self.paste).hint_text("Paste one here");
            ui.add(edit.desired_width(220.0));
            let new = Layout::read(&self.paste, self.kinds);
            if let Some(new) = new {
                self.paste.clear();
                self.append(new);
                ui.close_menu();
            } else if !self.paste.trim().is_empty() {
                ui.label("Not a layout");
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(8.0);
            let done = Key::new("Done").ink(th().song).min_size(vec2(64.0, 26.0));
            if ui.add(done).clicked() {
                self.close();
            }
            if ui.key("New").on_hover_text("A copy, to change").clicked() {
                let mut new = l.clone();
                new.name = format!("Layout {}", self.all.len() + 1);
                new.when.clear();
                self.append(new);
            }
            let own = self.now >= self.base.len();
            if ui.key(if own { "Delete" } else { "Reset" }).clicked() {
                self.before();
                match self.base.get(self.now) {
                    Some(line) => self.all[self.now] = Layout::read(line, self.kinds).unwrap(),
                    None => {
                        self.all.remove(self.now);
                        self.now -= 1;
                    }
                }
            }
            let undo = ui.add_enabled_ui(!self.undo.is_empty(), |ui| ui.key("Undo"));
            if undo.inner.clicked() {
                (self.all, self.now) = self.undo.pop().unwrap();
                self.changed = true;
            }
        });
    }

    fn append(&mut self, new: Layout) {
        self.before();
        self.all.push(new);
        self.now = self.all.len() - 1;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.drag = None;
        self.undo.clear();
        self.paste.clear();
    }
}

fn tag(p: &egui::Painter, at: Pos2, name: &str, ink: Color32) {
    let t = th();
    let g = p.layout_no_wrap(name.into(), FontId::proportional(15.0), ink);
    let r = Rect::from_center_size(at, g.size() + vec2(20.0, 10.0));
    p.rect_filled(r, t.corner.min(6), t.over(t.panel));
    let at = Align2::CENTER_CENTER.anchor_size(r.center(), g.size()).min;
    p.galley(pos2(at.x, at.y), g, ink);
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn kind(name: &'static str, low: f32, full: f32, grows: bool) -> Kind {
        Kind {
            name,
            low: [low; 2],
            full: [full; 2],
            high: [ANY; 2],
            own: [full; 2],
            grows: [grows; 2],
            spare: false,
        }
    }
    static KINDS: [Kind; 4] = [
        kind("Top", 20.0, 40.0, false),
        Kind {
            grows: [true, false],
            ..kind("Deck A", 50.0, 100.0, true)
        },
        kind("Songs", 50.0, 80.0, true),
        Kind {
            spare: true,
            ..kind("Extra", 30.0, 30.0, false)
        },
    ];
    const BASE: &str = "Full|1||y(40 Top,200 x(300 Deck-A,100 Extra),300 Songs)";

    fn size(a: &mut Arrange, all: [f32; 2], k: usize) -> Option<[f32; 2]> {
        let all = Rect::from_min_size(pos2(0.0, 0.0), all.into());
        let all = a.places(all, None, &[]);
        let r = all.into_iter().find(|b| b.0 == k)?.1;
        Some([r.width().round(), r.height().round()])
    }

    #[test]
    fn room_is_shared_and_the_least_goes_first() {
        let mut a = Arrange::new(&KINDS, &[BASE]);
        // The songs take what is left and give it back first.
        assert_eq!(size(&mut a, [400.0, 752.0], 2), Some([400.0, 500.0]));
        assert_eq!(size(&mut a, [400.0, 352.0], 2), Some([400.0, 100.0]));
        assert_eq!(size(&mut a, [400.0, 352.0], 1), Some([294.0, 200.0]));
        // Then the others, down to where they still show everything.
        let low = size(&mut a, [400.0, 242.0], 1).unwrap();
        assert!((100.0..130.0).contains(&low[1]), "{low:?}");
        // Before a block is lost, all may be small.
        assert!(size(&mut a, [400.0, 140.0], 2).is_some());
        assert!(size(&mut a, [400.0, 140.0], 1).unwrap()[1] < 100.0);
        assert_eq!(size(&mut a, [400.0, 100.0], 2), None);
        // Without room the least goes, and comes back.
        assert_eq!(size(&mut a, [110.0, 600.0], 3), None);
        assert_eq!(a.placed.gone, [3]);
        assert!(size(&mut a, [400.0, 600.0], 3).is_some());
    }

    #[test]
    fn blocks_move_and_come_back() {
        let mut a = Arrange::new(&KINDS, &[BASE]);
        let all = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0));
        a.places(all, None, &[]);
        // Left of the songs, by its left edge.
        let songs = a.placed.blocks.iter().find(|b| b.0 == 2).unwrap().1;
        let m = songs.left_center() + vec2(40.0, 0.0);
        let (to, _) = a.placed.aim(3, m).unwrap();
        a.add(3, to);
        let text = a.layout().tree.write(&KINDS);
        assert_eq!(text, "y(40 Top,200 Deck-A,300 x(30 Extra,800 Songs))");
        // Below everything, by the lowest edge: one block for the whole width.
        a.places(all, None, &[]);
        let m = pos2(60.0, 598.0);
        let (to, _) = a.placed.aim(1, m).unwrap();
        a.add(1, to);
        let now = size(&mut a, [800.0, 600.0], 1).unwrap();
        assert_eq!(now[0], 800.0);
        // In the middle of another they change places.
        let (to, _) = a
            .placed
            .aim(0, a.placed.blocks.last().unwrap().1.center())
            .unwrap();
        assert_eq!(to, Fall::Swap(1));
        a.add(0, to);
        assert!(a.layout().tree.write(&KINDS).starts_with("y(100 Deck-A"));
        assert_eq!(a.undo.len(), 3);
        // Onto itself nothing happens.
        a.places(all, None, &[]);
        let own = a.placed.blocks[0].1.center();
        assert_eq!(a.placed.aim(1, own), None);
    }

    #[test]
    fn pulled_sizes_stay_when_a_block_had_no_room() {
        let mut a = Arrange::new(&KINDS, &["A|0||x(100 Top,40 Extra,200 Songs)"]);
        let all = Rect::from_min_size(pos2(0.0, 0.0), vec2(140.0, 200.0));
        a.places(all, None, &[]);
        assert_eq!(a.placed.gone, [3]);
        a.tree().sizes(&[(0, 45.0), (2, 89.0)]);
        assert_eq!(a.layout().tree.write(&KINDS), "x(45 Top,40 Extra,89 Songs)");
    }

    #[test]
    fn a_block_can_be_as_wide_as_high_and_be_left_out() {
        let mut a = Arrange::new(&KINDS, &["A|0||y(400 x(0 Top,300 Songs),40 Extra)"]);
        let r = size(&mut a, [900.0, 386.0], 0).unwrap();
        assert!((r[0] - r[1]).abs() < 1.0, "{r:?}");
        let all = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 386.0));
        let left = a.places(all, None, &[0, 3]);
        assert_eq!(left, [(2, all)]);
        assert!(a.placed.gone.is_empty());
    }

    #[test]
    fn a_new_block_goes_where_there_is_room() {
        let mut a = Arrange::new(&KINDS, &["A|0||y(40 Top,60 Deck-A)"]);
        let all = Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 300.0));
        a.places(all, None, &[]);
        let to = a.room_for(2);
        assert_eq!((to.these.as_slice(), to.axis), (&[1][..], 0));
        // A low one below all, for the whole width.
        let to = a.room_for(3);
        assert_eq!((to.these.len(), to.axis), (2, 1));
    }

    #[test]
    fn layouts_are_kept_and_nonsense_is_not_taken() {
        let mut a = Arrange::new(&KINDS, &[BASE]);
        let mut own = a.layout().clone();
        (own.name, own.when) = ("Mine".into(), "both".into());
        a.append(own);
        let text = a.write();
        let mut b = Arrange::new(&KINDS, &[BASE]);
        b.read(&text);
        assert_eq!((&b.all, b.now), (&a.all, 1));
        let deep = "x(1 ".repeat(5000);
        for bad in [
            "",
            "A|1|",
            "A|1||Nothing",
            "A|1||x(1 Top,2 Top)",
            "A|1||x(NaN Top,5 Songs)",
            "A|1||x(1 Top) more",
            "A|1||x()",
            &format!("A|1||{deep}"),
        ] {
            assert_eq!(Layout::read(bad, &KINDS), None, "{bad:.40}");
        }
        let odd = Layout::read("A|1||x(9e9 Top,-5 Songs)", &KINDS).unwrap();
        b.all.push(odd);
        b.now = b.all.len() - 1;
        let r = size(&mut b, [500.0, 300.0], 2).unwrap();
        assert!(r[0] > 0.0 && r[0] <= 500.0, "{r:?}");
    }
}
