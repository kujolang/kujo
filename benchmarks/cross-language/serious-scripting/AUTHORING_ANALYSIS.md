# Why the Kujo agent used more tokens

In the corrected [25-pair campaign](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/archive/#agents),
both languages solved all 25 tasks. Kujo needed 27 submissions and Python
needed 25. Two extra requests accounted for **36,023 of the 36,368 additional
tokens**. Each retry ran in a fresh Codex context with the earlier script and
diagnostic. This explains the large input count. It does not measure the
price of those requests.

## Accounting

These figures sum the [attempt records](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/archive/attempts.csv).
Each language had one trial per task with gpt-5.6-sol at low reasoning effort.
See the [campaign protocol](README.md#shared-campaign-for-848b6113) for the
shared reference and exclusion of the incorrect pilot.

| Submissions | Input | Cached within input | Reasoning | Other output | Total output | Input + output |
|---|---:|---:|---:|---:|---:|---:|
| Python first attempts | 437,069 | 385,280 | 590 | 1,903 | 2,493 | 439,562 |
| Kujo first attempts | 437,072 | 376,064 | 972 | 1,863 | 2,835 | 439,907 |
| Kujo graph retry | 17,876 | 15,616 | 44 | 222 | 266 | 18,142 |
| Kujo retrieval retry | 17,775 | 15,872 | 32 | 74 | 106 | 17,881 |
| Kujo all attempts | 472,723 | 407,552 | 1,048 | 2,159 | 3,207 | 475,930 |

- Of the 714 extra output tokens, 372 came from retries. On the first attempt
  Kujo used 382 more reasoning tokens and 40 fewer other output tokens.
  Reasoning is a usage counter. It cannot identify why the model spent more.
- On the 23 tasks both languages solved immediately, Kujo used 2,294 output
  tokens versus 2,151. Of these, 1,580 and 1,608 respectively were non-reasoning
  output. The data gives little support for a general syntax-shortening effort.
- The first-attempt totals include two failed Kujo submissions. Subtracting
  retries describes recorded usage, not a prediction of performance after a fix.
  The dashboard's source counts use separately written runtime examples.

## Reproduced failures

The archived submissions matched their source hashes. Both originals failed on
both fixtures (scale 1 seed 431 and scale 2 seed 787) in both the VM and the
interpreter. The single changes below passed all eight corrected executions.
Runtime source at main 22faae09 matches campaign revision 848b6113.

### Graph traversal

```kujo
for edge in [[0, 1]] {
    let from := edge[0]
    print(from)
}
```

The task used the conventional pair label `[from,to]`. The lexer reserves
`from` for imports. The pattern parser returns no binding and the enclosing
loop reports an expected closing brace, followed by unrelated import errors.
Renaming only `from` to `src` fixed the whole submission. Neither `to` nor
`next` needed changing.

**Recommendation** — give `from` contextual meaning in an import or other
grammar production that requires it. Otherwise permit it as an ordinary
identifier. Cover declarations, reads, reassignment at statement start,
destructuring, imports, malformed imports and tooling before adopting this
change. Independently, diagnose invalid bindings at the offending name and
suppress the secondary brace and import errors. An actionable diagnostic for
the existing grammar would be “Cannot bind reserved word 'from'. Try 'src'.”

Relevant code lives in [the lexer](../../../src/lexer.rs) and
[parse_let, parse_pattern and parse_import](../../../src/parser.rs).

### Vector retrieval

```kujo
let rows := [[1]]
print(to_json(vec_top_k([1], rows, min(10, len(rows)))))
```

The numeric helper converts both operands to floats. The vector helper
requires a nonnegative integer and reports the error at 0:0. Passing 10
directly fixed the whole submission, since the API already limits results to
the available rows. Casting result indices was unnecessary.

**Highest priority** — compare two integer operands as integers and return
an integer from both `min` and `max`. Preserve existing mixed and float
behavior. Keep integer counts strict. Converting after a floating-point
comparison cannot recover lost precision. On both runtimes,
`min(9007199254740993, 9007199254740994)` returned
`9007199254740992.0`, a value smaller than either operand.

Treat this as an observable compatibility change. Check JSON output, division,
type inspection, integer boundaries, mixed inputs and compiled execution paths.
Add call-site spans and expected versus actual types to native errors.
Document that the vector API caps the requested count. A diagnostic could read
“vec_top_k argument 3 (k) expects a nonnegative integer, got Float(10.0).”
Avoid showing arbitrary argument contents in type errors.

See [math dispatch](../../../src/interpreter/native_functions/math.rs) and
[vector limits and validation](../../../src/interpreter/native_functions/vector.rs).

## How to verify improvements

1. Freeze both original failures as local regression cases. Test the unchanged
   sources against candidate runtimes before asking a model to write new code.
2. Compare a runtime-only change with a separate reference-only change. For
   the reference control, label edges `[src,dst]` and document the built-in
   count cap. Keep the same model, paired order, error feedback and retry limit.
3. Repeat matched trials across several replicates. Report first-pass solves,
   final solves, output, cached input, uncached input and retry totals separately.
   Coverage of these two examples alone cannot establish a future success rate.

## Follow-up on main at 54858031

The [fresh campaign](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/archive/comparison.csv)
used the same model and low effort with the [matched rerun protocol](README.md#matched-authoring-rerun).
Both languages solved all 25 scripts on the first attempt.

| Language | Input | Cached within input | Reasoning | Other output | Output | Input + output |
|---|---:|---:|---:|---:|---:|---:|
| Kujo with typed builtins | 441,210 | 396,544 | 1,119 | 1,798 | 2,917 | 444,127 |
| Python | 441,421 | 396,288 | 777 | 2,097 | 2,874 | 444,295 |

Kujo saved 290 output tokens relative to its original campaign. Retry output
fell by 372, while first-attempt output rose by 82. Python first-attempt output
rose by 381. Kujo used 43 more output tokens than Python in this rerun.
One paired run with a revised reference cannot establish a reliable advantage.

The fresh Kujo graph script repeatedly scans the edge list. It passed grading,
then exceeded the 15-second per-fixture limit during a concurrent graphics
build. A separate isolated replay verified all 50 outcomes, with 12.72 seconds
on the larger Kujo graph fixture. Keep original grades and report this timing
sensitivity separately. Neither verification replay requested model output.

The [unchanged source replay](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/archive/replay.csv)
preserved all 25 original successes by default. Contextual `from` also fixed
graph. Exact integer `min` fixed retrieval in typed mode. Both fixes were
verified on the VM and interpreter. Three old numeric predicate consumers
(group, index and replay) failed under the flag. Migrate these comparisons
before opting in. This replay uses old code and is separate from model scores.

## Scripting helpers on main at 751ac779

The [scored rerun](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/#agents)
compares the typed trial above with fresh requests after the runtime changes.
All 50 first attempts passed both fixtures and a separate recheck. The
earlier ungraded development batch is listed separately on the dashboard.

| Language | Input | Cached within input | Reasoning | Other output | Output | Input + output |
|---|---:|---:|---:|---:|---:|---:|
| Kujo | 444,596 | 361,472 | 737 | 1,455 | 2,192 | 446,788 |
| Python | 443,245 | 361,344 | 794 | 1,951 | 2,745 | 445,990 |

Kujo used 20.1% fewer output tokens than Python. Relative to its own prior
run it saved 725 output tokens, but input rose by 3,386. This increased
total usage by 2,661, triggering the total-token review in the efficiency
gate. Both the model context and revised reference contribute to input.
One trial cannot isolate how much each change contributed.

Compatibility replays preserved all 25 passing typed submissions and all
25 previously successful default submissions. Runtime timing uses separate
unchanged sources. Kujo led on 24 tasks by median wall time and 24 by median
peak RSS. Python led on primes for time and dot for memory.

## Where the extra input came from

Audit of the scored 751ac779 campaign, using all 25 pairs. The
[attempt receipts](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/attempts-after.csv)
matched the archived CLI usage events and SHA-256 hashes of the submitted
prompts. Each pair differed only in the language label. The shared
[reference](site/reference-efficient.txt) was identical for both languages.

| Measure | Kujo | Python | Kujo minus Python |
|---|---:|---:|---:|
| Reported input | 444,596 | 443,245 | +1,351 |
| Cached subset | 361,472 | 361,344 | +128 |
| Uncached input | 83,124 | 81,901 | +1,223 |
| Visible prompts, local estimate | 13,550 | 13,575 | −25 |
| Output including reasoning | 2,192 | 2,745 | −553 |
| Reported total | 446,788 | 445,990 | +798 |

Reconstruct each visible prompt with the task's prompt string from
`agents.prompts()`, one LF and the entire reference file, including its
terminal LF. Hash the UTF-8 bytes and compare to `full_prompt_sha256`.
Tokenize each separately with tiktoken 0.9.0 and o200k_base. These estimates
do not identify exact server-side token boundaries. Each Kujo prompt was
one token shorter. About 97% of reported input is outside this estimate.
The reference grew from 399 to 481 estimated tokens for **both** languages
since the previous trial. That accounts for about 2,050 more visible tokens
per language over 25 requests, with no change to the paired difference.

The median paired input difference was +1. Attachment alone used 19,277
versus 17,730 input tokens (+1,547), with 533 versus 534 estimated visible
tokens. The other 24 pairs sum to −196 input tokens. This decomposition
retains every task. Neither the input file nor any tool result was supplied
to the authoring model. Both attachment requests reported shortened skill
descriptions. The receipts lack a complete serialized model context, so
they cannot identify the exact source of the spike. Cache hits are already
included in input. The previous scored trial had a Kujo input difference
of −211, so there is no consistent direction across these two runs.

### Next controlled comparison

1. Preserve the published trial. Freeze model, CLI, effort, scripts, fixtures,
   reference, retry policy and scoring. Run a separate minimal-context lane
   with the same tool-free environment for both languages. Disable unrelated
   integrations and skills equally. Record the context configuration hash
   and actual input, cached input, reasoning and output on every attempt.
2. Predeclare repeated paired runs with balanced order and fresh sessions.
   Include all scored attempts and any failed tasks. Report the raw totals,
   paired differences and uncertainty across repeats. Test attachment across
   both orders. Keep unusual receipts and report infrastructure events.
3. Change one factor at a time. First compare the identical full reference
   against a shorter shared one. Separately test equal documentation budgets
   for language-specific references, counting every lookup. Include held-out
   workflows. Keep raw provider totals primary in every lane.
4. For a controlled diagnostic, hold paired input equal and keep measured
   output unchanged. Kujo would lead by 553 tokens. This is a sensitivity
   calculation, not an observed win. Cutting the same number of tokens from
   both prompts alone leaves the gap unchanged. At this run's output levels
   the input excess must fall to 552 or less for Kujo to win outright.
