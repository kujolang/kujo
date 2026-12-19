# Phase V native performance trial

The opt-in trial is ready for wider testing. Keep the shipping default unchanged.
The strongest gains came from avoiding generic recursive frames and eliminating
repeated interpretation of array indices. First-use memory and platform variation
still preclude a general near-C claim. See the [readiness matrix](native-runtime-phase-5/readiness.md),
[production results](native-runtime-phase-5/platforms.md) and
[Windows dispositions](native-runtime-phase-5/windows.md).

## Evidence and interpretation

Compare 707c1d14 (Phase IV) to a3034318 (Phase V). The local driver revision
3b175401 changed only tests and workflow triggers relative to a3034318.
Source, lockfile, features and application binary are identical between
the two local final campaigns, as their SHA-256 fields show. Subsequent
test and documentation revisions leave the runtime unchanged. Stable 1.10.0
and its installed binaries are outside these comparisons.

The original installed-runtime experiment reported 1,428.686 / 33.907 / 5.162 ms
for VM, eager JIT and C arithmetic and 473.748 / 9.699 / 0.244 ms for recursive
Fibonacci. Those older observations motivate the work. Changes in programs,
builds and measurement boundaries prevent calculating a historical speedup
by dividing across campaigns.

Local engineering builds use Rust 1.96.0, Cranelift 0.113.1, release optimization,
16 codegen units, no LTO, unstripped and native-default on both sides.
The host was an Intel i7-9750H Mac with 16 GiB, Darwin 25.6.0 and Apple
Clang 17.0.0. The volume is APFS on PCIe solid-state storage. AC power
was observed during the audit. Frequency and thermal state were uncontrolled.
Processes share a development machine. Treat small changes as uncertain.
Hosted builds instead use the checked-in release profile. No wall-clock gate
runs on shared CI. These are internal development measurements.

The portable suite uses eleven independent rotated rounds. One process
per case and mode supplies a cold invocation then five warm calls, 99 for
dynamic scatter and 999 for short calls. The original lab uses seven
processes and five warm samples. Times in the tables are milliseconds.
Warm results use medians of process medians. IV/V divides old elapsed time
by new elapsed time. V/C divides trial elapsed time by reference time.
Ratios use unrounded measurements. The comparator's signal requires a
greater than 5% median difference and at least 80% of pairs moving more
than 5% in that direction. It is a screening rule. Inspect paired intervals,
dispersion and the raw samples before interpreting it as evidence of a change.

“Auto” is the unflagged trial binary, which can run VM code, a checked
reduction or a native worker. “JIT” is explicit eager JIT. Algorithm,
input and checksums are matched. Representations and library work differ.
C uses packed data for the new scatter case. The older bucket case uses
the original held-out driver. Fixed dictionary keys permit direct indexing
in Kujo while the C implementation uses hashing. Some string and JSON
kernels compute a projection such as encoded length where the C reference
formats bytes. The JSON decode reference also has its own parser costs.
Those results cannot establish general collection, serialization or parser
superiority. Fixture loading is outside kernel time and affects process RSS.

## Extended engineering results

[Raw samples](native-runtime-phase-5/samples.json) ·
[Distributions and comparisons](native-runtime-phase-5/results.json) ·
[Six-mode differential](native-runtime-phase-5/differential.json).
The second table gives cumulative cold costs, break-even invocation versus
the same revision's VM and peak MiB, including startup. A dash means no
sustained crossover in the observed window or no observation.

