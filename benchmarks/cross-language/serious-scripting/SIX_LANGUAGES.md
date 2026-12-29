# Six-language serious scripting comparison

Use the same 25 contracts as the [Python comparison](README.md), with
standard-library scripts for Kujo, Python, Go, Node.js JavaScript, Ruby
and PHP. Each language runs from local files. All implementations are
standalone. Go runs as a prebuilt executable. The other five measurements
include their CLI and script loading. No Haskell toolchain was installed
on the measurement host. Go supplies the compiled comparison.

## Runtime and source

The existing Python controller supplies deterministic fixtures, JSON
validation and per-child POSIX wait4 accounting. The extension uses that
same controller to avoid introducing different clocks or memory accounting.
Use a clean main checkout with the original Python environment and
tiktoken 0.9.0, all six toolchains on PATH and no other benchmark running.

```sh
python3 six_runtime.py output/six-runtime
```

Verify scale 2 seed 787 separately before two warmups and ten timed rounds
at scale 1 seed 431. Shuffle task order and rotate the launch position within
each group of six. Fail on any stderr, timeout, invalid JSON, wrong value,
wrong type or changed fixture. Report median elapsed time and peak RSS
per task, including startup. Retain samples, MAD and p90/p95 measurements.
Source tokens count the entire checked-in file using o200k_base.
Run Node as CommonJS, Ruby with --disable-gems, PHP with -n (no local ini),
Python in the existing standard CLI mode and Kujo on the default VM.
Build Go with local standard packages, modules and cgo disabled. After
building each binary, record a second warm-cache build to a different
destination separately. This excludes the toolchain install and cold build.
The build number is one observation per program. Do not present the Go
execution numbers as end-to-end go run timings.

## Agent trial

This is a fresh comparison across all six languages. Do not merge totals
from previous two-language campaigns. Use Codex CLI 0.144.4, gpt-5.6-sol
at low effort, no shell tool, fresh temporary working directories, and the
[common reference](site/reference-six.txt) in every prompt. Language order
rotates per task. Generate first attempts in separate sessions before
sequential grading. Generation consumes model usage. For local reproduction
use trusted CLI installations on a disposable isolated macOS host.
The harness applies additional sandbox-exec restrictions to each candidate.
Do not run unreviewed model output directly.

```sh
python3 six_agents.py output/six --generate --first-only --workers 3
python3 six_agents.py output/six --generate
```

Kujo uses typed builtins and read-only file permission for generated
scripts. Python uses -I -B. Go gets a separate local compilation step,
no network or cgo and a dedicated cache. Each executed submission must
pass scale 1 and scale 2 in 15 seconds per fixture. Go compilation has
a separate 120-second infrastructure ceiling. The same two-repair limit
applies after a compile error, execution error or incorrect result.
Feedback includes the prior answer and error. Count usage for all scored
submissions. Keep unmetered transport failures without a response separate.
Report first passes, final solves, retries, output including reasoning,
input including cached input and combined usage. One trial per task is
descriptive. It cannot establish a general language ranking or a price.
Keep raw prompts, responses, machine paths and request identifiers private.

## Build and verify the public page

Run the existing Python comparison snapshot and card builders first to
supply the parent Worker, font, license and K mark. Then run the following
in the same environment with playwright-core and Chrome available.

```sh
python3 six_snapshot.py --regrade
node site/six_cards.cjs
python3 -m http.server 17934 -b 127.0.0.1 --directory output/share/public
# In another shell
node site/six_check.cjs http://127.0.0.1:17934/six/ full
```

Use `six_snapshot.py --runtime-only` and omit the final `full` argument
for a runtime preview before model results are available. The final page
includes downloadable source and process measurements, per-attempt token
subsets, task contracts, chart images and Go build observations. A task
marked with an asterisk in an agent measurement remained unsolved.

## December 28 run on main

[Dashboard and downloads](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/six-before/)
for revision `a4a770fc` on one shared Intel Mac. Time and peak RSS are
medians across the 25 task medians for the checked-in scripts. The agent
columns summarize independent model submissions including all repairs.

