# Two-host verification · batch 1

The [original report](../README.md) describes a single local observation.
Use this directory for follow-up measurements and compatibility status.
All builds here remain experimental. The targeted checks pass, but the
upstream suites expose behavioral differences. Avoid drop-in claims.

## Final results

In the last comparison, the published tools had lower medians on 4/10
hosted and 9/10 local comparisons. The updated tools led on 7/10 hosted
and 10/10 local comparisons. A sizeable lead on every command was not
reproduced. On the hosted runner default wc took about one eleventh of
GNU's time. File cat saved 5.2%. Three of four hosted grep medians were slower.

Each cell lists median milliseconds for published Kujo / updated Kujo / GNU.

| Command | Input | GitHub AMD EPYC 7763 | Colima Intel i7-9750H |
|---|---|---:|---:|
| `cat` | file | 7.898 / 7.871 / 8.303 | 12.879 / 12.757 / 13.565 |
| `cat` | stdin | 7.835 / 7.845 / 8.267 | 13.353 / 13.692 / 15.400 |
| `wc -l` | file | 2.610 / 1.773 / 2.383 | 6.063 / 5.460 / 8.280 |
| `wc -l` | stdin | 2.589 / 1.706 / 2.387 | 6.286 / 6.027 / 8.213 |
| `wc` | file | 15.020 / 10.691 / 119.730 | 35.375 / 22.125 / 364.164 |
| `wc` | stdin | 14.893 / 10.287 / 119.750 | 36.195 / 21.701 / 366.035 |
| `grep -F ERROR` | file | 3.101 / 2.893 / 2.863 | 7.116 / 7.364 / 8.100 |
| `grep -F ERROR` | stdin | 2.904 / 2.719 / 2.637 | 5.956 / 7.338 / 7.919 |
| `grep -E ^ERROR` | file | 2.942 / 2.616 / 2.666 | 7.389 / 6.750 / 8.140 |
| `grep -E ^ERROR` | stdin | 2.996 / 2.891 / 2.729 | 8.582 / 7.065 / 8.297 |

The matched default checks covered 1,472 test entries per configuration.
Six coreutils and 34 grep tests passed with GNU and failed after substitution.
The grep hash-collision-perf fixture hit the test file limit, 21 grep passes
became skips and two expected failures became unexpected passes. The
two shared deep-path errors were caused by the environment's pathname
length limit. Do not count the 1,144 passes as direct equivalence tests.
See the per-test ledger below for exact outcomes.

Reproduced examples include grep treating an invalid cross-pattern BRE
backreference as no match (status 1 instead of 2) and wc missing padding
for a redirected regular input list with --files0-from=-. The smaller
CLI and Spencer checks remain green despite these failures.

## Revisions and runs

