# Calling the Orders Report from an application

Run the [wrapper](../examples/report-host/invoke.kujo) from the repository
root with a trusted Kujo executable. The clean Linux check uses 1.11.0.
For a single request, write UTF-8 JSON to stdin and close the pipe.

```sh
printf '%s\n' '{"v":1,"export":"paid_totals","calls":[{"label":null,"orders":[{"currency":"USD","minor":125,"paid":true}]}]}' |
  KUJO_MODULE_PATH="$PWD/modules" kujo run --untrusted --isolated-imports examples/report-host/invoke.kujo
```

```json
{"ok":true,"results":[{"label":null,"totals":{"USD":125}}],"v":1}
```

The wrapper imports only [paid_totals](../modules/paid_orders.kujo), which
uses [validated_order](../modules/validation.kujo). Ship these three files
together. Set the module directory explicitly, isolate imports from the
caller's working directory and keep the entry directory and modules under
host control. Pass the executable, flags and fixed entry as separate argv
elements. Clear inherited environment variables before spawning. The child
uses stdin and stdout with no optional effect grants. The host owns process
creation. Restricted mode alone cannot isolate arbitrary code.

## Wire version 1

| Field | Contract |
|---|---|
| Request | One object up to 65,536 bytes including whitespace. Exactly `v` (integer 1), `export` (literal `paid_totals`) and `calls` (1–16 items). |
| Call | Exactly `label` (null or string up to 96 UTF-8 bytes) and `orders` (0–32 rows). |
| Row | Exactly `currency` (three uppercase ASCII letters), `minor` (integer 0–9,007,199,254,740,991) and `paid` (boolean). Every row is checked. |
| Success | Exit 0. One result per call in request order. Each echoes its label and sums paid minor units by currency, within the same integer range. No paid rows yields an empty object. |
| Rejection | Exit 4. The first failure discards all results. Call and row positions are one-based or null if inapplicable. |
| Output | One UTF-8 JSON line up to 8,192 bytes including LF. Compare decoded objects. Keep stderr separate and reserve stdout for the wrapper. |

Use unique keys. Validation sees the object after JSON decoding and cannot
detect duplicate keys. Send integer literals without fractional or exponent
notation. No coercion of strings, secrets, bytes or host objects is defined.
No code, import path or private function name can be selected by the request.

```json
{"v":1,"ok":false,"error":{"code":"order","call":1,"row":2}}
```

* `input` covers unreadable, non-UTF-8 or oversized stdin. `json` covers
  decoding errors. `version` and `export` reject missing or unknown selectors.
* `shape` covers the envelope and call fields or counts. `order` covers
  Phase C schema errors including negative amounts and values outside its
  18-digit limit. `range` covers otherwise valid amounts or paid sums above
  the portable maximum. `output` rejects an oversized result before printing.

## Consumer checks and upgrades

Run `scripts/report-host/verify.sh "$PWD/target/debug/kujo"` after a build
or omit the argument for the installed runtime. The POSIX harness needs
PHP 8.3+, Node.js and Python 3. It drives the [Kujo](../examples/report-host/caller.kujo),
[PHP](../examples/report-host/caller.php), [JavaScript](../examples/report-host/caller.mjs)
and [Python](../examples/report-host/caller.py) consumers against the
[same requests and responses](../tests/fixtures/report_host/cases.json).
The Kujo caller needs process execution and filesystem read for cancellation.
Each consumer takes an absolute runtime path, trusted entry, positive timeout
in milliseconds and an optional host-owned stop file path. Use a fresh path
and create the file to cancel. Deadlines cover the child after input collection.
The tests target a single child without descendants.

Reject unknown versions, invalid JSON, missing result or error fields and
inconsistent exit status. Exit 0 requires a results array and no error key.
Exit 4 requires no results key and an error object with a nonempty string
code and both call and row fields (positive integers or null). Never extract totals from diagnostics. Consumer
test exit 6 with `host_error` distinguishes transport failures such as
`protocol`, `timeout`, `cancelled`, `oversize` or a local `input` limit.
The examples assume valid host arguments and functioning process APIs.
They check framing and compare full fixtures in the harness. Applications
should validate the complete response schema before using data.

Pin wrapper and module revisions together. Test upgrades against the shared
cases before switching. Incompatible changes need a new wire version and
explicit host opt-in. On mismatch restore the previous tested combination.
For a large panel, send separate one-call requests and preserve their order.
Splitting a batch gives separate failure boundaries. Keep one-shot execution
available for cancellation, isolation and hosts without a Rust toolchain.
See the [measurement and embedding decision](audits/serious-scripting-phase-e.md).