| Language | ms | MiB | First pass / 25 | Repairs | Output tokens | Total tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Go (precompiled) | 27.55 | 2.96 | 25 | 0 | 5,735 | 451,439 |
| Kujo | 34.89 | 5.44 | 22 | 4 | 3,466 | 521,562 |
| Ruby | 55.08 | 8.63 | 25 | 0 | 2,403 | 447,255 |
| Python | 137.07 | 9.76 | 25 | 0 | 2,675 | 449,053 |
| PHP | 175.69 | 19.61 | 24 | 1 | 3,858 | 466,913 |
| Node.js | 185.33 | 40.42 | 25 | 0 | 3,415 | 448,304 |

All six solved 25 tasks during scoring. Kujo used 2,300 output tokens
on first attempts. The prime counter, graph traversal and two tape replay
attempts exceeded the 15-second fixture limit. Those repairs added 72,777
input and 1,166 output tokens. PHP retried the index task after a JSON
mismatch. Each new request includes the CLI context. These totals depend
on the installed CLI environment and the shared reference, which devotes
more space to Kujo syntax and builtins. All languages saw the same text.

Regrading the same 155 submissions independently reproduced 152 outcomes.
The repaired Kujo prime counter crossed the time limit on recheck. Both
earlier Kujo replay scripts finished in time on recheck. The strict
`--regrade` check therefore fails on this host when deadlines move.
The dashboard preserves the original metered attempts and flags the
discrepancies. Timing sensitivity limits conclusions about first-pass
accuracy and token efficiency. No repair requests were removed or replaced.

## Comparing two runs

Archive the prior private `output/six`, `output/six-runtime` and published
`output/share/public/six` directories under `output/before-five/` as
`six`, `six-runtime` and `public` respectively. Start with empty output
directories for the new run. Use the original commands above, keeping
the model, shared reference, prompt order, effort, fixture limits and
handwritten scripts fixed. The unchanged reference gives no new hints
about the additional APIs. Independently regrade the new submissions.

```sh
python3 six_snapshot.py --before output/before-five --regrade
node site/six_cards.cjs
# With the local server from the preceding section running
node site/six_check.cjs http://127.0.0.1:17934/six/ paired
```

The comparison verifies both sets of receipts, original prompts, source
and fixture hashes and the archived dashboard data. It leaves the original
scores intact at `/six-before/`, creates `changes.csv` with one matched
row per language and task and adds the previous values to the charts.
The timing and agent measurements use different programs. One generation
per task and changing background load limit causal conclusions. Count
every scored attempt even when later replays finish at a different speed.

### Main d60c400c rerun

[Results and paired CSV](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/six/).
All six languages solved every task. Medians span 25 handwritten scripts,
each run ten times. Agent usage includes every graded submission.

| Language | ms | MiB | First pass / 25 | Repairs | Output tokens | Total tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Go (precompiled) | 7.63 | 2.94 | 25 | 0 | 6,047 | 453,658 |
| Kujo | 18.42 | 5.17 | 24 | 1 | 2,627 | 468,429 |
| Ruby | 26.14 | 8.09 | 24 | 1 | 2,530 | 468,592 |
| Python | 61.22 | 9.13 | 25 | 0 | 2,416 | 450,494 |
| JavaScript on Node.js | 84.85 | 39.94 | 25 | 0 | 3,333 | 450,968 |
| PHP | 95.00 | 19.20 | 25 | 0 | 4,041 | 452,071 |

The Kujo dot-product script needed an explicit integer conversion. Ruby
used a method unavailable in the pinned Ruby version. Grading initially
used Go 1.27.5. After detecting toolchain drift, we discarded the incomplete
timing run, pinned Go 1.27.4, timed all six languages again and rechecked
all 152 submissions. Every outcome matched. Every measured runtime binary
except Kujo matched the original SHA-256. All languages were faster in
the second run, so machine load confounds comparisons across runs.

