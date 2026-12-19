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
launcher_lto=${KUJO_FIND_LAUNCHER_LTO:-thin}
case "$launcher_lto" in
  thin|fat) ;;
  *) echo "Launcher LTO must be thin or fat." >&2; exit 2 ;;
esac
python3 - <<'PYTHON'
from pathlib import Path
import os

launcher = Path("benchmarks/native-find/bundled-linux/launcher.rs").read_text()
for name, fd_mode in (("kujo", "false"), ("fd", "true")):
    source = launcher
    sibling = name == "kujo" and os.environ.get("KUJO_FIND_SIBLING_RUNTIME") == "1"
    if name == "kujo" and os.environ.get("KUJO_FIND_DEFER_GREP") == "1":
        direct = 'return kujo::search::cli(args, "kujo grep")'
        assert source.count(direct) == 1
        source = source.replace(direct, "run_embedded_grep()")
    Path(f"src/bin/{name}-bundle-experiment.rs").write_text(
        f"const FD_MODE: bool = {fd_mode};\n"
        f"const SIBLING_RUNTIME: bool = {str(sibling).lower()};\n"
        + source
    )
PYTHON
if [[ ${KUJO_FIND_PACKED_LAUNCHERS:-0} == 1 ]]; then
  # Keep the normal release configuration independent of this link experiment.
  # GCC's unwind archive replaces the dynamically loaded libgcc_s in the
  # launchers. The embedded runtimes retain their normal dependencies.
  bash benchmarks/native-find/linux_packed_linker.sh "$output/launcher-link"
  for name in kujo fd; do
    target="$name-bundle-experiment"
    CARGO_PROFILE_RELEASE_LTO="$launcher_lto" cargo rustc "${common[@]}" --bin "$target" -- \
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
  CARGO_PROFILE_RELEASE_LTO="$launcher_lto" cargo build "${common[@]}" \
    --bin kujo-bundle-experiment --bin fd-bundle-experiment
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
Path("src/grep_bundle_runtime.rs").write_text(
    Path("src/lib.rs").read_text() + '''
#[no_mangle]
pub extern "C" fn kujo_embedded_grep_v1() -> u8 {
    let status = search::cli(std::env::args_os().skip(2), "kujo grep");
    (0..=u8::MAX)
        .find(|code| std::process::ExitCode::from(*code) == status)
        .unwrap_or(6)
}
'''
)
PYTHON

cargo build "${common[@]}" --features runtime-network --lib
cp target/release/libkujo.so "$output/kujo-runtime.so"
nm -D "$output/kujo-runtime.so" | grep -w kujo_embedded_runtime_v1

set_library_source() {
  python3 - "$1" "$2" <<'PYTHON'
from pathlib import Path
import sys

manifest = Path("Cargo.toml")
data = manifest.read_text()

old = f'path = "{sys.argv[1]}"\ncrate-type = ["cdylib"]'
assert data.count(old) == 1
manifest.write_text(
    data.replace(old, f'path = "{sys.argv[2]}"\ncrate-type = ["cdylib"]')
)
PYTHON
}
set_library_source src/main.rs src/fd_bundle_runtime.rs
cargo build "${common[@]}" --lib
cp target/release/libkujo.so "$output/fd-runtime.so"

if [[ ${KUJO_FIND_DEFER_GREP:-0} == 1 ]]; then
  set_library_source src/fd_bundle_runtime.rs src/grep_bundle_runtime.rs
  cargo build "${common[@]}" --lib
  cp target/release/libkujo.so "$output/kujo-grep.so"
  nm -D "$output/kujo-grep.so" | grep -w kujo_embedded_grep_v1
fi

for name in kujo fd; do
  nm -D "$output/$name-runtime.so" | grep -w kujo_embedded_find_v1
done
python3 - "$output" <<'PYTHON'
from pathlib import Path
import os
import shutil
import struct
import sys

output = Path(sys.argv[1])
files = ["kujo", "fd", "monolithic-kujo", "monolithic-fd"]
for name in ("kujo", "fd"):
    runtime = output / f"{name}-runtime.so"
    if name == "kujo" and os.environ.get("KUJO_FIND_SIBLING_RUNTIME") == "1":
        shutil.copy2(output / "kujo-launcher", output / name)
        files.append(runtime.name)
        if os.environ.get("KUJO_FIND_DEFER_GREP") == "1":
            files.append("kujo-grep.so")
        continue
    parts = [output / f"{name}-launcher", runtime]
    grep_size = 0
    if name == "kujo" and os.environ.get("KUJO_FIND_DEFER_GREP") == "1":
        grep = output / "kujo-grep.so"
        grep_size = grep.stat().st_size
        parts.append(grep)
    with (output / name).open("wb") as executable:
        for part in parts:
            with part.open("rb") as source:
                shutil.copyfileobj(source, executable)
        executable.write(struct.pack("<QQ8s", runtime.stat().st_size, grep_size, b"KUJODSO2"))
    (output / name).chmod(0o755)
(output / "candidate-files.txt").write_text("".join(f"{name}\n" for name in files))
PYTHON
