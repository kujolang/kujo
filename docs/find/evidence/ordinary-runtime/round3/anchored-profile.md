Run 50455751887. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 9 | 9 | 9 | 0 |
| cold | 8 | 12 | 12 | 12 | 0 |
| warm | 1 | 1 | 1 | 0 | 0 |
| warm | 8 | 1 | 1 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 0.021151 | -0.168000 | — | -2 | 0 | 0 | 1/3 |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.099269 | -0.353000 | — | -7 | -1 | -848 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.834206 | -0.826000 | — | -19 | -3 | -1784 | 1/3 |
| Production warm | linux-6.12 | startup | 1 | kujo find | 0.047489 | -0.058000 | 0.105489 | -1 | 0 | 0 | 3/5 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2.892824 | -6.412000 | — | -9 | -1 | -1496 | 2/5 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 3.065815 | -8.211000 | 10.320815 | -14 | 0 | -1352 | 2/5 |
| Production cold | linux-6.12 | default | 8 | kujo find | 3.162705 | -9.122000 | — | -48 | -3 | -1600 | 2/5 |
| Production cold | linux-6.12 | all | 8 | kujo find | 0.541111 | -12.015000 | — | -36 | -5 | -1376 | 2/5 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 1.522504 | -10.941000 | — | -42 | -15 | -856 | 2/5 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 1.635666 | -10.053000 | — | -47 | -10 | -1280 | 1/5 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 4.768926 | -11.529000 | — | -43 | -7 | -1376 | 2/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.483158 | -1.963000 | 8.150158 | -13 | 0 | -1848 | 3/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 5.455905 | -2.119000 | 8.135905 | -3 | 0 | -960 | 3/5 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 4.022062 | -2.666000 | 6.452062 | -6 | 0 | -1224 | 2/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 4.728092 | -7.175000 | 11.361725 | -4 | 0 | -1216 | 2/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 6.215759 | -17.558000 | — | -19 | -25 | -1096 | 1/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 5.858351 | -17.675000 | — | -35 | -32 | -1512 | 2/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 5.267879 | -7.166000 | — | -20 | -2 | -1376 | 1/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 4.266152 | -3.363000 | 8.231614 | -7 | 0 | -1496 | 2/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 0.410479 | -3.409000 | 4.113941 | -13 | 0 | -1848 | 3/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 5.721230 | -4.140000 | 9.200098 | -6 | 0 | -1000 | 2/5 |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 3.903816 | -9.482000 | — | -32 | -8 | -2064 | 3/5 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 12.433466 | -8.102000 | — | -28 | -6 | -1792 | 2/5 |
