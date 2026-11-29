import json
import statistics
import subprocess
import sys

baseline, candidate = sys.argv[1:3]
workloads = [
    "json-rows", "json-wide-string", "json-wide-integer", "json-array-control",
    "token-long-ascii", "token-long-mixed", "token-short-control",
    "context-keep", "context-trim",
]
variants = (("baseline", baseline), ("candidate", candidate))
for workload in workloads:
    data = {name: [] for name, _ in variants}
    digest = None
    for sample in range(8):
        order = variants if sample % 2 == 0 else variants[::-1]
        for name, binary in order:
            observed, result, elapsed = subprocess.check_output(
                [binary, workload], text=True, timeout=90
            ).strip().split("\t")
            assert observed == workload
            if digest is None:
                digest = result
            assert result == digest, (workload, name, digest, result)
            if sample:
                data[name].append(int(elapsed))
    row = {
        "workload": workload, "digest": digest, "elapsed_ns": data,
        "median_delta_percent": 100 * (statistics.median(data["candidate"]) /
                                       statistics.median(data["baseline"]) - 1),
    }
    print(json.dumps(row), flush=True)
