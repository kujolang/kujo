# Batch 3 native utility hardening

## Repository and baseline (0–1)

kujolang/kujo · bench/tiny-builds-batch-3 · 2026-12-25

- Start `f05da51012ac02b6373e73a2dcd381d1daf6d419`
- Verified code `a6ffb0ed55b8a05dc251716e21d84cd1bfcc55bf`

Scope is the seven experimental Linux x86-64 tools and their measurement pipeline. The stable compiler, other batches and website are outside this audit. The [Batch 3 guide](../../benchmarks/tiny-builds/batch3/README.md) documents inputs, supported flags, trust requirements and upstream exclusions. See [raw evidence](../../benchmarks/tiny-builds/batch3/results/hardening/) and [hosted workflow](https://github.com/kujolang/kujo/actions/runs/51801429911).

Rebuilt all seven originals twice and matched the earlier recorded Kujo hashes. The original VM passed 524 differential checks and 280 boundary checks. During compilation the original short xargs median lost to GNU (21.284 vs 20.741 ms). Retained that busy run separately. The before column below uses those same original binaries after the build load ended.

## Findings and changes (2–4, 7, 16–17)

| ID | Priority | Area | Finding | Evidence | Action | Status |
|---|---|---|---|---|---|---|
| B3-1 | P1 | Walkers | Per-root buffers exhausted address space | At 64 MiB, 96 roots via argv and NUL lists exited 4. du returned 52 of 1,664 bytes and find 32 of 1,024 | Reuse scratch space in du.kujo and find.kujo. Collapse three inlined du traversals to one dispatch | Four GNU comparisons pass |
| B3-2 | P1 | find | Short circuit hid unknown predicates and a file-list shortcut bypassed filters | False AND unknown returned success. An action before an invalid predicate could run | Validate predicate names before walking and remove shortcut in find.kujo | Exit 1, no marker created, directory filter matches |
| B3-3 | P2 | xargs | Eager lookup failed even when no command would run | Empty -r with absent executable returned 127 vs GNU 0 | Defer lookup to first dispatch in xargs.kujo | Empty, whitespace and replacement cases pass. Real missing child still returns 127 |
| B3-4 | P1 | diff | Full score matrix rejected large-subopt in either direction while a downstream pipeline reported XPASS | Direct -u exited 2 on the GNU fixtures | Roll the shorter score row in diff.kujo and record one decision bit per cell. Preserve deletion ties when transposed | Both directions exit 1 and reconstruct exact bytes with zero fuzz |
| B3-5 | P1 | Benchmark | Pipe preflight differed from timed stdin. Optimized Python could disable assertions | Inspected verify.py and drivers | Check file or null stdin as timed, reject stderr and fail closed on disabled assertions in verify.py and tests | Checked before timing on both runners |
| B3-6 | P1 | Compatibility | GNU command suites remain incomplete | See inventory below | Keep ledgers, limits and warning visible | Open |

### Performance and efficiency

The diff cell ceiling rises from 8,388,608 to 67,108,864. The old score matrix alone could reach 64 MiB. New upper bounds are 8 MiB plus one byte for decisions, 65,544 bytes for scores and 327,720 bytes for change groups. Inputs and line offsets are extra. These are allocation bounds, not measured RSS. Worst-case work remains quadratic. The 64 MiB tests bound virtual address space. No build-time or peak-RSS claim.

All seven ELFs were 71.3–81.7% smaller than their installed GNU counterparts across the two runners. Kujo recorded lower medians in 14/14 workloads twice per runner (56 comparisons). Each time cell shows Kujo/GNU milliseconds for short · larger inputs, including startup. The last column is the minimum GNU/Kujo median ratio across both sizes, both runners and both post-change runs. Three warmup pairs preceded 15 alternating measured pairs. Recomputed every median from the samples and verified identical Kujo hashes across runners.

| Tool | ELF bytes before → now | GNU bytes VM / hosted | VM before | VM now | Hosted now | Minimum speedup |
|---|---:|---:|---:|---:|---:|---:|
| cut | 10638 → 10638 | 43616 / 39432 | 1.001/2.771 · 14.771/23.242 | 1.390/2.648 · 14.206/21.769 | 0.258/0.627 · 5.149/7.862 | 1.527× |
| tr | 9476 → 9476 | 51776 / 47624 | 0.838/2.483 · 5.414/10.998 | 0.890/2.390 · 4.609/10.058 | 0.250/0.613 · 1.084/3.156 | 1.879× |
| tail | 18407 → 18407 | 72312 / 64032 | 1.517/3.574 · 1.678/3.699 | 1.037/2.560 · 1.192/2.624 | 0.254/0.621 · 0.287/0.636 | 2.159× |
| diff | 25703 → 26358 | 137960 / 137776 | 1.326/4.743 · 11.221/19.208 | 1.481/3.136 · 7.779/14.729 | 0.255/0.697 · 4.365/7.968 | 1.825× |
| find | 41569 → 41637 | 216632 / 204264 | 1.893/5.313 · 3.339/7.323 | 0.950/3.204 · 1.527/4.059 | 0.288/0.863 · 0.737/1.467 | 1.992× |
| du | 39487 → 21895 | 100960 / 100872 | 1.367/3.502 · 5.790/6.482 | 1.027/2.325 · 3.452/5.408 | 0.306/0.699 · 2.034/2.435 | 1.197× |
| xargs | 15326 → 16363 | 68088 / 63912 | 8.639/10.082 · 10.007/14.104 | 7.018/8.466 · 9.854/11.071 | 0.814/1.340 · 1.606/2.234 | 1.123× |

The original unloaded VM comparison also won 14/14. Load varied even for unchanged binaries. These comparisons support workload-specific wins over GNU, without isolating the effect of code changes on timing. Both timed diff cases use equal files, so they do not measure the new reconstruction algorithm. The smaller du executable saves 17,592 bytes. The other three changed programs grew by 68–1,037 bytes.

### Output and developer experience (5–6, 14–15)

No model calls, prompts, replay, schemas or token costs in these tools. The guide distinguishes historical charts from this run. Compact status lines and a single table link to detailed machine-readable evidence. The workflow retains verbose diagnostics. Help and version strings intentionally identify their own projects and are checked separately.

### Security, determinism and dependencies (8–9, 11)

Trusted input only. The direct ELF builds use Linux syscalls with no runtime library. No new tool permissions. Only find and xargs are built with process execution. PATH lookup and argv dispatch run children with the user's privileges. Invalid predicate checks reduce unintended execution but cannot sandbox actions. No changes to parallelism. Sequential roots reuse storage within a process. Repeated builds with PATH empty of tools and cross-run SHA checks cover determinism.

The test workflow adds GNU patch for real reconstruction. No application dependencies changed. Upstream coreutils 9.4, diffutils 3.10 and findutils 4.9.0 archives are SHA-256 checked before builds. Use a disposable non-root guest. Runner packages and kernels vary.

### Compatibility (10)

The CLI differences are the corrections above, the larger diff limit and its diagnostic. Consumers relying on ignored predicates or eager missing-command errors may see different exit status. No public language API, file format, report schema, user configuration or environment variable changes.

Both runners passed 524 differential and 280 boundary checks plus the new hardening tests. The separate 11-script sample passed with two adjusted Kujo probes (cut memory floor and diff procfs). Stock results below retain skips.

| 106 scripts | PASS | FAIL | SKIP | XFAIL | XPASS |
|---|---:|---:|---:|---:|---:|
| VM Kujo | 81 | 10 | 14 | 0 | 1 |
| VM GNU | 93 | 0 | 12 | 1 | 0 |
| Hosted Kujo | 83 | 9 | 13 | 0 | 1 |
| Hosted GNU | 94 | 0 | 11 | 1 | 0 |

No script status changed from the prior ledgers. There were no script errors or timeouts. Both runners still fail eight diff scripts and du long-from-unreadable. VM du also fails bigtime. The large-subopt XPASS now has separate patch evidence. It is not counted as a pass.

Separately, both xargs DejaGNU runs passed 96/96. On each runner find emitted 413 PASS, 155 FAIL, 16 ERROR and 2 UNRESOLVED diagnostics against 487 GNU PASS. These are messages, potentially several per case. Totals are unchanged. Some diagnostic text changed, e.g. naming unsupported -execdir earlier. CI warns on these gaps. A green job alone cannot support a drop-in claim.

## Verification receipt (12–13, 18)

Local host commands after restoring sparse checkout fixtures (including benchmarks/http-pong required by native_elf). Initial sparse build/test attempts lacked files. The corrected build and all 11 native tests passed.

```sh
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 OPENSSL_NO_VENDOR=1
cargo fmt --check
cargo build --offline --locked --no-default-features --features runtime-network --bin kujo
cargo test --offline --locked --no-default-features --features runtime-network --test native_elf
benchmarks/tiny-builds/batch3/build.sh
```

Linux guest commands from the staged binary directory with GNU_BIN pointing to GNU tools and local DejaGNU helpers on PATH. The workflow .github/workflows/tiny-batch3.yml runs equivalent gates and retains the full inventory even on mismatches.

```sh
bash full.sh >full.log 2>&1
bash upstream.sh >suites.log 2>&1
python3 tests/stress.py >stress.log 2>&1
python3 tests/hardening.py >hard-final.log 2>&1
(cd old && python3 ../verify.py >before-idle.log 2>&1)
for tag in primary repeat; do
  python3 verify.py >"$tag.log" 2>&1
  mv report.json "$tag.json"
done
```

tests/hardening.py covers B3-1 through B3-4, including 28 GNU comparisons around byte boundaries and both patch directions. An additional VM comparison against the previous Kujo diff matched status, stdout and stderr in 500/500 cases (Python Random seed 1129, two files of 1–59 lines drawn from a–d, alternating normal and unified). This checks tie preservation independently of the GNU comparisons.

## Cross-repository follow-ups and remaining work

No changes required in other repositories.

- **P0** — None identified within scope.
- **P1** — Resolve remaining GNU script failures and find diagnostics before claiming compatibility. Revisit unsupported actions under explicit capability design.
- **P2** — Investigate skipped probes with appropriate isolated filesystems and tools.
- **P3** — Extend performance coverage to dissimilar files and parallel child dispatch.
- **Needs more evidence** — Sustained throughput, loaded-host variance and peak RSS across machines.
- **Not worth changing** — Imitating GNU identity strings or tuning for individual fixture paths.
