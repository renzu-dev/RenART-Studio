//! Split independent scanlines across a bounded number of CPU threads. Every
//! band uses absolute coordinates and the same layer order as a serial render.
use std::{sync::OnceLock, thread};
pub(crate) fn process(px: &mut [u32], stride: usize, run: impl Fn(usize, &mut [u32]) + Sync) {
    static THREADS: OnceLock<usize> = OnceLock::new();
    let cap = *THREADS.get_or_init(|| {
        thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).clamp(1, 6))
    });
    let workers = cap.min(px.len() / 105_000);
    if workers < 2 {
        return run(0, px);
    }
    let height = (px.len() / stride).div_ceil(workers);
    let run = &run;
    thread::scope(|scope| {
        let mut bands = px.chunks_mut(height * stride);
        let first = bands.next().unwrap();
        for (i, band) in bands.enumerate() {
            let offset = (i + 1) * height;
            let job = move || run(offset, band);
            scope.spawn(job);
        }
        run(0, first);
    })
}
