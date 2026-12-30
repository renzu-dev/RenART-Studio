use super::*;
use crate::draw::Surface;
fn shot(app: &mut App, w: i32, h: i32, name: &str) -> Result<()> {
    let mut s = Surface::new(w, h)?;
    app.paint(&mut s);
    for &(r, a) in &app.hits {
        assert!(
            r.l >= 0 && r.r <= w && r.t >= 0 && r.b <= h && r.w() > 0 && r.h() > 0,
            "{name} {a:?} {r:?}"
        );
        assert_eq!(
            app.hit((r.l + r.r) / 2, (r.t + r.b) / 2),
            Some(a),
            "{name} {r:?}"
        );
    }
    if let Some(dir) = std::env::var_os("RENART_PREVIEW_DIR") {
        io::export(
            &s.capture()?,
            &PathBuf::from(dir).join(format!("layout-{name}.png")),
        )?
    }
    Ok(())
}
#[test]
fn workspace() -> Result<()> {
    let _c = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.recents.clear();
    shot(&mut a, 1280, 780, "splash")?;
    a.splash = false;
    shot(&mut a, 1280, 780, "home")?;
    a.action(Demo, 0, 0, false)?;
    shot(&mut a, 1366, 810, "edit")?;
    assert!(a.flow.overflow.is_empty(), "{:?}", a.flow.overflow);
    if let Some(path) = std::env::var_os("RENART_PREVIEW_DIR") {
        let d = PathBuf::from(path);
        for ext in ["rlayout", "pdf", "png", "psd"] {
            output::save(
                &a.st.b,
                &d.join(format!("Tideline.{ext}")),
                0,
                output::Pdf::Trim,
            )?
        }
        output::save(
            &a.st.b,
            &d.join("Tideline-Bleed.pdf"),
            0,
            output::Pdf::Bleed,
        )?;
        assert_eq!(output::open(&d.join("Tideline.rlayout"))?, a.st.b)
    }
    a.action(Page(1), 0, 0, false)?;
    shot(&mut a, 1008, 644, "compact")?;
    a.st.sel = Some(a.st.b.pages[1].len() - 1);
    a.doc = false;
    shot(&mut a, 1280, 780, "story")?;
    a.action(Page(2), 0, 0, false)?;
    shot(&mut a, 1200, 790, "last")?;
    Ok(())
}

