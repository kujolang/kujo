# Edition 12 paired trials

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
