Run 50415631181 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 41 | 41 | 0 | 0 | 3 | 20 |
| kujo find | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 25 |
| kujo find | cold | 1 | 40 | 32 | 29 | 6 | 3 | 5 | 18 |
| kujo find | cold | 8 | 40 | 34 | 26 | 9 | 1 | 5 | 20 |
| Kujo fd | warm | 1 | 44 | 43 | 42 | 1 | 0 | 1 | 20 |
| Kujo fd | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 20 |
| Kujo fd | cold | 1 | 40 | 36 | 33 | 4 | 1 | 3 | 17 |
| Kujo fd | cold | 8 | 40 | 38 | 30 | 8 | 0 | 2 | 30 |
| Total |  |  | 336 | 312 | 289 | 28 | 5 | 19 | 170 |

Every loss from run 50316867747 revisited on run 50415631181. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | 1 | kujo find | 0.015852 | -0.057053 | -0.008952 | win | no |
| Synthetic cold | kujo-source | default | 1 | kujo find | 0.178993 | -3.721361 | -17.670078 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.021021 | -2.928793 | -1.825943 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.444748 | -0.878981 | -0.682720 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.054786 | 0.394364 | -0.668712 | win | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.266510 | 0.019081 | -0.068720 | win | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.282329 | -0.909849 | -2.742421 | win | no |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.501371 | -0.824114 | -2.262757 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.278634 | -2.340647 | -2.806191 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.260588 | -3.561348 | -3.519268 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 0.202015 | -16.512208 | -15.408826 | win | no |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | kujo find | 0.871696 | -1.067834 | -1.444266 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2.877154 | 27.141692 | 30.817882 | loss | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 3.293697 | -14.673895 | 8.624190 | loss | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 3.216668 | -21.663592 | -2.095825 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1.727104 | -34.046918 | 18.809175 | loss | no |
| Production cold | linux-6.12 | extension | 8 | kujo find | 0.135545 | 0.582877 | 2.810282 | loss | no |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1.928244 | -13.834782 | -9.668809 | win | no |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 0.226545 | -40.920283 | -19.493382 | win | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 6.153514 | -15.537385 | -43.152431 | win | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 3.632279 | -97.978505 | -17.188463 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 6.471078 | 2.165041 | -15.395494 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 0.799775 | -3.545246 | -3.648684 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 9.942311 | -9.178638 | -13.310179 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 4.833713 | -9.775450 | -8.811322 | win | no |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 0.339569 | -5.532825 | -10.955314 | win | no |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 0.398973 | -31.079175 | -9.822491 | win | no |
