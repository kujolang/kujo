# Phase VI production controls

Run the manual [native-costs workflow](../../../../.github/workflows/native-costs.yml)
on the candidate branch. It builds ae7a8c4d and the selected revision
from separate source trees with the same locked toolchain dependencies,
thin LTO, one codegen unit, symbol stripping and the native-default
feature. The [Phase V driver](../phase5/README.md) supplies its extended
11-process corpus, Clang reference, six-mode comparison and 160-site
growth check. Its historical console labels IV/V mean control/candidate.
Use the revisions in the JSON for every comparison.

The extra probes use the control as a fixed VM host. Run from the repository
root with fresh output paths. Use native executable paths including the
Windows suffix where applicable.

```sh
p=benchmarks/cross-language/native-runtime
"$control" run --vm --scheduler-no-timeout "$p/phase6/launch.kujo" "$control" "$candidate" "$out/launch.json"
"$control" run --vm --scheduler-no-timeout "$p/phase6/records.kujo" "$control" "$candidate" "$out/records.json"
rustc --edition=2021 -O "$p/phase5/run.rs" -o "$out/timer"
"$control" run --vm --scheduler-no-timeout "$p/phase5/growth.kujo" "$out/timer" "$control" "$candidate" "$out" 3 large
```

The optional large diagnostic generates 1,000 distinct functions, then
calls the first function another 1,000 times. It uses pipe handshakes
and verifies every cumulative sum. Use a separate output directory
from the standard campaign. Both binaries must support automatic trials.
Set KUJO_BENCH_PROFILE to the actual build settings.

Launch measures elapsed child-process time including spawn and output
collection, with 40 paired rounds and alternating first binary. Version
is a loader and parser control. Check includes source reading, parsing
and bytecode generation. VM and unflagged runs print the same ready marker.
The standard campaign's separate OS memory wrapper adds different overhead.
Never join the two latency series. Records times JSON object decoding,
a split miss and a split hit. Each of 11 processes per binary verifies four
passes. Compare medians of per-process warm medians separately from pass zero.

## Review a campaign

Verify archive SHA-256 digests against GitHub before extraction. Place the
five fresh artifact directories under one root, named linux-x86_64,
linux-aarch64, macos-x86_64, macos-aarch64 and windows-x86_64.
Pass the complete measured commit ID. Run the checker in a trusted checkout
with a locally built control executable.

```sh
"$control" run --vm "$p/phase6/readiness.kujo" test
"$control" run --vm --scheduler-no-timeout "$p/phase6/verify.kujo" "$control" "$root" "$revision" > "$out/readiness.json"
jq -e '.memory_pass == true' "$out/readiness.json"
```

The verifier rebuilds summaries from the raw samples, checks identities
and counts, and emits each workload's process peaks and percentage.
An incomplete or mismatched campaign fails validation. A complete campaign
can still report false. Exactly 15% fails. A memory pass alone never enables
a runtime feature. Review startup, applications, capability, platform parity
and release controls independently. Shared runners have no wall-clock CI gate.

Use the original replay driver with extra explicit VM controls when both
binaries support the flag. This verifies identical strict offline output
for all modes and excludes the initial warmup round from comparisons.

```sh
rustc --edition 2021 -O "$p/replay.rs" -o "$out/replay"
KUJO_REPLAY_BENCH_VM=1 "$out/replay" "$control" "$candidate" >"$out/replay.json"
"$control" run --vm --scheduler-no-timeout "$p/held-out/run.kujo" "$control" "$base_rev" "$candidate" "$revision" "$out" 11 3 phase5
```

The last command needs pkg-config and Jansson. The phase5 option selects
both unflagged builds, explicit VM, automatic and JIT modes, and Clang.

To repeat the analysis from checked-in samples, copy the production tree
to an empty temporary directory. The verifier writes one recomputed file
per host and rejects stale output. Render the report even when the strict
memory decision is false.

```sh
p=benchmarks/cross-language/native-runtime
out=$(mktemp -d)
root="$out/production"
cp -R docs/audits/native-runtime-phase-6/production "$root"
revision=$(git rev-parse 304b8c91)
"$control" run --vm --scheduler-no-timeout "$p/phase6/verify.kujo" "$control" "$root" "$revision" >"$out/readiness.json"
"$control" run --vm --scheduler-no-timeout "$p/phase6/report.kujo" "$root" "$out/readiness.json" >"$out/platforms.md"
```

The paired intervals use sorted round ratios with one-based ranks 14 and
27 of 40 for launches and 2 and 10 of 11 for record workloads. These
are distribution-free median intervals with nominal coverage of about
96% and 98.8% under independent continuous observations. Scheduling,
ties and correlated load can affect coverage on shared hosts.

Run the optional frontend diagnostic separately from process timing.
It needs a new scratch directory for the 62 measurement files.

```sh
scratch=$(mktemp -d)
"$control" run --vm --scheduler-no-timeout "$p/phase6/frontend.kujo" "$control" "$candidate" "$scratch" >"$out/frontend.json"
```
