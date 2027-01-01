use crate::{
    commands::{Cmd as C, MENUS},
    draw::Surface,
    editor::{Action as A, Drag, Editor, Field, Tool},
    win::*,
    workspace::PRESETS,
};
const FG: u32 = 0xe4e6ea;
const MUTED: u32 = 0xa5a9af;
const LINE: u32 = 0x3a3c40;
const PANEL: u32 = 0x292a2d;
const BLUE: u32 = 0x76aeff;
fn brand(s: &Surface, x: i32, y: i32, n: i32) {
    unsafe {
        let icon = LoadImageW(
            GetModuleHandleW(std::ptr::null()),
            101 as P,
            1,
            n,
            n,
            0x8000,
        );
        DrawIconEx(s.dc, x, y, icon, n, n, 0, 0, 3);
    }
}
impl Editor {
    fn flat_button(&mut self, s: &Surface, r: R, a: A, title: &str, primary: bool) {
        let c = match (primary, self.hover == Some(a)) {
            (true, true) => 0x468bea,
            (true, false) => 0x2669c8,
            (false, true) => 0x44464b,
            _ => 0x303236,
        };
        s.rounded(r, c, if primary { c } else { 0x54565c }, 5);
        s.label(r, title, 0xf6f7fa, if r.h() > 33 { 15 } else { 13 }, 550, 1);
        self.hits.push((r, a))
    }
    pub fn home(&mut self, s: &mut Surface) {
        let (w, h) = (s.w, s.h);
        self.stage = R::default();
        self.page = R::default();
        self.grip = R::default();
        self.scrollbox = R::default();
        if let Some(im) = &self.ws.splash {
            s.fill(rect(0, 0, w, h), 0x111215);
            let sw = (w - 70).min((h - 64) * 3 / 2).min(984);
            let sh = sw * 2 / 3;
            let (x, y) = ((w - sw) / 2, (h - sh) / 2);
            let r = rect(x, y, sw, sh);
            s.blit(im, r, r);
            s.frame(r, 0x34363a);
            brand(s, x + 36, y + 36, 56);
            s.label(
                rect(x + 36, y + sh / 2 - 56, 220, 30),
                "R E N A R T     /     S U I T E",
                0xbcc6d7,
                13,
                600,
                0,
            );
            s.label(
                rect(x + 32, y + sh / 2 - 30, 260, 68),
                "Canvas",
                0xffffff,
                48,
                600,
                0,
            );
            s.fill(rect(x + 36, y + sh / 2 + 53, 45, 2), BLUE);
            s.label(
                rect(x + 36, y + sh - 75, 240, 23),
                "RenART Canvas    /    0.11.0",
                0xdddddf,
                14,
                500,
                0,
            );
            s.label(
                rect(x + 36, y + sh - 52, 240, 23),
                "RenART Suite     ·     Press any key",
                MUTED,
                12,
                400,
                0,
            );
            return;
        }
        s.fill(rect(0, 0, w, h), 0x1b1c1f);
        s.fill(rect(0, 0, w, 61), 0x202124);
        s.fill(rect(0, 60, w, 1), 0x343539);
        brand(s, 22, 13, 34);
        s.label(rect(68, 0, 190, 60), "RenART Canvas", FG, 18, 600, 0);
        s.label(
            rect(w - 235, 0, 133, 60),
            "Version 0.11.0",
            MUTED,
            13,
            400,
            2,
        );
        self.flat_button(s, rect(w - 79, 16, 58, 28), A::Help, "Help", false);
        let width = (w - 100).min(1100);
        let x = (w - width) / 2;
        let y = 60 + ((h - 576) / 5).clamp(28, 70);
        s.label(rect(x, y, 380, 44), "Start a project", FG, 29, 600, 0);
        if self.ws.opened {
            self.flat_button(
                s,
                rect(x + width - 482, y + 4, 156, 36),
                A::Cmd(C::Resume),
                "Back to workspace",
                false,
            )
        }
        self.flat_button(
            s,
            rect(x + width - 315, y + 4, 145, 36),
            A::Open,
            "Open file...",
            false,
        );
        self.flat_button(
            s,
            rect(x + width - 160, y + 4, 160, 36),
            A::New,
            "New project...",
            true,
        );
        let cards = y + 74;
        let gap = 12;
        let cw = (width - 4 * gap) / 5;
        for (i, &(name, pw, ph)) in PRESETS.iter().enumerate() {
            let r = rect(x + i as i32 * (cw + gap), cards, cw, 128);
            let a = A::Preset(i);
            let over = self.hover == Some(a);
            s.rounded(
                r,
                if over { 0x2b3038 } else { 0x242529 },
                if over { BLUE } else { LINE },
                6,
            );
            let scale = (54. / pw as f32).min(43. / ph as f32);
            let (iw, ih) = ((pw as f32 * scale) as i32, (ph as f32 * scale) as i32);
            let v = rect(r.l + 17, r.t + 39 - ih / 2, iw, ih);
            s.fill(v, 0x323944);
            s.frame(v, if over { BLUE } else { 0xa3b5ce });
            s.fill(rect(v.l + 3, v.b - 4, iw - 6, 1), 0x629ced);
            s.label(rect(r.l + 17, r.t + 68, cw - 25, 24), name, FG, 15, 600, 0);
            s.label(
                rect(r.l + 17, r.t + 93, cw - 25, 21),
                &format!("{pw} × {ph} px"),
                MUTED,
                13,
                400,
                0,
            );
            self.hits.push((r, a))
        }
        let sub = cards + 141;
        self.ws.custom = rect(x + width - 230, sub, 230, 32);
        self.flat_button(
            s,
            rect(x + width - 145, sub, 145, 30),
            A::Preset(5),
            "Custom size...",
            false,
        );
        self.flat_button(
            s,
            rect(x, sub, 176, 30),
            A::Cmd(C::Composite),
            "Open PSD composite...",
            false,
        );
        let current = self.input.is_some_and(|(_, f, _)| f == Field::Custom);
        s.label(
            rect(x + 198, sub, width - 440, 31),
            if current {
                "Width x height in pixels. Press Enter to create."
            } else {
                "Open layered PSD files with Open file."
            },
            MUTED,
            13,
            400,
            0,
        );
        let top = sub + 65;
        s.label(rect(x, top, 300, 34), "Recent projects", FG, 21, 600, 0);
        if !self.ws.recent.is_empty() {
            self.flat_button(
                s,
                rect(x + width - 102, top + 2, 102, 27),
                A::Cmd(C::ClearHistory),
                "Clear recent",
                false,
            )
        }
        let list = top + 51;
        if self.ws.recent.is_empty() {
            let r = rect(x, list, width, (h - list - 68).clamp(102, 188));
            s.rounded(
                r,
                if self.hover == Some(A::Open) {
                    0x24272c
                } else {
                    0x1f2023
                },
                LINE,
                6,
            );
            let cy = (r.t + r.b) / 2;
            s.icon(rect(x, cy - 47, width, 32), "\u{e8e5}", 0x90949c, 24);
            s.label(
                rect(x, cy - 10, width, 27),
                "Open a project or drop a file here",
                FG,
                16,
                550,
                1,
            );
            s.label(
                rect(x, cy + 18, width, 22),
                "LYR, PSD, PNG, JPEG or BMP",
                MUTED,
                13,
                400,
                1,
            );
            self.hits.push((r, A::Open));
        } else {
            let row = ((h - list - 54) / self.ws.recent.len() as i32).clamp(27, 49);
            for (i, p) in self.ws.recent.iter().enumerate() {
                let a = A::Recent(i);
                let r = rect(x, list + row * i as i32, width, row);
                if r.b > h - 34 {
                    break;
                }
                if self.hover == Some(a) {
                    s.fill(r, 0x2d3036)
                }
                s.fill(rect(x, r.t, width, 1), LINE);
                s.label(
                    rect(x + 12, r.t, 57, row),
                    &crate::io::extension(p).to_uppercase(),
                    BLUE,
                    12,
                    650,
                    0,
                );
                s.label(
                    rect(x + 81, r.t, width / 3 - 54, row),
                    &p.file_name().unwrap_or_default().to_string_lossy(),
                    FG,
                    14,
                    500,
                    0,
                );
                s.label(
                    rect(x + width / 3 + 50, r.t, width - width / 3 - 102, row),
                    &p.parent().unwrap_or(p).to_string_lossy(),
                    MUTED,
                    13,
                    400,
                    0,
                );
                s.icon(rect(x + width - 36, r.t, 27, row), "\u{e76c}", MUTED, 13);
                self.hits.push((r, a));
            }
        }
        s.fill(rect(0, h - 35, w, 1), LINE);
        s.label(rect(x,h-35,width,35),"Ctrl+N    New project                 Ctrl+O    Open file                 F1    Shortcuts",MUTED,12,400,0);
    }
    pub fn bars(&mut self, s: &Surface, side: i32) {
        s.fill(rect(0, 0, s.w, 96), PANEL);
        s.fill(rect(0, 0, s.w, 33), 0x202124);
        brand(s, 9, 5, 23);
        let mut x = 41;
        for (i, name) in MENUS.iter().enumerate() {
            let a = A::Menu(i);
            let size = 14 + name.len() as i32 * 8;
            let r = rect(x, 0, size, 33);
            if self.hover == Some(a) {
                s.fill(r, 0x414348)
            }
            s.label(r, name, FG, 14, 400, 1);
            self.hits.push((r, a));
            x += size
        }
        s.label(
            rect(s.w - 300, 0, 283, 33),
            "RenART Canvas",
            MUTED,
            14,
            500,
            2,
        );
        s.fill(rect(0, 33, s.w, 1), LINE);
        self.symbol(s, rect(5, 37, 32, 28), A::Cmd(C::Home), "\u{e80f}", false);
        s.fill(rect(43, 41, 1, 20), LINE);
        s.label(
            rect(57, 35, 153, 31),
            if let Some(reveal) = self.inspector.paint {
                if reveal {
                    "Mask / Reveal"
                } else {
                    "Mask / Hide"
                }
            } else if self.inspector.balance {
                "White balance"
            } else {
                self.tool.title()
            },
            FG,
            14,
            600,
            0,
        );
        let mut x = 205;
        let t = self.tool;
        if t.stroke() || t == Tool::Line {
            for (name, key, n) in [
                ("Radius", Field::Radius, self.radius),
                ("Opacity", Field::Strength, self.ws.strength as u32),
                ("Hardness", Field::Hardness, self.ws.hard as u32),
            ] {
                if key == Field::Hardness && t == Tool::Pencil {
                    continue;
                }
                s.label(rect(x, 36, 68, 30), name, MUTED, 13, 500, 0);
                self.entry(s, rect(x + 65, 39, 55, 24), key, &n.to_string());
                x += 136;
                if t == Tool::Line {
                    break;
                }
            }
        } else if matches!(t, Tool::Wand | Tool::Bucket) {
            s.label(rect(x, 36, 72, 30), "Tolerance", MUTED, 13, 500, 0);
            self.entry(
                s,
                rect(x + 73, 39, 55, 24),
                Field::Tolerance,
                &self.ws.tolerance.to_string(),
            );
        } else if t == Tool::Move {
            self.button(s, rect(x, 39, 85, 24), A::Center, "Center", true);
            self.button(s, rect(x + 91, 39, 84, 24), A::Fit, "Fit layer", true);
            self.toggle(
                s,
                rect(x + 181, 39, 87, 24),
                A::Cmd(C::Grid),
                "Guides",
                self.ws.guides,
            );
        } else if t == Tool::Crop || matches!(t, Tool::Marquee | Tool::OvalSelect | Tool::Lasso) {
            self.button(s, rect(x, 39, 105, 24), A::Cmd(C::Crop), "Apply crop", true);
            self.button(
                s,
                rect(x + 113, 39, 93, 24),
                A::Cmd(C::Mask),
                "Add mask",
                true,
            );
            self.button(
                s,
                rect(x + 215, 39, 84, 24),
                A::Cmd(C::None),
                "Deselect",
                true,
            );
        } else {
            s.label(rect(x, 36, 398, 30), hint(t), MUTED, 13, 400, 0);
        }
        self.symbol(s, rect(s.w - 276, 36, 30, 29), A::Undo, "\u{e7a7}", false);
        self.symbol(s, rect(s.w - 244, 36, 30, 29), A::Redo, "\u{e7a6}", false);
        self.flat_button(s, rect(s.w - 192, 38, 78, 26), A::Save, "Save", false);
        self.flat_button(s, rect(s.w - 104, 38, 92, 26), A::Export, "Export...", true);
        s.fill(rect(0, 68, side, 28), 0x212225);
        s.fill(rect(0, 67, s.w, 1), 0x121315);
        s.label(
            rect(14, 68, side - 330, 28),
            &format!(
                "{}{}     /     {} × {} px     /     RGB 8",
                self.title,
                if self.dirty { " *" } else { "" },
                self.doc.w,
                self.doc.h
            ),
            FG,
            13,
            500,
            0,
        );
        self.toggle(
            s,
            rect(side - 302, 70, 94, 23),
            A::Preview,
            "Thumbnail",
            self.small,
        );
        self.symbol(
            s,
            rect(side - 196, 69, 29, 24),
            A::Zoom(-1),
            "\u{e738}",
            false,
        );
        self.button(
            s,
            rect(side - 165, 69, 61, 24),
            A::Zoom(100),
            &format!(
                "{}%",
                (100. * self.page.w() as f32 / self.doc.w as f32).round()
            ),
            false,
        );
        self.symbol(
            s,
            rect(side - 103, 69, 29, 24),
            A::Zoom(1),
            "\u{e710}",
            false,
        );
        self.button(s, rect(side - 61, 69, 51, 24), A::Zoom(0), "Fit", false);
    }
}
pub fn hint(t: Tool) -> &'static str {
    match t {
        Tool::Move => "Drag to move. Drag the corner to resize. Hold Shift for free sizing.",
        Tool::Clone => "Alt-click to sample a source on the layer, then drag to clone.",
        Tool::Crop => "Drag a crop area. Press Enter to apply or Esc to cancel.",
        Tool::Wand => "Click an area of similar color. Adjust tolerance above.",
        Tool::Bucket => "Click to flood-fill connected pixels.",
        Tool::Gradient | Tool::Radial => "Drag between foreground and background colors.",
        Tool::Dropper => "Click to sample the visible image.",
        Tool::Zoom => "Click to zoom in. Alt-click to zoom out.",
        Tool::Pan => "Drag to pan. Press 0 to fit.",
        Tool::Marquee | Tool::OvalSelect | Tool::Lasso => {
            "Drag to select. Ctrl+J copies selection. Ctrl+D deselects."
        }
        Tool::Rectangle | Tool::Ellipse | Tool::Triangle | Tool::Line => {
            "Drag to draw a new shape layer."
        }
        _ => "Drag on an unlocked pixel layer. Use [ and ] to change radius.",
    }
}

