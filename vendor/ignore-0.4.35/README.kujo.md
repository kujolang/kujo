# Kujo-maintained ignore patch

Parallel traversal parks idle workers on a condition variable. Work
publication and batch steals share the idle lock with the final queue check.
A worker can remove its own work without that lock. The last idle worker
ends traversal after verifying that the queues are empty. Cancellation,
visitor panics, and worker launch failures wake every parked worker.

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

Single-root callers without an ordering contract can opt into a Linux
serial deque. It favors nearby siblings on short queues and depth-first
work when the queue grows. The original inline overflow limit applies.
