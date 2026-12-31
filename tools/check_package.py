"""Verify source documentation, then compile the README and examples from a real .crate."""
import argparse
import os
import posixpath
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from pathlib import Path
from urllib.parse import unquote, urlsplit

from release import check_package_metadata, check_release_files
from test_exports import catalog

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]
NAME = f"{PACKAGE['name']}-{PACKAGE['version']}"


def source_files(root):
    # Also works from source archives without a Git checkout.
    for folder, dirs, names in os.walk(root):
        dirs[:] = [
            d for d in dirs if d not in {".git", ".codegraph", "target", "__pycache__", ".ruff_cache"}
        ]
        for name in names:
            yield (Path(folder) / name).relative_to(root).as_posix()


def check_document_links(sdk, files=None):
    # Use archive names even on case-insensitive development machines.
    if files is None:
        files = set(source_files(sdk))
    targets = {}
    # The hand-written Kit guide links to Gallery entry points. A line can
    # still exist after an edit while pointing inside a different function.
    gallery = (sdk / "GALLERY.md").read_text(encoding="utf-8") if "GALLERY.md" in files else ""
    entry_points = set(re.findall(r"\((gallery/src/\w+\.rs#L\d+)\)", gallery))
    problems = []
    for name in sorted(files):
        if not name.endswith(".md"):
            continue
        fenced = False
        for line_number, line in enumerate((sdk / name).read_text(encoding="utf-8").splitlines(), 1):
            if line.lstrip().startswith(("```", "~~~")):
                fenced = not fenced
                continue
            if fenced:
                continue
            for raw in re.findall(r"\]\(([^)\s]+)(?:\s+[^)]*)?\)", line):
                link = urlsplit(raw)
                if link.scheme or link.netloc:
                    continue
                path = posixpath.normpath(posixpath.join(
                    posixpath.dirname(name), unquote(link.path))) if link.path else name
                if path not in files:
                    if not any(f.startswith(path + "/") for f in files):
                        problems.append(f"{name}:{line_number} -> {raw}")
                    continue
                if not link.fragment:
                    continue
                if path not in targets:
                    source = (sdk / path).read_text(encoding="utf-8")
                    headings = {re.sub(r"[^\w -]", "", h.lower()).strip().replace(" ", "-")
                                for h in re.findall(r"^#{1,6} (.+)$", source, re.MULTILINE)}
                    targets[path] = (len(source.splitlines()), headings)
                length, headings = targets[path]
                anchor = unquote(link.fragment)
                span = re.fullmatch(r"L(\d+)(?:-L(\d+))?", anchor)
                if span:
                    valid = 1 <= int(span[1]) <= int(span[2] or span[1]) <= length
                    if name == "GPUI_KIT.md" and path.startswith("gallery/src/") and not span[2]:
                        valid = valid and f"{path}#{anchor}" in entry_points
                else:
                    valid = not path.endswith(".md") or anchor in headings
                if not valid:
                    problems.append(f"{name}:{line_number} -> {raw}")
    if problems:
        raise ValueError(f"Broken links in {sdk}:\n" + "\n".join(problems))


def required_files(sources):
    """Retain sources even for features not compiled by a default library build."""
    required = {
        "build.rs", "Cargo.toml", "Cargo.lock", "CRATE.md", "LICENSE", "LICENSE-APACHE",
        "LICENSE-LUCIDE", "NOTICE.md", "src/renderer/d3d11/shaders.hlsl", "src/models/heat.json",
    }
    required.update(
        name for name in sources
        if (name.startswith(("src/", "tests/", "examples/")) and name.endswith(".rs"))
        or (name.startswith("resources/") and name.endswith((".json", ".svg")))
    )
    return required


def check_archive_files(files, sources):
    required = required_files(sources)
    if missing := required - files:
        raise ValueError(f"Missing crate files: {sorted(missing)}")
    if extra := files - required - {"Cargo.toml.orig", ".cargo_vcs_info.json"}:
        raise ValueError(f"Unexpected crate files: {sorted(extra)}")


