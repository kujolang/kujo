# `@kujolang/kujo-runtime`

This package installs the `kujo` command from a platform-specific optional
dependency. It performs no network access and runs no npm lifecycle scripts.

The package also exports `resolveKujoBinary()` and `getKujoRuntimeInfo()` for
tools that need to locate the native executable without starting it. Runtime
information includes the package/runtime versions, binary path, and bundled
source. TypeScript declarations are included. Typed resolution failures include
stable `code`, `platform`, and `arch` fields.

Supported targets are Linux x64/arm64, macOS x64/arm64, and Windows x64.
Installing with optional dependencies disabled omits the runtime binary;
the launcher reports that condition with remediation guidance.

## Experimental ESM imports

Preload the opt-in hooks with `node --import @kujolang/kujo-runtime/register app.mjs`.
Then `import { calculate } from './math.kujo'` calls a synchronous Kujo
`export func calculate(n) { return n * 2 }` in process. Run trusted modules
inside your working directory. Calls block the event loop. The CLI and root
package API do not load the addon. See the [guide and limits](https://github.com/kujolang/kujo/blob/main/npm/IMPORTS.md).
