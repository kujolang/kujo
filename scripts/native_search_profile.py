#!/usr/bin/env python3
"""Trace matched repository searches and regular stdin counts on Linux."""

import hashlib
import json
import os
from pathlib import Path
import random
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

from native_search_verify import base_environment, benchmark_scenarios, corpus, measure


def run(command, destination, *, trace=None, stdin_path=os.devnull, status=0, env=None):
    call = command
    if trace is not None:
        call = ["strace", "-qq", "-f", "-c", "-o", str(trace), "--", *command]
    with open(stdin_path, "rb") as stdin, destination.open("wb") as out:
        started = time.perf_counter_ns()
        result = subprocess.run(
            call, stdin=stdin, stdout=out, stderr=subprocess.PIPE,
            timeout=30, check=False, env=env,
        )
        elapsed = time.perf_counter_ns() - started
    if result.returncode != status or result.stderr:
        raise RuntimeError(f"{command[0]} exited {result.returncode}: "
                           f"{result.stderr.decode(errors='replace')}")
    return elapsed


def allocator_control(prior, candidate, output, system=None):
    """Isolate allocator page policy outside the scored benchmark."""
    with tempfile.TemporaryDirectory(prefix="kujo-allocator-") as scratch:
        root = Path(scratch)
        env = base_environment(root)
        env.pop("MIMALLOC_ALLOW_THP", None)
        builds = {
            "prior": (prior, env),
            "prior-no-thp": (prior, dict(env, MIMALLOC_ALLOW_THP="0")),
            "candidate": (candidate, env),
        }
        if system is not None:
            builds["system"] = (system, env)
        batch = root / "allocations.kujo"
        batch.write_text(
            'total := 0\nfor i in range(20000) {\n'
            '    row := {"key": "item-" + str(i), "values": [i, i+1, i+2]}\n'
            '    total := total + len(row["key"]) + row["values"][2]\n'
            '}\nprint(total)\n'
        )
        source = root / "sample"
        source.write_bytes(b"ordinary text\n")
        cases = {
            "startup": ["grep", "-F", "ordinary", str(source)],
            "batch": ["run", str(batch)],
            "listing": ["grep", "-0Fl", "fn ", str(Path("src").resolve())],
        }
        samples = {}
        for name, args in cases.items():
            samples[name] = {key: [] for key in builds}
            expected = None
            for key, (exe, settings) in builds.items():
                trace = output / f"allocator-{name}-{key}.trace"
                traced = subprocess.run(
                    ["strace", "-qq", "-f", "-e", "trace=madvise,prctl", "-o", trace,
                     exe, *args], check=True, env=settings, stdout=subprocess.PIPE,
                    stderr=subprocess.PIPE, timeout=30,
                )
                # Parallel listing order varies. Compare the multiset of NUL-delimited paths.
                records = sorted(traced.stdout.split(b"\0")) if name == "listing" else traced.stdout
                if expected is None:
                    expected = records
                if traced.stderr or not traced.stdout or records != expected:
                    raise RuntimeError(f"allocator control output mismatch: {key}/{name}")
            order = list(builds)
            for i in range(8 * len(builds)):
                for key in order:
                    exe, settings = builds[key]
                    trial = measure([str(exe)], args, os.devnull, settings)
                    if trial["exit_status"]:
                        raise RuntimeError(f"allocator control failed: {key}/{name}")
                    if i >= len(builds):
                        samples[name][key].append(trial)
                order = order[1:] + order[:1]
        policy = Path("/sys/kernel/mm/transparent_hugepage/enabled")
        report = {"samples": samples, "thp": policy.read_text().strip() if policy.exists() else None}
        (output / "allocator.json").write_text(json.dumps(report, indent=2) + "\n")


def main():
    if sys.argv[1:2] == ["--allocator"]:
        return allocator_control(*map(Path, sys.argv[2:]))
    kujo, blood, output, *comparison = map(Path, sys.argv[1:])
    binaries = {"kujo-rg": kujo.resolve(), "bgrep": blood.resolve()}
    with tempfile.TemporaryDirectory(prefix="kujo-search-profile-") as temp:
        tree, stdin_file = corpus(Path(temp))
        startup_file = sorted(tree.glob("scope-*/*.txt"))[0]
        profile(binaries, output, startup_file, stdin_file)
        trace_repository_reads(binaries, output, Path(temp))
        if comparison:
            compared = {"prior-kujo-rg": comparison[0].resolve(), **binaries}
            stdout_control(compared, output, stdin_file, Path(temp))
            with tempfile.TemporaryDirectory(prefix="kujo-search-losses-") as losses:
                profile_losses(compared, output, Path(losses))
            profile_overheads(compared, output, Path(temp), stdin_file)


