#!/usr/bin/env python3
"""Trace matched repository searches and regular stdin counts on Linux."""

import hashlib
import json
import os
from pathlib import Path
import random
import statistics
import subprocess
import sys
import tempfile
import time

from native_search_verify import corpus


def run(command, destination, *, trace=None, stdin_path=os.devnull, status=0):
    call = command
    if trace is not None:
        call = ["strace", "-qq", "-f", "-c", "-o", str(trace), "--", *command]
    with open(stdin_path, "rb") as stdin, destination.open("wb") as out:
        started = time.perf_counter_ns()
        result = subprocess.run(
            call, stdin=stdin, stdout=out, stderr=subprocess.PIPE,
            timeout=30, check=False,
        )
        elapsed = time.perf_counter_ns() - started
    if result.returncode != status or result.stderr:
        raise RuntimeError(f"{command[0]} exited {result.returncode}: "
                           f"{result.stderr.decode(errors='replace')}")
    return elapsed


def main():
    kujo, blood, output = map(Path, sys.argv[1:])
    binaries = {"kujo-rg": kujo.resolve(), "bgrep": blood.resolve()}
    with tempfile.TemporaryDirectory(prefix="kujo-search-profile-") as temp:
        tree, stdin_file = corpus(Path(temp))
        startup_file = sorted(tree.glob("scope-*/*.txt"))[0]
        profile(binaries, output, startup_file, stdin_file)


def profile(binaries, output, startup_file, stdin_file):
    scenarios = {
        f"{mode}{suffix}": [*limits, option, "fn ", "src"]
        for mode, option in (("filenames", "-Fl"), ("output", "-F"))
        for suffix, limits in (
            ("", []),
            ("-single", ["-j1"]),
            ("-no-ignore", ["--no-ignore"]),
            ("-no-parent", ["--no-ignore-parent"]),
        )
    }
    scenarios["output-prefixed"] = ["-F", "-n", "fn ", "src"]
    scenarios["startup"] = ["-F", "absent", str(startup_file)]
    scenarios["standard-input"] = ["-Fc", "KUJO_SEARCH_NEEDLE", "-"]
    rng = random.Random(431)
    report = {
        "commit": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
        "cpu_count": len(os.sched_getaffinity(0)),
        "versions": {
            name: subprocess.check_output([tool, "--version"], text=True).splitlines()[0]
            for name, tool in binaries.items()
        },
        "scenarios": {},
    }
    for scenario, args in scenarios.items():
        stdin_path = stdin_file if scenario == "standard-input" else os.devnull
        status = 1 if scenario == "startup" else 0
        samples = {name: [] for name in binaries}
        expected = None
        for name, tool in binaries.items():
            destination = output / f"{scenario}.stdout"
            summary = output / f"{scenario}-{name}.strace.txt"
            run([tool, *args], destination, trace=summary, stdin_path=stdin_path, status=status)
            records = sorted(destination.read_bytes().splitlines(keepends=True))
            if expected is not None and records != expected:
                raise RuntimeError(f"{scenario}: records differ for {name}")
            expected = records
        for trial in range(13):
            order = list(binaries.items())
            rng.shuffle(order)
            for name, tool in order:
                elapsed = run([tool, *args], destination, stdin_path=stdin_path, status=status)
                if trial >= 2:
                    samples[name].append(elapsed)
        destination.unlink()
        report["scenarios"][scenario] = {
            "args": args,
            "record_count": len(expected),
            "record_sha256": hashlib.sha256(b"".join(expected)).hexdigest(),
            "samples_ns": samples,
            "wall_median_ns": {name: statistics.median(values) for name, values in samples.items()},
        }
    (output / "profile.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
