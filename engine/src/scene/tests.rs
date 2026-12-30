use super::*;
fn cube() -> Scene {
    Scene {
        objects: vec![primitive(0)],
        ..Scene::default()
    }
}
#[test]
fn topology_and_undo() -> Result<()> {
    for i in 0..SHAPES.len() {
        let o = primitive(i);
        for j in 0..o.mesh.faces.len() {
            assert!(o.mesh.normal(j).len() > 0.999, "{i} face {j}")
        }
    }
    let mut s = cube();
    let a = s.clone();
    let o = &mut s.objects[0];
    assert_eq!(o.mesh.normal(0), Z);
    o.edit().edit_face(0, 0., 0.68, true)?;
    o.edit().edit_face(0, 0.8, 1., true)?;
    assert_eq!(o.mesh.faces.len(), 14);
    assert_eq!(a.objects[0].mesh.faces.len(), 6);
    assert!((o.mesh.center(0).2 - 1.8).abs() < 1e-5);
    let mut tri = primitive(3);
    tri.edit().edit_face(0, 0.3, 1., true)?;
    assert_eq!(tri.mesh.faces[0].count(), 3);
    s.objects.push(tri);
    s.validate()
}
#[test]
fn scene_roundtrip() -> Result<()> {
    let mut s = solstice();
    s.objects[1].visible = false;
    s.objects[2].texture = Some(Image::new(2, 3, 0xffaaff00)?);
    s.objects.push(s.objects[2].clone());
    let bytes = write(&s)?;
    let a = read(&bytes)?;
    assert_eq!(s, a);
    assert!(Arc::ptr_eq(
        &a.objects[2].texture.as_ref().unwrap().pixels,
        &a.objects.last().unwrap().texture.as_ref().unwrap().pixels
    ));
    for n in [0, 9, 24, 128, bytes.len() - 1] {
        assert!(read(&bytes[..n]).is_err())
    }
    s.camera.pitch = f32::NAN;
    assert!(write(&s).is_err());
    Ok(())
}
#[test]
fn pick_and_render() -> Result<()> {
    let mut s = cube();
    s.camera.yaw = 0.;
    s.camera.pitch = 0.;
    for ortho in [true, false] {
        s.camera.ortho = ortho;
        assert_eq!(pick(&s, 0.5, 0.5, 1.), Some((0, 0)));
        assert!(pick(&s, 0.02, 0.02, 1.).is_none());
        let v = View {
            transparent: true,
            ..View::default()
        };
        let im = render(&s, 65, 65, v, Quality::Final)?;
        assert_eq!(im.pixels[0], 0);
        assert_eq!(im.pixels[65 * 32 + 32] >> 24, 255);
    }
    s.objects[0].visible = false;
    assert_eq!(pick(&s, 0.5, 0.5, 1.), None);
    Ok(())
}
#[test]
fn interchange() -> Result<()> {
    let s = solstice();
    let count = s.triangle_count();
    assert_eq!(from_obj(&obj(&s)?)?.triangle_count(), count);
    for binary in [false, true] {
        let b = gltf::encode(&s, binary, |_| unreachable!())?;
        let imported = gltf::decode(&b, |_| unreachable!())?;
        assert_eq!(imported.triangle_count(), count);
        assert!(gltf::decode(&b[..b.len() / 2], |_| unreachable!()).is_err())
    }
    let m = from_obj("v 0 0 0\nv 0 1 0\nv 1 1 0\nf -3 -2 -1")?;
    assert_eq!(m.triangle_count(), 1);
    assert!(from_obj("v 0 0 0\nf 0 1 2").is_err());
    Ok(())
}
#[test]
fn indexed_with_parent_transform() -> Result<()> {
    let json=br#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":39,"uri":"data:application/octet-stream;base64,AAAAAAAAAAAAAAAAAACAPwAAAAAAAAAAAAAAAAAAgD8AAAAAAAEC"}],"bufferViews":[{"buffer":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":3}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"},{"bufferView":1,"componentType":5121,"count":3,"type":"SCALAR"}],"nodes":[{"translation":[3,4,5],"children":[1]},{"mesh":0,"scale":[2,1,1]}],"meshes":[{"primitives":[{"indices":1,"attributes":{"POSITION":0}}]}]}"#;
    let s = gltf::decode(json, |_| unreachable!())?;
    assert_eq!(s.objects[0].bounds(), (V(3., 4., 5.), V(5., 5., 5.)));
    Ok(())
}
#[test]
#[ignore = "Local viewport measurement"]
fn orbit_timing() -> Result<()> {
    let mut s = solstice();
    let start = std::time::Instant::now();
    let mut total = 0;
    let mut renderer = Renderer::default();
    for _ in 0..24 {
        s.camera.yaw += 1.;
        let im = renderer.frame(
            &s,
            390,
            285,
            View::default(),
            Quality::Draft,
            &std::sync::atomic::AtomicBool::new(false),
        )?;
        total += im.pixels[36000] as u64;
    }
    println!(
        "Orbit on Solstice, 390 x 285, {:.1} ms per frame, checksum {total}",
        start.elapsed().as_secs_f64() * 1000. / 24.
    );
    Ok(())
}

