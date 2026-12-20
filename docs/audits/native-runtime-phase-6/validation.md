# Phase VI verification and rollback

The [five-platform parity run](https://github.com/kujolang/kujo/actions/runs/50518701061)
used ed7fbcdc. It exercised the normal library and selected integration
tests, then repeated the native-default selection. Counts sum Rust test
summaries across configurations, so they include repeated tests.

| Executed target | Passed | Failed | Ignored |
|---|---:|---:|---:|
| [Linux x64](https://github.com/kujolang/kujo/actions/runs/50518701061/job/155878950056) | 1629 | 0 | 11 |
| [Linux ARM64](https://github.com/kujolang/kujo/actions/runs/50518701061/job/155878950085) | 1629 | 0 | 11 |
| [macOS x64](https://github.com/kujolang/kujo/actions/runs/50518701061/job/155878950101) | 1628 | 0 | 11 |
| [macOS ARM64](https://github.com/kujolang/kujo/actions/runs/50518701061/job/155878949798) | 1628 | 0 | 11 |
| [Windows x64](https://github.com/kujolang/kujo/actions/runs/50518701061/job/155878950011) | 1595 | 0 | 11 |

These include call identity, closed recursion, signed remainder, private
arrays, captures, imported globals, task policy, cancellation, errors,
alias and ownership tests. The trial includes machine-readable CLI tests.
The Linux x64 job additionally runs benchmark and coverage smoke checks.
The eight prior [Windows dispositions](../native-runtime-phase-5/windows.md)
remain relevant. Platform-specific exclusions still apply.

## Feature and safety checks

The [expanded Linux run](https://github.com/kujolang/kujo/actions/runs/50519741841)
used 589263b9. Locked Cargo checks and full suites passed for normal
and native-default builds in debug and release. Each configuration
reported 4,742 passed, zero failed and 30 ignored across test summaries.
The featureless library passed 1,215 tests with one ignored.
The no-JIT configuration with other runtime features passed 1,352 library
tests with two ignored and 152 selected integrations. VM, dual and
interpreter fixture runs each passed 150/150 runnable cases, with 11 skipped
by the repository policy. The release test configuration uses 16 codegen
units and no LTO to control linking costs. The production benchmark uses
one codegen unit and thin LTO.

Earlier runs exposed HTTP assumptions in featureless tests, a moved
test input, stale line inventories and unavailable sibling SDK fixtures.
Tests now assert disabled behavior or select the matching feature.
The full-suite workflow checks out the pinned SDK fixtures. Inventory
updates came from the repository generators. The superseded runs
[50517501680](https://github.com/kujolang/kujo/actions/runs/50517501680),
[50518193366](https://github.com/kujolang/kujo/actions/runs/50518193366),
[50518193371](https://github.com/kujolang/kujo/actions/runs/50518193371)
and [50518701059](https://github.com/kujolang/kujo/actions/runs/50518701059)
remain visible.

[Linux Miri](https://github.com/kujolang/kujo/actions/runs/50519741934)
and Intel Mac AddressSanitizer each passed two isolated tests of the
weak index cache using a minimal Value definition. The local Miri
sysroot lacked a dependency. UBSan covered the ten C reference cases.
None of these tools instrumented generated machine code. There was no
full-runtime sanitizer run, thread sanitizer, multi-day soak or independent
post-teardown mapping audit. Local disk space constrained full Cargo
validation to hosted machines. Local reruns of README, examples and CLI
JSON contracts passed 2, 6 and 22 tests respectively.

## Deployment boundary

The performance build at 304b8c91 precedes the test ownership fix and
the one-shot backend failure test. The latter places the existing fallible
constructor in a closure and injects a failure only under cfg(test).
The parity and extended suite commits include that change. Subsequent
work concerns measurement tooling, validation workflows and evidence.
The production artifacts were not rebuilt at the documentation tip.

Ordinary builds still start in VM mode. Use `--auto-jit` for a trial,
`--jit` for explicit JIT or `--interpreter` for interpreter execution.
For a trial binary, use `--vm` or set `DISABLE_JIT=1` to prevent native
promotion. To remove the default trial, rebuild without `native-default`.
The no-JIT build remains separate. No release artifact was switched,
no persistent executable cache was added and there is no standalone AOT
compiler. Before promotion, repeat the full matrix on the proposed
release revision, require every memory comparison to pass, confirm
startup on isolated hosts, check representative application latency
and review fallback, packaging and rollback on all targets.