For a direct control, save the original binary at
`output/before-five/kujo`. Run `python3 six_replay.py` after building the
paired snapshot and before rendering cards. It checks both binary hashes
and original submission receipts, then alternates binaries on the same
four scripts and both fixtures for three trials each. The public CSV
leaves elapsed time blank for deadline misses. Two or more misses in a
group put its median at or above the deadline. This independent control
does not consume model tokens or modify the original scores.

### Integer vectors and Go launch costs

To repeat the next comparison, keep the d60c400c campaign in
`output/before-dot/{six,six-runtime,public}` with the matching optimized
binary at `output/before-dot/kujo`. Keep the original shared reference even
though it predates `vec_dot_int`. The trial measures fresh generations with
identical hints. Check the new integer API independently on both dot-product
fixtures. Neither the supplied scripts nor grading rules change.

Use the same pinned executables as the previous campaign. After the
standard generation, grading and timing commands, run the following.

```sh
python3 six_snapshot.py --before output/before-dot --regrade
python3 six_control.py
node site/six_cards.cjs
node site/six_check.cjs http://127.0.0.1:17934/six/ control
```

The snapshot retains the previous dashboard at `/six-five/`. The additional
control alternates four launches on the same inputs with task shuffling,
a second fixture check, two warmups and ten timed rounds. Both Kujo
versions run the same files from source. Go runs once from a prebuilt
binary and separately via `go run` using a warm local build cache. The
control reports elapsed time only because the Go driver launches a child.
The main six-language comparison always uses prebuilt Go. The CSV includes
warmups as negative rounds. Only rounds 0 through 9 contribute to medians.

### Separate signature experiment

Keep the fixed-reference result as the primary comparison. Before generating
another answer, fix the only edit to the reference as
`vec_dot(a,b) -> Float, vec_dot_int(a,b) -> Int (integer vectors)` in place
of `vec_dot(a,b)`. Show that same expanded text to all six languages for
all 25 tasks. Keep every other instruction, toolchain, fixture, timeout,
effort level, repair rule and model unchanged. Run one fresh campaign and
report it separately regardless of outcome. No answers carry over.

```sh
python3 six_agents.py output/integer-api --generate --integer-api --first-only --workers 2
python3 six_agents.py output/integer-api --generate --integer-api
```

The Dec 28 fixed-reference run recorded 446,230 Kujo tokens on first
attempts and 18,279 on the dot repair. Python used 446,446 overall.
The separate signature trial stopped after 98 of 150 first submissions
when Codex rejected the pinned model. The new Kujo dot submission changed
only the function name and passed both fixtures. This observation does
not establish a new aggregate score.

Resume with the two generation commands above in the original directory.
Keep all metered answers. Once complete, run `python3 six_signatures.py`
then `node site/six_cards.cjs` and pass `signatures` as the argument after
the dashboard URL to `node site/six_check.cjs`. The export checks session
independence, the release binary digest, the original scores and the
expanded prompts, and regrades the supplemental submissions.

### Interrupted trial

A Dec 28 resume attempt returned no new submissions. The account still
rejected the pinned model. With the same toolchain, run
`python3 six_partial.py` before rendering cards and use `partial` for the
dashboard check. This reads saved first answers without generating repairs
or modifying receipts. The partial CSV includes all 98 answers. The card
uses only the 16 tasks with six submissions, including failed answers.
The other two answers are for an incomplete task. Kujo and Python both
passed 16/16. Kujo used 285,884 input and 1,178 output tokens versus
Python's 285,468 and 1,188. Task order limits what this subset can show.
The completed signature export replaces this section after resumption.

## Kujo Benchmark Center

The [center](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/center/)
keeps the 25-task reference results, the controlled Go run and the incomplete
signature experiment separate from three additional suites. Reuse the
existing Python measurement and macOS grading harness so timers, process
accounting, fixture checks, token receipts and isolation stay consistent.
No model-written answer participates in load timing.

### Load protocol

Use the exact executable and script hashes in the primary snapshot
(including Go 1.27.4). Run on an otherwise idle host separately from the
development trial. The load harness checks binary and source identities and
uses seed 431. It compiles Go outside timing. It rotates all six launch
positions across one checked warmup and five checked timed rounds.
An error, timeout, stderr, modified input or incorrect typed JSON aborts
publication. Re-running the load suite replaces its local sample files.

