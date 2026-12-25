# Native Find Linux runtime layouts

This retired, multi-image experiment predates the single executable. Use its
recorded revision (or 3abd1362 for the final launcher and workflow) for
historical reproduction. Current releases use native-find-qualification.

Build in a disposable Linux checkout with Rust 1.96. The script changes
the checkout's Cargo targets and writes candidates to the output directory.
With the same checkout revision and benchmark inputs, vary one setting per
comparison.

```bash
RUSTUP_TOOLCHAIN=1.96.0 \
KUJO_FIND_PACKED_LAUNCHERS=1 \
KUJO_FIND_DEFER_GREP=1 \
KUJO_FIND_SIBLING_RUNTIME=1 \
KUJO_FIND_LAUNCHER_LTO=fat \
bash benchmarks/native-find/bundled-linux/build.sh /tmp/kujo-find-candidates
```

The LTO setting defaults to `thin` and applies to the lean launchers.
The ordinary comparison binaries and the deferred runtime images use the
repository release profile. The sibling package loads `kujo-runtime.so`
and, when requested, `kujo-grep.so` beside `kujo`. Its `fd` candidate
contains its runtime. `candidate-files.txt` lists the files hashed and
archived by the workflow.

The [runtime layout workflow](../../../.github/workflows/native-find-bundle-experiment.yml)
checks both commands against upstream fd before timing. It uses identical
searches for Blood, the candidate and the ordinary Kujo build, and records
warm and cold measurements on generated and pinned production corpora.
