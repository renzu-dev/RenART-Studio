use super::*;
use crate::{controls, draw::Surface};
const BG: u32 = 0x13161a;
const PANEL: u32 = 0x20242a;
const LINE: u32 = 0x343a43;
const FG: u32 = 0xf2f4f6;
const DIM: u32 = 0xaab3c1;
const GOLD: u32 = 0xffcf4a;
const AXIS: [u32; 3] = [0xff7371, 0x86df9a, 0x67b4ff];
fn label(s: &Surface, r: R, t: &str, c: u32) {
    s.label(r, t, c, 13, 500, 0)
}
fn section(s: &Surface, x: i32, y: i32, t: &str) {
    s.label(rect(x, y, 195, 26), t, DIM, 12, 650, 0)
}
fn mark(s: &Surface, x: i32, y: i32) {
    s.rounded(rect(x, y, 32, 32), GOLD, GOLD, 6);
    s.label(rect(x, y - 1, 32, 32), "3D", BG, 17, 800, 1)
}
fn hint(a: A) -> &'static str {
    match a {
        Slider(_) => {
            "Shift-drag for precision    /    Ctrl+wheel to nudge    /    Click the number to type"
        }
        Select(_) => "Double-click to rename    /    Wheel to scroll the scene",
        Tool(2..=4) | Axis(_) => {
            "Drag the selected mesh or a colored axis    /    X, Y, Z lock axes    /    Esc cancels"
        }
        Mode(true) => "Tab    /    Select a polygon to extrude, inset, push or recolor it",
        Eye(_) => "Show or hide this object in the viewport and exports",
        PreviewFrame => "Preview the export crop without selection, guides or wires",
        Texture => "Apply a PNG, JPEG, PSD or Canvas composite using the mesh UVs",
        Frame => "F    /    Frame the selected object",
        Fit => "A    /    Frame all visible objects",
        Extrude => {
            "E    /    Extend the selected face along its local normal and connect the edges"
        }
        Push => "Move shared vertices along the local face normal without adding sides",
        Inset => "I    /    Create a smaller face with a connected border",
        Export => "Ctrl+E    /    Export a model or render this camera view",
        _ => "",
    }
}
impl App {
    fn button(&mut self, s: &Surface, r: R, a: A, text: &str) {
        let active = match a {
            Tool(i) => i == self.tool,
            Mode(f) => f == self.face_mode,
            Grid => self.grid,
            Wire => self.wire,
            Ortho => self.edit.scene.camera.ortho,
            Floor => self.edit.scene.floor,
            Smooth => self.edit.obj().is_some_and(|o| o.smooth),
            Alpha => self.alpha,
            PreviewFrame => self.framed,
            Tab(i) => self.tab == i,
            _ => false,
        };
        let primary = matches!(a, Export | New);
        let hot = self.over == Some(a);
        let disabled = match a {
            Undo => self.undo.is_empty(),
            Redo => self.redo.is_empty(),
            Duplicate | Remove | Pivot | Ground | Rename | Reset => self.edit.id.is_none(),
            Extrude | Push | DropFace | PaintFace | Flip | Inset | ClearFace => {
                self.edit.face.is_none()
            }
            _ => false,
        };
        let bg = if primary {
            if hot {
                0xffdc81
            } else {
                GOLD
            }
        } else if active {
            0x51452a
        } else if hot {
            0x404751
        } else {
            0x2c3139
        };
        let c = if disabled {
            0x707a87
        } else if primary {
            BG
        } else if active {
            GOLD
        } else {
            FG
        };
        s.rounded(r, bg, if active { 0x82692f } else { bg }, 4);
        s.label(r, text, c, 13, if primary || active { 650 } else { 500 }, 1);
        if !disabled {
            self.hits.push((r, a))
        }
    }
    fn group(&mut self, s: &Surface, r: R, items: &[(A, &str)]) {
        let n = items.len() as i32;
        for (i, &(a, t)) in items.iter().enumerate() {
            let x = r.l + i as i32 * (r.w() + 4) / n;
            let end = r.l + (i as i32 + 1) * (r.w() + 4) / n;
            self.button(s, rect(x, r.t, end - x - 4, r.h()), a, t)
        }
    }
    fn welcome(&mut self, s: &mut Surface) {
        let w = (s.w - 100).min(1060);
        let x = (s.w - w) / 2;
        let y = (s.h - 508) / 2;
        let left = 320;
        let r = rect(x + left, y, w - left, 424);
        s.fill(rect(x, y, w, 508), PANEL);
        let width = (r.h() * self.cover.w as i32 / self.cover.h as i32).max(r.w());
        s.blit(
            &self.cover,
            rect(r.l + (r.w() - width) / 2, y, width, r.h()),
            r,
        );
        mark(s, x + 30, y + 33);
        s.label(rect(x + 74, y + 30, 220, 37), "RenART 3D", FG, 27, 700, 0);
        label(
            s,
            rect(x + 30, y + 88, 260, 22),
            "Model, light and render in one scene.",
            DIM,
        );
        label(
            s,
            rect(x + 30, y + 454, 260, 24),
            "RenART Suite     /     0.9.0",
            DIM,
        );
        s.label(
            rect(r.l + 24, r.b + 11, 315, 31),
            "Solstice 35",
            FG,
            19,
            650,
            0,
        );
        label(
            s,
            rect(r.l + 24, r.b + 40, 350, 25),
            "A 35 mm camera study    /    Editable scene",
            DIM,
        );
        if self.splash {
            label(
                s,
                rect(x + 30, y + 150, 266, 30),
                "Preparing the 3D workspace…",
                GOLD,
            );
            return;
        }
        self.button(s, rect(x + 30, y + 132, 260, 40), New, "New scene");
        self.button(
            s,
            rect(x + 30, y + 181, 260, 40),
            Open,
            "Open project or model",
        );
        self.button(s, rect(r.r - 176, r.b + 23, 151, 37), Demo, "Open example");
        section(s, x + 30, y + 248, "RECENT PROJECTS");
        if self.recents.is_empty() {
            label(
                s,
                rect(x + 30, y + 279, 264, 33),
                "Saved scenes will appear here.",
                DIM,
            )
        }
        for i in 0..self.recents.len().min(4) {
            self.button(
                s,
                rect(x + 30, y + 281 + i as i32 * 37, 260, 31),
                Recent(i),
                &files::name(&self.recents[i]),
            )
        }
    }
    fn outliner(&mut self, s: &Surface, w: i32) {
        let b = s.h - 29;
        let count = self.edit.scene.objects.len();
        s.fill(rect(0, 55, w, b - 55), PANEL);
        section(s, 14, 62, "ADD MESH");
        for (i, t) in SHAPES.iter().enumerate() {
            let col = (w - 28) / 2;
            self.button(
                s,
                rect(
                    12 + i as i32 % 2 * (col + 4),
                    93 + i as i32 / 2 * 32,
                    col,
                    27,
                ),
                Insert(i),
                t,
            )
        }
        self.button(
            s,
            rect(16 + (w - 28) / 2, 189, (w - 28) / 2, 27),
            Import,
            "Import…",
        );
        s.fill(rect(0, 231, w, 1), LINE);
        section(s, 14, 240, "SCENE");
        s.label(
            rect(w - 82, 240, 66, 26),
            &format!("{count}"),
            DIM,
            13,
            600,
            2,
        );
        self.rows = ((b - 354) / 27).max(1) as usize;
        self.list = rect(0, 270, w, self.rows as i32 * 27);
        self.top = self.top.min(count.saturating_sub(self.rows));
        if count == 0 {
            label(s, rect(14, 280, w - 24, 24), "No objects yet", DIM)
        }
        for (k, o) in self
            .edit
            .scene
            .objects
            .iter()
            .enumerate()
            .skip(self.top)
            .take(self.rows)
        {
            let y = 270 + (k - self.top) as i32 * 27;
            let r = rect(7, y, w - 14, 26);
            let selected = self.edit.id == Some(k);
            if selected || self.over == Some(Select(k)) {
                s.rounded(r, if selected { 0x50452f } else { LINE }, PANEL, 4)
            }
            s.rounded(rect(16, y + 8, 11, 11), o.color, 0x79818e, 3);
            label(
                s,
                rect(35, y, w - 77, 26),
                &o.name,
                if !o.visible {
                    0x7c8491
                } else if selected {
                    GOLD
                } else {
                    FG
                },
            );
            let eye = rect(w - 38, y, 27, 26);
            s.icon(
                eye,
                if o.visible { "\u{e7b3}" } else { "\u{ed1a}" },
                if self.over == Some(Eye(k)) { GOLD } else { DIM },
                14,
            );
            self.hits.extend([(r, Select(k)), (eye, Eye(k))])
        }
        if count > self.rows {
            let scale = self.list.h() as f32 / count as f32;
            s.fill(
                rect(
                    w - 4,
                    270 + (self.top as f32 * scale) as i32,
                    3,
                    (self.rows as f32 * scale) as i32,
                ),
                0x7a838f,
            )
        }
        self.group(
            s,
            rect(10, b - 74, w - 20, 28),
            &[(Duplicate, "Duplicate"), (Remove, "Delete")],
        );
        self.group(
            s,
            rect(10, b - 40, w - 20, 28),
            &[(Rename, "Rename"), (Frame, "Frame")],
        );
    }
    fn slider(&mut self, s: &Surface, x: i32, y: i32, i: usize, text: &str) {
        let w = s.w - x - 16;
        let Some(r) = self.range(i) else { return };
        let axis = if i < 9 { Some(i % 3) } else { None };
        let c = axis.map_or(GOLD, |a| AXIS[a]);
        let l = if axis.is_some() { 23 } else { 83 };
        label(
            s,
            rect(x, y, l, 27),
            text,
            if axis.is_some() { c } else { FG },
        );
        let rail = rect(x + l, y, w - l - 67, 27);
        let field = rect(x + w - 56, y + 2, 56, 23);
        let p = r.slide(rail).position();
        s.fill(rect(rail.l, y + 13, rail.w(), 2), 0x4d5663);
        s.fill(rect(rail.l, y + 13, p - rail.l, 2), c);
        controls::thumb(s, p, y + 14, c, self.over == Some(Slider(i)));
        s.rounded(field, BG, LINE, 3);
        s.label(field, &format!("{:0.2}", r.value), FG, 12, 500, 1);
        self.hits.extend([(rail, Slider(i)), (field, Value(i))])
    }
    fn colors(&mut self, s: &Surface, x: i32, y: i32, c: u32) {
        let w = s.w - x - 16;
        let r = rect(x, y, w, 36);
        s.rounded(r, c, 0x636c77, 5);
        let rgb = V::rgb(c);
        s.label(
            r,
            &format!("#{:06X}      •      Choose color", c & 0xffffff),
            if rgb.dot(V(0.3, 0.6, 0.1)) > 0.58 {
                BG
            } else {
                FG
            },
            14,
            650,
            1,
        );
        self.hits.push((r, Color));
        for (i, c) in [
            0xf3f0e7, 0x9299a2, 0x242933, 0xba6a40, 0xf45636, 0xffb517, 0x73c69c, 0x2c98c4,
            0x775cd2, 0xf08098,
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(x + i as i32 * (w + 4) / 10, y + 46, (w + 4) / 10 - 4, 23);
            s.rounded(
                r,
                c,
                if self.over == Some(Swatch(c)) {
                    FG
                } else {
                    LINE
                },
                4,
            );
            self.hits.push((r, Swatch(c)))
        }
    }
    fn inspector(&mut self, s: &Surface, l: i32) {
        let x = l + 16;
        let w = s.w - x - 16;
        s.fill(rect(l, 55, s.w - l, s.h - 84), PANEL);
        self.group(
            s,
            rect(x, 68, w, 31),
            &[
                (Tab(0), if self.face_mode { "Face" } else { "Object" }),
                (Tab(1), "Material"),
                (Tab(2), "Studio"),
            ],
        );
        if self.tab == 2 {
            section(s, x, 110, "LIGHTING");
            for (i, t) in ["Azimuth", "Elevation", "Power", "Ambient", "Exposure"]
                .iter()
                .enumerate()
            {
                self.slider(s, x, 138 + i as i32 * 29, i + 11, t)
            }
            self.group(
                s,
                rect(x, 291, w, 27),
                &[(Floor, "Floor"), (Backdrop, "Background")],
            );
            self.slider(s, x, 325, 16, "Floor Y");
            section(s, x, 362, "CAMERA");
            for (i, t) in ["Field of view", "Distance", "Yaw", "Pitch"]
                .iter()
                .enumerate()
            {
                self.slider(s, x, 391 + i as i32 * 28, [17, 18, 21, 22][i], t)
            }
            let (a, b) = SIZES[self.size];
            self.group(
                s,
                rect(x, 519, w, 30),
                &[(Size, &format!("{a} × {b}")), (Alpha, "Alpha")],
            );
            self.button(s, rect(x, 557, w, 32), PreviewFrame, "Camera frame");
            return;
        }
        let Some(o) = self.edit.obj() else {
            section(s, x, 120, "PROPERTIES");
            label(
                s,
                rect(x, 155, w, 27),
                "Select an object or add a mesh.",
                DIM,
            );
            return;
        };
        s.label(rect(x, 112, w, 32), &o.name, FG, 19, 650, 0);
        label(
            s,
            rect(x, 145, w, 21),
            &format!(
                "{} vertices    /    {} faces",
                o.mesh.points.len(),
                o.mesh.faces.len()
            ),
            DIM,
        );
        s.fill(rect(x, 181, w, 1), LINE);
        if self.tab == 1 {
            let color = if self.face_mode { self.paint } else { o.color };
            let has = o.texture.is_some();
            section(
                s,
                x,
                191,
                if self.face_mode {
                    "FACE COLOR"
                } else {
                    "BASE COLOR"
                },
            );
            self.colors(s, x, 224, color);
            if self.face_mode {
                self.group(
                    s,
                    rect(x, 308, w, 29),
                    &[(PaintFace, "Apply to face"), (ClearFace, "Inherit")],
                )
            }
            let y = if self.face_mode { 349 } else { 312 };
            section(s, x, y, "SURFACE");
            self.slider(s, x, y + 30, 9, "Metallic");
            self.slider(s, x, y + 62, 10, "Roughness");
            self.button(s, rect(x, y + 100, w, 29), Smooth, "Smooth shading");
            section(s, x, y + 144, "COLOR TEXTURE");
            if has {
                self.group(
                    s,
                    rect(x, y + 174, w, 31),
                    &[(Texture, "Replace…"), (ClearTexture, "Remove")],
                )
            } else {
                self.button(s, rect(x, y + 174, w, 31), Texture, "Load texture…")
            }
            label(
                s,
                rect(x, y + 211, w, 23),
                "PNG, JPEG, PSD or Canvas artwork",
                DIM,
            );
        } else if self.face_mode {
            section(s, x, 192, "POLYGON TOOLS");
            label(
                s,
                rect(x, 220, w, 25),
                &self.edit.face.map_or_else(
                    || "Click a face in the viewport".into(),
                    |i| format!("Face {} selected", i + 1),
                ),
                GOLD,
            );
            self.slider(s, x, 264, 19, "Depth");
            self.group(
                s,
                rect(x, 302, w, 32),
                &[(Extrude, "Extrude   E"), (Push, "Push / pull")],
            );
            self.slider(s, x, 351, 20, "Fraction");
            self.button(s, rect(x, 388, w, 32), Inset, "Inset face   I");
            self.group(
                s,
                rect(x, 436, w, 30),
                &[(Flip, "Flip normal"), (DropFace, "Delete face")],
            );
            self.colors(s, x, 486, self.paint);
            self.group(
                s,
                rect(x, 569, w, 30),
                &[(PaintFace, "Apply color"), (ClearFace, "Inherit")],
            )
        } else {
            for (j, t) in ["POSITION", "ROTATION   /   DEGREES", "SCALE"]
                .iter()
                .enumerate()
            {
                let y = 189 + j as i32 * 115;
                section(s, x, y, t);
                for (k, t) in ["X", "Y", "Z"].iter().enumerate() {
                    self.slider(s, x, y + 26 + k as i32 * 27, j * 3 + k, t)
                }
            }
            self.group(
                s,
                rect(x, 541, w, 29),
                &[(Pivot, "Center pivot"), (Ground, "To floor")],
            );
            self.button(s, rect(x, 576, w, 28), Reset, "Reset transform")
        }
    }

