# Kujo third-party source notices

Kujo is distributed under the MIT license. The native executable links third-party
components governed by their respective licenses.

The following components are available under the
[Mozilla Public License, version 2.0](https://www.mozilla.org/MPL/2.0/).
Their unmodified source and original notices are available in these upstream
crate archives.

| Component | Source archive |
| --- | --- |
| azul-simplecss 0.2.1 | [Download source](https://static.crates.io/crates/azul-simplecss/azul-simplecss-0.2.1.crate) |
| colored 2.2.0 | [Download source](https://static.crates.io/crates/colored/colored-2.2.0.crate) |

The Kujo source archive contains the dependency lockfile and the license files
for vendored dependencies. The lockfile identifies the remaining registry
dependencies and their exact versions.


## Native search dependencies

The pinned versions are in `Cargo.lock`. Native search links the standalone
`ignore` and `globset` libraries (MIT OR Unlicense), `lexopt` (MIT), `bstr` and `encoding_rs_io` (MIT OR Apache-2.0). It also directly
uses the existing `regex-syntax`, `regex-automata` (MIT OR Apache-2.0), `rustix`, `log` (MIT OR Apache-2.0), and `memchr` and `termcolor` (MIT OR Unlicense). Hyperlink alias values use the pinned
[ripgrep printer contract](https://github.com/BurntSushi/ripgrep/tree/669cb4c755db20b26c3af3d923c042ae224c7496/crates/printer)
under MIT OR Unlicense.
The optional `search-pcre2` feature adds the Rust `pcre2` and `pcre2-sys`
bindings (MIT OR Unlicense) and PCRE2 (BSD-3-Clause). The upstream ripgrep
executable is a test oracle and is not included in Kujo artifacts.
