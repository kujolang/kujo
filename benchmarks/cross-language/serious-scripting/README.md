# Serious scripting · Kujo main × Python 3

This local lab compares 25 pairs of standalone scripts. Use each task's name to
open the [Kujo and Python versions](tasks/) side by side. The question is what
it costs to run a correct local script and, separately, to have an agent write
one. These are standard-library solutions. The suite excludes model inference,
network latency, GPU training, NumPy and provider SDKs.

| Area | Five tasks | Python → Kujo starting points |
|---|---|---|
| Shell and files | startup, digest, attachment, extract, redact | hashlib, base64, re → sha256_file, encode_base64, regex_find_all, regex_replace |
| Data processing | invoices, sort, dedup, jsonl, group | csv.reader, sorted, dict.fromkeys, json.loads → parse_csv_rows, sort, unique, parse_json |
| Algorithms | rolling, pairs, primes, graph, drawdown | sliding sums, frequency tables, trial division, BFS, peak tracking |
| Retrieval and context | dot, retrieve, chunks, context, index | sum and heapq, slicing, defaultdict → vec_dot, vec_top_k, slice, dictionaries |
| Agent workflows | dispatch, schema, replay, billing, retry | allowlists, validation, cache lookup, cost and last-event reductions |

The schema script handles the fixture's subset only. Replay is a local lookup
trace. Context operates on supplied message costs. Billing uses synthetic units.
These tasks measure workflow components. They cannot establish model quality.

## Reproduce

Use Linux or macOS, Rust/Cargo and CPython 3.10+ on a clean main checkout.
The runner builds the locked optimized binary from that tree, discovers it via
Cargo and uses the default VM. It never selects the installed Kujo by version.
The Python controller uses POSIX spawn and per-child wait4 accounting, which
the scripts themselves cannot collect portably. Control work is outside timing.

```sh
git switch main
git pull --ff-only origin main
cd benchmarks/cross-language/serious-scripting
python3 -m unittest
python3 run.py output/local --rounds 20 --warmups 2
```

Optional source tokenizer and second workload size:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install tiktoken==0.9.0
BENCH_HOST_NOTES="record actual power mode and storage here" \
  .venv/bin/python run.py output/large --tokens --scale 4 --seed 787
(cd output/large && shasum -a 256 -c SHA256SUMS)
CHECK_PAIRS="$PWD/../../../target/release/kujo" python3 -m unittest
```

The first tokenizer load may download its vocabulary before timing. The default
run needs no tokenizer. Use a fresh destination per run. The measured Python is
the resolved controller interpreter. Keep its version constant across runs.
The integration test accepts an absolute path to the built binary.

[Cases](cases.py) defines exact prompts, generated inputs and expected results.
Scale 1 uses 512 rows, 4,096 integers or log lines, 64-dimensional vectors and
a prime limit near 10,000. Scales 2, 4 and 8 multiply the main dimensions.
Startup stays fixed. The harness hashes each input, source, canonical expectation,
binary and raw stdout. Every process must exit successfully within 60 seconds,
produce no stderr, preserve the input and emit exactly one matching JSON value.
Object order, escaping and whitespace may differ. Array order, types and values
matter. Invalid output aborts the run. Default JSON writers can emit different
byte counts, recorded in samples.csv.

## Read a run

- Open **report.html** offline to switch metric and workload. Each row has its
  own scale. Divide the Python value by the Kujo value to reproduce P/K.
- **samples.csv** records the order and position of both launches in every pair.
  A seeded shuffle changes task order each round. The first language alternates
  per task. Negative rounds are excluded from summaries. The first pass is
  separated from subsequent warmups. Processes are always fresh. Filesystem
  caches are never flushed, so this is not a cold-machine study.
- **summary.csv** contains medians, MAD, nearest-rank p90 and p95, minimum and
  maximum by task and language. Wall time includes launch through exit, imports,
  parsing, execution and output to a temporary file. CPU time is split into user
  and system. Peak RSS is normalized to bytes per child. Source counts include
  imports and formatting. Optional o200k_base counts cover exact checked-in text.
- **manifest.json** identifies the revision, binaries, compiler, platform,
  scale, seed, environment and tokenizer. Keep **SHA256SUMS** with the bundle.

Use even round counts. Repeat on an idle host with fixed power and storage,
across several seeds and scales. Inspect variance and absolute differences,
especially for startup-dominated scripts. Report all pairs including losses.
Keep source costs, execution and correctness separate. Before any public claim
follow the [publication policy](../../../docs/BENCHMARK_PUBLICATION_POLICY.md),
including separate controlled cold and warm campaigns and archived raw evidence.
Do not commit local timings.

## Agent authoring experiment

```sh
mkdir -p output
python3 agents.py > output/prompts.jsonl
python3 agents.py --grade-reviewed output/usage.jsonl --out output/trials.csv
```

The first command emits 50 matched prompts with hashes. The second consumes
externally collected receipts and **executes reviewed scripts with local user
privileges**. Use only trusted reviewed files in an isolated disposable host.
A temporary directory provides no sandbox. No model calls or credential access
are required by this harness.

Give the same pinned model a fresh context per language and trial. Alternate
language order. Freeze sampling, tool access, documentation policy, timeout,
feedback format and attempt budget in a settings ID. Hide reference solutions,
fixtures and outputs. Give identical categories of feedback on failure. Stop
at first passing submission or the budget. Keep failures and empty submissions
(use an empty script). Repeat with multiple trials per task.

Save one JSON object per submitted attempt in usage.jsonl. Include the following
fields, using actual provider metadata and a script relative to the receipt file.

| Field | Value |
|---|---|
| task, language, prompt_sha256 | Copy from prompts.jsonl |
| model, settings | Nonempty strings fixed across the campaign |
| trial | String shared by both languages for this task and replicate |
| attempt, request_id | Consecutive integer from 1 and unique request or trace ID |
| input_tokens, output_tokens | Provider-reported integer totals across all calls in that attempt, including feedback and tools as billed |
| script, source_sha256 | Reviewed .py or .kujo path and lowercase SHA-256 of exact bytes |

Retain original provider receipts separately for audit. The importer validates
pairing, configuration, IDs, hashes and counts. It cannot authenticate usage or
detect omitted trials. Grade against both deterministic fixtures (431 at 1×,
787 at 2×). The CSV totals all attempts per trial. Report first-pass and final
success rates, attempt counts, and input/output totals including failed trials.
For tokens per success divide total spend across all trials by successes, leaving
zero-success cells undefined. Compare only complete matched campaigns. Source
tokens alone cannot answer how many tokens an agent spent.
