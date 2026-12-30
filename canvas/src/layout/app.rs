use crate::{
    controls::{Slide, Wheel},
    files, io, output,
    typeset::Metrics,
    win::*,
};
use renart_core::{layout::*, Image, Result};
use std::{
    collections::{HashSet, VecDeque},
    path::PathBuf,
    sync::Arc,
    thread,
};
mod gestures;
#[cfg(test)]
mod tests;
mod ui;
use A::*;
pub fn message(h: H, s: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(h, wide(s).as_ptr(), wide("RenART Layout").as_ptr(), flags) }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum A {
    New,
    Blank(usize),
    Home,
    Demo,
    Open,
    Import,
    Recent(usize),
    Save,
    SaveAs,
    Export,
    Undo,
    Redo,
    Help,
    Page(usize),
    Next(bool),
    AddPage,
    CopyPage,
    DeletePage,
    Order(bool),
    Tab(bool),
    Tool(usize),
    Stage,
    Fit,
    Zoom(i32),
    Guides,
    Snap,
    Proof,
    EditText,
    Link,
    Continue,
    Separate,
    Font,
    Bold,
    Align(u8),
    StyleSet,
    Fill,
    Replace,
    Ink,
    Swatch(u32),
    Lock,
    Slider(usize),
    Value(usize),
    Duplicate,
    Remove,
    Stack(bool),
    Move(i32, i32),
    Numbering,
    Preflight,
    List,
    Cancel,
    Center,
    Copy,
    Paste,
}
#[derive(Clone)]
struct State {
    b: Book,
    p: usize,
    sel: Option<usize>,
    rev: u64,
}
impl State {
    fn frame(&self) -> Option<&Frame> {
        self.b.pages[self.p].get(self.sel?)
    }
    fn current(&mut self) -> Result<&mut Frame> {
        self.b.pages[self.p]
            .get_mut(self.sel.ok_or("Select a frame.")?)
            .ok_or_else(|| BAD.into())
    }
    fn style(&mut self) -> Result<&mut Style> {
        match &mut self.current()?.content {
            Content::Text { style, .. } => Ok(style),
            _ => Err("Select a text frame.".into()),
        }
    }
    fn select(&mut self, p: usize, i: Option<usize>) {
        self.p = p;
        self.sel = i
    }
}
struct Drag {
    before: State,
    kind: Kind,
    x: i32,
    y: i32,
}
enum Kind {
    Slide(usize, Slide),
    Pan([f32; 2]),
    Move,
    Resize(u8),
    Draw,
}
pub struct App {
    h: H,
    pub splash: bool,
    home: bool,
    pub field: Option<(usize, R, String)>,
    st: State,
    path: Option<PathBuf>,
    title: String,
    recents: Vec<PathBuf>,
    art: Image,
    history: VecDeque<State>,
    redo: Vec<State>,
    serial: u64,
    saved: u64,
    status: String,
    hits: Vec<(R, A)>,
    hot: Option<A>,
    stage: R,
    list: R,
    page: R,
    top: usize,
    rows: usize,
    guides: bool,
    snap: bool,
    proof: bool,
    doc: bool,
    tool: usize,
    thread: Option<(u32, Style, u32)>,
    drag: Option<Drag>,
    wheel: Wheel<usize>,
    z: f32,
    mag: f32,
    pan: [f32; 2],
    palette: [u32; 16],
    metrics: Metrics,
    flow: Flow,
    dirty: bool,
    thumbs: Vec<Option<Image>>,
    preview: Option<Image>,
    last_size: (i32, i32),
    export: Option<thread::JoinHandle<Result<String>>>,
    clip: Option<(Frame, Option<Arc<str>>)>,
}
fn state(b: Book) -> State {
    State {
        b,
        p: 0,
        sel: None,
        rev: 0,
    }
}
impl App {
    pub fn new(h: H) -> Result<Self> {
        Ok(Self {
            h,
            splash: true,
            home: true,
            field: None,
            st: state(Book::new(612., 792.)),
            path: None,
            title: "Untitled".into(),
            recents: files::recent("Layout", "rlayout"),
            art: output::art()?,
            history: VecDeque::new(),
            redo: vec![],
            serial: 0,
            saved: 0,
            status: String::new(),
            hits: vec![],
            hot: None,
            stage: R::default(),
            list: R::default(),
            page: R::default(),
            top: 0,
            rows: 3,
            guides: true,
            snap: true,
            proof: false,
            doc: true,
            tool: 0,
            thread: None,
            drag: None,
            wheel: Wheel::default(),
            z: 1.,
            mag: 1.,
            pan: [0.; 2],
            palette: [0; 16],
            metrics: Metrics::new()?,
            flow: Flow::default(),
            dirty: true,
            thumbs: vec![],
            preview: None,
            last_size: (0, 0),
            export: None,
            clip: None,
        })
    }
    fn reset(&mut self, b: Book, title: &str, path: Option<PathBuf>) {
        self.st = state(b);
        self.title = title.into();
        self.path = path;
        self.home = false;
        self.splash = false;
        self.history.clear();
        self.redo.clear();
        self.saved = 0;
        self.tool = 0;
        self.thread = None;
        self.proof = false;
        self.guides = true;
        self.doc = true;
        self.top = 0;
        self.fit();
        self.invalidate();
        self.status="T  Text frame     /     R  Rectangle     /     Ctrl+I  Place     /     Double-click text to edit".into()
    }
    fn invalidate(&mut self) {
        self.dirty = true;
        self.preview = None;
        if self.drag.is_none() {
            self.thumbs.clear()
        }
    }
    fn reflow(&mut self) {
        if self.dirty {
            self.flow = self.metrics.flow(&self.st.b);
            self.dirty = false
        }
    }
    fn fit(&mut self) {
        self.mag = 1.;
        self.pan = [0.; 2];
        self.preview = None
    }
    fn reveal(&mut self) {
        self.top = self
            .top
            .min(self.st.p)
            .max((self.st.p + 1).saturating_sub(self.rows))
            .min(self.st.b.pages.len().saturating_sub(self.rows));
        self.doc = self.st.sel.is_none();
        self.preview = None;
    }
    fn jump(&mut self, p: usize) {
        if p >= self.st.b.pages.len() {
            return;
        }
        self.st.select(p, None);
        self.pan = [0.; 2];
        self.reveal()
    }
    fn finish(&mut self, old: State) -> Result<()> {
        self.st.b.prune();
        self.invalidate();
        if let Err(e) = self.st.b.validate() {
            self.st = old;
            return Err(e);
        }
        if self.st.b == old.b {
            return Ok(());
        }
        self.serial += 1;
        self.st.rev = self.serial;
        self.redo.clear();
        self.history.push_back(old);
        let mut seen = HashSet::new();
        let mut strings = HashSet::new();
        let mut bytes = 0;
        let mut keep = 0;
        for st in self.history.iter().rev().take(50) {
            for f in st.b.items() {
                if let Content::Photo { image, .. } = &f.content {
                    if seen.insert(Arc::as_ptr(&image.pixels)) {
                        bytes += image.bytes()
                    }
                }
            }
            for s in st.b.stories.values() {
                if strings.insert(Arc::as_ptr(s)) {
                    bytes += s.len()
                }
            }
            if bytes > 192 << 20 {
                break;
            }
            keep += 1;
        }
        self.history.drain(..self.history.len() - keep);
        Ok(())
    }
    fn change(&mut self, apply: impl FnOnce(&mut State) -> Result<()>) -> Result<()> {
        let before = self.st.clone();
        if let Err(e) = apply(&mut self.st) {
            self.st = before;
            return Err(e);
        }
        self.finish(before)
    }
    fn save(&mut self, copy: bool) -> Result<bool> {
        let Some(path) = self
            .path
            .clone()
            .filter(|_| !copy)
            .or_else(|| io::choose(self.h, true, "rlayout"))
        else {
            return Ok(false);
        };
        if io::extension(&path) != "rlayout" {
            return Err("Choose an .rlayout filename.".into());
        }
        output::save(&self.st.b, &path, self.st.p, output::Pdf::Trim)?;
        self.saved = self.st.rev;
        self.title = files::name(&path);
        files::remember("Layout", &mut self.recents, &path);
        self.path = Some(path);
        self.status = "Saved publication with embedded artwork.".into();
        Ok(true)
    }
    pub fn leave(&mut self) -> Result<bool> {
        if self.export.is_some() {
            return Err("Please wait for the export to finish.".into());
        }
        if self.home || self.st.rev == self.saved {
            return Ok(true);
        }
        match message(self.h, "Save this publication before leaving?", 0x23) {
            6 => self.save(false),
            7 => Ok(true),
            _ => Ok(false),
        }
    }
    pub fn status_error(&mut self, e: &str) {
        self.status = e.into()
    }
    pub fn tick(&mut self) -> Result<bool> {
        if self.export.as_ref().is_some_and(|j| j.is_finished()) {
            self.status = self
                .export
                .take()
                .unwrap()
                .join()
                .map_err(|_| "The export worker stopped.")??;
            return Ok(true);
        }
        Ok(false)
    }
    pub fn add(&mut self, paths: Vec<PathBuf>, action: A) -> Result<()> {
        if paths.is_empty() || self.dragging() {
            return Ok(());
        }
        let p = &paths[0];
        let ext = io::extension(p);
        if matches!(ext.as_str(), "rlayout" | "idml") {
            if paths.len() > 1 {
                return Err("Open one publication at a time.".into());
            }
            let b = output::open(p)?;
            if !self.leave()? {
                return Ok(());
            }
            let native = ext == "rlayout";
            self.reset(b, &files::name(p), native.then(|| p.clone()));
            if native {
                files::remember("Layout", &mut self.recents, p)
            } else {
                self.saved = u64::MAX;
                self.status =
                    "IDML text import. Review the pages before saving a new project.".into();
                message(self.h,"Imported page geometry and plain text frames. Linked graphics, parent pages, rich styles and complex objects are omitted. Check reading order before saving as RLAYOUT.",0x40);
            }
            return Ok(());
        }
        if paths.len() > 48 {
            return Err("Place up to 48 items at a time.".into());
        }
        let mut inputs = vec![];
        let mut memory = 0;
        for p in &paths {
            if io::extension(p) == "txt" {
                inputs.push(Ok(files::read_text(p, 32760)?))
            } else {
                let im = output::image(p)?;
                memory += im.bytes();
                if memory > 96 << 20 {
                    return Err(LIMIT.into());
                }
                inputs.push(Err(im))
            }
        }
        if self.home {
            self.reset(Book::new(612., 792.), "Untitled", None)
        }
        self.change(|s| {
            for (j, item) in inputs.into_iter().enumerate() {
                let m = s.b.margin;
                let w = s.b.w - 2. * m;
                let y = m + 12. * j as f32;
                let i = match item {
                    Ok(txt) => s.b.text(
                        s.p,
                        bounds(m, y, w, s.b.h - 2. * m),
                        BLACK,
                        Style::default(),
                        &txt,
                    ),
                    Err(im) => {
                        if action == Replace {
                            let f = s.current()?;
                            if f.locked {
                                return Err("Unlock the picture first.".into());
                            }
                            if let Content::Photo { image, .. } = &mut f.content {
                                *image = im;
                                continue;
                            }
                        }
                        let scale = (w / im.w as f32).min((s.b.h - 2. * m) / im.h as f32);
                        let r = bounds(
                            m,
                            y,
                            (im.w as f32 * scale).max(1.),
                            (im.h as f32 * scale).max(1.),
                        );
                        s.b.add(
                            s.p,
                            r,
                            0,
                            Content::Photo {
                                image: im,
                                fill: true,
                                pan: [50., 50.],
                            },
                        )
                    }
                };
                s.sel = Some(i);
            }
            Ok(())
        })?;
        self.reveal();
        self.tool = 0;
        self.thread = None;
        self.proof = false;
        Ok(())
    }
    fn edit_story(&mut self) -> Result<()> {
        let id = self.unlocked()?.story().ok_or("Select a text frame.")?;
        let r = self.stage.inset(24);
        self.field = Some((usize::MAX, r, self.st.b.stories[&id].to_string()));
        self.status="Editing story     /     Ctrl+Enter to apply     /     Esc to cancel     /     Enter for a new paragraph".into();
        Ok(())
    }
    fn unlocked(&self) -> Result<&Frame> {
        let f = self.st.frame().ok_or("Select a frame first.")?;
        if f.locked {
            return Err("Unlock this frame first.".into());
        }
        Ok(f)
    }
    pub fn shortcut(&self, k: usize, ctrl: bool, shift: bool) -> Option<A> {
        if self.home {
            return match (ctrl, k) {
                (true, 78) => Some(New),
                (true, 79) => Some(Open),
                _ => None,
            };
        }
        if ctrl {
            return Some(match k {
                78 => New,
                79 => Open,
                83 if shift => SaveAs,
                83 => Save,
                69 => Export,
                73 => Import,
                90 if shift => Redo,
                90 => Undo,
                89 => Redo,
                68 => Duplicate,
                67 => Copy,
                86 => Paste,
                48 => Fit,
                187 => Zoom(1),
                189 => Zoom(-1),
                _ => return None,
            });
        }
        let d = if shift { 10 } else { 1 };
        Some(match k {
            27 => Cancel,
            13 => EditText,
            86 => Tool(0),
            84 => Tool(1),
            82 => Tool(2),
            72 => Tool(3),
            87 => Proof,
            46 => Remove,
            33 => Next(false),
            34 => Next(true),
            37 => Move(-d, 0),
            38 => Move(0, -d),
            39 => Move(d, 0),
            40 => Move(0, d),
            _ => return None,
        })
    }
    fn export(&mut self, x: i32, y: i32) -> Result<()> {
        if self.export.is_some() {
            return Err("An export is already running.".into());
        }
        self.reflow();
        let Some(i) = popup(
            self.h,
            x,
            y,
            &[
                "PDF   /   All pages",
                "PDF   /   All pages with bleed",
                "Raster PDF   /   All pages",
                "PNG   /   Current page",
                "JPEG   /   Current page",
                "PSD   /   Current page",
                "Canvas LYR   /   Current page",
            ],
        ) else {
            return Ok(());
        };
        if i <= 2
            && (!self.flow.overflow.is_empty()
                || i != 2 && self.flow.frames.values().any(|r| r.non_latin))
        {
            self.check();
            return Err(
                "Resolve overset text before PDF export. For non-Latin type, use Raster PDF."
                    .into(),
            );
        }
        let ext = ["pdf", "pdf", "pdf", "png", "jpg", "psd", "lyr"][i];
        let Some(p) = io::choose(self.h, true, ext) else {
            return Ok(());
        };
        if io::extension(&p) != ext {
            return Err(format!("Use a .{ext} filename."));
        }
        let mode = match i {
            1 => output::Pdf::Bleed,
            2 => output::Pdf::Raster,
            _ => output::Pdf::Trim,
        };
        let b = self.st.b.clone();
        let page = self.st.p;
        self.status = "Exporting…".into();
        self.export = Some(thread::spawn(move || {
            let _codecs = io::Codecs::start()?;
            output::save(&b, &p, page, mode)?;
            Ok(format!("Exported {}", p.display()))
        }));
        Ok(())
    }
    fn check(&mut self) {
        self.reflow();
        let issues = self.flow.checks(&self.st.b);
        if issues.is_empty() {
            self.status="Preflight complete. No overset text, off-page frames or low-resolution images detected.".into();
            return;
        }
        let here = self.st.frame().map(|f| f.id);
        let n = issues
            .iter()
            .position(|(_, i, _)| Some(*i) == here)
            .map_or(0, |n| (n + 1) % issues.len());
        let (p, id, why) = issues[n];
        self.jump(p);
        self.fit();
        self.proof = false;
        self.st.sel = self.st.b.pages[p].iter().position(|f| f.id == id);
        self.doc = false;
        self.status = format!(
            "Check {} of {}    /    Page {}    /    {why}    /    Click Preflight for next",
            n + 1,
            issues.len(),
            p + 1
        )
    }

