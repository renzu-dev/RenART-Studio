use crate::{
    demo,
    draw::{text_image, Surface, FACES},
    io,
    win::*,
};
use renart_core::{Blend, Content, Document, History, Image, Layer, Result};
use std::{
    path::{Path, PathBuf},
    ptr::null,
};

use crate::commands::Cmd;
use crate::workspace::Workspace;
pub use renart_core::tools::Tool;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Text,
    Name,
    X,
    Y,
    W,
    Height,
    Size,
    Radius,
    Strength,
    Hardness,
    Tolerance,
    Custom,
    ImageSize,
    CanvasSize,
    Hex,
    Channel(usize),
    Adjust(usize),
    Feather,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Cmd(Cmd),
    Dock(crate::inspector::Control),
    Menu(usize),
    Preset(usize),
    Recent(usize),
    New,
    Open,
    Save,
    As,
    Export,
    Undo,
    Redo,
    Help,
    Zoom(i32),
    Preview,
    Tool(Tool),
    Picture,
    Type,
    Box,
    PaintLayer,
    Ink,
    Color,
    Duplicate,
    Delete,
    Shift(i32),
    Pick(usize),
    Visible(usize),
    Lock(usize),
    Scroll(i32),
    Field(Field),
    Opacity,
    Blend,
    Font,
    Shadow,
    Outline,
    Center,
    Fit,
    Flip,
    Flatten,
    Tone(usize),
    Reset,
}
use Action as A;
#[derive(Clone, Copy)]
pub enum Drag {
    Region((i32, i32), (i32, i32)),
    Move(i32, i32, i32, i32),
    Size(i32, i32, u32, u32),
    Pan(i32, i32, i32, i32),
    Paint(i32, i32),
    Slider(crate::adjust::Parameter, crate::controls::Slide),
    Picker(bool, R),
    Hue(crate::controls::Slide, [f32; 3], u32),
}
pub struct Editor {
    pub ws: Workspace,
    pub inspector: crate::inspector::Inspector,
    pub hwnd: H,
    pub doc: Document,
    pub flat: Image,
    pub composite: crate::adjust::Composite,
    pub wheel: crate::controls::Wheel<(usize, crate::adjust::Parameter)>,
    pub history: History,
    pub dirty: bool,
    pub rebuild: bool,
    pub path: Option<PathBuf>,
    pub title: String,
    pub hits: Vec<(R, A)>,
    pub tool: Tool,
    pub drag: Option<Drag>,
    pub moving: bool,
    pub zoom: f32,
    pub pan: (i32, i32),
    pub small: bool,
    pub page: R,
    pub stage: R,
    pub grip: R,
    pub hover: Option<A>,
    pub pointer: Option<(i32, i32)>,
    pub ink: u32,
    pub radius: u32,
    pub status: String,
    pub offset: usize,
    pub rows: usize,
    pub input: Option<(H, Field, H)>,
    pub palette: [u32; 16],
    pub scrollbox: R,
    pub buffer: Option<Surface>,
}
impl Editor {
    pub fn new(hwnd: H) -> Result<Self> {
        let doc = Document::new(1, 1)?;
        let flat = doc.render();
        Ok(Self {
            ws: Workspace::new(hwnd),
            inspector: Default::default(),
            hwnd,
            doc,
            flat,
            composite: crate::adjust::Composite::new(hwnd)?,
            wheel: Default::default(),
            history: History::default(),
            dirty: false,
            rebuild: false,
            path: None,
            title: "Untitled".into(),
            hits: vec![],
            tool: Tool::Move,
            drag: None,
            moving: false,
            zoom: 0.,
            pan: (0, 0),
            small: false,
            page: R::default(),
            stage: R::default(),
            grip: R::default(),
            hover: None,
            pointer: None,
            ink: 0xff16191e,
            radius: 12,
            status: String::new(),
            offset: 0,
            rows: 6,
            input: None,
            palette: [0xffffff; 16],
            scrollbox: R::default(),
            buffer: None,
        })
    }
    pub fn repaint(&self) {
        if self.hwnd == 0 {
            return;
        }
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }
    pub fn refresh(&mut self) {
        self.history.prune(&self.doc);
        if self.rebuild || self.composite.pending() {
            self.composite.invalidate();
            if self.flat.w != self.doc.w || self.flat.h != self.doc.h {
                self.flat = self.doc.render()
            } else {
                self.doc.render_into(&mut self.flat)
            }
            self.rebuild = false;
        }
    }
    pub fn before(&mut self) {
        self.history.begin(&self.doc);
        self.dirty = true;
        self.rebuild = true;
        self.status.clear();
    }
    pub fn reveal(&mut self) {
        let row = self.doc.layers.len().saturating_sub(self.doc.active + 1);
        self.offset = self
            .offset
            .min(row)
            .max((row + 1).saturating_sub(self.rows));
    }
    pub fn writable(&self) -> Result<()> {
        match self.doc.current() {
            Some(l) if !l.locked => Ok(()),
            Some(_) => Err("Unlock the layer to edit it.".into()),
            None => Err("Add or select a layer first.".into()),
        }
    }
    pub fn add(&mut self, l: Layer) -> Result<()> {
        let mut next = self.doc.clone();
        next.add(l)?;
        self.before();
        self.doc = next;
        self.choose_tab();
        self.tool = Tool::Move;
        self.offset = 0;
        self.small = false;
        Ok(())
    }
    pub fn save(&mut self, ask: bool) -> Result<bool> {
        let path = if ask || self.path.is_none() {
            io::choose(self.hwnd, true, "lyr")
        } else {
            self.path.clone()
        };
        if let Some(p) = path {
            if io::extension(&p) != "lyr" {
                return Err(
                    "Use a .lyr filename. To export a PSD, use File > Save Photoshop copy.".into(),
                );
            }
            io::save(&self.doc, &p)?;
            self.dirty = false;
            self.title = file_title(&p);
            self.ws.remember(&p);
            self.path = Some(p);
            self.status = "Saved editable project".into();
            Ok(true)
        } else {
            Ok(false)
        }
    }
    pub fn confirm(&mut self) -> Result<bool> {
        if !self.dirty {
            return Ok(true);
        }
        match info(self.hwnd, "Save changes to this project first?", 0x23) {
            6 => self.save(false),
            7 => Ok(true),
            _ => Ok(false),
        }
    }
    fn reset_view(&mut self) {
        self.small = false;
        self.pan = (0, 0);
        self.zoom = 0.;
    }
    pub fn replace(&mut self, d: Document, p: Option<PathBuf>, name: String) {
        self.ws.reset();
        self.wheel = Default::default();
        self.doc = d;
        self.choose_tab();
        self.title = name;
        self.path = p;
        self.history = History::default();
        self.dirty = false;
        self.rebuild = true;
        self.reset_view();
        self.offset = 0;
        self.reveal();
        self.tool = Tool::Move;
        self.status.clear()
    }
    pub fn load(&mut self, p: &Path, import: bool) -> Result<()> {
        let ext = io::extension(p);
        if import && !self.ws.home && ext == "psd" {
            let saved = io::read_psd(p, true).or_else(|_| io::read_psd(p, false))?;
            self.import(saved.doc.render(), &file_title(p))?;
            self.status =
                "Placed PSD artwork as one layer. Use File > Open to edit individual layers."
                    .into();
            return Ok(());
        }
        if ext == "psd" || ext == "lyr" {
            if self.confirm()? {
                let (d, notice) = if ext == "psd" {
                    let result = io::read_psd(p, false)?;
                    (result.doc, result.notice)
                } else {
                    (io::open(p)?, String::new())
                };
                self.replace(d, (ext == "lyr").then(|| p.to_owned()), file_title(p));
                self.status = notice;
                if self.hwnd != 0
                    && (self.status.contains("only") || self.status.contains("may differ"))
                {
                    info(self.hwnd, &self.status, 0x40);
                }
            } else {
                return Ok(());
            }
        } else if import && !self.ws.home {
            self.import(io::load(p)?, &file_title(p))?;
            return Ok(());
        } else if self.confirm()? {
            let i = io::load(p)?;
            let mut d = Document::new(i.w, i.h)?;
            let name = file_title(p);
            d.add(Layer::new(&name, Content::Raster(i)))?;
            self.replace(d, None, name)
        } else {
            return Ok(());
        }
        self.ws.remember(p);
        Ok(())
    }
    pub fn import(&mut self, i: Image, name: &str) -> Result<()> {
        let mut l = Layer::new(name, Content::Raster(i));
        l.fit(self.doc.w, self.doc.h);
        self.add(l)
    }
    pub fn enter(&mut self, field: Field) -> Result<()> {
        if !matches!(
            field,
            Field::Custom
                | Field::Hex
                | Field::Channel(_)
                | Field::Feather
                | Field::ImageSize
                | Field::CanvasSize
                | Field::Radius
                | Field::Strength
                | Field::Tolerance
                | Field::Hardness
        ) {
            self.writable()?
        }
        let mut r = self
            .hits
            .iter()
            .find(|(_, a)| *a == A::Field(field))
            .map(|(r, _)| *r)
            .unwrap_or(rect(200, 55, 270, 32));
        let value = match field {
            Field::Hex => format!("#{:06X}", self.ink & 0xffffff),
            Field::Channel(i) => self.ink.to_be_bytes()[i + 1].to_string(),
            Field::Adjust(i) => self.doc.current().unwrap().adjustment(i).to_string(),
            Field::Feather => self.inspector.feather.to_string(),
            Field::ImageSize | Field::CanvasSize => {
                r = rect(215, 38, 200, 30);
                self.status = if field == Field::ImageSize {
                    "Scale layers to width x height. Press Enter to apply."
                } else {
                    "Resize around the center. Type width x height and press Enter."
                }
                .into();
                format!("{} x {}", self.doc.w, self.doc.h)
            }
            Field::Custom => {
                if self.ws.home {
                    r = rect(self.ws.custom.l, self.ws.custom.t, self.ws.custom.w(), 32)
                } else {
                    r = rect(215, 38, 200, 30)
                };
                self.status =
                    "New canvas size in pixels. Type width x height, then press Enter.".into();
                "1280 x 720".into()
            }
            Field::Radius => self.radius.to_string(),
            Field::Strength => self.ws.strength.to_string(),
            Field::Hardness => self.ws.hard.to_string(),
            Field::Tolerance => self.ws.tolerance.to_string(),
            f => {
                let l = self.doc.current().ok_or("Select a layer first.")?;
                match f {
                    Field::X => l.x.to_string(),
                    Field::Y => l.y.to_string(),
                    Field::W => l.w.to_string(),
                    Field::Height => l.h.to_string(),
                    Field::Name => l.name.clone(),
                    Field::Text | Field::Size => {
                        if let Content::Text(t, _) = &l.content {
                            if f == Field::Text {
                                t.text.clone()
                            } else {
                                t.size.to_string()
                            }
                        } else {
                            return Ok(());
                        }
                    }
                    _ => return Ok(()),
                }
            }
        };
        unsafe {
            let e = CreateWindowExW(
                0x200,
                wide("EDIT").as_ptr(),
                wide(&value).as_ptr(),
                0x50800080,
                r.l,
                r.t,
                r.w(),
                r.h().max(26),
                self.hwnd,
                0,
                GetModuleHandleW(null()),
                0,
            );
            if e == 0 {
                return Err("Cannot create text input.".into());
            }
            let f = font("Segoe UI", if r.w() < 86 { 13 } else { 16 }, 400);
            SendMessageW(e, 0x30, f as usize, 1);
            SendMessageW(e, 0xc5, 512, 0);
            SetFocus(e);
            SendMessageW(e, 0xb1, 0, -1);
            self.input = Some((e, field, f));
        }
        Ok(())
    }
    pub fn finish(&mut self, commit: bool) -> Result<()> {
        let Some((e, field, font)) = self.input.take() else {
            return Ok(());
        };
        let mut buf = [0u16; 514];
        let n = unsafe {
            let n = GetWindowTextW(e, buf.as_mut_ptr(), 514);
            DestroyWindow(e);
            DeleteObject(font);
            SetFocus(self.hwnd);
            n
        };
        self.repaint();
        if !commit {
            return Ok(());
        }
        let value = String::from_utf16_lossy(&buf[..n as usize]);
        self.apply(field, &value)
    }
    pub fn apply(&mut self, field: Field, value: &str) -> Result<()> {
        let s = value.trim();
        let num = || {
            s.parse::<i32>()
                .map_err(|_| "Enter a whole number.".to_string())
        };
        match field {
            Field::Hex => {
                let hex = s.trim_start_matches('#');
                if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err("Use a six-digit color such as #4080FF.".into());
                }
                self.ink = 0xff000000 | u32::from_str_radix(hex, 16).unwrap();
                return Ok(());
            }
            Field::Channel(i) => {
                let mut channels = self.ink.to_be_bytes();
                channels[i + 1] = num()?.clamp(0, 255) as u8;
                self.ink = u32::from_be_bytes(channels);
                return Ok(());
            }
            Field::Adjust(i) => {
                let v = num()?.clamp(-100, 100);
                self.writable()?;
                self.before();
                self.doc.editable().unwrap().adjust(i, v as i16);
                return Ok(());
            }
            Field::Feather => {
                self.inspector.feather = num()?.clamp(1, 128) as u32;
                return Ok(());
            }
            _ => {}
        }
        if matches!(field, Field::Custom | Field::ImageSize | Field::CanvasSize) {
            let (w, h) = s
                .split_once(['x', 'X', '×'])
                .ok_or("Enter the size as width x height.")?;
            let d = Document::new(
                w.trim().parse().map_err(|_| "Invalid width.")?,
                h.trim().parse().map_err(|_| "Invalid height.")?,
            )?;
            if field == Field::Custom {
                if self.confirm()? {
                    self.blank(d)?
                }
            } else {
                let mut next = self.doc.clone();
                renart_core::tools::resize(&mut next, d.w, d.h, field == Field::ImageSize)?;
                self.before();
                self.doc = next;
                self.reset_view();
                self.ws.deselect();
            }
            return Ok(());
        }
        match field {
            Field::Strength => {
                self.ws.strength = num()?.clamp(1, 100) as u8;
                return Ok(());
            }
            Field::Hardness => {
                self.ws.hard = num()?.clamp(0, 100) as u8;
                return Ok(());
            }
            Field::Tolerance => {
                self.ws.tolerance = num()?.clamp(0, 255) as u8;
                return Ok(());
            }
            _ => {}
        }
        if field == Field::Radius {
            self.radius = num()?.clamp(1, 300) as u32;
            return Ok(());
        }
        self.writable()?;
        let mut l = self.doc.current().unwrap().clone();
        match field {
            Field::Text | Field::Size => {
                if let Content::Text(t, _) = &mut l.content {
                    if field == Field::Text {
                        if l.name == t.text {
                            l.name = value.to_string()
                        }
                        t.text = value.to_string()
                    } else {
                        t.size = num()?.clamp(5, 600) as u32
                    }
                    self.retype(l, true)?;
                }
                return Ok(());
            }
            Field::Name => {
                if s.is_empty() || s.len() > 512 {
                    return Err("Choose a shorter, nonempty layer name.".into());
                }
                l.name = s.into()
            }
            Field::X => l.x = num()?.clamp(-100000, 100000),
            Field::Y => l.y = num()?.clamp(-100000, 100000),
            Field::W => l.resize(num()?.clamp(1, 32768) as u32, l.h),
            Field::Height => l.resize(l.w, num()?.clamp(1, 32768) as u32),
            _ => return Ok(()),
        }
        self.replace_layer(l)
    }
    pub fn replace_layer(&mut self, l: Layer) -> Result<()> {
        let old = self.doc.current().ok_or("Select a layer.")?;
        if self.doc.size() + l.bytes() - old.bytes() > renart_core::DOCUMENT_BYTES {
            return Err("This change exceeds the pixel budget.".into());
        }
        self.before();
        self.doc.layers[self.doc.active] = l;
        Ok(())
    }
    fn retype(&mut self, mut l: Layer, resize: bool) -> Result<()> {
        if let Content::Text(t, img) = &mut l.content {
            let (sx, sy) = (l.w as f32 / img.w as f32, l.h as f32 / img.h as f32);
            *img = text_image(t)?;
            if resize {
                l.w = ((img.w as f32 * sx).round() as u32).clamp(1, 32768);
                l.h = ((img.h as f32 * sy).round() as u32).clamp(1, 32768);
            }
        }
        self.replace_layer(l)
    }
    pub fn execute(&mut self, a: A, r: R) -> Result<()> {
        self.drag = None;
        let h = self.hwnd;
        let pop = |v: &[&str]| popup(h, r.l, r.b + 1, v);
        match a {
            A::New => {
                if let Some(i) = pop(&crate::workspace::PRESET_MENU) {
                    self.preset(i)?
                }
            }
            A::Preset(i) => self.preset(i)?,
            A::Recent(i) => {
                if let Some(path) = self.ws.recent.get(i).cloned() {
                    self.load(&path, false)?
                }
            }
            A::Cmd(cmd) => self.command(cmd, r)?,
            A::Dock(c) => self.control(c, r)?,
            A::Menu(i) => self.show_menu(i, r)?,
            A::Open | A::Picture => {
                if let Some(p) = io::choose(h, false, if a == A::Open { "lyr" } else { "" }) {
                    self.load(&p, a == A::Picture)?
                }
            }
            A::Save | A::As => {
                self.save(a == A::As)?;
            }
            A::Export => {
                if let Some(i) = pop(&[
                    "PNG image...",
                    "JPEG image...",
                    "Layered Photoshop copy...",
                    "Illustration / SVG...",
                    "Motion / Lottie...",
                    "Video / OpenTimelineIO...",
                    "Layers / OpenRaster...",
                    "Photo settings / XMP...",
                ]) {
                    self.output(i)?
                }
            }
            A::Help => {
                info(h, HELP, 0x40);
            }
            A::Undo | A::Redo => {
                if if a == A::Undo {
                    self.history.undo(&mut self.doc)
                } else {
                    self.history.redo(&mut self.doc)
                } {
                    self.ws.deselect();
                    if !self
                        .doc
                        .current()
                        .is_some_and(|l| l.mask.is_some() && l.mask_enabled)
                    {
                        self.inspector.paint = None
                    }
                    self.rebuild = true;
                    self.dirty = true;
                    self.reveal();
                    self.status.clear()
                }
            }
            A::Zoom(n) => {
                if n == 0 {
                    self.reset_view()
                } else {
                    let z = self.page.w() as f32 / self.doc.w as f32;
                    self.small = false;
                    self.zoom = if n == 100 {
                        1.0
                    } else {
                        (z * if n > 0 { 1.25 } else { 0.8 }).clamp(0.01, 12.)
                    };
                    self.pan = (0, 0);
                }
            }
            A::Preview => {
                self.small = !self.small;
            }
            A::Tool(t) => {
                self.tool = t;
                self.inspector.balance = false;
                self.inspector.paint = None;
                if t != Tool::Clone {
                    self.ws.clone_from = None
                }
                self.ws.path.clear();
                self.small = false;
                self.status.clear();
            }
            A::Type => {
                let mut l = demo::title("Your text", (self.doc.h / 7).clamp(8, 180), 0, self.ink)?;
                l.fit(self.doc.w, self.doc.h);
                self.add(l)?;
                self.inspector.fold_tools = false;
                self.refresh();
                self.layout_now()?;
                self.enter(Field::Text)?
            }
            A::Box => {
                let mut l = Layer::new("Rectangle", Content::Rect(self.ink));
                l.resize((self.doc.w / 3).max(1), (self.doc.h / 5).max(1));
                l.fit(self.doc.w, self.doc.h);
                self.add(l)?
            }
            A::PaintLayer => {
                self.add(Layer::new(
                    "Paint",
                    Content::Raster(Image::new(self.doc.w, self.doc.h, 0)?),
                ))?;
                self.tool = Tool::Brush;
            }
            A::Ink => {
                if let Some(c) = io::color(h, self.ink, &mut self.palette) {
                    self.ink = c
                }
            }
            A::Duplicate => {
                let mut l = self.doc.current().ok_or("Select a layer first.")?.clone();
                l.locked = false;
                l.x = (l.x + 12).min(100000);
                l.y = (l.y + 12).min(100000);
                self.add(l)?
            }
            A::Delete => {
                self.writable()?;
                self.before();
                self.doc.remove();
                self.choose_tab();
                self.reveal();
            }
            A::Shift(n) => {
                self.writable()?;
                self.before();
                self.doc.shift(n);
                self.reveal();
            }
            A::Pick(i) => {
                if i < self.doc.layers.len() {
                    self.doc.active = i;
                    self.choose_tab();
                    self.status.clear();
                }
            }
            A::Visible(i) | A::Lock(i) => {
                if i < self.doc.layers.len() {
                    self.before();
                    let l = &mut self.doc.layers[i];
                    if a == A::Visible(i) {
                        l.visible = !l.visible
                    } else {
                        l.locked = !l.locked
                    }
                }
            }
            A::Scroll(n) => {
                self.offset = (self.offset as i32 + n)
                    .clamp(0, self.doc.layers.len().saturating_sub(self.rows) as i32)
                    as usize
            }
            A::Field(f) => self.enter(f)?,
            A::Tone(i) => self.start_adjustment(crate::adjust::Parameter::Tone(i), r)?,
            A::Reset => {
                self.writable()?;
                self.before();
                let l = self.doc.editable().unwrap();
                l.tone = [0; 3];
                l.grade = [0; 6];
            }
            A::Opacity => self.start_adjustment(crate::adjust::Parameter::Opacity, r)?,
            A::Blend => {
                self.writable()?;
                if let Some(n) = pop(&Blend::NAMES) {
                    self.before();
                    self.doc.editable().unwrap().blend = Blend::ALL[n];
                }
            }
            A::Flip => self.command(Cmd::FlipH, r)?,
            A::Center | A::Fit | A::Flatten => {
                self.writable()?;
                let mut l = self.doc.current().unwrap().clone();
                match a {
                    A::Center => {
                        l.x = (self.doc.w as i32 - l.w as i32) / 2;
                        l.y = (self.doc.h as i32 - l.h as i32) / 2;
                    }
                    A::Fit => {
                        let ratio =
                            (self.doc.w as f32 / l.w as f32).min(self.doc.h as f32 / l.h as f32);
                        l.resize(
                            (ratio * l.w as f32).round() as u32,
                            (ratio * l.h as f32).round() as u32,
                        );
                        l.fit(self.doc.w, self.doc.h);
                    }
                    A::Flatten => {
                        if let Content::Text(_, img) = &l.content {
                            l.content = Content::Raster(img.clone())
                        }
                    }
                    _ => {}
                }
                self.replace_layer(l)?
            }
            A::Font | A::Shadow | A::Outline | A::Color => {
                self.writable()?;
                let mut l = self.doc.current().unwrap().clone();
                match &mut l.content {
                    Content::Text(t, _) => {
                        match a {
                            A::Font => {
                                if let Some(n) = pop(&FACES) {
                                    t.face = n as u8
                                } else {
                                    return Ok(());
                                }
                            }
                            A::Outline => {
                                if let Some(n) =
                                    pop(&["Off", "2 px", "4 px", "8 px", "12 px", "16 px"])
                                {
                                    t.outline = [0, 2, 4, 8, 12, 16][n]
                                } else {
                                    return Ok(());
                                }
                            }
                            A::Shadow => t.shadow = !t.shadow,
                            A::Color => {
                                if let Some(c) = io::color(h, t.color, &mut self.palette) {
                                    t.color = c
                                } else {
                                    return Ok(());
                                }
                            }
                            _ => {}
                        }
                        self.retype(l, true)?
                    }
                    Content::Rect(c) if a == A::Color => {
                        if let Some(v) = io::color(h, *c, &mut self.palette) {
                            *c = v;
                            self.replace_layer(l)?
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}
pub fn file_title(p: &Path) -> String {
    p.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .take(100)
        .collect()
}
pub const HELP:&str="RenART Canvas /   0.10.0\n\nCtrl+N   New canvas      Ctrl+O   Open image or project\nCtrl+S   Save project      Ctrl+Shift+S   Save as\nCtrl+E   Export image     Ctrl+V   Paste screenshot\nCtrl+Z / Y   Undo / redo     Ctrl+J   Duplicate or copy selection\n\nV   Move     T   Add text     I   Eyedropper     U   Rectangle\nB   Brush     E   Erase     H   Pan     [ / ]   Brush size\nArrow keys   Nudge      Shift+arrow   Move 10 px\nDelete   Clear selection or remove layer      F2   Rename layer\n\nDrag the lower-right handle to resize. Hold Shift for free sizing.\nM marquee / L lasso / W wand / C crop / G gradient\nS clone stamp (Alt-click to sample) / Ctrl+D deselect\nDouble-click text to edit. Enter applies a field, Esc cancels.\nShift-drag sliders for precision. Ctrl+wheel changes one step.\nWheel changes zoom or scrolls layers. Middle drag pans.\n0   Fit      1   Actual size      P   Thumbnail preview\n\nDrop images to add them. Use the + button for a blank paint layer.\nArtwork, projects and edits stay on this computer.";
