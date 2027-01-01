#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(any(windows, target_os = "linux")))]
fn main() {
    eprintln!("RenART Launcher currently requires Windows or Linux.")
}
#[cfg(any(windows, target_os = "linux"))]
#[path = "video/art.rs"]
mod art;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod draw;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod io;
#[cfg(any(windows, target_os = "linux"))]
#[path = "animation/art.rs"]
mod orbit;
#[cfg(any(windows, target_os = "linux"))]
#[path = "vector/art.rs"]
mod peaks;
#[cfg(any(windows, target_os = "linux"))]
#[path = "vector/render.rs"]
mod render;
#[cfg(any(windows, target_os = "linux"))]
#[path = "audio/art.rs"]
mod sound;
#[cfg(any(windows, target_os = "linux"))]
mod win;
#[cfg(any(windows, target_os = "linux"))]
fn main() {
    if let Err(e) = app::run() {
        app::error(0, &e)
    }
}
#[cfg(any(windows, target_os = "linux"))]
mod app {
    use crate::{
        draw::{mix, Surface},
        io,
        win::*,
    };
    use renart_core::{Image, Result};
    use std::{
        mem::zeroed,
        path::{Path, PathBuf},
        process::Command,
        ptr::null,
    };
    const FG: u32 = 0xf4f5f7;
    const SUB: u32 = 0xabb1bd;
    struct App {
        name: &'static str,
        kind: &'static str,
        summary: &'static str,
        icon: &'static [u8],
        accent: u32,
        binary: Option<&'static str>,
    }
    macro_rules! app {
        ($name:literal,$kind:literal,$summary:literal,$color:expr,$bin:expr) => {
            App {
                name: $name,
                kind: $kind,
                summary: $summary,
                icon: include_bytes!(concat!("../../icons/", $name, ".png")),
                accent: $color,
                binary: $bin,
            }
        };
    }
    const APPS: [App; 8] = [
        app!(
            "Canvas",
            "Image editing",
            "Layered graphics, thumbnails and digital painting.",
            0x559aff,
            Some("RenART-Canvas.exe")
        ),
        app!(
            "Photo",
            "Photography",
            "Develop photographs and apply adjustments in batches.",
            0x3ed7bd,
            Some("RenART-Photo.exe")
        ),
        app!(
            "Video",
            "Video editing",
            "Cut, arrange and finish video on a timeline.",
            0xb484ff,
            Some("RenART-Video.exe")
        ),
        app!(
            "Animation",
            "Motion design",
            "Animate layered artwork with timing and keyframes.",
            0xffaf41,
            Some("RenART-Animation.exe")
        ),
        app!(
            "Vector",
            "Vector design",
            "Create scalable illustrations, paths and lettering.",
            0xff6fb1,
            Some("RenART-Vector.exe")
        ),
        app!(
            "Audio",
            "Audio production",
            "Record, edit and mix multitrack sound.",
            0x96df62,
            Some("RenART-Audio.exe")
        ),
        app!(
            "3D",
            "3D modeling",
            "Model, light and render three-dimensional scenes.",
            0xffcf4a,
            Some("RenART-3D.exe")
        ),
        app!(
            "Layout",
            "Page design",
            "Compose typography and images for print and digital pages.",
            0xff7673,
            Some("RenART-Layout.exe")
        ),
    ];
    fn resolve(base: &Path, i: usize) -> Option<PathBuf> {
        let app = APPS.get(i)?;
        #[cfg(windows)]
        let name = app.binary?;
        #[cfg(target_os = "linux")]
        let binary = format!("renart-{}", app.name.to_ascii_lowercase());
        #[cfg(target_os = "linux")]
        let name = binary.as_str();
        [
            base.join("Apps").join(app.name).join(name),
            base.join(name),
            base.join(name.to_lowercase()),
        ]
        .into_iter()
        .find(|p| p.is_file())
    }
    fn open(i: usize, project: Option<&Path>) -> Result<()> {
        let path = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe = resolve(path.parent().ok_or("Invalid program directory")?, i).ok_or(
            "The application is missing. Extract the complete RenART Suite ZIP, including the Apps folder.",
        )?;
        let mut command = Command::new(exe);
        if let Some(file) = project {
            command.arg(file);
        }
        command
            .spawn()
            .map_err(|e| format!("Could not start the application. {e}"))?;
        Ok(())
    }
    pub fn error(h: H, e: &str) {
        unsafe {
            MessageBoxW(h, wide(e).as_ptr(), wide("RenART Suite").as_ptr(), 0x30);
        }
    }
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Action {
        App(usize),
        Start,
        File,
    }
    struct Launcher {
        selected: usize,
        over: Option<Action>,
        targets: Vec<(R, Action)>,
        icons: Vec<Image>,
        art: Image,
        surf: Image,
        shutter: Image,
        orbit: Image,
        peaks: Image,
        sound: Image,
        studio: Image,
        layout: Image,
    }
    fn icon(s: &Surface, img: &Image, x: i32, y: i32, size: i32) {
        s.shade(rect(x, y, size, size), |u, v, bg| {
            let samples = if size < 100 { 4 } else { 1 };
            let mut sum = [0u32; 3];
            for j in 0..samples {
                for i in 0..samples {
                    let c = img.scaled(
                        (u * samples + i) as u32,
                        (v * samples + j) as u32,
                        (size * samples) as u32,
                        (size * samples) as u32,
                    );
                    let c = mix(bg, c, c >> 24);
                    for (k, total) in sum.iter_mut().enumerate() {
                        *total += (c >> (8 * k)) & 255
                    }
                }
            }
            let [b, g, r] = sum.map(|v| v / (samples * samples) as u32);
            r << 16 | g << 8 | b
        });
    }
    impl Launcher {
        fn new() -> Result<Self> {
            Ok(Self {
                selected: 0,
                over: None,
                targets: vec![],
                icons: APPS
                    .iter()
                    .map(|a| io::memory_image(a.icon))
                    .collect::<Result<_>>()?,
                art: io::splash()?,
                shutter: crate::art::shutter()?,
                orbit: crate::orbit::eclipse()?,
                peaks: crate::peaks::cover()?,
                sound: crate::sound::cover()?,
                layout: io::memory_image(include_bytes!("../assets/tideline.png"))?,
                studio: io::memory_image(include_bytes!("../assets/solstice.png"))?,
                surf: io::memory_image(include_bytes!("../assets/surf.jpg"))?,
            })
        }
        fn hit(&self, x: i32, y: i32) -> Option<Action> {
            self.targets
                .iter()
                .find(|(r, _)| r.has(x, y))
                .map(|(_, a)| *a)
        }
        fn activate(&mut self, h: H, button: Action) -> Result<()> {
            match button {
                Action::App(i) => {
                    self.selected = i;
                    if APPS[i].binary.is_some() {
                        open(i, None)?
                    }
                }
                Action::Start => {
                    if APPS[self.selected].binary.is_some() {
                        open(self.selected, None)?
                    } else {
                        self.selected = 0
                    }
                }
                Action::File => {
                    let index = self.selected;
                    if let Some(path) = io::choose(
                        h,
                        false,
                        [
                            "lyr", "photo", "video", "ranim", "vector", "audio", "scene", "layout",
                        ][index],
                    ) {
                        open(index, Some(&path))?
                    }
                }
            }
            Ok(())
        }
        fn button(&mut self, s: &Surface, r: R, a: Action, title: &str, primary: bool) {
            let c = match (primary, self.over == Some(a)) {
                (true, true) if self.selected == 7 => 0xca5052,
                (true, false) if self.selected == 7 => 0xaa3e44,
                (true, true) if self.selected == 6 => 0xbc7815,
                (true, false) if self.selected == 6 => 0x975804,
                (true, true) if self.selected == 5 => 0x42823a,
                (true, false) if self.selected == 5 => 0x356831,
                (true, true) if self.selected == 4 => 0xbf3b79,
                (true, false) if self.selected == 4 => 0xa42d66,
                (true, true) if self.selected == 3 => 0xbc6324,
                (true, false) if self.selected == 3 => 0x9d4e15,
                (true, true) if self.selected == 2 => 0x9653ed,
                (true, false) if self.selected == 2 => 0x7738cc,
                (true, true) if self.selected == 1 => 0x128878,
                (true, false) if self.selected == 1 => 0x087568,
                (true, true) => 0x4488ec,
                (true, false) => 0x276dd9,
                (false, true) => 0x363c47,
                _ => 0x20242c,
            };
            s.rounded(r, c, if primary { c } else { 0x414752 }, 12);
            s.label(r, title, FG, 15, 550, 1);
            self.targets.push((r, a))
        }
        fn paint(&mut self, s: &Surface) {
            self.targets.clear();
            let (w, h) = (s.w, s.h);
            let compact = h < 675;
            let width = (w - 72).clamp(704, 1160);
            let x = (w - width) / 2;
            let header = if compact { 54 } else { 68 };
            s.fill(rect(0, 0, w, h), 0x15171b);
            s.fill(rect(0, 0, w, header), 0x1b1e23);
            s.fill(rect(0, header - 1, w, 1), 0x2c3036);
            unsafe {
                let ico = LoadImageW(GetModuleHandleW(null()), 101 as P, 1, 40, 40, 0x8000);
                DrawIconEx(s.dc, x, (header - 36) / 2, ico, 36, 36, 0, 0, 3);
            }
            s.label(rect(x + 49, 0, 180, header), "RenART Suite", FG, 20, 600, 0);
            s.label(
                rect(x + width - 240, 0, 240, header),
                "Windows x64      /      0.10.0",
                SUB,
                13,
                450,
                2,
            );
            let y = header + if compact { 15 } else { 23 };
            let banner = (h * 37 / 100).clamp(195, 340);
            let hero = rect(x, y, width, banner);
            let a = &APPS[self.selected];
            let c = a.accent;
            s.rounded(hero, 0x0a0d12, 0x343a43, 24);
            {
                let art = if self.selected == 0 {
                    &self.art
                } else if self.selected == 7 {
                    &self.layout
                } else if self.selected == 6 {
                    &self.studio
                } else if self.selected == 5 {
                    &self.sound
                } else if self.selected == 4 {
                    &self.peaks
                } else if self.selected == 3 {
                    &self.orbit
                } else if self.selected == 2 {
                    &self.shutter
                } else {
                    &self.surf
                };
                let art_w = (width * 76 / 100).min(banner * 33 / 10).max(banner * 3 / 2);
                let art_h = (art_w as f32 * art.h as f32 / art.w as f32) as i32;
                let offset = (art_h - banner) * 47 / 100;
                s.shade(
                    rect(hero.r - art_w - 1, y + 1, art_w, banner - 2),
                    |i, j, bg| {
                        let d = (i - art_w + 12).max(0).pow(2)
                            + (11 - j.min(banner - 3 - j)).max(0).pow(2);
                        if d >= 121 {
                            return bg;
                        }
                        let sample = art.scaled(
                            i as u32,
                            (j + offset).max(0).min(art_h - 1) as u32,
                            art_w as u32,
                            art_h as u32,
                        );
                        let amount = ((i as f32 / art_w as f32 - 0.07) * 3.15).clamp(0., 1.);
                        mix(bg, sample, (amount * 255.) as u32)
                    },
                );
            }
            let left = x + width / 27;
            let start = y + banner / 2 - if compact { 79 } else { 93 };
            let launch = a.binary.is_some();
            let d = if compact { 46 } else { 57 };
            s.label(
                rect(left, start, 360, 20),
                if launch {
                    "AVAILABLE NOW"
                } else {
                    "PLANNED APPLICATION"
                },
                c,
                12,
                650,
                0,
            );
            s.label(
                rect(left - 2, start + 24, 405, d),
                a.name,
                FG,
                if compact { 39 } else { 47 },
                600,
                0,
            );
            s.label(
                rect(left, start + 28 + d, width * 61 / 100, 25),
                a.summary,
                0xc4c9d1,
                15,
                450,
                0,
            );
            let by = start + if compact { 121 } else { 144 };
            self.button(
                s,
                rect(left, by, 149, 39),
                Action::Start,
                if launch {
                    if self.selected == 7 {
                        "Launch Layout"
                    } else if self.selected == 6 {
                        "Launch 3D"
                    } else if self.selected == 5 {
                        "Launch Audio"
                    } else if self.selected == 4 {
                        "Launch Vector"
                    } else if self.selected == 3 {
                        "Launch Animation"
                    } else if self.selected == 2 {
                        "Launch Video"
                    } else if self.selected == 1 {
                        "Launch Photo"
                    } else {
                        "Launch Canvas"
                    }
                } else {
                    "Back to Canvas"
                },
                launch,
            );
            if launch {
                self.button(
                    s,
                    rect(left + 161, by, 132, 39),
                    Action::File,
                    "Open file...",
                    false,
                )
            }
            let heading = if compact { 49 } else { 67 };
            let top = hero.b + heading;
            s.label(
                rect(x, hero.b, 300, heading),
                "Applications",
                FG,
                21,
                600,
                0,
            );
            s.label(
                rect(x + width - 235, hero.b, 235, heading),
                "8 applications available",
                SUB,
                13,
                450,
                2,
            );
            let gap = if compact { 10 } else { 14 };
            let footer = if compact { 43 } else { 58 };
            let row = ((h - top - footer - gap) / 2).min(164);
            let cell = (width - 3 * gap) / 4;
            for (i, app) in APPS.iter().enumerate() {
                let u = x + i as i32 % 4 * (cell + gap);
                let v = top + i as i32 / 4 * (row + gap);
                let r = rect(u, v, cell, row);
                let a = Action::App(i);
                let selected = i == self.selected;
                let hover = self.over == Some(a);
                let bg = if selected {
                    mix(0x20242b, app.accent, 22)
                } else if hover {
                    0x2b2e36
                } else {
                    0x202329
                };
                let edge = if selected {
                    app.accent
                } else if hover {
                    0x59616e
                } else {
                    0x34383f
                };
                s.rounded(r, bg, edge, 18);
                let pad = if cell >= 210 { 18 } else { 12 };
                let n = if row >= 108 && cell >= 210 { 48 } else { 38 };
                let cy = v + (row - 24) / 2;
                icon(s, &self.icons[i], u + pad, cy - n / 2, n);
                let tx = u + pad + n + if cell >= 210 { 13 } else { 9 };
                s.label(
                    rect(tx, cy - 24, r.r - tx - 6, 26),
                    app.name,
                    FG,
                    if cell >= 205 { 18 } else { 16 },
                    600,
                    0,
                );
                s.label(
                    rect(tx, cy + 2, r.r - tx - 4, 22),
                    app.kind,
                    SUB,
                    if cell >= 205 { 14 } else { 12 },
                    400,
                    0,
                );
                let py = r.b - if row >= 106 { 32 } else { 25 };
                let ready = app.binary.is_some();
                let dot = if ready { 0x65d5a0 } else { 0x737a85 };
                s.rounded(rect(u + pad + 3, py + 6, 7, 7), dot, dot, 7);
                s.label(
                    rect(u + pad + 18, py - 1, cell - 45, 21),
                    if ready { "Ready to launch" } else { "Planned" },
                    if ready { 0x8cddb3 } else { 0x9ea5ae },
                    12,
                    450,
                    0,
                );
                self.targets.push((r, a))
            }
            s.label(
                rect(x, h - footer, width, footer),
                "Arrow keys to select       Enter to launch       Ctrl+O to open a file",
                0x939aa5,
                13,
                400,
                0,
            );
        }
    }

