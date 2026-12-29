//! Offline and real-time audio share the same sample clock and block mixer.
//! Source buffers are immutable. History and split clips only clone an Arc.
use crate::Result;
use std::{collections::HashSet, sync::Arc};
mod codec;
mod demo;
mod mix;
pub use codec::{read_session, read_wav, write_range, write_session, write_wav};
pub use demo::after_hours;
pub use mix::{Levels, Mixer};
pub const RATE: usize = 48000;
pub const TRACKS: usize = 24;
pub const CLIPS: usize = 512;
pub const END: usize = RATE * 3600;
pub const CAPACITY: usize = RATE * 1800;
pub type Frame = [i16; 2];
pub fn db(tenths: i16) -> f32 {
    10f32.powf(tenths as f32 / 200.)
}
pub fn quantize(x: f32) -> i16 {
    (x * 32768.).round() as i16
}

#[derive(Debug)]
pub struct Source {
    pub name: String,
    samples: Vec<Frame>,
    peaks: Vec<Vec<u16>>,
}
impl Source {
    pub fn new(name: &str, samples: Vec<Frame>) -> Result<Arc<Self>> {
        if samples.is_empty() || samples.len() > CAPACITY {
            return Err("Audio must contain between one frame and 30 minutes.".into());
        }
        let mut peaks: Vec<Vec<u16>> = vec![samples.chunks(128).map(peak).collect()];
        while peaks.last().unwrap().len() > 1 {
            peaks.push(
                peaks
                    .last()
                    .unwrap()
                    .chunks(8)
                    .map(|a| *a.iter().max().unwrap())
                    .collect(),
            );
        }
        Ok(Arc::new(Self {
            name: name.chars().filter(|c| !c.is_control()).take(100).collect(),
            samples,
            peaks,
        }))
    }
    pub fn frames(&self) -> usize {
        self.samples.len()
    }
    fn peak(&self, mut l: usize, mut r: usize) -> u16 {
        let mut v = 0;
        let mut step = 128;
        for (index, level) in self.peaks.iter().enumerate() {
            if r - l < step * 2 {
                break;
            }
            let a = l.div_ceil(step);
            let b = r / step;
            let ends = [l..a * step, b * step..r];
            for edge in ends {
                v = v.max(if step == 128 {
                    peak(&self.samples[edge])
                } else {
                    let size = step / 8;
                    *self.peaks[index - 1][edge.start / size..edge.end / size]
                        .iter()
                        .max()
                        .unwrap_or(&0)
                })
            }
            l = a * step;
            r = b * step;
            if b - a < 16 {
                return v.max(*level[a..b].iter().max().unwrap_or(&0));
            }
            step *= 8;
        }
        v.max(peak(&self.samples[l..r]))
    }
}
fn peak(f: &[Frame]) -> u16 {
    f.iter()
        .flatten()
        .map(|v| v.unsigned_abs())
        .max()
        .unwrap_or(0)
}

