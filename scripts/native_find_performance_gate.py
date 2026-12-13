#!/usr/bin/env python3
"""Check that both Kujo binaries have lower median wall time in every recorded bfd case."""

import argparse
import json
import math
from pathlib import Path


def check_report(path):
    report = json.loads(path.read_text())
    rows = report["reports"]
    if not report["complete"] or not rows:
        raise ValueError(f"{path}: incomplete benchmark report")
    wins = 0
    failures = []
    for row in rows:
        label = f'{row["corpus"]} / {row["workload"]} / {row["threads"]} workers'
        results = row["results"]
        if row["failures"]:
            failures.append(f"{label}: output or execution verification failed")
            continue
        for name in ("kujo", "kujo_fd"):
            if not {name, "bfd", "fd"} <= results.keys():
                failures.append(f"{label}: missing {name}, Blood bfd or fd result")
                continue
            actual, blood, oracle = (results[key] for key in (name, "bfd", "fd"))
            if actual["output"] != oracle["output"] or blood["output"] != oracle["output"]:
                failures.append(f"{label}: {name} or Blood bfd output differs from fd")
                continue
            candidate = actual["median"]["wall_s"]
            reference = blood["median"]["wall_s"]
            if not all(math.isfinite(value) and value > 0 for value in (candidate, reference)):
                failures.append(f"{label}: invalid wall time for {name} or Blood bfd")
            elif candidate < reference:
                wins += 1
            else:
                failures.append(
                    f"{label}: {name} {candidate * 1000:.3f} ms, Blood bfd {reference * 1000:.3f} ms"
                )
    return wins, len(rows) * 2, failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reports", type=Path, nargs="+")
    args = parser.parse_args()
    failed = False
    for path in args.reports:
        try:
            wins, total, failures = check_report(path)
        except (OSError, ValueError, TypeError, KeyError) as error:
            print(f"{path}: {error}")
            failed = True
            continue
        print(f"{path}: {wins}/{total} Kujo medians strictly below Blood bfd")
        for failure in failures:
            print(f"  {failure}")
        failed |= bool(failures)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
