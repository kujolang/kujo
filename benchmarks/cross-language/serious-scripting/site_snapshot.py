"""Compare two reviewed authoring trials on main. Publish only allowlisted measurements."""

import csv
import json
import re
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


def aggregate(attempts, settings="low-bilingual-v2"):
    entries = [row for row, _ in attempts]
    if not 1 <= len(entries) <= 3:
        raise ValueError("attempt count")
    for i, row in enumerate(entries):
        if row["model"] != MODEL or row["trial"] != "1" or row["settings"] != settings:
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


def campaign(author, reference, settings):
    usage = author / "usage.jsonl"
    usage.write_text(
        "".join(f.read_text().strip() + "\n" for f in sorted(author.glob("*.receipt")))
    )
    groups = agents.receipts(usage)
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
            dict(
                task=key[0],
                language=key[1],
                model=MODEL,
                **aggregate(attempts, settings),
            )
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
                or src.read_text().strip()
                != re.sub(r"^\s*```[^\n]*\n|\n```\s*$", "", messages[0]).strip()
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
    return (
        totals,
        records,
        {row["request_id"] for attempts in groups.values() for row, _ in attempts},
    )


def compare(before, after):
    old = {(r["task"], r["language"]): r for r in before}
    new = {(r["task"], r["language"]): r for r in after}
    if old.keys() != new.keys() or len(old) != len(before) or len(new) != len(after):
        raise ValueError("unmatched task or language")
    for key, row in old.items():
        if row["model"] != new[key]["model"]:
            raise ValueError("model changed")
        result = dict(task=key[0], language=key[1], model=row["model"])
        for field in row:
            if field not in ("task", "language", "model"):
                result["before_" + field] = row[field]
                result["after_" + field] = new[key][field]
                result["delta_" + field] = new[key][field] - row[field]
        yield result


def checked_replay(records, path, mode="default"):
    """Join offline replay outcomes to the verified original Kujo sources."""
    by_key = {
        (r["task"], str(r["attempt"])): r for r in records if r["language"] == "kujo"
    }
    with path.open(newline="") as stream:
        for check in csv.DictReader(stream):
            row = by_key.pop((check["task"], check["attempt"]))
            if check["source_sha256"] != row["source_sha256"] or check["before"] != str(
                row["success"]
            ):
                raise ValueError("replay source mismatch")
            if any(check[key] not in ("True", "False") for key in ("default", "typed")):
                raise ValueError("invalid outcome")
            if row["success"] and check[mode] != "True":
                raise ValueError("legacy regression")
            yield {
                k: check[k]
                for k in (
                    "task",
                    "attempt",
                    "source_sha256",
                    "before",
                    "default",
                    "typed",
                )
            }
    if by_key:
        raise ValueError("missing replay records")


def development_usage(directory, reference, ids):
    """Preserve the complete ungraded pilot separately from scored attempts."""
    for task in agents.prompts():
        stem = directory / f"{task['task']}-{task['language']}-1"
        prompt = stem.with_suffix(".txt").read_text()
        events = [
            json.loads(line)
            for line in stem.with_suffix(".sol").read_text().splitlines()
        ]
        request = events[0]["thread_id"]
        if (
            request in ids
            or prompt != task["prompt"] + "\n" + reference
            or events[-1]["type"] != "turn.completed"
        ):
            raise ValueError("development request mismatch")
        ids.add(request)
        usage = events[-1]["usage"]
        yield dict(
            task=task["task"],
            language=task["language"],
            full_prompt_sha256=digest(prompt.encode()),
            **{k: usage[k] for k in FIELDS},
        )


def build():
    base = OUT / "runtime-efficient"
    trial = OUT / "efficient"
    revision = (trial / "revision.txt").read_text().strip()
    if not re.fullmatch("[a-f0-9]{40}", revision):
        raise ValueError("missing runtime revision")
    manifest = json.loads((base / "manifest.json").read_text())
    if (
        manifest["revision"],
        manifest["rounds"],
        manifest["scale"],
        manifest["seed"],
    ) != (revision, 10, 1, 431):
        raise ValueError("unexpected runtime campaign")
    for line in (base / "SHA256SUMS").read_text().splitlines():
        sha, name = line.split()
        if digest((base / name).read_bytes()) != sha:
            raise ValueError(name)
    before, records, ids = campaign(
        OUT / "after",
        (SITE / "reference-after.txt").read_text(),
        "low-bilingual-typed-v1",
    )
    after, fresh, other_ids = campaign(
        trial,
        (SITE / "reference-efficient.txt").read_text(),
        "low-bilingual-efficient-v1",
    )
    if ids & other_ids:
        raise ValueError("reused request IDs")
    comparison = list(compare(before, after))
    replay = list(checked_replay(records, trial / "replay.csv", "typed"))
    archive = PUBLIC / "archive"
    archive.mkdir(parents=True, exist_ok=True)
    for line in (SITE / "archive.sha256").read_text().splitlines():
        sha, name = line.split()
        src = trial / "archive" / name
        if Path(name).name != name or digest(src.read_bytes()) != sha:
            raise ValueError("archive mismatch")
        shutil.copyfile(src, archive / name)
    pilot = list(
        development_usage(
            OUT / "development",
            (SITE / "reference-efficient.txt").read_text(),
            ids | other_ids,
        )
    )
    write_csv(PUBLIC / "development-usage.csv", pilot)
    write_csv(PUBLIC / "attempts.csv", records)
    write_csv(PUBLIC / "agents.csv", before)
    write_csv(PUBLIC / "attempts-after.csv", fresh)
    write_csv(PUBLIC / "agents-after.csv", after)
    write_csv(PUBLIC / "comparison.csv", comparison)
    write_csv(PUBLIC / "replay.csv", replay)
    shutil.copyfile(SITE / "reference-efficient.txt", PUBLIC / "reference-after.txt")
    for name in ["summary.csv", "samples.csv"]:
        shutil.copyfile(base / name, PUBLIC / name)
    for name in ["k.svg", "DepartureMono-Regular.woff2", "DepartureMono-LICENSE.txt"]:
        shutil.copyfile(
            ROOT.parents[1] / "utility-comparison/site/public" / name, PUBLIC / name
        )
    shutil.copyfile(SITE / "reference-after.txt", PUBLIC / "reference.txt")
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
                for t in before
                if t["task"] == r["task"] and t["language"] == r["language"]
            )
        )
        r["after"] = next(
            t
            for t in after
            if t["task"] == r["task"] and t["language"] == r["language"]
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
    html = html.replace("@REVISION", revision).replace("@SHORT", revision[:8])
    (PUBLIC / "index.html").write_text(html)
    print(len(records), "before and", len(fresh), "after attempts verified")


if __name__ == "__main__":
    build()
