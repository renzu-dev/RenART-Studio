use crate::{
    editor::{file_title, Action as A, Editor, Field, Tool},
    io,
    win::*,
};
use renart_core::{
    tools::{self, Filter},
    Content, Document, Image, Layer, Mask, Result,
};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmd {
    Home,
    Resume,
    ClearHistory,
    Composite,
    SavePsd,
    All,
    None,
    Inverse,
    Mask,
    RemoveMask,
    InvertMask,
    Copy,
    Crop,
    Merge,
    Flatten,
    FlipH,
    FlipV,
    Rotate,
    Fill,
    Back,
    Swap,
    Default,
    Filter(Filter),
    Raster,
    Grid,
    Rulers,
    Paste,
    Sample,
}
use Cmd as C;
pub const MENUS: [&str; 8] = [
    "File", "Edit", "Image", "Layer", "Select", "Filter", "View", "Help",
];
pub fn menu(i: usize) -> Vec<(&'static str, A)> {
    let cmd = A::Cmd;
    match i {
        0 => vec![
            ("Home", cmd(C::Home)),
            ("New project...\tCtrl+N", A::New),
            ("Open...\tCtrl+O", A::Open),
            ("Open PSD composite...", cmd(C::Composite)),
            ("Place image...\tCtrl+Shift+I", A::Picture),
            ("Save project\tCtrl+S", A::Save),
            ("Save project as...\tCtrl+Shift+S", A::As),
            ("Save Photoshop copy...", cmd(C::SavePsd)),
            ("Export...\tCtrl+E", A::Export),
        ],
        1 => vec![
            ("Undo\tCtrl+Z", A::Undo),
            ("Redo\tCtrl+Y", A::Redo),
            ("Paste image\tCtrl+V", cmd(C::Paste)),
            ("Fill foreground\tAlt+Backspace", cmd(C::Fill)),
            ("Clear pixels\tDelete", cmd(C::Filter(Filter::Clear))),
            ("Swap colors\tX", cmd(C::Swap)),
            ("Reset colors\tD", cmd(C::Default)),
        ],
        2 => vec![
            ("Image size...", A::Field(Field::ImageSize)),
            ("Canvas size...", A::Field(Field::CanvasSize)),
            ("Crop to selection", cmd(C::Crop)),
            ("Rotate layer 90 degrees clockwise", cmd(C::Rotate)),
            ("Flip layer horizontally", A::Flip),
            ("Flip layer vertically", cmd(C::FlipV)),
            ("Fit layer to canvas", A::Fit),
            ("Center layer", A::Center),
        ],
        3 => vec![
            ("New paint layer\tCtrl+Shift+N", A::PaintLayer),
            ("New text layer\tT", A::Type),
            ("Add centered rectangle", A::Box),
            ("Duplicate layer", A::Duplicate),
            ("Layer via copy\tCtrl+J", cmd(C::Copy)),
            ("Add mask or use selection", cmd(C::Mask)),
            ("Invert layer mask", cmd(C::InvertMask)),
            ("Remove layer mask", cmd(C::RemoveMask)),
            ("Raise layer", A::Shift(1)),
            ("Lower layer", A::Shift(-1)),
            ("Rasterize layer", cmd(C::Raster)),
            ("Merge down\tCtrl+M", cmd(C::Merge)),
            ("Flatten visible image", cmd(C::Flatten)),
            ("Delete layer", A::Delete),
        ],
        4 => vec![
            ("Select all\tCtrl+A", cmd(C::All)),
            ("Deselect\tCtrl+D", cmd(C::None)),
            ("Inverse\tCtrl+Shift+K", cmd(C::Inverse)),
            ("Rectangle\tM", A::Tool(Tool::Marquee)),
            ("Ellipse\tShift+M", A::Tool(Tool::OvalSelect)),
            ("Lasso\tL", A::Tool(Tool::Lasso)),
            ("Magic wand\tW", A::Tool(Tool::Wand)),
            ("Make layer mask", cmd(C::Mask)),
        ],
        5 => vec![
            ("Invert\tCtrl+I", cmd(C::Filter(Filter::Invert))),
            ("Black and white", cmd(C::Filter(Filter::Mono))),
            ("Sepia", cmd(C::Filter(Filter::Sepia))),
            ("Threshold", cmd(C::Filter(Filter::Threshold))),
            ("Posterize", cmd(C::Filter(Filter::Posterize))),
            ("Blur", cmd(C::Filter(Filter::Blur))),
            ("Sharpen", cmd(C::Filter(Filter::Sharpen))),
        ],
        6 => vec![
            ("Fit on screen\t0", A::Zoom(0)),
            ("Actual pixels\t1", A::Zoom(100)),
            ("Zoom in\t+", A::Zoom(1)),
            ("Zoom out\t-", A::Zoom(-1)),
            ("Thumbnail preview\tP", A::Preview),
            ("Toggle rulers\tCtrl+R", cmd(C::Rulers)),
            ("Rule of thirds guides\tCtrl+G", cmd(C::Grid)),
        ],
        _ => vec![
            ("Keyboard shortcuts\tF1", A::Help),
            ("Open training document", cmd(C::Sample)),
        ],
    }
}
impl Editor {
    pub fn show_menu(&mut self, i: usize, r: R) -> Result<()> {
        let options = menu(i);
        let names: Vec<_> = options.iter().map(|(s, _)| *s).collect();
        if let Some(n) = popup(self.hwnd, r.l, r.b, &names) {
            self.execute(options[n].1, r)?
        }
        Ok(())
    }
    pub fn output(&mut self, n: usize) -> Result<()> {
        let ext = ["png", "jpg", "psd", "svg", "json", "otio", "ora", "xmp"][n];
        if let Some(p) = io::choose(self.hwnd, true, ext) {
            self.refresh();
            if io::extension(&p) != ext && !(ext == "jpg" && io::extension(&p) == "jpeg") {
                return Err(format!("Choose a .{ext} filename."));
            }
            match n {
                0 | 1 => io::export(&self.flat, &p)?,
                2 => {
                    if p.exists() {
                        return Err("PSD export creates a new copy. Choose a new filename to protect the original.".into());
                    }
                    io::save(&self.doc, &p)?;
                    self.ws.remember(&p);
                }
                _ => crate::exchange::write(&self.doc, &p)?,
            }
            self.status = if n == 2 {
                "PSD copy exported with pixel layers. Save LYR to retain editable type.".into()
            } else {
                format!(
                    "Exported {}",
                    p.file_name().unwrap_or_default().to_string_lossy()
                )
            };
        }
        Ok(())
    }
    pub fn mask_filter(&mut self, m: Option<&Mask>, f: Filter) -> Result<()> {
        self.writable()?;
        let mut l = self.doc.current().unwrap().clone();
        tools::apply(&mut l, m, f)?;
        self.replace_layer(l)
    }
    pub fn command(&mut self, c: Cmd, r: R) -> Result<()> {
        match c {
            C::Home => {
                self.ws.home = true;
                self.drag = None;
                self.ws.source = None;
                self.hover = None;
            }
            C::Resume => {
                if self.ws.opened {
                    self.ws.home = false
                }
            }
            C::ClearHistory => self.ws.clear(),
            C::Sample => {
                if self.confirm()? {
                    self.replace(crate::demo::sample()?, None, "Afterglow".into())
                }
            }
            C::Composite => {
                if let Some(p) = io::choose(self.hwnd, false, "psd") {
                    if self.confirm()? {
                        let layer = io::read_psd(&p, true)?;
                        self.replace(layer.doc, None, file_title(&p));
                        self.status = layer.notice;
                        self.ws.remember(&p)
                    }
                }
            }
            C::SavePsd => self.output(2)?,
            C::Grid => self.ws.guides = !self.ws.guides,
            C::Rulers => self.ws.rulers = !self.ws.rulers,
            C::Paste => self.import(io::paste(self.hwnd)?, "Clipboard")?,
            C::Back => {
                if let Some(c) = io::color(self.hwnd, self.ws.bg, &mut self.palette) {
                    self.ws.bg = c
                }
            }
            C::Swap => std::mem::swap(&mut self.ws.bg, &mut self.ink),
            C::Default => {
                self.ink = 0xff000000;
                self.ws.bg = 0xffffffff;
            }
            C::All => self.ws.set(Mask::new(self.doc.w, self.doc.h, 255)?),
            C::None => self.ws.deselect(),
            C::Inverse => {
                let mut m = self.ws.select.take().ok_or("Make a selection first.")?;
                m.invert();
                self.ws.set(m)
            }
            C::Crop => {
                let b = self
                    .ws
                    .select
                    .as_ref()
                    .and_then(Mask::bounds)
                    .ok_or("Drag the crop tool or make a selection first.")?;
                let mut doc = self.doc.clone();
                tools::crop(&mut doc, b)?;
                self.before();
                self.doc = doc;
                self.ws.deselect();
                self.pan = (0, 0);
                self.zoom = 0.;
                self.tool = Tool::Move;
                self.inspector.paint = None;
                self.inspector.balance = false;
            }
            C::Mask | C::RemoveMask | C::InvertMask => {
                self.writable()?;
                let mut l = self.doc.current().unwrap().clone();
                match c {
                    C::Mask => {
                        l.mask = Some(if let Some(m) = self.ws.select.as_ref() {
                            tools::local_mask(&l, m)?
                        } else if l.mask.is_none() {
                            Mask::new(l.w, l.h, 255)?
                        } else {
                            return Err("Make a selection to replace the current mask.".into());
                        });
                        l.mask_enabled = true;
                        l.mask_density = 100;
                    }
                    C::RemoveMask => {
                        l.mask.take().ok_or("This layer has no mask.")?;
                        l.mask_density = 100;
                        l.mask_enabled = true;
                        self.inspector.paint = None;
                    }
                    _ => l.mask.as_mut().ok_or("This layer has no mask.")?.invert(),
                }
                self.replace_layer(l)?;
                self.inspector.fold_tools = false;
                self.inspector.tab = 2;
                self.inspector.balance = false;
                self.ws.deselect()
            }
            C::Fill | C::Filter(_) => {
                let f = if let C::Filter(f) = c {
                    f
                } else {
                    Filter::Fill(self.ink)
                };
                let select = self.ws.select.clone();
                self.mask_filter(select.as_ref(), f)?
            }
            C::Copy => {
                if let Some(m) = &self.ws.select {
                    let (x, y, right, bottom) = m.bounds().ok_or("The selection is empty.")?;
                    let l = self.doc.current().ok_or("Select a layer first.")?;
                    let mut im = Image::new((right - x) as u32, (bottom - y) as u32, 0)?;
                    for (k, px) in im.data().iter_mut().enumerate() {
                        let u = k as i32 % (right - x) + x;
                        let v = k as i32 / (right - x) + y;
                        let c = l.tone_pixel(l.sample(u, v));
                        *px = (c & 0xffffff)
                            | (((c >> 24) * m.get(u as u32, v as u32) as u32 / 255) << 24);
                    }
                    self.add(Layer::new("Selection", Content::Raster(im)).at(x, y))?;
                    self.ws.deselect()
                } else {
                    self.execute(A::Duplicate, r)?
                }
            }
            C::Raster | C::FlipH | C::FlipV | C::Rotate => {
                self.writable()?;
                let mut l = self.doc.current().unwrap().clone();
                let (w, h) = (l.w, l.h);
                if c != C::Raster {
                    let operation = match c {
                        C::FlipH => tools::Transform::FlipH,
                        C::FlipV => tools::Transform::FlipV,
                        _ => tools::Transform::Clockwise,
                    };
                    tools::transform(&mut l, operation)?;
                } else if let Content::Text(_, img) = &l.content {
                    l.content = Content::Raster(img.clone())
                } else if let Content::Rect(col) = l.content {
                    l.content = Content::Raster(Image::new(w, h, col)?)
                }
                self.replace_layer(l)?
            }
            C::Flatten | C::Merge => {
                let mut d = self.doc.clone();
                let mut part = Document::new(d.w, d.h)?;
                let index = if c == C::Merge {
                    let n = d.active;
                    if n < 1 || d.layers[n - 1..=n].iter().any(|l| !l.visible || l.locked) {
                        return Err("Choose two adjacent visible unlocked layers.".into());
                    }
                    part.layers = d.layers.drain(n - 1..=n).collect();
                    n - 1
                } else {
                    part.layers = std::mem::take(&mut d.layers);
                    0
                };
                let im = part.render();
                if d.size() + im.bytes() > renart_core::DOCUMENT_BYTES {
                    return Err("Merge exceeds the pixel budget.".into());
                }
                d.layers
                    .insert(index, Layer::new("Merged", Content::Raster(im)));
                d.active = index;
                self.before();
                self.doc = d;
                self.choose_tab();
                self.reveal();
                self.ws.deselect()
            }
        }
        Ok(())
    }
}
