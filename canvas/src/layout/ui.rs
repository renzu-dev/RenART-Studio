use super::*;
use crate::{controls, draw::Surface};
const FG: u32 = 0xf2f4f6;
const DIM: u32 = 0xabb4c2;
const LINE: u32 = 0x363c45;
const BG: u32 = 0x14171b;
const PANEL: u32 = 0x20242a;
const HOT: u32 = 0xff827b;
const BLUE: u32 = 0x52b6ff;
fn label(s: &Surface, r: R, t: &str, c: u32) {
    s.label(r, t, c, 13, 450, 0)
}
fn section(s: &Surface, x: i32, y: i32, t: &str) {
    s.label(rect(x, y, 225, 24), t, DIM, 12, 650, 0)
}
fn mark(s: &Surface, x: i32, y: i32) {
    s.rounded(rect(x, y, 32, 32), HOT, HOT, 6);
    s.label(rect(x, y, 32, 31), "Ly", BG, 18, 700, 1)
}
impl App {
    fn button(&mut self, s: &Surface, r: R, a: A, t: &str) {
        let f = self.st.frame();
        let active = match a {
            Tool(i) => self.tool == i,
            Guides => self.guides && !self.proof,
            Snap => self.snap,
            Proof => self.proof,
            Tab(d) => d == self.doc,
            Bold => matches!(f.map(|f|&f.content),Some(Content::Text{style,..}) if style.bold),
            Align(v) => {
                matches!(f.map(|f|&f.content),Some(Content::Text{style,..}) if style.align==v)
            }
            Numbering => self.st.b.numbers,
            Lock => f.is_some_and(|f| f.locked),
            _ => false,
        };
        let locked = f.is_some_and(|f| f.locked);
        let disabled = match a {
            Undo => self.history.is_empty(),
            Redo => self.redo.is_empty(),
            DeletePage => self.st.b.pages.len() < 2,
            Stack(up) => {
                self.st.sel.is_none_or(|i| {
                    if up {
                        i + 1 >= self.st.b.pages[self.st.p].len()
                    } else {
                        i == 0
                    }
                }) || locked
            }
            Order(false) => self.st.p == 0,
            Order(true) => self.st.p + 1 >= self.st.b.pages.len(),
            Tab(false) | Lock => f.is_none(),
            List => self.st.b.pages[self.st.p].is_empty(),
            EditText | Continue | Link | Separate | Font | StyleSet | Align(_) | Bold | Fill
            | Replace | Ink | Duplicate | Remove | Center => f.is_none() || locked,
            Export => self.export.is_some(),
            _ => false,
        };
        let primary = a == Export || a == New && self.home;
        let over = self.hot == Some(a);
        let color = if disabled {
            0x747e8b
        } else if primary {
            BG
        } else if active {
            HOT
        } else {
            FG
        };
        if matches!(a, Tab(_)) {
            if active {
                s.fill(rect(r.l + 8, r.b - 2, r.w() - 16, 2), HOT)
            }
        } else {
            let bg = if primary {
                if over {
                    0xff9993
                } else {
                    HOT
                }
            } else if active {
                0x553438
            } else if over && !disabled {
                0x424b58
            } else {
                0x2c323b
            };
            s.rounded(r, bg, if active { 0x784849 } else { bg }, 5)
        }
        s.label(
            r,
            t,
            color,
            13,
            if active || primary { 650 } else { 480 },
            1,
        );
        if !disabled {
            self.hits.push((r, a))
        }
    }
    fn group(&mut self, s: &Surface, r: R, items: &[(A, &str)]) {
        let n = items.len() as i32;
        for (j, &(a, t)) in items.iter().enumerate() {
            let x = r.l + j as i32 * (r.w() + 4) / n;
            let end = r.l + (j as i32 + 1) * (r.w() + 4) / n;
            self.button(s, rect(x, r.t, end - x - 4, r.h()), a, t)
        }
    }
    fn welcome(&mut self, s: &mut Surface) {
        let w = (s.w - 100).clamp(800, 1060);
        let x = (s.w - w) / 2;
        let y = (s.h - 508) / 2;
        let r = rect(x + 320, y, w - 320, 424);
        s.fill(rect(x, y, w, 508), PANEL);
        let width = r.w().max(r.h() * 3 / 2);
        s.blit(&self.art, rect(r.r - width, y, width, width * 2 / 3), r);
        s.fill(rect(r.l + 34, y + 45, 60, 6), HOT);
        s.label(
            rect(r.l + 32, y + 64, 400, 25),
            "FIELD JOURNAL     /     01",
            0xfff7e8,
            14,
            600,
            0,
        );
        s.label(
            rect(r.l + 27, y + 78, r.w() - 32, 110),
            "TIDELINE",
            0xfff7e8,
            79,
            800,
            0,
        );
        mark(s, x + 30, y + 33);
        s.label(
            rect(x + 74, y + 30, 235, 37),
            "RenART Layout",
            FG,
            26,
            700,
            0,
        );
        label(
            s,
            rect(x + 30, y + 86, 266, 24),
            "Page design and publishing",
            DIM,
        );
        label(
            s,
            rect(x + 30, y + 454, 260, 24),
            "RenART Suite     /     0.10.0",
            DIM,
        );
        s.label(
            rect(r.l + 24, r.b + 11, 305, 31),
            "Tideline",
            FG,
            19,
            650,
            0,
        );
        label(
            s,
            rect(r.l + 24, r.b + 40, 330, 25),
            "An editable three-page field journal",
            DIM,
        );
        if self.splash {
            label(
                s,
                rect(x + 30, y + 154, 265, 29),
                "Preparing your workspace…",
                HOT,
            );
            return;
        }
        self.button(s, rect(x + 30, y + 130, 260, 40), New, "New publication");
        self.button(
            s,
            rect(x + 30, y + 179, 260, 40),
            Open,
            "Open publication or IDML",
        );
        self.button(s, rect(r.r - 177, r.b + 23, 150, 37), Demo, "Open example");
        section(s, x + 30, y + 244, "RECENT PROJECTS");
        if self.recents.is_empty() {
            label(
                s,
                rect(x + 30, y + 274, 260, 23),
                "Saved projects will appear here.",
                DIM,
            )
        }
        for i in 0..self.recents.len().min(5) {
            self.button(
                s,
                rect(x + 30, y + 274 + 32 * i as i32, 260, 28),
                Recent(i),
                &files::name(&self.recents[i]),
            )
        }
    }
    fn sidebar(&mut self, s: &mut Surface, w: i32, b: i32) {
        s.fill(rect(0, 54, w, b - 54), PANEL);
        section(s, 15, 66, "PAGES");
        s.label(
            rect(w - 64, 66, 48, 24),
            &self.st.b.pages.len().to_string(),
            DIM,
            13,
            500,
            2,
        );
        self.group(
            s,
            rect(12, 97, w - 24, 28),
            &[
                (AddPage, "+ Page"),
                (CopyPage, "Copy"),
                (DeletePage, "Delete"),
            ],
        );
        self.group(
            s,
            rect(12, b - 42, w - 24, 29),
            &[(Order(false), "Move up"), (Order(true), "Move down")],
        );
        let space = b - 186;
        self.rows = (space / 132).max(2) as usize;
        let step = (space / self.rows as i32).min(175);
        self.list = rect(0, 131, w, space);
        let book = &self.st.b;
        if self.thumbs.len() != book.pages.len() {
            self.thumbs = vec![None; book.pages.len()]
        }
        self.top = self.top.min(book.pages.len().saturating_sub(self.rows));
        for (row, i) in (self.top..book.pages.len()).take(self.rows).enumerate() {
            let r = rect(10, 135 + row as i32 * step, w - 20, step - 5);
            let selected = i == self.st.p;
            let hot = self.hot == Some(Page(i));
            let k = ((r.h() - 35) as f32 / book.h).min((r.w() - 18) as f32 / book.w);
            let size = ((book.w * k).round() as i32, (book.h * k).round() as i32);
            let thumb = rect((w - size.0) / 2, r.t + 7, size.0, size.1);
            if selected || hot {
                s.rounded(
                    r,
                    if selected { 0x432f34 } else { LINE },
                    if selected { 0xbb6664 } else { LINE },
                    6,
                )
            }
            if self.thumbs[i].is_none() {
                self.thumbs[i] = self.metrics.page(book, i, &self.flow, k * 2.).ok()
            }
            if let Some(img) = &self.thumbs[i] {
                s.blit(img, thumb, thumb)
            }
            let warning = self.flow.overflow.iter().any(|o| o.0 == i);
            s.label(
                rect(r.l, r.b - 25, r.w(), 22),
                &format!(
                    "{:02}{}",
                    i + 1,
                    if warning { "   /   Overset" } else { "" }
                ),
                if warning || selected { HOT } else { DIM },
                13,
                600,
                1,
            );
            self.hits.push((r, Page(i)))
        }
    }
    fn slider(&mut self, s: &Surface, x: i32, y: i32, i: usize, title: &str) {
        let Some((v, _, _)) = self.range(i) else {
            return;
        };
        let field = rect(s.w - 78, y + 2, 62, 24);
        let track = rect(x + 75, y, field.l - x - 86, 28);
        let mid = y + 14;
        let on = i >= 10 || self.st.frame().is_some_and(|f| !f.locked);
        let c = if on { HOT } else { DIM };
        let knob = self.track(i, track).unwrap().position();
        label(s, rect(x, y, 73, 28), title, if on { FG } else { DIM });
        s.fill(rect(track.l, mid, track.w(), 2), 0x525965);
        s.fill(rect(track.l, mid, knob - track.l, 2), c);
        controls::thumb(s, knob, mid, c, self.hot == Some(Slider(i)));
        s.rounded(field, BG, LINE, 3);
        let value = if v.fract().abs() < 0.001 {
            format!("{v:.0}")
        } else {
            format!("{v:.1}")
        };
        s.label(field, &value, FG, 13, 500, 1);
        if on {
            self.hits.extend([(track, Slider(i)), (field, Value(i))])
        }
    }
    fn properties(&mut self, s: &Surface, right: i32, b: i32) {
        let x = right + 16;
        let w = s.w - x - 16;
        s.fill(rect(right, 54, s.w - right, b - 54), PANEL);
        self.group(
            s,
            rect(x, 60, w, 37),
            &[(Tab(false), "Frame"), (Tab(true), "Document")],
        );
        if self.doc || self.st.frame().is_none() {
            section(s, x, 116, "PAGE SIZE    /    POINTS");
            for (i, name) in ["Width", "Height", "Margin", "Bleed", "Columns"]
                .iter()
                .enumerate()
            {
                self.slider(s, x, 147 + i as i32 * 35, 10 + i, name)
            }
            self.button(s, rect(x, 336, w, 30), Numbering, "Automatic page numbers");
            s.fill(rect(x, 387, w, 1), LINE);
            section(s, x, 403, "PUBLICATION");
            let words = self
                .st
                .b
                .stories
                .values()
                .map(|v| v.split_whitespace().count())
                .sum::<usize>();
            for (i, t) in [
                format!(
                    "{} pages     /     {} frames",
                    self.st.b.pages.len(),
                    self.st.b.items().count()
                ),
                format!(
                    "{} stories     /     {words} words",
                    self.st.b.stories.len()
                ),
                "72 points per inch".into(),
            ]
            .iter()
            .enumerate()
            {
                label(s, rect(x, 433 + 24 * i as i32, w, 25), t, DIM)
            }
            self.button(s, rect(x, 528, w, 30), List, "Select a frame…");
            return;
        }
        let f = self.st.frame().unwrap().clone();
        let lock = if f.locked { "Unlock" } else { "Lock" };
        s.label(
            rect(x, 108, w - 70, 28),
            &format!("{}  {:02}", f.label(), f.id),
            FG,
            17,
            650,
            0,
        );
        self.button(s, rect(x + w - 64, 108, 64, 27), Lock, lock);
        for (i, title) in ["X", "Y", "Width", "Height"].iter().enumerate() {
            self.slider(s, x, 142 + 28 * i as i32, i, title)
        }
        self.group(
            s,
            rect(x, 265, w, 27),
            &[
                (Stack(false), "Lower"),
                (Stack(true), "Raise"),
                (Center, "Center"),
            ],
        );
        s.fill(rect(x, 304, w, 1), LINE);
        if let Content::Photo { fill, .. } = f.content {
            section(s, x, 316, "PICTURE");
            if let Some((r, im)) = f.image_rect() {
                label(
                    s,
                    rect(x, 344, w, 25),
                    &format!(
                        "{} × {} px    /    {:.0} ppi",
                        im.w,
                        im.h,
                        72. * im.w as f32 / r.w
                    ),
                    DIM,
                )
            }
            self.group(
                s,
                rect(x, 383, w, 29),
                &[
                    (Fill, if fill { "Fit inside" } else { "Fill frame" }),
                    (Replace, "Replace…"),
                ],
            );
            self.slider(s, x, 425, 8, "Pan X");
            self.slider(s, x, 456, 9, "Pan Y");
        } else {
            if let Content::Text { style: t, story } = f.content {
                self.group(
                    s,
                    rect(x, 315, w, 27),
                    &[
                        (EditText, "Edit story"),
                        (Link, "Link frame"),
                        (Continue, "Flow +"),
                    ],
                );
                self.button(s, rect(x, 348, w - 117, 26), Font, FONTS[t.face as usize]);
                self.button(s, rect(x + w - 111, 348, 45, 26), Bold, "B");
                self.button(s, rect(x + w - 60, 348, 60, 26), StyleSet, "Style");
                self.slider(s, x, 378, 4, "Size");
                self.slider(s, x, 406, 5, "Leading %");
                self.slider(s, x, 434, 6, "Columns");
                self.slider(s, x, 462, 7, "Gutter");
                self.group(
                    s,
                    rect(x, 496, w, 26),
                    &[
                        (Align(0), "Left"),
                        (Align(1), "Center"),
                        (Align(2), "Right"),
                    ],
                );
                if self
                    .st
                    .b
                    .items()
                    .filter(|v| v.story() == Some(story))
                    .count()
                    > 1
                {
                    self.button(
                        s,
                        rect(x, 570, if b < 642 { w - 124 } else { w }, 26),
                        Separate,
                        "Split story here",
                    )
                } else {
                    label(
                        s,
                        rect(x, 570, if b < 642 { w - 124 } else { w }, 26),
                        &match self.st.b.stories[&story].split_whitespace().count() {
                            1 => "1 word in story".into(),
                            n => format!("{n} words in story"),
                        },
                        DIM,
                    )
                }
            } else {
                section(s, x, 319, "FILL")
            }
            let y = if f.story().is_some() { 532 } else { 352 };
            let colors = [
                0x142229, 0xfff7e8, 0xffffff, 0xff5647, 0xeeb234, 0x13897d, 0x4173cf, 0x864daa,
            ];
            for (i, c) in colors.into_iter().enumerate() {
                let step = (w - 80) / 8;
                let sw = rect(x + i as i32 * step, y + 2, step - 3, 22);
                s.rounded(sw, c, if c == f.ink { HOT } else { LINE }, 3);
                if !f.locked {
                    self.hits.push((sw, Swatch(c)))
                }
            }
            self.button(
                s,
                rect(x + w - 78, y, 78, 26),
                Ink,
                &format!("#{:06X}", f.ink),
            );
        }
        if b < 642 && f.story().is_some() {
            self.group(
                s,
                rect(x + w - 120, 569, 120, 27),
                &[(Duplicate, "Copy"), (Remove, "Delete")],
            );
        } else {
            self.group(
                s,
                rect(x, b - 39, w, 28),
                &[(Duplicate, "Duplicate"), (Remove, "Delete")],
            )
        }
    }

