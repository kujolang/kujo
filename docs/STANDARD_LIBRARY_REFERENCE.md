# Standard Library Reference (v1.0.0)

Status: stable v1.0.0 reference
Last updated: 2027-01-01

This is the canonical native standard library reference for the builtins that
are registered in the stable v1 release. The exhaustive
machine-checkable inventory remains [STANDARD_LIBRARY.md](STANDARD_LIBRARY.md);
this reference groups the same runtime surface by user-facing workflow and calls
out readiness boundaries, capability gates, aliases, and sharp edges.

Tier definitions:

- `stable`: expected to remain backward-compatible across v1 patch/minor releases
- `preview`: available and documented, but may evolve with additional edge-case hardening
- `experimental`: available for advanced workflows, with higher change risk before post-v1 hardening

v1 contract policy for tiers:

- `stable`: in-scope for v1 compatibility guarantees.
- `preview`: in-scope for v1 usage, but not frozen; behavior may tighten during v1 hardening and must be treated as non-guaranteed until promoted.
- `experimental`: explicitly non-guaranteed for v1 compatibility commitments; available for advanced workflows only and may change or be restricted without stability guarantees.

Release boundary: Kujo `v1.0.0` is stable, while `preview` and `experimental` tiers retain the narrower guarantees defined above.
Deferred/non-goal policy source: `docs/V1_SCOPE.md`.

Source of truth:

- runtime registration and dispatch are implemented in `src/interpreter/mod.rs`
- builtin name inventory is returned by `Interpreter::get_builtin_names()`
- as of 2026-12-28, the runtime registers 505 builtin names plus `PI`, `E`, and the legacy `null` value binding
- arity and capability metadata are contract-tested against [STANDARD_LIBRARY.md](STANDARD_LIBRARY.md)

Recently promoted helper surfaces worth calling out:

- `eprint(...)` for stderr-friendly output when you want normal stdout reserved for machine-readable data.
- `bit_and(...)`, `bit_or(...)`, `bit_xor(...)`, `bit_not(...)`, `bit_shl(...)`, and `bit_shr(...)` for masks, flags, and other low-level integer work.
- `type_of(...)` and `is_truthy(...)` for runtime introspection in dynamic scripts.
- `pad_start(...)` and `pad_end(...)` for aligned CLI output and human-readable reports.
- `read_file_lossy(...)`, `path_is_symlink(...)`, and `sha256_file(...)` for practical filesystem workflows that need tolerant reads, symlink checks, and integrity validation.

For wrapper-to-native mappings, see [HELPER_DISCOVERY_COOKBOOK.md](HELPER_DISCOVERY_COOKBOOK.md).

Readiness summary:

- Stable everyday surface: printing, formatting, string helpers, array/dict helpers, JSON, hashing, path inspection, filesystem basics, process result structs, deterministic vector math, token estimation, and core type/introspection helpers.
- Preview practical surface: host-effect helpers, HTTP, AI record/replay helpers, structured-data formats, regex, random/time helpers, assertions, image/archive helpers, collections, concurrency, async helpers, and database basics.
- Experimental/high-change surface: low-level TCP/UDP, HTTP server/listener APIs, database pooling internals, process pipelines, and asymmetric/symmetric crypto helpers beyond hashes/password verification.
- Internal surface: `__vm_for_iterable` is registered for VM/runtime lowering and appears in inventories for completeness; application code should not depend on it.

## Core IO and Formatting

| Function | Tier | Example |
| --- | --- | --- |
| `print` | stable | `print("hello")` |
| `println` | stable alias | `println("hello")` |
| `eprint` | stable | `eprint("warning")` |
| `input` | preview | `name := input("name: ")` |
| `format` | stable | `line := format("{}-{}", ["a", 1])` |

`print` and `println` write newline-terminated text to stdout. `eprint`
writes to stderr so scripts can keep stdout reserved for machine-readable JSON.
All three are variadic.

## Streams, filesystem watches, child processes and terminals

