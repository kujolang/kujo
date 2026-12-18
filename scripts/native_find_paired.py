#!/usr/bin/env python3
"""Compare ordinary Find builds on one host and revisit all earlier losses."""

import argparse
from pathlib import Path

from native_find_history import trial
from native_find_scorecard import TOOLS, table


def summarize(rows):
    # Each pair is (candidate minus Blood, candidate minus control).
    # Use unrounded seconds. The sign of the difference gives control vs Blood.
    gained = lost = shared = ahead = 0
    for gap, delta, *_ in rows:
        win = gap < 0
        control_win = gap < delta
        gained += win and not control_win
        lost += control_win and not win
        shared += not (win or control_win)
        ahead += delta < 0
    wins = len(rows) - shared - lost
    return [len(rows), wins, wins - gained + lost, gained, lost, shared, ahead]


def render(previous, current):
    old_id, old_signature, old, _ = trial(previous)
    run_id, signature, rows, ranges = trial(current)
    if old_id == run_id or signature != old_signature or rows.keys() != old.keys():
        raise ValueError("expected distinct runs with identical workloads and oracles")
    print(f"Run {run_id} against its same-host control. Gains and losses count "
          "changes of strict outcome against Blood. Both lost includes ties. "
          "Ahead counts candidate medians faster than control regardless of Blood.\n")
    groups = []
    for _, tool in TOOLS[:2]:
        for cache in ("warm", "cold"):
            for threads in (1, 8):
                cases = [row for (matrix, _, _, workers, name), row in rows.items()
                         if name == tool and matrix.endswith(cache) and workers == threads]
                groups.append([tool, cache, threads, *summarize(cases)])
    groups.append(["Total", "", "", *summarize(list(rows.values()))])
    table(["Tool", "Cache", "Workers", "Cases", "Wins", "Control wins",
           "Gains", "Losses", "Both lost", "Ahead"], groups, 2)

    print(f"\nEvery loss from run {old_id} revisited on run {run_id}. "
          "Gaps are median milliseconds relative to Blood on each host. "
          "Negative values favor Kujo. Separated means every candidate "
          "sample was slower than the slowest Blood sample on the current host.\n")
    details = []
    for key, (prior, *_) in old.items():
        if prior < 0:
            continue
        gap, delta = rows[key][:2]
        low, _, _, high = ranges[key]
        details.append([*key, *(f"{t * 1000:.6f}" for t in (prior, gap - delta, gap)),
                        "win" if gap < 0 else "loss", "yes" if low > high else "no"])
    table(["Matrix", "Corpus", "Query", "Workers", "Tool", "Previous gap",
           "Control gap", "Candidate gap", "Outcome", "Separated"], details, 5)


def controls(directories):
    """Track one control revision across independent workflow runs."""
    revisions = {(d / "baseline-revision.txt").read_text().strip() for d in directories}
    if len(directories) < 2 or len(revisions) != 1 or not next(iter(revisions)):
        raise ValueError("expected multiple runs with one control revision")
    runs = [trial(d) for d in directories]
    ids = [run[0] for run in runs]
    _, signature, rows, _ = runs[0]
    if len(set(ids)) != len(ids) or any(
            sig != signature or gaps.keys() != rows.keys() for _, sig, gaps, _ in runs):
        raise ValueError("expected distinct runs with identical workloads and oracles")
    print(f"Control {revisions.pop()} rebuilt on each host. Columns show control "
          "minus Blood in milliseconds. Positive values and ties count as losses. "
          "Rows with no losses are omitted. Counts use unrounded times.\n")
    losses = []
    for key in rows:
        gaps = [data[key][0] - data[key][1] for _, _, data, _ in runs]
        count = sum(gap >= 0 for gap in gaps)
        if count:
            losses.append([*key, count, *(f"{gap * 1000:.6f}" for gap in gaps)])
    losses.sort(key=lambda row: -row[5])
    table(["Matrix", "Corpus", "Query", "Workers", "Tool", "Losses", *map(str, ids)],
          losses, 5)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--controls", action="store_true")
    parser.add_argument("directories", nargs="+", type=Path)
    args = parser.parse_args()
    try:
        if args.controls:
            controls(args.directories)
        elif len(args.directories) == 2:
            render(*args.directories)
        else:
            parser.error("expected previous and current runs")
    except (OSError, ValueError, TypeError, KeyError) as error:
        parser.error(str(error))
