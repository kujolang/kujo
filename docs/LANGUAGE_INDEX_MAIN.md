# Language Index regression check on main

**2026-12-24** · [Roadmap](LANGUAGE_INDEX_ROADMAP.md) · [Field comparison](LANGUAGE_INDEX_COMPARISON.md)

The first merge kept the native result but slowed the standard bytecode
runner. Against the final performance branch, batch p95 rose **9.88%**
and the Strings family rose **5.74% wall and 6.04% CPU**. Uncached and
cached direct CLI batch p95 also rose 5.17% and 5.30%. The
[initial receipts](../benchmarks/language-index/evidence/linux/main-check/initial/)
preserve these results.

The follow-up moves checked integer counter updates ahead of the general
load path and delays packed-array inspection until numeric dispatch misses.
It retains overflow, mutation checks and ordinary error handling.
The [rerun](https://github.com/kujolang/kujo/actions/runs/51646213677)
reduced the standard bytecode p95 gap to **+0.37%**, with direct and cached
p95 **4.05% and 5.06% faster** than their controls. The rerun used new
hosts, so the comparisons describe paired results on each host and cannot
isolate the effect of the code change from differences between CPUs.

## Final comparisons

[Source](https://github.com/kujolang/kujo/actions/runs/51646816825) compares
the deferred runtime loader with pre-merge main `770ed191`. The other
five modes compare with `1e8f14bb`, the final performance branch including
the edit-distance fix. Both builds use the same flags within a comparison.
Percent changes use after / before. Lower is better. Times are milliseconds
and RSS is KiB. Each row links to absolute values, all three ratios, worst
families and individual task exceptions.

| Mode | Wall | CPU | Peak RSS | Batch p95 | Startup p95 |
|---|---:|---:|---:|---:|---:|
| [Source](../benchmarks/language-index/evidence/linux/main-check/final/source/summary.txt) | −1.16% | −1.22% | +2.07% | −6.07% | −0.68% |
| [Direct](../benchmarks/language-index/evidence/linux/main-check/final/direct/summary.txt) | −0.50% | −0.66% | +1.83% | −4.05% | −0.44% |
| [Warm cache](../benchmarks/language-index/evidence/linux/main-check/final/direct/summary.txt) | −2.98% | −3.54% | +1.38% | −5.06% | −0.57% |
| [Bytecode](../benchmarks/language-index/evidence/linux/main-check/final/vm/summary.txt) | +0.23% | +0.48% | +0.69% | +0.37% | +0.88% |
| [Light](../benchmarks/language-index/evidence/linux/main-check/final/vm/summary.txt) | −2.21% | −2.17% | 0.00% | −0.73% | −0.67% |
| [Native](../benchmarks/language-index/evidence/linux/main-check/final/native/summary.txt) | +0.24% | +0.11% | +0.48% | −0.74% | −0.28% |

All 96 programs passed in all six modes. No final family median exceeded
the 5% wall, CPU or RSS regression limit. The largest aggregate memory
increase was source, from 16,033 to 16,363 KiB. Source wall fell from
29.022 to 28.711 ms. Native maximum observed RSS stayed at 68 KiB.

Individual tasks varied. Standard bytecode coins rose 5.84% in wall time.
A [confirmation on main](https://github.com/kujolang/kujo/actions/runs/51647474709)
on another host found [no individual VM task above 5%](../benchmarks/language-index/evidence/linux/main-check/confirm/summary.txt).
Standard bytecode wall was 1.03% higher and batch p95 was 2.68% lower.
Native clock_time, choose and convolution were over 5% slower by wall,
prime by CPU and tabs by RSS. None repeated the initial native exceptions
despite identical ELF hashes. Treat these as host-specific observations.

The native ELF grew from 27,485 to 27,707 bytes with bounded I/O retries.
The initial and final merged builds emitted identical executables.
Median C-relative index scores were 73.86 before and 73.87 after in the
final comparison. This is a local comparison with a freshly compiled C
control using edition 12 source counts. It does not update the public rank.

[Final Linux validation](https://github.com/kujolang/kujo/actions/runs/51644383884)
passed 1,788 selected Rust tests with two ignored, plus 150/150 runnable
fixtures in each mode. macOS passed 1,752 selected tests with two ignored.
Both counts exclude a nested child process. The measured revision
`c2f2bd4e` is on main. The subsequent commits added the benchmark driver
and replaced a lazy tuple with `then_some` in the build script to satisfy
[strict Clippy](https://github.com/kujolang/kujo/actions/runs/51646056898).
The runtime sources and ABI inputs are unchanged. The direct group also ran
empty, hello, JSON, 24 imports and denied-read controls with caching off,
cold, warm and with standalone bytecode.

## What ran

[Main](https://github.com/kujolang/kujo/commit/38ed1d6daa50220ef48642c7b3a3462e6994fa4b)
contains both pre-merge tips. It retains standalone I/O grants and bounded
write retries in native batch mode. [Linux tests](https://github.com/kujolang/kujo/actions/runs/51642026769)
passed 1,787 selected Rust tests with two ignored, plus 150/150 runnable
fixtures each for VM and dual. The corresponding macOS selection passed
1,751 tests with two ignored. Both counts exclude a nested child test.
The selection differs by platform and test targets.

The [paired check](https://github.com/kujolang/kujo/actions/runs/51643260524)
ran after the push. It checked out main and verified that the
[release build](https://github.com/kujolang/kujo/actions/runs/51641474194)
at `294538ea` differed only in the debug test for captured optimizer output.
The [controls](https://github.com/kujolang/kujo/actions/runs/51641185986)
use the same compiler and flags. Both build runs had separate earlier test
failures, resolved by formatting and updating that debug test.

Each comparison used one CPU on a shared Ubuntu 24.04 x86-64 runner.
Compare within rows only. Three paired trials alternate execution order.
Each side per trial covers all 96 programs in two sessions with one warmup
and four measured launches per program per session. Each batch gets a
separate peak RSS launch with identical arguments. The upstream meter
checks exit status, stderr and exact answers. Startup has 600 measured
launches per trial. Wall, CPU and RSS use session medians, the median
across sessions, geometric means within families and the median across
families. Tail values use nearest-rank p95 across measured launches.
Report medians of three values and medians of paired ratios separately.
RSS measures process peaks. This check does not assess long-running leaks,
exclusive-core performance, all default features or release eligibility.

## Reproduce

Use the [pinned upstream checkout](LANGUAGE_INDEX_BENCHMARKS.md) at
`b17ba1b1cd7c8157bf80695a66cea4156b93a5c3`. The
[driver](../benchmarks/language-index/merge_check.py) calls the upstream
Python generator, oracle, meter and aggregation code directly.

From each Kujo checkout on Linux set `profile` and point `BIN` to a fresh absolute output
directory. Use `source` for the deferred loader and `direct` for the
remaining groups. Build each side separately.

```bash
mkdir -p "$BIN"
git rev-parse HEAD >"$BIN/revision"
rustc -Vv >"$BIN/toolchain"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_OPT_LEVEL=2
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_INCREMENTAL=0
flags=(--locked --release --no-default-features)
if [[ "$profile" = source ]]; then
  unset KUJO_DIRECT_RUNTIME
  cargo build "${flags[@]}" --features runtime-network --bin kujo
else
  export KUJO_DIRECT_RUNTIME=1
  cargo build "${flags[@]}" --features experimental-aot --bin kujo --bin kujo-bytecode
  cargo rustc "${flags[@]}" --features experimental-aot --bin kujo-light -- -C target-feature=+crt-static -C relocation-model=pic
  cp target/release/{kujo-bytecode,kujo-light} "$BIN/"
fi
cp target/release/kujo "$BIN/"
```

In the upstream checkout, set `driver` to the absolute path of the driver.
For each of `source`, `direct`, `vm` and `native`, set `group` accordingly,
point `before` and `after` to the corresponding binary directories and
use a fresh `out`. To replay [saved receipts](../benchmarks/language-index/evidence/linux/main-check/)
set `out` to the group directory and run only the second line.

```bash
PYTHONPATH=. python3 -B "$driver" "$out" "$group" "$before" "$after"
PYTHONPATH=. python3 -B "$driver" "$out"
```
