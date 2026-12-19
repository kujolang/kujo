Run 50443520912 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 35 | 36 | 0 | 1 | 8 | 20 |
| kujo find | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 22 |
| kujo find | cold | 1 | 40 | 38 | 36 | 3 | 1 | 1 | 24 |
| kujo find | cold | 8 | 40 | 27 | 24 | 5 | 2 | 11 | 23 |
| Kujo fd | warm | 1 | 44 | 38 | 36 | 3 | 1 | 5 | 21 |
| Kujo fd | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 13 |
| Kujo fd | cold | 1 | 40 | 38 | 38 | 1 | 1 | 1 | 30 |
| Kujo fd | cold | 8 | 40 | 29 | 25 | 6 | 2 | 9 | 32 |
| Total |  |  | 336 | 293 | 283 | 18 | 8 | 35 | 185 |

Every loss from run 50436715506 revisited on run 50443520912. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.022000 | -0.112070 | -0.097518 | win | no |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.042500 | -0.126672 | -0.110347 | win | no |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 0.015125 | -0.034152 | -0.034042 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.568648 | -0.857671 | -0.872534 | win | no |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.056081 | -0.118679 | -0.291141 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.009829 | 0.151634 | 0.127903 | loss | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.360112 | 0.359754 | 0.427931 | loss | yes |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.226070 | -1.285402 | -2.267965 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.079181 | -0.306100 | 0.488449 | loss | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.863664 | -1.641048 | -1.561611 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 5.251013 | -16.933018 | -12.139888 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 5.039045 | -16.637972 | -11.351727 | win | no |
| Production warm | linux-6.12 | extension | 1 | kujo find | 0.118708 | -1.955233 | -1.971208 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 9.923195 | -5.191848 | -6.272271 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 10.349713 | -7.007562 | -3.521970 | win | no |
| Production cold | linux-6.12 | extension | 1 | kujo find | 25.168547 | -3.265686 | -3.618976 | win | no |
| Production cold | linux-6.12 | regex | 1 | kujo find | 8.396076 | -5.759119 | -6.550605 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 0.819544 | -10.051524 | -6.913312 | win | no |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 10.332249 | -13.804810 | -7.972532 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 0.554505 | -3.805012 | -0.980296 | win | no |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 11.576497 | -1.212597 | -6.680881 | win | no |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 3.361906 | -6.261190 | 3.268320 | loss | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 5.095188 | -2.514736 | -1.348901 | win | no |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 19.261131 | -3.156032 | 5.590774 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 0.247229 | -4.820566 | -5.319871 | win | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 3.574320 | 1.450688 | -1.739963 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.348473 | 3.931550 | 3.910517 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.356177 | 3.138797 | 0.498603 | loss | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 0.049426 | 17.876336 | 1.702424 | loss | no |
