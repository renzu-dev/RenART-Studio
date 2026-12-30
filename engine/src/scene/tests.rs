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
