use super::*;
use std::{
    fs,
    time::{Duration, Instant},
};
struct Temp(PathBuf);
impl Temp {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "renart-photo-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn photo(&self, name: &str, asset: &str) -> PathBuf {
        let dst = self.0.join(name);
        fs::copy(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(asset),
            &dst,
        )
        .unwrap();
        dst
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn capture(a: &mut App, w: i32, h: i32, name: &str) -> Result<()> {
    let mut screen = Surface::new(w, h)?;
    a.paint(&mut screen);
    for (r, b) in &a.targets {
        assert!(
            r.l >= 0 && r.t >= 0 && r.r <= w && r.b <= h,
            "{b:?} {r:?} {w} {h}"
        );
        assert_eq!(
            a.hit(r.l + r.w() / 2, r.t + r.h() / 2),
            Some(*b),
            "{b:?} {r:?} {w} {h}"
        )
    }
    if let Some(d) = std::env::var_os("RENART_PREVIEW_DIR") {
        io::export(
            &screen.capture()?,
            &PathBuf::from(d).join(format!("photo-{name}.png")),
        )?
    }
    Ok(())
}
#[test]
fn workspace() -> Result<()> {
    let _gdi = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.recent.clear();
    capture(&mut a, 1200, 740, "splash")?;
    a.splash = false;
    capture(&mut a, 1200, 740, "home")?;
    let tmp = Temp::new("workspace");
    let wave = tmp.photo("Breakwater.jpg", "surf.jpg");
    let bird = tmp.photo("Kingfisher.jpg", "kingfisher.jpg");
    a.add(vec![wave.clone(), bird.clone()])?;
    let mut alt = a.items[0].clone();
    alt.edit.recipe.crop = [3800, 2000, 10000, 8500];
    alt.edit.recipe.values = PRESETS[5].1;
    files::export(&alt, &tmp.0, 0)?;
    alt = a.items[1].clone();
    alt.edit.recipe.crop = [2000, 0, 10000, 10000];
    alt.edit.recipe.values = PRESETS[4].1;
    files::export(&alt, &tmp.0, 0)?;
    a.add(vec![tmp.0.clone()])?;
    assert_eq!(a.items.len(), 4);
    for i in 0..a.items.len() {
        a.select(i);
        a.action(Rate([5, 4, 3, 0][i]), 0, 0, false)?;
    }
    a.select(0);
    a.action(Flag(1), 0, 0, false)?;
    a.action(Preset(1), 0, 0, false)?;
    a.action(Library(false), 0, 0, false)?;
    capture(&mut a, 1440, 900, "develop")?;
    capture(&mut a, 976, 645, "compact")?;
    assert!(a.targets.iter().any(|(_, b)| *b == Canvas));
    assert!(a.apply_number(0, "NaN").is_err());
    a.apply_number(0, "-0.27")?;
    assert_eq!(a.edit().recipe.values[0], -27);
    a.history(false);
    let r = a.targets.iter().find(|(_, b)| *b == Slider(0)).unwrap().0;
    a.action(Slider(0), r.r - 1, r.t, false)?;
    a.motion(r.l, r.b);
    a.release();
    assert_eq!(a.edit().recipe.values[0], -400);
    a.history(false);
    assert_eq!(a.edit().recipe.values, PRESETS[1].1);
    a.action(Compare(1), 0, 0, false)?;
    capture(&mut a, 1366, 768, "compare")?;
    a.action(Crop, -1, -1, false)?;
    capture(&mut a, 1366, 768, "crop")?;
    let p = a.photo;
    a.action(Image, p.l + 10, p.t + 15, false)?;
    a.motion(p.r - 70, p.b - 18);
    a.release();
    assert_ne!(a.edit().recipe.crop, FULL);
    a.sync(3);
    assert_eq!(a.items[1].edit.recipe.values, PRESETS[1].1);
    assert_eq!(a.items[1].edit.recipe.crop, FULL);
    a.history(false);
    assert_eq!(a.items[1].edit.recipe.values, [0; 13]);
    a.history(true);
    a.history(false);
    a.history(false);
    a.action(Library(true), 0, 0, false)?;
    capture(&mut a, 1366, 768, "library")?;
    a.action(Export, 0, 0, false)?;
    a.action(Format(5), 0, 0, false)?;
    capture(&mut a, 1366, 768, "export")?;
    a.action(Cancel, 0, 0, false)?;
    a.action(Filter(1), 0, 0, false)?;
    assert_eq!(a.list(a.filter), [0]);
    a.action(Flag(0), 0, 0, false)?;
    assert_eq!(a.filter, 0);
    let saved = tmp.0.join("Coast.rphoto");
    files::save(&saved, &a.items, 2)?;
    assert_eq!(files::load(&saved)?, (a.items.clone(), 2));
    fs::write(&saved, "RenART Photo 1\t2\n0 0 0\tbad").unwrap();
    assert!(files::load(&saved).is_err());
    assert_eq!(
        fs::read(wave).unwrap(),
        include_bytes!("../../assets/surf.jpg")
    );
    Ok(())
}
#[test]
fn export_roundtrip() -> Result<()> {
    let _gdi = io::Codecs::start()?;
    let tmp = Temp::new("export");
    let mut a = App::new(0)?;
    a.splash = false;
    let path = tmp.photo("Seascape 風.jpg", "surf.jpg");
    a.add(vec![path.clone()])?;
    a.action(Rotate, 0, 0, false)?;
    a.action(Preset(4), 0, 0, false)?;
    let item = &a.items[0];
    let before = files::decode(&path, 0)?.image;
    let expected = item.edit.recipe.grade(item.edit.recipe.geometry(&before));
    for i in 0..6 {
        let dst = files::export(item, &tmp.0, i)?;
        if i == 5 {
            assert_eq!(
                Edit::default().apply_xmp(&files::read_text(&dst, 65536)?)?,
                item.edit
            )
        } else {
            let im = files::decode(&dst, 0)?.image;
            assert_eq!((im.w, im.h), (expected.w, expected.h));
            if (2..=4).contains(&i) {
                assert!(im == expected, "Pixel mismatch in format {i}")
            }
        }
    }
    let png = files::export(item, &tmp.0, 2)?;
    assert!(files::name(&png).ends_with("-1.png"));
    a.add(vec![png])?;
    a.scope = 3;
    a.formats = [true, false, false, false, false, true];
    a.export(tmp.0.clone())?;
    let start = Instant::now();
    while a.batch.is_some() {
        assert!(start.elapsed() < Duration::from_secs(45));
        a.tick();
        std::thread::sleep(Duration::from_millis(10))
    }
    assert!(a.status.contains("4 of 4"));
    assert_eq!(
        fs::read(path).unwrap(),
        include_bytes!("../../assets/surf.jpg")
    );
    Ok(())
}
#[test]
fn full_size_export_and_artwork() -> Result<()> {
    use renart_core::{Content, Document, Layer};
    let _gdi = io::Codecs::start()?;
    let tmp = Temp::new("formats");
    let p = tmp.0.join("studio.png");
    let mut img = renart_core::Image::new(2600, 1300, 0xff443322)?;
    img.data()[0] = 0x80668412;
    io::export(&img, &p)?;
    let mut app = App::new(0)?;
    app.add(vec![p.clone()])?;
    assert_eq!(app.base.as_ref().unwrap().image.w, 1800);
    let item = &app.items[0];
    let png = files::export(item, &tmp.0, 2)?;
    let web = files::export(item, &tmp.0, 1)?;
    let output = files::decode(&png, 0)?.image;
    assert_eq!(output.w, 2600);
    assert_eq!(output.pixels[0], img.pixels[0]);
    assert_eq!(files::decode(&web, 0)?.size, (2048, 1024));
    let mut doc = Document::new(img.w, img.h)?;
    doc.add(Layer::new("Photograph", Content::Raster(img)))?;
    let path = tmp.0.join("studio.lyr");
    io::save(&doc, &path)?;
    assert_eq!(files::decode(&path, 480)?.image.w, 480);
    assert!(files::save(&p, &app.items, 0).is_err());
    assert_eq!(files::decode(&p, 0)?.size, (2600, 1300));
    Ok(())
}
#[test]
fn live_preview_cancel_undo_and_switch() -> Result<()> {
    let _gdi = io::Codecs::start()?;
    let tmp = Temp::new("drag");
    let mut a = App::new(0)?;
    a.splash = false;
    a.add(vec![
        tmp.photo("A.jpg", "surf.jpg"),
        tmp.photo("B.jpg", "kingfisher.jpg"),
    ])?;
    a.action(Library(false), 0, 0, false)?;
    a.action(Compare(1), 0, 0, false)?;
    a.dirty = false;
    let mut s = Surface::new(1440, 900)?;
    a.paint(&mut s);
    let original = a.photo;
    let r = a.targets.iter().find(|(_, b)| *b == Slider(0)).unwrap().0;
    let mid = r.l + r.w() / 2;
    a.action(Slider(0), mid + 3, r.t, false)?;
    assert_eq!(a.edit(), Edit::default());
    a.motion(r.l, r.t);
    a.preview.wait();
    a.paint(&mut s);
    assert_eq!(a.pair.as_ref().unwrap().1.w, 800);
    assert_eq!(a.compare, 1);
    assert_eq!((a.photo.w(), a.photo.h()), (original.w(), original.h()));
    a.cancel_slider();
    a.preview.wait();
    a.paint(&mut s);
    assert!(!a.dirty && a.undo.is_empty());
    assert_eq!(a.edit(), Edit::default());
    assert!(a.pair.as_ref().unwrap().0 == a.pair.as_ref().unwrap().1);
    a.action(Slider(0), mid, r.t, false)?;
    for i in 0..300 {
        a.motion(r.l + i % r.w(), r.t)
    }
    a.motion(r.r + 150, r.t);
    a.release();
    assert_eq!(a.undo.len(), 1);
    assert_eq!(a.edit().recipe.values[0], 400);
    a.preview.wait();
    a.paint(&mut s);
    let (raw, out) = a.pair.as_ref().unwrap();
    assert!(*out == a.edit().recipe.grade(raw.clone()));
    a.history(false);
    assert_eq!(a.edit(), Edit::default());
    a.nudge(0, 120);
    assert_eq!(a.edit().recipe.values[0], 1);
    a.nudge(0, 120);
    assert_eq!(a.edit().recipe.values[0], 2);
    a.action(Slider(0), r.l, r.t, true)?;
    assert_eq!(a.edit().recipe.values[0], 0);
    a.action(Slider(0), r.l, r.t, false)?;
    a.release();
    a.select(1);
    a.preview.wait();
    a.paint(&mut s);
    assert!(a.pair.as_ref().unwrap().1 == a.base.as_ref().unwrap().image);
    Ok(())
}
#[test]
#[ignore = "manual frame timing"]
fn drag_timing() -> Result<()> {
    let _gdi = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.splash = false;
    let tmp = Temp::new("timing");
    a.add(vec![tmp.photo("Photo.jpg", "surf.jpg")])?;
    a.action(Preset(1), 0, 0, false)?;
    let mut screen = Surface::new(1440, 900)?;
    a.paint(&mut screen);
    let r = a.targets.iter().find(|(_, b)| *b == Slider(0)).unwrap().0;
    a.action(Slider(0), r.l, r.t, false)?;
    a.paint(&mut screen);
    let mut times = Vec::new();
    for i in 1..=24 {
        let start = std::time::Instant::now();
        let x = r.l + (r.w() - 1) * i / 25;
        a.motion(x, r.t);
        a.preview.wait();
        a.paint(&mut screen);
        unsafe {
            GdiFlush();
        }
        times.push(start.elapsed().as_secs_f64() * 1000.);
    }
    times.sort_by(f64::total_cmp);
    let end = std::time::Instant::now();
    a.motion(r.r - 1, r.t);
    a.release();
    a.preview.wait();
    a.paint(&mut screen);
    unsafe {
        GdiFlush();
    }
    println!(
        "Photo 24 slider samples: median {:.2} ms p95 {:.2} ms, release {:.2} ms",
        (times[11] + times[12]) / 2.,
        times[22],
        end.elapsed().as_secs_f64() * 1000.
    );
    Ok(())
}
