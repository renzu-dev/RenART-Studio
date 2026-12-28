"""First publication and recovery for the owner's checkout only."""
import os
from pathlib import Path
import shutil
import subprocess
import time

root = Path(__file__).resolve().parents[1]
os.chdir(root)
os.environ["GH_HOST"] = "github.com"
repo = "renzu-dev/RenART-Studio"
origin = "https://github.com/" + repo + ".git"
homepage = "https://renzu-dev.github.io/RenART-Studio/"


def run(*args):
    subprocess.run(args, check=True)


def read(*args):
    return subprocess.check_output(args, text=True).strip()


def api(endpoint, field):
    return read("gh", "api", endpoint, "--jq", field)


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def publish():
    require(shutil.which("gh") and shutil.which("git"), "Install Git and GitHub CLI first.")
    if subprocess.run(["gh", "auth", "status", "--hostname", "github.com"],
                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode:
        run("gh", "auth", "login", "--hostname", "github.com", "--web",
            "--git-protocol", "https", "--scopes", "workflow")
    require(api("user", ".login").lower() == "renzu-dev", "Switch GitHub CLI to renzu-dev.")
    if not Path(".git").exists():
        run("git", "init", "-b", "main")
        run("git", "add", "--", ".gitignore", ".gitattributes", ".github",
            "Cargo.toml", "Cargo.lock", "LICENSE", "README.md", "CHANGELOG.md", "PHOTO.md", "START-HERE.md",
            "ROADMAP.md", "INTERCHANGE.md", "CONTRIBUTING.md", "canvas", "engine",
            "icons", "docs", "web", "tools", "AGENTS.md")
        run("git", "-c", "user.name=renzu-dev", "-c", "user.email=312819493+renzu-dev@users.noreply.github.com",
            "commit", "-m", "Publish RenART Suite, Canvas, Photo and the project website")
    require(read("git", "branch", "--show-current") == "main", "Switch to main first.")
    require(not read("git", "status", "--porcelain"), "Review and commit pending work first.")
    if "origin" not in read("git", "remote").splitlines():
        run("git", "remote", "add", "origin", origin)
    require(read("git", "remote", "get-url", "--push", "--all", "origin") == origin and
            read("git", "remote", "get-url", "--all", "origin") == origin,
            "Wrong Git remote. Stopping before any GitHub changes.")
    endpoint = "repos/" + repo
    present = subprocess.run(["gh", "api", endpoint, "--silent"],
                             stderr=subprocess.DEVNULL).returncode == 0
    if not present:
        run("gh", "repo", "create", repo, "--public", "--homepage", homepage,
            "--description", "Open-source graphic design and photography tools for Windows, built in Rust.")
    require(api(endpoint, ".visibility") == "public", "Refusing to modify a private repository.")
    auth = ["git", "-c", "credential.helper=", "-c",
            "credential.https://github.com.helper=!gh auth git-credential"]
    head = read("git", "rev-parse", "HEAD")
    remote = read(*auth, "ls-remote", "--heads", "origin")
    if remote:
        main = [ref.split()[0] for ref in remote.splitlines() if ref.endswith("refs/heads/main")]
        require(main and not subprocess.run(["git", "merge-base", "--is-ancestor", main[0], head]).returncode,
                "Remote history is different. No changes were pushed.")
    pages = endpoint + "/pages"
    enabled = not subprocess.run(["gh", "api", pages, "--silent"],
                                 stderr=subprocess.DEVNULL).returncode
    if enabled:
        require(api(pages, ".build_type") == "workflow", "Existing Pages configuration left unchanged.")
    run(*auth, "push", "--set-upstream", "origin", "main")
    require(api(endpoint + "/commits/main", ".sha") == head, "Cannot verify the pushed commit.")
    if not enabled:
        run("gh", "api", "--method", "POST", pages, "-f", "build_type=workflow", "--silent")
    print("Source verified at https://github.com/" + repo)
    for attempt in range(12):
        result = subprocess.run(["gh", "workflow", "run", "check.yml", "--ref", "main"])
        if result.returncode == 0:
            break
        time.sleep(5)
    else:
        raise SystemExit("Workflow dispatch unavailable. Check the push run on GitHub Actions.")
    print("Deployment progress at https://github.com/" + repo + "/actions")
    print("After the checks and deployment pass, open", homepage)


if __name__ == "__main__":
    publish()
