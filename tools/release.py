"""Validate release notes locally and publish a new, tested version from main."""
import argparse
from datetime import date
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]
REPO = "renzu-dev/RenART-Studio"
OUT = ROOT / "dist/release"
DOWNLOADS = ROOT / "dist/site/downloads"
VERSION = tomllib.loads((ROOT / "canvas/Cargo.toml").read_text("utf8"))["package"]["version"]
TAG = "v" + VERSION
FILES = {"windows.zip": "RenART-Suite-Windows-x64.zip",
         "linux.zip": "RenART-Suite-Linux-x64.zip", "source.zip": f"RenART-Suite-{VERSION}-Source.zip"}
SEMVER = r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"


def notes(changelog, version):
    sections = re.split(r"^## ", changelog, flags=re.M)[1:]
    if not sections or not re.fullmatch(SEMVER, version):
        raise ValueError("Use a three-part release version and dated changelog entries")
    header, _, body = sections[0].partition("\n")
    number, _, day = header.strip().partition(" — ")
    if number != version or not body.strip():
        raise ValueError(f"Start CHANGELOG.md with a complete entry for {version}")
    date.fromisoformat(day)
    return body.strip() + "\n"


def checksums():
    return "".join(f"{hashlib.sha256((OUT / name).read_bytes()).hexdigest()}  {name}\n"
                   for name in FILES.values())


def prepare():
    engine = tomllib.loads((ROOT / "engine/Cargo.toml").read_text("utf8"))["package"]["version"]
    if engine != VERSION:
        raise ValueError("The engine and Canvas version numbers must match")
    body = notes((ROOT / "CHANGELOG.md").read_text("utf8"), VERSION)
    OUT.mkdir(exist_ok=True, parents=True)
    for original, target in FILES.items():
        shutil.copyfile(DOWNLOADS / original, OUT / target)
    (OUT / "SHA256SUMS.txt").write_text(checksums(), encoding="utf8", newline="\n")
    (OUT / "notes.md").write_text(body, encoding="utf8", newline="\n")
    print(f"Prepared {TAG} and verified the changelog.")


def gh(*args):
    return subprocess.check_output(["gh", *args], text=True).strip()


def is_new(version, tags):
    versions = [tuple(map(int, t[1:].split("."))) for t in tags if re.fullmatch("v" + SEMVER, t)]
    return not versions or tuple(map(int, version.split("."))) > max(versions)


def publish():
    if os.environ.get("GITHUB_REPOSITORY") != REPO or os.environ.get("GITHUB_REF") != "refs/heads/main":
        raise RuntimeError("Releases are published from the owner repository's main branch")
    commit = os.environ["GITHUB_SHA"]
    tags = gh("api", "--paginate", f"repos/{REPO}/releases", "--jq", ".[].tag_name").splitlines()
    if not is_new(VERSION, tags):
        print(f"Skipping {TAG}. An equal or newer release already exists.")
        return
    if gh("api", f"repos/{REPO}/commits/main", "--jq", ".sha") != commit:
        print("A newer commit has arrived. Leaving publication to its workflow.")
        return
    if (OUT / "SHA256SUMS.txt").read_text("utf8") != checksums():
        raise ValueError("The release files failed checksum verification")
    if (OUT / "notes.md").read_text("utf8") != notes((ROOT / "CHANGELOG.md").read_text("utf8"), VERSION):
        raise ValueError("Release notes do not match the current changelog")
    assets = [str(OUT / name) for name in [*FILES.values(), "SHA256SUMS.txt"]]
    print(gh("release", "create", TAG, *assets, "--repo", REPO, "--target", commit,
             "--title", "RenART Suite " + VERSION, "--notes-file", str(OUT / "notes.md"), "--latest"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["prepare", "publish"])
    args = parser.parse_args()
    (prepare if args.action == "prepare" else publish)()
