# Kujo-maintained ignore patch

Parallel traversal parks idle workers on a condition variable. Producers
publish to their work-stealing deques and check for waiters after every
eight entries and at the end of a directory. Pools of up to four wake
all parked peers when the producer has at least two queued entries per
waiter. Otherwise a single peer passes the wakeup along after stealing. The wait check shares a lock
with the final queue check. The last idle worker ends traversal after
verifying that the queues are empty. Walks without directory rules or
link following share their matcher across directories. Cancellation,
visitor panics, and worker launch failures wake every parked worker.
Parallel walks with no per-directory rules publish entries directly from
the directory iterator. Walks that need rules reuse the prepared entry
paths for rule discovery, then publish children after ignore setup.
Queued files have already passed ignore checks and carry no matcher reference.
The search CLI uses the caller as one configured worker. Scoped peers
retain the same wakeup and cancellation rules as an all-spawned walk.

A parallel visitor may take over a directory at a no-follow depth limit.
The visitor receives the inherited rule stack before child rules are read.
Returning None keeps normal rule discovery and diagnostic handling.
The caller-thread visitor API uses the same pool and cancellation logic.

The one-shot ignore loader moves parsed rules into its matcher. It reuses
a line buffer and shares the source path among rules from the same file.
Callers can still build a matcher from a borrowed builder.

A single Unix subtree with matching lexical and canonical paths can skip
plain anchored literals in its immediate parent's .gitignore when their
first component differs. The narrower parent matcher stays private to
that traversal and is excluded from the shared ancestor cache.

- Upstream release commit `669cb4c755db20b26c3af3d923c042ae224c7496`
- Upstream source [crates/ignore](https://github.com/BurntSushi/ripgrep/tree/669cb4c755db20b26c3af3d923c042ae224c7496/crates/ignore)
- Crates.io archive SHA-256 `df0a7d5f105e76bda602bed0a44af048542d3c9af12ec35aaf16f106c6f34270`
- License and attribution in `COPYING`, `LICENSE-MIT`, and `UNLICENSE`

The opt-in serial CLI preview can discover ignore names from walkdir's
existing directory stream. It keeps direct probes for incomplete listings
and possible filesystem case aliases.

Absolute candidates below an unchanged walk root can use their existing
path when matching ancestor rules. Local and absolute ancestors share one
iterator. Scoped parent compilation can discard unrelated anchored patterns
with a single ordinary star and a fixed extension when the extension
matcher handles them by byte comparison.

Parallel traversal can reuse the parent matcher for a complete child
listing that contains no rule files or repository markers. It retains the
walk-root node and the directory chain when following symlinks.

The serial Linux search walker can resume a rule-free subtree through
`build_descendants`. This continuation reserves the caller's open directory
budget, skips the boundary entry, and disables following links at that
boundary. Ordinary explicit roots retain their original behavior.

`DirectoryRules` exposes the existing parent, child and path matchers for
external no-follow directory enumeration. A bounded preview is usable only
when the listing is complete and unambiguous. Descendant continuation
inherits the current stack without reloading ancestors or changing the base
for anchored rules. Kujo's search tests cover the continuation boundary.

With caller participation the last worker stays on the calling thread.
The first worker owns the initial root and can start discovery during
thread creation. Work stealing remains enabled and may move the root.
A single-threaded caller still creates no additional thread.

Workers reuse the drained directory preview allocation for up to 256
entry slots. Each worker owns its buffer. No paths, errors or ignore
rules survive in the scratch space between directories.

The default type literals expand to one byte string to avoid load-time
pointer relocations. The original nested slices are emitted only in tests
for an exact alias and glob comparison. Run the standalone checks with
`rustc --edition 2024 --test src/default_types.rs -o /tmp/kujo-types-test`
and execute that test binary.

Parallel visitors may request a preview of the first 64 streaming root
entries. These entries are submitted in order before the remainder of
the same iterator. Other visitors retain streaming behavior by default.
