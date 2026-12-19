"""Summarize standard Linux qualification passes without selecting a best run."""

import json
from pathlib import Path
import statistics
import sys


def summarize(reports):
    if len(reports) != 3:
        raise ValueError("expected the primary suite and both repeats")
    tools = ("before_kujo_rg", "kujo_rg", "bgrep", "before_kujo_grep", "kujo_grep")
    passes = []
    if any(report.get("stdout_sink") != reports[0].get("stdout_sink")
           or report.get("launch_order") != reports[0].get("launch_order") for report in reports):
        raise ValueError("mixed benchmark protocols")
    for report in reports:
        for key in ("kujo_commit", "candidate_profile", "tool_environment", "bgrep"):
            if report["metadata"][key] != reports[0]["metadata"][key]:
                raise ValueError(f"inconsistent {key}")
        if (report["warmups"], report["repetitions"]) != (2, 11):
            raise ValueError("unexpected sample counts")
        rows = {}
        for case in report["scenarios"]:
            name = case["name"]
            if name in rows or case.get("skipped") or any(case["deviations"].values()):
                raise ValueError(f"invalid comparison for {name}")
            medians = {}
            for tool in tools:
                samples = [sample["wall_ns"] for sample in case["samples"][tool]]
                if len(samples) != 11 or min(samples) <= 0:
                    raise ValueError(f"invalid timings for {name}/{tool}")
                median = statistics.median(samples)
                if median != case["summary"][tool]["median_wall_ns"]:
                    raise ValueError(f"incorrect median for {name}/{tool}")
                medians[tool] = median
            rows[name] = medians
        if len(rows) != 26 or (passes and rows.keys() != passes[0].keys()):
            raise ValueError("workload set changed")
        passes.append(rows)

    lines = [
        "## Standalone Kujo rg against Blood",
        reports[0].get("stdout_sink", "Unspecified output destination"),
        "",
        "| Pass | Prior wins | Wins | Saved ≥50% | Lost prior wins |",
        "| --- | ---: | ---: | ---: | --- |",
    ]
    for index, rows in enumerate(passes, 1):
        prior = sum(r["before_kujo_rg"] < r["bgrep"] for r in rows.values())
        wins = sum(r["kujo_rg"] < r["bgrep"] for r in rows.values())
        half = sum(2 * r["kujo_rg"] <= r["bgrep"] for r in rows.values())
        losses = [name for name, r in rows.items() if r["before_kujo_rg"] < r["bgrep"] <= r["kujo_rg"]]
        lines.append(f"| {index} | {prior} | {wins} | {half} | {', '.join(losses) or '—'} |")

    lines.extend([
        "",
        "Positive percentages mean less time. Pass 1 is primary. Ties count as losses.",
        "",
        "| Workload | Saved 1 | Saved 2 | Saved 3 |",
        "| --- | ---: | ---: | ---: |",
    ])
    for name in passes[0]:
        savings = [1 - rows[name]["kujo_rg"] / rows[name]["bgrep"] for rows in passes]
        lines.append(f"| {name} | " + " | ".join(f"{value:.2%}" for value in savings) + " |")
    lines.extend([
        "",
        "## Paired time saved against the baseline build",
        "",
        "Each row uses the median of three paired savings. The total uses the "
        "geometric mean of all 78 candidate/baseline time ratios per executable.",
        "",
        "| Workload | kujo grep | Kujo rg |",
        "| --- | ---: | ---: |",
    ])
    for name in passes[0]:
        savings = [
            statistics.median(1 - p[name][tool] / p[name]["before_" + tool] for p in passes)
            for tool in ("kujo_grep", "kujo_rg")
        ]
        lines.append(f"| {name} | {savings[0]:.2%} | {savings[1]:.2%} |")
    totals = [
        1 - statistics.geometric_mean(
            row[tool] / row["before_" + tool] for p in passes for row in p.values()
        )
        for tool in ("kujo_grep", "kujo_rg")
    ]
    lines.append(f"| **Overall** | {totals[0]:.2%} | {totals[1]:.2%} |")
    return "\n".join(lines)


if __name__ == "__main__":
    print(summarize([json.loads(Path(path).read_text()) for path in sys.argv[1:]]))
