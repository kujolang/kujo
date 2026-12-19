import unittest

from native_find_page_report import cached_ranges


class RangeTests(unittest.TestCase):
    def test_merge_only_adjacent_pages(self):
        offsets = [4096, 0, 16384, 4096, 20480, 28672]
        self.assertEqual(cached_ranges(offsets, 4096), [(0, 2), (16384, 2), (28672, 1)])

    def test_native_page_size_and_empty_sample(self):
        self.assertEqual(cached_ranges([], 65536), [])
        self.assertEqual(cached_ranges([0, 65536], 65536), [(0, 2)])

    def test_invalid_offsets(self):
        for offsets, size in [([1], 4096), ([-4096], 4096), ([0], 0)]:
            with self.subTest(offsets=offsets, size=size), self.assertRaises(ValueError):
                cached_ranges(offsets, size)


if __name__ == "__main__":
    unittest.main()
