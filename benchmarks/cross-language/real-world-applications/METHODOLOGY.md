# Trial protocol and interpretation

The unit of comparison is one configuration on one host. Never pool raw times
across sizes, tasks, hosts, tracks or Python versions. Ratios in the Center
are median Kujo divided by median Python for the selected metric. Smaller
is better for time and memory. Larger is better for throughput. A ratio
alone has no significance interpretation. No overall winner is inferred.

## Sampling plan

* Primary tier, additional short profiles, versions and package comparisons
  use two unscored warmups followed by 15 measured pairs. Reverse first
  language each round. Warmups are fresh processes too. Retain negative
  round numbers. Repeat high-dispersion results before decisions.
* For expensive scale probes (100k orders, 100 MB logs and larger inputs)
  use two warmups and three measured pairs to bound writes and CPU use.
  Treat these as exploratory. An endurance window uses one pair, no
  whole-process warmup and eight untimed requests per server before load.
  A zero-second server profile measures one 32-request burst.
* Use process medians, raw median absolute deviations, sample standard
  deviation (undefined for a singleton), extrema and nearest-rank percentiles.
  With 15 observations p99 equals maximum. Request percentiles use the same
  rule inside a process, then summarize those observations across rounds.
  No IID or confidence claims. Interrupted, incorrect and missing pairs
  cannot enter the exporter. Retain failed runs separately for inspection.
* A runtime-only comparison alternates old and new executables against
  identical applications, then the 25 unchanged serious-scripting tasks
  (scale 1, seed 431). Its ratio is median of within-round after/before.
  Review slowdowns over max(10%, 3 × larger relative MAD). Repeat on an
  idle host before acting. The independent archive comparison instead
  uses ratio of medians with the same review rule. Neither is a CI gate.

## Boundaries

POSIX monotonic nanoseconds from before spawn until wait4 returns include
launch, parsing, imports, database initialization inside the application,
output, driver interaction and shutdown. The harness generates inputs,
makes private copies and verifies files outside that wall interval. Service
drivers time a narrower request window after readiness. Client validation,
loopback transport and scheduling can limit throughput. Health startup
starts at driver entry. No cold cache claim. A rescan includes a separately
verified initial process, reported as fill_ms and excluded from rescan wall.
Endurance intervals include sampling overhead. Active connections, threads,
RSS and process CPU snapshots are best effort. Cache size and RSS growth
alone cannot diagnose leaks.

The controller uses the existing scripting JSON duplicate-key guard, SHA-256
and wait4 accounting conventions. One application process per sample except
the queue, whose wall spans submission through the last worker. CPU sums
user and system across measured children. CPU percent can exceed 100.
Peak MiB converts Darwin bytes or Linux KiB and uses the largest individual
process peak, never a sum of overlapping shared pages. Fixture services
and the controller consume host resources outside child CPU/RSS. Block
operations are OS counters, not byte counts. disk_bytes is final logical
scratch size including inputs, not peak temporary occupancy. All clocks
inside application phase files are ns converted to ms. Application 04
fixture percentiles cover server handling only. Peak handlers is an overlap
check, not socket count. Application 07 drained_s is throughput including
retries. Services use requests/s, logs bytes/s, client logical items/s,
others input entities/s including startup. See each case contract.

## Integrity

Each pair shares a generated fixture. Inputs other than driver-replaced settings (verified at version two) and isolated mutable
SQLite databases must hash identically after execution. Validate SQLite
state separately. Store case source and fixture hashes, an oracle fingerprint
over both, output hashes, process observations and an accepted contract
hash per sample. This last hash is derived after independent validation.
Exclude timing and interval keys and use reference IDs for floating-point
hits after tolerance checks. Compare accepted hashes across the cohort.
For dynamic server results the request and state checks in case.py are
authoritative. No application reads an expected answer. Manifest hashes
detect drift but do not authenticate authors. Use Git provenance and
external checksums to verify downloaded observations.

Track A uses bundled functions and standard libraries. Track B reuses Kujo
and calls the pinned Python implementation. Track C separates experimental
changes. Exact retrieval and replay say nothing about generation quality,
live inference cost or agent-authoring productivity. Token counts for
source use the same Unicode word-or-punctuation regular expression for
both languages. They count neither billed tokens nor language lexer tokens.
Dependency counts exclude standard libraries and count direct third-party
packages. Source counts exclude tests, drivers, lockfiles and documentation.
