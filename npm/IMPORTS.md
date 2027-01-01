# Calling Kujo functions from Node.js

This experimental API needs a build containing the addon. Published 1.12.0 packages only launch the CLI. For local verification use the build instructions below.

Start Node in your application directory. Save these files side by side.

```kujo
// math.kujo
func twice(n) { return n * 2 }
export func calculate(n) { return twice(n) }
```

```js
// app.mjs
import { calculate } from './math.kujo'
console.log(calculate(21)) // 42
```

Preload the hooks before Node links the application.

```sh
node --import @kujolang/kujo-runtime/register app.mjs
```

Or add this npm script.

```json
{"scripts":{"start":"node --import @kujolang/kujo-runtime/register app.mjs"}}
```

Installation alone leaves Node's loader unchanged. A static import of the registration module alongside a static Kujo import can run too late. To opt in from a running ESM program, use sequential dynamic imports.

```js
await import('@kujolang/kujo-runtime/register')
const math = await import('./math.kujo')
console.log(math.calculate(21))
```

Use a supported Node engine from [the manifest](runtime/package.json). Node links explicit synchronous `export func` declarations as named exports. Namespace imports work too. Private helpers remain private. Node reports missing names during linking before running module initializers. Unsupported public declarations, duplicate names, `then` and `default` fail linking. Specify the local file extension. No import attributes, query strings, fragments, remote sources, CommonJS require, bundler or browser support.

## Execution and permissions

Use trusted code. Calls run synchronously in the Node process and block its event loop, including during initialization. Kujo's parser, call-depth and module limits still apply. There is no deadline for infinite loops or guarantee against excessive memory use. Isolate workloads externally when termination or resource limits matter.

The preload captures the working directory as the source root. Entry files and resolved dependencies must stay inside it after symlink resolution. Internal imports use Kujo names, including dotted names, local modules and locked Kennel packages. Ambient module paths are excluded. Files must be regular UTF-8 sources up to 1 MiB. Source reads grant no file API access to Kujo code. The embedding uses restricted capabilities and [an explicit computational builtin list](../src/embedding.rs). Background tasks, process exit, interactive I/O, network, clock, random and general host effects are unavailable. A CLI run keeps its existing policy.

Imports share initialized modules and captured state by canonical path for the lifetime of the environment. Worker threads get their own sessions. Restart to reload changed code. Errors do not roll back prior mutations. After an ordinary failure, callers may invoke the module again.

## Values and errors

Arguments and results are copied. Null, booleans and well-formed strings round-trip. Safe integer Numbers and signed 64-bit BigInts become Kujo Int. Int results use Number when safe, otherwise BigInt. Other finite Numbers, including negative zero, become Float. Unsafe integral Numbers are rejected on input. Buffer and Uint8Array become Bytes and return as Uint8Array. Dense arrays and plain own string-keyed data records become arrays and dictionaries. Returned records have null prototypes. Repeated references are copied and counted each time.

Each direction allows 65,536 values including containers, 32 nesting edges from each argument or return value, and 1,048,576 combined UTF-8 string, key and binary bytes. Unsupported values such as secrets, functions, runtime handles, undefined, nonfinite numbers, sparse arrays, accessors, symbols, cycles and proxies raise errors.

Bridge errors include `code`, `phase` (link, evaluate or call), file and, where applicable, exportName and argumentPath. Parser diagnostics carry line and column in the message. Node's own link errors retain their native type. Look for these codes.

| Code | Meaning |
| --- | --- |
| KUJO_PLATFORM, KUJO_PLATFORM_PACKAGE_MISSING, KUJO_UNSUPPORTED_PLATFORM, KUJO_VERSION | Check platform, optional dependencies, matching version and integrity |
| KUJO_RESOLVE, KUJO_PARSE, KUJO_EXPORT | Check the path, source and export declarations |
| KUJO_INIT, KUJO_CAPABILITY | Check initialization, cycles and unavailable operations |
| KUJO_ARITY, KUJO_CONVERSION, KUJO_LIMIT, KUJO_RUNTIME | Check arguments, return types, budgets and function behavior |

TypeScript needs explicit declarations. See [the example](examples/imports/consumer.mts) and its adjacent `math.d.kujo.ts`. With a recent TypeScript compiler, run from repository root.

```sh
tsc --noEmit --strict --module nodenext --allowArbitraryExtensions npm/examples/imports/consumer.mts
```

## Verify a source build

Run from repository root with Rust, Node and npm. Use `target/release/kujo.exe` on Windows. If using a custom Cargo target directory, supply the corresponding paths.

```sh
cargo build --locked --release --bin kujo
node npm/scripts/build-addon.js
node npm/scripts/test-imports.js target/release/kujo npm/native/target/release/kujo.node
```

For a debug build omit `--release`, pass `--debug` to build-addon.js and change both release directories to debug. The harness packs the neutral and platform tarballs, installs offline with scripts disabled, checks the launcher, removes the installed CLI and runs the example and failure tests in disposable Node processes. It prints cold dynamic import time and total time for 1,000 warm calls in milliseconds, process RSS samples in bytes and package sizes. These are local observations, not performance guarantees.
