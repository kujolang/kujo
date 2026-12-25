# Recover a local order report

This is a source example for a trusted POSIX host. The only publish target
is a cooperating, single-slot **fake**. Use a fresh private directory on a
local filesystem. Keep the tool sources, run path and input stable. The
checkpoint, approval and destination must survive a controller crash.
Finish or repair existing runs with their original checkout. The tool
hash includes the job, replay, validation and publication sources.
Use a new directory after upgrading. Initialization refuses leftover
pause, cleanup, evaluation and receipt files as well as active run state.

With no arguments, init and replay print usage and exit successfully.
A nonempty invocation with the wrong argument count exits 2 on stderr.
Plan, inspect and repair also reject surplus arguments before taking action.

## Reproduce an HTTP read offline

From the repository root use Kujo 1.11.0. The exit code for the second call
is 4 and the diagnostic contains `recorded HTTP 503`.

```sh
kujo run --untrusted --allow-fs-read examples/recovery/replay.kujo -- examples/recovery/orders.json us 0
kujo run --untrusted --allow-fs-read examples/recovery/replay.kujo -- examples/recovery/orders.json us 1
```

The first result is `{"USD":125}`. The caller supplies the zero-based ordinal
so two operators can reproduce either call without sharing a mutable cursor.
Ordinals above one exhaust the recorded sequence. Missing files and a
different allowed region produce a miss. Noncanonical, truncated or
unapproved fixtures are rejected. There is no transport in the lookup path.

To transfer the case, build it once and give the resulting directory to
another user. The recipient needs the matching Kujo binary. Verify the
manifest against a trusted copy of the checksums. The checksums detect
changes and provide no authenticity guarantee on their own.

```sh
bundle=$(mktemp -d)
mkdir "$bundle/modules"
kujo run --allow-fs-read --allow-fs-write scripts/recovery/bundle.kujo -- "$bundle"
scripts/recovery/recipient.sh "$(command -v kujo)" "$bundle"
```

The directory contains the entrypoint, two Kujo modules, one approved
fixture, a versioned manifest with permissions and expected outcomes, and
SHA256SUMS. From inside the transferred directory run `shasum -a 256 -c SHA256SUMS`
and `kujo run --untrusted --allow-fs-read replay.kujo -- orders.json us 0`.
Change the final argument to 1 to reproduce the failure.

### Explicit synthetic recording

Only use the loopback fixture protocol in
[the capture test](../tests/serious_scripting_phase_d.rs). It accepts
two GETs at /orders with Accept application/json and X-Region us or eu.
The ephemeral port locates the fixture. The fixed logical origin
synthetic-orders-v1, uppercase method, exact path and lowercase header map
form the SHA-256 identity over Kujo's sorted compact JSON. Changing the
logical service requires a new version.

```sh
kujo run --allow-net-client --allow-fs-write examples/recovery/record.kujo -- --record-synthetic "$PORT" us new.json
```

Each response has a three-second timeout and a 512-byte body ceiling.
Redirects are disabled. The synthetic origin must return the exact canonical
order JSON and then the canonical unavailable error. There is no credential
input or free-form request header. No response headers, cookies, diagnostics
or private fields are copied to disk. The recorder compares both bodies and
statuses to [the approved corpus](../modules/order_replay.kujo) and publishes
only the rebuilt fixture, without replacement. A fixture is limited to
2,048 bytes during replay. This intentionally narrow example does not
capture arbitrary websites or simulate successful writes.

## Recover a dropped reply

Start in this checkout. Use the same absolute run directory after restarting.
The plan command is read-only. Review the key, proposed effects and required
permissions before separately granting authority for 900 seconds.

```sh
root=$(mktemp -d)
input=examples/recovery/orders.json
job=examples/recovery/job.kujo
kujo run --allow-fs-read --allow-fs-write examples/recovery/init.kujo -- "$root"
kujo run --untrusted --allow-fs-read "$job" -- plan "$root" "$input"
```

Supply the reviewed `operation.key` as `KEY`. Local access to the private
run directory is the authority boundary. The approval records an operator
decision and does not authenticate a user.

```sh
kujo run --allow-fs-read --allow-fs-write --allow-clock "$job" -- approve "$root" "$input" "$KEY"
kujo run --allow-fs-read --allow-fs-write --allow-fs-delete --allow-clock "$job" -- execute "$root" "$input" drop
```

The second command intentionally exits 4 after committing. Omit `drop` for
a normal execution. The pause modes `prepared`, `committed` and `acknowledged`
are for the process-kill test only. Each writes paused.json and waits for
the test to terminate that controller.

```sh
kujo run --untrusted --allow-fs-read "$job" -- inspect "$root" "$input"
kujo run --allow-fs-read --allow-fs-write --allow-fs-delete --allow-clock "$job" -- resume "$root" "$input"
```

For the lost reply, inspect shows `submitting` and `present`. Resume performs
a fresh lookup under the lock, retains the existing publication, checks the
parent output and removes the registered scratch file. The result is
`awaiting evaluation`. Running the operation again is unnecessary.

| Evidence | Operator decision |
|---|---|
| prepared and explicitly empty slot | Resume may submit once after rechecking approval. |
| submitting and exact publication | Accept the destination evidence, then continue verification. |
| submitting and absent or unreachable destination | Stop for review. Never infer that submission failed. |
| acknowledged or checked | Require the existing exact publication. Reject conflicting parent output. |
| Missing checkpoint on resume, changed tool or input, stale approval, conflicting identity | Stop. Preserve the directory. Reapprove only after inspecting the original operation and confirming authority. |
| cleanup-failed.json | Inspect the retained file and the operation. Run repair only for that reviewed failure. Reapprove before resuming. |
| terminal.json | Recheck destination, parent and attached evidence on resume. A receipt alone cannot authorize a write. |

Repair has its own command. It only removes the registered render.tmp when
the contents match, saves repair.json, keeps the failure evidence and
invalidates the old approval. It cannot reconstruct missing intent.

```sh
kujo run --allow-fs-read --allow-fs-write --allow-fs-delete "$job" -- repair "$root" "$input"
```

### Explicit parent decision

Use trusted sibling source checkouts of
[Eval](https://github.com/kujolang/eval/tree/80d22bea12a7f437bd42498cb1efced17d877b9f)
in ../eval and [RunLedger](https://github.com/kujolang/runledger/tree/ab0ec5d2edb7ffd913f48d092aa6fc17cab58d13)
in ../runledger. Supply an absolute path to the trusted Kujo executable.

```sh
kujo run --allow-fs-read --allow-fs-write --allow-clock --allow-process-exec "$job" -- finalize "$root" "$input" "$(command -v kujo)"
```

The controller checks participant source hashes and uses argv-based
processes with a cleared environment. Eval checks the counter, operation
key, published amount and parent amount. RunLedger builds a local receipt
with no prompt, host path or raw command. The final decision binds the
report, evaluation and receipt hashes after rechecking authority and
destination contents. Keep the run directory for review.

## Scope

The lock coordinates callers on one retained host. The key binds the run
path, exact input, report and local tool sources. Inspect is an unlocked
observation. Every mutating command acquires the lock and rereads state.
The destination stores the key, report and count in one atomic file.
There is no promise of power-loss durability, remote deduplication,
hostile-storage resistance, rollback or general exactly-once execution.
See the [audit and test evidence](audits/serious-scripting-phase-d.md).
