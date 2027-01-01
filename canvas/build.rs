//! Emit a single Windows COFF resource section without depending on an installed resource compiler.
use std::{env, fs, path::PathBuf};
fn u16le(v: &mut Vec<u8>, n: usize) {
    v.extend((n as u16).to_le_bytes());
}
fn u32le(v: &mut Vec<u8>, n: usize) {
    v.extend((n as u32).to_le_bytes());
}
fn directory(v: &mut Vec<u8>, entries: &[(usize, usize)], children: bool) {
    v.extend([0; 14]);
    u16le(v, entries.len());
    for &(k, offset) in entries {
        u32le(v, k);
        u32le(v, offset | if children { 0x80000000 } else { 0 });
    }
}
fn main() {
    println!("cargo:rerun-if-changed=../icons");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "linux" {
        linux();
        return;
    }
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let (machine, rel) = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "x86_64" => (0x8664, 3),
        "aarch64" => (0xaa64, 2),
        "x86" => (0x14c, 7),
        _ => return,
    };
    emit(
        "renart-canvas",
        include_bytes!("../icons/Canvas.ico"),
        machine,
        rel,
    );
    emit(
        "renart-photo",
        include_bytes!("../icons/Photo.ico"),
        machine,
        rel,
    );
    emit(
        "renart-layout",
        include_bytes!("../icons/Layout.ico"),
        machine,
        rel,
    );
    emit("renart-3d", include_bytes!("../icons/3D.ico"), machine, rel);
    emit(
        "renart-audio",
        include_bytes!("../icons/Audio.ico"),
        machine,
        rel,
    );
    emit(
        "renart-vector",
        include_bytes!("../icons/Vector.ico"),
        machine,
        rel,
    );
    emit(
        "renart-animation",
        include_bytes!("../icons/Animation.ico"),
        machine,
        rel,
    );
    emit(
        "renart-video",
        include_bytes!("../icons/Video.ico"),
        machine,
        rel,
    );
    emit(
        "renart-launcher",
        include_bytes!("../icons/RenART.ico"),
        machine,
        rel,
    );
}
fn emit(bin: &str, ico: &[u8], machine: usize, rel: usize) {
    let n = ico[4] as usize;
    let mut group = ico[..6].to_vec();
    let mut icons = vec![];
    for i in 0..n {
        let e = &ico[6 + i * 16..][..16];
        let size = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(e[12..].try_into().unwrap()) as usize;
        icons.push(&ico[offset..offset + size]);
        group.extend(&e[..12]);
        u16le(&mut group, i + 1);
    }
    icons.push(&group);
    let mut data = vec![];
    let mut reloc = vec![];
    let group_offset = 32 + 16 + 8 * n;
    let lang = group_offset + 24;
    let details = lang + 24 * (n + 1);
    directory(&mut data, &[(3, 32), (14, group_offset)], true);
    directory(
        &mut data,
        &(0..n).map(|i| (i + 1, lang + 24 * i)).collect::<Vec<_>>(),
        true,
    );
    directory(&mut data, &[(101, lang + 24 * n)], true);
    for i in 0..=n {
        directory(&mut data, &[(1033, details + 16 * i)], false)
    }
    let mut start = details + 16 * (n + 1);
    for bytes in &icons {
        u32le(&mut reloc, data.len());
        u32le(&mut reloc, 0);
        u16le(&mut reloc, rel);
        u32le(&mut data, start);
        u32le(&mut data, bytes.len());
        data.extend([0; 8]);
        start += bytes.len().next_multiple_of(4);
    }
    for icon in icons {
        data.extend(icon);
        data.resize(data.len().next_multiple_of(4), 0)
    }
    let mut obj = vec![];
    u16le(&mut obj, machine);
    u16le(&mut obj, 1);
    u32le(&mut obj, 0);
    u32le(&mut obj, 60 + data.len() + reloc.len());
    u32le(&mut obj, 1);
    u32le(&mut obj, 0);
    let name = b".rsrc\0\0\0";
    obj.extend(name);
    obj.extend([0; 8]);
    u32le(&mut obj, data.len());
    u32le(&mut obj, 60);
    u32le(&mut obj, 60 + data.len());
    u32le(&mut obj, 0);
    u16le(&mut obj, n + 1);
    u16le(&mut obj, 0);
    u32le(&mut obj, 0x40300040);
    obj.extend(data);
    obj.extend(reloc);
    obj.extend(name);
    u32le(&mut obj, 0);
    u16le(&mut obj, 1);
    u16le(&mut obj, 0);
    obj.extend([3, 0]);
    u32le(&mut obj, 4);
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(format!("{bin}-icon.obj"));
    fs::write(&path, obj).unwrap();
    println!("cargo:rustc-link-arg-bin={bin}={}", path.display());
}

// Compile the native GTK adapter only on Linux. Windows remains SDK-independent.
fn linux() {
    use std::process::Command;
    println!("cargo:rerun-if-changed=linux");
    println!("cargo:rerun-if-env-changed=CC");
    let flags = |arg: &str| {
        let result = Command::new("pkg-config")
            .args([arg, "gtk+-3.0", "sdl2"])
            .output()
            .expect("Install pkg-config and see LINUX.md");
        assert!(
            result.status.success(),
            "Install GTK 3 and SDL2 development packages. See LINUX.md"
        );
        String::from_utf8(result.stdout).unwrap()
    };
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let obj = out.join("desktop.o");
    let status = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
        .args([
            "-std=gnu11",
            "-O2",
            "-fPIC",
            "-Wall",
            "-Werror=implicit-function-declaration",
        ])
        .args(flags("--cflags").split_whitespace())
        .args(["-c", "linux/desktop.c", "-o"])
        .arg(&obj)
        .status()
        .unwrap();
    assert!(status.success(), "Failed to build Linux desktop");
    assert!(Command::new("ar")
        .arg("crs")
        .arg(out.join("librenart_linux.a"))
        .arg(obj)
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=renart_linux");
    for opt in flags("--libs").split_whitespace() {
        if let Some(lib) = opt.strip_prefix("-l") {
            println!("cargo:rustc-link-lib={lib}");
        } else if let Some(dir) = opt.strip_prefix("-L") {
            println!("cargo:rustc-link-search=native={dir}");
        }
    }
    println!("cargo:rustc-link-lib=m");
    println!("cargo:rustc-link-lib=dylib:+verbatim=libgdiplus.so.0");
}
