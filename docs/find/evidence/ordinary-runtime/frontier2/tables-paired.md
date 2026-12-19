Run 50375656765 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 43 | 42 | 1 | 0 | 1 | 25 |
| kujo find | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 23 |
| kujo find | cold | 1 | 40 | 30 | 30 | 6 | 6 | 4 | 15 |
| kujo find | cold | 8 | 40 | 35 | 28 | 9 | 2 | 3 | 22 |
| Kujo fd | warm | 1 | 44 | 42 | 42 | 1 | 1 | 1 | 21 |
| Kujo fd | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 19 |
| Kujo fd | cold | 1 | 40 | 32 | 29 | 5 | 2 | 6 | 19 |
| Kujo fd | cold | 8 | 40 | 33 | 32 | 3 | 2 | 5 | 14 |
| Total |  |  | 336 | 303 | 291 | 25 | 13 | 20 | 158 |

Every loss from run 50316867747 revisited on run 50375656765. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | 1 | kujo find | 0.015852 | -0.072561 | -0.070837 | win | no |
| Synthetic cold | kujo-source | default | 1 | kujo find | 0.178993 | -1.011787 | -0.725184 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.021021 | -2.374029 | -2.147297 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.444748 | 48.880583 | -0.888236 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.054786 | -0.462994 | -0.186942 | win | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.266510 | 1.752863 | -0.158129 | win | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.282329 | -53.100910 | -51.418159 | win | no |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.501371 | 6.329070 | -0.625551 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.278634 | 0.993415 | 0.462359 | loss | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.260588 | -3.761515 | -4.282346 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 0.202015 | -23.500404 | -20.250876 | win | no |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | kujo find | 0.871696 | -1.934565 | -2.459898 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2.877154 | -97.631878 | -78.212689 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 3.293697 | -74.984042 | -63.299329 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 3.216668 | -52.768065 | -45.752673 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1.727104 | -22.455429 | -125.688169 | win | no |
| Production cold | linux-6.12 | extension | 8 | kujo find | 0.135545 | -3.916625 | -19.123959 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1.928244 | 61.019293 | -32.858375 | win | no |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 0.226545 | 20.491103 | 68.371450 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 6.153514 | -35.865006 | 91.769537 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 3.632279 | 10.129087 | 45.944534 | loss | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 6.471078 | -59.830039 | 197.648684 | loss | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 0.799775 | -83.830777 | -69.589788 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 9.942311 | 134.596733 | -79.347785 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 4.833713 | 119.582884 | 3.239019 | loss | no |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 0.339569 | -110.527656 | -143.667934 | win | no |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 0.398973 | -57.004183 | -110.801267 | win | no |
