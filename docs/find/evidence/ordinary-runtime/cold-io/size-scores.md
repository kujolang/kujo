| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 23/36 | 33/36 | 27/36 | 34/36 |
| Synthetic cold | 5/36 | 9/36 | 6/36 | 16/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 32/36 | 35/36 | 34/36 | 35/36 |
| Production cold | 11/36 | 23/36 | 14/36 | 20/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 5/8 | 6/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.042 | 1.007 | 1.040 | 0.988 | 0.990 | 3.250 | — |
| Synthetic warm | kujo-source | all | 1 | 0.808 | 0.742 | 0.781 | 0.745 | 0.769 | 1.766 | 0.870 |
| Synthetic warm | kujo-source | extension | 1 | 0.822 | 0.769 | 0.797 | 0.746 | 0.777 | 1.973 | 0.941 |
| Synthetic warm | kujo-source | regex | 1 | 0.729 | 0.704 | 0.739 | 0.702 | 0.773 | 1.774 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.836 | 0.824 | 0.867 | 0.812 | 0.871 | 2.163 | 0.968 |
| Synthetic warm | kujo-source | sorted | 1 | 1.923 | 1.884 | 1.889 | 1.895 | 1.936 | 2.913 | 1.878 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.771 | 0.725 | 0.738 | 0.708 | 0.842 | 1.613 | 0.860 |
| Synthetic warm | kujo-source | first | 1 | 0.656 | 0.631 | 0.675 | 0.655 | 0.633 | 1.387 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.614 | 0.592 | 0.627 | 0.590 | 0.630 | 0.990 | — |
| Synthetic warm | kujo-source | default | 8 | 1.445 | 1.332 | 1.384 | 1.360 | 1.364 | 4.597 | — |
| Synthetic warm | kujo-source | all | 8 | 1.201 | 1.139 | 1.226 | 1.120 | 1.234 | 3.377 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.156 | 1.175 | 1.216 | 1.167 | 1.139 | 3.333 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.206 | 1.169 | 1.169 | 1.074 | 1.179 | 4.163 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.203 | 1.176 | 1.156 | 1.166 | 1.192 | 4.412 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.257 | 2.245 | 2.312 | 2.255 | 2.271 | 4.260 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.198 | 1.113 | 1.131 | 1.103 | 1.198 | 3.110 | — |
| Synthetic warm | kujo-source | first | 8 | 0.711 | 0.678 | 0.678 | 0.629 | 0.681 | 2.502 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.638 | 0.627 | 0.631 | 0.593 | 0.623 | 0.995 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.709 | 2.689 | 2.748 | 2.595 | 2.974 | 8.368 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.269 | 8.248 | 7.729 | 7.648 | 8.603 | 19.321 | 11.081 |
| Synthetic warm | generated-30000 | extension | 1 | 7.739 | 7.588 | 7.684 | 7.699 | 8.262 | 17.636 | 17.244 |
| Synthetic warm | generated-30000 | regex | 1 | 7.977 | 7.823 | 7.856 | 7.791 | 9.310 | 18.465 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 38.238 | 38.313 | 38.108 | 38.410 | 40.071 | 63.049 | 41.219 |
| Synthetic warm | generated-30000 | sorted | 1 | 15.104 | 15.135 | 15.089 | 15.027 | 16.481 | 25.458 | 16.962 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.474 | 7.360 | 7.408 | 7.311 | 8.450 | 14.778 | 14.568 |
| Synthetic warm | generated-30000 | first | 1 | 0.781 | 0.692 | 0.717 | 0.668 | 0.710 | 1.809 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.741 | 0.675 | 0.703 | 0.668 | 0.723 | 1.186 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.296 | 2.231 | 2.439 | 2.197 | 2.471 | 7.726 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.127 | 4.971 | 5.048 | 4.846 | 5.457 | 12.156 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.509 | 4.381 | 4.533 | 4.373 | 4.859 | 11.180 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.618 | 4.524 | 4.508 | 4.419 | 5.326 | 12.776 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 13.112 | 12.911 | 13.390 | 12.710 | 14.405 | 25.259 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 12.029 | 11.973 | 12.050 | 11.675 | 12.562 | 17.532 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.210 | 4.053 | 4.062 | 3.958 | 4.795 | 9.857 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.813 | 0.712 | 0.741 | 0.679 | 0.765 | 3.782 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.711 | 0.671 | 0.699 | 0.658 | 0.713 | 1.197 | — |
| Synthetic cold | kujo-source | default | 1 | 14.669 | 13.149 | 15.111 | 13.522 | 11.814 | 21.487 | — |
| Synthetic cold | kujo-source | all | 1 | 11.330 | 9.937 | 11.488 | 9.541 | 9.118 | 15.556 | 15.427 |
| Synthetic cold | kujo-source | extension | 1 | 12.455 | 10.997 | 11.627 | 9.721 | 10.044 | 17.656 | 19.390 |
| Synthetic cold | kujo-source | regex | 1 | 13.112 | 11.079 | 12.372 | 10.693 | 10.088 | 17.483 | — |
| Synthetic cold | kujo-source | metadata | 1 | 12.882 | 11.405 | 12.526 | 10.912 | 10.387 | 17.944 | 19.071 |
| Synthetic cold | kujo-source | sorted | 1 | 33.683 | 33.517 | 33.697 | 33.164 | 33.323 | 33.428 | 31.698 |
| Synthetic cold | kujo-source | traversal-only | 1 | 12.266 | 11.154 | 11.919 | 10.608 | 9.979 | 16.437 | 19.049 |
| Synthetic cold | kujo-source | first | 1 | 10.237 | 8.763 | 10.279 | 8.473 | 8.598 | 14.644 | — |
| Synthetic cold | kujo-source | startup | 1 | 8.142 | 7.682 | 8.143 | 7.582 | 8.091 | 12.667 | — |
| Synthetic cold | kujo-source | default | 8 | 15.765 | 13.898 | 15.661 | 14.355 | 12.716 | 24.182 | — |
| Synthetic cold | kujo-source | all | 8 | 11.475 | 10.066 | 11.194 | 9.670 | 9.622 | 17.015 | — |
| Synthetic cold | kujo-source | extension | 8 | 11.812 | 10.233 | 11.274 | 9.958 | 9.833 | 18.367 | — |
| Synthetic cold | kujo-source | regex | 8 | 11.507 | 10.079 | 11.508 | 10.921 | 9.825 | 18.122 | — |
| Synthetic cold | kujo-source | metadata | 8 | 11.717 | 10.014 | 11.413 | 9.716 | 9.883 | 19.476 | — |
| Synthetic cold | kujo-source | sorted | 8 | 33.113 | 33.779 | 33.111 | 35.038 | 34.206 | 33.265 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 11.955 | 10.340 | 11.460 | 9.834 | 9.847 | 18.603 | — |
| Synthetic cold | kujo-source | first | 8 | 10.701 | 9.181 | 10.228 | 8.846 | 8.772 | 15.998 | — |
| Synthetic cold | kujo-source | startup | 8 | 8.700 | 7.790 | 8.290 | 7.521 | 8.033 | 13.213 | — |
| Synthetic cold | generated-30000 | default | 1 | 39.743 | 38.997 | 39.048 | 38.538 | 37.208 | 49.473 | — |
| Synthetic cold | generated-30000 | all | 1 | 74.367 | 73.549 | 73.163 | 73.641 | 72.364 | 88.438 | 85.150 |
| Synthetic cold | generated-30000 | extension | 1 | 70.667 | 71.110 | 73.903 | 71.574 | 72.441 | 87.110 | 92.965 |
| Synthetic cold | generated-30000 | regex | 1 | 71.253 | 72.829 | 71.082 | 70.636 | 71.389 | 86.747 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 149.579 | 152.666 | 149.485 | 151.141 | 148.566 | 185.303 | 161.236 |
| Synthetic cold | generated-30000 | sorted | 1 | 93.780 | 93.259 | 91.787 | 90.784 | 92.477 | 103.895 | 92.641 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 74.693 | 78.457 | 78.383 | 76.906 | 76.710 | 89.881 | 92.994 |
| Synthetic cold | generated-30000 | first | 1 | 11.177 | 9.515 | 11.163 | 9.333 | 9.260 | 17.838 | — |
| Synthetic cold | generated-30000 | startup | 1 | 8.764 | 8.231 | 8.455 | 7.669 | 8.718 | 14.000 | — |
| Synthetic cold | generated-30000 | default | 8 | 23.734 | 23.127 | 23.504 | 22.197 | 21.200 | 35.292 | — |
| Synthetic cold | generated-30000 | all | 8 | 22.663 | 21.475 | 22.106 | 22.063 | 21.227 | 32.576 | — |
| Synthetic cold | generated-30000 | extension | 8 | 22.561 | 21.989 | 22.290 | 20.268 | 19.759 | 33.826 | — |
| Synthetic cold | generated-30000 | regex | 8 | 22.610 | 20.124 | 23.335 | 21.171 | 19.978 | 32.868 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 50.878 | 49.918 | 50.961 | 48.985 | 50.150 | 69.093 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 44.071 | 43.060 | 43.416 | 44.289 | 45.027 | 51.425 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 22.387 | 20.793 | 21.765 | 20.255 | 20.909 | 32.249 | — |
| Synthetic cold | generated-30000 | first | 8 | 10.740 | 8.706 | 10.304 | 8.438 | 8.670 | 16.165 | — |
| Synthetic cold | generated-30000 | startup | 8 | 8.389 | 7.723 | 7.990 | 7.265 | 8.085 | 12.902 | — |
| Million entries warm | generated-1000000 | default | 1 | 56.134 | 56.153 | 56.343 | 55.810 | 63.430 | 174.432 | — |
| Million entries warm | generated-1000000 | all | 1 | 244.168 | 245.716 | 250.245 | 249.244 | 277.334 | 545.545 | 347.190 |
| Million entries warm | generated-1000000 | extension | 1 | 234.687 | 235.002 | 234.666 | 234.168 | 250.108 | 500.541 | 534.007 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 220.454 | 221.605 | 221.431 | 220.622 | 251.507 | 406.416 | 448.432 |
| Million entries warm | generated-1000000 | default | 8 | 25.203 | 25.606 | 25.628 | 25.348 | 29.690 | 82.005 | — |
| Million entries warm | generated-1000000 | all | 8 | 222.438 | 225.257 | 109.841 | 109.431 | 131.991 | 219.833 | — |
| Million entries warm | generated-1000000 | extension | 8 | 98.893 | 98.922 | 97.930 | 97.598 | 110.091 | 199.141 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 90.784 | 89.996 | 89.715 | 88.901 | 107.535 | 162.979 | — |
| Production warm | linux-6.12 | default | 1 | 41.172 | 40.969 | 40.887 | 40.935 | 43.950 | 88.736 | — |
| Production warm | linux-6.12 | all | 1 | 37.190 | 37.815 | 37.543 | 37.683 | 41.106 | 80.031 | 58.083 |
| Production warm | linux-6.12 | extension | 1 | 34.532 | 34.347 | 35.270 | 35.244 | 37.244 | 60.393 | 74.105 |
| Production warm | linux-6.12 | regex | 1 | 34.764 | 34.836 | 34.953 | 34.683 | 40.450 | 62.369 | — |
| Production warm | linux-6.12 | metadata | 1 | 118.936 | 119.267 | 118.985 | 119.717 | 126.407 | 227.390 | 140.606 |
| Production warm | linux-6.12 | sorted | 1 | 51.200 | 52.548 | 51.421 | 51.247 | 55.770 | 91.899 | 69.013 |
| Production warm | linux-6.12 | traversal-only | 1 | 33.852 | 33.914 | 33.744 | 33.698 | 38.732 | 58.672 | 66.615 |
| Production warm | linux-6.12 | first | 1 | 0.717 | 0.655 | 0.698 | 0.648 | 0.694 | 1.502 | — |
| Production warm | linux-6.12 | startup | 1 | 0.659 | 0.620 | 0.629 | 0.609 | 0.633 | 1.012 | — |
| Production warm | linux-6.12 | default | 8 | 15.478 | 15.352 | 15.322 | 15.169 | 17.243 | 34.129 | — |
| Production warm | linux-6.12 | all | 8 | 13.359 | 13.374 | 13.443 | 13.305 | 15.629 | 28.387 | — |
| Production warm | linux-6.12 | extension | 8 | 12.356 | 12.194 | 12.185 | 12.156 | 14.123 | 25.709 | — |
| Production warm | linux-6.12 | regex | 8 | 13.098 | 13.122 | 13.230 | 13.084 | 16.347 | 28.083 | — |
| Production warm | linux-6.12 | metadata | 8 | 37.833 | 38.006 | 38.214 | 37.923 | 41.271 | 73.108 | — |
| Production warm | linux-6.12 | sorted | 8 | 32.594 | 32.208 | 32.954 | 35.075 | 35.020 | 44.990 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 15.561 | 15.538 | 15.787 | 14.857 | 17.796 | 27.453 | — |
| Production warm | linux-6.12 | first | 8 | 0.708 | 0.684 | 0.733 | 0.700 | 0.807 | 2.847 | — |
| Production warm | linux-6.12 | startup | 8 | 0.660 | 0.637 | 0.674 | 0.638 | 0.694 | 1.137 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 31.724 | 31.745 | 31.554 | 31.575 | 32.483 | 57.982 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 23.102 | 23.094 | 22.866 | 22.931 | 24.157 | 42.545 | 36.409 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 22.034 | 21.846 | 22.132 | 22.091 | 22.473 | 33.043 | 43.401 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 22.787 | 22.609 | 22.588 | 22.834 | 24.381 | 34.868 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 66.611 | 59.391 | 51.907 | 52.779 | 56.591 | 104.896 | 69.154 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 31.377 | 31.423 | 31.553 | 31.608 | 32.488 | 49.699 | 43.194 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 23.555 | 23.673 | 23.933 | 24.146 | 25.055 | 34.435 | 42.237 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.764 | 0.689 | 0.734 | 0.701 | 0.734 | 1.626 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.673 | 0.633 | 0.669 | 0.670 | 0.703 | 1.144 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 14.506 | 14.537 | 14.460 | 14.634 | 15.017 | 27.943 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 10.045 | 10.346 | 10.228 | 10.365 | 11.304 | 18.810 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.754 | 8.949 | 8.855 | 8.670 | 10.192 | 16.331 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.804 | 8.458 | 8.736 | 8.524 | 9.739 | 16.711 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 17.182 | 17.358 | 17.540 | 17.411 | 19.002 | 32.262 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 16.658 | 16.863 | 16.762 | 16.668 | 18.130 | 23.727 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.591 | 8.487 | 8.699 | 8.778 | 9.707 | 15.847 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.686 | 0.677 | 0.723 | 0.679 | 0.750 | 2.879 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.637 | 0.605 | 0.650 | 0.627 | 0.656 | 1.065 | — |
| Production cold | linux-6.12 | default | 1 | 528.783 | 524.223 | 536.632 | 532.487 | 532.111 | 610.426 | — |
| Production cold | linux-6.12 | all | 1 | 502.779 | 503.936 | 512.196 | 515.197 | 500.666 | 553.456 | 537.625 |
| Production cold | linux-6.12 | extension | 1 | 503.394 | 504.596 | 503.846 | 506.503 | 497.535 | 532.820 | 559.908 |
| Production cold | linux-6.12 | regex | 1 | 515.698 | 501.717 | 506.267 | 504.990 | 514.612 | 540.194 | — |
| Production cold | linux-6.12 | metadata | 1 | 730.613 | 713.585 | 738.837 | 732.362 | 716.574 | 875.475 | 774.364 |
| Production cold | linux-6.12 | sorted | 1 | 560.062 | 553.614 | 526.860 | 528.582 | 551.970 | 598.110 | 545.557 |
| Production cold | linux-6.12 | traversal-only | 1 | 565.646 | 518.268 | 528.986 | 520.906 | 533.049 | 539.259 | 583.544 |
| Production cold | linux-6.12 | first | 1 | 10.097 | 8.659 | 9.760 | 8.717 | 8.180 | 14.428 | — |
| Production cold | linux-6.12 | startup | 1 | 7.887 | 7.892 | 7.897 | 7.140 | 8.188 | 12.758 | — |
| Production cold | linux-6.12 | default | 8 | 89.475 | 87.919 | 89.677 | 88.104 | 89.300 | 115.865 | — |
| Production cold | linux-6.12 | all | 8 | 88.058 | 85.848 | 87.769 | 86.987 | 86.353 | 102.785 | — |
| Production cold | linux-6.12 | extension | 8 | 87.789 | 86.172 | 88.278 | 86.293 | 85.975 | 102.677 | — |
| Production cold | linux-6.12 | regex | 8 | 87.979 | 86.801 | 88.053 | 86.578 | 87.157 | 104.545 | — |
| Production cold | linux-6.12 | metadata | 8 | 152.401 | 152.155 | 154.877 | 151.555 | 155.754 | 199.271 | — |
| Production cold | linux-6.12 | sorted | 8 | 115.505 | 112.872 | 114.437 | 119.987 | 112.963 | 131.262 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 88.507 | 86.929 | 88.205 | 86.563 | 86.045 | 101.136 | — |
| Production cold | linux-6.12 | first | 8 | 10.429 | 9.118 | 10.022 | 8.891 | 8.521 | 16.145 | — |
| Production cold | linux-6.12 | startup | 8 | 8.229 | 7.702 | 8.149 | 7.595 | 8.438 | 13.065 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 443.167 | 429.899 | 462.054 | 431.509 | 434.855 | 476.435 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 459.172 | 434.666 | 414.826 | 453.056 | 431.501 | 504.556 | 462.610 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 423.847 | 421.992 | 436.351 | 434.810 | 442.228 | 434.652 | 463.788 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 404.237 | 414.041 | 402.020 | 418.104 | 408.217 | 427.052 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 468.334 | 461.344 | 468.346 | 463.995 | 455.886 | 526.946 | 490.024 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 430.789 | 427.254 | 428.522 | 418.536 | 428.464 | 454.575 | 441.660 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 414.366 | 407.367 | 401.214 | 407.280 | 409.482 | 425.897 | 441.890 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 10.373 | 8.968 | 10.176 | 8.823 | 8.611 | 15.284 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 8.125 | 7.598 | 8.310 | 7.188 | 8.223 | 13.326 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 85.281 | 83.731 | 85.883 | 81.272 | 81.602 | 98.531 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 76.671 | 73.631 | 79.328 | 75.682 | 75.960 | 88.151 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 74.567 | 71.900 | 72.955 | 71.004 | 73.094 | 84.286 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 72.655 | 70.923 | 72.691 | 71.290 | 73.270 | 83.480 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 85.228 | 86.157 | 88.262 | 86.882 | 86.854 | 111.206 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 91.878 | 91.265 | 91.781 | 92.862 | 93.051 | 102.140 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 72.572 | 71.189 | 72.935 | 70.879 | 72.877 | 80.411 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 10.929 | 8.861 | 10.010 | 8.878 | 8.738 | 16.456 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.980 | 7.560 | 7.764 | 7.579 | 7.943 | 13.379 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 11.141 | 11.239 | 11.163 | 11.092 | 13.035 | 25.429 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.895 | 10.842 | 11.170 | 10.976 | 12.539 | 24.961 | 21.875 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 11.932 | 11.942 | 11.953 | 11.974 | 13.550 | 27.203 | 26.059 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.917 | 10.851 | 10.926 | 10.984 | 12.350 | 18.844 | 23.642 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.947 | 6.734 | 6.764 | 6.686 | 10.055 | 14.021 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.822 | 6.800 | 6.671 | 6.644 | 9.551 | 13.181 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.722 | 6.752 | 6.815 | 6.814 | 9.605 | 14.091 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.321 | 6.321 | 6.231 | 6.158 | 9.568 | 12.402 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 406.291 | 403.341 | 405.858 | 410.352 | 413.570 | 427.634 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 404.536 | 409.036 | 403.005 | 397.945 | 399.874 | 415.729 | 424.955 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 398.070 | 402.033 | 397.948 | 397.131 | 399.589 | 415.062 | 424.501 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 403.107 | 399.646 | 414.123 | 402.413 | 395.996 | 416.581 | 429.555 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 64.398 | 62.683 | 62.808 | 61.418 | 67.502 | 77.269 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 65.262 | 63.517 | 63.913 | 65.208 | 65.610 | 75.757 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 64.868 | 62.765 | 65.193 | 64.737 | 68.046 | 76.848 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 65.798 | 64.009 | 66.462 | 64.647 | 67.034 | 78.200 | — |
