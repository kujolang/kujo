# Edition 12 paired trials

Explore all 96 programs in the [Speed Lab dashboard](site/README.md) or download the [six share charts](site/public/share/kujo-speed-lab.zip).

The [runbook](../../docs/LANGUAGE_INDEX_BENCHMARKS.md) step 1 prepares the
pinned checkout. From that checkout run the following with absolute paths.
Use a new output directory for each invocation.

```sh
PYTHONPATH=. python3 -B "$KUJO_REPO/benchmarks/language-index/paired.py" "$KUJO_BIN" "$LAB/receipt" --cpu 3 --control
```

Choose an available CPU on Linux. Omit --cpu on macOS. Omit --control
for the candidate. Use --smoke for a single block of all 96 programs
and ten startup probes per mode. This maintenance script uses Python to
call the index's existing Python generator, meter, oracle and aggregation
code directly. No new language adapter is involved. The A/A control labels
both sides off and warm for comparison but disables caching on both sides.

The collector compares fresh processes within pairs, writes raw rows
(kind, mode, then upstream fields), and uses one Linux RSS repeat per batch.
The --volume panel uses the larger size for throughput. Report medians in
wall ms, CPU ms and peak KiB. Smoke mode reports simple task medians.
Treat hosted runner results as development evidence until exclusive CPU
reservation, throttle telemetry and repeatability are independently verified.

Run `sh benchmarks/language-index/controls.sh "$KUJO_BIN"` from the Kujo
checkout for empty, hello, 24 imports, JSON and denied filesystem effects.
The script compares bytes, stderr and status in a disposable directory.
For a separate diagnostic on macOS use `/usr/bin/time -l "$KUJO_BIN" run
"$LAB/suite.kujo" 0 123` and `otool -L "$KUJO_BIN"`. Never enable diagnostic
instrumentation in timed trials.

For the complete two-size throughput comparison and a separate profile of
every task, run in the pinned index checkout with a new output directory.

```sh
PYTHONPATH=. python3 -B "$KUJO_REPO/benchmarks/language-index/diagnostics.py" "$KUJO_BIN" "$LAB/profile" off warm
```

Use only `off` for a pre-cache binary. This checks the compilation counter
on every profile, tests the held-out upstream cases and passes the raw
two-session panel to upstream volume.summarize. Its units are converted
from microseconds per input to answers per second. Keep the resulting
diagnostics separate from the timed index trials.

## Audit archived Linux runs

Point the replay at the directory containing manifest.json, results.json
and all three trial logs. It accepts the original JSONL or the same rows
compressed with gzip. Run from the pinned index checkout.

```sh
base="$KUJO_REPO/benchmarks/language-index"
PYTHONPATH=. python3 -B "$base/replay.py" "$base/evidence/linux/release"
```

Replay checks each row against the regenerated schedule and exact output
digest, including warmups, startup probes and repeats. It recomputes
the family and global figures with a relative tolerance of 1e-14 for platform
math library rounding. Ratios are the second arm divided by the first.
The release and main receipts use identical uncached arms. The candidate
compares warm hits to disabled. The A/A pair order names remain unchanged
for parsing. GitHub Actions manual dispatch selects release, main, candidate or direct. Use the direct
profile for the linked GNU/Linux CLI. All profiles run the correctness jobs.

## Phase 2

Use the [Phase 2 runbook](../../docs/LANGUAGE_INDEX_PHASE_2.md) with
`--artifact-runner PATH`. The v1 log labels remain stable for replay.
For manifests with an `artifact` field, `off` is the preheated Phase 1
source control and `warm` is the explicit artifact with caching disabled.
The manifest records the mapping, both executable hashes, deterministic
artifact hash and bytes, and eleven build samples in wall ns, CPU µs and
peak KiB. The additional `deployment.py` maintenance script uses the
upstream Python fresh-case generator to prepare input and expected digest
pairs. Its verification mode needs only Python, those pairs, the read-only
artifact and its runner. The workflow runs this on a separate host without
checking out the repository. Pass a second absolute path to `controls.sh`
to include the artifact runner in the CLI controls.

## Phase 3

The [four-arm runbook](../../docs/LANGUAGE_INDEX_PHASE_3.md) adds
`--light PATH` to the artifact comparison. Use the matching replay script
and `--require-gates` to check timed panel thresholds. The separate launch
profile uses 120 order-balanced fresh launches per configuration after two
warmups. Run `python3 -B launch_report.py PATH/launch.json --require-gates` to check
the first-use rows. Fields are wall ns, CPU µs, peak KiB and minor faults.
File sizes are bytes. Linux smaps counts mapped and resident pages in that
order at a blocked output boundary. Multiply by `page_bytes` for bytes.
These snapshots differ from independent peak RSS measurements. Valgrind allocation samples and inclusive
instruction counts are diagnostic only.

## Phase 4

