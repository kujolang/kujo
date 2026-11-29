# Local LangArena rerun — 2026-11-29

Published Kujo1.10.0 macOS x64 release and current main port; frozen November2 Rust/Goose comparators; seven rotating rounds across all50 unchanged test-size workloads. Loaded laptop; no production, clean-host, structural-equivalence or latest-competitor claim.

Seven rotating rounds, four variants, 50 unchanged test-size workloads; 1,400 passing samples. Binary/input hashes, exact sample order, raw checksums/timings/RSS and timing-only port instrumentation independently verified.

| Variant | Median suite kernel s | Median suite process s | Process range s |
| --- | ---: | ---: | --- |
| Kujo VM | 46.798487 | 78.561600 | 70.589–88.306 |
| Kujo JIT | 23.673654 | 53.565498 | 50.873–57.968 |
| Rust | 0.060000 | 1.216751 | 1.052–1.248 |
| Goose | 0.048000 | 1.256768 | 1.047–1.381 |

Per-benchmark medians below. Competitor kernel values reported as zero are below runner reporting resolution; no per-case ratio should be inferred from them. Laptop background load/thermals are uncontrolled. Process time includes startup, warmup and output. These are not production or clean-host scores.

| Benchmark | Kujo VM kernel s | Kujo JIT kernel s | Rust kernel s | Goose kernel s |
| --- | ---: | ---: | ---: | ---: |
| Binarytrees::Obj | 0.001261 | 0.028778 | 0.000000 | 0.000000 |
| Binarytrees::Arena | 0.001772 | 0.053271 | 0.000000 | 0.000000 |
| Brainfuck::Array | 0.135169 | 0.071695 | 0.000000 | 0.000000 |
| Brainfuck::Recursion | 0.008230 | 0.008903 | 0.000000 | 0.000000 |
| Matmul::Single | 0.366025 | 0.096702 | 0.000000 | 0.000000 |
| Matmul::T4 | 0.164578 | 0.364281 | 0.001000 | 0.000000 |
| Matmul::T8 | 0.135619 | 0.532029 | 0.001000 | 0.000000 |
| Matmul::T16 | 0.159045 | 0.925978 | 0.002000 | 0.000000 |
| Base64::Encode | 0.166417 | 0.261512 | 0.001000 | 0.001000 |
| Base64::Decode | 0.175379 | 0.264545 | 0.001000 | 0.001000 |
| Json::Generate | 0.000180 | 0.000214 | 0.000000 | 0.000000 |
| Json::ParseDom | 0.001222 | 0.002221 | 0.000000 | 0.000000 |
| Json::ParseMapping | 0.001555 | 0.002523 | 0.000000 | 0.000000 |
| CSV::Parse | 0.001612 | 0.002561 | 0.000000 | 0.000000 |
| Etc::Sieve | 0.014837 | 0.004345 | 0.000000 | 0.000000 |
| Etc::TextRaytracer | 4.038724 | 3.095851 | 0.001000 | 0.001000 |
| Etc::NeuralNet | 7.223209 | 4.597182 | 0.003000 | 0.002000 |
| Etc::CacheSimulation | 0.750803 | 0.804678 | 0.001000 | 0.001000 |
| Etc::GameOfLife | 0.043539 | 0.022962 | 0.000000 | 0.000000 |
| Etc::Words | 0.009512 | 0.008754 | 0.000000 | 0.000000 |
| Etc::LogParser | 0.000388 | 0.000373 | 0.000000 | 0.000000 |
| Template::Regex | 0.001150 | 0.001160 | 0.000000 | 0.000000 |
| Template::Parse | 0.017347 | 0.015545 | 0.000000 | 0.000000 |
| Sort::Quick | 8.049203 | 2.008671 | 0.017000 | 0.019000 |
| Sort::Merge | 20.035883 | 7.486506 | 0.021000 | 0.016000 |
| Sort::Self | 0.135913 | 0.129375 | 0.006000 | 0.006000 |
| Graph::BFS | 0.004081 | 0.003216 | 0.000000 | 0.000000 |
| Graph::DFS | 0.009562 | 0.004888 | 0.000000 | 0.000000 |
| Graph::AStar | 0.005073 | 0.003580 | 0.000000 | 0.000000 |
| Hash::SHA256 | 0.054366 | 0.044980 | 0.000000 | 0.000000 |
| Hash::CRC32 | 0.181435 | 0.128310 | 0.000000 | 0.000000 |
| Calculator::Ast | 0.025631 | 0.023955 | 0.000000 | 0.000000 |
| Calculator::Interpreter | 0.161606 | 0.228641 | 0.001000 | 0.000000 |
| Maze::Generator | 1.130715 | 0.902731 | 0.001000 | 0.000000 |
| Maze::BFS | 0.282186 | 0.189870 | 0.001000 | 0.000000 |
| Maze::AStar | 0.649795 | 0.428455 | 0.001000 | 0.001000 |
| CLBG::Fannkuchredux | 0.018721 | 0.005469 | 0.000000 | 0.000000 |
| CLBG::Mandelbrot | 0.272733 | 0.015697 | 0.000000 | 0.000000 |
| CLBG::Nbody | 0.600705 | 0.336680 | 0.000000 | 0.000000 |
| CLBG::Spectralnorm | 0.644750 | 0.312745 | 0.000000 | 0.000000 |
| Compress::BWTEncode | 0.040611 | 0.196357 | 0.000000 | 0.000000 |
| Compress::BWTDecode | 0.007616 | 0.003553 | 0.000000 | 0.000000 |
| Compress::HuffEncode | 0.012399 | 0.064160 | 0.000000 | 0.000000 |
| Compress::HuffDecode | 0.006712 | 0.059932 | 0.000000 | 0.000000 |
| Compress::ArithEncode | 0.016113 | 0.010451 | 0.000000 | 0.000000 |
| Compress::ArithDecode | 0.024302 | 0.017067 | 0.000000 | 0.000000 |
| Compress::LZWEncode | 0.011764 | 0.010236 | 0.000000 | 0.000000 |
| Compress::LZWDecode | 0.004899 | 0.004687 | 0.000000 | 0.000000 |
| Distance::Jaro | 0.002197 | 0.004006 | 0.000000 | 0.000000 |
| Distance::NGram | 0.025713 | 0.023684 | 0.000000 | 0.000000 |

