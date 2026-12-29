"""Keep the official topic list independent of generated Rustdoc reports."""
import argparse
import csv
from pathlib import Path
import os
import re
import shutil
import subprocess
import tempfile
import tomllib
from urllib.request import urlopen

from check_api import BUILD, ROOT

CATALOG = ROOT / "docs/kit-catalog.tsv"


def load_catalog():
    with CATALOG.open(encoding="utf-8") as src:
        version = src.readline().strip().removeprefix("# gpui-component ")
        return version, list(csv.DictReader(src, delimiter="\t"))


def locked(root):
    packages = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    return {p["name"]: p["version"] for p in packages
            if p["name"] in ("gpui-kit", "gpui-base", "gpui-component", "gpui-kit-assets")}


def check_topics(rows, expected=None):
    names = [row["topic"] for row in rows]
    if not names or len(names) != len(set(names)):
        raise ValueError("Empty catalog or duplicate topic")
    if expected is None:
        return
    missing = set(expected) - set(names)
    extra = set(names) - set(expected)
    if missing or extra:
        raise ValueError(f"Update {CATALOG.name}: unmapped {sorted(missing)}, removed {sorted(extra)}")


def official(version):
    # The current release lives at /component/, older releases have a version prefix.
    for prefix in ("", f"/versions/v{version}"):
        with urlopen(f"https://gpui-kit.com{prefix}/component/", timeout=25) as response:
            page = response.read().decode()
        if f">v{version}<" in page or f">v{version} (latest)<" in page:
            topics = re.findall(r'<a href="[^"]*/component/[^"?#]+" class="sidebar-item">([^<]+)</a>', page)
            if topics:
                return topics
    raise ValueError(f"Could not identify GPUI Kit v{version} sidebar")


def validate(rows, entries):
    for row in rows:
        for field in ("native", "entry"):
            if not re.fullmatch(r"(?:kit|component)(?:::[A-Za-z_]\w*)+", row[field]):
                raise ValueError(f"{row['topic']}: invalid {field}")
        for field in ("usage", "example"):
            value = row[field]
            if field == "example" and value in entries:
                continue
            if not (ROOT / value).is_file():
                raise ValueError(f"{row['topic']}: missing {field} {value}")


def compile_imports(rows):
    # An external crate catches accidental reliance on a direct gpui-kit dependency.
    BUILD.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=BUILD) as tmp:
        root = Path(tmp)
        shutil.copyfile(ROOT / "Cargo.lock", root / "Cargo.lock")
        (root / "Cargo.toml").write_text(
            '[package]\nname="catalog-check"\nversion="0.0.0"\nedition="2024"\npublish=false\n'
            '[workspace]\n[lib]\npath="lib.rs"\n[dependencies]\n'
            f'elegant-ui={{path="{ROOT.as_posix()}"}}\n', encoding="utf-8")
        lines = ["#![allow(unused_imports)]"]
        for i, row in enumerate(rows):
            for field in ("native", "entry"):
                lines.append(f"use elegant_ui::{row[field]} as Catalog{field.title()}{i};")
        (root / "lib.rs").write_text("\n".join(lines), encoding="utf-8")
        cargo = (subprocess.check_output(["rustup", "which", "cargo"], text=True).strip()
                 if shutil.which("rustup") else "cargo")
        env = os.environ.copy()
        if shutil.which("rustup"):
            env["RUSTC"] = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
        subprocess.run([cargo, "check", "--target-dir", BUILD, "--quiet"], cwd=root, env=env, check=True)
        if locked(root) != locked(ROOT):
            raise ValueError("Consumer resolved different GPUI Kit dependencies")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream", action="store_true", help="compare with published documentation")
    args = parser.parse_args()
    version, rows = load_catalog()
    versions = locked(ROOT)
    if len(versions) != 4 or set(versions.values()) != {version}:
        raise ValueError(f"Catalog {version} out of sync with {versions}. Review upstream topics.")
    check_topics(rows, official(version) if args.upstream else None)
    entries = (ROOT / "tests/visual/entries.txt").read_text(encoding="utf-8").splitlines()
    validate(rows, entries)
    compile_imports(rows)
    print(f"GPUI Kit {version}: {len(rows)} topics, imports, guides and examples verified")


if __name__ == "__main__":
    main()
