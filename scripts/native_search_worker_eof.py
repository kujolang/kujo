#!/usr/bin/env python3
"""Verify growth and profile worker-owned EOF batches on Linux."""
import hashlib
import json
import os
from pathlib import Path
import random
import re
import subprocess
import sys
import tempfile

from native_search_verify import REPOSITORY, base_environment, host_details, measure


def records(command, env, destination, trace=None):
    if trace is not None:
        command = ["strace", "-f", "-c", "-qq", "-o", str(trace), "--", *command]
    with destination.open("wb") as out:
        result = subprocess.run(command, env=env, stdout=out, stderr=subprocess.PIPE, timeout=30)
    if result.returncode != 0 or result.stderr:
        raise RuntimeError((command, result.returncode, result.stderr))
    return sorted(destination.read_bytes().splitlines(keepends=True))


def check_growth(rg, kujo, upstream, env, active, library, root, destination):
    cases = {}
    for label, command in (("rg", [rg]), ("kujo", [kujo, "grep"])):
        directory = root / label
        directory.mkdir()
        files = [directory / f"{index:02}.txt" for index in range(19)]
        for path in files:
            path.write_bytes(b"old")
        args = ["-j2", "-n", "^old$", str(directory)]
        emitted = records([*command, *args], dict(active, LD_PRELOAD=str(library),
                          KUJO_EOF_GROW_FIXTURE=str(directory)), destination)
        expected = [os.fsencode(path) + b":2:old\n" for path in files]
        if emitted != expected or emitted != records([upstream, *args], env, destination):
            raise RuntimeError(f"{label} published a record before confirming EOF")
        if any(path.read_bytes() != b"oldsuffix\nold\n" for path in files):
            raise RuntimeError(f"append fixture altered more than once for {label}")
        cases[label] = {"files": len(files), "append": "suffix\\nold\\n", "output_records": len(emitted)}
    return cases


def profile(rg, blood, env, active, destination, output, threads):
    query = ["-F", "fn ", str(REPOSITORY / "src")]
    if threads:
        query[:0] = ["-j", str(threads)]
    variants = {"scalar": (rg, env), "worker": (rg, active), "blood": (blood, env)}
    expected = None
    dispatch = {}
    for label, (command, settings) in variants.items():
        trace = output / f"repository-{threads or 'default'}-{label}.txt"
        observed = records([command, *query], settings, destination, trace)
        if expected is not None and observed != expected:
            raise RuntimeError(f"{label}: repository records differ")
        expected = observed
        dispatch[label] = {match[2]: int(match[1]) for row in trace.read_text().splitlines()
                           if (match := re.match(r"^\s*[\d.]+\s+[\d.]+\s+\d+\s+(\d+)\s+(?:\d+\s+)?(\w+)\s*$", row))}
    if not dispatch["worker"].get("io_uring_enter"):
        raise RuntimeError(f"batch dispatch not observed for thread setting {threads}: {dispatch}")
    size = sum(map(len, expected))
    rng = random.Random(1509)
    samples = {name: [] for name in variants}
    for iteration in range(34):
        for label in rng.sample(list(variants), len(variants)):
            command, settings = variants[label]
            sample = measure([command], query, os.devnull, settings, destination)
            if sample["exit_status"] or destination.stat().st_size != size:
                raise RuntimeError(f"{label} repository records changed")
            if iteration >= 3:
                samples[label].append(sample)
    return {"threads": threads, "bytes": size, "record_sha256": hashlib.sha256(b"".join(expected)).hexdigest(),
            "syscalls": dispatch, "samples": samples}


def main():
    rg, kujo, blood, upstream, library, output = (Path(path).resolve() for path in sys.argv[1:])
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="kujo-worker-eof-") as temporary:
        root = Path(temporary).resolve()
        home = root / "home"
        home.mkdir()
        env = base_environment(home)
        active = dict(env, KUJO_EXPERIMENT_WORKER_EOF="1")
        destination = root / "stdout"
        growth = check_growth(rg, kujo, upstream, env, active, library, root, destination)
        profiles = [profile(rg, blood, env, active, destination, output, threads) for threads in (None, 2, 4)]
    report = {"commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPOSITORY, text=True).strip(),
              "hardware": host_details(), "growth": growth, "profiles": profiles}
    (output / "worker-eof.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
