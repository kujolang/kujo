# Paired process launch control

Run from the repository root with two trusted, matched release binaries. Record
their revisions, build configuration, signing state and host inventory alongside
the JSON. The word `production` identifies the A/B slots in the report. The
launcher cannot establish how its inputs were built.

```sh
mkdir -p target/results
rustc --edition 2021 -O benchmarks/cross-language/native-runtime/phase7/launch.rs -o target/launch.exe
target/launch.exe target/control target/candidate >target/results/paired.json
rustc --edition 2021 --test benchmarks/cross-language/native-runtime/phase7/launch.rs -o target/launch-tests.exe
target/launch-tests.exe
```

On Windows pass both binary names with the `.exe` suffix and use Bash or a
UTF-8 redirect. The launcher uses the host's SHA-256 utility (`shasum`,
`sha256sum`, or PowerShell `Get-FileHash`). It checks input and staged
executable hashes before and after measurement. Allow space for two additional
binary copies in a fresh directory next to the launcher. Each path receives
both executables across two independent staging rounds. No input is rewritten.
Every child inherits the same working directory and environment. The launcher
rejects JIT disabling and VM/JIT debug overrides. It validates successful exit,
empty stderr and fixture-specific output on every invocation. An over-budget
campaign fails at the next pair after 280 seconds. Set an outer five-minute
timeout to cover a hung child or hash utility. Discard incomplete results.

## Reading schema 1

- `sha256` gives the original control and candidate identities in that order.
  `comparisons` contains `production`, `identical_control` and
  `identical_candidate`. The last two compare separate copies of the same input.
- Each comparison has 100 pairs for `startup` (default run of startup.kujo) and
  100 for `check` (quiet check of the Phase V probe). Each of four combinations
  of path assignment and launch order has 25 pairs. The A/B campaign adds
  12 pairs each for version, help, VM, auto, JIT, interpreter, a 64-step
  arithmetic probe, a local module import and canonical JSON processing.
  These smaller samples are diagnostic. The exact commands are in `CASES`.
- `initial` gives [path swap, slot, elapsed ns] for the first startup process
  from each staged copy. Copying and hashing already touch its bytes. A cold
  filesystem or loader cache cannot be assumed. Each command then receives
  one unmeasured warmup per copy per round. A seeded shuffle interleaves cases
  and launch orders within each round. The two children in a pair run serially.
- `pairs` records [path swap, first slot, control ns, candidate ns] in observed
  case order. Slot zero is control. With swap zero, control is left and
  candidate is right. Timings cover Rust process creation, child startup,
  execution, output collection and termination. Command construction, hashing,
  output checks and statistics are outside that interval. These are end-to-end
  launch observations. Use the separate Phase VI Kujo driver as an independent
  parent-process control.
- `control_ns`, `candidate_ns` and `paired_ratio` (candidate divided by its
  paired control) give arithmetic mean, sample variance, extremes, median,
  unscaled median absolute deviation and nearest-rank p90/p95/p99.
  `slower_ge_3pct` counts pair ratios ≥1.03. `paired_median_ci95` uses a seeded
  percentile bootstrap of 4,096 resampled sets of whole pairs with replacement.
  This interval describes the paired median under independent sampling.
  Temporal correlation and host contention can make it optimistic.

Compare the two marginal medians and p95 values separately against the 3% and
5% limits. Report paired ratios alongside them. An interval spanning the
median limit, contradictory controls or a comparable identical-copy effect
leaves the result inconclusive. Repeat campaigns on an isolated host and
include matched Phase V and VI controls before deciding Intel Mac readiness.
