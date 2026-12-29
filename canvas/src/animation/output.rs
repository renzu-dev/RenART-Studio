use crate::{
    draw,
    exchange::{self, TemporaryPng},
    files, io,
};
use renart_core::{motion::Motion, Content, Document, Layer, Result};
use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Write},
    os::windows::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

pub fn open(p: &Path) -> Result<Motion> {
    if io::extension(p) == "ranim" {
        let f = File::open(p).map_err(|e| e.to_string())?;
        return Motion::load(BufReader::new(f), draw::text_image);
    }
    let mut doc = match io::extension(p).as_str() {
        "psd" | "lyr" => io::open(p)?,
        "jpg" | "jpeg" | "png" | "bmp" | "tif" | "tiff" => {
            let im = io::load(p)?;
            let mut d = Document::new(im.w, im.h)?;
            d.add(Layer::new(&files::name(p), Content::Raster(im)))?;
            d
        }
        _ => return Err("Choose an animation, PSD, LYR, PNG, JPEG, TIFF or BMP.".into()),
    };
    let mut a = Motion::new(doc.w, doc.h)?;
    for l in doc.layers.drain(..) {
        a.add(l)?
    }
    a.doc.active = doc.active;
    a.validate()?;
    Ok(a)
}
pub fn save(a: &Motion, p: &Path) -> Result<()> {
    if io::extension(p) != "ranim" {
        return Err("Save as a .ranim project.".into());
    }
    io::atomic(p, |tmp| {
        a.save(BufWriter::new(
            File::create(tmp).map_err(|e| e.to_string())?,
        ))
    })
}

