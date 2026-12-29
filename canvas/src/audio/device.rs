//! Windows audio streams. A worker owns all headers and storage until reset.
//! The drawing thread never feeds the driver. It exchanges only the latest mix
//! settings and meter readings. Capture never starts during device discovery.
use renart_core::{audio::*, Result};
use std::{
    mem::size_of,
    ptr,
    sync::{mpsc, Arc, Mutex},
    thread,
    time::Duration,
};
type H = usize;
#[repr(C)]
#[derive(Default)]
struct Header {
    data: usize,
    bytes: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: usize,
    reserved: usize,
}
const SIZE: u32 = size_of::<Header>() as u32;
#[link(name = "winmm")]
unsafe extern "system" {
    fn waveOutOpen(
        h: *mut H,
        id: u32,
        format: *const u16,
        cb: usize,
        data: usize,
        flags: u32,
    ) -> u32;
    fn waveOutPrepareHeader(h: H, b: *mut Header, n: u32) -> u32;
    fn waveOutWrite(h: H, b: *mut Header, n: u32) -> u32;
    fn waveOutReset(h: H) -> u32;
    fn waveOutUnprepareHeader(h: H, b: *mut Header, n: u32) -> u32;
    fn waveOutClose(h: H) -> u32;
    fn waveInOpen(
        h: *mut H,
        id: u32,
        format: *const u16,
        cb: usize,
        data: usize,
        flags: u32,
    ) -> u32;
    fn waveInPrepareHeader(h: H, b: *mut Header, n: u32) -> u32;
    fn waveInAddBuffer(h: H, b: *mut Header, n: u32) -> u32;
    fn waveInStart(h: H) -> u32;
    fn waveInReset(h: H) -> u32;
    fn waveInUnprepareHeader(h: H, b: *mut Header, n: u32) -> u32;
    fn waveInClose(h: H) -> u32;
}
const BLOCK: usize = 576;
struct Packet {
    buffer: Box<[Frame; BLOCK]>,
    header: Box<Header>,
    queued: bool,
    end: usize,
    levels: Levels,
}
impl Packet {
    fn done(&self) -> bool {
        // WHDR_DONE transfers ownership of the PCM bytes back to us.
        unsafe { ptr::read_volatile(&raw const self.header.flags) & 1 != 0 }
    }
}
struct Device {
    h: H,
    input: bool,
    slots: Vec<Packet>,
}
fn check(status: u32) -> Result<()> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!(
            "Windows audio error {status}. Check the default device and microphone permissions."
        ))
    }
}
impl Device {
    fn new(input: bool) -> Result<Self> {
        let mut h = 0;
        let ch = if input { 1 } else { 2 };
        let format = [
            1,
            ch,
            RATE as u16,
            0,
            (RATE * 2 * ch as usize) as u16,
            ((RATE * 2 * ch as usize) >> 16) as u16,
            ch * 2,
            16,
            0,
        ];
        unsafe {
            let open = if input { waveInOpen } else { waveOutOpen };
            check(open(&mut h, u32::MAX, format.as_ptr(), 0, 0, 0))?;
            let mut d = Self {
                h,
                input,
                slots: vec![],
            };
            for _ in 0..if input { 18 } else { 5 } {
                let mut buffer = Box::new([[0; 2]; BLOCK]);
                let mut header = Box::new(Header {
                    data: buffer.as_mut_ptr() as usize,
                    bytes: (BLOCK * 4) as u32,
                    ..Default::default()
                });
                let prepare = if input {
                    waveInPrepareHeader
                } else {
                    waveOutPrepareHeader
                };
                check(prepare(h, &mut *header, SIZE))?;
                d.slots.push(Packet {
                    buffer,
                    header,
                    queued: false,
                    end: 0,
                    levels: Levels::default(),
                });
            }
            Ok(d)
        }
    }
    fn send(&mut self, i: usize) -> Result<()> {
        let p = &mut self.slots[i];
        unsafe {
            if self.input {
                p.header.recorded = 0;
                check(waveInAddBuffer(self.h, &mut *p.header, SIZE))?
            } else {
                check(waveOutWrite(self.h, &mut *p.header, SIZE))?
            }
        }
        p.queued = true;
        Ok(())
    }
    fn reset(&self) {
        unsafe {
            if self.input {
                waveInReset(self.h);
            } else {
                waveOutReset(self.h);
            }
        }
    }
}
impl Drop for Device {
    fn drop(&mut self) {
        self.reset();
        unsafe {
            let unprepare = if self.input {
                waveInUnprepareHeader
            } else {
                waveOutUnprepareHeader
            };
            for mut p in self.slots.drain(..) {
                // A broken device must never retain a pointer into released storage.
                if unprepare(self.h, &mut *p.header, SIZE) != 0 {
                    std::mem::forget(p)
                }
            }
            if self.input {
                waveInClose(self.h);
            } else {
                waveOutClose(self.h);
            }
        }
    }
}
#[derive(Default)]
struct Shared {
    stop: bool,
    change: Option<Session>,
    cursor: usize,
    levels: Levels,
}
type State = Arc<Mutex<Shared>>;
type Take = Result<Vec<Frame>>;
pub struct Stream {
    state: State,
    worker: Option<thread::JoinHandle<Take>>,
    pub input: bool,
}
impl Stream {
    pub fn start(
        s: &Session,
        start: usize,
        input: bool,
        repeat: bool,
        range: Option<(usize, usize)>,
    ) -> Result<Self> {
        let room = (CAPACITY - s.frames()).min(END.saturating_sub(start));
        if input && room == 0 {
            return Err("There is no more room for a take.".into());
        }
        let state = Arc::new(Mutex::new(Shared {
            cursor: start,
            ..Shared::default()
        }));
        let shared = state.clone();
        let session = s.clone();
        let (tx, rx) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("RenART audio".into())
            .spawn(move || {
                let mut d = match Device::new(input) {
                    Ok(d) => d,
                    Err(e) => {
                        let _ = tx.send(Err(e.clone()));
                        return Err(e);
                    }
                };
                let _ = tx.send(Ok(()));
                if input {
                    record(&mut d, shared, start, room)
                } else {
                    play(&mut d, shared, session, start, repeat, range)
                }
            })
            .map_err(|e| e.to_string())?;
        rx.recv().map_err(|e| e.to_string())??;
        Ok(Self {
            state,
            worker: Some(worker),
            input,
        })
    }
    pub fn update(&self, s: &Session) {
        if !self.input {
            self.state.lock().unwrap().change = Some(s.clone())
        }
    }
    pub fn poll(&self) -> (usize, Levels, bool) {
        let v = self.state.lock().unwrap();
        (
            v.cursor,
            v.levels.clone(),
            self.worker.as_ref().unwrap().is_finished(),
        )
    }
    pub fn finish(&mut self) -> Take {
        self.state.lock().unwrap().stop = true;
        self.worker
            .take()
            .unwrap()
            .join()
            .map_err(|_| "The audio stream stopped unexpectedly.")?
    }
}
impl Drop for Stream {
    fn drop(&mut self) {
        if self.worker.is_some() {
            let _ = self.finish();
        }
    }
}
fn play(
    d: &mut Device,
    state: State,
    mut session: Session,
    mut pos: usize,
    repeat: bool,
    range: Option<(usize, usize)>,
) -> Take {
    let mut mixer = Mixer::default();
    let mut i = 0;
    let mut pending = 0;
    loop {
        let mut v = state.lock().unwrap();
        if v.stop {
            break;
        }
        if let Some(s) = v.change.take() {
            session = s
        }
        let p = &mut d.slots[i];
        if p.queued {
            if !p.done() {
                drop(v);
                thread::sleep(Duration::from_millis(2));
                continue;
            }
            v.cursor = p.end;
            v.levels = p.levels.clone();
            pending -= 1;
            p.queued = false;
        }
        drop(v);
        let (from, end) = range.unwrap_or((0, session.duration()));
        if pos >= end && repeat && end > 0 {
            pos = from;
            mixer = Mixer::default()
        }
        if pos < end {
            let n = BLOCK.min(end - pos);
            p.levels = mixer.render(&session, pos, &mut p.buffer[..n]);
            pos += n;
            p.end = pos;
            p.header.bytes = (n * 4) as u32;
            d.send(i)?;
            pending += 1;
        } else if pending == 0 {
            break;
        }
        i = (i + 1) % d.slots.len();
    }
    Ok(vec![])
}
fn append(samples: &mut Vec<Frame>, p: &Packet, room: usize) -> f32 {
    let mut peak = 0.;
    for &x in p
        .buffer
        .iter()
        .flatten()
        .take((p.header.recorded as usize / 2).min(room - samples.len()))
    {
        samples.push([x, x]);
        peak = f32::max(peak, x.unsigned_abs() as f32 / 32768.);
    }
    peak
}
fn record(d: &mut Device, state: State, start: usize, room: usize) -> Take {
    let mut samples = vec![];
    let mut i = 0;
    for j in 0..d.slots.len() {
        d.send(j)?
    }
    unsafe { check(waveInStart(d.h))? }
    while samples.len() < room {
        if state.lock().unwrap().stop {
            break;
        }
        let p = &d.slots[i];
        if !p.done() {
            thread::sleep(Duration::from_millis(3));
            continue;
        }
        let peak = append(&mut samples, p, room);
        {
            let mut v = state.lock().unwrap();
            v.cursor = start + samples.len();
            v.levels.output = [peak; 2]
        }
        d.send(i)?;
        i = (i + 1) % d.slots.len();
    }
    d.reset();
    for j in 0..d.slots.len() {
        let p = &d.slots[(i + j) % d.slots.len()];
        if p.done() {
            append(&mut samples, p, room);
        }
    }
    Ok(samples)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_capture_and_limit() {
        let mut p = Packet {
            buffer: Box::new([[1, -2]; BLOCK]),
            header: Box::new(Header {
                recorded: 6,
                ..Header::default()
            }),
            queued: false,
            end: 0,
            levels: Levels::default(),
        };
        let mut v = vec![];
        append(&mut v, &p, 5);
        assert_eq!(v, [[1, 1], [-2, -2], [1, 1]]);
        p.header.recorded = 120;
        append(&mut v, &p, 5);
        assert_eq!(v.len(), 5);
    }
    #[test]
    #[ignore = "needs Windows playback hardware"]
    fn silent_playback() -> Result<()> {
        let mut s = Session::default();
        s.tracks[0]
            .clips
            .push(Clip::new(Source::new("silence", vec![[0, 0]; 4801])?, 0));
        let mut player = Stream::start(&s, 0, false, false, None)?;
        for _ in 0..200 {
            if player.poll().2 {
                break;
            }
            thread::sleep(Duration::from_millis(10))
        }
        player.finish()?;
        assert_eq!(player.state.lock().unwrap().cursor, 4801);
        let mut ranged = Stream::start(&s, 210, false, false, Some((210, 3530)))?;
        for _ in 0..200 {
            if ranged.poll().2 {
                break;
            }
            thread::sleep(Duration::from_millis(10))
        }
        ranged.finish()?;
        assert_eq!(ranged.state.lock().unwrap().cursor, 3530);
        let mut looped = Stream::start(&s, 150, false, true, Some((150, 1530)))?;
        thread::sleep(Duration::from_millis(155));
        assert!(!looped.poll().2);
        assert!((150..=1530).contains(&looped.poll().0));
        looped.finish()?;
        Ok(())
    }
}
