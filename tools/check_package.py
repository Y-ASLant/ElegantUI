"""Compile the three templates and the Gallery generator output against a real .crate."""
import argparse
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
NAME = f"elegant-ui-{VERSION}"


def verify(offline):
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
                     "tools", "renderers", "docs/components.tsv"]:
            if (sdk / name).exists():
                raise ValueError(f"Unexpected project file in package: {name}")
        if any((sdk / "tests/visual").glob("*.png")):
            raise ValueError("Visual test screenshots included in package")
        for source in (ROOT / "tests").glob("*.rs"):
            if not (sdk / "tests" / source.name).is_file():
                raise ValueError(f"Missing integration test in package: {source.name}")
        for name in ["build.rs", "src/renderer/d3d11/shaders.hlsl", "LICENSE",
                     "LICENSE-APACHE", "LICENSE-LUCIDE", "NOTICE.md"]:
            if not (sdk / name).is_file():
                raise ValueError(f"Missing required file in package: {name}")
        lock = tomllib.loads((sdk / "Cargo.lock").read_text(encoding="utf-8"))
        if any(p.get("source", "").startswith("git+") for p in lock["package"]):
            raise ValueError("Git dependency in archive")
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
                                           "--", "--emit-inspector-fixture"], cwd=ROOT)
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
    verify(parser.parse_args().offline)
