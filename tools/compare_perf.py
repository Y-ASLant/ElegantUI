"""Interleave two already-built tests/performance.rs binaries on an idle desktop."""
import argparse
import json
import math
from pathlib import Path
import random
import re
from statistics import median
import subprocess


def run(binary, short):
    result = subprocess.run(
        [str(binary.resolve()), "--ignored", "--nocapture", "--test-threads=1",
         *(["--exact", "grid_and_chart"] if short else [])],
        check=True, text=True, encoding="utf-8", stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
    )
    measurements = {}
    for name, us in re.findall(r"((?:grid|plot)/[\w/+-]+) median (\d+) us", result.stdout):
        measurements[name] = int(us)
    units = {"ns": 0.001, "µs": 1, "μs": 1, "us": 1, "ms": 1000, "s": 1_000_000}
    for n, b, bu, d, du in re.findall(
        r"GRID (\d+) x \d+ logical cells / build ([\d.]+)(\S+) / draw\+jump ([\d.]+)(\S+)", result.stdout
    ):
        measurements[f"grid/{n}/build"] = float(b) * units[bu]
        measurements[f"grid/{n}/draw+jump"] = float(d) * units[du]
    if len(measurements) != (4 if short else 8) or min(measurements.values()) <= 0:
        raise ValueError(f"Missing or zero timings in {binary}\n{result.stdout}")
    return measurements


def summary(pairs):
    rng = random.Random(42)
    stats = {}
    for metric in pairs[0]["before"]:
        before = [pair["before"][metric] for pair in pairs]
        after = [pair["after"][metric] for pair in pairs]
        delta = [math.log(b / a) for a, b in zip(before, after)]
        # Resample pairs, preserving the same number of AB and BA trials.
        half = len(pairs) // 2
        draws = sorted(median(rng.choices(delta[::2], k=half) + rng.choices(delta[1::2], k=half))
                       for _ in range(5000))
        stats[metric] = {
            "before_us": median(before), "after_us": median(after),
            "paired_pct": 100 * math.expm1(median(delta)),
            "ci95_pct": [100 * math.expm1(draws[i]) for i in (125, 4874)],
            "slower_pairs": sum(value > 0 for value in delta),
        }
    return stats


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("--pairs", type=int, default=24)
    parser.add_argument("--short", action="store_true", help="repeat sorting, filtering and plotting only")
    parser.add_argument("--output", type=Path, default=Path("target/paired-performance.json"))
    args = parser.parse_args()
    if args.pairs < 4 or args.pairs % 2:
        parser.error("--pairs must be even and at least 4")
    if args.before.samefile(args.after):
        parser.error("Select two separate builds")
    pairs = []
    for i in range(args.pairs + 2):
        order = ["before", "after"] if i % 2 == 0 else ["after", "before"]
        pair = {name: run(getattr(args, name), args.short) for name in order}
        if i >= 2:
            pairs.append(pair)
            print(f"{len(pairs)}/{args.pairs}", flush=True)
    stats = summary(pairs)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    if args.output.resolve() in {args.before.resolve(), args.after.resolve()}:
        parser.error("The report must not overwrite either executable")
    args.output.write_text(json.dumps({"summary": stats, "pairs_us": pairs}, indent=2), encoding="utf-8")
    for key, value in stats.items():
        lo, hi = value["ci95_pct"]
        print(f"{key:25} {value['before_us']:9.1f} -> {value['after_us']:9.1f} us   "
              f"{value['paired_pct']:+.1f}% [{lo:+.1f}, {hi:+.1f}]   {value['slower_pairs']}/{args.pairs}")


if __name__ == "__main__":
    main()
