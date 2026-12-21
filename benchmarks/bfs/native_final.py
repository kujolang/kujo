"""Render a direct VM vs AOT vs Rust confirmation from matched full receipts."""

import json
import sys
from pathlib import Path
from measure import stats
from render import render
from verify import digest
from statistics import median
import time


def replay(folder):
    rows = json.loads((folder / "final.json").read_text())
    count = len(rows["aot"])
    assert count >= 5 and count % 2 == 1
    engines = {}
    for k, label in [
        ("vm", "1.10.0  /  default VM"),
        ("aot", "1.10.0  /  experimental LLVM"),
        ("rust", "1.96.0  /  opt-level 3"),
    ]:
        receipts = []
        for i, ns in enumerate(rows[k]):
            path = folder / "raw" / f"{k}-fixed-{i}.json"
            rec = json.loads(path.read_text())
            assert (
                digest(path.with_suffix(".out")) == rec["stdout_sha256"]
                and rec["ns"] == ns
                and rec["identity"]["count"] == 250000
            )
            receipts.append(rec)
        assert len(receipts) == count
        engines[k + "-fixed"] = dict(stats(receipts), label=label)
    engines["llvm-fixed"] = engines.pop("aot-fixed")
    report = dict(
        native_final=True,
        round=rows.get("level", 8),
        name="confirmation",
        count=250000,
        samples=count,
        comparison=dict(
            baseline_speedup=median(rows["vm"]) / median(rows["aot"]),
            paired_speedup=median(x / y for x, y in zip(rows["vm"], rows["aot"])),
            previous_round_speedup=None,
            rust_time_ratio=median(rows["aot"]) / median(rows["rust"]),
        ),
        implementations=engines,
    )
    out = folder / "confirmation"
    out.mkdir(exist_ok=True)
    (out / "benchmark.json").write_text(json.dumps(report, indent=2))
    render(out, report, comparison=report)


def confirm(level):
    from native_sweep import EXPERIMENT, NAMES, RUST, sample, save
    from measure import measure
    from verify import canonical, reference, program
    from runner import dashboard

    graph = canonical()
    trace, route = reference(graph, 5, 93)
    folder = EXPERIMENT / f"controls-{time.time_ns()}"
    (folder / "raw").mkdir(parents=True)
    print(folder, flush=True)
    results = {"level": level}
    # Keep both native implementations adjacent, alternate order including
    # the VM and compare the original standalone build in the same block.
    for i in range(7):
        for key in ["vm", "previous", "aot", "rust"][:: 1 if i % 2 == 0 else -1]:
            if key in ("previous", "aot"):
                n = 8 if key == "previous" else level
                parent = EXPERIMENT / f"round-{n:03}-{NAMES[n]}"
                src = parent / f"l{n}-fixed.kujo"
                binary = parent / f"l{n}-fixed/program"
                original = json.loads((parent / "benchmark.json").read_text())
                assert (
                    digest(binary)
                    == original["implementations"]["llvm-fixed"]["binary_sha256"]
                )
                assert src.read_text() == program("fixed", graph, 5, 93, 250000)
                rec = sample(
                    folder, key + "-fixed", i, [str(binary)], trace, route, 250000
                )
            else:
                rec = measure(
                    folder,
                    key,
                    EXPERIMENT.parent / "third" if key == "vm" else RUST,
                    key,
                    "fixed",
                    i,
                )
            results.setdefault(key, []).append(rec["ns"])
    save(folder / "final.json", results)
    replay(folder)
    dashboard()
    print({k: median(v) for k, v in results.items() if k != "level"})


if __name__ == "__main__":
    if sys.argv[1] == "--confirm":
        confirm(int(sys.argv[2]))
    else:
        replay(Path(sys.argv[1]))
