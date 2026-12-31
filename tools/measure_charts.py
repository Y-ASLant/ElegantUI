"""Measure one Windows Gallery build across D3D11 adapters and software."""
import argparse
import csv
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from compare_frames import display_outputs, measurements


def presentations(path, frame):
    """Correlate successful submissions and observed IDs in the steady interval.

    A sampled ID can repeat, be skipped by polling, or refer to warm-up.
    These counts are not displayed FPS. Some drivers return zero timestamps.
    """
    with path.open(encoding="utf-8", newline="") as file:
        rows = [r for r in csv.DictReader(file)
                if frame["begin_us"] <= int(r["us"]) <= frame["end_us"]]
    if not rows or abs(len(rows) - frame["frames"]) > 1:
        raise ValueError(f"Unmatched presentation trace: {path}")
    submitted = {int(r["submitted"]) for r in rows if not int(r["submit_error"])}
    observed = {int(r["presented"]) for r in rows if not int(r["stats_error"])}
    timed = [r for r in rows if not int(r["stats_error"])
             and int(r["refresh"]) > 0 and int(r["sync_qpc"]) > 0]
    return {
        "queries": len(rows), "submitted_ids": len(submitted),
        "observed_ids": len(submitted & observed), "nonzero_timing_samples": len(timed),
        "errors": sum(bool(int(r["stats_error"]) or int(r["submit_error"])) for r in rows),
    }


def analyze(stem, seconds):
    output = stem.with_suffix(".log").read_text(encoding="utf-8")
    device = re.search(r"^GRAPHICS (.*?) -> (.+) software=(true|false)$", output, re.M)
    if not device:
        raise ValueError(f"Missing actual adapter in {stem}")
    frame = measurements(stem.with_suffix(".csv"), output, seconds)
    return dict(frame, device=device[2], software=device[3] == "true",
                dxgi=presentations(stem.with_suffix(".dxgi.csv"), frame))


def capture(gallery, traces, stem, mode, seconds, env):
    outputs = display_outputs()
    files = {traces / "trace.csv": stem.with_suffix(".csv"),
             traces / "presentations.csv": stem.with_suffix(".dxgi.csv")}
    last = {p: p.stat().st_mtime_ns if p.exists() else None for p in files}
    command = [str(gallery.resolve()), "--check-frames", "--chart-only", "--dxgi-stats",
               f"--graphics={mode}", f"--chart-seconds={seconds}"]
    with stem.with_suffix(".log").open("wb") as log:
        process = subprocess.run(command, stdout=log, stderr=subprocess.STDOUT,
                                 timeout=seconds + 90, env=env)
    for path, dest in files.items():
        if not path.is_file() or path.stat().st_mtime_ns == last[path]:
            raise RuntimeError(f"No new {path}. See {stem}.log")
        shutil.copyfile(path, dest)
    frame = analyze(stem, seconds)
    if outputs != display_outputs():
        raise RuntimeError(f"Changed desktop outputs at {stem}")
    frame["outputs"] = outputs
    if process.returncode and frame["passed"]:
        raise RuntimeError(f"Unexpected process exit {process.returncode} at {stem}")
    if mode != "auto" and frame["software"] != (mode == "software"):
        raise RuntimeError(f"Unexpected fallback at {stem}")
    return frame


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("gallery", type=Path)
    parser.add_argument("--traces", type=Path, default=Path("target/perf"),
                        help="target/perf in the checkout used to build the Gallery")
    parser.add_argument("--output", required=True, type=Path, help="new results directory")
    parser.add_argument("--graphics", nargs="+", default=["auto", "software"])
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--seconds", type=int, default=60)
    args = parser.parse_args()
    if not 1 <= args.seconds <= 300 or args.rounds < 1:
        parser.error("Use 1..300 seconds and at least one round")
    if len(set(args.graphics)) != len(args.graphics) or not all(
            re.fullmatch(r"auto|software|[0-9]+", mode) for mode in args.graphics):
        parser.error("Use distinct adapter indices, auto or software")
    args.output.mkdir(parents=True, exist_ok=False)
    result = {}
    with tempfile.TemporaryDirectory(prefix="elegant-chart-") as prefs:
        env = dict(os.environ, APPDATA=prefs, LOCALAPPDATA=prefs)
        for i in range(1, args.rounds + 1):
            for mode in args.graphics:
                stem = args.output / f"gpu-{mode}-{i}"
                frame = capture(args.gallery, args.traces, stem, mode, args.seconds, env)
                if result and next(iter(result.values()))[0]["outputs"] != frame["outputs"]:
                    raise RuntimeError(f"Desktop changed between samples at {stem}")
                rows = result.setdefault(mode, [])
                if rows and (rows[0]["device"], rows[0]["screen"]) != (frame["device"], frame["screen"]):
                    raise RuntimeError(f"Adapter or display changed for {stem}")
                rows.append(frame)
                print(f"{stem.name} {frame['device']} {frame['frames']} frames, "
                      f"P95 {frame['root_to_done_p95_us']} us, missed {frame['missed_pct']:.2f}%, "
                      f"{frame['callbacks_hz']:.1f} callbacks/s", flush=True)
                (args.output / "summary.json").write_text(
                    json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    if not all(r["passed"] for rows in result.values() for r in rows):
        raise SystemExit("Frame budget or scheduling target missed. Raw samples and summary retained.")


if __name__ == "__main__":
    main()