def profile_overheads(binaries, output, scratch, large):
    """Unscored Linux controls. None of these timings adjust benchmark scores."""
    env = base_environment(scratch)
    destination = scratch / "control.stdout"
    captured = scratch / "prefixed.records"
    run([binaries["kujo-rg"], "-j1", "-FHn", "ordinary", large], captured, env=env)
    expected = hashlib.sha256(captured.read_bytes()).digest()
    jobs = {
        "spawn-true": (["/usr/bin/true"], os.devnull, 0),
        "read-large": (["/usr/bin/dd", "bs=320K", "status=none", "of=/dev/null"], large, 0),
        "copy-prefixed": (["/usr/bin/dd", "bs=256K", "status=none"], captured, captured.stat().st_size),
    }
    for label, binary in binaries.items():
        command = [str(binary), "--version"]
        run(command, destination, env=env)
        jobs[f"version-{label}"] = (command, os.devnull, destination.stat().st_size)
    samples = {name: [] for name in jobs}
    order = list(jobs)
    rng = random.Random(9502)
    for i in range(13):
        rng.shuffle(order)
        for name in order:
            command, stdin, length = jobs[name]
            trial = measure(command, [], stdin, env, destination)
            if trial["exit_status"] or destination.stat().st_size != length:
                raise RuntimeError(f"unexpected control result for {name}")
            if name == "copy-prefixed" and hashlib.sha256(destination.read_bytes()).digest() != expected:
                raise RuntimeError("copy control changed prefixed bytes")
            if i >= 2:
                samples[name].append(trial)
    controls = {
        "large_bytes": large.stat().st_size,
        "prefixed_bytes": captured.stat().st_size,
        "prefixed_sha256": expected.hex(),
        "samples": samples,
    }
    (output / "overheads.json").write_text(json.dumps(controls, indent=2) + "\n")


# Workloads where Blood led on the previous qualified same-runner comparison.
PREVIOUS_LOSSES = {
    "large-literal", "large-no-match", "large-regex", "common-prefixed-output", "tree-one-thread", "tree-four-threads", "tree-sparse-one-thread",
    "tree-sparse-four-threads", "tree-sparse-line-count", "repo-fn-output",
    "repo-fn-file-list", "kujo-source-tree", "source-tree-file-list",
}
PROFILE_WORKLOADS = PREVIOUS_LOSSES | {"tree-dense-four-threads", "tree-dense-one-thread"}


def record_digest(name, records):
    if name not in ("large-literal", "large-no-match", "large-regex", "common-prefixed-output"):
        records = b"".join(sorted(records.splitlines(keepends=True)))
    return hashlib.sha256(records).hexdigest()


def profile_losses(binaries, output, scratch):
    home = scratch / "home"
    home.mkdir()
    env = base_environment(home)
    workloads, *_ = benchmark_scenarios(scratch, env, include_rgrep=True)
    selected = PROFILE_WORKLOADS.copy()
    for codec in ("gzip", "zstd"):
        if shutil.which(codec, path=env.get("PATH")):
            selected.add(f"tree-compressed-{codec}")
    rng = random.Random(401)
    result = {}
    workers = {}
    fresh_cases = []
    stdout = scratch / "loss.stdout"
    for name, args, stdin_path, _, _ in workloads:
        if name not in selected:
            continue
        status = 1 if name == "large-no-match" else 0
        expected = None
        output_bytes = 0
        for label, tool in binaries.items():
            trace = output / f"loss-{name}-{label}.strace.txt"
            run([tool, *args], stdout, trace=trace, stdin_path=stdin_path, env=env, status=status)
            records = stdout.read_bytes()
            output_bytes = len(records)
            digest = record_digest(name, records)
            if expected is not None and digest != expected:
                raise RuntimeError(f"prior loss {name}: output differs for {label}")
            expected = digest
            if name in ("common-prefixed-output", "tree-dense-one-thread"):
                # Separate replay. Syscall CPU time omits waits on the output file.
                wall = output / f"wall-{name}-{label}.strace.txt"
                run(["strace", "-qq", "-f", "-c", "-w", "-e", "trace=write,writev",
                     "-o", str(wall), "--", tool, *args],
                    stdout, stdin_path=stdin_path, env=env, status=status)
                if record_digest(name, stdout.read_bytes()) != digest:
                    raise RuntimeError(f"write trace {name}: output differs for {label}")
        samples = {name: [] for name in binaries}
        order = list(binaries.items())
        for repetition in range(13):
            rng.shuffle(order)
            for label, tool in order:
                sample = measure([str(tool)], args, stdin_path, env, stdout)
                if sample["exit_status"] != status or stdout.stat().st_size != output_bytes:
                    raise RuntimeError(f"prior loss {name}: timed result differs for {label}")
                if repetition >= 2:
                    samples[label].append(sample)
        result[name] = {
            "record_sha256": expected,
            "output_bytes": output_bytes,
            "samples": samples,
        }
        if name in ("common-prefixed-output", "tree-dense-one-thread", "tree-dense-four-threads"):
            fresh_cases.append((name, args, stdin_path, expected, output_bytes))
        if name in {"repo-fn-file-list", "repo-fn-line-count", "repo-fn-output",
                    "tree-compressed-zstd", "tree-four-threads", "tree-sparse-four-threads"}:
            workers[name] = profile_workers(
                binaries["kujo-rg"], args, stdin_path, env, stdout, expected,
            )
        if name in ("tree-dense-one-thread", "tree-dense-four-threads"):
            report = "dense-tree-sinks.json" if name == "tree-dense-four-threads" else "dense-serial-sinks.json"
            profile_output_sinks(binaries, output / report, scratch, args, env, stdout, output_bytes, expected)
    if result.keys() != selected:
        raise RuntimeError(f"missing prior loss workloads: {selected - result.keys()}")
    (output / "workers.json").write_text(json.dumps(workers, indent=2) + "\n")
    (output / "losses.json").write_text(json.dumps(result, indent=2) + "\n")

    # Extra control only. Each tool still opens and writes a real file, but
    # does not inherit the previous invocation's truncation work.
    fresh = {}
    for name, args, stdin_path, digest, size in fresh_cases:
        fresh[name] = fresh_output_samples(
            binaries, scratch, env, name, args, stdin_path, digest, size,
        )
    (output / "fresh-output.json").write_text(json.dumps(fresh, indent=2) + "\n")


