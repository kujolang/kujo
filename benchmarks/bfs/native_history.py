"""Generate the experimental history separately from the default VM scoreboard."""

import json
from statistics import median
from measure import ROOT


def history():
    items = []
    binaries = {}
    for p in sorted((ROOT / "llvm").glob("round-*/benchmark.json")):
        row = json.loads(p.read_text())
        folder = p.parent
        if not (folder / row["video"]).exists():
            continue
        rows = row["implementations"]
        items.append(
            dict(
                folder="llvm/" + folder.name,
                level=row["round"],
                name=row["name"],
                video=row["video"],
                control=row["control"],
                before=rows["control-fixed"]["median_ns"],
                after=rows["llvm-fixed"]["median_ns"],
                rust=rows["rust-fixed"]["median_ns"],
                paired=median(row["paired"]["fixed"]),
                dynamic=median(row["paired"]["dynamic"]),
                wins=sum(x > 1 for x in row["paired"]["fixed"]),
            )
        )
        binaries[rows["llvm-fixed"]["binary_sha256"]] = items[-1]
    for summary in sorted(
        (ROOT / "llvm").glob("controls-*/confirmation/benchmark.json"), reverse=True
    ):
        video = summary.with_name("baseline-vs-current.mp4")
        if items and video.is_file():
            data = json.loads(summary.read_text())
            item = binaries.get(data["implementations"]["llvm-fixed"]["binary_sha256"])
            if item is None or "confirmation" in item:
                continue
            item["confirmation"] = dict(
                video=str(video.relative_to(ROOT)),
                samples=data["samples"],
                times=[
                    data["implementations"][key]["median_ns"]
                    for key in ["vm-fixed", "llvm-fixed", "rust-fixed"]
                ],
            )
    return items


def inject(src, rows):
    return src.replace("/*NATIVE*/", json.dumps(rows).replace("<", "\\u003c"))


def charts():
    rows = history()
    for i, r in enumerate(rows):
        folder = ROOT / r["folder"]
        chart = [
            '<svg xmlns="http://www.w3.org/2000/svg" width="950" height="620" font-family="sans-serif"><rect width="100%" height="100%" fill="white"/><text x="30" y="36" font-size="21">Kujo LLVM · fixed queue · median seconds</text>'
        ]
        for j, q in enumerate(rows[: i + 1]):
            y = 75 + j * 45
            width = 580 * q["after"] / max(x["after"] for x in rows[: i + 1])
            chart.append(
                f'<text x="30" y="{y}">{q["level"]} · {q["name"]}</text><rect x="200" y="{y - 16}" width="{width}" height="18" fill="#FF5915"/><text x="{215 + width}" y="{y}">{q["after"] / 1e9:.4f}</text>'
            )
        (folder / "history.svg").write_text("".join(chart) + "</svg>")
    return rows


if __name__ == "__main__":
    charts()
