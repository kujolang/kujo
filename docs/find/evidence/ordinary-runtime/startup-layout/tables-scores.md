| Matrix | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 3/36 | 25/36 | 3/36 | 29/36 |
| Synthetic cold | 0/36 | 8/36 | 1/36 | 7/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 18/36 | 30/36 | 23/36 | 29/36 |
| Production cold | 1/36 | 20/36 | 4/36 | 15/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 0/8 | 5/8 | 0/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 2.135 | 1.093 | 1.889 | 1.022 | 0.980 | 3.910 | — |
| Synthetic warm | kujo-source | all | 1 | 1.668 | 0.806 | 1.669 | 0.819 | 0.828 | 1.887 | 0.938 |
| Synthetic warm | kujo-source | extension | 1 | 1.614 | 0.786 | 1.563 | 0.817 | 0.798 | 2.006 | 0.969 |
| Synthetic warm | kujo-source | regex | 1 | 1.622 | 0.784 | 1.548 | 0.757 | 0.803 | 1.802 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.699 | 0.890 | 1.786 | 0.860 | 0.867 | 2.185 | 1.013 |
| Synthetic warm | kujo-source | sorted | 1 | 2.736 | 1.910 | 2.774 | 1.918 | 1.926 | 2.887 | 1.937 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.649 | 0.784 | 1.577 | 0.750 | 0.889 | 1.643 | 0.872 |
| Synthetic warm | kujo-source | first | 1 | 1.495 | 0.713 | 1.480 | 0.676 | 0.716 | 1.438 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.421 | 0.661 | 1.374 | 0.637 | 0.650 | 1.064 | — |
| Synthetic warm | kujo-source | default | 8 | 2.295 | 1.449 | 2.332 | 1.433 | 1.317 | 4.680 | — |
| Synthetic warm | kujo-source | all | 8 | 2.148 | 1.250 | 2.155 | 1.180 | 1.228 | 4.220 | — |
| Synthetic warm | kujo-source | extension | 8 | 2.150 | 1.128 | 2.168 | 1.226 | 1.237 | 3.520 | — |
| Synthetic warm | kujo-source | regex | 8 | 2.179 | 1.195 | 1.996 | 1.164 | 1.214 | 3.318 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.155 | 1.265 | 2.067 | 1.167 | 1.221 | 4.468 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.260 | 2.318 | 3.270 | 2.296 | 2.299 | 4.387 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.997 | 1.148 | 2.101 | 1.156 | 1.239 | 3.076 | — |
| Synthetic warm | kujo-source | first | 8 | 1.494 | 0.662 | 1.519 | 0.678 | 0.684 | 2.732 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.348 | 0.626 | 1.388 | 0.633 | 0.623 | 1.021 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.522 | 2.606 | 3.551 | 2.539 | 2.771 | 7.882 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.868 | 7.970 | 8.858 | 7.792 | 8.727 | 18.757 | 11.098 |
| Synthetic warm | generated-30000 | extension | 1 | 8.535 | 7.341 | 8.337 | 7.242 | 7.908 | 16.962 | 16.912 |
| Synthetic warm | generated-30000 | regex | 1 | 8.424 | 7.357 | 8.404 | 7.312 | 8.767 | 17.675 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 36.215 | 35.242 | 35.667 | 34.599 | 37.225 | 59.451 | 37.761 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.923 | 13.869 | 15.132 | 13.866 | 14.796 | 23.371 | 15.887 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.841 | 6.828 | 7.871 | 6.849 | 7.939 | 13.933 | 14.047 |
| Synthetic warm | generated-30000 | first | 1 | 1.565 | 0.656 | 1.513 | 0.679 | 0.662 | 1.556 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.409 | 0.644 | 1.374 | 0.646 | 0.626 | 0.995 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.084 | 2.143 | 3.162 | 2.207 | 2.161 | 7.036 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.445 | 4.408 | 5.488 | 4.503 | 4.975 | 10.980 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.310 | 4.255 | 5.035 | 4.140 | 4.553 | 10.314 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.367 | 4.207 | 5.097 | 4.203 | 5.050 | 11.020 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 10.673 | 9.683 | 10.967 | 9.694 | 10.614 | 22.487 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.611 | 10.302 | 11.580 | 10.423 | 11.182 | 15.733 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.779 | 3.815 | 4.807 | 3.893 | 4.250 | 9.254 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.616 | 0.728 | 1.567 | 0.670 | 0.700 | 3.143 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.404 | 0.652 | 1.356 | 0.642 | 0.645 | 1.033 | — |
| Synthetic cold | kujo-source | default | 1 | 26.285 | 14.867 | 26.153 | 15.472 | 12.308 | 22.694 | — |
| Synthetic cold | kujo-source | all | 1 | 20.158 | 10.512 | 20.591 | 10.846 | 9.929 | 16.517 | 14.844 |
| Synthetic cold | kujo-source | extension | 1 | 22.803 | 11.645 | 22.276 | 12.194 | 10.812 | 19.300 | 18.649 |
| Synthetic cold | kujo-source | regex | 1 | 23.597 | 12.437 | 24.833 | 12.707 | 11.365 | 19.928 | — |
| Synthetic cold | kujo-source | metadata | 1 | 22.376 | 11.750 | 23.135 | 12.862 | 11.137 | 19.515 | 18.591 |
| Synthetic cold | kujo-source | sorted | 1 | 34.285 | 32.787 | 32.745 | 32.605 | 32.319 | 32.752 | 31.872 |
| Synthetic cold | kujo-source | traversal-only | 1 | 24.908 | 12.845 | 23.402 | 12.246 | 10.737 | 19.691 | 18.771 |
| Synthetic cold | kujo-source | first | 1 | 20.517 | 9.822 | 20.739 | 10.519 | 9.003 | 16.021 | — |
| Synthetic cold | kujo-source | startup | 1 | 15.833 | 7.974 | 16.235 | 8.124 | 7.985 | 13.728 | — |
| Synthetic cold | kujo-source | default | 8 | 26.487 | 14.819 | 26.930 | 15.042 | 13.100 | 24.920 | — |
| Synthetic cold | kujo-source | all | 8 | 23.474 | 10.918 | 22.422 | 11.447 | 10.863 | 18.547 | — |
| Synthetic cold | kujo-source | extension | 8 | 21.605 | 10.588 | 21.554 | 11.315 | 10.058 | 20.150 | — |
| Synthetic cold | kujo-source | regex | 8 | 22.140 | 11.055 | 21.771 | 11.457 | 9.828 | 19.136 | — |
| Synthetic cold | kujo-source | metadata | 8 | 21.282 | 10.713 | 21.446 | 10.782 | 9.950 | 19.875 | — |
| Synthetic cold | kujo-source | sorted | 8 | 33.031 | 32.806 | 32.105 | 31.885 | 32.859 | 32.489 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 21.421 | 10.842 | 20.999 | 11.006 | 9.975 | 18.443 | — |
| Synthetic cold | kujo-source | first | 8 | 19.949 | 9.632 | 20.160 | 9.590 | 8.627 | 16.183 | — |
| Synthetic cold | kujo-source | startup | 8 | 15.590 | 7.887 | 15.129 | 7.868 | 8.023 | 13.286 | — |
| Synthetic cold | generated-30000 | default | 1 | 50.177 | 39.580 | 50.679 | 39.363 | 37.973 | 50.596 | — |
| Synthetic cold | generated-30000 | all | 1 | 87.457 | 78.465 | 87.733 | 77.702 | 77.669 | 97.100 | 87.842 |
| Synthetic cold | generated-30000 | extension | 1 | 87.562 | 76.375 | 88.153 | 77.996 | 76.355 | 92.185 | 94.044 |
| Synthetic cold | generated-30000 | regex | 1 | 87.444 | 76.314 | 88.594 | 76.799 | 76.590 | 92.363 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 157.284 | 146.402 | 157.051 | 147.819 | 149.073 | 185.323 | 158.476 |
| Synthetic cold | generated-30000 | sorted | 1 | 104.612 | 96.294 | 104.812 | 97.903 | 100.937 | 111.723 | 99.762 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 89.931 | 78.160 | 89.601 | 78.910 | 77.810 | 90.392 | 93.051 |
| Synthetic cold | generated-30000 | first | 1 | 20.298 | 9.892 | 22.804 | 10.272 | 9.264 | 17.523 | — |
| Synthetic cold | generated-30000 | startup | 1 | 16.346 | 7.958 | 15.980 | 8.555 | 8.588 | 13.870 | — |
| Synthetic cold | generated-30000 | default | 8 | 33.468 | 22.178 | 33.943 | 21.710 | 20.885 | 34.211 | — |
| Synthetic cold | generated-30000 | all | 8 | 31.378 | 20.999 | 31.562 | 21.758 | 20.067 | 31.146 | — |
| Synthetic cold | generated-30000 | extension | 8 | 33.265 | 22.150 | 33.571 | 22.507 | 20.483 | 32.688 | — |
| Synthetic cold | generated-30000 | regex | 8 | 33.488 | 21.596 | 32.595 | 21.865 | 20.068 | 34.256 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 57.311 | 46.120 | 57.704 | 47.444 | 46.941 | 65.271 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 45.441 | 43.637 | 45.235 | 43.616 | 43.626 | 49.957 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 31.170 | 20.462 | 31.521 | 20.824 | 19.319 | 30.661 | — |
| Synthetic cold | generated-30000 | first | 8 | 19.359 | 9.295 | 19.773 | 9.654 | 8.731 | 16.520 | — |
| Synthetic cold | generated-30000 | startup | 8 | 15.610 | 8.105 | 15.386 | 7.994 | 8.035 | 13.141 | — |
| Million entries warm | generated-1000000 | default | 1 | 55.419 | 54.661 | 55.931 | 54.500 | 61.132 | 177.370 | — |
| Million entries warm | generated-1000000 | all | 1 | 241.327 | 242.254 | 240.233 | 237.765 | 271.026 | 538.751 | 338.528 |
| Million entries warm | generated-1000000 | extension | 1 | 227.697 | 225.566 | 227.090 | 225.308 | 243.032 | 486.005 | 529.367 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 214.690 | 215.637 | 214.741 | 214.319 | 248.032 | 402.285 | 442.641 |
| Million entries warm | generated-1000000 | default | 8 | 24.810 | 23.889 | 24.853 | 23.717 | 27.660 | 80.570 | — |
| Million entries warm | generated-1000000 | all | 8 | 219.950 | 225.847 | 105.740 | 103.911 | 119.700 | 203.503 | — |
| Million entries warm | generated-1000000 | extension | 8 | 94.606 | 94.445 | 95.151 | 94.851 | 104.718 | 194.422 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 88.211 | 87.103 | 88.858 | 89.019 | 103.706 | 161.723 | — |
| Production warm | linux-6.12 | default | 1 | 40.443 | 40.043 | 41.609 | 40.901 | 42.910 | 86.403 | — |
| Production warm | linux-6.12 | all | 1 | 35.423 | 35.131 | 35.704 | 34.757 | 38.628 | 78.612 | 54.867 |
| Production warm | linux-6.12 | extension | 1 | 33.722 | 31.685 | 33.119 | 32.434 | 34.559 | 56.700 | 70.949 |
| Production warm | linux-6.12 | regex | 1 | 33.326 | 33.368 | 34.058 | 32.764 | 37.792 | 59.257 | — |
| Production warm | linux-6.12 | metadata | 1 | 117.159 | 116.936 | 117.719 | 116.397 | 123.463 | 224.604 | 138.053 |
| Production warm | linux-6.12 | sorted | 1 | 51.569 | 50.811 | 51.609 | 51.072 | 55.126 | 92.699 | 69.467 |
| Production warm | linux-6.12 | traversal-only | 1 | 32.843 | 32.213 | 33.146 | 32.194 | 36.552 | 56.712 | 64.351 |
| Production warm | linux-6.12 | first | 1 | 1.387 | 0.680 | 1.400 | 0.673 | 0.687 | 1.415 | — |
| Production warm | linux-6.12 | startup | 1 | 1.264 | 0.644 | 1.266 | 0.637 | 0.626 | 0.972 | — |
| Production warm | linux-6.12 | default | 8 | 15.833 | 15.297 | 15.862 | 14.877 | 16.936 | 34.225 | — |
| Production warm | linux-6.12 | all | 8 | 14.516 | 13.747 | 14.486 | 13.529 | 15.486 | 28.660 | — |
| Production warm | linux-6.12 | extension | 8 | 13.060 | 12.237 | 13.025 | 12.050 | 13.643 | 25.290 | — |
| Production warm | linux-6.12 | regex | 8 | 13.075 | 11.998 | 13.107 | 12.150 | 14.701 | 26.666 | — |
| Production warm | linux-6.12 | metadata | 8 | 34.668 | 34.182 | 35.395 | 34.783 | 39.934 | 70.668 | — |
| Production warm | linux-6.12 | sorted | 8 | 30.834 | 30.289 | 30.146 | 29.458 | 30.754 | 41.387 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 12.605 | 11.725 | 12.585 | 12.078 | 14.104 | 23.844 | — |
| Production warm | linux-6.12 | first | 8 | 1.461 | 0.687 | 1.445 | 0.677 | 0.662 | 2.642 | — |
| Production warm | linux-6.12 | startup | 8 | 1.225 | 0.636 | 1.272 | 0.651 | 0.617 | 0.964 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 34.262 | 30.389 | 32.766 | 30.610 | 33.356 | 57.277 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 24.160 | 21.975 | 23.537 | 22.147 | 24.260 | 43.305 | 38.271 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 17.635 | 16.759 | 17.605 | 16.747 | 17.170 | 27.818 | 38.034 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 17.444 | 16.482 | 17.334 | 16.495 | 18.256 | 28.426 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 38.044 | 35.721 | 33.745 | 34.623 | 35.937 | 76.784 | 47.267 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 25.177 | 24.162 | 24.642 | 23.686 | 24.689 | 41.501 | 36.136 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 18.490 | 16.957 | 17.907 | 17.001 | 18.552 | 27.739 | 35.759 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.366 | 0.655 | 1.412 | 0.699 | 0.651 | 1.417 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.294 | 0.656 | 1.352 | 0.668 | 0.640 | 0.998 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 13.922 | 12.888 | 13.955 | 13.503 | 13.481 | 26.626 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.488 | 8.560 | 9.723 | 8.467 | 9.325 | 16.944 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.631 | 7.666 | 8.672 | 7.779 | 8.444 | 15.186 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.446 | 7.699 | 8.542 | 7.712 | 8.581 | 15.836 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 14.028 | 13.112 | 13.888 | 13.292 | 14.268 | 27.979 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.546 | 14.938 | 15.368 | 15.193 | 15.476 | 21.512 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.536 | 7.565 | 8.521 | 7.772 | 8.455 | 14.657 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.365 | 0.661 | 1.377 | 0.674 | 0.645 | 2.703 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.250 | 0.633 | 1.348 | 0.649 | 0.660 | 0.969 | — |
| Production cold | linux-6.12 | default | 1 | 666.904 | 664.188 | 710.255 | 700.960 | 678.105 | 803.395 | — |
| Production cold | linux-6.12 | all | 1 | 626.837 | 609.590 | 637.376 | 613.392 | 625.514 | 705.942 | 659.944 |
| Production cold | linux-6.12 | extension | 1 | 596.209 | 609.803 | 617.879 | 602.581 | 591.435 | 687.392 | 652.704 |
| Production cold | linux-6.12 | regex | 1 | 658.380 | 606.049 | 616.646 | 608.860 | 596.223 | 690.688 | — |
| Production cold | linux-6.12 | metadata | 1 | 852.876 | 812.084 | 869.594 | 851.989 | 849.801 | 1014.536 | 837.215 |
| Production cold | linux-6.12 | sorted | 1 | 717.905 | 669.472 | 682.342 | 667.772 | 692.620 | 766.023 | 720.526 |
| Production cold | linux-6.12 | traversal-only | 1 | 646.397 | 653.735 | 637.450 | 645.566 | 612.855 | 692.591 | 678.005 |
| Production cold | linux-6.12 | first | 1 | 20.189 | 9.698 | 20.469 | 10.109 | 9.119 | 15.784 | — |
| Production cold | linux-6.12 | startup | 1 | 15.912 | 8.048 | 15.494 | 8.274 | 8.407 | 13.132 | — |
| Production cold | linux-6.12 | default | 8 | 106.815 | 95.283 | 106.439 | 97.149 | 98.471 | 122.548 | — |
| Production cold | linux-6.12 | all | 8 | 112.807 | 99.122 | 109.436 | 100.080 | 99.728 | 117.584 | — |
| Production cold | linux-6.12 | extension | 8 | 109.278 | 97.223 | 109.466 | 98.406 | 97.383 | 112.987 | — |
| Production cold | linux-6.12 | regex | 8 | 109.684 | 98.251 | 108.269 | 97.197 | 97.812 | 112.502 | — |
| Production cold | linux-6.12 | metadata | 8 | 165.279 | 155.149 | 167.137 | 158.254 | 156.907 | 202.289 | — |
| Production cold | linux-6.12 | sorted | 8 | 133.169 | 126.683 | 133.971 | 129.382 | 123.983 | 144.341 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 114.955 | 102.156 | 112.155 | 101.042 | 101.556 | 112.633 | — |
| Production cold | linux-6.12 | first | 8 | 21.339 | 9.831 | 21.462 | 11.002 | 9.181 | 16.968 | — |
| Production cold | linux-6.12 | startup | 8 | 16.506 | 8.416 | 16.869 | 8.488 | 8.495 | 13.800 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 645.407 | 646.358 | 605.629 | 603.462 | 619.703 | 595.569 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 551.018 | 534.890 | 543.658 | 544.973 | 531.191 | 548.467 | 560.672 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 549.115 | 544.941 | 534.570 | 524.889 | 536.262 | 539.724 | 565.086 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 556.178 | 541.169 | 577.343 | 589.832 | 549.448 | 548.819 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 608.815 | 585.140 | 603.362 | 593.080 | 592.543 | 634.553 | 604.882 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 604.514 | 571.314 | 580.539 | 573.642 | 586.944 | 580.496 | 596.564 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 572.216 | 556.912 | 570.870 | 555.638 | 561.436 | 550.653 | 580.119 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 20.595 | 9.936 | 20.729 | 10.405 | 9.684 | 16.262 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 16.266 | 8.460 | 16.428 | 8.422 | 8.627 | 14.067 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 99.479 | 87.893 | 103.920 | 91.869 | 87.622 | 102.351 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 90.634 | 79.978 | 91.427 | 79.861 | 80.264 | 91.841 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 90.080 | 78.223 | 89.444 | 78.693 | 80.463 | 91.418 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 90.631 | 79.080 | 93.438 | 79.247 | 78.344 | 90.463 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 102.717 | 91.233 | 103.301 | 93.724 | 91.786 | 115.604 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 102.003 | 93.018 | 102.583 | 93.428 | 92.761 | 103.950 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 92.624 | 78.063 | 92.428 | 81.631 | 81.037 | 87.972 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 20.224 | 9.926 | 20.721 | 10.131 | 8.846 | 16.792 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 15.828 | 8.347 | 15.945 | 8.383 | 8.484 | 13.794 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 12.117 | 11.215 | 12.147 | 11.199 | 12.963 | 26.279 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 11.896 | 10.961 | 12.159 | 11.228 | 12.473 | 24.634 | 22.160 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 11.968 | 11.044 | 11.927 | 10.968 | 12.149 | 25.541 | 24.667 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 11.518 | 10.579 | 11.559 | 10.527 | 11.949 | 18.239 | 23.170 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 7.569 | 6.852 | 7.653 | 6.746 | 9.562 | 13.596 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 7.462 | 6.489 | 7.586 | 6.555 | 8.941 | 12.766 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 7.371 | 6.567 | 7.361 | 6.447 | 9.100 | 12.985 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.920 | 5.969 | 6.976 | 5.914 | 8.878 | 11.710 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 418.136 | 407.839 | 428.318 | 421.998 | 411.026 | 434.328 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 417.423 | 405.307 | 411.240 | 395.725 | 402.012 | 430.759 | 418.792 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 394.385 | 391.277 | 393.996 | 389.201 | 386.270 | 411.934 | 410.878 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 419.827 | 406.917 | 414.360 | 393.781 | 401.933 | 425.979 | 428.435 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 76.055 | 64.643 | 75.382 | 64.387 | 69.411 | 80.773 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 72.746 | 62.723 | 73.300 | 62.019 | 66.003 | 76.510 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 73.020 | 62.771 | 73.430 | 62.538 | 65.687 | 75.968 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 72.904 | 62.640 | 73.857 | 63.930 | 66.828 | 74.305 | — |
