"""Fresh-process comparison on macOS and Linux. Run from a clean main checkout."""

import argparse
import csv
import datetime
import hashlib
import json
import math
import os
import platform
import random
import signal
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from cases import cases

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
LANGS = ("kujo", "python")
EXT = dict(kujo="kujo", python="py")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def write_csv(path, rows):
    with path.open("w", newline="") as file:
        writer = csv.DictWriter(file, fieldnames=rows[0])
        writer.writeheader()
        writer.writerows(rows)


def canonical(value):
    return json.dumps(value, sort_keys=True, allow_nan=False)


def unique_object(pairs):
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("duplicate output key")
    return result


def check(output, expected):
    actual = json.loads(output.decode(), object_pairs_hook=unique_object)
    if canonical(actual) != canonical(expected):
        raise ValueError(
            f"wrong result: {str(actual)[:100]} expected {str(expected)[:100]}"
        )


def timeout(*_):
    raise TimeoutError("script exceeded 60 seconds")


def measure(argv, env, expected):
    # Spawn directly to avoid inheriting the controller's Python heap in peak RSS.
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        actions = [
            (os.POSIX_SPAWN_DUP2, out.fileno(), 1),
            (os.POSIX_SPAWN_DUP2, err.fileno(), 2),
        ]
        start = time.perf_counter_ns()
        pid = os.posix_spawn(argv[0], argv, env, file_actions=actions)
        signal.alarm(60)
        try:
            _, status, usage = os.wait4(pid, 0)
        except BaseException:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
            raise
        finally:
            signal.alarm(0)
        wall = time.perf_counter_ns() - start
        err.seek(0)
        errors = err.read()
        if status or errors or usage.ru_maxrss <= 0:
            raise RuntimeError((argv, status, errors[:500], usage.ru_maxrss))
        out.seek(0)
        raw = out.read()
        check(raw, expected)
        return dict(
            wall_ms=wall / 1e6,
            user_ms=usage.ru_utime * 1000,
            system_ms=usage.ru_stime * 1000,
            rss_bytes=usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024),
            stdout_bytes=len(raw),
            stdout_sha256=digest(raw),
        )


def summarize(rows, sources):
    summary = []
    for src in sources:
        series = [
            r
            for r in rows
            if r["task"] == src["task"]
            and r["language"] == src["language"]
            and r["round"] >= 0
        ]
        item = dict(src, samples=len(series))
        for field in ("wall_ms", "rss_bytes", "user_ms", "system_ms"):
            values = sorted(r[field] for r in series)
            median = statistics.median(values)
            item[field] = median
            item[field + "_mad"] = statistics.median(abs(v - median) for v in values)
            item[field + "_min"] = values[0]
            item[field + "_max"] = values[-1]
            item[field + "_p90"] = values[math.ceil(0.90 * len(values)) - 1]
            item[field + "_p95"] = values[math.ceil(0.95 * len(values)) - 1]
        summary.append(item)
    return summary


def build_main():
    build = [
        "cargo",
        "build",
        "--locked",
        "--release",
        "--bin",
        "kujo",
        "--message-format=json",
    ]
    artifacts = [json.loads(line) for line in command(*build).splitlines()]
    kujo = next(
        a["executable"]
        for a in artifacts
        if a.get("executable") and a["target"]["name"] == "kujo"
    )
    return build, kujo


