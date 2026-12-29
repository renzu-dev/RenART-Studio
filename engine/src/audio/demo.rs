//! A small original, deterministic session. No sample downloads or user files.
use super::*;
use std::f32::consts::TAU;
fn sine(hz: f32, t: f32) -> f32 {
    (TAU * hz * t).sin()
}
fn note(n: i32) -> f32 {
    440. * 2f32.powf((n - 69) as f32 / 12.)
}
fn voice(lane: usize, beat: usize, t: f32, noise: f32) -> f32 {
    let bar = beat / 16;
    let tick = beat % 16;
    let chords = [
        [50, 57, 60, 65, 76],
        [43, 53, 59, 64, 74],
        [48, 55, 59, 64, 74],
        [45, 52, 55, 60, 71],
    ];
    let c = chords[bar % 4];
    let x = t % 0.125;
    let u = t % 2.;
    match lane {
        0 => {
            let kick = if [0, 6, 10, 14].contains(&tick) || [1, 7, 11, 15].contains(&tick) {
                let k = t % 0.25;
                (TAU * (52. * k + 1.8 * (1. - (-65. * k).exp()))).sin() * (-19. * k).exp() * 0.63
            } else {
                0.
            };
            let snare = if tick == 4 || tick == 12 {
                (noise * 0.4 + sine(188., x) * 0.21) * (-28. * x).exp()
            } else {
                0.
            };
            kick + snare
        }
        1 => {
            noise
                * (-x * if tick % 4 == 2 { 45. } else { 115. }).exp()
                * [0.09, 0.03, 0.18, 0.045][tick % 4]
        }
        2 => {
            let n = [0, 6, 10, 14]
                .into_iter()
                .rev()
                .find(|&n| tick >= n)
                .unwrap();
            let z = u - n as f32 * 0.125;
            let freq = note(c[0] - 12 + if n == 14 { 7 } else { 0 });
            (sine(freq, z) * 0.49 + sine(2. * freq, z) * 0.09 + sine(3. * freq, z) * 0.05)
                * (z * 85.).min(1.)
                * (-4.5 * z).exp()
                * ((if n == 14 {
                    0.25
                } else if n == 0 {
                    0.75
                } else {
                    0.5
                } - z)
                    * 55.)
                    .min(1.)
        }
        3 => c[1..]
            .iter()
            .enumerate()
            .map(|(i, &n)| {
                let z = (u - i as f32 * 0.023).max(0.);
                let f = note(n);
                let a = (TAU * f * z + 1.1 * (-5. * z).exp() * sine(f * 2., z)).sin();
                (a + sine(f * 1.002, z) * 0.62)
                    * (z * 90.).min(1.)
                    * (-1.1 * z).exp()
                    * ((2. - u) * 12.).min(1.)
                    * 0.116
            })
            .sum(),
        _ => {
            let n = [0, 3, 6, 10, 12]
                .into_iter()
                .rev()
                .find(|&n| tick >= n)
                .unwrap();
            let z = u - n as f32 * 0.125;
            let pitch = match n {
                0 => c[4],
                3 => c[3] + 12,
                6 => c[2] + 12,
                10 => c[3] + 12,
                _ => c[4] + if bar.is_multiple_of(2) { 0 } else { 12 },
            };
            let f = note(pitch);
            (sine(f, z) + 0.27 * sine(2.001 * f, z)) * (z * 95.).min(1.) * (-11. * z).exp() * 0.29
        }
    }
}
pub fn after_hours() -> Session {
    let mut tracks = vec![];
    let mut seed = 123_u32;
    for (i, (name, parts, gain, pan)) in [
        ("Kick & snare", &[(0, 4), (4, 3), (7, 1)][..], -60, 0),
        ("Closed hats", &[(1, 3), (4, 4)][..], -85, -24),
        ("Sub bass", &[(0, 2), (2, 4), (6, 2)][..], -73, 0),
        ("Electric keys", &[(0, 4), (4, 4)][..], -45, -14),
        ("Glass pluck", &[(2, 2), (5, 2)][..], -72, 28),
    ]
    .into_iter()
    .enumerate()
    {
        let mut track = Track {
            gain,
            pan,
            ..Track::named(name)
        };
        if i == 4 {
            track.echo = 68;
            track.treble = 22
        }
        if i == 3 {
            track.bass = -24;
            track.treble = 16;
            track.echo = 26;
            track.compression = 30
        }
        for (k, &(bar, bars)) in parts.iter().enumerate() {
            let samples = (bar * 2 * RATE..(bar + bars) * 2 * RATE)
                .map(|j| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    let sample = voice(
                        i,
                        j * 8 / RATE,
                        j as f32 / RATE as f32,
                        seed as i32 as f32 / i32::MAX as f32,
                    );
                    [quantize(sample); 2]
                })
                .collect();
            let mut clip = Clip::new(
                Source::new(
                    &format!(
                        "{}   {:02}",
                        ["Pocket", "Sixteenths", "Pulse", "Dorian", "Prism"][i],
                        k + 1
                    ),
                    samples,
                )
                .unwrap(),
                bar * 2 * RATE,
            );
            clip.fade_out = if bar + bars == 8 { RATE / 3 } else { 240 };
            clip.fade_in = 96;
            track.clips.push(clip);
        }
        tracks.push(track)
    }
    Session {
        tracks,
        master: -15,
        bpm: 120,
    }
}
