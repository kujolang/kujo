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
| bcode_confined_fs 0.0.1-alpha.1 | [Download source](https://static.crates.io/crates/bcode_confined_fs/bcode_confined_fs-0.0.1-alpha.1.crate) |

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

The Windows build also includes Stokaro's MIT-licensed ArcForge filesystem
module at [revision 1106d2c4](https://github.com/stokaro/arcforge/tree/1106d2c4791f419b27187d34ae30fa0b817fdcfe/crates/platform-fs). Its license follows.

MIT License

Copyright (c) 2026 Stokaro

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## Node addon

The optional Node-API addon uses the MIT-licensed napi-rs project
(https://github.com/napi-rs/napi-rs). Its crate versions and transitive
dependencies are recorded in npm/native/Cargo.lock.

```text
MIT License

Copyright (c) 2020-present LongYinan
Copyright (c) 2018 GitHub

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
