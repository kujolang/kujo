# Compact grep · 511a6539

The [hosted jobs](https://github.com/kujolang/kujo/actions/runs/51500408796) built the experimental Kujo native executables and ran the GNU controls and substitutions on Ubuntu 24.04. The local runs used a disposable Ubuntu Lima guest. The candidate hashes matched across the two environments. See manifest.json for runner CPUs.

The complete grep executable occupies 92,035 bytes including data and headers. That is 70.2% below [the previous build](../repeat) at 308,327 bytes and 50.7% below the installed GNU grep 3.11 at 186,824 bytes. Shared libraries are excluded. [The first compact build](first) was smaller but generally slower than the previous Kujo build on GitHub.

## Compact build vs GNU

Percent change in elapsed time relative to GNU. Negative means less time. Each run has 18 timed observations per executable. Pooled medians combine all 54 observations per runner group. File and stdin both use a warm 16 MiB log on tmpfs. Each stdin run redirects the regular file.

| Command | Input | GitHub 1 | 2 | 3 | Pooled | Lima 1 | 2 | 3 | Pooled |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| cat | file | -6.1% | -3.7% | -13.1% | -10.3% | -7.3% | -1.8% | -6.3% | -7.5% |
| cat | stdin | -6.4% | -5.9% | -5.2% | -1.9% | -6.5% | -9.3% | -12.4% | -8.6% |
| wc -l | file | -37.5% | -16.3% | -16.6% | -18.0% | -22.3% | -36.1% | -36.6% | -31.6% |
| wc -l | stdin | -39.0% | -16.7% | -19.1% | -18.9% | -35.2% | -19.9% | -23.4% | -21.8% |
| wc | file | -92.2% | -92.2% | -90.9% | -92.0% | -93.9% | -94.3% | -94.0% | -94.0% |
| wc | stdin | -91.7% | -92.4% | -90.9% | -92.0% | -94.1% | -94.1% | -93.9% | -94.0% |
| grep -F ERROR | file | -31.9% | -22.7% | -27.8% | -23.9% | -20.0% | -29.4% | -30.4% | -27.0% |
| grep -F ERROR | stdin | -29.3% | -22.9% | -27.0% | -25.8% | -18.7% | -36.2% | -33.8% | -31.9% |
| grep -E ^ERROR | file | -30.8% | -23.6% | -27.8% | -28.1% | -42.3% | -26.1% | -27.6% | -31.0% |
| grep -E ^ERROR | stdin | -28.8% | -23.2% | -25.3% | -24.3% | -23.0% | -27.9% | -34.1% | -30.0% |

## Compact grep vs previous Kujo grep

Percent change in elapsed time relative to 3c5417b7. Negative means less time. Each run has 18 timed observations per executable. Pooled medians combine all 54 observations per runner group. File and stdin both use a warm 16 MiB log on tmpfs. Each stdin run redirects the regular file.

| Command | Input | GitHub 1 | 2 | 3 | Pooled | Lima 1 | 2 | 3 | Pooled |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| grep -F ERROR | file | -0.1% | 0.5% | 0.1% | 0.1% | 0.2% | -8.8% | -5.0% | -5.4% |
| grep -F ERROR | stdin | 0.8% | -0.4% | -0.8% | -0.8% | 4.0% | 2.2% | -21.1% | -2.3% |
| grep -E ^ERROR | file | -0.6% | -1.5% | -0.3% | -0.3% | -18.8% | -17.7% | -3.1% | -13.6% |
| grep -E ^ERROR | stdin | -1.7% | -0.2% | -1.6% | -1.6% | 9.4% | -8.0% | -3.9% | -4.4% |

Runs used shuffled execution orders with all six permutations represented three times, one warmup per executable, pinned affinity, and output digest verification. Host contention and CPU variation can affect timings. The paired pre-size tests use a separate schedule from the main comparison. No performance claim extends beyond these inputs. The cat and I/O diagnostic rows are separate.

## GNU suite outcomes

- GitHub coreutils-9.4 control {"PASS":955,"SKIP":164} → Kujo {"PASS":955,"SKIP":164}
- GitHub grep-3.11 control {"PASS":326,"SKIP":25,"XFAIL":2} → Kujo {"PASS":324,"SKIP":25,"XPASS":2,"FAIL":2}
- Lima coreutils-9.4 control {"PASS":953,"SKIP":166} → Kujo {"PASS":953,"SKIP":166}
- Lima grep-3.11 control {"PASS":325,"SKIP":26,"XFAIL":2} → Kujo {"PASS":323,"SKIP":26,"XPASS":2,"FAIL":2}

Default make check includes unrelated utilities and library tests. Each control and substitution used an unprivileged account. The local coreutils pair covers both compact builds because cat and wc were byte-identical. The grep tests ran again after the final change. The *.final files contain separate targeted reruns with expensive tests enabled. Skips leave coverage gaps. The Kujo version banner and regex engine intentionally differ from GNU. See parity.jsonl for the raw identity differences and regex.jsonl for Spencer coverage. These results do not establish full GNU compatibility.
