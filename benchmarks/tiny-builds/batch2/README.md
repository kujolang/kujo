# Kujo Tiny Builds · Batch 2

Seven experimental programs for Linux x86-64. They use the experimental compiler on this branch. The compiler parses Kujo and writes ELF machine code directly. There is no C translation, external assembler, linker, libc or Kujo runtime in the executables. The compiler itself is built with Cargo. This branch has no release or installer.

**Compatibility is partial.** These are experiments for the seven Unix tasks below. Keep your system utilities installed. Use an explicit path, a disposable directory and inputs you trust. Native executables run with your permissions. Output operands can truncate existing files.

## Reproduce

Start from a clean checkout of this branch on Linux x86-64. Use a non-root user, Rust, Python 3, gzip, binutils, GNU coreutils 9.4 and util-linux hexdump (Ubuntu bsdextrautils). The source checkout includes the compiler. No downloaded binary is required.

```sh
cargo build --locked --no-default-features --features runtime-network --bin kujo
cargo test --locked --no-default-features --features runtime-network --test native_elf
suite=benchmarks/tiny-builds/batch2
"$suite/build.sh" echo yes head uniq base64 hexdump sort
cd target/batch2
suite=../../benchmarks/tiny-builds/batch2
python3 "$suite/verify.py" > comparisons.log
python3 "$suite/tests/bounds.py"
bash "$suite/tests/head-offset.sh"
python3 "$suite/tests/resources.py" > resources.json
bash "$suite/upstream.sh"
```

Build twice, once with an empty tool search path, and compare every byte. The test harness uses Python for Linux subprocess, signals, wait4 and timing measurements, as in the first batch. It does no code generation. The vectorized Base64 path uses SSSE3 on the experimental x86-64 target. Other byte scans assume AVX2. The upstream step needs network access, curl, xz, GNU build prerequisites, Perl and make. It downloads the SHA-256 pinned GNU source. Always use a fresh output directory on the first run. It swaps only disposable copies of the six commands inside its test build. Run it inside an isolated guest. Both reports must contain 35 outcomes, at least 27 passes each and no failures, errors or timeouts. Inspect the skips before drawing conclusions. The separate differential gate requires every non-identity comparison to match.

For a GNU installation outside /usr/bin, set GNU_BIN to the absolute directory of the six external commands. The local measurement used the 9.4 control binaries built by upstream.sh, copied to a private reference directory before running verify.py. The harness checks the reference version strings and avoids shell builtins. GNU 9.7 accepts some unpadded Base64 inputs rejected by 9.4 and these candidates, including Zg. Do not mix these results across versions.

## Try the tools

From target/batch2, the following pipeline prints two counts, 1 for apple and 2 for pear.

```sh
printf 'pear\napple\npear\n' | ./sort | ./uniq -c
./yes hello | ./head -n 2
./echo -n abc | ./base64 -w0 | ./base64 -d | ./hexdump -C
```

The second example prints hello twice. The final line shows 61 62 63 and abc. Base64 returns 1 on invalid input, and can emit a valid prefix before an error. Sort check mode returns 1 on disorder and 2 on input errors. A closed pipe normally terminates yes with SIGPIPE. See verify.py for the positive and negative inputs and tests/bounds.py for pipe and storage checks.

## Evidence

