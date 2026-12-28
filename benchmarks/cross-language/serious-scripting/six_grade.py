"""macOS-only isolated execution for untrusted six-language model submissions."""

import json
import os
import subprocess
import tempfile
from pathlib import Path

import run
from six_prompts import EXT
from six_runtime import commands

FIXTURES = [dict(run.cases(scale, seed)) for scale, seed in [(1, 431), (2, 787)]]
CMDS = commands(run.ROOT / "target/release/kujo")
CMDS["kujo"] += ["--typed-builtins", "--allow-fs-read"]
CMDS["python"] += ["-I", "-B"]
CACHE = run.HERE / "output/six/go-cache"


def execute(cmd, work, build=False):
    env = dict(PATH=os.defpath, PYTHONUTF8="1")

    def quote(p):
        return json.dumps(str(p))

    profile = f"""(version 1)(allow default)(deny network*)(deny file-write*)
    (deny file-read-data (subpath "/Users") (subpath "/private/var/folders") (subpath "/private/tmp"))
    (allow file-read-data (subpath {quote(work)}) (literal {quote(cmd[0])}))"""
    if build:
        CACHE.mkdir(parents=True, exist_ok=True)
        profile += f"""(allow file-write* (literal "/dev/null"))(allow file-read-data file-write* (subpath {quote(CACHE)}) (subpath {quote(work)}))"""
        env.update(
            GOCACHE=str(CACHE),
            GOTMPDIR=str(work),
            HOME=str(work),
            GO111MODULE="off",
            CGO_ENABLED="0",
            GOPROXY="off",
            GOTOOLCHAIN="local",
            GOENV="off",
            GOTELEMETRY="off",
        )
    else:
        profile += "(deny process-fork)"
    return subprocess.run(
        ["sandbox-exec", "-p", profile, *cmd],
        env=env,
        cwd=work,
        timeout=120 if build else 15,
        capture_output=True,
    )


def check(task, lang, code):
    with tempfile.TemporaryDirectory() as d:
        work = Path(d).resolve()
        src = work / ("candidate." + EXT[lang])
        src.write_text(code)
        cmd = [*CMDS[lang], str(src)]

        def error(p):
            return (
                "Execution error: "
                + p.stderr.decode(errors="replace")
                .replace(str(work), "WORK")
                .replace(str(CACHE), "CACHE")[:600]
            )

        if lang == "go":
            binary = work / "program"
            build = execute(
                [
                    CMDS["go"][0],
                    "build",
                    "-buildvcs=false",
                    "-o",
                    str(binary),
                    str(src),
                ],
                work,
                True,
            )
            if build.returncode or build.stderr:
                return error(build)
            cmd = [str(binary)]
        for data in FIXTURES:
            _, _, raw, expected = data[task]
            (work / "input").write_bytes(raw)
            try:
                proc = execute(cmd, work)
            except subprocess.TimeoutExpired:
                return "Time limit reached."
            if proc.returncode or proc.stderr:
                return error(proc)
            try:
                run.check(proc.stdout, expected)
            except ValueError:
                return "Wrong JSON value, type, order or shape. Check the specification and emit one JSON value only."
        return ""
