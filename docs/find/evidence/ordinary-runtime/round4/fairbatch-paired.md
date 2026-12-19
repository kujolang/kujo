Run 50495476696 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 43 | 42 | 2 | 1 | 0 | 22 |
| kujo find | warm | 8 | 44 | 41 | 44 | 0 | 3 | 0 | 25 |
| kujo find | cold | 1 | 40 | 30 | 31 | 3 | 4 | 6 | 25 |
| kujo find | cold | 8 | 40 | 37 | 37 | 0 | 0 | 3 | 28 |
| Kujo fd | warm | 1 | 44 | 43 | 43 | 0 | 0 | 1 | 16 |
| Kujo fd | warm | 8 | 44 | 42 | 44 | 0 | 2 | 0 | 17 |
| Kujo fd | cold | 1 | 40 | 33 | 33 | 2 | 2 | 5 | 27 |
| Kujo fd | cold | 8 | 40 | 38 | 39 | 1 | 2 | 0 | 33 |
| Total |  |  | 336 | 307 | 313 | 8 | 14 | 15 | 193 |

Every loss from run 50462045349 revisited on run 50495476696. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | -0.026965 | -0.024139 | win | no |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | -0.080596 | -0.074591 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | 0.216545 | 0.094097 | loss | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | 0.412790 | 0.249460 | loss | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | 0.410764 | 0.356967 | loss | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | -1.153654 | -0.005940 | win | no |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | -5.312558 | -4.665385 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | -2.797407 | -1.464072 | win | no |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | -0.982017 | -0.967801 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | -0.288761 | -0.458098 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -63.148392 | 4.471565 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -116.007474 | 4.366574 | loss | no |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | -0.059429 | -0.076070 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | 3.015844 | 20.986614 | loss | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | 11.510783 | 1.479602 | loss | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | 12.726494 | -3.570044 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | -6.808056 | 1.717559 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | -3.139549 | 0.772302 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | -9.295669 | -18.603729 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | -3.372858 | -6.359948 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | -2.796509 | 1.041740 | loss | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | -3.198803 | -6.644518 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | -2.762926 | -3.008380 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | -34.532467 | -33.626303 | win | no |
