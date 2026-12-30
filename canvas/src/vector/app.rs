use crate::{
    art,
    controls::{Preview, Slide, Wheel},
    files, io, output, render,
    win::*,
};
use renart_core::{
    vector::{Pt, *},
    Image, Result,
};
use std::{collections::VecDeque, path::PathBuf, sync::Arc};
use A::*;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
#[path = "ui.rs"]
mod ui;
pub fn message(h: H, s: &str, f: u32) -> i32 {
    unsafe { MessageBoxW(h, wide(s).as_ptr(), wide("RenART Vector").as_ptr(), f) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Nodes,
    Pen,
    Pencil,
    Rect,
    Oval,
    Star,
    Line,
    Text,
    Dropper,
    Pan,
    Zoom,
}
const TOOLS: [(Tool, &str, &str); 12] = [
    (Tool::Select, "Select", "V"),
    (Tool::Nodes, "Nodes", "A"),
    (Tool::Pen, "Pen", "P"),
    (Tool::Pencil, "Pencil", "N"),
    (Tool::Rect, "Rectangle", "M"),
    (Tool::Oval, "Ellipse", "L"),
    (Tool::Star, "Star", "S"),
    (Tool::Line, "Line", "\\"),
    (Tool::Text, "Type", "T"),
    (Tool::Dropper, "Sample", "I"),
    (Tool::Pan, "Hand", "H"),
    (Tool::Zoom, "Zoom", "Z"),
];
const COLORS: [u32; 12] = [
    0x11121d, 0xffffff, 0xe2d5b3, 0xf25875, 0xf5894e, 0xffd267, 0x94dc6b, 0x40d6b6, 0x59cafa,
    0x4569fa, 0x9156ef, 0xe965ab,
];
const FONTS: [&str; 5] = [
    "Segoe UI",
    "Arial",
    "Georgia",
    "Consolas",
    "Times New Roman",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum A {
    Home,
    New,
    Open,
    Import,
    Recent(usize),
    Demo,
    Save,
    SaveAs,
    Export,
    Help,
    Undo,
    Redo,
    Cancel,
    Use(Tool),
    Stage,
    Grid,
    Snap,
    Zoom(i32),
    Scroll(i32),
    Field(usize),
    Slider(usize),
    Color(usize),
    Target(usize),
    Clear(usize),
    Swatch(usize),
    Swap,
    Finish,
    ClosePath,
    NodeKind(bool),
    Remove,
    Duplicate,
    Copy,
    Cut,
    Paste,
    All,
    Align(usize),
    Merge(usize),
    Group(bool),
    Flip(bool),
    Rotate,
    Page,
    Face,
    Bold,
    Layer(usize),
    Eye(usize),
    Lock(usize),
    Raise(i32),
    Bump(i32, i32),
    Outline,
    Transparent,
}
#[derive(Clone)]
struct Edit {
    art: Art,
    sel: Vec<usize>,
    node: Option<(usize, usize)>,
    pen: bool,
}
impl Edit {
    fn select_group(&mut self, idx: usize, shift: bool) {
        let group = self.art.objects[idx].group;
        let member = |i: usize| {
            i == idx
                || (group > 0 && self.art.objects[i].group == group && !self.art.objects[i].locked)
        };
        if shift && self.sel.contains(&idx) {
            self.sel.retain(|&i| !member(i));
        } else {
            if !shift {
                self.sel.clear()
            }
            for i in 0..self.art.objects.len() {
                if i != idx && member(i) && !self.sel.contains(&i) {
                    self.sel.push(i)
                }
            }
            if !self.sel.contains(&idx) {
                self.sel.push(idx)
            }
        }
        self.node = None;
        self.pen = false;
    }
    fn one(&self) -> Option<usize> {
        self.sel.last().copied()
    }
    fn bounds(&self) -> Option<Bounds> {
        let mut iter = self.sel.iter().map(|&i| self.art.objects[i].bounds());
        let b = iter.next()?;
        Some(iter.fold(b, |b, t| b.include(t.a).include(t.b)))
    }
    fn select(&mut self, ids: Vec<usize>) {
        self.sel = ids;
        self.pen = false;
        self.node = None
    }
    fn each(&mut self, mut f: impl FnMut(&mut Object)) {
        for &i in &self.sel {
            f(&mut self.art.objects[i])
        }
    }
}
#[derive(Clone, Copy)]
enum Mode {
    Move,
    Scale(usize),
    Turn,
    Box,
    Pan,
    Draw(Tool),
    Anchor(usize, usize, usize),
    Adjust(usize, Slide),
}
struct Drag {
    start: Pt,
    at: Pt,
    screen: Pt,
    mode: Mode,
    before: Edit,
    pan: Pt,
    style: Style,
}
#[derive(Clone, Copy, PartialEq)]
struct View {
    width: u32,
    height: u32,
    scale: f32,
    origin: Pt,
}
#[derive(Clone)]
struct Request {
    art: Art,
    view: View,
    outline: bool,
}
fn preview(mut r: Request) -> Image {
    let v = r.view;
    if r.outline {
        for o in &mut r.art.objects {
            o.image = None;
            o.style = Style {
                fill: None,
                stroke: Some(0x30344a),
                width: 1. / v.scale,
                ..Style::default()
            }
        }
    }
    render::render(&r.art, v.width, v.height, v.scale, v.origin, 0)
        .unwrap_or_else(|_| Image::new(1, 1, 0xffff00ff).unwrap())
}
pub struct App {
    h: H,
    pub splash: bool,
    home: bool,
    cover: Image,
    logo: Image,
    path: Option<PathBuf>,
    recent: Vec<PathBuf>,
    edit: Edit,
    saved: Art,
    past: VecDeque<Edit>,
    future: Vec<Edit>,
    clip: Vec<Object>,
    drag: Option<Drag>,
    tool: Tool,
    paint: Style,
    paint_target: usize,
    palette: [u32; 16],
    font: usize,
    bold: bool,
    size: i32,
    text_pt: Pt,
    scroll: i32,
    rows: i32,
    grid: bool,
    snap: bool,
    outline: bool,
    transparent: bool,
    pub stage: R,
    page: R,
    clip_rect: R,
    view: Option<View>,
    pan: Pt,
    zoom: f32,
    preview: Preview<Request>,
    monitor: Option<Image>,
    status: String,
    pub over: Option<A>,
    ghost: Option<Pt>,
    targets: Vec<(R, A)>,
    wheel: Wheel<usize>,
    pub field: Option<(usize, R, String)>,
}
fn snap45(start: Pt, to: Pt) -> Pt {
    let d = to - start;
    let a = std::f32::consts::FRAC_PI_4;
    Pt(d.len(), 0.).turn((d.1.atan2(d.0) / a).round() * a) + start
}
fn snap_grid(p: Pt) -> Pt {
    Pt((p.0 / 10.).round() * 10., (p.1 / 10.).round() * 10.)
}
impl App {
    pub fn new(h: H) -> Result<Self> {
        let art = Art::new(1200, 800)?;
        Ok(Self {
            h,
            splash: true,
            home: true,
            cover: art::cover()?,
            logo: io::memory_image(include_bytes!("../../../icons/Vector.png"))?,
            path: None,
            recent: files::recent("Vector", "svg"),
            saved: art.clone(),
            edit: Edit {
                art,
                sel: vec![],
                node: None,
                pen: false,
            },
            past: VecDeque::new(),
            future: vec![],
            clip: vec![],
            drag: None,
            tool: Tool::Select,
            paint: Style {
                fill: Some(0xf25875),
                width: 3.,
                ..Style::default()
            },
            paint_target: 0,
            palette: [0; 16],
            font: 0,
            bold: true,
            size: 80,
            text_pt: Pt::default(),
            scroll: 0,
            rows: 3,
            grid: false,
            snap: false,
            outline: false,
            transparent: false,
            stage: R::default(),
            page: R::default(),
            clip_rect: R::default(),
            view: None,
            pan: Pt::default(),
            zoom: 1.,
            preview: Preview::new(h, preview)?,
            monitor: None,
            status: String::new(),
            over: None,
            ghost: None,
            targets: vec![],
            wheel: Wheel::default(),
            field: None,
        })
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn hover(&mut self, hit: Option<A>, x: i32, y: i32) -> bool {
        let ghost = if hit == Some(Stage) && self.tool == Tool::Pen && self.edit.pen {
            let p = self.page_point(Pt(x as f32, y as f32));
            Some(if self.snap { snap_grid(p) } else { p })
        } else {
            None
        };
        let changed = self.over != hit || ghost != self.ghost;
        self.over = hit;
        self.ghost = ghost;
        changed
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<A> {
        self.targets
            .iter()
            .rev()
            .find(|(r, a)| {
                if matches!(a, Slider(_)) {
                    crate::controls::hit(*r, x, y)
                } else {
                    r.has(x, y)
                }
            })
            .map(|v| v.1)
    }
    fn dirty(&self) -> bool {
        self.edit.art != self.saved
    }
    fn scale(&self) -> f32 {
        self.page.w().max(1) as f32 / self.edit.art.w as f32
    }
    fn page_point(&self, p: Pt) -> Pt {
        (p - Pt(self.page.l as f32, self.page.t as f32)) * (1. / self.scale())
    }
    fn xy(&self, p: Pt) -> Pt {
        p * self.scale() + Pt(self.page.l as f32, self.page.t as f32)
    }
    fn queue(&self) {
        if let Some(view) = self.view {
            self.preview.submit(Request {
                art: self.edit.art.clone(),
                view,
                outline: self.outline,
            })
        }
    }
    fn refresh(&self) {
        self.preview.reset();
        self.queue()
    }
    fn reveal(&mut self) {
        if let Some(i) = self.edit.one() {
            let row = (self.edit.art.objects.len() - i - 1) as i32;
            self.scroll = self.scroll.clamp((row - self.rows + 1).max(0), row)
        }
    }
    fn sync_style(&mut self) {
        if let Some(i) = self.edit.one() {
            let o = &self.edit.art.objects[i];
            if o.image.is_none() {
                self.paint = o.style
            }
        }
    }
    fn changed(&mut self, old: Edit) -> Result<()> {
        self.edit.art.group_ids();
        if old.art != self.edit.art {
            if let Err(e) = self.edit.art.validate() {
                self.edit = old;
                self.refresh();
                return Err(e);
            }
            self.past.push_back(old);
            self.future.clear();
            let mut seen = std::collections::HashSet::new();
            let mut bytes = 0usize;
            let mut visit = |art: &Art| {
                for o in &art.objects {
                    bytes += 128 + o.paths.iter().map(|c| c.nodes.len() * 24).sum::<usize>();
                    if let Some(img) = &o.image {
                        if seen.insert(Arc::as_ptr(img)) {
                            bytes += img.bytes()
                        }
                    }
                }
                bytes
            };
            visit(&self.edit.art);
            visit(&self.saved);
            let keep = self
                .past
                .iter()
                .rev()
                .take(100)
                .take_while(|v| visit(&v.art) <= renart_core::HISTORY_BYTES)
                .count()
                .max(1);
            self.past.drain(..self.past.len() - keep);
        }
        self.reveal();
        self.refresh();
        Ok(())
    }
    pub fn tick(&mut self) -> Result<bool> {
        if let Some(im) = self.preview.take() {
            if im.w == 1 && im.h == 1 && im.pixels[0] == 0xffff00ff {
                return Err("Could not render the stage at this zoom.".into());
            }
            self.monitor = Some(im);
            Ok(true)
        } else {
            Ok(false)
        }
    }
    fn reset(&mut self, a: Art, p: Option<PathBuf>, saved: bool) {
        self.home = false;
        self.path = p;
        self.saved = if saved {
            a.clone()
        } else {
            Art::new(a.w, a.h).unwrap()
        };
        self.edit = Edit {
            art: a,
            sel: vec![],
            node: None,
            pen: false,
        };
        self.past.clear();
        self.future.clear();
        self.zoom = 1.;
        self.pan = Pt::default();
        self.tool = Tool::Select;
        self.scroll = 0;
        self.view = None;
        self.monitor = None;
        self.outline = false;
        self.status = "Select an object or choose a drawing tool.    •    F1  Shortcuts".into();
        self.preview.reset()
    }
    pub fn leave(&mut self) -> Result<bool> {
        if !self.dirty() {
            return Ok(true);
        }
        match message(
            self.h,
            "Save changes to this illustration before leaving?",
            0x23,
        ) {
            6 => self.save(false),
            7 => Ok(true),
            _ => Ok(false),
        }
    }
    fn save(&mut self, copy: bool) -> Result<bool> {
        let Some(p) = self
            .path
            .clone()
            .filter(|_| !copy)
            .or_else(|| io::choose(self.h, true, "svg"))
        else {
            return Ok(false);
        };
        if io::extension(&p) != "svg" {
            return Err("Save the illustration as .svg.".into());
        }
        output::save(&self.edit.art, &p, 1)?;
        files::remember("Vector", &mut self.recent, &p);
        self.path = Some(p);
        self.saved = self.edit.art.clone();
        self.status = "Saved editable SVG with embedded artwork.".into();
        Ok(true)
    }
    pub fn add(&mut self, paths: Vec<PathBuf>, act: A) -> Result<()> {
        if paths.is_empty() || self.dragging() {
            return Ok(());
        }
        let replace = self.home || act == Open;
        if replace && !self.leave()? {
            return Ok(());
        }
        let mut files = paths.iter();
        let mut native = false;
        let mut p = None;
        let mut a = if replace {
            let path = files.next().unwrap();
            let (a, own) = output::open(path)?;
            if own && paths.len() == 1 {
                p = Some(path.to_owned());
                native = true
            }
            a
        } else {
            self.edit.art.clone()
        };
        let first = a.objects.len();
        for file in files {
            let (mut more, _) = output::open(file)?;
            let k = (a.w as f32 / more.w as f32)
                .min(a.h as f32 / more.h as f32)
                .min(1.);
            let off = (Pt(a.w as f32, a.h as f32) - Pt(more.w as f32, more.h as f32) * k) * 0.5;
            for o in &mut more.objects {
                o.map(|v| v * k + off);
                o.style.width *= k
            }
            a.append(more.objects);
            a.validate()?
        }
        if replace {
            if let Some(file) = &p {
                files::remember("Vector", &mut self.recent, file)
            }
            self.reset(a, p, native)
        } else {
            let old = self.edit.clone();
            self.edit.art = a;
            self.edit.select(
                (first..self.edit.art.objects.len())
                    .filter(|&i| !self.edit.art.objects[i].locked)
                    .collect(),
            );
            self.tool = Tool::Select;
            self.changed(old)?
        }
        if !native {
            self.status = "Placed artwork. Check styles and blending, then save a new SVG.".into()
        }
        Ok(())
    }
    fn style(&self) -> Style {
        self.edit
            .one()
            .map_or(self.paint, |i| self.edit.art.objects[i].style)
    }
    fn paint_edit(&mut self, f: impl Fn(&mut Style)) {
        f(&mut self.paint);
        self.edit.each(|o| {
            if o.image.is_none() {
                f(&mut o.style)
            }
        })
    }
    fn set_color(&mut self, index: usize, c: Option<u32>) {
        self.paint_target = index;
        self.paint_edit(|s| match index {
            0 => {
                s.fill = c;
                if c.is_none() {
                    s.end = None
                }
            }
            1 => {
                s.stroke = c;
                if s.width == 0. {
                    s.width = 1.
                }
            }
            _ => {
                s.end = c;
                if c.is_some() && s.fill.is_none() {
                    s.fill = Some(0xffffff)
                }
            }
        })
    }
    fn set_value(&mut self, i: usize, v: i16) {
        if i == 0 {
            self.paint_edit(|s| {
                s.width = v as f32 / 10.;
                if s.width > 0. && s.stroke.is_none() {
                    s.stroke = Some(0x181824)
                }
            })
        } else {
            self.paint.alpha = v as u8;
            self.edit.each(|o| o.style.alpha = v as u8)
        }
    }
    fn slider(&self, i: usize) -> Option<Slide> {
        let r = self.targets.iter().find(|(_, a)| *a == Slider(i))?.0;
        let s = self.style();
        Some(if i == 0 {
            Slide::new(
                r,
                (s.width * 10.).round() as i16,
                0,
                400.max((s.width * 10.) as i16),
            )
        } else {
            Slide::new(r, s.alpha as i16, 0, 100)
        })
    }
    pub fn nudge(&mut self, i: usize, d: i16) -> Result<()> {
        let old = self.edit.clone();
        let v = self.slider(i).ok_or("No control")?.original;
        let step = self.wheel.ticks(i, d);
        if step != 0 {
            self.set_value(i, (v + step).clamp(0, if i == 0 { 20480 } else { 100 }));
            self.changed(old)?
        }
        Ok(())
    }
    fn field(&mut self, i: usize) {
        let s = self.style();
        let b = self.edit.bounds().unwrap_or_default();
        let val = match i {
            0 => s.width.to_string(),
            1 => s.alpha.to_string(),
            2..=5 => format!("{:.2}", [b.a.0, b.a.1, b.size().0, b.size().1][i - 2]),
            6 => self
                .edit
                .one()
                .map(|j| self.edit.art.objects[j].name.clone())
                .unwrap_or_default(),
            7 => "Your text".into(),
            8 => self.size.to_string(),
            9 => self.edit.art.w.to_string(),
            10 => self.edit.art.h.to_string(),
            11 => format!(
                "#{:06X}",
                [s.fill, s.stroke, s.end][self.paint_target].unwrap_or(0xffffff)
            ),
            _ => String::new(),
        };
        if let Some(&(r, _)) = self.targets.iter().find(|(_, a)| *a == Field(i)) {
            self.field = Some((i, r, val))
        }
    }
    pub fn apply_number(&mut self, i: usize, v: &str) -> Result<()> {
        let old = self.edit.clone();
        let v = v.trim();
        let num = |lo: f32, hi: f32| {
            v.parse::<f32>()
                .ok()
                .filter(|x| *x >= lo && *x <= hi)
                .ok_or_else(|| format!("Enter a value from {lo} to {hi}."))
        };
        match i {
            0 => self.set_value(0, (num(0., 2048.)? * 10.).round() as i16),
            1 => self.set_value(1, num(0., 100.)?.round() as i16),
            2..=5 => {
                let b = self.edit.bounds().ok_or("Choose an object.")?;
                if i == 2 || i == 3 {
                    let x = num(-100000., 100000.)?;
                    let d = if i == 2 {
                        Pt(x - b.a.0, 0.)
                    } else {
                        Pt(0., x - b.a.1)
                    };
                    self.edit.each(|o| o.shift(d))
                } else {
                    let x = num(0.01, 100000.)?;
                    let size = b.size();
                    let dim = if i == 4 { size.0 } else { size.1 };
                    if dim <= 0.0001 {
                        return Err("Cannot scale a zero length edge.".into());
                    }
                    let k = if i == 4 {
                        Pt(x / dim, 1.)
                    } else {
                        Pt(1., x / dim)
                    };
                    self.edit.each(|o| o.map(|p| b.a + (p - b.a).scale(k)))
                }
            }
            6 => {
                if v.is_empty() {
                    return Err("Enter a name.".into());
                }
                let j = self.edit.one().ok_or("Select a layer.")?;
                self.edit.art.objects[j].name = v.into()
            }
            7 => {
                let mut t = render::lettering(v, FONTS[self.font], self.size as f32, self.bold)?;
                t.style = self.paint;
                if t.style.fill.is_none() && t.style.stroke.is_none() {
                    t.style.fill = Some(0)
                }
                let b = t.bounds();
                let x = self
                    .text_pt
                    .0
                    .min(self.edit.art.w as f32 - b.size().0)
                    .max(0.);
                let y = self
                    .text_pt
                    .1
                    .min(self.edit.art.h as f32 - b.size().1)
                    .max(0.);
                t.shift(Pt(x, y));
                self.insert(t);
                self.tool = Tool::Select;
                self.status = "Type converted to editable outlines.".into()
            }
            8 => self.size = num(4., 1500.)?.round() as i32,
            9 => self.edit.art.w = num(1., 8192.)?.round() as u32,
            10 => self.edit.art.h = num(1., 8192.)?.round() as u32,
            11 => {
                let v = v.trim_start_matches('#');
                if v.len() != 6 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err("Enter six hex digits, such as EA5379.".into());
                }
                self.set_color(self.paint_target, Some(u32::from_str_radix(v, 16).unwrap()));
            }
            _ => (),
        }
        self.changed(old)
    }
    fn insert(&mut self, o: Object) {
        let i = self.edit.art.objects.len();
        self.edit.art.objects.push(o);
        self.edit.select(vec![i])
    }
    fn delete(&mut self) {
        let mut ids = self.edit.sel.clone();
        ids.sort_unstable();
        for &i in ids.iter().rev() {
            self.edit.art.objects.remove(i);
        }
        self.edit.select(vec![])
    }
    fn pick(&self, p: Pt) -> Option<usize> {
        let d = 4. / self.scale();
        self.edit.art.objects.iter().rposition(|o| o.hit(p, d))
    }
    fn node(&mut self) -> Result<(&mut Curve, usize)> {
        let (c, n) = self
            .edit
            .node
            .ok_or("Select an anchor with the Nodes tool.")?;
        let i = self.edit.one().ok_or("Select a path.")?;
        Ok((&mut self.edit.art.objects[i].paths[c], n))
    }

    fn pointer(&mut self, p: Pt, double: bool, shift: bool) -> Result<Option<Mode>> {
        let d = 7. / self.scale();
        match self.tool {
            Tool::Select => {
                if let Some(b) = self.edit.bounds() {
                    let t = Pt(b.mid().0, b.a.1 - 24. / self.scale());
                    if (p - t).len() < d {
                        return Ok(Some(Mode::Turn));
                    }
                    if let Some(i) = b.corners().iter().position(|q| (*q - p).len() < d) {
                        return Ok(Some(Mode::Scale(i)));
                    }
                }
                if let Some(i) = self.pick(p) {
                    if shift || !self.edit.sel.contains(&i) {
                        self.edit.select_group(i, shift);
                        if !self.edit.sel.contains(&i) {
                            return Ok(None);
                        }
                    }
                    self.sync_style();
                    self.reveal();
                    if double && self.edit.art.objects[i].image.is_none() {
                        self.edit.select(vec![i]);
                        self.tool = Tool::Nodes;
                        return Ok(None);
                    }
                    return Ok(Some(Mode::Move));
                }
                self.edit.select(vec![]);
                Ok(Some(Mode::Box))
            }
            Tool::Nodes => {
                if let Some(i) = self.edit.one() {
                    let o = &self.edit.art.objects[i];
                    if o.image.is_none() {
                        if let Some((c, n)) = self.edit.node {
                            let node = o.paths[c].nodes[n];
                            for (k, v) in [(1, node.left), (2, node.right)] {
                                if (v - node.p).len() > d && (v - p).len() < d {
                                    return Ok(Some(Mode::Anchor(c, n, k)));
                                }
                            }
                        }
                        let mut nearest = None;
                        let mut best = d;
                        for (c, curve) in o.paths.iter().enumerate() {
                            if let Some(n) = curve.nodes.iter().position(|n| (n.p - p).len() < d) {
                                self.edit.node = Some((c, n));
                                return Ok(Some(Mode::Anchor(c, n, 0)));
                            }
                            if let Some((seg, t, dist)) = curve.nearest(p, best) {
                                nearest = Some((c, seg, t));
                                best = dist
                            }
                        }
                        if let Some((c, j, t)) = nearest {
                            if double {
                                self.edit.art.objects[i].paths[c].split(j, t);
                                self.edit.node = Some((c, j + 1));
                                return Ok(None);
                            }
                            self.status = "Double-click the edge to insert a point.".into();
                            return Ok(None);
                        }
                    }
                }
                let target = self.pick(p);
                self.edit.select(target.into_iter().collect());
                self.reveal();
                self.sync_style();
                Ok(None)
            }
            Tool::Pen => {
                if self.edit.pen {
                    let i = self.edit.one().unwrap();
                    let c = &mut self.edit.art.objects[i].paths[0];
                    if c.nodes.len() >= 3 && (c.nodes[0].p - p).len() < d {
                        c.closed = true;
                        self.edit.pen = false;
                        self.edit.node = None;
                        self.tool = Tool::Select;
                        return Ok(None);
                    }
                    if double {
                        self.edit.pen = false;
                        self.edit.node = None;
                        self.tool = Tool::Select;
                        return Ok(None);
                    }
                    let last = c.nodes.last().unwrap().p;
                    let p = if shift { snap45(last, p) } else { p };
                    if (p - last).len() < 0.01 {
                        return Ok(None);
                    }
                    c.nodes.push(Node::new(p))
                } else {
                    let mut style = self.paint;
                    if style.stroke.is_none() {
                        style.stroke = style.fill.or(Some(0x141420));
                        style.width = style.width.max(1.);
                        style.fill = None;
                        style.end = None;
                    }
                    self.insert(Object::new("Pen path", polygon([p], false), style));
                    self.edit.pen = true
                }
                let n = self.edit.art.objects[self.edit.one().unwrap()].paths[0]
                    .nodes
                    .len()
                    - 1;
                self.edit.node = Some((0, n));
                Ok(Some(Mode::Anchor(0, n, 3)))
            }
            Tool::Pan => Ok(Some(Mode::Pan)),
            Tool::Zoom => {
                self.zoom_at(self.xy(p), if shift { -1 } else { 1 });
                Ok(None)
            }
            Tool::Text => {
                self.text_pt = p;
                self.field(7);
                Ok(None)
            }
            Tool::Dropper => {
                if let Some(i) = self.pick(p) {
                    let mut source = self.edit.art.objects[i].clone();
                    source.style.alpha = 100;
                    let sample = render::render(
                        &Art {
                            w: 1,
                            h: 1,
                            objects: vec![source],
                        },
                        1,
                        1,
                        1.,
                        Pt(0.5, 0.5) - p,
                        0,
                    )?
                    .pixels[0];
                    if sample >> 24 > 0 {
                        self.set_color(self.paint_target, Some(sample & 0xffffff));
                        self.status = format!("Sampled #{:06X}", sample & 0xffffff)
                    }
                }
                Ok(None)
            }
            t => {
                let mut style = self.paint;
                let line = matches!(t, Tool::Line | Tool::Pencil);
                if line {
                    style.stroke = style.stroke.or(style.fill).or(Some(0x1e1930));
                    style.width = style.width.max(1.);
                    style.fill = None;
                    style.end = None
                } else if style.stroke.is_none() && style.fill.is_none() {
                    style.fill = Some(0xf25875)
                }
                let name = TOOLS.iter().find(|a| a.0 == t).unwrap().1;
                self.insert(Object::new(name, polygon([p], false), style));
                Ok(Some(Mode::Draw(t)))
            }
        }
    }
    fn zoom_at(&mut self, pos: Pt, dir: i32) {
        if dir == 0 {
            self.zoom = 1.;
            self.pan = Pt::default();
            return;
        }
        let old = self.zoom;
        self.zoom = (old * if dir > 0 { 1.25 } else { 0.8 }).clamp(0.1, 32.);
        let c = Pt(
            (self.stage.l + self.stage.r) as f32 / 2.,
            (self.stage.t + self.stage.b) as f32 / 2.,
        );
        self.pan = pos - c - (pos - c - self.pan) * (self.zoom / old);
    }
    pub fn wheel_at(&mut self, x: i32, y: i32, d: i16) {
        if self.stage.has(x, y) {
            let n = self.wheel.ticks(10, d);
            if n != 0 {
                self.zoom_at(Pt(x as f32, y as f32), n.signum() as i32)
            }
        } else {
            self.scroll = (self.scroll - if d > 0 { 1 } else { -1 })
                .clamp(0, (self.edit.art.objects.len() as i32 - self.rows).max(0))
        }
    }
    pub fn motion(&mut self, x: i32, y: i32) {
        let screen = Pt(x as f32, y as f32);
        let mut p = self.page_point(screen);
        let scale = self.scale();
        let fine = key(16);
        let Some(d) = &mut self.drag else { return };
        let a = d.start;
        let delta = p - a;
        if self.snap {
            p = snap_grid(p)
        }
        d.at = p;
        let i = self.edit.one().unwrap_or(0);
        match &mut d.mode {
            Mode::Adjust(j, sl) => {
                let value = sl.update(x, fine);
                let j = *j;
                self.set_value(j, value)
            }
            Mode::Move => {
                let mut v = delta;
                if fine {
                    if v.0.abs() > v.1.abs() {
                        v.1 = 0.
                    } else {
                        v.0 = 0.
                    }
                }
                if self.snap {
                    let start = d.before.bounds().unwrap().a;
                    v = snap_grid(start + v) - start
                }
                for &j in &self.edit.sel {
                    let o = &mut self.edit.art.objects[j];
                    o.clone_from(&d.before.art.objects[j]);
                    o.shift(v)
                }
            }
            Mode::Scale(_) | Mode::Turn => {
                let b = d.before.bounds().unwrap();
                for &j in &self.edit.sel {
                    let o = &mut self.edit.art.objects[j];
                    o.clone_from(&d.before.art.objects[j]);
                    if let Mode::Scale(k) = d.mode {
                        let origin = b.corners()[(k + 2) % 4];
                        let s = a - origin;
                        let r = p - origin;
                        let mut f = Pt(
                            if s.0.abs() > 0.01 { r.0 / s.0 } else { 1. },
                            if s.1.abs() > 0.01 { r.1 / s.1 } else { 1. },
                        );
                        if fine {
                            let u = r.len() / s.len().max(0.01);
                            f = Pt(u, u)
                        }
                        if f.0.abs() > 0.0001 && f.1.abs() > 0.0001 {
                            o.map(|q| origin + (q - origin).scale(f))
                        }
                    } else {
                        let c = b.mid();
                        let u = a - c;
                        let v = p - c;
                        let mut angle = u.cross(v).atan2(u.dot(v));
                        if fine {
                            angle = (angle.to_degrees() / 15.).round().to_radians() * 15.
                        }
                        o.map(|q| c + (q - c).turn(angle))
                    }
                }
            }
            Mode::Pan => {
                self.pan = d.pan + (screen - d.screen);
                return;
            }
            Mode::Box => {
                let b = Bounds::new(a, p);
                self.edit.sel = self
                    .edit
                    .art
                    .objects
                    .iter()
                    .enumerate()
                    .filter_map(|(j, o)| {
                        let r = o.bounds();
                        (o.visible && !o.locked && b.contains(r.a, 0.) && b.contains(r.b, 0.))
                            .then_some(j)
                    })
                    .collect();
                return;
            }
            Mode::Anchor(c, j, k) => {
                let node = &mut self.edit.art.objects[i].paths[*c].nodes[*j];
                match k {
                    0 => {
                        *node = d.before.art.objects[i].paths[*c].nodes[*j];
                        let v = if self.snap {
                            snap_grid(node.p + delta) - node.p
                        } else {
                            delta
                        };
                        node.map(|p| p + v)
                    }
                    3 => {
                        let u = if fine { snap45(node.p, p) } else { p };
                        node.smooth(u - node.p)
                    }
                    _ => {
                        let v = if fine { snap45(node.p, p) } else { p };
                        let center = node.p;
                        let (target, other) = if *k == 1 {
                            (&mut node.left, &mut node.right)
                        } else {
                            (&mut node.right, &mut node.left)
                        };
                        *target = v;
                        if !key(18) && (v - center).len() > 0.01 {
                            *other = center - (v - center).unit() * (*other - center).len()
                        }
                    }
                }
            }
            Mode::Draw(t) => {
                let curve = &mut self.edit.art.objects[i].paths[0];
                if *t == Tool::Pencil {
                    if (curve.nodes.last().unwrap().p - p).len() * scale >= 3.
                        && curve.nodes.len() < 5000
                    {
                        curve.nodes.push(Node::new(p));
                        let len = curve.nodes.len();
                        curve.soften(len - 2);
                        curve.soften(len - 1)
                    }
                } else {
                    if fine && *t != Tool::Line {
                        let v = p - a;
                        let edge = v.0.abs().max(v.1.abs());
                        p = a + Pt(v.0.signum(), v.1.signum()) * edge
                    }
                    let b = Bounds::new(a, p);
                    *curve = match t {
                        Tool::Oval => ellipse(b),
                        Tool::Rect => polygon(b.corners(), true),
                        Tool::Star => star(b, 5, 0.44),
                        _ => polygon([a, if fine { snap45(a, p) } else { p }], false),
                    }
                }
            }
        }
        self.queue()
    }
    pub fn release(&mut self, cancel: bool) {
        let Some(d) = self.drag.take() else { return };
        if cancel
            || matches!(d.mode, Mode::Draw(_))
                && self
                    .edit
                    .bounds()
                    .is_none_or(|b| b.size().len() * self.scale() < 2.)
        {
            self.pan = d.pan;
            self.edit = d.before;
            self.paint = d.style;
            self.refresh();
            return;
        }
        if matches!(d.mode, Mode::Draw(_)) {
            self.tool = Tool::Select
        }
        if let Err(e) = self.changed(d.before) {
            self.status = e
        }
    }
    pub fn shortcut(&self, k: usize, ctrl: bool, shift: bool) -> Option<A> {
        if k == 112 {
            return Some(Help);
        }
        if ctrl {
            return Some(match k {
                78 => New,
                79 => Open,
                73 => Import,
                83 if shift => SaveAs,
                83 => Save,
                69 => Export,
                87 => Home,
                90 if shift => Redo,
                90 => Undo,
                89 => Redo,
                65 => All,
                71 => Group(!shift),
                68 => Duplicate,
                67 => Copy,
                88 => Cut,
                86 => Paste,
                49 => Outline,
                48 => Zoom(0),
                _ => return None,
            });
        }
        let step = if shift { 10 } else { 1 };
        Some(match k {
            27 => Cancel,
            13 => Finish,
            8 | 46 => Remove,
            113 => Field(6),
            37 => Bump(-step, 0),
            39 => Bump(step, 0),
            38 => Bump(0, -step),
            40 => Bump(0, step),
            86 => Use(Tool::Select),
            65 => Use(Tool::Nodes),
            80 => Use(Tool::Pen),
            78 => Use(Tool::Pencil),
            77 => Use(Tool::Rect),
            76 => Use(Tool::Oval),
            83 => Use(Tool::Star),
            220 => Use(Tool::Line),
            84 => Use(Tool::Text),
            73 => Use(Tool::Dropper),
            72 => Use(Tool::Pan),
            90 => Use(Tool::Zoom),
            71 => Grid,
            88 => Swap,
            187 | 107 => Zoom(1),
            189 | 109 => Zoom(-1),
            48 => Zoom(0),
            219 => Raise(-1),
            221 => Raise(1),
            _ => return None,
        })
    }

    pub fn action(&mut self, act: A, x: i32, y: i32, double: bool) -> Result<()> {
        if self.dragging() {
            return Ok(());
        }
        match act {
            Help => {
                message(self.h, HELP, 0x40);
                return Ok(());
            }
            Home | Demo | New => {
                if !self.leave()? {
                    return Ok(());
                }
                self.reset(
                    if act == Demo {
                        art::summit()?
                    } else {
                        Art::new(1200, 800)?
                    },
                    None,
                    act != Demo,
                );
                self.home = act == Home;
                if act == Demo {
                    self.edit.select(vec![5]);
                    self.sync_style();
                    self.reveal()
                }
                return Ok(());
            }
            Open | Recent(_) | Import => {
                let paths = match act {
                    Recent(i) => self.recent.get(i).cloned().into_iter().collect(),
                    Open => io::choose(self.h, false, "vector").into_iter().collect(),
                    _ => files::choose(
                        self.h,
                        "Vector and artwork",
                        "*.svg;*.lyr;*.psd;*.png;*.jpg;*.jpeg;*.bmp;*.tif;*.tiff",
                    ),
                };
                return self.add(paths, if act == Import { Import } else { Open });
            }
            _ if self.home => return Ok(()),
            _ => (),
        }
        let old = self.edit.clone();
        let target = self.edit.one();
        let one = || target.ok_or("Select an unlocked object.");
        let size = self.edit.sel.len();
        let stage = Pt(self.edit.art.w as f32, self.edit.art.h as f32);
        let screen = Pt(x as f32, y as f32);
        let shift = key(16);
        match act {
            Save | SaveAs => {
                self.save(act == SaveAs)?;
                return Ok(());
            }
            Export => {
                let Some(i) = popup(
                    self.h,
                    x,
                    y,
                    &[
                        "PDF   •   vector artwork",
                        "PNG   •   transparent",
                        "PNG   •   2×",
                        "PNG   •   4×",
                        "Photoshop PSD   •   pixel layers",
                        "Canvas LYR   •   pixel layers",
                        "SVG   •   editable copy",
                    ],
                ) else {
                    return Ok(());
                };
                let ext = ["pdf", "png", "png", "png", "psd", "lyr", "svg"][i];
                let Some(p) = io::choose(self.h, true, ext) else {
                    return Ok(());
                };
                if io::extension(&p) != ext {
                    return Err(format!("Choose a .{ext} file."));
                }
                if matches!(ext, "psd" | "lyr") && p.exists() {
                    return Err("Choose a new name to protect the source layers.".into());
                }
                output::save(&self.edit.art, &p, [1, 1, 2, 4, 1, 1, 1][i])?;
                self.status = format!("Exported {}", files::name(&p));
                return Ok(());
            }
            Undo | Redo => {
                let from = if act == Undo {
                    self.past.pop_back()
                } else {
                    self.future.pop()
                };
                if let Some(v) = from {
                    let cur = std::mem::replace(&mut self.edit, v);
                    if act == Undo {
                        self.future.push(cur)
                    } else {
                        self.past.push_back(cur)
                    }
                    self.tool = if self.edit.pen {
                        Tool::Pen
                    } else if self.edit.node.is_some() {
                        Tool::Nodes
                    } else {
                        Tool::Select
                    };
                    self.sync_style();
                    self.reveal();
                    self.refresh()
                }
                return Ok(());
            }
            Stage => {
                let mut p = self.page_point(screen);
                if self.snap
                    && matches!(
                        self.tool,
                        Tool::Pen
                            | Tool::Pencil
                            | Tool::Rect
                            | Tool::Star
                            | Tool::Line
                            | Tool::Oval
                    )
                {
                    p = snap_grid(p)
                }
                let style = self.paint;
                if let Some(mode) = self.pointer(p, double, shift)? {
                    self.drag = Some(Drag {
                        start: p,
                        at: p,
                        screen,
                        mode,
                        before: old,
                        pan: self.pan,
                        style,
                    });
                    self.preview.reset();
                    self.queue();
                    return Ok(());
                }
            }
            Use(t) => {
                if self.tool != t {
                    self.edit.node = None;
                    self.edit.pen = false
                }
                self.tool = t;
                self.status=match t{Tool::Pen=>"Click for corners, drag for curves. Click the first point to close or press Enter to finish.",
 Tool::Nodes=>"Drag points or handles. Double-click an edge to insert. Alt separates handles.",
 Tool::Select=>"Shift-click to select several objects. Drag corners to scale or the round handle to rotate.",
 Tool::Text=>"Click on the page and type. Enter converts your letters to editable outlines.",
 Tool::Zoom=>"Click to zoom in. Shift-click to zoom out. Press 0 to fit.",
 Tool::Dropper=>"Sample an unlocked object to set the active paint.",
 Tool::Pan=>"Drag to pan. Press 0 to fit the artwork.",
 _=>"Drag to draw. Hold Shift to constrain proportions or angles."}.into();
                return Ok(());
            }
            Grid => self.grid = !self.grid,
            Snap => self.snap = !self.snap,
            Outline => self.outline = !self.outline,
            Transparent => self.transparent = !self.transparent,
            Zoom(d) => {
                self.zoom_at(
                    Pt(
                        (self.stage.l + self.stage.r) as f32 / 2.,
                        (self.stage.t + self.stage.b) as f32 / 2.,
                    ),
                    d,
                );
                return Ok(());
            }
            Scroll(d) => {
                self.scroll = (self.scroll + d)
                    .clamp(0, (self.edit.art.objects.len() as i32 - self.rows).max(0));
                return Ok(());
            }
            Cancel | Finish => {
                if self.edit.pen
                    && self
                        .edit
                        .one()
                        .is_some_and(|j| self.edit.art.objects[j].paths[0].nodes.len() == 1)
                {
                    self.delete();
                }
                if !self.edit.pen && act == Cancel {
                    self.edit.select(vec![])
                }
                self.edit.pen = false;
                self.edit.node = None;
                self.tool = Tool::Select
            }
            ClosePath => {
                let j = one()?;
                let o = &mut self.edit.art.objects[j];
                if o.image.is_some() {
                    return Err("Choose a vector path.".into());
                }
                let c = &mut o.paths[self.edit.node.map_or(0, |n| n.0)];
                if c.nodes.len() < 2 {
                    return Err("Add another anchor first.".into());
                }
                c.closed = !c.closed;
                self.edit.pen = false;
                self.edit.node = None;
                self.tool = Tool::Nodes
            }
            NodeKind(smooth) => {
                let (c, n) = self.node()?;
                if smooth {
                    c.soften(n)
                } else {
                    c.nodes[n].corner()
                }
            }
            Remove if self.edit.node.is_some() && matches!(self.tool, Tool::Pen | Tool::Nodes) => {
                let (c, n) = self.node()?;
                c.nodes.remove(n);
                if c.nodes.len() < 2 {
                    let j = one()?;
                    let index = self.edit.node.unwrap().0;
                    self.edit.art.objects[j].paths.remove(index);
                    if self.edit.art.objects[j].paths.is_empty() {
                        self.delete()
                    }
                }
                self.edit.node = None;
                self.edit.pen = false
            }
            Remove => self.delete(),
            Duplicate | Copy | Cut | Paste => {
                let items = if act == Paste {
                    self.clip.clone()
                } else {
                    let mut ids = self.edit.sel.clone();
                    ids.sort_unstable();
                    ids.iter()
                        .map(|&i| self.edit.art.objects[i].clone())
                        .collect::<Vec<_>>()
                };
                if items.is_empty() {
                    return Err("Select artwork and copy it first.".into());
                }
                if matches!(act, Copy | Cut) {
                    self.clip = items;
                    if act == Cut {
                        self.delete()
                    } else {
                        self.status = "Copied objects.".into();
                        return Ok(());
                    }
                } else {
                    let start = self.edit.art.objects.len();
                    let mut items = items;
                    for o in &mut items {
                        o.shift(Pt(14., 14.))
                    }
                    self.edit.art.append(items);
                    self.edit
                        .select((start..self.edit.art.objects.len()).collect());
                    self.tool = Tool::Select
                }
            }
            All => {
                self.edit.select(
                    self.edit
                        .art
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(i, o)| (o.visible && !o.locked).then_some(i))
                        .collect(),
                );
                self.tool = Tool::Select
            }
            Bump(x, y) => {
                let d = Pt(x as f32, y as f32);
                if self.tool == Tool::Nodes && self.edit.node.is_some() {
                    let (c, j) = self.node()?;
                    c.nodes[j].map(|p| p + d)
                } else {
                    self.edit.each(|o| o.shift(d))
                }
            }
            Group(join) => {
                one()?;
                if join {
                    if size < 2 {
                        return Err("Select at least two objects to group.".into());
                    }
                    let mut sel = self.edit.sel.clone();
                    sel.sort_unstable();
                    let end = sel[size - 1] + 1;
                    let mut group = vec![];
                    for &i in sel.iter().rev() {
                        let mut o = self.edit.art.objects.remove(i);
                        o.group = u32::MAX;
                        group.push(o)
                    }
                    self.edit
                        .art
                        .objects
                        .splice(end - size..end - size, group.into_iter().rev());
                    self.edit.select((end - size..end).collect())
                } else {
                    let ids: Vec<_> = self
                        .edit
                        .sel
                        .iter()
                        .map(|&i| self.edit.art.objects[i].group)
                        .filter(|&n| n != 0)
                        .collect();
                    for o in &mut self.edit.art.objects {
                        if ids.contains(&o.group) {
                            o.group = 0
                        }
                    }
                }
                self.tool = Tool::Select;
            }
            Merge(i) => {
                if size != 2 {
                    return Err("Shift-click two closed shapes first.".into());
                }
                let a = self.edit.sel[0].min(self.edit.sel[1]);
                let b = self.edit.sel[0].max(self.edit.sel[1]);
                let v = &mut self.edit.art.objects;
                let out = combine(
                    &v[a],
                    &v[b],
                    [
                        Operation::Union,
                        Operation::Subtract,
                        Operation::Intersect,
                        Operation::Exclude,
                    ][i],
                )?;
                v.remove(b);
                v[a] = out;
                self.edit.select(vec![a]);
                self.tool = Tool::Select;
                self.status = "Combined outlines. Undo restores the original curves.".into()
            }
            Align(i) => {
                let b = if size > 1 {
                    self.edit.bounds().unwrap()
                } else {
                    Bounds::new(Pt::default(), stage)
                };
                one()?;
                self.edit.each(|o| {
                    let r = o.bounds();
                    o.shift(match i {
                        0 => Pt(b.a.0 - r.a.0, 0.),
                        1 => Pt(b.mid().0 - r.mid().0, 0.),
                        2 => Pt(b.b.0 - r.b.0, 0.),
                        3 => Pt(0., b.a.1 - r.a.1),
                        4 => Pt(0., b.mid().1 - r.mid().1),
                        _ => Pt(0., b.b.1 - r.b.1),
                    })
                })
            }
            Flip(_) | Rotate => {
                let c = self.edit.bounds().ok_or("Select artwork.")?.mid();
                self.edit.each(|o| {
                    o.map(|p| {
                        c + match act {
                            Flip(true) => (p - c).scale(Pt(-1., 1.)),
                            Flip(false) => (p - c).scale(Pt(1., -1.)),
                            _ => (p - c).turn(std::f32::consts::FRAC_PI_2),
                        }
                    })
                })
            }
            Layer(i) => {
                if self.edit.art.objects[i].locked {
                    return Err("Unlock this layer first.".into());
                }
                if shift {
                    if self.edit.sel.contains(&i) {
                        self.edit.sel.retain(|&j| j != i)
                    } else {
                        self.edit.sel.push(i)
                    }
                    self.edit.node = None;
                    self.edit.pen = false
                } else {
                    self.edit.select(vec![i])
                }
                self.tool = Tool::Select;
                self.sync_style();
                if double {
                    self.field(6)
                }
                return Ok(());
            }
            Lock(i) | Eye(i) => {
                let o = &mut self.edit.art.objects[i];
                if act == Lock(i) {
                    o.locked = !o.locked
                } else {
                    o.visible = !o.visible
                }
                if self.edit.sel.contains(&i) {
                    self.edit.select(vec![])
                }
            }
            Raise(by) => {
                one()?;
                let mut ids = self.edit.sel.clone();
                ids.sort_unstable();
                if by > 0 {
                    ids.reverse()
                }
                for i in ids {
                    let j =
                        (i as i32 + by).clamp(0, self.edit.art.objects.len() as i32 - 1) as usize;
                    if !self.edit.sel.contains(&j) {
                        self.edit.art.objects.swap(i, j);
                        if let Some(k) = self.edit.sel.iter_mut().find(|n| **n == i) {
                            *k = j
                        }
                    }
                }
                self.edit.node = None;
                self.edit.pen = false;
            }
            Field(i) => {
                if i == 7 {
                    self.text_pt = stage * 0.3
                }
                self.field(i);
                return Ok(());
            }
            Slider(i) => {
                if double {
                    self.set_value(i, if i == 0 { 10 } else { 100 })
                } else if let Some(sl) = self.slider(i) {
                    self.drag = Some(Drag {
                        mode: Mode::Adjust(i, sl),
                        start: screen,
                        at: screen,
                        screen,
                        before: old,
                        pan: self.pan,
                        style: self.paint,
                    });
                    self.preview.reset();
                    self.motion(x, y);
                    return Ok(());
                }
            }
            Target(i) => {
                self.paint_target = i;
                self.status = "Pick a swatch, or click the color chip for a custom color.".into();
                return Ok(());
            }
            Color(i) => {
                self.paint_target = i;
                let style = self.style();
                let prev = [style.fill, style.stroke, style.end][i].unwrap_or(0xffffff);
                if let Some(c) = io::color(self.h, prev, &mut self.palette) {
                    self.set_color(i, Some(c & 0xffffff))
                }
            }
            Clear(i) => self.set_color(i, None),
            Swatch(i) => self.set_color(self.paint_target, Some(COLORS[i])),
            Swap => self.paint_edit(|s| {
                std::mem::swap(&mut s.fill, &mut s.stroke);
                s.end = None
            }),
            Face => {
                if let Some(i) = popup(self.h, x, y, &FONTS) {
                    self.font = i
                }
            }
            Bold => self.bold = !self.bold,
            Page => {
                if let Some(i) = popup(
                    self.h,
                    x,
                    y,
                    &[
                        "Illustration   1200 × 800",
                        "Icon   512 × 512",
                        "Square   1080 × 1080",
                        "Poster   1080 × 1350",
                        "HD   1920 × 1080",
                        "Portrait   1080 × 1920",
                    ],
                ) {
                    let (w, h) = [
                        (1200, 800),
                        (512, 512),
                        (1080, 1080),
                        (1080, 1350),
                        (1920, 1080),
                        (1080, 1920),
                    ][i];
                    self.edit.art.w = w;
                    self.edit.art.h = h;
                    self.zoom = 1.;
                    self.pan = Pt::default()
                }
            }
            _ => (),
        }
        self.changed(old)
    }
}
const HELP:&str="RenART Vector    /    0.10.0\n\nCtrl+N   New     Ctrl+O   Open     Ctrl+I   Place     Ctrl+W   Home\nCtrl+S   Save SVG     Ctrl+Shift+S   Save as     Ctrl+E   Export\nV   Select     A   Nodes     P   Pen     N   Pencil     M   Rectangle     L   Ellipse\nS   Star     T   Outline type     I   Sample     H   Hand     Z   Zoom\nWheel   Zoom at pointer     0   Fit     G   Grid     Ctrl+1   Outlines\nArrow keys   Move 1 px     Shift + arrow   Move 10 px     [ ]   Stack order\nCtrl+A   Select all     Ctrl+D   Duplicate     Ctrl+C / X / V   Copy, cut, paste\nCtrl+Z / Y   Undo / redo     Esc   Cancel drag     F2   Rename\n\nPen • Click to draw a corner, drag to create handles, click the first point to close.\nNodes • Double-click an edge to add a point. Alt-drag separates handles.\nSelect • Shift-click for multiple objects. Drag a box around objects to select them.\nShift constrains shapes, lines and transforms. Snap uses a 10 px grid.\nDouble-click a slider to reset, Shift-drag to fine-tune, Ctrl+wheel to nudge.";
