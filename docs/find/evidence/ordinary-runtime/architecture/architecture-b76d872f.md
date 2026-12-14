| Matrix | kujo vs Blood | fd vs Blood | Baseline kujo vs Blood | Baseline fd vs Blood | kujo vs paired | fd vs paired |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm | 3/36 | 25/36 | 3/36 | 29/36 | 11/36 | 14/36 |
| Synthetic, cold | 2/36 | 10/36 | 2/36 | 9/36 | 25/36 | 29/36 |
| Million entries, warm | 7/8 | 7/8 | 7/8 | 8/8 | 5/8 | 3/8 |
| Linux / Kubernetes, warm | 23/36 | 31/36 | 23/36 | 28/36 | 11/36 | 16/36 |
| Linux / Kubernetes, cold | 2/36 | 12/36 | 1/36 | 13/36 | 17/36 | 19/36 |

| Corpus | Workload | Workers | kujo (ms) | Kujo fd (ms) | Baseline kujo (ms) | Baseline fd (ms) | Blood (ms) | Upstream fd (ms) | find (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm / kujo-source | default | 1 | 1.904 | 1.050 | 1.843 | 1.055 | 0.986 | 3.329 | — |
| Synthetic, warm / kujo-source | all | 1 | 1.521 | 0.784 | 1.507 | 0.800 | 0.792 | 1.780 | 0.905 |
| Synthetic, warm / kujo-source | extension | 1 | 1.541 | 0.793 | 1.521 | 0.793 | 0.795 | 1.917 | 0.963 |
| Synthetic, warm / kujo-source | regex | 1 | 1.471 | 0.752 | 1.452 | 0.774 | 0.794 | 1.791 | — |
| Synthetic, warm / kujo-source | metadata | 1 | 1.538 | 0.867 | 1.548 | 0.865 | 0.871 | 2.139 | 0.975 |
| Synthetic, warm / kujo-source | sorted | 1 | 2.574 | 1.900 | 2.543 | 1.884 | 1.889 | 2.857 | 1.894 |
| Synthetic, warm / kujo-source | traversal-only | 1 | 1.396 | 0.741 | 1.397 | 0.746 | 0.828 | 1.580 | 0.854 |
| Synthetic, warm / kujo-source | first | 1 | 1.289 | 0.673 | 1.337 | 0.676 | 0.642 | 1.391 | — |
| Synthetic, warm / kujo-source | startup | 1 | 1.325 | 0.636 | 1.259 | 0.636 | 0.633 | 1.006 | — |
| Synthetic, warm / kujo-source | default | 8 | 2.117 | 1.381 | 2.214 | 1.325 | 1.341 | 4.549 | — |
| Synthetic, warm / kujo-source | all | 8 | 1.846 | 1.154 | 1.824 | 1.174 | 1.203 | 4.112 | — |
| Synthetic, warm / kujo-source | extension | 8 | 1.900 | 1.189 | 1.932 | 1.150 | 1.188 | 3.422 | — |
| Synthetic, warm / kujo-source | regex | 8 | 2.001 | 1.219 | 1.938 | 1.132 | 1.136 | 3.287 | — |
| Synthetic, warm / kujo-source | metadata | 8 | 2.155 | 1.213 | 1.888 | 1.151 | 1.218 | 3.594 | — |
| Synthetic, warm / kujo-source | sorted | 8 | 3.089 | 2.261 | 3.089 | 2.230 | 2.315 | 4.573 | — |
| Synthetic, warm / kujo-source | traversal-only | 8 | 1.781 | 1.152 | 1.897 | 1.116 | 1.173 | 3.032 | — |
| Synthetic, warm / kujo-source | first | 8 | 1.323 | 0.669 | 1.308 | 0.655 | 0.665 | 2.603 | — |
| Synthetic, warm / kujo-source | startup | 8 | 1.219 | 0.639 | 1.291 | 0.649 | 0.619 | 0.957 | — |
| Synthetic, warm / generated-30000 | default | 1 | 3.127 | 2.446 | 3.119 | 2.400 | 2.622 | 7.483 | — |
| Synthetic, warm / generated-30000 | all | 1 | 8.485 | 7.648 | 8.455 | 7.623 | 8.395 | 18.199 | 10.806 |
| Synthetic, warm / generated-30000 | extension | 1 | 8.044 | 7.167 | 7.979 | 7.196 | 7.643 | 16.553 | 16.615 |
| Synthetic, warm / generated-30000 | regex | 1 | 8.179 | 7.258 | 8.095 | 7.240 | 8.578 | 17.299 | — |
| Synthetic, warm / generated-30000 | metadata | 1 | 22.175 | 21.371 | 22.040 | 21.754 | 22.822 | 49.801 | 23.996 |
| Synthetic, warm / generated-30000 | sorted | 1 | 14.559 | 13.640 | 14.702 | 13.616 | 14.254 | 23.025 | 15.692 |
| Synthetic, warm / generated-30000 | traversal-only | 1 | 7.632 | 6.768 | 7.565 | 6.750 | 7.785 | 13.695 | 13.887 |
| Synthetic, warm / generated-30000 | first | 1 | 1.471 | 0.671 | 1.408 | 0.679 | 0.662 | 1.515 | — |
| Synthetic, warm / generated-30000 | startup | 1 | 1.315 | 0.643 | 1.288 | 0.650 | 0.629 | 0.987 | — |
| Synthetic, warm / generated-30000 | default | 8 | 2.849 | 2.003 | 2.779 | 2.036 | 2.183 | 6.299 | — |
| Synthetic, warm / generated-30000 | all | 8 | 5.257 | 4.418 | 5.280 | 4.353 | 4.767 | 10.894 | — |
| Synthetic, warm / generated-30000 | extension | 8 | 4.993 | 4.142 | 4.914 | 3.987 | 4.351 | 10.496 | — |
| Synthetic, warm / generated-30000 | regex | 8 | 5.356 | 4.086 | 4.865 | 4.090 | 4.856 | 11.160 | — |
| Synthetic, warm / generated-30000 | metadata | 8 | 10.445 | 8.585 | 9.796 | 8.699 | 9.566 | 20.624 | — |
| Synthetic, warm / generated-30000 | sorted | 8 | 11.741 | 10.676 | 11.336 | 10.216 | 10.961 | 16.410 | — |
| Synthetic, warm / generated-30000 | traversal-only | 8 | 4.527 | 3.814 | 4.537 | 3.788 | 4.384 | 9.447 | — |
| Synthetic, warm / generated-30000 | first | 8 | 1.354 | 0.664 | 1.400 | 0.651 | 0.669 | 3.007 | — |
| Synthetic, warm / generated-30000 | startup | 8 | 1.293 | 0.625 | 1.276 | 0.624 | 0.633 | 1.003 | — |
| Synthetic, cold / kujo-source | default | 1 | 22.244 | 12.778 | 22.848 | 13.271 | 11.603 | 19.278 | — |
| Synthetic, cold / kujo-source | all | 1 | 18.354 | 9.744 | 18.686 | 10.155 | 8.969 | 13.902 | 14.141 |
| Synthetic, cold / kujo-source | extension | 1 | 20.323 | 10.991 | 20.601 | 11.068 | 10.223 | 16.378 | 19.126 |
| Synthetic, cold / kujo-source | regex | 1 | 21.700 | 12.140 | 22.959 | 12.820 | 11.196 | 17.231 | — |
| Synthetic, cold / kujo-source | metadata | 1 | 23.395 | 11.835 | 22.568 | 11.758 | 10.638 | 17.450 | 18.632 |
| Synthetic, cold / kujo-source | sorted | 1 | 31.962 | 32.842 | 31.462 | 32.768 | 32.538 | 32.548 | 31.529 |
| Synthetic, cold / kujo-source | traversal-only | 1 | 22.194 | 11.335 | 22.123 | 12.047 | 10.456 | 16.804 | 18.751 |
| Synthetic, cold / kujo-source | first | 1 | 18.933 | 9.216 | 18.882 | 10.038 | 8.706 | 14.426 | — |
| Synthetic, cold / kujo-source | startup | 1 | 15.749 | 7.963 | 14.791 | 8.293 | 8.526 | 12.574 | — |
| Synthetic, cold / kujo-source | default | 8 | 24.585 | 14.064 | 24.479 | 14.244 | 12.389 | 22.799 | — |
| Synthetic, cold / kujo-source | all | 8 | 19.445 | 9.816 | 19.958 | 10.340 | 9.289 | 16.689 | — |
| Synthetic, cold / kujo-source | extension | 8 | 20.040 | 10.325 | 19.988 | 10.372 | 9.625 | 16.708 | — |
| Synthetic, cold / kujo-source | regex | 8 | 20.694 | 10.568 | 20.723 | 10.814 | 9.212 | 16.598 | — |
| Synthetic, cold / kujo-source | metadata | 8 | 19.252 | 10.296 | 20.913 | 10.619 | 9.944 | 16.462 | — |
| Synthetic, cold / kujo-source | sorted | 8 | 31.914 | 31.690 | 32.061 | 31.844 | 32.329 | 32.158 | — |
| Synthetic, cold / kujo-source | traversal-only | 8 | 20.390 | 10.129 | 20.607 | 10.458 | 9.378 | 15.874 | — |
| Synthetic, cold / kujo-source | first | 8 | 18.087 | 9.323 | 18.755 | 9.622 | 8.435 | 14.480 | — |
| Synthetic, cold / kujo-source | startup | 8 | 14.807 | 7.494 | 14.978 | 7.968 | 8.088 | 12.159 | — |
| Synthetic, cold / generated-30000 | default | 1 | 45.051 | 33.263 | 43.626 | 33.315 | 31.089 | 42.639 | — |
| Synthetic, cold / generated-30000 | all | 1 | 72.060 | 61.792 | 72.605 | 62.404 | 63.484 | 79.665 | 76.370 |
| Synthetic, cold / generated-30000 | extension | 1 | 71.348 | 62.019 | 72.068 | 62.925 | 61.526 | 77.010 | 79.524 |
| Synthetic, cold / generated-30000 | regex | 1 | 72.356 | 61.856 | 72.329 | 62.951 | 62.323 | 76.905 | — |
| Synthetic, cold / generated-30000 | metadata | 1 | 136.670 | 125.935 | 138.274 | 126.268 | 127.967 | 160.702 | 138.428 |
| Synthetic, cold / generated-30000 | sorted | 1 | 88.250 | 83.368 | 88.050 | 81.942 | 84.259 | 93.642 | 83.037 |
| Synthetic, cold / generated-30000 | traversal-only | 1 | 70.804 | 60.898 | 73.514 | 60.900 | 60.626 | 75.899 | 76.014 |
| Synthetic, cold / generated-30000 | first | 1 | 18.226 | 8.944 | 18.311 | 9.542 | 8.621 | 14.422 | — |
| Synthetic, cold / generated-30000 | startup | 1 | 14.241 | 7.663 | 14.904 | 7.911 | 7.961 | 11.756 | — |
| Synthetic, cold / generated-30000 | default | 8 | 30.018 | 19.214 | 30.240 | 19.261 | 17.810 | 28.947 | — |
| Synthetic, cold / generated-30000 | all | 8 | 29.400 | 19.422 | 30.197 | 20.487 | 19.112 | 28.615 | — |
| Synthetic, cold / generated-30000 | extension | 8 | 28.878 | 19.220 | 29.407 | 20.092 | 18.149 | 27.738 | — |
| Synthetic, cold / generated-30000 | regex | 8 | 29.131 | 19.725 | 29.931 | 19.643 | 18.457 | 30.247 | — |
| Synthetic, cold / generated-30000 | metadata | 8 | 55.499 | 44.681 | 55.509 | 44.671 | 45.032 | 61.301 | — |
| Synthetic, cold / generated-30000 | sorted | 8 | 43.996 | 42.580 | 43.829 | 41.319 | 41.836 | 47.276 | — |
| Synthetic, cold / generated-30000 | traversal-only | 8 | 29.422 | 19.937 | 29.859 | 19.705 | 18.297 | 27.491 | — |
| Synthetic, cold / generated-30000 | first | 8 | 18.477 | 9.166 | 19.975 | 9.787 | 8.281 | 15.185 | — |
| Synthetic, cold / generated-30000 | startup | 8 | 15.479 | 7.695 | 15.746 | 8.235 | 8.002 | 11.846 | — |
| Million entries, warm / generated-1000000 | default | 1 | 50.845 | 50.002 | 51.295 | 50.022 | 56.754 | 170.657 | — |
| Million entries, warm / generated-1000000 | all | 1 | 230.860 | 229.556 | 231.825 | 228.383 | 257.723 | 525.965 | 331.156 |
| Million entries, warm / generated-1000000 | extension | 1 | 215.684 | 216.062 | 222.606 | 219.872 | 233.531 | 477.524 | 522.339 |
| Million entries, warm / generated-1000000 | traversal-only | 1 | 204.989 | 204.307 | 196.162 | 195.009 | 231.957 | 384.211 | 428.698 |
| Million entries, warm / generated-1000000 | default | 8 | 23.979 | 22.796 | 23.246 | 22.039 | 25.654 | 77.808 | — |
| Million entries, warm / generated-1000000 | all | 8 | 225.648 | 222.740 | 221.781 | 220.544 | 221.533 | 225.009 | — |
| Million entries, warm / generated-1000000 | extension | 8 | 90.464 | 90.988 | 90.937 | 89.386 | 99.525 | 187.971 | — |
| Million entries, warm / generated-1000000 | traversal-only | 8 | 84.021 | 82.503 | 84.911 | 83.810 | 99.104 | 157.107 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 1 | 34.831 | 34.043 | 34.646 | 33.842 | 36.582 | 78.727 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 1 | 30.643 | 29.806 | 30.577 | 29.732 | 33.260 | 70.525 | 49.325 |
| Linux / Kubernetes, warm / linux-6.12 | extension | 1 | 29.008 | 28.170 | 28.937 | 28.129 | 29.992 | 52.016 | 65.697 |
| Linux / Kubernetes, warm / linux-6.12 | regex | 1 | 28.692 | 28.040 | 28.755 | 27.958 | 33.353 | 53.845 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 1 | 80.410 | 79.650 | 79.381 | 78.553 | 86.226 | 186.652 | 97.159 |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 1 | 45.349 | 44.677 | 45.551 | 44.420 | 47.790 | 84.396 | 62.571 |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 1 | 28.730 | 27.893 | 28.598 | 27.838 | 32.135 | 50.876 | 59.155 |
| Linux / Kubernetes, warm / linux-6.12 | first | 1 | 1.325 | 0.670 | 1.336 | 0.671 | 0.659 | 1.391 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 1 | 1.279 | 0.642 | 1.286 | 0.646 | 0.635 | 0.984 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 8 | 16.016 | 14.985 | 15.109 | 14.195 | 15.962 | 32.294 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 8 | 13.800 | 13.219 | 13.626 | 12.814 | 14.843 | 27.089 | — |
| Linux / Kubernetes, warm / linux-6.12 | extension | 8 | 12.492 | 11.774 | 12.505 | 11.731 | 13.386 | 24.353 | — |
| Linux / Kubernetes, warm / linux-6.12 | regex | 8 | 12.379 | 11.670 | 12.466 | 11.637 | 14.323 | 26.011 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 8 | 29.268 | 28.623 | 28.920 | 27.936 | 32.236 | 62.868 | — |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 8 | 28.122 | 27.514 | 29.206 | 28.398 | 29.766 | 41.102 | — |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 8 | 12.635 | 11.694 | 12.547 | 11.570 | 13.928 | 24.169 | — |
| Linux / Kubernetes, warm / linux-6.12 | first | 8 | 1.401 | 0.677 | 1.400 | 0.680 | 0.655 | 1.763 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 8 | 1.277 | 0.644 | 1.266 | 0.649 | 0.620 | 0.986 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 1 | 27.279 | 25.536 | 26.476 | 25.890 | 26.106 | 49.711 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 1 | 17.949 | 17.089 | 17.865 | 17.040 | 18.201 | 35.137 | 30.274 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 1 | 16.909 | 16.204 | 16.897 | 16.225 | 16.702 | 26.675 | 36.985 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 1 | 16.933 | 16.204 | 16.885 | 16.171 | 17.926 | 27.507 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 1 | 29.673 | 28.586 | 29.612 | 28.707 | 30.762 | 70.723 | 42.534 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 1 | 23.683 | 22.717 | 23.526 | 22.629 | 23.830 | 39.077 | 34.717 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 1 | 17.080 | 16.422 | 17.007 | 16.352 | 17.552 | 26.364 | 34.434 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 1 | 1.299 | 0.652 | 1.314 | 0.661 | 0.670 | 1.427 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 1 | 1.220 | 0.631 | 1.217 | 0.638 | 0.618 | 0.953 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 8 | 13.202 | 12.296 | 13.420 | 12.741 | 12.662 | 24.905 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 8 | 9.030 | 8.363 | 8.903 | 8.229 | 8.962 | 15.880 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 8 | 8.170 | 7.519 | 8.146 | 7.581 | 8.239 | 15.400 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 8 | 9.078 | 8.041 | 8.789 | 8.069 | 10.400 | 16.115 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 8 | 14.640 | 13.383 | 16.629 | 13.580 | 14.668 | 31.755 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 8 | 14.555 | 14.180 | 15.376 | 13.921 | 14.992 | 20.859 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 8 | 8.160 | 7.441 | 8.101 | 7.438 | 8.509 | 14.129 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 8 | 1.321 | 0.659 | 1.285 | 0.666 | 0.665 | 2.493 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 8 | 1.225 | 0.616 | 1.223 | 0.629 | 0.625 | 0.954 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 1 | 496.346 | 489.530 | 499.260 | 492.146 | 495.876 | 573.277 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 1 | 488.670 | 478.017 | 488.161 | 484.310 | 487.496 | 534.248 | 509.873 |
| Linux / Kubernetes, cold / linux-6.12 | extension | 1 | 503.211 | 496.604 | 499.396 | 481.026 | 489.111 | 520.533 | 554.947 |
| Linux / Kubernetes, cold / linux-6.12 | regex | 1 | 532.677 | 503.635 | 543.130 | 516.915 | 532.477 | 553.949 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 1 | 674.567 | 666.886 | 674.932 | 665.948 | 670.028 | 824.110 | 711.338 |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 1 | 559.802 | 542.020 | 554.903 | 544.416 | 562.671 | 578.992 | 562.347 |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 1 | 517.951 | 509.073 | 519.690 | 498.652 | 510.550 | 530.694 | 557.799 |
| Linux / Kubernetes, cold / linux-6.12 | first | 1 | 18.287 | 9.129 | 18.421 | 9.404 | 8.383 | 13.812 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 1 | 14.415 | 7.497 | 15.181 | 7.951 | 7.945 | 11.499 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 8 | 101.157 | 91.168 | 99.631 | 90.993 | 88.960 | 114.610 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 8 | 98.850 | 88.631 | 98.059 | 88.680 | 85.812 | 103.136 | — |
| Linux / Kubernetes, cold / linux-6.12 | extension | 8 | 97.872 | 88.012 | 97.008 | 87.342 | 85.181 | 100.999 | — |
| Linux / Kubernetes, cold / linux-6.12 | regex | 8 | 100.554 | 91.259 | 98.326 | 89.216 | 86.848 | 103.455 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 8 | 156.048 | 145.495 | 155.303 | 142.989 | 145.163 | 189.499 | — |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 8 | 119.712 | 111.299 | 119.786 | 110.543 | 109.883 | 127.009 | — |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 8 | 98.404 | 88.827 | 97.492 | 87.569 | 85.024 | 98.472 | — |
| Linux / Kubernetes, cold / linux-6.12 | first | 8 | 18.490 | 9.159 | 18.759 | 9.502 | 8.597 | 14.973 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 8 | 14.546 | 7.785 | 15.540 | 8.233 | 7.988 | 11.820 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 1 | 450.922 | 438.356 | 447.678 | 435.863 | 423.406 | 466.105 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 1 | 406.347 | 398.332 | 400.256 | 390.814 | 394.106 | 427.297 | 418.988 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 1 | 418.562 | 401.004 | 410.329 | 406.287 | 405.120 | 422.786 | 444.849 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 1 | 392.665 | 394.219 | 403.034 | 388.095 | 383.326 | 405.977 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 1 | 510.564 | 466.401 | 468.260 | 445.111 | 457.554 | 544.912 | 464.194 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 1 | 415.306 | 408.215 | 449.653 | 419.233 | 416.442 | 427.647 | 435.473 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 1 | 409.202 | 400.146 | 416.185 | 405.808 | 396.637 | 424.467 | 428.967 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 1 | 18.888 | 9.419 | 19.325 | 9.893 | 8.548 | 13.991 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 1 | 14.858 | 8.014 | 15.638 | 8.450 | 7.861 | 12.048 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 8 | 92.100 | 81.229 | 92.035 | 81.883 | 77.919 | 93.670 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 8 | 83.513 | 74.574 | 83.564 | 74.818 | 74.389 | 83.644 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 8 | 84.756 | 75.993 | 83.209 | 73.932 | 72.914 | 82.239 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 8 | 84.450 | 73.572 | 83.252 | 72.620 | 72.347 | 83.390 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 8 | 99.402 | 85.108 | 95.672 | 85.855 | 85.935 | 106.611 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 8 | 94.600 | 86.551 | 94.341 | 85.573 | 84.970 | 95.266 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 8 | 83.532 | 72.527 | 82.395 | 70.577 | 72.010 | 80.530 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 8 | 18.921 | 9.486 | 19.468 | 9.979 | 9.245 | 15.064 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 8 | 14.831 | 8.286 | 15.528 | 8.340 | 8.494 | 12.574 | — |
