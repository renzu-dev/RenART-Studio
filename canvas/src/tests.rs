use super::{
    demo,
    editor::{Action as A, Editor, Field, Tool},
    io,
    win::*,
};
use renart_core::{Content, Image, Result};
use std::{fs, path::PathBuf};
fn scratch(label: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("renart-{}-{}", label, std::process::id()));
    fs::create_dir_all(&p).unwrap();
    p
}
#[test]
fn actual_image_codecs_and_project() -> Result<()> {
    let _codecs = io::Codecs::start()?;
    let dir = scratch("codecs");
    let p = dir.join("roundtrip 作品.lyr");
    let mut d = demo::sample()?;
    io::save(&d, &p)?;
    d.layers[0].opacity = 69;
    io::save(&d, &p)?;
    let again = io::open(&p)?;
    assert_eq!(d, again);
    let flat = again.render();
    let png = dir.join("layered.png");
    io::export(&flat, &png)?;
    let loaded = io::load(&png)?;
    assert_eq!(loaded.w, 1280);
    assert_eq!(loaded.h, 720);
    assert_eq!(
        flat.pixels
            .iter()
            .zip(loaded.pixels.iter())
            .filter(|(a, b)| a != b)
            .count(),
        0
    );
    let jpg = dir.join("image.jpg");
    io::export(&flat, &jpg)?;
    let im = io::load(&jpg)?;
    assert_eq!((im.w, im.h), (1280, 720));
    assert!(im.pixels.iter().all(|p| p >> 24 == 255));
    let original = fs::read(&p).unwrap();
    d.layers[0].name = "x".repeat(800);
    assert!(io::save(&d, &p).is_err());
    assert_eq!(fs::read(&p).unwrap(), original);
    for file in [p, png, jpg] {
        fs::remove_file(file).unwrap();
    }
    let _ = fs::remove_dir(dir);
    Ok(())
}
#[test]
fn actions_and_history() -> Result<()> {
    let mut a = Editor::new(0)?;
    a.replace(demo::sample()?, None, "Afterglow".into());
    a.layout(1200, 760)?;
    let old = a.doc.current().unwrap().clone();
    let grip = a.grip;
    a.press(grip.l + 10, grip.t + 10, false, false)?;
    a.motion(grip.l + 55, grip.t + 29);
    a.drag = None;
    assert!(a.doc.current().unwrap().w > old.w);
    a.shortcut(90, true, false)?;
    assert_eq!(*a.doc.current().unwrap(), old);
    a.apply(Field::Text, "RENART")?;
    a.apply(Field::Size, "90")?;
    assert!(
        matches!(&a.doc.current().unwrap().content,Content::Text(t,_) if t.text=="RENART"&&t.size==90)
    );
    a.execute(A::Shadow, R::default())?;
    a.execute(A::Duplicate, R::default())?;
    a.execute(A::Flatten, R::default())?;
    assert!(matches!(
        a.doc.current().unwrap().content,
        Content::Raster(_)
    ));
    a.shortcut(46, false, false)?;
    let n = a.doc.layers.len();
    a.execute(A::Tool(Tool::Brush), R::default())?;
    let x = a.page.l + 350;
    let y = a.page.t + 80;
    let (u, v) = a.point(x, y);
    a.press(x, y, false, false)?;
    a.motion(x + 34, y + 5);
    a.drag = None;
    assert_eq!(a.doc.layers.len(), n + 1);
    assert_eq!(a.doc.current().unwrap().sample(u, v), a.ink);
    a.shortcut(90, true, false)?;
    assert_eq!(a.doc.layers.len(), n);
    a.shortcut(89, true, false)?;
    assert_eq!(a.doc.layers.len(), n + 1);
    a.execute(A::Tool(Tool::Erase), R::default())?;
    a.press(x, y, false, false)?;
    a.drag = None;
    assert_eq!(a.doc.current().unwrap().sample(u, v), 0);
    a.import(Image::new(5, 5, 0xffec183c)?, "badge")?;
    a.execute(A::Preview, R::default())?;
    a.layout(1200, 760)?;
    assert_eq!(a.page.w(), 320);
    assert_eq!((a.flat.w, a.flat.h), (1280, 720));
    assert_eq!(a.flat.pixels[360 * 1280 + 640], 0xffec183c);
    Ok(())
}
#[test]
fn inspect_layout() -> Result<()> {
    let _codecs = io::Codecs::start()?;
    let mut a = Editor::new(0)?;
    if let Some(path) = std::env::var_os("RENART_PREVIEW_DIR") {
        let dir = PathBuf::from(path);
        a.layout(1366, 830)?;
        io::export(
            &a.buffer.as_mut().unwrap().capture()?,
            &dir.join("home.png"),
        )?;
        a.ws.splash = Some(io::splash()?);
        a.layout(1366, 830)?;
        io::export(
            &a.buffer.as_mut().unwrap().capture()?,
            &dir.join("startup.png"),
        )?;
    }
    a.preset(1)?;
    if let Some(path) = std::env::var_os("RENART_PREVIEW_DIR") {
        let dir = PathBuf::from(path);
        a.layout(1920, 1010)?;
        io::export(
            &a.buffer.as_mut().unwrap().capture()?,
            &dir.join("empty.png"),
        )?;
    }
    a.replace(demo::sample()?, None, "Afterglow".into());
    a.inspector.tab = 0;
    for (w, h) in [(960, 680), (1366, 830), (1920, 1080)] {
        a.layout(w, h)?;
        for (r, action) in &a.hits {
            assert!(
                r.l >= 0 && r.r <= w && r.t >= 0 && r.b <= h,
                "{action:?} at {r:?}"
            )
        }
        let img = a.buffer.as_mut().unwrap().capture()?;
        assert_eq!(img.w, w as u32);
        if let Some(path) = std::env::var_os("RENART_PREVIEW_DIR") {
            let dir = PathBuf::from(path);
            io::export(&img, &dir.join(format!("renart-{w}.png")))?;
            if w == 1366 {
                io::save(&a.doc, &dir.join("Afterglow.lyr"))?;
                io::export(&a.flat, &dir.join("Afterglow.png"))?
            }
        }
    }
    Ok(())
}

