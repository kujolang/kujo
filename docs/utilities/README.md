# Experimental utilities

## Quick start

These development commands are experimental. They implement subsets of the
reference languages. Check the matrix before replacing a production pipeline.

```sh
kujo du -sh .
kujo du -ak src | kujo awk '$1 >= 1024 {print $0}'
printf 'a,2\nb,5\na,3\n' | kujo awk -F, '{sum[$1]+=$2} END {print sum["a"]}'
printf '%s\n' '{"items":[{"ready":true,"name":"ok"}]}' | kujo jq -r '.items[] | select(.ready) | .name'
kujo find -e kujo | kujo awk 'END {print NR}'
kujo find -0 -e kujo | kujo du -b0 --files0-from=-
kujo jq --kujo-untrusted --kujo-events '.id' < records.jsonl
```

Use `--help` on each command for samples. Use `--kujo-capabilities` or
`--kujo-events` before ordinary arguments for [machine output](../CLI_MACHINE_READABLE_CONTRACTS.md#experimental-utility-events-v1).
Consume each event in order, require a final complete event with
`truncated == false`, and check both status and process exit. Raw NUL paths
preserve tabs and newlines. In du output split only the first tab.
On Unix the path can be arbitrary native bytes. Event mode uses base64
for paths that cannot be represented as UTF-8.

### Optional names

Build standalone tools alongside Kujo. This example puts them first on
PATH only in a subshell. Leaving that shell restores the original PATH.
Never install over system binaries.

```sh
cargo build --release --features utility-tools --bin kujo --bin du --bin awk --bin jq
(
  export PATH="$PWD/target/release:$PATH"
  du -sh .
  printf 'a b\n' | awk '{print $2}'
  printf '{"ok":true}\n' | jq -e .ok
)
```

### Script API

```kujo
from std.jq import compile_filter, filter_values
let plan := compile_filter(".items[] | select(.ready) | .name")
print(filter_values(plan,{"items":[{"ready":true,"name":"ok"}]},{}))

from std.awk import visit_records
func first(text, record, events) {
    io_emit(text)
    return false
}
let summary := visit_records(["{print $1}", "Cargo.toml"],first,false)
print(summary["stopped"])
```

`std.du.visit_usage(argv, visitor, events)` invokes
`visitor(path, bytes, problem, options, events)`. `std.jq.visit_json`
uses `visitor(value, options, events)`. `std.awk.visit_records` uses
`visitor(text, record_number, events)` once per print or printf.
All three return a dictionary with count, status and stopped. Returning
false requests early termination. The final argument is forwarded to the
visitor. `std.awk.compile_rules` and `std.jq.compile_filter` return internal
plans whose representation may change. `filter_values` collects one input's
results. Use the visitor APIs to avoid collecting a whole input stream.

### Runtime boundaries

The full parsers, evaluators and visitor APIs live in modules/du.kujo,
modules/awk.kujo and modules/jq.kujo. The shared launcher in
src/utility_entry recognizes the static plans below before loading the VM.
For other programs it passes values to the VM without interpolating argv
into source. File operands and
program files require filesystem-read. Restrict the subcommands with
`--kujo-untrusted` or `--kujo-allow-fs-read`. Standalone names use trusted
defaults. These tools do not provide OS isolation.

#### Static plans

Parsing and compiling the modules on each launch cost several milliseconds
even on empty inputs. The CLI can now lower a small grammar directly into
native operations. These accelerators are shared by both CLI entry points.
Imported programs still use the Kujo modules. Capability flags, events and
help use the full VM. No utility executes an external reference program.

- On Linux, one no-follow du root with the default options or combinations
  of `-a -s -k -m -b -0 -l -P` uses directory-relative metadata reads. When
  a directory has at least four subdirectories, readers can prefetch siblings
  in bounded queues. Wide listings use up to eight lanes including the caller.
  The caller accounts for hard links and writes buffered output in sorted postorder. When individual files are hidden,
  readers subtotal leaves that need no link tracking before allocating
  names or sorting. The first shared inode is tracked inline, and a hash
  set handles additional shared inodes. The size limit and depth limit still
  apply. Other modes use the Kujo walker.
- An awk single-field print with an optional integer comparison and optional
  remainder, or a grouped integer sum with a single END lookup by literal key
  or NR minus a constant, can borrow fields from a UTF-8 file. A single
  ASCII separator or default whitespace is supported. When the input
  bounds both memory use and the sum of absolute values, only the selected
  group needs an accumulator. Otherwise the full table checks each sum
  and reserves extra space after a sample shows many distinct keys.
- Compact jq projections can select named object paths or build an object
  from those paths. The launcher validates the JSON stream and serializes
  scalar values with sorted destination keys. For compact objects, a
  reusable index borrows simple scalar tokens from each record. Arrays,
  escapes, non-ASCII strings, decimals, wide integers, objects with over
  256 fields across all levels, and nesting beyond 40 levels retry through
  the full JSON parser before any output is committed.
- For awk and jq the speculative path requires a single regular file of at
  most 8 MiB and buffers up to 8 MiB of output before writing. The file
  should be stable during execution. Unsupported data, conversions or
  syntax revert to the module, which may reopen the file. Stdin, larger
  files and general filters use the streaming VM path. Timing results for
  these plans do not generalize to arbitrary filters or pipes.

#### VM primitives

The runtime adds three reusable primitives because the prior APIs followed
links without exposing inode and block data, buffered entire stdin, or
appended a newline to output.

- `io_entry(path, follow, children)` reads metadata and optionally sorted
  native child paths. Directory listing budget is 8 MiB of path bytes plus
  64 bytes per entry. Unix provides device, inode identity, link count
  indicator and allocated 512-byte blocks. In no-follow mode on Unix,
  passing "leaves" instead of true totals single-link non-directory entries
  into leaf_size and leaf_blocks. The remaining paths still visit Kujo for
  link accounting, recursion and error handling. Apparent size excludes
  directory metadata on both Linux and macOS.
- `io_record_fold(path, separator, state, callback)` reads stdin when path
  is null and otherwise requires filesystem-read. The separator is a single
  byte, "json" for successive JSON values or "raw" for one UTF-8 input.
  Each call to callback(state, record) returns the next state. A dictionary
  with stop set to true cancels. Records over 8 MiB fail. Text records
  exclude the delimiter. Invalid UTF-8 produces bytes for delimited input.
- `io_emit(value)` writes a string or bytes with no implicit newline, up to
  8 MiB per call. Writers apply synchronous backpressure.

### Compatibility boundaries

| Tool | Implemented | Partial or unsupported |
|---|---|---|
| du | -a -s -c -h -k -m -b -B -d -l -x -H -L -P -0, --files0-from, --apparent-size, --max-depth, --block-size, --exclude, multiple roots, cycle diagnostics | Without Unix metadata, Windows supports apparent size for one non-directory operand or multiple such operands with -l. Allocation, directory traversal and link deduplication require Unix metadata. Sorted siblings can choose a different name for hard links. No locale or block-size environment overrides. Pattern matching is limited to UTF-8. Traversal stops at depth 256. |
| awk | -F -v -f, inline programs, patterns and ranges, BEGIN/END, fields, arrays, functions, if/while/for, next, exit, arithmetic, comparisons, print/printf, split, sub/gsub, match, substr, index, length, case conversion and basic math | UTF-8 and Rust regex semantics. Single-byte RS sampled per operand. Numeric coercion, printf, escapes, array parameters, implicit concatenation, multidimensional arrays and POSIX grammar are incomplete. No shell, redirection, getline or extension loading. |
| jq | -r -c -s -R -n -e -S -f, --arg, --argjson, paths, slices, iteration, select, map, sort_by, group_by, reduce, basic interpolation, object and array construction, direct updates, multiple top-level inputs | Sorted object keys even without -S. No --stream, user functions, imports or recursive descent. Some multi-result, numeric, mixed-type, nested update and error semantics differ. Slurp buffers up to 100000 records and 8 MiB of encoded values. |

AWK programs have a 64 KiB source limit, 4096 tokens and a million loop
iterations per invocation. jq limits filters to 512 tokens and evaluation
depth 64. A jq document, intermediate result arrays, awk variables and
du identity tables consume memory. These limits do not bound total process
memory or time. Apply external resource controls for untrusted workloads.

## Qualification matrix

Each fixture runs twice, once as a subcommand and once through a standalone
launcher. These counts cover only the fixtures in scripts/utility_parity.sh.
See [Linux results](RESULTS.md) for the tested revision and timing data.

| Tool | Comparisons | Examples |
|---|---:|---|
| du | 30 | units, links, depth, exclusions, multiple roots, partial errors |
| awk | 32 | patterns, fields, arithmetic, arrays, BEGIN/END, functions, multiple operands |
| jq | 56 | streams, selection, construction, iteration, updates, reduction, diagnostics, status |

The separate utility_cli suite checks raw paths, sparse files, imports,
cancellation, restricted mode, input limits and events. An earlier Intel
macOS build passed 94 comparisons against GNU du 9.4, One True Awk 20200816
and Apple jq 1.7.1 under LC_ALL=C, before the native record plans and
directory batching changes. The CI platform matrix also exercises the utility CLI. A separate
[three-way benchmark](../../benchmarks/utility-comparison/README.md) covers
six commands shared with Blood on Linux x64.

## Frozen performance protocol

Compare release binaries, subcommands and standalone separately. Alternate
reference-first and candidate-first over 20 warm pairs per case after byte
and status comparison. Time process launch through exit with stdout to
/dev/null. Repeat with a regular output file. Record wall time, peak RSS,
host, versions, flags and raw samples. Report cold cache only on controlled
hosts. Use 1, 1000 and 100000 entries or records for each of these workloads.

- du -sk on a tree with one directory per 100 files, one hard link per
  directory and 16-byte files. Also measure -ak full output.
- awk over key,value lines with distinct numeric keys and value 2.
  Filter even keys and separately accumulate by key and print the last sum.
- jq over JSONL objects with id and nested payload.value equal to the index.
  Extract .id with -c and separately construct {id,v:.payload.value}.

Require at least 1.2x geometric mean per tool, lower paired 95% confidence
bound above 1 and no required median slower by more than 10%. Include startup,
failures and empty input separately. Report any incomplete matrix as unqualified.

## Reproduce the checks

Run in a clean checkout. Supply absolute reference paths. On systems with
multiple du implementations, check the version before measuring.

```sh
cargo fmt --check
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32
cargo test --locked --release -j 2 --no-default-features \
  --features runtime-network,utility-tools --test utility_cli \
  --test find_contracts --test search_cli_contracts --test search_native_contracts \
  --test stdlib_reference_contract --test stdlib_reference_policy_contract \
  --test readme_contracts --test diagnostics_golden
bin="$PWD/target/release"
scripts/utility_parity.sh "$bin" /usr/bin/du /usr/bin/awk /usr/bin/jq
rustc --edition=2021 -O scripts/utility_bench.rs -o target/utility-bench
target/utility-bench "$bin" /usr/bin/du /usr/bin/awk /usr/bin/jq > target/pairs.csv
"$bin/kujo" run scripts/utility_summary.kujo -- target/pairs.csv > target/summary.csv
```

The differential runner checks status, stdout and presence of stderr. It
does not require identical diagnostic wording. The benchmark compares
stdout before measuring, sorting du rows and normalizing only the known
hard-link pair names. It checks stderr and exit status without normalization.
Process time uses the host monotonic clock. RSS comes from a separate
invocation of /usr/bin/time with output discarded and is repeated on the
sample rows. The summary reports median paired reference time divided by
Kujo time, with a nonparametric interval from the sixth and fifteenth
ordered ratios. Values below 1 favor the reference.

The first macOS release trial spent 0.85 s filtering and 1.15 s grouping
1000 records, and 0.18 s extracting and 0.38 s constructing 1000 JSON values.
These were single runs on a busy host. They motivated the reusable record
plans in [the standard library](../STANDARD_LIBRARY.md#experimental-record-plans).
The Kujo modules recognize static projections and reductions. The runtime
can scan and emit or accumulate those records without a separate VM callback
per row. Dynamic programs use the Kujo evaluator. The initial numbers do
not qualify a performance claim.

## Linux utility package

On x86_64 GNU/Linux, this opt-in release profile keeps the small static
entry points and the dynamic Kujo runtime in one relocatable directory.
Use a trusted build directory. The script builds with runtime-network and
utility-tools, runs utility_cli and checks that each command can reach
its help. It requires a GNU toolchain with static libc archives and a
linker supporting packed relative relocations. It refuses to overwrite an
existing package. With the default Cargo target directory run

```sh
scripts/build_utility_launchers.sh
bin="$PWD/target/utility-tools/bin"
"$bin/kujo" du -sk src
scripts/utility_parity.sh "$bin" /usr/bin/du /usr/bin/awk /usr/bin/jq
target/utility-bench "$bin" /usr/bin/du /usr/bin/awk /usr/bin/jq > target/paired-linux.csv
"$bin/kujo" run scripts/utility_gate.kujo -- target/paired-linux.csv
```

Build the benchmark executable as shown above. To try standalone names
use the earlier subshell with this bin directory. Keep bin and
libexec/kujolang together. Move the whole prefix or symlink its commands.
For non-native plans and other subcommands the entry point replaces its
process with the corresponding bundled Kujo engine using the original
arguments and streams. It resolves the engine relative to the installed
binary and never searches PATH for another utility. Keep the normal
installation for general Kujo use. Replace the entire prefix to update
it and remove it from PATH to roll back. This layout trades installation
size and extra VM dispatch time for lower native startup cost.

The gate takes one combined raw CSV or three size-specific CSVs. Each
tool must have 24 groups of 20 ordered pairs. The geometric mean uses
the unrounded median paired ratio from each group. For a conservative
simultaneous interval, the checker takes geometric means of the third
and eighteenth order statistics. Assuming independent pairs within each
group, the two-sided miss probability for each population median is at
most 422 / 2^20. A union bound for 24 groups gives over 99% coverage
under those assumptions. Shared-host interference can correlate samples.
A pass requires a mean of at least 1.2, a lower bound above 1, and no
group slower by more than 10%. Check the wins count for individual losses.
