# Kujo Tiny Builds · Batch 3

Seven Linux x86-64 benchmarks originally developed on `bench/tiny-builds-batch-3`, branched from Batch 2 at 6435cc70. [Dashboard and social charts](https://tiny.kujolang.ai/batch-3/) · [Earlier hosted verification](https://github.com/kujolang/kujo/actions/runs/51796443579).

The compiler lowers Kujo directly to ELF. Each candidate is a standalone file without libc, a Kujo runtime, interpreter or dynamic dependencies. The compiler itself uses Rust. The benchmarks run external GNU programs only as separate controls. The `xargs` benchmarks run the specified child program on each side. The `find` benchmarks only inspect files. Its size is excluded from both file sizes, and execution time includes the child.

**Partial compatibility.** Keep system utilities installed. Use explicit paths in a disposable directory with trusted inputs. This branch changes neither the installer nor the stable language.

| Program | Implemented examples | Scope limits |
|---|---|---|
| cut | `-d: -f2`, byte ranges, lists, complement, NUL records | Single-byte delimiters, byte-based character selection, partial diagnostics |
| tr | ranges, common ASCII classes, delete, squeeze, truncate | Byte sets, limited escapes and class syntax. SIMD translations use a checked contiguous offset |
| tail | signed line and byte counts, multiple files, NULs, `-f`, `-F`, `--pid` | Linux inotify plus polling. Multiple files are reopened by name even in descriptor mode. Pipes and long suffixes can buffer the input |
| diff | normal, unified, context and conditional hunks, binary detection, `-qsi` | Partial formats, no header timestamps or directory recursion. `-I` is a literal substring filter. Changed middle limited to 67,108,864 LCS cells. Tie choices can differ |
| find | depth, grouping, type and metadata predicates, `-printf`, `-files0-from`, `-exec` | Limited globs and formats. No `-delete`, `-execdir` or general regular expressions. `-exec … +` currently launches one child per match |
| du | allocated and apparent size, totals, depth, inode counts, link following, thresholds, NUL file lists | No `--time` or environment-based unit selection. 65,536 hard links in the deduplication table |
| xargs | quoting, NUL and delimiter parsing, count limits, replacement, bounded parallel execution | Collects stdin before dispatch. Up to 128 workers and 128 KiB packed argv. Some quoting, exec errors and exit mappings differ |

Both walkers store directory batches for the active path, capped at roughly 16 MiB with a 4,095-byte pathname limit. They use Linux dirent and stat layouts. The native compiler checks file access for metadata, directory opens and seeks. The native builds of `find` and `xargs` explicitly grant process execution. Each searches PATH, passes an argument vector without an implicit shell, redirects child input from /dev/null and waits for children. Neither tool is a sandbox. Avoid writable directories on PATH and untrusted expressions. Invoked programs have the user's privileges. Never feed untrusted data into commands that interpret arguments as code or options.

## Hardening at a6ffb0ed

See the [audit and measurements](../../../docs/audits/tiny-builds-hardening.md), [raw results](results/hardening/) and [hosted run](https://github.com/kujolang/kujo/actions/runs/51801429911). The walkers now reuse storage across roots. Invalid predicates are checked before traversal, file lists respect type filters, and empty xargs calls with suppressed dispatch skip command lookup. The large-subopt pipeline below missed a failed diff in the earlier build. The new test checks exit status and applies both directions of the patch under a 64 MiB address-space limit. The historical tables below describe the previous binaries.

## Reproduce

Use a fresh non-root Linux x86-64 guest with AVX2, Rust, Python 3, GNU coreutils, diffutils, findutils, binutils and the usual GNU build tools including make, a C compiler, Perl, DejaGNU, Expect, strace, patch, curl and xz. The C toolchain builds upstream test prerequisites only. Python controls Linux subprocesses, compares raw bytes, checks signals and times launches independently of the Kujo runtime.

```sh
cargo build --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml
cargo test --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml
benchmarks/tiny-builds/batch3/build.sh
cd target/batch3
bash ../../benchmarks/tiny-builds/batch3/full.sh | tee full.log
python3 ../../benchmarks/tiny-builds/batch3/tests/hardening.py
bash ../../benchmarks/tiny-builds/batch3/upstream.sh
python3 ../../benchmarks/tiny-builds/batch3/tests/stress.py
python3 ../../benchmarks/tiny-builds/batch3/verify.py
cp report.json primary.json
python3 ../../benchmarks/tiny-builds/batch3/verify.py
mv report.json repeat.json
mv primary.json report.json
```

On systems with uutils defaults, set GNU_BIN to an absolute directory with GNU commands under their usual names. The local VM used symlinks to the GNU binaries. The hosted workflow uses Ubuntu 24.04 packages. The local guest runs Ubuntu 26.04. Versions and CPU models are recorded in each report.

## GNU command suites

[Hosted baseline](results/baseline-gnu.txt) from [83b27ea3](https://github.com/kujolang/kujo/actions/runs/51794086984) · [Hosted retest](results/hosted-gnu.txt) · [VM retest](results/local-gnu.txt)

Run in a fresh throwaway directory with only the seven executables. The script builds controls from pinned archives and runs each GNU harness twice, substituting only the command under test. It checks the installed executable checksum before and after each pass. Use a disposable, unprivileged guest with no sensitive data. The GNU scripts create and remove test directories and execute child commands.

The scope is all 67 scripts under the four coreutils command directories, the 23 diffutils Automake entries other than standalone cmp and diff3, all 16 findutils command scripts and both findutils DejaGNU suites. It excludes unrelated utilities and package-wide checks. Expensive tests are enabled. The Automake harness bounds shell tests at 120 seconds and Perl tests at 300 seconds. Each DejaGNU invocation is limited to 900 seconds. Some tests require specific filesystem features, root, a debugger, or other unavailable prerequisites. A skip is never a pass.

A successful inventory job records results even when compatibility fails. Inspect the GNU lines in full.log and the per-tool ledger in the CI artifact. The text files preserve each status, normalizing build paths and child PIDs. DejaGNU can emit multiple failure and error records from one invocation or abort a case during setup. Compare reports per tool and runner. Do not divide DejaGNU diagnostic counts by the number of GNU control tests. In particular, the missing find deletion action can leave a DejaGNU fixture in place and affect the next setup. The smaller eleven-script sample below is separate and never overwrites the stock results.

## Earlier published evidence

- [Local results](results/local.json) and [hosted results](results/hosted.json) pair Kujo first with GNU second. Each file includes SHA-256 hashes, executable sizes, raw branded help/version differences, comparison counts and individual timings. The harness checks exit status, stdout and stderr in C and C.utf8, checks each timed workload separately and confirms tail follows an append. Branded banners are tested separately.
- [Local scripts](results/local-suites.txt) and [hosted scripts](results/hosted-suites.txt) list the selected scripts from checksum-pinned coreutils 9.4, diffutils 3.10 and findutils 4.9.0 archives. These are regression samples, not full upstream suites. Zero means pass and 77 means skipped. The cut memory probe can skip a small ELF below its 1,000 KiB search floor. The runner records the original skip and extends only the search range for that retry. The procfs diff script requires /proc/cmdline to report zero size.
- Each tool is compiled twice, including once without tools on PATH. The harness rejects dynamic or writable-executable files. Both runners must produce matching Kujo hashes.
- Timings use three warmup pairs and 15 alternating measured pairs. Both tools receive the same input and write to /dev/null after a separate output check. Times include process startup. They describe these workloads and machines only. The diff measurements compare equal files. The larger find and du measurements use 1,024 empty files. Timings close to parity can change with load or scheduler noise.

In the [website repository](https://github.com/kujolang/tiny.kujolang.ai/tree/main/site), run `node batch3.cjs` from the site directory with Playwright and CHROME_BIN pointing to Chrome to regenerate the dashboard and six share graphics. The renderer verifies medians and binary hashes and exercises all six views at mobile and desktop widths.

### Verification and repeat runs

The dashboard uses the first post-suite measurement on each runner at 446a6733 and reports a second run separately. Both use the same compiled bytes. The hosted [workflow](https://github.com/kujolang/kujo/actions/runs/51796443579) also checks 280 boundary cases. See [local repeat](results/local-repeat.json), [hosted repeat](results/hosted-repeat.json), [local boundaries](results/local-stress.txt) and [hosted boundaries](results/hosted-stress.txt). Run `python3 ../../benchmarks/tiny-builds/batch3/tests/stress.py` from target/batch3. Inputs include binary bytes, sizes at read and SIMD boundaries, multiple directory batches, edits to distinct lines and larger argument batches.

For kernels where the original procfs test skips due to a nonzero /proc/cmdline size, the follow-up run uses /proc/version after checking the required zero size. The /proc/self/cmdline assertion stays unchanged. PROBE lines record the stock skips. A result after either adjustment is counted as an adjusted pass.


### Full-suite retest at 446a6733

| Run | PASS | FAIL | SKIP | ERROR | TIMEOUT | XPASS | XFAIL |
|---|---:|---:|---:|---:|---:|---:|---:|
| Hosted Kujo before | 22 | 64 | 13 | 4 | 2 | 1 | 0 |
| Hosted Kujo after | 83 | 9 | 13 | 0 | 0 | 1 | 0 |
| Hosted GNU | 94 | 0 | 11 | 0 | 0 | 0 | 1 |
| Local Kujo after | 81 | 10 | 14 | 0 | 0 | 1 | 0 |
| Local GNU | 93 | 0 | 12 | 0 | 0 | 0 | 1 |

The eight diff failures include directory comparisons, quoting, color, timezone, function matching, link handling and the help-version script's use of diff from other utilities. On the VM the large-subopt XPASS is misleading. A standalone run of diff -u on the two large-subopt fixtures returned 2 when the LCS matrix exceeded 8,388,608 cells. The pipeline only checks for a particular suboptimal patch. Both runners failed du's long-from-unreadable test. The VM also failed bigtime.

On each runner, the separate xargs DejaGNU suite passed all 96 cases. The find DejaGNU ledger records 413 PASS, 155 FAIL, 16 ERROR and 2 UNRESOLVED messages against 487 PASS controls. Outstanding areas include file deletion, execution relative to the current directory, file output actions, regular expressions, metadata and formatting. Do not promote these binaries as GNU replacements.

Local skip causes include privilege requirements, unavailable GDB, Valgrind and Python inotify support, sparse directory allocation, inode and procfs properties, temporary disk capacity and two memory-limit probes. Full results retain these skips.

## Earlier published primary medians

Each pair lists Kujo / GNU. File sizes are hosted bytes and timings are milliseconds.

| Tool | Bytes | Short hosted | Larger hosted | Short VM | Larger VM |
|---|---:|---:|---:|---:|---:|
| cut | 10638 / 39432 | 0.251 / 0.613 | 5.141 / 7.879 | 0.704 / 1.927 | 11.842 / 18.269 |
| tr | 9476 / 47624 | 0.257 / 0.608 | 1.043 / 3.142 | 0.611 / 1.794 | 3.463 / 6.562 |
| tail | 18407 / 64032 | 0.252 / 0.616 | 0.300 / 0.652 | 0.573 / 1.741 | 0.725 / 1.723 |
| diff | 25703 / 137776 | 0.257 / 0.703 | 4.362 / 8.161 | 0.572 / 1.821 | 6.121 / 11.589 |
| find | 41569 / 204264 | 0.290 / 0.866 | 0.755 / 1.472 | 0.683 / 2.414 | 1.270 / 3.435 |
| du | 39487 / 100872 | 0.301 / 0.680 | 2.012 / 2.445 | 0.772 / 2.073 | 2.644 / 3.960 |
| xargs | 15326 / 63912 | 0.809 / 1.322 | 1.608 / 2.220 | 5.085 / 6.675 | 7.187 / 9.788 |