| Workload | IV auto | V auto | IV VM | V VM | IV JIT | V JIT | C | Auto speedup | V/C | Signal |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| arithmetic | 6.93 | 6.946 | 178.177 | 169.31 | 8.252 | 8.391 | 6.555 | 1 | 1.06 | noise_or_mixed |
| calls | 0.478 | 0.467 | 71.302 | 70.543 | 0.622 | 0.616 | 0.445 | 1.03 | 1.05 | noise_or_mixed |
| dynamic | 0.087 | 0.047 | 0.086 | 0.047 | 0.086 | 0.047 | 0.029 | 1.87 | 1.61 | improvement |
| fib | 0.657 | 0.363 | 209.237 | 205.291 | 0.675 | 0.662 | 0.243 | 1.81 | 1.49 | improvement |
| fixed8 | 0.306 | 0.186 | 75.903 | 77.573 | 0.307 | 0.185 | 0.13 | 1.65 | 1.43 | improvement |
| invoice | 0.384 | 0.414 | 0.394 | 0.445 | 0.381 | 0.416 | 0.433 | 0.93 | 0.96 | noise_or_mixed |
| lucas | 0.605 | 0.452 | 237.899 | 236.077 | 0.605 | 0.605 | 0.25 | 1.34 | 1.81 | improvement |
| short | 0.016 | 0.016 | 0.494 | 0.493 | 0.019 | 0.018 | 0.003 | 1 | 5.31 | noise_or_mixed |
| strided7 | 0.792 | 0.606 | 160.177 | 180.08 | 0.736 | 0.585 | 0.298 | 1.31 | 2.03 | improvement |
| tree | 87.098 | 0.134 | 57.229 | 56.6 | 87.115 | 85.357 | 0.105 | 650.21 | 1.28 | improvement |

| Workload | IV first | V first | IV first two | V first two | IV break-even | V break-even | IV VM peak | V VM peak | IV auto peak | V auto peak | V auto over VM |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| arithmetic | 8.529 | 8.315 | 15.441 | 15.357 | 1 | 1 | 6.12 | 6.07 | 7.57 | 7.51 | 23.76% |
| calls | 2.016 | 2.013 | 2.6 | 2.559 | 1 | 1 | 6.1 | 6.06 | 7.63 | 7.52 | 23.97% |
| dynamic | 0.343 | 0.328 | 0.617 | 0.539 | — | 1 | 8.33 | 8.3 | 8.37 | 8.32 | 0.24% |
| fib | 13.575 | 3.636 | 14.217 | 4.013 | 1 | 1 | 6.18 | 6.14 | 8.89 | 7.64 | 24.36% |
| fixed8 | 1.766 | 1.639 | 2.087 | 1.826 | 1 | 1 | 6.11 | 6.07 | 7.64 | 7.53 | 24% |
| invoice | 0.461 | 0.506 | 0.876 | 0.942 | 1 | 1 | 7.9 | 7.85 | 7.88 | 7.83 | -0.2% |
| lucas | 15.104 | 4.841 | 15.709 | 5.294 | 1 | 1 | 6.17 | 6.13 | 9.06 | 7.77 | 26.91% |
| short | 0.62 | 0.613 | 1.139 | 1.118 | 7 | 7 | 6.25 | 6.15 | 7.71 | 7.63 | 24% |
| strided7 | 2.734 | 2.354 | 3.591 | 3.012 | 1 | 1 | 6.13 | 6.08 | 7.69 | 7.59 | 24.87% |
| tree | 98.164 | 3.88 | 184.926 | 4.021 | — | 1 | 6.14 | 6.1 | 9.45 | 7.71 | 26.38% |

## Engineering decisions

### Private recursion and warmup

* 55a83521 and 1207705a. Phase IV emitted a generic entry, recursive
  worker and direct wrapper even for a closed scalar expression. In the
  automatic tier, 512 observed calls can trigger early promotion when the
  active caller is the same chunk, the body has two direct self-call sites
  and the normal threshold would be later. This is a cost heuristic.
  Eligibility still requires exact immutable integer arguments in the first
  one or two slots, known global self identity, no captures or handlers,
  a bounded verified expression, valid depth and admission credit. It
  rejects loops, task cancellation, measurement and VM debug paths.
