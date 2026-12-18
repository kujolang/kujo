import io
import unittest
from contextlib import redirect_stdout
from unittest.mock import patch

import native_find_paired as paired


class PairedTests(unittest.TestCase):
    def test_strict_gains_losses_and_direct_improvement(self):
        # Control ties, candidate ties, both tie, both win, both lose.
        rows = [(-1, -1), (0, 1), (0, 0), (-2, -1), (1, -1)]
        self.assertEqual(paired.summarize(rows), [5, 2, 2, 1, 1, 2, 3])

    def test_reject_incomparable_or_repeated_runs(self):
        first = (1, "oracle", {}, {})
        for second in [first, (2, "changed", {}, {}), (2, "oracle", {"new": []}, {})]:
            with patch.object(paired, "trial", side_effect=[first, second]):
                with self.assertRaises(ValueError):
                    paired.render("old", "new")

    def test_revisit_only_previous_losses_without_rounding(self):
        keys = [("Synthetic cold", "tree", q, 8, "kujo find") for q in ("a", "b", "c")]
        old = dict(zip(keys, [(0, 1), (1, 1), (-1, 1)]))
        new = dict(zip(keys, [(-1e-12, -1), (1, 2), (1, 2)]))
        ranges = dict.fromkeys(keys, (3, 4, 1, 2))
        ranges[keys[0]] = (1, 2, 1, 2)
        out = io.StringIO()
        with patch.object(paired, "trial", side_effect=[(1, "a", old, {}), (2, "a", new, ranges)]):
            with redirect_stdout(out):
                paired.render("old", "new")
        self.assertIn("| win | no |", out.getvalue())
        self.assertIn("| loss | yes |", out.getvalue())
        self.assertNotIn("| tree | c |", out.getvalue())


if __name__ == "__main__":
    unittest.main()
