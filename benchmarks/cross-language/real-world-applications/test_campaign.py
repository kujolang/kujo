import copy
import sys
import tempfile
import unittest
from pathlib import Path
from campaign import canonical, digest, verify, summarize, execute
from publish import archive, regression, series


class Controller(unittest.TestCase):
    def setUp(self):
        cfg = dict(
            rounds=2,
            warmups=0,
            environment=dict.fromkeys(
                "os arch hardware python packages controller".split(), "test"
            ),
            inputs={"orders": "a"},
            sources={"case.py": "a"},
            app="validation",
            track="A",
            profile="default",
            n=1,
            c=1,
            seconds=0,
        )
        self.d = dict(config=cfg, id=digest(canonical(cfg)), samples=[])
        for i, lang in enumerate(("kujo", "python", "python", "kujo")):
            self.d["samples"].append(
                dict(
                    language=lang,
                    round=i // 2,
                    ok=True,
                    metrics=dict(wall_ms=1, rss_mib=1, cpu_ms=0.5),
                    expected_hash="0" * 64,
                    result_hash="0" * 64,
                    processes=[{}],
                )
            )
        verify(self.d)

    def test_corruption(self):
        for mutate in (
            lambda d: d["samples"].pop(),
            lambda d: d["samples"].reverse() or d["samples"][0].update(round=0),
            lambda d: d["samples"].append(d["samples"][0]),
            lambda d: d["samples"][0].update(ok=False),
            lambda d: d["config"]["inputs"].update(orders="b"),
            lambda d: d["samples"][0]["metrics"].update(wall_ms=float("nan")),
        ):
            bad = copy.deepcopy(self.d)
            mutate(bad)
            with self.assertRaises(ValueError):
                verify(bad)

    def test_regression(self):
        b = copy.deepcopy(self.d)
        for s in b["samples"]:
            if s["language"] == "kujo":
                s["metrics"]["wall_ms"] = 1.25
        row = regression(self.d, b)[0]
        self.assertEqual(row["change"], 0.25)
        self.assertTrue(row["review"])
        self.assertEqual(series(b, "python")["wall_ms"]["median"], 1)
        b["config"]["n"] = 2
        b["id"] = digest(canonical(b["config"]))
        with self.assertRaises(ValueError):
            regression(self.d, b)

    def test_summary(self):
        r = summarize([10, 11, 9, 6, 100])
        self.assertEqual((r["median"], r["mad"], r["p99"]), (10, 1, 100))

    def test_measure(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)

            def run(code):
                return execute(p, [sys.executable, "-c", code], None, 5)

            result, m = run("print(42)")
            self.assertEqual(result, 42)
            self.assertGreater((m["end"] - m["start"]) / 1e6, 0)
            self.assertGreater(m["rss_mib"], 0)
            for data in ("", '{"x":1,"x":2}', "[1"):
                with self.assertRaises(ValueError):
                    run("print(" + repr(data) + ")")
            with self.assertRaises(RuntimeError):
                run("exit(2)")
            (p / "test").write_bytes(canonical(self.d))
            archive(p, [p / "test"], "test.zip")
            with self.assertRaises(ValueError):
                archive(p, [], "empty.zip")
