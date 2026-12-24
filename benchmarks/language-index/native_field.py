"""Paired native panel. Run in the pinned index checkout on Linux."""
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

from controls import controls
from deployment import prepare, verify
from evaluation.matched import build, run, startup, volume
from evaluation.matched.catalogue.kujo import files

compiler, baseline, out = (Path(p).resolve() for p in sys.argv[1:])
root, deploy = out / "build", out / "deploy"
root.mkdir(parents=True)
deploy.mkdir()
cpu = max(os.sched_getaffinity(0))
names, entries, commands = controls(root)
suite = root / "suite.kujo"
suite.write_text(files()[suite.name])
binary = deploy / "suite"
evidence = Path(__file__).with_name("evidence") / "linux"
if (baseline / "suite").exists():
    before = "phase5"
    vm = json.loads((evidence / "native-final/manifest.json").read_text())
    if build.sha((baseline / "suite").read_bytes()) != vm["binaries"]["native"]:
        sys.exit("unexpected Phase 5 executable")
    commands[before] = [baseline / "suite"]
else:
    before = "phase4"
    vm = json.loads((evidence / "vm-final/manifest.json").read_text())
    artifact = root / "suite.kujobc"
    light = root / "kujo-light"
    shutil.copy(baseline / "kujo-light", light)
    if (build.sha(light.read_bytes()) != vm["light"] or
            build.sha((baseline / "kujo").read_bytes()) != vm["binary"]):
        sys.exit("unexpected baseline")
    subprocess.run([baseline / "kujo", "build-bytecode", suite, "-o", artifact], check=True)
    artifact.chmod(0o444)
    if build.sha(artifact.read_bytes()) != vm["artifact"]["sha256"]:
        sys.exit("unexpected bytecode")
    commands[before] = [light, "run-bytecode", artifact, "--"]
if build.sha(suite.read_bytes()) != vm["suite"]:
    sys.exit("unexpected suite")
commands["native"] = [binary]
meter = root / "meter"
subprocess.run(["gcc", "-O2", run.TIMER, "-o", meter], check=True)
peak = run.launcher(root)
os.sched_setaffinity(0, {cpu})
for key in ("KUJO_BYTECODE_CACHE", "KUJO_EAGER_RUNTIME"):
    os.environ.pop(key, None)
builds = []
path = os.environ["PATH"]
os.environ["PATH"] = ""
for i in range(11):
    dest = root / str(i) if i else binary
    builds.append(startup.measure(meter, [compiler, "native", "--batch", suite, "-o", dest],
                                  root, [], b"")[:3])
    if binary.read_bytes() != dest.read_bytes():
        sys.exit("non-reproducible build")
os.environ["PATH"] = path
headers = subprocess.check_output(["readelf", "-lW", binary], text=True)
print(headers)
(out / "elf.txt").write_text(headers)
if any(word in headers for word in ("INTERP", "DYNAMIC", "RWE")):
    sys.exit("unexpected dependencies or permissions")
prepare(deploy)
shutil.copy(Path(__file__).with_name("deployment.py"), deploy)
verify(deploy)
manifest = dict(cpu=cpu, host=platform.platform(), suite=vm["suite"], builds=builds,
                compiler=build.sha(compiler.read_bytes()), size=binary.stat().st_size,
                artifact=vm["artifact"]["sha256"] if before == "phase4" else None,
                versions={n: info for n, (info, _) in entries.items()},
                binaries={n: build.sha(Path(c[0]).read_bytes()) for n, c in commands.items()})
(out / "manifest.json").write_text(json.dumps(manifest, indent=2))


def record(log, s, task, block, order, argv, answer, observer=None):
    modes = [before, "native"]
    if (s + block + pair) % 2:
        modes.reverse()
    for language in order:
        for mode in (modes if language == "Kujo" else [language] if language in names else []):
            cost = startup.measure(meter, commands[mode], root, argv, answer, peak=observer)
            print(json.dumps([s, task, block, mode, *cost]), file=log)


for pair in range(3):
    with (out / f"trial-{pair}.jsonl").open("x") as log:
        for row in run.schedule():
            record(log, *row, observer=peak)
    print("All 96 matched", pair, flush=True)
    with (out / f"extra-{pair}.jsonl").open("x") as log:
        for s, block, _ in startup.schedule(["Kujo"]):
            record(log, s, "startup", block, ["Kujo"], startup.ARGS, startup.ANSWER)
        for s, task, block, _, size in volume.plan(["Kujo"]):
            if size == 1280:
                record(log, s, task, block, ["Kujo"], *volume.fixture(s, task, block, size))
