use crate::{
    art,
    controls::{Preview, Slide, Wheel},
    files, io,
    output::{self, Job},
    win::*,
};
use renart_core::{
    motion::{Key, Motion, EASES, LIMITS, REST},
    Content, Image, Layer, Result,
};
use std::{
    collections::{HashSet, VecDeque},
    path::PathBuf,
    sync::{atomic::Ordering, mpsc, Arc},
    thread,
    time::Instant,
};
use A::*;
#[path = "example.rs"]
mod example;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
#[path = "ui.rs"]
mod ui;
pub fn message(h: H, s: &str, f: u32) -> i32 {
    unsafe { MessageBoxW(h, wide(s).as_ptr(), wide("RenART Animation").as_ptr(), f) }
}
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
    Play,
    Step(i32),
    Jump(i32),
    Seek,
    Scroll(i32),
    Zoom(i32),
    Loop,
    Onion,
    PathView,
    Handles,
    Scale,
    Rotate,
    Stage,
    Shape(bool),
    Color,
    Duplicate,
    Remove,
    Shift(i32),
    LayerRow(usize),
    Eye(usize),
    Lock(usize),
    Slider(usize),
    Field(usize),
    AddKey,
    DeleteKey,
    CopyKey,
    PasteKey,
    Ease(u8),
    Diamond(usize, usize),
    Reset,
    Format,
}
const NAMES: [&str; 5] = ["Position X", "Position Y", "Scale", "Rotation", "Opacity"];
const TINT: u32 = 0xffffac46;
#[derive(Clone)]
struct Edit {
    a: Motion,
    f: i32,
}
impl Edit {
    fn same(&self, other: &Motion) -> bool {
        let mut a = self.a.clone();
        a.doc.active = other.doc.active;
        a == *other
    }
}
struct Drag {
    before: Edit,
    action: A,
    x: i32,
    y: i32,
    slider: Option<Slide>,
    rotation_delta: f32,
    span: i32,
    origin: i32,
}
struct Exporting {
    job: Arc<Job>,
    rx: mpsc::Receiver<Result<()>>,
    name: String,
}
pub struct App {
    h: H,
    pub splash: bool,
    home: bool,
    logo: Image,
    cover: Image,
    recent: Vec<PathBuf>,
    path: Option<PathBuf>,
    edit: Edit,
    saved: Edit,
    past: VecDeque<Edit>,
    future: Vec<Edit>,
    copy: Option<Key>,
    color: u32,
    palette: [u32; 16],
    start: Option<(Instant, i32)>,
    repeat: bool,
    onion: bool,
    paths: bool,
    handles: bool,
    monitor: Option<Image>,
    preview: Preview<(Motion, i32, u32, u32, bool)>,
    exporting: Option<Exporting>,
    status: String,
    pub over: Option<A>,
    targets: Vec<(R, A)>,
    pub stage: R,
    pub lanes: R,
    scroll: i32,
    rows: i32,
    zoom: i32,
    origin: i32,
    drag: Option<Drag>,
    wheel: Wheel<usize>,
    pub field: Option<(usize, R, String)>,
}
impl App {
    pub fn new(h: H) -> Result<Self> {
        let edit = Edit {
            a: Motion::new(1280, 720)?,
            f: 0,
        };
        Ok(Self {
            h,
            splash: true,
            home: true,
            logo: io::memory_image(include_bytes!("../../../icons/Animation.png"))?,
            cover: art::eclipse()?,
            recent: files::recent("Animation", "ranim"),
            path: None,
            saved: edit.clone(),
            edit,
            past: VecDeque::new(),
            future: vec![],
            copy: None,
            color: TINT,
            palette: [0; 16],
            start: None,
            repeat: true,
            onion: false,
            paths: false,
            handles: true,
            monitor: None,
            preview: Preview::new(h, |(a, f, w, h, onion): (Motion, i32, u32, u32, bool)| {
                a.render(f, w, h, onion).expect("bounded stage")
            })?,
            exporting: None,
            status: "Import artwork, add a shape or create a title.".into(),
            over: None,
            targets: vec![],
            stage: R::default(),
            lanes: R::default(),
            scroll: 0,
            rows: 4,
            zoom: 1,
            origin: 0,
            drag: None,
            wheel: Wheel::default(),
            field: None,
        })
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
            .map(|(_, a)| *a)
    }
    fn dirty(&self) -> bool {
        !self.saved.same(&self.edit.a)
    }
    fn active(&self) -> usize {
        self.edit.a.doc.active
    }
    fn current(&self) -> Result<Key> {
        let a = &self.edit.a;
        if a.doc
            .current()
            .ok_or("Select or add artwork first.")?
            .locked
        {
            return Err("Unlock the layer to edit it.".into());
        }
        Ok(a.key(self.active(), self.edit.f))
    }
    fn span(&self) -> i32 {
        ((self.edit.a.frames - 1) / self.zoom).max(1)
    }
    fn keep(&mut self) {
        let span = self.span();
        self.origin = self.origin.clamp(0, self.edit.a.frames - 1 - span);
        if self.edit.f < self.origin || self.edit.f > self.origin + span {
            self.origin = (self.edit.f - span / 2).clamp(0, self.edit.a.frames - 1 - span)
        }
        let n = self.edit.a.tracks.len() as i32;
        let row = (n - 1 - self.active() as i32).max(0);
        self.scroll = self
            .scroll
            .clamp((row + 1 - self.rows).max(0), row)
            .min((n - self.rows).max(0));
    }
    fn request(&mut self, fast: bool) {
        let a = &self.edit.a;
        if a.tracks.is_empty() {
            self.monitor = None;
            return;
        }
        let size = if fast { 640. } else { 1280. };
        let scale = (size / (a.doc.w.max(a.doc.h) as f32)).min(1.);
        self.preview.submit((
            a.clone(),
            self.edit.f,
            ((a.doc.w as f32 * scale).round() as u32).max(1),
            ((a.doc.h as f32 * scale).round() as u32).max(1),
            self.onion && self.start.is_none(),
        ))
    }
    fn refresh(&mut self) {
        self.edit.f = self.edit.f.clamp(0, self.edit.a.frames - 1);
        self.keep();
        self.preview.reset();
        self.request(false)
    }
    fn changed(&mut self, old: Edit) {
        if !old.same(&self.edit.a) {
            self.past.push_back(old);
            self.future.clear();
            let mut seen = HashSet::new();
            let mut bytes = 0;
            let mut count = |e: &Edit| {
                for l in &e.a.doc.layers {
                    if let Some(img) = l.image() {
                        if seen.insert(Arc::as_ptr(&img.pixels)) {
                            bytes += img.bytes()
                        }
                    }
                }
                bytes +=
                    e.a.tracks
                        .iter()
                        .map(|t| std::mem::size_of_val(t.as_slice()))
                        .sum::<usize>();
                bytes
            };
            count(&self.edit);
            count(&self.saved);
            let n = self
                .past
                .iter()
                .rev()
                .take(100)
                .take_while(|e| {
                    count(e) <= renart_core::HISTORY_BYTES + renart_core::DOCUMENT_BYTES
                })
                .count();
            self.past.drain(..self.past.len() - n);
        }
        self.refresh()
    }
    fn reset(&mut self, a: Motion, path: Option<PathBuf>, saved: bool) {
        self.home = false;
        self.path = path;
        self.edit = Edit { a, f: 0 };
        self.saved = if saved {
            self.edit.clone()
        } else {
            Edit {
                a: Motion::new(self.edit.a.doc.w, self.edit.a.doc.h).unwrap(),
                f: 0,
            }
        };
        self.start = None;
        self.monitor = None;
        self.past.clear();
        self.future.clear();
        self.zoom = 1;
        self.origin = 0;
        self.scroll = 0;
        self.paths = false;
        self.handles = true;
        self.onion = false;
        self.status = "Move the playhead, then drag artwork or a slider to set a key.".into();
        self.refresh()
    }
    pub fn leave(&mut self) -> Result<bool> {
        self.start = None;
        if self.exporting.is_some() {
            self.status = "Cancel export or let it finish before closing.".into();
            return Ok(false);
        }
        if !self.dirty() {
            return Ok(true);
        }
        match message(
            self.h,
            "Save changes to this animation before leaving?",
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
            .or_else(|| io::choose(self.h, true, "ranim"))
        else {
            return Ok(false);
        };
        output::save(&self.edit.a, &p)?;
        files::remember("Animation", &mut self.recent, &p);
        self.path = Some(p);
        self.saved = self.edit.clone();
        self.status = "Saved animation with embedded artwork.".into();
        Ok(true)
    }
    pub fn add(&mut self, paths: Vec<PathBuf>, act: A) -> Result<()> {
        if paths.is_empty() || self.exporting.is_some() || self.dragging() {
            return Ok(());
        }
        self.start = None;
        let project = paths.iter().any(|p| io::extension(p) == "ranim");
        if project && paths.len() != 1 {
            return Err("Open one animation project at a time.".into());
        }
        let replace = project || self.home || act == Open;
        if replace && !self.leave()? {
            return Ok(());
        }
        let mut items = paths.iter();
        let mut a = if replace {
            output::open(items.next().unwrap())?
        } else {
            self.edit.a.clone()
        };
        for p in items {
            let mut source = output::open(p)?;
            let dx = (a.doc.w as i32 - source.doc.w as i32) / 2;
            let dy = (a.doc.h as i32 - source.doc.h as i32) / 2;
            for mut l in source.doc.layers.drain(..) {
                l.x += dx;
                l.y += dy;
                if !matches!(io::extension(p).as_str(), "lyr" | "psd")
                    && (l.w > a.doc.w || l.h > a.doc.h)
                {
                    let scale = (a.doc.w as f32 / l.w as f32).min(a.doc.h as f32 / l.h as f32);
                    l.resize(
                        ((l.w as f32 * scale).round() as u32).max(1),
                        ((l.h as f32 * scale).round() as u32).max(1),
                    );
                    l.x = (a.doc.w as i32 - l.w as i32) / 2;
                    l.y = (a.doc.h as i32 - l.h as i32) / 2
                }
                a.add(l)?
            }
        }
        if replace {
            let p = project.then(|| paths[0].clone());
            if let Some(path) = &p {
                files::remember("Animation", &mut self.recent, path)
            }
            self.reset(a, p, project)
        } else {
            let old = self.edit.clone();
            self.edit.a = a;
            self.changed(old)
        }
        Ok(())
    }
    fn export(&mut self, x: i32, y: i32) -> Result<()> {
        if self.edit.a.tracks.is_empty() {
            return Err("Add artwork first.".into());
        }
        let Some(i) = popup(
            self.h,
            x,
            y,
            &[
                "Animated PNG   •   transparent loop",
                "PNG sequence   •   new folder",
                "MP4   •   black background, FFmpeg",
                "Lottie JSON   •   embedded layers",
                "Current frame   •   PNG",
                "Current layers   •   Photoshop PSD",
                "Current layers   •   OpenRaster",
            ],
        ) else {
            return Ok(());
        };
        let ext = ["apng", "frames", "mp4", "json", "png", "psd", "ora"][i];
        let Some(p) = io::choose(self.h, true, ext) else {
            return Ok(());
        };
        if io::extension(&p) != ext {
            return Err(format!("Choose a .{ext} destination."));
        }
        if matches!(ext, "psd" | "png" | "ora") && p.exists() {
            return Err("Choose a new file to keep your original artwork safe.".into());
        }
        let job = Arc::new(Job::default());
        let (tx, rx) = mpsc::channel();
        let e = self.edit.clone();
        self.exporting = Some(Exporting {
            job: job.clone(),
            rx,
            name: files::name(&p),
        });
        thread::spawn(move || {
            let r = io::Codecs::start().and_then(|_codec| job.run(&e.a, e.f, &p));
            let _ = tx.send(r);
        });
        Ok(())
    }
    pub fn tick(&mut self) -> Result<bool> {
        let mut redraw = false;
        if let Some(e) = &self.exporting {
            match e.rx.try_recv() {
                Ok(r) => {
                    self.status = match &r {
                        Ok(()) => format!("Exported {}", e.name),
                        Err(reason) => reason.clone(),
                    };
                    self.exporting = None;
                    r?;
                    redraw = true
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.exporting = None;
                    self.status = "Export stopped.".into();
                    return Err("Export stopped.".into());
                }
                _ => {
                    let msg = format!(
                        "Exporting {}    •    {} frames    •    Esc to cancel",
                        e.name,
                        e.job.progress.load(Ordering::Relaxed)
                    );
                    redraw = self.status != msg;
                    self.status = msg
                }
            }
        }
        if let Some(im) = self.preview.take() {
            self.monitor = Some(im);
            redraw = true
        }
        if let Some((start, from)) = self.start {
            let f = from + (start.elapsed().as_secs_f64() * self.edit.a.fps as f64) as i32;
            let next = f % self.edit.a.frames;
            if f >= self.edit.a.frames && !self.repeat {
                self.start = None;
                self.edit.f = self.edit.a.frames - 1;
                self.refresh();
                redraw = true
            } else if self.edit.f != next {
                self.edit.f = next;
                self.keep();
                self.request(true);
                redraw = true
            }
        }
        Ok(redraw)
    }

    fn slider(&self, i: usize) -> Option<Slide> {
        let r = self.targets.iter().find(|(_, a)| *a == Slider(i))?.0;
        let v = self.edit.a.key(self.active(), self.edit.f).values[i];
        let (a, b) = LIMITS[i];
        let (min, max) = match i {
            0 | 1 => {
                let range = if i == 0 {
                    self.edit.a.doc.w
                } else {
                    self.edit.a.doc.h
                } as i16;
                (
                    -range.min(-a).max(100).max(v.abs()),
                    range.min(b).max(100).max(v.abs()),
                )
            }
            3 => (-360.min(-a).max(v.abs()), 360.min(b).max(v.abs())),
            _ => (a, b),
        };
        Some(Slide::new(r, v, min, max))
    }
    fn update(&mut self, i: usize, v: i16) -> Result<()> {
        let mut k = self.current()?;
        if k.values[i] != v {
            k.values[i] = v;
            self.edit.a.set(self.active(), k)?
        }
        Ok(())
    }
    pub fn nudge(&mut self, i: usize, d: i16) -> Result<()> {
        if self.home || self.exporting.is_some() || self.dragging() {
            return Ok(());
        }
        self.start = None;
        let v = self.current()?.values[i];
        let old = self.edit.clone();
        let (min, max) = LIMITS[i];
        let ticks = self.wheel.ticks(i, d);
        self.update(i, (v + ticks).clamp(min, max))?;
        self.changed(old);
        Ok(())
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn motion(&mut self, x: i32, y: i32) {
        let Some(d) = &mut self.drag else { return };
        let i = self.edit.a.doc.active;
        let a = &mut self.edit.a;
        let at = |x: i32| {
            d.origin
                + ((x - self.lanes.l) as f64 * d.span as f64 / (self.lanes.w() - 1).max(1) as f64)
                    .round() as i32
        };
        match d.action {
            Seek => self.edit.f = at(x).clamp(0, a.frames - 1),
            Diamond(i, j) => {
                let from = d.before.a.tracks[i][j].frame;
                self.edit.f = a.retime(i, j, from + at(x) - at(d.x))
            }
            Stage | Scale | Rotate | Slider(_) => {
                let mut k = d.before.a.key(i, self.edit.f);
                let old = k;
                if let Slider(n) = d.action {
                    debug_assert_eq!(d.slider.as_ref().unwrap().original, k.values[n]);
                    k.values[n] = d.slider.as_mut().unwrap().update(x, key(16))
                } else if matches!(d.action, Scale | Rotate) {
                    let (cx, cy) = d.before.a.center(i, self.edit.f);
                    let center_x =
                        self.stage.l as f32 + cx * self.stage.w() as f32 / a.doc.w as f32;
                    let center_y =
                        self.stage.t as f32 + cy * self.stage.h() as f32 / a.doc.h as f32;
                    let (dx, dy) = (d.x as f32 - center_x, d.y as f32 - center_y);
                    let (ux, uy) = (x as f32 - center_x, y as f32 - center_y);
                    if d.action == Scale {
                        let factor = ux.hypot(uy) / dx.hypot(dy).max(1.);
                        k.values[2] = (factor * old.values[2] as f32).round().clamp(1., 800.) as i16
                    } else {
                        // Unwrap the signed angle across the half-turn seam. Keep the
                        // unsnapped angle so releasing Shift preserves the drag.
                        if ux.hypot(uy) >= 1. {
                            let angle = (dx * uy - dy * ux).atan2(dx * ux + dy * uy).to_degrees();
                            let turns = ((d.rotation_delta - angle) / 360.).round();
                            d.rotation_delta = angle + 360. * turns;
                        }
                        let mut value = old.values[3] as f32 + d.rotation_delta;
                        if key(16) {
                            value = (value / 15.).round() * 15.
                        }
                        k.values[3] = value.round().clamp(-3600., 3600.) as i16
                    }
                } else {
                    for (j, delta, size, src) in [
                        (0, x - d.x, self.stage.w(), a.doc.w),
                        (1, y - d.y, self.stage.h(), a.doc.h),
                    ] {
                        let n = (delta as f32 * src as f32 / size.max(1) as f32).round() as i32;
                        k.values[j] = (k.values[j] as i32 + n).clamp(-12000, 12000) as i16;
                    }
                }
                if k == old {
                    a.tracks[i].clone_from(&d.before.a.tracks[i])
                } else {
                    a.set(i, k).expect("clamped drag")
                }
            }
            _ => return,
        }
        self.request(true)
    }
    pub fn release(&mut self, cancel: bool) {
        if let Some(d) = self.drag.take() {
            if cancel {
                self.edit = d.before;
                self.refresh()
            } else {
                self.changed(d.before)
            }
        }
    }
    fn place(&mut self, mut l: Layer) -> Result<()> {
        let a = &mut self.edit.a;
        l.x = (a.doc.w as i32 - l.w as i32) / 2;
        l.y = (a.doc.h as i32 - l.h as i32) / 2;
        a.add(l)
    }
    fn field(&mut self, n: usize, value: String) {
        if let Some(&(r, _)) = self.targets.iter().find(|(_, a)| *a == Field(n)) {
            self.field = Some((n, r, value))
        }
    }
    pub fn apply_number(&mut self, n: usize, input: &str) -> Result<()> {
        let old = self.edit.clone();
        let input = input.trim();
        let v = || {
            input
                .parse::<i32>()
                .map_err(|_| "Enter a whole number.".to_string())
        };
        match n {
            0..=4 => {
                let (lo, hi) = LIMITS[n];
                let val = v()?;
                if !(lo as i32..=hi as i32).contains(&val) {
                    return Err(format!("Use a value from {lo} to {hi}."));
                }
                self.update(n, val as i16)?
            }
            5 => self.edit.a.duration(v()?)?,
            6 => {
                let fps = v()?;
                if !(1..=60).contains(&fps) {
                    return Err("Choose 1 to 60 fps.".into());
                }
                self.edit.a.fps = fps
            }
            7 => {
                if input.is_empty() || input.len() > 512 {
                    return Err("Enter a layer name.".into());
                }
                self.edit
                    .a
                    .doc
                    .editable()
                    .ok_or("Select an unlocked layer.")?
                    .name = input.into()
            }
            8 => {
                let l =
                    example::text(input, (self.edit.a.doc.h / 7).clamp(14, 300), self.color, 2)?;
                self.place(l)?
            }
            9 => self.edit.f = v()?.clamp(0, self.edit.a.frames - 1),
            _ => return Err("Unknown property.".into()),
        }
        self.changed(old);
        Ok(())
    }
    pub fn shortcut(&self, k: usize, ctrl: bool, shift: bool) -> Option<A> {
        if k == 27 {
            return Some(Cancel);
        }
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
                90 if shift => Redo,
                90 => Undo,
                89 => Redo,
                68 => Duplicate,
                67 => CopyKey,
                86 => PasteKey,
                87 => Home,
                46 => Remove,
                _ => return None,
            });
        }
        if self.home {
            return None;
        }
        Some(match k {
            32 => Play,
            37 => Step(if shift { -10 } else { -1 }),
            39 => Step(if shift { 10 } else { 1 }),
            38 => Jump(-1),
            40 => Jump(1),
            36 => Step(-4000),
            35 => Step(4000),
            75 => AddKey,
            46 | 8 => DeleteKey,
            79 => Onion,
            80 => PathView,
            72 => Handles,
            84 => Field(8),
            113 => Field(7),
            187 => Zoom(1),
            189 => Zoom(-1),
            48 => Zoom(0),
            _ => return None,
        })
    }
    pub fn action(&mut self, act: A, x: i32, y: i32, double: bool) -> Result<()> {
        if let Some(e) = &self.exporting {
            if act == Cancel {
                e.job.cancel.store(true, Ordering::Relaxed)
            }
            return Ok(());
        }
        if self.dragging() {
            return Ok(());
        }
        if self.start.take().is_some() {
            self.refresh();
            if act == Play {
                return Ok(());
            }
        }
        let i = self.active();
        let f = self.edit.f;
        let old = self.edit.clone();
        let count = self.edit.a.tracks.len();
        match act {
            Help => {
                message(self.h, HELP, 0x40);
                return Ok(());
            }
            Home | New | Demo => {
                if !self.leave()? {
                    return Ok(());
                }
                self.reset(
                    if act == Demo {
                        example::orbit()?
                    } else {
                        Motion::new(1280, 720)?
                    },
                    None,
                    act != Demo,
                );
                self.home = act == Home;
                return Ok(());
            }
            Open | Recent(_) | Import => {
                let paths = match act {
                    Recent(n) => self.recent.get(n).cloned().into_iter().collect(),
                    Open => io::choose(self.h, false, "ranim").into_iter().collect(),
                    _ => files::choose(
                        self.h,
                        "Layered artwork or images",
                        "*.lyr;*.psd;*.png;*.jpg;*.jpeg;*.bmp;*.tif;*.tiff",
                    ),
                };
                return self.add(paths, act);
            }
            _ if self.home => return Ok(()),
            Cancel => return Ok(()),
            Save | SaveAs => return self.save(act == SaveAs).map(|_| ()),
            Export => return self.export(x, y),
            Undo | Redo => {
                if act == Undo {
                    if let Some(e) = self.past.pop_back() {
                        self.future.push(old);
                        self.edit = e
                    }
                } else if let Some(e) = self.future.pop() {
                    self.past.push_back(old);
                    self.edit = e
                }
                self.refresh();
                return Ok(());
            }
            Format => {
                let Some(m) = popup(
                    self.h,
                    x,
                    y,
                    &[
                        "HD  •  1280 × 720",
                        "Full HD  •  1920 × 1080",
                        "Vertical  •  1080 × 1920",
                        "Square  •  1080 × 1080",
                        "4K  •  3840 × 2160",
                    ],
                ) else {
                    return Ok(());
                };
                let (w, h) = [
                    (1280, 720),
                    (1920, 1080),
                    (1080, 1920),
                    (1080, 1080),
                    (3840, 2160),
                ][m];
                let doc = &mut self.edit.a.doc;
                for l in &mut doc.layers {
                    l.x += (w - doc.w as i32) / 2;
                    l.y += (h - doc.h as i32) / 2
                }
                doc.w = w as u32;
                doc.h = h as u32;
                self.monitor = None
            }
            Scroll(n) => {
                self.scroll = (self.scroll + n).clamp(0, (count as i32 - self.rows).max(0));
                return Ok(());
            }
            Zoom(n) => {
                self.zoom = match n {
                    -1 => (self.zoom / 2).max(1),
                    0 => 1,
                    _ => (self.zoom * 2).min((self.edit.a.frames / 6).max(1)),
                };
                self.origin = (f - self.span() / 2).clamp(0, self.edit.a.frames - 1 - self.span());
                return Ok(());
            }
            Loop => {
                self.repeat = !self.repeat;
                return Ok(());
            }
            Onion => self.onion = !self.onion,
            PathView => self.paths = !self.paths,
            Handles => self.handles = !self.handles,
            Step(n) => self.edit.f = (f + n).clamp(0, self.edit.a.frames - 1),
            Jump(dir) => {
                if let Some(t) = self.edit.a.tracks.get(i) {
                    self.edit.f = if dir < 0 {
                        t.iter().rev().find(|k| k.frame < f).map_or(0, |k| k.frame)
                    } else {
                        t.iter()
                            .find(|k| k.frame > f)
                            .map_or(self.edit.a.frames - 1, |k| k.frame)
                    }
                }
            }
            Play => {
                if count == 0 {
                    return Ok(());
                }
                if f + 1 == self.edit.a.frames {
                    self.edit.f = 0
                }
                self.start = Some((Instant::now(), self.edit.f));
                self.preview.reset();
                self.request(true);
                return Ok(());
            }
            LayerRow(j) => {
                self.edit.a.doc.active = j;
                if double {
                    self.field(7, self.edit.a.doc.layers[j].name.clone())
                }
            }
            Eye(j) => {
                let l = &mut self.edit.a.doc.layers[j];
                l.visible = !l.visible;
                self.edit.a.doc.active = j
            }
            Lock(j) => {
                let l = &mut self.edit.a.doc.layers[j];
                l.locked = !l.locked;
                self.edit.a.doc.active = j
            }
            Color => {
                if let Some(c) = io::color(self.h, self.color, &mut self.palette) {
                    self.color = c
                }
                return Ok(());
            }
            Shape(circle) => {
                let d = (self.edit.a.doc.w.min(self.edit.a.doc.h) / 4).max(2);
                let mut im = Image::new(d, d, self.color)?;
                if circle {
                    let r = d as f32 * 0.5;
                    for (j, p) in im.data().iter_mut().enumerate() {
                        let x = (j as u32 % d) as f32 + 0.5 - r;
                        let y = (j as u32 / d) as f32 + 0.5 - r;
                        *p = (*p & 0xffffff)
                            | (((r + 0.5 - x.hypot(y)).clamp(0., 1.) * 255.) as u32) << 24
                    }
                }
                self.place(Layer::new(
                    if circle { "Circle" } else { "Square" },
                    Content::Raster(im),
                ))?
            }
            Duplicate => {
                self.current()?;
                let mut layer = self.edit.a.doc.layers[i].clone();
                if layer.name.len() < 500 {
                    layer.name.push_str(" copy")
                }
                let a = &mut self.edit.a;
                a.add(layer)?;
                a.tracks[count] = a.tracks[i].clone();
            }
            Remove => {
                self.current()?;
                self.edit.a.doc.remove();
                self.edit.a.tracks.remove(i);
            }
            Shift(dir) => {
                self.current()?;
                let a = &mut self.edit.a;
                a.doc.shift(dir);
                a.tracks.swap(i, a.doc.active)
            }
            Field(n) => {
                let v = match n {
                    0..=4 => self.current()?.values[n].to_string(),
                    5 => self.edit.a.frames.to_string(),
                    6 => self.edit.a.fps.to_string(),
                    7 => {
                        self.current()?;
                        self.edit.a.doc.layers[i].name.clone()
                    }
                    8 => "Title".into(),
                    _ => f.to_string(),
                };
                self.field(n, v);
                return Ok(());
            }
            AddKey | PasteKey | Ease(_) | Reset => {
                let mut k = self.current()?;
                match act {
                    PasteKey => {
                        k = self.copy.ok_or("Copy a pose first.")?;
                        k.frame = f
                    }
                    Ease(e) => k.ease = e,
                    Reset => k.values = Key::neutral(self.edit.a.doc.layers[i].opacity).values,
                    _ => (),
                }
                self.edit.a.set(i, k)?;
            }
            CopyKey => {
                self.copy = Some(self.current()?);
                self.status = "Pose copied. Move the playhead and paste with Ctrl+V.".into();
                return Ok(());
            }
            DeleteKey => {
                self.current()?;
                let Some(j) = self.edit.a.index(i, f) else {
                    self.status = "Select a diamond to delete that key.".into();
                    return Ok(());
                };
                if self.edit.a.tracks[i].len() == 1 {
                    self.status =
                        "Keep one base pose per layer. Reset restores the starting transform."
                            .into();
                    return Ok(());
                }
                self.edit.a.tracks[i].remove(j);
            }
            Slider(_) | Stage | Scale | Rotate | Diamond(_, _) | Seek => {
                let mut slider = None;
                match act {
                    Slider(n) => {
                        self.current()?;
                        if double {
                            self.update(
                                n,
                                if n == 4 {
                                    self.edit.a.doc.layers[i].opacity as i16
                                } else {
                                    REST[n]
                                },
                            )?;
                            self.changed(old);
                            return Ok(());
                        }
                        slider = self.slider(n)
                    }
                    Rotate | Scale => {
                        self.current()?;
                    }
                    Stage => {
                        let a = &self.edit.a;
                        let cx = (x - self.stage.l) as f32 * a.doc.w as f32 / self.stage.w() as f32;
                        let cy = (y - self.stage.t) as f32 * a.doc.h as f32 / self.stage.h() as f32;
                        let Some(j) = a.pick(f, cx, cy) else {
                            return Ok(());
                        };
                        self.edit.a.doc.active = j
                    }
                    Diamond(j, n) => {
                        self.edit.a.doc.active = j;
                        self.edit.f = self.edit.a.tracks[j][n].frame;
                        if self.edit.a.doc.layers[j].locked {
                            self.refresh();
                            return Ok(());
                        }
                    }
                    _ => (),
                }
                self.preview.reset();
                self.drag = Some(Drag {
                    before: old,
                    action: act,
                    x,
                    y,
                    slider,
                    rotation_delta: 0.,
                    span: self.span(),
                    origin: self.origin,
                });
                self.motion(x, y);
                return Ok(());
            }
        }
        self.changed(old);
        Ok(())
    }
}
const HELP:&str="RenART Animation   /   0.10.0\n\nCtrl+N   New     Ctrl+O   Open     Ctrl+I   Add artwork     Ctrl+W   Home\nCtrl+S   Save     Ctrl+Shift+S   Save as     Ctrl+E   Export\nSpace   Play / pause     ← →   Frame     Shift + arrow   Ten frames\n↑ ↓   Previous / next key     Home / End   First / last frame\nK   Add key     Delete   Delete key     Ctrl+C / V   Copy / paste pose\nT   Add title     F2   Rename     Ctrl+D   Duplicate     Ctrl+Delete   Delete layer\nO   Onion skin     P   Motion path     H   Handles     + / −   Timeline zoom     0   Fit\nCtrl+Z / Y   Undo / redo     Esc   Cancel drag, field or export\n\nClick a frame, then move artwork or change a value to create a key.\nThe easing on a key controls motion to the next diamond. Drag diamonds to retime.\nClick values to type. Shift-drag for precision, Ctrl+wheel to nudge, double-click to reset.";
