This directory contains Tokio tracing 0.1.44 under its original MIT license.
The registry archive SHA-256 is
`63e71662fa4b2a2c3a26f570f037eb95bb1f85397f3cd8076caed2f026a6d100`.

The Kujo patch moves macro-generated callsite metadata into a synchronized
first-use initializer on builds with the `std` feature. Its field names and
callsite identity stay stable and subscribers still see registration and
filtering through tracing-core. Builds without `std` use the upstream
static initializer. Kujo's Rust version supports `std::sync::OnceLock`.

This source patch works with the matching vendored tracing-core. The
registry-normalized Kujo manifest does not apply workspace patches.
