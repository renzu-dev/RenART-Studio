use crate::{
    editor::{Drag, Editor, Tool},
    win::R,
};
use renart_core::{
    color::{hsv, rgb},
    Content, Mask, Result,
};
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Control {
    CollapseColor,
    CollapseTools,
    Palette(bool),
    Tab(u8),
    Picker(bool),
    Chip(u32),
    Store,
    Neutral,
    Create(bool),
    Edit(usize),
    Density,
    Enable,
    Select,
    Soften,
    Paint(bool),
    ApplyColor,
}
pub struct Inspector {
    pub fold_color: bool,
    pub fold_tools: bool,
    pub tab: u8,
    pub palette: bool,
    pub chips: Vec<u32>,
    pub balance: bool,
    pub prior: Tool,
    pub paint: Option<bool>,
    pub feather: u32,
    pub hsv: [f32; 3],
    pub last: u32,
}
impl Default for Inspector {
    fn default() -> Self {
        Self {
            fold_color: false,
            fold_tools: false,
            tab: 0,
            palette: false,
            chips: vec![],
            balance: false,
            prior: Tool::Move,
            paint: None,
            feather: 4,
            hsv: [0.59, 0.7, 1.],
            last: 0,
        }
    }
}
impl Editor {
    pub fn choose_tab(&mut self) {
        self.inspector.paint = None;
        if self.inspector.balance {
            self.tool = self.inspector.prior;
        }
        self.inspector.balance = false;
        self.inspector.tab = if self
            .doc
            .current()
            .is_some_and(|l| !matches!(l.content, Content::Raster(_)))
        {
            1
        } else {
            0
        }
    }
    pub fn sync_color(&mut self) {
        if self.ink != self.inspector.last {
            let [h, s, v] = hsv(self.ink);
            if s > 0. {
                self.inspector.hsv[0] = h
            }
            self.inspector.hsv[1] = s;
            self.inspector.hsv[2] = v;
            self.inspector.last = self.ink;
        }
    }
    pub fn pick_color(&mut self, hue: bool, r: R, x: i32, y: i32) {
        self.sync_color();
        let a = ((x - r.l) as f32 / (r.w() - 1) as f32).clamp(0., 1.);
        let b = ((y - r.t) as f32 / (r.h() - 1) as f32).clamp(0., 1.);
        let hsv = &mut self.inspector.hsv;
        if hue {
            hsv[0] = b
        } else {
            hsv[1] = a;
            hsv[2] = 1. - b;
        }
        self.ink = rgb(*hsv);
        self.inspector.last = self.ink;
    }
    pub fn control(&mut self, c: Control, r: R) -> Result<()> {
        use Control::*;
        self.status.clear();
        match c {
            CollapseColor => self.inspector.fold_color = !self.inspector.fold_color,
            CollapseTools => self.inspector.fold_tools = !self.inspector.fold_tools,
            Palette(b) => {
                self.inspector.palette = b;
                self.inspector.fold_color = false
            }
            Tab(i) => {
                self.inspector.fold_tools = false;
                self.inspector.tab = i;
                self.inspector.paint = None;
                if self.inspector.balance {
                    self.inspector.balance = false;
                    self.tool = self.inspector.prior
                }
            }
            Picker(true) => {
                self.sync_color();
                let axis = crate::win::rect(r.t, r.l, r.h(), r.w());
                let start = (self.inspector.hsv[0] * 3600.).round() as i16;
                self.drag = Some(Drag::Hue(
                    crate::controls::Slide::new(axis, start, 0, 3600),
                    self.inspector.hsv,
                    self.ink,
                ))
            }
            Picker(false) => self.drag = Some(Drag::Picker(false, r)),
            Chip(c) => self.ink = c,
            Store => {
                let chips = &mut self.inspector.chips;
                chips.retain(|&ink| ink != self.ink);
                chips.insert(0, self.ink);
                chips.truncate(12);
                self.inspector.fold_color = false;
                self.inspector.palette = true;
                self.status = "Saved a swatch for this session.".into()
            }
            ApplyColor => {
                self.writable()?;
                let mut l = self.doc.current().unwrap().clone();
                match &mut l.content {
                    Content::Rect(c) => *c = self.ink,
                    Content::Text(t, img) => {
                        t.color = self.ink;
                        *img = crate::draw::text_image(t)?;
                    }
                    Content::Raster(_) => {
                        return Err("Choose type or a shape to apply the foreground color.".into())
                    }
                }
                self.replace_layer(l)?
            }
            Neutral => {
                self.writable()?;
                if self.inspector.balance {
                    self.inspector.balance = false;
                    self.tool = self.inspector.prior
                } else {
                    self.inspector.prior = self.tool;
                    self.tool = Tool::Dropper;
                    self.inspector.balance = true;
                    self.inspector.paint = None;
                    self.small = false;
                    self.status =
                        "Click a neutral grey area on the active layer to set white balance.".into()
                }
            }
            Edit(i) => {
                if i < self.doc.layers.len() {
                    self.doc.active = i;
                    self.inspector.fold_tools = false;
                    self.inspector.tab = 2;
                    self.inspector.paint = None;
                    self.inspector.balance = false;
                    self.reveal()
                }
            }
            Create(show) => {
                self.writable()?;
                let mut l = self.doc.current().unwrap().clone();
                l.mask = Some(Mask::new(l.w, l.h, if show { 255 } else { 0 })?);
                l.mask_enabled = true;
                l.mask_density = 100;
                self.replace_layer(l)?;
                self.inspector.tab = 2;
                self.inspector.paint = None;
                self.ws.deselect()
            }
            Density => self.start_adjustment(crate::adjust::Parameter::Density, r)?,
            Enable => {
                self.writable()?;
                self.before();
                let l = self.doc.editable().unwrap();
                l.mask_enabled = !l.mask_enabled;
                self.inspector.paint = None
            }
            Select => {
                self.ws.set(
                    self.doc
                        .current()
                        .ok_or("Select a layer.")?
                        .mask_selection(self.doc.w, self.doc.h)?,
                );
                self.inspector.paint = None;
            }
            Soften => {
                self.writable()?;
                let mut l = self.doc.current().unwrap().clone();
                l.mask
                    .as_mut()
                    .ok_or("Add a layer mask first.")?
                    .feather(self.inspector.feather);
                self.replace_layer(l)?;
                self.status = "Feather applied to the mask. Ctrl+Z undoes the pass.".into()
            }
            Paint(show) => {
                self.writable()?;
                if self.inspector.paint == Some(show) {
                    self.inspector.paint = None;
                    self.status = "Editing layer pixels.".into();
                } else {
                    if !self
                        .doc
                        .current()
                        .is_some_and(|l| l.mask.is_some() && l.mask_enabled)
                    {
                        return Err("Enable the mask before painting.".into());
                    }
                    self.inspector.paint = Some(show);
                    self.inspector.balance = false;
                    self.small = false;
                    self.tool = Tool::Brush;
                }
            }
        }
        Ok(())
    }
}
