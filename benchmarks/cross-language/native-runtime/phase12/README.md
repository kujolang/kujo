# Phase XII qualification

The registered comparison uses 787211ca (Phase XI) and 1a454bd7 (original
control, also main at kickoff). Keep sequential and block-composed C
separate. Original workflows retain eleven independent processes per
primary case and twelve pairs per supplemental probe. Recheck disputed
throughput with at least 30 fresh pairs, Linux applications with 32
paired processes per shape and launch with 100 balanced pairs per
condition. Repeat independently. Use the entire process as the sampling
unit. Report median, MAD, p95 and exact distribution-free paired median
intervals. Never discard slow samples. Missing data and ties spanning
the threshold leave a gate open. No platform pooling.

Require original-control recovery at median ratio <=1 with upper bound
<=1.03 and p95 ratio <1.05, plus improvement versus Phase XI. Startup
requires median and paired upper bound <1.03 and p95 ratio <1.05.
Peak memory requires auto/VM <1.15 including its upper bound. Preserve
point estimates and absolute values. Full release settings apply to
rollout. Keep engineering variants out of that decision.

## Lifecycle probes

Use only the trusted no-input generated fixture with the snapshot driver.
KUJO_JIT_DIAGNOSTICS=record emits numeric phase durations to stderr.
The snapshot mode also consumes one synchronization byte per event from a
private stdin pipe. Do not set it in normal shells or timing runs. The
observer collects separate child snapshots using the Phase VII OS counters
and twelve independent instrumented launches. Intervals exclude the
preceding observation delay. Stages inside Cranelift define_function
(optimization, allocation and emission) remain a single code_ready cost.
The outer guard and return surround the audited native call. A declined
guard or a missing successful integer return fails the generated probe.
Finalization alone cannot establish execution.

Use the historical Git checkout for historical reconstruction because
the trusted verifier checks Cargo.lock against the measured source.

## Reconstruct the paired memory intervals

After validating a host archive with the release and coverage checks, run
the following from the repository root. Omit the final argument for
historical hosts without an application archive.

```sh
p=benchmarks/cross-language/native-runtime/phase12
"$driver" run --vm "$p/test.kujo"
"$driver" run --vm "$p/peaks.kujo" "$host" "$host/app-peaks.json"
```

The point estimate divides the two median peaks. The interval uses
ordered within-round ratios and the exact two-sided sign test. Its
zero-based endpoints for 11, 12, 32, 36 and 100 pairs are respectively
(1,9), (2,9), (9,22), (11,24) and (39,60). A ratio equal to 1.15
fails either check. The report is conditional on the supplied binaries
and host. It cannot establish execution coverage by itself.

## Sustained execution

Build the external observer with `rustc --edition=2021 -O benchmarks/cross-language/native-runtime/phase12/soak.rs -o target/soak`.
Run `target/soak target/candidate 1800` after all timing campaigns.
The workload checks checked integer updates, exceptions, type changes,
private array snapshots, recursion and JSON requests. The clock excludes
the pauses for external sampling. Short local runs validate only the
protocol. A qualification run requires 30 minutes of active work, all six
iteration checkpoints through 100,000, and minute samples. After five
minutes require at least 24 minute intervals with the median RSS over
the last five samples within 1 MiB of the first five and a median
pairwise growth slope below 32 KiB/min. Inspect individual counters and
peaks separately. This does not establish cache saturation, ownership
or leak freedom in distinct workloads.

The independent chain uses two generated checked loops and one
precompiled affine operation per iteration. `phase12/chain.rs` checks
two runtime inputs against its own scalar implementation, requires 20
successful generated returns, two emissions, ten affine entries and
one complete backend lifetime per diagnostic launch. It separately
measures 12 alternating pairs of explicit VM and trial processes per
input. A negative checksum is intentional. The original single-loop
probe remains mandatory.

## Host reconstruction

Use a fresh directory containing the extracted, digest-verified
qualification and stability files for a single platform. Rebuild against
the matching reviewed source with an independent driver. Keep the input
and output directories distinct.

```sh
bash benchmarks/cross-language/native-runtime/phase12/rebuild-host.sh \
  "$driver" "$archive" linux-x86_64 "$revision" "$fresh_output"
```

This checks the historical primary counters and file digests, reconstructs
process statistics, cross-checks binary hashes across probes, checks the
generated-code event sequence and validates the duration and samples of
the soak. A successful reconstruction does not imply that performance
budgets passed. The previous executable identity comes from the paired
launch artifact and must also be checked against the build provenance.

## Rollout decision

Run `"$driver" run --vm benchmarks/cross-language/native-runtime/phase12/approval.kujo "$reviewed" "$revision"`.
The reviewed directory is a trusted input from source control, never a
workflow download. Its receipts.json indexes individual host/gate JSON
files by SHA-256. Reconstruct observations first and review the receipts
against those observations. Hashes detect drift, they cannot authenticate
an untrusted reviewer. Output includes the prior status and all 200
current cells. Exit 1 means hold. Invalid evidence is a runtime error.
Only the four non-Windows instances of the Windows gate are inapplicable.
Run `bash benchmarks/cross-language/native-runtime/phase12/test-approval.sh "$driver"`
with jq and shasum for missing, stale, contradictory and altered inputs.

For CI contract evidence, save the GitHub jobs response for each run as
`RUN.jobs` and job logs as `JOB.log` in a private scratch directory.
Run `bash collect-contracts.sh DIR REVISION PARITY_RUN CONTRACT_RUN`
use the script path from the repository root
(the script reads the historical rollout relative to the root). Review
each returned JSON line, then combine approved records with the reviewed
measurement receipts using `jq -s .`. Run the independent VM on
`index-receipts.kujo ROOT REVISION ARRAY_FILE` with fresh host directories
under ROOT. Failed jobs, absent named tests and missing logs cannot
produce passing receipts. Keep failed observations separately and review
them before indexing. Collection and approval remain separate.