def run(dest, rounds, warmups, scale, seed, encoding):
    if sys.platform not in ("darwin", "linux"):
        raise SystemExit("requires Linux or macOS wait4")
    if command("git", "branch", "--show-current") != "main" or command(
        "git", "status", "--porcelain"
    ):
        raise SystemExit("use a clean main worktree")
    rev = command("git", "rev-parse", "HEAD")
    build, kujo = build_main()
    python = str(Path(sys.executable).resolve())
    encoder = None
    if encoding:
        from importlib.metadata import version

        import tiktoken

        encoder = tiktoken.get_encoding("o200k_base")
    workload = dict(cases(scale, seed))
    if len(workload) != 25:
        raise ValueError("incomplete workload")
    env = dict(
        PATH=os.defpath, LC_ALL="C", TZ="UTC", PYTHONHASHSEED="0", PYTHONUTF8="1"
    )
    manifest = dict(
        schema=1,
        revision=rev,
        build=build,
        utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
        os=platform.platform(),
        machine=platform.machine(),
        cpu=command("sysctl", "-n", "machdep.cpu.brand_string")
        if sys.platform == "darwin"
        else platform.processor(),
        host_notes=os.environ.get("BENCH_HOST_NOTES"),
        controller=sys.executable,
        cpus=os.cpu_count(),
        rustc=command("rustc", "-Vv"),
        kujo=command(kujo, "--version"),
        python=sys.version,
        python_impl=platform.python_implementation(),
        binaries={path: digest(Path(path).read_bytes()) for path in (kujo, python)},
        env=env,
        scale=scale,
        seed=seed,
        rounds=rounds,
        warmups=warmups,
        tokenizer=("o200k_base / tiktoken " + version("tiktoken")) if encoder else None,
    )
    dest.mkdir(parents=True)
    sources, rows, commands = [], [], {}
    for task, (group, _, raw, expected) in workload.items():
        for language in LANGS:
            path = HERE / "tasks" / f"{task}.{EXT[language]}"
            source = path.read_bytes()
            commands[task, language] = (
                [kujo, "run", str(path)] if language == "kujo" else [python, str(path)]
            )
            sources.append(
                dict(
                    group=group,
                    task=task,
                    language=language,
                    input_bytes=len(raw),
                    input_sha256=digest(raw),
                    expected_sha256=digest(canonical(expected).encode()),
                    source_bytes=len(source),
                    source_lines=len(source.splitlines()),
                    source_tokens=len(encoder.encode_ordinary(source.decode()))
                    if encoder
                    else None,
                    source_sha256=digest(source),
                )
            )
    (dest / "manifest.json").write_text(json.dumps(manifest, indent=2))
    rng = random.Random(seed)
    signal.signal(signal.SIGALRM, timeout)
    previous = Path.cwd()
    try:
        with tempfile.TemporaryDirectory() as work:
            os.chdir(work)
            tasks = list(workload)
            for cycle in range(-warmups, rounds):
                rng.shuffle(tasks)
                for task in tasks:
                    group, _, raw, expected = workload[task]
                    Path("input").write_bytes(raw)
                    order = (
                        LANGS
                        if (cycle + list(workload).index(task)) % 2 == 0
                        else LANGS[::-1]
                    )
                    for position, lang in enumerate(order):
                        try:
                            metrics = measure(commands[task, lang], env, expected)
                        except Exception as error:
                            raise RuntimeError((task, lang, cycle)) from error
                        if Path("input").read_bytes() != raw:
                            raise ValueError("input modified")
                        rows.append(
                            dict(
                                sequence=len(rows),
                                group=group,
                                task=task,
                                language=lang,
                                round=cycle,
                                phase=(
                                    "measured"
                                    if cycle >= 0
                                    else "first"
                                    if cycle == -warmups
                                    else "warmup"
                                ),
                                position=position,
                                **metrics,
                            )
                        )
                print("Verified round", cycle, flush=True)
    finally:
        os.chdir(previous)
    if command("git", "rev-parse", "HEAD") != rev or command(
        "git", "status", "--porcelain", "--untracked-files=no"
    ):
        raise RuntimeError("checkout changed")
    write_csv(dest / "samples.csv", rows)
    summary = summarize(rows, sources)
    write_csv(dest / "summary.csv", summary)
    from report import render

    render(dest, manifest, summary)
    files = sorted(dest.iterdir())
    (dest / "SHA256SUMS").write_text(
        "".join(f"{digest(f.read_bytes())}  {f.name}\n" for f in files if f.is_file())
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--rounds", type=int, default=20)
    parser.add_argument("--warmups", type=int, default=2)
    parser.add_argument("--scale", type=int, choices=[1, 2, 4, 8], default=1)
    parser.add_argument("--seed", type=int, default=431)
    parser.add_argument("--tokens", action="store_true")
    args = parser.parse_args()
    if args.rounds < 1 or args.warmups < 0 or args.destination.exists():
        parser.error("need positive rounds, nonnegative warmups and a new destination")
    run(
        args.destination.resolve(),
        args.rounds,
        args.warmups,
        args.scale,
        args.seed,
        args.tokens,
    )
