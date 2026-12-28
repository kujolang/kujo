"""Collect or resume six-language trials. Generation is opt-in and consumes model usage."""

import argparse
import concurrent.futures
import json
import re
import subprocess
import tempfile
import time
from pathlib import Path

import run
from six_prompts import EXT, MODEL, shared_reference, prompts

SETTINGS = "low-six-v1"
CLI = [
    "codex",
    "exec",
    "--ignore-user-config",
    "--ephemeral",
    "--skip-git-repo-check",
    "--disable",
    "shell_tool",
    "-s",
    "read-only",
    "-m",
    MODEL,
    "-c",
    'model_reasoning_effort="low"',
    "--json",
    "-",
]
REPAIR = "\nYour previous answer failed. Return a corrected complete script.\n"


def completion(path):
    events = [json.loads(line) for line in path.read_text().splitlines()]
    if not events or events[-1]["type"] != "turn.completed":
        raise ValueError(f"missing usage for {path.name}")
    items = [e["item"] for e in events if e["type"] == "item.completed"]
    if any(i["type"] not in ("agent_message", "reasoning", "error") for i in items):
        raise ValueError("unexpected tool call")
    answers = [i["text"] for i in items if i["type"] == "agent_message"]
    if len(answers) > 1:
        raise ValueError("ambiguous response")
    code = re.sub(r"^\s*```[^\n]*\n|\n```\s*$", "", (answers or [""])[0]).strip() + "\n"
    return code, events[0]["thread_id"], events[-1]["usage"]


def generate(stem, prompt):
    path = stem.with_suffix(".sol")
    saved = stem.with_suffix(".txt")
    if saved.exists() and saved.read_text() != prompt:
        raise ValueError("changed prompt")
    saved.write_text(prompt)
    for retry in range(10):
        if not path.exists():
            with (
                tempfile.TemporaryDirectory() as work,
                path.open("x") as out,
                stem.with_suffix(".solerr").open("w") as err,
            ):
                subprocess.run(
                    CLI,
                    cwd=work,
                    input=prompt,
                    text=True,
                    stdout=out,
                    stderr=err,
                    timeout=240,
                )
        try:
            return completion(path)
        except ValueError:
            raw = path.read_text()
            if (
                (
                    "429 Too Many Requests" not in raw
                    and "Selected model is at capacity" not in raw
                )
                or "agent_message" in raw
                or '"usage"' in raw
            ):
                raise
            path.rename(stem.with_suffix(".rate-" + str(time.time_ns())))
            time.sleep(min(120, 15 * 2**retry))
    raise RuntimeError("rate limit persisted")


def solve(job, directory, first_only, integer_api=False):
    task, lang = job["task"], job["language"]
    base = job["prompt"] + "\n" + shared_reference(integer_api)
    prompt = base
    for attempt in (1, 2, 3):
        stem = directory / f"{task}-{lang}-{attempt}"
        code, request, usage = generate(stem, prompt)
        source = stem.with_suffix("." + EXT[lang])
        source.write_text(code)
        if first_only:
            print(stem.name, "generated", flush=True)
            return
        from six_grade import check

        feedback = check(task, lang, code)
        receipt = dict(
            task=task,
            language=lang,
            model=MODEL,
            settings=SETTINGS,
            trial="1",
            attempt=attempt,
            request_id=request,
            prompt_sha256=job["prompt_sha256"],
            full_prompt_sha256=run.digest(prompt.encode()),
            source_sha256=run.digest(source.read_bytes()),
            script=source.name,
            success=not feedback,
            **usage,
        )
        stem.with_suffix(".receipt").write_text(json.dumps(receipt))
        print(stem.name, usage["output_tokens"], feedback[:110] or "PASS", flush=True)
        if not feedback:
            return
        prompt = base + REPAIR + code + "\nFeedback: " + feedback


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("directory", type=Path)
    cli.add_argument("--first-only", action="store_true")
    cli.add_argument("--generate", action="store_true", required=True)
    cli.add_argument("--workers", type=int, default=1, choices=(1, 2, 3))
    cli.add_argument(
        "--integer-api",
        action="store_true",
        help="Separate trial with both dot signatures in every language's shared reference",
    )
    args = cli.parse_args()
    if not args.first_only and args.workers != 1:
        cli.error("grade sequentially")
    args.directory.mkdir(exist_ok=True, parents=True)
    with concurrent.futures.ThreadPoolExecutor(args.workers) as pool:
        list(
            pool.map(
                lambda p: solve(
                    p, args.directory.resolve(), args.first_only, args.integer_api
                ),
                prompts(),
            )
        )
