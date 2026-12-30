use super::*;
use crate::{
    controls,
    draw::{mix, Surface},
};
const BG: u32 = 0x14171c;
const PANEL: u32 = 0x21252c;
const LINE: u32 = 0x353a43;
const FG: u32 = 0xf1f4f7;
const DIM: u32 = 0xa6afbe;
const GREEN: u32 = 0xa5e872;
const RED: u32 = 0xff6d76;
const COLORS: [u32; 8] = [
    0x63d5c0, 0xffb565, 0x7cb4ff, 0xb99bff, 0xff8ea6, 0xb7de69, 0x6ae6ff, 0xe4cc8d,
];
fn clock(n: usize) -> String {
    let ms = n / 48;
    format!("{:02}:{:02}.{:03}", ms / 60000, ms / 1000 % 60, ms % 1000)
}
fn bar(s: &Surface, r: R, vol: f32) {
    s.fill(r, 0x101316);
    let width = (r.w() as f32 * (1. + vol.log10() / 3.).clamp(0., 1.)) as i32;
    if width > 0 {
        s.shade(rect(r.l, r.t, width, r.h()), |x, _, _| {
            if x % 4 == 3 {
                0x222729
            } else if x * 100 > r.w() * 94 {
                RED
            } else if x * 100 > r.w() * 80 {
                0xffcf65
            } else {
                GREEN
            }
        })
    }
}
fn label(s: &Surface, r: R, text: &str, c: u32) {
    s.label(r, text, c, 13, 500, 0)
}
fn hint(a: A) -> &'static str {
    match a {
        Home => "Return to recent sessions",
        Play => "Space   •   Play or pause",
        First => "Home   •   Return to the start",
        Repeat => "L   •   Loop the active range or arrangement",
        Stop => "Esc   •   Stop and keep your take",
        Record => "R   •   Record the Windows default microphone onto the selected track",
        Mute(_) => "Mute this track",
        Solo(_) => "Listen to solo tracks",
        Select(_) => "Double-click to rename this track",
        Ruler => "Click to seek or drag to set a playback and export range",
        Scroll => "Drag to pan across the arrangement",
        Stage => {
            "Drag to move   /   Drag edges to trim   /   Double-click to split   /   Wheel to zoom"
        }
        Slider(_) => {
            "Shift-drag for fine control   /   Double-click to reset   /   Ctrl+wheel to nudge"
        }
        Value(10) => "Set grid tempo. This does not stretch audio.",
        Value(_) => "Click to type a value",
        Bypass => "Compare the channel with or without effects",
        Snap => "G   •   Snap to sixteenth notes. Hold Shift to override.",
        Crossfade => "Blend two overlapping clip ends on the same track",
        Normalize => "Set the selected source peak to −1 dBFS before fades",
        TrackMenu => "Rename, reset or remove the selected track",
        Undo => "Ctrl+Z   •   Undo",
        Redo => "Ctrl+Y   •   Redo",
        Split => "S   •   Split at the playhead",
        Dup => "Ctrl+D   •   Duplicate after the selection",
        _ => "",
    }
}
impl App {
    fn logo(&self, s: &Surface, r: R) {
        s.shade(r, |x, y, bg| {
            let mut sum = [0u32; 3];
            for i in 0..3 {
                for j in 0..3 {
                    let p = self.logo.scaled(
                        (x * 3 + i) as u32,
                        (y * 3 + j) as u32,
                        r.w() as u32 * 3,
                        r.h() as u32 * 3,
                    );
                    let v = mix(bg, p, p >> 24);
                    for (k, a) in sum.iter_mut().enumerate() {
                        *a += (v >> (8 * k)) & 255
                    }
                }
            }
            (sum[0] / 9) | ((sum[1] / 9) << 8) | ((sum[2] / 9) << 16)
        })
    }
    fn target(&mut self, r: R, a: A) {
        self.targets.push((r, a))
    }
    fn button(&mut self, s: &Surface, r: R, a: A, title: &str, kind: u32) {
        let enabled = (!self.recording() || matches!(a, Play | Record | Stop))
            && match a {
                Split | Dup | Delete | Crossfade | Reverse | Normalize => self.edit.item.is_some(),
                Undo => !self.undo.is_empty(),
                Record => self.job.is_none(),
                Redo => !self.redo.is_empty(),
                Export => self.job.is_none() && self.edit.s.end() > 0,
                AddTrack => self.edit.s.tracks.len() < TRACKS,
                _ => true,
            };
        let hot = self.over == Some(a) && enabled;
        let mut fg = if enabled { FG } else { 0x7c8592 };
        let mut bg = match kind {
            1 => 0x30353e,
            2 => {
                fg = 0x152218;
                GREEN
            }
            3 => {
                fg = GREEN;
                0x344634
            }
            4 => {
                fg = 0x191419;
                RED
            }
            _ => 0,
        };
        if !enabled {
            bg = 0
        }
        if hot {
            bg = if bg == 0 {
                0x424955
            } else {
                mix(bg, 0xffffff, 28)
            }
        }
        if bg != 0 {
            s.rounded(r, bg, if kind == 1 { 0x414751 } else { bg }, 8)
        }
        if let Some(glyph) = title.strip_prefix('@') {
            s.icon(r, glyph, fg, 16)
        } else {
            s.label(r, title, fg, 13, if kind == 0 { 500 } else { 600 }, 1)
        }
        if enabled {
            self.target(r, a)
        }
    }
    fn home(&mut self, s: &mut Surface) {
        let w = s.w;
        let h = s.h;
        if self.splash {
            let width = (w - 80).min(1010);
            let height = width * 33 / 64;
            let r = rect((w - width) / 2, (h - height) / 2, width, height);
            s.blit(&self.cover, r, r);
            s.shade(r, |x, _, c| {
                mix(
                    c,
                    0x060f14,
                    ((1. - x as f32 / (width as f32 * 0.68)).max(0.) * 300.) as u32,
                )
            });
            let icon = rect(r.l + 46, r.t + 48, 72, 72);
            self.logo(s, icon);
            s.label(
                rect(r.l + 48, r.t + 138, 470, 65),
                "RenART Audio",
                FG,
                46,
                650,
                0,
            );
            s.label(
                rect(r.l + 50, r.t + 203, 400, 26),
                "Multitrack recording and mixing",
                GREEN,
                18,
                500,
                0,
            );
            label(
                s,
                rect(r.l + 50, r.b - 70, 320, 22),
                "RenART Suite     /     0.10.0",
                FG,
            );
            s.frame(r, LINE);
            return;
        }
        let width = (w - 92).min(1140);
        let x = (w - width) / 2;
        let y = (h / 12).max(30);
        let logo = rect(x, y, 47, 47);
        self.logo(s, logo);
        s.label(rect(x + 62, y, 370, 46), "RenART Audio", FG, 26, 600, 0);
        self.button(
            s,
            rect(x + width - 108, y + 8, 108, 32),
            Help,
            "Shortcuts",
            1,
        );
        let base = y + 82;
        let side = (width * 38 / 100).max(322);
        s.label(rect(x, base, side, 52), "Start a session", FG, 32, 600, 0);
        label(
            s,
            rect(x, base + 57, side, 22),
            "48 kHz stereo    /    Up to 24 tracks",
            DIM,
        );
        for (i, (a, title)) in [
            (New, "New session"),
            (Open, "Open session…"),
            (Import, "Import audio…"),
        ]
        .iter()
        .enumerate()
        {
            self.button(
                s,
                rect(x, base + 104 + i as i32 * 50, side - 56, 39),
                *a,
                title,
                if i == 0 { 2 } else { 1 },
            )
        }
        let right = x + side;
        let rw = width - side;
        let hh = (h - base - 68).clamp(400, 548);
        let art = rect(right, base, rw, hh - 118);
        s.blit(&self.cover, art, art);
        s.fill(rect(right, art.b, rw, 118), PANEL);
        label(
            s,
            rect(right + 22, art.b + 14, rw - 220, 20),
            "EXAMPLE SESSION",
            GREEN,
        );
        s.label(
            rect(right + 22, art.b + 34, rw - 220, 36),
            "After Hours",
            FG,
            24,
            600,
            0,
        );
        label(
            s,
            rect(right + 22, art.b + 71, rw - 195, 24),
            "Five tracks   /   120 BPM   /   16.5 seconds",
            DIM,
        );
        self.button(
            s,
            rect(right + rw - 168, art.b + 43, 144, 36),
            Demo,
            "Open example",
            1,
        );
        s.label(
            rect(x, base + 277, side, 25),
            "Recent sessions",
            FG,
            16,
            600,
            0,
        );
        if self.recent.is_empty() {
            label(
                s,
                rect(x, base + 315, side - 28, 24),
                "Saved sessions will appear here.",
                DIM,
            )
        }
        for j in 0..self
            .recent
            .len()
            .min(((h - base - 322).max(0) / 34) as usize)
        {
            let r = rect(x, base + 311 + j as i32 * 34, side - 47, 33);
            if self.over == Some(Recent(j)) {
                s.fill(r, LINE)
            }
            label(s, r, &files::name(&self.recent[j]), FG);
            self.target(r, Recent(j))
        }
    }
    fn header(&mut self, s: &mut Surface) {
        let w = s.w;
        s.fill(rect(0, 0, w, 48), 0x1e2229);
        let logo = rect(13, 9, 30, 30);
        self.logo(s, logo);
        s.label(rect(52, 0, 118, 48), "RenART Audio", FG, 16, 600, 0);
        s.fill(rect(174, 13, 1, 22), LINE);
        for (a, x, width, t) in [
            (Home, 184, 34, "@\u{e80f}"),
            (New, 220, 48, "New"),
            (Open, 270, 56, "Open"),
            (Import, 329, 67, "Import"),
            (Undo, 407, 34, "@\u{e7a7}"),
            (Redo, 441, 34, "@\u{e7a6}"),
        ] {
            self.button(s, rect(x, 9, width, 30), a, t, 0)
        }
        let title = format!(
            "{}{}",
            self.title,
            if self.edit.rev != self.saved {
                "  •"
            } else {
                ""
            }
        );
        s.label(rect(490, 0, w - 790, 48), &title, DIM, 14, 550, 1);
        self.button(s, rect(w - 292, 9, 32, 30), Help, "@\u{e897}", 0);
        self.button(s, rect(w - 249, 9, 56, 30), Save, "Save", 1);
        self.button(s, rect(w - 188, 9, 70, 30), SaveAs, "Save as", 0);
        self.button(
            s,
            rect(w - 110, 9, 96, 30),
            Export,
            if self.job.is_some() {
                "Mixing…"
            } else if self.range.is_some() {
                "Export range"
            } else {
                "Export…"
            },
            2,
        );
        s.fill(rect(0, 49, w, 59), 0x262b33);
        for (i, (a, title, kind)) in [
            (First, "@\u{e892}", 0),
            (
                Play,
                if self.stream.is_some() {
                    "@\u{e769}"
                } else {
                    "@\u{e768}"
                },
                2,
            ),
            (Stop, "@\u{e71a}", 0),
            (Record, "", if self.recording() { 4 } else { 0 }),
            (Repeat, "@\u{e8ee}", if self.repeat { 3 } else { 0 }),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(s, rect(12 + i as i32 * 41, 61, 36, 35), a, title, kind)
        }
        let led = if self.recording() { BG } else { RED };
        s.rounded(rect(146, 71, 15, 15), led, led, 15);
        s.rounded(rect(229, 57, 150, 43), 0x121619, 0x39404a, 8);
        s.label(
            rect(229, 57, 150, 43),
            &clock(self.cursor),
            if self.recording() { RED } else { GREEN },
            24,
            600,
            1,
        );
        self.button(
            s,
            rect(397, 63, 84, 30),
            Value(10),
            &format!("{} BPM", self.edit.s.bpm),
            1,
        );
        self.button(
            s,
            rect(489, 63, 66, 30),
            Snap,
            "Snap",
            if self.snap { 3 } else { 1 },
        );
        s.fill(rect(572, 65, 1, 25), 0x464c55);
        self.button(s, rect(587, 63, 32, 30), Zoom(-1), "@\u{e738}", 0);
        self.button(s, rect(623, 63, 44, 30), Fit, "Fit", 1);
        self.button(s, rect(670, 63, 32, 30), Zoom(1), "@\u{e710}", 0);
        let x = (w - 310).max(730);
        let width = w - x - 28;
        for j in 0..2 {
            label(
                s,
                rect(x - 16, 66 + j * 13, 16, 12),
                ["L", "R"][j as usize],
                DIM,
            );
            bar(
                s,
                rect(x, 68 + j * 13, width, 8),
                self.levels.output[j as usize],
            );
        }
        if x > 855 {
            let live = self.recording();
            s.label(
                rect(x - 164, 62, 130, 32),
                if live {
                    "●  RECORDING"
                } else {
                    "Master output"
                },
                if live { RED } else { DIM },
                13,
                600,
                2,
            )
        }
    }
    fn mixer(&mut self, s: &Surface) {
        let x = self.stage.r + 1;
        let w = s.w - x;
        let height = s.h - 136;
        let left = x + 17;
        let width = w - 34;
        s.fill(rect(x, 109, w, height), PANEL);
        let col = COLORS[self.edit.row % COLORS.len()];
        s.rounded(rect(left, 128, 9, 9), col, col, 9);
        s.label(
            rect(left + 17, 112, width - 58, 39),
            &self.edit.track().name,
            FG,
            17,
            600,
            0,
        );
        self.button(s, rect(x + w - 50, 118, 36, 26), TrackMenu, "@\u{e712}", 0);
        let step = ((height - 166) / 10).clamp(33, 56);
        let mut y = 154;
        for i in 0..10 {
            if i == 2 || i == 6 || i == 9 {
                s.fill(rect(x, y + 2, w, 1), LINE);
                let text = match i {
                    2 => "TRACK EFFECTS",
                    6 => "CLIP",
                    _ => "MASTER",
                };
                s.label(rect(left, y + 5, 115, 30), text, DIM, 11, 700, 0);
                if i == 2 {
                    self.button(
                        s,
                        rect(x + w - 95, y + 7, 81, 24),
                        Bypass,
                        if self.edit.track().bypass {
                            "Bypassed"
                        } else {
                            "FX on"
                        },
                        if self.edit.track().bypass { 1 } else { 3 },
                    )
                }
                if i == 6 {
                    if let Some(c) = self.edit.clip() {
                        s.label(
                            rect(left + 50, y + 4, width - 50, 30),
                            &c.source.name,
                            col,
                            12,
                            600,
                            2,
                        )
                    }
                }
                y += 36;
            }
            let Some((val, min, max)) = self.control(i) else {
                if i == 6 {
                    label(
                        s,
                        rect(left, y + 4, width, 32),
                        "Select a clip to edit its fades.",
                        DIM,
                    )
                }
                y += step;
                continue;
            };
            let name = [
                "Volume",
                "Pan",
                "Low shelf",
                "High shelf",
                "Compressor",
                "Echo",
                "Clip gain",
                "Fade in",
                "Fade out",
                "Volume",
            ][i];
            let value = match i {
                1 if val == 0 => "Center".into(),
                1 => format!("{} {}", if val < 0 { "L" } else { "R" }, val.abs()),
                4 | 5 => format!("{val}%"),
                7 | 8 => format!("{val} ms"),
                _ => format!("{:+.1} dB", val as f32 / 10.),
            };
            let r = rect(x + w - 91, y, 80, 22);
            let active = self.over == Some(Value(i));
            if active {
                s.fill(r, LINE)
            }
            s.label(
                rect(left, y, width - 78, 21),
                name,
                if self.edit.track().bypass && (2..6).contains(&i) {
                    DIM
                } else {
                    FG
                },
                13,
                500,
                0,
            );
            s.label(r, &value, if active { GREEN } else { DIM }, 13, 500, 2);
            self.target(r, Value(i));
            let track = rect(left + 1, y + 20, width - 2, (step - 20).min(24));
            self.sliders[i] = track;
            let mid = track.t + track.h() / 2;
            let thumb = Slide::new(track, val, min, max).position();
            let base = Slide::new(track, 0, min, max).position();
            let c = if i == 9 { GREEN } else { col };
            s.fill(rect(track.l, mid - 2, track.w(), 4), 0x101317);
            s.fill(rect(base.min(thumb), mid - 2, (thumb - base).abs(), 4), c);
            if min < 0 {
                s.fill(rect(base, mid - 4, 1, 8), DIM)
            }
            controls::thumb(s, thumb, mid, c, self.over == Some(Slider(i)));
            self.target(
                rect(track.l - 5, track.t, track.w() + 10, track.h()),
                Slider(i),
            );
            y += step;
        }
    }

