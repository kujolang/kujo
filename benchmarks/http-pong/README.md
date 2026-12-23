# Localhost HTTP pong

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

## Reproduce on Intel macOS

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
