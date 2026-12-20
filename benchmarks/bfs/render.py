"""Render parent edges, never consecutive dequeue positions."""

import json
import subprocess
from functools import lru_cache
from PIL import Image, ImageDraw, ImageFont
from verify import F, canonical, reference

INK, GRAY, ORANGE, RED = "#181819", "#57575B", "#FF5915", "#D84008"


@lru_cache(None)
def font(size, bold):
    for family in (
        "Inter-" + ("Bold" if bold else "Regular"),
        "DejaVuSans" + ("-Bold" if bold else ""),
        "/System/Library/Fonts/Supplemental/Arial" + (" Bold" if bold else ""),
    ):
        try:
            return ImageFont.truetype(family + ".ttf", size)
        except OSError:
            pass
    raise RuntimeError("Install Inter, DejaVu Sans or Arial")


def clock(times, seconds):
    points = sorted(set(t for t in times if t))
    splits = [0]
    for a, b in zip(points, points[1:]):
        if b > 2 * a:
            splits.append(a)
    splits.append(points[-1])
    segment = 11 / (len(splits) - 1)
    pos = min(max(0, seconds - 0.5), 11)
    i = min(len(splits) - 2, int(pos / segment))
    rate = (splits[i + 1] - splits[i]) / segment
    if seconds >= 11.5:
        return points[-1], 0
    return splits[i] + rate * (pos - i * segment), rate if seconds >= 0.5 else 0


