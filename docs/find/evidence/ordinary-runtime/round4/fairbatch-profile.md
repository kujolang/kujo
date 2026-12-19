Run 50495476696. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 17 | 15 | 16 | 1 |
| cold | 8 | 5 | 5 | 4 | 1 |
| warm | 1 | 2 | 1 | 0 | 0 |
| warm | 8 | 5 | 5 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | extension | 1 | kujo find | 0.033107 | 0.017000 | 0.016107 | 0 | 0 | 0 | 1/3 |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.010355 | -0.062000 | — | -1 | 2 | 0 | 1/3 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.094097 | -0.292000 | — | -6 | 0 | -1232 | 2/3 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.249460 | -0.388000 | — | -13 | 0 | -1600 | 2/3 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.356967 | -0.192000 | — | -7 | 3 | -736 | 0/3 |
| Synthetic cold | generated-30000 | traversal-only | 1 | kujo find | 0.302183 | -0.753000 | 1.646029 | -8 | 0 | -1504 | 1/3 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.007901 | -0.647000 | — | 7 | -8 | -752 | 1/3 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 4.471565 | -55.327000 | — | -116 | -72 | 0 | 2/3 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 4.366574 | -55.540000 | — | -123 | -67 | 0 | 2/3 |
| Production warm | linux-6.12 | startup | 8 | kujo find | 0.001969 | -0.005000 | — | 0 | 0 | 0 | 3/5 |
| Production warm | kubernetes-v1.32.0 | all | 8 | kujo find | 2.178520 | -5.178000 | — | -70 | -29 | 0 | 1/5 |
| Production warm | kubernetes-v1.32.0 | all | 8 | Kujo fd | 0.253424 | -4.934000 | — | -68 | -21 | 0 | 1/5 |
| Production cold | linux-6.12 | all | 1 | kujo find | 20.986614 | 0.621000 | 18.722614 | -6 | 0 | -1232 | 2/5 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 17.450480 | -2.330000 | 16.361480 | -13 | 0 | -1600 | 2/5 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 17.615187 | -2.514000 | 23.110187 | -3 | 0 | -1192 | 0/5 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 2.188671 | -4.764000 | 5.607671 | -6 | 0 | -1216 | 2/5 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 1.479602 | -4.867000 | 5.827602 | -13 | 0 | -1616 | 2/5 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 0.240673 | -7.972000 | — | -53 | -21 | -1088 | 2/5 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 1.021856 | -7.160000 | — | -61 | -10 | -1536 | 3/5 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 4.269698 | -3.961000 | 8.559698 | -2 | 1 | 848 | 2/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1.717559 | -2.221000 | 2.879559 | -13 | 0 | -1600 | 3/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 18.117364 | -0.039000 | 18.641364 | -4 | 0 | -1208 | 2/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 3.887508 | 0.450000 | 3.437508 | -13 | 0 | -1600 | 1/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 7.157857 | -4.580000 | 11.259333 | -3 | 0 | -1000 | 2/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 0.772302 | -0.102000 | — | -4 | 0 | -1232 | 3/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 18.832326 | -4.427000 | 21.347603 | -8 | 0 | -1504 | 4/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 17.365075 | -3.137000 | 21.693213 | -15 | 0 | -1872 | 2/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 1.041740 | -7.028000 | — | -44 | -26 | 824 | 1/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 0.232073 | -1.830000 | 1.828073 | -3 | 0 | -1192 | 3/5 |
