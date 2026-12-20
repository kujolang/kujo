# First-use residency probe

Run at the repository root with two release executables built using the same
profile and features as the main comparison. Keep the output with the same
campaign's results.json, which identifies the control and candidate by hash.
Use the Windows executable suffix where needed.

```sh
mkdir -p target/results
rustc --edition 2021 -O benchmarks/cross-language/native-runtime/phase7/residency.rs -o target/residency.exe
target/residency.exe target/control target/candidate >target/results/residency.json
```

Four fresh processes cover the two revisions in explicit VM and automatic
modes. Each holds at an input handshake before the first call, then after
1, 2, 10, 100 and 1,000 calls. Each call runs a private integer recurrence
for 16,384 iterations. The parent independently computes the expected sum,
validates every output, samples the live child, then releases that child.
Process failure, unexpected output or missing current RSS fails the run.
The helper strips debug and JIT-disable overrides from its child commands.

Schema `kujo-phase7-residency/v1` contains OS, architecture and 24 rows.
Each row gives binary role, requested mode, completed calls, checksum,
current RSS in bytes and available platform-specific counters. Missing
fields mean the observation was unavailable. Never replace them with zero.
Use independent execution traces to identify the actual worker.

* Linux reads child status, stat and smaps. Per-mapping RSS can differ from
  the coarser process RSS reported in status. Main text covers executable
  mappings of the child binary. Other executable RSS can include system
  mappings. Anonymous executable RSS does not uniquely identify JIT code.
  The brk heap and main stack omit anonymous allocator and worker mappings.
  Minor and major faults exclude descendants.
* macOS uses ps for RSS, vmmap for physical footprint, stack and resident
  text, and heap for current malloc nodes and bytes. The main text segment
  starts at the child's reported load address. Sizes printed by vmmap can
  be rounded. Inspection can be restricted on hosted systems.
* Windows uses GetProcessMemoryInfo on the owned child handle. RSS and
  peak RSS represent working set sizes. Private commit, peak pagefile
  usage and cumulative page faults are separate observations. This API
  cannot distinguish main-image pages from generated executable pages.

Compare the first call with checkpoint zero in the same process, then
check the change between the first and subsequent calls. The VM pair
helps identify changes common to guest execution. These are single
diagnostic runs. Inspector activity, input buffers and the script's own
control flow may change residency. Counters overlap and must not be
summed. The script cannot separate backend construction from code emission
or capture all transient allocations. The normal independent peak campaign
remains the source of the rollout decision. Use separate uninstrumented
runs for latency and throughput.
