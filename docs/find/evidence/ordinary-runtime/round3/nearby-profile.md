Run 50455815539. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 12 | 8 | 12 | 2 |
| cold | 8 | 3 | 3 | 3 | 1 |
| warm | 1 | 3 | 2 | 0 | 1 |
| warm | 8 | 2 | 1 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.026625 | 0.026000 | -0.001182 | 0 | 0 | 0 | 0/3 |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.001257 | -0.058000 | — | 0 | 0 | 0 | 2/3 |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.018845 | -0.055000 | — | 0 | 0 | 0 | 1/3 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 0.210950 | -0.015000 | 0.248950 | -4 | 0 | -968 | 0/3 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.407305 | -0.479000 | — | -6 | 0 | -1488 | 0/3 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.015633 | -0.524000 | — | -12 | 0 | -1840 | 1/3 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.477289 | -0.233000 | — | -9 | -3 | -984 | 0/3 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 0.016465 | -0.036000 | — | 5 | 1 | -1056 | 2/3 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.225367 | 0.093000 | 0.137605 | -5 | 0 | -976 | 1/3 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.146112 | -0.446000 | — | 17 | -2 | -1000 | 1/3 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 0.089556 | -57.679000 | — | -214 | -95 | 0 | 2/3 |
| Production warm | kubernetes-v1.32.0 | first | 8 | Kujo fd | 0.054576 | 0.061000 | — | 0 | 0 | 0 | 1/5 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 3.859023 | -1.211000 | 5.672023 | -15 | 0 | -1872 | 2/5 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1.536029 | -3.168000 | — | -9 | 0 | -1496 | 2/5 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 3.470127 | -3.476000 | — | -15 | -1 | -1848 | 3/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1.180081 | -1.034000 | 2.635081 | -13 | 0 | -1848 | 3/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 4.467503 | 0.851000 | — | -4 | 0 | -1496 | 1/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 3.994658 | 0.142000 | — | -9 | 0 | -1848 | 2/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 3.850333 | 0.806000 | 2.813333 | -12 | 0 | -1352 | 1/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 1.085203 | -0.093000 | 1.178203 | -3 | 0 | -960 | 2/5 |
