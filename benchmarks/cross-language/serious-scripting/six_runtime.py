"""Six-language extension of the POSIX runtime lab. Run from the suite."""

import argparse
import json
import os
import platform
import random
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import run
from six_prompts import EXT, LANG


def executable(name):
    return str(Path(shutil.which(name)).resolve())


def commands(kujo):
    return dict(
        kujo=[str(kujo), "run"],
        python=[str(Path(sys.executable).resolve())],
        javascript=[executable("node")],
        ruby=[executable("ruby"), "--disable-gems"],
        php=[executable("php"), "-n"],
        go=[executable("go")],
    )


def build_go(go, src, out):
    start = time.perf_counter_ns()
    subprocess.run(
        [go, "build", "-buildvcs=false", "-o", str(out), str(src)],
        env={
            **os.environ,
            "GO111MODULE": "off",
            "GOPROXY": "off",
            "CGO_ENABLED": "0",
            "GOTOOLCHAIN": "local",
            "GOFLAGS": "",
        },
        check=True,
        timeout=180,
    )
    return (time.perf_counter_ns() - start) / 1e6


def main(dest, smoke):
    if not smoke and (
        run.command("git", "branch", "--show-current") != "main"
        or run.command("git", "status", "--porcelain")
    ):
        raise SystemExit("use clean main")
    revision = run.command("git", "rev-parse", "HEAD")
    kujo = run.ROOT / "target/release/kujo" if smoke else run.build_main()[1]
    cmds = commands(kujo)
    import tiktoken

    enc = tiktoken.get_encoding("o200k_base")
    versions = {
        lang: run.command(
            cmd[0], "version" if lang == "go" else "--version"
        ).splitlines()[0]
        for lang, cmd in cmds.items()
    }
    inputs = dict(run.cases())
    held = dict(run.cases(2, 787))
    env = dict(
        PATH=os.defpath, LC_ALL="C", TZ="UTC", PYTHONHASHSEED="0", PYTHONUTF8="1"
    )
    dest.mkdir(parents=True)
    signal.signal(signal.SIGALRM, run.timeout)
    sources, samples, builds = [], [], []
    jobs = {}
    rounds, warmups = (1, 0) if smoke else (10, 2)
    manifest = dict(
        revision=revision,
        versions=versions,
        platform=platform.platform(),
        cpu=run.command("sysctl", "-n", "machdep.cpu.brand_string")
        if sys.platform == "darwin"
        else platform.processor(),
        rounds=rounds,
        warmups=warmups,
        seed=431,
        scale=1,
        sha256={k: run.digest(Path(v[0]).read_bytes()) for k, v in cmds.items()},
    )
    (dest / "manifest.json").write_text(json.dumps(manifest, indent=2))
    with tempfile.TemporaryDirectory() as work:
        wd = Path(work).resolve()
        for task, (group, _, raw, expected) in inputs.items():
            for lang, ext in EXT.items():
                src = run.HERE / "tasks" / (task + "." + ext)
                code = src.read_bytes()
                sources.append(
                    dict(
                        group=group,
                        task=task,
                        language=lang,
                        input_bytes=len(raw),
                        input_sha256=run.digest(raw),
                        expected_sha256=run.digest(run.canonical(expected).encode()),
                        source_sha256=run.digest(code),
                        source_tokens=len(enc.encode(code.decode())),
                        source_bytes=len(code),
                        source_lines=len(code.splitlines()),
                    )
                )
                if lang == "go":
                    binary = wd / task
                    go = cmds["go"][0]
                    build_go(go, src, binary)
                    elapsed = build_go(go, src, binary.with_suffix(".second"))
                    builds.append(
                        dict(
                            task=task,
                            warm_build_ms=elapsed,
                            binary_bytes=binary.stat().st_size,
                            binary_sha256=run.digest(binary.read_bytes()),
                        )
                    )
                    jobs[task, lang] = [str(binary)]
                else:
                    jobs[task, lang] = [*cmds[lang], str(src)]
        run.write_csv(dest / "go-builds.csv", builds)
        rng = random.Random(431)
        languages = list(LANG)
        original = Path.cwd()
        try:
            os.chdir(wd)
            for cycle in range(-warmups - 1, rounds):
                tasks = list(inputs)
                rng.shuffle(tasks)
                for task in tasks:
                    _, _, raw, expected = (held if cycle < -warmups else inputs)[task]
                    Path("input").write_bytes(raw)
                    start = (list(inputs).index(task) + cycle) % len(languages)
                    for position, lang in enumerate(
                        languages[start:] + languages[:start]
                    ):
                        try:
                            m = run.measure(jobs[task, lang], env, expected)
                            if Path("input").read_bytes() != raw:
                                raise ValueError("input changed")
                        except Exception as e:
                            raise RuntimeError((task, lang, cycle)) from e
                        if cycle >= -warmups:
                            samples.append(
                                dict(
                                    task=task,
                                    language=lang,
                                    round=cycle,
                                    position=position,
                                    **m,
                                )
                            )
                print("verified", cycle, flush=True)
        finally:
            os.chdir(original)
    if not smoke and (
        run.command("git", "rev-parse", "HEAD") != revision
        or run.command("git", "status", "--porcelain")
    ):
        raise RuntimeError("checkout changed")
    run.write_csv(dest / "samples.csv", samples)
    run.write_csv(dest / "summary.csv", run.summarize(samples, sources))
    (dest / "SHA256SUMS").write_text(
        "".join(
            f"{run.digest(p.read_bytes())}  {p.name}\n" for p in sorted(dest.iterdir())
        )
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("destination", type=Path)
    parser.add_argument("--smoke", action="store_true")
    opt = parser.parse_args()
    main(opt.destination.resolve(), opt.smoke)
