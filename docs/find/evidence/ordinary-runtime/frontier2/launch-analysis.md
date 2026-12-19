Of 27 previous losses, 13 now win. 14 still lose and 65 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | kujo find | 1 | 0.015852 | -0.069592 | -0.001171 | 0.713000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.388085 | 0.042427 | -0.027997 | 2.363000 | 16 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | Kujo fd | 8 | -0.430485 | 0.075170 | 0.015994 | 2.374000 | 16 | 1 | 0 |
| Synthetic warm | generated-30000 | default | kujo find | 8 | -0.243282 | 0.003235 | 0.015362 | 6.740000 | 22 | 2 | 0 |
| Synthetic warm | generated-30000 | default | Kujo fd | 8 | -0.152294 | 0.004337 | 0.077079 | 6.699000 | 26 | 4 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.178993 | -9.895851 | 0.079236 | 3.123000 | -3 | 0 | -960 |
| Synthetic cold | kujo-source | default | Kujo fd | 1 | -0.730539 | 7.795545 | 1.951335 | 2.846000 | -12 | 0 | -1464 |
| Synthetic cold | kujo-source | regex | kujo find | 1 | -0.745954 | 2.458971 | -18.911497 | 2.366000 | -6 | 0 | -1472 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.021021 | -4.034799 | 0.765717 | 6.434000 | -16 | 0 | -1856 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -0.122260 | 1.372650 | 0.795706 | 2.467000 | -1 | 0 | -664 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.444748 | 3.316526 | 3.938371 | 4.536000 | 0 | 0 | -728 |
| Synthetic cold | kujo-source | all | kujo find | 8 | -0.344936 | 0.344813 | 1.469689 | 4.064000 | 7 | 3 | -1080 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | -1.239641 | 34.142629 | -9.434067 | 8.587000 | -2 | 1 | -1080 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.054786 | 22.752045 | -6.547519 | 8.242000 | -6 | 0 | -1544 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.266510 | 28.909655 | 29.604920 | 4.047000 | 2 | 0 | -304 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.282329 | 17.484820 | 27.855597 | 12.433000 | -5 | 0 | -976 |
| Synthetic cold | generated-30000 | default | Kujo fd | 1 | -0.691832 | 0.859556 | -63.622943 | 12.135000 | -13 | 0 | -1472 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -0.882375 | 1.964133 | -111.016660 | 25.954000 | -6 | 0 | -1464 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | -1.836839 | 5.892770 | -64.721659 | 25.644000 | -14 | 0 | -1856 |
| Synthetic cold | generated-30000 | extension | kujo find | 1 | -0.968686 | 79.062438 | 78.903835 | 25.762000 | -3 | 0 | -1184 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -1.880062 | 14.505557 | 11.863000 | 25.109000 | -13 | 0 | -1600 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | -0.950151 | 105.249788 | 87.784667 | 25.858000 | -7 | 0 | -1480 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 1 | -2.242154 | 21.644700 | 38.789735 | 25.154000 | -15 | 0 | -1872 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -0.433644 | 15.489501 | -25.906120 | 37.925000 | -6 | 0 | -1464 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -0.369186 | 87.852005 | -33.555278 | 38.322000 | -14 | 1 | -1856 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 1 | -1.211932 | 184.815415 | 218.102243 | 26.357000 | -2 | 0 | -672 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | -2.400593 | 318.197931 | 340.838071 | 25.429000 | -10 | 0 | -1088 |
| Synthetic cold | generated-30000 | first | kujo find | 1 | -0.674558 | 9.560444 | 9.702063 | 1.951000 | -7 | 0 | -1480 |
| Synthetic cold | generated-30000 | first | Kujo fd | 1 | -1.304844 | 0.734923 | 3.609538 | 1.722000 | -14 | 0 | -1856 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.501371 | -0.384536 | -149.368627 | 17.746000 | 25 | -5 | -744 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.278634 | -2.601943 | -3.908723 | 35.592000 | 48 | 7 | -824 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | -0.628574 | 7.001777 | -22.738184 | 34.655000 | 30 | 0 | -1104 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 8 | -1.228198 | 33.283814 | 1.583535 | 34.657000 | 28 | -9 | -1568 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 8 | -1.683188 | 5.276496 | 50.940702 | 235.104000 | 4 | -45 | -1272 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | -1.693610 | 75.654974 | 41.938508 | 48.811000 | 65 | -5 | -1088 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.260588 | -3.254625 | -15.565769 | 34.404000 | 48 | 14 | -312 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | -0.355801 | 6.345477 | 10.694344 | 33.843000 | 32 | 3 | -784 |
| Million entries warm | generated-1000000 | default | kujo find | 1 | -6.672460 | 84.468138 | 95.231268 | 87.259000 | 2 | -1 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 0.202015 | -18.808348 | 1.995700 | 544.139000 | -119 | -40 | 0 |
| Production warm | linux-6.12 | first | Kujo fd | 1 | -0.046057 | 0.085695 | 0.301925 | 1.008000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | -0.741678 | 3.290117 | 0.253042 | 56.575000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | -0.629903 | 3.717597 | 0.158364 | 56.956000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.871696 | -1.929432 | 0.494279 | 63.347000 | -25 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -5.456428 | 417.871388 | 867.891266 | 164.765000 | -11 | 0 | -1568 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.877154 | -1042.968212 | 163.914962 | 161.761000 | -16 | 0 | -2048 |
| Production cold | linux-6.12 | all | kujo find | 1 | 3.293697 | 635.182259 | 611.839848 | 151.815000 | -6 | 0 | -1464 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 3.216668 | -805.438327 | 170.806007 | 151.720000 | -15 | 0 | -1856 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -1.787259 | 191.649562 | -105.444616 | 148.325000 | -4 | 0 | -1184 |
| Production cold | linux-6.12 | regex | kujo find | 1 | -5.936673 | 235.585948 | 363.604008 | 148.722000 | -5 | 0 | -1480 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | -6.222124 | 141.957420 | 317.398714 | 149.992000 | -15 | 1 | -1872 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -11.651589 | 740.921396 | 181.013818 | 585.432000 | -3 | -1 | -1184 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -15.015362 | 695.183519 | 167.089727 | 585.618000 | -9 | -1 | -1576 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 1.727104 | -1564.835603 | -57.360316 | 175.454000 | -7 | 0 | -1464 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -5.397852 | 800.335837 | 283.836561 | 150.915000 | -1 | 0 | -672 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -6.616843 | 1183.400288 | 410.055942 | 150.785000 | -8 | 0 | -1088 |
| Production cold | linux-6.12 | default | kujo find | 8 | -0.298937 | 92.623467 | -109.212418 | 199.364000 | -30 | -7 | -1336 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | -2.078535 | 1.989840 | 62.713928 | 197.905000 | -39 | -8 | -1816 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | -1.326356 | 11.614187 | -46.810146 | 193.799000 | -47 | -5 | -1552 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 0.135545 | 159.679676 | 116.450371 | 185.304000 | -37 | -12 | -824 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -0.519801 | 18.259736 | 13.921874 | 185.607000 | -48 | -7 | -1296 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -0.415066 | 269.399245 | 252.304602 | 187.080000 | -31 | -2 | -1104 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -1.535701 | 223.974150 | 329.806500 | 185.197000 | -37 | -3 | -1568 |
| Production cold | linux-6.12 | metadata | kujo find | 8 | -0.536149 | 15.267117 | 87.052839 | 726.303000 | -38 | -17 | -808 |
| Production cold | linux-6.12 | metadata | Kujo fd | 8 | -3.467812 | 2.063538 | -126.193426 | 724.429000 | -51 | -142 | -1272 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | -3.008483 | 173.375533 | 99.887687 | 215.215000 | -51 | -14 | -1088 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | -3.310602 | 109.417798 | -63.752036 | 217.215000 | -58 | -10 | -1552 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -0.847531 | 14.342597 | 199.054348 | 185.983000 | -33 | -4 | -312 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.708425 | 327.334586 | -632.030428 | 111.679000 | -12 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -2.367082 | 194.678864 | -401.727507 | 109.628000 | -4 | 0 | -1184 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 1.928244 | -854.157355 | -962.855542 | 109.566000 | -8 | 0 | -1480 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 0.226545 | 1330.643145 | 1548.069023 | 236.236000 | -3 | -1 | -1184 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | -14.092929 | 672.181950 | 860.206282 | 125.387000 | -14 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 6.153514 | 376.649851 | -1002.961195 | 110.658000 | -2 | 0 | -672 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 3.632279 | 49.023663 | -510.707864 | 109.953000 | -10 | 0 | -1088 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | -2.871888 | 141.873403 | 120.312678 | 140.184000 | -26 | -4 | -1088 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | -2.010447 | 194.389409 | 152.485763 | 138.557000 | -45 | -5 | -1552 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -2.328479 | 79.381684 | -26.825422 | 137.367000 | -48 | -1 | -824 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -2.707921 | 126.239550 | -26.278316 | 137.903000 | -61 | -1 | -1296 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -3.632332 | 15.008892 | -67.969666 | 296.920000 | -28 | -13 | -808 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -4.411814 | 25.481191 | -13.516841 | 297.273000 | -47 | -11 | -1272 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 6.471078 | 112.913004 | 143.801913 | 96.444000 | -11 | 0 | -1568 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 0.799775 | 770.191702 | 624.667087 | 97.784000 | -19 | 0 | -2048 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 9.942311 | 58.167854 | -95.408807 | 99.253000 | -6 | 0 | -1464 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.833713 | 214.812531 | -1.427471 | 97.795000 | -14 | 0 | -1856 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 0.339569 | 1050.446001 | 939.920306 | 99.427000 | -3 | 0 | -1184 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -2.810397 | 155.319200 | -428.228687 | 97.481000 | -13 | 0 | -1600 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -1.534888 | 123.178766 | 498.952767 | 97.172000 | -2 | 0 | -672 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 0.398973 | -461.703717 | 240.772679 | 96.453000 | -10 | 0 | -1088 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 8 | -7.008065 | 5.067566 | 23.158556 | 118.982000 | -25 | -5 | -1336 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | -5.472343 | 12.648292 | 12.295763 | 118.558000 | -9 | -2 | -1088 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | -5.737827 | 238.321381 | 309.270490 | 118.759000 | -27 | -3 | -1296 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | -4.672657 | 2.979419 | 33.729663 | 118.198000 | -5 | -2 | -312 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 12.057 | 3.123 | 8.114 | 8.934 | 9.477 |
| kujo-source | default | Kujo fd | 29.748 | 2.846 | 7.988 | 26.902 | 99.673 |
| kujo-source | default | Paired kujo find | 11.978 | 2.996 | 8.772 | 8.982 | 9.552 |
| kujo-source | default | Paired Kujo fd | 27.797 | 3.130 | 8.779 | 24.940 | 46.986 |
| kujo-source | default | Blood bfd | 21.953 | 3.190 | 10.693 | 18.794 | 37.440 |
| kujo-source | all | kujo find | 10.694 | 2.279 | 6.260 | 8.415 | 17.976 |
| kujo-source | all | Kujo fd | 7.471 | 2.130 | 5.099 | 5.270 | 6.515 |
| kujo-source | all | Paired kujo find | 9.560 | 2.406 | 6.800 | 7.215 | 20.940 |
| kujo-source | all | Paired Kujo fd | 7.291 | 2.229 | 5.021 | 5.113 | 11.562 |
| kujo-source | all | Blood bfd | 106.390 | 2.963 | 40.962 | 103.427 | 120.351 |
| kujo-source | extension | kujo find | 9.104 | 2.418 | 6.371 | 6.697 | 8.003 |
| kujo-source | extension | Kujo fd | 8.783 | 2.253 | 5.151 | 6.413 | 21.995 |
| kujo-source | extension | Paired kujo find | 13.028 | 2.522 | 7.748 | 9.718 | 24.622 |
| kujo-source | extension | Paired Kujo fd | 33.687 | 2.374 | 5.805 | 31.313 | 91.974 |
| kujo-source | extension | Blood bfd | 10.958 | 2.677 | 8.202 | 8.246 | 9.335 |
| kujo-source | regex | kujo find | 14.771 | 2.366 | 5.862 | 12.405 | 129.320 |
| kujo-source | regex | Kujo fd | 7.652 | 2.123 | 5.004 | 5.479 | 16.405 |
| kujo-source | regex | Paired kujo find | 33.683 | 2.448 | 6.445 | 31.235 | 35.610 |
| kujo-source | regex | Paired Kujo fd | 19.270 | 2.181 | 5.617 | 16.887 | 18.506 |
| kujo-source | regex | Blood bfd | 12.312 | 2.762 | 7.330 | 9.625 | 12.919 |
| kujo-source | metadata | kujo find | 9.541 | 3.176 | 6.198 | 6.366 | 156.474 |
| kujo-source | metadata | Kujo fd | 8.690 | 2.966 | 5.134 | 5.736 | 14.713 |
| kujo-source | metadata | Paired kujo find | 21.107 | 3.240 | 6.044 | 17.951 | 56.754 |
| kujo-source | metadata | Paired Kujo fd | 8.496 | 3.118 | 5.254 | 5.378 | 20.933 |
| kujo-source | metadata | Blood bfd | 10.492 | 3.501 | 6.345 | 6.991 | 9.132 |
| kujo-source | sorted | kujo find | 12.995 | 6.646 | 6.290 | 6.471 | 38.407 |
| kujo-source | sorted | Kujo fd | 13.407 | 6.434 | 5.926 | 6.973 | 9.709 |
| kujo-source | sorted | Paired kujo find | 23.534 | 6.856 | 6.588 | 16.678 | 58.102 |
| kujo-source | sorted | Paired Kujo fd | 12.642 | 6.610 | 5.894 | 6.098 | 6.252 |
| kujo-source | sorted | Blood bfd | 17.442 | 7.378 | 8.164 | 10.109 | 23.727 |
| kujo-source | traversal-only | kujo find | 10.837 | 2.467 | 6.710 | 8.377 | 20.244 |
| kujo-source | traversal-only | Kujo fd | 7.907 | 2.249 | 5.579 | 5.611 | 5.750 |
| kujo-source | traversal-only | Paired kujo find | 10.041 | 2.480 | 7.513 | 7.513 | 7.730 |
| kujo-source | traversal-only | Paired Kujo fd | 8.645 | 2.429 | 5.814 | 6.216 | 6.248 |
| kujo-source | traversal-only | Blood bfd | 9.464 | 2.740 | 6.662 | 6.724 | 8.210 |
| kujo-source | first | kujo find | 6.148 | 1.908 | 3.794 | 4.134 | 24.979 |
| kujo-source | first | Kujo fd | 5.040 | 1.789 | 3.055 | 3.333 | 7.003 |
| kujo-source | first | Paired kujo find | 5.845 | 1.874 | 3.876 | 3.971 | 4.315 |
| kujo-source | first | Paired Kujo fd | 5.005 | 1.776 | 3.106 | 3.220 | 3.572 |
| kujo-source | first | Blood bfd | 33.543 | 2.348 | 5.251 | 31.195 | 47.094 |
| kujo-source | startup | kujo find | 4.342 | 1.594 | 2.700 | 2.766 | 2.794 |
| kujo-source | startup | Kujo fd | 5.297 | 1.802 | 2.699 | 3.331 | 90.435 |
| kujo-source | startup | Paired kujo find | 4.861 | 1.615 | 3.053 | 3.107 | 3.246 |
| kujo-source | startup | Paired Kujo fd | 4.925 | 1.599 | 2.696 | 3.328 | 3.489 |
| kujo-source | startup | Blood bfd | 12.988 | 2.003 | 4.512 | 10.985 | 35.346 |
| generated-30000 | default | kujo find | 78.962 | 12.433 | 59.976 | 66.347 | 106.661 |
| generated-30000 | default | Kujo fd | 62.337 | 12.135 | 46.174 | 50.202 | 117.885 |
| generated-30000 | default | Paired kujo find | 51.107 | 12.309 | 37.964 | 38.798 | 171.066 |
| generated-30000 | default | Paired Kujo fd | 125.960 | 12.340 | 39.699 | 113.620 | 195.947 |
| generated-30000 | default | Blood bfd | 61.478 | 12.925 | 44.115 | 48.553 | 66.156 |
| generated-30000 | all | kujo find | 120.967 | 25.954 | 79.064 | 95.013 | 96.438 |
| generated-30000 | all | Kujo fd | 124.895 | 25.644 | 74.765 | 99.251 | 198.223 |
| generated-30000 | all | Paired kujo find | 231.983 | 26.748 | 167.975 | 205.235 | 352.788 |
| generated-30000 | all | Paired Kujo fd | 189.617 | 26.472 | 145.499 | 163.145 | 264.684 |
| generated-30000 | all | Blood bfd | 119.002 | 27.568 | 83.923 | 91.277 | 91.434 |
| generated-30000 | extension | kujo find | 187.882 | 25.762 | 99.156 | 161.812 | 455.662 |
| generated-30000 | extension | Kujo fd | 123.325 | 25.109 | 81.777 | 98.216 | 111.139 |
| generated-30000 | extension | Paired kujo find | 108.978 | 25.149 | 73.544 | 83.829 | 498.682 |
| generated-30000 | extension | Paired Kujo fd | 111.462 | 25.237 | 75.130 | 86.325 | 110.098 |
| generated-30000 | extension | Blood bfd | 108.819 | 26.315 | 77.968 | 82.748 | 210.988 |
| generated-30000 | regex | kujo find | 252.087 | 25.858 | 151.844 | 226.229 | 333.635 |
| generated-30000 | regex | Kujo fd | 168.482 | 25.154 | 134.798 | 143.599 | 928.732 |
| generated-30000 | regex | Paired kujo find | 164.303 | 25.592 | 134.471 | 138.711 | 792.307 |
| generated-30000 | regex | Paired Kujo fd | 129.693 | 25.168 | 96.370 | 104.525 | 156.348 |
| generated-30000 | regex | Blood bfd | 146.838 | 27.875 | 108.228 | 119.144 | 723.186 |
| generated-30000 | metadata | kujo find | 514.183 | 196.364 | 224.411 | 318.842 | 359.095 |
| generated-30000 | metadata | Kujo fd | 602.135 | 194.741 | 157.277 | 407.394 | 411.021 |
| generated-30000 | metadata | Paired kujo find | 433.726 | 195.649 | 211.339 | 238.077 | 490.079 |
| generated-30000 | metadata | Paired Kujo fd | 570.710 | 195.554 | 348.793 | 375.156 | 529.706 |
| generated-30000 | metadata | Blood bfd | 743.290 | 200.824 | 157.211 | 541.249 | 552.927 |
| generated-30000 | sorted | kujo find | 176.545 | 37.925 | 118.829 | 138.620 | 634.636 |
| generated-30000 | sorted | Kujo fd | 248.908 | 38.322 | 160.892 | 209.891 | 229.986 |
| generated-30000 | sorted | Paired kujo find | 202.451 | 37.917 | 158.335 | 164.558 | 264.841 |
| generated-30000 | sorted | Paired Kujo fd | 282.463 | 38.664 | 159.166 | 243.729 | 639.767 |
| generated-30000 | sorted | Blood bfd | 161.056 | 39.661 | 115.969 | 121.096 | 124.332 |
| generated-30000 | traversal-only | kujo find | 333.678 | 26.357 | 239.644 | 307.190 | 609.649 |
| generated-30000 | traversal-only | Kujo fd | 467.061 | 25.429 | 300.598 | 441.632 | 516.408 |
| generated-30000 | traversal-only | Paired kujo find | 115.576 | 24.582 | 85.120 | 90.994 | 126.927 |
| generated-30000 | traversal-only | Paired Kujo fd | 126.223 | 25.031 | 99.140 | 101.192 | 196.392 |
| generated-30000 | traversal-only | Blood bfd | 148.863 | 26.478 | 96.949 | 122.385 | 241.475 |
| generated-30000 | first | kujo find | 17.540 | 1.951 | 4.854 | 15.529 | 36.066 |
| generated-30000 | first | Kujo fd | 8.714 | 1.722 | 2.963 | 6.992 | 9.629 |
| generated-30000 | first | Paired kujo find | 7.838 | 2.046 | 4.525 | 5.792 | 250.212 |
| generated-30000 | first | Paired Kujo fd | 5.105 | 1.790 | 3.106 | 3.315 | 4.977 |
| generated-30000 | first | Blood bfd | 7.979 | 2.157 | 5.483 | 5.908 | 6.452 |
| generated-30000 | startup | kujo find | 4.951 | 1.700 | 2.997 | 3.308 | 6.288 |
| generated-30000 | startup | Kujo fd | 4.506 | 1.522 | 2.889 | 2.963 | 3.847 |
| generated-30000 | startup | Paired kujo find | 5.248 | 1.808 | 3.440 | 3.448 | 54.511 |
| generated-30000 | startup | Paired Kujo fd | 128.367 | 1.989 | 2.934 | 126.378 | 150.130 |
| generated-30000 | startup | Blood bfd | 6.514 | 2.079 | 4.078 | 4.360 | 32.795 |
| linux-6.12 | default | kujo find | 3869.635 | 164.765 | 2116.906 | 3704.790 | 4335.626 |
| linux-6.12 | default | Kujo fd | 2408.795 | 161.761 | 1502.543 | 2246.005 | 3861.851 |
| linux-6.12 | default | Paired kujo find | 3001.744 | 162.889 | 2582.764 | 2839.502 | 4424.167 |
| linux-6.12 | default | Paired Kujo fd | 2244.880 | 162.855 | 1529.525 | 2082.025 | 6020.506 |
| linux-6.12 | default | Blood bfd | 3451.764 | 165.470 | 1917.937 | 3286.980 | 4320.725 |
| linux-6.12 | all | kujo find | 3464.393 | 151.815 | 1478.620 | 3314.323 | 4008.540 |
| linux-6.12 | all | Kujo fd | 2023.772 | 151.720 | 1432.752 | 1869.842 | 3053.370 |
| linux-6.12 | all | Paired kujo find | 2852.553 | 153.277 | 1300.774 | 2697.245 | 4160.248 |
| linux-6.12 | all | Paired Kujo fd | 1852.966 | 151.521 | 1169.742 | 1700.720 | 2830.717 |
| linux-6.12 | all | Blood bfd | 2829.210 | 157.541 | 1025.249 | 2671.669 | 3701.290 |
| linux-6.12 | extension | kujo find | 1751.483 | 148.325 | 1222.843 | 1603.158 | 1899.124 |
| linux-6.12 | extension | Kujo fd | 1550.312 | 147.797 | 1092.405 | 1402.515 | 3474.242 |
| linux-6.12 | extension | Paired kujo find | 1856.928 | 149.856 | 815.712 | 1707.072 | 2719.119 |
| linux-6.12 | extension | Paired Kujo fd | 1299.230 | 146.765 | 854.231 | 1152.662 | 1493.063 |
| linux-6.12 | extension | Blood bfd | 1559.834 | 151.214 | 994.472 | 1406.262 | 2706.795 |
| linux-6.12 | regex | kujo find | 2307.200 | 148.722 | 1792.748 | 2158.478 | 2589.418 |
| linux-6.12 | regex | Kujo fd | 2213.571 | 149.992 | 1614.776 | 2063.579 | 3203.658 |
| linux-6.12 | regex | Paired kujo find | 1943.596 | 149.693 | 1486.250 | 1793.903 | 3163.063 |
| linux-6.12 | regex | Paired Kujo fd | 1896.172 | 148.733 | 1316.057 | 1747.439 | 2988.291 |
| linux-6.12 | regex | Blood bfd | 2071.614 | 157.265 | 1697.526 | 1914.676 | 3147.283 |
| linux-6.12 | metadata | kujo find | 3079.335 | 585.432 | 2201.685 | 2495.890 | 4573.387 |
| linux-6.12 | metadata | Kujo fd | 3033.597 | 585.618 | 1866.023 | 2447.032 | 3904.620 |
| linux-6.12 | metadata | Paired kujo find | 2898.321 | 586.244 | 1738.369 | 2311.658 | 2787.417 |
| linux-6.12 | metadata | Paired Kujo fd | 2866.507 | 587.381 | 1901.103 | 2283.168 | 5884.493 |
| linux-6.12 | metadata | Blood bfd | 2338.413 | 598.296 | 1365.477 | 1740.146 | 3021.376 |
| linux-6.12 | sorted | kujo find | 1556.120 | 175.454 | 1201.099 | 1380.286 | 2927.584 |
| linux-6.12 | sorted | Kujo fd | 1814.138 | 177.693 | 1397.137 | 1637.540 | 3025.207 |
| linux-6.12 | sorted | Paired kujo find | 1613.481 | 177.270 | 1026.270 | 1439.722 | 3670.833 |
| linux-6.12 | sorted | Paired Kujo fd | 1972.640 | 175.759 | 1143.456 | 1799.017 | 2281.850 |
| linux-6.12 | sorted | Blood bfd | 3120.956 | 183.552 | 1160.522 | 2937.404 | 4943.620 |
| linux-6.12 | traversal-only | kujo find | 2622.140 | 150.915 | 1818.879 | 2472.350 | 3472.802 |
| linux-6.12 | traversal-only | Kujo fd | 3005.204 | 150.785 | 2194.690 | 2854.419 | 3858.039 |
| linux-6.12 | traversal-only | Paired kujo find | 2338.303 | 148.557 | 1321.044 | 2191.283 | 3973.259 |
| linux-6.12 | traversal-only | Paired Kujo fd | 2595.148 | 149.640 | 1497.922 | 2446.095 | 2995.104 |
| linux-6.12 | traversal-only | Blood bfd | 1821.804 | 154.623 | 1315.280 | 1665.635 | 2445.467 |
| linux-6.12 | first | kujo find | 5.865 | 1.884 | 3.849 | 3.950 | 4.193 |
| linux-6.12 | first | Kujo fd | 5.009 | 1.705 | 2.879 | 3.365 | 17.784 |
| linux-6.12 | first | Paired kujo find | 6.240 | 1.907 | 4.041 | 4.261 | 28.282 |
| linux-6.12 | first | Paired Kujo fd | 5.269 | 1.785 | 3.393 | 3.503 | 3.955 |
| linux-6.12 | first | Blood bfd | 7.620 | 2.272 | 4.909 | 5.328 | 5.624 |
| linux-6.12 | startup | kujo find | 4.997 | 1.616 | 2.702 | 3.381 | 39.192 |
| linux-6.12 | startup | Kujo fd | 4.091 | 1.527 | 2.477 | 2.533 | 3.118 |
| linux-6.12 | startup | Paired kujo find | 4.697 | 1.652 | 2.712 | 3.045 | 34.622 |
| linux-6.12 | startup | Paired Kujo fd | 4.308 | 1.583 | 2.553 | 2.751 | 13.944 |
| linux-6.12 | startup | Blood bfd | 6.324 | 1.987 | 4.014 | 4.315 | 12.198 |
| kubernetes-v1.32.0 | default | kujo find | 1351.500 | 129.987 | 922.593 | 1222.980 | 2567.805 |
| kubernetes-v1.32.0 | default | Kujo fd | 1194.923 | 128.338 | 923.276 | 1065.558 | 2766.369 |
| kubernetes-v1.32.0 | default | Paired kujo find | 1410.053 | 129.358 | 859.089 | 1280.695 | 3336.782 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 1343.792 | 129.196 | 1187.647 | 1214.219 | 2707.796 |
| kubernetes-v1.32.0 | default | Blood bfd | 1356.932 | 124.709 | 922.066 | 1231.593 | 1512.461 |
| kubernetes-v1.32.0 | all | kujo find | 1653.738 | 110.785 | 1279.884 | 1543.880 | 2925.939 |
| kubernetes-v1.32.0 | all | Kujo fd | 2239.299 | 111.679 | 1240.398 | 2129.055 | 2579.476 |
| kubernetes-v1.32.0 | all | Paired kujo find | 2452.556 | 111.264 | 1450.669 | 2339.287 | 3771.550 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 2871.330 | 112.304 | 1722.661 | 2759.534 | 4267.586 |
| kubernetes-v1.32.0 | all | Blood bfd | 1911.965 | 113.442 | 1164.171 | 1799.321 | 4130.432 |
| kubernetes-v1.32.0 | extension | kujo find | 1698.588 | 109.628 | 815.027 | 1588.553 | 2634.657 |
| kubernetes-v1.32.0 | extension | Kujo fd | 1396.322 | 108.583 | 694.573 | 1287.739 | 2976.757 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 2100.315 | 109.967 | 1096.017 | 1990.348 | 4746.360 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 1838.586 | 109.573 | 990.349 | 1729.190 | 2953.593 |
| kubernetes-v1.32.0 | extension | Blood bfd | 1503.909 | 109.884 | 852.216 | 1394.025 | 3950.149 |
| kubernetes-v1.32.0 | regex | kujo find | 1740.065 | 109.566 | 1099.683 | 1630.392 | 3261.480 |
| kubernetes-v1.32.0 | regex | Kujo fd | 1909.031 | 109.621 | 1153.531 | 1800.296 | 3617.460 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 2702.921 | 112.090 | 1068.423 | 2593.635 | 3331.815 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 2158.974 | 110.820 | 1153.140 | 2048.154 | 3610.797 |
| kubernetes-v1.32.0 | regex | Blood bfd | 2594.223 | 114.515 | 1429.399 | 2479.794 | 4029.712 |
| kubernetes-v1.32.0 | metadata | kujo find | 3821.760 | 236.236 | 1487.329 | 3579.733 | 4030.805 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 2253.437 | 236.003 | 1669.262 | 2017.434 | 2971.446 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 2273.690 | 237.249 | 1237.517 | 2037.591 | 6484.249 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 2959.200 | 238.180 | 770.817 | 2722.573 | 5194.398 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 2491.116 | 241.532 | 1037.316 | 2247.124 | 3258.250 |
| kubernetes-v1.32.0 | sorted | kujo find | 1582.121 | 124.404 | 966.230 | 1457.717 | 2661.190 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 2370.728 | 125.387 | 1388.738 | 2244.656 | 3136.796 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 2073.686 | 126.565 | 1380.804 | 1947.121 | 3302.926 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 1510.521 | 122.859 | 1311.413 | 1387.662 | 2019.723 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 1698.546 | 127.422 | 1188.816 | 1570.007 | 3193.838 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 1679.682 | 110.658 | 1428.369 | 1569.274 | 2242.703 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 1352.055 | 109.953 | 888.180 | 1240.964 | 1624.288 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 2682.643 | 111.529 | 874.317 | 2571.021 | 4301.291 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 1862.763 | 110.218 | 1286.421 | 1753.564 | 4528.494 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 1303.032 | 112.466 | 1126.052 | 1190.566 | 2126.967 |
| kubernetes-v1.32.0 | first | kujo find | 6.878 | 2.084 | 4.234 | 4.794 | 88.683 |
| kubernetes-v1.32.0 | first | Kujo fd | 5.419 | 1.837 | 3.070 | 3.438 | 94.680 |
| kubernetes-v1.32.0 | first | Paired kujo find | 6.699 | 2.104 | 4.308 | 4.604 | 91.763 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 5.199 | 1.946 | 3.197 | 3.264 | 100.059 |
| kubernetes-v1.32.0 | first | Blood bfd | 10.038 | 2.319 | 4.803 | 7.632 | 257.541 |
| kubernetes-v1.32.0 | startup | kujo find | 5.647 | 1.798 | 3.060 | 3.889 | 58.916 |
| kubernetes-v1.32.0 | startup | Kujo fd | 4.487 | 1.737 | 2.607 | 2.772 | 3.234 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 4.981 | 1.724 | 2.907 | 3.193 | 3.608 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 4.989 | 1.730 | 3.008 | 3.180 | 4.713 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.434 | 2.174 | 4.472 | 5.253 | 124.166 |
| generated-wide-16384 | default | kujo find | 1151.588 | 96.444 | 997.527 | 1055.144 | 1699.125 |
| generated-wide-16384 | default | Kujo fd | 1808.867 | 97.784 | 652.050 | 1711.083 | 2507.379 |
| generated-wide-16384 | default | Paired kujo find | 1007.786 | 96.059 | 666.330 | 911.727 | 2025.002 |
| generated-wide-16384 | default | Paired Kujo fd | 1184.200 | 96.314 | 1046.028 | 1087.914 | 1541.625 |
| generated-wide-16384 | default | Blood bfd | 1038.675 | 100.407 | 865.246 | 938.268 | 1623.506 |
| generated-wide-16384 | all | kujo find | 1422.933 | 99.253 | 728.180 | 1322.422 | 1907.165 |
| generated-wide-16384 | all | Kujo fd | 1579.578 | 97.795 | 757.905 | 1481.783 | 2383.900 |
| generated-wide-16384 | all | Paired kujo find | 1518.342 | 97.740 | 1130.802 | 1420.776 | 2216.561 |
| generated-wide-16384 | all | Paired Kujo fd | 1581.005 | 97.009 | 835.496 | 1483.996 | 1932.487 |
| generated-wide-16384 | all | Blood bfd | 1364.765 | 100.472 | 665.610 | 1264.171 | 1946.785 |
| generated-wide-16384 | extension | kujo find | 2212.122 | 99.427 | 1727.100 | 2113.180 | 4113.610 |
| generated-wide-16384 | extension | Kujo fd | 1316.995 | 97.481 | 686.810 | 1218.976 | 3082.695 |
| generated-wide-16384 | extension | Paired kujo find | 1272.202 | 97.342 | 637.899 | 1174.860 | 2697.277 |
| generated-wide-16384 | extension | Paired Kujo fd | 1745.224 | 98.060 | 943.612 | 1644.477 | 2869.100 |
| generated-wide-16384 | extension | Blood bfd | 1161.676 | 99.711 | 745.118 | 1061.965 | 3153.007 |
| generated-wide-16384 | traversal-only | kujo find | 1947.939 | 97.172 | 800.860 | 1851.601 | 2297.175 |
| generated-wide-16384 | traversal-only | Kujo fd | 1363.057 | 96.453 | 1018.164 | 1267.516 | 2535.994 |
| generated-wide-16384 | traversal-only | Paired kujo find | 1448.987 | 96.381 | 1084.192 | 1352.641 | 1884.976 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 1122.284 | 95.512 | 932.094 | 1026.828 | 2830.888 |
| generated-wide-16384 | traversal-only | Blood bfd | 1824.761 | 100.321 | 783.791 | 1724.088 | 2465.421 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.236 | 0.888 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.718 | 0.855 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 30.201 | 0.885 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.618 | 0.887 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.745 | 0.923 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.536 | 0.325 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.556 | 0.330 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.540 | 0.341 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.582 | 0.347 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.556 | 0.314 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.569 | 1.291 | 3.027 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 43.189 | 1.240 | 119.872 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.115 | 1.274 | 2.440 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.244 | 1.276 | 2.619 |
| source | bfd | cold | 8 | 7 | 30 | 3.455 | 1.514 | 3.405 |
| source | kujo | warm | 8 | 7 | 30 | 1.078 | 0.614 | 3.017 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.086 | 0.615 | 3.018 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.064 | 0.539 | 3.828 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.239 | 0.639 | 2.755 |
| source | bfd | warm | 8 | 7 | 30 | 1.090 | 0.584 | 3.822 |
| wide | kujo | cold | 1 | 0 | 8210 | 2907.652 | 116.115 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 3367.619 | 117.306 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 2255.621 | 114.438 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 4087.220 | 126.239 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 1677.526 | 126.122 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 134.094 | 66.442 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 141.240 | 69.691 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 150.717 | 74.893 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 143.874 | 71.346 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 139.274 | 69.377 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 2436.602 | 226.172 | 4.701 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 13719.460 | 594.489 | 4.998 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 6404.908 | 372.221 | 4.283 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1959.551 | 215.004 | 5.693 |
| wide | bfd | cold | 8 | 7 | 8198 | 1884.770 | 198.785 | 8.067 |
| wide | kujo | warm | 8 | 7 | 8210 | 391.428 | 193.626 | 3.880 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 394.700 | 194.776 | 3.313 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 397.571 | 198.243 | 3.524 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 395.884 | 197.321 | 3.336 |
| wide | bfd | warm | 8 | 7 | 8198 | 405.153 | 202.518 | 6.129 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.470 | 2.489 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.822 | 2.450 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.785 | 2.632 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 15.387 | 2.580 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 5.134 | 2.514 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.584 | 0.606 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.553 | 0.643 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.537 | 0.617 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.539 | 0.612 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.635 | 0.654 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 7.368 | 3.904 | 10.138 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.244 | 2.906 | 2.911 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.346 | 2.883 | 3.612 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.553 | 21.434 | 2.410 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.549 | 3.065 | 3.753 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.028 | 0.842 | 3.701 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.274 | 0.941 | 2.998 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.989 | 0.814 | 4.213 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.265 | 0.973 | 3.055 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.222 | 0.917 | 3.719 |
| generated-default | kujo | cold | 1 | 0 | 314 | 60.052 | 51.310 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 40.928 | 301.539 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 169.967 | 45.147 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 27.808 | 17.746 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 47.828 | 20.069 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 7.555 | 3.606 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 7.252 | 3.475 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 6.715 | 3.113 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 6.675 | 3.119 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 7.086 | 3.128 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 132.216 | 39.997 | 118.564 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 60.765 | 41.084 | 109.736 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 104.711 | 64.680 | 197.587 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 52.991 | 42.725 | 103.925 |
| generated-default | bfd | cold | 8 | 7 | 314 | 49.889 | 40.228 | 92.104 |
| generated-default | kujo | warm | 8 | 7 | 314 | 13.312 | 6.341 | 61.556 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 13.790 | 6.337 | 57.085 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 12.922 | 6.104 | 61.088 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 13.228 | 6.149 | 59.060 |
| generated-default | bfd | warm | 8 | 7 | 314 | 13.784 | 5.900 | 49.959 |
