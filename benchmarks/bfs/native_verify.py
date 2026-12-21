"""Exercise generic ownership, invalid indices and varied traces outside timing."""

from pathlib import Path
import json
import subprocess
import sys
import time
from native_sweep import build, EXPERIMENT
from parity import cases
from verify import reference

PROGRAM = """
func swap(a) {
    mut copy := a
    copy[-1] = copy[0]
    return copy
}
func sum(a) {
    mut n := 0
    for i in a { n = n + i }
    return n
}
func first(a) {
    for x in a { if x > 0 { return x } }
    return -1
}
mut xs := [1,2,3]
let ys := xs
let nested := [xs,ys]
for n in xs {
    xs[0] = n
    xs = push(xs, xs[0])
}
print(xs)
print(ys)
print(swap(ys))
print(nested[0])
xs = reverse(xs)
print(xs)
print(sum(xs))
print(first([]))
print(first([-2,3]))
mut count := 0
while count < 10000 { count += 1 }
print(count)
"""


def verify(level, full):
    root = EXPERIMENT / f"validation-{level}-{time.time_ns()}"
    root.mkdir(parents=True)
    print(root, flush=True)
    source = root / "check.kujo"
    source.write_text(PROGRAM)
    expected = subprocess.check_output(
        [EXPERIMENT.parent / "third", "run", source], text=True
    )
    cmd = build(root, level, "aliases", PROGRAM)
    output = subprocess.check_output(cmd, text=True)
    assert output == expected, (output, expected)
    (root / "aliases.out").write_text(output)
    for index, (expr, msg) in enumerate(
        [
            ("print([1][1])", "Index out of bounds"),
            ("mut z := [2] z[-2] = 9", "Index out of bounds"),
            ("print(9223372036854775807 + 1)", "Integer overflow"),
            ("print((-9223372036854775807 - 1) - 1)", "Integer overflow"),
        ]
    ):
        cmd = build(root, level, f"failure{index}", expr)
        run = subprocess.run(cmd, capture_output=True, text=True)
        assert run.returncode == 4 and msg in run.stderr, run
        (root / f"failure{index}.err").write_text(run.stderr)
    graphs = list(cases())[: 1001 if full else 12]
    for track in ["fixed", "dynamic"]:
        for pos in range(0, len(graphs), 25):
            src = Path(f"kujo/{track}.kujo").read_text().split("func batch(")[0]
            lines = []
            for edges, start, goal in graphs[pos : pos + 25]:
                trace, path = reference(edges, start, goal)
                lines.extend([f"{a} {b}" for a, b in trace] + [json.dumps(path)])
                src += f"\nprint(solve({edges}, {[-1] * len(edges)}, {start}, {goal}, true))\n"
            cmd = build(root, level, f"{track}{pos}", src)
            text = subprocess.check_output(cmd, text=True)
            (root / f"{track}{pos}.out").write_text(text)
            assert text.splitlines() == lines, (track, pos)
        print(track, len(graphs), "passed", flush=True)


if __name__ == "__main__":
    verify(int(sys.argv[1]), "--full" in sys.argv)
