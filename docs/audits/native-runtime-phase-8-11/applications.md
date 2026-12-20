# Linux x64 application recheck

The first run used 11 processes and three warm passes. The independent recheck rotated four modes over 32 rounds, with a first pass and 11 warm passes per child. Each child ran all six kernels on the same dataset. C did not run in the recheck. Ratios use earlier divided by later elapsed time. The paired range uses order statistics 10 and 23 of 32. A range spanning one leaves direction uncertain.

## compact

Automatic wall ms 24.954 → 24.96. Automatic peak MiB 20.355 → 20.379. Candidate VM peak 17.484 MiB. Automatic overhead 16.555%.

| Kernel | Initial gain | Main → Trial automatic µs | Recheck gain | Paired range | Main → Trial VM µs |
|---|---:|---:|---:|---:|---:|
| nested_calls | 1.003 | 50.391 → 50.466 | 0.999 | 0.997–1.001 | 2422.093 → 2394.341 |
| bucket_array | 1.059 | 4.428 → 4.531 | 0.977 | 0.958–1.008 | 5.043 → 4.996 |
| keyed_counts | 1.094 | 20.804 → 20.876 | 0.997 | 0.988–1.009 | 21.213 → 20.874 |
| utf8_scan | 1.124 | 13.508 → 13.385 | 1.009 | 1–1.018 | 13.643 → 13.582 |
| dynamic_logs | 0.96 | 51.954 → 54.495 | 0.953 | 0.948–0.956 | 52.496 → 54.643 |
| json_decode | 1.034 | 103.414 → 101.871 | 1.015 | 1.008–1.022 | 104.326 → 101.733 |

## wide

Automatic wall ms 50.081 → 50.325. Automatic peak MiB 24.766 → 24.754. Candidate VM peak 21.9 MiB. Automatic overhead 13.03%.

| Kernel | Initial gain | Main → Trial automatic µs | Recheck gain | Paired range | Main → Trial VM µs |
|---|---:|---:|---:|---:|---:|
| nested_calls | 0.989 | 387.954 → 387.851 | 1 | 0.991–1.002 | 19183.846 → 18994.016 |
| bucket_array | 0.982 | 8.661 → 8.476 | 1.022 | 0.965–1.026 | 9.951 → 9.789 |
| keyed_counts | 0.995 | 155.907 → 156.987 | 0.993 | 0.952–1.029 | 172.573 → 170.961 |
| utf8_scan | 0.996 | 101.041 → 102.349 | 0.987 | 0.92–1.011 | 114.346 → 114.822 |
| dynamic_logs | 0.964 | 417.827 → 446.04 | 0.937 | 0.931–0.963 | 434.484 → 457.29 |
| json_decode | 1.035 | 814.24 → 794.293 | 1.025 | 1.011–1.033 | 808.007 → 792.973 |

## sparse

Automatic wall ms 35.717 → 35.944. Automatic peak MiB 22.717 → 22.736. Candidate VM peak 19.723 MiB. Automatic overhead 15.28%.

| Kernel | Initial gain | Main → Trial automatic µs | Recheck gain | Paired range | Main → Trial VM µs |
|---|---:|---:|---:|---:|---:|
| nested_calls | 0.998 | 193.387 → 193.49 | 0.999 | 0.998–1.015 | 9645.985 → 9572.46 |
| bucket_array | 0.99 | 8.025 → 8.099 | 0.991 | 0.981–1.007 | 8.591 → 8.443 |
| keyed_counts | 1.009 | 110.893 → 110.041 | 1.008 | 0.992–1.022 | 113.518 → 113.375 |
| utf8_scan | 0.993 | 46.555 → 46.452 | 1.002 | 0.996–1.018 | 50.728 → 50.852 |
| dynamic_logs | 0.966 | 206.074 → 216.121 | 0.954 | 0.943–0.967 | 207.709 → 217.247 |
| json_decode | 1.019 | 404.702 → 400.107 | 1.011 | 0.999–1.028 | 404.969 → 398.771 |

## Separate paired controls

Strict AI replay, 15 measured launches per executable, end-to-end ms 20.507 → 20.729.

Invoice VM recheck, 42 pairs, warm µs 215.333 → 208.35.

10,000-file static-site build, 11 launches per executable, pipeline ms 118.766 → 118.795. Reported async read stage ms 39.656 → 39.834. Overlapping stages are not additive.
