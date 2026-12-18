| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 35/36 | 34/36 | 35/36 |
| Synthetic cold | 22/36 | 33/36 | 20/36 | 28/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 29/36 | 31/36 | 30/36 | 27/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 7/8 | 8/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.988 | 0.956 | 0.958 | 0.938 | 0.959 | 3.335 | — |
| Synthetic warm | kujo-source | all | 1 | 0.745 | 0.757 | 0.735 | 0.707 | 0.805 | 1.770 | 0.906 |
| Synthetic warm | kujo-source | extension | 1 | 0.726 | 0.742 | 0.745 | 0.732 | 0.815 | 1.968 | 0.942 |
| Synthetic warm | kujo-source | regex | 1 | 0.700 | 0.703 | 0.667 | 0.680 | 0.791 | 1.777 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.811 | 0.823 | 0.811 | 0.813 | 0.886 | 2.219 | 0.981 |
| Synthetic warm | kujo-source | sorted | 1 | 1.926 | 1.907 | 1.896 | 1.879 | 1.934 | 2.931 | 1.926 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.734 | 0.702 | 0.702 | 0.684 | 0.856 | 1.649 | 0.847 |
| Synthetic warm | kujo-source | first | 1 | 0.631 | 0.609 | 0.641 | 0.605 | 0.663 | 1.484 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.627 | 0.591 | 0.607 | 0.594 | 0.638 | 1.028 | — |
| Synthetic warm | kujo-source | default | 8 | 0.962 | 0.966 | 0.988 | 0.958 | 1.344 | 5.531 | — |
| Synthetic warm | kujo-source | all | 8 | 0.770 | 0.767 | 0.777 | 0.728 | 1.164 | 3.243 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.760 | 0.753 | 0.785 | 0.725 | 1.229 | 3.447 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.722 | 0.673 | 0.724 | 0.674 | 1.192 | 3.197 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.870 | 0.823 | 0.838 | 0.810 | 1.197 | 3.730 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.875 | 1.872 | 1.884 | 1.879 | 2.261 | 5.281 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.733 | 0.701 | 0.724 | 0.712 | 1.242 | 3.121 | — |
| Synthetic warm | kujo-source | first | 8 | 0.635 | 0.610 | 0.647 | 0.598 | 0.667 | 1.736 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.609 | 0.581 | 0.627 | 0.591 | 0.648 | 0.984 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.491 | 2.424 | 2.468 | 2.442 | 2.659 | 7.580 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.653 | 7.615 | 7.585 | 7.583 | 8.431 | 18.157 | 10.969 |
| Synthetic warm | generated-30000 | extension | 1 | 7.248 | 7.238 | 7.162 | 7.107 | 7.788 | 16.905 | 16.727 |
| Synthetic warm | generated-30000 | regex | 1 | 7.182 | 7.201 | 7.143 | 7.128 | 8.578 | 17.305 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 21.259 | 21.319 | 24.050 | 26.886 | 23.228 | 50.418 | 26.053 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.739 | 13.800 | 13.693 | 13.660 | 14.591 | 23.404 | 15.774 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.843 | 6.838 | 6.806 | 6.766 | 7.909 | 13.954 | 14.026 |
| Synthetic warm | generated-30000 | first | 1 | 0.597 | 0.592 | 0.644 | 0.592 | 0.654 | 1.549 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.654 | 0.593 | 0.624 | 0.582 | 0.625 | 0.986 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.117 | 2.203 | 2.104 | 2.047 | 2.181 | 6.553 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.380 | 4.471 | 4.210 | 4.206 | 4.802 | 11.134 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.117 | 3.969 | 3.961 | 3.922 | 4.399 | 10.471 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.087 | 4.149 | 4.248 | 4.212 | 4.872 | 11.054 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 9.313 | 8.968 | 8.787 | 8.955 | 10.221 | 21.407 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.470 | 10.458 | 10.511 | 10.493 | 11.121 | 16.192 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.654 | 3.675 | 3.694 | 3.594 | 4.211 | 8.286 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.626 | 0.633 | 0.619 | 0.586 | 0.654 | 2.852 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.590 | 0.607 | 0.651 | 0.603 | 0.639 | 1.001 | — |
| Synthetic cold | kujo-source | default | 1 | 10.406 | 9.991 | 10.696 | 10.131 | 10.359 | 18.741 | — |
| Synthetic cold | kujo-source | all | 1 | 9.288 | 8.254 | 9.117 | 8.380 | 10.227 | 15.428 | 17.931 |
| Synthetic cold | kujo-source | extension | 1 | 9.402 | 8.216 | 8.927 | 8.888 | 9.442 | 16.175 | 18.728 |
| Synthetic cold | kujo-source | regex | 1 | 8.893 | 8.179 | 8.716 | 8.202 | 9.408 | 16.086 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.674 | 8.802 | 9.296 | 8.955 | 9.800 | 16.225 | 18.182 |
| Synthetic cold | kujo-source | sorted | 1 | 32.566 | 32.309 | 32.609 | 32.213 | 32.398 | 32.257 | 31.064 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.749 | 8.561 | 9.601 | 9.074 | 9.552 | 15.329 | 18.860 |
| Synthetic cold | kujo-source | first | 1 | 7.611 | 6.720 | 7.410 | 6.960 | 7.880 | 13.739 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.724 | 6.456 | 6.886 | 6.488 | 7.575 | 11.799 | — |
| Synthetic cold | kujo-source | default | 8 | 12.751 | 11.963 | 12.705 | 12.954 | 11.737 | 21.813 | — |
| Synthetic cold | kujo-source | all | 8 | 8.974 | 8.290 | 9.120 | 8.624 | 8.981 | 16.070 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.887 | 8.284 | 8.926 | 8.477 | 8.787 | 18.243 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.710 | 7.953 | 8.760 | 8.241 | 8.909 | 17.021 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.394 | 8.570 | 9.350 | 8.704 | 9.094 | 16.915 | — |
| Synthetic cold | kujo-source | sorted | 8 | 31.676 | 32.430 | 32.512 | 32.422 | 32.306 | 32.766 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.243 | 8.461 | 9.548 | 8.969 | 8.728 | 15.648 | — |
| Synthetic cold | kujo-source | first | 8 | 7.473 | 6.649 | 7.493 | 6.957 | 7.970 | 14.942 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.706 | 6.540 | 7.001 | 6.424 | 7.551 | 12.090 | — |
| Synthetic cold | generated-30000 | default | 1 | 32.663 | 31.749 | 32.463 | 32.037 | 32.314 | 44.017 | — |
| Synthetic cold | generated-30000 | all | 1 | 62.115 | 61.473 | 61.740 | 60.932 | 63.319 | 79.505 | 74.385 |
| Synthetic cold | generated-30000 | extension | 1 | 62.284 | 62.700 | 62.901 | 60.321 | 65.435 | 79.028 | 82.435 |
| Synthetic cold | generated-30000 | regex | 1 | 67.229 | 64.663 | 66.115 | 66.103 | 71.702 | 83.141 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 141.244 | 140.140 | 140.121 | 138.625 | 144.134 | 182.810 | 154.253 |
| Synthetic cold | generated-30000 | sorted | 1 | 90.570 | 91.316 | 88.968 | 90.094 | 88.726 | 101.213 | 89.161 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 60.486 | 61.195 | 61.174 | 61.039 | 62.675 | 74.269 | 79.185 |
| Synthetic cold | generated-30000 | first | 1 | 7.359 | 6.666 | 7.332 | 6.886 | 7.924 | 14.518 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.716 | 6.199 | 6.833 | 6.486 | 7.675 | 11.978 | — |
| Synthetic cold | generated-30000 | default | 8 | 18.199 | 17.310 | 18.230 | 17.620 | 17.511 | 29.914 | — |
| Synthetic cold | generated-30000 | all | 8 | 18.292 | 17.600 | 18.643 | 18.236 | 18.192 | 30.458 | — |
| Synthetic cold | generated-30000 | extension | 8 | 18.404 | 17.875 | 18.498 | 18.307 | 17.886 | 29.476 | — |
| Synthetic cold | generated-30000 | regex | 8 | 18.387 | 17.534 | 18.527 | 17.899 | 18.114 | 29.630 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 43.763 | 42.997 | 43.697 | 43.622 | 45.344 | 60.822 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.355 | 41.006 | 40.614 | 40.625 | 42.835 | 49.911 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 18.691 | 17.815 | 18.332 | 18.369 | 17.925 | 27.421 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.486 | 6.744 | 7.331 | 6.726 | 8.104 | 14.753 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.730 | 6.532 | 6.854 | 6.463 | 7.586 | 11.975 | — |
| Million entries warm | generated-1000000 | default | 1 | 51.647 | 52.501 | 52.002 | 51.375 | 58.532 | 171.030 | — |
| Million entries warm | generated-1000000 | all | 1 | 242.103 | 240.086 | 238.970 | 238.721 | 269.684 | 533.919 | 338.947 |
| Million entries warm | generated-1000000 | extension | 1 | 227.078 | 227.409 | 226.345 | 225.635 | 242.742 | 485.594 | 527.573 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 215.920 | 217.133 | 216.934 | 216.744 | 242.937 | 399.970 | 440.853 |
| Million entries warm | generated-1000000 | default | 8 | 24.591 | 23.761 | 23.823 | 23.448 | 27.311 | 79.068 | — |
| Million entries warm | generated-1000000 | all | 8 | 224.337 | 224.037 | 103.842 | 103.028 | 118.881 | 224.028 | — |
| Million entries warm | generated-1000000 | extension | 8 | 93.913 | 93.377 | 93.663 | 94.074 | 103.741 | 194.424 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 89.000 | 88.715 | 88.357 | 88.075 | 104.054 | 161.097 | — |
| Production warm | linux-6.12 | default | 1 | 39.309 | 38.875 | 38.373 | 38.039 | 40.681 | 84.431 | — |
| Production warm | linux-6.12 | all | 1 | 36.529 | 36.089 | 35.202 | 35.203 | 40.063 | 79.701 | 55.766 |
| Production warm | linux-6.12 | extension | 1 | 32.593 | 32.996 | 32.996 | 33.181 | 35.267 | 58.469 | 71.439 |
| Production warm | linux-6.12 | regex | 1 | 31.205 | 31.212 | 30.567 | 30.952 | 36.429 | 58.206 | — |
| Production warm | linux-6.12 | metadata | 1 | 117.823 | 117.828 | 117.672 | 117.581 | 124.996 | 225.917 | 139.372 |
| Production warm | linux-6.12 | sorted | 1 | 51.441 | 51.379 | 51.562 | 51.553 | 55.849 | 94.632 | 69.899 |
| Production warm | linux-6.12 | traversal-only | 1 | 33.454 | 33.921 | 34.251 | 33.460 | 38.252 | 58.665 | 66.572 |
| Production warm | linux-6.12 | first | 1 | 0.623 | 0.623 | 0.643 | 0.603 | 0.677 | 1.445 | — |
| Production warm | linux-6.12 | startup | 1 | 0.597 | 0.597 | 0.633 | 0.610 | 0.640 | 1.006 | — |
| Production warm | linux-6.12 | default | 8 | 16.257 | 15.785 | 15.833 | 15.635 | 17.704 | 34.643 | — |
| Production warm | linux-6.12 | all | 8 | 15.077 | 14.346 | 14.107 | 14.165 | 16.489 | 28.862 | — |
| Production warm | linux-6.12 | extension | 8 | 12.057 | 12.187 | 11.976 | 12.007 | 14.118 | 25.654 | — |
| Production warm | linux-6.12 | regex | 8 | 12.523 | 12.204 | 12.375 | 12.352 | 15.260 | 27.441 | — |
| Production warm | linux-6.12 | metadata | 8 | 36.066 | 36.278 | 35.858 | 35.162 | 39.414 | 71.511 | — |
| Production warm | linux-6.12 | sorted | 8 | 32.157 | 31.744 | 31.604 | 32.305 | 35.024 | 44.206 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.959 | 12.414 | 12.080 | 12.039 | 14.550 | 23.705 | — |
| Production warm | linux-6.12 | first | 8 | 0.650 | 0.640 | 0.661 | 0.619 | 0.686 | 2.029 | — |
| Production warm | linux-6.12 | startup | 8 | 0.614 | 0.588 | 0.650 | 0.620 | 0.659 | 1.033 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 29.243 | 29.636 | 30.636 | 30.083 | 31.283 | 55.904 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 18.519 | 18.791 | 18.857 | 18.376 | 20.224 | 37.853 | 32.833 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 17.726 | 17.518 | 18.083 | 17.993 | 19.214 | 30.338 | 40.781 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.095 | 16.052 | 16.390 | 16.278 | 18.260 | 28.583 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 43.388 | 43.137 | 46.410 | 46.726 | 47.712 | 88.207 | 60.594 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 24.291 | 23.937 | 24.437 | 24.275 | 25.442 | 41.534 | 37.158 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.302 | 16.204 | 16.390 | 16.299 | 17.966 | 27.447 | 35.291 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.631 | 0.630 | 0.626 | 0.605 | 0.676 | 1.460 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.623 | 0.602 | 0.626 | 0.612 | 0.640 | 1.009 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 14.730 | 14.966 | 14.192 | 13.525 | 15.520 | 27.832 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.531 | 8.597 | 8.451 | 8.487 | 9.543 | 16.812 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.644 | 7.598 | 7.570 | 7.674 | 8.289 | 15.263 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.645 | 7.743 | 7.696 | 7.561 | 8.994 | 15.538 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 12.911 | 13.089 | 13.057 | 13.174 | 14.892 | 28.103 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.485 | 15.399 | 15.046 | 14.905 | 16.571 | 21.839 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.620 | 7.832 | 7.521 | 7.543 | 8.739 | 13.922 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.628 | 0.607 | 0.617 | 0.615 | 0.675 | 2.797 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.634 | 0.611 | 0.604 | 0.603 | 0.621 | 0.978 | — |
| Production cold | linux-6.12 | default | 1 | 504.407 | 504.563 | 494.450 | 508.610 | 508.338 | 593.593 | — |
| Production cold | linux-6.12 | all | 1 | 487.965 | 487.256 | 492.929 | 488.964 | 494.424 | 545.348 | 532.561 |
| Production cold | linux-6.12 | extension | 1 | 485.132 | 486.404 | 489.156 | 494.973 | 488.452 | 528.760 | 541.129 |
| Production cold | linux-6.12 | regex | 1 | 497.139 | 495.700 | 495.461 | 496.953 | 497.919 | 528.574 | — |
| Production cold | linux-6.12 | metadata | 1 | 689.014 | 672.430 | 693.120 | 676.208 | 681.751 | 836.189 | 708.396 |
| Production cold | linux-6.12 | sorted | 1 | 532.161 | 530.438 | 529.427 | 534.834 | 538.013 | 576.468 | 559.652 |
| Production cold | linux-6.12 | traversal-only | 1 | 554.413 | 534.985 | 546.556 | 523.068 | 522.843 | 559.878 | 576.911 |
| Production cold | linux-6.12 | first | 1 | 7.603 | 6.947 | 7.689 | 7.259 | 8.344 | 13.862 | — |
| Production cold | linux-6.12 | startup | 1 | 6.792 | 6.604 | 7.078 | 6.733 | 7.836 | 12.194 | — |
| Production cold | linux-6.12 | default | 8 | 87.610 | 86.455 | 86.997 | 86.754 | 89.175 | 115.542 | — |
| Production cold | linux-6.12 | all | 8 | 86.206 | 84.632 | 85.661 | 85.374 | 86.558 | 101.247 | — |
| Production cold | linux-6.12 | extension | 8 | 85.300 | 83.272 | 84.512 | 83.592 | 85.620 | 98.951 | — |
| Production cold | linux-6.12 | regex | 8 | 84.228 | 82.765 | 84.292 | 84.138 | 85.471 | 99.849 | — |
| Production cold | linux-6.12 | metadata | 8 | 143.171 | 140.633 | 142.171 | 141.960 | 146.693 | 190.376 | — |
| Production cold | linux-6.12 | sorted | 8 | 108.766 | 107.919 | 109.144 | 108.532 | 110.564 | 127.394 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 84.627 | 83.491 | 84.327 | 84.301 | 85.040 | 97.204 | — |
| Production cold | linux-6.12 | first | 8 | 7.655 | 6.773 | 7.574 | 7.061 | 8.136 | 14.856 | — |
| Production cold | linux-6.12 | startup | 8 | 6.922 | 6.609 | 6.998 | 6.591 | 7.752 | 12.212 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 404.005 | 404.236 | 405.823 | 406.348 | 403.918 | 439.728 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 389.925 | 383.410 | 383.061 | 382.415 | 377.888 | 411.417 | 403.169 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 390.222 | 383.809 | 380.568 | 384.912 | 381.341 | 401.120 | 414.122 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 388.916 | 379.747 | 382.458 | 388.758 | 383.225 | 402.078 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 426.410 | 426.244 | 427.824 | 429.348 | 430.949 | 492.069 | 453.617 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 399.098 | 397.325 | 398.309 | 401.488 | 400.238 | 420.398 | 415.224 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 380.628 | 381.579 | 384.982 | 383.764 | 385.154 | 404.468 | 414.068 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.746 | 6.933 | 7.600 | 7.176 | 8.206 | 13.790 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.893 | 6.563 | 7.111 | 6.801 | 7.725 | 12.174 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 79.131 | 78.068 | 78.006 | 78.088 | 76.990 | 90.510 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 70.129 | 69.543 | 70.409 | 70.014 | 71.664 | 82.066 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 69.504 | 68.725 | 70.161 | 68.908 | 71.703 | 81.684 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 69.272 | 69.126 | 69.345 | 69.211 | 71.489 | 81.229 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 82.781 | 82.644 | 83.937 | 83.381 | 84.602 | 104.079 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 87.230 | 84.614 | 86.979 | 86.664 | 88.134 | 96.989 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 71.444 | 71.499 | 71.532 | 71.424 | 72.370 | 81.433 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.744 | 6.903 | 7.648 | 7.231 | 8.258 | 14.851 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.842 | 6.547 | 7.256 | 6.824 | 7.931 | 12.137 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.985 | 10.872 | 10.860 | 10.838 | 12.743 | 25.353 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.558 | 10.562 | 10.439 | 10.391 | 11.813 | 23.714 | 21.093 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.676 | 10.684 | 10.631 | 10.570 | 11.841 | 24.429 | 24.133 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.303 | 10.302 | 10.284 | 10.134 | 11.740 | 17.978 | 22.914 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.454 | 6.429 | 6.406 | 6.566 | 9.388 | 13.521 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.316 | 6.273 | 6.284 | 6.224 | 8.977 | 12.035 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.388 | 6.262 | 6.267 | 6.422 | 9.083 | 13.256 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.917 | 5.982 | 5.977 | 6.008 | 8.938 | 10.941 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 392.188 | 402.817 | 392.879 | 411.643 | 404.214 | 423.283 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 410.011 | 408.678 | 409.781 | 390.588 | 411.011 | 435.763 | 436.310 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 400.158 | 389.341 | 387.812 | 386.874 | 397.839 | 418.602 | 415.531 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 393.394 | 398.138 | 390.224 | 387.678 | 394.264 | 411.915 | 414.853 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 63.310 | 61.885 | 62.841 | 62.648 | 69.001 | 78.340 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 62.134 | 63.009 | 64.502 | 64.018 | 68.798 | 76.953 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 61.674 | 61.110 | 62.495 | 61.328 | 66.593 | 75.768 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 62.597 | 61.201 | 62.081 | 61.803 | 66.340 | 73.105 | — |
