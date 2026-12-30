"""Bundle the committed SDK source and the verified rust programs from --inspect-tour."""
import io
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "target/dist"


def bundle():
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=ROOT)

    if git("status", "--porcelain").strip():
        raise SystemExit("Run after committing the version to bundle")
    revision = git("rev-parse", "HEAD").decode().strip()
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    name = f"ElegantUI-{version}"
    folder = ROOT / "target/visual/inspector"
    entries = (ROOT / "tests/visual/entries.txt").read_text(encoding="utf-8").splitlines()
    if (folder / "verified.txt").read_text(encoding="utf-8").splitlines() != entries:
        raise SystemExit("Run the Gallery inspector tour first")
    programs = {}
    for key in entries:
        if not re.fullmatch(r"[A-Za-z_][A-Za-z_0-9]*", key):
            raise SystemExit(f"invalid example ID: {key}")
        program = (folder / (key + ".rs")).read_text(encoding="utf-8")
        if "fn main()" not in program:
            raise SystemExit(f"missing main: {key}")
        programs[key] = program
    # Format only generated programs in a private directory, never the checkout.
    with tempfile.TemporaryDirectory(prefix="elegant-programs-") as staging:
        staging = Path(staging)
        for key, source in programs.items():
            (staging / f"{key}.rs").write_text(source, encoding="utf-8")
        for start in range(0, len(entries), 32):
            subprocess.run(["rustfmt", "--edition", "2024",
                            *(f"{name}.rs" for name in entries[start:start+32])],
                           cwd=staging, check=True)
        programs = {name: (staging / f"{name}.rs").read_text(encoding="utf-8") for name in entries}
    DIST.mkdir(parents=True, exist_ok=True)
    out = DIST / f"{name}.zip"
    archive = git("archive", "--format=zip", revision)
    with zipfile.ZipFile(out, "w", compression=zipfile.ZIP_DEFLATED) as dist:
        with zipfile.ZipFile(io.BytesIO(archive)) as checkout:
            for path in checkout.namelist():
                if not path.endswith("/") and not path.startswith(".codegraph/"):
                    dist.writestr(f"{name}/{path}", checkout.read(path))
        dist.writestr(f"{name}/REVISION", revision + "\n")
        dist.writestr(f"{name}/programs/Cargo.toml", f"""[workspace]

[package]
name = "elegant-ui-examples"
version = "{version}"
publish = false
edition = "2024"

[dependencies]
elegant-ui = {{ path = ".." }}
elegant-ui-gallery = {{ path = "../gallery" }}

[profile.dev]
debug = 0
""")
        dist.writestr(f"{name}/programs/README.md", "# Runnable examples\n\n"
                      "From this directory run \u0060cargo run --bin button\u0060. "
                      "Substitute a file stem from src/bin. Examples use the local SDK with "
                      "the local Gallery host. See ../GALLERY.md for the interactive index.\n")
        for key, program in programs.items():
            dist.writestr(f"{name}/programs/src/bin/{key}.rs", program)
    print(f"{out}: {len(programs)} runnable programs, commit {revision}")


if __name__ == "__main__":
    bundle()
