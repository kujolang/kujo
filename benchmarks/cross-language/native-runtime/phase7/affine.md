# Affine worker and independent algorithm control

The original Phase V C loop evaluates every iteration. Keep its source,
inputs, validation and results unchanged. Phase VII can combine 64 iterations
of a particular pure integer recurrence into one equivalent transition. A
ratio against that C loop measures the value of the transformation as well
as execution overhead. It cannot measure the speed of a single function
call or imply a general speedup over an equally transformed C program.

## Eligibility and proof

Commit 1621a879 checks a complete two-argument function with a private
mutable accumulator and index, exact loop edges, constant start, unit
increment and a final return of the accumulator. Either the body or its
guarded helper must compute `(x * m + i) % d` with integer literals
`m >= 0` and `d > 1`. The bound, seed, names and constants are variable.
The helper must have no closure, async, generator or effectful instructions.
Every call checks its visible code identity. No guard holds a reference to
guest memory beyond the call. Malformed edges, immutable stores, mixed
types, insufficient logical depth and changed targets decline to ordinary
dispatch.

For nonnegative inputs, write a block of width w as
`B(x,i) = (a*x + b*i + c) mod d`. Its successor begins at `i+w`.
Composing the two doubles the width and yields coefficients
`(a*a, a*b+b, a*c+b*w+c) mod d`. Six doublings suffice. Before folding,
the worker bounds **every original** multiply and add using the larger
of the initial seed and d−1, and the largest index. It also checks the
composed expression independently. There are no observable intermediate
stores, callbacks or branches. Positive truncating remainder agrees with
modular arithmetic here. Signed inputs use a scalar checked implementation.
A failure can retry from original arguments because only private integers
have changed. A partial final block evaluates the remaining guest steps.
The worker bounds polling intervals to 256 guest iterations. The automatic
dispatcher separately excludes cancellable tasks.

The reciprocal is ceil(2^64 / d). For a nonnegative numerator y with
`y*d <= UINT64_MAX`, its quotient error is less than `1/d`. The upper
half of the product therefore gives exactly floor(y/d). Intel disassembly
of the isolated optimized Rust loop contained high multiply and subtract
sequences. This uses no generated executable memory.

## Reproduction

Run at repository root. The independent Clang control accepts five integers
in order — iteration count, seed, sample count, multiplier and modulus.
It checks the full scalar reference outside timing. Each row contains
pass number, checksum, elapsed batch nanoseconds and calls per batch.
Divide the third field by the fourth before reporting time per call.
A batch uses volatile inputs and result stores. Plan creation and guard
setup are excluded. The control measures the warm arithmetic kernel alone,
so report VM dispatch, first use and setup separately.

```sh
p=benchmarks/cross-language/native-runtime/phase7
clang -std=c11 -Wall -Wextra -Werror -O3 "$p/affine-control.c" -o target/affine-control.exe
target/affine-control.exe 512 17 15 13 65521
target/affine-control.exe 80000 17 15 13 65521
target/affine-control.exe 1000000 17 15 31 1000003
cargo test --locked --lib jit::affine
cargo test --locked --features native-default --test phase7_affine
```

The C control deliberately accepts a smaller domain. It checks positive
counts up to one million, 1–1000 samples, nonnegative 31-bit inputs,
d ≥ 2 and both reciprocal bounds. Invalid arguments exit 2. A wrong
answer or unusable timer exits 1.

## Intel engineering checks

On macOS x64, Apple Clang 17 at -O3 gave checksums 53299, 61451 and
8082 respectively. The three local 15-sample medians were 23.30 ns,
7.44 µs and 93.00 µs per call. They are one-process diagnostic controls.
A second build with `-U__SIZEOF_INT128__ -fsanitize=undefined
-fno-sanitize-recover=all` exercised the portable split-word product
on eight cases including 63, 64 and 65 iterations. All checked against
the scalar oracle. Four invalid-domain cases returned 2.

During implementation, a separate isolated rustc 1.96 -O harness tested
the worker with small stand-ins for environment and bytecode types. Using
15 batches of about two million guest steps each, the 512-step helper
went from 3,538 ns with scalar reciprocal reduction to 817 ns with
four steps, 351 ns with 16 and 113 ns with 64. The 80,000-step probe
went from 528,075 to 9,512 ns and the million-step probe from 6,657,860
to 90,278 ns. These observations justified the bounded 64-step variant.
They exclude actual VM dispatch. An additional 1,232 checked comparisons
covered both bytecode forms, new coefficient pairs, signed and extreme
seeds, and iteration counts from 1 to 80,000 including block and poll
boundaries. The committed Rust tests use the actual runtime types.
Use the matched production campaign for release decisions.
