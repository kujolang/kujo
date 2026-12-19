#!/usr/bin/env python3
"""Render the complete ordinary Linux qualification as paired wall-time tables."""

import argparse
import json
import math
from pathlib import Path

from native_find_performance_gate import (
    require_production_matrix,
    require_qualification_matrix,
    require_wide_frontier_matrix,
)

MATRICES = [
    ("Synthetic warm", "linux-warm.json"),
    ("Synthetic cold", "linux-cold.json"),
    ("Million entries warm", "linux-million-warm.json"),
    ("Production warm", "real-warm.json"),
    ("Production cold", "real-cold.json"),
    ("Wide frontier warm", "wide-frontier-warm.json"),
    ("Wide frontier cold", "wide-frontier-cold.json"),
]
TOOLS = [
    ("kujo", "kujo find"),
    ("kujo_fd", "Kujo fd"),
    ("baseline_kujo", "Paired kujo find"),
    ("baseline_kujo_fd", "Paired Kujo fd"),
    ("bfd", "Blood bfd"),
    ("fd", "Upstream fd"),
    ("find", "Platform find"),
]


def read_matrix(path):
    report = json.loads(path.read_text())
    if not report["complete"]:
        raise ValueError(f"{path}: benchmark did not complete")
    for row in report["reports"]:
        key = (row["corpus"], row["workload"], row["threads"])
        if row["failures"]:
            raise ValueError(f"{path}: failed verification for {key}")
        results = row["results"]
        oracle = results["fd"]["output"]
        times = {}
        for tool, _ in TOOLS:
            if tool == "find" and tool not in results:
                continue
            result = results[tool]
            if result["output"] != oracle:
                raise ValueError(f"{path}: {tool} output differs from fd for {key}")
            time = result["median"]["wall_s"]
            if not math.isfinite(time) or time <= 0:
                raise ValueError(f"{path}: invalid {tool} median for {key}")
            times[tool] = time
        yield key, times


def table(headers, rows, first_numeric):
    print("| " + " | ".join(headers) + " |")
    print("| " + " | ".join("---" if i < first_numeric else "---:" for i, _ in enumerate(headers)) + " |")
    for row in rows:
        print("| " + " | ".join(map(str, row)) + " |")


def render(directory):
    paths = [directory / filename for _, filename in MATRICES]
    require_qualification_matrix(paths[:3])
    require_production_matrix(paths[3:5])
    require_wide_frontier_matrix(paths[5:])
    matrices = [list(read_matrix(path)) for path in paths]

    labels = [label for _, label in TOOLS]
    competitors = [tool for tool, _ in TOOLS[:4]]
    summary, detail = [], []
    for (matrix, _), rows in zip(MATRICES, matrices):
        wins = [
            sum(times[tool] < times["bfd"] for _, times in rows)
            for tool in competitors
        ]
        summary.append([matrix, *(f"{value}/{len(rows)}" for value in wins)])
        for key, times in rows:
            cells = [
                f"{times[tool] * 1000:.3f}" if tool in times else "—"
                for tool, _ in TOOLS
            ]
            detail.append([matrix, *key, *cells])

    table(["Strict wins against Blood", *labels[:4]], summary, first_numeric=1)
    print()
    table(
        ["Matrix", "Corpus", "Workload", "Workers", *(f"{label} (ms)" for label in labels)],
        detail,
        first_numeric=3,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("qualification_directory", type=Path)
    args = parser.parse_args()
    try:
        render(args.qualification_directory)
    except (OSError, ValueError, TypeError, KeyError) as error:
        parser.error(str(error))