#[test]
fn split_and_round_preserve_shared_edges_and_seams() -> Result<()> {
    let mut o = primitive(0);
    o.edit().faces[0].color = Some(0x123456);
    let cube = o.mesh.clone();
    let split = cube.subdivided(false)?;
    assert_eq!((split.points.len(), split.faces.len()), (26, 24));
    assert_eq!(split.points[..8], cube.points);
    assert_eq!(
        split.faces[0].uv,
        [[0., 1.], [0.5, 1.], [0.5, 0.5], [0., 0.5]]
    );
    assert_eq!(split.faces.iter().filter(|f| f.color.is_some()).count(), 4);
    let rounded = cube.subdivided(true)?;
    assert!((rounded.points[0] - cube.points[0] * (5. / 9.)).len() < 1e-5);
    let mut mesh = primitive(5).mesh.subdivided(true)?;
    assert_eq!(mesh.points[0], V(-0.75, 0., 0.75));
    let prev = mesh.clone();
    mesh.mirror(0);
    assert_eq!(mesh.normal(0), Y);
    mesh.mirror(0);
    assert_eq!(mesh, prev);
    let bad = o.edit();
    bad.faces.push(bad.faces[0].clone());
    assert!(bad.subdivided(true).is_err());
    assert_eq!(cube.faces.len(), 6);
    Ok(())
}
#[test]
fn group_rotation_matches_world_axes() {
    for a in [V(20., 10., -160.), V(0., 90., 0.), V(36., -90., 0.), ZERO] {
        for delta in [X * 13., Y * 90., Z * 130., V(21., 0., -4.)] {
            let q = a.rotated_basis(delta);
            for axis in AXES {
                assert!(
                    (axis.rotate(q) - axis.rotate(a).rotate(delta)).len() < 1e-4,
                    "{a:?} {delta:?} {axis:?}"
                )
            }
        }
    }
}
#[test]
fn raster_matches_ray_coverage_and_cache_invalidates() -> Result<()> {
    let mut s = cube();
    let mut other = primitive(1);
    other.pos = V(0.85, 0.2, 0.75);
    s.objects.push(other);
    let mut renderer = Renderer::default();
    let stale = std::sync::atomic::AtomicBool::new(false);
    let view = View {
        transparent: true,
        ..View::default()
    };
    for i in 0..5 {
        match i {
            1 => s.camera.yaw = -22.,
            2 => s.camera.ortho = true,
            3 => s.objects[0].visible = false,
            _ => s.objects[1].rotation.2 = 30.,
        }
        let a = renderer.frame(&s, 97, 77, view, Quality::Draft, &stale)?;
        let b = render(&s, 97, 77, view, Quality::Studio)?;
        let mut mismatch = 0;
        for (&x, &y) in a.pixels.iter().zip(b.pixels.iter()) {
            if matches!(y >> 24, 0 | 255) && (x >> 24) != (y >> 24) {
                mismatch += 1
            }
        }
        assert!(mismatch <= 2, "{i} {mismatch}");
        assert_eq!(
            b,
            renderer.frame(&s, 97, 77, view, Quality::Studio, &stale)?
        );
    }
    s.objects[1].edit().points[10].0 += 1.5;
    assert_eq!(
        renderer.frame(&s, 97, 77, view, Quality::Studio, &stale)?,
        render(&s, 97, 77, view, Quality::Studio)?
    );
    stale.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(renderer
        .frame(&s, 97, 77, view, Quality::Studio, &stale)
        .is_err());
    Ok(())
}
