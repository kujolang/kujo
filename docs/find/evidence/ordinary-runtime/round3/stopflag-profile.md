Run 50443520912. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 4 | 1 | 2 | 2 |
| cold | 8 | 24 | 24 | 22 | 3 |
| warm | 1 | 15 | 6 | 0 | 5 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.056606 | 0.051000 | 0.003671 | 0 | 0 | 0 | 0/3 |
| Synthetic warm | generated-30000 | extension | 1 | kujo find | 0.157598 | 0.156000 | 0.004010 | 0 | 0 | 0 | 1/3 |
| Synthetic warm | generated-30000 | extension | 1 | Kujo fd | 0.095905 | 0.099000 | -0.000601 | 0 | 0 | 0 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.127903 | -0.445000 | — | -9 | -2 | -1368 | 1/3 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.427931 | -0.269000 | — | -1 | -1 | -584 | 0/3 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 2.936556 | -0.100000 | — | 10 | -3 | -1008 | 0/3 |
| Synthetic cold | generated-30000 | default | 8 | Kujo fd | 2.050147 | -0.326000 | — | 6 | -4 | -1496 | 1/3 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.488449 | -0.720000 | — | 61 | 7 | -1112 | 1/3 |
| Million entries warm | generated-1000000 | default | 1 | kujo find | 70.235621 | -8.303000 | 76.277384 | -1 | 2 | 0 | 1/3 |
| Million entries warm | generated-1000000 | default | 1 | Kujo fd | 113.104204 | -7.334000 | 120.438204 | -1 | 0 | 0 | 1/3 |
| Million entries warm | generated-1000000 | extension | 1 | kujo find | 5.960452 | -20.099000 | 24.359579 | 2 | 1 | 0 | 1/3 |
| Production warm | linux-6.12 | default | 1 | kujo find | 0.162370 | -3.013000 | 3.577152 | 1 | 0 | 0 | 3/5 |
| Production warm | linux-6.12 | startup | 1 | kujo find | 6.470064 | -0.082000 | 6.625126 | 1 | 0 | 0 | 3/5 |
| Production warm | linux-6.12 | startup | 1 | Kujo fd | 0.043797 | -0.086000 | 0.173859 | 1 | 0 | 0 | 2/5 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 0.496209 | 0.505000 | 0.006718 | 0 | 1 | 0 | 0/5 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 0.713528 | 0.687000 | 0.013001 | 0 | 0 | 0 | 0/5 |
| Production warm | kubernetes-v1.32.0 | all | 1 | kujo find | 0.210578 | 0.215000 | 0.002781 | 0 | 0 | 0 | 2/5 |
| Production warm | kubernetes-v1.32.0 | all | 1 | Kujo fd | 0.363670 | 0.347000 | 0.003469 | 0 | 0 | 0 | 2/5 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | kujo find | 0.303779 | 0.290000 | 0.004451 | 0 | 0 | 0 | 0/5 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 0.706247 | 0.701000 | 0.008406 | 0 | 0 | 0 | 0/5 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 3.268320 | -2.940000 | 4.813320 | -8 | 0 | -1072 | 3/5 |
| Production cold | linux-6.12 | default | 8 | kujo find | 3.645942 | -2.609000 | — | -47 | -15 | -1600 | 2/5 |
| Production cold | linux-6.12 | all | 8 | kujo find | 0.838235 | -6.348000 | — | -38 | -6 | -1376 | 2/5 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 1.042954 | -5.462000 | — | -43 | -7 | -1800 | 2/5 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 5.626717 | -7.895000 | — | -37 | -1 | -1392 | 1/5 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 2.284831 | -7.360000 | — | -42 | -10 | -1816 | 2/5 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 0.102714 | -5.713000 | — | -68 | -6 | -1800 | 2/5 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 3.355158 | -6.417000 | — | -32 | -1 | -592 | 1/5 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 5.633841 | 0.694000 | 4.111617 | 8 | 0 | 1368 | 0/5 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 3.942991 | 2.208000 | 1.264183 | -1 | 0 | 600 | 1/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 5.590774 | 0.829000 | 4.958774 | -4 | 0 | -1208 | 0/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 3.910517 | -0.568000 | — | -23 | -2 | 1344 | 2/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.498603 | -1.276000 | — | -44 | -4 | 576 | 2/5 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 1.579576 | -3.283000 | — | -44 | 0 | -1800 | 2/5 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 1.684872 | -2.357000 | — | -28 | -1 | -1544 | 1/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1.702424 | -3.995000 | — | -20 | -1 | -1392 | 3/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 14.478312 | -4.048000 | — | -42 | 1 | -1816 | 1/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 8.336468 | -4.587000 | — | -36 | -18 | -1096 | 1/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 3.648052 | -2.396000 | — | -33 | 0 | -1376 | 3/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 2.297910 | -1.328000 | — | -37 | -4 | -1024 | 2/5 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 13.366151 | -4.957000 | — | -33 | -1 | -1800 | 1/5 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 0.326980 | -5.157000 | — | -24 | -4 | -1112 | 3/5 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 31.398426 | -4.820000 | — | -34 | -2 | -1544 | 0/5 |