    fn workspace(&mut self, s: &mut Surface, r: R) {
        self.stage = r;
        self.hits.push((r, Stage));
        let b = &self.st.b;
        self.z = (((r.w() - 54).max(1) as f32 / b.w).min((r.h() - 48).max(1) as f32 / b.h)
            * self.mag)
            .max(0.01);
        let w = (b.w * self.z).round().max(1.) as i32;
        let h = (b.h * self.z).round().max(1.) as i32;
        self.page = rect(
            r.l + (r.w() - w) / 2 + self.pan[0].round() as i32,
            r.t + (r.h() - h) / 2 + self.pan[1].round() as i32,
            w,
            h,
        );
        let page = self.page;
        s.fill(r, 0x171a1f);
        unsafe {
            SaveDC(s.dc);
            IntersectClipRect(s.dc, r.l, r.t, r.r, r.b);
        }
        s.fill(page.inset(-3), 0x090c0f);
        if self.preview.is_none() || self.last_size != (w, h) {
            let draft = self.drag.is_some();
            let max = if draft { 730. } else { 1980. };
            let k = (self.z * if draft { 1. } else { 2. }).min(max / b.w.max(b.h));
            self.preview = self.metrics.page(b, self.st.p, &self.flow, k).ok();
            self.last_size = (w, h)
        }
        if let Some(im) = &self.preview {
            s.blit(im, page, r)
        }
        if !self.proof {
            if self.guides {
                let m = b.margin;
                if b.bleed > 0. {
                    let d = (b.bleed * self.z).round() as i32;
                    s.frame(page.inset(-d), 0xc35756)
                }
                let guide = self.screen(bounds(m, m, b.w - 2. * m, b.h - 2. * m));
                s.frame(guide, 0xcf84d9);
                for i in 1..b.columns as i32 {
                    s.fill(
                        rect(
                            guide.l + i * guide.w() / b.columns as i32,
                            guide.t,
                            1,
                            guide.h(),
                        ),
                        0xcf84d9,
                    )
                }
            }
            for (i, f) in b.pages[self.st.p].iter().enumerate() {
                let t = self.screen(f.rect);
                let active = self.st.sel == Some(i);
                if active {
                    s.frame(t, if f.locked { DIM } else { BLUE });
                    if !f.locked {
                        for (a, b, _) in gestures::handles(t) {
                            let k = rect(a - 3, b - 3, 7, 7);
                            s.fill(k, 0xffffff);
                            s.frame(k, BLUE)
                        }
                    }
                }
                if self.flow.overflow.contains(&(self.st.p, f.id)) {
                    let badge = rect(t.r - 15, t.b - 15, 16, 16);
                    s.fill(badge, 0xda342c);
                    s.label(badge, "+", 0xffffff, 15, 700, 1)
                }
            }
        }
        unsafe {
            RestoreDC(s.dc, -1);
        }
    }
    pub fn paint(&mut self, s: &mut Surface) {
        self.hits.clear();
        s.fill(rect(0, 0, s.w, s.h), BG);
        if self.home || self.splash {
            self.welcome(s);
            return;
        }
        self.reflow();
        let left = (s.w / 6).clamp(164, 218);
        let right = s.w - (s.w / 5).clamp(276, 325);
        let w = right - left;
        let b = s.h - 29;
        s.fill(rect(0, 0, s.w, 53), PANEL);
        mark(s, 13, 11);
        s.label(rect(54, 0, 134, 52), "RenART Layout", FG, 17, 650, 0);
        self.group(
            s,
            rect(192, 12, 243, 29),
            &[(Home, "Home"), (New, "New"), (Open, "Open"), (Help, "Help")],
        );
        let title = format!(
            "{}{}",
            self.title,
            if self.st.rev != self.saved {
                "   •"
            } else {
                ""
            }
        );
        s.label(rect(440, 0, s.w - 787, 53), &title, FG, 15, 600, 1);
        self.group(
            s,
            rect(s.w - 339, 12, 122, 29),
            &[(Undo, "Undo"), (Redo, "Redo")],
        );
        self.group(
            s,
            rect(s.w - 206, 12, 193, 29),
            &[(Save, "Save"), (SaveAs, "Save as"), (Export, "Export")],
        );
        s.fill(rect(left, 54, w, 46), 0x1d2026);
        self.group(
            s,
            rect(left + 9, 63, (w - 108).min(565), 28),
            &[
                (Tool(0), "Select"),
                (Tool(1), "Text"),
                (Tool(2), "Box"),
                (Import, "Place…"),
                (Tool(3), "Hand"),
                (List, "Layers"),
            ],
        );
        self.button(s, rect(right - 90, 63, 80, 28), Proof, "Proof");
        self.workspace(s, rect(left + 1, 100, w - 2, b - 145));
        self.sidebar(s, left, b);
        self.properties(s, right, b);
        self.group(
            s,
            rect(left + 10, b - 37, 143, 28),
            &[(Guides, "Guides"), (Snap, "Snap")],
        );
        let z = right - 198;
        self.button(s, rect(z, b - 37, 34, 28), Zoom(-1), "−");
        s.label(
            rect(z + 34, b - 37, 62, 28),
            &format!("{:.0}%", self.z * 100.),
            FG,
            13,
            500,
            1,
        );
        self.button(s, rect(z + 96, b - 37, 34, 28), Zoom(1), "+");
        self.button(s, rect(z + 135, b - 37, 52, 28), Fit, "Fit");
        s.label(
            rect(left + 155, b - 37, w - 356, 28),
            &format!("{}  /  {}", self.st.p + 1, self.st.b.pages.len()),
            DIM,
            13,
            500,
            1,
        );
        s.fill(rect(0, b, s.w, 29), 0x101317);
        let issues = self.flow.checks(&self.st.b);
        let clear = issues.is_empty();
        let hint = match self.hot {
            Some(Continue) => "Flow +    /    Add a linked frame to the next page",
            Some(Link) => "Draw a linked text frame here or switch pages first",
            Some(Separate) => "Split the story at the start of this continuation frame",
            Some(Slider(_)) => {
                "Shift for precision    /    Ctrl+wheel to nudge    /    Double-click to reset"
            }
            Some(Import) => "Place an image, a PSD or Canvas composite, or UTF-8 text",
            Some(Proof) => "W    /    Hide editing guides and handles to review the page",
            _ => &self.status,
        };
        label(s, rect(15, b, s.w - 230, 29), hint, DIM);
        let r = rect(s.w - 216, b + 1, 200, 27);
        self.hits.push((r, Preflight));
        let text = if clear {
            "Preflight   /   Clear".to_owned()
        } else {
            format!("Preflight   /   {} to check", issues.len())
        };
        s.label(r, &text, if clear { 0x80d6af } else { HOT }, 13, 550, 2)
    }
}
