"""Alternate complete short VM probes and retain raw paired samples."""

import json
import subprocess
import sys
import time
from statistics import median
from pathlib import Path
from measure import ROOT
from micro import workloads
from verify import digest


def run(control, candidate, repeat=1):
    directory = ROOT / "paired" / str(time.time_ns())
    directory.mkdir(parents=True)
    src = directory / "controls.kujo"
    src.write_text(
        "\n".join(workloads())
        + """
func local_access(count) {
    mut items := range(0, 1024)
    let copy := items
    mut i := 0
    mut total := 0
    let begin := time_ns()
    while i < count {
        let j := i % 1024
        items[j] = i
        total += items[j]
        i += 1
    }
    let elapsed := time_ns() - begin
    assert_equal(total, 4999950000)
    assert_equal(copy[0], 0)
    print("local_access 100000 " + str(elapsed))
}
local_access(100000)
"""
    )
    if repeat > 1:
        names = [
            line
            for line in src.read_text().splitlines()
            if line.startswith("check_") and line.endswith("()")
        ]
        with src.open("a") as script:
            script.write("\n".join(names * (repeat - 1)) + "\n")
    results = {}
    for i in range(9):
        pair = {}
        for label, binary in [("control", control), ("candidate", candidate)][
            :: 1 if i % 2 == 0 else -1
        ]:
            out = subprocess.check_output([binary, "run", src], text=True)
            (directory / f"{i}-{label}.txt").write_text(out)
            groups = {}
            for name, n, ns in map(str.split, out.splitlines()):
                groups.setdefault(name, []).append(int(ns) / int(n))
            pair[label] = {name: median(values) for name, values in groups.items()}
        assert pair["control"].keys() == pair["candidate"].keys()
        for key, value in pair["control"].items():
            results.setdefault(key, []).append(value / pair["candidate"][key])
    ratios = {k: median(v) for k, v in results.items()}
    (directory / "comparison.json").write_text(
        json.dumps(
            dict(
                control=digest(control),
                candidate=digest(candidate),
                paired_ratios=results,
                medians=ratios,
            ),
            indent=2,
        )
    )
    print(directory, ratios)


if __name__ == "__main__":
    run(*map(Path, sys.argv[1:3]), repeat=int(sys.argv[3]) if len(sys.argv) > 3 else 1)
