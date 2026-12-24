# Runtime measurement contract

Status: additive source capability, not part of published v1.5.0 binaries.

```bash
kujo run --measurements measurement.json examples/hello.kujo
```

The existing profiler now has a production collector at
`src/benchmarks/runtime_measurements.rs`, exposed through `profiler::runtime`.
The legacy `profile` command remains an interpreter timer with manually populated
function/heap collectors; do not interpret its zero counters as measured absence.
The new surface executes the ordinary VM, including its existing capability,
scheduler, JIT opt-in, failure and detached-task semantics.

## Scope and meaning

With the [optional entry cache](BYTECODE_CACHE.md), source time includes
lookup, decoding and validation. A hit skips lexing and parsing and leaves
bytecode compilation time at zero. A miss may publish the compiled entry
after the compilation span ends. Publication contributes to the overall
wall measurement. The output schema is unchanged.

One session per process. Fixed metric names and saturating unsigned 64-bit totals
bound memory and cardinality. No source text, paths, function names, values,
provider labels, exception text, or secret payloads enter this collector. There
is no event queue or network exporter. Optional clocks are monotonic wall clocks,
not CPU clocks. Process CPU and RSS reuse the existing `process_usage` host
mechanism at session boundaries only. Disabled collection reads the uninitialized collector flag and
does not read clocks or allocate per event.

| Fields | Exact interpretation |
| --- | --- |
| `wall_ns` | Wall time from collector admission after parsing/output creation through snapshot; includes compile, VM setup and teardown, excludes export |
| `source_parse_wall_ns`, `bytecode_compile_wall_ns`, `vm_setup_wall_ns` | Mutually ordered phase wall times for source read/lex/parse, bytecode compilation, and VM/JIT/global initialization. Source parsing is timed before collector admission and recorded immediately after admission; phase totals exclude process and CLI startup |
| `cpu_seconds`, `process_peak_rss_bytes` | CPU delta for this process (all threads, excluding children) and process-lifetime peak RSS from the existing Unix getrusage mechanism; null when unsupported or unavailable; RSS is not a session delta |
| `vm_entries`, `vm_inclusive_wall_ns` | Entries/time in VM execute, including resumes and nested/callback execution; inclusive totals can exceed wall time |
| `vm_call_opcodes`, `vm_return_opcodes`, `vm_native_call_opcodes` | Dispatched opcodes, not unique functions, successful calls or calls executed wholly in generated machine code |
| `jit_native_boundary_entries` | Calls through the audited Rust-to-native wrappers, covering functions, loops and scripts; does not count direct native-to-native recursion |
| `jit_native_function_entries` | Successful native function prologues, including direct native recursion; excludes loops/scripts and rejected depth-guard entries |
| `jit_call_dispatches` | Bytecode-call dispatches observed after main-VM argument preparation or at native callback-bridge entry while JIT is enabled; includes compilation retries, excludes earlier preparation failures, and is not a count of unique logical calls |
| `jit_owned_argument_dispatches` | Subset of those dispatches containing a value outside Int/Bool/Float/Null; other exclusions such as captures may also apply |
| `scheduler_rounds` | Cooperative scheduler rounds; not Tokio's internal scheduling decisions |
| `vm_closures_created`, `vm_capture_cells_created` | Created closure values and cells at MakeClosure; cumulative, not live/peak retention |
| `vm_capture_value_shallow_bytes` | Count times Rust Value size, excluding Arc/Mutex, map/string storage and referenced graph; not retained heap bytes |
| `vm_generator_states_created`, `vm_generator_state_drops`, `vm_generator_state_shallow_bytes` | Creation and drop events for VM GeneratorState; shallow size excludes continuation buffers/graphs. Rust clones are not separately counted as creation; do not infer a heap leak from subtraction |
| `vm_generator_resume_attempts` | Calls to generator_next, including exhaustion and rejected attempts |
| `tasks_admitted`, `tasks_admission_rejected` | Language-task admission, excluding callable/arity errors before admission |
| `tasks_started`, `task_queue_wall_ns` | Entry into blocking worker and sum of submission-to-entry time |
| `task_bodies_exited` | Admission release (including cancellation before worker entry); not successful completion |
| `task_completions_published`, `task_cancellations_published` | Winners taking the shared completion sender; publication attempts even if all receivers disappeared |
| `detached_tasks_observed` | Admitted tasks passed to detached observer; no implicit join |
| `promise_polls`, `promise_pending_polls`, `promise_ready_polls` | Shared receiver polls and outcomes, including cached outcomes and cooperative polling; not unique promises or wait duration |
| `jit_compile_entries`, `jit_compile_inclusive_wall_ns` | Compiler implementation entries/time, including rejection/failure and nested compilation; not successful compiled function counts |
| `jit_cache_lookup_hits`, `jit_cache_lookup_misses` | JitCompiler get_compiled/get_fn_info lookups; excludes VM inline-call cache |
| `jit_type_guard_passes`, `jit_type_guard_failures` | Executed integer/float type guard helper outcomes; zero does not mean specialization ran |

`unsupported` explicitly names total heap bytes, total Value allocation
and drop accounting, retained capture graph bytes, provider usage and provider cost.
Total allocator accounting needs a separate design: Values can be inline, cloned,
constructed directly and shared through Arc. Walking captures would add unbounded
work and could expose sensitive content. Sampling remains deferred. These limits
do not reopen completed closure/concurrency contracts.

Snapshot counters are independently read while workers may finish or continue.
No cross-counter equality is guaranteed during concurrent execution. Collection
does not wait for detached tasks; the report describes a prefix, not a complete
worker history. Separate processes have separate summaries. The Rust API rejects
a second start to prevent attribution of old detached work to a new session.

