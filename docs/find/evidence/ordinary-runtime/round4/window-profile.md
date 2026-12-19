Run 50535763654. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 16 | 13 | 14 | 2 |
| cold | 8 | 22 | 22 | 21 | 2 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2.227105 | -0.251000 | — | -10 | -1 | -968 | 1/3 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 0.590054 | -0.287000 | — | 1 | -1 | -1064 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.656167 | -0.055000 | — | -2 | -3 | -1344 | 0/3 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.954226 | -0.577000 | 1.445939 | -5 | 0 | -960 | 1/3 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 4.884824 | -1.021000 | 7.648824 | -13 | 0 | -1848 | 1/3 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 4.432167 | -2.298000 | 7.606167 | -5 | 0 | -1456 | 0/3 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 6.744892 | -2.384000 | — | -6 | 0 | -1480 | 0/3 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.791049 | -1.281000 | — | 10 | -6 | -984 | 1/3 |
| Synthetic cold | generated-30000 | sorted | 8 | Kujo fd | 1.750632 | -2.992000 | — | 27 | 18 | -1800 | 1/3 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.379497 | -4.013000 | — | 54 | 0 | -1368 | 1/3 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 13.251789 | 9.686000 | 4.418208 | -17 | 0 | -2048 | 2/5 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 16.075759 | -13.173000 | — | -45 | -2 | -1352 | 0/5 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 2.548255 | -13.095000 | — | -44 | 4 | -1800 | 1/5 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 4.382655 | -21.535000 | — | -44 | -27 | -1368 | 1/5 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 5.259654 | -23.668000 | — | -52 | -25 | -1816 | 1/5 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 15.957876 | -19.324000 | — | -29 | -14 | -1352 | 2/5 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 4.029642 | -16.998000 | — | -44 | -8 | -1800 | 2/5 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 10.994991 | -16.253000 | — | -25 | 7 | -1368 | 1/5 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 4.890152 | -18.005000 | — | -44 | -4 | -1816 | 2/5 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 6.332388 | -1.687000 | 17.374707 | 8 | 0 | 1400 | 2/5 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 11.923724 | -5.044000 | 25.018202 | 0 | 1 | 600 | 2/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 14.811225 | -11.399000 | 21.926225 | -6 | 0 | -1480 | 2/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 3.438798 | -12.197000 | 12.257798 | -13 | 0 | -1848 | 2/5 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 32.298661 | 3.920000 | 21.616623 | -5 | 0 | -1456 | 1/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 3.928966 | -1.491000 | 5.979176 | -10 | 0 | -1568 | 2/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 23.689491 | 7.384000 | — | -6 | -1 | -1480 | 1/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 1.871995 | -9.818000 | — | -12 | -1 | -1848 | 1/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 3.348842 | -18.538000 | — | -26 | -9 | 1376 | 3/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 14.107027 | -18.361000 | — | -34 | -34 | -1072 | 1/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 7.778004 | -21.157000 | — | -39 | -36 | -1520 | 1/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | kujo find | 0.922596 | -10.353000 | — | -13 | -9 | -1368 | 3/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 4.897158 | -0.593000 | 8.138447 | -13 | 0 | -1848 | 2/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 19.833336 | -7.053000 | 26.390477 | -6 | 0 | -1488 | 2/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 3.725600 | -10.320000 | 14.525793 | -14 | 0 | -1864 | 2/5 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 2.077517 | -10.311000 | — | -36 | -29 | -1352 | 4/5 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 2.198500 | -11.561000 | — | -25 | -11 | -1352 | 1/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 3.569284 | -11.403000 | — | -19 | -18 | -1368 | 3/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 0.670794 | -12.356000 | — | -33 | -20 | -1816 | 2/5 |
