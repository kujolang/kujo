Run 50375848097 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 42 | 43 | 0 | 1 | 1 | 23 |
| kujo find | warm | 8 | 44 | 42 | 42 | 1 | 1 | 1 | 24 |
| kujo find | cold | 1 | 40 | 18 | 19 | 7 | 8 | 14 | 18 |
| kujo find | cold | 8 | 40 | 22 | 24 | 5 | 7 | 11 | 19 |
| Kujo fd | warm | 1 | 44 | 42 | 43 | 0 | 1 | 1 | 17 |
| Kujo fd | warm | 8 | 44 | 42 | 43 | 0 | 1 | 1 | 14 |
| Kujo fd | cold | 1 | 40 | 23 | 23 | 5 | 5 | 12 | 19 |
| Kujo fd | cold | 8 | 40 | 26 | 23 | 8 | 5 | 9 | 24 |
| Total |  |  | 336 | 257 | 260 | 26 | 29 | 50 | 158 |

Every loss from run 50316867747 revisited on run 50375848097. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | 1 | kujo find | 0.015852 | -0.068421 | -0.069592 | win | no |
| Synthetic cold | kujo-source | default | 1 | kujo find | 0.178993 | -9.975087 | -9.895851 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.021021 | -4.800516 | -4.034799 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.444748 | -0.621845 | 3.316526 | loss | no |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.054786 | 29.299564 | 22.752045 | loss | yes |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.266510 | -0.695265 | 28.909655 | loss | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.282329 | -10.370777 | 17.484820 | loss | no |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.501371 | 148.984091 | -0.384536 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.278634 | 1.306780 | -2.601943 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.260588 | 12.311144 | -3.254625 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 0.202015 | -20.804048 | -18.808348 | win | no |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | kujo find | 0.871696 | -2.423711 | -1.929432 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2.877154 | -1206.883174 | -1042.968212 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 3.293697 | 23.342411 | 635.182259 | loss | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 3.216668 | -976.244334 | -805.438327 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1.727104 | -1507.475287 | -1564.835603 | win | no |
| Production cold | linux-6.12 | extension | 8 | kujo find | 0.135545 | 43.229305 | 159.679676 | loss | no |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1.928244 | 108.698187 | -854.157355 | win | no |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 0.226545 | -217.425878 | 1330.643145 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 6.153514 | 1379.611046 | 376.649851 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 3.632279 | 559.731527 | 49.023663 | loss | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 6.471078 | -30.888909 | 112.913004 | loss | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 0.799775 | 145.524615 | 770.191702 | loss | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 9.942311 | 153.576661 | 58.167854 | loss | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 4.833713 | 216.240002 | 214.812531 | loss | no |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 0.339569 | 110.525695 | 1050.446001 | loss | no |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 0.398973 | -702.476396 | -461.703717 | win | no |
