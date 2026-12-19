#!/usr/bin/env python3
"""Train the optimized search build on data separate from the timing suite."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

from native_search_verify import REPOSITORY, base_environment


def main():
    index, kujo, root, evidence = (Path(arg).resolve() for arg in sys.argv[1:])
    home = root / "home"
    home.mkdir(parents=True)
    training = root / "training"
    training.mkdir()
    for name in ("LANGUAGE_SPEC.md", "CLI_MACHINE_READABLE_CONTRACTS.md"):
        shutil.copyfile(REPOSITORY / "docs" / name, training / name)
    records = training / "records"
    records.mkdir()
    (training / ".ignore").write_text("*.bak\n")
    (training / "ignored.bak").write_bytes(b"thermometer alpha\n" * 256)
    (records / "metrics.log").write_text(
        "2025-01-01 trace id=00 field=thermometer unit=kelvin\n"
        "2025-01-01 notice id=12 field=barometer unit=pascal\n"
        "2025-01-01 notice id=9f field=thermometer unit=kelvin\n" * 512
    )
    for n in range(12):
        (records / f"section-{n:02d}.txt").write_text(
            (f"segment {n} hides the sign of the calibration coefficient.\n"
             f"segment {n} has reading café 37.6.\n") * 48,
            encoding="utf-8",
        )
    (records / "delimited.bin").write_bytes(b"alpha\0trace\0beta\0")
    log_content = (records / "metrics.log").read_bytes()
    (records / "compressed.log.gz").write_bytes(gzip.compress(log_content, mtime=0))
    zstd_compressed = subprocess.check_output(["zstd", "-q", "-c"], input=log_content)
    (records / "compressed.log.zst").write_bytes(zstd_compressed)
    scenarios = [
        ("--files", str(training)),
        ("-Fi", "FUNCTION", str(training / "LANGUAGE_SPEC.md")),
        ("-Hn", "-e", r"id=[0-9a-f]{2}.*unit=kelvin", str(records)),
        ("-lF", "calibration", str(records)),
        ("-Fc", "barometer", str(records)),
        ("-nC1", "-F", "pascal", str(records / "metrics.log")),
        ("--json", "-i", "CAFÉ", str(records)),
        ("-z", "-F", "barometer", str(records / "compressed.log.gz")),
        ("-z", "-F", "thermometer", str(records / "compressed.log.zst")),
        ("-F", "-e", "coefficient", "-e", "pascal", str(records)),
        ("-j2", "-F", "segment", str(records)),
        ("--null-data", "-Fa", "alpha", str(records / "delimited.bin")),
        ("-F", "symbol-free sentinel", str(training)),
    ]
    settings = base_environment(home)
    if "LLVM_PROFILE_FILE" in os.environ:
        settings["LLVM_PROFILE_FILE"] = os.environ["LLVM_PROFILE_FILE"]
    comparisons = []
    for args in scenarios:
        left = subprocess.run([index, *args], env=settings, stdin=subprocess.DEVNULL,
                              capture_output=True, timeout=30, check=False)
        right = subprocess.run([kujo, "grep", *args], env=settings, stdin=subprocess.DEVNULL,
                               capture_output=True, timeout=30, check=False)
        if left.returncode != right.returncode or left.stderr != right.stderr or left.returncode > 1:
            raise RuntimeError(f"profile training command failed: {args}: {left.stderr!r}, {right.stderr!r}")
        if args[0] != "--json" and sorted(left.stdout.splitlines()) != sorted(right.stdout.splitlines()):
            raise RuntimeError(f"profile training commands differ: {args}")
        comparisons.append({"args": [arg.replace(str(training), "<training>") for arg in args],
                            "exit_status": left.returncode, "output_bytes": len(left.stdout)})
    evidence.write_text(json.dumps({
        "cases": comparisons,
        "files": {str(path.relative_to(training)): hashlib.sha256(path.read_bytes()).hexdigest()
                  for path in sorted(training.rglob("*")) if path.is_file()},
    }, indent=2) + "\n")


if __name__ == "__main__":
    main()