Published Kujo1.10.0 source: 5d1eeca402f0dfbd1450452f796417fad0c5aa00. Frozen Kujo SHA-256: 3cab11522ed34d22be09d33ac16d5c4af9887ec0e70f8c4ef93818864d514c14. Comparator binaries are identical to the November 2 comparison. The port and test configuration are byte-identical to the earlier accepted comparison; no timing corrections for machine load are applied. Full identities, raw data and host telemetry are preserved in the companion archive.


## Host observations and interpretation

32 telemetry observations: CPU speed limits 51–100%; occupied swap 1486.0–1582.0 MiB. Occupied swap does not itself prove active swapping. Other laptop activity was uncontrolled; no load correction is applied.

Kujo JIT process-time ratios: 44.02x Rust, 42.62x Goose. JIT is 1.98x the VM's computation speed and 1.47x its total process speed. These are ratios of median per-round suite totals.

Compared with November3, JIT process time was48.858108s then and53.565498s now. Different host conditions and executable prevent attributing this difference solely to code. Kujo1.10.0 is the published release (binary verified against release/kujo-1.10.0-publication.json), not a build of current HEAD6181b4ae. The Rust/Goose binaries retain their earlier versions; this is not a comparison with their latest releases.

Checksum success does not close the all-50 structural-equivalence ledger. This is a diagnostic local test-size comparison, not an official LangArena submission or production ranking. No runtime changes, release, or maintainer contact.

## Process-time medians by benchmark

