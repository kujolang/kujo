import tempfile
import unittest
from pathlib import Path

from six_prompts import LANG, EXT, prompts
from six_agents import completion
from run import HERE, digest


class Six(unittest.TestCase):
    def test_partial_requires_all_languages_even_when_a_script_fails(self):
        from six_partial import matched

        rows = [
            dict(task="x", language=lang, passed=lang != "python", input=13, output=9)
            for lang in LANG
        ]
        with self.assertRaises(ValueError):
            matched(rows[:-1])
        with self.assertRaises(ValueError):
            matched(rows + rows[:1])
        sample = matched(rows + [dict(rows[0], task="y", input=91)])
        self.assertEqual(sample["received"], 7)
        self.assertEqual(sample["tasks"], ["x"])
        self.assertEqual(sample["scores"]["kujo"]["input"], 13)
        self.assertEqual(sample["scores"]["python"]["passed"], 0)
        with self.assertRaises(ValueError):
            matched([dict(r, task=str(i)) for i in range(25) for r in rows])

    def test_matched_prompts_and_sources(self):
        jobs = list(prompts())
        self.assertEqual(len(jobs), 150)
        self.assertEqual(len({(p["task"], p["language"]) for p in jobs}), 150)
        for i in range(0, 150, 6):
            group = jobs[i : i + 6]
            self.assertEqual({p["language"] for p in group}, set(LANG))
            self.assertEqual(len({p["input_sha256"] for p in group}), 1)
            self.assertEqual(
                len(
                    {
                        p["prompt"].replace(
                            "standalone " + LANG[p["language"]] + " ",
                            "standalone LANGUAGE ",
                        )
                        for p in group
                    }
                ),
                1,
            )
            for p in group:
                self.assertEqual(digest(p["prompt"].encode()), p["prompt_sha256"])
                self.assertTrue(
                    (HERE / "tasks" / (p["task"] + "." + EXT[p["language"]])).is_file()
                )

    def test_incomplete_events_or_tool_use_cannot_count(self):
        with tempfile.TemporaryDirectory() as folder:
            p = Path(folder) / "case.sol"
            for raw in [
                "",
                '{"type":"turn.failed"}',
                '{"type":"item.completed","item":{"type":"command_execution"}}\n{"type":"turn.completed"}',
            ]:
                p.write_text(raw)
                with self.assertRaises(ValueError):
                    completion(p)

    def test_comparison_pairs_by_identity_and_rejects_drift(self):
        from six_snapshot import comparison

        def entry(i):
            r = dict(
                task=str(i),
                language="kujo",
                group="files",
                source_sha256="a",
                expected_sha256="b",
                input_sha256="c",
            )
            for k in (
                "wall_ms wall_ms_p95 rss_bytes source_tokens first passed retries "
                "agent_input agent_output agent_reasoning agent_text agent_cached "
                "agent_total retry_tokens"
            ).split():
                r[k] = i
            return r

        current = [entry(i) for i in range(150)]
        old = [entry(i) for i in reversed(range(150))]
        old[0]["agent_total"] += 5
        delta = comparison(current, old)
        self.assertEqual(delta[-1]["before_agent_total"], 154)
        self.assertEqual(delta[-1]["after_agent_total"], 149)
        with self.assertRaises(ValueError):
            comparison(current, old[:-1])
        old[0]["input_sha256"] = "different"
        with self.assertRaisesRegex(ValueError, "input_sha256"):
            comparison(current, old)

    def test_replay_deadlines_are_censored_and_counted(self):
        from six_replay import summarize

        rows = [
            dict(
                task=t,
                attempt=a,
                binary=b,
                trial=i,
                scale=s,
                outcome="timeout" if i == 3 or (i == 2 and b == "before") else "pass",
                ms="" if i == 3 or (i == 2 and b == "before") else i * 10,
            )
            for t, a in [("primes", 1), ("graph", 1), ("replay", 1), ("replay", 2)]
            for b in ["before", "after"]
            for s in [1, 2]
            for i in [1, 2, 3]
        ]
        data = summarize(rows)
        self.assertEqual(len(data), 8)
        for r in data:
            self.assertIsNone(r["before"])
            self.assertEqual(r["before_passes"], 1)
            self.assertEqual(r["after"], 20)
            self.assertEqual(r["after_passes"], 2)
        with self.assertRaises(ValueError):
            summarize(rows[1:])

    def test_go_control_excludes_warmups_and_requires_complete_pairs(self):
        from six_control import summarize

        samples = [
            dict(task="t", mode=mode, round=i, wall_ms=9999 if i < 0 else i)
            for mode in ("before", "after", "go", "go_run")
            for i in range(-2, 10)
        ]
        self.assertEqual(summarize(samples, ["t"])[0]["after"], 4.5)
        with self.assertRaisesRegex(ValueError, "unmatched"):
            summarize(samples[:-1], ["t"])

    def test_signature_trial_changes_one_shared_fragment_only(self):
        from six_prompts import shared_reference
        from six_signatures import check_fresh

        expanded = shared_reference(True)
        self.assertEqual(
            expanded.replace(
                "vec_dot(a,b) -> Float, vec_dot_int(a,b) -> Int (integer vectors),",
                "vec_dot(a,b),",
            ),
            shared_reference(),
        )
        self.assertIn("vec_dot_int", expanded)
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            (directory / "a.receipt").write_text('{"request_id":"same"}')
            with self.assertRaisesRegex(ValueError, "reused"):
                check_fresh(directory, directory)
