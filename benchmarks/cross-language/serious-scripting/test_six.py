import tempfile
import unittest
from pathlib import Path

from six_prompts import LANG, EXT, prompts
from six_agents import completion
from run import HERE, digest


class Six(unittest.TestCase):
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
