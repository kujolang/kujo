"""Build one profile at a time on Intel macOS. Target directories are disposable."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = HERE / "output"
GIB = 2**30
os.chdir(ROOT)


def run(*args, **kwargs):
    return subprocess.check_output(args, text=True, **kwargs).strip()


def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def sample():
    return dict(at=time.time(), free=shutil.disk_usage(OUT).free,
                load=os.getloadavg(), thermal=run("pmset", "-g", "therm").splitlines()[-3:])


def build(name):
    lto, units = name.split("-")
    assert lto in ("thin", "fat") and int(units) in (1, 4, 8, 16)
    if shutil.disk_usage(ROOT).free < 5 * GIB:
        raise RuntimeError("Need 5 GiB available to start an isolated build")
    dest = OUT / name
    dest.mkdir(parents=True)
    target = dest / "target"
    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    if name != "fat-1":
        env.update(CARGO_PROFILE_RELEASE_LTO=lto, CARGO_PROFILE_RELEASE_CODEGEN_UNITS=units)
    source = run("git", "rev-parse", "HEAD")
    paths = ["Cargo.toml", "Cargo.lock", "src", "build.rs", "vendor"]
    run("git", "diff", "--exit-code", source, "--", *paths)
    cmd = ["cargo", "build", "--release", "--locked", "--bin", "kujo", "--timings"]
    info = dict(profile=name, revision=source, rust=run("rustc", "-Vv"), cargo=run("cargo", "-V"),
                lock=digest(ROOT / "Cargo.lock"), manifest=digest(ROOT / "Cargo.toml"),
                host=run("sysctl", "machdep.cpu.brand_string", "hw.memsize", "hw.physicalcpu", "hw.logicalcpu"),
                macos=run("sw_vers", "-productVersion"), command=cmd, phases={})
    for phase in ("fresh", "rebuild"):
        if phase == "rebuild":
            subprocess.run(["cargo", "clean", "--release", "--package", "kujolang"], env=env, check=True)
        print(datetime.datetime.now(), name, phase, flush=True)
        trace = [sample()]
        with (dest / (phase + ".log")).open("w") as log:
            start = time.monotonic()
            proc = subprocess.Popen(cmd, env=env, stdout=log, stderr=log, start_new_session=True)
            try:
                while proc.poll() is None:
                    try:
                        proc.wait(timeout=15)
                    except subprocess.TimeoutExpired:
                        trace.append(sample())
                        if trace[-1]["free"] < 3.2 * GIB:
                            raise RuntimeError("Disk reserve reached")
                elapsed = time.monotonic() - start
                if proc.returncode:
                    raise RuntimeError("Build failed, inspect " + str(log.name))
            finally:
                if proc.poll() is None:
                    os.killpg(proc.pid, signal.SIGTERM)
                    proc.wait()
        binary = target / "release/kujo"
        shutil.copy2(binary, dest / phase)
        shutil.copyfile(target / "cargo-timings/cargo-timing.html", dest / (phase + ".html"))
        run("git", "diff", "--exit-code", source, "--", *paths)
        info["phases"][phase] = dict(seconds=elapsed, sha256=digest(binary), bytes=binary.stat().st_size,
                                     version=run(str(binary), "--version"), trace=trace + [sample()])
        (dest / "build.json").write_text(json.dumps(info, indent=2) + "\n")
        print(name, phase, elapsed, binary.stat().st_size, flush=True)
    shutil.rmtree(target)


if __name__ == "__main__":
    if any(k.startswith(("CARGO_PROFILE_RELEASE", "CARGO_BUILD_", "RUSTFLAGS", "RUSTC_WRAPPER"))
           for k in os.environ):
        raise SystemExit("Remove ambient build overrides")
    for profile in sys.argv[1:]:
        build(profile)
