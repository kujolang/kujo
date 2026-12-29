"""Grade saved first answers without generating, repairing or changing official scores."""

import json
import shutil

from run import ROOT, digest, write_csv
from six_agents import completion
from six_prompts import EXT, LANG, MODEL, prompts, shared_reference
from six_snapshot import OUT, PUBLIC, SITE


def matched(rows):
    pairs = {(r["task"], r["language"]) for r in rows}
    if len(pairs) != len(rows) or any(lang not in LANG for _, lang in pairs):
        raise ValueError("invalid first attempts")
    tasks = sorted({t for t, _ in pairs if all((t, lang) in pairs for lang in LANG)})
    if not tasks or len(rows) >= 150:
        raise ValueError("expected a partial trial with matched tasks")
    summary = {}
    for lang in LANG:
        group = [r for r in rows if r["language"] == lang and r["task"] in tasks]
        summary[lang] = dict(
            passed=sum(r["passed"] for r in group),
            input=sum(r["input"] for r in group),
            output=sum(r["output"] for r in group),
        )
    return dict(received=len(rows), tasks=tasks, scores=summary)


def main():
    from six_grade import check

    page = PUBLIC / "data.json"
    data = json.loads(page.read_text())
    if (
        "signatures" in data
        or digest((ROOT / "target/release/kujo").read_bytes())
        != data["manifest"]["sha256"]["kujo"]
    ):
        raise ValueError("completed trial or changed runtime")
    folder = OUT / "integer-api"
    remaining = set(folder.glob("*.sol"))
    seen = {
        json.loads(p.read_text())["request_id"] for p in (OUT / "six").glob("*.receipt")
    }
    reference = shared_reference(True)
    rows = []
    for job in prompts():
        t, lang = job["task"], job["language"]
        path = folder / f"{t}-{lang}-1.sol"
        if path not in remaining:
            continue
        remaining.remove(path)
        code, request, usage = completion(path)
        prompt = job["prompt"] + "\n" + reference
        if (
            not request
            or request in seen
            or path.with_suffix(".txt").read_text() != prompt
            or path.with_suffix("." + EXT[lang]).read_text() != code
        ):
            raise ValueError(path)
        seen.add(request)
        rows.append(
            dict(
                task=t,
                language=lang,
                model=MODEL,
                passed=not check(t, lang, code),
                input=usage["input_tokens"],
                output=usage["output_tokens"],
                source_sha256=digest(code.encode()),
                full_prompt_sha256=digest(prompt.encode()),
            )
        )
    if remaining:
        raise ValueError("unexpected submissions")
    data["partial"] = matched(rows)
    for r in rows:
        r["matched"] = r["task"] in data["partial"]["tasks"]
    write_csv(PUBLIC / "partial-first.csv", rows)
    (PUBLIC / "signature-reference.txt").write_text(reference)
    page.write_text(json.dumps(data, ensure_ascii=False))
    for src, dest in [("six.html", "index.html"), ("six.js", "six.js")]:
        shutil.copyfile(SITE / src, PUBLIC / dest)
    print(data["partial"])


if __name__ == "__main__":
    main()
