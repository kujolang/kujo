import unittest
from site_snapshot import aggregate


class Authoring(unittest.TestCase):
    def attempt(self, passed, **kw):
        row = dict(
            model="gpt-5.6-sol",
            trial="1",
            settings="low-bilingual-v1",
            success=passed,
            input_tokens=110,
            cached_input_tokens=90,
            output_tokens=20,
            reasoning_output_tokens=5,
        )
        return ({**row, **kw}, None)

    def test_includes_first_and_retry_without_double_counting_subsets(self):
        data = aggregate([self.attempt(False), self.attempt(True)])
        self.assertEqual(data["agent_total"], 260)
        self.assertEqual(data["agent_text"], 30)
        self.assertEqual(data["agent_output"], 40)
        self.assertEqual(data["retry_output"], 20)
        self.assertEqual(data["retry_tokens"], 130)
        self.assertEqual((data["first"], data["passed"]), (0, 1))

    def test_failure_stays_in_denominator(self):
        data = aggregate([self.attempt(False)] * 3)
        self.assertEqual(
            (data["agent_total"], data["passed"], data["retries"]), (390, 0, 2)
        )

    def test_rejects_incomplete_or_invalid_usage(self):
        for attempts in [
            [self.attempt(False)],
            [self.attempt(True)] * 2,
            [self.attempt(True, reasoning_output_tokens=21)],
            [self.attempt(True, cached_input_tokens=111)],
            [self.attempt(True, model="other")],
        ]:
            with self.assertRaises(ValueError):
                aggregate(attempts)
