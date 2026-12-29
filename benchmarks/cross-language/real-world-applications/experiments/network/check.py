"""Small correctness probes. Use the original workload drivers and oracles."""

from pathlib import Path
import os
import sys
import tempfile

HERE = Path(__file__).resolve().parent
SUITE = HERE.parents[1]
sys.path.insert(0, str(SUITE))
from campaign import APPS, ROOT, execute, load_case, trial


def check_failed_batch(case, cmd):
    # More failures than the pool capacity. Each abandoned write must vanish.
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp).resolve()
        case.prepare(path, 100, 1)
        request = case.endpoint(path)

        def driver(proc):
            case.ready(proc, request)
            row = case.row(101)
            for _ in range(6):
                request(("POST", "/bulk", [row, {}], 400, {"error": "invalid"}))
                request(("GET", "/stock/101", None, 404, {"error": "missing"}))
            request(("POST", "/stock", row, 201, {"changed": 1}))
            request(("GET", "/stock/101", None, 200, row))
            case.stop(request)
            return {}

        execute(path, cmd, driver, 45)


def check(app, n, clients, profile):
    source = next(APPS.glob(app + "-*"))
    case = load_case(source)
    program = HERE / source.name
    kujo = os.environ.get("KUJO_BIN", str(ROOT / "target/release/kujo"))
    commands = [[kujo, "run", str(program / "main.kujo")],
                [sys.executable, str(program / "main.py")]]
    for cmd in commands:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp).resolve()
            case.prepare(path, n, clients)
            if app == "01":
                (path / "profile").write_text(profile)
            result = trial(case, path, n, clients, cmd, 0, profile)
            if app == "04" and clients == 4:
                print("overlap observed", result["metrics"]["peak_handlers"] > 1)
        if app == "01" and clients == 1:
            check_failed_batch(case, cmd)
        print("verified", app, clients, profile, Path(cmd[-1]).name, flush=True)


if __name__ == "__main__":
    os.environ["RWA_SECONDS"] = "0"
    for app in ("01", "04", "10"):
        for clients in (1, 4):
            check(app, 81 if app == "04" else 100, clients, "default")
    check("01", 100, 4, "write")
