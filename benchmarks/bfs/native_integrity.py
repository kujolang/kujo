"""Out-of-band scaling, route consumption and sanitizer checks for LLVM."""

import json
import sys
import subprocess
import time
from native_sweep import EXPERIMENT, LLVM, build, sample
from verify import canonical, program, reference


def check(level):
    folder = EXPERIMENT / f"integrity-{level}-{time.time_ns()}"
    (folder / "raw").mkdir(parents=True)
    print(folder, flush=True)
    graph = canonical()
    trace, route = reference(graph, 5, 93)
    for n in (25000, 125000, 250000):
        cmd = build(folder, level, str(n), program("fixed", graph, 5, 93, n))
        sample(folder, "scale", n, cmd, trace, route, n)
    for i, (g, a, b) in enumerate(
        [
            (graph, 5, 93),
            ([r[::-1] for r in graph], 93, 5),
            ([[1, 2], [3], [1, 3], []], 0, 3),
        ]
    ):
        trace, route = reference(g, a, b)
        src = program("fixed", g, a, b, 101, 3)
        needle = "total = total + len(solve(edges, blank, start, goal, false))"
        assert src.count(needle) == 1
        src = src.replace(
            needle,
            """for v in solve(edges, blank, start, goal, false) {
            total = total * 3 + v
            while total >= 1000000007 { total = total - 1000000007 }
        }""",
        )
        cmd = build(folder, level, f"rolling{i}", src)
        text = subprocess.check_output(cmd, text=True)
        (folder / f"rolling{i}.out").write_text(text)
        lines = text.splitlines()
        assert (
            lines[:-3] == [f"{v} {p}" for v, p in trace]
            and json.loads(lines[-3]) == route
        )
        for count, line in zip([3, 101], lines[-2:]):
            value = 0
            for v in route * count:
                value = (value * 3 + v) % 1000000007
            assert int(line.split()[0]) == value
    subprocess.run(
        [
            LLVM / "llvm-dis",
            folder / f"l{level}-250000/program.bc",
            "-o",
            folder / "optimized.ll",
        ],
        check=True,
    )
    print("rolling route checks passed", flush=True)


if __name__ == "__main__":
    check(int(sys.argv[1]) if len(sys.argv) > 1 else 8)
