# Runtime image boundary

The GNU/Linux release starts in the same binary that Cargo builds and
installs. Native commands still use the shared find and search modules.
The generated runtime image contains the ordinary feature set, and the
runtime CLI catches Rust unwinds before its exported C ABI returns.

The bootstrap places the image after the ordinary read-only data and
verifies the containing ELF load segment is read-only. At first use, a
sealed memory file or a private regular file holds the embedded bytes.
The descriptor is pinned until the loader maps it. On a system without
procfs, the pathname fallback requires a root-owned trusted parent and
removes the private file before entering the runtime. Explicit memory-file
permission failures propagate.

A stand-in runtime exercised native dispatch, installed and renamed
binaries, the newer and older memfd flags, an unavailable memfd, and a
chroot without procfs. It verified the runtime's access to process
arguments and the running executable path where procfs is available.
GNU ld and lld both loaded the image. The stand-in validates the loader
boundary. The hosted runs validate the full Kujo runtime and the speed
matrix.
