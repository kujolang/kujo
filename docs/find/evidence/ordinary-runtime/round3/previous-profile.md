Run 50436715506. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 15 | 15 | 15 | 0 |
| cold | 8 | 8 | 7 | 6 | 4 |
| warm | 1 | 3 | 3 | 0 | 1 |
| warm | 8 | 3 | 2 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.022000 | -0.025000 | — | 0 | -1 | 0 | 1/3 |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.042500 | -0.008000 | — | 0 | -1 | 0 | 0/3 |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 0.015125 | 0.007000 | — | 0 | 0 | 0 | 1/3 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.568648 | -0.463000 | — | -14 | 0 | -1848 | 1/3 |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.056081 | -0.074000 | — | -1 | 1 | -1088 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.009829 | 0.052000 | — | -6 | 0 | -1360 | 1/3 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.360112 | -0.017000 | — | 3 | -2 | -584 | 0/3 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.226070 | -0.026000 | 0.231698 | -6 | 0 | -984 | 1/3 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.079181 | -2.381000 | — | 51 | 9 | -1104 | 0/3 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.863664 | -1.834000 | — | 79 | -4 | -592 | 0/3 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 5.251013 | -57.293000 | — | -75 | -49 | 0 | 2/3 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 5.039045 | -57.290000 | — | -99 | -54 | 0 | 2/3 |
| Production warm | linux-6.12 | extension | 1 | kujo find | 0.118708 | -1.631000 | 0.127306 | 1 | -1 | 0 | 3/5 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 9.923195 | -0.645000 | 6.587195 | -19 | 0 | -2040 | 2/5 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 10.349713 | -2.171000 | 11.570713 | -12 | -1 | -1848 | 2/5 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 25.168547 | -1.640000 | 23.890560 | -4 | 0 | -1208 | 2/5 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 8.396076 | -3.394000 | 16.972066 | -6 | 0 | -1472 | 1/5 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 0.819544 | -3.573000 | 7.882109 | -15 | 0 | -1864 | 2/5 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 10.332249 | -8.300000 | 16.523249 | -9 | -1 | -1208 | 2/5 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 0.554505 | -6.518000 | — | -5 | 0 | -1488 | 3/5 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 11.576497 | -4.565000 | — | -13 | 0 | -1848 | 2/5 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 3.361906 | -7.442000 | 5.246213 | -11 | 0 | -1080 | 3/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 5.095188 | -0.279000 | 1.530188 | -6 | 0 | -1488 | 1/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 19.261131 | -1.465000 | 16.110131 | -4 | 0 | -1208 | 2/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 0.247229 | -1.764000 | — | -16 | 0 | -1848 | 3/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 3.574320 | -3.939000 | 6.367320 | -3 | 0 | -696 | 2/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.348473 | -7.684000 | — | -9 | -10 | 1344 | 0/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.356177 | -9.559000 | — | -20 | -10 | 568 | 2/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 0.049426 | -6.166000 | — | -19 | -14 | -1384 | 3/5 |
