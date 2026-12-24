"""Maintenance driver for the pinned upstream Python measurement API, edition 12."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import statistics
import subprocess
import sys

from evaluation.matched import analysis, run, startup, volume
from evaluation.matched.catalogue.kujo import files

parser = argparse.ArgumentParser()
parser.add_argument("binary", type=Path)
parser.add_argument("output", type=Path)
parser.add_argument("--cpu", type=int)
parser.add_argument("--smoke", action="store_true")
parser.add_argument("--control", action="store_true", help="repeat disabled as A/A")
parser.add_argument("--artifact-runner", type=Path, help="compare warm source and precompiled VM")
parser.add_argument("--light", type=Path, help="add lightweight batch launchers")
parser.add_argument("--phase3", type=Path, help="frozen light runner for Phase 4")
parser.add_argument("--scalar", type=Path, help="register prototype without scratch vectors")
args = parser.parse_args()
if bool(args.phase3) != bool(args.scalar) or (args.phase3 and not args.light):
    parser.error("Phase 4 requires --phase3, --scalar and --light")
if args.light and not args.artifact_runner:
    parser.error("--light needs --artifact-runner")
os.environ.pop("KUJO_EAGER_RUNTIME", None)
if args.artifact_runner and args.control:
    parser.error("select one comparison")
exe = args.binary.resolve()
out = args.output.resolve()
out.mkdir()
cache = out / "warm"
cache.mkdir(mode=0o700)
os.environ.pop("KUJO_BYTECODE_CACHE", None)
if args.cpu is not None:
    os.sched_setaffinity(0, {args.cpu})
suite = out / "suite.kujo"
suite.write_text(files()[suite.name])
digest = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
if digest(suite) != "47ef09b4cb339fe8c52e42b5fd6cdaba26560041b80642eccf310a2cda2df20a":
    sys.exit("unexpected suite")
meter = out / "meter"
subprocess.run(["gcc", "-O2", run.TIMER, "-o", meter], check=True)
peak = run.launcher(out) if sys.platform == "linux" else None
command = [str(exe), "run", str(suite)]
manifest = dict(binary=digest(exe), suite=digest(suite), host=platform.platform(),
                cpu=args.cpu, control=args.control, smoke=args.smoke,
                version=subprocess.check_output([exe, "--version"], text=True).strip())
if args.artifact_runner:
    import shutil
    runner = args.artifact_runner.resolve()
    deploy = out / "deploy"
    deploy.mkdir()
    binary = (out if args.light else deploy) / runner.name
    shutil.copy2(runner, binary)
    artifact = deploy / "suite.kujobc"
    build = [str(exe), "build-bytecode", str(suite), "-o"]
    costs = []
    for i in range(11):
        target = out / f"build-{i}.kujobc"
        sample = startup.measure(meter, [*build, str(target)], out, [], b"")
        if i == 0:
            target.rename(artifact)
        elif target.read_bytes() != artifact.read_bytes():
            sys.exit("nondeterministic artifact")
        else:
            target.unlink()
        costs.append(sample[:3])
    artifact.chmod(0o444)
    compiled = [str(binary), str(artifact), "--"]
    manifest["artifact"] = dict(binary=digest(binary), sha256=digest(artifact),
                                bytes=artifact.stat().st_size, builds=costs,
                                arms={"off": "phase1_warm", "warm": "artifact"})
    if args.light:
        light = deploy / "kujo-light"
        shutil.copy2(args.light.resolve(), light)
        manifest["light"] = digest(light)
        manifest["artifact"]["arms"] = dict(off="phase2", warm="light", source="phase1", cached="light_source")
    if args.phase3:
        manifest["phase4"] = dict(phase3=digest(args.phase3), scalar=digest(args.scalar))
        manifest["artifact"]["arms"] = dict(off="phase3", warm="phase4", scalar="scalar", phase2="phase2")
        runners = {"off": args.phase3.resolve(), "scalar": args.scalar.resolve(), "warm": light}
        if len(set(map(digest, runners.values()))) != len(runners):
            sys.exit("expected independent VM builds")
print(manifest, flush=True)
(out / "manifest.json").write_text(json.dumps(manifest))


def select(mode):
    global command, cwd
    cwd = out
    if args.artifact_runner:
        if mode == "warm":
            command = compiled
            cwd = deploy
            os.environ.pop("KUJO_BYTECODE_CACHE", None)
        else:
            command = [str(exe), "run", str(suite)]
            os.environ["KUJO_BYTECODE_CACHE"] = str(cache)
        return
    if mode == "off" or args.control:
        os.environ.pop("KUJO_BYTECODE_CACHE", None)
    else:
        os.environ["KUJO_BYTECODE_CACHE"] = str(cache)


def trial_mode(mode):
    global command, cwd
    if args.phase3:
        select("warm")
        if mode != "phase2":
            command = [str(runners[mode]), "run-bytecode", str(artifact), "--"]
        return
    if not args.light:
        select(mode)
        return
    if mode in ("source", "cached"):
        select("off")
        if mode == "cached":
            command = [str(light), "run", str(suite), "--"]
    else:
        select("warm")
        if mode == "warm":
            command = [str(light), "run-bytecode", str(artifact), "--"]


def timed(argv, expected, rss=False):
    return startup.measure(meter, command, cwd, argv, expected, peak=peak if rss else None)


def profile(mode):
    select(mode)
    path = out / (mode + ".json")
    entry = [runner] if args.artifact_runner and mode == "warm" else [exe, "run"]
    program = artifact if len(entry) == 1 else suite
    p = subprocess.run([*entry, "--measurements", path, program, *startup.ARGS], cwd=cwd,
                       capture_output=True, check=True)
    if p.stdout != startup.ANSWER or p.stderr:
        sys.exit("invalid startup")
    c = json.loads(path.read_text())["counters"]
    print(mode, {k: v for k, v in c.items() if k.endswith("_wall_ns")}, flush=True)
    if args.artifact_runner and mode == "warm" and c["source_parse_wall_ns"]:
        sys.exit("unexpected frontend")
    hit = mode == "warm" and not args.control or args.artifact_runner and mode == "off"
    if (c["bytecode_compile_wall_ns"] == 0) != bool(hit):
        sys.exit("unexpected compilation state")


def summary(rows):
    tasks = analysis.session_costs(rows)
    families = {}
    for family, members in analysis.FAMILIES.items():
        costs = [list(map(statistics.median, zip(tasks[1, t, "Kujo"], tasks[2, t, "Kujo"])))
                 for t in members]
        families[family] = list(map(statistics.geometric_mean, zip(*costs)))
    return list(map(statistics.median, zip(*families.values()))), families


def p95(values):
    return sorted(values)[math.ceil(len(values)*0.95)-1]


if args.artifact_runner:
    profile("fill")
    profile("off")
    # Relocate the source during a full 96-task validation in a clean deployment.
    suite.rename(out / "entry.saved")
    trial_mode("warm")
    for session, task, block, _, argv, expected in run.schedule():
        if session == 1 and block == 0:
            timed(argv, expected)
    suite.with_name("entry.saved").rename(suite)
    rollback = out / "rollback"
    rollback.mkdir(mode=0o700)
    os.environ["KUJO_BYTECODE_CACHE"] = str(rollback)
    startup.measure(meter, [str(exe), "run", str(suite)], out, startup.ARGS, startup.ANSWER)
    if not list(rollback.glob("kujo-bc-*.bin")):
        sys.exit("source did not refill the empty rollback cache")
    print("Validated source-free tasks and empty cache rollback", flush=True)
else:
    profile("off")
    profile("fill")
profile("warm")
results = []
for pair in range(1 if args.smoke else 3):
    arms = ["off", "warm", "source", "cached"] if args.light else ["off", "warm"]
    if args.phase3:
        arms = ["off", "warm", "scalar", "phase2"]
    order = arms[::(-1 if pair % 2 else 1)]
    rows = {m: [] for m in order}
    starts = {m: [] for m in order}
    fills = []
    with (out / f"trial-{pair}.jsonl").open("x") as log:
        def record(kind, m, values):
            print(json.dumps([kind, m, *values]), file=log)

        for s, task, block, _, argv, expected in run.schedule():
            if args.smoke and (s != 1 or block != 0):
                continue
            for m in order:
                trial_mode(m)
                row = [s, task, block, "Kujo", *timed(argv, expected, True)]
                rows[m].append(row)
                record("batch", m, row)
        for s, block, _ in startup.schedule(["Kujo"], blocks=5 if args.smoke else 300):
            for m in order:
                trial_mode(m)
                v = timed(startup.ARGS, startup.ANSWER)
                record("startup", m, [s, block, *v])
                if block >= 0:
                    starts[m].append(v[0]/1e6)
            if block >= 0 and block < 50 and not args.control and not args.artifact_runner:
                cold = out / f"fill-{pair}-{s}-{block}"
                cold.mkdir(mode=0o700)
                os.environ["KUJO_BYTECODE_CACHE"] = str(cold)
                v = timed(startup.ARGS, startup.ANSWER)
                record("fill", "cold", [s, block, *v])
                fills.append(v[0]/1e6)
        volumes = {m: [] for m in order}
        for s, task, block, _, size in volume.plan(["Kujo"]):
            if args.smoke or size != 1280:
                continue
            argv, expected = volume.fixture(s, task, block, size)
            for m in order:
                trial_mode(m)
                v = timed(argv, expected)
                record("volume", m, [s, task, block, size, *v])
                if block >= 0:
                    volumes[m].append(1280e9/v[0])
    trial = {}
    for m in order:
        measured = [r for r in rows[m] if r[2] >= 0]
        if len(measured) != (96 if args.smoke else 768):
            sys.exit("incomplete trial")
        if args.smoke:
            stats = [statistics.median(r[i] for r in measured)/d
                     for i,d in [(4,1e6),(5,1e3),(6,1)]]
            families = {}
        else:
            stats, families = summary(rows[m])
        values = starts[m]
        half = len(values)//2
        result = dict(cost=stats, startup=statistics.mean(map(statistics.median,
                      [values[:half], values[half:]])), startup_p95=p95(values),
                      batch_p95=p95([r[4]/1e6 for r in measured]),
                      volume=statistics.median(volumes[m]) if volumes[m] else None)
        print("pair", pair, m, json.dumps(result), flush=True)
        trial[m] = dict(result, families=families)
    if fills:
        trial["fill_p95"] = p95(fills)
        print("fill p95", trial["fill_p95"], flush=True)
    results.append(trial)
    (out / "results.json").write_text(json.dumps(results, indent=2))
for key in (0, 1):
    costs = [t["off"]["cost"][key] for t in results]
    print("baseline spread", key, max(costs)/min(costs)-1)
