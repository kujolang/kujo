# Build fast Kujo replacements for du, awk and jq

Give this entire file to a coding agent in `kujolang/kujo`.

## Mission

Implement and qualify three utilities end to end. Ship working code, tests,
benchmarks and documentation in this repository. Continue through all three
tools without waiting for approval between milestones. Blood's bdu, bawk and
bjq are performance references. The compatibility oracles are the original
utilities. Kujo already covers the bfd use case through `kujo find` and has
`kujo grep`. Preserve both and use them as regression controls.

A developer should be able to change only the command name in a supported
pipeline. An agent should be able to discover limits, consume a stream and
tell whether the answer is complete. Make these first-run experiences work
without installation steps beyond Kujo, a project, config, a daemon or a network.

```sh
kujo du -sh .
kujo du -a -k . | kujo awk '$1 >= 1024 { print $0 }'
printf 'a,2\nb,5\na,3\n' | kujo awk -F, '{ sum[$1] += $2 } END { print sum["a"] }'
printf '%s\n' '{"items":[{"name":"ok","ready":true}]}' | kujo jq -r '.items[] | select(.ready) | .name'
kujo find -e kujo | kujo awk 'END { print NR }'
```

The sum must print 5 and the filter must print ok. The path examples assume
ordinary newline-free names. Also document a lossless path workflow.

## Start from evidence

1. Read AGENTS.md, README.md, docs/find/README.md, docs/search/usage.md,
   docs/CLI_MACHINE_READABLE_CONTRACTS.md and the relevant language, standard
   library and native capability docs. Inspect src/find, src/search, CLI
   dispatch, embedded modules, optional binaries, tests and benchmark gates.
   Check the base contains both commands. Preserve unrelated changes.
2. Inventory existing Kujo streaming, filesystem metadata, regex, numeric
   and JSON support. Run release baselines before changing shared code.
   Record binary paths, versions, platform and locale. Pin GNU coreutils du,
   a named POSIX awk implementation and upstream jq as primary references.
   Check BSD du, system awk, mawk and gawk separately where available.
   Identify Blood builds by revision when available. Never infer their
   behavior or speed from names. Keep external binaries out of runtime paths.
3. Before optimizing, commit a per-tool compatibility matrix and executable
   fixtures. Record argv, stdin bytes, filesystem setup, environment, stdout,
   stderr and status. Mark each case supported, partial, unsupported or
   unverified with a reason. Freeze benchmark workloads and acceptance gates
   before looking at comparative results. Treat the cases below as a floor.
   Expand coverage from real repository pipelines and reference manuals.

## Implementation boundaries

Write the utilities in Kujo. Start with runnable .kujo modules and expose
importable std.du, std.awk and std.jq APIs. Share the same implementation
between scripts, subcommands and opt-in standalone launchers. Keep parsing,
query semantics, aggregation and policy in Kujo. Use Rust for necessary
runtime integration and narrowly scoped reusable primitives when a concrete
API gap or measured bottleneck warrants it. Document each exception and test
its capability checks and VM behavior. Avoid shell-outs, Python bridges,
external executable fallbacks and three separate copies of CLI infrastructure.

Follow existing packaging conventions. Offer explicit, reversible PATH
setup for standalone du, awk and jq names in an isolated directory. Never
overwrite system tools, change shell profiles or shadow benchmark oracles.
Test from outside the repository, including paths with spaces. Verify real
pipelines with only PATH changed. Measure both launcher and subcommand costs.

## Deliver vertical slices in this order

### 1. Disk usage

- Support default current directory, multiple operands, files, directories,
  stdin file lists, --, combined flags, -a, -s, -c, -h, -k, -m, -b, -B,
  -d/--max-depth, --apparent-size, -l, -x, -H, -L, -P, -0 and --exclude.
  Match reference option precedence, units, rounding, totals and diagnostics.
- Reuse traversal where correct. Count hidden and ignored entries by default.
  Accumulate postorder including directory metadata. Depth limits on printing
  must preserve deeper contributions. Distinguish allocated blocks and logical
  bytes. Deduplicate hard links by filesystem identity across operands as
  required. Handle cycles, sparse files, mount boundaries and partial errors.
- Test empty trees, overlapping roots, dangling links, deep and wide trees,
  unreadable directories, files disappearing during traversal, newline and
  non-UTF-8 names. Compare against du on the same live fixture and filesystem.
  Never report unavailable allocation data as zero or apparent size.

### 2. Record processing

- Build a real lexer, parser and reusable evaluation plan. Support inline
  programs, -f, -F, -v, operand assignments, stdin and multiple files.
  Cover BEGIN/END, patterns, ranges, regex literals and dynamic matches,
  default print, fields, field assignment, NR/FNR/NF/FILENAME, FS/OFS/RS/ORS,
  arithmetic, coercion, concatenation, comparisons, conditions, loops,
  functions, associative arrays, in, delete, next, exit, print and printf.
