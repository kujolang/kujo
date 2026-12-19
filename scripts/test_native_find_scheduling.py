import unittest

from native_find_scheduling import serial_times


def arm(samples, median):
    return {"median": {"wall_s": median}, "samples": [
        {"wall_s": wall, "cpu_user_s": user, "cpu_sys_s": system}
        for wall, user, system in samples
    ]}


class SerialTimingTests(unittest.TestCase):
    def test_residual_is_computed_before_median(self):
        data = arm([(10, 1, 1), (12, 6, 5), (15, 2, 1)], 12)
        self.assertEqual(serial_times(data), (12, 3, 1, 8, 12))

    def test_rejects_bad_samples(self):
        for data in [arm([], 0), arm([(3, 1, 1)], 4), arm([(3, -1, 1)], 3),
                     arm([(3, 1, float("inf"))], 3), arm([(0, 0, 0)], 0)]:
            with self.subTest(arm=data), self.assertRaises(ValueError):
                serial_times(data)


if __name__ == "__main__":
    unittest.main()
