Of 24 previous losses, 14 now win. 10 still lose and 19 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039256 | -0.024139 | 0.002826 | 0.913000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | 0.153490 | -0.074591 | 0.006005 | 0.688000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | extension | kujo find | 1 | -0.068257 | 0.033107 | 0.051535 | 0.744000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | -0.083412 | 0.010355 | 0.001883 | 2.597000 | -1 | 2 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.612551 | 0.094097 | -0.122448 | 4.936000 | -6 | 0 | -1232 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.444043 | 0.249460 | -0.163330 | 4.840000 | -13 | 0 | -1600 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.058370 | 0.356967 | -0.053797 | 3.499000 | -7 | 3 | -736 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.432177 | -0.005940 | 1.147714 | 6.113000 | 6 | -4 | -1104 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 3.621377 | -4.665385 | 0.647173 | 25.422000 | -15 | 0 | -1600 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 1 | -0.524695 | 0.302183 | 3.142261 | 15.475000 | -8 | 0 | -1504 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 5.653307 | -1.464072 | 1.333335 | 15.355000 | -15 | 0 | -1872 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -0.127492 | 0.007901 | -0.422485 | 12.820000 | 7 | -8 | -752 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.979631 | -0.967801 | 0.014216 | 25.195000 | 40 | 12 | -1112 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.664388 | -0.458098 | -0.169337 | 23.951000 | 39 | -4 | -1088 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 96.623007 | 4.471565 | 67.619957 | 379.556000 | -116 | -72 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 78.482659 | 4.366574 | 120.374048 | 379.343000 | -123 | -67 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | 0.052413 | -0.076070 | -0.016641 | 0.584000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 8 | -0.003186 | 0.001969 | 0.023067 | 0.578000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | all | kujo find | 8 | -1.020329 | 2.178520 | 3.564431 | 30.133000 | -70 | -29 | 0 |
| Production warm | kubernetes-v1.32.0 | all | Kujo fd | 8 | -1.056899 | 0.253424 | 1.723766 | 30.377000 | -68 | -21 | 0 |
| Production cold | linux-6.12 | all | kujo find | 1 | 36.681112 | 20.986614 | 17.970770 | 98.422000 | -6 | 0 | -1232 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -6.187464 | 17.450480 | 0.833147 | 95.471000 | -13 | 0 | -1600 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -3.182178 | 17.615187 | 23.728360 | 92.104000 | -3 | 0 | -1192 |
| Production cold | linux-6.12 | regex | kujo find | 1 | -13.525646 | 2.188671 | -4.841030 | 88.460000 | -6 | 0 | -1216 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 10.526187 | 1.479602 | -10.031181 | 88.357000 | -13 | 0 | -1616 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -1.843498 | 0.240673 | 0.209798 | 139.768000 | -53 | -21 | -1088 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -1.704468 | 1.021856 | 1.369056 | 140.580000 | -61 | -10 | -1536 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -8.629735 | 4.269698 | -14.677071 | 72.908000 | -2 | 1 | 848 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 9.259499 | -3.570044 | -16.296538 | 64.807000 | -6 | 0 | -1232 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 6.858518 | 1.717559 | 8.525615 | 64.466000 | -13 | 0 | -1600 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -35.933268 | 18.117364 | 6.242719 | 63.906000 | -4 | 0 | -1208 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -0.463645 | 3.887508 | -0.715825 | 64.395000 | -13 | 0 | -1600 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -106.786839 | 7.157857 | 6.602025 | 111.700000 | -3 | 0 | -1000 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 21.557749 | 0.772302 | 3.911851 | 78.372000 | -4 | 0 | -1232 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 40.456485 | -18.603729 | -9.308060 | 74.257000 | -11 | 0 | -1600 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -27.590557 | 18.832326 | 11.592552 | 63.429000 | -8 | 0 | -1504 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -23.082079 | 17.365075 | 17.933898 | 64.719000 | -15 | 0 | -1872 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.071358 | -6.359948 | -2.987090 | 123.131000 | -33 | 0 | 1600 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.297011 | 1.041740 | 3.838249 | 121.235000 | -44 | -26 | 824 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 2.014935 | -6.644518 | -3.445715 | 106.447000 | -48 | -3 | -1824 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.159193 | -3.008380 | -0.245454 | 119.728000 | -29 | -11 | -1552 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 14.052001 | -33.626303 | 0.906164 | 55.493000 | -18 | 0 | -1792 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -2.628010 | 0.232073 | 27.108488 | 56.875000 | -3 | 0 | -1192 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.263 | 2.235 | 9.017 | 9.028 | 9.340 |
| kujo-source | default | Kujo fd | 11.222 | 2.120 | 9.009 | 9.063 | 9.102 |
| kujo-source | default | Paired kujo find | 11.620 | 2.176 | 9.390 | 9.484 | 9.612 |
| kujo-source | default | Paired Kujo fd | 11.731 | 2.142 | 9.102 | 9.577 | 9.687 |
| kujo-source | default | Blood bfd | 12.483 | 2.272 | 9.137 | 10.234 | 11.022 |
| kujo-source | all | kujo find | 7.979 | 1.635 | 6.160 | 6.343 | 6.421 |
| kujo-source | all | Kujo fd | 7.455 | 1.516 | 5.896 | 5.935 | 5.971 |
| kujo-source | all | Paired kujo find | 8.051 | 1.536 | 6.276 | 6.482 | 7.415 |
| kujo-source | all | Paired Kujo fd | 8.119 | 1.527 | 6.286 | 6.592 | 7.350 |
| kujo-source | all | Blood bfd | 9.211 | 1.813 | 6.972 | 7.440 | 7.836 |
| kujo-source | extension | kujo find | 9.065 | 1.678 | 7.114 | 7.412 | 7.704 |
| kujo-source | extension | Kujo fd | 8.407 | 1.553 | 5.959 | 6.752 | 7.021 |
| kujo-source | extension | Paired kujo find | 9.358 | 1.633 | 7.430 | 7.681 | 7.734 |
| kujo-source | extension | Paired Kujo fd | 8.901 | 1.639 | 7.242 | 7.343 | 7.351 |
| kujo-source | extension | Blood bfd | 9.756 | 1.859 | 7.761 | 7.909 | 7.986 |
| kujo-source | regex | kujo find | 8.739 | 1.585 | 7.121 | 7.143 | 7.331 |
| kujo-source | regex | Kujo fd | 8.145 | 1.428 | 6.516 | 6.651 | 7.008 |
| kujo-source | regex | Paired kujo find | 8.928 | 1.602 | 7.299 | 7.332 | 7.385 |
| kujo-source | regex | Paired Kujo fd | 9.082 | 1.531 | 7.187 | 7.472 | 7.598 |
| kujo-source | regex | Blood bfd | 9.943 | 1.972 | 7.945 | 8.074 | 9.155 |
| kujo-source | metadata | kujo find | 9.362 | 2.100 | 7.140 | 7.222 | 7.440 |
| kujo-source | metadata | Kujo fd | 8.739 | 1.870 | 6.764 | 6.869 | 7.094 |
| kujo-source | metadata | Paired kujo find | 9.492 | 2.006 | 7.406 | 7.465 | 7.501 |
| kujo-source | metadata | Paired Kujo fd | 9.312 | 1.977 | 7.335 | 7.375 | 8.107 |
| kujo-source | metadata | Blood bfd | 10.092 | 2.306 | 7.725 | 7.786 | 8.074 |
| kujo-source | sorted | kujo find | 31.963 | 4.936 | 25.522 | 27.027 | 27.776 |
| kujo-source | sorted | Kujo fd | 32.119 | 4.840 | 26.933 | 27.229 | 27.479 |
| kujo-source | sorted | Paired kujo find | 32.086 | 4.855 | 26.912 | 27.231 | 27.665 |
| kujo-source | sorted | Paired Kujo fd | 32.282 | 4.702 | 25.825 | 27.580 | 27.639 |
| kujo-source | sorted | Blood bfd | 31.869 | 5.228 | 26.641 | 26.698 | 28.027 |
| kujo-source | traversal-only | kujo find | 8.609 | 1.545 | 7.064 | 7.102 | 7.824 |
| kujo-source | traversal-only | Kujo fd | 8.109 | 1.431 | 6.395 | 6.714 | 6.973 |
| kujo-source | traversal-only | Paired kujo find | 8.777 | 1.552 | 7.190 | 7.271 | 7.414 |
| kujo-source | traversal-only | Paired Kujo fd | 8.628 | 1.543 | 6.954 | 7.085 | 7.157 |
| kujo-source | traversal-only | Blood bfd | 9.565 | 1.922 | 7.540 | 7.690 | 7.750 |
| kujo-source | first | kujo find | 7.387 | 1.294 | 5.864 | 6.072 | 6.244 |
| kujo-source | first | Kujo fd | 6.973 | 1.307 | 5.390 | 5.627 | 5.674 |
| kujo-source | first | Paired kujo find | 7.423 | 1.320 | 6.103 | 6.184 | 6.247 |
| kujo-source | first | Paired Kujo fd | 7.408 | 1.270 | 6.070 | 6.115 | 8.146 |
| kujo-source | first | Blood bfd | 8.522 | 1.621 | 6.767 | 6.901 | 7.216 |
| kujo-source | startup | kujo find | 6.288 | 1.126 | 5.132 | 5.162 | 5.609 |
| kujo-source | startup | Kujo fd | 6.200 | 1.110 | 4.972 | 5.050 | 5.287 |
| kujo-source | startup | Paired kujo find | 6.672 | 1.101 | 5.525 | 5.561 | 6.485 |
| kujo-source | startup | Paired Kujo fd | 7.256 | 1.129 | 5.743 | 6.127 | 6.437 |
| kujo-source | startup | Blood bfd | 7.735 | 1.430 | 6.222 | 6.298 | 6.342 |
| generated-30000 | default | kujo find | 35.496 | 8.006 | 27.490 | 27.543 | 32.775 |
| generated-30000 | default | Kujo fd | 33.655 | 7.690 | 25.479 | 25.673 | 26.185 |
| generated-30000 | default | Paired kujo find | 34.241 | 7.731 | 25.780 | 26.510 | 27.111 |
| generated-30000 | default | Paired Kujo fd | 33.900 | 7.900 | 25.573 | 26.000 | 26.531 |
| generated-30000 | default | Blood bfd | 35.723 | 8.655 | 25.354 | 26.824 | 27.113 |
| generated-30000 | all | kujo find | 67.129 | 16.437 | 49.780 | 50.692 | 53.931 |
| generated-30000 | all | Kujo fd | 64.996 | 16.187 | 48.809 | 49.257 | 52.229 |
| generated-30000 | all | Paired kujo find | 67.607 | 16.208 | 50.319 | 51.535 | 51.797 |
| generated-30000 | all | Paired Kujo fd | 65.182 | 16.079 | 49.103 | 49.510 | 50.226 |
| generated-30000 | all | Blood bfd | 67.320 | 16.899 | 50.154 | 50.708 | 51.603 |
| generated-30000 | extension | kujo find | 64.488 | 15.090 | 48.478 | 49.304 | 49.624 |
| generated-30000 | extension | Kujo fd | 66.905 | 15.408 | 49.085 | 51.089 | 51.766 |
| generated-30000 | extension | Paired kujo find | 68.788 | 15.053 | 49.876 | 52.955 | 62.480 |
| generated-30000 | extension | Paired Kujo fd | 65.391 | 15.361 | 49.873 | 50.030 | 50.916 |
| generated-30000 | extension | Blood bfd | 68.971 | 16.823 | 51.043 | 51.744 | 52.501 |
| generated-30000 | regex | kujo find | 65.534 | 15.488 | 48.231 | 50.013 | 50.046 |
| generated-30000 | regex | Kujo fd | 65.894 | 15.355 | 48.765 | 49.969 | 51.425 |
| generated-30000 | regex | Paired kujo find | 64.758 | 15.268 | 48.467 | 49.583 | 49.589 |
| generated-30000 | regex | Paired Kujo fd | 64.809 | 15.414 | 48.990 | 49.209 | 50.671 |
| generated-30000 | regex | Blood bfd | 67.405 | 17.590 | 49.815 | 49.961 | 52.269 |
| generated-30000 | metadata | kujo find | 131.830 | 84.016 | 47.537 | 47.634 | 47.814 |
| generated-30000 | metadata | Kujo fd | 131.620 | 84.150 | 47.319 | 47.470 | 47.889 |
| generated-30000 | metadata | Paired kujo find | 133.258 | 84.792 | 47.821 | 47.871 | 50.107 |
| generated-30000 | metadata | Paired Kujo fd | 135.005 | 85.861 | 48.061 | 48.433 | 50.266 |
| generated-30000 | metadata | Blood bfd | 136.140 | 87.554 | 48.318 | 48.586 | 49.174 |
| generated-30000 | sorted | kujo find | 87.480 | 25.635 | 61.829 | 61.845 | 62.445 |
| generated-30000 | sorted | Kujo fd | 86.731 | 25.422 | 61.007 | 61.626 | 63.508 |
| generated-30000 | sorted | Paired kujo find | 86.358 | 25.763 | 60.134 | 60.595 | 63.158 |
| generated-30000 | sorted | Paired Kujo fd | 86.084 | 25.229 | 60.536 | 60.986 | 63.104 |
| generated-30000 | sorted | Blood bfd | 91.396 | 27.214 | 61.030 | 64.632 | 65.710 |
| generated-30000 | traversal-only | kujo find | 67.523 | 15.475 | 49.831 | 52.228 | 63.947 |
| generated-30000 | traversal-only | Kujo fd | 65.757 | 15.355 | 49.279 | 50.393 | 50.553 |
| generated-30000 | traversal-only | Paired kujo find | 64.381 | 14.792 | 48.226 | 49.538 | 50.436 |
| generated-30000 | traversal-only | Paired Kujo fd | 64.424 | 15.136 | 47.992 | 49.288 | 50.080 |
| generated-30000 | traversal-only | Blood bfd | 67.221 | 16.228 | 49.314 | 50.582 | 50.993 |
| generated-30000 | first | kujo find | 7.479 | 1.265 | 5.887 | 6.233 | 6.456 |
| generated-30000 | first | Kujo fd | 6.649 | 1.168 | 5.309 | 5.481 | 5.560 |
| generated-30000 | first | Paired kujo find | 7.705 | 1.336 | 6.179 | 6.352 | 6.593 |
| generated-30000 | first | Paired Kujo fd | 7.242 | 1.286 | 5.928 | 5.947 | 6.058 |
| generated-30000 | first | Blood bfd | 8.538 | 1.616 | 6.762 | 6.884 | 6.984 |
| generated-30000 | startup | kujo find | 6.566 | 1.133 | 5.244 | 5.464 | 5.475 |
| generated-30000 | startup | Kujo fd | 6.413 | 1.111 | 5.063 | 5.253 | 5.432 |
| generated-30000 | startup | Paired kujo find | 6.752 | 1.116 | 5.501 | 5.578 | 5.853 |
| generated-30000 | startup | Paired Kujo fd | 6.935 | 1.142 | 5.582 | 5.793 | 6.851 |
| generated-30000 | startup | Blood bfd | 7.908 | 1.413 | 6.219 | 6.502 | 6.614 |
| linux-6.12 | default | kujo find | 583.368 | 97.265 | 469.586 | 484.274 | 555.136 |
| linux-6.12 | default | Kujo fd | 573.983 | 99.567 | 471.463 | 475.771 | 557.760 |
| linux-6.12 | default | Paired kujo find | 567.658 | 99.659 | 449.744 | 467.999 | 508.012 |
| linux-6.12 | default | Paired Kujo fd | 587.455 | 102.657 | 450.638 | 485.755 | 491.273 |
| linux-6.12 | default | Blood bfd | 589.707 | 100.029 | 474.787 | 491.199 | 499.910 |
| linux-6.12 | all | kujo find | 614.148 | 98.422 | 474.330 | 514.083 | 565.708 |
| linux-6.12 | all | Kujo fd | 610.612 | 95.471 | 452.683 | 511.722 | 557.178 |
| linux-6.12 | all | Paired kujo find | 596.177 | 94.857 | 490.111 | 503.266 | 508.166 |
| linux-6.12 | all | Paired Kujo fd | 609.779 | 96.646 | 479.359 | 513.612 | 523.414 |
| linux-6.12 | all | Blood bfd | 593.162 | 97.801 | 428.551 | 495.361 | 583.751 |
| linux-6.12 | extension | kujo find | 581.839 | 92.104 | 454.654 | 491.955 | 535.432 |
| linux-6.12 | extension | Kujo fd | 557.393 | 86.918 | 452.545 | 465.709 | 560.610 |
| linux-6.12 | extension | Paired kujo find | 558.111 | 91.250 | 440.669 | 464.132 | 597.754 |
| linux-6.12 | extension | Paired Kujo fd | 554.176 | 90.723 | 437.520 | 463.453 | 568.753 |
| linux-6.12 | extension | Blood bfd | 564.224 | 94.618 | 435.768 | 468.845 | 498.603 |
| linux-6.12 | regex | kujo find | 492.706 | 88.460 | 395.390 | 404.246 | 491.233 |
| linux-6.12 | regex | Kujo fd | 491.997 | 88.357 | 402.975 | 404.466 | 432.642 |
| linux-6.12 | regex | Paired kujo find | 497.547 | 88.574 | 402.137 | 407.347 | 468.677 |
| linux-6.12 | regex | Paired Kujo fd | 502.028 | 87.522 | 399.406 | 416.714 | 446.391 |
| linux-6.12 | regex | Blood bfd | 490.517 | 93.224 | 395.702 | 398.638 | 442.544 |
| linux-6.12 | metadata | kujo find | 693.408 | 271.639 | 395.435 | 421.087 | 479.938 |
| linux-6.12 | metadata | Kujo fd | 697.667 | 270.762 | 395.818 | 424.639 | 504.043 |
| linux-6.12 | metadata | Paired kujo find | 692.484 | 269.735 | 395.925 | 419.869 | 509.638 |
| linux-6.12 | metadata | Paired Kujo fd | 703.873 | 269.185 | 399.033 | 430.515 | 520.060 |
| linux-6.12 | metadata | Blood bfd | 706.268 | 279.022 | 396.863 | 426.336 | 517.762 |
| linux-6.12 | sorted | kujo find | 534.935 | 112.033 | 402.818 | 422.902 | 434.001 |
| linux-6.12 | sorted | Kujo fd | 532.593 | 111.802 | 401.809 | 420.438 | 436.439 |
| linux-6.12 | sorted | Paired kujo find | 539.121 | 112.588 | 406.333 | 427.663 | 473.828 |
| linux-6.12 | sorted | Paired Kujo fd | 538.777 | 112.303 | 413.404 | 424.997 | 428.878 |
| linux-6.12 | sorted | Blood bfd | 535.351 | 116.193 | 405.929 | 419.158 | 473.939 |
| linux-6.12 | traversal-only | kujo find | 493.432 | 88.541 | 399.806 | 404.368 | 459.232 |
| linux-6.12 | traversal-only | Kujo fd | 499.140 | 88.266 | 407.593 | 411.281 | 428.105 |
| linux-6.12 | traversal-only | Paired kujo find | 508.355 | 87.350 | 411.085 | 421.468 | 475.796 |
| linux-6.12 | traversal-only | Paired Kujo fd | 515.457 | 87.379 | 418.063 | 428.130 | 446.138 |
| linux-6.12 | traversal-only | Blood bfd | 518.984 | 93.176 | 410.700 | 426.352 | 435.634 |
| linux-6.12 | first | kujo find | 7.885 | 1.423 | 5.951 | 6.462 | 7.182 |
| linux-6.12 | first | Kujo fd | 6.958 | 1.282 | 5.422 | 5.635 | 6.080 |
| linux-6.12 | first | Paired kujo find | 8.041 | 1.428 | 6.201 | 6.569 | 7.343 |
| linux-6.12 | first | Paired Kujo fd | 7.684 | 1.372 | 6.112 | 6.312 | 6.504 |
| linux-6.12 | first | Blood bfd | 8.958 | 1.682 | 7.005 | 7.187 | 7.339 |
| linux-6.12 | startup | kujo find | 6.680 | 1.221 | 5.237 | 5.486 | 5.557 |
| linux-6.12 | startup | Kujo fd | 6.740 | 1.212 | 5.194 | 5.546 | 5.713 |
| linux-6.12 | startup | Paired kujo find | 6.960 | 1.269 | 5.554 | 5.687 | 5.794 |
| linux-6.12 | startup | Paired Kujo fd | 7.013 | 1.302 | 5.487 | 5.705 | 6.101 |
| linux-6.12 | startup | Blood bfd | 8.108 | 1.534 | 6.407 | 6.574 | 6.816 |
| kubernetes-v1.32.0 | default | kujo find | 406.825 | 72.816 | 329.698 | 332.905 | 349.643 |
| kubernetes-v1.32.0 | default | Kujo fd | 415.078 | 72.908 | 330.786 | 342.048 | 353.034 |
| kubernetes-v1.32.0 | default | Paired kujo find | 405.022 | 72.487 | 326.209 | 332.535 | 350.890 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 429.755 | 72.971 | 328.327 | 355.388 | 365.843 |
| kubernetes-v1.32.0 | default | Blood bfd | 410.808 | 76.869 | 326.684 | 333.488 | 356.402 |
| kubernetes-v1.32.0 | all | kujo find | 390.093 | 64.807 | 318.918 | 323.443 | 380.678 |
| kubernetes-v1.32.0 | all | Kujo fd | 395.381 | 64.466 | 319.972 | 330.915 | 352.193 |
| kubernetes-v1.32.0 | all | Paired kujo find | 406.390 | 64.725 | 320.142 | 341.665 | 350.209 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 386.855 | 64.169 | 318.446 | 323.204 | 375.301 |
| kubernetes-v1.32.0 | all | Blood bfd | 393.663 | 66.687 | 319.126 | 328.035 | 352.951 |
| kubernetes-v1.32.0 | extension | kujo find | 437.406 | 63.906 | 334.827 | 373.985 | 398.981 |
| kubernetes-v1.32.0 | extension | Kujo fd | 423.176 | 64.395 | 342.001 | 358.781 | 400.195 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 431.163 | 64.481 | 320.858 | 364.109 | 379.336 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 423.892 | 66.182 | 322.542 | 356.595 | 389.335 |
| kubernetes-v1.32.0 | extension | Blood bfd | 419.289 | 63.945 | 335.705 | 355.344 | 393.226 |
| kubernetes-v1.32.0 | regex | kujo find | 386.276 | 60.322 | 319.101 | 322.256 | 333.112 |
| kubernetes-v1.32.0 | regex | Kujo fd | 383.676 | 61.608 | 317.648 | 321.220 | 333.921 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 385.889 | 61.192 | 319.525 | 323.525 | 334.998 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 381.358 | 60.661 | 317.344 | 322.012 | 323.598 |
| kubernetes-v1.32.0 | regex | Blood bfd | 386.646 | 64.122 | 319.076 | 321.707 | 331.872 |
| kubernetes-v1.32.0 | metadata | kujo find | 443.465 | 111.700 | 319.471 | 332.485 | 339.215 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 433.577 | 112.337 | 319.808 | 322.130 | 339.648 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 436.863 | 111.260 | 322.338 | 325.580 | 336.599 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 438.979 | 112.165 | 319.603 | 326.814 | 334.564 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 436.307 | 116.280 | 316.826 | 321.226 | 346.977 |
| kubernetes-v1.32.0 | sorted | kujo find | 506.812 | 78.372 | 340.728 | 427.923 | 438.222 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 487.436 | 74.257 | 343.859 | 411.232 | 456.214 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 502.900 | 77.324 | 349.468 | 424.137 | 445.179 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 496.744 | 77.917 | 391.097 | 417.041 | 476.633 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 506.040 | 78.474 | 358.547 | 426.731 | 458.436 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 468.513 | 63.429 | 383.033 | 403.180 | 426.476 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 467.046 | 64.719 | 388.034 | 403.526 | 409.612 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 456.921 | 64.782 | 386.372 | 393.974 | 469.126 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 449.112 | 63.774 | 370.209 | 385.338 | 398.350 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 449.681 | 67.856 | 380.669 | 381.833 | 438.842 |
| kubernetes-v1.32.0 | first | kujo find | 8.197 | 1.426 | 6.696 | 6.776 | 6.860 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.482 | 1.341 | 5.900 | 6.118 | 6.270 |
| kubernetes-v1.32.0 | first | Paired kujo find | 8.640 | 1.430 | 6.933 | 7.210 | 7.285 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.969 | 1.387 | 6.427 | 6.560 | 6.896 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.601 | 1.684 | 7.338 | 7.731 | 8.617 |
| kubernetes-v1.32.0 | startup | kujo find | 6.988 | 1.241 | 5.586 | 5.712 | 6.603 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.986 | 1.203 | 5.629 | 5.802 | 6.100 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.243 | 1.268 | 5.855 | 5.944 | 6.117 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 7.454 | 1.245 | 6.054 | 6.143 | 6.814 |
| kubernetes-v1.32.0 | startup | Blood bfd | 9.265 | 1.488 | 6.873 | 7.649 | 8.083 |
| generated-wide-16384 | default | kujo find | 416.974 | 54.247 | 95.760 | 362.727 | 437.067 |
| generated-wide-16384 | default | Kujo fd | 441.758 | 55.493 | 355.925 | 386.295 | 495.393 |
| generated-wide-16384 | default | Paired kujo find | 460.085 | 58.564 | 356.809 | 401.521 | 462.131 |
| generated-wide-16384 | default | Paired Kujo fd | 440.852 | 55.922 | 355.549 | 383.645 | 409.437 |
| generated-wide-16384 | default | Blood bfd | 475.384 | 57.877 | 354.011 | 415.615 | 477.114 |
| generated-wide-16384 | all | kujo find | 419.688 | 55.800 | 358.993 | 364.134 | 365.791 |
| generated-wide-16384 | all | Kujo fd | 417.390 | 56.073 | 356.093 | 360.817 | 376.078 |
| generated-wide-16384 | all | Paired kujo find | 421.577 | 55.204 | 357.601 | 366.373 | 415.130 |
| generated-wide-16384 | all | Paired Kujo fd | 416.946 | 55.197 | 353.804 | 359.980 | 391.330 |
| generated-wide-16384 | all | Blood bfd | 423.220 | 56.513 | 358.144 | 366.739 | 377.254 |
| generated-wide-16384 | extension | kujo find | 427.501 | 56.875 | 339.876 | 370.146 | 399.838 |
| generated-wide-16384 | extension | Kujo fd | 418.031 | 55.896 | 346.686 | 364.262 | 367.635 |
| generated-wide-16384 | extension | Paired kujo find | 400.393 | 56.134 | 339.144 | 343.849 | 362.333 |
| generated-wide-16384 | extension | Paired Kujo fd | 396.655 | 54.665 | 336.324 | 341.990 | 356.184 |
| generated-wide-16384 | extension | Blood bfd | 427.269 | 58.705 | 338.814 | 368.318 | 405.491 |
| generated-wide-16384 | traversal-only | kujo find | 451.478 | 58.213 | 349.393 | 391.915 | 399.220 |
| generated-wide-16384 | traversal-only | Kujo fd | 459.774 | 57.851 | 357.987 | 400.466 | 414.238 |
| generated-wide-16384 | traversal-only | Paired kujo find | 459.233 | 60.170 | 343.147 | 398.613 | 425.097 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 444.336 | 58.572 | 341.382 | 385.764 | 454.041 |
| generated-wide-16384 | traversal-only | Blood bfd | 463.482 | 61.401 | 343.691 | 400.631 | 411.980 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.643 | 0.733 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.683 | 0.656 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.757 | 0.819 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.526 | 0.598 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.596 | 0.724 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.184 | 0.170 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.189 | 0.126 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.393 | 0.219 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.182 | 0.188 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.279 | 0.196 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 2.482 | 0.961 | 3.017 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.526 | 0.859 | 1.393 |
| source | kujo-fd | cold | 8 | 7 | 30 | 2.260 | 1.052 | 3.096 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.389 | 0.818 | 1.302 |
| source | bfd | cold | 8 | 7 | 30 | 1.249 | 0.884 | 2.161 |
| source | kujo | warm | 8 | 7 | 30 | 0.854 | 0.274 | 1.761 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.506 | 0.388 | 1.115 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.522 | 0.347 | 1.643 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.456 | 0.319 | 1.217 |
| source | bfd | warm | 8 | 7 | 30 | 0.736 | 0.425 | 1.614 |
| wide | kujo | cold | 1 | 0 | 8210 | 456.539 | 87.794 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 421.549 | 78.628 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 368.025 | 53.119 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 434.394 | 56.755 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 393.527 | 65.994 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 36.457 | 17.978 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 40.693 | 20.087 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 38.938 | 19.084 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 42.509 | 21.033 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 44.325 | 21.825 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 462.746 | 85.141 | 3.284 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 440.375 | 85.124 | 2.469 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 442.071 | 84.921 | 2.983 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 439.961 | 85.877 | 2.027 |
| wide | bfd | cold | 8 | 7 | 8198 | 439.361 | 85.402 | 3.359 |
| wide | kujo | warm | 8 | 7 | 8210 | 149.121 | 74.385 | 1.673 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 147.627 | 73.056 | 1.695 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 150.147 | 74.803 | 1.916 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 145.692 | 72.980 | 5.562 |
| wide | bfd | warm | 8 | 7 | 8198 | 147.553 | 74.439 | 2.374 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.136 | 3.000 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.144 | 2.980 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.627 | 3.453 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.794 | 3.423 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.209 | 2.954 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.316 | 0.324 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.226 | 0.525 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.389 | 0.382 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.403 | 0.396 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.240 | 0.253 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.584 | 4.315 | 3.537 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.681 | 3.548 | 1.802 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 1.282 | 3.541 | 2.629 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.497 | 3.552 | 1.913 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.528 | 3.266 | 2.385 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.499 | 0.641 | 1.811 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.419 | 0.366 | 1.498 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.522 | 0.584 | 2.275 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.516 | 0.370 | 1.556 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.468 | 0.442 | 1.948 |
| generated-default | kujo | cold | 1 | 0 | 314 | 19.481 | 13.423 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 13.604 | 9.992 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 17.829 | 11.892 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 19.695 | 13.359 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 14.857 | 11.161 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 3.484 | 1.481 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.512 | 1.136 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.512 | 1.094 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.496 | 1.047 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 4.761 | 1.764 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 19.509 | 14.582 | 44.338 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 19.114 | 14.927 | 48.519 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 19.066 | 14.673 | 45.292 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 19.364 | 15.124 | 46.290 |
| generated-default | bfd | cold | 8 | 7 | 314 | 20.550 | 15.998 | 63.865 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.944 | 2.549 | 17.775 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.661 | 2.591 | 17.370 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.845 | 2.788 | 16.737 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 6.443 | 2.810 | 18.404 |
| generated-default | bfd | warm | 8 | 7 | 314 | 6.828 | 2.456 | 16.761 |
