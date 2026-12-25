# Phase D audit and evidence

[Checklist](../SERIOUS_SCRIPTING_ROADMAP.md#phase-d) · 2026-12-25

## Before implementation

Compared the Phase C base ec632cb0 with origin/main 61784cb6. Keep the
Phase B report independent. No runtime change is needed.

* S4 and 07. Kujo has POSIX file_lock, bounded no-follow reads and atomic
  file publication. [Dispatch a397e6d](https://github.com/kujolang/dispatch/blob/a397e6d/docs/contracts/recovery/retained-host.md)
  owns inspect, plan, repair and admission. [Retained recovery](../RETAINED_HOST_RECOVERY.md)
  and [parent finalization](../PARENT_FINALIZATION.md) require surviving
  authority, independent lookup and a separate terminal decision.
  [Ability 1310603](https://github.com/kujolang/ability/blob/1310603/docs/controlled-http.md)
  rehearses controlled HTTP publication. Workcell bc3f47a owns workspace
  preservation and cleanup. Use a single local fake with an atomic counter
  for deterministic process kills. Do not add another HTTP write adapter,
  general scheduler or journal repair implementation.
* 11. Existing HTTP options support redirect denial, time and byte limits.
  Replay Lab bc243a5 exercises AI cassettes. Preserve strict AI replay and
  its hermeticity test. Add one opt-in synthetic GET with its own format.
  Reuse Phase C validation before rendering.
* 07e. Eval 80d22be exports check_json_value_equals in src/checks.kujo.
  RunLedger ab0ec5d exports new_record in src/record.kujo. Call the real
  modules from their project roots. Keep evidence separate from authority.
