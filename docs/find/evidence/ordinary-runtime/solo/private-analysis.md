Of 39 previous losses, 19 now win. 20 still lose and 26 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.970443 | -1.702600 | 1.057211 | 8.496000 | -7 | 0 | -1272 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.047166 | -1.308336 | 1.569085 | 8.078000 | -14 | 0 | -1840 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.332751 | -0.301926 | 0.653444 | 3.020000 | -1 | 0 | -496 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.665464 | 0.053561 | -0.315531 | 4.013000 | -36 | -5 | -1032 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | -0.365944 | 0.704570 | 0.273352 | 8.286000 | -33 | -7 | -1304 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.042680 | 0.400396 | -0.395521 | 7.931000 | -40 | -7 | -1872 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 1.844145 | 0.548888 | 0.672851 | 3.098000 | -23 | -5 | -528 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -3.905068 | 0.586891 | -2.610562 | 16.548000 | -5 | 0 | -536 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -7.506646 | 0.831149 | 6.446685 | 39.874000 | -6 | 0 | -1280 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | -9.166660 | 0.738013 | 6.216775 | 38.394000 | -7 | 0 | -1320 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 1 | -5.637125 | 5.072282 | 16.945504 | 38.671000 | -14 | 0 | -1864 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | 8.963210 | -1.520470 | 1.384642 | 51.992000 | -6 | 0 | -1280 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 0.182624 | -2.186414 | -0.138627 | 34.622000 | -10 | 0 | -1080 |
| Synthetic cold | generated-30000 | first | kujo find | 1 | 0.660382 | -1.492795 | 0.818904 | 2.291000 | -6 | 0 | -1280 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 4.133977 | 0.332243 | 0.446718 | 23.552000 | -12 | -5 | -16 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.153959 | -0.460603 | 0.543238 | 23.054000 | -27 | -1 | -680 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | -0.230997 | 1.855905 | 1.530472 | 52.913000 | 76 | -14 | -152 |
| Synthetic cold | generated-30000 | all | Kujo fd | 8 | -2.781017 | 0.118993 | 1.756441 | 52.697000 | 56 | -12 | -1088 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -4.965037 | 2.050920 | 0.852522 | 51.707000 | 97 | -2 | 104 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | 2.301032 | 0.287377 | 0.238556 | 68.282000 | 78 | -12 | -152 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.987605 | 1.941991 | 0.462810 | 50.010000 | 93 | -5 | 624 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 0.778234 | 0.223197 | 0.125004 | 50.120000 | 85 | -9 | -320 |
| Production warm | kubernetes-v1.32.0 | extension | kujo find | 1 | -0.180327 | 0.010850 | 0.281166 | 45.399000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 4.029169 | 3.438008 | 21.826292 | 767.030000 | 0 | -1 | -1000 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 42.964753 | 2.278213 | -6.304761 | 266.237000 | -6 | 1 | -1280 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 21.055358 | 3.742673 | 34.088306 | 276.401000 | -13 | 1 | -1848 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 8.407153 | 2.767318 | 13.874135 | 240.217000 | -2 | 0 | -504 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -12.164129 | 5.778547 | -3.964122 | 239.616000 | -10 | 0 | -1080 |
| Production cold | linux-6.12 | default | kujo find | 8 | 8.059358 | -5.971658 | 1.714408 | 322.715000 | -55 | -1 | -608 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 0.044431 | -4.920689 | 0.511198 | 321.683000 | -59 | -2 | -1240 |
| Production cold | linux-6.12 | all | kujo find | 8 | -18.145018 | 4.243158 | 9.465023 | 307.669000 | -18 | -14 | -152 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -2.394097 | 2.470971 | 2.613227 | 301.012000 | -49 | -15 | -832 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 10.068080 | -5.304173 | -0.923993 | 303.080000 | -26 | -20 | -192 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 24.427729 | -0.459112 | 5.587448 | 340.485000 | -15 | -12 | -152 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -4.174470 | 0.562482 | -3.945685 | 300.740000 | -27 | -20 | 624 |
| Production cold | linux-6.12 | first | kujo find | 8 | 0.470780 | -1.613733 | 0.127839 | 2.340000 | -5 | 0 | -1280 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 42.657416 | 0.686132 | -12.501477 | 207.764000 | 10 | 0 | 1616 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | 20.986840 | 4.945011 | -14.680327 | 206.525000 | 3 | 0 | 984 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 36.709600 | -19.381444 | -24.739106 | 184.453000 | -6 | 0 | -1280 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -1.751869 | 1.529294 | 19.641435 | 183.235000 | -12 | 0 | -1592 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -17.713327 | 1.689956 | 4.315024 | 190.768000 | -7 | 0 | -1320 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -21.946225 | 9.968169 | 5.926020 | 177.437000 | -14 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | -18.054902 | 4.557881 | 1.007101 | 208.026000 | -6 | 0 | -1280 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | -33.353559 | 30.035371 | 7.217777 | 202.849000 | -13 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 19.626811 | -5.358465 | -5.960897 | 181.685000 | -2 | 0 | -504 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 14.986473 | -2.560601 | -13.962974 | 181.638000 | -10 | 0 | -1080 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | 10.292367 | 3.950300 | 4.782530 | 230.251000 | -5 | 4 | -152 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -8.503107 | 1.973879 | -1.751365 | 229.591000 | -18 | -2 | -832 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -7.067526 | 4.759499 | 11.500545 | 229.756000 | -9 | -5 | -192 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 8.785143 | 11.355663 | 18.591617 | 229.411000 | -14 | 8 | -1104 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -6.287543 | 21.286852 | 6.450745 | 447.338000 | -10 | -7 | 128 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -7.406494 | 17.064658 | 27.512419 | 448.065000 | -16 | -28 | -808 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 8.131483 | 9.312264 | 14.710799 | 249.178000 | -10 | -12 | -152 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 11.883379 | -8.990859 | -14.096897 | 229.816000 | -5 | 7 | 624 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 2.619981 | -12.723895 | -5.285894 | 229.579000 | -7 | 6 | -320 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 0.479842 | 16.081687 | 24.597899 | 160.271000 | -11 | 0 | -1128 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 17.893835 | 4.950495 | 8.371246 | 150.655000 | -17 | 0 | -1424 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -25.202037 | 18.714863 | 22.309657 | 154.730000 | -6 | 0 | -1280 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 6.627839 | 9.082280 | 0.558155 | 159.631000 | -13 | 1 | -1848 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 16.393052 | 5.942012 | 5.951265 | 151.757000 | -5 | 0 | -1024 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | 7.254729 | -0.396804 | 6.514219 | 156.559000 | -12 | 0 | -1592 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -17.540159 | 16.834577 | 5.976747 | 153.374000 | -2 | -1 | -504 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 12.575989 | 10.936382 | -6.186517 | 155.548000 | -10 | -1 | -1080 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -1.731915 | 5.695024 | 16.239387 | 192.780000 | -12 | -2 | -1088 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 3.359771 | -8.948618 | 25.307225 | 194.320000 | -3 | 11 | -832 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 14.693 | 4.099 | 9.317 | 10.576 | 11.978 |
| kujo-source | default | Kujo fd | 12.662 | 3.739 | 8.606 | 8.923 | 9.660 |
| kujo-source | default | Paired kujo find | 14.082 | 3.982 | 8.858 | 10.100 | 10.247 |
| kujo-source | default | Paired Kujo fd | 12.186 | 3.627 | 8.051 | 8.559 | 8.561 |
| kujo-source | default | Blood bfd | 14.919 | 4.239 | 10.381 | 10.581 | 11.685 |
| kujo-source | all | kujo find | 9.740 | 2.965 | 6.238 | 6.815 | 6.852 |
| kujo-source | all | Kujo fd | 8.500 | 2.687 | 5.472 | 5.820 | 9.830 |
| kujo-source | all | Paired kujo find | 9.381 | 2.918 | 6.192 | 6.220 | 6.913 |
| kujo-source | all | Paired Kujo fd | 8.443 | 2.746 | 5.537 | 5.539 | 5.787 |
| kujo-source | all | Blood bfd | 10.977 | 3.355 | 7.392 | 7.470 | 7.731 |
| kujo-source | extension | kujo find | 11.196 | 3.056 | 6.853 | 8.251 | 8.516 |
| kujo-source | extension | Kujo fd | 8.922 | 2.995 | 5.603 | 5.927 | 6.727 |
| kujo-source | extension | Paired kujo find | 9.995 | 3.048 | 6.791 | 6.898 | 7.672 |
| kujo-source | extension | Paired Kujo fd | 9.156 | 2.868 | 5.696 | 6.266 | 6.288 |
| kujo-source | extension | Blood bfd | 11.350 | 3.350 | 7.445 | 7.951 | 8.249 |
| kujo-source | regex | kujo find | 10.266 | 2.935 | 7.210 | 7.331 | 8.325 |
| kujo-source | regex | Kujo fd | 8.956 | 2.584 | 5.960 | 6.372 | 6.397 |
| kujo-source | regex | Paired kujo find | 9.884 | 2.859 | 6.755 | 6.925 | 7.383 |
| kujo-source | regex | Paired Kujo fd | 9.195 | 2.653 | 6.489 | 6.579 | 7.652 |
| kujo-source | regex | Blood bfd | 12.687 | 3.376 | 7.841 | 9.353 | 10.722 |
| kujo-source | metadata | kujo find | 11.861 | 3.837 | 7.978 | 8.024 | 8.663 |
| kujo-source | metadata | Kujo fd | 10.420 | 3.641 | 6.380 | 6.812 | 7.842 |
| kujo-source | metadata | Paired kujo find | 11.688 | 3.933 | 7.331 | 7.755 | 8.684 |
| kujo-source | metadata | Paired Kujo fd | 10.128 | 3.611 | 6.366 | 6.435 | 6.901 |
| kujo-source | metadata | Blood bfd | 13.920 | 4.253 | 8.075 | 9.667 | 10.626 |
| kujo-source | sorted | kujo find | 18.173 | 8.496 | 8.528 | 9.512 | 10.087 |
| kujo-source | sorted | Kujo fd | 18.567 | 8.078 | 8.500 | 10.489 | 11.022 |
| kujo-source | sorted | Paired kujo find | 17.116 | 8.271 | 8.519 | 8.845 | 9.683 |
| kujo-source | sorted | Paired Kujo fd | 16.998 | 7.985 | 8.549 | 9.076 | 9.619 |
| kujo-source | sorted | Blood bfd | 19.876 | 9.048 | 10.471 | 11.198 | 11.216 |
| kujo-source | traversal-only | kujo find | 10.588 | 3.020 | 7.036 | 7.542 | 7.920 |
| kujo-source | traversal-only | Kujo fd | 8.691 | 2.766 | 5.699 | 5.943 | 7.063 |
| kujo-source | traversal-only | Paired kujo find | 9.934 | 3.066 | 6.758 | 6.862 | 8.140 |
| kujo-source | traversal-only | Paired Kujo fd | 9.319 | 2.800 | 6.181 | 6.503 | 7.685 |
| kujo-source | traversal-only | Blood bfd | 10.890 | 3.407 | 7.465 | 7.590 | 9.776 |
| kujo-source | first | kujo find | 7.192 | 2.336 | 4.807 | 4.856 | 6.710 |
| kujo-source | first | Kujo fd | 6.047 | 2.076 | 3.909 | 3.976 | 4.864 |
| kujo-source | first | Paired kujo find | 7.259 | 2.398 | 4.789 | 4.809 | 5.061 |
| kujo-source | first | Paired Kujo fd | 6.397 | 2.148 | 4.213 | 4.248 | 6.164 |
| kujo-source | first | Blood bfd | 9.719 | 2.723 | 6.005 | 6.998 | 7.064 |
| kujo-source | startup | kujo find | 6.964 | 2.116 | 4.235 | 4.848 | 4.895 |
| kujo-source | startup | Kujo fd | 5.935 | 1.984 | 3.646 | 3.951 | 4.596 |
| kujo-source | startup | Paired kujo find | 6.704 | 2.075 | 4.236 | 4.605 | 4.736 |
| kujo-source | startup | Paired Kujo fd | 6.096 | 1.932 | 3.678 | 4.164 | 4.390 |
| kujo-source | startup | Blood bfd | 8.367 | 2.464 | 5.484 | 5.903 | 6.173 |
| generated-30000 | default | kujo find | 56.998 | 16.548 | 37.634 | 40.230 | 41.923 |
| generated-30000 | default | Kujo fd | 55.045 | 16.805 | 37.799 | 38.187 | 39.028 |
| generated-30000 | default | Paired kujo find | 59.609 | 17.267 | 39.713 | 42.765 | 43.424 |
| generated-30000 | default | Paired Kujo fd | 58.751 | 17.278 | 37.596 | 41.024 | 43.435 |
| generated-30000 | default | Blood bfd | 56.411 | 17.348 | 39.063 | 39.169 | 50.512 |
| generated-30000 | all | kujo find | 122.397 | 39.874 | 80.185 | 82.523 | 85.327 |
| generated-30000 | all | Kujo fd | 117.961 | 39.723 | 78.211 | 78.703 | 81.846 |
| generated-30000 | all | Paired kujo find | 115.950 | 37.482 | 77.791 | 78.659 | 86.874 |
| generated-30000 | all | Paired Kujo fd | 117.098 | 38.163 | 76.856 | 78.935 | 82.988 |
| generated-30000 | all | Blood bfd | 121.566 | 40.708 | 80.284 | 82.499 | 86.992 |
| generated-30000 | extension | kujo find | 123.779 | 36.914 | 82.098 | 88.226 | 89.349 |
| generated-30000 | extension | Kujo fd | 120.447 | 36.969 | 81.438 | 83.729 | 84.609 |
| generated-30000 | extension | Paired kujo find | 118.214 | 36.435 | 80.443 | 81.177 | 82.266 |
| generated-30000 | extension | Paired Kujo fd | 120.396 | 38.803 | 80.682 | 81.325 | 85.241 |
| generated-30000 | extension | Blood bfd | 125.181 | 37.573 | 82.248 | 87.608 | 87.790 |
| generated-30000 | regex | kujo find | 128.096 | 38.394 | 81.618 | 90.223 | 94.570 |
| generated-30000 | regex | Kujo fd | 132.430 | 38.671 | 84.231 | 90.521 | 98.132 |
| generated-30000 | regex | Paired kujo find | 121.879 | 37.563 | 79.143 | 85.156 | 87.517 |
| generated-30000 | regex | Paired Kujo fd | 115.484 | 36.887 | 77.478 | 79.088 | 84.241 |
| generated-30000 | regex | Blood bfd | 127.358 | 39.728 | 79.496 | 87.630 | 88.624 |
| generated-30000 | metadata | kujo find | 324.044 | 238.415 | 83.859 | 86.631 | 93.611 |
| generated-30000 | metadata | Kujo fd | 323.896 | 237.918 | 85.978 | 86.245 | 88.460 |
| generated-30000 | metadata | Paired kujo find | 321.827 | 235.551 | 81.870 | 85.912 | 89.079 |
| generated-30000 | metadata | Paired Kujo fd | 323.860 | 235.264 | 84.054 | 87.917 | 89.588 |
| generated-30000 | metadata | Blood bfd | 327.007 | 241.261 | 84.536 | 85.971 | 89.288 |
| generated-30000 | sorted | kujo find | 136.670 | 51.992 | 82.749 | 84.721 | 89.208 |
| generated-30000 | sorted | Kujo fd | 134.164 | 51.074 | 81.725 | 83.403 | 83.831 |
| generated-30000 | sorted | Paired kujo find | 135.286 | 52.323 | 77.693 | 82.963 | 87.541 |
| generated-30000 | sorted | Paired Kujo fd | 132.987 | 51.462 | 77.172 | 81.593 | 87.820 |
| generated-30000 | sorted | Blood bfd | 138.191 | 53.770 | 83.693 | 86.325 | 89.516 |
| generated-30000 | traversal-only | kujo find | 114.880 | 35.110 | 76.426 | 79.770 | 81.463 |
| generated-30000 | traversal-only | Kujo fd | 114.630 | 34.622 | 78.832 | 79.156 | 80.265 |
| generated-30000 | traversal-only | Paired kujo find | 114.690 | 36.562 | 77.635 | 78.128 | 79.701 |
| generated-30000 | traversal-only | Paired Kujo fd | 114.769 | 35.482 | 77.937 | 79.583 | 82.098 |
| generated-30000 | traversal-only | Blood bfd | 116.817 | 37.407 | 78.218 | 78.346 | 80.477 |
| generated-30000 | first | kujo find | 8.158 | 2.291 | 5.347 | 5.867 | 5.953 |
| generated-30000 | first | Kujo fd | 6.622 | 2.127 | 4.495 | 4.548 | 4.693 |
| generated-30000 | first | Paired kujo find | 7.339 | 2.348 | 4.575 | 4.991 | 5.733 |
| generated-30000 | first | Paired Kujo fd | 6.140 | 2.050 | 3.751 | 4.090 | 4.270 |
| generated-30000 | first | Blood bfd | 9.651 | 2.778 | 5.983 | 6.946 | 6.963 |
| generated-30000 | startup | kujo find | 6.135 | 2.145 | 3.897 | 3.930 | 3.990 |
| generated-30000 | startup | Kujo fd | 5.499 | 1.952 | 3.301 | 3.473 | 3.910 |
| generated-30000 | startup | Paired kujo find | 7.149 | 2.006 | 3.785 | 5.143 | 5.309 |
| generated-30000 | startup | Paired Kujo fd | 5.596 | 1.896 | 3.498 | 3.718 | 3.891 |
| generated-30000 | startup | Blood bfd | 8.652 | 2.364 | 5.278 | 6.288 | 6.567 |
| linux-6.12 | default | kujo find | 1015.239 | 241.208 | 753.552 | 774.948 | 787.017 |
| linux-6.12 | default | Kujo fd | 1028.365 | 251.232 | 762.253 | 784.320 | 799.953 |
| linux-6.12 | default | Paired kujo find | 1068.224 | 252.371 | 777.399 | 799.599 | 819.419 |
| linux-6.12 | default | Paired Kujo fd | 1067.283 | 258.586 | 790.498 | 808.697 | 822.497 |
| linux-6.12 | default | Blood bfd | 1037.232 | 253.049 | 761.601 | 784.183 | 817.365 |
| linux-6.12 | all | kujo find | 1035.709 | 242.577 | 787.627 | 798.023 | 827.337 |
| linux-6.12 | all | Kujo fd | 1031.009 | 230.391 | 764.540 | 786.823 | 834.039 |
| linux-6.12 | all | Paired kujo find | 1023.518 | 242.654 | 750.839 | 785.524 | 834.249 |
| linux-6.12 | all | Paired Kujo fd | 1023.741 | 237.036 | 773.828 | 783.720 | 809.802 |
| linux-6.12 | all | Blood bfd | 1051.713 | 253.066 | 776.732 | 805.249 | 831.889 |
| linux-6.12 | extension | kujo find | 1005.509 | 224.841 | 761.902 | 781.458 | 796.210 |
| linux-6.12 | extension | Kujo fd | 1008.573 | 228.480 | 764.478 | 777.668 | 803.365 |
| linux-6.12 | extension | Paired kujo find | 1017.826 | 243.434 | 769.119 | 773.877 | 802.442 |
| linux-6.12 | extension | Paired Kujo fd | 1019.011 | 246.111 | 763.841 | 774.636 | 817.769 |
| linux-6.12 | extension | Blood bfd | 1022.821 | 237.529 | 751.275 | 786.380 | 800.653 |
| linux-6.12 | regex | kujo find | 1011.975 | 230.773 | 768.641 | 787.764 | 816.916 |
| linux-6.12 | regex | Kujo fd | 994.658 | 235.614 | 749.834 | 770.365 | 803.399 |
| linux-6.12 | regex | Paired kujo find | 1016.776 | 231.615 | 756.900 | 781.972 | 793.952 |
| linux-6.12 | regex | Paired Kujo fd | 1002.116 | 235.877 | 756.774 | 759.526 | 793.764 |
| linux-6.12 | regex | Blood bfd | 1024.995 | 240.231 | 766.117 | 772.849 | 797.797 |
| linux-6.12 | metadata | kujo find | 1581.450 | 767.030 | 788.271 | 810.631 | 841.294 |
| linux-6.12 | metadata | Kujo fd | 1569.374 | 762.890 | 785.777 | 803.804 | 807.337 |
| linux-6.12 | metadata | Paired kujo find | 1559.624 | 752.378 | 777.800 | 807.246 | 826.370 |
| linux-6.12 | metadata | Paired Kujo fd | 1554.486 | 756.415 | 783.591 | 807.833 | 828.906 |
| linux-6.12 | metadata | Blood bfd | 1578.012 | 770.260 | 778.645 | 809.867 | 826.494 |
| linux-6.12 | sorted | kujo find | 1065.441 | 266.237 | 786.790 | 798.710 | 808.357 |
| linux-6.12 | sorted | Kujo fd | 1066.906 | 276.401 | 776.189 | 791.336 | 802.369 |
| linux-6.12 | sorted | Paired kujo find | 1071.746 | 282.554 | 761.644 | 790.651 | 811.576 |
| linux-6.12 | sorted | Paired Kujo fd | 1032.817 | 266.160 | 750.026 | 773.762 | 800.108 |
| linux-6.12 | sorted | Blood bfd | 1063.163 | 283.575 | 757.048 | 779.588 | 831.994 |
| linux-6.12 | traversal-only | kujo find | 1033.058 | 240.217 | 769.976 | 801.806 | 801.838 |
| linux-6.12 | traversal-only | Kujo fd | 1036.069 | 239.616 | 760.256 | 795.901 | 801.174 |
| linux-6.12 | traversal-only | Paired kujo find | 1019.184 | 236.143 | 770.688 | 787.643 | 811.149 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1040.033 | 239.901 | 764.104 | 800.132 | 832.937 |
| linux-6.12 | traversal-only | Blood bfd | 1030.291 | 236.138 | 784.728 | 790.207 | 814.016 |
| linux-6.12 | first | kujo find | 7.840 | 2.251 | 5.490 | 5.500 | 6.122 |
| linux-6.12 | first | Kujo fd | 6.545 | 2.048 | 4.079 | 4.419 | 5.921 |
| linux-6.12 | first | Paired kujo find | 7.225 | 2.272 | 4.817 | 4.953 | 4.986 |
| linux-6.12 | first | Paired Kujo fd | 6.204 | 2.028 | 3.998 | 4.072 | 4.182 |
| linux-6.12 | first | Blood bfd | 8.666 | 2.661 | 5.934 | 6.005 | 6.248 |
| linux-6.12 | startup | kujo find | 6.419 | 2.052 | 4.006 | 4.367 | 5.293 |
| linux-6.12 | startup | Kujo fd | 5.300 | 1.852 | 3.385 | 3.393 | 3.742 |
| linux-6.12 | startup | Paired kujo find | 5.981 | 1.975 | 3.963 | 3.997 | 5.527 |
| linux-6.12 | startup | Paired Kujo fd | 5.782 | 1.885 | 3.474 | 3.921 | 4.079 |
| linux-6.12 | startup | Blood bfd | 7.834 | 2.358 | 5.313 | 5.431 | 5.606 |
| kubernetes-v1.32.0 | default | kujo find | 896.162 | 207.764 | 676.090 | 688.398 | 706.711 |
| kubernetes-v1.32.0 | default | Kujo fd | 900.421 | 206.525 | 693.896 | 697.739 | 717.386 |
| kubernetes-v1.32.0 | default | Paired kujo find | 908.664 | 212.807 | 688.979 | 694.188 | 733.004 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 915.101 | 212.763 | 677.436 | 703.812 | 715.827 |
| kubernetes-v1.32.0 | default | Blood bfd | 895.476 | 212.147 | 679.101 | 686.365 | 715.645 |
| kubernetes-v1.32.0 | all | kujo find | 868.474 | 184.453 | 667.164 | 684.968 | 699.838 |
| kubernetes-v1.32.0 | all | Kujo fd | 868.421 | 177.847 | 681.258 | 690.574 | 699.307 |
| kubernetes-v1.32.0 | all | Paired kujo find | 893.213 | 181.767 | 700.417 | 717.375 | 731.118 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 890.682 | 179.030 | 703.072 | 710.879 | 719.922 |
| kubernetes-v1.32.0 | all | Blood bfd | 887.855 | 188.698 | 675.008 | 698.959 | 731.113 |
| kubernetes-v1.32.0 | extension | kujo find | 871.201 | 176.314 | 669.003 | 687.108 | 711.892 |
| kubernetes-v1.32.0 | extension | Kujo fd | 876.855 | 183.235 | 660.447 | 690.451 | 703.892 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 861.064 | 178.277 | 663.632 | 682.927 | 686.330 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 857.214 | 177.098 | 653.124 | 668.917 | 686.446 |
| kubernetes-v1.32.0 | extension | Blood bfd | 875.326 | 186.496 | 671.329 | 688.830 | 718.170 |
| kubernetes-v1.32.0 | regex | kujo find | 869.564 | 190.768 | 675.022 | 678.796 | 693.349 |
| kubernetes-v1.32.0 | regex | Kujo fd | 877.842 | 177.437 | 680.206 | 700.457 | 731.111 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 865.248 | 181.091 | 669.252 | 684.157 | 705.987 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 871.916 | 180.388 | 681.447 | 691.528 | 702.916 |
| kubernetes-v1.32.0 | regex | Blood bfd | 867.874 | 185.559 | 661.802 | 689.684 | 708.096 |
| kubernetes-v1.32.0 | metadata | kujo find | 1033.769 | 333.022 | 683.935 | 692.304 | 715.067 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1034.384 | 333.144 | 674.633 | 707.592 | 714.358 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1055.665 | 336.025 | 681.302 | 711.643 | 730.525 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1048.558 | 334.024 | 702.145 | 714.534 | 729.841 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1042.483 | 345.684 | 687.080 | 695.827 | 720.456 |
| kubernetes-v1.32.0 | sorted | kujo find | 901.530 | 208.026 | 685.122 | 703.960 | 743.579 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 927.007 | 202.849 | 700.322 | 717.850 | 746.120 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 900.523 | 198.906 | 690.869 | 697.325 | 709.355 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 919.790 | 215.403 | 695.669 | 704.387 | 727.414 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 896.972 | 204.424 | 681.033 | 699.875 | 708.497 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 881.569 | 181.685 | 696.707 | 699.558 | 716.350 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 884.367 | 181.638 | 700.561 | 703.744 | 712.772 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 887.530 | 190.049 | 685.169 | 715.061 | 735.905 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 898.330 | 181.770 | 694.568 | 713.347 | 719.491 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 886.927 | 182.266 | 696.373 | 704.661 | 711.021 |
| kubernetes-v1.32.0 | first | kujo find | 8.987 | 2.514 | 5.893 | 6.568 | 7.265 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.506 | 2.206 | 4.926 | 5.251 | 6.480 |
| kubernetes-v1.32.0 | first | Paired kujo find | 8.529 | 2.398 | 5.455 | 6.131 | 6.285 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.318 | 2.151 | 4.523 | 5.181 | 6.918 |
| kubernetes-v1.32.0 | first | Blood bfd | 10.822 | 2.854 | 7.415 | 7.963 | 10.058 |
| kubernetes-v1.32.0 | startup | kujo find | 7.761 | 2.184 | 5.053 | 5.571 | 7.387 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.511 | 2.033 | 4.276 | 4.578 | 4.908 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.431 | 2.157 | 4.976 | 5.275 | 5.805 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 7.011 | 2.008 | 4.078 | 5.020 | 8.961 |
| kubernetes-v1.32.0 | startup | Blood bfd | 9.877 | 2.636 | 6.969 | 7.241 | 9.101 |
| generated-wide-16384 | default | kujo find | 648.907 | 160.271 | 477.698 | 487.128 | 506.597 |
| generated-wide-16384 | default | Kujo fd | 637.776 | 150.655 | 477.375 | 488.841 | 506.132 |
| generated-wide-16384 | default | Paired kujo find | 624.310 | 151.344 | 469.397 | 472.966 | 500.463 |
| generated-wide-16384 | default | Paired Kujo fd | 629.405 | 147.749 | 464.690 | 479.125 | 497.219 |
| generated-wide-16384 | default | Blood bfd | 632.826 | 155.788 | 475.710 | 478.902 | 495.386 |
| generated-wide-16384 | all | kujo find | 645.934 | 154.730 | 473.055 | 494.869 | 504.405 |
| generated-wide-16384 | all | Kujo fd | 636.302 | 159.631 | 469.054 | 477.736 | 493.938 |
| generated-wide-16384 | all | Paired kujo find | 623.625 | 154.929 | 459.822 | 475.517 | 514.207 |
| generated-wide-16384 | all | Paired Kujo fd | 635.744 | 147.804 | 475.766 | 487.959 | 503.785 |
| generated-wide-16384 | all | Blood bfd | 627.219 | 153.523 | 470.710 | 473.696 | 496.402 |
| generated-wide-16384 | extension | kujo find | 638.712 | 151.757 | 467.904 | 486.955 | 497.839 |
| generated-wide-16384 | extension | Kujo fd | 632.373 | 156.559 | 472.206 | 473.190 | 487.983 |
| generated-wide-16384 | extension | Paired kujo find | 632.761 | 155.255 | 461.667 | 475.747 | 491.482 |
| generated-wide-16384 | extension | Paired Kujo fd | 625.859 | 155.934 | 461.098 | 476.675 | 492.141 |
| generated-wide-16384 | extension | Blood bfd | 632.770 | 151.162 | 474.976 | 480.680 | 487.855 |
| generated-wide-16384 | traversal-only | kujo find | 650.133 | 153.374 | 462.982 | 489.300 | 499.316 |
| generated-wide-16384 | traversal-only | Kujo fd | 644.234 | 155.548 | 456.653 | 487.004 | 510.458 |
| generated-wide-16384 | traversal-only | Paired kujo find | 644.156 | 154.688 | 478.930 | 485.313 | 500.446 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 650.421 | 154.736 | 485.637 | 500.079 | 502.276 |
| generated-wide-16384 | traversal-only | Blood bfd | 633.298 | 153.682 | 477.507 | 483.108 | 487.423 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.216 | 0.801 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.861 | 0.920 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.479 | 0.829 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.591 | 0.866 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.453 | 0.777 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.654 | 0.396 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.661 | 0.394 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.638 | 0.411 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.641 | 0.401 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.673 | 0.377 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 2.821 | 0.808 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 2.648 | 0.788 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 2.462 | 0.779 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 2.505 | 0.792 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 3.430 | 1.529 | 5.508 |
| source | kujo | warm | 8 | 0 | 30 | 0.693 | 0.412 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.648 | 0.396 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.655 | 0.402 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.813 | 0.486 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 1.384 | 0.813 | 5.230 |
| wide | kujo | cold | 1 | 0 | 8210 | 760.170 | 153.601 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 764.819 | 151.623 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 782.401 | 153.825 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 765.675 | 154.119 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 775.445 | 158.513 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 169.442 | 84.881 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 195.433 | 97.966 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 173.345 | 87.289 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 173.311 | 86.537 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 179.544 | 89.567 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1062.032 | 286.281 | 7.413 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1054.213 | 285.435 | 7.581 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1024.995 | 279.718 | 7.241 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1011.492 | 268.399 | 7.818 |
| wide | bfd | cold | 8 | 7 | 8198 | 1049.017 | 278.552 | 11.345 |
| wide | kujo | warm | 8 | 7 | 8210 | 492.879 | 245.152 | 4.368 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 492.613 | 244.685 | 4.481 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 499.767 | 249.687 | 3.877 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 490.681 | 244.793 | 4.923 |
| wide | bfd | warm | 8 | 7 | 8198 | 493.732 | 248.705 | 9.160 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.607 | 2.653 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 3.678 | 2.916 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.527 | 2.662 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.444 | 2.735 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.760 | 2.678 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.640 | 0.780 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.663 | 0.752 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.633 | 0.725 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.636 | 0.740 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.788 | 0.778 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 3.030 | 2.627 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 2.713 | 2.724 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 2.636 | 2.687 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 2.782 | 2.617 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.770 | 3.184 | 6.615 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.660 | 0.732 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.689 | 0.871 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.666 | 0.725 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.720 | 0.764 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.451 | 1.117 | 6.225 |
| generated-default | kujo | cold | 1 | 0 | 314 | 28.804 | 24.221 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 31.844 | 28.071 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 30.035 | 26.082 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 31.233 | 27.204 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 31.161 | 26.290 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 8.418 | 3.934 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 8.219 | 3.765 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 9.568 | 4.373 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 9.283 | 4.354 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 9.458 | 4.149 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 46.503 | 35.593 | 106.967 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 42.333 | 33.489 | 130.523 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 44.847 | 35.366 | 110.692 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 40.529 | 33.287 | 116.838 |
| generated-default | bfd | cold | 8 | 7 | 314 | 41.470 | 41.861 | 105.947 |
| generated-default | kujo | warm | 8 | 7 | 314 | 16.239 | 7.601 | 62.691 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 16.709 | 7.749 | 74.670 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 16.502 | 7.336 | 63.444 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 16.845 | 7.823 | 73.920 |
| generated-default | bfd | warm | 8 | 7 | 314 | 16.066 | 7.651 | 59.490 |
