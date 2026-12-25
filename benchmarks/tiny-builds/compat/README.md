# GNU compatibility candidates · batch 1

> **Historical single-host snapshot.** See [two-host replication and full upstream test results](verification/) for the current status. The original binaries did not reproduce a clean sweep on the hosted runner. Later builds have separate measurements.

**Experimental. Full GNU compatibility remains unverified.** [Charts](../site)
and raw files refer to [030f7a8d](https://github.com/kujolang/kujo/tree/030f7a8d2abd15fc5c69e273c5dfdd2cd7fabf5b/benchmarks/tiny-builds/compat)
on 2026-12-23. The [original experiments](../observations) have different
source, hashes and behavior. Never substitute their smaller file sizes here.

## What ran

| Source | Kujo ELF bytes | Installed GNU bytes | CLI behavior | Kujo identity |
|---|---:|---:|---:|---:|
| [cat](cat.kujo) | 8,905 | 39,384 | 174/174 | 4/4 |
| [wc](wc.kujo) | 13,677 | 55,824 | 194/194 | 4/4 |
| [grep](grep.kujo) | 138,742 | 186,824 | 296/296 | 4/4 |

The compiler emits one read/execute segment containing the whole file. No
dynamic loader, libc, Kujo runtime, external assembler, linker, C generation,
packing or stripping. Rust builds the compiler. The source includes all
option parsing, counting, formatting and matching logic. SSE2 and AVX2 byte masks and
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
data. Both locales count separately. These are 1,032 exact behavior passes in 1,032 executions.
No upstream shell scripts are run. This covers two data sets within a much
larger upstream test suite.

### Outstanding differences

- Kujo help and version are evaluated separately. All 12 identity checks
  pass. All 12 GNU byte comparisons differ. Both outputs are in strict.jsonl.
- The former five grep failures now pass. Named references and Unicode
  category and primary script lookup cover a subset of Perl syntax.
  Regenerate the embedded Unicode 14.0 ranges with
  `python3 unicode_table.py /path/to/UCD.zip` in this directory using the
  [pinned archive](https://www.unicode.org/Public/zipped/14.0.0/UCD.zip).
  The generator verifies SHA-256. See [license](UNICODE-LICENSE.txt).
- Use stable inputs. Large regular files can be mapped read-only until
  process exit. Truncation during access can cause SIGBUS. The kernel
  transfer path falls back to buffered reads when unsupported.
- Coverage gaps include locale and Unicode tables, unusual filename quoting,
  devices, filesystem races, POSIXLY_CORRECT, signal behavior, option
  combinations, recursive traversal order, nested regex constructs and
  resource limits. The native stream reader borrows buffers until its next
  call. Oversized records, pattern files, file lists and before-context input
  can retain memory until exit. The matcher uses bounded pattern, directory
  queue and backtracking storage. Run on trusted inputs with OS isolation
  where needed. These are experimental binaries.
- Extend coverage to broader upstream suites and independently replicate before marketing.

## Reproduce from the repository root

The build script passes `--batch1-layout` to restore the 8,000-instruction helper-sharing threshold and ordinary calls for checked word access used by the published compiler at 511a6539. The later batches use 600 instructions and inline those accesses in loops. Both policies compile the same Kujo sources with the same permission checks.


Build the compiler with the pinned lockfile. Use fresh output directories.
The script repeats native compilation with an empty executable search path
and compares the two ELFs byte for byte. The compile-time file grant allows
reading arbitrary paths under the process's OS permissions.

```sh
cargo build --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml
benchmarks/tiny-builds/compat/build.sh target/compat-new
cargo test --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml
```

Run the tests on Linux x86-64 with AVX2 and POPCNT, Python 3.12, coreutils 9.4 and
grep 3.11 under /usr/bin. Use Python assertions. The strict test intentionally
exits nonzero on behavior or Kujo identity failure. DETAIL=1 prints the observed differences.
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

## Timing observations

Ubuntu 24.04.4, Linux 6.8.0-117-generic, Colima x86-64 VM with two virtual
CPUs and 2 GiB RAM, Intel Core i7-9750H host. The host was shared and timings
vary. Build host used Rust 1.96.0, dev profile without debug information or
incremental compilation. [Sample and binary hashes, argv and raw times](results/sample.jsonl)
cover 16 MiB of 64-byte ASCII records in warm tmpfs with LC_ALL=C. Each
16 KiB block contains one ERROR record. File and redirected regular-file
stdin runs both write full output to a tmpfs file. All exit codes were 0.
Every result was hashed outside timing and checked against its counterpart.

Each row gives milliseconds from launch through exit, median (min–max) of
ten alternating pairs after one warmup pair. GNU ran first in warmup, Kujo
first in trial one. No samples removed. Timeout 240 seconds. Raw rows include
wall nanoseconds, user and system microseconds and wait4 RSS in KiB. RSS can
include pre-exec parent memory and is unsuitable for memory comparisons.
No cold-start test. Kujo recorded lower medians on all ten rows here.
Several ranges overlap, especially cat. Small differences can reverse on a shared host.

| Command | Input | Kujo ms | GNU ms |
|---|---|---:|---:|
| `cat` | file | 22.84 (17.05–26.24) | 23.02 (18.88–30.21) |
| `cat` | stdin | 20.96 (16.10–24.84) | 23.30 (17.95–28.74) |
| `wc -l` | file | 11.91 (7.97–15.19) | 12.66 (8.59–14.78) |
| `wc -l` | stdin | 9.82 (6.99–13.45) | 11.64 (8.61–13.90) |
| `wc` | file | 59.47 (54.14–65.13) | 597.64 (549.94–681.01) |
| `wc` | stdin | 58.83 (52.69–65.33) | 570.86 (546.86–631.78) |
| `grep -F ERROR` | file | 12.37 (9.29–15.59) | 15.84 (11.10–18.54) |
| `grep -F ERROR` | stdin | 13.25 (10.43–16.56) | 16.20 (13.98–22.75) |
| `grep -E ^ERROR` | file | 17.01 (9.20–73.09) | 18.35 (12.68–54.71) |
| `grep -E ^ERROR` | stdin | 9.77 (7.79–14.68) | 14.88 (12.29–17.90) |

### Additional GNU grep cases

Run `bash grep_edges.sh /path/to/bin` on sparse-capable Linux with Shift JIS,
GB18030 and Big5-HKSCS locales installed. Binary rejection can terminate
an unterminated record at NUL. Legacy multibyte support covers character
boundaries and dot stepping, with incomplete locale-specific classes and
collation. Large pattern sets index provable full-record matches, retaining
ordinary regex evaluation on a miss. The native liveness work cap increased
from 8M to 12M set elements to accommodate the inlined checks.

For repeated verification the workflow runs three independent hosted jobs.
Each also compiles the same grep scanner with its input hint forced both ways
for an isolated comparison via replicate.py --strategies. These secondary
measurements never replace the standard ten rows. CPUID leaf zero and leaf
seven select bounded regular-file mappings on wide-vector Intel servers.
The fallback remains AVX2 buffered input. No AVX-512 instruction is required.

The two-byte scan now has an optional 64-byte AVX-512BW loop with a
32-byte AVX2 fallback. It checks CPUID, OSXSAVE and XCR0 once at startup.
The wide loop stops on either byte and falls through to the narrow loop to
locate the first hit. Both paths check the remaining length before loading.
The hosted replicas run boundary and grep parity tests on the selected path.

Unicode data remains embedded in the ELF. The native backend folds literal
hexadecimal strings with native_hex at compile time. native_u32le checks
the four-byte read and native_shr takes a constant bit count from 0 to 63.
Property transitions are grouped into pages of 64 scalars. Two-byte
records contain a six-bit offset and ten-bit category/script pair index.
Case and accent tables use 256-scalar pages and three bytes per mapping.
The pinned Unicode data preserves planes, checked on every regeneration.
No external lookup files or startup decompression are needed.

For large programs the compiler profiles the initial inline expansion
and shares repeated scalar and unit helpers through native calls. Values
live in the caller are preserved. Helpers that allocate escaping storage
or need the process entry stack stay inline.

To compare the compiled property, simple fold and accent lookups for all
1,114,112 code points against the original Unicode 14 data, use the same
pinned UCD archive as the generator. The probe writes eight bytes per
code point. The generator independently calculates the expected digest
from the source rows. Run on Linux x86-64 from the repository root with
a fresh output path.

```bash
set -eo pipefail
python3 benchmarks/tiny-builds/compat/unicode_table.py UCD.zip --probe >target/probe.kujo 2>target/probe.sha
target/debug/kujo-tiny native --allow-fs-read target/probe.kujo -o target/probe
target/probe | sha256sum -c target/probe.sha
```
