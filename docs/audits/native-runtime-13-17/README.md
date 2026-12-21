# Native performance XIII–XVII

## XIII · Integration

The main branch advanced from 1a454bd7 to b0f3ecc0 by fast-forward.
The two matched [Phase XII campaigns](../native-runtime-phase-12/platforms.md)
are the production control. An offline checkout reconstructed all ten
host records and the 200-cell hold decision. The trial remains opt-in.

## XIV · Cold projections

A three-input postfix expression can use scalar temporaries on an uncached
split row. Require a left-associated arithmetic pair, another arithmetic
operator and independent projected values. Preserve checked operations
and decline to generic execution on conversion failure. A regrouped
expression or accumulator read retains stack evaluation. The weak cache
still admits only repeated observations. No extra per-VM storage.

In an isolated optimized Intel Rust comparison on 8,192 UTF-8 rows and
61 alternating samples, first traversal took 421111 ns before and 401085 ns
after. A separate fused projection/cache-population experiment took
501045 ns versus 456576 ns on the second traversal and was dropped.
Shared hardware, no release claim. Six isolated text tests passed.

The [isolated profile trial](profiles.md) did not qualify for deployment.

## XV · Checked arithmetic and private arrays

The affine worker validates the original recurrence and all composed
bounds. It consumes full 16,384-step blocks only when no cancellation
source exists. The 256-step polling boundary stays intact for cancellable
runs. A 16-step block reduces the tail. Plan storage rises by 48 bytes,
bounded to 64 plans. The matching C control uses the same three widths.
An initial batch of two produced zero ticks in 8 of 15 observations.
The multilevel protocol requires at least 2,048 repetitions and verifies
the count. Earlier campaigns retain their original contract.

An isolated Intel test of 1,000 invocations per sample (31 alternating
samples) took 1,424,649 → 174,497 ns at 512 steps, 3,221,785 → 450,260 ns
at 80,000 and 38,680,548 → 473,582 ns at one million. Those figures
exclude VM entry. The [integrated sweep](local/README.md) includes it.

Private aligned rings at widths 4, 8 and 16 can use constant-size
cycles on ARM64. Unaligned starts and partial tails use the original
mask loop. A four-way unroll lost 11% in an isolated test. Although
constant widths appeared faster on an isolated Intel test, two hosted
production runs found x64 losses. Revision 274dfea6 restores the mask
loop for x64. Keep the comparisons separate across architectures.

See [rejected ring measurements](engineering/rings/README.md) and the
[corrected call sweep](local/corrected/README.md). At 80,000 steps
the integrated sweep improved 1.21×. At 512 steps it improved 1.01×.
The fixed cost of entering and timing the worker dominates small calls.

## XVI · Production decision

**Hold.** The [matrix](readiness.md) has 166 passes, 16 failures,
14 partial results and four inapplicable cells. Keep the VM default,
the native-default trial opt-in and explicit `--vm` rollback.
[Both campaigns](platforms.md) measured 274dfea6. All 50 primary
memory cases passed in each campaign. The generated-code probe exceeded
15% on both Linux hosts and both Macs. Only Windows qualified. Primary
programs can run precompiled workers without activating Cranelift.

In [run one](50710768762.md), 38/50 warm medians matched or beat
sequential C. In the [repeat](50710772695.md), 41/50 did. Block
composition changes the amount of work. Compare the composed C columns
before drawing conclusions about code generation. Short calls were slower
on every platform. The Windows fixed array took 6.0% longer than XII
in the first paired test, then 0.2% less in the repeat with an interval
spanning parity. Both runs took longer than the original main control
in that dedicated comparison. Keep this under review. Both ARM64 hosts
confirmed faster arrays. The Intel startup result remains inconclusive.
Dedicated hardware, compiler residency, cold-path latency, retained
memory and packaging still need qualification. See the [dashboard](comparison.html)
and [raw records](production/).

[Parity](https://github.com/kujolang/kujo/actions/runs/50710775695),
[contracts](https://github.com/kujolang/kujo/actions/runs/50710778597)
and [code lifetime](https://github.com/kujolang/kujo/actions/runs/50710782085)
passed on all five hosts. [Linux validation](https://github.com/kujolang/kujo/actions/runs/50710785773)
reported 3,515 passes in each full configuration and 3,086 in the
reduced-feature job including nested summaries. Each fixture mode
passed 150 runnable cases with 11 skipped. All ten half-hour soaks
passed. No claim of indefinite leak freedom follows.

Reconstruct from the repository root with an independent VM driver.
Use a fresh destination. Exit 1 from approve.sh records the verified hold.
Exit 2 indicates invalid inputs. Charts and tables use the verified JSON.

```sh
p=benchmarks/cross-language/native-runtime
r=docs/audits/native-runtime-13-17
tmp=$(mktemp -d)
bash "$p/phase12/rebuild.sh" "$driver" "$tmp/checked" phase16
bash "$p/phase12/approve.sh" "$driver" "$tmp/checked" phase16 >"$tmp/decision" || test "$?" = 1
cmp "$tmp/decision" "$r/readiness.json"
bash "$p/phase16/tables.sh"
bash "$p/phase16/platforms.sh" >"$r/platforms.md"
bash "$p/phase16/dashboard.sh"
```

## XVII · Standalone integer experiment

The [checked compiler example](../../../examples/checked_aot/README.md)
lowers a restricted Kujo subset to Rust. The [fresh-build experiment](local/README.md)
verified 75 outputs on one reduction. On the shared Intel Mac the Kujo
executable took 43.44 ms versus 42.64 ms for Clang, including launch.
Its build took 705 ms versus 242 ms. The experiment has no general
runtime integration and provides no basis for a general compiler-speed claim.
