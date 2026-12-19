"""Regression checks for the Linux qualification schedule."""

import random
import unittest

from native_search_scores import summarize
from native_search_verify import trial_orders


class TimingTests(unittest.TestCase):
    def test_each_position_is_balanced_after_warmups(self):
        for seed in range(12):
            for size in range(1, 9):
                tools = list(range(size))
                orders = list(trial_orders(tools, 2, 11, random.Random(seed), True))
                self.assertEqual(len(orders), 13)
                for order in orders:
                    self.assertCountEqual(order, tools)
                for slot in zip(*orders[2:]):
                    counts = [slot.count(tool) for tool in tools]
                    self.assertLessEqual(max(counts) - min(counts), 1)

    def test_legacy_shuffle_is_unchanged(self):
        tools = list(range(7))
        orders = list(trial_orders(tools, 2, 11, random.Random(16), False))
        rng = random.Random(16)
        for order in orders:
            rng.shuffle(tools)
            self.assertEqual(order, tools)

    def test_paired_report_surfaces_builtin_regression_and_checks_raw_samples(self):
        times = dict(before_kujo_grep=100, kujo_grep=143, before_kujo_rg=80, kujo_rg=60, bgrep=90)
        report = {
            "metadata": dict(kujo_commit="test", candidate_profile="test", tool_environment={}, bgrep={}),
            "warmups": 2, "repetitions": 11,
            "scenarios": [
                {
                    "name": f"case-{i}", "deviations": {},
                    "samples": {k: [{"wall_ns": v}] * 11 for k, v in times.items()},
                    "summary": {k: {"median_wall_ns": v} for k, v in times.items()},
                }
                for i in range(26)
            ],
        }
        result = summarize([report] * 3)
        self.assertIn("| case-0 | -43.00% | 25.00% |", result)
        self.assertIn("| **Overall** | -43.00% | 25.00% |", result)
        report["scenarios"][0]["summary"]["kujo_grep"]["median_wall_ns"] = 99
        with self.assertRaisesRegex(ValueError, "incorrect median for case-0/kujo_grep"):
            summarize([report] * 3)

    def test_mixed_protocols_are_rejected(self):
        with self.assertRaisesRegex(ValueError, "mixed benchmark protocols"):
            summarize([{"stdout_sink": sink} for sink in ("fresh", "shared", "fresh")])


if __name__ == "__main__":
    unittest.main()