#[derive(Default)]
pub struct Job {
    pub progress: AtomicUsize,
    pub cancel: AtomicBool,
}
impl Job {
    fn check(&self) -> Result<()> {
        if self.cancel.load(Ordering::Relaxed) {
            Err("Export cancelled.".into())
        } else {
            Ok(())
        }
    }
    fn done(&self, f: i32) {
        self.progress.store((f + 1) as usize, Ordering::Relaxed)
    }
    pub fn run(&self, a: &Motion, frame: i32, path: &Path) -> Result<()> {
        self.check()?;
        a.validate()?;
        if a.tracks.is_empty() {
            return Err("Add artwork before exporting.".into());
        }
        match io::extension(path).as_str() {
            "png" => io::export(&a.full(frame)?, path),
            "ora" => exchange::write(&a.snapshot(frame)?, path),
            "psd" => io::save(&a.snapshot(frame)?, path),
            "frames" => self.sequence(a, path),
            "mp4" => io::atomic(path, |tmp| self.movie(a, tmp)),
            "apng" | "json" => io::atomic(path, |tmp| {
                let mut out = BufWriter::new(File::create(tmp).map_err(|e| e.to_string())?);
                let scratch = TemporaryPng::create().map_err(|e| e.to_string())?;
                if io::extension(path) == "json" {
                    a.lottie(&mut out, |im| {
                        self.check().map_err(std::io::Error::other)?;
                        scratch.encode(im)
                    })
                    .map_err(|e| e.to_string())?
                } else {
                    self.apng(a, &mut out, &scratch)?;
                }
                self.check()?;
                out.flush().map_err(|e| e.to_string())
            }),
            _ => Err("Choose a supported export extension.".into()),
        }
    }
    fn sequence(&self, a: &Motion, path: &Path) -> Result<()> {
        fs::create_dir(path).map_err(|e| format!("Choose a new sequence folder. {e}"))?;
        let mut created = vec![];
        let result = (|| {
            for f in 0..a.frames {
                self.check()?;
                let p = path.join(format!("frame-{f:04}.png"));
                io::export(&a.full(f)?, &p)?;
                created.push(p);
                self.done(f)
            }
            self.check()
        })();
        if result.is_err() {
            for p in created {
                let _ = fs::remove_file(p);
            }
            let _ = fs::remove_dir(path);
        }
        result
    }
    fn movie(&self, a: &Motion, tmp: &Path) -> Result<()> {
        let local = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name("ffmpeg.exe");
        let exe=std::iter::once(local).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
            .filter(|d|d.is_absolute()).map(|d|d.join("ffmpeg.exe"))).find(|p|p.is_file())
            .ok_or("MP4 needs FFmpeg with libx264 on PATH or beside RenART-Animation.exe. Animated PNG works without it.")?;
        let mut child = Command::new(exe)
            .creation_flags(0x08000000)
            .args([
                "-v",
                "error",
                "-y",
                "-f",
                "rawvideo",
                "-pixel_format",
                "bgr24",
                "-video_size",
                &format!("{}x{}", a.doc.w, a.doc.h),
                "-framerate",
                &a.fps.to_string(),
                "-i",
                "pipe:0",
                "-an",
                "-vf",
                "pad=ceil(iw/2)*2:ceil(ih/2)*2",
                "-c:v",
                "libx264",
                "-preset",
                "veryfast",
                "-crf",
                "17",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
                "-f",
                "mp4",
            ])
            .arg(tmp)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut pipe = child.stdin.take().ok_or("Missing encoder input.")?;
        let result = (|| {
            let mut row = vec![0u8; a.doc.w as usize * 3];
            for f in 0..a.frames {
                self.check()?;
                let img = a.full(f)?;
                for pixels in img.pixels.chunks_exact(a.doc.w as usize) {
                    for (&px, b) in pixels.iter().zip(row.as_chunks_mut::<3>().0) {
                        for (shift, v) in [0, 8, 16].into_iter().zip(b) {
                            *v = ((((px >> shift) & 255) * (px >> 24) + 127) / 255) as u8
                        }
                    }
                    pipe.write_all(&row)
                        .map_err(|_| "FFmpeg failed. Check libx264 support and free space.")?;
                }
                self.done(f)
            }
            self.check()
        })();
        drop(pipe);
        if result.is_err() {
            let _ = child.kill();
        }
        let status = child.wait().map_err(|e| e.to_string())?;
        result?;
        self.check()?;
        if !status.success() {
            return Err("Could not finish the MP4.".into());
        }
        Ok(())
    }
    /// Reuse lossless PNG compression. Each full RGBA frame replaces the previous
    /// frame, including fully transparent pixels. No palette or matte is applied.
    fn apng(&self, a: &Motion, w: &mut impl Write, tmp: &TemporaryPng) -> Result<()> {
        let write = |w: &mut dyn Write, b: &[u8]| w.write_all(b).map_err(|e| e.to_string());
        write(w, b"\x89PNG\r\n\x1a\n")?;
        let mut seq = 0u32;
        for f in 0..a.frames {
            self.check()?;
            let bytes = tmp.encode(&a.full(f)?).map_err(|e| e.to_string())?;
            let mut rem = bytes.get(8..).ok_or("Missing PNG header")?;
            let mut has_data = false;
            while rem.len() >= 12 {
                let size = u32::from_be_bytes(rem[..4].try_into().unwrap()) as usize;
                let data = rem.get(8..8 + size).ok_or("Truncated PNG")?;
                match &rem[4..8] {
                    b"IHDR" => {
                        if data.len() != 13 || data[8..] != [8, 6, 0, 0, 0] {
                            return Err("Expected a 32-bit RGBA PNG.".into());
                        }
                        if f == 0 {
                            chunk(w, b"IHDR", data)?;
                            chunk(w, b"acTL", &[a.frames.to_be_bytes(), [0; 4]].concat())?;
                        }
                        let mut ctl = vec![];
                        ctl.extend(seq.to_be_bytes());
                        seq += 1;
                        ctl.extend(&data[..8]);
                        ctl.extend([0; 8]);
                        ctl.extend(1u16.to_be_bytes());
                        ctl.extend((a.fps as u16).to_be_bytes());
                        ctl.extend([0; 2]);
                        chunk(w, b"fcTL", &ctl)?
                    }
                    b"IDAT" => {
                        has_data = true;
                        if f == 0 {
                            chunk(w, b"IDAT", data)?
                        } else {
                            let mut payload = seq.to_be_bytes().to_vec();
                            seq += 1;
                            payload.extend(data);
                            chunk(w, b"fdAT", &payload)?
                        }
                    }
                    b"IEND" => break,
                    _ => (),
                }
                rem = rem.get(size + 12..).ok_or("Missing PNG checksum")?;
            }
            if !has_data {
                return Err("Empty PNG frame.".into());
            }
            self.done(f)
        }
        chunk(w, b"IEND", &[])
    }
}
fn chunk(w: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> Result<()> {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        std::array::from_fn(|i| {
            let mut n = i as u32;
            for _ in 0..8 {
                n = if n & 1 != 0 {
                    (n >> 1) ^ 0xedb88320
                } else {
                    n >> 1
                }
            }
            n
        })
    });
    let mut crc = !0u32;
    for byte in kind.iter().chain(data) {
        crc = (crc >> 8) ^ table[((crc as u8) ^ *byte) as usize]
    }
    for part in [
        &(data.len() as u32).to_be_bytes()[..],
        kind,
        data,
        &(!crc).to_be_bytes(),
    ] {
        w.write_all(part).map_err(|e| e.to_string())?
    }
    Ok(())
}
pub fn render(p: &Path, out: &Path) -> Result<()> {
    let _codec = io::Codecs::start()?;
    if out.exists() {
        return Err("Choose a new output path.".into());
    }
    let a = open(p)?;
    Job::default().run(&a, 0, out)
}
