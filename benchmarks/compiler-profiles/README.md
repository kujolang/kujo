# Kujo compiler profile trials

Intel macOS, standard features, release stripping and package overrides
unchanged. Test whole-profile LTO and codegen units together. A bin-only
override can conflict with the objects compiled for dependencies. Production
defaults remain fat LTO and one codegen unit.

## Reproduction

Use a disposable checkout with Rust 1.96.0, CPython 3.14.10, pmset and
enough free disk for a full release target plus swap headroom. Avoid other
builds, load tests or heavy desktop activity. Run here, sequentially.

```sh
python3 -B build.py thin-8 fat-1 thin-1 thin-16
python3 -B measure.py --run thin-8 thin-1 thin-16
python3 -B measure.py thin-8 thin-1 thin-16
python3 -B measure.py --pilot
```

Only use fresh output and report names. The pilot directory is reserved
for the first pair and verified separately. build.py sets
CARGO_PROFILE_RELEASE_LTO and CARGO_PROFILE_RELEASE_CODEGEN_UNITS for
variants. fat-1 uses Cargo.toml as shipped. Each gets a fresh target.
Cargo's registry cache can already be populated. Rebuild means removing
only kujolang from that target before recompilation. The controller records
monotonic wall time, binary size, executable hash and thermal/load trace.
An interrupted preparation may populate the cache, but is ineligible as
a fresh observation. Rebuilds are the primary iteration metric. No changes
to shipped build settings are part of this experiment.

The runtime comparison alternates two Kujo executables using existing
application and serious-scripting drivers. Each task receives two warmup
pairs then fifteen measured pairs. The reported ratio for a metric is the
median of task medians of within-round candidate/baseline ratios.
Whole-process elapsed time includes startup and shutdown. CPU covers
user and system time. Peak RSS is wait4's maximum, using the largest
worker peak for the process queue. All checks run against independent
oracles. Scripts use scale 1 and seed 431. See the individual CSV files,
including changes.csv for median absolute deviations and review flags.
Repeat on an idle host before acting on small changes.

## First complete binary pair

The pilot used the preserved release built at 94767d49 and thin-8
built at a95febb7. Source, vendor, manifest and lockfile matched.
Run the cross-language real-world-applications compare.py with the fat
executable, thin executable, a new output directory and
`--apps 01,02,03,04,05,06,07,08,09,10`. For the original release
build record see the sibling real-world-applications builds.json.

The fat binary was 40,971,740 bytes and thin was 46,544,016 (+13.6%).
The 35 workload pairs all passed their checks. The machine was heavily
loaded with active thermal throttling, so timing deltas are exploratory.

|Workloads|Elapsed|CPU|Peak RSS|
|---|---:|---:|---:|
|10 applications|+2.1%|+2.2%|+9.2%|
|25 scripts|+5.5%|+5.7%|+12.0%|

Five applications and twenty scripts crossed the RSS review threshold.
No elapsed time crossed the dispersion-based threshold. This provides
no reason to switch the shipping profile to thin-8 for runtime efficiency.

An initial sparse checkout omitted embedded docs/search/compatibility.json.
The input was restored and the target deleted before starting again.
A later disk-reserve stop interrupted the next fresh build. The resumed
invocation took 1,284.7 seconds and included outstanding dependencies.
Cargo timings recorded 597.8 seconds compiling the Kujo library and
463.3 seconds for the executable. Neither that invocation nor its sum
with the interrupted attempt is an eligible fresh or cached timing.
The separate cached rebuild hit disk pressure twice. No build-time
speedup can be inferred from that pilot. The executable completed
successfully before those rebuild attempts.
