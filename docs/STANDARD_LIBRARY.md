# Standard Library Inventory

Status: stable v1.0.0 inventory
Last updated: 2026-09-02

This inventory is the canonical support table for runtime-native functions registered by `Interpreter::get_builtin_names()` in `src/interpreter/mod.rs`.

The [native search API](NATIVE_SEARCH_API.md) describes the embedded
`std.search` module and its streaming records, pattern reuse and resource limits.

Arity key:

- `exact N`: strict arity, exactly N arguments
- `A..=B`: inclusive range arity
- `variadic (N+)`: at least N arguments
- `handler-defined`: arity/type checks are currently enforced in the native handler implementation instead of centralized `native_callable_arity` metadata

Capability key:

- `none`: no capability gate
- other values map to `NativeCapability::as_str()` and require explicit allow flags in restricted mode

### Typed builtins

Use `kujo run --typed-builtins file.kujo` with either runtime. The opt-in
applies to the whole program, including imported modules. The inventory
below describes defaults unless otherwise noted.

| Call | Default | With `--typed-builtins` |
|---|---|---|
| `min(int, int)`, `max(int, int)` | float | exact integer comparison and result |
| `min` or `max` with a float, `pow` | float | float |
| `has_key(dict, key)`, `contains(string, part)` | integer 0 or 1 | Boolean |
| `contains(array, item)`, `contains(dict, string)`, `starts_with`, `ends_with` | Boolean | Boolean |

For migration, use predicates directly in conditions. Replace comparisons
against 0 or 1 with Boolean logic in typed mode. Review arithmetic, type tests,
JSON consumers and dependency code that expects the default return types.
Use a float operand when a floating-point result is intentional. The count
in `vec_top_k(query, rows, min(10, len(rows)))` is an integer in typed mode.
Passing 10 directly works in both modes because the result is capped by the
number of rows. Negative and floating-point counts remain errors.

Collection and numeric diagnostic contracts:

- Representation coverage and deliberate limits are mapped to executable tests in the [native API parity inventory](audits/native-api-representation-parity.md).
- Internal dictionary specialization must not change entry presence: sparse writes create only assigned keys, and explicit null entries remain present and readable. Only canonical decimal strings alias integer keys; strings such as `"00"` and `"+0"` remain distinct keys.
- `len`, `contains`, `clear`, `merge`, and `update` accept every dictionary representation. Merging different representations retains all entries with right-hand override. These operations preserve their inputs; `unique` deduplicates equal dictionaries across representations.
- `get`, `get_default`, `has_key`, and dictionary `remove` accept string or integer keys across all representations. Integer keys use canonical decimal spelling. Dictionary `contains` retains its string-key-only contract.

- `sum` reports integer accumulator overflow as a runtime error rather than wrapping or panicking. Existing float promotion and non-numeric-element behavior are unchanged.
- `sort` is stable. It orders numbers first, placing NaN after other numbers, then strings in lexical order, then all other values in input order. Mixed integer/float comparisons retain exact integer precision.
- `unique` preserves first occurrences and verifies equality when debug summaries collide, including compound values, secrets, and byte buffers. `invert` swaps keys and primitive values for all supported dictionary representations; unsupported values are skipped consistently.
- Failed string inputs to `parse_int`, `parse_float`, `to_int`, and `to_float` retain their original diagnostic when at most 128 Unicode characters long. Longer inputs show the first 128 characters and total input byte count; the input itself is unchanged.

JSON conversion contract (`parse_json` / `to_json` / `to_json_pretty`):

- `parse_json` accepts any JSON root value. The maximum input size is `8,388,608` bytes and the maximum nesting depth is `64`, with the root at depth zero. Duplicate object keys keep the last value, and depth applies to the resulting tree.
- Invalid JSON returns a `Value::Error` message including parse-location details from `serde_json`.
- `to_json` and `to_json_pretty` reject non-finite floats (`NaN`, `+/-inf`) with a `Value::Error` instead of silently coercing values.
- `to_json` and `to_json_pretty` accept JSON-compatible scalar/container values, including `secret` values which serialize as `"***"`; runtime structs, functions, bytes, and other unsupported values return `Value::Error`.
- JSON object keys are serialized in lexicographic order, including the string
  forms of integer keys and keys from fixed/dense dictionaries. For example,
  `"10"` precedes `"2"`. This matches the existing JSON output; numeric key
  order and declaration order are not preserved by JSON serialization.
- `to_json_pretty` uses the same ordering and conversion rules as `to_json`, adding human-readable whitespace.

CSV and TOML conversion contracts:

- Specialized integer dictionaries (including null slots) are accepted by JSON, TOML and YAML serializers, including nested values. JSON Schema treats them as objects and compares their nested numeric values exactly.

- `to_csv` accepts arrays of ordinary or VM fixed dictionaries. Columns are the first row's keys in lexicographic order; later missing cells and nulls remain empty, and secrets remain redacted as `***`.
- Duplicate CSV headers, later rows with extra columns, and compound/unsupported cells return errors instead of silently overwriting or dropping data. Callers should explicitly project heterogeneous rows onto their desired columns and serialize compound cells before export. CSV escaping and numeric parsing are unchanged.
- `parse_toml` retains its existing detailed diagnostic for inputs up to 512 bytes. Longer invalid inputs report the parser's byte span and an error-message preview capped at 128 Unicode characters (with total message bytes when shortened), without echoing the source document. The caller retains the full input for inspection.

Bounded XML parsing contract (`parse_xml_bounded`):

- `parse_xml_bounded(xml, options)` parses an in-memory UTF-8 XML 1.0 document into a deterministic namespace-aware tree without filesystem, network, process, clock, or random access.
- The returned dictionary has `ok`, `code`, `schema`, `node_count`, `attribute_count`, `text_bytes`, `tree_bytes`, and `root`. Every element and non-namespace attribute exposes `name`, `qualified_name`, and `namespace`; elements also expose direct `text`, `attributes`, and `children` arrays in document order.
- `options` is required and accepts only `max_input_bytes`, `max_depth`, `max_nodes`, `max_attributes`, `max_text_bytes`, and `max_tree_bytes`. Each positive integer may lower, but never raise, the absolute ceilings of 8 MiB input, depth 64, 100,000 elements, 200,000 attributes (including namespace declarations), 8 MiB decoded text, and 16 MiB copied tree-string data. The tree-string ceiling prevents namespace/name amplification from turning a bounded input into unbounded owned output.
- XML declarations must be the first document event, identify XML 1.0 and, when present, UTF-8, and use only `yes` or `no` for `standalone`. Unknown prefixes, duplicate expanded attribute names, malformed or multiple roots, text outside the root, and limit violations fail deterministically. DTDs and non-predefined entity references are denied; XML character references and the five predefined entities are bounded and decoded; comments and processing instructions are discarded; bounded CDATA is preserved as direct text.

JSON Schema subset contract (`json_schema_validate`):

- `json_schema_validate(value, schema)` returns `{"valid": bool, "errors": [...]}` and never performs network, filesystem, clock, random, or process I/O.
- Integer-keyed instances validate as JSON objects under their canonical string keys, including dense integer dictionaries and explicit null slots. Dynamically constructed integer-keyed `properties`/definition maps and empty specialized schemas are accepted.
- Supported validation keywords are `type`, `required`, `properties`, `additionalProperties`, `items`, `enum`, `const`, `minimum`, `maximum`, `exclusiveMinimum`, `exclusiveMaximum`, `minLength`, `maxLength`, `pattern`, `minItems`, `maxItems`, `anyOf`, `oneOf`, `allOf`, and local `$ref`.
- `$ref` supports local JSON pointers such as `#`, `#/$defs/name`, `#/definitions/name`, and array traversal such as `#/allOf/0`; remote references are rejected. Array indices use canonical non-negative decimal notation (no leading zeroes except `0`).
- `const` and `enum` compare JSON numbers exactly, including nested containers: `1` equals `1.0`, but large integers are not rounded to floats and nearby floats are not treated as equal. Structural comparisons share the 64-level depth and 100,000-node validation budgets.
- Error entries are dictionaries with `path`, `message`, and `keyword`. Paths are JSON-pointer-like instance paths such as `/items/0/name`; the root path is an empty string.
- Diagnostics within `properties` and `additionalProperties` follow lexical key order. Diagnostics for `required` follow the order of the supplied list.
- If a local reference reaches an unsupported keyword, validation reports the first unsupported key in lexical order.
- A call permits at most 10,000 diagnostics and 4 MiB of cumulative `path`, `message`, and `keyword` string bytes. Discarded combinator-branch errors still consume this budget. Exhaustion returns `Value::Error` without a partial result; these are diagnostic limits, not a total heap bound.
- Unsupported schema keywords, malformed schemas, invalid regex patterns, remote or cyclic `$ref`, excessive schema recursion, excessive validation nodes, patterns larger than `1,024` bytes, and arrays larger than `100,000` items return `Value::Error`.
- Schema structure is checked independently of the instance, including absent properties, empty-array item schemas, and unused definitions. Type-inapplicable **valid** constraints remain no-ops. Empty `type`, `allOf`, `anyOf`, and `oneOf` arrays are malformed; an empty `enum` is valid and matches nothing.
- Structural inspection has a separate 100,000-schema-node budget and the same 64-level depth ceiling. At most 32 compiled patterns are retained per validation call; further patterns are still validated and executed without caching. No cache survives the call.
- Draft 2020-12 identification and annotation keywords `$schema`, `$id`, `$comment`, `title`, `description`, `default`, `examples`, `format`, `deprecated`, `readOnly`, and `writeOnly` are accepted as no-op metadata. `format` follows the draft's annotation-default behavior; it is not an assertion vocabulary.

Process result contract (`spawn_process` / `execute_status`):

- Both return a `ProcessResult` runtime struct accessed with dot fields:
  `exitcode`, `stdout`, `stderr`, `success`, `timed_out`, `cancelled`,
  `stdout_truncated`, and `stderr_truncated`.
- `spawn_process` uses an explicit argv array and does not invoke a shell. Its
  options are `timeout_ms`, `max_output_bytes`, `inherit_env`, `env_allow`,
  `env_deny`, `env`, `stdin`, `stream_channel`, `stream_stdout_path`,
  `stream_stderr_path`, `redact_values`, `cancel_file`, and optional `cwd`.
  The timeout
  defaults to 30,000 ms; output is capped at 1 MiB per stream by default and
  16 MiB maximum per stream. Stream sinks are bounded and redact exact byte
  sequences incrementally across chunks; a full stream channel applies
  backpressure. `cancel_file` is a portable cancellation hook, while `cwd`
  selects the child process working directory. SIGINT
  and SIGTERM cancel the current process execution and set `cancelled`.
  On Unix, each spawned command runs in its own process group so timeout and
  cancellation terminate descendant processes that inherited its output pipes.
- `execute_status` uses a shell command string and is separately gated as
  `shell-exec`; `spawn_process` is gated as `process-exec`. `execute` returns
  only stdout on a successful, non-truncated exit and otherwise returns a
  runtime error.
- Captured output is decoded lossily as UTF-8. A timeout or cancellation forces
  `success` to `false`; truncation flags must be checked before treating output
  as complete.
- `stdin` accepts a string or bytes value up to the runtime's 8 MiB file-I/O
  ceiling. The runtime stages it in a private, auto-deleting temporary file,
  reopens that file read-only, and unlinks it before spawning the child. This
  prevents writable-stdin disk growth and pipe-writer lifecycle deadlocks.
- `ProcessResult` is a runtime struct, not a JSON value. To serialize a receipt,
  copy selected fields into a dictionary and pass that dictionary to `to_json`.

Vector math contract (`vec_dot_int` / `vec_dot` / `vec_norm` / `vec_normalize` / `vec_cosine` / `vec_top_k`):

- Inputs are Kujo arrays of finite numbers; integers are promoted to floats.
- `vec_dot(a, b)`, `vec_cosine(a, b)`, and `vec_top_k(query, matrix, k)` require equal dimensions.
- `vec_cosine` returns `0.0` for zero vectors and clamps finite cosine scores to `[-1.0, 1.0]`.
- `vec_normalize` returns a zero-filled vector for a zero vector.
- Norms and cosine scores use scaling to avoid intermediate square overflow and underflow. A norm whose actual magnitude is not representable still returns an error; normalization retains that norm-error contract.
- `vec_top_k` scores rows by cosine similarity, returns dictionaries `{index, score}`, sorts by descending score with stable ascending-index tie-breaks, and returns all rows when `k` exceeds row count.
- Vectors are capped at `100,000` dimensions; matrices are capped at `100,000` rows and `5,000,000` cells. Non-finite inputs or non-finite results return `Value::Error`.
- `vec_top_k` uses Rayon parallel scoring for large matrices and orders only the selected rows when `k` is smaller than the matrix. Vector helpers have no capability gate and do not store or index vectors.
- `vec_top_k` scales the query once per call and accumulates each row's cosine products in dimension order. It validates the complete matrix for `k = 0` and zero queries without staging the matrix for scoring.

Token estimation contract (`ai_count_tokens` / `ai_fit_context`):

- `ai_count_tokens(text_or_messages, options?)` returns a deterministic estimate, not exact provider tokenization.
- `options.model` selects a small heuristic family by model prefix: `gpt*`, `text-embedding*`, or default. All current families estimate one token per four weighted characters; non-ASCII characters count as two weighted characters. Chat-message estimates also include documented role/content overhead.
- Message arrays contain dictionaries with non-empty string `role` and string `content`; optional string `name` is counted when present.
- For `ai_count_tokens`, malformed message fields take precedence over text-length and token-total errors anywhere in the same message array.
- `ai_fit_context(messages, max_tokens, options?)` drops the oldest non-system messages until the estimated count fits. It never drops system messages and preserves the last user message. If the minimum preserved context is still over budget, it returns it with `fits: false`.
- Text inputs are capped at `2,000,000` characters and message arrays at `100,000` messages. These helpers have no capability gate and perform no I/O.

AI message builder contract (`ai_text` / `ai_image_url` / `ai_message`):

- `ai_text(content)` builds a text content block.
- `ai_image_url(url, detail?)` builds an image URL content block with optional provider detail.
- `ai_message(role, content_or_blocks)` builds a chat message from a string or content block array. These helpers are pure, capability-free, and produce shapes accepted by the AI HTTP helpers.

Secret redaction contract (`secret` / `reveal` / `is_secret`):

- `secret(value)` wraps a string in a redacted runtime value. Printing, debug formatting, JSON/TOML/YAML/CSV serialization, errors, and AI cassette request metadata render secrets as `***` or `Secret(***)`.
- Secrets compare by their inner string value and clone like ordinary runtime values, but `reveal(secret_value)` is the only documented builtin that unwraps plaintext.
- `options.api_key` for AI helpers accepts either a plain string or a secret; cassettes and error body excerpts redact configured keys and sensitive authorization headers.

