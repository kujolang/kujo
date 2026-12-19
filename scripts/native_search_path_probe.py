from pathlib import Path
import json
import random
import subprocess
import sys

binary, root = (Path(arg).resolve() for arg in sys.argv[1:])
data = root / "deep" / "checkout" / "src"
for d in range(64):
    wd = data / f"component-{d:02}"
    wd.mkdir(parents=True, exist_ok=True)
    for j in range(20):
        b = f"component={d:02} source={j:02} ordinary text\n".encode() * 4
        if d % 2 == 0 and j == 0:
            b += b"KUJO_SEARCH_NEEDLE\n"
        (wd / f"source-{j:02}.txt").write_bytes(b)
modes = {
    "pathname-pread": ("0", "0"), "pathname-read": ("0", "1"),
    "dirfd-pread": ("1", "0"), "dirfd-read": ("1", "1"),
}
samples = {key: [] for key in modes}
rng = random.Random(7989)
for r in range(64):
    for mode in rng.sample(list(modes), len(modes)):
        result = subprocess.check_output([binary, *modes[mode], data], text=True)
        files, probes, matches, wall, cpu = map(int, result.split())
        assert (files, probes, matches) == (1280, 1248, 32)
        if r >= 5:
            samples[mode].append({"wall_ns": wall, "cpu_ns": cpu})
print(json.dumps({"files": files, "probes": probes, "matches": matches,
                  "warmups": 5, "repetitions": 59, "samples": samples}, indent=2))
