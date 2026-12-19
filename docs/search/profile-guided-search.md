# Profile-guided Kujo search builds

[CI run 49417385799](https://github.com/kujolang/kujo/actions/runs/49417385799) built
both versions from `6ac5938b778581d9ae5bc416dc0ac7e03e6aec15` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). The ordinary build and
profile-guided build used Rust 1.96.0 and the same features. Training used
documents, generated logs, ignored files and encoded records separate
from the benchmark workloads. The toolchain's `llvm-profdata` merged the
instrumentation data before rebuilding. The ordinary distribution uses
the regular release build.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Same-commit scalar Kujo rg | 16/26 | 26/26 | 10/17 |
| PGO Kujo rg | 19/26 | 26/26 | 10/17 |
| Same-commit scalar kujo grep | 3/26 | 23/26 | 9/17 |
| PGO kujo grep | 5/26 | 24/26 | 10/17 |

The profile-guided candidate passed 234 pinned
ripgrep differential cases with 0 capability
skips. All 26 benchmark cases verified equivalence before timing. Two
warmups preceded 11 measured rounds. Blood still led or tied on
`large-literal`, `common-prefixed-output`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `tree-dense-four-threads`.

## Median wall times in milliseconds

| Case | Scalar Kujo rg | PGO Kujo rg | Scalar kujo grep | PGO kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.336 | 1.313 | 2.531 | 2.479 | 1.380 | 2.466 | 0.945 |
| large-literal | 3.483 | 3.466 | 4.860 | 4.879 | 3.451 | 5.155 | 5.569 |
| large-no-match | 3.523 | 3.552 | 5.015 | 5.013 | 3.821 | 5.481 | 7.800 |
| large-literals | 3.957 | 3.868 | 5.527 | 5.412 | 4.130 | 6.347 | 9.429 |
| large-regex | 4.018 | 3.929 | 5.535 | 5.310 | 4.125 | 5.438 | 3.193 |
| common-count-lines | 6.274 | 6.175 | 7.670 | 7.435 | 8.078 | 21.731 | 11.172 |
| common-output | 29.747 | 30.539 | 36.379 | 31.181 | 33.003 | 53.073 | 50.969 |
| common-prefixed-output | 88.682 | 70.819 | 91.762 | 86.622 | 56.361 | 131.302 | 89.318 |
| standard-input | 3.489 | 3.545 | 5.015 | 4.892 | 3.894 | 5.098 | 5.557 |
| tree-one-thread | 3.195 | 3.183 | 4.577 | 4.463 | 3.006 | 6.350 | 2.615 |
| tree-four-threads | 2.588 | 2.572 | 3.944 | 3.815 | 2.686 | 6.395 | — |
| tree-sparse-one-thread | 11.134 | 11.109 | 12.446 | 12.231 | 9.887 | 13.192 | 10.123 |
| tree-sparse-four-threads | 5.431 | 5.345 | 6.762 | 6.609 | 5.177 | 8.985 | — |
| tree-sparse-line-count | 5.555 | 5.451 | 6.831 | 6.682 | 5.233 | 8.954 | — |
| tree-sparse-file-list | 2.490 | 2.505 | 3.817 | 3.718 | 2.608 | 4.486 | — |
| tree-dense-one-thread | 25.127 | 25.298 | 28.680 | 30.238 | 27.200 | 47.289 | 42.372 |
| tree-dense-four-threads | 45.434 | 39.309 | 26.618 | 25.226 | 25.908 | 46.433 | — |
| repo-fn-output | 4.228 | 4.197 | 5.661 | 5.550 | 4.289 | 12.055 | 13.325 |
| repo-fn-file-list | 3.316 | 3.255 | 4.851 | 4.772 | 3.287 | 11.712 | 3.219 |
| repo-fn-line-count | 3.374 | 3.450 | 4.968 | 4.856 | 3.641 | 11.889 | — |
| kujo-source-tree | 4.331 | 4.206 | 5.833 | 5.669 | 4.303 | 10.149 | — |
| tree-compressed-gzip | 3.389 | 3.473 | 4.991 | 4.803 | 3.921 | 19.630 | — |
| tree-compressed-zstd | 2.568 | 2.578 | 4.057 | 3.966 | 2.648 | 28.297 | — |
| fixed-pattern-file-1000 | 1.912 | 1.947 | 3.258 | 3.231 | 5.624 | 8.773 | 1.879 |
| fixed-pattern-file-10000 | 5.743 | 5.933 | 7.159 | 7.374 | 16.202 | 24.747 | 10.018 |
| source-tree-file-list | 3.608 | 3.499 | 5.034 | 4.908 | 3.598 | 4.567 | 3.447 |

- [Raw samples and machine configuration](evidence/profile-guided-search-linux.json)
- [Training corpus hashes and profile provenance](evidence/profile-guided-search-training.json)
- [Build and verification workflow](../../.github/workflows/native-search-pgo.yml)
- [Rust compiler documentation on profile-guided optimization](https://doc.rust-lang.org/stable/rustc/profile-guided-optimization.html)
