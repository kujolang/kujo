"""Render a direct VM vs AOT vs Rust confirmation from matched full receipts."""

import json
import sys
from pathlib import Path
from measure import stats
from render import render
from verify import digest
from statistics import median


def replay(folder):
    rows = json.loads((folder / "final.json").read_text())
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
        assert len(receipts) == 5
        engines[k + "-fixed"] = dict(stats(receipts), label=label)
    engines["llvm-fixed"] = engines.pop("aot-fixed")
    report = dict(
        native_final=True,
        round=8,
        name="confirmation",
        count=250000,
        samples=5,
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


if __name__ == "__main__":
    replay(Path(sys.argv[1]))
