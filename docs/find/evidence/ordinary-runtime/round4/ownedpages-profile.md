Run 50527091552. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 18 | 12 | 18 | 0 |
| cold | 8 | 7 | 7 | 7 | 0 |
| warm | 1 | 2 | 1 | 0 | 0 |
| warm | 8 | 2 | 2 | 0 | 1 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.007493 | -0.055000 | 0.005502 | 0 | 0 | 0 | 1/3 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 0.123300 | -0.135000 | — | 8 | -2 | 0 | 0/3 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 0.058328 | -0.162000 | — | 12 | -2 | 0 | 1/3 |
| Synthetic cold | generated-30000 | extension | 1 | kujo find | 2.625093 | -3.211000 | 5.812898 | -6 | 0 | -1464 | 1/3 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 1.101236 | -3.115000 | 4.193041 | -13 | 0 | -1848 | 2/3 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.502868 | -3.716000 | — | 62 | -8 | -1360 | 1/3 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.382204 | -2.602000 | — | 67 | 0 | -1376 | 1/3 |
| Production warm | kubernetes-v1.32.0 | all | 1 | kujo find | 0.119924 | 0.094000 | 0.019997 | 0 | 1 | 0 | 4/5 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 15.129867 | 6.468000 | 4.821963 | -19 | 0 | -2048 | 2/5 |
| Production cold | linux-6.12 | all | 1 | kujo find | 9.381718 | -0.082000 | 9.414052 | -8 | -1 | -1488 | 2/5 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 4.158372 | 6.811000 | 2.636233 | -14 | -1 | -1848 | 3/5 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 14.099504 | -2.865000 | 18.087042 | -7 | 0 | -1464 | 2/5 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 15.941401 | -4.364000 | 20.958939 | -13 | 0 | -1848 | 1/5 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 16.722733 | 4.959000 | 10.246866 | -7 | 0 | -1464 | 2/5 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 9.508784 | -11.419000 | — | -47 | 17 | -2072 | 3/5 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 1.500303 | -21.721000 | — | -54 | -3 | -1376 | 2/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1.935037 | 8.399000 | -9.099963 | -13 | -1 | -1848 | 2/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 0.211303 | 2.135000 | 1.055154 | -5 | 0 | -1464 | 3/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 5.109632 | -3.857000 | 15.281018 | -3 | 1 | -1208 | 1/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 0.125474 | -13.134000 | -6.185104 | -10 | 1 | -1568 | 3/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 6.847533 | 5.559000 | — | -6 | 0 | -1488 | 2/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 0.910182 | -0.438000 | -7.979508 | -7 | 0 | -1496 | 4/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 6.599841 | -2.669000 | 2.545841 | -14 | 1 | -1864 | 4/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 7.597441 | -11.376000 | — | -20 | 1 | -1376 | 3/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 0.889801 | -20.755000 | — | -29 | -53 | -1080 | 2/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 5.581847 | -6.765000 | — | -31 | 2 | -1360 | 2/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 20.625066 | -2.537000 | 20.512056 | -6 | 0 | -1464 | 1/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1.833410 | -4.112000 | 7.676044 | -13 | 0 | -1848 | 3/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 19.743467 | -0.405000 | 21.164467 | -14 | 0 | -1864 | 2/5 |
