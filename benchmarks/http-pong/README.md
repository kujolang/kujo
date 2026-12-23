# Localhost HTTP pong

## Experimental native output

The same [pong.kujo](pong.kujo) compiles to **487 bytes** on Linux x86-64.
That is the entire ELF file measured with `wc -c`, including 120 bytes of
ELF and program headers, 277 bytes of instructions and 90 bytes of data.
Filesystem blocks and process memory are separate measurements.

The full file is 497 bytes smaller than the user-reported Zerolang figure
of 984 bytes of code alone. We did not inspect that executable, reproduce
its proof or establish equivalent HTTP behavior. Kujo specializes this
small program using handwritten assembly templates.

Build the compiler from this branch. Put LLVM's `llvm-mc` and
`llvm-objcopy` on PATH on the build machine (tested with LLVM 23.1.0).
The compiler emits the same assembly regardless of Cargo optimization
level. The output path must be new.

```sh
cargo build --locked --no-default-features --features runtime-network --bin kujo
target/debug/kujo native benchmarks/http-pong/pong.kujo -o target/pong-native
wc -c target/pong-native
llvm-readelf -l -d target/pong-native
cargo test --locked --no-default-features --features runtime-network --test native_elf -- --include-ignored
```

Run on Linux x86-64. The executable uses Linux system calls directly.
It has a single read/execute load segment and no interpreter or dynamic
section. It needs neither Kujo, libc, LLVM nor the source file. Only the
verification script needs a shell and curl.

```sh
benchmarks/http-pong/verify-native.sh ./target/pong-native
```

The compiler accepts a single `print("literal")` or the four statements
in this benchmark. It checks the parsed syntax tree, including the route's
callback and server bindings. You can change names, the loopback port,
the exact GET path and the UTF-8 response literal. The assembler receives
literal data as numeric bytes. Unsupported programs fail without VM fallback.

The server handles one connection at a time, matches the request prefix,
returns HTTP/1.0 200 or 404 and closes the connection. It buffers up to
8 KiB of headers with a two-second idle timeout per read. It has no full
HTTP validation, query parsing, body handling, TLS or runtime capability
checks. Use it for local size experiments only.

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
