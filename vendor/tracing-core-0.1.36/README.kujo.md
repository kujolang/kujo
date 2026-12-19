This directory contains Tokio tracing-core 0.1.36 under its original MIT
license. The registry archive SHA-256 is
`db97caf9d906fbde555dd62fa95ddba9eecfd14cb388e4f491a66d74cd5fb79a`.

The Kujo patch extends DefaultCallsite with a deferred metadata constructor
for the matching vendored tracing macros. Both constructors use the same
interest cache and registration path. After first use, the callsite reads
a cached reference to its static metadata without calling its initializer.
