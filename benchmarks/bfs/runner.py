import argparse
import csv
import datetime
import json
import platform
import re
import subprocess
import sys
from pathlib import Path

from evidence import report
from measure import ROOT, measure, stats
from parity import verify
from render import render
from verify import F, canonical, digest


def output(*cmd):
    return subprocess.check_output(cmd, text=True).strip()


def save(file, value):
    tmp = file.with_suffix(".tmp")
    tmp.write_text(json.dumps(value, indent=2) + "\n")
    tmp.replace(file)


def history():
    return [
        (p.parent, json.loads(p.read_text()))
        for p in sorted(ROOT.glob("round-*/benchmark.json"))
    ]


def lookup(number):
    matches = [item for item in history() if item[1]["round"] == number]
    if len(matches) != 1:
        raise SystemExit(f"No unique finished round {number}")
    return matches[0]


def compare(old, new):
    assert (old["count"], old["warm"]) == (new["count"], new["warm"])
    result = {}
    for k, v in new["implementations"].items():
        if k.endswith("-dynamic") and old.get("dynamic_revision", 1) != new.get(
            "dynamic_revision", 1
        ):
            continue
        original = old["implementations"].get(k)
        if v and original:
            ratio = original["median_ns"] / v["median_ns"]
            result[k] = dict(
                speedup=ratio,
                reduction_percent=100 * (1 - 1 / ratio),
                investigate=v["median_ns"] > original["median_ns"] * 1.03,
            )
    return result


def build(args):
    ROOT.mkdir(parents=True, exist_ok=True)
    if not args.binary:
        subprocess.run(
            ["cargo", "build", "--release", "--locked", "--bin", "kujo"],
            cwd="../..",
            check=True,
        )
        args.binary = Path("../../target/release/kujo").resolve()
    # A failed post-link strip can leave a truncated artifact even when
    # Cargo returns zero. Fail before admitting or timing any samples.
    if not output(args.binary, "--version").startswith("kujo "):
        raise SystemExit("Invalid Kujo runtime")
    if not args.native:
        args.native = ROOT / "bfs"
        subprocess.run(
            [
                "rustc",
                "-C",
                "opt-level=3",
                "--emit=asm,link",
                "--out-dir",
                ROOT,
                "native/bfs.rs",
            ],
            check=True,
        )


