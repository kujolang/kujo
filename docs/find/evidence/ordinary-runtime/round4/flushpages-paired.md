Run 50519254092 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 42 | 44 | 0 | 2 | 0 | 23 |
| kujo find | warm | 8 | 44 | 43 | 43 | 0 | 0 | 1 | 27 |
| kujo find | cold | 1 | 40 | 29 | 29 | 5 | 5 | 6 | 24 |
| kujo find | cold | 8 | 40 | 25 | 28 | 5 | 8 | 7 | 25 |
| Kujo fd | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 21 |
| Kujo fd | warm | 8 | 44 | 43 | 44 | 0 | 1 | 0 | 12 |
| Kujo fd | cold | 1 | 40 | 28 | 25 | 6 | 3 | 9 | 24 |
| Kujo fd | cold | 8 | 40 | 28 | 29 | 4 | 5 | 7 | 30 |
| Total |  |  | 336 | 282 | 286 | 20 | 24 | 30 | 186 |

Every loss from run 50462045349 revisited on run 50519254092. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | -0.050327 | -0.007421 | win | no |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | -0.085878 | -0.110386 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | -1.121933 | -1.654708 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | -1.500770 | -1.876212 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | 0.297119 | -1.383367 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | -0.398531 | 2.175493 | loss | no |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | 6.418527 | -3.930542 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | -1.486454 | 26.156485 | loss | no |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | 3.165908 | 0.225630 | loss | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | 0.255045 | 5.534152 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -39.046220 | -24.559096 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -48.934193 | -34.033329 | win | no |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | -0.088323 | -0.093211 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | -158.845484 | -99.423115 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | -33.746732 | -121.734657 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | -3.177175 | 21.178335 | loss | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | 80.284139 | 87.559806 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | -192.758757 | -201.659574 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | -144.139232 | -82.540422 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | -0.792896 | 21.866440 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | 5.738331 | -37.534706 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | 12.579664 | 11.283629 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | -19.345674 | -64.837937 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | 47.419462 | 108.444356 | loss | no |
