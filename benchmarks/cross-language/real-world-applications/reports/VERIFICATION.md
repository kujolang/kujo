# Verification ledger • 2026-12-29

Evidence checkout 8a8225536e7c114c0b3948aeb82b42cd1ae67794. Release
binaries independently rehashed against builds.json including the final
executable restored after clearing the worktree's release dependency
cache. The user’s other build directories and worktrees were left intact.

* 67 configurations, 2,142 accepted application observations including
  warmups, 1,882 measured. Both release controls also include 25 scripts
  and two applications each with 17 pairs per task, plus a separate six
  service windows. Counts are invocations at the workload level.
* Both verification and export passed from a fresh merge of baseline
  and extended directories. Each check rehashed the application sources.
  Runtime control tables recomputed from raw samples. Controller and
  oracle suite 15 passed, serious-scripting suite 30 passed with release
  integrations, plus cache, agent, retrieval, maintenance, queue recovery
  and two-engine statement reuse checks.
* cargo fmt --check passed. Worktree release kujo test --runtime vm and
  dual each passed 150 runnable tests with 11 skipped. Dual used no
  fallback. These runs do not execute the new Rust unit tests.
* Rust gate incomplete. An isolated debug target with debug symbols and
  incremental compilation disabled reached the disk safety guard while
  compiling the library and five integration targets. Retrying after
  freeing the release dependency cache also crossed the reserve. Cleaned
  only campaign-owned temporary build directories. Run cargo check and
  cargo test on a host with more space before merging. No pass claimed
  for either command or the targeted Rust tests.

## Public snapshot

[Live applications](https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/center/applications/)
on Worker version 899b54e6-9d07-42c0-b017-44c6705bc52b.

The previous 72 history files checked before upload matched 31,537,103
bytes. Only the landing page changed among these files, adding navigation.
After temporary propagation mismatches and retried network timeouts,
72 history files matched 31,537,167 bytes. All 883 new or changed files
matched 58,144,022 bytes against staging including downloads. The 34
unique GitHub source links returned 200. Both the staged and live pages
passed Chrome layout checks at desktop and mobile widths. The renderer
decoded 393 SVG and PNG pairs. The historical Center passed its 299-chart
check. Worker file digests are listed in the deployed SHA256SUMS.

|Archive|SHA-256|
|---|---|
|evidence.zip|1b356b601a0b6958dad3f74a43ffa8320ef4133c3d2c378ee27b83eaefd6c3e7|
|graphics.zip|a2fdb372fe1e29cf57b24a8fbb56797ac2ce52af2f2666cd78dde6e7d1f17ac1|

The campaign remains partial. See LIMITATIONS.md and gaps.json before
using this sample to plan production deployments.
