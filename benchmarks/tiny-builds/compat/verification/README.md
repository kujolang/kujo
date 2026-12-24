# Tiny Builds · two-host verification · 2026-12-23

[Candidate](https://github.com/kujolang/kujo/tree/de1820975eeee047f57d8a5af8bed193e3e1ec4f/benchmarks/tiny-builds/compat)
led on 10/10 [GitHub](hosted.json) and 10/10 [local](local.json) medians.
The ten rows cover five commands on one 16 MiB log, each run with a path
and a redirected regular file. These results describe this workload only.
The builds remain experimental. Full GNU compatibility is unverified.

Cells show Kujo / GNU median milliseconds, the percentage of GNU time saved
and how often Kujo finished first in the 18 measured pairs. Negative savings
indicate a slower Kujo run.

| Command | Input | [GitHub Actions](https://github.com/kujolang/kujo/actions/runs/51486986955) | Lima · i7-9750H |
|---|---|---|---|
| cat | file | 5.834 / 6.162 (5.3%, 18/18) | 16.863 / 17.723 (4.9%, 12/18) |
| cat | stdin | 5.811 / 6.145 (5.4%, 18/18) | 18.173 / 18.726 (3.0%, 10/18) |
| wc -l | file | 1.046 / 1.662 (37.1%, 18/18) | 7.109 / 9.656 (26.4%, 16/18) |
| wc -l | stdin | 1.017 / 1.669 (39.1%, 18/18) | 8.509 / 9.249 (8.0%, 15/18) |
| wc | file | 5.250 / 66.081 (92.1%, 18/18) | 26.501 / 432.247 (93.9%, 18/18) |
| wc | stdin | 5.583 / 65.905 (91.5%, 18/18) | 26.182 / 421.123 (93.8%, 18/18) |
| grep -F ERROR | file | 1.264 / 1.882 (32.8%, 18/18) | 8.645 / 10.726 (19.4%, 12/18) |
| grep -F ERROR | stdin | 1.207 / 1.743 (30.7%, 18/18) | 8.868 / 9.829 (9.8%, 12/18) |
| grep -E ^ERROR | file | 1.160 / 1.750 (33.7%, 18/18) | 8.102 / 12.182 (33.5%, 15/18) |
| grep -E ^ERROR | stdin | 1.196 / 1.766 (32.3%, 18/18) | 8.036 / 10.702 (24.9%, 14/18) |

## Size and behavior

Complete x86-64 ELF sizes, including headers and embedded data, compared
with [installed GNU files](references.json) on the local guest. The counts
exclude shared libraries. Kujo grep carries Unicode 14 ranges, simple
case folding and accent data.

| Tool | Kujo bytes | GNU bytes |
|---|---:|---:|
| cat | 9,638 | 39,384 |
| wc | 15,756 | 55,824 |
| grep | 294,276 | 186,824 |

All 664 CLI and 368 Spencer comparisons passed. All 12 separate Kujo
help and version checks passed. The [raw banners](new.jsonl) differ in all 12.
A further 76 [boundary and write-error checks](../boundaries.py) passed.

The [previous suite comparison](previous-suites.json) recorded 40 failures
and one additional error. Of these 41 tests, 39 now pass with both builds,
including hash-collision-perf. The two shared deep-path errors also cleared
in the fresh VM. Across the default 1,472 entries, including gnulib, the
[ledger](suites.json) records the following outcomes.

- GNU control — 1260 PASS, 0 FAIL, 0 ERROR, 210 SKIP, 2 XFAIL, 0 XPASS
- Kujo substitution — 1258 PASS, 2 FAIL, 0 ERROR, 210 SKIP, 0 XFAIL, 2 XPASS

The remaining failures are GNU grep help-version and version-pcre. One
expects GNU's version number, the other a PCRE2 version declaration.
Kujo keeps its own name and uses its own experimental regex engine.
The two unexpected passes are glibc-infloop and triple-backref. Skipped
tests provide no evidence of equivalence.

## Measurements over time

[Previous GitHub](previous-hosted.json) and [previous Colima](previous-local.json)
results are preserved with [CLI](previous-new.jsonl) and [regex](previous-regex.jsonl)
evidence for revision 981ef916. Earlier mapped and 8 KiB trials remain in
this directory. The [original report](../README.md) covers the first snapshot.

Intermediate pushes used the same workflow. These runs include different
candidate binaries and runner hardware can vary. They show why a median lead
on two machines cannot establish a universal speedup.

| Development commit | Hosted job | Lower medians |
|---|---|---:|
| 3fce1812 | [51485052317](https://github.com/kujolang/kujo/actions/runs/51485052317) | [10/10](development/51485052317.json) |
| 468b67cf | [51486108524](https://github.com/kujolang/kujo/actions/runs/51486108524) | [10/10](development/51486108524.json) |
| 56f8f2f8 | [51486361791](https://github.com/kujolang/kujo/actions/runs/51486361791) | [10/10](development/51486361791.json) |
| cf1118cf | [51486454082](https://github.com/kujolang/kujo/actions/runs/51486454082) | [10/10](development/51486454082.json) |
| 6d13c3c3 | [51486784657](https://github.com/kujolang/kujo/actions/runs/51486784657) | [6/10](development/51486784657.json) |

## Reproduction

The [workflow](../../../../.github/workflows/tiny-replication.yml) builds
the published revision 9961b8dd and the candidate with their respective
compilers, repeats ELF generation with an empty PATH, then runs the
[standalone verifier](../replicate.py). It checks the archived ELF hashes
before timing, regenerates 16 MiB independently and requires the published
input hash, exit success and the expected SHA-256 for every full output.
The same candidate hashes must appear in the two environments and in
[CLI](new.jsonl) and [Spencer](regex.jsonl) checks. The GNU versions are
9.4 and 3.11. Check same_gnu for binary identity versus the original run.
The local coreutils package changed since the original snapshot.

Each command has one warmup followed by 18 measured triples, using each of
the six execution orders three times and shuffling row order each round.
All three use identical argv and environment, pinned to the same logical
CPU. File and redirected regular stdin write full output to tmpfs. Timing
covers posix_spawn through waitpid, including startup. Input setup and
output hashing are outside the timer. Raw sample columns in nanoseconds
are published Kujo, candidate Kujo, installed GNU. The paired win counts
compare each Kujo build to GNU in the same round. A median lead with
overlapping results does not imply consistent superiority. The local runner used
Lima with two vCPUs, 3 GiB RAM and Ubuntu 24.04.5 after both test suites
finished. We compiled locally using the repository frontend and native backend
in a minimal Rust driver. GitHub built the full CLI independently. SHA-256
identities link both sets of timings, the CLI checks and the suite ledger.
These are two executions of our verifier. No external party certified them.

To replicate, build both revisions as in the workflow on Linux x86-64
with AVX2, POPCNT and Python 3.12. Use the verification checkout for the scripts and the linked candidate for the binaries.

```sh
D=benchmarks/tiny-builds/compat
python3 "$D/replicate.py" target/old target/new > replica.json
python3 "$D/parity.py" target/new
python3 "$D/boundaries.py" target/new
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

Use a disposable Ubuntu 24.04 VM as an ordinary user with a writable
/build, the GNU release archives [coreutils](https://ftp.gnu.org/gnu/coreutils/coreutils-9.4.tar.xz)
and [grep](https://ftp.gnu.org/gnu/grep/grep-3.11.tar.xz) under /audit and
the candidate binaries under /audit/runner. Install gcc, libc6-dev, make,
perl, xz-utils, libpcre2-dev, gettext, gawk, diffutils, libacl1-dev,
libattr1-dev, python3, locales, strace, file, bison, libgmp-dev and libcap-dev.
The verification used the VM root filesystem for /build. Configure used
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
failures.

## Supplemental replay of the 210 shared skips

All 210 had skipped under both GNU and Kujo. No direct tests/cat or tests/wc
cases skipped. coverage.json pairs GNU with the original de182097 binaries
whose hashes were verified against suites.json. The new cat measurements
and checks live separately in [cat](cat/README.md).

[First replay](https://github.com/kujolang/kujo/actions/runs/51488354782)
at cdf51de5 exercised 173 entries with locales, helpers, a pseudo-terminal
and a disposable ext4 filesystem. The 37 deferred factor tests belong to
another utility. [Prerequisite retry](https://github.com/kujolang/kujo/actions/runs/51489943622)
at 9c10efa9 selected 17 remaining skips with additional locales, debugging
symbols, inotify, Perl Expect and a full tmpfs. The first field preserves
their previous pair. These workflow jobs collect Automake outcomes. A job
can upload successfully even when individual tests fail.

- 83 paired passes include 65 from coreutils and 18 from the grep package,
  including supporting libraries.
- GNU passed big-hole, sjis-mb and false-match-mb-non-utf8 where Kujo failed.
  many-regex-performance passed on GNU and was the only missing Kujo result
  at the 480-second group timeout (exit 124). No standalone duration inferred.
- 86 shared skips remain. 56 target Windows. The other 30 include SELinux,
  SMACK, GNU/Hurd, mount and filesystem features, login state, build options,
  locale separators, debugger hooks, disabled tests and two PCRE2 checks
  requiring a newer library than the host's 10.42.

The original two version-related differences remain in suites.json.
The additional grep failures affect functionality independently of branding.
