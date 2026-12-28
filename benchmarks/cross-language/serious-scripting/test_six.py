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
