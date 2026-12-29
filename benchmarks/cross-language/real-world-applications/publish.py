"""Derive all public values from verified samples. No pooled cross-task ranking."""

import csv
import json
import re
import shutil
import zipfile
from pathlib import Path
from campaign import HERE, APPS, save, sha, summarize, verify

WEB = HERE / "output/public/center/applications"


def source_stats(cfg, language):
    app = (HERE / "optimizations" if cfg["track"] == "C" else APPS) / cfg["app"]
    ext = ".py" if language == "python" else ".kujo"
    extra = int(language == "python" and cfg["track"] == "B")
    files = [
        p
        for p in app.glob("*" + ext)
        if not p.name.startswith("test_")
        and p.name != "case.py"
        and not (extra and p.name == "main.py" and cfg["app"][:2] in ("02", "04"))
        and (extra or p.name != "ecosystem.py")
    ]
    texts = [p.read_text() for p in files]
    lines = [line for t in texts for line in t.splitlines()]
    return dict(
        files=len(files),
        lines=len(lines),
        nonblank=sum(bool(line.strip()) for line in lines),
        bytes=sum(len(t.encode()) for t in texts),
        tokens=sum(len(re.findall(r"\w+|[^\s\w]", t)) for t in texts),
        dependencies=extra * (2 if cfg["app"].startswith("01") else 1),
    )


def csv_file(path, rows):
    with path.open("w", newline="") as f:
        w = csv.DictWriter(
            f, fieldnames=list(dict.fromkeys(k for row in rows for k in row))
        )
        w.writeheader()
        w.writerows(rows)


def series(d, language):
    rows = [
        s["metrics"]
        for s in d["samples"]
        if s["round"] >= 0 and s["language"] == language
    ]
    return {
        k: summarize([row[k] for row in rows])
        for k in sorted(set.intersection(*(set(r) for r in rows)))
    }


def regression(before, after):
    for d in (before, after):
        verify(d)
    for k in (
        "inputs",
        "sources",
        "app",
        "track",
        "profile",
        "n",
        "c",
        "seconds",
        "rounds",
        "warmups",
    ):
        if before["config"][k] != after["config"][k]:
            raise ValueError("incompatible " + k)
    a, b = [d["config"]["environment"] for d in (before, after)]
    for k in ("os", "arch", "hardware", "python", "packages", "controller"):
        if a[k] != b[k]:
            raise ValueError("incompatible " + k)
    results = []
    for lang in ("kujo", "python"):
        old, new = series(before, lang), series(after, lang)
        for metric in ("wall_ms", "rss_mib"):
            first, last = old[metric], new[metric]
            change = last["median"] / first["median"] - 1
            limit = max(
                0.10,
                3 * max(first["mad"] / first["median"], last["mad"] / last["median"]),
            )
            results.append(
                dict(
                    language=lang,
                    metric=metric,
                    change=change,
                    limit=limit,
                    review=change > limit,
                )
            )
    return results