use Tool::Ellipse;
use Tool::*;
pub const TOOLS: [A; 28] = [
    A::Tool(Move),
    A::Tool(Crop),
    A::Tool(Marquee),
    A::Tool(OvalSelect),
    A::Tool(Lasso),
    A::Tool(Wand),
    A::Tool(Dropper),
    A::Tool(Bucket),
    A::Tool(Brush),
    A::Tool(Pencil),
    A::Tool(Erase),
    A::Tool(Clone),
    A::Tool(Blur),
    A::Tool(Sharpen),
    A::Tool(Dodge),
    A::Tool(Burn),
    A::Tool(Sponge),
    A::Tool(Gradient),
    A::Tool(Radial),
    A::Type,
    A::Tool(Rectangle),
    A::Tool(Ellipse),
    A::Tool(Triangle),
    A::Tool(Line),
    A::Tool(Pan),
    A::Tool(Zoom),
    A::Picture,
    A::PaintLayer,
];
pub const KEYS: [&str; 28] = [
    "V",
    "C",
    "M",
    "Shift+M",
    "L",
    "W",
    "I",
    "Shift+G",
    "B",
    "Shift+B",
    "E",
    "S",
    "",
    "",
    "",
    "",
    "",
    "G",
    "",
    "T",
    "U",
    "",
    "",
    "",
    "H",
    "Z",
    "Ctrl+Shift+I",
    "Ctrl+Shift+N",
];
impl Editor {
    pub fn rail(&mut self, s: &Surface) {
        let w = crate::ui::RAIL;
        s.fill(rect(0, 96, w, s.h - 126), 0x26272a);
        s.fill(rect(w - 1, 96, 1, s.h - 126), 0x17181b);
        let step = ((s.h - 229) / 14).clamp(29, 44);
        let mut y = 102;
        for (i, &a) in TOOLS.iter().enumerate() {
            if [8, 18, 24].contains(&i) {
                s.fill(rect(11, y + 3, w - 23, 1), 0x404145);
                y += 7;
            }
            let r = rect(4 + (i % 2) as i32 * 39, y, 37, step - 2);
            let active = a == A::Tool(self.tool);
            if active || self.hover == Some(a) {
                let color = if active { 0x335175 } else { 0x41444a };
                s.rounded(r, color, if active { 0x486993 } else { color }, 8);
            }
            crate::icons::draw(s, r, i, if active { 0xf6faff } else { 0xd6d9dd });
            self.hits.push((r, a));
            if i % 2 == 1 {
                y += step
            }
        }
        s.fill(rect(11, y + 5, w - 23, 1), 0x404145);
        let fg = rect(14, y + 18, 33, 32);
        let bg = rect(33, y + 35, 33, 32);
        for (r, c) in [(bg, self.ws.bg), (fg, self.ink)] {
            s.rounded(r, 0x141518, 0xadaeb3, 7);
            s.rounded(r.inset(3), c, c, 3)
        }
        self.hits.push((fg, A::Ink));
        self.hits.push((bg, A::Cmd(C::Back)));
        self.symbol(
            s,
            rect(47, y + 9, 25, 25),
            A::Cmd(C::Swap),
            "\u{e8ab}",
            false,
        );
        let default = rect(10, y + 49, 22, 21);
        s.fill(rect(18, y + 56, 10, 10), 0xffffff);
        s.fill(rect(14, y + 52, 10, 10), 0);
        s.frame(rect(14, y + 52, 10, 10), 0xbfc1c5);
        self.hits.push((default, A::Cmd(C::Default)));
    }
    pub fn tool_tip(&self, s: &Surface) {
        if self.drag.is_some() {
            return;
        }
        let Some(a) = self.hover else { return };
        let Some(i) = TOOLS.iter().position(|v| *v == a) else {
            return;
        };
        let Some((r, _)) = self
            .hits
            .iter()
            .find(|(r, b)| *b == a && r.r <= crate::ui::RAIL)
        else {
            return;
        };
        let name = match a {
            A::Tool(t) => t.title(),
            A::Type => "Text",
            A::PaintLayer => "New paint layer",
            _ => "Place image",
        };
        let key = KEYS[i];
        let w = if key.is_empty() { 174 } else { 238 };
        let tip = rect(crate::ui::RAIL + 8, (r.t + r.b) / 2 - 17, w, 34);
        s.rounded(rect(tip.l + 1, tip.t + 2, w, 34), 0x111215, 0x111215, 9);
        s.rounded(tip, 0x33363b, 0x575b62, 9);
        s.label(rect(tip.l + 12, tip.t, 154, 34), name, 0xf4f5f8, 14, 550, 0);
        s.label(rect(tip.r - 92, tip.t, 81, 34), key, 0xaccaef, 13, 500, 2);
    }
    pub fn overlay(&self, s: &Surface) {
        let r = self.page;
        let sx = r.w() as f32 / self.doc.w as f32;
        let sy = r.h() as f32 / self.doc.h as f32;
        let pos = |(x, y): (i32, i32)| {
            (
                r.l + (x as f32 * sx).round() as i32,
                r.t + (y as f32 * sy).round() as i32,
            )
        };
        if self.ws.guides {
            for i in 1..=2 {
                let x = r.l + i * r.w() / 3;
                let y = r.t + i * r.h() / 3;
                s.line((x, r.t), (x, r.b), 0x73ceff, 1);
                s.line((r.l, y), (r.r, y), 0x73ceff, 1)
            }
        }
        for &(u, v) in &self.ws.edge {
            let (x, y) = pos((u, v));
            if self.stage.has(x, y) {
                let c = if ((x + y) / 5) & 1 == 1 {
                    0xffffff
                } else {
                    0x111111
                };
                s.fill(rect(x, y, sx.ceil() as i32, sy.ceil() as i32), c)
            }
        }
        if let Some(Drag::Region(a, b)) = self.drag {
            let (x, y) = pos(a);
            let (u, v) = pos(b);
            let frame = rect(x.min(u), y.min(v), (u - x).abs() + 1, (v - y).abs() + 1);
            match self.tool {
                Lasso => {
                    for seg in self.ws.path.windows(2) {
                        s.line(pos(seg[0]), pos(seg[1]), 0xffffff, 1)
                    }
                }
                Ellipse | OvalSelect => unsafe {
                    let brush = SelectObject(s.dc, GetStockObject(5));
                    let p = CreatePen(0, 1, 0xffffff);
                    let last = SelectObject(s.dc, p);
                    crate::win::Ellipse(s.dc, frame.l, frame.t, frame.r, frame.b);
                    SelectObject(s.dc, brush);
                    SelectObject(s.dc, last);
                    DeleteObject(p);
                },
                Line | Gradient | Radial => {
                    s.line((x, y), (u, v), 0xffffff, 2);
                    s.line((x, y), (u, v), 0x262626, 1)
                }
                Triangle => {
                    let top = ((x + u) / 2, frame.t);
                    s.line(top, (x, frame.b), FG, 1);
                    s.line(top, (u, frame.b), FG, 1);
                    s.line((x, frame.b), (u, frame.b), FG, 1)
                }
                _ => {
                    s.frame(frame.inset(-1), 0x171717);
                    s.frame(frame, 0xffffff);
                }
            }
        }
        if self.ws.rulers {
            let a = self.stage;
            s.fill(rect(a.l, a.t, a.w(), 18), 0x252629);
            s.fill(rect(a.l, a.t, 18, a.h()), 0x252629);
            let step = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10000]
                .into_iter()
                .find(|n| *n as f32 * sx > 54.)
                .unwrap_or(10000);
            for i in (0..=self.doc.w.max(self.doc.h)).step_by(step) {
                let (x, y) = pos((i as i32, i as i32));
                if i <= self.doc.w && x >= a.l + 18 && x < a.r {
                    s.fill(rect(x, a.t + 11, 1, 7), 0x84878a);
                    s.label(rect(x + 4, a.t, 53, 16), &i.to_string(), MUTED, 11, 400, 0);
                    for k in 1..5 {
                        let xx = x + (k as f32 * step as f32 * sx / 5.) as i32;
                        if xx < r.r {
                            s.fill(rect(xx, a.t + 14, 1, 4), 0x66686b)
                        }
                    }
                }
                if i <= self.doc.h && y >= a.t + 18 && y < a.b {
                    s.fill(rect(a.l + 10, y, 8, 1), 0x909399);
                    for (k, c) in i.to_string().chars().enumerate() {
                        s.label(
                            rect(a.l, y + 3 + k as i32 * 10, 16, 11),
                            &c.to_string(),
                            MUTED,
                            10,
                            400,
                            1,
                        )
                    }
                }
            }
        }
    }
}
