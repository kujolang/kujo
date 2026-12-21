"""Diagnostic workloads. Setup and verification stay outside each clock."""

import subprocess
import time
from measure import ROOT, FLAGS
from verify import canonical, program

SIZES = (8, 32, 99, 256, 1024, 10000, 100000)


def workloads():
    yield "func ident(v) { return v }"
    for size in SIZES:
        for mode in ("owned", "detach", "shared", "read", "pass"):
            n = min(2000, max(10, 1000000 // size)) if mode == "shared" else 2000
            pre = "let saved := a" if mode == "detach" else ""
            op = {
                "owned": "a[0] = i",
                "detach": "a[0] = i",
                "shared": "let b := a\na[0] = i\ntotal += b[0]",
                "read": "total += a[i % len(a)]",
                "pass": "total += len(ident(a))",
            }[mode]
            expected = dict(
                owned=n - 1,
                detach=n - 1,
                shared=(n - 1) * (n - 2) // 2,
                read=sum(i % size for i in range(n)),
                **{"pass": n * size},
            )[mode]
            result = "a[0]" if mode in ("owned", "detach") else "total"
            if mode == "detach":
                result += " + saved[0]"
            name = f"{mode}_{size}"
            yield f'''func {name}() {{
    mut a := range(0, {size})
    {pre}
    mut i := 0
    mut total := 0
    let begin := time_ns()
    while i < {n} {{
        {op}
        i += 1
    }}
    let elapsed := time_ns() - begin
    assert_equal({result}, {expected})
    print("{name} {n} " + str(elapsed))
}}
{name}()'''
    for name, op, expected in [
        ("counter", "total += 1", 2000),
        (
            "arithmetic",
            "total += ((i * 3 + 1) - i) % 11",
            sum((2 * i + 1) % 11 for i in range(2000)),
        ),
        ("branch", "if i < 500 && i != 0 { total += 1 }", 499),
        ("call", "total += ident(i)", 1999000),
        ("iterate", "for v in a { total += v }", 12000),
        ("push_reverse", "total += reverse(push(a, i))[0]", 1999000),
        ("nested", "total += nested[i % 2][1]", 4000),
        ("dict", 'total += map["a"]', 6000),
        ("text", 'total += contains("abcdef" + str(i), "bc")', 2000),
        ("json", 'total += parse_json("[1,2,3]")[2]', 6000),
    ]:
        yield f'''func check_{name}() {{
    let a := [1,2,3]
    let nested := [a,a]
    let map := {{"a":3}}
    mut i := 0
    mut total := 0
    let begin := time_ns()
    while i < 2000 {{
        {op}
        i += 1
    }}
    let elapsed := time_ns() - begin
    assert_equal(total, {expected})
    print("{name} 2000 " + str(elapsed))
}}
check_{name}()'''


def profile(binary, engines):
    folder = ROOT / "profiles" / str(time.time_ns())
    folder.mkdir(parents=True)
    source = folder / "operations.kujo"
    source.write_text("\n".join(workloads()))
    for engine in engines:
        cmd = [binary, "run", *FLAGS[engine]]
        with (folder / f"{engine}.txt").open("w") as log:
            subprocess.run([*cmd, source], stdout=log, check=True)
        if engine != "interpreter":
            for track in ["fixed", "dynamic"]:
                for n in [1, 101]:
                    path = folder / f"{engine}-{track}-{n}.kujo"
                    path.write_text(program(track, canonical(), 5, 93, n, 0))
                    with path.with_suffix(".out").open("w") as log:
                        subprocess.run(
                            [*cmd, "--measurements", path.with_suffix(".json"), path],
                            stdout=log,
                            check=True,
                        )
    print(folder)
