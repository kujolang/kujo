# Incremental HTTP consumption

`http_stream_collect(response, callback)` consumes an incremental response exactly once. Create it with `http_request(url, {"response_stream": true})` without a server-forwarding callback. The collector delivers observed headers/chunks/completion synchronously before the next read and returns `Ok({status, _status, headers, body, _body})`, or `Err(message)` after a read/callback failure. Each event includes HTTP status and observation time; chunk events include raw bytes plus UTF-8-safe `text`. A split code point is held until complete; malformed bytes use replacement decoding, including an unfinished final sequence.

The shorthand `http_request(url, {"response_stream": "collect"}, callback)` opens and consumes in one call. It requires a callback. Unpatched 1.5/1.6 reject that new option value before network I/O.

When an upstream read fails while forwarding a chunked response, the server
closes the downstream connection without sending the final chunk marker. The
client can detect that the response ended prematurely.

Returning `false` or throwing from the callback stops consumption, drops the response and returns a generic error without exception text. Aliases cannot consume twice, including reentrant callback attempts. Ownership is removed from the shared slot before calling user code; no stream mutex is held across callbacks. Reads remain bounded by `max_response_bytes` and the runtime body ceiling, with existing deadlines, destination/redirect checks and network-client capability enforcement. Collection retains a bounded full body for final compatibility; it is not a constant-memory sink API. Read failures are reported through the returned Result; no complete event is synthesized after failure.

This additive API is unreleased on main and is separately backported from the immutable `v1.5.0` and `v1.6.0` tags on `codex/http-stream-consumer-1.5` and `codex/http-stream-consumer-1.6`. Backport builds are not replacements for, or evidence of changes to, published immutable artifacts. Tests in the AI SDK exercise real loopback HTTP in VM and interpreter modes, with a server that withholds the rest of its response until the first callback is observed. Runtime unit tests cover UTF-8 tails and single-consumer ownership.

### Anonymous loopback keep-alive

An interpreter can retain one idle HTTP connection for up to five seconds.
Use a separate non-secret scope per tenant and authorization context (1–128 bytes).

```kujo
let reply := http_request("http://127.0.0.1:8080/status", {
    "method":"GET", "pin_dns":true, "redirects":"none", "loopback_pool":"local-test"
})
```

Only buffered GET requests to literal HTTP loopback addresses qualify. Headers,
bodies, URL credentials, queries and fragments are rejected. Use this only for
anonymous endpoints. Requests go directly to the pinned destination. Every
request checks policy again. A different scope, URL, timeout or policy cannot
reuse the slot. Omitting the option keeps normal per-call client construction.

### Negotiated HTTP/2 over TLS

Build with `cargo build --locked --release --bin kujo --features runtime-http2`.
This enables ALPN on the existing Reqwest native TLS backend. The TLS peer
can select HTTP/2 or HTTP/1.1. Support depends on the host TLS provider.
The option applies to the build, including AI HTTPS clients. No extra
capability is granted. Certificate verification, endpoint checks, redirect
rules, deadlines and body limits continue to apply. A successful HTTPS
request alone does not establish the negotiated protocol. Inspect it at
the server or proxy when verifying interoperability.

This option does not force plaintext HTTP/2 or enable sharing TLS connections
across authorization contexts. The anonymous loopback pool remains HTTP-only.
To revert, rebuild with the default features.
