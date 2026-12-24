"""Package upstream fresh cases and verify them on a separate source-free host."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def prepare(folder):
    from evaluation.matched import correctness, startup
    cases = [[startup.ARGS, hashlib.sha256(startup.ANSWER).hexdigest()]]
    for i, task in enumerate(correctness.frame.TASKS):
        inputs, answer = correctness.examples(task)
        cases.append([[str(i), *inputs], hashlib.sha256(answer).hexdigest()])
    (folder / "cases.json").write_text(json.dumps(cases))


def verify(folder):
    runner = folder / "kujo-bytecode"
    artifact = folder / "suite.kujobc"
    if (folder / "kujo-light").exists():
        runner = folder / "kujo-light"
    cmd = [runner, "run-bytecode"] if runner.name == "kujo-light" else [runner]

    if (folder / "suite").exists():
        cmd = [folder / "suite"]
        cmd[0].chmod(0o555)
        artifact = cmd[0]
    else:
        runner.chmod(0o555)
        artifact.chmod(0o444)
        cmd.extend([artifact, "--"])
    if list(folder.rglob("*.kujo")):
        sys.exit("unexpected source")
    cases = json.loads((folder / "cases.json").read_text())
    if len(cases) != 97:
        sys.exit("incomplete edition")
    for args, digest in cases:
        output = subprocess.run([*cmd, *args], cwd=folder,
                                capture_output=True, timeout=180, check=True)
        if output.stderr or hashlib.sha256(output.stdout).hexdigest() != digest:
            sys.exit(f"wrong answer on task {args[0]}")
    print("Verified startup and 96/96 tasks on", sum(len(a)-1 for a, _ in cases[1:]),
          "held-out inputs", hashlib.sha256(artifact.read_bytes()).hexdigest())


if __name__ == "__main__":
    {"prepare": prepare, "verify": verify}[sys.argv[1]](Path(sys.argv[2]).resolve())
