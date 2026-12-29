import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import case


class Replay(unittest.TestCase):
    def test_agent(self):
        root = Path(__file__).resolve().parent
        for cmd in ([sys.executable, root/"main.py"], [os.environ["KUJO_BIN"], "run", root/"main.kujo"]):
            with tempfile.TemporaryDirectory() as tmp:
                path = Path(tmp)
                case.prepare(path, 10, 1)
                result = json.loads(subprocess.check_output(cmd, cwd=tmp))
                case.validate(path, 10, 1, result)
                result[5]["retries"] += 1
                (path/"audit.json").write_text(json.dumps(result))
                with self.assertRaises(ValueError):
                    case.validate(path, 10, 1, result)
