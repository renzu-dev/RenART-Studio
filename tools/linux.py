"""Package the Linux binaries with examples. Verify and run the extracted archive."""
import argparse
import hashlib
import os
from pathlib import Path
import signal
import subprocess
import tempfile
import time
from zipfile import ZipFile, ZIP_DEFLATED, ZipInfo

from build_site import ROOT, PREFIX, GUIDES, EXES, examples

NAMES = ["Canvas", "Photo", "Video", "Animation", "Vector", "Audio", "3D", "Layout"]
BINS = {name.removesuffix(".exe") for name in EXES.values()}
FOLDER = PREFIX + "-Linux-x64"
ARCHIVE = ROOT / "dist/linux/linux.zip"


def package(target):
    files = {}
    for name in sorted(BINS):
        path = target / name
        data = path.read_bytes()
        if data[:6] != b"\x7fELF\x02\x01" or data[18:20] != b"\x3e\x00":
            raise ValueError(f"Expected a 64-bit Linux x86 executable at {path}")
        files[name] = data
    for name in GUIDES:
        files[name] = (ROOT / name).read_bytes()
    for name in ["RenART", *NAMES]:
        icon = f"icons/{name}.png"
        files[icon] = (ROOT / icon).read_bytes()
    files.update(examples())
    manifest = "".join(f"{hashlib.sha256(data).hexdigest()}  {name}\n"
                       for name, data in files.items())
    files["SHA256SUMS.txt"] = manifest.encode()
    ARCHIVE.parent.mkdir(parents=True, exist_ok=True)
    with ZipFile(ARCHIVE, "w", ZIP_DEFLATED, compresslevel=6) as archive:
        for name, data in files.items():
            info = ZipInfo(f"{FOLDER}/{name}")
            info.create_system = 3
            info.external_attr = (0o100755 if name in BINS else 0o100644) << 16
            archive.writestr(info, data, compress_type=ZIP_DEFLATED)
    with ZipFile(ARCHIVE) as archive:
        assert archive.testzip() is None
    print(f"Packaged {len(BINS)} Linux applications in {ARCHIVE}", flush=True)


def run(*args, **opts):
    return subprocess.run(args, check=True, timeout=90, **opts)


def wait_for(title):
    for _ in range(80):
        result = subprocess.run(["xdotool", "search", "--onlyvisible", "--name", title],
                                text=True, capture_output=True, timeout=5)
        if result.returncode == 0 and result.stdout.strip():
            return result.stdout.splitlines()[-1]
        time.sleep(0.125)
    raise RuntimeError(f"No visible window matched {title}")


def launch(folder):
    # Use an isolated session so cleanup can only reach this test's descendants.
    proc = subprocess.Popen([folder / "renart-launcher"], start_new_session=True)
    try:
        launcher = wait_for("RenART Launcher")
        for index, name in enumerate(NAMES):
            run("xdotool", "windowfocus", "--sync", launcher)
            if index == 0:
                # At 1120 x 827 the first editor card spans x=36..287, y=463..609.
                run("xdotool", "windowsize", launcher, "1120", "827")
                time.sleep(0.6)
                run("xdotool", "mousemove", "--sync", "--window", launcher, "160", "530")
                run("xdotool", "getmouselocation")
                run("xdotool", "click", "1")
            else:
                run("xdotool", "key", "Right", "Return")
            editor = wait_for("RenART " + name)
            run("xdotool", "windowfocus", "--sync", editor)
            run("xdotool", "key", "Escape")
            run("xdotool", "windowsize", editor, "1210", "780")
            time.sleep(0.45)
            run("xdotool", "getwindowname", editor)
            run("xdotool", "key", "alt+F4")
            for _ in range(50):
                if subprocess.run(["xdotool", "getwindowname", editor],
                                  capture_output=True).returncode:
                    break
                time.sleep(0.1)
            else:
                raise RuntimeError(f"{name} did not handle the close shortcut")
            print(f"Launcher opened, resized and closed {name}", flush=True)
        run("xdotool", "windowfocus", "--sync", launcher, "key", "alt+F4")
        if proc.wait(timeout=10):
            raise RuntimeError("Launcher exited abnormally")
    finally:
        try:
            os.killpg(proc.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        proc.wait(timeout=5)


def verify():
    with tempfile.TemporaryDirectory(prefix="RenART Linux ") as tmp:
        folder = Path(tmp) / FOLDER
        run("unzip", "-q", ARCHIVE, "-d", tmp)
        run("sha256sum", "--check", "--quiet", "SHA256SUMS.txt", cwd=folder)
        for name in BINS:
            assert os.access(folder / name, os.X_OK)
        run(folder / "renart-canvas", "--render", folder / "Examples/Opening.psd", "résumé.png", cwd=tmp)
        assert (Path(tmp) / "résumé.png").read_bytes().startswith(b"\x89PNG")
        for app, project, export, magic in [
            ("layout", "pages.rlayout", "pages.pdf", b"%PDF"),
            ("3d", "camera.r3d", "camera.glb", b"glTF"),
            ("audio", "song.raudio", "mix.wav", b"RIFF"),
        ]:
            run(folder / ("renart-" + app), "--render", "--example", project, cwd=tmp)
            run(folder / ("renart-" + app), "--render", project, export, cwd=tmp)
            assert (Path(tmp) / export).read_bytes().startswith(magic)
        launch(folder)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--debug", action="store_true")
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    package(ROOT / "target" / ("debug" if args.debug else "release"))
    if args.verify:
        verify()
