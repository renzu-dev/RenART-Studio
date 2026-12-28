use super::*;
use crate::{
    draw::{text_image, Surface},
    media::Asset,
};
use renart_core::{Content, Document, Layer, Type};
use std::{fs, os::windows::process::CommandExt, process::Command};
fn capture(a: &mut App, w: i32, h: i32, name: &str) -> Result<()> {
    let mut s = Surface::new(w, h)?;
    a.paint(&mut s);
    for (r, button) in &a.targets {
        assert!(
            r.l >= 0 && r.t >= 0 && r.r <= w && r.b <= h,
            "{w}x{h} {r:?} {button:?}"
        );
        if !matches!(button, Seek | Grab(_)) {
            assert_eq!(
                a.hit(r.l + r.w() / 2, r.t + r.h() / 2),
                Some(*button),
                "{button:?} {r:?}"
            )
        }
    }
    if let Some(p) = std::env::var_os("RENART_PREVIEW_DIR") {
        io::export(
            &s.capture()?,
            &PathBuf::from(p).join(format!("video-{name}.png")),
        )?
    }
    Ok(())
}
fn titles() -> Result<Document> {
    let mut d = Document::new(1280, 720)?;
    for (t, size, x, y) in [
        ("T I D A L    /    0 1", 28, 79, 238),
        ("BREAK", 103, 74, 278),
        ("WATER", 103, 74, 382),
    ] {
        let ty = Type {
            text: t.into(),
            size,
            face: 0,
            color: 0xfff7fbff,
            shadow: false,
            outline: 0,
        };
        let im = text_image(&ty)?;
        d.add(Layer::new(t, Content::Text(ty, im)).at(x, y))?
    }
    Ok(d)
}
#[test]
fn layout_and_gestures() -> Result<()> {
    let _gd = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.ready = true;
    a.recent.clear();
    capture(&mut a, 1240, 760, "splash")?;
    a.splash = false;
    capture(&mut a, 1240, 760, "home")?;
    a.home = false;
    capture(&mut a, 1008, 655, "empty")?;
    let surf = io::memory_image(include_bytes!("../../assets/surf.jpg"))?;
    let bird = io::splash()?;
    if let Some(p) = std::env::var_os("RENART_PREVIEW_DIR") {
        io::save(&titles()?, &PathBuf::from(p).join("Opening.psd"))?;
    }
    let title = titles()?.render();
    let mut d = Document::new(1280, 720)?;
    let mut layer = Layer::new("Surf", Content::Raster(surf.clone()));
    layer.resize(1280, 854);
    layer.y = -67;
    d.add(layer)?;
    d.add(Layer::new("Title", Content::Raster(title.clone())))?;
    a.monitor = Some(d.render());
    let peaks: Arc<Vec<u8>> = Arc::new(
        (0..2048)
            .map(|i| {
                let t = i as f32;
                (42. + (t * 0.941).sin().abs()
                    * 194.
                    * (t * 0.031).sin().abs()
                    * (t * 0.153).cos().abs()) as u8
            })
            .collect(),
    );
    for (p, im, len) in [
        ("Breakwater.mov", surf, 260),
        ("Flight.mp4", bird, 140),
        ("Nightfall.mp4", a.cover.clone(), 170),
    ] {
        let mut asset = Asset::fixture(p.into(), im);
        asset.kind = Kind::Movie;
        asset.audio = true;
        asset.duration = 520;
        asset.peaks = peaks.clone();
        a.plan.bin.push(asset);
        a.plan.seq.clips.push(Shot::new(p.into(), len))
    }
    a.plan.bin.push(Asset::fixture("Opening.psd".into(), title));
    a.plan.seq.art = Some(Shot {
        at: 27,
        ..Shot::new("Opening.psd".into(), 158)
    });
    let mut audio = Asset::fixture("Tide.wav".into(), Image::new(2, 2, 0)?);
    audio.thumb = None;
    audio.peaks = peaks;
    audio.kind = Kind::Sound;
    audio.audio = true;
    audio.duration = 540;
    a.plan.bin.push(audio);
    a.plan.seq.bed = Some(Shot {
        at: 30,
        gain: 60,
        ..Shot::new("Tide.wav".into(), 540)
    });
    a.frame = 131;
    a.status = "Space  Play     •     S  Split     •     Drag a clip edge to trim".into();
    a.plan.verify()?;
    a.path = Some("Coastal study.rvideo".into());
    a.saved = a.plan.seq.clone();
    capture(&mut a, 1008, 655, "compact")?;
    capture(&mut a, 1440, 900, "edit")?;
    a.action(Split, 0, 0, false)?;
    assert_eq!(a.plan.seq.clips[1].src, 131);
    a.action(Undo, 0, 0, false)?;
    assert_eq!(a.plan.seq, a.saved);
    let r = a.slider().unwrap().track;
    a.action(Gain, r.l, 0, false)?;
    a.motion(r.r);
    a.release(true);
    assert_eq!(a.plan.seq, a.saved);
    a.action(Gain, r.l, 0, false)?;
    a.motion(r.r);
    a.release(false);
    assert_eq!(a.plan.seq.clips[0].gain, 200);
    assert_eq!(a.history.len(), 1);
    a.action(Undo, 0, 0, false)?;
    a.action(Grab(Cut(0)), 150, 0, false)?;
    a.motion(1320);
    a.release(false);
    assert_eq!(a.plan.seq.clips[2].name(), "Breakwater.mov");
    a.action(Undo, 0, 0, false)?;
    a.action(Edge(Cut(0), true), 90, 0, false)?;
    a.motion(149);
    a.release(false);
    assert!(a.plan.seq.clips[0].src > 0);
    assert_eq!(a.plan.seq.art.unwrap().at, 27);
    Ok(())
}
#[test]
#[ignore = "requires a local FFmpeg build with libx264, lavfi and AAC"]
fn video_round_trip() -> Result<()> {
    let _gd = io::Codecs::start()?;
    let root = std::env::temp_dir().join(format!(
        "RenART-edit-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let movie = root.join("Shot A.mp4");
    let still = root.join("Second.png");
    let audio = root.join("Music.wav");
    let psd = root.join("Overlay.psd");
    let ff = |args: &[&str], p: &Path| {
        assert!(Command::new("ffmpeg")
            .creation_flags(0x08000000)
            .args(["-v", "error", "-nostdin"])
            .args(args)
            .arg(p)
            .status()
            .unwrap()
            .success())
    };
    ff(
        &[
            "-f",
            "lavfi",
            "-i",
            "color=red:s=320x180:r=30:d=2",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=880:duration=2",
            "-c:v",
            "libx264",
            "-c:a",
            "aac",
        ],
        &movie,
    );
    ff(
        &["-f", "lavfi", "-i", "sine=frequency=330:duration=2"],
        &audio,
    );
    io::export(&Image::new(320, 180, 0xff0000ff)?, &still)?;
    let mut d = Document::new(320, 180)?;
    let mut l = Layer::new("White", Content::Rect(0xffffffff));
    l.resize(96, 64);
    d.add(l)?;
    io::save(&d, &psd)?;
    let mut p = load(
        Plan::default(),
        vec![movie.clone(), still, audio],
        Import,
        0,
        None,
    )?
    .plan;
    p = load(p, vec![psd], Title, 8, None)?.plan;
    p.seq.format = 3;
    p.seq.clips[0].src = 7;
    p.seq.clips[0].len = 30;
    p.seq.clips[1].len = 30;
    p.seq.art.as_mut().unwrap().len = 22;
    p.seq.bed.as_mut().unwrap().at = 35;
    let project = root.join("Edit.rvideo");
    files::write(&project, &p.seq.encode()?, "rvideo")?;
    let load2 = load(Plan::default(), vec![], Open, 0, Some(project.clone()))?;
    assert_eq!(load2.plan.seq, p.seq);
    let rx = media::play(p.clone(), 0, false)?;
    let mut n = 0;
    for item in rx {
        let item = item?;
        assert_eq!(item.frame, n);
        let px = item.image.pixels[12 * 640 + 10] & 0xffffff;
        if (8..30).contains(&n) {
            assert!(px & 255 > 210, "no title at {n}")
        } else if n < 30 {
            assert!(
                px >> 16 > 210 && px & 255 < 50,
                "expected red at {n} {px:x}"
            )
        } else {
            assert!(
                px & 255 > 210 && px >> 16 < 50,
                "expected blue at {n} {px:x}"
            )
        }
        if n == 32 {
            assert!(item.samples.iter().all(|v| *v == 0))
        }
        if n == 10 || n == 40 {
            assert!(item.samples.iter().any(|v| *v != 0))
        }
        n += 1
    }
    assert_eq!(n, 60);
    let out = root.join("Final.mp4");
    render(&project, &out)?;
    let m = media::probe(out.clone())?;
    assert_eq!((m.size, m.duration, m.audio), ((1280, 720), 60, true));
    let q = load(Plan::default(), vec![out.clone()], Import, 0, None)?.plan;
    for f in [0, 7, 8, 18, 29, 30, 59] {
        let im = q.frame(f)?;
        let expected = p.frame(f)?;
        for i in [12 * 640 + 10, 155 * 640 + 320] {
            for shift in [0, 8, 16] {
                assert!(
                    ((im.pixels[i] >> shift) & 255u32)
                        .abs_diff((expected.pixels[i] >> shift) & 255u32)
                        < 25,
                    "frame {f}"
                )
            }
        }
    }
    let original = fs::read(&out).unwrap();
    assert!(p
        .export(&out, &AtomicBool::new(true), &AtomicUsize::new(0))
        .is_err());
    assert_eq!(original, fs::read(&out).unwrap());
    drop((p, load2, q));
    for file in fs::read_dir(&root).unwrap() {
        fs::remove_file(file.unwrap().path()).unwrap()
    }
    fs::remove_dir(root).unwrap();
    Ok(())
}
