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

    def test_guidance_shared_across_languages(self):
        from center_dev import project_reference

        text = project_reference(True)
        self.assertTrue(text.startswith(project_reference()))
        for lang in LANG:
            self.assertIn(text, prompt(lang, 2, "existing", True))
            self.assertNotIn(text, prompt(lang, 2, "existing"))

    def test_reference_migrations_and_pair_variants(self):
        import json
        import os
        import sys

        if sys.platform != "darwin" or not os.environ.get("CHECK_PAIRS"):
            self.skipTest("requires the release CLI and macOS sandbox")
        from center_dev import grade, CMDS
        from six_grade import execute
        from pathlib import Path
        from tempfile import TemporaryDirectory

        self.assertEqual(
            Path(CMDS["kujo"][0]).resolve(), Path(os.environ["CHECK_PAIRS"]).resolve()
        )
        example = (run.HERE / "variants/incident.kujo").read_text()
        for stage in range(3):
            self.assertEqual(
                grade(
                    "kujo",
                    stage,
                    example + "---POLICY---\n" + json.dumps(policy(stage)),
                ),
                "",
            )
        with TemporaryDirectory() as tmp:
            work = Path(tmp).resolve()
            script = work / "pairs.kujo"
            for src in ["tasks/pairs.kujo", "variants/pairs-local.kujo"]:
                script.write_bytes((run.HERE / src).read_bytes())
                for values in [
                    [],
                    [1],
                    [500, 499, 500, 499],
                    [1, 998, 998, 1, 1],
                    [0, 0, 999],
                    [-1, 1000, 500, 499],
                ]:
                    (work / "input").write_text(json.dumps(values))
                    proc = execute(
                        [CMDS["kujo"][0], "run", "--allow-fs-read", str(script)], work
                    )
                    self.assertEqual(proc.returncode, 0, proc.stderr)
                    run.check(
                        proc.stdout,
                        sum(
                            x + y == 999
                            for i, x in enumerate(values)
                            for y in values[i + 1 :]
                        ),
                    )


class ReductionControls(unittest.TestCase):
    def test_distributions_and_oracle(self):
        import json
        from center_reductions import distributions

        for label, raw, want in distributions():
            seen = {}
            result = 0
            values = json.loads(raw)
            self.assertEqual(len(values), 64000)
            for n in values:
                result += seen.get(999 - n, 0)
                seen[n] = seen.get(n, 0) + 1
            self.assertEqual(result, want, label)
            self.assertGreater(result, 0)

    def test_launch_comparison_rejects_drift(self):
        from center_reductions import compare_campaigns

        original = dict(
            task="t",
            case="suite",
            rounds=14,
            source={"go": "a"},
            input_sha256="x",
            expected_sha256="y",
        )
        prior = dict(go_binaries={"t": "hash"}, trials=[original])
        compare_campaigns(prior, dict(prior, trials=[dict(original, stats={})]))
        for k in original:
            with self.assertRaises(ValueError):
                compare_campaigns(
                    prior, dict(prior, trials=[dict(original, **{k: None})])
                )
        with self.assertRaises(ValueError):
            compare_campaigns(prior, dict(prior, go_binaries={}))

    def test_launch_gate(self):
        from center_reductions import workloads, startup_regressed
        from six_prompts import LANG

        suite = [t for t in workloads(True) if t[1] == "suite"]
        self.assertEqual(len(suite), 25)
        self.assertTrue(all(t[-2:] == (["before", *LANG], 14) for t in suite))
        rows = [
            dict(
                language=k,
                round=i,
                wall_ms=100 if k == "before" else 111 if i < 11 else 110,
            )
            for i in range(-2, 14)
            for k in ("before", "kujo")
        ]
        self.assertFalse(startup_regressed(rows))
        rows[-1]["wall_ms"] = 111
        self.assertTrue(startup_regressed(rows))
        with self.assertRaises(ValueError):
            startup_regressed(rows[:-1])

    def test_balanced_and_complete(self):
        from center_reductions import workloads, rotation, summarize

        tasks = list(workloads())
        self.assertEqual(len(tasks), 32)
        for _, _, _, _, modes, rounds in tasks:
            rows = [
                dict(
                    round=i,
                    language=k,
                    position=pos,
                    wall_ms=5 if i >= 0 else 1000,
                    user_ms=1,
                    system_ms=2,
                    rss_bytes=1048576,
                )
                for i in range(-2, rounds)
                for pos, k in enumerate(rotation(modes, i))
            ]
            stats = summarize(rows, modes, rounds)
            for key in modes:
                self.assertEqual(stats[key], dict(wall=5, mad=0, cpu=3, memory=1))
                for position in range(len(modes)):
                    self.assertEqual(
                        sum(
                            r["round"] >= 0
                            and r["language"] == key
                            and r["position"] == position
                            for r in rows
                        ),
                        rounds // len(modes),
                    )
            with self.assertRaises(ValueError):
                summarize(rows[1:], modes, rounds)
            with self.assertRaises(ValueError):
                summarize(rows[::-1], modes, rounds)
