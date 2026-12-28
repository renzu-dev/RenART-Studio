//! Thin Windows Imaging Component adapter. No COM pointer leaves its thread.
//! WIC decodes the first frame to straight BGRA8 using installed Windows codecs.
use crate::win::*;
use renart_core::{
    develop::{fitted, Recipe},
    Image, Result,
};
use std::{io::Read, mem::transmute, path::Path, ptr::null, sync::OnceLock};
#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(p: H, flags: u32) -> i32;
    fn CoUninitialize();
    fn CoCreateInstance(
        clsid: *const u32,
        outer: H,
        context: u32,
        iid: *const u32,
        out: *mut H,
    ) -> i32;
}
pub struct Apartment(std::marker::PhantomData<*mut ()>);
impl Apartment {
    pub fn init() -> Result<Self> {
        check(
            unsafe { CoInitializeEx(0, 2) },
            "Initialize Windows imaging",
        )?;
        Ok(Self(std::marker::PhantomData))
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
fn check(code: i32, step: &str) -> Result<()> {
    if code < 0 {
        Err(format!(
            "{step} failed ({code:08X}). This file may require an additional Windows codec."
        ))
    } else {
        Ok(())
    }
}
#[derive(Default)]
struct Com(H);
impl Com {
    // Only after a successful API call which supplied this interface. Slots follow wincodec.h.
    unsafe fn slot(&self, i: usize) -> H {
        assert_ne!(self.0, 0);
        *(*(self.0 as *const *const H)).add(i)
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                let release: unsafe extern "system" fn(H) -> u32 = transmute(self.slot(2));
                release(self.0);
            }
        }
    }
}
pub struct Frame {
    pub image: Image,
    pub size: (u32, u32),
}
// CLSID_WICImagingFactory, IID_IWICImagingFactory, GUID_WICPixelFormat32bppBGRA.
const FACTORY: [u32; 4] = [0xcacaf262, 0x46159370, 0x559f3ba1, 0x0a4cda39];
const IID: [u32; 4] = [0xec5ec8a9, 0x4314c395, 0xd754779c, 0x70ff35a9];
const BGRA: [u32; 4] = [0x6fddc324, 0x4bfe4e03, 0x773d85b1, 0x0fc98d76];

pub fn read(path: &Path, edge: u32) -> Result<Frame> {
    static LIB: OnceLock<H> = OnceLock::new();
    let _apt = Apartment::init()?;
    let mut factory = Com::default();
    let mut decoder = Com::default();
    let mut frame = Com::default();
    let mut scaler = Com::default();
    let mut dest = Com::default();
    let (mut w, mut h) = (0u32, 0u32);
    let image;
    unsafe {
        check(
            CoCreateInstance(FACTORY.as_ptr(), 0, 1, IID.as_ptr(), &mut factory.0),
            "Create WIC factory",
        )?;
        let open: unsafe extern "system" fn(H, P, *const u32, u32, u32, *mut H) -> i32 =
            transmute(factory.slot(3));
        check(
            open(
                factory.0,
                wide(path).as_ptr(),
                null(),
                0x80000000,
                0,
                &mut decoder.0,
            ),
            "Decode image",
        )?;
        let get: unsafe extern "system" fn(H, u32, *mut H) -> i32 = transmute(decoder.slot(13));
        check(get(decoder.0, 0, &mut frame.0), "Read frame")?;
        let size: unsafe extern "system" fn(H, *mut u32, *mut u32) -> i32 =
            transmute(frame.slot(3));
        check(size(frame.0, &mut w, &mut h), "Read image size")?;
        if w == 0 || h == 0 || w > 16384 || h > 16384 || w * h > 64_000_000 {
            return Err("Photo accepts up to 64 MP and 16,384 pixels per side.".into());
        }
        let (dw, dh) = fitted(w, h, edge);
        let src = if (dw, dh) == (w, h) {
            frame.0
        } else {
            let create: unsafe extern "system" fn(H, *mut H) -> i32 = transmute(factory.slot(11));
            check(create(factory.0, &mut scaler.0), "Create scaler")?;
            let init: unsafe extern "system" fn(H, H, u32, u32, u32) -> i32 =
                transmute(scaler.slot(8));
            check(init(scaler.0, frame.0, dw, dh, 2), "Scale image")?;
            scaler.0
        };
        let lib = *LIB.get_or_init(|| LoadLibraryExW(wide("windowscodecs.dll").as_ptr(), 0, 0x800));
        let sym = GetProcAddress(lib, c"WICConvertBitmapSource".as_ptr().cast());
        if sym.is_null() {
            return Err("Windows Imaging Component is missing.".into());
        }
        let convert: unsafe extern "system" fn(*const u32, H, *mut H) -> i32 = transmute(sym);
        check(convert(BGRA.as_ptr(), src, &mut dest.0), "Convert to RGB")?;
        let copy: unsafe extern "system" fn(H, *const R, u32, u32, *mut u32) -> i32 =
            transmute(dest.slot(7));
        let mut data = vec![0; (dw * dh) as usize];
        check(
            copy(dest.0, null(), dw * 4, dw * dh * 4, data.as_mut_ptr()),
            "Read pixels",
        )?;
        image = Image {
            w: dw,
            h: dh,
            pixels: data.into(),
        };
    }
    let mut r = Recipe::default();
    if matches!(
        crate::io::extension(path).as_str(),
        "jpg" | "jpeg" | "tif" | "tiff"
    ) {
        let mut head = Vec::new();
        if let Ok(file) = std::fs::File::open(path) {
            let _ = file.take(131072).read_to_end(&mut head);
        }
        (r.turns, r.flip) = match orientation(&head) {
            Some(2) => (0, true),
            Some(3) => (2, false),
            Some(4) => (2, true),
            Some(5) => (1, true),
            Some(6) => (1, false),
            Some(7) => (3, true),
            Some(8) => (3, false),
            _ => (0, false),
        };
    }
    Ok(Frame {
        image: r.geometry(&image),
        size: r.oriented(w, h),
    })
}
fn orientation(data: &[u8]) -> Option<u16> {
    let t = if data.starts_with(&[255, 216]) {
        data.get(data.windows(6).position(|s| s == b"Exif\0\0")? + 6..)?
    } else {
        data
    };
    let little = match t.get(..4)? {
        b"II*\0" => true,
        b"MM\0*" => false,
        _ => return None,
    };
    let short = |i: usize| -> Option<u16> {
        let a = t.get(i..i + 2)?.try_into().ok()?;
        Some(if little {
            u16::from_le_bytes(a)
        } else {
            u16::from_be_bytes(a)
        })
    };
    let a = t.get(4..8)?.try_into().ok()?;
    let dir = usize::try_from(if little {
        u32::from_le_bytes(a)
    } else {
        u32::from_be_bytes(a)
    })
    .ok()?;
    if dir >= t.len() {
        return None;
    }
    for n in 0..short(dir)? as usize {
        let i = dir + 2 + n * 12;
        if short(i)? == 274 && short(i + 2)? == 3 {
            return short(i + 8);
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exif() {
        assert_eq!(
            orientation(b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0"),
            Some(6)
        );
        assert_eq!(orientation(b"MM\0*\xff\xff\xff\xff"), None)
    }
    #[test]
    fn wic_decode() -> Result<()> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/surf.jpg");
        let full = read(&path, 0)?;
        let preview = read(&path, 192)?;
        assert_eq!(preview.image.w, 192);
        assert_eq!(preview.size, (full.image.w, full.image.h));
        assert!(preview.image.pixels.iter().all(|c| c >> 24 == 255));
        Ok(())
    }
}
