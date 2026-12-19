Of 39 previous losses, 28 now win. 11 still lose and 25 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | kujo find | 1 | -2.158893 | 0.163147 | 1.321668 | 4.040000 | -7 | 0 | -792 |
| Synthetic cold | kujo-source | all | kujo find | 1 | -0.443109 | 0.046410 | 0.345422 | 2.956000 | -6 | 0 | -1272 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.970443 | -1.662861 | -0.537562 | 9.139000 | -8 | 0 | -1272 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.047166 | -2.231250 | -2.174795 | 8.662000 | -14 | 0 | -1840 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.332751 | -0.497141 | -0.077047 | 3.037000 | -3 | 0 | -504 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -0.560237 | 0.072218 | 0.154057 | 3.897000 | -36 | -6 | -808 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.665464 | -0.086221 | -0.424732 | 4.052000 | -34 | -8 | -1024 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 1.844145 | -0.549010 | -0.235897 | 3.099000 | -36 | -7 | -536 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | -9.166660 | 4.636637 | 9.844695 | 33.702000 | -8 | 0 | -1320 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | 8.963210 | -2.289995 | 3.481062 | 50.685000 | -7 | 0 | -1280 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 0.182624 | -4.001728 | 3.209059 | 33.280000 | -10 | 0 | -1080 |
| Synthetic cold | generated-30000 | first | kujo find | 1 | 0.660382 | -0.695161 | 0.601578 | 2.433000 | -7 | 0 | -1280 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 4.133977 | 0.084298 | 0.020316 | 23.408000 | 35 | -6 | 88 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.153959 | -1.135224 | -0.717734 | 23.128000 | 39 | -9 | -592 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | -5.417823 | 0.614844 | 0.867816 | 47.261000 | 53 | -32 | -824 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | 2.301032 | -0.766297 | -0.334324 | 65.779000 | 55 | -8 | -152 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.987605 | 1.241028 | 0.276777 | 47.883000 | 69 | -9 | 616 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 0.778234 | -0.228304 | -0.963930 | 47.029000 | 53 | -15 | -312 |
| Production cold | linux-6.12 | default | kujo find | 1 | -7.457937 | 9.540089 | 17.113741 | 223.440000 | -14 | 0 | -1384 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -6.146278 | 2.662996 | -0.243320 | 226.538000 | -18 | 0 | -1680 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -5.657109 | 3.198743 | -11.568054 | 205.710000 | -13 | 1 | -1592 |
| Production cold | linux-6.12 | regex | kujo find | 1 | -6.704335 | 12.524530 | 23.646917 | 206.396000 | -9 | -1 | -1320 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | -0.904094 | 19.967983 | 18.117510 | 204.054000 | -15 | -1 | -1864 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 4.029169 | -18.111453 | 15.480554 | 757.527000 | -11 | -2 | -1000 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 42.964753 | -4.038351 | 6.417557 | 247.690000 | -6 | 1 | -1280 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 21.055358 | -3.516767 | -13.761505 | 241.796000 | -11 | 0 | -1848 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 8.407153 | 7.396717 | -12.032217 | 231.589000 | -3 | 0 | -512 |
| Production cold | linux-6.12 | default | kujo find | 8 | 8.059358 | -4.020699 | -7.774275 | 346.685000 | -23 | 2 | -504 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 0.044431 | 7.026706 | 9.820064 | 346.809000 | -27 | -6 | -1160 |
| Production cold | linux-6.12 | all | kujo find | 8 | -18.145018 | 2.178110 | 2.328317 | 332.529000 | -5 | -28 | -152 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -3.103452 | 9.334334 | 5.054726 | 321.061000 | -32 | -13 | 104 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -2.394097 | 20.242181 | 12.567324 | 322.373000 | -39 | -22 | -824 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 10.068080 | -3.819600 | -2.830722 | 323.755000 | -12 | -15 | -192 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 24.427729 | -21.362156 | 8.481244 | 368.662000 | -6 | -42 | -152 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | -12.588089 | 0.426987 | -0.186797 | 319.933000 | -15 | -23 | -312 |
| Production cold | linux-6.12 | first | kujo find | 8 | 0.470780 | -1.087909 | 0.311673 | 2.907000 | -6 | 0 | -1280 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 42.657416 | 2.545537 | 3.403158 | 201.648000 | 8 | 0 | 1568 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | 20.986840 | -12.694831 | -16.835327 | 201.282000 | 4 | 0 | 976 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 36.709600 | 2.695289 | -20.698855 | 182.407000 | -7 | 0 | -1280 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.945694 | 16.651862 | 27.568260 | 176.686000 | -11 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -1.751869 | 9.153298 | 7.086539 | 177.086000 | -12 | 0 | -1592 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | -33.353559 | 19.063272 | 31.820482 | 200.631000 | -13 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 19.626811 | -11.076981 | -36.747191 | 178.390000 | -3 | 0 | -512 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 14.986473 | 21.319733 | 25.931929 | 178.679000 | -10 | 0 | -1080 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -3.473331 | 26.090113 | 28.341819 | 243.158000 | -13 | 6 | 2040 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -2.886464 | 17.529590 | -7.617251 | 242.043000 | -26 | -5 | 1120 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | 10.292367 | -1.223472 | -2.486737 | 211.140000 | -8 | -5 | -152 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -1.907904 | 3.720713 | 1.397420 | 206.250000 | -5 | -14 | 104 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -8.503107 | 2.261553 | -4.194633 | 207.120000 | -14 | -16 | -824 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -7.067526 | 7.482391 | 2.505302 | 207.222000 | -18 | -6 | -192 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 8.785143 | 0.002970 | 1.778456 | 206.523000 | -22 | 1 | -1096 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -6.287543 | 6.878364 | 7.262275 | 419.745000 | -1 | -21 | 128 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -7.406494 | 15.215686 | 14.595248 | 420.132000 | -4 | -7 | -800 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 8.131483 | 0.214564 | -4.814792 | 225.263000 | -8 | -2 | -152 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | -1.403474 | 3.900818 | -0.542612 | 224.854000 | -16 | -1 | -1080 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 11.883379 | 0.936420 | -0.769330 | 206.658000 | 5 | -8 | 616 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 2.619981 | 1.545964 | 3.920640 | 206.650000 | -8 | -15 | -312 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 0.479842 | -15.656266 | -8.930867 | 137.489000 | -13 | 0 | -1384 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 17.893835 | -6.425679 | 1.563310 | 139.968000 | -18 | 0 | -1680 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 6.627839 | -5.879344 | 3.551587 | 136.281000 | -13 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 16.393052 | -8.060892 | -7.091055 | 139.139000 | -6 | 0 | -1024 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | 7.254729 | -14.645383 | -18.378888 | 133.584000 | -12 | 0 | -1592 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 12.575989 | -2.080130 | 4.402536 | 132.837000 | -10 | 0 | -1080 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 3.359771 | -9.117554 | 26.437850 | 179.972000 | 1 | -10 | -824 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 13.324 | 4.040 | 8.126 | 9.520 | 10.287 |
| kujo-source | default | Kujo fd | 11.404 | 3.771 | 7.485 | 7.633 | 7.742 |
| kujo-source | default | Paired kujo find | 12.002 | 3.850 | 7.952 | 8.152 | 8.395 |
| kujo-source | default | Paired Kujo fd | 11.379 | 3.790 | 7.544 | 7.589 | 7.779 |
| kujo-source | default | Blood bfd | 13.161 | 3.976 | 9.070 | 9.199 | 10.110 |
| kujo-source | all | kujo find | 10.544 | 2.956 | 6.192 | 7.613 | 8.590 |
| kujo-source | all | Kujo fd | 7.974 | 2.742 | 5.013 | 5.301 | 10.412 |
| kujo-source | all | Paired kujo find | 10.199 | 3.086 | 6.183 | 6.942 | 7.437 |
| kujo-source | all | Paired Kujo fd | 8.297 | 2.765 | 5.338 | 5.532 | 6.915 |
| kujo-source | all | Blood bfd | 10.498 | 3.383 | 7.115 | 7.224 | 9.898 |
| kujo-source | extension | kujo find | 9.443 | 2.959 | 6.406 | 6.484 | 6.536 |
| kujo-source | extension | Kujo fd | 8.579 | 2.715 | 5.383 | 5.671 | 6.299 |
| kujo-source | extension | Paired kujo find | 10.082 | 3.198 | 6.389 | 6.884 | 7.376 |
| kujo-source | extension | Paired Kujo fd | 8.856 | 2.889 | 5.579 | 5.967 | 6.027 |
| kujo-source | extension | Blood bfd | 10.914 | 3.396 | 7.496 | 7.508 | 7.752 |
| kujo-source | regex | kujo find | 9.081 | 2.948 | 6.033 | 6.259 | 6.656 |
| kujo-source | regex | Kujo fd | 7.809 | 2.717 | 4.858 | 5.017 | 5.102 |
| kujo-source | regex | Paired kujo find | 9.147 | 2.970 | 5.873 | 6.177 | 6.257 |
| kujo-source | regex | Paired Kujo fd | 8.164 | 2.742 | 5.301 | 5.428 | 5.479 |
| kujo-source | regex | Blood bfd | 10.985 | 3.560 | 7.070 | 7.403 | 7.556 |
| kujo-source | metadata | kujo find | 11.124 | 3.967 | 6.572 | 7.157 | 8.029 |
| kujo-source | metadata | Kujo fd | 9.287 | 3.826 | 5.318 | 5.461 | 5.556 |
| kujo-source | metadata | Paired kujo find | 11.051 | 4.148 | 6.326 | 6.806 | 6.977 |
| kujo-source | metadata | Paired Kujo fd | 9.476 | 3.737 | 5.434 | 5.750 | 5.774 |
| kujo-source | metadata | Blood bfd | 11.465 | 4.411 | 7.019 | 7.114 | 7.364 |
| kujo-source | sorted | kujo find | 17.288 | 9.139 | 7.873 | 8.149 | 8.551 |
| kujo-source | sorted | Kujo fd | 16.719 | 8.662 | 7.687 | 8.057 | 9.620 |
| kujo-source | sorted | Paired kujo find | 17.825 | 9.100 | 7.790 | 8.725 | 34.839 |
| kujo-source | sorted | Paired Kujo fd | 18.894 | 8.872 | 7.641 | 9.971 | 10.162 |
| kujo-source | sorted | Blood bfd | 18.951 | 10.578 | 8.260 | 8.373 | 12.663 |
| kujo-source | traversal-only | kujo find | 10.070 | 3.037 | 6.670 | 7.033 | 7.327 |
| kujo-source | traversal-only | Kujo fd | 8.770 | 2.745 | 5.898 | 5.937 | 6.471 |
| kujo-source | traversal-only | Paired kujo find | 10.147 | 3.176 | 6.959 | 6.984 | 7.365 |
| kujo-source | traversal-only | Paired Kujo fd | 9.041 | 2.885 | 6.098 | 6.156 | 6.239 |
| kujo-source | traversal-only | Blood bfd | 10.567 | 3.392 | 7.108 | 7.175 | 9.344 |
| kujo-source | first | kujo find | 7.465 | 2.511 | 4.942 | 4.954 | 5.053 |
| kujo-source | first | Kujo fd | 6.296 | 2.359 | 3.937 | 3.947 | 4.010 |
| kujo-source | first | Paired kujo find | 7.589 | 2.569 | 4.937 | 5.020 | 5.282 |
| kujo-source | first | Paired Kujo fd | 6.620 | 2.353 | 4.062 | 4.265 | 4.273 |
| kujo-source | first | Blood bfd | 8.795 | 2.822 | 5.882 | 5.925 | 5.973 |
| kujo-source | startup | kujo find | 6.368 | 2.287 | 4.002 | 4.081 | 4.115 |
| kujo-source | startup | Kujo fd | 5.585 | 2.102 | 3.380 | 3.465 | 3.710 |
| kujo-source | startup | Paired kujo find | 6.354 | 2.247 | 3.930 | 4.008 | 4.229 |
| kujo-source | startup | Paired Kujo fd | 5.645 | 2.208 | 3.437 | 3.447 | 3.592 |
| kujo-source | startup | Blood bfd | 7.857 | 2.642 | 5.144 | 5.186 | 5.535 |
| generated-30000 | default | kujo find | 50.185 | 16.715 | 31.923 | 33.430 | 34.615 |
| generated-30000 | default | Kujo fd | 50.101 | 16.271 | 31.624 | 33.697 | 35.970 |
| generated-30000 | default | Paired kujo find | 49.176 | 16.298 | 32.704 | 33.396 | 33.668 |
| generated-30000 | default | Paired Kujo fd | 47.781 | 15.555 | 31.874 | 31.899 | 32.588 |
| generated-30000 | default | Blood bfd | 50.613 | 16.576 | 33.169 | 33.769 | 35.502 |
| generated-30000 | all | kujo find | 96.032 | 35.340 | 60.649 | 60.785 | 61.976 |
| generated-30000 | all | Kujo fd | 98.367 | 35.535 | 62.678 | 62.732 | 66.341 |
| generated-30000 | all | Paired kujo find | 99.473 | 35.107 | 63.816 | 64.567 | 70.260 |
| generated-30000 | all | Paired Kujo fd | 100.011 | 35.123 | 62.297 | 64.361 | 65.357 |
| generated-30000 | all | Blood bfd | 100.620 | 36.938 | 60.753 | 63.682 | 64.809 |
| generated-30000 | extension | kujo find | 99.820 | 35.306 | 62.933 | 64.514 | 64.601 |
| generated-30000 | extension | Kujo fd | 95.862 | 34.345 | 60.112 | 62.145 | 62.501 |
| generated-30000 | extension | Paired kujo find | 96.522 | 33.814 | 60.415 | 62.708 | 63.249 |
| generated-30000 | extension | Paired Kujo fd | 95.278 | 33.826 | 59.117 | 61.452 | 66.159 |
| generated-30000 | extension | Blood bfd | 99.859 | 34.772 | 64.611 | 65.087 | 67.132 |
| generated-30000 | regex | kujo find | 105.780 | 33.702 | 61.209 | 71.634 | 77.801 |
| generated-30000 | regex | Kujo fd | 99.396 | 34.339 | 58.418 | 64.619 | 69.456 |
| generated-30000 | regex | Paired kujo find | 95.935 | 34.816 | 60.492 | 61.119 | 62.024 |
| generated-30000 | regex | Paired Kujo fd | 98.613 | 34.768 | 62.116 | 63.173 | 69.310 |
| generated-30000 | regex | Blood bfd | 101.143 | 37.049 | 62.580 | 64.208 | 64.547 |
| generated-30000 | metadata | kujo find | 319.383 | 248.323 | 65.726 | 71.021 | 71.116 |
| generated-30000 | metadata | Kujo fd | 316.566 | 248.537 | 65.641 | 68.029 | 69.107 |
| generated-30000 | metadata | Paired kujo find | 316.628 | 248.599 | 62.772 | 68.029 | 70.043 |
| generated-30000 | metadata | Paired Kujo fd | 311.828 | 248.673 | 63.078 | 64.310 | 70.821 |
| generated-30000 | metadata | Blood bfd | 323.901 | 254.818 | 63.268 | 68.312 | 69.083 |
| generated-30000 | sorted | kujo find | 114.140 | 50.685 | 62.968 | 63.455 | 66.136 |
| generated-30000 | sorted | Kujo fd | 110.342 | 48.859 | 61.101 | 61.413 | 66.665 |
| generated-30000 | sorted | Paired kujo find | 110.659 | 49.314 | 60.810 | 60.919 | 64.435 |
| generated-30000 | sorted | Paired Kujo fd | 112.262 | 49.775 | 60.669 | 62.487 | 66.584 |
| generated-30000 | sorted | Blood bfd | 116.430 | 52.201 | 60.780 | 65.779 | 74.866 |
| generated-30000 | traversal-only | kujo find | 101.043 | 33.606 | 64.491 | 68.242 | 70.227 |
| generated-30000 | traversal-only | Kujo fd | 98.054 | 33.280 | 64.177 | 64.354 | 67.077 |
| generated-30000 | traversal-only | Paired kujo find | 96.081 | 33.413 | 62.330 | 63.066 | 67.668 |
| generated-30000 | traversal-only | Paired Kujo fd | 94.845 | 33.180 | 61.198 | 61.391 | 73.326 |
| generated-30000 | traversal-only | Blood bfd | 102.056 | 35.804 | 63.480 | 66.252 | 66.989 |
| generated-30000 | first | kujo find | 8.013 | 2.433 | 5.403 | 5.580 | 6.642 |
| generated-30000 | first | Kujo fd | 6.440 | 2.151 | 3.636 | 4.289 | 4.293 |
| generated-30000 | first | Paired kujo find | 7.411 | 2.458 | 4.713 | 4.925 | 5.153 |
| generated-30000 | first | Paired Kujo fd | 6.199 | 2.339 | 3.834 | 3.953 | 3.978 |
| generated-30000 | first | Blood bfd | 8.708 | 2.773 | 5.745 | 5.935 | 5.978 |
| generated-30000 | startup | kujo find | 6.119 | 2.241 | 3.807 | 3.811 | 3.878 |
| generated-30000 | startup | Kujo fd | 5.538 | 2.090 | 3.139 | 3.435 | 3.524 |
| generated-30000 | startup | Paired kujo find | 6.219 | 2.401 | 3.798 | 3.858 | 3.883 |
| generated-30000 | startup | Paired Kujo fd | 5.776 | 2.238 | 3.496 | 3.550 | 3.612 |
| generated-30000 | startup | Blood bfd | 7.810 | 2.612 | 4.930 | 5.096 | 5.417 |
| linux-6.12 | default | kujo find | 799.906 | 223.440 | 532.130 | 580.748 | 592.488 |
| linux-6.12 | default | Kujo fd | 793.029 | 226.538 | 551.414 | 567.233 | 573.666 |
| linux-6.12 | default | Paired kujo find | 782.792 | 223.775 | 548.872 | 558.829 | 595.523 |
| linux-6.12 | default | Paired Kujo fd | 793.272 | 213.901 | 551.956 | 581.671 | 592.404 |
| linux-6.12 | default | Blood bfd | 790.366 | 223.919 | 559.260 | 567.134 | 584.634 |
| linux-6.12 | all | kujo find | 790.617 | 212.670 | 548.912 | 577.651 | 602.129 |
| linux-6.12 | all | Kujo fd | 779.986 | 211.994 | 553.069 | 566.076 | 596.204 |
| linux-6.12 | all | Paired kujo find | 810.928 | 208.240 | 561.507 | 596.805 | 650.159 |
| linux-6.12 | all | Paired Kujo fd | 808.059 | 207.940 | 572.100 | 591.459 | 643.006 |
| linux-6.12 | all | Blood bfd | 819.031 | 217.438 | 561.302 | 602.062 | 644.235 |
| linux-6.12 | extension | kujo find | 767.293 | 209.276 | 545.460 | 556.462 | 632.361 |
| linux-6.12 | extension | Kujo fd | 793.252 | 205.710 | 563.840 | 588.991 | 794.126 |
| linux-6.12 | extension | Paired kujo find | 807.006 | 211.255 | 586.804 | 599.085 | 608.850 |
| linux-6.12 | extension | Paired Kujo fd | 804.820 | 205.374 | 566.994 | 599.446 | 643.614 |
| linux-6.12 | extension | Blood bfd | 790.054 | 212.615 | 548.877 | 577.439 | 593.345 |
| linux-6.12 | regex | kujo find | 797.832 | 206.396 | 573.013 | 592.239 | 635.958 |
| linux-6.12 | regex | Kujo fd | 805.275 | 204.054 | 588.456 | 600.140 | 618.490 |
| linux-6.12 | regex | Paired kujo find | 774.185 | 206.610 | 546.419 | 565.252 | 620.006 |
| linux-6.12 | regex | Paired Kujo fd | 787.157 | 205.965 | 560.714 | 577.696 | 585.789 |
| linux-6.12 | regex | Blood bfd | 785.307 | 218.745 | 546.530 | 561.252 | 648.579 |
| linux-6.12 | metadata | kujo find | 1356.202 | 757.527 | 565.314 | 585.325 | 629.109 |
| linux-6.12 | metadata | Kujo fd | 1347.624 | 758.139 | 575.266 | 585.858 | 637.357 |
| linux-6.12 | metadata | Paired kujo find | 1340.722 | 754.869 | 558.511 | 597.182 | 611.067 |
| linux-6.12 | metadata | Paired Kujo fd | 1333.038 | 761.017 | 548.922 | 566.056 | 600.854 |
| linux-6.12 | metadata | Blood bfd | 1374.314 | 786.438 | 569.585 | 586.341 | 641.925 |
| linux-6.12 | sorted | kujo find | 824.973 | 247.690 | 571.100 | 577.283 | 584.932 |
| linux-6.12 | sorted | Kujo fd | 825.495 | 241.796 | 562.792 | 587.275 | 609.434 |
| linux-6.12 | sorted | Paired kujo find | 818.556 | 246.521 | 559.411 | 567.293 | 624.385 |
| linux-6.12 | sorted | Paired Kujo fd | 839.257 | 245.221 | 542.423 | 594.315 | 606.592 |
| linux-6.12 | sorted | Blood bfd | 829.012 | 251.208 | 549.699 | 580.107 | 592.965 |
| linux-6.12 | traversal-only | kujo find | 839.037 | 231.589 | 589.492 | 605.709 | 665.604 |
| linux-6.12 | traversal-only | Kujo fd | 829.327 | 235.098 | 585.042 | 594.229 | 620.502 |
| linux-6.12 | traversal-only | Paired kujo find | 851.069 | 236.413 | 568.692 | 617.793 | 648.042 |
| linux-6.12 | traversal-only | Paired Kujo fd | 844.766 | 236.030 | 565.935 | 608.736 | 636.129 |
| linux-6.12 | traversal-only | Blood bfd | 831.640 | 244.229 | 554.771 | 588.459 | 645.985 |
| linux-6.12 | first | kujo find | 8.128 | 2.904 | 4.789 | 5.209 | 6.273 |
| linux-6.12 | first | Kujo fd | 6.948 | 2.682 | 4.099 | 4.265 | 4.704 |
| linux-6.12 | first | Paired kujo find | 7.823 | 2.933 | 4.824 | 4.906 | 5.146 |
| linux-6.12 | first | Paired Kujo fd | 6.884 | 2.701 | 3.901 | 4.166 | 4.252 |
| linux-6.12 | first | Blood bfd | 9.414 | 3.326 | 5.705 | 6.091 | 6.432 |
| linux-6.12 | startup | kujo find | 6.723 | 2.498 | 4.097 | 4.225 | 4.685 |
| linux-6.12 | startup | Kujo fd | 5.880 | 2.354 | 3.385 | 3.430 | 3.656 |
| linux-6.12 | startup | Paired kujo find | 6.711 | 2.708 | 3.954 | 3.994 | 4.190 |
| linux-6.12 | startup | Paired Kujo fd | 6.130 | 2.532 | 3.453 | 3.537 | 3.766 |
| linux-6.12 | startup | Blood bfd | 8.422 | 2.974 | 5.341 | 5.448 | 5.697 |
| kubernetes-v1.32.0 | default | kujo find | 709.967 | 201.648 | 475.763 | 514.328 | 532.310 |
| kubernetes-v1.32.0 | default | Kujo fd | 694.727 | 201.282 | 489.736 | 496.023 | 500.231 |
| kubernetes-v1.32.0 | default | Paired kujo find | 706.564 | 204.398 | 487.128 | 507.285 | 525.295 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 711.562 | 202.753 | 481.491 | 508.809 | 523.856 |
| kubernetes-v1.32.0 | default | Blood bfd | 707.422 | 204.230 | 486.992 | 500.162 | 547.687 |
| kubernetes-v1.32.0 | all | kujo find | 672.680 | 182.407 | 481.021 | 486.055 | 521.016 |
| kubernetes-v1.32.0 | all | Kujo fd | 686.636 | 176.686 | 461.377 | 506.447 | 518.137 |
| kubernetes-v1.32.0 | all | Paired kujo find | 693.379 | 183.800 | 476.906 | 503.704 | 546.418 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 659.068 | 177.127 | 471.439 | 484.849 | 495.720 |
| kubernetes-v1.32.0 | all | Blood bfd | 669.985 | 184.759 | 470.929 | 492.203 | 510.583 |
| kubernetes-v1.32.0 | extension | kujo find | 666.444 | 178.338 | 474.747 | 487.711 | 509.012 |
| kubernetes-v1.32.0 | extension | Kujo fd | 679.429 | 177.086 | 472.707 | 501.130 | 509.585 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 664.455 | 175.122 | 473.551 | 489.333 | 526.463 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 672.343 | 174.999 | 465.957 | 497.344 | 519.164 |
| kubernetes-v1.32.0 | extension | Blood bfd | 670.276 | 182.464 | 466.295 | 489.590 | 499.080 |
| kubernetes-v1.32.0 | regex | kujo find | 660.651 | 174.888 | 470.803 | 486.158 | 490.398 |
| kubernetes-v1.32.0 | regex | Kujo fd | 660.608 | 176.306 | 477.924 | 484.302 | 484.538 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 681.546 | 178.758 | 466.592 | 505.310 | 543.019 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 674.053 | 175.722 | 482.979 | 498.331 | 535.848 |
| kubernetes-v1.32.0 | regex | Blood bfd | 680.933 | 182.028 | 481.516 | 496.354 | 539.369 |
| kubernetes-v1.32.0 | metadata | kujo find | 875.754 | 356.852 | 497.547 | 521.268 | 539.743 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 872.474 | 363.732 | 506.146 | 518.593 | 537.864 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 875.294 | 357.922 | 478.524 | 511.360 | 524.969 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 860.512 | 356.384 | 484.799 | 507.051 | 542.473 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 878.339 | 371.341 | 497.191 | 504.059 | 534.654 |
| kubernetes-v1.32.0 | sorted | kujo find | 689.344 | 197.442 | 476.044 | 488.286 | 497.942 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 714.144 | 200.631 | 495.764 | 509.471 | 533.856 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 715.102 | 202.134 | 491.670 | 512.968 | 523.348 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 682.324 | 194.741 | 481.268 | 486.883 | 514.022 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 695.081 | 201.069 | 483.605 | 490.739 | 509.290 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 662.664 | 178.390 | 477.543 | 489.491 | 524.670 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 695.061 | 178.679 | 491.122 | 517.769 | 519.177 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 699.412 | 169.712 | 471.042 | 529.700 | 546.113 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 669.129 | 176.346 | 487.575 | 506.325 | 550.846 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 673.741 | 183.878 | 485.731 | 491.566 | 532.337 |
| kubernetes-v1.32.0 | first | kujo find | 7.932 | 2.524 | 5.187 | 5.406 | 5.825 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.535 | 2.365 | 4.071 | 4.177 | 4.345 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.726 | 2.712 | 4.941 | 4.993 | 5.169 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 6.671 | 2.391 | 4.100 | 4.341 | 4.691 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.022 | 2.975 | 5.881 | 6.158 | 6.817 |
| kubernetes-v1.32.0 | startup | kujo find | 6.677 | 2.313 | 4.269 | 4.373 | 4.456 |
| kubernetes-v1.32.0 | startup | Kujo fd | 5.789 | 2.248 | 3.454 | 3.593 | 5.146 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.247 | 2.466 | 4.022 | 4.872 | 4.977 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.128 | 2.275 | 3.673 | 3.767 | 4.729 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.106 | 2.766 | 5.276 | 5.340 | 5.431 |
| generated-wide-16384 | default | kujo find | 528.122 | 137.489 | 5.429 | 387.416 | 395.600 |
| generated-wide-16384 | default | Kujo fd | 537.353 | 139.968 | 377.183 | 394.200 | 407.536 |
| generated-wide-16384 | default | Paired kujo find | 537.053 | 140.570 | 388.264 | 396.627 | 409.693 |
| generated-wide-16384 | default | Paired Kujo fd | 535.790 | 139.686 | 385.853 | 393.530 | 398.669 |
| generated-wide-16384 | default | Blood bfd | 543.779 | 147.175 | 378.554 | 396.604 | 435.291 |
| generated-wide-16384 | all | kujo find | 516.179 | 134.737 | 363.100 | 382.661 | 431.614 |
| generated-wide-16384 | all | Kujo fd | 537.854 | 136.281 | 374.339 | 395.974 | 404.416 |
| generated-wide-16384 | all | Paired kujo find | 526.123 | 138.103 | 360.115 | 388.020 | 404.093 |
| generated-wide-16384 | all | Paired Kujo fd | 534.303 | 136.031 | 390.541 | 398.313 | 410.260 |
| generated-wide-16384 | all | Blood bfd | 543.734 | 141.602 | 361.109 | 402.132 | 412.949 |
| generated-wide-16384 | extension | kujo find | 518.108 | 139.139 | 369.544 | 384.157 | 407.192 |
| generated-wide-16384 | extension | Kujo fd | 511.524 | 133.584 | 364.333 | 379.402 | 399.705 |
| generated-wide-16384 | extension | Paired kujo find | 525.199 | 137.201 | 377.819 | 390.712 | 408.256 |
| generated-wide-16384 | extension | Paired Kujo fd | 529.903 | 138.841 | 373.035 | 389.367 | 398.689 |
| generated-wide-16384 | extension | Blood bfd | 526.169 | 142.431 | 375.774 | 386.733 | 397.775 |
| generated-wide-16384 | traversal-only | kujo find | 512.537 | 135.437 | 367.711 | 376.199 | 394.546 |
| generated-wide-16384 | traversal-only | Kujo fd | 515.913 | 132.837 | 370.193 | 378.055 | 383.167 |
| generated-wide-16384 | traversal-only | Paired kujo find | 507.726 | 134.824 | 367.423 | 369.066 | 380.101 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 511.510 | 132.867 | 368.241 | 378.220 | 392.194 |
| generated-wide-16384 | traversal-only | Blood bfd | 517.993 | 142.101 | 355.563 | 382.301 | 384.393 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.132 | 0.835 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.373 | 0.863 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.171 | 0.793 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.820 | 0.895 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.267 | 0.847 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.722 | 0.438 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.718 | 0.410 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.763 | 0.440 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.659 | 0.402 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.699 | 0.386 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 2.381 | 0.783 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 2.324 | 0.823 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 2.330 | 0.843 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 2.551 | 0.837 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 3.139 | 1.322 | 6.944 |
| source | kujo | warm | 8 | 0 | 30 | 0.748 | 0.457 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.643 | 0.398 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.779 | 0.444 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.661 | 0.403 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 1.404 | 0.785 | 4.505 |
| wide | kujo | cold | 1 | 0 | 8210 | 648.439 | 146.246 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 599.896 | 135.238 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 598.665 | 140.260 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 682.987 | 145.036 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 600.589 | 137.463 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 177.046 | 88.051 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 175.615 | 86.804 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 171.022 | 84.461 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 171.807 | 85.265 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 173.532 | 86.481 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 864.374 | 278.233 | 5.735 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 905.417 | 276.798 | 5.297 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 964.232 | 280.369 | 5.821 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 886.332 | 265.428 | 6.432 |
| wide | bfd | cold | 8 | 7 | 8198 | 926.272 | 274.060 | 11.963 |
| wide | kujo | warm | 8 | 7 | 8210 | 502.918 | 250.189 | 5.719 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 497.692 | 248.682 | 5.543 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 508.896 | 250.776 | 5.132 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 498.103 | 249.135 | 4.728 |
| wide | bfd | warm | 8 | 7 | 8198 | 495.605 | 248.256 | 9.962 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.303 | 2.572 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.169 | 2.571 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.271 | 2.559 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.263 | 2.479 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.280 | 2.405 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.654 | 0.751 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.655 | 0.775 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.753 | 0.767 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.657 | 0.748 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.664 | 0.702 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 2.278 | 2.636 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 2.492 | 2.576 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 2.468 | 2.658 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 2.272 | 2.408 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 2.973 | 2.812 | 6.893 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.774 | 0.843 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.644 | 0.740 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.647 | 0.742 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.653 | 0.781 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.418 | 1.167 | 5.224 |
| generated-default | kujo | cold | 1 | 0 | 314 | 27.078 | 24.525 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 26.116 | 25.766 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 26.399 | 24.635 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 26.579 | 25.143 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 25.693 | 25.283 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 9.142 | 4.179 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 8.215 | 3.787 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 8.179 | 3.830 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 9.464 | 4.390 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 8.164 | 3.567 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 35.957 | 31.509 | 107.589 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 38.128 | 33.880 | 116.738 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 36.124 | 31.573 | 117.882 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 35.493 | 31.715 | 102.361 |
| generated-default | bfd | cold | 8 | 7 | 314 | 39.500 | 35.337 | 86.680 |
| generated-default | kujo | warm | 8 | 7 | 314 | 16.932 | 8.013 | 73.563 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 16.953 | 7.778 | 78.258 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 17.118 | 7.845 | 70.559 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 16.318 | 7.751 | 76.996 |
| generated-default | bfd | warm | 8 | 7 | 314 | 16.019 | 7.418 | 61.196 |