* The private wrapper uses the target ABI. The internal Fast convention
  carries primitive arguments, remaining depth and two results (value and
  failure). No VM pointer crosses a private recursive edge. A failed
  computation cannot publish state. Disable that entry before executing
  the original VM call, preserving error order and diagnostics. A failed
  identity or type check simply misses. The module owns generated code
  through teardown. The first two-argument test caught an input being
  cleared by boundary initialization. A dedicated second slot fixes this.
  Rejected builds are excluded from the performance data.
* [First iteration](native-runtime-phase-5/iteration-1/results.json).
  One-level expansion improved Fibonacci but slowed Lucas from 0.649 to
  0.749 ms. dac6a83a recognizes two distinct literal equality returns,
  never a pair of arbitrary predicates. An isolated rotating emitter test
  (56 rounds, eight calls per timing) compared zero through three additional
  levels. Fibonacci took 0.686 / 0.460 / 0.411 / 0.424 ms. Code grew from
  291 to 558, 1,014 and 1,891 bytes. For Lucas the last two variants used
  1,720 and 3,448 bytes. Limit expansion to two levels, two recursive sites
  and at most 19 steps after the terminal prefix. A terminal child consumes
  depth even when inlined. The integrated repeat reversed the Lucas loss.
  Negation bytecode has a separate general-path regression test.
* The original generic and direct Fibonacci bodies plus worker reported
  7,104 + 5,232 + 358 bytes. The final private worker reports 1,014 bytes.
  This excludes its ABI adapter, page padding and allocator metadata.
  The change primarily benefits automatic execution. Eager JIT retains
  generic behavior, particularly expensive for the two-argument tree.
  The remaining cost includes checked arithmetic, logical depth and
  propagating failure through an actual call tree. Neither memoization
  nor an algorithm change was used.

### Indexed access and reductions

* ce42cc33. [Isolated array experiments](native-runtime-phase-5/arrays.md)
  separate masking, forwarding and proof changes. Requiring a single
  nonnegative induction variable and checked stride permits a bound tied
  to one SSA value. A different register, a smaller collection or an
  unproven transformation keeps the check. Identical ordered dictionary
  domains can share selectors. Explicit forwarding duplicated backend work.
  A standalone mask hurt fixed arrays. The remaining strided gap includes
  checked updates, non-power-of-two arithmetic and independent second reads.
* The 136-byte host Value made repeated integer-key loads costly. A VM
  can retain one weak identity and at most 32,768 u16 keys, with a 2,048-row
  minimum. No tagged array is replaced. The first visit records identity.
  The second may pay conversion, and rejected inputs retain generic handling.
  Weak ownership prevents reuse of an old address and forces detachment on
  writes. No strong guest reference or element pointer is cached. A writable
  dense dictionary view requires exclusive Arc access. Width is rechecked
  on every traversal. The optimization favors repeated use. Compact, mixed,
  one-shot and very large inputs should not be assigned the wide speedup.
* dd164136. Use checked unsigned magnitudes to bound any cell by the
  initial maximum plus n times the absolute delta. Bound every product and
  prefix by the greatest possible weight and number of updates, including
  initial accumulator magnitude. If any bound fails, use per-step checked
  arithmetic. Retain bounds checks in both loops. Compare the wide and
  sparse held-out wins against the slower compact result and the new
  scatter probe. The latter compares against packed C and includes table
  setup. The local repeat did not isolate an additional reliable speedup
  from this arithmetic proof beyond the packed representation.

### VM, memory and applications

* Integer-only local comparisons and checked arithmetic avoid reconstructing
  two generic values or preparing a discarded diagnostic. Mixed types and
  faults return to the original path. The ordinary VM improved on larger
  repeated reductions. The explicit VM showed no broad numeric or function
  speedup in the paired suite. No general tagged representation change,
  new persistent executable cache or unbounded pool was introduced.
* The compiler is boxed and initialized on demand. Runtime symbols resolve
  on use and each compilation drops its Cranelift context. This reduces
  retained scratch for individual functions. It may increase allocation
  churn in many-site workloads. The automatic budget still limits attempts
  and bytecode, not the entire memory footprint. No absolute process memory
  or leak-freedom claim follows from a flat trace.
