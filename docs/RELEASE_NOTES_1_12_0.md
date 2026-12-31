# Kujo 1.12.0

[Download Kujo 1.12.0](https://github.com/kujolang/kujo/releases/tag/v1.12.0)
for Linux and macOS on x64 or arm64, or Windows on x64. The release includes
checksums and a source archive. The same platforms are available through
`npm install --global @kujolang/kujo-runtime@1.12.0`. The VM remains the default.
See [installation and upgrades](../INSTALLATION.md) for other options.

## Language and developer tools

- Build arrays and dictionaries with single-loop comprehensions. Use
  `from` as an identifier outside selective imports.
- Look up builtins offline with `kujo api` and use `kujo reference` for
  compact language guidance. Opt into additional diagnostics with
  `kujo check --strict`.
- Use new helpers for record processing, graphs and integer vectors.
  See the [standard library](STANDARD_LIBRARY.md) for individual contracts.
- The separate VS Code extension updates its glob matching dependencies.

## Runtime and I/O

- Selective imports evaluate a module once per import statement. Cached
  exports refresh when source files are replaced.
- Mixed cached and pending promises retain input order. Cancellation
  interrupts blocked waits. Async writes to the same path keep input order.
- File copies reject aliases before truncation. Archive creation streams
  inputs and checks for cycles. KV writers coordinate updates and JSONL
  writers validate a batch before appending.
- Database pool cleanup recovers abandoned leases and resets sessions.
  Verified PostgreSQL connections use the supplied trust roots.
- HTTP callbacks run on a private VM stack. Live AI streaming callbacks
  are opt-in. Buffered responses remain the default.

## What to check before upgrading

- `kujo test` now checks exit status alongside output. Add a sibling
  `.exit` file containing the expected nonzero code for intentional failures.
- Agent Project local prompts are limited to 6,000 Unicode scalar values.
  Lint inputs are limited to 8 MiB and TLS PEM inputs to 4 MiB each.
- Build scripts should account for the pinned ArcForge Git checkout.
  Windows builds require Rust 1.100.1 or newer.

The [bytecode cache](BYTECODE_CACHE.md), [bytecode artifacts](BYTECODE_ARTIFACTS.md)
and [native compiler preview](EXPERIMENTAL_AOT.md) remain opt-in. Wave C
beta and Wave D alpha remain experimental. Participant SDKs remain unpublished.
See the [changelog](../CHANGELOG.md) for the complete change list.
