"""Export matched authoring prompts or grade reviewed local attempts with usage receipts."""

import argparse
import json
import os
import signal
import sys
import tempfile
from pathlib import Path

from run import (
    EXT,
    LANGS,
    build_main,
    cases,
    command,
    digest,
    measure,
    timeout,
    write_csv,
)


def prompts():
    for task, (_, spec, raw, _) in cases():
        for lang in LANGS:
            name = {"kujo": "Kujo", "python": "Python 3"}[lang]
            prompt = (
                f"Write one standalone {name} script using only the standard library. "
                "Read the UTF-8 file named input in the working directory if needed. "
                "Print only one JSON value. No network or other files. "
                "Inputs vary. " + spec
            )
            yield dict(
                task=task,
                language=lang,
                prompt=prompt,
                prompt_sha256=digest(prompt.encode()),
                input_sha256=digest(raw),
            )


def receipts(path):
    contracts = {(p["task"], p["language"]): p["prompt_sha256"] for p in prompts()}
    groups = {}
    ids = set()
    config = None
    for line in path.read_text().splitlines():
        row = json.loads(line)
        key = row["task"], row["language"]
        if contracts[key] != row["prompt_sha256"]:
            raise ValueError("prompt mismatch")
        for field in ("model", "settings", "trial", "request_id"):
            if not isinstance(row[field], str) or not row[field].strip():
                raise ValueError(field)
        current = row["model"], row["settings"]
        if config and current != config:
            raise ValueError("mixed models or settings")
        config = current
        for field in ("attempt", "input_tokens", "output_tokens"):
            if type(row[field]) is not int or row[field] < 0:
                raise ValueError(field)
        if not row["input_tokens"] or row["request_id"] in ids:
            raise ValueError("missing input usage or duplicate request")
        ids.add(row["request_id"])
        attempts = groups.setdefault((*key, row["trial"]), [])
        if row["attempt"] != len(attempts) + 1:
            raise ValueError("expected consecutive attempts starting at one")
        source = (path.parent / row["script"]).resolve()
        if (
            not source.is_relative_to(path.parent.resolve())
            or source.suffix != "." + EXT[key[1]]
        ):
            raise ValueError("invalid script path")
        if digest(source.read_bytes()) != row["source_sha256"]:
            raise ValueError("source mismatch")
        attempts.append((row, source))
    if not groups:
        raise ValueError("empty receipts")
    for task, _, trial in groups:
        if any((task, lang, trial) not in groups for lang in LANGS):
            raise ValueError("unpaired trial")
    return groups


def grade(path, dest, typed_builtins=False):
    groups = receipts(path)
    revision = command("git", "rev-parse", "HEAD")
    if command("git", "branch", "--show-current") != "main" or command(
        "git", "status", "--porcelain"
    ):
        raise ValueError("expected clean main")
    _, kujo = build_main()
    signal.signal(signal.SIGALRM, timeout)
    fixtures = [dict(cases(scale, seed)) for scale, seed in [(1, 431), (2, 787)]]
    results = []
    previous = Path.cwd()
    for (task, lang, trial), attempts in groups.items():
        passed = False
        for row, source in attempts:
            if passed:
                raise ValueError("receipt after success")
            passed = True
            for fixture in fixtures:
                _, _, raw, expected = fixture[task]
                with tempfile.TemporaryDirectory() as work:
                    try:
                        os.chdir(work)
                        Path("input").write_bytes(raw)
                        local = Path(work) / ("candidate." + EXT[lang])
                        local.write_bytes(source.read_bytes())
                        argv = (
                            [
                                kujo,
                                "run",
                                *(["--typed-builtins"] if typed_builtins else []),
                                str(local),
                            ]
                            if lang == "kujo"
                            else [sys.executable, str(local)]
                        )
                        measure(argv, dict(PATH=os.defpath, PYTHONUTF8="1"), expected)
                        passed = Path("input").read_bytes() == raw
                    except (ValueError, RuntimeError, TimeoutError, FileNotFoundError):
                        passed = False
                    finally:
                        os.chdir(previous)
                if not passed:
                    break
        inputs = sum(r["input_tokens"] for r, _ in attempts)
        outputs = sum(r["output_tokens"] for r, _ in attempts)
        results.append(
            dict(
                task=task,
                language=lang,
                trial=trial,
                model=row["model"],
                settings=row["settings"],
                revision=revision,
                attempts=len(attempts),
                success=passed,
                first_pass=passed and len(attempts) == 1,
                input_tokens=inputs,
                output_tokens=outputs,
                total_tokens=inputs + outputs,
                receipts_sha256=digest(path.read_bytes()),
            )
        )
    write_csv(dest, results)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--grade-reviewed", type=Path)
    cli.add_argument("--out", type=Path)
    cli.add_argument(
        "--typed-builtins",
        action="store_true",
        help="Grade with the typed Kujo membership and extrema contract",
    )
    opts = cli.parse_args()
    if opts.grade_reviewed:
        if not opts.out or opts.out.exists():
            cli.error("choose a new --out CSV")
        grade(opts.grade_reviewed.resolve(), opts.out.resolve(), opts.typed_builtins)
    else:
        for prompt in prompts():
            print(json.dumps(prompt))
