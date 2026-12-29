use super::*;
use crate::draw::Surface;
fn shot(a: &mut App, w: i32, h: i32, name: &str) -> Result<()> {
    let mut s = Surface::new(w, h)?;
    a.paint(&mut s);
    for &(r, action) in &a.targets {
        assert!(
            r.l >= 0 && r.t >= 0 && r.r <= w && r.b <= h,
            "{action:?} {r:?} {w}x{h}"
        );
        if !matches!(action, Select(_)) {
            assert_eq!(
                a.hit((r.l + r.r) / 2, (r.t + r.b) / 2),
                Some(action),
                "{name}: {r:?}"
            );
        }
    }
    if let Some(dir) = std::env::var_os("RENART_PREVIEW_DIR") {
        io::export(
            &s.capture()?,
            &PathBuf::from(dir).join(format!("audio-{name}.png")),
        )?
    }
    Ok(())
}
fn click(a: &mut App, action: A) -> Result<()> {
    let r = a
        .targets
        .iter()
        .find(|e| e.1 == action)
        .unwrap_or_else(|| panic!("Missing target {action:?}"))
        .0;
    let (x, y) = ((r.l + r.r) / 2, (r.t + r.b) / 2);
    assert_eq!(a.hit(x, y), Some(action));
    a.action(action, x, y, false)?;
    if a.dragging() {
        a.release(false)
    }
    Ok(())
}
#[test]
fn workspace() -> Result<()> {
    let _gd = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.recent.clear();
    shot(&mut a, 1220, 760, "splash")?;
    a.splash = false;
    shot(&mut a, 1100, 710, "home")?;
    click(&mut a, New)?;
    shot(&mut a, 1008, 646, "blank")?;
    a.action(Demo, 0, 0, false)?;
    a.cursor = RATE * 6 + RATE / 4;
    let mut mixer = Mixer::default();
    a.levels = mixer.render(&a.edit.s, a.cursor, &mut [[0, 0]; 4800]);
    shot(&mut a, 1440, 852, "edit")?;
    shot(&mut a, 1008, 644, "compact")?;
    shot(&mut a, 1366, 768, "laptop")?;
    if let Some(dir) = std::env::var_os("RENART_PREVIEW_DIR") {
        let dir = PathBuf::from(dir);
        let path = dir.join("After-Hours.raudio");
        output::save(&a.edit.s, &path)?;
        let s = output::open(&path)?;
        assert_eq!(s.tracks.len(), 5);
        output::export(&s, &dir.join("After-Hours.wav"), "wav")?;
        let p = dir.join("After-Hours.stems");
        if !p.exists() {
            output::export(&s, &p, "stems")?;
        }
        assert!(output::export(&s, &p, "stems").is_err());
    }
    Ok(())
}
#[test]
fn timeline_edits_and_history() -> Result<()> {
    let _gd = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.splash = false;
    let mut s = Surface::new(1280, 724)?;
    a.action(New, 0, 0, false)?;
    a.origin = 0;
    a.take(vec![[500, -500]; RATE * 4])?;
    a.paint(&mut s);
    let x = a.px(RATE);
    let y = a.stage.t + 39;
    a.action(Ruler, x, a.stage.t - 8, false)?;
    a.release(false);
    let at = a.cursor;
    a.action(Ruler, x, a.stage.t - 8, false)?;
    a.motion(a.px(RATE * 2), a.stage.t - 8);
    a.release(false);
    assert_eq!(a.range, Some((at, a.time(a.px(RATE * 2)))));
    a.action(Ruler, x, a.stage.t - 8, false)?;
    a.release(false);
    assert_eq!(a.range, None);
    click(&mut a, Split)?;
    assert_eq!(a.edit.clip().unwrap().start, at);
    click(&mut a, Reverse)?;
    assert!(a.edit.clip().unwrap().reverse);
    a.paint(&mut s);
    click(&mut a, Undo)?;
    assert!(!a.edit.clip().unwrap().reverse);
    a.paint(&mut s);
    click(&mut a, Redo)?;
    assert!(a.edit.clip().unwrap().reverse);
    let x = a.px(at) + 2;
    a.action(Stage, x, y, false)?;
    a.motion(x + 27, y);
    a.release(false);
    assert!(a.edit.clip().unwrap().start > at);
    a.action(AddTrack, 0, 0, false)?;
    a.paint(&mut s);
    let x = a.px(RATE * 2);
    a.action(Stage, x, y, false)?;
    a.motion(x + 12, y + a.lane);
    a.release(true);
    assert_eq!(a.edit.s.tracks[0].clips.len(), 2);
    a.action(Stage, x, y, false)?;
    a.motion(x + 12, y + a.lane);
    a.release(false);
    assert_eq!(a.edit.row, 1);
    assert_eq!(a.edit.track().clips.len(), 1);
    a.action(Copy, 0, 0, false)?;
    a.cursor = RATE * 5;
    a.action(Paste, 0, 0, false)?;
    assert_eq!(a.edit.track().clips.len(), 2);
    a.action(Delete, 0, 0, false)?;
    assert_eq!(a.edit.track().clips.len(), 1);
    a.apply_number(11, "Vox")?;
    a.apply_number(0, "-9.4")?;
    assert_eq!(a.edit.track().gain, -94);
    a.paint(&mut s);
    let r = a.sliders[0];
    a.action(Slider(0), r.l, 0, false)?;
    a.motion(r.r, 0);
    assert_eq!(a.edit.track().gain, 120);
    a.release(true);
    assert_eq!(a.edit.track().gain, -94);
    click(&mut a, Solo(1))?;
    assert!(a.edit.track().solo);
    click(&mut a, Mute(1))?;
    assert!(!a.edit.track().solo && a.edit.track().mute);
    assert_eq!(a.shortcut(83, true, false), Some(Save));
    assert_eq!(a.shortcut(83, false, false), Some(Split));
    Ok(())
}
