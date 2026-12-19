Run 50455815539 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 42 | 44 | 0 | 2 | 0 | 25 |
| kujo find | warm | 8 | 44 | 43 | 42 | 1 | 0 | 1 | 28 |
| kujo find | cold | 1 | 40 | 34 | 33 | 3 | 2 | 4 | 26 |
| kujo find | cold | 8 | 40 | 37 | 34 | 4 | 1 | 2 | 26 |
| Kujo fd | warm | 1 | 44 | 43 | 43 | 1 | 1 | 0 | 28 |
| Kujo fd | warm | 8 | 44 | 43 | 42 | 2 | 1 | 0 | 14 |
| Kujo fd | cold | 1 | 40 | 34 | 36 | 2 | 4 | 2 | 23 |
| Kujo fd | cold | 8 | 40 | 40 | 39 | 1 | 0 | 0 | 31 |
| Total |  |  | 336 | 316 | 313 | 14 | 11 | 9 | 201 |

Every loss from run 50436715506 revisited on run 50455815539. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.022000 | -0.004471 | 0.001257 | loss | no |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.042500 | -0.020232 | 0.018845 | loss | no |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 0.015125 | -0.003874 | -0.007299 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.568648 | -0.286975 | 0.015633 | loss | no |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.056081 | -0.017700 | -0.093919 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.009829 | 0.231790 | -0.332187 | win | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.360112 | 0.244103 | -0.337789 | win | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.226070 | 0.451228 | 0.225367 | loss | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.079181 | -0.043037 | -0.245075 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.863664 | -0.566616 | -0.949510 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 5.251013 | 0.183362 | 0.089556 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 5.039045 | 0.461113 | -0.275830 | win | no |
| Production warm | linux-6.12 | extension | 1 | kujo find | 0.118708 | -2.040130 | -2.620726 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 9.923195 | -13.046723 | -9.357924 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 10.349713 | -0.747439 | -11.906908 | win | no |
| Production cold | linux-6.12 | extension | 1 | kujo find | 25.168547 | -6.834424 | -6.423590 | win | no |
| Production cold | linux-6.12 | regex | 1 | kujo find | 8.396076 | -3.311933 | -2.717028 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 0.819544 | -6.812483 | 3.859023 | loss | no |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 10.332249 | -8.455142 | -9.737640 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 0.554505 | -0.810795 | 1.536029 | loss | no |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 11.576497 | 0.608975 | 3.470127 | loss | no |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 3.361906 | -0.961074 | -4.778671 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 5.095188 | 2.928494 | -1.249337 | win | no |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 19.261131 | -2.722238 | -3.240270 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 0.247229 | 1.484752 | 3.994658 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 3.574320 | 4.184201 | -4.017594 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.348473 | 0.646241 | -0.267432 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.356177 | -0.602296 | -1.035407 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 0.049426 | -3.079211 | -3.184271 | win | no |