def campaign(args):
    baseline = args.action in ("all", "baseline")
    name = "baseline" if baseline else args.name
    if not name or not re.fullmatch("[a-z0-9-]+", name):
        raise SystemExit("Supply --name with lowercase letters, digits or hyphens")
    number = 0 if baseline else args.round
    if number is None:
        number = max(r["round"] for _, r in history()) + 1
    folder = ROOT / f"round-{number:03}-{name}"
    if (folder / "benchmark.json").exists():
        raise SystemExit("Completed round. Use render or a new round number.")
    if any(p != folder for p in ROOT.glob(f"round-{number:03}-*")):
        raise SystemExit("Another round has this number")
    folder.mkdir(parents=True, exist_ok=True)
    canonical()
    build(args)
    engines = args.engines.split(",")
    if not set(engines) <= {"vm", "interpreter", "jit"}:
        raise SystemExit("Unknown engine")
    if "vm" not in engines or args.samples < 3 or args.samples % 2 == 0:
        raise SystemExit("Race needs VM and odd sample count >= 3")
    configs = {e: (args.binary, e) for e in engines}
    if args.release:
        configs.update({"release-" + e: (args.release, e) for e in engines})
    if args.control:
        if args.samples < 5:
            raise SystemExit("Paired comparisons require five samples or more")
        configs = {"control": (args.control, "vm"), **configs}
    if args.data:
        if not output(args.data, "--version").startswith("kujo-data "):
            raise SystemExit("Expected the experimental kujo-data runner")
        configs["data"] = (args.data, "vm")
    configs["rust"] = (args.native, "rust")
    if args.rattle:
        configs["rattle"] = (args.rattle, "rattle")
    machine = platform.uname()
    info = dict(
        schema_version=1,
        dynamic_revision=2,
        round=number,
        name=name,
        count=args.count,
        warm=args.warm,
        samples=args.samples,
        host=machine.node,
        os=machine.system,
        kernel=machine.release,
        architecture=machine.machine,
        cpu_affinity=args.cpu,
        commit=output("git", "rev-parse", "HEAD"),
        branch=output("git", "branch", "--show-current"),
        dirty=bool(output("git", "status", "--porcelain")),
        binaries={k: digest(v[0]) for k, v in configs.items()},
        fixtures={p.name: digest(p) for p in F.iterdir() if p.is_file()},
        rustc=output("rustc", "-Vv"),
        rattle=args.rattle_version,
        official_protocol=(args.count, args.warm) == (250000, 1000),
    )
    if sys.platform == "darwin":
        info.update(
            cpu=output("sysctl", "-n", "machdep.cpu.brand_string"),
            memory=output("sysctl", "-n", "hw.memsize"),
        )
    else:
        info.update(
            cpu=output("lscpu"),
            memory=Path("/proc/meminfo").read_text().splitlines()[0],
        )
    metadata = folder / "metadata.json"
    if metadata.exists():
        previous = json.loads(metadata.read_text())
        for k in (
            "binaries",
            "fixtures",
            "samples",
            "count",
            "warm",
            "host",
            "cpu_affinity",
            "commit",
        ):
            if previous[k] != info[k]:
                raise SystemExit(f"Cannot resume with changed {k}")
        info = previous
    else:
        info["timestamp"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
        save(metadata, info)
        (folder / "patch.diff").write_text(
            output(
                "git",
                "diff",
                "HEAD" if baseline else lookup(0)[1]["commit"],
                "--",
                "../..",
            )
            + "\n"
        )
    records = {}
    for i in range(args.samples):
        order = list(configs)
        if i % 2:
            order.reverse()
        for track in ["fixed", "dynamic"]:
            for key in order:
                binary, engine = configs[key]
                row = measure(
                    folder,
                    key,
                    binary,
                    engine,
                    track,
                    i,
                    args.count,
                    args.warm,
                    args.cpu,
                )
                records.setdefault(key + "-" + track, []).append(row)
    entries = {"rattle-fixed": None, "rattle-dynamic": None}
    for key, rows in records.items():
        binary, engine = configs[key.rsplit("-", 1)[0]]
        if key.startswith("data-"):
            label = output(binary, "--version") + " / experimental"
        elif engine == "rust":
            label = output("rustc", "-V").split()[1] + "  /  opt-level 3"
        elif engine == "rattle":
            label = args.rattle_version + "  /  -O3 unproved"
        else:
            label = (
                output(binary, "--version").split()[1]
                + "  /  "
                + engine.upper()
                + "  /  release"
            )
        entries[key] = dict(
            **stats(rows),
            label=label,
            engine=engine,
            peak_rss_bytes=None,
            allocations_per_solve=None,
        )
    info.update(
        implementations=entries,
        status="baseline" if baseline else "review",
        verification=dict(trace=True, path=True, checksums=True, regression="pending"),
        video=folder.name + ".mp4",
    )
    initial = info if baseline else lookup(0)[1]
    previous = (
        initial
        if baseline
        else [
            r
            for _, r in history()
            if r["status"] in ("accepted", "baseline", "qualified")
        ][-1]
    )
    m = entries["vm-fixed"]["median_ns"]
    info["comparison"] = dict(
        baseline_speedup=compare(initial, info)["vm-fixed"]["speedup"],
        previous_round_speedup=None
        if baseline
        else compare(previous, info)["vm-fixed"]["speedup"],
        rust_time_ratio=m / entries["rust-fixed"]["median_ns"],
        rattle_time_ratio=m / entries["rattle-fixed"]["median_ns"]
        if args.rattle
        else None,
    )
    save(folder / "comparison.json", compare(previous, info))
    with (folder / "benchmark.csv").open("w") as f:
        writer = csv.writer(f)
        writer.writerow(["implementation", "sample", "ns", "wall_ns", "cpu_seconds"])
        for key, rows in records.items():
            for i, row in enumerate(rows):
                writer.writerow([key, i, row["ns"], row["wall_ns"], row["cpu_seconds"]])
    if args.control:
        save(
            folder / "paired.json",
            {
                track: [
                    a / b
                    for a, b in zip(
                        entries["control-" + track]["samples_ns"],
                        entries["vm-" + track]["samples_ns"],
                    )
                ]
                for track in ("fixed", "dynamic")
            },
        )
    save(folder / "benchmark.json", info)
    report(folder, [r for _, r in history()])
    render(folder, info)
    dashboard()


def dashboard():
    from native_history import history as native_rows, inject

    data = [dict(r, folder=p.name) for p, r in history()]
    save(ROOT / "manifest.json", data)
    (ROOT / "index.html").write_text(
        inject(Path("dashboard.html").read_text(), native_rows()).replace(
            "/*DATA*/", json.dumps(data).replace("<", "\\u003c")
        )
    )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "action",
        choices=[
            "baseline",
            "round",
            "benchmark",
            "verify",
            "render",
            "replay",
            "compare",
            "dashboard",
            "all",
            "profile",
            "integrity",
        ],
    )
    for key in ("binary", "native", "release", "control", "rattle", "data"):
        parser.add_argument("--" + key, type=lambda p: Path(p).resolve())
    for key, default in [
        ("round", None),
        ("from", 0),
        ("to", None),
        ("cpu", None),
        ("samples", 3),
        ("warm", 1000),
        ("count", 250000),
    ]:
        parser.add_argument("--" + key, type=int, default=default)
    parser.add_argument("--engines", default="vm,interpreter,jit")
    parser.add_argument("--scale", action="store_true")
    parser.add_argument("--name")
    parser.add_argument("--rattle-version")
    args = parser.parse_args()
    if (
        not __debug__
        or args.count <= 0
        or args.warm < 0
        or (args.rattle and not args.rattle_version)
    ):
        parser.error("Require assertions, valid counts and a version for Rattle")
    if args.action == "replay":
        _, old = lookup(vars(args)["from"])
        _, new = lookup(args.to)
        compare(old, new)
        folder = ROOT / f"comparison-{old['round']:03}-{new['round']:03}"
        folder.mkdir(exist_ok=True)
        render(folder, new, comparison=old)
    elif args.action == "render":
        folder, info = lookup(args.round)
        report(folder, [r for _, r in history() if r["round"] <= args.round])
        render(folder, info)
        dashboard()
    elif args.action == "dashboard":
        dashboard()
    elif args.action == "compare":
        print(
            json.dumps(
                compare(lookup(vars(args)["from"])[1], lookup(args.to)[1]), indent=2
            )
        )
    elif args.action == "integrity":
        build(args)
        from integrity import check

        check(args.binary, args.native, args.engines.split(","), args.scale, args.cpu)
    elif args.action == "profile":
        build(args)
        from micro import profile

        profile(args.binary, args.engines.split(","))
    else:
        if args.action in ("all", "verify"):
            build(args)
            verify(
                args.binary, args.engines.split(","), ["fixed", "dynamic"], args.native
            )
            if args.action == "verify":
                return
        campaign(args)


if __name__ == "__main__":
    main()
