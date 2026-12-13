# Repository search and ignore-rule profiling

## Profile and change

The benchmark compares `f89d9ad8d62babfa73e54cd1604da734eb38e84c` with `1e87a50dcdc5ee1f6dfcabc051b7464a653a716f` from
`kujolang/kujo`. Both entry points use the same search engine.

Three symbolized Intel macOS profiles sampled repeated CLI invocations on
the real `src` tree with `/usr/bin/sample`. Each window used a 1 ms
sampling interval for three seconds. Standard output went to the null
device to isolate enumeration, filtering, and formatting. The table
shows inclusive samples summed across call-graph branches. The two
parallel workloads include worker thread frames.

| Real repository workload | Eager DFA builder samples before | Eager DFA builder samples after |
| --- | ---: | ---: |
| Enumerate `src` with `--files` | 865 | 16 |
| List filenames matching `fn ` | 616 | 7 |
| Print records matching `fn ` | 530 | 9 |

On the serial enumeration profile, eager DFA construction accounted for
865 of 2,270 main-thread samples. The ignore walker compiled one regex
per extension-gated glob even though most candidate paths could never
reach those regexes. The pinned globset patch disables eager DFA
construction for that strategy and keeps the lazy engine, parser,
matcher order and diagnostic limits. The isolated before/after probes
returned equal outputs. For `--files src`, the median went from 18.86 to
15.26 ms. With `--no-ignore`, the record search moved from 16.04 to
15.89 ms, isolating the gain to ignore work.

Eliminating eager DFA support for all regexes produced similar results
in an isolated experiment. The production change scopes the engine
setting to extension-gated ignore globs. A separate serial-feed worker
prototype improved some repo medians on Intel macOS and raised the dense
four-thread median. The profiles still show timed idle waits in the
parallel walker.
The [worker wakeup follow-up](worker-wake.md) measures the switch to work-triggered wakeups.

[Profile counts and local samples](evidence/repository-profile-intel-macos.json) · [Vendored dependency provenance](../../vendor/globset-0.4.22/README.kujo.md)

## Same-runner benchmarks

Times are wall-clock medians in milliseconds.

The Linux runner exposed 4 logical CPUs on an
INTEL(R) XEON(R) PLATINUM 8573C. It pinned ripgrep 16.0.0 and the Blood bgrep
0.1.7 release archive. GNU grep 3.7 ran recursively where it could
reproduce the workload. The harness validated output, diagnostics, and
status, then ran two warmups and 11 interleaved warm trials with regular
file stdout. Blood matched the reference on 26 of 26
workloads. GNU grep skips sparse count because it emits zero-count files.

| Workload | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 2.57 | 2.57 | 1.46 | 1.43 | 1.99 | 1.03 | 0.67 |
| large-literal | 5.54 | 5.66 | 4.27 | 4.21 | 4.48 | 3.28 | 6.09 |
| large-no-match | 5.51 | 5.44 | 4.21 | 4.11 | 4.55 | 3.76 | 8.81 |
| large-literals | 5.68 | 5.72 | 4.40 | 4.15 | 6.24 | 4.10 | 9.19 |
| large-regex | 5.89 | 5.78 | 4.50 | 4.48 | 4.65 | 4.03 | 2.81 |
| common-count-lines | 11.40 | 11.47 | 10.11 | 10.13 | 17.88 | 10.24 | 11.02 |
| common-output | 93.30 | 93.97 | 92.42 | 92.26 | 99.91 | 86.22 | 93.06 |
| common-prefixed-output | 186.31 | 185.95 | 184.04 | 185.67 | 203.72 | 171.87 | 200.15 |
| standard-input | 5.63 | 5.56 | 4.28 | 4.31 | 5.09 | 3.92 | 6.18 |
| tree-one-thread | 3.79 | 3.80 | 2.61 | 2.62 | 3.87 | 2.01 | 1.69 |
| tree-four-threads | 4.59 | 4.50 | 3.38 | 3.72 | 5.36 | 2.20 | — |
| tree-sparse-one-thread | 6.90 | 6.86 | 5.73 | 5.64 | 6.39 | 4.80 | 4.54 |
| tree-sparse-four-threads | 6.52 | 6.78 | 5.53 | 5.20 | 5.99 | 3.53 | — |
| tree-sparse-line-count | 6.81 | 6.61 | 6.35 | 5.33 | 6.79 | 3.55 | — |
| tree-sparse-file-list | 3.15 | 3.16 | 2.09 | 2.08 | 3.82 | 2.10 | — |
| tree-dense-one-thread | 82.93 | 83.21 | 80.40 | 81.64 | 88.59 | 76.57 | 89.18 |
| tree-dense-four-threads | 80.55 | 79.30 | 79.74 | 79.11 | 79.41 | 76.86 | — |
| repo-fn-output | 11.82 | 9.66 | 10.23 | 9.25 | 11.18 | 4.69 | 15.21 |
| repo-fn-file-list | 9.65 | 7.46 | 8.38 | 6.17 | 9.30 | 2.54 | 2.39 |
| repo-fn-line-count | 9.90 | 7.76 | 8.65 | 7.18 | 9.69 | 3.15 | — |
| kujo-source-tree | 8.57 | 6.39 | 7.43 | 5.25 | 8.10 | 3.10 | — |
| tree-compressed-gzip | 5.30 | 5.38 | 4.09 | 4.17 | 15.33 | 3.59 | — |
| tree-compressed-zstd | 4.82 | 4.63 | 3.52 | 3.54 | 20.37 | 2.29 | — |
| fixed-pattern-file-1000 | 4.14 | 4.10 | 2.92 | 2.87 | 7.23 | 4.38 | 1.58 |
| fixed-pattern-file-10000 | 14.44 | 14.60 | 13.23 | 13.18 | 21.35 | 12.49 | 8.64 |
| source-tree-file-list | 3.93 | 3.97 | 2.81 | 2.80 | 3.40 | 2.72 | 2.64 |