    unsafe extern "system" fn wnd(hwnd: H, msg: u32, wp: usize, lp: H) -> H {
        match msg {
            0x24 => {
                let limits = lp as *mut Pt;
                (*limits.add(3)).x = 838;
                (*limits.add(3)).y = 615;
                0
            }
            0x14 => 1,
            2 => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
    pub fn run() -> Result<()> {
        let _codecs = io::Codecs::start()?;
        let mut launcher = Launcher::new()?;
        unsafe {
            SetProcessDPIAware();
            let instance = GetModuleHandleW(null());
            let name = wide("RenARTLauncher");
            let class = Class {
                style: 3,
                proc: wnd,
                extra: 0,
                win_extra: 0,
                instance,
                icon: LoadIconW(instance, 101 as P),
                cursor: LoadCursorW(0, 32512 as P),
                brush: 0,
                menu: null(),
                name: name.as_ptr(),
            };
            if RegisterClassW(&class) == 0 {
                return Err("Failed to register launcher window.".into());
            }
            let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
            let w = (sw - 76).clamp(838, 1120);
            let h = (sh - 97).clamp(615, 827);
            let hwnd = CreateWindowExW(
                0,
                name.as_ptr(),
                wide("RenART Launcher").as_ptr(),
                0x10cf0000,
                (sw - w) / 2,
                ((sh - h) / 2 - 18).max(0),
                w,
                h,
                0,
                0,
                instance,
                0,
            );
            if hwnd == 0 {
                return Err("Could not open the launcher.".into());
            }
            SendMessageW(
                hwnd,
                0x80,
                0,
                LoadImageW(instance, 101 as P, 1, 16, 16, 0x8000),
            );
            InvalidateRect(hwnd, null(), 0);
            let mut buffer: Option<Surface> = None;
            let mut m: Msg = zeroed();
            while GetMessageW(&mut m, 0, 0, 0) > 0 {
                let hit = launcher.hit(m.lp as i16 as i32, (m.lp >> 16) as i16 as i32);
                let action = match m.msg {
                    15 => {
                        let mut p: Paint = zeroed();
                        let dc = BeginPaint(hwnd, &mut p);
                        let mut r = R::default();
                        GetClientRect(hwnd, &mut r);
                        if r.w() > 0 && r.h() > 0 {
                            if buffer.as_ref().is_none_or(|s| s.w != r.w() || s.h != r.h()) {
                                buffer = Some(Surface::new(r.w(), r.h())?)
                            }
                            if let Some(s) = &buffer {
                                launcher.paint(s);
                                s.copy_to(dc)
                            }
                        }
                        EndPaint(hwnd, &p);
                        continue;
                    }
                    0x200 => {
                        SetCursor(LoadCursorW(
                            0,
                            if hit.is_some() { 32649 } else { 32512 } as P,
                        ));
                        if launcher.over == hit {
                            continue;
                        }
                        launcher.over = hit;
                        None
                    }
                    0x201 => hit,
                    0x100 => match m.wp {
                        13 | 32 => Some(Action::Start),
                        79 if key(17) => Some(Action::File),
                        27 => {
                            launcher.selected = 0;
                            None
                        }
                        37..=40 | 9 => {
                            let delta = match m.wp {
                                37 => 7,
                                38 | 40 => 4,
                                9 if key(16) => 7,
                                _ => 1,
                            };
                            launcher.selected = (launcher.selected + delta) % APPS.len();
                            None
                        }
                        _ => continue,
                    },
                    _ => {
                        TranslateMessage(&m);
                        DispatchMessageW(&m);
                        continue;
                    }
                };
                if let Some(a) = action {
                    if let Err(e) = launcher.activate(hwnd, a) {
                        error(hwnd, &e)
                    }
                }
                InvalidateRect(hwnd, null(), 0);
            }
        }
        Ok(())
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn check_launcher() -> Result<()> {
            let _gdi = io::Codecs::start()?;
            let mut home = Launcher::new()?;
            assert_eq!(home.icons.len(), 8);
            for (i, im) in home.icons.iter().enumerate() {
                assert_eq!((im.w, im.h), (256, 256));
                assert!(im.pixels.iter().filter(|c| *c >> 24 > 200).count() > 4500);
                assert_eq!(im.pixels[0] >> 24, 0, "{}", APPS[i].name)
            }
            for (w, h, i) in [
                (1100, 775, 0),
                (820, 570, 0),
                (1080, 755, 1),
                (1090, 775, 2),
                (1110, 775, 3),
                (1120, 775, 4),
                (1000, 705, 5),
                (1112, 770, 6),
                (1114, 770, 7),
            ] {
                let mut s = Surface::new(w, h)?;
                home.selected = i;
                home.paint(&s);
                for (r, a) in &home.targets {
                    assert!(r.l >= 0 && r.t >= 0 && r.r <= w && r.b <= h);
                    assert!(home.hit((r.l + r.r) / 2, (r.t + r.b) / 2) == Some(*a));
                }
                if let Some(d) = std::env::var_os("RENART_PREVIEW_DIR") {
                    io::export(
                        &s.capture()?,
                        &PathBuf::from(d).join(format!("launcher-{w}.png")),
                    )?
                }
            }
            assert_eq!(APPS[7].binary, Some("RenART-Layout.exe"));
            assert_eq!(APPS[2].binary, Some("RenART-Video.exe"));
            assert_eq!(APPS[3].binary, Some("RenART-Animation.exe"));
            assert_eq!(APPS[4].binary, Some("RenART-Vector.exe"));
            assert_eq!(APPS[5].binary, Some("RenART-Audio.exe"));
            assert_eq!(APPS[6].binary, Some("RenART-3D.exe"));
            assert!(resolve(Path::new("."), 7).is_none());
            Ok(())
        }
    }
}
