import unittest

from native_find_loss_profile import compare
from test_native_find_scheduling import arm


class LossProfileTests(unittest.TestCase):
    def setUp(self):
        self.left = arm([(10, 1, 1), (12, 6, 5), (15, 2, 1)], 12)
        self.right = arm([(10, 2, 2), (11, 2, 2), (16, 2, 2)], 11)

    def test_independent_medians_and_strict_round_wins(self):
        self.assertEqual(compare(self.left, self.right, 1, "all"), (1, -1, 1, "1/3"))

    def test_omit_residual_for_concurrent_processes(self):
        for threads, workload in [(8, "all"), (1, "sorted")]:
            self.assertIsNone(compare(self.left, self.right, threads, workload)[2])

    def test_no_silent_truncation(self):
        with self.assertRaises(ValueError):
            compare(self.left, arm([(9, 1, 2)], 9), 1, "all")


if __name__ == "__main__":
    unittest.main()
