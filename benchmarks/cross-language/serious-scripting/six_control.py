"""Alternate the two measured Kujo binaries, prebuilt Go and warm go run."""

import json
import os
import random
import signal
import tempfile
from pathlib import Path
from statistics import median

import run
from six_runtime import build_go, executable
from six_snapshot import OUT, PUBLIC


def summarize(samples, tasks):
    rows = []
    for task in tasks:
        row = {"task": task}
        for mode in ("before", "after", "go", "go_run"):
            group = [s for s in samples if s["task"] == task and s["mode"] == mode]
            if sorted(s["round"] for s in group) != list(range(-2, 10)):
                raise ValueError("unmatched control")
            row[mode] = median(s["wall_ms"] for s in group if s["round"] >= 0)
        rows.append(row)
    if len(samples) != len(rows) * 48:
        raise ValueError("unexpected control sample")
    return rows


def main():
    page = PUBLIC / "data.json"
    data = json.loads(page.read_text())
    go = executable("go")
    paths = {
        "before": OUT / "before-dot/kujo",
        "after": run.ROOT / "target/release/kujo",
    }
    for mode, campaign in [("before", data["before"]), ("after", data)]:
        binaries = campaign["manifest"]["sha256"]
        if (
            run.digest(paths[mode].read_bytes()) != binaries["kujo"]
            or run.digest(Path(go).read_bytes()) != binaries["go"]
        ):
            raise ValueError("toolchain drift")
        for r in campaign["rows"]:
            if r["language"] in ("kujo", "go"):
                source = run.HERE / "tasks" / (r["task"] + "." + r["language"])
                if run.digest(source.read_bytes()) != r["source_sha256"]:
                    raise ValueError("source changed")
    fixtures = dict(run.cases())
    held = dict(run.cases(2, 787))
    rng = random.Random(431)
    signal.signal(signal.SIGALRM, run.timeout)
    samples = []
    with tempfile.TemporaryDirectory() as tmp:
        wd = Path(tmp).resolve()
        env = dict(
            PATH=os.defpath, LC_ALL="C", TZ="UTC", PYTHONHASHSEED="0", PYTHONUTF8="1"
        )
        # Use the same local Go build cache as build_go, without changing it
        # between launches. The go run driver spawns a child, so use wall only.
        from_go = dict(
            env,
            GO111MODULE="off",
            CGO_ENABLED="0",
            GOPROXY="off",
            GOTOOLCHAIN="local",
            GOFLAGS="",
            GOCACHE=run.command(go, "env", "GOCACHE"),
        )
        jobs = {}
        for task in fixtures:
            src = run.HERE / "tasks" / task
            binary = wd / task
            build_go(go, src.with_suffix(".go"), binary)
            jobs[task] = {
                k: [str(p), "run", str(src.with_suffix(".kujo"))]
                for k, p in paths.items()
            }
            jobs[task]["go"] = [str(binary)]
            jobs[task]["go_run"] = [go, "run", str(src.with_suffix(".go"))]
        here = Path.cwd()
        try:
            os.chdir(wd)
            for cycle in range(-3, 10):
                tasks = list(fixtures)
                rng.shuffle(tasks)
                for task in tasks:
                    _, _, raw, expected = (held if cycle == -3 else fixtures)[task]
                    Path("input").write_bytes(raw)
                    modes = list(jobs[task])
                    offset = (list(fixtures).index(task) + cycle) % len(modes)
                    for pos, mode in enumerate(modes[offset:] + modes[:offset]):
                        m = run.measure(
                            jobs[task][mode],
                            from_go if mode == "go_run" else env,
                            expected,
                        )
                        if Path("input").read_bytes() != raw:
                            raise ValueError("fixture changed")
                        if cycle >= -2:
                            samples.append(
                                dict(
                                    task=task,
                                    mode=mode,
                                    round=cycle,
                                    position=pos,
                                    wall_ms=m["wall_ms"],
                                )
                            )
                print("control", cycle, flush=True)
        finally:
            os.chdir(here)
    data["control"] = summarize(samples, fixtures)
    run.write_csv(PUBLIC / "control.csv", samples)
    page.write_text(json.dumps(data, ensure_ascii=False))


if __name__ == "__main__":
    main()
