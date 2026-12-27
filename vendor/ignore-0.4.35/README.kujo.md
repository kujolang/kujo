# Kujo-maintained ignore patch

Parallel traversal parks idle workers on a condition variable. Producers
publish to their work-stealing deques and check for waiters after every
eight entries and at the end of a directory. The wait check shares a lock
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

When a Linux streaming listing prevents an ignore file from opening due
to descriptor exhaustion, release the directory and retry the rules once
before visiting any entries. Reopen the directory and compare device and
inode. A mismatch or persistent exhaustion reports an error to the visitor
and skips the affected subtree.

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

For single-root Linux streaming leaf visitors opting into worker batching, the caller starts with
a serial stack. It promotes the same pending work to the worker pool
when two directories per requested worker are queued (at most 32), or
after 512 records as soon as two directories are available. A single
chain can finish without launching idle peers. This changes scheduling
only. Cancellation, bounds, and visitor error handling remain active.

When at least half the root records enqueue directories, a serial prefix
lasting 150 microseconds can lower the threshold to two at a directory
boundary. This elapsed time includes CPU work. If most root records did
not enqueue work, restart the timer after the root. This excludes startup
and parent rules while still detecting slow reads of queued siblings.
The opt-in policy samples the monotonic clock outside the record loop.

On Linux the streaming walker derives each active ignore matcher's
relative byte offset once for a directory ending in a separator.
The name from the directory record supplies the final component.
Ambiguous root overlap and absolute parent rewrites keep the ordinary
path matcher. The offsets live only for the current listing.

Linux streaming visitors can borrow a directory synchronously. On
acceptance its path allocation becomes the worker's listing prefix.
Declining the borrow preserves the existing owned visitor callback.
A terminal visitor can also decline all directory output while keeping
descent, ignore loading and traversal error callbacks active.

Filtered Linux grep opts into `linux_seed_workers` for unordered streaming
walks. With a single wide root, the caller moves directories to the front
of its existing rule-discovery buffer and queues up to one per worker
plus a spare (17 maximum) before starting peers. If rules exclude some
directories, the caller can launch with two queued entries after the last
buffered directory. This makes no additional filesystem queries. Serial
walks and consumers using `linux_batch_workers` retain their original order.

After startup, Linux grep can also share a directory when the worker has
no other queued work. This applies only to a completed rule-discovery
buffer with at least 32 entries, all regular files. Up to four workers
claim four records at a time. The shared listing retains the original
directory descriptor and immutable basenames. Each worker runs the
normal ignore and leaf checks on its own records. A helper that arrives
late can find no records left. Incomplete listings, directories with
children and serial walks keep the original traversal.
