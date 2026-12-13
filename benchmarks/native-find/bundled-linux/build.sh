#!/usr/bin/env bash
# Build only in a fresh experimental checkout. This modifies its manifest
# and main source and writes the results to the separate output directory.
set -euo pipefail
output=$(realpath -m "$1")
mkdir -p "$output"
if [[ -n $(git status --porcelain -- Cargo.toml src/main.rs src/bin) ]]; then
  echo 'Use a clean disposable checkout for the bundle experiment.' >&2
  exit 2
fi
common=(--locked --release --no-default-features)
python3 - <<'PYTHON'
from pathlib import Path
import os

launcher = Path("benchmarks/native-find/bundled-linux/launcher.rs").read_text()
for name, fd_mode in (("kujo", "false"), ("fd", "true")):
    source = launcher
    if name == "kujo" and os.environ.get("KUJO_FIND_DEFER_GREP") == "1":
        direct = 'return kujo::search::cli(args, "kujo grep")'
        assert source.count(direct) == 1
        source = source.replace(direct, "run_embedded_grep()")
    Path(f"src/bin/{name}-bundle-experiment.rs").write_text(
        f"const FD_MODE: bool = {fd_mode};\n" + source
    )
PYTHON
if [[ ${KUJO_FIND_PACKED_LAUNCHERS:-0} == 1 ]]; then
  # Keep the normal release configuration independent of this link experiment.
  # GCC's unwind archive replaces the dynamically loaded libgcc_s in the
  # launchers. The embedded runtimes retain their normal dependencies.
  bash benchmarks/native-find/linux_packed_linker.sh "$output/launcher-link"
  for name in kujo fd; do
    target="$name-bundle-experiment"
    cargo rustc "${common[@]}" --bin "$target" -- \
      -C linker="$output/launcher-link/cc" -C linker-flavor=gcc \
      -C link-arg=-Wl,-z,pack-relative-relocs
    built="target/release/$target"
    dynamic=$(readelf -dW "$built")
    grep -q '(RELR)' <<< "$dynamic"
    if grep -q '\[libgcc_s.so.1\]' <<< "$dynamic"; then
      echo "The packed $name launcher still needs shared libgcc_s" >&2
      exit 1
    fi
    cp "$built" "$output/$name-launcher"
  done
else
  cargo build "${common[@]}" --bin kujo-bundle-experiment --bin fd-bundle-experiment
  for name in kujo fd; do
    cp "target/release/$name-bundle-experiment" "$output/$name-launcher"
  done
fi

cargo build "${common[@]}" --features runtime-network,find-fd --bin kujo --bin fd
cp target/release/kujo "$output/monolithic-kujo"
cp target/release/fd "$output/monolithic-fd"

python3 - <<'PYTHON'
from pathlib import Path

manifest = Path("Cargo.toml")
old = 'name = "kujo"\npath = "src/lib.rs"'
new = 'name = "kujo"\npath = "src/main.rs"\ncrate-type = ["cdylib"]'
data = manifest.read_text()
assert data.count(old) == 1
manifest.write_text(data.replace(old, new))

source = Path("src/main.rs")
marker = '    let fast_run_cli = parse_fast_run_cli();'
data = source.read_text()
assert data.count(marker) == 1
data = data.replace(marker, '''    runtime_main();
    std::process::ExitCode::SUCCESS
}

#[no_mangle]
pub extern "C" fn kujo_embedded_runtime_v1() {
    runtime_main();
}

{{FIND_ENTRY}}

#[no_mangle]
pub extern "C" fn kujo_embedded_grep_v1() -> u8 {
    let status = search::cli(std::env::args_os().skip(2), "kujo grep");
    (0..=u8::MAX)
        .find(|code| std::process::ExitCode::from(*code) == status)
        .unwrap_or(6)
}

fn runtime_main() {
''' + marker)
old = '    std::process::ExitCode::SUCCESS\n}\n\nasync fn async_main'
assert data.count(old) == 1
find_entry = '''
#[no_mangle]
pub extern "C" fn kujo_embedded_find_v1(fd_mode: u8) -> u8 {
    let (skip, name) = if fd_mode == 0 { (2, "kujo find") } else { (1, "fd") };
    find::cli_status(std::env::args_os().skip(skip), name)
}
'''
source.write_text(data.replace(old, '}\n\nasync fn async_main').replace("{{FIND_ENTRY}}", find_entry))
Path("src/fd_bundle_runtime.rs").write_text(
    "mod find;\nmod search { pub(crate) mod walk; }\n" + find_entry
)
PYTHON

cargo build "${common[@]}" --features runtime-network --lib
cp target/release/libkujo.so "$output/kujo-runtime.so"
nm -D "$output/kujo-runtime.so" | grep -w kujo_embedded_runtime_v1

python3 - <<'PYTHON'
from pathlib import Path

manifest = Path("Cargo.toml")
data = manifest.read_text()
old = 'path = "src/main.rs"\ncrate-type = ["cdylib"]'
assert data.count(old) == 1
manifest.write_text(data.replace(old, 'path = "src/fd_bundle_runtime.rs"\ncrate-type = ["cdylib"]'))
PYTHON
cargo build "${common[@]}" --lib
cp target/release/libkujo.so "$output/fd-runtime.so"

for name in kujo fd; do
  nm -D "$output/$name-runtime.so" | grep -w kujo_embedded_find_v1
done
python3 - "$output" <<'PYTHON'
from pathlib import Path
import shutil
import struct
import sys

output = Path(sys.argv[1])
for name in ("kujo", "fd"):
    payload = output / f"{name}-runtime.so"
    with (output / name).open("wb") as executable:
        for part in (output / f"{name}-launcher", payload):
            with part.open("rb") as source:
                shutil.copyfileobj(source, executable)
        executable.write(struct.pack("<Q8s", payload.stat().st_size, b"KUJODSO1"))
    (output / name).chmod(0o755)
PYTHON