- Cover length, substr, index, split, match, sub, gsub, sprintf and numeric
  helpers. Test whitespace versus literal separators, missing fields, $0
  reconstruction, numeric strings, escapes, division versus regex, empty
  input, missing final newline and exit from BEGIN versus END.
- Compile once per program, split fields lazily and bound dynamic regex caches.
  Keep only required record and program state. Explicitly classify extensions,
  getline, redirection, pipes and system(). Reject unsupported syntax before
  processing records. Never forward source to a host shell or Kujo eval.

### 3. JSON filtering

- Support stdin, files, successive JSON values, identity, paths, indices,
  slices, iteration, optional access, pipes, comma, //, comparisons, arithmetic,
  arrays, objects, interpolation, variables, if, select, map, keys, length,
  type, has, sort_by, group_by, add, reduce and common update expressions.
- Cover -r, -c, -s, -R, -n, -e, -S, -f, --arg, --argjson and --.
  Preserve jq's value stream. Distinguish missing, null, false, empty output
  and errors. Test -e on the last value and no result, raw strings, Unicode,
  key order, numeric precision, malformed trailing input and partial output.
- Parse filters once. Stream successive top-level values. Document buffering
  for one large document, sorting, grouping and slurp. Treat jq --stream as
  its own event contract. Never claim support based on incremental reads alone.

## Keep automation predictable

Preserve ordinary stdout bytes, stderr separation and each oracle's exit
semantics in compatibility mode. Document any necessary Kujo dispatch
differences. Include short help with three copyable examples per command.
Provide a collision-free, opt-in machine interface on Kujo subcommands.
Do not wrap ordinary jq results or reinterpret awk program arguments.

Expose versioned capability discovery and newline-delimited JSON events for
data, diagnostics and a final completion record. Specify ordering, stable
error codes, source locations, counts, truncation and exit mapping. Preserve
arbitrary bytes losslessly. A limit or read error must never look like a
complete successful result. Show an agent how to detect a missing final event.
Provide bounded streaming module APIs with cancellation and explicit limits
for input, output, nesting, work and memory. Test backpressure, broken pipes,
invalid options and deterministic mode. Avoid whole-stream buffering by default.

Enforce existing restricted-mode permissions at every entry point, including
implicit reads, program files, environment access, redirects and child processes.
Deny effects before they happen. Test denial and least-privilege success.
Preserve pure stdin workflows. Document trust assumptions and unsupported
features. Keep all new JSON contracts, goldens, CLI docs and CHANGELOG.md
in sync in the same commit.

## Prove compatibility and speed separately

- Make default tests hermetic with reviewed fixtures. Add an opt-in differential
  runner using absolute reference paths. Compare output bytes, diagnostic
  meaning and status, including failures. Normalize only documented
  nondeterminism such as unordered awk keys. Verify ordering separately where
  promised. Exercise CLI, modules, launchers, VM and interpreter where supported.
- Benchmark release builds on identical inputs with equivalent flags, locale,
  output sinks, cache state and thread budgets. Verify output before timing.
  Include startup, pipes, full output and compute-heavy cases. Separate warm
  and cold runs. Report unavailable cold-cache controls honestly.
- Use small, medium and large deterministic corpora. Include metadata-heavy
  trees and hard links for du, filtering and high-cardinality aggregation
  for awk, and JSONL extraction plus nested transforms for jq. Include
  failures, empty inputs and workloads where Kujo loses. Never time fixture
  generation, compilation or shell setup as utility work.
- Interleave paired runs, use at least 20 measured pairs per qualifying case,
  and publish raw samples, reproducible commands, host/build metadata, median,
  p95, throughput, peak RSS and uncertainty. Profile losses and rerun the
  full frozen matrix after changes. Keep timing gates off noisy shared CI.
- Target at least 1.2x geometric mean speedup per utility against its primary
  oracle on the predefined representative suite, with a paired 95% confidence
  interval above parity and no reproducible median regression over 10% on a
  required case. Report startup and memory separately. Compare Blood head
  to head wherever available. Never pool tools to hide a loss or substitute
  a slower comparator. Qualify claims by platform, invocation and workload.
  If a gate fails, optimize and retest. Keep unqualified surfaces experimental
  and record the remaining gap. Never silently narrow the suite.

## Finish

For each tool, land small commits covering contracts, implementation, parity,
optimization and usage. Keep a resumable checklist with exact next commands.
Run cargo fmt --check, cargo check, cargo test, the repository VM and dual
test gates, optional binary builds, installed smoke pipelines and all new
parity and performance checks. Verify find and grep still pass. Cover Linux,
macOS and Windows through available runners and mark untested combinations.
Publish a one-page quick start, compatibility tables, benchmark evidence and
rollback instructions. Push the branch and verify a clean working tree.

Return one row per utility with supported scope, tests passed, measured speed
and memory versus named references, remaining gaps and evidence paths.
Include the commit and branch. Reserve “drop-in” for verified compatibility
and “faster” for measured wins. A plan, a wrapper or a benchmark alone does
not complete this assignment.
