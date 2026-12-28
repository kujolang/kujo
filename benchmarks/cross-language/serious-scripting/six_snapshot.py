"""Verify both six-way campaigns, then export only public artifacts."""

import argparse
import csv
import json
import math
import shutil
from statistics import median
from collections import Counter
from pathlib import Path

from run import HERE, cases, digest, write_csv, canonical
from six_agents import SETTINGS, REPAIR, completion
from six_prompts import LANG, EXT, prompts, MODEL, REFERENCE
from site_snapshot import aggregate, FIELDS

OUT = HERE / "output"
SITE = HERE / "site"
PUBLIC = OUT / "share/public/six"


def read(path):
    with path.open(newline="") as stream:
        return list(csv.DictReader(stream))


def verify_runtime(folder):
    manifest = json.loads((folder / "manifest.json").read_text())
    if (
        manifest["rounds"],
        manifest["warmups"],
        manifest["scale"],
        manifest["seed"],
    ) != (10, 2, 1, 431):
        raise ValueError("runtime protocol changed")
    names = set()
    for line in (folder / "SHA256SUMS").read_text().splitlines():
        checksum, name = line.split()
        if Path(name).name != name or digest((folder / name).read_bytes()) != checksum:
            raise ValueError(name)
        names.add(name)
    if names != {"manifest.json", "samples.csv", "summary.csv", "go-builds.csv"}:
        raise ValueError("missing artifact")
    inputs = dict(cases())
    keys = {(task, lang) for task in inputs for lang in LANG}
    samples = read(folder / "samples.csv")
    expected = {(t, lang, i) for (t, lang) in keys for i in range(-2, 10)}
    for r in samples:
        expected.remove((r["task"], r["language"], int(r["round"])))
    if expected:
        raise ValueError("missing samples")
    rows = read(folder / "summary.csv")
    for r in rows:
        task, lang = r["task"], r["language"]
        keys.remove((task, lang))
        group, _, raw, value = inputs[task]
        source = (HERE / "tasks" / (task + "." + EXT[lang])).read_bytes()
        if (
            r["group"] != group
            or r["input_sha256"] != digest(raw)
            or r["source_sha256"] != digest(source)
            or r["expected_sha256"] != digest(canonical(value).encode())
            or int(r["samples"]) != 10
        ):
            raise ValueError(task)
        for k in list(r):
            if k not in ("group", "task", "language") and not k.endswith("sha256"):
                r[k] = float(r[k])
                if not math.isfinite(r[k]):
                    raise ValueError(k)
    if keys:
        raise ValueError("missing tasks")
    builds = read(folder / "go-builds.csv")
    if len(builds) != 25 or {r["task"] for r in builds} != set(inputs):
        raise ValueError("missing builds")
    manifest["go_build_median_ms"] = median(float(r["warm_build_ms"]) for r in builds)
    return rows, manifest


def authoring(directory, regrade=False):
    ids = set()
    attempts = []
    totals = {}
    reference = REFERENCE.read_text()
    pending = set(directory.glob("*.sol"))
    receipts = set(directory.glob("*.receipt"))
    for job in prompts():
        task, lang = job["task"], job["language"]
        base = job["prompt"] + "\n" + reference
        chain = []
        for i in range(1, 4):
            stem = directory / f"{task}-{lang}-{i}"
            source = stem.with_suffix("." + EXT[lang])
            transcript = stem.with_suffix(".sol")
            receipt = stem.with_suffix(".receipt")
            pending.remove(transcript)
            receipts.remove(receipt)
            code, request, usage = completion(transcript)
            row = json.loads(receipt.read_text())
            prompt = stem.with_suffix(".txt").read_text()
            if i == 1 and prompt != base:
                raise ValueError("changed reference or prompt")
            if i > 1 and not prompt.startswith(
                base + REPAIR + chain[-1][1] + "\nFeedback: "
            ):
                raise ValueError("invalid repair")
            if not request or request in ids:
                raise ValueError("reused request")
            ids.add(request)
            expected = dict(
                task=task,
                language=lang,
                model=MODEL,
                settings=SETTINGS,
                trial="1",
                attempt=i,
                script=source.name,
                source_sha256=digest(code.encode()),
                prompt_sha256=job["prompt_sha256"],
                full_prompt_sha256=digest(prompt.encode()),
                request_id=request,
                **{k: usage[k] for k in FIELDS},
            )
            if source.read_text() != code or any(
                row[k] != v for k, v in expected.items()
            ):
                raise ValueError(stem)
            if regrade:
                from six_grade import check

                if (not check(task, lang, code)) != row["success"]:
                    raise ValueError(f"regrade mismatch {stem}")
            chain.append((row, code))
            attempts.append(
                {
                    k: row[k]
                    for k in (
                        "task",
                        "language",
                        "model",
                        "attempt",
                        "success",
                        *FIELDS,
                        "source_sha256",
                        "full_prompt_sha256",
                    )
                }
            )
            if row["success"]:
                break
        totals[task, lang] = aggregate(chain, SETTINGS)
    if receipts or pending or len(totals) != 150:
        raise ValueError("campaign incomplete")
    return totals, attempts


def build(runtime_only=False, regrade=False):
    base = OUT / "six-runtime"
    rows, manifest = verify_runtime(base)
    if not runtime_only:
        totals, attempts = authoring(OUT / "six", regrade)
        for r in rows:
            r.update(totals[r["task"], r["language"]])
    PUBLIC.mkdir(exist_ok=True, parents=True)
    if not runtime_only:
        write_csv(PUBLIC / "attempts.csv", attempts)
        write_csv(
            PUBLIC / "agents.csv",
            [
                dict(task=t, language=lang, model=MODEL, **v)
                for (t, lang), v in totals.items()
            ],
        )
        print(Counter(row["language"] for row in attempts))
    for file in ["summary.csv", "samples.csv", "go-builds.csv"]:
        shutil.copyfile(base / file, PUBLIC / file)
    shutil.copyfile(REFERENCE, PUBLIC / "reference.txt")
    (PUBLIC / "prompts.jsonl").write_text(
        "".join(json.dumps(p) + "\n" for p in prompts())
    )
    (PUBLIC / "data.json").write_text(
        json.dumps(dict(rows=rows, manifest=manifest, model=MODEL), ensure_ascii=False)
    )
    for suffix in ["html", "js", "css"]:
        shutil.copyfile(
            SITE / ("six." + suffix),
            PUBLIC / ("index.html" if suffix == "html" else "six." + suffix),
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--runtime-only", action="store_true")
    parser.add_argument("--regrade", action="store_true")
    args = parser.parse_args()
    build(args.runtime_only, args.regrade)
