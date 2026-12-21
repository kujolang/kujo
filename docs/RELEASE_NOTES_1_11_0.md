# Kujo 1.11.0

This candidate adds file discovery and text search to the runtime. The VM
remains the default. [Publication records](../release/) identify shipped versions.

## Search a project

Run these commands from a Kujo checkout.

```sh
kujo find --extension kujo . examples
kujo grep 'func ' examples
```

Use `std.find` for discovery from a script. Experimental `kujo grep` and
`std.search` share ignore handling with Find. The separate `fd` and `rg`
build targets are opt-in. Confined Find rejects command execution.

## Database workloads

Pool callers can bound acquisition time and queue length, distinguish overload
from expiry and request stage timings. Existing statistics keep their default
shape. PostgreSQL callers can opt into redacted results with nullable SQLSTATE.

## Execution

Simple VM scripts and checks on Linux and macOS can avoid a worker thread.
The optional native runtime improves ARM64 array traversal and checked
arithmetic. See the [qualification matrix](audits/native-runtime-phase-18/README.md)
for platform-specific results and the [changelog](../CHANGELOG.md) for details.
