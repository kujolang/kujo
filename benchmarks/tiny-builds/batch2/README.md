# Kujo Tiny Builds · Batch 2

Seven experimental programs for Linux x86-64. They use the experimental compiler on this branch. The compiler parses Kujo and writes ELF machine code directly. There is no C translation, external assembler, linker, libc or Kujo runtime in the executables. The compiler itself is built with Cargo. This branch has no release or installer.

**Compatibility is partial.** These are experiments for the seven Unix tasks below. Keep your system utilities installed. Use an explicit path, a disposable directory and inputs you trust. Native executables run with your permissions. Output operands can truncate existing files.

## Reproduce

Start from a clean checkout of this branch on Linux x86-64. Use a non-root user, Rust, Python 3, binutils, GNU coreutils 9.4 and util-linux hexdump (Ubuntu bsdextrautils). The source checkout includes the compiler. No downloaded binary is required.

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

Build twice, once with an empty tool search path, and compare every byte. The test harness uses Python for Linux subprocess, signals, wait4 and timing measurements, as in the first batch. It does no code generation. The upstream step needs network access, curl, xz, GNU build prerequisites, Perl and make. It downloads the SHA-256 pinned GNU source. Always use a fresh output directory on the first run. It swaps only disposable copies of the six commands inside its test build. Run it inside an isolated guest. It reports script outcomes, including failures, independently of the required differential gate. A successful workflow means the experiment ran, not that every upstream script passed.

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
- [Source and CI](https://github.com/kujolang/kujo/actions/runs/51739313576) at e9e357ca991694bc7fba8a40abb06b18ada11008. The artifact includes the GNU script logs. Developer tools and benchmark fixtures are excluded from executable byte counts. Reference sizes omit dynamic libraries. The local GNU controls were built with -O1 -g0 and are unstripped. Prefer the installed hosted comparison for distribution sizes.
- [File layout](results/elf.txt) counts uncompressed bytes. A temporary diagnostic after the size calculation in src/runtime_cli/native/x64.rs printed HEADER, code.bytes.len(), ir.data.len() and size. Each diagnostic build was compared byte for byte with the measured file. A single read/execute segment contains a 64-byte ELF header, a 56-byte program header, instructions and data with no intervening alignment padding. No interpreter, dynamic dependencies or companion files are needed.

## Scope and follow-up

All rows below belong to Kujo Tiny Builds on the source commit above. Hashes and checks are indexed by command in both reports. Charts are local drafts in ../site/public/share/batch2-{size,time}.png. No public deployment. Targets are strict stretch goals for whole files. None was reached.

| ID | Program | Target | Mechanism and verified scope | Remaining work |
|---|---|---:|---|---|
| 02 | echo | 300 B | Argument joining, Unicode bytes, -n, -e, -E and POSIX option handling | Expand escape and error tests |
| 04 | yes | 300 B | Buffered repetitions, bounded consumer and SIGPIPE | More output sinks and large writes |
| 05 | head | 1 KB | Incremental lines, bytes, negative counts, NULs and multiple files | Low-memory behavior and legacy syntax |
| 07 | base64 | 2 KB | Streaming encode, decode, wrapping, invalid data and round trips | Decide on GNU 9.7 padding semantics |
| 08 | hexdump | 2 KB | util-linux default words and -C, repeat suppression, -v, -s and -n | Custom formats and upstream coverage |
| 09 | sort | 4 KB | Byte ordering, stable merges, reverse, duplicate runs, selected numeric, field and version options | Fix outstanding GNU scripts before any drop-in claim |
| 10 | uniq | 2 KB | Adjacent records, counts, grouping, skip and width options | Multibyte collation and error coverage |

Sort keeps at most 64 MiB of input including added delimiters and 4,194,304 records. This bounds input, not total RAM. Index storage is additional. It supports a single key and bounded file lists. Numeric and version comparisons cover a subset of GNU behavior. GNU debug, randomized order, compression, parallelism and external runs remain incomplete. Case handling is byte oriented. Invalid flags, filesystem errors and non-C locales need further coverage across the tools.

The experimental compiler shares repeated helpers for large programs and exposes two POSIX mode booleans. The build enables file reads. Only sort and uniq receive --allow-fs-write for native_redirect, which opens an output path and redirects stdout. This compile-time choice is not a process sandbox.

## Measurements

Each short case runs four warmup pairs and 30 measured pairs in alternating order. Median wall time includes Python launch, process startup and exit. The timed sink is /dev/null except for yes, where the reader consumes 1 MiB and closes. Output is checked before timing. The short sort fixture repeats four words. Longer trials on both hosts use ten measured pairs after two warmups and a 65,537-line permutation for sort. They include per-process CPU and peak RSS from wait4. Caches were warm. There is no cold-start claim.

Both runners passed 1,414 exact checks, with another 28 branded identity probes per runner. Each ran 35 upstream scripts. GNU controls passed 28 and skipped seven. Kujo passed 18, skipped eight and failed nine, all in sort. Locally five expensive scripts were disabled, a Swedish locale and Valgrind were missing, and the candidate head triggered the test harness memory-probe skip. An [independent offset and memory test](results/local-offsets.txt) covered shared file positions, /proc and /sys reads and a 16 MiB virtual limit without changing that skip.

The hosted process medians are lower for six of seven short fixtures. The longer trials show a different result. At 16 MiB, Base64 encoding takes about 9.2 times the GNU time. With 65,537 distinct records, sort takes about 7.8 times the GNU time. The longer hosted uniq medians differ by under 1%. Treat that result as inconclusive. On the VM all seven short medians were lower. Only echo, head and hexdump retained lower VM medians in the supplementary run. All seven hosted files are smaller, with narrower functionality.

### Draft caption

We wrote seven Unix utilities in Kujo and compiled them directly to Linux x86-64. The executables range from 1,930 to 21,065 bytes, including headers. No libc or runtime to ship. These are experiments. Nine GNU sort scripts still fail, and larger inputs change the speed results.

Recompute the table below from this directory with `python3 tests/summary.py`. To rebuild the dashboard and drafts, run `node ../site/batch2.cjs` with Playwright and Chromium installed. CHROME_BIN can select a local browser.

Pair order is Kujo / reference. Times are median milliseconds. Large uses the supplementary inputs, including the same one-line launch for echo. A smaller value wins that workload.

| Tool | Bytes hosted | Short hosted | Short VM | Large hosted | Large VM |
|---|---:|---:|---:|---:|---:|
| echo | 3079 / 35208 | 0.113 / 0.330 | 0.845 / 2.292 | 0.104 / 0.326 | 0.664 / 1.971 |
| yes | 1930 / 35208 | 0.567 / 0.711 | 4.249 / 4.524 | 5.316 / 5.694 | 31.950 / 30.900 |
| head | 8914 / 43528 | 0.152 / 0.362 | 0.969 / 2.295 | 0.967 / 2.326 | 7.564 / 17.280 |
| uniq | 10241 / 39432 | 0.382 / 0.554 | 1.969 / 3.130 | 3.411 / 3.396 | 15.935 / 15.219 |
| base64 | 6283 / 39432 | 0.543 / 0.419 | 2.437 / 2.657 | 99.575 / 10.774 | 322.116 / 32.285 |
| hexdump | 6025 / 47504 | 1.426 / 7.494 | 6.523 / 35.049 | 20.400 / 112.170 | 68.400 / 449.302 |
| sort | 21065 / 105272 | 0.393 / 1.017 | 2.634 / 6.388 | 67.870 / 8.648 | 356.643 / 50.847 |