- [Hosted](results/hosted.json) and [local](results/local.json) include CPU, kernel, hashes, raw identity banners, exact counts, measurements and arguments. Arrays pair Kujo first with the reference second. Compare complete stdout, stderr and status under C and C.utf8. Verify branded help and version separately. Matching these fixtures does not imply locale parity.
- [Hosted GNU scripts](results/hosted-suites.txt) and [local GNU scripts](results/local-suites.txt) record each of 35 scripts for each control and candidate run. These are the head, sort, uniq and relevant misc families, a subset of coreutils. Skips remain unverified. The extra head-c skip involves the low-memory test. There is no upstream util-linux suite result.
- [Local bounds](results/local-bounds.txt) and [local larger workloads](results/local-resources.json) and [hosted larger workloads](results/hosted-resources.json) supplement the short trials. Local VM runs use Ubuntu 26.04 with two virtual CPUs and about 4 GB of RAM. Hosted runs use GitHub Actions Ubuntu 24.04. Clocks, VM scheduling and concurrent load were uncontrolled.
- [Source and CI](https://github.com/kujolang/kujo/actions/runs/51745018745) at cacab594406d2e788f5e8a62abb424b4790260ff. The artifact includes the GNU script logs. Developer tools and benchmark fixtures are excluded from executable byte counts. Reference sizes omit dynamic libraries. The local GNU controls were built with -O1 -g0 and are unstripped. Prefer the installed hosted comparison for distribution sizes.
- [File layout](results/elf.txt) counts uncompressed bytes. A temporary diagnostic after the size calculation in src/runtime_cli/native/x64.rs printed HEADER, code.bytes.len(), ir.data.len() and size. Each diagnostic build was compared byte for byte with the measured file. A single read/execute segment contains a 64-byte ELF header, a 56-byte program header, instructions and data with no intervening alignment padding. No interpreter, dynamic dependencies or companion files are needed.

## Scope and follow-up

All rows below belong to Kujo Tiny Builds on the source commit above. Hashes and checks are indexed by command in both reports. Charts are local drafts in ../site/public/share/batch2-{size,time,large}.png. No public deployment. Targets are strict stretch goals for whole files. None was reached.

| ID | Program | Target | Mechanism and verified scope | Remaining work |
|---|---|---:|---|---|
| 02 | echo | 300 B | Argument joining, Unicode bytes, -n, -e, -E and POSIX option handling | Expand escape and error tests |
| 04 | yes | 300 B | Buffered repetitions, bounded consumer and SIGPIPE | More output sinks and large writes |
| 05 | head | 1 KB | Incremental lines, bytes, negative counts, NULs and multiple files | Low-memory behavior and legacy syntax |
| 07 | base64 | 2 KB | Streaming encode, decode, wrapping, invalid data and round trips | Decide on GNU 9.7 padding semantics |
| 08 | hexdump | 2 KB | util-linux default words and -C, repeat suppression, -v, -s and -n | Custom formats and upstream coverage |
| 09 | sort | 4 KB | Byte ordering, stable merges, reverse, duplicate runs, selected numeric, field and version options | Expand locale and external-memory coverage |
| 10 | uniq | 2 KB | Adjacent records, counts, grouping, skip and width options | Multibyte collation and error coverage |

Sort keeps at most 64 MiB of input including added delimiters and 4,194,304 records. This bounds input, not total RAM. Index storage is additional. It supports multiple keys and field offsets, legacy keys, C-locale debug annotations, human-readable numbers, dictionary ordering, randomized keys and bounded file lists. Fixed-width byte keys of up to 32 bytes can use stable radix passes. Other inputs use a merge sort or a sorted-stream merge. Random order groups equal keys but does not promise the same permutation as GNU for a given seed. Numeric, version and locale comparisons cover a subset of GNU behavior. The worker count is one. The selected filters and randomized order are optional. Random order reads a seed from /dev/urandom or the selected source. -S is an initial allocation hint. Merge staging is in memory and -T does not provide disk spill. Case handling is byte oriented. Invalid flags, filesystem errors and non-C locales need further coverage across the tools.

The experimental compiler shares repeated helpers for large programs and exposes two POSIX mode booleans. The build enables file reads. Only sort and uniq receive --allow-fs-write for native_redirect, which opens an output path and redirects stdout. Only sort is compiled with --allow-process-exec. If you supply --compress-program, it runs that executable with the inherited environment and PATH, once to compress a chunk and again with -d to restore it. Use only trusted filters. No shell is used. Linux memfd streams stage the process input and output. The filter can consume memory and run with your system permissions. Compressed chunks are bounded to 96 MiB in aggregate and restored before record indexing. No benchmark invokes a filter. These compile-time choices do not sandbox the executable.

The compiler exposes eight shared 128-bit scratch slots to experimental Kujo code. Vector operations mutate the destination slot. Load and store validate the entire 16-byte span. Initialize slots before use and treat them as shared across calls. The Base64 alphabet conversion, masks, shuffles, scalar remainder, wrapping and validation are in base64.kujo. Compiler tests include separate negative checks for invalid vector slots, out-of-range writes and unauthorized process use in tests/native_elf.rs.

## Measurements

Each short case runs four warmup pairs and 30 measured pairs in alternating order. Median wall time includes Python launch, process startup and exit. The timed sink is /dev/null except for yes, where the reader consumes 1 MiB and closes. Output is checked before timing. The short sort fixture repeats four words. Longer trials on both hosts use ten measured pairs after two warmups and a 65,537-line permutation for sort. They include per-process CPU and peak RSS from wait4. Caches were warm. There is no cold-start claim.


### Recheck the previous experimental build

[Paired samples](results/paired.json) use the original three large file inputs. The comparison checks the previous ELF hashes, current ELF hashes, GNU controls and workload digests before timing. Each of six possible orders runs once for warmup and three times for measurement. The speedup is the previous Kujo median divided by the new Kujo median on one VM. These observations are distinct from the two-program timings.

To run from target/batch2 with a clean checkout, use the same GNU_BIN directory used in verify.py. Supply the 0f0644d6 binaries in baseline/. Use the historical compiler for the historical builds. The following commands run from target/batch2, in a checkout with Git history. They keep its compiler and output separate from the current candidates.

```sh
mkdir -p baseline
old="$PWD/baseline/checkout"
git worktree add --detach "$old" 0f0644d6
(cd "$old" && cargo build --locked --no-default-features --features runtime-network --bin kujo)
git show 0f0644d6:benchmarks/tiny-builds/batch2/results/local.json >baseline/local.json
for tool in base64 sort uniq; do
  git show "0f0644d6:benchmarks/tiny-builds/batch2/$tool.kujo" >"baseline/$tool.kujo"
  "$old/target/debug/kujo" native --allow-fs-read --allow-fs-write "baseline/$tool.kujo" -o "baseline/$tool"
done
git worktree remove "$old"
python3 ../../benchmarks/tiny-builds/batch2/comparison/paired.py > paired.json
```

### Interpreting the change

The [earlier experiment](https://github.com/kujolang/kujo/tree/0f0644d6/benchmarks/tiny-builds/batch2) reported nine GNU sort script failures. The same nine scripts now pass. Each runner still skips eight scripts, including head-c. Five expensive sort tests were disabled, one required another locale and one required Valgrind. The [separate head probe](results/local-offsets.txt) checked shared offsets, the 16 MiB virtual memory limit and readable kernel files. It leaves the upstream skip intact.

The measured VM ran under variable host load. Use the three-way experiment for before-and-after comparisons. Avoid comparing raw VM milliseconds across dates. The table below uses separate runs with only the current executable and reference.

| Larger workload | Previous Kujo | Current Kujo | Previous time / current time |
|---|---:|---:|---:|
| Base64, 16 MiB | 807.407 ms | 56.493 ms | 14.29× |
| Sort, 65,537 distinct records | 704.911 ms | 85.881 ms | 8.21× |
| Uniq, 196,608 records | 27.070 ms | 19.227 ms | 1.41× |

These speedups are specific to the measured inputs. Only records with the same width and byte comparison rules enter the radix path. A pass can combine three columns if each column has a consistent high nibble. Mixed-width text and locale-sensitive comparisons do not inherit the distinct-record measurement.

The additional functionality increased sort from 21,065 to 52,738 bytes. Base64 grew from 6,283 to 6,845 bytes and uniq from 10,241 to 11,322. The other four sizes are unchanged. The original stretch goals remain open.

### Current comparison

The hosted and local Linux runs each passed 1,627 stdout, stderr and exit comparisons plus 28 separate branded identity probes. On each runner the 35 GNU scripts yielded 27 passes and eight skips for Kujo, 28 passes and seven skips for the GNU controls, and no failures, errors or timeouts. This is a selected family suite. It does not certify drop-in compatibility.

The hosted medians favored Kujo on seven short and seven supplementary inputs. On the VM the corresponding counts were seven and six. At 16 MiB, yes took 89.354 ms locally versus GNU's 68.653 ms. The hosted comparison favored Kujo at 5.154 versus 5.842 ms. Pipe scheduling, host contention and the consumer affect this result. The small VM lead on distinct sort records is not a guarantee of higher throughput.

Recompute the table with `python3 tests/summary.py` from this directory. Rebuild the dashboard with `node ../site/batch2.cjs` using Playwright and Chromium. CHROME_BIN selects a local browser.

Pair order is Kujo / reference. Times are median milliseconds. Large uses the supplementary inputs, including the same one-line launch for echo. A smaller value wins that workload.

| Tool | Bytes hosted | Short hosted | Short VM | Large hosted | Large VM |
|---|---:|---:|---:|---:|---:|
| echo | 3079 / 35208 | 0.112 / 0.336 | 2.225 / 4.115 | 0.090 / 0.316 | 1.410 / 4.603 |
| yes | 1930 / 35208 | 0.515 / 0.721 | 8.605 / 10.387 | 5.154 / 5.842 | 89.354 / 68.653 |
| head | 8914 / 43528 | 0.144 / 0.345 | 2.717 / 5.447 | 0.922 / 2.129 | 13.428 / 33.847 |
| uniq | 11322 / 39432 | 0.293 / 0.533 | 3.669 / 7.269 | 2.398 / 3.103 | 19.720 / 25.465 |
| base64 | 6845 / 39432 | 0.175 / 0.408 | 2.569 / 6.166 | 5.529 / 9.482 | 47.359 / 59.119 |
| hexdump | 6025 / 47504 | 1.350 / 6.733 | 12.385 / 74.858 | 19.268 / 99.691 | 150.850 / 1008.999 |
| sort | 52738 / 105272 | 0.352 / 0.935 | 3.726 / 8.575 | 5.882 / 7.319 | 77.948 / 81.869 |

### Draft caption

Seven Unix tools compiled straight from Kujo to Linux x86-64. All seven executables were smaller than the installed references and had lower median times in both hosted workloads. On our VM, GNU yes won the 16 MiB pipe test. Experimental builds, with raw results and test gaps in the report.

### Optional expensive checks

From target/batch2 after upstream.sh, run `bash ../../benchmarks/tiny-builds/batch2/comparison/extra.sh` in the disposable Linux guest. It copies the test build, enables GNU's expensive modes and runs two additional checks under a 180-second timeout per script. [Both passed locally](results/local-extra.txt) with the GNU control and with Kujo. One compares 500,000 random 100-byte records against Perl's sort. The other tests CPU use with a slow pipe consumer. Counting these separately gives local coverage of 29 of the 35 scripts. The hosted default remains at 27. Six scripts remain unverified locally, including the original head memory probe, additional compression and threading tests, locale and Valgrind coverage.
