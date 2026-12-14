#!/usr/bin/env python3
"""Compare ordinary and queued EOF reads with all requests ready."""
import json
from pathlib import Path
import random
import subprocess
import sys

binary, root = (Path(value).resolve() for value in sys.argv[1:])
files = [str(file.relative_to(root)) for file in sorted((root / "src").rglob("*")) if file.is_file()]
rng = random.Random(4158)
batch_sizes = (0, 4, 16)
series = {size: [] for size in batch_sizes}
expected = None
for index in range(56):
    for batch in rng.sample(batch_sizes, len(batch_sizes)):
        report = subprocess.check_output([binary, str(batch), *files], cwd=root, text=True)
        checksum, wall, operation, cpu, submits = map(int, report.split())
        if expected is not None:
            assert checksum == expected, (batch, checksum, expected)
        expected = checksum
        assert submits == ((len(files) + batch - 1) // batch if batch else 0)
        if index >= 5:
            series[batch].append({"wall_ns": wall, "operations_wall_ns": operation, "cpu_ns": cpu,
                                  "submit_calls": submits})
print(json.dumps({"file_count": len(files), "checksum": expected, "warmups": 5,
                  "repetitions": 51, "samples": series}, indent=2))
