# Shared array depth check

An Intel Mac profile of repeated column access showed 201 of 219 sampled
column reads descending through a shared array in the VM nesting check.
The reduced program reads 8192 fields from an unchanged 512-item shelf.
The VM can reuse the existing weak depth bound when only scalars follow
the first shared array. Missing or excessive bounds still require a scan.

Build the parent ea397bc0 and this revision separately with
`CARGO_PROFILE_RELEASE_OPT_LEVEL=2 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 cargo build --locked --release --no-default-features --bin kujo-run`.
Keep both binaries and run `bash pair640 /absolute/before /absolute/after`
from this directory. The log records six interleaved fresh processes per
revision. Median elapsed seconds were 3.595 and 0.195 respectively, each
returning 2101248. This exploratory microbenchmark measures a single VM
pattern under concurrent load. Database and general speed claims remain open.

## Repeated interpreter callbacks

A fresh VM handles each bytecode callback. On the Intel test host, a second
profile found 72 of 77 sampled column-type calls still descending into the
same array through the fresh cache. Transfer only weak array identities
and their depth bounds with the callback, returning them on both success
and runtime error. The calling interpreter owns the cache, with no global
sharing. Retention uses the existing 1024-entry eviction rule. This adds
one map per interpreter and may keep weak allocation headers alive longer.

Run `cargo test --locked --no-default-features --lib callback_bridges`.
The unrelated read callback checks that the cache keeps a weak identity
across repeated invocations without retaining the array payload, then
checks that copy-on-write invalidates that identity and exposes new data.
