"""Export a fully independent second agent campaign alongside the original."""

import json
import shutil

from run import digest, write_csv, ROOT
from six_prompts import MODEL, shared_reference
from six_snapshot import OUT, PUBLIC, SITE, authoring


def check_fresh(first, second):
    def ids(directory):
        return {
            json.loads(p.read_text())["request_id"] for p in directory.glob("*.receipt")
        }

    if ids(first) & ids(second):
        raise ValueError("reused model session across campaigns")


def main():
    page = PUBLIC / "data.json"
    data = json.loads(page.read_text())
    if (
        digest((ROOT / "target/release/kujo").read_bytes())
        != data["manifest"]["sha256"]["kujo"]
    ):
        raise ValueError("runtime changed")
    directory = OUT / "integer-api"
    check_fresh(OUT / "six", directory)
    original, _ = authoring(OUT / "six")
    for r in data["rows"]:
        record = original.pop((r["task"], r["language"]))
        if any(r[k] != v for k, v in record.items()):
            raise ValueError("primary scores changed")
    if original:
        raise ValueError("primary scores missing")
    totals, receipts = authoring(directory, regrade=True, integer_api=True)
    rows = [
        dict(task=t, language=lang, model=MODEL, **scores)
        for (t, lang), scores in totals.items()
    ]
    write_csv(PUBLIC / "signature-agents.csv", rows)
    write_csv(PUBLIC / "signature-attempts.csv", receipts)
    (PUBLIC / "signature-reference.txt").write_text(shared_reference(True))
    data.pop("partial", None)
    (PUBLIC / "partial-first.csv").unlink(missing_ok=True)
    data["signatures"] = rows
    page.write_text(json.dumps(data, ensure_ascii=False))
    for src, dest in [("six.html", "index.html"), ("six.js", "six.js")]:
        shutil.copyfile(SITE / src, PUBLIC / dest)
    print(len(rows), "jobs", len(receipts), "verified attempts")


if __name__ == "__main__":
    main()
