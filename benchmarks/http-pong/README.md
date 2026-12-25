# Localhost HTTP pong

## Measured result

The unchanged [server](pong.kujo) compiles to **783 bytes** on disk.
This is the entire Linux x86-64 executable, measured by file length.

| Contents | Bytes |
| --- | ---: |
| ELF and program headers | 120 |
| x86-64 instructions | 610 |
| Read-only literals | 53 |

SHA-256 `6580c2877db01005444987bd50d659ba9e7a4cd4895dcf6ce7565f2800ccdc48`.

The reported Zerolang figure was 984 bytes of code before headers and
padding. We have no independent verification of that binary, its proof
or equivalent HTTP behavior. Earlier Kujo measurements of 487 bytes
(assembly template) and 888 bytes (C backend) describe retired prototypes.

## Direct native compilation

Build the Tiny Builds compiler once from the repository root with Cargo. The Rust toolchain
builds the compiler itself. After that, `kujo-tiny native` requires no other
tools. This example uses an empty executable search path to demonstrate
the distinction. Choose a new output path for each compilation.

```sh
cargo build --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml
PATH='' ./target/debug/kujo-tiny native benchmarks/http-pong/pong.kujo -o target/pong-native
wc -c target/pong-native
cargo test --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml
```

Run the file on Linux x86-64. Only the verification script requires a shell
and curl. Port 8080 must be free.

```sh
benchmarks/http-pong/verify-native.sh ./target/pong-native
```

### How it works

The [lowering pass](../tiny-builds/compiler/src/native/lower.rs) inlines reachable
nonrecursive functions, checks types and produces [register IR](../tiny-builds/compiler/src/native/ir.rs).
It folds constants, eliminates unreachable blocks, propagates copies,
calculates which values are live across branches and loops, and assigns
registers or stack slots. The [encoder](../tiny-builds/compiler/src/native/x64.rs)
writes x86-64 instruction bytes, shortens branches, resolves data addresses
and creates a single read/execute ELF segment. There is no external
assembler, linker, C or LLVM stage.

The [HTTP library](../tiny-builds/compiler/src/native/http.kujo) and
[text I/O library](../tiny-builds/compiler/src/native/io.kujo) are Kujo source.
They compile through the same backend as the user's functions. Only these
bundled modules can use private memory and Linux syscall primitives.
The executable contains the operations it needs and calls the kernel
directly. It loads no libc, Kujo VM or compiler.

### What compiles

- Named nonrecursive functions with inferred, stable types. Local `let`,
  `mut`, `const`, assignment, `if`/`else`, `while`, `break`, `continue`
  and returns. Calls cannot capture outer variables.
- Signed 64-bit integers with checked addition, subtraction and multiplication,
  comparisons, booleans, literal strings, string equality, Unicode scalar
  length, single-value printing and top-level `read_stdin` with a literal
  limit of 1 to 65,536 bytes.
- IPv4 loopback HTTP with up to eight exact routes configured outside
  branches and loops. Named handlers can use the
  request method and path and return string responses with status 200 or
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
target/debug/kujo-tiny native benchmarks/tiny-builds/compiler/tests/fixtures/native/input.kujo -o target/input-native
printf 'café' | target/input-native  # 26
printf 'skip' | target/input-native  # skipped
target/debug/kujo-tiny native benchmarks/tiny-builds/compiler/tests/fixtures/native/routes.kujo -o target/routes-native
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
