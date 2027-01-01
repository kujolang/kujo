# Runtime utility compatibility

Baseline 08e991b2. The Linux x86-64 experiments in
[compat](../../benchmarks/tiny-builds/compat/), [batch 2](../../benchmarks/tiny-builds/batch2/)
and [batch 3](../../benchmarks/tiny-builds/batch3/) use a separate compiler.
Their measurements do not describe the installed CLI. See the
[compatibility audit](../audits/tiny-builds-hardening.md) for historical limits.

## Migration inventory

The following is the source-side test plan. Flags describe the reference
workloads. The runtime section below records actual coverage and exceptions.
F means file operands or standard input. A means arguments. S means stdin.
Success is 0. Ordinary data errors are 1 unless listed. The program name in
each row identifies the corresponding fixture in the reference harness.

| Tool | Input and reference options | Output and notable boundaries | Reference harness |
|---|---|---|---|
| cat | F -AbeEnstTuv | bytes, numbering and visible controls across files | compat |
| wc | F -clmwL | selected counts and total, locale-sensitive width | compat |
| grep | F -EFGPivnwcxbHhlLaoqszr | selected text, 1 no match, 2 error, runtime uses ripgrep syntax | compat |
| echo | A -neE | spaces, escapes, optional LF | batch2/verify.py |
| yes | A | repeated LF records until broken pipe | batch2/verify.py |
| head | F -qvz -n -c | signed counts and multiple headers | batch2/verify.py |
| uniq | F -cdiuDz -f -s -w | adjacent groups and counts | batch2/verify.py |
| base64 | F -di -w | wrapped text or raw bytes, strict padding | batch2/verify.py |
| hexdump | F -Cv -n -s | offsets, words or canonical bytes | batch2/verify.py |
| sort | F -bcCdfghimMnrRsuVz -S -T -k -t -o | sorted records, 1 disorder, 2 trouble | batch2/verify.py |
| cut | F -bcf -d -sz --complement | byte ranges or fields, single-byte delimiter | batch3/tests |
| tr | S -cdst | byte sets, ranges and ASCII classes | batch3/tests |
| tail | F -qvz -n -c -f -F --pid | signed counts, polling and headers | batch3/tests |
| diff | two files -aqsi -u -c -D | differences 1, trouble 2, no recursive directories | batch3/tests |
| find | roots, type/name/depth predicates | paths and NUL output, runtime uses fd syntax | batch3/tests |
| du | roots -abcklms0 -d --inodes | sizes and totals, platform-specific metadata | batch3/tests |
| xargs | S -0rt -n -P -I -d | argv batches, child failures 123–127 | batch3/tests |

## Installed commands

All examples use the default binary. Run from the repository root, with
standard input available for the filters. No Tiny Builds compiler is needed.
These 14 new commands are experimental. Tests in
[tests/tiny_cli.rs](../../tests/tiny_cli.rs) run the commands by absolute
path with an empty PATH, including the two existing search commands and du.

| Example | Implemented scope and differences |
|---|---|
| `kujo cat -n README.md` | -AbeEnstTuv, multiple files, byte-preserving default. Numbering spans files. |
| `kujo wc -l README.md` | -clmwL, --files0-from and --total=auto, always, never or only. UTF-8 scalar counts skip invalid sequences. Tabs use eight-column stops. Display width approximates one cell per non-control character. |
| `kujo head -n 3 README.md` | -qvz, -n records or -c bytes. Negative counts omit the suffix. |
| `kujo tail -n +3 README.md` | -qvz, -n or -c. Plus counts start at a one-based offset. -f polls an open file and -F checks identity by name. --pid on Unix. Initial file must exist. No inotify. |
| `kujo base64 -w0 README.md` | One input. -d decodes, -i skips unrelated bytes. Default wrap 76, -w0 disables wrapping. |
| `kujo hexdump -C -n 32 README.md` | Little-endian words or canonical bytes. -v keeps duplicate rows. -s skips initial bytes. |
| `kujo cut -d, -f1,3` | -b or -c selects bytes, -f selects fields. -s, -z, --complement and --output-delimiter. One-byte input delimiter. |
| `kujo tr -s '[:space:]' ' '` | -cCdst, byte ranges, octal escapes, repetitions and ASCII classes. No locale collation. |
| `kujo sort -S 1M -u README.md` | -bcCdfghimMnrRsuVz, -T directory, --files0-from, -o output, -t delimiter and repeated -k start[,end] with field numbers and ordering flags. Use -n for exact signed decimal prefixes and -g for floating point with exponents. -m sorts all input. Version, month and human modes approximate common ASCII inputs. No locale, key character offsets or parallel sorting. |
| `kujo uniq -c` | -cdiuDz, -f fields, -s bytes and -w width. Adjacent records only. Optional input and output file. |
| `kujo diff -u README.md README.md` | Normal, -u/-U unified, -c/-C context and -D conditional output. -aqsibwBN, -I regex and -L labels. No timestamps or directory recursion. |
| `kujo echo -e 'one\ttwo'` | -n, -e, -E. Common escapes, hex and octal bytes. |
| `kujo yes ready` | Repeats text or y until the reader exits. Pipe into head for bounded output. |
| `kujo xargs -0 -n 2` | Built-in echo by default. -rtx, -d byte, -P workers (up to 128), -I replacement, -L lines and -s bytes. Explicit command tails go directly to argv. A selected executable must be available. |

