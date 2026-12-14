| Matrix | kujo vs Blood | fd vs Blood | Baseline kujo vs Blood | Baseline fd vs Blood | kujo vs paired | fd vs paired |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm | 5/36 | 21/36 | 2/36 | 24/36 | 17/36 | 9/36 |
| Synthetic, cold | 1/36 | 7/36 | 1/36 | 6/36 | 17/36 | 18/36 |
| Million entries, warm | 8/8 | 8/8 | 8/8 | 8/8 | 3/8 | 2/8 |
| Linux / Kubernetes, warm | 15/36 | 32/36 | 24/36 | 31/36 | 8/36 | 13/36 |
| Linux / Kubernetes, cold | 8/36 | 20/36 | 4/36 | 15/36 | 19/36 | 15/36 |

| Corpus | Workload | Workers | kujo (ms) | Kujo fd (ms) | Baseline kujo (ms) | Baseline fd (ms) | Blood (ms) | Upstream fd (ms) | find (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm / kujo-source | default | 1 | 2.155 | 1.179 | 2.127 | 1.089 | 1.069 | 3.695 | — |
| Synthetic, warm / kujo-source | all | 1 | 1.861 | 0.877 | 1.829 | 0.832 | 0.864 | 2.131 | 0.942 |
| Synthetic, warm / kujo-source | extension | 1 | 1.773 | 0.863 | 1.752 | 0.862 | 0.844 | 2.189 | 0.977 |
| Synthetic, warm / kujo-source | regex | 1 | 1.791 | 0.863 | 1.736 | 0.805 | 0.862 | 2.024 | — |
| Synthetic, warm / kujo-source | metadata | 1 | 1.889 | 0.943 | 1.842 | 0.881 | 0.902 | 2.464 | 0.976 |
| Synthetic, warm / kujo-source | sorted | 1 | 2.976 | 2.001 | 2.956 | 1.975 | 2.008 | 3.186 | 1.968 |
| Synthetic, warm / kujo-source | traversal-only | 1 | 1.808 | 0.865 | 1.776 | 0.837 | 0.923 | 1.950 | 0.932 |
| Synthetic, warm / kujo-source | first | 1 | 1.554 | 0.730 | 1.559 | 0.683 | 0.697 | 1.526 | — |
| Synthetic, warm / kujo-source | startup | 1 | 1.515 | 0.705 | 1.504 | 0.676 | 0.650 | 1.068 | — |
| Synthetic, warm / kujo-source | default | 8 | 2.970 | 1.841 | 2.886 | 1.688 | 1.616 | 5.518 | — |
| Synthetic, warm / kujo-source | all | 8 | 2.454 | 1.384 | 2.315 | 1.293 | 1.344 | 3.648 | — |
| Synthetic, warm / kujo-source | extension | 8 | 3.231 | 1.705 | 3.366 | 1.698 | 1.877 | 4.473 | — |
| Synthetic, warm / kujo-source | regex | 8 | 2.519 | 1.354 | 2.493 | 1.362 | 1.391 | 3.869 | — |
| Synthetic, warm / kujo-source | metadata | 8 | 2.375 | 1.404 | 2.360 | 1.349 | 1.292 | 4.811 | — |
| Synthetic, warm / kujo-source | sorted | 8 | 3.513 | 2.380 | 3.507 | 2.461 | 2.395 | 4.837 | — |
| Synthetic, warm / kujo-source | traversal-only | 8 | 2.245 | 1.273 | 2.122 | 1.211 | 1.298 | 3.443 | — |
| Synthetic, warm / kujo-source | first | 8 | 1.688 | 0.732 | 1.674 | 0.721 | 0.721 | 2.093 | — |
| Synthetic, warm / kujo-source | startup | 8 | 1.533 | 0.693 | 1.547 | 0.697 | 0.693 | 1.148 | — |
| Synthetic, warm / generated-30000 | default | 1 | 3.825 | 2.778 | 3.833 | 2.670 | 2.935 | 8.003 | — |
| Synthetic, warm / generated-30000 | all | 1 | 9.651 | 8.534 | 9.702 | 8.383 | 9.399 | 19.287 | 11.803 |
| Synthetic, warm / generated-30000 | extension | 1 | 9.545 | 8.381 | 9.648 | 8.269 | 8.986 | 19.484 | 17.616 |
| Synthetic, warm / generated-30000 | regex | 1 | 9.408 | 8.540 | 9.896 | 8.534 | 9.777 | 20.267 | — |
| Synthetic, warm / generated-30000 | metadata | 1 | 42.839 | 41.250 | 43.678 | 41.860 | 44.060 | 76.518 | 45.578 |
| Synthetic, warm / generated-30000 | sorted | 1 | 17.305 | 16.185 | 17.595 | 16.050 | 17.025 | 25.763 | 19.031 |
| Synthetic, warm / generated-30000 | traversal-only | 1 | 8.764 | 7.613 | 8.938 | 7.519 | 8.930 | 14.976 | 14.789 |
| Synthetic, warm / generated-30000 | first | 1 | 1.741 | 0.757 | 1.741 | 0.705 | 0.702 | 1.774 | — |
| Synthetic, warm / generated-30000 | startup | 1 | 1.628 | 0.692 | 1.576 | 0.697 | 0.656 | 1.154 | — |
| Synthetic, warm / generated-30000 | default | 8 | 3.529 | 2.386 | 3.483 | 2.562 | 2.516 | 7.744 | — |
| Synthetic, warm / generated-30000 | all | 8 | 6.350 | 4.996 | 6.009 | 4.669 | 5.214 | 11.562 | — |
| Synthetic, warm / generated-30000 | extension | 8 | 5.450 | 4.340 | 5.661 | 4.291 | 4.914 | 10.632 | — |
| Synthetic, warm / generated-30000 | regex | 8 | 5.506 | 4.661 | 5.709 | 4.395 | 5.389 | 11.448 | — |
| Synthetic, warm / generated-30000 | metadata | 8 | 13.664 | 12.452 | 13.674 | 12.603 | 13.980 | 24.237 | — |
| Synthetic, warm / generated-30000 | sorted | 8 | 11.646 | 10.873 | 13.549 | 12.133 | 12.249 | 17.476 | — |
| Synthetic, warm / generated-30000 | traversal-only | 8 | 5.205 | 4.061 | 5.278 | 4.078 | 4.704 | 8.887 | — |
| Synthetic, warm / generated-30000 | first | 8 | 1.686 | 0.743 | 1.716 | 0.715 | 0.713 | 3.490 | — |
| Synthetic, warm / generated-30000 | startup | 8 | 1.513 | 0.687 | 1.545 | 0.652 | 0.644 | 1.079 | — |
| Synthetic, cold / kujo-source | default | 1 | 36.572 | 20.108 | 34.589 | 19.038 | 16.959 | 30.988 | — |
| Synthetic, cold / kujo-source | all | 1 | 29.882 | 15.754 | 29.107 | 15.359 | 13.337 | 22.979 | 11.949 |
| Synthetic, cold / kujo-source | extension | 1 | 31.120 | 16.650 | 31.106 | 16.039 | 14.254 | 26.623 | 12.687 |
| Synthetic, cold / kujo-source | regex | 1 | 31.285 | 17.209 | 31.617 | 17.156 | 14.039 | 26.734 | — |
| Synthetic, cold / kujo-source | metadata | 1 | 31.453 | 17.402 | 29.463 | 16.803 | 13.733 | 26.928 | 12.410 |
| Synthetic, cold / kujo-source | sorted | 1 | 34.891 | 21.882 | 35.528 | 21.677 | 19.295 | 28.730 | 16.909 |
| Synthetic, cold / kujo-source | traversal-only | 1 | 30.273 | 15.736 | 30.863 | 16.662 | 13.540 | 24.197 | 11.992 |
| Synthetic, cold / kujo-source | first | 1 | 26.913 | 12.392 | 25.878 | 12.434 | 10.318 | 18.850 | — |
| Synthetic, cold / kujo-source | startup | 1 | 17.516 | 8.409 | 17.151 | 8.737 | 8.712 | 15.424 | — |
| Synthetic, cold / kujo-source | default | 8 | 34.931 | 18.213 | 35.242 | 18.024 | 15.145 | 30.949 | — |
| Synthetic, cold / kujo-source | all | 8 | 28.683 | 14.015 | 28.023 | 13.684 | 11.769 | 22.979 | — |
| Synthetic, cold / kujo-source | extension | 8 | 29.157 | 14.175 | 28.372 | 13.692 | 11.448 | 27.339 | — |
| Synthetic, cold / kujo-source | regex | 8 | 30.874 | 14.653 | 28.796 | 15.102 | 11.786 | 24.957 | — |
| Synthetic, cold / kujo-source | metadata | 8 | 28.147 | 14.390 | 28.350 | 14.452 | 11.446 | 24.697 | — |
| Synthetic, cold / kujo-source | sorted | 8 | 33.749 | 19.202 | 32.070 | 19.102 | 17.289 | 27.310 | — |
| Synthetic, cold / kujo-source | traversal-only | 8 | 32.711 | 15.147 | 33.694 | 15.248 | 11.771 | 23.606 | — |
| Synthetic, cold / kujo-source | first | 8 | 25.945 | 12.320 | 25.583 | 11.854 | 9.635 | 19.778 | — |
| Synthetic, cold / kujo-source | startup | 8 | 18.146 | 8.446 | 18.636 | 8.882 | 9.061 | 15.610 | — |
| Synthetic, cold / generated-30000 | default | 1 | 78.884 | 61.079 | 80.555 | 63.881 | 65.087 | 79.453 | — |
| Synthetic, cold / generated-30000 | all | 1 | 156.253 | 137.027 | 148.534 | 137.930 | 158.017 | 161.889 | 136.739 |
| Synthetic, cold / generated-30000 | extension | 1 | 141.506 | 138.404 | 148.080 | 133.426 | 135.344 | 158.368 | 142.959 |
| Synthetic, cold / generated-30000 | regex | 1 | 152.334 | 135.383 | 155.727 | 138.809 | 140.375 | 162.114 | — |
| Synthetic, cold / generated-30000 | metadata | 1 | 234.347 | 216.151 | 244.702 | 220.093 | 214.675 | 263.434 | 221.092 |
| Synthetic, cold / generated-30000 | sorted | 1 | 161.072 | 154.882 | 165.377 | 147.862 | 151.839 | 168.328 | 149.950 |
| Synthetic, cold / generated-30000 | traversal-only | 1 | 148.043 | 134.644 | 153.801 | 136.377 | 132.302 | 150.167 | 139.934 |
| Synthetic, cold / generated-30000 | first | 1 | 26.606 | 11.992 | 25.178 | 11.231 | 10.070 | 19.859 | — |
| Synthetic, cold / generated-30000 | startup | 1 | 17.080 | 8.755 | 17.475 | 8.250 | 7.914 | 14.561 | — |
| Synthetic, cold / generated-30000 | default | 8 | 48.374 | 34.465 | 47.652 | 35.157 | 29.956 | 40.179 | — |
| Synthetic, cold / generated-30000 | all | 8 | 48.369 | 31.657 | 46.907 | 33.277 | 32.591 | 46.025 | — |
| Synthetic, cold / generated-30000 | extension | 8 | 48.520 | 33.529 | 45.753 | 32.931 | 31.968 | 47.234 | — |
| Synthetic, cold / generated-30000 | regex | 8 | 49.400 | 33.573 | 48.361 | 33.923 | 30.332 | 50.414 | — |
| Synthetic, cold / generated-30000 | metadata | 8 | 71.031 | 56.895 | 76.538 | 57.819 | 57.242 | 78.359 | — |
| Synthetic, cold / generated-30000 | sorted | 8 | 57.731 | 44.426 | 57.428 | 43.659 | 42.057 | 55.469 | — |
| Synthetic, cold / generated-30000 | traversal-only | 8 | 47.440 | 32.454 | 48.086 | 33.371 | 31.624 | 50.533 | — |
| Synthetic, cold / generated-30000 | first | 8 | 27.369 | 12.118 | 28.108 | 12.627 | 9.918 | 20.665 | — |
| Synthetic, cold / generated-30000 | startup | 8 | 19.157 | 9.220 | 18.493 | 9.173 | 8.680 | 18.364 | — |
| Million entries, warm / generated-1000000 | default | 1 | 58.421 | 57.223 | 58.118 | 56.675 | 64.730 | 177.678 | — |
| Million entries, warm / generated-1000000 | all | 1 | 426.500 | 439.158 | 438.549 | 429.657 | 463.897 | 724.656 | 520.709 |
| Million entries, warm / generated-1000000 | extension | 1 | 254.683 | 247.773 | 253.464 | 255.976 | 265.735 | 546.109 | 537.685 |
| Million entries, warm / generated-1000000 | traversal-only | 1 | 242.171 | 241.389 | 240.371 | 238.356 | 271.568 | 420.426 | 460.784 |
| Million entries, warm / generated-1000000 | default | 8 | 25.964 | 24.975 | 25.868 | 24.109 | 27.712 | 79.836 | — |
| Million entries, warm / generated-1000000 | all | 8 | 283.995 | 282.617 | 279.727 | 279.442 | 296.387 | 379.246 | — |
| Million entries, warm / generated-1000000 | extension | 8 | 99.412 | 99.323 | 101.247 | 99.179 | 109.851 | 194.091 | — |
| Million entries, warm / generated-1000000 | traversal-only | 8 | 93.610 | 93.330 | 95.089 | 101.467 | 108.898 | 166.885 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 1 | 50.568 | 50.415 | 54.978 | 50.073 | 55.761 | 110.849 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 1 | 43.188 | 41.050 | 42.503 | 40.813 | 43.997 | 87.547 | 60.301 |
| Linux / Kubernetes, warm / linux-6.12 | extension | 1 | 42.044 | 40.804 | 41.959 | 40.699 | 42.005 | 64.613 | 76.180 |
| Linux / Kubernetes, warm / linux-6.12 | regex | 1 | 45.003 | 42.699 | 42.928 | 42.422 | 47.962 | 70.474 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 1 | 133.230 | 131.782 | 133.229 | 131.747 | 137.995 | 255.942 | 152.242 |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 1 | 58.800 | 56.920 | 57.835 | 58.045 | 60.667 | 107.559 | 77.468 |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 1 | 43.602 | 41.217 | 41.348 | 39.928 | 43.720 | 64.172 | 70.085 |
| Linux / Kubernetes, warm / linux-6.12 | first | 1 | 1.684 | 0.719 | 1.588 | 0.697 | 0.717 | 1.637 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 1 | 6.971 | 0.940 | 7.647 | 6.948 | 1.055 | 7.386 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 8 | 24.231 | 23.383 | 25.950 | 19.635 | 29.845 | 59.201 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 8 | 17.265 | 15.742 | 16.707 | 15.901 | 17.892 | 31.200 | — |
| Linux / Kubernetes, warm / linux-6.12 | extension | 8 | 14.966 | 13.811 | 14.710 | 13.385 | 15.286 | 27.361 | — |
| Linux / Kubernetes, warm / linux-6.12 | regex | 8 | 15.279 | 13.828 | 14.688 | 13.509 | 16.798 | 27.689 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 8 | 42.784 | 40.930 | 41.023 | 39.988 | 43.739 | 80.320 | — |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 8 | 39.755 | 38.894 | 39.245 | 39.028 | 39.545 | 49.810 | — |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 8 | 16.598 | 15.096 | 16.097 | 14.719 | 18.813 | 28.118 | — |
| Linux / Kubernetes, warm / linux-6.12 | first | 8 | 1.708 | 0.700 | 1.700 | 0.719 | 0.715 | 2.173 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 8 | 1.741 | 0.711 | 1.678 | 0.749 | 0.772 | 1.147 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 1 | 35.955 | 33.927 | 34.827 | 33.950 | 34.624 | 63.418 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 1 | 28.386 | 26.896 | 28.193 | 27.048 | 27.998 | 47.455 | 39.778 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 1 | 28.864 | 27.856 | 27.837 | 26.489 | 27.886 | 38.943 | 47.338 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 1 | 28.183 | 26.755 | 27.945 | 26.742 | 28.356 | 38.476 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 1 | 56.324 | 55.580 | 56.030 | 54.040 | 56.284 | 106.356 | 68.209 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 1 | 34.981 | 34.283 | 34.601 | 33.743 | 34.800 | 57.227 | 45.687 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 1 | 27.460 | 26.266 | 27.565 | 26.463 | 27.662 | 36.744 | 43.577 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 1 | 1.542 | 0.692 | 1.494 | 0.684 | 0.678 | 1.549 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 1 | 1.420 | 0.645 | 1.397 | 0.644 | 0.642 | 1.054 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 8 | 15.363 | 14.229 | 15.451 | 14.703 | 14.312 | 27.559 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 8 | 11.076 | 9.663 | 10.626 | 9.566 | 10.859 | 18.328 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 8 | 9.574 | 9.051 | 9.521 | 8.538 | 9.466 | 16.327 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 8 | 11.312 | 9.439 | 10.875 | 9.939 | 11.182 | 18.248 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 8 | 19.548 | 18.319 | 18.787 | 17.572 | 19.355 | 33.526 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 8 | 17.173 | 17.265 | 18.183 | 17.681 | 18.312 | 24.773 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 8 | 10.521 | 9.151 | 10.115 | 8.892 | 10.150 | 16.231 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 8 | 1.605 | 0.707 | 1.633 | 0.682 | 0.699 | 2.893 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 8 | 1.564 | 0.667 | 1.573 | 0.668 | 0.677 | 1.129 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 1 | 1252.434 | 1282.805 | 1319.566 | 1297.826 | 1267.206 | 1469.845 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 1 | 1264.587 | 1258.850 | 1261.118 | 1243.012 | 1238.658 | 1324.601 | 1273.100 |
| Linux / Kubernetes, cold / linux-6.12 | extension | 1 | 1247.636 | 1235.202 | 1231.605 | 1224.352 | 1239.535 | 1290.972 | 1272.524 |
| Linux / Kubernetes, cold / linux-6.12 | regex | 1 | 1226.265 | 1208.610 | 1246.874 | 1226.672 | 1252.457 | 1258.329 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 1 | 1515.989 | 1477.341 | 1510.856 | 1514.701 | 1470.269 | 1730.027 | 1520.855 |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 1 | 1305.628 | 1281.234 | 1311.013 | 1333.338 | 1295.535 | 1393.747 | 1329.941 |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 1 | 1310.927 | 1286.981 | 1266.784 | 1264.975 | 1257.240 | 1291.764 | 1298.444 |
| Linux / Kubernetes, cold / linux-6.12 | first | 1 | 26.182 | 11.931 | 24.706 | 11.886 | 10.540 | 20.580 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 1 | 17.650 | 8.914 | 17.709 | 8.626 | 9.752 | 16.838 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 8 | 263.895 | 260.428 | 270.272 | 273.864 | 272.741 | 281.471 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 8 | 274.534 | 266.439 | 273.736 | 266.261 | 271.453 | 273.727 | — |
| Linux / Kubernetes, cold / linux-6.12 | extension | 8 | 268.558 | 175.267 | 288.159 | 264.791 | 267.714 | 192.505 | — |
| Linux / Kubernetes, cold / linux-6.12 | regex | 8 | 265.405 | 198.366 | 278.581 | 274.231 | 277.813 | 275.968 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 8 | 219.798 | 206.336 | 220.903 | 214.647 | 212.099 | 265.035 | — |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 8 | 201.110 | 276.508 | 275.889 | 276.167 | 273.429 | 282.566 | — |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 8 | 278.758 | 274.241 | 277.461 | 289.493 | 276.115 | 280.356 | — |
| Linux / Kubernetes, cold / linux-6.12 | first | 8 | 26.066 | 12.697 | 25.154 | 11.979 | 10.091 | 20.526 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 8 | 18.120 | 9.190 | 18.212 | 9.396 | 8.989 | 16.010 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 1 | 1132.915 | 1099.678 | 1130.699 | 1062.345 | 1128.053 | 1166.967 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 1 | 1078.168 | 1127.825 | 1089.501 | 1079.387 | 1065.510 | 1143.723 | 1089.343 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 1 | 1110.610 | 1095.587 | 1113.908 | 1094.621 | 1099.771 | 1116.595 | 1104.949 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 1 | 1097.220 | 1077.642 | 1115.709 | 1080.416 | 1093.197 | 1121.007 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 1 | 1173.866 | 1170.764 | 1191.942 | 1156.692 | 1143.433 | 1269.731 | 1165.509 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 1 | 1125.695 | 1099.945 | 1111.434 | 1096.154 | 1089.740 | 1160.233 | 1113.837 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 1 | 1068.130 | 1041.784 | 1053.212 | 992.217 | 1052.560 | 1041.429 | 1051.667 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 1 | 24.880 | 12.503 | 24.885 | 11.968 | 10.391 | 19.527 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 1 | 17.827 | 8.746 | 17.274 | 8.675 | 8.847 | 15.643 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 8 | 167.288 | 229.087 | 237.039 | 238.610 | 234.001 | 238.599 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 8 | 233.927 | 231.820 | 236.118 | 228.255 | 229.001 | 230.246 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 8 | 201.134 | 161.960 | 232.716 | 243.388 | 229.243 | 238.912 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 8 | 236.351 | 227.721 | 233.989 | 235.216 | 229.051 | 236.156 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 8 | 172.252 | 168.928 | 169.167 | 150.804 | 155.455 | 176.940 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 8 | 242.655 | 243.594 | 244.540 | 236.532 | 238.430 | 242.901 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 8 | 233.333 | 230.871 | 227.347 | 229.782 | 238.657 | 235.261 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 8 | 28.693 | 13.653 | 26.112 | 11.862 | 10.493 | 21.721 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 8 | 20.125 | 9.343 | 18.717 | 9.800 | 9.546 | 17.414 | — |