| Function | Signature | Arity | Return Type | Errors | Capability | Example |
| --- | --- | --- | --- | --- | --- | --- |
| `print` | `print(...)` | variadic (0+) | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := print(...)` |
| `eprint` | `eprint(...)` | variadic (0+) | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := eprint(...)` |
| `println` | `println(...)` | variadic (0+) | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := println(...)` |
| `__vm_for_iterable` | `__vm_for_iterable(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := __vm_for_iterable(...)` |
| `abs` | `abs(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := abs(...)` |
| `sqrt` | `sqrt(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := sqrt(...)` |
| `pow` | `pow(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := pow(...)` |
| `floor` | `floor(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := floor(...)` |
| `ceil` | `ceil(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := ceil(...)` |
| `round` | `round(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := round(...)` |
| `min` | `min(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := min(...)` |
| `max` | `max(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := max(...)` |
| `sin` | `sin(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := sin(...)` |
| `cos` | `cos(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := cos(...)` |
| `tan` | `tan(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := tan(...)` |
| `log` | `log(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := log(...)` |
| `exp` | `exp(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := exp(...)` |
| `bit_and` | `bit_and(left, right)` | exact 2 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := bit_and(...)` |
| `bit_or` | `bit_or(left, right)` | exact 2 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := bit_or(...)` |
| `bit_xor` | `bit_xor(left, right)` | exact 2 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := bit_xor(...)` |
| `bit_not` | `bit_not(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := bit_not(...)` |
| `bit_shl` | `bit_shl(left, right)` | exact 2 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := bit_shl(...)` |
| `bit_shr` | `bit_shr(left, right)` | exact 2 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := bit_shr(...)` |
| `vec_dot_int` | `vec_dot_int(a, b)` | exact 2 | integer | Rejects non-integer elements, dimension mismatch, overflow or excess dimensions. | `none` | `score := vec_dot_int([1, 2], [3, 4])` |
| `vec_dot` | `vec_dot(a, b)` | exact 2 | float | Value::Error on invalid args/types, non-finite inputs/results, vector dimension mismatch, or resource-limit violations. | `none` | `score := vec_dot([1, 2], [3, 4])` |
| `vec_norm` | `vec_norm(a)` | exact 1 | float | Value::Error on invalid args/types, non-finite inputs/results, or resource-limit violations. | `none` | `length := vec_norm([3, 4])` |
| `vec_normalize` | `vec_normalize(a)` | exact 1 | array | Value::Error on invalid args/types, non-finite inputs/results, or resource-limit violations; zero vector returns zero-filled vector. | `none` | `unit := vec_normalize([3, 4])` |
| `vec_cosine` | `vec_cosine(a, b)` | exact 2 | float | Value::Error on invalid args/types, non-finite inputs/results, vector dimension mismatch, or resource-limit violations; zero vectors return `0.0`. | `none` | `score := vec_cosine([1, 0], [0, 1])` |
| `vec_top_k` | `vec_top_k(query, matrix, k)` | exact 3 | array | Value::Error on invalid args/types, non-finite inputs/results, matrix row dimension mismatch, negative `k`, or resource-limit violations. | `none` | `matches := vec_top_k([1, 0], [[1, 0], [0, 1]], 1)` |
| `ai_count_tokens` | `ai_count_tokens(text_or_messages, options?)` | 1..=2 | int | Value::Error on invalid args/types, invalid options, malformed messages, or resource-limit violations. | `none` | `tokens := ai_count_tokens("Hello Kujo", {"model":"gpt-4o"})` |
| `ai_fit_context` | `ai_fit_context(messages, max_tokens, options?)` | 2..=3 | dict | Value::Error on invalid args/types, invalid options, malformed messages, negative `max_tokens`, or resource-limit violations. | `none` | `fit := ai_fit_context(messages, 2000, {"model":"gpt-4o"})` |
| `ai_text` | `ai_text(content)` | exact 1 | dict | Value::Error on invalid args/types. | `none` | `block := ai_text("Describe this image")` |
| `ai_image_url` | `ai_image_url(url, detail?)` | 1..=2 | dict | Value::Error on invalid args/types or empty URL. | `none` | `block := ai_image_url("https://example.test/image.png", "low")` |
| `ai_message` | `ai_message(role, content_or_blocks)` | exact 2 | dict | Value::Error on invalid role, content type, or malformed content block arrays. | `none` | `message := ai_message("user", [ai_text("Hi")])` |
| `len` | `len(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := len(...)` |
| `substring` | `substring(value, start, end)` | exact 3 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := substring(...)` |
| `substr` | `substr(value, start, end)` | exact 3 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := substr(...)` |
| `to_upper` | `to_upper(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := to_upper(...)` |
| `upper` | `upper(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := upper(...)` |
| `to_lower` | `to_lower(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := to_lower(...)` |
| `lower` | `lower(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := lower(...)` |
| `capitalize` | `capitalize(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := capitalize(...)` |
| `escape_xml` | `escape_xml(...)` | handler-defined | dynamic (Value) | Value::Error on missing argument or invalid args/types/operation; capability-denied when gated. | `none` | `result := escape_xml(...)` |
| `render_markdown` | `render_markdown(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := render_markdown(...)` |
| `render_listing_card` | `render_listing_card(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := render_listing_card(...)` |
| `render_layout_native` | `render_layout_native(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := render_layout_native(...)` |
| `trim` | `trim(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := trim(...)` |
| `trim_start` | `trim_start(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := trim_start(...)` |
| `trim_end` | `trim_end(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := trim_end(...)` |
| `contains` | `contains(value, needle)` | exact 2 | string: int 0/1; array/dictionary: bool | Strings and dictionaries require a string needle; arrays accept any item. Value::Error on invalid args/types. Static inference follows the first argument. Use the global function; string method syntax is unsupported at runtime. | `none` | `absent := contains("email", "x") == 0` |
| `replace_str` | `replace_str(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := replace_str(...)` |
| `replace` | `replace(value, from, to)` | exact 3 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := replace(...)` |
| `split` | `split(value, delimiter)` | exact 2 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := split(...)` |
| `join` | `join(values, separator)` | exact 2 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := join(...)` |
| `ssg_render_pages` | `ssg_render_pages(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := ssg_render_pages(...)` |
| `ssg_build_output_paths` | `ssg_build_output_paths(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation or when the requested count exceeds the generated-sequence limit; capability-denied when gated. | `none` | `result := ssg_build_output_paths(...)` |
| `ssg_render_and_write_pages` | `ssg_render_and_write_pages(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := ssg_render_and_write_pages(...)` |
| `ssg_read_render_and_write_pages` | `ssg_read_render_and_write_pages(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write`, `filesystem-read` | `result := ssg_read_render_and_write_pages(...)` |
| `starts_with` | `starts_with(value, prefix)` | exact 2 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := starts_with(...)` |
| `ends_with` | `ends_with(value, suffix)` | exact 2 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := ends_with(...)` |
| `pad_left` | `pad_left(value: string, width: number, pad_char: string) -> string` | exact 3 | string | Value::Error on non-string arguments, negative/non-finite width, or generated-output limit. Empty `pad_char` uses a space; only its first character is used. | `none` | `result := pad_left("kujo", 6, "0")` |
| `pad_right` | `pad_right(value: string, width: number, pad_char: string) -> string` | exact 3 | string | Same contract as `pad_left`; padding counts Unicode characters. | `none` | `result := pad_right("kujo", 6, ".")` |
| `pad_start` | `pad_start(value: string, width: number, pad_char: string) -> string` | exact 3 | string | Alias of `pad_left`; same errors and Unicode-character width. | `none` | `result := pad_start("kujo", 6, "0")` |
| `pad_end` | `pad_end(value: string, width: number, pad_char: string) -> string` | exact 3 | string | Alias of `pad_right`; same errors and Unicode-character width. | `none` | `result := pad_end("kujo", 6, ".")` |
| `lines` | `lines(value: string) -> array` | handler-defined | array of strings | Splits on LF and CRLF. A lone carriage return stays in its line. A terminal line break adds no final empty element. | `none` | `lines("one\ntwo")` |
| `words` | `words(value: string) -> array` | handler-defined | array of strings | Splits on runs of Unicode whitespace and omits empty elements. | `none` | `words("one  two")` |
| `str_reverse` | `str_reverse(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := str_reverse(...)` |
| `slugify` | `slugify(value: string) -> string` | handler-defined | string | Value::Error when the argument is not a string. Lowercases, keeps Unicode alphanumerics, maps whitespace and underscores to hyphens, removes other punctuation, halves runs of hyphens rounding up, and trims edge hyphens. | `none` | `result := slugify("Release Candidate 1")` |
| `truncate` | `truncate(value, length, suffix)` | handler-defined | string | Counts Unicode scalar values. Returns the original text when it fits. Otherwise appends the full suffix after shortening the prefix to fit the remaining length, or returns the suffix alone when it consumes the available length. | `none` | `result := truncate(...)` |
| `to_camel_case` | `to_camel_case(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := to_camel_case(...)` |
| `to_snake_case` | `to_snake_case(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := to_snake_case(...)` |
| `to_kebab_case` | `to_kebab_case(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := to_kebab_case(...)` |
| `index_of` | `index_of(value, needle)` | exact 2 | dynamic (Value) | Searches strings, arrays, or raw bytes; returns the zero-based index or `-1`. Both operands must be bytes for byte search. Value::Error on invalid args/types/operation. | `none` | `result := index_of(...)` |
| `bytes_is_ascii` | `bytes_is_ascii(value)` | exact 1 | bytes | Returns true only when every octet is in the inclusive 0–127 range. | `none` | `safe := bytes_is_ascii(payload)` |
| `repeat` | `repeat(value, count)` | exact 2 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := repeat(...)` |
| `char_at` | `char_at(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := char_at(...)` |
| `is_empty` | `is_empty(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := is_empty(...)` |
| `count_chars` | `count_chars(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := count_chars(...)` |
| `push` | `push(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := push(...)` |
| `append` | `append(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := append(...)` |
| `pop` | `pop(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := pop(...)` |
| `insert` | `insert(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := insert(...)` |
| `remove` | `remove(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := remove(...)` |
| `remove_at` | `remove_at(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := remove_at(...)` |
| `clear` | `clear(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := clear(...)` |
| `slice` | `slice(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := slice(...)` |
| `concat` | `concat(left, right)` | exact 2 | array or bytes | Concatenates two arrays or two raw-byte values of the same kind; mixed or invalid inputs return `Value::Error`. | `none` | `payload := concat(bytes([0]), bytes([255]))` |
| `map` | `map(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := map(...)` |
| `filter` | `filter(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := filter(...)` |
| `reduce` | `reduce(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := reduce(...)` |
| `find` | `find(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := find(...)` |
| `sort_by` | `sort_by(items, comparator)` | exact 2 | array | Invalid arguments or comparator result; callback errors propagate. | `none` | `sort_by(items, compare)` |
| `sort` | `sort(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := sort(...)` |
| `reverse` | `reverse(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := reverse(...)` |
| `unique` | `unique(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := unique(...)` |
| `sum` | `sum(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := sum(...)` |
| `any` | `any(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := any(...)` |
| `all` | `all(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := all(...)` |
| `chunk` | `chunk(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := chunk(...)` |
| `flatten` | `flatten(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := flatten(...)` |
| `zip` | `zip(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := zip(...)` |
| `enumerate` | `enumerate(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := enumerate(...)` |
| `take` | `take(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := take(...)` |
| `skip` | `skip(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := skip(...)` |
| `windows` | `windows(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := windows(...)` |
| `range` | `range(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := range(...)` |
| `format` | `format(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := format(...)` |
| `keys` | `keys(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := keys(...)` |
| `values` | `values(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := values(...)` |
| `items` | `items(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := items(...)` |
| `has_key` | `has_key(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := has_key(...)` |
| `get` | `get(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := get(...)` |
| `merge` | `merge(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := merge(...)` |
| `invert` | `invert(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := invert(...)` |
| `update` | `update(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := update(...)` |
| `get_default` | `get_default(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := get_default(...)` |
| `read_stdin` | `read_stdin(max_bytes)` | exact 1 | string | Error on invalid limit, overflow, I/O, or invalid UTF-8. | `none` | `request := read_stdin(1048576)` |
| `input` | `input(prompt?)` | 0..=1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := input(...)` |
| `parse_int` | `parse_int(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := parse_int(...)` |
| `parse_float` | `parse_float(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := parse_float(...)` |
| `to_int` | `to_int(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := to_int(...)` |
| `to_float` | `to_float(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := to_float(...)` |
| `to_string` | `to_string(value) -> string` | handler-defined | string | Formats runtime values for display. Dictionary string keys appear in lexical order and secrets display as `***`. Use `to_json` for JSON output. | `none` | `result := to_string([1, 2])` |
| `str` | `str(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := str(...)` |
| `secret` | `secret(value)` | exact 1 | secret | Value::Error when `value` is not a string. | `none` | `api_key := secret("sk-local")` |
| `reveal` | `reveal(secret)` | exact 1 | string | Value::Error when the argument is not a secret. | `none` | `plain := reveal(api_key)` |
| `to_bool` | `to_bool(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := to_bool(...)` |
| `bytes` | `bytes(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := bytes(...)` |
| `byte_length` | `byte_length(value)` | exact 1 | int | String UTF-8 byte length or bytes length in constant time without allocation; rejects other types. | `none` | `byte_length("é") == 2` |
| `dict` | `dict()` | exact 0 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := dict(...)` |
| `array` | `array(...)` | variadic (0+) | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := array(...)` |
| `error` | `error(message)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := error(...)` |
| `type` | `type(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := type(...)` |
| `type_of` | `type_of(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := type_of(...)` |
| `is_truthy` | `is_truthy(value)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := is_truthy(...)` |
| `is_int` | `is_int(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := is_int(...)` |
| `is_float` | `is_float(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := is_float(...)` |
| `is_string` | `is_string(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := is_string(...)` |
| `is_secret` | `is_secret(value)` | exact 1 | bool | Value::Error on invalid arity. | `none` | `is_key := is_secret(api_key)` |
| `is_bool` | `is_bool(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := is_bool(...)` |
| `is_array` | `is_array(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := is_array(...)` |
| `is_dict` | `is_dict(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := is_dict(...)` |
| `is_null` | `is_null(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := is_null(...)` |
| `is_function` | `is_function(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := is_function(...)` |
| `assert` | `assert(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := assert(...)` |
| `debug` | `debug(...)` | variadic (0+) | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := debug(...)` |
| `read_file` | `read_file(...)` | handler-defined | dynamic (Value) | Reads a regular file up to 8 MiB. Returns an error on invalid arguments or read failure. | `filesystem-read` | `result := read_file(...)` |
| `read_file_lossy` | `read_file_lossy(path)` | exact 1 | dynamic (Value) | Reads a regular file up to 8 MiB. Returns an error on invalid arguments or read failure. | `filesystem-read` | `result := read_file_lossy(...)` |
| `read_file_beneath` | `read_file_beneath(root, relative_path, max_bytes)` | exact 3 | string | Rejects invalid relative paths, symlink/reparse traversal, non-regular files, oversized reads, and invalid UTF-8; capability-denied when gated. | `filesystem-read` | `text := read_file_beneath("trusted", "docs/note.txt", 1048576)` |
| `list_dir_beneath` | `list_dir_beneath(root, relative_directory, after, suffix, limit, max_entries)` | exact 6 | dict | Returns bounded names, next_cursor, truncated and scanned; rejects symlink/reparse traversal, invalid paths/UTF-8, limits outside 1..1000 and scan ceilings outside 1..100000, or exceeding the scan ceiling. | `filesystem-read` | `page := list_dir_beneath(".", "records", "", ".json", 100, 100000)` |
| `digest_file_beneath` | `digest_file_beneath(root, relative_path, max_bytes)` | exact 3 | dict | Same no-follow regular-file boundary as rooted readers; limit 1..=67108864; fails on overflow. | `filesystem-read` | `digest := digest_file_beneath("trusted", "article.pdf", 67108864)` |
| `read_binary_file_beneath` | `read_binary_file_beneath(root, relative_path, max_bytes)` | exact 3 | bytes | Rejects invalid relative paths, symlink/reparse traversal, non-regular files, and oversized reads; capability-denied when gated. | `filesystem-read` | `blob := read_binary_file_beneath("trusted", "docs/file.pdf", 5000000)` |
| `read_binary_prefix_beneath` | `read_binary_prefix_beneath(root, relative_path, max_bytes)` | exact 3 | bytes | Reads at most the caller's nonnegative `max_bytes` from one rooted regular-file handle (including large files); permits confined relative symlinks where supported but rejects Windows junction traversal. Requires a stable trusted root path and `filesystem-read`. | `filesystem-read` | `prefix := read_binary_prefix_beneath("trusted", "src/main.kujo", 2000000)` |
| `write_file` | `write_file(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := write_file(...)` |
| `sync_directory_beneath` | `sync_directory_beneath(root, relative_directory)` | exact 2 | bool | Error on unsupported platform, rejected path or unconfirmed directory sync. | `filesystem-write` | `sync_directory_beneath(".", "state")` |
| `write_file_atomic_beneath` | `write_file_atomic_beneath(root, relative_path, content_or_bytes, overwrite?)` | 3..=4 | bool | Value::Error on invalid paths, limits, symlinks, or publication failure; default no-overwrite. | `filesystem-write` | `write_file_atomic_beneath(".", "state.json", payload, true)` |
| `write_file_atomic` | `write_file_atomic(path, content_or_bytes, overwrite?)` | 2..=3 | bool | Value::Error on invalid args/types/operation, size-limit violations, or atomic finalization failures; defaults to no-overwrite. | `filesystem-write` | `ok := write_file_atomic("state.json", payload, true)` |
| `append_file` | `append_file(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := append_file(...)` |
| `file_exists` | `file_exists(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := file_exists(...)` |
| `read_lines` | `read_lines(...)` | handler-defined | dynamic (Value) | Reads a regular file up to 8 MiB. Returns an error on invalid arguments or read failure. | `filesystem-read` | `result := read_lines(...)` |
| `jsonl_query` | `jsonl_query(path, options)` | exact 2 | array | Streams JSONL with bounded `max_rows`, optional dotted-field equality filtering, and optional constant-memory nested joins. Join options `join_path`, `left_field`, and `right_field` must be supplied together. Lines are capped at 1 MiB and invalid records fail closed. | `filesystem-read` | `rows := jsonl_query("evidence.jsonl", {"filter_field": "provider", "filter_equals": "crux", "max_rows": 100})` |
| `list_dir` | `list_dir(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := list_dir(...)` |
| `list_dir_page` | `list_dir_page(path, after, limit, suffix)` | exact 4 | dictionary | UTF-8 filenames greater than exclusive filename cursor, filtered by suffix, sorted lexically. Limit 1..10000. Returns entries, next_after, truncated, examined_entries and buffered_entries. Scans the directory with at most limit+1 retained names; no snapshot across calls. Entry errors fail closed. | `filesystem-read` | `page := list_dir_page("records", "", 100, ".json")` |
| `create_dir` | `create_dir(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := create_dir(...)` |
| `file_size` | `file_size(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := file_size(...)` |
| `delete_file` | `delete_file(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-delete` | `result := delete_file(...)` |
| `rename_file` | `rename_file(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := rename_file(...)` |
| `publish_file_noreplace` | `publish_file_noreplace(source_path, destination_path)` | exact 2 | dictionary receipt | Atomically hard-links a regular single-link source at an absent same-filesystem destination, removes the source, syncs affected directories, and verifies retained identity. It never replaces an existing destination. A returned receipt always has `published=true`; callers must require `verified=true` and reconcile any false durability fact. | `filesystem-write`, `filesystem-delete` | `receipt := publish_file_noreplace("private-spool/body", "blobs/message.body")` |
| `copy_file` | `copy_file(...)` | handler-defined | dynamic (Value) | Copies a regular file and preserves its permissions. Rejects an identical destination, including a hard link or symlink to the source, before truncation. Distinct destinations are overwritten in place. | `filesystem-write`, `filesystem-read` | `result := copy_file(...)` |
| `read_binary_file` | `read_binary_file(...)` | handler-defined | dynamic (Value) | Reads a regular file up to 8 MiB. Returns an error on invalid arguments or read failure. | `filesystem-read` | `result := read_binary_file(...)` |
| `write_binary_file` | `write_binary_file(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := write_binary_file(...)` |
| `io_read_bytes` | `io_read_bytes(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := io_read_bytes(...)` |
| `io_write_bytes` | `io_write_bytes(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := io_write_bytes(...)` |
| `io_append_bytes` | `io_append_bytes(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := io_append_bytes(...)` |
| `io_read_at` | `io_read_at(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := io_read_at(...)` |
| `io_write_at` | `io_write_at(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := io_write_at(...)` |
| `io_seek_read` | `io_seek_read(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := io_seek_read(...)` |
| `io_entry` | `io_entry(path, follow, children)` | handler-defined | dict | Path, metadata or directory budget error. | `filesystem-read` | `io_entry(".", false, true)` |
| `stream_input` | `stream_input(path)` | exact 1 | int | Invalid arguments, limits or host error. See runtime foundations. | `filesystem-read` | `stream_input("input")` |
| `stream_output` | `stream_output(path,append)` | exact 2 | int | Invalid arguments, limits or host error. See runtime foundations. | `filesystem-write` | `stream_output("out",false)` |
| `stream_standard` | `stream_standard(name)` | exact 1 | int | Invalid arguments, limits or host error. See runtime foundations. | `none` | `stream_standard("stdin")` |
| `stream_read` | `stream_read(id,limit,delimiter)` | exact 3 | bytes/null | Invalid arguments, limits or host error. See runtime foundations. | `none` | `stream_read(h,4096,10)` |
| `stream_write` | `stream_write(id,data)` | exact 2 | null | Invalid arguments, limits or host error. See runtime foundations. | `none` | `stream_write(h,"ok")` |
| `stream_seek` | `stream_seek(id,offset)` | exact 2 | null | Invalid arguments, limits or host error. See runtime foundations. | `none` | `stream_seek(h,0)` |
| `stream_flush` | `stream_flush(id)` | exact 1 | null | Invalid arguments, limits or host error. See runtime foundations. | `none` | `stream_flush(h)` |
| `stream_close` | `stream_close(id)` | exact 1 | null | Invalid arguments, limits or host error. See runtime foundations. | `none` | `stream_close(h)` |
| `path_normalize` | `path_normalize(path)` | exact 1 | string | Invalid arguments, limits or host error. See runtime foundations. | `none` | `path_normalize("a/../b")` |
| `path_relative` | `path_relative(path,base)` | exact 2 | string | Invalid arguments, limits or host error. See runtime foundations. | `none` | `path_relative("a/b","a")` |
| `glob_match` | `glob_match(pattern,path)` | exact 2 | bool | Invalid arguments, limits or host error. See runtime foundations. | `none` | `glob_match("*.txt","x.txt")` |
| `tree_list` | `tree_list(root)` | exact 1 | array | Invalid arguments, limits or host error. See runtime foundations. | `filesystem-read` | `tree_list(".")` |
| `tree_copy` | `tree_copy(source,dest)` | exact 2 | int | Invalid arguments, limits or host error. See runtime foundations. | `filesystem-read`, `filesystem-write` | `tree_copy("a","b")` |
| `watch_start` | `watch_start(root)` | exact 1 | int | Invalid arguments, limits or host error. See runtime foundations. | `filesystem-read` | `watch_start(".")` |
| `watch_poll` | `watch_poll(id)` | exact 1 | array | Invalid arguments, limits or host error. See runtime foundations. | `filesystem-read` | `watch_poll(w)` |
| `watch_cancel` | `watch_cancel(id)` | exact 1 | null | Invalid arguments, limits or host error. See runtime foundations. | `filesystem-read` | `watch_cancel(w)` |
| `child_start` | `child_start(argv)` | exact 1 | int | Invalid arguments, limits or host error. See runtime foundations. | `process-exec` | `child_start(["kujo","--version"])` |
| `child_write` | `child_write(id,data)` | exact 2 | bool | Invalid arguments, limits or host error. See runtime foundations. | `process-exec` | `child_write(h,"ok")` |
| `child_eof` | `child_eof(id)` | exact 1 | null | Invalid arguments, limits or host error. See runtime foundations. | `process-exec` | `child_eof(h)` |
| `child_read` | `child_read(id,pipe)` | exact 2 | bytes/null | Invalid arguments, limits or host error. See runtime foundations. | `process-exec` | `child_read(h,"stdout")` |
| `child_wait` | `child_wait(id,timeout_ms)` | exact 2 | int/null | Invalid arguments, limits or host error. See runtime foundations. | `process-exec` | `child_wait(h,1000)` |
| `child_cancel` | `child_cancel(id)` | exact 1 | null | Invalid arguments, limits or host error. See runtime foundations. | `process-exec` | `child_cancel(h)` |
| `terminal_is_tty` | `terminal_is_tty(name)` | exact 1 | bool | Invalid arguments, limits or host error. See runtime foundations. | `env-read` | `terminal_is_tty("stdin")` |
| `terminal_size` | `terminal_size()` | exact 0 | array/null | Invalid arguments, limits or host error. See runtime foundations. | `env-read` | `terminal_size()` |
| `terminal_key` | `terminal_key(timeout_ms)` | exact 1 | array/null | Invalid arguments, limits or host error. See runtime foundations. | `env-read`, `clock` | `terminal_key(1000)` |
| `io_emit` | `io_emit(data)` | handler-defined | null | Invalid string or bytes, write failure or over 8 MiB. | `none` | `io_emit("ok")` |
| `io_record_fold` | `io_record_fold(path, separator, initial, callback)` | handler-defined | dynamic (Value) | Invalid record, over 8 MiB, callback or I/O error. File operands require filesystem-read. | `none` | `io_record_fold(null, "json", 0, count_record)` |
| `io_file_metadata` | `io_file_metadata(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := io_file_metadata(...)` |
| `io_set_permissions` | `io_set_permissions(path, mode)` | exact 2 | dictionary | Fails closed off Unix; rejects special bits; returns the requested and handle-verified actual POSIX mode. | `filesystem-write` | `receipt := io_set_permissions("private.pem", 384)` |
| `io_write_private_file` | `io_write_private_file(path, content, mode)` | exact 3 | dictionary | Creates a same-directory temporary file with the restrictive mode at creation, verifies the same handle, syncs, and atomically publishes without overwrite. | `filesystem-write` | `receipt := io_write_private_file("private.pem", pem, 384)` |
| `io_private_spool_open` | `io_private_spool_open(path, max_bytes, mode)` | exact 3 | private spool | Opens a single-use same-directory private spool, creates its temporary file with the requested restrictive mode, rejects group/other-writable parent directories, and enforces a 1 GiB absolute maximum. The destination remains absent until finish. | `filesystem-write` | `spool := io_private_spool_open("message.eml", 26214400, 384)` |
| `io_private_spool_write` | `io_private_spool_write(spool, content)` | exact 2 | dictionary | Appends string or bytes through the retained file handle, rejects the write before crossing `max_bytes`, and returns written/remaining byte counts. | `filesystem-write` | `progress := io_private_spool_write(spool, chunk)` |
| `io_private_spool_write_file_range` | `io_private_spool_write_file_range(spool, path, offset, count, mode)` | exact 5 | dictionary | Streams an exact range from a non-symlink regular file through a fixed 64 KiB buffer into a private spool. Modes are `raw`, newline-normalizing `crlf`, MIME-safe `base64-crlf` with 76-column lines, and newline-normalizing `smtp-dot-stuff-crlf`, which also guarantees the DATA content ends in CRLF. Input is capped at 64 MiB per call and output remains subject to the spool's total bound. | `filesystem-write`, `filesystem-read` | `progress := io_private_spool_write_file_range(spool, "body.bin", 0, size, "base64-crlf")` |
| `io_private_spool_finish` | `io_private_spool_finish(spool)` | exact 1 | dictionary | Syncs and verifies the retained handle, publishes without overwriting an existing destination, and returns path, mode, byte count, incremental SHA-256, and explicit `published`, `temporary_removed`, `directory_synced`, and aggregate `verified` facts. Once `published` is true, post-publication cleanup/durability failure is reported in the receipt rather than as an ambiguous error. The handle is then closed. | `filesystem-write` | `receipt := io_private_spool_finish(spool)` |
| `io_private_spool_abort` | `io_private_spool_abort(spool)` | exact 1 | bool | Closes and removes an unpublished spool. Dropping the last unfinished handle also removes its temporary file during normal shutdown. | `filesystem-write` | `removed := io_private_spool_abort(spool)` |
| `io_truncate` | `io_truncate(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := io_truncate(...)` |
| `io_copy_range` | `io_copy_range(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write`, `filesystem-read` | `result := io_copy_range(...)` |
| `parse_json` | `parse_json(json_string)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation, oversized input (>8,388,608 bytes), excessive nesting (>64), invalid JSON parse, or capability-denied when gated. | `none` | `result := parse_json("{\"ok\":true}")` |
| `parse_xml_bounded` | `parse_xml_bounded(xml, options)` | exact 2 | dictionary | Value::Error on invalid args/types/options, malformed or unsupported XML, denied DTD/non-predefined entity content, namespace errors, duplicate expanded attributes, or resource-limit violations. | `none` | `result := parse_xml_bounded("<root/>", {})` |
| `to_json` | `to_json(value)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation, unsupported value conversion, non-finite float serialization, or capability-denied when gated. | `none` | `result := to_json({"ok": true})` |
| `to_json_pretty` | `to_json_pretty(value)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation, unsupported value conversion, non-finite float serialization, or capability-denied when gated. | `none` | `result := to_json_pretty({"ok": true})` |
| `json_schema_validate` | `json_schema_validate(value, schema)` | exact 2 | dict | Value::Error on invalid args/types, malformed or unsupported schema keywords, invalid regex patterns, unsupported `$ref`, or resource-limit violations. Integer bounds are compared without converting them through floating point. Otherwise returns `{valid, errors}` with JSON-pointer-like paths. | `none` | `result := json_schema_validate({"name":"Kujo"}, {"type":"object","required":["name"]})` |
| `parse_toml` | `parse_toml(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := parse_toml(...)` |
| `to_toml` | `to_toml(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := to_toml(...)` |
| `parse_yaml` | `parse_yaml(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := parse_yaml(...)` |
| `to_yaml` | `to_yaml(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := to_yaml(...)` |
| `utf8_encode` | `utf8_encode(text)` | exact 1 | bytes | Requires a string. | `none` | `utf8_encode("é")` |
| `utf8_decode` | `utf8_decode(data)` | exact 1 | string | Requires bytes containing valid UTF-8. | `none` | `utf8_decode(bytes([65]))` |
| `format_fixed` | `format_fixed(value, precision)` | exact 2 | string | Invalid type, non-finite value, precision outside 0–100. | `none` | `format_fixed(1.25, 7)` |
| `wrapping_add` | `wrapping_add(left, right)` | exact 2 | integer | Non-integer arguments. | `none` | `wrapping_add(1, 2)` |
| `wrapping_sub` | `wrapping_sub(left, right)` | exact 2 | integer | Non-integer arguments. | `none` | `wrapping_sub(1, 2)` |
| `wrapping_mul` | `wrapping_mul(left, right)` | exact 2 | integer | Non-integer arguments. | `none` | `wrapping_mul(2, 3)` |
| `parse_csv_rows` | `parse_csv_rows(text)` | exact 1 | array of string arrays | Invalid type, quoting, width, or resource limit. | `none` | `parse_csv_rows("1,2")` |
| `parse_csv` | `parse_csv(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := parse_csv(...)` |
| `to_csv` | `to_csv(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := to_csv(...)` |
| `encode_base64` | `encode_base64(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := encode_base64(...)` |
| `decode_base64` | `decode_base64(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := decode_base64(...)` |
| `decode_base64_utf8` | `decode_base64_utf8(text)` | exact 1 | string | Error on malformed base64 or invalid UTF-8. | `none` | `text := decode_base64_utf8(encoded)` |
| `decode_charset` | `decode_charset(bytes, charset, max_output_bytes)` | exact 3 | string | Error on invalid/unsupported labels, malformed byte sequences, input over 64 MiB, or output beyond the explicit 1..64 MiB bound. Strictly decodes UTF-8, US-ASCII, ISO-8859-1 and supported registered legacy encodings without replacement. | `none` | `text := decode_charset(raw, "iso-8859-1", 1024)` |
| `encode_uri_component` | `encode_uri_component(...)` | handler-defined | string | Value::Error on invalid args/types. | `none` | `part := encode_uri_component("café & tea")` |
| `decode_uri_component` | `decode_uri_component(...)` | handler-defined | string | Value::Error on malformed escapes, invalid UTF-8, or invalid args/types. | `none` | `text := decode_uri_component("caf%C3%A9")` |
| `random` | `random(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `random` | `result := random(...)` |
| `random_int` | `random_int(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `random` | `result := random_int(...)` |
| `random_choice` | `random_choice(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `random` | `result := random_choice(...)` |
| `uuid_v4` | `uuid_v4(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `random` | `result := uuid_v4(...)` |
| `random_id` | `random_id(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `random` | `result := random_id(...)` |
| `secure_random_token` | `secure_random_token(byte_length: int) -> Secret` | exact 1 | Secret | Generates 16–128 bytes with the operating-system CSPRNG, encodes them as unpadded base64url, and is never affected by `set_random_seed`. The returned value is redacted until explicitly passed to `reveal`; entropy failures fail closed. | `random` | `token := secure_random_token(32)` |
| `set_random_seed` | `set_random_seed(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `random` | `result := set_random_seed(...)` |
| `clear_random_seed` | `clear_random_seed(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `random` | `result := clear_random_seed(...)` |
| `now` | `now() -> float` | handler-defined | float | Capability-denied when clock access is restricted. Unix seconds, fractional. | `clock` | `result := now()` |
| `now_utc` | `now_utc() -> string` | handler-defined | string | Capability-denied when clock access is restricted. ISO-8601 UTC in `YYYY-MM-DDTHH:mm:ssZ` form. | `clock` | `result := now_utc()` |
| `now_unix` | `now_unix() -> int` | handler-defined | int | Capability-denied when clock access is restricted. Unix seconds. | `clock` | `result := now_unix()` |
| `now_utc_seconds` | `now_utc_seconds() -> int` | handler-defined | int | Alias of `now_unix`; same capability and units. | `clock` | `result := now_utc_seconds()` |
| `current_timestamp` | `current_timestamp() -> int` | handler-defined | int | Capability-denied when clock access is restricted. Unix milliseconds. | `clock` | `result := current_timestamp()` |
| `time` | `time(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `clock` | `result := time(...)` |
| `performance_now` | `performance_now() -> float` | handler-defined | float | Monotonic milliseconds from the process-local origin shared by time_us and time_ns. | `clock` | `result := performance_now()` |
| `time_us` | `time_us() -> float` | handler-defined | float | Whole monotonic microseconds from the same origin as performance_now. | `clock` | `result := time_us()` |
| `time_ns` | `time_ns() -> float` | handler-defined | float | Whole monotonic nanoseconds from the same origin as performance_now. | `clock` | `result := time_ns()` |
| `format_duration` | `format_duration(milliseconds: number) -> string` | handler-defined | string | Chooses seconds, milliseconds, microseconds, or nanoseconds by absolute magnitude and preserves the sign of finite inputs. | `clock` | `result := format_duration(-1250)` |
| `elapsed` | `elapsed(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `clock` | `result := elapsed(...)` |
| `format_date` | `format_date(timestamp: number, format: string) -> string` | handler-defined | string | Value::Error on wrong arity/types; invalid or out-of-range timestamps return an error string. Input is Unix seconds and fractional seconds are truncated. | `clock` | `result := format_date(now_unix(), "YYYY-MM-DD")` |
| `format_date_tz` | `format_date_tz(timestamp: number, format: string, timezone: string) -> string` | exact 3 | string | Value::ErrorObject for invalid timestamps or IANA time-zone identifiers. Applies daylight-saving transitions. | `clock` | `local := format_date_tz(now_unix(), "YYYY-MM-DD HH:mm", "America/Detroit")` |
| `parse_date` | `parse_date(date: string, format: string) -> float` | handler-defined | float | Value::ErrorObject for invalid dates or unsupported formats; only `YYYY-MM-DD` is supported. Returns Unix seconds. | `clock` | `result := parse_date("1970-01-01", "YYYY-MM-DD")` |
| `parse_datetime` | `parse_datetime(value: string) -> float` | exact 1 | float | Value::ErrorObject unless the value is a valid RFC 3339 timestamp with an offset. Returns Unix seconds. | `clock` | `seconds := parse_datetime("2026-09-16T09:30:00-04:00")` |
| `env` | `env(name: string) -> string` | handler-defined | string | Missing variables return `""`; wrong argument shape returns `Value::Error`; restricted runs require `env-read`. | `env-read` | `result := env("HOME")` |
| `env_or` | `env_or(name: string, default: string) -> string` | handler-defined | string | Uses the default only when the variable is absent; both arguments must be strings; restricted runs require `env-read`. | `env-read` | `result := env_or("MODE", "dev")` |
| `env_int` | `env_int(name: string, default?: int) -> int` | handler-defined | int | Without a default, returns `Value::ErrorObject` when missing or not a valid integer; with a default, returns it for missing or invalid values. Restricted runs require `env-read`. | `env-read` | `result := env_int("PORT", 8080)` |
| `env_float` | `env_float(name: string, default?: number) -> float` | handler-defined | float | Without a default, returns `Value::ErrorObject` when missing or not a valid float; with a default, returns it for missing or invalid values. Restricted runs require `env-read`. | `env-read` | `result := env_float("TIMEOUT", 1.5)` |
| `env_bool` | `env_bool(name: string, default?: bool) -> bool` | handler-defined | bool | Without a default, returns `Value::ErrorObject` when missing or invalid; with a default, returns it for missing or invalid values. Boolean text accepts `true/1/yes/on` or `false/0/no/off` case-insensitively. Restricted runs require `env-read`. | `env-read` | `result := env_bool("ENABLED", false)` |
| `env_required` | `env_required(name: string) -> string` | handler-defined | string | `Value::ErrorObject` when absent; an explicitly set empty value is returned; restricted runs require `env-read`. | `env-read` | `result := env_required("TOKEN")` |
| `kv_set` | `kv_set(key, value)` | handler-defined | bool | Saves a string pair in a local JSON store (8 MiB limit). Updates are serialized and published atomically. | `filesystem-write` | `result := kv_set("key", "value")` |
| `kv_get` | `kv_get(key)` | handler-defined | string or null | Reads a complete snapshot of the local JSON store (8 MiB limit). Missing keys return null. | `filesystem-read` | `result := kv_get("key")` |
| `env_set` | `env_set(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `env-write` | `result := env_set(...)` |
| `env_list` | `env_list(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `env-read` | `result := env_list(...)` |
| `args` | `args(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := args(...)` |
| `arg_parser` | `arg_parser(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := arg_parser(...)` |
| `exit` | `exit(code?)` | 0..=1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := exit(...)` |
| `sleep` | `sleep(milliseconds: number) -> int` | handler-defined | int | Blocks the current thread for the given number of whole milliseconds and returns 0. Rejects negative, non-finite, and out-of-range values. | `clock` | `result := sleep(25)` |
| `execute` | `execute(command: string, options?: dict) -> string` | handler-defined | string | Runtime error on non-zero exit, timeout, output truncation, invalid command/options, or wrong types; rejects empty/newline/NUL shell text. | `shell-exec` | `result := execute("echo hi", {"timeout_ms": 1000})` |
| `execute_status` | `execute_status(command: string, options?: dict) -> ProcessResult` | handler-defined | `ProcessResult` | Runtime error on invalid command/options or spawn/wait/read failure; rejects empty/newline/NUL shell text. | `shell-exec` | `result := execute_status("echo hi")` |
| `os_getcwd` | `os_getcwd(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := os_getcwd(...)` |
| `os_chdir` | `os_chdir(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := os_chdir(...)` |
| `os_rmdir` | `os_rmdir(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-delete` | `result := os_rmdir(...)` |
| `os_environ` | `os_environ(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `env-read` | `result := os_environ(...)` |
| `join_path` | `join_path(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := join_path(...)` |
| `dirname` | `dirname(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := dirname(...)` |
| `basename` | `basename(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := basename(...)` |
| `path_exists` | `path_exists(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := path_exists(...)` |
| `path_join` | `path_join(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := path_join(...)` |
| `path_is_absolute` | `path_is_absolute(path)` | handler-defined | bool | Value::Error on invalid arity/type. | `none` | `path_is_absolute("/tmp/file")` |
| `path_absolute` | `path_absolute(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := path_absolute(...)` |
| `path_is_dir` | `path_is_dir(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := path_is_dir(...)` |
| `path_is_file` | `path_is_file(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := path_is_file(...)` |
| `path_is_symlink` | `path_is_symlink(...)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := path_is_symlink(...)` |
| `path_extension` | `path_extension(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := path_extension(...)` |
| `regex_match` | `regex_match(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := regex_match(...)` |
| `regex_find_all` | `regex_find_all(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := regex_find_all(...)` |
| `regex_replace_with` | `regex_replace_with(text, pattern, callback)` | exact 3 | string | Invalid pattern, callback, return type, or resource limit; callback errors propagate. | `none` | `regex_replace_with("abc", "b", replacement)` |
| `search_compile` | `search_compile(patterns, options)` | exact 2 | pattern dictionary | Invalid pattern, options, or compilation limit. | `none` | `search_compile("TODO", {})` |
| `search_scan` | `search_scan(input, pattern, options, visitor)` | exact 4 | statistics dictionary | Invalid input or options, budget, or visitor error. | `none` | `search_scan("TODO", pattern, {}, visit)` |
| `search_scan_file` | `search_scan_file(path, pattern, options, visitor)` | exact 4 | statistics dictionary | Invalid input, file or visitor error, or budget. | `filesystem-read` | `search_scan_file("notes.txt", pattern, {}, visit)` |
| `search_scan_files` | `search_scan_files(roots, pattern, walk_options, scan_options, visitor)` | exact 5 | statistics dictionary | Invalid input, file or visitor error, or budget. | `filesystem-read` | `search_scan_files(["src"], pattern, {}, {}, visit)` |
| `search_scan_stdin` | `search_scan_stdin(pattern, options, visitor)` | exact 3 | statistics dictionary | Invalid options, input or visitor error, or budget. | `none` | `search_scan_stdin(pattern, {}, visit)` |
| `search_walk` | `search_walk(roots, options, visitor)` | exact 3 | statistics dictionary | Invalid paths or options, visitor error, or budget. | `filesystem-read` | `search_walk(["."], {}, visit)` |
| `find_open` | `find_open(roots, options)` | exact 2 | cursor or diagnostic | Invalid discovery options or roots. | `filesystem-read` | `find_open(["."], {})` |
| `find_next` | `find_next(cursor)` | exact 1 | entry, diagnostic, or null | Traversal, cancellation, or budget diagnostics. | `filesystem-read` | `find_next(cursor)` |
| `find_close` | `find_close(cursor)` | exact 1 | null | Invalid cursor. | `none` | `find_close(cursor)` |
| `find_visit` | `find_visit(roots, options, callback)` | exact 3 | statistics or diagnostic | A visitor may propagate an error. | `filesystem-read` | `find_visit(["."], {}, callback)` |
| `find_collect` | `find_collect(roots, options, limit)` | exact 3 | events and truncation, or diagnostic | Count limit must be 1–10,000. | `filesystem-read` | `find_collect(["."], {}, 100)` |
| `regex_count` | `regex_count(text, pattern)` | exact 2 | integer | Invalid pattern or non-string arguments raise errors. Counts non-overlapping matches without allocating matched strings. | `none` | `regex_count("a12 b34", "[0-9]+")` |
| `regex_replace` | `regex_replace(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := regex_replace(...)` |
| `regex_split` | `regex_split(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := regex_split(...)` |
| `pdf_render_html` | `pdf_render_html(html: string, options: dict, assets: dict) -> dict` | exact 3 | dictionary | Canonicalizes and renders the strict profile in `docs/PDF_RENDERING.md` entirely in-process. Returns a receipt containing `pdf_bytes`, SHA-256 digests, page geometry/count, renderer versions, deterministic warning codes, and duration. Input cannot access the network or filesystem. Tables can opt into deterministic header repetition with bounded `data-repeat-header-every`. | `none` | `receipt := pdf_render_html("<h1>Estimate</h1>", {"page_size":"Letter"}, {})` |
| `pdf_render_html_to_file` | `pdf_render_html_to_file(html: string, options: dict, assets: dict, destination: string) -> dict` | exact 4 | dictionary | Uses the same renderer, then atomically publishes a mode-0600 file without overwriting. Destination must be absolute and its parent must exist. | `filesystem-write` | `receipt := pdf_render_html_to_file(html, {}, {}, "/private/quotes/Q-1007.pdf")` |
| `http_get` | `http_get(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := http_get(...)` |
| `http_request` | `http_request(request)` or `http_request(url, options, on_stream_event?)` | 1..=3 | `Result<dictionary-or-HttpResponse, string>` | Buffered by default. With `options.response_stream=true`, returns a single-use incremental HTTP response suitable for returning from an `http_server` route. The optional callback receives bounded `headers`, `chunk`, `complete`, `error`, and `cancelled` events; returning `false` cancels later upstream reads. `max_response_bytes`, timeout, redirect, DNS-pinning, destination-policy, binary request body, and capability controls remain enforced. | `network-client` | `result := http_request(url, {"method":"POST", "response_stream":true}, on_event)` |
| `http_stream_collect` | `http_stream_collect(response, callback)` | exact 2 | `Result<dictionary, string>` | Consume one incremental response with bounded reads and UTF-8-safe callback text; callback false/error cancels. See `docs/HTTP_STREAM_CONSUMER.md`. `http_request` also accepts `response_stream: "collect"` with a third-argument callback. | `network-client` | `result := http_stream_collect(response, on_event)` |
| `http_post` | `http_post(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := http_post(...)` |
| `http_put` | `http_put(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := http_put(...)` |
| `http_delete` | `http_delete(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := http_delete(...)` |
| `http_get_binary` | `http_get_binary(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := http_get_binary(...)` |
| `http_download_file` | `http_download_file(url, output_path, options)` | exact 3 | dictionary | Streams to a same-directory temporary file, enforces `max_bytes`, verifies a SHA-256 digest, and atomically publishes only complete responses. `timeout_ms` is bounded to 1..300000; `destination_policy: "deny_private"`, `pin_dns: true`, and `redirects: "none"` provide a strict per-request destination contract. | `network-client`, `filesystem-write` | `receipt := http_download_file(url, "artifact.bin", {"max_bytes":1073741824,"destination_policy":"deny_private","pin_dns":true,"redirects":"none"})` |
| `http_upload_file` | `http_upload_file(url, input_path, options)` | exact 3 | dictionary | Streams a file as a POST/PUT body without base64 expansion and bounds the response with `max_response_bytes`. It supports the same bounded `timeout_ms`, strict destination policy, DNS pinning, and redirect controls as `http_download_file`. | `network-client`, `filesystem-read` | `receipt := http_upload_file(url, "artifact.bin", {"method":"PUT","destination_policy":"deny_private","pin_dns":true,"redirects":"none"})` |
| `ai_request_hash` | `ai_request_hash(prompt_or_messages, options)` | exact 2 | string | Value::Error on invalid args/options contracts; hashes normalized endpoint/model/messages/body/relevant headers without network I/O. | `none` | `hash := ai_request_hash("Hi", {"endpoint":"https://example.ai/chat","model":"gpt"})` |
| `ai_chat` | `ai_chat(prompt_or_messages, options)` | exact 2 | dynamic (Value) | Value::Error on invalid args/options contracts; `Result(Err)` with deterministic transport/API/replay failures; success adds `usage`, `finish_reason`, `tool_calls`, and `provider` when available; `options.structured_errors` opts into typed error dictionaries. | `network-ai` | `result := ai_chat("Hi", {"endpoint":"https://example.ai/chat","model":"gpt"})` |
| `ai_stream_chat` | `ai_stream_chat(prompt_or_messages, options, on_chunk?)` | 2..=3 | dynamic (Value) | Value::Error on invalid args/options/callback contracts; `Result(Err)` with deterministic transport/API/replay failures; success adds `usage`, `finish_reason`, and `provider` when available; optional callbacks receive `(delta, raw_chunk)` and can return `false` to cancel later chunks; supports replay cassettes and structured errors. | `network-ai` | `result := ai_stream_chat("Hi", {"endpoint":"https://example.ai/chat","model":"gpt"}, on_chunk)` |
| `ai_embedding` | `ai_embedding(input, options)` | exact 2 | dynamic (Value) | Value::Error on invalid args/options contracts; `Result(Err)` if embedding response contract is missing `data[0].embedding`; success adds `usage`, `finish_reason`, and `provider` when available; supports replay cassettes and structured errors. | `network-ai` | `result := ai_embedding("query", {"endpoint":"https://example.ai/embed","model":"text-embed"})` |
| `ai_tool_loop` | `ai_tool_loop(prompt_or_messages, options)` | exact 2 | dynamic (Value) | Value::Error on invalid args/options contracts; `Result(Err)` for missing tool results or deterministic transport/API/replay failures; success adds `usage`, `finish_reason`, `tool_calls`, and `provider` when available; supports replay cassettes and structured errors. | `network-ai` | `result := ai_tool_loop("Plan this", {"endpoint":"https://example.ai/chat","model":"gpt","tool_results":{"lookup":"ok"}})` |
| `parallel_http` | `parallel_http(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := parallel_http(...)` |
| `jwt_encode` | `jwt_encode(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := jwt_encode(...)` |
| `jwt_decode` | `jwt_decode(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := jwt_decode(...)` |
| `jwt_verify` | `jwt_verify(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := jwt_verify(...)` |
| `oauth2_auth_url` | `oauth2_auth_url(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := oauth2_auth_url(...)` |
| `oauth2_get_token` | `oauth2_get_token(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := oauth2_get_token(...)` |
| `http_get_stream` | `http_get_stream(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := http_get_stream(...)` |
| `http_server` | `http_server(...)` | handler-defined | dynamic (Value) | Creates a routed server with an 8 MiB buffered-body bound and a socket read deadline. On Unix, `server.route_upload(method, path, spool_directory, max_body_bytes, authorize, handler)` requires `network-server`, `filesystem-write`, and `filesystem-delete`, plus a pre-existing non-symlink directory owned by the effective user with exact mode 0700. It preflights metadata before accepting bytes, then streams at most 64 MiB into a descriptor-relative mode-0600 file. The completion handler receives `body_artifact` (`schema_version`, `path`, `bytes`, `sha256`); it must atomically adopt the file before returning or the runtime removes it. Cleanup failure returns 500. Other platforms fail closed until equivalent private-file semantics exist. Request dictionaries include socket-derived peer fields. | `none` | `server := http_server(8080); server = server.route_upload("PUT", "/blob", "private/uploads", 67108864, authorize, accept)` |
| `http_listen` | `http_listen(...)` | handler-defined | dynamic (Value) | Creates a host-bound routed server with the same bounded-body, read-deadline, and peer-identity behavior as `http_server`; listening is capability-gated. | `network-server` | `result := http_listen(...)` |
| `http_response` | `http_response(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := http_response(...)` |
| `json_response` | `json_response(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := json_response(...)` |
| `html_response` | `html_response(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := html_response(...)` |
| `redirect_response` | `redirect_response(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := redirect_response(...)` |
| `set_header` | `set_header(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := set_header(...)` |
| `set_headers` | `set_headers(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := set_headers(...)` |
| `db_connect` | `db_connect(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `database` | `result := db_connect(...)` |
| `db_connect_postgres_tls` | `db_connect_postgres_tls(connection_string: string, ca_pem: string) -> Database` | exact 2 | Database | Requires a bounded non-empty public CA bundle and explicit TCP host, forces PostgreSQL TLS even if the connection string requests otherwise, enforces TLS 1.2+, trusts only that bundle, verifies the peer hostname, and returns secret-free deterministic failures. | `database` | `db := db_connect_postgres_tls(url, read_file("postgres-ca.pem"))` |
| `db_connect_readonly` | `db_connect_readonly(db_type: string, path: string) -> Database` | handler-defined | Database | Opens an existing checkpointed SQLite database as immutable with engine-enforced read-only flags and no WAL/SHM creation; rejects missing files, `:memory:`, non-SQLite types, non-empty WAL state, writes, invalid args and capability denial. | `database` | `db := db_connect_readonly("sqlite", "state.db")` |
| `db_execute` | `db_execute(...)` | handler-defined | dynamic (Value) | Executes SQL with an optional parameter array. Omit it or pass an empty array for SQL without parameters. Invalid arguments, execution failures and capability denial produce errors. | `database` | `result := db_execute(...)` |
| `db_query` | `db_query(...)` | handler-defined | dynamic (Value) | Returns rows with an optional parameter array. SQLite reports invalid UTF-8 text and retains its BLOB placeholder. See `docs/DATABASE_LIFECYCLE.md` for provider value mappings. | `database` | `result := db_query(...)` |
| `db_close` | `db_close(db: Database) -> bool` | handler-defined | bool | Releases the native connection and invalidates all aliases; repeated close returns true. Rolls back uncommitted work. Close failures return Value::Error. See `docs/DATABASE_LIFECYCLE.md`. | `database` | `db_close(db)` |
| `db_pool` | `db_pool(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `database` | `result := db_pool(...)` |
| `db_pool_postgres_tls` | `db_pool_postgres_tls(connection_string: string, ca_pem: string, options: dict) -> DatabasePool` | exact 3 | DatabasePool | Creates and warms a bounded PostgreSQL pool that forces TLS 1.2+, verifies hostname and a caller-supplied public CA bundle, applies driver, lease admission and statement deadlines, checks health, expires idle/old connections, resets sessions on return, rejects double/cross-pool release, and exposes operational counters through `db_pool_stats`. Unknown options fail closed. See `docs/POSTGRES_TLS_POOL.md`. | `database` | `pool := db_pool_postgres_tls(url, read_file("postgres-ca.pem"), {"min_connections":2,"max_connections":10,"acquisition_timeout_ms":2000,"statement_timeout_ms":30000})` |
| `db_pool_acquire` | `db_pool_acquire(pool[, budget_ms])` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `database` | `result := db_pool_acquire(...)` |
| `db_pool_release` | `db_pool_release(...)` | handler-defined | dynamic (Value) | Returns a lease to its pool and invalidates all its aliases. Reuse rolls back open SQLite transactions and resets MySQL and PostgreSQL sessions. Reset errors discard the connection. | `database` | `result := db_pool_release(...)` |
| `db_pool_stats` | `db_pool_stats(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `database` | `result := db_pool_stats(...)` |
| `db_pool_close` | `db_pool_close(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `database` | `result := db_pool_close(...)` |
| `db_begin` | `db_begin(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `database` | `result := db_begin(...)` |
| `db_begin_immediate` | `db_begin_immediate(db)` | handler-defined | bool | Begins a SQLite `IMMEDIATE` transaction, waiting according to the configured busy timeout before failing; rejects non-SQLite databases, nested transactions, invalid arguments and capability denial. | `database` | `db_begin_immediate(db)` |
| `db_commit` | `db_commit(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `database` | `result := db_commit(...)` |
| `db_rollback` | `db_rollback(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `database` | `result := db_rollback(...)` |
| `db_last_insert_id` | `db_last_insert_id(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `database` | `result := db_last_insert_id(...)` |
| `Set` | `Set(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := Set(...)` |
| `set_add` | `set_add(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := set_add(...)` |
| `set_has` | `set_has(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := set_has(...)` |
| `set_remove` | `set_remove(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := set_remove(...)` |
| `set_union` | `set_union(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := set_union(...)` |
| `set_intersect` | `set_intersect(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := set_intersect(...)` |
| `set_difference` | `set_difference(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := set_difference(...)` |
| `set_to_array` | `set_to_array(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := set_to_array(...)` |
| `Queue` | `Queue(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := Queue(...)` |
| `queue_enqueue` | `queue_enqueue(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := queue_enqueue(...)` |
| `queue_dequeue` | `queue_dequeue(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := queue_dequeue(...)` |
| `queue_peek` | `queue_peek(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := queue_peek(...)` |
| `queue_size` | `queue_size(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := queue_size(...)` |
| `queue_is_empty` | `queue_is_empty(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := queue_is_empty(...)` |
| `queue_to_array` | `queue_to_array(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := queue_to_array(...)` |
| `Stack` | `Stack(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := Stack(...)` |
| `stack_push` | `stack_push(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := stack_push(...)` |
| `stack_pop` | `stack_pop(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := stack_pop(...)` |
| `stack_peek` | `stack_peek(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := stack_peek(...)` |
| `stack_size` | `stack_size(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := stack_size(...)` |
| `stack_is_empty` | `stack_is_empty(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := stack_is_empty(...)` |
| `stack_to_array` | `stack_to_array(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := stack_to_array(...)` |
| `channel` | `channel()` | handler-defined | Channel | Creates a FIFO channel with 256 buffered messages. A full channel blocks senders and an empty channel blocks receivers. Task cancellation releases blocked sends and receives. | `none` | `result := channel()` |
| `shared_set` | `shared_set(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := shared_set(...)` |
| `shared_get` | `shared_get(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := shared_get(...)` |
| `shared_has` | `shared_has(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := shared_has(...)` |
| `shared_delete` | `shared_delete(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := shared_delete(...)` |
| `shared_add_int` | `shared_add_int(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := shared_add_int(...)` |
| `async_sleep` | `async_sleep(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `clock` | `result := async_sleep(...)` |
| `async_timeout` | `async_timeout(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `clock` | `result := async_timeout(...)` |
| `async_http_get` | `async_http_get(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := async_http_get(...)` |
| `async_http_post` | `async_http_post(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := async_http_post(...)` |
| `async_read_file` | `async_read_file(...)` | handler-defined | dynamic (Value) | Reads UTF-8 from regular files up to 8 MiB per file. Invalid arguments return an error. Read failures reject the promise. | `filesystem-read` | `result := async_read_file(...)` |
| `async_read_files` | `async_read_files(...)` | handler-defined | dynamic (Value) | Reads UTF-8 from regular files up to 8 MiB per file. Invalid arguments return an error. Read failures reject the promise. | `filesystem-read` | `result := async_read_files(...)` |
| `async_write_file` | `async_write_file(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := async_write_file(...)` |
| `async_write_files` | `async_write_files(...)` | handler-defined | dynamic (Value) | Writes distinct paths concurrently and returns one result per input. If a path repeats within the batch, writes run in input order. Use a consistent path spelling for filesystem aliases such as symlinks and hard links. | `filesystem-write` | `result := async_write_files(...)` |
| `spawn_task` | `spawn_task(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := spawn_task(...)` |
| `await_task` | `await_task(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := await_task(...)` |
| `cancel_task` | `cancel_task(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := cancel_task(...)` |
| `Promise.all` | `Promise.all(promises, concurrency?)` | 1..=2 | Promise | Validates the promise array, then returns results in input order, including cached results and repeated inputs. The optional positive concurrency limit bounds active waits. A rejection fails the aggregate. | `none` | `result := Promise.all(...)` |
| `promise_all` | `promise_all(promises, concurrency?)` | 1..=2 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := promise_all(...)` |
| `await_all` | `await_all(promises, concurrency?)` | 1..=2 | Promise | Alias of `Promise.all`. | `none` | `result := await_all(...)` |
| `parallel_map` | `parallel_map(items, mapper, concurrency?)` | 2..=3 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := parallel_map(...)` |
| `promise_wait` | `promise_wait(promise)` | exact 1 | dynamic (Value) | Returns the promise value or an error. Cancelling the waiting task ends its wait and leaves the producer result available to other waiters. | `none` | `result := promise_wait(parallel_map(...))` |
| `par_map` | `par_map(items, mapper, concurrency?)` | 2..=3 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := par_map(...)` |
| `par_each` | `par_each(items, mapper, concurrency?)` | 2..=3 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := par_each(...)` |
| `set_task_pool_size` | `set_task_pool_size(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := set_task_pool_size(...)` |
| `get_task_pool_size` | `get_task_pool_size(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := get_task_pool_size(...)` |
| `assert_equal` | `assert_equal(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := assert_equal(...)` |
| `assert_true` | `assert_true(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := assert_true(...)` |
| `assert_false` | `assert_false(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := assert_false(...)` |
| `assert_contains` | `assert_contains(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := assert_contains(...)` |
| `load_image` | `load_image(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := load_image(...)` |
| `gif_to_webp` | `gif_to_webp(input, output, [quality], [method], [lossless])` | handler-defined | bool or error | Accepts 2–5 arguments. True on success; 30-second process deadline and 1 MiB capture per stream. Errors on invalid input, converter failure, timeout or cancellation; failed stderr marks truncation. | `filesystem-write`, `filesystem-read`, `process-exec` | `result := gif_to_webp(...)` |
| `zip_create` | `zip_create(...)` | handler-defined | dynamic (Value) | Creates or truncates a regular ZIP output file. Rejects special destinations. | `filesystem-write` | `result := zip_create(...)` |
| `zip_add_file` | `zip_add_file(...)` | handler-defined | dynamic (Value) | Streams the opened regular file into the archive and bounds reads to its opening length. Rejects the output archive as input. Keep the archive at its creation path until it is closed. Keep the input stable for a consistent result. | `filesystem-write`, `filesystem-read` | `result := zip_add_file(...)` |
| `zip_add_dir` | `zip_add_dir(...)` | handler-defined | dynamic (Value) | Streams regular files under the directory and follows directory symlinks up to 128 levels. Rejects directory cycles and the output archive as input. An error can leave earlier entries in the open archive. | `filesystem-write`, `filesystem-read` | `result := zip_add_dir(...)` |
| `zip_close` | `zip_close(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write` | `result := zip_close(...)` |
| `unzip` | `unzip(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-write`, `filesystem-read` | `result := unzip(...)` |
| `gzip_compress` | `gzip_compress(bytes_data)` | exact 1 | bytes | Compresses up to 64 MiB of raw bytes as a gzip stream using the default compression level. | `none` | `compressed := gzip_compress(payload)` |
| `gzip_decompress` | `gzip_decompress(bytes_data, max_output_bytes)` | exact 2 | bytes | Decompresses all gzip members in memory and fails before returning more than the caller-provided limit (maximum 64 MiB). | `none` | `plain := gzip_decompress(compressed, 4194304)` |
| `zip_single_file_read` | `zip_single_file_read(bytes_data, max_output_bytes)` | exact 2 | dictionary | Reads exactly one safe regular ZIP entry in memory, rejects traversal/symlink/multi-entry archives, and enforces the caller-provided output limit (maximum 64 MiB). | `none` | `entry := zip_single_file_read(archive, 4194304)` |
| `sha256` | `sha256(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := sha256(...)` |
| `hmac_sha256` | `hmac_sha256(secret, message)` | exact 2 | string | Returns lowercase hexadecimal HMAC-SHA256 for string or bytes secret/message; Value::Error on invalid args/types. | `none` | `signature := hmac_sha256(secret, payload)` |
| `hmac_sha256_verify` | `hmac_sha256_verify(secret, message, expected_hex)` | exact 3 | bool | Verifies a lowercase or uppercase hexadecimal HMAC-SHA256 using the HMAC implementation's constant-time tag comparison; malformed tags return `false`. | `none` | `valid := hmac_sha256_verify(secret, payload, signature)` |
| `copy_file_beneath` | `copy_file_beneath(source_root: string, source_path: string, target_root: string, target_path: string, max_bytes: int) -> dict` | exact 5 | `{sha256, bytes}` | Streams a regular no-follow source through a fixed 64 KiB buffer to an atomic, no-replace destination beneath retained directory handles. Bounds 1..4 GiB; rejects oversize metadata and growth. Failed writes discard the temporary. Roots are trusted; relative components cannot traverse links. Receipt covers copied bytes, not a source snapshot. | `filesystem-read`, `filesystem-write` | `copy_file_beneath("assets", "clip.mp4", "backup", "clip.mp4", 4294967296)` |
| `sha256_file_beneath` | `sha256_file_beneath(root: string, relative_path: string, max_bytes: int) -> dict` | exact 3 | `{sha256, bytes}` | Confined no-follow regular-file hashing with a fixed 64 KiB buffer and a 1..4 GiB ceiling; rejects oversize metadata and observed growth beyond the ceiling. Root is trusted; relative paths contain only normal components. Returns actual bytes hashed, not a snapshot guarantee. | `filesystem-read` | `digest := sha256_file_beneath("assets", "video.mp4", 4294967296)` |
| `sha256_file` | `sha256_file(path)` | exact 1 | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `filesystem-read` | `result := sha256_file(...)` |
| `sha256_file_range` | `sha256_file_range(path, offset, count)` | exact 3 | string, int, int | Streams an exact file range through SHA-256 with bounded memory; rejects negative or beyond-EOF ranges. | `filesystem-read` | `digest := sha256_file_range(path, 0, size)` |
| `decode_file_range_info` | `decode_file_range_info(path, offset, count, encoding, max_output_bytes, prefix_bytes)` | exact 6 | string, int, int, string, int, int | Streams an exact file range through strict `identity`, `base64`, or `quoted-printable` decoding. Returns bounded metadata, a SHA-256 digest, and a caller-capped prefix (maximum 4096 bytes); decoded output is capped at 64 MiB. | `filesystem-read` | `info := decode_file_range_info(path, 0, size, "base64", 1048576, 64)` |
| `decode_text_file_range_info` | `decode_text_file_range_info(path, offset, count, transfer_encoding, charset, max_output_bytes, prefix_bytes)` | exact 7 | string, int, int, string, string, int, int | Streams an exact file range through strict transfer decoding and then strict registered-charset conversion to UTF-8. Both decoded octets and UTF-8 output share the explicit 64 MiB ceiling; returns hashes, sizes, NUL/ASCII facts and only a caller-capped UTF-8 prefix (maximum 4096 bytes). | `filesystem-read` | `info := decode_text_file_range_info(path, 0, size, "quoted-printable", "iso-8859-1", 1048576, 64)` |
| `sha256_canonical_text_file_range` | `sha256_canonical_text_file_range(path, offset, count, mode)` | exact 4 | string, int, int, string | Streams and hashes an exact CRLF text range after deterministic `relaxed-crlf` or `simple-crlf` line canonicalization. Bare CR/LF, lines over 1 MiB, invalid ranges, and unsupported modes fail closed. | `filesystem-read` | `digest := sha256_canonical_text_file_range(path, body_offset, body_size, "relaxed-crlf")` |
| `md5` | `md5(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := md5(...)` |
| `md5_file` | `md5_file(path)` | handler-defined | string | Streams file contents with bounded memory and returns a hexadecimal digest. | `filesystem-read` | `result := md5_file("artifact.bin")` |
| `hash_password` | `hash_password(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := hash_password(...)` |
| `verify_password` | `verify_password(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := verify_password(...)` |
| `aes_encrypt` | `aes_encrypt(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := aes_encrypt(...)` |
| `aes_decrypt` | `aes_decrypt(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := aes_decrypt(...)` |
| `aes_encrypt_bytes` | `aes_encrypt_bytes(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := aes_encrypt_bytes(...)` |
| `aes_encrypt_file_stream` | `aes_encrypt_file_stream(input_path, output_path, key, chunk_size)` | exact 4 | dictionary | Constant-memory framed AES-256-GCM with authenticated order, lengths, final frame, SHA-256 receipt, mode-0600 creation on Unix, and atomic no-replace output publication. Receipts add published and temporary_removed; a false cleanup fact includes temporary_path for operator cleanup and never reports a published result as a failed operation. | `filesystem-read`, `filesystem-write` | `receipt := aes_encrypt_file_stream("in.bin", "out.aead", key, 1048576)` |
| `aes_decrypt_file_stream` | `aes_decrypt_file_stream(input_path, output_path, key)` | exact 3 | dictionary | Authenticates every frame before writing, creates output mode 0600 on Unix, and removes temporary output on truncation, tampering, reordering, or format failure. | `filesystem-read`, `filesystem-write` | `receipt := aes_decrypt_file_stream("out.aead", "restored.bin", key)` |
| `aes_decrypt_bytes` | `aes_decrypt_bytes(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := aes_decrypt_bytes(...)` |
| `rsa_generate_keypair` | `rsa_generate_keypair(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := rsa_generate_keypair(...)` |
| `rsa_public_key_info` | `rsa_public_key_info(key)` | exact 1 | string or bytes | Parses an RSA public key from PEM text or DER bytes and returns normalized PEM, bit strength, input format, algorithm, and a SHA-256 SubjectPublicKeyInfo fingerprint. Non-RSA or malformed keys fail closed. | `none` | `info := rsa_public_key_info(decode_base64(record_value))` |
| `rsa_encrypt` | `rsa_encrypt(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := rsa_encrypt(...)` |
| `rsa_decrypt` | `rsa_decrypt(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := rsa_decrypt(...)` |
| `rsa_sign` | `rsa_sign(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := rsa_sign(...)` |
| `rsa_verify` | `rsa_verify(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := rsa_verify(...)` |
| `spawn_process` | `spawn_process(argv: array<string>, options?: dict) -> ProcessResult` | handler-defined | `ProcessResult` | Runtime error on empty/non-string argv, invalid options, or spawn/wait/read failure. Options include bounded output, stream channel/file sinks, cross-chunk secret redaction, and cancellation; defaults are 30s timeout, 1 MiB per-stream output, and 16 MiB maximum per stream. | `process-exec` | `result := spawn_process(["echo", "hi"], {"max_output_bytes": 4096})` |
| `pipe_commands` | `pipe_commands(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `process-exec` | `result := pipe_commands(...)` |
| `pipe_bytes` | `pipe_bytes(commands, options?)` | 1..=2 | dictionary | Concurrent argv stages and bounded binary captures. A stop file also requires `filesystem-read` and atomic output requires `filesystem-write`. See [pipeline contract](audits/serious-scripting-phase-c.md#pipeline-contract). | `process-exec` | `p := pipe_bytes([["kujo","--version"]])` |
| `tcp_listen` | `tcp_listen(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-server` | `result := tcp_listen(...)` |
| `tcp_accept` | `tcp_accept(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-server` | `result := tcp_accept(...)` |
| `ip_cidr_contains` | `ip_cidr_contains(address, cidr)` | exact 2 | bool | Tests IPv4 or IPv6 CIDR membership with explicit bounded prefixes; mixed families return false and malformed inputs fail closed. | `none` | `allowed := ip_cidr_contains("192.0.2.4", "192.0.2.0/24")` |
| `ip_classify` | `ip_classify(address)` | exact 1 | dictionary | Deterministically normalizes and classifies an IP literal as global, private, loopback, link-local, multicast, documentation, shared, benchmark, mapped, reserved, or unspecified; reports fail-closed public routability plus canonical `address` and fully expanded lowercase `expanded_address`. | `none` | `result := ip_classify("192.0.2.1")` |
| `tcp_bind_probe` | `tcp_bind_probe(address)` | exact 1 | dictionary | Binds and immediately closes an ephemeral TCP listener to report local-address availability without aborting on an expected bind failure. | `network-server` | `result := tcp_bind_probe("127.0.0.1")` |
| `tcp_connect` | `tcp_connect(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := tcp_connect(...)` |
| `tcp_connect_bound` | `tcp_connect_bound(host, port, source_ip)` | handler-defined | TcpStream | Resolves deterministic same-family candidates, binds a validated unicast source IP before connecting, and applies bounded socket timeouts. | `network-client` | `stream := tcp_connect_bound("mx.example.net", 25, "192.0.2.10")` |
| `tcp_send` | `tcp_send(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := tcp_send(...)` |
| `tcp_send_file_range` | `tcp_send_file_range(stream, path, offset, count)` | exact 4 | int | Streams exactly the requested range from a non-symlink regular file through a fixed 64 KiB buffer, caps each call at 64 MiB, and fails closed on invalid ranges or partial I/O. | `network-client`, `filesystem-read` | `written := tcp_send_file_range(conn, "message.eml", 0, size)` |
| `tcp_receive` | `tcp_receive(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := tcp_receive(...)` |
| `tcp_close` | `tcp_close(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := tcp_close(...)` |
| `tcp_set_nonblocking` | `tcp_set_nonblocking(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := tcp_set_nonblocking(...)` |
| `tcp_info` | `tcp_info(stream)` | handler-defined | dictionary | Returns the stable `kujo.tcp.info.v1` envelope with socket-derived peer/local address, IP and port fields plus read/write timeouts; errors after close or TLS upgrade. | `none` | `info := tcp_info(conn)` |
| `tcp_set_timeouts` | `tcp_set_timeouts(stream, read_ms, write_ms)` | handler-defined | bool | Sets both blocking socket timeouts, each bounded to 1–600000 ms; the settings survive a TLS upgrade. | `none` | `tcp_set_timeouts(conn, 30000, 30000)` |
| `udp_bind` | `udp_bind(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-server` | `result := udp_bind(...)` |
| `udp_send_to` | `udp_send_to(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := udp_send_to(...)` |
| `udp_receive_from` | `udp_receive_from(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `network-client` | `result := udp_receive_from(...)` |
| `udp_close` | `udp_close(...)` | handler-defined | dynamic (Value) | Value::Error on invalid args/types/operation; capability-denied when gated. | `none` | `result := udp_close(...)` |
| `dns_lookup_a` | `dns_lookup_a(name, options?)` | handler-defined | dictionary | Bounded IPv4 address lookup with deterministic sorting, per-record TTL/DNSSEC proof, and `kujo.dns.lookup.v1` envelope. | `network-client` | `result := dns_lookup_a("mail.example.com")` |
| `dns_lookup_aaaa` | `dns_lookup_aaaa(name, options?)` | handler-defined | dictionary | Bounded IPv6 address lookup with deterministic sorting, per-record TTL/DNSSEC proof, and `kujo.dns.lookup.v1` envelope. | `network-client` | `result := dns_lookup_aaaa("mail.example.com")` |
| `dns_lookup_mx` | `dns_lookup_mx(name, options?)` | handler-defined | dictionary | Bounded MX lookup with deterministic sorting, per-record TTL/DNSSEC proof, and `kujo.dns.lookup.v1` envelope. | `network-client` | `result := dns_lookup_mx("example.com")` |
| `dns_lookup_txt` | `dns_lookup_txt(name, options?)` | handler-defined | dictionary | Bounded TXT lookup; split DNS character strings are joined in wire order and records are deterministically sorted. The envelope distinguishes `NXDOMAIN` from `NOERROR`/NODATA with `response_code` and `name_exists`. | `network-client` | `result := dns_lookup_txt("_dmarc.example.com")` |
| `dns_lookup_ptr` | `dns_lookup_ptr(ip, options?)` | handler-defined | dictionary | Bounded reverse lookup for a validated IPv4 or IPv6 address. | `network-client` | `result := dns_lookup_ptr("192.0.2.1")` |
| `dns_lookup_tlsa` | `dns_lookup_tlsa(name, options?)` | handler-defined | dictionary | Bounded TLSA lookup with numeric usage/selector/matching fields, lowercase association-data hex, and DNSSEC proof. | `network-client` | `result := dns_lookup_tlsa("_25._tcp.mail.example.com")` |
| `tls_connect` | `tls_connect(host, port, options?)` | handler-defined | TlsStream | Opens a TLS 1.2+ client connection with mandatory certificate-chain, hostname, and SNI verification. Options permit only `min_version` and bounded public `ca_pem`. | `network-client` | `conn := tls_connect("mail.example.com", 465)` |
| `tls_upgrade_client` | `tls_upgrade_client(stream, server_name, options?)` | handler-defined | TlsStream | Consumes a TcpStream and performs a verified client handshake for STARTTLS-style protocols; the original TcpStream becomes unusable even when the handshake fails. | `network-client` | `tls := tls_upgrade_client(conn, "mail.example.com")` |
| `tls_acceptor` | `tls_acceptor(cert_chain_path, private_key_path, options?)` | handler-defined | TlsAcceptor | Loads a PEM certificate chain and private key from regular files up to 4 MiB each, checks the opened private-key file for group/world access on Unix, verifies the key pair, and enforces TLS 1.2+; no key material is emitted. | `network-server`, `filesystem-read` | `acceptor := tls_acceptor("cert.pem", "key.pem")` |
| `tls_upgrade_server` | `tls_upgrade_server(stream, acceptor, timeout_ms?)` | handler-defined | TlsStream | Consumes an accepted TcpStream and performs the server handshake within a monotonic deadline. Use 1–600000 ms to override the default of 30 seconds capped by any existing read timeout. Shorter socket I/O timeouts still apply. On success the original socket timeouts are restored. Expiry closes the socket and reports `TLS server HANDSHAKE_TIMED_OUT`. | `network-server` | `tls := tls_upgrade_server(conn, acceptor)` |
| `tls_send` | `tls_send(stream, data)` | handler-defined | int | Writes and flushes string or bytes data over TLS using the underlying bounded socket timeout policy. | `network-client` | `written := tls_send(tls, "EHLO sender.example\r\n")` |
| `tls_send_file_range` | `tls_send_file_range(stream, path, offset, count)` | exact 4 | int | Streams an exact regular-file range over verified TLS with the same fixed-memory, symlink-denial, range, timeout, and 64 MiB per-call bounds as `tcp_send_file_range`. | `network-client`, `filesystem-read` | `written := tls_send_file_range(tls, "message.eml", 0, size)` |
| `tls_receive` | `tls_receive(stream, size)` | handler-defined | string or bytes | Reads at most the validated receive-size limit and returns UTF-8 text or raw bytes. | `network-client` | `reply := tls_receive(tls, 4096)` |
| `tls_close` | `tls_close(stream)` | handler-defined | bool | Performs TLS and TCP shutdown and idempotently consumes the live stream. | `none` | `tls_close(tls)` |
| `tls_info` | `tls_info(stream_or_acceptor)` | handler-defined | dictionary | Returns a `kujo.tls.info.v1` envelope with negotiated protocol/cipher and SHA-256 certificate fingerprints, never certificate private material. | `none` | `info := tls_info(tls)` |

`unique(array)` keeps the first occurrence under Kujo's runtime equality,
including equivalent integers and floats and structurally equal collections.
`map`, `filter`, `reduce`, `find`, `any`, and `all` stop at the first callback
runtime error and propagate it to the caller. Callback return values such as
`Err(value)` remain ordinary values.

## Local key/value store

The local key/value store defaults to `.kujo_kv.json` in the current directory
and accepts a path override through `KUJO_KV_PATH`. The store uses a persistent
`.kujo-kv.lock` beside the resolved store to coordinate writers in that
directory. Keep the lock in place while writers may be running. New stores use
owner-only permissions on Unix. Updates follow existing symbolic links to
regular stores and retain existing permission bits. Other hard links to a
replaced store keep the prior snapshot. A store over 8 MiB returns an error.

## Native layout JSON-LD

`render_layout_native` JSON-escapes dynamic structured-data strings and encodes
`<` as `\u003c` before embedding JSON-LD in an HTML script element. It also
encodes `{` as `\u007b` so later template substitutions cannot reinterpret
metadata as `{{key}}` tokens. JSON parsing
recovers the original strings, including control characters. This protection
applies to both dictionary representations; templates and authored HTML remain
trusted input, not a general HTML sanitization boundary.

## Coverage Contract

The integration contract test `tests/stdlib_reference_contract.rs` verifies:

- every runtime builtin is documented here exactly once
- documented capability values match runtime capability policy mapping
- documented arity labels match centralized arity metadata for builtins that use it

When adding/removing/renaming native builtins, update runtime registration and regenerate/update this table in the same change.

### Bounded web-data and artifact mechanisms

These additive APIs support native Kujo tools. Crawling, robots rules, retries,
artifact schemas, and report policy belong in Kujo packages, not these primitives.
They raise inspectable runtime errors on invalid input or bounds violations.

| Function | Signature | Arity | Returns | Contract and errors | Capability | Example |
| --- | --- | --- | --- | --- | --- | --- |
| `html_tokens` | `html_tokens(text, max_events)` | exact 2 | array | html5ever HTML tokenizer events: `kind`, `name`, `attrs`, `self_closing`, or text. UTF-8 input ≤8 MiB, 1–1,000,000 events; adjacent text events merge. Comments/doctype are omitted. Script/style raw text is preserved. Invalid arguments/capability denial raise runtime errors. | `none` | `result := html_tokens("<title>Hi</title>", 100)` |
| `url_normalize` | `url_normalize(url, base, options)` | exact 3 | string | HTTP(S), no credentials/ASCII controls, no fragment. WHATWG host/path resolution, default ports removed. `query_mode`: preserve/sort/drop; `deny_params`: case-insensitive names. Invalid URLs return empty string; invalid options raise. Invalid arguments/capability denial raise runtime errors. | `none` | `result := url_normalize("/docs", "https://example.com", {})` |
| `url_components` | `url_components(url)` | exact 1 | dictionary | Structured scheme, host, effective port, origin, path, query. Opaque origins are returned as the string `"null"`. Invalid arguments/capability denial raise runtime errors. | `none` | `result := url_components("https://example.com/docs")` |
| `decode_text_lossy` | `decode_text_lossy(bytes, charset, max_bytes)` | exact 3 | string | Replacement decoding; unknown charset uses UTF-8. Input and explicit UTF-8 output bound ≤512 MiB. Latin-1 retains its ISO byte mapping. Invalid arguments/capability denial raise runtime errors. | `none` | `result := decode_text_lossy(bytes([65]), "utf-8", 1024)` |
| `http_destination_check` | `http_destination_check(url)` | exact 1 | dictionary | Resolve and evaluate public-network policy without sending an HTTP request; `{ok,error}`. Invalid arguments/capability denial raise runtime errors. | `network-client` | `result := http_destination_check("https://example.com")` |
| `http_get_file_response` | `http_get_file_response(url, path, options)` | exact 3 | dictionary | GET streamed to a new file, including non-success status responses. Returns status, headers, bytes, path. Explicit `max_bytes` ≤512 MiB; `redirects: "none"` required. Supports file-HTTP timeout_ms, headers, pin_dns, destination_policy. Atomic no-replace publication; failures remove temporary output. Invalid arguments/capability denial raise runtime errors. | `network-client`, `filesystem-write` | `result := http_get_file_response("https://example.com/sitemap.xml", "sitemap.xml", {"max_bytes":1048576,"redirects":"none","pin_dns":true})` |
| `xml_file_select` | `xml_file_select(path, options)` | exact 2 | dictionary | Streaming XML local-name text projection: `{root,values,truncated}`. Options: element, max_matches (≤1,000,000), max_bytes (≤512 MiB expanded), compression none/gzip. Depth ≤64; selected text ≤32 MiB. Rejects DTD, malformed XML, excess expansion; never resolves external entities. Invalid arguments/capability denial raise runtime errors. | `filesystem-read` | `result := xml_file_select("sitemap.xml", {"element":"loc","max_matches":1000,"max_bytes":1048576})` |
| `text_file_read` | `text_file_read(path, max_bytes)` | exact 2 | string | Strict UTF-8 from a bounded regular non-symlink file ≤512 MiB. Invalid arguments/capability denial raise runtime errors. | `filesystem-read` | `result := text_file_read("report.md", 1048576)` |
| `read_json` | `read_json(path)` | exact 1 | value | Value::Error on invalid input or denied effects. | `filesystem-read` | `read_json("data")` |
| `read_jsonl` | `read_jsonl(path)` | exact 1 | array | Value::Error on invalid input or denied effects. | `filesystem-read` | `read_jsonl("data")` |
| `print_json` | `print_json(value)` | exact 1 | prints one JSON value | Value::Error on invalid input or denied effects. | `none` | `print_json(value)` |
| `write_json` | `write_json(path, value)` | exact 2 | bool, create only | Value::Error on invalid input or denied effects. | `filesystem-write` | `write_json("data", value)` |
| `write_jsonl` | `write_jsonl(path, rows)` | exact 2 | bool, create only | Value::Error on invalid input or denied effects. | `filesystem-write` | `write_jsonl("data", rows)` |
| `graph_bfs` | `graph_bfs(edges, start)` | exact 2 | array of reachable integer nodes in breadth-first order | Value::Error on invalid input. | `none` | `graph_bfs(edges, 0)` |
| `shortest_path` | `shortest_path(edges, start, end)` | exact 3 | array of nodes or empty if unreachable | Value::Error on invalid input. | `none` | `shortest_path(edges, 0, 5)` |
| `config_flag` | `config_flag(mapping, key)` | exact 2 | Boolean, false for a missing key | Value::Error for invalid arguments or a present non-Boolean. | `none` | `config_flag(settings, "verbose")` |
| `lookup_many` | `lookup_many(mapping, keys, fallback)` | exact 3 | array in key order with defaults for missing keys | Value::Error on invalid input. | `none` | `lookup_many(cache, ids, null)` |
| `where_eq` | `where_eq(rows, field, value)` | exact 3 | matching rows in input order | Value::Error on invalid input. | `none` | `where_eq(rows, "status", "ok")` |
| `sum_field` | `sum_field(rows, field)` | exact 2 | checked numeric total | Value::Error on invalid input. | `none` | `sum_field(rows, "cost")` |
| `group_by` | `group_by(rows, field)` | exact 2 | dict of arrays | Value::Error on invalid input or denied effects. | `none` | `group_by(rows, "team")` |
| `count_by` | `count_by(rows, field)` | exact 2 | dict of counts | Value::Error on invalid input or denied effects. | `none` | `count_by(rows, "team")` |
| `sum_by` | `sum_by(rows, field, amountField)` | exact 3 | dict of sums | Value::Error on invalid input or denied effects. | `none` | `sum_by(rows, "team", "cost")` |
| `index_by` | `index_by(rows, field)` | exact 2 | dict, last wins | Value::Error on invalid input or denied effects. | `none` | `index_by(rows, "team")` |
| `distinct_by` | `distinct_by(rows, field)` | exact 2 | array, first wins | Value::Error on invalid input or denied effects. | `none` | `distinct_by(rows, "team")` |
| `pluck` | `pluck(rows, field)` | exact 2 | array of values | Value::Error on invalid input or denied effects. | `none` | `pluck(rows, "team")` |
| `sort_by_key` | `sort_by_key(rows, field)` | exact 2 | array, ascending stable | Value::Error on invalid input or denied effects. | `none` | `sort_by_key(rows, "team")` |
| `top_k` | `top_k(rows, field, k)` | exact 3 | array, descending stable | Value::Error on invalid input or denied effects. | `none` | `top_k(rows, "team", 5)` |
| `weighted_rank` | `weighted_rank(rows, weights)` | exact 2 | array, descending weighted sum | Value::Error on invalid input or denied effects. | `none` | `weighted_rank(rows, {"cost": 2})` |
| `text_chunks` | `text_chunks(text, width, stride)` | exact 3 | array of word chunks including partials | Value::Error on invalid input or denied effects. | `none` | `text_chunks(text, 64, 48)` |
| `fit_budget` | `fit_budget(costs, limit, prefixCount)` | exact 3 | array, prefix plus longest fitting contiguous suffix | Value::Error on invalid input or denied effects. | `none` | `fit_budget(costs, 512, 1)` |
| `batches` | `batches(items, size)` | exact 2 | array of arrays including final partial | Value::Error on invalid input or denied effects. | `none` | `batches(items, 16)` |
| `json_file_read` | `json_file_read(path, max_bytes)` | exact 2 | JSON value | Regular non-symlink JSON file ≤512 MiB, JSON nesting ≤64. Independent of the existing 8 MiB parse_json limit. Invalid arguments/capability denial raise runtime errors. | `filesystem-read` | `result := json_file_read("data.json", 1048576)` |
| `json_file_write` | `json_file_write(path, value, max_bytes)` | exact 3 | bool | Pretty JSON + newline, ≤512 MiB; atomic no-replace file publication. Invalid arguments/capability denial raise runtime errors. | `filesystem-write` | `result := json_file_write("data.json", {"ok":true}, 1048576)` |
| `jsonl_read_chunk` | `jsonl_read_chunk(path, offset, max_rows, max_bytes)` | exact 4 | dictionary | Regular JSONL file ≤512 MiB; explicit byte offset; ≤100,000 rows and bounded batch bytes. Returns rows, offset, eof. Oversized individual records fail. Read a stable file; concurrent writes are not a snapshot. Invalid arguments/capability denial raise runtime errors. | `filesystem-read` | `result := jsonl_read_chunk("pages.jsonl", 0, 64, 1048576)` |
| `read_records` | `read_records(path, format, offset, max_rows, max_bytes)` | exact 5 | dictionary | Stable regular file, csv or jsonl, 1..65536 rows, 1..1048576 bytes including delimiters. Returns rows, offset and eof. Oversized records raise errors. | `filesystem-read` | `batch := read_records("orders.csv","csv",0,128,65536)` |
| `jsonl_write` | `jsonl_write(path, rows, append, max_bytes)` | exact 4 | bool | Stages the full batch before publishing or appending and enforces the total byte cap of 512 MiB. Appends insert a newline after an unterminated record and serialize with other Kujo appends. Appending to an existing file requires OS read and write access. Completion is not crash-atomic for an existing file. Invalid arguments or capability denial raise runtime errors. | `filesystem-write` | `result := jsonl_write("pages.jsonl", [{"url":"https://example.com"}], false, 1048576)` |
| `jsonl_sort` | `jsonl_sort(source, destination, key_fields, buffer_bytes)` | exact 4 | bool | External JSONL sort with string keys and stable input order for equal keys. Bounded chunks and adaptive 2–32 input merge fan-in. Merge batches during input to bound live temporary files; memory includes up to one oversized record per input and decoded keys. No replacement; temporary files cleaned on error. Invalid arguments/capability denial raise runtime errors. | `filesystem-write`, `filesystem-read` | `result := jsonl_sort("pages.jsonl", "sorted.jsonl", ["url"], 65536)` |
| `jsonl_wrap_array` | `jsonl_wrap_array(source, destination, field, metadata, max_bytes)` | exact 5 | bool | Stream validated JSONL records into one JSON object's array; metadata must not contain field. Input/output bound ≤512 MiB; no replacement. Invalid arguments/capability denial raise runtime errors. | `filesystem-write`, `filesystem-read` | `result := jsonl_wrap_array("pages.jsonl", "pages.json", "pages", {}, 1048576)` |
| `regular_file_digest` | `regular_file_digest(path, max_bytes)` | exact 2 | dictionary | SHA-256 and byte count through the same bounded regular-file handle. Reject symlinks; Unix no-follow + identity checks. Invalid arguments/capability denial raise runtime errors. | `filesystem-read` | `result := regular_file_digest("pages.jsonl", 1048576)` |
| `create_temp_dir` | `create_temp_dir(parent, prefix)` | exact 2 | string | Private unique directory. Caller owns cleanup. Prefix cannot contain path separators. Invalid arguments/capability denial raise runtime errors. | `filesystem-write` | `result := create_temp_dir(".", ".stage-")` |
| `publish_directory_noreplace` | `publish_directory_noreplace(source, destination)` | exact 2 | bool | Atomic directory rename that never replaces a destination. macOS/Linux/Windows supported; other systems fail closed. Invalid arguments/capability denial raise runtime errors. | `filesystem-write`, `filesystem-delete` | `result := publish_directory_noreplace(".stage", "run")` |
| `rate_limit_wait` | `rate_limit_wait(channel, interval_ms)` | exact 2 | bool | Serialize access to a dedicated channel, waiting until a monotonic interval elapsed. 0–60,000 ms, finite; do not use the channel for other messages. Invalid arguments/capability denial raise runtime errors. | `clock` | `result := rate_limit_wait(channel(), 0)` |
| `process_usage` | `process_usage()` | exact 0 | dictionary | cpu_seconds and peak_rss_bytes for this process on Unix; null values on unsupported platforms. Invalid arguments/capability denial raise runtime errors. | `clock` | `result := process_usage()` |

Buffered `http_request` additionally returns `header_values`, an object of header
name → array of values. Existing `headers` and response behavior are unchanged.
Routed HTTP server requests also expose `header_values`, with lowercase names
and all received values in wire order. Use it to reject duplicate authorization
headers; the compatibility `headers` dictionary alone cannot preserve duplicates.
This server field is available in v1.5.0 and is not present in the v1.4.0 binary.
The explicit APIs above do not raise the default network or file buffering limits.

### Regular-expression reuse

The string regex helpers share a process-local LRU containing at most eight
compiled patterns (including invalid-pattern results). Only pattern keys up to
4,096 UTF-8 bytes are retained; larger patterns execute uncached. The full pattern,
including inline flags, is the identity. Inputs and replacements are never cached.
Compilation and matching occur outside the cache lock. The regex engine's existing
compiled-program limits are unchanged; caching does not weaken validation or alter
invalid-pattern return contracts.

### Confined atomic publication

`write_file_atomic_beneath(root, relative_path, content_or_bytes, overwrite?)`
returns `true` or `Value::Error`. Arity is 3..=4; root/path are strings, payload
is text or bytes, and overwrite is a bool defaulting to false. Requires only
`filesystem-write`, including parent creation. Existing `write_file_atomic`
behavior is unchanged. This additive API is available from the Fence F12 source
commit; no release version is claimed until it is released.

Relative paths must contain normal nonempty components: no absolute/prefixed
paths, NUL, `.`, `..`, repeated separators, or trailing separator. Missing parents
are created. Symlink/reparse parents and stable final symlinks are rejected. The
normal file-write byte limit applies. Root is trusted ambient input. Errors use
`write_file_atomic_beneath[stage]` for filesystem stages; argument, capability and
size validation retain normal native diagnostics. See the security posture for
held-directory identity, concurrent movement, cleanup, and durability limits.

```kujo
write_file_atomic_beneath(".", "reports/check.json", "{}", true)
```

## POSIX package-manager mechanisms (since v1.5.0)

| Builtin | Signature | Arity | Result | Contract | Capability | Example |
| --- | --- | --- | --- | --- | --- | --- |
| `file_lock` | `file_lock(path, timeout_ms)` | exact 2 | int | POSIX advisory exclusive lock, no-follow user-owned regular file, no group/world write, 0–600000 ms, at most 64 active handles per process. | `filesystem-write` | `h := file_lock(".lock", 30000)` |
| `file_unlock` | `file_unlock(handle)` | exact 1 | bool | Release known process-local lock handle; unknown handles fail. | `filesystem-write` | `file_unlock(h)` |
| `symlink_atomic` | `symlink_atomic(target, destination)` | exact 2 | bool | POSIX atomic link publication, trusted parent required, refuses observed non-symlink destination. | `filesystem-write`, `filesystem-delete` | `symlink_atomic("generation", "./current")` |
| `path_owned` | `path_owned(path)` | exact 1 | bool | POSIX non-following metadata matches effective uid; symlinks return false. | `filesystem-read` | `ok := path_owned("private")` |
| `exec_process` | `exec_process(argv, options)` | exact 2 | does not return on success | POSIX process replacement, exact argv, inherited cwd/stdio, explicit env/env_deny, no shell parsing, 65536 arguments/8 MiB cap. | `process-exec` | `exec_process(["tool", ""], {})` |

All five share the native implementation between VM and interpreter and fail
explicitly on unsupported platforms. See STANDARD_LIBRARY_REFERENCE.md for
lifecycle, environment and concurrency details.

### Bounded confined directory pages (preview, since v1.5.0)

`list_dir_beneath(root, relative_directory, after, suffix, limit, max_entries)`
requires filesystem-read and returns `{names, next_cursor, truncated, scanned}`.
It opens every directory component without following symlinks/reparse points
relative to a trusted ambient root, then enumerates through that held directory.
The root itself must be trusted, as with `read_file_beneath`.

`limit` is 1..1000; `max_entries` is 1..100000. Every directory entry counts
against the scan ceiling, including names not matching the suffix. Exceeding
that ceiling returns an error, never a misleading partial page. Memory retains
only the smallest `limit+1` matching names after the cursor. Ordering and cursors
use names with the supplied suffix removed; returned names retain the suffix.
An empty suffix selects all names. No entry content or symlink target is read.
Invalid UTF-8 names, bad types/bounds/paths, and directory I/O failures fail closed.
Pagination is deterministic for a stable directory, not a filesystem snapshot.
Concurrent insertions before the cursor require starting a new traversal.

### Bounded standard input

`read_stdin(max_bytes)` reads UTF-8 from standard input until EOF, preserving all
whitespace. The integer limit must be 1 through 8,388,608 bytes. At most limit + 1
bytes are consumed before overflow is rejected. Invalid UTF-8 and read failures
are errors, never silently truncated or replaced. Like `input`, this uses the
explicit process input stream and requires no ambient filesystem capability.
The caller must close stdin and enforce a process deadline: the byte limit is
not a timeout for a producer that stalls before EOF.

`digest_file_beneath` returns `{"sha256": "<lowercase hex>", "bytes": <integer>}`
from one opened regular-file handle, using a 64 KiB buffer. It consumes at most
max_bytes + 1 bytes and rejects overflow, links, and non-regular files. The root
must be trusted. A same-handle digest does not provide snapshot isolation against
concurrent in-place writes; immutable artifacts or quiesced writers are required.

### Directory durability barrier (POSIX preview)

`sync_directory_beneath(root, relative_directory)` opens a directory beneath a
trusted root with no symlink traversal and calls the operating system's directory
`fsync` barrier. `"."` selects the trusted root itself; other relative paths must
have ordinary components (no traversal, absolute paths or symlinks). It returns
`true` only after successful sync. It requires `filesystem-write` in both VM and
interpreter; unsupported platforms fail explicitly.

This operation publishes and deletes nothing. A failure, including
`sync_directory_beneath[durability_unconfirmed]`, means durability was not
confirmed; it does **not** roll back or negate any preceding publication. Callers
must retain transaction evidence and distinguish an already published file from
an unconfirmed barrier. No process-wide sync or arbitrary delay is substituted.

For a newly created directory, sync its parent entry; for an atomically written
file, sync the containing directory after the file content has been synced; for
unlink, sync the containing directory after deletion. Persist a journal before
publishing its targets and persist those targets before deleting the journal.
A later successful sync can confirm preceding namespace changes. These guarantees
are subject to operating system, filesystem and storage hardware honoring sync;
this is not an assurance against hardware failure or a multi-tenant sandbox.


### Native absolute path syntax

`path_is_absolute(path)` is a pure check using the runtime operating system's
path rules. It does not read the filesystem, resolve symlinks, require existence,
or establish authority. NUL-containing strings return false. On Windows,
drive-relative paths (`C:relative`) and root-relative paths (`\relative`) are
not absolute; drive-qualified and UNC paths follow native rules. On POSIX,
Windows drive syntax is relative. Available in the development runtime; not in
the released 1.6.0 binaries.

### Compound capabilities and shared arithmetic

The inventory lists every required capability. `copy_file`,
`io_copy_range`, `zip_add_file`, `zip_add_dir`, `unzip`,
`ssg_read_render_and_write_pages`, and `gif_to_webp` require filesystem read as
well as write. `gif_to_webp` also requires process execution. `os_environ` requires
environment read. See the security posture's hardening corrections for migration.

`shared_add_int` uses checked signed 64-bit addition. Overflow is a catchable
runtime error and leaves the shared integer unchanged; it does not poison the
shared store or wrap in optimized builds.

The fused SSG renderer keeps one idle worker pool and reuses page-name tables
for one batch size, up to 65,536 pages. Larger batches are still rendered with
page-name storage scoped to the active call.

### Explicit numeric formatting and wrapping

- `format_fixed(value, precision)` returns fixed decimal text with exactly
  `precision` fractional digits (integer 0–100), no grouping or locale effects.
  Integers retain all 64 bits. Finite floats round their binary floating-point
  value to nearest, ties to even; trailing zeros and negative zero are retained.
  Precision zero omits the decimal point. Non-finite numbers and invalid types
  or precision are errors. Existing `format` is unchanged.
- `wrapping_add(left, right)`, `wrapping_sub(left, right)`, and
  `wrapping_mul(left, right)` accept exactly two integers and return signed
  two's-complement results modulo 2^64. Ordinary operators remain checked.
  For unsigned 32-bit results, explicitly mask with `bit_and(result, 4294967295)`.
  Existing bit shifts are unchanged: shift counts must be in 0–63 and `bit_shr`
  is an arithmetic (sign-extending) shift. These APIs require no capabilities.

### Headerless CSV

`parse_csv_rows(text)` returns an array of rows, each an array of strings. It accepts an optional leading UTF-8 byte-order mark. Every
record is data; leading zeros, decimal spelling, whitespace and empty fields are
preserved. Use explicit numeric conversion when needed. Commas delimit fields;
quoted fields support doubled quotes and embedded newlines. CRLF, LF and CR
record endings are accepted; empty lines are skipped. All records must have the
same field count. Invalid/unclosed quotes, inconsistent widths, non-string input,
input over 8 MiB or more than 1,000,000 total fields return errors. This pure API
requires no capabilities. `parse_csv` retains its header-based dictionary and
numeric-conversion behavior.

### Regex callback replacement

`regex_count(text, pattern)` counts non-overlapping matches with the same Unicode
and inline-flag semantics as `regex_find_all`, including empty matches at valid
Unicode boundaries. It allocates no result array or matched substrings. Invalid
patterns raise an error. The shared regex cache retains at most 32 compiled
patterns (keys up to 4096 bytes); larger patterns compile without retention.
Cache eviction can still cause recompilation; this is not an explicit compiled
regex handle or a promise that all patterns remain resident.

`regex_replace_with(text, pattern, callback)` invokes a synchronous Kujo or native
function once for each non-overlapping match, in text order. Its single argument
is an array: group 0 is the complete match, followed by numbered captures;
unmatched optional groups are `null`. The returned string is inserted literally
(no `$` expansion). Zero-length matches advance on Unicode boundaries, including
the final boundary. No matches returns unchanged text without calling the function.
Invalid patterns, non-callables, wrong callback return types and callback errors
fail the operation. Callback errors stop further calls; callback side effects
already performed remain. Ordinary capability and call-depth checks apply.
Input, output and the combined captured text per match are each limited to 8 MiB;
at most 1,000,000 matches are replaced. `regex_replace` remains unchanged.

### Ordered sets

`Set(items)` preserves the first occurrence of each value. `set_union(left, right)`
keeps the left set's order and appends new values in right-set order.
`set_intersect(left, right)` and `set_difference(left, right)` preserve left-set
order. Large inputs containing only integers, booleans, strings and null can use
a temporary membership index. Inputs containing floats or other value types use
the runtime's ordinary equality checks, including comparisons across numeric types.

### Comparator sorting

`sort_by(items, comparator)` returns a new array sorted by a synchronous Kujo or
native function taking two elements and returning an integer: negative means
before, zero means tied, positive means after. Ties preserve input order. Empty
and single-element inputs do not invoke the comparator. The input is unchanged;
callback side effects are not rolled back. Invalid arguments, non-integer results
and callback errors fail immediately, without publishing a partial result.
Ordinary capability and call-depth checks apply. Existing arrays are not subject
to the `range` construction limit. Stable merge sorting uses O(n log n) comparisons and O(n) index storage;
returned elements retain value-copy semantics. Comparators must define consistent
ordering; inconsistent results have unspecified ordering but cannot cause a native
sort panic or unbounded comparison loop.

### UTF-8 bytes and indexed writes

`utf8_encode(text)` converts a string directly to its UTF-8 bytes, including NULs.
`utf8_decode(data)` strictly decodes bytes; malformed, overlong, surrogate, and
truncated sequences raise an error identifying the first invalid byte offset.
Neither operation changes its input. Both accept empty values and take linear
time in the input length. No normalization or replacement characters are added.

Mutable byte bindings support `data[index] = value`, including nested paths.
Indices must be integers (negative indices count from the end), and assigned
values must be integers from 0 through 255. Failed writes preserve the old value.
Byte values share storage on reads and copies; writing detaches shared storage,
so other bindings and closure snapshots retain their contents. Slices and
concatenation produce independent values. Use an explicitly encoded byte buffer
for sequential UTF-8 byte processing; string indexing remains Unicode-scalar
indexing and can require a scan.

### Collection ownership and update costs

Arrays, nested array rows, and queues retain value semantics: changing a mutable
binding never changes a retained copy or closure snapshot. For ordinary rebinding
such as `items = push(items, expression)` (also `append` and builtin aliases), the
runtimes can reuse unaliased array storage after evaluating the call operands.
A shadowed callable or a destination changed during argument evaluation follows
the ordinary call path. Retained aliases still trigger copy-on-write.

User-defined helpers can also reuse storage in function-local assignments such as
`items = edit(items, index)`. All operands are evaluated first. Only mutable local
bindings with unchanged storage and no active local exception handler are eligible.
An initial `mut result := items` inside a helper can consume the parameter when
lexical analysis proves it is never read again. Aliases and closure snapshots keep
their original values. Globals, captured bindings, async/generator calls, and
non-rebinding expressions retain the ordinary ownership path. Imported VM-to-AST
arguments, VM callback results, and awaited results retain their collection
representations without recursively normalizing the graph. Interpreter dictionary
operations accept all runtime representations directly. Actual writes still use
copy-on-write and may materialize a specialized dictionary; spread and rest patterns
still copy the requested entries. Struct clones share immutable field storage;
field mutations detach shared storage, preserving value snapshots without cloning
entire subtrees on reads. Fixed dictionary clones still copy their immediate
values, so this is not a constant-time guarantee for every helper call.

In function scopes, adjacent `let pair := pop(state.items)` followed by
`state.items = pair[0]` can reuse unique array storage; the same applies to
`remove(map, key)` and indexed paths. The runtimes verify the native callable,
mutable destination and storage identity after evaluating arguments. Literal or
variable indices are eligible; index expressions that execute code, a pair name
that shadows an index, and nonadjacent write-back use ordinary functional calls.
Retained aliases, closures and result pairs keep their snapshots. Specialized
dictionaries may still convert representation on their first deletion.

For bytes, `buffer = concat(buffer, chunk)` can reuse unaliased capacity, including
struct fields and indexed destinations. Arguments and target indices retain their
ordinary evaluation order. The runtime checks the native callable and destination
identity before consuming the temporary input reference. Retained copies still
detach, self-concatenation retains its original input, and array concatenation
keeps its existing returned-copy behavior. Byte growth does not remove allocation
costs when capacity expands or a snapshot must be retained.

Nested assignments validate the complete path before editing unique rows, keeping
failed writes atomic. Queues use shared immutable storage: cloning, `queue_size`,
and `queue_peek` are constant time in queue length; enqueue is constant time apart
from validating the inserted value, and dequeue is amortized constant time with
occasional cached linear reversal. `queue_to_array` remains linear. These costs
exclude cloning an individual compound element when returning it. See
[collection profiling](COLLECTION_PROFILING.md) for measured cases and limits.

PostgreSQL db_query and db_execute also accept an explicit params array followed by "diagnostics" for [structured statement outcomes](POSTGRES_TLS_POOL.md#structured-statement-outcomes). Check ok before consuming value.

The [embedded std.find module](find/README.md#standard-library) exports these discovery operations as `open`, `next`, `close`, `visit` and `collect`.

### Experimental record plans

With null initial state, `io_record_fold` also accepts a declarative operator
in place of the callback. All operators share the file permission check,
record limits and cancellation behavior. The result has count, emitted and
last (null on empty input). These operators avoid a VM callback per record
for static paths or field positions. Language parsing stays in Kujo.

- `["count"]` counts text records and preserves the last.
- `["emit_json", ["get", path]]` emits a compact JSON line per value. Path
  is an array of string keys or integer indices. `["build", pairs]` instead
  builds an object from [name, path] pairs. Last is the final projection.
- `["sum_fields", delimiter, key, value, convert]` returns totals keyed
  by a field, charging 64 bytes plus key size per group against 8 MiB.
  Short decimal integers add directly. Other text uses convert(text).
- `["emit_field", delimiter, column, divisor, comparison, target, output, fallback]`
  selects a field for output with a newline. Fields are one-based, with
  zero selecting the whole record. A space splits on whitespace. A nonzero
  divisor takes the integer remainder before comparison. Use all, ==, !=,
  >, >=, < or <=. For other than short integer input, the supplied
  fallback(text, divisor, comparison, target) decides inclusion.

### Scripting helpers

- `read_json` and `read_jsonl` use the existing bounded UTF-8 reader.
  JSONL accepts up to one million records with LF or CRLF and an optional final newline. Empty input gives
  an empty array. Invalid lines, including blank records, fail with a 1-based
  line number. `write_json` and `write_jsonl` use the existing 8 MiB file
  limit and refuse existing paths. JSONL expects an array and terminates
  each encoded record with LF. `print_json` prints one compact JSON value.
- Record helpers require a present field on every row. Grouping, counting,
  indexing and deduplication use dictionary keys (integers share their decimal
  string spelling). Groups retain input order, indexing keeps the last row
  and distinct keeps the first. `sum_by` checks integer overflow and promotes
  mixed sums to float. `pluck` returns the selected values in order.
- `sort_by_key` sorts ascending on numeric or string fields. `top_k` sorts
  descending, accepts nonnegative integer k and caps at row count.
  `weighted_rank` orders descending by the floating-point dot product of
  numeric fields and dictionary weights evaluated in sorted field order.
  All three preserve input order on ties and return rows.
- `windows(items, size)` retains the original sliding full-window semantics.
  `windows(items, size, stride, partial)` takes positive integer size and
  stride and a Boolean for retaining every short tail. Three arguments
  remain invalid. `batches(items, size)` uses stride equal to size and
  includes the last partial batch. `text_chunks(text, width, stride)`
  splits on whitespace and joins words with single spaces, retaining
  partials. The new forms cap total emitted elements at one million and
  text output at 8 MiB.
- `fit_budget(costs, limit, prefixCount)` uses nonnegative integer costs,
  preserves the requested prefix, then retains the longest contiguous
  nonoverlapping suffix fitting the remaining budget. It returns costs
  in input order and rejects an oversized or unaffordable prefix.

### Directed graphs and record queries

`graph_bfs(edges, start)` visits each reachable node once, beginning with
`start`. Each edge is a directed pair of integer IDs. IDs can be negative
or sparse. Neighbors follow input order, including when multiple shortest
routes tie. `shortest_path(edges, start, end)` returns the first shortest
unweighted path including both endpoints, `[start]` for identical endpoints
and `[]` for unreachable destinations. Both validate every edge. Traversal
limits edges and discovered nodes to one million each.

Use `config_flag(settings, "verbose")` for opt-in features in versioned JSON.
A new file may ship with `"verbose": true` while existing files without
that key keep their old behavior. Explicit false is respected. Null,
numbers and strings are rejected. For per-key overrides, use
`get(get(settings, "limits", {}), name, base)` to preserve zero values.
The default supplied to `get` still applies to missing keys exactly as written.

`lookup_many(mapping, keys, fallback)` accepts text and integer keys, retains
duplicates and preserves stored nulls. Only absent keys use the fallback.
`where_eq(rows, field, value)` retains rows in order using Kujo equality.
`sum_field(rows, field)` sums numeric fields with checked integer addition,
promoting mixed sums to finite floats. Empty input totals zero. Both record
helpers require the field on every row. For example,
`sum_field(where_eq(rows, "status", "ok"), "cost")` totals successful records.

## Runtime foundations

These modules export aliases to the same builtins on both runtimes. Handles
are interpreter-local integers. Close resources before leaving their scope.
At most 64 resources can be live. Closed IDs are never recycled in an interpreter.

- `std.stream` drops the `stream_` prefix. Open input or output (append or
  truncate), or use standard("stdin"), standard("stdout") or standard("stderr").
  Read returns bytes through the delimiter byte inclusive, or a buffered chunk
  for null. EOF returns null. Limits are 1 through 8 MiB in bytes. Oversized
  records fail after consuming the first excess byte. Write accepts bytes or
  UTF-8 strings up to 8 MiB. Seek is absolute on files. Close flushes writers
  and releases the handle without closing global standard descriptors.
- `std.fs` retains the full builtin names. Paths are lexical and globs respect
  component boundaries. Tree operations take trusted, stable UTF-8 directory
  trees, reject detected links and special entries, and sort by native path.
  Limits are 128 levels, 32768 entries and an 8 MiB path budget. Copy creates
  a new destination and never replaces files. Errors may leave partial output.
  Use confined APIs when other processes may replace entries. Watch roots resolve at start and stay fixed across directory changes. Poll compares
  type, size and modification time against the last successful snapshot and
  returns changed relative paths. Intervening changes can coalesce or disappear.
  Overflow fails without advancing the snapshot. Cancel frees it immediately.
- `std.process` drops `child_`. Start takes an argv array. Write queues bytes
  (false means retry later), eof closes stdin after queued writes. Read drains
  stdout or stderr, returning empty bytes while pending and null at EOF. Drain
  regularly to stay below 8 MiB pending per pipe. Wait accepts 0–86400000 ms,
  returns null on timeout, exit code on completion or -1 for signal termination.
  Wait reports failed queued writes before returning an exit status. Successful
  writes indicate pipe delivery only.
  Call cancel to terminate and reap or release a completed handle.
- `std.terminal` drops `terminal_`. Size returns [columns, rows] or null for
  redirected stdout. Key requires terminal stdin, temporarily enters raw mode
  and returns [key name, modifier bits] or null after 0–60000 ms. A concurrent
  reader fails. Raw-mode restoration failures surface as errors. Use is_tty on each stream before displaying interactive content.

### Filesystem workload measurements

Each interpreter can reuse its most recently compiled glob for consecutive
calls with the same pattern. Every path is matched independently. Tree
listing needs entry types only. Watches still take a fresh snapshot at
each poll and compare paths in native component order. An unchanged tree
therefore still incurs directory and metadata reads.

To compare two builds, run
`node benchmarks/runtime-fs/measure.mjs path/to/old/kujo path/to/new/kujo`.
The optional Node harness creates a temporary 4,128-entry tree, runs Kujo
scripts in the VM and validates the results. It alternates executable order
and prints one JSON record per build and workload. The executable index is
zero-based. Timings include startup. Use the same build profile for both.
