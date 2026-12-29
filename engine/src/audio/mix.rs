use super::*;
#[derive(Default, Clone, Debug)]
pub struct Levels {
    pub tracks: [f32; TRACKS],
    pub output: [f32; 2],
}
#[derive(Default)]
struct Fx {
    low: [f32; 2],
    mid: [f32; 2],
    envelope: f32,
    delay: Vec<[f32; 2]>,
    pos: usize,
    gains: Option<[f32; 2]>,
}
#[derive(Default)]
pub struct Mixer {
    channels: Vec<Fx>,
    master: Option<f32>,
    bus: Vec<[f32; 2]>,
    lane: Vec<[f32; 2]>,
}
impl Session {
    pub fn duration(&self) -> usize {
        self.tracks
            .iter()
            .filter_map(|t| {
                t.clips
                    .iter()
                    .map(Clip::end)
                    .max()
                    .map(|n| n + if !t.bypass && t.echo > 0 { RATE / 2 } else { 0 })
            })
            .max()
            .unwrap_or(0)
    }
}
fn smooth(a: f32, b: f32, frame: usize, ramp: usize) -> f32 {
    if frame >= ramp {
        b
    } else {
        a + (b - a) * (frame + 1) as f32 / ramp as f32
    }
}
impl Mixer {
    /// Call consecutively, starting a new mixer on seeks. No per-sample allocations.
    pub fn render(&mut self, s: &Session, start: usize, dst: &mut [Frame]) -> Levels {
        self.channels.resize_with(s.tracks.len(), Fx::default);
        self.bus.resize(dst.len(), [0.; 2]);
        self.bus.fill([0.; 2]);
        self.lane.resize(dst.len(), [0.; 2]);
        let solo = s.tracks.iter().any(|t| t.solo);
        let mut levels = Levels::default();
        for (i, (t, fx)) in s.tracks.iter().zip(&mut self.channels).enumerate() {
            let muted = t.mute || (solo && !t.solo);
            self.lane.fill([0.; 2]);
            for c in &t.clips {
                let a = start.max(c.start);
                let b = (start + dst.len()).min(c.end());
                if a >= b {
                    continue;
                }
                let vol = db(c.gain) / 32768.;
                for (j, f) in self.lane[a - start..b - start].iter_mut().enumerate() {
                    let k = a - c.start + j;
                    let v = c.source.samples[c.index(k)];
                    let gain = vol * c.envelope(k);
                    f[0] += v[0] as f32 * gain;
                    f[1] += v[1] as f32 * gain;
                }
            }
            let pan = t.pan as f32 / 100.;
            let gain = if muted { 0. } else { db(t.gain) };
            let gains = [gain * (1. - pan.max(0.)), gain * (1. + pan.min(0.))];
            let low = db(t.bass) - 1.;
            let high = db(t.treble) - 1.;
            let amount = t.compression as f32 / 100.;
            let wet = t.echo as f32 * 0.006;
            if wet > 0. && !t.bypass {
                fx.delay.resize(RATE / 2, [0.; 2]);
            } else {
                fx.delay.clear();
                fx.pos = 0
            }
            // Ramp live gain, pan and mute changes across up to 5 ms to avoid a step.
            let previous = fx.gains.replace(gains).unwrap_or(gains);
            let ramp = if previous == gains {
                0
            } else {
                dst.len().min(RATE / 200)
            };
            for (frame, (f, bus)) in self.lane.iter_mut().zip(&mut self.bus).enumerate() {
                if !t.bypass {
                    // Split at about 180 Hz and 5 kHz. Flat settings keep the dry path exact.
                    if t.bass != 0 || t.treble != 0 {
                        for (j, x) in f.iter_mut().enumerate() {
                            fx.low[j] += 0.02329 * (*x - fx.low[j]);
                            fx.mid[j] += 0.4803 * (*x - fx.mid[j]);
                            *x += low * fx.low[j] + high * (*x - fx.mid[j]);
                        }
                    }
                    if amount > 0. {
                        let p = f[0].abs().max(f[1].abs());
                        fx.envelope +=
                            (p - fx.envelope) * if p > fx.envelope { 0.005 } else { 0.00022 };
                        let ratio = 1. - amount * 0.85 * (1. - 0.18 / fx.envelope.max(0.18));
                        f[0] *= ratio;
                        f[1] *= ratio;
                    }
                    if wet > 0. {
                        let p = fx.pos;
                        let delayed = fx.delay[(p + RATE / 4) % (RATE / 2)];
                        let tail = fx.delay[p];
                        fx.delay[p] = *f;
                        fx.pos = (p + 1) % (RATE / 2);
                        for j in 0..2 {
                            f[j] += wet * (delayed[j] + 0.45 * tail[j])
                        }
                    }
                }
                if !muted || frame < ramp {
                    for j in 0..2 {
                        let val = f[j] * smooth(previous[j], gains[j], frame, ramp);
                        levels.tracks[i] = levels.tracks[i].max(val.abs());
                        bus[j] += val;
                    }
                }
            }
        }
        let master = db(s.master);
        let previous = self.master.replace(master).unwrap_or(master);
        let ramp = if previous == master {
            0
        } else {
            dst.len().min(RATE / 200)
        };
        for (frame, (f, bus)) in dst.iter_mut().zip(&self.bus).enumerate() {
            for j in 0..2 {
                let sample = bus[j] * smooth(previous, master, frame, ramp);
                levels.output[j] = levels.output[j].max(sample.abs());
                f[j] = quantize(sample)
            }
        }
        levels
    }
}
