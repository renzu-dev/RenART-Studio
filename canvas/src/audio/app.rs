use crate::{
    art,
    controls::{Slide, Wheel},
    device::Stream,
    files, io, output,
    win::*,
};
use renart_core::{audio::*, Image, Result};
use std::{
    collections::{HashSet, VecDeque},
    path::PathBuf,
    sync::Arc,
    thread,
};
use A::*;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
#[path = "ui.rs"]
mod ui;
pub fn message(h: H, s: &str, f: u32) -> i32 {
    unsafe { MessageBoxW(h, wide(s).as_ptr(), wide("RenART Audio").as_ptr(), f) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    Play,
    Stop,
    First,
    Record,
    Repeat,
    Snap,
    Fit,
    Zoom(i32),
    Seek(i32),
    Ruler,
    Stage,
    Scroll,
    Select(usize),
    Mute(usize),
    Solo(usize),
    AddTrack,
    TrackMenu,
    Remove,
    Rename,
    Reset,
    Bypass,
    Split,
    Copy,
    Cut,
    Paste,
    Dup,
    Delete,
    Reverse,
    Normalize,
    Crossfade,
    Slider(usize),
    Value(usize),
}
#[derive(Clone, Default)]
struct Edit {
    s: Session,
    row: usize,
    item: Option<usize>,
    rev: u64,
}
impl Edit {
    fn track(&self) -> &Track {
        &self.s.tracks[self.row]
    }
    fn clip(&self) -> Option<&Clip> {
        self.track().clips.get(self.item?)
    }
    fn selected(&mut self) -> Result<&mut Clip> {
        self.item
            .and_then(|j| self.s.tracks[self.row].clips.get_mut(j))
            .ok_or("Select a clip on the timeline first.".into())
    }
    fn choose(&mut self, i: usize) {
        if self.row != i {
            self.row = i;
            self.item = None
        }
    }
}
#[derive(Clone, Copy)]
enum Handle {
    Left,
    Right,
    Body,
}
#[derive(Clone)]
enum Drag {
    Knob(usize, Slide),
    Time,
    Range(usize, i32),
    Pan,
    Region(Handle, i32, i32),
}
pub struct App {
    h: H,
    pub splash: bool,
    home: bool,
    cover: Image,
    logo: Image,
    recent: Vec<PathBuf>,
    path: Option<PathBuf>,
    title: String,
    edit: Edit,
    undo: VecDeque<Edit>,
    redo: Vec<Edit>,
    seq: u64,
    saved: u64,
    clipboard: Option<Clip>,
    status: String,
    over: Option<A>,
    targets: Vec<(R, A)>,
    sliders: [R; 11],
    pub field: Option<(usize, R, String)>,
    drag: Option<Drag>,
    before: Edit,
    wheel: Wheel<usize>,
    stage: R,
    lane: i32,
    top: usize,
    view: usize,
    span: usize,
    cursor: usize,
    origin: usize,
    range: Option<(usize, usize)>,
    old_range: Option<(usize, usize)>,
    snap: bool,
    repeat: bool,
    stream: Option<Stream>,
    levels: Levels,
    job: Option<thread::JoinHandle<Result<String>>>,
}
impl App {
    pub fn new(h: H) -> Result<Self> {
        Ok(Self {
            h,
            splash: true,
            home: true,
            cover: art::cover()?,
            logo: io::memory_image(include_bytes!("../../../icons/Audio.png"))?,
            recent: files::recent("Audio", "raudio"),
            path: None,
            title: String::new(),
            edit: Edit::default(),
            undo: VecDeque::new(),
            redo: vec![],
            seq: 0,
            saved: 0,
            clipboard: None,
            status: String::new(),
            over: None,
            targets: vec![],
            sliders: [R::default(); 11],
            field: None,
            drag: None,
            before: Edit::default(),
            wheel: Wheel::default(),
            stage: R::default(),
            lane: 96,
            top: 0,
            view: 0,
            span: RATE * 16,
            cursor: 0,
            origin: 0,
            range: None,
            old_range: None,
            snap: false,
            repeat: false,
            stream: None,
            levels: Levels::default(),
            job: None,
        })
    }
    fn start(&mut self, s: Session, name: &str, path: Option<PathBuf>, dirty: bool) {
        self.targets.clear();
        self.home = false;
        self.title = name.into();
        self.edit = Edit {
            s,
            ..Edit::default()
        };
        self.edit.item = (!self.edit.track().clips.is_empty()).then_some(0);
        self.path = path;
        if let Some(p) = &self.path {
            files::remember("Audio", &mut self.recent, p)
        }
        self.undo.clear();
        self.redo.clear();
        self.before = Edit::default();
        self.seq += 1;
        self.edit.rev = self.seq;
        self.saved = if dirty { 0 } else { self.seq };
        self.cursor = 0;
        self.range = None;
        self.top = 0;
        self.fit();
        self.status.clear();
        self.levels = Levels::default();
        self.repeat = false;
    }
    fn save(&mut self, choose: bool) -> Result<bool> {
        let Some(p) = self
            .path
            .clone()
            .filter(|_| !choose)
            .or_else(|| io::choose(self.h, true, "raudio"))
        else {
            return Ok(false);
        };
        output::save(&self.edit.s, &p)?;
        self.saved = self.edit.rev;
        self.title = files::name(&p);
        files::remember("Audio", &mut self.recent, &p);
        self.path = Some(p);
        self.status = "Session saved with all source audio.".into();
        Ok(true)
    }
    pub fn leave(&mut self) -> Result<bool> {
        if self.job.is_some() {
            self.status = "Wait for export to finish.".into();
            return Ok(false);
        }
        self.stop()?;
        if self.home || self.saved == self.edit.rev {
            return Ok(true);
        }
        match message(
            self.h,
            "Save this session and its recordings before leaving?",
            0x23,
        ) {
            6 => self.save(false),
            7 => Ok(true),
            _ => Ok(false),
        }
    }
    pub fn add(&mut self, paths: Vec<PathBuf>, act: A) -> Result<()> {
        if paths.is_empty() || self.dragging() || self.recording() {
            return Ok(());
        }
        self.stop()?;
        if paths.iter().any(|p| io::extension(p) == "raudio") {
            if paths.len() != 1 {
                return Err("Open one session at a time.".into());
            }
            if self.leave()? {
                let p = &paths[0];
                self.start(output::open(p)?, &files::name(p), Some(p.clone()), false)
            }
            return Ok(());
        }
        let replace = self.home || act == Open;
        if replace && !self.leave()? {
            return Ok(());
        }
        let mut e = if replace {
            Edit::default()
        } else {
            self.edit.clone()
        };
        let at = if replace { 0 } else { self.cursor };
        for p in &paths {
            let src = output::import(p, CAPACITY - e.s.frames())
                .map_err(|m| format!("{}\n{m}", files::name(p)))?;
            if !e.track().clips.is_empty() {
                e.row = e.s.tracks.len();
                e.s.tracks.push(Track::default())
            }
            let t = &mut e.s.tracks[e.row];
            t.name = src.name.clone();
            t.clips.push(Clip::new(src, at));
            e.item = Some(0);
            e.s.check()?;
        }
        if replace {
            self.start(e.s, "Untitled", None, true)
        } else {
            let old = std::mem::replace(&mut self.edit, e);
            self.commit(old)?;
            self.fit();
            self.reveal()
        }
        Ok(())
    }
    fn commit(&mut self, old: Edit) -> Result<()> {
        if let Err(err) = self.edit.s.check() {
            self.edit = old;
            return Err(err);
        }
        self.seq += 1;
        self.edit.rev = self.seq;
        self.range = self.range.filter(|(_, b)| *b <= self.edit.s.duration());
        self.redo.clear();
        self.undo.push_back(old);
        let mut unique = HashSet::new();
        let mut frames = 0;
        let mut keep = 0;
        for e in std::iter::once(&self.edit).chain(self.undo.iter().rev()) {
            for c in e.s.tracks.iter().flat_map(|t| &t.clips) {
                if unique.insert(Arc::as_ptr(&c.source)) {
                    frames += c.source.frames();
                }
            }
            if frames > CAPACITY + RATE * 600 || keep > 64 {
                break;
            }
            keep += 1;
        }
        while self.undo.len() >= keep.max(2) {
            self.undo.pop_front();
        }
        self.live();
        Ok(())
    }
    fn live(&self) {
        if let Some(v) = &self.stream {
            v.update(&self.edit.s)
        }
    }
    fn recording(&self) -> bool {
        self.stream.as_ref().is_some_and(|p| p.input)
    }
    fn take(&mut self, samples: Vec<Frame>) -> Result<()> {
        if samples.is_empty() {
            return Err("No samples arrived from the microphone.".into());
        }
        let old = self.edit.clone();
        let name = format!("Take {:02}", self.seq + 1);
        let src = Source::new(&name, samples)?;
        let n = src.frames();
        let t = &mut self.edit.s.tracks[self.edit.row];
        self.edit.item = Some(t.clips.len());
        t.clips.push(Clip::new(src, self.origin));
        self.cursor = self.origin + n;
        self.commit(old)?;
        self.fit();
        self.status = "Take added. Press Ctrl+S to save the recording.".into();
        Ok(())
    }
    fn stop(&mut self) -> Result<()> {
        if let Some(mut stream) = self.stream.take() {
            self.cursor = stream.poll().0;
            self.levels = Levels::default();
            let data = stream.finish()?;
            if stream.input {
                self.take(data)?
            }
        }
        Ok(())
    }
    fn play(&mut self) -> Result<()> {
        if self.edit.s.end() == 0 {
            return Err("Import or record audio before playback.".into());
        }
        let (from, end) = self.range.unwrap_or((0, self.edit.s.duration()));
        if self.cursor < from || self.cursor >= end {
            self.cursor = from
        }
        self.stream = Some(Stream::start(
            &self.edit.s,
            self.cursor,
            false,
            self.repeat,
            self.range,
        )?);
        Ok(())
    }
    pub fn tick(&mut self) -> Result<bool> {
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            self.status = self
                .job
                .take()
                .unwrap()
                .join()
                .map_err(|_| "Export worker stopped.")??;
            return Ok(true);
        }
        let Some(out) = &self.stream else {
            return Ok(false);
        };
        let (cursor, lv, done) = out.poll();
        self.cursor = cursor;
        self.levels = lv;
        if done {
            self.stop()?
        }
        if !self.dragging() && (cursor > self.view + self.span || cursor < self.view) {
            self.view = cursor.saturating_sub(self.span / 8)
        }
        Ok(true)
    }
    pub fn status_error(&mut self, e: &str) {
        self.status = e.into()
    }
    pub fn shortcut(&self, k: usize, ctrl: bool, shift: bool) -> Option<A> {
        if self.recording() {
            return matches!(k, 27 | 32 | 82).then_some(Stop);
        }
        let a = match (ctrl, k) {
            (true, 78) => New,
            (true, 79) => Open,
            (true, 73) => Import,
            (true, 83) if shift => SaveAs,
            (true, 83) => Save,
            (true, 69) => Export,
            (true, 90) if shift => Redo,
            (true, 90) => Undo,
            (true, 89) => Redo,
            (true, 67) => Copy,
            (true, 88) => Cut,
            (true, 86) => Paste,
            (true, 68) => Dup,
            (false, 112) => Help,
            (false, 32) => Play,
            (false, 36) => First,
            (false, 27) => Stop,
            (false, 83) => Split,
            (false, 82) => Record,
            (false, 76) => Repeat,
            (false, 71) => Snap,
            (false, 46 | 8) => Delete,
            (false, 37) => Seek(if shift { -1000 } else { -10 }),
            (false, 39) => Seek(if shift { 1000 } else { 10 }),
            (false, 187 | 107) => Zoom(1),
            (false, 189 | 109) => Zoom(-1),
            (false, 70) => Fit,
            (false, 113) => Rename,
            _ => return None,
        };
        (!self.home || matches!(a, New | Open | Import | Help)).then_some(a)
    }
    fn visible(&self) -> usize {
        (self.stage.h() / self.lane).max(1) as usize
    }
    fn reveal(&mut self) {
        let row = self.edit.row;
        self.top = self
            .top
            .min(row)
            .max((row + 1).saturating_sub(self.visible()));
    }
    fn fit(&mut self) {
        self.view = 0;
        let n = self.edit.s.duration();
        self.span = if n == 0 {
            RATE * 16
        } else {
            (n + n / 16).max(RATE)
        }
    }
    fn full(&self) -> usize {
        (self.edit.s.duration() + RATE * 2)
            .max(self.span)
            .max(self.cursor + RATE)
    }
    fn time(&self, x: i32) -> usize {
        self.view
            + (x - self.stage.l).clamp(0, self.stage.w().max(1)) as usize * self.span
                / self.stage.w().max(1) as usize
    }
    fn px(&self, n: usize) -> i32 {
        self.stage.l
            + (((n as i64 - self.view as i64) * self.stage.w() as i64) / self.span as i64) as i32
    }
    fn grid(&self, n: usize) -> usize {
        if self.snap && !key(16) {
            let q = (RATE * 60 / self.edit.s.bpm as usize) / 4;
            (n + q / 2) / q * q
        } else {
            n
        }
    }
    fn zoom(&mut self, x: i32, dir: i32) {
        let anchor = self.time(x);
        let span = if dir > 0 {
            self.span * 2 / 3
        } else {
            self.span * 3 / 2
        };
        self.span = span.clamp(480, END);
        self.view = anchor
            .saturating_sub(self.time(x) - self.view)
            .min(END - self.span)
    }
    pub fn wheel_at(&mut self, x: i32, y: i32, d: i16) {
        if self.home || self.recording() || self.dragging() {
            return;
        }
        let n = self.wheel.ticks(100, d) as i32;
        if n == 0 {
            return;
        }
        if key(16) {
            self.view = (self.view as i64 - (self.span as i64 * n as i64) / 8)
                .clamp(0, (self.full() - self.span) as i64) as usize
        } else if x < self.stage.l || key(17) {
            self.top = (self.top as i32 - n).clamp(
                0,
                self.edit.s.tracks.len().saturating_sub(self.visible()) as i32,
            ) as usize
        } else if y >= self.stage.t - 32 && x <= self.stage.r {
            self.zoom(x, n)
        }
    }
    fn lane_at(&self, y: i32) -> usize {
        (self.top + ((y - self.stage.t).max(0) / self.lane) as usize)
            .min(self.edit.s.tracks.len() - 1)
    }
    fn region(&self, x: i32, y: i32) -> Option<(usize, Handle)> {
        let i = self.lane_at(y);
        if y >= self.stage.t + ((i - self.top + 1) as i32) * self.lane {
            return None;
        }
        let t = &self.edit.s.tracks[i];
        t.clips.iter().enumerate().rev().find_map(|(k, c)| {
            let (a, b) = (self.px(c.start), self.px(c.end()).max(self.px(c.start) + 3));
            if x < a || x >= b {
                return None;
            }
            let h = if b - a < 12 {
                Handle::Body
            } else if x - a < 6 {
                Handle::Left
            } else if b - x <= 6 {
                Handle::Right
            } else {
                Handle::Body
            };
            Some((k, h))
        })
    }
    pub fn cursor(&self, x: i32, y: i32) -> usize {
        match self.region(x, y) {
            Some((_, Handle::Body)) => 32646,
            Some(_) => 32644,
            None => 32515,
        }
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<A> {
        self.targets
            .iter()
            .rev()
            .find(|(r, _)| r.has(x, y))
            .map(|e| e.1)
    }
    pub fn hover(&mut self, hit: Option<A>, _: i32, _: i32) -> bool {
        let old = self.over;
        self.over = hit;
        old != hit
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    fn control(&self, i: usize) -> Option<(i16, i16, i16)> {
        let t = self.edit.track();
        Some(match i {
            0 => (t.gain, -600, 120),
            1 => (t.pan, -100, 100),
            2 => (t.bass, -120, 120),
            3 => (t.treble, -120, 120),
            4 => (t.compression, 0, 100),
            5 => (t.echo, 0, 100),
            6 => (self.edit.clip()?.gain, -600, 960),
            7 | 8 => {
                let c = self.edit.clip()?;
                let n = if i == 7 {
                    c.fade_in.saturating_sub(c.head)
                } else {
                    c.fade_out.saturating_sub(c.tail)
                };
                (
                    (n / 48).min(30000) as i16,
                    0,
                    (c.len / 48).clamp(1, 30000) as i16,
                )
            }
            9 => (self.edit.s.master, -600, 120),
            10 => (self.edit.s.bpm, 40, 240),
            _ => return None,
        })
    }
    fn set(&mut self, i: usize, v: i16) {
        let t = &mut self.edit.s.tracks[self.edit.row];
        match i {
            0 => t.gain = v,
            1 => t.pan = v,
            2 => t.bass = v,
            3 => t.treble = v,
            4 => t.compression = v,
            5 => t.echo = v,
            6..=8 => {
                if let Ok(c) = self.edit.selected() {
                    let frames = (v.max(0) as usize * 48).min(c.len);
                    match i {
                        6 => c.gain = v,
                        7 => {
                            c.fade_in = frames;
                            c.head = 0
                        }
                        _ => {
                            c.fade_out = frames;
                            c.tail = 0
                        }
                    }
                }
            }
            9 => self.edit.s.master = v,
            10 => self.edit.s.bpm = v,
            _ => (),
        }
    }
    fn scale(i: usize) -> f32 {
        if matches!(i, 0 | 2 | 3 | 6 | 9) {
            10.
        } else {
            1.
        }
    }
    pub fn apply_number(&mut self, i: usize, s: &str) -> Result<()> {
        let old = self.edit.clone();
        if i == 11 {
            let name = s.trim();
            if name.is_empty() {
                return Err("Give the track a name.".into());
            }
            self.edit.s.tracks[self.edit.row].name = name.chars().take(100).collect()
        } else {
            let (_, a, b) = self.control(i).ok_or("Select a clip.")?;
            let n = s.trim().parse::<f32>().map_err(|_| "Enter a number.")?;
            if !n.is_finite() {
                return Err("Enter a finite number.".into());
            }
            self.set(i, ((n * Self::scale(i)).round() as i16).clamp(a, b))
        }
        self.commit(old)
    }
    pub fn nudge(&mut self, i: usize, d: i16) -> Result<()> {
        if self.recording() {
            return Ok(());
        }
        let Some((v, a, b)) = self.control(i) else {
            return Ok(());
        };
        let delta = self.wheel.ticks(i, d);
        if delta != 0 {
            let old = self.edit.clone();
            self.set(i, v.saturating_add(delta).clamp(a, b));
            self.commit(old)?
        }
        Ok(())
    }
    pub fn motion(&mut self, x: i32, y: i32) {
        let Some(mut drag) = self.drag.take() else {
            return;
        };
        match &mut drag {
            Drag::Knob(i, s) => {
                let v = s.update(x, key(16));
                self.set(*i, v);
                self.live()
            }
            Drag::Range(origin, ox) => {
                let now = self.grid(self.time(x)).min(END);
                let end = now.max(*origin).min(self.edit.s.duration());
                let start = now.min(*origin);
                self.range = if (x - *ox).abs() >= 3 && start + 480 <= end {
                    Some((start, end))
                } else {
                    None
                };
                self.cursor = self.range.map_or(now, |r| r.0);
            }
            Drag::Time => self.cursor = self.grid(self.time(x)).min(END),
            Drag::Pan => {
                let x = (x - self.stage.l).clamp(0, self.stage.w()) as usize;
                self.view = (x * self.full() / self.stage.w() as usize)
                    .saturating_sub(self.span / 2)
                    .min(self.full() - self.span)
            }
            Drag::Region(h, ox, oy) => {
                self.edit = self.before.clone();
                let dx = x - *ox;
                if dx.abs() > 1 || (y - *oy).abs() > 3 {
                    let i = self.edit.row;
                    let j = self.edit.item.unwrap();
                    let c = &self.edit.track().clips[j];
                    let delta = dx as i64 * self.span as i64 / self.stage.w() as i64;
                    let at = if matches!(h, Handle::Right) {
                        c.end()
                    } else {
                        c.start
                    };
                    let target = self.grid((at as i64 + delta).max(0) as usize).min(END);
                    match h {
                        Handle::Left => self.edit.selected().unwrap().trim_left(target),
                        Handle::Right => self.edit.selected().unwrap().trim_right(target),
                        Handle::Body => {
                            let k = self.lane_at(y);
                            let mut clip = self.edit.s.tracks[i].clips.remove(j);
                            clip.start = target.min(END - clip.len);
                            self.edit.row = k;
                            self.edit.item = Some(self.edit.track().clips.len());
                            self.edit.s.tracks[k].clips.push(clip);
                        }
                    }
                }
            }
        }
        self.drag = Some(drag)
    }
    pub fn release(&mut self, cancel: bool) {
        let Some(drag) = self.drag.take() else { return };
        let old = std::mem::take(&mut self.before);
        if cancel {
            self.edit = old;
            self.cursor = self.origin;
            self.range = self.old_range;
            self.live();
            return;
        }
        let changed = match drag {
            Drag::Knob(i, s) => self.control(i).is_some_and(|v| v.0 != s.original),
            Drag::Region(..) => {
                let c = |e: &Edit| e.clip().map(|c| (e.row, e.item, c.start, c.len));
                c(&self.edit) != c(&old)
            }
            _ => false,
        };
        if changed {
            if let Err(e) = self.commit(old) {
                self.status = e
            }
        } else {
            self.edit = old;
            if matches!(drag, Drag::Knob(..)) {
                self.live()
            }
        }
    }

    pub fn action(&mut self, a: A, x: i32, y: i32, double: bool) -> Result<()> {
        if self.home && !matches!(a, New | Open | Import | Demo | Recent(_) | Help) {
            return Ok(());
        }
        if self.job.is_some() && a == Record {
            self.status = "Wait for export to finish before starting a take.".into();
            return Ok(());
        }
        if self.recording() && !matches!(a, Stop | Play | Record) {
            return Ok(());
        }
        if double && !matches!(a, Slider(_) | Stage | Select(_) | Value(_)) {
            return Ok(());
        }
        self.status.clear();
        match a {
            Home | New | Demo => {
                if !self.leave()? {
                    return Ok(());
                }
                match a {
                    Home => {
                        self.targets.clear();
                        self.home = true;
                        self.edit = Edit::default();
                        self.undo.clear();
                        self.redo.clear()
                    }
                    New => self.start(Session::default(), "Untitled", None, false),
                    _ => {
                        self.start(after_hours(), "After Hours", None, false);
                        self.edit.row = 3;
                        self.edit.item = Some(0)
                    }
                }
            }
            Open => {
                if let Some(p) = io::choose(self.h, false, "audio") {
                    self.add(vec![p], Open)?
                }
            }
            Import => self.add(
                files::choose(self.h, "Audio and video", output::MEDIA),
                Import,
            )?,
            Recent(j) => self.add(vec![self.recent[j].clone()], Open)?,
            Save | SaveAs => {
                self.save(a == SaveAs)?;
            }
            Export => {
                if self.job.is_some() {
                    self.status = "Export in progress".into();
                    return Ok(());
                }
                if self.edit.s.end() == 0 {
                    return Err("Add some audio first.".into());
                }
                if let Some((p, ext)) = output::choose_export(self.h, x, y) {
                    let s = self.edit.s.clone();
                    let range = self.range;
                    self.job = Some(thread::spawn(move || {
                        output::export_section(&s, &p, ext, range)
                    }));
                    self.status = "Exporting a copy of this mix…".into()
                }
            }
            Help => {
                message(self.h,"Space    Play or pause\nR    Record the default microphone into the selected track\nEsc    Stop and keep the take, or cancel a drag\nS    Split the selected clip at the playhead\nCtrl+C / X / V / D    Copy, cut, paste, duplicate\nCtrl+Z / Y    Undo and redo\nF    Fit the full session    •    L    Loop    •    G    Snap\n\nClick the ruler to seek or drag for a playback and mix export range. Drag an edge to trim or the body to move. Overlap two clips on the same track to crossfade.\n\nWheel over the timeline to zoom. Shift+wheel pans. Ctrl+wheel scrolls tracks. Shift-drag sliders for finer control. Click values to type or double-click a slider to reset.\n\nSee AUDIO.md for formats, shortcuts and recording limits.",0x40);
            }
            Play => {
                if self.stream.is_some() {
                    self.stop()?
                } else {
                    self.play()?
                }
            }
            Stop => self.stop()?,
            First | Seek(_) => {
                let resume = self.stream.is_some();
                self.range = None;
                self.stop()?;
                self.cursor = if let Seek(ms) = a {
                    (self.cursor as i64 + ms as i64 * 48).clamp(0, END as i64) as usize
                } else {
                    0
                };
                if self.cursor < self.view || self.cursor > self.view + self.span {
                    self.view = self.cursor.saturating_sub(self.span / 3)
                }
                if resume {
                    self.play()?
                }
            }
            Record => {
                if self.recording() {
                    return self.stop();
                }
                self.stop()?;
                if self
                    .edit
                    .s
                    .tracks
                    .iter()
                    .map(|t| t.clips.len())
                    .sum::<usize>()
                    >= CLIPS
                {
                    return Err("Remove a clip before recording.".into());
                }
                if message(self.h,&format!("Record the default Windows microphone onto “{}” at the playhead?\n\nPlayback will pause. Press Space or Stop to keep the take. Recording stays in this session.",self.edit.track().name),0x24)!=6{return Ok(())}
                self.origin = self.cursor;
                self.range = None;
                self.stream = Some(Stream::start(&self.edit.s, self.cursor, true, false, None)?);
            }
            Repeat => {
                self.repeat = !self.repeat;
                if self.stream.is_some() {
                    self.stop()?;
                    self.play()?
                }
            }
            Snap => self.snap = !self.snap,
            Fit => self.fit(),
            Zoom(n) => self.zoom(self.px(self.cursor).clamp(self.stage.l, self.stage.r), n),
            Undo | Redo => {
                self.range = None;
                self.stop()?;
                if a == Undo {
                    if let Some(old) = self.undo.pop_back() {
                        self.redo.push(std::mem::replace(&mut self.edit, old))
                    }
                } else if let Some(next) = self.redo.pop() {
                    self.undo.push_back(std::mem::replace(&mut self.edit, next))
                }
                self.reveal()
            }
            Select(i) => {
                self.edit.choose(i);
                if double {
                    self.action(Rename, x, y, false)?
                }
            }
            TrackMenu => {
                if let Some(n) = popup(
                    self.h,
                    x,
                    y,
                    &["Rename track    F2", "Reset channel", "Delete track…"],
                ) {
                    self.action([Rename, Reset, Remove][n], x, y, false)?
                }
            }
            Rename => {
                self.reveal();
                self.field = Some((
                    11,
                    rect(
                        12,
                        self.stage.t + (self.edit.row - self.top) as i32 * self.lane + 7,
                        self.stage.l - 24,
                        26,
                    ),
                    self.edit.track().name.clone(),
                ))
            }
            Value(i) => {
                if let Some((v, _, _)) = self.control(i) {
                    let r = self.targets.iter().find(|(_, b)| *b == a).unwrap().0;
                    self.field = Some((i, r, format!("{}", v as f32 / Self::scale(i))))
                }
            }
            Ruler | Stage | Scroll | Slider(_) => {
                if matches!(a, Ruler | Stage) {
                    self.stop()?
                }
                self.origin = self.cursor;
                self.old_range = self.range;
                if matches!(a, Stage | Ruler) {
                    self.range = None
                }
                let drag = match a {
                    Slider(i) => {
                        let (v, l, h) = self.control(i).ok_or("Select an audio clip.")?;
                        if double {
                            let old = self.edit.clone();
                            self.set(i, 0);
                            return self.commit(old);
                        }
                        Drag::Knob(i, Slide::new(self.sliders[i], v, l, h))
                    }
                    Scroll => Drag::Pan,
                    Stage => {
                        let row = self.lane_at(y);
                        self.edit.choose(row);
                        if let Some((k, h)) = self.region(x, y) {
                            self.edit.item = Some(k);
                            self.cursor = self.grid(self.time(x)).min(END);
                            if double {
                                return self.action(Split, x, y, false);
                            }
                            Drag::Region(h, x, y)
                        } else {
                            self.edit.item = None;
                            Drag::Time
                        }
                    }
                    _ => Drag::Range(self.grid(self.time(x)).min(END), x),
                };
                self.before = self.edit.clone();
                self.drag = Some(drag);
                self.motion(x, y)
            }
            Copy => {
                self.clipboard = Some(self.edit.selected()?.clone());
                self.status = "Clip copied. Click a destination and press Ctrl+V.".into()
            }
            _ => {
                if !matches!(a, Mute(_) | Solo(_) | Bypass | Reset) {
                    self.stop()?
                }
                let old = self.edit.clone();
                let i = self.edit.row;
                match a {
                    Mute(j) => {
                        let t = &mut self.edit.s.tracks[j];
                        t.mute = !t.mute;
                        if t.mute {
                            t.solo = false
                        }
                    }
                    Solo(j) => {
                        let t = &mut self.edit.s.tracks[j];
                        t.solo = !t.solo;
                        if t.solo {
                            t.mute = false
                        }
                    }
                    Bypass => self.edit.s.tracks[i].bypass = !self.edit.track().bypass,
                    Reset => {
                        let t = &mut self.edit.s.tracks[i];
                        *t = Track {
                            clips: std::mem::take(&mut t.clips),
                            name: t.name.clone(),
                            ..Track::default()
                        };
                    }
                    AddTrack => {
                        let n = self.edit.s.tracks.len();
                        self.edit
                            .s
                            .tracks
                            .push(Track::named(&format!("Track {}", n + 1)));
                        self.edit.choose(n)
                    }
                    Remove => {
                        if !self.edit.track().clips.is_empty()
                            && message(self.h, "Remove the selected track and all its clips?", 0x34)
                                != 6
                        {
                            return Ok(());
                        }
                        self.edit.s.tracks.remove(i);
                        if self.edit.s.tracks.is_empty() {
                            self.edit.s.tracks.push(Track::named("Track 1"))
                        }
                        self.edit.row = i.min(self.edit.s.tracks.len() - 1);
                        self.edit.item = None;
                    }
                    Split | Crossfade | Cut | Delete => {
                        let j = self.edit.item.ok_or("Select a clip first.")?;
                        let t = &mut self.edit.s.tracks[i];
                        match a {
                            Split => {
                                t.cut(j, self.cursor)?;
                                self.edit.item = Some(j + 1)
                            }
                            Crossfade => t.crossfade(j)?,
                            _ => {
                                let c = t.clips.remove(j);
                                if a == Cut {
                                    self.clipboard = Some(c)
                                }
                                self.edit.item = None;
                            }
                        }
                    }
                    Paste | Dup => {
                        let mut c = if a == Paste {
                            self.clipboard.clone().ok_or("Copy a clip first.")?
                        } else {
                            self.edit.selected()?.clone()
                        };
                        c.start = if a == Dup { c.end() } else { self.cursor };
                        self.edit.item = Some(self.edit.track().clips.len());
                        self.edit.s.tracks[i].clips.push(c);
                    }
                    Reverse => self.edit.selected()?.flip(),
                    Normalize => {
                        self.edit.selected()?.normalize()?;
                        self.status = "Clip source peak normalized to −1 dBFS before fades.".into()
                    }
                    _ => unreachable!(),
                }
                self.commit(old)?;
                self.reveal();
                if matches!(a, Dup | Paste) && self.edit.s.end() > self.view + self.span {
                    self.fit()
                }
            }
        }
        Ok(())
    }
}
