# Interpreting the results

## Memory and compiler activation

All 50 same-executable peak comparisons passed. The worst was Windows
scatter at 12,800,000 automatic versus 12,656,640 VM bytes, an excess of
143,360 bytes (1.133%). The old 26/50 result is a historic campaign.
The direct VI and VII peak values [by workload](details.md) are from
the new campaign. On Linux some VM medians increased modestly. For example
Linux x64 scatter grew by 320 KiB in VM mode and 296 KiB in automatic mode.
This case passed the relative gate but did not save absolute memory.

Diagnostics confirmed 8 precompiled Rust cases and 2 existing VM reduction
cases on each platform. No default probe reported compiler activation.
Native selection and execution are different events. The separate IR
check still generated a Cranelift array worker. There is no compiler time
to subtract from a precompiled hit. First call includes recognition,
guards, dispatch and computation. Diagnostic tracing was off during timing.

The production Intel first automatic call increased RSS by 1,642,496
bytes in VI and 86,016 bytes in VII. Main text accounted for 1,462,272
bytes (89.0%) of the VI delta and 53,248 bytes in VII. Additional live heap
fell from 8,208 to 336 bytes. The next 999 candidate calls added 28,672
resident bytes. Apple Silicon first text fell from 1,900,544 to 147,456
bytes. Linux x64 first text fell from 3,670,016 to 196,608 bytes. On
Windows the helper observed 449 → 53 additional page faults and private
commit growth of 118,784 → 8,192 bytes. It does not identify image pages.
These are live checkpoints in independent processes, distinct from peak
RSS in timed children. No assumption about charged, shared or reclaimable
bytes follows from residency alone.

The staged probe cannot separate compiler register allocation, instruction
selection, relocation or code-page packing. It observes process state
rather than every backend pass. Startup and shutdown do not expose all
33 internal timestamps. The growth series exercises the general fallback,
while the affine probe measures a first hit and reuse. These tests do not
establish leak freedom after module destruction.

## Startup

On Intel, the two independent direct launch campaigns passed the specified
median and p95 thresholds against V and VI. Each balanced 100 pairs for
the minimal script and another 100 for check, reversed paths and included
two identical-binary comparisons. See [direct controls](details.md).
The VI comparison improved median startup by 2.64% and check by 6.91%.
The paired startup interval was 0.9625–0.9998. Against V the startup
median improved by 3.24% and check by 8.96%.

The independent [wrapper measurements](platforms.md) disagree. Intel
process-peak wrapper medians rose from 12.761 to 14.082 ms. The Kujo
spawn wrapper rose from 36.146 to 45.096 ms. These include additional
process and capture work. They do not identify a loader, signature,
filesystem or compiler cause. Apple Silicon's direct median rose 1.38%
and the upper paired bound was 1.067. Identical candidate copies there
differed by 10.57% at p95. Thus the direct Intel objective passed, but
the broader startup decision remains inconclusive. Retest on a quiet
dedicated machine with time to first readable output, launch order,
signing and page-cache state controlled. Do not mix the older 14.889
and 15.976 ms figures with the new direct-parent measurements.

On Linux x64 the separate no-LTO, 16-codegen-unit control increased binary
size from 50,764,520 to 54,891,160 bytes. Direct median launch rose from
3.818 to 4.095 ms. Its paired interval was 1.033–1.118. Reject this
combination. The experiment cannot isolate individual compiler settings.
PGO, order files, changed allocators and backend replacement were not
validated or enabled. Kernel gains came from avoiding compiler activation
for proven code, without a release toolchain change.

## Warm execution and first use

* The original C arithmetic and call loops apply sequential updates. The
  new closed worker composes 64 updates when every checked step is safe.
  Gains of 60–82× for arithmetic and 26–53× for long calls against VI
  reflect that transformation. Against similarly composed C, arithmetic
  took 0.99–1.28× and long calls 1.14–3.08×. Numbers against serial C
  should never be quoted as per-instruction or arbitrary call performance.
* At 512 steps, Kujo still took 1.23–3.65× the sequential C time and
  roughly 300–663× the batched composed C kernel. The latter excludes
  guest dispatch and plan checks. The [sweep](applications.md) shows a
  roughly 5 µs floor across 1–512 guest updates on Linux x64. Next measure
  the VM call window, callee lookup, clock boundary and binding guard
  separately before changing the ABI. First calls fell from 144–508 µs
  to 15.7–32.8 µs and cumulative break-even moved from 6–38 to one.
* Both scatter paths already use VM reductions. Their near-equal runtimes
  do not support a promotion claim. Automatic crossed VM after 33 calls
  on Windows and had no sustained crossover through 100 on four hosts.
  Each platform improved warm scatter versus VI by 1.12–1.32× on medians,
  with some mixed intervals.
* The Intel fixed-array median regressed 124.63 → 137.91 µs. Windows
  Lucas regressed 93.80 → 104.10 µs even though it stayed faster than C.
  Lower first-use costs and peaks do not erase these two warm regressions.
  An isolated Intel experiment compared the mask loop with sequential
  slice chunks. Over 15 alternating batches of 90 calls with 80,000
  steps, width eight improved 226 → 213 µs but widths one, two and four
  worsened 478 → 520, 262 → 494 and 227 → 283 µs. Reject unconditional
  substitution. Profile residue-cycle unrolling across widths and dynamic
  two-terminal selection on Windows. The production data do not establish
  the individual instruction responsible for either regression.

## Application evidence

The [extended report](applications.md) keeps both Linux x64 trials. The
second run includes all three datasets, 32 rotating rounds, 11 warm passes
and independent process peaks. It did not reproduce a large dictionary or
JSON loss on compact inputs. Compact dictionary updates still cost 2.6%
more. Compact and wide UTF-8 scans cost about 5.7% and 3.8% more. The scan
uses a contains predicate and byte length, outside the integer-pair worker.
No attribution to a specific code change is established. The separate
12,000-operation Linux x64 JSON probe also regressed 8.948 → 9.293 ms.
There was no decoder rewrite in VII. Do not claim general JSON or text gains.

Wide and sparse structured log reductions improved 1.11× and 1.12×.
The 42-pair explicit VM invoice recheck improved from 146.301 to 133.447 µs.
The same-run VI comparison does not resolve the cause of the earlier V/VI
variation. The static-site pipeline was essentially flat. The read stage
is a component of that pipeline, not independent evidence about arbitrary
file processing. Strict offline replay includes IO and process overhead.
There are no new general claims about databases, online API service,
model execution, third-party applications or other operating systems.
