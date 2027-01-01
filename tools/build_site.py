"""Assemble RenART for GitHub Pages. Requires Python 3.11 or higher."""
import argparse
import gzip
from base64 import b64encode
from html.parser import HTMLParser
import hashlib
import html
import re
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[1]
VERSION = tomllib.loads((ROOT / "canvas/Cargo.toml").read_text("utf8"))["package"]["version"]
PREFIX = "RenART-Suite-" + VERSION
REPO = "https://github.com/renzu-dev/RenART-Studio"
EXES = {
    "RenART-Launcher.exe": "renart-launcher.exe",
    "Apps/Canvas/RenART-Canvas.exe": "renart-canvas.exe",
    "Apps/Photo/RenART-Photo.exe": "renart-photo.exe",
    "Apps/Video/RenART-Video.exe": "renart-video.exe",
    "Apps/Animation/RenART-Animation.exe": "renart-animation.exe",
    "Apps/Vector/RenART-Vector.exe": "renart-vector.exe",
    "Apps/Audio/RenART-Audio.exe": "renart-audio.exe",
    "Apps/Layout/RenART-Layout.exe": "renart-layout.exe",
    "Apps/3D/RenART-3D.exe": "renart-3d.exe",
}
CAPTURES = {"Launcher": "launcher-1100.png", "Canvas": "renart-1366.png",
            "Photo": "photo-develop.png", "Video": "video-edit.png",
            "Animation": "animation-edit.png", "Vector": "vector-edit.png",
            "Audio": "audio-edit.png", "3D": "3d-edit.png", "Layout": "layout-edit.png"}
GUIDES = ("LINUX.md", "START-HERE.md", "PHOTO.md", "VIDEO.md", "ANIMATION.md", "VECTOR.md", "AUDIO.md", "THREED.md", "LAYOUT.md", "LICENSE", "INTERCHANGE.md")
SAMPLE = ("Coastal-study.rvideo", "Opening.psd", "surf.jpg", "kingfisher.jpg")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def examples():
    files = {}
    for name in ("surf.jpg", "kingfisher.jpg"):
        files["Examples/" + name] = (ROOT / "canvas/assets" / name).read_bytes()
    files["Examples/Opening.psd"] = gzip.decompress((ROOT / "docs/Opening.psd.gz").read_bytes())
    files["Examples/Coastal-study.rvideo"] = (
        b"RenART-Video-1\t3\n"
        b"V1\t0\t0\t105\t100\tsurf.jpg\n"
        b"V1\t0\t0\t75\t100\tkingfisher.jpg\n"
        b"V2\t8\t0\t86\t100\tOpening.psd\n"
    )
    return files


def package(win):
    files = {path: (ROOT / "target/release" / exe).read_bytes() for path, exe in EXES.items()}
    for name in GUIDES:
        files[name] = (ROOT / name).read_bytes()
    files.update(examples())
    files["SHA256SUMS.txt"] = "".join(f"{sha(data)}  {path}\n" for path, data in files.items()).encode()
    with ZipFile(win, "w", ZIP_DEFLATED) as z:
        for path, data in files.items():
            z.writestr(f"{PREFIX}-Windows-x64/{path}", data)


