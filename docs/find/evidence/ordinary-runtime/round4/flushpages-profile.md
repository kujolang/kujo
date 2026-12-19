Run 50519254092. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 23 | 23 | 23 | 7 |
| cold | 8 | 27 | 27 | 26 | 3 |
| warm | 1 | 2 | 2 | 0 | 0 |
| warm | 8 | 2 | 2 | 0 | 2 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 0.036315 | -0.169000 | — | 0 | -1 | 0 | 0/3 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 0.006440 | -0.097000 | — | 5 | 0 | 0 | 0/3 |
| Synthetic cold | kujo-source | default | 8 | Kujo fd | 4.153880 | -0.307000 | — | -14 | -1 | -1488 | 2/3 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 0.183428 | -0.477000 | — | -3 | 2 | -1064 | 1/3 |
| Synthetic cold | kujo-source | metadata | 8 | Kujo fd | 4.712543 | -0.548000 | — | -16 | 2 | -1512 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2.175493 | -0.260000 | — | -12 | -3 | -1352 | 0/3 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.051087 | -0.503000 | — | -26 | -4 | -1800 | 0/3 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 2.128252 | -0.388000 | 2.249252 | -6 | 0 | -968 | 2/3 |
| Synthetic cold | generated-30000 | default | 1 | Kujo fd | 72.534174 | -0.365000 | 72.822174 | -12 | 0 | -1480 | 0/3 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 55.630551 | -1.094000 | 56.863551 | -13 | -1 | -1848 | 1/3 |
| Synthetic cold | generated-30000 | regex | 1 | Kujo fd | 5.779472 | -2.459000 | 7.750472 | -14 | 0 | -1864 | 0/3 |
| Synthetic cold | generated-30000 | metadata | 1 | kujo find | 109.500675 | -5.421000 | 114.130675 | -6 | 0 | -1208 | 0/3 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 14.915962 | -0.919000 | — | -7 | 0 | -1488 | 1/3 |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 26.156485 | -2.304000 | 28.120485 | -14 | 0 | -1864 | 1/3 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.225630 | -2.188000 | — | 45 | 2 | -1352 | 2/3 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 5.534152 | -1.447000 | — | 38 | -3 | -1352 | 1/3 |
| Synthetic cold | generated-30000 | regex | 8 | kujo find | 18.921239 | -3.270000 | — | 39 | -2 | -1368 | 1/3 |
| Synthetic cold | generated-30000 | regex | 8 | Kujo fd | 6.508724 | -3.286000 | — | 55 | -7 | -1816 | 1/3 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 6.672052 | -2.896000 | — | 38 | 3 | -1368 | 1/3 |
| Synthetic cold | generated-30000 | traversal-only | 8 | Kujo fd | 13.552586 | -2.816000 | — | 37 | -1 | -1816 | 1/3 |
| Million entries warm | generated-1000000 | all | 1 | kujo find | 42.557164 | -41.757000 | 82.768586 | 11 | 1 | 0 | 1/3 |
| Production warm | linux-6.12 | startup | 1 | kujo find | 0.805101 | -0.017000 | 0.731101 | 1 | 0 | 0 | 2/5 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 93.586219 | -4.817000 | 98.284219 | -5 | 0 | -1464 | 1/5 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 423.751985 | -3.584000 | 424.662985 | -11 | 0 | -1848 | 1/5 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 87.340493 | -16.869000 | 102.337493 | -11 | 0 | -1568 | 3/5 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 180.860168 | -7.599000 | 187.559168 | -4 | 0 | -1496 | 2/5 |
| Production cold | linux-6.12 | all | 8 | kujo find | 10.783655 | -12.333000 | — | -31 | -2 | -1352 | 1/5 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 15.381484 | -12.711000 | — | -37 | -8 | -1800 | 1/5 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 46.254431 | -15.911000 | — | -46 | -1 | -1368 | 3/5 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 43.553891 | -15.542000 | — | -63 | -6 | -1816 | 3/5 |
| Production cold | linux-6.12 | metadata | 8 | kujo find | 28.219725 | -45.895000 | — | -49 | -157 | -1072 | 3/5 |
| Production cold | linux-6.12 | metadata | 8 | Kujo fd | 123.064130 | -43.033000 | — | -46 | -231 | -1520 | 0/5 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 2.881645 | -13.411000 | — | -44 | -3 | -1352 | 3/5 |
| Production cold | linux-6.12 | first | 8 | kujo find | 0.804468 | -0.241000 | — | -7 | 0 | -1504 | 3/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 21.178335 | -2.132000 | 24.820335 | -5 | 0 | -1488 | 0/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 87.559806 | -2.694000 | 90.112806 | -15 | 0 | -1848 | 2/5 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 6.434234 | -4.025000 | 11.169234 | -6 | 0 | -1464 | 3/5 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 21.702403 | -3.522000 | 25.934403 | -14 | 0 | -1864 | 2/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 188.549494 | -7.116000 | 193.970494 | -4 | 0 | -1208 | 1/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 308.624307 | -7.918000 | 314.315307 | -12 | 1 | -1568 | 1/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 41.571254 | -3.582000 | 44.254254 | -4 | 0 | -1496 | 3/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 244.542536 | -4.021000 | 248.563536 | -12 | 0 | -1864 | 0/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 21.866440 | -9.251000 | — | -21 | -3 | 1360 | 2/5 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 0.806858 | -6.559000 | — | -23 | -7 | -1352 | 2/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 11.283629 | -8.684000 | — | -37 | 3 | -1816 | 2/5 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 284.874611 | -4.331000 | 288.804611 | -12 | 0 | -1568 | 1/5 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 108.444356 | -4.205000 | 111.036356 | -18 | 0 | -2048 | 1/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 89.502764 | -3.427000 | 93.192764 | -7 | 0 | -1488 | 0/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 50.127982 | -2.661000 | 53.847982 | -14 | 0 | -1848 | 0/5 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 13.933196 | -9.933000 | — | -18 | -2 | -1352 | 3/5 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 40.642106 | -10.054000 | — | -33 | -5 | -1800 | 2/5 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 27.430075 | -10.669000 | — | -32 | 6 | -1800 | 1/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 27.577660 | -11.033000 | — | -15 | -3 | -1368 | 2/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 9.555538 | -9.829000 | — | -30 | -7 | -1816 | 2/5 |
