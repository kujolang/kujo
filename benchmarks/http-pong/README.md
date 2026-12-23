# Localhost HTTP pong

## Measured result

**888 bytes** for the entire executable, including 120 bytes of ELF
headers, 711 bytes of machine code and 57 bytes of read-only data.
This is file length, independent of filesystem allocation. The linker map
attributes 660 bytes to `_start` and 51 to `send_text`. Apple Clang 17.0.0
and rust-lld 22.1.2 produced identical files on repeated builds. Other
toolchain versions can change the size.

The earlier 487-byte result used an assembly template that this backend
removes. The reported Zerolang figure was 984 bytes of code before headers
and padding. We have no independent verification of that binary, its
proof or equivalent HTTP behavior.

## Native compilation

This branch compiles the unchanged [pong.kujo](pong.kujo) to a Linux x86-64
ELF executable. It needs only the Linux kernel to run. The compiler runs
on the build machine and uses Clang with the x86-64 target and a recent
LLD supporting `-z nosectionheader`. If `ld.lld` is absent, Kujo looks for
`rust-lld` in the active Rust toolchain.

```sh
cargo build --locked --no-default-features --features runtime-network --bin kujo
target/debug/kujo native benchmarks/http-pong/pong.kujo -o target/pong-native
wc -c target/pong-native
llvm-readelf -hl -d target/pong-native
cargo test --locked --no-default-features --features runtime-network --test native_elf -- --include-ignored
```

Choose a new output path for each invocation. On Linux x86-64, verify the
result with port 8080 free and curl installed.

```sh
benchmarks/http-pong/verify-native.sh ./target/pong-native
```

### How it works

The [backend](../../src/runtime_cli/native/lower.rs) lowers the parsed Kujo
syntax tree to typed C. It compiles reachable functions for each combination
of argument types, checks return types and mutable bindings, and preserves
expression evaluation order. The same lowering handles the user's callback
and the [Kujo server loop](../../src/runtime_cli/native/http.kujo). There
is no source-shape match for the benchmark.

[Freestanding primitives](../../src/runtime_cli/native/linux.c) implement
string operations, checked arithmetic, route storage and Linux I/O.
The only inline assembly issues Linux syscalls. Clang optimizes at `-Os`
and LLD discards unreachable sections. The linker produces one read/execute
segment containing code and constants. Kujo trims unmapped trailing bytes.
No startup objects, dynamic loader, libc, VM or compiler ship in the ELF.

### What compiles

- Named nonrecursive functions with inferred, stable types. Local `let`,
  `mut`, `const`, assignment, `if`/`else`, `while`, `break`, `continue`
  and returns. Calls cannot capture outer variables.
- Signed 64-bit integers with checked addition, subtraction and multiplication,
  comparisons, booleans, literal strings, string equality, Unicode scalar
  length, single-value printing and top-level `read_stdin` with a literal
  limit of 1 to 65,536 bytes.
- IPv4 loopback HTTP with up to eight exact routes, named handlers,
  request method and path, and string responses with literal status 200 or
  404. Connections are sequential. Headers are limited to 8 KiB with a
  two-second read idle timeout. HTTP/1.0 responses end at connection close.
  This local benchmark omits full HTTP validation, request bodies, TLS
  and VM capability checks.

Other language features such as modules, arrays, closures, floats and async
are outside this experimental subset. Unsupported reachable operations
fail compilation. There is no VM fallback.

### Independent programs

These fixtures use the same compiler. Run the binaries on Linux x86-64.

```sh
target/debug/kujo native tests/fixtures/native/input.kujo -o target/input-native
printf 'café' | target/input-native  # 26
printf 'skip' | target/input-native  # skipped
target/debug/kujo native tests/fixtures/native/routes.kujo -o target/routes-native
benchmarks/http-pong/verify-programs.sh target/input-native target/routes-native
```

## Stock VM baseline

On macOS x86_64, the Kujo 1.11.0 release needs **41,994,563 bytes** for
the CLI and this server. With Kujo already installed, the additional file
is **163 bytes**. These are uncompressed file lengths, excluding shared
system libraries and filesystem allocation overhead.

| File | Bytes |
| --- | ---: |
| Release `kujo` executable | 41,994,400 |
| `pong.kujo` | 163 |

The quoted Zerolang figure of 984 bytes counts machine code before headers
and padding. Its full executable size and target platform are unknown.
Kujo runs the source through its VM. The CLI includes the compiler and
runtime and links to macOS libSystem. Neither Kujo number is a standalone
server machine-code size.

### Reproduce on Intel macOS

Run from the repository root with port 8080 free. This uses the published
[release](https://github.com/kujolang/kujo/releases/tag/v1.11.0) without
additional stripping or tuning.

```sh
mkdir -p target/pong
(
  set -e
  cd target/pong
  gh release download v1.11.0 --repo kujolang/kujo --skip-existing \
    -p 'kujo-v1.11.0-macos-x64.tar.gz*'
  shasum -a 256 -c kujo-v1.11.0-macos-x64.tar.gz.sha256
  tar xzf kujo-v1.11.0-macos-x64.tar.gz
)
wc -c target/pong/kujo benchmarks/http-pong/pong.kujo
otool -L target/pong/kujo
target/pong/kujo run --allow-net-server benchmarks/http-pong/pong.kujo
```

In another terminal, expect HTTP 200 and exactly four body bytes, `pong`.
Stop the server with Ctrl+C.

```sh
curl --noproxy '*' -i http://127.0.0.1:8080/
```