* [Live memory checkpoints](native-runtime-phase-5/growth.json) use seven
  untimed process pairs per mode. Median auto RSS before promotion was
  12.01 / 11.96 MiB (IV / V), then 13.58 / 13.51 MiB at the first site.
  The increment includes initialization, compiler and first execution.
  At 160 sites it was 16.61 / 17.18 MiB. The 0.57 MiB increase merits
  attention. Both medians held through 1,000 more invocations. Emitted
  bytes were 243,080 / 242,672 with 128 attempts, 64 denied, 64 closed
  and 32 loop sites. Smaller emitted code alone did not lower late RSS.
  The binary went from 57,178,096 to 57,107,296 bytes. Recursive peaks
  fell but several local native cases still use 22–27% more than VM.
  The 15% overhead objective remains open.
* [Strict AI replay](native-runtime-phase-5/engineering/replay.json)
  includes startup, local cassette I/O, output and teardown. After one
  warmup, 15 paired default medians were 22.13 / 23.85 ms. Eager JIT was
  22.99 / 22.77 ms. Replay output, redaction and stream behavior matched.
  The invoice case exercises split, decimal conversion and weighted totals.
  Neither it nor the log probes represents a deployed application service.

## Cumulative warmup

Each cell shows IV / V in ms. The original [curves](native-runtime-phase-5/engineering/curves.json)
and the last two longer traces use different programs. Break-even is
the first invocation after the last observed cumulative loss to VM.

| Trace | 1 | 2 | 10 | 100 | 1,000 | Sustained break-even IV / V |
|---|---:|---:|---:|---:|---:|---|
| compact | 1.445 / 1.391 | 1.524 / 1.474 | 2.119 / 2.095 | 9.275 / 9.292 | — | 1 / 1 |
| compact_once | 1.517 / 1.433 | — | — | — | — | 1 / 1 |
| compact_twice | 1.572 / 1.429 | 1.655 / 1.511 | — | — | — | 1 / 1 |
| inventory | 0.188 / 0.123 | 0.326 / 0.193 | 0.774 / 0.388 | — | — | — / — |
| signed_long | 1.897 / 1.77 | 2.25 / 2.116 | — | — | — | 1 / 1 |
| signed_short | 3.871 / 3.883 | 5.462 / 5.428 | 6.034 / 5.999 | — | — | 2 / 1 |
| tiny | 0.178 / 0.167 | 0.271 / 0.263 | 1.004 / 1.009 | — | — | — / — |
| wide | 2.19 / 1.96 | 2.8 / 2.568 | — | — | — | 1 / 1 |
| dynamic | 0.343 / 0.328 | 0.617 / 0.539 | 1.372 / 0.92 | 10.938 / 5.429 | — | — / 1 |
| short | 0.62 / 0.613 | 1.139 / 1.118 | 3.792 / 3.534 | 5.294 / 5.034 | 20.178 / 20.251 | 7 / 7 |

## Startup and regression checks

On the [51-pair direct timer](native-runtime-phase-5/engineering/latency.json)
after warmup, startup increased from 17.04 to 20.02 ms and CLI check
from 18.71 to 22.27 ms. Both include process launch. Neither isolates lexing,
bytecode compilation, initialization or native compilation. The extended
campaign also flagged startup. Do not infer a source compilation speedup.

Run the two follow-up drivers with the same driver binary and fixture
hashes. Each discards round zero for analysis. Medians below are milliseconds.
The VM invoice and compact measurements use a median of the remaining 31
inner kernel timings per process, then the process median. Other columns
measure external wall time through the driver.

| Follow-up | Pairs | IV | V | IV copy | V copy |
|---|---:|---:|---:|---:|---:|
| Version only | 31 | 29.794 | 35.344 | 29.755 | 29.869 |
| Explicit VM startup | 31 | 29.976 | 34.525 | 29.594 | 30.261 |
| Default startup | 41 | 27.827 | 30.526 | 34.221 | 32.792 |
| CLI check | 41 | 27.352 | 31.097 | 33.288 | 35.465 |
| VM invoice | 41 | 0.447 | 0.482 | 0.514 | 0.552 |
| Compact grouped array | 31 | 0.0345 | 0.0410 | 0.0345 | 0.0328 |

