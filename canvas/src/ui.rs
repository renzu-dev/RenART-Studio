use crate::commands::Cmd;
use crate::{
    draw::Surface,
    editor::{Action as A, Editor, Field, Tool},
    win::*,
};
use renart_core::Result;
const INK: u32 = 0xe8e9eb;
const SUB: u32 = 0xbfc1c5;
const DIM: u32 = 0xa0a3a8;
const PANEL: u32 = 0x292a2d;
const LINE: u32 = 0x404145;
const FIELD: u32 = 0x1e1f21;
const HOVER: u32 = 0x414349;
const CORAL: u32 = 0x8bbaff;
const ACTIVE: u32 = 0x354964;
const BG: u32 = 0x17181a;
pub const DOCK: i32 = 346;
pub const RAIL: i32 = 86;
impl Editor {
    pub fn layout_now(&mut self) -> Result<()> {
        let mut r = R::default();
        unsafe {
            GetClientRect(self.hwnd, &mut r);
        }
        if r.w() > 0 && r.h() > 0 {
            self.layout(r.w(), r.h())?
        }
        Ok(())
    }
    pub fn layout(&mut self, w: i32, h: i32) -> Result<()> {
        if self.rebuild {
            self.refresh()
        } else {
            let sliding = self.sliding();
            self.composite.receive(&mut self.flat, sliding);
        }
        let mut s = match self.buffer.take() {
            Some(b) if b.w == w && b.h == h => b,
            _ => Surface::new(w, h)?,
        };
        self.hits.clear();
        if self.ws.home || self.ws.splash.is_some() {
            self.home(&mut s);
            self.buffer = Some(s);
            return Ok(());
        }
        let side = w - DOCK;
        self.stage = rect(RAIL, 96, side - RAIL, h - 126);
        s.fill(rect(0, 0, w, h), BG);
        self.art(&mut s);
        self.bars(&s, side);
        self.rail(&s);
        self.dock(&mut s, side, h);
        self.tool_tip(&s);
        s.fill(rect(0, h - 30, w, 30), 0x1c1e24);
        s.fill(rect(0, h - 30, w, 1), LINE);
        let hint = match self.hover {
            _ if self.sliding() => "Shift for fine control    ·    Esc to cancel".into(),
            Some(a) if crate::adjust::Parameter::from_action(a).is_some() => {
                "Shift-drag for precision    ·    Ctrl+wheel to step    ·    Double-click to reset"
                    .into()
            }
            Some(A::Dock(crate::inspector::Control::Store)) => {
                "Add foreground color to session swatches".into()
            }
            Some(A::Dock(crate::inspector::Control::CollapseColor)) => {
                "Collapse or expand Color".into()
            }
            Some(A::Dock(crate::inspector::Control::CollapseTools)) => {
                "Collapse or expand the layer controls".into()
            }
            Some(A::Dock(crate::inspector::Control::Edit(_))) => "Edit layer mask".into(),
            Some(A::Tool(t)) => format!("{}     /     {}", t.title(), crate::panel::hint(t)),
            Some(A::Cmd(Cmd::Home)) => "Home".into(),
            Some(A::Cmd(Cmd::Mask)) => {
                "Create a layer mask from the selection or reveal the entire layer".into()
            }
            Some(A::Type) => "Add text   /   T".into(),
            Some(A::Picture) => "Place image   /   Ctrl+Shift+I".into(),
            Some(A::PaintLayer) => "New paint layer   /   Ctrl+Shift+N".into(),
            Some(A::Ink) => "Foreground color".into(),
            Some(A::Cmd(Cmd::Back)) => "Background color".into(),
            Some(A::Duplicate) => "Duplicate layer".into(),
            Some(A::Shift(1)) => "Raise layer".into(),
            Some(A::Shift(-1)) => "Lower layer".into(),
            Some(A::Delete) => "Delete layer".into(),
            _ if self.inspector.paint.is_some() => {
                "Painting layer mask. Choose a tool or press Esc to return to pixels.".into()
            }
            _ if !self.status.is_empty() => self.status.clone(),
            _ => crate::panel::hint(self.tool).to_string(),
        };
        s.label(rect(16, h - 30, w - 320, 30), &hint, SUB, 13, 400, 0);
        let mb = self.history.bytes(&self.doc) as f64 / 1048576.;
        s.label(
            rect(w - 325, h - 30, 307, 30),
            &format!("RGBA 8   /   {:.1} MiB layers + history", mb),
            DIM,
            12,
            500,
            2,
        );
        self.buffer = Some(s);
        Ok(())
    }
    fn art(&mut self, s: &mut Surface) {
        let area = self.stage;
        let (w, h) = (self.doc.w as f32, self.doc.h as f32);
        let fit = ((area.w() - 70) as f32 / w)
            .min((area.h() - 78) as f32 / h)
            .max(0.001);
        let z = if self.small {
            (320. / w).min(320. / h).min(fit).min(1.)
        } else if self.zoom > 0. {
            self.zoom
        } else {
            fit
        };
        let (dw, dh) = (
            (w * z).round().max(1.) as i32,
            (h * z).round().max(1.) as i32,
        );
        let (dx, dy) = if self.small { (0, 0) } else { self.pan };
        let p = rect(
            area.l + (area.w() - dw) / 2 + dx,
            area.t + (area.h() - dh) / 2 + dy,
            dw,
            dh,
        );
        self.page = p;
        unsafe {
            SaveDC(s.dc);
            IntersectClipRect(s.dc, area.l, area.t, area.r, area.b);
        }
        s.fill(rect(p.l - 3, p.t - 2, dw + 6, dh + 7), 0x0c0d10);
        s.blit(
            self.composite.display.as_ref().unwrap_or(&self.flat),
            p,
            area,
        );
        self.grip = R::default();
        if self.small {
            s.label(
                rect(p.l - 80, p.b + 10, dw + 160, 28),
                &format!("{} × {}   •   Small preview", dw, dh),
                SUB,
                13,
                500,
                1,
            )
        } else if self.tool == Tool::Move {
            if let Some(l) = self.doc.current().filter(|l| l.visible && !l.locked) {
                let r = rect(
                    p.l + (l.x as f32 * z).round() as i32,
                    p.t + (l.y as f32 * z).round() as i32,
                    (l.w as f32 * z).round() as i32,
                    (l.h as f32 * z).round() as i32,
                );
                s.frame(r, 0xffdfcb);
                for (x, y) in [(r.l, r.t), (r.r, r.t), (r.l, r.b), (r.r, r.b)] {
                    let v = if (x, y) == (r.r, r.b) {
                        self.grip = rect(x - 10, y - 10, 21, 21);
                        5
                    } else {
                        3
                    };
                    let b = rect(x - v, y - v, v * 2 + 1, v * 2 + 1);
                    s.fill(b, 0x201824);
                    s.fill(b.inset(1), if v == 5 { CORAL } else { 0xffffff });
                }
            }
        }
        unsafe {
            if !self.small {
                self.overlay(s)
            }
            if self.tool.stroke() && !self.small {
                if let Some((x, y)) = self.pointer {
                    let old = SelectObject(s.dc, GetStockObject(5));
                    let radius = (self.radius as f32 * z).round().max(2.) as i32;
                    for (r, c) in [(radius + 1, 0), (radius, 0xffffff)] {
                        let pen = CreatePen(0, 1, c);
                        let last = SelectObject(s.dc, pen);
                        Ellipse(s.dc, x - r, y - r, x + r + 1, y + r + 1);
                        SelectObject(s.dc, last);
                        DeleteObject(pen);
                    }
                    SelectObject(s.dc, old);
                }
            }
            RestoreDC(s.dc, -1);
        }
    }
    pub fn symbol(&mut self, s: &Surface, r: R, a: A, g: &str, on: bool) {
        if self.hover == Some(a) {
            s.rounded(r, HOVER, HOVER, 4)
        }
        s.icon(r, g, if on { CORAL } else { SUB }, 15);
        self.hits.push((r, a))
    }
    pub fn toggle(&mut self, s: &Surface, r: R, a: A, t: &str, on: bool) {
        let c = if on {
            ACTIVE
        } else if self.hover == Some(a) {
            HOVER
        } else {
            PANEL
        };
        s.rounded(r, c, if on { CORAL } else { LINE }, 4);
        s.label(r, t, if on { CORAL } else { SUB }, 13, 600, 1);
        self.hits.push((r, a))
    }
    pub fn button(&mut self, s: &Surface, r: R, a: A, t: &str, boxed: bool) {
        let c = if self.hover == Some(a) {
            HOVER
        } else if boxed {
            FIELD
        } else {
            PANEL
        };
        s.rounded(r, c, if boxed { LINE } else { c }, 4);
        s.label(r.inset(3), t, INK, 13, 500, 1);
        self.hits.push((r, a))
    }
    pub fn entry(&mut self, s: &Surface, r: R, field: Field, t: &str) {
        let a = A::Field(field);
        s.rounded(
            r,
            FIELD,
            if self.hover == Some(a) { CORAL } else { LINE },
            9,
        );
        s.label(rect(r.l + 9, r.t, r.w() - 17, r.h()), t, INK, 14, 500, 0);
        self.hits.push((r, a))
    }
    pub fn swatch(&mut self, s: &Surface, r: R, c: u32) {
        s.rounded(r, FIELD, LINE, 4);
        s.rounded(rect(r.l + 6, r.t + 5, 21, r.h() - 10), c, c, 5);
        s.label(
            rect(r.l + 35, r.t, r.w() - 39, r.h()),
            &format!("#{:06X}", c & 0xffffff),
            INK,
            13,
            500,
            0,
        );
        self.hits.push((r, A::Color));
    }
}
