//! Media stays on disk. Commands use argument vectors and local files, never shell text.
use crate::{files, io};
use renart_core::{
    develop::resize,
    timeline::{Sequence, Shot, FORMATS, MAX},
    Image, Result,
};
use std::{
    fs,
    io::{BufRead, BufReader, Read},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, Receiver},
        Arc,
    },
    thread,
    time::Duration,
};
pub const MOVIES: &str = "*.mp4;*.mov;*.m4v;*.mkv;*.avi;*.webm;*.mts;*.m2ts;*.mpg;*.mpeg";
pub const STILLS: &str = "*.jpg;*.jpeg;*.png;*.tiff;*.tif;*.bmp;*.lyr;*.psd";
pub const MUSIC: &str = "*.wav;*.mp3;*.m4a;*.flac;*.aac;*.ogg;*.opus";
pub const NEED:&str="RenART Video uses FFmpeg and FFprobe. Install a full Windows FFmpeg build, then restart RenART. You can also put ffmpeg.exe and ffprobe.exe beside RenART-Video.exe. See VIDEO.md.";
fn tool(name: &str) -> Result<Command> {
    let bin = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name(name);
    let path = std::iter::once(bin)
        .chain(
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                .filter(|p| p.is_absolute())
                .map(|p| p.join(name)),
        )
        .find(|p| p.is_file())
        .ok_or(NEED)?;
    let mut c = Command::new(path);
    c.creation_flags(0x08000000)
        .stdin(Stdio::null())
        .args(["-v", "error"]);
    Ok(c)
}
pub fn installed() -> bool {
    tool("ffmpeg.exe").is_ok() && tool("ffprobe.exe").is_ok()
}
fn ff() -> Result<Command> {
    let mut c = tool("ffmpeg.exe")?;
    c.args([
        "-nostdin",
        "-filter_complex_threads",
        "3",
        "-filter_threads",
        "2",
    ]);
    Ok(c)
}
fn file_input(c: &mut Command, p: &Path) {
    c.args(["-protocol_whitelist", "file", "-threads", "2", "-i"])
        .arg(p);
}
fn run(c: &mut Command) -> Result<Vec<u8>> {
    let out = c.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "Media error. {}",
            String::from_utf8_lossy(&out.stderr)
                .chars()
                .take(380)
                .collect::<String>()
        ));
    }
    Ok(out.stdout)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Movie,
    Still,
    Sound,
}
#[derive(Clone)]
pub struct Asset {
    pub path: PathBuf,
    pub kind: Kind,
    pub duration: i32,
    pub audio: bool,
    pub size: (u32, u32),
    pub thumb: Option<Image>,
    pub peaks: Arc<Vec<u8>>,
    cache: Option<Arc<Cache>>,
}
struct Cache(PathBuf);
impl Drop for Cache {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
impl Asset {
    fn source(&self) -> &Path {
        self.cache
            .as_ref()
            .map(|c| c.0.as_path())
            .unwrap_or(&self.path)
    }
    #[cfg(test)]
    pub fn fixture(path: PathBuf, img: Image) -> Self {
        Self {
            path,
            kind: Kind::Still,
            size: (img.w, img.h),
            thumb: Some(resize(&img, 210)),
            audio: false,
            peaks: Arc::default(),
            duration: MAX,
            cache: None,
        }
    }
}
pub fn kind(p: &Path) -> Result<Kind> {
    for (s, k) in [
        (STILLS, Kind::Still),
        (MUSIC, Kind::Sound),
        (MOVIES, Kind::Movie),
    ] {
        if s.split(';').any(|v| v[2..] == io::extension(p)) {
            return Ok(k);
        }
    }
    Err(format!("Unsupported media type for {}.", files::name(p)))
}
fn raw(b: &[u8], w: i32, h: i32) -> Result<Image> {
    if b.len() != (w * h * 4) as usize {
        return Err("Unable to decode the requested frame.".into());
    }
    let mut img = Image::new(w as u32, h as u32, 0)?;
    for (p, bytes) in img.data().iter_mut().zip(b.as_chunks::<4>().0) {
        *p = u32::from_le_bytes(*bytes) | 0xff000000
    }
    Ok(img)
}
fn pts(frames: i32) -> String {
    format!("{:.9}", frames as f64 / 30.)
}
fn fit((w, h): (i32, i32)) -> String {
    format!("scale={w}:{h}:force_original_aspect_ratio=decrease:force_divisible_by=2,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1")
}
fn waveform(p: &Path, n: i32) -> Result<Vec<u8>> {
    // Downmix low-rate samples in a bounded stream instead of retaining decoded audio.
    let mut cmd = ff()?;
    file_input(&mut cmd, p);
    let mut child = cmd
        .args([
            "-vn",
            "-t",
            &pts(n),
            "-ar",
            "2000",
            "-ac",
            "1",
            "-f",
            "s16le",
            "pipe:1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut pipe = BufReader::new(child.stdout.take().unwrap());
    let mut data = vec![0u8; 2048];
    let mut buf = [0; 2];
    let mut i = 0u64;
    while pipe.read_exact(&mut buf).is_ok() {
        let x = (i * 2048 * 30 / (n as u64 * 2000)).min(2047) as usize;
        data[x] = data[x].max((i16::from_le_bytes(buf).unsigned_abs() / 129) as u8);
        i += 1
    }
    let _ = child.wait();
    Ok(data)
}
pub fn probe(path: PathBuf) -> Result<Asset> {
    let k = kind(&path)?;
    if !path.is_absolute() || path.to_string_lossy().starts_with(r"\\") || !path.is_file() {
        return Err(format!(
            "Can't find local media. Restore or relink {}",
            path.display()
        ));
    }
    let mut a = Asset {
        path,
        kind: k,
        duration: MAX,
        audio: false,
        size: (0, 0),
        thumb: None,
        cache: None,
        peaks: Arc::default(),
    };
    if k == Kind::Still {
        let src = if matches!(io::extension(&a.path).as_str(), "psd" | "lyr") {
            let im = io::open(&a.path)?.render();
            static N: AtomicUsize = AtomicUsize::new(0);
            let p = std::env::temp_dir().join(format!(
                "RenART-frame-{}-{}.png",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            fs::File::create_new(&p).map_err(|e| e.to_string())?;
            a.cache = Some(Arc::new(Cache(p.clone())));
            io::export(&im, &p)?;
            im
        } else {
            io::load(&a.path)?
        };
        a.thumb = Some(resize(&src, 220));
        a.size = (src.w, src.h);
        return Ok(a);
    }
    let mut probe = tool("ffprobe.exe")?;
    let bytes = run(probe
        .args([
            "-protocol_whitelist",
            "file",
            "-show_entries",
            "format=duration:stream=codec_type,width,height",
            "-of",
            "default=nw=1",
        ])
        .arg(&a.path))?;
    let report = String::from_utf8_lossy(&bytes);
    let val = |key: &str| {
        report
            .lines()
            .find_map(|s| s.strip_prefix(key))
            .unwrap_or("")
    };
    let seconds = val("duration=").parse::<f64>().unwrap_or(0.);
    a.duration = (seconds * 30.).round() as i32;
    a.audio = report.contains("codec_type=audio");
    a.size = (
        val("width=").parse().unwrap_or(0),
        val("height=").parse().unwrap_or(0),
    );
    if !(1..=MAX).contains(&a.duration)
        || k == Kind::Movie && a.size.0 == 0
        || k == Kind::Sound && !a.audio
    {
        return Err(format!(
            "No usable stream, unknown length or over six hours in {}",
            files::name(&a.path)
        ));
    }
    if k == Kind::Movie {
        let mut c = ff()?;
        c.args(["-ss", &pts((a.duration / 5).min(24))]);
        file_input(&mut c, &a.path);
        a.thumb = Some(raw(
            &run(c.args([
                "-vf",
                &fit((192, 108)),
                "-frames:v",
                "1",
                "-an",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "bgra",
                "pipe:1",
            ]))?,
            192,
            108,
        )?)
    }
    if a.audio {
        a.peaks = Arc::new(waveform(&a.path, a.duration)?)
    }
    Ok(a)
}
#[derive(Clone, Default)]
pub struct Plan {
    pub seq: Sequence,
    pub bin: Vec<Asset>,
}
impl Plan {
    pub fn find(&self, p: &Path) -> Result<&Asset> {
        self.bin
            .iter()
            .find(|a| a.path == p)
            .ok_or_else(|| format!("Missing media {}", files::name(p)))
    }
    pub fn verify(&self) -> Result<()> {
        self.seq.validate()?;
        for s in self.seq.shots() {
            let a = self.find(&s.path)?;
            if s.src + s.len > a.duration {
                return Err(format!("A trim exceeds the length of {}.", s.name()));
            }
        }
        if self
            .seq
            .clips
            .iter()
            .any(|s| kind(&s.path) == Ok(Kind::Sound))
            || self
                .seq
                .art
                .as_ref()
                .is_some_and(|s| kind(&s.path) != Ok(Kind::Still))
            || self
                .seq
                .bed
                .as_ref()
                .is_some_and(|s| kind(&s.path) != Ok(Kind::Sound))
        {
            return Err("Media is assigned to the wrong track.".into());
        }
        Ok(())
    }
    pub fn dims(&self) -> (i32, i32) {
        match self.seq.format {
            1 => (360, 640),
            2 => (512, 512),
            _ => (640, 360),
        }
    }
    /// The monitor and export share one graph. Only open clips intersecting this range.
    fn compose(&self, from: i32, count: i32, size: (i32, i32), mode: Mode) -> Result<Command> {
        self.verify()?;
        if from < 0 || count < 1 || from + count > self.seq.total() {
            return Err("Select a frame in the sequence.".into());
        }
        let mut c = ff()?;
        let mut graph = vec![];
        let mut videos = String::new();
        let mut audio = String::new();
        let mut inputs = 0;
        let mut input = |s: &Shot, seek: i32, n: i32| -> Result<usize> {
            let a = self.find(&s.path)?;
            if a.kind != Kind::Still {
                c.args(["-ss", &pts(seek), "-t", &pts(n + 3)])
            } else {
                c.args(["-framerate", "30"])
            };
            file_input(&mut c, a.source());
            inputs += 1;
            Ok(inputs - 1)
        };
        let mut cut = 0;
        let mut at = 0;
        let sound = mode != Mode::Picture;
        let picture = mode != Mode::Audio;
        let pcm = "aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo";
        for s in &self.seq.clips {
            let begin = at.max(from);
            let end = (at + s.len).min(from + count);
            let skip = begin - at;
            at += s.len;
            if begin >= end {
                continue;
            }
            let n = end - begin;
            let has = self.find(&s.path)?.audio && s.gain > 0;
            let index = if picture || has {
                input(s, s.src + skip, n)?
            } else {
                0
            };
            if picture {
                let pad = pts(n + 2);
                graph.push(format!("[{index}:v:0]setpts=PTS-STARTPTS,{},fps=30:start_time=0:round=up,tpad=stop_mode=clone:stop_duration={pad},trim=end_frame={n},setpts=N/(30*TB),format=yuv420p[v{cut}]",fit(size)));
                videos += &format!("[v{cut}]")
            }
            if sound {
                let src = if has {
                    format!("[{index}:a:0]{pcm},volume={},apad", s.gain as f32 / 100.)
                } else {
                    "anullsrc=r=48000:cl=stereo".into()
                };
                graph.push(format!(
                    "{src},atrim=end_sample={},asetpts=N/SR/TB[a{cut}]",
                    n * 1600
                ));
                audio += &format!("[a{cut}]")
            }
            cut += 1
        }
        if picture {
            graph.push(format!("{videos}concat=n={cut}:v=1:a=0[base]"));
            let mut dest = "[base]";
            if let Some(s) = &self.seq.art {
                let a = (s.at - from).max(0);
                let b = (s.at + s.len - from).min(count);
                if a < b && s.gain > 0 {
                    let index = input(s, 0, 1)?;
                    let (w, h) = size;
                    graph.push(format!("[{index}:v:0]format=rgba,scale={w}:{h}:force_original_aspect_ratio=decrease,setsar=1,colorchannelmixer=aa={:.3}[title]",s.gain as f32/100.));
                    graph.push(format!("[base][title]overlay=(W-w)/2:(H-h)/2:enable='between(n,{a},{})':eof_action=repeat[withtitle]",b-1));
                    dest = "[withtitle]"
                }
            }
            graph.push(format!("{dest}setpts=N/(30*TB)[picture]"))
        }
        if sound {
            graph.push(format!("{audio}concat=n={cut}:v=0:a=1[original]"));
            let mut dest = "[original]";
            if let Some(s) = &self.seq.bed {
                let begin = from.max(s.at);
                let n = (s.at + s.len).min(from + count) - begin;
                if n > 0 && s.gain > 0 {
                    let index = input(s, s.src + begin - s.at, n)?;
                    graph.push(format!("[{index}:a:0]{pcm},atrim=end_sample={},asetpts=N/SR/TB,volume={},adelay={}S:all=1[music]",n*1600,s.gain as f32/100.,(begin-from)*1600));
                    graph.push(
                        "[original][music]amix=inputs=2:duration=first:normalize=0[mixed]".into(),
                    );
                    dest = "[mixed]"
                }
            }
            graph.push(format!("{dest}anull[sound]"))
        }
        c.args(["-filter_complex", &graph.join(";")]);
        if picture {
            c.args(["-map", "[picture]", "-r", "30"]);
        }
        if sound {
            c.args(["-map", "[sound]"]);
        }
        Ok(c)
    }
    fn video(&self, from: i32, count: i32) -> Result<Command> {
        let mut c = self.compose(from, count, self.dims(), Mode::Picture)?;
        c.args(["-pix_fmt", "bgra", "-f", "rawvideo", "pipe:1"]);
        Ok(c)
    }
    pub fn frame(&self, f: i32) -> Result<Image> {
        let (w, h) = self.dims();
        raw(&run(&mut self.video(f, 1)?)?, w, h)
    }
    fn audio(&self, from: i32, n: i32) -> Result<Command> {
        let mut c = self.compose(from, n, self.dims(), Mode::Audio)?;
        c.args(["-ar", "48000", "-ac", "2", "-f", "s16le", "pipe:1"]);
        Ok(c)
    }
    pub fn export(&self, path: &Path, cancel: &AtomicBool, progress: &AtomicUsize) -> Result<()> {
        let target = path.canonicalize().ok();
        if io::extension(path) != "mp4"
            || self.bin.iter().any(|a| {
                a.path == path
                    || target
                        .as_ref()
                        .is_some_and(|p| a.path.canonicalize().as_ref().ok() == Some(p))
            })
        {
            return Err("Export to a new .mp4 file, separate from your sources.".into());
        }
        let n = self.seq.total();
        let mut c = self.compose(0, n, FORMATS[self.seq.format], Mode::Both)?;
        io::atomic(path, |tmp| {
            let mut child = c
                .args([
                    "-c:v",
                    "libx264",
                    "-preset",
                    "veryfast",
                    "-crf",
                    "18",
                    "-threads",
                    "5",
                    "-pix_fmt",
                    "yuv420p",
                    "-c:a",
                    "aac",
                    "-b:a",
                    "192k",
                    "-movflags",
                    "+faststart",
                    "-progress",
                    "pipe:1",
                    "-y",
                    "-f",
                    "mp4",
                ])
                .arg(tmp)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| e.to_string())?;
            let output = child.stdout.take().unwrap();
            let err = child.stderr.take().unwrap();
            let reader = thread::spawn(move || {
                let mut s = String::new();
                for l in BufReader::new(err)
                    .lines()
                    .map_while(std::result::Result::ok)
                {
                    if s.len() < 500 {
                        s.push_str(&l)
                    }
                }
                s
            });
            thread::scope(|scope| -> Result<()> {
                let reporter = scope.spawn(move || {
                    for line in BufReader::new(output)
                        .lines()
                        .map_while(std::result::Result::ok)
                    {
                        if let Some(num) = line
                            .strip_prefix("frame=")
                            .and_then(|l| l.trim().parse::<usize>().ok())
                        {
                            progress.store(num, Ordering::Relaxed)
                        }
                    }
                });
                loop {
                    if cancel.load(Ordering::Relaxed) {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err("Export cancelled.".into());
                    }
                    if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                        reporter.join().map_err(|_| "Export progress unavailable")?;
                        if status.success()
                            && tmp.metadata().is_ok_and(|m| m.len() > 0)
                            && progress.load(Ordering::Relaxed) == n as usize
                        {
                            return Ok(());
                        }
                        return Err(format!(
                            "Export failed. {}",
                            reader.join().unwrap_or_default()
                        ));
                    }
                    thread::sleep(Duration::from_millis(40))
                }
            })
        })
    }
}
#[derive(PartialEq, Eq)]
enum Mode {
    Picture,
    Audio,
    Both,
}
struct Pipe(Child);
impl Pipe {
    fn start(mut c: Command) -> Result<Self> {
        c.stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map(Self)
            .map_err(|e| e.to_string())
    }
    fn read(&mut self, b: &mut [u8]) -> Result<()> {
        self.0.stdout.as_mut().unwrap().read_exact(b).map_err(|_| {
            "Playback stopped early. Check the source file and FFmpeg build.".to_string()
        })
    }
}
impl Drop for Pipe {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
pub struct Packet {
    pub image: Image,
    pub samples: Box<[u8; 6400]>,
    pub frame: i32,
}
pub fn play(plan: Plan, start: i32, muted: bool) -> Result<Receiver<Result<Packet>>> {
    let n = plan.seq.total() - start;
    let (w, h) = plan.dims();
    let mut video = Pipe::start(plan.video(start, n)?)?;
    let mut audio = if muted {
        None
    } else {
        Some(Pipe::start(plan.audio(start, n)?)?)
    };
    let (tx, rx) = mpsc::sync_channel(4);
    thread::spawn(move || {
        let mut bytes = vec![0; (w * h * 4) as usize];
        for frame in start..start + n {
            let item = (|| {
                video.read(&mut bytes)?;
                let mut samples = Box::new([0; 6400]);
                if let Some(a) = audio.as_mut() {
                    a.read(&mut *samples)?
                }
                Ok(Packet {
                    frame,
                    samples,
                    image: raw(&bytes, w, h)?,
                })
            })();
            let error = item.is_err();
            if tx.send(item).is_err() || error {
                break;
            }
        }
    });
    Ok(rx)
}
