"""Short diagnostic comparisons. These never enter the canonical history."""

import json
import random
import subprocess
import sys
import time
from pathlib import Path
from statistics import median
from measure import ROOT, FLAGS
from verify import canonical, program, reference, digest


def sources(graph, count):
    fixed = program("fixed", graph, 5, 93, count, 100)
    dynamic = program("dynamic-v1", graph, 5, 93, count, 100)
    yield "fixed", fixed
    yield "dynamic-frozen", dynamic
    yield "dynamic-tail", dynamic.replace("head < len(queue)", "head < tail")
    yield "dynamic-clean", program("dynamic", graph, 5, 93, count, 100)
    loop = "for v in edges[u] {"
    yield (
        "indexed",
        fixed.replace(
            loop,
            """let row := edges[u]
        mut j := 0
        while j < len(row) {
            let v := row[j]
            j += 1""",
        ),
    )
    offsets = [0]
    flat = []
    for row in graph:
        flat.extend(row)
        offsets.append(len(flat))
    for name, storage in [
        ("offsets", [offsets, flat]),
        (
            "padded",
            [
                list(map(len, graph)),
                [x for row in graph for x in row + [-1] * (4 - len(row))],
            ],
        ),
    ]:
        first, end = (
            ("offset[u]", "offset[u + 1]")
            if name == "offsets"
            else ("u * 4", "j + offset[u]")
        )
        yield (
            name,
            fixed.replace(f"let graph := {graph}", f"let graph := {storage}")
            .replace(
                "mut parent := blank",
                "let offset := edges[0]\n    let cells := edges[1]\n    mut parent := blank",
            )
            .replace(
                loop,
                f"""mut j := {first}
        let stop := {end}
        while j < stop {{
            let v := cells[j]
            j += 1""",
            ),
        )


def main(binaries):
    folder = ROOT / "variants" / str(time.time_ns())
    folder.mkdir(parents=True)
    graph = canonical()
    trace, route = reference(graph, 5, 93)
    n = 500
    cases = list(sources(graph, n))
    rng = random.Random(49531)
    results = {}
    for i in range(3):
        rng.shuffle(cases)
        for name, src in cases:
            path = folder / (name + ".kujo")
            path.write_text(src)
            for engine, flags in FLAGS.items():
                for b in binaries[:: 1 if i % 2 == 0 else -1]:
                    key = f"{b.name}-{engine}-{name}"
                    run = subprocess.run(
                        [b, "run", *flags, path], capture_output=True, text=True
                    )
                    (folder / f"{key}-{i}.out").write_text(run.stdout)
                    (folder / f"{key}-{i}.err").write_text(run.stderr)
                    run.check_returncode()
                    lines = run.stdout.splitlines()
                    assert (
                        lines[:-3] == [f"{a} {p}" for a, p in trace]
                        and json.loads(lines[-3]) == route
                    )
                    assert [int(line.split()[0]) for line in lines[-2:]] == [
                        len(route) * 100,
                        len(route) * n,
                    ]
                    results.setdefault(key, []).append(int(lines[-1].split()[1]))
    data = dict(
        binaries={b.name: digest(b) for b in binaries},
        warm=100,
        count=n,
        seed=49531,
        samples_ns=results,
        median_ns={k: median(v) for k, v in results.items()},
    )
    (folder / "summary.json").write_text(json.dumps(data, indent=2))
    print(folder)


if __name__ == "__main__":
    main([Path(b).resolve() for b in sys.argv[1:]])
