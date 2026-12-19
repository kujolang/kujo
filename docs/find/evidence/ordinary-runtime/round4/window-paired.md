Run 50535763654 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 25 |
| kujo find | warm | 8 | 44 | 44 | 43 | 1 | 0 | 0 | 15 |
| kujo find | cold | 1 | 40 | 32 | 29 | 6 | 3 | 5 | 21 |
| kujo find | cold | 8 | 40 | 25 | 27 | 5 | 7 | 8 | 14 |
| Kujo fd | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 18 |
| Kujo fd | warm | 8 | 44 | 44 | 43 | 1 | 0 | 0 | 10 |
| Kujo fd | cold | 1 | 40 | 32 | 28 | 7 | 3 | 5 | 20 |
| Kujo fd | cold | 8 | 40 | 33 | 29 | 4 | 0 | 7 | 25 |
| Total |  |  | 336 | 298 | 287 | 24 | 13 | 25 | 148 |

Every loss from run 50462045349 revisited on run 50535763654. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | -0.056145 | -0.037290 | win | no |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | -0.110617 | -0.078717 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | -3.324304 | -3.124870 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | -3.566205 | -2.682133 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | 0.306292 | 2.227105 | loss | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | 0.549758 | 0.656167 | loss | no |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | -0.882710 | -6.749025 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | -4.326106 | -6.439494 | win | no |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | -3.956126 | -3.211755 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | -0.866970 | -3.382514 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -27.173662 | -27.375749 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -26.904899 | -26.325656 | win | no |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | -0.096349 | -0.087683 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | -25.441587 | -9.531286 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | 5.062577 | -27.567937 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | 18.382538 | 14.811225 | loss | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | 5.228186 | 3.438798 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | 1.606219 | 23.689491 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | 18.983656 | 1.871995 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | -6.597516 | 3.348842 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | -4.585644 | -4.126065 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | -6.509261 | -18.549872 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | -10.990525 | -13.635036 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | -29.515077 | -17.066152 | win | no |
