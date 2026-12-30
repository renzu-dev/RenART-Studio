use crate::{
    controls::{Preview, Slide, Wheel},
    files, io, output,
    win::*,
};
use renart_core::{scene::*, Image, Result};
use std::{
    collections::{HashSet, VecDeque},
    path::PathBuf,
    sync::Arc,
    thread,
    time::Instant,
};
use A::*;
mod model;
#[cfg(test)]
mod tests;
mod ui;
pub fn message(h: H, s: &str, f: u32) -> i32 {
    unsafe { MessageBoxW(h, wide(s).as_ptr(), wide("RenART 3D").as_ptr(), f) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum A {
    Home,
    New,
    Open,
    Import,
    Demo,
    Recent(usize),
    Save,
    SaveAs,
    Export,
    Undo,
    Redo,
    Help,
    Insert(usize),
    Select(usize),
    Eye(usize),
    Rename,
    Duplicate,
    Remove,
    Pivot,
    Reset,
    Ground,
    Mode(bool),
    Points,
    Handle(usize),
    All,
    Only,
    Show,
    Subdivide(bool),
    Mirror(usize),
    Align(usize, bool),
    Finish(usize),
    Light(usize),
    CopySurface,
    Store,
    Recall,
    Tool(usize),
    Stage,
    Axis(usize),
    Fit,
    Frame,
    Angle(usize),
    Grid,
    Wire,
    Ortho,
    PreviewFrame,
    Tab(usize),
    Slider(usize),
    Value(usize),
    Color,
    Swatch(u32),
    Smooth,
    Texture,
    ClearTexture,
    Floor,
    Backdrop,
    Alpha,
    Size,
    Extrude,
    Inset,
    Push,
    PaintFace,
    ClearFace,
    Flip,
    DropFace,
}
#[derive(Clone, Default)]
struct Edit {
    scene: Scene,
    id: Option<usize>,
    face: Option<usize>,
    vertex: Option<usize>,
    others: Selection,
    rev: u64,
}
impl Edit {
    fn obj(&self) -> Option<&Object> {
        self.scene.objects.get(self.id?)
    }
    fn selected(&mut self) -> Result<&mut Object> {
        self.id
            .and_then(|i| self.scene.objects.get_mut(i))
            .ok_or("Select a mesh first.".into())
    }
}
#[derive(Clone)]
struct Drag {
    start: Edit,
    x: i32,
    y: i32,
    kind: usize,
    slide: Option<(usize, Slide)>,
    axis: Option<usize>,
    toggle: bool,
    handle: bool,
}
struct Job(
    Scene,
    u32,
    u32,
    View,
    Quality,
    Arc<std::sync::atomic::AtomicBool>,
);
#[derive(Clone, Copy)]
struct Range {
    min: f32,
    max: f32,
    step: f32,
    value: f32,
}
impl Range {
    fn slide(self, r: R) -> Slide {
        let n = |v: f32| (v / self.step).round() as i16;
        Slide::new(
            r,
            n(self.value.clamp(self.min, self.max)),
            n(self.min),
            n(self.max),
        )
    }
}
const LIGHTS: [(f32, f32, f32, f32, f32, u32); 4] = [
    (-38., 48., 1.6, 0.47, 1., 0x334159),
    (58., 36., 2.2, 0.12, 1.1, 0x171a22),
    (-20., 64., 1.05, 0.73, 1.04, 0xbfc4cb),
    (-112., 22., 2.8, 0.31, 1.06, 0x563c49),
];
const FINISHES: [(&str, u32, f32, f32); 6] = [
    ("Porcelain", 0xf0eade, 0., 0.22),
    ("Graphite", 0x353944, 0.45, 0.36),
    ("Silver", 0xd3dce7, 1., 0.17),
    ("Brass", 0xe4b659, 0.88, 0.26),
    ("Copper", 0xd97647, 0.94, 0.23),
    ("Ceramic blue", 0x2184b5, 0.09, 0.18),
];
const SIZES: [(u32, u32); 5] = [
    (1920, 1080),
    (1280, 720),
    (1080, 1080),
    (1080, 1920),
    (3840, 2160),
];
pub struct App {
    h: H,
    pub splash: bool,
    pub field: Option<(usize, R, String)>,
    home: bool,
    cover: Image,
    edit: Edit,
    path: Option<PathBuf>,
    title: String,
    recents: Vec<PathBuf>,
    saved: u64,
    serial: u64,
    undo: VecDeque<Edit>,
    redo: Vec<Edit>,
    tool: usize,
    face_mode: bool,
    points: bool,
    bookmark: Option<Camera>,
    tab: usize,
    grid: bool,
    wire: bool,
    alpha: bool,
    size: usize,
    framed: bool,
    top: usize,
    rows: usize,
    status: String,
    palette: [u32; 16],
    paint: u32,
    depth: f32,
    inset: f32,
    stage: R,
    list: R,
    hits: Vec<(R, A)>,
    over: Option<A>,
    drag: Option<Drag>,
    wheel: Wheel<usize>,
    preview: Preview<Job>,
    frame: Option<Image>,
    refresh: bool,
    last_quality: Quality,
    stale: Arc<std::sync::atomic::AtomicBool>,
    draft: Option<Instant>,
    last: (i32, i32),
    export: Option<thread::JoinHandle<Result<String>>>,
}
impl App {
    pub fn new(h: H) -> Result<Self> {
        let mut renderer = Renderer::default();
        Ok(Self {
            h,
            splash: true,
            field: None,
            home: true,
            cover: io::memory_image(include_bytes!("../../assets/solstice.png"))?,
            edit: Edit::default(),
            path: None,
            title: String::new(),
            recents: files::recent("3D", "r3d"),
            saved: 0,
            serial: 0,
            undo: VecDeque::new(),
            redo: vec![],
            tool: 0,
            face_mode: false,
            points: false,
            bookmark: None,
            tab: 0,
            grid: true,
            wire: false,
            alpha: false,
            size: 0,
            framed: false,
            top: 0,
            rows: 10,
            status: String::new(),
            palette: [0; 16],
            paint: 0xffb517,
            depth: 0.25,
            inset: 0.2,
            stage: R::default(),
            list: R::default(),
            hits: vec![],
            over: None,
            drag: None,
            wheel: Wheel::default(),
            preview: Preview::new(h, move |Job(s, w, h, v, q, stale)| {
                renderer
                    .frame(&s, w, h, v, q, &stale)
                    .unwrap_or_else(|_| Image::new(1, 1, 0xff27282b).unwrap())
            })?,
            frame: None,
            refresh: true,
            last_quality: Quality::Studio,
            stale: Arc::default(),
            draft: None,
            last: (0, 0),
            export: None,
        })
    }
    fn reset(&mut self, s: Scene, name: &str, path: Option<PathBuf>) {
        self.preview.reset();
        self.frame = None;
        self.refresh = true;
        self.draft = None;
        self.last = (0, 0);
        self.edit = Edit {
            id: (!s.objects.is_empty()).then_some(0),
            scene: s,
            ..Edit::default()
        };
        self.title = name.into();
        self.path = path;
        self.saved = 0;
        self.undo.clear();
        self.redo.clear();
        self.top = 0;
        self.home = false;
        self.splash = false;
        self.tool = 0;
        self.face_mode = false;
        self.points = false;
        self.tab = 0;
        self.grid = true;
        self.wire = false;
        self.framed = false;
        self.bookmark = None;
        self.alpha = false;
        self.size = 0;
        self.status =
            "Drag to orbit    /    Shift-drag to pan    /    Wheel to zoom    /    Shift-click to add parts"
                .into();
    }
    fn reveal(&mut self) {
        if let Some(i) = self.edit.id {
            self.top = self.top.min(i).max((i + 1).saturating_sub(self.rows))
        }
        self.top = self
            .top
            .min(self.edit.scene.objects.len().saturating_sub(self.rows))
    }
    fn commit(&mut self, before: Edit) -> Result<()> {
        self.draft = None;
        self.refresh = true;
        if let Err(e) = self.edit.scene.validate() {
            self.edit = before;
            return Err(e);
        }
        if self.edit.scene == before.scene {
            return Ok(());
        }
        self.serial += 1;
        self.edit.rev = self.serial;
        self.redo.clear();
        self.undo.push_back(before);
        let mut mem = 0;
        let mut meshes = HashSet::new();
        let mut textures = HashSet::new();
        let mut count = 0;
        for e in self.undo.iter().rev().take(50) {
            for o in &e.scene.objects {
                if meshes.insert(Arc::as_ptr(&o.mesh)) {
                    mem +=
                        o.mesh.faces.len() * std::mem::size_of::<Face>() + o.mesh.points.len() * 12
                }
                if let Some(im) = &o.texture {
                    if textures.insert(Arc::as_ptr(&im.pixels)) {
                        mem += im.bytes()
                    }
                }
            }
            if mem > 192 << 20 {
                break;
            }
            count += 1
        }
        self.undo.drain(..self.undo.len() - count);
        self.reveal();
        Ok(())
    }
    fn change(&mut self, f: impl FnOnce(&mut Edit) -> Result<()>) -> Result<()> {
        let old = self.edit.clone();
        if let Err(e) = f(&mut self.edit) {
            self.edit = old;
            return Err(e);
        }
        self.commit(old)
    }
    fn save(&mut self, as_new: bool) -> Result<bool> {
        let Some(p) = self
            .path
            .clone()
            .filter(|_| !as_new)
            .or_else(|| io::choose(self.h, true, "r3d"))
        else {
            return Ok(false);
        };
        if io::extension(&p) != "r3d" {
            return Err("Save the project as .r3d. Use Export for other formats.".into());
        }
        output::save(&self.edit.scene, &p, SIZES[self.size], false)?;
        files::remember("3D", &mut self.recents, &p);
        self.title = files::name(&p);
        self.path = Some(p);
        self.saved = self.edit.rev;
        self.status = "Project saved".into();
        Ok(true)
    }
    pub fn leave(&mut self) -> Result<bool> {
        if self.export.is_some() {
            self.status = "Wait for the export to finish.".into();
            return Ok(false);
        }
        if self.home || self.saved == self.edit.rev {
            return Ok(true);
        }
        match message(self.h, "Save this scene before leaving?", 0x23) {
            6 => self.save(false),
            7 => Ok(true),
            _ => Ok(false),
        }
    }
    pub fn add(&mut self, paths: Vec<PathBuf>, a: A) -> Result<()> {
        if paths.is_empty() || self.dragging() {
            return Ok(());
        }
        let p = &paths[0];
        let native = io::extension(p) == "r3d";
        if paths.len() == 1
            && matches!(
                io::extension(p).as_str(),
                "psd" | "lyr" | "png" | "jpg" | "jpeg" | "bmp" | "tif" | "tiff"
            )
        {
            let im = output::texture(p)?;
            if self.home {
                self.reset(Scene::default(), "Untitled", None)
            }
            self.change(|e| {
                if e.id.is_none() {
                    let mut o = primitive(5);
                    o.rotation.0 = 90.;
                    o.scale.0 = im.w as f32 / im.h as f32;
                    e.focus(Some(e.scene.objects.len()));
                    e.scene.objects.push(o)
                }
                e.many(|o| o.texture = Some(im.clone()))?;
                Ok(())
            })?;
            self.tab = 1;
            return Ok(());
        }
        if paths.len() == 1 && (self.home || a == Open || native) {
            let s = output::open(p)?;
            if !self.leave()? {
                return Ok(());
            }
            self.reset(s, &files::name(p), native.then(|| p.clone()));
            if native {
                files::remember("3D", &mut self.recents, p)
            } else {
                self.saved = u64::MAX
            }
            return Ok(());
        }
        if paths.iter().any(|p| io::extension(p) == "r3d") {
            return Err("Open one R3D project at a time.".into());
        }
        let mut batch = Scene::default();
        for path in paths {
            batch.objects.extend(output::open(&path)?.objects);
            batch.validate()?
        }
        if self.home {
            self.reset(Scene::default(), "Untitled", None)
        }
        self.change(|e| {
            e.focus(Some(e.scene.objects.len()));
            e.scene.objects.extend(batch.objects);
            e.scene.frame(None);
            Ok(())
        })
    }
    pub fn tick(&mut self) -> Result<bool> {
        let mut redraw = false;
        if self.export.as_ref().is_some_and(|h| h.is_finished()) {
            self.status = self
                .export
                .take()
                .unwrap()
                .join()
                .map_err(|_| "Export failed.")??;
            redraw = true
        }
        if let Some(im) = self.preview.take() {
            self.frame = Some(im);
            redraw = true
        }
        if self.draft.is_some_and(|t| t.elapsed().as_millis() > 115) {
            self.draft = None;
            self.refresh = true;
            redraw = true
        }
        Ok(redraw)
    }
    pub fn status_error(&mut self, e: &str) {
        self.status = e.into()
    }
    pub fn shortcut(&self, k: usize, ctrl: bool, shift: bool) -> Option<A> {
        if ctrl {
            return Some(match k {
                78 => New,
                79 => Open,
                83 if !self.home => {
                    if shift {
                        SaveAs
                    } else {
                        Save
                    }
                }
                73 => Import,
                _ if self.home => return None,
                90 if !shift => Undo,
                89 | 90 => Redo,
                65 => All,
                68 => Duplicate,
                69 => Export,
                _ => return None,
            });
        }
        if self.home {
            return None;
        }
        Some(match k {
            81 | 79 => Tool(0),
            72 => Tool(1),
            71 => Tool(2),
            82 => Tool(3),
            83 => Tool(4),
            9 => Mode(!self.face_mode && !self.points),
            86 => Points,
            70 => Frame,
            65 => Fit,
            69 if self.face_mode => Extrude,
            73 if self.face_mode => Inset,
            87 => Wire,
            80 => Ortho,
            49..=52 => Angle(k - 49),
            46 if self.face_mode => DropFace,
            46 if !self.points => Remove,
            113 => Rename,
            112 => Help,
            _ => return None,
        })
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<A> {
        self.hits
            .iter()
            .rev()
            .find(|(r, _)| r.has(x, y))
            .map(|p| p.1)
    }
    pub fn hover(&mut self, a: Option<A>, _: i32, _: i32) -> bool {
        let changed = self.over != a;
        self.over = a;
        changed
    }
    pub fn cursor(&self, _: i32, _: i32) -> usize {
        if self.tool == 1 {
            32646
        } else {
            32515
        }
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn wheel_at(&mut self, x: i32, y: i32, d: i16) {
        if self.home || self.dragging() {
            return;
        }
        if self.list.has(x, y) {
            let steps = self.wheel.ticks(101, d);
            self.top = self
                .top
                .saturating_add_signed(-(steps as isize) * 3)
                .min(self.edit.scene.objects.len().saturating_sub(self.rows))
        }
        if self.stage.has(x, y) {
            let r = self.stage;
            let old = self.edit.clone();
            let c = &mut self.edit.scene.camera;
            c.zoom_at(
                (x - r.l) as f32 - r.w() as f32 * 0.5,
                (y - r.t) as f32 - r.h() as f32 * 0.5,
                r.h() as f32,
                f32::from(d) / 120.,
            );
            if old.scene.camera == *c {
                return;
            }
            if self.draft.is_none() || self.edit.rev == self.saved || !self.redo.is_empty() {
                let _ = self.commit(old);
            }
            self.refresh = true;
            self.draft = Some(Instant::now())
        }
    }
    fn range(&self, i: usize) -> Option<Range> {
        let s = &self.edit.scene;
        let o = self.edit.obj();
        let (min, max, step, value) = match i {
            0..=2 => (-10., 10., 0.01, o?.pos.get(i)),
            3..=5 => (-360., 360., 0.1, o?.rotation.get(i - 3)),
            6..=8 => (0.01, 5., 0.01, o?.scale.get(i - 6)),
            9 => (0., 1., 0.01, o?.metal),
            10 => (0., 1., 0.01, o?.rough),
            11 => (-180., 180., 0.1, s.sun),
            12 => (-90., 90., 0.1, s.elevation),
            13 => (0., 5., 0.01, s.power),
            14 => (0., 3., 0.01, s.ambient),
            15 => (0., 4., 0.01, s.exposure),
            16 => (-10., 10., 0.01, s.floor_y),
            17 => (10., 110., 0.1, s.camera.fov),
            18 => (0.05, 40., 0.01, s.camera.distance),
            19 => (-3., 3., 0.01, self.depth),
            20 => (0.01, 0.95, 0.01, self.inset),
            21 => (-180., 180., 0.1, s.camera.yaw),
            22 => (-90., 90., 0.1, s.camera.pitch),
            23..=25 => (
                -5.,
                5.,
                0.01,
                o?.mesh.points.get(self.edit.vertex?)?.get(i - 23),
            ),
            26..=28 => (-10., 10., 0.01, self.edit.pivot(false, false)?.get(i - 26)),
            _ => return None,
        };
        Some(Range {
            min,
            max,
            step,
            value,
        })
    }
    fn set(&mut self, i: usize, v: f32) -> Result<()> {
        let s = &mut self.edit.scene;
        match i {
            0..=2 => self.edit.selected()?.pos.set(i, v),
            3..=5 => self.edit.selected()?.rotation.set(i - 3, v),
            6..=8 => self.edit.selected()?.scale.set(i - 6, v),
            9 => self.edit.many(|o| o.metal = v)?,
            10 => self.edit.many(|o| o.rough = v)?,
            11 => s.sun = v,
            12 => s.elevation = v,
            13 => s.power = v,
            14 => s.ambient = v,
            15 => s.exposure = v,
            16 => s.floor_y = v,
            17 => s.camera.fov = v,
            18 => s.camera.distance = v,
            19 => self.depth = v,
            20 => self.inset = v,
            21 => s.camera.yaw = v,
            22 => s.camera.pitch = v,
            23..=25 => {
                let id = self.edit.vertex.ok_or("Select a vertex first.")?;
                self.edit.selected()?.edit().points[id].set(i - 23, v)
            }
            26..=28 => {
                let p = self
                    .edit
                    .pivot(false, false)
                    .ok_or("Select an object first.")?;
                let delta = AXES[i - 26] * (v - p.get(i - 26));
                self.edit.many(|o| o.pos = o.pos + delta)?
            }
            _ => return Err(BAD.into()),
        }
        self.refresh = true;
        Ok(())
    }
    pub fn apply_number(&mut self, i: usize, text: &str) -> Result<()> {
        if i == 99 {
            let name = text.trim();
            if name.is_empty() {
                return Err("Enter an object name.".into());
            }
            return self.change(|e| {
                e.selected()?.name = name.chars().take(100).collect();
                Ok(())
            });
        }
        let Some(r) = self.range(i) else {
            return Ok(());
        };
        let v = text.trim().parse::<f32>().map_err(|_| "Enter a number.")?;
        let (min, max) = match i {
            0..=2 | 16 | 23..=28 => (-99999., 99999.),
            6..=8 => (0.001, 10000.),
            18 => (0.05, 50000.),
            _ => (r.min, r.max),
        };
        if !(min..=max).contains(&v) {
            return Err(format!("Use a value between {min} and {max}."));
        }
        let old = self.edit.clone();
        self.set(i, v)?;
        if !matches!(i, 19 | 20) {
            self.commit(old)?
        }
        Ok(())
    }
    pub fn nudge(&mut self, i: usize, d: i16) -> Result<()> {
        let steps = self.wheel.ticks(i, d);
        if steps == 0 || self.dragging() {
            return Ok(());
        }
        if let Some(r) = self.range(i) {
            self.apply_number(
                i,
                &(r.value + steps as f32 * r.step)
                    .clamp(r.min, r.max)
                    .to_string(),
            )?
        }
        Ok(())
    }

    fn begin(&mut self, a: A, x: i32, y: i32) {
        let axis = if let Axis(i) = a { Some(i) } else { None };
        let kind = if matches!(a, Handle(_)) {
            2
        } else if key(16) && self.tool == 0 {
            1
        } else {
            self.tool
        };
        self.drag = Some(Drag {
            start: self.edit.clone(),
            x,
            y,
            kind,
            slide: None,
            axis,
            toggle: key(16) || key(17),
            handle: matches!(a, Handle(_)),
        })
    }
    pub fn motion(&mut self, x: i32, y: i32) {
        let Some(d) = self.drag.as_mut() else { return };
        if let Some((i, slider)) = &mut d.slide {
            let i = *i;
            let n = slider.update(x, key(16));
            if n == slider.original {
                self.edit = d.start.clone();
                if matches!(i, 19 | 20) {
                    let _ = self.set(i, n as f32 * 0.01);
                }
                self.refresh = true;
            } else if let Some(r) = self.range(i) {
                let _ = self.set(i, (n as f32 * r.step).clamp(r.min, r.max));
            }
            return;
        }
        let (dx, dy) = ((x - d.x) as f32, (y - d.y) as f32);
        if dx.abs() + dy.abs() < 3. {
            self.edit = d.start.clone();
            self.refresh = true;
            return;
        }
        let cam = d.start.scene.camera;
        let c = &mut self.edit.scene.camera;
        let v = cam.plane(dx, dy, self.stage.h() as f32);
        let wrap = |n: f32| (n + 180.).rem_euclid(360.) - 180.;
        match d.kind {
            0 => {
                c.yaw = wrap(cam.yaw - dx * 0.38);
                c.pitch = (cam.pitch + dy * 0.38).clamp(-90., 90.)
            }
            1 => c.target = cam.target - v,
            _ => d.transform(
                &mut self.edit,
                self.face_mode,
                self.points,
                self.stage.h() as f32,
                (dx, dy),
            ),
        }
        self.refresh = true
    }
    pub fn release(&mut self, cancel: bool) {
        let Some(d) = self.drag.take() else { return };
        self.preview.reset();
        self.refresh = true;
        if cancel {
            self.edit = d.start;
            if let Some((i, slider)) = d.slide {
                if matches!(i, 19 | 20) {
                    let _ = self.set(i, slider.original as f32 * 0.01);
                }
            }
            return;
        }
        if self.edit.scene != d.start.scene {
            if let Err(err) = self.commit(d.start) {
                self.status = err
            }
        } else if d.slide.is_none() && d.axis.is_none() && !d.handle {
            self.pick_at(d.x, d.y, d.toggle)
        }
    }
    pub fn action(&mut self, a: A, x: i32, y: i32, double: bool) -> Result<()> {
        if self.dragging() {
            return Ok(());
        }
        match a {
            New | Demo | Home => {
                if self.leave()? {
                    if a == Home {
                        self.home = true;
                        self.hits.clear();
                        self.preview.reset();
                        self.frame = None;
                        self.edit = Edit::default();
                        self.undo.clear();
                        self.redo.clear()
                    } else if a == Demo {
                        self.reset(solstice(), "Solstice 35", None);
                        self.grid = false;
                        self.tab = 1
                    } else {
                        self.reset(Scene::default(), "Untitled", None)
                    }
                }
            }
            Recent(i) => {
                if let Some(p) = self.recents.get(i) {
                    self.add(vec![p.clone()], Open)?
                }
            }
            Open | Import => {
                if let Some(p) = io::choose(self.h, false, "scene") {
                    self.add(vec![p], a)?
                }
            }
            Save | SaveAs => {
                self.save(a == SaveAs)?;
            }
            Export => {
                if self.export.is_some() {
                    return Err("An export is in progress.".into());
                }
                if let Some(i) = popup(
                    self.h,
                    x,
                    y,
                    &[
                        "GLB     •    Binary glTF",
                        "glTF     •    Embedded JSON",
                        "OBJ     •    Geometry + UV",
                        "PNG     •    Render",
                        "JPEG    •    Render",
                        "PSD     •    Render",
                        "Canvas LYR    •    Render",
                    ],
                ) {
                    let ext = ["glb", "gltf", "obj", "png", "jpg", "psd", "lyr"][i];
                    if let Some(p) = io::choose(self.h, true, ext) {
                        if io::extension(&p) != ext {
                            return Err(format!("Use the .{ext} extension."));
                        }
                        let s = self.edit.scene.clone();
                        let size = SIZES[self.size];
                        let alpha = self.alpha;
                        self.status = format!("Exporting {}…", files::name(&p));
                        self.export = Some(thread::spawn(move || {
                            let _gd = io::Codecs::start()?;
                            output::save(&s, &p, size, alpha)?;
                            Ok(format!("Exported {}", p.display()))
                        }))
                    }
                }
            }
            Help => {
                message(self.h,"Shift-click adds or removes objects. Ctrl+A selects visible parts. V selects vertices. Drag a point or use G.\n\nClick an object or face to select it. Drag to orbit (Q), Shift-drag to pan, wheel to zoom. F frames selection. A frames all.\n\nG moves, R rotates, S scales. Drag a colored axis or hold X, Y or Z. Ctrl snaps translation or rotation. Esc cancels.\n\nTab toggles face mode. Select a face, then E extrudes or I insets. Face depth uses local units. F2 renames. Ctrl+D duplicates.\n\nShift slows sliders. Click a number to type. Ctrl+wheel nudges. Ctrl+Shift+S saves a copy. Ctrl+E exports the active view. Use Camera frame to check the crop.",0x40);
            }
            Undo | Redo => {
                self.draft = None;
                if a == Undo {
                    if let Some(e) = self.undo.pop_back() {
                        self.redo.push(std::mem::replace(&mut self.edit, e))
                    }
                } else if let Some(e) = self.redo.pop() {
                    self.undo.push_back(std::mem::replace(&mut self.edit, e))
                }
                self.reveal();
                if self.edit.others.count() > 0 {
                    self.points = false;
                    self.face_mode = false
                }
                self.refresh = true
            }
            Insert(i) => {
                self.change(|e| {
                    let mut o = primitive(i);
                    o.pos = e.scene.camera.target;
                    if i == 5 {
                        o.pos.1 = e.scene.floor_y;
                        o.scale = V(3., 1., 3.)
                    }
                    e.focus(Some(e.scene.objects.len()));
                    e.face = None;
                    e.scene.objects.push(o);
                    Ok(())
                })?;
                self.tab = 0;
                self.face_mode = false;
                self.points = false;
                self.tool = 2;
            }
            Select(i) => {
                if i < self.edit.scene.objects.len() {
                    self.edit.select(
                        i,
                        !double && !self.points && !self.face_mode && (key(16) || key(17)),
                    );
                    self.refresh = true;
                    if double {
                        self.action(Rename, x, y, false)?
                    }
                }
            }
            Eye(i) => self.change(|e| {
                if let Some(o) = e.scene.objects.get_mut(i) {
                    o.visible = !o.visible
                }
                Ok(())
            })?,
            Rename => {
                self.reveal();
                if let Some(o) = self.edit.obj() {
                    let y = self.list.t + ((self.edit.id.unwrap() - self.top) as i32) * 27;
                    self.field = Some((99, rect(32, y, self.list.w() - 68, 26), o.name.clone()))
                }
            }
            Duplicate => {
                self.change(Edit::duplicate)?;
                self.tool = 2;
                self.face_mode = false;
                self.points = false;
                self.tab = 0
            }
            Remove => self.change(|e| {
                e.delete();
                Ok(())
            })?,
            Ground | Reset | Pivot | Smooth | ClearTexture => self.change(|e| {
                let floor = e.scene.floor_y;
                let smooth = !e.obj().is_some_and(|o| o.smooth);
                let bottom = e
                    .ids()
                    .indices()
                    .map(|i| e.scene.objects[i].bounds().0 .1)
                    .fold(f32::INFINITY, f32::min);
                e.many(|o| match a {
                    Reset => {
                        o.pos = ZERO;
                        o.rotation = ZERO;
                        o.scale = ONE
                    }
                    Pivot => o.center_pivot(),
                    Smooth => o.smooth = smooth,
                    Ground => o.pos.1 += floor - bottom,
                    _ => o.texture = None,
                })
            })?,
            Mode(_) | Points => {
                self.points = a == Points;
                self.face_mode = a == Mode(true);
                self.edit.others = Selection::default();
                self.edit.vertex = None;
                self.tab = 0;
                self.tool = 0;
                self.refresh = true;
                self.status=if self.points{"Click a face to find its nearest vertex    /    Drag a point to move it    /    G for axis handles"}else if self.face_mode{"Select a face    /    E extrudes    /    I insets    /    G, R, S transform the face"}else{"Shift-click to select several objects    /    Ctrl+A selects all visible objects"}.into()
            }
            Handle(i) => {
                if self.points && self.edit.obj().is_some_and(|o| i < o.mesh.points.len()) {
                    self.edit.vertex = Some(i);
                    self.begin(a, x, y);
                    self.refresh = true
                }
            }
            All => {
                let ids: Selection = self
                    .edit
                    .scene
                    .objects
                    .iter()
                    .enumerate()
                    .filter_map(|(i, o)| o.visible.then_some(i))
                    .collect();
                let active = self
                    .edit
                    .id
                    .filter(|&i| ids.contains(i))
                    .or_else(|| ids.indices().next());
                self.edit.focus(active);
                self.edit.others = ids;
                if let Some(i) = active {
                    self.edit.others.toggle(i)
                }
                self.points = false;
                self.face_mode = false;
                self.tab = 0;
                self.reveal();
                self.refresh = true
            }
            Only | Show => self.change(|e| {
                let ids = e.ids();
                if a == Only && e.id.is_none() {
                    return Err("Select an object first.".into());
                }
                for (i, o) in e.scene.objects.iter_mut().enumerate() {
                    o.visible = a == Show || ids.contains(i)
                }
                Ok(())
            })?,
            Subdivide(smooth) => self.change(|e| e.divide(smooth))?,
            Mirror(i) => self.change(|e| e.many(|o| o.edit().mirror(i)))?,
            Align(i, space) => self.change(|e| e.align(i, space))?,
            Finish(i) => self.change(|e| {
                let (_, color, metal, rough) = FINISHES[i];
                e.many(|o| {
                    o.color = color;
                    o.metal = metal;
                    o.rough = rough
                })
            })?,
            CopySurface => self.change(|e| {
                let active = e.selected()?.clone();
                e.many(|o| {
                    o.color = active.color;
                    o.metal = active.metal;
                    o.rough = active.rough;
                    o.texture = active.texture.clone()
                })
            })?,
            Light(i) => self.change(|e| {
                let s = &mut e.scene;
                (
                    s.sun,
                    s.elevation,
                    s.power,
                    s.ambient,
                    s.exposure,
                    s.background,
                ) = LIGHTS[i];
                Ok(())
            })?,
            Store => {
                self.bookmark = Some(self.edit.scene.camera);
                self.status = "View stored for this session.".into()
            }
            Recall => {
                if let Some(c) = self.bookmark {
                    self.change(|e| {
                        e.scene.camera = c;
                        Ok(())
                    })?
                }
            }
            Tool(3 | 4) if self.points => {
                self.status =
                    "Vertices use Move. Switch to Face or Object to rotate and scale.".into()
            }
            Tool(i) => {
                self.tool = i;
                self.refresh = true;
                self.status=if i>1{"Drag in the viewport    /    X, Y, Z constrain    /    Ctrl snaps move and rotate    /    Esc cancels"}else{"Click to select    /    Drag to navigate    /    Wheel to zoom"}.into()
            }
            Stage | Axis(_) => self.begin(a, x, y),
            Fit | Frame => {
                let aspect = self.stage.w() as f32 / self.stage.h().max(1) as f32;
                self.change(|e| {
                    e.scene.frame_selection(
                        if a == Frame {
                            e.ids()
                        } else {
                            Selection::default()
                        },
                        aspect,
                    );
                    Ok(())
                })?
            }
            Angle(i) => self.change(|e| {
                let c = &mut e.scene.camera;
                (c.yaw, c.pitch) = [(0., 0.), (90., 0.), (0., 90.), (35., 26.)][i];
                Ok(())
            })?,
            Grid => {
                self.grid = !self.grid;
                self.refresh = true
            }
            Wire => {
                self.wire = !self.wire;
                self.refresh = true
            }
            PreviewFrame => {
                self.framed = !self.framed;
                self.refresh = true
            }
            Ortho | Floor => self.change(|e| {
                let s = &mut e.scene;
                if a == Floor {
                    s.floor = !s.floor
                } else {
                    s.camera.ortho = !s.camera.ortho
                }
                Ok(())
            })?,
            Tab(i) => self.tab = i,
            Slider(i) | Value(i) => {
                let Some(range) = self.range(i) else {
                    return Ok(());
                };
                if double && a == Slider(i) {
                    let v = match i {
                        6..=8 | 15 => 1.,
                        10 => 0.48,
                        11 => -38.,
                        12 => 48.,
                        13 => 1.25,
                        14 => 0.42,
                        16 => -1.,
                        17 => 35.,
                        18 => 7.,
                        19 => 0.25,
                        20 => 0.2,
                        21 => 32.,
                        22 => 21.,
                        _ => 0.,
                    };
                    self.apply_number(i, &v.to_string())?
                } else if a == Value(i) {
                    if let Some((r, _)) = self.hits.iter().find(|p| p.1 == Value(i)) {
                        self.field = Some((i, *r, range.value.to_string()))
                    }
                } else if let Some((r, _)) = self.hits.iter().find(|p| p.1 == a) {
                    self.drag = Some(Drag {
                        start: self.edit.clone(),
                        x,
                        y,
                        kind: 0,
                        slide: Some((i, range.slide(*r))),
                        axis: None,
                        toggle: false,
                        handle: false,
                    });
                    self.motion(x, y)
                }
            }
            Backdrop | Color => {
                let original = if a == Backdrop {
                    self.edit.scene.background
                } else if self.face_mode {
                    self.paint
                } else {
                    self.edit.selected()?.color
                };
                if let Some(c) = io::color(self.h, original, &mut self.palette) {
                    if a == Backdrop {
                        self.change(|e| {
                            e.scene.background = c;
                            Ok(())
                        })?
                    } else {
                        self.action(Swatch(c), x, y, false)?
                    }
                }
            }
            Swatch(c) => {
                if self.face_mode {
                    self.paint = c
                } else {
                    self.change(|e| {
                        e.many(|o| o.color = c)?;
                        Ok(())
                    })?
                }
            }
            Texture => {
                if let Some(p) = io::choose(self.h, false, "lyr") {
                    self.add(vec![p], Texture)?
                }
            }
            Alpha => {
                self.alpha = !self.alpha;
                self.refresh = true
            }
            Size => {
                if let Some(i) = popup(
                    self.h,
                    x,
                    y,
                    &[
                        "1920 × 1080",
                        "1280 × 720",
                        "1080 × 1080",
                        "1080 × 1920",
                        "3840 × 2160",
                    ],
                ) {
                    self.size = i;
                    self.framed = true;
                    self.refresh = true
                }
            }
            Extrude | Inset | Push | PaintFace | ClearFace | Flip | DropFace => {
                let (depth, inset, color) = (self.depth, self.inset, self.paint);
                self.change(|e| {
                    let i = e.face.ok_or("Click a face in the viewport first.")?;
                    e.vertex = None;
                    let m = e.selected()?.edit();
                    match a {
                        DropFace => {
                            if m.faces.len() == 1 {
                                return Err("Delete the object to remove its final face.".into());
                            }
                            m.faces.remove(i);
                            e.face = None
                        }
                        PaintFace | ClearFace => {
                            m.faces[i].color = (a == PaintFace).then_some(color)
                        }
                        Flip => m.faces[i].reverse(),
                        Inset => m.edit_face(i, 0., 1. - inset, true)?,
                        _ => {
                            if depth.abs() < 0.0001 {
                                return Err("Choose a nonzero depth.".into());
                            }
                            m.edit_face(i, depth, 1., a == Extrude)?
                        }
                    }
                    Ok(())
                })?
            }
        }
        Ok(())
    }
}
