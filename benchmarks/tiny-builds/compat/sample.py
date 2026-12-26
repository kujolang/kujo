"""Engineering observations only. Never sets a release or compatibility status."""
import hashlib
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bench import BIN, digest, invoke

# Fixed-width synthetic records. Each 16 KiB block contains one ERROR.
block = b"".join((b"ERROR request failed" if i == 23 else b"INFO request completed").ljust(63) + b"\n"
                 for i in range(256))
tools = [("cat", []), ("wc", ["-l"]), ("wc", []), ("grep", ["-F", "ERROR"]), ("grep", ["-E", "^ERROR"])]
with tempfile.TemporaryDirectory(dir="/dev/shm") as tmp:
    os.chdir(tmp)
    path = Path("sample.txt")
    path.write_bytes(block * 1024)
    with path.open("rb") as f:
        sha = digest(f)
    print(json.dumps(dict(bytes=path.stat().st_size, sha256=sha, system=platform.release(),
                          locale=os.environ["LC_ALL"], units=["wall_ns", "user_us", "system_us", "wait4_rss_kib"])))
    for tool, args in tools:
        for mode in ("file", "stdin"):
            cmds = [[str(folder / tool), *args, *([path.name] if mode == "file" else [])]
                    for folder in [BIN, Path("/usr/bin")]]
            hashes = [hashlib.sha256(Path(cmd[0]).read_bytes()).hexdigest() for cmd in cmds]
            samples = [[], []]
            expected = None
            with path.open("rb") as src, tempfile.TemporaryFile(dir=".") as out:
                for trial in range(11):
                    for index in ([1, 0] if trial % 2 == 0 else [0, 1]):
                        src.seek(0)
                        out.seek(0)
                        out.truncate()
                        row = invoke(cmds[index], src if mode == "stdin" else subprocess.DEVNULL, out)
                        got = digest(out)
                        if expected is None:
                            expected = got
                        if expected != got or (tool == "cat" and got != sha):
                            raise ValueError(cmds)
                        samples[index].append(row)
            print(json.dumps(dict(mode=mode, commands=cmds, binaries=hashes, stdout_sha256=expected,
                                  kujo=samples[0], gnu=samples[1],
                                  median_ns=[statistics.median(row[0] for row in group[1:]) for group in samples])),
                  flush=True)
