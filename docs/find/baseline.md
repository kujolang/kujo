# Native Find baseline and implementation plan

The implementation worktree starts at native grep commit
`601831bc755e120f768c97b23fd17b7de4184a79`. The original checkout
is divergent and has pending grep changes in command, scan, and walk.
The active grep hardening checkout also uses 601831bc. Neither checkout
is a target for changes.

Grep already uses vendored ignore and globset with a sequential iterator
and work-stealing parallel visitor. The shared walker must preserve grep's
type recognition, explicit files, .rgignore, and ordered output. Kujo's
existing fs functions offer directory snapshots, and std.search streams
regular files. Neither entry point provides fd's discovery and filters.
Use existing regex, glob, ignore, CLI, callbacks, capabilities and test
infrastructure. Do not add an external engine or runtime executable dependency.

1. Share ignore traversal setup and add typed discovery filters and budgets.
2. Expose a native CLI and opt-in compatibility binary. Expose iterator,
   callback and bounded collection surfaces for Kujo workflows.
3. Exercise grep regression tests, native-find entry points and reference
   behavior. Run release gates and measure output-equivalent release builds.

References include [fd](https://github.com/sharkdp/fd), [Blood bfd](https://blood-lang.org/bfd),
the [Blood repository](https://github.com/anomalyco/blood) and its
[release history](https://blood-lang.org/changelog). The current test host
is Intel macOS, which the published bfd 0.1.2 manifest does not support.