def export(files):
    WEB.mkdir(parents=True, exist_ok=True)
    for f in ["app.css", "app.js", "index.html"]:
        shutil.copy(HERE / "site" / f, WEB)
    shutil.copy(
        HERE.parent / "serious-scripting/site/center.html", WEB.parent / "index.html"
    )
    for f in HERE.glob("*.md"):
        shutil.copy(f, WEB)
    for folder, prefix in (("paired", ""), ("http-controls", "http-")):
        controls = HERE / "reports" / folder
        if not controls.exists():
            continue
        from compare import compare

        rows = []
        for kind in ("scripts", "applications"):
            path = controls / (kind + ".csv")
            with path.open() as f:
                for row in csv.DictReader(f):
                    row["round"] = int(row["round"])
                    for key in ("wall_ms", "cpu_ms", "rss_mib"):
                        row[key] = float(row[key])
                    rows.append(row)
            shutil.copyfile(path, WEB / (prefix + path.name))
        info = json.loads((controls / "comparison.json").read_text())
        changes = list(compare(rows, info["rounds"]))
        if len(changes) != 81:
            raise ValueError("expected 25 scripts and two applications")
        csv_file(WEB / (prefix + "changes.csv"), changes)
        if (WEB / (prefix + "changes.csv")).read_text() != (
            controls / "changes.csv"
        ).read_text():
            raise ValueError("comparison drift")
        save(WEB / (prefix + "controls.json"), dict(info, changes=changes))
    gaps = HERE / "gaps.json"
    if gaps.exists():
        shutil.copyfile(gaps, WEB / "gaps.json")
    builds = json.loads((HERE / "builds.json").read_text())
    shutil.copyfile(HERE / "builds.json", WEB / "builds.json")
    windows = HERE / "reports/windows.json"
    if windows.exists():
        from windows import verify_windows

        verify_windows(json.loads(windows.read_text()))
        shutil.copyfile(windows, WEB / windows.name)
    summaries = []
    samples = []
    flat = []
    envs = {}
    (WEB / "raw").mkdir(exist_ok=True)
    for path in files:
        d = json.loads(path.read_text())
        verify(d)
        cfg = d["config"]
        e = cfg["environment"]
        raw = "raw/" + d["id"] + ".json"
        if raw in envs:
            raise ValueError("duplicate campaign")
        envs[raw] = e
        shutil.copyfile(path, WEB / raw)
        fields = {
            k: cfg[k]
            for k in (
                "app",
                "n",
                "c",
                "seconds",
                "track",
                "profile",
                "rounds",
                "warmups",
            )
        }
        fields.update(
            raw=raw,
            runtime=next(
                (builds[h]["revision"] for h in e["executables"].values() if h in builds),
                e.get("runtime_revision", d["revision"]),
            ),
            revision=d["revision"],
            date=d["date"][:10],
            python=e["python"].split()[0],
            kujo=e["kujo"],
            os=e["os"],
            arch=e["arch"],
        )
        for s in d["samples"]:
            samples.append(
                dict(
                    fields,
                    language=s["language"],
                    round=s["round"],
                    ok=s["ok"],
                    **s["metrics"],
                )
            )
        for lang in ("kujo", "python"):
            metrics = series(d, lang)
            source = source_stats(cfg, lang)
            summaries.append(
                dict(
                    fields,
                    language=lang,
                    metrics=metrics,
                    source=source,
                    verified=True,
                    intervals=[
                        s["intervals"]
                        for s in d["samples"]
                        if s["language"] == lang and s["round"] >= 0 and cfg["seconds"]
                    ],
                )
            )
            flat.append(
                dict(
                    fields,
                    language=lang,
                    **source,
                    **{k: v["median"] for k, v in metrics.items()},
                )
            )
    save(WEB / "summary.json", summaries)
    save(WEB / "environment.json", envs)
    csv_file(WEB / "samples.csv", samples)
    csv_file(WEB / "summary.csv", flat)


def archive(root, paths, name):
    with zipfile.ZipFile(root / name, "w", zipfile.ZIP_DEFLATED) as z:
        for p in sorted(paths):
            if p.is_file():
                z.write(p, p.relative_to(root))
    with zipfile.ZipFile(root / name) as z:
        if z.testzip() or not z.namelist():
            raise ValueError("archive failed")
        for f in z.namelist():
            if z.read(f) != (root / f).read_bytes():
                raise ValueError(f)


def bundle():
    archive(WEB, (WEB / "graphics").glob("*"), "graphics.zip")
    archive(
        WEB,
        [
            *WEB.glob("*.md"),
            *WEB.glob("*.csv"),
            *WEB.glob("*.json"),
            *WEB.glob("raw/*.json"),
        ],
        "evidence.zip",
    )
    (WEB / "SHA256SUMS").write_text(
        "".join(
            f"{sha(p)}  {p.relative_to(WEB)}\n"
            for p in sorted(WEB.rglob("*"))
            if p.is_file() and p.name != "SHA256SUMS"
        )
    )


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser()
    parser.add_argument("paths", nargs="*", type=Path)
    args = parser.parse_args()
    if args.paths:
        print(json.dumps(regression(*(json.loads(p.read_text()) for p in args.paths))))
    else:
        bundle()
