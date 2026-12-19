Run 50510473723 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 27 |
| kujo find | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 29 |
| kujo find | cold | 1 | 40 | 34 | 31 | 7 | 4 | 2 | 16 |
| kujo find | cold | 8 | 40 | 27 | 35 | 2 | 10 | 3 | 14 |
| Kujo fd | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 19 |
| Kujo fd | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 9 |
| Kujo fd | cold | 1 | 40 | 30 | 34 | 3 | 7 | 3 | 18 |
| Kujo fd | cold | 8 | 40 | 37 | 31 | 9 | 3 | 0 | 28 |
| Total |  |  | 336 | 304 | 307 | 21 | 24 | 8 | 160 |

Every loss from run 50462045349 revisited on run 50510473723. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | -0.122139 | -0.112871 | win | no |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | -0.053269 | -0.120635 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | -1.176818 | -0.515317 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | -0.898678 | -0.782020 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | -0.627342 | 0.490493 | loss | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | -0.614613 | -0.726868 | win | no |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | -3.419100 | -0.748382 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | -13.333174 | -10.507065 | win | no |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | -1.974868 | -0.931930 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | -4.349074 | -4.613077 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -26.843351 | -27.421461 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -26.388521 | -23.059122 | win | no |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | -0.083077 | -0.097262 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | 6.518219 | -12.062062 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | -41.171730 | -17.894232 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | -21.504473 | -15.006672 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | -10.163600 | -20.070662 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | -7.031835 | 0.790541 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | -9.222388 | -16.299674 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | 15.057658 | 7.739353 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | 15.462264 | -7.117314 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | 2.800830 | -1.556359 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | 3.695028 | -2.529652 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | -30.354327 | -29.514645 | win | no |