def fresh_output_samples(binaries, scratch, env, name, args, stdin_path, digest, size):
    destination = scratch / "fresh.stdout"
    rng = random.Random(472)
    order = list(binaries.items())
    samples = {label: [] for label in binaries}
    for iteration in range(13):
        rng.shuffle(order)
        for label, tool in order:
            destination.unlink(missing_ok=True)
            sample = measure([str(tool)], args, stdin_path, env, destination)
            if sample["exit_status"] or destination.stat().st_size != size:
                raise RuntimeError(f"{name}: fresh output changed for {label}")
            if iteration == 0 and record_digest(name, destination.read_bytes()) != digest:
                raise RuntimeError(f"{name}: fresh output digest differs for {label}")
            if iteration >= 2:
                samples[label].append(sample)
    return samples


def profile_workers(tool, args, stdin_path, env, stdout, expected):
    """Compare worker budgets outside the scored suite, checking every output."""
    rng = random.Random(824)
    base = args[1:] if args[0] == "-j4" else args
    counts = [0, 1, 2, 3, 4, 6, 8]
    samples = {n: [] for n in counts}
    for iteration in range(23):
        rng.shuffle(counts)
        for n in counts:
            flags = (f"-j{n}", *base) if n else base
            if iteration == 0:
                run([tool, *flags], stdout, stdin_path=stdin_path, env=env)
            sample = measure([str(tool)], flags, stdin_path, env, stdout)
            records = sorted(stdout.read_bytes().splitlines(keepends=True))
            if sample["exit_status"] or hashlib.sha256(b"".join(records)).hexdigest() != expected:
                raise RuntimeError(f"worker count {n} changed output for {base}")
            if iteration >= 2:
                samples[n].append(sample)
    return samples


def profile_output_sinks(binaries, report, scratch, args, env, stdout, size, digest):
    rng = random.Random(4431)
    trials = {"output_bytes": size, "record_sha256": digest}
    for name, directory in (("regular", scratch), ("discard", None), ("tmpfs", Path("/dev/shm"))):
        if directory is None:
            trials[name] = sample_dense_sink(binaries, args, env, Path(os.devnull), size, rng)
        elif directory.is_dir() and shutil.disk_usage(directory).free > size + 4_194_304:
            with tempfile.TemporaryDirectory(prefix="kujo-dense-", dir=directory) as temp:
                destination = Path(temp) / stdout.name
                trials[name] = sample_dense_sink(binaries, args, env, destination, size, rng)
                records = b"".join(sorted(destination.read_bytes().splitlines(keepends=True)))
                if hashlib.sha256(records).hexdigest() != digest:
                    raise RuntimeError(f"dense records differ on {name}")
    report.write_text(json.dumps(trials, indent=2) + "\n")


