Run 50502116070. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 13 | 12 | 13 | 1 |
| cold | 8 | 3 | 3 | 3 | 0 |
| warm | 1 | 1 | 1 | 0 | 0 |
| warm | 8 | 3 | 3 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.853300 | -0.095000 | — | -5 | 0 | -1472 | 1/3 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.723848 | -0.081000 | — | -11 | 0 | -1840 | 0/3 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.250937 | -0.053000 | — | 3 | -2 | -984 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.361015 | -0.359000 | — | 0 | -1 | -1792 | 1/3 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 0.440969 | -0.879000 | 1.319969 | -13 | 0 | -1856 | 1/3 |
| Synthetic cold | generated-30000 | regex | 1 | Kujo fd | 2.272771 | -1.536000 | 3.808771 | -14 | 0 | -1872 | 2/3 |
| Synthetic cold | generated-30000 | metadata | 1 | Kujo fd | 0.673131 | -0.358000 | 0.362163 | -12 | 0 | -1576 | 1/3 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 3.200164 | -0.649000 | — | -7 | 0 | -1488 | 2/3 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 4.516663 | -0.089000 | — | -12 | 0 | -1856 | 2/3 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.012737 | -0.638000 | — | 9 | -10 | -1008 | 1/3 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 103.192458 | -57.350000 | — | -123 | -94 | 0 | 1/3 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 102.867909 | -56.218000 | — | -130 | -79 | 0 | 1/3 |
| Production warm | linux-6.12 | first | 8 | Kujo fd | 0.004414 | -0.036000 | — | 0 | 0 | 0 | 2/5 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 3.224781 | -2.603000 | — | 3 | -1 | 0 | 2/5 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1.562167 | -4.377000 | 4.729167 | -15 | 0 | -1856 | 3/5 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 12.633613 | -0.419000 | 10.991613 | -7 | 0 | -1464 | 1/5 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 3.181765 | 1.339000 | 2.725765 | -15 | 0 | -1856 | 1/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 6.354759 | -1.946000 | — | -12 | 0 | -1856 | 3/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 4.128152 | -0.942000 | 3.637121 | -14 | 0 | -1872 | 1/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 0.748651 | -1.540000 | 2.794966 | -13 | 0 | -1856 | 3/5 |
