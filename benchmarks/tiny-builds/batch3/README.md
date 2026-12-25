# Kujo Tiny Builds · Batch 3

Seven experimental Linux x86-64 tools on `bench/tiny-builds-batch-3`, branched from Batch 2 at 6435cc70. [Interactive dashboard and social charts](https://kujo-tiny-builds.devio-digital.workers.dev/batch-3) · [Hosted verification](https://github.com/kujolang/kujo/actions/runs/51791692541).

The compiler lowers Kujo directly to ELF. Each candidate is a standalone file without libc, a Kujo runtime, interpreter or dynamic dependencies. The compiler itself uses Rust. The benchmarks run external GNU programs only as separate controls. Both xargs implementations run the specified child program. Its size is excluded from both file sizes, and execution time includes the child.

**Partial compatibility.** Keep system utilities installed. Use explicit paths in a disposable directory with trusted inputs. This branch changes neither the installer nor the stable language.

| Program | Implemented examples | Scope limits |
|---|---|---|
| cut | `-d: -f2`, byte ranges, lists, complement, NUL records | Single-byte delimiters, byte-based character selection, partial diagnostics |
| tr | ranges, common ASCII classes, delete, squeeze, truncate | Byte sets, limited escapes and class syntax. SIMD translations use a checked contiguous offset |
| tail | signed line and byte counts, multiple files, NULs, single-file `-f` | Polls one descriptor. No rotation tracking. Pipes and long suffixes can buffer the input |
| diff | normal change hunks, binary detection, `-qsi`, text mode | No directory or unified diffs. Changed middle limited to 8,388,608 LCS cells. Tie choices can differ |
| find | physical traversal, type, case-sensitive and folded name, depth limits, NUL output | Implicit conjunction, * and ? globs. No actions or full expression language |
| du | allocated and apparent size, totals, depth, inode counts, hard link deduplication | No symlink following or environment-based unit selection. 65,536 hard links in the deduplication table |
| xargs | quoting, NUL and delimiter parsing, count limits, replacement, bounded parallel execution | Collects stdin before dispatch. Up to 128 workers and 128 KiB packed argv. Some quoting, exec errors and exit mappings differ |

Both walkers store directory batches for the active path, capped at roughly 16 MiB with a 4,095-byte pathname limit. They use Linux dirent and stat layouts. The native compiler checks file access for metadata, directory opens and seeks. Only xargs is granted process execution. It searches PATH, passes an argument vector without an implicit shell, redirects child input from /dev/null and waits for children. Invoked programs have the user's privileges. Never feed untrusted data into commands that interpret arguments as code or options.

## Reproduce

Use a fresh non-root Linux x86-64 guest with AVX2, Rust, Python 3, GNU coreutils, diffutils, findutils, binutils and the usual GNU build tools including make, a C compiler, Perl, curl and xz. The C toolchain builds upstream test prerequisites only. Python controls Linux subprocesses, compares raw bytes, checks signals and times launches independently of the Kujo runtime.

```sh
cargo build --locked --no-default-features --features runtime-network --bin kujo
cargo test --locked --no-default-features --features runtime-network --test native_elf
benchmarks/tiny-builds/batch3/build.sh
cd target/batch3
python3 ../../benchmarks/tiny-builds/batch3/verify.py
bash ../../benchmarks/tiny-builds/batch3/upstream.sh
```

On systems with uutils defaults, set GNU_BIN to an absolute directory with GNU commands under their usual names. The local VM used symlinks to the GNU binaries. The hosted workflow uses Ubuntu 24.04 packages. The local guest runs Ubuntu 26.04. Versions and CPU models are recorded in each report.

## Evidence

- [Local results](results/local.json) and [hosted results](results/hosted.json) pair Kujo first with GNU second. Each file includes SHA-256 hashes, executable sizes, raw branded help/version differences, comparison counts and individual timings. The harness checks exit status, stdout and stderr in C and C.utf8, checks each timed workload separately and confirms tail follows an append. Branded banners are tested separately.
- [Local scripts](results/local-suites.txt) and [hosted scripts](results/hosted-suites.txt) list the selected scripts from checksum-pinned coreutils 9.4, diffutils 3.10 and findutils 4.9.0 archives. These are regression samples, not full upstream suites. Zero means pass and 77 means skipped. The cut memory probe can skip a small ELF below its 1,000 KiB search floor. The runner records the original skip and extends only the search range for that retry. The procfs diff script requires /proc/cmdline to report zero size.
- Each tool is compiled twice, including once without tools on PATH. The harness rejects dynamic or writable-executable files. Both runners must produce matching Kujo hashes.
- Timings use three warmup pairs and 15 alternating measured pairs. Both tools receive the same input and write to /dev/null after a separate output check. Times include process startup. They describe these workloads and machines only. The diff measurements compare equal files. The larger find and du measurements use 1,024 empty files. Timings close to parity can change with load or scheduler noise.

Run `node ../site/batch3.cjs` with Playwright and CHROME_BIN pointing to Chrome to regenerate the dashboard and six share graphics. The renderer verifies medians and binary hashes and exercises all six views at mobile and desktop widths.

### Verification and repeat runs

The dashboard's primary timings are the first complete two-host results for the final ELFs at ed3ca582. [Follow-up verification](https://github.com/kujolang/kujo/actions/runs/51792337314) repeats the measurements with unchanged tool sources and checks an additional 280 boundary cases per runner. See [local repeat](results/local-repeat.json), [hosted repeat](results/hosted-repeat.json), [local boundaries](results/local-stress.txt) and [hosted boundaries](results/hosted-stress.txt). Run `python3 ../../benchmarks/tiny-builds/batch3/tests/stress.py` from target/batch3. Inputs include binary bytes, sizes at read and SIMD boundaries, multiple directory batches, edits to distinct lines and larger argument batches.

For kernels where the original procfs test skips due to a nonzero /proc/cmdline size, the follow-up run uses /proc/version after checking the required zero size. The /proc/self/cmdline assertion stays unchanged. PROBE lines record the stock skips. A result after either adjustment is counted as an adjusted pass.

## Primary medians

Each pair lists Kujo / GNU. File sizes are hosted bytes and timings are milliseconds.

| Tool | Bytes | Short hosted | Larger hosted | Short VM | Larger VM |
|---|---:|---:|---:|---:|---:|
| cut | 8922 / 39432 | 0.253 / 0.619 | 5.001 / 7.957 | 0.795 / 2.325 | 14.170 / 20.572 |
| tr | 6912 / 47624 | 0.263 / 0.617 | 1.050 / 3.172 | 0.780 / 2.156 | 4.002 / 8.647 |
| tail | 5686 / 64032 | 0.257 / 0.637 | 0.309 / 0.626 | 0.648 / 2.089 | 0.932 / 2.272 |
| diff | 9994 / 137776 | 0.260 / 0.691 | 4.420 / 8.324 | 0.854 / 2.520 | 6.801 / 14.062 |
| find | 13161 / 204264 | 0.280 / 0.880 | 0.754 / 1.466 | 1.007 / 2.895 | 1.453 / 4.188 |
| du | 16665 / 100872 | 0.296 / 0.662 | 2.022 / 2.463 | 0.854 / 2.086 | 3.549 / 5.437 |
| xargs | 12485 / 63912 | 0.825 / 1.363 | 1.619 / 2.231 | 6.907 / 9.683 | 11.334 / 15.085 |