| Benchmark | Kujo VM s | Kujo JIT s | Rust s | Goose s |
| --- | ---: | ---: | ---: | ---: |
| Binarytrees::Obj | 0.069826 | 0.099568 | 0.017067 | 0.017148 |
| Binarytrees::Arena | 0.074170 | 0.117822 | 0.024659 | 0.022243 |
| Brainfuck::Array | 0.278558 | 0.357273 | 0.025740 | 0.023613 |
| Brainfuck::Recursion | 0.086441 | 0.192321 | 0.023544 | 0.023903 |
| Matmul::Single | 0.562077 | 0.291758 | 0.025903 | 0.017047 |
| Matmul::T4 | 0.302344 | 0.619247 | 0.023936 | 0.025870 |
| Matmul::T8 | 0.260681 | 0.828966 | 0.027222 | 0.026864 |
| Matmul::T16 | 0.312180 | 1.354688 | 0.027969 | 0.038800 |
| Base64::Encode | 0.269305 | 0.494478 | 0.026583 | 0.025818 |
| Base64::Decode | 0.285657 | 0.512253 | 0.024347 | 0.026178 |
| Json::Generate | 0.075979 | 0.301172 | 0.017362 | 0.025985 |
| Json::ParseDom | 0.076145 | 0.306358 | 0.025711 | 0.025032 |
| Json::ParseMapping | 0.079029 | 0.317934 | 0.023094 | 0.017430 |
| CSV::Parse | 0.084372 | 0.308721 | 0.023458 | 0.026336 |
| Etc::Sieve | 0.091599 | 0.169555 | 0.024155 | 0.023071 |
| Etc::TextRaytracer | 5.544641 | 4.459020 | 0.023684 | 0.025933 |
| Etc::NeuralNet | 11.030959 | 7.209270 | 0.026949 | 0.025614 |
| Etc::CacheSimulation | 0.972525 | 1.165540 | 0.026344 | 0.022692 |
| Etc::GameOfLife | 0.149783 | 0.259131 | 0.016871 | 0.025012 |
| Etc::Words | 0.117299 | 0.219944 | 0.016337 | 0.025825 |
| Etc::LogParser | 0.071444 | 0.260902 | 0.027416 | 0.023052 |
| Template::Regex | 0.076669 | 0.179294 | 0.025761 | 0.017282 |
| Template::Parse | 0.100860 | 0.287640 | 0.023066 | 0.016984 |
| Sort::Quick | 13.175919 | 3.807141 | 0.048338 | 0.054105 |
| Sort::Merge | 30.590118 | 12.085975 | 0.055080 | 0.049040 |
| Sort::Self | 1.294523 | 1.000726 | 0.029719 | 0.029424 |
| Graph::BFS | 0.080994 | 0.262794 | 0.017157 | 0.024793 |
| Graph::DFS | 0.084845 | 0.274879 | 0.015969 | 0.015549 |
| Graph::AStar | 0.081869 | 0.395793 | 0.016884 | 0.024008 |
| Hash::SHA256 | 0.152087 | 0.428515 | 0.017268 | 0.023637 |
| Hash::CRC32 | 0.325522 | 0.531967 | 0.024233 | 0.023737 |
| Calculator::Ast | 0.102641 | 0.593047 | 0.017539 | 0.027927 |
| Calculator::Interpreter | 0.285697 | 0.907468 | 0.024409 | 0.022630 |
| Maze::Generator | 2.354881 | 2.139816 | 0.024661 | 0.025699 |
| Maze::BFS | 1.557615 | 1.580568 | 0.026133 | 0.025162 |
| Maze::AStar | 2.106511 | 2.245751 | 0.028277 | 0.026287 |
| CLBG::Fannkuchredux | 0.103786 | 0.296074 | 0.017509 | 0.016965 |
| CLBG::Mandelbrot | 0.430695 | 0.436683 | 0.024832 | 0.025739 |
| CLBG::Nbody | 0.967807 | 0.996522 | 0.025150 | 0.017142 |
| CLBG::Spectralnorm | 0.836232 | 0.511803 | 0.024815 | 0.026024 |
| Compress::BWTEncode | 0.132110 | 0.424246 | 0.016774 | 0.024602 |
| Compress::BWTDecode | 0.090908 | 0.330718 | 0.023225 | 0.024930 |
| Compress::HuffEncode | 0.089772 | 0.242969 | 0.016985 | 0.025062 |
| Compress::HuffDecode | 0.078069 | 0.291487 | 0.025073 | 0.016897 |
| Compress::ArithEncode | 0.095904 | 0.319098 | 0.015674 | 0.016877 |
| Compress::ArithDecode | 0.111328 | 0.575633 | 0.016310 | 0.016354 |
| Compress::LZWEncode | 0.084938 | 0.177825 | 0.023187 | 0.022611 |
| Compress::LZWDecode | 0.081502 | 0.241130 | 0.016894 | 0.022939 |
| Distance::Jaro | 0.072351 | 0.384136 | 0.023318 | 0.016941 |
| Distance::NGram | 0.125884 | 0.280008 | 0.019628 | 0.017001 |

Raw evidence: comparison-rerun-2026-11-29.json.gz (JSON files map relative paths to SHA256 and base64 content; binaries excluded, identities retained).
