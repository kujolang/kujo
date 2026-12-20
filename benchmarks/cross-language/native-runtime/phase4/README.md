# Invocation cost and memory curves

Run from the repository root on macOS or Linux with Clang and
`/usr/bin/time` (GNU time on Linux). Use a fixed external Kujo driver.
Set `base` and `bin` to the archived Phase III and candidate executables.
Record the actual build profiles in `KUJO_BENCH_PROFILE`. For comparisons
of automatic defaults, both binaries must have automatic execution enabled
for ordinary trusted runs. Unflagged samples always reflect the supplied
binary's actual policy.

```sh
suite=benchmarks/cross-language/native-runtime
out=$(mktemp -d target/curves.XXXXXX)
"$base" run --vm --scheduler-no-timeout "$suite/phase4/run.kujo" \
  "$base" "$(git rev-parse 4772bdc5)" "$bin" "$(git rev-parse HEAD)" "$out" 7
```

Use one round for a checksum smoke test. Each round rotates the five
systems and reverses alternating orders. Each scenario starts a fresh
process with zero warmups. The report validates every invocation index,
checksum and positive duration, and hashes sources, executables and the
inventory input before and after sampling. The report includes all raw
invocations. Keep `curves.json` with the campaign results.

- `compact_once`, `compact_twice` and `compact` isolate the Phase III
  6,144-iteration nested call. These processes end after 1, 2 and 100
  invocations respectively. The 100-call trace reveals displaced costs.
  `tiny` and `wide` change both the loop bound and runtime parameters.
- `signed_short` and `signed_long` introduce two distinct nested functions,
  signed remainders and a runtime divisor on opposite sides of the Phase III
  first-use prediction threshold.
- `inventory` updates counters initialized at 11, subtracts two per record
  and weights the new value by the position. Kujo loads a shared key file
  and C generates the same packed integers using a seeded recurrence. Both
  perform setup outside the timed calls. The C timer includes table
  allocation and release. The Kujo timer includes VM dispatch and result
  assignment. Compare full-process memory with these setup differences in
  mind. The probes do not time JSON parsing or serialization.
- The frozen checksums were cross-checked with Phase III VM, its interpreter
  and Clang before applying runtime changes. C reads volatile runtime inputs
  each invocation. Driver bounds keep arithmetic inside signed 64-bit range.

Each `runs[].ns` array gives individual call durations in order, excluding
setup and printing. The median at each prefix is computed by summing inside
each process first. `summary.SYSTEM.prefix_median_ns[0]` covers the first
call. `cumulative_ns` includes min, median, nearest-rank p90 and max at
selected counts. `break_even_invocation` compares unflagged and explicit VM
medians for the same binary. It gives the earliest observed prefix where
unflagged cumulative time stays at or below VM through the last observation.
A null value indicates no such prefix. This descriptive comparison can move
with noise, especially for very short traces. It cannot establish which
invocation compiled code. Run diagnostic tracing separately to verify that.

`wall_ns` includes launching the timing wrapper, the child, setup, printing
and teardown. `peak_bytes` is per-process maximum resident memory, converted
from KiB on Linux. Neither measures retained compiler state. Avoid comparing
these figures across different hosts, CPU loads or builds without controls.
