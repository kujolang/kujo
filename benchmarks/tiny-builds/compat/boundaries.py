"""Exercise the Linux CLI like parity.py, including offsets across AVX2 and read boundaries."""
from pathlib import Path
import subprocess
import sys
import tempfile

candidate = Path(sys.argv[1]).resolve()
env = {"LC_ALL": "C", "PATH": "/usr/bin"}
checks = 0


def run(directory, tool, args, source, destination):
    with source.open("rb") as data, destination.open("wb") as out:
        result = subprocess.run([tool, *args], executable=directory / tool,
                                env=env, stdin=data, stdout=out,
                                stderr=subprocess.PIPE, timeout=10)
    return result.returncode, result.stderr, destination.read_bytes()


with tempfile.TemporaryDirectory() as tmp:
    source = Path(tmp) / "in"
    destination = Path(tmp) / "out"
    for width in [32, 64, 96, 128, 256, 131072, 262144]:
        for delta in [-5, -1, 0, 1, 31]:
            offset = width + delta
            source.write_bytes(b"x" * (offset - 1) + b"\nMATCH\nMATCH\nlast")
            for args in [["-F", "MATCH"], ["-E", "^MATCH"]]:
                reference = run(Path("/usr/bin"), "grep", args, source, destination)
                if reference != (0, b"", b"MATCH\nMATCH\n"):
                    raise RuntimeError(("unexpected GNU output", offset, args))
                if run(candidate, "grep", args, source, destination) != reference:
                    raise RuntimeError(("search boundary", offset, args))
                checks += 1
    # Exercise batching, duplicate hits, anchored misses, full output
    # buffers, a long line, and a final record with no terminator.
    for sep in [b"\n", b"\0"]:
        records = [b"-MATCH", b"MATCH MATCH", b"skip", b"MATCH" + b"x" * 16380]
        source.write_bytes(sep.join(records * 12 + [b"MATCH"]))
        for args in [["-F", "MATCH"], ["-E", "^MATCH"], ["-c", "MATCH"], ["-m3", "MATCH"]]:
            if sep == b"\0":
                args = ["-z", *args]
            reference = run(Path("/usr/bin"), "grep", args, source, destination)
            if run(candidate, "grep", args, source, destination) != reference:
                raise RuntimeError(("batch output", args))
            checks += 1
    for tool in ["cat", "wc", "grep"]:
        for flag in ["--version", "--help"]:
            for directory in [Path("/usr/bin"), candidate]:
                with open("/dev/full", "wb") as out:
                    result = subprocess.run([tool, flag], executable=directory / tool,
                                            env=env, stdout=out, stderr=subprocess.PIPE, timeout=10)
                if result.returncode != (2 if tool == "grep" else 1) or not result.stderr:
                    raise RuntimeError((directory, tool, flag, result))
            checks += 1
print(f"{checks} boundary and output-error checks passed")
