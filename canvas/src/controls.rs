//! Shared interaction and preview scheduling. Workers never touch the UI surface.
use crate::{
    draw::{mix, Surface},
    win::*,
};
use renart_core::{Image, Result};
use std::{
    sync::{Arc, Condvar, Mutex},
    thread,
};

/// Preserve the grab offset and fractional movement. Changing Shift mid-drag
/// alters the next delta without relocating the thumb.
#[derive(Clone, Copy, Debug)]
pub struct Slide {
    pub track: R,
    pub original: i16,
    min: i16,
    max: i16,
    last: Option<i32>,
    relative: bool,
    value: f64,
}
impl Slide {
    pub fn new(track: R, original: i16, min: i16, max: i16) -> Self {
        Self {
            track,
            original,
            min,
            max,
            last: None,
            relative: false,
            value: original.into(),
        }
    }
    pub fn position(&self) -> i32 {
        self.track.l
            + ((self.value - self.min as f64) * (self.track.w() - 1).max(1) as f64
                / (self.max - self.min) as f64)
                .round() as i32
    }
    pub fn update(&mut self, x: i32, fine: bool) -> i16 {
        self.relative |= fine;
        let width = (self.track.w() - 1).max(1);
        let scale = (self.max - self.min) as f64 / width as f64;
        if let Some(last) = self.last {
            let delta = (x - last) as f64 * scale * if fine { 0.1 } else { 1.0 };
            self.value += delta;
            if !self.relative && x != last {
                if x <= self.track.l {
                    self.value = self.min as f64
                }
                if x >= self.track.r - 1 {
                    self.value = self.max as f64
                }
            }
        } else if !fine
            && ((x - self.position()).abs() > 7 || x <= self.track.l || x >= self.track.r - 1)
        {
            self.value = self.min as f64 + (x - self.track.l) as f64 * scale;
        }
        self.last = Some(x);
        self.value = self.value.clamp(self.min as f64, self.max as f64);
        self.value.round() as i16
    }
}
pub fn hit(r: R, x: i32, y: i32) -> bool {
    rect(r.l - 6, r.t, r.w() + 12, r.h()).has(x, y)
}
pub fn thumb(s: &Surface, x: i32, y: i32, accent: u32, hot: bool) {
    let size = if hot { 7 } else { 6 };
    let n = size + 3;
    s.shade(rect(x - n, y - n, 2 * n + 1, 2 * n + 1), |i, j, bg| {
        let d = (((i - n).pow(2) + (j - n).pow(2)) as f32).sqrt();
        let f = |r: f32| ((r + 0.5 - d).clamp(0., 1.) * 255.) as u32;
        let bg = if hot {
            mix(bg, accent, f(n as f32) * 46 / 255)
        } else {
            bg
        };
        let edge = mix(bg, 0x101216, f(size as f32 + 0.6));
        mix(
            edge,
            if hot { accent } else { 0xe6e9ed },
            f(size as f32 - 0.65),
        )
    })
}
/// High-resolution wheels can deliver less than one Windows detent.
/// Never carry a fractional turn into a different control.
pub struct Wheel<T> {
    target: Option<T>,
    remainder: i32,
}
impl<T> Default for Wheel<T> {
    fn default() -> Self {
        Self {
            target: None,
            remainder: 0,
        }
    }
}
impl<T: Copy + Eq> Wheel<T> {
    pub fn ticks(&mut self, target: T, delta: i16) -> i16 {
        if self.target != Some(target) {
            self.target = Some(target);
            self.remainder = 0
        }
        self.remainder += i32::from(delta);
        let n = self.remainder / 120;
        self.remainder %= 120;
        n as i16
    }
}
pub const FRAME_READY: u32 = 0x8002;
pub const CAPTURE_LOST: u32 = 0x8003;
/// One in-flight job, one replaceable request and one completed image. A new
/// gesture, undo, source change or full-quality commit invalidates older jobs.
/// Within a drag show completed frames even while the next update is pending.
struct Slot<I> {
    epoch: u64,
    request: Option<I>,
    output: Option<Image>,
    busy: bool,
    shutdown: bool,
}
pub struct Preview<I> {
    shared: Arc<(Mutex<Slot<I>>, Condvar)>,
    worker: Option<thread::JoinHandle<()>>,
}
impl<I: Send + 'static> Preview<I> {
    pub fn new(hwnd: H, mut render: impl FnMut(I) -> Image + Send + 'static) -> Result<Self> {
        let shared = Arc::new((
            Mutex::new(Slot {
                epoch: 0,
                request: None,
                output: None,
                busy: false,
                shutdown: false,
            }),
            Condvar::new(),
        ));
        let state = shared.clone();
        let worker = thread::Builder::new()
            .name("RenART preview".into())
            .spawn(move || {
                let (lock, wake) = &*state;
                loop {
                    let mut s = lock.lock().unwrap();
                    while s.request.is_none() && !s.shutdown {
                        s = wake.wait(s).unwrap()
                    }
                    if s.shutdown {
                        return;
                    }
                    let job = s.request.take().unwrap();
                    let epoch = s.epoch;
                    s.busy = true;
                    drop(s);
                    let frame = render(job);
                    let mut s = lock.lock().unwrap();
                    s.busy = false;
                    if !s.shutdown && s.epoch == epoch {
                        let notify = s.output.replace(frame).is_none();
                        if notify && hwnd != 0 {
                            unsafe {
                                PostMessageW(hwnd, FRAME_READY, 0, 0);
                            }
                        }
                    }
                    wake.notify_all();
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            shared,
            worker: Some(worker),
        })
    }
    pub fn reset(&self) {
        let mut s = self.shared.0.lock().unwrap();
        s.epoch = s.epoch.wrapping_add(1);
        s.output = None;
        s.request = None;
    }
    pub fn submit(&self, job: I) {
        let (lock, wake) = &*self.shared;
        lock.lock().unwrap().request = Some(job);
        wake.notify_one()
    }
    pub fn take(&self) -> Option<Image> {
        self.shared.0.lock().unwrap().output.take()
    }
    #[cfg(test)]
    pub fn wait(&self) {
        let (lock, wake) = &*self.shared;
        let (s, _) = wake
            .wait_timeout_while(
                lock.lock().unwrap(),
                std::time::Duration::from_secs(10),
                |s| s.request.is_some() || s.busy,
            )
            .unwrap();
        let done = s.request.is_none() && !s.busy;
        drop(s);
        assert!(done, "preview timed out");
    }
}
impl<I> Drop for Preview<I> {
    fn drop(&mut self) {
        let mut s = self.shared.0.lock().unwrap();
        s.shutdown = true;
        s.request = None;
        drop(s);
        self.shared.1.notify_all();
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn high_resolution_wheel() {
        let mut wheel = Wheel::default();
        assert_eq!(wheel.ticks(2, 50), 0);
        assert_eq!(wheel.ticks(2, 80), 1);
        assert_eq!(wheel.ticks(3, 110), 0);
        assert_eq!(wheel.ticks(2, -240), -2);
    }
    #[test]
    fn grab_and_fine_control() {
        let mut slider = Slide::new(rect(10, 0, 101, 20), 8, -400, 400);
        assert_eq!(slider.update(65, false), 8);
        assert_eq!(slider.update(66, false), 16);
        assert_eq!(slider.update(66, true), 16);
        assert_eq!(slider.update(76, true), 24);
        assert_eq!(slider.update(76, false), 24);
        assert_eq!(slider.update(115, true), 55);
        assert_eq!(slider.update(116, false), 63);
        assert_eq!(slider.update(1000, false), 400);
        assert_eq!(slider.update(-90, false), -400);
        for i in 0..=100 {
            let mut bar = Slide::new(rect(0, 0, 101, 10), 0, -100, 100);
            assert_eq!(bar.update(i, true), 0);
        }
    }
    #[test]
    fn pending_is_replaced_and_old_epoch_discarded() -> Result<()> {
        use std::sync::mpsc;
        let (started, rx) = mpsc::channel();
        let (unlock, gate) = mpsc::channel();
        let q = Preview::new(0, move |v: u32| {
            started.send(v).unwrap();
            if v == 1 {
                gate.recv().unwrap()
            }
            Image::new(1, 1, v).unwrap()
        })?;
        q.submit(1);
        assert_eq!(rx.recv().unwrap(), 1);
        q.reset();
        for n in 2..100 {
            q.submit(n)
        }
        unlock.send(()).unwrap();
        q.wait();
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![99]);
        assert_eq!(q.take().unwrap().pixels[0], 99);
        q.submit(100);
        q.reset();
        q.wait();
        assert!(q.take().is_none());
        Ok(())
    }
}
