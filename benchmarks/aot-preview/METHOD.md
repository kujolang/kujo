# Preview measurement contract

The [initial budgets](budgets.tsv) apply to the baseline standalone dialect,
on a GitHub-hosted Ubuntu 24.04 x86-64 runner. Freeze these thresholds
before the first measurement. Report failures and investigate before
changing a budget. The historical server has a different compiler and
permission model. It has no role in these thresholds.

Use the same source, stdin and expected stdout for the VM and ELF. Require
success, empty execution stderr, exact bytes and deterministic rebuilds.
Use at least 11 fresh compiler invocations with new output paths, 11
cold-start samples per engine and 31 warm launches per engine. Alternate
engine order. Compare medians for time, maximum observed peak RSS for
memory, actual file length for size and completed runs divided by summed
warm wall time for throughput. Include sample standard deviation and raw
samples. VM measurements are reference data. No speed ratio is a gate.

Cold here means a fresh process after requesting local cache eviction of
the program file. For the VM request eviction of both the CLI copy and
source. Shared libraries, filesystem metadata and hardware caches may
remain warm. Warm uses a fresh process with no eviction. Throughput counts
whole invocations, including launch and I/O. No persistent server is timed.
Record GNU time's Linux maximum RSS separately from latency. A zero RSS
reading on a tiny process is below reporting resolution. Enforce the ELF
memory ceiling independently with an address-space limit during a replay.
