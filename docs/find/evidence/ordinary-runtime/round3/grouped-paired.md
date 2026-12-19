Run 50443679861 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 41 | 40 | 1 | 0 | 3 | 21 |
| kujo find | warm | 8 | 44 | 43 | 43 | 0 | 0 | 1 | 23 |
| kujo find | cold | 1 | 40 | 25 | 30 | 4 | 9 | 6 | 20 |
| kujo find | cold | 8 | 40 | 30 | 30 | 5 | 5 | 5 | 24 |
| Kujo fd | warm | 1 | 44 | 42 | 41 | 1 | 0 | 2 | 19 |
| Kujo fd | warm | 8 | 44 | 43 | 42 | 1 | 0 | 1 | 13 |
| Kujo fd | cold | 1 | 40 | 28 | 35 | 2 | 9 | 3 | 15 |
| Kujo fd | cold | 8 | 40 | 33 | 28 | 6 | 1 | 6 | 20 |
| Total |  |  | 336 | 285 | 289 | 20 | 24 | 27 | 155 |

Every loss from run 50436715506 revisited on run 50443679861. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.022000 | -0.096526 | -0.080592 | win | no |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.042500 | -0.132050 | -0.124969 | win | no |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 0.015125 | -0.114042 | -0.067542 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.568648 | -2.080519 | -1.743469 | win | no |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.056081 | -0.405113 | -0.402007 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.009829 | -0.291931 | -0.326889 | win | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.360112 | -1.448783 | -0.875115 | win | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.226070 | 0.957128 | 0.009234 | loss | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.079181 | -0.816164 | 0.144260 | loss | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.863664 | 0.524914 | 1.145864 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 5.251013 | -15.871327 | -14.117476 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 5.039045 | -14.300870 | -7.138203 | win | no |
| Production warm | linux-6.12 | extension | 1 | kujo find | 0.118708 | -1.121557 | -1.776699 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 9.923195 | 48.294074 | -30.198564 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 10.349713 | -1.454904 | 15.645083 | loss | no |
| Production cold | linux-6.12 | extension | 1 | kujo find | 25.168547 | -17.161552 | 3.129018 | loss | no |
| Production cold | linux-6.12 | regex | 1 | kujo find | 8.396076 | 48.334201 | -10.671181 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 0.819544 | -10.404371 | 2.758274 | loss | no |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 10.332249 | -5.951501 | 13.789149 | loss | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 0.554505 | 8.206518 | -1.899442 | win | no |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 11.576497 | 46.562996 | 29.840254 | loss | no |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 3.361906 | -47.606867 | -30.789127 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 5.095188 | -7.133894 | -5.929292 | win | no |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 19.261131 | -10.790580 | 2.490198 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 0.247229 | -29.806786 | -23.144456 | win | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 3.574320 | -6.367451 | 15.713023 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.348473 | -2.065197 | -3.785543 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.356177 | -5.113302 | -2.899855 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 0.049426 | 5.912055 | 4.873670 | loss | no |
