# Kujo release branch review · 31 December 2026

**Hold the next tag for three fixes.** No entire feature branch needs to land as a unit.
Start with the two reproducible failures below and check the HTTP server's memory use.
This review leaves release scope and the version number open.

The baseline is [main at 837e2007](https://github.com/kujolang/kujo/commit/837e2007),
720 commits beyond [v1.11.0](../RELEASE_NOTES_1_11_0.md). The fetched local and
remote main tips agreed. GitHub returned no open PRs. The unreleased changes
already include VM arithmetic, dictionary, floating-point and byte optimizations,
native worker limits, streaming AI callbacks and optional HTTP/2. See the
[changelog](../../CHANGELOG.md). No branch integration or release certification
was performed.

## Review before tagging

| Priority | Work to recover | Evidence and acceptance check |
|---|---|---|
| 1 | Same-file copy guard from `45af2f9b` on `codex/runtime-hardening-20261212` | Main calls `std::fs::copy` directly in `src/interpreter/native_functions/filesystem.rs:2393`. A disposable eight-byte file became empty and the call returned true. Port the open-handle identity check before truncation. The file conflicts with main. Test identical paths, hard links, symlinks and ordinary copies. Review the ZIP changes separately. |
| 2 | Promise aggregation from `a98f9145` and cancellation work in its parent `f2793194` on the same branch | In `async_ops.rs:2117` the pending count replaces the full result length. Line 2154 uses the original index. The branch's mixed-input test panicked in both VM and interpreter at index 3 of length 2. The pair applies cleanly in a merge simulation. Run `await_all_preserves_mixed_cached_and_pending_promise_order` with VM, interpreter and enabled JIT. Expect all four results in order. Check cancellation and full channels too. |
| 3 | VM HTTP callback lifetime from `94767d49` in `bench/real-apps`, also in `bench/compiler-profiles` | Workers share globals. `src/vm.rs:7983–8015` creates a fresh key per bytecode/native call and assigns null afterward. `Environment::set` retains the key. The isolated change conflicts only in the changelog. Compare `9353e61b` on `codex/watchtower-http-callback` for bytecode coverage. Choose one implementation and keep both tests. Verify stable binding counts on success and failure, closures, uploads and concurrent routes. |

The first two checks used an existing macOS Kujo 1.11.0 build dated December 28,
which predates the reviewed tip. Both faulty paths remain in the reviewed source.
The HTTP finding is from source inspection. Recheck all three on a fresh candidate.
The branch's historical test results apply only to its own revision.

### Other work to review before freezing scope

- **Finish triaging the December 12 hardening series.** The 24 commits at
  `895fbfe3` change 65 files and conflict on 22. Start with the seven audit
  reports under `docs/audits/repository-hardening-2026-12-12*` on that branch.
  Compare tests against current main before porting each group.
  - Check JSONL and ordered async writes (`edf85304`), KV locking
    (`17e7d80b`, `ed32459e`) and fixture exit validation (`bf774b03`).
  - Check database lease cleanup and scalar handling (`81eed172`, `c243d984`)
    before considering optional PostgreSQL reuse. Recheck module freshness and
    single evaluation (`ed1b6519`, `df2bea93`).
  - Review formatting, launcher input limits, Agent Project isolation, editor
    positions, DocGen publication and TLS loading against later main changes.
    These are candidates for regression tests, not confirmed failures across the board.
- **Keep the benchmark changes separate.** SQLite bind and statement reuse
  (`6e8350e1`) also conflicts only in the changelog when isolated. Require database
  lifecycle tests and a measured benefit. The profile branch records interrupted
  builds and an incomplete log run. Its 249-file diff is unnecessary for the HTTP fix.
- **Refresh CI changes if included.** `d801f8ca` applies cleanly across 16 workflows
  but leaves 18 stable Rust action references in the simulated tree. Check the
  intended stable and Rust 1.89 jobs. The Kennel branch overlaps main's import
  and type-checker work. Review its separate fuzz pin `4c64b915` against today's
  smoke targets. Main still uses a floating nightly.
- **Preserve local work.** Both committed tips of `codex/native-search` are in
  main. The older local checkout has uncommitted edits in `src/search/{command,scan,walk}.rs`
  (+236/−707). Compare the working diff with later search changes before resetting
  or cleaning anything. The other two worktrees were clean and the stash was empty.

## Defer unless explicitly selected

| Work | Recommendation |
|---|---|
| Native exports and retained files | Treat the 42 distinct `codex/kujo-*` tips as a related series. `a6f3228b` has 157 commits outside main and 12 conflicting paths. Review the generator, native ABI, retained file operations and runtime changes separately. Preserve the side commit `af7a7ebc` for `instance_out32`, absent from the yield tip. Run the export harness and platform file tests before promotion. |
| PostgreSQL leases | `ed099fa8` adds default-off experimental reuse. Only the changelog conflicts. Require the verified TLS pool probes, cache eviction, DDL and retry checks on both runtimes after lifecycle fixes. |
| Generated HTTP responses | `d10dcac0` adds producer-side `http_stream_response`. Main's existing incremental consumer covers a different direction. Resolve server conflicts and test backpressure, cancellation and concurrency if the API is in scope. |
| BBTree | `7b463db2` includes 1,290 interpreter insertions across five source files. Require independent array aliasing, parity and performance checks. Keep benchmark publication separate. |
| Native experiments and numeric AOT | Keep the older JIT, memory, scalar, cache, field fusion and startup trials as research. Main has later ownership and search work. The local numeric compiler targets a restricted trusted subset. Preserve its local branch. |
| Cargo registry | `23eb4ca2` changes the identity of the vendored HTTP dependency. Verify registry availability and normalized packaging separately if publishing a crate. The [release process](../RELEASE_PROCESS.md) makes this optional for native/npm. |
| Evidence, demos and media | Keep historical timings, proof assets, films, concept notes and Swarm Studio out of the release merge queue. Requalify any performance claims on the candidate. |

## Complete inventory of tips outside main

Before adding this report, 199 local and 191 remote branches yielded 83 local
and 84 remote refs outside main. These represent 93 branch names, 94 distinct
tips and 50 tips after removing ancestors. The two shared-prelude refs differ.
The symbolic remote HEAD is excluded. Five tips produce the exact main tree,
11 merge cleanly with changes and 78 conflict.

Each row groups refs with identical commits. L means local, R means origin.
The merge column counts changed files for clean results or conflicting paths
for conflicts. These counts come from `git merge-tree --write-tree` against
the baseline. Ancestry, `git cherry`, branch diffs, main source and selected
individual merge simulations informed the recommendations. A conflict alone
does not establish missing functionality. Retain historical refs until their
owners decide on cleanup.

| Branch | Ref | Tip | Merge | Disposition |
|---|---|---|---|---|
| `bench/bbtree-kujo` | L+R | `7b463db2` | Conflict 1 | Review interpreter changes separately |
| `bench/blood-kujo-111` | R | `4912b508` | Clean 7 | Separate benchmark evidence |
| `bench/compiler-profiles` | L+R | `6b18aeac` | Conflict 1 | Extract HTTP fix, evaluate SQLite, hold benchmarks |
| `bench/real-apps` | L+R | `5a455a29` | Conflict 1 | Extract HTTP fix, evaluate SQLite, hold benchmarks |
| `bench/silk-go-compile` | L+R | `259fa274` | Clean 3 | Separate benchmark evidence |
| `bench/ssg-rig` | L+R | `e7e6bf68` | Clean 21 | Separate benchmark evidence |
| `codex/checked-assignment-validation-20261101` | L+R | `568dc612` | Identical | Already covered |
| `codex/crates-http-dependency` | L+R | `23eb4ca2` | Conflict 4 | Separate registry decision |
| `codex/depth-cache-hash-20261101` | L+R | `9fb0ed70` | Conflict 2 | Patch equivalent by git cherry |
| `codex/http-request-header-values` | L+R | `bdb9d4c9` | Conflict 9 | Header values present, check fixture if needed |
| `codex/http-stream-consumer-1.5` | L+R | `302bbb19` | Conflict 4 | Consumer present, historical backport |
| `codex/http-stream-consumer-1.6` | L+R | `92e0e0a8` | Conflict 4 | Consumer present, historical backport |
| `codex/jit-owner-reuse-20261103` | L+R | `1eea508d` | Conflict 10 | Hold for renewed JIT gates |
| `codex/kennel-tool-import-isolation` | L+R | `66029f26` | Conflict 17 | Import isolation present, revisit fuzz pin |
| `codex/kujo-buffer-observers` | L+R | `f226f9f5` | Conflict 4 | Defer with export series |
| `codex/kujo-callback-frames` | L+R | `fb61648f` | Conflict 4 | Defer with export series |
| `codex/kujo-callback-slots` | L+R | `99b28b4b` | Conflict 4 | Defer with export series |
| `codex/kujo-charset-dispatch` | L+R | `59d500ba` | Conflict 6 | Defer with export series |
| `codex/kujo-deferred-constructor` | R | `b26e771f` | Conflict 11 | Defer with export series |
| `codex/kujo-destructor` | L+R | `db5768e5` | Conflict 5 | Defer with export series |
| `codex/kujo-dispatch-outputs` | R | `429a7d44` | Conflict 12 | Defer with export series |
| `codex/kujo-editbuf` | L+R | `ed345fd2` | Conflict 5 | Defer with export series |
| `codex/kujo-export-locks` | L+R | `46eebe19` | Conflict 5 | Defer with export series |
| `codex/kujo-export-metrics` | L+R | `6f4de279` | Conflict 5 | Defer with export series |
| `codex/kujo-export-regions` | L+R | `3133da55` | Conflict 4 | Defer with export series |
| `codex/kujo-export-yield` | L+R | `a6f3228b` | Conflict 12 | Defer with export series |
| `codex/kujo-handle-mode` | L+R | `6fc4248e` | Conflict 12 | Defer with export series |
| `codex/kujo-initializers` | L+R | `8ee38e94` | Conflict 5 | Defer with export series |
| `codex/kujo-linked-records` | L+R | `9d42a184` | Conflict 4 | Defer with export series |
| `codex/kujo-mapped-words` | L+R | `60e5faec` | Conflict 5 | Defer with export series |
| `codex/kujo-module-dispatch` | L+R | `10494352` | Conflict 5 | Defer with export series |
| `codex/kujo-native-exports` | L+R | `7eb1360b` | Conflict 4 | Defer with export series |
| `codex/kujo-native-records` | L+R | `19f9d6c9` | Conflict 5 | Defer with export series |
| `codex/kujo-object-callbacks` | L+R | `b5f47b44` | Conflict 4 | Defer with export series |
| `codex/kujo-opaque-leases` | L+R | `da6f71fb` | Conflict 5 | Defer with export series |
| `codex/kujo-optional-output` | L+R | `5c7d8a37` | Conflict 5 | Defer with export series |
| `codex/kujo-outowned` | L+R | `7854518a` | Conflict 5 | Defer with export series |
| `codex/kujo-output-selectors` | L+R | `bb7379c2` | Conflict 12 | Defer with export series |
| `codex/kujo-owned-length` | L+R | `1c1303bc` | Conflict 4 | Defer with export series |
| `codex/kujo-owned-stats` | L+R | `acd9707a` | Conflict 5 | Defer with export series |
| `codex/kujo-random-bytes` | L+R | `67333d09` | Conflict 4 | Defer with export series |
| `codex/kujo-retained-instance-output` | R | `af7a7ebc` | Conflict 11 | Preserve separate instance_out32 change |
| `codex/kujo-retained-key` | L+R | `becd1f5e` | Conflict 5 | Defer with export series |
| `codex/kujo-scoped-destructor` | L+R | `50263d0b` | Conflict 4 | Defer with export series |
| `codex/kujo-shared-prelude` | L | `3a9efada` | Conflict 11 | Defer with export series |
| `codex/kujo-shared-prelude` | R | `436516d7` | Conflict 11 | Defer with export series |
| `codex/kujo-spool-sync` | L+R | `66cf09ae` | Conflict 5 | Defer with export series |
| `codex/kujo-tagged-event` | L+R | `5ab25aea` | Conflict 5 | Defer with export series |
| `codex/kujo-tagged-notice` | L+R | `03d0881a` | Conflict 5 | Defer with export series |
| `codex/kujo-temporary-handle` | L+R | `914d1c34` | Conflict 4 | Defer with export series |
| `codex/kujo-type-alias` | L+R | `f2b01e94` | Conflict 5 | Defer with export series |
| `codex/kujo-typed-outs` | L+R | `a1cd0828` | Conflict 5 | Defer with export series |
| `codex/kujo-unary-poll` | L+R | `8ade2ebc` | Conflict 5 | Defer with export series |
| `codex/kujo-utf8-vector` | L+R | `6c62deae` | Conflict 4 | Defer with export series |
| `codex/kujo-variadic-stores` | L+R | `45ab6ab3` | Conflict 5 | Defer with export series |
| `codex/kujo-visitor-retire` | L+R | `7def5e44` | Conflict 5 | Defer with export series |
| `codex/main-scalar-load-experiment-20261031` | L+R | `03603253` | Conflict 1 | Hold for renewed JIT gates |
| `codex/native-field-fusion-20261103` | L+R | `53b19056` | Conflict 3 | Hold for renewed JIT gates |
| `codex/native-find-architecture` | L+R | `7e4f9657` | Identical | Already covered |
| `codex/native-find-ascii-suffix` | L+R | `40a867a2` | Identical | Already covered |
| `codex/native-find-loader-lto` | R | `19426a70` | Identical | Already covered |
| `codex/native-find-paired-qualification` | L+R | `e6e8f401` | Conflict 1 | Archive startup qualification evidence |
| `codex/native-find-startup-jwt` | L+R | `9a816cd0` | Conflict 1 | Archive startup qualification evidence |
| `codex/native-find-startup` | L+R | `0238087a` | Conflict 2 | Archive startup qualification evidence |
| `codex/native-implementation-20261103` | L+R | `49c0d989` | Conflict 2 | Hold for renewed JIT gates |
| `codex/native-memory-gates-20261103` | L+R | `75445306` | Conflict 7 | Later JIT lifetime work on main, retain for comparison |
| `codex/native-memory-platform-20261103` | L+R | `08924627` | Conflict 9 | Later JIT lifetime work on main, retain for comparison |
| `codex/native-package-primitives` | L+R | `4c408da5` | Conflict 20 | Publication primitives overlap main, avoid bulk merge |
| `codex/native-root-hash-experiment-20261031` | L+R | `04a9321e` | Conflict 2 | Hold for renewed JIT gates |
| `codex/overwatch-http-generated-stream` | L+R | `d10dcac0` | Conflict 3 | Defer producer API |
| `codex/postgres-lease-reuse` | L+R | `ed099fa8` | Conflict 1 | Optional after database tests |
| `codex/promote-v1.2.1` | L | `817c632b` | Conflict 19 | Historical release only |
| `codex/quoteflow-pool-fairness-v1.4` | L+R | `f1a45d3b` | Conflict 8 | FIFO already present, historical backport |
| `codex/release-v1.2.1` | L | `6c9eb286` | Conflict 14 | Historical release only |
| `codex/release-v1.7.0-evidence` | L+R | `f1a220f2` | Conflict 1 | Historical release only |
| `codex/runtime-hardening-20261212` | L+R | `895fbfe3` | Conflict 22 | Port priority fixes and triage remaining tests |
| `codex/rust-toolchain-action-pin-20261209` | R | `d801f8ca` | Clean 16 | Refresh pin coverage |
| `codex/string-cache-dispatch-experiment-20261031` | L+R | `7e07db7f` | Conflict 1 | Hold for renewed JIT gates |
| `codex/swarm-studio` | L+R | `93f5b963` | Clean 97 | Optional example only |
| `codex/utility-release-comparison` | L+R | `9c439d7c` | Conflict 2 | Separate benchmark evidence |
| `codex/v1.10-locked-verification` | R | `1f9f958f` | Clean 1 | Workflow targets fixed 1.10 revision |
| `codex/watchtower-http-callback` | L | `9353e61b` | Conflict 1 | Compare HTTP tests with 94767d49 |
| `codex/weekly-gitignore-inventory-20261220` | R | `df8ee91c` | Conflict 1 | Ignore rules present |
| `codex/windows-cargo-fallback-38` | L+R | `ab15f99d` | Identical | Already covered |
| `concept/dexters-laboratory` | L+R | `9871101a` | Clean 114 | Separate creative work |
| `design/kujo-size-proof` | L+R | `cf42fd57` | Clean 12 | Separate benchmark evidence |
| `local/bounded-native-map-1230` | L | `ff29e4d1` | Conflict 1 | Only changelog differs in merge simulation |
| `local/manifest-contention-1229` | L | `5791fff0` | Conflict 1 | Only changelog differs in merge simulation |
| `local/numeric-aot` | L | `2d1ae2a1` | Clean 9 | Preserve local research |
| `local/phase1-191045` | L | `d49b35dc` | Conflict 1 | Only changelog differs in merge simulation |
| `local/phase1-200854` | L | `855588a2` | Conflict 1 | Only changelog differs in merge simulation |
| `local/phase1-refresh-1230` | L | `2a4e6cad` | Conflict 1 | Only changelog differs in merge simulation |
| `media/ai-native-film` | R | `b1e43a95` | Clean 45 | Separate creative work |
| `media/kujo-import-film` | R | `dabdd0d8` | Clean 359 | Separate creative work |
