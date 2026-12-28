"""Prepare the reviewed 848b6113 snapshot. Publish only allowlisted measurements."""

import json
import shutil
from pathlib import Path

import agents
from run import digest, write_csv

ROOT = Path(__file__).resolve().parent
SITE = ROOT / "site"

OUT = ROOT / "output"
PUBLIC = OUT / "share/public"
MODEL = "gpt-5.6-sol"
FIELDS = (
    "input_tokens",
    "cached_input_tokens",
    "output_tokens",
    "reasoning_output_tokens",
)


def aggregate(attempts):
    entries = [row for row, _ in attempts]
    if not 1 <= len(entries) <= 3:
        raise ValueError("attempt count")
    for i, row in enumerate(entries):
        if (
            row["model"] != MODEL
            or row["trial"] != "1"
            or row["settings"] != "low-bilingual-v2"
        ):
            raise ValueError("different campaign")
        if type(row["success"]) is not bool or (
            i + 1 < len(entries) and row["success"]
        ):
            raise ValueError("invalid outcome sequence")
        if any(type(row[f]) is not int or row[f] < 0 for f in FIELDS):
            raise ValueError("invalid usage")
        if (
            row["cached_input_tokens"] > row["input_tokens"]
            or row["reasoning_output_tokens"] > row["output_tokens"]
        ):
            raise ValueError("invalid usage subset")
    if len(entries) < 3 and not entries[-1]["success"]:
        raise ValueError("incomplete trial")
    inputs, cached, outputs, reasoning = (sum(r[f] for r in entries) for f in FIELDS)
    return dict(
        attempts=len(entries),
        first=int(entries[0]["success"]),
        passed=int(entries[-1]["success"]),
        agent_input=inputs,
        agent_cached=cached,
        agent_output=outputs,
        agent_reasoning=reasoning,
        agent_total=inputs + outputs,
        agent_text=outputs - reasoning,
        retry_tokens=sum(
            row["input_tokens"] + row["output_tokens"] for row in entries[1:]
        ),
        retry_output=sum(row["output_tokens"] for row in entries[1:]),
        retries=len(entries) - 1,
    )


def build():
    base = OUT / "main"
    manifest = json.loads((base / "manifest.json").read_text())
    if (
        manifest["revision"][:8],
        manifest["rounds"],
        manifest["scale"],
        manifest["seed"],
    ) != ("848b6113", 10, 1, 431):
        raise ValueError("unexpected runtime campaign")
    for line in (base / "SHA256SUMS").read_text().splitlines():
        sha, name = line.split()
        if digest((base / name).read_bytes()) != sha:
            raise ValueError(name)
    author = OUT / "corrected"
    usage = author / "usage.jsonl"
    usage.write_text(
        "".join(f.read_text().strip() + "\n" for f in sorted(author.glob("*.receipt")))
    )
    groups = agents.receipts(usage)
    reference = (SITE / "reference.txt").read_text()
    contracts = {
        (p["task"], p["language"], "1"): p["prompt"] + "\n" + reference
        for p in agents.prompts()
    }
    if set(groups) != set(contracts) or len(groups) != 50:
        raise ValueError("expected all 50 trials")
    records = []
    totals = []
    for key, expected in contracts.items():
        attempts = groups[key]
        totals.append(
            dict(task=key[0], language=key[1], model=MODEL, **aggregate(attempts))
        )
        for r, src in attempts:
            prompt = src.with_suffix(".txt").read_text()
            events = list(
                map(json.loads, src.with_suffix(".sol").read_text().splitlines())
            )
            messages = [
                e["item"]["text"]
                for e in events
                if e["type"] == "item.completed"
                and e["item"]["type"] == "agent_message"
            ]
            if (
                len(messages) != 1
                or src.read_text().strip() != messages[0].strip()
                or not prompt.startswith(expected)
                or (r["attempt"] == 1 and prompt != expected)
                or digest(prompt.encode()) != r["full_prompt_sha256"]
                or events[0]["thread_id"] != r["request_id"]
                or events[-1]["type"] != "turn.completed"
                or any(events[-1]["usage"][k] != r[k] for k in FIELDS)
            ):
                raise ValueError("receipt mismatch")
            records.append(
                {
                    k: r[k]
                    for k in (
                        "task",
                        "language",
                        "attempt",
                        "success",
                        *FIELDS,
                        "full_prompt_sha256",
                        "source_sha256",
                    )
                }
            )
    PUBLIC.mkdir(parents=True, exist_ok=True)
    write_csv(PUBLIC / "attempts.csv", records)
    write_csv(PUBLIC / "agents.csv", totals)
    for name in ["summary.csv", "samples.csv"]:
        shutil.copyfile(base / name, PUBLIC / name)
    for name in ["k.svg", "DepartureMono-Regular.woff2", "DepartureMono-LICENSE.txt"]:
        shutil.copyfile(
            ROOT.parents[1] / "utility-comparison/site/public" / name, PUBLIC / name
        )
    shutil.copyfile(SITE / "reference.txt", PUBLIC / "reference.txt")
    (PUBLIC / "prompts.jsonl").write_text(
        "".join(json.dumps(p) + "\n" for p in agents.prompts())
    )
    html = (base / "report.html").read_text()
    raw = html.split("const rows=")[1].split(";\n")[0]
    rows = json.loads(raw)
    for r in rows:
        r.update(
            next(
                t
                for t in totals
                if t["task"] == r["task"] and t["language"] == r["language"]
            )
        )
    if len(rows) != 50:
        raise ValueError("runtime rows")
    html = html.replace(raw, json.dumps(rows)).replace(
        "<header><b>", '<header><img src="k.svg" width="42" alt="Kujo"> <b>', 1
    )
    head, body = (SITE / "panel.html").read_text().split("<!--body-->")
    html = html.replace("<header>", head + "<header>", 1).replace(
        "<nav>", body + "<nav>", 1
    )
    html = html.replace(
        "See samples.csv for individual trials and summary.csv for dispersion.",
        '<a href="samples.csv">Runtime samples</a> · <a href="summary.csv">Runtime summary</a>',
    )
    html = html.replace(
        "</script></html>",
        "</script><script>" + (SITE / "panel.js").read_text() + "</script></html>",
    )
    (PUBLIC / "index.html").write_text(html)
    print(len(records), "attempts verified")


if __name__ == "__main__":
    build()
