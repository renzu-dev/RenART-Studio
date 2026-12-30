use super::*;
use crate::draw::{mix, Surface};
const BG: u32 = 0x111216;
const PANEL: u32 = 0x1c1e23;
const RULE: u32 = 0x33363f;
const FG: u32 = 0xeff0f6;
const DIM: u32 = 0xaab0bd;
const ACC: u32 = 0xff80b6;
fn label(s: &Surface, r: R, t: &str, col: u32) {
    s.label(r, t, col, 14, 450, 0)
}
fn center(s: &Surface, r: R, t: &str, col: u32) {
    s.label(r, t, col, 14, 500, 1)
}
fn head(s: &Surface, r: R, t: &str) {
    s.label(r, t, FG, 16, 600, 0)
}
fn fitted(r: R, w: i32, h: i32) -> R {
    let k = (r.w() as f64 / w as f64).min(r.h() as f64 / h as f64);
    let (a, b) = ((w as f64 * k) as i32, (h as f64 * k) as i32);
    rect(r.l + (r.w() - a) / 2, r.t + (r.h() - b) / 2, a, b)
}
fn logo(s: &Surface, img: &Image, r: R) {
    s.shade(r, |x, y, c| {
        let v = img.scaled(x as u32, y as u32, r.w() as u32, r.h() as u32);
        mix(c, v, v >> 24)
    })
}
impl App {
    pub fn status_error(&mut self, e: &str) {
        self.status = e.into();
        if e != "Export cancelled." {
            message(self.h, e, 0x30);
        }
    }
    fn button(&mut self, s: &Surface, r: R, t: &str, a: A, style: u8) {
        let hot = self.over == Some(a);
        let base = match style {
            1 => 0x2b2e35,
            2 => 0x48253c,
            3 => 0xff80b6,
            _ => 0,
        };
        if hot || base != 0 {
            let bg = if hot {
                if base == 0 {
                    0x31343c
                } else {
                    mix(base, 0xffffff, 28)
                }
            } else {
                base
            };
            s.rounded(r, bg, bg, 8)
        }
        let col = if style == 3 {
            0x120c20
        } else if style == 2 {
            ACC
        } else if style == 0 && !hot {
            0xc7cbd4
        } else {
            FG
        };
        if t.starts_with('\u{e000}')
            || t.chars()
                .next()
                .is_some_and(|c| ('\u{e001}'..='\u{f8ff}').contains(&c))
        {
            s.icon(r, t, col, 16)
        } else {
            s.label(r, t, col, 14, if style > 1 { 600 } else { 450 }, 1)
        }
        self.targets.push((r, a))
    }
    fn start(&mut self, s: &mut Surface) {
        let (w, h) = (s.w, s.h);
        let area = rect(0, 0, w, h);
        s.fill(area, 0x0a0a10);
        if self.splash {
            let r = fitted(area, 16, 9);
            s.blit(&self.cover, r, r);
            let x = w / 11;
            let y = h / 2;
            logo(s, &self.logo, rect(x, y - 126, 68, 68));
            s.label(rect(x, y - 48, 645, 88), "RenART Vector", FG, 62, 650, 0);
            s.label(
                rect(x + 3, y + 54, 415, 30),
                "Vector illustration     /     0.10.0",
                ACC,
                19,
                500,
                0,
            );
            label(
                s,
                rect(x + 3, h - 70, 440, 30),
                "Opening workspace    •    Click to skip",
                DIM,
            );
            return;
        }
        let ww = (w - 100).min(1160);
        let x = (w - ww) / 2;
        let y = ((h - 620) / 2).max(12);
        logo(s, &self.logo, rect(x, y, 36, 36));
        s.label(rect(x + 48, y, 345, 37), "RenART Vector", FG, 23, 600, 0);
        s.label(
            rect(w - x - 210, y, 210, 37),
            "Windows x64    /    0.10.0",
            DIM,
            14,
            400,
            2,
        );
        let hero = rect(x, y + 63, ww, 246);
        let sw = ww * 3 / 4;
        let sh = sw * 9 / 16;
        let r = rect(hero.r - sw, hero.t + (246 - sh) / 2, sw, sh);
        s.fill(hero, 0x14141b);
        s.blit(&self.cover, r, hero);
        s.shade(rect(r.l, hero.t, sw * 3 / 5, 246), |i, _, c| {
            mix(0x14141b, c, (i * 255 / (sw * 3 / 5)) as u32)
        });
        s.label(
            rect(x + 35, y + 94, 500, 55),
            "Start illustrating",
            FG,
            38,
            600,
            0,
        );
        s.label(
            rect(x + 37, y + 151, 480, 30),
            "Create paths, lettering and scalable artwork.",
            0xc4c4d4,
            16,
            450,
            0,
        );
        self.button(s, rect(x + 36, y + 216, 147, 41), "New project", New, 3);
        self.button(s, rect(x + 194, y + 216, 148, 41), "Open project…", Open, 1);
        self.button(
            s,
            rect(x + 355, y + 216, 151, 41),
            "Ascent example",
            Demo,
            2,
        );
        head(s, rect(x, y + 336, 200, 31), "Recent projects");
        self.button(
            s,
            rect(w - x - 145, y + 336, 145, 31),
            "Shortcuts    F1",
            Help,
            1,
        );
        if self.recent.is_empty() {
            let panel = rect(x, y + 386, ww, 116);
            s.rounded(panel, 0x17181f, 0x30313a, 12);
            s.label(
                rect(x + 24, panel.t + 20, ww - 45, 30),
                "Your saved illustrations will appear here.",
                FG,
                17,
                550,
                0,
            );
            label(
                s,
                rect(x + 24, panel.t + 55, ww - 45, 30),
                "Drop an SVG, PSD, Canvas project or image here to get started.",
                DIM,
            )
        } else {
            for (i, p) in self
                .recent
                .iter()
                .take(((h - 65 - y - 376) / 49).max(1) as usize)
                .enumerate()
            {
                let row = rect(x, y + 377 + i as i32 * 49, ww, 47);
                s.fill(
                    row,
                    if self.over == Some(Recent(i)) {
                        0x402639
                    } else {
                        PANEL
                    },
                );
                s.icon(rect(x + 10, row.t, 42, 47), "\u{e8b2}", ACC, 17);
                head(s, rect(x + 65, row.t, ww / 3, 47), &files::name(p));
                label(
                    s,
                    rect(x + ww / 3 + 90, row.t, ww * 2 / 3 - 110, 47),
                    &p.display().to_string(),
                    DIM,
                );
                self.targets.push((row, Recent(i)))
            }
        }

        label(
            s,
            rect(x, h - 58, ww, 33),
            "Editable SVG    /    Embedded images    /    Local rendering",
            DIM,
        );
    }
    pub fn paint(&mut self, s: &mut Surface) {
        self.targets.clear();
        let (w, h) = (s.w, s.h);
        s.fill(rect(0, 0, w, h), BG);
        if w < 952 || h < 600 {
            center(s, rect(0, 0, w, h), "Enlarge the window to edit.", FG);
            return;
        }
        if self.home || self.splash {
            self.start(s);
            return;
        }

        let left = if w < 1070 { 128 } else { 148 };
        let right = (w / 5).clamp(250, 310);
        let x = w - right;
        s.fill(rect(0, 0, w, 49), PANEL);
        logo(s, &self.logo, rect(15, 10, 29, 29));
        s.label(rect(54, 0, 140, 49), "RenART Vector", FG, 18, 620, 0);
        self.button(s, rect(204, 9, 33, 31), "\u{e80f}", Home, 0);
        self.button(s, rect(245, 9, 81, 31), "+  Place", Import, 1);
        let mut name = self
            .path
            .as_deref()
            .map(files::name)
            .unwrap_or_else(|| "Untitled.svg".into());
        if self.dirty() {
            name.push_str("   •")
        }
        center(s, rect(330, 1, w - 660, 48), &name, DIM);
        for (i, (a, t)) in [(Undo, "\u{e7a7}"), (Redo, "\u{e7a6}"), (Help, "?")]
            .into_iter()
            .enumerate()
        {
            self.button(s, rect(w - 325 + i as i32 * 37, 9, 33, 31), t, a, 0)
        }
        self.button(s, rect(w - 208, 9, 88, 31), "Save SVG", Save, 1);
        self.button(s, rect(w - 111, 9, 96, 31), "Export…", Export, 3);
        s.fill(rect(0, 50, left, h - 77), PANEL);
        let row = ((h - 50 - 125) / 12).clamp(30, 42);
        for (i, &(t, title, key)) in TOOLS.iter().enumerate() {
            let y = 60 + i as i32 * row;
            let r = rect(7, y, left - 14, row - 2);
            let active = self.tool == t;
            let col = if active { ACC } else { FG };
            if active || self.over == Some(Use(t)) {
                let bg = if active { 0x48253c } else { 0x2a2c34 };
                s.rounded(r, bg, bg, 8)
            }
            let ic = rect(14, y + (row - 18) / 2 - 1, 18, 18);
            tool_icon(s, ic, t, col);
            s.label(
                rect(39, y, left - 57, row - 2),
                title,
                col,
                if left < 130 { 13 } else { 14 },
                if active { 600 } else { 450 },
                0,
            );
            s.label(
                rect(left - 26, y, 15, row - 2),
                key,
                if active { ACC } else { DIM },
                12,
                450,
                1,
            );
            self.targets.push((r, Use(t)))
        }
        let y = h - 104;
        let style = self.style();
        let sw = rect(left / 2 - 6, y + 14, 37, 37);
        let fill = rect(left / 2 - 28, y, 37, 37);
        paint_chip(s, sw, style.stroke);
        s.fill(sw.inset(8), PANEL);
        paint_chip(s, fill, style.fill);
        self.targets.push((sw, Color(1)));
        self.targets.push((fill, Color(0)));
        self.button(s, rect(left - 40, y - 12, 29, 24), "\u{e895}", Swap, 0);
        self.stage = rect(left + 1, 92, x - left - 2, h - 119);
        self.work_area(s);
        let y = 56;
        let mut pos = left + 9;
        let mut group = |app: &mut Self, a: A, t: &str, width: i32, on: bool| {
            app.button(s, rect(pos, y, width, 28), t, a, if on { 2 } else { 1 });
            pos += width + 4
        };
        let span = x - left;
        if self.tool == Tool::Text {
            group(self, Face, FONTS[self.font], 118, false);
            group(self, Bold, "Bold", 52, self.bold);
            group(self, Field(8), &format!("{} px", self.size), 64, false);
            group(self, Field(7), "Add text…", 100, false)
        } else if self.tool == Tool::Nodes || self.tool == Tool::Pen {
            let closed = self
                .edit
                .one()
                .and_then(|i| {
                    self.edit.art.objects[i]
                        .paths
                        .get(self.edit.node.map_or(0, |v| v.0))
                })
                .is_some_and(|c| c.closed);
            group(self, NodeKind(true), "Smooth", 69, false);
            group(self, NodeKind(false), "Corner", 64, false);
            group(
                self,
                ClosePath,
                if closed { "Open path" } else { "Close path" },
                86,
                false,
            );
            group(self, Finish, "Finish", 57, self.edit.pen)
        } else {
            for (i, t) in ["Left", "Center", "Right", "Top", "Middle", "Bottom"]
                .into_iter()
                .enumerate()
            {
                group(self, Align(i), t, [44, 57, 49, 39, 58, 62][i], false)
            }
            if span >= 762 {
                group(self, Group(true), "Group", 66, false);
                group(self, Group(false), "Ungroup", 75, false)
            }
        }
        for (i, (a, t, on)) in [
            (Grid, "Grid", self.grid),
            (Snap, "Snap", self.snap),
            (Outline, "Outline", self.outline),
            (Transparent, "Alpha", self.transparent),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                s,
                rect(x - 224 + i as i32 * 54, 56, 53, 28),
                t,
                a,
                if on { 2 } else { 0 },
            )
        }
        s.fill(rect(0, h - 26, w, 26), 0x191b20);
        let hint = match self.over {
            Some(Field(11)) => "Enter a six-digit hex color for the active paint.",
            Some(Target(_)) => "Choose this paint, then click a swatch or enter a hex color.",
            Some(Color(_)) => "Open the system color picker.",
            Some(Align(_)) => "Align one object to the page or several to their shared bounds.",
            Some(Flip(true)) => "Reflect horizontally.",
            Some(Flip(false)) => "Reflect vertically.",
            Some(Merge(_)) => {
                "Shift-click two closed paths. Subtract cuts the front shape out of the back."
            }
            Some(Group(true)) => "Group selection    Ctrl+G",
            Some(Group(false)) => "Release selected groups    Ctrl+Shift+G",
            Some(Outline) => "Inspect vector edges    Ctrl+1",
            Some(Transparent) => "Show transparent areas over a checkerboard.",
            Some(Snap) => "Snap to a 10 px grid.",
            Some(Layer(_)) => "Double-click to rename. Shift-click to add to your selection.",
            Some(Raise(1)) => "Bring forward    ]",
            Some(Raise(_)) => "Send backward    [",
            Some(Slider(_)) => {
                "Shift-drag for precision. Ctrl+wheel to nudge. Double-click to reset."
            }
            Some(Duplicate) => "Duplicate selection    Ctrl+D",
            Some(Remove) => "Delete selection    Delete",
            Some(Home) => "Back to Home    Ctrl+W",
            Some(Undo) => "Undo    Ctrl+Z",
            Some(Redo) => "Redo    Ctrl+Y",
            Some(Help) => "Keyboard shortcuts    F1",
            _ => &self.status,
        };
        label(s, rect(12, h - 26, w - 300, 26), hint, DIM);
        s.label(
            rect(w - 269, h - 26, 251, 26),
            &format!(
                "{} objects    /    {} selected    /    SVG",
                self.edit.art.objects.len(),
                self.edit.sel.len()
            ),
            DIM,
            13,
            500,
            2,
        );
        self.inspector(s, x, right);
    }
    fn inspector(&mut self, s: &Surface, x: i32, right: i32) {
        let h = s.h;
        let pad = x + 13;
        let width = right - 26;
        let half = (width - 6) / 2;
        let gap = if h >= 740 { 8 } else { 0 };
        s.fill(rect(x, 50, right, h - 77), PANEL);
        s.fill(rect(x, 50, 1, h - 77), RULE);
        head(s, rect(pad, 54, 128, 31), "Transform");
        for (i, (a, t)) in [(Flip(true), "↔"), (Flip(false), "↕"), (Rotate, "90°")]
            .into_iter()
            .enumerate()
        {
            self.button(
                s,
                rect(x + right - 126 + i as i32 * 38, 57, 34, 24),
                t,
                a,
                1,
            )
        }
        let b = self.edit.bounds().unwrap_or_default();
        for (i, (k, v)) in [
            ("X", b.a.0),
            ("Y", b.a.1),
            ("W", b.size().0),
            ("H", b.size().1),
        ]
        .into_iter()
        .enumerate()
        {
            let xx = pad + (i as i32 % 2) * (half + 6);
            let y = 89 + (i as i32 / 2) * 31;
            label(s, rect(xx + 1, y, 21, 25), k, DIM);
            if self.edit.sel.is_empty() {
                center(s, rect(xx + 22, y, half - 22, 25), "—", DIM)
            } else {
                self.button(
                    s,
                    rect(xx + 22, y, half - 22, 25),
                    &format!("{v:.1}"),
                    Field(2 + i),
                    1,
                )
            }
        }
        let y = 151 + gap;
        let style = self.style();
        let pic = self
            .edit
            .one()
            .is_some_and(|i| self.edit.art.objects[i].image.is_some());
        s.fill(rect(x, y, right, 1), RULE);
        head(s, rect(pad, y + 3, 124, 29), "Appearance");
        if !pic {
            let value = [style.fill, style.stroke, style.end][self.paint_target]
                .map(|v| format!("#{v:06X}"))
                .unwrap_or_else(|| "None".into());
            self.button(
                s,
                rect(pad + width - 90, y + 5, 90, 23),
                &value,
                Field(11),
                1,
            )
        }
        if pic {
            s.label(
                rect(pad, y + 37, width, 24),
                "Embedded bitmap",
                DIM,
                14,
                450,
                0,
            )
        } else {
            for (i, (k, c)) in [
                ("Fill", style.fill),
                ("Stroke", style.stroke),
                ("Fade", style.end),
            ]
            .into_iter()
            .enumerate()
            {
                let w = width / 3;
                let l = pad + i as i32 * w;
                let r = rect(l, y + 34, w - 3, 28);
                if self.paint_target == i {
                    s.rounded(r, 0x382433, 0x9c466f, 6)
                } else {
                    s.rounded(r, 0x2a2c33, 0x343640, 6)
                }
                paint_chip(s, rect(l + 4, y + 40, 16, 16), c);
                s.label(
                    rect(l + 23, y + 34, w - 26, 28),
                    k,
                    if self.paint_target == i { ACC } else { FG },
                    13,
                    500,
                    0,
                );
                self.targets.push((rect(l, y + 34, 23, 28), Color(i)));
                self.targets
                    .push((rect(l + 23, y + 34, w - 26, 28), Target(i)))
            }
            for i in 0..12 {
                let w = width / 12;
                let r = rect(pad + i * w, y + 70, w - 2, 19);
                s.rounded(
                    r,
                    COLORS[i as usize],
                    if self.over == Some(Swatch(i as usize)) {
                        0xffffff
                    } else {
                        0x44444d
                    },
                    5,
                );
                self.targets.push((r, Swatch(i as usize)))
            }
            for (i, name) in ["No fill", "No stroke", "Solid"].iter().enumerate() {
                let w = width / 3;
                self.button(
                    s,
                    rect(pad + i as i32 * w, y + 93, w - 3, 22),
                    name,
                    Clear(i),
                    0,
                )
            }
        }
        for (i, t) in ["Weight", "Opacity"].iter().enumerate() {
            if i == 0 && pic {
                continue;
            }
            let y = y + 120 + i as i32 * 32;
            label(s, rect(pad, y, 55, 26), t, DIM);
            let r = rect(pad + 61, y + 3, width - 130, 20);
            self.targets.push((r, Slider(i)));
            let sl = self.slider(i).unwrap();
            let end = sl.position();
            let cy = y + 13;
            s.fill(rect(r.l, cy - 1, r.w(), 3), 0x494c56);
            s.fill(rect(r.l, cy - 1, (end - r.l).max(1), 3), ACC);
            crate::controls::thumb(s, end, cy, ACC, self.over == Some(Slider(i)));
            let t = if i == 0 {
                format!("{:.1} px", style.width)
            } else {
                format!("{}%", style.alpha)
            };
            self.button(s, rect(pad + width - 62, y, 62, 25), &t, Field(i), 1)
        }
        let y = y + 188 + gap;
        s.fill(rect(x, y, right, 1), RULE);
        head(s, rect(pad, y + 4, 85, 26), "Combine");
        s.label(
            rect(pad + 80, y + 4, width - 80, 26),
            "2 closed shapes",
            DIM,
            12,
            400,
            2,
        );
        for (i, t) in ["Add", "Subtract", "Intersect", "Exclude"]
            .iter()
            .enumerate()
        {
            let w = width / 4;
            let r = rect(pad + i as i32 * w, y + 32, w - 2, 27);
            let hot = self.over == Some(Merge(i));
            s.rounded(r, if hot { 0x503047 } else { 0x2b2e35 }, RULE, 5);
            s.label(
                r,
                t,
                if hot { ACC } else { FG },
                if w < 63 { 12 } else { 13 },
                450,
                1,
            );
            self.targets.push((r, Merge(i)))
        }
        let y = y + 68 + gap;
        s.fill(rect(x, y, right, 1), RULE);
        head(s, rect(pad, y + 4, 78, 29), "Layers");
        let n = self.edit.art.objects.len();
        let rows = ((h - 67 - y - 37) / 30).max(1);
        if self.rows != rows {
            self.rows = rows;
            self.reveal();
        }
        self.scroll = self.scroll.clamp(0, (n as i32 - self.rows).max(0));
        self.button(
            s,
            rect(x + right - 82, y + 6, 31, 23),
            "\u{e70e}",
            Scroll(-1),
            0,
        );
        self.button(
            s,
            rect(x + right - 46, y + 6, 31, 23),
            "\u{e70d}",
            Scroll(1),
            0,
        );
        center(
            s,
            rect(pad + 66, y + 4, width - 142, 29),
            &format!("{n}"),
            DIM,
        );
        if n == 0 {
            center(
                s,
                rect(pad, y + 37, width, 31),
                "Draw or place artwork",
                DIM,
            )
        }
        for row in 0..self.rows.min(n as i32 - self.scroll) {
            let i = n - 1 - (self.scroll + row) as usize;
            let o = &self.edit.art.objects[i];
            let yy = y + 36 + row * 30;
            let r = rect(x + 5, yy, right - 10, 29);
            let sel = self.edit.sel.contains(&i);
            if sel || self.over == Some(Layer(i)) {
                let c = if sel { 0x462738 } else { 0x282a31 };
                s.rounded(r, c, c, 6)
            }
            let eye = rect(x + 8, yy, 27, 29);
            let lock = rect(x + right - 38, yy, 30, 29);
            s.icon(
                eye,
                if o.visible { "\u{e7b3}" } else { "\u{ed1a}" },
                if o.visible { DIM } else { 0x707481 },
                14,
            );
            paint_chip(
                s,
                rect(x + 40, yy + 8, 13, 13),
                if o.image.is_some() {
                    Some(0x8089a0)
                } else {
                    o.style.fill.or(o.style.stroke)
                },
            );
            let name = rect(x + 61, yy, right - 101, 29);
            let title = if o.group == 0 {
                o.name.clone()
            } else {
                format!("G{}   {}", o.group, o.name)
            };
            s.label(name, &title, if o.visible { FG } else { DIM }, 14, 450, 0);
            s.icon(
                lock,
                if o.locked { "\u{e72e}" } else { "\u{e785}" },
                if o.locked { ACC } else { DIM },
                14,
            );
            self.targets.push((eye, Eye(i)));
            self.targets.push((lock, Lock(i)));
            self.targets
                .push((rect(x + 36, yy, right - 76, 29), Layer(i)));
            if self.edit.one() == Some(i) {
                self.targets.insert(0, (name, Field(6)))
            }
        }
        let y = h - 63;
        s.fill(rect(x, y - 2, right, 1), RULE);
        for (i, (act, t)) in [
            (Raise(1), "\u{e74a}"),
            (Raise(-1), "\u{e74b}"),
            (Duplicate, "\u{e8c8}"),
            (Remove, "\u{e74d}"),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                s,
                rect(pad + i as i32 * (width / 4), y, width / 4 - 2, 31),
                t,
                act,
                0,
            )
        }
    }

    fn work_area(&mut self, s: &mut Surface) {
        let area = self.stage;
        self.stage.b -= 37;
        let r = self.stage;
        s.fill(area, 0x111216);
        self.targets.push((r, Stage));
        let art = &self.edit.art;
        let k = ((r.w() - 74) as f32 / art.w as f32).min((r.h() - 74) as f32 / art.h as f32)
            * self.zoom;
        let w = (k * art.w as f32).round().max(1.) as i32;
        let h = (k * art.h as f32).round().max(1.) as i32;
        let x = r.l + (r.w() - w) / 2 + self.pan.0.round() as i32;
        let y = r.t + (r.h() - h) / 2 + self.pan.1.round() as i32;
        self.page = rect(x, y, w, h);
        let c = R {
            l: x.max(r.l),
            t: y.max(r.t),
            r: (x + w).min(r.r),
            b: (y + h).min(r.b),
        };
        self.clip_rect = c;
        if c.w() > 0 && c.h() > 0 {
            let detail = if c.w().max(c.h()) > 2048 {
                2048. / c.w().max(c.h()) as f32
            } else {
                1.
            };
            let view = View {
                width: (c.w() as f32 * detail).round().max(1.) as u32,
                height: (c.h() as f32 * detail).round().max(1.) as u32,
                scale: self.scale() * detail,
                origin: Pt((x - c.l) as f32, (y - c.t) as f32) * detail,
            };
            if self.view != Some(view) {
                self.view = Some(view);
                self.refresh()
            }
            if self.transparent {
                s.shade(c, |i, j, _| {
                    if (i / 10 + j / 10) % 2 == 0 {
                        0xd6d8dd
                    } else {
                        0xb9bbc2
                    }
                })
            } else {
                s.fill(c, 0xffffff)
            }
            if let Some(img) = &self.monitor {
                s.blit(img, c, c)
            }
            if self.grid {
                let mut step = 10;
                while step as f32 * self.scale() < 8. {
                    step *= 5
                }
                for col in (0..art.w).step_by(step) {
                    let dx = x + (col as f32 * self.scale()).round() as i32;
                    if dx < c.l || dx >= c.r {
                        continue;
                    }
                    for row in (0..art.h).step_by(step) {
                        let dy = y + (row as f32 * self.scale()).round() as i32;
                        if dy >= c.t && dy < c.b {
                            s.fill(rect(dx, dy, 1, 1), 0x8c8c9b)
                        }
                    }
                }
            }
        } else {
            center(s, r, "Press 0 to fit the page", DIM)
        }
        self.handles(s);
        let y = r.b + 6;
        let x = r.l + 6;
        let edge = r.r;
        self.button(s, rect(x, y, 63, 26), "Page ▾", Page, 1);
        self.button(
            s,
            rect(x + 69, y, 50, 26),
            &self.edit.art.w.to_string(),
            Field(9),
            0,
        );
        center(s, rect(x + 121, y, 13, 26), "×", DIM);
        self.button(
            s,
            rect(x + 136, y, 50, 26),
            &self.edit.art.h.to_string(),
            Field(10),
            0,
        );
        label(s, rect(x + 191, y, 29, 26), "px", DIM);
        self.button(s, rect(edge - 188, y, 31, 26), "−", Zoom(-1), 1);
        center(
            s,
            rect(edge - 153, y, 61, 26),
            &format!("{:.0}%", self.scale() * 100.),
            FG,
        );
        self.button(s, rect(edge - 89, y, 31, 26), "+", Zoom(1), 1);
        self.button(s, rect(edge - 53, y, 47, 26), "Fit", Zoom(0), 1)
    }
    fn handles(&self, s: &Surface) {
        let r = self.stage;
        let line = |p: Pt, q: Pt| aa(s, r, self.xy(p), self.xy(q), ACC, 0.85);
        let dot = |p: Pt, active: bool| {
            let p = self.xy(p);
            let (x, y) = (p.0.round() as i32, p.1.round() as i32);
            if r.inset(5).has(x, y) {
                let b = rect(x - 4, y - 4, 9, 9);
                s.fill(b, 0x381632);
                s.fill(b.inset(1), ACC);
                s.fill(b.inset(2), if active { 0x41182e } else { 0xfff5fa })
            }
        };
        let box_lines = |b: Bounds| {
            let c = b.corners();
            for i in 0..4 {
                line(c[i], c[(i + 1) % 4])
            }
        };
        if let Some(d) = &self.drag {
            if matches!(d.mode, Mode::Box) {
                box_lines(Bounds::new(d.start, d.at));
                return;
            }
        }
        if self.edit.sel.is_empty() {
            return;
        }
        if matches!(self.tool, Tool::Nodes | Tool::Pen) {
            let o = &self.edit.art.objects[self.edit.one().unwrap()];
            if self.edit.pen && !self.dragging() {
                if let (Some(mut p), Some(n)) = (self.ghost, o.paths[0].nodes.last()) {
                    if key(16) {
                        p = snap45(n.p, p)
                    }
                    let mut prev = n.p;
                    for i in 1..=24 {
                        let v = eval(*n, Node::new(p), i as f32 / 24.);
                        line(prev, v);
                        prev = v;
                    }
                }
            }
            if o.image.is_some() {
                return;
            }
            for (j, c) in o.paths.iter().enumerate() {
                let pts = c.flatten(0.65 / self.scale());
                for edge in pts.windows(2) {
                    line(edge[0], edge[1])
                }
                for (k, n) in c.nodes.iter().enumerate() {
                    let active = self.edit.node == Some((j, k));
                    if active {
                        for p in [n.left, n.right] {
                            if p != n.p {
                                line(n.p, p);
                                dot(p, false)
                            }
                        }
                    }
                    dot(n.p, active)
                }
            }
        } else if matches!(
            self.tool,
            Tool::Select | Tool::Rect | Tool::Oval | Tool::Line | Tool::Star | Tool::Pencil
        ) {
            let b = self.edit.bounds().unwrap();
            if self.edit.sel.len() > 1 {
                for &i in &self.edit.sel {
                    box_lines(self.edit.art.objects[i].bounds())
                }
            }
            box_lines(b);
            for c in b.corners() {
                dot(c, false)
            }
            let p = Pt(b.mid().0, b.a.1);
            let q = p - Pt(0., 24. / self.scale());
            line(p, q);
            let q = self.xy(q);
            if r.inset(6).has(q.0 as i32, q.1 as i32) {
                s.ring(q.0 as i32, q.1 as i32, 5, ACC)
            }
        }
    }
    pub fn cursor(&self, _x: i32, _y: i32) -> usize {
        match self.tool {
            Tool::Text => 32513,
            Tool::Pan => 32646,
            Tool::Select => 32512,
            _ => 32515,
        }
    }
}
fn paint_chip(s: &Surface, r: R, c: Option<u32>) {
    s.rounded(r, c.unwrap_or(0xf7f7fa), 0x777a84, 4);
    if c.is_none() {
        s.line((r.l + 1, r.b - 2), (r.r - 2, r.t + 1), 0xe44158, 2)
    }
}
fn aa(s: &Surface, r: R, p: Pt, q: Pt, color: u32, width: f32) {
    let b = Bounds::new(p, q);
    let (x0, x1) = (
        (b.a.0.floor() as i32).saturating_sub(3).max(r.l),
        (b.b.0.ceil() as i32).saturating_add(3).min(r.r),
    );
    let (y0, y1) = (
        (b.a.1.floor() as i32).saturating_sub(3).max(r.t),
        (b.b.1.ceil() as i32).saturating_add(3).min(r.b),
    );
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let d = q - p;
    let draw = |x: i32, y: i32, w: i32, h: i32| {
        s.shade(rect(x, y, w, h), |i, j, c| {
            let dist = line_dist(Pt((x + i) as f32, (y + j) as f32), p, q).0;
            mix(c, color, ((0.5 + width - dist).clamp(0., 1.) * 255.) as u32)
        })
    };
    if d.0.abs() > d.1.abs() && d.0.abs() > 1. {
        for x in x0..x1 {
            let y = (p.1 + (x as f32 - p.0) * d.1 / d.0).round() as i32;
            let top = (y - 2).max(y0);
            let bot = (y + 3).min(y1);
            if top < bot {
                draw(x, top, 1, bot - top)
            }
        }
    } else if d.1.abs() > 1. {
        for y in y0..y1 {
            let x = (p.0 + (y as f32 - p.1) * d.0 / d.1).round() as i32;
            let left = (x - 2).max(x0);
            let right = (x + 3).min(x1);
            if left < right {
                draw(left, y, right - left, 1)
            }
        }
    } else {
        draw(x0, y0, x1 - x0, y1 - y0)
    }
}
fn tool_icon(s: &Surface, r: R, t: Tool, c: u32) {
    let p = |x: f32, y: f32| Pt(r.l as f32 + x, r.t as f32 + y);
    let path = |pts: &[(i32, i32)]| {
        for pair in pts.windows(2) {
            let a = pair[0];
            let b = pair[1];
            aa(
                s,
                r,
                p(a.0 as f32, a.1 as f32),
                p(b.0 as f32, b.1 as f32),
                c,
                0.82,
            )
        }
    };
    match t {
        Tool::Select => path(&[
            (2, 1),
            (16, 9),
            (10, 10),
            (14, 16),
            (11, 17),
            (7, 11),
            (3, 15),
            (2, 1),
        ]),
        Tool::Nodes => {
            path(&[(2, 15), (8, 4), (16, 10)]);
            for (x, y) in [(2, 15), (8, 4), (15, 10)] {
                s.fill(rect(r.l + x - 2, r.t + y - 2, 5, 5), c)
            }
        }
        Tool::Pen => {
            path(&[
                (1, 16),
                (4, 6),
                (12, 4),
                (14, 6),
                (12, 13),
                (1, 16),
                (7, 10),
            ]);
            path(&[(10, 2), (16, 8)])
        }
        Tool::Pencil => path(&[
            (1, 16),
            (3, 11),
            (13, 1),
            (16, 4),
            (6, 14),
            (1, 16),
            (4, 12),
        ]),
        Tool::Rect => path(&[(1, 3), (16, 3), (16, 15), (1, 15), (1, 3)]),
        Tool::Oval => s.ring(r.l + 9, r.t + 9, 7, c),
        Tool::Line => path(&[(2, 16), (16, 2)]),
        Tool::Star => {
            let pts = star(Bounds::new(p(0., 0.), p(17., 17.)), 5, 0.48).flatten(1.);
            for z in pts.windows(2) {
                aa(s, r, z[0], z[1], c, 0.8)
            }
        }
        Tool::Text => {
            path(&[(2, 5), (2, 2), (15, 2), (15, 5)]);
            path(&[(9, 2), (9, 16)]);
            path(&[(6, 16), (12, 16)])
        }
        Tool::Dropper => {
            path(&[(1, 16), (3, 11), (12, 2), (15, 5), (6, 14), (1, 16)]);
            path(&[(7, 4), (13, 10)])
        }
        Tool::Pan => s.icon(rect(r.l - 3, r.t - 3, 24, 24), "\u{e7c9}", c, 17),
        Tool::Zoom => {
            s.ring(r.l + 7, r.t + 7, 6, c);
            path(&[(11, 11), (16, 16)])
        }
    }
}
