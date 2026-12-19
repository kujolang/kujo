Run 50487073157 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 22 |
| kujo find | warm | 8 | 44 | 43 | 43 | 0 | 0 | 1 | 31 |
| kujo find | cold | 1 | 40 | 33 | 35 | 1 | 3 | 4 | 14 |
| kujo find | cold | 8 | 40 | 21 | 28 | 2 | 9 | 10 | 11 |
| Kujo fd | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 18 |
| Kujo fd | warm | 8 | 44 | 44 | 43 | 1 | 0 | 0 | 17 |
| Kujo fd | cold | 1 | 40 | 32 | 33 | 2 | 3 | 5 | 20 |
| Kujo fd | cold | 8 | 40 | 29 | 32 | 4 | 7 | 4 | 21 |
| Total |  |  | 336 | 290 | 302 | 10 | 22 | 24 | 154 |

Every loss from run 50462045349 revisited on run 50487073157. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | -0.039023 | -0.005431 | win | no |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | -0.201977 | -0.195614 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | -0.097963 | 0.676291 | loss | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | -0.477592 | -0.177141 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | -0.454051 | 0.085448 | loss | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | -0.039451 | 0.986833 | loss | no |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | -1.702759 | -4.854432 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | -6.697442 | -1.796644 | win | no |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | -1.864001 | -1.751968 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | -0.335275 | 0.683139 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -27.130649 | -28.703327 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -29.872367 | -29.130911 | win | no |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | -0.087433 | -0.091109 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | -24.351146 | -32.008640 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | 11.123008 | 4.967549 | loss | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | 4.505161 | -10.467003 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | -17.619494 | 1.665009 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | 3.236679 | 4.926866 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | 6.756910 | 7.889190 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | -14.979231 | 1.576755 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | 2.796095 | -2.818823 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | 0.912036 | -4.765588 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | -16.778652 | -6.313685 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | 1.287995 | 13.531073 | loss | no |