    pub fn action(&mut self, a: A, x: i32, y: i32, double: bool) -> Result<()> {
        if self.dragging() {
            return Ok(());
        }
        match a {
            Help => {
                message(self.h,"T draws a text frame. Double-click text to edit the entire story. Ctrl+Enter applies and Esc cancels. R draws a rectangle. Ctrl+I places an image or plain text.\n\nLink frame lets you draw another frame on this page or a later page. Flow + adds one to the next page. Text follows page order, then creation order. Preflight locates overflow and low resolution images.\n\nV selects. H pans. Drag corners to resize. Shift slows sliders. Click a value to type. Ctrl+wheel nudges sliders. W toggles proof. Ctrl+0 fits the page. PgUp and PgDn change page.\n\nCtrl+S saves, Ctrl+E exports. PDF uses Western European text. Raster PDF preserves other scripts as pixels.",0x40);
            }
            New => {
                if let Some(i) = popup(
                    self.h,
                    x,
                    y,
                    &[
                        "A4      210 × 297 mm",
                        "US Letter      8.5 × 11 in",
                        "A5      148 × 210 mm",
                        "Square      10 × 10 in",
                        "Landscape      960 × 540 pt",
                    ],
                ) {
                    return self.action(Blank(i), x, y, false);
                }
            }
            Home | Blank(_) | Demo => {
                if !self.leave()? {
                    return Ok(());
                }
                match a {
                    Demo => {
                        self.reset(output::example()?, "Tideline", None);
                        self.st.sel = Some(2);
                        self.doc = false;
                        self.guides = false;
                    }
                    Blank(i) => {
                        let (_, w, h) = PRESETS[i];
                        self.reset(Book::new(w, h), "Untitled", None)
                    }
                    _ => {
                        self.home = true;
                        self.hits.clear()
                    }
                }
            }
            Open | Import | Replace => {
                if let Some(p) = io::choose(
                    self.h,
                    false,
                    match a {
                        Open => "layout",
                        Replace => "lyr",
                        _ => "place",
                    },
                ) {
                    self.add(vec![p], a)?
                }
            }
            Recent(i) => self.add(vec![self.recents[i].clone()], Open)?,
            Save | SaveAs => {
                self.save(a == SaveAs)?;
            }
            Export => self.export(x, y)?,
            Undo | Redo => {
                if a == Undo {
                    if let Some(old) = self.history.pop_back() {
                        self.redo.push(std::mem::replace(&mut self.st, old))
                    }
                } else if let Some(old) = self.redo.pop() {
                    self.history.push_back(std::mem::replace(&mut self.st, old))
                }
                self.tool = 0;
                self.thread = None;
                self.invalidate();
                self.reveal();
            }
            Fit => self.fit(),
            Zoom(dir) => self.zoom(
                self.stage.l + self.stage.w() / 2,
                self.stage.t + self.stage.h() / 2,
                dir as f32,
            ),
            Snap => self.snap = !self.snap,
            Guides => {
                self.proof = false;
                self.guides = !self.guides
            }
            Proof => {
                self.proof = !self.proof;
                self.tool = 0;
                self.thread = None
            }
            Tab(doc) => self.doc = doc,
            Preflight => self.check(),
            Cancel | Tool(_) => {
                self.tool = if let Tool(i) = a { i } else { 0 };
                self.thread = None;
                self.proof = false;
                if a == Cancel {
                    self.st.sel = None;
                    self.doc = true
                }
                self.status = match self.tool {
                    1 => "Drag a text frame. Double-click to edit the story.",
                    2 => "Drag a rectangle. Choose a fill color in Frame.",
                    3 => "Drag to pan. Press V to return to selection.",
                    _ => "Click to select. Drag a frame or a resize handle.",
                }
                .into();
            }
            Page(p) => self.jump(p),
            Next(forward) => self.jump(if forward {
                self.st.p + 1
            } else {
                self.st.p.saturating_sub(1)
            }),
            AddPage | CopyPage | DeletePage | Order(_) => {
                if a == DeletePage
                    && (self.st.b.pages.len() == 1
                        || message(
                            self.h,
                            "Remove this page and its frames? You can undo this change.",
                            0x24,
                        ) != 6)
                {
                    return Ok(());
                }
                self.change(|s| {
                    let p = s.p;
                    match a {
                        AddPage => {
                            s.b.pages.insert(p + 1, vec![]);
                            s.select(p + 1, None)
                        }
                        CopyPage => {
                            s.b.duplicate_page(p);
                            s.select(p + 1, None)
                        }
                        DeletePage => {
                            s.b.pages.remove(p);
                            s.select(p.min(s.b.pages.len() - 1), None)
                        }
                        Order(fwd) => {
                            let other = if fwd { p + 1 } else { p.saturating_sub(1) };
                            if other < s.b.pages.len() {
                                s.b.pages.swap(p, other);
                                s.p = other
                            }
                        }
                        _ => {}
                    }
                    Ok(())
                })?;
                if a != AddPage {
                    self.thread = None;
                    self.tool = 0
                }
                self.reveal();
                self.fit();
            }
            Stage => self.begin(x, y, double)?,
            Numbering => self.change(|s| {
                s.b.numbers = !s.b.numbers;
                Ok(())
            })?,
            EditText => self.edit_story()?,
            Link | Continue => {
                let f = self.unlocked()?;
                let Content::Text { story, style } = f.content else {
                    return Ok(());
                };
                let ink = f.ink;
                if a == Link {
                    self.thread = Some((story, style, ink));
                    self.tool = 1;
                    self.proof = false;
                    self.status="Linked text    /    Draw another frame here or change pages first    /    Esc cancels".into()
                } else {
                    self.change(|s| {
                        let page =
                            s.b.pages
                                .iter()
                                .rposition(|frames| frames.iter().any(|f| f.story() == Some(story)))
                                .unwrap_or(s.p)
                                + 1;
                        if s.b.pages.get(page).is_none_or(|items| !items.is_empty()) {
                            s.b.pages.insert(page, vec![])
                        }
                        let m = s.b.margin;
                        let i = s.b.add(
                            page,
                            bounds(m, m, s.b.w - 2. * m, s.b.h - 2. * m),
                            ink,
                            Content::Text { story, style },
                        );
                        s.select(page, Some(i));
                        Ok(())
                    })?;
                    self.thread = None;
                    self.tool = 0;
                    self.fit();
                    self.reveal()
                }
            }
            Separate => {
                self.reflow();
                let f = self.unlocked()?;
                let Some(id) = f.story() else { return Ok(()) };
                let index = self.flow.frames[&f.id].start;
                let mut ordered = vec![];
                for page in &self.st.b.pages {
                    let mut ids = page
                        .iter()
                        .filter(|o| o.story() == Some(id))
                        .map(|o| o.id)
                        .collect::<Vec<_>>();
                    ids.sort_unstable();
                    ordered.extend(ids)
                }
                let Some(n) = ordered.iter().position(|&i| i == f.id).filter(|&n| n > 0) else {
                    return Err("Choose a continuation frame to split the story.".into());
                };
                self.change(|s| {
                    let key = s.b.next();
                    let old = s.b.stories[&id].clone();
                    s.b.stories.insert(id, old[..index].into());
                    s.b.stories.insert(key, old[index..].into());
                    for o in s.b.pages.iter_mut().flatten() {
                        if ordered[n..].contains(&o.id) {
                            if let Content::Text { story, .. } = &mut o.content {
                                *story = key
                            }
                        }
                    }
                    Ok(())
                })?;
            }
            Copy => {
                if let Some(f) = self.st.frame() {
                    self.clip = Some((
                        f.clone(),
                        f.story().map(|id| self.st.b.stories[&id].clone()),
                    ));
                    self.status = "Frame copied.".into()
                }
            }
            Paste => {
                if let Some((mut f, text)) = self.clip.clone() {
                    self.change(|s| {
                        f.id = s.b.next();
                        f.locked = false;
                        f.rect.x = (f.rect.x + 12.).min(s.b.w - 12.);
                        f.rect.y = (f.rect.y + 12.).min(s.b.h - 12.);
                        if let (Some(body), Content::Text { story, .. }) = (text, &mut f.content) {
                            s.b.stories.insert(f.id, body);
                            *story = f.id
                        }
                        s.sel = Some(s.b.pages[s.p].len());
                        s.b.pages[s.p].push(f);
                        Ok(())
                    })?;
                    self.reveal()
                }
            }
            List => {
                let mut labels = vec![];
                for (i, f) in self.st.b.pages[self.st.p].iter().enumerate().rev() {
                    let t = f
                        .story()
                        .map(|id| {
                            self.st.b.stories[&id]
                                .chars()
                                .take(24)
                                .collect::<String>()
                                .replace('\n', " ")
                        })
                        .unwrap_or_default();
                    labels.push(format!(
                        "{}    {}   {}  {}",
                        i + 1,
                        f.label(),
                        t,
                        if f.locked { "  [locked]" } else { "" }
                    ))
                }
                if !labels.is_empty() {
                    if let Some(i) = popup(
                        self.h,
                        x,
                        y,
                        &labels.iter().map(String::as_str).collect::<Vec<_>>(),
                    ) {
                        self.st.sel = Some(labels.len() - 1 - i);
                        self.doc = false;
                        self.proof = false
                    }
                }
            }
            Slider(i) | Value(i) => self.start_slider(a, i, x, double)?,
            Lock => self.change(|s| {
                let f = s.current()?;
                f.locked = !f.locked;
                Ok(())
            })?,
            _ => {
                if self.st.sel.is_none() {
                    return Ok(());
                }
                let f = self.unlocked()?;
                let ink = f.ink;
                let choice = match a {
                    Font => popup(self.h, x, y, &FONTS),
                    StyleSet => popup(
                        self.h,
                        x,
                        y,
                        &[
                            "Display   /   54 pt",
                            "Heading   /   30 pt",
                            "Body   /   12 pt",
                            "Caption   /   9 pt",
                        ],
                    ),
                    Ink => io::color(self.h, ink, &mut self.palette).map(|c| c as usize),
                    _ => Some(0),
                };
                let Some(value) = choice else { return Ok(()) };
                self.change(|s| {
                    let p = s.p;
                    let i = s.sel.unwrap();
                    match a {
                        Ink => s.current()?.ink = value as u32,
                        Swatch(c) => s.current()?.ink = c,
                        Fill => {
                            if let Content::Photo { fill, .. } = &mut s.current()?.content {
                                *fill = !*fill
                            }
                        }
                        Font => s.style()?.face = value as u8,
                        StyleSet => {
                            let t = s.style()?;
                            t.size = [54., 30., 12., 9.][value];
                            t.leading = [110., 115., 138., 120.][value];
                            t.face = [1, 0, 1, 0][value];
                            t.bold = value == 1
                        }
                        Bold => {
                            let t = s.style()?;
                            t.bold = !t.bold
                        }
                        Align(i) => s.style()?.align = i,
                        Move(dx, dy) => {
                            let r = &mut s.current()?.rect;
                            r.x += dx as f32;
                            r.y += dy as f32
                        }
                        Center => {
                            let (w, h) = (s.b.w, s.b.h);
                            let r = &mut s.current()?.rect;
                            r.x = (w - r.w) / 2.;
                            r.y = (h - r.h) / 2.
                        }
                        Stack(up) => {
                            let items = &mut s.b.pages[p];
                            let j = if up {
                                (i + 1).min(items.len() - 1)
                            } else {
                                i.saturating_sub(1)
                            };
                            items.swap(i, j);
                            s.sel = Some(j)
                        }
                        Remove => {
                            s.b.pages[p].remove(i);
                            s.sel = None;
                        }
                        Duplicate => s.sel = Some(s.b.duplicate(p, i)),
                        _ => {}
                    }
                    Ok(())
                })?;
                self.reveal()
            }
        }
        Ok(())
    }
}