Use the corresponding embedded modules for shorter names. The [runtime
foundations guide](STANDARD_LIBRARY.md#runtime-foundations) describes the
permissions, bounds, EOF and cancellation contracts. The examples refer
to handles returned by the corresponding open or start operation.

| Function | Tier | Example |
| --- | --- | --- |
| `stream_input` | preview | `stream_input("input")` |
| `stream_output` | preview | `stream_output("out",false)` |
| `stream_standard` | preview | `stream_standard("stdin")` |
| `stream_read` | preview | `stream_read(h,4096,10)` |
| `stream_write` | preview | `stream_write(h,"ok")` |
| `stream_seek` | preview | `stream_seek(h,0)` |
| `stream_flush` | preview | `stream_flush(h)` |
| `stream_close` | preview | `stream_close(h)` |
| `path_normalize` | preview | `path_normalize("a/../b")` |
| `path_relative` | preview | `path_relative("a/b","a")` |
| `glob_match` | preview | `glob_match("*.txt","x.txt")` |
| `tree_list` | preview | `tree_list(".")` |
| `tree_copy` | preview | `tree_copy("a","b")` |
| `watch_start` | preview | `watch_start(".")` |
| `watch_poll` | preview | `watch_poll(w)` |
| `watch_cancel` | preview | `watch_cancel(w)` |
| `child_start` | preview | `child_start(["kujo","--version"])` |
| `child_write` | preview | `child_write(h,"ok")` |
| `child_eof` | preview | `child_eof(h)` |
| `child_read` | preview | `child_read(h,"stdout")` |
| `child_wait` | preview | `child_wait(h,1000)` |
| `child_cancel` | preview | `child_cancel(h)` |
| `terminal_is_tty` | preview | `terminal_is_tty("stdin")` |
| `terminal_size` | preview | `terminal_size()` |
| `terminal_key` | preview | `terminal_key(1000)` |

## Strings and Text

| Function | Tier | Example |
| --- | --- | --- |
| `len` | stable | `size := len("abc")` |
| `substring` | stable | `part := substring("abcdef", 1, 4)` |
| `substr` | stable alias | `part := substr("abcdef", 1, 4)` |
| `to_upper` | stable | `v := to_upper("hello")` |
| `upper` | stable alias | `v := upper("hello")` |
| `to_lower` | stable | `v := to_lower("HELLO")` |
| `lower` | stable alias | `v := lower("HELLO")` |
| `capitalize` | stable | `v := capitalize("kujo")` |
| `trim` | stable | `v := trim("  hi  ")` |
| `trim_start` | stable | `v := trim_start("  hi")` |
| `trim_end` | stable | `v := trim_end("hi  ")` |
| `escape_xml` | stable | `safe := escape_xml("<tag>")` |
| `render_markdown` | preview | `html := render_markdown("# Title")` |
| `render_listing_card` | preview | `html := render_listing_card(route, title, excerpt, image, terms, label)` |
| `render_layout_native` | preview | `html := render_layout_native(template, settings, route, title, description, navigation, content, meta)` |
| `contains` | stable | `ok := contains("abcdef", "cd")` |
| `replace_str` | stable | `v := replace_str("a-b", "-", "_")` |
| `replace` | stable alias | `v := replace("a-b", "-", "_")` |
| `split` | stable | `parts := split("a,b", ",")` |
| `join` | stable | `text := join(["a", "b"], ",")` |
| `starts_with` | stable | `ok := starts_with("abc", "a")` |
| `ends_with` | stable | `ok := ends_with("abc", "c")` |
| `index_of` | stable | `i := index_of("abc", "b")` |
| `repeat` | stable | `v := repeat("ha", 3)` |
| `char_at` | stable | `ch := char_at("kujo", 1)` |
| `is_empty` | stable | `ok := is_empty("")` |
| `count_chars` | stable | `n := count_chars("kujo")` |
| `pad_left` | stable | `v := pad_left("kujo", 6, "0")` |
| `pad_right` | stable | `v := pad_right("kujo", 6, ".")` |
| `pad_start` | stable alias | `v := pad_start("kujo", 6, "0")` |
| `pad_end` | stable alias | `v := pad_end("kujo", 6, ".")` |
| `lines` | stable | `rows := lines("a\nb")` |
| `words` | stable | `parts := words("hello kujo")` |
| `str_reverse` | stable | `v := str_reverse("abc")` |
| `slugify` | preview | `slug := slugify("Hello World")` |
| `truncate` | preview | `v := truncate("abcdef", 4, "...")` |
| `to_camel_case` | preview | `v := to_camel_case("hello_world")` |
| `to_snake_case` | preview | `v := to_snake_case("helloWorld")` |
| `to_kebab_case` | preview | `v := to_kebab_case("helloWorld")` |
| `ssg_render_pages` | preview | `pages := ssg_render_pages(content, template, settings)` |
| `ssg_build_output_paths` | preview | `paths := ssg_build_output_paths(routes, "dist")` |
| `ssg_render_and_write_pages` | preview | `receipt := ssg_render_and_write_pages(pages, "dist")` |
| `ssg_read_render_and_write_pages` | preview | `receipt := ssg_read_render_and_write_pages(cfg)` |

Padding reaches a target width in Unicode characters and returns the original
string when it is already wide enough. Negative or non-finite widths are
errors; an empty pad string uses a space and a multi-character pad string uses
its first character. `slugify` lowercases text, retains Unicode alphanumerics,
maps whitespace/underscores to hyphens, removes other punctuation, and trims
edge hyphens.

`render_markdown(...)` escapes raw HTML text and replaces unsafe Markdown
link/image target schemes with `#`; use `html_response(...)` only for
intentionally raw HTML response bodies.

Predicate semantics note:

- `contains`, `starts_with`, `ends_with`, and `has_key` currently return `1`/`0`.
- Prefer explicit comparisons in control paths (for example `contains(text, "x") == 1`).

## Arrays and Collection Helpers

| Function | Tier | Example |
| --- | --- | --- |
| `push` | stable | `arr := push([1, 2], 3)` |
| `append` | stable alias | `arr := append([1, 2], 3)` |
| `pop` | stable | `last := pop([1, 2, 3])` |
| `insert` | stable | `arr := insert([1, 3], 1, 2)` |
| `remove` | stable | `arr := remove([1, 2, 3], 2)` |
| `remove_at` | stable | `arr := remove_at([1, 2, 3], 1)` |
| `clear` | stable | `arr := clear([1, 2])` |
| `slice` | stable | `part := slice([1, 2, 3, 4], 1, 3)` |
| `concat` | stable | `all := concat([1], [2, 3])`; byte-safe: `raw := concat(bytes([0]), bytes([255]))` |
| `bytes_is_ascii` | stable | `safe := bytes_is_ascii(bytes([0, 127]))` |
| `byte_length` | stable | `octets := byte_length("é")` |
| `map` | stable | `out := map([1, 2], func (x) { return x * 2 })` |
| `filter` | stable | `out := filter([1, 2, 3], func (x) { return x > 1 })` |
| `reduce` | stable | `sum := reduce([1, 2, 3], 0, func (a, b) { return a + b })` |
| `find` | stable | `first := find(items, func (x) { return x > 1 })` |
| `sort` | preview | `out := sort([3, 1, 2])` |
| `reverse` | preview | `out := reverse([1, 2, 3])` |
| `unique` | preview | `out := unique([1, 1, 2])` |
| `sum` | preview | `total := sum([1, 2, 3])` |
| `any` | preview | `ok := any(items, func (x) { return x > 0 })` |
| `all` | preview | `ok := all(items, func (x) { return x > 0 })` |
| `chunk` | preview | `out := chunk([1, 2, 3, 4], 2)` |
| `flatten` | preview | `out := flatten([[1], [2, 3]])` |
| `zip` | preview | `out := zip([1, 2], ["a", "b"])` |
| `enumerate` | preview | `out := enumerate(["a", "b"])` |
| `take` | preview | `out := take([1, 2, 3], 2)` |
| `skip` | preview | `out := skip([1, 2, 3], 1)` |
| `windows` | preview | `out := windows([1, 2, 3], 2)` |
| `range` | stable | `nums := range(0, 5)` |

Collection update semantics:

- Helpers like `push`, `insert`, `remove_at`, `concat`, and `map` return updated values.
- Reassign the result when building arrays iteratively (`items = push(items, value)`).
- `index_of(bytes([13, 10]), bytes([10]))` performs a raw-octet-safe byte search and returns `1`.
- `bytes_is_ascii(bytes([0, 127]))` performs a native bounded 7-bit check without text decoding.

## Output and Report Conventions

Kujo currently exposes low-level output primitives (`print`) rather than a built-in report DSL.
For scripts that emit many status lines, prefer local intent helpers to reduce repetitive mechanics:

```kujo
func section(title) { print(""); print("== " + title + " ==") }
func kv(label, value) { print("  " + label + ": " + value) }
func item(text) { print("  - " + text) }
```

Guideline:

- Small scripts: direct `print(...)` is fine.
- Multi-step CLI/report scripts: use local helpers for section/kv/list rendering.
- Machine-readable contracts: emit `to_json(...)` payloads on stdout and keep extra text minimal.

## Dicts and Structured Data

| Function | Tier | Example |
| --- | --- | --- |
| `keys` | stable | `k := keys({"a": 1, "b": 2})` |
| `values` | stable | `v := values({"a": 1, "b": 2})` |
| `items` | stable | `it := items({"a": 1})` |
| `has_key` | stable | `ok := has_key({"a": 1}, "a")` |
| `get` | stable | `v := get({"a": 1}, "a")` |
| `get_default` | stable | `v := get_default({"a": 1}, "b", 0)` |
| `merge` | preview | `m := merge({"a": 1}, {"b": 2})` |
| `update` | preview | `m := update({"a": 1}, {"a": 2})` |
| `invert` | preview | `m := invert({"a": 1, "b": 2})` |
| `parse_json` | stable | `obj := parse_json("{\"a\":1}")` |
| `parse_xml_bounded` | stable | `doc := parse_xml_bounded("<root/>", {})` |
| `to_json` | stable | `txt := to_json({"a": 1})` |
| `to_json_pretty` | stable | `txt := to_json_pretty({"a": 1})` |
| `json_schema_validate` | stable | `result := json_schema_validate(value, schema)` |
| `parse_toml` | preview | `cfg := parse_toml("x = 1")` |
| `to_toml` | preview | `txt := to_toml({"x": 1})` |
| `parse_yaml` | preview | `cfg := parse_yaml("x: 1")` |
| `to_yaml` | preview | `txt := to_yaml({"x": 1})` |
| `parse_csv` | preview | `rows := parse_csv("name\nkujo")` |
| `to_csv` | preview | `txt := to_csv([["name"], ["kujo"]])` |
| `encode_base64` | stable | `txt := encode_base64(bytes)` |
| `decode_base64` | stable | `bytes := decode_base64(txt)` |
| `decode_base64_utf8` | stable | `text := decode_base64_utf8(txt)` |
| `decode_charset` | stable | `text := decode_charset(raw, "iso-8859-1", 1024)` |
| `encode_uri_component` | stable | `part := encode_uri_component("café & tea")` |
| `decode_uri_component` | stable | `text := decode_uri_component("caf%C3%A9")` |

Access semantics:

- Dictionary/map-like values use bracket access (`obj["key"]`).
- Runtime structs (for example `ProcessResult`) use dot fields (`result.exitcode`).

JSON serialization is deterministic for map-like values: string-key dictionaries
sort lexicographically, integer-key dictionaries sort numerically, and fixed or
dense dictionaries preserve declaration/index order. `to_json_pretty` shares
the exact conversion and ordering rules and only changes whitespace. Both
reject non-finite floats; `secret("value")` serializes as `"***"`. Runtime
structs, functions, bytes, and other unsupported values are errors. `parse_json`
accepts any JSON root value but caps input at 8 MiB and nesting at 64 levels.

`parse_xml_bounded` returns a namespace-aware tree under absolute input, depth,
element, attribute, decoded-text, and copied-tree-string ceilings. Callers must
provide an options dictionary and may only lower those ceilings. It accepts XML 1.0 UTF-8 input,
preserves bounded text and CDATA, discards comments and processing instructions,
and rejects DTDs, non-predefined entity references, unresolved namespace prefixes,
duplicate expanded attribute names, multiple roots, and malformed documents.

Runnable contract example: [`examples/helper_hlp_015_canonical_json.kujo`](../examples/helper_hlp_015_canonical_json.kujo).

JSON Schema validation is local-only. It returns `{"valid": bool, "errors": [...]}`
for supported schemas and returns a runtime error for malformed schemas,
unsupported remote references, cyclic references, excessive recursion, excessive
validation nodes, oversized regex patterns, or arrays larger than the documented
limits in [STANDARD_LIBRARY.md](STANDARD_LIBRARY.md).

## Set, Queue, and Stack Collections

| Function | Tier | Example |
| --- | --- | --- |
| `Set` | preview | `s := Set()` |
| `set_add` | preview | `s := set_add(s, "a")` |
| `set_has` | preview | `ok := set_has(s, "a")` |
| `set_remove` | preview | `s := set_remove(s, "a")` |
| `set_union` | preview | `s := set_union(a, b)` |
| `set_intersect` | preview | `s := set_intersect(a, b)` |
| `set_difference` | preview | `s := set_difference(a, b)` |
| `set_to_array` | preview | `arr := set_to_array(s)` |
| `Queue` | preview | `q := Queue()` |
| `queue_enqueue` | preview | `q := queue_enqueue(q, "a")` |
| `queue_dequeue` | preview | `item := queue_dequeue(q)` |
| `queue_peek` | preview | `item := queue_peek(q)` |
| `queue_size` | preview | `n := queue_size(q)` |
| `queue_is_empty` | preview | `ok := queue_is_empty(q)` |
| `queue_to_array` | preview | `arr := queue_to_array(q)` |
| `Stack` | preview | `s := Stack()` |
| `stack_push` | preview | `s := stack_push(s, "a")` |
| `stack_pop` | preview | `item := stack_pop(s)` |
| `stack_peek` | preview | `item := stack_peek(s)` |
| `stack_size` | preview | `n := stack_size(s)` |
| `stack_is_empty` | preview | `ok := stack_is_empty(s)` |
| `stack_to_array` | preview | `arr := stack_to_array(s)` |

These constructors and helpers are ready for local scripts, examples, and test
fixtures, but remain preview because collection object shape and method aliases
may still be refined before a final frozen post-v1 compatibility policy.

## Types, Conversion, Assertions, and Secrets

| Function | Tier | Example |
| --- | --- | --- |
| `parse_int` | stable | `n := parse_int("42")` |
| `parse_float` | stable | `n := parse_float("3.14")` |
| `to_int` | stable | `n := to_int("42")` |
| `to_float` | stable | `n := to_float("3.14")` |
| `to_string` | stable | `s := to_string(42)` |
| `str` | stable alias | `s := str(42)` |
| `to_bool` | stable | `b := to_bool("true")` |
| `bytes` | preview | `b := bytes([104, 101, 108, 108, 111])` |
| `dict` | stable | `d := dict()` |
| `array` | stable | `a := array(1, 2, 3)` |
| `error` | stable | `err := error("bad input")` |
| `type` | stable | `kind := type(value)` |
| `type_of` | stable alias | `kind := type_of(value)` |
| `is_truthy` | stable | `ok := is_truthy(value)` |
| `is_int` | stable | `ok := is_int(value)` |
| `is_float` | stable | `ok := is_float(value)` |
| `is_string` | stable | `ok := is_string(value)` |
| `is_secret` | stable | `ok := is_secret(value)` |
| `is_bool` | stable | `ok := is_bool(value)` |
| `is_array` | stable | `ok := is_array(value)` |
| `is_dict` | stable | `ok := is_dict(value)` |
| `is_null` | stable | `ok := is_null(value)` |
| `is_function` | stable | `ok := is_function(value)` |
| `assert` | stable | `assert(ok)` |
| `debug` | stable | `debug(value)` |
| `assert_equal` | preview | `assert_equal(actual, expected)` |
| `assert_true` | preview | `assert_true(ok)` |
| `assert_false` | preview | `assert_false(ok)` |
| `assert_contains` | preview | `assert_contains(text, "needle")` |
| `secret` | stable | `token := secret(env_required("TOKEN"))` |
| `reveal` | stable | `plain := reveal(token)` |

Secret redaction contract:

- `secret(value)` wraps a string in a redacted runtime value.
- Printing, debug formatting, JSON/TOML/YAML/CSV serialization, errors, and AI cassette request metadata render secrets as `***` or `Secret(***)`.
- Secrets compare by inner string value and clone like ordinary runtime values; `reveal(secret_value)` is the documented escape hatch for plaintext.
- `options.api_key` for AI helpers accepts a plain string or a secret; cassettes and error-body excerpts redact configured keys and sensitive authorization headers.

## Math, Time, and Random

Use `vec_dot_int` for an integer dot product. It requires equal-length
integer vectors and reports overflow. `vec_dot` returns a float.

| Function | Tier | Example |
| --- | --- | --- |
| `abs` | stable | `v := abs(-1)` |
| `sqrt` | stable | `v := sqrt(9)` |
| `pow` | stable | `v := pow(2, 8)` |
| `floor` | stable | `v := floor(3.8)` |
| `ceil` | stable | `v := ceil(3.2)` |
| `round` | stable | `v := round(3.5)` |
| `min` | stable | `v := min(1, 2)` |
| `max` | stable | `v := max(1, 2)` |
| `sin` | stable | `v := sin(0)` |
| `cos` | stable | `v := cos(0)` |
| `tan` | stable | `v := tan(0)` |
| `log` | stable | `v := log(10)` |
| `exp` | stable | `v := exp(1)` |
| `bit_and` | stable | `mask := bit_and(6, 3)` |
| `bit_or` | stable | `mask := bit_or(4, 1)` |
| `bit_xor` | stable | `mask := bit_xor(6, 3)` |
| `bit_not` | stable | `mask := bit_not(0)` |
| `bit_shl` | stable | `mask := bit_shl(1, 3)` |
| `bit_shr` | stable | `mask := bit_shr(8, 1)` |
| `vec_dot` | stable | `score := vec_dot([1, 2], [3, 4])` |
| `vec_dot_int` | preview | `let score := vec_dot_int([1, 2], [3, 4])` |
| `vec_norm` | stable | `length := vec_norm([3, 4])` |
| `vec_normalize` | stable | `unit := vec_normalize([3, 4])` |
| `vec_cosine` | stable | `score := vec_cosine([1, 0], [0, 1])` |
| `vec_top_k` | stable | `matches := vec_top_k([1, 0], [[1, 0], [0, 1]], 1)` |
| `random` | preview | `v := random()` |
| `random_int` | preview | `v := random_int(1, 10)` |
| `random_choice` | preview | `v := random_choice(["a", "b"])` |
| `uuid_v4` | preview | `id := uuid_v4()` |
| `random_id` | preview | `id := random_id(12)` |
| `secure_random_token` | preview | `token := secure_random_token(32)` |
| `set_random_seed` | preview | `set_random_seed(42)` |
| `clear_random_seed` | preview | `clear_random_seed()` |
| `now` | stable | `t := now()` |
| `now_utc` | stable | `iso := now_utc()` |
| `now_unix` | stable | `seconds := now_unix()` |
| `now_utc_seconds` | stable alias | `seconds := now_utc_seconds()` |
| `current_timestamp` | stable | `ts := current_timestamp()` |
| `time` | stable alias | `ts := time()` |
| `time_us` | preview | `us := time_us()` |
| `time_ns` | preview | `ns := time_ns()` |
| `format_duration` | preview | `text := format_duration(1530)` |
| `format_date` | stable | `day := format_date(now_unix(), "YYYY-MM-DD")` |
| `format_date_tz` | stable | `local := format_date_tz(now_unix(), "YYYY-MM-DD HH:mm", "America/Detroit")` |
| `parse_date` | stable | `seconds := parse_date("1970-01-01", "YYYY-MM-DD")` |
| `parse_datetime` | stable | `seconds := parse_datetime("2026-09-16T09:30:00-04:00")` |
| `performance_now` | preview | `ms := performance_now()` |
| `elapsed` | preview | `dt := elapsed(start_ms, end_ms)` |

Time units are explicit: `now` and `now_unix` return Unix seconds,
`current_timestamp` returns Unix milliseconds, and `now_utc` returns a UTC
string in `YYYY-MM-DDTHH:mm:ssZ` form. `format_date` consumes Unix seconds;
use `now_unix()` rather than `current_timestamp()`. Its supported replacement
tokens are `ddd`, `YYYY`, `MM`, `DD`, `HH`, `mm`, and `ss`, where `ddd` is the
English abbreviated weekday. `parse_date` currently
accepts only `YYYY-MM-DD` and returns Unix seconds.
`format_date_tz` accepts an IANA time-zone identifier, uses the same timestamp
units and replacement tokens, and applies daylight-saving transitions. Invalid
identifiers fail instead of silently falling back to UTC.

Runnable contract example: [`examples/helper_hlp_007_text_time.kujo`](../examples/helper_hlp_007_text_time.kujo).

## File System and Paths

The examples in this section assume trusted mode. For untrusted scripts, start
with `kujo run --untrusted` and add only the required filesystem capability
flags (`--allow-fs-read`, `--allow-fs-write`, and/or `--allow-fs-delete`).

| Function | Tier | Example |
| --- | --- | --- |
| `read_file` | stable | `txt := read_file("notes.txt")` |
| `read_file_lossy` | stable | `txt := read_file_lossy("legacy.txt")` |
| `read_file_beneath` | preview | `txt := read_file_beneath("trusted", "docs/note.txt", 1048576)` |
| `read_binary_file_beneath` | preview | `blob := read_binary_file_beneath("trusted", "docs/file.pdf", 5000000)` |
| `read_binary_prefix_beneath` | preview (unreleased) | `prefix := read_binary_prefix_beneath("trusted", "src/main.kujo", 2000000)` |
| `write_file` | stable | `write_file("notes.txt", "hello")` |
| `write_file_atomic` | stable | `write_file_atomic("notes.txt", "hello", true)` |
| `write_file_atomic_beneath` | preview (unreleased) | `write_file_atomic_beneath(".", "reports/check.json", "{}", true)` |
| `sync_directory_beneath` | preview (POSIX) | `sync_directory_beneath(".", "reports")` |
| `append_file` | stable | `append_file("notes.txt", "more")` |
| `file_exists` | stable | `ok := file_exists("notes.txt")` |
| `read_lines` | stable | `rows := read_lines("notes.txt")` |
| `jsonl_query` | stable | `rows := jsonl_query("evidence.jsonl", {"filter_field": "provider", "filter_equals": "gsc", "max_rows": 100})` |
| `list_dir` | stable | `entries := list_dir(".")` |
| `list_dir_page` | preview | `page := list_dir_page("records", "", 100, ".json")` |
| `create_dir` | stable | `create_dir("tmp")` |
| `file_size` | stable | `bytes := file_size("notes.txt")` |
| `delete_file` | stable | `delete_file("old.txt")` |
| `rename_file` | stable | `rename_file("a.txt", "b.txt")` |
| `publish_file_noreplace` | preview | `receipt := publish_file_noreplace("private-spool/body", "blobs/body")` |
| `copy_file` | preview | `copy_file("a.txt", "b.txt")` |
| `read_binary_file` | preview | `blob := read_binary_file("in.bin")` |
| `write_binary_file` | preview | `write_binary_file("out.bin", blob)` |
| `io_read_bytes` | preview | `blob := io_read_bytes("in.bin")` |
| `io_write_bytes` | preview | `io_write_bytes("out.bin", blob)` |
| `io_append_bytes` | preview | `io_append_bytes("out.bin", blob)` |
| `io_read_at` | preview | `chunk := io_read_at("in.bin", 0, 16)` |
| `io_write_at` | preview | `io_write_at("out.bin", 0, blob)` |
| `io_seek_read` | preview | `chunk := io_seek_read("in.bin", 128, 32)` |
| `io_entry` | preview | `io_entry(".", false, true)` |
| `io_emit` | preview | `io_emit("ok")` |
| `io_record_fold` | preview | `io_record_fold(null, "json", 0, count_record)` |
| `io_file_metadata` | preview | `meta := io_file_metadata("in.bin")` |
| `io_set_permissions` | preview | `io_set_permissions("secret.txt", 384)` |
| `io_write_private_file` | preview | `io_write_private_file("secret.txt", text)` |
| `io_private_spool_open` | preview | `spool := io_private_spool_open("message.eml", 26214400, 384)` |
| `io_private_spool_write` | preview | `io_private_spool_write(spool, chunk)` |
| `io_private_spool_write_file_range` | preview | `io_private_spool_write_file_range(spool, "body.bin", 0, size, "base64-crlf")` |
| `io_private_spool_finish` | preview | `receipt := io_private_spool_finish(spool)` |
| `io_private_spool_abort` | preview | `io_private_spool_abort(spool)` |
| `io_truncate` | preview | `io_truncate("out.bin", 1024)` |
| `io_copy_range` | preview | `io_copy_range("in.bin", "out.bin", 0, 1024)` |

| `join_path` | stable | `p := join_path("a", "b")` |
| `dirname` | stable | `d := dirname("a/b.txt")` |
| `basename` | stable | `b := basename("a/b.txt")` |
| `path_exists` | stable | `ok := path_exists("notes.txt")` |
| `path_join` | stable alias | `p := path_join("a", "b")` |
| `list_dir_beneath` | preview | `page := list_dir_beneath(".", "records", "", ".json", 100, 100000)` |
| `copy_file_beneath` | preview | `receipt := copy_file_beneath("source", "media.bin", "backup", "media.bin", 4294967296)`; confined regular-file copy with a fixed 64 KiB buffer, atomic no-replace publication and exact copied-byte SHA-256/size receipt; requires filesystem read and write capabilities |
| `read_stdin` | preview | `request := read_stdin(1048576)`; exact UTF-8 through EOF, maximum 8 MiB, overflow rejected |
| `digest_file_beneath` | preview | `digest := digest_file_beneath("trusted", "article.pdf", 67108864)`; confined regular-file SHA-256 with a fixed 64 KiB read buffer |
| `path_is_absolute` | preview | `absolute := path_is_absolute("/tmp/example")` |
| `path_absolute` | preview | `p := path_absolute(".")` |
| `path_is_dir` | stable | `ok := path_is_dir(".")` |
| `path_is_file` | stable | `ok := path_is_file("a.txt")` |
| `path_is_symlink` | stable | `ok := path_is_symlink("link")` |
| `path_extension` | stable | `ext := path_extension("a.txt")` |
| `os_getcwd` | stable | `cwd := os_getcwd()` |
| `os_chdir` | preview | `os_chdir("work")` |
| `os_rmdir` | preview | `os_rmdir("empty-dir")` |
| `os_environ` | preview | `vars := os_environ()` |

`read_file_beneath` and `read_binary_file_beneath` open the trusted root once,
then traverse every untrusted relative component through directory handles
without following symbolic links or Windows reparse points. Absolute paths,
`.` and `..`, non-regular final objects, and reads above the caller limit fail
closed. The caller limit must be between 1 byte and the runtime's 8 MiB file
I/O ceiling. The text variant also requires valid UTF-8. Both variants require
`filesystem-read` and share the same native implementation in interpreter and
VM execution. They do not prevent an actor with write access from changing the
contents of a regular file after its handle has been opened.

`read_binary_prefix_beneath` separately reads up to the caller's nonnegative
`max_bytes` limit from one regular-file handle rooted at `root`, even if the
file itself is larger. Relative in-root file or directory symlinks may resolve
on Unix; Windows junction traversal and absolute symlink targets are not
supported by the capability resolver. A caller may separately canonicalize an
in-root alias and supply its target-relative path, but each actual read remains
rooted. Escapes, non-regular objects, and invalid paths fail closed. Callers
must keep the
trusted root path stable: a separate actor replacing the root itself before
the root handle opens is outside this API's containment guarantee. Contents
of an opened regular file can still change during the read.

Write-file overwrite contract:

`sync_directory_beneath` requires `filesystem-write` and synchronizes an opened
directory beneath a trusted root, rejecting symlinks in relative components.
It publishes and removes nothing. Failure leaves the durability of preceding
namespace changes unconfirmed; it does not undo those changes. Success depends
on the OS/filesystem/storage honoring sync. See the [directory durability
contract](STANDARD_LIBRARY.md#directory-durability-barrier-posix-preview).

`write_file_atomic_beneath` is an unreleased source API for atomic publication
under a trusted root. It accepts text or bytes, creates missing parent directories,
requires `filesystem-write`, and defaults to refusing an existing destination.
Invalid relative paths and symlink/reparse parents fail closed. See
[the complete contract](STANDARD_LIBRARY.md#confined-atomic-publication) and
[security posture](NATIVE_API_SECURITY_POSTURE.md) for limits and concurrent
filesystem mutation behavior.

- `write_file(path, content)` errors if `path` already exists.
- To replace an existing file, pass options with overwrite enabled:
	- `write_file(path, content, {"overwrite": true})`

## Environment, Process, and Concurrency

The process/env examples assume trusted mode. For untrusted scripts, grant only
the required capability (`--allow-process-exec`, `--allow-shell-exec`,
`--allow-env-read`, or `--allow-env-write`), and prefer argv-array process APIs
over shell strings when handling user input.

| Function | Tier | Example |
| --- | --- | --- |
| `env` | stable | `home := env("HOME")` |
| `env_or` | stable | `mode := env_or("MODE", "dev")` |
| `env_int` | stable | `port := env_int("PORT", 8080)` |
| `env_float` | stable | `timeout := env_float("TIMEOUT", 1.5)` |
| `env_bool` | stable | `enabled := env_bool("ENABLED", false)` |
| `env_required` | stable | `token := env_required("TOKEN")` |
| `kv_set` | preview | `kv_set("key", "value")` |
| `kv_get` | preview | `value := kv_get("key")` |
| `env_set` | preview | `env_set("MODE", "dev")` |
| `env_list` | preview | `vars := env_list()` |
| `args` | stable | `argv := args()  # user args only; script name excluded` |
| `arg_parser` | preview | `opts := arg_parser(spec)` |
| `exit` | stable | `exit(0)` |
| `sleep` | stable | `sleep(100)` |
| `execute` | preview | `out := execute("echo hi", {"timeout_ms": 1000})` |
| `execute_status` | preview | `r := execute_status("echo hi")` |
| `spawn_process` | experimental | `r := spawn_process(["echo", "hi"], {"max_output_bytes": 4096})` |
| `pipe_commands` | experimental | `out := pipe_commands([["cat"]], {"stdin": blob, "timeout_ms": 1000})` |
| `channel` | preview | `ch := channel()` |
| `shared_set` | preview | `shared_set("count", 1)` |
| `shared_get` | preview | `v := shared_get("count")` |
| `shared_has` | preview | `ok := shared_has("count")` |
| `shared_delete` | preview | `shared_delete("count")` |
| `shared_add_int` | preview | `shared_add_int("count", 1)` |
| `async_sleep` | preview | `await async_sleep(100)` |
| `async_timeout` | preview | `result := await async_timeout(task, 1000)` |
| `async_http_get` | preview | `res := await async_http_get(url)` |
| `async_http_post` | preview | `res := await async_http_post(url, body)` |
| `async_read_file` | preview | `text := await async_read_file(path)` |
| `async_read_files` | preview | `texts := await async_read_files(paths)` |
| `async_write_file` | preview | `await async_write_file(path, text)` |
| `async_write_files` | preview | `await async_write_files(files)` |
| `spawn_task` | preview | `task := spawn_task(func () { return 1 })` |
| `await_task` | preview | `value := await_task(task)` |
| `cancel_task` | preview | `cancel_task(task)` |
| `Promise.all` | preview | `values := Promise.all(tasks)` |
| `promise_all` | preview alias | `values := promise_all(tasks)` |
| `await_all` | preview alias | `values := await_all(tasks)` |
| `parallel_map` | preview | `out := parallel_map([1,2], func (x) { return x + 1 })` |
| `promise_wait` | preview | `out := promise_wait(parallel_map(items, mapper, 4))` |
| `par_map` | preview alias | `out := par_map(items, func (x) { return x })` |
| `par_each` | preview | `par_each(items, func (x) { print(x) })` |
| `set_task_pool_size` | preview | `set_task_pool_size(8)` |
| `get_task_pool_size` | preview | `n := get_task_pool_size()` |

Environment reads require `env-read` in restricted mode. Typed accessors fail
when a variable is absent or malformed; `env_bool` accepts only the documented
case-insensitive true/false spellings. `env` returns an empty string when a
variable is absent, while `env_required` distinguishes absence with an error.
Load and validate configuration once, then pass the resulting dictionary to
the rest of the program.

Runnable contract example: [`examples/helper_hlp_011_env_config.kujo`](../examples/helper_hlp_011_env_config.kujo).

Process result contracts:

- `execute_status` and `spawn_process` return a `ProcessResult` runtime struct
  with dot fields `exitcode`, `stdout`, `stderr`, `success`, `timed_out`,
  `cancelled`, `stdout_truncated`, and `stderr_truncated`.
- `spawn_process` takes explicit argv and is gated by `process-exec`; use it
  for user-controlled arguments. `execute_status` and `execute` take shell
  command strings and are gated by `shell-exec`.
- Process options include `timeout_ms`, `max_output_bytes`, `inherit_env`,
  `env_allow`, `env_deny`, `env`, `stdin`, `stream_channel`, `stream_stdout_path`,
  `stream_stderr_path`, `redact_values`, `cancel_file`, and optional `cwd`.
  `stdin` accepts a string or bytes value up to 8 MiB. Defaults are 30 seconds
  and 1 MiB per output stream; 16 MiB per stream is the maximum.
- `execute` returns a stdout string on successful, non-truncated exit and
  returns a runtime error on timeout, output-limit overflow, or non-zero exit.
- A `ProcessResult` cannot be passed directly to `to_json`; copy selected dot
  fields into a dictionary first.

CLI/Process semantics notes:

- `args()` returns only user-provided arguments after the script path. Example: `kujo run tool.kujo -- summarize --format json` becomes `args() == ["summarize", "--format", "json"]`.
- `execute(...)` accepts a single shell command string (not an argv array).
- Use `execute_status(...)` when you need exit code and stderr without exception-style control flow.

Runnable contract example: [`examples/helper_hlp_013_process_result.kujo`](../examples/helper_hlp_013_process_result.kujo).

Type taxonomy quick reference:

- Scalar literals: `"int"`, `"float"`, `"string"`, `"bool"`, `"null"`
- Containers: `"array"`, `"dict"`
- Parsed-document containers can appear as `"list"` in some parser-backed flows.
- Error values return `"Error"`.
- Use tolerant checks for parsed collections when needed (for example `type(x) == "array" || type(x) == "list"`).

## Network, HTTP, and Auth

Network examples assume trusted mode. In untrusted mode, outbound clients need
`--allow-net-client`, listeners need `--allow-net-server`, and private/local
destinations remain subject to the outbound destination policy described in
`docs/NATIVE_API_SECURITY_POSTURE.md`.

| Function | Tier | Example |
| --- | --- | --- |
| `regex_match` | stable | `ok := regex_match(text, "^[a-z]+$")` |
| `regex_find_all` | stable | `matches := regex_find_all(text, "\\w+")` |
| `regex_count` | stable | `count := regex_count(text, "[0-9]+")` |
| `regex_replace` | stable | `out := regex_replace(text, "\\s+", " ")` |
| `regex_split` | stable | `parts := regex_split(text, ",\\s*")` |
| `http_get` | preview | `res := http_get("https://example.com")` |
| `http_request` | preview | `res := http_request({"method":"GET", "url": url, "destination_policy":"deny_private", "pin_dns":true, "redirects":"none", "max_response_bytes":65536})` |
| `http_stream_collect` | preview | `res := http_stream_collect(response, on_event)` consumes a stream once, preserving bounded response reads and the final body; see the [stream contract](HTTP_STREAM_CONSUMER.md). |
| `http_post` | preview | `res := http_post("https://example.com", {"x":1})` |
| `http_put` | preview | `res := http_put("https://example.com", {"x":1})` |
| `http_delete` | preview | `res := http_delete("https://example.com")` |
| `http_get_binary` | preview | `blob := http_get_binary("https://example.com/a.bin")` |
| `http_download_file` | preview | `receipt := http_download_file(url, "artifact.bin", {"max_bytes":1073741824,"destination_policy":"deny_private","pin_dns":true,"redirects":"none"})` |
| `http_upload_file` | preview | `receipt := http_upload_file(url, "artifact.bin", {"method":"PUT","headers":{"Content-Type":"application/octet-stream"},"destination_policy":"deny_private","pin_dns":true,"redirects":"none"})` |
| `parallel_http` | preview | `all := parallel_http(["https://a", "https://b"])` |
| `ai_request_hash` | stable | `hash := ai_request_hash(request)` |
| `ai_chat` | preview | `res := ai_chat(messages, options)` |
| `ai_stream_chat` | preview | `res := ai_stream_chat(messages, options, callback)` |
| `ai_embedding` | preview | `vec := ai_embedding("hello", options)` |
| `ai_tool_loop` | preview | `res := ai_tool_loop(messages, tools, options)` |
| `http_get_stream` | experimental | `ch := http_get_stream(url, options)` |
| `http_server` | experimental | `srv := http_server(8080)`; ordinary routes have an 8 MiB body bound. On Unix, `route_upload(method, path, private_directory, max_bytes, authorize, handler)` requires an effective-user-owned exact-mode-0700 directory, authorizes from metadata before fixed-memory descriptor-relative streaming up to 64 MiB, passes a SHA-256 private-file artifact to the handler, and auto-removes artifacts not adopted before handler return. Cleanup failure is a 500; unsupported platforms fail closed. |
| `http_listen` | experimental | `srv := http_listen("127.0.0.1", 8080)`; uses the same body, deadline, and peer-identity policy |
| `http_response` | preview | `res := http_response(200, "ok")` |
| `json_response` | preview | `res := json_response({"ok": true})` |
| `html_response` | preview | `res := html_response("<p>ok</p>")` |
| `redirect_response` | preview | `res := redirect_response("/next")` |
| `set_header` | preview | `res := set_header(res, "X-Trace", "1")` |
| `set_headers` | preview | `res := set_headers(res, {"X-Trace": "1"})` |

For untrusted callback destinations, `http_request` supports three composable
request policies. `destination_policy: "deny_private"` rejects any DNS answer
in loopback, private, link-local, multicast, or unspecified ranges, pins the
validated answers, cannot be relaxed by the process-wide private-network
override, and requires `redirects: "none"`. `pin_dns: true` independently
installs the validated address set into the HTTP client so the request does not
perform a second DNS resolution. `redirects: "none"` returns 3xx responses
without following `Location`. Use all three explicitly for webhooks and similar
SSRF-sensitive callbacks. The backward-compatible defaults are `"inherit"`,
`false`, and `"follow"` respectively. `max_response_bytes` may lower the global
8 MiB response ceiling for a specific request and must be a positive integer.
| `jwt_encode` | preview | `tok := jwt_encode({"sub":"user"}, "secret")` |
| `jwt_decode` | preview | `payload := jwt_decode(tok, "secret")` |
| `jwt_verify` | preview | `ok := jwt_verify(tok, "secret")` |
| `oauth2_auth_url` | preview | `url := oauth2_auth_url(cfg)` |
| `oauth2_get_token` | preview | `tok := oauth2_get_token(cfg)` |

AI helper details live in [AI_RUNTIME.md](AI_RUNTIME.md). `ai_request_hash`,
`ai_count_tokens`, `ai_fit_context`, `ai_text`, `ai_image_url`, and
`ai_message` are local deterministic helpers. `ai_chat`, `ai_stream_chat`,
`ai_embedding`, and `ai_tool_loop` require the AI/network capability path and
should use replay cassettes in tests.

Low-level socket APIs are available for systems scripts, but remain
experimental because server lifecycle, nonblocking behavior, and cross-platform
edge cases are higher-risk than the HTTP helper surface.

| Function | Tier | Example |
| --- | --- | --- |
| `tcp_listen` | experimental | `srv := tcp_listen("127.0.0.1", 9000)` |
| `tcp_accept` | experimental | `conn := tcp_accept(srv)` |
| `tcp_connect` | experimental | `conn := tcp_connect("127.0.0.1", 9000)` |
| `tcp_connect_bound` | preview | `conn := tcp_connect_bound("mx.example.net", 25, "192.0.2.10")` |
| `tcp_send` | experimental | `tcp_send(conn, "hello")` |
| `tcp_send_file_range` | preview | `tcp_send_file_range(conn, "message.eml", 0, size)` |
| `tcp_receive` | experimental | `data := tcp_receive(conn, 1024)` |
| `tcp_close` | experimental | `tcp_close(conn)` |
| `tcp_set_nonblocking` | experimental | `tcp_set_nonblocking(conn, true)` |
| `tcp_info` | preview | `info := tcp_info(conn)` |
| `tcp_set_timeouts` | preview | `tcp_set_timeouts(conn, 30000, 30000)` |
| `ip_cidr_contains` | preview | `allowed := ip_cidr_contains("192.0.2.4", "192.0.2.0/24")` |
| `ip_classify` | preview | `info := ip_classify("192.0.2.1")` |
| `tcp_bind_probe` | preview | `probe := tcp_bind_probe("127.0.0.1")` |
| `udp_bind` | experimental | `sock := udp_bind("127.0.0.1", 9001)` |
| `udp_send_to` | experimental | `udp_send_to(sock, "hi", "127.0.0.1", 9002)` |
| `udp_receive_from` | experimental | `packet := udp_receive_from(sock, 1024)` |
| `udp_close` | experimental | `udp_close(sock)` |
| `dns_lookup_a` | preview | `addresses := dns_lookup_a("mail.example.com")` |
| `dns_lookup_aaaa` | preview | `addresses := dns_lookup_aaaa("mail.example.com")` |
| `dns_lookup_mx` | preview | `mx := dns_lookup_mx("example.com")` |
| `dns_lookup_txt` | preview | `txt := dns_lookup_txt("_dmarc.example.com")` |
| `dns_lookup_ptr` | preview | `ptr := dns_lookup_ptr("192.0.2.1")` |
| `dns_lookup_tlsa` | preview | `tlsa := dns_lookup_tlsa("_25._tcp.mail.example.com")` |
| `tls_connect` | preview | `tls := tls_connect("mail.example.com", 465)` |
| `tls_upgrade_client` | preview | `tls := tls_upgrade_client(tcp, "mail.example.com")` |
| `tls_acceptor` | preview | `acceptor := tls_acceptor("cert.pem", "key.pem")` |
| `tls_upgrade_server` | preview | `tls := tls_upgrade_server(tcp, acceptor)` |
| `tls_send` | preview | `tls_send(tls, "EHLO sender.example\r\n")` |
| `tls_send_file_range` | preview | `tls_send_file_range(tls, "message.eml", 0, size)` |
| `tls_receive` | preview | `reply := tls_receive(tls, 4096)` |
| `tls_close` | preview | `tls_close(tls)` |
| `tls_info` | preview | `info := tls_info(tls)` |

DNS lookups require `network-client`. Their optional dictionary accepts bounded
`timeout_ms` (250-30000), `attempts` (1-5), `max_records` (1-256), and `dnssec`
(boolean, default `true`). Results use the `kujo.dns.lookup.v1` envelope and
distinguish `OK` from `NO_RECORDS`; resolver failures remain errors. When DNSSEC
checking is enabled, the envelope reports `SECURE`, `INSECURE`, `BOGUS`, or
`INDETERMINATE`. Callers that require DANE must accept only `SECURE` TLSA data.

TLS client verification cannot be disabled. `tls_connect` and
`tls_upgrade_client` use SNI and hostname verification, trust platform roots,
and may add a bounded public CA bundle with `ca_pem`. Both upgrade calls consume
the source `TcpStream`; reuse returns a deterministic closed/upgraded error.
Server private keys must be owner-only on Unix, and TLS info exposes only public
negotiation metadata and SHA-256 fingerprints. TLS 1.0 and 1.1 are rejected.

## Database, Compression, Crypto, and Image

Database, archive, and image examples assume trusted mode. In untrusted mode,
database calls need `--allow-database`; archive writes/extraction and image
conversion need filesystem write permission; and image loading needs
filesystem read permission.

| Function | Tier | Example |
| --- | --- | --- |
| `db_connect` | preview | `db := db_connect("sqlite://local.db")` |
| `db_connect_postgres_tls` | preview | `db := db_connect_postgres_tls(url, ca_pem)` |
| `db_pool_postgres_tls` | preview | `pool := db_pool_postgres_tls(url, ca_pem, {"min_connections":2,"max_connections":20})` |
| `db_connect_readonly` | preview | `db := db_connect_readonly("sqlite", "local.db")` |
| `db_query` | preview | `rows := db_query(db, "select 1")` |
| `db_execute` | preview | `n := db_execute(db, "delete from t")` |
| `db_close` | preview | `db_close(db)` |

`db_connect_readonly` opens only an existing checkpointed SQLite file, uses
SQLite immutable/read-only mode, and creates no WAL or shared-memory sidecars.
It fails closed when a non-empty `-wal` file exists so callers cannot mistake a
stale main-file view for current state.

`db_connect_postgres_tls` accepts only an explicit TCP-host PostgreSQL
configuration and a non-empty public CA PEM bundle capped at 1 MiB. It forces
TLS regardless of a weaker `sslmode` in the input, requires TLS 1.2 or newer,
trusts only certificates in the supplied bundle, and enables both peer-chain
and hostname verification. Connection errors never
echo the URL, password, CA, hostname, or driver diagnostic. Callers must use an
ordinary `db_connect` only for an explicitly isolated plaintext test fixture.

PostgreSQL `db_execute` and `db_query` preserve Kujo string, integer, float,
boolean and null parameter types. Integers are range-checked for the server's
`int2`, `int4` or `int8` type, floats support `float4` and `float8`, incompatible
bindings return deterministic errors, and null remains SQL NULL rather than an
empty string. PostgreSQL uses `$1` placeholders; SQLite uses `?` placeholders.
Tree-walking programs execute on a dedicated runner thread so the synchronous
PostgreSQL driver never attempts to create its internal runtime inside Kujo's
CLI Tokio runtime.
| `db_pool` | experimental | `pool := db_pool(cfg)` |
| `db_pool_acquire` | experimental | `db := db_pool_acquire(pool)` |
| `db_pool_release` | experimental | `db_pool_release(pool, db)` |
| `db_pool_stats` | experimental | `stats := db_pool_stats(pool)` |
| `db_pool_close` | experimental | `db_pool_close(pool)` |
| `db_begin` | preview | `db_begin(db)` |
| `db_begin_immediate` | preview | `db_begin_immediate(db)` |
| `db_commit` | preview | `db_commit(db)` |
| `db_rollback` | preview | `db_rollback(db)` |
| `db_last_insert_id` | preview | `id := db_last_insert_id(db)` |
| `zip_create` | preview | `z := zip_create("out.zip")` |
| `zip_add_file` | preview | `zip_add_file(z, "a.txt")` |
| `zip_add_dir` | preview | `zip_add_dir(z, "assets")` |
| `zip_close` | preview | `zip_close(z)` |
| `unzip` | preview | `unzip("in.zip", "out")` |
| `gzip_compress` | preview | `compressed := gzip_compress(payload)` |
| `gzip_decompress` | preview | `plain := gzip_decompress(compressed, 4194304)` |
| `zip_single_file_read` | preview | `entry := zip_single_file_read(archive, 4194304)` |
| `sha256` | stable | `h := sha256("hello")` |
| `hmac_sha256` | stable | `signature := hmac_sha256(secret, payload)` |
| `hmac_sha256_verify` | stable | `valid := hmac_sha256_verify(secret, payload, signature)` |
| `sha256_file_beneath` | preview | `digest := sha256_file_beneath("assets", "video.mp4", 4294967296)` |
| `sha256_file` | stable | `h := sha256_file("artifact.bin")` |
| `sha256_file_range` | stable | `h := sha256_file_range("artifact.bin", 4096, 65536)` |
| `decode_file_range_info` | preview | `info := decode_file_range_info("message.eml", offset, count, "base64", 1048576, 64)` |
| `decode_text_file_range_info` | preview | `info := decode_text_file_range_info("message.eml", offset, count, "base64", "iso-8859-1", 1048576, 64)` |
| `sha256_canonical_text_file_range` | preview | `h := sha256_canonical_text_file_range("message.eml", offset, count, "relaxed-crlf")` |
| `md5` | stable | `h := md5("hello")` |
| `md5_file` | stable | `h := md5_file("artifact.bin")` |
| `hash_password` | preview | `h := hash_password("secret")` |
| `verify_password` | preview | `ok := verify_password("secret", h)` |
| `aes_encrypt` | experimental | `c := aes_encrypt("msg", key)` |
| `aes_decrypt` | experimental | `p := aes_decrypt(c, key)` |
| `aes_encrypt_bytes` | experimental | `c := aes_encrypt_bytes(blob, key)` |
| `aes_decrypt_bytes` | experimental | `p := aes_decrypt_bytes(c, key)` |
| `aes_encrypt_file_stream` | preview | `receipt := aes_encrypt_file_stream("in.bin", "out.aead", key, 1048576)` |
| `aes_decrypt_file_stream` | preview | `receipt := aes_decrypt_file_stream("out.aead", "restored.bin", key)` |
| `rsa_generate_keypair` | experimental | `kp := rsa_generate_keypair()` |
| `rsa_public_key_info` | preview | `info := rsa_public_key_info(der_bytes)` |
| `rsa_encrypt` | experimental | `c := rsa_encrypt(data, public_key)` |
| `rsa_decrypt` | experimental | `p := rsa_decrypt(c, private_key)` |
| `rsa_sign` | experimental | `sig := rsa_sign(data, key)` |
| `rsa_verify` | experimental | `ok := rsa_verify(data, sig, key)` |
| `load_image` | preview | `img := load_image("photo.png")` |
| `gif_to_webp` | preview | `out := gif_to_webp("in.gif", "out.webp")` |
| `pdf_render_html` | preview | `receipt := pdf_render_html(html, {"page_size":"A4"}, assets)` |
| `pdf_render_html_to_file` | preview | `receipt := pdf_render_html_to_file(html, {}, assets, "/private/quote.pdf")` |

The PDF functions implement the strict, in-process business-document profile
defined in `docs/PDF_RENDERING.md`; they do not execute a browser or resolve
network/filesystem resources from document input.

Image values expose bounded, constant-allocation pixel access through methods:

| Method | Returns | Notes |
| --- | --- | --- |
| `img.width()` | integer | Pixel width. |
| `img.height()` | integer | Pixel height. |
| `img.format()` | string | Lowercase source filename extension. |
| `img.get_pixel(x, y)` | `[r, g, b, a]` | Coordinates are zero-based integers; channels are `0..255`. |
| `img.set_pixel(x, y, r, g, b)` | boolean | Mutates one pixel and preserves its current alpha channel. |
| `img.set_pixel(x, y, r, g, b, a)` | boolean | Mutates one RGBA pixel; all channels must be integers in `0..255`. |
| `img.save(path)` | boolean | Saves using the output filename extension. |

Pixel methods return runtime errors for invalid types, channels, or coordinates.
They intentionally operate on one pixel at a time and do not allocate a full-image
pixel array. Loading requires filesystem read permission; saving requires filesystem
write permission.

## Dispatch and Coverage Guarantees

This reference is validated by tests to stay aligned with runtime dispatch:

- `tests/interpreter_tests.rs::test_builtin_names_include_release_hardening_contract_entries`
- `tests/interpreter_tests.rs::test_builtin_names_do_not_contain_duplicates`
- `tests/stdlib_reference_contract.rs::stdlib_reference_documents_runtime_builtins`

When adding/removing/renaming builtins, update all of:

- `src/interpreter/mod.rs` builtin registration/dispatch
- this document
- the reference contract tests

## Directed graphs and record queries (preview)

Graph traversal visits neighbors in input order. `shortest_path` includes
both endpoints and returns an empty array for an unreachable destination.
`lookup_many` preserves key order and uses the fallback only for absent keys.
Both `where_eq` and `sum_field` require the named field on every row.
See [graph and record contracts](STANDARD_LIBRARY.md#directed-graphs-and-record-queries).

| Builtin | Tier | Example |
| --- | --- | --- |
| `graph_bfs` | preview | `graph_bfs([[0, 1], [0, 2]], 0)` |
| `shortest_path` | preview | `shortest_path([[0, 1], [1, 2]], 0, 2)` |
| `config_flag` | preview | `config_flag({"verbose": true}, "verbose")` |
| `lookup_many` | preview | `lookup_many({"a": 3}, ["a", "b"], 0)` |
| `where_eq` | preview | `where_eq(rows, "status", "ok")` |
| `sum_field` | preview | `sum_field(where_eq(rows, "status", "ok"), "cost")` |

## Bounded web-data mechanisms (preview)

Generic parsing, bounded artifact I/O and pacing support native Kujo tools.
Product crawl, robots, retry and reporting policy belongs in Kujo packages.
Detailed bounds, capabilities and failure contracts are in [the canonical inventory](STANDARD_LIBRARY.md#bounded-web-data-and-artifact-mechanisms).

| Builtin | Tier | Example |
| --- | --- | --- |
| `html_tokens` | preview | `html_tokens("<title>Hi</title>", 100)` |
| `url_normalize` | preview | `url_normalize("/docs", "https://example.com", {})` |
| `url_components` | preview | `url_components("https://example.com/docs")` |
| `decode_text_lossy` | preview | `decode_text_lossy(bytes([65]), "utf-8", 1024)` |
| `http_destination_check` | preview | `http_destination_check("https://example.com")` |
| `http_get_file_response` | preview | `http_get_file_response("https://example.com/sitemap.xml", "sitemap.xml", {"max_bytes":1048576,"redirects":"none","pin_dns":true})` |
| `xml_file_select` | preview | `xml_file_select("sitemap.xml", {"element":"loc","max_matches":1000,"max_bytes":1048576})` |
| `text_file_read` | preview | `text_file_read("report.md", 1048576)` |
| `read_json` | preview | `read_json("data")` |
| `read_jsonl` | preview | `read_jsonl("data")` |
| `print_json` | preview | `print_json(value)` |
| `write_json` | preview | `write_json("data", value)` |
| `write_jsonl` | preview | `write_jsonl("data", rows)` |
| `group_by` | preview | `group_by(rows, "team")` |
| `count_by` | preview | `count_by(rows, "team")` |
| `sum_by` | preview | `sum_by(rows, "team", "cost")` |
| `index_by` | preview | `index_by(rows, "team")` |
| `distinct_by` | preview | `distinct_by(rows, "team")` |
| `pluck` | preview | `pluck(rows, "team")` |
| `sort_by_key` | preview | `sort_by_key(rows, "team")` |
| `top_k` | preview | `top_k(rows, "team", 5)` |
| `weighted_rank` | preview | `weighted_rank(rows, {"cost": 2})` |
| `text_chunks` | preview | `text_chunks(text, 64, 48)` |
| `fit_budget` | preview | `fit_budget(costs, 512, 1)` |
| `batches` | preview | `batches(items, 16)` |
| `json_file_read` | preview | `json_file_read("data.json", 1048576)` |
| `json_file_write` | preview | `json_file_write("data.json", {"ok":true}, 1048576)` |
| `jsonl_read_chunk` | preview | `jsonl_read_chunk("pages.jsonl", 0, 64, 1048576)` |
| `jsonl_write` | preview | `jsonl_write("pages.jsonl", [{"url":"https://example.com"}], false, 1048576)` |
| `jsonl_sort` | preview | `jsonl_sort("pages.jsonl", "sorted.jsonl", ["url"], 65536)` |
| `jsonl_wrap_array` | preview | `jsonl_wrap_array("pages.jsonl", "pages.json", "pages", {}, 1048576)` |
| `regular_file_digest` | preview | `regular_file_digest("pages.jsonl", 1048576)` |
| `create_temp_dir` | preview | `create_temp_dir(".", ".stage-")` |
| `publish_directory_noreplace` | preview | `publish_directory_noreplace(".stage", "run")` |
| `rate_limit_wait` | preview | `rate_limit_wait(channel(), 0)` |
| `process_usage` | preview | `process_usage()` |

## Native POSIX publication and command launch (unreleased)

| Builtin | Tier | Example |
| --- | --- | --- |
| `file_lock` | preview | `handle := file_lock(".update.lock", 30000)` |
| `file_unlock` | preview | `file_unlock(handle)` |
| `symlink_atomic` | preview | `symlink_atomic("generations/review", "./current")` |
| `path_owned` | preview | `owned := path_owned("private-state")` |
| `exec_process` | preview | `exec_process(["tool", "space argument", ""], {"env": {"MODE":"safe"}, "env_deny":["OLD_SETTING"]})` |

These APIs support native package-manager OS integration. They are POSIX-only;
Windows returns an explicit unsupported-platform error. `file_lock` acquires a
user-owned, non-symlink regular file with no group/world write permissions,
waits up to 0–600000 ms and returns a process-local handle. At most 64 handles
can be held. Unlock explicitly; exit or successful process replacement also
releases locks. The advisory lock file stays on disk and must not be unlinked
while writers coordinate on it.

`symlink_atomic` publishes a link through a private sibling temporary directory
and refuses a destination observed to be a non-symlink. Callers must use a
trusted parent directory and coordinate concurrent writers. It requires both
filesystem-write and filesystem-delete. `path_owned` uses non-following metadata
and the current effective user ID; it requires filesystem-read.

`exec_process` requires process-exec and replaces the process, preserving cwd and
terminal streams. It inherits the environment, applies string `env` overrides,
then removes keys listed in `env_deny`. It accepts 1–65536 argv strings totaling
at most 8 MiB, including empty argument strings after the executable. No shell
parsing occurs. Success does not return; invalid options, unsupported platforms
and OS execution failures return runtime errors. Unlike bounded `spawn_process`,
it deliberately has no capture buffer or timeout for interactive commands.

## Explicit numeric and positional data APIs (unreleased)

`format_fixed` provides bounded, locale-independent decimal formatting.
`wrapping_add`, `wrapping_sub`, and `wrapping_mul` explicitly wrap signed 64-bit
integers without changing checked arithmetic. `parse_csv_rows` preserves all
headerless records as positional strings. These pure APIs require no capabilities;
see [exact contracts](STANDARD_LIBRARY.md) for rounding and parsing limits.

`regex_replace_with` performs bounded, capture-aware replacement through synchronous
callbacks. Callback capabilities remain restricted by the caller policy.

`sort_by` provides stable comparator sorting through the same synchronous callback
bridge, preserving value-copy semantics and propagating callback failures.

`utf8_encode` converts strings directly to UTF-8 bytes. `utf8_decode` strictly
decodes byte buffers, rejecting invalid UTF-8 without replacement. Mutable bytes
support checked integer indexed writes with copy isolation.

## Native search (unreleased)

Use the embedded [`std.search` module](NATIVE_SEARCH_API.md) for pattern
compilation, streaming visitors, file selection, and task handles.

| Builtin | Tier | Example |
| --- | --- | --- |
| `search_compile` | preview | `pattern := search_compile("TODO", {})` |
| `search_scan` | preview | `stats := search_scan("TODO", pattern, {}, visit)` |
| `search_scan_file` | preview | `stats := search_scan_file("notes.txt", pattern, {}, visit)` |
| `search_scan_files` | preview | `stats := search_scan_files(["src"], pattern, {}, {}, visit)` |
| `search_scan_stdin` | preview | `stats := search_scan_stdin(pattern, {}, visit)` |
| `search_walk` | preview | `stats := search_walk(["."], {}, visit)` |

## Native discovery (unreleased)

Use [`std.find`](find/README.md) for bounded collection, streaming visitors,
or incremental discovery. Close a cursor when you stop consuming it.

| Builtin | Tier | Example |
| --- | --- | --- |
| `find_open` | preview | `let cursor := find_open(["src"], {})` |
| `find_next` | preview | `let event := find_next(cursor)` |
| `find_close` | preview | `find_close(cursor)` |
| `find_visit` | preview | `let stats := find_visit(["src"], {}, visit)` |
| `find_collect` | preview | `let result := find_collect(["src"], {}, 100)` |

## Bounded pipelines and record cursors (unreleased)

* `pipe_bytes` connects 1–32 argv stages under process execution permission.
  It returns the final stdout and each stage's stderr as bounded bytes with
  truncation flags. Check success and each stage status. Stop files require
  filesystem read and atomic output requires filesystem write.
* `read_records` reads CSV or JSONL batches from a stable regular file under
  filesystem read permission. Start at byte zero and pass back the returned
  offset until eof. Both the row and byte budgets apply to each call.

See the [pipeline and record contracts](audits/serious-scripting-phase-c.md#pipeline-contract)
for timeout, cancellation, redaction, lookahead and oversized record behavior.
