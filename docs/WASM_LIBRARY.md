# WebAssembly library (experimental)

The `kujo` Rust library can be built for `wasm32-unknown-unknown`, so a Rust
program that embeds Kujo can run in a WebAssembly host. The build is opt-in and
experimental. Native builds do not change.

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --lib --no-default-features --features runtime-wasm --target wasm32-unknown-unknown
```

`runtime-wasm` is the only supported feature on this target. Leaving it out, or
adding `data-runner` or another `runtime-*` feature, stops the build with an
explanation. The feature has no effect on native targets.

## What works

The lexer, parser, type checker, compiler, bytecode VM and interpreter work, and
so do the builtins that only compute: strings, collections, math, JSON, dates
that you pass in, hashing and similar. The module needs no imports from its host.

Random functions work after `set_random_seed()`. Without a seed they fail,
because the target has no source of entropy.

## What returns an error

Everything that needs an operating system returns a runtime error that `try` can
catch, for example `read_file is unavailable on wasm32`:

- files, child processes, sockets, HTTP and databases
- the clock, `sleep()`, unseeded random values, UUIDs and random tokens
- `env_set()`, `env_list()` and `exit()`
- tasks: `spawn`, async functions and the `parallel_map()` family
- waiting on an empty or full channel
- `aes_encrypt()`, password hashing, RSA and JWT
- path helpers such as `path_join()`, `glob_match()` and HTTP response builders,
  which belong to the file and server modules
- in the VM, a `for` loop over a number above 1,000,000

Three things do nothing instead of failing: `print()` has no visible output
unless the embedding program captures it, `input()` returns at once, and `env()`
finds no variables.

## Limits

Native builds grow the stack when a program needs more. A WebAssembly module
cannot, so some limits are lower:

| Limit | Native | wasm32 |
| --- | --- | --- |
| Nested calls in the interpreter | 256 | 32 |
| Nested calls in the VM | 256 | 256 |
| Nesting of list, dictionary and struct literals | 4096 in the VM | 512 |

Other deep structures have no limit of their own and can stop the module: values
nested thousands of levels deep through `push()`, closures or channels, or a
single expression with several hundred operators.

Use an optimized build. Unoptimized code needs far more stack for the same
program, and can already stop on an expression with about 45 operators. Two
stacks matter: the call stack of the host, and the module's own stack, which is
1 MiB unless the embedding program sets another size when it links:

```bash
RUSTFLAGS="-C link-arg=-zstack-size=4194304" cargo build --release ...
```

These limits are not a security boundary. A program built to exhaust the stack or
memory can stop the module, and running untrusted code needs the isolation and
limits of the host.

## Testing

CI builds a small program around the library and runs it in Node:

```bash
cargo build --release --no-default-features --features runtime-wasm --bin kujo-wasm-smoke --target wasm32-unknown-unknown
node scripts/wasm-smoke.mjs target/wasm32-unknown-unknown/release/kujo-wasm-smoke.wasm
```

It runs programs in both engines, checks that unsupported operations fail with an
error, and calls every builtin with simple arguments to make sure that none stops
the module.
