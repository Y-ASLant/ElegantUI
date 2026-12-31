"""Check that partial or inconsistent counter logs cannot pass the soak."""
import csv
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from native_summary import COUNTERS, summarize, trend


class NativeTests(unittest.TestCase):
    def test_growth_requires_sustained_trend_after_warmup(self):
        self.assertTrue(trend([str(i + 100) for i in range(200)])["review"])
        self.assertFalse(trend(["1"] * 20 + ["2"] * 180)["review"])
        self.assertFalse(trend(["1"] * 160 + ["2"] * 40)["review"])
        self.assertIsNone(trend([""] + ["1"] * 199)["review"])
        self.assertIsNone(trend(["1"] * 3)["review"])

    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.log = self.root / "progress.log"
        self.lines = [
            "NATIVE Size { 784px × 501px }", "DEVICE desktop software=false",
            "SAMPLE 456 1 active 0", "SAMPLE 456 1 closed 13",
            "SOAK native cycles=1 elapsed_s=2.02 retained=0 callbacks_after_close=0 tasks=0",
        ]
        self.write(self.lines)
        with (self.root / "samples.csv").open("w", newline="", encoding="utf-8") as f:
            writer = csv.writer(f)
            writer.writerow(["cycle", "phase", "readings", "seconds", "cpu_seconds", *COUNTERS])
            writer.writerow([1, "active", 0, 0.25, 0.1, 200, 180, 20, 7, "", "", ""])
            writer.writerow([1, "closed", 13, 1.85, 0.2, 105, 70, 11, 3, "", "", ""])

    def write(self, lines):
        self.log.write_text("\n".join(lines), encoding="utf-8")

    def test_peak_is_distinct_from_closed_samples(self):
        result = summarize(self.root, 2, 1)
        self.assertEqual(result["peak"]["rss_bytes"], 200)
        self.assertEqual(result["closed"]["rss_bytes"]["peak"], 105)
        self.assertEqual(result["readings"], 13)
        self.assertIsNone(result["peak"]["gpu_committed_bytes"])

    def test_incomplete_workload_and_timer(self):
        for seconds, cycles in [(4, 1), (2, 2)]:
            with self.assertRaises(ValueError):
                summarize(self.root, seconds, cycles)
        self.write(self.lines[:-1])
        with self.assertRaises(ValueError):
            summarize(self.root, 2, 1)

    def test_events_are_correlated_to_ledger(self):
        for changed in ["SAMPLE 999 1 closed 13", "SAMPLE 456 1 closed 0", "SAMPLE 456", ""]:
            self.write([*self.lines[:3], changed, self.lines[4]])
            with self.assertRaises(ValueError):
                summarize(self.root, 2, 1)


if __name__ == "__main__":
    unittest.main()
