#!/usr/bin/env python3
"""Run an isolated Linux batching experiment with the production rg binary."""
import hashlib
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile

from native_search_verify import (
    REPOSITORY, UPSTREAM_VERSION, base_environment, benchmark, host_details, measure,
)


def checked_output(command, env, destination):
    with destination.open("wb") as stream:
        result = subprocess.run(command, cwd=REPOSITORY, stdin=subprocess.DEVNULL,
                                stdout=stream, stderr=subprocess.PIPE, env=env, timeout=30)
    if result.returncode or result.stderr:
        raise RuntimeError(f"{command[0]} exited {result.returncode}: {result.stderr!r}")
    output = destination.read_bytes()
    digest = hashlib.sha256(b"".join(sorted(output.splitlines(keepends=True)))).hexdigest()
    return digest, len(output)


def profile_repository(rg, blood, env, settings, root, output, thread_count):
    query = ["-F", "fn ", str(REPOSITORY / "src")]
    if thread_count:
        query[:0] = ["-j", str(thread_count)]
    variants = {"scalar": [rg], "batch": [rg], "blood": [blood]}
    envs = {name: dict(env, **settings.get(name, {})) for name in variants}
    report = {}
    expected = None
    for name, command in variants.items():
        arguments = [*command, *query]
        if name != "blood":
            trace = output / f"repo-{thread_count or 'default'}-{name}.strace.txt"
            arguments = ["strace", "-f", "-qq", "-c", "-o", str(trace), "--", *arguments]
        stats = root / f"{thread_count or 'default'}-{name}.json"
        recorded_env = envs[name] if name == "blood" else dict(
            envs[name], KUJO_EOF_PROBE_STATS=str(stats),
        )
        observed = checked_output(arguments, recorded_env, root / "repo.stdout")
        if expected is not None and observed != expected:
            raise RuntimeError(f"repository records differ for {name}")
        expected = observed
        report[name] = {"samples": []}
        if name != "blood":
            report[name]["dispatch"] = json.loads(stats.read_text())

    # Do not present synchronous fallback as an io_uring timing.
    dispatch = report["batch"]["dispatch"]
    if not dispatch["queued_reads"]:
        return {"threads": thread_count, "records": expected, "results": report}
    rng = random.Random(1509)
    for iteration in range(34):
        for name in rng.sample(list(variants), len(variants)):
            destination = root / "repo.stdout"
            sample = measure(variants[name], query, os.devnull, envs[name], destination)
            if sample["exit_status"] != 0 or destination.stat().st_size != expected[1]:
                raise RuntimeError(f"repository profile changed result for {name}")
            if iteration >= 3:
                report[name]["samples"].append(sample)
    return {"threads": thread_count, "records": expected, "results": report}


def main():
    rg, kujo, upstream, blood, gnu, library, append_test, output = (
        Path(path).resolve() for path in sys.argv[1:]
    )
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="kujo-eof-experiment-") as directory:
        root = Path(directory)
        home = root / "home"
        home.mkdir()
        env = base_environment(home)
        if subprocess.check_output([upstream, "--version"], env=env).splitlines()[0] != UPSTREAM_VERSION:
            raise RuntimeError("unexpected ripgrep baseline")
        base = {"LD_PRELOAD": str(library), "KUJO_EOF_PROBE_EXE": str(rg)}
        settings = {mode: dict(base, KUJO_EOF_PROBE_MODE=mode) for mode in ("scalar", "batch")}
        append_stats = root / "append.json"
        subprocess.run(
            [append_test, root / "append.txt"], check=True, timeout=30,
            env=dict(env, **settings["batch"], KUJO_EOF_PROBE_STATS=str(append_stats))
            | {"KUJO_EOF_PROBE_EXE": str(append_test)},
        )
        append_dispatch = json.loads(append_stats.read_text())
        if not append_dispatch["ring_error"] and append_dispatch["queued_reads"] != 3:
            raise RuntimeError(f"append control bypassed its batched reads: {append_dispatch}")

        profiles = [profile_repository(str(rg), str(blood), env, settings, root, output, count)
                    for count in (None, 1, 4)]
        report = {
            "hardware": host_details(),
            "append_control": append_dispatch,
            "profiles": profiles,
            "binary_sha256": hashlib.sha256(rg.read_bytes()).hexdigest(),
            "ci_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPOSITORY, text=True).strip(),
            "scope": "The experiment is configured for batching; only observed groups prove dispatch.",
        }
        (output / "repository-batching.json").write_text(json.dumps(report, indent=2) + "\n")
        if not any(profile["results"]["batch"]["dispatch"]["queued_reads"] for profile in profiles):
            print("Batched repository reads were unavailable. See the recorded ring error.")
            return

        commands = {
            "upstream": [str(upstream)], "bgrep": [str(blood)], "rgrep": [str(gnu), "-r"],
            "before_kujo_rg": [str(rg)], "kujo_rg": [str(rg)],
            "before_kujo_grep": [str(kujo), "grep"], "kujo_grep": [str(kujo), "grep"],
        }
        overlays = {"before_kujo_rg": settings["scalar"], "kujo_rg": settings["batch"]}
        for key, mode in (("before_kujo_grep", "scalar"), ("kujo_grep", "batch")):
            overlays[key] = dict(settings[mode], KUJO_EOF_PROBE_EXE=str(kujo))
        fixtures = root / "fixtures"
        fixtures.mkdir()
        result = benchmark(commands, fixtures, env, 11, 2, tool_environment=overlays)
        (output / "native-search-batched-benchmark.json").write_text(
            json.dumps({"metadata": {"hardware": host_details(), "commands": commands,
                                     "instrumentation": overlays}, **result}, indent=2) + "\n"
        )
        if any("skipped" in case or any(case["deviations"].values()) for case in result["scenarios"]):
            raise RuntimeError("batched benchmark had non-equivalent results")


if __name__ == "__main__":
    main()
