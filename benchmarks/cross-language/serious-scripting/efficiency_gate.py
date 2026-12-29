"""Compare complete, checked campaigns. Run after site_snapshot.py."""

import csv
import math
from pathlib import Path
from statistics import median

from agents import prompts
from run import write_csv

PUBLIC = Path(__file__).resolve().parent / "output/share/public"


def keyed(rows):
    data = {(r["task"], r["language"]): r for r in rows}
    keys = {(p["task"], p["language"]) for p in prompts()}
    if data.keys() != keys or len(rows) != 50:
        raise ValueError("expected 25 unique task pairs")
    return data


def evaluate(comparison, original, current):
    scores, old, new = map(keyed, [comparison, original, current])
    for key, base in old.items():
        for field in ("input_sha256", "source_sha256", "expected_sha256", "samples"):
            if new[key][field] != base[field]:
                raise ValueError(f"incompatible {key} {field}")
    keys = [k for k in scores if k[1] == "kujo"]
    for metric in (
        "passed",
        "first",
        "retries",
        "retry_tokens",
        "agent_text",
        "agent_reasoning",
        "agent_output",
        "agent_total",
    ):
        before, after = [
            sum(int(scores[k][f"{period}_{metric}"]) for k in keys)
            for period in ("before", "after")
        ]
        if metric in ("first", "passed"):
            ok = after >= before
        else:
            ok = after <= before
        yield dict(
            metric=metric, before=before, after=after, status="pass" if ok else "review"
        )

    # Normalize per workload against its CPython control before taking the median.
    def ratios(run, metric):
        for task, lang in keys:
            k = float(run[task, lang][metric])
            p = float(run[task, "python"][metric])
            if not (0 < k < math.inf and 0 < p < math.inf):
                raise ValueError("invalid runtime measurement")
            yield k / p

    for metric in ("wall_ms", "rss_bytes"):
        before, after = [median(ratios(run, metric)) for run in (old, new)]
        yield dict(
            metric=metric + "_kujo_over_python",
            before=before,
            after=after,
            status="pass" if after <= 1.10 * before else "review",
        )


def read(file):
    with file.open(newline="") as stream:
        return list(csv.DictReader(stream))


if __name__ == "__main__":
    results = list(
        evaluate(
            read(PUBLIC / "comparison.csv"),
            read(PUBLIC / "archive/summary.csv"),
            read(PUBLIC / "summary.csv"),
        )
    )
    write_csv(PUBLIC / "gate.csv", results)
    for r in results:
        print(r["status"], r["metric"], r["before"], "->", r["after"])
    raise SystemExit(int(any(r["status"] != "pass" for r in results)))
