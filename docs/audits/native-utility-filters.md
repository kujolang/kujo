# Native utility filters | 2027-01-01

## Repository and baseline

Kujo (`kujolang/kujo`) on `codex/runtime-foundations-tiny`.
Starting SHA `889e1a00ba21ef324e392bf5c8aec582c2372393`.
Ending code SHA `da5ea1cbe9b0ac0a92b57c1c0454157486849018`.

This pass follows the [streaming review](native-utility-streaming.md).
It covers xargs tokenization, batching and dispatch, cut field selection,
tr sets and translation, and verbose hexdump output. It follows the CLI
parser and permission checks into the Rust handlers, tests and workflow.
The language engines, providers, standalone Tiny Builds compiler and
release packaging were outside the change scope.

The starting tree was clean. Formatting, the isolated release unit test
and six new output probes passed before edits. The previous full matrix
had passed on the same code before its report commit. Baseline probes
showed substantial cost for small argv batches and formatted output.
No failing baseline tests were used to justify a timing claim.

## Findings and changes

All findings have high confidence from the code paths and behavioral
checks. Timing evidence below applies only to the indicated workloads.
Implementation paths are under `src/tiny/`. Regression tests are in
`tests/tiny_cli.rs`.

| ID | Priority | Area | Finding | Evidence | Action | Status |
|---|---|---|---|---|---|---|
| 1 | P1 | xargs | Each token allocated a string, then batches cloned strings and joined output | 180000 arguments in 60000 batches | In execute.rs borrow delimited slices, compact quotes and escapes in place, reuse argv and own only substituted values. Stream built-in echo. Test empty items, quotes, line boundaries, replacement and malformed input before dispatch | Fixed |
| 2 | P1 | cut | Selecting the first fields still visited every later field | 257 fields per row, first two requested | In fields.rs stop after the final requested field for bounded positive selections. Test empty fields, complement and undelimited rows | Fixed |
| 3 | P1 | tr | Plain translation tested deletion and squeezing per byte. Complement repeatedly scanned the first set | 9 MiB translation and inspection of 256 membership searches | Use direct byte translation and fixed membership tables in fields.rs. Borrow the first set when no second set exists. Test binary, complement and cross-block squeeze modes | Fixed |
| 4 | P0 | tr | Class expansions could cross the set cap and a repeated closing bracket could cause an invalid slice | The class branch skipped the size check. Repetition parsing searched from the opening bracket | Check the class result and find the terminator after the operand in fields.rs. Test an 8 MiB set followed by a class and literal bracket repetition | Fixed |
| 5 | P1 | hexdump | Every displayed byte used multiple formatting and writer calls | 131072 fully rendered rows in each layout | In inspect.rs format a fixed row after the offset with a hexadecimal digit table. Check odd final words, binary bytes and canonical padding | Fixed |

## Performance and efficiency

The [paired benchmark](../../benchmarks/utility-comparison/filters.mjs)
alternates executable order every repetition. It verifies stdout byte
for byte, empty stderr and exit status every time. Each column gives
the median milliseconds and observed range of five runs after one warmup.
These local macOS release drivers share the real parser and handlers
but omit workflow discovery and the outer CLI wrapper. Wall time includes
launch, input transfer and output capture. Xargs uses built-in echo.

| Workload | Before | After | Speedup | Verified bytes |
|---|---:|---:|---:|---:|
| xargs -0 -n3 | 94.5 (93.6–97.4) | 22.2 (21.6–26.6) | 4.26× | 1320000 |
| xargs -L1, quoted words | 101.4 (100.4–106.3) | 28.6 (25.8–29.6) | 3.55× | 1320000 |
| cut -d, -f1,2 | 27.6 (25.5–29.6) | 13.2 (11.5–14.5) | 2.09× | 65536 |
| hexdump -Cv | 144.7 (125.1–186.2) | 49.2 (38.3–55.7) | 2.94× | 10354697 |
| hexdump -v | 59.6 (58.2–65.8) | 24.9 (24.1–54.5) | 2.39× | 6291464 |
| tr a-z A-Z | 42.4 (40.3–43.5) | 28.9 (27.7–50.4) | 1.47× | 9437184 |

