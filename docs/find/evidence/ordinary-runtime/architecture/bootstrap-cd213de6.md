| Matrix | kujo vs Blood | fd vs Blood | Baseline kujo vs Blood | Baseline fd vs Blood | kujo vs paired | fd vs paired |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm | 5/36 | 28/36 | 7/36 | 32/36 | 7/36 | 14/36 |
| Synthetic, cold | 4/36 | 19/36 | 5/36 | 12/36 | 11/36 | 24/36 |
| Million entries, warm | 8/8 | 8/8 | 8/8 | 8/8 | 2/8 | 4/8 |
| Linux / Kubernetes, warm | 26/36 | 30/36 | 26/36 | 31/36 | 19/36 | 16/36 |
| Linux / Kubernetes, cold | 14/36 | 19/36 | 12/36 | 14/36 | 20/36 | 25/36 |

| Corpus | Workload | Workers | kujo (ms) | Kujo fd (ms) | Baseline kujo (ms) | Baseline fd (ms) | Blood (ms) | Upstream fd (ms) | find (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm / kujo-source | default | 1 | 2.594 | 1.408 | 2.509 | 1.416 | 1.313 | 4.245 | — |
| Synthetic, warm / kujo-source | all | 1 | 2.166 | 1.061 | 2.810 | 1.382 | 1.468 | 2.465 | 1.637 |
| Synthetic, warm / kujo-source | extension | 1 | 2.345 | 1.120 | 2.230 | 1.074 | 1.133 | 2.787 | 1.368 |
| Synthetic, warm / kujo-source | regex | 1 | 2.258 | 1.116 | 2.171 | 1.055 | 1.174 | 2.537 | — |
| Synthetic, warm / kujo-source | metadata | 1 | 2.356 | 1.249 | 2.268 | 1.262 | 1.273 | 3.102 | 1.483 |
| Synthetic, warm / kujo-source | sorted | 1 | 3.631 | 2.522 | 3.597 | 2.470 | 2.523 | 3.881 | 2.535 |
| Synthetic, warm / kujo-source | traversal-only | 1 | 2.098 | 1.034 | 2.015 | 1.024 | 1.124 | 2.179 | 1.224 |
| Synthetic, warm / kujo-source | first | 1 | 1.970 | 0.885 | 1.874 | 0.897 | 0.867 | 1.878 | — |
| Synthetic, warm / kujo-source | startup | 1 | 1.832 | 0.841 | 1.729 | 0.827 | 0.819 | 1.404 | — |
| Synthetic, warm / kujo-source | default | 8 | 3.025 | 1.799 | 2.822 | 1.605 | 1.664 | 5.328 | — |
| Synthetic, warm / kujo-source | all | 8 | 2.592 | 1.500 | 2.534 | 1.442 | 1.487 | 4.680 | — |
| Synthetic, warm / kujo-source | extension | 8 | 2.633 | 1.467 | 2.568 | 1.409 | 1.497 | 4.099 | — |
| Synthetic, warm / kujo-source | regex | 8 | 2.658 | 1.437 | 2.545 | 1.417 | 1.505 | 4.032 | — |
| Synthetic, warm / kujo-source | metadata | 8 | 2.694 | 1.637 | 2.855 | 1.457 | 1.653 | 5.399 | — |
| Synthetic, warm / kujo-source | sorted | 8 | 4.046 | 2.947 | 4.005 | 2.939 | 2.925 | 6.231 | — |
| Synthetic, warm / kujo-source | traversal-only | 8 | 2.565 | 1.402 | 2.456 | 1.403 | 1.553 | 3.808 | — |
| Synthetic, warm / kujo-source | first | 8 | 1.921 | 0.900 | 1.901 | 0.875 | 0.882 | 3.418 | — |
| Synthetic, warm / kujo-source | startup | 8 | 1.787 | 0.825 | 1.733 | 0.803 | 0.808 | 1.390 | — |
| Synthetic, warm / generated-30000 | default | 1 | 5.338 | 4.132 | 5.261 | 4.035 | 4.353 | 9.673 | — |
| Synthetic, warm / generated-30000 | all | 1 | 14.866 | 13.586 | 14.471 | 13.324 | 14.661 | 25.099 | 19.988 |
| Synthetic, warm / generated-30000 | extension | 1 | 14.000 | 12.843 | 14.046 | 12.847 | 13.636 | 23.976 | 25.348 |
| Synthetic, warm / generated-30000 | regex | 1 | 13.994 | 12.816 | 14.151 | 12.823 | 14.889 | 26.393 | — |
| Synthetic, warm / generated-30000 | metadata | 1 | 58.781 | 57.930 | 58.778 | 58.000 | 63.003 | 124.090 | 68.125 |
| Synthetic, warm / generated-30000 | sorted | 1 | 29.472 | 21.353 | 22.277 | 21.268 | 22.742 | 34.019 | 26.643 |
| Synthetic, warm / generated-30000 | traversal-only | 1 | 13.596 | 12.304 | 13.468 | 12.325 | 14.019 | 20.950 | 22.166 |
| Synthetic, warm / generated-30000 | first | 1 | 1.960 | 0.876 | 1.880 | 0.870 | 0.885 | 2.029 | — |
| Synthetic, warm / generated-30000 | startup | 1 | 1.798 | 0.817 | 1.760 | 0.833 | 0.833 | 1.375 | — |
| Synthetic, warm / generated-30000 | default | 8 | 3.938 | 2.960 | 4.293 | 2.703 | 2.967 | 7.235 | — |
| Synthetic, warm / generated-30000 | all | 8 | 7.304 | 6.096 | 7.392 | 5.870 | 6.850 | 13.739 | — |
| Synthetic, warm / generated-30000 | extension | 8 | 6.801 | 5.585 | 6.749 | 5.596 | 6.122 | 12.837 | — |
| Synthetic, warm / generated-30000 | regex | 8 | 6.970 | 5.877 | 7.566 | 5.600 | 6.718 | 13.664 | — |
| Synthetic, warm / generated-30000 | metadata | 8 | 19.297 | 17.651 | 19.091 | 17.954 | 21.171 | 41.680 | — |
| Synthetic, warm / generated-30000 | sorted | 8 | 16.046 | 14.708 | 15.926 | 14.218 | 16.115 | 20.844 | — |
| Synthetic, warm / generated-30000 | traversal-only | 8 | 6.531 | 5.268 | 6.521 | 5.270 | 6.144 | 10.768 | — |
| Synthetic, warm / generated-30000 | first | 8 | 1.968 | 0.878 | 1.878 | 0.872 | 0.890 | 4.087 | — |
| Synthetic, warm / generated-30000 | startup | 8 | 1.776 | 0.792 | 1.767 | 0.803 | 0.813 | 1.358 | — |
| Synthetic, cold / kujo-source | default | 1 | 31.526 | 13.797 | 31.201 | 17.190 | 23.017 | 25.321 | — |
| Synthetic, cold / kujo-source | all | 1 | 31.579 | 10.935 | 22.500 | 11.599 | 9.723 | 18.508 | 8.881 |
| Synthetic, cold / kujo-source | extension | 1 | 29.974 | 11.302 | 21.625 | 12.308 | 10.029 | 17.623 | 11.387 |
| Synthetic, cold / kujo-source | regex | 1 | 30.226 | 21.610 | 27.082 | 12.588 | 12.185 | 23.685 | — |
| Synthetic, cold / kujo-source | metadata | 1 | 37.699 | 12.222 | 22.267 | 11.597 | 12.664 | 18.769 | 9.695 |
| Synthetic, cold / kujo-source | sorted | 1 | 34.826 | 29.572 | 26.494 | 19.090 | 17.029 | 37.645 | 15.333 |
| Synthetic, cold / kujo-source | traversal-only | 1 | 27.846 | 15.357 | 25.595 | 21.671 | 14.711 | 48.667 | 11.372 |
| Synthetic, cold / kujo-source | first | 1 | 52.590 | 8.100 | 20.390 | 9.544 | 9.829 | 14.227 | — |
| Synthetic, cold / kujo-source | startup | 1 | 14.609 | 6.506 | 14.128 | 7.198 | 6.982 | 12.275 | — |
| Synthetic, cold / kujo-source | default | 8 | 34.812 | 46.645 | 62.309 | 12.816 | 12.054 | 83.513 | — |
| Synthetic, cold / kujo-source | all | 8 | 20.913 | 9.429 | 20.457 | 9.721 | 8.447 | 15.962 | — |
| Synthetic, cold / kujo-source | extension | 8 | 21.401 | 9.847 | 22.451 | 10.509 | 8.189 | 17.533 | — |
| Synthetic, cold / kujo-source | regex | 8 | 24.129 | 10.810 | 26.105 | 13.132 | 8.961 | 21.236 | — |
| Synthetic, cold / kujo-source | metadata | 8 | 101.033 | 13.478 | 24.206 | 11.252 | 25.672 | 18.052 | — |
| Synthetic, cold / kujo-source | sorted | 8 | 26.223 | 22.314 | 28.434 | 42.965 | 14.831 | 24.660 | — |
| Synthetic, cold / kujo-source | traversal-only | 8 | 29.581 | 9.924 | 25.639 | 10.959 | 21.038 | 18.615 | — |
| Synthetic, cold / kujo-source | first | 8 | 24.355 | 14.584 | 31.820 | 8.641 | 30.189 | 14.430 | — |
| Synthetic, cold / kujo-source | startup | 8 | 32.728 | 7.223 | 13.899 | 21.915 | 6.170 | 11.198 | — |
| Synthetic, cold / generated-30000 | default | 1 | 119.736 | 61.726 | 92.511 | 69.196 | 86.056 | 67.539 | — |
| Synthetic, cold / generated-30000 | all | 1 | 239.465 | 215.025 | 337.841 | 241.764 | 109.185 | 170.529 | 397.955 |
| Synthetic, cold / generated-30000 | extension | 1 | 189.670 | 223.098 | 186.416 | 117.767 | 245.473 | 255.367 | 153.677 |
| Synthetic, cold / generated-30000 | regex | 1 | 189.782 | 271.358 | 177.390 | 239.653 | 159.895 | 396.147 | — |
| Synthetic, cold / generated-30000 | metadata | 1 | 330.601 | 428.592 | 465.010 | 336.532 | 488.508 | 560.842 | 336.376 |
| Synthetic, cold / generated-30000 | sorted | 1 | 337.584 | 192.890 | 175.719 | 254.806 | 215.934 | 158.902 | 190.801 |
| Synthetic, cold / generated-30000 | traversal-only | 1 | 193.163 | 167.931 | 163.764 | 174.941 | 233.329 | 207.786 | 225.965 |
| Synthetic, cold / generated-30000 | first | 1 | 23.986 | 32.007 | 21.133 | 9.533 | 7.169 | 15.257 | — |
| Synthetic, cold / generated-30000 | startup | 1 | 14.003 | 5.906 | 15.175 | 6.530 | 6.128 | 11.976 | — |
| Synthetic, cold / generated-30000 | default | 8 | 64.734 | 31.694 | 53.894 | 35.451 | 35.922 | 44.196 | — |
| Synthetic, cold / generated-30000 | all | 8 | 52.854 | 42.464 | 46.328 | 30.172 | 34.138 | 51.780 | — |
| Synthetic, cold / generated-30000 | extension | 8 | 55.209 | 30.549 | 89.868 | 56.242 | 38.095 | 64.868 | — |
| Synthetic, cold / generated-30000 | regex | 8 | 48.863 | 34.307 | 51.648 | 104.473 | 35.652 | 44.381 | — |
| Synthetic, cold / generated-30000 | metadata | 8 | 107.022 | 256.986 | 98.548 | 90.596 | 79.080 | 121.239 | — |
| Synthetic, cold / generated-30000 | sorted | 8 | 56.978 | 39.928 | 55.158 | 45.612 | 45.065 | 53.774 | — |
| Synthetic, cold / generated-30000 | traversal-only | 8 | 54.381 | 33.973 | 45.349 | 36.481 | 35.130 | 51.774 | — |
| Synthetic, cold / generated-30000 | first | 8 | 20.377 | 8.328 | 20.377 | 10.058 | 7.173 | 14.942 | — |
| Synthetic, cold / generated-30000 | startup | 8 | 13.744 | 6.251 | 15.403 | 6.345 | 6.292 | 12.580 | — |
| Million entries, warm / generated-1000000 | default | 1 | 88.319 | 86.809 | 87.878 | 86.141 | 97.293 | 208.888 | — |
| Million entries, warm / generated-1000000 | all | 1 | 572.746 | 554.171 | 570.430 | 571.686 | 617.430 | 870.659 | 781.605 |
| Million entries, warm / generated-1000000 | extension | 1 | 385.296 | 384.299 | 383.945 | 383.331 | 411.688 | 688.240 | 768.126 |
| Million entries, warm / generated-1000000 | traversal-only | 1 | 371.986 | 368.095 | 368.359 | 367.583 | 421.431 | 587.677 | 671.114 |
| Million entries, warm / generated-1000000 | default | 8 | 32.605 | 31.365 | 32.888 | 31.439 | 37.087 | 82.496 | — |
| Million entries, warm / generated-1000000 | all | 8 | 317.577 | 313.419 | 316.023 | 309.843 | 331.174 | 429.540 | — |
| Million entries, warm / generated-1000000 | extension | 8 | 133.144 | 131.912 | 133.209 | 132.870 | 147.548 | 236.297 | — |
| Million entries, warm / generated-1000000 | traversal-only | 8 | 128.644 | 126.693 | 127.790 | 127.019 | 149.682 | 210.205 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 1 | 70.789 | 68.029 | 75.946 | 72.004 | 77.726 | 128.526 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 1 | 62.147 | 60.760 | 62.163 | 60.447 | 67.245 | 107.411 | 112.883 |
| Linux / Kubernetes, warm / linux-6.12 | extension | 1 | 59.958 | 58.049 | 60.019 | 58.394 | 62.852 | 92.493 | 127.721 |
| Linux / Kubernetes, warm / linux-6.12 | regex | 1 | 59.341 | 57.876 | 59.468 | 58.094 | 66.359 | 94.069 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 1 | 189.823 | 188.981 | 192.905 | 190.073 | 206.865 | 408.949 | 258.863 |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 1 | 83.544 | 83.448 | 96.141 | 87.607 | 108.000 | 149.414 | 137.358 |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 1 | 59.950 | 58.392 | 58.994 | 57.883 | 65.928 | 91.330 | 121.466 |
| Linux / Kubernetes, warm / linux-6.12 | first | 1 | 1.910 | 0.893 | 1.941 | 0.878 | 0.882 | 1.947 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 1 | 1.804 | 0.806 | 1.783 | 0.832 | 0.812 | 1.379 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 8 | 24.521 | 23.286 | 24.407 | 23.041 | 26.380 | 44.608 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 8 | 22.983 | 21.710 | 23.161 | 22.086 | 25.562 | 39.449 | — |
| Linux / Kubernetes, warm / linux-6.12 | extension | 8 | 21.788 | 20.529 | 22.487 | 20.938 | 24.005 | 35.649 | — |
| Linux / Kubernetes, warm / linux-6.12 | regex | 8 | 22.185 | 20.811 | 22.410 | 21.129 | 25.588 | 37.087 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 8 | 61.637 | 60.918 | 61.248 | 60.644 | 71.040 | 133.782 | — |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 8 | 46.365 | 44.943 | 45.535 | 45.079 | 48.816 | 58.661 | — |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 8 | 21.634 | 20.143 | 21.480 | 19.841 | 23.966 | 34.392 | — |
| Linux / Kubernetes, warm / linux-6.12 | first | 8 | 1.962 | 0.888 | 1.974 | 0.879 | 0.893 | 3.265 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 8 | 1.781 | 0.819 | 1.777 | 0.823 | 0.813 | 1.369 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 1 | 52.246 | 51.378 | 51.881 | 50.604 | 51.872 | 81.039 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 1 | 40.380 | 38.649 | 40.356 | 38.523 | 41.880 | 65.144 | 81.499 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 1 | 39.103 | 37.372 | 39.449 | 37.450 | 40.088 | 56.529 | 87.714 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 1 | 39.055 | 37.526 | 39.005 | 37.217 | 41.210 | 57.436 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 1 | 79.983 | 78.614 | 79.989 | 78.472 | 85.463 | 166.536 | 125.927 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 1 | 48.426 | 47.277 | 48.161 | 46.462 | 50.420 | 71.686 | 88.153 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 1 | 37.639 | 36.181 | 37.991 | 35.929 | 39.614 | 53.172 | 78.297 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 1 | 1.936 | 0.873 | 1.887 | 0.859 | 0.868 | 1.864 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 1 | 1.730 | 0.833 | 1.808 | 0.826 | 0.819 | 1.390 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 8 | 20.838 | 19.193 | 20.616 | 19.211 | 20.517 | 33.005 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 8 | 15.635 | 14.109 | 15.252 | 13.608 | 16.031 | 24.726 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 8 | 14.304 | 12.935 | 14.296 | 12.802 | 14.611 | 21.897 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 8 | 14.128 | 12.813 | 14.206 | 12.829 | 15.019 | 22.181 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 8 | 27.334 | 25.947 | 27.677 | 26.564 | 30.560 | 54.744 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 8 | 24.491 | 23.962 | 23.528 | 23.450 | 26.068 | 32.365 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 8 | 14.324 | 12.833 | 14.135 | 12.593 | 14.976 | 21.513 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 8 | 1.994 | 0.903 | 2.016 | 0.906 | 0.891 | 3.326 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 8 | 1.753 | 0.844 | 1.780 | 0.830 | 0.818 | 1.362 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 1 | 1114.293 | 1014.787 | 1230.012 | 1024.004 | 1168.586 | 1555.871 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 1 | 1661.267 | 1755.213 | 1183.227 | 1243.431 | 1352.325 | 1443.280 | 1330.551 |
| Linux / Kubernetes, cold / linux-6.12 | extension | 1 | 1173.713 | 1032.817 | 1157.632 | 1177.216 | 1272.082 | 1418.509 | 1379.960 |
| Linux / Kubernetes, cold / linux-6.12 | regex | 1 | 1200.372 | 1225.387 | 1394.304 | 1055.394 | 1330.247 | 1193.924 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 1 | 1976.941 | 1802.274 | 2031.269 | 1938.865 | 2074.211 | 2190.325 | 2074.395 |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 1 | 1204.943 | 1431.824 | 1198.155 | 1218.242 | 1164.234 | 1350.353 | 1481.466 |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 1 | 1408.375 | 1264.961 | 1129.647 | 1728.715 | 1023.360 | 1054.720 | 1072.824 |
| Linux / Kubernetes, cold / linux-6.12 | first | 1 | 19.639 | 8.521 | 19.683 | 9.633 | 7.264 | 15.312 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 1 | 14.363 | 6.704 | 13.743 | 6.754 | 6.665 | 11.615 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 8 | 286.906 | 243.083 | 265.741 | 233.891 | 283.855 | 280.776 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 8 | 238.667 | 199.599 | 265.287 | 259.005 | 274.238 | 268.649 | — |
| Linux / Kubernetes, cold / linux-6.12 | extension | 8 | 242.096 | 259.792 | 269.197 | 281.765 | 271.397 | 323.448 | — |
| Linux / Kubernetes, cold / linux-6.12 | regex | 8 | 285.048 | 278.130 | 215.822 | 275.272 | 292.455 | 285.972 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 8 | 289.138 | 251.797 | 257.628 | 260.338 | 295.339 | 343.671 | — |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 8 | 348.494 | 239.167 | 324.668 | 184.599 | 270.044 | 222.393 | — |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 8 | 258.354 | 241.435 | 284.518 | 291.984 | 171.745 | 291.506 | — |
| Linux / Kubernetes, cold / linux-6.12 | first | 8 | 55.056 | 9.094 | 21.711 | 18.480 | 8.468 | 14.988 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 8 | 14.438 | 7.108 | 14.973 | 6.775 | 6.737 | 11.871 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 1 | 1149.362 | 1165.843 | 1181.681 | 1121.502 | 1032.116 | 1059.705 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 1 | 1035.424 | 1052.479 | 1022.956 | 1179.994 | 1117.889 | 1336.162 | 1041.064 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 1 | 1007.324 | 900.262 | 1445.367 | 1542.568 | 1305.949 | 1178.658 | 1014.053 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 1 | 960.357 | 919.257 | 1054.180 | 1211.185 | 917.460 | 959.144 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 1 | 1090.145 | 1093.056 | 1128.107 | 1271.955 | 1207.602 | 1353.443 | 1281.097 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 1 | 1235.341 | 1080.638 | 1123.637 | 1151.792 | 1218.082 | 1199.458 | 1409.199 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 1 | 1191.240 | 1125.628 | 1296.929 | 1306.977 | 993.620 | 1134.260 | 1082.200 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 1 | 24.292 | 9.448 | 22.234 | 9.349 | 7.894 | 15.897 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 1 | 16.021 | 6.963 | 26.186 | 7.798 | 6.956 | 15.562 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 8 | 225.035 | 206.466 | 247.237 | 215.542 | 214.228 | 229.988 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 8 | 168.635 | 238.043 | 220.395 | 215.961 | 187.295 | 204.904 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 8 | 215.986 | 147.186 | 236.909 | 232.495 | 227.858 | 251.744 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 8 | 235.445 | 142.561 | 177.084 | 179.072 | 229.184 | 375.041 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 8 | 216.166 | 232.823 | 219.146 | 195.638 | 218.646 | 271.435 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 8 | 242.713 | 227.111 | 244.197 | 241.577 | 222.775 | 242.021 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 8 | 238.519 | 215.127 | 219.482 | 216.662 | 218.801 | 217.051 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 8 | 22.462 | 10.508 | 21.479 | 12.082 | 8.157 | 23.606 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 8 | 18.583 | 8.318 | 24.828 | 8.696 | 8.502 | 13.110 | — |
