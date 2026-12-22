# Kujo 1.11.0

[Kujo 1.11.0](https://github.com/kujolang/kujo/releases/tag/v1.11.0) adds file discovery and text search. The VM remains the default. The signed tag points to `82c79a67849d8b8c1ddf6998df3a64dea2c7aadc`.

Native archives and npm packages cover Linux and macOS on x64 and ARM64, plus Windows x64. See the [publication record](../release/kujo-1.11.0-publication.json) for checksums and verification runs. Wave C beta and Wave D alpha remain experimental. Participant SDKs remain unpublished.

Use `kujo upgrade v1.11.0` for a standalone install or `npm install --global @kujolang/kujo-runtime@1.11.0` for npm. The benchmark CLI now reports failed required modes with a nonzero exit. Some legacy benchmark examples fail under current language rules.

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
