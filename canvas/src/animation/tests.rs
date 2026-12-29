use super::*;
use crate::draw::Surface;
use std::fs;
fn push(a: &mut App, b: A) -> Result<()> {
    a.action(b, 100, 100, false)
}
fn capture(a: &mut App, w: i32, h: i32, name: &str) -> Result<()> {
    let mut s = Surface::new(w, h)?;
    a.preview.wait();
    a.tick()?;
    a.paint(&mut s);
    for (r, action) in &a.targets {
        assert!(
            r.l >= 0 && r.t >= 0 && r.r <= w && r.b <= h && r.w() > 0 && r.h() > 0,
            "{w}x{h} {action:?} {r:?}"
        );
        if !matches!(action, Seek | Stage) {
            assert_eq!(
                a.hit((r.l + r.r) / 2, (r.t + r.b) / 2),
                Some(*action),
                "{action:?} {w}x{h} {r:?}"
            )
        }
    }
    if let Some(p) = std::env::var_os("RENART_PREVIEW_DIR") {
        io::export(
            &s.capture()?,
            &PathBuf::from(p).join(format!("animation-{name}.png")),
        )?
    }
    Ok(())
}
#[test]
fn workspace() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.recent.clear();
    capture(&mut a, 1280, 765, "splash")?;
    a.splash = false;
    capture(&mut a, 1280, 765, "home")?;
    push(&mut a, New)?;
    capture(&mut a, 1008, 650, "empty")?;
    push(&mut a, Demo)?;
    push(&mut a, Step(62))?;
    if let Some(p) = std::env::var_os("RENART_PREVIEW_DIR") {
        let p = PathBuf::from(p).join("Orbit.ranim");
        output::save(&a.edit.a, &p)?;
        assert_eq!(output::open(&p)?, a.edit.a);
    }
    a.path = Some("Orbit.ranim".into());
    a.saved = a.edit.clone();
    capture(&mut a, 1440, 900, "edit")?;
    capture(&mut a, 1008, 650, "compact")?;
    capture(&mut a, 952, 600, "small")?;
    let old = a.edit.a.clone();
    for act in [Scale, Rotate] {
        let r = a
            .targets
            .iter()
            .find(|(_, action)| *action == act)
            .unwrap()
            .0;
        let (x, y) = ((r.l + r.r) / 2, (r.t + r.b) / 2);
        a.action(act, x, y, false)?;
        a.motion(x + 27, y + 19);
        a.release(false);
        let prop = if act == Scale { 2 } else { 3 };
        assert_ne!(a.current()?.values[prop], REST[prop]);
        push(&mut a, Undo)?;
        assert_eq!(a.edit.a, old)
    }
    let j = a.active();
    let (x, y) = (a.lanes.l + 1, a.lanes.t + 41);
    a.action(Diamond(j, 0), x, y, false)?;
    a.motion(a.lanes.r, y);
    a.release(false);
    assert_eq!(a.edit.a.tracks[j][0].frame, 15);
    push(&mut a, Undo)?;
    assert_eq!(a.edit.a, old);
    push(&mut a, Redo)?;
    assert_eq!(a.edit.f, 15);
    push(&mut a, Undo)?;
    for i in 0..5 {
        let r = a.slider(i).unwrap().track;
        a.action(Slider(i), r.l, 0, false)?;
        a.motion(r.r, 0);
        a.release(true);
        assert_eq!(a.edit.a, old);
        a.action(Slider(i), r.r, 0, false)?;
        a.motion(r.l, 0);
        a.release(false);
        assert!(a.dirty());
        assert_eq!(a.past.len(), 1);
        push(&mut a, Undo)?;
        assert_eq!(a.edit.a, old);
    }
    Ok(())
}
#[test]
fn rotate_across_seam() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.splash = false;
    push(&mut a, New)?;
    push(&mut a, Shape(false))?;
    a.stage = rect(0, 0, 640, 360);
    for sign in [-1, 1] {
        a.action(Rotate, 320, 80, false)?;
        for _ in 0..2 {
            a.motion(320 + sign * 100, 180);
            a.motion(320, 280);
            a.motion(320 - sign * 100, 180);
            a.motion(320, 80);
        }
        a.release(false);
        assert_eq!(a.current()?.values[3], sign as i16 * 720);
        push(&mut a, Undo)?;
        assert_eq!(a.current()?.values[3], 0);
    }
    Ok(())
}
#[test]
fn layer_and_key_controls() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.splash = false;
    push(&mut a, New)?;
    push(&mut a, Shape(true))?;
    a.stage = rect(0, 0, 640, 360);
    a.lanes = rect(0, 360, 951, 120);
    a.action(Seek, 240, 360, false)?;
    a.release(false);
    assert_eq!(a.edit.f, 24);
    a.action(Stage, 320, 180, false)?;
    a.motion(370, 210);
    a.release(false);
    assert_eq!(a.current()?.values, [100, 60, 100, 0, 100]);
    push(&mut a, Ease(2))?;
    push(&mut a, CopyKey)?;
    push(&mut a, Step(20))?;
    push(&mut a, PasteKey)?;
    assert_eq!(a.edit.a.tracks[0].len(), 3);
    push(&mut a, Jump(-1))?;
    assert_eq!(a.edit.f, 24);
    push(&mut a, Jump(1))?;
    assert_eq!(a.edit.f, 44);
    push(&mut a, DeleteKey)?;
    assert_eq!(a.edit.a.tracks[0].len(), 2);
    push(&mut a, AddKey)?;
    a.apply_number(2, "240")?;
    a.action(Slider(2), 0, 0, true)?;
    assert_eq!(a.current()?.values[2], 100);
    push(&mut a, Undo)?;
    a.apply_number(3, "-45")?;
    a.nudge(4, -60)?;
    a.nudge(4, -60)?;
    assert_eq!(a.current()?.values, [100, 60, 240, -45, 99]);
    assert!(a.apply_number(4, "150").is_err());
    assert!(a.apply_number(5, "30").is_err());
    a.apply_number(6, "30")?;
    assert_eq!(a.edit.a.fps, 30);
    push(&mut a, Reset)?;
    assert_eq!(a.current()?.values, REST);
    push(&mut a, Duplicate)?;
    push(&mut a, Shift(-1))?;
    assert_eq!(a.active(), 0);
    push(&mut a, Remove)?;
    push(&mut a, Eye(0))?;
    assert!(!a.edit.a.doc.layers[0].visible);
    push(&mut a, Lock(0))?;
    assert!(push(&mut a, Remove).is_err());
    assert!(push(&mut a, AddKey).is_err());
    push(&mut a, Shape(false))?;
    a.apply_number(8, "North")?;
    a.apply_number(7, "Title")?;
    assert_eq!(a.edit.a.doc.current().unwrap().name, "Title");
    push(&mut a, Onion)?;
    push(&mut a, PathView)?;
    push(&mut a, Loop)?;
    assert!(a.onion && a.paths && !a.repeat);
    push(&mut a, Zoom(1))?;
    assert_eq!(a.zoom, 2);
    push(&mut a, Zoom(0))?;
    push(&mut a, Play)?;
    a.start = Some((Instant::now() - std::time::Duration::from_secs(10), 44));
    a.tick()?;
    assert_eq!(a.edit.f, 95);
    assert!(a.start.is_none());
    Ok(())
}
#[test]
fn interchange_and_sequence() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let tmp = std::env::temp_dir().join(format!(
        "Renart-motion-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&tmp).unwrap();
    let mut m = Motion::new(80, 50)?;
    m.frames = 9;
    for (i, color) in [0xffee5522, 0xff19ccee].into_iter().enumerate() {
        let l = Layer::new("Layer", Content::Raster(Image::new(15, 11, color)?))
            .at(5 + i as i32 * 30, 20);
        m.add(l)?;
    }
    for ext in ["lyr", "psd"] {
        let p = tmp.join(format!("input.{ext}"));
        io::save(&m.doc, &p)?;
        let project = output::open(&p)?;
        assert_eq!(project.tracks.len(), 2);
        assert_eq!(project.full(0)?, m.full(0)?);
    }
    m.tracks[0][0].ease = 1;
    m.set(
        0,
        Key {
            frame: 8,
            values: [42, 7, 120, 30, 30],
            ease: 0,
        },
    )?;
    let job = Job::default();
    for ext in ["png", "ora", "psd", "frames", "apng", "json"] {
        let path = tmp.join(format!("out.{ext}"));
        job.run(&m, 4, &path)?;
        assert!(path.exists());
    }
    let frames = tmp.join("out.frames");
    assert_eq!(fs::read_dir(&frames).unwrap().count(), 9);
    assert!(job.run(&m, 0, &frames).is_err());
    assert_eq!(
        io::load(&frames.join("frame-0004.png"))?,
        io::load(&tmp.join("out.png"))?
    );
    let before = fs::read(tmp.join("out.apng")).unwrap();
    job.cancel.store(true, Ordering::Relaxed);
    assert!(job.run(&m, 0, &tmp.join("out.apng")).is_err());
    assert_eq!(before, fs::read(tmp.join("out.apng")).unwrap());
    if let Some(p) = std::env::var_os("RENART_PREVIEW_DIR") {
        let dir = PathBuf::from(p);
        for ext in ["png", "ora", "psd", "json", "apng"] {
            fs::copy(
                tmp.join(format!("out.{ext}")),
                dir.join(format!("alpha.{ext}")),
            )
            .unwrap();
        }
        output::save(&m, &dir.join("alpha.ranim"))?;
    }
    fs::remove_dir_all(tmp).unwrap();
    Ok(())
}
