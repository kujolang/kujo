| Matrix | kujo vs Blood | fd vs Blood | Baseline kujo vs Blood | Baseline fd vs Blood | kujo vs paired | fd vs paired |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm | 2/36 | 30/36 | 2/36 | 28/36 | 10/36 | 17/36 |
| Synthetic, cold | 0/36 | 6/36 | 0/36 | 5/36 | 8/36 | 27/36 |
| Million entries, warm | 8/8 | 8/8 | 8/8 | 8/8 | 3/8 | 3/8 |
| Linux / Kubernetes, warm | 15/36 | 29/36 | 17/36 | 29/36 | 20/36 | 16/36 |
| Linux / Kubernetes, cold | 13/36 | 23/36 | 9/36 | 19/36 | 15/36 | 24/36 |

| Corpus | Workload | Workers | kujo (ms) | Kujo fd (ms) | Baseline kujo (ms) | Baseline fd (ms) | Blood (ms) | Upstream fd (ms) | find (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm / kujo-source | default | 1 | 2.298 | 1.272 | 2.268 | 1.262 | 1.203 | 3.605 | — |
| Synthetic, warm / kujo-source | all | 1 | 2.017 | 1.001 | 1.971 | 1.000 | 1.016 | 2.156 | 1.149 |
| Synthetic, warm / kujo-source | extension | 1 | 1.965 | 1.000 | 1.944 | 0.988 | 1.036 | 2.396 | 1.191 |
| Synthetic, warm / kujo-source | regex | 1 | 1.965 | 0.960 | 1.925 | 0.985 | 1.027 | 2.191 | — |
| Synthetic, warm / kujo-source | metadata | 1 | 2.121 | 1.140 | 2.104 | 1.161 | 1.193 | 2.789 | 1.319 |
| Synthetic, warm / kujo-source | sorted | 1 | 3.340 | 2.318 | 3.295 | 2.318 | 2.317 | 3.478 | 2.331 |
| Synthetic, warm / kujo-source | traversal-only | 1 | 1.875 | 0.933 | 1.891 | 0.939 | 1.040 | 1.989 | 1.084 |
| Synthetic, warm / kujo-source | first | 1 | 1.731 | 0.802 | 1.710 | 0.810 | 0.815 | 1.677 | — |
| Synthetic, warm / kujo-source | startup | 1 | 1.603 | 0.760 | 1.590 | 0.759 | 0.790 | 1.304 | — |
| Synthetic, warm / kujo-source | default | 8 | 2.643 | 1.592 | 2.516 | 1.523 | 1.488 | 5.042 | — |
| Synthetic, warm / kujo-source | all | 8 | 2.281 | 1.299 | 2.235 | 1.309 | 1.331 | 3.594 | — |
| Synthetic, warm / kujo-source | extension | 8 | 2.292 | 1.372 | 2.186 | 1.260 | 1.263 | 3.787 | — |
| Synthetic, warm / kujo-source | regex | 8 | 2.335 | 1.328 | 2.227 | 1.296 | 1.379 | 3.627 | — |
| Synthetic, warm / kujo-source | metadata | 8 | 2.474 | 1.366 | 2.365 | 1.324 | 1.470 | 4.991 | — |
| Synthetic, warm / kujo-source | sorted | 8 | 3.710 | 2.667 | 3.643 | 2.645 | 2.627 | 5.029 | — |
| Synthetic, warm / kujo-source | traversal-only | 8 | 2.311 | 1.344 | 2.257 | 1.324 | 1.340 | 3.463 | — |
| Synthetic, warm / kujo-source | first | 8 | 1.740 | 0.801 | 1.741 | 0.845 | 0.838 | 3.005 | — |
| Synthetic, warm / kujo-source | startup | 8 | 3.057 | 1.499 | 3.099 | 1.609 | 1.500 | 2.493 | — |
| Synthetic, warm / generated-30000 | default | 1 | 5.004 | 3.823 | 4.875 | 3.826 | 3.913 | 8.947 | — |
| Synthetic, warm / generated-30000 | all | 1 | 13.697 | 12.881 | 14.059 | 12.925 | 13.639 | 22.294 | 17.494 |
| Synthetic, warm / generated-30000 | extension | 1 | 13.448 | 12.399 | 13.205 | 12.251 | 12.589 | 20.891 | 20.879 |
| Synthetic, warm / generated-30000 | regex | 1 | 13.647 | 12.387 | 13.374 | 12.327 | 13.321 | 21.002 | — |
| Synthetic, warm / generated-30000 | metadata | 1 | 42.667 | 41.455 | 44.021 | 42.203 | 45.414 | 102.334 | 47.854 |
| Synthetic, warm / generated-30000 | sorted | 1 | 19.672 | 18.545 | 20.530 | 18.660 | 19.202 | 26.828 | 22.502 |
| Synthetic, warm / generated-30000 | traversal-only | 1 | 12.541 | 11.628 | 12.787 | 11.716 | 12.443 | 18.374 | 18.142 |
| Synthetic, warm / generated-30000 | first | 1 | 1.850 | 0.823 | 1.789 | 0.837 | 0.834 | 1.906 | — |
| Synthetic, warm / generated-30000 | startup | 1 | 1.662 | 0.768 | 1.646 | 0.763 | 0.770 | 1.295 | — |
| Synthetic, warm / generated-30000 | default | 8 | 3.537 | 2.390 | 3.472 | 2.377 | 2.520 | 6.576 | — |
| Synthetic, warm / generated-30000 | all | 8 | 6.699 | 5.798 | 6.481 | 5.301 | 5.973 | 12.433 | — |
| Synthetic, warm / generated-30000 | extension | 8 | 6.206 | 5.037 | 5.969 | 5.167 | 5.311 | 10.720 | — |
| Synthetic, warm / generated-30000 | regex | 8 | 6.309 | 5.081 | 6.043 | 5.037 | 5.699 | 11.361 | — |
| Synthetic, warm / generated-30000 | metadata | 8 | 15.126 | 13.851 | 15.408 | 13.829 | 15.695 | 33.036 | — |
| Synthetic, warm / generated-30000 | sorted | 8 | 13.698 | 12.322 | 13.727 | 12.089 | 13.000 | 17.744 | — |
| Synthetic, warm / generated-30000 | traversal-only | 8 | 5.919 | 4.772 | 5.774 | 4.684 | 5.385 | 8.890 | — |
| Synthetic, warm / generated-30000 | first | 8 | 1.843 | 0.807 | 1.733 | 0.815 | 0.829 | 2.360 | — |
| Synthetic, warm / generated-30000 | startup | 8 | 1.621 | 0.755 | 1.635 | 0.772 | 0.763 | 1.307 | — |
| Synthetic, cold / kujo-source | default | 1 | 26.597 | 14.477 | 25.196 | 14.524 | 12.837 | 22.425 | — |
| Synthetic, cold / kujo-source | all | 1 | 21.209 | 10.865 | 20.892 | 11.053 | 9.919 | 16.268 | 8.783 |
| Synthetic, cold / kujo-source | extension | 1 | 22.135 | 10.974 | 21.052 | 11.626 | 10.016 | 17.857 | 8.907 |
| Synthetic, cold / kujo-source | regex | 1 | 22.676 | 12.023 | 22.816 | 12.197 | 9.982 | 18.442 | — |
| Synthetic, cold / kujo-source | metadata | 1 | 25.631 | 12.756 | 24.151 | 13.016 | 12.192 | 20.500 | 9.589 |
| Synthetic, cold / kujo-source | sorted | 1 | 26.929 | 15.849 | 26.178 | 16.213 | 14.880 | 21.373 | 12.354 |
| Synthetic, cold / kujo-source | traversal-only | 1 | 22.905 | 11.739 | 25.089 | 12.398 | 10.236 | 17.013 | 8.953 |
| Synthetic, cold / kujo-source | first | 1 | 20.319 | 8.683 | 19.133 | 9.110 | 7.687 | 14.275 | — |
| Synthetic, cold / kujo-source | startup | 1 | 13.402 | 6.167 | 12.718 | 6.917 | 6.826 | 11.305 | — |
| Synthetic, cold / kujo-source | default | 8 | 26.222 | 12.887 | 25.458 | 13.586 | 11.493 | 22.536 | — |
| Synthetic, cold / kujo-source | all | 8 | 20.800 | 9.879 | 20.387 | 10.318 | 8.854 | 18.770 | — |
| Synthetic, cold / kujo-source | extension | 8 | 22.709 | 10.384 | 20.775 | 11.019 | 9.032 | 18.130 | — |
| Synthetic, cold / kujo-source | regex | 8 | 24.665 | 11.907 | 23.470 | 11.344 | 9.118 | 18.936 | — |
| Synthetic, cold / kujo-source | metadata | 8 | 23.888 | 10.868 | 21.052 | 12.537 | 9.248 | 18.202 | — |
| Synthetic, cold / kujo-source | sorted | 8 | 27.491 | 15.633 | 26.481 | 15.792 | 13.910 | 22.572 | — |
| Synthetic, cold / kujo-source | traversal-only | 8 | 22.973 | 10.556 | 21.766 | 11.159 | 8.912 | 19.254 | — |
| Synthetic, cold / kujo-source | first | 8 | 20.060 | 9.084 | 20.248 | 9.202 | 7.610 | 15.221 | — |
| Synthetic, cold / kujo-source | startup | 8 | 13.978 | 6.308 | 12.931 | 7.001 | 6.775 | 12.452 | — |
| Synthetic, cold / generated-30000 | default | 1 | 64.403 | 49.979 | 60.667 | 49.993 | 47.806 | 60.171 | — |
| Synthetic, cold / generated-30000 | all | 1 | 121.850 | 109.106 | 123.510 | 106.851 | 107.135 | 122.506 | 114.872 |
| Synthetic, cold / generated-30000 | extension | 1 | 117.787 | 106.242 | 118.237 | 107.442 | 104.951 | 119.674 | 112.014 |
| Synthetic, cold / generated-30000 | regex | 1 | 123.571 | 111.936 | 122.340 | 111.277 | 108.272 | 125.934 | — |
| Synthetic, cold / generated-30000 | metadata | 1 | 294.478 | 287.591 | 296.641 | 292.956 | 281.679 | 362.924 | 287.098 |
| Synthetic, cold / generated-30000 | sorted | 1 | 129.637 | 118.158 | 130.885 | 118.891 | 118.501 | 133.135 | 120.416 |
| Synthetic, cold / generated-30000 | traversal-only | 1 | 123.643 | 108.078 | 120.793 | 110.435 | 109.530 | 119.437 | 115.640 |
| Synthetic, cold / generated-30000 | first | 1 | 21.174 | 8.978 | 20.605 | 9.247 | 7.824 | 16.174 | — |
| Synthetic, cold / generated-30000 | startup | 1 | 14.323 | 6.863 | 13.405 | 7.000 | 6.861 | 12.380 | — |
| Synthetic, cold / generated-30000 | default | 8 | 38.568 | 28.606 | 37.511 | 23.427 | 23.205 | 37.511 | — |
| Synthetic, cold / generated-30000 | all | 8 | 41.335 | 27.221 | 39.350 | 27.035 | 25.251 | 36.224 | — |
| Synthetic, cold / generated-30000 | extension | 8 | 39.683 | 27.473 | 38.533 | 28.508 | 24.744 | 39.153 | — |
| Synthetic, cold / generated-30000 | regex | 8 | 40.387 | 27.693 | 42.440 | 27.302 | 28.080 | 35.910 | — |
| Synthetic, cold / generated-30000 | metadata | 8 | 84.959 | 74.934 | 83.621 | 74.442 | 74.494 | 102.301 | — |
| Synthetic, cold / generated-30000 | sorted | 8 | 49.948 | 36.467 | 49.283 | 36.469 | 36.200 | 49.807 | — |
| Synthetic, cold / generated-30000 | traversal-only | 8 | 40.490 | 28.123 | 40.073 | 27.856 | 28.056 | 36.292 | — |
| Synthetic, cold / generated-30000 | first | 8 | 20.147 | 9.758 | 20.023 | 9.272 | 8.174 | 17.231 | — |
| Synthetic, cold / generated-30000 | startup | 8 | 14.848 | 6.403 | 14.188 | 7.414 | 7.988 | 13.326 | — |
| Million entries, warm / generated-1000000 | default | 1 | 87.461 | 84.749 | 86.921 | 85.265 | 92.304 | 197.487 | — |
| Million entries, warm / generated-1000000 | all | 1 | 568.277 | 572.551 | 596.679 | 579.792 | 599.789 | 789.562 | 663.072 |
| Million entries, warm / generated-1000000 | extension | 1 | 398.521 | 394.023 | 384.654 | 392.533 | 406.358 | 659.375 | 681.022 |
| Million entries, warm / generated-1000000 | traversal-only | 1 | 385.450 | 380.068 | 380.866 | 375.203 | 406.402 | 576.555 | 591.078 |
| Million entries, warm / generated-1000000 | default | 8 | 31.998 | 31.205 | 31.746 | 30.872 | 33.949 | 75.578 | — |
| Million entries, warm / generated-1000000 | all | 8 | 316.609 | 309.374 | 309.981 | 309.943 | 323.996 | 399.736 | — |
| Million entries, warm / generated-1000000 | extension | 8 | 129.784 | 126.831 | 130.099 | 125.550 | 134.596 | 211.049 | — |
| Million entries, warm / generated-1000000 | traversal-only | 8 | 122.334 | 122.741 | 122.637 | 122.474 | 135.791 | 185.710 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 1 | 69.305 | 69.556 | 66.540 | 65.017 | 67.304 | 110.505 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 1 | 61.085 | 59.335 | 61.173 | 60.952 | 62.365 | 95.896 | 95.236 |
| Linux / Kubernetes, warm / linux-6.12 | extension | 1 | 59.495 | 58.378 | 61.106 | 58.008 | 59.992 | 83.463 | 106.874 |
| Linux / Kubernetes, warm / linux-6.12 | regex | 1 | 58.384 | 57.395 | 58.562 | 57.360 | 61.746 | 84.185 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 1 | 170.760 | 169.277 | 173.348 | 169.798 | 180.882 | 366.332 | 210.992 |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 1 | 80.725 | 79.431 | 79.703 | 79.216 | 80.157 | 120.196 | 116.950 |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 1 | 57.242 | 56.175 | 57.292 | 55.665 | 57.820 | 77.603 | 98.003 |
| Linux / Kubernetes, warm / linux-6.12 | first | 1 | 1.795 | 0.814 | 1.744 | 0.810 | 0.824 | 1.795 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 1 | 1.563 | 0.734 | 1.587 | 0.758 | 0.746 | 1.258 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 8 | 23.305 | 21.516 | 23.472 | 21.861 | 23.747 | 38.747 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 8 | 27.909 | 24.109 | 30.042 | 21.474 | 28.986 | 40.180 | — |
| Linux / Kubernetes, warm / linux-6.12 | extension | 8 | 21.987 | 19.140 | 19.931 | 19.582 | 28.472 | 32.145 | — |
| Linux / Kubernetes, warm / linux-6.12 | regex | 8 | 18.823 | 17.791 | 18.740 | 17.549 | 20.046 | 30.024 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 8 | 57.743 | 55.122 | 54.717 | 54.277 | 59.424 | 118.164 | — |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 8 | 37.201 | 37.341 | 40.326 | 39.587 | 41.648 | 48.961 | — |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 8 | 19.488 | 18.209 | 19.531 | 18.547 | 20.609 | 29.629 | — |
| Linux / Kubernetes, warm / linux-6.12 | first | 8 | 1.836 | 0.823 | 1.793 | 0.830 | 0.830 | 3.051 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 8 | 1.648 | 0.746 | 1.660 | 0.751 | 0.739 | 1.304 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 1 | 46.579 | 46.116 | 47.143 | 45.874 | 42.343 | 67.549 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 1 | 38.459 | 36.385 | 37.475 | 36.233 | 37.187 | 56.222 | 63.112 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 1 | 38.487 | 37.289 | 37.989 | 35.267 | 36.400 | 49.731 | 69.965 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 1 | 37.589 | 35.435 | 36.089 | 34.958 | 35.662 | 49.030 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 1 | 71.425 | 68.383 | 69.242 | 69.022 | 71.257 | 144.282 | 96.108 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 1 | 43.862 | 42.398 | 42.535 | 41.699 | 42.941 | 62.412 | 68.731 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 1 | 34.770 | 33.987 | 34.982 | 33.695 | 34.599 | 47.288 | 65.469 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 1 | 1.667 | 0.778 | 1.673 | 0.807 | 0.783 | 1.697 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 1 | 1.579 | 0.738 | 1.549 | 0.751 | 0.747 | 1.282 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 8 | 17.663 | 16.585 | 17.783 | 16.641 | 16.057 | 26.331 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 8 | 13.840 | 12.666 | 13.299 | 12.033 | 13.504 | 20.971 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 8 | 12.272 | 11.284 | 12.378 | 11.228 | 11.873 | 18.220 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 8 | 12.343 | 11.315 | 12.465 | 11.398 | 12.569 | 18.965 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 8 | 24.202 | 22.567 | 23.383 | 21.877 | 24.735 | 47.246 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 8 | 19.776 | 19.157 | 21.645 | 20.707 | 21.171 | 26.688 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 8 | 12.322 | 11.314 | 12.349 | 11.196 | 12.065 | 17.685 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 8 | 1.853 | 0.849 | 1.851 | 0.833 | 0.834 | 2.971 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 8 | 1.602 | 0.759 | 1.643 | 0.770 | 0.755 | 1.289 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 1 | 916.257 | 927.232 | 952.415 | 932.758 | 938.106 | 1032.939 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 1 | 926.784 | 937.312 | 945.458 | 932.908 | 944.571 | 983.897 | 969.680 |
| Linux / Kubernetes, cold / linux-6.12 | extension | 1 | 949.713 | 928.141 | 921.120 | 920.382 | 960.612 | 963.093 | 977.403 |
| Linux / Kubernetes, cold / linux-6.12 | regex | 1 | 971.411 | 931.774 | 956.713 | 953.729 | 945.000 | 969.200 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 1 | 1413.608 | 1418.839 | 1404.831 | 1407.224 | 1408.243 | 1683.746 | 1452.024 |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 1 | 956.512 | 955.164 | 966.106 | 973.841 | 961.866 | 1042.106 | 1006.482 |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 1 | 921.799 | 917.971 | 936.209 | 931.524 | 924.951 | 947.754 | 954.711 |
| Linux / Kubernetes, cold / linux-6.12 | first | 1 | 20.637 | 9.520 | 19.958 | 9.496 | 8.385 | 15.927 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 1 | 14.139 | 6.961 | 13.944 | 7.214 | 7.243 | 12.166 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 8 | 265.168 | 267.857 | 280.958 | 266.871 | 264.233 | 291.506 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 8 | 266.037 | 258.042 | 276.457 | 272.926 | 278.440 | 276.715 | — |
| Linux / Kubernetes, cold / linux-6.12 | extension | 8 | 273.187 | 283.078 | 277.044 | 260.636 | 278.419 | 277.982 | — |
| Linux / Kubernetes, cold / linux-6.12 | regex | 8 | 279.725 | 273.562 | 283.770 | 279.752 | 269.706 | 265.378 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 8 | 243.521 | 232.659 | 242.116 | 232.256 | 239.473 | 302.678 | — |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 8 | 280.303 | 270.318 | 279.953 | 278.672 | 281.725 | 294.564 | — |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 8 | 281.569 | 265.563 | 282.444 | 280.287 | 275.596 | 282.004 | — |
| Linux / Kubernetes, cold / linux-6.12 | first | 8 | 20.432 | 9.298 | 19.655 | 9.614 | 8.253 | 16.737 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 8 | 13.834 | 6.471 | 13.394 | 7.023 | 7.258 | 11.912 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 1 | 809.286 | 777.368 | 787.067 | 814.977 | 782.735 | 813.556 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 1 | 813.648 | 792.949 | 794.594 | 771.145 | 774.588 | 839.231 | 811.288 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 1 | 810.387 | 800.072 | 808.385 | 809.702 | 825.833 | 836.357 | 822.972 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 1 | 854.720 | 850.696 | 820.779 | 834.406 | 812.194 | 869.213 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 1 | 954.714 | 936.949 | 939.980 | 942.366 | 978.675 | 1075.259 | 973.266 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 1 | 846.060 | 845.663 | 818.924 | 828.113 | 808.791 | 862.097 | 843.101 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 1 | 801.242 | 770.679 | 777.302 | 796.100 | 769.439 | 788.787 | 809.506 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 1 | 20.631 | 9.808 | 21.294 | 9.943 | 8.546 | 16.161 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 1 | 14.482 | 6.742 | 13.806 | 7.487 | 7.822 | 12.927 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 8 | 236.901 | 235.578 | 241.772 | 236.926 | 237.859 | 253.967 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 8 | 233.949 | 231.899 | 231.482 | 235.504 | 242.957 | 235.795 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 8 | 237.474 | 228.816 | 239.931 | 237.245 | 235.004 | 239.067 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 8 | 240.106 | 233.427 | 234.224 | 230.478 | 237.160 | 245.767 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 8 | 162.892 | 138.145 | 169.792 | 173.160 | 153.737 | 171.191 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 8 | 233.322 | 241.273 | 242.738 | 234.279 | 236.333 | 241.299 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 8 | 234.817 | 229.943 | 237.949 | 233.018 | 232.455 | 234.176 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 8 | 22.430 | 9.969 | 20.362 | 10.630 | 9.040 | 16.734 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 8 | 15.685 | 6.962 | 14.050 | 7.595 | 7.732 | 13.234 | — |