| Reference script | 1× unit | Scale | Parallel |
|---|---|---|---|
| digest | 8 KiB binary file | yes | yes |
| sort | 128 integers | yes | |
| pairs | 64 integers | yes | yes |
| dot | 8 rows of 64 integers | yes | |
| dispatch | 16 calls | yes | yes |

Scale uses 1, 10, 100 and 1,000 times the units above, independently of
the original suite's scale parameter. Parallel uses the 100× fixture for
all eight jobs. Each timed batch starts from an idle queue with widths of
1, 2, 4 or 8 processes, waiting for each wave to finish. Batch time
includes process launch, execution, writes and waits. Output checking
follows the timed interval. Throughput equals eight divided by elapsed
seconds. Process throughput does not measure threads, native async I/O,
server capacity or total concurrent memory. One host and five repeats
provide descriptive results only.

### Development protocol

Use the same macOS isolation and no-tool Codex CLI settings as the six-way
trial, with gpt-5.6-luna at low effort. A preliminary gpt-6-sol request was
rejected without a response or metered usage. No scored answer used it.
This is a new project test and never completes or replaces the interrupted
gpt-5.6-sol trial. Generation uses live metered calls. Keep private
transcripts, generated programs and receipts together in output/center-dev.
Reruns reuse saved submissions and reject prompt or score drift.

One incident reporting CLI and policy file per language evolves through
three stages. Build sums accepted costs by team, Extend adds optional
deduplication, Migrate adds a second input format and threshold overrides.
Every model session receives the same technical reference, the cumulative
specification and its language's previous answer where present. On failure
provide the failed answer plus feedback, with up to two repairs. Carry the
last answer forward even if that stage failed. Check the default policy and
5, 10 and 30 fixture cases, stopping at the first failure per attempt.
The fixtures field counts available cases, not completed cases. Each stage
is scored independently. Compare solved stages before comparing tokens.
The experiment covers project maintenance under a supplied specification,
not autonomous repository navigation or interactive tool use.

### Reproduction

Start with the existing verified six-way snapshot and matching tools.
Use an isolated disposable macOS host for grading generated code.
The scripts below use the existing render directory with Playwright Core,
Chrome, zip and unzip. Run the HTTP server separately during rendering.

```sh
python3 center_dev.py --generate
python3 center_load.py
python3 center_export.py
python3 -m http.server 17934 -b 127.0.0.1 --directory output/share/public
# In a second shell from the suite directory
export NODE_PATH="$PWD/output/render/node_modules"
node site/center_cards.cjs http://127.0.0.1:17934/center/ render
node site/center_cards.cjs https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/center/
```

The exporter checks all complete groups, fingerprints, rotation, receipts,
prompt chains and usage. Desktop and mobile checks exercise the selectors.
The local render mode also writes the center PNG gallery and ZIP files.
Per-task and workload filters create additional downloadable charts in the
browser. The original six-language gallery remains available separately.

### Configuration and VM revision comparison

For the next campaign, preserve the original project receipts and Center
snapshot in `output/center-before/center-dev` and
`output/center-before/site`. Keep the previous executable matching the
published SHA-256 outside the public directory. The project trial uses
fresh sessions in `output/center-dev-flags`. The only reference change is
the signature and Boolean contract of `config_flag`, shown to all six
languages. Run the same model, cumulative requirements, fixtures and
feedback policy. The historical 25-script authoring scores belong to
gpt-5.6-sol and are kept separately from this gpt-5.6-luna project trial.

From clean main, with the original dependencies and Go 1.27.4 on PATH,
run the following sequentially in place of the earlier reproduction steps.
The 25-task runner rebuilds release Kujo. Retain its binary for every
subsequent step. Render the site as above after export.

```sh
python3 six_runtime.py output/center-runtime-flags
python3 center_dev.py --generate
python3 center_load.py
python3 center_pairs.py /path/to/previous/kujo
python3 center_export.py
```

