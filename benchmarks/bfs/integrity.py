"""Separate graph variation, complete-route consumption and scaling controls."""

import subprocess
import time
from measure import ROOT, FLAGS, measure
from verify import canonical, reference, encode, program, json


def rolling(route, count):
    result = 0
    for _ in range(count):
        for v in route:
            result = (result * 131 + v) % 1000000007
    return result


def check(binary, native, engines, scale=False, cpu=None):
    directory = ROOT / "integrity" / str(time.time_ns())
    directory.mkdir(parents=True)
    rust = directory / "rolling"
    subprocess.run(
        [
            "rustc",
            "-C",
            "opt-level=3",
            "--cfg",
            "integrity",
            "native/bfs.rs",
            "-o",
            rust,
        ],
        check=True,
    )
    graph = canonical()
    for variant, (g, start, goal) in enumerate(
        [
            (graph, 5, 93),
            ([row[::-1] for row in graph], 93, 5),
            ([[1, 2], [3], [1, 3], []], 0, 3),
        ]
    ):
        trace, route = reference(g, start, goal)
        for track in ["fixed", "dynamic"]:
            source = program(track, g, start, goal, 101, 3)
            line = "total = total + len(solve(edges, blank, start, goal, false))"
            assert source.count(line) == 1
            source = source.replace(
                line,
                """for v in solve(edges, blank, start, goal, false) {
            total = (total * 131 + v) % 1000000007
        }""",
            )
            path = directory / f"{track}-{variant}.kujo"
            path.write_text(source)
            commands = {e: [binary, "run", *FLAGS[e], path] for e in engines}
            commands["rust"] = [rust, "3", track]
            for engine, cmd in commands.items():
                out = subprocess.check_output(
                    cmd, input=encode(g, start, goal, 101), text=True
                )
                (directory / f"{path.stem}-{engine}.out").write_text(out)
                lines = out.splitlines()
                assert lines[:-3] == [f"{v} {p}" for v, p in trace]
                assert json.loads(lines[-3]) == route
                assert [int(x.split()[0]) for x in lines[-2:]] == [
                    rolling(route, n) for n in (3, 101)
                ]
    if scale:
        for n in (25000, 125000, 250000):
            for engine in [*engines, "rust"]:
                measure(
                    directory,
                    engine,
                    native if engine == "rust" else binary,
                    engine,
                    "fixed",
                    n,
                    n,
                    1000,
                    cpu,
                )
    print(directory)
