| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 25/36 | 33/36 | 29/36 | 34/36 |
| Synthetic cold | 4/36 | 9/36 | 3/36 | 11/36 |
| Million entries warm | 8/8 | 8/8 | 7/8 | 6/8 |
| Production warm | 30/36 | 32/36 | 32/36 | 34/36 |
| Production cold | 14/36 | 19/36 | 20/36 | 20/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 3/8 | 4/8 | 2/8 | 4/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.480 | 1.358 | 1.445 | 1.315 | 1.324 | 3.921 | — |
| Synthetic warm | kujo-source | all | 1 | 1.115 | 1.028 | 1.105 | 1.004 | 1.133 | 2.484 | 1.278 |
| Synthetic warm | kujo-source | extension | 1 | 1.148 | 1.040 | 1.091 | 1.001 | 1.115 | 2.753 | 1.313 |
| Synthetic warm | kujo-source | regex | 1 | 1.038 | 0.959 | 1.009 | 0.984 | 1.081 | 2.329 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.228 | 1.180 | 1.194 | 1.127 | 1.282 | 3.015 | 1.373 |
| Synthetic warm | kujo-source | sorted | 1 | 2.459 | 2.337 | 2.435 | 2.317 | 2.471 | 3.722 | 2.430 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.037 | 1.007 | 1.023 | 0.934 | 1.139 | 2.252 | 1.225 |
| Synthetic warm | kujo-source | first | 1 | 0.898 | 0.803 | 0.877 | 0.814 | 0.867 | 1.808 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.787 | 0.731 | 0.766 | 0.724 | 0.798 | 1.357 | — |
| Synthetic warm | kujo-source | default | 8 | 1.734 | 1.615 | 1.744 | 1.650 | 1.627 | 5.203 | — |
| Synthetic warm | kujo-source | all | 8 | 1.566 | 1.385 | 1.445 | 1.303 | 1.360 | 3.958 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.549 | 1.394 | 1.469 | 1.388 | 1.489 | 4.118 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.501 | 1.380 | 1.414 | 1.328 | 1.459 | 3.872 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.539 | 1.494 | 1.501 | 1.406 | 1.548 | 5.129 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.917 | 2.848 | 2.879 | 2.746 | 2.973 | 5.998 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.371 | 1.297 | 1.352 | 1.292 | 1.345 | 3.527 | — |
| Synthetic warm | kujo-source | first | 8 | 0.879 | 0.823 | 0.869 | 0.801 | 0.858 | 3.288 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.754 | 0.724 | 0.759 | 0.719 | 0.781 | 1.313 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.097 | 4.006 | 4.092 | 4.053 | 4.199 | 9.474 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.762 | 13.778 | 13.803 | 13.319 | 14.253 | 24.163 | 18.795 |
| Synthetic warm | generated-30000 | extension | 1 | 12.766 | 12.591 | 12.500 | 12.371 | 13.058 | 21.708 | 21.258 |
| Synthetic warm | generated-30000 | regex | 1 | 12.850 | 12.784 | 12.658 | 12.516 | 14.153 | 22.297 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 49.058 | 47.177 | 43.260 | 47.936 | 50.065 | 113.921 | 50.143 |
| Synthetic warm | generated-30000 | sorted | 1 | 18.585 | 18.367 | 18.481 | 18.664 | 19.143 | 27.912 | 22.022 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 11.810 | 11.662 | 11.762 | 11.732 | 12.624 | 18.624 | 18.323 |
| Synthetic warm | generated-30000 | first | 1 | 0.814 | 0.748 | 0.801 | 0.742 | 0.785 | 1.818 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.749 | 0.683 | 0.737 | 0.704 | 0.756 | 1.280 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.381 | 2.342 | 2.317 | 2.270 | 2.631 | 6.779 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.352 | 5.795 | 5.735 | 5.603 | 5.818 | 11.195 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.249 | 5.156 | 5.334 | 4.979 | 5.474 | 10.280 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.466 | 5.355 | 5.257 | 5.159 | 6.132 | 11.613 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 14.313 | 13.966 | 14.434 | 14.068 | 16.274 | 33.609 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 12.454 | 13.241 | 12.687 | 12.621 | 13.045 | 17.819 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.011 | 4.913 | 5.118 | 5.446 | 5.195 | 10.318 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.849 | 0.764 | 0.846 | 0.767 | 0.849 | 3.907 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.750 | 0.700 | 0.737 | 0.722 | 0.792 | 1.316 | — |
| Synthetic cold | kujo-source | default | 1 | 18.693 | 15.288 | 18.986 | 16.711 | 14.494 | 26.723 | — |
| Synthetic cold | kujo-source | all | 1 | 14.504 | 12.504 | 14.991 | 12.608 | 11.996 | 21.274 | 11.041 |
| Synthetic cold | kujo-source | extension | 1 | 14.505 | 12.548 | 14.985 | 12.291 | 12.074 | 23.280 | 11.765 |
| Synthetic cold | kujo-source | regex | 1 | 15.026 | 13.911 | 15.446 | 13.514 | 12.159 | 23.348 | — |
| Synthetic cold | kujo-source | metadata | 1 | 14.963 | 12.765 | 15.616 | 12.660 | 11.669 | 23.135 | 11.513 |
| Synthetic cold | kujo-source | sorted | 1 | 20.475 | 17.038 | 20.054 | 17.693 | 16.660 | 25.804 | 15.447 |
| Synthetic cold | kujo-source | traversal-only | 1 | 15.133 | 12.380 | 14.749 | 12.433 | 11.540 | 21.207 | 11.436 |
| Synthetic cold | kujo-source | first | 1 | 12.260 | 10.099 | 12.204 | 9.785 | 9.356 | 18.452 | — |
| Synthetic cold | kujo-source | startup | 1 | 7.698 | 6.715 | 7.972 | 6.752 | 7.869 | 15.342 | — |
| Synthetic cold | kujo-source | default | 8 | 17.409 | 14.654 | 17.707 | 14.507 | 13.472 | 28.015 | — |
| Synthetic cold | kujo-source | all | 8 | 13.069 | 10.978 | 13.143 | 10.872 | 10.394 | 21.619 | — |
| Synthetic cold | kujo-source | extension | 8 | 13.604 | 10.760 | 12.965 | 11.385 | 11.795 | 22.781 | — |
| Synthetic cold | kujo-source | regex | 8 | 14.526 | 12.462 | 14.372 | 12.201 | 10.222 | 23.525 | — |
| Synthetic cold | kujo-source | metadata | 8 | 13.535 | 11.015 | 19.757 | 11.600 | 10.433 | 23.605 | — |
| Synthetic cold | kujo-source | sorted | 8 | 18.955 | 16.745 | 20.664 | 17.857 | 16.640 | 27.081 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 14.188 | 11.565 | 14.086 | 12.010 | 10.812 | 22.151 | — |
| Synthetic cold | kujo-source | first | 8 | 12.709 | 10.152 | 12.091 | 10.159 | 9.194 | 20.171 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.765 | 6.730 | 7.886 | 7.002 | 9.288 | 15.529 | — |
| Synthetic cold | generated-30000 | default | 1 | 56.761 | 56.021 | 58.796 | 56.351 | 53.824 | 69.811 | — |
| Synthetic cold | generated-30000 | all | 1 | 119.349 | 115.437 | 117.190 | 121.670 | 116.300 | 130.490 | 118.981 |
| Synthetic cold | generated-30000 | extension | 1 | 115.612 | 112.255 | 115.556 | 113.223 | 115.460 | 134.927 | 137.640 |
| Synthetic cold | generated-30000 | regex | 1 | 205.120 | 120.944 | 120.366 | 114.816 | 116.594 | 134.579 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 301.636 | 314.175 | 295.381 | 294.508 | 292.563 | 377.704 | 303.499 |
| Synthetic cold | generated-30000 | sorted | 1 | 121.879 | 122.039 | 124.273 | 119.487 | 121.073 | 136.302 | 120.943 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 113.109 | 111.158 | 116.209 | 111.937 | 112.705 | 125.520 | 116.819 |
| Synthetic cold | generated-30000 | first | 1 | 11.011 | 9.108 | 11.285 | 9.198 | 8.876 | 18.620 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.208 | 5.981 | 7.099 | 6.222 | 7.473 | 14.570 | — |
| Synthetic cold | generated-30000 | default | 8 | 29.771 | 28.008 | 30.546 | 27.976 | 26.755 | 42.764 | — |
| Synthetic cold | generated-30000 | all | 8 | 30.004 | 27.036 | 30.492 | 27.933 | 26.914 | 39.536 | — |
| Synthetic cold | generated-30000 | extension | 8 | 30.459 | 27.092 | 30.028 | 28.283 | 26.883 | 41.422 | — |
| Synthetic cold | generated-30000 | regex | 8 | 30.149 | 29.249 | 32.015 | 29.280 | 27.961 | 42.927 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 71.286 | 69.723 | 71.159 | 68.702 | 69.700 | 97.184 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 40.680 | 38.006 | 39.450 | 38.517 | 37.233 | 47.462 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 30.221 | 26.498 | 29.727 | 28.441 | 28.726 | 43.316 | — |
| Synthetic cold | generated-30000 | first | 8 | 11.305 | 9.299 | 11.383 | 9.407 | 8.608 | 18.996 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.197 | 6.139 | 7.293 | 6.251 | 7.506 | 14.385 | — |
| Million entries warm | generated-1000000 | default | 1 | 79.575 | 83.127 | 270.665 | 195.969 | 180.155 | 384.732 | — |
| Million entries warm | generated-1000000 | all | 1 | 566.114 | 554.174 | 560.449 | 560.209 | 586.603 | 762.580 | 710.771 |
| Million entries warm | generated-1000000 | extension | 1 | 377.573 | 375.682 | 369.436 | 385.638 | 385.637 | 617.609 | 655.488 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 362.728 | 361.295 | 362.933 | 361.285 | 386.743 | 527.502 | 574.575 |
| Million entries warm | generated-1000000 | default | 8 | 28.745 | 28.023 | 28.606 | 28.646 | 31.486 | 71.781 | — |
| Million entries warm | generated-1000000 | all | 8 | 304.730 | 304.637 | 309.898 | 305.661 | 318.864 | 395.050 | — |
| Million entries warm | generated-1000000 | extension | 8 | 125.165 | 124.439 | 121.803 | 121.122 | 130.379 | 204.610 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 117.781 | 116.650 | 115.937 | 115.425 | 129.113 | 180.141 | — |
| Production warm | linux-6.12 | default | 1 | 62.108 | 62.599 | 63.638 | 62.462 | 64.271 | 104.607 | — |
| Production warm | linux-6.12 | all | 1 | 59.206 | 58.431 | 58.436 | 57.123 | 60.915 | 94.870 | 92.220 |
| Production warm | linux-6.12 | extension | 1 | 55.552 | 54.400 | 55.379 | 55.049 | 56.887 | 81.427 | 103.043 |
| Production warm | linux-6.12 | regex | 1 | 56.059 | 55.858 | 56.248 | 56.473 | 60.082 | 81.869 | — |
| Production warm | linux-6.12 | metadata | 1 | 161.882 | 165.201 | 167.646 | 166.834 | 175.108 | 353.303 | 203.958 |
| Production warm | linux-6.12 | sorted | 1 | 79.129 | 79.334 | 79.503 | 80.534 | 89.984 | 120.569 | 110.223 |
| Production warm | linux-6.12 | traversal-only | 1 | 53.590 | 53.742 | 52.777 | 51.890 | 56.744 | 79.080 | 96.015 |
| Production warm | linux-6.12 | first | 1 | 0.826 | 0.770 | 0.805 | 0.759 | 0.823 | 1.810 | — |
| Production warm | linux-6.12 | startup | 1 | 0.727 | 0.688 | 0.715 | 0.680 | 0.771 | 1.267 | — |
| Production warm | linux-6.12 | default | 8 | 21.796 | 21.056 | 21.333 | 21.491 | 22.876 | 37.470 | — |
| Production warm | linux-6.12 | all | 8 | 20.759 | 20.420 | 20.382 | 20.139 | 22.511 | 34.165 | — |
| Production warm | linux-6.12 | extension | 8 | 19.006 | 19.042 | 19.099 | 19.133 | 20.492 | 31.614 | — |
| Production warm | linux-6.12 | regex | 8 | 20.212 | 20.902 | 23.927 | 20.648 | 28.125 | 39.088 | — |
| Production warm | linux-6.12 | metadata | 8 | 55.120 | 54.514 | 54.405 | 54.337 | 59.950 | 116.593 | — |
| Production warm | linux-6.12 | sorted | 8 | 38.456 | 39.248 | 38.651 | 38.613 | 41.109 | 48.764 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 17.387 | 17.419 | 17.373 | 17.407 | 19.582 | 28.428 | — |
| Production warm | linux-6.12 | first | 8 | 0.851 | 0.788 | 0.846 | 0.794 | 0.856 | 2.842 | — |
| Production warm | linux-6.12 | startup | 8 | 0.722 | 0.687 | 0.734 | 0.711 | 0.770 | 1.297 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 48.608 | 49.053 | 46.244 | 45.056 | 43.902 | 70.055 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 36.069 | 35.285 | 35.628 | 35.269 | 35.108 | 52.822 | 62.276 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 33.445 | 33.471 | 34.264 | 33.486 | 33.535 | 46.402 | 66.347 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 36.130 | 35.010 | 35.492 | 34.869 | 36.114 | 48.075 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 69.440 | 69.462 | 70.961 | 70.412 | 72.558 | 145.920 | 99.573 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 43.575 | 43.520 | 42.875 | 43.188 | 43.451 | 65.214 | 68.926 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 36.455 | 36.057 | 36.105 | 35.985 | 36.966 | 48.307 | 67.163 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.848 | 0.777 | 0.827 | 0.769 | 0.821 | 1.736 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.715 | 0.672 | 0.711 | 0.684 | 0.733 | 1.266 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 16.729 | 16.996 | 16.777 | 16.430 | 16.918 | 27.287 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 12.394 | 12.363 | 12.059 | 11.855 | 13.380 | 19.639 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 11.487 | 11.414 | 11.644 | 11.433 | 12.657 | 18.632 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 11.534 | 11.712 | 11.081 | 11.286 | 13.007 | 19.019 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 22.785 | 23.906 | 23.992 | 24.182 | 25.416 | 46.979 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 20.286 | 21.550 | 20.913 | 20.604 | 22.078 | 27.734 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 11.036 | 10.903 | 11.176 | 11.560 | 12.151 | 18.475 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.911 | 0.834 | 0.899 | 0.835 | 0.947 | 4.888 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.738 | 0.719 | 0.726 | 0.704 | 0.767 | 1.277 | — |
| Production cold | linux-6.12 | default | 1 | 981.624 | 995.503 | 997.521 | 1021.899 | 1023.069 | 1185.398 | — |
| Production cold | linux-6.12 | all | 1 | 976.874 | 966.869 | 983.597 | 967.598 | 941.540 | 1048.334 | 1009.574 |
| Production cold | linux-6.12 | extension | 1 | 1066.078 | 1045.089 | 999.293 | 967.111 | 1009.506 | 1040.247 | 1026.864 |
| Production cold | linux-6.12 | regex | 1 | 931.676 | 930.200 | 991.545 | 979.086 | 949.488 | 991.229 | — |
| Production cold | linux-6.12 | metadata | 1 | 1395.010 | 1409.462 | 1407.155 | 1404.496 | 1423.269 | 1690.020 | 1461.251 |
| Production cold | linux-6.12 | sorted | 1 | 984.947 | 967.641 | 953.327 | 951.070 | 966.034 | 1038.710 | 1027.425 |
| Production cold | linux-6.12 | traversal-only | 1 | 934.848 | 941.168 | 946.441 | 980.353 | 947.032 | 976.165 | 1000.407 |
| Production cold | linux-6.12 | first | 1 | 11.979 | 9.956 | 12.113 | 9.902 | 9.421 | 19.040 | — |
| Production cold | linux-6.12 | startup | 1 | 8.168 | 6.681 | 7.722 | 6.772 | 8.132 | 15.494 | — |
| Production cold | linux-6.12 | default | 8 | 261.017 | 260.618 | 272.597 | 264.309 | 259.631 | 271.180 | — |
| Production cold | linux-6.12 | all | 8 | 253.557 | 239.731 | 259.952 | 251.421 | 262.061 | 258.251 | — |
| Production cold | linux-6.12 | extension | 8 | 263.854 | 270.083 | 267.983 | 273.429 | 271.521 | 275.227 | — |
| Production cold | linux-6.12 | regex | 8 | 272.566 | 273.629 | 269.362 | 268.876 | 271.822 | 277.461 | — |
| Production cold | linux-6.12 | metadata | 8 | 232.224 | 231.398 | 232.272 | 228.600 | 235.553 | 315.670 | — |
| Production cold | linux-6.12 | sorted | 8 | 266.304 | 272.321 | 275.995 | 280.806 | 272.704 | 277.953 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 268.614 | 272.711 | 266.841 | 265.656 | 271.440 | 277.399 | — |
| Production cold | linux-6.12 | first | 8 | 11.615 | 9.574 | 12.055 | 9.581 | 9.056 | 18.965 | — |
| Production cold | linux-6.12 | startup | 8 | 7.556 | 6.486 | 7.571 | 6.516 | 7.816 | 14.612 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 853.839 | 862.895 | 851.156 | 848.598 | 852.578 | 880.426 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 809.775 | 806.635 | 795.119 | 823.344 | 803.129 | 829.119 | 845.926 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 806.693 | 818.538 | 821.933 | 813.476 | 823.389 | 832.525 | 846.559 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 827.139 | 822.241 | 959.853 | 922.235 | 837.929 | 830.012 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 937.218 | 933.759 | 927.798 | 923.653 | 933.481 | 1035.682 | 966.947 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 842.573 | 807.276 | 804.369 | 804.954 | 815.687 | 860.177 | 828.038 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 816.694 | 798.944 | 800.332 | 806.069 | 792.511 | 821.360 | 850.428 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 12.589 | 10.080 | 12.168 | 9.941 | 9.380 | 18.288 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.797 | 6.705 | 7.930 | 6.992 | 7.991 | 15.298 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 230.085 | 225.075 | 231.844 | 222.412 | 229.995 | 232.188 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 230.929 | 223.886 | 230.328 | 224.385 | 230.139 | 230.920 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 227.612 | 240.961 | 234.720 | 232.783 | 226.093 | 234.212 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 231.419 | 228.686 | 233.181 | 232.991 | 234.190 | 234.002 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 166.897 | 175.643 | 170.025 | 170.087 | 157.079 | 176.468 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 237.345 | 227.486 | 238.039 | 240.974 | 226.314 | 239.586 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 235.953 | 224.095 | 236.948 | 232.852 | 234.934 | 232.764 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 11.642 | 9.596 | 11.551 | 9.783 | 8.949 | 18.582 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.868 | 6.524 | 7.562 | 6.600 | 7.807 | 14.934 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 24.430 | 24.531 | 24.700 | 24.540 | 26.116 | 38.537 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 23.818 | 24.269 | 24.009 | 23.995 | 25.278 | 37.721 | 45.947 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 24.030 | 24.245 | 24.385 | 24.115 | 25.252 | 38.076 | 48.378 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 23.813 | 24.022 | 24.370 | 24.176 | 25.313 | 33.860 | 48.348 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 9.200 | 9.166 | 9.336 | 9.087 | 12.906 | 16.178 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 9.083 | 9.027 | 8.989 | 8.769 | 12.278 | 15.514 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 9.046 | 8.869 | 8.873 | 8.759 | 12.231 | 16.377 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 8.464 | 8.562 | 8.569 | 8.530 | 11.978 | 14.908 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 643.533 | 665.047 | 642.589 | 669.252 | 678.705 | 696.924 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 623.604 | 619.769 | 633.278 | 618.972 | 611.611 | 648.171 | 635.706 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 618.785 | 634.897 | 616.763 | 611.199 | 621.587 | 649.053 | 642.741 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 628.790 | 626.021 | 625.654 | 622.043 | 619.711 | 657.702 | 645.744 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 177.476 | 126.005 | 179.849 | 147.655 | 158.676 | 152.360 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 154.978 | 177.501 | 181.426 | 166.594 | 161.598 | 180.134 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 162.225 | 147.912 | 181.369 | 173.487 | 160.861 | 151.157 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 179.128 | 156.003 | 180.140 | 164.931 | 166.425 | 175.237 | — |
