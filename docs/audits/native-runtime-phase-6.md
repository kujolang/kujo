# Kujo Phase VI engineering and rollout review

The control is [Phase V](native-runtime-phase-5.md) at ae7a8c4d.
The five-target production comparison uses 304b8c91 with the trial
`native-default` feature. Unflagged means VM startup with automatic
promotion of eligible work. This includes VM reductions. A reported
unflagged time does not imply every instruction ran as machine code.
Stable 1.10.0, release features and packages are unchanged.

See the [platform results](native-runtime-phase-6/platforms.md),
[experiment ledger](native-runtime-phase-6/experiments.md),
[array lowering](native-runtime-phase-6/arrays.md) and
[reproduction guide](../../benchmarks/cross-language/native-runtime/phase6/README.md).

## Decision

**Keep the shipping default on the VM.** The trial passed [runtime parity
and feature checks](native-runtime-phase-6/validation.md). It missed the
strict memory target on three platforms. Intel launch latency remains
unresolved. This branch does not change the release channel.

The [production comparison](https://github.com/kujolang/kujo/actions/runs/50518193333)
ran both revisions and Clang on each worker. All five [archive digests](native-runtime-phase-6/production/artifacts.json)
matched. Recomputing the ten workload summaries from each host's raw
data reproduced every result. The [decision file](native-runtime-phase-6/readiness.json)
checks the two binaries, workload identities, launch and record samples,
growth medians, six-mode differentials and a strict less-than-15% rule.
The Windows checkout used CRLF for the record probe. Its digest was
reproduced exactly. Negative checks rejected a missing host, wrong
revision, wrong probe digest and altered residency median.

### Peak memory and rollout

Peak uplift is 100 × (median automatic process peak / median explicit
VM process peak − 1) in the same trial binary. Each case has 11
independent processes per mode. Windows measures peak working set.
Compare modes within a platform. Independent peaks can vary in either
direction, especially under Linux. A negative uplift is not proof that
compilation saves memory.

| Platform | Below 15% | Worst uplift | Warm cases at or below 1.2× C |
|---|---:|---:|---:|
| Linux x64 | 10/10 | 9.60% | 5/10 |
| Linux ARM64 | 10/10 | 10.72% | 2/10 |
| macOS x64 | 2/10 | 30.69% | 3/10 |
| macOS ARM64 | 2/10 | 21.76% | 5/10 |
| Windows x64 | 2/10 | 16.91% | 8/10 |

On both Macs and Windows only dynamic scatter and invoice passed.
All five median live readings at 160 sites stayed unchanged after
another 1,000 calls. This bounds the observed growth window. It does
not resolve initial compiler residency. The Intel first-call probe
found a much larger change in resident executable text than live heap.
Measure compiler page faults and code placement on production binaries
before further cache work. The faster backend setting stays enabled
because the smaller-footprint experiment slowed the loop by 18.6%.

### Startup

The original Intel method gave 14.889 → 15.976 ms for unflagged startup
(+7.3%) and 15.505 → 15.919 ms for check (+2.7%). The paired startup
interval for V/VI was 0.868–1.016. In 40 additional launch pairs,
the ratio of unflagged medians favored VI (39.223 → 34.797 ms), but
the median paired VI/V was 1.08 with interval 0.90–1.42. Version and
VM controls also varied widely. The methods include different process
wrappers. Neither supports a reliable fix claim. Repeat on a dedicated
Intel Mac with alternating identical binary copies, instrumented loader
time and first output before approving a default switch.

### Warm throughput

Ranges span the five host medians. V/VI above one means a speedup.
VI/C below one means the Kujo trial finished sooner. These are matched
kernel timings with observable checksums. They exclude process launch.
The reference uses packed data where appropriate. They do not establish
equivalent general-purpose language or library performance.

| Workload | V/VI | VI/C |
|---|---:|---:|
| Arithmetic | 0.99–1.01 | 0.99–1.08 |
| 80,000 looped calls | 0.99–1.03 | 0.98–1.12 |
| 512 looped calls | 0.80–1.02 | 2.40–4.80 |
| Fibonacci | 0.94–1.10 | 0.83–1.44 |
| Lucas | 0.83–1.50 | 0.90–1.71 |
| Recursive tree | 0.99–1.03 | 0.78–1.28 |
| Fixed eight-slot array | 0.86–1.03 | 0.84–1.69 |
| Strided seven-slot array | 1.32–1.46 | 0.94–1.55 |
| Dynamic scatter | 0.99–1.17 | 1.23–1.58 |
| Invoice | 0.58–1.01 | 1.04–2.95 |

The inherited screening rule requires a median difference over 5% and
at least 80% of pairs moving over 5% in that direction. Strided arrays
improved on all five workers, Lucas on four, and dynamic scatter on
Intel macOS. The other 40 comparisons were mixed. Short loops still
pay for entry, guards and result conversion. Their cumulative crossover
ranged from 6 to 37 calls. Dynamic scatter needs index preparation
and checked updates. It never sustained a crossover on Intel macOS
in 100 invocations. Avoid promoting every short loop at startup.

The largest unfavorable median was Linux x64 invoice, 239.88 → 414.06 µs.
Its paired V/VI interval spanned 0.52–1.52. The [42-pair Intel recheck](native-runtime-phase-6/engineering/invoice-recheck.json)
using phase5/recheck.kujo gave explicit VM medians of 648.84 → 540.86 µs
after discarding each first call. That separate control cannot rule out
a Linux-specific regression. Recheck on an isolated Linux x64 host.
The [full tables](native-runtime-phase-6/platforms.md) retain slower
medians, explicit VM and eager JIT results and startup costs.

The 12,000-operation record probes improved 1.82–2.41× for JSON,
2.47–3.90× for split misses and 2.11–2.91× for split hits. These
compare V with VI only. Local held-out log processing gained 1.11–1.15×.
The [application controls](native-runtime-phase-6/experiments.md) cover
dictionary locality, UTF-8, nested calls, JSON, compact arrays and
offline AI replay. They use different builds from the production matrix.
