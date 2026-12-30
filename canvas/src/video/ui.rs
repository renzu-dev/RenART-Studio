use super::*;
use crate::draw::{mix, Surface};
const BG: u32 = 0x111216;
const PANEL: u32 = 0x1c1e23;
const RULE: u32 = 0x33363f;
const FG: u32 = 0xeff0f6;
const DIM: u32 = 0xaab0bd;
const ACC: u32 = 0xc0a2ff;
const TEAL: u32 = 0x6bddcf;
const HOT: u32 = 0x9970ef;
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
fn time(s: &Surface, r: R, f: i32, c: u32) {
    s.label(r, &tc(f), c, 14, 550, 1)
}
fn waveform(s: &Surface, r: R, points: &[u8], color: u32) {
    if points.is_empty() || r.w() < 2 {
        return;
    }
    let mid = (r.b + r.t) / 2;
    for x in (0..r.w()).step_by(2) {
        let lo = x as usize * points.len() / r.w() as usize;
        let hi = ((x + 2) as usize * points.len() / r.w() as usize).clamp(lo + 1, points.len());
        let amp = points[lo..hi].iter().copied().max().unwrap_or(0) as f32 / 255.;
        let d = (amp.sqrt() * ((r.h() - 2) as f32 * 0.49)) as i32;
        s.fill(rect(r.l + x, mid - d, 1, d * 2 + 1), color)
    }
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
            2 => 0x3b3057,
            3 => 0xac86ff,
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
            s.label(rect(x, y - 48, 510, 88), "RenART Video", FG, 62, 650, 0);
            s.label(
                rect(x + 3, y + 54, 415, 30),
                "Editing and finishing     /     0.10.0",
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
        s.label(rect(x + 48, y, 345, 37), "RenART Video", FG, 23, 600, 0);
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
            "Start editing",
            FG,
            38,
            600,
            0,
        );
        s.label(
            rect(x + 37, y + 151, 480, 30),
            "Cut footage, layer graphics and mix your soundtrack.",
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
            "Import media…",
            Import,
            1,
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
                "Your saved timelines will appear here.",
                FG,
                17,
                550,
                0,
            );
            label(
                s,
                rect(x + 24, panel.t + 55, ww - 45, 30),
                "Drop a movie, photo, .rvideo project or CMX edit list to get started.",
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
                        0x302943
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
        let status = if self.loading.is_some() {
            "Reading your media…"
        } else if self.ready {
            "Local media   /   FFmpeg and FFprobe detected"
        } else {
            "FFmpeg and FFprobe required. See VIDEO.md for setup, then restart."
        };
        label(
            s,
            rect(x, h - 58, ww, 33),
            status,
            if self.ready { DIM } else { 0xffce81 },
        )
    }
    pub fn paint(&mut self, s: &mut Surface) {
        self.targets.clear();
        let (w, h) = (s.w, s.h);
        s.fill(rect(0, 0, w, h), BG);
        if w < 960 || h < 610 {
            center(
                s,
                rect(0, 0, w, h),
                "Enlarge the window to edit your timeline.",
                FG,
            );
            return;
        }
        if self.splash || self.home {
            self.start(s);
            return;
        }
        let left = (w / 5).clamp(213, 310);
        let right = (w / 5).clamp(234, 305);
        let bottom = h - (h * 36 / 100).clamp(256, 376);
        let mid = w - left - right;
        s.fill(rect(0, 0, w, 50), PANEL);
        logo(s, &self.logo, rect(16, 10, 30, 30));
        s.label(rect(56, 0, 134, 49), "RenART Video", FG, 18, 620, 0);
        self.button(s, rect(194, 9, 32, 31), "\u{e80f}", Home, 0);
        self.button(s, rect(235, 9, 85, 31), "+  Import", Import, 1);
        let mut title = self
            .path
            .as_deref()
            .map(files::name)
            .unwrap_or_else(|| "Untitled sequence".into());
        if self.plan.seq != self.saved {
            title.push_str("  •")
        }
        center(s, rect(330, 0, w - 700, 49), &title, FG);
        for (i, (btn, k)) in [("\u{e7a7}", Undo), ("\u{e7a6}", Redo), ("\u{e897}", Help)]
            .into_iter()
            .enumerate()
        {
            self.button(s, rect(w - 357 + i as i32 * 36, 9, 33, 31), btn, k, 0)
        }
        self.button(s, rect(w - 246, 9, 75, 31), "Save", Save, 1);
        self.button(s, rect(w - 166, 9, 54, 31), "EDL", Exchange, 1);
        if self.exporting.is_some() {
            self.button(s, rect(w - 106, 9, 92, 31), "Cancel", Cancel, 2)
        } else {
            self.button(s, rect(w - 106, 9, 92, 31), "Export…", Export, 3)
        }
        let body = rect(left + 3, 53, mid - 6, bottom - 56);
        s.fill(body, 0x131419);
        s.fill(rect(body.l, 53, body.w(), 36), PANEL);
        head(s, rect(body.l + 14, 53, 125, 36), "Program");
        let (vw, vh) = FORMATS[self.plan.seq.format];
        self.button(
            s,
            rect(body.r - 195, 57, 185, 28),
            &format!("{vw} × {vh}   /   30 fps   ▾"),
            Format,
            0,
        );
        let viewer = rect(body.l + 8, 96, body.w() - 16, bottom - 150);
        let panel = fitted(viewer, vw, vh);
        s.fill(panel, 0x07080b);
        if let Some(img) = &self.monitor {
            if img.w > 1 {
                s.blit(img, panel, panel)
            }
        } else if self.plan.seq.total() == 0 {
            s.icon(
                rect(panel.l, (panel.t + panel.b) / 2 - 45, panel.w(), 36),
                "\u{e8b2}",
                DIM,
                27,
            );
            center(
                s,
                rect(panel.l, (panel.t + panel.b) / 2, panel.w(), 32),
                "Drop footage here",
                DIM,
            )
        } else {
            center(s, panel, "Preparing preview…", DIM)
        }
        let y = bottom - 48;
        let cx = left + mid / 2;
        time(s, rect(body.l + 7, y, 98, 43), self.frame, ACC);
        time(
            s,
            rect(body.r - 108, y, 102, 43),
            self.plan.seq.total(),
            DIM,
        );
        for (i, (icon, k)) in [
            ("\u{e892}", Jump(-1)),
            ("\u{e76b}", Step(-1)),
            (
                if self.player.is_some() {
                    "\u{e769}"
                } else {
                    "\u{e768}"
                },
                Play,
            ),
            ("\u{e76c}", Step(1)),
            ("\u{e893}", Jump(1)),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                s,
                rect(cx - 97 + 40 * i as i32, y + 5, 35, 33),
                icon,
                k,
                if k == Play { 2 } else { 0 },
            )
        }
        self.pool(s, left, bottom);
        self.inspector(s, w - right, right, bottom);
        self.timeline(s, bottom, h - 28);
        s.fill(rect(0, h - 27, w, 27), PANEL);
        let info = if self.loading.is_some() {
            "Reading media and building waveforms…"
        } else if !self.ready {
            "FFmpeg required for media. See VIDEO.md."
        } else {
            &self.status
        };
        s.label(rect(15, h - 27, w - 286, 27), info, DIM, 13, 400, 0);
        let meta = format!(
            "{} clips     /     30 fps     /     {} s",
            self.plan.seq.clips.len(),
            self.plan.seq.total() / 30
        );
        s.label(rect(w - 270, h - 27, 252, 27), &meta, DIM, 13, 400, 2)
    }
    fn pool(&mut self, s: &mut Surface, w: i32, b: i32) {
        s.fill(rect(0, 53, w, b - 56), PANEL);
        head(s, rect(15, 53, 126, 39), "Media pool");
        s.label(
            rect(w - 73, 53, 54, 39),
            &format!("{:02}", self.plan.bin.len()),
            DIM,
            14,
            500,
            2,
        );
        s.fill(rect(0, 91, w, 1), RULE);
        let flex = ((b - 149) / 64).max(1) as usize;
        self.scroll = self.scroll.min(self.plan.bin.len().saturating_sub(flex));
        if self.plan.bin.is_empty() {
            self.button(s, rect(14, 113, w - 28, 38), "Import footage…", Import, 2)
        }
        for (j, a) in self
            .plan
            .bin
            .iter()
            .enumerate()
            .skip(self.scroll)
            .take(flex)
        {
            let y = 97 + (j - self.scroll) as i32 * 64;
            let r = rect(7, y, w - 14, 60);
            let sel = self
                .plan
                .seq
                .get(self.sel)
                .is_some_and(|z| z.path == a.path);
            let bg = if self.over == Some(Reuse(j)) {
                0x383942
            } else if sel {
                0x302943
            } else {
                PANEL
            };
            s.rounded(r, bg, bg, 8);
            let t = rect(15, y + 8, 75, 44);
            s.fill(t, 0x0c1014);
            if let Some(i) = &a.thumb {
                s.blit(i, fitted(t, i.w as i32, i.h as i32), t)
            } else {
                waveform(s, t.inset(4), &a.peaks, TEAL)
            }
            s.label(
                rect(100, y + 5, w - 112, 26),
                &files::name(&a.path),
                FG,
                14,
                550,
                0,
            );
            let v = match a.kind {
                Kind::Still => format!("{} × {}", a.size.0, a.size.1),
                _ => tc(a.duration),
            };
            s.label(
                rect(100, y + 29, w - 112, 24),
                &v,
                if sel { ACC } else { DIM },
                13,
                400,
                0,
            );
            self.targets.push((r, Reuse(j)))
        }
        let width = (w - 29) / 2;
        self.button(s, rect(12, b - 45, width, 31), "+  Artwork", Title, 1);
        self.button(s, rect(17 + width, b - 45, width, 31), "+  Audio", Music, 1)
    }
    fn inspector(&mut self, s: &Surface, x: i32, w: i32, b: i32) {
        s.fill(rect(x, 53, w, b - 56), PANEL);
        let x = x + 15;
        let w = w - 30;
        head(s, rect(x, 53, w, 39), "Inspector");
        s.fill(rect(x - 15, 91, w + 30, 1), RULE);
        let Some(shot) = self.plan.seq.get(self.sel) else {
            label(
                s,
                rect(x, 111, w, 32),
                "Select a clip in the timeline.",
                DIM,
            );
            return;
        };
        let name = match self.sel {
            Cut(_) => "V1    •    PICTURE",
            Bed => "A2    •    SOUNDTRACK",
            Art => "V2    •    ARTWORK",
        };
        s.label(rect(x, 105, w, 23), name, ACC, 12, 600, 0);
        head(s, rect(x, 129, w, 27), shot.name());
        let start = match self.sel {
            Cut(i) => self.plan.seq.start(i),
            _ => shot.at,
        };
        let tight = b < 460;
        let step = if tight { 23 } else { 30 };
        for (i, (name, v)) in [
            ("Timeline in", start),
            ("Source in", shot.src),
            ("Duration", shot.len),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 164 + i as i32 * step;
            label(s, rect(x, y, w - 110, step), name, DIM);
            s.label(rect(x + w - 113, y, 113, step), &tc(v), FG, 14, 500, 2)
        }
        let y = 170 + step * 3;
        s.fill(rect(x, y, w, 1), RULE);
        let r = rect(x + 5, y + 35, w - 10, 24);
        let gain = shot.gain;
        let is_audio = self.sel != Art;
        label(
            s,
            rect(x, y + 6, w, 29),
            if is_audio { "Audio level" } else { "Opacity" },
            FG,
        );
        s.label(
            rect(x + w - 67, y + 6, 67, 29),
            &format!("{gain}%"),
            ACC,
            14,
            600,
            2,
        );
        self.targets.push((r, Gain));
        let pos = self.slider().unwrap().position();
        s.fill(rect(r.l, r.t + 11, r.w(), 3), 0x444854);
        s.fill(rect(r.l, r.t + 11, pos - r.l, 3), HOT);
        crate::controls::thumb(
            s,
            pos,
            r.t + 12,
            ACC,
            self.over == Some(Gain) || self.drag.as_ref().is_some_and(|d| d.action == Gain),
        );
        let y = y + if tight { 66 } else { 82 };
        let k = (w - 6) / 2;
        for (j, (name, a)) in [("Set in   I", Trim(true)), ("Set out   O", Trim(false))]
            .into_iter()
            .enumerate()
        {
            self.button(s, rect(x + j as i32 * (k + 6), y, k, 29), name, a, 1)
        }
        if b >= y + 70 {
            if matches!(self.sel, Cut(_)) {
                self.button(s, rect(x, y + 36, k, 29), "Move left", Move(-1), 1);
                self.button(s, rect(x + k + 6, y + 36, k, 29), "Move right", Move(1), 1)
            } else {
                self.button(s, rect(x, y + 36, w, 29), "Align to playhead", Place, 2)
            }
        }
        if b > y + 136 {
            label(s, rect(x, y + 84, w, 22), "Drag edges to trim.", DIM);
            label(
                s,
                rect(x, y + 107, w, 22),
                "Shift-drag for fine control.",
                DIM,
            );
        }
    }
    fn timeline(&mut self, s: &mut Surface, y: i32, b: i32) {
        let w = s.w;
        let left = 90;
        let tw = w - left - 13;
        let h = b - y;
        s.fill(rect(0, y, w, h), PANEL);
        let menu = |x, n| rect(x, y + 6, n, 29);
        head(s, menu(15, 90), "Timeline");
        self.button(s, menu(113, 82), "Split   S", Split, 1);
        self.button(s, menu(201, 94), "Duplicate", Copy, 1);
        self.button(s, menu(301, 74), "Delete", Remove, 1);
        self.button(
            s,
            menu(390, 34),
            if self.muted { "\u{e74f}" } else { "\u{e767}" },
            Mute,
            if self.muted { 2 } else { 0 },
        );
        if self.sel == Bed || self.sel == Art {
            self.button(s, menu(435, 65), "−1 fr", Move(-1), 1);
            self.button(s, menu(505, 65), "+1 fr", Move(1), 1)
        }
        self.button(s, menu(w - 196, 33), "\u{e738}", Zoom(-1), 0);
        center(s, menu(w - 159, 53), &format!("{}×", self.zoom), DIM);
        self.button(s, menu(w - 103, 33), "\u{e710}", Zoom(1), 0);
        self.button(s, menu(w - 68, 53), "Fit", Zoom(0), 1);
        let t = y + 42;
        let track = t + 30;
        let th = (b - track - 8) / 4;
        self.lanes = rect(left, t, tw, b - t);
        s.fill(rect(0, t, w, 30), 0x17181d);
        self.targets.push((self.lanes, Seek));
        let span = self.span();
        let origin = self.origin;
        let px = |f: i32| left + ((f - origin) as f64 * tw as f64 / span as f64).round() as i32;
        let mut tick = 1;
        for dt in [
            1, 2, 5, 10, 15, 30, 60, 90, 150, 300, 600, 900, 1800, 3600, 9000, 18000, 36000, 108000,
        ] {
            tick = dt;
            if dt as i64 * tw as i64 > 100 * span as i64 {
                break;
            }
        }
        let rows = [
            ("V2", "Art", ACC),
            ("V1", "Edit", 0x8db7ff),
            ("A1", "Sync", TEAL),
            ("A2", "Mix", TEAL),
        ];
        for (j, (id, n, c)) in rows.into_iter().enumerate() {
            let v = track + j as i32 * th;
            s.fill(rect(left, v, tw, th - 1), 0x14161b);
            s.label(rect(12, v, 29, th), id, c, 13, 650, 0);
            s.label(rect(41, v, 49, th), n, DIM, 12, 400, 0);
        }
        for f in (origin / tick * tick..=origin + span).step_by(tick as usize) {
            let x = px(f);
            if x < left {
                continue;
            }
            if x + 92 < w {
                s.label(rect(x + 6, t, 89, 27), &tc(f), DIM, 12, 400, 0)
            }
            s.fill(rect(x, t + 15, 1, 14), 0x616676);
            s.fill(rect(x, track, 1, th * 4), 0x272a31);
            for i in 1..5 {
                let z = x + i * (px(f + tick) - x) / 5;
                if z < w - 12 {
                    s.fill(rect(z, t + 23, 1, 5), 0x575963)
                }
            }
        }
        if self.plan.seq.art.is_none() {
            label(
                s,
                rect(left + 13, track, tw - 32, th),
                "Add title artwork    /    PSD, LYR, PNG",
                0x858294,
            );
            self.targets.push((rect(left, track, tw, th), Title))
        }
        if self.plan.seq.clips.is_empty() {
            label(
                s,
                rect(left + 13, track + th, tw - 32, th),
                "Drop footage or click to import",
                DIM,
            );
            self.targets.push((rect(left, track + th, tw, th), Import))
        }
        if self.plan.seq.bed.is_none() {
            label(
                s,
                rect(left + 13, track + 3 * th, tw - 32, th),
                "Add music or narration",
                0x819596,
            );
            self.targets
                .push((rect(left, track + 3 * th, tw, th), Music))
        }
        let mut lanes = vec![(Art, 0), (Bed, 3)];
        for i in 0..self.plan.seq.clips.len() {
            lanes.push((Cut(i), 1));
            lanes.push((Cut(i), 2))
        }
        for (target, row) in lanes {
            let Some(shot) = self.plan.seq.get(target) else {
                continue;
            };
            let at = if let Cut(i) = target {
                self.plan.seq.start(i)
            } else {
                shot.at
            };
            let l = px(at);
            let end = px(at + shot.len);
            let x = l.max(left);
            let r = end.min(left + tw);
            if r <= x {
                continue;
            }
            let rect1 = rect(x, track + th * row + 2, (r - x - 1).max(1), th - 5);
            let selected = self.sel == target;
            let (base, edge) = match row {
                0 => (0x523779, ACC),
                1 => (0x304b7a, 0x96baff),
                _ => (0x15473f, TEAL),
            };
            let hover = matches!(self.over,Some(Grab(t)|Edge(t,_)) if t==target);
            let fill = mix(
                base,
                edge,
                if hover {
                    42
                } else if selected {
                    22
                } else {
                    0
                },
            );
            s.fill(rect1, fill);
            if let Ok(a) = self.plan.find(&shot.path) {
                if row >= 2 {
                    if a.audio && !a.peaks.is_empty() {
                        let sample = |x: i32| {
                            (((shot.src as f64
                                + ((x - l) as f64 / (end - l).max(1) as f64) * shot.len as f64)
                                / a.duration as f64)
                                * a.peaks.len() as f64) as usize
                        };
                        let lo = sample(x).min(a.peaks.len() - 1);
                        let hi = sample(r).clamp(lo + 1, a.peaks.len());
                        waveform(
                            s,
                            rect1.inset(5),
                            &a.peaks[lo..hi],
                            if shot.gain == 0 { DIM } else { edge },
                        )
                    } else if rect1.w() > 78 {
                        label(s, rect1.inset(7), "No audio", 0x88a39f)
                    }
                } else {
                    let mut dx = 10;
                    if let Some(im) = &a.thumb {
                        if rect1.w() > 115 {
                            let t = rect(x + 6, rect1.t + 4, (th - 13) * 16 / 9, th - 13);
                            s.blit(im, fitted(t, im.w as i32, im.h as i32), rect1);
                            dx = t.w() + 15
                        }
                    }
                    if rect1.w() > dx + 21 {
                        s.label(
                            rect(x + dx, rect1.t, rect1.w() - dx - 7, rect1.h()),
                            shot.name(),
                            FG,
                            13,
                            550,
                            0,
                        )
                    }
                }
            }
            s.frame(rect1, if selected { FG } else { edge });
            self.targets.push((rect1, Grab(target)));
            if row != 2 && rect1.w() > 18 {
                for (start, p) in [(true, x), (false, r - 8)] {
                    if start && l < left || !start && end > left + tw {
                        continue;
                    }
                    let g = rect(p, rect1.t, 8, rect1.h());
                    self.targets.push((g, Edge(target, start)));
                    if selected || hover {
                        s.fill(rect(p + 3, rect1.t + 6, 2, rect1.h() - 12), FG)
                    }
                }
            }
        }
        let x = px(self.frame).clamp(left, left + tw);
        s.fill(rect(x, t + 5, 2, th * 4 + 25), 0xff746c);
        for j in 0..9 {
            s.fill(rect(x - 6 + j / 2, t + 2 + j, 14 - j / 2 * 2, 1), 0xff746c)
        }
    }
}
