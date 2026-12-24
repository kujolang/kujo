# Experimental standalone Kujo preview

| Component | Tested platform | Requirements |
| --- | --- | --- |
| Host compiler (kujo) | Ubuntu 24.04 x86-64 | Dynamic libraries in provenance.txt, check with ldd ./kujo |
| Generated programs | Linux x86-64 | Linux syscall ABI, no Kujo installation, interpreter or libc |
| Other hosts and targets | Unqualified | No support in this kit |

This separate opt-in compiler supports a small typed subset and explicitly
granted standard streams. Use trusted source only. Native code is not sandboxed.
The stable installer is unchanged. See the [dialect and limits](https://github.com/kujolang/kujo/blob/main/docs/EXPERIMENTAL_AOT.md).

Download all assets into a fresh directory. Verify the digest of SHA256SUMS
against the pinned report before trusting any files. Use Bash, GNU coreutils,
diffutils, grep, gzip, tar and binutils on the host.

```sh
sha256sum SHA256SUMS
sha256sum -c SHA256SUMS
tar xzf kujo-preview-linux-x86_64.tar.gz
cd preview-kit
bash verify.sh
readelf -hlWd filter
./filter <filter.in
./kujo run --vm filter.kujo <filter.in
./kujo native quote.kujo --allow-stdin --allow-stdout --stats -o demo
./demo <quote.in | cmp quote.expected -
```

The check builds each example twice, compares file hashes and matches VM
and native stdout to the fixtures. Filter exercises text, spills forces stack
slots and quote calls several functions. The denial example omits stdout
permission. Inspect denied.err and grant --allow-stdout only if intended.
The unchanged historical pong.kujo requires unsupported networking. Expect
exit 4 and no output file for both negative tests. Its historical 783 bytes
(120 header, 610 code, 53 literals) are separate from these measurements.
Use a fresh extraction for each run as outputs cannot be overwritten.

For [timings](METHOD.md) install Rust 1.96.0, GNU time and util-linux.
After verification run the following in preview-kit.

```sh
rustc --edition=2021 -Dwarnings -O measure.rs -o measure
./measure
cat results.tsv timing.tsv
```

Keep samples.tsv with the summary. Investigate budget failures on comparable
hardware before changing thresholds. To rebuild the compiler from the source
archive use the command in provenance.txt inside kujo-source with Cargo,
a C build toolchain, pkg-config, Perl and dependency downloads available.
Reproducibility checks cover emitted executables. Host builds and timing
samples may vary.
