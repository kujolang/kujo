Run 50443428013. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 18 | 14 | 16 | 5 |
| cold | 8 | 5 | 5 | 5 | 1 |
| warm | 1 | 1 | 0 | 0 | 1 |
| warm | 8 | 2 | 2 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.007824 | 0.004000 | — | -1 | 0 | 0 | 0/3 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.119116 | -0.022000 | — | -5 | 0 | -1488 | 1/3 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.131794 | -0.325000 | — | -13 | 0 | -1856 | 0/3 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 0.223093 | -0.189000 | 0.490093 | 1 | 0 | -184 | 2/3 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.400326 | -0.044000 | — | -4 | -2 | -1000 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 1.069221 | -0.423000 | — | -4 | 0 | -1352 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1.277181 | -0.434000 | — | -15 | -2 | -1792 | 0/3 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.207359 | -0.302000 | 0.407594 | -5 | 0 | -984 | 1/3 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 2.382101 | -0.199000 | — | -7 | 0 | -1496 | 0/3 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.191415 | -0.543000 | — | -15 | 0 | -1864 | 0/3 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 56.403269 | -57.267000 | — | -134 | -34 | 0 | 2/3 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 56.226214 | -56.962000 | — | -121 | -15 | 0 | 2/3 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 3.771760 | -5.692000 | 2.137760 | -19 | 0 | -2064 | 3/5 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 25.561071 | -0.589000 | — | -8 | 0 | -1496 | 0/5 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 19.460055 | 0.582000 | — | -14 | 1 | -1864 | 0/5 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 0.194198 | -10.211000 | — | -47 | -30 | -536 | 3/5 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 6.430139 | -2.840000 | 9.183139 | 8 | 1 | 1360 | 2/5 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 7.524856 | -2.978000 | 7.987856 | -3 | 0 | 584 | 1/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 5.413184 | 0.336000 | 6.196184 | -12 | 0 | -1352 | 3/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 2.009178 | -1.411000 | — | -9 | 0 | -1496 | 3/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 3.201748 | -0.990000 | — | -13 | 0 | -1864 | 3/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 8.411867 | -2.029000 | 9.871922 | 0 | 0 | -192 | 1/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 0.227688 | -5.565000 | — | -29 | 3 | -1136 | 2/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 6.982193 | 0.377000 | 5.377193 | -7 | 0 | -1496 | 1/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 14.131615 | 1.176000 | 11.181615 | -14 | 0 | -1864 | 2/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 0.489881 | -1.500000 | 5.794881 | -12 | 0 | -1352 | 4/5 |
