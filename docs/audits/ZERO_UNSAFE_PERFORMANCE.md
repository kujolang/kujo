# Performance checks

The [integrated comparison](ZERO_UNSAFE_V111_VERIFICATION.md) found speed
regressions. The earlier diagnostics below predate those runs. The checklist
also covers broader profiling for follow-up after correctness fixes.

## Partial observations

The [baseline](ZERO_UNSAFE_BASELINE.md) defines the build and hardware.
Each duration below includes starting a fresh diagnostic process. The same
Kujo library was linked on both sides of the allocation harness change.
These samples measure the change in instrumentation and its workload
together. They cannot establish an improvement in Kujo execution.

| Diagnostic | Paired samples | Baseline median (ms) | Candidate median (ms) |
| --- | ---: | ---: | ---: |
| Checker fixtures | 20 | 65.32 | 66.29 |
| Bytecode allocation profile | 20 | 608.92 | 655.84 |
| Bytecode repeat | 12 | 641.10 | 641.36 |
| JSON allocation profile | 20 | 155.58 | 159.66 |
| Native call transfer | 20 | 70.49 | 71.62 |
| Hash table memory | 20 | 193.90 | 191.59 |
| Empty code owner | 20 | 29.62 | 28.72 |
| VM live storage, ten cycles | 20 | 37.11 | 40.12 |
| Capture key layout | 6 | 200.48 | 205.44 |

The VM live storage sample needs a repeat. The first bytecode result was
7.7% slower and the repeat was within 0.1% on wall time, with a 4.5% increase
in median child CPU time. Both bytecode and JSON diagnostics returned the
same printed allocation measurements. The CLI subprocess test in the native
call suite was excluded from the isolated timing harness.

The initial Unix spawn/wait check was 14% slower. A balanced 64-pair follow-up
measured a median paired delta of 0.00%. Repeat on a quiet machine with the
final signal handlers and integrated CLI. Windows requires a native runner.

## Resume on a quiet machine

1. Build independent worktrees at `8cf4158f` and the candidate commit using
   identical release flags from the baseline. Preserve both binaries and
   lockfiles. Capture host, toolchain, flags, executable sizes and commit IDs.
2. From the candidate root, run both absolute `kujo-run` paths on each input
   in [the fixture directory](evidence/zero-unsafe). Run with and without
   `--jit`. Each fixture warms up, checks its answer and prints elapsed
   nanoseconds. Record whole-process wall time separately for startup.
3. Compile [codec.rs](evidence/zero-unsafe/codec.rs) against the exact
   `image` rlib from each build. Use `rustc -O --edition=2021 -L
   dependency="$deps" --extern image="$image_rlib" "$fixture" -o "$probe"`.
   Set `RAYON_NUM_THREADS=4` for both. The columns are format, ten encodes in
   microseconds, ten decodes in microseconds and encoded byte count.
   Recheck the EXR, PNG and JPEG round trips before comparing.
4. Run the [allocation probes](../../benchmarks/langarena/probes/ALLOCATION_COUNTERS.md)
   for VM retention, argument transfer, indexed reads, captured append, sorting,
   phase isolation and imports. Check requested bytes, counts and checksums.
   Do not infer application timings from the instrumented allocator.
5. Compare the Criterion suite, startup, native search, filesystem, process
   lifecycle, signal delivery, HTTP shutdown and peak memory under matched
   inputs. Verify CLI output and exit codes first.
6. Alternate baseline-first and candidate-first pairs. Discard two warmup
   pairs, then retain at least 20 raw pairs per workload. Report medians,
   paired differences, variation and outliers. Investigate repeatable slowdowns
   over 3%. Leave repeatable slowdowns over 5% open for correction or review.

Include integer-key dictionary reads through `jit_local_slot_dict_get`.
The VM frame path clones a value before consulting the cache to end the
frame borrow. Compare this with the earlier direct read under matched load.
