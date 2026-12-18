#!/usr/bin/env python3
"""Track strict losses across ordinary Find trials without pooling timings."""

import argparse
import json
import math
from pathlib import Path
from statistics import median

from native_find_scheduling import measurements
from native_find_scorecard import MATRICES, TOOLS, table


def samples(arm):
    times = [sample["wall_s"] for sample in arm["samples"]]
    if not times or any(not math.isfinite(t) or t <= 0 for t in times):
        raise ValueError("missing or invalid elapsed time")
    if median(times) != arm["median"]["wall_s"]:
        raise ValueError("reported median differs from samples")
    return times


def trial(directory):
    gaps = measurements(directory)  # Require all seven matrices and verified output.
    if (directory / "build-features.txt").read_text().splitlines() != ["--features", "find-fd"]:
        raise ValueError(f"{directory}: expected ordinary find-fd build")
    run = json.loads((directory / "run.json").read_text())
    if run["head_sha"] != (directory / "revision.txt").read_text().strip():
        raise ValueError(f"{directory}: revision mismatch")
    signature = {}
    ranges = {}
    for matrix, filename in MATRICES:
        for row in json.loads((directory / filename).read_text())["reports"]:
            case = (matrix, row["corpus"], row["workload"], row["threads"])
            signature[case] = {
                tool: args[1:] for tool, args in row["commands"].items()
            }
            blood = samples(row["results"]["bfd"])
            for tool, name in TOOLS[:2]:
                times = samples(row["results"][tool])
                control = samples(row["results"]["baseline_" + tool])
                if len(times) != len(blood) or len(control) != len(blood):
                    raise ValueError(f"{case}: unequal sample counts")
                ranges[(*case, name)] = (min(times), max(times), min(blood), max(blood))
    if ranges.keys() != gaps.keys():
        raise ValueError("inconsistent trial rows")
    return run["id"], ((directory / "oracle-checksums.txt").read_text(), signature), gaps, ranges


def render(directories):
    runs = [trial(directory) for directory in directories]
    if len({run[0] for run in runs}) != len(runs):
        raise ValueError("duplicate workflow run")
    if any(run[1] != runs[0][1] for run in runs):
        raise ValueError("oracle checksums, workloads or command arguments changed")
    print("Strict median wins by workflow run. Trial builds and hosts vary. "
          "Loss frequency describes recurrence, not a confidence estimate.\n")
    summary = []
    for run_id, _, gaps, ranges in runs:
        wins = [sum(key[-1] == name and row[0] < 0 for key, row in gaps.items())
                for _, name in TOOLS[:2]]
        separated = sum(low > blood_high for low, _, _, blood_high in ranges.values())
        summary.append([run_id, *wins, sum(wins), len(gaps) - sum(wins), separated])
    table(["Run", "kujo find", "Kujo fd", "Total wins", "Losses",
           "Losses with every sample slower"], summary, 1)
    print("\nLatest losses in milliseconds. Tied medians count as losses. "
          "A negative paired gap favors the candidate. Ranges include all samples.\n")
    _, _, gaps, ranges = runs[-1]
    detail = []
    for key, (gap, paired, *_) in gaps.items():
        if gap < 0:
            continue
        failures = sum(run[2][key][0] >= 0 for run in runs)
        detail.append([*key, failures, *(f"{t * 1000:.4f}" for t in (gap, paired, *ranges[key]))])
    detail.sort(key=lambda row: -row[5])
    table(["Matrix", "Corpus", "Query", "Workers", "Tool", "Runs lost", "Gap",
           "Paired gap", "Min", "Max", "Blood min", "Blood max"], detail, 5)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directories", type=Path, nargs="+", help="oldest to newest")
    try:
        render(parser.parse_args().directories)
    except (OSError, ValueError, TypeError, KeyError) as error:
        parser.error(str(error))
