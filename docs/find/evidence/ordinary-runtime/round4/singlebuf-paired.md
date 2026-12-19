Run 50487222068 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 29 |
| kujo find | warm | 8 | 44 | 43 | 43 | 1 | 1 | 0 | 29 |
| kujo find | cold | 1 | 40 | 25 | 26 | 5 | 6 | 9 | 21 |
| kujo find | cold | 8 | 40 | 28 | 24 | 10 | 6 | 6 | 26 |
| Kujo fd | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 19 |
| Kujo fd | warm | 8 | 44 | 44 | 43 | 1 | 0 | 0 | 21 |
| Kujo fd | cold | 1 | 40 | 30 | 29 | 5 | 4 | 6 | 26 |
| Kujo fd | cold | 8 | 40 | 25 | 26 | 5 | 6 | 9 | 28 |
| Total |  |  | 336 | 283 | 279 | 27 | 23 | 30 | 199 |

Every loss from run 50462045349 revisited on run 50487222068. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | -0.072638 | -0.011497 | win | no |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | -0.090807 | -0.123185 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | -0.596758 | -2.484776 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | -1.409549 | -1.193836 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | -124.387051 | -197.743728 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | -0.314874 | 3.045528 | loss | no |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | 770.118254 | -103.371118 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | 897.820707 | 191.088307 | loss | no |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | -5.290583 | -3.961595 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | -3.993353 | 51.611388 | loss | yes |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -83.885229 | 116.112031 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -81.910888 | -76.542020 | win | no |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | -0.077977 | -0.097798 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | 410.428914 | 85.940801 | loss | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | -112.340528 | -191.014438 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | -411.987686 | -455.552110 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | -276.879008 | -50.356040 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | -1048.991503 | -608.654912 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | -1928.898246 | -348.192640 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | -20.764525 | 9.523789 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | 27.885949 | 26.786232 | loss | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | 94.816374 | 63.418102 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | 24.549494 | 15.659519 | loss | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | 199.420475 | -0.676855 | win | no |
