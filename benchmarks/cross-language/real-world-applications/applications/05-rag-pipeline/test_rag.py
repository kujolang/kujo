import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import case


class Retrieval(unittest.TestCase):
    def test_pipeline(self):
        root = Path(__file__).resolve().parent
        for cmd in ([sys.executable, root/"main.py"], [os.environ["KUJO_BIN"], "run", root/"main.kujo"]):
            with tempfile.TemporaryDirectory() as tmp:
                path = Path(tmp)
                case.prepare(path, 100, 1)
                result = json.loads(subprocess.check_output(cmd, cwd=tmp))
                case.validate(path, 100, 1, result)
                result[0]["hits"][-1]["score"] += 1
                with self.assertRaises(ValueError):
                    case.validate(path, 100, 1, result)
