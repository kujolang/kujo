"""Replay the original timeout cases against both verified binaries on macOS."""

import json
import subprocess
import tempfile
import time
from statistics import median
from pathlib import Path

import run
from six_agents import completion
from six_grade import CMDS, FIXTURES, execute
from six_snapshot import OUT, PUBLIC, authoring, verify_runtime


def measure(binary, code, fixture):
    _, _, raw, expected = fixture
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp).resolve()
        src = work / "candidate.kujo"
        src.write_text(code)
        (work / "input").write_bytes(raw)
        start = time.perf_counter_ns()
        try:
            proc = execute([str(binary), *CMDS["kujo"][1:], str(src)], work)
        except subprocess.TimeoutExpired:
            return "timeout", ""
        elapsed = (time.perf_counter_ns() - start) / 1e6
        if proc.returncode or proc.stderr:
            raise ValueError("candidate failed")
        run.check(proc.stdout, expected)
        return "pass", round(elapsed, 3)


def summarize(rows):
    table = []
    for task, attempt in [("primes", 1), ("graph", 1), ("replay", 1), ("replay", 2)]:
        for scale in [1, 2]:
            record = dict(task=task, attempt=attempt, scale=scale)
            for label in ["before", "after"]:
                runs = [
                    r
                    for r in rows
                    if (r["task"], r["attempt"], r["scale"], r["binary"])
                    == (task, attempt, scale, label)
                ]
                if sorted(int(r["trial"]) for r in runs) != [1, 2, 3]:
                    raise ValueError("missing replay trial")
                times = [
                    float(r["ms"]) if r["outcome"] == "pass" else float("inf")
                    for r in runs
                ]
                record[label] = None if median(times) == float("inf") else median(times)
                record[label + "_passes"] = sum(r["outcome"] == "pass" for r in runs)
            table.append(record)
    return table


def main():
    previous = OUT / "before-five"
    authoring(previous / "six")
    bins = {"before": previous / "kujo", "after": Path(CMDS["kujo"][0])}
    for label, root in [("before", previous), ("after", OUT)]:
        _, manifest = verify_runtime(root / "six-runtime")
        if run.digest(bins[label].read_bytes()) != manifest["sha256"]["kujo"]:
            raise ValueError("wrong binary")
    rows = []
    for trial in range(3):
        for task, attempt in [
            ("primes", 1),
            ("graph", 1),
            ("replay", 1),
            ("replay", 2),
        ]:
            code = completion(previous / "six" / f"{task}-kujo-{attempt}.sol")[0]
            for i, fixtures in enumerate(FIXTURES):
                for label in list(bins)[:: (-1) ** (trial + i)]:
                    outcome, elapsed = measure(bins[label], code, fixtures[task])
                    row = dict(
                        task=task,
                        attempt=attempt,
                        scale=i + 1,
                        trial=trial + 1,
                        binary=label,
                        outcome=outcome,
                        ms=elapsed,
                        source_sha256=run.digest(code.encode()),
                    )
                    print(
                        task,
                        attempt,
                        i + 1,
                        trial + 1,
                        label,
                        outcome,
                        elapsed,
                        flush=True,
                    )
                    rows.append(row)
    page = PUBLIC / "data.json"
    data = json.loads(page.read_text())
    for label, campaign in [("before", data["before"]), ("after", data)]:
        if (
            run.digest(bins[label].read_bytes())
            != campaign["manifest"]["sha256"]["kujo"]
        ):
            raise ValueError("dashboard binary mismatch")
    data["replays"] = summarize(rows)
    run.write_csv(PUBLIC / "replay.csv", rows)
    page.write_text(json.dumps(data, ensure_ascii=False))


if __name__ == "__main__":
    main()
