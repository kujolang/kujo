"""Phase 3 diagnostic controls using the index's external meter and answer checks."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import statistics
import subprocess

from evaluation.matched import run, startup


def inputs():
    yield "empty", "", b""
    yield "one", "print(42)", b"42\n"
    yield "json", r'print(parse_json("{\"x\":42}")["x"])', b"42\n"
    for i in range(24):
        (out / f"m{i}.kujo").write_text(f"export func f{i}() {{ return {i} }}")
    yield "imports", "".join(f"from m{i} import f{i}\nprint(f{i}())\n" for i in range(24)), \
        "".join(f"{i}\n" for i in range(24)).encode()


def measured(command, answer):
    return startup.measure(meter, command, out, [], answer, peak=peak)[:4]


def page_map(command, answer):
    # Sample the live child separately. Do not include the observer in timings.
    samples = []
    for _ in range(10):
        with subprocess.Popen(command, cwd=out, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as p:
            while p.poll() is None:
                try:
                    fields = (Path("/proc") / str(p.pid) / "statm").read_text().split()
                    if int(fields[0]) > 0:
                        samples.append([int(fields[0]), int(fields[1])])
                except (OSError, IndexError):
                    break
            stdout, stderr = p.communicate()
            if stdout != answer or stderr or p.returncode:
                raise ValueError(command)
    return max(samples, key=lambda row: row[1])


def loader(command, answer):
    child = subprocess.run(command, cwd=out, capture_output=True, check=True,
                           env={**os.environ, "LD_DEBUG": "statistics"})
    if child.stdout != answer:
        raise ValueError(command)
    return {k: int(v) for k, v in re.findall(r"([^:\n]+):\s+(\d+) cycles",
                                            child.stderr.decode())}


parser = argparse.ArgumentParser()
parser.add_argument("bin", type=Path)
parser.add_argument("out", type=Path)
args = parser.parse_args()
bin_dir, out = args.bin.resolve(), args.out.resolve()
out.mkdir()
meter = out / "meter"
subprocess.run(["gcc", "-O2", run.TIMER, "-o", meter], check=True)
peak = run.launcher(out)
os.environ.pop("KUJO_BYTECODE_CACHE", None)
os.environ.pop("KUJO_EAGER_RUNTIME", None)
profile = {"page_bytes": os.sysconf("SC_PAGE_SIZE"), "cpu": sorted(os.sched_getaffinity(0)),
           "files": {}, "samples": {}, "layout": {}}
for label, code, answer in inputs():
    source = out / (label + ".kujo")
    artifact = source.with_suffix(".kujobc")
    source.write_text(code)
    subprocess.run([bin_dir / "kujo", "build-bytecode", source, "-o", artifact], check=True)
    commands = {
        "source-eager": [bin_dir / "kujo", "run", source],
        "source": [bin_dir / "kujo", "run", source],
        "artifact": [bin_dir / "kujo-bytecode", artifact],
        "light": [bin_dir / "kujo-light", "run-bytecode", artifact],
    }
    if label in ("empty", "one"):
        commands["run"] = [bin_dir / "kujo-run", source]
        commands["data"] = [bin_dir / "kujo-data", "run", source]
    rows = profile["samples"][label] = {name: [] for name in commands}
    for block in range(-2, 120):
        for name in list(commands)[::(-1 if block % 2 else 1)]:
            if name in ("artifact", "source-eager"):
                os.environ["KUJO_EAGER_RUNTIME"] = "1"
            else:
                os.environ.pop("KUJO_EAGER_RUNTIME", None)
            row = measured(commands[name], answer)
            if block >= 0:
                rows[name].append(row)
    for name, command in commands.items():
        wall = sorted(row[0]/1e6 for row in rows[name])
        print(label, name, statistics.median(wall), wall[113], flush=True)
        if label == "one":
            binary = command[0]
            profile["files"][binary.name] = [binary.stat().st_size,
                                             hashlib.sha256(binary.read_bytes()).hexdigest()]
            profile["layout"][name] = {"pages": page_map(command, answer),
                                       "cycles": loader(command, answer)}
    (out / "launch.json").write_text(json.dumps(profile))
