"""Linux only. Run check.py first. Emit JSON lines to stdout, progress to stderr."""
import hashlib
import json
import os
from pathlib import Path
import platform
import random
import signal
import statistics
import subprocess
import sys
import tempfile
import time

from check import BIN, TOOLS, command

SEED = 2301
SIZE = 1_000_000_000
TRIALS = 7


def emit(**fields):
    print(json.dumps(fields, sort_keys=True), flush=True)


def digest(f):
    f.seek(0)
    return hashlib.file_digest(f, "sha256").hexdigest()


def corpus(path):
    # 100-byte records. Vary the fields and insert a sparse literal.
    rng = random.Random(SEED)
    with path.open("wb") as f:
        for block in range(1000):
            rows = []
            for i in range(10000):
                tag = "ERROR" if (block * 10000 + i) % 1009 == 0 else "INFO "
                record = f"{tag} request={rng.getrandbits(64):016x} path=/items/{rng.randrange(10000)} status=200 time={rng.randrange(500)}ms"
                rows.append(record.ljust(99) + "\n")
            f.write("".join(rows).encode("ascii"))
    assert path.stat().st_size == SIZE


def invoke(cmd, stdin, stdout):
    # Same process creation path and environment. Timeout is a failure, never a discard.
    def timeout(*_):
        raise TimeoutError(cmd)

    signal.signal(signal.SIGALRM, timeout)
    start = time.perf_counter_ns()
    with subprocess.Popen(cmd, stdin=stdin, stdout=stdout) as p:
        signal.alarm(240)
        try:
            _, status, usage = os.wait4(p.pid, 0)
            p.returncode = os.waitstatus_to_exitcode(status)
        except BaseException:
            p.kill()
            raise
        finally:
            signal.alarm(0)
        elapsed = time.perf_counter_ns() - start
        assert p.returncode == 0, (cmd, p.returncode)
    return [elapsed, round(usage.ru_utime * 1e6), round(usage.ru_stime * 1e6), usage.ru_maxrss]


def test(path, tool, args, mode, sha, trials):
    size = path.stat().st_size
    label = [tool, *args, mode, size]
    print(label, file=sys.stderr, flush=True)
    commands = [command(tool, args + ([path.name] if mode == "file" else []), gnu)
                for gnu in (False, True)]
    samples = [[], []]
    warmups = []
    reference = None
    with tempfile.TemporaryFile(dir=".") as out, path.open("rb") as source:
        for trial in range(-1, trials):
            order = [0, 1] if trial % 2 == 0 else [1, 0]
            for i in order:
                source.seek(0)
                stdin = source if mode == "stdin" else subprocess.DEVNULL
                out.seek(0)
                out.truncate()
                if tool == "cat" and trial == -1:
                    with subprocess.Popen(commands[i], stdin=stdin, stdout=subprocess.PIPE) as p:
                        result = hashlib.file_digest(p.stdout, "sha256").hexdigest()
                        assert p.wait(timeout=240) == 0 and result == sha
                sink = subprocess.DEVNULL if tool == "cat" else out
                row = invoke(commands[i], stdin, sink)
                if tool != "cat":
                    result = digest(out)
                    if reference is None:
                        reference = result
                    assert result == reference, (commands[i], result, reference)
                if trial < 0:
                    warmups.append(row)
                else:
                    samples[i].append(row)
    medians = [statistics.median(s[0] for s in rows) for rows in samples]
    emit(case=label, commands=commands, stdout_sha256=reference or sha,
         warmup_gnu_kujo=warmups, kujo=samples[0], gnu=samples[1], median_ns=medians,
         gnu_over_kujo=round(medians[1] / medians[0], 4))


def main():
    cpuinfo = Path("/proc/cpuinfo").read_text()
    assert "popcnt" in cpuinfo.split()
    tools = {}
    for name in TOOLS:
        path = Path("/usr/bin") / name
        tools[name] = dict(version=subprocess.check_output([path, "--version"]).decode().splitlines()[0])
        for label, binary in [("kujo", BIN / name), ("gnu", path)]:
            tools[name][label] = [binary.stat().st_size, hashlib.sha256(binary.read_bytes()).hexdigest()]
    emit(tools=tools, kernel=platform.release(), machine=platform.machine(), cpus=os.cpu_count(),
         cpu=next(line for line in cpuinfo.splitlines() if line.startswith("model name")),
         python=platform.python_version(), locale=os.environ["LC_ALL"], seed=SEED,
         columns=["elapsed_ns", "user_us", "system_us", "maxrss_kib"], order="alternate Kujo first on trial 0")
    with tempfile.TemporaryDirectory(dir="/dev/shm") as tmp:
        os.chdir(tmp)
        path = Path("logs.txt")
        corpus(path)
        with path.open("rb") as f:
            sha = digest(f)
        emit(size=SIZE, sha256=sha)
        for tool, args in [("wc", ["-l"]), ("cat", []), ("grep", ["ERROR"])]:
            for mode in ("file", "stdin"):
                test(path, tool, args, mode, sha, TRIALS)
        # Default GNU word counting is expensive. Check the full corpus once per input path.
        for mode in ("file", "stdin"):
            with path.open("rb") as f:
                suffix = [path.name] if mode == "file" else []
                results = []
                for gnu in (False, True):
                    f.seek(0)
                    results.append(subprocess.check_output(command("wc", suffix, gnu), stdin=f, timeout=240))
                assert results[0] == results[1]
                emit(verified=["wc", mode, SIZE], stdout=results[0].decode())
        with path.open("r+b") as f:
            f.truncate(32_000_000)
            sha = digest(f)
        emit(size=path.stat().st_size, sha256=sha)
        for mode in ("file", "stdin"):
            test(path, "wc", [], mode, sha, TRIALS)


if __name__ == "__main__":
    main()
