Run 50502254872 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 42 | 43 | 1 | 2 | 0 | 28 |
| kujo find | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 24 |
| kujo find | cold | 1 | 40 | 32 | 35 | 0 | 3 | 5 | 19 |
| kujo find | cold | 8 | 40 | 33 | 29 | 6 | 2 | 5 | 25 |
| Kujo fd | warm | 1 | 44 | 43 | 42 | 1 | 0 | 1 | 24 |
| Kujo fd | warm | 8 | 44 | 43 | 44 | 0 | 1 | 0 | 14 |
| Kujo fd | cold | 1 | 40 | 38 | 34 | 5 | 1 | 1 | 21 |
| Kujo fd | cold | 8 | 40 | 32 | 34 | 2 | 4 | 4 | 30 |
| Total |  |  | 336 | 307 | 305 | 15 | 13 | 16 | 185 |

Every loss from run 50462045349 revisited on run 50502254872. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | -0.089970 | -0.107455 | win | no |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | -0.083469 | -0.082736 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | -0.616123 | -0.695922 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | -0.673705 | -0.821591 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | 0.313277 | -0.548318 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | -0.685199 | -0.684737 | win | no |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | -2.588222 | -1.484174 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | -5.109940 | -4.415541 | win | no |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | -0.580162 | -0.437131 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | 0.760285 | 0.213769 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -29.180571 | -28.390692 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -29.404087 | -28.486179 | win | no |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | -0.062001 | -0.080669 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | 15.726463 | 0.998699 | loss | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | -14.857013 | -15.614981 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | -15.342812 | -3.385695 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | 7.442727 | -1.647062 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | -8.941395 | -17.174376 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | 21.154975 | -9.577452 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | -5.028961 | -8.401712 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | -4.968226 | -11.029833 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | -18.551678 | -0.887705 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | -12.572721 | 0.776922 | loss | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | -13.778225 | -7.231664 | win | no |