#[test]
fn home_edit_resume_save_and_reopen() -> Result<()> {
    use crate::commands::Cmd as C;
    let dir = scratch("home");
    let db = dir.join("recent.txt");
    let project = dir.join("new.lyr");
    let mut a = Editor::new(0)?;
    assert!(a.ws.home && !a.ws.opened && a.doc.layers.is_empty());
    a.ws.db = Some(db.clone());
    a.preset(0)?;
    assert_eq!((a.doc.w, a.doc.h), (1280, 720));
    assert!(!a.ws.home && a.doc.layers.len() == 1 && a.doc.layers[0].sample(0, 0) == 0);
    a.layout(1200, 760)?;
    let x = a.page.l + 88;
    let y = a.page.t + 78;
    let r = R::default();
    for t in [Tool::Gradient, Tool::OvalSelect] {
        a.execute(A::Tool(t), r)?;
        a.press(x, y, false, false)?;
        a.release(x + 160, y + 90)?;
    }
    let p = a.point(x + 80, y + 45);
    let layer = a.doc.current().unwrap();
    let center = layer.sample(p.0, p.1);
    assert_eq!(center >> 24, 255);
    a.command(C::Mask, r)?;
    assert_eq!(a.doc.current().unwrap().sample(0, 0) >> 24, 0);
    assert_eq!(a.doc.current().unwrap().sample(p.0, p.1), center);
    a.command(C::Home, r)?;
    assert!(a.ws.home && a.ws.opened && a.dirty);
    a.command(C::Resume, r)?;
    assert!(!a.ws.home);
    a.command(C::InvertMask, r)?;
    assert_eq!(a.doc.current().unwrap().sample(p.0, p.1) >> 24, 0);
    a.execute(A::Undo, r)?;
    a.path = Some(project.clone());
    a.save(false)?;
    let mut b = Editor::new(0)?;
    b.ws.db = Some(db.clone());
    b.ws.reload();
    assert_eq!(b.ws.recent, vec![project.clone()]);
    b.execute(A::Recent(0), r)?;
    assert_eq!(a.doc, b.doc);
    b.layout(1200, 760)?;
    b.execute(A::Tool(Tool::Crop), r)?;
    b.press(x, y, false, false)?;
    b.release(x + 90, y + 60)?;
    b.shortcut(13, false, false)?;
    assert!(b.doc.w < 1280 && b.doc.h < 720);
    b.execute(A::Undo, r)?;
    assert_eq!(a.doc, b.doc);
    b.command(C::ClearHistory, r)?;
    b.ws.reload();
    assert!(b.ws.recent.is_empty() && project.exists());
    for p in [db, project] {
        fs::remove_file(p).unwrap()
    }
    let _ = fs::remove_dir(dir);
    Ok(())
}
#[test]
fn handoffs() -> Result<()> {
    let _codecs = io::Codecs::start()?;
    let dir = scratch("handoffs");
    let mut d = renart_core::Document::new(9, 8)?;
    d.add(renart_core::Layer::new(
        "A <&> \"",
        Content::Raster(Image::new(9, 8, 0xff303060)?),
    ))?;
    let copy = dir.join("picture.psd");
    io::save(&d, &copy)?;
    let mut editor = Editor::new(0)?;
    editor.preset(0)?;
    editor.load(&copy, true)?;
    assert_eq!(editor.doc.w, 1280);
    assert_eq!(editor.doc.layers.len(), 2);
    assert_eq!(editor.doc.layers[1].image(), Some(&d.render()));
    assert!(editor.path.is_none());
    fs::remove_file(copy).unwrap();
    for ext in ["ora", "otio", "svg", "json", "xmp"] {
        let p = dir.join(format!("title.{ext}"));
        crate::exchange::write(&d, &p)?;
        assert!(p.metadata().unwrap().len() > 64);
        if matches!(ext, "otio" | "xmp") {
            assert!(crate::exchange::write(&d, &p).is_err());
        }
        if ext == "otio" {
            let asset = p.with_extension("otio.png");
            assert_eq!(io::load(&asset)?, d.render());
            fs::remove_file(asset).unwrap();
        }
        fs::remove_file(p).unwrap();
    }
    let _ = fs::remove_dir(dir);
    Ok(())
}

