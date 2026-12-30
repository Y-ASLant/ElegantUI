"""Check that ElegantUI builds from one manifest and registry dependencies."""
import re
import subprocess
import tomllib
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]


def check_package_metadata(root, package):
    version = package["version"]
    url = urlsplit(package.get("repository", ""))
    if url.scheme != "https" or not url.hostname or url.username or url.password:
        raise ValueError("Set a credential-free HTTPS repository URL")
    if not package.get("documentation") or not package.get("description"):
        raise ValueError("Missing documentation URL or package description")
    check_readme(root / package["readme"], version)


def check_readme(path, version):
    text = path.read_text(encoding="utf-8")
    if f'cargo add elegant-ui@{version}' not in text or f'elegant-ui = "{version}"' not in text:
        raise ValueError(f"Update {path.name} registry examples to {version}")


def check_release_files(root, package):
    check_package_metadata(root, package)
    version = package["version"]
    changes = (root / "CHANGELOG.md").read_text(encoding="utf-8")
    if not re.search(rf"^## {re.escape(version)}(?:$|[ （])", changes, re.MULTILINE):
        raise ValueError(f"Missing CHANGELOG.md entry for {version}")
    for name in ("README.md", "README.en.md"):
        check_readme(root / name, version)


def check():
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    check_release_files(ROOT, manifest["package"])
    name = manifest["package"]["name"]
    version = manifest["package"]["version"]
    if not any(p["name"] == name and p["version"] == version for p in lock["package"]):
        raise SystemExit(f"{name} has a stale lockfile")
    if "patch" in manifest or "replace" in manifest:
        raise SystemExit("The published SDK must work without dependency overrides")
    gallery = tomllib.loads((ROOT / "gallery/Cargo.toml").read_text(encoding="utf-8"))["package"]
    if gallery.get("publish") is not False or gallery["name"] in manifest["dependencies"]:
        raise SystemExit("The private Gallery must be independent of SDK distribution")
    local = {(p["name"], p["version"]) for p in [manifest["package"], gallery]}
    for package in lock["package"]:
        if ((package["name"], package["version"]) not in local
                and not package.get("source", "").startswith("registry+")):
            raise SystemExit(f"Non-registry dependency: {package['name']}")
    subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--no-deps"],
                   cwd=ROOT, stdout=subprocess.DEVNULL, check=True)
    print(f"Validated {name} {version} and registry dependencies")


if __name__ == "__main__":
    check()
