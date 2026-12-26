# Kujo Tiny Builds · Batch 2

Seven Linux x86-64 benchmarks use the standalone kujo-tiny compiler. The compiler parses Kujo and writes ELF machine code directly. There is no C translation, external assembler, linker, libc or Kujo runtime in the executables. The compiler itself is built with Cargo. These benchmarks are built from source.

**Compatibility is partial.** These are experiments for the seven Unix tasks below. Keep your system utilities installed. Use an explicit path, a disposable directory and inputs you trust. Native executables run with your permissions. Output operands can truncate existing files.

## Reproduce

Start from a clean checkout of this branch on Linux x86-64. Use a non-root user, Rust, Python 3, gzip, binutils, GNU coreutils 9.4 and util-linux hexdump (Ubuntu bsdextrautils). The source checkout includes the compiler. No downloaded binary is required. For the full GNU run use a disposable Ubuntu guest with Valgrind, libc6-dbg and locales installed. Run the locale setup only there. It installs a dedicated sv_SE locale under /usr/lib/locale using the system Swedish definition with the checksum-pinned glibc 2.26 LC_NUMERIC category. GNU's grouping test needs an ASCII space instead of the modern multibyte separator.

```sh
cargo build --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml
cargo test --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml
suite=benchmarks/tiny-builds/batch2
"$suite/build.sh" echo yes head uniq base64 hexdump sort
bash "$suite/prepare-locale.sh"
cd target/batch2
suite=../../benchmarks/tiny-builds/batch2
python3 "$suite/verify.py" > comparisons.log
python3 "$suite/tests/bounds.py"
bash "$suite/tests/head-offset.sh"
python3 "$suite/tests/resources.py" > resources.json
bash "$suite/upstream.sh"
```

