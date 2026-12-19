Run 50443428013 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 44 | 43 | 1 | 0 | 0 | 24 |
| kujo find | warm | 8 | 44 | 43 | 44 | 0 | 1 | 0 | 21 |
| kujo find | cold | 1 | 40 | 31 | 31 | 3 | 3 | 6 | 24 |
| kujo find | cold | 8 | 40 | 37 | 33 | 5 | 1 | 2 | 23 |
| Kujo fd | warm | 1 | 44 | 43 | 44 | 0 | 1 | 0 | 21 |
| Kujo fd | warm | 8 | 44 | 43 | 44 | 0 | 1 | 0 | 21 |
| Kujo fd | cold | 1 | 40 | 31 | 31 | 3 | 3 | 6 | 25 |
| Kujo fd | cold | 8 | 40 | 38 | 38 | 1 | 1 | 1 | 34 |
| Total |  |  | 336 | 310 | 308 | 13 | 11 | 15 | 193 |

Every loss from run 50436715506 revisited on run 50443428013. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.022000 | -0.009863 | -0.007847 | win | no |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.042500 | -0.022521 | 0.007824 | loss | no |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 0.015125 | -0.026418 | -0.033937 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.568648 | -0.179960 | 0.131794 | loss | no |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.056081 | -0.039742 | -0.742074 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.009829 | 1.144942 | 1.069221 | loss | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.360112 | -0.249686 | -0.401282 | win | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.226070 | -0.282271 | 0.207359 | loss | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.079181 | -0.486455 | -0.219120 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.863664 | 0.037620 | -0.462532 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 5.251013 | -65.019858 | 56.403269 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 5.039045 | -63.389532 | 56.226214 | loss | no |
| Production warm | linux-6.12 | extension | 1 | kujo find | 0.118708 | -2.117736 | -2.898031 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 9.923195 | 0.434290 | 3.771760 | loss | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 10.349713 | -8.838045 | -5.797290 | win | no |
| Production cold | linux-6.12 | extension | 1 | kujo find | 25.168547 | -14.000631 | -47.536174 | win | no |
| Production cold | linux-6.12 | regex | 1 | kujo find | 8.396076 | 11.756942 | -13.799955 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 0.819544 | 2.521893 | -10.010201 | win | no |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 10.332249 | -5.145215 | -26.330587 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 0.554505 | 8.864837 | 25.561071 | loss | no |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 11.576497 | 2.021361 | 19.460055 | loss | no |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 3.361906 | -12.245562 | -14.980393 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 5.095188 | -6.122671 | -5.872832 | win | no |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 19.261131 | -16.466691 | -10.810924 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 0.247229 | -5.407502 | 3.201748 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 3.574320 | 6.356415 | 8.411867 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.348473 | -1.062746 | -0.829558 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.356177 | -2.271330 | -2.538479 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 0.049426 | -3.899264 | 0.227688 | loss | no |
