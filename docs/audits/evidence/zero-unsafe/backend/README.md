# Checked execution candidate

The comparison branch retains the native implementation. No release has been promoted. The source gate covers repository Rust sources including vendored code. It excludes dependencies fetched by Cargo.

## Local evidence

The Mac runs compare the release profile with LTO off and 16 codegen units on the same Intel host. The controls are the binaries recorded in the parent launch report. Files ending in baseline use v1.11.0 at 82c79a67. Files ending in launch use the pre-backend branch at b0c58604.

Stages 1 through 3 select the checked backend explicitly. They cover recursion (8800ddad), guarded reductions (d3b64abc) and indexed sums (5b3cc9b2). Stage 4 uses the unflagged candidate at 4b3efabb against each native launcher with the JIT flag. The paired harness excludes two warmups, reverses the execution order each round and reports the median paired percentage over 20 pairs. A negative number indicates faster execution. The callback and checked arithmetic cases use bytecode fallback. Separate diagnostic runs observed two plan hits for recursion and 161 each for nested reads and integer keys.

The default CSV and JSON files cover the same stage 4 full CLI against each unflagged control using the release measurement and static analysis runners. These report differences of medians. The JSON retains the uninstrumented samples and binary digests. The candidate had slower medians on 4 of 24 cases against v1.11.0 and 8 against b0c58604. Project check was slower in 19 of 21 pairs against v1.11.0. Single-run differences are evidence for retesting, not proof of a cause.

## Release blockers

On the [first candidate run](https://github.com/kujolang/kujo/actions/runs/51709221646), both fixture suites passed all 150 runnable fixtures with 11 skips and zero interpreter fallbacks in dual mode. The full Rust suite stopped during compilation on the missing unary direct call API. Two of four local CLI JIT execution contracts required native diagnostics. These tests remain in place. The default candidate cannot claim native compilation. Historical tests guarded by the retired runtime-jit feature do not run on this candidate. The [native control](https://github.com/kujolang/kujo/actions/runs/51707099711) retains those tests and passed 4,887 Rust tests with 30 ignored.

## Stage 5 at bfc3678d

A borrowed direct-call plan now runs synchronous unary bytecode. The three existing direct-call tests for return tags, arithmetic errors and global writes passed locally along with a new detached-context test. Plain file checks skip async startup on supported platforms. All 34 general CLI contracts and 150 runnable local fixtures passed. The [Linux regression job](https://github.com/kujolang/kujo/actions/runs/51712064356/job/159858319868) compiled and reported 4,393 passed, 130 failed and 16 ignored. VM and dual fixture suites passed 150 each. The stale TODO report was regenerated in 52163b80 and the freshness test passed locally. The other 129 failures break down by failing assertion as follows.

| Native contract | Failures |
| --- | ---: |
| Diagnostics and promotion traces | 71 |
| Native execution counts | 47 |
| Compilation API | 11 |

A failed native assertion can prevent later assertions from running. These results cannot establish full semantic equivalence. Keep the comparison branch until the contract and performance gates pass.

The safe5 files use the same paired launcher protocol as stage 4. Independent startup-only trials used 120 pairs with the safe-startup option. The five compute medians fell by 40.83% to 91.30% against 1.11 and by 29.24% to 91.43% against the pre-backend control. Launcher startup versus 1.11 varied from -0.30% over 120 pairs to +5.27% over 20 pairs. The stage5-full files contain a separate full CLI rerun with hashes and raw uninstrumented samples. Twelve of 24 medians were slower than 1.11 and eight were slower than the pre-backend control. The full CLI startup case measures the version command. It differs from launching a script. The largest Mac delta against 1.11 was ASCII token processing at +6.87%. Do not infer a reproducible regression from every small difference or claim performance parity.
