"""Build inspector fragments and programs in a clean app without demo features."""

import argparse
import csv
import json
import re
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def catalog(source=None, *, offline=False):
    if source:
        output = Path(source).read_text(encoding="utf-8-sig")
    else:
        output = subprocess.check_output(
            [
                "cargo",
                "run",
                "--locked",
                *(["--offline"] if offline else []),
                "--quiet",
                "-p",
                "elegant-ui-gallery",
                "--features",
                "ui-tests",
                "--",
                "--emit-inspector-catalog",
            ],
            cwd=ROOT,
        ).decode("utf-8")
    rows = json.loads(output)
    expected = (
        (ROOT / "tests/visual/entries.txt").read_text(encoding="utf8").splitlines()
    )
    if [row["id"] for row in rows] != expected:
        raise ValueError("Inspector catalog and Gallery registry differ")
    if len(set(expected)) != len(expected):
        raise ValueError("Duplicate entry ID in Gallery registry")
    return {row["id"]: row for row in rows}


def verify_hosted(hosted, workspace):
    """Compile Gallery programs using only their copied host dependency."""
    if len({row["dependency"] for row in hosted}) != 1:
        raise ValueError("Gallery examples must agree on their dependency")
    (workspace / "src").mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / "Cargo.lock", workspace / "Cargo.lock")
    declaration = hosted[0]["dependency"].replace("../ElegantUI", ROOT.as_posix())
    (workspace / "Cargo.toml").write_text(
        '[package]\nname="gallery-user"\nversion="0.0.0"\nedition="2024"\n'
        '[workspace]\n[profile.dev]\ndebug=0\n' + declaration, encoding="utf8"
    )
    modules = ["#![allow(dead_code)]", "#![deny(unused_imports,unused_variables)]"]
    for row in hosted:
        for variant, locale in (("program", "zh-CN"), ("english_program", "en")):
            code = row[variant]
            launch = rf'elegant_ui_gallery::run_demo\(\s*"{re.escape(row["id"])}",\s*"{locale}",'
            if not re.search(launch, code):
                raise ValueError(f"{row['id']}: missing {locale} Gallery launch")
            modules.append(f"mod {variant}_{row['id']} {{\n{code}\n}}")
    (workspace / "src/main.rs").write_text("\n".join(modules) + "\nfn main() {}\n", encoding="utf8")
    subprocess.run(["cargo", "check", "--message-format", "short"], cwd=workspace, check=True)


def consumer_source(data):
    # This project does not depend on a Gallery model or a direct GPUI dependency.
    sources = (ROOT / "tools/consumer.rs").read_text(encoding="utf8")
    for name in ["input", "button", "switch", "select", "form"]:
        sources += f"\npub mod {name} {{\n{data[name]['component']}\n}}\n"
    for name in ["button", "switch"]:
        sources += f"\npub mod custom_{name} {{\n{data[name]['custom_component']}\n}}\n"
    return sources


