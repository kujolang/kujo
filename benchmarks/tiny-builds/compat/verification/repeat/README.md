# Repeated native measurements · 3c5417b7

The [experimental build](https://github.com/kujolang/kujo/actions/runs/51492716963) used three hosted Linux jobs and three fresh runs inside the same Lima guest. Each cell reports the percent reduction in median time relative to GNU for a single 18-trial run. A negative value means Kujo took longer. File and stdin use the same warm 16 MiB regular file on tmpfs. No pipes or storage throughput were measured.

| Workload | Input | GitHub 1 | GitHub 2 | GitHub 3 | Lima 1 | Lima 2 | Lima 3 |
|---|---|---:|---:|---:|---:|---:|---:|
| cat  | file | 10.4% | 6.0% | 5.9% | 5.0% | 14.6% | 6.1% |
| cat  | stdin | 8.1% | 5.8% | 4.9% | 8.6% | 12.7% | 8.5% |
| wc -l | file | 16.2% | 31.0% | 28.5% | 30.2% | 14.7% | 27.3% |
| wc -l | stdin | 18.6% | 32.4% | 24.8% | 20.0% | 18.5% | 30.9% |
| wc  | file | 91.7% | 90.8% | 91.1% | 93.3% | 93.6% | 93.9% |
| wc  | stdin | 91.4% | 90.8% | 91.2% | 93.7% | 93.4% | 93.8% |
| grep -F ERROR | file | 24.2% | 31.5% | 10.4% | 21.6% | 18.8% | 21.9% |
| grep -F ERROR | stdin | 24.8% | 28.7% | 8.9% | 19.3% | 14.7% | 12.2% |
| grep -E ^ERROR | file | 24.6% | 32.2% | 10.0% | 16.1% | 21.6% | 21.9% |
| grep -E ^ERROR | stdin | 26.4% | 26.2% | 9.0% | -0.5% | 21.3% | 24.2% |
| **Lower medians** | | 10/10 | 10/10 | 10/10 | 9/10 | 10/10 | 10/10 |

## Input path comparison

The four grep rows were repeated with the same source and forced buffered versus mapped input. Below, positive means mapping took less time, relative to buffered input. Each row covers the range of the four changes. These diagnostic experiments do not count toward the ten results.

- hosted-1 · Intel(R) Xeon(R) 6975P-C · 19.0% to 28.1%
- hosted-2 · AMD EPYC 9V74 80-Core Processor · -26.1% to -18.5%
- hosted-3 · AMD EPYC 7763 64-Core Processor · -24.7% to -14.3%
- local-1 · Intel Core i7-9750H · -24.0% to 7.1%
- local-2 · Intel Core i7-9750H · -9.4% to 6.3%
- local-3 · Intel Core i7-9750H · -7.9% to 9.9%

[The first three jobs](https://github.com/kujolang/kujo/actions/runs/51491750771) tested 9d447747 before optional wide scans. The first/ directory preserves these trials, including losses. Mapping saved 10–14% on the two Intel hosts and cost 26–30% on AMD. Comparing separate jobs cannot isolate the effect of a CPU feature.

## Correctness

The unprivileged full make check targets ran in a disposable Ubuntu guest. The two GNU releases in upstream.sh were digest checked, built once and tested against controls. Only the corresponding binaries were swapped. The grep test process retained the 256 MiB output file cap. Skips depend on installed locales and test prerequisites. See suites.json for both outcomes per test.

- coreutils-9.4 · GNU {"PASS":919,"SKIP":200} · Kujo {"PASS":919,"SKIP":200}
- grep-3.11 · GNU {"PASS":301,"SKIP":50,"XFAIL":2} · Kujo {"PASS":300,"SKIP":49,"XPASS":2,"FAIL":2}

The four supplemental grep cases ran with expensive tests enabled, separately from the default suite. See control.final and kujo.final. The two version checks still expect GNU branding and PCRE2 version information. Kujo uses its own engine. CLI identity tests remain separate. Full drop-in compatibility is unverified.

Social PNGs in the site share directory pool three sets of 18 candidate samples and the same number of GNU samples per command. The cat graphics use the supplemental cat trials. Each time reduction on a card is relative to the slower pooled median.

## Repeatability

Across three 18-trial runs, the lower-median scores were 10/10, 10/10 and
10/10 on GitHub, and 9/10, 10/10 and 10/10 on Lima. In Lima run one, grep
-E on redirected stdin took 0.5% longer at the median and won 9/18 pairs.
Other compiler processes were active on the Mac during local measurements.
Pooling all 54 observations per binary and workload yields 10/10 in each
runner group. This aggregate does not imply every trial or run won.

The default suite's 249 Kujo skips include other utilities and library
checks. They are environment-dependent and differ from the 210 on the
previous guest. All direct cat and wc tests passed. The two XPASS entries
are glibc-infloop and triple-backref. Kujo passed both tests marked as
expected failures by the GNU suite.
