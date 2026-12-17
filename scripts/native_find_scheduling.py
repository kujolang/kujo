#!/usr/bin/env python3
"""Compare scheduling counters on previous losses and expose every new loss."""

import argparse
import json
from pathlib import Path
from statistics import median

from native_find_scorecard import (
    MATRICES, TOOLS, read_matrix, require_production_matrix,
    require_qualification_matrix, require_wide_frontier_matrix, table,
)


def measurements(directory):
    paths = [directory / filename for _, filename in MATRICES]
    require_qualification_matrix(paths[:3])
    require_production_matrix(paths[3:5])
    require_wide_frontier_matrix(paths[5:])
    rows = {}
    for (matrix, _), path in zip(MATRICES, paths):
        verified = list(read_matrix(path))
        reports = json.loads(path.read_text())["reports"]
        for (key, _), report in zip(verified, reports, strict=True):
            for tool, name in TOOLS[:2]:
                arm = report["results"][tool]
                blood = report["results"]["bfd"]["median"]
                paired = report["results"]["baseline_" + tool]["median"]
                new = arm["median"]
                cpu = median(s["cpu_user_s"] + s["cpu_sys_s"] for s in arm["samples"])
                rows[(matrix, *key, name)] = [
                    new["wall_s"] - blood["wall_s"], new["wall_s"] - paired["wall_s"],
                    cpu, new["voluntary_context_switches"] - blood["voluntary_context_switches"],
                    new["involuntary_context_switches"] - blood["involuntary_context_switches"],
                    new["fs_input_ops"] - blood["fs_input_ops"],
                ]
    return rows


def syscall_rows(directory):
    corpora = ["source", "wide"]
    if any(directory.glob("waits-*-default-*.txt")):
        corpora.extend(["source-default", "generated-default"])
    for corpus in corpora:
        for workers in (1, 8):
            for cache in ("cold", "warm"):
                for tool in ("kujo", "baseline-kujo", "kujo-fd", "baseline-kujo-fd", "bfd"):
                    path = directory / f"waits-{tool}-{corpus}-{workers}-{cache}.txt"
                    calls = {}
                    for line in path.read_text().splitlines():
                        fields = line.split()
                        if fields and fields[-1] in {"getdents64", "open", "openat", "futex", "clone", "clone3"}:
                            calls[fields[-1]] = (float(fields[1]) * 1000, int(fields[3]))
                    if "getdents64" not in calls:
                        raise ValueError(f"missing directory trace: {path}")
                    def total(index, *names):
                        return sum(calls.get(n, (0, 0))[index] for n in names)
                    yield [corpus, tool, cache, workers, total(1, "clone", "clone3"),
                           total(1, "getdents64"), f'{total(0, "getdents64"):.3f}',
                           f'{total(0, "open", "openat"):.3f}', f'{total(0, "futex"):.3f}']


def render(previous, current, *, without_traces=False):
    old, new = measurements(previous), measurements(current)
    if old.keys() != new.keys():
        raise ValueError("qualification rows differ")
    losses = {key for key, row in old.items() if row[0] >= 0}
    remaining = {key for key, row in new.items() if row[0] >= 0}
    print(f"Of {len(losses)} previous losses, {len(losses - remaining)} now win. "
          f"{len(losses & remaining)} still lose and {len(remaining - losses)} previously winning rows now lose.\n")
    print("Previous and current gaps compare to Blood on each run's host. "
          "Paired gaps compare to the control on the current host. Negative gaps favor Kujo. "
          "CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.\n")
    detail = []
    for key, row in new.items():
        if key in losses or key in remaining:
            matrix, corpus, query, workers, name = key
            detail.append([matrix, corpus, query, name, workers,
                           *(f"{x * 1000:.6f}" for x in [old[key][0], *row[:3]]), *row[3:]])
    table(["Matrix", "Corpus", "Query", "Tool", "Workers", "Previous gap ms", "Gap ms",
           "Paired gap ms", "CPU ms", "Voluntary Δ", "Involuntary Δ", "Input blocks Δ"], detail, 4)
    if without_traces:
        print("\nOptional directory trace comparison omitted.")
        return
    print("\nSeparate traced runs. Syscall times sum across threads and include tracing overhead. "
          "Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.\n")
    table(["Corpus", "Tool", "Cache", "Workers", "Clone calls", "Directory reads",
           "Directory read ms", "Open ms", "Futex ms"], syscall_rows(current), 3)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("previous", type=Path)
    parser.add_argument("current", type=Path)
    parser.add_argument("--without-traces", action="store_true",
                        help="report loss transitions only for runs without syscall profiling")
    args = parser.parse_args()
    render(args.previous, args.current, without_traces=args.without_traces)
