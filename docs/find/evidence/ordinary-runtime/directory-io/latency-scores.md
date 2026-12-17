| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 35/36 | 35/36 | 36/36 |
| Synthetic cold | 28/36 | 34/36 | 24/36 | 31/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 35/36 | 36/36 | 35/36 |
| Production cold | 26/36 | 32/36 | 24/36 | 32/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 8/8 | 8/8 | 7/8 | 8/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.032 | 0.997 | 1.011 | 0.967 | 0.985 | 3.252 | — |
| Synthetic warm | kujo-source | all | 1 | 0.753 | 0.729 | 0.734 | 0.686 | 0.802 | 1.776 | 0.899 |
| Synthetic warm | kujo-source | extension | 1 | 0.742 | 0.720 | 0.740 | 0.699 | 0.798 | 1.949 | 0.942 |
| Synthetic warm | kujo-source | regex | 1 | 0.676 | 0.664 | 0.710 | 0.672 | 0.799 | 1.772 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.852 | 0.786 | 0.819 | 0.825 | 0.884 | 2.117 | 0.961 |
| Synthetic warm | kujo-source | sorted | 1 | 1.891 | 1.902 | 1.925 | 1.903 | 1.944 | 2.870 | 1.916 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.684 | 0.661 | 0.717 | 0.698 | 0.804 | 1.580 | 0.846 |
| Synthetic warm | kujo-source | first | 1 | 0.600 | 0.605 | 0.599 | 0.578 | 0.639 | 1.418 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.595 | 0.575 | 0.600 | 0.601 | 0.621 | 0.977 | — |
| Synthetic warm | kujo-source | default | 8 | 1.382 | 1.326 | 1.008 | 0.965 | 1.414 | 5.456 | — |
| Synthetic warm | kujo-source | all | 8 | 0.732 | 0.750 | 0.727 | 0.705 | 1.168 | 3.994 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.771 | 0.735 | 0.759 | 0.727 | 1.165 | 3.368 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.678 | 0.685 | 0.734 | 0.669 | 1.193 | 4.085 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.825 | 0.818 | 0.811 | 0.817 | 1.273 | 4.406 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.885 | 1.871 | 1.914 | 1.877 | 2.374 | 4.321 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.720 | 0.703 | 0.698 | 0.695 | 1.185 | 3.047 | — |
| Synthetic warm | kujo-source | first | 8 | 0.631 | 0.625 | 0.627 | 0.623 | 0.680 | 1.971 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.598 | 0.597 | 0.579 | 0.584 | 0.602 | 0.974 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.453 | 2.400 | 2.437 | 2.420 | 2.610 | 7.554 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.604 | 7.614 | 7.602 | 7.583 | 8.505 | 17.840 | 10.855 |
| Synthetic warm | generated-30000 | extension | 1 | 7.135 | 7.083 | 7.029 | 7.068 | 7.616 | 16.686 | 16.618 |
| Synthetic warm | generated-30000 | regex | 1 | 7.051 | 7.060 | 7.069 | 7.043 | 8.487 | 17.601 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 21.130 | 21.481 | 21.739 | 22.153 | 22.908 | 49.656 | 24.611 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.610 | 13.530 | 13.625 | 13.625 | 14.253 | 22.459 | 15.605 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.863 | 6.771 | 6.738 | 6.718 | 7.846 | 13.780 | 14.033 |
| Synthetic warm | generated-30000 | first | 1 | 0.617 | 0.604 | 0.620 | 0.590 | 0.649 | 1.543 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.601 | 0.594 | 0.626 | 0.573 | 0.628 | 0.984 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.091 | 2.122 | 2.014 | 2.070 | 2.348 | 7.049 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.411 | 4.414 | 4.319 | 4.606 | 4.864 | 11.266 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.009 | 4.173 | 3.955 | 4.046 | 4.351 | 9.715 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.040 | 3.985 | 4.156 | 4.165 | 4.693 | 11.096 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.543 | 8.496 | 8.482 | 8.369 | 9.477 | 20.737 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.874 | 10.687 | 10.584 | 10.417 | 11.094 | 15.739 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.726 | 3.724 | 4.106 | 3.744 | 4.286 | 8.297 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.608 | 0.625 | 0.623 | 0.621 | 0.690 | 3.216 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.609 | 0.617 | 0.608 | 0.596 | 0.619 | 0.979 | — |
| Synthetic cold | kujo-source | default | 1 | 12.218 | 10.867 | 12.055 | 10.929 | 11.234 | 18.832 | — |
| Synthetic cold | kujo-source | all | 1 | 7.939 | 7.613 | 8.603 | 7.723 | 8.841 | 13.317 | 14.168 |
| Synthetic cold | kujo-source | extension | 1 | 8.911 | 8.824 | 9.322 | 8.873 | 10.178 | 15.773 | 18.789 |
| Synthetic cold | kujo-source | regex | 1 | 9.381 | 8.736 | 9.370 | 8.626 | 10.222 | 16.073 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.562 | 9.050 | 9.766 | 9.045 | 10.293 | 16.283 | 18.323 |
| Synthetic cold | kujo-source | sorted | 1 | 32.199 | 32.464 | 31.103 | 32.191 | 32.297 | 32.876 | 31.985 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.426 | 9.004 | 9.763 | 9.008 | 9.592 | 15.297 | 18.452 |
| Synthetic cold | kujo-source | first | 1 | 7.677 | 6.920 | 7.490 | 7.037 | 8.296 | 13.209 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.937 | 7.068 | 7.121 | 6.898 | 7.846 | 11.755 | — |
| Synthetic cold | kujo-source | default | 8 | 13.666 | 12.274 | 14.180 | 13.098 | 12.515 | 21.598 | — |
| Synthetic cold | kujo-source | all | 8 | 8.927 | 8.533 | 9.764 | 8.821 | 9.415 | 15.396 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.314 | 8.662 | 10.337 | 9.439 | 9.802 | 17.728 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.922 | 8.592 | 9.747 | 8.916 | 9.374 | 16.939 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.042 | 8.423 | 9.836 | 9.189 | 9.649 | 16.650 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.644 | 32.186 | 31.803 | 32.677 | 32.739 | 31.660 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.553 | 9.315 | 10.123 | 9.758 | 9.746 | 15.280 | — |
| Synthetic cold | kujo-source | first | 8 | 7.573 | 6.968 | 7.840 | 7.083 | 8.414 | 14.344 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.940 | 6.572 | 6.778 | 6.685 | 7.777 | 11.740 | — |
| Synthetic cold | generated-30000 | default | 1 | 34.084 | 31.898 | 33.758 | 33.753 | 32.946 | 44.291 | — |
| Synthetic cold | generated-30000 | all | 1 | 59.891 | 60.854 | 61.025 | 60.613 | 63.757 | 79.343 | 73.331 |
| Synthetic cold | generated-30000 | extension | 1 | 60.923 | 59.194 | 59.410 | 61.113 | 61.075 | 75.902 | 80.436 |
| Synthetic cold | generated-30000 | regex | 1 | 58.891 | 59.123 | 60.429 | 59.006 | 62.091 | 77.254 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 128.085 | 125.916 | 126.549 | 126.931 | 131.775 | 162.790 | 139.633 |
| Synthetic cold | generated-30000 | sorted | 1 | 83.024 | 81.427 | 82.436 | 80.696 | 82.459 | 91.312 | 79.445 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 58.557 | 58.405 | 57.407 | 59.084 | 58.398 | 68.301 | 72.604 |
| Synthetic cold | generated-30000 | first | 1 | 7.174 | 6.660 | 7.434 | 6.740 | 8.636 | 13.954 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.667 | 6.532 | 6.531 | 6.607 | 8.237 | 11.765 | — |
| Synthetic cold | generated-30000 | default | 8 | 18.118 | 17.081 | 18.606 | 17.601 | 17.707 | 28.324 | — |
| Synthetic cold | generated-30000 | all | 8 | 18.233 | 17.062 | 18.061 | 16.979 | 18.125 | 27.804 | — |
| Synthetic cold | generated-30000 | extension | 8 | 17.502 | 17.118 | 18.139 | 17.236 | 17.547 | 28.268 | — |
| Synthetic cold | generated-30000 | regex | 8 | 17.854 | 17.235 | 17.401 | 17.303 | 17.750 | 29.291 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 43.473 | 43.006 | 43.905 | 43.411 | 45.533 | 61.765 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 40.529 | 40.629 | 40.299 | 40.652 | 42.490 | 47.259 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 17.908 | 17.300 | 18.150 | 17.277 | 18.040 | 27.073 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.635 | 6.511 | 7.539 | 6.917 | 8.273 | 14.357 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.663 | 6.395 | 6.537 | 6.657 | 7.653 | 11.341 | — |
| Million entries warm | generated-1000000 | default | 1 | 49.803 | 49.853 | 50.449 | 50.567 | 56.688 | 172.366 | — |
| Million entries warm | generated-1000000 | all | 1 | 235.083 | 235.302 | 235.994 | 235.192 | 264.900 | 535.285 | 335.927 |
| Million entries warm | generated-1000000 | extension | 1 | 222.075 | 223.136 | 223.092 | 224.686 | 241.663 | 485.940 | 526.057 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 208.634 | 210.170 | 211.474 | 211.539 | 242.509 | 396.301 | 437.996 |
| Million entries warm | generated-1000000 | default | 8 | 23.188 | 23.013 | 22.501 | 22.619 | 26.406 | 76.486 | — |
| Million entries warm | generated-1000000 | all | 8 | 223.203 | 223.225 | 103.347 | 103.157 | 224.656 | 219.877 | — |
| Million entries warm | generated-1000000 | extension | 8 | 92.382 | 92.931 | 92.751 | 93.665 | 103.455 | 190.383 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 87.110 | 88.388 | 87.849 | 87.224 | 103.240 | 160.329 | — |
| Production warm | linux-6.12 | default | 1 | 34.052 | 34.058 | 33.978 | 34.291 | 36.808 | 80.079 | — |
| Production warm | linux-6.12 | all | 1 | 29.963 | 30.009 | 29.909 | 29.855 | 33.481 | 71.869 | 49.640 |
| Production warm | linux-6.12 | extension | 1 | 28.309 | 28.301 | 28.262 | 28.203 | 30.075 | 52.198 | 65.802 |
| Production warm | linux-6.12 | regex | 1 | 28.235 | 28.293 | 28.163 | 28.217 | 33.710 | 54.254 | — |
| Production warm | linux-6.12 | metadata | 1 | 90.789 | 91.858 | 89.683 | 89.593 | 97.551 | 198.061 | 109.080 |
| Production warm | linux-6.12 | sorted | 1 | 44.912 | 45.174 | 44.813 | 44.765 | 48.195 | 84.399 | 62.776 |
| Production warm | linux-6.12 | traversal-only | 1 | 28.047 | 27.976 | 28.033 | 28.151 | 32.236 | 51.335 | 59.597 |
| Production warm | linux-6.12 | first | 1 | 0.624 | 0.611 | 0.617 | 0.591 | 0.664 | 1.431 | — |
| Production warm | linux-6.12 | startup | 1 | 0.600 | 0.604 | 0.635 | 0.597 | 0.650 | 1.011 | — |
| Production warm | linux-6.12 | default | 8 | 14.440 | 14.518 | 14.295 | 14.503 | 16.653 | 32.901 | — |
| Production warm | linux-6.12 | all | 8 | 12.964 | 13.018 | 13.118 | 12.921 | 15.401 | 27.822 | — |
| Production warm | linux-6.12 | extension | 8 | 11.777 | 11.849 | 11.808 | 11.786 | 13.722 | 25.602 | — |
| Production warm | linux-6.12 | regex | 8 | 11.732 | 11.731 | 11.818 | 11.716 | 14.637 | 26.422 | — |
| Production warm | linux-6.12 | metadata | 8 | 31.326 | 31.116 | 30.997 | 30.853 | 35.730 | 65.920 | — |
| Production warm | linux-6.12 | sorted | 8 | 28.648 | 29.360 | 29.249 | 28.668 | 31.420 | 41.194 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.665 | 11.652 | 11.771 | 11.671 | 14.030 | 22.820 | — |
| Production warm | linux-6.12 | first | 8 | 0.610 | 0.616 | 0.647 | 0.603 | 0.654 | 2.794 | — |
| Production warm | linux-6.12 | startup | 8 | 0.608 | 0.594 | 0.610 | 0.619 | 0.638 | 1.020 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 25.853 | 26.255 | 25.941 | 25.927 | 26.649 | 50.606 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 17.262 | 17.262 | 17.291 | 17.268 | 18.393 | 36.103 | 31.021 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.642 | 16.692 | 16.594 | 16.579 | 17.130 | 27.456 | 37.646 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 17.201 | 17.336 | 17.601 | 17.481 | 19.125 | 29.935 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 31.782 | 30.755 | 30.293 | 30.061 | 33.139 | 74.199 | 44.683 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 25.124 | 24.202 | 24.006 | 23.799 | 25.343 | 43.615 | 36.616 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.420 | 16.480 | 16.414 | 16.576 | 17.880 | 27.311 | 35.227 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.613 | 0.593 | 0.645 | 0.616 | 0.676 | 1.485 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.609 | 0.604 | 0.614 | 0.597 | 0.623 | 0.996 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.742 | 12.477 | 12.407 | 12.371 | 12.816 | 25.809 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.334 | 8.277 | 8.257 | 8.271 | 9.344 | 15.685 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.656 | 7.600 | 7.650 | 7.501 | 8.795 | 15.398 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.552 | 7.659 | 7.638 | 7.525 | 8.601 | 15.412 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 13.066 | 13.591 | 14.053 | 14.301 | 14.487 | 27.994 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.925 | 18.396 | 15.995 | 16.630 | 16.409 | 23.767 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.555 | 7.518 | 7.580 | 7.488 | 8.595 | 14.287 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.621 | 0.611 | 0.635 | 0.605 | 0.697 | 1.836 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.623 | 0.626 | 0.601 | 0.595 | 0.643 | 1.016 | — |
| Production cold | linux-6.12 | default | 1 | 488.842 | 509.317 | 495.394 | 507.626 | 511.247 | 590.671 | — |
| Production cold | linux-6.12 | all | 1 | 487.975 | 494.954 | 492.853 | 485.013 | 487.877 | 538.585 | 520.332 |
| Production cold | linux-6.12 | extension | 1 | 476.324 | 472.788 | 469.119 | 476.135 | 473.609 | 516.492 | 529.859 |
| Production cold | linux-6.12 | regex | 1 | 480.309 | 468.134 | 474.321 | 470.496 | 473.493 | 512.378 | — |
| Production cold | linux-6.12 | metadata | 1 | 654.940 | 652.396 | 650.636 | 654.819 | 663.386 | 803.758 | 684.648 |
| Production cold | linux-6.12 | sorted | 1 | 545.704 | 538.118 | 539.504 | 517.051 | 563.144 | 605.631 | 545.704 |
| Production cold | linux-6.12 | traversal-only | 1 | 487.558 | 562.582 | 486.134 | 486.464 | 492.555 | 552.812 | 529.187 |
| Production cold | linux-6.12 | first | 1 | 7.685 | 7.044 | 7.584 | 7.215 | 8.717 | 13.712 | — |
| Production cold | linux-6.12 | startup | 1 | 6.915 | 6.587 | 6.748 | 6.835 | 8.034 | 12.062 | — |
| Production cold | linux-6.12 | default | 8 | 87.374 | 86.301 | 86.445 | 86.796 | 88.770 | 112.591 | — |
| Production cold | linux-6.12 | all | 8 | 85.301 | 84.968 | 85.271 | 84.857 | 85.798 | 100.932 | — |
| Production cold | linux-6.12 | extension | 8 | 86.234 | 83.892 | 94.693 | 85.160 | 85.397 | 99.895 | — |
| Production cold | linux-6.12 | regex | 8 | 88.953 | 85.651 | 90.643 | 87.999 | 90.228 | 100.322 | — |
| Production cold | linux-6.12 | metadata | 8 | 143.503 | 144.435 | 144.689 | 144.496 | 147.597 | 192.443 | — |
| Production cold | linux-6.12 | sorted | 8 | 109.649 | 109.572 | 115.029 | 109.860 | 111.605 | 129.343 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 91.386 | 86.707 | 87.924 | 88.458 | 87.833 | 100.981 | — |
| Production cold | linux-6.12 | first | 8 | 7.526 | 7.010 | 7.726 | 7.243 | 8.551 | 14.803 | — |
| Production cold | linux-6.12 | startup | 8 | 7.083 | 6.910 | 6.872 | 6.837 | 8.123 | 11.896 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 463.864 | 477.254 | 456.901 | 441.238 | 452.580 | 487.209 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 406.751 | 407.239 | 421.915 | 413.470 | 421.001 | 438.823 | 438.482 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 427.128 | 411.054 | 427.804 | 410.605 | 417.007 | 436.563 | 449.494 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 408.706 | 407.108 | 391.706 | 394.909 | 408.680 | 419.039 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 444.451 | 445.137 | 445.413 | 442.766 | 448.004 | 511.702 | 468.453 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 428.530 | 427.050 | 445.938 | 440.197 | 435.906 | 461.930 | 454.041 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 443.366 | 434.001 | 436.977 | 429.134 | 427.026 | 466.747 | 474.083 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.044 | 7.348 | 7.953 | 7.532 | 9.175 | 14.129 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.281 | 6.817 | 7.325 | 7.146 | 8.254 | 12.411 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 81.049 | 77.727 | 80.468 | 77.931 | 79.016 | 94.240 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 73.425 | 71.280 | 72.345 | 72.313 | 73.449 | 85.589 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 71.674 | 71.047 | 71.500 | 71.614 | 72.864 | 83.331 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 72.898 | 72.125 | 72.625 | 72.179 | 74.256 | 85.545 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 84.042 | 83.214 | 84.884 | 83.748 | 85.738 | 107.883 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 84.514 | 84.064 | 85.488 | 84.364 | 86.492 | 97.431 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 69.721 | 69.692 | 70.506 | 69.736 | 71.204 | 80.934 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.659 | 7.294 | 7.810 | 7.252 | 8.814 | 14.537 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.124 | 6.848 | 7.057 | 6.987 | 8.073 | 12.018 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.953 | 10.980 | 10.925 | 10.974 | 12.622 | 24.249 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.517 | 10.528 | 10.538 | 10.519 | 11.772 | 23.224 | 20.730 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.741 | 10.687 | 10.734 | 10.671 | 11.839 | 24.088 | 23.870 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.286 | 10.296 | 10.291 | 10.257 | 11.606 | 17.343 | 22.459 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.467 | 6.495 | 6.547 | 6.652 | 9.343 | 13.042 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.320 | 6.388 | 6.378 | 6.305 | 8.719 | 11.524 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.295 | 6.563 | 6.473 | 6.280 | 8.832 | 12.870 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.867 | 5.886 | 5.873 | 5.875 | 8.601 | 11.404 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 409.325 | 398.663 | 399.469 | 399.987 | 415.340 | 431.207 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 385.273 | 382.636 | 391.970 | 400.451 | 404.026 | 407.567 | 419.667 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 405.960 | 401.976 | 423.088 | 397.706 | 407.760 | 437.020 | 435.920 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 398.126 | 394.529 | 387.464 | 383.779 | 407.875 | 415.544 | 431.895 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 61.840 | 61.562 | 62.018 | 61.260 | 68.195 | 77.179 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 61.308 | 60.318 | 61.043 | 60.323 | 65.693 | 73.353 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 64.492 | 64.161 | 64.194 | 63.082 | 70.220 | 78.460 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 61.078 | 60.531 | 62.199 | 60.587 | 65.706 | 71.400 | — |
