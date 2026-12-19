Of 38 previous losses, 26 now win. 12 still lose and 25 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.020730 | -0.046436 | -0.009997 | 2.552000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.004077 | -0.037381 | -0.026130 | 2.519000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | Kujo fd | 8 | 0.002877 | -0.047412 | 0.009052 | 0.514000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.162709 | -2.164232 | -0.467739 | 4.349000 | -17 | 0 | -1856 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.000099 | -1.496238 | -1.409772 | 1.494000 | -5 | 0 | -528 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.542868 | -0.058676 | -1.572709 | 1.925000 | -45 | -5 | -824 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | -0.564712 | 0.452092 | -0.886581 | 2.053000 | -36 | -2 | -1056 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.452722 | 0.265779 | -1.751397 | 1.706000 | -32 | -5 | -560 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | 1.308006 | -3.923169 | 2.950571 | 15.574000 | -13 | 0 | -1592 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | 3.987416 | 0.119744 | 2.926342 | 24.903000 | -9 | 0 | -1304 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 0.660423 | -2.087300 | 3.528864 | 24.702000 | -14 | 0 | -1848 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.656495 | 1.396838 | 0.044712 | 12.271000 | 44 | -2 | 64 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.256819 | -0.617792 | -0.557826 | 11.858000 | 35 | -4 | -592 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | 0.175559 | -2.553267 | -0.354736 | 26.761000 | 60 | -5 | -224 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.814777 | -2.015453 | -0.845368 | 23.508000 | 77 | 4 | 584 |
| Production warm | linux-6.12 | sorted | Kujo fd | 8 | -2.324339 | 6.822837 | 7.156495 | 72.612000 | -58 | 1 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 8 | 0.091350 | 0.004523 | -0.325735 | 0.544000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | 2.424227 | 2.998092 | 3.505021 | 30.511000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | 2.665238 | 0.729294 | 1.166768 | 30.121000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | all | kujo find | 1 | 1.076184 | -1.465970 | -0.255260 | 21.018000 | -2 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | metadata | kujo find | 1 | 0.869484 | -6.432625 | -5.230690 | 40.333000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 0.882610 | -6.281004 | -7.766034 | 40.511000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -8.936407 | 6.925194 | 13.397043 | 95.084000 | -13 | 0 | -1400 |
| Production cold | linux-6.12 | all | kujo find | 1 | 3.784484 | -1.497827 | -7.114973 | 95.023000 | -9 | 0 | -1304 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 8.887426 | -22.949086 | -36.910395 | 88.666000 | -12 | 0 | -1592 |
| Production cold | linux-6.12 | regex | kujo find | 1 | -36.780309 | 27.748034 | -17.151923 | 88.894000 | -10 | 0 | -1344 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | -18.311546 | 3.708373 | 2.235752 | 111.919000 | -10 | -1 | -1304 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | -15.837501 | 8.699355 | -2.945341 | 112.048000 | -13 | -1 | -1848 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 11.477235 | 17.595587 | -12.291650 | 88.101000 | -11 | 0 | -1080 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | 0.603621 | 1.245853 | -5.364324 | 132.675000 | -6 | -6 | -1080 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 0.304708 | 5.003355 | 0.151400 | 130.983000 | -25 | -10 | -224 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -0.627679 | 5.628495 | 1.916527 | 131.174000 | -32 | -9 | -1096 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | -0.269058 | 0.502373 | -3.469918 | 151.770000 | -5 | -1 | -184 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | 0.933870 | -7.677947 | -8.574147 | 126.777000 | -15 | -10 | 584 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | 0.532318 | -6.477226 | -7.701693 | 128.443000 | -21 | -10 | -312 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 0.208233 | 6.840114 | -14.018483 | 72.452000 | 7 | 0 | 1552 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 16.219053 | -19.121963 | -5.271895 | 63.715000 | -9 | 0 | -1304 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 14.617321 | -27.264667 | -20.006932 | 62.800000 | -8 | 0 | -1048 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -22.664762 | 7.045017 | 2.693020 | 64.295000 | -10 | 0 | -1344 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -19.365818 | 28.301329 | 13.583190 | 63.176000 | -15 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 3.243794 | -20.523404 | -21.874012 | 117.288000 | -6 | 0 | -1024 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -18.203699 | 3.408449 | 1.480786 | 117.226000 | -11 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 3.488895 | 47.242117 | 12.058447 | 68.584000 | -9 | 0 | -1304 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | -9.263947 | 3.378789 | -13.273598 | 69.476000 | -14 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -32.238087 | 5.052559 | -26.494867 | 58.436000 | -6 | 1 | -536 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.913737 | -15.584951 | -4.339237 | 119.179000 | -20 | -5 | 2016 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 1.323290 | -10.529979 | 0.295062 | 113.241000 | -36 | -7 | 1120 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | -5.461297 | 3.679562 | -5.656111 | 99.569000 | -3 | -9 | -184 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | -6.574168 | 3.125850 | 1.066144 | 96.555000 | -14 | -6 | -1080 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -1.980943 | 2.647506 | 0.995424 | 94.856000 | -4 | -5 | 72 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -0.861403 | 2.179098 | 2.188641 | 98.216000 | -22 | 0 | -224 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -2.678850 | 6.303166 | 2.778811 | 172.600000 | -12 | -21 | 96 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -3.190016 | 6.076221 | -2.260943 | 171.319000 | -13 | -23 | -800 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -2.785165 | 2.866414 | 1.667701 | 110.884000 | -22 | -2 | -184 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | -2.968786 | 0.611988 | -1.779337 | 102.518000 | -13 | -8 | -312 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 1.327281 | -2.647029 | 12.398192 | 56.165000 | -14 | 0 | -1400 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 3.979261 | -17.643038 | -5.978905 | 54.440000 | -19 | 0 | -1680 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 1.044952 | 7.360108 | 11.660311 | 56.976000 | -9 | 0 | -1304 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -3.332506 | 2.925606 | 15.208162 | 55.501000 | -14 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 1.163839 | -3.740554 | -6.613990 | 53.694000 | -11 | 0 | -1080 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | -4.539781 | 2.530399 | 17.285144 | 80.533000 | -18 | -6 | -184 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -5.486770 | 17.904873 | 2.526550 | 81.214000 | -24 | -1 | -1080 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -4.478880 | 0.241081 | -3.631835 | 80.811000 | -3 | -7 | 72 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.521 | 0.644 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 3.311 | 0.678 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 3.463 | 0.867 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.405 | 0.737 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 4.203 | 1.063 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 1.320 | 0.810 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 1.342 | 0.860 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 1.333 | 0.835 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 1.301 | 0.797 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 1.328 | 0.828 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 3.870 | 1.128 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 4.101 | 1.090 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 4.100 | 1.083 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 4.093 | 1.086 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 3.597 | 0.875 | 4.938 |
| source | kujo | warm | 8 | 0 | 30 | 1.321 | 0.792 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 1.329 | 0.838 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 1.338 | 0.823 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 1.250 | 0.845 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 0.993 | 0.598 | 4.371 |
| wide | kujo | cold | 1 | 0 | 8210 | 996.285 | 122.417 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 1137.487 | 188.923 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 1066.028 | 152.707 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 1094.981 | 167.512 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 1079.569 | 168.874 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 182.351 | 90.578 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 200.490 | 99.789 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 199.659 | 98.760 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 218.899 | 109.090 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 184.148 | 91.398 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 887.945 | 141.814 | 6.397 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 929.615 | 150.305 | 5.622 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1033.215 | 158.964 | 6.875 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1388.239 | 151.126 | 7.788 |
| wide | bfd | cold | 8 | 7 | 8198 | 905.251 | 146.095 | 4.920 |
| wide | kujo | warm | 8 | 7 | 8210 | 305.474 | 150.289 | 4.955 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 306.019 | 150.360 | 4.702 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 298.436 | 147.972 | 4.589 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 301.364 | 150.215 | 3.862 |
| wide | bfd | warm | 8 | 7 | 8198 | 305.170 | 149.784 | 7.591 |
| source-default | kujo | cold | 1 | 0 | 30 | 4.421 | 2.846 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 4.082 | 3.268 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 4.029 | 3.729 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 4.196 | 3.672 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 4.322 | 3.388 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 1.322 | 1.562 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 1.111 | 1.294 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 1.316 | 1.582 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.804 | 1.339 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.599 | 1.027 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 3.311 | 2.678 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 4.237 | 3.527 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 3.793 | 3.527 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 4.152 | 3.516 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.544 | 3.214 | 7.131 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.535 | 0.974 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 1.382 | 1.590 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 1.011 | 1.387 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 1.344 | 1.567 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.935 | 1.335 | 3.423 |
| generated-default | kujo | cold | 1 | 0 | 314 | 45.636 | 23.073 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 44.491 | 24.481 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 42.497 | 22.491 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 44.780 | 23.891 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 43.078 | 24.322 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 9.021 | 5.018 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 14.370 | 7.579 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 11.419 | 6.180 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 10.644 | 5.737 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 14.432 | 7.628 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 75.399 | 37.980 | 146.147 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 73.811 | 38.286 | 157.357 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 69.984 | 35.206 | 154.603 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 70.977 | 37.609 | 173.716 |
| generated-default | bfd | cold | 8 | 7 | 314 | 70.029 | 35.770 | 99.908 |
| generated-default | kujo | warm | 8 | 7 | 314 | 11.345 | 6.094 | 86.878 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 12.561 | 6.665 | 107.539 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 12.684 | 6.136 | 105.887 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 12.229 | 5.868 | 94.353 |
| generated-default | bfd | warm | 8 | 7 | 314 | 12.936 | 6.523 | 118.057 |
