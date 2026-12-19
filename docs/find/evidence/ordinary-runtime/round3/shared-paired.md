Run 50461989006 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 41 | 44 | 0 | 3 | 0 | 26 |
| kujo find | warm | 8 | 44 | 42 | 43 | 0 | 1 | 1 | 25 |
| kujo find | cold | 1 | 40 | 35 | 35 | 2 | 2 | 3 | 26 |
| kujo find | cold | 8 | 40 | 36 | 38 | 0 | 2 | 2 | 16 |
| Kujo fd | warm | 1 | 44 | 43 | 44 | 0 | 1 | 0 | 23 |
| Kujo fd | warm | 8 | 44 | 43 | 44 | 0 | 1 | 0 | 15 |
| Kujo fd | cold | 1 | 40 | 37 | 32 | 7 | 2 | 1 | 21 |
| Kujo fd | cold | 8 | 40 | 39 | 38 | 2 | 1 | 0 | 23 |
| Total |  |  | 336 | 316 | 318 | 11 | 13 | 7 | 175 |

Every loss from run 50436715506 revisited on run 50461989006. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.022000 | -0.026374 | -0.048262 | win | no |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.042500 | -0.040857 | -0.006001 | win | no |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 0.015125 | -0.057391 | -0.009558 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.568648 | -0.175559 | -0.506246 | win | no |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.056081 | -0.488964 | -0.451032 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.009829 | -0.062901 | 0.073215 | loss | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.360112 | -0.464257 | -0.737958 | win | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.226070 | -0.674020 | -0.063709 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.079181 | -1.000981 | -1.015594 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.863664 | -0.382863 | -0.694504 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 5.251013 | -67.768822 | -0.996550 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 5.039045 | -122.560339 | -1.619226 | win | no |
| Production warm | linux-6.12 | extension | 1 | kujo find | 0.118708 | -2.244106 | -2.752239 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 9.923195 | -12.205289 | -3.593571 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 10.349713 | 2.460012 | -7.671096 | win | no |
| Production cold | linux-6.12 | extension | 1 | kujo find | 25.168547 | -10.661194 | 5.195028 | loss | no |
| Production cold | linux-6.12 | regex | 1 | kujo find | 8.396076 | 16.794685 | 11.854189 | loss | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 0.819544 | 13.980339 | 12.959536 | loss | no |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 10.332249 | -1.736822 | -6.845329 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 0.554505 | -10.886155 | -3.672538 | win | no |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 11.576497 | 7.147641 | -9.046033 | win | no |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 3.361906 | 10.518977 | -2.345185 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 5.095188 | -17.947252 | -22.455671 | win | no |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 19.261131 | 2.625392 | -15.054053 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 0.247229 | -20.049297 | -14.889763 | win | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 3.574320 | -2.862232 | -14.889240 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.348473 | 1.362462 | 0.072819 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.356177 | 0.413169 | -0.376337 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 0.049426 | -2.782675 | -1.808481 | win | no |
