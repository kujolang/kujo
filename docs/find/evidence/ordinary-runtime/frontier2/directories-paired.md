Run 50405643221 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 43 | 43 | 0 | 0 | 1 | 19 |
| kujo find | warm | 8 | 44 | 42 | 43 | 0 | 1 | 1 | 27 |
| kujo find | cold | 1 | 40 | 27 | 23 | 9 | 5 | 8 | 19 |
| kujo find | cold | 8 | 40 | 30 | 28 | 8 | 6 | 4 | 20 |
| Kujo fd | warm | 1 | 44 | 43 | 43 | 0 | 0 | 1 | 16 |
| Kujo fd | warm | 8 | 44 | 43 | 43 | 0 | 0 | 1 | 21 |
| Kujo fd | cold | 1 | 40 | 27 | 26 | 6 | 5 | 8 | 24 |
| Kujo fd | cold | 8 | 40 | 29 | 28 | 6 | 5 | 6 | 30 |
| Total |  |  | 336 | 284 | 277 | 29 | 22 | 30 | 176 |

Every loss from run 50316867747 revisited on run 50405643221. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | 1 | kujo find | 0.015852 | -0.073940 | -0.066449 | win | no |
| Synthetic cold | kujo-source | default | 1 | kujo find | 0.178993 | 0.064875 | 3.211477 | loss | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.021021 | -2.032155 | 4.891592 | loss | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.444748 | -0.710950 | -0.673741 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.054786 | -0.899353 | -0.563093 | win | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.266510 | -0.141300 | 0.285665 | loss | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.282329 | 0.837694 | 27.960981 | loss | no |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.501371 | 2.062425 | -0.993404 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.278634 | -2.912189 | -2.155208 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.260588 | -2.628392 | -2.078613 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 0.202015 | -22.415678 | -22.282410 | win | no |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | kujo find | 0.871696 | -2.959054 | -3.184042 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2.877154 | -14.689030 | 20.502770 | loss | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 3.293697 | -22.245380 | -11.371259 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 3.216668 | -48.444839 | -0.436225 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1.727104 | -25.565454 | -17.111012 | win | no |
| Production cold | linux-6.12 | extension | 8 | kujo find | 0.135545 | 8.189607 | -3.668484 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1.928244 | 221.999689 | 255.007595 | loss | yes |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 0.226545 | -17.749714 | 44.076133 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 6.153514 | -25.101708 | 31.342766 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 3.632279 | -48.883177 | -24.956080 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 6.471078 | 76.441348 | -41.201293 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 0.799775 | 210.743323 | 155.110283 | loss | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 9.942311 | 72.159089 | -18.727823 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 4.833713 | -48.272861 | 2.115339 | loss | no |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 0.339569 | -14.529359 | -3.889839 | win | no |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 0.398973 | -0.734391 | -90.210638 | win | no |