class CheckPage(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids = set()
        self.links = set()

    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if name == "id":
                if value in self.ids:
                    raise ValueError(f"Duplicate id {value}")
                self.ids.add(value)
            if name in ("href", "src") and value:
                self.links.add(value)
            if name in ("aria-controls", "aria-labelledby"):
                self.links.add("#" + value)

    def verify(self, site, page):
        if "@@" in page:
            raise ValueError("Unresolved page variable")
        self.feed(page)
        for ref in self.links:
            if ref.startswith("#"):
                if ref[1:] not in self.ids:
                    raise ValueError(f"Missing anchor {ref}")
            elif ref not in {REPO, REPO + "/releases/latest", REPO + "/blob/main/CHANGELOG.md"} and not (site / ref).is_file():
                raise ValueError(f"Missing asset {ref}")


def verify_windows(win):
    prefix = PREFIX + "-Windows-x64/"
    required = set(EXES) | set(GUIDES) | {"Examples/" + name for name in SAMPLE}
    with ZipFile(win) as z:
        expected = {prefix + path for path in required | {"SHA256SUMS.txt"}}
        if set(z.namelist()) != expected or len(z.namelist()) != len(expected):
            raise ValueError("Unexpected contents in Windows ZIP")
        manifest = z.read(prefix + "SHA256SUMS.txt").decode("utf-8-sig").splitlines()
        for path in required:
            data = z.read(prefix + path)
            if f"{sha(data)}  {path}" not in manifest:
                raise ValueError(f"Checksum mismatch in {path}")
            if path in EXES and not data.startswith(b"MZ"):
                raise ValueError(f"Invalid Windows application {path}")


def embed(site, page):
    """Inline all assets and downloads in a portable offline preview."""
    css = (site / "style.css").read_text("utf8")
    js = (site / "app.js").read_text("utf8")
    page = page.replace('<link rel="stylesheet" href="style.css">', f"<style>{css}</style>")
    page = page.replace('<script src="app.js" defer></script>', "")

    def data_uri(match):
        image = site / match[0]
        kind = "jpeg" if image.suffix == ".jpg" else "png"
        return f"data:image/{kind};base64," + b64encode(image.read_bytes()).decode()

    page = re.sub(r"assets/[\w-]+\.(jpg|png)", data_uri, page)
    audio = site / "assets/after-hours.wav"
    if audio.is_file():
        player = "data:audio/wav;base64," + b64encode(audio.read_bytes()).decode()
        page = page.replace("assets/after-hours.wav", player)
    for name in ("Solstice.r3d", "Solstice.glb", "Tideline.rlayout", "Tideline.pdf"):
        model = site / "downloads" / name
        if model.is_file():
            url = "data:application/octet-stream;base64," + b64encode(model.read_bytes()).decode()
            page = page.replace(f'download href="downloads/{name}"', f'download="{name}" href="{url}"')
    for name in ("windows.zip", "source.zip"):
        data = b64encode((site / "downloads" / name).read_bytes()).decode()
        page = page.replace(f'href="downloads/{name}"', f'href="#get" data-zip="{name}"')
        js += f"""
{{
  const raw = atob('{data}');
  const bytes = new Uint8Array(raw.length);
  for(let i=0;i<raw.length;i++) bytes[i]=raw.charCodeAt(i);
  const url = URL.createObjectURL(new Blob([bytes], {{type:'application/zip'}}));
  document.querySelectorAll('[data-zip="{name}"]').forEach(link => link.href = url);
}}
"""
    return page.replace("</body>", f"<script>{js}</script></body>")


def render(site, offline=False):
    win = site / "downloads/windows.zip"
    linux = site / "downloads/linux.zip"
    has_linux = linux.is_file() and not offline
    source_name = PREFIX + "-Source.zip"
    values = {
        "LINUX": (
            f'<a class="btn outline" href="downloads/linux.zip" download="{PREFIX}-Linux-x64.zip">'
            '<svg><use href="#download"/></svg>Download for Linux</a>' if has_linux else ""
        ),
        "LINUX_HASH": (
            f'<details class="checksum"><summary>Verify Linux download · {linux.stat().st_size / 1e6:.1f} MB</summary>'
            f'<p>Compare the SHA-256 of the downloaded ZIP with this value.</p><code>{sha(linux.read_bytes())}</code></details>'
            if has_linux else ""
        ),
        "VERSION": VERSION, "SIZE": f"{win.stat().st_size / 1e6:.1f}",
        "HASH": sha(win.read_bytes()), "LICENSE": html.escape((ROOT / "LICENSE").read_text("utf8")),
        "WIN": "downloads/windows.zip", "WIN_NAME": PREFIX + "-Windows-x64.zip",
        "SOURCE": "downloads/source.zip", "SOURCE_NAME": source_name,
        "REPO": "downloads/source.zip" if offline else REPO,
        "SOURCE_LABEL": "Source ZIP" if offline else "GitHub",
        "UPDATES": "" if offline else (
            f'<div class="updates"><a href="{REPO}/releases/latest">Latest release ↗</a>'
            f'<a href="{REPO}/blob/main/CHANGELOG.md">Changelog ↗</a></div>'
        ),
        "PUBLICATION": (
            '<p class="tip">Download Tideline &nbsp; '
            '<a download href="downloads/Tideline.rlayout">Layout project</a> · '
            '<a download href="downloads/Tideline.pdf">Magazine PDF</a></p>'
            if (site / "downloads/Tideline.rlayout").is_file() else ""
        ),
        "MODELS": (
            '<p class="tip">Download Solstice 35 &nbsp; '
            '<a download href="downloads/Solstice.r3d">R3D project</a> · '
            '<a download href="downloads/Solstice.glb">GLB model</a></p>'
            if (site / "downloads/Solstice.r3d").is_file() else ""
        ),
        "AUDIO_PLAYER": (
            '<p class="tip">Listen to <strong>After Hours</strong>, the built-in five-track session.</p>'
            '<audio aria-label="After Hours mix" controls preload="none" src="assets/after-hours.wav"></audio>'
            if (site / "assets/after-hours.wav").is_file() else ""
        ),
        "SOURCE_ATTR": f'download="{source_name}"' if offline else "",
    }
    page = (ROOT / "web/index.html").read_text("utf8")
    for key, value in values.items():
        page = page.replace("@@" + key + "@@", value)
    CheckPage().verify(site, page)
    return embed(site, page) if offline else page


def build(site, args):
    downloads = site / "downloads"
    downloads.mkdir(parents=True)
    win = downloads / "windows.zip"
    src = downloads / "source.zip"
    if args.windows_zip:
        shutil.copyfile(args.windows_zip, win)
    else:
        package(win)
    verify_windows(win)
    linux = ROOT / "dist/linux/linux.zip"
    if linux.is_file():
        with ZipFile(linux) as z:
            prefix = PREFIX + "-Linux-x64/"
            for binary in EXES.values():
                name = prefix + binary.removesuffix(".exe")
                if not z.getinfo(name).external_attr >> 16 & 0o111 or z.read(name)[:4] != b"\x7fELF":
                    raise ValueError(f"Invalid Linux executable {name}")
            if z.testzip():
                raise ValueError("Damaged Linux package")
        shutil.copyfile(linux, downloads / "linux.zip")
    subprocess.run(["git", "archive", "--format=zip", "--prefix=" + PREFIX + "/",
                    "--output=" + str(src), "HEAD"], cwd=ROOT, check=True)
    with ZipFile(src) as z:
        required = ["Cargo.toml", "canvas/src/main.rs", "engine/src/lib.rs", "web/index.html",
                    "LICENSE", "LINUX.md", "canvas/linux/desktop.c", "tools/linux.py", ".github/workflows/check.yml", "tools/build_site.py",
                    "canvas/src/video.rs", "engine/src/timeline.rs", "VIDEO.md", "docs/Opening.psd.gz",
                    "canvas/src/animation.rs", "engine/src/motion.rs", "ANIMATION.md",
                    "canvas/src/vector.rs", "engine/src/vector.rs", "VECTOR.md",
                    "canvas/src/audio.rs", "engine/src/audio.rs", "AUDIO.md",
                    "canvas/src/layout.rs", "engine/src/layout.rs", "LAYOUT.md",
                    "canvas/src/studio3d.rs", "engine/src/scene.rs", "THREED.md"]
        if z.testzip() or not all(PREFIX + "/" + name in z.namelist() for name in required):
            raise ValueError("Expected a committed source checkout")
    assets = site / "assets"
    assets.mkdir()
    for name in ("style.css", "app.js"):
        shutil.copyfile(ROOT / "web" / name, site / name)
    for name in ("RenART", "Canvas", "Photo", "Video", "Animation", "Vector", "Audio", "3D", "Layout"):
        shutil.copyfile(ROOT / f"icons/{name}.png", assets / f"{name}.png")
    for name in ("kingfisher.jpg", "surf.jpg"):
        shutil.copyfile(ROOT / "canvas/assets" / name, assets / name)
    if args.screens:
        shutil.copyfile(args.screens / "After-Hours.wav", assets / "after-hours.wav")
        for name in ("Solstice.r3d", "Solstice.glb", "Tideline.rlayout", "Tideline.pdf"):
            shutil.copyfile(args.screens / name, downloads / name)
    for name, file in CAPTURES.items():
        image = args.screens / file if args.screens else ROOT / "docs" / (name + ".png")
        shutil.copyfile(image, assets / (name + "-screen.png"))
    (site / "index.html").write_text(render(site), encoding="utf8")
    if args.offline:
        (ROOT / "dist/RenART-Suite.html").write_text(render(site, True), encoding="utf8")
    for path in (win, src):
        print(f"{sha(path.read_bytes())}  {path.name}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screens", type=Path, help="Use fresh RENART_PREVIEW_DIR captures")
    parser.add_argument("--windows-zip", type=Path, help="Reuse an existing Windows package")
    parser.add_argument("--offline", action="store_true", help="Also write a self-contained local preview")
    args = parser.parse_args()
    out = ROOT / "dist"
    out.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=out) as temp:
        staging = Path(temp) / "site"
        build(staging, args)
        dest = out / "site"
        if dest.exists():
            if not (dest / "index.html").is_file() or dest.is_symlink():
                raise ValueError("Unexpected output directory")
            dest.rename(Path(temp) / "previous")
        staging.rename(dest)
