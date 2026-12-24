"""Count private launcher requests for one verified 160-answer batch per task."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from evaluation.matched import run

root, receipt = map(Path, sys.argv[1:])
artifact = receipt / "deploy/suite.kujobc"
result = {"sha256": hashlib.sha256(artifact.read_bytes()).hexdigest(), "tasks": {}}
for session, task, block, _, argv, expected in run.schedule():
    if (session, block) != (1, 0):
        continue
    row = result["tasks"][task] = {}
    for build in ("before", "after"):
        exe = root / build / "metered"
        p = subprocess.run([exe, "run-bytecode", artifact, "--", *argv],
                           capture_output=True, check=True, timeout=60)
        if p.stdout != expected or len(expected.splitlines()) != 160:
            sys.exit(f"incorrect {build}/{task}")
        vm, alloc = [line.split() for line in p.stderr.decode().splitlines()]
        if vm[0] != "vm" or alloc[0] != "alloc" or vm[-1] != "160":
            sys.exit(f"invalid diagnostic {build}/{task}")
        row[build] = list(map(int, vm[1:] + alloc[1:]))
    if row["before"][0] != row["after"][0]:
        sys.exit(f"instruction accounting changed on {task}")
(receipt / "alloc.json").write_text(json.dumps(result, indent=2))
