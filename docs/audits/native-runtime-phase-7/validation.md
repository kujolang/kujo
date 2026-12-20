# Phase VII validation

The measured runtime is 6f8204e56942f81ce77ce30afdbc5af8c4975f2f.
The trial and control have the same production profile. Compare each
later checkout with `git diff --exit-code 6f8204e5 HEAD -- src Cargo.toml Cargo.lock build.rs .cargo`.
Later changes are tests, reporting, workflows and documentation only.
The independent Intel V control and Linux frontend, SSG and build controls
used d7911fad. The 32-round application campaign used 859896fb.
All stages below refer to engineering builds.

## Execution record

| Evidence | Result |
|---|---|
| [Phase VI rebuild](https://github.com/kujolang/kujo/actions/runs/50556716886) | Locked production control, Linux x64, explicit VM, automatic and eager |
| [Five-platform parity](https://github.com/kujolang/kujo/actions/runs/50557975008) | All five jobs passed both selections. Linux x64 and ARM64 each 1,645, Intel and Apple Silicon each 1,644, Windows 1,611. Each had 11 ignored. |
| [Pinned Linux matrix](https://github.com/kujolang/kujo/actions/runs/50557974983) | Locked check and test for regular debug, regular release, trial debug and trial release. 4,763 passed and 30 ignored per configuration. Featureless library 1,217, no-JIT library 1,354, selected no-JIT integrations 152. |
| [VM, dual and interpreter](https://github.com/kujolang/kujo/actions/runs/50557974983/job/156001655217) | Each passed 150/150 runnable fixtures, 11 skipped out of 161 discovered. |
| [Isolated Miri](https://github.com/kujolang/kujo/actions/runs/50557974992) | Two weak-index view tests passed. |
| [Production](https://github.com/kujolang/kujo/actions/runs/50557974993) | Five successful matched hosts. All workloads retained. |
| [Supplementary controls](https://github.com/kujolang/kujo/actions/runs/50558117222) | Two successful jobs. Matched Intel V control, call sweeps, frontend timing, Linux SSG and alternate build. |
| [Applications](https://github.com/kujolang/kujo/actions/runs/50560261503) | Three Linux x64 datasets, four systems, 32 rounds, 384 processes. |
| [Additional platform contracts](https://github.com/kujolang/kujo/actions/runs/50561884789) | Both Macs and both Linux hosts passed. First Windows job failed five tests. [Corrected run](https://github.com/kujolang/kujo/actions/runs/50563135704) passed on Windows and Linux x64. |
| [Raw counts and individual job links](validation.json) | Counts sum Rust harness reports. They include overlapping selections and must not be added as unique cases. |

The four full configurations used pinned external fixtures. Release *tests*
used 16 codegen units and no LTO for practicality. Production profiles had
thin LTO and one unit. Full tests include docs examples, README, CLI human
and JSON contracts, diagnostics goldens, ownership, task and generator
tests and earlier phase regressions. The standard and trial binary tests
are included in the full cargo test invocations. The main development
checkout was left untouched. A sparse setup in the Phase VII worktree
was disabled after local storage recovered. Hosted builds used full trees.

The added selection exercises no-default-features and the full no-JIT
library, capability restrictions, import policies, AI replay, generator
continuations, task JIT, unsafe inventories, VM/interpreter surfaces and
unsigned archive extraction. All five tested a positive worker trace and
absence of compilation under both explicit VM and DISABLE_JIT=1, checking
the same output. This is an unsigned debug archive. It does not establish
signed release or npm installation behavior.

### Failures and corrections

- [Initial integration](https://github.com/kujolang/kujo/actions/runs/50557361249)
  caught an incorrect new signed remainder oracle and a standalone
  failure-injection interaction. See f864d4c5 and the [ledger](findings.md).
- Windows reported invalid escapes in an interpolated HTTP file path, a
  Unix-only spool success assumption and three invocations of System32's
  WSL launcher. Both test files were unchanged from VI. fde5d1fd escapes
  the paths, keeps all Unix receipt/content/mode assertions, asserts exit
  4, no published bytes and the documented unavailable error on non-Unix,
  and uses installed Git Bash for the inventory. The runtime and capability
  policy did not change. The corrected job ran all selections again.
- The archive verifier's initial path check assumed a common return type
  for two predicates. Integer division also truncated p95 ratios. Both
  errors were corrected before publishing results. Original observations
  were not changed.

### Safety and stability

Local formatting, strict unsafe and source TODO generators and Git diff
checks passed. The inventory and VM/interpreter parity targets ran in
CI. The isolated Intel AddressSanitizer harness used the actual packed
and text kernels with stand-in term and value types and a test-only
counter constructor. It checked three weights for 0–199 keys plus valid
and invalid field projections. Clang UBSan exercised all ten original
C cases and the composed control's portable high product. No sanitizers
instrumented generated code. There was no full-runtime TSan, leak check
or per-platform teardown proof.

The [Linux soak](engineering/soak.json) ran 1,800.000003544 seconds in
the trial release test profile, with 171,201,556 checked iterations of
integer recurrence, recursive calls, private mutation, copy preservation
and intermittent type changes. Of 60 samples at 30-second intervals,
the first caught process initialization. Subsequent RSS went from
31,820 to 32,140 KiB and stayed there for 38 samples. HWM stayed at
43,620 KiB after initialization. This bounded observation is specific to
one execution, distinct from the generated-code saturation probes.

### Integrity

Each of the five production ZIPs, both control ZIPs and the application
ZIP matched its GitHub SHA-256 digest before extraction. The artifact
records in production link the eight IDs to those digests. The offline
manifest binds 98 raw files. A fresh Git archive reproduced the five
summaries, aggregate readiness and the three generated reports byte for
byte. A modified file failed the digest check. The isolated positive
control and ten rejection cases passed, including changed revisions,
binary and source hashes, platform, counts, build, paths, checksum,
launch summary and missing host. The original comparator's negative tests
ran on every host. Exactly 15% fails the independent peak boundary test.
Use the [reproduction guide](../../../benchmarks/cross-language/native-runtime/phase7/README.md)
for commands. The [rollout matrix](rollout.md) scopes the remaining gaps.
