# Native runtime lab

This extends the existing [runtime matrix](../kujo-go-runtime/README.md) with
paired Kujo binaries, inside-process timers and a C reference. It is for
internal regressions. Follow the [publication policy](../../../docs/BENCHMARK_PUBLICATION_POLICY.md)
before making public claims.

For matched Phase IV and V trial builds, pass `phase5` as the final argument
to both runtime and held-out drivers. This selects the same modes as
`phase4` with the main comparison labeled `default_vs_phase4`. The
[portable Phase V driver](phase5/README.md) adds paired tree recursion,
strided indexing, longer reductions and live memory checkpoints.

## Reproduce

Use a quiet Linux or macOS host with Git, Kujo, Clang, Rust, Go and
`lscpu` (Linux) or `sysctl` (macOS). Build two locked release CLIs with the
same flags and feature selection. Preserve the baseline binary **before**
rebuilding. Run at the repository root with paths to the binaries and their
corresponding revisions. The harness records the supplied labels, executable
hashes and versions, benchmark hashes, harness revision, host, compiler
versions, native build commands and selected profile environment variables.
Supply `KUJO_BENCH_PROFILE` to describe extra build settings. Do not include
credentials or private environment data.

```sh
suite=benchmarks/cross-language/native-runtime
out=$(mktemp -d target/native-run.XXXXXX)
kujo run "$suite/run.kujo" --scheduler-no-timeout \
    "$BASE_BIN" "$BASE_REV" "$FINAL_BIN" "$FINAL_REV" "$out" quick 3 3
kujo run "$suite/compare.kujo" "$out/samples.json" "$out/summary.json"
kujo run "$suite/compare.kujo" "$out/samples.json" test
kujo run "$suite/features.kujo" --scheduler-no-timeout "$FINAL_BIN" "$out"
```

Append `auto` to the runner and feature commands when the **candidate**
supports `--auto-jit`. The baseline never receives this flag. The runtime
campaign requires JIT support on both binaries. Use `quick 1 1` as a smoke
check or `full 5 5` for a longer comparison. Both counts accept 1–20.
Every invocation needs an empty scratch directory. Keep raw results outside
version control. Commands assume trusted executables and fixtures.

## What the numbers mean

Each round launches fresh processes for both VMs, both explicit JITs, the
candidate interpreter, Clang `-O3`, Rust `-O`, Go and optionally candidate
automatic tiering. Order rotates and reverses. Inside each process the first
pass is reported separately. Subsequent passes are warm samples. Native
compilation during a first call counts toward that call. Earlier kernels can
initialize shared state, so this is per-kernel first use in a fixed sequence.
The timed region includes function invocation and kernel-local initialization.
It excludes command startup, printing and validation. Native compilers can
inline small functions. The calls case measures optimized execution of the
source algorithm, not a fixed number of physical calls.

| Input | Quick | Full |
| --- | ---: | ---: |
| Arithmetic steps | 40,000 | 1,000,000 |
| Recursive Fibonacci depth | 19 | 25 |
| Seed | 17 | 17 |
| Operations in each other kernel | 4,000 | 40,000 |

All four languages execute the same recurrence, recursion, two-argument
helper, eight-element array mutation, four-key dictionary update, ASCII
substring scan, compact JSON integer-triple encoding and HTTP access-log
aggregation. Each kernel emits a checked result or accumulated checksum.
These are bounded synthetic workloads. C uses a tiny open-addressing table,
and the log parser can borrow path spans. JSON is a fixed-schema encoding
task. C, Rust and Go format integers directly while Kujo calls its generic
serializer. Avoid generalizing these ratios to other JSON formats, dictionary
sizes, applications or languages. Use the [LangArena inputs](../../langarena/)
and existing SSG benchmarks for larger applications.

The runner validates every line against fixed expectations and rejects
nonpositive timings, incomplete output, unsuccessful commands and binaries or
sources that change mid-run. The comparator revalidates profile, input,
system, round, sample count, order and checksum information. It reports
minimum, maximum, median, nearest-rank p90, mean and population variance for
first calls, warm samples and warm per-process medians. Speedup is baseline
median divided by candidate median over paired process medians. JIT/C is
candidate JIT divided by Clang. Classification requires at least three
processes, a median change beyond 5% and a matching change beyond 5% in at
least 80% of pairs. Otherwise the result is mixed/noisy or insufficient.
This is a screening heuristic. Never gate shared CI on timing. The comparator
`test` mode checks classifications and rejects deliberately corrupted report
copies including missing samples, altered inputs, duplicate modes and bad
checksums.

Startup (a trivial script with verified output) and bytecode check latency
use a small Rust helper that times direct child process execution. This
avoids the outer process runner's polling interval. Recorded wrapper wall
times and native build durations include polling and orchestration overhead.
Builds may use existing compiler caches. Bytecode checking and native linking
produce different outputs and their timings are not interchangeable.

Separate untimed diagnostic launches store phase counters and peak process
RSS for each VM and JIT. RSS is a single high-water observation per mode.
The feature matrix runs isolated, checksum-checked programs across runtimes
and saves their source, diagnostics and measurements in the scratch directory.
A native entry counter establishes activity somewhere in a fixture. It does
not prove that every instruction executed natively. The interpreter is a
correctness control and has no VM counter snapshot. A failed fixture or
nonzero child exit makes the matrix fail after writing its evidence.

## Application and compiler probes

The replay probe launches the actual enterprise showcase in strict local
replay mode. Each process must match the entire baseline output, including
redaction and stream counts. Round zero warms file caches. Take the median of
rounds 1–15 per binary and mode. This includes setup, local I/O and process
shutdown. There is no equivalent C application in this comparison.

```sh
rustc --edition 2021 -O "$suite/replay.rs" -o "$out/replay"
"$out/replay" "$BASE_BIN" "$FINAL_BIN" > "$out/replay.json"
kujo run "$suite/literals.kujo" > "$out/pool.kujo"
"$BASE_BIN" run --measurements "$out/base-pool.json" "$out/pool.kujo"
"$FINAL_BIN" run --measurements "$out/final-pool.json" "$out/pool.kujo"
```

The pool probe must print 12000. Compare `counters.bytecode_compile_wall_ns`
separately from parsing and VM setup. Use fresh paths for repeated pairs.

Run `kujo run "$suite/coverage.kujo" "$out/features.json"` after the feature
matrix. The CI smoke check requires native entries for ten representative
fixtures, direct recursion without a boundary per descendant, and no native
entries under explicit VM execution. A positive entry count only proves that
some function in the fixture ran natively. It does not prove that all its
operations ran natively.

When the campaign flags launch latency, repeat just the two process probes.
Reuse the compiled latency helper from the same output directory. Exclude round
zero and compare per-binary medians over the next 51 alternating pairs.

```sh
kujo run "$suite/latency.kujo" --scheduler-no-timeout "$out/latency" \
    "$BASE_BIN" "$FINAL_BIN" "$out/latency.json"
```

## Held-out data and general JSON decoding

Run the independent [held-out campaign](held-out/README.md) for variable-size
arrays, dictionaries, nested calls, UTF-8 scanning, dynamic logs and complete
JSON parsing against Clang and Jansson. Its input profiles, timing regions and
checksums differ from those of the original eight kernels.
