use crate::io;
use renart_core::{audio::*, Result};
use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Read},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Arc,
};
fn err(e: std::io::Error) -> String {
    e.to_string()
}
pub const MEDIA: &str =
    "*.wav;*.mp3;*.m4a;*.ogg;*.opus;*.aac;*.flac;*.aif;*.aiff;*.mp4;*.mov;*.webm";
fn ffmpeg() -> Result<Command> {
    let exe = "ffmpeg.exe";
    let path=std::iter::once(std::env::current_exe().map_err(err)?.with_file_name(exe)).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).filter(|p|p.is_absolute()).map(|p|p.join(exe))).find(|p|p.is_file()).ok_or("This format needs FFmpeg on PATH or beside RenART-Audio.exe. PCM WAV works without FFmpeg.")?;
    let mut cmd = Command::new(path);
    cmd.creation_flags(0x08000000)
        .args(["-nostdin", "-v", "error", "-xerror", "-threads", "2"])
        .stdin(Stdio::null());
    Ok(cmd)
}
pub fn import(p: &Path, room: usize) -> Result<Arc<Source>> {
    if room == 0 {
        return Err("Session audio capacity reached.".into());
    }
    let name = p.file_stem().unwrap_or_default().to_string_lossy();
    let ext = io::extension(p);
    if ext == "wav" {
        return read_wav(BufReader::new(File::open(p).map_err(err)?), &name, room).map_err(err);
    }
    if !MEDIA.split(';').any(|x| x.trim_start_matches("*.") == ext) {
        return Err("Open a RAUDIO project or import a supported audio file.".into());
    }
    if !p.is_file() {
        return Err("The media file was not found.".into());
    }
    let mut proc = ffmpeg()?
        .args([
            "-protocol_whitelist",
            "file",
            "-format_whitelist",
            "mp3,flac,ogg,aiff,aac,mov,mp4,m4a,3gp,3g2,mj2,matroska,webm",
            "-i",
        ])
        .arg(p)
        .args([
            "-map", "0:a:0", "-ar", "48000", "-ac", "2", "-f", "s16le", "pipe:1",
        ])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(err)?;
    let mut stream = proc.stdout.take().unwrap();
    let mut samples = vec![];
    let mut buffer = [0; 65536];
    let mut n = 0;
    let result = loop {
        match stream.read(&mut buffer[n..]) {
            Ok(0) => {
                break if n == 0 {
                    Ok(())
                } else {
                    Err("Incomplete audio frame.".into())
                }
            }
            Ok(k) => {
                n += k;
                if samples.len() + n / 4 > room {
                    break Err("This file exceeds the remaining session capacity.".into());
                }
                samples.extend(buffer[..n].as_chunks::<4>().0.iter().map(|b| {
                    [
                        i16::from_le_bytes([b[0], b[1]]),
                        i16::from_le_bytes([b[2], b[3]]),
                    ]
                }));
                buffer.copy_within(n / 4 * 4..n, 0);
                n %= 4;
            }
            Err(e) => break Err(err(e)),
        }
    };
    if result.is_err() {
        let _ = proc.kill();
    }
    let status = proc.wait().map_err(err)?;
    result?;
    if !status.success() {
        return Err("FFmpeg could not decode the first audio stream.".into());
    }
    Source::new(&name, samples)
}
pub fn open(p: &Path) -> Result<Session> {
    read_session(BufReader::new(File::open(p).map_err(err)?)).map_err(err)
}
pub fn save(s: &Session, p: &Path) -> Result<()> {
    if io::extension(p) != "raudio" {
        return Err("Use a .raudio filename.".into());
    }
    io::atomic(p, |tmp| {
        write_session(s, BufWriter::new(File::create(tmp).map_err(err)?)).map_err(err)
    })
}
fn bounce(s: &Session, p: &Path, kind: &str, range: Option<(usize, usize)>) -> Result<bool> {
    let (start, end) = range.unwrap_or((0, s.duration()));
    let levels = if kind == "wav" {
        write_range(s, start, end, BufWriter::new(File::create(p).map_err(err)?)).map_err(err)?
    } else {
        let mut cmd = ffmpeg()?;
        cmd.args(["-f", "wav", "-i", "pipe:0"]);
        match kind {
            "mp3" => cmd.args(["-c:a", "libmp3lame", "-b:a", "256k"]),
            "flac" => cmd.args(["-c:a", "flac"]),
            _ => return Err("Choose WAV, FLAC or MP3.".into()),
        };
        let mut proc = cmd
            .args(["-f", kind, "-y"])
            .arg(p)
            .stdin(Stdio::piped())
            .spawn()
            .map_err(err)?;
        let result = write_range(s, start, end, BufWriter::new(proc.stdin.take().unwrap()));
        if !proc.wait().map_err(err)?.success() {
            return Err(
                "FFmpeg could not encode this mix. Check disk space and available codecs.".into(),
            );
        }
        result.map_err(err)?
    };
    Ok(levels.output.iter().any(|v| *v > 1.))
}
pub fn export(s: &Session, p: &Path, ext: &str) -> Result<String> {
    export_section(s, p, ext, None)
}
pub fn export_section(
    s: &Session,
    p: &Path,
    ext: &str,
    range: Option<(usize, usize)>,
) -> Result<String> {
    if s.end() == 0 {
        return Err("Add audio before exporting.".into());
    }
    let mut clipped = false;
    if ext == "stems" {
        clipped = stems(s, p)?
    } else {
        if io::extension(p) != ext {
            return Err(format!("Choose a .{ext} output file."));
        }
        io::atomic(p, |tmp| {
            clipped = bounce(s, tmp, ext, range)?;
            Ok(())
        })?;
    }
    Ok(if clipped {
        "Exported with clipping. Reduce gain and export again."
    } else {
        "Export complete"
    }
    .into())
}
// Print full channel strips from time zero. A fresh directory keeps existing media intact.
fn stems(s: &Session, dir: &Path) -> Result<bool> {
    fs::create_dir(dir).map_err(|e| format!("Choose a new folder name for stems. {e}"))?;
    let mut rpp = format!(
        "<REAPER_PROJECT 0.1 \"7.0\" 0\n  TEMPO {} 4 4\n  SAMPLERATE 48000 1 0\n",
        s.bpm
    );
    let mut lof = String::new();
    let mut clipped = false;
    for (i, t) in s
        .tracks
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.clips.is_empty())
    {
        let mut t = t.clone();
        t.mute = false;
        t.solo = false;
        let name = t.name.replace(['"', '<', '>'], " ");
        let session = Session {
            tracks: vec![t],
            master: 0,
            bpm: s.bpm,
        };
        let file = format!("Track-{:02}.wav", i + 1);
        let f = dir.join(&file);
        File::create_new(&f).map_err(err)?;
        clipped |= bounce(&session, &f, "wav", None)?;
        let time = session.duration() as f64 / RATE as f64;
        rpp+=&format!("  <TRACK\n    NAME \"{name}\"\n    <ITEM\n      POSITION 0\n      LENGTH {time:.9}\n      <SOURCE WAVE\n        FILE \"{file}\"\n      >\n    >\n  >\n");
        lof += &format!("file \"{file}\" offset 0\n");
    }
    rpp += ">\n";
    fs::write(dir.join("Mix.rpp"), rpp).map_err(err)?;
    fs::write(dir.join("Mix.lof"), lof).map_err(err)?;
    Ok(clipped)
}
pub fn render(input: &Path, dest: &Path) -> Result<()> {
    if dest.try_exists().map_err(err)? {
        return Err("Destination already exists.".into());
    }
    let mut s = Session::default();
    if input == Path::new("--example") {
        s = after_hours()
    } else if io::extension(input) == "raudio" {
        s = open(input)?
    } else {
        s.tracks[0]
            .clips
            .push(Clip::new(import(input, CAPACITY)?, 0))
    }
    let kind = io::extension(dest);
    if kind == "raudio" {
        save(&s, dest)
    } else if kind == "stems" {
        export(&s, dest, "stems").map(|_| ())
    } else {
        export(&s, dest, &kind).map(|_| ())
    }
}
pub fn choose_export(h: isize, x: i32, y: i32) -> Option<(PathBuf, &'static str)> {
    let idx = crate::win::popup(
        h,
        x,
        y,
        &[
            "Stereo WAV    ·    48 kHz",
            "FLAC    ·    FFmpeg",
            "MP3    ·    256 kbps    ·    FFmpeg",
            "Full track stems + REAPER and Audacity files…",
        ],
    )?;
    let ext = ["wav", "flac", "mp3", "stems"][idx];
    let p = io::choose(h, true, if idx == 3 { "frames" } else { ext })?;
    Some((p, ext))
}
