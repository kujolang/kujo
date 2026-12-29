"""Application smoke checks and mutation controls, without performance gates.

Run KUJO_BIN=/absolute/path/to/kujo python3 -B -m unittest test_oracles
from this directory. Without KUJO_BIN only the CPython paths run.
"""
import json
import os
import sqlite3
import sys
import tempfile
import unittest
from contextlib import closing, contextmanager
from pathlib import Path
from unittest.mock import patch

from campaign import APPS, execute, load_case


@contextmanager
def sample(number, n, workers=1):
    """Check an unmodified run first. Tests then tamper with one observation."""
    app = next(APPS.glob(f"{number:02}-*"))
    case = load_case(app)
    with tempfile.TemporaryDirectory() as temp:
        commands = [[sys.executable, str(app / "main.py")]]
        if "KUJO_BIN" in os.environ:
            commands.append([str(Path(os.environ["KUJO_BIN"]).resolve()), "run",
                             str(app / "main.kujo")])

        def run(argv, driver=None):
            value, _ = execute(path, argv, driver, 60)
            return value

        def check(value):
            case.validate(path, n, workers, value)

        # Mutate the last runtime's files. Both must first pass the same oracle.
        for index, command in enumerate(commands):
            path = Path(temp).resolve() / str(index)
            path.mkdir()
            case.prepare(path, n, workers)
            value = (case.run(path, n, workers, command, run)
                     if hasattr(case, "run") else run(command))
            check(value)
        yield case, path, value, check


class OracleControls(unittest.TestCase):
    def test_validation_enabled(self):
        self.assertTrue(__debug__, "assertion checks require non-optimized Python")

    def test_stock_response_code_and_failed_write(self):
        with sample(1, 100) as (case, path, value, check):
            request = case.endpoint(path)
            with patch.object(case, "HTTPConnection") as connection:
                response = connection.return_value.getresponse.return_value
                response.status = 201
                response.read.return_value = b'{"ok":1}'
                with self.assertRaises(ValueError):
                    request(("GET", "/health", None, 200, {"ok": 1}))
            with closing(sqlite3.connect(path / "stock.db")) as db:
                db.execute("UPDATE stock SET qty=2 WHERE id=1")
                db.commit()
            with self.assertRaises(ValueError):
                check(value)

    def test_etl_duplicate_and_wrong_count(self):
        with sample(2, 200) as (_, path, value, check):
            with self.assertRaises(AssertionError):
                check(dict(value, loaded=value["loaded"] + 1))
            csv = path / "sales.csv"
            rows = csv.read_text().splitlines(keepends=True)
            rows[2] = rows[1]
            csv.write_text("".join(rows))
            with self.assertRaises(AssertionError):
                check(value)

    def test_inventory_missing_cache(self):
        with sample(3, 20) as (_, path, value, check):
            (path / "cache.json").unlink()
            with self.assertRaises(FileNotFoundError):
                check(value)

    def test_client_unexpected_retry(self):
        with sample(4, 20, 4) as (_, path, value, check):
            with self.assertRaises(ValueError):
                check(dict(value, retries=value["retries"] + 1))

    def test_retrieval_tie_order(self):
        with sample(5, 100) as (_, path, value, check):
            hits = value[0]["hits"]
            old_ref = hits[-1]["ref"]
            hits[-1]["ref"] = "outside-context"
            with self.assertRaisesRegex(ValueError, "ranking"):
                check(value)
            hits[-1]["ref"] = old_ref
            hits[0], hits[1] = hits[1], hits[0]
            with self.assertRaisesRegex(ValueError, "ranking"):
                check(value)

    def test_replay_wrong_cost_matching_audit(self):
        with sample(6, 8) as (_, path, value, check):
            value[0]["microcredits"] += 1
            (path / "audit.json").write_text(json.dumps(value))
            with self.assertRaisesRegex(ValueError, "session"):
                check(value)

    def test_job_attempts(self):
        with sample(7, 120) as (_, path, value, check):
            with closing(sqlite3.connect(path / "jobs.db")) as db:
                db.execute("UPDATE jobs SET attempts=1 WHERE id=17")
                db.commit()
            with self.assertRaises(ValueError):
                check(value)

    def test_logs_incorrect_top_order(self):
        with sample(8, 1010000) as (_, path, value, check):
            value["top"].reverse()
            with self.assertRaises(AssertionError):
                check(value)

    def test_invoice_truncated_export(self):
        with sample(9, 100) as (_, path, value, check):
            invoices = path / "invoices.json"
            invoices.write_text(json.dumps(json.loads(invoices.read_text())[:-1]))
            with self.assertRaises(AssertionError):
                check(value)

    @patch.dict(os.environ, RWA_SECONDS="0")
    def test_server_missing_interval_and_lost_write(self):
        with sample(10, 100) as (_, path, value, check):
            with self.assertRaisesRegex(ValueError, "request count"):
                check(dict(value, intervals=[]))
            with closing(sqlite3.connect(path / "state.db")) as db:
                db.execute("UPDATE items SET orders=0 WHERE id=1")
                db.commit()
            with self.assertRaises(ValueError):
                check(value)
