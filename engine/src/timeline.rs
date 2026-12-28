//! Non-destructive cuts. All intervals are half-open, in 30 fps sequence frames.
use crate::Result;
use std::{
    fmt::Write,
    path::{Path, PathBuf},
};

pub const FPS: i32 = 30;
pub const MAX: i32 = FPS * 60 * 60 * 6;
pub const LIMIT: usize = 40;
pub const FORMATS: [(i32, i32); 4] = [(1920, 1080), (1080, 1920), (1080, 1080), (1280, 720)];
pub fn tc(n: i32) -> String {
    format!(
        "{:02}:{:02}:{:02}:{:02}",
        n / 108000,
        n / 1800 % 60,
        n / 30 % 60,
        n % 30
    )
}
fn frames(s: &str) -> Result<i32> {
    let bad = "Expected a 30 fps non-drop timecode";
    let v = s
        .split(':')
        .map(|p| p.parse::<u32>())
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|_| bad)?;
    if v.len() != 4 || v[0] > 23 || v[1] >= 60 || v[2] >= 60 || v[3] >= 30 {
        return Err(bad.into());
    }
    Ok((((v[0] * 60 + v[1]) * 60 + v[2]) * 30 + v[3]) as i32)
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shot {
    pub path: PathBuf,
    /// Offset for overlay and music. Primary cuts are consecutive.
    pub at: i32,
    pub src: i32,
    pub len: i32,
    /// Audio level in percent, or opacity for the overlay.
    pub gain: i16,
}
impl Shot {
    pub fn new(path: PathBuf, len: i32) -> Self {
        Self {
            path,
            len,
            at: 0,
            src: 0,
            gain: 100,
        }
    }
    pub fn name(&self) -> &str {
        self.path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Media")
    }
    pub fn trim(&mut self, left: bool, delta: i32, duration: i32, anchored: bool) {
        if left {
            let n = delta.clamp(
                -self.src.min(if anchored { self.at } else { MAX }),
                self.len - 1,
            );
            self.src += n;
            self.len -= n;
            if anchored {
                self.at += n
            }
        } else {
            self.len = (self.len + delta).clamp(1, (duration - self.src).max(1))
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Track {
    Cut(usize),
    Art,
    Bed,
}
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Sequence {
    pub clips: Vec<Shot>,
    pub art: Option<Shot>,
    pub bed: Option<Shot>,
    pub format: usize,
}
impl Sequence {
    pub fn total(&self) -> i32 {
        self.start(self.clips.len())
    }
    pub fn start(&self, i: usize) -> i32 {
        self.clips.iter().take(i).map(|s| s.len).sum()
    }
    pub fn get(&self, t: Track) -> Option<&Shot> {
        match t {
            Track::Art => self.art.as_ref(),
            Track::Bed => self.bed.as_ref(),
            Track::Cut(i) => self.clips.get(i),
        }
    }
    pub fn get_mut(&mut self, t: Track) -> Option<&mut Shot> {
        match t {
            Track::Art => self.art.as_mut(),
            Track::Bed => self.bed.as_mut(),
            Track::Cut(i) => self.clips.get_mut(i),
        }
    }
    pub fn shots(&self) -> impl Iterator<Item = &Shot> {
        self.clips.iter().chain(&self.art).chain(&self.bed)
    }
    pub fn locate(&self, mut f: i32) -> Option<(usize, i32)> {
        for (i, s) in self.clips.iter().enumerate() {
            if (0..s.len).contains(&f) {
                return Some((i, f));
            }
            f -= s.len
        }
        None
    }
    pub fn split(&mut self, f: i32) -> Result<usize> {
        let (i, n) = self
            .locate(f)
            .filter(|(_, n)| *n > 0)
            .ok_or("Move the playhead inside a clip to split it.")?;
        if self.clips.len() >= LIMIT {
            return Err("This preview supports 40 primary clips.".into());
        }
        let mut tail = self.clips[i].clone();
        tail.src += n;
        tail.len -= n;
        self.clips[i].len = n;
        self.clips.insert(i + 1, tail);
        Ok(i + 1)
    }
    pub fn validate(&self) -> Result<()> {
        if self.format >= FORMATS.len() || self.clips.len() > LIMIT {
            return Err("Invalid format or too many clips".into());
        }
        for s in self.shots() {
            if !(0..MAX).contains(&s.at)
                || !(0..MAX).contains(&s.src)
                || !(1..=MAX).contains(&s.len)
                || s.len + s.src > MAX
                || !(0..=200).contains(&s.gain)
                || !s
                    .path
                    .to_str()
                    .is_some_and(|p| !p.is_empty() && !p.chars().any(char::is_control))
            {
                return Err("Invalid clip range, gain or path".into());
            }
        }
        if self.total() > MAX
            || self.clips.iter().any(|s| s.at != 0)
            || self
                .art
                .as_ref()
                .is_some_and(|s| s.gain > 100 || s.src != 0)
        {
            return Err("Unsupported track settings or sequence longer than six hours".into());
        }
        Ok(())
    }
    pub fn encode(&self) -> Result<String> {
        self.validate()?;
        let mut out = format!("RenART-Video-1\t{}\n", self.format);
        for (key, s) in self
            .clips
            .iter()
            .map(|s| ("V1", s))
            .chain(self.art.iter().map(|s| ("V2", s)))
            .chain(self.bed.iter().map(|s| ("A2", s)))
        {
            writeln!(
                out,
                "{key}\t{}\t{}\t{}\t{}\t{}",
                s.at,
                s.src,
                s.len,
                s.gain,
                s.path.display()
            )
            .unwrap()
        }
        Ok(out)
    }
    pub fn decode(input: &str) -> Result<Self> {
        let bad = "Invalid RenART Video project";
        let mut lines = input.lines();
        let format = lines
            .next()
            .and_then(|l| l.strip_prefix("RenART-Video-1\t"))
            .and_then(|v| v.parse().ok())
            .ok_or(bad)?;
        let mut q = Self {
            format,
            ..Self::default()
        };
        for line in lines {
            let v: Vec<_> = line.split('\t').collect();
            if v.len() != 6 {
                return Err(bad.into());
            }
            let num = |n: usize| v[n].parse::<i32>().map_err(|_| bad);
            let s = Shot {
                path: v[5].into(),
                at: num(1)?,
                src: num(2)?,
                len: num(3)?,
                gain: v[4].parse().map_err(|_| bad)?,
            };
            match v[0] {
                "V1" if q.clips.len() < LIMIT => q.clips.push(s),
                "V2" if q.art.is_none() => q.art = Some(s),
                "A2" if q.bed.is_none() => q.bed = Some(s),
                _ => return Err(bad.into()),
            }
        }
        q.validate()?;
        Ok(q)
    }
    /// CMX 3600 picture cuts. File comments preserve local source references.
    pub fn edl(&self) -> Result<String> {
        self.validate()?;
        let mut out = "TITLE: RenART Video\r\nFCM: NON-DROP FRAME\r\n".to_string();
        for (i, s) in self.clips.iter().enumerate() {
            let n = i + 1;
            let at = self.start(i);
            write!(out,"\r\n{n:03}  R{n:07} V     C        {} {} {} {}\r\n* FROM CLIP NAME: {}\r\n* SOURCE FILE: {}\r\n",tc(s.src),tc(s.src+s.len),tc(at),tc(at+s.len),s.name(),s.path.display()).unwrap()
        }
        Ok(out)
    }
    pub fn read_edl(input: &str, dir: &Path) -> Result<Self> {
        let mut q = Self::default();
        let bad =
            "Expected consecutive CMX picture cuts, 30 fps non-drop, with source file comments.";
        let mut record = None;
        for l in input.lines().map(str::trim).filter(|s| !s.is_empty()) {
            if l.starts_with("TITLE:") || l == "FCM: NON-DROP FRAME" {
                continue;
            }
            if let Some(comment) = l.strip_prefix('*') {
                if let Some(s) = q.clips.last_mut() {
                    let l = comment.trim();
                    if let Some(p) = l.strip_prefix("SOURCE FILE:").or_else(|| {
                        l.strip_prefix("FROM CLIP NAME:")
                            .filter(|_| s.path.as_os_str().is_empty())
                    }) {
                        let p = p.trim();
                        if p.is_empty() {
                            return Err(bad.into());
                        }
                        s.path = dir.join(p)
                    }
                }
                continue;
            }
            let p = l.split_whitespace().collect::<Vec<_>>();
            if p.len() != 8
                || p[0].parse::<usize>().is_err()
                || p[2] != "V"
                || p[3] != "C"
                || q.clips.len() >= LIMIT
            {
                return Err(bad.into());
            }
            let src = frames(p[4])?;
            let len = frames(p[5])? - src;
            let at = frames(p[6])?;
            let end = frames(p[7])?;
            if len <= 0 || end - at != len || record.is_some_and(|r| r != at) {
                return Err(bad.into());
            }
            record = Some(end);
            q.clips.push(Shot {
                src,
                ..Shot::new(PathBuf::new(), len)
            })
        }
        if q.clips.is_empty() {
            return Err(bad.into());
        }
        q.validate()?;
        Ok(q)
    }
    pub fn otio(&self) -> Result<String> {
        self.validate()?;
        let mut body = String::new();
        for (i, s) in self.clips.iter().enumerate() {
            let path = s.path.to_string_lossy().replace('\\', "/");
            let url: String = path
                .bytes()
                .map(|b| {
                    if b.is_ascii_alphanumeric() || b"-._~/:".contains(&b) {
                        (b as char).to_string()
                    } else {
                        format!("%{b:02X}")
                    }
                })
                .collect();
            let url = if s.path.is_absolute() {
                format!("file:///{}", url.trim_start_matches('/'))
            } else {
                url
            };
            let name = s.name().replace('\\', "\\\\").replace('"', "\\\"");
            let (start, len) = (s.src, s.len);
            if i != 0 {
                body.push(',')
            }
            write!(body,r#"{{"OTIO_SCHEMA":"Clip.2","name":"{name}","source_range":{{"OTIO_SCHEMA":"TimeRange.1","start_time":{{"OTIO_SCHEMA":"RationalTime.1","value":{start},"rate":30}},"duration":{{"OTIO_SCHEMA":"RationalTime.1","value":{len},"rate":30}}}},"media_references":{{"DEFAULT_MEDIA":{{"OTIO_SCHEMA":"ExternalReference.1","target_url":"{url}"}}}},"active_media_reference_key":"DEFAULT_MEDIA"}}"#).unwrap()
        }
        Ok(format!(
            r#"{{"OTIO_SCHEMA":"Timeline.1","name":"RenART Video","tracks":{{"OTIO_SCHEMA":"Stack.1","children":[{{"OTIO_SCHEMA":"Track.1","kind":"Video","name":"V1","children":[{body}]}}]}}}}"#
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edits_preserve_frames() {
        let mut s = Sequence::default();
        s.clips.push(Shot::new("shot.mp4".into(), 300));
        s.clips[0].trim(true, 27, 300, false);
        assert!(s.split(0).is_err());
        s.split(59).unwrap();
        assert_eq!(s.locate(59), Some((1, 0)));
        assert_eq!(s.clips[1].src, 86);
        assert_eq!(s.total(), 273);
        s.clips[0].trim(false, -1000, 300, false);
        assert_eq!(s.start(1), 1);
        let mut music = Shot {
            at: 7,
            src: 35,
            ..Shot::new("theme.wav".into(), 300)
        };
        music.trim(true, -10, 500, true);
        assert_eq!((music.at, music.src, music.len), (0, 28, 307))
    }
    #[test]
    fn format_round_trip() {
        let mut q = Sequence::default();
        q.clips.push(Shot::new("a b.mp4".into(), 98));
        q.split(33).unwrap();
        assert_eq!(
            Sequence::read_edl(&q.edl().unwrap(), Path::new("")).unwrap(),
            q
        );
        assert!(q.otio().unwrap().contains("a%20b.mp4"));
        q.art = Some(Shot {
            gain: 60,
            at: 5,
            ..Shot::new("星.psd".into(), 35)
        });
        q.bed = Some(Shot::new("sound.wav".into(), 55));
        assert_eq!(Sequence::decode(&q.encode().unwrap()).unwrap(), q);
        assert!(Sequence::read_edl("FCM: DROP FRAME", Path::new(".")).is_err());
        assert!(Sequence::decode("RenART-Video-1\t0\nV1\t0\t-1\t30\t0\ta").is_err())
    }
}
