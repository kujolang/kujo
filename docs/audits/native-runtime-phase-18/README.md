# Native default qualification XVIII

**HOLD.** The ordinary build still uses the VM. The trial combines main at
`6cfe0791` with phases XIII–XVII at `916ff9d5` and tests
`96e5afd9f81b15fdc8e60f35195d4ece9a2b93de`. The synchronous launch
path uses the existing protected stack on both Linux and macOS architectures
for simple VM scripts and checks. Explicit interpreter and JIT controls remain
available. Use `--vm` or `DISABLE_JIT=1` to roll back a trial.

[Matrix](readiness.md) · [Receipts](readiness.json) · [Production observations](production/)

## Five-host findings

Both [campaign A](https://github.com/kujolang/kujo/actions/runs/50859850115)
and [campaign B](https://github.com/kujolang/kujo/actions/runs/50859856671)
passed all 50 original peak comparisons. These programs can use precompiled
workers. Activating Cranelift on the separate generated-code fixture still
exceeds the strict 15% limit on four hosts. The table uses the campaign
with the higher single-worker median ratio per host and the largest observed
chain median excess across both campaigns. Peaks are in bytes.

| Host | VM | Automatic | One generated worker | Chain |
|---|---:|---:|---:|---:|
| Linux x64 | 14,686,208 | 17,231,872 | 17.33% | 22.78% |
| Linux ARM64 | 12,042,240 | 14,401,536 | 19.59% | 22.95% |
| Apple Silicon | 6,471,680 | 7,897,088 | 22.03% | 27.97% |
| Intel Mac | 4,210,688 | 5,115,904 | 21.50% | 29.46% |
| Windows x64 | 9,216,000 | 10,129,408 | 9.91% | 13.32% |

Application peaks passed 10/15 in each campaign. All comparisons require
both the median and the upper paired bound below 1.15. Per-phase RSS changes
are in each lifecycle.json. The retained allocation probe warms once, then
cycles through 128 admitted functions and 32 budget rejections on each of
12 fresh VMs. It checks output, growth at saturation and outstanding Rust
allocation bytes after drop. Mappings have separate owner tests. This
cannot establish indefinite leak freedom.

Warm medians met or beat sequential Clang on 39/50 and 36/50 cases.
The composed workers can use fewer operations. These counts do not establish
equivalent compiler code quality. Windows tree recovery missed twice,
Windows invoices regressed once and Intel scatter missed once. The
supplemental fixed-eight recovery comparison also missed on Windows twice
and Linux x64 and Intel once each. Its original phase XVII treatment is
preserved outside the host-specific recovery list.

Intel startup versus XII moved −2.44% and +1.46%. The paired controls
failed qualification and the first-output p95 rose 17.96% in A. Shared
runner results remain inconclusive. Repeat on a dedicated Intel host.
Apple Silicon missed launch controls too. Bytecode latency needs review on
both Macs and Windows. The new internal comparison sums ISA initialization
through finalization in 100 alternating process pairs per host and campaign
against XII. Require median ratio and upper sign interval below 1.03,
p95 ratio below 1.05 and no established first-use recovery loss.
Linux x64 and Apple Silicon missed this gate.

## Verification

- [Parity](https://github.com/kujolang/kujo/actions/runs/50859862725),
  [platform contracts](https://github.com/kujolang/kujo/actions/runs/50859868342)
  and [code lifetime](https://github.com/kujolang/kujo/actions/runs/50859875667)
  supply the named test receipts in [reviewed.json](reviewed.json).
- [Initial validation](https://github.com/kujolang/kujo/actions/runs/50859881837)
  caught stale VM line numbers after branch integration. Regenerating
  the inventory preserved every entry. [Linux rerun](https://github.com/kujolang/kujo/actions/runs/50864480412)
  at `0027effc` passed all five configurations. Summing test harness reports
  including nested summaries gives 3,530 passes per full configuration and
  3,114 in reduced features. VM, dual and interpreter each passed 150
  runnable fixtures, with 11 skipped. Runtime sources, Cargo manifest,
  lockfile and tests match the measured revision.
- Offline package checks compare SHA-256 for extracted native archives
  and installed npm tarballs with the tested executable. The exact phase
  sequence and result 42 must match for default and automatic runs.
  Explicit VM, interpreter and disabled JIT require no generated phases.
  Signing, publishing, upgrades and release approval remain separate.
- Manual qualification now omits the optional half-hour checks unless
  requested. Scheduled workflows retain them. A missing endurance pair
  yields PARTIAL for gate 33. Qualification-only runs still verify the
  trial digest against the package and benchmark metadata. They cannot
  authorize rollout.

## Reproduction

Run from the repository root with an independent Kujo driver supporting
`--vm`, Bash, jq and shasum. Use a new output directory. The final command
returns 1 on a verified hold and 2 on invalid inputs.

```bash
p=benchmarks/cross-language/native-runtime
root=docs/audits/native-runtime-phase-18
driver=$(command -v kujo)
for d in "$root"/production/*/*/; do
  jq --slurpfile peaks "$d/peaks.json" -f "$p/phase18/check-peaks.jq" "$d/observations.json"
  bash "$p/phase18/test-receipts.sh" "$driver" "$d" "$(basename "$d")"
done
out=$(mktemp -d)
bash "$p/phase12/rebuild.sh" "$driver" "$out/rebuilt" phase18
bash "$p/phase12/approve.sh" "$driver" "$out/rebuilt" phase18 >"$out/decision.json"
```

Each archives.json records GitHub archive digests verified at download.
SHA256SUMS covers the extracted inputs and reconstructed campaign. Rebuild
checks those hashes, recomputes the statistics and compares the summaries.
The independent jq calculation checks the generated worker from raw pairs.
Negative tests exercise wrong target, binary, output, native path, pair
order, timing, sample count and growing retained bytes.

## Decision record

Of the 34 previous non-passes, four are Windows-only exclusions. Eighteen
of the 30 actionable cells passed (five former failures and thirteen
former partials). Twelve still failed. Both Macs newly missed bytecode
latency. These are measurement gates and do not establish causation.
The two campaign snapshots include all ten qualification archives.

The final Intel Mac endurance archive from campaign A arrived after the
initial report. Its digest, binary identity and source hashes matched.
All ten endurance observations passed. The final matrix has 182 passes,
14 failures and four Windows-only exclusions. Automatic execution stays
opt-in for the planned v1.11.0 release.
