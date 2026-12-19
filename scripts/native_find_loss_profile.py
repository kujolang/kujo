#!/usr/bin/env python3
"""Report resource differences for strict losses without rescoring a run."""

import argparse
import json
from pathlib import Path

from native_find_history import trial
from native_find_scheduling import serial_times
from native_find_scorecard import MATRICES, TOOLS, table


def compare(arm, blood, workers, workload):
    # serial_times checks raw samples and recomputes CPU per observation.
    # Summed CPU remains meaningful for pools, elapsed minus CPU does not.
    a, b = serial_times(arm), serial_times(blood)
    rounds = list(zip(arm["samples"], blood["samples"], strict=True))
    ahead = sum(left["wall_s"] < right["wall_s"] for left, right in rounds)
    residual = a[3] - b[3] if workers == 1 and workload != "sorted" else None
    return a[0] - b[0], a[1] - b[1], residual, f"{ahead}/{len(rounds)}"


def render(directory):
    run_id, _, rows, _ = trial(directory)
    details = []
    summary = {}
    for matrix, filename in MATRICES:
        for report in json.loads((directory / filename).read_text())["reports"]:
            workload, workers = report["workload"], report["threads"]
            results = report["results"]
            for tool, label in TOOLS[:2]:
                key = (matrix, report["corpus"], workload, workers, label)
                gap, _, _, voluntary, involuntary, inputs = rows[key]
                if gap < 0:
                    continue
                elapsed, cpu, residual, rounds = compare(
                    results[tool], results["bfd"], workers, workload)
                if elapsed != gap:
                    raise ValueError("inconsistent elapsed gap")
                counters = summary.setdefault((matrix.split()[-1], workers), [0, 0, 0, 0])
                counters[0] += 1
                counters[1] += cpu < 0
                counters[2] += inputs < 0
                counters[3] += rounds.startswith("0/")
                details.append([*key, f"{1000 * elapsed:.6f}", f"{1000 * cpu:.6f}",
                                "—" if residual is None else f"{1000 * residual:.6f}",
                                voluntary, involuntary, inputs, rounds])
    print(f"Run {run_id}. All strict losses including ties. Lower CPU and fewer "
          "input blocks compare each losing command with Blood. Round wins compare "
          "elapsed times at the same repetition index and never affect scoring.\n")
    table(["Cache", "Workers", "Losses", "Lower CPU", "Fewer input blocks",
           "Zero round wins"], [[*k, *summary[k]] for k in sorted(summary)], 1)
    print("\nDeltas are Kujo minus Blood. CPU sums user and system time within "
          "each sample. Residual is elapsed minus CPU within each sample, shown "
          "only for serial commands outside pipelines. It includes scheduling "
          "and I/O waits. Independent medians need not add up. Context switches "
          "and input blocks come from process resource counters.\n")
    table(["Matrix", "Corpus", "Workload", "Workers", "Tool", "Elapsed ms",
           "CPU ms", "Residual ms", "Voluntary", "Involuntary", "Input blocks",
           "Round wins"], details, 5)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    try:
        render(parser.parse_args().directory)
    except (OSError, ValueError, KeyError, TypeError) as error:
        parser.error(str(error))