APPS = ("settings", "inventory", "monitor")


def unpack_sdk(archive, sdk):
    with tarfile.open(archive) as crate:
        for entry in crate:
            if not entry.isfile() or not entry.name.startswith(sdk.name + "/"):
                raise ValueError(entry.name)
            dest = (sdk.parent / entry.name).resolve()
            if not dest.is_relative_to(sdk.resolve()):
                raise ValueError(entry.name)
            dest.parent.mkdir(parents=True, exist_ok=True)
            with dest.open("xb") as output:
                shutil.copyfileobj(crate.extractfile(entry), output)


def copy_apps(source, bins):
    bins.mkdir(parents=True, exist_ok=True)
    for name in (*APPS, "support"):
        if name in APPS:
            shutil.copyfile(source / f"{name}.rs", bins / f"{name}.rs")
        for module in (source / name).glob("*.rs"):
            (bins / name).mkdir(exist_ok=True)
            shutil.copyfile(module, bins / name / module.name)


def export_apps(work, destination):
    """Retain only the verified, standalone apps, package and consumer lockfile."""
    destination.mkdir(parents=True, exist_ok=False)
    for file in ("Cargo.toml", "Cargo.lock"):
        shutil.copyfile(work / file, destination / file)
    shutil.copytree(work / NAME, destination / NAME)
    copy_apps(work / "src/bin", destination / "src/bin")
    (destination / ".gitignore").write_text("/target/\n/*.bin\n", encoding="utf-8")
    print(f"Exported {NAME} and three apps to {destination}. Run cargo run --locked --bin inventory there.")


