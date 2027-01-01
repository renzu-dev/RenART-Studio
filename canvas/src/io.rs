use crate::win::*;
use renart_core::{project, Document, Image, Result};
#[cfg(windows)]
use std::os::windows::ffi::OsStringExt;
use std::{
    ffi::OsString,
    fs,
    io::{BufReader, BufWriter},
    mem::{size_of, zeroed},
    path::{Path, PathBuf},
};
#[cfg(windows)]
const ARGB: i32 = 0x26200a;
#[cfg(target_os = "linux")]
pub struct Codecs;
#[cfg(target_os = "linux")]
impl Codecs {
    pub fn start() -> Result<Self> {
        Ok(Self)
    }
}
#[cfg(windows)]
pub struct Codecs(usize);
#[cfg(windows)]
impl Codecs {
    pub fn start() -> Result<Self> {
        unsafe {
            let mut token = 0;
            if GdiplusStartup(
                &mut token,
                &GdiStart {
                    ver: 1,
                    callback: 0,
                    no_thread: 0,
                    no_codec: 1,
                },
                0,
            ) != 0
            {
                return Err("Could not initialize image processing.".into());
            }
            Ok(Self(token))
        }
    }
}
#[cfg(windows)]
impl Drop for Codecs {
    fn drop(&mut self) {
        unsafe { GdiplusShutdown(self.0) }
    }
}
#[cfg(windows)]
struct Bitmap(H);
#[cfg(windows)]
impl Drop for Bitmap {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                GdipDisposeImage(self.0);
            }
        }
    }
}
#[cfg(windows)]
fn pixels(b: Bitmap) -> Result<Image> {
    unsafe {
        let mut w = 0;
        let mut h = 0;
        if GdipGetImageWidth(b.0, &mut w) != 0 || GdipGetImageHeight(b.0, &mut h) != 0 {
            return Err("Invalid image.".into());
        }
        let mut out = Image::new(w, h, 0)?;
        let mut data: Bits = zeroed();
        if GdipBitmapLockBits(b.0, &rect(0, 0, w as i32, h as i32), 1, ARGB, &mut data) != 0 {
            return Err("Could not convert this image to RGB.".into());
        }
        let px = out.data();
        for y in 0..h as usize {
            let src = data.scan.offset(data.stride as isize * y as isize);
            std::ptr::copy_nonoverlapping(
                src,
                px.as_mut_ptr().add(y * w as usize).cast(),
                w as usize * 4,
            );
        }
        GdipBitmapUnlockBits(b.0, &mut data);
        Ok(out)
    }
}
#[cfg(windows)]
pub fn load(path: &Path) -> Result<Image> {
    unsafe {
        let mut b = Bitmap(0);
        if GdipCreateBitmapFromFile(wide(path).as_ptr(), &mut b.0) != 0 {
            return Err("Could not load this image. Try a PNG, JPEG or BMP.".into());
        }
        pixels(b)
    }
}
#[cfg(windows)]
pub fn paste(hwnd: H) -> Result<Image> {
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return Err("The clipboard is busy.".into());
        }
        let mut b = Bitmap(0);
        let bitmap = GetClipboardData(2);
        let ok = bitmap != 0 && GdipCreateBitmapFromHBITMAP(bitmap, 0, &mut b.0) == 0;
        CloseClipboard();
        if !ok {
            return Err("Copy a bitmap or screenshot to the clipboard first.".into());
        }
        pixels(b)
    }
}
#[cfg(windows)]
fn export_to(image: &Image, file: &Path, jpeg: bool, tiff: bool) -> Result<()> {
    unsafe {
        let mut b = Bitmap(0);
        let pixels;
        let data = if jpeg && image.pixels.iter().any(|p| *p >> 24 != 255) {
            pixels = image
                .pixels
                .iter()
                .map(|p| renart_core::composite(0xffffffff, *p, 255, renart_core::Blend::Normal))
                .collect::<Vec<_>>();
            pixels.as_ptr()
        } else {
            image.pixels.as_ptr()
        };
        if GdipCreateBitmapFromScan0(
            image.w as i32,
            image.h as i32,
            image.w as i32 * 4,
            ARGB,
            data,
            &mut b.0,
        ) != 0
        {
            return Err("Could not prepare image.".into());
        }
        let id = [
            if jpeg {
                0x557cf401
            } else if tiff {
                0x557cf405
            } else {
                0x557cf406
            },
            0x11d31a04,
            0x0000739a,
            0x2ef31ef8,
        ];
        // One GDI+ EncoderQuality ULONG. The nested struct preserves x64 alignment.
        #[repr(C)]
        struct Parameter {
            guid: [u32; 4],
            count: u32,
            kind: u32,
            value: *const u32,
        }
        #[repr(C)]
        struct Parameters {
            count: u32,
            param: Parameter,
        }
        let quality = 95;
        let settings = Parameters {
            count: 1,
            param: Parameter {
                guid: [0x1d5be4b5, 0x452dfa4a, 0xb35ddd9c, 0xebe70551],
                count: 1,
                kind: 4,
                value: &quality,
            },
        };
        let params = if jpeg { &settings as *const _ as H } else { 0 };
        if GdipSaveImageToFile(b.0, wide(file).as_ptr(), id.as_ptr(), params) != 0 {
            return Err("Could not write image. Check the destination folder.".into());
        }
        drop(b);
        Ok(())
    }
}
pub fn extension(path: &Path) -> String {
    path.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
// Never write partial data over a user's previous project.
pub fn atomic(path: &Path, write: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let mut temp = path.to_owned();
    temp.set_extension(format!("{}.{}.tmp", extension(path), std::process::id()));
    let f = fs::File::create_new(&temp).map_err(|e| e.to_string())?;
    drop(f);
    let result = write(&temp).and_then(|_| fs::rename(&temp, path).map_err(|e| e.to_string()));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
pub fn export(image: &Image, path: &Path) -> Result<()> {
    let jpg = match extension(path).as_str() {
        "jpg" | "jpeg" => true,
        "png" | "tif" | "tiff" => false,
        _ => return Err("Use PNG, JPEG or TIFF.".into()),
    };
    atomic(path, |tmp| {
        export_to(
            image,
            tmp,
            jpg,
            matches!(extension(path).as_str(), "tif" | "tiff"),
        )
    })
}
pub fn save(doc: &Document, path: &Path) -> Result<()> {
    if extension(path) == "psd" {
        return atomic(path, |tmp| {
            renart_core::psd::write(
                BufWriter::new(fs::File::create(tmp).map_err(|e| e.to_string())?),
                doc,
            )
        });
    }
    if extension(path) != "lyr" {
        return Err("Use the .lyr extension to save an editable project.".into());
    }
    atomic(path, |tmp| {
        let f = fs::File::create(tmp).map_err(|e| e.to_string())?;
        project::write(doc, BufWriter::new(f)).map_err(|e| e.to_string())
    })
}
pub fn read_psd(path: &Path, merged: bool) -> Result<renart_core::psd::Import> {
    renart_core::psd::read(
        BufReader::new(fs::File::open(path).map_err(|e| e.to_string())?),
        merged,
    )
}
pub fn open(path: &Path) -> Result<Document> {
    if extension(path) == "psd" {
        return Ok(read_psd(path, false)?.doc);
    }
    let f = fs::File::open(path).map_err(|e| e.to_string())?;
    project::read(BufReader::new(f), crate::draw::text_image)
}
pub fn choose(hwnd: H, save: bool, ext: &str) -> Option<PathBuf> {
    unsafe {
        let mut raw = vec![0u16; 32768];
        let mut d: Dialog = zeroed();
        let filter = wide(match ext {
            "layout"=>"RenART Layout and InDesign exchange\0*.rlayout;*.idml\0RenART publication\0*.rlayout\0IDML package\0*.idml\0",
            "rlayout"=>"RenART publication\0*.rlayout\0",
            "place"=>"Artwork and text\0*.psd;*.lyr;*.png;*.jpg;*.jpeg;*.tif;*.tiff;*.bmp;*.txt\0",
            "scene"=>"3D scenes and models\0*.r3d;*.glb;*.gltf;*.obj\0RenART 3D\0*.r3d\0",
              "r3d"=>"RenART 3D project\0*.r3d\0",
              "glb"=>"Binary glTF\0*.glb\0",
              "gltf"=>"Embedded glTF\0*.gltf\0",
              "obj"=>"Wavefront OBJ\0*.obj\0",
              "audio"=>"Audio sessions and media\0*.raudio;*.wav;*.mp3;*.m4a;*.flac;*.aac;*.ogg;*.opus;*.aiff;*.mp4;*.mov;*.webm\0RenART Audio\0*.raudio\0",
              "raudio"=>"RenART Audio session\0*.raudio\0",
              "wav"=>"Stereo WAV\0*.wav\0",
              "flac"=>"FLAC audio\0*.flac\0",
              "mp3"=>"MP3 audio\0*.mp3\0",
              "vector"=>"Vector and artwork\0*.svg;*.psd;*.lyr;*.png;*.jpg;*.jpeg;*.tif;*.tiff;*.bmp\0SVG illustration\0*.svg\0",
            "pdf"=>"Portable Document Format\0*.pdf\0",
            "ranim" if save=>"RenART Animation project\0*.ranim\0",
            "ranim"=>"Animation and artwork\0*.ranim;*.psd;*.lyr;*.png;*.jpg;*.jpeg;*.tif;*.tiff;*.bmp\0Animation projects\0*.ranim\0",
            "apng"=>"Animated PNG\0*.apng\0",
            "frames"=>"New PNG sequence folder\0*.*\0",
            "rvideo"=>"RenART Video project\0*.rvideo\0",
            "video"=>"RenART Video or CMX edits\0*.rvideo;*.edl\0Movies and images\0*.mp4;*.mov;*.mkv;*.avi;*.webm;*.m4v;*.png;*.jpg;*.jpeg;*.psd;*.lyr\0",
            "mp4"=>"H.264 movie (*.mp4)\0*.mp4\0",
            "edl"=>"CMX 3600 picture cuts (*.edl)\0*.edl\0",
            "rphoto"=>"RenART Photo catalog\0*.rphoto\0",
            "photo"=>"Photo catalogs and images\0*.rphoto;*.lyr;*.psd;*.png;*.jpg;*.jpeg;*.bmp;*.tif;*.tiff;*.dng;*.nef;*.cr2;*.cr3;*.arw;*.orf;*.rw2;*.raf;*.heic;*.webp\0",
            "lyr" if save => "Layered project (*.lyr)\0*.lyr\0",
            "lyr" => "Projects and images\0*.lyr;*.psd;*.png;*.jpg;*.jpeg;*.bmp\0Photoshop documents\0*.psd\0RenART projects\0*.lyr\0",
"psd"=>"Photoshop document\0*.psd\0",
"svg"=>"SVG illustration\0*.svg\0",
"xmp"=>"Camera Raw settings\0*.xmp\0",
"ora"=>"OpenRaster layers\0*.ora\0",
"json"=>"Lottie animation\0*.json\0",
"otio"=>"OpenTimelineIO timeline\0*.otio\0",
            "png" => "PNG image\0*.png\0",
            "jpg" => "JPEG image\0*.jpg;*.jpeg\0",
            _ => "Image files\0*.png;*.jpg;*.jpeg;*.bmp;*.psd\0",
        });
        let default = wide(ext);
        d.size = size_of::<Dialog>() as u32;
        d.owner = hwnd;
        d.filter = filter.as_ptr();
        d.index = 1;
        d.file = raw.as_mut_ptr();
        d.max = raw.len() as u32;
        d.flags = 0x800 | 8 | 0x80000 | if save { 2 } else { 0x1000 };
        if save {
            d.default = default.as_ptr()
        }
        let ok = if save {
            GetSaveFileNameW(&mut d)
        } else {
            GetOpenFileNameW(&mut d)
        };
        if ok == 0 {
            return None;
        }
        let n = raw.iter().position(|v| *v == 0)?;
        Some(PathBuf::from(OsString::from_wide(&raw[..n])))
    }
}
pub fn color(hwnd: H, previous: u32, palette: &mut [u32; 16]) -> Option<u32> {
    unsafe {
        let mut d: Color = zeroed();
        d.size = size_of::<Color>() as u32;
        d.owner = hwnd;
        d.custom = palette.as_mut_ptr();
        d.flags = 3;
        d.rgb = rgb(previous);
        if ChooseColorW(&mut d) != 0 {
            Some(rgb(d.rgb) | 0xff000000)
        } else {
            None
        }
    }
}

#[cfg(windows)]
fn memory_stream(data: &[u8]) -> Option<H> {
    static LIB: std::sync::OnceLock<H> = std::sync::OnceLock::new();
    unsafe {
        let h = *LIB.get_or_init(|| LoadLibraryExW(wide("shlwapi.dll").as_ptr(), 0, 0x800));
        let p = GetProcAddress(h, c"SHCreateMemStream".as_ptr().cast());
        if p.is_null() {
            return None;
        }
        let open: unsafe extern "system" fn(*const u8, u32) -> H = std::mem::transmute(p);
        Some(open(data.as_ptr(), data.len() as u32))
    }
}
pub fn splash() -> Result<Image> {
    // The stream is owned until GDI+ has released the decoded image.
    memory_image(include_bytes!("../assets/kingfisher.jpg"))
}
#[cfg(windows)]
pub fn memory_image(bytes: &[u8]) -> Result<Image> {
    unsafe {
        let stream = memory_stream(bytes).unwrap_or(0);
        if stream == 0 {
            return Err("Splash unavailable".into());
        }
        let mut b = Bitmap(0);
        let status = GdipCreateBitmapFromStream(stream, &mut b.0);
        let result = if status == 0 {
            pixels(b)
        } else {
            drop(b);
            Err("Unable to decode artwork.".into())
        };
        let table = *(stream as *const *const H);
        let release: unsafe extern "system" fn(H) -> u32 = std::mem::transmute(*table.add(2));
        release(stream);
        result
    }
}

#[cfg(target_os = "linux")]
include!("linux_image.rs");
