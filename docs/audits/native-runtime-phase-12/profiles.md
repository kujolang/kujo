# Profile-guided development builds

These experiments compare two release builds with the same toolchain,
training only on the dedicated training script and basic CLI commands.
They do not replace the stock release campaigns. Each row uses the trial
columns in reverse (plain) and forward (profile-guided) order. Each probe
verifies one optimizing compiler activation, finalization and generated
return. The chain column gives the larger upper bound of two separate
multi-function processes. Values below 15% in one probe alone do not
certify a host. Peak sizes are bytes and elapsed times are microseconds.

| Platform | Plain VM | Plain auto | PGO VM | PGO auto | PGO excess | Upper | Chain upper | Plain compile | PGO compile | Startup ratio |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [linux-aarch64](engineering/50671390005/linux-aarch64/) | 12820480.0 | 15319040.0 | 7581696.0 | 9023488.0 | 19.02% | 19.02% | 22.64% | 6498.822 | 5529.463 | 0.966 |
| [linux-x86_64](engineering/50671390005/linux-x86_64/) | 14606336.0 | 17098752.0 | 10151936.0 | 10973184.0 | 8.09% | 11.54% | 15.96% | 228.1215 | 168.132 | 0.954 |
| [windows-x86_64](engineering/50678326918/windows-x86_64/) | 9218048.0 | 10067968.0 | 8658944.0 | 9117696.0 | 5.3% | 5.35% | 7.68% | 562.2 | 379.2 | 0.993 |
| [macos-aarch64](engineering/50682974557/macos-aarch64/) | 6569984.0 | 7929856.0 | 5259264.0 | 6193152.0 | 17.76% | 17.76% | 21.76% | 278.9785 | 228.0855 | 0.932 |
| [macos-x86_64](engineering/50682974557/macos-x86_64/) | 4202496.0 | 5115904.0 | 3710976.0 | 4169728.0 | 12.36% | 12.36% | 19.89% | 635.1325 | 398.431 | 1.008 |

## Reproduction and decision

The [first matrix](https://github.com/kujolang/kujo/actions/runs/50671390005)
supplied Linux data. Windows lacked shasum and was [rerun with sha256sum](https://github.com/kujolang/kujo/actions/runs/50678326918).
Both Apple toolchains reported incompatible instrumentation and runtime
profile versions (11 and 10). The [Apple retry](https://github.com/kujolang/kujo/actions/runs/50682974557)
used rustc 1.96.0 with a small generation and merge probe before training.
Linux and Windows used 1.100.1. Compare variants within each host only.
The macOS pair cannot certify shipping builds under a different compiler.
The archive hashes were checked before extraction. To verify the inputs,
run from the repository root with a trusted independent VM.

```bash
set -eu
for file in docs/audits/native-runtime-phase-12/engineering/*/*/archive.json; do
  d=$(dirname "$file")
  bash benchmarks/cross-language/native-runtime/phase12/check-profile.sh \
    "$DRIVER" "$d" "$(jq -r .revision "$file")" "$(basename "$d")"
done
```

Absolute automatic peaks dropped 9.4–41.1% and instrumented compilation
times dropped 14.9–37.3%. VM peaks also fell. Single-function overhead
passed on Linux x64, Windows and Intel Mac. Only Windows also cleared both
chain bounds. Held-out automatic application wall-time ratios spanned
0.953–1.033. Do not promote PGO to production. The next experiment should
attribute executable pages touched by successive distinct compilations,
especially on ARM64, and compare against the exact shipping toolchain.
