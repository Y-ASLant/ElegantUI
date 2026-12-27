"""Check that ElegantUI builds from one manifest and registry dependencies."""
from pathlib import Path
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def check():
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    name = manifest["package"]["name"]
    version = manifest["package"]["version"]
    if not any(p["name"] == name and p["version"] == version for p in lock["package"]):
        raise SystemExit(f"{name} has a stale lockfile")
    if "patch" in manifest or "replace" in manifest:
        raise SystemExit("The published SDK must work without dependency overrides")
    for package in lock["package"]:
        if package["name"] != name and not package.get("source", "").startswith("registry+"):
            raise SystemExit(f"Non-registry dependency: {package['name']}")
    subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--no-deps"],
                   cwd=ROOT, stdout=subprocess.DEVNULL, check=True)
    print(f"Validated {name} {version} and registry dependencies")


if __name__ == "__main__":
    check()
