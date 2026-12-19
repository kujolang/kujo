Run 50391958589 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 41 | 40 | 2 | 1 | 2 | 29 |
| kujo find | warm | 8 | 44 | 42 | 42 | 0 | 0 | 2 | 27 |
| kujo find | cold | 1 | 40 | 25 | 27 | 5 | 7 | 8 | 17 |
| kujo find | cold | 8 | 40 | 24 | 21 | 10 | 7 | 9 | 19 |
| Kujo fd | warm | 1 | 44 | 43 | 42 | 1 | 0 | 1 | 25 |
| Kujo fd | warm | 8 | 44 | 43 | 43 | 0 | 0 | 1 | 17 |
| Kujo fd | cold | 1 | 40 | 26 | 30 | 3 | 7 | 7 | 16 |
| Kujo fd | cold | 8 | 40 | 28 | 26 | 10 | 8 | 4 | 19 |
| Total |  |  | 336 | 272 | 271 | 31 | 30 | 34 | 169 |

Every loss from run 50316867747 revisited on run 50391958589. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | 1 | kujo find | 0.015852 | -0.061282 | -0.041393 | win | no |
| Synthetic cold | kujo-source | default | 1 | kujo find | 0.178993 | -4.523478 | -1.126719 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.021021 | -8.538420 | -4.950211 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.444748 | -1.120639 | 0.780454 | loss | no |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.054786 | -0.365623 | 0.867738 | loss | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.266510 | 2.985159 | 0.034502 | loss | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.282329 | 7.017332 | 41.803493 | loss | no |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.501371 | 17.976523 | 2.141668 | loss | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.278634 | 6.746358 | 29.277154 | loss | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.260588 | 32.039578 | -25.339306 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 0.202015 | -21.449837 | -22.191614 | win | no |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | kujo find | 0.871696 | -3.759017 | -4.264038 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2.877154 | 225.849856 | -77.766666 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 3.293697 | -762.702051 | -757.700477 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 3.216668 | -118.421980 | -700.077452 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1.727104 | -201.552443 | 879.139464 | loss | no |
| Production cold | linux-6.12 | extension | 8 | kujo find | 0.135545 | -168.601332 | -320.285108 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1.928244 | 89.918739 | 580.999637 | loss | no |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 0.226545 | -737.756957 | -678.187377 | win | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 6.153514 | 845.605508 | 142.666036 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 3.632279 | -121.400243 | 491.843276 | loss | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 6.471078 | 344.135822 | -350.428204 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 0.799775 | -717.814705 | -209.558621 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 9.942311 | 575.290718 | 1227.486670 | loss | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 4.833713 | -137.483377 | 783.986297 | loss | no |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 0.339569 | -374.965255 | -830.942195 | win | no |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 0.398973 | 260.209548 | -230.902501 | win | no |
