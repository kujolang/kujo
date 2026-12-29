# Serious scripting · Kujo main × Python 3

See the [six-language comparison](SIX_LANGUAGES.md) for Go, Node.js, Ruby and PHP alongside Kujo and Python.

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

## Shared campaign for 848b6113

The [dashboard](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/#agents)
separates runtime measurements from a single matched authoring trial for each
of the 25 tasks. The runtime tab measures the repository scripts. The agent tab
measures independently generated submissions. Compare correctness alongside
token usage. A short failed answer can be cheaper than a working solution.

The authoring campaign used Codex CLI 0.144.4 with the following invocation in
an empty temporary directory for every submission.

```sh
codex exec --ignore-user-config --ephemeral --skip-git-repo-check \
  --disable shell_tool -s read-only -m gpt-5.6-sol \
  -c 'model_reasoning_effort="low"' --json - < prompt.txt
```

Each initial prompt was the corresponding agents.py prompt, a newline and
[the same bilingual reference](site/reference.txt). Each fresh retry appended
the last script and a request for a corrected complete script with the execution
diagnostic, timeout or generic JSON mismatch feedback. No expected answers were
provided. Limit of three submissions per task and language. Each submission
ran with restricted local host access, no network and a 15-second fixture
timeout. The two fixtures, JSON checks and first-success rule are described
above. The final run was sequential. Requests rejected without a completion or usage
receipt are excluded. A model transport error is distinct from a script retry.

An earlier pilot incorrectly described the array contains result as integer
1/0. The pinned VM returns a Boolean. We excluded the entire pilot, verified
the revised reference against that build and repeated all 50 trials.

Use the task totals and per-attempt CSVs to audit counts. The CLI turn usage
includes its own environment and cached context. Reasoning is part of output
and cached input is part of input. Adding these subsets again would inflate
totals. Agent text is output minus reasoning. Compare only within the campaign.
These are observed token counts, not prices or estimates of future usage.

To rebuild the snapshot locally with the retained private evidence, place
the checksummed runtime bundle in `output/main` and reviewed receipt JSON,
source, prompt (.txt) and CLI event (.sol) siblings in `output/corrected` with
matching stems and .receipt extensions for the JSON records. Use Python 3.10+,
Node, Chrome, playwright-core 1.65.1 and zip. The builder checks task coverage,
hashes, model, usage and stop rules. Review grading independently. Keep the
model transcripts and machine manifest private.

```sh
python3 site_snapshot.py
node site/cards.cjs
node site/check.cjs
```

The Worker serves only `output/share/public`. The graphics reuse the repository
utility comparison's K icon and Departure Mono assets. The CSV files, chart
images and ZIP are derived artifacts and stay out of Git.

See the [authoring analysis](AUTHORING_ANALYSIS.md) for the retry breakdown,
minimal reproductions and proposed language changes.

## Matched authoring rerun

The after campaign uses the same task prompts, alternating language order,
model, effort, fixtures, scoring and retry policy as the corrected campaign.
Each task gets a fresh session. Generate both languages' first attempts before
grading and requesting any repairs. Append [the updated reference](site/reference-after.txt)
to both languages. Only the sentence specifying the result of `has_key` changed.
Grade Kujo with `kujo run --typed-builtins --allow-fs-read`. Keep the same
external process isolation as before. The opt-in mode changes integer extrema
and membership return types. Test numeric predicate comparisons before switching.

For the snapshot retain the second set of evidence under `output/after` with
settings `low-bilingual-typed-v1`, the full runtime commit in `revision.txt`
and the independent original-source replay in `replay.csv`. For each original
Kujo attempt verify the source hash and check both fixtures in default and
typed modes. Record task, attempt, source_sha256, before, default and typed
with True/False outcomes. Recheck graph and retrieval in the interpreter.
The snapshot rejects missing replay rows, mismatched sources, losses of prior
successes in default mode and reused request IDs across campaigns.
For independently reviewed scripts the offline grader accepts
`--typed-builtins` together with `--grade-reviewed`.

The comparison CSV reports after minus before per task and language. Totals
include every graded attempt. Replays incur no model usage and are excluded.
One fresh sample per task cannot separate model variation from the reference
or runtime change. Runtime timing, memory and source size remain the original
measurements. The graphic archive includes both campaigns and five paired
workload breakdowns.

## Scripting efficiency campaign

The new comparison uses 54858031 as its agent baseline. For runtime and
memory the last published comparison was 848b6113. Both agent trials use
`--typed-builtins`. The runtime suite uses default semantics and the same
checked-in sources. The [prior dashboard](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/archive/#agents)
preserves the earlier measurements.

Use the matched protocol above with [the new reference](site/reference-efficient.txt)
appended to the original prompt for **both** languages. The Python section is
unchanged. The Kujo section introduces JSON shortcuts, collection operations,
comprehensions, append, text chunks and budget fitting. Model and parameters
remain gpt-5.6-sol, low effort, one fresh trial per language and task, up to
two repairs. Score both original fixtures with a 15-second per-process limit.
Keep all graded submissions and billed usage, including failed attempts.
The CLI environment and reference are part of input. Output excluding
reasoning comes from subtraction, not independent tokenization of scripts.

Use settings `low-bilingual-efficient-v1` and retain evidence in
`output/efficient`. Copy the last public snapshot from 6de90c63 to
`output/efficient/archive` before replacing the live site. Only the
checksummed files in `site/archive.sha256` are copied into the new site.
Keep the full measured commit in `revision.txt` and the old 25 Kujo attempts'
replay results in `replay.csv` as above. Require old passes in typed mode.
Use 90 seconds per fixture for compatibility replay only. Verify the new
runtime bundle checksums and matching revision as part of publication.

From a clean main checkout with the dependencies above, run the measured
suite on an idle host, separate from compilation, grading and card generation.

```sh
python3 run.py output/runtime-efficient --rounds 10 --warmups 2 --tokens
python3 site_snapshot.py
python3 efficiency_gate.py
node site/cards.cjs
node site/check.cjs
```

The gate writes `gate.csv` and exits 1 for review when Kujo solves fewer
tasks on first or final attempts, attempts more repairs, consumes more retry,
reasoning, non-reasoning, output or total tokens, or worsens median paired
Kujo/Python elapsed time or peak RSS ratios by more than 10%. It rejects
incomplete coverage and changes to input, expected output, runtime sources
or sample counts. The 10% threshold is a review heuristic. One trial cannot
establish statistical significance. Keep and publish unfavorable runs.

A separate development batch exposed a limitation in indexed append.
After supporting mutable paths, we generated a complete new set of
submissions for both languages. Keep the 50 earlier ungraded prompts
and CLI events under `output/development`. The snapshot checks request
separation and exports `development-usage.csv` independently of scores.
