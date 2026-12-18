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


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("previous", type=Path)
    parser.add_argument("current", type=Path)
    args = parser.parse_args()
    try:
        render(args.previous, args.current)
    except (OSError, ValueError, TypeError, KeyError) as error:
        parser.error(str(error))
