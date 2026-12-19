Run 50495541109. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 18 | 15 | 18 | 1 |
| cold | 8 | 5 | 5 | 5 | 0 |
| warm | 1 | 3 | 3 | 0 | 1 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | Kujo fd | 0.772729 | -0.432000 | — | -12 | 1 | -1496 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.104252 | -0.292000 | — | 9 | -1 | -1320 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.232512 | -0.404000 | — | -4 | -2 | -1800 | 1/3 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 0.870155 | -1.092000 | 1.962155 | -8 | 0 | -1496 | 2/3 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 1.090434 | -1.138000 | 2.160926 | -7 | 0 | -1472 | 0/3 |
| Synthetic cold | generated-30000 | regex | 1 | Kujo fd | 0.381747 | -1.228000 | 1.735239 | -15 | 0 | -1872 | 1/3 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.004274 | -1.680000 | — | 37 | -5 | -1336 | 2/3 |
| Synthetic cold | generated-30000 | regex | 8 | kujo find | 0.608834 | -2.914000 | — | 34 | -6 | -1352 | 1/3 |
| Production warm | linux-6.12 | startup | 1 | kujo find | 0.005816 | -0.003000 | -0.000872 | 0 | 0 | 0 | 3/5 |
| Production warm | kubernetes-v1.32.0 | all | 1 | kujo find | 4.670208 | -1.223000 | 6.071902 | 4 | -1 | 0 | 0/5 |
| Production warm | kubernetes-v1.32.0 | all | 1 | Kujo fd | 2.130181 | -1.280000 | 2.748442 | 4 | -1 | 0 | 1/5 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 32.466536 | -2.696000 | 34.839536 | -5 | 0 | -1216 | 3/5 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1.327882 | -2.999000 | 4.314882 | -12 | 0 | -1600 | 4/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 10.002391 | -0.003000 | 11.989391 | -8 | 0 | -1496 | 1/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1.011059 | -0.645000 | 3.979059 | -14 | 0 | -1856 | 2/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 4.203241 | 0.874000 | 2.431241 | -6 | 0 | -1216 | 1/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 10.315086 | 0.862000 | 8.555086 | -13 | 0 | -1600 | 3/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 6.750378 | -5.405000 | 12.748378 | -5 | 0 | -1216 | 3/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 4.904015 | -5.115000 | 10.019015 | -11 | 0 | -1576 | 3/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 0.061851 | -2.006000 | — | -12 | 0 | -1856 | 2/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 24.752476 | -2.470000 | 27.183973 | -8 | 0 | -1504 | 1/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 13.666111 | -1.932000 | 17.305518 | -15 | 0 | -1872 | 2/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 0.302075 | -2.317000 | 0.574075 | -14 | 0 | -1856 | 3/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1.653946 | -0.796000 | 1.930946 | -13 | 0 | -1600 | 1/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 9.566117 | 0.410000 | 9.128117 | -8 | 0 | -1504 | 2/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 3.615361 | -1.549000 | 4.802361 | -15 | 0 | -1872 | 2/5 |
