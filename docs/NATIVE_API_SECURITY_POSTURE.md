# Native API Security Posture

Status: stable v1.0.0 security baseline
Last updated: 2026-05-16

This document is an operator-focused security guide for Kujo's host-effect runtime APIs.

Kujo is not a sandbox. Running Kujo code is equivalent to running local code with the current process privileges unless you explicitly apply capability restrictions and external isolation controls.

Release readiness remains tracked in `ROADMAP.md`.

## 1. Threat Model

### Security objective

Provide deterministic runtime controls and failure contracts for host-effect APIs so operators can run trusted automation safely and run untrusted scripts with explicit least-privilege policy.

### In scope

- Runtime capability gating for host-effect APIs (`--untrusted`, `--allow-*`).
- Deterministic runtime-denied/misuse errors.
- Built-in guardrails for selected high-risk surfaces (filesystem/network/process/archive/static serving).

### Out of scope (non-goals)

- Full process/container sandboxing.
- Kernel-level isolation.
- Guaranteed data exfiltration prevention without host firewall/policy controls.
- Multi-tenant isolation in one Kujo process.

## 2. Trust Modes And Defaults

### Default behavior

`kujo run` and `kujo test-run` default to trusted mode when no capability flags are provided.

Imported module initializers, nested imports, test-run bodies/setup/teardown, and
parallel bytecode mappers inherit the caller's capability policy. Changing an
interpreter's policy invalidates evaluated module exports before another import;
it does not revoke values already handed to host code. Pure imports remain usable
under restricted execution without granting general filesystem-read authority.
Setup and teardown failures, including structured runtime errors, fail the test.

Trusted mode means all host-effect capabilities are enabled and scripts run with ambient user permissions.

### Restricted behavior

Use `--untrusted` to switch to deny-by-default mode.

In `--untrusted` mode, host-effect calls fail unless explicitly re-enabled via `--allow-*` flags.

### Explicit policy behavior

- `--allow-*` flags imply restricted baseline with only requested capabilities enabled.
- `--allow-all` force-enables all capabilities and should be treated as trusted mode.

### Cooperative scheduler deadline

`kujo run` applies a 120-second top-level cooperative scheduler deadline by
default. Use `--scheduler-timeout-ms` to select another finite deadline. An
externally supervised, trusted long-lived service may instead opt in to
`--scheduler-no-timeout`; the two flags are mutually exclusive.

`--scheduler-no-timeout` removes only the top-level scheduler wall-clock
deadline. It does not relax native-operation limits, capability policy, socket
timeouts, or application bounds. Because a pending execution context can then
keep the process alive indefinitely, use this mode only with an external
supervisor that enforces liveness, restart, resource, stop, and drain policy.
Never use it to execute arbitrary or untrusted programs.

## 3. Capability Flags

| Flag | Capability | Typical APIs Unlocked | Primary Risk |
| --- | --- | --- | --- |
| `--allow-fs-read` | Filesystem read | `read_file`, `read_lines`, `read_binary_file`, metadata/path reads | Data disclosure |

| `--allow-fs-write` | Filesystem write | `write_file`, `append_file`, `write_binary_file`, `pdf_render_html_to_file`, bounded private spools, `publish_file_noreplace`, mkdir/write helpers | Data tampering |
| `--allow-fs-delete` | Filesystem delete | `delete_file`, `publish_file_noreplace`, delete-adjacent flows | Data loss |
| `--allow-process-exec` | Direct process execution | `spawn_process`, `pipe_commands` | Arbitrary command execution |
| `--allow-shell-exec` | Shell-string execution | `execute`, `execute_status` | Shell injection/command abuse |
| `--allow-env-read` | Environment read | `env`, `env_list`, related env readers | Secret leakage |
| `--allow-env-write` | Environment write | `env_set` and env mutation | Process/session tampering |
| `--allow-net-client` | Outbound network | `http_get/post/request`, TCP/UDP client operations | Data exfiltration/SSRF-style pivots |
| `--allow-ai` | AI provider egress | `ai_chat`, `ai_stream_chat`, `ai_embedding`, `ai_tool_loop` | Prompt/data exfiltration to model endpoints |
| `--allow-net-server` | Listener/network server | `http_server.listen`, server-side sockets | Local service exposure |

