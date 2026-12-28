"""Independent, metered project maintenance trial. Uses the six-language macOS grader."""

import argparse
import json
import random
import subprocess
import tempfile
from pathlib import Path

import run
import six_agents as agent
from six_prompts import LANG, EXT, shared_reference
from six_grade import CMDS, execute
from six_snapshot import OUT

MODEL = "gpt-5.6-luna"
DEST = OUT / "center-dev-flags"
STAGES = ["Build", "Extend", "Migrate"]
SPEC = [
    """Build a local incident reporting CLI. Read JSON file input (array of objects with string id, string team and nonnegative integer cost). Read policy.json with integer min and string array teams. Deliver default policy {"min":5,"teams":["ops","ai"]}. Emit only JSON object mapping team to summed cost of events whose team is listed and cost >= min. Omit teams without accepted events. Each event counts independently. Policy changes at runtime without edits.""",
    """Extend the incident CLI for replayed logs. Add boolean dedup to policy.json (default true). When enabled only the first event for each id counts, globally BEFORE filtering. When disabled or absent keep the prior behavior.""",
    """Migrate to two input formats. Also accept {"events":[...]} in input. Add optional per-team integer thresholds via policy key overrides (default {"ai":9}). For listed teams this replaces min, including when the override is zero. Omit overrides to use min. Keep all prior features and legacy formats.""",
]


GUIDED = OUT / "center-dev-guide"


def project_reference(guided=False):
    # One shared reference, including the new API signature, for every language.
    reference = (
        shared_reference(True)
        .split("\n", 1)[1]
        .replace(
            "get(d,key,default).",
            "get(d,key,default). config_flag(d,key) returns a Boolean, false if missing, and requires a Boolean when present.",
        )
    )

    if guided:
        reference += "\n" + (run.ROOT / "docs/AGENT_CONFIGURATION.md").read_text()
    return reference


def prompt(lang, stage, prior, guided=False):
    return (
        f"""Write a standalone {LANG[lang]} project, standard library only, no tools. Return the entire source, then a line containing exactly ---POLICY--- then the complete default policy.json. No markdown. The default policy must include the defaults from all stages. Your program runs in the directory with both files.
Technical reference:
{project_reference(guided)}
Requirements through this version:
"""
        + "\n".join(SPEC[: stage + 1])
        + ("\nPrevious submission to maintain:\n" + prior if prior else "")
    )


def ask(path, text):
    agent.CLI[agent.CLI.index("-m") + 1] = MODEL
    return agent.generate(path, text)


def policy(stage):
    p = dict(min=5, teams=["ops", "ai"])
    if stage >= 1:
        p["dedup"] = True
    if stage >= 2:
        p["overrides"] = {"ai": 9}
    return p


def expected(events, p):
    totals = {}
    seen = set()
    for e in events:
        if p.get("dedup") and e["id"] in seen:
            continue
        seen.add(e["id"])
        team = e["team"]
        if team in p["teams"] and e["cost"] >= p.get("overrides", {}).get(
            team, p["min"]
        ):
            totals[team] = totals.get(team, 0) + e["cost"]
    return totals


def fixtures(stage):
    rng = random.Random(304)
    events = [
        dict(id=str(i), team=t, cost=c)
        for i, t, c in [
            (1, "dev", 1),
            (1, "ops", 99),
            (2, "ai", 5),
            (2, "ai", 7),
            (3, "ops", 5),
            (4, "dev", 0),
            (5, "ai", 9),
        ]
    ]
    big = [
        dict(
            id=str(rng.randrange(400)),
            team=rng.choice(["ops", "ai", "dev", "qa"]),
            cost=rng.randrange(13),
        )
        for _ in range(900)
    ]
    for version in range(stage + 1):
        p = policy(version)
        other = {**p, "min": 8, "teams": ["dev", "ops"]}
        if version == 1:
            other["dedup"] = False
        if version == 2:
            other["overrides"] = {"ops": 10, "dev": 0}
        for data, config in [
            ([], p),
            (events, p),
            (events, other),
            (big, p),
            (big, other),
        ]:
            yield data, config, expected(data, config)
            if stage == 2:
                yield dict(events=data), config, expected(data, config)


def grade(lang, stage, code):
    parts = code.split("\n---POLICY---\n")
    if len(parts) != 2:
        return "Expected source then ---POLICY--- then policy JSON."
    try:
        run.check(parts[1].encode(), policy(stage))
    except ValueError:
        return "Default policy is incorrect."
    with tempfile.TemporaryDirectory() as directory:
        wd = Path(directory).resolve()
        src = wd / ("main." + EXT[lang])
        src.write_text(parts[0])
        cmd = [*CMDS[lang], str(src)]
        try:
            if lang == "go":
                binary = wd / "program"
                build = execute(
                    [cmd[0], "build", "-buildvcs=false", "-o", str(binary), str(src)],
                    wd,
                    True,
                )
                if build.returncode or build.stderr:
                    return (
                        "Compile error: "
                        + build.stderr.decode(errors="replace").replace(
                            str(wd), "WORK"
                        )[:450]
                    )
                cmd = [str(binary)]
            for data, p, want in fixtures(stage):
                (wd / "policy.json").write_text(json.dumps(p))
                (wd / "input").write_text(json.dumps(data))
                proc = execute(cmd, wd)
                if proc.returncode or proc.stderr:
                    return (
                        "Execution error: "
                        + proc.stderr.decode(errors="replace").replace(str(wd), "WORK")[
                            :450
                        ]
                    )
                try:
                    run.check(proc.stdout, want)
                except ValueError:
                    return "Incorrect JSON object. Check filtering, policy defaults and legacy cases."
        except subprocess.TimeoutExpired:
            return "Timeout."
    return ""


def main(guided=False):
    dest = GUIDED if guided else DEST
    dest.mkdir(exist_ok=True)
    history = {lang: "" for lang in LANG}
    seen = set()
    rows = []
    for stage in range(3):
        langs = list(LANG)
        for lang in langs[stage:] + langs[:stage]:
            base = prompt(lang, stage, history[lang], guided)
            text = base
            for n in range(1, 4):
                stem = dest / f"{lang}-{stage}-{n}"
                code, request, usage = ask(stem, text)
                if not request or request in seen:
                    raise ValueError("duplicate session")
                seen.add(request)
                error = grade(lang, stage, code)
                row = dict(
                    language=lang,
                    stage=STAGES[stage],
                    attempt=n,
                    model=MODEL,
                    passed=int(not error),
                    fixtures=sum(1 for _ in fixtures(stage)),
                    source_hash=run.digest(code.encode()),
                    prompt_hash=run.digest(text.encode()),
                    **usage,
                )
                file = stem.with_suffix(".receipt")
                if file.exists() and json.loads(file.read_text()) != row:
                    raise ValueError("grade drift")
                file.write_text(json.dumps(row))
                rows.append(row)
                print(
                    stem.name, usage["output_tokens"], error[:80] or "PASS", flush=True
                )
                history[lang] = code
                if not error:
                    break
                text = (
                    base
                    + "\nRepair this attempt and return both files in full:\n"
                    + code
                    + "\nFeedback: "
                    + error
                )
    run.write_csv(dest / "development.csv", rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--generate", required=True, action="store_true")
    parser.add_argument("--guide", action="store_true")
    main(parser.parse_args().guide)
