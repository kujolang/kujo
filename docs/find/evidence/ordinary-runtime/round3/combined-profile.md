Run 50449520679. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 9 | 8 | 9 | 1 |
| cold | 8 | 10 | 10 | 9 | 6 |
| warm | 1 | 2 | 1 | 0 | 1 |
| warm | 8 | 3 | 3 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.003410 | 0.000000 | 0.006877 | 0 | 0 | 0 | 0/3 |
| Synthetic warm | generated-30000 | default | 8 | kujo find | 0.014436 | -0.454000 | — | 18 | -5 | 0 | 2/3 |
| Synthetic cold | kujo-source | extension | 1 | kujo find | 0.098600 | -0.079000 | -0.032400 | -2 | 0 | -952 | 1/3 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 0.180990 | -0.203000 | 0.386821 | 0 | 0 | -184 | 0/3 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.345816 | -0.008000 | — | -14 | -1 | -1000 | 0/3 |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.102103 | -0.014000 | — | -1 | -2 | -848 | 0/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.547337 | -0.113000 | — | 8 | 0 | -1352 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.395490 | -0.327000 | — | -6 | -1 | -1792 | 1/3 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.795618 | -0.049000 | — | 2 | -1 | -80 | 0/3 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.204265 | -0.377000 | 0.499733 | -5 | 0 | -984 | 1/3 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.323544 | -0.386000 | — | 6 | -1 | -1008 | 0/3 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.150574 | -0.651000 | — | 39 | 0 | -856 | 1/3 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.593399 | -1.565000 | — | 37 | -16 | -88 | 0/3 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 106.457949 | -54.380000 | — | -171 | -13 | 0 | 2/3 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 80.553385 | -54.206000 | — | -134 | -89 | 0 | 1/3 |
| Production warm | kubernetes-v1.32.0 | all | 1 | kujo find | 1.086231 | -1.285000 | 3.012059 | -1 | 1 | 0 | 4/5 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 9.861984 | 2.871000 | 6.901045 | -3 | 0 | -960 | 2/5 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 28.846616 | -5.794000 | 38.521546 | -6 | 0 | -1224 | 2/5 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1.003291 | -9.767000 | — | -47 | -30 | -88 | 4/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 4.893103 | -0.935000 | 5.569103 | -3 | 0 | -960 | 2/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 9.585897 | -1.757000 | 8.236378 | -13 | 0 | -1352 | 2/5 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1.379907 | -0.683000 | 1.237907 | -6 | 0 | -1224 | 2/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 0.117757 | -3.565000 | 3.717604 | -5 | 1 | -1216 | 2/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.186879 | -7.124000 | — | -5 | -34 | 1336 | 0/5 |