def sample_dense_sink(binaries, args, env, destination, size, rng):
    samples = {name: [] for name in binaries}
    paths = list(binaries.items())
    for iteration in range(13):
        rng.shuffle(paths)
        for name, binary in paths:
            sample = measure([str(binary)], args, os.devnull, env, destination)
            if sample["exit_status"] or (destination != Path(os.devnull) and destination.stat().st_size != size):
                raise RuntimeError(f"{name}: dense control changed output at {destination}")
            if iteration >= 2:
                samples[name].append(sample)
    return samples


# A single search worker keeps the detailed trace records in process order.
REPOSITORY_READ = re.compile(
    r"^(read|pread64)\(\d+<([^>]+)>.*\)\s+=\s+(\d+)\b"
)
REPOSITORY_END_SEEK = re.compile(r"^lseek\(\d+<([^>]+)>, 0, SEEK_END\)\s+=\s+\d+\b")
TRACE_SECONDS = re.compile(r"<([0-9.]+)>\s*$")


def trace_repository_reads(binaries, output, scratch):
    source = Path("src").resolve()
    env = base_environment(scratch)
    destination = scratch / "repo-reads.stdout"
    expected = None
    report = {}
    for label, tool in binaries.items():
        trace = output / f"repo-reads-{label}.txt"
        call = [
            "strace", "-qq", "-T", "-y", "-s", "0", "-e", "trace=read,pread64,lseek",
            "-o", str(trace), "--", tool, "-j1", "-F", "fn ", str(source),
        ]
        run(call, destination, env=env)
        records = sorted(destination.read_bytes().splitlines(keepends=True))
        digest = hashlib.sha256(b"".join(records)).hexdigest()
        if expected is not None and digest != expected:
            raise RuntimeError(f"repository read trace: output differs for {label}")
        expected = digest
        calls = {"repository_payload": 0, "repository_eof": 0, "repository_end_seek": 0, "other": 0}
        traced_seconds = dict.fromkeys(calls, 0.0)
        with trace.open(errors="surrogateescape") as raw:
            for line in raw:
                seek = REPOSITORY_END_SEEK.match(line)
                match = REPOSITORY_READ.match(line)
                if seek:
                    if not Path(seek[1]).is_relative_to(source):
                        continue
                    category = "repository_end_seek"
                elif match:
                    if not Path(match[2]).is_relative_to(source):
                        category = "other"
                    elif int(match[3]) == 0:
                        category = "repository_eof"
                    else:
                        category = "repository_payload"
                else:
                    continue
                calls[category] += 1
                if duration := TRACE_SECONDS.search(line):
                    traced_seconds[category] += float(duration[1])
        if not calls["repository_payload"]:
            raise RuntimeError(f"repository read trace found no payload reads for {label}")
        report[label] = {"counts": calls, "traced_seconds": traced_seconds}
    result = {"record_sha256": expected, "calls": report}
    (output / "repository-reads.json").write_text(json.dumps(result, indent=2) + "\n")


def stdout_control(binaries, output, source, scratch):
    args = ["-j1", "-FHn", "ordinary", str(source)]
    env = os.environ.copy()
    destination = scratch / "dense.stdout"
    expected = None
    for tool in binaries.values():
        run([tool, *args], destination)
        sha = hashlib.sha256()
        with destination.open("rb") as records:
            for chunk in iter(lambda: records.read(128 * 1024), b""):
                sha.update(chunk)
        digest = sha.hexdigest()
        if expected is not None and digest != expected:
            raise RuntimeError(f"dense stdout control differs for {tool}")
        expected = digest
    size = destination.stat().st_size
    report = {"output_bytes": size, "sha256": expected, "warmups": 2, "repetitions": 9}
    rng = random.Random(4431)

    def collect(sink):
        paths = list(binaries.items())
        samples = {name: [] for name in binaries}
        for repeat in range(report["warmups"] + report["repetitions"]):
            rng.shuffle(paths)
            for name, tool in paths:
                sample = measure([str(tool)], args, os.devnull, env, sink)
                if sample["exit_status"] != 0 or (
                    sink != Path(os.devnull) and sink.stat().st_size != size
                ):
                    raise RuntimeError(f"dense stdout control failed for {name}: {sink}")
                if repeat >= report["warmups"]:
                    samples[name].append(sample)
        return samples

    report["regular"] = collect(destination)
    report["discard"] = collect(Path(os.devnull))
    shared_memory = Path("/dev/shm")
    if shared_memory.is_dir() and shutil.disk_usage(shared_memory).free > size + 4_194_304:
        with tempfile.TemporaryDirectory(prefix="kujo-search-", dir=shared_memory) as temp:
            report["tmpfs"] = collect(Path(temp) / "dense.stdout")
    (output / "stdout-control.json").write_text(json.dumps(report, indent=2) + "\n")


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
