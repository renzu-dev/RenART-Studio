use crate::controls::{self, Preview, Slide};
use crate::{
    draw::{mix, Surface},
    files::{self, Item},
    io, wic,
    win::*,
};
use renart_core::{
    develop::{limit, resize, Edit, Recipe, FULL, LABELS},
    Result,
};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
        Arc,
    },
};
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
#[path = "ui.rs"]
mod ui;
pub fn message(h: H, s: &str, f: u32) -> i32 {
    unsafe { MessageBoxW(h, wide(s).as_ptr(), wide("RenART Photo").as_ptr(), f) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum A {
    Home,
    Open,
    Import,
    Folder,
    Recent(usize),
    Save(bool),
    Library(bool),
    Undo(bool),
    Export,
    StartExport,
    Scope(usize),
    Format(usize),
    Cancel,
    Pick(usize),
    Step(i32),
    Rate(u8),
    Flag(i8),
    Filter(usize),
    Copy,
    Paste,
    Sync,
    Auto,
    Reset,
    Preset(usize),
    Xmp,
    Canvas,
    Compare(u8),
    Zoom,
    Rotate,
    Mirror,
    Crop,
    Balance,
    Slider(usize),
    Number(usize),
    Image,
    Help,
    Relink,
}
use A::*;
#[derive(Clone, Copy)]
enum Drag {
    Value(usize, Slide, Edit),
    Divider,
    Pan(i32, i32),
    Box(i32, i32, i32, i32),
}
type Changes = Vec<(usize, Edit)>;
enum Progress {
    File(Result<PathBuf>),
    Done,
}
struct Batch {
    total: usize,
    ok: usize,
    bad: usize,
    error: String,
    folder: PathBuf,
    rx: Receiver<Progress>,
    stop: Arc<AtomicBool>,
}
struct Thumbnail {
    index: usize,
    rx: Receiver<Option<renart_core::Image>>,
}
struct GradeRequest {
    source: renart_core::Image,
    recipe: Recipe,
    live: bool,
}
fn grade_worker(h: H) -> Result<Preview<GradeRequest>> {
    // The ungraded geometry is stable across slider movements. Downsample it
    // only once, and never feed a previous slider result back into the engine.
    let mut cache: Option<(std::sync::Weak<Vec<u32>>, renart_core::Image)> = None;
    Preview::new(h, move |job: GradeRequest| {
        let raw = if job.live {
            let key = Arc::downgrade(&job.source.pixels);
            if cache.as_ref().is_none_or(|(k, _)| !k.ptr_eq(&key)) {
                cache = Some((key, resize(&job.source, 800)));
            }
            cache.as_ref().unwrap().1.clone()
        } else {
            job.source
        };
        job.recipe.grade(raw)
    })
}
pub struct App {
    preview: Preview<GradeRequest>,
    wheel: controls::Wheel<(usize, usize)>,
    rendered: Option<Recipe>,
    tiles: HashMap<usize, (Recipe, renart_core::Image)>,

    pub splash: bool,
    art: renart_core::Image,
    logo: renart_core::Image,
    h: H,
    items: Vec<Item>,
    current: usize,
    recent: Vec<PathBuf>,
    catalog: Option<PathBuf>,
    dirty: bool,
    undo: Vec<Changes>,
    redo: Vec<Changes>,
    copied: Option<[i16; 13]>,
    library: bool,
    filter: usize,
    compare: u8,
    divider: f32,
    zoom: bool,
    pan: (i32, i32),
    balance: bool,
    cropping: bool,
    base: Option<wic::Frame>,
    pair: Option<(renart_core::Image, renart_core::Image)>,
    err: String,
    thumbs: HashMap<usize, Option<renart_core::Image>>,
    visible: Vec<usize>,
    pending: Option<Thumbnail>,
    targets: Vec<(R, A)>,
    pub over: Option<A>,
    drag: Option<Drag>,
    view: R,
    photo: R,
    columns: i32,
    status: String,
    exporting: bool,
    scope: usize,
    formats: [bool; 6],
    batch: Option<Batch>,
}
const FILTERS: [&str; 5] = ["All photos", "Picks", "4 stars & up", "Unrated", "Rejected"];
const PRESETS: [(&str, [i16; 13]); 6] = [
    (
        "Natural light",
        [12, 5, -15, 12, 4, -3, 2, 0, 10, 0, 0, 0, 0],
    ),
    (
        "Coastal film",
        [18, 12, -28, 16, 4, -8, -5, 3, 20, -6, 0, -21, 0],
    ),
    (
        "Golden hour",
        [10, 7, -18, 14, 3, -5, 14, 4, 12, 1, 0, -24, 0],
    ),
    (
        "Muted tones",
        [0, -10, -19, 10, -5, 13, 3, -1, -5, -26, 0, 0, 0],
    ),
    (
        "Midnight",
        [-40, 15, -8, 8, 5, -9, -12, 5, 15, -12, 0, -36, 0],
    ),
    (
        "Silver print",
        [10, 22, -12, 3, 6, -7, 0, 0, 0, -100, 0, -27, 0],
    ),
];
impl App {
    pub fn new(h: H) -> Result<Self> {
        Ok(Self {
            h,
            preview: grade_worker(h)?,
            wheel: Default::default(),
            rendered: None,
            tiles: HashMap::new(),
            splash: true,
            art: io::memory_image(include_bytes!("../../assets/surf.jpg"))?,
            logo: io::memory_image(include_bytes!("../../../icons/Photo.png"))?,
            items: vec![],
            current: 0,
            recent: files::recent(),
            catalog: None,
            dirty: false,
            undo: vec![],
            redo: vec![],
            copied: None,
            library: false,
            filter: 0,
            compare: 0,
            divider: 0.5,
            zoom: false,
            pan: (0, 0),
            balance: false,
            cropping: false,
            base: None,
            pair: None,
            err: String::new(),
            thumbs: HashMap::new(),
            visible: vec![],
            pending: None,
            targets: vec![],
            over: None,
            drag: None,
            view: R::default(),
            photo: R::default(),
            columns: 1,
            status: String::new(),
            exporting: false,
            scope: 0,
            formats: [true, false, false, false, false, false],
            batch: None,
        })
    }
    fn edit(&self) -> Edit {
        self.items[self.current].edit
    }
    fn matches(&self, i: usize, f: usize) -> bool {
        let e = self.items[i].edit;
        match f {
            1 => e.flag == 1,
            2 => e.stars >= 4,
            3 => e.stars == 0,
            4 => e.flag < 0,
            _ => true,
        }
    }
    fn list(&self, f: usize) -> Vec<usize> {
        (0..self.items.len())
            .filter(|&i| self.matches(i, f))
            .collect()
    }
    fn group(&self, scope: usize) -> Vec<usize> {
        match scope {
            0 => vec![self.current],
            1 => self.list(1),
            2 => self.list(self.filter),
            _ => self.list(0),
        }
    }
    fn select(&mut self, i: usize) {
        self.current = i;
        self.zoom = false;
        self.pan = (0, 0);
        self.cropping = false;
        self.balance = false;
        self.drag = None;
        self.status.clear();
        self.err.clear();
        self.preview.reset();
        self.rendered = None;
        self.tiles.remove(&i);
        self.wheel = Default::default();
        self.base = None;
        self.pair = None;
        match files::decode(&self.items[i].path, 1800) {
            Ok(frame) => {
                self.thumbs.insert(i, Some(resize(&frame.image, 240)));
                self.base = Some(frame);
                self.render();
            }
            Err(e) => {
                self.err = e;
                self.thumbs.insert(i, None);
            }
        }
    }
    fn render(&mut self) {
        let Some(src) = &self.base else { return };
        let mut r = self.edit().recipe;
        if self.cropping {
            r.crop = FULL
        }
        if self.rendered == Some(r) {
            return;
        }
        self.preview.reset();
        let raw = if self
            .rendered
            .is_some_and(|old| old.crop == r.crop && old.turns == r.turns && old.flip == r.flip)
        {
            self.pair.as_ref().unwrap().0.clone()
        } else {
            r.geometry(&src.image)
        };
        let after = r.grade(raw.clone());
        self.pair = Some((raw, after));
        self.rendered = Some(r);
    }
    fn grade_slider(&mut self, live: bool) {
        let Some((source, _)) = &self.pair else {
            return;
        };
        let mut recipe = self.edit().recipe;
        if self.cropping {
            recipe.crop = FULL
        }
        if !live {
            self.preview.reset()
        }
        // Geometry always comes from the unmodified pair. The view keeps its
        // full extent while lower-resolution frames are being displayed.
        self.rendered = Some(recipe);
        self.preview.submit(GradeRequest {
            source: source.clone(),
            recipe,
            live,
        })
    }
    pub fn sliding(&self) -> bool {
        matches!(self.drag, Some(Drag::Value(..)))
    }
    pub fn cancel_slider(&mut self) {
        if let Some(Drag::Value(i, slide, original)) = self.drag {
            debug_assert_eq!(slide.original, original.recipe.values[i]);
            self.drag = None;
            self.items[self.current].edit = original;
            self.grade_slider(false);
        }
    }
    fn record(&mut self, change: Changes) {
        if change.is_empty() {
            return;
        }
        self.dirty = true;
        self.undo.push(change);
        self.redo.clear();
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        if !self.matches(self.current, self.filter) {
            self.filter = 0;
        }
        self.render()
    }
    fn set(&mut self, new: Edit) {
        let old = self.edit();
        if old == new {
            return;
        }
        self.items[self.current].edit = new;
        self.record(vec![(self.current, old)]);
    }
    fn history(&mut self, redo: bool) {
        let Some(mut list) = (if redo { &mut self.redo } else { &mut self.undo }).pop() else {
            return;
        };
        for (i, e) in &mut list {
            std::mem::swap(&mut self.items[*i].edit, e)
        }
        self.dirty = true;
        let to = if list.len() == 1 {
            list[0].0
        } else {
            self.current
        };
        if !self.matches(to, self.filter) {
            self.filter = 0
        }
        if to != self.current {
            self.select(to)
        } else {
            self.render()
        }
        (if redo { &mut self.undo } else { &mut self.redo }).push(list)
    }
    fn sync(&mut self, scope: usize) {
        let values = self.edit().recipe.values;
        let mut changes = vec![];
        for i in self.group(scope) {
            let edit = &mut self.items[i].edit;
            if edit.recipe.values != values {
                changes.push((i, *edit));
                edit.recipe.values = values;
            }
        }
        self.status = format!("Synced adjustments to {} photos", changes.len());
        self.record(changes)
    }
    fn save(&mut self, ask: bool) -> Result<bool> {
        let Some(p) = (if ask || self.catalog.is_none() {
            io::choose(self.h, true, "rphoto")
        } else {
            self.catalog.clone()
        }) else {
            return Ok(false);
        };
        files::save(&p, &self.items, self.current)?;
        files::remember(&mut self.recent, &p);
        self.catalog = Some(p);
        self.dirty = false;
        self.status = "Catalog saved".into();
        Ok(true)
    }
    pub fn leave(&mut self) -> Result<bool> {
        if self.batch.is_some() {
            self.status = "Wait for the export to finish or cancel it first.".into();
            return Ok(false);
        }
        if !self.dirty {
            return Ok(true);
        }
        match message(self.h, "Save changes to this catalog before closing?", 0x23) {
            6 => self.save(false),
            7 => Ok(true),
            _ => Ok(false),
        }
    }
    fn clear(&mut self) {
        self.current = 0;
        self.items.clear();
        self.catalog = None;
        self.dirty = false;
        self.undo.clear();
        self.redo.clear();
        self.base = None;
        self.pair = None;
        self.preview.reset();
        self.rendered = None;
        self.tiles.clear();
        self.wheel = Default::default();
        self.thumbs.clear();
        self.pending = None;
        self.library = false;
        self.filter = 0;
        self.compare = 0;
        self.drag = None;
        self.over = None;
        self.exporting = false;
        self.balance = false;
        self.cropping = false;
        self.status.clear();
    }
    pub fn drop_paths(&mut self, paths: Vec<PathBuf>) -> Result<()> {
        if !self.exporting {
            self.add(paths)?
        }
        Ok(())
    }
    pub fn add(&mut self, paths: Vec<PathBuf>) -> Result<()> {
        if paths.is_empty() {
            return Ok(());
        }
        if paths.iter().any(|p| io::extension(p) == "rphoto") {
            if paths.len() != 1 {
                return Err("Open one catalog at a time.".into());
            }
            let p = &paths[0];
            if !self.leave()? {
                return Ok(());
            }
            let (items, i) = files::load(p)?;
            self.clear();
            self.items = items;
            self.catalog = Some(p.clone());
            files::remember(&mut self.recent, p);
            self.select(i);
        } else {
            let added = files::expand(paths, &self.items)?;
            let first = self.items.len();
            self.filter = 0;
            self.library = added.len() > 1;
            self.items.extend(added);
            self.select(first);
            self.dirty = true;
        }
        Ok(())
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<A> {
        self.targets
            .iter()
            .rev()
            .find(|(r, a)| r.has(x, y) || (matches!(a, Slider(_)) && controls::hit(*r, x, y)))
            .map(|(_, a)| *a)
    }
    fn step(&mut self, n: i32) {
        let list = self.list(self.filter);
        if let Some(idx) = list.iter().position(|i| *i == self.current) {
            let i = list[(idx as i32 + n).clamp(0, list.len() as i32 - 1) as usize];
            if self.current != i {
                self.select(i)
            }
        }
    }
    fn export(&mut self, path: PathBuf) -> Result<()> {
        let jobs: Vec<_> = self
            .group(self.scope)
            .iter()
            .map(|i| self.items[*i].clone())
            .collect();
        if jobs.is_empty() {
            return Err("There are no photos in this selection.".into());
        }
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let dest = path.clone();
        let cancel = stop.clone();
        let formats = self.formats;
        let total = jobs.len() * formats.iter().filter(|v| **v).count();
        if total == 0 {
            return Err("Choose at least one export recipe.".into());
        }
        std::thread::Builder::new()
            .name("Photo export".into())
            .spawn(move || {
                'queue: for item in jobs {
                    let mut rendered = None;
                    for (format, enabled) in formats.iter().enumerate() {
                        if !enabled {
                            continue;
                        }
                        if cancel.load(Ordering::Relaxed) {
                            break 'queue;
                        }
                        let res = files::output(&item, &dest, format, &mut rendered).map_err(|e| {
                            format!(
                                "{} / {} — {e}",
                                files::name(&item.path),
                                files::FORMATS[format]
                            )
                        });
                        if tx.send(Progress::File(res)).is_err() {
                            return;
                        }
                    }
                }
                let _ = tx.send(Progress::Done);
            })
            .map_err(|e| e.to_string())?;
        self.batch = Some(Batch {
            total,
            rx,
            stop,
            ok: 0,
            bad: 0,
            error: String::new(),
            folder: path,
        });
        self.exporting = false;
        Ok(())
    }
    pub fn tick(&mut self) -> bool {
        let mut redraw = false;
        if let Some(b) = &mut self.batch {
            loop {
                match b.rx.try_recv() {
                    Ok(Progress::File(Ok(_))) => {
                        b.ok += 1;
                        redraw = true
                    }
                    Ok(Progress::File(Err(e))) => {
                        if b.bad == 0 {
                            b.error = e
                        };
                        b.bad += 1;
                        redraw = true
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    done => {
                        let summary = format!(
                            "Exported {} of {}   /   {}",
                            b.ok,
                            b.total,
                            b.folder.display()
                        );
                        if b.bad > 0 || done.is_err() {
                            message(
                                self.h,
                                &format!("{summary}\n{} failed. {}", b.bad, b.error),
                                0x30,
                            );
                        }
                        self.status = summary;
                        self.batch = None;
                        redraw = true;
                        break;
                    }
                }
            }
        }
        if let Some(p) = &self.pending {
            let result = match p.rx.try_recv() {
                Ok(o) => o,
                Err(mpsc::TryRecvError::Empty) => return redraw,
                Err(_) => None,
            };
            self.tiles.remove(&p.index);
            self.thumbs.insert(p.index, result);
            self.pending = None;
            redraw = true
        }
        if self.thumbs.len() > self.visible.len() + 60 {
            self.thumbs
                .retain(|i, _| self.visible.contains(i) || *i == self.current)
        }
        self.tiles
            .retain(|i, _| self.visible.contains(i) || *i == self.current);
        if let Some(&index) = self
            .visible
            .iter()
            .find(|i| **i < self.items.len() && !self.thumbs.contains_key(i))
        {
            let path = self.items[index].path.clone();
            let (tx, rx) = mpsc::channel();
            self.pending = Some(Thumbnail { index, rx });
            std::thread::spawn(move || {
                let _codecs = io::Codecs::start();
                let _ = tx.send(files::decode(&path, 240).ok().map(|f| f.image));
            });
        }
        redraw
    }
    pub fn shortcut(&self, k: usize, ctrl: bool, shift: bool) -> Option<A> {
        if self.exporting {
            return match k {
                27 => Some(Cancel),
                13 => Some(StartExport),
                _ => None,
            };
        }
        if k == 112 {
            return Some(Help);
        }
        if ctrl {
            match k {
                79 => return Some(Open),
                73 => return Some(Import),
                78 => return Some(Folder),
                _ => (),
            }
        }
        if self.items.is_empty() {
            return None;
        }
        Some(if ctrl {
            match k {
                83 => Save(shift),
                68 => Canvas,
                69 => Export,
                90 => Undo(shift),
                89 => Undo(true),
                67 => Copy,
                86 => Paste,
                87 => Home,
                _ => return None,
            }
        } else {
            match k {
                71 => Library(true),
                68 | 13 => Library(false),
                37 => Step(-1),
                39 => Step(1),
                38 => Step(-self.columns),
                40 => Step(self.columns),
                48..=53 => Rate((k - 48) as u8),
                80 => Flag(1),
                88 => Flag(-1),
                85 => Flag(0),
                89 => Compare(1),
                220 => Compare(2),
                82 => Crop,
                87 => Balance,
                32 => Zoom,
                27 => Cancel,
                _ => return None,
            }
        })
    }
    fn canvas(&mut self) -> Result<()> {
        let base = std::env::current_exe().map_err(|e| e.to_string())?;
        let dir = base.parent().ok_or("No application directory.")?;
        let exe = [
            #[cfg(target_os = "linux")]
            dir.join("renart-canvas"),
            #[cfg(windows)]
            dir.join("../Canvas/RenART-Canvas.exe"),
            #[cfg(windows)]
            dir.join("renart-canvas.exe"),
        ]
        .into_iter()
        .find(|p| p.is_file())
        .ok_or("Extract both apps to open in Canvas.")?;
        let Some(dest) = files::folder(self.h, "Save a new rendered PNG for Canvas") else {
            return Ok(());
        };
        let item = &self.items[self.current];
        let frame = self
            .base
            .as_ref()
            .ok_or("Please locate the original first.")?;
        let (w, h) = frame.size;
        if renart_core::area(w, h).is_err() {
            return Err(
                "This source exceeds Canvas size limits. Export a 2048 px JPEG to open in Canvas."
                    .into(),
            );
        }
        let path = files::export(item, &dest, 2)?;
        std::process::Command::new(exe)
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
        self.status = "Saved a PNG and sent it to Canvas".into();
        Ok(())
    }
    pub fn action(&mut self, a: A, x: i32, y: i32, dbl: bool) -> Result<()> {
        if self.exporting && !matches!(a, Scope(_) | Format(_) | StartExport | Cancel) {
            return Ok(());
        }
        if self.items.is_empty() && !matches!(a, Recent(_) | Help | Import | Open | Folder) {
            return Ok(());
        }
        self.status.clear();
        match a {
            Home => {
                if self.leave()? {
                    self.clear()
                }
            }
            Open => {
                if let Some(p) = io::choose(self.h, false, "photo") {
                    self.add(vec![p])?
                }
            }
            Folder => {
                if let Some(p) = files::folder(self.h, "Import photographs in this folder") {
                    self.add(vec![p])?
                }
            }
            Import => self.add(files::choose(self.h))?,
            Recent(i) => {
                if let Some(p) = self.recent.get(i) {
                    self.add(vec![p.clone()])?
                }
            }
            Save(ask) => {
                self.save(ask)?;
            }
            Library(grid) => {
                self.library = grid;
                self.cropping = false;
                self.balance = false;
                self.render()
            }
            Pick(i) => {
                if i < self.items.len() {
                    if self.current != i {
                        self.select(i)
                    }
                    if dbl {
                        self.library = false
                    }
                }
            }
            Undo(redo) => self.history(redo),
            Step(delta) => self.step(delta),
            Rate(n) => self.set(Edit {
                stars: n,
                ..self.edit()
            }),
            Flag(f) => self.set(Edit {
                flag: f,
                ..self.edit()
            }),
            Filter(f) => {
                let list = self.list(f);
                if let Some(i) = list.first() {
                    self.filter = f;
                    if !list.contains(&self.current) {
                        self.select(*i)
                    }
                } else {
                    self.status = "No matching photos".into()
                }
            }
            Export => {
                if let Some(b) = &self.batch {
                    b.stop.store(true, Ordering::Relaxed);
                    self.status = "Stopping after this file".into()
                } else {
                    self.exporting = true;
                    self.scope = 0
                }
            }
            Scope(i) => self.scope = i,
            Format(i) => self.formats[i] = !self.formats[i],
            StartExport => {
                if !self.formats.contains(&true) {
                    return Err("Choose at least one export recipe.".into());
                }
                if self.group(self.scope).is_empty() {
                    return Err("Choose a group with at least one photo.".into());
                }
                if let Some(dest) = files::folder(self.h, "Export new copies to this folder") {
                    self.export(dest)?
                }
            }
            Cancel => {
                if self.exporting {
                    self.exporting = false
                } else {
                    self.balance = false;
                    self.cropping = false;
                    self.zoom = false;
                    self.compare = 0;
                    self.render()
                }
            }
            Copy => {
                self.copied = Some(self.edit().recipe.values);
                self.status = "Copied tone and color settings".into()
            }
            Paste | Preset(_) | Auto | Reset | Mirror | Rotate | Xmp => {
                let mut e = self.edit();
                let r = &mut e.recipe;
                match a {
                    Paste => {
                        r.values = self.copied.ok_or("Copy adjustments from a photo first.")?
                    }
                    Preset(i) => r.values = PRESETS[i].1,
                    Auto => r.auto(&self.pair.as_ref().ok_or("No preview available.")?.0),
                    Reset => *r = Recipe::default(),
                    Mirror => r.mirror(),
                    Rotate => r.rotate(),
                    Xmp => {
                        if let Some(p) = io::choose(self.h, false, "xmp") {
                            e = e.apply_xmp(&files::read_text(&p, 2 << 20)?)?
                        }
                    }
                    _ => unreachable!(),
                }
                self.cropping = false;
                self.compare = 0;
                self.set(e);
                self.render();
            }
            Sync => {
                if let Some(i) = popup(
                    self.h,
                    x,
                    y,
                    &[
                        "Sync tone and color to picks",
                        "Sync to filtered photos",
                        "Sync to entire catalog",
                    ],
                ) {
                    self.sync(i + 1)
                }
            }
            Compare(mode) => {
                self.library = false;
                self.cropping = false;
                self.balance = false;
                self.compare = if self.compare == mode { 0 } else { mode };
                self.render()
            }
            Zoom => {
                self.library = false;
                self.zoom = !self.zoom;
                self.pan = (0, 0);
                self.cropping = false;
                self.render()
            }
            Balance => {
                self.library = false;
                self.balance = !self.balance;
                self.cropping = false;
                self.compare = 0;
                self.render()
            }
            Crop => {
                self.library = false;
                self.compare = 0;
                self.zoom = false;
                self.balance = false;
                if self.cropping {
                    self.cropping = false
                } else {
                    let mode = if x < 0 {
                        Some(0)
                    } else {
                        popup(
                            self.h,
                            x,
                            y,
                            &[
                                "Draw crop on photo",
                                "Original framing",
                                "Square   1:1",
                                "Portrait   4:5",
                                "Landscape   3:2",
                                "Wide   16:9",
                                "Vertical   9:16",
                            ],
                        )
                    };
                    if let Some(m) = mode {
                        if m == 0 {
                            self.cropping = true
                        } else {
                            let mut e = self.edit();
                            let mut crop = FULL;
                            if m > 1 {
                                let (w, h) = self.base.as_ref().ok_or("No source available.")?.size;
                                let (w, h) = e.recipe.oriented(w, h);
                                let ratio =
                                    [1., 0.8, 1.5, 16. / 9., 9. / 16.][m - 2] * h as f32 / w as f32;
                                let dx = (5000. * (1. - ratio.min(1.))).round().min(4999.) as u16;
                                let dy =
                                    (5000. * (1. - (1. / ratio).min(1.))).round().min(4999.) as u16;
                                crop = [dx, dy, 10000 - dx, 10000 - dy]
                            }
                            e.recipe.crop = crop;
                            self.set(e)
                        }
                    }
                }
                self.render()
            }
            Relink => {
                let list = files::choose(self.h);
                if list.is_empty() {
                    return Ok(());
                }
                if list.len() != 1 {
                    return Err("Choose one replacement photo.".into());
                }
                let mut paths = files::expand(list, &[])?;
                let p = paths.remove(0).path;
                files::decode(&p, 240)?;
                self.items[self.current].path = p;
                self.dirty = true;
                self.select(self.current)
            }
            Canvas => self.canvas()?,
            Number(_) => (), // Native numeric fields are hosted by the desktop adapter.
            Slider(i) => {
                let rect = self
                    .targets
                    .iter()
                    .find(|(_, action)| *action == a)
                    .map(|p| p.0)
                    .ok_or("Control unavailable")?;
                if self.compare == 2 {
                    self.compare = 0
                }
                if dbl {
                    self.set_value(i, 0)
                } else {
                    let m = limit(i);
                    let knob = Slide::new(rect, self.edit().recipe.values[i], -m, m);
                    self.preview.reset();
                    self.drag = Some(Drag::Value(i, knob, self.edit()));
                    self.motion(x, y)
                }
            }
            Image => {
                let r = self.photo;
                if self.balance {
                    let raw = &self.pair.as_ref().unwrap().0;
                    let point = raw.scaled(
                        (x - r.l) as u32,
                        (y - r.t) as u32,
                        r.w() as u32,
                        r.h() as u32,
                    );
                    let mut e = self.edit();
                    e.recipe.neutralize(point);
                    self.balance = false;
                    self.set(e);
                } else if self.cropping {
                    self.drag = Some(Drag::Box(x, y, x, y))
                } else if dbl {
                    self.zoom = !self.zoom;
                    self.pan = (0, 0)
                } else if self.compare == 1 {
                    self.drag = Some(Drag::Divider);
                    self.motion(x, y)
                } else if self.zoom {
                    self.drag = Some(Drag::Pan(x - self.pan.0, y - self.pan.1))
                }
            }
            Help => {
                message(self.h,"RenART Photo   /   0.11.0\n\nCtrl+I   Add photos       Ctrl+N   Import folder\nCtrl+O   Open catalog or image       Ctrl+W   Home\nCtrl+S   Save catalog       Ctrl+Shift+S   Save as\nCtrl+E   Export copies       Ctrl+Z / Y   Undo / redo\n\nG   Library       D   Develop       Arrows   Navigate\nP   Pick       X   Reject       U   Unflag       0–5   Rate\nY   Drag comparison divider       \\   Before\nR   Draw crop       W   Sample neutral gray       Esc   Cancel\nSpace   Zoom preview       Drag to pan when zoomed\nCtrl+C / V   Copy / paste adjustments\nShift-drag   Fine control       Ctrl+wheel   One step\nClick numbers for exact values. Double-click a track to reset it.\nCtrl+D   Send a rendered copy to Canvas\n\nCatalogs reference originals. Keep the files in place.",0x40);
            }
        }
        Ok(())
    }
    pub fn nudge(&mut self, i: usize, delta: i16) {
        let n = self.wheel.ticks((self.current, i), delta);
        if n == 0 || self.items.is_empty() {
            return;
        }
        let old = self.edit();
        let v = (old.recipe.values[i] + n).clamp(-limit(i), limit(i));
        self.set_value(i, v)
    }
    fn set_value(&mut self, i: usize, v: i16) {
        let old = self.edit();
        if old.recipe.values[i] == v {
            return;
        }
        if self.compare == 2 {
            self.compare = 0
        }
        self.items[self.current].edit.recipe.values[i] = v;
        self.grade_slider(false);
        self.record(vec![(self.current, old)])
    }
    pub fn apply_number(&mut self, i: usize, text: &str) -> Result<()> {
        let n = text
            .trim()
            .replace(',', ".")
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or("Enter a number.")?;
        let scale = if i == 0 { 100.0 } else { 1.0 };
        if n.abs() * scale > limit(i) as f32 {
            return Err(if i == 0 {
                "Use exposure between -4.00 and +4.00."
            } else {
                "Use a value between -100 and +100."
            }
            .into());
        }
        self.set_value(i, (n * scale).round() as i16);
        Ok(())
    }
    pub fn number(&self, i: usize) -> Option<(R, String)> {
        let rect = self.targets.iter().find(|(_, a)| *a == Number(i))?.0;
        let v = self.edit().recipe.values[i];
        Some((
            rect,
            if i == 0 {
                format!("{:.2}", v as f32 / 100.)
            } else {
                v.to_string()
            },
        ))
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn motion(&mut self, x: i32, y: i32) {
        let r = self.photo;
        match self.drag {
            Some(Drag::Value(i, mut slider, old)) => {
                let value = slider.update(x, key(16));
                self.drag = Some(Drag::Value(i, slider, old));
                if self.edit().recipe.values[i] != value {
                    self.items[self.current].edit.recipe.values[i] = value;
                    self.grade_slider(true);
                }
            }
            Some(Drag::Pan(dx, dy)) => self.pan = (x - dx, y - dy),
            Some(Drag::Divider) => self.divider = ((x - r.l) as f32 / r.w() as f32).clamp(0., 1.),
            Some(Drag::Box(l, t, _, _)) => {
                self.drag = Some(Drag::Box(l, t, x.clamp(r.l, r.r), y.clamp(r.t, r.b)))
            }
            None => (),
        }
    }
    pub fn release(&mut self) {
        match self.drag.take() {
            Some(Drag::Value(_, _, old)) => {
                self.grade_slider(false);
                if old != self.edit() {
                    self.record(vec![(self.current, old)])
                }
            }
            Some(Drag::Box(x, y, u, v)) if (x - u).abs() > 5 && (y - v).abs() > 5 => {
                let r = self.photo;
                let fx = |p: i32| ((p - r.l) * 10000 / r.w()).clamp(0, 10000) as u16;
                let fy = |p: i32| ((p - r.t) * 10000 / r.h()).clamp(0, 10000) as u16;
                let mut e = self.edit();
                e.recipe.crop = [fx(x.min(u)), fy(y.min(v)), fx(x.max(u)), fy(y.max(v))];
                self.cropping = false;
                if e.recipe.valid() {
                    self.set(e)
                }
                self.render()
            }
            _ => (),
        }
    }
}
