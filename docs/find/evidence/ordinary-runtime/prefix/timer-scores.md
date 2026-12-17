| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 36/36 | 35/36 | 36/36 |
| Synthetic cold | 21/36 | 29/36 | 20/36 | 29/36 |
| Million entries warm | 8/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 34/36 | 36/36 |
| Production cold | 28/36 | 27/36 | 25/36 | 30/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 8/8 | 8/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.080 | 1.064 | 1.044 | 0.982 | 1.064 | 3.594 | — |
| Synthetic warm | kujo-source | all | 1 | 0.826 | 0.788 | 0.815 | 0.771 | 0.884 | 2.022 | 0.979 |
| Synthetic warm | kujo-source | extension | 1 | 0.799 | 0.776 | 0.786 | 0.765 | 0.841 | 2.220 | 1.011 |
| Synthetic warm | kujo-source | regex | 1 | 0.775 | 0.713 | 0.759 | 0.718 | 0.873 | 2.006 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.897 | 0.836 | 0.862 | 0.819 | 0.978 | 2.390 | 1.018 |
| Synthetic warm | kujo-source | sorted | 1 | 1.932 | 1.933 | 1.943 | 1.963 | 2.044 | 3.139 | 2.013 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.758 | 0.768 | 0.766 | 0.720 | 0.905 | 1.776 | 0.876 |
| Synthetic warm | kujo-source | first | 1 | 0.675 | 0.623 | 0.645 | 0.631 | 0.685 | 1.552 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.612 | 0.600 | 0.636 | 0.642 | 0.655 | 1.056 | — |
| Synthetic warm | kujo-source | default | 8 | 1.066 | 1.066 | 1.072 | 1.035 | 1.429 | 5.998 | — |
| Synthetic warm | kujo-source | all | 8 | 0.810 | 0.778 | 0.809 | 0.769 | 1.242 | 3.422 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.838 | 0.766 | 0.823 | 0.782 | 1.283 | 3.675 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.785 | 0.762 | 0.770 | 0.695 | 1.226 | 4.232 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.902 | 0.846 | 0.919 | 0.833 | 1.282 | 3.922 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.995 | 1.985 | 2.006 | 1.985 | 2.440 | 4.560 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.800 | 0.793 | 0.804 | 0.737 | 1.230 | 4.221 | — |
| Synthetic warm | kujo-source | first | 8 | 0.696 | 0.660 | 0.716 | 0.631 | 0.719 | 2.829 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.610 | 0.608 | 0.611 | 0.588 | 0.628 | 1.037 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.536 | 2.523 | 2.573 | 2.482 | 2.836 | 8.069 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.290 | 8.307 | 8.490 | 8.348 | 9.404 | 19.385 | 11.832 |
| Synthetic warm | generated-30000 | extension | 1 | 7.967 | 7.893 | 7.902 | 7.808 | 8.607 | 17.850 | 17.551 |
| Synthetic warm | generated-30000 | regex | 1 | 7.931 | 7.825 | 7.830 | 7.738 | 9.250 | 18.986 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 39.143 | 39.075 | 38.735 | 39.042 | 40.946 | 63.717 | 41.760 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.954 | 14.892 | 15.151 | 14.989 | 16.150 | 25.703 | 17.030 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.375 | 7.360 | 7.408 | 7.277 | 8.500 | 14.909 | 14.586 |
| Synthetic warm | generated-30000 | first | 1 | 0.673 | 0.651 | 0.670 | 0.659 | 0.680 | 1.782 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.651 | 0.632 | 0.679 | 0.616 | 0.663 | 1.099 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.191 | 2.335 | 2.279 | 2.139 | 2.540 | 7.326 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.778 | 4.714 | 4.958 | 4.641 | 5.188 | 11.294 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.313 | 4.184 | 4.288 | 4.222 | 4.612 | 10.247 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.450 | 4.613 | 4.446 | 4.284 | 5.494 | 11.939 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 12.297 | 12.439 | 12.723 | 12.711 | 14.968 | 24.843 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.245 | 11.525 | 11.547 | 11.253 | 11.753 | 16.824 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.943 | 3.818 | 4.121 | 4.107 | 4.534 | 9.673 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.700 | 0.647 | 0.693 | 0.631 | 0.750 | 3.575 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.663 | 0.663 | 0.652 | 0.613 | 0.679 | 1.150 | — |
| Synthetic cold | kujo-source | default | 1 | 12.063 | 10.619 | 11.104 | 10.624 | 11.006 | 19.492 | — |
| Synthetic cold | kujo-source | all | 1 | 9.303 | 8.486 | 8.181 | 7.413 | 9.917 | 16.087 | 17.693 |
| Synthetic cold | kujo-source | extension | 1 | 9.860 | 9.060 | 9.629 | 8.859 | 9.767 | 16.873 | 19.340 |
| Synthetic cold | kujo-source | regex | 1 | 9.348 | 8.697 | 9.772 | 8.982 | 9.908 | 17.077 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.916 | 9.210 | 10.025 | 9.412 | 10.335 | 17.119 | 18.753 |
| Synthetic cold | kujo-source | sorted | 1 | 33.322 | 33.151 | 34.121 | 33.529 | 33.368 | 33.897 | 32.632 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.394 | 9.894 | 10.457 | 9.621 | 10.985 | 17.087 | 19.780 |
| Synthetic cold | kujo-source | first | 1 | 8.414 | 7.481 | 8.717 | 7.636 | 8.853 | 14.489 | — |
| Synthetic cold | kujo-source | startup | 1 | 7.359 | 7.006 | 7.167 | 7.136 | 8.194 | 12.813 | — |
| Synthetic cold | kujo-source | default | 8 | 14.256 | 13.326 | 14.617 | 13.617 | 12.853 | 24.338 | — |
| Synthetic cold | kujo-source | all | 8 | 9.771 | 8.971 | 9.786 | 9.028 | 9.897 | 17.263 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.114 | 9.097 | 10.033 | 9.434 | 10.026 | 19.250 | — |
| Synthetic cold | kujo-source | regex | 8 | 10.091 | 9.115 | 10.388 | 9.580 | 9.998 | 19.288 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.213 | 9.532 | 10.425 | 9.826 | 10.210 | 18.683 | — |
| Synthetic cold | kujo-source | sorted | 8 | 34.956 | 34.172 | 33.218 | 34.279 | 33.803 | 34.242 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.335 | 9.728 | 11.773 | 10.188 | 10.214 | 17.275 | — |
| Synthetic cold | kujo-source | first | 8 | 8.968 | 7.461 | 8.392 | 7.546 | 9.105 | 15.892 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.627 | 6.976 | 7.561 | 6.850 | 7.950 | 13.175 | — |
| Synthetic cold | generated-30000 | default | 1 | 36.274 | 33.475 | 35.056 | 34.403 | 34.759 | 47.242 | — |
| Synthetic cold | generated-30000 | all | 1 | 69.949 | 67.866 | 66.646 | 65.022 | 67.553 | 87.411 | 82.469 |
| Synthetic cold | generated-30000 | extension | 1 | 67.841 | 66.790 | 67.220 | 66.342 | 70.416 | 82.718 | 85.236 |
| Synthetic cold | generated-30000 | regex | 1 | 66.207 | 62.819 | 66.880 | 66.218 | 66.389 | 80.344 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 146.319 | 141.785 | 140.923 | 137.607 | 139.487 | 175.232 | 153.698 |
| Synthetic cold | generated-30000 | sorted | 1 | 88.156 | 90.096 | 89.266 | 86.664 | 88.212 | 97.311 | 87.771 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 63.831 | 63.486 | 64.174 | 69.038 | 66.205 | 79.733 | 83.173 |
| Synthetic cold | generated-30000 | first | 1 | 7.429 | 6.865 | 7.653 | 7.029 | 8.396 | 14.403 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.750 | 6.538 | 6.601 | 6.259 | 7.501 | 11.893 | — |
| Synthetic cold | generated-30000 | default | 8 | 18.648 | 17.765 | 18.999 | 19.038 | 17.815 | 29.275 | — |
| Synthetic cold | generated-30000 | all | 8 | 18.618 | 18.163 | 18.686 | 18.053 | 18.540 | 29.654 | — |
| Synthetic cold | generated-30000 | extension | 8 | 18.594 | 18.218 | 18.584 | 18.287 | 18.062 | 30.971 | — |
| Synthetic cold | generated-30000 | regex | 8 | 18.579 | 18.026 | 18.954 | 18.119 | 18.699 | 30.471 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 46.800 | 46.575 | 47.041 | 46.800 | 49.777 | 65.018 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 42.491 | 42.359 | 42.009 | 42.320 | 43.426 | 50.282 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 18.387 | 18.298 | 18.575 | 18.306 | 18.149 | 27.433 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.543 | 6.736 | 7.590 | 6.763 | 9.230 | 14.974 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.632 | 6.864 | 6.816 | 6.311 | 7.597 | 11.920 | — |
| Million entries warm | generated-1000000 | default | 1 | 54.254 | 54.218 | 54.372 | 54.314 | 61.364 | 176.575 | — |
| Million entries warm | generated-1000000 | all | 1 | 239.970 | 239.772 | 240.911 | 240.539 | 273.513 | 537.337 | 339.748 |
| Million entries warm | generated-1000000 | extension | 1 | 226.714 | 227.047 | 228.243 | 227.157 | 246.065 | 488.534 | 528.453 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 216.420 | 217.025 | 216.289 | 217.281 | 244.018 | 400.932 | 441.536 |
| Million entries warm | generated-1000000 | default | 8 | 24.165 | 24.407 | 24.386 | 24.101 | 28.513 | 79.002 | — |
| Million entries warm | generated-1000000 | all | 8 | 219.140 | 221.300 | 106.753 | 104.345 | 219.737 | 221.448 | — |
| Million entries warm | generated-1000000 | extension | 8 | 93.655 | 94.863 | 94.890 | 93.725 | 106.180 | 193.665 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 87.494 | 87.752 | 87.611 | 89.326 | 105.532 | 161.249 | — |
| Production warm | linux-6.12 | default | 1 | 38.753 | 38.340 | 39.012 | 38.372 | 41.817 | 85.212 | — |
| Production warm | linux-6.12 | all | 1 | 34.567 | 34.411 | 35.208 | 35.088 | 39.237 | 77.291 | 55.341 |
| Production warm | linux-6.12 | extension | 1 | 33.541 | 33.704 | 34.304 | 33.839 | 35.619 | 59.208 | 72.200 |
| Production warm | linux-6.12 | regex | 1 | 33.982 | 34.160 | 34.510 | 34.417 | 39.831 | 61.496 | — |
| Production warm | linux-6.12 | metadata | 1 | 117.685 | 117.176 | 117.211 | 117.632 | 123.986 | 222.834 | 138.182 |
| Production warm | linux-6.12 | sorted | 1 | 50.271 | 50.274 | 49.553 | 50.236 | 54.365 | 91.100 | 67.550 |
| Production warm | linux-6.12 | traversal-only | 1 | 28.401 | 28.132 | 28.023 | 27.941 | 32.687 | 52.023 | 60.218 |
| Production warm | linux-6.12 | first | 1 | 0.644 | 0.622 | 0.646 | 0.619 | 0.654 | 1.422 | — |
| Production warm | linux-6.12 | startup | 1 | 0.617 | 0.606 | 0.610 | 0.625 | 0.632 | 1.005 | — |
| Production warm | linux-6.12 | default | 8 | 14.200 | 14.306 | 14.203 | 14.228 | 16.311 | 32.464 | — |
| Production warm | linux-6.12 | all | 8 | 13.097 | 13.128 | 12.900 | 12.833 | 15.111 | 27.884 | — |
| Production warm | linux-6.12 | extension | 8 | 11.670 | 11.678 | 11.653 | 11.615 | 13.470 | 25.087 | — |
| Production warm | linux-6.12 | regex | 8 | 11.668 | 11.647 | 11.723 | 11.693 | 14.457 | 26.512 | — |
| Production warm | linux-6.12 | metadata | 8 | 29.828 | 29.963 | 29.638 | 29.747 | 33.219 | 64.236 | — |
| Production warm | linux-6.12 | sorted | 8 | 30.109 | 29.740 | 28.795 | 29.215 | 31.733 | 41.229 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.905 | 11.635 | 11.619 | 11.656 | 14.323 | 23.532 | — |
| Production warm | linux-6.12 | first | 8 | 0.634 | 0.618 | 0.643 | 0.600 | 0.688 | 2.630 | — |
| Production warm | linux-6.12 | startup | 8 | 0.629 | 0.610 | 0.634 | 0.621 | 0.647 | 1.008 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 25.443 | 25.418 | 25.475 | 25.367 | 26.295 | 49.607 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 17.183 | 17.188 | 17.159 | 17.113 | 18.185 | 35.363 | 30.717 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.916 | 16.806 | 17.293 | 16.890 | 17.188 | 28.284 | 38.079 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 17.090 | 16.689 | 16.638 | 16.503 | 19.002 | 28.870 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 30.008 | 29.777 | 28.664 | 28.670 | 31.225 | 72.926 | 42.714 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 22.908 | 22.976 | 22.874 | 22.860 | 23.890 | 39.419 | 35.022 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.429 | 16.345 | 16.361 | 16.374 | 17.649 | 26.562 | 34.643 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.623 | 0.607 | 0.631 | 0.603 | 0.655 | 1.420 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.620 | 0.611 | 0.617 | 0.587 | 0.626 | 1.005 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.372 | 12.436 | 12.400 | 12.371 | 12.700 | 25.111 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.192 | 8.277 | 8.181 | 8.251 | 9.152 | 15.530 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.261 | 8.429 | 8.756 | 8.364 | 10.238 | 16.461 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.572 | 7.986 | 7.714 | 8.155 | 9.209 | 16.033 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 12.860 | 12.808 | 12.774 | 12.827 | 14.437 | 27.755 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.812 | 14.949 | 14.974 | 14.291 | 15.569 | 21.245 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.448 | 7.498 | 7.534 | 7.395 | 8.407 | 14.324 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.622 | 0.608 | 0.627 | 0.609 | 0.660 | 2.680 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.623 | 0.602 | 0.634 | 0.603 | 0.628 | 0.996 | — |
| Production cold | linux-6.12 | default | 1 | 502.851 | 489.090 | 509.904 | 498.277 | 507.359 | 590.912 | — |
| Production cold | linux-6.12 | all | 1 | 508.984 | 500.812 | 490.531 | 492.098 | 509.746 | 537.874 | 529.112 |
| Production cold | linux-6.12 | extension | 1 | 494.355 | 491.925 | 482.445 | 490.829 | 495.720 | 524.604 | 553.904 |
| Production cold | linux-6.12 | regex | 1 | 481.236 | 480.260 | 489.962 | 481.504 | 482.547 | 531.473 | — |
| Production cold | linux-6.12 | metadata | 1 | 674.666 | 663.320 | 698.836 | 679.179 | 707.184 | 843.553 | 715.673 |
| Production cold | linux-6.12 | sorted | 1 | 522.796 | 542.629 | 541.619 | 523.771 | 523.115 | 569.096 | 548.273 |
| Production cold | linux-6.12 | traversal-only | 1 | 493.405 | 502.338 | 494.196 | 501.657 | 509.232 | 528.492 | 564.941 |
| Production cold | linux-6.12 | first | 1 | 7.746 | 6.968 | 7.455 | 7.018 | 8.169 | 13.459 | — |
| Production cold | linux-6.12 | startup | 1 | 6.625 | 6.506 | 7.114 | 6.573 | 7.693 | 11.820 | — |
| Production cold | linux-6.12 | default | 8 | 86.510 | 85.628 | 86.546 | 85.521 | 87.786 | 113.956 | — |
| Production cold | linux-6.12 | all | 8 | 85.429 | 84.546 | 84.717 | 83.846 | 84.922 | 101.372 | — |
| Production cold | linux-6.12 | extension | 8 | 84.402 | 85.032 | 83.669 | 84.752 | 83.397 | 98.631 | — |
| Production cold | linux-6.12 | regex | 8 | 85.571 | 85.805 | 84.048 | 83.793 | 84.840 | 102.221 | — |
| Production cold | linux-6.12 | metadata | 8 | 141.079 | 139.216 | 140.837 | 141.813 | 144.273 | 191.101 | — |
| Production cold | linux-6.12 | sorted | 8 | 109.551 | 108.106 | 108.775 | 108.493 | 111.435 | 127.056 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 84.039 | 82.820 | 84.757 | 84.358 | 84.175 | 97.688 | — |
| Production cold | linux-6.12 | first | 8 | 7.480 | 6.916 | 7.538 | 6.922 | 8.158 | 14.443 | — |
| Production cold | linux-6.12 | startup | 8 | 6.878 | 6.344 | 7.428 | 6.453 | 7.719 | 11.917 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 456.752 | 457.222 | 465.156 | 462.793 | 456.474 | 479.767 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 441.077 | 443.800 | 443.423 | 439.485 | 434.416 | 457.818 | 459.748 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 439.323 | 439.037 | 439.290 | 435.419 | 435.704 | 447.880 | 467.266 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 444.002 | 433.005 | 437.540 | 436.611 | 445.023 | 458.973 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 492.906 | 492.418 | 492.191 | 479.010 | 495.243 | 544.320 | 516.757 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 446.289 | 452.810 | 465.126 | 463.561 | 451.375 | 474.214 | 463.850 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 462.813 | 468.452 | 442.315 | 433.577 | 442.641 | 466.364 | 488.094 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.874 | 7.067 | 7.765 | 7.049 | 8.476 | 14.148 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.860 | 6.876 | 7.088 | 6.746 | 7.833 | 12.190 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 81.714 | 80.522 | 80.986 | 80.114 | 80.120 | 95.475 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 72.726 | 72.563 | 72.771 | 72.460 | 74.124 | 84.342 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 71.734 | 70.641 | 72.361 | 72.146 | 73.683 | 82.439 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 72.434 | 71.436 | 72.583 | 71.047 | 73.623 | 83.036 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 83.630 | 82.808 | 83.652 | 83.389 | 85.329 | 105.957 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 94.336 | 93.399 | 92.569 | 88.979 | 94.386 | 104.370 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 71.977 | 72.242 | 73.116 | 71.620 | 73.029 | 81.941 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.748 | 7.131 | 7.511 | 7.040 | 7.938 | 14.741 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.940 | 6.667 | 6.921 | 6.704 | 7.682 | 11.908 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 14.432 | 14.480 | 14.354 | 14.197 | 16.498 | 30.417 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 15.279 | 15.120 | 14.808 | 14.712 | 16.322 | 29.577 | 25.488 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 14.112 | 13.879 | 14.303 | 13.620 | 15.508 | 29.152 | 28.100 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 11.648 | 11.810 | 11.907 | 11.937 | 13.576 | 20.212 | 24.921 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.692 | 6.716 | 6.658 | 6.759 | 9.902 | 13.767 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.471 | 6.582 | 6.566 | 6.482 | 9.284 | 12.934 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.552 | 6.684 | 6.607 | 6.669 | 9.571 | 13.800 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.088 | 6.078 | 6.071 | 6.053 | 9.166 | 12.250 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 393.269 | 400.331 | 393.833 | 403.016 | 428.813 | 429.418 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 391.661 | 397.606 | 398.798 | 389.129 | 403.176 | 421.883 | 414.570 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 409.601 | 391.085 | 390.541 | 397.809 | 397.553 | 417.774 | 425.148 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 402.916 | 393.471 | 396.602 | 392.708 | 404.757 | 410.894 | 426.268 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 63.710 | 62.241 | 62.825 | 62.052 | 69.003 | 78.494 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 61.694 | 60.816 | 61.637 | 60.621 | 65.805 | 73.049 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 62.113 | 60.726 | 61.360 | 60.479 | 65.910 | 75.245 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 61.603 | 61.401 | 61.482 | 61.002 | 65.562 | 72.739 | — |
