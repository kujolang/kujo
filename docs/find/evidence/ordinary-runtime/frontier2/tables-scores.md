| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 33/36 | 35/36 | 27/36 | 34/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 34/36 | 34/36 | 34/36 |
| Production cold | 25/36 | 26/36 | 26/36 | 24/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 4/8 | 5/8 | 3/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.330 | 1.303 | 1.413 | 1.307 | 1.488 | 4.404 | — |
| Synthetic warm | kujo-source | all | 1 | 1.006 | 0.986 | 1.053 | 0.978 | 1.205 | 2.658 | 1.385 |
| Synthetic warm | kujo-source | extension | 1 | 1.011 | 0.991 | 1.033 | 0.990 | 1.175 | 2.893 | 1.435 |
| Synthetic warm | kujo-source | regex | 1 | 0.976 | 0.934 | 0.971 | 0.939 | 1.208 | 2.651 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.203 | 1.190 | 1.215 | 1.160 | 1.448 | 3.309 | 1.585 |
| Synthetic warm | kujo-source | sorted | 1 | 2.462 | 2.491 | 2.496 | 2.416 | 2.746 | 4.152 | 2.628 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.996 | 0.923 | 1.006 | 0.951 | 1.230 | 2.390 | 1.289 |
| Synthetic warm | kujo-source | first | 1 | 0.845 | 0.798 | 0.838 | 0.791 | 0.959 | 2.020 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.769 | 0.748 | 0.767 | 0.734 | 0.839 | 1.458 | — |
| Synthetic warm | kujo-source | default | 8 | 1.401 | 1.368 | 1.365 | 1.307 | 1.868 | 6.053 | — |
| Synthetic warm | kujo-source | all | 8 | 1.058 | 1.035 | 1.081 | 0.985 | 1.559 | 4.312 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.106 | 1.083 | 1.087 | 1.008 | 1.578 | 4.559 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.986 | 0.939 | 0.966 | 0.943 | 1.506 | 4.173 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.718 | 1.717 | 1.701 | 1.666 | 1.739 | 4.825 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.505 | 2.561 | 2.551 | 2.495 | 3.034 | 5.712 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.001 | 0.972 | 1.020 | 0.945 | 1.617 | 4.012 | — |
| Synthetic warm | kujo-source | first | 8 | 0.830 | 0.805 | 0.843 | 0.801 | 0.919 | 2.585 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.782 | 0.754 | 0.798 | 0.745 | 0.820 | 1.425 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.029 | 3.971 | 4.159 | 3.995 | 4.460 | 9.852 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.642 | 13.785 | 13.923 | 13.672 | 15.173 | 25.593 | 20.422 |
| Synthetic warm | generated-30000 | extension | 1 | 12.963 | 13.005 | 13.170 | 13.132 | 13.944 | 24.379 | 25.437 |
| Synthetic warm | generated-30000 | regex | 1 | 12.843 | 12.932 | 12.890 | 12.732 | 14.808 | 24.917 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 57.400 | 57.346 | 56.798 | 56.275 | 61.958 | 124.977 | 67.882 |
| Synthetic warm | generated-30000 | sorted | 1 | 21.826 | 21.491 | 21.292 | 21.308 | 23.061 | 32.871 | 26.851 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.711 | 12.605 | 12.742 | 12.611 | 14.312 | 21.405 | 22.514 |
| Synthetic warm | generated-30000 | first | 1 | 0.849 | 0.777 | 0.813 | 0.779 | 0.918 | 2.063 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.787 | 0.725 | 0.775 | 0.778 | 0.907 | 1.484 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.855 | 2.826 | 2.884 | 2.875 | 3.019 | 8.174 | — |
| Synthetic warm | generated-30000 | all | 8 | 6.925 | 6.027 | 6.105 | 6.083 | 7.045 | 14.376 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.641 | 5.804 | 5.672 | 5.698 | 6.464 | 13.414 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.787 | 5.598 | 5.750 | 5.574 | 6.803 | 13.877 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 18.390 | 18.493 | 18.181 | 18.247 | 21.836 | 42.613 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.984 | 14.792 | 14.931 | 15.210 | 15.710 | 21.707 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.303 | 5.232 | 5.358 | 5.290 | 6.378 | 11.356 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.834 | 0.808 | 0.808 | 0.775 | 0.913 | 4.001 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.777 | 0.734 | 0.773 | 0.758 | 0.835 | 1.457 | — |
| Synthetic cold | kujo-source | default | 1 | 13.568 | 12.073 | 13.282 | 11.562 | 14.294 | 27.033 | — |
| Synthetic cold | kujo-source | all | 1 | 9.754 | 8.705 | 9.701 | 7.979 | 12.429 | 20.749 | 10.699 |
| Synthetic cold | kujo-source | extension | 1 | 10.432 | 8.866 | 10.346 | 8.978 | 11.196 | 21.691 | 10.817 |
| Synthetic cold | kujo-source | regex | 1 | 9.988 | 8.363 | 9.817 | 8.042 | 11.774 | 21.910 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.020 | 9.737 | 12.310 | 9.433 | 12.468 | 22.460 | 11.853 |
| Synthetic cold | kujo-source | sorted | 1 | 15.495 | 15.691 | 15.511 | 15.464 | 17.838 | 26.816 | 15.000 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.931 | 9.514 | 11.378 | 9.791 | 11.696 | 21.648 | 11.232 |
| Synthetic cold | kujo-source | first | 1 | 7.277 | 6.164 | 7.075 | 5.682 | 9.276 | 17.268 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.756 | 4.878 | 5.449 | 4.690 | 8.032 | 32.220 | — |
| Synthetic cold | kujo-source | default | 8 | 12.047 | 10.860 | 61.816 | 12.552 | 12.935 | 28.132 | — |
| Synthetic cold | kujo-source | all | 8 | 9.314 | 7.912 | 9.061 | 7.494 | 10.722 | 19.587 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.711 | 8.107 | 9.334 | 7.901 | 10.488 | 23.145 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.639 | 7.605 | 8.724 | 7.739 | 10.559 | 22.709 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.553 | 8.993 | 12.729 | 8.407 | 11.472 | 22.634 | — |
| Synthetic cold | kujo-source | sorted | 8 | 16.162 | 16.014 | 15.900 | 15.738 | 16.201 | 27.566 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.573 | 9.617 | 12.484 | 9.139 | 10.732 | 21.039 | — |
| Synthetic cold | kujo-source | first | 8 | 7.346 | 6.519 | 13.802 | 5.903 | 9.256 | 18.533 | — |
| Synthetic cold | kujo-source | startup | 8 | 5.672 | 4.861 | 5.178 | 4.884 | 8.079 | 14.558 | — |
| Synthetic cold | generated-30000 | default | 1 | 52.230 | 48.377 | 50.547 | 59.739 | 103.648 | 140.859 | — |
| Synthetic cold | generated-30000 | all | 1 | 108.416 | 107.203 | 108.163 | 110.123 | 132.789 | 130.645 | 111.702 |
| Synthetic cold | generated-30000 | extension | 1 | 113.640 | 115.861 | 129.148 | 104.910 | 115.296 | 137.030 | 128.435 |
| Synthetic cold | generated-30000 | regex | 1 | 112.372 | 110.268 | 110.863 | 120.601 | 116.185 | 147.436 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 290.376 | 285.353 | 295.299 | 309.410 | 287.342 | 390.220 | 405.703 |
| Synthetic cold | generated-30000 | sorted | 1 | 120.458 | 113.662 | 122.882 | 117.760 | 122.521 | 142.570 | 127.958 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 110.144 | 99.842 | 102.875 | 105.120 | 109.671 | 128.380 | 115.604 |
| Synthetic cold | generated-30000 | first | 1 | 7.120 | 5.896 | 7.483 | 5.642 | 9.879 | 19.592 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.250 | 4.800 | 5.697 | 4.681 | 8.596 | 15.154 | — |
| Synthetic cold | generated-30000 | default | 8 | 24.896 | 23.951 | 31.850 | 22.655 | 25.521 | 40.763 | — |
| Synthetic cold | generated-30000 | all | 8 | 26.393 | 25.460 | 25.153 | 26.249 | 27.451 | 44.277 | — |
| Synthetic cold | generated-30000 | extension | 8 | 27.612 | 25.606 | 28.143 | 24.887 | 27.149 | 42.277 | — |
| Synthetic cold | generated-30000 | regex | 8 | 25.912 | 25.794 | 25.319 | 23.398 | 28.569 | 44.112 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 75.026 | 73.319 | 74.438 | 73.277 | 81.983 | 108.893 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 40.154 | 37.608 | 40.887 | 39.437 | 43.154 | 59.261 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 26.128 | 26.003 | 26.649 | 25.166 | 30.410 | 39.203 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.127 | 5.861 | 6.994 | 5.503 | 9.079 | 19.464 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.693 | 4.731 | 4.998 | 5.190 | 8.142 | 14.682 | — |
| Million entries warm | generated-1000000 | default | 1 | 87.261 | 87.258 | 87.122 | 87.032 | 98.030 | 201.953 | — |
| Million entries warm | generated-1000000 | all | 1 | 577.050 | 549.591 | 572.617 | 547.885 | 616.307 | 895.534 | 776.206 |
| Million entries warm | generated-1000000 | extension | 1 | 388.472 | 386.131 | 387.562 | 389.257 | 412.735 | 700.641 | 763.993 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 372.667 | 372.274 | 373.065 | 372.462 | 422.412 | 589.574 | 672.363 |
| Million entries warm | generated-1000000 | default | 8 | 32.629 | 32.800 | 32.270 | 32.448 | 37.487 | 81.236 | — |
| Million entries warm | generated-1000000 | all | 8 | 317.184 | 317.259 | 317.855 | 314.010 | 337.510 | 428.676 | — |
| Million entries warm | generated-1000000 | extension | 8 | 134.483 | 135.233 | 134.343 | 133.945 | 147.585 | 238.662 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 128.209 | 128.031 | 128.332 | 129.779 | 150.749 | 210.294 | — |
| Production warm | linux-6.12 | default | 1 | 66.763 | 66.897 | 66.579 | 66.509 | 71.306 | 123.935 | — |
| Production warm | linux-6.12 | all | 1 | 61.930 | 62.024 | 62.146 | 62.047 | 67.463 | 108.442 | 113.473 |
| Production warm | linux-6.12 | extension | 1 | 59.828 | 59.723 | 59.923 | 59.963 | 63.461 | 93.387 | 128.526 |
| Production warm | linux-6.12 | regex | 1 | 58.066 | 57.915 | 57.997 | 58.093 | 65.406 | 92.059 | — |
| Production warm | linux-6.12 | metadata | 1 | 189.874 | 189.265 | 189.542 | 190.571 | 206.817 | 410.188 | 258.135 |
| Production warm | linux-6.12 | sorted | 1 | 81.185 | 80.618 | 89.843 | 88.998 | 86.910 | 142.564 | 139.059 |
| Production warm | linux-6.12 | traversal-only | 1 | 60.525 | 60.979 | 59.654 | 60.785 | 66.419 | 93.518 | 122.385 |
| Production warm | linux-6.12 | first | 1 | 0.811 | 0.819 | 0.842 | 0.815 | 0.944 | 2.087 | — |
| Production warm | linux-6.12 | startup | 1 | 0.936 | 0.991 | 0.833 | 0.790 | 0.957 | 1.605 | — |
| Production warm | linux-6.12 | default | 8 | 23.886 | 24.060 | 24.159 | 23.957 | 27.326 | 45.613 | — |
| Production warm | linux-6.12 | all | 8 | 22.506 | 22.429 | 22.561 | 22.688 | 25.939 | 40.462 | — |
| Production warm | linux-6.12 | extension | 8 | 20.941 | 20.826 | 20.813 | 20.908 | 23.571 | 36.772 | — |
| Production warm | linux-6.12 | regex | 8 | 20.816 | 20.690 | 20.860 | 20.788 | 24.682 | 37.409 | — |
| Production warm | linux-6.12 | metadata | 8 | 59.852 | 59.736 | 59.371 | 59.268 | 70.693 | 133.427 | — |
| Production warm | linux-6.12 | sorted | 8 | 44.288 | 43.692 | 43.613 | 45.991 | 48.487 | 58.404 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 20.584 | 20.752 | 20.914 | 20.543 | 24.263 | 34.843 | — |
| Production warm | linux-6.12 | first | 8 | 0.814 | 0.794 | 0.838 | 0.809 | 0.922 | 3.224 | — |
| Production warm | linux-6.12 | startup | 8 | 0.746 | 0.718 | 0.776 | 0.749 | 0.842 | 1.414 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 56.453 | 56.669 | 56.429 | 56.811 | 52.802 | 82.127 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 40.750 | 40.812 | 40.907 | 40.887 | 43.166 | 65.778 | 82.649 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 39.621 | 39.505 | 39.339 | 39.403 | 41.138 | 57.347 | 88.638 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 39.402 | 39.193 | 39.324 | 39.334 | 42.469 | 58.520 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 79.952 | 80.262 | 80.102 | 80.296 | 86.148 | 167.574 | 126.686 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 48.363 | 48.329 | 48.306 | 48.342 | 50.444 | 71.356 | 88.338 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 39.770 | 39.612 | 39.780 | 39.599 | 42.314 | 56.959 | 86.377 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.872 | 0.831 | 0.884 | 0.817 | 0.967 | 2.170 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.760 | 0.760 | 0.788 | 0.754 | 0.880 | 1.496 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 20.377 | 20.482 | 20.746 | 20.780 | 21.182 | 33.460 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 15.114 | 14.971 | 14.904 | 14.660 | 16.716 | 24.909 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 14.130 | 13.927 | 14.060 | 14.180 | 15.362 | 23.025 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 14.603 | 14.007 | 14.010 | 13.752 | 16.314 | 24.074 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 26.684 | 26.646 | 26.908 | 27.046 | 31.086 | 55.471 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 23.160 | 23.718 | 23.686 | 23.752 | 25.620 | 31.857 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 14.144 | 14.054 | 14.036 | 14.157 | 16.031 | 22.468 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.826 | 0.814 | 0.835 | 0.794 | 0.912 | 3.321 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.771 | 0.749 | 0.758 | 0.751 | 0.842 | 1.412 | — |
| Production cold | linux-6.12 | default | 1 | 1210.500 | 971.301 | 992.845 | 951.881 | 1049.513 | 1089.447 | — |
| Production cold | linux-6.12 | all | 1 | 910.822 | 928.369 | 899.138 | 921.354 | 974.122 | 1071.153 | 1242.556 |
| Production cold | linux-6.12 | extension | 1 | 914.626 | 901.004 | 890.500 | 941.842 | 892.087 | 979.991 | 977.193 |
| Production cold | linux-6.12 | regex | 1 | 923.886 | 923.040 | 920.532 | 913.274 | 944.203 | 970.422 | — |
| Production cold | linux-6.12 | metadata | 1 | 1565.407 | 1460.798 | 1499.153 | 1523.568 | 1436.467 | 1790.376 | 1614.641 |
| Production cold | linux-6.12 | sorted | 1 | 984.772 | 1000.620 | 1088.005 | 1236.984 | 1110.460 | 1124.793 | 1271.104 |
| Production cold | linux-6.12 | traversal-only | 1 | 1201.305 | 1271.619 | 966.625 | 982.554 | 962.897 | 1105.898 | 1085.387 |
| Production cold | linux-6.12 | first | 1 | 7.577 | 5.971 | 7.270 | 5.784 | 9.347 | 18.950 | — |
| Production cold | linux-6.12 | startup | 1 | 5.730 | 4.722 | 5.070 | 4.759 | 8.276 | 14.540 | — |
| Production cold | linux-6.12 | default | 8 | 243.253 | 168.385 | 252.191 | 260.241 | 273.952 | 302.003 | — |
| Production cold | linux-6.12 | all | 8 | 278.448 | 145.606 | 252.806 | 256.068 | 260.402 | 277.738 | — |
| Production cold | linux-6.12 | extension | 8 | 256.527 | 252.253 | 271.734 | 267.759 | 275.651 | 277.064 | — |
| Production cold | linux-6.12 | regex | 8 | 236.722 | 282.815 | 288.687 | 259.638 | 259.724 | 271.152 | — |
| Production cold | linux-6.12 | metadata | 8 | 243.518 | 268.040 | 284.613 | 264.441 | 280.233 | 339.673 | — |
| Production cold | linux-6.12 | sorted | 8 | 257.973 | 268.764 | 264.741 | 209.683 | 290.196 | 300.521 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 265.970 | 271.918 | 268.803 | 228.930 | 250.218 | 260.700 | — |
| Production cold | linux-6.12 | first | 8 | 7.285 | 6.192 | 7.287 | 5.713 | 9.393 | 18.629 | — |
| Production cold | linux-6.12 | startup | 8 | 5.725 | 4.764 | 5.135 | 4.709 | 8.038 | 14.373 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 846.391 | 850.156 | 923.246 | 839.725 | 930.126 | 886.929 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 898.717 | 905.272 | 781.603 | 822.967 | 857.692 | 899.588 | 854.936 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 860.511 | 782.185 | 827.581 | 773.599 | 989.199 | 1013.853 | 895.516 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 832.556 | 800.850 | 926.434 | 953.226 | 865.415 | 824.646 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1036.826 | 997.447 | 988.946 | 1050.799 | 968.455 | 1088.742 | 1000.810 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 840.244 | 869.773 | 992.456 | 1226.551 | 889.307 | 982.050 | 982.031 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 936.998 | 891.173 | 809.363 | 855.358 | 845.228 | 1171.750 | 1003.070 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.706 | 6.618 | 7.770 | 6.229 | 9.852 | 18.556 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.023 | 5.097 | 5.690 | 7.100 | 8.467 | 15.164 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 250.644 | 225.631 | 233.091 | 192.468 | 180.050 | 193.519 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 222.307 | 218.059 | 190.039 | 166.896 | 228.811 | 223.729 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 198.080 | 187.771 | 229.927 | 185.537 | 233.240 | 176.262 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 186.829 | 230.390 | 131.903 | 218.695 | 156.912 | 212.838 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 141.141 | 143.977 | 157.891 | 281.345 | 175.712 | 223.468 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 149.086 | 226.278 | 240.223 | 235.621 | 233.325 | 257.265 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 200.454 | 170.050 | 219.008 | 218.095 | 220.002 | 222.897 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.652 | 6.501 | 7.521 | 6.005 | 9.301 | 20.306 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.755 | 5.143 | 5.411 | 4.954 | 8.242 | 14.860 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 27.560 | 27.593 | 27.639 | 27.360 | 31.042 | 47.225 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 26.952 | 26.717 | 27.192 | 27.126 | 30.183 | 45.591 | 59.919 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 27.045 | 27.199 | 27.397 | 27.035 | 30.320 | 47.375 | 63.333 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 27.075 | 26.987 | 27.296 | 26.954 | 30.455 | 40.344 | 62.229 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.622 | 10.896 | 10.634 | 10.776 | 16.284 | 19.842 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 10.756 | 10.785 | 10.612 | 10.557 | 15.711 | 19.129 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 10.627 | 10.889 | 10.686 | 10.534 | 15.695 | 19.953 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 10.235 | 10.364 | 10.369 | 10.029 | 15.552 | 18.397 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 942.332 | 675.094 | 684.854 | 660.853 | 744.684 | 757.559 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 604.671 | 687.258 | 818.616 | 803.602 | 684.019 | 774.757 | 773.744 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 703.640 | 800.093 | 736.780 | 822.149 | 847.308 | 1102.428 | 792.368 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 613.919 | 610.285 | 776.527 | 664.082 | 721.087 | 697.400 | 982.034 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 138.165 | 154.501 | 151.392 | 176.026 | 154.939 | 185.355 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 141.829 | 176.804 | 151.010 | 156.167 | 148.921 | 170.184 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 152.126 | 168.951 | 152.617 | 165.937 | 154.835 | 180.885 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 155.538 | 164.243 | 149.316 | 176.577 | 162.367 | 175.751 | — |
