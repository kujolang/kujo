# ArcForge Windows filesystem module

Kujo only uses handle-relative filesystem operations on Windows. This copy
keeps the upstream Windows filesystem source and its public reexports, MIT
license, windows-sys features, Rust floor and lints. It excludes unused UI,
credential and other platform modules. The full package pins a Linux D-Bus
dependency that pulls unmaintained packages into the cross-platform lockfile.

Source is the crates.io arcforge-platform-fs 0.1.0 archive, SHA-256
`b53cec8554318ca6fc5585248e5baa2eed177118c40d817ef90ba095645227c`.
When refreshing, compare src/windows/filesystem.rs byte for byte and run the
Windows filesystem capability workflow and both dependency gates.