The unreleased `read_binary_prefix_beneath` is filesystem-read gated. It
confines each prefix read to a single regular-file handle beneath an opened
trusted root, even when in-root relative symlinks change concurrently. The
caller must keep the trusted root path itself stable; it is not a process
sandbox, a snapshot of mutable file contents, or a defense against a root-path
swap before the handle opens.

The static and routed HTTP servers enforce request-line bytes, total header field bytes, and header count during transport parsing. Defaults are 8,192 request-line bytes, 16,384 header bytes, and 100 fields. Wire byte counts include each line's CRLF and exclude the final empty line. `kujo serve` uses its existing `--max-request-line-bytes`, `--max-header-bytes`, and `--max-header-count` flags. The transport closes rejected connections after returning HTTP 414 for request-line overflow or HTTP 413 for header overflow.

Each request head must complete within one read timeout, including on a reused connection. HTTP 408 is returned on timeout. `kujo serve` sets the interval with `--read-timeout-ms`. For both routed runtimes, `KUJO_HTTP_SERVER_READ_TIMEOUT_MS` defaults to 10000 and is clamped to 100..300000 milliseconds. Body reads retain their socket read timeout. Buffered routed handlers apply `MAX_NETWORK_BODY_BYTES` to inbound bodies and read at most one byte beyond the limit to detect overflow before dispatch.

