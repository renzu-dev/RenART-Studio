use super::*;
use std::io::{Error, ErrorKind, Read, Result as Io, Write};
fn invalid(s: &str) -> Error {
    Error::new(ErrorKind::InvalidData, s)
}
fn need(ok: bool) -> Io<()> {
    if ok {
        Ok(())
    } else {
        Err(invalid("Damaged or unsupported audio data."))
    }
}
fn u16le(x: &[u8]) -> u16 {
    u16::from_le_bytes(x[..2].try_into().unwrap())
}
fn u32le(x: &[u8]) -> usize {
    u32::from_le_bytes(x[..4].try_into().unwrap()) as usize
}
pub fn read_wav(mut r: impl Read, name: &str, room: usize) -> Io<Arc<Source>> {
    let mut h = [0; 12];
    r.read_exact(&mut h)?;
    need(&h[..4] == b"RIFF" && &h[8..] == b"WAVE")?;
    let mut left = u32le(&h[4..])
        .checked_sub(4)
        .ok_or_else(|| invalid("Invalid WAV size"))?;
    let mut format = None;
    while left >= 8 {
        r.read_exact(&mut h[..8])?;
        let size = u32le(&h[4..]);
        left -= 8;
        need(size <= left)?;
        left -= size;
        let mut part = r.by_ref().take(size as u64);
        match &h[..4] {
            b"fmt " => {
                let mut f = [0; 40];
                part.read_exact(&mut f[..size.min(40)])?;
                need(size >= 16)?;
                let mut kind = u16le(&f);
                let ch = u16le(&f[2..]) as usize;
                let rate = u32le(&f[4..]);
                let bits = u16le(&f[14..]);
                if kind == 65534 && size >= 40 {
                    kind = u16le(&f[24..]);
                    need(f[26..] == [0, 0, 0, 0, 16, 0, 128, 0, 0, 170, 0, 56, 155, 113])?
                }
                if !(1..=2).contains(&ch)
                    || !(8000..=192000).contains(&rate)
                    || !matches!((kind, bits), (1, 8 | 16 | 24 | 32) | (3, 32))
                {
                    return Err(invalid(
                        "Use mono or stereo PCM WAV (8 to 32 bit) or float32 WAV.",
                    ));
                }
                let block = bits as usize / 8 * ch;
                need(u16le(&f[12..]) as usize == block)?;
                format = Some((ch, rate, block, kind));
            }
            b"data" => {
                let (ch, rate, block, kind) =
                    format.ok_or_else(|| invalid("Missing WAV format."))?;
                need(size > 0 && size.is_multiple_of(block))?;
                let frames = size / block;
                let out_len = (frames * RATE).div_ceil(rate);
                if out_len > room.min(CAPACITY) {
                    return Err(invalid(
                        "This audio exceeds the session's remaining source capacity.",
                    ));
                }
                let mut out = Vec::with_capacity(out_len);
                let width = block / ch;
                let mut prev = [0.; 2];
                let decode = |x: &[u8]| -> f32 {
                    match width {
                        1 => (x[0] as f32 - 128.) * 256.,
                        2 => u16le(x) as i16 as f32,
                        3 => i32::from_le_bytes([0, x[0], x[1], x[2]]) as f32 / 65536.,
                        _ if kind == 3 => {
                            f32::from_le_bytes(x[..4].try_into().unwrap()).clamp(-1., 1.) * 32768.
                        }
                        _ => i32::from_le_bytes(x[..4].try_into().unwrap()) as f32 / 65536.,
                    }
                };
                let mut buf = [0; 8192];
                let mut i = 0;
                while i < frames {
                    let len = (frames - i).min(buf.len() / block) * block;
                    part.read_exact(&mut buf[..len])?;
                    for data in buf[..len].chunks_exact(block) {
                        let next = [decode(data), decode(&data[block - width..])];
                        // Linear resampling on an integer clock avoids cumulative drift.
                        while out.len() * rate <= i * RATE {
                            let frac = (i * RATE - out.len() * rate) as f32 / RATE as f32;
                            out.push(std::array::from_fn(|j| {
                                (next[j] + (prev[j] - next[j]) * frac).round() as i16
                            }));
                        }
                        prev = next;
                        i += 1;
                    }
                }
                out.resize(out_len, prev.map(|x| x.round() as i16));
                return Source::new(name, out).map_err(|s| invalid(&s));
            }
            _ => {}
        }
        need(size <= (16 << 20))?;
        let remaining = part.limit();
        need(std::io::copy(&mut part, &mut std::io::sink())? == remaining)?;
        if size % 2 == 1 && left > 0 {
            r.read_exact(&mut h[..1])?;
            left -= 1;
        }
    }
    Err(invalid("No WAV audio samples were found."))
}
pub fn write_wav(s: &Session, w: impl Write) -> Io<Levels> {
    write_range(s, 0, s.duration(), w)
}
/// Render an isolated selection, resetting the effects just as on loop playback.
pub fn write_range(s: &Session, start: usize, end: usize, mut w: impl Write) -> Io<Levels> {
    s.check().map_err(|s| invalid(&s))?;
    need(start <= end && end <= s.duration())?;
    let frames = end - start;
    if frames == 0 {
        return Err(invalid("Add audio before exporting."));
    }
    let len = (frames * 4) as u32;
    w.write_all(b"RIFF")?;
    w.write_all(&(36 + len).to_le_bytes())?;
    w.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x02\0")?;
    w.write_all(&(RATE as u32).to_le_bytes())?;
    w.write_all(&((RATE * 4) as u32).to_le_bytes())?;
    w.write_all(b"\x04\0\x10\0data")?;
    w.write_all(&len.to_le_bytes())?;
    let mut m = Mixer::default();
    let mut peaks = Levels::default();
    let mut block = [[0; 2]; 4096];
    for pos in (0..frames).step_by(4096) {
        let d = &mut block[..(frames - pos).min(4096)];
        let lv = m.render(s, start + pos, d);
        for (old, p) in peaks.output.iter_mut().zip(lv.output) {
            *old = old.max(p)
        }
        pcm(&mut w, d)?;
    }
    w.flush()?;
    Ok(peaks)
}
fn pcm(w: &mut impl Write, frames: &[Frame]) -> Io<()> {
    let mut block = [0; 16384];
    for part in frames.chunks(4096) {
        for (v, b) in part.iter().flatten().zip(block.as_chunks_mut::<2>().0) {
            b.copy_from_slice(&v.to_le_bytes())
        }
        w.write_all(&block[..part.len() * 4])?;
    }
    Ok(())
}
// RAUDIO v1. Strings are length-prefixed UTF-8. Only referenced, unique PCM is stored.
// No paths, shell commands, codecs or external resources are resolved on open.
fn number(w: &mut impl Write, v: usize) -> Io<()> {
    w.write_all(&(v as u32).to_le_bytes())
}
fn string(w: &mut impl Write, v: &str) -> Io<()> {
    number(w, v.len())?;
    w.write_all(v.as_bytes())
}
const HEADER: &[u8; 8] = b"RAUDIO\x01\0";
pub fn write_session(s: &Session, mut w: impl Write) -> Io<()> {
    s.check().map_err(|s| invalid(&s))?;
    w.write_all(HEADER)?;
    let mut media = vec![];
    for c in s.tracks.iter().flat_map(|t| &t.clips) {
        if !media.iter().any(|v| Arc::ptr_eq(v, &c.source)) {
            media.push(c.source.clone())
        }
    }
    number(&mut w, media.len())?;
    for src in &media {
        string(&mut w, &src.name)?;
        number(&mut w, src.frames())?;
        pcm(&mut w, &src.samples)?
    }
    for v in [s.master, s.bpm] {
        w.write_all(&v.to_le_bytes())?
    }
    number(&mut w, s.tracks.len())?;
    for t in &s.tracks {
        string(&mut w, &t.name)?;
        for v in [t.gain, t.pan, t.bass, t.treble, t.compression, t.echo] {
            w.write_all(&v.to_le_bytes())?
        }
        w.write_all(&[t.mute as u8, t.solo as u8, t.bypass as u8])?;
        number(&mut w, t.clips.len())?;
        for c in &t.clips {
            let id = media
                .iter()
                .position(|v| Arc::ptr_eq(v, &c.source))
                .unwrap();
            for n in [
                id, c.start, c.offset, c.len, c.fade_in, c.fade_out, c.head, c.tail,
            ] {
                number(&mut w, n)?
            }
            w.write_all(&c.gain.to_le_bytes())?;
            w.write_all(&[c.reverse as u8])?;
        }
    }
    w.flush()
}
struct Reader<R>(R);
impl<R: Read> Reader<R> {
    fn bytes<const N: usize>(&mut self) -> Io<[u8; N]> {
        let mut x = [0; N];
        self.0.read_exact(&mut x)?;
        Ok(x)
    }
    fn n(&mut self, max: usize) -> Io<usize> {
        let n = u32le(&self.bytes::<4>()?);
        need(n <= max)?;
        Ok(n)
    }
    fn value(&mut self) -> Io<i16> {
        Ok(i16::from_le_bytes(self.bytes()?))
    }
    fn flag(&mut self) -> Io<bool> {
        let x = self.bytes::<1>()?[0];
        need(x <= 1)?;
        Ok(x == 1)
    }
    fn text(&mut self) -> Io<String> {
        let len = self.n(400)?;
        let mut v = vec![0; len];
        self.0.read_exact(&mut v)?;
        String::from_utf8(v).map_err(|_| invalid("Invalid name"))
    }
}
pub fn read_session(input: impl Read) -> Io<Session> {
    let mut r = Reader(input);
    need(&r.bytes::<8>()? == HEADER)?;
    let mut media = vec![];
    let mut room = CAPACITY;
    for _ in 0..r.n(CLIPS)? {
        let name = r.text()?;
        let n = r.n(room)?;
        room -= n;
        let mut src = Vec::new();
        let mut block = [0; 16384];
        while src.len() < n {
            let len = (n - src.len()).min(4096) * 4;
            r.0.read_exact(&mut block[..len])?;
            src.extend(
                block[..len]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|b| [u16le(b) as i16, u16le(&b[2..]) as i16]),
            );
        }
        media.push(Source::new(&name, src).map_err(|s| invalid(&s))?);
    }
    let mut s = Session {
        master: r.value()?,
        bpm: r.value()?,
        tracks: vec![],
    };
    let mut budget = CLIPS;
    for _ in 0..r.n(TRACKS)? {
        let mut t = Track {
            name: r.text()?,
            gain: r.value()?,
            pan: r.value()?,
            bass: r.value()?,
            treble: r.value()?,
            compression: r.value()?,
            echo: r.value()?,
            mute: r.flag()?,
            solo: r.flag()?,
            bypass: r.flag()?,
            clips: vec![],
        };
        let count = r.n(budget)?;
        budget -= count;
        for _ in 0..count {
            let id = r.n(CLIPS)?;
            t.clips.push(Clip {
                source: media
                    .get(id)
                    .ok_or_else(|| invalid("Invalid source"))?
                    .clone(),
                start: r.n(END)?,
                offset: r.n(END)?,
                len: r.n(END)?,
                fade_in: r.n(END)?,
                fade_out: r.n(END)?,
                head: r.n(END)?,
                tail: r.n(END)?,
                gain: r.value()?,
                reverse: r.flag()?,
            });
        }
        s.tracks.push(t);
    }
    need(r.0.read(&mut [0])? == 0)?;
    s.check().map_err(|s| invalid(&s))?;
    Ok(s)
}
