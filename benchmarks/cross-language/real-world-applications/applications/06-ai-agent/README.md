# Order audit agent • local tape

From this directory run `KUJO_BIN=/absolute/path/to/kujo python3 -B -m unittest test_agent`.
For standalone runs set `app=$PWD`, then `mkdir sandbox` and
`python3 -B -c 'import case,pathlib; case.prepare(pathlib.Path("sandbox"),10,1)'`.
Inside sandbox run either `"$KUJO_BIN" run "$app/main.kujo"` or
`python3 -B "$app/main.py"`. Only standard libraries, ordinary local file
read/write and monotonic time are needed. The generated tape.json holds
one system instruction, 100 orders with amount 3i+1, ten policy documents,
seven tool definitions and a series of isolated histories, requests
and serialized reply sequences. No model calls or live state changes.

Replay up to eight turns per session. A tool accepts exactly one integer
key 0–9. Read a matching order amount, search and sum the matching
group, double an amount, count records at or above a key, generate
a total plus adjustment, set the session's state, or retrieve a policy.
On malformed JSON, unknown tool or invalid arguments record the error
and retry at most twice per session. Record the final status plus last
tool result. Every session emits events, retry count, state (-1 until
updated), answer, input/output estimates and simulated microcredits.
Use a four-message sliding window of prior history, user request and
tool feedback plus the pinned system message. Charge ceil(ASCII length/4)
per content string and raw response at 1 and 3 fictional units per token
respectively. This excludes schema and envelope overhead, live model
cost, developer effort and actual authoring tokens.

Check stdout against audit.json and the independent formula oracle for
the generated scenarios. Session counts 1, 10, 100, 1000 cycle through
all tools, one tool, three recoverable error classes, exhaustion, loop
limit and 512 prior messages. One session covers only the all-tools
path. The contract assumes well-formed tapes and object replies except
for the explicit malformed JSON test. phases.ns.json records cumulative
monotonic nanoseconds for context, schema (including parsing), dispatch
and workflow through audit persistence. Timer overhead is included.
