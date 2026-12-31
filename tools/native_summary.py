"""Verify the Windows native soak log against its counters and summarize closed windows."""
import argparse
import csv
import json
import math
from pathlib import Path
import re
from statistics import median

COUNTERS = ("rss_bytes", "private_bytes", "handles", "threads",
            "gpu_dedicated_bytes", "gpu_shared_bytes", "gpu_committed_bytes")


def number(value):
    n = float(value)
    if not math.isfinite(n) or n < 0:
        raise ValueError(f"invalid counter {value!r}")
    return n


def trend(samples):
    """Five consecutive medians after warm-up, with absent GPU counters explicit."""
    values = [number(v) for v in samples if v]
    stats = {"samples": len(values), "missing": len(samples) - len(values),
             "peak": max(values, default=None), "review": None}
    if len(values) < 10 or stats["missing"]:
        return stats
    warmed = values[len(values) // 10:]
    n = len(warmed)
    blocks = [median(warmed[n * i // 5:n * (i + 1) // 5]) for i in range(5)]
    first, last = blocks[0], blocks[-1]
    rises = sum(a < b for a, b in zip(blocks, blocks[1:]))
    stats.update(block_medians=blocks, change_pct=round(100 * (last - first) / first, 3)
                 if first else None, review=last > 1.05 * first and rises >= 3)
    return stats


def summarize(directory, seconds, cycles):
    log = (directory / "progress.log").read_text(encoding="utf-8-sig").splitlines()
    final = re.fullmatch(r"SOAK native cycles=(\d+) elapsed_s=([\d.]+) "
                         "retained=0 callbacks_after_close=0 tasks=0", log[-1] if log else "")
    if not final or int(final[1]) != cycles or number(final[2]) < seconds - 0.1:
        raise ValueError("missing or incomplete native soak result")
    with (directory / "samples.csv").open(encoding="utf-8-sig", newline="") as f:
        rows = list(csv.DictReader(f))
    events = [line.split() for line in log if line.startswith("SAMPLE ")]
    if (len(events) != len(rows) or any(len(e) != 5 for e in events)
            or len({event[1] for event in events}) != 1):
        raise ValueError("missing samples or process changed")
    closed = []
    prev_cpu = prev_time = 0
    ticks = None
    for row, event in zip(rows, events):
        phase = row["phase"]
        seq = [row[k] for k in ("cycle", "phase", "readings")]
        cpu, elapsed = number(row["cpu_seconds"]), number(row["seconds"])
        if (seq != event[2:] or int(seq[0]) != len(closed) + 1 or phase not in ("active", "closed")
                or elapsed <= prev_time or cpu < prev_cpu):
            raise ValueError(f"inconsistent sample {event}")
        prev_cpu, prev_time = cpu, elapsed
        for counter in COUNTERS:
            if row[counter] or not counter.startswith("gpu_"):
                number(row[counter])
        readings = int(row["readings"])
        if readings < (ticks or 0):
            raise ValueError("live readings went backwards")
        if phase == "closed":
            if ticks is None or readings == 0:
                raise ValueError("no live readings before close")
            closed.append(row)
            ticks = None
        else:
            ticks = readings
    if ticks is not None or len(closed) != cycles:
        raise ValueError("missing close samples")
    counters = {k: trend([row[k] for row in closed]) for k in COUNTERS}
    return {
        "device": next((line[7:] for line in log if line.startswith("DEVICE ")), None),
        "cycles": cycles, "elapsed_s": float(final[2]), "samples": len(rows),
        "readings": sum(int(row["readings"]) for row in closed),
        "cpu_one_core_pct": round(100 * prev_cpu / prev_time, 3),
        "peak": {k: max((number(r[k]) for r in rows if r[k]), default=None) for k in COUNTERS},
        "closed": counters,
        "review": [k for k, v in counters.items() if v["review"]],
        "unrated": [k for k, v in counters.items() if v["review"] is None],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--seconds", type=int, default=7200)
    parser.add_argument("--cycles", type=int, default=200)
    args = parser.parse_args()
    if args.cycles < 1 or args.seconds < 2 * args.cycles:
        parser.error("use at least one window and two seconds per window")
    result = summarize(args.directory, args.seconds, args.cycles)
    path = args.directory / "summary.json"
    path.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Verified {args.cycles} native windows. Summary in {path}")
    if result["unrated"]:
        print("Insufficient samples for trend:", ", ".join(result["unrated"]))
    if result["review"]:
        raise SystemExit("Re-run and investigate sustained growth: " + ", ".join(result["review"]))


if __name__ == "__main__":
    main()