Build twice, once with an empty tool search path, and compare every byte. The test harness uses Python for Linux subprocess, signals, wait4 and timing measurements, as in the first batch. It does no code generation. The vectorized Base64 path uses SSSE3 on the experimental x86-64 target. Other byte scans assume AVX2. Use the original configured directory for both controls and candidates. The runner rejects relocated builds because GNU Perl tests can retain absolute paths. The upstream step needs network access, curl, xz, GNU build prerequisites, Perl and make. It downloads the SHA-256 pinned GNU source. Always use a fresh output directory on the first run. It swaps only disposable copies of the six commands inside its test build. Run it inside an isolated guest. Both reports must contain 35 outcomes, all 35 passing. Both expensive modes are enabled. The stock head-c script can skip when a program runs below its 1,000 KiB probe floor. Only for this skip, preserve the original log and rerun the same script after extending the test helper’s search down to 4 KiB. Restore init.cfg immediately afterward. The separate differential gate requires every non-identity comparison to match.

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
- [Hosted GNU scripts](results/hosted-suites.txt) and [local GNU scripts](results/local-suites.txt) record each of 35 scripts for each control and candidate run. These are the head, sort, uniq and relevant misc families, a subset of coreutils. See the [local](results/local-probe.txt) and [hosted](results/hosted-probe.txt) stock head-c outcomes. The retry changes no assertions. There is no upstream util-linux suite result.
- [Local bounds](results/local-bounds.txt) and [local larger workloads](results/local-resources.json) and [hosted larger workloads](results/hosted-resources.json) supplement the short trials. Local VM runs use Ubuntu 26.04 with two virtual CPUs and about 4 GB of RAM. Hosted runs use GitHub Actions Ubuntu 24.04. Clocks, VM scheduling and concurrent load were uncontrolled.
- [Source and CI](https://github.com/kujolang/kujo/actions/runs/51749515972) at bdd6eb47b8130db6ff3c381713dcb15272a16287. The artifact includes the GNU script logs. Developer tools and benchmark fixtures are excluded from executable byte counts. Reference sizes omit dynamic libraries. The local GNU controls were built with -O1 -g0 and are unstripped. Prefer the installed hosted comparison for distribution sizes.
- [File layout](results/elf.txt) counts uncompressed bytes. A temporary diagnostic after the size calculation in benchmarks/tiny-builds/compiler/src/native/x64.rs printed HEADER, code.bytes.len(), ir.data.len() and size. Each diagnostic build was compared byte for byte with the measured file. A single read/execute segment contains a 64-byte ELF header, a 56-byte program header, instructions and data with no intervening alignment padding. No interpreter, dynamic dependencies or companion files are needed.

## Scope and follow-up

All rows below belong to Kujo Tiny Builds on the source commit above. Hashes and checks are indexed by command in both reports. The dashboard and shareable charts are generated by [the website renderer](https://github.com/kujolang/tiny.kujolang.ai/blob/main/site/batch2.cjs). Targets are strict stretch goals for whole files. None was reached.

| ID | Program | Target | Mechanism and verified scope | Remaining work |
|---|---|---:|---|---|
| 02 | echo | 300 B | Argument joining, Unicode bytes, -n, -e, -E and POSIX option handling | Expand escape and error tests |
| 04 | yes | 300 B | Buffered repetitions, tee(2), bounded consumer and SIGPIPE | More output sinks and large writes |
| 05 | head | 1 KB | Incremental lines, bytes, negative counts, NULs and multiple files | Additional legacy syntax |
| 07 | base64 | 2 KB | Streaming encode, decode, wrapping, invalid data and round trips | Decide on GNU 9.7 padding semantics |
| 08 | hexdump | 2 KB | util-linux default words and -C, repeat suppression, -v, -s and -n | Custom formats and upstream coverage |
| 09 | sort | 4 KB | Byte ordering, stable merges, reverse, duplicate runs, selected numeric, field and version options | Expand locale and external-memory coverage |
| 10 | uniq | 2 KB | Adjacent records, counts, grouping, skip and width options | Multibyte collation and error coverage |

Sort keeps at most 64 MiB of input including added delimiters and 4,194,304 records. This bounds input, not total RAM. Index storage is additional. It supports multiple keys and field offsets, legacy keys, C-locale debug annotations, human-readable numbers, dictionary ordering, randomized keys and bounded file lists. Fixed-width byte keys of up to 32 bytes can use stable radix passes. Other inputs use a merge sort or a sorted-stream merge. Random order groups equal keys but does not promise the same permutation as GNU for a given seed. Numeric, version and locale comparisons cover a subset of GNU behavior. The worker count is one. The selected filters and randomized order are optional. Random order reads a seed from /dev/urandom or the selected source. -S is an initial allocation hint. Merge staging is in memory and -T does not provide disk spill. Case handling is byte oriented. Invalid flags, filesystem errors and non-C locales need further coverage across the tools.

The yes fast path stages a whole number of lines in a private pipe and repeatedly duplicates its pages into stdout with tee(2). Partial transfers finish with an ordinary write of the missing suffix. A small pipe, oversized record, unsupported syscall or non-pipe destination falls back to writes. Both timed binaries start with the same default pipes and readers. Kujo requests 1 MiB of kernel pipe capacity when stdout starts at 64 KiB. This can reduce wakeups and use more kernel memory. If the kernel refuses, it keeps the existing capacity. An independent [pipe check](comparison/pipe.py) uses Python 3.10+ and tests six line layouts, two capacities and /dev/full. Run it with the same GNU_BIN as verify.py.

Sort recognizes sv_SE numeric grouping for -n and -h with the single-byte space and decimal comma used by the test locale. This reads LC_ALL, LC_NUMERIC and LANG in order. It does not load system locale tables. Sort still uses one worker even when passed --parallel. Passing a threading regression script does not establish multithreaded performance or coverage of a parallel code path.

The experimental compiler shares repeated helpers for large programs and exposes two POSIX mode booleans. The build enables file reads. Only sort and uniq receive --allow-fs-write for native_redirect, which opens an output path and redirects stdout. Only sort is compiled with --allow-process-exec. If you supply --compress-program, it runs that executable with the inherited environment and PATH, once to compress a chunk and again with -d to restore it. Use only trusted filters. No shell is used. Linux memfd streams stage the process input and output. The filter can consume memory and run with your system permissions. Compressed chunks are bounded to 96 MiB in aggregate and restored before record indexing. No benchmark invokes a filter. These compile-time choices do not sandbox the executable.

The compiler exposes eight shared 128-bit scratch slots to experimental Kujo code. Vector operations mutate the destination slot. Load and store validate the entire 16-byte span. Initialize slots before use and treat them as shared across calls. The Base64 alphabet conversion, masks, shuffles, scalar remainder, wrapping and validation are in base64.kujo. Compiler tests include separate negative checks for invalid vector slots, out-of-range writes and unauthorized process use in benchmarks/tiny-builds/compiler/tests/native_elf.rs.

## Measurements

Each short case runs four warmup pairs and 30 measured pairs in alternating order. Median wall time includes Python launch, process startup and exit. The timed sink is /dev/null except for yes, where the reader consumes 1 MiB and closes. Output is checked before timing. The short sort fixture repeats four words. Longer trials on both hosts use ten measured pairs after two warmups and a 65,537-line permutation for sort. They include per-process CPU and peak RSS from wait4. Caches were warm. There is no cold-start claim.


### Recheck the previous experimental build

[Paired samples](results/paired.json) compare the previous yes, current yes and GNU on the same VM. Each command writes to a pipe until the reader consumes 16 MiB and closes. Each of six possible orders runs once for warmup and three times for measurement. The script checks all executable hashes and output digests before timing. These results are separate from the two-program comparison.

From target/batch2, rebuild the previous source with the current compiler. The previous binary must match the recorded SHA-256 from a9937562.

```sh
mkdir -p baseline
git show a9937562:benchmarks/tiny-builds/batch2/results/local.json >baseline/local.json
git show a9937562:benchmarks/tiny-builds/batch2/yes.kujo >baseline/yes.kujo
../debug/kujo-tiny native --allow-fs-read baseline/yes.kujo -o baseline/yes
python3 ../../benchmarks/tiny-builds/batch2/comparison/paired.py >paired.json
```

## Recorded results

[Live dashboard and charts](https://tiny.kujolang.ai/batch-2/) · [Hosted workflow](https://github.com/kujolang/kujo/actions/runs/51749515972)

Both runners passed 1,631 output, diagnostic and status comparisons plus 28 separate branded identity checks. Each GNU control passed all 35 selected scripts unchanged. Each Kujo run passed 34 stock scripts and the remaining head-c script with the extended memory probe described above. This includes all six previously outstanding scripts. Only the stock probe skipped. Both Valgrind suites completed, including all 100 iterations of sort-stale-thread-mem.

All seven executable hashes matched between runners. Each was smaller and recorded lower medians for both workloads on each host. The larger hosted sort lead was only 0.36%, too close to claim a repeatable advantage. For 16 MiB of yes output, elapsed time fell 62.1% locally and 60.1% on the hosted runner versus GNU. The independent three-way local comparison measured 51.721 ms for the previous Kujo yes, 10.608 ms for the new version and 36.027 ms for GNU. Pipe scheduling and kernel buffer limits can change these results.

Recompute the table with `python3 tests/summary.py` from this directory.

Pair order is Kujo / reference. Times are median milliseconds. Large uses the supplementary inputs, including the same one-line launch for echo. A smaller value wins that workload.

| Tool | Bytes hosted | Short hosted | Short VM | Large hosted | Large VM |
|---|---:|---:|---:|---:|---:|
| echo | 3079 / 35208 | 0.203 / 0.488 | 1.240 / 3.360 | 0.176 / 0.473 | 1.446 / 3.449 |
| yes | 2287 / 35208 | 0.322 / 0.673 | 1.895 / 6.085 | 1.383 / 3.468 | 13.620 / 35.905 |
| head | 9013 / 43528 | 0.242 / 0.504 | 1.325 / 3.455 | 1.544 / 5.183 | 11.401 / 24.695 |
| uniq | 11322 / 39432 | 0.465 / 0.722 | 3.244 / 4.974 | 3.644 / 4.105 | 18.025 / 20.955 |
| base64 | 6845 / 39432 | 0.301 / 0.602 | 1.910 / 4.639 | 6.835 / 12.760 | 39.227 / 53.838 |
| hexdump | 6025 / 47504 | 2.128 / 8.245 | 9.792 / 51.024 | 29.041 / 119.660 | 114.242 / 737.795 |
| sort | 54019 / 105272 | 0.550 / 1.289 | 3.556 / 6.875 | 9.410 / 9.444 | 48.888 / 61.507 |
