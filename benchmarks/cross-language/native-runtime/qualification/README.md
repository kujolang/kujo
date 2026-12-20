# Native performance qualification

Use the [matched workflow](../../../../.github/workflows/native-costs.yml) on
a clean revision. The control is the integration commit
`1a454bd7141014940467f5a80e065e2a00816fc6`. Both builds use the locked
release profile with fat LTO, one codegen unit, stripped symbols and
`native-default`. Retain the dependency overrides in Cargo.toml.
The frozen Phase VII controls use thin LTO and a different baseline.
Always identify the campaign before interpreting its ratios.

## Evidence

The Phase V harness retains eleven independent processes per workload and
rotates modes. The Phase VII helpers verify outputs, coverage, RSS and
launch order. The original C programs still execute each step. In addition
the campaign compiles the composed C control with `-DWIDTH=256` to match
the new worker. Do not present block composition as general call speed.

Each host records these additional observations.

- `observations.json` contains 100 alternating launch pairs, each with
  control then candidate values stored as [first stdout byte, exit] in ns.
  Time starts immediately before spawning. The sentinel must equal ready.
  The two separate probes have 12 rotated rows each. Column order is
  control VM, control trial, candidate VM, candidate trial. Each cell
  contains [whole process ns, peak bytes]. Separate trace runs verify the
  weighted precompiled path and backend activation. Emissions count
  generated bodies, not calls. The compiler probe has its own peak gate.
- `frontend.json` covers 31 alternating diagnostic pairs. Parse, compile
  and VM setup counters exclude launch and are not end-to-end timings.
- `package.json` binds the locally packed and offline-installed npm binary
  to the candidate hash. The launcher checks default, explicit VM, auto,
  JIT and interpreter output. No archive is signed or published.
- `summary.json` is derived. Shared runners flag timing changes for review.
  A signal of mixed observations is not proof of neutrality. Keep absolute
  peaks even when both modes grow together.

## Offline reconstruction

Verify the action artifact digest before unpacking each ZIP into a fresh
directory named linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64
or windows-x86_64. Supply a trusted Kujo CLI with explicit VM support.

```sh
set -eu
s=benchmarks/cross-language/native-runtime
"$driver" run --vm --scheduler-no-timeout "$s/phase7/verify.kujo" "$driver" "$root" "$revision" merged >readiness.json
for host in linux-x86_64 linux-aarch64 macos-x86_64 macos-aarch64 windows-x86_64; do
  "$driver" run --vm "$s/qualification/check.kujo" "$root/$host" "$revision" >"$host.json"
  GITHUB_SHA="$revision" node "$s/qualification/annotate.js" "$host.json"
done
```

The separate Linux application campaign uses three offline datasets, 32
rotating rounds, 11 warm invocations per process, a 17-size call sweep,
five held-out weighted sizes with a sequential C reference, and 11 paired
10,000-file site builds. Clock readings are reported separately, never
subtracted. An elapsed value of zero on a tiny C call signals timer
quantization. Do not use it as a speedup denominator.

## Regression policy

When installed on the default branch, the parity workflow checks relevant
pull requests and runs Monday through Saturday. The matched fleet runs on
Sunday, applications on Tuesday and the full feature matrix including
a 30-minute Linux soak on the first of each month. Times are UTC.
Keep the control pinned. Changes to the release profile or baseline require
an explicit review of the expected build metadata and paired measurements.
Archive verified raw observations before Actions retention expires.
Any invalid checksum, missing host, unsupported substitution, wrong build
identity, lost coverage or primary overhead at or above 15% blocks rollout.
Review timing warnings by reproducing on a quiet machine with unchanged
inputs, mirrored order and identical-binary controls. Never enable an
execution tier from a timing workflow.

For the archived VIII–XI audit run
`bash benchmarks/cross-language/native-runtime/qualification/rebuild.sh "$driver"`
from the repository root with jq installed. This verifies the manifest,
reconstructs the summaries in a scratch directory and renders the reports
using the reviewed job record in validation.json. Review the resulting diff.
The job record and transfer digests are trust inputs. This offline check
does not re-run hosted tests or authenticate a replacement manifest.
