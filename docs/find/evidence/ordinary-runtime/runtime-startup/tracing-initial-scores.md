| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 4/36 | 26/36 | 6/36 | 27/36 |
| Synthetic cold | 0/36 | 7/36 | 1/36 | 3/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 23/36 | 35/36 | 25/36 | 34/36 |
| Production cold | 4/36 | 20/36 | 2/36 | 13/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 1/8 | 6/8 | 2/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.719 | 1.005 | 1.712 | 0.997 | 0.947 | 3.238 | — |
| Synthetic warm | kujo-source | all | 1 | 1.389 | 0.755 | 1.364 | 0.736 | 0.748 | 1.741 | 0.867 |
| Synthetic warm | kujo-source | extension | 1 | 1.405 | 0.750 | 1.406 | 0.751 | 0.801 | 1.887 | 0.922 |
| Synthetic warm | kujo-source | regex | 1 | 1.368 | 0.728 | 1.405 | 0.704 | 0.795 | 1.754 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.440 | 0.835 | 1.450 | 0.824 | 0.861 | 2.115 | 0.977 |
| Synthetic warm | kujo-source | sorted | 1 | 2.521 | 1.869 | 2.473 | 1.848 | 1.839 | 2.834 | 1.859 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.349 | 0.699 | 1.325 | 0.740 | 0.801 | 1.570 | 0.855 |
| Synthetic warm | kujo-source | first | 1 | 1.264 | 0.657 | 1.266 | 0.656 | 0.618 | 1.372 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.257 | 0.642 | 1.236 | 0.622 | 0.620 | 0.980 | — |
| Synthetic warm | kujo-source | default | 8 | 2.017 | 1.407 | 2.047 | 1.391 | 1.250 | 5.498 | — |
| Synthetic warm | kujo-source | all | 8 | 1.813 | 1.138 | 1.795 | 1.148 | 1.106 | 3.314 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.785 | 1.074 | 1.865 | 1.175 | 1.143 | 3.339 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.787 | 1.152 | 1.897 | 1.118 | 1.162 | 4.089 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.869 | 1.192 | 1.981 | 1.149 | 1.212 | 4.338 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.906 | 2.219 | 2.875 | 2.316 | 2.234 | 4.272 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.855 | 1.126 | 1.821 | 1.090 | 1.158 | 3.088 | — |
| Synthetic warm | kujo-source | first | 8 | 1.275 | 0.662 | 1.342 | 0.633 | 0.668 | 2.653 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.253 | 0.628 | 1.204 | 0.625 | 0.629 | 0.998 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.224 | 2.464 | 3.149 | 2.458 | 2.630 | 7.566 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.462 | 7.598 | 8.522 | 7.556 | 8.340 | 18.304 | 10.798 |
| Synthetic warm | generated-30000 | extension | 1 | 8.051 | 7.176 | 7.933 | 7.119 | 7.673 | 16.652 | 16.783 |
| Synthetic warm | generated-30000 | regex | 1 | 8.098 | 7.183 | 7.955 | 7.152 | 8.479 | 17.167 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 22.582 | 21.343 | 22.273 | 20.722 | 22.825 | 51.462 | 24.618 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.626 | 13.636 | 14.442 | 13.536 | 14.450 | 23.261 | 15.650 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.619 | 6.774 | 7.530 | 6.767 | 7.808 | 13.719 | 13.969 |
| Synthetic warm | generated-30000 | first | 1 | 1.351 | 0.653 | 1.346 | 0.625 | 0.643 | 1.509 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.244 | 0.639 | 1.266 | 0.624 | 0.625 | 1.068 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.669 | 2.004 | 2.708 | 2.063 | 2.260 | 6.121 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.216 | 4.314 | 5.149 | 4.276 | 4.799 | 10.909 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.980 | 4.078 | 5.042 | 3.937 | 4.368 | 10.189 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.950 | 4.067 | 5.143 | 4.102 | 4.739 | 11.143 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 9.431 | 8.468 | 9.350 | 8.527 | 10.163 | 21.032 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.145 | 10.466 | 10.953 | 10.248 | 10.723 | 15.922 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.620 | 3.656 | 4.500 | 3.676 | 4.533 | 9.142 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.450 | 0.660 | 1.340 | 0.639 | 0.663 | 3.163 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.341 | 0.622 | 1.305 | 0.620 | 0.617 | 0.992 | — |
| Synthetic cold | kujo-source | default | 1 | 26.372 | 14.912 | 23.597 | 14.881 | 11.863 | 19.782 | — |
| Synthetic cold | kujo-source | all | 1 | 18.422 | 9.817 | 18.106 | 9.906 | 8.456 | 13.586 | 14.637 |
| Synthetic cold | kujo-source | extension | 1 | 19.095 | 10.786 | 19.594 | 10.706 | 9.097 | 15.739 | 18.814 |
| Synthetic cold | kujo-source | regex | 1 | 20.390 | 11.473 | 20.480 | 11.135 | 9.181 | 15.544 | — |
| Synthetic cold | kujo-source | metadata | 1 | 20.056 | 10.797 | 19.535 | 11.041 | 9.677 | 16.183 | 19.007 |
| Synthetic cold | kujo-source | sorted | 1 | 32.497 | 31.444 | 32.015 | 33.289 | 32.224 | 31.629 | 30.659 |
| Synthetic cold | kujo-source | traversal-only | 1 | 20.760 | 10.977 | 20.137 | 10.950 | 9.191 | 15.324 | 17.573 |
| Synthetic cold | kujo-source | first | 1 | 18.221 | 9.314 | 18.662 | 9.315 | 7.833 | 12.951 | — |
| Synthetic cold | kujo-source | startup | 1 | 14.442 | 7.529 | 14.364 | 7.856 | 7.766 | 11.673 | — |
| Synthetic cold | kujo-source | default | 8 | 24.580 | 13.824 | 24.458 | 13.910 | 11.789 | 22.514 | — |
| Synthetic cold | kujo-source | all | 8 | 19.339 | 9.666 | 19.295 | 10.075 | 8.905 | 15.341 | — |
| Synthetic cold | kujo-source | extension | 8 | 19.289 | 10.159 | 19.472 | 10.119 | 8.609 | 17.874 | — |
| Synthetic cold | kujo-source | regex | 8 | 20.609 | 10.350 | 19.729 | 11.061 | 8.719 | 17.713 | — |
| Synthetic cold | kujo-source | metadata | 8 | 20.036 | 10.133 | 19.131 | 10.501 | 9.086 | 17.059 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.331 | 32.405 | 32.531 | 32.279 | 32.247 | 32.112 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 19.800 | 10.278 | 19.865 | 10.680 | 8.606 | 16.414 | — |
| Synthetic cold | kujo-source | first | 8 | 18.313 | 9.330 | 18.575 | 9.669 | 7.892 | 14.594 | — |
| Synthetic cold | kujo-source | startup | 8 | 14.444 | 7.795 | 14.460 | 7.852 | 7.729 | 11.851 | — |
| Synthetic cold | generated-30000 | default | 1 | 44.271 | 33.894 | 45.590 | 35.137 | 31.868 | 44.567 | — |
| Synthetic cold | generated-30000 | all | 1 | 73.204 | 65.157 | 78.638 | 67.303 | 65.371 | 79.487 | 78.307 |
| Synthetic cold | generated-30000 | extension | 1 | 75.880 | 63.938 | 74.659 | 67.688 | 65.978 | 78.378 | 83.696 |
| Synthetic cold | generated-30000 | regex | 1 | 77.575 | 66.429 | 75.683 | 67.590 | 67.138 | 80.417 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 142.995 | 138.579 | 150.713 | 139.484 | 140.489 | 177.335 | 152.191 |
| Synthetic cold | generated-30000 | sorted | 1 | 91.077 | 90.214 | 91.609 | 84.853 | 88.936 | 95.992 | 86.831 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 73.854 | 62.832 | 74.056 | 62.076 | 61.121 | 73.247 | 83.014 |
| Synthetic cold | generated-30000 | first | 1 | 17.573 | 8.699 | 17.771 | 9.574 | 7.518 | 13.627 | — |
| Synthetic cold | generated-30000 | startup | 1 | 13.677 | 7.595 | 14.108 | 7.609 | 7.164 | 11.412 | — |
| Synthetic cold | generated-30000 | default | 8 | 28.097 | 17.662 | 27.807 | 18.035 | 15.910 | 26.736 | — |
| Synthetic cold | generated-30000 | all | 8 | 28.963 | 18.751 | 28.594 | 19.592 | 17.952 | 28.093 | — |
| Synthetic cold | generated-30000 | extension | 8 | 28.743 | 19.103 | 28.626 | 19.347 | 17.676 | 29.092 | — |
| Synthetic cold | generated-30000 | regex | 8 | 28.973 | 20.153 | 29.057 | 19.439 | 17.684 | 29.808 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 55.435 | 45.951 | 54.315 | 45.048 | 46.846 | 62.200 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 42.992 | 42.689 | 43.423 | 42.695 | 42.263 | 48.858 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 28.988 | 19.603 | 30.401 | 19.640 | 17.406 | 27.770 | — |
| Synthetic cold | generated-30000 | first | 8 | 18.208 | 8.817 | 18.125 | 9.215 | 7.698 | 15.248 | — |
| Synthetic cold | generated-30000 | startup | 8 | 14.326 | 7.519 | 14.392 | 7.567 | 7.433 | 11.942 | — |
| Million entries warm | generated-1000000 | default | 1 | 53.330 | 53.113 | 54.613 | 53.646 | 59.837 | 174.083 | — |
| Million entries warm | generated-1000000 | all | 1 | 239.401 | 238.842 | 237.555 | 238.445 | 266.748 | 538.986 | 336.611 |
| Million entries warm | generated-1000000 | extension | 1 | 226.464 | 225.334 | 226.232 | 224.989 | 241.881 | 487.928 | 529.470 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 215.791 | 214.789 | 215.485 | 214.950 | 246.679 | 400.849 | 441.665 |
| Million entries warm | generated-1000000 | default | 8 | 25.772 | 22.949 | 26.326 | 24.325 | 32.111 | 78.951 | — |
| Million entries warm | generated-1000000 | all | 8 | 220.241 | 190.885 | 105.372 | 103.606 | 118.843 | 206.763 | — |
| Million entries warm | generated-1000000 | extension | 8 | 94.500 | 93.985 | 94.056 | 93.075 | 104.077 | 195.747 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 88.190 | 87.430 | 88.471 | 87.148 | 103.113 | 160.640 | — |
| Production warm | linux-6.12 | default | 1 | 39.063 | 37.771 | 36.988 | 35.525 | 39.933 | 83.222 | — |
| Production warm | linux-6.12 | all | 1 | 31.354 | 30.486 | 31.227 | 30.520 | 33.879 | 71.459 | 50.062 |
| Production warm | linux-6.12 | extension | 1 | 29.016 | 28.271 | 29.108 | 28.265 | 30.129 | 52.461 | 65.921 |
| Production warm | linux-6.12 | regex | 1 | 29.099 | 28.228 | 29.217 | 28.294 | 33.842 | 54.736 | — |
| Production warm | linux-6.12 | metadata | 1 | 116.777 | 114.781 | 115.944 | 114.575 | 121.491 | 222.094 | 135.082 |
| Production warm | linux-6.12 | sorted | 1 | 50.446 | 49.734 | 49.854 | 49.564 | 52.663 | 90.016 | 66.759 |
| Production warm | linux-6.12 | traversal-only | 1 | 31.491 | 30.625 | 31.104 | 30.273 | 34.385 | 54.231 | 61.933 |
| Production warm | linux-6.12 | first | 1 | 1.408 | 0.677 | 1.337 | 0.653 | 0.652 | 1.433 | — |
| Production warm | linux-6.12 | startup | 1 | 1.243 | 0.614 | 1.249 | 0.633 | 0.638 | 0.998 | — |
| Production warm | linux-6.12 | default | 8 | 15.808 | 15.058 | 15.689 | 14.935 | 16.640 | 33.593 | — |
| Production warm | linux-6.12 | all | 8 | 14.129 | 13.141 | 14.180 | 13.007 | 15.600 | 27.856 | — |
| Production warm | linux-6.12 | extension | 8 | 12.851 | 11.850 | 12.710 | 11.917 | 13.424 | 25.461 | — |
| Production warm | linux-6.12 | regex | 8 | 12.814 | 11.832 | 12.806 | 11.865 | 14.753 | 26.607 | — |
| Production warm | linux-6.12 | metadata | 8 | 35.113 | 34.346 | 36.625 | 35.181 | 38.458 | 70.020 | — |
| Production warm | linux-6.12 | sorted | 8 | 30.300 | 29.886 | 30.492 | 29.070 | 32.330 | 41.747 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 12.535 | 11.802 | 12.546 | 11.655 | 13.732 | 22.766 | — |
| Production warm | linux-6.12 | first | 8 | 1.356 | 0.658 | 1.288 | 0.652 | 0.670 | 2.676 | — |
| Production warm | linux-6.12 | startup | 8 | 1.189 | 0.621 | 1.200 | 0.607 | 0.622 | 0.953 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 27.076 | 26.062 | 26.722 | 25.955 | 26.810 | 51.127 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 18.560 | 17.569 | 18.477 | 17.657 | 18.606 | 36.126 | 31.139 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 17.516 | 16.622 | 17.557 | 16.689 | 17.083 | 27.509 | 37.718 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 17.433 | 16.516 | 17.416 | 16.555 | 18.261 | 28.455 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 44.076 | 42.615 | 40.893 | 38.296 | 44.191 | 83.851 | 55.163 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 25.485 | 24.741 | 24.807 | 23.713 | 24.973 | 42.592 | 36.078 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 17.665 | 16.621 | 17.487 | 16.728 | 18.013 | 27.391 | 35.355 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.364 | 0.652 | 1.498 | 0.657 | 0.661 | 1.420 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.213 | 0.637 | 1.214 | 0.620 | 0.640 | 0.966 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 13.438 | 12.640 | 13.471 | 12.694 | 12.848 | 25.503 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.351 | 8.512 | 9.339 | 8.383 | 9.956 | 15.965 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.638 | 7.775 | 8.585 | 7.557 | 8.539 | 15.371 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.547 | 7.676 | 8.570 | 7.786 | 8.689 | 15.648 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 16.337 | 15.394 | 16.214 | 15.558 | 16.809 | 31.197 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 16.590 | 15.821 | 16.230 | 15.463 | 16.707 | 22.912 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.481 | 7.627 | 8.481 | 7.668 | 8.573 | 14.478 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.470 | 0.654 | 1.495 | 0.669 | 0.677 | 2.638 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.252 | 0.617 | 1.254 | 0.633 | 0.627 | 0.997 | — |
| Production cold | linux-6.12 | default | 1 | 523.193 | 545.198 | 532.334 | 507.626 | 528.713 | 617.975 | — |
| Production cold | linux-6.12 | all | 1 | 528.976 | 514.497 | 531.712 | 525.531 | 523.682 | 559.229 | 552.566 |
| Production cold | linux-6.12 | extension | 1 | 527.146 | 500.248 | 559.750 | 523.605 | 552.495 | 551.028 | 566.492 |
| Production cold | linux-6.12 | regex | 1 | 495.835 | 480.667 | 494.094 | 484.558 | 481.073 | 528.561 | — |
| Production cold | linux-6.12 | metadata | 1 | 690.959 | 683.462 | 673.395 | 665.783 | 676.119 | 822.111 | 697.995 |
| Production cold | linux-6.12 | sorted | 1 | 601.431 | 572.129 | 583.433 | 578.303 | 558.816 | 598.807 | 586.617 |
| Production cold | linux-6.12 | traversal-only | 1 | 520.547 | 517.859 | 528.829 | 527.967 | 538.626 | 535.320 | 581.166 |
| Production cold | linux-6.12 | first | 1 | 18.949 | 9.860 | 19.003 | 9.900 | 8.983 | 14.320 | — |
| Production cold | linux-6.12 | startup | 1 | 14.654 | 7.996 | 14.539 | 7.985 | 7.931 | 12.038 | — |
| Production cold | linux-6.12 | default | 8 | 98.694 | 89.067 | 99.389 | 91.471 | 90.636 | 115.908 | — |
| Production cold | linux-6.12 | all | 8 | 97.702 | 87.980 | 99.562 | 90.637 | 88.528 | 103.319 | — |
| Production cold | linux-6.12 | extension | 8 | 98.543 | 89.570 | 98.388 | 88.829 | 87.150 | 102.876 | — |
| Production cold | linux-6.12 | regex | 8 | 98.163 | 88.157 | 98.116 | 87.848 | 86.817 | 102.311 | — |
| Production cold | linux-6.12 | metadata | 8 | 155.867 | 145.964 | 156.630 | 146.360 | 146.515 | 190.707 | — |
| Production cold | linux-6.12 | sorted | 8 | 122.178 | 115.145 | 124.070 | 115.244 | 116.086 | 132.687 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 101.029 | 90.576 | 101.619 | 91.528 | 89.569 | 104.996 | — |
| Production cold | linux-6.12 | first | 8 | 19.549 | 9.697 | 19.090 | 9.924 | 8.492 | 15.416 | — |
| Production cold | linux-6.12 | startup | 8 | 14.606 | 7.813 | 14.636 | 8.342 | 7.795 | 12.015 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 423.689 | 406.473 | 418.616 | 406.261 | 406.172 | 439.962 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 420.465 | 412.743 | 413.817 | 406.890 | 395.267 | 439.002 | 434.841 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 393.826 | 392.946 | 408.691 | 396.694 | 401.940 | 408.026 | 428.512 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 403.930 | 384.872 | 398.762 | 387.395 | 386.883 | 409.203 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 464.918 | 446.563 | 461.141 | 456.267 | 452.911 | 509.115 | 479.966 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 419.830 | 440.594 | 411.012 | 405.701 | 401.047 | 425.662 | 413.428 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 401.993 | 384.709 | 397.832 | 388.636 | 395.322 | 402.933 | 422.099 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 18.964 | 9.317 | 18.579 | 9.801 | 8.497 | 13.853 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 15.048 | 7.971 | 14.673 | 8.038 | 8.085 | 12.215 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 93.074 | 81.680 | 92.300 | 81.989 | 80.137 | 94.967 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 81.170 | 71.757 | 81.928 | 72.776 | 73.392 | 82.446 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 78.507 | 69.228 | 78.611 | 69.487 | 70.712 | 80.374 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 79.775 | 69.828 | 79.429 | 70.640 | 69.960 | 79.398 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 93.487 | 82.454 | 92.774 | 83.494 | 84.365 | 102.941 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 94.676 | 86.663 | 94.389 | 87.604 | 87.001 | 97.088 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 78.605 | 69.429 | 78.731 | 70.054 | 69.692 | 78.146 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 18.089 | 9.006 | 17.842 | 9.474 | 8.128 | 14.713 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 14.437 | 7.847 | 14.460 | 7.696 | 7.886 | 11.897 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 12.639 | 11.813 | 12.621 | 11.541 | 13.597 | 25.702 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 12.030 | 11.116 | 12.101 | 11.234 | 12.412 | 24.716 | 21.866 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 11.758 | 10.922 | 11.853 | 10.977 | 12.114 | 25.065 | 24.611 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 11.263 | 10.371 | 11.262 | 10.391 | 11.617 | 17.972 | 22.794 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 7.420 | 6.543 | 7.437 | 6.511 | 9.314 | 13.411 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 7.171 | 6.342 | 7.354 | 6.291 | 8.863 | 12.302 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 7.190 | 6.301 | 7.098 | 6.378 | 8.939 | 13.005 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.677 | 5.888 | 6.716 | 5.973 | 8.631 | 11.579 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 486.176 | 477.714 | 465.227 | 468.873 | 481.135 | 495.233 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 476.054 | 476.069 | 506.932 | 477.929 | 486.116 | 483.592 | 515.949 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 517.611 | 483.413 | 458.919 | 458.089 | 478.296 | 515.940 | 466.920 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 414.280 | 402.406 | 406.347 | 397.155 | 394.617 | 406.867 | 418.987 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 73.829 | 63.165 | 72.476 | 62.841 | 68.658 | 78.208 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 70.896 | 61.158 | 70.551 | 61.878 | 65.739 | 72.751 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 71.912 | 61.813 | 71.534 | 63.410 | 66.389 | 75.579 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 72.579 | 63.899 | 72.130 | 63.075 | 66.244 | 73.558 | — |
