"""Collect a local edition 12 comparison using the upstream emitters and meter."""
import json
import os
from pathlib import Path
import platform
import subprocess
import sys

from evaluation.matched import build, run, startup
from evaluation.matched.catalogue.kujo import files

runners, out = map(lambda p: Path(p).resolve(), sys.argv[1:])
out.mkdir()
root = out / "build"
root.mkdir()
cpu = max(os.sched_getaffinity(0))
from controls import controls
names, entries, commands = controls(root)
suite = root / "suite.kujo"
suite.write_text(files()[suite.name])
artifact = root / "suite.kujobc"
current = runners / "phase4"
subprocess.run([current / "kujo", "build-bytecode", suite, "-o", artifact], check=True)
artifact.chmod(0o444)
commands["source"] = [current / "kujo", "run", suite]
commands["phase2"] = [current / "kujo-bytecode", artifact, "--"]
for mode in ("phase3", "phase4"):
    isolated = root / mode
    isolated.mkdir()
    binary = isolated / "kujo-light"
    binary.write_bytes((runners / mode / "kujo-light").read_bytes())
    binary.chmod(0o555)
    commands[mode] = [binary, "run-bytecode", artifact, "--"]
meter = root / "meter"
subprocess.run(["gcc", "-O2", run.TIMER, "-o", meter], check=True)
peak = run.launcher(root)
os.sched_setaffinity(0, {cpu})
for key in ("KUJO_BYTECODE_CACHE", "KUJO_EAGER_RUNTIME"):
    os.environ.pop(key, None)
manifest = dict(cpu=cpu, host=platform.platform(), suite=build.sha(suite.read_bytes()),
                artifact=build.sha(artifact.read_bytes()),
                versions={n: info for n, (info, _) in entries.items()},
                binaries={n: build.sha(Path(c[0]).read_bytes()) for n, c in commands.items()})
(out / "field.json").write_text(json.dumps(manifest, indent=2))
with (out / "field.jsonl").open("x") as log:
    for s, task, block, order, argv, expected in run.schedule():
        # Keep upstream order. Rotate the four Kujo modes at Kujo's slot.
        modes = ["source", "phase2", "phase3", "phase4"]
        if (s + block) % 2:
            modes.reverse()
        for language in order:
            for mode in (modes if language == "Kujo" else [language] if language in names else []):
                cost = startup.measure(meter, commands[mode], root, argv, expected, peak=peak)
                print(json.dumps([s, task, block, mode, *cost]), file=log)
print("Verified 96 tasks across", len(commands), "implementations")
