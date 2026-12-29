"""Publish only validated complete center suites; no local paths, prompts or model IDs for sessions."""

import json
import math
import shutil
from collections import defaultdict
from statistics import median
import run
from center_load import CONCURRENT, TASKS, WIDTHS, SIZES, ROUNDS, DEST, fixture
from center_dev import (
    DEST as DEVELOPMENT,
    GUIDED,
    STAGES,
    MODEL,
    fixtures,
    prompt,
    project_reference,
)
from center_pairs import RUNTIME, summarize
from six_snapshot import verify_runtime, OUT
from six_agents import completion
from six_prompts import LANG
from six_snapshot import PUBLIC, SITE, read

CENTER = PUBLIC.parent / "center"


def positive(x):
    x = float(x)
    if not math.isfinite(x) or x <= 0:
        raise ValueError("invalid measurement")
    return x


def load_summary(rows, parallel):
    tasks, levels = (CONCURRENT, WIDTHS) if parallel else (TASKS, SIZES)
    measures = (
        ["batch_ms", "jobs_s"]
        if parallel
        else ["wall_ms", "rss_bytes", "user_ms", "system_ms"]
    )
    groups = defaultdict(list)
    for row in rows:
        groups[row["task"], int(row["level"]), row["language"]].append(row)
    output = []
    for task in tasks:
        for x in levels:
            raw, _ = fixture(task, 100 if parallel else x)
            fingerprint = run.digest(raw)
            for lang in LANG:
                samples = groups.pop((task, x, lang), [])
                if sorted(int(r["round"]) for r in samples) != list(
                    range(-1, ROUNDS)
                ) or sorted(int(r["position"]) for r in samples) != list(range(6)):
                    raise ValueError("incomplete or duplicate rotation")
                for r in samples:
                    if r["input_sha256"] != fingerprint or int(r["input_bytes"]) != len(
                        raw
                    ):
                        raise ValueError("input drift")
                    if parallel and not math.isclose(
                        positive(r["batch_ms"]) * positive(r["jobs_s"]), 8000
                    ):
                        raise ValueError("wrong batch size")
                timed = [r for r in samples if int(r["round"]) >= 0]
                output.append(
                    dict(
                        task=task,
                        level=x,
                        language=lang,
                        input_bytes=len(raw),
                        **{k: median(positive(r[k]) for r in timed) for k in measures},
                    )
                )
    if groups:
        raise ValueError("unexpected tasks")
    return output


def development(guided=False):
    dest = GUIDED if guided else DEVELOPMENT
    rows = read(dest / "development.csv")
    found = set()
    ids = set()
    out = []
    for lang in LANG:
        code = ""
        for version, stage in enumerate(STAGES):
            group = [r for r in rows if r["language"] == lang and r["stage"] == stage]
            if not 1 <= len(group) <= 3:
                raise ValueError("missing stage")
            base = prompt(lang, version, code, guided)
            for n, r in enumerate(group, 1):
                path = dest / f"{lang}-{version}-{n}"
                receipt = json.loads(path.with_suffix(".receipt").read_text())
                source, session, usage = completion(path.with_suffix(".sol"))
                text = path.with_suffix(".txt").read_text()
                if (
                    not session
                    or session in ids
                    or (n == 1 and text != base)
                    or (
                        n > 1
                        and not text.startswith(
                            base
                            + "\nRepair this attempt and return both files in full:\n"
                            + code
                            + "\nFeedback: "
                        )
                    )
                ):
                    raise ValueError("invalid attempt chain")
                if (
                    receipt["passed"] not in (0, 1)
                    or (n < len(group) and receipt["passed"])
                    or (n == len(group) and n < 3 and not receipt["passed"])
                ):
                    raise ValueError("missing or extra repairs")
                expected = dict(
                    language=lang,
                    stage=stage,
                    model=MODEL,
                    attempt=n,
                    passed=receipt["passed"],
                    fixtures=sum(1 for _ in fixtures(version)),
                    source_hash=run.digest(source.encode()),
                    prompt_hash=run.digest(text.encode()),
                    **usage,
                )
                if expected != receipt or {k: str(v) for k, v in expected.items()} != r:
                    raise ValueError("receipt mismatch")
                ids.add(session)
                found.add(path.with_suffix(".sol"))
                code = source
                out.append(expected)
    if len(out) != len(rows) or set(dest.glob("*.sol")) != found:
        raise ValueError("unexpected answers")
    return out


