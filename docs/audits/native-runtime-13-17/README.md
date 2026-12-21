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
