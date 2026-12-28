//! Small stereo PCM queue. Each header and its samples have stable addresses until
//! waveOutUnprepareHeader succeeds. Only the UI thread submits and retires buffers.
use std::{
    collections::VecDeque,
    mem::{size_of, zeroed},
};
#[repr(C)]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes: u32,
    align: u16,
    bits: u16,
    extra: u16,
}
#[repr(C)]
struct Header {
    data: *const u8,
    len: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: usize,
    reserved: usize,
}
#[link(name = "winmm")]
extern "system" {
    fn waveOutOpen(
        h: *mut usize,
        id: u32,
        fmt: *const Format,
        cb: usize,
        context: usize,
        flags: u32,
    ) -> u32;
    fn waveOutPrepareHeader(h: usize, buf: *mut Header, size: u32) -> u32;
    fn waveOutWrite(h: usize, buf: *mut Header, size: u32) -> u32;
    fn waveOutUnprepareHeader(h: usize, buf: *mut Header, size: u32) -> u32;
    fn waveOutReset(h: usize) -> u32;
    fn waveOutClose(h: usize) -> u32;
}
struct Buffer {
    head: Box<Header>,
    _bytes: Box<[u8; 6400]>,
}
const SIZE: u32 = size_of::<Header>() as u32;
pub struct Sound {
    handle: usize,
    queue: VecDeque<Buffer>,
}
impl Sound {
    pub fn open() -> Option<Self> {
        let mut handle = 0;
        let f = Format {
            tag: 1,
            channels: 2,
            rate: 48000,
            bytes: 192000,
            align: 4,
            bits: 16,
            extra: 0,
        };
        // WAVE_MAPPER, callback disabled.
        (unsafe { waveOutOpen(&mut handle, u32::MAX, &f, 0, 0, 0) } == 0).then(|| Self {
            handle,
            queue: VecDeque::new(),
        })
    }
    fn retire(&mut self) {
        while let Some(buf) = self.queue.front_mut() {
            if unsafe { waveOutUnprepareHeader(self.handle, &mut *buf.head, SIZE) } != 0 {
                break;
            }
            self.queue.pop_front();
        }
    }
    pub fn queued(&mut self) -> usize {
        self.retire();
        self.queue.len()
    }
    pub fn push(&mut self, bytes: Box<[u8; 6400]>) -> bool {
        let mut head: Box<Header> = Box::new(unsafe { zeroed() });
        head.data = bytes.as_ptr();
        head.len = bytes.len() as u32;
        if unsafe { waveOutPrepareHeader(self.handle, &mut *head, SIZE) } != 0 {
            return false;
        }
        let ok = unsafe { waveOutWrite(self.handle, &mut *head, SIZE) } == 0;
        self.queue.push_back(Buffer {
            head,
            _bytes: bytes,
        });
        ok
    }
}
impl Drop for Sound {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.handle);
        }
        self.retire();
        // A faulty driver must never hold a dangling audio buffer.
        for buf in self.queue.drain(..) {
            std::mem::forget(buf)
        }
        unsafe {
            waveOutClose(self.handle);
        }
    }
}
