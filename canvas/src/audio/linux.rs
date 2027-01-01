//! SDL queues own their own samples. Only the recording command opens an input.
use renart_core::{audio::*, Result};
use std::{
    sync::{mpsc, Arc, Mutex},
    thread,
    time::Duration,
};

extern "C" {
    fn renart_audio(input: i32, rate: i32) -> u32;
    fn SDL_GetQueuedAudioSize(device: u32) -> u32;
    fn SDL_QueueAudio(device: u32, buf: *const Frame, size: u32) -> i32;
    fn SDL_DequeueAudio(device: u32, buf: *mut i16, size: u32) -> u32;
    fn SDL_CloseAudioDevice(device: u32);
    fn SDL_PauseAudioDevice(device: u32, pause: i32);
}
struct Device(u32);
impl Device {
    fn new(input: bool) -> Result<Self> {
        let id = unsafe { renart_audio(input as i32, RATE as i32) };
        if id == 0 {
            return Err(
                "Unable to open the default audio device. Check sound settings and permissions."
                    .into(),
            );
        }
        Ok(Self(id))
    }
}
impl Drop for Device {
    fn drop(&mut self) {
        unsafe { SDL_CloseAudioDevice(self.0) }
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
    let mut buf = [[0; 2]; 576];
    let mut sent = 0u64;
    let mut pending: std::collections::VecDeque<(u64, usize, Levels)> = Default::default();
    loop {
        let queued = unsafe { SDL_GetQueuedAudioSize(d.0) } as u64 / 4;
        {
            let mut v = state.lock().unwrap();
            while pending
                .front()
                .is_some_and(|p| p.0 <= sent.saturating_sub(queued))
            {
                let (_, end, levels) = pending.pop_front().unwrap();
                v.cursor = end;
                v.levels = levels;
            }
            if v.stop {
                break;
            }
            if let Some(s) = v.change.take() {
                session = s;
            }
        }
        let (from, end) = range.unwrap_or((0, session.duration()));
        if pos >= end && repeat && end > from {
            pos = from;
            mixer = Mixer::default();
        }
        if pos < end && queued < 2304 {
            let n = buf.len().min(end - pos);
            let levels = mixer.render(&session, pos, &mut buf[..n]);
            if unsafe { SDL_QueueAudio(d.0, buf.as_ptr(), (n * 4) as u32) } != 0 {
                return Err("Audio playback stopped.".into());
            }
            pos += n;
            sent += n as u64;
            pending.push_back((sent, pos, levels));
        } else if queued == 0 {
            break;
        } else {
            thread::sleep(Duration::from_millis(2));
        }
    }
    Ok(vec![])
}
fn record(d: &mut Device, state: State, start: usize, room: usize) -> Take {
    let mut samples = Vec::new();
    let mut buf = [0i16; 1024];
    while samples.len() < room {
        let stop = state.lock().unwrap().stop;
        if stop {
            unsafe { SDL_PauseAudioDevice(d.0, 1) }
        }
        let n = unsafe { SDL_DequeueAudio(d.0, buf.as_mut_ptr(), 2048) } as usize / 2;
        if n == 0 {
            if stop {
                break;
            }
            thread::sleep(Duration::from_millis(3));
            continue;
        }
        let mut peak = 0f32;
        for &x in &buf[..n.min(room - samples.len())] {
            samples.push([x, x]);
            peak = peak.max(x.unsigned_abs() as f32 / 32768.);
        }
        let mut v = state.lock().unwrap();
        v.cursor = start + samples.len();
        v.levels.output = [peak; 2];
    }
    Ok(samples)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dummy_playback() -> Result<()> {
        if std::env::var("SDL_AUDIODRIVER").as_deref() != Ok("dummy") {
            return Ok(());
        }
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
