Control 34a3f06f5b41a0d66ad21148d71508500dee782b rebuilt on each host. Columns show control minus Blood in milliseconds. Positive values and ties count as losses. Rows with no losses are omitted. Counts use unrounded times.

| Matrix | Corpus | Query | Workers | Tool | Losses | 50427309280 | 50427407503 | 50436715506 |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 3 | 23.625634 | 15.528613 | 0.800210 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 3 | 13.086920 | 13.844241 | 1.018207 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 3 | 12.339185 | 3.049688 | 0.198747 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | kujo find | 3 | 3.979259 | 0.536259 | 0.106596 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 3 | 23.857279 | 33.545497 | 7.437255 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 2 | 0.000941 | 0.057747 | -0.352969 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 2 | 50.278813 | -3.427900 | 1.357647 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 0.215600 | -0.409473 | 0.485800 |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 2 | 0.354853 | -0.685751 | 0.090066 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 2 | 3.819157 | -0.672301 | 0.131404 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 2 | 1.198283 | -0.541519 | 0.220599 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 2 | 19.731564 | 1.878056 | -1.808417 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 2 | 1.316842 | 0.053378 | -0.197381 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 2 | 4.017619 | -1.610718 | 0.183509 |
| Synthetic cold | generated-30000 | metadata | 8 | Kujo fd | 2 | 4.490897 | 1.676637 | -3.818986 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 2 | -0.655897 | 0.390587 | 0.068122 |
| Production cold | linux-6.12 | all | 1 | kujo find | 2 | 150.706212 | -2.082255 | 3.323203 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 2 | 59.508054 | -29.060832 | 15.603713 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 2 | 41.101360 | -20.840819 | 6.836463 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 2 | 47.011740 | -3.582899 | 5.941458 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 10.879948 | -7.592662 | 2.307229 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 2 | 4.388140 | 10.245526 | -1.288757 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 2 | 80.311373 | 7.290179 | -10.328424 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 2 | 0.008903 | 6.397485 | -5.361238 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 2 | 10.680527 | 8.715099 | -6.461179 |
| Synthetic warm | kujo-source | default | 1 | Kujo fd | 1 | -0.081893 | -0.078126 | 0.026869 |
| Synthetic warm | kujo-source | all | 1 | kujo find | 1 | -0.106941 | -0.088534 | 0.005806 |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 1 | -0.092228 | -0.103102 | 0.045399 |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 1 | -0.109684 | -0.142535 | 0.009134 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 1 | -0.002875 | 0.025969 | -0.400526 |
| Synthetic warm | generated-30000 | startup | 8 | kujo find | 1 | -0.060872 | -0.080169 | 0.004159 |
| Synthetic cold | kujo-source | metadata | 1 | Kujo fd | 1 | -1.220126 | 0.025152 | -1.413874 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 1 | -0.510118 | -4.043726 | 0.750838 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 1 | 1.289990 | -1.153207 | -0.394460 |
| Synthetic cold | kujo-source | first | 1 | Kujo fd | 1 | 0.057356 | -3.158770 | -2.018282 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 1 | -2.830014 | -5.762067 | 0.186728 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1 | -4.801296 | -6.692756 | 0.347934 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 1 | -7.352192 | 0.613742 | -0.313427 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 10.600149 | -13.260223 | -2.381182 |
| Synthetic cold | generated-30000 | extension | 1 | kujo find | 1 | 5.268418 | -5.553349 | -2.279076 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 1 | 16.735163 | -4.989102 | -2.879409 |
| Synthetic cold | generated-30000 | metadata | 1 | Kujo fd | 1 | 18.618432 | -4.211916 | -5.387092 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 1 | 0.182970 | -9.137100 | -2.200831 |
| Synthetic cold | generated-30000 | traversal-only | 1 | kujo find | 1 | 1.319650 | -9.567619 | -3.273108 |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 1 | 12.528772 | -17.516295 | -4.123616 |
| Synthetic cold | generated-30000 | default | 8 | Kujo fd | 1 | 2.762858 | -2.044507 | -0.672920 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 1 | -9.327531 | -0.294408 | 0.342212 |
| Synthetic cold | generated-30000 | sorted | 8 | Kujo fd | 1 | 1.037251 | -0.606524 | -2.512591 |
| Production warm | linux-6.12 | all | 1 | kujo find | 1 | -5.551420 | 3.613664 | -4.465677 |
| Production cold | linux-6.12 | default | 1 | kujo find | 1 | 49.178273 | -34.096426 | -16.779660 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1 | -52.311114 | -33.926826 | 13.140701 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | -90.500029 | 32.975322 | -13.382414 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 1 | 22.959871 | -15.820354 | -22.589493 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1 | 28.901810 | -18.274405 | -7.759605 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 1 | 84.064476 | -8.779346 | -11.457306 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 1 | 3.888237 | -10.741643 | -5.488379 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 1 | -3.505996 | 5.636870 | -1.138789 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 1 | -4.311866 | 13.131641 | -2.756283 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 1 | -3.957551 | 0.565622 | -2.790807 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 1 | -4.721270 | 5.851297 | -4.067565 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 4.678012 | -5.656788 | -2.083368 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 1 | 5.040529 | -11.065427 | -4.168387 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | -54.912595 | -24.026781 | 0.982311 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | -61.149292 | -16.224052 | 16.546293 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | -5.226388 | 21.130095 | -14.423762 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | -57.668731 | -9.859671 | 7.036109 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1 | 18.628919 | -21.497926 | -31.608911 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 14.643002 | -34.208635 | -15.986150 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | -72.696677 | 4.559638 | -4.543836 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 1 | 13.371021 | -4.461856 | -4.040735 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 1 | 2.996517 | -2.885733 | -7.060996 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | -35.885640 | -6.068007 | 32.125020 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | -1.610656 | 1.700941 | -0.985510 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 1 | -4.301542 | 0.187571 | -1.244403 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 1 | 1.484474 | -11.108790 | -2.067458 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1 | -3.596008 | 4.378568 | -1.071773 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 1 | -8.462562 | 5.870723 | -2.718805 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 3.216649 | -1.610569 | -1.495888 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | -38.717162 | -20.589340 | 0.947334 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 1 | 11.768815 | -18.567558 | -5.724692 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 1 | 23.819828 | -14.628556 | -5.204515 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 1 | 46.947875 | -13.223240 | -6.652163 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 1 | 3.398918 | -4.857959 | -5.038571 |
