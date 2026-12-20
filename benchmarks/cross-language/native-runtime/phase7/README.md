# Phase VII reproduction

Use a clean checkout, a fresh output directory and the Rust and Clang toolchains.
The [matched workflow](../../../../.github/workflows/native-costs.yml) builds
819901b120ea8632543a77c300e3d8eefde251c7 and the candidate with locked
dependencies, production settings and the same opt-in native-default feature.
Each OS builds both binaries on the same runner and cleans the Kujo package
between builds. The [additional controls](../../../../.github/workflows/native-controls.yml)
compare Intel launches with Phase V, exercise frontend counters and sizes
1–80,000, and measure offline static-site generation on Linux.

The original [Phase V corpus](../phase5/corpus.kujo) is unchanged. There
are 11 fresh processes per system and case. Durations exclude setup and
output. Process peaks include both. In each child the first invocation
is cold. Warm is the median of the remaining times. Report the median
of process medians and the paired interval separately. The original
Clang program performs every step. Also check the [block composition
control](affine.md) before attributing any difference to dispatch.

Use the same measurement helper and launch flags as the workflow. Inspect
[actual paths](coverage.md), [residency](residency.md) and [launch controls](launch.md)
separately. The historical backend check requests IR deliberately. It verifies
that automatic Cranelift compilation still works when requested. It cannot
establish which path an ordinary unflagged process used.

## Offline verification

From the repository root, build or supply a trusted VM driver with explicit
VM support. Use the recorded source revision, even on a later docs commit.
Use an empty target subdirectory. The verifier refuses reused summaries.

```sh
set -eu
p=benchmarks/cross-language/native-runtime/phase7
audit=docs/audits/native-runtime-phase-7
mkdir -p target
tmp=$(mktemp -d target/verify.XXXXXX)
cp -R "$audit/production" "$tmp/raw"
driver=target/release/kujo
rev=6f8204e56942f81ce77ce30afdbc5af8c4975f2f
"$driver" run --vm --scheduler-no-timeout "$p/check-files.kujo" "$tmp/raw"
"$driver" run --vm "$p/readiness.kujo" test
"$driver" run --vm --scheduler-no-timeout "$p/verify.kujo" "$driver" "$tmp/raw" "$rev" >"$tmp/results.json"
cmp "$audit/readiness.json" "$tmp/results.json"
"$driver" run --vm --scheduler-no-timeout "$p/report.kujo" "$tmp/raw" "$tmp/results.json" >"$tmp/platforms.md"
cmp "$audit/platforms.md" "$tmp/platforms.md"
```

Check the artifact ZIP digest against GitHub's artifact metadata before
extraction. The committed file manifest detects drift relative to the
reviewed Git revision. It is not an independent signature. Preserve original
bytes, including Windows line endings. The summary's memory_pass field
covers only the strict peak gate. Consult the separate rollout matrix for
the default decision.

After reconstruction, run the evidence rejection tests and render the
additional reports. The reviewer-provided validation.json links test
results to each platform. Check those links and runtime source equivalence
separately before using a new candidate.

```sh
mkdir -p "$tmp/rejections/linux-x86_64"
"$driver" run --vm --scheduler-no-timeout "$p/negative.kujo" "$driver" "$tmp/raw" "$tmp/rejections"
"$driver" run --vm --scheduler-no-timeout "$p/details.kujo" "$tmp/raw" >"$tmp/details.md"
"$driver" run --vm --scheduler-no-timeout "$p/application-report.kujo" "$tmp/raw" >"$tmp/applications.md"
"$driver" run --vm --scheduler-no-timeout "$p/rollout.kujo" "$audit" >"$tmp/rollout.json"
"$driver" run --vm --scheduler-no-timeout "$p/rollout.kujo" "$audit" human >"$tmp/rollout.md"
for file in details.md applications.md rollout.json rollout.md; do
  cmp "$audit/$file" "$tmp/$file"
done
```

The [application workflow](../../../../.github/workflows/native-applications.yml)
runs the independent Linux recheck. The [platform contracts](../../../../.github/workflows/native-platform-contracts.yml)
exercise minimal builds, no-JIT builds, host effects, replay and an
unsigned test archive. The [pinned suites](../../../../.github/workflows/phase6-validation.yml)
include a half-hour Linux soak. These checks do not publish a package.
