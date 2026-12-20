# Verification scope

- [Parity](https://github.com/kujolang/kujo/actions/runs/50661090813)
  and [platform contracts](https://github.com/kujolang/kujo/actions/runs/50661096064)
  each passed on Linux x64 and ARM64, Intel and Apple Silicon macOS,
  and Windows x64. Named results are in [reviewed.json](reviewed.json).
  These cover the selected capability, tier, fallback, replay, module,
  recursion, cancellation, override and packaging checks on each host.
- [Linux suites](https://github.com/kujolang/kujo/actions/runs/50663944047)
  at a22cd34d passed all five jobs. Debug, release, native-default debug
  and native-default release each reported 3,513 passes including nested
  summaries (XI reported 3,505). The reduced-feature job reported 3,084
  including 1,367 minimal library, 1,559 no-JIT library and 157 integration
  tests plus one nested result. These are log totals, not unique tests.
  VM, dual and interpreter passed 150 runnable fixtures each with 11
  exclusions each. Release test linking used 16 codegen units without
  LTO. Production timings used the release profile.
- [Lifetime](https://github.com/kujolang/kujo/actions/runs/50667380684)
  verified three library and 60 integration tests per host. All five
  [artifact digests](engineering/50667380684-archives.json) matched.
  The tests check code page revocation on VM drop, disabling JIT with
  cached code, and retained values after owner teardown. This is narrower
  than proving reclamation of all allocator pages.
- [Miri](https://github.com/kujolang/kujo/actions/runs/50680800742)
  on Linux and local Intel Mac Miri and ASan passed eight isolated cache
  tests each. Local C UBSan passed nine primary probes and 16 weighted
  rows. These checks do not instrument JIT-generated machine code.
  No TSan result is claimed.
- Initial inventory and documentation failures at b9718bab and 7ac03ff5
  required updates in 284184ff and a22cd34d. A formatting failure in the
  lifetime workflow was corrected at 9a555461. Compared with the measured
  sources only the order of two Rust imports changed. No binary identity
  after reformatting is assumed. The five Linux suites preceded that
  formatting change. Formatting and the five lifetime jobs passed afterward.
- Each of ten production soaks covered 30 minutes. The last five versus
  first five RSS medians must grow by at most 1 MiB and the median pairwise
  slope must stay below 32 KiB/minute. See [per-run growth](platforms.md).
  These observations cannot rule out leaks beyond the test horizon.