The alternating control uses the exact checked-in pairs script at four
sizes, two warmups and ten timed rounds per binary and size. Each output
must match the independent fixture oracle. Use the paired control for
revision effects. Independent campaigns can differ in host load. The
archived Go control is explicitly historical.

### Additional controls for the flags campaign

The initial signature-only results remain in the primary development
table. After observing both Kujo failures, run a separate guided project
campaign from scratch. Give the complete text of
`docs/AGENT_CONFIGURATION.md` to every language in addition to the same
reference. Keep the grading contract and all attempts. This is a
post-hoc experiment, not evidence of an unassisted first pass.
The example in `variants/incident.kujo` runs against the same fixtures
with the appropriate default policy for each stage, outside scoring.

The additional source comparison uses the same current binary for
`tasks/pairs.kujo` and `variants/pairs-local.kujo`. It follows the same
alternating protocol. The local variant uses integer keys and local
variables instead of top-level string lookups. It does not enter the
six-language tables. Before the export and render steps, run:

```sh
python3 center_variant.py
python3 center_dev.py --generate --guide
CHECK_PAIRS="$PWD/../../../target/release/kujo" python3 -m unittest test_center
python3 center_export.py
```

### Matched integer reduction trial

Keep a copy of the archived binary from the verified Center runtime manifest.
On clean main, build the default release binary with
`cargo build --release --locked --bin kujo`. From this directory, with the
same six toolchains on PATH, run
`python3 center_reductions.py /absolute/path/to/previous/kujo` after the
existing Center export and before rendering the graphics. This extends the
same POSIX measurement controller because its spawn, wait4 and input/output
checks must remain identical. It preserves all earlier trials and adds
`reductions` to results.json and every sample to reductions.csv.

- Six languages plus previous Kujo run the original pair scripts on the four
  existing input sizes. Fourteen measured rounds balance all seven launch
  positions. Two warmups precede each series.
- Additional repeated, signed and sparse 64,000-element inputs compare Go
  and both Kujo builds for twelve rounds. The original Python script assumes
  keys from 0 through 999. Keep this extended domain out of the six-way
  rankings. An independent frequency product verifies every answer.
- All 25 Kujo scripts run on both binaries for ten alternating measured
  rounds after two warmups. Publish increases as well as decreases. Medians
  and median absolute deviations describe this host and run. The CPU column
  uses the median of user plus system time. RSS is the median per-process peak.
- The full process, JSON input, computation and output are timed. Go is
  built before timing. No persistent workers, custom compilation flags,
  altered scripts or preloaded data are used. This trial contains no new
  agent submissions.

### Full CLI startup and six-language refresh

From the same checkout and archived Center, use
`python3 center_reductions.py /path/to/archived-reduction-kujo --launch`.
The old executable and five other toolchains must match the archived hashes.
Render the Center cards again to include the new graphics and data.
This adds `launch.csv` and the `launch` section in results.json. Each of 25
unchanged tasks uses the seven-build rotation above, including the script
that prints 1. Go binaries are compiled once outside timing. The four pair
sizes and three distribution controls are separate from the 25-task totals.
The archive retains the earlier concurrency, scalability and agent campaigns.

For a standalone POSIX regression check after building two full releases, run
`python3 center_reductions.py /path/to/baseline --check-startup /path/to/candidate`.
Two warmups precede fourteen alternating, output-checked runs per executable.
Both comparisons fail if the candidate takes over 10% longer in at least 12
of 14 matched startup rounds. This is a noise-tolerant local alert, not a
cross-machine target. Compare on an idle host with identical build settings.

For subsequent `--launch` runs use the most recent measured full CLI as
the baseline. The controller compares all source, input, oracle and prebuilt
Go hashes and the schedule against that campaign before publication. It
keeps earlier samples under revision-qualified CSV names and older reports
in `launch_history`. The campaign selector loads those results with their
own baseline and chart downloads. The graphics ZIP contains the latest
runtime comparison plus the other Center panels. Do not compare absolute
times across campaigns when matched timings are available.