| Candidate | GitHub-hosted Ubuntu 24.04 | Colima Ubuntu 24.04 | Change |
|---|---|---|---|
| [3f1c5025](https://github.com/kujolang/kujo/actions/runs/51479186809) | [Raw samples](mapped-hosted.json) | [Raw samples](mapped-local.json) | AVX2 32-byte word masks and 128-byte tally loop, filesystem copy attempt and shared search load |
| [2642ae06](https://github.com/kujolang/kujo/actions/runs/51479908039) | [Raw samples](small-hosted.json) | [Raw samples](small-local.json) | Buffered line counts and 8 KiB grep records |
| [981ef916](https://github.com/kujolang/kujo/actions/runs/51480777386) | [Raw samples](hosted.json) | [Raw samples](local.json) | 128 KiB grep records and bulk tail copies |

The first three-way rerun used the mapped version. The second tested
buffered reads because the first hosted run favored GNU on line counts and
literal searches. The 8 KiB grep reader regressed on the hosted runner. The third run uses paired 128 KiB buffers, with a 512 KiB aggregate native stack buffer ceiling. All rounds are retained. Compare improvements **within**
a run. Load and hardware differ between hosts and between runs.

The [workflow](../../../../.github/workflows/tiny-replication.yml) builds
the published revision 9961b8dd and the candidate with their respective
compilers, repeats ELF generation with an empty PATH, then runs the
[standalone verifier](../replicate.py). It checks the archived ELF hashes
before timing, regenerates 16 MiB independently and requires the published
input hash, exit success and the expected SHA-256 for every full output.
The same candidate hashes must appear in the two environments and in
[CLI](new.jsonl) and [Spencer](regex.jsonl) checks. The GNU versions are
9.4 and 3.11. Check same_gnu for binary identity versus the original run.
The hosted coreutils and guest coreutils are different distribution builds.

Each command has one warmup followed by 18 measured triples, using each of
the six execution orders three times and shuffling row order each round.
All three use identical argv and environment, pinned to the same logical
CPU. File and redirected regular stdin write full output to tmpfs. Timing
covers posix_spawn through waitpid, including startup. Input setup and
output hashing are outside the timer. Raw sample columns in nanoseconds
are published Kujo, candidate Kujo, installed GNU. The paired win counts
compare each Kujo build to GNU in the same round. A median lead with
overlapping results does not imply consistent superiority. The shared
Colima host also ran other workloads. The GNU test container was paused
during the local trials. GitHub Actions is a separate machine running our
verification code. No independent third party has certified these results.
For the final local run, we used the unchanged published binaries and the
new ELFs from the hosted job artifact after verifying the ZIP checksum.
The cat and wc hashes match the previous round, so those coreutils
results apply unchanged. The final grep binary ran the entire grep suite.

To replicate, build both revisions as in the workflow on Linux x86-64
with AVX2, POPCNT and Python 3.12. Run from the candidate checkout:

```sh
D=benchmarks/tiny-builds/compat
python3 "$D/replicate.py" target/old target/new > replica.json
python3 "$D/parity.py" target/new
python3 "$D/spencer.py" target/new target/grep-3.11.tar.xz
```

## GNU suites

[Per-test ledger](suites.json) pairs GNU control and Kujo-substituted
results. The GNU references for these tests are built from source. They
are distinct from the distro binaries used in the timings. The suite
harness checks binary hashes before and after the run. Only src/cat and
src/wc in coreutils and src/grep in grep are replaced. Tests may use those
commands as helpers. Passing unrelated utilities and gnulib tests do not
add to Kujo parity coverage. Identity tests remain untouched upstream.
A skip is unverified. XFAIL is an expected failure and XPASS an unexpected
pass. ERROR is a harness error. The dashboard distinguishes these outcomes.

Use a disposable Ubuntu 24.04 container as an ordinary user with a writable
/build, the GNU release archives [coreutils](https://ftp.gnu.org/gnu/coreutils/coreutils-9.4.tar.xz)
and [grep](https://ftp.gnu.org/gnu/grep/grep-3.11.tar.xz) under /audit and
the candidate binaries under /audit/runner. Install gcc, libc6-dev, make,
perl, xz-utils, libpcre2-dev, gettext, gawk, diffutils, libacl1-dev,
libattr1-dev, python3, locales, strace, file, bison, libgmp-dev and libcap-dev.
The verification used a 900 MiB tmpfs build directory. Configure used
--disable-nls. The final paired checks had C, C.utf8, en_US, fr_FR, cs_CZ,
tr_TR and zh_CN UTF-8, fr_FR Latin-1, zh_CN GB18030, ja_JP EUC-JP and
ru_RU KOI8-R locales installed. Some locale probes at configure time
preceded locale installation. Upstream defaults exclude opt-in expensive
tests, privileged tests and tests requiring unavailable facilities.
The grep runs use a 256 MiB per-file limit to bound pattern generation in
hash-collision-perf. No test list or expected output is patched.

```sh
for package in grep-3.11 coreutils-9.4; do
  for stage in build control kujo; do
    bash /audit/upstream.sh "$package" "$stage" || exit
  done
done
# From the directory with the resulting .results and .hash files
node /audit/suites.mjs > suites.json
```

[upstream.sh](../upstream.sh) collects outcomes even when make check exits
2. Inspect package logs and totals to distinguish test failures from build
failures. The first grep pass had fewer locales installed and was repeated
with the final candidate and matched environment for the published ledger.
