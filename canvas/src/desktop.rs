#[cfg(windows)]
use std::os::windows::ffi::OsStringExt;
use crate::{
    adjust::Parameter,
    controls::{CAPTURE_LOST, FRAME_READY},
};
use crate::{
    editor::{Action, Editor},
    io,
    win::*,
};
use renart_core::Result;
use std::{ffi::OsString, mem::zeroed, path::PathBuf, ptr::null};
const ASK_CLOSE: u32 = 0x8001;
/// Re-entrant messages never take a reference to the editor. Queue work for the outer event loop.
unsafe extern "system" fn proc(hwnd: H, msg: u32, wp: usize, lp: H) -> H {
    match msg {
        0x24 => {
            let minmax = lp as *mut Pt;
            (*minmax.add(3)).x = 965;
            (*minmax.add(3)).y = 725;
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
        let name = wide("RenARTCanvas01");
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
        let w = (sw - 72).clamp(965, 1510);
        let h = (sh - 97).clamp(725, 940);
        let style = 0x12cf0000 | if sh < 830 || sw < 1100 { 0x01000000 } else { 0 };
        let hwnd = CreateWindowExW(
            0,
            name.as_ptr(),
            wide("RenART Canvas").as_ptr(),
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
fn dispatch(app: &mut Editor, m: &Msg) -> Result<bool> {
    let (x, y) = (m.lp as i16 as i32, (m.lp >> 16) as i16 as i32);
    let h = app.hwnd;
    if let Some((e, _, _)) = app.input {
        if m.hwnd == e {
            if m.msg == 0x100 && matches!(m.wp, 13 | 27) {
                app.finish(m.wp == 13)?;
                return Ok(true);
            }
            return Ok(false);
        }
        if matches!(m.msg, 0x201 | 0x203 | 0x207 | ASK_CLOSE | 0x233) {
            app.finish(true)?;
            // Rebuild hit targets after applying a field that changes the layer or canvas.
            app.layout_now()?;
        }
    }
    if m.hwnd != h {
        return Ok(false);
    }
    if app.ws.splash.is_some() && matches!(m.msg, 0x113 | 0x201 | 0x100 | 0x233) {
        unsafe {
            KillTimer(h, 42);
        }
        app.ws.splash = None;
        app.repaint();
        if m.msg != 0x233 {
            return Ok(true);
        }
    }
    match m.msg {
        0x0f => {
            let mut paint: Paint = unsafe { zeroed() };
            let dc = unsafe { BeginPaint(h, &mut paint) };
            let status = app.layout_now();
            if let Some(s) = &app.buffer {
                s.copy_to(dc)
            }
            unsafe {
                EndPaint(h, &paint);
            }
            status?;
            return Ok(true);
        }
        0x104 if m.wp == 8 && !app.ws.home => {
            app.command(crate::commands::Cmd::Fill, R::default())?
        }
        FRAME_READY => (),
        CAPTURE_LOST if (m.wp == 0x1f || unsafe { GetCapture() } != h) && app.drag.is_some() => {
            app.cancel_control();
            if unsafe { GetCapture() } == h {
                unsafe {
                    ReleaseCapture();
                }
            }
        }
        0x100 => {
            let busy = app.drag.is_some();
            app.shortcut(m.wp, key(17), key(16))?;
            if busy && app.drag.is_none() {
                unsafe {
                    ReleaseCapture();
                }
            }
        }
        0x201 | 0x203 | 0x207 if app.drag.is_none() => {
            app.press(x, y, m.msg == 0x203, m.msg == 0x207)?;
            if app.drag.is_some() {
                unsafe {
                    SetCapture(h);
                }
            }
        }
        0x200 => {
            use crate::editor::Tool;
            let cursor = if app.sliding()
                || app
                    .hit(x, y)
                    .is_some_and(|(_, a)| Parameter::from_action(a).is_some())
            {
                32644
            } else if app.hit(x, y).is_some() {
                32649
            } else if app.stage.has(x, y) && app.grip.has(x, y) {
                32642
            } else if app.stage.has(x, y) && app.tool == Tool::Pan {
                32646
            } else if app.page.has(x, y)
                && app.stage.has(x, y)
                && !app.small
                && app.tool != Tool::Move
            {
                32515
            } else {
                32512
            };
            unsafe {
                SetCursor(LoadCursorW(0, cursor as P));
            }
            let old_pointer = app.pointer;
            app.pointer = if cursor == 32515 { Some((x, y)) } else { None };
            if app.drag.is_some() && m.wp & 17 == 0 {
                app.cancel_control();
                app.drag = None;
                app.ws.source = None;
                unsafe {
                    ReleaseCapture();
                }
                app.repaint();
            }
            if app.drag.is_some() {
                app.motion(x, y)
            } else {
                let next = app.hit(x, y).map(|(_, a)| a);
                if next == app.hover && old_pointer == app.pointer {
                    return Ok(true);
                }
                app.hover = next;
            }
        }
        0x202 | 0x208 => {
            if app.drag.is_some() {
                unsafe {
                    ReleaseCapture();
                }
                app.release(x, y)?;
            }
        }
        0x20a if app.drag.is_none() => {
            let mut p = Pt { x, y };
            unsafe {
                ScreenToClient(h, &mut p);
            }
            let delta = if (m.wp >> 16) as i16 > 0 { 1 } else { -1 };
            if let Some(param) = app
                .hit(p.x, p.y)
                .and_then(|(_, a)| Parameter::from_action(a))
                .filter(|_| m.wp & 8 != 0)
            {
                app.nudge(param, (m.wp >> 16) as i16)?
            } else if app.scrollbox.has(p.x, p.y) {
                app.execute(Action::Scroll(-delta), R::default())?
            } else if app.stage.has(p.x, p.y) {
                app.execute(Action::Zoom(delta), R::default())?
            }
        }
        0x233 => {
            app.cancel_control();
            let drop = m.wp as H;
            let mut paths = vec![];
            unsafe {
                let count = DragQueryFileW(drop, u32::MAX, std::ptr::null_mut(), 0);
                for i in 0..count.min(80) {
                    let mut buf = vec![0u16; 32768];
                    let n = DragQueryFileW(drop, i, buf.as_mut_ptr(), buf.len() as u32);
                    if n > 0 {
                        paths.push(PathBuf::from(OsString::from_wide(&buf[..n as usize])))
                    }
                }
                DragFinish(drop);
            }
            for path in paths {
                app.load(&path, true)?
            }
        }
        ASK_CLOSE => {
            app.cancel_control();
            if app.confirm()? {
                unsafe {
                    DestroyWindow(h);
                }
                return Ok(true);
            }
        }
        _ => return Ok(false),
    }
    app.repaint();
    Ok(true)
}
pub fn run() -> Result<()> {
    unsafe {
        SetProcessDPIAware();
    }
    let _codecs = io::Codecs::start()?;
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    if first.as_deref() == Some(std::ffi::OsStr::new("--render")) {
        let src = PathBuf::from(args.next().ok_or("Specify a source .lyr project.")?);
        let dst = PathBuf::from(args.next().ok_or("Specify an output .png or .jpg path.")?);
        if dst.exists() {
            return Err("Choose a new output path.".into());
        }
        let d = io::open(&src)?;
        return match io::extension(&dst).as_str() {
            "psd" | "lyr" => io::save(&d, &dst),
            "xmp" | "ora" | "otio" | "json" | "svg" => crate::exchange::write(&d, &dst),
            _ => io::export(&d.render(), &dst),
        };
    }
    let h = window()?;
    let mut app = Editor::new(h)?;
    if let Some(path) = first {
        if let Err(e) = app.load(&PathBuf::from(path), false) {
            info(h, &e, 0x30);
        }
    }
    if app.ws.home {
        app.ws.splash = io::splash().ok();
        if unsafe { SetTimer(h, 42, 1450, 0) } == 0 {
            app.ws.splash = None
        }
    }
    app.layout_now()?;
    app.repaint();
    let mut m: Msg = unsafe { zeroed() };
    while unsafe { GetMessageW(&mut m, 0, 0, 0) } > 0 {
        match dispatch(&mut app, &m) {
            Ok(false) => unsafe {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            },
            Ok(true) => {}
            Err(e) => {
                app.status = e.clone();
                info(h, &e, 0x30);
                app.repaint();
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod test {
    use super::*;
    use crate::editor::Field;
    use renart_core::Content;
    #[test]
    fn native_inline_edit_and_cancel() -> Result<()> {
        // Exercise the real Windows edit control, including the two commit paths.
        let h = window()?;
        let mut app = Editor::new(h)?;
        let _codecs = io::Codecs::start()?;
        let mut tick: Msg = unsafe { zeroed() };
        tick.hwnd = h;
        tick.msg = 0x113;
        tick.wp = 42;
        app.ws.splash = Some(io::splash()?);
        app.layout_now()?;
        assert!(app.hits.is_empty());
        assert!(dispatch(&mut app, &tick)?);
        app.layout_now()?;
        assert!(app.ws.home && app.ws.splash.is_none() && app.doc.layers.is_empty());
        assert!(app.hits.iter().any(|(_, a)| *a == Action::Open));
        app.preset(5)?;
        tick.hwnd = app.input.unwrap().0;
        unsafe {
            SetWindowTextW(tick.hwnd, wide("826 x 465").as_ptr());
        }
        tick.msg = 0x100;
        tick.wp = 13;
        dispatch(&mut app, &tick)?;
        assert_eq!((app.doc.w, app.doc.h), (826, 465));
        app.replace(crate::demo::sample()?, None, "Afterglow".into());
        app.layout_now()?;
        app.enter(Field::Text)?;
        let edit = app.input.unwrap().0;
        assert_ne!(edit, 0);
        unsafe {
            SetWindowTextW(edit, wide("RENART").as_ptr());
        }
        let mut m: Msg = unsafe { zeroed() };
        m.hwnd = edit;
        m.msg = 0x100;
        m.wp = 13;
        assert!(dispatch(&mut app, &m)?);
        assert!(app.input.is_none());
        assert!(
            matches!(&app.doc.current().unwrap().content,Content::Text(t,_) if t.text=="RENART")
        );
        app.enter(Field::Text)?;
        m.hwnd = app.input.unwrap().0;
        unsafe {
            SetWindowTextW(m.hwnd, wide("OTHER").as_ptr());
        }
        m.wp = 27;
        dispatch(&mut app, &m)?;
        assert!(
            matches!(&app.doc.current().unwrap().content,Content::Text(t,_) if t.text=="RENART")
        );
        unsafe {
            DestroyWindow(h);
        }
        Ok(())
    }
}
