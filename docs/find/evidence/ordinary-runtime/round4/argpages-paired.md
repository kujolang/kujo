Run 50502116070 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 44 | 43 | 1 | 0 | 0 | 21 |
| kujo find | warm | 8 | 44 | 43 | 43 | 1 | 1 | 0 | 27 |
| kujo find | cold | 1 | 40 | 37 | 31 | 6 | 0 | 3 | 23 |
| kujo find | cold | 8 | 40 | 38 | 38 | 1 | 1 | 1 | 29 |
| Kujo fd | warm | 1 | 44 | 43 | 43 | 1 | 1 | 0 | 14 |
| Kujo fd | warm | 8 | 44 | 42 | 44 | 0 | 2 | 0 | 18 |
| Kujo fd | cold | 1 | 40 | 30 | 33 | 4 | 7 | 3 | 16 |
| Kujo fd | cold | 8 | 40 | 39 | 39 | 1 | 1 | 0 | 20 |
| Total |  |  | 336 | 316 | 314 | 15 | 13 | 7 | 168 |

Every loss from run 50462045349 revisited on run 50502116070. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | -0.013581 | -0.019101 | win | no |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | -0.042367 | -0.059368 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | 0.628776 | 0.853300 | loss | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | 0.795638 | 0.723848 | loss | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | -0.033751 | 0.250937 | loss | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | -0.536122 | -0.199707 | win | no |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | 4.049597 | 4.516663 | loss | no |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | -3.601980 | -2.613604 | win | no |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | -0.628544 | -0.796953 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | -0.578115 | -1.016834 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -17.436622 | 103.192458 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -16.726558 | 102.867909 | loss | no |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | -0.098198 | -0.083623 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | -1.106483 | -7.697799 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | -29.012084 | -41.665385 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | -1.519903 | -2.727733 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | -4.122608 | -6.609948 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | 7.555242 | -1.014285 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | -2.322334 | 6.354759 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | 1.182117 | -1.746879 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | 0.241429 | -1.465494 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | -3.565390 | -2.940552 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | -2.280321 | -1.206715 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | -7.457427 | -9.965053 | win | no |
