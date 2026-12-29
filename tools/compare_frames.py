"""Pair two real Gallery builds. No compilation or network traffic during sampling."""
import argparse
import csv
import json
from pathlib import Path
import re
from statistics import mean
import subprocess

from compare_perf import summary


def frame_stages(path):
    # Each begin/end encloses a steady-state sample. A build without the
    # chart-only switch runs the full suite, where clock/Balanced is case 7.
    samples = []
    current = None
    events = {}
    for stamp, name in csv.reader(path.read_text(encoding="utf-8").splitlines()):
        if name == "begin":
            current = []
            samples.append(current)
            events = {}
        elif name == "end":
            current = None
        elif current is not None:
            if name == "root":
                events = {}
            events[name] = int(stamp)
            if name == "done" and "root" in events and "draw" in events:
                current.append(events)
                events = {}
    if len(samples) not in (1, 9):
        raise ValueError(f"{path}: expected a chart-only or complete Gallery trace")
    frames = samples[0 if len(samples) == 1 else 6]
    if not frames:
        raise ValueError(f"{path}: no completed chart frames")
    result = {"frames": len(frames)}
    for key, a, b in (
        ("prepare_us", "root", "draw"),
        ("submit_us", "draw", "present"),
        ("present_to_done_us", "present", "done"),
        ("plot_us", "plot-start", "plot-end"),
        ("paths_us", "plot-project", "plot-emit"),
    ):
        values = [frame[b] - frame[a] for frame in frames if a in frame and b in frame]
        if values:
            result[key] = mean(values)
    if "plot_us" in result:
        result["navigation_rebuilds"] = sum("navigation-build" in frame for frame in frames)
    return result


def sample(binary, trace):
    last = trace.stat().st_mtime_ns if trace.exists() else None
    proc = subprocess.run([str(binary.resolve()), "--check-frames", "--chart-only"],
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                          encoding="utf-8", errors="replace", timeout=90)
    if proc.returncode or not trace.exists() or trace.stat().st_mtime_ns == last:
        raise RuntimeError(f"No fresh trace for {binary} at {trace}\n{proc.stdout}")
    line = next(line for line in proc.stdout.splitlines() if line.startswith("clock Auto charts=Balanced "))
    if "active=true" not in line:
        raise ValueError(line)
    values = dict(re.findall(r"(\w+)=([\d.]+)", line))
    data = frame_stages(trace)
    if abs(data["frames"] - int(values["draws"])) > 1:
        raise ValueError(f"Trace does not match sample: {line}")
    return dict(data, fps=float(values["FPS"]), work_us=1000 * float(values["work"]),
                skipped=int(values["skipped"]), screen=line.split("screen=")[1].split(" active=")[0])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("--before-trace", type=Path, default=Path("target/perf/trace.csv"))
    parser.add_argument("--after-trace", type=Path, default=Path("target/perf/trace.csv"))
    parser.add_argument("--pairs", type=int, default=12)
    parser.add_argument("--output", type=Path, default=Path("target/chart-review/results.json"))
    args = parser.parse_args()
    if args.pairs < 4 or args.pairs % 2 or args.before.samefile(args.after):
        parser.error("Use two distinct builds and an even number of pairs (at least four)")
    if args.output.resolve() in {p.resolve() for p in (args.before, args.after, args.before_trace, args.after_trace)}:
        parser.error("The output must be separate from the binaries and traces")
    pairs = []
    screen = None
    for i in range(args.pairs + 2):
        order = ["before", "after"] if i % 2 == 0 else ["after", "before"]
        pair = {}
        for key in order:
            result = sample(getattr(args, key), getattr(args, key + "_trace"))
            if screen is not None and result["screen"] != screen:
                raise RuntimeError("Display refresh interval changed during measurement")
            screen = result["screen"]
            pair[key] = result
        if i >= 2:
            pairs.append(pair)
            print(f"{len(pairs)}/{args.pairs}: {pair['before']['work_us']:.0f} -> "
                  f"{pair['after']['work_us']:.0f} us", flush=True)

    stats = summary([{k: {"work": row["work_us"]} for k, row in pair.items()} for pair in pairs])["work"]
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps({"summary": stats, "pairs": pairs}, indent=2), encoding="utf-8")
    print(stats)


if __name__ == "__main__":
    main()
