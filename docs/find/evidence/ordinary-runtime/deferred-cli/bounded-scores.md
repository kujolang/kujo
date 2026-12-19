| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 27/36 | 33/36 | 29/36 | 33/36 |
| Synthetic cold | 10/36 | 19/36 | 8/36 | 17/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 33/36 | 36/36 | 32/36 | 36/36 |
| Production cold | 19/36 | 26/36 | 20/36 | 26/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 8/8 | 8/8 | 8/8 | 8/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.092 | 1.032 | 1.029 | 1.005 | 0.964 | 3.313 | — |
| Synthetic warm | kujo-source | all | 1 | 0.830 | 0.763 | 0.785 | 0.752 | 0.794 | 1.806 | 0.893 |
| Synthetic warm | kujo-source | extension | 1 | 0.781 | 0.772 | 0.795 | 0.744 | 0.805 | 2.008 | 0.950 |
| Synthetic warm | kujo-source | regex | 1 | 0.776 | 0.715 | 0.760 | 0.723 | 0.818 | 1.806 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.864 | 0.825 | 0.846 | 0.814 | 0.872 | 2.154 | 0.957 |
| Synthetic warm | kujo-source | sorted | 1 | 1.907 | 1.886 | 1.884 | 1.858 | 1.898 | 2.903 | 1.875 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.775 | 0.692 | 0.738 | 0.695 | 0.854 | 1.596 | 0.831 |
| Synthetic warm | kujo-source | first | 1 | 0.656 | 0.620 | 0.669 | 0.623 | 0.667 | 1.453 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.604 | 0.598 | 0.614 | 0.595 | 0.627 | 0.984 | — |
| Synthetic warm | kujo-source | default | 8 | 1.442 | 1.304 | 1.418 | 1.364 | 1.340 | 4.785 | — |
| Synthetic warm | kujo-source | all | 8 | 1.195 | 1.121 | 1.184 | 1.146 | 1.200 | 3.163 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.209 | 1.158 | 1.213 | 1.117 | 1.119 | 4.225 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.153 | 1.126 | 1.184 | 1.126 | 1.256 | 4.155 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.221 | 1.234 | 1.185 | 1.140 | 1.214 | 4.491 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.287 | 2.225 | 2.256 | 2.277 | 2.330 | 4.479 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.122 | 1.127 | 1.134 | 1.155 | 1.218 | 4.055 | — |
| Synthetic warm | kujo-source | first | 8 | 0.678 | 0.632 | 0.677 | 0.645 | 0.669 | 2.670 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.630 | 0.597 | 0.623 | 0.626 | 0.621 | 1.030 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.585 | 2.482 | 2.509 | 2.459 | 2.673 | 7.716 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.814 | 7.665 | 7.801 | 7.686 | 8.647 | 18.647 | 11.054 |
| Synthetic warm | generated-30000 | extension | 1 | 7.238 | 7.182 | 7.250 | 7.182 | 7.768 | 17.027 | 16.774 |
| Synthetic warm | generated-30000 | regex | 1 | 7.338 | 7.299 | 7.292 | 7.178 | 8.638 | 17.574 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 34.603 | 35.097 | 35.027 | 34.914 | 37.065 | 60.733 | 38.323 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.048 | 14.059 | 14.253 | 14.248 | 15.181 | 23.722 | 16.187 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.995 | 6.935 | 6.984 | 6.862 | 8.086 | 14.238 | 14.154 |
| Synthetic warm | generated-30000 | first | 1 | 0.675 | 0.657 | 0.694 | 0.656 | 0.699 | 1.558 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.629 | 0.613 | 0.636 | 0.628 | 0.641 | 1.032 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.288 | 2.131 | 2.155 | 2.115 | 2.335 | 6.427 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.586 | 4.485 | 4.572 | 4.501 | 4.930 | 11.755 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.348 | 4.102 | 4.176 | 4.118 | 4.483 | 11.234 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.352 | 4.197 | 4.287 | 4.165 | 4.866 | 11.283 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 9.306 | 9.415 | 9.830 | 9.600 | 10.841 | 20.976 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.861 | 10.517 | 10.508 | 10.690 | 11.453 | 16.854 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.871 | 3.855 | 3.883 | 3.789 | 4.384 | 9.490 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.729 | 0.667 | 0.692 | 0.647 | 0.705 | 3.332 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.631 | 0.604 | 0.663 | 0.600 | 0.651 | 1.070 | — |
| Synthetic cold | kujo-source | default | 1 | 15.401 | 14.995 | 15.583 | 14.833 | 13.196 | 21.248 | — |
| Synthetic cold | kujo-source | all | 1 | 11.098 | 9.714 | 10.747 | 9.913 | 9.799 | 14.768 | 17.431 |
| Synthetic cold | kujo-source | extension | 1 | 11.115 | 9.952 | 10.969 | 9.890 | 9.823 | 15.505 | 17.146 |
| Synthetic cold | kujo-source | regex | 1 | 11.582 | 10.634 | 11.495 | 10.300 | 9.654 | 15.979 | — |
| Synthetic cold | kujo-source | metadata | 1 | 12.065 | 10.348 | 11.393 | 10.286 | 10.057 | 16.578 | 17.343 |
| Synthetic cold | kujo-source | sorted | 1 | 30.866 | 31.486 | 30.865 | 31.582 | 31.091 | 30.451 | 29.703 |
| Synthetic cold | kujo-source | traversal-only | 1 | 12.252 | 10.505 | 11.659 | 10.476 | 10.101 | 15.629 | 17.493 |
| Synthetic cold | kujo-source | first | 1 | 9.786 | 8.230 | 9.805 | 8.435 | 8.630 | 13.137 | — |
| Synthetic cold | kujo-source | startup | 1 | 7.482 | 6.982 | 7.709 | 6.800 | 7.577 | 11.497 | — |
| Synthetic cold | kujo-source | default | 8 | 14.870 | 13.258 | 14.378 | 13.535 | 13.115 | 21.702 | — |
| Synthetic cold | kujo-source | all | 8 | 10.327 | 9.134 | 10.605 | 9.292 | 9.166 | 16.620 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.238 | 9.518 | 10.176 | 9.158 | 9.219 | 17.884 | — |
| Synthetic cold | kujo-source | regex | 8 | 11.445 | 9.861 | 10.748 | 10.244 | 9.368 | 16.887 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.523 | 9.576 | 11.075 | 9.569 | 9.717 | 18.181 | — |
| Synthetic cold | kujo-source | sorted | 8 | 30.819 | 31.930 | 32.377 | 32.621 | 31.967 | 31.583 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.577 | 9.156 | 10.865 | 9.578 | 9.350 | 15.532 | — |
| Synthetic cold | kujo-source | first | 8 | 9.829 | 8.185 | 9.454 | 8.428 | 8.388 | 14.532 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.783 | 7.042 | 7.815 | 7.411 | 8.129 | 12.331 | — |
| Synthetic cold | generated-30000 | default | 1 | 34.386 | 32.855 | 34.372 | 32.920 | 33.089 | 43.698 | — |
| Synthetic cold | generated-30000 | all | 1 | 57.900 | 57.229 | 59.854 | 57.453 | 59.802 | 75.047 | 69.259 |
| Synthetic cold | generated-30000 | extension | 1 | 57.937 | 57.326 | 58.115 | 56.297 | 56.981 | 71.708 | 75.483 |
| Synthetic cold | generated-30000 | regex | 1 | 58.031 | 57.420 | 59.369 | 59.003 | 57.852 | 72.294 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 128.267 | 126.385 | 126.631 | 127.951 | 130.829 | 162.215 | 137.722 |
| Synthetic cold | generated-30000 | sorted | 1 | 79.674 | 79.180 | 77.829 | 78.546 | 79.320 | 88.793 | 77.268 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 57.001 | 57.796 | 58.345 | 55.731 | 58.438 | 68.271 | 71.543 |
| Synthetic cold | generated-30000 | first | 1 | 9.040 | 8.252 | 9.132 | 8.105 | 8.222 | 13.792 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.986 | 6.988 | 7.327 | 6.738 | 7.522 | 11.415 | — |
| Synthetic cold | generated-30000 | default | 8 | 18.200 | 17.230 | 18.321 | 17.119 | 16.617 | 27.295 | — |
| Synthetic cold | generated-30000 | all | 8 | 19.261 | 18.143 | 18.887 | 17.524 | 17.841 | 26.960 | — |
| Synthetic cold | generated-30000 | extension | 8 | 19.186 | 17.952 | 18.656 | 17.429 | 17.354 | 27.449 | — |
| Synthetic cold | generated-30000 | regex | 8 | 19.638 | 18.479 | 19.288 | 18.803 | 17.668 | 28.202 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 44.175 | 42.672 | 43.971 | 43.027 | 44.138 | 60.476 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 39.938 | 40.495 | 39.898 | 39.989 | 40.866 | 46.481 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 19.050 | 17.715 | 19.625 | 17.801 | 17.275 | 27.249 | — |
| Synthetic cold | generated-30000 | first | 8 | 9.652 | 8.343 | 9.646 | 8.582 | 8.037 | 14.307 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.392 | 7.183 | 7.624 | 6.841 | 7.582 | 11.684 | — |
| Million entries warm | generated-1000000 | default | 1 | 49.847 | 49.745 | 50.252 | 50.170 | 56.382 | 169.192 | — |
| Million entries warm | generated-1000000 | all | 1 | 236.483 | 235.620 | 238.307 | 233.533 | 263.795 | 535.170 | 334.285 |
| Million entries warm | generated-1000000 | extension | 1 | 227.202 | 226.550 | 226.419 | 227.447 | 242.796 | 486.277 | 527.280 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 215.750 | 216.516 | 214.274 | 214.710 | 247.861 | 399.587 | 442.372 |
| Million entries warm | generated-1000000 | default | 8 | 24.307 | 23.907 | 23.981 | 23.475 | 27.473 | 78.483 | — |
| Million entries warm | generated-1000000 | all | 8 | 221.566 | 222.338 | 109.613 | 102.753 | 219.864 | 220.093 | — |
| Million entries warm | generated-1000000 | extension | 8 | 92.833 | 92.722 | 92.593 | 92.927 | 101.101 | 190.703 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 87.117 | 86.840 | 85.878 | 86.481 | 101.222 | 159.729 | — |
| Production warm | linux-6.12 | default | 1 | 37.634 | 37.848 | 38.284 | 38.110 | 40.011 | 82.427 | — |
| Production warm | linux-6.12 | all | 1 | 32.749 | 31.892 | 31.791 | 32.416 | 35.550 | 73.965 | 51.318 |
| Production warm | linux-6.12 | extension | 1 | 29.251 | 29.086 | 30.500 | 30.975 | 31.138 | 53.416 | 66.929 |
| Production warm | linux-6.12 | regex | 1 | 28.545 | 28.732 | 28.732 | 28.433 | 34.312 | 55.342 | — |
| Production warm | linux-6.12 | metadata | 1 | 112.481 | 112.723 | 110.746 | 112.827 | 120.011 | 219.982 | 132.061 |
| Production warm | linux-6.12 | sorted | 1 | 47.966 | 47.393 | 47.174 | 47.228 | 51.460 | 87.764 | 64.711 |
| Production warm | linux-6.12 | traversal-only | 1 | 28.209 | 28.027 | 28.285 | 28.221 | 32.274 | 51.847 | 59.766 |
| Production warm | linux-6.12 | first | 1 | 0.654 | 0.613 | 0.660 | 0.617 | 0.643 | 1.374 | — |
| Production warm | linux-6.12 | startup | 1 | 0.615 | 0.591 | 0.618 | 0.585 | 0.613 | 0.972 | — |
| Production warm | linux-6.12 | default | 8 | 14.566 | 14.606 | 14.686 | 14.620 | 16.080 | 32.892 | — |
| Production warm | linux-6.12 | all | 8 | 12.900 | 12.955 | 12.960 | 12.976 | 14.792 | 26.723 | — |
| Production warm | linux-6.12 | extension | 8 | 11.801 | 11.726 | 11.919 | 11.933 | 13.178 | 25.658 | — |
| Production warm | linux-6.12 | regex | 8 | 11.847 | 11.636 | 11.710 | 11.766 | 14.132 | 26.193 | — |
| Production warm | linux-6.12 | metadata | 8 | 31.509 | 31.699 | 31.711 | 31.277 | 35.585 | 68.792 | — |
| Production warm | linux-6.12 | sorted | 8 | 29.144 | 30.268 | 30.068 | 29.393 | 31.489 | 41.582 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.593 | 11.575 | 11.653 | 11.554 | 13.757 | 23.478 | — |
| Production warm | linux-6.12 | first | 8 | 0.640 | 0.629 | 0.647 | 0.612 | 0.646 | 2.635 | — |
| Production warm | linux-6.12 | startup | 8 | 0.623 | 0.597 | 0.618 | 0.591 | 0.619 | 0.969 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 25.779 | 25.843 | 25.783 | 25.740 | 26.331 | 50.252 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 18.268 | 18.565 | 18.753 | 18.262 | 19.603 | 37.095 | 32.617 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 17.336 | 17.248 | 17.318 | 17.404 | 17.717 | 28.618 | 39.163 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.876 | 16.847 | 17.177 | 17.113 | 18.704 | 28.871 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 32.494 | 31.923 | 31.731 | 31.239 | 35.812 | 75.052 | 46.657 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 23.387 | 23.205 | 23.263 | 23.139 | 24.090 | 43.801 | 35.532 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.396 | 16.478 | 16.466 | 16.399 | 17.778 | 26.907 | 34.797 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.650 | 0.621 | 0.669 | 0.623 | 0.689 | 1.435 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.619 | 0.595 | 0.620 | 0.607 | 0.625 | 0.988 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.798 | 12.628 | 12.804 | 13.014 | 13.493 | 25.398 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.753 | 9.595 | 9.502 | 9.360 | 11.455 | 17.143 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.017 | 8.188 | 7.815 | 8.042 | 9.396 | 15.478 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.686 | 7.631 | 7.791 | 7.657 | 9.110 | 15.454 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 12.832 | 12.662 | 13.232 | 12.818 | 14.260 | 27.504 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.614 | 14.886 | 14.807 | 14.522 | 15.751 | 21.229 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.668 | 7.484 | 7.698 | 7.590 | 8.768 | 13.571 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.659 | 0.645 | 0.671 | 0.620 | 0.665 | 1.775 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.617 | 0.599 | 0.615 | 0.598 | 0.620 | 0.973 | — |
| Production cold | linux-6.12 | default | 1 | 486.861 | 490.668 | 498.623 | 491.422 | 497.312 | 579.545 | — |
| Production cold | linux-6.12 | all | 1 | 484.867 | 483.597 | 481.859 | 486.047 | 484.101 | 538.387 | 515.144 |
| Production cold | linux-6.12 | extension | 1 | 476.642 | 474.288 | 477.867 | 485.364 | 484.815 | 519.006 | 527.714 |
| Production cold | linux-6.12 | regex | 1 | 482.453 | 486.351 | 480.484 | 480.892 | 485.270 | 517.463 | — |
| Production cold | linux-6.12 | metadata | 1 | 656.656 | 651.829 | 654.642 | 656.452 | 667.060 | 795.155 | 691.311 |
| Production cold | linux-6.12 | sorted | 1 | 520.801 | 514.226 | 511.804 | 511.091 | 512.682 | 552.650 | 529.163 |
| Production cold | linux-6.12 | traversal-only | 1 | 476.100 | 484.954 | 482.338 | 484.474 | 484.704 | 515.295 | 531.223 |
| Production cold | linux-6.12 | first | 1 | 8.948 | 8.366 | 9.526 | 8.093 | 8.439 | 13.493 | — |
| Production cold | linux-6.12 | startup | 1 | 7.060 | 6.891 | 7.283 | 7.142 | 7.610 | 11.610 | — |
| Production cold | linux-6.12 | default | 8 | 86.488 | 85.315 | 87.119 | 86.185 | 87.235 | 110.509 | — |
| Production cold | linux-6.12 | all | 8 | 85.192 | 83.867 | 85.181 | 84.629 | 84.858 | 99.573 | — |
| Production cold | linux-6.12 | extension | 8 | 83.887 | 83.011 | 84.606 | 82.770 | 84.088 | 97.183 | — |
| Production cold | linux-6.12 | regex | 8 | 84.720 | 83.933 | 84.278 | 83.866 | 83.857 | 98.378 | — |
| Production cold | linux-6.12 | metadata | 8 | 140.240 | 138.647 | 139.047 | 138.042 | 140.274 | 187.061 | — |
| Production cold | linux-6.12 | sorted | 8 | 106.940 | 106.139 | 107.020 | 106.747 | 108.306 | 122.369 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 84.219 | 83.280 | 83.756 | 83.297 | 83.781 | 95.254 | — |
| Production cold | linux-6.12 | first | 8 | 9.182 | 8.135 | 9.441 | 8.496 | 8.048 | 14.469 | — |
| Production cold | linux-6.12 | startup | 8 | 7.333 | 6.697 | 7.561 | 6.921 | 7.696 | 11.461 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 404.358 | 400.356 | 411.466 | 400.470 | 412.276 | 437.658 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 393.871 | 390.962 | 390.514 | 388.847 | 386.986 | 414.581 | 414.705 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 379.750 | 379.433 | 382.642 | 380.740 | 381.596 | 409.611 | 416.490 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 394.117 | 389.929 | 390.238 | 390.735 | 391.325 | 413.066 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 453.407 | 458.121 | 454.802 | 458.931 | 454.335 | 517.728 | 477.710 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 406.852 | 403.611 | 410.595 | 402.980 | 406.232 | 425.583 | 421.070 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 388.777 | 391.986 | 397.977 | 392.897 | 389.784 | 417.457 | 420.980 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 9.464 | 8.347 | 9.483 | 8.523 | 8.523 | 13.584 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.380 | 7.063 | 7.382 | 6.936 | 7.902 | 11.902 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 78.536 | 77.746 | 78.105 | 77.331 | 75.071 | 91.172 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 70.605 | 69.991 | 69.707 | 69.113 | 70.201 | 80.125 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 73.402 | 72.915 | 74.129 | 72.749 | 74.282 | 84.492 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 80.942 | 74.682 | 74.573 | 74.348 | 77.023 | 85.834 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 87.851 | 88.178 | 90.291 | 86.886 | 88.481 | 109.424 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 85.511 | 83.598 | 86.098 | 85.457 | 84.728 | 94.327 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 74.934 | 76.230 | 74.114 | 72.402 | 74.119 | 84.103 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 9.320 | 8.660 | 9.429 | 8.338 | 8.820 | 14.707 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.128 | 6.709 | 7.559 | 6.975 | 8.037 | 11.599 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.842 | 10.788 | 10.844 | 10.809 | 12.396 | 23.789 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.489 | 10.382 | 10.499 | 10.368 | 11.573 | 22.967 | 20.588 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.629 | 10.515 | 10.610 | 10.512 | 11.675 | 23.896 | 23.596 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.206 | 10.105 | 10.187 | 10.090 | 11.478 | 17.215 | 22.267 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.380 | 6.582 | 6.546 | 6.654 | 9.343 | 13.019 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.275 | 6.291 | 6.175 | 6.317 | 8.727 | 12.053 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.275 | 6.191 | 6.312 | 6.252 | 8.766 | 13.106 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.844 | 5.751 | 5.703 | 5.728 | 8.521 | 11.340 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 395.889 | 393.166 | 394.686 | 395.501 | 397.058 | 420.211 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 405.137 | 404.110 | 404.886 | 403.593 | 405.921 | 427.734 | 421.839 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 395.633 | 397.729 | 398.639 | 401.919 | 404.421 | 427.517 | 425.472 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 398.155 | 401.571 | 398.226 | 403.843 | 404.426 | 410.115 | 432.915 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 68.571 | 67.071 | 67.667 | 66.805 | 73.356 | 84.655 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 66.139 | 64.502 | 66.566 | 64.629 | 69.249 | 76.980 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 64.959 | 63.953 | 64.653 | 63.328 | 68.008 | 76.402 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 64.871 | 62.956 | 64.542 | 62.842 | 67.796 | 73.623 | — |
