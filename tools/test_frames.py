"""Exercise frame accounting with deterministic CPU and presentation records."""
import csv
import tempfile
import unittest
from pathlib import Path
from unittest.mock import MagicMock, patch

from compare_frames import frame_stages, measurements
from compare_desktop import parse, parse_scroll, sample
from measure_charts import presentations


class FrameTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.trace = Path(temp.name) / "trace.csv"
        self.events = ("1000,begin\n1500,tick\n1550,root\n1800,draw\n2000,present\n2300,done\n"
                       "21000,tick\n21200,root\n21800,draw\n22200,present\n40500,done\n51000,end\n")
        self.trace.write_text(self.events, encoding="utf-8")
        self.output = ("clock Auto charts=Balanced screen=Some(6.9ms) active=true FPS=40.0 "
                       "work=10.025ms missed=33.33% ticks=2 draws=2 skipped=1 elapsed=50.00ms")

    def test_percentiles_and_callbacks_measure_different_intervals(self):
        result = measurements(self.trace, self.output, None)
        self.assertFalse(result["passed"])
        self.assertEqual(result["callbacks_hz"], 40)
        self.assertEqual(result["callback_gap_p95_us"], 19500)
        self.assertEqual(result["over_budget_pct"], 50)
        self.assertEqual(result["root_to_done_p50_us"], 750)
        self.assertEqual(result["root_to_done_p99_us"], 19300)
        self.assertAlmostEqual(result["missed_pct"], 100 / 3)

    def test_incomplete_or_inactive_frames_are_invalid(self):
        with self.assertRaises(ValueError):
            measurements(self.trace, self.output.replace("active=true", "active=false"), None)
        with self.assertRaises(ValueError):
            measurements(self.trace, self.output, 1)
        for invalid in (self.events.split("51000")[0], self.events.replace("21000", "900"),
                        self.events.replace("21000,tick", "21000,begin")):
            self.trace.write_text(invalid, encoding="utf-8")
            with self.assertRaises(ValueError):
                frame_stages(self.trace)

    def test_observed_ids_do_not_imply_valid_refresh_timestamps(self):
        counters = self.trace.with_name("presentations.csv")
        counters.write_text(
            "us,submitted,presented,refresh,sync_refresh,sync_qpc,submit_error,stats_error\n"
            "100,1,,,,,0,-1\n2200,2,1,0,0,0,0,0\n22500,3,2,0,0,0,0,0\n"
            "52000,4,3,100,99,1200000,0,0\n", encoding="utf-8")
        stats = presentations(counters, frame_stages(self.trace))
        self.assertEqual(stats, dict(queries=2, submitted_ids=2, observed_ids=1,
                                     nonzero_timing_samples=0, errors=0))

    def test_scroll_keeps_updates_and_repeated_presents_separate(self):
        log = self.trace.with_name("scroll.log")
        log.write_text(
            'SCROLL {"records":20000,"fields":6,"slots":60,"sent":60,"events":60,"draws":2,'
            '"idle_scheduled":0,"elapsed_us":1000000,"environment":{}}\n'
            "TRACE 0,begin\nTRACE 45,root\nTRACE 150,done\n"
            "TRACE 350,root\nTRACE 401,draw\nTRACE 500,present\nTRACE 510,done\n"
            "TRACE 720,draw\nTRACE 725,present\nTRACE 1000000,end\n", encoding="utf-8")
        result = parse_scroll(log, [1], [1], 1)
        self.assertEqual(result["complete_frames"], 1)
        self.assertEqual(result["updates_without_draw"], 1)
        self.assertEqual(result["present_calls"], 2)
        with self.assertRaises(ValueError):
            parse_scroll(log, [1], [1], 2)

    def test_missing_table_action_cannot_pass_discrete_measurements(self):
        log = self.trace.with_name("input.log")
        start = ('START {"first_present_us":1,"first_flush_us":2,"environment":{}}\n'
                 'IDLE {"scheduled":0,"draws":1}\n'
                 'TABLE {"records":20000,"fields":6,"build_to_flush_us":3}\n')
        action = 'INPUT {"dispatch_us":5,"present_us":6,"flush_us":7}\n'
        sample = start + action * 100 + ("TABLE_" + action) * 99
        log.write_text(sample, encoding="utf-8")
        with self.assertRaises(ValueError):
            parse(log, [1], [1])
        log.write_text(sample + "TABLE_" + action, encoding="utf-8")
        self.assertEqual(parse(log, [1], [1])["durations"]["table_flush_p95_us"], 7)
        log.write_text(sample + "TABLE_" + action.replace('"present_us":6', '"present_us":4'), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "Out-of-order"):
            parse(log, [1], [1])

    def test_interrupted_probe_keeps_only_complete_resource_readings(self):
        log = self.trace.with_name("interrupted.log")
        proc, psutil = MagicMock(), MagicMock()
        psutil.NoSuchProcess = ProcessLookupError
        worker = psutil.Process.return_value
        worker.memory_info.return_value.rss = 1024
        worker.num_handles.side_effect = [8, ProcessLookupError()]
        proc.poll.side_effect = [None, None, 1]
        proc.wait.return_value = 1
        with (patch.dict("sys.modules", psutil=psutil),
              patch("compare_desktop.display_outputs", return_value=[]),
              patch("compare_desktop.subprocess.Popen") as child,
              patch("compare_desktop.time.sleep")):
            child.return_value.__enter__.return_value = proc
            with self.assertRaisesRegex(RuntimeError, "Probe failed"):
                sample(self.trace, log)
        with log.with_suffix(".resources.csv").open(encoding="utf-8", newline="") as f:
            row, = csv.DictReader(f)
        self.assertGreaterEqual(float(row["seconds"]), 0)
        self.assertEqual((row["rss_bytes"], row["handles"]), ("1024", "8"))
        self.assertFalse(log.with_name("summary.json").exists())


if __name__ == "__main__":
    unittest.main()