The original launch penalty appeared even for version output. It changed
substantially when running identical bytes copied to new files. Likewise,
compact inputs below the packing threshold lost in the original trial but
did not consistently lose on copies. File identity, system load and order
are possible confounders. No single cause was established. Keep the adverse
observations. VM invoice time increased about 7–8% on both follow-ups.
The kernel uses split-field projection, outside the new counter path.
The paired signal for the original VM case was adverse, its broad interval
included one, and hosted systems did not agree. Profile text projection
and decimal conversion separately before changing either. There is no
claim of universally faster startup, default VM or application execution.

## Original lab and held-out corpus

[Kernel samples](native-runtime-phase-5/engineering/samples.json) ·
[Summary](native-runtime-phase-5/engineering/summary.json) ·
[Input families](native-runtime-phase-5/engineering/held-out.json).
IV and V are the matched engineering builds. “Default” here means the
opt-in automatic build. The original dynamic C case traverses a Jansson
JSON array and checks integer values. The portable scatter case uses
contiguous C indices. These are different baselines even at equal size.
The wide bucket speedup does not cover a first call or a changing input.

### Fixed kernels

| Workload | IV auto | IV VM | V VM | IV JIT | V JIT | V auto | C | Speedup | Default/C | IV first | V first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| arithmetic | 6.38 | 167.066 | 156.045 | 7.975 | 7.563 | 6.416 | 6.45 | 0.99 | 0.99 | 7.957 | 7.959 |
| arrays | 0.195 | 50.463 | 51.303 | 0.206 | 0.129 | 0.122 | 0.081 | 1.6 | 1.5 | 0.853 | 0.667 |
| calls | 0.273 | 39.532 | 39.576 | 0.342 | 0.378 | 0.274 | 0.26 | 1 | 1.06 | 0.864 | 0.743 |
| dictionaries | 0.276 | 59.181 | 59.469 | 0.288 | 0.13 | 0.123 | 0.775 | 2.24 | 0.16 | 0.95 | 0.62 |
| json | 0.436 | 100.227 | 93.691 | 0.448 | 0.446 | 0.425 | 10.753 | 1.02 | 0.04 | 0.855 | 0.81 |
| log_report | 0.263 | 130.578 | 123.202 | 0.276 | 0.191 | 0.186 | 1.16 | 1.42 | 0.16 | 0.999 | 0.836 |
| recursion | 0.79 | 262.798 | 254.332 | 0.824 | 0.837 | 0.437 | 0.304 | 1.81 | 1.44 | 15.756 | 3.472 |
| strings | 0.184 | 69.549 | 73.33 | 0.196 | 0.188 | 0.19 | 0.838 | 0.97 | 0.23 | 0.761 | 0.751 |

### Dynamic inputs, compact (1024 rows, 31 labels)

| Workload | IV auto | IV VM | V VM | IV JIT | V JIT | V auto | C | Speedup | Default/C | IV first | V first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| bucket_array | 0.032 | 0.058 | 0.063 | 0.041 | 0.042 | 0.042 | 0.015 | 0.76 | 2.88 | 0.082 | 0.072 |
| dynamic_logs | 0.114 | 0.12 | 0.117 | 0.115 | 0.115 | 0.118 | 0.101 | 0.96 | 1.17 | 0.128 | 0.173 |
| json_decode | 0.354 | 0.356 | 0.356 | 0.354 | 0.356 | 0.354 | 5.408 | 1 | 0.07 | 0.385 | 0.392 |
| keyed_counts | 0.08 | 0.099 | 0.116 | 0.089 | 0.086 | 0.081 | 0.091 | 1 | 0.89 | 0.128 | 0.108 |
| nested_calls | 0.103 | 9.864 | 9.676 | 0.12 | 0.118 | 0.104 | 0.081 | 0.99 | 1.29 | 2.136 | 1.844 |
| utf8_scan | 0.053 | 0.083 | 0.077 | 0.075 | 0.054 | 0.052 | 0.051 | 1.01 | 1.03 | 0.089 | 0.097 |

