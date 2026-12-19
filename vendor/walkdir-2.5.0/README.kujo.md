# Kujo-maintained walkdir patch

This directory contains walkdir 2.5.0 from the pinned crates.io release.
The original registry checksum is
`29790946404f91d9c5d06f9874efddea1dc06c5efe94541a7d6863108e3a5e4b`.
The source is available under the included MIT and Unlicense terms.

Kujo's opt-in serial file walker can inspect a bounded prefix of an
already-open directory stream. Small complete listings supply ignore
file names without separate metadata probes for each possible name.
The iterator retains that prefix and yields the original entries and
errors in order. Incomplete listings and names that may behave
differently on case-folding filesystems keep the direct probes.
