Run 50455751887 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 43 | 43 | 0 | 0 | 1 | 25 |
| kujo find | warm | 8 | 44 | 43 | 43 | 0 | 0 | 1 | 21 |
| kujo find | cold | 1 | 40 | 34 | 35 | 2 | 3 | 3 | 22 |
| kujo find | cold | 8 | 40 | 33 | 30 | 5 | 2 | 5 | 30 |
| Kujo fd | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 23 |
| Kujo fd | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 25 |
| Kujo fd | cold | 1 | 40 | 37 | 35 | 4 | 2 | 1 | 25 |
| Kujo fd | cold | 8 | 40 | 35 | 31 | 4 | 0 | 5 | 33 |
| Total |  |  | 336 | 313 | 305 | 15 | 7 | 16 | 204 |

Every loss from run 50436715506 revisited on run 50455751887. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.022000 | -0.128925 | -0.110757 | win | no |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.042500 | -0.175235 | -0.136846 | win | no |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 0.015125 | -0.035164 | -0.027503 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.568648 | -1.332428 | -1.014930 | win | no |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.056081 | -0.454926 | 0.099269 | loss | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.009829 | 0.008893 | -0.021974 | win | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.360112 | -0.490839 | -1.058015 | win | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.226070 | -2.082290 | -2.358375 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.079181 | -3.013012 | -3.348857 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.863664 | -3.198411 | -4.469526 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 5.251013 | -18.147984 | -19.284278 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 5.039045 | -21.837736 | -22.014953 | win | no |
| Production warm | linux-6.12 | extension | 1 | kujo find | 0.118708 | -3.704410 | -5.059471 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 9.923195 | -12.921182 | -17.290056 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 10.349713 | -35.954227 | -24.290420 | win | no |
| Production cold | linux-6.12 | extension | 1 | kujo find | 25.168547 | -25.720812 | -0.077598 | win | no |
| Production cold | linux-6.12 | regex | 1 | kujo find | 8.396076 | -28.988296 | -13.973623 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 0.819544 | -54.929061 | -49.392129 | win | no |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 10.332249 | -16.105825 | -5.532542 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 0.554505 | -16.254291 | 2.892824 | loss | no |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 11.576497 | -18.796626 | -17.294047 | win | no |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 3.361906 | -15.360325 | 3.065815 | loss | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 5.095188 | -6.361725 | -16.749198 | win | no |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 19.261131 | -5.599425 | 5.455905 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 0.247229 | -25.143509 | -6.123258 | win | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 3.574320 | 8.905682 | -6.059818 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.348473 | 3.428448 | -1.216533 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.356177 | 3.997796 | -3.175773 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 0.049426 | -0.117437 | -0.895972 | win | no |