Selected changes in wall-clock medians

- `repo-fn-output` went from 10.23 ms to 9.25 ms for Kujo `rg`.
- `repo-fn-line-count` went from 8.65 ms to 7.18 ms for Kujo `rg`.
- `repo-fn-file-list` went from 8.38 ms to 6.17 ms for Kujo `rg`.
- `tree-sparse-file-list` went from 2.09 ms to 2.08 ms for Kujo `rg`.
- `source-tree-file-list` went from 2.81 ms to 2.80 ms for Kujo `rg`.
- `kujo-source-tree` went from 7.43 ms to 5.25 ms for Kujo `rg`.

Kujo `rg` recorded lower medians than ripgrep on 26/26,
GNU rgrep on 9/17, and Blood bgrep on 3/26.
The built-in recorded lower medians on 18/26,
7/17, and 1/26 respectively.

On the working repository, Kujo `rg` reduced the matching-filename
median by 26.3%, the match-output median by 9.6%, and the matching-line
count by 17.0%. The single-thread Rust `TODO` count was 29.2% quicker.
Blood still posted 2.54 ms for matching filenames and 4.69 ms for
match output. The sparse `--files` median stayed close to the baseline.

The source checkout and native binary builds resolve the patched
globset crate through the lockfile. Cargo registry packaging has a
separate release gate.

| Peak RSS (MiB) | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| common-count-lines | 10.38 | 10.25 | 5.12 | 5.12 | 22.62 | 4.75 |
| repo-fn-output | 12.25 | 12.12 | 7.00 | 6.75 | 7.88 | 6.00 |
| repo-fn-line-count | 12.00 | 11.88 | 6.62 | 6.62 | 7.88 | 5.88 |
| tree-sparse-line-count | 9.88 | 9.75 | 4.88 | 4.75 | 6.38 | 4.75 |
| tree-dense-four-threads | 19.88 | 19.70 | 15.11 | 15.00 | 14.25 | 5.62 |

## Verification

The hosted matrix passed 1,060 differential checks across Linux x64 and
ARM64, macOS x64 and ARM64, and Windows x64, with five capability skips
and zero failures. The local Intel macOS
differential run passed 212 cases with one capability skip. The patched
globset suite passed 351 tests and five doctests with eager DFA support
available to the dependency graph. The reviewer verified archive
provenance, Cargo resolution and malformed ignore diagnostics.
ShipCheck passed 12 checks with four warnings.
[CI run](https://github.com/kujolang/kujo/actions/runs/49062568627)

Run `python3 scripts/native_search_verify.py benchmark` with the release
builds and exact arguments recorded in the raw evidence to reproduce the
comparison.
[Raw Linux evidence](evidence/repository-ignore-profile-linux.json) · [CI artifact](https://github.com/kujolang/kujo/actions/runs/49062568627/artifacts/16655223315) · [Previous comparison](dense-count-repository.md)
