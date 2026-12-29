"""Alternate exact binaries on the same unmodified script to isolate VM changes."""

import argparse
import json
import os
import signal
import tempfile
from pathlib import Path
from statistics import median
import run
from center_load import DEST, ENV, SIZES, fixture
from six_snapshot import OUT, PUBLIC, read, verify_runtime

RUNTIME = OUT / "center-runtime-flags"


def main(old):
    _, manifest = verify_runtime(RUNTIME)
    previous = json.loads((PUBLIC / "data.json").read_text())["manifest"]
    current = run.ROOT / "target/release/kujo"
    commands = {"before": old.resolve(), "after": current}
    for path, record in [(old, previous), (current, manifest)]:
        if run.digest(path.read_bytes()) != record["sha256"]["kujo"]:
            raise ValueError("runtime drift")
    source = run.HERE / "tasks/pairs.kujo"
    paired(
        {mode: [str(exe), "run", str(source)] for mode, exe in commands.items()},
        "pairs-control.csv",
    )


def paired(commands, file):
    samples = []
    cwd = Path.cwd()
    signal.signal(signal.SIGALRM, run.timeout)
    with tempfile.TemporaryDirectory() as tmp:
        try:
            os.chdir(tmp)
            for size in SIZES:
                raw, want = fixture("pairs", size)
                Path("input").write_bytes(raw)
                for cycle in range(-2, 10):
                    for pos, mode in enumerate(
                        list(commands)[:: 1 if cycle % 2 == 0 else -1]
                    ):
                        result = run.measure(commands[mode], ENV, want)
                        if Path("input").read_bytes() != raw:
                            raise ValueError("input changed")
                        samples.append(
                            dict(
                                level=size,
                                mode=mode,
                                round=cycle,
                                position=pos,
                                input_sha256=run.digest(raw),
                                **result,
                            )
                        )
        finally:
            os.chdir(cwd)
    DEST.mkdir(exist_ok=True)
    run.write_csv(DEST / file, samples)
    print(summarize(read(DEST / file)))


def summarize(rows):
    keys = {
        (n, mode, i)
        for n in SIZES
        for mode in ["before", "after"]
        for i in range(-2, 10)
    }
    results = []
    for n in SIZES:
        raw, want = fixture("pairs", n)
        digest = run.digest(raw)
        sample = {"level": n}
        for mode in ["before", "after"]:
            values = []
            for r in rows:
                if int(r["level"]) != n or r["mode"] != mode:
                    continue
                cycle = int(r["round"])
                keys.remove((n, mode, cycle))
                if (
                    int(r["position"]) != (cycle + (mode == "after")) % 2
                    or r["input_sha256"] != digest
                    or float(r["wall_ms"]) <= 0
                ):
                    raise ValueError("control drift")
                if cycle >= 0:
                    values.append(float(r["wall_ms"]))
            sample[mode] = median(values)
        results.append(sample)
    if keys or len(rows) != 96:
        raise ValueError("incomplete control")
    return results


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("previous", type=Path)
    main(parser.parse_args().previous)
