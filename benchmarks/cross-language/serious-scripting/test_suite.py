import json
import os
import signal
import sys
import tempfile
import unittest
from pathlib import Path

import agents
import run


class Suite(unittest.TestCase):
    def test_contract(self):
        cases = dict(run.cases())
        self.assertEqual(len(cases), 25)
        self.assertEqual(cases, dict(run.cases()))
        self.assertEqual(len({c[0] for c in cases.values()}), 5)
        self.assertEqual(len(list(agents.prompts())), 50)
        for task in cases:
            for ext in run.EXT.values():
                self.assertTrue((run.HERE / "tasks" / f"{task}.{ext}").is_file())

    def test_output(self):
        run.check(b'{"b":1,"a":2}', {"a": 2, "b": 1})
        for bad in [b"true", b"1.0", b"1 1", b"NaN", b'{"x":1,"x":1}']:
            with self.assertRaises(ValueError):
                run.check(bad, {"x": 1} if bad.startswith(b"{") else 1)

    def test_summary(self):
        src = dict(task="task", language="python")
        rows = [
            dict(src, round=i, wall_ms=v, rss_bytes=v, user_ms=v, system_ms=v)
            for i, v in [(-1, 999), (0, 1), (1, 2), (2, 9)]
        ]
        (item,) = run.summarize(rows, [src])
        self.assertEqual(
            (item["wall_ms"], item["wall_ms_mad"], item["wall_ms_p95"]), (2, 1, 9)
        )

    def test_usage(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "usage.jsonl"
            lines = []
            for idx, p in enumerate(list(agents.prompts())[:2]):
                script = "startup." + run.EXT[p["language"]]
                src = (run.HERE / "tasks" / script).read_bytes()
                (path.parent / script).write_bytes(src)
                lines.append(
                    json.dumps(
                        dict(
                            p,
                            model="test",
                            settings="control",
                            trial="A",
                            attempt=1,
                            input_tokens=10,
                            output_tokens=3,
                            request_id=str(idx),
                            script=script,
                            source_sha256=run.digest(src),
                        )
                    )
                )
            path.write_text("\n".join(lines))
            self.assertEqual(len(agents.receipts(path)), 2)
            for invalid in [
                lines[:1],
                lines + lines,
                [lines[0], lines[1].replace("control", "different")],
                [
                    lines[0],
                    lines[1].replace('"output_tokens": 3', '"output_tokens": -1'),
                ],
            ]:
                path.write_text("\n".join(invalid))
                with self.assertRaises(ValueError):
                    agents.receipts(path)

    def test_process(self):
        signal.signal(signal.SIGALRM, run.timeout)
        argv = [sys.executable, "-c"]
        self.assertGreater(run.measure(argv + ["print(1)"], {}, 1)["rss_bytes"], 0)
        with self.assertRaises(RuntimeError):
            run.measure(argv + ["print(1);exit(2)"], {}, 1)
        with self.assertRaises(ValueError):
            run.measure(argv + ["print(2)"], {}, 1)

    @unittest.skipUnless(os.environ.get("CHECK_PAIRS"), "opt-in built main integration")
    def test_second_fixture(self):
        previous = Path.cwd()
        try:
            with tempfile.TemporaryDirectory() as folder:
                os.chdir(folder)
                signal.signal(signal.SIGALRM, run.timeout)
                for task, (_, _, raw, out) in run.cases(2, 787):
                    Path("input").write_bytes(raw)
                    for lang, ext in run.EXT.items():
                        cmd = (
                            [os.environ["CHECK_PAIRS"], "run"]
                            if lang == "kujo"
                            else [sys.executable]
                        )
                        with self.subTest(task=task, lang=lang):
                            run.measure(
                                cmd + [str(run.HERE / "tasks" / f"{task}.{ext}")],
                                dict(PATH=os.defpath, PYTHONUTF8="1"),
                                out,
                            )
        finally:
            os.chdir(previous)
