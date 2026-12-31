"""Pair two real Gallery builds. No compilation or network traffic during sampling."""
import argparse
import csv
import json
from math import ceil
from pathlib import Path
import re
import shutil
from statistics import mean
import subprocess
import sys

from compare_perf import summary


def display_outputs():
    """Record active desktop outputs separately from the app's renderer."""
    if sys.platform != "win32":
        return None
    import ctypes as ct
    from ctypes import wintypes as wt

    class Device(ct.Structure):
        _fields_ = [("size", wt.DWORD), ("name", wt.WCHAR * 32), ("description", wt.WCHAR * 128),
                    ("flags", wt.DWORD), ("id", wt.WCHAR * 128), ("key", wt.WCHAR * 128)]

    query = ct.windll.user32.EnumDisplayDevicesW
    query.argtypes = [wt.LPCWSTR, wt.DWORD, ct.POINTER(Device), wt.DWORD]
    query.restype = wt.BOOL
    outputs = []
    index = 0
    device = Device(size=ct.sizeof(Device))
    while query(None, index, ct.byref(device), 0):
        if device.flags & 1:  # DISPLAY_DEVICE_ATTACHED_TO_DESKTOP
            outputs.append({"name": device.name, "adapter": device.description,
                            "primary": bool(device.flags & 4)})
        index += 1
    if not outputs:
        raise RuntimeError("No active Windows desktop output")
    return outputs


def frame_stages(path):
    # Each begin/end encloses a steady-state sample. A build without the
    # chart-only switch runs the full suite, where clock/Balanced is case 7.
    samples, intervals = [], []
    current = None
    previous = -1
    events = {}
    for stamp, name in csv.reader(path.read_text(encoding="utf-8").splitlines()):
        stamp = int(stamp)
        if stamp < previous:
            raise ValueError(f"{path}: non-monotone timestamp")
        previous = stamp
        if name == "begin":
            if current is not None:
                raise ValueError(f"{path}: overlapping samples")
            current = []
            begin, callbacks = stamp, []
            updates = presents = 0
            samples.append(current)
            events = {}
        elif name == "end":
            if current is None or stamp <= begin:
                raise ValueError(f"{path}: invalid interval")
            intervals.append((begin, stamp, callbacks, updates, presents))
            current = None
        elif current is not None:
            if name == "tick":
                callbacks.append(stamp)
            if name == "present":
                presents += 1
            if name == "root":
                events = {}
            events[name] = stamp
            if name == "done" and "root" in events:
                updates += 1
                if "draw" in events:
                    current.append(events)
                events = {}
    if current is not None or len(samples) not in (1, 9):
        raise ValueError(f"{path}: expected a chart-only or complete Gallery trace")
    index = 0 if len(samples) == 1 else 6
    frames = samples[index]
    begin, end, callbacks, updates, presents = intervals[index]
    if not frames:
        raise ValueError(f"{path}: no completed chart frames")
    result = {"frames": len(frames), "updates": updates, "presents": presents,
              "updates_without_draw": updates - len(frames), "begin_us": begin, "end_us": end,
              "callbacks_hz": len(callbacks) * 1_000_000 / (end - begin)}
    gaps = sorted(b - a for a, b in zip(callbacks, callbacks[1:]))
    if gaps:
        result["callback_gap_p95_us"] = gaps[ceil(len(gaps) * 0.95) - 1]
    # Nearest-rank percentiles of application work, not physical scan-out.
    elapsed = sorted(frame["done"] - frame["root"] for frame in frames)
    result["over_budget_pct"] = sum(d * 60 > 1_000_000 for d in elapsed) * 100 / len(elapsed)
    for percentile in (50, 95, 99):
        result[f"root_to_done_p{percentile}_us"] = elapsed[ceil(len(elapsed) * percentile / 100) - 1]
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


