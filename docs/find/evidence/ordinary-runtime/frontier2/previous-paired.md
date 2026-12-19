Run 50316867747 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 43 | 41 | 2 | 0 | 1 | 16 |
| kujo find | warm | 8 | 44 | 43 | 43 | 1 | 1 | 0 | 14 |
| kujo find | cold | 1 | 40 | 30 | 32 | 4 | 6 | 4 | 18 |
| kujo find | cold | 8 | 40 | 34 | 34 | 2 | 2 | 4 | 20 |
| Kujo fd | warm | 1 | 44 | 44 | 43 | 1 | 0 | 0 | 12 |
| Kujo fd | warm | 8 | 44 | 43 | 44 | 0 | 1 | 0 | 12 |
| Kujo fd | cold | 1 | 40 | 33 | 34 | 4 | 5 | 2 | 23 |
| Kujo fd | cold | 8 | 40 | 39 | 38 | 2 | 1 | 0 | 29 |
| Total |  |  | 336 | 309 | 309 | 16 | 16 | 11 | 144 |

Every loss from run 50228355080 revisited on run 50316867747. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.422154 | 0.081057 | -1.239641 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.937102 | -0.058494 | 0.054786 | loss | no |
| Synthetic cold | generated-30000 | default | 8 | Kujo fd | 0.852332 | 0.162364 | -0.556556 | win | no |
| Production cold | linux-6.12 | extension | 1 | kujo find | 2.007461 | 5.787759 | -1.787259 | win | no |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 7.094313 | -9.545809 | -11.651589 | win | no |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1.484119 | -8.840290 | -15.015362 | win | no |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 0.040266 | -0.159775 | -0.847531 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 17.165414 | -2.641222 | -1.932445 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 19.117117 | -4.073723 | -1.708425 | win | no |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 16.077044 | -6.558601 | -6.230652 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 35.558767 | 3.384664 | -4.783620 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 12.572759 | 2.696003 | -14.092929 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 4.697636 | 0.459544 | -0.455351 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 2.481257 | -1.208360 | -1.145818 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 4.605703 | 3.200363 | 4.833713 | loss | no |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 4.405955 | -4.771750 | -4.589064 | win | no |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 1.705404 | -5.461684 | -5.737827 | win | no |