#[test]
fn threaded_editing_and_undo() -> Result<()> {
    let _c = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.splash = false;
    a.action(Blank(1), 0, 0, false)?;
    shot(&mut a, 1008, 644, "blank")?;
    let (x, y) = (a.page.l + 25, a.page.t + 20);
    a.action(Tool(1), 0, 0, false)?;
    a.action(Stage, x, y, false)?;
    a.motion(x + 96, y + 36);
    a.release(false);
    assert_eq!(a.st.b.pages[0].len(), 1);
    let long = "Black sand. White foam. ".repeat(41);
    a.action(EditText, 0, 0, false)?;
    assert_eq!(a.field.take().unwrap().0, usize::MAX);
    a.apply_number(usize::MAX, &long)?;
    shot(&mut a, 1008, 644, "overset")?;
    assert_eq!(a.flow.overflow, vec![(0, 1)]);
    let before = a.st.b.clone();
    a.action(Continue, 0, 0, false)?;
    shot(&mut a, 1008, 644, "continued")?;
    assert!(a.flow.overflow.is_empty());
    let story = a.st.frame().unwrap().story().unwrap();
    assert_eq!(a.flow.frames[&1].end, a.flow.frames[&2].start);
    a.action(Separate, 0, 0, false)?;
    assert_eq!(a.st.b.stories.len(), 2);
    let suffix = a.st.frame().unwrap().story().unwrap();
    assert_eq!(
        format!("{}{}", a.st.b.stories[&story], a.st.b.stories[&suffix]),
        long
    );
    a.action(Undo, 0, 0, false)?;
    a.action(Undo, 0, 0, false)?;
    assert_eq!(a.st.b, before);
    a.action(Link, 0, 0, false)?;
    a.action(AddPage, 0, 0, false)?;
    a.action(Stage, x, y, false)?;
    a.motion(x + 194, y + 201);
    a.release(false);
    assert_eq!(a.st.frame().unwrap().story(), Some(story));
    a.action(Order(false), 0, 0, false)?;
    a.reflow();
    assert_eq!(a.flow.frames[&2].start, 0);
    a.action(Copy, 0, 0, false)?;
    a.action(Paste, 0, 0, false)?;
    assert_ne!(a.st.frame().unwrap().story(), Some(story));
    a.action(Remove, 0, 0, false)?;
    assert_eq!(a.st.b.stories.len(), 1);
    a.action(CopyPage, 0, 0, false)?;
    assert_eq!(a.st.b.pages.len(), 3);
    Ok(())
}
#[test]
fn drag_snap_and_lock() -> Result<()> {
    let _c = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.splash = false;
    a.action(Blank(1), 0, 0, false)?;
    shot(&mut a, 1280, 720, "page")?;
    let (x, y) = (a.page.l + (a.z * 36.) as i32, a.page.t + 70);
    a.action(Tool(2), 0, 0, false)?;
    a.action(Stage, x + 1, y, false)?;
    a.motion(x + 170, y + 95);
    a.release(false);
    let r = a.st.frame().unwrap().rect;
    assert_eq!(r.x, 36.);
    let sr = a.screen(r);
    a.action(Stage, sr.r, sr.b, false)?;
    a.motion(sr.r + 1, sr.b);
    a.release(false);
    assert_eq!(a.st.frame().unwrap().rect, r);
    a.action(Stage, sr.r, sr.b, false)?;
    a.motion(sr.r + 23, sr.b + 34);
    a.release(true);
    assert_eq!(a.st.frame().unwrap().rect, r);
    a.action(Stage, sr.r, sr.b, false)?;
    a.motion(sr.r + 23, sr.b + 34);
    a.release(false);
    assert!(a.st.frame().unwrap().rect.w > r.w + 5.);
    a.action(Undo, 0, 0, false)?;
    assert_eq!(a.st.frame().unwrap().rect, r);
    shot(&mut a, 1008, 644, "box")?;
    let rail = a.hits.iter().find(|(_, act)| *act == Slider(2)).unwrap().0;
    a.action(Slider(2), rail.l, rail.t, false)?;
    a.motion(rail.r, rail.t);
    a.release(true);
    assert_eq!(a.st.frame().unwrap().rect, r);
    a.action(Lock, 0, 0, false)?;
    assert!(a.apply_number(0, "11").is_err());
    a.action(Lock, 0, 0, false)?;
    a.action(Swatch(0xf01332), 0, 0, false)?;
    a.action(Duplicate, 0, 0, false)?;
    assert_eq!(a.st.b.pages[0][1].ink, 0xf01332);
    Ok(())
}
#[test]
fn sample_banner_and_artwork() -> Result<()> {
    let _c = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.splash = false;
    a.action(Demo, 0, 0, false)?;
    a.st.sel = Some(1);
    shot(&mut a, 1008, 644, "photo")?;
    let tmp = std::env::temp_dir().join(format!("renart-layout-{}", std::process::id()));
    std::fs::create_dir(&tmp).map_err(|e| e.to_string())?;
    for ext in ["psd", "lyr", "jpg", "png"] {
        let p = tmp.join(format!("frame.{ext}"));
        output::save(&a.st.b, &p, 0, output::Pdf::Trim)?;
        a.add(vec![p.clone()], Replace)?;
        assert_eq!(a.st.frame().unwrap().image_rect().unwrap().1.w, 1224);
        a.action(Undo, 0, 0, false)?;
        std::fs::remove_file(p).map_err(|e| e.to_string())?;
    }
    std::fs::remove_dir(tmp).map_err(|e| e.to_string())?;
    if let Some(path) = std::env::var_os("RENART_PREVIEW_DIR") {
        let d = PathBuf::from(path);
        a.reflow();
        let mut s = Surface::new(1024, 520)?;
        s.shade(rect(0, 0, 1024, 520), |x, y, _| {
            crate::draw::mix(0x140f16, 0xdc5b49, ((x + y / 2) * 170 / 1024) as u32)
        });
        for (p, x, y) in [(1, 639, 74), (0, 325, 26)] {
            let r = rect(x, y, 350, 453);
            for pad in (1..30).rev() {
                s.shade(rect(x + 10, y + 9, 350, 453).inset(-pad), |_, _, c| {
                    crate::draw::mix(c, 0x0c0508, 8)
                })
            }
            let image = a.metrics.page(&a.st.b, p, &a.flow, 1.5)?;
            s.blit(&image, r, r)
        }
        io::export(&s.capture()?, &d.join("tideline-cover.png"))?;
        output::save(
            &a.st.b,
            &d.join("Tideline-Raster.pdf"),
            0,
            output::Pdf::Raster,
        )?;
    }
    Ok(())
}