Separate xargs -0 -n3 runs used the same input from a file with stdout
discarded. Three peak RSS readings were 13312000, 17473536 and 15994880
bytes before and 6795264 each after. Median peak RSS fell about 58%.
The driver changed from 2590368 to 2590000 bytes. Installed binary size,
build time and external child startup were not measured. Host load varied,
especially for tr. These are workload measurements, not general speed claims.

## Safety, compatibility and operating guidance

- Xargs retains the bounded input buffer for all borrowed arguments.
  It still validates every token before launching any child. UTF-8,
  capability, argument count, substitution and argv byte checks remain.
  Commands receive argv directly. Child limits, reap order, cancellation
  and status handling are unchanged. No shared mutable state was added.
- Tr now returns a usage error for classes expanding past 8 MiB. Reduce
  oversized sets to stay within the existing cap. Literal closing bracket
  repetitions such as `[]*3]` work. See the [reference](../utilities/RUNTIME_TOOLS.md)
  and changelog. No other CLI changes are intended. Public APIs, schemas,
  file formats, environment variables, configuration and Cargo inputs
  are unchanged. No new runtime dependency or release claim.
- The existing matrix runs the new correctness cases. Timing stays opt-in.
  Change fixtures and expected output together if the contract evolves.
  Retain the older workload measurements as historical evidence.
- The benchmark prints compact JSON records. Fixture bytes and temporary
  inputs stay out of handoffs and logs. Help links to the utility reference.
  No prompt, registration, retry, replay, schema or provider changes.
  No token measurements apply. Compatibility modes and historical
  benchmarks were retained.

## Cross-repository follow-ups and remaining work

No sibling changes required or confirmed outstanding P0–P3 issues in
these fixes. Other platforms and external command throughput would
require separate performance evidence. A wall-clock CI gate is unwarranted.

## Verification receipt

The following local checks passed. The prior release driver was reused
because only the prior audit changed after its build. The isolated driver
build uses `cargo build --offline --release -q`. The temporary scripts
and binaries are outside tracked source.

```sh
cargo fmt --check
git diff --check 889e1a00..HEAD
bash target/hardening/run.sh args3
bash target/hardening/run.sh fields3
bash target/hardening/run.sh batch3
(cd target/hardening && cargo test --offline --release -q)
(cd target/hardening && node argscheck.cjs && node fieldcheck.cjs && node hexcheck.cjs)
node target/hardening/filters.mjs target/hardening/stream2
node target/hardening/filters.mjs target/hardening/stream2 target/hardening/batch3
cmp target/hardening/filters.mjs benchmarks/utility-comparison/filters.mjs
node benchmarks/utility-comparison/throughput.mjs target/hardening/batch3
```

The differential probes matched 104 xargs cases, nine cut/tr cases and
96 hexdump cases. The 16 prior workloads also passed. For RSS, from
the driver directory, each command ran three times for the comparison.

```sh
/usr/bin/time -l ./stream2 xargs -0 -n3 <args-input >/dev/null
/usr/bin/time -l ./batch3 xargs -0 -n3 <args-input >/dev/null
```

Both the [starting matrix](https://github.com/kujolang/kujo/actions/runs/53103351267)
and [ending code matrix](https://github.com/kujolang/kujo/actions/runs/53103996904)
passed all six jobs. The [artifact guard](https://github.com/kujolang/kujo/actions/runs/53103996891)
passed. Linux x64 and arm64, macOS Intel and arm64, and Windows x64
passed the targeted suite.

```sh
cargo test --locked --test runtime_foundations --test stdlib_reference_contract --test serious_scripting --test tiny_cli
```

On Linux x64 the following checks passed with the workflow's pinned
fixtures. VM and dual each passed all 150 runnable fixtures and skipped
11. The full suite reported 3628 passes excluding the targeted invocation.

```sh
cargo fmt --check
cargo check --locked
cargo run --locked -- test --runtime vm
cargo run --locked -- test --runtime dual
cargo test --locked --no-fail-fast
```

The standalone Tiny Builds job passed both commands.

```sh
bash benchmarks/tiny-builds/check-builds.sh
node benchmarks/tiny-builds/verify-results.mjs
```

The subsequent commit contains only this audit.
