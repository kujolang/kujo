# Reproduce the Agentic Language Index for Kujo

[Five-phase roadmap](LANGUAGE_INDEX_ROADMAP.md) · [Published method](https://language-index.parkerhunt.me/method/) · [Edition 12 harness](https://github.com/ParkerrDev/language-index/tree/b17ba1b1cd7c8157bf80695a66cea4156b93a5c3/evaluation/matched)

Use the archived run to check ranking arithmetic. Use fresh runs to compare
binaries. Never splice local measurements into the published field. These
recipes call the upstream Python harness directly to preserve its generator,
inputs, ordering, timer, token counts and scorer. No Kujo runtime dependency
changes. Review external code before running it on an isolated benchmark host.

## 1. Pin the inputs

Start in a POSIX shell with Git, Python 3.11+, GCC and a released Kujo 1.11.0
on PATH. For a candidate, set KUJO_BIN to its absolute path first. For a
source build run `cargo build --release --locked --bin kujo` in the Kujo
checkout and set `KUJO_BIN="$PWD/target/release/kujo"` before changing directory.
Use a fresh directory per binary and trial. Run the blocks in the same shell.

```sh
set -eu
export KUJO_BIN="${KUJO_BIN:-$(command -v kujo)}"
"$KUJO_BIN" --version
export LAB="$(mktemp -d)"
echo "$LAB"
git clone --no-checkout https://github.com/ParkerrDev/language-index.git "$LAB/index"
cd "$LAB/index"
git checkout --detach b17ba1b1cd7c8157bf80695a66cea4156b93a5c3
```

The repository snapshot contains the published data. The **measurement**
revision inside the archive is 0480f9a1e0f52854a2ea3979490770157b7784fc.
Keep both identities. Steps 2 and 3 work offline after checkout.

## 2. Replay the score and model a target

```sh
python3 -B - <<'PY'
import gzip, hashlib, json
from pathlib import Path
from evaluation.matched import analysis, score, tokens
raw = Path("data/runs/20261223T211537049602Z.json.gz").read_bytes()
assert hashlib.sha256(raw).hexdigest() == "e59026d29c9b34c97a3acb80cf68bfe52b1b76b2cfe5c2fa3358ce139ed5b9c8"
run = json.loads(gzip.decompress(raw))
assert run["revision"].startswith("0480f9a1e0f5")
assert sum(row[2] >= 0 for row in run["rows"]) == 72192
data = analysis.fold(run["rows"])
tokens.extend(data)
field = score.index(data["tasks"])["overall"]
assert len(field) == 94 and score.positions(field)["Kujo"] == 69
assert field["Kujo"] == [22.57, 1.45, 10.57, 55.68]
print("Kujo", field["Kujo"], "fifth", sorted(v[0] for v in field.values())[-5])
for task in data["tasks"].values():
    task["Kujo"][:3] = [c*r for c,r in zip(task["C"], (0.60, 0.60, 0.07))]
print("Hypothetical only", score.index(data["tasks"])["overall"]["Kujo"])
PY
```

Expected threshold **69.57** and modeled score **70.54**. The simulation
changes every task's wall, CPU and RSS ratios while preserving all source
tokens. Ratios of headline medians cannot reproduce the score.

## 3. Verify and profile one block

Generate the exact 96-function suite. Check one scheduled batch per program
(40 cases repeated four times, shuffled). Keep instrumentation out of scored
runs. A successful profile reports 15,360 matching lines, including repeats.
The one-input startup probe is a separate fresh process doing real work.
Never subtract it from the batch to infer pure execution time.

```sh
python3 -B - <<'PY'
import hashlib, json, os, statistics, subprocess
from pathlib import Path
from evaluation.matched.catalogue.kujo import files
from evaluation.matched.run import schedule
lab, exe = Path(os.environ["LAB"]), os.environ["KUJO_BIN"]
suite = lab / "suite.kujo"
suite.write_text(files()[suite.name])
print("suite SHA-256", hashlib.sha256(suite.read_bytes()).hexdigest())
profiles = []
for session, task, block, order, args, expected in schedule():
    if (session, block) != (1, 0):
        continue
    path = lab / (task + ".json")
    p = subprocess.run([exe, "run", "--measurements", str(path), str(suite), *args],
                       capture_output=True, timeout=30)
    if p.returncode or p.stderr or p.stdout != expected or len(expected.splitlines()) != 160:
        raise SystemExit((task, p.returncode, p.stderr[:200]))
    profiles.append(json.loads(path.read_text())["counters"])
assert len(profiles) == 96
print("96/96 programs, 15360 answers")
for key in ("source_parse_wall_ns", "bytecode_compile_wall_ns",
            "vm_setup_wall_ns", "vm_inclusive_wall_ns"):
    print(key, statistics.median(row[key] for row in profiles)/1e6, "ms median")
PY
```

## 4. Measure a candidate against C

Run on **Linux x86-64** with an available reserved logical CPU, an idle
sibling and stable power settings. Set CPU below to an allowed ID. The
pinned upstream local collector builds the C control, Python and Kujo.
It expects the original Linux binary digest. Explicitly register the candidate
digest and version in this process only and save them with the results.
This changes candidate identity, so this is a local engineering trial.
Leave the source emitter, reference answers and scoring untouched.

```sh
export CPU=3
export ALI_MODE=timed
mkdir -p "$LAB/tools/Kujo" "$LAB/results"
export AGENT_TOOLS="$LAB/tools"
cp "$KUJO_BIN" "$AGENT_TOOLS/Kujo/kujo"
python3 -B - <<'PY'
import hashlib, json, os, subprocess, sys
from pathlib import Path
from evaluation.matched import local
from evaluation.matched.catalogue import kujo
exe = Path(os.environ["AGENT_TOOLS"]) / "Kujo/kujo"
out = Path(os.environ["LAB"]) / "results"
kujo.DIGEST = hashlib.sha256(exe.read_bytes()).hexdigest()
kujo.VERSION = subprocess.check_output([exe, "--version"], text=True).strip()
(out / "candidate.json").write_text(json.dumps(dict(version=kujo.VERSION, sha256=kujo.DIGEST)))
sys.argv = ["local", "--add", "Kujo", "--results", str(out), "--cpu", os.environ["CPU"]]
if os.environ.get("ALI_MODE") in ("check", "volume"):
    sys.argv.append("--" + os.environ["ALI_MODE"])
local.main()
PY
```

For held-out correctness or throughput, repeat steps 1 and 4 in a new
directory with ALI_MODE set to check or volume instead of timed. On macOS
for correctness only, remove the final "--cpu", os.environ["CPU"] pair
from sys.argv. The volume panel covers one deterministic task per family
at 160 and 1,280 inputs. Use volume.csv and volume.json.gz. Compare the
reciprocal of the upstream microseconds per input multiplied by one million
for verified answers per second. Keep these runs separate from scoring.

Collect candidate.json, run.json, trials.jsonl, startup.json.gz, overall.csv,
results.json and sensitivity.csv. Inspect the Kujo index in overall.csv.
The rank column only compares the local field. On macOS use step 3 for
diagnosis. The fallback RSS collector cannot qualify a memory target.

### Applying the collector to later phases

- For each future mode add a reviewed, versioned local harness patch. In
  evaluation/matched/catalogue/kujo.py update both build() and LAUNCH.
  toolchains.build ignores the command returned by the catalogue build step.
  Keep suite.kujo as input, preserve selector and argv, and record the patch,
  artifact digest, compile command, time and peak RSS separately.
- Cache hits require an isolated populated cache. Prove hits via a separate
  diagnostic run. For misses use a distinct empty directory before each
  launch including the RSS repeat, outside the timer. Label these auxiliary
  runs separately from the unmodified schedule. Repeat with caching off.
- For portable bytecode and AOT, build once before warmup, point ARTIFACT
  at the produced file and launch the real loader or executable directly.
  Use the same executable for startup, timing and RSS. No shell wrapper,
  daemon, task-specific binaries, precomputed outputs or untimed input work.
  Record any driver changes and recompute token counts with upstream
  tokens.py before scoring modified kernels.
- Keep the upstream control in every run. A partial native subset may report
  coverage and raw timings only. Preserve failures and unimplemented cases.
  A new execution mode needs upstream acceptance before it affects the index.

## 5. Evidence and comparison rules

1. Freeze both commits, release profiles, flags, dependency locks, versions,
   binary hashes, suite hash, OS/kernel, CPU model, affinity, SMT, governor,
   RAM, page size, background load and thermal/throttle logs. Use identical
   machines and settings for paired builds. Cold here means fresh process.
   Report filesystem cache state and bytecode cache state separately.
2. Run three paired trials, alternating baseline-first and candidate-first.
   Each trial has two sessions, one warmup and four measured launches per
   program per session. Expect 768 measured batches and 122,880 answers per
   implementation, plus independent RSS repeats and 600 measured startup
   probes. Reject any mismatch, stderr, timeout, missing measurement or
   failed launch. Rerun a whole affected pair on throttle or host interference.
3. Use upstream session medians, per-task aggregation, geometric means
   within families and median across families for reported costs. For p95
   sort measured launches only and take element ceil(0.95 × count), one-based.
   For each gate report all three paired ratios, median ratio, absolute values
   and worst family. Require the median to meet budget and improvement in
   at least two pairs. Repeat if baseline wall or CPU spread (max/min − 1)
   exceeds 5%. Preserve all receipts, including rejected trials.
4. Block promotion on any correctness failure or a repeatable >5% regression
   in any family median wall, CPU or RSS against the preceding accepted
   mode. Include fresh held-out inputs via the upstream local --check mode
   in another clean directory. Also run real CLI, imports and JSON workloads
   from the [performance guide](PERFORMANCE.md). Keep these separate from
   index scores. Follow the [publication policy](BENCHMARK_PUBLICATION_POLICY.md).
