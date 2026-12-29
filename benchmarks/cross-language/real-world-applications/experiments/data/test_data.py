"""Small untimed probes against the unchanged application oracles and edge cases."""
import csv
import importlib.util
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
SUITE = HERE.parents[1]
KUJO = Path(os.environ.get("KUJO_BIN", SUITE.parents[2] / "target/release/kujo")).resolve()
ETL = "02-etl-pipeline"
LOGS = "08-log-processing"


def oracle(name):
    spec = importlib.util.spec_from_file_location("case", SUITE / "applications" / name / "case.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def run(d, name, language, failed=False):
    cmd = [KUJO, "run"] if language == "kujo" else [sys.executable, "-B"]
    cmd.append(HERE / name / ("main." + language))
    p = subprocess.run(cmd, cwd=d, check=False, timeout=30, capture_output=True, text=True)
    if failed:
        if p.returncode == 0:
            raise AssertionError("accepted bad catalog reference")
        return
    if p.returncode or p.stderr:
        raise AssertionError((p.returncode, p.stderr, p.stdout))
    return json.loads(p.stdout)


class DataTests(unittest.TestCase):
    def check(self, app, n, profiles):
        case = oracle(app)
        for lang in ("kujo", "py"):
            for profile in profiles:
                with self.subTest(app=app, lang=lang, profile=profile), tempfile.TemporaryDirectory() as d:
                    d = Path(d)
                    case.prepare(d, n, 1)
                    if app == LOGS:
                        (d / "config.json").write_text(json.dumps({"pattern": profile}))
                    else:
                        path = d / "catalog.json"
                        path.write_text(json.dumps({**json.loads(path.read_text()), "mode": profile}))
                    case.validate(d, n, 1, run(d, app, lang))

    def test_etl(self):
        # Cross 128-row binds, 1,024-row pages, the file boundary and a short tail.
        self.check(ETL, 2503, ["stream", "memory"])

    def test_logs(self):
        self.check(LOGS, 1_050_000, ["timeout|denied", "missing", "denied", ".*"])

    def test_malformed_and_escaped_logs(self):
        for lang in ("kujo", "py"):
            with self.subTest(lang=lang), tempfile.TemporaryDirectory() as d:
                d = Path(d)
                (d / "logs").mkdir()
                (d / "config.json").write_text('{"pattern":"timeout|denied"}')
                # Invalid INFO must count as broken, even inside the fast filter.
                (d / "logs/log.jsonl").write_text(
                    '["2026-07-22T05:03:00Z","INFO","a","200","denied"]\r\n'
                    '["time","INFO","b","c","timeout"oops]\n'
                    '["time","WARN","b","c","bad\\q"]\n'
                    '["2026-07-22T05:03:00Z","\\u0045RROR","b","404","denied café"]\n'
                    '[]\n'
                    '["2026-07-22T05:03:00Z","ERROR","a","404","timeout"]')
                (d / "logs/log.txt").write_text(
                    '2026-07-22T05:03:00Z INFO a 200 timeout\n'
                    'x INFO y\n'
                    '2026-07-22T05:03:00Z ERROR a 503 denied\n')
                self.assertEqual(run(d, LOGS, lang),
                                 {"lines": 9, "counts": {"bad": 4, "ip:a": 2, "ip:b": 1,
                                  "status:404": 2, "status:503": 1, "minute:05:03": 3,
                                  "denied": 2, "timeout": 1}, "top": ["ip:a", "ip:b"]})
                self.assertEqual((d / "report.txt").read_text(), "ip:a 2\nip:b 1\n")

    def test_cross_file_duplicates_and_width(self):
        for lang in ("kujo", "py"):
            with self.subTest(lang=lang), tempfile.TemporaryDirectory() as d:
                d = Path(d)
                oracle(ETL).prepare(d, 0, 1)
                (d / "orders.csv").write_text("18,2,1,5,2026/03/27T10:00:00,paid\n")
                (d / "orders.jsonl").write_text(
                    '["18","1","0","2","2026/04/01T03:00:00","paid"]\n'
                    '["19","2","1"]\n'
                    '["20","1","1","-1","2026/04/01T03:00:00","void"]\n'
                    '["21","1","1","003","2026/04/01T03:00:00","paid"]\n')
                self.assertEqual(run(d, ETL, lang),
                                 {"loaded": 2, "rejected": 3, "totals": {"José 1": 600, "José 2": 1000}})
                with (d / "sales.csv").open() as f:
                    self.assertEqual(list(csv.reader(f))[1:], [
                        ["1000", "2026-03-27", "18", "José 2"],
                        ["600", "2026-04-01", "21", "José 1"]])
                db = sqlite3.connect(d / "sales.db")
                try:
                    self.assertEqual(db.execute("select * from rejects order by pos").fetchall(),
                                     [(1, "duplicate"), (2, "invalid"), (3, "invalid")])
                finally:
                    db.close()

    def test_unknown_key_aborts(self):
        for lang in ("kujo", "py"):
            with self.subTest(lang=lang), tempfile.TemporaryDirectory() as d:
                d = Path(d)
                oracle(ETL).prepare(d, 0, 1)
                (d / "orders.csv").write_text("1,404,3,1,2026/03/27T10:00:00,paid\n")
                run(d, ETL, lang, failed=True)
                self.assertFalse((d / "summary.json").exists())


if __name__ == "__main__":
    unittest.main()
