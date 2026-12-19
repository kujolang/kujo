| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 4/36 | 22/36 | 3/36 | 26/36 |
| Synthetic cold | 2/36 | 8/36 | 2/36 | 9/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 20/36 | 30/36 | 21/36 | 31/36 |
| Production cold | 2/36 | 18/36 | 1/36 | 19/36 |
| Wide frontier warm | 7/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 0/8 | 8/8 | 0/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.984 | 1.096 | 1.847 | 1.069 | 0.983 | 3.429 | — |
| Synthetic warm | kujo-source | all | 1 | 1.660 | 0.845 | 1.565 | 0.783 | 0.807 | 1.902 | 0.925 |
| Synthetic warm | kujo-source | extension | 1 | 1.556 | 0.763 | 1.580 | 0.796 | 0.823 | 1.981 | 0.955 |
| Synthetic warm | kujo-source | regex | 1 | 1.522 | 0.767 | 1.526 | 0.754 | 0.801 | 1.783 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.721 | 0.893 | 1.663 | 0.887 | 0.918 | 2.267 | 1.002 |
| Synthetic warm | kujo-source | sorted | 1 | 2.770 | 1.896 | 2.730 | 1.886 | 1.901 | 2.936 | 1.916 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.569 | 0.778 | 1.527 | 0.758 | 0.852 | 1.705 | 0.862 |
| Synthetic warm | kujo-source | first | 1 | 1.453 | 0.671 | 1.414 | 0.658 | 0.652 | 1.451 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.386 | 0.645 | 1.350 | 0.626 | 0.650 | 1.024 | — |
| Synthetic warm | kujo-source | default | 8 | 2.379 | 1.388 | 2.385 | 1.434 | 1.404 | 4.677 | — |
| Synthetic warm | kujo-source | all | 8 | 2.095 | 1.162 | 2.071 | 1.214 | 1.134 | 4.235 | — |
| Synthetic warm | kujo-source | extension | 8 | 2.162 | 1.233 | 2.092 | 1.198 | 1.188 | 4.342 | — |
| Synthetic warm | kujo-source | regex | 8 | 2.089 | 1.172 | 2.091 | 1.176 | 1.147 | 4.192 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.205 | 1.242 | 2.123 | 1.369 | 1.238 | 3.681 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.208 | 2.379 | 3.165 | 2.280 | 2.285 | 5.318 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 2.002 | 1.182 | 1.977 | 1.113 | 1.141 | 3.161 | — |
| Synthetic warm | kujo-source | first | 8 | 1.508 | 0.667 | 1.373 | 0.665 | 0.676 | 2.724 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.355 | 0.637 | 1.314 | 0.645 | 0.622 | 1.024 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.452 | 2.524 | 3.371 | 2.500 | 2.768 | 7.822 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.715 | 7.753 | 8.687 | 7.733 | 8.538 | 18.464 | 10.998 |
| Synthetic warm | generated-30000 | extension | 1 | 8.132 | 7.115 | 8.027 | 7.172 | 7.721 | 16.756 | 16.708 |
| Synthetic warm | generated-30000 | regex | 1 | 8.405 | 7.450 | 8.268 | 7.291 | 8.640 | 17.738 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 37.385 | 36.126 | 36.428 | 35.005 | 37.860 | 61.646 | 38.920 |
| Synthetic warm | generated-30000 | sorted | 1 | 15.077 | 14.112 | 14.876 | 13.886 | 14.873 | 23.428 | 15.794 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.889 | 6.846 | 7.763 | 6.812 | 8.000 | 14.108 | 14.133 |
| Synthetic warm | generated-30000 | first | 1 | 1.434 | 0.679 | 1.378 | 0.652 | 0.665 | 1.538 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.289 | 0.642 | 1.284 | 0.641 | 0.626 | 1.002 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.908 | 2.039 | 2.861 | 1.998 | 2.103 | 6.245 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.343 | 4.504 | 5.379 | 4.396 | 5.008 | 10.907 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.271 | 4.244 | 5.129 | 4.297 | 4.604 | 10.320 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.396 | 4.335 | 5.281 | 4.299 | 5.051 | 11.926 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 12.007 | 11.163 | 12.220 | 10.777 | 12.202 | 22.433 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.996 | 10.518 | 11.460 | 10.563 | 11.299 | 16.243 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.878 | 3.923 | 4.876 | 3.876 | 4.501 | 9.385 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.534 | 0.704 | 1.541 | 0.674 | 0.689 | 3.258 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.379 | 0.673 | 1.391 | 0.650 | 0.634 | 1.040 | — |
| Synthetic cold | kujo-source | default | 1 | 23.769 | 13.955 | 24.500 | 14.921 | 12.705 | 21.230 | — |
| Synthetic cold | kujo-source | all | 1 | 19.111 | 10.079 | 19.354 | 10.291 | 9.165 | 15.170 | 16.228 |
| Synthetic cold | kujo-source | extension | 1 | 18.905 | 10.189 | 18.753 | 10.383 | 9.055 | 15.800 | 16.958 |
| Synthetic cold | kujo-source | regex | 1 | 20.265 | 11.043 | 21.000 | 10.837 | 9.926 | 16.378 | — |
| Synthetic cold | kujo-source | metadata | 1 | 20.811 | 11.188 | 20.527 | 11.483 | 10.192 | 17.493 | 18.321 |
| Synthetic cold | kujo-source | sorted | 1 | 33.251 | 32.870 | 32.972 | 33.281 | 33.033 | 32.929 | 31.366 |
| Synthetic cold | kujo-source | traversal-only | 1 | 20.655 | 11.049 | 20.911 | 11.428 | 9.928 | 16.395 | 18.857 |
| Synthetic cold | kujo-source | first | 1 | 18.506 | 8.997 | 18.078 | 9.483 | 8.371 | 13.886 | — |
| Synthetic cold | kujo-source | startup | 1 | 14.174 | 7.958 | 14.160 | 8.059 | 8.087 | 12.499 | — |
| Synthetic cold | kujo-source | default | 8 | 25.735 | 14.763 | 25.307 | 15.052 | 12.883 | 23.727 | — |
| Synthetic cold | kujo-source | all | 8 | 20.313 | 10.256 | 20.068 | 10.458 | 9.748 | 16.828 | — |
| Synthetic cold | kujo-source | extension | 8 | 20.007 | 10.290 | 19.524 | 11.224 | 9.434 | 17.355 | — |
| Synthetic cold | kujo-source | regex | 8 | 20.570 | 10.771 | 20.330 | 11.073 | 9.566 | 18.983 | — |
| Synthetic cold | kujo-source | metadata | 8 | 19.978 | 10.241 | 19.868 | 10.638 | 9.549 | 18.981 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.654 | 33.075 | 32.683 | 32.724 | 33.110 | 32.533 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 20.022 | 10.609 | 20.470 | 10.849 | 9.649 | 17.441 | — |
| Synthetic cold | kujo-source | first | 8 | 18.055 | 9.072 | 18.296 | 9.442 | 8.361 | 15.781 | — |
| Synthetic cold | kujo-source | startup | 8 | 15.259 | 8.139 | 15.014 | 8.109 | 8.134 | 12.985 | — |
| Synthetic cold | generated-30000 | default | 1 | 46.277 | 35.607 | 45.659 | 35.655 | 34.329 | 44.701 | — |
| Synthetic cold | generated-30000 | all | 1 | 76.966 | 66.810 | 80.104 | 66.885 | 66.629 | 80.756 | 78.198 |
| Synthetic cold | generated-30000 | extension | 1 | 76.913 | 67.189 | 77.049 | 67.666 | 68.124 | 79.486 | 85.704 |
| Synthetic cold | generated-30000 | regex | 1 | 78.663 | 69.883 | 76.849 | 66.837 | 68.523 | 79.949 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 147.412 | 140.193 | 152.646 | 138.080 | 141.329 | 178.173 | 151.837 |
| Synthetic cold | generated-30000 | sorted | 1 | 91.081 | 87.232 | 93.652 | 90.214 | 92.112 | 97.436 | 88.996 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 74.498 | 66.520 | 75.818 | 65.415 | 65.816 | 78.879 | 84.228 |
| Synthetic cold | generated-30000 | first | 1 | 18.316 | 9.127 | 18.432 | 9.358 | 8.319 | 14.564 | — |
| Synthetic cold | generated-30000 | startup | 1 | 14.206 | 8.173 | 14.429 | 8.166 | 7.989 | 12.494 | — |
| Synthetic cold | generated-30000 | default | 8 | 29.803 | 19.417 | 29.372 | 19.626 | 17.453 | 29.752 | — |
| Synthetic cold | generated-30000 | all | 8 | 28.464 | 19.406 | 29.554 | 19.897 | 18.842 | 28.810 | — |
| Synthetic cold | generated-30000 | extension | 8 | 29.185 | 19.908 | 29.059 | 19.602 | 18.330 | 31.663 | — |
| Synthetic cold | generated-30000 | regex | 8 | 29.776 | 19.675 | 30.250 | 20.455 | 18.767 | 30.942 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 56.451 | 46.952 | 56.448 | 46.979 | 47.503 | 67.377 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 44.812 | 43.553 | 44.838 | 43.706 | 43.608 | 49.378 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 28.939 | 19.306 | 28.861 | 19.512 | 18.217 | 27.043 | — |
| Synthetic cold | generated-30000 | first | 8 | 19.242 | 9.576 | 19.416 | 9.417 | 8.262 | 15.413 | — |
| Synthetic cold | generated-30000 | startup | 8 | 15.041 | 7.991 | 15.000 | 8.019 | 7.826 | 12.471 | — |
| Million entries warm | generated-1000000 | default | 1 | 55.168 | 53.591 | 55.188 | 54.563 | 60.797 | 173.602 | — |
| Million entries warm | generated-1000000 | all | 1 | 239.431 | 239.765 | 241.717 | 240.115 | 268.233 | 541.276 | 339.647 |
| Million entries warm | generated-1000000 | extension | 1 | 228.476 | 226.535 | 228.093 | 226.651 | 244.257 | 487.574 | 531.735 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 218.183 | 215.332 | 215.823 | 215.106 | 246.415 | 400.819 | 443.435 |
| Million entries warm | generated-1000000 | default | 8 | 24.738 | 23.814 | 24.977 | 23.844 | 27.517 | 80.471 | — |
| Million entries warm | generated-1000000 | all | 8 | 225.128 | 224.522 | 106.072 | 105.605 | 119.043 | 212.574 | — |
| Million entries warm | generated-1000000 | extension | 8 | 93.035 | 93.598 | 94.914 | 92.927 | 103.576 | 193.670 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 89.056 | 87.653 | 88.918 | 87.690 | 105.064 | 162.237 | — |
| Production warm | linux-6.12 | default | 1 | 39.184 | 37.808 | 41.622 | 40.940 | 43.642 | 85.018 | — |
| Production warm | linux-6.12 | all | 1 | 34.680 | 33.223 | 34.745 | 34.396 | 37.086 | 74.609 | 53.441 |
| Production warm | linux-6.12 | extension | 1 | 34.750 | 33.587 | 35.570 | 34.529 | 35.762 | 59.397 | 72.882 |
| Production warm | linux-6.12 | regex | 1 | 35.224 | 33.549 | 34.471 | 32.922 | 38.763 | 60.671 | — |
| Production warm | linux-6.12 | metadata | 1 | 117.751 | 116.826 | 117.109 | 116.850 | 123.078 | 223.634 | 136.990 |
| Production warm | linux-6.12 | sorted | 1 | 51.812 | 50.921 | 52.283 | 50.865 | 54.861 | 90.699 | 69.801 |
| Production warm | linux-6.12 | traversal-only | 1 | 31.582 | 29.838 | 32.534 | 32.050 | 35.313 | 53.986 | 63.476 |
| Production warm | linux-6.12 | first | 1 | 1.383 | 0.675 | 1.362 | 0.672 | 0.661 | 1.444 | — |
| Production warm | linux-6.12 | startup | 1 | 1.239 | 0.639 | 1.256 | 0.634 | 0.638 | 0.994 | — |
| Production warm | linux-6.12 | default | 8 | 17.081 | 16.497 | 17.373 | 16.316 | 18.419 | 35.475 | — |
| Production warm | linux-6.12 | all | 8 | 14.357 | 13.762 | 14.691 | 13.818 | 16.247 | 28.517 | — |
| Production warm | linux-6.12 | extension | 8 | 13.847 | 13.086 | 13.735 | 12.636 | 14.760 | 26.599 | — |
| Production warm | linux-6.12 | regex | 8 | 14.686 | 13.579 | 14.602 | 13.900 | 16.462 | 28.706 | — |
| Production warm | linux-6.12 | metadata | 8 | 36.959 | 35.866 | 37.348 | 36.496 | 39.671 | 72.449 | — |
| Production warm | linux-6.12 | sorted | 8 | 41.514 | 39.967 | 54.952 | 48.560 | 45.365 | 54.277 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 14.888 | 13.752 | 14.990 | 14.103 | 16.410 | 25.857 | — |
| Production warm | linux-6.12 | first | 8 | 1.458 | 0.675 | 1.492 | 0.674 | 0.770 | 2.691 | — |
| Production warm | linux-6.12 | startup | 8 | 1.715 | 2.126 | 2.628 | 2.277 | 1.566 | 1.329 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 33.905 | 32.691 | 33.235 | 32.335 | 33.102 | 58.477 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 24.860 | 24.005 | 25.667 | 24.432 | 25.370 | 43.238 | 37.914 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 20.428 | 19.565 | 21.540 | 21.115 | 20.313 | 31.218 | 42.013 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 24.237 | 23.205 | 23.883 | 22.838 | 23.983 | 34.787 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 49.542 | 48.411 | 49.422 | 48.458 | 50.492 | 89.741 | 62.456 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 31.412 | 30.170 | 31.110 | 30.592 | 31.439 | 48.763 | 42.235 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 21.132 | 19.278 | 20.925 | 19.101 | 21.264 | 30.761 | 39.890 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.395 | 0.674 | 1.403 | 0.674 | 0.680 | 1.425 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.371 | 0.657 | 1.310 | 0.631 | 0.635 | 1.035 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 14.545 | 13.460 | 14.734 | 13.422 | 13.674 | 25.886 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.565 | 8.801 | 9.506 | 8.879 | 9.546 | 16.835 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.815 | 7.779 | 8.807 | 7.920 | 8.697 | 15.875 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.774 | 7.820 | 8.661 | 7.839 | 9.224 | 15.787 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 16.766 | 15.133 | 16.074 | 15.375 | 16.267 | 29.331 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 16.785 | 15.880 | 16.771 | 15.229 | 16.453 | 23.644 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.937 | 7.921 | 8.955 | 7.859 | 9.033 | 14.381 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.447 | 0.679 | 1.426 | 0.682 | 0.671 | 2.832 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.314 | 0.644 | 1.263 | 0.631 | 0.639 | 1.035 | — |
| Production cold | linux-6.12 | default | 1 | 512.633 | 498.232 | 549.674 | 507.406 | 514.620 | 615.782 | — |
| Production cold | linux-6.12 | all | 1 | 494.279 | 485.884 | 495.818 | 480.231 | 479.534 | 535.025 | 505.390 |
| Production cold | linux-6.12 | extension | 1 | 493.634 | 477.491 | 479.389 | 481.634 | 482.866 | 520.145 | 526.943 |
| Production cold | linux-6.12 | regex | 1 | 486.304 | 481.623 | 491.026 | 483.225 | 483.775 | 512.146 | — |
| Production cold | linux-6.12 | metadata | 1 | 689.599 | 682.992 | 676.450 | 667.554 | 661.594 | 827.494 | 709.915 |
| Production cold | linux-6.12 | sorted | 1 | 522.649 | 514.909 | 518.220 | 505.671 | 517.836 | 554.107 | 524.328 |
| Production cold | linux-6.12 | traversal-only | 1 | 490.085 | 491.035 | 528.542 | 486.983 | 498.177 | 529.517 | 560.482 |
| Production cold | linux-6.12 | first | 1 | 19.054 | 9.818 | 19.138 | 9.998 | 8.972 | 15.168 | — |
| Production cold | linux-6.12 | startup | 1 | 14.875 | 8.178 | 14.919 | 8.047 | 8.342 | 12.781 | — |
| Production cold | linux-6.12 | default | 8 | 100.425 | 89.177 | 99.567 | 90.448 | 90.840 | 116.337 | — |
| Production cold | linux-6.12 | all | 8 | 98.013 | 88.536 | 98.471 | 88.636 | 87.235 | 105.482 | — |
| Production cold | linux-6.12 | extension | 8 | 96.505 | 86.804 | 97.269 | 86.250 | 86.060 | 103.680 | — |
| Production cold | linux-6.12 | regex | 8 | 95.029 | 85.229 | 96.067 | 87.094 | 85.966 | 101.214 | — |
| Production cold | linux-6.12 | metadata | 8 | 155.910 | 148.664 | 155.149 | 145.925 | 147.243 | 194.291 | — |
| Production cold | linux-6.12 | sorted | 8 | 119.319 | 111.748 | 118.352 | 111.886 | 111.585 | 129.674 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 95.759 | 84.786 | 95.173 | 85.518 | 85.999 | 99.437 | — |
| Production cold | linux-6.12 | first | 8 | 19.017 | 9.291 | 18.721 | 9.788 | 8.636 | 15.637 | — |
| Production cold | linux-6.12 | startup | 8 | 14.850 | 8.200 | 15.014 | 8.116 | 8.311 | 12.930 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 436.141 | 439.819 | 445.242 | 432.305 | 427.527 | 462.016 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 424.051 | 407.286 | 420.993 | 403.485 | 403.995 | 428.761 | 431.096 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 417.860 | 416.503 | 419.837 | 410.163 | 403.629 | 425.302 | 440.857 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 412.494 | 413.928 | 418.345 | 409.600 | 405.396 | 430.255 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 469.978 | 464.737 | 474.098 | 463.448 | 458.076 | 518.621 | 483.867 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 434.242 | 439.930 | 443.592 | 434.008 | 427.833 | 454.223 | 448.325 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 422.695 | 416.599 | 420.253 | 409.535 | 414.138 | 426.771 | 434.762 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 18.830 | 9.714 | 19.243 | 9.951 | 8.963 | 15.120 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 15.621 | 8.201 | 15.577 | 8.282 | 8.439 | 12.983 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 118.285 | 99.020 | 110.631 | 100.846 | 103.905 | 113.442 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 96.418 | 84.619 | 96.153 | 84.396 | 85.644 | 98.549 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 82.009 | 72.236 | 81.523 | 72.800 | 72.586 | 84.386 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 81.533 | 72.006 | 83.923 | 72.648 | 73.420 | 82.445 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 93.721 | 84.386 | 94.870 | 84.908 | 85.373 | 106.595 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 94.622 | 88.050 | 95.478 | 88.066 | 88.283 | 98.133 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 81.070 | 70.352 | 81.502 | 73.071 | 73.030 | 81.650 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 18.748 | 9.343 | 18.765 | 9.766 | 8.805 | 15.852 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 15.119 | 8.288 | 15.139 | 8.247 | 8.274 | 13.075 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 16.428 | 15.271 | 15.961 | 14.837 | 17.325 | 30.193 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 15.873 | 14.680 | 15.481 | 14.676 | 16.338 | 29.387 | 25.268 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 15.904 | 14.798 | 15.274 | 14.181 | 15.756 | 29.519 | 27.825 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 11.538 | 10.685 | 11.809 | 10.891 | 12.239 | 18.597 | 23.268 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 8.081 | 7.181 | 8.088 | 7.368 | 10.304 | 14.558 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 8.166 | 7.193 | 8.253 | 6.996 | 10.131 | 13.752 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 8.162 | 7.205 | 8.060 | 7.038 | 10.102 | 14.345 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 7.029 | 6.127 | 7.079 | 6.114 | 9.145 | 12.105 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 404.743 | 396.111 | 414.657 | 399.397 | 399.939 | 424.308 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 399.586 | 390.789 | 401.077 | 390.848 | 394.212 | 418.758 | 423.141 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 404.122 | 395.130 | 400.370 | 394.744 | 395.727 | 415.480 | 411.911 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 411.365 | 393.495 | 412.811 | 407.102 | 404.861 | 419.463 | 425.573 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 73.039 | 63.588 | 74.001 | 64.015 | 67.928 | 78.061 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 70.750 | 61.284 | 70.967 | 61.442 | 64.897 | 72.617 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 70.990 | 61.317 | 71.555 | 61.979 | 65.629 | 74.586 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 70.925 | 61.241 | 71.224 | 61.479 | 64.848 | 72.138 | — |
