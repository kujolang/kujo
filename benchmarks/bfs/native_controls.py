"""Matched controls after the eight cumulative experimental builds."""

import os
from pathlib import Path
import subprocess
from statistics import median
import time
from native_sweep import EXPERIMENT, LLVM, sample, save, RUST
from measure import measure
from verify import canonical, reference, digest


def controls(generic, vm):
    graph = canonical()
    trace, path = reference(graph, 5, 93)
    folder = EXPERIMENT / f"controls-{time.time_ns()}"
    (folder / "raw").mkdir(parents=True)
    print(folder, flush=True)
    runtime = Path("../../src/bin/kujo-llvm/runtime.c").read_text()
    assert runtime.count("#if LEVEL >= 1") == 1
    (folder / "automatic.c").write_text(runtime.replace("#if LEVEL >= 1", "#if 0"))
    jobs = {}
    for track in ["fixed", "dynamic"]:
        original = EXPERIMENT / f"round-008-aot/l8-{track}"
        src = original.with_suffix(".kujo")
        assert digest(src) == digest(EXPERIMENT / f"round-001-index/l0-{track}.kujo")
        jobs[track] = {}
        for label, emitter in [("all", os.environ["KUJO_LLVM"]), ("generic", generic)]:
            mod = folder / f"{track}-{label}.ll"
            raw = subprocess.check_output([emitter, "--allow-clock", "8", src])
            if label == "all":
                assert raw == (original / "source.ll").read_bytes()
            assert (b"call i64 @ka_cells" in raw) == (label == "all")
            mod.write_bytes(
                b"".join(
                    line
                    for line in (original / "target.ll").read_bytes().splitlines(True)
                    if line.startswith(b"target ")
                )
                + raw
            )
            for inline in (True, False):
                key = label if inline else label + "-auto"
                dest = folder / f"{track}-{key}"
                dest.mkdir()

                def call(*args):
                    subprocess.run([LLVM / args[0], *args[1:]], check=True)

                lib = original / "runtime.bc"
                if not inline:
                    lib = dest / "auto.bc"
                    call(
                        "clang",
                        "-std=c11",
                        "-O2",
                        "-DLEVEL=8",
                        "-emit-llvm",
                        "-c",
                        folder / "automatic.c",
                        "-o",
                        lib,
                    )
                call("llvm-link", lib, mod, "-o", dest / "module.bc")
                call(
                    "opt",
                    "-passes=default<O2>,verify",
                    dest / "module.bc",
                    "-o",
                    dest / "program.bc",
                )
                call("clang", "-O2", dest / "program.bc", "-o", dest / "program")
                jobs[track][key] = [str(dest / "program")]
    rows = {}
    for i in range(5):
        for track, programs in jobs.items():
            order = list(programs)
            order = order[i % 4 :] + order[: i % 4]
            for key in order:
                label = key + "-" + track
                record = sample(folder, label, i, programs[key], trace, path, 250000)
                rows.setdefault(label, []).append(record["ns"])
    save(folder / "ablation.json", rows)
    print({k: median(v) for k, v in rows.items()}, flush=True)
    final = {}
    for i in range(5):
        for key in ["vm", "aot", "rust"][:: 1 if i % 2 == 0 else -1]:
            if key == "aot":
                binary = EXPERIMENT / "round-008-aot/l8-fixed/program"
                record = sample(
                    folder, "aot-fixed", i, [str(binary)], trace, path, 250000
                )
            else:
                record = measure(
                    folder, key, vm if key == "vm" else RUST, key, "fixed", i
                )
            final.setdefault(key, []).append(record["ns"])
    save(folder / "final.json", final)
    print({k: median(v) for k, v in final.items()}, flush=True)


if __name__ == "__main__":
    import sys

    controls(Path(sys.argv[1]).resolve(), EXPERIMENT.parent / "third")
