import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

import case

for cmd in [[os.environ["KUJO_BIN"], "run", str(Path("main.kujo").resolve()), "--"],
            [sys.executable, str(Path("main.py").resolve())]]:
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp)
        case.prepare(path, 20, 1)

        def run(*args):
            return subprocess.check_output(cmd + list(args), cwd=tmp).decode().strip()

        assert run("version") == "inventory 1"
        assert run("help").startswith("scan|report")
        case.validate(path, 20, 1, json.loads(run("scan")))
        assert json.loads(run("scan"))["hits"] == 20
        (path / "tree/d0/nested/ø 0.txt").write_bytes(b"changed")
        assert json.loads(run("scan"))["hits"] == 19
        assert json.loads(run("scan", "--no-cache"))["hits"] == 0
        assert run("report").startswith("20 files")
        bad = subprocess.run(cmd + ["scan", "missing"], cwd=tmp, capture_output=True)
        assert bad.returncode == 2 and json.loads(bad.stdout)["error"]
