use crate::commands::Cmd as C;
use crate::{adjust::Parameter, controls};
use crate::{
    editor::{Action as A, Drag, Editor, Field, Tool},
    io,
    win::*,
};
use renart_core::{
    tools::{self, Filter, Stroke},
    Content, Image, Layer, Result,
};
impl Editor {
    pub fn hit(&self, x: i32, y: i32) -> Option<(R, A)> {
        self.hits.iter().copied().find(|(r, a)| {
            r.has(x, y) || (Parameter::from_action(*a).is_some() && controls::hit(*r, x, y))
        })
    }
    pub fn point(&self, x: i32, y: i32) -> (i32, i32) {
        let p = self.page;
        (
            (((x - p.l) as f64 * self.doc.w as f64 / p.w().max(1) as f64).floor() as i32)
                .clamp(-100000, 100000),
            (((y - p.t) as f64 * self.doc.h as f64 / p.h().max(1) as f64).floor() as i32)
                .clamp(-100000, 100000),
        )
    }
    pub fn press(&mut self, x: i32, y: i32, double: bool, middle: bool) -> Result<()> {
        self.moving = false;
        self.drag = None;
        if !middle {
            if let Some((r, a)) = self.hit(x, y) {
                if double {
                    if let Some(p) = Parameter::from_action(a) {
                        return self.reset_adjustment(p);
                    }
                }
                if let A::Pick(i) = a {
                    if double && i < self.doc.layers.len() {
                        self.doc.active = i;
                        self.inspector.fold_tools = false;
                        self.inspector.tab = 1;
                        self.inspector.paint = None;
                        self.layout_now()?;
                        return self.enter(Field::Name);
                    }
                }
                self.execute(a, r)?;
                if self.drag.is_some() {
                    self.motion(x, y)
                }
                return Ok(());
            }
        }
        if self.ws.home || !self.stage.has(x, y) {
            return Ok(());
        }
        if self.small {
            self.small = false;
            return Ok(());
        }
        if self.tool == Tool::Pan || middle || key(32) {
            self.drag = Some(Drag::Pan(x, y, self.pan.0, self.pan.1));
            return Ok(());
        }
        let (u, v) = self.point(x, y);
        if self.tool == Tool::Move && self.grip.has(x, y) {
            if let Some(l) = self.doc.current().filter(|l| l.visible && !l.locked) {
                self.drag = Some(Drag::Size(u, v, l.w, l.h))
            }
            return Ok(());
        }
        if !self.page.has(x, y) {
            return Ok(());
        }
        if self.inspector.balance {
            self.writable()?;
            let p = self.doc.current().unwrap().raw(u, v);
            if p >> 24 == 0 {
                return Err("Sample an opaque neutral area on this layer.".into());
            }
            self.before();
            self.doc.editable().unwrap().neutralize(p);
            self.inspector.balance = false;
            self.tool = self.inspector.prior;
            self.status = "White balance sampled from this layer.".into();
            return Ok(());
        }
        if self.inspector.paint.is_some() && self.tool == Tool::Brush {
            self.writable()?;
            if self
                .doc
                .current()
                .is_some_and(|l| l.mask.is_some() && l.mask_enabled)
            {
                self.before();
                self.drag = Some(Drag::Paint(u, v));
                self.motion(x, y);
                return Ok(());
            }
            self.inspector.paint = None;
            return Err("Select an enabled mask to paint.".into());
        }
        match self.tool {
            Tool::Move => {
                let selected = self.doc.pick(u, v).or_else(|| {
                    self.doc
                        .current()
                        .filter(|l| l.visible && !l.locked && l.contains(u, v))
                        .map(|_| self.doc.active)
                });
                if let Some(i) = selected {
                    if self.doc.active != i {
                        self.doc.active = i;
                        self.choose_tab();
                    }
                    self.reveal();
                    self.status.clear();
                    let l = &self.doc.layers[i];
                    if double && matches!(l.content, Content::Text(_, _)) {
                        self.inspector.tab = 1;
                        self.inspector.fold_tools = false;
                        self.layout_now()?;
                        return self.enter(Field::Text);
                    }
                    self.drag = Some(Drag::Move(u, v, l.x, l.y))
                }
            }
            Tool::Dropper => {
                self.refresh();
                self.ink =
                    self.flat.pixels[(v as u32 * self.doc.w + u as u32) as usize] | 0xff000000;
                self.status = format!("Sampled #{:06X}", self.ink & 0xffffff);
            }
            Tool::Zoom => self.execute(A::Zoom(if key(18) { -1 } else { 1 }), R::default())?,
            Tool::Wand => {
                self.refresh();
                self.ws
                    .set(tools::flood(&self.flat, (u, v), self.ws.tolerance, None)?)
            }
            Tool::Bucket => {
                self.refresh();
                let mask = tools::flood(
                    &self.flat,
                    (u, v),
                    self.ws.tolerance,
                    self.ws.select.as_ref(),
                )?;
                if self
                    .doc
                    .current()
                    .is_none_or(|l| l.locked || !matches!(l.content, Content::Raster(_)))
                {
                    let mut l = Layer::new(
                        "Fill",
                        Content::Raster(Image::new(self.doc.w, self.doc.h, 0)?),
                    );
                    tools::apply(&mut l, Some(&mask), Filter::Fill(self.ink))?;
                    self.add(l)?;
                    self.tool = Tool::Bucket;
                } else {
                    self.mask_filter(Some(&mask), Filter::Fill(self.ink))?
                }
            }
            t if t.stroke() => {
                let suitable = self.doc.current().is_some_and(|l| {
                    !l.locked && l.visible && matches!(l.content, Content::Raster(_))
                });
                if t == Tool::Clone {
                    if key(18) {
                        self.ws.clone_from = Some((u, v));
                        self.status = "Source set. Drag to clone.".into();
                        return Ok(());
                    }
                    let origin = self.ws.clone_from.ok_or(
                        "Alt-click a point on the active pixel layer to set the clone source.",
                    )?;
                    self.ws.offset = (origin.0 - u, origin.1 - v);
                }
                if !suitable {
                    if !matches!(t, Tool::Pencil | Tool::Brush) {
                        return Err("Select an unlocked visible pixel layer.".into());
                    }
                    self.add(Layer::new(
                        "Paint",
                        Content::Raster(Image::new(self.doc.w, self.doc.h, 0)?),
                    ))?;
                    self.tool = t;
                } else {
                    self.before()
                }
                self.ws.source = if matches!(t, Tool::Brush | Tool::Pencil | Tool::Erase) {
                    None
                } else {
                    self.doc.current().and_then(|l| l.image().cloned())
                };
                self.drag = Some(Drag::Paint(u, v));
                self.motion(x, y);
            }
            Tool::Pan => {}
            _ => {
                self.ws.path.clear();
                self.ws.path.push((u, v));
                self.drag = Some(Drag::Region((u, v), (u, v)))
            }
        }
        Ok(())
    }
    pub fn release(&mut self, x: i32, y: i32) -> Result<()> {
        if !matches!(self.drag, Some(Drag::Paint(_, _))) {
            self.motion(x, y);
        }
        self.ws.source = None;
        if self.sliding() {
            self.finish_adjustment(false);
            return Ok(());
        }
        if let Some(Drag::Region(a, b)) = self.drag.take() {
            let t = self.tool;
            match t {
                Tool::Marquee | Tool::OvalSelect | Tool::Lasso | Tool::Crop => {
                    let m = tools::selection(self.doc.w, self.doc.h, a, b, t, &self.ws.path)?;
                    self.ws.set(m);
                    if t == Tool::Crop {
                        self.status = "Press Enter to crop or Esc to cancel.".into()
                    }
                }
                Tool::Gradient | Tool::Radial => {
                    self.add(tools::gradient(
                        &self.doc,
                        self.ws.select.as_ref(),
                        a,
                        b,
                        self.ink,
                        self.ws.bg,
                        t == Tool::Radial,
                    )?)?;
                }
                Tool::Rectangle | Tool::Ellipse | Tool::Triangle | Tool::Line => {
                    self.add(tools::shape(&self.doc, t, a, b, self.ink, self.radius)?)?;
                }
                _ => {}
            }
        }
        Ok(())
    }
    pub fn motion(&mut self, x: i32, y: i32) {
        let (u, v) = self.point(x, y);
        match self.drag {
            Some(Drag::Pan(a, b, dx, dy)) => {
                self.pan = (
                    (dx + x - a).clamp(-120000, 120000),
                    (dy + y - b).clamp(-120000, 120000),
                );
                return;
            }
            Some(Drag::Move(a, b, left, top)) => {
                if !self.moving {
                    if (u, v) == (a, b) {
                        return;
                    }
                    self.before();
                    self.moving = true
                }
                if let Some(l) = self.doc.editable() {
                    l.x = (left + u - a).clamp(-100000, 100000);
                    l.y = (top + v - b).clamp(-100000, 100000)
                }
            }
            Some(Drag::Size(a, b, w, h)) => {
                if !self.moving {
                    if (u, v) == (a, b) {
                        return;
                    }
                    self.before();
                    self.moving = true
                }
                let mut dw = (w as i32 + u - a).clamp(1, 32768) as u32;
                let mut dh = (h as i32 + v - b).clamp(1, 32768) as u32;
                if !key(16) {
                    let scale = if (u - a).abs() > (v - b).abs() {
                        dw as f64 / w as f64
                    } else {
                        dh as f64 / h as f64
                    };
                    dw = (w as f64 * scale).round() as u32;
                    dh = (h as f64 * scale).round() as u32
                }
                if let Some(l) = self.doc.editable() {
                    l.resize(dw, dh)
                }
            }
            Some(Drag::Region(a, _)) => {
                let end = (
                    u.clamp(0, self.doc.w as i32 - 1),
                    v.clamp(0, self.doc.h as i32 - 1),
                );
                self.drag = Some(Drag::Region(a, end));
                if self.tool == Tool::Lasso
                    && self.ws.path.len() < 4096
                    && self.ws.path.last() != Some(&end)
                {
                    self.ws.path.push(end)
                }
                return;
            }
            Some(Drag::Paint(a, b)) => {
                let end = (
                    u.clamp(0, self.doc.w as i32 - 1),
                    v.clamp(0, self.doc.h as i32 - 1),
                );
                if let Some(l) = self.doc.editable() {
                    let stroke = Stroke {
                        tool: self.tool,
                        color: self.ink,
                        radius: self.radius,
                        opacity: self.ws.strength,
                        hardness: self.ws.hard,
                        selection: self.ws.select.as_ref(),
                        source: self.ws.source.as_ref(),
                        offset: self.ws.offset,
                    };
                    if let Some(reveal) = self.inspector.paint {
                        stroke.mask(l, (a, b), end, reveal)
                    } else {
                        stroke.draw(l, (a, b), end)
                    }
                }
                self.drag = Some(Drag::Paint(end.0, end.1))
            }
            Some(Drag::Picker(hue, r)) => {
                self.pick_color(hue, r, x, y);
                return;
            }
            Some(Drag::Slider(p, mut slide)) => {
                let v = slide.update(x, key(16));
                self.drag = Some(Drag::Slider(p, slide));
                self.change_adjustment(p, v);
                return;
            }
            Some(Drag::Hue(mut slide, hsv, old)) => {
                let hue = slide.update(y, key(16));
                self.inspector.hsv[0] = hue as f32 / 3600.;
                self.ink = renart_core::color::rgb(self.inspector.hsv);
                self.inspector.last = self.ink;
                self.drag = Some(Drag::Hue(slide, hsv, old));
                return;
            }
            None => return,
        }
        self.rebuild = true;
    }
    pub fn cancel_control(&mut self) {
        if let Some(Drag::Hue(_, hsv, old)) = self.drag {
            self.inspector.hsv = hsv;
            self.inspector.last = old;
            self.ink = old;
            self.drag = None;
        } else {
            self.finish_adjustment(true)
        }
    }
    pub fn shortcut(&mut self, k: usize, ctrl: bool, shift: bool) -> Result<()> {
        if k == 27 && self.drag.is_some() {
            self.cancel_control();
            return Ok(());
        }
        if self.drag.is_some() {
            return Ok(());
        }
        if self.ws.home && !(ctrl && !shift && matches!(k, 78 | 79) || k == 112) {
            if self.ws.opened && k == 27 {
                self.ws.home = false
            }
            return Ok(());
        }
        if k == 27 && (self.inspector.paint.is_some() || self.inspector.balance) {
            self.inspector.paint = None;
            if self.inspector.balance {
                self.tool = self.inspector.prior;
                self.inspector.balance = false
            }
            self.status.clear();
            return Ok(());
        }
        let a = if ctrl {
            match k {
                78 if shift => A::PaintLayer,
                78 => A::New,
                65 => A::Cmd(C::All),
                74 => A::Cmd(C::Copy),
                75 if shift => A::Cmd(C::Inverse),
                77 => A::Cmd(C::Merge),
                73 if shift => A::Picture,
                73 => A::Cmd(C::Filter(Filter::Invert)),
                82 => A::Cmd(C::Rulers),
                71 => A::Cmd(C::Grid),
                79 => A::Open,
                83 if shift => A::As,
                83 => A::Save,
                69 => A::Export,
                90 if shift => A::Redo,
                90 => A::Undo,
                89 => A::Redo,
                68 => A::Cmd(C::None),
                86 => return self.import(io::paste(self.hwnd)?, "Clipboard"),
                _ => return Ok(()),
            }
        } else {
            match k {
                112 => A::Help,
                113 => A::Field(Field::Name),
                27 => A::Cmd(C::None),
                13 if self.tool == Tool::Crop => A::Cmd(C::Crop),
                46 if self.ws.select.is_some() => A::Cmd(C::Filter(Filter::Clear)),
                46 => A::Delete,
                77 => A::Tool(if shift {
                    Tool::OvalSelect
                } else {
                    Tool::Marquee
                }),
                76 => A::Tool(Tool::Lasso),
                87 => A::Tool(Tool::Wand),
                67 => A::Tool(Tool::Crop),
                83 => A::Tool(Tool::Clone),
                71 => A::Tool(if shift { Tool::Bucket } else { Tool::Gradient }),
                88 => A::Cmd(C::Swap),
                68 => A::Cmd(C::Default),
                90 => A::Tool(Tool::Zoom),
                85 => A::Tool(Tool::Rectangle),
                84 => A::Type,
                73 => A::Tool(Tool::Dropper),
                82 => A::Tool(Tool::Rectangle),
                72 => A::Tool(Tool::Pan),
                66 => A::Tool(if shift { Tool::Pencil } else { Tool::Brush }),
                69 => A::Tool(Tool::Erase),
                86 => A::Tool(Tool::Move),
                80 => A::Preview,
                48 => A::Zoom(0),
                49 => A::Zoom(100),
                187 | 107 => A::Zoom(1),
                189 | 109 => A::Zoom(-1),
                219 | 221 => {
                    self.radius =
                        (self.radius as i32 + if k == 219 { -2 } else { 2 }).clamp(1, 300) as u32;
                    return Ok(());
                }
                37..=40 => {
                    self.writable()?;
                    let (dx, dy) = [(-1, 0), (0, -1), (1, 0), (0, 1)][k - 37];
                    let step = if shift { 10 } else { 1 };
                    self.before();
                    let l = self.doc.editable().unwrap();
                    l.x = (l.x + dx * step).clamp(-100000, 100000);
                    l.y = (l.y + dy * step).clamp(-100000, 100000);
                    return Ok(());
                }
                _ => return Ok(()),
            }
        };
        let r = self
            .hits
            .iter()
            .find(|(_, act)| *act == a)
            .map(|(r, _)| *r)
            .unwrap_or(rect(60, 30, 60, 24));
        self.execute(a, r)
    }
}
