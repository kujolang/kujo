#!/usr/bin/env python3
"""Output-verified Native Find benchmarks on POSIX. Uses Python's wait4 for per-process rusage."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import tempfile
import time


def generate(root, entries):
    """Generate exactly entries files with a fixed distribution. Use an empty/new root."""
    root.mkdir()
    (root / ".git").mkdir()
    (root / ".git" / "HEAD").write_text("ref: refs/heads/main\n")
    (root / ".gitignore").write_text("dependency-cache/\n")
    (root / ".ignore").write_text("ignored/\n")
    (root / ".fdignore").write_text("fd-only/\n")
    families = ["src", "dependency-cache", "ignored", ".private", "fd-only"]
    for start in range(0, entries, 100):
        family = families[(start // 100) % len(families)]
        branch = root / family / f"package-{start // 1000:05}" / f"bucket-{start // 100:05}"
        branch.mkdir(parents=True, exist_ok=True)
        for i in range(start, min(entries, start + 100)):
            ext = "rs" if i % 5 == 0 else "txt"
            file = branch / f"entry-{i:07}.{ext}"
            with file.open("wb") as handle:
                if i % 13 == 0:
                    handle.write(b"native find fixture\n")
    deep = root
    for _ in range(65):
        deep = deep / "d"
        deep.mkdir()


def generate_wide(root, entries):
    """Generate a shallow frontier with up to four files per sibling directory."""
    root.mkdir()
    for start in range(0, entries, 4):
        branch = root / f"dir-{start // 4:04}"
        branch.mkdir()
        for index in range(min(4, entries - start)):
            (branch / f"item-{index}.rs").touch()


def run(argv, root, output, linux_measure=None):
    if linux_measure:
        child = subprocess.run([linux_measure, root, output, *argv], capture_output=True)
        if child.returncode != 0:
            error = child.stderr.decode(errors="replace").strip()
            raise RuntimeError(f"{argv!r} exited {child.returncode}: {error}")
        return json.loads(child.stdout)
    with output.open("wb") as destination:
        start = time.perf_counter()
        child = subprocess.Popen(argv, cwd=root, stdout=destination)
        _, status, usage = os.wait4(child.pid, 0)
        elapsed = time.perf_counter() - start
    child.returncode = os.waitstatus_to_exitcode(status)
    if child.returncode != 0:
        raise RuntimeError(f"{argv!r} exited {child.returncode}")
    return {
        "wall_s": elapsed,
        "cpu_user_s": usage.ru_utime,
        "cpu_sys_s": usage.ru_stime,
        "peak_rss_bytes": usage.ru_maxrss * (1 if platform.system() == "Darwin" else 1024),
    }


def fingerprint(output, ordered):
    records = output.read_bytes().split(b"\0")
    if records.pop() != b"":
        raise ValueError("unterminated output record")
    if not ordered:
        records.sort()
    return len(records), hashlib.sha256(b"\0".join(records)).hexdigest()


def commands(tools, thread_count, include_literal=False):
    # Required conventional find cases use file-only output, since fd adds a
    # trailing path separator to directories. Regex is portable in fd/bfd.
    jobs = [
        ("default", ["-t", "f", ""], None, False, True),
        ("all", ["-u", "-t", "f", ""], ["-type", "f"], False, True),
        ("extension", ["-u", "-t", "f", "-e", "rs", ""], ["-type", "f", "-iname", "*.rs"], False, True),
        ("regex", ["-u", "-t", "f", r"[05]\.rs$"], None, False, True),
        ("metadata", ["-u", "-t", "f", "-S", "+1b", ""], ["-type", "f", "-size", "+0c"], False, True),
        ("sorted", ["-u", "-t", "f", ""], ["-type", "f"], True, True),
        ("traversal-only", ["-u", "-t", "f", "^__KUJO_FIND_NO_MATCH__$"],
         ["-type", "f", "-name", "__KUJO_FIND_NO_MATCH__"], False, True),
        ("first", ["-q", "-u", "-t", "f", ""], None, False, False),
        ("startup", ["--version"], None, False, False),
    ]
    if include_literal:
        jobs.append(
            ("literal", ["-u", "-t", "f", "-i", "entry"], ["-type", "f", "-iname", "*entry*"], False, True)
        )
    for name, options, posix, sorted_output, listing in jobs:
        variants = {}
        for tool, binary in tools.items():
            if tool == "find":
                if posix is None or thread_count != 1:
                    continue
                argv = binary + [".", *posix, "-print0"]
            elif name == "startup":
                argv = binary + options
            else:
                argv = binary + ["-j", str(thread_count), *options]
                if listing:
                    argv += ["-0"]
                argv += ["."]
            if sorted_output:
                # Apply identical external sort cost to all tools. A FIFO-free
                # pipeline keeps output complete and propagates producer errors.
                argv = ["/bin/bash", "-o", "pipefail", "-c", '"$@" | LC_ALL=C sort -z', "sort", *argv]
            variants[tool] = argv
        yield name, variants, sorted_output, listing


def benchmark(args):
    tools = {name: [str(path.resolve())] for name, path in (
        ("kujo", args.kujo), ("kujo_fd", args.kujo_fd), ("fd", args.fd),
        ("bfd", args.bfd), ("find", args.platform_find),
        ("baseline_kujo", args.baseline_kujo), ("baseline_kujo_fd", args.baseline_kujo_fd),
    ) if path is not None}
    for name in ("kujo", "baseline_kujo"):
        if name in tools:
            tools[name].append("find")
    corpus = dict(args.corpus)
    if args.generate is not None:
        if args.layout == "wide":
            name = f"generated-wide-{args.entries}"
            generate_wide(args.generate, args.entries)
        else:
            name = f"generated-{args.entries}"
            generate(args.generate, args.entries)
        corpus[name] = args.generate
    if not corpus:
        raise ValueError("provide --generate or at least one --corpus LABEL PATH")
    reports = []
    report = {
        "platform": platform.platform(),
        "cache": "cold-cache command before each trial" if args.cold_cache_command else "warm after verification",
        "cache_command": args.cold_cache_command,
        "process_launcher": str(args.linux_measure) if args.linux_measure else "Python subprocess",
        "binary_bytes": {name: os.stat(binary[0]).st_size for name, binary in tools.items()},
        "comparators": {name: binary[0] for name, binary in tools.items()},
        "notes": ["Peak RSS for sorted pipelines is OS shell rusage.",
                  "Quiet first-match approximates traversal and matching without output.",
                  "Linux launcher I/O counters are process rusage operations, not byte counts.",
                  "For allocator profiling, run the recorded exact command under heaptrack, Instruments Allocations, "
                  "or another platform profiler outside timed runs."],
        "reports": reports,
        "complete": False,
    }
    probe = None
    if args.linux_allocations:
        probe = "LD_PRELOAD", args.linux_allocations.resolve()
    elif args.macos_allocations:
        probe = "DYLD_INSERT_LIBRARIES", args.macos_allocations.resolve()
    if probe is not None:
        report["allocation_probe_library"] = str(probe[1])
    with tempfile.TemporaryDirectory(dir=args.scratch) as scratch:
        output = Path(scratch) / "output"
        for label, location in corpus.items():
            for threads in args.threads:
                for workload, variants, sorted_output, listing in commands(
                    tools, threads, include_literal="literal" in (args.workload or ())
                ):
                    if args.workload and workload not in args.workload:
                        continue
                    samples = {tool: [] for tool in variants}
                    checks = {}
                    failures = {}
                    allocations = {}
                    allocation_failures = {}
                    for tool, argv in variants.items():
                        try:
                            run(argv, location, output, args.linux_measure)
                            checks[tool] = fingerprint(output, sorted_output) if listing else None
                        except (OSError, RuntimeError, ValueError) as error:
                            failures[tool] = str(error)
                            continue
                        if probe is not None and not sorted_output and (args.linux_allocations or tool != "find"):
                            try:
                                env = dict(os.environ)
                                env[probe[0]] = str(probe[1])
                                with output.open("wb") as destination:
                                    profiled = subprocess.run(
                                        argv, cwd=location, stdout=destination,
                                        stderr=subprocess.PIPE, env=env, check=True,
                                    )
                                if listing and fingerprint(output, sorted_output) != checks[tool]:
                                    raise ValueError("allocation profiling changed output")
                                allocation = next(
                                    (line for line in profiled.stderr.decode(errors="replace").splitlines()
                                     if line.startswith("KUJO_FIND_ALLOC ")), None,
                                )
                                if allocation is None:
                                    raise ValueError("allocator probe did not report")
                                calls, byte_count = map(int, allocation.split()[1:])
                                allocations[tool] = {"requests": calls, "requested_bytes": byte_count}
                            except (OSError, ValueError, subprocess.CalledProcessError) as error:
                                allocation_failures[tool] = str(error)
                    # A quiet result has no output, so verify eligibility with
                    # the separate all-file workload and successful exit.
                    expected = checks.get("fd")
                    if listing and "fd" not in checks:
                        failures.update({tool: "fd correctness oracle unavailable" for tool in variants})
                    else:
                        failures.update({tool: f"output mismatch: {check!r} != {expected!r}"
                                         for tool, check in checks.items() if listing and check != expected})
                    for round_number in range(args.rounds):
                        order = list(variants) if round_number % 2 == 0 else list(reversed(variants))
                        for tool in order:
                            if tool in failures:
                                continue
                            if args.cold_cache_command:
                                subprocess.run(args.cold_cache_command, check=True)
                            try:
                                samples[tool].append(run(variants[tool], location, output, args.linux_measure))
                            except (OSError, RuntimeError) as error:
                                failures[tool] = str(error)
                    results = {}
                    for tool, entries in samples.items():
                        if tool in failures or not entries:
                            continue
                        result = {key: statistics.median(row[key] for row in entries) for key in entries[0]}
                        if listing:
                            result["results_per_second"] = checks[tool][0] / result["wall_s"]
                        results[tool] = {"median": result, "samples": entries, "output": checks[tool],
                                         "allocation_probe": allocations.get(tool)}
                    reports.append({"corpus": label, "path": str(location), "threads": threads,
                                    "workload": workload, "results": results, "failures": failures,
                                    "allocation_failures": allocation_failures,
                                    "commands": variants})
                    args.output.write_text(json.dumps(report, indent=2) + "\n")
    report["complete"] = True
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kujo", type=Path)
    parser.add_argument("--kujo-fd", type=Path)
    parser.add_argument("--baseline-kujo", type=Path, help="Previous kujo executable with Native Find")
    parser.add_argument("--baseline-kujo-fd", type=Path, help="Previous Kujo fd executable")
    parser.add_argument("--fd", type=Path, required=True)
    parser.add_argument("--bfd", type=Path)
    parser.add_argument("--platform-find", type=Path, default=Path(shutil.which("find") or "/usr/bin/find"))
    parser.add_argument("--corpus", nargs=2, action="append", default=[], metavar=("LABEL", "DIRECTORY"))
    parser.add_argument("--generate", type=Path, help="New directory that will be populated with a synthetic corpus")
    parser.add_argument("--entries", type=int, default=1_000_000)
    parser.add_argument("--layout", choices=("nested", "wide"), default="nested",
                        help="Layout used by --generate")
    parser.add_argument("--threads", nargs="+", type=int, default=[1, 8])
    parser.add_argument("--rounds", type=int, default=7)
    parser.add_argument("--workload", action="append", choices=[
        "default", "all", "extension", "regex", "metadata", "sorted", "traversal-only", "first", "startup",
        "literal",
    ], help="Limit this run to selected workloads. Repeat to select more.")
    parser.add_argument("--scratch", type=Path)
    parser.add_argument("--linux-measure", type=Path, help="Optional static launcher built from benchmarks/native-find/linux_measure.c")
    allocation_probe = parser.add_mutually_exclusive_group()
    allocation_probe.add_argument("--macos-allocations", type=Path, help="Optional interposer compiled from benchmarks/native-find/macos_allocations.c")
    allocation_probe.add_argument("--linux-allocations", type=Path, help="GNU libc preload library for untimed allocation counts")
    parser.add_argument("--cold-cache-command", nargs="+", help="Optional operator-controlled cache reset as an argv list")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    args.corpus = [(label, Path(path).resolve()) for label, path in args.corpus]
    if args.linux_measure is not None:
        if platform.system() != "Linux":
            parser.error("--linux-measure requires Linux")
        args.linux_measure = args.linux_measure.resolve()
    if args.kujo is None and args.kujo_fd is None:
        parser.error("provide --kujo or --kujo-fd")
    if args.entries <= 0 or args.rounds <= 0 or any(not 1 <= thread <= 32 for thread in args.threads):
        parser.error("entries and rounds must be positive, and thread counts must be 1–32")
    report = benchmark(args)
    args.output.write_text(json.dumps(report, indent=2) + "\n")
    return int(any(row["failures"] for row in report["reports"]))


if __name__ == "__main__":
    raise SystemExit(main())
