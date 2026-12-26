# Kujo, Go and Silk native build latency

How long does a fresh compiler process take to produce a Linux x86-64
executable after a one-line edit? This measures local wall time through
linking, including process startup. Source generation, compiler installation,
building Kujo itself, Docker and program execution are outside the timer.

## Workloads

Each program prints a signed integer and a newline. The baseline prints
the seed directly. The other two programs call 16 or 256 distinct functions
in sequence. Function i subtracts i if its argument exceeds i and adds i
otherwise. Every result feeds the next call. The programs use Kujo print,
Go fmt.Println and Silk's standard stdout logger. These pull in different
amounts of library code, especially visible on the baseline.

Each size starts with one excluded warm-up (seed 41). Six recorded rounds
change the seed from 42 through 47 and rotate compiler order so each
compiler goes first twice. Every build has a new output path. Go and Silk
start with private cache directories and retain them across rounds.
This permits dependency reuse and excludes unchanged executable cache hits.
It does not measure an incremental linker reusing the previous output.

The [driver](measure.rs) computes expected answers independently and runs
all 63 executables under Linux after timing. It requires exit zero, empty
stderr and byte-for-byte stdout before printing the CSV.

## Toolchains

- Intel Core i7-9750H, macOS 26.6.2, shared workstation. No CPU pinning or
  control of background load.
- [Kujo experimental AOT](../../docs/EXPERIMENTAL_AOT.md) at
  d48717b4e55cb4aa989f4338f54dcac127898df1, built with Rust 1.96.0.
  This limited compiler emits ELF directly and inlines the helpers.
  The stable Kujo VM and bytecode checks are outside this comparison.
- Go 1.27.4, linux/amd64, CGO disabled, default optimizations.
- [silk-lang/silk dev.123](https://github.com/silk-lang/silk/releases/tag/v0.1.0-dev.123%2B2a50c925bba0),
  Intel macOS distribution, direct backend with optimization disabled for
  development builds. Archive SHA-256 verified against the release metadata
  (`fe5471723bbc8dc504993e35a6f8d881a38fd5bde83581e80bed2d2d31b4fe93`).
  No LLVM or release-speed comparison is implied.

## Reproduce

From the repository root with Rust, Go, the unpacked Silk distribution and
Docker for Linux amd64 available, set SILKC to the absolute path of bin/silkc.

```sh
set -eu
export SILKC
: "${SILKC:?set SILKC first}"
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
  cargo build --release --locked --no-default-features --features experimental-aot --bin kujo
export KUJO="$PWD/target/release/kujo"
work=$(mktemp -d)
rustc --edition 2021 -D warnings benchmarks/silk-go-compile/measure.rs -o "$work/measure"
(cd "$work" && ./measure) > "$work/samples.csv"
echo "$work/samples.csv"
```
