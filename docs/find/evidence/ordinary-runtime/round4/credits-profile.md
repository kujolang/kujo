Run 50487073157. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 15 | 9 | 15 | 0 |
| cold | 8 | 30 | 30 | 29 | 4 |
| warm | 8 | 1 | 1 | 0 | 1 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 0.120525 | -0.169000 | — | 0 | 0 | 0 | 0/3 |
| Synthetic cold | kujo-source | extension | 1 | kujo find | 0.034033 | 0.016000 | 0.001033 | -1 | 0 | -1192 | 2/3 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.676291 | -0.353000 | — | -5 | 0 | -1480 | 2/3 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.085448 | -0.423000 | — | -7 | -1 | -968 | 2/3 |
| Synthetic cold | kujo-source | all | 8 | kujo find | 0.095102 | -0.259000 | — | -6 | -1 | -1336 | 1/3 |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.186579 | -0.223000 | — | -2 | -2 | -1056 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.986833 | -0.033000 | — | 9 | 3 | -1336 | 0/3 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 4.779798 | -1.032000 | 5.363798 | -6 | 0 | -1488 | 1/3 |
| Synthetic cold | generated-30000 | extension | 1 | kujo find | 1.000651 | -0.427000 | 1.427651 | -3 | -1 | -1208 | 2/3 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.527474 | -0.359000 | — | 9 | -10 | -736 | 1/3 |
| Synthetic cold | generated-30000 | default | 8 | Kujo fd | 0.158228 | -0.614000 | — | 9 | -2 | -1248 | 1/3 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.683139 | -1.939000 | — | 38 | -18 | -1072 | 1/3 |
| Synthetic cold | generated-30000 | sorted | 8 | kujo find | 2.659821 | -3.378000 | — | 32 | 19 | -1336 | 0/3 |
| Synthetic cold | generated-30000 | sorted | 8 | Kujo fd | 1.111853 | -5.342000 | — | -8 | -3 | -1792 | 2/3 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 8.784892 | 4.956000 | -0.115808 | -19 | 1 | -2040 | 2/5 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 4.967549 | -9.304000 | 16.881273 | -14 | -1 | -1856 | 3/5 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 5.262622 | -20.384000 | 21.977913 | -13 | -2 | -1560 | 4/5 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 1.848910 | 4.449000 | 0.143204 | -8 | 0 | -1504 | 3/5 |
| Production cold | linux-6.12 | default | 8 | kujo find | 7.915466 | -13.310000 | — | -24 | -6 | -1584 | 1/5 |
| Production cold | linux-6.12 | all | 8 | kujo find | 8.917719 | -18.461000 | — | -28 | -2 | -1336 | 1/5 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 10.970167 | -18.508000 | — | -39 | -23 | -1792 | 2/5 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 6.162185 | -21.704000 | — | -24 | -11 | -1352 | 2/5 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 0.490343 | -23.580000 | — | -34 | -25 | -1808 | 3/5 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 3.475689 | -21.410000 | — | -41 | -26 | -1792 | 3/5 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 6.007826 | -19.680000 | — | -38 | -14 | -1352 | 0/5 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1.665009 | 7.167000 | -8.009378 | -13 | 1 | -1840 | 2/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 4.926866 | 0.727000 | — | -7 | -1 | -1488 | 1/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 7.889190 | -0.873000 | — | -14 | -1 | -1840 | 2/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.576755 | -15.650000 | — | -30 | -7 | 1368 | 0/5 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1.540316 | -11.927000 | — | -23 | 18 | -1336 | 3/5 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 2.828419 | -9.653000 | — | -44 | 3 | -1792 | 3/5 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 8.117389 | -7.634000 | — | -23 | -7 | -1072 | 3/5 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 3.213363 | -7.959000 | — | -43 | 11 | -1536 | 2/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1.857493 | -11.163000 | — | -21 | -5 | -1352 | 2/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 4.522045 | -12.783000 | — | -27 | -14 | -1808 | 2/5 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 1.692757 | -13.939000 | 1.532934 | -10 | 1 | -1560 | 2/5 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 13.531073 | -4.568000 | 7.171347 | -18 | 0 | -2040 | 3/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 9.791872 | -0.345000 | 6.003078 | -13 | 0 | -1840 | 2/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 9.004342 | 6.022000 | -0.561831 | -12 | 0 | -1584 | 3/5 |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 1.512661 | -12.115000 | — | -26 | 12 | -1584 | 2/5 |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 1.455776 | -14.194000 | — | -38 | 1 | -2064 | 2/5 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 4.158175 | -13.441000 | — | -13 | -14 | -1336 | 2/5 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 3.185318 | -11.279000 | — | -32 | -6 | -1792 | 3/5 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 5.910694 | -9.914000 | — | -16 | -13 | -1072 | 2/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 1.044650 | -11.523000 | — | -14 | -4 | -1352 | 3/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1.029371 | -12.206000 | — | -31 | 7 | -1808 | 4/5 |
