"""POSIX controller. Never import application code as an oracle."""

import argparse
import datetime
import hashlib
import importlib.util
import json
import math
import os
import platform
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
APPS = HERE / "applications"
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE.parent / "serious-scripting"))
from run import unique_object, digest  # noqa: E402


def canonical(x):
    return json.dumps(x, sort_keys=True, allow_nan=False).encode()


def sha(p):
    h = hashlib.sha256()
    with p.open("rb") as f:
        for block in iter(lambda: f.read(1048576), b""):
            h.update(block)
    return h.hexdigest()


def tree(path):
    return {
        str(p.relative_to(path)): (
            "link:" + os.readlink(p) if p.is_symlink() else sha(p)
        )
        for p in sorted(path.rglob("*"))
        if (p.is_symlink() or p.is_file()) and "__pycache__" not in p.parts
    }


def shell(*args):
    return subprocess.check_output(args, text=True, cwd=ROOT).strip()


def env_info(binpath):
    python = Path(sys.executable)
    import sysconfig
    import importlib.metadata

    return dict(
        os=platform.platform(),
        arch=platform.machine(),
        logical=os.cpu_count(),
        kernel=platform.release(),
        power=shell("pmset", "-g", "batt").splitlines()[0]
        if sys.platform == "darwin"
        else None,
        hardware=shell(
            "sysctl", "machdep.cpu.brand_string", "hw.memsize", "hw.physicalcpu"
        )
        if sys.platform == "darwin"
        else shell("uname", "-sr"),
        python=sys.version,
        flags=str(sys.flags),
        build=str(sysconfig.get_config_var("CONFIG_ARGS")).replace(
            str(Path.home()), "~"
        ),
        packages=sorted(
            d.metadata["Name"] + "==" + d.version
            for d in importlib.metadata.distributions()
        ),
        rust=shell("rustc", "-V"),
        cargo=shell("cargo", "-V"),
        kujo=shell(str(binpath), "--version"),
        executables={
            str(p).replace(str(Path.home()), "~"): sha(p) for p in [binpath, python]
        },
        executable_bytes={
            str(p).replace(str(Path.home()), "~"): p.stat().st_size
            for p in [binpath, python]
        },
        runtime_source=digest(canonical(tree(ROOT / "src"))),
        lock=sha(ROOT / "Cargo.lock"),
        controller=sha(Path(__file__)),
        build_command="cargo build --release --locked --bin kujo",
    )


class Child(subprocess.Popen):
    def poll(self):
        if self.returncode is None:
            pid, status, usage = os.wait4(self.pid, os.WNOHANG)
            if pid:
                self.usage = usage
                self.returncode = os.waitstatus_to_exitcode(status)
        return self.returncode


