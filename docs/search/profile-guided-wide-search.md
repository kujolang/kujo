# Profile-guided search with wide count reads

[CI run 49422104784](https://github.com/kujolang/kujo/actions/runs/49422104784) built
both versions from `7f715af6970282f481f8901157028759c2ec4d4d` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). The ordinary build and
profile-guided build used Rust 1.96.0 and the same features. Training used
documents, generated logs, compressed data and NUL records separate
from the benchmark workloads. The toolchain's `llvm-profdata` merged the
instrumentation data before rebuilding. The ordinary distribution uses
the regular release build.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Same-commit scalar Kujo rg | 14/26 | 23/26 | 8/17 |
| PGO Kujo rg | 15/26 | 23/26 | 8/17 |
| Same-commit scalar kujo grep | 4/26 | 19/26 | 7/17 |
| PGO kujo grep | 6/26 | 19/26 | 7/17 |

The profile-guided candidate passed 234 pinned
ripgrep differential cases with 0 capability
skips. All 26 benchmark cases verified equivalence before timing. Two
warmups preceded 11 measured rounds. Blood still led or tied on
`large-literal`, `large-literals`, `large-regex`, `common-count-lines`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `repo-fn-output`, `repo-fn-file-list`, `kujo-source-tree`.

Both timed versions in this run include the wide count read-ahead trial.
The regular distribution retains the earlier, smaller count reads after
the [wide-read qualification](wide-count-read-ahead.md).

## Median wall times in milliseconds

| Case | Scalar Kujo rg | PGO Kujo rg | Scalar kujo grep | PGO kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.145 | 1.117 | 2.219 | 2.140 | 1.186 | 2.077 | 0.816 |
| large-literal | 7.736 | 7.767 | 9.167 | 9.098 | 3.065 | 4.359 | 4.954 |
| large-no-match | 2.713 | 2.708 | 4.061 | 4.083 | 2.957 | 3.974 | 6.492 |
| large-literals | 7.919 | 7.929 | 9.353 | 9.256 | 3.297 | 5.110 | 7.870 |
| large-regex | 8.121 | 8.084 | 9.570 | 9.470 | 3.507 | 4.441 | 2.800 |
| common-count-lines | 10.119 | 9.976 | 11.377 | 11.176 | 6.922 | 15.472 | 8.656 |
| common-output | 79.044 | 77.910 | 81.111 | 79.350 | 80.625 | 96.889 | 89.905 |
| common-prefixed-output | 157.854 | 159.880 | 160.565 | 161.986 | 162.226 | 197.714 | 190.096 |
| standard-input | 2.946 | 3.007 | 4.366 | 4.400 | 3.263 | 4.341 | 4.771 |
| tree-one-thread | 2.780 | 2.750 | 3.849 | 3.803 | 2.678 | 5.345 | 2.305 |
| tree-four-threads | 2.221 | 2.202 | 3.348 | 3.238 | 2.256 | 5.631 | — |
| tree-sparse-one-thread | 10.066 | 9.879 | 11.259 | 10.891 | 8.920 | 11.712 | 9.139 |
| tree-sparse-four-threads | 4.579 | 4.525 | 5.763 | 5.521 | 4.412 | 7.164 | — |
| tree-sparse-line-count | 4.747 | 4.658 | 5.877 | 5.723 | 4.427 | 8.053 | — |
| tree-sparse-file-list | 2.124 | 2.108 | 3.170 | 3.155 | 2.188 | 3.892 | — |
| tree-dense-one-thread | 70.348 | 70.845 | 73.315 | 71.625 | 71.817 | 85.098 | 82.472 |
| tree-dense-four-threads | 70.913 | 70.195 | 71.956 | 71.705 | 73.808 | 74.901 | — |
| repo-fn-output | 4.025 | 4.318 | 5.219 | 4.934 | 3.892 | 11.108 | 12.219 |
| repo-fn-file-list | 2.501 | 2.508 | 3.704 | 3.602 | 2.482 | 9.558 | 2.603 |
| repo-fn-line-count | 2.795 | 2.764 | 3.995 | 3.894 | 2.892 | 9.674 | — |
| kujo-source-tree | 3.519 | 3.499 | 4.705 | 4.592 | 3.343 | 8.086 | — |
| tree-compressed-gzip | 2.677 | 2.768 | 3.940 | 3.911 | 3.368 | 16.827 | — |
| tree-compressed-zstd | 2.221 | 2.176 | 3.497 | 3.307 | 2.275 | 23.162 | — |
| fixed-pattern-file-1000 | 1.675 | 1.700 | 2.856 | 2.801 | 4.744 | 7.409 | 1.660 |
| fixed-pattern-file-10000 | 4.722 | 4.837 | 5.916 | 6.048 | 12.752 | 20.110 | 8.326 |
| source-tree-file-list | 3.112 | 3.056 | 4.269 | 4.126 | 3.070 | 3.909 | 3.039 |

- [Raw samples and machine configuration](evidence/profile-guided-wide-search-linux.json)
- [Training corpus hashes and profile provenance](evidence/profile-guided-wide-search-training.json)
- [Build and verification workflow](../../.github/workflows/native-search-pgo.yml)
- [Rust compiler documentation on profile-guided optimization](https://doc.rust-lang.org/stable/rustc/profile-guided-optimization.html)
