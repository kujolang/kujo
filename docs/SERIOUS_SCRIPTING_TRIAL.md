# Serious scripting independent user trial

**V5 is prepared and awaiting a participant.** Use this sheet once per
person, target and candidate revision. Pick someone who did not build the
example. A facilitator may observe and record time. Record any help given,
including hints. Do not send personal identifiers, private paths or real
order data. A CI run or the author's rehearsal cannot fill in these results.

## Facilitator preparation

Start with a clean, disposable Linux or macOS account without Kujo, Kennel,
project files or caches. Use the matching architecture. On the builder,
follow the [delivery guide](ORDERS_REPORT.md) to verify the published
1.11.0 runner. Set RUNNER to its absolute path and TARGET to the matching
target key. In a fresh checkout at the candidate revision, run

```sh
trial=$(mktemp -d)
for dir in previous candidate; do
  "$RUNNER" run scripts/orders-bundle/build.kujo -- "$TARGET" "$RUNNER" "$trial/$dir" || exit 1
done
scripts/orders-bundle/verify.sh "$trial/previous" "$trial/candidate"
mkdir -p "$trial/replay/modules"
"$RUNNER" run --allow-fs-read --allow-fs-write scripts/recovery/bundle.kujo -- "$trial/replay"
scripts/recovery/recipient.sh "$RUNNER" "$trial/replay"
cp docs/SERIOUS_SCRIPTING_TRIAL.md "$trial/"
```

Stop if any check fails. Record the checkout SHA, runner SHA-256 and OS.
Transfer the entire authenticated folder, preserving executable permissions.
The directories are independent builds of the same fixture. This tests
restoration, not compatibility between versions. Keep the developer
checkout separate until the recipient finishes. The Windows delivery path
has its own [PowerShell verification](../scripts/orders-bundle/verify-windows.ps1).
This POSIX trial supplies no Windows user evidence.

## Participant · offline recipient

Disconnect from the network. Start the timer when you open the supplied
folder. Use a terminal in that folder. Run each command separately. Save
the first error before retrying. Run `echo $?` immediately after any command
whose status you need. No install or administrator permission is required.

1. **B · 03 and 04.** Run `./candidate/orders-report --sample --json`.
   Stop the first-success timer when you see EUR 200 and USD 500 with exit
   0. Run `./candidate/orders-report --sample --json -m 300`. Expect only
   USD 375. Record which command you would use to discover the options.
2. **B · rollback.** In the disposable folder only, run
   `mv candidate/orders.csv candidate/orders.csv.held`. Retry the first
   command. Expect exit 5 and a missing-file diagnostic with no totals.
   Run `./previous/orders-report --sample --json` and record whether the
   original totals return. Restore with
   `mv candidate/orders.csv.held candidate/orders.csv` and retry the first
   command. Never change the checksums to make a failed run pass.
3. **D · 11.** Run the two commands below. Expect USD 125, then exit 4
   with a recorded HTTP 503. Neither command needs a network grant.

```sh
(cd replay && ../candidate/kujo run --untrusted --allow-fs-read replay.kujo -- orders.json us 0)
(cd replay && ../candidate/kujo run --untrusted --allow-fs-read replay.kujo -- orders.json us 1)
```

## Participant · developer follow-up

Use a second clean workspace with the same candidate source and the
matching all-feature binary at `target/debug/kujo`. The facilitator can
prepare these with `cargo build --locked --all-features --bin kujo`.
Record setup separately. From the repository root run
`export PATH="$PWD/target/debug:$PATH"` and `work=$(mktemp -d)`.

* **A · 01, 02 and 09.** Follow the [process check](audits/serious-scripting-phase-a.md#reproduce-the-process-check)
  with the temporary script in the work directory. Record whether the
  diagnostic and API entry helped you fix the misspelling and grant only
  process execution.
* **C · 05, 06 and 08.** Run the following. Expect a successful child,
  then the same totals as the first report. Change the output to
  `"$work/rejected.json"` and the last number to 1. Expect a currency budget
  error with no rejected file. Record whether you can explain the limit.

```sh
printf '%s\n' 'let p := pipe_bytes([[args()[0],"--version"]])' 'print(p["success"])' > "$work/pipe.kujo"
kujo run --untrusted --allow-process-exec "$work/pipe.kujo" -- "$PWD/target/debug/kujo"
kujo run --allow-fs-read --allow-fs-write examples/stream_orders.kujo -- csv examples/orders-report/orders.csv "$work/report.json" 2 2
```

* **D · 07.** Follow [dropped-reply recovery](RECOVERABLE_ORDERS.md#recover-a-dropped-reply)
  through resume using only its local fake. Record the inspect state and
  whether a second submission was needed. Stop at awaiting evaluation.
* **E · 10.** Follow the [one-shot host example](HOST_REPORT.md).
  Record the label and total. Change wire version 1 to 2. Expect exit 4
  with code `version`. **12** is a maintainer decision. There is no public
  embedding API to install or qualify here.

Keep the observations outside the trial. Close the terminal to restore
PATH and discard only the disposable workspaces, including the temporary
report, process check and recovery directory.

## Return sheet

Record date, anonymous participant role, independence, target OS/architecture,
source SHA, runtime hashes, initial installed tools, network state, preparation
time and **seconds from opening the folder to first correct result**. If
blocked, record elapsed time to the block, leaving success time blank.

| Task | Actual result and exit | Seconds | Error, retries and help | Rollback or cleanup | Evidence link | Verdict |
|---|---|---|---|---|---|---|
| B first use and filter | | | | | | |
| B missing file and rollback | | | | | | |
| D offline replay | | | | | | |
| A diagnostics | | | | | | |
| C pipeline and bounded report | | | | | | |
| D recovery | | | | | | |
| E host | | | | | | |

Use pass, assisted, blocked or untested. A maintainer must review the
sanitized record, link it by initiative and target in the qualification
audit, and rerun any corrected steps independently. Leave unsupported
targets and unobserved steps unclaimed.
