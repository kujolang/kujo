Run 50376127566 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 42 | 42 | 1 | 1 | 1 | 21 |
| kujo find | warm | 8 | 44 | 42 | 44 | 0 | 2 | 0 | 23 |
| kujo find | cold | 1 | 40 | 30 | 32 | 3 | 5 | 5 | 15 |
| kujo find | cold | 8 | 40 | 33 | 35 | 1 | 3 | 4 | 15 |
| Kujo fd | warm | 1 | 44 | 42 | 44 | 0 | 2 | 0 | 13 |
| Kujo fd | warm | 8 | 44 | 43 | 44 | 0 | 1 | 0 | 18 |
| Kujo fd | cold | 1 | 40 | 33 | 34 | 4 | 5 | 2 | 12 |
| Kujo fd | cold | 8 | 40 | 39 | 38 | 1 | 0 | 1 | 13 |
| Total |  |  | 336 | 304 | 313 | 10 | 19 | 13 | 130 |

Every loss from run 50316867747 revisited on run 50376127566. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | 1 | kujo find | 0.015852 | -0.027009 | -0.016524 | win | no |
| Synthetic cold | kujo-source | default | 1 | kujo find | 0.178993 | 0.149538 | -0.334668 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.021021 | 0.441390 | -0.146401 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.444748 | -0.282287 | -0.066305 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.054786 | 0.441632 | -0.058164 | win | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.266510 | -0.044575 | 0.188304 | loss | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.282329 | -0.384195 | -0.944045 | win | no |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.501371 | 0.030554 | 0.056706 | loss | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.278634 | -0.401068 | 0.347670 | loss | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.260588 | -0.563954 | -0.452906 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 0.202015 | -16.625721 | 103.230298 | loss | no |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | kujo find | 0.871696 | -1.651755 | -1.431569 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2.877154 | -13.910566 | 12.680629 | loss | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 3.293697 | -8.826673 | -4.769072 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 3.216668 | -13.465521 | -6.357952 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1.727104 | 4.459318 | 11.983592 | loss | no |
| Production cold | linux-6.12 | extension | 8 | kujo find | 0.135545 | -0.130918 | 0.254102 | loss | no |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1.928244 | -25.460276 | -18.180156 | win | no |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 0.226545 | 15.384651 | 1.899044 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 6.153514 | -20.275526 | 1.457995 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 3.632279 | -9.705268 | -18.191873 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 6.471078 | -6.881570 | -3.876531 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 0.799775 | -5.200673 | -6.502294 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 9.942311 | -1.379812 | -1.036176 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 4.833713 | -3.520176 | 2.298776 | loss | no |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 0.339569 | 3.216592 | -2.386566 | win | no |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 0.398973 | 0.357451 | -4.116634 | win | no |