    fn draw_clip(&self, s: &Surface, i: usize, j: usize, y: i32, c: u32, muted: bool) {
        let clip = &self.edit.s.tracks[i].clips[j];
        let left = self.px(clip.start);
        let right = self.px(clip.end()).max(left + 3);
        let a = left.max(self.stage.l);
        let b = right.min(self.stage.r);
        if a >= b {
            return;
        }
        let selected = i == self.edit.row && self.edit.item == Some(j);
        let r = rect(a, y + 6, (b - a - 1).max(1), self.lane - 12);
        let bg = mix(0x171c22, c, if selected { 82 } else { 43 });
        let tint = mix(0x1d2128, c, if selected { 238 } else { 101 });
        s.fill(r, bg);
        if r.w() < 6 {
            s.fill(r, c);
            return;
        }
        let header = rect(r.l, r.t, r.w(), 20);
        s.fill(header, tint);
        if r.w() > 38 {
            let name = if clip.reverse {
                format!("←  {}", clip.source.name)
            } else {
                clip.source.name.clone()
            };
            s.label(
                rect(a + 8, r.t, r.w() - 16, 20),
                &name,
                if selected { 0x15151c } else { FG },
                12,
                600,
                0,
            )
        }
        let area = rect(r.l + 2, r.t + 22, r.w() - 4, r.h() - 25);
        let mid = area.t + area.h() / 2;
        s.fill(rect(area.l, mid, area.w(), 1), mix(bg, c, 130));
        let amp = db(clip.gain);
        let mut wave = Vec::with_capacity(area.w() as usize);
        for x in area.l..area.r {
            let l = self.time(x).saturating_sub(clip.start).min(clip.len - 1);
            let end = self
                .time(x + 1)
                .saturating_sub(clip.start)
                .clamp(l + 1, clip.len);
            let env = clip.envelope(l);
            let height = clip.peak(l, end) * env * amp;
            wave.push((height.min(1.) * area.h() as f32 * 0.5, env));
        }
        s.shade(area, |u, v, old| {
            let (h, f) = wave[u as usize];
            let d = (v - area.h() / 2).abs() as f32;
            let a = ((h + 0.7 - d).clamp(0., 1.) * 255.) as u32;
            let body = mix(old, c, a);
            if f < 0.995 && (v as f32 - (1. - f) * (area.h() - 1) as f32).abs() < 1. {
                return if muted { DIM } else { FG };
            }
            body
        });
        s.frame(r, if selected { 0xf5f1ff } else { mix(bg, c, 146) });
        if selected && r.w() > 24 {
            for x in [r.l + 3, r.r - 5] {
                s.fill(rect(x, mid - 8, 2, 16), FG)
            }
        }
    }
    fn arrange(&mut self, s: &Surface) {
        let w = s.w;
        let h = s.h;
        let compact = w < 1150;
        let head = if compact { 165 } else { 197 };
        let strip = if compact { 225 } else { 265 };
        self.stage = rect(head, 149, w - head - strip - 1, (h - 149 - 98).max(85));
        let stage = self.stage;
        self.lane = (stage.h() / 5).clamp(78, 132);
        let rows = self.visible();
        self.top = self.top.min(self.edit.s.tracks.len().saturating_sub(rows));
        s.fill(rect(0, 109, stage.r, 39), 0x1d2127);
        self.button(s, rect(11, 115, 106, 27), AddTrack, "+   Add track", 1);
        s.label(
            rect(head - 46, 115, 35, 28),
            &format!("{:02}", self.edit.s.tracks.len()),
            DIM,
            13,
            600,
            2,
        );
        self.target(rect(head, 109, stage.w(), 40), Ruler);
        self.target(stage, Stage);
        for (row, i) in (self.top..self.edit.s.tracks.len()).take(rows).enumerate() {
            let y = stage.t + (row as i32) * self.lane;
            let selected = self.edit.row == i;
            let col = COLORS[i % COLORS.len()];
            let bg = if selected { 0x30363f } else { PANEL };
            let header = rect(0, y, head - 1, self.lane - 1);
            s.fill(header, bg);
            self.target(header, Select(i));
            s.fill(
                rect(head, y, stage.w(), self.lane - 1),
                if selected {
                    0x232931
                } else if row.is_multiple_of(2) {
                    0x1b1f25
                } else {
                    0x191d22
                },
            );
            s.fill(rect(0, y, 4, self.lane - 1), col);
            let t = &self.edit.s.tracks[i];
            let mute = t.mute;
            let solo = t.solo;
            let gain = t.gain;
            s.label(
                rect(13, y + 7, 22, 22),
                &format!("{:02}", i + 1),
                col,
                12,
                650,
                0,
            );
            s.label(rect(40, y + 7, head - 47, 22), &t.name, FG, 14, 600, 0);
            self.button(
                s,
                rect(14, y + 34, 29, 24),
                Mute(i),
                "M",
                if mute { 4 } else { 1 },
            );
            self.button(
                s,
                rect(48, y + 34, 29, 24),
                Solo(i),
                "S",
                if solo { 2 } else { 1 },
            );
            s.label(
                rect(79, y + 34, head - 92, 24),
                &format!("{:+.1} dB", gain as f32 / 10.),
                DIM,
                12,
                500,
                2,
            );
            bar(
                s,
                rect(15, y + self.lane - 14, head - 31, 5),
                self.levels.tracks[i],
            )
        }
        let grid = if self.snap {
            RATE * 60 / self.edit.s.bpm as usize / 4
        } else {
            0
        };
        let step = if grid > 0 {
            let mut g = grid;
            while g * (stage.w() as usize) < self.span * 15 {
                g *= 2
            }
            g
        } else {
            [
                48, 96, 240, 480, 960, 2400, 4800, 9600, 12000, 24000, 48000, 96000, 240000,
                480000, 720000, 1440000, 2880000, 5760000, 14400000, 28800000,
            ]
            .into_iter()
            .find(|n| n * stage.w() as usize >= self.span * 22)
            .unwrap_or(RATE * 600)
        };
        let skip = if step * stage.w() as usize >= self.span * 70 {
            1
        } else if step * stage.w() as usize >= self.span * 35 {
            2
        } else {
            4
        };
        for n in self.view.div_ceil(step)..=(self.view + self.span) / step {
            let frame = n * step;
            let x = self.px(frame);
            let major = n.is_multiple_of(skip);
            if x >= stage.r {
                continue;
            }
            s.fill(
                rect(x, stage.t - 7, 1, stage.h() + 7),
                if major { 0x373d46 } else { 0x292e36 },
            );
            if major && x + 49 < stage.r {
                let value = if (step * skip).is_multiple_of(RATE) {
                    format!("{:02}:{:02}", frame / RATE / 60, frame / RATE % 60)
                } else {
                    format!("{:.3}", frame as f64 / RATE as f64)
                };
                s.label(
                    rect(x + 5, 113, 63.min(stage.r - x - 5), 24),
                    &value,
                    DIM,
                    12,
                    500,
                    0,
                )
            }
        }
        let solo = self.edit.s.tracks.iter().any(|t| t.solo);
        for (row, i) in (self.top..self.edit.s.tracks.len()).take(rows).enumerate() {
            let t = &self.edit.s.tracks[i];
            let muted = t.mute || solo && !t.solo;
            let c = if muted {
                0x64717f
            } else {
                COLORS[i % COLORS.len()]
            };
            let y = stage.t + row as i32 * self.lane;
            if t.clips.is_empty() && !self.recording() {
                label(
                    s,
                    rect(head + 23, y, stage.w() - 36, self.lane),
                    "Select this track, then import media or press R to record",
                    DIM,
                )
            }
            for j in 0..t.clips.len() {
                self.draw_clip(s, i, j, y, c, muted)
            }
            if self.recording() && i == self.edit.row {
                let a = self.px(self.origin).max(head);
                let b = self.px(self.cursor).min(stage.r);
                if b > a {
                    s.fill(rect(a, y + 6, b - a, self.lane - 12), 0x873846)
                }
            }
        }
        if self.edit.s.tracks.len() > rows {
            let count = self.edit.s.tracks.len() as i32;
            s.fill(
                rect(
                    head - 5,
                    stage.t + stage.h() * self.top as i32 / count,
                    4,
                    stage.h() * rows as i32 / count,
                ),
                DIM,
            );
        }
        if let Some((a, b)) = self.range {
            let l = self.px(a).clamp(head, stage.r);
            let r = self.px(b).clamp(head, stage.r);
            if r > l {
                s.shade(rect(l, 110, r - l, stage.b - 110), |_, y, bg| {
                    mix(bg, GREEN, if y < 39 { 52 } else { 25 })
                });
                s.fill(rect(l, 110, r - l, 3), GREEN);
                s.fill(rect(r - 1, 114, 1, stage.b - 114), GREEN);
            }
        }
        let x = self.px(self.cursor);
        if x >= head && x < stage.r {
            let color = if self.recording() { RED } else { GREEN };
            s.fill(rect(x, 139, 1, stage.b - 139), color);
            for k in 0..7 {
                s.fill(rect(x - 6 + k, 138 + k, 13 - 2 * k, 1), color)
            }
        }
        let y = stage.b;
        s.fill(rect(0, y, stage.r, 26), 0x1d2127);
        label(
            s,
            rect(14, y, head - 17, 26),
            &format!("End     {}", clock(self.edit.s.duration())),
            DIM,
        );
        let r = rect(head, y + 5, stage.w(), 16);
        s.rounded(r, BG, BG, 6);
        let full = self.full();
        let left = (self.view * stage.w() as usize / full) as i32;
        let len = (self.span * stage.w() as usize / full) as i32;
        s.rounded(
            rect(
                head + left.min(stage.w() - 8),
                r.t + 2,
                len.max(8).min(stage.w()),
                12,
            ),
            0x525a66,
            0x606a77,
            6,
        );
        self.target(r, Scroll);
        s.fill(rect(0, h - 71, stage.r, 44), PANEL);
        let mut x = 12;
        for (a, name, width) in [
            (Split, "Split", 58),
            (Dup, "Duplicate", 85),
            (Delete, "Delete", 65),
            (Crossfade, "Crossfade", 92),
            (Reverse, "Reverse", 78),
            (Normalize, "Normalize", 88),
        ] {
            self.button(
                s,
                rect(x, h - 63, width, 28),
                a,
                name,
                if a == Split { 1 } else { 0 },
            );
            x += width + 3;
        }
        if let Some((a, b)) = self.range {
            s.label(
                rect(x + 8, h - 64, stage.r - x - 24, 30),
                &format!("Range   {}    –    {}", clock(a), clock(b)),
                GREEN,
                13,
                600,
                2,
            )
        } else if let Some(c) = self.edit.clip() {
            s.label(
                rect(x + 8, h - 64, stage.r - x - 24, 30),
                &format!(
                    "Start  {}      /      Length  {}",
                    clock(c.start),
                    clock(c.len)
                ),
                DIM,
                12,
                500,
                2,
            );
        }
    }
    pub fn paint(&mut self, s: &mut Surface) {
        self.targets.clear();
        s.fill(rect(0, 0, s.w, s.h), BG);
        if self.home || self.splash {
            self.home(s);
            return;
        }
        self.header(s);
        self.arrange(s);
        self.mixer(s);
        let h = self.over.map(hint).unwrap_or("");
        let msg = if self.recording() {
            "Recording from the default microphone    /    Space to stop and keep the take"
        } else if !self.status.is_empty() {
            &self.status
        } else if !h.is_empty() {
            h
        } else {
            "Space   Play / pause       S   Split       R   Record       F   Fit       F1   Shortcuts"
        };
        label(
            s,
            rect(14, s.h - 26, s.w - 225, 26),
            msg,
            if self.recording() { RED } else { DIM },
        );
        s.label(
            rect(s.w - 216, s.h - 26, 202, 26),
            "48 kHz    /    16-bit    /    Stereo",
            DIM,
            12,
            500,
            2,
        );
    }
}
