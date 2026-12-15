# Native Find Linux runtime layouts

This experiment modifies the pre-integration CLI layout. Reproduce a
historical report from its recorded source revision. Use
`native-find-qualification` for the ordinary Cargo release with deferred
loading.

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
