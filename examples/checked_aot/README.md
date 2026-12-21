# Standalone integer experiment

Run from the repository root with a Rust toolchain and a new output path.

```sh
cargo build --locked --no-default-features --example checked_aot
p=benchmarks/cross-language/native-runtime/phase17
target/debug/examples/checked_aot "$p/reduce.kujo" ./reduce
./reduce 10 3
```

Expected stdout is `848099`. The driver parses Kujo and emits a private
Rust compilation unit for rustc -O. The output runs without Kujo or its
source. Publishing uses a hard link on the output filesystem and fails
if the name already exists.

Use trusted finite numeric inputs only. This research example accepts
checked i64 arithmetic, ordered function definitions, locals, if, while,
integer arguments and print. It rejects unsupported constructs during
lowering. It does not implement general dynamic conversions, source-level
diagnostics, task cancellation or runtime capability options. Integer
input uses trimmed decimal Rust i64 syntax. Arithmetic and argument
errors exit 4. No runtime flags or package formats change.

Run `cargo test --locked --no-default-features --example checked_aot`
and `bash "$p/check.sh" target/debug/examples/checked_aot /path/to/kujo`
to check rejection, standalone execution and VM agreement.
