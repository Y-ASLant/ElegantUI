"""Test two unchanged apps against the published SDK, local .crate, and restored lock."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib

from check_package import NAME, PACKAGE, ROOT, unpack_sdk
from test_exports import catalog, consumer_source

PUBLISHED = tomllib.loads((ROOT / "tools/published.toml").read_text(encoding="utf-8"))
FIXTURES = ROOT / "tools/acceptance"


def host_manifest(candidate):
    dep = f'path = "{NAME}"' if candidate else f'version = "={PUBLISHED["version"]}"'
    return f"""[package]
name = "elegant-upgrade"
version = "0.0.0"
edition = "2024"
[workspace]
exclude = ["{NAME}"]
[features]
default = ["elegant-ui/default"]
ui-tests = ["elegant-ui/ui-tests"]
[dependencies]
elegant-ui = {{ {dep}, default-features = false }}
[dev-dependencies]
serde_json = "1"
[profile.dev]
debug = 0
"""


def check_lock(lock, candidate):
    packages = tomllib.loads(lock.decode("utf-8"))["package"]
    sdk, = [item for item in packages if item["name"] == "elegant-ui"]
    if candidate:
        if sdk["version"] != PACKAGE["version"] or sdk.get("source"):
            raise ValueError("Expected the local unpacked SDK")
    elif (sdk["version"] != PUBLISHED["version"] or sdk.get("checksum") != PUBLISHED["checksum"]
          or sdk.get("source") != "registry+https://github.com/rust-lang/crates.io-index"):
        raise ValueError("Expected the verified crates.io release")
    return {(p["name"], p["version"], p.get("source"), p.get("checksum"))
            for p in packages if p["name"] != "elegant-ui"}


def run(work, report, stage, variant, env, command):
    log = report / f"{stage}-{variant}-{command[1]}.log"
    with log.open("wb") as output:
        result = subprocess.run(command, cwd=work, env=env, stdout=output, stderr=subprocess.STDOUT)
    if result.returncode:
        raise RuntimeError(f"Failed {command} in {stage} / {variant}. See {log}")
    return log.read_text(encoding="utf-8", errors="replace")


def digest(contents):
    return hashlib.sha256(contents).hexdigest()


def rehearse(work, out, archive, data, offline):
    unpack_sdk(archive, work / NAME)
    bins = work / "src/bin"
    (bins / "support").mkdir(parents=True)
    shutil.copyfile(FIXTURES / "support/mod.rs", bins / "support/mod.rs")
    shutil.copyfile(FIXTURES / "compatibility.rs", bins / "support/compatibility.rs")
    settings = (FIXTURES / "settings.rs").read_text(encoding="utf-8")
    settings += '\n#[cfg(test)]\n#[path = "support/compatibility.rs"]\nmod compatibility;\n'
    (bins / "settings.rs").write_text(settings, encoding="utf-8")
    (bins / "workflow.rs").write_text(consumer_source(data), encoding="utf-8")
    report = {
        "published": PUBLISHED, "candidate": PACKAGE["version"],
        "archive_sha256": digest(archive.read_bytes()),
        "host_sha256": {p.relative_to(work).as_posix(): digest(p.read_bytes()) for p in bins.rglob("*.rs")},
        "stages": [],
    }
    manifest = work / "Cargo.toml"
    lock = work / "Cargo.lock"
    flags = ["--offline"] if offline else []
    for phase in ("published", "candidate", "rollback"):
        candidate = phase == "candidate"
        if phase == "rollback":
            for file in (manifest, lock):
                shutil.copyfile(out / f"published-{file.name}", file)
        else:
            manifest.write_text(host_manifest(candidate), encoding="utf-8")
        if phase == "published":
            # Resolve once. Every subsequent build is locked. Changing just the
            # SDK source in the candidate phase must leave other versions intact.
            run(work, out, phase, "resolve", os.environ, ["cargo", "generate-lockfile", *flags])
        elif candidate:
            run(work, out, phase, "resolve", os.environ,
                ["cargo", "check", "--bins", *flags])
        resolved = check_lock(lock.read_bytes(), candidate)
        if phase == "published":
            original = resolved
        elif resolved != original:
            raise ValueError("Other dependencies changed during the SDK comparison")
        if phase == "rollback" and lock.read_bytes() != (out / "published-Cargo.lock").read_bytes():
            raise ValueError("Could not restore the original lockfile")
        for file in (manifest, lock):
            shutil.copyfile(file, out / f"{phase}-{file.name}")
        for variant, options in (("default", []), ("minimal", ["--no-default-features"])):
            data_dir = work / f"config-{variant}"
            data_dir.mkdir(exist_ok=True)
            env = dict(os.environ, ELEGANT_UPGRADE_DATA=str(data_dir), ELEGANT_UPGRADE_PHASE=phase)
            common = ["--bins", "--locked", *flags, *options]
            run(work, out, phase, variant, env, ["cargo", "check", *common])
            output = run(work, out, phase, variant, env,
                         ["cargo", "test", *common, "--features", "ui-tests", "--", "--test-threads=1"])
            counts = [int(n) for n in re.findall(r"test result: ok\. (\d+) passed", output)]
            if sorted(counts) != [2, 3]:
                raise ValueError(f"Missing downstream checks for {phase}/{variant}: {counts}")
            for file in ("settings.bin", "theme.json"):
                from_app = (data_dir / file).read_bytes()
                if phase != "published":
                    saved = (out / f"published-{variant}-{file}").read_bytes()
                    if from_app != saved:
                        raise ValueError(f"{phase} changed the saved {file}")
                (out / f"{phase}-{variant}-{file}").write_bytes(from_app)
            print(f"{phase} {variant}: {sum(counts)} tests, settings and theme verified", flush=True)
            report["stages"].append({"phase": phase, "profile": variant, "passed": sum(counts),
                                     "lock_sha256": digest(lock.read_bytes())})
    if report["host_sha256"] != {p.relative_to(work).as_posix(): digest(p.read_bytes()) for p in bins.rglob("*.rs")}:
        raise ValueError("Host source changed")
    (out / "summary.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--catalog", type=Path, help="frozen inspector export, preferably from the published commit")
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--output", type=Path, required=True, help="new directory for logs, sample data and locks")
    args = parser.parse_args()
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    archive = target / "package" / (NAME + ".crate")
    if not archive.is_file():
        parser.error("Run cargo package --locked -p elegant-ui first")
    args.output.mkdir(parents=True, exist_ok=False)
    data = catalog(args.catalog, offline=args.offline)
    with tempfile.TemporaryDirectory(prefix="elegant-upgrade-") as temp:
        rehearse(Path(temp), args.output, archive, data, args.offline)


if __name__ == "__main__":
    main()