def main():
    data = json.loads((PUBLIC / "data.json").read_text())
    if len(data["rows"]) != 150 or len(data["before"]["rows"]) != 150:
        raise ValueError("incomplete baseline")
    previous = json.loads((OUT / "center-before/site/results.json").read_text())
    runtime, manifest = verify_runtime(RUNTIME)
    if previous["manifest"]["sha256"] != data["manifest"]["sha256"]:
        raise ValueError("previous benchmark mismatch")
    for lang in LANG:
        if (
            lang != "kujo"
            and previous["manifest"]["sha256"][lang] != manifest["sha256"][lang]
        ):
            raise ValueError("changed toolchain: " + lang)
    if (
        run.digest((run.ROOT / "target/release/kujo").read_bytes())
        != manifest["sha256"]["kujo"]
    ):
        raise ValueError("changed Kujo binary")
    prior = {(r["language"], r["task"]): r for r in previous["rows"]}
    # Only historical authoring fields survive. Never relabel old time or CPU data.
    data["rows"] = []
    for row in runtime:
        old = prior.pop((row["language"], row["task"]))
        if any(
            row[k] != old[k]
            for k in ("source_sha256", "expected_sha256", "input_sha256")
        ):
            raise ValueError("changed reference task")
        data["rows"].append({**old, **row})
    if prior:
        raise ValueError("missing reference task")
    data["manifest"] = manifest
    data["before"] = {
        k: previous[k] for k in ("rows", "manifest", "development", "scale", "parallel")
    }
    data["pairControl"] = summarize(read(DEST / "pairs-control.csv"))
    raw = read(RUNTIME / "samples.csv")
    for r in data["rows"]:
        samples = [
            s
            for s in raw
            if s["language"] == r["language"]
            and s["task"] == r["task"]
            and int(s["round"]) >= 0
        ]
        if len(samples) != 10:
            raise ValueError("missing samples")
        r["cpu_ms"] = median(
            float(s["user_ms"]) + float(s["system_ms"]) for s in samples
        )
    data["build"] = read(RUNTIME / "go-builds.csv")
    data["scale"] = load_summary(read(DEST / "scale.csv"), False)
    data["parallel"] = load_summary(read(DEST / "parallel.csv"), True)
    data["development"] = development()
    oldids = {
        completion(p)[1] for p in (OUT / "center-before/center-dev").glob("*.sol")
    }
    newids = {completion(p)[1] for p in DEVELOPMENT.glob("*.sol")}
    if oldids & newids or len(oldids) != len(previous["development"]):
        raise ValueError("unverified independent sessions")
    data["guided"] = development(True)
    guide_ids = {completion(p)[1] for p in GUIDED.glob("*.sol")}
    if guide_ids & (oldids | newids):
        raise ValueError("reused guided sessions")
    data["variant"] = summarize(read(DEST / "local-control.csv"))
    CENTER.mkdir(exist_ok=True)
    run.write_csv(CENTER / "guided.csv", data["guided"])
    (CENTER / "guide.txt").write_text(project_reference(True))
    shutil.copyfile(DEST / "local-control.csv", CENTER / "local-control.csv")
    for file in ["incident.kujo", "pairs-local.kujo"]:
        shutil.copyfile(run.HERE / "variants" / file, CENTER / (file + ".txt"))
    (CENTER / "project-reference.txt").write_text(project_reference())
    for src, name in [
        (RUNTIME / "samples.csv", "runtime.csv"),
        (RUNTIME / "go-builds.csv", "builds.csv"),
        (DEST / "pairs-control.csv", "pairs-control.csv"),
    ]:
        shutil.copyfile(src, CENTER / name)
    for key in ["development", "parallel", "scale"]:
        run.write_csv(CENTER / ("previous-" + key + ".csv"), previous[key])
    for stem in ["scale", "parallel"]:
        shutil.copyfile(DEST / (stem + ".csv"), CENTER / (stem + ".csv"))
        run.write_csv(CENTER / (stem + "-summary.csv"), data[stem])
    run.write_csv(CENTER / "development.csv", data["development"])
    run.write_csv(CENTER / "baseline.csv", data["rows"])
    (CENTER / "results.json").write_text(json.dumps(data, allow_nan=False))
    for file in ["center.css", "center.js", "center.html"]:
        shutil.copyfile(
            SITE / file, CENTER / ("index.html" if file.endswith("html") else file)
        )
    shutil.copyfile(SITE / "six.html", PUBLIC / "index.html")
    root = PUBLIC.parent / "index.html"
    html = root.read_text()
    anchor = '<a href="six/">Six-language comparison ↗</a>'
    if 'href="center/"' not in html and anchor in html:
        root.write_text(
            html.replace(
                anchor,
                '<a href="center/">Kujo Benchmark Center ↗</a>\n    ' + anchor,
                1,
            )
        )
    print(
        "Verified", len(data["scale"]), len(data["parallel"]), len(data["development"])
    )


if __name__ == "__main__":
    main()
