"""Run real checked-in scripts against larger fixtures and parallel process batches."""

import json
import os
import random
import signal
import subprocess
import tempfile
import time
from pathlib import Path
from collections import Counter
import run
from six_runtime import commands, build_go
from six_prompts import LANG, EXT
from six_snapshot import OUT, verify_runtime

DEST = OUT / "center-load-flags"
TASKS = ["digest", "sort", "pairs", "dot", "dispatch"]
CONCURRENT = ["digest", "pairs", "dispatch"]
SIZES = [1, 10, 100, 1000]
WIDTHS = [1, 2, 4, 8]
ROUNDS = 5
ENV = dict(PATH=os.defpath, LC_ALL="C", TZ="UTC", PYTHONHASHSEED="0", PYTHONUTF8="1")


def fixture(task, size):
    rng = random.Random(431)
    if task == "digest":
        data = rng.randbytes(8192 * size)
        return data, run.digest(data)
    if task in ["sort", "pairs"]:
        a = rng.choices(range(1000), k=(128 if task == "sort" else 64) * size)
        counts = Counter(a)
        expected = (
            sorted(a)
            if task == "sort"
            else sum(counts[i] * counts[999 - i] for i in range(500))
        )
    elif task == "dot":
        q = rng.choices(range(-50, 51), k=64)
        rows = [rng.choices(range(-50, 51), k=64) for _ in range(8 * size)]
        a = {"query": q, "rows": rows}
        expected = [sum(x * y for x, y in zip(q, row)) for row in rows]
    elif task == "dispatch":
        a = [
            dict(
                id=i,
                tool=rng.choice(["read", "search", "write"]),
                units=rng.randrange(1000),
            )
            for i in range(16 * size)
        ]
        expected = [r["id"] for r in a if r["tool"] != "write" and r["units"] <= 500]
    else:
        raise ValueError(task)
    return json.dumps(a).encode(), expected


def batch(cmd, width, expected):
    # Fixed work, synchronized waves. Check every stdout after timing.
    outputs = [(tempfile.TemporaryFile(), tempfile.TemporaryFile()) for _ in range(8)]
    try:
        start = time.perf_counter()
        for i in range(0, 8, width):
            children = []
            try:
                for out, err in outputs[i : i + width]:
                    children.append(
                        subprocess.Popen(cmd, env=ENV, stdout=out, stderr=err)
                    )
                signal.alarm(60)
                for proc in children:
                    if proc.wait():
                        raise RuntimeError(cmd)
            finally:
                signal.alarm(0)
                for proc in children:
                    if proc.poll() is None:
                        proc.kill()
                        proc.wait()
        seconds = time.perf_counter() - start
        for out, err in outputs:
            out.seek(0)
            err.seek(0)
            if err.read():
                raise ValueError("stderr")
            run.check(out.read(), expected)
        return dict(batch_ms=seconds * 1000, jobs_s=8 / seconds)
    finally:
        for out, err in outputs:
            out.close()
            err.close()


def main():
    signal.signal(signal.SIGALRM, run.timeout)
    cmds = commands(run.ROOT / "target/release/kujo")
    sources, manifest = verify_runtime(OUT / "center-runtime-flags")
    for lang, cmd in cmds.items():
        if run.digest(Path(cmd[0]).read_bytes()) != manifest["sha256"][lang]:
            raise ValueError("toolchain drift " + lang)
    DEST.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        wd = Path(tmp).resolve()
        jobs = {}
        for row in sources:
            t, lang = row["task"], row["language"]
            if t not in TASKS:
                continue
            src = run.HERE / "tasks" / (t + "." + EXT[lang])
            if run.digest(src.read_bytes()) != row["source_sha256"]:
                raise ValueError(src)
            if lang == "go":
                build_go(cmds[lang][0], src, wd / t)
                jobs[t, lang] = [str(wd / t)]
            else:
                jobs[t, lang] = [*cmds[lang], str(src)]
        original = Path.cwd()
        try:
            os.chdir(wd)
            for mode, tasks, levels in [
                ("scale", TASKS, SIZES),
                ("parallel", CONCURRENT, WIDTHS),
            ]:
                rows = []
                order = [(t, x) for t in tasks for x in levels]
                random.Random(431).shuffle(order)
                for idx, (task, x) in enumerate(order):
                    raw, want = fixture(task, x if mode == "scale" else 100)
                    Path("input").write_bytes(raw)
                    fingerprint = run.digest(raw)
                    for cycle in range(-1, ROUNDS):
                        for pos in range(6):
                            lang = list(LANG)[(pos + idx + cycle) % 6]
                            cmd = jobs[task, lang]
                            metrics = (
                                run.measure(cmd, ENV, want)
                                if mode == "scale"
                                else batch(cmd, x, want)
                            )
                            if run.digest(Path("input").read_bytes()) != fingerprint:
                                raise ValueError("input changed")
                            rows.append(
                                dict(
                                    task=task,
                                    level=x,
                                    language=lang,
                                    round=cycle,
                                    position=pos,
                                    input_bytes=len(raw),
                                    input_sha256=fingerprint,
                                    **metrics,
                                )
                            )
                    print(mode, task, x, len(rows), flush=True)
                    run.write_csv(DEST / (mode + ".csv"), rows)
        finally:
            os.chdir(original)


if __name__ == "__main__":
    main()
