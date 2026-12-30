"""Verify source documentation, then compile the README and examples from a real .crate."""
import argparse
import os
import posixpath
import re
import subprocess
import tarfile
import tempfile
import tomllib
from pathlib import Path
from urllib.parse import unquote, urlsplit

from release import check_package_metadata, check_release_files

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
                                for h in re.findall(r"^#{1,6} (.+)$", source, re.MULTILINE)}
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
        raise ValueError(f"Broken links in {sdk}:\n" + "\n".join(problems))


def required_files(sources):
    """Retain sources even for features not compiled by a default library build."""
    required = {
        "build.rs", "Cargo.toml", "Cargo.lock", "CRATE.md", "LICENSE", "LICENSE-APACHE",
        "LICENSE-LUCIDE", "NOTICE.md", "src/renderer/d3d11/shaders.hlsl", "src/models/heat.json",
        "examples/gallery/inspector/methods.tsv", "examples/gallery/entries.en.tsv",
        "tests/visual/entries.txt", "tests/visual/control-states.txt", "tests/visual/expanded.txt",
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
        readme = (sdk / package["readme"]).read_text(encoding="utf-8")
        samples = re.findall(r"^```rust\n(.*?)^```", readme, re.MULTILINE | re.DOTALL)
        if not samples:
            raise ValueError("Missing runnable package README example")
        for i, example in enumerate(samples):
            (bins / f"readme_{i}.rs").write_text(example, encoding="utf-8")
        for template in ["minimal", "themed", "workbench"]:
            file = template + ".rs"
            (bins / file).write_bytes((sdk / "examples" / file).read_bytes())
        subprocess.run(["cargo", "check", *flags, "--bins", "--message-format", "short"],
                       cwd=work, check=True)
        subprocess.run(["cargo", "test", "--locked", *flags, "--example", "gallery",
                        "--features", "ui-tests", "gallery_index_matches_the_live_registry"],
                       cwd=sdk, check=True)
        fixture = subprocess.check_output(["cargo", "run", "--locked", *flags, "--quiet",
                                           "--example", "gallery", "--features", "ui-tests",
                                           "--", "--emit-inspector-fixture"], cwd=sdk)
        entries = (sdk / "tests/visual/entries.txt").read_text(encoding="utf-8").splitlines()
        if fixture.count(b"mod example_") != len(entries):
            raise ValueError("Incomplete code generator output")
        (bins / "generated.rs").write_bytes(fixture)
        subprocess.run(["cargo", "check", *flags, "--bin", "generated", "--features",
                        "demos", "--message-format", "short"], cwd=work, check=True)
        print(f"Verified {NAME} in an isolated host, README, 3 templates and {len(entries)} programs.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--contents-only", action="store_true", help="skip host compilation")
    args = parser.parse_args()
    verify(args.offline, args.contents_only)
