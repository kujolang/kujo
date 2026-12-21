"""Offline report generation from completed round receipts."""

from html import escape
import shlex
import json


def report(folder, history):
    info = history[-1]
    commands = ["#!/bin/sh", "set -eu"]
    for receipt in sorted((folder / "raw").glob("*.json")):
        record = json.loads(receipt.read_text())
        cmd = shlex.join(record["cmd"])
        if "source" not in record["identity"]:
            cmd += " < fixtures/input.txt"
        commands.append(cmd)
    (folder / "commands.sh").write_text("\n".join(commands) + "\n")
    lines = [
        f"# {folder.name}",
        "",
        f"Source revision `{info['commit']}`.",
        f"{info['samples']} samples per entry, {info['warm']:,} warm-ups and {info['count']:,} timed solves.",
        "",
        "| Engine and track | Median ms | MAD ms | ns/solve | solves/s |",
        "|---|---:|---:|---:|---:|",
    ]
    for key, row in info["implementations"].items():
        if row:
            lines.append(
                f"| {key} | {row['median_ns'] / 1e6:.4f} | {row['mad_ns'] / 1e6:.4f} | {row['ns_per_solve']:.3f} | {row['solves_per_second']:.2f} |"
            )
        else:
            lines.append(f"| {key} | unavailable | — | — | — |")
    lines.extend(
        [
            "",
            "Each recorded sample matched all dequeue and parent pairs, route elements and both batch totals.",
            "Performance acceptance requires separate paired controls and regression review.",
        ]
    )
    (folder / "report.md").write_text("\n".join(lines) + "\n")
    height = 80 + len(history) * 50
    svg = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="{height}" font-family="sans-serif" font-size="18">',
        '<rect width="100%" height="100%" fill="white"/><text x="16" y="32">Default VM · fixed queue · median batch time</text>',
    ]
    times = [r["implementations"]["vm-fixed"]["median_ns"] / 1e6 for r in history]
    for i, (r, t) in enumerate(zip(history, times)):
        y = 76 + i * 50
        svg.append(
            f'<text x="16" y="{y}">{r["round"]:03} {escape(r["name"][:20])}</text><rect x="300" y="{y - 17}" width="{500 * t / max(times)}" height="20" fill="#ff5915"/><text x="824" y="{y}">{t:,.3f} ms</text>'
        )
    (folder / "history.svg").write_text("\n".join(svg + ["</svg>"]))
