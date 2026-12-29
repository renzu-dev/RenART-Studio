use super::*;
fn session(samples: Vec<Frame>) -> Session {
    let mut s = Session::default();
    s.tracks[0]
        .clips
        .push(Clip::new(Source::new("tone", samples).unwrap(), 0));
    s
}
fn play(s: &Session, step: usize) -> Vec<Frame> {
    let mut m = Mixer::default();
    let mut out = vec![[0; 2]; s.duration()];
    for (i, buf) in out.chunks_mut(step).enumerate() {
        m.render(s, i * step, buf);
    }
    out
}
#[test]
fn split_in_fade_is_lossless() {
    let mut s = session(vec![[14000, 6000]; 400]);
    let c = &mut s.tracks[0].clips[0];
    c.fade_in = 130;
    c.fade_out = 140;
    c.start = 41;
    let before = play(&s, 17);
    s.tracks[0].cut(0, 61).unwrap();
    s.tracks[0].cut(1, 371).unwrap();
    assert_eq!(s.frames(), 400);
    assert_eq!(before, play(&s, 41));
    let mut file = vec![];
    write_session(&s, &mut file).unwrap();
    assert!(file.len() < 1900);
    assert_eq!(before, play(&read_session(file.as_slice()).unwrap(), 128));
    for n in [0, 1, 15, 182, file.len() - 1] {
        assert!(read_session(&file[..n]).is_err())
    }
}
#[test]
fn pan_mute_solo_and_clipping() {
    let mut s = session(vec![[28000, -28000]; 40]);
    s.tracks.push(s.tracks[0].clone());
    assert_eq!(play(&s, 10)[0], [32767, -32768]);
    s.tracks[0].pan = -100;
    s.tracks[0].solo = true;
    assert_eq!(play(&s, 7)[4], [28000, 0]);
    s.tracks[0].mute = true;
    assert_eq!(play(&s, 13)[30], [0, 0]);
}
#[test]
fn crossfade_and_flip() {
    let mut s = session(vec![[8000, 4000]; 100]);
    let t = &mut s.tracks[0];
    t.clips.push(t.clips[0].clone());
    t.clips[1].start = 65;
    t.crossfade(1).unwrap();
    assert_eq!(play(&s, 256), vec![[8000, 4000]; 165]);
    let mut s = session((0..200).map(|i| [i, -i]).collect());
    let c = &mut s.tracks[0].clips[0];
    c.trim_right(160);
    c.trim_left(50);
    c.flip();
    assert_eq!(play(&s, 88)[50], [159, -159]);
    assert_eq!(play(&s, 88)[159], [50, -50]);
}
#[test]
fn peaks_match_pcm() {
    let data: Vec<_> = (0..145632)
        .map(|i| [(i * 71) as i16, (i * 109) as i16])
        .collect();
    let src = Source::new("wave", data.clone()).unwrap();
    for k in [1, 55, 128, 305, 2048, 2901, 18000, 58073, 130000] {
        for l in [0, 1, 300, 9301] {
            assert_eq!(src.peak(l, l + k), peak(&data[l..l + k]))
        }
    }
}
#[test]
fn echo_and_eq_survive_any_block_size() {
    let mut s = session(vec![[32000, -23000]; 80]);
    let dry = play(&s, 103);
    let t = &mut s.tracks[0];
    t.echo = 50;
    t.bass = -60;
    t.treble = 30;
    t.compression = 90;
    let wet = play(&s, 211);
    assert_ne!(wet[40], dry[40]);
    assert_ne!(wet[RATE / 4], [0, 0]);
    assert_eq!(wet, play(&s, 4096));
    s.tracks[0].bypass = true;
    assert_eq!(play(&s, 32), dry);
}
#[test]
fn wav_roundtrip_and_size_checks() {
    let s = session(vec![[1, 7], [5000, -32768], [32767, -91]]);
    let mut data = vec![];
    write_wav(&s, &mut data).unwrap();
    let src = read_wav(data.as_slice(), "clip", 3).unwrap();
    assert_eq!(src.samples, play(&s, 512));
    assert!(read_wav(data.as_slice(), "clip", 2).is_err());
    assert!(read_wav(&data[..54], "clip", 100).is_err());
    data[24..28].fill(0);
    assert!(read_wav(data.as_slice(), "clip", 100).is_err());
}
#[test]
fn demo_mixes_with_headroom() {
    let s = after_hours();
    let mut file = vec![];
    write_session(&s, &mut file).unwrap();
    let s2 = read_session(file.as_slice()).unwrap();
    assert_eq!(s2.tracks.len(), 5);
    assert_eq!(play(&s, 128), play(&s2, 1024));
    let lv = write_wav(&s2, std::io::sink()).unwrap();
    assert!(
        lv.output.iter().all(|p| *p > 0.25 && *p < 1.),
        "{:?}",
        lv.output
    );
}
#[test]
fn timed_export_preserves_sample_alignment() {
    let s = session((0..8000).map(|n| [n, -n]).collect());
    let mut wav = Vec::new();
    write_range(&s, 51, 7149, &mut wav).unwrap();
    assert_eq!(
        read_wav(wav.as_slice(), "excerpt", 8000).unwrap().samples,
        play(&s, 100)[51..7149]
    );
    assert!(write_range(&s, 145, 140, std::io::sink()).is_err());
    assert!(write_range(&s, 0, 8001, std::io::sink()).is_err());
}
#[test]
fn malformations_cannot_cross_source_boundaries() {
    let mut s = session(vec![[11000, -53]; 5]);
    let mut bytes = vec![];
    write_session(&s, &mut bytes).unwrap();
    s.tracks[0].clips[0].offset = 1;
    assert!(s.check().is_err());
    for idx in 0..bytes.len() {
        let mut v = bytes.clone();
        v[idx] = 255;
        if let Ok(d) = read_session(v.as_slice()) {
            assert!(d.check().is_ok())
        }
    }
}
#[test]
fn fader_ramps_without_discontinuity() {
    let mut m = Mixer::default();
    let mut s = session(vec![[21000, 21000]; 2000]);
    let mut out = [[0; 2]; 512];
    m.render(&s, 0, &mut out);
    s.tracks[0].mute = true;
    m.render(&s, 512, &mut out);
    assert!(out[0][0] > 20000);
    assert_eq!(out[240][1], 0);
    assert!(out
        .windows(2)
        .all(|p| p[1][0] <= p[0][0] && (p[0][0] - p[1][0]) <= 88));
}
