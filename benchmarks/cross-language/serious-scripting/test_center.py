import unittest
from unittest.mock import patch
import run
from center_load import fixture
from center_dev import expected, fixtures, policy, prompt
from center_export import load_summary
from six_prompts import LANG


class Center(unittest.TestCase):
    def test_policy(self):
        events = [
            dict(id="a", team="ops", cost=2),
            dict(id="a", team="ai", cost=11),
            dict(id="b", team="ai", cost=5),
        ]
        self.assertEqual(expected(events, policy(0)), {"ai": 16})
        self.assertEqual(expected(events, policy(1)), {"ai": 5})
        self.assertEqual(expected(events, policy(2)), {})
        self.assertEqual(
            expected(events, dict(policy(2), overrides={"ai": 0})), {"ai": 5}
        )
        self.assertEqual([len(list(fixtures(i))) for i in range(3)], [5, 10, 30])
        for n in range(3):
            self.assertEqual(
                len(
                    {
                        prompt(lng, n, "prior").replace(
                            "standalone " + lang + " ", "standalone LANG "
                        )
                        for lng, lang in LANG.items()
                    }
                ),
                1,
            )

    def test_sizes(self):
        import json

        for name, count in [("sort", 128), ("pairs", 64), ("dot", 8), ("dispatch", 16)]:
            raw, want = fixture(name, 10)
            data = json.loads(raw)
            self.assertEqual(len(data["rows"] if name == "dot" else data), 10 * count)
            self.assertEqual((raw, want), fixture(name, 10))
        raw, want = fixture("digest", 10)
        self.assertEqual(len(raw), 81920)
        self.assertEqual(run.digest(raw), want)

    @patch("center_export.CONCURRENT", ["digest"])
    @patch("center_export.WIDTHS", [2])
    def test_rotation_and_throughput(self):
        raw, _ = fixture("digest", 100)
        rows = [
            dict(
                task="digest",
                level=2,
                language=lang,
                position=(i + j) % 6,
                round=i - 1,
                batch_ms=8000 / (1 + i),
                jobs_s=1 + i,
                input_bytes=len(raw),
                input_sha256=run.digest(raw),
            )
            for j, lang in enumerate(LANG)
            for i in range(6)
        ]
        self.assertEqual(load_summary(rows, True)[0]["jobs_s"], 4)
        for bad in [
            rows[1:],
            rows + rows[:1],
            [dict(rows[0], input_sha256="bad")] + rows[1:],
            [dict(rows[0], jobs_s=2)] + rows[1:],
        ]:
            with self.assertRaises(ValueError):
                load_summary(bad, True)


class RevisionTests(unittest.TestCase):
    def test_only_api_signature_changes(self):
        from center_dev import project_reference
        from six_prompts import shared_reference

        signature = " config_flag(d,key) returns a Boolean, false if missing, and requires a Boolean when present."
        self.assertEqual(project_reference().count(signature), 1)
        self.assertEqual(
            project_reference().replace(signature, ""),
            shared_reference(True).split("\n", 1)[1],
        )

    def test_pair_control_warmups_and_alternation(self):
        from center_pairs import summarize, SIZES

        rows = []
        for n in SIZES:
            digest = run.digest(fixture("pairs", n)[0])
            for cycle in range(-2, 10):
                for j, mode in enumerate(["before", "after"]):
                    rows.append(
                        dict(
                            level=n,
                            mode=mode,
                            round=cycle,
                            position=(cycle + j) % 2,
                            input_sha256=digest,
                            wall_ms=999 if cycle < 0 else cycle + 1 + j,
                        )
                    )
        self.assertEqual(summarize(rows)[-1], dict(level=1000, before=5.5, after=6.5))
        for bad in [
            rows[:-1],
            rows + [rows[0]],
            [dict(rows[0], position=1)] + rows[1:],
        ]:
            with self.assertRaises((KeyError, ValueError)):
                summarize(bad)
