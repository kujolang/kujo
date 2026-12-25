# Checked execution candidate

The comparison branch retains the native implementation. No release has been promoted. The source gate covers repository Rust sources including vendored code. It excludes dependencies fetched by Cargo.

## Local evidence

The Mac runs compare the release profile with LTO off and 16 codegen units on the same Intel host. The controls are the binaries recorded in the parent launch report. Files ending in baseline use v1.11.0 at 82c79a67. Files ending in launch use the pre-backend branch at b0c58604.

Stages 1 through 3 select the checked backend explicitly. They cover recursion (8800ddad), guarded reductions (d3b64abc) and indexed sums (5b3cc9b2). Stage 4 uses the unflagged candidate at 4b3efabb against each native launcher with the JIT flag. The paired harness excludes two warmups, reverses the execution order each round and reports the median paired percentage over 20 pairs. A negative number indicates faster execution. The callback and checked arithmetic cases use bytecode fallback. Separate diagnostic runs observed two plan hits for recursion and 161 each for nested reads and integer keys.

The default CSV and JSON files cover the same stage 4 full CLI against each unflagged control using the release measurement and static analysis runners. These report differences of medians. The JSON retains the uninstrumented samples and binary digests. The candidate had slower medians on 4 of 24 cases against v1.11.0 and 8 against b0c58604. Project check was slower in 19 of 21 pairs against v1.11.0. Single-run differences are evidence for retesting, not proof of a cause.

## Release blockers

On the [first candidate run](https://github.com/kujolang/kujo/actions/runs/51709221646), both fixture suites passed all 150 runnable fixtures with 11 skips and zero interpreter fallbacks in dual mode. The full Rust suite stopped during compilation on the missing unary direct call API. Two of four local CLI JIT execution contracts required native diagnostics. These tests remain in place. The default candidate cannot claim native compilation. Historical tests guarded by the retired runtime-jit feature do not run on this candidate. The [native control](https://github.com/kujolang/kujo/actions/runs/51707099711) retains those tests and passed 4,887 Rust tests with 30 ignored.
