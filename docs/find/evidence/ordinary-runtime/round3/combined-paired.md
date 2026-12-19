Run 50449520679 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 42 | 42 | 1 | 1 | 1 | 23 |
| kujo find | warm | 8 | 44 | 42 | 44 | 0 | 2 | 0 | 24 |
| kujo find | cold | 1 | 40 | 32 | 35 | 4 | 7 | 1 | 16 |
| kujo find | cold | 8 | 40 | 31 | 31 | 1 | 1 | 8 | 20 |
| Kujo fd | warm | 1 | 44 | 44 | 43 | 1 | 0 | 0 | 25 |
| Kujo fd | warm | 8 | 44 | 43 | 44 | 0 | 1 | 0 | 16 |
| Kujo fd | cold | 1 | 40 | 39 | 34 | 6 | 1 | 0 | 27 |
| Kujo fd | cold | 8 | 40 | 39 | 38 | 1 | 0 | 1 | 17 |
| Total |  |  | 336 | 312 | 311 | 14 | 13 | 11 | 168 |

Every loss from run 50436715506 revisited on run 50449520679. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.022000 | -0.050695 | -0.038037 | win | no |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.042500 | -0.042174 | -0.035164 | win | no |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 0.015125 | -0.040349 | -0.007330 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.568648 | 0.040752 | -0.113198 | win | no |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.056081 | -0.050240 | 0.102103 | loss | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.009829 | 0.758112 | 0.547337 | loss | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.360112 | 0.870754 | 0.795618 | loss | yes |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.226070 | 0.146870 | 0.204265 | loss | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.079181 | 0.093540 | 0.150574 | loss | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.863664 | 0.631103 | 0.593399 | loss | yes |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 5.251013 | -14.185290 | 106.457949 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 5.039045 | -13.432563 | 80.553385 | loss | no |
| Production warm | linux-6.12 | extension | 1 | kujo find | 0.118708 | -2.121941 | -3.014362 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 9.923195 | -9.074319 | -3.292258 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 10.349713 | -14.509769 | -14.710190 | win | no |
| Production cold | linux-6.12 | extension | 1 | kujo find | 25.168547 | -0.623779 | 9.861984 | loss | no |
| Production cold | linux-6.12 | regex | 1 | kujo find | 8.396076 | -13.154848 | 28.846616 | loss | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 0.819544 | -8.568179 | -11.697003 | win | no |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 10.332249 | -8.804728 | -4.305584 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 0.554505 | -10.621311 | -27.964599 | win | no |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 11.576497 | -15.842965 | -19.498414 | win | no |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 3.361906 | -12.429241 | -17.130443 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 5.095188 | -3.255309 | -3.731624 | win | no |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 19.261131 | -0.086800 | 4.893103 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 0.247229 | -9.957857 | -8.321058 | win | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 3.574320 | 5.227412 | -0.061780 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.348473 | 0.618159 | 1.186879 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.356177 | 0.331924 | -0.447239 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 0.049426 | -1.859374 | -2.575682 | win | no |