    fn viewport(&mut self, s: &mut Surface, l: i32, w: i32) {
        let b = s.h - 29;
        self.group(
            s,
            rect(l + 10, 64, w - 20, 29),
            &[
                (Mode(false), "Object"),
                (Mode(true), "Face"),
                (Tool(0), "Orbit"),
                (Tool(1), "Pan"),
                (Tool(2), "Move"),
                (Tool(3), "Rotate"),
                (Tool(4), "Scale"),
            ],
        );
        let area = rect(l, 103, w, b - 149);
        let (a, h) = SIZES[self.size];
        self.stage = if self.framed {
            let k = (w as f32 / a as f32).min(area.h() as f32 / h as f32);
            let (rw, rh) = ((a as f32 * k) as i32, (h as f32 * k) as i32);
            rect(area.l + (w - rw) / 2, area.t + (area.h() - rh) / 2, rw, rh)
        } else {
            area
        };
        let r = self.stage;
        if self.refresh || self.last != (r.w(), r.h()) {
            self.last = (r.w(), r.h());
            self.refresh = false;
            let draft = self.dragging() || self.draft.is_some();
            if self.last_quality != Quality::Draft || !draft {
                self.stale.store(true, std::sync::atomic::Ordering::Relaxed);
                self.stale = Arc::default();
                self.preview.reset();
            }
            let q = if draft {
                Quality::Draft
            } else {
                Quality::Studio
            };
            let k = ((if draft { 390. } else { 1120. }) / r.w().max(r.h()) as f32).min(1.);
            let v = if self.framed {
                View {
                    transparent: self.alpha,
                    ..View::default()
                }
            } else {
                View {
                    grid: self.grid,
                    wire: self.wire,
                    selected: self.edit.id,
                    face: if self.face_mode { self.edit.face } else { None },
                    transparent: false,
                }
            };
            self.last_quality = q;
            self.preview.submit(Job(
                self.edit.scene.clone(),
                (r.w() as f32 * k).max(1.) as u32,
                (r.h() as f32 * k).max(1.) as u32,
                v,
                q,
                self.stale.clone(),
            ));
        }
        self.hits.push((r, Stage));
        if let Some(img) = &self.frame {
            s.blit(img, r, r)
        }
        if self.edit.scene.objects.is_empty() {
            s.label(
                rect(r.l, r.t + r.h() / 2 - 38, r.w(), 34),
                "Empty scene",
                FG,
                22,
                650,
                1,
            );
            s.label(
                rect(r.l, r.t + r.h() / 2, r.w(), 30),
                "Add a mesh or drop an OBJ, GLB or glTF model.",
                FG,
                14,
                500,
                1,
            )
        }
        let cam = self.edit.scene.camera;
        if !self.framed {
            let [right, up, _] = cam.axes();
            let gizmo = if self.tool >= 2 && self.edit.obj().is_some_and(|o| o.visible) {
                self.edit
                    .obj()
                    .and_then(|o| cam.project(o.pos, w as f32, r.h() as f32))
                    .filter(|(x, y)| {
                        *x > 88. && *y > 88. && *x < (w - 88) as f32 && *y < (r.h() - 88) as f32
                    })
            } else {
                None
            };
            let (cx, cy, len) = if let Some((x, y)) = gizmo {
                (r.l + x as i32, r.t + y as i32, 70.)
            } else {
                (r.r - 50, r.t + 49, 28.)
            };
            for (i, a) in AXES.iter().enumerate() {
                let x = cx + (a.dot(right) * len) as i32;
                let y = cy - (a.dot(up) * len) as i32;
                s.line((cx, cy), (x, y), AXIS[i], 2);
                let b = rect(x - 9, y - 9, 19, 19);
                s.rounded(b, AXIS[i], BG, 9);
                s.label(b, ["X", "Y", "Z"][i], BG, 11, 750, 1);
                if gizmo.is_some() {
                    self.hits.push((b, Axis(i)))
                }
            }
            let t = if cam.ortho {
                "Orthographic"
            } else {
                "Perspective"
            };
            label(s, rect(l + 16, r.t + 10, 155, 27), t, FG);
        } else {
            s.frame(r, GOLD)
        }
        if w >= 655 {
            self.group(
                s,
                rect(l + 11, b - 38, 238, 29),
                &[
                    (Angle(0), "Front"),
                    (Angle(1), "Right"),
                    (Angle(2), "Top"),
                    (Angle(3), "Iso"),
                ],
            );
            self.group(
                s,
                rect(l + w - 389, b - 38, 378, 29),
                &[
                    (Grid, "Grid"),
                    (Wire, "Wire"),
                    (Ortho, "Ortho"),
                    (Fit, "Fit all"),
                    (PreviewFrame, "Camera"),
                ],
            )
        } else {
            self.group(
                s,
                rect(l + 7, b - 38, w - 14, 29),
                &[
                    (Angle(0), "Front"),
                    (Angle(1), "Right"),
                    (Angle(2), "Top"),
                    (Grid, "Grid"),
                    (Wire, "Wire"),
                    (Ortho, "Ortho"),
                    (Fit, "Fit"),
                    (PreviewFrame, "Cam"),
                ],
            )
        }
    }
    pub fn paint(&mut self, s: &mut Surface) {
        self.hits.clear();
        s.fill(rect(0, 0, s.w, s.h), BG);
        if self.home || self.splash {
            self.welcome(s);
            return;
        }
        let l = (s.w / 6).clamp(188, 244);
        let right = s.w - (s.w / 5).clamp(268, 324);
        s.fill(rect(0, 0, s.w, 53), PANEL);
        mark(s, 13, 10);
        s.label(rect(54, 0, 128, 52), "RenART 3D", FG, 17, 650, 0);
        self.group(
            s,
            rect(183, 12, 239, 29),
            &[(Home, "Home"), (New, "New"), (Open, "Open"), (Help, "Help")],
        );
        let title = format!(
            "{}{}",
            self.title,
            if self.saved != self.edit.rev {
                "   •"
            } else {
                ""
            }
        );
        s.label(rect(442, 0, s.w - 797, 52), &title, FG, 14, 600, 1);
        self.group(
            s,
            rect(s.w - 344, 12, 123, 29),
            &[(Undo, "Undo"), (Redo, "Redo")],
        );
        self.group(
            s,
            rect(s.w - 208, 12, 195, 29),
            &[(Save, "Save"), (SaveAs, "Save as"), (Export, "Export")],
        );
        self.outliner(s, l);
        self.inspector(s, right);
        self.viewport(s, l + 2, right - l - 4);
        let t = self.over.map_or("", hint);
        label(
            s,
            rect(15, s.h - 28, s.w - 307, 28),
            if t.is_empty() || self.export.is_some() {
                &self.status
            } else {
                t
            },
            DIM,
        );
        s.label(
            rect(s.w - 282, s.h - 28, 265, 28),
            &format!(
                "{} objects    /    {} triangles    /    {} × {}",
                self.edit.scene.objects.len(),
                self.edit.scene.triangle_count(),
                SIZES[self.size].0,
                SIZES[self.size].1
            ),
            DIM,
            12,
            500,
            2,
        )
    }
}
