# Kujo Phase VI engineering and rollout review

The control is [Phase V](native-runtime-phase-5.md) at ae7a8c4d.
The five-target production comparison uses 304b8c91 with the trial
`native-default` feature. Unflagged means VM startup with automatic
promotion of eligible work. This includes VM reductions. A reported
unflagged time does not imply every instruction ran as machine code.
Stable 1.10.0, release features and packages are unchanged.

See the [platform results](native-runtime-phase-6/platforms.md),
[experiment ledger](native-runtime-phase-6/experiments.md),
[array lowering](native-runtime-phase-6/arrays.md) and
[reproduction guide](../../benchmarks/cross-language/native-runtime/phase6/README.md).