#[test]
fn color_controls_masks_and_project() -> Result<()> {
    use crate::{commands::Cmd as C, inspector::Control as D};
    let _gdi = io::Codecs::start()?;
    let mut a = Editor::new(0)?;
    a.apply(Field::Custom, "400 x 225")?;
    let click = |a: &mut Editor, action: A, u: i32, v: i32| -> Result<()> {
        a.layout(1280, 800)?;
        let r = a
            .hits
            .iter()
            .find(|(_, op)| *op == action)
            .unwrap_or_else(|| panic!("Missing {action:?}"))
            .0;
        let x = r.l + (r.w() - 1) * u / 100;
        let y = r.t + (r.h() - 1) * v / 100;
        assert_eq!(a.hit(x, y).unwrap().1, action);
        a.press(x, y, false, false)?;
        a.release(x, y)
    };
    click(&mut a, A::Dock(D::Picker(true)), 50, 0)?;
    click(&mut a, A::Dock(D::Picker(false)), 100, 0)?;
    assert_eq!(a.ink, 0xffff0000);
    click(&mut a, A::Dock(D::Store), 50, 50)?;
    assert_eq!(a.inspector.chips, vec![0xffff0000]);
    a.apply(Field::Hex, "#8899aa")?;
    a.apply(Field::Channel(1), "149")?;
    assert_eq!(a.ink, 0xff8895aa);
    assert!(a.apply(Field::Hex, "#broken").is_err());
    a.command(C::Fill, R::default())?;
    click(&mut a, A::Dock(D::Palette(false)), 50, 50)?;
    click(&mut a, A::Dock(D::Neutral), 50, 50)?;
    let (x, y) = (a.page.l + a.page.w() / 2, a.page.t + a.page.h() / 2);
    a.press(x, y, false, false)?;
    a.release(x, y)?;
    let layer = a.doc.current().unwrap();
    let [_, r, g, b] = layer.tone_pixel(layer.raw(120, 60)).to_be_bytes();
    assert_eq!((r, g), (g, b));
    click(&mut a, A::Tone(7), 100, 50)?;
    assert_eq!(a.doc.current().unwrap().tone[2], 100);
    a.apply(Field::Adjust(8), "25")?;
    click(&mut a, A::Dock(D::Tab(2)), 50, 50)?;
    click(&mut a, A::Dock(D::Create(true)), 50, 50)?;
    click(&mut a, A::Dock(D::Paint(false)), 50, 50)?;
    let p = a.point(x, y);
    a.press(x, y, false, false)?;
    a.release(x, y)?;
    assert_eq!(a.doc.current().unwrap().sample(p.0, p.1) >> 24, 0);
    assert_eq!(a.doc.current().unwrap().raw(p.0, p.1), 0xff8895aa);
    click(&mut a, A::Dock(D::Density), 50, 50)?;
    let l = a.doc.current().unwrap();
    assert_eq!(l.mask_density, 50);
    assert_eq!(l.sample(p.0, p.1) >> 24, 127);
    click(&mut a, A::Dock(D::Enable), 50, 50)?;
    assert_eq!(a.doc.current().unwrap().sample(p.0, p.1) >> 24, 255);
    a.execute(A::Undo, R::default())?;
    assert_eq!(a.doc.current().unwrap().sample(p.0, p.1) >> 24, 127);
    click(&mut a, A::Dock(D::Soften), 50, 50)?;
    let mut buf = Vec::new();
    renart_core::project::write(&a.doc, &mut buf).unwrap();
    assert_eq!(
        renart_core::project::read(buf.as_slice(), |_| unreachable!())?,
        a.doc
    );
    click(&mut a, A::Dock(D::CollapseTools), 50, 50)?;
    a.layout(1280, 800)?;
    assert!(a.rows >= 6);
    Ok(())
}

