import io
import unittest
from contextlib import redirect_stdout
from unittest.mock import patch

import native_find_history as history


class HistoryTests(unittest.TestCase):
    def test_reject_bad_samples_and_stale_medians(self):
        for values in ([], [0], [float("nan")], [float("inf")], [1, 3, 4]):
            with self.subTest(values=values), self.assertRaises(ValueError):
                history.samples({"samples": [{"wall_s": v} for v in values],
                                 "median": {"wall_s": 1}})

    def test_require_distinct_comparable_runs(self):
        first = (1, "a", {}, {})
        for second in [first, (2, "b", {}, {})]:
            with patch.object(history, "trial", side_effect=[first, second]):
                with self.assertRaises(ValueError):
                    history.render(["first", "second"])

    def test_overlap_and_ties_are_losses(self):
        keys = [("cold", "tree", str(i), 1, "kujo find") for i in range(4)]
        gaps = dict(zip(keys, [(0, 1), (1, 1), (2, 1), (-1, 1)]))
        ranges = dict(zip(keys, [(1, 3, 1, 3), (2, 4, 1, 3),
                                 (3, 5, 1, 2), (1, 3, 2, 4)]))
        out = io.StringIO()
        with patch.object(history, "trial", return_value=(42, "a", gaps, ranges)):
            with redirect_stdout(out):
                history.render(["test"])
        self.assertIn("| 42 | 1 | 0 | 1 | 3 | 1 |", out.getvalue())
        self.assertEqual(out.getvalue().count("| cold |"), 3)


if __name__ == "__main__":
    unittest.main()
