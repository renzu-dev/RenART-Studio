//! Queue 30 fps stereo PCM blocks on the default Linux device.
extern "C" {
    fn renart_audio(input: i32, rate: i32) -> u32;
    fn SDL_GetQueuedAudioSize(device: u32) -> u32;
    fn SDL_QueueAudio(device: u32, buf: *const u8, size: u32) -> i32;
    fn SDL_CloseAudioDevice(device: u32);
}
pub struct Sound(u32);
impl Sound {
    pub fn open() -> Option<Self> {
        let id = unsafe { renart_audio(0, 48000) };
        (id != 0).then_some(Self(id))
    }
    pub fn queued(&mut self) -> usize {
        (unsafe { SDL_GetQueuedAudioSize(self.0) } as usize).div_ceil(6400)
    }
    pub fn push(&mut self, bytes: Box<[u8; 6400]>) -> bool {
        unsafe { SDL_QueueAudio(self.0, bytes.as_ptr(), 6400) == 0 }
    }
}
impl Drop for Sound {
    fn drop(&mut self) {
        unsafe { SDL_CloseAudioDevice(self.0) }
    }
}
