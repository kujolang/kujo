import unittest
from site_snapshot import aggregate


class Authoring(unittest.TestCase):
    def attempt(self, passed, **kw):
        row = dict(
            model="gpt-5.6-sol",
            trial="1",
            settings="low-bilingual-v2",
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

    def test_campaign_deltas_match_by_language_and_task(self):
        from site_snapshot import compare

        before = [
            dict(task="graph", language=language, model="fixed", retries=i)
            for i, language in enumerate(["python", "kujo"])
        ]
        after = [{**r, "retries": 0} for r in reversed(before)]
        self.assertEqual([r["delta_retries"] for r in compare(before, after)], [0, -1])
        for bad in [
            after[:1],
            after + after,
            [{**r, "model": "changed"} for r in after],
        ]:
            with self.assertRaises(ValueError):
                list(compare(before, bad))

    def test_replay_rejects_missing_substituted_and_regressed_sources(self):
        from pathlib import Path
        import tempfile
        from site_snapshot import checked_replay

        records = [
            dict(
                language="kujo",
                task="graph",
                attempt=1,
                source_sha256="abc",
                success=True,
            )
        ]
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "out.csv"
            head = "task,attempt,source_sha256,before,default,typed\n"
            row = "graph,1,abc,True,True,False"
            path.write_text(head + row)
            self.assertEqual(len(list(checked_replay(records, path))), 1)
            for invalid in (
                "",
                row.replace("abc", "def"),
                row.replace("True,True", "True,False"),
            ):
                path.write_text(head + invalid)
                with self.assertRaises(ValueError):
                    list(checked_replay(records, path))

    def test_efficiency_gate_requires_matched_sources_and_counts_repairs(self):
        from agents import prompts
        from efficiency_gate import evaluate
        from site_snapshot import compare

        rows = [
            dict(
                task=p["task"],
                language=p["language"],
                model="fixed",
                **aggregate([self.attempt(True)]),
            )
            for p in prompts()
        ]
        runtime = [
            dict(
                task=r["task"],
                language=r["language"],
                samples=10,
                input_sha256="input",
                expected_sha256="correct",
                source_sha256="src",
                wall_ms=1,
                rss_bytes=2,
            )
            for r in rows
        ]
        later = [dict(r) for r in rows]
        next(r for r in later if r["language"] == "kujo").update(
            aggregate([self.attempt(False), self.attempt(True)])
        )
        scored = list(compare(rows, later))
        gate = {r["metric"]: r["status"] for r in evaluate(scored, runtime, runtime)}
        self.assertEqual(gate["first"], "review")
        self.assertEqual(gate["retry_tokens"], "review")
        self.assertEqual(gate["passed"], "pass")
        self.assertEqual(gate["wall_ms_kujo_over_python"], "pass")
        for bad in [runtime[:-1], [{**r, "source_sha256": "changed"} for r in runtime]]:
            with self.assertRaises(ValueError):
                list(evaluate(scored, runtime, bad))