Use the [Phase 4 workflow](../../.github/workflows/index-vm.yml) and
[runbook](../../docs/LANGUAGE_INDEX_PHASE_4.md). The paired driver adds
`--phase3 PATH --scalar PATH` to the Phase 3 arguments. Keep all four
launchers separate. Compile the two allocation probes in disposable
copies using `instrument.py` and `count-alloc.rs`. Run `alloc.py` with
the runners directory and the receipt directory after the timed panel.
The VM replay expects `alloc.json` and the original three trials. Run from
the pinned index root so the reducer can also verify the historical
score file. Rows in `alloc.json` record bytecodes charged, stack call
dispatches, copied argument slots, printed lines, allocation requests and
requested bytes per 160-answer batch in that order.

## Comparing with other languages

The [field workflow](../../.github/workflows/index-field.yml) reuses the
`phase3` and `phase4` artifacts of a trusted [VM run](../../.github/workflows/index-vm.yml).
Dispatch it within the one-day binary retention window. It builds five
controls from the pinned upstream emitters and compares all nine modes
on the same CPU. To replay the checked-in results, use the pinned index
checkout and start in the Kujo tree.

```sh
panel="$PWD/benchmarks/language-index"
cd "$LAB/index"
PYTHONPATH=. python3 -B "$panel/field_report.py" "$panel/evidence/linux/field"
```

This is a single two-session comparison. It estimates a position against
frozen scores. The three paired trials in the Phase 4 replay determine
whether the engineering gates pass.

## Phase 5

From the Kujo checkout, replay the [native panel](../../docs/LANGUAGE_INDEX_PHASE_5.md)
using the same pinned index checkout as above.

```sh
panel="$PWD/benchmarks/language-index"
cd "$LAB/index"
PYTHONPATH=. python3 -B "$panel/native_report.py" "$panel/evidence/linux/native-final"
```

For new timings use the [native workflow](../../.github/workflows/index-native.yml)
with a trusted Phase 4 build run ID within its artifact retention window.
Rebuild expired controls with the VM workflow at Kujo revision
17f61fabd88844cba346582501dc7b5327e6544a using the recorded toolchain.
The collector checks the compiler and light runner against the Phase 4
manifest before execution. A changed control requires a new baseline.
To run manually on Linux use the workflow's build flags and call
`native_field.py` from the index checkout with PYTHONPATH set to the
checkout, followed by the new compiler path, the directory containing the
Phase 4 kujo and kujo-light binaries and a fresh output directory.
Place receipts beside vm-final for replay. Each trial contains the full
seven-mode schedule. Each extra file contains the two Kujo startup and
volume schedules. Rows store session, task, block, mode, wall ns, CPU µs,
RSS KiB, minor and major faults, involuntary switches and stdout SHA-256.
Only the scored panel uses a second launch for RSS.

Use native-lines in place of native-final to replay the first output
implementation. The historical sensitivity calculation keeps each
native-to-C ratio fixed per task, applies it to historical C, and omits
one family at a time with the upstream scorer. It checks that the full
reconstruction preserves the independently computed local native score.

## Native edit-distance follow-up

Use the pinned edition 12 checkout. To verify every row, recompute the
paired results and export per-task medians, start in the Kujo checkout
with a new output path for the optional CSV.

```sh
panel="$PWD/benchmarks/language-index"
cd "$LAB/index"
PYTHONPATH=. python3 -B "$panel/native_report.py" "$panel/evidence/linux/edit-final" "$LAB/tasks.csv"
```

The final three columns give the median of each task's three paired
candidate-to-baseline ratios. Costs are medians of the per-trial results.
The launcher checks the baseline binary digest against native-final before
use. A baseline directory with a suite executable selects Phase 5. Use
the isolated-native artifact from run 51629974070 while retained. For
Phase 4 measurements select the phase4 artifact instead.

To regenerate a Phase 5 control after expiry, build Kujo at 984cbcd5 in
a separate checkout using the same locked feature flags as the candidate.
Use the pinned upstream emitter and a new directory for the ELF. Run from
the index checkout with absolute paths to both compilers.

```sh
mkdir "$LAB/reference"
PYTHONPATH=. python3 -B -c 'from evaluation.matched.catalogue.kujo import files; print(files()["suite.kujo"], end="")' > "$LAB/suite.kujo"
"$PHASE5_BIN" native --batch "$LAB/suite.kujo" -o "$LAB/reference/suite"
PYTHONPATH=. python3 -B "$panel/native_field.py" "$NEW_BIN" "$LAB/reference" "$LAB/measurements"
PYTHONPATH=. python3 -B "$panel/native_report.py" "$LAB/measurements"
```

The Linux workflow records the compiler flags and runner details. Timing
runs require GCC/G++, Rust, Go, Python and the upstream Linux measurement
tools. Replay uses only the checkout and archived receipts.