### Dynamic inputs, sparse (4093 rows, 2017 labels)

| Workload | IV auto | IV VM | V VM | IV JIT | V JIT | V auto | C | Speedup | Default/C | IV first | V first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| bucket_array | 0.086 | 0.12 | 0.046 | 0.082 | 0.026 | 0.03 | 0.066 | 2.92 | 0.45 | 0.119 | 0.119 |
| dynamic_logs | 0.339 | 0.34 | 0.357 | 0.312 | 0.328 | 0.335 | 0.376 | 1.01 | 0.89 | 0.351 | 0.379 |
| json_decode | 1.06 | 1.069 | 1.061 | 1.05 | 1.066 | 1.151 | 20.263 | 0.92 | 0.06 | 1.075 | 1.144 |
| keyed_counts | 0.365 | 0.437 | 0.406 | 0.334 | 0.312 | 0.335 | 1.235 | 1.09 | 0.27 | 0.429 | 0.419 |
| nested_calls | 0.278 | 30.77 | 31.086 | 0.339 | 0.364 | 0.301 | 0.265 | 0.92 | 1.14 | 1.78 | 1.815 |
| utf8_scan | 0.139 | 0.186 | 0.186 | 0.159 | 0.112 | 0.121 | 0.185 | 1.15 | 0.65 | 0.185 | 0.187 |

### Dynamic inputs, wide (8192 rows, 257 labels)

| Workload | IV auto | IV VM | V VM | IV JIT | V JIT | V auto | C | Speedup | Default/C | IV first | V first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| bucket_array | 0.205 | 0.267 | 0.049 | 0.216 | 0.044 | 0.046 | 0.12 | 4.44 | 0.38 | 0.281 | 0.26 |
| dynamic_logs | 0.818 | 0.829 | 0.834 | 0.828 | 0.83 | 0.837 | 0.831 | 0.98 | 1.01 | 0.871 | 0.829 |
| json_decode | 2.661 | 2.681 | 2.763 | 2.73 | 2.685 | 2.727 | 48.96 | 0.98 | 0.06 | 2.711 | 2.656 |
| keyed_counts | 0.591 | 0.611 | 0.591 | 0.635 | 0.587 | 0.611 | 0.718 | 0.97 | 0.85 | 0.652 | 0.584 |
| nested_calls | 0.688 | 78.158 | 78.862 | 0.844 | 0.817 | 0.698 | 0.645 | 0.99 | 1.08 | 2.627 | 2.384 |
| utf8_scan | 0.368 | 0.447 | 0.325 | 0.417 | 0.352 | 0.409 | 0.426 | 0.9 | 0.96 | 0.443 | 0.386 |

## Reproduction and scope

Use the [Phase V lab](../../benchmarks/cross-language/native-runtime/phase5/README.md)
with clean source revisions at 707c1d14 and a3034318, matching features,
and the same Rust and C toolchains. Select extended for the local repeat,
full for hosted release builds, and smoke for interpreter coverage. Both
revisions must run the same driver sources. For engineering builds export
the following before building either runtime. Run these commands from the
candidate checkout after assigning both binary paths and the lab output
directory. The original lab also requires Go, Rust and Jansson.

