# Automatic execution coverage

Run these commands from the repository root after the extended campaign.
Keep the exact trial executable and generated dynamic.json and invoice.json
in place. On Windows pass target/candidate.exe as the executable.

```sh
p=benchmarks/cross-language/native-runtime/phase7
rustc --edition 2021 --test "$p/coverage.rs" -o target/coverage-tests.exe
target/coverage-tests.exe
rustc --edition 2021 -O "$p/coverage.rs" -o target/coverage.exe
target/coverage.exe target/candidate target/results >target/results/coverage.json
```

The helper launches ten new unflagged processes with DEBUG_JIT=1 and
without IR dumps, disabled-JIT overrides or VM tracing. Each uses the same
program, arguments, frozen checksum and invocation count as phase5/corpus.kujo
extended. Diagnostic durations are excluded from performance summaries.
The helper checks SHA-256 of the executable and probe before and after using
the host digest utility. Compare these to the campaign candidate and
probe.kujo hashes before admitting the evidence.

For every case, path gives the required strategy. Only executions counts
actual matching **successful returns**. Selection messages, declines,
other functions and compiled definitions do not count. The eight native
cases require precompiled Rust workers. Dynamic scatter requires a fused
typed grouped VM reduction. Invoice requires a borrowed VM reduction.
Neither reduction counts as generated native code. A case passes when
all result lines have ordered indices, the expected checksum and positive
durations, the child succeeded and exactly one matching execution was
observed per invocation.

A false verified flag preserves failures in the artifact for review.
Always gate on that flag and recheck case counts and identities. Separately,
backend_activations counts automatic compiler admission reports emitted at
normal teardown. Even a backend with zero admitted attempts is counted.
compile_attempts sums admitted attempts including unsuccessful lowerings.
backend_free requires no admission reports, initialization failures or
machine-code emissions. These are diagnostic observations on the tested
build and depend on normal exit and working trace hooks. A crashed or
missing child cannot pass verification. No statement about operating
system page residency follows from these counts.

For a negative control, running the same diagnostic against the local
Intel Phase VI engineering executable verified all ten result streams,
both VM reduction paths and eight automatic backend activations. It
correctly failed the new precompiled execution gate.