def verify(offline, contents_only=False, acceptance=False, desktop=False, workloads=False, export=None):
    if export is not None:
        if export.exists():
            raise SystemExit(f"Use a new directory for the app export: {export}")
        acceptance = True
    flags = ["--offline"] if offline else []
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    archive = target / "package" / (NAME + ".crate")
    if not archive.is_file():
        raise SystemExit(f"Missing {archive}, run cargo package --locked first")
    with tempfile.TemporaryDirectory(prefix="elegant-host-") as work:
        work = Path(work)
        sdk = work / NAME
        unpack_sdk(archive, sdk)
        # Keep the full source documentation checked even when not redistributed.
        sources = set(source_files(ROOT))
        check_release_files(ROOT, PACKAGE)
        check_document_links(ROOT, sources)
        files = {p.relative_to(sdk).as_posix() for p in sdk.rglob("*") if p.is_file()}
        check_archive_files(files, sources)
        package = tomllib.loads((sdk / "Cargo.toml").read_text(encoding="utf-8"))["package"]
        check_package_metadata(sdk, package)
        check_document_links(sdk, files)
        lock = tomllib.loads((sdk / "Cargo.lock").read_text(encoding="utf-8"))
        if any(p["name"] == "elegant-ui-gallery" for p in lock["package"]):
            raise ValueError("Gallery must not be an SDK dependency")
        if any(p.get("source", "").startswith("git+") for p in lock["package"]):
            raise ValueError("Git dependency in archive")
        print(f"Checked {NAME} package contents, metadata and Markdown links.", flush=True)
        if contents_only:
            return
        (work / "Cargo.toml").write_text(f"""[package]
name = "elegant-host-check"
version = "0.0.0"
edition = "2024"
[workspace]
exclude = ["{NAME}"]
[dependencies]
elegant-ui = {{path = "{NAME}", default-features = false}}
[features]
ui-tests = ["elegant-ui/ui-tests"]
[profile.dev]
debug = 0
""", encoding="utf-8")
        bins = work / "src/bin"
        bins.mkdir(parents=True)
        readme = (sdk / package["readme"]).read_text(encoding="utf-8")
        samples = re.findall(r"^```rust\n(.*?)^```", readme, re.MULTILINE | re.DOTALL)
        if not samples:
            raise ValueError("Missing runnable package README example")
        for i, example in enumerate(samples):
            (bins / f"readme_{i}.rs").write_text(example, encoding="utf-8")
        for template in ["minimal", "themed", "workbench"]:
            file = template + ".rs"
            (bins / file).write_bytes((sdk / "examples" / file).read_bytes())
        if acceptance:
            copy_apps(ROOT / "tools/acceptance", bins)
        subprocess.run(["cargo", "check", *flags, "--bins", "--message-format", "short"],
                       cwd=work, check=True)
        if acceptance:
            app_flags = ["--features", "ui-tests"]
            for name in APPS:
                app_flags.extend(["--bin", name])
            subprocess.run(
                ["cargo", "test", *flags, *app_flags],
                cwd=work, check=True,
            )
            if desktop:
                subprocess.run(["cargo", "build", *flags, *app_flags], cwd=work, check=True)
                images = target / "visual/consumers"
                images.mkdir(parents=True, exist_ok=True)
                for name in APPS:
                    snapshot = work / f"{name}.png"
                    subprocess.run(
                        ["cargo", "run", *flags, "--bin", name, "--features", "ui-tests",
                         "--", "smoke.bin", "--smoke"],
                        cwd=work, check=True, timeout=60,
                        env=dict(os.environ, ELEGANT_HOST_SNAPSHOT=str(snapshot.resolve())),
                    )
                    if sys.platform == "linux":
                        # The host checks its scene. check_linux_apps.py verifies
                        # actual pixels using a private Xvfb framebuffer.
                        continue
                    if not snapshot.is_file() or not snapshot.stat().st_size:
                        raise ValueError(f"{name} did not produce a native frame")
                    shutil.copyfile(snapshot, images / snapshot.name)
        if workloads:
            tests = work / "tests"
            tests.mkdir()
            (tests / "workloads.rs").write_bytes((ROOT / "tools/acceptance/workloads.rs").read_bytes())
            subprocess.run(
                ["cargo", "test", *flags, "--release", "--features", "elegant-ui/ui-tests",
                 "--test", "workloads", "--", "--nocapture", "--test-threads=1"],
                cwd=work, check=True,
            )
        # Generate from the checkout, compile against the unpacked SDK alone.
        # Gallery-only programs are checked in a separate host by test_exports.py.
        entries = [row for row in catalog(offline=offline).values() if row["independent"]]
        if not entries:
            raise ValueError("No standalone Gallery programs")
        modules = ["#![allow(dead_code)]", "#![deny(unused_variables)]"]
        for row in entries:
            for field in ("program", "english_program", "custom"):
                modules.append(f"mod {field}_{row['id']} {{\n{row[field]}\n}}")
        (bins / "generated.rs").write_text("\n".join(modules) + "\nfn main() {}\n", encoding="utf-8")
        subprocess.run(["cargo", "check", *flags, "--bin", "generated",
                        "--message-format", "short"], cwd=work, check=True)
        print(f"Verified {NAME} in an isolated host, README, 3 templates and {len(entries)} standalone programs.")
        if export is not None:
            export_apps(work, export)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--export-apps", type=Path, metavar="NEW_DIR",
                        help="run acceptance and retain three tested apps with the unpacked SDK")
    scope = parser.add_mutually_exclusive_group()
    scope.add_argument("--contents-only", action="store_true", help="skip host compilation")
    scope.add_argument("--acceptance", action="store_true",
                       help="also run downstream application tests against the unpacked SDK")
    scope.add_argument("--desktop", action="store_true",
                       help="run acceptance tests and inspect two native frames per consumer")
    scope.add_argument("--workloads", action="store_true",
                       help="run Release measurements of filled tables and a bounded paging host")
    args = parser.parse_args()
    if args.export_apps is not None and (args.contents_only or args.workloads):
        parser.error("--export-apps is for application checks, optionally with --desktop")
    verify(args.offline, args.contents_only, args.acceptance or args.desktop,
           args.desktop, args.workloads, args.export_apps)