def execute(path, cmd, driver, timeout):
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        env = dict(
            PATH=os.environ["PATH"],
            HOME=str(path),
            LANG="en_US.UTF-8",
            TZ="UTC",
            PYTHONDONTWRITEBYTECODE="1",
            PYTHONHASHSEED="42",
            OPENBLAS_NUM_THREADS="1",
            OMP_NUM_THREADS="1",
            VECLIB_MAXIMUM_THREADS="1",
        )
        start = time.monotonic_ns()
        p = Child(
            cmd, cwd=path, stdout=out, stderr=err, start_new_session=True, env=env
        )

        def stop():
            try:
                os.killpg(p.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass

        guard = threading.Timer(timeout, stop)
        guard.start()
        try:
            result = driver(p) if driver else None
            if p.returncode is None:
                _, status, p.usage = os.wait4(p.pid, 0)
                p.returncode = os.waitstatus_to_exitcode(status)
            end = time.monotonic_ns()
        finally:
            guard.cancel()
            if p.returncode is None:
                stop()
                p.wait()
        err.seek(0)
        out.seek(0)
        errors = err.read(500)
        data = out.read()
        if p.returncode or errors:
            raise RuntimeError((p.returncode, errors, data[:150]))
        u = p.usage
        return (
            result if driver else json.loads(data, object_pairs_hook=unique_object)
        ), dict(
            start=start,
            end=end,
            user_ms=u.ru_utime * 1000,
            system_ms=u.ru_stime * 1000,
            rss_mib=u.ru_maxrss / (1048576 if sys.platform == "darwin" else 1024),
            reads=u.ru_inblock,
            writes=u.ru_oublock,
            stdout=digest(data),
        )


def load_case(folder):
    spec = importlib.util.spec_from_file_location(
        "case_" + folder.name[:2], folder / "case.py"
    )
    case = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(case)
    return case


def trial(case, path, n, c, cmd, seconds, profile="default"):
    stats = []

    def measure(command, driver=None):
        obj, usage = execute(path, command, driver, max(120, seconds + 60))
        stats.append(usage)
        return obj

    if profile == "rescan":
        initial = measure(cmd)
        case.validate(path, n, c, initial)
        cache_ms = (stats[0]["end"] - stats[0]["start"]) / 1e6
        stats.clear()
    result = (
        case.run(path, n, c, cmd, measure) if hasattr(case, "run") else measure(cmd)
    )
    if profile == "rescan":
        if result["hits"] != n:
            raise ValueError("stale cache")
        case.validate(path, n, c, dict(result, hits=0))
    else:
        case.validate(path, n, c, result)
    wall = (max(s["end"] for s in stats) - min(s["start"] for s in stats)) / 1e6
    metrics = {
        k: sum(s[k] for s in stats) for k in ("user_ms", "system_ms", "reads", "writes")
    }
    metrics.update(
        wall_ms=wall,
        rss_mib=max(s["rss_mib"] for s in stats),
        cpu_ms=metrics["user_ms"] + metrics["system_ms"],
        processes=len(stats),
    )
    if isinstance(result, dict):
        metrics.update(result.get("metrics", {}))
    phases = path / "phases.ns.json"
    if phases.exists():
        metrics.update(
            {k + "_ms": v / 1e6 for k, v in json.loads(phases.read_text()).items()}
        )
    if profile == "rescan":
        metrics["fill_ms"] = cache_ms
    if (path / "cache.json").is_file():
        metrics["cache_bytes"] = (path / "cache.json").stat().st_size
    if (path / "index0.json").is_file():
        metrics["index_bytes"] = sum(f.stat().st_size for f in path.glob("index*.json"))
    metrics["units_s"] = metrics.get("rps", n * 1000 / wall)
    metrics["cpu_pct"] = metrics["cpu_ms"] * 100 / wall
    metrics["disk_bytes"] = sum(
        p.stat().st_size for p in path.rglob("*") if not p.is_symlink() and p.is_file()
    )
    contract = result
    if isinstance(result, dict):
        contract = {
            k: v for k, v in result.items() if k not in ("metrics", "intervals")
        }
    elif (path / "index0.json").exists():
        contract = [
            dict(answer, hits=[hit["ref"] for hit in answer["hits"]])
            for answer in result
        ]
    return dict(
        expected_hash=digest(canonical(contract)),
        intervals=result.get("intervals", []) if isinstance(result, dict) else [],
        metrics=metrics,
        result_hash=digest(canonical(result)),
        processes=stats,
    )


def summarize(values):
    m = statistics.median(values)
    return dict(
        median=m,
        mad=statistics.median(abs(v - m) for v in values),
        sd=statistics.stdev(values) if len(values) > 1 else None,
        min=min(values),
        max=max(values),
        **{
            "p" + str(p): sorted(values)[math.ceil(p * len(values) / 100) - 1]
            for p in (50, 90, 95, 99)
        },
    )


def verify(doc, complete=True):
    cfg = doc["config"]
    if cfg["rounds"] < 1 or cfg["warmups"] < 0 or digest(canonical(cfg)) != doc["id"]:
        raise ValueError("manifest mismatch")
    expected = [
        (r, language)
        for r in range(-cfg["warmups"], cfg["rounds"])
        for language in (["kujo", "python"] if r % 2 == 0 else ["python", "kujo"])
    ]
    rows = doc["samples"]
    if [(s["round"], s["language"]) for s in rows] != expected[: len(rows)] or (
        complete and len(rows) != len(expected)
    ):
        raise ValueError("missing, unordered or duplicate sample")
    if len({row["expected_hash"] for row in rows}) > 1:
        raise ValueError("validated contracts disagree")
    for s in rows:
        if (
            s["ok"] is not True
            or len(s["result_hash"]) != 64
            or not s["processes"]
            or s["metrics"]["cpu_ms"] < 0
            or s["metrics"]["wall_ms"] <= 0
            or s["metrics"]["rss_mib"] <= 0
        ):
            raise ValueError("invalid measurement")
    canonical(doc)


def save(dest, doc):
    tmp = dest.with_suffix(".partial")
    tmp.write_bytes(canonical(doc) + b"\n")
    tmp.replace(dest)


def run(args, folder, case, n, c, env):
    reserve = 3 * 2**30 + 2 * n * (1 if folder.name.startswith("08") else 8192)
    if shutil.disk_usage(tempfile.gettempdir()).free < reserve:
        raise RuntimeError("3 GiB reserve")
    programs = HERE / "optimizations" / folder.name if args.track == "C" else folder
    if not programs.is_dir():
        raise ValueError("no optimized pair")
    cfg = dict(
        app=folder.name,
        n=n,
        c=c,
        seconds=args.seconds,
        track=args.track,
        profile=args.profile,
        environment=env,
        sources=tree(folder),
        variants=tree(programs) if args.track == "C" else {},
        rounds=args.rounds,
        warmups=args.warmups,
    )
    dest = (
        args.out
        / f"{folder.name}-{n}-{c}-{args.track}-{args.seconds}-{args.profile}.json"
    )
    with tempfile.TemporaryDirectory() as td:
        base = Path(td).resolve() / "fixture"
        base.mkdir()
        if args.profile.startswith("dim"):
            case.prepare(base, n, c, int(args.profile[3:]))
        else:
            case.prepare(base, n, c)
        if args.profile == "memory":
            cat = base / "catalog.json"
            save(cat, dict(json.loads(cat.read_text()), mode="memory"))
        if args.profile in ("sparse", "none", "dense"):
            save(
                base / "config.json",
                dict(
                    pattern=dict(sparse="denied", none="missing", dense=".*")[
                        args.profile
                    ]
                ),
            )
        if folder.name.startswith("01"):
            (base / "profile").write_text(args.profile)

        cfg["inputs"] = tree(base)
        cfg["oracle"] = digest(canonical([cfg["inputs"], cfg["sources"]["case.py"]]))
        if args.mode == "generate":
            shutil.copytree(base, dest.with_suffix(".fixture"), symlinks=True)
            return
        doc = dict(
            id=digest(canonical(cfg)),
            config=cfg,
            revision=shell("git", "rev-parse", "HEAD"),
            date=datetime.datetime.now(datetime.timezone.utc).isoformat(),
            load=os.getloadavg(),
            samples=[],
        )
        if dest.exists():
            old = json.loads(dest.read_text())
            if not args.resume or old["id"] != doc["id"]:
                raise ValueError("existing or incompatible campaign")
            doc = old
            verify(doc, False)
        for r in range(-args.warmups, args.rounds):
            for lang in ["python", "kujo"] if r % 2 else ["kujo", "python"]:
                if any(
                    s["round"] == r and s["language"] == lang for s in doc["samples"]
                ):
                    continue
                entry = "ecosystem.py" if args.track == "B" else "main.py"
                cmd = (
                    [str(args.kujo), "run", str(programs / "main.kujo")]
                    if lang == "kujo"
                    else [sys.executable, str(programs / entry)]
                )
                row = dict(round=r, language=lang, ok=False)
                try:
                    with tempfile.TemporaryDirectory(dir=td) as trialdir:
                        path = Path(trialdir).resolve()
                        shutil.copytree(base, path, dirs_exist_ok=True, symlinks=True)
                        row.update(
                            trial(case, path, n, c, cmd, args.seconds, args.profile)
                        )
                        for name, value in cfg["inputs"].items():
                            f = path / name
                            if (
                                folder.name.startswith("10-")
                                and name == "settings.json"
                            ):
                                if json.loads(f.read_text()) != {"version": 2}:
                                    raise ValueError("reload mismatch")
                                continue
                            if f.suffix == ".db":
                                continue
                            if (
                                ("link:" + os.readlink(f)) if f.is_symlink() else sha(f)
                            ) != value:
                                raise ValueError("input changed " + name)
                        row["ok"] = True
                except Exception as exc:
                    row["error"] = str(exc)[:500]
                    raise
                finally:
                    doc["samples"].append(row)
                    save(dest, doc)
        verify(doc)
        if tree(folder) != cfg["sources"]:
            raise ValueError("source changed")
        print(
            json.dumps(
                dict(file=dest.name, samples=len(doc["samples"]), verified=True)
            ),
            flush=True,
        )


def main():
    p = argparse.ArgumentParser()
    p.add_argument(
        "mode",
        choices=[
            "inspect",
            "generate",
            "smoke",
            "run",
            "scale",
            "concurrency",
            "verify",
            "report",
        ],
    )
    p.add_argument("--out", type=Path, default=HERE / "output/trials")
    p.add_argument(
        "--kujo", type=lambda s: Path(s).resolve(), default=ROOT / "target/release/kujo"
    )
    p.add_argument("--apps", default="all")
    p.add_argument("--tier", type=int, choices=range(3), default=0)
    p.add_argument("--n", type=int)
    p.add_argument("--clients", default="1")
    p.add_argument("--runtime-reference", type=Path)
    p.add_argument("--profile", default="default")
    p.add_argument("--seconds", type=int, default=0)
    p.add_argument("--track", choices=["A", "B", "C"], default="A")
    p.add_argument("--rounds", type=int, default=15)
    p.add_argument("--warmups", type=int, default=2)
    p.add_argument("--resume", action="store_true")
    args = p.parse_args()
    if not __debug__:
        p.error("validation requires assertions")
    options = {
        "01": ["read", "write", "pagination", "aggregation"],
        "02": ["memory"],
        "03": ["rescan"],
        "05": ["dim384", "dim768", "dim1536"],
        "08": ["sparse", "dense", "none"],
    }
    if args.profile != "default" and args.profile not in options.get(args.apps, []):
        p.error("profile unsupported for selection")
    if args.seconds and args.apps != "10":
        p.error("use --apps 10 for duration trials")
    if args.seconds < 0 or args.seconds > 86400:
        p.error("invalid duration")
    if args.mode == "smoke":
        args.rounds, args.warmups = 1, 0
    if args.mode in ("verify", "report"):
        files = sorted(args.out.rglob("*.json"))
        if not files:
            p.error("empty")
        for f in files:
            d = json.loads(f.read_text())
            verify(d)
            if d["config"]["track"] == "C" and d["config"]["variants"] != tree(
                HERE / "optimizations" / d["config"]["app"]
            ):
                raise ValueError("variant drift")
            if d["config"]["sources"] != tree(APPS / d["config"]["app"]):
                raise ValueError("source drift " + str(f))
        if args.mode == "report":
            from publish import export

            export(files)
        print(json.dumps({"verified": len(files)}))
        return
    env = env_info(args.kujo)
    # A preserved release may be replayed from a newer source checkout.
    if args.runtime_reference:
        ref = json.loads(args.runtime_reference.read_text())
        verify(ref)
        old = ref["config"]["environment"]
        if sha(args.kujo) not in [
            v for k, v in old["executables"].items() if k.endswith("/kujo")
        ]:
            p.error("binary does not match reference")
        for key in ("runtime_source", "rust", "cargo", "lock", "build_command"):
            env[key] = old[key]
        env["runtime_revision"] = ref["revision"]
    else:
        env["runtime_revision"] = shell("git", "rev-parse", "HEAD")
    if args.mode == "inspect":
        print(json.dumps(env))
        return
    args.out.mkdir(parents=True, exist_ok=True)
    os.environ["RWA_SECONDS"] = str(args.seconds)
    folders = [
        d
        for d in sorted(APPS.glob("[0-9][0-9]-*"))
        if args.apps == "all" or d.name[:2] in args.apps.split(",")
    ]
    if args.n is not None and args.n <= 0:
        p.error("invalid size")
    if not folders or args.rounds < 1 or args.warmups < 0:
        p.error("invalid selection")
    for folder in folders:
        if args.track == "B":
            import importlib.metadata

            if not (folder / "ecosystem.py").exists():
                p.error("no ecosystem variant")
            for line in (folder / "requirements.txt").read_text().splitlines():
                pin, _, marker = line.partition(";")
                if marker and (("==" in marker) != (sys.version_info[:2] == (3, 10))):
                    continue
                dist, version = pin.strip().split("==")
                if importlib.metadata.version(dist) != version:
                    p.error("package mismatch: " + dist)
        case = load_case(folder)
        for n in (
            case.sizes if args.mode == "scale" else [args.n or case.sizes[args.tier]]
        ):
            for c in map(int, args.clients.split(",")):
                if (
                    not 1 <= c <= 256
                    or n <= 0
                    or n > (1000 if folder.name.startswith("06-") else max(case.sizes))
                ):
                    p.error("outside case limits")
                run(args, folder, case, n, c, env)


if __name__ == "__main__":
    main()
