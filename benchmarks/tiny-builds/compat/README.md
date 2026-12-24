# GNU compatibility candidates · batch 1

**Full parity failed. Hold public size and speed comparisons.** These results
are for [f255d82d](https://github.com/kujolang/kujo/tree/f255d82db6392dc9c404c873f5c2bedfd4d41514/benchmarks/tiny-builds/compat)
on 2026-12-23. The [original experiments](../observations) have different
source, hashes and behavior. Never substitute their smaller file sizes here.

## What ran

| ID | Source | Kujo ELF bytes | Installed GNU executable bytes | Exact CLI cases | Status |
|---|---|---:|---:|---:|---|
| 01 | [cat](cat.kujo) | 8,595 | 39,384 | 170/174 | incomplete |
| 03 | [wc](wc.kujo) | 12,294 | 55,824 | 174/178 | incomplete |
| 06 | [grep](grep.kujo) | 55,697 | 186,824 | 237/246 | incomplete |

The compiler emits one read/execute segment containing the whole file. No
dynamic loader, libc, Kujo runtime, external assembler, linker, C generation,
packing or stripping. Rust builds the compiler. The source includes all
option parsing, counting, formatting and matching logic. SSE2 byte masks and
POPCNT are compiler operations. All three binaries ran on a Linux guest
without Kujo installed. Sizes are logical file lengths including headers
and literal bytes. The GNU distribution binaries have dynamic dependencies
excluded from these counts. None of these numbers establish feature parity.

[Strict checks](results/strict.jsonl) use identical argv including argv[0],
working directory, input bytes and environment. They require exact stdout,
stderr and exit status across C and C.utf8. The cases include multiple paths,
dash operands, pipes, binary data, missing input, directories, invalid options,
short and long records, /dev/full and bounded self-append checks. The
[upstream data run](results/sp.jsonl) adds 110/110 basic and 258/258 extended
regex comparisons using active three-field rows from GNU grep 3.11's Spencer
data. Both locales count separately. These are 949 passes in 966 executions.
No upstream shell scripts are run. This covers two data sets within a much
larger upstream test suite.

### Outstanding differences

- All tools return Kujo-specific help and identify themselves as Kujo.
  That accounts for 12 byte mismatches. Keep identity truthful.
- Five false negatives remain in grep cases 118–120. Unicode letter properties
  and named backreferences fail in both locales. Greek script matching fails
  in C.utf8. GNU exits 0 with a match and Kujo exits 1. The hand-written
  matcher implements a subset of Perl syntax. Passing BRE and ERE data says
  nothing about complete PCRE support.
- Coverage gaps include locale and Unicode tables, unusual filename quoting,
  devices, filesystem races, POSIXLY_CORRECT, signal behavior, option
  combinations, recursive traversal order, nested regex constructs and
  resource limits. The native stream reader borrows buffers until its next
  call. Oversized records, pattern files, file lists and before-context input
  can retain memory until exit. The matcher uses bounded pattern, directory
  queue and backtracking storage. Run on trusted inputs with OS isolation
  where needed. These are experimental binaries.
- Next work starts with the actual false negatives, followed by the broader
  GNU suites and independent replication. No release, site, social post or
  comparison graphic has been authorized by this run.

## Reproduce from the repository root

Build the compiler with the pinned lockfile. Use fresh output directories.
The script repeats native compilation with an empty executable search path
and compares the two ELFs byte for byte. The compile-time file grant allows
reading arbitrary paths under the process's OS permissions.

```sh
cargo build --locked --no-default-features --features runtime-network --bin kujo
benchmarks/tiny-builds/compat/build.sh target/compat-new
cargo test --locked --no-default-features --features runtime-network --test native_elf
```

Run the tests on Linux x86-64 with POPCNT, Python 3.12, coreutils 9.4 and
grep 3.11 under /usr/bin. Use Python assertions. The strict test intentionally
exits nonzero on any difference. DETAIL=1 prints the observed differences.
The second driver reads only the pinned GNU archive's data, checking SHA-256
before use. The Python drivers provide an independent OS-level oracle,
subprocess limits, byte capture and wait4 timing. The ELFs have no Python
dependency.

```sh
D=benchmarks/tiny-builds/compat
DETAIL=1 python3 "$D/parity.py" target/compat-new
curl -fL https://ftp.gnu.org/gnu/grep/grep-3.11.tar.xz -o target/grep-3.11.tar.xz
python3 "$D/spencer.py" target/compat-new target/grep-3.11.tar.xz
python3 "$D/sample.py" target/compat-new
```

## Internal timing observations

Ubuntu 24.04.4, Linux 6.8.0-117-generic, Colima x86-64 VM with two virtual
CPUs and 2 GiB RAM, Intel Core i7-9750H host. The host was shared and timings
vary. Build host used Rust 1.96.0, dev profile without debug information or
incremental compilation. [Sample and binary hashes, argv and raw times](results/sample.jsonl)
cover 16 MiB of 64-byte ASCII records in warm tmpfs with LC_ALL=C. Each
16 KiB block contains one ERROR record. File and redirected regular-file
stdin runs both write full output to a tmpfs file. All exit codes were 0.
Every result was hashed outside timing and checked against its counterpart.

Each row gives milliseconds from launch through exit, median (min–max) of
five alternating pairs after one warmup pair. GNU ran first in warmup, Kujo
first in trial one. No samples removed. Timeout 240 seconds. Raw rows include
wall nanoseconds, user and system microseconds and wait4 RSS in KiB. RSS can
include pre-exec parent memory and is unsuitable for memory comparisons.
No cold-start test. Default wc had lower medians with overlapping ranges.
The GNU medians were lower for the other commands.

| Command | Input | Kujo ms | GNU ms |
|---|---|---:|---:|
| `cat` | file | 23.16 (13.82–26.73) | 19.18 (15.18–24.68) |
| `cat` | stdin | 18.73 (15.86–26.19) | 18.60 (16.24–28.67) |
| `wc -l` | file | 14.83 (13.17–17.53) | 9.26 (7.29–10.45) |
| `wc -l` | stdin | 15.96 (12.67–74.28) | 11.08 (7.53–12.43) |
| `wc` | file | 404.08 (393.04–491.86) | 432.88 (404.97–475.52) |
| `wc` | stdin | 417.29 (414.21–430.43) | 428.43 (420.12–430.07) |
| `grep -F ERROR` | file | 21.34 (20.93–22.74) | 9.42 (7.88–12.66) |
| `grep -F ERROR` | stdin | 19.62 (18.14–22.56) | 8.70 (6.87–10.04) |
| `grep -E ^ERROR` | file | 19.16 (18.47–22.61) | 8.86 (7.88–11.59) |
| `grep -E ^ERROR` | stdin | 19.17 (17.73–21.37) | 11.46 (9.29–11.73) |
