# Four native commands on one Linux release

On December 19, 2026 the two grep commands won all 156 timed comparisons with Blood. Find won 289 of 336. The strict Find speed gate failed. Of the 47 losses, 39 were cold and 30 were cold on Linux and Kubernetes trees.

| Command | Wins vs Blood | Wins vs upstream | Geometric mean of Blood time / Kujo time | Prior build wins vs Blood |
|---|---:|---:|---:|---:|
| kujo find | 138/168 | 164/168 | 1.096× | 143/168 |
| Kujo fd | 151/168 | 167/168 | 1.145× | 146/168 |
| kujo grep | 78/78 | 78/78 | 1.426× | 46/78 |
| Kujo rg | 78/78 | 78/78 | 1.439× | 49/78 |

A win requires a strictly lower unrounded median wall time and verified output. Ratios above one favor Kujo. Each row has equal weight within its command. The grep denominator includes three passes of the same 26 workloads. The two suites have different workloads and cache protocols. The prior Find parent also scored 289/336 on this host. The integrated command lost five net wins while standalone fd gained five.

## Build and verification

[Joint run 50550904448](https://github.com/kujolang/kujo/actions/runs/50550904448) used commit 9428263f and control e69733f2. Both used Rust 1.96.0, default features and the following command on one four-vCPU Ubuntu x64 runner (AMD EPYC 9V45).

```sh
cargo +1.96.0 build --locked --release --features find-fd,search-rg,search-pcre2 --bin kujo --bin fd --bin rg
```

The runner copied the candidate before building the control. SHA-256 checks on all three executables passed before grep and after both suites. The two subcommands shared one kujo executable. The grep metadata records a dirty checkout because the workflow writes qualification files inside it. The archive includes candidate.sha256, identity.txt, revision.txt, build-features.txt and host details. No experimental packaging or diagnostic linker flags were used.

- Find passed 192 comparisons with fd 10.5.2. The runner compared wall times with bfd 0.1.2 and included GNU find where equivalent. Cold trials used sync and Linux drop_caches=3 on the hosted runner. The separate literal-query probe is outside the established 336 comparisons.
- Both traversal modes passed 255 ripgrep comparisons each on the measured release. Grep used bgrep 0.1.7 and the pinned ripgrep oracle. Each pass used two warmups, 11 samples, rotating launch order and fresh output files. The seeds were 20261211 through 20261213. GNU grep appears where comparable.
- Windows x64 passed 19 Find tests. The [five-platform grep run](https://github.com/kujolang/kujo/actions/runs/50550909406) passed 1,232 differential cases with five skips across Linux and macOS x64/arm64 and Windows x64.
- The initial regression job failed. The [corrected full suite](https://github.com/kujolang/kujo/actions/runs/50552619059) passed at b67d0e70. The intervening changes fixed fixture provisioning, standalone vendor test wiring, ZIP round-trip assertions, inventory checks and documentation. The runtime sources, root manifest, lockfile and build script were unchanged. The Linux suite passed 3,407 top-level Rust tests plus 642 vendor tests, with 21 ignored. This excludes a nested subprocess result. All 277 integration targets ran. VM and dual each passed 150 fixtures and skipped 11.
- ShipCheck passed with four warnings about lint, formatting, Kennel metadata and the entry point. The regression job ran cargo fmt and cargo check. Performance qualification remains partial.

## Reproduction

Dispatch native-find-qualification.yml with joint=true, build_features=release and baseline_revision=e69733f2adf0c1a09896da164150481b6c8454b5. For cross-platform grep parity dispatch native-search-qualification.yml with differential_only=true. To review the [archived measurements and test logs](qualification.tar.gz) from the repository root, run

```sh
out=$(mktemp -d)
tar xzf docs/find/evidence/joint-linux-20261219/qualification.tar.gz -C "$out"
python3 scripts/native_find_scorecard.py "$out/linux"
python3 scripts/native_search_scores.py "$out"/linux/search-2026121{1,2,3}.json
```

## Discovery medians

| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 30/36 | 36/36 | 33/36 | 36/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 32/36 | 33/36 | 32/36 | 33/36 |
| Production cold | 19/36 | 23/36 | 22/36 | 20/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 7/8 | 4/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.444 | 1.338 | 1.406 | 1.328 | 1.439 | 4.327 | — |
| Synthetic warm | kujo-source | all | 1 | 1.039 | 0.959 | 1.062 | 0.964 | 1.188 | 2.613 | 1.328 |
| Synthetic warm | kujo-source | extension | 1 | 1.037 | 0.998 | 1.031 | 0.965 | 1.189 | 2.905 | 1.411 |
| Synthetic warm | kujo-source | regex | 1 | 1.014 | 0.941 | 0.963 | 0.928 | 1.175 | 2.619 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.231 | 1.194 | 1.267 | 1.174 | 1.413 | 3.448 | 1.534 |
| Synthetic warm | kujo-source | sorted | 1 | 2.619 | 2.635 | 2.590 | 2.519 | 2.708 | 4.302 | 2.616 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.991 | 0.954 | 0.995 | 0.985 | 1.283 | 2.553 | 1.336 |
| Synthetic warm | kujo-source | first | 1 | 0.838 | 0.797 | 0.868 | 0.803 | 0.968 | 2.075 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.780 | 0.751 | 0.772 | 0.743 | 0.872 | 1.580 | — |
| Synthetic warm | kujo-source | default | 8 | 1.421 | 1.358 | 1.417 | 1.342 | 1.818 | 5.656 | — |
| Synthetic warm | kujo-source | all | 8 | 1.031 | 0.993 | 1.008 | 0.969 | 1.487 | 4.014 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.063 | 1.022 | 1.020 | 0.978 | 1.494 | 5.071 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.003 | 0.935 | 1.010 | 0.921 | 1.570 | 4.144 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.220 | 1.178 | 1.267 | 1.184 | 1.682 | 5.400 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.402 | 2.368 | 2.411 | 2.322 | 2.909 | 5.458 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.968 | 0.928 | 0.966 | 0.898 | 1.513 | 3.869 | — |
| Synthetic warm | kujo-source | first | 8 | 0.813 | 0.780 | 0.810 | 0.738 | 0.914 | 2.983 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.722 | 0.717 | 0.730 | 0.684 | 0.829 | 1.410 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.990 | 3.909 | 4.007 | 3.882 | 4.227 | 9.640 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.611 | 13.473 | 13.399 | 13.245 | 14.374 | 22.767 | 18.733 |
| Synthetic warm | generated-30000 | extension | 1 | 13.108 | 12.977 | 12.997 | 12.845 | 13.765 | 22.885 | 22.111 |
| Synthetic warm | generated-30000 | regex | 1 | 12.559 | 12.912 | 12.670 | 12.670 | 13.965 | 22.390 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 51.452 | 50.864 | 50.337 | 50.223 | 54.608 | 113.259 | 56.573 |
| Synthetic warm | generated-30000 | sorted | 1 | 20.309 | 20.502 | 20.411 | 20.634 | 21.482 | 29.855 | 24.572 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.431 | 12.237 | 12.450 | 12.629 | 13.537 | 19.990 | 19.456 |
| Synthetic warm | generated-30000 | first | 1 | 0.844 | 0.760 | 0.813 | 0.751 | 0.919 | 2.148 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.799 | 0.758 | 0.765 | 0.740 | 0.840 | 1.492 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.545 | 2.469 | 2.530 | 2.505 | 2.936 | 7.436 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.759 | 5.773 | 5.700 | 5.620 | 6.479 | 13.008 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.251 | 5.203 | 5.169 | 5.106 | 5.717 | 11.488 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.279 | 5.227 | 5.530 | 5.189 | 6.412 | 11.867 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 18.185 | 17.970 | 17.949 | 17.745 | 19.829 | 38.463 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 13.950 | 14.059 | 15.170 | 13.812 | 15.291 | 20.021 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.058 | 5.000 | 5.114 | 4.972 | 5.755 | 9.952 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.840 | 0.782 | 0.853 | 0.762 | 0.957 | 3.271 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.791 | 0.770 | 0.792 | 0.748 | 0.876 | 1.575 | — |
| Synthetic cold | kujo-source | default | 1 | 14.153 | 11.058 | 12.529 | 11.243 | 13.462 | 25.391 | — |
| Synthetic cold | kujo-source | all | 1 | 10.407 | 8.050 | 9.415 | 10.383 | 10.752 | 17.078 | 9.698 |
| Synthetic cold | kujo-source | extension | 1 | 11.134 | 8.543 | 9.347 | 8.447 | 10.551 | 19.534 | 10.193 |
| Synthetic cold | kujo-source | regex | 1 | 10.274 | 8.955 | 9.513 | 8.570 | 11.707 | 19.947 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.951 | 9.466 | 11.051 | 10.397 | 11.556 | 22.151 | 10.925 |
| Synthetic cold | kujo-source | sorted | 1 | 15.040 | 13.529 | 14.094 | 13.559 | 15.462 | 23.186 | 12.855 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.257 | 8.468 | 9.365 | 8.539 | 10.636 | 18.638 | 10.466 |
| Synthetic cold | kujo-source | first | 1 | 7.089 | 5.630 | 7.274 | 6.091 | 8.264 | 14.620 | — |
| Synthetic cold | kujo-source | startup | 1 | 4.875 | 4.378 | 4.997 | 4.988 | 6.571 | 11.622 | — |
| Synthetic cold | kujo-source | default | 8 | 12.077 | 9.944 | 12.322 | 10.231 | 12.943 | 23.392 | — |
| Synthetic cold | kujo-source | all | 8 | 8.857 | 7.156 | 8.604 | 7.381 | 9.124 | 19.501 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.171 | 7.279 | 8.258 | 7.203 | 9.802 | 19.068 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.599 | 6.800 | 10.104 | 7.415 | 9.447 | 19.812 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.327 | 7.739 | 9.259 | 7.990 | 9.418 | 19.337 | — |
| Synthetic cold | kujo-source | sorted | 8 | 14.183 | 13.687 | 14.114 | 13.999 | 14.670 | 22.417 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.922 | 6.975 | 8.603 | 7.773 | 9.370 | 19.017 | — |
| Synthetic cold | kujo-source | first | 8 | 7.387 | 5.574 | 6.628 | 6.562 | 8.890 | 16.015 | — |
| Synthetic cold | kujo-source | startup | 8 | 4.990 | 4.903 | 5.283 | 5.016 | 7.892 | 13.195 | — |
| Synthetic cold | generated-30000 | default | 1 | 51.495 | 50.596 | 52.961 | 49.796 | 52.979 | 66.729 | — |
| Synthetic cold | generated-30000 | all | 1 | 107.560 | 105.261 | 107.316 | 111.746 | 112.469 | 121.981 | 122.096 |
| Synthetic cold | generated-30000 | extension | 1 | 106.376 | 104.715 | 107.028 | 104.444 | 108.064 | 123.546 | 115.232 |
| Synthetic cold | generated-30000 | regex | 1 | 105.841 | 103.793 | 104.860 | 106.319 | 113.734 | 126.729 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 305.641 | 288.503 | 290.492 | 284.071 | 298.716 | 369.125 | 298.812 |
| Synthetic cold | generated-30000 | sorted | 1 | 117.455 | 115.547 | 117.288 | 115.281 | 119.568 | 134.457 | 122.483 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 113.360 | 106.391 | 106.527 | 104.614 | 110.262 | 121.018 | 113.991 |
| Synthetic cold | generated-30000 | first | 1 | 6.755 | 5.355 | 6.591 | 5.769 | 8.223 | 18.040 | — |
| Synthetic cold | generated-30000 | startup | 1 | 4.668 | 4.450 | 5.206 | 4.668 | 7.112 | 12.636 | — |
| Synthetic cold | generated-30000 | default | 8 | 28.555 | 25.370 | 23.832 | 22.282 | 27.139 | 38.293 | — |
| Synthetic cold | generated-30000 | all | 8 | 25.439 | 24.309 | 26.362 | 24.943 | 25.691 | 37.609 | — |
| Synthetic cold | generated-30000 | extension | 8 | 25.563 | 24.963 | 26.087 | 22.582 | 26.762 | 40.332 | — |
| Synthetic cold | generated-30000 | regex | 8 | 24.559 | 23.897 | 26.296 | 25.065 | 29.098 | 38.520 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 74.147 | 73.827 | 73.646 | 71.643 | 77.156 | 102.627 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 36.638 | 33.583 | 37.043 | 35.587 | 37.592 | 48.592 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 24.800 | 24.926 | 25.730 | 24.329 | 25.661 | 37.938 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.654 | 5.957 | 6.434 | 5.984 | 7.659 | 16.558 | — |
| Synthetic cold | generated-30000 | startup | 8 | 4.617 | 4.356 | 4.944 | 4.797 | 6.720 | 13.014 | — |
| Million entries warm | generated-1000000 | default | 1 | 86.431 | 85.610 | 86.991 | 85.345 | 92.880 | 203.597 | — |
| Million entries warm | generated-1000000 | all | 1 | 569.175 | 532.063 | 562.329 | 575.596 | 618.203 | 801.071 | 704.171 |
| Million entries warm | generated-1000000 | extension | 1 | 383.128 | 383.774 | 381.263 | 378.459 | 399.300 | 659.760 | 676.569 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 376.677 | 379.880 | 365.527 | 368.866 | 411.304 | 552.321 | 600.655 |
| Million entries warm | generated-1000000 | default | 8 | 30.391 | 30.471 | 30.972 | 30.848 | 33.686 | 76.938 | — |
| Million entries warm | generated-1000000 | all | 8 | 308.989 | 307.898 | 308.933 | 309.092 | 319.678 | 388.316 | — |
| Million entries warm | generated-1000000 | extension | 8 | 123.035 | 123.529 | 122.298 | 122.757 | 134.179 | 205.451 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 118.839 | 121.299 | 118.637 | 118.769 | 133.132 | 184.573 | — |
| Production warm | linux-6.12 | default | 1 | 66.329 | 65.941 | 65.774 | 65.483 | 66.896 | 111.310 | — |
| Production warm | linux-6.12 | all | 1 | 62.247 | 61.267 | 61.378 | 60.987 | 64.497 | 98.029 | 99.031 |
| Production warm | linux-6.12 | extension | 1 | 58.992 | 58.834 | 59.133 | 59.452 | 61.277 | 86.514 | 109.542 |
| Production warm | linux-6.12 | regex | 1 | 58.914 | 58.002 | 58.482 | 59.019 | 62.916 | 86.836 | — |
| Production warm | linux-6.12 | metadata | 1 | 175.278 | 174.268 | 176.948 | 177.358 | 189.586 | 386.919 | 219.427 |
| Production warm | linux-6.12 | sorted | 1 | 82.215 | 81.781 | 80.817 | 80.254 | 84.078 | 136.462 | 114.701 |
| Production warm | linux-6.12 | traversal-only | 1 | 58.585 | 58.414 | 58.859 | 58.311 | 62.603 | 85.555 | 103.353 |
| Production warm | linux-6.12 | first | 1 | 0.850 | 0.798 | 0.852 | 0.791 | 0.941 | 2.093 | — |
| Production warm | linux-6.12 | startup | 1 | 0.771 | 0.744 | 0.744 | 0.743 | 0.842 | 1.482 | — |
| Production warm | linux-6.12 | default | 8 | 26.082 | 30.082 | 31.310 | 29.218 | 31.392 | 50.061 | — |
| Production warm | linux-6.12 | all | 8 | 22.942 | 27.822 | 29.654 | 24.069 | 27.873 | 40.692 | — |
| Production warm | linux-6.12 | extension | 8 | 19.904 | 20.355 | 20.262 | 20.071 | 22.928 | 33.561 | — |
| Production warm | linux-6.12 | regex | 8 | 19.921 | 20.339 | 20.461 | 20.755 | 23.046 | 33.786 | — |
| Production warm | linux-6.12 | metadata | 8 | 57.974 | 57.483 | 58.870 | 58.266 | 64.467 | 122.151 | — |
| Production warm | linux-6.12 | sorted | 8 | 42.228 | 42.082 | 43.300 | 43.459 | 45.526 | 54.141 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 20.205 | 19.810 | 20.291 | 20.140 | 23.195 | 32.116 | — |
| Production warm | linux-6.12 | first | 8 | 0.853 | 0.805 | 0.860 | 0.784 | 0.994 | 3.413 | — |
| Production warm | linux-6.12 | startup | 8 | 0.788 | 0.749 | 0.831 | 0.749 | 0.882 | 1.510 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 49.146 | 49.095 | 49.071 | 48.827 | 48.255 | 73.591 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 39.531 | 38.834 | 39.612 | 39.173 | 39.441 | 57.525 | 67.378 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 38.287 | 37.809 | 37.826 | 38.157 | 37.414 | 50.986 | 71.897 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 38.428 | 38.466 | 38.655 | 38.786 | 39.283 | 52.132 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 73.136 | 73.669 | 73.098 | 73.305 | 76.920 | 153.004 | 105.240 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 46.905 | 46.613 | 46.091 | 46.429 | 46.224 | 67.516 | 73.758 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 38.469 | 38.532 | 38.719 | 38.587 | 39.213 | 51.027 | 71.398 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.827 | 0.785 | 0.855 | 0.786 | 0.911 | 1.955 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.736 | 0.695 | 0.713 | 0.715 | 0.783 | 1.326 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 17.914 | 18.014 | 17.964 | 18.030 | 19.005 | 30.267 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 14.633 | 14.401 | 14.458 | 14.277 | 16.048 | 22.872 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 13.610 | 13.618 | 13.308 | 13.297 | 14.614 | 21.492 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 13.433 | 13.466 | 13.681 | 13.526 | 15.187 | 21.957 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 25.861 | 26.009 | 25.917 | 26.084 | 28.581 | 51.221 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 22.888 | 23.075 | 23.340 | 23.005 | 24.382 | 31.275 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 13.566 | 13.534 | 13.278 | 13.319 | 14.618 | 20.671 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.842 | 0.775 | 0.827 | 0.761 | 0.919 | 3.253 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.737 | 0.728 | 0.751 | 0.707 | 0.818 | 1.422 | — |
| Production cold | linux-6.12 | default | 1 | 935.521 | 918.772 | 913.085 | 941.058 | 917.077 | 1025.117 | — |
| Production cold | linux-6.12 | all | 1 | 911.616 | 920.994 | 908.005 | 896.601 | 919.551 | 990.569 | 957.526 |
| Production cold | linux-6.12 | extension | 1 | 924.421 | 920.895 | 929.773 | 912.517 | 920.411 | 949.458 | 983.580 |
| Production cold | linux-6.12 | regex | 1 | 927.465 | 929.520 | 935.536 | 986.653 | 936.212 | 974.838 | — |
| Production cold | linux-6.12 | metadata | 1 | 1368.372 | 1333.524 | 1357.611 | 1364.517 | 1360.976 | 1689.217 | 1479.745 |
| Production cold | linux-6.12 | sorted | 1 | 938.058 | 942.764 | 922.102 | 915.058 | 918.140 | 969.407 | 985.936 |
| Production cold | linux-6.12 | traversal-only | 1 | 902.381 | 910.654 | 921.878 | 931.305 | 898.236 | 933.596 | 935.936 |
| Production cold | linux-6.12 | first | 1 | 6.950 | 5.614 | 6.725 | 6.056 | 8.019 | 15.997 | — |
| Production cold | linux-6.12 | startup | 1 | 4.876 | 4.535 | 5.451 | 4.926 | 6.869 | 11.925 | — |
| Production cold | linux-6.12 | default | 8 | 265.078 | 269.311 | 267.693 | 271.578 | 276.975 | 287.153 | — |
| Production cold | linux-6.12 | all | 8 | 257.109 | 264.334 | 251.475 | 259.587 | 264.602 | 274.336 | — |
| Production cold | linux-6.12 | extension | 8 | 265.689 | 273.660 | 274.984 | 270.385 | 273.440 | 280.309 | — |
| Production cold | linux-6.12 | regex | 8 | 275.313 | 269.292 | 269.695 | 273.988 | 276.630 | 272.447 | — |
| Production cold | linux-6.12 | metadata | 8 | 244.468 | 232.379 | 240.092 | 230.994 | 240.142 | 324.545 | — |
| Production cold | linux-6.12 | sorted | 8 | 281.519 | 274.220 | 279.782 | 279.700 | 277.611 | 284.858 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 260.155 | 259.726 | 275.109 | 272.912 | 276.487 | 280.155 | — |
| Production cold | linux-6.12 | first | 8 | 6.963 | 5.515 | 6.691 | 5.654 | 7.973 | 17.120 | — |
| Production cold | linux-6.12 | startup | 8 | 4.796 | 4.600 | 4.895 | 4.800 | 6.957 | 12.387 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 865.217 | 834.404 | 861.794 | 853.149 | 852.037 | 860.839 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 825.254 | 801.488 | 788.413 | 803.978 | 789.055 | 829.293 | 813.567 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 791.605 | 770.523 | 792.165 | 776.488 | 761.634 | 789.728 | 815.230 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 774.837 | 761.740 | 785.224 | 767.383 | 768.556 | 793.778 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 932.230 | 908.532 | 925.735 | 897.902 | 892.129 | 1036.216 | 924.816 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 793.967 | 804.413 | 817.678 | 845.995 | 806.099 | 856.556 | 866.124 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 829.374 | 866.772 | 813.187 | 833.643 | 814.774 | 843.836 | 844.428 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.210 | 5.760 | 6.782 | 6.297 | 8.314 | 15.634 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 4.899 | 4.498 | 5.033 | 4.781 | 7.332 | 12.341 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 239.061 | 231.944 | 239.827 | 236.348 | 233.877 | 247.828 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 235.630 | 225.464 | 236.989 | 236.210 | 239.504 | 242.278 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 225.027 | 239.506 | 236.473 | 237.676 | 236.165 | 241.901 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 239.374 | 230.470 | 237.440 | 236.159 | 235.412 | 241.311 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 167.035 | 170.999 | 169.505 | 176.877 | 164.681 | 179.086 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 245.749 | 246.506 | 241.116 | 244.637 | 243.509 | 247.514 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 239.062 | 235.628 | 239.644 | 238.924 | 239.699 | 243.508 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.911 | 5.517 | 6.945 | 6.039 | 8.031 | 16.199 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 4.771 | 4.350 | 5.048 | 4.859 | 7.258 | 13.100 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 27.823 | 27.485 | 27.363 | 27.456 | 29.116 | 42.421 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 27.178 | 27.068 | 27.204 | 27.148 | 28.644 | 41.767 | 50.136 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 27.008 | 26.982 | 26.996 | 26.912 | 28.543 | 42.530 | 54.345 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 27.319 | 27.225 | 27.286 | 27.147 | 29.180 | 37.165 | 52.566 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 11.440 | 11.515 | 11.516 | 11.566 | 15.764 | 19.275 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 11.022 | 11.027 | 11.184 | 10.722 | 14.823 | 18.275 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 10.740 | 10.783 | 10.860 | 10.738 | 14.526 | 18.613 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 10.505 | 10.433 | 10.384 | 10.319 | 14.461 | 16.608 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 639.592 | 644.132 | 675.616 | 668.016 | 652.523 | 679.778 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 638.671 | 631.040 | 657.609 | 638.093 | 634.165 | 673.162 | 667.519 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 638.093 | 642.446 | 637.172 | 634.563 | 648.986 | 686.417 | 683.609 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 643.042 | 667.731 | 639.520 | 640.887 | 644.661 | 669.873 | 665.262 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 157.175 | 156.608 | 171.500 | 171.309 | 158.960 | 172.541 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 185.373 | 152.894 | 184.822 | 149.496 | 182.822 | 158.774 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 156.391 | 169.964 | 147.854 | 169.660 | 178.937 | 187.659 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 154.072 | 153.226 | 172.839 | 156.036 | 176.020 | 160.676 | — |

## Content search medians in milliseconds

| Pass | Workload | kujo grep | Kujo rg | Blood bgrep | ripgrep | GNU grep | Prior kujo grep | Prior Kujo rg |
|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | startup | 0.796 | 0.775 | 1.040 | 1.723 | 0.652 | 0.894 | 0.872 |
| 1 | large-literal | 1.651 | 1.615 | 2.012 | 2.789 | 3.535 | 2.065 | 1.944 |
| 1 | large-no-match | 1.910 | 1.841 | 2.420 | 3.030 | 5.316 | 2.226 | 2.153 |
| 1 | large-literals | 2.067 | 1.993 | 2.512 | 3.615 | 5.047 | 2.291 | 2.246 |
| 1 | large-regex | 2.041 | 2.035 | 2.580 | 3.056 | 1.790 | 2.585 | 2.525 |
| 1 | common-count-lines | 1.983 | 1.972 | 5.794 | 11.550 | 6.473 | 3.979 | 3.964 |
| 1 | common-output | 8.011 | 8.147 | 11.159 | 27.030 | 21.852 | 11.469 | 11.485 |
| 1 | common-prefixed-output | 11.731 | 11.629 | 17.669 | 54.689 | 47.061 | 23.441 | 23.271 |
| 1 | standard-input | 1.650 | 1.642 | 2.152 | 2.982 | 3.533 | 2.030 | 1.894 |
| 1 | tree-one-thread | 1.758 | 1.748 | 2.089 | 4.106 | 1.663 | 2.238 | 2.216 |
| 1 | tree-four-threads | 1.388 | 1.403 | 1.772 | 4.673 | — | 1.539 | 1.520 |
| 1 | tree-sparse-one-thread | 6.296 | 6.322 | 6.732 | 8.609 | 6.486 | 7.576 | 7.659 |
| 1 | tree-sparse-four-threads | 2.717 | 2.685 | 3.137 | 6.171 | — | 3.166 | 3.138 |
| 1 | tree-sparse-line-count | 2.757 | 2.732 | 3.220 | 6.027 | — | 3.471 | 3.445 |
| 1 | tree-sparse-file-list | 1.466 | 1.422 | 1.755 | 3.179 | — | 1.813 | 1.820 |
| 1 | tree-dense-one-thread | 5.673 | 5.721 | 8.440 | 22.945 | 20.336 | 10.607 | 10.487 |
| 1 | tree-dense-four-threads | 6.009 | 6.156 | 8.157 | 10.535 | — | 7.263 | 7.236 |
| 1 | repo-fn-output | 2.495 | 2.433 | 3.076 | 8.722 | 10.777 | 3.029 | 2.985 |
| 1 | repo-fn-file-list | 1.953 | 1.903 | 2.262 | 8.387 | 2.376 | 2.133 | 2.173 |
| 1 | repo-fn-line-count | 2.148 | 2.169 | 2.645 | 8.749 | — | 2.303 | 2.302 |
| 1 | kujo-source-tree | 2.938 | 2.970 | 3.330 | 7.333 | — | 3.428 | 3.552 |
| 1 | tree-compressed-gzip | 1.677 | 1.675 | 2.672 | 13.414 | — | 2.014 | 2.025 |
| 1 | tree-compressed-zstd | 1.445 | 1.523 | 1.861 | 18.209 | — | 1.817 | 1.796 |
| 1 | fixed-pattern-file-1000 | 0.958 | 0.993 | 3.758 | 5.620 | 1.226 | 1.225 | 1.192 |
| 1 | fixed-pattern-file-10000 | 2.075 | 2.047 | 9.794 | 14.671 | 6.902 | 3.544 | 3.504 |
| 1 | source-tree-file-list | 2.400 | 2.368 | 2.869 | 3.532 | 2.645 | 2.901 | 2.837 |
| 2 | startup | 0.791 | 0.782 | 1.040 | 1.778 | 0.662 | 0.904 | 0.894 |
| 2 | large-literal | 1.745 | 1.711 | 2.147 | 2.918 | 3.630 | 2.133 | 2.170 |
| 2 | large-no-match | 1.741 | 1.796 | 2.247 | 2.965 | 5.178 | 2.117 | 2.096 |
| 2 | large-literals | 2.013 | 2.036 | 2.469 | 3.672 | 5.074 | 2.406 | 2.329 |
| 2 | large-regex | 1.991 | 1.922 | 2.441 | 2.975 | 1.715 | 2.508 | 2.451 |
| 2 | common-count-lines | 2.138 | 2.027 | 5.836 | 11.621 | 6.590 | 3.987 | 3.991 |
| 2 | common-output | 8.271 | 8.144 | 11.523 | 27.270 | 22.223 | 11.856 | 11.792 |
| 2 | common-prefixed-output | 11.704 | 11.480 | 17.523 | 54.790 | 47.011 | 23.607 | 23.546 |
| 2 | standard-input | 1.928 | 1.898 | 2.382 | 3.290 | 3.781 | 2.255 | 2.228 |
| 2 | tree-one-thread | 1.773 | 1.772 | 2.146 | 4.242 | 1.722 | 2.260 | 2.278 |
| 2 | tree-four-threads | 1.459 | 1.456 | 1.896 | 4.815 | — | 1.672 | 1.676 |
| 2 | tree-sparse-one-thread | 6.344 | 6.385 | 6.849 | 8.551 | 6.577 | 7.679 | 7.553 |
| 2 | tree-sparse-four-threads | 2.786 | 2.707 | 3.195 | 6.420 | — | 3.224 | 3.230 |
| 2 | tree-sparse-line-count | 2.995 | 2.796 | 3.403 | 6.776 | — | 3.676 | 3.709 |
| 2 | tree-sparse-file-list | 1.514 | 1.462 | 1.821 | 3.290 | — | 1.900 | 1.874 |
| 2 | tree-dense-one-thread | 5.662 | 5.619 | 8.352 | 23.119 | 20.747 | 10.643 | 10.502 |
| 2 | tree-dense-four-threads | 6.435 | 6.674 | 8.508 | 11.210 | — | 7.837 | 7.896 |
| 2 | repo-fn-output | 2.796 | 2.808 | 3.421 | 9.113 | 11.272 | 3.195 | 3.259 |
| 2 | repo-fn-file-list | 2.175 | 2.078 | 2.377 | 8.707 | 2.533 | 2.420 | 2.322 |
| 2 | repo-fn-line-count | 2.393 | 2.529 | 3.062 | 8.985 | — | 2.585 | 2.646 |
| 2 | kujo-source-tree | 3.139 | 3.122 | 3.672 | 7.703 | — | 3.748 | 3.912 |
| 2 | tree-compressed-gzip | 1.708 | 1.720 | 2.732 | 13.508 | — | 2.057 | 2.089 |
| 2 | tree-compressed-zstd | 1.590 | 1.631 | 2.087 | 20.147 | — | 2.060 | 1.927 |
| 2 | fixed-pattern-file-1000 | 1.079 | 0.979 | 3.890 | 5.815 | 1.279 | 1.291 | 1.251 |
| 2 | fixed-pattern-file-10000 | 2.211 | 2.113 | 10.209 | 15.537 | 7.334 | 3.572 | 3.740 |
| 2 | source-tree-file-list | 2.498 | 2.380 | 2.945 | 3.576 | 2.722 | 2.846 | 2.861 |
| 3 | startup | 0.842 | 0.830 | 1.090 | 1.812 | 0.691 | 0.951 | 0.919 |
| 3 | large-literal | 1.813 | 1.751 | 2.187 | 2.986 | 3.803 | 2.205 | 2.174 |
| 3 | large-no-match | 1.912 | 1.849 | 2.444 | 3.118 | 5.450 | 2.318 | 2.228 |
| 3 | large-literals | 2.219 | 2.310 | 2.770 | 3.976 | 5.423 | 2.536 | 2.517 |
| 3 | large-regex | 2.285 | 2.214 | 2.803 | 3.315 | 1.981 | 2.793 | 2.755 |
| 3 | common-count-lines | 2.159 | 2.191 | 5.989 | 12.040 | 6.882 | 4.222 | 4.197 |
| 3 | common-output | 8.366 | 8.256 | 11.534 | 27.801 | 22.585 | 11.840 | 11.791 |
| 3 | common-prefixed-output | 11.969 | 12.053 | 18.368 | 56.349 | 48.383 | 24.231 | 24.184 |
| 3 | standard-input | 1.791 | 1.766 | 2.291 | 3.115 | 3.688 | 2.120 | 2.079 |
| 3 | tree-one-thread | 1.677 | 1.649 | 1.911 | 3.794 | 1.591 | 2.083 | 2.087 |
| 3 | tree-four-threads | 1.373 | 1.349 | 1.699 | 4.549 | — | 1.517 | 1.485 |
| 3 | tree-sparse-one-thread | 6.194 | 6.174 | 6.751 | 8.450 | 6.411 | 7.501 | 7.619 |
| 3 | tree-sparse-four-threads | 2.962 | 2.903 | 3.429 | 6.316 | — | 3.412 | 3.416 |
| 3 | tree-sparse-line-count | 2.824 | 2.791 | 3.244 | 6.356 | — | 3.494 | 3.529 |
| 3 | tree-sparse-file-list | 1.504 | 1.458 | 1.755 | 3.417 | — | 1.858 | 1.869 |
| 3 | tree-dense-one-thread | 5.823 | 5.709 | 8.512 | 23.463 | 21.020 | 10.814 | 10.793 |
| 3 | tree-dense-four-threads | 6.259 | 6.156 | 8.456 | 10.534 | — | 7.556 | 7.386 |
| 3 | repo-fn-output | 2.595 | 2.593 | 3.195 | 9.131 | 11.176 | 3.085 | 3.004 |
| 3 | repo-fn-file-list | 2.164 | 2.091 | 2.420 | 8.638 | 2.418 | 2.288 | 2.345 |
| 3 | repo-fn-line-count | 2.355 | 2.448 | 2.862 | 9.005 | — | 2.586 | 2.587 |
| 3 | kujo-source-tree | 2.648 | 2.735 | 3.074 | 7.109 | — | 3.367 | 3.207 |
| 3 | tree-compressed-gzip | 1.704 | 1.701 | 2.775 | 13.623 | — | 1.979 | 1.981 |
| 3 | tree-compressed-zstd | 1.525 | 1.497 | 1.995 | 18.832 | — | 1.961 | 2.040 |
| 3 | fixed-pattern-file-1000 | 1.021 | 1.011 | 3.974 | 5.946 | 1.314 | 1.286 | 1.293 |
| 3 | fixed-pattern-file-10000 | 2.323 | 2.301 | 10.384 | 15.656 | 7.520 | 3.723 | 3.771 |
| 3 | source-tree-file-list | 2.893 | 2.904 | 3.448 | 4.140 | 3.291 | 3.425 | 3.443 |