## Artifact handling and consumers

The CLI exclusively creates a new destination before compilation (0600 on Unix),
writes bounded JSON after VM teardown and fsyncs the file. It does not atomically
publish a checkpoint or guarantee a directory entry survives machine failure.
An interrupted writer can leave empty/truncated output. Consumers must bound reads
to 8 KiB, validate the schema, and hash accepted bytes. Version 1 preserves names,
units and meanings; additive fields are allowed within declared bounds.

`outcome` describes the top-level VM result, not completion of detached workers.

This is a summary artifact, not another workflow event model. Watchdog's
`runtime_measurements_adapter.kujo` validates a bounded report and its exact-byte
SHA-256 address, then attaches it to an existing caller-owned native execution
observation. Only fixed numeric/null attributes and an artifact reference enter
telemetry; report text/extensions and paths do not. Native normalization and
canonical v2 intake retain existing privacy, identity and deduplication semantics.
The caller supplies trace/span identity and observation timestamps. The consumer
rejects integers beyond the interoperable exact range instead of rounding them.

RunLedger's `runtime-measurement` command verifies bounded bytes, their digest and
the schema marker, then adds an idempotent structured note through its existing
receipt lock. Semantic validation belongs to Watchdog. Existing `correlate`
commands link the canonical trace and caller execution/workflow IDs. The note
retains a content address, not a path or duplicate counters. Preserve the original
bytes in a trusted external artifact store; digest identity does not authenticate
the producer or guarantee retention. Missing usage/cost stays null/unavailable.

Never sum inclusive wall time as CPU duration, infer safe replay from measurements,
or treat producer metadata as proof. See [end-to-end completion and ownership](WAVE_A_ECOSYSTEM_COMPLETION.md).

The four native-entry/dispatch counters are additive v1 fields. Current producers
emit them, but they remain optional in the schema so older reports still validate.
Missing fields mean unavailable, not zero. These counts have different event
boundaries: do not divide function entries by dispatches to claim a native coverage
percentage, and do not infer speed from compilation or entry counts. They provide
neither per-function attribution nor the fraction of workload CPU time in native code.

## Validation and benchmarking

`cargo test --test runtime_measurements` compares measured and ordinary program
stdout/stderr/exit status and validates real reports. Existing closure, generator,
concurrency and security gates protect behavior. Raw benchmark results and the
fresh review are recorded in `NEXT_PHASE_ARCHITECTURE.md`; no percentage overhead
guarantee applies across hosts, builds or workloads.

The [optimized campaign](../benchmarks/results/wave-a-release-2026-09-26/README.md)
records identical-profile baseline/disabled/enabled comparisons, raw samples,
binary hashes and component probes. Synced export is a material fixed cost for
short CLI runs on the measured host. Long-run production and other platform/JIT
characterization remain open; no runtime optimization or durability weakening
was made for these numbers.

## Experimental automatic tiering (unreleased)

Measurement mode keeps generic recursive frames so native entry and ownership counters retain their meaning. Time uninstrumented runs separately. Fused VM operations can consume several bytecodes per dispatch.
See the [engineering record](audits/native-runtime-performance-2026-12-18.md).

For trusted developer runs, `DEBUG_JIT_IR=asm` adds the Cranelift machine
instruction listing and emitted size to the IR on stderr for whole functions,
recursive workers and scripts. Avoid timing with diagnostics enabled. Listings
can reveal literal values and are outside the machine-readable JSON contract.

Measurement mode retains ordinary frames for speculative integer calls,
local aggregate workers and borrowed reductions. Use a separate unmeasured
run for timing and a diagnostic run with `DEBUG_JIT=1` for selection evidence.
See the [Phase II record](audits/native-runtime-phase-2.md).

Unflagged measurement runs retain VM counters in the native-default trial.
Request `--auto-jit` explicitly for tier counters. Use separate uninstrumented
timings and DEBUG_JIT traces for private reductions and guarded entries.

In the [Phase IV trial](audits/native-runtime-phase-4.md), instrumented
execution keeps the generic path. To inspect uninstrumented selection,
run separately with `DEBUG_JIT=1` and look for closed worker compilation,
emitted bytes and automatic admission counts on stderr. Bytecode charges
and generated instruction bytes do not measure heap usage or peak RSS.

The [Phase VII coverage check](../benchmarks/cross-language/native-runtime/phase7/coverage.md)
counts completed precompiled worker calls with `DEBUG_JIT=1`. Selection
alone is insufficient. IR and assembly requests retain code generation.
Runtime counters and VM debugging retain the instrumentable path.
Keep those runs separate from wall-clock measurements.

Phase VI probes paired launches outside the child process and record costs
inside it. See the [campaign guide](../benchmarks/cross-language/native-runtime/phase6/README.md).
Do not infer compilation memory from emitted bytes or retained heap size.

Phase V also excludes private recursion from instrumented execution.
Use a separate unmeasured timing process. For coverage, set
`DEBUG_JIT=1` and look for `private recursion` or `packed grouped indices`.
The latter describes a VM reduction. `DEBUG_JIT_IR=asm` records code size
for emitted functions. It does not measure executable-page residency.

### Isolated native diagnostics

The Phase XII harness sets `KUJO_JIT_DIAGNOSTICS=record` for lifecycle
intervals on stderr or `snapshot` for synchronized child observations.
Snapshot mode reads one byte per checkpoint from the observer on stdin.
Use it only with the dedicated driver and fixed input. Unset this variable
for ordinary use and throughput measurements. The diagnostic stream is
outside the public JSON contract. See the [harness guide](../benchmarks/cross-language/native-runtime/phase12/README.md).
