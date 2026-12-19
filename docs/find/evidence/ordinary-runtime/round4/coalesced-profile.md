Run 50510473723. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 16 | 11 | 15 | 2 |
| cold | 8 | 16 | 16 | 15 | 1 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.490493 | -0.265000 | — | -8 | -3 | -720 | 0/3 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 5.688867 | 1.777000 | 6.121879 | -5 | 0 | -1224 | 0/3 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 0.436413 | -2.729000 | -0.030643 | -12 | 0 | -1592 | 2/3 |
| Synthetic cold | generated-30000 | metadata | 1 | Kujo fd | 5.403357 | -6.196000 | 7.703357 | -7 | -1 | -1312 | 1/3 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.197518 | -1.129000 | — | 14 | -4 | -736 | 1/3 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.381002 | -3.620000 | — | 27 | -10 | -1112 | 1/3 |
| Synthetic cold | generated-30000 | traversal-only | 8 | Kujo fd | 1.766190 | -3.696000 | — | 18 | -5 | -1560 | 1/3 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2.085917 | -7.570000 | 4.662045 | -17 | 0 | -1792 | 2/5 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 0.930651 | -2.541000 | -5.514927 | -12 | 0 | -1592 | 2/5 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 4.827157 | -1.909000 | 12.254157 | -4 | 0 | -1200 | 3/5 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 11.941016 | 12.973000 | 24.099016 | -12 | 0 | -1592 | 1/5 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 7.039575 | -13.124000 | 38.686289 | -5 | 1 | -944 | 2/5 |
| Production cold | linux-6.12 | default | 8 | kujo find | 1.975009 | -14.169000 | — | -31 | 4 | -1336 | 3/5 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 12.233143 | -21.203000 | — | -33 | -18 | -1112 | 3/5 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 1.176357 | -20.762000 | — | -41 | -5 | -1560 | 2/5 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 6.322628 | -20.028000 | — | -26 | -8 | -1112 | 3/5 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 8.494036 | -7.016000 | 7.919305 | 1 | 0 | 608 | 2/5 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1.156958 | -3.929000 | -3.094064 | -13 | 0 | -1608 | 3/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 0.790541 | 7.946000 | — | -5 | 0 | -1224 | 3/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 17.608286 | 3.733000 | 10.821098 | -13 | 0 | -1608 | 3/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 7.739353 | -16.695000 | — | -12 | -8 | 1592 | 1/5 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1.845997 | -7.962000 | — | -33 | 9 | -1096 | 3/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1.472578 | -14.006000 | — | -17 | -5 | -1112 | 2/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 0.524109 | -22.293000 | — | -30 | -41 | -816 | 2/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 2.754534 | -9.788000 | — | -19 | -8 | -1096 | 3/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 26.191712 | 5.498000 | 12.457186 | -5 | 0 | -1224 | 0/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 3.913924 | -5.777000 | -7.808179 | -12 | 0 | -1592 | 3/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 10.118352 | -9.690000 | 22.695352 | -5 | 0 | -1232 | 2/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 30.361678 | -5.407000 | 38.049678 | -13 | 0 | -1608 | 1/5 |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 8.316052 | -11.446000 | — | -37 | 5 | -1336 | 1/5 |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 5.359071 | -11.708000 | — | -46 | 22 | -1816 | 1/5 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 11.068423 | -10.859000 | — | -19 | -2 | -1096 | 4/5 |
