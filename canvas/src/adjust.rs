//! Canvas adjustment transactions. Only the document is authoritative.
//! Proxies belong to a single gesture and are never sampled by editing tools.
use crate::{
    controls::{Preview, Slide},
    editor::{Action, Drag, Editor},
    inspector::Control,
    win::*,
};
use renart_core::{develop::fitted, Content, Document, Image, Layer, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parameter {
    Tone(usize),
    Opacity,
    Density,
}
impl Parameter {
    pub fn from_action(a: Action) -> Option<Self> {
        match a {
            Action::Tone(i) => Some(Self::Tone(i)),
            Action::Opacity => Some(Self::Opacity),
            Action::Dock(Control::Density) => Some(Self::Density),
            _ => None,
        }
    }
    fn get(self, l: &Layer) -> i16 {
        match self {
            Self::Tone(i) => l.adjustment(i),
            Self::Opacity => l.opacity as i16,
            Self::Density => l.mask_density as i16,
        }
    }
    fn set(self, l: &mut Layer, v: i16) {
        match self {
            Self::Tone(i) => l.adjust(i, v),
            Self::Opacity => l.opacity = v as u8,
            Self::Density => l.mask_density = v as u8,
        }
    }
    fn default_value(self) -> i16 {
        if matches!(self, Self::Tone(_)) {
            0
        } else {
            100
        }
    }
}
struct Request {
    doc: Document,
    gesture: u64,
    live: bool,
}
pub struct Composite {
    worker: Preview<Request>,
    gesture: u64,
    pub display: Option<Image>,
    pending: bool,
}
impl Composite {
    pub fn new(h: H) -> Result<Self> {
        let mut cache: Option<(u64, Document)> = None;
        let worker = Preview::new(h, move |req: Request| {
            if !req.live {
                cache = None;
                return req.doc.render();
            }
            if cache.as_ref().is_none_or(|(key, _)| *key != req.gesture) {
                cache = Some((req.gesture, proxy(req.doc)));
            } else {
                let src = req.doc.current().unwrap();
                let dst = cache.as_mut().unwrap().1.editable().unwrap();
                dst.grade = src.grade;
                dst.tone = src.tone;
                dst.opacity = src.opacity;
                dst.mask_density = src.mask_density;
            }
            cache.as_ref().unwrap().1.render()
        })?;
        Ok(Self {
            worker,
            gesture: 0,
            display: None,
            pending: false,
        })
    }
    fn start(&mut self) {
        self.worker.reset();
        self.gesture = self.gesture.wrapping_add(1);
    }
    pub fn invalidate(&mut self) {
        self.worker.reset();
        self.display = None;
        self.pending = false
    }
    pub fn pending(&self) -> bool {
        self.pending
    }
    fn submit(&mut self, doc: &Document, live: bool) {
        if !live {
            self.worker.reset()
        }
        self.pending = true;
        self.worker.submit(Request {
            doc: doc.clone(),
            gesture: self.gesture,
            live,
        })
    }
    pub fn receive(&mut self, flat: &mut Image, sliding: bool) {
        if let Some(img) = self.worker.take() {
            if sliding {
                self.display = Some(img)
            } else {
                *flat = img;
                self.pending = false;
                self.display = None
            }
        }
    }
    #[cfg(test)]
    pub fn wait(&self) {
        self.worker.wait()
    }
}
/// The proxy shares immutable sources. Bake the fixed backdrop below the
/// adjusted layer once, while preserving every blend mode above it.
fn proxy(mut d: Document) -> Document {
    let (w, h) = fitted(d.w, d.h, 800);
    let scale = |v: i32, a: u32, b: u32| (v as f64 * b as f64 / a as f64).round() as i32;
    for l in &mut d.layers {
        let left = scale(l.x, d.w, w);
        let top = scale(l.y, d.h, h);
        let right = scale(l.x + l.w as i32, d.w, w);
        let bottom = scale(l.y + l.h as i32, d.h, h);
        l.x = left;
        l.y = top;
        l.resize((right - left).max(1) as u32, (bottom - top).max(1) as u32);
        if l.visible && l.w * l.h <= 800_000 {
            if let Some(src) = l.image().filter(|src| src.w != l.w || src.h != l.h) {
                let pixels = (0..l.w * l.h)
                    .map(|k| src.scaled(k % l.w, k / l.w, l.w, l.h))
                    .collect::<Vec<_>>();
                l.content = Content::Raster(Image {
                    w: l.w,
                    h: l.h,
                    pixels: pixels.into(),
                });
            }
        }
    }
    d.w = w;
    d.h = h;
    if d.active > 0 {
        let lower = Document {
            w,
            h,
            layers: d.layers.drain(..d.active).collect(),
            active: 0,
        };
        d.layers
            .insert(0, Layer::new("Background", Content::Raster(lower.render())));
        d.active = 1;
    }
    d
}
impl Editor {
    pub fn sliding(&self) -> bool {
        matches!(self.drag, Some(Drag::Slider(..)))
    }
    pub fn start_adjustment(&mut self, p: Parameter, track: R) -> Result<()> {
        self.writable()?;
        let original = p.get(self.doc.current().unwrap());
        self.composite.start();
        self.drag = Some(Drag::Slider(
            p,
            Slide::new(track, original, p.default_value() - 100, 100),
        ));
        self.status.clear();
        Ok(())
    }
    pub fn change_adjustment(&mut self, p: Parameter, value: i16) {
        if let Some(l) = self.doc.editable() {
            if p.get(l) == value {
                return;
            }
            p.set(l, value);
            self.rebuild = false;
            self.composite.submit(&self.doc, true);
        }
    }
    pub fn finish_adjustment(&mut self, cancel: bool) {
        let Some(Drag::Slider(p, slide)) = self.drag else {
            return;
        };
        self.drag = None;
        let Some(l) = self.doc.editable() else { return };
        let current = p.get(l);
        p.set(l, slide.original);
        if current != slide.original && !cancel {
            self.before();
            self.history.prune(&self.doc);
            p.set(self.doc.editable().unwrap(), current);
        }
        // Even a cancelled drag may have interrupted an earlier full frame.
        if self.composite.pending() || self.rebuild {
            self.rebuild = false;
            self.composite.submit(&self.doc, false);
        }
    }
    pub fn nudge(&mut self, p: Parameter, delta: i16) -> Result<()> {
        self.writable()?;
        let n = self.wheel.ticks((self.doc.active, p), delta);
        let v = p.get(self.doc.current().unwrap());
        self.set_adjustment(p, (v + n).clamp(p.default_value() - 100, 100))
    }
    pub fn reset_adjustment(&mut self, p: Parameter) -> Result<()> {
        self.set_adjustment(p, p.default_value())
    }
    fn set_adjustment(&mut self, p: Parameter, v: i16) -> Result<()> {
        self.writable()?;
        if p.get(self.doc.current().unwrap()) != v {
            self.before();
            self.history.prune(&self.doc);
            p.set(self.doc.editable().unwrap(), v);
            self.rebuild = false;
            self.composite.submit(&self.doc, false);
        }
        Ok(())
    }
}
