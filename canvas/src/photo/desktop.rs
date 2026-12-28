use crate::controls::{CAPTURE_LOST, FRAME_READY};
use crate::{
    app::{message, App, A},
    draw::Surface,
    files, io, wic,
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
            (*minmax.add(3)).x = 992;
            (*minmax.add(3)).y = 684;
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
        let name = wide("RenARTPhoto01");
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
        let h = (sh - 97).clamp(684, 940);
        let style = 0x12cf0000 | if sh < 830 || sw < 1100 { 0x01000000 } else { 0 };
        let hwnd = CreateWindowExW(
            0,
            name.as_ptr(),
            wide("RenART Photo").as_ptr(),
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
}
impl Field {
    fn new(h: H, index: usize, r: R, value: &str) -> Option<Self> {
        unsafe {
            let window = CreateWindowExW(
                0x200,
                wide("EDIT").as_ptr(),
                wide(value).as_ptr(),
                0x50800080,
                r.r - 59,
                r.t + (r.h() - 25) / 2,
                59,
                25,
                h,
                0,
                GetModuleHandleW(null()),
                0,
            );
            if window == 0 {
                return None;
            }
            let font = font("Segoe UI", 13, 400);
            SendMessageW(window, 0x30, font as usize, 1);
            SendMessageW(window, 0xc5, 18, 0);
            SetFocus(window);
            SendMessageW(window, 0xb1, 0, -1);
            Some(Self {
                window,
                font,
                index,
            })
        }
    }
    fn finish(self, h: H, app: &mut App, commit: bool) -> Result<()> {
        let mut buf = [0u16; 20];
        let n = unsafe {
            let n = GetWindowTextW(self.window, buf.as_mut_ptr(), 20);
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
    let _com = wic::Apartment::init()?;
    let _codecs = io::Codecs::start()?;
    unsafe {
        SetProcessDPIAware();
        let h = window()?;
        let mut app = App::new(h)?;
        let mut files: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
        let mut surface: Option<Surface> = None;
        let mut m: Msg = zeroed();
        let start = Instant::now();
        if SetTimer(h, 21, 38, 0) == 0 {
            return Err("Timer unavailable".into());
        }
        InvalidateRect(h, null(), 0);
        let mut field: Option<Field> = None;
        while GetMessageW(&mut m, 0, 0, 0) > 0 {
            if let Some(e) = &field {
                let key = m.hwnd == e.window && m.msg == 0x100 && matches!(m.wp, 13 | 27 | 9);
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
                    || (m.msg == 0x113 && start.elapsed().as_millis() > 1350))
            {
                app.splash = false;
                if let Err(e) = app.add(std::mem::take(&mut files)) {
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
                        app.release();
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
                FRAME_READY => None,
                CAPTURE_LOST if app.sliding() && (m.wp == 0x1f || GetCapture() != h) => {
                    app.cancel_slider();
                    if GetCapture() == h {
                        ReleaseCapture();
                    }
                    None
                }
                0x100 if m.wp == 27 && app.sliding() => {
                    app.cancel_slider();
                    ReleaseCapture();
                    None
                }
                0x113 => {
                    if !app.tick() {
                        continue;
                    }
                    None
                }
                0x233 => {
                    let paths = files::dropped(m.wp as H);
                    if !app.dragging() {
                        if let Err(e) = app.drop_paths(paths) {
                            message(h, &e, 0x30);
                        }
                    }
                    None
                }
                0x200 => {
                    SetCursor(LoadCursorW(
                        0,
                        match hit {
                            Some(A::Number(_)) => 32513,
                            Some(A::Slider(_)) => 32644,
                            Some(A::Image) => 32515,
                            Some(_) => 32649,
                            None => 32512,
                        } as P,
                    ));
                    if app.dragging() {
                        if m.wp & 1 == 0 {
                            if app.sliding() {
                                app.cancel_slider()
                            } else {
                                app.release();
                            }
                            ReleaseCapture();
                        } else {
                            app.motion(x, y)
                        }
                    } else if app.over == hit {
                        continue;
                    }
                    if !app.sliding() {
                        app.over = hit;
                    }
                    None
                }
                0x201 | 0x203 if !app.dragging() => hit,
                0x202 => {
                    if !app.dragging() {
                        continue;
                    }
                    app.motion(x, y);
                    app.release();
                    ReleaseCapture();
                    None
                }
                0x20a if !app.dragging() && m.wp & 8 != 0 => {
                    let mut p = Pt { x, y };
                    ScreenToClient(h, &mut p);
                    if let Some(A::Slider(i) | A::Number(i)) = app.hit(p.x, p.y) {
                        app.nudge(i, (m.wp >> 16) as i16)
                    }
                    None
                }
                0x20a if !app.dragging() => {
                    Some(A::Step(if (m.wp >> 16) as i16 > 0 { -1 } else { 1 }))
                }
                0x100 if !app.dragging() => app.shortcut(m.wp, key(17), key(16)),
                _ => {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                    continue;
                }
            };
            if let Some(A::Number(i)) = action {
                if let Some((r, v)) = app.number(i) {
                    field = Field::new(h, i, r, &v)
                }
                continue;
            }
            if let Some(a) = action {
                let (u, v) = if m.msg == 0x100 { (-1, -1) } else { (x, y) };
                if let Err(e) = app.action(a, u, v, m.msg == 0x203) {
                    message(h, &e, 0x30);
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
