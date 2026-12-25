"""Byte-for-byte GNU checks around SIMD, output-buffer and read boundaries."""
from pathlib import Path
import os
import random
import subprocess
import sys
import tempfile

candidate = Path(sys.argv[1]).resolve() / "cat"
rng = random.Random(29)
checks = 0


def compare(flags, paths, data):
    global checks
    results = []
    for binary in ["/usr/bin/cat", candidate]:
        p = subprocess.run(["cat", flags, *paths], executable=binary, input=data,
                           capture_output=True, timeout=10, env={"LC_ALL": "C"})
        results.append((p.returncode, p.stdout, p.stderr))
    if results[0] != results[1] or results[0][0]:
        raise RuntimeError((flags, paths, len(data), [r[0] for r in results]))
    checks += 1


with tempfile.TemporaryDirectory() as tmp:
    os.chdir(tmp)
    for n in [1, 31, 32, 33, 32767, 32768, 32769, 65535, 65536, 65537, 131072]:
        for blob in [b"x" * n, b"\n" * n, b"x" * (n-1) + b"\n\n\n\n",
                     b"\t" * n, rng.randbytes(n)]:
            for flag in ["-u", "-s", "-T", "-n", "-ns", "-b", "-bs", "-sT", "-E", "-nET", "-sA"]:
                compare(flag, [], blob)
    Path("head").write_bytes(b"row\n\n")
    Path("tail").write_bytes(b"\n\nend\t\n")
    for flag in ["-s", "-n", "-b", "-bs", "-sT", "-u"]:
        compare(flag, ["head", "-", "tail", "-"], b"\n\nabc")
    compare("-n", [], b"x\n" * 1000001)
print(f"{checks} cat edge comparisons passed")
