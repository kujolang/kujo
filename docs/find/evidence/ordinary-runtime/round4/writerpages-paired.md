Run 50495541109 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 42 | 43 | 1 | 2 | 0 | 14 |
| kujo find | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 21 |
| kujo find | cold | 1 | 40 | 32 | 33 | 3 | 4 | 4 | 29 |
| kujo find | cold | 8 | 40 | 37 | 36 | 4 | 3 | 0 | 26 |
| Kujo fd | warm | 1 | 44 | 43 | 43 | 0 | 0 | 1 | 18 |
| Kujo fd | warm | 8 | 44 | 44 | 44 | 0 | 0 | 0 | 12 |
| Kujo fd | cold | 1 | 40 | 30 | 34 | 2 | 6 | 4 | 24 |
| Kujo fd | cold | 8 | 40 | 38 | 39 | 0 | 1 | 1 | 29 |
| Total |  |  | 336 | 310 | 316 | 10 | 16 | 10 | 173 |

Every loss from run 50462045349 revisited on run 50495541109. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.039256 | 0.005150 | -0.001530 | win | no |
| Synthetic warm | kujo-source | all | 1 | kujo find | 0.153490 | -0.037905 | -0.036378 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 0.612551 | -0.246903 | -0.318620 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.444043 | -0.332456 | -0.436642 | win | no |
| Synthetic cold | kujo-source | default | 8 | kujo find | 0.058370 | 0.150410 | -0.292167 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.432177 | -0.112720 | 0.104252 | loss | no |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3.621377 | -2.575659 | -5.093819 | win | no |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 5.653307 | -9.013691 | -8.894012 | win | no |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 0.979631 | -0.528860 | 0.004274 | loss | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.664388 | -0.154457 | -0.283103 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 96.623007 | -40.884979 | -0.932412 | win | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 78.482659 | -122.258605 | -0.192368 | win | no |
| Production warm | linux-6.12 | first | 8 | kujo find | 0.052413 | -0.030244 | -0.036322 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 36.681112 | -8.962562 | -4.135018 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 10.526187 | -3.049632 | -9.317336 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 9.259499 | -1.621515 | 10.002391 | loss | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6.858518 | -2.591370 | 1.011059 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 21.557749 | 2.384597 | -0.182738 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 40.456485 | -7.121210 | 0.061851 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.071358 | -0.128490 | -0.047770 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.297011 | -1.874760 | -1.773487 | win | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2.014935 | -4.200632 | -3.146327 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 0.159193 | -3.239045 | -3.067468 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 14.052001 | -26.364743 | -57.351821 | win | no |
