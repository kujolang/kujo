Run 50527091552 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 42 | 44 | 0 | 2 | 0 | 28 |
| kujo find | warm | 8 | 44 | 43 | 43 | 0 | 0 | 1 | 10 |
| kujo find | cold | 1 | 40 | 31 | 34 | 1 | 4 | 5 | 14 |
| kujo find | cold | 8 | 40 | 34 | 32 | 2 | 0 | 6 | 17 |
| Kujo fd | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 17 |
| Kujo fd | warm | 8 | 44 | 43 | 43 | 0 | 0 | 1 | 18 |
| Kujo fd | cold | 1 | 40 | 31 | 30 | 6 | 5 | 4 | 21 |
| Kujo fd | cold | 8 | 40 | 39 | 34 | 5 | 0 | 1 | 20 |
| Total |  |  | 336 | 307 | 304 | 14 | 11 | 18 | 145 |

Every loss from run 50462045349 revisited on run 50527091552. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | -0.068790 | 0.007493 | loss | no |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | -0.103825 | -0.116919 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | -0.701929 | -1.633552 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | -1.829297 | -1.778383 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | -1.175110 | -0.732529 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | -0.085062 | -0.478247 | win | no |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | -6.982352 | -2.283243 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | -6.207663 | -10.042184 | win | no |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | 0.674529 | 0.502868 | loss | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | 2.397341 | -0.572106 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -25.532076 | -25.747682 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -26.880836 | -26.575576 | win | no |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | -0.063489 | -0.081392 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | -12.002080 | 9.381718 | loss | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | 6.684423 | -9.043123 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | -20.587117 | -14.430075 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | -16.410944 | 1.935037 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | -2.587321 | 6.847533 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | 3.841455 | -9.087320 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | -5.479627 | -0.420617 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | -1.637537 | -13.826086 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | 1.258030 | -6.628722 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | -0.605528 | -8.498523 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | 9.461100 | -15.851689 | win | no |
