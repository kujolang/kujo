#!/usr/bin/env python3
"""Check that both Kujo binaries have lower median wall time in every recorded bfd case."""

import argparse
import json
import math
from pathlib import Path


QUALIFICATION_SEARCHES = {
    "default", "all", "extension", "regex", "metadata", "sorted",
    "traversal-only", "first", "startup",
}
QUALIFICATION_THROUGHPUT = {"default", "all", "extension", "traversal-only"}
WARM = "warm after verification"
COLD = "cold-cache command before each trial"
PRODUCTION_CORPORA = {"linux-6.12", "kubernetes-v1.32.0"}


def require_qualification_matrix(paths):
    synthetic = {"kujo-source", "generated-30000"}
    require_matrix(paths, [
        (WARM, synthetic, QUALIFICATION_SEARCHES),
        (COLD, synthetic, QUALIFICATION_SEARCHES),
        (WARM, {"generated-1000000"}, QUALIFICATION_THROUGHPUT),
    ], "provide the warm, cold, and million-entry qualification reports in order")


def require_production_matrix(paths):
    require_matrix(paths, [
        (WARM, PRODUCTION_CORPORA, QUALIFICATION_SEARCHES),
        (COLD, PRODUCTION_CORPORA, QUALIFICATION_SEARCHES),
    ], "provide the warm and cold production-tree qualification reports in order")


def require_wide_frontier_matrix(paths):
    wide = {"generated-wide-16384"}
    require_matrix(paths, [
        (WARM, wide, QUALIFICATION_THROUGHPUT),
        (COLD, wide, QUALIFICATION_THROUGHPUT),
    ], "provide the warm and cold wide-frontier qualification reports in order")


def require_matrix(paths, specs, count_error):
    if len(paths) != len(specs):
        raise ValueError(count_error)
    for path, (cache, corpora, jobs) in zip(paths, specs):
        report = json.loads(path.read_text())
        if report["cache"] != cache:
            raise ValueError(f"{path}: expected {cache!r}, got {report['cache']!r}")
        expected = {(corpus, job, threads) for corpus in corpora for job in jobs for threads in (1, 8)}
        rows = [(row["corpus"], row["workload"], row["threads"]) for row in report["reports"]]
        if len(rows) != len(set(rows)):
            raise ValueError(f"{path}: duplicate qualification cases")
        missing, extra = expected - set(rows), set(rows) - expected
        if missing or extra:
            raise ValueError(f"{path}: missing cases {sorted(missing)!r}, extra cases {sorted(extra)!r}")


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
    matrix = parser.add_mutually_exclusive_group()
    matrix.add_argument("--require-qualification-matrix", action="store_true",
                        help="Require the complete warm, cold, and million-entry CI reports in order")
    matrix.add_argument("--require-production-matrix", action="store_true",
                        help="Require the complete warm and cold Linux and Kubernetes reports in order")
    matrix.add_argument("--require-wide-frontier-matrix", action="store_true",
                        help="Require the complete warm and cold wide-frontier reports in order")
    args = parser.parse_args()
    try:
        if args.require_qualification_matrix:
            require_qualification_matrix(args.reports)
        elif args.require_production_matrix:
            require_production_matrix(args.reports)
        elif args.require_wide_frontier_matrix:
            require_wide_frontier_matrix(args.reports)
    except (OSError, ValueError, TypeError, KeyError) as error:
        parser.error(str(error))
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
