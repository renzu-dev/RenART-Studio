use crate::controls::{CAPTURE_LOST, FRAME_READY};
use crate::{
    app::{message, App, A},
    draw::Surface,
    files, io,
    win::*,
};
use renart_core::Result;
use std::{mem::zeroed, path::PathBuf, ptr::null, time::Instant};
const ASK_CLOSE: u32 = 0x8001;
/// Re-entrant messages never take a reference to the editor. Queue work for the outer event loop.
unsafe extern "system" fn proc(hwnd: H, msg: u32, wp: usize, lp: H) -> H {
    match msg {
        0x24 => {
            let minmax = lp as *mut Pt;
            (*minmax.add(3)).x = 1024;
            (*minmax.add(3)).y = 702;
            0
        }
        0x14 => 1,
        0x215 | 0x1f => {
            PostMessageW(hwnd, CAPTURE_LOST, msg as usize, 0);
            0
        }
        0x10 => {
            PostMessageW(hwnd, ASK_CLOSE, 0, 0);
            0
        }
        0x02 => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
fn window() -> Result<H> {
    unsafe {
        let instance = GetModuleHandleW(null());
        let name = wide(format!("{}01", crate::EDITOR_NAME.replace(' ', "")));
        let class = Class {
            style: 11,
            proc,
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
            return Err("Unable to register the editor window.".into());
        }
        let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
        let w = (sw - 72).clamp(992, 1510);
        let h = (sh - 97).clamp(702, 940);
        let style = 0x12cf0000 | 0x02000000 | if sh < 830 || sw < 1100 { 0x01000000 } else { 0 };
        let hwnd = CreateWindowExW(
            0,
            name.as_ptr(),
            wide(crate::EDITOR_NAME).as_ptr(),
            style,
            (sw - w) / 2,
            ((sh - h) / 2 - 20).max(0),
            w,
            h,
            0,
            0,
            instance,
            0,
        );
        if hwnd == 0 {
            return Err("Unable to open the editor window.".into());
        }
        let small = LoadImageW(instance, 101 as P, 1, 16, 16, 0x8000);
        SendMessageW(hwnd, 0x80, 0, small);
        DragAcceptFiles(hwnd, 1);
        Ok(hwnd)
    }
}

// Match the native inline editor in Canvas, including clipboard, Enter and Escape.
struct Field {
    window: H,
    font: H,
    index: usize,
    multiline: bool,
}
impl Field {
    fn new(h: H, index: usize, r: R, value: &str) -> Option<Self> {
        unsafe {
            // The reserved field accepts full paragraphs and keeps Enter for line breaks.
            let multiline = index == usize::MAX;
            let initial = if multiline {
                value.replace('\n', "\r\n")
            } else {
                value.to_owned()
            };
            let window = CreateWindowExW(
                0x200,
                wide("EDIT").as_ptr(),
                wide(initial).as_ptr(),
                if multiline { 0x50a01044 } else { 0x50800080 },
                r.l,
                if multiline {
                    r.t
                } else {
                    r.t + (r.h() - 25) / 2
                },
                r.w(),
                if multiline { r.h() } else { 25 },
                h,
                0,
                GetModuleHandleW(null()),
                0,
            );
            if window == 0 {
                return None;
            }
            let font = font("Segoe UI", if multiline { 17 } else { 13 }, 400);
            SendMessageW(window, 0x30, font as usize, 1);
            SendMessageW(window, 0xc5, if multiline { 65530 } else { 112 }, 0);
            SetFocus(window);
            SendMessageW(window, 0xb1, 0, -1);
            Some(Self {
                window,
                font,
                index,
                multiline,
            })
        }
    }
    fn finish(self, h: H, app: &mut App, commit: bool) -> Result<()> {
        let mut buf = vec![0u16; if self.multiline { 65536 } else { 120 }];
        let n = unsafe {
            let n = GetWindowTextW(self.window, buf.as_mut_ptr(), buf.len() as i32);
            DestroyWindow(self.window);
            DeleteObject(self.font);
            SetFocus(h);
            InvalidateRect(h, null(), 0);
            n as usize
        };
        if commit {
            app.apply_number(self.index, &String::from_utf16_lossy(&buf[..n]))?
        }
        Ok(())
    }
}
pub fn run() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 3 && args[0] == "--render" {
        let result = crate::output::render(
            std::path::Path::new(&args[1]),
            std::path::Path::new(&args[2]),
        );
        if let Err(e) = result {
            eprintln!("{e}");
            std::process::exit(1)
        }
        return Ok(());
    }
    let _codecs = io::Codecs::start()?;
    unsafe {
        SetProcessDPIAware();
        let h = window()?;
        let mut app = App::new(h)?;
        let mut files: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
        let mut surface: Option<Surface> = None;
        let mut m: Msg = zeroed();
        let start = Instant::now();
        if SetTimer(h, 21, 15, 0) == 0 {
            return Err("Timer unavailable".into());
        }
        InvalidateRect(h, null(), 0);
        let mut field: Option<Field> = None;
        while GetMessageW(&mut m, 0, 0, 0) > 0 {
            if let Some(e) = &field {
                let editing = m.hwnd == e.window && m.msg == 0x100;
                if editing && e.multiline && m.wp == 65 && key(17) {
                    SendMessageW(e.window, 0xb1, 0, -1);
                    continue;
                }
                let key = editing
                    && (matches!(m.wp, 27 | 9) || (m.wp == 13 && (!e.multiline || key(17))));
                let outside =
                    m.hwnd == h && matches!(m.msg, 0x201 | 0x203 | 0x20a | 0x233 | ASK_CLOSE);
                if key || outside {
                    let result = field
                        .take()
                        .unwrap()
                        .finish(h, &mut app, !(key && m.wp == 27));
                    if let Err(e) = result {
                        message(h, &e, 0x30);
                        if m.msg != 0x233 {
                            continue;
                        }
                    }
                    if key {
                        continue;
                    }
                }
            }
            if m.hwnd != h {
                TranslateMessage(&m);
                DispatchMessageW(&m);
                continue;
            }
            let (x, y) = (m.lp as i16 as i32, (m.lp >> 16) as i16 as i32);
            if app.splash
                && (matches!(m.msg, 0x201 | 0x100 | 0x233)
                    || (m.msg == 0x113 && start.elapsed().as_millis() > 1150))
            {
                app.splash = false;
                if let Err(e) = app.add(std::mem::take(&mut files), A::Import) {
                    message(h, &e, 0x30);
                }
                InvalidateRect(h, null(), 0);
                if m.msg != 0x233 {
                    continue;
                }
            }
            let hit = app.hit(x, y);
            let action = match m.msg {
                15 => {
                    let mut p: Paint = zeroed();
                    let dc = BeginPaint(h, &mut p);
                    let mut r = R::default();
                    GetClientRect(h, &mut r);
                    if r.w() > 0 && r.h() > 0 {
                        if surface
                            .as_ref()
                            .is_none_or(|s| s.w != r.w() || s.h != r.h())
                        {
                            surface = Some(Surface::new(r.w(), r.h())?)
                        }
                        if let Some(s) = surface.as_mut() {
                            app.paint(s);
                            s.copy_to(dc)
                        }
                    }
                    EndPaint(h, &p);
                    continue;
                }
                ASK_CLOSE => {
                    if app.dragging() {
                        app.release(true);
                        ReleaseCapture();
                    }
                    match app.leave() {
                        Ok(true) => {
                            KillTimer(h, 21);
                            DestroyWindow(h);
                            continue;
                        }
                        Err(e) => {
                            message(h, &e, 0x30);
                        }
                        _ => (),
                    }
                    None
                }
                FRAME_READY | 0x113 => {
                    match app.tick() {
                        Ok(true) => (),
                        Ok(false) => continue,
                        Err(e) => {
                            app.status_error(&e);
                        }
                    }
                    None
                }
                CAPTURE_LOST if app.dragging() && (m.wp == 0x1f || GetCapture() != h) => {
                    app.release(true);
                    None
                }
                0x100 if m.wp == 27 && app.dragging() => {
                    app.release(true);
                    ReleaseCapture();
                    None
                }
                0x233 => {
                    if let Err(e) = app.add(files::dropped(m.wp as H), A::Import) {
                        message(h, &e, 0x30);
                    }
                    None
                }
                0x200 => {
                    SetCursor(LoadCursorW(
                        0,
                        match hit {
                            Some(A::Slider(_)) => 32644,
                            Some(A::Stage) => app.cursor(x, y),
                            Some(_) => 32649,
                            None => 32512,
                        } as P,
                    ));
                    if app.dragging() {
                        if m.wp & 1 == 0 {
                            app.release(true);
                            ReleaseCapture();
                        } else {
                            app.motion(x, y)
                        }
                    } else if !app.hover(hit, x, y) {
                        continue;
                    }
                    None
                }
                0x201 | 0x203 if !app.dragging() => hit,
                0x202 if app.dragging() => {
                    app.motion(x, y);
                    app.release(false);
                    ReleaseCapture();
                    None
                }
                0x20a if !app.dragging() => {
                    let mut p = Pt { x, y };
                    ScreenToClient(h, &mut p);
                    let d = (m.wp >> 16) as i16;
                    if let Some(A::Slider(i)) = app.hit(p.x, p.y).filter(|_| m.wp & 8 != 0) {
                        if let Err(e) = app.nudge(i, d) {
                            message(h, &e, 0x30);
                        }
                        None
                    } else {
                        app.wheel_at(p.x, p.y, d);
                        None
                    }
                }
                0x100
                    if !app.dragging()
                        && (m.lp & (1 << 30) == 0
                            || matches!(m.wp, 37..=40)
                            || crate::REPEAT_KEYS) =>
                {
                    app.shortcut(m.wp, key(17), key(16))
                }
                _ => {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                    continue;
                }
            };
            if let Some(a) = action {
                let (x, y) = if m.msg == 0x100 { (64, 44) } else { (x, y) };
                if let Err(e) = app.action(a, x, y, m.msg == 0x203) {
                    message(h, &e, 0x30);
                }
                if let Some((i, r, value)) = app.field.take() {
                    field = Field::new(h, i, r, &value)
                }
                if app.dragging() {
                    SetCapture(h);
                }
            }
            InvalidateRect(h, null(), 0);
        }
    }
    Ok(())
}