def verify(data, workspace):
    out = workspace / "src/bin"
    marker = workspace / ".elegant-consumer"
    if workspace.exists() and any(workspace.iterdir()) and not marker.exists():
        raise ValueError("Choose a new workspace or a previous test_exports workspace")
    out.mkdir(parents=True, exist_ok=True)
    marker.touch()
    shutil.copyfile(ROOT / "Cargo.lock", workspace / "Cargo.lock")
    for row in data.values():
        deps = tomllib.loads(row["dependency"])["dependencies"]
        expected = "elegant-ui" if row["independent"] else "elegant-ui-gallery"
        if set(deps) != {expected}:
            raise ValueError(f"Wrong dependency for {row['id']}")
    clean = [row for row in data.values() if row["independent"]]
    if len({row["dependency"] for row in clean}) != 1:
        raise ValueError(
            "Compile standalone examples with their own declared dependency profile"
        )
    for field in (
        "component",
        "program",
        "custom",
        "custom_component",
        "english_component",
        "english_program",
    ):
        body = ["#![allow(dead_code)]\n#![deny(unused_imports,unused_variables)]"]
        for row in clean:
            code = row[field]
            if not code.strip() or "props.configurator::" in code:
                raise ValueError(f"{row['id']}: incomplete {field}")
            if field.startswith("english_") and re.search("[一-鿿]", code):
                raise ValueError(f"{row['id']}: untranslated English code")
            if field.endswith("component") and (
                ".preview_state(" in code or re.search(r"(?m)^fn main\s*\(", code)
            ):
                raise ValueError(f"{row['id']}: leaked preview or app lifecycle")
            if (
                "elegant_ui_gallery" in code
                or "ui.model(" in code
                or ".configured(props)" in code
                or ".nested(props" in code
                or "local_fmt!(" in code
                or "sample_text!(" in code
            ):
                raise ValueError(f"{row['id']} still requires the gallery")
            body.append(f"mod example_{row['id']} {{\n{code}\n}}")
        (out / (field + ".rs")).write_text(
            "\n".join(body) + "\nfn main() {}\n", encoding="utf8"
        )
    contracts = {}
    for row in clean:
        for name, source in row["interfaces"].items():
            if contracts.setdefault(name, source) != source:
                raise ValueError(f"{name} changed across independent examples")
    expected = set()
    for line in (
        (ROOT / "gallery/src/inspector/methods.tsv")
        .read_text(encoding="utf8")
        .splitlines()
    ):
        ty, name, kind, *_ = line.split("\t")
        if kind in ("template", "event", "constructor"):
            expected.add(f"{ty}.{name}")
    if set(contracts) != expected:
        raise ValueError(
            f"Missing or extra API integration examples: {sorted(set(contracts) ^ expected)}"
        )
    wiring = ["#![allow(dead_code)]", "#![deny(unused_imports,unused_variables)]"]
    for index, (name, source) in enumerate(sorted(contracts.items())):
        wiring.append(f"mod example_{index} {{ // {name}\n{source}\n}}")
    (out / "interfaces.rs").write_text(
        "\n".join(wiring) + "\nfn main() {}\n", encoding="utf8"
    )
    print(f"Checking {len(contracts)} copied Rust integrations.", flush=True)
    hosted = [row for row in data.values() if not row["independent"]]
    if hosted:
        verify_hosted(hosted, workspace / "hosted")
    (out / "workflow.rs").write_text(consumer_source(data), encoding="utf8")
    topics = list(
        csv.DictReader(
            (ROOT / "docs/kit-catalog.tsv").read_text(encoding="utf8").splitlines()[1:],
            delimiter="\t",
        )
    )
    for topic in topics:
        example = topic["example"]
        if example.startswith("examples/"):
            shutil.copyfile(ROOT / example, out / Path(example).name)
        elif not data[example]["independent"]:
            raise ValueError(f"{topic['topic']} has no standalone example")
    print(f"Mapped {len(topics)} Kit topics to SDK examples.", flush=True)
    manifest = clean[0]["dependency"].replace("../ElegantUI", ROOT.as_posix())
    (workspace / "Cargo.toml").write_text(
        """[package]
name = "sdk-user"
edition = "2024"
version = "0.0.0"
[workspace]
[profile.dev]
debug = 0
[features]
full = ["elegant-ui/default"]
ui-tests = ["elegant-ui/ui-tests"]
"""
        + manifest,
        encoding="utf8",
    )
    for features in ([], ["--features", "full"]):
        subprocess.run(
            ["cargo", "check", "--bins", "--message-format", "short", *features],
            cwd=workspace,
            check=True,
        )
    for profile in ("ui-tests", "full,ui-tests"):
        subprocess.run(
            [
                "cargo",
                "test",
                "--bin",
                "workflow",
                "--features",
                profile,
                "--message-format",
                "short",
            ],
            cwd=workspace,
            check=True,
        )
    print(
        f"Compiled {len(clean)} independent programs and fragments in both feature profiles "
        f"and {len(hosted)} Gallery programs in both languages."
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--catalog")
    parser.add_argument(
        "--work", type=Path, help="Preserve a test workspace for diagnostics"
    )
    args = parser.parse_args()
    data = catalog(args.catalog)
    if args.work:
        verify(data, args.work.resolve())
    else:
        with tempfile.TemporaryDirectory(prefix="elegant-consumer-") as tmp:
            verify(data, Path(tmp))
