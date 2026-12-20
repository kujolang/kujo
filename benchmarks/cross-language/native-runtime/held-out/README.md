# Held-out runtime comparison

Use this series as a generalization check alongside the original runtime lab.
Its generated records and kernels were separate from the fixed four-line
log fixture and the integer-triple serialization benchmark. Once used for
tuning, these fixtures cease to be independent validation data.

Run at the repository root on macOS or Linux. Both Kujo binaries need
`--jit` and `--auto-jit`. Install Clang, pkg-config and Jansson development
files on the test host. The reference builds with Clang `-O3` and the local
Jansson library. Neither dependency is required by the Kujo runtime. Use a
fresh, trusted scratch directory and matching Kujo build profiles.

```sh
suite=benchmarks/cross-language/native-runtime/held-out
out=$(mktemp -d target/held-out.XXXXXX)
"$BASE_BIN" run "$suite/run.kujo" --scheduler-no-timeout \
  "$BASE_BIN" "$BASE_REV" "$FINAL_BIN" "$FINAL_REV" "$out" 3 3
```

The last two arguments are independent process rounds and warm passes per
process, each from 1 through 20. Use `1 1` only to smoke-test. Supply the
actual source revisions and set `KUJO_BENCH_PROFILE` to describe build flags.
Keep the generated files, reference executable and `held-out.json` together
outside version control. The report records commands, checksums, source and
binary hashes, compiler and library versions, per-pass times, first-call
medians, and minimum, median, nearest-rank p90 and maximum of the warm
process medians. VM, JIT and auto speedups divide the baseline median by the
candidate median. JIT/C divides the candidate JIT median by the C median.
Inspect the raw samples for variance. Do not gate CI on elapsed times.

| Corpus | Rows | Routes | Seed |
| --- | ---: | ---: | ---: |
| compact | 1,024 | 31 | 97 |
| wide | 8,192 | 257 | 271 |

The runner creates the same UTF-8 data file for all processes in a profile.
Its deterministic generator varies the route, HTTP method, status and byte
count. Each process loads the envelope before starting the timers. Native
reference and Kujo consume that shared file in the following ways.

- Nested calls chain two three-argument modular updates per iteration for
  six times the row count. Native compilers may inline the helper.
- Bucket arrays count non-sequential numeric keys. Keyed counts update a
  dictionary of route names. The C reference uses Jansson's hash table.
- UTF-8 scanning sums byte lengths of records containing a multi-byte token.
- Dynamic log processing extracts path, status and bytes from each line.
  Kujo uses split and integer conversion. C borrows path spans and uses strtol.
- JSON decoding parses a complete array of objects from the original JSON
  text in every pass, visits each row and releases the tree. C uses Jansson's
  general-purpose decoder and Kujo uses parse_json. Both compute the same
  aggregate as the separate log path. This measures decoding and traversal,
  including object creation and cleanup, not isolated parser throughput.

Baseline and candidate VM, explicit JIT, automatic tiering, candidate
interpreter and C run sequentially in rotated and reversed order. The first
pass in each process is excluded from warm statistics. Runtime mode identifies
the requested policy and does not prove that a particular operation compiled.
Every pass must return the prescribed ordered checksums and positive times.
A mismatch, failed child, modified binary, changed source or changed input
invalidates the campaign. Treat these as internal regression measurements
under the [benchmark publication policy](../../../../docs/BENCHMARK_PUBLICATION_POLICY.md).
