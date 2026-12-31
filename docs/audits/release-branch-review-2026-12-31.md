# Kujo release branch review · 31 December 2026

## Release decision

[Kujo 1.12.0](../RELEASE_NOTES_1_12_0.md) is published. No further branch
merge is needed for this release. Keep the experiments below separate.

### Qualification

GitHub reported **zero open Dependabot alerts** after the direct extension
update in `6837df1e`. All four alerts cleared without merging a bot PR.
The clean extension install, checks and npm audit passed. The candidate notes
were reviewed against the changelog.

The [main gate](https://github.com/kujolang/kujo/actions/runs/52990822048)
passed on `df25df82`, including minimum Rust and feature combinations.
Windows filesystem checks passed. The local macOS x64 archive and offline npm
installation reported 1.12.0 and matched byte for byte. Each runtime mode
passed all 150 runnable fixtures. The first [artifact rehearsal](https://github.com/kujolang/kujo/actions/runs/52997354902)
stopped on a database pool timing assertion. The revised test retains both
leases until all workers finish and checks ten timeouts.

### Publication

The [final rehearsal](https://github.com/kujolang/kujo/actions/runs/53007350925)
passed on `c664762e`. After approval, the signed tag
[v1.12.0](https://github.com/kujolang/kujo/releases/tag/v1.12.0) shipped
all five native archives, the source archive, checksums and notices. The
[publishing workflow](https://github.com/kujolang/kujo/actions/runs/53035654550)
finished after npm processed the Linux x64 package. All six npm packages
matched the reviewed build artifacts. Clean native installs, upgrades from
1.11.0 and clean npm installs passed on all five targets. The
[publication record](../../release/kujo-1.12.0-publication.json) includes
the workflow IDs, artifact hashes and npm attestations.

## Work integrated

The December hardening branch at `895fbfe3` conflicted on 23 paths. The
maintenance changes were ported by topic, retaining newer main implementations
for launcher and benchmark input bounds, package metadata and bundled modules.
The historical audit files and benchmark claims remain on the source branch.

| Area | Commits | Outcome |
|---|---|---|
| File copy and promises | `858f17ea`, `4f992499` | Reject same-file aliases before truncation and preserve mixed cached and pending result order. |
| HTTP callbacks | `2d9e593e`, `2ac479ad`, `bdd68a8e` | Use a private request stack and test shutdown after request admission. |
| Dependencies | `33a67f5b`, `20699304`, `5213d414` | Pin upstream ArcForge with the unused password store disabled. No third-party Rust source was added to the inventory. Add an exact-version MPL-2.0 exception and source notice for the existing Windows dependency `bcode_confined_fs`. |
| Database | `7815fccd` | Recover abandoned leases, enforce deadlines, reset sessions, preserve scalar types and honor PostgreSQL trust roots. |
| Agent Project and Doctor | `8aaefeb5`, `8040767c` | Bound prompts and metadata, isolate Workcell runs and limit npm script discovery. |
| Fixtures and DocGen | `b885f00c`, `fbe453fd` | Verify expected exits, supervise output, stage generated files and allow resolver startup in the localhost diagnostic test. |
| TLS and static serving | `f1434b7c` | Bound certificate and key inputs and report the bound listener. |
| Data and archives | `f194716b` | Coordinate KV and JSONL writes, stream hashes and ZIP inputs and check archive aliases and cycles. |
| Source editing | `b763f2ca` | Preserve source positions, line endings and previews and stage bounded file edits. |
| Modules and concurrency | `d59663c9` | Evaluate selective imports once, refresh module snapshots, verify cached bytecode, interrupt blocked waits and preserve async write order. |

**Local search review is closed.** Both committed search tips are ancestors
of main. The three uncommitted files in the older checkout match `a6f46b94`
byte for byte. Applying that patch would undo later work beginning at
`ddb4df71`. The checkout and its local files were left intact.

## Local verification

The default Rust suite passed 3,528 tests with 14 ignored. All 150 runnable
Kujo fixtures passed in VM, dual and interpreter modes. The separate Tiny
Builds compiler passed its locked tests with a refreshed lockfile.

**Dependabot remediation.** The four moderate [alerts](https://github.com/kujolang/kujo/security/dependabot)
were all in `tools/vscode-kujo-extension/package-lock.json`. Commit `6837df1e`
updated the language client override from minimatch 11.0.12 to 11.0.31
(#15–17) and the resolved nonrecursive glob matcher from 1.1.0 to 1.1.14
(#18). An independent clean install passed all five extension tests, including
1,242 matching observations. npm audit reported zero vulnerabilities.

The root and Tiny Builds lockfiles passed strict dependency audits before
the version bump. The isolated Linux keyring fixture keeps three documented
maintenance warnings for its legacy backend. Its hosted interop check passed
on `d9a03945`.

See the [pre-version evidence](../../notes/2026-12-31_08-34_kujo-release-readiness.md)
for scope, results and platform limits.

## Deferred by scope

- SQLite reuse at `6e8350e1` needs a measured benefit. The larger profiling
  branch contains incomplete runs. Its HTTP fix was recovered separately.
- CI changes at `d801f8ca` leave 18 stable Rust action references in the
  simulated tree. Refresh with separate stable and minimum-version coverage.
  The older toolchain pin at `4c64b915` predates the PDF/HTML and search
  smoke targets. Keep current coverage and revisit the pin independently.

| Work | Recommendation |
|---|---|
| Native exports and retained files | Treat the 42 distinct `codex/kujo-*` tips as a related series. `a6f3228b` has 157 commits outside main and 12 conflicting paths. Review the generator, native ABI, retained file operations and runtime changes separately. Preserve the side commit `af7a7ebc` for `instance_out32`, absent from the yield tip. Run the export harness and platform file tests before promotion. |
| PostgreSQL leases | `ed099fa8` adds default-off experimental reuse. Only the changelog conflicts. Require the verified TLS pool probes, cache eviction, DDL and retry checks on both runtimes after lifecycle fixes. |
| Generated HTTP responses | `d10dcac0` adds producer-side `http_stream_response`. Main's existing incremental consumer covers a different direction. Resolve server conflicts and test backpressure, cancellation and concurrency if the API is in scope. |
| BBTree | `7b463db2` includes 1,290 interpreter insertions across five source files. Require independent array aliasing, parity and performance checks. Keep benchmark publication separate. |
| Native experiments and numeric AOT | Keep the older JIT, memory, scalar, cache, field fusion and startup trials as research. Main has later ownership and search work. The local numeric compiler targets a restricted trusted subset. Preserve its local branch. |
| Cargo registry | `23eb4ca2` changes the identity of the vendored HTTP dependency. Verify registry availability and normalized packaging separately if publishing a crate. The [release process](../RELEASE_PROCESS.md) makes this optional for native/npm. |
| Evidence, demos and media | Keep historical timings, proof assets, films, concept notes and Swarm Studio out of the release merge queue. Requalify any performance claims on the candidate. |

## Original inventory of tips outside main

At the runtime baseline `2d9e593e`, excluding this report branch, 83 local
and 84 remote refs were outside main. These represent 93 branch names, 94 distinct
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
| `bench/compiler-profiles` | L+R | `6b18aeac` | Conflict 2 | HTTP fixed, evaluate SQLite, hold benchmarks |
| `bench/real-apps` | L+R | `5a455a29` | Conflict 2 | HTTP fixed, evaluate SQLite, hold benchmarks |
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
| `codex/runtime-hardening-20261212` | L+R | `895fbfe3` | Conflict 23 | Maintenance fixes ported by topic, retain historical evidence separately |
| `codex/rust-toolchain-action-pin-20261209` | R | `d801f8ca` | Clean 16 | Refresh pin coverage |
| `codex/string-cache-dispatch-experiment-20261031` | L+R | `7e07db7f` | Conflict 1 | Hold for renewed JIT gates |
| `codex/swarm-studio` | L+R | `93f5b963` | Clean 97 | Optional example only |
| `codex/utility-release-comparison` | L+R | `9c439d7c` | Conflict 2 | Separate benchmark evidence |
| `codex/v1.10-locked-verification` | R | `1f9f958f` | Clean 1 | Workflow targets fixed 1.10 revision |
| `codex/watchtower-http-callback` | L | `9353e61b` | Conflict 1 | Bytecode coverage ported, skip alternate fix |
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
