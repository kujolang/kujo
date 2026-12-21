# Fresh executable comparison

Build the [experimental driver](../../../../examples/checked_aot/README.md)
first. From this directory run the following with a new workspace.

```sh
rustc --edition=2021 -O cold.rs -o /tmp/kujo-cold
/tmp/kujo-cold /absolute/path/to/checked_aot /tmp/fresh-kujo-series > series.jsonl
```

Each of 15 rounds rotates the order of five builds and checks every
program against a separate integer reduction. Inputs arrive after build.
Build time includes linking. Process time includes launch, computation,
one line of output and exit. No benchmark samples bytecode compilation.
The Go treatments use a new empty build cache per round or a separately
primed reusable cache. Installed toolchains and filesystem caches remain
available. The Rust-backed driver is prebuilt and each Kujo result
includes its rustc subprocess. Record compiler versions, profiles and
host conditions alongside results. Keep diagnostics out of timing runs.
