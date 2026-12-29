# Coverage and limits

Treat these as observed local trials on one shared Intel laptop. Other
processes were active. CPU speed limits varied and the operating system
managed the filesystem cache. Compare paired runs. Avoid inferring a
language effect from shifts between sessions. An earlier 25-script result
is historical and uses a different revision and workload.

* Hardware coverage excludes Apple Silicon, Windows and Linux. The Linux
  x64 Rig rejected public-key authentication. A native Windows controller
  would need equivalent process accounting. CPython 3.13 was unavailable.
  No free-threaded or JIT series, alternative VM or latest-release claim.
* Each workload covers its documented contract. The test services have
  no public ingress or authentication. JSON outside the fixture schema
  may fail differently. Queue delays use logical ticks and recovery
  requires stopping the other workers. The kill point is after claim.
  No power-loss, production database or distributed durability claim.
* The client opens fresh connections without cancellation. High fan-out
  is unqualified. The local threaded endpoint, loopback stack and driver
  can cap results. Timeout cases require at least 1,000 IDs. The service
  counts connections between batches. Its throughput includes pauses,
  instrumentation and closed-loop backpressure. Process relaunches start
  with fresh databases. In-place service crash recovery remains untested.
* Logs use alternating one-MB files because of Kujo read limits. Very
  long lines, single multi-GB files, cache eviction and first-result delay
  remain separate tests. ETL rejects invalid fields but corrupt transport
  syntax fails the run. Bulk input size is limited by storage and by
  oracle memory. CLI metadata commands are correctness probes only.
  Same-second, same-size replacements need an uncached scan. Permission
  races and untrusted trees are outside the inventory fixture.
* Retrieval measures exact search with recorded inputs and four queries.
  No ANN library, external model, paid inference or live agent session
  was used. Agent histories and credits are synthetic. The seven versioned
  edits in 09 are prescribed changes. No independent authoring experiment
  or developer productivity estimates. Source measures exclude drivers.
  Installation time, whole deployment footprints, peak scratch occupancy
  and every internal phase are not available.
* The optional package series includes interpreter and import cost on
  small tasks. Its versions came from locally available distributions
  isolated per case. Use the pins beside each application and inspect
  environment.json. Warm persistent library sessions may behave differently.
* No 30-minute, two-hour, eight-hour or 24-hour result is established
  here. Repeat on a dedicated, thermally stable machine with disk and
  memory monitoring. Five minutes can reveal degradation but cannot
  establish steady operation. Unmeasured sizes and missing telemetry
  have no score. See the individual manifests for the exact matrix.
