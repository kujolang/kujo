"""Seeded differential traces in bounded scripts below Kujo's parser limit."""

import random
import subprocess
import tempfile
from pathlib import Path
from measure import FLAGS
from verify import canonical, encode, json, reference


def cases():
    yield canonical(), 5, 93
    rng = random.Random(49531)
    for i in range(1000):
        n = 300 if i == 1 else rng.randrange(1, 46)
        mode = i % 8
        if mode == 1:
            yield [[v + 1] if v + 1 < n else [] for v in range(n)], 0, n - 1
            continue
        if mode < 5:
            g = [
                [
                    u
                    for u in (v - 5, v + 5, v - 1, v + 1)
                    if 0 <= u < n
                    and (abs(v - u) == 5 or v // 5 == u // 5)
                    and rng.random() >= (0, 0.0, 0.15, 0.75, 1)[mode]
                ]
                for v in range(n)
            ]
        else:
            g = [
                [u for u in range(n) if rng.random() < (0.03, 0.15, 0.8)[mode - 5]]
                for v in range(n)
            ]
        start = rng.randrange(n)
        yield g, start, start if i % 11 == 0 else rng.randrange(n)


def verify(binary, engines, tracks, native=None):
    graphs = list(cases())
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp) / "cases.kujo"
        for track in tracks:
            for offset in range(0, len(graphs), 25):
                script = Path(f"kujo/{track}.kujo").read_text()
                expected = []
                for graph, start, goal in graphs[offset : offset + 25]:
                    trace, path = reference(graph, start, goal)
                    lines = [f"{v} {p}" for v, p in trace] + [json.dumps(path)]
                    expected.extend(lines)
                    blank = [-1] * len(graph)
                    script += (
                        f"\nprint(solve({graph}, {blank}, {start}, {goal}, true))\n"
                    )
                    if native:
                        out = subprocess.check_output(
                            [native, "0", track],
                            input=encode(graph, start, goal, 0),
                            text=True,
                        )
                        assert out.splitlines()[:-2] == lines
                src.write_text(script)
                for engine in engines:
                    out = subprocess.check_output(
                        [binary, "run", *FLAGS[engine], src], text=True
                    )
                    assert out.splitlines() == expected, (engine, track, offset)
            print(track, len(graphs), "traces matched", engines, flush=True)