def render(folder, report, preview=False, comparison=None):
    trace, path = reference(canonical(), 5, 93)
    maze = (F / "maze.txt").read_text().splitlines()
    entries = [
        report["implementations"].get(k)
        for k in (
            "llvm-fixed" if "llvm-fixed" in report["implementations"] else "vm-fixed",
            "rust-fixed",
            "rattle-fixed",
        )
    ]
    names = ["Kujo", "Rust", "Rattle"]
    caption = f"ROUND {report['round']:03}    /    {report['name'].upper()}    •    {report['count']:,} SOLVES    /    MEDIAN OF {report['samples']}"
    if comparison:
        names = ["Kujo baseline", "Kujo revised", "Rust"]
        entries = [comparison["implementations"]["vm-fixed"], *entries[:2]]
        caption = (
            f"{report['count']:,} SOLVES    /    ROUND {comparison['round']:03} MEDIAN OF {comparison['samples']}"
            f"    •    ROUND {report['round']:03} MEDIANS OF {report['samples']}"
        )
    if report.get("native_final"):
        names = ["Kujo VM", "Kujo AOT", "Rust"]
        caption = f"EXPERIMENTAL LLVM    /    {report['count']:,} SOLVES    /    MEDIAN OF {report['samples']}"
    times = [e["median_ns"] / 1e9 if e else None for e in entries]
    base = Image.new("RGB", (1920, 1080), "white")
    draw = ImageDraw.Draw(base)

    def label(x, y, s, size=26, color=INK, bold=False):
        draw.text((x, y), s, font=font(size, bold), anchor="mm", fill=color)

    def dot(p, r, c):
        x, y = p
        draw.ellipse((x - r, y - r, x + r, y + r), fill=c)

    def line(p, q, c, width):
        draw.line((p, q), fill=c, width=width)
        for point in (p, q):
            dot(point, width // 2, c)

    def point(x, v):
        return x + (v % 11 - 5) * 48, 510 + (v // 11 - 4) * 48

    label(960, 66, "BFS MAZE RACE", 60, bold=True)
    label(
        960,
        135,
        caption,
        25,
        GRAY,
    )
    centers = (340, 960, 1580)
    for x in (650, 1270):
        draw.line((x, 190, x, 885), "#E7E7E7", 2)
    for x, name, e in zip(centers, names, entries):
        label(x, 213, name, 48, bold=True)
        label(x, 263, e["label"] if e else "Unavailable on this host", 23, GRAY)
        for j, row in enumerate(maze):
            for i, ch in enumerate(row):
                if ch != "#":
                    continue
                p = x + (i - 11) * 24, 510 + (j - 9) * 24
                dot(p, 5, INK)
                for dx, dy in ((1, 0), (0, 1)):
                    if j + dy < 19 and i + dx < 23 and maze[j + dy][i + dx] == "#":
                        line(p, (p[0] + dx * 24, p[1] + dy * 24), INK, 10)
        for y in (294, 726):
            dot((x, y), 10, ORANGE)

    def ratio(k):
        val = report["comparison"][k]
        return f"{val:.3f}×" if val else "—"

    footer = (
        "Scaled replay of batch medians    /    Interpolated traversal    •    Baseline "
        + ratio("baseline_speedup")
        + "    /    Previous "
        + ratio("previous_round_speedup")
    )
    if report.get("native_final"):
        footer = (
            "Scaled replay of batch medians    /    Interpolated traversal    •    VM to AOT "
            + ratio("baseline_speedup")
        )
    label(
        960,
        1010,
        footer,
        24,
        GRAY,
    )

    def frame(sec):
        nonlocal draw
        im = base.copy()
        draw = ImageDraw.Draw(im)
        elapsed, rate = clock(times, sec)
        for x, t in zip(centers, times):
            if not t:
                label(x, 820, "No measurement", 32, GRAY)
                continue
            done = elapsed >= t
            count = len(trace) if done else int(len(trace) * (elapsed / t))
            for v, p in trace[:count]:
                line(point(x, p), point(x, v), "#FFD2BB" if done else ORANGE, 8)
            if count:
                line((x, 294), point(x, 5), ORANGE, 10)
            if done:
                for a, b in zip(path, path[1:]):
                    line(point(x, a), point(x, b), ORANGE, 13)
                line(point(x, 93), (x, 726), ORANGE, 10)
            elif count:
                dot(point(x, trace[count - 1][0]), 13, RED)
            label(
                x,
                777,
                f"{count} / 99 dequeued"
                + (f"    •    {len(path) - 1} moves" if done else ""),
                25,
                GRAY,
            )
            label(
                x,
                845,
                f"{min(t, elapsed) * 1000:,.3f} ms",
                40,
                RED if done else INK,
                True,
            )
        speed = (
            f"{rate:.4g}× playback" if rate else ("Finished" if elapsed else "Ready")
        )
        label(
            960,
            945,
            f"Shared clock   {elapsed * 1000:,.3f} ms     /     {speed}",
            31,
            INK,
            True,
        )
        return im

    frame(14).save(folder / "finish.png")
    if preview:
        return
    video = folder / f"round-{report['round']:03}-{report['name']}.mp4"
    if comparison:
        video = folder / "baseline-vs-current.mp4"
    tmp = video.with_suffix(".partial.mp4")
    cmd = [
        "ffmpeg",
        "-loglevel",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-s",
        "1920x1080",
        "-r",
        "30",
        "-i",
        "-",
        "-c:v",
        "libx264",
        "-threads",
        "3",
        "-preset",
        "veryfast",
        "-crf",
        "16",
        "-pix_fmt",
        "yuv420p",
        "-movflags",
        "+faststart",
        str(tmp),
    ]
    with subprocess.Popen(cmd, stdin=subprocess.PIPE) as proc:
        for i in range(420):
            proc.stdin.write(frame(i / 30).tobytes())
        proc.stdin.close()
        if proc.wait():
            raise RuntimeError("encoding failed")
    probe = subprocess.check_output(
        ["ffprobe", "-v", "error", "-show_streams", "-of", "json", tmp]
    )
    stream = json.loads(probe)["streams"][0]
    assert (
        stream["codec_name"],
        stream["pix_fmt"],
        stream["nb_frames"],
        float(stream["duration"]),
    ) == ("h264", "yuv420p", "420", 14)
    (folder / "ffprobe.json").write_bytes(probe)
    tmp.replace(video)
