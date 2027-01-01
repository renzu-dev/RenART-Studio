#![allow(non_snake_case, dead_code)]
//! Shared desktop ABI. On Linux, the local GTK adapter implements the window and drawing calls.
#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;
use std::{ffi::OsStr, ptr::null};
#[cfg(target_os = "linux")]
pub trait OsStringExt {
    fn from_wide(s: &[u16]) -> Self;
}
#[cfg(target_os = "linux")]
impl OsStringExt for std::ffi::OsString {
    fn from_wide(s: &[u16]) -> Self {
        String::from_utf16_lossy(s).into()
    }
}
pub fn data_root() -> Option<std::ffi::OsString> {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
    }
    #[cfg(target_os = "linux")]
    std::env::var_os("XDG_DATA_HOME")
        .filter(|v| std::path::Path::new(v).is_absolute())
        .or_else(|| {
            std::env::var_os("HOME").map(|v| {
                std::path::PathBuf::from(v)
                    .join(".local/share")
                    .into_os_string()
            })
        })
}
#[cfg(windows)]
pub const FFMPEG: &str = "ffmpeg.exe";
#[cfg(target_os = "linux")]
pub const FFMPEG: &str = "ffmpeg";
#[cfg(windows)]
pub const FFPROBE: &str = "ffprobe.exe";
#[cfg(target_os = "linux")]
pub const FFPROBE: &str = "ffprobe";
pub fn command(program: impl AsRef<OsStr>) -> std::process::Command {
    let cmd = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = cmd;
        cmd.creation_flags(0x08000000);
        cmd
    }
    #[cfg(target_os = "linux")]
    cmd
}
#[cfg(windows)]
pub const PLATFORM: &str = concat!("Windows     /     ", env!("CARGO_PKG_VERSION"));
#[cfg(target_os = "linux")]
pub const PLATFORM: &str = concat!("Linux     /     ", env!("CARGO_PKG_VERSION"));
pub type H = isize;
pub type P = *const u16;
pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    #[cfg(target_os = "linux")]
    return s
        .as_ref()
        .to_string_lossy()
        .encode_utf16()
        .chain([0])
        .collect();
    #[cfg(windows)]
    s.as_ref().encode_wide().chain([0]).collect()
}
pub fn rgb(c: u32) -> u32 {
    (c & 255) << 16 | (c & 65280) | (c >> 16) & 255
}
#[repr(C)]
#[derive(Copy, Clone, Default, Debug)]
pub struct R {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}
pub fn rect(x: i32, y: i32, w: i32, h: i32) -> R {
    R {
        l: x,
        t: y,
        r: x + w,
        b: y + h,
    }
}
impl R {
    pub fn w(self) -> i32 {
        self.r - self.l
    }
    pub fn h(self) -> i32 {
        self.b - self.t
    }
    pub fn has(self, x: i32, y: i32) -> bool {
        x >= self.l && x < self.r && y >= self.t && y < self.b
    }
    pub fn inset(self, n: i32) -> R {
        rect(self.l + n, self.t + n, self.w() - n * 2, self.h() - n * 2)
    }
}
#[repr(C)]
#[derive(Default)]
pub struct Pt {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
pub struct Msg {
    pub hwnd: H,
    pub msg: u32,
    pub wp: usize,
    pub lp: H,
    pub time: u32,
    pub pt: Pt,
    pub private: u32,
}
#[repr(C)]
pub struct Class {
    pub style: u32,
    pub proc: unsafe extern "system" fn(H, u32, usize, H) -> H,
    pub extra: i32,
    pub win_extra: i32,
    pub instance: H,
    pub icon: H,
    pub cursor: H,
    pub brush: H,
    pub menu: P,
    pub name: P,
}
#[repr(C)]
pub struct Paint {
    pub dc: H,
    pub erase: i32,
    pub rect: R,
    pub restore: i32,
    pub update: i32,
    pub data: [u8; 32],
}
#[repr(C)]
pub struct Dialog {
    pub size: u32,
    pub owner: H,
    pub instance: H,
    pub filter: P,
    pub custom: P,
    pub ncustom: u32,
    pub index: u32,
    pub file: *mut u16,
    pub max: u32,
    pub filetitle: P,
    pub mt: u32,
    pub dir: P,
    pub title: P,
    pub flags: u32,
    pub offset: u16,
    pub ext: u16,
    pub default: P,
    pub data: H,
    pub hook: H,
    pub template: P,
    pub reserved: H,
    pub nreserved: u32,
    pub flags2: u32,
}
#[repr(C)]
pub struct Color {
    pub size: u32,
    pub owner: H,
    pub instance: H,
    pub rgb: u32,
    pub custom: *mut u32,
    pub flags: u32,
    pub data: H,
    pub hook: H,
    pub template: P,
}
#[repr(C)]
pub struct GdiStart {
    pub ver: u32,
    pub callback: H,
    pub no_thread: i32,
    pub no_codec: i32,
}
#[repr(C)]
pub struct Bits {
    pub width: u32,
    pub height: u32,
    pub stride: i32,
    pub format: i32,
    pub scan: *mut u8,
    pub reserved: usize,
}
#[cfg_attr(windows, link(name = "kernel32"))]
extern "system" {
    pub fn GetModuleHandleW(p: P) -> H;
}
#[cfg_attr(windows, link(name = "user32"))]
extern "system" {
    pub fn RegisterClassW(c: *const Class) -> u16;
    pub fn CreateWindowExW(
        e: u32,
        c: P,
        t: P,
        s: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: H,
        menu: H,
        i: H,
        p: H,
    ) -> H;
    pub fn LoadCursorW(i: H, name: P) -> H;
    pub fn SetCursor(cursor: H) -> H;
    pub fn LoadIconW(i: H, name: P) -> H;
    pub fn LoadImageW(h: H, name: P, kind: u32, w: i32, height: i32, flags: u32) -> H;
    pub fn SetProcessDPIAware() -> i32;
    pub fn GetSystemMetrics(n: i32) -> i32;
    pub fn DefWindowProcW(h: H, m: u32, w: usize, l: H) -> H;
    pub fn SetTimer(h: H, id: usize, ms: u32, proc: H) -> usize;
    pub fn KillTimer(h: H, id: usize) -> i32;
    pub fn DrawIconEx(
        dc: H,
        x: i32,
        y: i32,
        icon: H,
        w: i32,
        height: i32,
        step: u32,
        brush: H,
        flags: u32,
    ) -> i32;
    pub fn PostMessageW(h: H, m: u32, w: usize, l: H) -> i32;
    pub fn SendMessageW(h: H, m: u32, w: usize, l: H) -> H;
    pub fn GetMessageW(m: *mut Msg, h: H, min: u32, max: u32) -> i32;
    pub fn TranslateMessage(m: *const Msg) -> i32;
    pub fn DispatchMessageW(m: *const Msg) -> H;
    pub fn PostQuitMessage(i: i32);
    pub fn GetClientRect(h: H, r: *mut R) -> i32;
    pub fn SetFocus(h: H) -> H;
    pub fn GetKeyState(k: i32) -> i16;
    pub fn GetCapture() -> H;
    pub fn SetCapture(h: H) -> H;
    pub fn ReleaseCapture() -> i32;
    pub fn SetWindowTextW(h: H, t: P) -> i32;
    pub fn GetWindowTextW(h: H, t: *mut u16, n: i32) -> i32;
    pub fn InvalidateRect(h: H, r: *const R, erase: i32) -> i32;
    pub fn BeginPaint(h: H, p: *mut Paint) -> H;
    pub fn EndPaint(h: H, p: *const Paint) -> i32;
    pub fn DestroyWindow(h: H) -> i32;
    pub fn MessageBoxW(h: H, t: P, caption: P, flags: u32) -> i32;
    pub fn DrawTextW(dc: H, text: P, len: i32, r: *mut R, format: u32) -> i32;
    pub fn FillRect(dc: H, r: *const R, b: H) -> i32;
    pub fn CreatePopupMenu() -> H;
    pub fn AppendMenuW(m: H, f: u32, id: usize, label: P) -> i32;
    pub fn TrackPopupMenu(m: H, f: u32, x: i32, y: i32, n: i32, h: H, r: *const R) -> i32;
    pub fn DestroyMenu(m: H) -> i32;
    pub fn ScreenToClient(h: H, p: *mut Pt) -> i32;
    pub fn ClientToScreen(h: H, p: *mut Pt) -> i32;
    pub fn OpenClipboard(h: H) -> i32;
    pub fn GetClipboardData(f: u32) -> H;
    pub fn CloseClipboard() -> i32;
}
#[cfg_attr(windows, link(name = "gdi32"))]
extern "system" {
    pub fn CreateCompatibleDC(dc: H) -> H;
    pub fn DeleteDC(dc: H) -> i32;
    pub fn CreateDIBSection(
        dc: H,
        info: *const i32,
        flags: u32,
        out: *mut *mut u32,
        section: H,
        offset: u32,
    ) -> H;
    pub fn GdiFlush() -> i32;
    pub fn CreateSolidBrush(c: u32) -> H;
    pub fn CreatePen(style: i32, w: i32, c: u32) -> H;
    pub fn SelectObject(dc: H, obj: H) -> H;
    pub fn DeleteObject(obj: H) -> i32;
    pub fn SetBkMode(dc: H, mode: i32) -> i32;
    pub fn SetTextColor(dc: H, color: u32) -> u32;
    pub fn CreateFontW(
        height: i32,
        width: i32,
        esc: i32,
        ori: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        output: u32,
        clip: u32,
        quality: u32,
        family: u32,
        name: P,
    ) -> H;
    pub fn MoveToEx(dc: H, x: i32, y: i32, old: *mut Pt) -> i32;
    pub fn LineTo(dc: H, x: i32, y: i32) -> i32;
    pub fn GetStockObject(id: i32) -> H;
    pub fn Ellipse(dc: H, l: i32, t: i32, r: i32, b: i32) -> i32;
    pub fn RoundRect(dc: H, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    pub fn BitBlt(dc: H, x: i32, y: i32, w: i32, h: i32, src: H, sx: i32, sy: i32, rop: u32)
        -> i32;
    pub fn SaveDC(dc: H) -> i32;
    pub fn RestoreDC(dc: H, index: i32) -> i32;
    pub fn IntersectClipRect(dc: H, l: i32, t: i32, r: i32, b: i32) -> i32;
}
#[cfg_attr(windows, link(name = "shell32"))]
extern "system" {
    pub fn DragAcceptFiles(h: H, yes: i32);
    pub fn DragQueryFileW(drop: H, n: u32, buf: *mut u16, size: u32) -> u32;
    pub fn DragFinish(drop: H);
}
#[cfg_attr(windows, link(name = "comdlg32"))]
extern "system" {
    pub fn GetOpenFileNameW(d: *mut Dialog) -> i32;
    pub fn GetSaveFileNameW(d: *mut Dialog) -> i32;
    pub fn ChooseColorW(d: *mut Color) -> i32;
}
#[cfg_attr(windows, link(name = "kernel32"))]
extern "system" {
    pub fn LoadLibraryExW(file: P, reserved: H, flags: u32) -> H;
    pub fn GetProcAddress(module: H, name: *const u8) -> *const ();
}
// Load only the system copy, keeping the GNU and MSVC builds free of an extra import library.
#[cfg(windows)]
fn gdiplus() -> H {
    static LIB: std::sync::OnceLock<H> = std::sync::OnceLock::new();
    *LIB.get_or_init(|| unsafe { LoadLibraryExW(wide("gdiplus.dll").as_ptr(), 0, 0x800) })
}
#[cfg(windows)]
macro_rules! gdi_api {
 ($(pub fn $name:ident($($arg:ident:$t:ty),*)$(->$ret:ty)?;)*)=>{$(
 #[allow(clippy::too_many_arguments)] // Exact Win32 ABI.
 pub unsafe fn $name($($arg:$t),*)$(->$ret)?{
 let proc=GetProcAddress(gdiplus(),concat!(stringify!($name),"\0").as_ptr());
 assert!(!proc.is_null(),"Windows GDI+ is unavailable");
 let call:unsafe extern "system" fn($($t),*)$(->$ret)?=std::mem::transmute(proc);
 call($($arg),*)
 }
 )*}
}
#[cfg(windows)]
gdi_api! {
 pub fn GdiplusStartup(token:*mut usize,input:*const GdiStart,output:H)->i32;
 pub fn GdiplusShutdown(token:usize);
 pub fn GdipGetImageGraphicsContext(image:H,graphics:*mut H)->i32;
 pub fn GdipDeleteGraphics(g:H)->i32;
 pub fn GdipSetSmoothingMode(g:H,mode:i32)->i32;
 pub fn GdipSetInterpolationMode(g:H,mode:i32)->i32;
 pub fn GdipCreatePath2(points:*const renart_core::vector::Pt,kinds:*const u8,n:i32,mode:i32,path:*mut H)->i32;
 pub fn GdipCreatePath(mode:i32,path:*mut H)->i32;
 pub fn GdipDeletePath(path:H)->i32;
 pub fn GdipCreateSolidFill(color:u32,brush:*mut H)->i32;
 pub fn GdipCreateLineBrush(a:*const renart_core::vector::Pt,b:*const renart_core::vector::Pt,c1:u32,c2:u32,wrap:i32,brush:*mut H)->i32;
 pub fn GdipFillPath(g:H,brush:H,path:H)->i32;
 pub fn GdipDeleteBrush(brush:H)->i32;
 pub fn GdipCreatePen1(color:u32,w:f32,unit:i32,pen:*mut H)->i32;
 pub fn GdipSetPenLineJoin(pen:H,join:i32)->i32;
 pub fn GdipSetPenLineCap197819(pen:H,start:i32,end:i32,dash:i32)->i32;
 pub fn GdipDrawPath(g:H,pen:H,path:H)->i32;
 pub fn GdipDeletePen(pen:H)->i32;
 pub fn GdipDrawImagePoints(g:H,bmp:H,pts:*const renart_core::vector::Pt,count:i32)->i32;
 pub fn GdipCreateFontFamilyFromName(name:P,collection:H,family:*mut H)->i32;
 pub fn GdipDeleteFontFamily(family:H)->i32;
 pub fn GdipAddPathString(path:H,text:P,n:i32,family:H,style:i32,em:f32,layout:*const f32,fmt:H)->i32;
 pub fn GdipGetPointCount(path:H,n:*mut i32)->i32;
 pub fn GdipGetPathPoints(path:H,p:*mut renart_core::vector::Pt,n:i32)->i32;
 pub fn GdipGetPathTypes(path:H,p:*mut u8,n:i32)->i32;
 pub fn GdipCreateBitmapFromStream(stream:H,i:*mut H)->i32;
pub fn GdipCreateBitmapFromFile(file:P,i:*mut H)->i32;
 pub fn GdipCreateBitmapFromHBITMAP(b:H,p:H,i:*mut H)->i32;
 pub fn GdipGetImageWidth(i:H,w:*mut u32)->i32;
 pub fn GdipGetImageHeight(i:H,h:*mut u32)->i32;
 pub fn GdipBitmapLockBits(i:H,r:*const R,flags:u32,fmt:i32,data:*mut Bits)->i32;
 pub fn GdipBitmapUnlockBits(i:H,data:*mut Bits)->i32;
 pub fn GdipDisposeImage(i:H)->i32;
 pub fn GdipCreateBitmapFromScan0(w:i32,h:i32,s:i32,f:i32,data:*const u32,i:*mut H)->i32;
 pub fn GdipSaveImageToFile(i:H,path:P,encoder:*const u32,params:H)->i32;
}
pub fn popup(hwnd: H, x: i32, y: i32, items: &[&str]) -> Option<usize> {
    unsafe {
        let menu = CreatePopupMenu();
        let mut p = Pt { x, y };
        ClientToScreen(hwnd, &mut p);
        for (n, s) in items.iter().enumerate() {
            AppendMenuW(menu, 0, n + 1, wide(s).as_ptr());
        }
        let id = TrackPopupMenu(menu, 0x102, p.x, p.y, 0, hwnd, null());
        DestroyMenu(menu);
        (id > 0).then(|| id as usize - 1)
    }
}
pub fn font(name: &str, height: i32, bold: i32) -> H {
    unsafe {
        CreateFontW(
            -height,
            0,
            0,
            0,
            bold,
            0,
            0,
            0,
            1,
            0,
            0,
            if name == "Segoe UI" { 5 } else { 4 },
            0,
            wide(name).as_ptr(),
        )
    }
}
pub fn info(h: H, text: &str, flags: u32) -> i32 {
    unsafe {
        MessageBoxW(
            h,
            wide(text).as_ptr(),
            wide("RenART Canvas").as_ptr(),
            flags,
        )
    }
}
pub fn key(k: i32) -> bool {
    unsafe { GetKeyState(k) < 0 }
}
