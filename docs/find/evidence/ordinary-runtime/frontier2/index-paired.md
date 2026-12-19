Run 50389169805 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 42 | 42 | 1 | 1 | 1 | 22 |
| kujo find | warm | 8 | 44 | 42 | 42 | 1 | 1 | 1 | 23 |
| kujo find | cold | 1 | 40 | 26 | 26 | 6 | 6 | 8 | 17 |
| kujo find | cold | 8 | 40 | 32 | 30 | 7 | 5 | 3 | 21 |
| Kujo fd | warm | 1 | 44 | 43 | 42 | 1 | 0 | 1 | 22 |
| Kujo fd | warm | 8 | 44 | 43 | 44 | 0 | 1 | 0 | 21 |
| Kujo fd | cold | 1 | 40 | 23 | 27 | 4 | 8 | 9 | 18 |
| Kujo fd | cold | 8 | 40 | 31 | 34 | 3 | 6 | 3 | 25 |
| Total |  |  | 336 | 282 | 287 | 23 | 28 | 26 | 169 |

Every loss from run 50316867747 revisited on run 50389169805. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | 1 | kujo find | 0.015852 | -0.087181 | -0.106911 | win | no |
| Synthetic cold | kujo-source | default | 1 | kujo find | 0.178993 | -1.452333 | 5.444730 | loss | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.021021 | -0.029144 | -0.728981 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.444748 | 0.351230 | 0.024888 | loss | no |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.054786 | -15.468635 | -18.630868 | win | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.266510 | -7.893385 | -7.113184 | win | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.282329 | 21.941678 | -19.887503 | win | no |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.501371 | -0.412052 | 6.985500 | loss | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.278634 | -6.222803 | -10.816778 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.260588 | -11.424039 | -9.991927 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 0.202015 | -19.719917 | -24.121102 | win | no |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | kujo find | 0.871696 | -2.463920 | -2.312972 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2.877154 | 193.648455 | 317.074412 | loss | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 3.293697 | 50.571918 | -149.654578 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 3.216668 | 5.003168 | 180.468119 | loss | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1.727104 | 211.051650 | 338.469329 | loss | no |
| Production cold | linux-6.12 | extension | 8 | kujo find | 0.135545 | 21.625252 | -3.362347 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1.928244 | -51.564811 | -151.801517 | win | no |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 0.226545 | -327.655124 | -613.116790 | win | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 6.153514 | -760.410312 | -888.781564 | win | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 3.632279 | -620.538586 | -786.232186 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 6.471078 | 94.813404 | -330.366353 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 0.799775 | -264.714865 | 106.344586 | loss | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 9.942311 | 1206.704775 | -454.393488 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 4.833713 | 501.803793 | -365.295231 | win | no |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 0.339569 | -93.742668 | 575.016539 | loss | no |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 0.398973 | 267.087179 | 178.701816 | loss | no |