#[test]
fn dock_sizes_and_mask_preview() -> Result<()> {
    use crate::inspector::Control as D;
    let _gdi = io::Codecs::start()?;
    let mut a = Editor::new(0)?;
    a.replace(demo::sample()?, None, "Afterglow".into());
    a.doc.active = 0;
    a.doc.layers[0].locked = false;
    a.ws.set(renart_core::tools::selection(
        a.doc.w,
        a.doc.h,
        (155, 20),
        (1190, 674),
        Tool::OvalSelect,
        &[],
    )?);
    a.command(crate::commands::Cmd::Mask, R::default())?;
    a.control(D::Soften, R::default())?;
    a.control(D::Paint(true), R::default())?;
    a.ink = 0xff479feb;
    for (w, h) in [
        (948, 660),
        (960, 680),
        (1280, 720),
        (1480, 910),
        (1920, 1010),
    ] {
        for tab in [2, 1, 0] {
            a.inspector.tab = tab;
            a.layout(w, h)?;
            for (r, op) in &a.hits {
                assert!(
                    r.l >= 0 && r.r <= w && r.t >= 0 && r.b <= h,
                    "{op:?} @ {r:?}"
                );
                if r.l >= w - crate::ui::DOCK && r.t >= 68 {
                    assert!(r.b <= h - 30, "{op:?} covers status")
                }
            }
            if tab == 2 && w == 1480 {
                if let Some(d) = std::env::var_os("RENART_PREVIEW_DIR") {
                    io::export(
                        &a.buffer.as_mut().unwrap().capture()?,
                        &PathBuf::from(d).join("mask.png"),
                    )?;
                }
            }
        }
    }
    Ok(())
}
#[test]
fn canvas_slider_history_and_render() -> Result<()> {
    use crate::{adjust::Parameter as P, inspector::Control as D};
    let _gdi = io::Codecs::start()?;
    let mut a = Editor::new(0)?;
    let mut doc = renart_core::Document::new(1224, 816)?;
    let mut base = renart_core::Layer::new("Base", Content::Rect(0xff105a60));
    base.resize(doc.w, doc.h);
    doc.add(base)?;
    let mut top = renart_core::Layer::new("Photo", Content::Raster(io::splash()?));
    top.resize(doc.w, doc.h);
    top.mask = Some(renart_core::Mask::new(doc.w, doc.h, 128)?);
    doc.add(top)?;
    let upper = renart_core::Layer::new("Top", Content::Raster(Image::new(50, 20, 0x80ff8000)?));
    doc.add(upper)?;
    doc.active = 1;
    a.replace(doc, None, "Test".into());
    a.ws.home = false;
    a.layout(1440, 900)?;
    let r = a.hits.iter().find(|(_, b)| *b == A::Tone(3)).unwrap().0;
    let x = r.l + r.w() / 2;
    a.press(x + 3, r.t, false, false)?;
    a.release(x + 3, r.t)?;
    assert!(!a.history.can_undo() && !a.dirty);
    a.press(x, r.t, false, false)?;
    for u in 0..120 {
        a.motion(r.l + u, r.t);
    }
    a.shortcut(27, false, false)?;
    assert!(!a.dirty && !a.history.can_undo());
    assert_eq!(a.doc.current().unwrap().adjustment(3), 0);
    a.press(x, r.t, false, false)?;
    a.motion(r.l, r.t);
    a.composite.wait();
    a.layout(1440, 900)?;
    assert_eq!(a.composite.display.as_ref().unwrap().w, 800);
    a.release(r.r + 50, r.t)?;
    assert_eq!(a.doc.current().unwrap().adjustment(3), 100);
    a.composite.wait();
    a.layout(1440, 900)?;
    assert!(a.composite.display.is_none());
    assert!(a.flat == a.doc.render());
    a.shortcut(90, true, false)?;
    a.layout(1440, 900)?;
    assert!(!a.history.can_undo() && a.history.can_redo());
    a.press(x, r.t, false, false)?;
    a.motion(r.r, r.t);
    a.cancel_control();
    assert!(a.history.can_redo());
    let opacity = a.hits.iter().find(|(_, b)| *b == A::Opacity).unwrap().0;
    a.press(opacity.l, opacity.t, false, false)?;
    a.release(opacity.l, opacity.t)?;
    assert_eq!(a.doc.current().unwrap().opacity, 0);
    a.press(opacity.l, opacity.t, true, false)?;
    assert_eq!(a.doc.current().unwrap().opacity, 100);
    a.execute(A::Dock(D::Tab(2)), R::default())?;
    a.layout(1440, 900)?;
    let density = a
        .hits
        .iter()
        .find(|(_, b)| *b == A::Dock(D::Density))
        .unwrap()
        .0;
    a.press(density.l, density.t, false, false)?;
    a.release(density.l, density.t)?;
    a.nudge(P::Density, 120)?;
    assert_eq!(a.doc.current().unwrap().mask_density, 1);
    a.refresh(); // Export and eyedropper must never use the transient buffer.
    assert!(a.flat == a.doc.render());
    a.composite.wait();
    a.layout(1440, 900)?;
    assert!(a.flat == a.doc.render());
    for i in 0..65 {
        a.nudge(P::Density, if i % 2 == 0 { 120 } else { -120 })?
    }
    let mut undos = 0;
    while a.history.undo(&mut a.doc) {
        undos += 1;
    }
    assert_eq!(undos, 60);
    Ok(())
}
#[test]
fn optimized_blit_matches_reference() -> Result<()> {
    let mut src = Image::new(55, 37, 0)?;
    for (i, p) in src.data().iter_mut().enumerate() {
        *p = if i % 33 == 0 { 0x80000000 } else { 0xff000000 } | ((i as u32 * 7867) & 0xffffff)
    }
    let mut s = crate::draw::Surface::new(102, 90)?;
    let rect = rect(-3, -1, 108, 98);
    s.blit(&src, rect, rect);
    let test = s.capture()?;
    for y in 0..90 {
        for x in 0..102 {
            let p = src.scaled(x + 3, y + 1, 108, 98);
            let grey = if (((x + 3) / 10) ^ ((y + 1) / 10)) & 1 == 0 {
                0xffb9bbc2
            } else {
                0xffdddee3
            };
            let expected = renart_core::composite(grey, p, 255, renart_core::Blend::Normal);
            assert_eq!(test.pixels[(y * 102 + x) as usize], expected)
        }
    }
    Ok(())
}
#[test]
#[ignore = "manual frame timing"]
fn drag_timing() -> Result<()> {
    let _codecs = io::Codecs::start()?;
    let mut a = Editor::new(0)?;
    let mut d = renart_core::Document::new(3840, 2160)?;
    let mut base = renart_core::Layer::new("Backdrop", Content::Rect(0xff454545));
    base.resize(d.w, d.h);
    d.add(base)?;
    let mut src = Image::new(d.w, d.h, 0)?;
    for (i, p) in src.data().iter_mut().enumerate() {
        *p = 0xff000000 | ((i as u32 * 127) & 0xffffff)
    }
    let mut top = renart_core::Layer::new("Test", Content::Raster(src));
    top.opacity = 85;
    top.adjust(0, 8);
    d.add(top)?;
    a.replace(d, None, "Timing".into());
    a.ws.home = false;
    a.layout(1440, 900)?;
    let r = a.hits.iter().find(|(_, b)| *b == A::Tone(7)).unwrap().0;
    a.press(r.l, r.t, false, false)?;
    a.layout(1440, 900)?;
    let mut times = Vec::new();
    for i in 1..=24 {
        let start = std::time::Instant::now();
        let x = r.l + (r.w() - 1) * i / 25;
        a.motion(x, r.t);
        a.composite.wait();
        a.layout(1440, 900)?;
        unsafe {
            GdiFlush();
        }
        times.push(start.elapsed().as_secs_f64() * 1000.);
    }
    times.sort_by(f64::total_cmp);
    let end = std::time::Instant::now();
    a.release(r.r - 1, r.t)?;
    a.composite.wait();
    a.layout(1440, 900)?;
    unsafe {
        GdiFlush();
    }
    println!(
        "Canvas 24 slider samples: median {:.2} ms p95 {:.2} ms, release {:.2} ms",
        (times[11] + times[12]) / 2.,
        times[22],
        end.elapsed().as_secs_f64() * 1000.
    );
    Ok(())
}