def sample(binary, trace, seconds=None, archive=None):
    last = trace.stat().st_mtime_ns if trace.exists() else None
    outputs = display_outputs()
    cmd = [str(binary.resolve()), "--check-frames", "--chart-only"]
    if seconds is not None:
        cmd.append(f"--chart-seconds={seconds}")
    proc = subprocess.run(cmd,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                          encoding="utf-8", errors="replace", timeout=(seconds or 0) + 90)
    if archive is not None:
        archive.with_suffix(".log").write_text(proc.stdout, encoding="utf-8")
    slow = "Frame check failed: balanced chart did not sustain" in proc.stdout
    if (proc.returncode and not slow) or not trace.exists() or trace.stat().st_mtime_ns == last:
        raise RuntimeError(f"No fresh trace for {binary} at {trace}\n{proc.stdout}")
    if archive is not None:
        shutil.copyfile(trace, archive.with_suffix(".csv"))
    if outputs != display_outputs():
        raise RuntimeError("Desktop outputs changed during the frame sample")
    return dict(measurements(trace, proc.stdout, seconds), outputs=outputs)


def measurements(trace, output, seconds):
    line = next((line for line in output.splitlines() if line.startswith("clock Auto charts=Balanced ")), "")
    if "active=true" not in line:
        raise ValueError(line)
    values = dict(re.findall(r"(\w+)=([\d.]+)", line))
    data = frame_stages(trace)
    if (abs(data["frames"] - int(values["draws"])) > 1
            or abs((data["end_us"] - data["begin_us"]) / 1000 - float(values["elapsed"])) > 20
            or (seconds is not None and float(values["elapsed"]) < seconds * 1000 - 1)):
        raise ValueError(f"Trace does not match sample: {line}")
    skipped = int(values["skipped"])
    missed = 100 * skipped / max(1, int(values["ticks"]) + skipped)
    return dict(data, fps=float(values["FPS"]), work_us=1000 * float(values["work"]),
                skipped=skipped, missed_pct=missed,
                passed="Frame check failed" not in output and missed < 1 and data["root_to_done_p95_us"] * 60 <= 1_000_000,
                screen=line.split("screen=")[1].split(" active=")[0])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("--before-trace", type=Path, default=Path("target/perf/trace.csv"))
    parser.add_argument("--after-trace", type=Path, default=Path("target/perf/trace.csv"))
    parser.add_argument("--pairs", type=int, default=12)
    parser.add_argument("--seconds", type=int, help="chart sample length for builds supporting --chart-seconds")
    parser.add_argument("--raw", type=Path, help="new directory for each run's log and trace")
    parser.add_argument("--output", type=Path, default=Path("target/chart-review/results.json"))
    args = parser.parse_args()
    if args.pairs < 4 or args.pairs % 2 or args.before.samefile(args.after):
        parser.error("Use two distinct builds and an even number of pairs (at least four)")
    if args.seconds is not None and not 1 <= args.seconds <= 300:
        parser.error("Use a sample length between 1 and 300 seconds")
    if args.raw:
        args.raw.mkdir(parents=True, exist_ok=False)
    if args.output.resolve() in {p.resolve() for p in (args.before, args.after, args.before_trace, args.after_trace)}:
        parser.error("The output must be separate from the binaries and traces")
    pairs = []
    screen = None
    for i in range(args.pairs + 2):
        order = ["before", "after"] if i % 2 == 0 else ["after", "before"]
        pair = {}
        for key in order:
            result = sample(getattr(args, key), getattr(args, key + "_trace"), args.seconds,
                            args.raw / f"{i:02}-{key}" if args.raw else None)
            environment = result["screen"], result["outputs"]
            if screen is not None and environment != screen:
                raise RuntimeError("Display or refresh interval changed during measurement")
            screen = environment
            pair[key] = result
        if i >= 2:
            pairs.append(pair)
            print(f"{len(pairs)}/{args.pairs}: {pair['before']['work_us']:.0f} -> "
                  f"{pair['after']['work_us']:.0f} us", flush=True)

    stats = summary([{k: {"work": row["work_us"]} for k, row in pair.items()} for pair in pairs])["work"]
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps({"summary": stats, "pairs": pairs}, indent=2), encoding="utf-8")
    print(stats)
    if any(not result["passed"] for pair in pairs for result in pair.values()):
        raise SystemExit("Frame budget or scheduling target missed. See the retained paired results.")


if __name__ == "__main__":
    main()
