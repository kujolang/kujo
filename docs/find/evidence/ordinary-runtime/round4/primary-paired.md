Run 50526963696 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 43 | 42 | 2 | 1 | 0 | 27 |
| kujo find | warm | 8 | 44 | 41 | 43 | 1 | 3 | 0 | 16 |
| kujo find | cold | 1 | 40 | 32 | 30 | 5 | 3 | 5 | 29 |
| kujo find | cold | 8 | 40 | 39 | 37 | 3 | 1 | 0 | 32 |
| Kujo fd | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 23 |
| Kujo fd | warm | 8 | 44 | 43 | 43 | 1 | 1 | 0 | 21 |
| Kujo fd | cold | 1 | 40 | 36 | 34 | 4 | 2 | 2 | 26 |
| Kujo fd | cold | 8 | 40 | 40 | 40 | 0 | 0 | 0 | 34 |
| Total |  |  | 336 | 318 | 313 | 16 | 11 | 7 | 208 |

Every loss from run 50462045349 revisited on run 50526963696. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | -0.023173 | -0.038998 | win | no |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | -0.102474 | -0.130289 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | -0.203516 | -0.272494 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | -0.373826 | -0.098768 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | 0.283407 | -0.111991 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | -0.595756 | 0.019780 | loss | no |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | 0.768202 | 0.132055 | loss | no |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | -4.907730 | -1.008695 | win | no |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | -1.082367 | -1.026532 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | 0.613475 | -0.618705 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -24.918870 | 94.621298 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -27.175306 | 87.819522 | loss | no |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | -0.045989 | -0.050413 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | -1.509140 | -5.162875 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | -6.427077 | -9.959715 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | 5.477175 | -15.309516 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | -12.322937 | -5.467428 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | -6.092466 | -2.524891 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | -6.873650 | -8.907752 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | -0.776761 | -1.128961 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | -1.270359 | -1.432464 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | -2.800530 | -3.367439 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | -0.990964 | -1.715999 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | -6.714388 | -7.959893 | win | no |
