use crate::{
    art,
    controls::{Preview, Slide, Wheel},
    files, io,
    media::{self, Kind, Packet, Plan},
    sound::Sound,
    win::*,
};
use renart_core::{
    timeline::{
        tc, Sequence, Shot,
        Track::{self, *},
        FORMATS, MAX,
    },
    Image, Result,
};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, Receiver, TryRecvError},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use A::*;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
#[path = "ui.rs"]
mod ui;
pub fn message(h: H, s: &str, f: u32) -> i32 {
    unsafe { MessageBoxW(h, wide(s).as_ptr(), wide("RenART Video").as_ptr(), f) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum A {
    Home,
    New,
    Open,
    Recent(usize),
    Save,
    SaveAs,
    Import,
    Title,
    Music,
    Format,
    Undo,
    Redo,
    Help,
    Export,
    Exchange,
    Play,
    Mute,
    Step(i32),
    Jump(i32),
    Split,
    Remove,
    Copy,
    Move(i32),
    Trim(bool),
    Gain,
    Zoom(i32),
    Seek,
    Grab(Track),
    Edge(Track, bool),
    Reuse(usize),
    Cancel,
    Scroll(i32),
    Place,
}
#[derive(Clone)]
struct Edit {
    seq: Sequence,
    sel: Track,
    frame: i32,
}
struct Drag {
    old: Edit,
    action: A,
    anchor: i32,
    slider: Option<Slide>,
    scale: f64,
}
struct Player {
    rx: Receiver<Result<Packet>>,
    audio: Option<Sound>,
    queue: VecDeque<(i32, Image)>,
    clock: Instant,
    ended: bool,
}
impl Player {
    fn next(&mut self) -> Result<Option<(i32, Image)>> {
        let queued = self.audio.as_mut().map(Sound::queued);
        if queued.is_none() && self.clock.elapsed() < Duration::from_nanos(33_333_333) {
            return Ok(None);
        }
        let mut ready = None;
        if let Some(n) = queued {
            while self.queue.len() > n {
                ready = self.queue.pop_front()
            }
        }
        while self.queue.len() < 4 && !self.ended {
            let p = match self.rx.try_recv() {
                Ok(p) => p?,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.ended = true;
                    break;
                }
            };
            if let Some(device) = self.audio.as_mut() {
                if !device.push(p.samples) {
                    return Err(
                        "The sound output stopped. Mute the monitor to preview silently.".into(),
                    );
                }
                self.queue.push_back((p.frame, p.image))
            } else {
                self.clock += Duration::from_nanos(33_333_333);
                if self.clock.elapsed() > Duration::from_millis(90) {
                    self.clock = Instant::now()
                }
                return Ok(Some((p.frame, p.image)));
            }
        }
        Ok(self.queue.front().cloned().or(ready))
    }
}
struct Exporting {
    rx: Receiver<Result<()>>,
    cancel: Arc<AtomicBool>,
    progress: Arc<AtomicUsize>,
    out: PathBuf,
}
struct Loaded {
    plan: Plan,
    selected: Track,
    project: Option<PathBuf>,
    replace: bool,
}
pub struct App {
    h: H,
    pub splash: bool,
    home: bool,
    ready: bool,
    logo: Image,
    cover: Image,
    recent: Vec<PathBuf>,
    plan: Plan,
    sel: Track,
    frame: i32,
    monitor: Option<Image>,
    preview: Preview<(Plan, i32)>,
    player: Option<Player>,
    muted: bool,
    history: VecDeque<Edit>,
    future: Vec<Edit>,
    saved: Sequence,
    path: Option<PathBuf>,
    loading: Option<Receiver<Result<Loaded>>>,
    exporting: Option<Exporting>,
    pub over: Option<A>,
    targets: Vec<(R, A)>,
    drag: Option<Drag>,
    wheel: Wheel<Track>,
    lanes: R,
    zoom: i32,
    origin: i32,
    scroll: usize,
    status: String,
}
fn read_project(path: &Path) -> Result<Sequence> {
    let text = files::read_text(path, 4 << 20)?;
    let path = std::path::absolute(path).map_err(|e| e.to_string())?;
    let root = path.parent().ok_or("Missing project directory")?;
    let mut q = if io::extension(&path) == "edl" {
        Sequence::read_edl(&text, root)?
    } else {
        Sequence::decode(&text)?
    };
    for shot in q.clips.iter_mut().chain(&mut q.art).chain(&mut q.bed) {
        if shot.path.is_relative() {
            shot.path = root.join(&shot.path)
        }
    }
    Ok(q)
}
fn append(p: &mut Plan, path: PathBuf, action: A, frame: i32) -> Result<Track> {
    let a = p.find(&path)?;
    let mut s = Shot::new(
        path,
        if a.kind == Kind::Still {
            150
        } else {
            a.duration
        },
    );
    let t = if action == Title {
        if a.kind != Kind::Still {
            return Err("Choose a still image, PSD or LYR for the title.".into());
        }
        s.at = frame;
        p.seq.art = Some(s);
        Art
    } else if a.kind == Kind::Sound {
        s.at = frame;
        s.gain = 60;
        p.seq.bed = Some(s);
        Bed
    } else {
        p.seq.clips.push(s);
        Cut(p.seq.clips.len() - 1)
    };
    p.verify()?;
    Ok(t)
}
fn load(
    mut plan: Plan,
    paths: Vec<PathBuf>,
    action: A,
    frame: i32,
    project: Option<PathBuf>,
) -> Result<Loaded> {
    let _codec = io::Codecs::start()?;
    let replace = project.is_some();
    let mut selected = Cut(0);
    let sources = if let Some(file) = &project {
        plan = Plan {
            seq: read_project(file)?,
            bin: vec![],
        };
        plan.seq.shots().map(|s| s.path.clone()).collect()
    } else {
        paths
    };
    for path in sources {
        let path = std::path::absolute(path).map_err(|e| e.to_string())?;
        if plan.find(&path).is_err() {
            if plan.bin.len() >= 80 {
                return Err("A project can reference up to 80 media items in this session.".into());
            }
            plan.bin.push(media::probe(path.clone())?)
        }
        if !replace {
            selected = append(&mut plan, path, action, frame)?
        }
    }
    plan.verify()?;
    Ok(Loaded {
        plan,
        selected,
        project,
        replace,
    })
}
pub fn render(path: &Path, out: &Path) -> Result<()> {
    if out.exists() {
        return Err("Choose a new destination.".into());
    }
    let loaded = load(Plan::default(), vec![], Open, 0, Some(path.to_owned()))?;
    loaded
        .plan
        .export(out, &AtomicBool::new(false), &AtomicUsize::new(0))
}
impl App {
    pub fn new(h: H) -> Result<Self> {
        Ok(Self {
            h,
            splash: true,
            home: true,
            ready: media::installed(),
            logo: io::memory_image(include_bytes!("../../../icons/Video.png"))?,
            cover: art::shutter()?,
            recent: files::recent("Video", "rvideo"),
            plan: Plan::default(),
            sel: Cut(0),
            frame: 0,
            monitor: None,
            preview: Preview::new(h, |(plan, f): (Plan, i32)| {
                plan.frame(f)
                    .unwrap_or_else(|_| Image::new(1, 1, 0xff000000).unwrap())
            })?,
            player: None,
            muted: false,
            history: VecDeque::new(),
            future: vec![],
            saved: Sequence::default(),
            path: None,
            loading: None,
            exporting: None,
            over: None,
            targets: vec![],
            drag: None,
            wheel: Wheel::default(),
            lanes: R::default(),
            zoom: 1,
            origin: 0,
            scroll: 0,
            status: "Import media or drop files to start editing.".into(),
        })
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<A> {
        self.targets
            .iter()
            .rev()
            .find(|(r, a)| {
                if *a == Gain {
                    crate::controls::hit(*r, x, y)
                } else {
                    r.has(x, y)
                }
            })
            .map(|v| v.1)
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    fn current(&self) -> Edit {
        Edit {
            seq: self.plan.seq.clone(),
            sel: self.sel,
            frame: self.frame,
        }
    }
    fn restore(&mut self, edit: Edit) {
        self.plan.seq = edit.seq;
        self.sel = edit.sel;
        self.frame = edit.frame;
        self.refresh()
    }
    fn changed(&mut self, old: Edit) {
        if old.seq != self.plan.seq {
            if self.history.len() >= 100 {
                self.history.pop_front();
            }
            self.history.push_back(old);
            self.future.clear();
        }
        self.refresh()
    }
    fn max_frame(&self) -> i32 {
        (self.plan.seq.total() - 1).max(0)
    }
    fn span(&self) -> i32 {
        (self.plan.seq.total().max(90) / self.zoom).max(30)
    }
    fn keep_in_view(&mut self) {
        self.frame = self.frame.clamp(0, self.max_frame());
        let w = self.span();
        if self.frame < self.origin || self.frame >= self.origin + w {
            self.origin = self.frame - w / 3
        }
        self.origin = self.origin.clamp(0, (self.plan.seq.total() - w).max(0))
    }
    fn request(&mut self) {
        if self.plan.seq.total() > 0 {
            self.preview.submit((self.plan.clone(), self.frame))
        } else {
            self.monitor = None
        }
    }
    fn refresh(&mut self) {
        self.player = None;
        self.keep_in_view();
        self.preview.reset();
        self.request()
    }
    pub fn tick(&mut self) -> Result<bool> {
        let mut draw = false;
        if let Some(rx) = &self.loading {
            match rx.try_recv() {
                Ok(r) => {
                    self.loading = None;
                    let job = r?;
                    let edit = self.current();
                    if job.replace {
                        self.clear();
                        self.path = job.project.filter(|p| io::extension(p) == "rvideo");
                        if let Some(p) = &self.path {
                            self.saved = job.plan.seq.clone();
                            files::remember("Video", &mut self.recent, p)
                        }
                    }
                    self.home = false;
                    self.sel = job.selected;
                    self.plan = job.plan;
                    self.status =
                        "Space  Play     •     S  Split     •     Drag a clip edge to trim".into();
                    if job.replace {
                        self.refresh()
                    } else {
                        self.changed(edit)
                    }
                    draw = true
                }
                Err(TryRecvError::Disconnected) => {
                    self.loading = None;
                    return Err("Import stopped unexpectedly.".into());
                }
                _ => (),
            }
        }
        if let Some(job) = &self.exporting {
            match job.rx.try_recv() {
                Ok(r) => {
                    let name = files::name(&job.out);
                    self.exporting = None;
                    r?;
                    self.status = format!("Exported {name}");
                    draw = true
                }
                Err(TryRecvError::Disconnected) => {
                    self.exporting = None;
                    return Err("The export worker stopped.".into());
                }
                _ => {
                    let f = job.progress.load(Ordering::Relaxed);
                    let msg = format!("Rendering {} of {} frames", f, self.plan.seq.total());
                    draw = draw || msg != self.status;
                    self.status = msg
                }
            }
        }
        if let Some(p) = &mut self.player {
            match p.next() {
                Ok(Some((f, img))) => {
                    draw = f != self.frame || self.monitor.is_none();
                    self.frame = f;
                    self.monitor = Some(img)
                }
                Err(e) => {
                    self.player = None;
                    return Err(e);
                }
                _ => (),
            }
            if p.ended && p.queue.is_empty() {
                self.player = None;
                draw = true
            }
            self.keep_in_view()
        } else if let Some(i) = self.preview.take() {
            if i.w == 1 {
                self.status = "Preview unavailable. Check the source media and FFmpeg.".into();
                self.monitor = None
            } else {
                self.monitor = Some(i)
            }
            draw = true
        }
        Ok(draw)
    }
    fn clear(&mut self) {
        self.plan = Plan::default();
        self.saved = Sequence::default();
        self.path = None;
        self.history.clear();
        self.future.clear();
        self.sel = Cut(0);
        self.frame = 0;
        self.scroll = 0;
        self.origin = 0;
        self.zoom = 1;
        self.over = None;
        self.refresh();
        self.status = "Drop footage here, or choose Import.".into()
    }
    fn busy(&self) -> bool {
        self.loading.is_some() || self.exporting.is_some()
    }
    pub fn leave(&mut self) -> Result<bool> {
        self.player = None;
        if self.busy() {
            self.status = "Wait for import to finish or cancel export first.".into();
            return Ok(false);
        }
        if self.saved == self.plan.seq {
            return Ok(true);
        }
        match message(
            self.h,
            "Save changes to this video project before leaving?",
            0x23,
        ) {
            6 => self.save(false),
            7 => Ok(true),
            _ => Ok(false),
        }
    }
    fn save(&mut self, as_copy: bool) -> Result<bool> {
        let Some(p) = self
            .path
            .clone()
            .filter(|_| !as_copy)
            .or_else(|| io::choose(self.h, true, "rvideo"))
        else {
            return Ok(false);
        };
        files::write(&p, &self.plan.seq.encode()?, "rvideo")?;
        files::remember("Video", &mut self.recent, &p);
        self.path = Some(p);
        self.saved = self.plan.seq.clone();
        self.status = "Project saved. Keep all source files in place.".into();
        Ok(true)
    }
    pub fn add(&mut self, paths: Vec<PathBuf>, action: A) -> Result<()> {
        if paths.is_empty() || self.busy() || self.dragging() {
            return Ok(());
        }
        self.player = None;
        if !self.ready {
            self.ready = media::installed();
            if !self.ready {
                return Err(media::NEED.into());
            }
        }
        let project = paths
            .iter()
            .find(|p| matches!(io::extension(p).as_str(), "rvideo" | "edl"))
            .cloned();
        if project.is_some() {
            if paths.len() != 1 {
                return Err("Open one project at a time.".into());
            }
            if !self.leave()? {
                return Ok(());
            }
        } else {
            let audio = paths
                .iter()
                .filter(|p| media::kind(p) == Ok(Kind::Sound))
                .count();
            if audio > 1 {
                return Err("Choose one soundtrack for A2.".into());
            }
            if (action == Title || action == Music) && paths.len() != 1 {
                return Err("Choose one item for this track.".into());
            }
            if action == Music && audio != 1 {
                return Err("Choose an audio file for A2.".into());
            }
            if ((audio > 0 && self.plan.seq.bed.is_some())
                || (action == Title && self.plan.seq.art.is_some()))
                && message(self.h, "Replace the existing item on this track?", 0x24) != 6
            {
                return Ok(());
            }
        }
        let plan = self.plan.clone();
        let frame = self.frame;
        let (tx, rx) = mpsc::channel();
        self.loading = Some(rx);
        thread::spawn(move || {
            let _ = tx.send(load(plan, paths, action, frame, project));
        });
        Ok(())
    }
    fn start_export(&mut self) -> Result<()> {
        if self.plan.seq.total() == 0 {
            return Err("Add a video clip or still to V1 before exporting.".into());
        }
        let Some(out) = io::choose(self.h, true, "mp4") else {
            return Ok(());
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(AtomicUsize::new(0));
        let (tx, rx) = mpsc::channel();
        self.exporting = Some(Exporting {
            rx,
            cancel: cancel.clone(),
            progress: progress.clone(),
            out: out.clone(),
        });
        let p = self.plan.clone();
        thread::spawn(move || {
            let _ = tx.send(p.export(&out, &cancel, &progress));
        });
        Ok(())
    }
    fn pick(&mut self, act: A) -> Result<()> {
        let paths = match act {
            Open => io::choose(self.h, false, "video").into_iter().collect(),
            Recent(i) => self.recent.get(i).cloned().into_iter().collect(),
            Title => files::choose(self.h, "Title artwork", media::STILLS),
            Music => files::choose(self.h, "Music or narration", media::MUSIC),
            _ => files::choose(
                self.h,
                "Footage, pictures and sound",
                &format!("{};{};{}", media::MOVIES, media::STILLS, media::MUSIC),
            ),
        };
        self.add(paths, act)
    }
    fn slider(&self) -> Option<Slide> {
        let r = self.targets.iter().find(|(_, a)| *a == Gain)?.0;
        Some(Slide::new(
            r,
            self.plan.seq.get(self.sel)?.gain,
            0,
            if self.sel == Art { 100 } else { 200 },
        ))
    }
    pub fn nudge(&mut self, d: i16) {
        if self.busy() || self.home {
            return;
        }
        let n = self.wheel.ticks(self.sel, d);
        if n == 0 {
            return;
        }
        let old = self.current();
        if let Some(s) = self.plan.seq.get_mut(self.sel) {
            s.gain = (s.gain + n).clamp(0, if self.sel == Art { 100 } else { 200 });
            self.changed(old)
        }
    }
    fn reorder(&mut self, idx: usize, dest: usize) {
        let s = self.plan.seq.clips.remove(idx);
        self.plan.seq.clips.insert(dest, s);
        self.sel = Cut(dest);
        self.frame = self.plan.seq.start(dest)
    }
    fn trim(&mut self, t: Track, left: bool, delta: i32) {
        let q = &mut self.plan.seq;
        let Some(s) = q.get_mut(t) else { return };
        let Some(info) = self.plan.bin.iter().find(|a| a.path == s.path) else {
            return;
        };
        if t == Art && left {
            let n = delta.clamp(-s.at, s.len - 1);
            s.at += n;
            s.len -= n
        } else {
            s.trim(left, delta, info.duration, !matches!(t, Cut(_)))
        }
        let off = if left { 0 } else { s.len - 1 };
        self.frame = match t {
            Cut(i) => q.start(i),
            _ => s.at,
        } + off;
        self.frame = self.frame.clamp(0, self.max_frame())
    }
    pub fn motion(&mut self, x: i32) {
        let end_frame = self.max_frame();
        let Some(d) = &mut self.drag else { return };
        let delta = (((x - d.anchor) as f64) * d.scale).round() as i32;
        let act = d.action;
        match act {
            Gain => {
                let Some(slider) = d.slider.as_mut() else {
                    return;
                };
                debug_assert_eq!(
                    d.old.seq.get(self.sel).map(|s| s.gain),
                    Some(slider.original)
                );
                let value = slider.update(x, key(16));
                if let Some(s) = self.plan.seq.get_mut(self.sel) {
                    s.gain = value
                }
                if self.sel != Art {
                    return;
                }
            }
            Seek => {
                self.frame = (self.origin + (((x - self.lanes.l) as f64) * d.scale).floor() as i32)
                    .clamp(0, end_frame);
            }
            Edge(t, left) => {
                self.plan.seq = d.old.seq.clone();
                self.trim(t, left, delta)
            }
            Grab(t) => {
                let f = (self.origin + (((x - self.lanes.l) as f64) * d.scale) as i32)
                    .clamp(0, end_frame);
                let moved = (x - d.anchor).abs() > 4;
                self.plan.seq = d.old.seq.clone();
                self.sel = t;
                if let Cut(i) = t {
                    if moved {
                        if let Some((j, _)) = self.plan.seq.locate(f) {
                            self.reorder(i, j)
                        }
                    } else {
                        self.frame = f
                    }
                } else if let Some(s) = self.plan.seq.get_mut(t) {
                    if moved {
                        s.at = (d.old.seq.get(t).unwrap().at + delta).clamp(0, end_frame);
                        self.frame = s.at
                    } else {
                        self.frame = f
                    }
                }
            }
            _ => return,
        }
        self.request()
    }
    pub fn release(&mut self, cancel: bool) {
        if let Some(d) = self.drag.take() {
            if cancel || self.plan.verify().is_err() {
                self.restore(d.old)
            } else {
                self.changed(d.old)
            }
        }
    }
    pub fn shortcut(&self, k: usize, ctrl: bool, shift: bool) -> Option<A> {
        if k == 112 {
            return Some(Help);
        }
        if k == 27 {
            return Some(Cancel);
        }
        if ctrl {
            return match k {
                78 => Some(New),
                79 => Some(Open),
                73 => Some(Import),
                83 => Some(if shift { SaveAs } else { Save }),
                69 => Some(Export),
                90 => Some(if shift { Redo } else { Undo }),
                89 => Some(Redo),
                68 => Some(Copy),
                87 => Some(Home),
                _ => None,
            };
        }
        if self.home {
            return None;
        }
        match k {
            32 => Some(Play),
            83 => Some(Split),
            77 => Some(Mute),
            73 => Some(Trim(true)),
            79 => Some(Trim(false)),
            46 | 8 => Some(Remove),
            37 | 39 => Some(Step(
                (if k == 37 { -1 } else { 1 }) * if shift { 30 } else { 1 },
            )),
            36 => Some(Step(-MAX)),
            35 => Some(Step(MAX)),
            38 => Some(Jump(-1)),
            40 => Some(Jump(1)),
            187 => Some(Zoom(1)),
            189 => Some(Zoom(-1)),
            48 => Some(Zoom(0)),
            _ => None,
        }
    }
    pub fn action(&mut self, a: A, x: i32, y: i32, double: bool) -> Result<()> {
        if self.busy() {
            if a == Cancel {
                if let Some(j) = &self.exporting {
                    j.cancel.store(true, Ordering::Relaxed)
                }
            }
            return Ok(());
        }
        if double && !matches!(a, Gain | Grab(_)) {
            return Ok(());
        }
        if a != Play {
            self.player = None
        }
        match a {
            Help => {
                message(self.h, HELP, 0x40);
                return Ok(());
            }
            Home | New => {
                if self.leave()? {
                    self.clear();
                    self.home = a == Home
                }
                return Ok(());
            }
            Import | Open | Title | Music | Recent(_) => return self.pick(a),
            _ if self.home => return Ok(()),
            Save | SaveAs => return self.save(a == SaveAs).map(|_| ()),
            Export => return self.start_export(),
            Exchange => {
                if self.plan.seq.total() == 0 {
                    return Err("Add picture cuts before exporting a timeline.".into());
                }
                if let Some(choice) = popup(
                    self.h,
                    x,
                    y,
                    &["CMX 3600 EDL   •   V1 cuts", "OpenTimelineIO   •   V1 cuts"],
                ) {
                    let ext = ["edl", "otio"][choice];
                    if let Some(p) = io::choose(self.h, true, ext) {
                        let data = if choice == 0 {
                            self.plan.seq.edl()?
                        } else {
                            self.plan.seq.otio()?
                        };
                        files::write(&p, &data, ext)?;
                        self.status =
                            "Exported picture cuts only. Use Save to keep all tracks.".into()
                    }
                }
                return Ok(());
            }
            Play => {
                if self.player.take().is_some() || self.plan.seq.total() == 0 {
                    return Ok(());
                }
                if self.frame >= self.max_frame() {
                    self.frame = 0
                }
                self.preview.reset();
                let audio = if self.muted { None } else { Sound::open() };
                if audio.is_none() && !self.muted {
                    self.status = "No audio device. Previewing silently.".into()
                }
                let rx = media::play(self.plan.clone(), self.frame, audio.is_none())?;
                self.player = Some(Player {
                    rx,
                    clock: Instant::now() - Duration::from_millis(34),
                    audio,
                    queue: VecDeque::new(),
                    ended: false,
                });
                return Ok(());
            }
            Mute => {
                self.muted = !self.muted;
                self.status = "Monitor mute does not affect export.".into();
                return Ok(());
            }
            Undo | Redo => {
                let old = self.current();
                let prev = if a == Undo {
                    self.history.pop_back()
                } else {
                    self.future.pop()
                };
                if let Some(p) = prev {
                    if a == Undo {
                        self.future.push(old)
                    } else {
                        self.history.push_back(old)
                    }
                    self.restore(p)
                }
                return Ok(());
            }
            Scroll(d) => {
                self.scroll = (self.scroll as i32 + d)
                    .clamp(0, (self.plan.bin.len() as i32 - 1).max(0))
                    as usize;
                return Ok(());
            }
            Step(n) => {
                self.frame += n;
                self.refresh();
                return Ok(());
            }
            Jump(n) => {
                if n > 0 {
                    if let Some((i, _)) = self.plan.seq.locate(self.frame) {
                        self.frame = self.plan.seq.start(i + 1)
                    }
                } else if let Some((i, _)) = self.plan.seq.locate(self.frame - 1) {
                    self.frame = self.plan.seq.start(i)
                }
                self.refresh();
                return Ok(());
            }
            Zoom(n) => {
                self.zoom = if n > 0 {
                    (self.zoom * 2).min(1024)
                } else if n < 0 {
                    (self.zoom / 2).max(1)
                } else {
                    1
                };
                self.origin = self.frame - self.span() / 2;
                self.keep_in_view();
                return Ok(());
            }
            Cancel => return Ok(()),
            _ => (),
        }
        let old = self.current();
        match a {
            Gain if double => {
                if let Some(s) = self.plan.seq.get_mut(self.sel) {
                    s.gain = if self.sel == Bed { 60 } else { 100 }
                }
            }
            Seek | Grab(_) | Edge(_, _) | Gain => {
                if let Grab(t) | Edge(t, _) = a {
                    self.sel = t
                }
                self.drag = Some(Drag {
                    action: a,
                    anchor: x,
                    old,
                    slider: self.slider(),
                    scale: self.span() as f64 / self.lanes.w().max(1) as f64,
                });
                self.motion(x);
                return Ok(());
            }
            Reuse(i) => {
                if let Some(src) = self.plan.bin.get(i) {
                    let path = src.path.clone();
                    if src.kind == Kind::Sound
                        && self.plan.seq.bed.is_some()
                        && message(self.h, "Replace the soundtrack?", 0x24) != 6
                    {
                        return Ok(());
                    }
                    let oldlen = self.plan.seq.total();
                    match append(&mut self.plan, path, a, self.frame) {
                        Ok(t) => {
                            self.sel = t;
                            if matches!(t, Cut(_)) {
                                self.frame = oldlen
                            }
                        }
                        Err(e) => {
                            self.restore(old);
                            return Err(e);
                        }
                    }
                }
            }
            Format => {
                if let Some(i) = popup(
                    self.h,
                    x,
                    y,
                    &[
                        "Full HD    1920 × 1080",
                        "Vertical    1080 × 1920",
                        "Square    1080 × 1080",
                        "HD    1280 × 720",
                    ],
                ) {
                    self.plan.seq.format = i
                }
            }
            Split => self.sel = Cut(self.plan.seq.split(self.frame)?),
            Place => {
                if !matches!(self.sel, Cut(_)) {
                    if let Some(s) = self.plan.seq.get_mut(self.sel) {
                        s.at = self.frame
                    }
                }
            }
            Remove => match self.sel {
                Cut(i) if i < self.plan.seq.clips.len() => {
                    self.plan.seq.clips.remove(i);
                    self.sel = Cut(i.min(self.plan.seq.clips.len().saturating_sub(1)))
                }
                Art => {
                    self.plan.seq.art = None;
                    self.sel = Cut(0)
                }
                Bed => {
                    self.plan.seq.bed = None;
                    self.sel = Cut(0)
                }
                _ => (),
            },
            Move(d) => {
                if let Cut(i) = self.sel {
                    let j = i as i32 + d;
                    if (0..self.plan.seq.clips.len() as i32).contains(&j) {
                        self.reorder(i, j as usize)
                    }
                } else {
                    let m = self.max_frame();
                    if let Some(s) = self.plan.seq.get_mut(self.sel) {
                        s.at = (s.at + d).clamp(0, m);
                        self.frame = s.at
                    }
                }
            }
            Copy => {
                if let Cut(i) = self.sel {
                    if let Some(s) = self.plan.seq.clips.get(i).cloned() {
                        self.plan.seq.clips.insert(i + 1, s);
                        self.sel = Cut(i + 1);
                        self.frame = self.plan.seq.start(i + 1)
                    }
                }
            }
            Trim(left) => {
                if let Some(s) = self.plan.seq.get(self.sel) {
                    let at = match self.sel {
                        Cut(i) => self.plan.seq.start(i),
                        _ => s.at,
                    };
                    let n = self.frame - at;
                    if !(0..s.len).contains(&n) {
                        return Err("Move the playhead inside the selected clip.".into());
                    }
                    self.trim(self.sel, left, if left { n } else { n + 1 - s.len })
                }
            }
            _ => (),
        }
        if let Err(e) = self.plan.verify() {
            self.restore(old);
            return Err(e);
        }
        self.changed(old);
        Ok(())
    }
}
const HELP:&str="RenART Video   /   0.10.0\n\nCtrl+I    Import media     Ctrl+O    Open project or EDL\nCtrl+S   Save     Ctrl+Shift+S   Save as     Ctrl+E   Export MP4\nSpace   Play / pause      M   Monitor mute      S   Split V1\nLeft / right   Frame     Shift + arrow   Second     Up / down   Cut\nI / O    Trim selected clip to playhead (inclusive)\nCtrl+D   Duplicate V1 clip     Delete   Remove     Esc   Cancel\nCtrl+Z / Y   Undo / redo     + / −   Timeline zoom     0   Fit\n\nDrag a V1 clip to reorder or its edges to trim. Drag V2 or A2 to sync. Click media in the pool to reuse it. Shift-drag a slider for fine control, Ctrl+wheel for one step or double-click to reset.\n\nSave .rvideo to retain all edits. EDL and OTIO exchange V1 only. This preview uses 30 fps. FFmpeg and FFprobe must be on PATH or beside the executable.";
