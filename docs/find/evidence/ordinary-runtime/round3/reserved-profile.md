Run 50462045349. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 11 | 10 | 11 | 0 |
| cold | 8 | 8 | 7 | 6 | 0 |
| warm | 1 | 2 | 0 | 0 | 0 |
| warm | 8 | 3 | 2 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | 0.035000 | 0.005183 | 0 | 0 | 0 | 1/3 |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | 0.107000 | 0.046490 | 0 | 1 | 0 | 1/3 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | -0.172000 | — | -7 | 0 | -1496 | 2/3 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | -0.306000 | — | -13 | 0 | -1840 | 1/3 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | -0.251000 | — | -14 | 0 | -1000 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | 0.083000 | — | 6 | -1 | -1344 | 2/3 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | -0.976000 | — | -12 | 0 | -1840 | 1/3 |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | -0.755000 | 6.177307 | -14 | 0 | -1856 | 2/3 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | -1.878000 | — | 47 | -3 | -1344 | 2/3 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | -1.391000 | — | 46 | 1 | -1080 | 1/3 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -54.341000 | — | -136 | -50 | 0 | 1/3 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -60.764000 | — | -144 | -59 | 0 | 2/3 |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | 0.029000 | — | 0 | 0 | 0 | 2/5 |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | -2.977000 | 37.133112 | -6 | -1 | -1496 | 2/5 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | -9.897000 | 12.354187 | -12 | 0 | -1864 | 3/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | -0.084000 | 9.123013 | -7 | 0 | -1496 | 1/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | 0.491000 | 3.815032 | -14 | 0 | -1840 | 2/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | -0.497000 | — | -7 | 0 | -1496 | 1/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | -0.587000 | — | -11 | 0 | -1840 | 3/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | -6.738000 | — | -15 | -8 | 1344 | 1/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | -7.977000 | — | -32 | -13 | 576 | 1/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | -6.359000 | — | -41 | -14 | -1808 | 3/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | -2.824000 | — | -28 | -10 | -1792 | 3/5 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | -0.722000 | 14.774001 | -18 | 0 | -2040 | 3/5 |
