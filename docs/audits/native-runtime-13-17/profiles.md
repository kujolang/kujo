# Profile-guided development builds

These experiments compare two release builds with the same toolchain,
training only on the two dedicated training scripts and basic CLI commands.
They do not replace the stock release campaigns. Each row uses the trial
columns in reverse (plain) and forward (profile-guided) order. Each probe
verifies one optimizing compiler activation, finalization and generated
return. The chain column gives the larger upper bound of two separate
multi-function processes. Values below 15% in one probe alone do not
certify a host. Peak sizes are bytes and elapsed times are microseconds.

| Platform | Plain VM | Plain auto | PGO VM | PGO auto | PGO excess | Upper | Chain upper | Plain compile | PGO compile | Startup ratio |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [linux-aarch64](engineering/50697266966/linux-aarch64/) | 12771328.0 | 15130624.0 | 7720960.0 | 9555968.0 | 23.77% | 25.36% | 25.62% | 4631.4305 | 6284.583 | 0.925 |
| [linux-x86_64](engineering/50697266966/linux-x86_64/) | 14538752.0 | 17119232.0 | 10436608.0 | 11743232.0 | 12.52% | 15.03% | 16.45% | 212.6485 | 184.872 | 0.901 |
| [macos-aarch64](engineering/50697266966/macos-aarch64/) | 6578176.0 | 7929856.0 | 5292032.0 | 6504448.0 | 22.91% | 22.91% | 27.27% | 213.5 | 228.7505 | 0.974 |
| [macos-x86_64](engineering/50697266966/macos-x86_64/) | 4194304.0 | 5103616.0 | 3710976.0 | 4427776.0 | 19.32% | 20.24% | 27.34% | 645.3945 | 469.2375 | 0.948 |
| [windows-x86_64](engineering/50697266966/windows-x86_64/) | 9213952.0 | 10024960.0 | 8701952.0 | 9351168.0 | 7.46% | 7.53% | 10.67% | 637.8 | 550 | 1 |

[Engineering run 50697266966](https://github.com/kujolang/kujo/actions/runs/50697266966)
used 458a6134, before the numerical changes. The new training workload
exercised two separate generated functions. Verify each directory with
phase12/check-profile.sh using the digest-verified archive revision and
host. The profile lowered absolute automatic peaks across all five
machines. VM peaks also fell. Only Windows cleared both generated and
chain upper bounds. Linux ARM64 instrumented compilation took 35.7%
longer. Keep stock settings. Shared-runner startup remains exploratory.