Inbound requests with invalid header syntax or ambiguous body framing receive HTTP 400 and the connection closes. A request can use a valid decimal `Content-Length` or a single `chunked` transfer coding in HTTP/1.1. Repeated length declarations must agree. [RFC 9112, message body length](https://www.rfc-editor.org/rfc/rfc9112.html#section-6.3)

Large raw uploads must use `HttpServer.route_upload`, not an increased buffered
limit. An upload route invokes its authorization callback with request metadata
and `body_mode="preflight"` before reading the body. Only boolean `true`
continues; boolean `false` returns 403, and an explicit `HttpResponse` is sent as
the denial response. The runtime then streams through a fixed 64 KiB buffer into
a fresh mode-0600 file opened descriptor-relative beneath a pre-existing
non-symlink directory owned by the effective Unix user with exact mode 0700.
The configured per-route maximum must be 1..67108864 bytes; declared and actual
overflow return 413, incomplete reads return 400/408, and storage failure returns
507. The completion callback receives `body_mode="private_spool"` and a
`kujo.http.upload-artifact.v1` dictionary containing the private path, exact byte
count, and SHA-256. The runtime removes the file after callback return unless the
callback has atomically adopted it into application-owned storage. Runtime
cleanup failures return 500 rather than claiming success; process termination
can leave a private partial artifact, so applications must collect aged files
using a bounded startup/runtime recovery policy. Platforms without equivalent
private-file enforcement fail closed. `publish_file_noreplace` is the matching
same-filesystem adoption primitive: it never overwrites a destination and its
receipt separates publication, source unlink, directory sync, identity, and
overall verification. Starting a
server with upload routes requires `network-server`, `filesystem-write`, and
`filesystem-delete`; authorization rejection creates no file.

Routed request dictionaries expose `peer_address`, `peer_ip`, `peer_port`, and `peer_transport` from the accepted socket. These fields identify the direct TCP peer and do not trust forwarding headers. Behind a proxy they identify the proxy; applications must apply an explicit trusted-proxy policy before using `Forwarded` or `X-Forwarded-For` as an end-client identity. Address-unavailable transports use empty address/IP values, port `0`, and transport `unknown`.
| `--allow-net` | Net client + server | Union of network-client/network-server surfaces | Combined network risk |
| `--allow-database` | Database access | `db_connect`, `db_connect_postgres_tls`, `db_pool_postgres_tls`, query/transaction helpers | Unauthorized data access |
| `--allow-clock` | Clock/time | `now`, timestamp helpers | Timing side-channel support |
| `--allow-random` | Randomness | `random`, deterministic helpers, `secure_random_token` | Nondeterministic workflows and security-token generation |
| `--allow-all` | All capabilities | All host-effect APIs | Full ambient-host risk |

Per-function capability metadata is maintained in `docs/STANDARD_LIBRARY.md` and contract-tested in `tests/stdlib_reference_contract.rs`.

## 4. High-Risk Native Surface Guidance

`secure_random_token(byte_length)` is the only standard-library random helper intended for session identifiers, CSRF values, invitations, verification/reset links, bearer grants, action nonces, API keys, or signing/encryption key material. It draws directly from OpenSSL's operating-system-seeded CSPRNG, accepts 16–128 bytes, returns a redacted `Secret`, and is isolated from `set_random_seed`. `random_id`, UUID helpers, and seeded random functions remain unsuitable for security credentials. Callers should persist only a one-way digest where token recovery is unnecessary and use constant-time verification helpers for keyed comparisons.

`pdf_render_html` and `pdf_render_html_to_file` use an in-process Rust renderer; they do not spawn a browser, process, service, or sidecar. The accepted HTML/CSS profile is intentionally strict: active tags, event handlers, external URLs, data/file URLs, arbitrary attributes, unknown CSS properties, malformed nesting, and implicit closing fail closed. Before rendering, Kujo creates a canonical safe tree, sorts attributes, escapes text, and performs only bounded structural expansion such as deterministic repeated table headers. Images and fonts must be caller-provided bounded byte assets referenced by logical name. Rendering has byte, token, nesting, asset, page-output, deadline, and process-wide concurrency limits. A deadline stops the caller from waiting, but Rust cannot cancel a render thread safely; the timed-out thread retains one of four permits until it exits, bounding accumulation. Operators should still apply process memory/CPU limits and restart policy. File output requires `filesystem-write`, uses a same-directory private temporary file, syncs it, and refuses replacement. The in-memory variant has no host-effect capability because its input cannot resolve external resources.

For production PostgreSQL pooling, use `db_pool_postgres_tls`; the legacy `db_pool("postgres", ...)` path remains available for compatibility and local trusted networks but does not enable TLS. The verified pool requires a caller-supplied public CA bundle and explicit TCP hostname, forces peer and hostname verification, warms `min_connections`, and applies bounded acquisition/connect/statement timeouts. Returned PostgreSQL sessions are rolled back, `DISCARD ALL` is applied, and the statement timeout is restored before reuse. Failed health checks and resets evict the connection. `db_pool_stats` exposes available/in-use/total/max/min/closed plus timeout, connection-error, eviction, health-failure, and reset-failure counters. Call `db_pool_close` during graceful shutdown; checked-out connections are discarded when later returned. Applications must release each lease exactly once and must not continue using a released `Database` value.

### 4.1 Process and Shell APIs

Relevant APIs: `execute`, `execute_status`, `spawn_process`, `pipe_commands`.

Policy boundaries:

- `spawn_process` and `pipe_commands` require `--allow-process-exec`.
- `execute` and `execute_status` require `--allow-shell-exec`.

Operational guidance:

- Prefer argv-array APIs (`spawn_process`, `pipe_commands`) over shell strings.
- Never pass untrusted input directly into shell command strings.
- Keep `inherit_env` disabled unless explicitly required.
- Use `timeout_ms`, `max_output_bytes`, and env allow/deny controls for bounded execution.

### 4.2 Network APIs

Relevant APIs: HTTP/TCP/UDP helpers.

Policy boundaries:

- Outbound operations require `--allow-net-client`.
- Listener/server operations require `--allow-net-server`.
- `--allow-net` enables both.

Built-in guardrails:

- TCP connect timeout: `10000 ms`
- TCP/UDP read-write timeout: `30000 ms`
- HTTP client timeout: `30000 ms`
- Max network response/receive body: `8 MiB`
- Max `parallel_http(...)` batch size: `128` URLs.
- Synchronous and asynchronous HTTP helpers share the same destination policy, timeout, URL-scheme, and response-size limits.
- HTTP native URL validation:
  - only `http` and `https` schemes are accepted.
  - malformed URLs and missing hosts fail early with deterministic diagnostics before request execution.
- Outbound destination policy mode:
  - `--deny-private-net`: selects strict outbound policy for `kujo run` / `kujo test-run` in trusted or untrusted mode. The explicit `KUJO_ALLOW_PRIVATE_NETWORK_DESTINATIONS=1` trusted-local override still takes precedence.
  - `KUJO_NET_DESTINATION_POLICY=allow_all` (default): preserves backward-compatible permissive destination behavior.
  - `KUJO_NET_DESTINATION_POLICY=deny_private`: blocks outbound HTTP/TCP/UDP client destinations that resolve to loopback/private/link-local/multicast/unspecified IP ranges.
  - `KUJO_ALLOW_PRIVATE_NETWORK_DESTINATIONS=1`: explicit trusted-local override when strict policy mode is enabled.
  - Invalid policy values fail deterministically with: `Invalid KUJO_NET_DESTINATION_POLICY`.
  - Strict-mode blocked destinations fail deterministically with: `blocked by outbound destination policy`.

Operational guidance:

- Restrict egress and ingress at OS/network policy layers.
- Bind server listeners to explicit interfaces and non-privileged ports.
- Treat large unvalidated payloads as hostile by default.

### 4.2.1 HTML Response Threat Model (`html_response`)

`html_response(...)` is a raw response-construction helper. It does **not** sanitize or escape attacker-controlled content.

`render_markdown(...)` and native SSG helper output escape source text before
embedding it into HTML and reject unsafe Markdown link/image target schemes.
Use `html_response(...)` only when raw HTML is intentional.

Threat model boundary:

- If untrusted input is interpolated into HTML without escaping, downstream browsers can execute injected markup/script.
- Kujo runtime/server controls do not rewrite response bodies for XSS safety.

Safer usage patterns:

- Prefer JSON responses (`http_response`) for untrusted data APIs.
- Keep user-controlled data in text nodes only, and escape at least `&`, `<`, `>`, `"`, and `'` before interpolation.
- For rich HTML pages, render from trusted templates and pass pre-sanitized content only.

Example defensive escaping helper (Kujo script-level):

```kujo
func escape_html(input) {
  let out := replace(input, "&", "&amp;")
  out := replace(out, "<", "&lt;")
  out := replace(out, ">", "&gt;")
  out := replace(out, "\"", "&quot;")
  out := replace(out, "'", "&#39;")
  return out
}
```

### 4.3 AI Provider APIs

Relevant APIs: `ai_chat`, `ai_stream_chat`, `ai_embedding`, `ai_tool_loop`.

Policy boundaries:

- AI helpers require `--allow-ai` in `--untrusted` mode.
- `--allow-net-client` does not unlock AI helpers.
- `KUJO_AI_ALLOWED_ENDPOINTS` optionally restricts AI helper endpoints by scheme, host, optional port, and optional path prefix. When unset, trusted-mode behavior remains backward compatible.
- Endpoint allowlist misses return deterministic `kind:"endpoint_denied"` failures; with `options.structured_errors: true`, the error is a structured AI error dictionary.
- AI helpers still honor the outbound destination policy for live requests. Strict replay cassettes remain hermetic and do not open sockets.

Operational guidance:

- Prefer `--allow-ai` over broad `--allow-net-client` when untrusted code only needs LLM calls.
- Set `KUJO_AI_ALLOWED_ENDPOINTS` for shared automation and agent runs that must call only approved provider endpoints.
- Review committed cassettes because they can contain model output even when credentials are redacted.

On Windows, docgen snapshots and cassettes publish a complete sibling
through a pinned directory handle. The staging file uses a protected
owner-rights ACL. Unsupported operations return an error without a
delete-then-rename fallback. This protects publication visibility and
does not encrypt cassette contents. See the [Windows verification record](audits/native-runtime-phase-5/windows.md).

### 4.4 Filesystem and Archive APIs

Whole-file readers, including `read_file_async`, require a regular file and enforce the 8 MiB ceiling while reading the opened file. The confined file APIs also apply their caller-provided bounds.

Relevant APIs: read/write/delete/path/directory/archive helpers.

Policy boundaries:

- Filesystem read paths require `--allow-fs-read`.
- Filesystem write paths require `--allow-fs-write`.
- Filesystem delete paths require `--allow-fs-delete`.

Built-in file IO guardrails:

- Whole-file read operations capped at `8 MiB`.
- Write payload operations capped at `8 MiB`.
- `write_file` and `write_binary_file` require explicit `overwrite=true` for replacement.
- `delete_file` rejects actual directories; it unlinks a symlink itself without following its target, including directory and dangling links.

`unzip` hardening:

- Rejects absolute paths, `..` traversal, drive-prefixed names, null-byte names, and symlink entries.
- Fails extraction on first unsafe entry.
- Enforces extraction limits: 1024 entries, 16 MiB per entry, 64 MiB total uncompressed bytes.

Operational guidance:

- Treat archive extraction as a high-risk write surface.
- Constrain writable roots for Kujo processes.
- Avoid running untrusted archive workflows in privileged directories.

### 4.5 Database APIs

Relevant APIs: connection/query/pool/transaction helpers.

Policy boundaries:

- Database access requires `--allow-database`.

Operational guidance:

- Use least-privileged DB accounts.
- Restrict DB network reachability to required endpoints.
- Parameterize query data wherever possible.

### 4.6 Crypto APIs

Relevant APIs: hash/password/AES/RSA helpers.

Policy boundaries:

- Crypto helpers are not capability-gated separately today; they execute within runtime trust context.

Operational guidance:

- Keep keys and secrets out of source files.
- Use external secret management and key rotation workflows.
- Treat crypto API errors as hard failures.

## 5. Static Server (`kujo serve`) Security Defaults

`kujo serve` is intended for local static preview/testing and should not be treated as a hardened internet-facing platform.

Key defaults and controls:

- Root-bound canonical path checks and traversal rejection. The server opens static assets, precompressed variants and custom 404 pages beneath the directory handle captured at startup, with no symlink following after canonical path validation. Response size and ETag metadata come from the opened file.
- Single-pass percent-decoding with malformed encoding/null-byte rejection.
- Hidden/private path blocking (`.env`, `.git`, backup/swap-style names).
- Deterministic request limits (line/header/body sizes, header count, max connections).
- `--read-timeout-ms` and `--write-timeout-ms` set socket I/O timeouts before HTTP parsing and TLS negotiation. Request size limits are evaluated after the transport parses the request line and headers.
- Safe MIME fallback (`application/octet-stream`) for unknown/extensionless paths.
- Baseline response headers (`X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`).
- Hardened-mode headers with `--hardened`.

Operator guidance:

- Use a reverse proxy, TLS termination, and network ACLs for shared environments.
- Treat `kujo serve` as preview infrastructure, not as a full production edge server.

## 6. Safe vs Unsafe Configuration Patterns

These examples intentionally use VM-default `kujo run` paths. Use `--interpreter` only for targeted compatibility/debug isolation when diagnosing a known runtime-path divergence.

### Safer local review of untrusted script with minimal permissions

```bash
kujo run --untrusted --allow-fs-read ./script.kujo
```

### Safer network client workflow with explicit egress-only capability

```bash
kujo run --untrusted --allow-net-client ./fetch.kujo
```

### Unsafe pattern: full capability escalation for untrusted input

```bash
kujo run --allow-all ./untrusted.kujo
```

### Unsafe pattern: enabling shell execution for interpolated user input

```bash
kujo run --untrusted --allow-shell-exec ./script_that_builds_shell_strings.kujo
```

## 7. Recommended External Sandboxing Controls

For high-risk or shared environments, apply host/container controls in addition to Kujo runtime capability policy:

- Run Kujo in containers or VM sandboxes with least privileges.
- Use read-only filesystems where possible; mount narrow writable directories.
- Drop Linux capabilities and apply seccomp/AppArmor/SELinux profiles.
- Apply strict outbound and inbound firewall rules.
- Use dedicated low-privilege service accounts.
- Isolate secrets from environment variables when possible.

## 8. VM/JIT Unsafe Boundary Policy

The development native-default feature leaves restricted runs on the VM
unless the caller explicitly selects a native mode. The private reductions
accept no host effects and reject task cancellation contexts. They can only
publish a checked integer after complete validation of the consumed input.

Kujo's JIT/VM internals still require `unsafe` for FFI pointer boundaries and generated function-pointer execution. For v1 hardening work, the policy is:

- concentrate function-pointer `unsafe` invocation behind shared wrapper helpers
- document pointer lifetime and ownership invariants at wrapper boundaries
- avoid ad hoc `unsafe` callsites in `src/vm.rs` execution paths
- require targeted regression tests whenever `unsafe` boundaries are moved

Current hardening status:

- VM JIT function-pointer invocation is centralized through `src/jit.rs` wrappers:
  - `invoke_compiled_fn(...)`
  - `invoke_compiled_fn_with_arg(...)`
- VM callsites no longer invoke compiled JIT pointers through scattered inline `unsafe` blocks.

## 9. Verification And Regression Expectations

Security boundary changes must include test updates and document updates in this file.

Primary regression suites:

```bash
cargo test --test native_api_security_boundaries
cargo test --test runtime_security
cargo test --test serve_command_integration
```

These suites cover capability denial/allow behavior, archive and path safety boundaries, request-boundary handling, and deterministic failure contracts.

Cross-platform module-escape coverage strategy:

- Unix builds run a real symlink-escape integration regression in `tests/runtime_security.rs` (`runtime_security_rejects_module_symlink_escape`).
- Non-Unix environments use deterministic module-name traversal hardening coverage via `runtime_security_module_loader_rejects_parent_traversal_import_name_cross_platform` (integration) plus module-loader unit contracts that reject unsafe import names before filesystem resolution.
- This split avoids flaky Windows symlink privilege assumptions while preserving deterministic escape-boundary coverage for release gates.

Module loading bounds concurrent initializer depth and the bytes read from
each regular source file. Candidate resolution reports unexpected I/O errors
before trying lower-precedence modules. Module cache freshness uses metadata
from the opened source. Host filesystem isolation remains the boundary for
concurrent changes to trusted search-root directories.

## Bounded web-data mechanisms

The web-data APIs documented in STANDARD_LIBRARY.md are capability-gated before
dispatch. Multi-effect file HTTP, JSONL transformation, and directory publication
also check their secondary capability before work. Input is bounded before reads;
regular-file readers reject symlinks and, on Unix, use O_NOFOLLOW/O_NONBLOCK and
compare pre-open/open-handle identity. Windows readers reject reparse symlinks at
preflight but are not an OS sandbox; hostile concurrent directory substitution
requires external filesystem isolation. Temporary output publishes without replacing
an existing entry. JSONL validates staged batches before appending and uses an
exclusive file lock to coordinate Kujo writers. Existing-file appends can expose
an in-progress batch to unlocked readers and can be interrupted by process exit.
XML disallows DTD/entity declarations and bounds expanded gzip data.

Explicit DNS-pinned or deny-private HTTP clients disable ambient proxy discovery.
A proxy could otherwise resolve the hostname independently, bypassing the pinned
answer set. Unpinned clients preserve their existing proxy behavior.

### Confined atomic writes

`write_file_atomic_beneath(root, relative_path, payload, overwrite?)` requires
`filesystem-write`. The caller supplies a trusted root, opened once. All child
traversal, parent creation, temporary creation, and publication use held directory
handles and single-component names. Intermediate symlinks/reparse points are
rejected. Stable final symlinks are rejected; racing final symlinks are never
followed. Overwrite replaces the entry, while no-overwrite publishes with an
atomic no-replace hard link on Unix or NT handle-relative rename on Windows. Filesystems without the required operations fail;
there is no path-based fallback.

The boundary is directory identity, not continuous ancestry: if another actor
moves an already-open directory elsewhere, publication still targets that held
directory. Privileged mount manipulation and malicious mutation of the directory's
contents are not a sandbox guarantee. The caller must trust root selection and
protect the workspace against hostile writers for data integrity. File contents
are synced before publication; this is not a promise of crash-durable directory
metadata. A cleanup failure after successful no-replace publication is explicitly
reported as `cleanup_failed_after_publish`; callers must inspect before retrying.

Windows uses NtCreateFile with RootDirectory and OPEN_REPARSE_POINT, and
NtSetInformationFile for rename and SetFileInformationByHandle for cleanup. Both
keep the original temporary file handle. Kujo deliberately avoids
cap-std Windows rename/link/remove helpers that reconstruct ambient paths.
ABI reference: [Microsoft FILE_RENAME_INFORMATION](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_file_rename_information)
and [NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile).
Windows alternate data stream paths are rejected.

### Native POSIX publication and process replacement (unreleased)

`file_lock` uses a close-on-exec, no-follow descriptor and checks regular-file
kind, effective ownership and writable mode before advisory locking. Handles are
process-local and capped at 64; callers must unlock in failure paths and leave
the coordination file in place. OS exit/replacement releases locks. This is
coordination among cooperating processes, not protection from a malicious
same-user process that can replace the lock file or parent directory.

`symlink_atomic` uses a private sibling staging directory and atomic rename. It
requires filesystem-write/delete and a trusted, caller-controlled destination
parent; it is not a descriptor-confined filesystem API. The non-symlink refusal
is an observation, not a guarantee against concurrent malicious parent writes.
Kennel additionally rejects linked/unowned/writable installation directories and
serializes mutation. `path_owned` is a non-following ownership probe, not an
immutable authorization grant.

`exec_process` is gated by process-exec, validates bounded explicit argv and a
closed options schema, then replaces the process with inherited terminal streams
and cwd. Environment overrides/removals do not create a sandbox. Untrusted code
must not receive process-exec unless arbitrary host process invocation is
intended. POSIX-only APIs fail closed on Windows rather than emulating unsafe
shell operations.

### Hardening corrections after 1.8.0

Restricted execution now checks all effects of the following operations:
`os_environ` requires `--allow-env-read` (previously misclassified as filesystem
read). `copy_file`, `io_copy_range`, `zip_add_file`, `zip_add_dir`, `unzip`, and
`ssg_read_render_and_write_pages` require both filesystem read and write.
`gif_to_webp` additionally requires process execution. Trusted defaults are
unchanged; restricted callers must explicitly grant these effects.

Global deny-private networking checks the addresses actually used by HTTP DNS,
TCP/TLS connections and UDP sends, including IPv4-mapped IPv6. HTTP redirects
validate literal destinations and resolve hostnames through the same policy;
public redirects retain the usual redirect limit. Strict clients disable ambient
proxies to prevent delegated DNS from bypassing local destination validation.
The explicit private-network override still opts out of the global restriction.

ZIP extraction limits actual decoded bytes as well as declared sizes. Each file
is staged and validated before atomic publication; invalid entries leave an
existing target intact. Previously published entries remain on a later-entry
failure (this is not an archive-wide transaction). Read-only targets are rejected. Ordinary file permissions are
preserved; replacement changes inode/hard-link identity. Extraction roots must
remain trusted against concurrent hostile filesystem mutation.
Existing ancestor paths are checked for canonical containment before creating
missing directories, so rejected outside aliases do not create outside directory
trees. Ancestor aliases resolving inside the root remain supported; final-target
symlinks remain rejected.

AI cassette writes use unique private staging files and atomic last-writer-wins
publication. On Unix, new/replaced cassettes are owner-readable/writable only.
This preserves cassette schemas and redaction; it does not promise crash-durable
storage or permit sharing the directory with hostile local writers.

Process deadlines remain active while draining inherited stdout/stderr after the
initial child exits. On Unix, timeout and cancellation terminate the command's
process group and end pending pipe reads. An open writer outside that group
can remain alive, and the cancelled result contains only output already read.
Windows native commands start suspended, enter a non-breakaway, kill-on-close job,
and resume only after admission. Timeout/cancellation terminates that job, including
descendants retaining output pipes after the direct child exits. Closing the command
job also cleans up remaining descendants when the command returns; background
processes must not rely on outliving the call. Admission failures return errors,
including incompatible enclosing job restrictions. The optional runtime-wide
`--kill-children-on-exit` job remains supported through nested jobs.

`gif_to_webp` uses the same process runner: a 30,000 ms deadline, cancellation,
and at most 1,048,576 captured bytes per output stream. Excess output is drained
without retaining it; failed converter diagnostics explicitly mark truncated stderr.
Successful conversion still returns true even when incidental output is truncated.
These are wall-time and capture bounds, not converter memory or output-file quotas.

Processes escaping Unix groups still require external process isolation. Windows
admission uses stable Rust's suspended spawn then job assignment; forced runtime
termination in that narrow admission interval can leave a suspended child, although
no child application code has run. The existing `--kill-children-on-exit` outer
job covers this admission interval too. Kujo is not a sandbox.

## Experimental automatic tiering (unreleased)

Automatic tiering retains VM capability policy and task restrictions. The private recursion worker accepts only closed integer expressions without host effects or callbacks. Cancellable invocations retain existing safepoints.
See the [engineering record](audits/native-runtime-performance-2026-12-18.md).

### Phase VI execution boundaries

The large CLI runner executes the VM outside an async executor. It installs
the same capability policy before running guest code. The automatic trial
continues to exclude restricted and measured invocations from implicit
promotion. A record-loop hint changes compilation decisions only. It grants
no access to builtins and does not replace name resolution. See the
[rollout review](audits/native-runtime-phase-6.md).

## Phase VII engineering trial

Automatic workers implement closed primitive operations only. Captures, callbacks with unknown effects and cancellable tasks stay on existing execution paths. A plan carries no capability grants. The runtime trust model is unchanged.

### Windows native allocation lifetime

The development branch carries a [scoped Cranelift patch](../vendor/cranelift-jit-0.113.1/README.kujo.md)
for explicit teardown. Retire every entry before freeing its allocation.
The Windows test queries page protection after teardown without calling a
retired address. This changes neither capabilities nor isolation guarantees.

## Standalone executable review

Scope reviewed on 2026-12-24 for the opt-in Linux x86-64 backend. The
decision covers computation and inherited standard streams only. The VM's
builtin capability table does not apply to these executables. See the
[profile matrix](EXPERIMENTAL_AOT.md#phase-4-executable-capabilities).

| Surface | Decision and evidence |
| --- | --- |
| Source and publication | The host reads one source and stages beside a new output. [Publication](../src/runtime_cli/native.rs) checks bytes and headers and uses owner-only 0700 on Unix with no replacement. Use a trusted directory. Compiler errors may reveal paths, identifiers or syntax. Capability errors omit literal payloads. |
| Authority | [Lowering](../src/runtime_cli/native/lower.rs) checks builtins before simplification. Only the bundled library frame resolves memory and syscall intrinsics. User functions have a separate namespace, including when their names match library helpers. Imports and indirect calls cannot acquire that frame. |
| Emitted calls | The [IR allowlist](../src/runtime_cli/native/ir.rs) requires constant syscall and descriptor pairs and the corresponding grant before optimization and again at encoding. The encoder adds exit. There is no dynamic policy interpreter, loader, open, socket creation or descriptor duplication. Grants authorize operations without adding unused operations. |
| Memory | Fixed-address RX mapping at 0x400000, RW non-executable stack, 262,144 bytes of buffers and a 524,288-byte frame limit including spills. No position randomization for the image. Computed address ranges depend on reviewed helper logic. Text literals can be recovered from the executable. Input and spill storage lasts until exit without explicit erasure. Avoid embedding secrets. |
| Liveness and isolation | The runtime owner bounded EINTR retries in [io.kujo](../src/runtime_cli/native/io.kujo). Input capacity is per call. No global output, CPU, memory or wall-clock quota is promised. Only exit closes inherited descriptors. The launcher owns stream selection, signal disposition, resource budgets and OS isolation. |

The scoped engineering decision admits the profiles above for experimental
testing. The [negative CLI matrix](../tests/native_effects.rs), [IR tests](../src/runtime_cli/native/verify.rs)
and [Linux syscall trace](../scripts/check_aot_effects.sh) check the boundary.
From a Linux checkout with GNU coreutils, strace and binutils, run

```sh
cargo test --locked --features experimental-aot --lib --test native_effects --test native_subset --test experimental_aot
bash scripts/check_aot_effects.sh
bash scripts/check_aot_corpus.sh
```

The runtime and security maintainers own any future expansion. Filesystem
access needs scoped paths, permission checks and failure parity. HTTP is
excluded, including loopback. The historical pong benchmark has no native
permission check or supported protocol contract. Before admitting it, require
server permission, loopback binding, exact routes, fragmented requests,
header limits, idle deadlines, disconnects, occupied ports and repeated
requests. No stable release or independent certification is implied.

## Node imports

The [Node embedding](../npm/IMPORTS.md) runs trusted local code in-process.
The session applies restricted capabilities and a builtin allowlist at
initialization and invocation. Source resolution stays under the application's
canonical working directory. Native exit, task creation and interactive input
are disabled. Calls are synchronous and cannot preempt unbounded computation.
Use external isolation for resource control. CLI capability defaults are unchanged.

## Local runtime handles

File opens require the corresponding read or write capability. Subsequent
operations use only that handle's original direction. Standard streams retain
ordinary console access. Tree copy requires both file permissions. Watches
require read. Child operations require process-exec and use direct argv.
Terminal inspection requires env-read and timed keys additionally require
clock. Raw mode restoration runs on ordinary return, error and cooperative
cancellation. Forced termination cannot guarantee restoration.
