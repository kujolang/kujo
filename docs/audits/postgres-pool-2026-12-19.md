# PostgreSQL pool and data handling · 19 December 2026

[Measurements and build hashes](postgres-pool-2026-12-19.json) · [API and probe instructions](../POSTGRES_TLS_POOL.md) · [Postgres Lab plan](https://github.com/kujolang/postgres-lab/blob/8bc35a7/docs/KUJO_CORE_PLAN.md)

## What changed

Kujo base 69445c16, runtime endpoint 390a0329, probe harness f8cc4c49. Each stage below used the immediately preceding release build as its comparison. The pre-existing FIFO policy, database capability, verified TLS, role reset, transaction semantics and existing default result shapes remain in place.

| Stage | Decision and evidence | VM | Interpreter |
|---|---|---|---|
| 1 · 20ce6423 | P0. Check the deadline at the final locked handoff for new and reused connections. Injected expiry tests verify retirement and refill. B13 bounded 16-caller median elapsed, ms | 2849 → 2854 | 2855 → 2849 |
| 2 · 599091ec | P1. Opt-in aggregate timing separates pool stages from the Lab dispatch trace. B13 warm checkout p99 with timing off → on, ms | 2 → 2 | 2 → 2 |
| 3 · 622a5a4d | P1. Per-call budget and bounded FIFO. B13 default 16-caller bounded median elapsed, ms | 2839 → 2845 | 2846 → 2854 |
| 4 · 33b5b68e | P1. Opt-in structured outcomes. B08 10% denied, default path requests/s | 2590 → 2614 | 2513 → 2504 |
| 5 · 390a0329 | P2. Share immutable text binds and column names, preallocate output and dispatch scalar decoding by PostgreSQL type. B17 scan elapsed reduction, paired block 1 / block 2 | 24.03% / 23.96% | 19.39% / 17.37% |

### Reliability and timing

B13 had 30 trials per suite plus 1,000 warm checkouts. All runs recovered their original sessions with 80 intentional burst expiries and no bounded-wave expiries. The separate TLS probe held a single connection against eight callers. Seven were rejected, one expired with a 250 ms budget and a subsequent read succeeded. A zero-slot queue also refused a blocked caller. A blocked driver operation can outlive the budget. No late success is allowed, but the budget is not an I/O cancellation guarantee.

Stage 2 also ran the 900-slot, 100× B25 mixed fixture. Single rolling response p95 observations fell from 472.8 to 102.5 ms on VM and 239.7 to 136.0 ms on interpreter. Timing was disabled in this comparison. The code did not change scheduling. Treat these differences as variability. Separate enabled B13 runs observed maximum resets of 31.79 and 3.51 ms. Stage 3 refines waiter depth to exclude immediate grants.

B08 handles denials inside PostgreSQL. The separate runtime probes verified duplicate key 23505, transaction aborted 25P02, permission denied 42501, rollback, subsequent write, redaction, closed handle, typed rows, duplicate column names, Unicode, NULL and empty strings. Successful payloads can contain private application data. No automatic retry, scheduler rewrite or cross-tenant lease reuse was introduced.

## Bulk measurements

Five adjacent pairs of stage 4 and 5, alternating which build ran first. The additional five B17 pairs started in reverse order. Each B17 observation is the median of five 100,000-record scans at 4,096 rows per page. A signed change is 100 × (candidate / control − 1). The table uses the median of paired changes. A negative time is an improvement. Throughput improves when positive.

| Metric | VM | Interpreter | Interpretation |
|---|---:|---:|---|
| B16 · 500-pair import throughput | +6.63% | +30.14% | Three wins out of five each. Large reversals across rounds. |
| B17 · elapsed, first block | −24.03% | −19.39% | Four wins each |
| B17 · elapsed, repeat | −23.96% | −17.37% | Five VM wins and four interpreter wins |
| B17 · time in query calls, repeat | −42.49% | −34.48% | Includes transport and client conversion |
| B17 · process CPU time, repeat | −24.86% | −18.74% | Includes Kujo iteration |
| B18 · 1 MiB varied payload p95 | +0.06% | −8.04% | No repeatable gain across engines |
| B19 · projected documents/s | +7.22% | +4.09% | Four wins each, one slow first round |
| B19 · full documents/s | +1.74% | −4.14% | Mixed result. No JSON parser change. |

Keep the data-path change for B17. It reduced redundant allocations without a new API. The tests prove text backing storage is shared, not that transport is zero-copy. No attribution to any single optimization within stage 5. No standalone allocation profile, remote compute, full open-loop B25, or sustained production test. Do not extrapolate these results to Neon.

## Reproduction and limits

- Local macOS, PostgreSQL 14.20, disposable loopback TLS on a RAM disk, Lab 8bc35a7. No hosted services. Host load and storage pressure varied. Formatting overlapped part of the second B16 candidate. One stage 4 round 2 VM B17 small-page worker exited 4 without a specific diagnostic. Cleanup succeeded. The raw failure was retained and the whole suite retried before computing the complete pair.
- At each revision build with `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_INCREMENTAL=0 cargo build --locked --release --bin kujo -j 5`. Put that binary first on PATH for the Lab supervisor and children. Hash each binary. These profile overrides differ from the shipping build.
- Run `./local-tls.sh b13 vm` and repeat with interpreter for stages 0–3. Use `./local-tls.sh mixed` for 1–2. For the separate enabled arm add timing=true to the copied Lab sized_pool config for stage 2 only. Run b08 for 3–4, b16 and b17 for 4–5 with each runtime. Use `./local-tls.sh b18` and `./local-tls.sh b19` for both engines. B18 and B19 each contain five trials per runtime. Reconcile calls and rows before comparing. The final `./local-tls.sh queue` passed 50 checks per engine.
- Checks passed with the same profile overrides for `cargo test --locked --release --lib database` (24 baseline, 29 final), `--lib postgres` (4), `--lib capabilities` (1) and `--test database_lifecycle` (4). Filters overlap. Also passed `cargo fmt --check`, `git diff --check` and `scripts/test-local-pg-pool.sh`. Scope was database paths. The full unrelated Rust suite and cross-platform CI were not run.
- Audit scope covers baseline, complexity, time, memory, bounded output, error handling, identity and secret boundaries, concurrent state, compatibility, tests and docs. No dependencies, CI policies, AI context, prompts, retries or agent tooling changed. Timing retains fixed counters only. No resource or throughput threshold was added to CI.