#[derive(Debug, Clone)]
pub struct Clip {
    pub source: Arc<Source>,
    pub start: usize,
    pub offset: usize,
    pub len: usize,
    pub reverse: bool,
    pub gain: i16,
    pub fade_in: usize,
    pub fade_out: usize,
    // Already-played parts retain the exact envelope when cutting inside a fade.
    pub head: usize,
    pub tail: usize,
}
impl Clip {
    pub fn new(source: Arc<Source>, start: usize) -> Self {
        Self {
            start,
            offset: 0,
            len: source.frames(),
            source,
            reverse: false,
            gain: 0,
            fade_in: 0,
            fade_out: 0,
            head: 0,
            tail: 0,
        }
    }
    pub fn end(&self) -> usize {
        self.start + self.len
    }
    pub fn trim_left(&mut self, at: usize) {
        let old = self.start;
        self.start = at.clamp(old.saturating_sub(self.offset), self.end() - 1);
        self.offset = self.offset + self.start - old;
        self.head = (self.head + self.start).saturating_sub(old);
        self.len = self.len + old - self.start;
    }
    pub fn trim_right(&mut self, at: usize) {
        let old = self.end();
        let end = at.clamp(
            self.start + 1,
            (self.start + self.source.frames() - self.offset).min(END),
        );
        self.tail = (self.tail + old).saturating_sub(end);
        self.len = end - self.start;
    }
    pub fn flip(&mut self) {
        self.offset = self.source.frames() - self.offset - self.len;
        self.reverse = !self.reverse;
        std::mem::swap(&mut self.head, &mut self.tail);
        std::mem::swap(&mut self.fade_in, &mut self.fade_out)
    }
    pub fn envelope(&self, i: usize) -> f32 {
        fn ramp(i: usize, n: usize) -> f32 {
            if i >= n {
                1.
            } else {
                i as f32 / n as f32
            }
        }
        ramp(i + self.head, self.fade_in) * ramp(self.len - 1 - i + self.tail, self.fade_out)
    }
    fn index(&self, i: usize) -> usize {
        if self.reverse {
            self.source.frames() - 1 - self.offset - i
        } else {
            self.offset + i
        }
    }
    pub fn peak(&self, a: usize, b: usize) -> f32 {
        if b <= a || a >= self.len {
            return 0.;
        }
        let (x, y) = (self.index(a), self.index(b.min(self.len) - 1));
        self.source.peak(x.min(y), x.max(y) + 1) as f32 / 32768.
    }
    pub fn normalize(&mut self) -> Result<()> {
        let p = self.peak(0, self.len);
        if p == 0. {
            return Err("This clip is silent.".into());
        }
        self.gain = ((-10. - 200. * p.log10()).round() as i16).clamp(-600, 960);
        Ok(())
    }
}
#[derive(Debug, Clone, Default)]
pub struct Track {
    pub name: String,
    pub clips: Vec<Clip>,
    pub mute: bool,
    pub solo: bool,
    pub gain: i16,
    pub pan: i16,
    pub bass: i16,
    pub treble: i16,
    pub compression: i16,
    pub echo: i16,
    pub bypass: bool,
}
impl Track {
    pub fn named(s: &str) -> Self {
        Self {
            name: s.chars().take(100).collect(),
            ..Self::default()
        }
    }
    pub fn cut(&mut self, k: usize, at: usize) -> Result<()> {
        let c = &mut self.clips[k];
        if at <= c.start || at >= c.end() {
            return Err("Place the playhead inside the selected clip.".into());
        }
        let mut right = c.clone();
        right.trim_left(at);
        c.trim_right(at);
        self.clips.insert(k + 1, right);
        Ok(())
    }
    pub fn crossfade(&mut self, k: usize) -> Result<()> {
        let c = &self.clips[k];
        let mut pair = None;
        for (j, d) in self.clips.iter().enumerate() {
            if j != k
                && c.start.max(d.start) < c.end().min(d.end())
                && c.start != d.start
                && c.end() != d.end()
                && (c.start < d.start) == (c.end() < d.end())
            {
                let (a, b) = if c.start < d.start { (k, j) } else { (j, k) };
                pair = Some((a, b));
                if k == b {
                    break;
                }
            }
        }
        let (a, b) = pair.ok_or("Overlap the ends of two clips on one track first.")?;
        let n = self.clips[a].end() - self.clips[b].start;
        self.clips[a].fade_out = n - 1;
        self.clips[a].tail = 0;
        self.clips[b].fade_in = n - 1;
        self.clips[b].head = 0;
        Ok(())
    }
}
#[derive(Debug, Clone)]
pub struct Session {
    pub tracks: Vec<Track>,
    pub master: i16,
    pub bpm: i16,
}
impl Default for Session {
    fn default() -> Self {
        Self {
            tracks: vec![Track::named("Track 1")],
            master: 0,
            bpm: 120,
        }
    }
}
impl Session {
    pub fn end(&self) -> usize {
        self.tracks
            .iter()
            .flat_map(|t| &t.clips)
            .map(Clip::end)
            .max()
            .unwrap_or(0)
    }
    pub fn frames(&self) -> usize {
        let mut sources = HashSet::new();
        self.tracks
            .iter()
            .flat_map(|t| &t.clips)
            .filter(|c| sources.insert(Arc::as_ptr(&c.source)))
            .map(|c| c.source.frames())
            .sum()
    }
    pub fn check(&self) -> Result<()> {
        if !(1..=TRACKS).contains(&self.tracks.len())
            || self.tracks.iter().map(|t| t.clips.len()).sum::<usize>() > CLIPS
            || self.frames() > CAPACITY
        {
            return Err(
                "A session can hold 24 tracks, 512 clips and 30 minutes of unique source audio."
                    .into(),
            );
        }
        if !(-600..=120).contains(&self.master) || !(40..=240).contains(&self.bpm) {
            return Err("Invalid session controls.".into());
        }
        for t in &self.tracks {
            if t.name.len() > 400
                || t.name.contains(char::is_control)
                || !(-600..=120).contains(&t.gain)
                || !(-100..=100).contains(&t.pan)
                || [t.bass, t.treble].iter().any(|v| !(-120..=120).contains(v))
                || [t.echo, t.compression]
                    .iter()
                    .any(|v| !(0..=100).contains(v))
            {
                return Err("Invalid channel settings.".into());
            }
            for c in &t.clips {
                if c.len == 0
                    || c.len > c.source.frames()
                    || c.start > END - c.len
                    || c.offset > c.source.frames() - c.len
                    || !(-600..=960).contains(&c.gain)
                    || [c.head, c.tail, c.fade_in, c.fade_out]
                        .iter()
                        .any(|n| *n > END)
                {
                    return Err(
                        "Invalid clip range or gain. Keep the arrangement within one hour.".into(),
                    );
                }
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests;
