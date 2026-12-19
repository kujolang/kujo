Run 50526963696. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 12 | 11 | 12 | 0 |
| cold | 8 | 1 | 1 | 1 | 0 |
| warm | 1 | 1 | 1 | 0 | 0 |
| warm | 8 | 4 | 2 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | first | 8 | kujo find | 0.009566 | 0.001000 | — | 0 | 0 | 0 | 1/3 |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 0.021611 | 0.003000 | — | 0 | 0 | 0 | 1/3 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 0.194793 | -0.013000 | 0.269954 | -5 | 0 | -960 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.019780 | -0.416000 | — | -4 | 0 | -1352 | 1/3 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.321938 | -0.185000 | 0.162938 | -7 | 0 | -976 | 1/3 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 4.571092 | -0.927000 | 5.496868 | -7 | 0 | -1488 | 1/3 |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 0.643100 | -1.799000 | 2.484876 | -14 | 0 | -1848 | 2/3 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 0.333772 | -1.266000 | — | -9 | 0 | -1488 | 2/3 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 0.132055 | -1.432000 | — | -15 | 0 | -1848 | 2/3 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 94.621298 | -58.029000 | — | -124 | -131 | 0 | 1/3 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 87.819522 | -51.796000 | — | -135 | -109 | 0 | 1/3 |
| Production warm | kubernetes-v1.32.0 | all | 1 | kujo find | 4.749578 | -2.062000 | 5.030578 | 10 | 1 | 0 | 1/5 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 1.557159 | -9.575000 | 10.721913 | -9 | -1 | -1208 | 3/5 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1.543646 | -6.847000 | 8.631400 | -16 | 0 | -1568 | 4/5 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 12.138584 | -2.802000 | 14.740584 | -6 | 0 | -1464 | 1/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 0.219177 | -2.816000 | 3.030959 | -4 | 0 | -1208 | 3/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 6.757428 | -1.657000 | 7.289210 | -11 | 0 | -1568 | 1/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 16.620019 | 1.377000 | 15.243019 | -7 | 0 | -1496 | 1/5 |
