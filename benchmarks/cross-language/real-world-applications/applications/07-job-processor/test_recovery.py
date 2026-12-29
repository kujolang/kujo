"""Run directly with an absolute runtime path. No timed samples."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

import case

root = Path(__file__).resolve().parent
for command in ([sys.argv[1], "run", str(root / "main.kujo")], [sys.executable, str(root / "main.py")]):
    with tempfile.TemporaryDirectory() as temp:
        path = Path(temp)
        case.prepare(path, 200, 1)

        def invoke(arg):
            return json.loads(subprocess.check_output(command+[arg], cwd=path, timeout=15))

        first = invoke("submit")
        if first != invoke("submit") or invoke("interrupt") != {"claimed": 32}:
            raise ValueError("idempotency or claim")
        if invoke("recover") != {"recovered": 32}:
            raise ValueError("recovery")
        case.validate(path, 200, 2, {**first, **invoke("restart")})
