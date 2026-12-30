"""Compile the three templates and the Gallery generator output against a real .crate."""
import argparse
import os
import posixpath
import re
from pathlib import Path
import subprocess
import tarfile
import tempfile
import tomllib
from urllib.parse import unquote, urlsplit

from release import check_release_files

ROOT = Path(__file__).resolve().parents[1]
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
NAME = f"elegant-ui-{VERSION}"


def check_document_links(sdk):
    # Use archive names even on case-insensitive development machines.
    files = {p.relative_to(sdk).as_posix() for p in sdk.rglob("*") if p.is_file()}
    targets = {}
    # The hand-written Kit guide links to Gallery entry points. A line can
    # still exist after an edit while pointing inside a different function.
    gallery = (sdk / "GALLERY.md").read_text(encoding="utf-8") if "GALLERY.md" in files else ""
    entry_points = set(re.findall(r"\((examples/gallery/\w+\.rs#L\d+)\)", gallery))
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
                                for h in re.findall(r"^#{1,6} (.+)$", source, re.M)}
                    targets[path] = (len(source.splitlines()), headings)
                length, headings = targets[path]
                anchor = unquote(link.fragment)
                span = re.fullmatch(r"L(\d+)(?:-L(\d+))?", anchor)
                if span:
                    valid = 1 <= int(span[1]) <= int(span[2] or span[1]) <= length
                    if name == "GPUI_KIT.md" and path.startswith("examples/gallery/") and not span[2]:
                        valid = valid and f"{path}#{anchor}" in entry_points
                else:
                    valid = not path.endswith(".md") or anchor in headings
                if not valid:
                    problems.append(f"{name}:{line_number} -> {raw}")
    if problems:
        raise ValueError("Broken links in crate:\n" + "\n".join(problems))


def verify(offline, contents_only=False):
    flags = ["--offline"] if offline else []
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    archive = target / "package" / (NAME + ".crate")
    if not archive.is_file():
        raise SystemExit(f"Missing {archive}, run cargo package --locked first")
    with tempfile.TemporaryDirectory(prefix="elegant-host-") as work:
        work = Path(work)
        sdk = work / NAME
        with tarfile.open(archive) as crate:
            for entry in crate:
                if not entry.isfile():
                    raise ValueError(entry.name)
                dest = (work / entry.name).resolve()
                if not dest.is_relative_to(sdk.resolve()):
                    raise ValueError(entry.name)
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(crate.extractfile(entry).read())
        for name in [".cargo", ".codegraph", ".github", ".gitignore", "mise.toml",
                     "tools", "renderers", "docs/components.tsv", "TODO.md", "CONTRIBUTING.md"]:
            if (sdk / name).exists():
                raise ValueError(f"Unexpected project file in package: {name}")
        if any((sdk / "tests/visual").glob("*.png")):
            raise ValueError("Visual test screenshots included in package")
        for source in (ROOT / "tests").rglob("*.rs"):
            if not (sdk / source.relative_to(ROOT)).is_file():
                raise ValueError(f"Missing integration test in package: {source.relative_to(ROOT)}")
        package = tomllib.loads((sdk / "Cargo.toml").read_text(encoding="utf-8"))["package"]
        check_release_files(sdk, package)
        check_document_links(sdk)
        for name in ["build.rs", "tests/visual/entries.txt", "tests/visual/control-states.txt",
                     "tests/visual/expanded.txt", "src/renderer/d3d11/shaders.hlsl", "LICENSE",
                     "LICENSE-APACHE", "LICENSE-LUCIDE", "NOTICE.md", "QUALITY.md",
                     "docs/inspector-coverage.md", "examples/gallery/inspector/methods.tsv",
                     "GALLERY.en.md", "docs/gallery-guide.en.md", "docs/kit-guide.en.md",
                     "examples/accessibility.rs", "examples/gallery/entries.en.tsv", "docs/accessibility.md"]:
            if not (sdk / name).is_file():
                raise ValueError(f"Missing required file in package: {name}")
        lock = tomllib.loads((sdk / "Cargo.lock").read_text(encoding="utf-8"))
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
demos = ["elegant-ui/showcase"]
[profile.dev]
debug = 0
""", encoding="utf-8")
        bins = work / "src/bin"
        bins.mkdir(parents=True)
        for template in ["minimal", "themed", "workbench"]:
            file = template + ".rs"
            (bins / file).write_bytes((sdk / "examples" / file).read_bytes())
        subprocess.run(["cargo", "check", *flags, "--bins", "--message-format", "short"],
                       cwd=work, check=True)
        fixture = subprocess.check_output(["cargo", "run", "--locked", *flags, "--quiet",
                                           "--example", "gallery", "--features", "ui-tests",
                                           "--", "--emit-inspector-fixture"], cwd=sdk)
        entries = (sdk / "tests/visual/entries.txt").read_text(encoding="utf-8").splitlines()
        if fixture.count(b"mod example_") != len(entries):
            raise ValueError("Incomplete code generator output")
        (bins / "generated.rs").write_bytes(fixture)
        subprocess.run(["cargo", "check", *flags, "--bin", "generated", "--features",
                        "demos", "--message-format", "short"], cwd=work, check=True)
        print(f"Verified {NAME} in an isolated host, 3 templates and {len(entries)} programs.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--contents-only", action="store_true", help="skip host compilation")
    args = parser.parse_args()
    verify(args.offline, args.contents_only)
