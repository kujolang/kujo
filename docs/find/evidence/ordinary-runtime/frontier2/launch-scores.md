| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 34/36 | 34/36 | 35/36 |
| Synthetic cold | 21/36 | 24/36 | 21/36 | 21/36 |
| Million entries warm | 7/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 34/36 | 35/36 | 35/36 |
| Production cold | 18/36 | 21/36 | 18/36 | 22/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 1/8 | 4/8 | 4/8 | 3/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.348 | 1.306 | 1.288 | 1.285 | 1.369 | 4.377 | — |
| Synthetic warm | kujo-source | all | 1 | 1.007 | 0.978 | 1.028 | 0.975 | 1.162 | 2.514 | 1.337 |
| Synthetic warm | kujo-source | extension | 1 | 1.026 | 0.966 | 0.999 | 0.960 | 1.109 | 2.738 | 1.365 |
| Synthetic warm | kujo-source | regex | 1 | 0.966 | 0.931 | 0.977 | 0.912 | 1.192 | 2.583 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.218 | 1.187 | 1.189 | 1.150 | 1.323 | 3.228 | 1.509 |
| Synthetic warm | kujo-source | sorted | 1 | 2.417 | 2.403 | 2.407 | 2.411 | 2.565 | 3.952 | 2.542 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.951 | 0.926 | 0.957 | 0.928 | 1.157 | 2.206 | 1.224 |
| Synthetic warm | kujo-source | first | 1 | 0.802 | 0.797 | 0.805 | 0.777 | 0.889 | 1.856 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.760 | 0.757 | 0.762 | 0.730 | 0.830 | 1.392 | — |
| Synthetic warm | kujo-source | default | 8 | 1.308 | 1.275 | 1.305 | 1.279 | 1.710 | 5.542 | — |
| Synthetic warm | kujo-source | all | 8 | 0.997 | 0.963 | 1.022 | 0.976 | 1.421 | 3.884 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.054 | 1.005 | 1.052 | 0.974 | 1.458 | 4.212 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.968 | 0.936 | 0.974 | 0.908 | 1.538 | 4.039 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.635 | 1.668 | 1.663 | 1.652 | 1.592 | 4.612 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.481 | 2.448 | 2.512 | 2.430 | 3.000 | 5.820 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.998 | 0.973 | 0.994 | 0.956 | 1.570 | 4.095 | — |
| Synthetic warm | kujo-source | first | 8 | 0.856 | 0.784 | 0.834 | 0.784 | 0.933 | 3.216 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.751 | 0.782 | 0.761 | 0.733 | 0.816 | 1.417 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.011 | 4.003 | 4.066 | 3.956 | 4.459 | 9.976 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.839 | 13.661 | 13.790 | 13.670 | 15.071 | 25.914 | 20.500 |
| Synthetic warm | generated-30000 | extension | 1 | 12.869 | 12.981 | 13.256 | 12.955 | 13.851 | 24.315 | 25.468 |
| Synthetic warm | generated-30000 | regex | 1 | 12.906 | 13.047 | 13.151 | 12.938 | 15.019 | 25.010 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 56.652 | 56.793 | 56.717 | 56.169 | 61.536 | 128.369 | 67.507 |
| Synthetic warm | generated-30000 | sorted | 1 | 21.129 | 21.339 | 21.286 | 21.201 | 22.913 | 32.558 | 26.652 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.431 | 12.397 | 12.457 | 12.372 | 14.235 | 21.271 | 22.307 |
| Synthetic warm | generated-30000 | first | 1 | 0.816 | 0.779 | 0.814 | 0.805 | 0.872 | 2.026 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.781 | 0.736 | 0.756 | 0.741 | 0.841 | 1.401 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.876 | 2.877 | 2.861 | 2.800 | 2.873 | 7.745 | — |
| Synthetic warm | generated-30000 | all | 8 | 6.214 | 6.209 | 6.572 | 6.289 | 7.318 | 14.820 | — |
| Synthetic warm | generated-30000 | extension | 8 | 6.059 | 5.704 | 5.949 | 5.815 | 6.291 | 14.016 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.829 | 6.394 | 5.805 | 5.716 | 6.900 | 14.362 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 18.319 | 18.416 | 18.241 | 18.199 | 21.732 | 42.378 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.758 | 14.987 | 15.980 | 14.873 | 15.942 | 22.719 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.662 | 5.534 | 5.395 | 5.374 | 6.209 | 10.937 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.816 | 0.831 | 0.799 | 0.777 | 0.881 | 4.251 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.767 | 0.761 | 0.757 | 0.763 | 0.841 | 1.468 | — |
| Synthetic cold | kujo-source | default | 1 | 12.057 | 29.748 | 11.978 | 27.797 | 21.953 | 23.537 | — |
| Synthetic cold | kujo-source | all | 1 | 10.694 | 7.471 | 9.560 | 7.291 | 106.390 | 128.686 | 9.744 |
| Synthetic cold | kujo-source | extension | 1 | 9.104 | 8.783 | 13.028 | 33.687 | 10.958 | 30.295 | 10.238 |
| Synthetic cold | kujo-source | regex | 1 | 14.771 | 7.652 | 33.683 | 19.270 | 12.312 | 63.598 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.541 | 8.690 | 21.107 | 8.496 | 10.492 | 19.387 | 22.925 |
| Synthetic cold | kujo-source | sorted | 1 | 12.995 | 13.407 | 23.534 | 12.642 | 17.442 | 21.847 | 18.709 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.837 | 7.907 | 10.041 | 8.645 | 9.464 | 20.336 | 11.425 |
| Synthetic cold | kujo-source | first | 1 | 6.148 | 5.040 | 5.845 | 5.005 | 33.543 | 13.422 | — |
| Synthetic cold | kujo-source | startup | 1 | 4.342 | 5.297 | 4.861 | 4.925 | 12.988 | 15.567 | — |
| Synthetic cold | kujo-source | default | 8 | 14.234 | 9.252 | 10.296 | 20.908 | 10.918 | 50.286 | — |
| Synthetic cold | kujo-source | all | 8 | 8.811 | 6.917 | 7.341 | 6.423 | 8.466 | 16.629 | — |
| Synthetic cold | kujo-source | extension | 8 | 7.800 | 15.860 | 7.875 | 9.923 | 43.784 | 32.724 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.787 | 6.960 | 8.397 | 6.360 | 9.239 | 17.502 | — |
| Synthetic cold | kujo-source | metadata | 8 | 8.643 | 7.253 | 8.399 | 22.325 | 20.840 | 18.719 | — |
| Synthetic cold | kujo-source | sorted | 8 | 47.116 | 35.725 | 56.550 | 42.272 | 12.973 | 38.863 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 37.693 | 6.890 | 8.088 | 7.483 | 8.783 | 37.784 | — |
| Synthetic cold | kujo-source | first | 8 | 6.062 | 5.843 | 6.565 | 5.373 | 7.025 | 31.106 | — |
| Synthetic cold | kujo-source | startup | 8 | 4.820 | 4.050 | 5.189 | 4.717 | 12.859 | 35.226 | — |
| Synthetic cold | generated-30000 | default | 1 | 78.962 | 62.337 | 51.107 | 125.960 | 61.478 | 81.670 | — |
| Synthetic cold | generated-30000 | all | 1 | 120.967 | 124.895 | 231.983 | 189.617 | 119.002 | 152.300 | 402.946 |
| Synthetic cold | generated-30000 | extension | 1 | 187.882 | 123.325 | 108.978 | 111.462 | 108.819 | 197.647 | 211.530 |
| Synthetic cold | generated-30000 | regex | 1 | 252.087 | 168.482 | 164.303 | 129.693 | 146.838 | 404.862 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 514.183 | 602.135 | 433.726 | 570.710 | 743.290 | 694.727 | 547.948 |
| Synthetic cold | generated-30000 | sorted | 1 | 176.545 | 248.908 | 202.451 | 282.463 | 161.056 | 196.057 | 180.688 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 333.678 | 467.061 | 115.576 | 126.223 | 148.863 | 193.712 | 255.809 |
| Synthetic cold | generated-30000 | first | 1 | 17.540 | 8.714 | 7.838 | 5.105 | 7.979 | 123.264 | — |
| Synthetic cold | generated-30000 | startup | 1 | 4.951 | 4.506 | 5.248 | 128.367 | 6.514 | 10.765 | — |
| Synthetic cold | generated-30000 | default | 8 | 32.403 | 31.683 | 181.772 | 218.442 | 32.788 | 99.450 | — |
| Synthetic cold | generated-30000 | all | 8 | 52.423 | 27.205 | 66.585 | 72.988 | 95.990 | 44.787 | — |
| Synthetic cold | generated-30000 | extension | 8 | 34.310 | 28.071 | 38.218 | 91.028 | 36.911 | 55.550 | — |
| Synthetic cold | generated-30000 | regex | 8 | 37.946 | 64.228 | 60.684 | 62.645 | 30.944 | 81.039 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 97.917 | 143.324 | 110.170 | 92.383 | 138.047 | 170.944 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 126.176 | 49.656 | 84.237 | 61.267 | 50.521 | 56.888 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 29.160 | 38.760 | 44.726 | 28.066 | 32.415 | 42.135 | — |
| Synthetic cold | generated-30000 | first | 8 | 14.300 | 4.610 | 5.712 | 4.818 | 19.185 | 18.479 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.026 | 3.880 | 4.350 | 4.389 | 6.221 | 10.945 | — |
| Million entries warm | generated-1000000 | default | 1 | 181.918 | 86.770 | 86.686 | 86.746 | 97.449 | 211.848 | — |
| Million entries warm | generated-1000000 | all | 1 | 545.281 | 575.273 | 577.074 | 578.425 | 619.050 | 891.408 | 751.308 |
| Million entries warm | generated-1000000 | extension | 1 | 388.853 | 385.639 | 385.386 | 387.938 | 410.092 | 695.394 | 767.832 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 371.737 | 372.076 | 372.563 | 371.854 | 423.358 | 589.932 | 674.115 |
| Million entries warm | generated-1000000 | default | 8 | 32.188 | 32.183 | 32.470 | 32.113 | 37.413 | 81.321 | — |
| Million entries warm | generated-1000000 | all | 8 | 314.338 | 315.881 | 313.451 | 313.885 | 334.689 | 424.240 | — |
| Million entries warm | generated-1000000 | extension | 8 | 133.775 | 133.768 | 134.033 | 133.202 | 149.132 | 237.510 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 127.582 | 128.093 | 128.219 | 128.007 | 149.393 | 209.315 | — |
| Production warm | linux-6.12 | default | 1 | 66.473 | 66.491 | 66.093 | 66.501 | 71.227 | 117.879 | — |
| Production warm | linux-6.12 | all | 1 | 62.176 | 62.063 | 61.943 | 61.934 | 67.388 | 108.487 | 112.966 |
| Production warm | linux-6.12 | extension | 1 | 59.805 | 59.526 | 59.771 | 59.690 | 63.286 | 93.014 | 128.166 |
| Production warm | linux-6.12 | regex | 1 | 58.896 | 58.717 | 59.414 | 59.353 | 66.985 | 94.291 | — |
| Production warm | linux-6.12 | metadata | 1 | 189.577 | 189.320 | 189.864 | 190.808 | 206.042 | 416.354 | 255.589 |
| Production warm | linux-6.12 | sorted | 1 | 79.391 | 79.332 | 79.855 | 79.658 | 85.666 | 139.366 | 129.812 |
| Production warm | linux-6.12 | traversal-only | 1 | 61.186 | 59.929 | 59.322 | 59.278 | 66.208 | 91.419 | 122.181 |
| Production warm | linux-6.12 | first | 1 | 0.977 | 1.085 | 0.839 | 0.783 | 0.999 | 2.462 | — |
| Production warm | linux-6.12 | startup | 1 | 0.796 | 0.768 | 0.774 | 0.734 | 0.841 | 1.428 | — |
| Production warm | linux-6.12 | default | 8 | 24.190 | 24.084 | 24.595 | 23.932 | 27.403 | 45.199 | — |
| Production warm | linux-6.12 | all | 8 | 22.436 | 22.488 | 22.456 | 22.270 | 25.382 | 40.803 | — |
| Production warm | linux-6.12 | extension | 8 | 20.684 | 20.760 | 21.148 | 20.998 | 24.218 | 36.368 | — |
| Production warm | linux-6.12 | regex | 8 | 20.639 | 20.721 | 20.773 | 20.901 | 24.767 | 37.605 | — |
| Production warm | linux-6.12 | metadata | 8 | 59.838 | 60.131 | 59.746 | 60.110 | 70.652 | 134.213 | — |
| Production warm | linux-6.12 | sorted | 8 | 44.350 | 45.518 | 46.832 | 45.039 | 50.356 | 60.070 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 20.943 | 20.921 | 20.672 | 20.506 | 24.088 | 34.608 | — |
| Production warm | linux-6.12 | first | 8 | 0.818 | 0.804 | 0.824 | 0.795 | 0.896 | 2.543 | — |
| Production warm | linux-6.12 | startup | 8 | 0.737 | 0.734 | 0.764 | 0.735 | 0.804 | 1.367 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 56.664 | 57.092 | 56.411 | 56.933 | 53.374 | 81.470 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 41.049 | 40.919 | 40.993 | 40.748 | 43.141 | 65.807 | 82.529 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 39.428 | 39.689 | 39.829 | 39.696 | 41.140 | 57.631 | 89.142 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 38.299 | 38.311 | 38.282 | 38.595 | 41.705 | 57.914 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 80.098 | 80.614 | 80.186 | 80.202 | 85.721 | 167.348 | 126.706 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 48.315 | 48.267 | 48.691 | 47.766 | 50.389 | 84.919 | 88.555 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 38.917 | 39.467 | 39.523 | 39.326 | 41.739 | 56.281 | 86.336 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.821 | 0.766 | 0.794 | 0.775 | 0.881 | 1.957 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.778 | 0.743 | 0.758 | 0.748 | 0.808 | 1.400 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 20.420 | 20.962 | 20.502 | 20.736 | 20.974 | 33.272 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 15.221 | 15.159 | 15.322 | 14.792 | 17.086 | 25.841 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 13.775 | 13.880 | 13.033 | 13.035 | 15.343 | 22.761 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 13.348 | 13.067 | 13.479 | 13.451 | 15.860 | 22.611 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 26.783 | 27.035 | 26.942 | 27.254 | 30.521 | 55.258 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 23.231 | 22.670 | 22.737 | 22.782 | 25.161 | 31.808 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 12.997 | 13.168 | 12.819 | 12.808 | 14.989 | 21.813 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.789 | 0.795 | 0.819 | 0.773 | 0.882 | 2.569 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.765 | 0.751 | 0.756 | 0.755 | 0.828 | 1.397 | — |
| Production cold | linux-6.12 | default | 1 | 3869.635 | 2408.795 | 3001.744 | 2244.880 | 3451.764 | 3786.687 | — |
| Production cold | linux-6.12 | all | 1 | 3464.393 | 2023.772 | 2852.553 | 1852.966 | 2829.210 | 2656.477 | 3240.498 |
| Production cold | linux-6.12 | extension | 1 | 1751.483 | 1550.312 | 1856.928 | 1299.230 | 1559.834 | 1861.679 | 1709.316 |
| Production cold | linux-6.12 | regex | 1 | 2307.200 | 2213.571 | 1943.596 | 1896.172 | 2071.614 | 1993.424 | — |
| Production cold | linux-6.12 | metadata | 1 | 3079.335 | 3033.597 | 2898.321 | 2866.507 | 2338.413 | 3462.423 | 3035.427 |
| Production cold | linux-6.12 | sorted | 1 | 1556.120 | 1814.138 | 1613.481 | 1972.640 | 3120.956 | 2028.424 | 2052.872 |
| Production cold | linux-6.12 | traversal-only | 1 | 2622.140 | 3005.204 | 2338.303 | 2595.148 | 1821.804 | 2820.353 | 2335.835 |
| Production cold | linux-6.12 | first | 1 | 5.865 | 5.009 | 6.240 | 5.269 | 7.620 | 15.357 | — |
| Production cold | linux-6.12 | startup | 1 | 4.997 | 4.091 | 4.697 | 4.308 | 6.324 | 11.018 | — |
| Production cold | linux-6.12 | default | 8 | 398.401 | 307.767 | 507.613 | 245.053 | 305.778 | 551.843 | — |
| Production cold | linux-6.12 | all | 8 | 223.506 | 283.697 | 141.968 | 330.507 | 272.083 | 425.660 | — |
| Production cold | linux-6.12 | extension | 8 | 420.251 | 278.831 | 303.801 | 264.909 | 260.571 | 659.591 | — |
| Production cold | linux-6.12 | regex | 8 | 579.292 | 533.866 | 326.987 | 204.060 | 309.892 | 738.434 | — |
| Production cold | linux-6.12 | metadata | 8 | 495.151 | 481.947 | 408.098 | 608.141 | 479.884 | 885.127 | — |
| Production cold | linux-6.12 | sorted | 8 | 479.274 | 415.317 | 379.387 | 479.069 | 305.899 | 346.901 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 426.329 | 280.834 | 227.275 | 364.464 | 411.986 | 439.968 | — |
| Production cold | linux-6.12 | first | 8 | 5.814 | 5.021 | 6.218 | 4.987 | 6.901 | 16.401 | — |
| Production cold | linux-6.12 | startup | 8 | 4.943 | 4.875 | 4.420 | 4.157 | 11.699 | 12.024 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1351.500 | 1194.923 | 1410.053 | 1343.792 | 1356.932 | 1578.433 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 1653.738 | 2239.299 | 2452.556 | 2871.330 | 1911.965 | 2305.679 | 2568.214 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 1698.588 | 1396.322 | 2100.315 | 1838.586 | 1503.909 | 1390.708 | 1784.616 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1740.065 | 1909.031 | 2702.921 | 2158.974 | 2594.223 | 2763.716 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 3821.760 | 2253.437 | 2273.690 | 2959.200 | 2491.116 | 2273.726 | 2912.168 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 1582.121 | 2370.728 | 2073.686 | 1510.521 | 1698.546 | 2086.662 | 2462.362 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1679.682 | 1352.055 | 2682.643 | 1862.763 | 1303.032 | 1605.165 | 1591.090 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 6.878 | 5.419 | 6.699 | 5.199 | 10.038 | 29.042 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.647 | 4.487 | 4.981 | 4.989 | 7.434 | 25.309 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 333.521 | 324.345 | 596.313 | 244.788 | 534.241 | 335.175 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 383.971 | 436.487 | 263.658 | 284.001 | 242.098 | 305.422 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 262.174 | 309.032 | 288.999 | 335.310 | 182.792 | 239.330 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 213.146 | 217.265 | 243.387 | 347.282 | 292.867 | 293.341 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 212.824 | 223.296 | 280.793 | 236.813 | 197.815 | 301.645 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 190.253 | 194.660 | 193.122 | 202.228 | 212.450 | 277.385 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 127.759 | 241.781 | 230.408 | 223.030 | 249.456 | 232.770 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.171 | 5.088 | 7.110 | 5.228 | 7.326 | 15.735 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 4.946 | 4.546 | 4.935 | 4.757 | 30.947 | 14.758 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 27.704 | 27.947 | 27.894 | 27.823 | 31.270 | 47.218 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 27.210 | 27.221 | 27.387 | 27.262 | 29.883 | 45.655 | 59.645 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 27.056 | 27.279 | 27.075 | 26.887 | 30.312 | 47.575 | 63.328 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 26.526 | 26.410 | 26.355 | 26.408 | 29.892 | 39.764 | 61.291 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.383 | 10.783 | 10.659 | 10.659 | 16.349 | 20.246 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 10.491 | 10.617 | 10.599 | 10.641 | 15.521 | 19.066 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 10.557 | 10.653 | 10.452 | 10.460 | 15.566 | 19.924 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 9.775 | 9.695 | 9.662 | 9.693 | 14.856 | 16.980 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 1151.588 | 1808.867 | 1007.786 | 1184.200 | 1038.675 | 1500.120 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 1422.933 | 1579.578 | 1518.342 | 1581.005 | 1364.765 | 1321.000 | 1675.041 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 2212.122 | 1316.995 | 1272.202 | 1745.224 | 1161.676 | 1706.599 | 2025.208 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 1947.939 | 1363.057 | 1448.987 | 1122.284 | 1824.761 | 1620.677 | 1465.612 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 164.313 | 115.068 | 141.154 | 180.905 | 159.245 | 172.640 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 158.895 | 136.336 | 146.600 | 176.575 | 146.247 | 175.747 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 200.670 | 468.055 | 246.433 | 158.784 | 229.734 | 289.837 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 202.408 | 165.522 | 168.679 | 181.746 | 199.429 | 158.690 | — |
