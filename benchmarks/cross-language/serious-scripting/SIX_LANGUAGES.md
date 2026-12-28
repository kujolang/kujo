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
