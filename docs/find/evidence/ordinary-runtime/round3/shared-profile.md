Run 50461989006. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 8 | 7 | 7 | 0 |
| cold | 8 | 5 | 5 | 4 | 0 |
| warm | 1 | 4 | 2 | 0 | 0 |
| warm | 8 | 3 | 3 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.003789 | -0.004000 | 0.003734 | 0 | 0 | 0 | 2/3 |
| Synthetic warm | generated-30000 | first | 1 | kujo find | 0.005671 | -0.012000 | 0.014112 | 0 | 0 | 0 | 2/3 |
| Synthetic warm | generated-30000 | startup | 1 | kujo find | 0.003400 | 0.002000 | 0.002431 | 0 | 0 | 0 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.073215 | -0.019000 | — | 12 | 0 | -1336 | 1/3 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 0.816200 | -0.710000 | — | -6 | 0 | -1496 | 1/3 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.180054 | -0.246000 | — | 21 | -4 | -1000 | 1/3 |
| Production warm | linux-6.12 | metadata | 1 | Kujo fd | 0.703442 | 0.816000 | -0.016534 | 0 | 1 | 0 | 3/5 |
| Production warm | kubernetes-v1.32.0 | all | 8 | kujo find | 2.606367 | -2.837000 | — | -71 | -23 | 0 | 2/5 |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | kujo find | 6.909346 | -5.474000 | — | -33 | -9 | 0 | 1/5 |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 0.076097 | -5.204000 | — | -42 | -15 | 0 | 2/5 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 5.195028 | -1.539000 | 9.142028 | -4 | 0 | -1216 | 3/5 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 11.854189 | -2.483000 | 16.536083 | -9 | 0 | -1488 | 3/5 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 12.959536 | -3.630000 | 16.855430 | -16 | 0 | -1880 | 3/5 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 8.431283 | -2.059000 | 11.355739 | -2 | 0 | 592 | 1/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 0.072819 | -7.277000 | — | -17 | -9 | 1344 | 1/5 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 4.416211 | -4.957000 | — | -12 | -10 | -1080 | 3/5 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 4.429003 | -3.914000 | — | -16 | -11 | -1552 | 3/5 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 15.347317 | 1.002000 | 12.512317 | -11 | 0 | -1568 | 1/5 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 11.605861 | -0.581000 | 11.300861 | -18 | 0 | -2056 | 3/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 0.697420 | -2.535000 | 3.245420 | -8 | 0 | -1512 | 4/5 |
