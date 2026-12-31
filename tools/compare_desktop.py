"""Alternate two native desktop probes. On Windows, install psutil for resource sampling."""
import argparse
import csv
import json
import math
from pathlib import Path
from statistics import median
import subprocess
import time

from compare_perf import summary
from compare_frames import display_outputs, frame_stages


def sample(exe, path, seconds=None):
    import psutil

    resources = []
    displays = display_outputs()
    with path.open("wb") as output:
        start = time.monotonic()
        args = ["--interaction"] if seconds is None else ["--scroll", str(seconds)]
        with subprocess.Popen([str(exe.resolve()), *args], stdout=output,
                              stderr=subprocess.STDOUT) as proc:
            try:
                worker = psutil.Process(proc.pid)
                while proc.poll() is None:
                    if time.monotonic() - start > (seconds or 0) + 90:
                        raise TimeoutError(f"Probe did not finish. See {path}")
                    try:
                        with worker.oneshot():
                            resources.append((round(time.monotonic() - start, 6),
                                              worker.memory_info().rss, worker.num_handles()))
                    except psutil.NoSuchProcess:
                        break
                    time.sleep(0.05)
                if proc.wait(timeout=5):
                    raise RuntimeError(f"Probe failed. See {path}")
            finally:
                if proc.poll() is None:
                    proc.kill()
                # The probe may lose focus or exit before the final handle query.
                # Keep complete samples without counting an interrupted run as a pair.
                with path.with_suffix(".resources.csv").open("w", encoding="utf-8", newline="") as log:
                    writer = csv.writer(log)
                    writer.writerow(("seconds", "rss_bytes", "handles"))
                    writer.writerows(resources)
    memory = [rss for _, rss, _ in resources]
    handles = [count for _, _, count in resources]
    result = parse(path, memory, handles) if seconds is None else parse_scroll(path, memory, handles, seconds)
    if displays != display_outputs():
        raise RuntimeError(f"Desktop outputs changed during {path}")
    result["environment"]["outputs"] = displays
    return result


def parse_scroll(path, memory, handles, seconds):
    trace = path.with_suffix(".csv")
    lines = path.read_text(encoding="utf-8").splitlines()
    runs = [json.loads(s[7:]) for s in lines if s.startswith("SCROLL ")]
    if len(runs) != 1 or not memory or not handles:
        raise ValueError(f"Incomplete native scroll sample: {path}")
    run, = runs
    trace.write_text("".join(s[6:] + "\n" for s in lines if s.startswith("TRACE ")), encoding="utf-8")
    stats = frame_stages(trace)
    if (run["records"] != 20_000 or run["fields"] != 6 or run["idle_scheduled"]
            or run["slots"] != seconds * 60 or not 0 < run["sent"] <= run["slots"]
            or run["events"] != run["sent"] or run["elapsed_us"] < seconds * 1_000_000 - 1000
            or abs(run["elapsed_us"] - (stats["end_us"] - stats["begin_us"])) > 20_000
            or abs(run["draws"] - stats["updates"]) > 1 or not stats["presents"]):
        raise ValueError(f"Unexpected scroll activity: {path}")
    durations = {k: stats[k] for k in ("root_to_done_p50_us", "root_to_done_p95_us", "root_to_done_p99_us")}
    skipped = 100 * (run["slots"] - run["sent"]) / run["slots"]
    return dict(SCROLL=run, environment=run["environment"], durations=durations,
                input_missed_pct=skipped, over_budget_pct=stats["over_budget_pct"],
                complete_frames=stats["frames"], updates_without_draw=stats["updates_without_draw"],
                present_calls=stats["presents"], complete_per_second=stats["frames"] * 1e6 / run["elapsed_us"],
                peak_rss=max(memory), peak_handles=max(handles))


def parse(path, memory, handles):
    result = {"inputs": [], "table_inputs": []}
    for line in path.read_text(encoding="utf-8").splitlines():
        tag, _, value = line.partition(" ")
        if tag == "INPUT":
            result["inputs"].append(json.loads(value))
        elif tag == "TABLE_INPUT":
            result["table_inputs"].append(json.loads(value))
        elif tag in ("START", "IDLE", "TABLE"):
            result[tag] = json.loads(value)
    if (len(result["inputs"]) != 100 or len(result["table_inputs"]) != 100
            or not memory or not handles or not {"START", "IDLE", "TABLE"} <= result.keys()):
        raise ValueError(f"Incomplete native sample: {path}")
    if result["IDLE"]["scheduled"] or result["TABLE"]["records"] != 20_000 or result["TABLE"]["fields"] != 6:
        raise ValueError(f"Unexpected workload or idle frame demand: {path}")
    if (not 0 <= result["START"]["first_present_us"] <= result["START"]["first_flush_us"]
            or any(not 0 <= row["dispatch_us"] <= row["present_us"] <= row["flush_us"]
                   for group in ("inputs", "table_inputs") for row in result[group])):
        raise ValueError(f"Out-of-order presentation timestamps: {path}")
    durations = {k: result["START"][k] for k in ("first_present_us", "first_flush_us")}
    durations["table_us"] = result["TABLE"]["build_to_flush_us"]
    for prefix in ("", "table_"):
        for metric in ("dispatch", "present", "flush"):
            values = sorted(row[metric + "_us"] for row in result[prefix + "inputs"])
            for percentile in (50, 95, 99):
                durations[f"{prefix}{metric}_p{percentile}_us"] = values[math.ceil(len(values) * percentile / 100) - 1]
    return dict(result, environment=result["START"]["environment"], durations=durations,
                peak_rss=max(memory), peak_handles=max(handles))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("--pairs", type=int, default=6)
    parser.add_argument("--scroll-seconds", type=int, help="measure continuous grid navigation instead of discrete actions")
    parser.add_argument("--output", type=Path, required=True, help="new directory for raw results")
    args = parser.parse_args()
    if args.pairs < 4 or args.pairs % 2 or args.before.samefile(args.after):
        parser.error("Use separate builds and an even number of pairs (at least 4)")
    if args.scroll_seconds is not None and not 1 <= args.scroll_seconds <= 300:
        parser.error("Use 1..300 seconds for the scroll workload")
    args.output.mkdir(parents=True, exist_ok=False)
    pairs, environment = [], None
    for i in range(args.pairs + 2):
        pair = {}
        for which in (("before", "after") if i % 2 == 0 else ("after", "before")):
            seconds = args.scroll_seconds
            if i < 2 and seconds:
                seconds = min(4, seconds)
            data = sample(getattr(args, which), args.output / f"{i:02}-{which}.log", seconds)
            actual = data["environment"]
            if environment is None:
                environment = actual
            if environment != actual:
                raise ValueError(f"Graphics environment changed from {environment} to {actual}")
            pair[which] = data
        if i >= 2:
            pairs.append(pair)
        print(f"Pair {i + 1}/{args.pairs + 2} complete", flush=True)
    timings = summary([{k: v["durations"] for k, v in p.items()} for p in pairs])
    peaks = {k: {metric: median(p[k][metric] for p in pairs) for metric in ("peak_rss", "peak_handles")}
             for k in ("before", "after")}
    result = dict(environment=environment, timings=timings, peaks=peaks, pairs=pairs)
    (args.output / "summary.json").write_text(json.dumps(result, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
