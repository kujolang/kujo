# Search from the command line

A standard Kujo build includes `kujo grep`. Run it from any directory.

```sh
kujo grep "TODO" .
kujo grep --json "function" ./src
kujo grep --files
kujo grep -n -C 3 "error"
kujo grep -F -g '*.kujo' 'import ' .
```

Use `-t` to select registered file types, `--type-list` to enumerate them,
and `-g` to apply a glob override. Directory searches respect ignore files
and skip hidden files by default. Explicit files bypass traversal filters.
Use `-u`, `-uu`, and `-uuu` for progressively less restrictive selection.
Set `RIPGREP_CONFIG_PATH` to a file with one option or argument per line.
`--no-config` disables this configuration lookup.

The default regex engine supports Unicode and avoids backtracking.
`--fixed-strings` enables literal search. Use `-U` for multiline expressions.
Line mode streams input, while multiline can buffer the entire input and
its match spans. Web encoding labels are accepted with `--encoding`. The
automatic mode recognizes UTF-8 and UTF-16 signatures. A byte-order mark
takes precedence over a named encoding. `--encoding none` searches raw bytes. Default binary detection uses NUL bytes. Use
`--max-bytes` to limit the bytes read per input before text decoding. On
compressed or preprocessed input, the limit applies to the helper's
output.

Use `-z` to stream decompressed files through codecs found on `PATH`. Kujo
recognizes gzip, bzip2, xz, LZ4, LZMA, Brotli, Zstandard and Unix compress
suffixes and checks supported file signatures when the name does not identify
an available decoder. A missing decoder leaves that input eligible for raw
search. Compressed archive contents are searched as one byte stream.

Use `--pre PROGRAM` to search a trusted program's stdout and `--pre-glob GLOB`
to restrict the inputs it receives. Kujo passes the path as one argument and
the open input file on stdin. The most recent positive `-z` or `--pre` takes
precedence. Kujo invokes the program directly and Windows expects an executable
with an `.exe` extension. Standard input and ordinary search skip these
transforms. External program error formatting can differ from ripgrep's.

`--json` emits search events as JSON Lines. Match spans and offsets use
bytes in the searched input, after decoding when applicable. JSON also
represents strings that contain invalid UTF-8 as base64 bytes. Use the
[standard library](../NATIVE_SEARCH_API.md) for programmatic search inside
Kujo without launching a process.

Exit status 0 indicates a match or a successful informational command,
1 means no result, and 2 signals an error. Quiet mode can return 0 after a
match even when another input was inaccessible.

## Optional standalone executable

Build explicitly from a checkout. Enable `search-pcre2` as well if the
consumer requires lookaround or backreferences.

```sh
cargo build --locked --release --no-default-features --features search-rg,search-pcre2 --bin rg
./target/release/rg --version
./target/release/rg --files
```

Use `target\release\rg.exe` on Windows. Invoke the binary by absolute path
or configure the application to point to it in a dedicated user-owned
directory. For a PATH-based trial on Unix, use
`PATH="$PWD/target/release:$PATH" rg --version` for one invocation.
Remove the configured path to return to the system ripgrep. The standard
installer and normal release archives do not install or replace `rg`.

The standalone executable identifies itself as Kujo native search. This is
an experimental compatibility profile. Keep upstream ripgrep available for
consumers requiring particular flags, version formats, terminal behavior or
error text. See the [16.0.0 flag inventory](compatibility.json) and
[verification report](verification.md).