Long options are command-specific. Use `--` before option-like operands and `-` for standard input. Argument
strings and filenames must be UTF-8. File failures stop the command. Data
is binary unless an operation explicitly interprets text. The implementations
use Rust for direct byte access, pipes, bounded buffers and temporary files.
They run in the kujo process. No GNU or system utility is called implicitly.

### Bounds and permissions

- Records are limited to 8 MiB excluding the delimiter in cut, sort, uniq, diff and retained line
  windows. Tail and negative head windows have a 64 MiB retention budget.
- Sort spills sorted runs into private temporary files and merges pairs,
  keeping logarithmically many runs open. -S sets the approximate run budget
  (1 KiB to 64 MiB, default 16 MiB). One large record can exceed it.
  Temporary files close on errors. Explicit output paths overwrite files.
- Diff limits each side to 16 MiB including record overhead. After matching
  the common prefix and suffix, the comparison matrix permits 16 million
  cells. Xargs collects at most 8 MiB and 262144 input items before dispatch.
  Its default 128 KiB budget counts argv bytes after substitution, including
  one terminator per argument. OS limits may be smaller.
- Trusted CLI operation is the default. Use --untrusted to restrict file
  access and xargs execution. Any explicit --allow-fs-read, --allow-fs-write
  or --allow-process-exec selects restricted mode. Grant writes for sort
  spills and output paths. The command launched by xargs has its own
  permissions. Use -- before untrusted operand strings.
- Existing grep and find keep their search and fd-style discovery syntax.
  Use `kujo find -g '*.kujo' src` instead of Unix find expressions. Use
  `kujo grep -I` to suppress filenames. The installed du retains the
  [documented platform limits](README.md#compatibility-boundaries). Unix
  --inodes counts entries with hard-link deduplication, and -t or --threshold
  filters by minimum size or a negative maximum. Inode mode rejects byte
  event output. awk and jq are unchanged.

### Pipeline example

Save the following as pipeline.kujo. Run it with
`kujo run --allow-process-exec pipeline.kujo -- /absolute/path/to/kujo`
in a directory containing matching text files. The NUL separator preserves
filenames containing spaces. Each matching file should contain lines such
as `ok:apple` or `ok:pear`.

```kujo
let exe := args()[0]
let p := pipe_bytes([
    [exe, "find", "-0", "-e", "txt"],
    [exe, "xargs", "-0", "-r", "--allow-process-exec", exe, "grep", "-I", "^ok:"],
    [exe, "cut", "-d:", "-f2"],
    [exe, "sort"],
    [exe, "uniq", "-c"],
    [exe, "head", "-n10"]
])
assert_true(p["success"])
io_emit(p["stdout"])
```

### Checking throughput

Run `node benchmarks/utility-comparison/throughput.mjs target/release/kujo`
after a release build. This optional developer benchmark uses Node built-ins
to generate temporary inputs and check stdout, stderr and exit status on
every invocation. It prints one JSON record per workload with five timed
runs after warmup. Compare the same build profile and host across revisions.
Timing includes process startup and output capture. No benchmark dependency
is required to run Kujo.

Byte and line counting can skip text decoding. Formatted cat writes unchanged
spans together. Cut and uniq reuse bounded record buffers. Diff stores one
row of scores and one traceback bit per matrix cell. Its comparison limit
still applies even when the packed representation would fit in memory.

The benchmark also checks staged file output for sort and uniq, keyed and
disk-backed sorting, retained head and tail windows, Base64 decoding and
duplicate hexdump rows. Output files are recreated and compared on each run.
Sort keeps the same -S run budget and uses 64 KiB buffers for temporary
file writes and merge reads. Line windows keep the original 32-byte
per-record budget charge even when sharing storage.

For tr, each expanded set is limited to 8 MiB, including class expansions.
A literal closing bracket can be repeated with a set such as `[]*3]`.

Run `node benchmarks/utility-comparison/filters.mjs target/release/kujo`
to measure xargs batching, wide field selection, verbose dumps and byte
translation. Supply two executable paths to alternate their run order.
The JSON field `executable` is the zero-based position in that list.
The xargs fixtures use built-in echo and exclude child process startup.