```bash
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_PROFILE_RELEASE_STRIP=none
export KUJO_BENCH_PROFILE='release native-default, no LTO, 16 CGU, unstripped'
suite=benchmarks/cross-language/native-runtime
before=707c1d14d2ad07ca667ebb44e56426ad22d19f5b
after=a3034318f6d93eb2fc0c6d33d7d4296a4b18af38
mkdir -p "$out/broad/held" "$out/curve"
"$base" run --vm --scheduler-no-timeout "$suite/run.kujo" "$base" "$before" "$candidate" "$after" "$out/broad" full 7 5 phase5
"$base" run --vm "$suite/compare.kujo" "$out/broad/samples.json" "$out/broad/summary.json"
"$base" run --vm "$suite/compare.kujo" "$out/broad/samples.json" test
"$base" run --vm --scheduler-no-timeout "$suite/features.kujo" "$candidate" "$out/broad" phase3
"$base" run --vm "$suite/coverage.kujo" "$out/broad/features.json"
"$base" run --scheduler-no-timeout "$suite/held-out/run.kujo" "$base" "$before" "$candidate" "$after" "$out/broad/held" 7 5 phase5
"$base" run --vm --scheduler-no-timeout "$suite/phase4/run.kujo" "$base" "$before" "$candidate" "$after" "$out/curve" 7
"$base" run --vm --scheduler-no-timeout "$suite/latency.kujo" "$out/broad/latency" "$base" "$candidate" "$out/broad/latency.json"
rustc --edition 2021 -O "$suite/replay.rs" -o "$out/replay"
"$out/replay" "$base" "$candidate" > "$out/replay.json"
# expanded is the portable campaign directory from the Phase V lab.
"$base" run --vm --scheduler-no-timeout "$suite/phase5/recheck.kujo" "$base" "$candidate" "$expanded/invoice.json" > "$out/recheck.json"
"$base" run --vm --scheduler-no-timeout "$suite/phase5/control.kujo" "$base" "$candidate" "$out/broad/held/compact.json" > "$out/control.json"
DEBUG_JIT=1 DEBUG_JIT_IR=asm "$candidate" run --scheduler-no-timeout "$suite/kernels.kujo" 3 1000000 25 17 40000
```

The copy controls repeat the last two drivers with fresh copies of the
same binary pair. Raw [controls](native-runtime-phase-5/engineering/control.json),
[copied controls](native-runtime-phase-5/engineering/copies.json),
[invoices](native-runtime-phase-5/engineering/recheck.json) and
[copied invoices](native-runtime-phase-5/engineering/invoice-copies.json)
record the hashes. Use the evidence revision for the follow-up scripts,
which were added after measuring the runtime. No tested profile emits
a standalone AOT executable. A future object backend would need relocatable
symbols, target-specific linkage, a versioned runtime ABI, compatible
module and bytecode fallback, and security and packaging tests. Current
workers rely on module-owned executable memory and process-local addresses.

## Production interpretation and next decision

The [release-profile matrix](native-runtime-phase-5/platforms.md) covers
seven checksum-verified processes per mode on each target. The two-argument
tree moved from an expensive general path to eligible private recursion,
a 647–1,248× warm speedup for that workload only. Its final runtime was
0.76–1.28× C. Fibonacci was 0.70–1.45× C. The macOS ARM64 Fibonacci median
was worse than its Phase IV control (0.89× speedup, mixed signal), even
though the absolute C ratio met the 1.5 threshold. Lucas still reached
2.34× C on Linux ARM64. Fixed eight-slot updates improved 1.42–1.70×
across the five hosts. The 1.5× C target was missed on Linux ARM64 at
1.68×. Strided updates took 1.84–2.16× C. Repeated portable scatter
improved 1.58–3.52× but took 1.25–1.57× C, missing the 1.2 goal.
Arithmetic met 1.1× on all five. The longer calls missed that goal on
Linux ARM64. Short calls remained 2.33–4.75× C.

The hosted Intel Mac also flagged process startup (13.249 → 14.870 ms)
and CLI check (14.281 → 15.790 ms). These support treating the local
launch finding as open. The paired launch interval remained below one.
No other production host flagged startup. The 15% peak objective held for
the measured Linux cases but failed on both Macs and Windows. Improvements
in recursive compilation do not eliminate compiler startup and resident
code costs. A single backend replacement is not supported by these data.

See [verification and readiness](native-runtime-phase-5/readiness.md).
