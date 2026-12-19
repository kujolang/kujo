Run 50502254872. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 10 | 7 | 10 | 0 |
| cold | 8 | 15 | 15 | 15 | 0 |
| warm | 1 | 3 | 3 | 0 | 1 |
| warm | 8 | 1 | 1 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | generated-30000 | sorted | 8 | Kujo fd | 0.479589 | -3.345000 | — | -12 | -8 | 0 | 1/3 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.982923 | 0.353000 | 1.222527 | -5 | 0 | -968 | 1/3 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 0.455299 | -0.173000 | -0.871701 | -6 | 0 | -1480 | 2/3 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1.866140 | -1.475000 | — | -6 | 0 | -1480 | 1/3 |
| Synthetic cold | generated-30000 | all | 8 | Kujo fd | 2.798891 | -3.400000 | — | 43 | -9 | -1808 | 1/3 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.213769 | -2.545000 | — | 55 | -7 | -1352 | 2/3 |
| Million entries warm | generated-1000000 | default | 1 | kujo find | 13.781518 | -7.982000 | 16.386518 | 3 | 1 | 0 | 2/3 |
| Million entries warm | generated-1000000 | default | 1 | Kujo fd | 19.323467 | -9.400000 | 28.723467 | 1 | 2 | 0 | 1/3 |
| Production warm | linux-6.12 | extension | 1 | kujo find | 4.127853 | -1.774000 | 2.905604 | 0 | 0 | 0 | 0/5 |
| Production cold | linux-6.12 | default | 1 | kujo find | 7.425822 | -3.746000 | 14.816238 | -12 | 0 | -1568 | 3/5 |
| Production cold | linux-6.12 | all | 1 | kujo find | 0.998699 | 3.501000 | 5.896764 | -5 | 0 | -1480 | 1/5 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 3.072685 | -0.506000 | 6.707752 | -5 | -1 | -1488 | 2/5 |
| Production cold | linux-6.12 | default | 8 | kujo find | 23.133486 | -14.925000 | — | -62 | -13 | -1592 | 1/5 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 0.599415 | -14.730000 | — | -71 | -21 | -2080 | 2/5 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 1.735609 | -14.089000 | — | -46 | 0 | -1352 | 2/5 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 1.924650 | -17.056000 | — | -56 | -9 | -1808 | 2/5 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 7.443743 | -18.123000 | — | -33 | -12 | -1368 | 2/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 2.304984 | 4.981000 | -6.855877 | -13 | 0 | -1856 | 3/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 9.284306 | -3.474000 | 6.458813 | -7 | 0 | -1488 | 1/5 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 26.301254 | -9.066000 | — | -11 | 5 | -1352 | 1/5 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 36.691115 | -9.773000 | — | -21 | 4 | -1808 | 2/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 13.244490 | -16.245000 | — | -20 | -9 | -1072 | 1/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 15.672549 | -16.734000 | — | -34 | -36 | -1528 | 2/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 5.629704 | -10.756000 | — | -12 | 3 | -1352 | 1/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.776922 | -10.981000 | — | -30 | 20 | -1808 | 2/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 8.444435 | -7.418000 | — | -27 | -11 | -1824 | 3/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 1.987075 | -3.115000 | 7.118075 | -5 | 0 | -1456 | 2/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 7.082512 | -3.757000 | 11.845512 | -13 | 0 | -1856 | 1/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 2.086117 | -7.693000 | — | -40 | -6 | -1824 | 2/5 |
