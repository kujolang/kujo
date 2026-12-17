| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 33/36 | 34/36 | 36/36 | 34/36 |
| Synthetic cold | 31/36 | 33/36 | 29/36 | 34/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 34/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 30/36 | 30/36 | 30/36 | 31/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 7/8 | 7/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.075 | 1.007 | 1.004 | 0.997 | 1.036 | 3.376 | — |
| Synthetic warm | kujo-source | all | 1 | 0.793 | 0.770 | 0.758 | 0.773 | 0.827 | 1.880 | 0.933 |
| Synthetic warm | kujo-source | extension | 1 | 0.764 | 0.780 | 0.758 | 0.767 | 0.818 | 2.094 | 0.954 |
| Synthetic warm | kujo-source | regex | 1 | 0.727 | 0.723 | 0.706 | 0.703 | 0.827 | 1.889 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.897 | 0.838 | 0.837 | 0.833 | 0.922 | 2.282 | 1.011 |
| Synthetic warm | kujo-source | sorted | 1 | 1.971 | 1.967 | 1.972 | 2.020 | 1.997 | 3.088 | 1.975 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.773 | 0.731 | 0.762 | 0.768 | 0.910 | 1.782 | 0.902 |
| Synthetic warm | kujo-source | first | 1 | 0.679 | 0.665 | 0.653 | 0.648 | 0.701 | 1.569 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.636 | 0.652 | 0.620 | 0.600 | 0.646 | 1.047 | — |
| Synthetic warm | kujo-source | default | 8 | 1.027 | 0.990 | 1.028 | 0.959 | 1.334 | 5.780 | — |
| Synthetic warm | kujo-source | all | 8 | 0.823 | 0.742 | 0.774 | 0.743 | 1.202 | 4.291 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.791 | 0.773 | 0.792 | 0.770 | 1.258 | 4.527 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.772 | 0.742 | 0.722 | 0.686 | 1.199 | 3.298 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.897 | 0.856 | 0.840 | 0.842 | 1.277 | 3.799 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.934 | 1.940 | 1.977 | 1.956 | 2.312 | 4.555 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.756 | 0.719 | 0.756 | 0.723 | 1.218 | 4.230 | — |
| Synthetic warm | kujo-source | first | 8 | 0.638 | 0.613 | 0.658 | 0.628 | 0.701 | 1.851 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.662 | 0.614 | 0.623 | 0.583 | 0.661 | 1.058 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.541 | 2.522 | 2.479 | 2.479 | 2.807 | 7.916 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.847 | 7.876 | 7.761 | 7.806 | 8.947 | 18.983 | 11.275 |
| Synthetic warm | generated-30000 | extension | 1 | 7.354 | 7.314 | 7.371 | 7.319 | 7.945 | 17.151 | 16.920 |
| Synthetic warm | generated-30000 | regex | 1 | 7.493 | 7.367 | 7.339 | 7.224 | 8.967 | 18.635 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 36.908 | 36.851 | 36.892 | 36.977 | 39.154 | 62.198 | 40.068 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.493 | 14.783 | 14.316 | 14.310 | 15.675 | 24.544 | 16.430 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.926 | 6.924 | 6.931 | 6.874 | 8.107 | 14.290 | 14.233 |
| Synthetic warm | generated-30000 | first | 1 | 0.667 | 0.622 | 0.653 | 0.626 | 0.732 | 1.662 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.609 | 0.623 | 0.634 | 0.621 | 0.651 | 1.034 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.141 | 2.098 | 2.171 | 2.050 | 2.331 | 7.261 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.583 | 4.594 | 4.966 | 4.566 | 5.146 | 10.803 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.155 | 4.020 | 4.278 | 4.139 | 4.545 | 11.259 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.104 | 4.089 | 4.300 | 4.090 | 5.014 | 10.651 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 11.859 | 11.803 | 11.810 | 11.767 | 13.076 | 24.036 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.354 | 11.665 | 11.360 | 11.906 | 11.501 | 17.169 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.797 | 3.836 | 3.903 | 3.793 | 4.462 | 8.749 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.678 | 0.648 | 0.651 | 0.612 | 0.731 | 3.325 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.664 | 0.631 | 0.642 | 0.622 | 0.662 | 1.136 | — |
| Synthetic cold | kujo-source | default | 1 | 11.478 | 10.527 | 11.144 | 10.461 | 11.699 | 19.767 | — |
| Synthetic cold | kujo-source | all | 1 | 9.096 | 8.771 | 8.027 | 7.572 | 9.639 | 16.299 | 14.631 |
| Synthetic cold | kujo-source | extension | 1 | 9.636 | 9.050 | 9.393 | 8.928 | 11.208 | 16.930 | 19.401 |
| Synthetic cold | kujo-source | regex | 1 | 9.272 | 8.767 | 9.360 | 8.763 | 10.611 | 17.290 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.957 | 9.297 | 9.963 | 9.361 | 10.859 | 17.462 | 18.878 |
| Synthetic cold | kujo-source | sorted | 1 | 33.496 | 33.555 | 33.497 | 33.132 | 33.257 | 32.741 | 32.346 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.756 | 9.355 | 10.145 | 9.368 | 10.348 | 16.177 | 19.495 |
| Synthetic cold | kujo-source | first | 1 | 7.898 | 7.278 | 7.785 | 7.178 | 8.845 | 14.249 | — |
| Synthetic cold | kujo-source | startup | 1 | 7.235 | 7.001 | 7.258 | 6.887 | 8.182 | 12.488 | — |
| Synthetic cold | kujo-source | default | 8 | 13.155 | 12.573 | 13.432 | 12.582 | 12.739 | 22.938 | — |
| Synthetic cold | kujo-source | all | 8 | 9.213 | 8.843 | 9.265 | 8.852 | 9.803 | 16.320 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.640 | 9.020 | 9.949 | 8.976 | 9.867 | 18.342 | — |
| Synthetic cold | kujo-source | regex | 8 | 10.124 | 8.693 | 9.344 | 8.493 | 9.871 | 17.676 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.812 | 9.337 | 9.953 | 9.300 | 10.107 | 16.946 | — |
| Synthetic cold | kujo-source | sorted | 8 | 33.501 | 33.336 | 34.026 | 33.402 | 33.294 | 33.092 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.956 | 9.376 | 9.770 | 9.333 | 9.855 | 17.193 | — |
| Synthetic cold | kujo-source | first | 8 | 7.634 | 7.356 | 7.667 | 7.117 | 8.683 | 15.568 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.139 | 7.002 | 7.271 | 6.774 | 8.411 | 12.630 | — |
| Synthetic cold | generated-30000 | default | 1 | 33.491 | 32.981 | 33.968 | 32.456 | 34.304 | 45.299 | — |
| Synthetic cold | generated-30000 | all | 1 | 59.951 | 60.968 | 58.575 | 58.426 | 61.821 | 76.128 | 73.415 |
| Synthetic cold | generated-30000 | extension | 1 | 61.211 | 60.784 | 60.720 | 59.040 | 63.368 | 74.127 | 80.543 |
| Synthetic cold | generated-30000 | regex | 1 | 60.109 | 60.286 | 59.751 | 62.277 | 62.275 | 76.614 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 134.888 | 131.371 | 133.377 | 135.737 | 137.642 | 168.587 | 145.812 |
| Synthetic cold | generated-30000 | sorted | 1 | 84.990 | 85.863 | 82.597 | 83.727 | 85.081 | 92.783 | 82.740 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 59.387 | 58.708 | 61.921 | 57.823 | 60.726 | 71.464 | 76.816 |
| Synthetic cold | generated-30000 | first | 1 | 7.444 | 6.861 | 7.423 | 6.864 | 8.601 | 14.517 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.971 | 6.672 | 6.788 | 6.456 | 7.999 | 12.211 | — |
| Synthetic cold | generated-30000 | default | 8 | 18.898 | 18.976 | 19.658 | 19.274 | 19.463 | 30.053 | — |
| Synthetic cold | generated-30000 | all | 8 | 17.976 | 17.606 | 18.555 | 18.369 | 18.773 | 28.857 | — |
| Synthetic cold | generated-30000 | extension | 8 | 18.446 | 17.542 | 18.244 | 17.715 | 18.468 | 30.531 | — |
| Synthetic cold | generated-30000 | regex | 8 | 18.243 | 17.394 | 18.555 | 17.839 | 18.707 | 31.216 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 46.319 | 45.785 | 47.287 | 45.937 | 47.832 | 64.300 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.935 | 41.901 | 41.747 | 41.992 | 44.082 | 48.029 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 17.594 | 17.366 | 18.177 | 17.812 | 18.091 | 27.866 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.380 | 7.038 | 7.908 | 6.825 | 8.509 | 15.287 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.047 | 6.640 | 6.791 | 6.392 | 7.969 | 12.146 | — |
| Million entries warm | generated-1000000 | default | 1 | 53.540 | 53.818 | 54.015 | 53.727 | 61.442 | 174.290 | — |
| Million entries warm | generated-1000000 | all | 1 | 241.039 | 241.395 | 239.646 | 241.244 | 270.560 | 522.656 | 339.619 |
| Million entries warm | generated-1000000 | extension | 1 | 227.227 | 228.035 | 226.743 | 228.407 | 244.777 | 488.125 | 528.917 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 216.384 | 217.989 | 216.812 | 218.314 | 246.893 | 399.699 | 441.560 |
| Million entries warm | generated-1000000 | default | 8 | 24.235 | 24.106 | 24.287 | 24.512 | 27.817 | 77.839 | — |
| Million entries warm | generated-1000000 | all | 8 | 221.475 | 220.433 | 105.162 | 104.937 | 215.664 | 220.091 | — |
| Million entries warm | generated-1000000 | extension | 8 | 95.085 | 95.828 | 94.947 | 93.464 | 105.576 | 195.748 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 88.141 | 89.644 | 88.899 | 89.171 | 105.281 | 163.046 | — |
| Production warm | linux-6.12 | default | 1 | 41.217 | 41.079 | 41.396 | 41.356 | 43.992 | 88.548 | — |
| Production warm | linux-6.12 | all | 1 | 37.022 | 36.973 | 36.847 | 36.973 | 40.552 | 80.427 | 57.229 |
| Production warm | linux-6.12 | extension | 1 | 35.783 | 36.503 | 35.600 | 36.374 | 38.043 | 61.093 | 74.271 |
| Production warm | linux-6.12 | regex | 1 | 35.525 | 35.569 | 35.636 | 35.688 | 40.451 | 63.079 | — |
| Production warm | linux-6.12 | metadata | 1 | 119.863 | 119.871 | 119.697 | 119.959 | 127.119 | 228.635 | 141.101 |
| Production warm | linux-6.12 | sorted | 1 | 52.448 | 52.315 | 52.100 | 52.268 | 55.848 | 96.343 | 70.578 |
| Production warm | linux-6.12 | traversal-only | 1 | 35.785 | 35.864 | 35.396 | 35.397 | 39.701 | 59.820 | 67.446 |
| Production warm | linux-6.12 | first | 1 | 0.663 | 0.652 | 0.682 | 0.665 | 0.723 | 1.615 | — |
| Production warm | linux-6.12 | startup | 1 | 0.642 | 0.642 | 0.649 | 0.655 | 0.673 | 1.096 | — |
| Production warm | linux-6.12 | default | 8 | 16.572 | 16.676 | 16.586 | 16.622 | 18.743 | 36.560 | — |
| Production warm | linux-6.12 | all | 8 | 15.171 | 15.245 | 15.052 | 15.004 | 17.155 | 30.387 | — |
| Production warm | linux-6.12 | extension | 8 | 13.502 | 13.526 | 13.420 | 13.427 | 15.273 | 27.559 | — |
| Production warm | linux-6.12 | regex | 8 | 13.647 | 13.526 | 13.734 | 13.440 | 16.262 | 28.715 | — |
| Production warm | linux-6.12 | metadata | 8 | 38.400 | 38.649 | 38.205 | 37.974 | 41.887 | 74.019 | — |
| Production warm | linux-6.12 | sorted | 8 | 33.095 | 33.128 | 32.937 | 33.317 | 35.083 | 45.605 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 14.409 | 14.979 | 14.390 | 14.750 | 18.160 | 27.269 | — |
| Production warm | linux-6.12 | first | 8 | 0.691 | 0.643 | 0.702 | 0.697 | 0.769 | 2.979 | — |
| Production warm | linux-6.12 | startup | 8 | 1.814 | 1.237 | 1.366 | 1.190 | 1.387 | 3.321 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 34.306 | 37.026 | 35.440 | 36.692 | 41.115 | 67.198 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 24.729 | 24.816 | 24.748 | 24.805 | 25.791 | 44.582 | 38.324 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 23.801 | 23.943 | 23.938 | 23.946 | 24.408 | 35.125 | 45.139 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 23.892 | 23.952 | 23.822 | 23.688 | 25.659 | 35.978 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 49.740 | 49.698 | 50.390 | 49.661 | 52.327 | 92.822 | 63.751 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 30.556 | 30.849 | 30.718 | 30.936 | 32.042 | 48.729 | 42.883 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 23.359 | 23.275 | 23.611 | 23.625 | 25.147 | 34.317 | 41.819 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.646 | 0.621 | 0.670 | 0.633 | 0.698 | 1.552 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.643 | 0.623 | 0.646 | 0.625 | 0.655 | 1.036 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 13.916 | 14.310 | 14.134 | 13.975 | 14.709 | 27.604 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.356 | 9.349 | 9.407 | 9.484 | 10.078 | 18.057 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.170 | 8.124 | 8.322 | 8.494 | 9.072 | 16.257 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.075 | 8.076 | 8.220 | 8.245 | 10.254 | 16.701 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 16.848 | 16.949 | 16.561 | 16.985 | 18.179 | 32.927 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 16.608 | 16.570 | 16.229 | 16.582 | 17.348 | 24.536 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.147 | 8.043 | 8.013 | 8.010 | 9.630 | 14.546 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.656 | 0.656 | 0.647 | 0.642 | 0.706 | 2.866 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.659 | 0.637 | 0.642 | 0.619 | 0.647 | 1.103 | — |
| Production cold | linux-6.12 | default | 1 | 524.921 | 525.318 | 520.847 | 518.103 | 517.815 | 607.621 | — |
| Production cold | linux-6.12 | all | 1 | 529.106 | 520.319 | 515.032 | 513.072 | 526.223 | 564.643 | 549.573 |
| Production cold | linux-6.12 | extension | 1 | 519.591 | 521.395 | 510.690 | 512.741 | 511.277 | 538.250 | 566.916 |
| Production cold | linux-6.12 | regex | 1 | 513.290 | 510.487 | 507.244 | 508.090 | 519.909 | 546.841 | — |
| Production cold | linux-6.12 | metadata | 1 | 704.817 | 693.868 | 704.516 | 695.424 | 711.465 | 853.383 | 732.237 |
| Production cold | linux-6.12 | sorted | 1 | 540.976 | 541.999 | 543.489 | 541.190 | 558.148 | 581.338 | 551.506 |
| Production cold | linux-6.12 | traversal-only | 1 | 527.503 | 505.863 | 522.557 | 575.527 | 520.075 | 578.078 | 564.979 |
| Production cold | linux-6.12 | first | 1 | 8.156 | 7.341 | 8.113 | 7.380 | 9.320 | 14.775 | — |
| Production cold | linux-6.12 | startup | 1 | 7.147 | 6.978 | 7.354 | 6.894 | 8.347 | 12.498 | — |
| Production cold | linux-6.12 | default | 8 | 89.368 | 88.555 | 89.939 | 88.984 | 90.744 | 117.176 | — |
| Production cold | linux-6.12 | all | 8 | 87.700 | 86.596 | 87.639 | 86.157 | 88.080 | 105.179 | — |
| Production cold | linux-6.12 | extension | 8 | 86.544 | 85.799 | 86.608 | 86.489 | 86.913 | 101.808 | — |
| Production cold | linux-6.12 | regex | 8 | 87.748 | 88.992 | 91.383 | 89.620 | 90.408 | 108.107 | — |
| Production cold | linux-6.12 | metadata | 8 | 150.838 | 149.848 | 152.020 | 150.509 | 153.712 | 199.231 | — |
| Production cold | linux-6.12 | sorted | 8 | 117.267 | 115.184 | 116.540 | 116.265 | 117.659 | 135.092 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 91.393 | 92.057 | 91.345 | 91.129 | 92.323 | 107.137 | — |
| Production cold | linux-6.12 | first | 8 | 8.060 | 7.465 | 7.878 | 7.282 | 9.091 | 15.825 | — |
| Production cold | linux-6.12 | startup | 8 | 7.555 | 7.284 | 7.843 | 7.003 | 8.485 | 12.968 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 429.418 | 429.779 | 424.674 | 425.470 | 418.217 | 460.602 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 397.943 | 398.612 | 398.017 | 393.853 | 400.091 | 431.398 | 424.280 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 395.324 | 397.625 | 401.836 | 401.340 | 402.416 | 425.201 | 436.756 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 392.875 | 398.964 | 393.054 | 393.216 | 398.128 | 423.056 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 443.936 | 450.801 | 457.325 | 446.173 | 451.723 | 519.222 | 477.823 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 420.685 | 420.481 | 418.616 | 418.072 | 423.489 | 443.940 | 439.842 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 398.742 | 411.008 | 398.642 | 398.385 | 407.853 | 419.023 | 439.180 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.053 | 7.507 | 8.044 | 7.457 | 9.194 | 14.880 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.385 | 7.435 | 7.531 | 7.159 | 8.547 | 13.081 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 80.496 | 79.838 | 80.528 | 79.254 | 78.735 | 94.540 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 71.733 | 71.600 | 72.744 | 71.841 | 73.892 | 83.880 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 71.601 | 70.789 | 71.762 | 71.553 | 72.767 | 83.032 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 70.867 | 71.348 | 71.135 | 70.497 | 72.798 | 84.122 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 86.716 | 84.936 | 86.487 | 85.972 | 87.438 | 108.300 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 88.108 | 86.332 | 87.350 | 87.414 | 89.094 | 99.175 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 71.955 | 71.522 | 72.348 | 71.426 | 73.837 | 83.612 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.841 | 7.422 | 8.061 | 7.282 | 9.269 | 15.648 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.265 | 6.865 | 7.346 | 7.034 | 8.397 | 12.330 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 13.056 | 13.300 | 13.328 | 12.940 | 15.169 | 28.722 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 13.827 | 13.960 | 13.757 | 13.804 | 14.809 | 28.621 | 24.028 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 13.433 | 13.459 | 13.369 | 13.457 | 15.135 | 29.020 | 27.237 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 11.716 | 11.470 | 12.316 | 11.912 | 13.006 | 19.854 | 24.763 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.782 | 6.801 | 6.858 | 6.902 | 10.082 | 14.096 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.741 | 6.734 | 6.747 | 6.687 | 9.574 | 13.408 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.607 | 6.560 | 6.682 | 6.743 | 9.600 | 13.955 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.062 | 6.091 | 6.025 | 6.039 | 9.157 | 12.125 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 383.228 | 396.307 | 385.973 | 387.736 | 394.155 | 420.369 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 388.974 | 385.824 | 392.593 | 385.876 | 387.233 | 413.062 | 416.709 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 385.272 | 385.421 | 389.827 | 392.770 | 394.949 | 417.225 | 424.798 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 391.337 | 392.443 | 389.818 | 399.295 | 393.308 | 404.142 | 426.941 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 64.049 | 63.759 | 66.252 | 64.019 | 73.122 | 81.439 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 63.728 | 63.248 | 63.337 | 63.480 | 68.706 | 79.166 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 60.463 | 61.344 | 61.235 | 60.422 | 66.042 | 75.311 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 60.700 | 59.977 | 60.890 | 60.268 | 65.850 | 72.191 | — |
