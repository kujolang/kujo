Of 39 previous losses, 21 now win. 18 still lose and 18 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.970443 | -0.372562 | 0.319395 | 7.211000 | -6 | 0 | -1280 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.047166 | -0.497357 | -0.164245 | 6.797000 | -12 | 0 | -1840 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.332751 | -1.059183 | 0.649552 | 2.517000 | -3 | 0 | -520 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.665464 | 0.822439 | 0.618872 | 3.099000 | -34 | -6 | -960 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 1.844145 | 0.319255 | 0.761391 | 2.497000 | -33 | -4 | -552 |
| Synthetic cold | generated-30000 | default | Kujo fd | 1 | -4.371650 | 0.766755 | 2.539433 | 11.523000 | -12 | 0 | -1112 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -3.066555 | 0.098386 | -2.145242 | 23.735000 | -12 | 0 | -1592 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | 8.963210 | 0.373931 | -3.372320 | 36.882000 | -7 | 0 | -1288 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 0.182624 | -3.864948 | 1.228784 | 23.551000 | -10 | 0 | -1080 |
| Synthetic cold | generated-30000 | first | kujo find | 1 | 0.660382 | -2.659733 | 0.167560 | 1.970000 | -7 | 0 | -1288 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 4.133977 | 0.976467 | -1.415063 | 18.203000 | 4 | -4 | 80 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.153959 | 2.974549 | 0.821158 | 17.403000 | -4 | -4 | -600 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | 2.301032 | -2.766644 | 1.046323 | 48.544000 | 106 | 4 | -168 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.987605 | -2.878573 | 0.306695 | 31.982000 | 114 | -3 | 592 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 0.778234 | -5.687847 | -0.981523 | 32.258000 | 94 | 2 | -320 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -6.146278 | 6.108762 | 8.856804 | 161.450000 | -18 | 0 | -1680 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 4.029169 | -10.557772 | -3.926112 | 406.108000 | -10 | 1 | -1008 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 42.964753 | -8.207091 | -4.028924 | 180.287000 | -14 | 0 | -1288 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 21.055358 | -4.770756 | 5.109330 | 181.667000 | -16 | 0 | -1848 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 8.407153 | 14.224066 | 1.914712 | 146.372000 | -4 | 0 | -528 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -12.164129 | 12.190122 | -2.701454 | 149.913000 | -10 | 0 | -1080 |
| Production cold | linux-6.12 | default | kujo find | 8 | 8.059358 | -0.595891 | 0.243999 | 178.439000 | -52 | -3 | -520 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 0.044431 | -2.759180 | 1.191151 | 176.527000 | -47 | -4 | -1168 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -3.103452 | 1.905897 | 1.090145 | 160.274000 | -27 | 0 | 88 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 10.068080 | -2.588844 | -1.109433 | 162.510000 | -19 | -2 | -208 |
| Production cold | linux-6.12 | metadata | kujo find | 8 | -10.551801 | 0.708470 | 1.427599 | 604.601000 | -29 | 2 | 112 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 24.427729 | 3.358650 | 1.178346 | 197.636000 | -26 | -5 | -168 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | -1.149703 | 0.464234 | -1.232110 | 197.192000 | -36 | -8 | -1088 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -4.174470 | 0.251933 | -3.200531 | 157.695000 | -26 | -3 | 592 |
| Production cold | linux-6.12 | first | kujo find | 8 | 0.470780 | -1.988775 | 0.535076 | 1.965000 | -6 | 0 | -1288 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 42.657416 | 27.946336 | 18.646333 | 131.880000 | 7 | 0 | 1568 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | 20.986840 | 4.873002 | 3.932983 | 131.847000 | 3 | 0 | 968 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 36.709600 | 14.506381 | 12.531805 | 115.005000 | -7 | 0 | -1288 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.945694 | 5.330779 | -0.152228 | 114.854000 | -13 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 19.626811 | 2.209886 | 10.994062 | 113.115000 | -4 | 0 | -528 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 14.986473 | 1.415492 | 4.286463 | 112.085000 | -10 | 0 | -1080 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -3.473331 | 3.589693 | -0.492381 | 141.413000 | -23 | -4 | 2032 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -2.886464 | 2.673041 | 2.581039 | 140.327000 | -26 | -4 | 1112 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | 10.292367 | 4.622723 | 1.130131 | 115.466000 | -16 | -4 | -168 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | -1.071505 | 0.550381 | 1.577778 | 115.156000 | -21 | -3 | -1088 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -1.907904 | 1.482641 | 1.725865 | 111.777000 | -18 | -3 | 88 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 8.785143 | -4.080373 | -1.368151 | 110.172000 | -20 | -3 | -1104 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -6.287543 | 1.983131 | -0.249453 | 229.434000 | -3 | -6 | 112 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -7.406494 | 0.220394 | 3.358644 | 228.086000 | -12 | -3 | -808 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 8.131483 | 1.437246 | 2.662015 | 130.503000 | -19 | -5 | -168 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 11.883379 | -2.623170 | -3.954236 | 111.377000 | -15 | -1 | 592 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 2.619981 | 0.858950 | 1.639221 | 115.165000 | -24 | -1 | -320 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 0.479842 | -6.777975 | -5.195520 | 96.087000 | -13 | 0 | -1392 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 17.893835 | -3.644438 | 1.774672 | 95.986000 | -18 | 0 | -1680 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -25.202037 | 8.516209 | -0.955021 | 94.101000 | -7 | 0 | -1288 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 6.627839 | -5.918494 | -5.537767 | 92.937000 | -13 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 16.393052 | 4.429940 | 0.095884 | 95.539000 | -6 | 0 | -1032 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | 7.254729 | 3.975569 | -3.446039 | 94.787000 | -12 | 0 | -1592 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -17.540159 | 1.065897 | 2.776723 | 94.259000 | -4 | 0 | -528 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 12.575989 | -11.075805 | -0.875710 | 93.133000 | -10 | 0 | -1080 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -4.181273 | 4.331963 | 10.757705 | 98.267000 | 5 | -5 | 88 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 3.359771 | 0.081508 | 8.792222 | 99.084000 | -13 | -5 | -832 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 18.662 | 3.242 | 14.829 | 15.420 | 16.295 |
| kujo-source | default | Kujo fd | 17.814 | 3.038 | 14.215 | 14.769 | 16.344 |
| kujo-source | default | Paired kujo find | 19.143 | 3.147 | 15.805 | 15.881 | 16.276 |
| kujo-source | default | Paired Kujo fd | 16.918 | 2.991 | 13.766 | 13.885 | 14.593 |
| kujo-source | default | Blood bfd | 19.173 | 3.390 | 15.525 | 15.647 | 15.927 |
| kujo-source | all | kujo find | 13.678 | 2.382 | 11.106 | 11.452 | 12.134 |
| kujo-source | all | Kujo fd | 11.525 | 2.128 | 9.372 | 9.402 | 9.576 |
| kujo-source | all | Paired kujo find | 13.503 | 2.391 | 10.802 | 11.077 | 13.040 |
| kujo-source | all | Paired Kujo fd | 11.567 | 2.155 | 8.987 | 9.346 | 9.412 |
| kujo-source | all | Blood bfd | 15.389 | 2.709 | 12.375 | 12.661 | 12.680 |
| kujo-source | extension | kujo find | 14.007 | 2.420 | 11.229 | 11.655 | 11.660 |
| kujo-source | extension | Kujo fd | 12.208 | 2.181 | 9.893 | 10.000 | 10.120 |
| kujo-source | extension | Paired kujo find | 13.374 | 2.411 | 10.879 | 10.963 | 12.021 |
| kujo-source | extension | Paired Kujo fd | 11.776 | 2.181 | 9.360 | 9.663 | 9.965 |
| kujo-source | extension | Blood bfd | 15.046 | 2.715 | 12.269 | 12.322 | 12.507 |
| kujo-source | regex | kujo find | 13.084 | 2.338 | 10.728 | 10.765 | 10.870 |
| kujo-source | regex | Kujo fd | 11.628 | 2.156 | 9.344 | 9.566 | 9.568 |
| kujo-source | regex | Paired kujo find | 13.175 | 2.359 | 10.617 | 10.619 | 10.908 |
| kujo-source | regex | Paired Kujo fd | 11.581 | 2.170 | 9.360 | 9.418 | 9.736 |
| kujo-source | regex | Blood bfd | 15.898 | 2.748 | 12.655 | 13.013 | 13.307 |
| kujo-source | metadata | kujo find | 14.342 | 2.863 | 10.791 | 11.479 | 11.498 |
| kujo-source | metadata | Kujo fd | 12.843 | 2.768 | 9.692 | 10.075 | 10.136 |
| kujo-source | metadata | Paired kujo find | 13.810 | 2.817 | 10.737 | 10.993 | 11.200 |
| kujo-source | metadata | Paired Kujo fd | 12.662 | 2.965 | 9.385 | 9.697 | 9.800 |
| kujo-source | metadata | Blood bfd | 15.879 | 3.382 | 12.312 | 12.448 | 12.651 |
| kujo-source | sorted | kujo find | 24.296 | 7.211 | 16.408 | 17.210 | 17.221 |
| kujo-source | sorted | Kujo fd | 24.171 | 6.797 | 16.625 | 17.374 | 18.395 |
| kujo-source | sorted | Paired kujo find | 23.976 | 7.110 | 16.336 | 16.667 | 16.866 |
| kujo-source | sorted | Paired Kujo fd | 24.335 | 6.981 | 17.029 | 17.167 | 18.353 |
| kujo-source | sorted | Blood bfd | 24.668 | 7.539 | 16.103 | 17.063 | 17.336 |
| kujo-source | traversal-only | kujo find | 14.758 | 2.517 | 11.757 | 12.308 | 12.905 |
| kujo-source | traversal-only | Kujo fd | 13.606 | 2.316 | 10.917 | 11.189 | 11.411 |
| kujo-source | traversal-only | Paired kujo find | 14.108 | 2.463 | 11.645 | 11.650 | 12.006 |
| kujo-source | traversal-only | Paired Kujo fd | 12.633 | 2.305 | 10.235 | 10.350 | 10.378 |
| kujo-source | traversal-only | Blood bfd | 15.817 | 2.880 | 12.659 | 13.062 | 13.227 |
| kujo-source | first | kujo find | 10.772 | 2.031 | 8.655 | 8.740 | 9.029 |
| kujo-source | first | Kujo fd | 9.073 | 1.777 | 7.288 | 7.459 | 7.612 |
| kujo-source | first | Paired kujo find | 10.747 | 2.028 | 8.358 | 8.682 | 9.222 |
| kujo-source | first | Paired Kujo fd | 8.643 | 1.703 | 6.257 | 6.940 | 7.022 |
| kujo-source | first | Blood bfd | 12.997 | 2.433 | 10.386 | 10.487 | 10.597 |
| kujo-source | startup | kujo find | 9.067 | 1.819 | 7.138 | 7.211 | 7.312 |
| kujo-source | startup | Kujo fd | 8.211 | 1.653 | 6.413 | 6.568 | 6.678 |
| kujo-source | startup | Paired kujo find | 8.636 | 1.785 | 6.851 | 6.946 | 7.013 |
| kujo-source | startup | Paired Kujo fd | 8.008 | 1.635 | 6.158 | 6.384 | 6.724 |
| kujo-source | startup | Blood bfd | 11.306 | 2.131 | 9.083 | 9.126 | 9.270 |
| generated-30000 | default | kujo find | 72.592 | 11.368 | 59.318 | 61.224 | 62.965 |
| generated-30000 | default | Kujo fd | 76.018 | 11.523 | 59.842 | 64.495 | 66.952 |
| generated-30000 | default | Paired kujo find | 75.252 | 11.755 | 62.363 | 63.382 | 63.575 |
| generated-30000 | default | Paired Kujo fd | 73.478 | 11.278 | 60.392 | 61.873 | 62.673 |
| generated-30000 | default | Blood bfd | 75.251 | 11.978 | 62.944 | 63.309 | 63.369 |
| generated-30000 | all | kujo find | 143.504 | 24.871 | 117.818 | 118.633 | 198.178 |
| generated-30000 | all | Kujo fd | 140.517 | 24.234 | 115.379 | 116.107 | 118.905 |
| generated-30000 | all | Paired kujo find | 143.405 | 24.724 | 117.152 | 118.728 | 122.722 |
| generated-30000 | all | Paired Kujo fd | 142.278 | 24.573 | 115.667 | 117.705 | 121.078 |
| generated-30000 | all | Blood bfd | 146.997 | 26.292 | 118.060 | 120.637 | 121.468 |
| generated-30000 | extension | kujo find | 143.460 | 23.950 | 118.073 | 119.515 | 121.751 |
| generated-30000 | extension | Kujo fd | 143.671 | 23.735 | 118.002 | 120.032 | 120.098 |
| generated-30000 | extension | Paired kujo find | 140.731 | 23.997 | 116.563 | 116.631 | 117.163 |
| generated-30000 | extension | Paired Kujo fd | 145.816 | 24.109 | 117.420 | 121.715 | 122.309 |
| generated-30000 | extension | Blood bfd | 143.573 | 24.865 | 118.295 | 118.687 | 119.837 |
| generated-30000 | regex | kujo find | 143.569 | 23.672 | 119.176 | 119.906 | 120.836 |
| generated-30000 | regex | Kujo fd | 140.814 | 23.710 | 116.813 | 117.104 | 122.966 |
| generated-30000 | regex | Paired kujo find | 144.183 | 24.312 | 119.039 | 119.871 | 136.431 |
| generated-30000 | regex | Paired Kujo fd | 141.580 | 24.020 | 115.562 | 117.354 | 118.345 |
| generated-30000 | regex | Blood bfd | 147.600 | 26.649 | 119.513 | 120.085 | 121.370 |
| generated-30000 | metadata | kujo find | 250.860 | 126.410 | 120.789 | 124.956 | 124.959 |
| generated-30000 | metadata | Kujo fd | 243.652 | 125.279 | 118.001 | 118.220 | 118.684 |
| generated-30000 | metadata | Paired kujo find | 248.176 | 125.911 | 117.217 | 122.265 | 122.952 |
| generated-30000 | metadata | Paired Kujo fd | 247.915 | 125.558 | 119.934 | 122.357 | 124.353 |
| generated-30000 | metadata | Blood bfd | 254.871 | 129.971 | 123.618 | 124.900 | 125.773 |
| generated-30000 | sorted | kujo find | 160.915 | 36.882 | 121.904 | 124.033 | 124.993 |
| generated-30000 | sorted | Kujo fd | 156.391 | 37.634 | 118.259 | 119.929 | 121.186 |
| generated-30000 | sorted | Paired kujo find | 164.287 | 37.109 | 120.280 | 126.855 | 127.178 |
| generated-30000 | sorted | Paired Kujo fd | 157.158 | 36.548 | 120.098 | 120.303 | 120.610 |
| generated-30000 | sorted | Blood bfd | 160.541 | 38.504 | 121.107 | 121.215 | 135.802 |
| generated-30000 | traversal-only | kujo find | 142.092 | 23.892 | 116.968 | 118.200 | 120.473 |
| generated-30000 | traversal-only | Kujo fd | 143.477 | 23.551 | 119.634 | 119.926 | 122.037 |
| generated-30000 | traversal-only | Paired kujo find | 144.266 | 23.616 | 118.701 | 120.550 | 120.650 |
| generated-30000 | traversal-only | Paired Kujo fd | 142.249 | 23.758 | 118.266 | 118.399 | 119.464 |
| generated-30000 | traversal-only | Blood bfd | 147.342 | 25.440 | 121.286 | 121.902 | 128.272 |
| generated-30000 | first | kujo find | 10.287 | 1.970 | 8.182 | 8.210 | 8.732 |
| generated-30000 | first | Kujo fd | 8.934 | 1.763 | 6.775 | 7.181 | 7.630 |
| generated-30000 | first | Paired kujo find | 10.119 | 1.940 | 8.055 | 8.098 | 8.293 |
| generated-30000 | first | Paired Kujo fd | 8.406 | 1.763 | 6.576 | 6.643 | 7.074 |
| generated-30000 | first | Blood bfd | 12.947 | 2.284 | 10.305 | 10.579 | 10.974 |
| generated-30000 | startup | kujo find | 8.393 | 1.778 | 6.499 | 6.615 | 6.679 |
| generated-30000 | startup | Kujo fd | 8.019 | 1.634 | 6.019 | 6.385 | 6.726 |
| generated-30000 | startup | Paired kujo find | 8.540 | 1.792 | 6.607 | 6.773 | 6.811 |
| generated-30000 | startup | Paired Kujo fd | 7.404 | 1.699 | 5.705 | 5.806 | 6.053 |
| generated-30000 | startup | Blood bfd | 10.997 | 2.106 | 8.674 | 8.891 | 9.213 |
| linux-6.12 | default | kujo find | 1203.776 | 160.872 | 1009.918 | 1042.565 | 1050.739 |
| linux-6.12 | default | Kujo fd | 1218.452 | 161.450 | 1046.717 | 1057.002 | 1125.061 |
| linux-6.12 | default | Paired kujo find | 1216.969 | 160.779 | 1034.786 | 1056.190 | 1077.024 |
| linux-6.12 | default | Paired Kujo fd | 1209.595 | 159.492 | 1044.705 | 1050.160 | 1125.371 |
| linux-6.12 | default | Blood bfd | 1212.343 | 161.171 | 1046.516 | 1051.172 | 1066.179 |
| linux-6.12 | all | kujo find | 1212.241 | 153.291 | 1039.136 | 1058.950 | 1076.824 |
| linux-6.12 | all | Kujo fd | 1208.860 | 153.570 | 1050.914 | 1056.692 | 1081.077 |
| linux-6.12 | all | Paired kujo find | 1206.171 | 152.603 | 1048.077 | 1053.568 | 1069.755 |
| linux-6.12 | all | Paired Kujo fd | 1208.041 | 153.401 | 1043.638 | 1054.626 | 1071.565 |
| linux-6.12 | all | Blood bfd | 1234.858 | 158.034 | 1047.830 | 1074.968 | 1088.387 |
| linux-6.12 | extension | kujo find | 1198.525 | 149.395 | 1041.237 | 1048.976 | 1070.516 |
| linux-6.12 | extension | Kujo fd | 1196.174 | 149.956 | 1034.632 | 1044.547 | 1085.469 |
| linux-6.12 | extension | Paired kujo find | 1201.163 | 149.813 | 1044.386 | 1052.574 | 1062.817 |
| linux-6.12 | extension | Paired Kujo fd | 1212.930 | 148.980 | 1044.640 | 1063.950 | 1073.537 |
| linux-6.12 | extension | Blood bfd | 1219.188 | 151.342 | 1038.976 | 1067.083 | 1075.097 |
| linux-6.12 | regex | kujo find | 1195.041 | 149.796 | 1028.624 | 1046.615 | 1049.708 |
| linux-6.12 | regex | Kujo fd | 1181.373 | 150.559 | 1028.342 | 1031.252 | 1047.739 |
| linux-6.12 | regex | Paired kujo find | 1199.694 | 149.919 | 1033.988 | 1049.775 | 1085.079 |
| linux-6.12 | regex | Paired Kujo fd | 1214.295 | 149.481 | 1048.150 | 1064.571 | 1076.563 |
| linux-6.12 | regex | Blood bfd | 1204.507 | 156.437 | 1028.375 | 1044.217 | 1065.902 |
| linux-6.12 | metadata | kujo find | 1466.391 | 406.108 | 1045.991 | 1061.351 | 1062.971 |
| linux-6.12 | metadata | Kujo fd | 1452.141 | 406.791 | 1036.966 | 1047.962 | 1060.544 |
| linux-6.12 | metadata | Paired kujo find | 1470.317 | 409.248 | 1058.139 | 1060.531 | 1099.261 |
| linux-6.12 | metadata | Paired Kujo fd | 1469.313 | 407.815 | 1040.692 | 1061.498 | 1076.252 |
| linux-6.12 | metadata | Blood bfd | 1476.948 | 415.970 | 1045.048 | 1062.380 | 1073.255 |
| linux-6.12 | sorted | kujo find | 1248.113 | 180.287 | 1059.486 | 1068.964 | 1120.534 |
| linux-6.12 | sorted | Kujo fd | 1251.550 | 181.667 | 1062.661 | 1072.679 | 1110.613 |
| linux-6.12 | sorted | Paired kujo find | 1252.142 | 179.860 | 1035.544 | 1073.045 | 1115.677 |
| linux-6.12 | sorted | Paired Kujo fd | 1246.440 | 179.529 | 1043.041 | 1068.525 | 1111.393 |
| linux-6.12 | sorted | Blood bfd | 1256.320 | 184.570 | 1047.370 | 1073.360 | 1097.370 |
| linux-6.12 | traversal-only | kujo find | 1226.106 | 146.372 | 1051.187 | 1073.961 | 1107.030 |
| linux-6.12 | traversal-only | Kujo fd | 1224.072 | 149.913 | 1051.746 | 1075.438 | 1078.438 |
| linux-6.12 | traversal-only | Paired kujo find | 1224.191 | 147.624 | 1053.942 | 1074.057 | 1081.778 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1226.774 | 148.132 | 1052.891 | 1078.642 | 1102.188 |
| linux-6.12 | traversal-only | Blood bfd | 1211.882 | 154.202 | 1037.530 | 1058.708 | 1113.027 |
| linux-6.12 | first | kujo find | 10.706 | 1.977 | 8.513 | 8.752 | 8.841 |
| linux-6.12 | first | Kujo fd | 9.076 | 1.745 | 7.148 | 7.331 | 7.535 |
| linux-6.12 | first | Paired kujo find | 10.405 | 1.928 | 8.354 | 8.452 | 8.587 |
| linux-6.12 | first | Paired Kujo fd | 8.647 | 1.814 | 6.388 | 6.926 | 7.405 |
| linux-6.12 | first | Blood bfd | 13.161 | 2.348 | 10.586 | 10.813 | 11.076 |
| linux-6.12 | startup | kujo find | 9.058 | 1.796 | 7.088 | 7.262 | 13.707 |
| linux-6.12 | startup | Kujo fd | 8.309 | 1.694 | 6.405 | 6.598 | 6.910 |
| linux-6.12 | startup | Paired kujo find | 8.908 | 1.701 | 6.854 | 7.052 | 7.289 |
| linux-6.12 | startup | Paired Kujo fd | 7.993 | 1.641 | 6.067 | 6.361 | 6.687 |
| linux-6.12 | startup | Blood bfd | 11.408 | 2.085 | 9.140 | 9.323 | 9.418 |
| kubernetes-v1.32.0 | default | kujo find | 1070.413 | 131.880 | 901.194 | 938.533 | 987.244 |
| kubernetes-v1.32.0 | default | Kujo fd | 1047.340 | 131.847 | 902.592 | 915.493 | 936.009 |
| kubernetes-v1.32.0 | default | Paired kujo find | 1051.767 | 131.956 | 900.228 | 918.707 | 965.205 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 1043.407 | 133.186 | 904.349 | 910.314 | 945.390 |
| kubernetes-v1.32.0 | default | Blood bfd | 1042.467 | 130.720 | 903.198 | 911.621 | 950.779 |
| kubernetes-v1.32.0 | all | kujo find | 1020.617 | 115.005 | 886.580 | 905.612 | 913.669 |
| kubernetes-v1.32.0 | all | Kujo fd | 1011.442 | 114.854 | 883.116 | 896.588 | 920.786 |
| kubernetes-v1.32.0 | all | Paired kujo find | 1008.086 | 114.948 | 885.745 | 893.138 | 906.422 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 1011.594 | 114.894 | 879.898 | 897.246 | 910.745 |
| kubernetes-v1.32.0 | all | Blood bfd | 1006.111 | 116.833 | 884.732 | 889.278 | 913.047 |
| kubernetes-v1.32.0 | extension | kujo find | 1005.950 | 112.769 | 884.551 | 894.749 | 916.395 |
| kubernetes-v1.32.0 | extension | Kujo fd | 999.789 | 112.332 | 880.316 | 887.457 | 893.121 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 1009.495 | 112.731 | 883.331 | 896.076 | 900.735 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 1008.119 | 112.694 | 871.861 | 895.286 | 907.478 |
| kubernetes-v1.32.0 | extension | Blood bfd | 1015.429 | 113.245 | 896.395 | 902.184 | 928.267 |
| kubernetes-v1.32.0 | regex | kujo find | 1005.839 | 112.311 | 883.629 | 893.365 | 904.245 |
| kubernetes-v1.32.0 | regex | Kujo fd | 1000.449 | 111.456 | 884.104 | 888.278 | 897.555 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 1004.125 | 113.114 | 880.409 | 891.011 | 905.892 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 1001.501 | 113.109 | 882.929 | 889.987 | 904.498 |
| kubernetes-v1.32.0 | regex | Blood bfd | 1017.146 | 116.353 | 897.305 | 900.337 | 909.861 |
| kubernetes-v1.32.0 | metadata | kujo find | 1073.988 | 184.551 | 885.251 | 891.177 | 901.469 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1078.106 | 186.624 | 889.501 | 891.482 | 916.128 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1090.695 | 184.484 | 884.628 | 907.172 | 924.042 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1085.787 | 185.660 | 890.913 | 900.127 | 924.369 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1096.162 | 189.613 | 896.749 | 907.240 | 970.985 |
| kubernetes-v1.32.0 | sorted | kujo find | 1019.844 | 126.904 | 886.527 | 892.189 | 912.595 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 1020.217 | 127.321 | 890.155 | 892.394 | 914.328 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 1044.186 | 126.726 | 889.774 | 917.460 | 969.881 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 1020.416 | 125.645 | 893.061 | 895.894 | 955.758 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 1029.152 | 129.086 | 889.443 | 900.066 | 916.642 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 1020.220 | 113.115 | 889.701 | 907.105 | 929.800 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 1019.426 | 112.085 | 901.897 | 904.629 | 922.687 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 1009.226 | 113.173 | 891.093 | 896.270 | 911.529 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 1015.139 | 111.842 | 886.599 | 903.879 | 907.686 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 1018.010 | 113.495 | 893.072 | 904.162 | 906.131 |
| kubernetes-v1.32.0 | first | kujo find | 11.643 | 2.048 | 8.951 | 9.451 | 9.807 |
| kubernetes-v1.32.0 | first | Kujo fd | 9.671 | 1.886 | 7.647 | 7.732 | 7.902 |
| kubernetes-v1.32.0 | first | Paired kujo find | 11.132 | 2.033 | 8.905 | 9.154 | 9.341 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 9.293 | 1.850 | 7.191 | 7.370 | 8.252 |
| kubernetes-v1.32.0 | first | Blood bfd | 13.645 | 2.289 | 10.964 | 11.356 | 11.440 |
| kubernetes-v1.32.0 | startup | kujo find | 9.771 | 1.856 | 7.446 | 7.946 | 8.314 |
| kubernetes-v1.32.0 | startup | Kujo fd | 8.724 | 1.759 | 6.829 | 6.984 | 7.127 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 9.626 | 1.840 | 7.358 | 7.793 | 7.941 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 8.389 | 1.766 | 6.607 | 6.666 | 7.560 |
| kubernetes-v1.32.0 | startup | Blood bfd | 12.017 | 2.204 | 9.633 | 9.883 | 10.087 |
| generated-wide-16384 | default | kujo find | 777.488 | 96.087 | 9.403 | 681.217 | 683.440 |
| generated-wide-16384 | default | Kujo fd | 780.622 | 95.986 | 671.150 | 686.557 | 696.423 |
| generated-wide-16384 | default | Paired kujo find | 782.684 | 95.964 | 677.410 | 686.254 | 690.212 |
| generated-wide-16384 | default | Paired Kujo fd | 778.847 | 95.145 | 669.698 | 684.280 | 751.426 |
| generated-wide-16384 | default | Blood bfd | 784.266 | 96.285 | 679.073 | 688.940 | 703.455 |
| generated-wide-16384 | all | kujo find | 785.107 | 94.101 | 669.812 | 691.006 | 703.730 |
| generated-wide-16384 | all | Kujo fd | 770.672 | 92.937 | 669.591 | 677.282 | 689.173 |
| generated-wide-16384 | all | Paired kujo find | 786.062 | 94.968 | 672.553 | 691.002 | 713.680 |
| generated-wide-16384 | all | Paired Kujo fd | 776.210 | 94.113 | 678.795 | 683.011 | 688.384 |
| generated-wide-16384 | all | Blood bfd | 776.590 | 95.980 | 672.290 | 680.613 | 702.706 |
| generated-wide-16384 | extension | kujo find | 783.978 | 95.539 | 683.028 | 687.773 | 746.681 |
| generated-wide-16384 | extension | Kujo fd | 783.524 | 94.787 | 683.165 | 689.138 | 699.303 |
| generated-wide-16384 | extension | Paired kujo find | 783.882 | 95.110 | 686.223 | 689.787 | 702.044 |
| generated-wide-16384 | extension | Paired Kujo fd | 786.970 | 94.619 | 674.477 | 693.793 | 699.608 |
| generated-wide-16384 | extension | Blood bfd | 779.548 | 96.976 | 677.879 | 683.107 | 709.501 |
| generated-wide-16384 | traversal-only | kujo find | 788.605 | 94.259 | 676.039 | 693.682 | 707.648 |
| generated-wide-16384 | traversal-only | Kujo fd | 776.464 | 93.133 | 675.359 | 682.839 | 745.467 |
| generated-wide-16384 | traversal-only | Paired kujo find | 785.829 | 94.545 | 688.013 | 692.139 | 704.968 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 777.339 | 93.623 | 674.454 | 683.380 | 700.007 |
| generated-wide-16384 | traversal-only | Blood bfd | 787.539 | 95.360 | 687.263 | 691.219 | 696.264 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.291 | 1.168 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 3.718 | 1.245 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 3.424 | 1.083 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.481 | 1.119 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 3.485 | 1.107 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.930 | 0.537 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.982 | 0.563 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.973 | 0.550 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.791 | 0.484 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.798 | 0.457 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 3.458 | 1.129 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 3.485 | 1.071 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 3.240 | 1.182 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 3.355 | 1.112 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 4.642 | 1.879 | 5.876 |
| source | kujo | warm | 8 | 0 | 30 | 0.872 | 0.574 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.763 | 0.469 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.768 | 0.474 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.761 | 0.492 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 1.231 | 0.759 | 4.328 |
| wide | kujo | cold | 1 | 0 | 8210 | 940.006 | 160.007 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 966.141 | 148.330 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 956.043 | 153.389 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 963.780 | 151.900 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 937.863 | 144.395 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 210.200 | 104.370 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 208.642 | 103.503 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 211.099 | 104.164 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 221.866 | 110.292 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 200.809 | 99.516 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1310.591 | 204.340 | 8.045 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1285.253 | 221.837 | 8.847 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1291.054 | 202.455 | 23.119 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1357.195 | 208.432 | 8.293 |
| wide | bfd | cold | 8 | 7 | 8198 | 1310.105 | 215.514 | 7.921 |
| wide | kujo | warm | 8 | 7 | 8210 | 370.594 | 182.837 | 3.986 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 360.297 | 180.938 | 3.833 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 359.344 | 179.760 | 3.896 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 364.506 | 182.512 | 4.146 |
| wide | bfd | warm | 8 | 7 | 8198 | 358.698 | 181.277 | 6.298 |
| source-default | kujo | cold | 1 | 0 | 30 | 3.349 | 3.691 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 3.773 | 3.781 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 3.524 | 3.792 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.741 | 4.212 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 3.596 | 3.606 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.787 | 0.862 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.805 | 0.905 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.766 | 0.905 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.801 | 0.908 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.814 | 0.813 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 3.448 | 3.529 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 3.601 | 3.594 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 3.564 | 3.700 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 3.702 | 4.322 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 4.761 | 3.923 | 8.134 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.799 | 0.907 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.738 | 0.913 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.747 | 0.885 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.794 | 0.884 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.194 | 1.131 | 5.282 |
| generated-default | kujo | cold | 1 | 0 | 314 | 37.947 | 33.919 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 39.197 | 33.434 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 39.924 | 35.737 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 37.205 | 33.395 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 37.871 | 33.428 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 8.621 | 4.329 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 10.007 | 5.041 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 8.956 | 4.440 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 8.924 | 4.419 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 9.975 | 4.898 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 152.351 | 64.411 | 121.521 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 146.735 | 82.947 | 164.751 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 113.724 | 74.425 | 129.571 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 118.597 | 81.725 | 142.888 |
| generated-default | bfd | cold | 8 | 7 | 314 | 93.394 | 93.525 | 135.055 |
| generated-default | kujo | warm | 8 | 7 | 314 | 14.527 | 6.983 | 74.172 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 13.255 | 6.951 | 83.297 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 13.860 | 6.718 | 70.519 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 14.077 | 7.541 | 92.561 |
| generated-default | bfd | warm | 8 | 7 | 314 | 15.620 | 7.272 | 112.022 |
